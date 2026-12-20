# Записи 1115001–1116000

[По модулям](README.md) · [Предыдущий том](symbols-1115.md) · [Следующий том](symbols-1117.md)

<a id="sym-1115001"></a>

## UFactory::DisplayOverwriteOptionsDialog

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 289 · prototype

```
void UFactory::DisplayOverwriteOptionsDialog(const FText & Message)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127260)

Комментарий исходника

```
Pop up message to the user asking whether they wish to overwrite existing state or not.

@param Message The message text.
```

<a id="sym-1115002"></a>

## UFactory::GetCurrentFilename

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 292 · function

```
FString UFactory::GetCurrentFilename()
```

AST · строки 292–295

```
294 Возвращает CurrentFilename
```

<a id="sym-1115003"></a>

## UFactory::GetDefaultImportPriority

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 298 · function

```
int32 UFactory::GetDefaultImportPriority()
```

AST · строки 298–301

```
300 Возвращает DefaultImportPriority
```

<a id="sym-1115004"></a>

## UFactory::GetFileHash

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 305 · function

```
FMD5Hash UFactory::GetFileHash()
```

AST · строки 305–308

```
307 Возвращает FileHash
```

<a id="sym-1115005"></a>

## UFactory::ResetState

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 317 · prototype

```
void UFactory::ResetState()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127259)

Комментарий исходника

```
Resets the saved state of this factory.

The states are used to suppress messages during multiple object import. 
It needs to be reset each time a new import is started
```

<a id="sym-1115006"></a>

## UFactory::SortFactoriesByPriority

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 320 · prototype

```
bool UFactory::SortFactoriesByPriority(const UFactory & A,const UFactory & B)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127261)

Комментарий исходника

```
Helper function to sort an array of factories by their import priority - use as a predicate for Sort
```

<a id="sym-1115007"></a>

## UFactory::StaticImportObject

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 323 · prototype

```
UObject * UFactory::StaticImportObject(UClass * Class,UObject * InOuter,FName Name,EObjectFlags Flags,const TCHAR * Filename=TEXT (""),UObject * Context=nullptr,UFactory * Factory=nullptr,const TCHAR * Parms=nullptr,FFeedbackContext * Warn=GWarn,int32 MaxImportFileSize=0xC100000)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127262)

Комментарий исходника

```
@todo document
```

<a id="sym-1115008"></a>

## UFactory::StaticImportObject

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 324 · prototype

```
UObject * UFactory::StaticImportObject(UClass * Class,UObject * InOuter,FName Name,EObjectFlags Flags,bool & bOutOperationCanceled,const TCHAR * Filename=TEXT (""),UObject * Context=nullptr,UFactory * Factory=nullptr,const TCHAR * Parms=nullptr,FFeedbackContext * Warn=GWarn,int32 MaxImportFileSize=0xC100000)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127263)

<a id="sym-1115009"></a>

## UFactory::AddReferencedObjects

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 330 · prototype

```
void UFactory::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127241)

<a id="sym-1115010"></a>

## UFactory::FactoryCreateText

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 354 · function

```
UObject * UFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 354–357

```
356 Возвращает nullptr
```

<a id="sym-1115011"></a>

## UFactory::FactoryCreateText

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 374 · function

```
UObject * UFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

Возвращает результат FactoryCreateText с аргументами InClass, InParent, InName, Flags, Context, Type, Buffer, BufferEnd, Warn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает FactoryCreateText(InClass, InParent, InName, Flags, Context, Type, Buffer, BufferEnd, Warn)
```

<a id="sym-1115012"></a>

## UFactory::FactoryCreateBinary

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 393 · function

```
UObject * UFactory::FactoryCreateBinary(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 393–396

```
395 Возвращает nullptr
```

<a id="sym-1115013"></a>

## UFactory::FactoryCreateBinary

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 413 · function

```
UObject * UFactory::FactoryCreateBinary(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

Возвращает результат FactoryCreateBinary с аргументами InClass, InParent, InName, Flags, Context, Type, Buffer, BufferEnd, Warn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает FactoryCreateBinary(InClass, InParent, InName, Flags, Context, Type, Buffer, BufferEnd, Warn)
```

<a id="sym-1115014"></a>

## UFactory::GetAssetMenuPaths

Source/Editor/UnrealEd/Classes/Factories/Factory.h, строка 422 · prototype

```
TArray<FAssetCategoryPath> UFactory::GetAssetMenuPaths(const UClass * InClass,FName InCategory) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127242)

Комментарий исходника

```
Utility function that grabs the asset definition categories for a specific class and category
Used mainly for factories not having the actual class for its supported class.
```

<a id="sym-1115015"></a>

## UFbxAnimSequenceImportData::GetImportDataForAnimSequence

Source/Editor/UnrealEd/Classes/Factories/FbxAnimSequenceImportData.h, строка 121 · prototype

```
UFbxAnimSequenceImportData * UFbxAnimSequenceImportData::GetImportDataForAnimSequence(UAnimSequence * AnimSequence,UFbxAnimSequenceImportData * TemplateForCreation)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127467)

Комментарий исходника

```
Gets or creates fbx import data for the specified anim sequence
```

<a id="sym-1115016"></a>

## UFbxAnimSequenceImportData::CanEditChange

Source/Editor/UnrealEd/Classes/Factories/FbxAnimSequenceImportData.h, строка 123 · prototype

```
bool UFbxAnimSequenceImportData::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127468)

<a id="sym-1115017"></a>

## UFbxAnimSequenceImportData::Serialize

Source/Editor/UnrealEd/Classes/Factories/FbxAnimSequenceImportData.h, строка 125 · prototype

```
void UFbxAnimSequenceImportData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127469)

<a id="sym-1115018"></a>

## UFbxAnimSequenceImportData::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Factories/FbxAnimSequenceImportData.h, строка 127 · prototype

```
void UFbxAnimSequenceImportData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127470)

<a id="sym-1115019"></a>

## UFbxAnimSequenceImportData::CopyAnimationValues

Source/Editor/UnrealEd/Classes/Factories/FbxAnimSequenceImportData.h, строка 129 · prototype

```
void UFbxAnimSequenceImportData::CopyAnimationValues(const UFbxAnimSequenceImportData * Other)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127471)

<a id="sym-1115020"></a>

## UFbxAssetImportData::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Factories/FbxAssetImportData.h, строка 66 · prototype

```
void UFbxAssetImportData::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127489)

<a id="sym-1115021"></a>

## UFbxFactory::EnableShowOption

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 29 · function

```
void UFbxFactory::EnableShowOption()
```

Выполняет присваивание bShowOption из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в bShowOption значение true
```

<a id="sym-1115022"></a>

## UFbxFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 33 · prototype

```
bool UFbxFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127544)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115023"></a>

## UFbxFactory::PostInitProperties

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 34 · prototype

```
void UFbxFactory::PostInitProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127538)

<a id="sym-1115024"></a>

## UFbxFactory::CleanUp

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 38 · prototype

```
void UFbxFactory::CleanUp()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127550)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115025"></a>

## UFbxFactory::DoesSupportClass

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 39 · prototype

```
bool UFbxFactory::DoesSupportClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127539)

<a id="sym-1115026"></a>

## UFbxFactory::ResolveSupportedClass

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 40 · prototype

```
UClass * UFbxFactory::ResolveSupportedClass()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127540)

<a id="sym-1115027"></a>

## UFbxFactory::FactoryCreateFile

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 41 · prototype

```
UObject * UFbxFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127545)

<a id="sym-1115028"></a>

## UFbxFactory::FactoryCanImport

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 42 · prototype

```
bool UFbxFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127551)

<a id="sym-1115029"></a>

## UFbxFactory::CanImportBeCanceled

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 43 · prototype

```
bool UFbxFactory::CanImportBeCanceled() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127552)

<a id="sym-1115030"></a>

## UFbxFactory::GetImportSettingsParser

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 44 · prototype

```
IImportSettingsParser * UFbxFactory::GetImportSettingsParser()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127553)

<a id="sym-1115031"></a>

## UFbxFactory::GetFormats

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 45 · prototype

```
TArray<FString> UFbxFactory::GetFormats() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127554)

<a id="sym-1115032"></a>

## UFbxFactory::GetFbxFormats

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 48 · prototype

```
TArray<FString> UFbxFactory::GetFbxFormats(const UFactory * Factory)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127555)

<a id="sym-1115033"></a>

## UFbxFactory::DetectImportType

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 57 · prototype

```
bool UFbxFactory::DetectImportType(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127541)

Комментарий исходника

```
Detect mesh type to import: Static Mesh or Skeletal Mesh.
Only the first mesh will be detected.

@param InFilename	FBX file name
@return bool	return true if parse the file successfully
```

<a id="sym-1115034"></a>

## UFbxFactory::SetDetectImportTypeOnImport

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 59 · function

```
void UFbxFactory::SetDetectImportTypeOnImport(bool bDetectState)
```

Выполняет присваивание bDetectImportTypeOnImport из bDetectState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в bDetectImportTypeOnImport значение bDetectState
```

<a id="sym-1115035"></a>

## UFbxFactory::CancelObjectCreation

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 66 · prototype

```
void UFbxFactory::CancelObjectCreation(UnFbx::FFbxImporter * FbxImporter) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127548)

Комментарий исходника

```
Delete the newly created objects after an import cancelation.
```

<a id="sym-1115036"></a>

## UFbxFactory::RecursiveImportNode

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 70 · prototype

```
UObject * UFbxFactory::RecursiveImportNode(UnFbx::FFbxImporter * FFbxImporter,void * Node,UObject * InParent,FName InName,EObjectFlags Flags,struct FScopedSlowTask & SlowTask,TArray<UObject * > & OutNewAssets)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127549)

Комментарий исходника

```
@todo document
```

<a id="sym-1115037"></a>

## UFbxFactory::ImportANode

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 73 · prototype

```
UObject * UFbxFactory::ImportANode(UnFbx::FFbxImporter * FbxImporter,TArray<void * > VoidNodes,UObject * InParent,FName InName,EObjectFlags Flags,struct FScopedSlowTask & SlowTask,UObject * InMesh=NULL,int LODIndex=0)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127542)

Комментарий исходника

```
@todo document
```

<a id="sym-1115038"></a>

## UFbxFactory::GetImportTaskText

Source/Editor/UnrealEd/Classes/Factories/FbxFactory.h, строка 81 · prototype

```
FText UFbxFactory::GetImportTaskText(const FText & TaskText) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127543)

Комментарий исходника

```
Used to display special task progression text if needs be (like import being cancelled).

@param TaskText	The current import task text we want to display.
@return			The task text after taking into account the factory's current state.
```

<a id="sym-1115039"></a>

## DECLARE_DELEGATE

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 34 · prototype

```
DECLARE_DELEGATE(FOnUpdateCompareFbx)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateCompareFbx). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1115040"></a>

## DECLARE_DELEGATE

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 35 · prototype

```
DECLARE_DELEGATE(FOnShowConflictDialog)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnShowConflictDialog). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1115041"></a>

## ImportCompareHelper::FMaterialCompareData::Empty

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 50 · function

```
void ImportCompareHelper::FMaterialCompareData::Empty()
```

AST · строки 50–55

```
52 Вызывает CurrentAsset.Empty()
53 Вызывает ResultAsset.Empty()
54 Записывает в bHasConflict значение false
```

<a id="sym-1115042"></a>

## ImportCompareHelper::FMaterialCompareData::HasConflict

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 56 · function

```
bool ImportCompareHelper::FMaterialCompareData::HasConflict()
```

AST · строки 56–56

```
56 Возвращает bHasConflict
```

<a id="sym-1115043"></a>

## ImportCompareHelper::FSkeletonTreeNode::Empty

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 64 · function

```
void ImportCompareHelper::FSkeletonTreeNode::Empty()
```

AST · строки 64–68

```
66 Записывает в JointName значение NAME_None
67 Вызывает Childrens.Empty()
```

<a id="sym-1115044"></a>

## ImportCompareHelper::ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 79 · prototype

```
ImportCompareHelper::ENUM_CLASS_FLAGS(ECompareResult)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1115045"></a>

## ImportCompareHelper::FSkeletonCompareData::Empty

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 85 · function

```
void ImportCompareHelper::FSkeletonCompareData::Empty()
```

AST · строки 85–90

```
87 Вызывает CurrentAssetRoot.Empty()
88 Вызывает ResultAssetRoot.Empty()
89 Записывает в CompareResult значение ECompareResult::SCR_None
```

<a id="sym-1115046"></a>

## ImportCompareHelper::FSkeletonCompareData::GetCompareResult

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 91 · function

```
ECompareResult ImportCompareHelper::FSkeletonCompareData::GetCompareResult()
```

AST · строки 91–91

```
91 Возвращает CompareResult
```

<a id="sym-1115047"></a>

## UFbxImportUI::ResetToDefault

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 221 · prototype

```
void UFbxImportUI::ResetToDefault()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127559)

<a id="sym-1115048"></a>

## UFbxImportUI::CanEditChange

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 224 · prototype

```
bool UFbxImportUI::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127557)

Комментарий исходника

```
UObject Interface
```

<a id="sym-1115049"></a>

## UFbxImportUI::ParseFromJson

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 227 · prototype

```
void UFbxImportUI::ParseFromJson(TSharedRef<class FJsonObject> ImportSettingsJson)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127558)

Комментарий исходника

```
IImportSettings Interface
```

<a id="sym-1115050"></a>

## UFbxImportUI::SetMeshTypeToImport

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 230 · function

```
void UFbxImportUI::SetMeshTypeToImport()
```

AST · строки 230–233

```
232 Записывает в MeshTypeToImport значение bImportAsSkeletal ? FBXIT_SkeletalMesh : FBXIT_StaticMesh
```

<a id="sym-1115051"></a>

## UFbxImportUI::SaveOptions

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 239 · prototype

```
void UFbxImportUI::SaveOptions(UObject * ObjectToSaveOptions)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127573)

Комментарий исходника

```
We want to change the last dialog state but not the CDO, so we cannot call UObject::SaveConfig here.
The problem is the class is use to store the import settings with the imported asset and the serialization
is serializing the diff with the CDO. Data will be lost if the CDO change.
```

<a id="sym-1115052"></a>

## UFbxImportUI::LoadOptions

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 240 · prototype

```
void UFbxImportUI::LoadOptions(UObject * ObjectToLoadOptions)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127572)

<a id="sym-1115053"></a>

## UFbxImportUI::UpdateCompareData

Source/Editor/UnrealEd/Classes/Factories/FbxImportUI.h, строка 251 · prototype

```
void UFbxImportUI::UpdateCompareData(UnFbx::FFbxImporter * FbxImporter)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127571)

<a id="sym-1115054"></a>

## FImportMeshLodSectionsData::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Factories/FbxMeshImportData.h, строка 49 · prototype

```
FImportMeshLodSectionsData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115055"></a>

## UFbxMeshImportData::CanEditChange

Source/Editor/UnrealEd/Classes/Factories/FbxMeshImportData.h, строка 93 · prototype

```
bool UFbxMeshImportData::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127839)

<a id="sym-1115056"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportData.h, строка 23 · prototype

```
ENUM_CLASS_FLAGS(EFbxSceneReimportStatusFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1115057"></a>

## UFbxSceneImportData::ToJson

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportData.h, строка 58 · prototype

```
FString UFbxSceneImportData::ToJson() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127861)

Комментарий исходника

```
Convert this import information to JSON
```

<a id="sym-1115058"></a>

## UFbxSceneImportData::FromJson

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportData.h, строка 61 · prototype

```
void UFbxSceneImportData::FromJson(FString InJsonString)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127862)

Комментарий исходника

```
Attempt to parse an asset import structure from the specified json string.
```

<a id="sym-1115059"></a>

## UFbxSceneImportData::GetAssetRegistryTags

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportData.h, строка 63 · prototype

```
void UFbxSceneImportData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127864)

<a id="sym-1115060"></a>

## UFbxSceneImportData::GetAssetRegistryTags

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportData.h, строка 65 · prototype

```
void UFbxSceneImportData::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127863)

<a id="sym-1115061"></a>

## UFbxSceneImportData::Serialize

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportData.h, строка 69 · prototype

```
void UFbxSceneImportData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127865)

Комментарий исходника

```
Overridden serialize function to write out the underlying data as json
```

<a id="sym-1115062"></a>

## FFbxAttributeInfo::GetImportPath

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 42 · function

```
FString FFbxAttributeInfo::GetImportPath()
```

AST · строки 42–49

```
44 Если (bOverridePath)
46   Возвращает OverrideImportPath
48 Возвращает OriginalImportPath
```

<a id="sym-1115063"></a>

## FFbxAttributeInfo::GetFullImportName

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 51 · function

```
FString FFbxAttributeInfo::GetFullImportName()
```

AST · строки 51–58

```
53 Если (bOverridePath)
55   Возвращает OverrideFullImportName
57 Возвращает OriginalFullImportName
```

<a id="sym-1115064"></a>

## FFbxAttributeInfo::SetOriginalImportPath

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 60 · function

```
void FFbxAttributeInfo::SetOriginalImportPath(FString ImportPath)
```

AST · строки 60–64

```
62 Записывает в OriginalImportPath значение ImportPath
63 Записывает в IsContentObjectUpToDate значение false
```

<a id="sym-1115065"></a>

## FFbxAttributeInfo::SetOriginalFullImportName

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 65 · function

```
void FFbxAttributeInfo::SetOriginalFullImportName(FString FullImportName)
```

AST · строки 65–69

```
67 Записывает в OriginalFullImportName значение FullImportName
68 Записывает в IsContentObjectUpToDate значение false
```

<a id="sym-1115066"></a>

## FFbxAttributeInfo::SetOverridePath

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 71 · function

```
void FFbxAttributeInfo::SetOverridePath(bool OverridePath)
```

AST · строки 71–75

```
73 Записывает в bOverridePath значение OverridePath
74 Записывает в IsContentObjectUpToDate значение false
```

<a id="sym-1115067"></a>

## FFbxAttributeInfo::FFbxAttributeInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 77 · function

```
FFbxAttributeInfo::FFbxAttributeInfo()
```

AST · строки 77–93

```
78 Инициализирует — : Name(TEXT("")) , UniqueId(INVALID_UNIQUE_ID) , bImportAttribute(true) , OriginalImportPath(TEXT("")) , OriginalFullImportName(TEXT("")) , bOriginalTypeChanged(false) , bOverridePath(false) , OverrideImportPath(TEXT("")) , OverrideFullImportName(TEXT("")) , OptionName(TEXT("")) , PivotNodeUid(INVALID_UNIQUE_ID) , PivotNodeName(TEXT("-")) , IsContentObjectUpToDate(false) , ContentPackage(nullptr) , ContentObject(nullptr)
93 Пустое тело функции.
```

<a id="sym-1115068"></a>

## FFbxAttributeInfo::~FFbxAttributeInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 95 · prototype

```
FFbxAttributeInfo::~FFbxAttributeInfo()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1115069"></a>

## FFbxAttributeInfo::GetType

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 97 · prototype

```
UClass * FFbxAttributeInfo::GetType()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1115070"></a>

## FFbxAttributeInfo::GetContentPackage

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 99 · prototype

```
UPackage * FFbxAttributeInfo::GetContentPackage()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127879)

<a id="sym-1115071"></a>

## FFbxAttributeInfo::GetContentObject

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 100 · prototype

```
UObject * FFbxAttributeInfo::GetContentObject()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127880)

<a id="sym-1115072"></a>

## FFbxMeshInfo::FFbxMeshInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 124 · function

```
FFbxMeshInfo::FFbxMeshInfo()
```

AST · строки 124–137

```
125 Инициализирует — : FaceNum(0) , VertexNum(0) , bTriangulated(false) , MaterialNum(0) , bIsSkelMesh(false) , SkeletonRoot(TEXT("")) , SkeletonElemNum(0) , LODGroup(TEXT("")) , LODLevel(0) , MorphNum(0) , IsLod(false) , IsCollision(false)
137 Пустое тело функции.
```

<a id="sym-1115073"></a>

## FFbxMeshInfo::~FFbxMeshInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 139 · prototype

```
FFbxMeshInfo::~FFbxMeshInfo()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1115074"></a>

## FFbxMeshInfo::GetType

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 141 · prototype

```
UClass * FFbxMeshInfo::GetType()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127876)

<a id="sym-1115075"></a>

## FFbxTextureInfo::FFbxTextureInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 149 · function

```
FFbxTextureInfo::FFbxTextureInfo()
```

AST · строки 149–151

```
150 Инициализирует — : TexturePath(TEXT(""))
151 Пустое тело функции.
```

<a id="sym-1115076"></a>

## FFbxTextureInfo::GetType

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 153 · prototype

```
UClass * FFbxTextureInfo::GetType()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127877)

<a id="sym-1115077"></a>

## FFbxMaterialInfo::FFbxMaterialInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 165 · function

```
FFbxMaterialInfo::FFbxMaterialInfo()
```

AST · строки 165–167

```
166 Инициализирует — : HierarchyPath(TEXT(""))
167 Пустое тело функции.
```

<a id="sym-1115078"></a>

## FFbxMaterialInfo::GetType

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 169 · prototype

```
UClass * FFbxMaterialInfo::GetType()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127878)

<a id="sym-1115079"></a>

## FFbxCameraInfo::FFbxCameraInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 189 · function

```
FFbxCameraInfo::FFbxCameraInfo()
```

AST · строки 189–202

```
190 Инициализирует — : Name(TEXT("")) , UniqueId(INVALID_UNIQUE_ID) , ProjectionPerspective(true) , AspectWidth(0.0f) , AspectHeight(0.0f) , NearPlane(0.0f) , FarPlane(0.0f) , OrthoZoom(0.0f) , FieldOfView(0.0f) , FocalLength(0.0f) , ApertureWidth(0.0f) , ApertureHeight(0.0f)
202 Пустое тело функции.
```

<a id="sym-1115080"></a>

## FFbxLightInfo::FFbxLightInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 232 · function

```
FFbxLightInfo::FFbxLightInfo()
```

AST · строки 232–252

```
233 Инициализирует — : Name(TEXT("")) , UniqueId(INVALID_UNIQUE_ID) , Type(0) , Color(FColor::White) , Intensity(1.0f) , Decay(0) , CastLight(false) , CastShadow(false) , ShadowColor(FColor::Black) , InnerAngle(0.0f) , OuterAngle(0.0f) , Fog(0.0f) , DecayStart(0.0f) , EnableNearAttenuation(false) , NearAttenuationStart(0.0f) , NearAttenuationEnd(0.0f) , EnableFarAttenuation(false) , FarAttenuationStart(0.0f) , FarAttenuationEnd(0.0f)
252 Пустое тело функции.
```

<a id="sym-1115081"></a>

## FFbxNodeInfo::FFbxNodeInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 277 · function

```
FFbxNodeInfo::FFbxNodeInfo()
```

AST · строки 277–287

```
278 Инициализирует — : NodeName(TEXT("")) , UniqueId(INVALID_UNIQUE_ID) , NodeHierarchyPath(TEXT("")) , ParentNodeInfo(NULL) , AttributeInfo(NULL) , AttributeUniqueId(INVALID_UNIQUE_ID) , AttributeType(TEXT("")) , Transform(FTransform::Identity) , bImportNode(true)
287 Пустое тело функции.
```

<a id="sym-1115082"></a>

## FFbxSceneInfo::FFbxSceneInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 313 · function

```
FFbxSceneInfo::FFbxSceneInfo()
```

AST · строки 313–322

```
314 Инициализирует — : NonSkinnedMeshNum(0) , SkinnedMeshNum(0) , TotalGeometryNum(0) , TotalMaterialNum(0) , TotalTextureNum(0) , bHasAnimation(false) , FrameRate(0.0) , TotalTime(0.0)
322 Пустое тело функции.
```

<a id="sym-1115083"></a>

## FFbxSceneInfo::RecursiveFindLODParentNode

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 325 · function

```
TSharedPtr<FFbxNodeInfo> FFbxSceneInfo::RecursiveFindLODParentNode(TSharedPtr<FFbxNodeInfo> NodeInfo)
```

AST · строки 325–333

```
327 Если (!NodeInfo.IsValid())
328   Возвращает nullptr
329 Если (NodeInfo->ParentNodeInfo.IsValid() && NodeInfo->ParentNodeInfo->AttributeType.Compare(TEXT("eLODGroup")) == 0)
330   Возвращает NodeInfo->ParentNodeInfo
332 Возвращает RecursiveFindLODParentNode(NodeInfo->ParentNodeInfo)
```

<a id="sym-1115084"></a>

## UFbxSceneImportFactory::FactoryCreateFile

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 350 · prototype

```
UObject * UFbxSceneImportFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127884)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-1115085"></a>

## UFbxSceneImportFactory::FactoryCreateBinary

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 351 · prototype

```
UObject * UFbxSceneImportFactory::FactoryCreateBinary(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127890)

<a id="sym-1115086"></a>

## UFbxSceneImportFactory::FactoryCreateBinary

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 352 · prototype

```
UObject * UFbxSceneImportFactory::FactoryCreateBinary(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127885)

<a id="sym-1115087"></a>

## UFbxSceneImportFactory::FactoryCanImport

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 353 · prototype

```
bool UFbxSceneImportFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127886)

<a id="sym-1115088"></a>

## UFbxSceneImportFactory::GetFormats

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 354 · prototype

```
TArray<FString> UFbxSceneImportFactory::GetFormats() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127887)

<a id="sym-1115089"></a>

## UFbxSceneImportFactory::ImportsAssets

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 357 · function

```
bool UFbxSceneImportFactory::ImportsAssets() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 357–357

```
357 Возвращает true
```

<a id="sym-1115090"></a>

## UFbxSceneImportFactory::ConvertSceneInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 391 · prototype

```
TSharedPtr<FFbxSceneInfo> UFbxSceneImportFactory::ConvertSceneInfo(void * VoidFbxImporter,void * VoidFbxSceneInfo)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127875)

<a id="sym-1115091"></a>

## UFbxSceneImportFactory::ExtractMaterialInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 392 · prototype

```
void UFbxSceneImportFactory::ExtractMaterialInfo(void * FbxImporterVoid,TSharedPtr<FFbxSceneInfo> SceneInfoPtr)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127871)

<a id="sym-1115092"></a>

## UFbxSceneImportFactory::ChangeFrontAxis

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 398 · prototype

```
void UFbxSceneImportFactory::ChangeFrontAxis(void * VoidFbxImporter,void * VoidSceneInfo,TSharedPtr<FFbxSceneInfo> SceneInfoPtr)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127889)

Комментарий исходника

```
Convert the scene and remake all the transform for the SceneInfo pass in parameter.
 We need this because EvaluateGlobal and EvaluateLocal are dependent of the scene conversion.
```

<a id="sym-1115093"></a>

## UFbxSceneImportFactory::ApplyMeshInfoFbxOptions

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 401 · prototype

```
void UFbxSceneImportFactory::ApplyMeshInfoFbxOptions(TSharedPtr<FFbxMeshInfo> MeshInfo)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127898)

Комментарий исходника

```
Make sure GlobalImportSettings is pointing to the correct options
```

<a id="sym-1115094"></a>

## UFbxSceneImportFactory::FillSceneHierarchyPath

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 406 · prototype

```
void UFbxSceneImportFactory::FillSceneHierarchyPath(TSharedPtr<FFbxSceneInfo> SceneInfo)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127882)

Комментарий исходника

```
Compute the path of every node and fill the result in the node. This data will be use by the reimport
 as a unique key for for the reimport status of the node hierarchy.
```

<a id="sym-1115095"></a>

## UFbxSceneImportFactory::CreateLevelActorHierarchy

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 409 · prototype

```
void UFbxSceneImportFactory::CreateLevelActorHierarchy(TSharedPtr<FFbxSceneInfo> SceneInfoPtr)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127895)

Комментарий исходника

```
Create a hierarchy of actor in the current level
```

<a id="sym-1115096"></a>

## UFbxSceneImportFactory::CreateActorComponentsHierarchy

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 412 · prototype

```
AActor * UFbxSceneImportFactory::CreateActorComponentsHierarchy(TSharedPtr<FFbxSceneInfo> SceneInfoPtr)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127896)

Комментарий исходника

```
Create a hierarchy of actor in the current level
```

<a id="sym-1115097"></a>

## UFbxSceneImportFactory::ApplyTransformToComponent

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 419 · prototype

```
void UFbxSceneImportFactory::ApplyTransformToComponent(USceneComponent * SceneComponent,FTransform * LocalTransform,FTransform * PreMultiplyTransform,FVector & PivotLocation,FVector & ParentPivotAccumulation)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127897)

Комментарий исходника

```
Apply the LocalTransform to the SceneComponent and if PreMultiplyTransform is not null do a pre multiplication
SceneComponent: Must be a valid pointer
LocalTransform: Must be a valid pointer
PreMultiplyTransform: Can be nullptr
```

<a id="sym-1115098"></a>

## UFbxSceneImportFactory::ImportAllSkeletalMesh

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 422 · prototype

```
void UFbxSceneImportFactory::ImportAllSkeletalMesh(void * VoidRootNodeToImport,void * VoidFbxImporter,EObjectFlags Flags,int32 & NodeIndex,int32 & InterestingNodeCount,TSharedPtr<FFbxSceneInfo> SceneInfo)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127900)

Комментарий исходника

```
Import all skeletal mesh from the fbx scene
```

<a id="sym-1115099"></a>

## UFbxSceneImportFactory::ImportOneSkeletalMesh

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 424 · prototype

```
UObject * UFbxSceneImportFactory::ImportOneSkeletalMesh(void * VoidRootNodeToImport,void * VoidFbxImporter,TSharedPtr<FFbxSceneInfo> SceneInfo,EObjectFlags Flags,TArray<void * > & VoidNodeArray,int32 & TotalNumNodes)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127899)

<a id="sym-1115100"></a>

## UFbxSceneImportFactory::ImportAllStaticMesh

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 427 · prototype

```
void UFbxSceneImportFactory::ImportAllStaticMesh(void * VoidRootNodeToImport,void * VoidFbxImporter,EObjectFlags Flags,int32 & NodeIndex,int32 & InterestingNodeCount,TSharedPtr<FFbxSceneInfo> SceneInfo)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127901)

Комментарий исходника

```
Import all static mesh from the fbx scene
```

<a id="sym-1115101"></a>

## UFbxSceneImportFactory::RecursiveImportNode

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 430 · prototype

```
UObject * UFbxSceneImportFactory::RecursiveImportNode(void * FFbxImporter,void * VoidNode,EObjectFlags Flags,int32 & Index,int32 Total,TSharedPtr<FFbxSceneInfo> SceneInfo,FString PackagePath)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127902)

Комментарий исходника

```
@todo document
```

<a id="sym-1115102"></a>

## UFbxSceneImportFactory::ImportANode

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 433 · prototype

```
UObject * UFbxSceneImportFactory::ImportANode(void * VoidFbxImporter,TArray<void * > & VoidNode,EObjectFlags Flags,int32 & NodeIndex,TSharedPtr<FFbxSceneInfo> SceneInfo,TSharedPtr<FFbxNodeInfo> & OutNodeInfo,FString PackagePath,int32 Total=0,UObject * InMesh=NULL,int LODIndex=0)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127903)

Комментарий исходника

```
@todo document
```

<a id="sym-1115103"></a>

## UFbxSceneImportFactory::FindSceneNodeInfo

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 436 · prototype

```
bool UFbxSceneImportFactory::FindSceneNodeInfo(TSharedPtr<FFbxSceneInfo> SceneInfo,uint64 NodeInfoUniqueId,TSharedPtr<FFbxNodeInfo> & OutNodeInfo)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127905)

Комментарий исходника

```
Find the FFbxNodeInfo in the hierarchy.
```

<a id="sym-1115104"></a>

## UFbxSceneImportFactory::CreatePackageForNode

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 439 · prototype

```
UPackage * UFbxSceneImportFactory::CreatePackageForNode(FString PackageName,FString & StaticMeshName)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127906)

Комментарий исходника

```
Create a package for the specified node. Package will be the concatenation of UFbxSceneImportFactory::Path and Node->GetName().
```

<a id="sym-1115105"></a>

## UFbxSceneImportFactory::SetStaticMeshComponentOverrideMaterial

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 441 · prototype

```
bool UFbxSceneImportFactory::SetStaticMeshComponentOverrideMaterial(class UStaticMeshComponent * StaticMeshComponent,TSharedPtr<FFbxNodeInfo> NodeInfo)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127891)

<a id="sym-1115106"></a>

## UFbxSceneImportFactory::GetOptionsFromName

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportFactory.h, строка 463 · prototype

```
UnFbx::FBXImportOptions * UFbxSceneImportFactory::GetOptionsFromName(FString OptionName)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127904)

Комментарий исходника

```
Return the Options from the NameOptionMap Map. return nulptr if the options are not found
```

<a id="sym-1115107"></a>

## UFbxSceneImportOptionsSkeletalMesh::FillSkeletalMeshInmportData

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportOptionsSkeletalMesh.h, строка 115 · prototype

```
void UFbxSceneImportOptionsSkeletalMesh::FillSkeletalMeshInmportData(class UFbxSkeletalMeshImportData * SkeletalMeshImportData,class UFbxAnimSequenceImportData * AnimSequenceImportData,class UFbxSceneImportOptions * SceneImportOptions)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127909)

<a id="sym-1115108"></a>

## UFbxSceneImportOptionsStaticMesh::FillStaticMeshInmportData

Source/Editor/UnrealEd/Classes/Factories/FbxSceneImportOptionsStaticMesh.h, строка 90 · prototype

```
void UFbxSceneImportOptionsStaticMesh::FillStaticMeshInmportData(class UFbxStaticMeshImportData * StaticMeshImportData,class UFbxSceneImportOptions * SceneImportOptions)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127911)

<a id="sym-1115109"></a>

## UFbxSkeletalMeshImportData::Serialize

Source/Editor/UnrealEd/Classes/Factories/FbxSkeletalMeshImportData.h, строка 49 · prototype

```
void UFbxSkeletalMeshImportData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127979)

<a id="sym-1115110"></a>

## UFbxSkeletalMeshImportData::GetImportDataForSkeletalMesh

Source/Editor/UnrealEd/Classes/Factories/FbxSkeletalMeshImportData.h, строка 112 · prototype

```
UFbxSkeletalMeshImportData * UFbxSkeletalMeshImportData::GetImportDataForSkeletalMesh(USkeletalMesh * SkeletalMesh,UFbxSkeletalMeshImportData * TemplateForCreation)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127980)

Комментарий исходника

```
Gets or creates fbx import data for the specified skeletal mesh
```

<a id="sym-1115111"></a>

## UFbxSkeletalMeshImportData::CanEditChange

Source/Editor/UnrealEd/Classes/Factories/FbxSkeletalMeshImportData.h, строка 114 · prototype

```
bool UFbxSkeletalMeshImportData::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127981)

<a id="sym-1115112"></a>

## UFbxSkeletalMeshImportData::GetImportContentFilename

Source/Editor/UnrealEd/Classes/Factories/FbxSkeletalMeshImportData.h, строка 116 · prototype

```
bool UFbxSkeletalMeshImportData::GetImportContentFilename(FString & OutFilename,FString & OutFilenameLabel) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127982)

<a id="sym-1115113"></a>

## UFbxSkeletalMeshImportData::AppendAssetRegistryTags

Source/Editor/UnrealEd/Classes/Factories/FbxSkeletalMeshImportData.h, строка 119 · prototype

```
void UFbxSkeletalMeshImportData::AppendAssetRegistryTags(FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127984)

Комментарий исходника

```
This function add the last import content type to the asset registry which is use by the thumbnail overlay of the skeletal mesh
```

<a id="sym-1115114"></a>

## UFbxSkeletalMeshImportData::AppendAssetRegistryTags

Source/Editor/UnrealEd/Classes/Factories/FbxSkeletalMeshImportData.h, строка 121 · prototype

```
void UFbxSkeletalMeshImportData::AppendAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127983)

<a id="sym-1115115"></a>

## UFbxStaticMeshImportData::GetImportDataForStaticMesh

Source/Editor/UnrealEd/Classes/Factories/FbxStaticMeshImportData.h, строка 67 · prototype

```
UFbxStaticMeshImportData * UFbxStaticMeshImportData::GetImportDataForStaticMesh(UStaticMesh * StaticMesh,UFbxStaticMeshImportData * TemplateForCreation)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128015)

Комментарий исходника

```
Gets or creates fbx import data for the specified static mesh
```

<a id="sym-1115116"></a>

## UFbxStaticMeshImportData::CanEditChange

Source/Editor/UnrealEd/Classes/Factories/FbxStaticMeshImportData.h, строка 69 · prototype

```
bool UFbxStaticMeshImportData::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128016)

<a id="sym-1115117"></a>

## UFbxTextureImportData::CanEditChange

Source/Editor/UnrealEd/Classes/Factories/FbxTextureImportData.h, строка 56 · prototype

```
bool UFbxTextureImportData::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128018)

<a id="sym-1115118"></a>

## UFontFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/FontFactory.h, строка 20 · prototype

```
UObject * UFontFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127079)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115119"></a>

## UFontFileImportFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/FontFileImportFactory.h, строка 36 · prototype

```
bool UFontFileImportFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127081)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115120"></a>

## UFontFileImportFactory::FactoryCreateBinary

Source/Editor/UnrealEd/Classes/Factories/FontFileImportFactory.h, строка 37 · prototype

```
UObject * UFontFileImportFactory::FactoryCreateBinary(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127082)

<a id="sym-1115121"></a>

## UFontFileImportFactory::CanReimport

Source/Editor/UnrealEd/Classes/Factories/FontFileImportFactory.h, строка 41 · prototype

```
bool UFontFileImportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127083)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115122"></a>

## UFontFileImportFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/FontFileImportFactory.h, строка 42 · prototype

```
void UFontFileImportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127084)

<a id="sym-1115123"></a>

## UFontFileImportFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/FontFileImportFactory.h, строка 43 · prototype

```
EReimportResult::Type UFontFileImportFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127085)

<a id="sym-1115124"></a>

## UFontFileImportFactory::GetPriority

Source/Editor/UnrealEd/Classes/Factories/FontFileImportFactory.h, строка 44 · prototype

```
int32 UFontFileImportFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127086)

<a id="sym-1115125"></a>

## UForceFeedbackAttenuationFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/ForceFeedbackAttenuationFactory.h, строка 17 · prototype

```
UObject * UForceFeedbackAttenuationFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127192)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115126"></a>

## UForceFeedbackEffectFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/ForceFeedbackEffectFactory.h, строка 17 · prototype

```
UObject * UForceFeedbackEffectFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127194)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115127"></a>

## UHapticFeedbackEffectBufferFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/HapticFeedbackEffectBufferFactory.h, строка 16 · prototype

```
UObject * UHapticFeedbackEffectBufferFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127198)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-1115128"></a>

## UHapticFeedbackEffectCurveFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/HapticFeedbackEffectCurveFactory.h, строка 16 · prototype

```
UObject * UHapticFeedbackEffectCurveFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127196)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-1115129"></a>

## UHapticFeedbackEffectSoundWaveFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/HapticFeedbackEffectSoundWaveFactory.h, строка 16 · prototype

```
UObject * UHapticFeedbackEffectSoundWaveFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127200)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-1115130"></a>

## IImportSettingsParser::ParseFromJson

Source/Editor/UnrealEd/Classes/Factories/ImportSettings.h, строка 18 · prototype

```
void IImportSettingsParser::ParseFromJson(TSharedRef<class FJsonObject> ImportSettingsJson)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1115131"></a>

## UInterchangeReimportHandler::CanReimport

Source/Editor/UnrealEd/Classes/Factories/InterchangeReimportHandler.h, строка 24 · prototype

```
bool UInterchangeReimportHandler::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127273)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115132"></a>

## UInterchangeReimportHandler::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/InterchangeReimportHandler.h, строка 25 · function

```
void UInterchangeReimportHandler::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 25–31

```
27 Цикл — for (int32 SourceIndex = 0; SourceIndex < NewReimportPaths.Num(); ++SourceIndex)
29   Вызывает SetReimportPaths(Obj, NewReimportPaths[SourceIndex], SourceIndex)
```

<a id="sym-1115133"></a>

## UInterchangeReimportHandler::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/InterchangeReimportHandler.h, строка 32 · prototype

```
void UInterchangeReimportHandler::SetReimportPaths(UObject * Obj,const FString & NewReimportPath,const int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127274)

<a id="sym-1115134"></a>

## UInterchangeReimportHandler::SetReimportSourceIndex

Source/Editor/UnrealEd/Classes/Factories/InterchangeReimportHandler.h, строка 34 · prototype

```
void UInterchangeReimportHandler::SetReimportSourceIndex(UObject * Obj,const int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127275)

<a id="sym-1115135"></a>

## UInterchangeReimportHandler::Reimport

Source/Editor/UnrealEd/Classes/Factories/InterchangeReimportHandler.h, строка 36 · function

```
EReimportResult::Type UInterchangeReimportHandler::Reimport(UObject * Obj)
```

Возвращает результат Reimport с аргументами Obj, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Reimport(Obj, INDEX_NONE)
```

<a id="sym-1115136"></a>

## UInterchangeReimportHandler::Reimport

Source/Editor/UnrealEd/Classes/Factories/InterchangeReimportHandler.h, строка 40 · prototype

```
EReimportResult::Type UInterchangeReimportHandler::Reimport(UObject * Obj,int32 SourceFileIndex)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127276)

<a id="sym-1115137"></a>

## UInterchangeReimportHandler::GetPriority

Source/Editor/UnrealEd/Classes/Factories/InterchangeReimportHandler.h, строка 41 · prototype

```
int32 UInterchangeReimportHandler::GetPriority() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127277)

<a id="sym-1115138"></a>

## UInterchangeReimportHandler::IsInterchangeFactory

Source/Editor/UnrealEd/Classes/Factories/InterchangeReimportHandler.h, строка 43 · function

```
bool UInterchangeReimportHandler::IsInterchangeFactory() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-1115139"></a>

## ULevelFactory::FactoryCreateText

Source/Editor/UnrealEd/Classes/Factories/LevelFactory.h, строка 21 · prototype

```
UObject * ULevelFactory::FactoryCreateText(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126972)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115140"></a>

## ULevelFactory::LevelFactoryCreateText

Source/Editor/UnrealEd/Classes/Factories/LevelFactory.h, строка 24 · prototype

```
UObject * ULevelFactory::LevelFactoryCreateText(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn,TArray<AActor * > * OutActors)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126973)

<a id="sym-1115141"></a>

## UDEPRECATED_LightWeightInstanceFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/LightWeightInstanceFactory.h, строка 18 · prototype

```
bool UDEPRECATED_LightWeightInstanceFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127281)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115142"></a>

## UDEPRECATED_LightWeightInstanceFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/LightWeightInstanceFactory.h, строка 19 · prototype

```
UObject * UDEPRECATED_LightWeightInstanceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127282)

<a id="sym-1115143"></a>

## UMaterialFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/MaterialFactoryNew.h, строка 24 · prototype

```
UObject * UMaterialFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126948)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115144"></a>

## UMaterialFactoryNew::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/MaterialFactoryNew.h, строка 25 · prototype

```
bool UMaterialFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126949)

<a id="sym-1115145"></a>

## UMaterialFunctionFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/MaterialFunctionFactoryNew.h, строка 20 · prototype

```
UObject * UMaterialFunctionFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126958)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115146"></a>

## UMaterialFunctionInstanceFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/MaterialFunctionInstanceFactory.h, строка 19 · prototype

```
UObject * UMaterialFunctionInstanceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126964)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115147"></a>

## UMaterialFunctionMaterialLayerInstanceFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/MaterialFunctionInstanceFactory.h, строка 29 · prototype

```
UObject * UMaterialFunctionMaterialLayerInstanceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126966)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115148"></a>

## UMaterialFunctionMaterialLayerInstanceFactory::GetDefaultNewAssetName

Source/Editor/UnrealEd/Classes/Factories/MaterialFunctionInstanceFactory.h, строка 30 · function

```
FString UMaterialFunctionMaterialLayerInstanceFactory::GetDefaultNewAssetName() const
```

AST · строки 30–33

```
32 Возвращает FString(TEXT("NewMaterialLayerInstance"))
```

<a id="sym-1115149"></a>

## UMaterialFunctionMaterialLayerBlendInstanceFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/MaterialFunctionInstanceFactory.h, строка 44 · prototype

```
UObject * UMaterialFunctionMaterialLayerBlendInstanceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126968)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115150"></a>

## UMaterialFunctionMaterialLayerBlendInstanceFactory::GetDefaultNewAssetName

Source/Editor/UnrealEd/Classes/Factories/MaterialFunctionInstanceFactory.h, строка 45 · function

```
FString UMaterialFunctionMaterialLayerBlendInstanceFactory::GetDefaultNewAssetName() const
```

AST · строки 45–48

```
47 Возвращает FString(TEXT("NewMaterialLayerBlendInstance"))
```

<a id="sym-1115151"></a>

## UMaterialFunctionMaterialLayerBlendFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/MaterialFunctionMaterialLayerBlendFactory.h, строка 20 · prototype

```
UObject * UMaterialFunctionMaterialLayerBlendFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126962)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115152"></a>

## UMaterialFunctionMaterialLayerBlendFactory::GetDefaultNewAssetName

Source/Editor/UnrealEd/Classes/Factories/MaterialFunctionMaterialLayerBlendFactory.h, строка 21 · function

```
FString UMaterialFunctionMaterialLayerBlendFactory::GetDefaultNewAssetName() const
```

AST · строки 21–24

```
23 Возвращает FString(TEXT("NewMaterialLayerBlend"))
```

<a id="sym-1115153"></a>

## UMaterialFunctionMaterialLayerFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/MaterialFunctionMaterialLayerFactory.h, строка 20 · prototype

```
UObject * UMaterialFunctionMaterialLayerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126960)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115154"></a>

## UMaterialFunctionMaterialLayerFactory::GetDefaultNewAssetName

Source/Editor/UnrealEd/Classes/Factories/MaterialFunctionMaterialLayerFactory.h, строка 21 · function

```
FString UMaterialFunctionMaterialLayerFactory::GetDefaultNewAssetName() const
```

AST · строки 21–24

```
23 Возвращает FString(TEXT("NewMaterialLayer"))
```

<a id="sym-1115155"></a>

## UMaterialImportHelpers::FindExistingMaterialFromSearchLocation

Source/Editor/UnrealEd/Classes/Factories/MaterialImportHelpers.h, строка 35 · prototype

```
UMaterialInterface * UMaterialImportHelpers::FindExistingMaterialFromSearchLocation(const FString & MaterialFullName,const FString & BasePackagePath,EMaterialSearchLocation SearchLocation,FText & OutError)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127283)

<a id="sym-1115156"></a>

## UMaterialImportHelpers::FindExistingMaterial

Source/Editor/UnrealEd/Classes/Factories/MaterialImportHelpers.h, строка 38 · prototype

```
UMaterialInterface * UMaterialImportHelpers::FindExistingMaterial(const FString & BasePath,const FString & MaterialFullName,const bool bRecursivePaths,FText & OutError)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127284)

<a id="sym-1115157"></a>

## UMaterialInstanceConstantFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/MaterialInstanceConstantFactoryNew.h, строка 23 · prototype

```
UObject * UMaterialInstanceConstantFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126945)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115158"></a>

## UMaterialInstanceConstantFactoryNew::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/MaterialInstanceConstantFactoryNew.h, строка 24 · prototype

```
bool UMaterialInstanceConstantFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126946)

<a id="sym-1115159"></a>

## UMaterialParameterCollectionFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/MaterialParameterCollectionFactoryNew.h, строка 20 · prototype

```
UObject * UMaterialParameterCollectionFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126970)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115160"></a>

## UMeshDeformerCollectionFactory::UMeshDeformerCollectionFactory

Source/Editor/UnrealEd/Classes/Factories/MeshDeformerCollectionFactory.h, строка 15 · prototype

```
UMeshDeformerCollectionFactory::UMeshDeformerCollectionFactory()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127285)

<a id="sym-1115161"></a>

## UMeshDeformerCollectionFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/MeshDeformerCollectionFactory.h, строка 18 · prototype

```
UObject * UMeshDeformerCollectionFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127286)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1115162"></a>

## UMeshDeformerCollectionFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/MeshDeformerCollectionFactory.h, строка 19 · prototype

```
FText UMeshDeformerCollectionFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127287)

<a id="sym-1115163"></a>

## UMeshDeformerCollectionFactory::GetToolTip

Source/Editor/UnrealEd/Classes/Factories/MeshDeformerCollectionFactory.h, строка 20 · prototype

```
FText UMeshDeformerCollectionFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127288)

<a id="sym-1115164"></a>

## UMeshDeformerCollectionFactory::GetMenuCategories

Source/Editor/UnrealEd/Classes/Factories/MeshDeformerCollectionFactory.h, строка 21 · prototype

```
uint32 UMeshDeformerCollectionFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127289)

<a id="sym-1115165"></a>

## UMeshDeformerCollectionFactory::GetMenuCategorySubMenus

Source/Editor/UnrealEd/Classes/Factories/MeshDeformerCollectionFactory.h, строка 22 · prototype

```
const TArray<FText> & UMeshDeformerCollectionFactory::GetMenuCategorySubMenus() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127290)

<a id="sym-1115166"></a>

## UMirrorTableFindReplaceExpressions::UMirrorTableFindReplaceExpressions

Source/Editor/UnrealEd/Classes/Factories/MirrorDataTableFactory.h, строка 17 · prototype

```
UMirrorTableFindReplaceExpressions::UMirrorTableFindReplaceExpressions(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127305)

<a id="sym-1115167"></a>

## UMirrorDataTableFactory::UMirrorDataTableFactory

Source/Editor/UnrealEd/Classes/Factories/MirrorDataTableFactory.h, строка 28 · prototype

```
UMirrorDataTableFactory::UMirrorDataTableFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127306)

<a id="sym-1115168"></a>

## UMirrorDataTableFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/MirrorDataTableFactory.h, строка 41 · prototype

```
bool UMirrorDataTableFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127311)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115169"></a>

## UMirrorDataTableFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/MirrorDataTableFactory.h, строка 42 · prototype

```
UObject * UMirrorDataTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127308)

<a id="sym-1115170"></a>

## UMirrorDataTableFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/MirrorDataTableFactory.h, строка 46 · prototype

```
FText UMirrorDataTableFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127309)

Комментарий исходника

```
Returns the name of the factory for menus
```

<a id="sym-1115171"></a>

## UMirrorDataTableFactory::GetMenuCategories

Source/Editor/UnrealEd/Classes/Factories/MirrorDataTableFactory.h, строка 49 · prototype

```
uint32 UMirrorDataTableFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127310)

Комментарий исходника

```
When shown in menus, this is the category containing this factory. Return type is a BitFlag mask using EAssetTypeCategories.
```

<a id="sym-1115172"></a>

## UMirrorDataTableFactory::OnWindowUserActionDelegate

Source/Editor/UnrealEd/Classes/Factories/MirrorDataTableFactory.h, строка 52 · prototype

```
void UMirrorDataTableFactory::OnWindowUserActionDelegate(bool bCreate,USkeleton * InSkeleton,UMirrorTableFindReplaceExpressions * InFindReplaceExpressions,const UScriptStruct * InResultStruct)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127312)

<a id="sym-1115173"></a>

## UMirrorDataTableFactory::MakeNewMirrorDataTable

Source/Editor/UnrealEd/Classes/Factories/MirrorDataTableFactory.h, строка 53 · prototype

```
UMirrorDataTable * UMirrorDataTableFactory::MakeNewMirrorDataTable(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127307)

<a id="sym-1115174"></a>

## UModelFactory::FactoryCreateText

Source/Editor/UnrealEd/Classes/Factories/ModelFactory.h, строка 21 · prototype

```
UObject * UModelFactory::FactoryCreateText(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126980)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115175"></a>

## UNeuralProfileFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/NeuralProfileFactory.h, строка 16 · prototype

```
UObject * UNeuralProfileFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127206)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115176"></a>

## UObjectLibraryFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/ObjectLibraryFactory.h, строка 16 · prototype

```
UObject * UObjectLibraryFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127171)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115177"></a>

## UPackFactory::FactoryCreateBinary

Source/Editor/UnrealEd/Classes/Factories/PackFactory.h, строка 19 · prototype

```
UObject * UPackFactory::FactoryCreateBinary(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127322)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115178"></a>

## UPackageFactory::FactoryCreateText

Source/Editor/UnrealEd/Classes/Factories/PackageFactory.h, строка 21 · prototype

```
UObject * UPackageFactory::FactoryCreateText(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126976)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115179"></a>

## UParticleSystemFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/ParticleSystemFactoryNew.h, строка 21 · prototype

```
UObject * UParticleSystemFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126982)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115180"></a>

## UPhysicalMaterialFactoryNew::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/PhysicalMaterialFactoryNew.h, строка 26 · prototype

```
bool UPhysicalMaterialFactoryNew::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126987)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115181"></a>

## UPhysicalMaterialFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/PhysicalMaterialFactoryNew.h, строка 27 · prototype

```
UObject * UPhysicalMaterialFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126988)

<a id="sym-1115182"></a>

## UPhysicalMaterialMaskFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/PhysicalMaterialMaskFactory.h, строка 27 · prototype

```
bool UPhysicalMaterialMaskFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126990)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115183"></a>

## UPhysicalMaterialMaskFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/PhysicalMaterialMaskFactory.h, строка 28 · prototype

```
UObject * UPhysicalMaterialMaskFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126991)

<a id="sym-1115184"></a>

## UPhysicalMaterialMaskFactory::CanReimport

Source/Editor/UnrealEd/Classes/Factories/PhysicalMaterialMaskFactory.h, строка 32 · prototype

```
bool UPhysicalMaterialMaskFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126992)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115185"></a>

## UPhysicalMaterialMaskFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/PhysicalMaterialMaskFactory.h, строка 33 · prototype

```
void UPhysicalMaterialMaskFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126993)

<a id="sym-1115186"></a>

## UPhysicalMaterialMaskFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/PhysicalMaterialMaskFactory.h, строка 34 · prototype

```
EReimportResult::Type UPhysicalMaterialMaskFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126994)

<a id="sym-1115187"></a>

## UPhysicalMaterialMaskFactory::GetPriority

Source/Editor/UnrealEd/Classes/Factories/PhysicalMaterialMaskFactory.h, строка 35 · prototype

```
int32 UPhysicalMaterialMaskFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126995)

<a id="sym-1115188"></a>

## UPhysicsAssetFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/PhysicsAssetFactory.h, строка 23 · prototype

```
bool UPhysicsAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127324)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-1115189"></a>

## UPhysicsAssetFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/PhysicsAssetFactory.h, строка 24 · prototype

```
UObject * UPhysicsAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127325)

<a id="sym-1115190"></a>

## UPhysicsAssetFactory::CreatePhysicsAssetFromMesh

Source/Editor/UnrealEd/Classes/Factories/PhysicsAssetFactory.h, строка 27 · prototype

```
UObject * UPhysicsAssetFactory::CreatePhysicsAssetFromMesh(FName InAssetName,UObject * InParent,USkeletalMesh * SkelMesh,bool bSetToMesh)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127327)

Комментарий исходника

```
Create a physics asset from a skeletal mesh
```

<a id="sym-1115191"></a>

## UPhysicsAssetFactory::OnTargetSkeletalMeshSelected

Source/Editor/UnrealEd/Classes/Factories/PhysicsAssetFactory.h, строка 30 · prototype

```
void UPhysicsAssetFactory::OnTargetSkeletalMeshSelected(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127326)

<a id="sym-1115192"></a>

## UPolysFactory::FactoryCreateText

Source/Editor/UnrealEd/Classes/Factories/PolysFactory.h, строка 21 · prototype

```
UObject * UPolysFactory::FactoryCreateText(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126978)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115193"></a>

## UPoseAssetFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/PoseAssetFactory.h, строка 43 · prototype

```
bool UPoseAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127336)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115194"></a>

## UPoseAssetFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/PoseAssetFactory.h, строка 44 · prototype

```
UObject * UPoseAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127337)

<a id="sym-1115195"></a>

## UPoseAssetFactory::OnWindowUserActionDelegate

Source/Editor/UnrealEd/Classes/Factories/PoseAssetFactory.h, строка 48 · prototype

```
void UPoseAssetFactory::OnWindowUserActionDelegate(bool bCreate,UAnimSequence * InSequence,const TArray<FString> & InPoseNames)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127338)

<a id="sym-1115196"></a>

## UPreviewMeshCollectionFactory::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/PreviewMeshCollectionFactory.h, строка 20 · function

```
bool UPreviewMeshCollectionFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1115197"></a>

## UPreviewMeshCollectionFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/PreviewMeshCollectionFactory.h, строка 21 · prototype

```
FText UPreviewMeshCollectionFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127214)

<a id="sym-1115198"></a>

## UPreviewMeshCollectionFactory::GetToolTip

Source/Editor/UnrealEd/Classes/Factories/PreviewMeshCollectionFactory.h, строка 22 · prototype

```
FText UPreviewMeshCollectionFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127215)

<a id="sym-1115199"></a>

## UPreviewMeshCollectionFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/PreviewMeshCollectionFactory.h, строка 23 · prototype

```
UObject * UPreviewMeshCollectionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127217)

<a id="sym-1115200"></a>

## UPreviewMeshCollectionFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/PreviewMeshCollectionFactory.h, строка 24 · prototype

```
bool UPreviewMeshCollectionFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127216)

<a id="sym-1115201"></a>

## UReimportCurveFactory::CanReimport

Source/Editor/UnrealEd/Classes/Factories/ReimportCurveFactory.h, строка 18 · prototype

```
bool UReimportCurveFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126907)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115202"></a>

## UReimportCurveFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/ReimportCurveFactory.h, строка 19 · prototype

```
void UReimportCurveFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126908)

<a id="sym-1115203"></a>

## UReimportCurveFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/ReimportCurveFactory.h, строка 20 · prototype

```
EReimportResult::Type UReimportCurveFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126909)

<a id="sym-1115204"></a>

## UReimportCurveFactory::GetPriority

Source/Editor/UnrealEd/Classes/Factories/ReimportCurveFactory.h, строка 21 · prototype

```
int32 UReimportCurveFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126910)

<a id="sym-1115205"></a>

## UReimportCurveTableFactory::CanReimport

Source/Editor/UnrealEd/Classes/Factories/ReimportCurveTableFactory.h, строка 17 · prototype

```
bool UReimportCurveTableFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126902)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115206"></a>

## UReimportCurveTableFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/ReimportCurveTableFactory.h, строка 18 · prototype

```
void UReimportCurveTableFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126903)

<a id="sym-1115207"></a>

## UReimportCurveTableFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/ReimportCurveTableFactory.h, строка 19 · prototype

```
EReimportResult::Type UReimportCurveTableFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126904)

<a id="sym-1115208"></a>

## UReimportCurveTableFactory::GetPriority

Source/Editor/UnrealEd/Classes/Factories/ReimportCurveTableFactory.h, строка 20 · prototype

```
int32 UReimportCurveTableFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126905)

<a id="sym-1115209"></a>

## UReimportDataTableFactory::FactoryCanImport

Source/Editor/UnrealEd/Classes/Factories/ReimportDataTableFactory.h, строка 17 · prototype

```
bool UReimportDataTableFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126896)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115210"></a>

## UReimportDataTableFactory::CanReimport

Source/Editor/UnrealEd/Classes/Factories/ReimportDataTableFactory.h, строка 18 · prototype

```
bool UReimportDataTableFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126897)

<a id="sym-1115211"></a>

## UReimportDataTableFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/ReimportDataTableFactory.h, строка 19 · prototype

```
void UReimportDataTableFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126898)

<a id="sym-1115212"></a>

## UReimportDataTableFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/ReimportDataTableFactory.h, строка 20 · prototype

```
EReimportResult::Type UReimportDataTableFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126899)

<a id="sym-1115213"></a>

## UReimportDataTableFactory::GetPriority

Source/Editor/UnrealEd/Classes/Factories/ReimportDataTableFactory.h, строка 21 · prototype

```
int32 UReimportDataTableFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126900)

<a id="sym-1115214"></a>

## UReimportFbxAnimSequenceFactory::CanReimport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxAnimSequenceFactory.h, строка 22 · prototype

```
bool UReimportFbxAnimSequenceFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127122)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115215"></a>

## UReimportFbxAnimSequenceFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxAnimSequenceFactory.h, строка 23 · prototype

```
void UReimportFbxAnimSequenceFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127123)

<a id="sym-1115216"></a>

## UReimportFbxAnimSequenceFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxAnimSequenceFactory.h, строка 24 · prototype

```
EReimportResult::Type UReimportFbxAnimSequenceFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127124)

<a id="sym-1115217"></a>

## UReimportFbxAnimSequenceFactory::GetPriority

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxAnimSequenceFactory.h, строка 25 · prototype

```
int32 UReimportFbxAnimSequenceFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127125)

<a id="sym-1115218"></a>

## UReimportFbxAnimSequenceFactory::PostImportCleanUp

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxAnimSequenceFactory.h, строка 26 · function

```
void UReimportFbxAnimSequenceFactory::PostImportCleanUp()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает CleanUp()
```

<a id="sym-1115219"></a>

## UReimportFbxAnimSequenceFactory::FactoryCanImport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxAnimSequenceFactory.h, строка 30 · prototype

```
bool UReimportFbxAnimSequenceFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127121)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115220"></a>

## UReimportFbxAnimSequenceFactory::IsAutomatedImport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxAnimSequenceFactory.h, строка 31 · prototype

```
bool UReimportFbxAnimSequenceFactory::IsAutomatedImport() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127126)

<a id="sym-1115221"></a>

## UReimportFbxSceneFactory::CanReimport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 29 · prototype

```
bool UReimportFbxSceneFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128046)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115222"></a>

## UReimportFbxSceneFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 30 · prototype

```
void UReimportFbxSceneFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128047)

<a id="sym-1115223"></a>

## UReimportFbxSceneFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 31 · prototype

```
EReimportResult::Type UReimportFbxSceneFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128052)

<a id="sym-1115224"></a>

## UReimportFbxSceneFactory::GetPriority

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 32 · prototype

```
int32 UReimportFbxSceneFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128063)

<a id="sym-1115225"></a>

## UReimportFbxSceneFactory::FactoryCanImport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 36 · prototype

```
bool UReimportFbxSceneFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128045)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115226"></a>

## UReimportFbxSceneFactory::ScriptReimportHelper

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 46 · prototype

```
void UReimportFbxSceneFactory::ScriptReimportHelper(UObject * Obj)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128053)

Комментарий исходника

```
Script helper to allow fbx scene reimport from scripted language
@param Obj: type must be one of the following type
UFbxSceneImportData
UStaticMesh, USkeletalMesh, UAnimSequence: It must have been imported with the scene import so the AssetImportData point on a UFbxSceneImportData
```

<a id="sym-1115227"></a>

## UReimportFbxSceneFactory::ReimportStaticMesh

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 49 · prototype

```
EReimportResult::Type UReimportFbxSceneFactory::ReimportStaticMesh(void * VoidFbxImporter,TSharedPtr<FFbxMeshInfo> MeshInfo)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128062)

<a id="sym-1115228"></a>

## UReimportFbxSceneFactory::ReimportSkeletalMesh

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 50 · prototype

```
EReimportResult::Type UReimportFbxSceneFactory::ReimportSkeletalMesh(void * VoidFbxImporter,TSharedPtr<FFbxMeshInfo> MeshInfo)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128061)

<a id="sym-1115229"></a>

## UReimportFbxSceneFactory::ImportStaticMesh

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 51 · prototype

```
EReimportResult::Type UReimportFbxSceneFactory::ImportStaticMesh(void * VoidFbxImporter,TSharedPtr<FFbxMeshInfo> MeshInfo,TSharedPtr<FFbxSceneInfo> SceneInfoPtr)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128060)

<a id="sym-1115230"></a>

## UReimportFbxSceneFactory::ImportSkeletalMesh

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 52 · prototype

```
EReimportResult::Type UReimportFbxSceneFactory::ImportSkeletalMesh(void * VoidRootNodeToImport,void * VoidFbxImporter,TSharedPtr<FFbxMeshInfo> MeshInfo,TSharedPtr<FFbxSceneInfo> SceneInfoPtr)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128059)

<a id="sym-1115231"></a>

## UReimportFbxSceneFactory::UpdateOriginalBluePrint

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 53 · prototype

```
UBlueprint * UReimportFbxSceneFactory::UpdateOriginalBluePrint(FString & BluePrintFullName,void * VoidNodeStatusMapPtr,TSharedPtr<FFbxSceneInfo> SceneInfoPtr,TSharedPtr<FFbxSceneInfo> SceneInfoOriginalPtr,TArray<FAssetData> & AssetDataToDelete)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128058)

<a id="sym-1115232"></a>

## UReimportFbxSceneFactory::RemoveChildNodeRecursively

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 56 · prototype

```
void UReimportFbxSceneFactory::RemoveChildNodeRecursively(USimpleConstructionScript * SimpleConstructionScript,class USCS_Node * ScsNode)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128054)

Комментарий исходника

```
Remove all node from a blueprint SimpleConstructionScript
```

<a id="sym-1115233"></a>

## UReimportFbxSceneFactory::StoreImportedSpecializeComponentData

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 83 · prototype

```
void UReimportFbxSceneFactory::StoreImportedSpecializeComponentData(USceneComponent * SceneComponent,FSpecializeComponentData & SpecializeComponentData,UClass * CurrentNodeComponentClass)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128055)

<a id="sym-1115234"></a>

## UReimportFbxSceneFactory::RestoreImportedSpecializeComponentData

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 84 · prototype

```
void UReimportFbxSceneFactory::RestoreImportedSpecializeComponentData(USceneComponent * SceneComponent,const FSpecializeComponentData & SpecializeComponentData,UClass * CurrentNodeComponentClass)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128056)

<a id="sym-1115235"></a>

## UReimportFbxSceneFactory::RecursivelySetComponentProperties

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSceneFactory.h, строка 86 · prototype

```
void UReimportFbxSceneFactory::RecursivelySetComponentProperties(class USCS_Node * CurrentNode,const TArray<UActorComponent * > & ActorComponents,TArray<FString> ParentNames,bool IsDefaultSceneNode)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128057)

Комментарий исходника

```
This function will serialize the old blueprint component value in the new blueprint re-imported component. But it will not override some data, see FSpecializeComponentData comment.
```

<a id="sym-1115236"></a>

## UReimportFbxSkeletalMeshFactory::CanReimport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSkeletalMeshFactory.h, строка 22 · prototype

```
bool UReimportFbxSkeletalMeshFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127112)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115237"></a>

## UReimportFbxSkeletalMeshFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSkeletalMeshFactory.h, строка 23 · function

```
void UReimportFbxSkeletalMeshFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

Возвращает результат SetReimportPaths с аргументами Obj, NewReimportPaths[0], 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает SetReimportPaths(Obj, NewReimportPaths[0], 0)
```

<a id="sym-1115238"></a>

## UReimportFbxSkeletalMeshFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSkeletalMeshFactory.h, строка 27 · prototype

```
void UReimportFbxSkeletalMeshFactory::SetReimportPaths(UObject * Obj,const FString & NewReimportPath,const int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127113)

<a id="sym-1115239"></a>

## UReimportFbxSkeletalMeshFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSkeletalMeshFactory.h, строка 28 · function

```
EReimportResult::Type UReimportFbxSkeletalMeshFactory::Reimport(UObject * Obj)
```

Возвращает результат Reimport с аргументами Obj, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает Reimport(Obj, INDEX_NONE)
```

<a id="sym-1115240"></a>

## UReimportFbxSkeletalMeshFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSkeletalMeshFactory.h, строка 32 · prototype

```
EReimportResult::Type UReimportFbxSkeletalMeshFactory::Reimport(UObject * Obj,int32 SourceFileIndex)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127114)

<a id="sym-1115241"></a>

## UReimportFbxSkeletalMeshFactory::GetPriority

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSkeletalMeshFactory.h, строка 33 · prototype

```
int32 UReimportFbxSkeletalMeshFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127117)

<a id="sym-1115242"></a>

## UReimportFbxSkeletalMeshFactory::PostImportCleanUp

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSkeletalMeshFactory.h, строка 34 · function

```
void UReimportFbxSkeletalMeshFactory::PostImportCleanUp()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает CleanUp()
```

<a id="sym-1115243"></a>

## UReimportFbxSkeletalMeshFactory::FactoryCanImport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSkeletalMeshFactory.h, строка 38 · prototype

```
bool UReimportFbxSkeletalMeshFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127111)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115244"></a>

## UReimportFbxSkeletalMeshFactory::IsAutomatedImport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxSkeletalMeshFactory.h, строка 39 · prototype

```
bool UReimportFbxSkeletalMeshFactory::IsAutomatedImport() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127118)

<a id="sym-1115245"></a>

## UReimportFbxStaticMeshFactory::CanReimport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxStaticMeshFactory.h, строка 22 · prototype

```
bool UReimportFbxStaticMeshFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127105)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115246"></a>

## UReimportFbxStaticMeshFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxStaticMeshFactory.h, строка 23 · prototype

```
void UReimportFbxStaticMeshFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127106)

<a id="sym-1115247"></a>

## UReimportFbxStaticMeshFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxStaticMeshFactory.h, строка 24 · prototype

```
EReimportResult::Type UReimportFbxStaticMeshFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127107)

<a id="sym-1115248"></a>

## UReimportFbxStaticMeshFactory::GetPriority

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxStaticMeshFactory.h, строка 25 · prototype

```
int32 UReimportFbxStaticMeshFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127108)

<a id="sym-1115249"></a>

## UReimportFbxStaticMeshFactory::PostImportCleanUp

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxStaticMeshFactory.h, строка 26 · function

```
void UReimportFbxStaticMeshFactory::PostImportCleanUp()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает CleanUp()
```

<a id="sym-1115250"></a>

## UReimportFbxStaticMeshFactory::FactoryCanImport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxStaticMeshFactory.h, строка 30 · prototype

```
bool UReimportFbxStaticMeshFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127104)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115251"></a>

## UReimportFbxStaticMeshFactory::IsAutomatedImport

Source/Editor/UnrealEd/Classes/Factories/ReimportFbxStaticMeshFactory.h, строка 31 · prototype

```
bool UReimportFbxStaticMeshFactory::IsAutomatedImport() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127109)

<a id="sym-1115252"></a>

## UReimportTextureFactory::CanReimport

Source/Editor/UnrealEd/Classes/Factories/ReimportTextureFactory.h, строка 28 · prototype

```
bool UReimportTextureFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127098)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115253"></a>

## UReimportTextureFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/ReimportTextureFactory.h, строка 29 · prototype

```
void UReimportTextureFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127099)

<a id="sym-1115254"></a>

## UReimportTextureFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/ReimportTextureFactory.h, строка 30 · prototype

```
EReimportResult::Type UReimportTextureFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127100)

<a id="sym-1115255"></a>

## UReimportTextureFactory::GetPriority

Source/Editor/UnrealEd/Classes/Factories/ReimportTextureFactory.h, строка 31 · prototype

```
int32 UReimportTextureFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127101)

<a id="sym-1115256"></a>

## UReimportTextureFactory::IsAutomatedImport

Source/Editor/UnrealEd/Classes/Factories/ReimportTextureFactory.h, строка 35 · prototype

```
bool UReimportTextureFactory::IsAutomatedImport() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127102)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115257"></a>

## UReimportTextureFactory::CreateTexture2D

Source/Editor/UnrealEd/Classes/Factories/ReimportTextureFactory.h, строка 40 · prototype

```
UTexture2D * UReimportTextureFactory::CreateTexture2D(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127096)

Комментарий исходника

```
~ Begin UTextureFactory Interface
```

<a id="sym-1115258"></a>

## UReimportTextureFactory::CreateTextureCube

Source/Editor/UnrealEd/Classes/Factories/ReimportTextureFactory.h, строка 41 · prototype

```
UTextureCube * UReimportTextureFactory::CreateTextureCube(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127097)

<a id="sym-1115259"></a>

## UReimportVectorFieldStaticFactory::CanReimport

Source/Editor/UnrealEd/Classes/Factories/ReimportVectorFieldStaticFactory.h, строка 21 · prototype

```
bool UReimportVectorFieldStaticFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127444)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115260"></a>

## UReimportVectorFieldStaticFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/ReimportVectorFieldStaticFactory.h, строка 22 · prototype

```
void UReimportVectorFieldStaticFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127445)

<a id="sym-1115261"></a>

## UReimportVectorFieldStaticFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/ReimportVectorFieldStaticFactory.h, строка 23 · prototype

```
EReimportResult::Type UReimportVectorFieldStaticFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127446)

<a id="sym-1115262"></a>

## UReimportVectorFieldStaticFactory::GetPriority

Source/Editor/UnrealEd/Classes/Factories/ReimportVectorFieldStaticFactory.h, строка 24 · prototype

```
int32 UReimportVectorFieldStaticFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127447)

<a id="sym-1115263"></a>

## USceneImportFactory::ImportsAssets

Source/Editor/UnrealEd/Classes/Factories/SceneImportFactory.h, строка 22 · function

```
bool USceneImportFactory::ImportsAssets() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–25

```
24 Возвращает false
```

<a id="sym-1115264"></a>

## USkeletonFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/SkeletonFactory.h, строка 27 · prototype

```
bool USkeletonFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127340)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115265"></a>

## USkeletonFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/SkeletonFactory.h, строка 28 · prototype

```
UObject * USkeletonFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127341)

<a id="sym-1115266"></a>

## USkeletonFactory::OnTargetSkeletalMeshSelected

Source/Editor/UnrealEd/Classes/Factories/SkeletonFactory.h, строка 32 · prototype

```
void USkeletonFactory::OnTargetSkeletalMeshSelected(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127342)

<a id="sym-1115267"></a>

## USlateBrushAssetFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/SlateBrushAssetFactory.h, строка 21 · prototype

```
FText USlateBrushAssetFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127344)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115268"></a>

## USlateBrushAssetFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/SlateBrushAssetFactory.h, строка 22 · prototype

```
bool USlateBrushAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127345)

<a id="sym-1115269"></a>

## USlateBrushAssetFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/SlateBrushAssetFactory.h, строка 23 · prototype

```
UObject * USlateBrushAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127346)

<a id="sym-1115270"></a>

## USlateWidgetStyleAssetFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/SlateWidgetStyleAssetFactory.h, строка 22 · prototype

```
FText USlateWidgetStyleAssetFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127350)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115271"></a>

## USlateWidgetStyleAssetFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/SlateWidgetStyleAssetFactory.h, строка 23 · prototype

```
bool USlateWidgetStyleAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127351)

<a id="sym-1115272"></a>

## USlateWidgetStyleAssetFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/SlateWidgetStyleAssetFactory.h, строка 24 · prototype

```
UObject * USlateWidgetStyleAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127352)

<a id="sym-1115273"></a>

## USparseVolumeTextureMaterialFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/SparseVolumeTextureMaterialFactory.h, строка 26 · prototype

```
UObject * USparseVolumeTextureMaterialFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127354)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115274"></a>

## USparseVolumeTextureMaterialInstanceFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/SparseVolumeTextureMaterialFactory.h, строка 42 · prototype

```
UObject * USparseVolumeTextureMaterialInstanceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127356)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115275"></a>

## USpecularProfileFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/SpecularProfileFactory.h, строка 16 · prototype

```
UObject * USpecularProfileFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127204)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115276"></a>

## UStringTableFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/StringTableFactory.h, строка 16 · prototype

```
UObject * UStringTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127212)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115277"></a>

## UStructureFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/StructureFactory.h, строка 16 · prototype

```
UObject * UStructureFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127190)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115278"></a>

## USubUVAnimationFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/SubUVAnimationFactory.h, строка 24 · prototype

```
UObject * USubUVAnimationFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126984)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1115279"></a>

## USubUVAnimationFactory::GetMenuCategories

Source/Editor/UnrealEd/Classes/Factories/SubUVAnimationFactory.h, строка 25 · prototype

```
uint32 USubUVAnimationFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126985)

<a id="sym-1115280"></a>

## USubsurfaceProfileFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/SubsurfaceProfileFactory.h, строка 17 · prototype

```
UObject * USubsurfaceProfileFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127202)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115281"></a>

## UTexture2DArrayFactory::CanCreateNew

Source/Editor/UnrealEd/Classes/Factories/Texture2DArrayFactory.h, строка 22 · prototype

```
bool UTexture2DArrayFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127417)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115282"></a>

## UTexture2DArrayFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/Texture2DArrayFactory.h, строка 23 · prototype

```
FText UTexture2DArrayFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127415)

<a id="sym-1115283"></a>

## UTexture2DArrayFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/Texture2DArrayFactory.h, строка 24 · prototype

```
bool UTexture2DArrayFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127416)

<a id="sym-1115284"></a>

## UTexture2DArrayFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/Texture2DArrayFactory.h, строка 25 · prototype

```
UObject * UTexture2DArrayFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127418)

<a id="sym-1115285"></a>

## UTexture2DArrayFactory::CheckArrayTexturesCompatibility

Source/Editor/UnrealEd/Classes/Factories/Texture2DArrayFactory.h, строка 28 · prototype

```
bool UTexture2DArrayFactory::CheckArrayTexturesCompatibility()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127419)

<a id="sym-1115286"></a>

## UTexture2DArrayThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/Factories/Texture2dArrayThumbnailRenderer.h, строка 21 · prototype

```
void UTexture2DArrayThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134387)

Комментарий исходника

```
Begin UThumbnailRenderer Interface
```

<a id="sym-1115287"></a>

## UTexture2DArrayThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/Factories/Texture2dArrayThumbnailRenderer.h, строка 22 · prototype

```
void UTexture2DArrayThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134388)

<a id="sym-1115288"></a>

## UTexture2DFactoryNew::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/Texture2dFactoryNew.h, строка 27 · prototype

```
bool UTexture2DFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126942)

<a id="sym-1115289"></a>

## UTexture2DFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/Texture2dFactoryNew.h, строка 28 · prototype

```
UObject * UTexture2DFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126943)

<a id="sym-1115290"></a>

## UTextureCubeArrayFactory::CanCreateNew

Source/Editor/UnrealEd/Classes/Factories/TextureCubeArrayFactory.h, строка 22 · prototype

```
bool UTextureCubeArrayFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127423)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115291"></a>

## UTextureCubeArrayFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/TextureCubeArrayFactory.h, строка 23 · prototype

```
FText UTextureCubeArrayFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127421)

<a id="sym-1115292"></a>

## UTextureCubeArrayFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/TextureCubeArrayFactory.h, строка 24 · prototype

```
bool UTextureCubeArrayFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127422)

<a id="sym-1115293"></a>

## UTextureCubeArrayFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/TextureCubeArrayFactory.h, строка 25 · prototype

```
UObject * UTextureCubeArrayFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127424)

<a id="sym-1115294"></a>

## UTextureCubeArrayFactory::CheckArrayTexturesCompatibility

Source/Editor/UnrealEd/Classes/Factories/TextureCubeArrayFactory.h, строка 28 · prototype

```
bool UTextureCubeArrayFactory::CheckArrayTexturesCompatibility()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127425)

<a id="sym-1115295"></a>

## UTextureCubeArrayThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/Factories/TextureCubeArrayThumbnailRenderer.h, строка 21 · prototype

```
void UTextureCubeArrayThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134390)

Комментарий исходника

```
Begin UThumbnailRenderer Interface
```

<a id="sym-1115296"></a>

## UTextureCubeArrayThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/Factories/TextureCubeArrayThumbnailRenderer.h, строка 22 · prototype

```
void UTextureCubeArrayThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134391)

<a id="sym-1115297"></a>

## UTextureCubeThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/Factories/TextureCubeThumbnailRenderer.h, строка 25 · prototype

```
void UTextureCubeThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134393)

Комментарий исходника

```
~ Begin UThumbnailRenderer Interface
```

<a id="sym-1115298"></a>

## UTextureCubeThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/Factories/TextureCubeThumbnailRenderer.h, строка 26 · prototype

```
void UTextureCubeThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134394)

<a id="sym-1115299"></a>

## FImportImage::Init2DWithParams

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 27 · prototype

```
void FImportImage::Init2DWithParams(int32 InSizeX,int32 InSizeY,ETextureSourceFormat InFormat,bool InSRGB)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127021)

<a id="sym-1115300"></a>

## FImportImage::GetMipSize

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 29 · prototype

```
int64 FImportImage::GetMipSize(int32 InMipIndex) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127022)

<a id="sym-1115301"></a>

## FImportImage::GetMipData

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 30 · prototype

```
void * FImportImage::GetMipData(int32 InMipIndex)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127023)

<a id="sym-1115302"></a>

## UTextureFactory::UTextureFactory

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 160 · prototype

```
UTextureFactory::UTextureFactory(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1128.md#sym-1127013)

<a id="sym-1115303"></a>

## UTextureFactory::PostInitProperties

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 163 · prototype

```
void UTextureFactory::PostInitProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127016)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115304"></a>

## UTextureFactory::DoesSupportClass

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 167 · prototype

```
bool UTextureFactory::DoesSupportClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127028)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115305"></a>

## UTextureFactory::FactoryCreateBinary

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 168 · prototype

```
UObject * UTextureFactory::FactoryCreateBinary(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127029)

<a id="sym-1115306"></a>

## UTextureFactory::FactoryCanImport

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 169 · prototype

```
bool UTextureFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127014)

<a id="sym-1115307"></a>

## UTextureFactory::GetImportSettingsParser

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 170 · prototype

```
IImportSettingsParser * UTextureFactory::GetImportSettingsParser()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127032)

<a id="sym-1115308"></a>

## UTextureFactory::ParseFromJson

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 175 · prototype

```
void UTextureFactory::ParseFromJson(TSharedRef<class FJsonObject> ImportSettingsJson)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127033)

Комментарий исходника

```
IImportSettingsParser interface
```

<a id="sym-1115309"></a>

## UTextureFactory::CreateTexture2D

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 179 · prototype

```
UTexture2D * UTextureFactory::CreateTexture2D(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127017)

Комментарий исходника

```
Create a texture given the appropriate input parameters
```

<a id="sym-1115310"></a>

## UTextureFactory::CreateTextureCube

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 180 · prototype

```
UTextureCube * UTextureFactory::CreateTextureCube(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127018)

<a id="sym-1115311"></a>

## UTextureFactory::CreateTexture2DArray

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 181 · prototype

```
UTexture2DArray * UTextureFactory::CreateTexture2DArray(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127019)

<a id="sym-1115312"></a>

## UTextureFactory::SuppressImportOverwriteDialog

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 186 · prototype

```
void UTextureFactory::SuppressImportOverwriteDialog(bool bOverwriteExistingSettings=false)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127020)

Комментарий исходника

```
Suppresses the dialog box that, when importing over an existing texture, asks if the users wishes to overwrite its settings.
This is primarily for reimporting textures.
```

<a id="sym-1115313"></a>

## UTextureFactory::InitializeFromT3DTextureDataText

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 198 · prototype

```
bool UTextureFactory::InitializeFromT3DTextureDataText(UTexture * InTexture,const FString & Text,FFeedbackContext * Warn)
```

Комментарий исходника

```
Initializes the given texture from the TextureData text block supplied.
The TextureData text block is assumed to have been generated by the UTextureExporterT3D.

@param	InTexture	The texture to initialize
@param	Text		The texture data text generated by the TextureExporterT3D
@param	Warn		Where to send warnings/errors

@return	bool		true if successful, false if not
```

<a id="sym-1115314"></a>

## UTextureFactory::InitializeFromT3DTexture2DDataText

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 201 · prototype

```
bool UTextureFactory::InitializeFromT3DTexture2DDataText(UTexture2D * InTexture2D,const TCHAR * & Buffer,FFeedbackContext * Warn)
```

Комментарий исходника

```
@todo document
```

<a id="sym-1115315"></a>

## UTextureFactory::FindCubeMapFace

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 204 · prototype

```
void UTextureFactory::FindCubeMapFace(const FString & ParsedText,const FString & FaceString,UTextureCube & TextureCube,UTexture2D * & TextureFace)
```

Комментарий исходника

```
@todo document
```

<a id="sym-1115316"></a>

## UTextureFactory::InitializeFromT3DTextureCubeDataText

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 207 · prototype

```
bool UTextureFactory::InitializeFromT3DTextureCubeDataText(UTextureCube * InTextureCube,const TCHAR * & Buffer,FFeedbackContext * Warn)
```

Комментарий исходника

```
@todo document
```

<a id="sym-1115317"></a>

## UTextureFactory::IsImportResolutionValid

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 230 · prototype

```
bool UTextureFactory::IsImportResolutionValid(int64 Width,int64 Height,bool bAllowNonPowerOfTwo,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127031)

Комментарий исходника

```
Tests if the given height and width specify a supported texture resolution to import; Can optionally check if the height/width are powers of two

@param	Width					The width of an imported texture whose validity should be checked
@param	Height					The height of an imported texture whose validity should be checked
@param	bAllowNonPowerOfTwo		Whether or not non-power-of-two textures are allowed
@param	Warn					Where to send warnings/errors

@return	bool					true if the given height/width represent a supported texture resolution, false if not
```

<a id="sym-1115318"></a>

## UTextureFactory::FRIEND_ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 242 · prototype

```
UTextureFactory::FRIEND_ENUM_CLASS_FLAGS(EImageImportFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1115319"></a>

## UTextureFactory::ImportImage

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 245 · prototype

```
bool UTextureFactory::ImportImage(const uint8 * Buffer,int64 Length,FFeedbackContext * Warn,EImageImportFlags Flags,FImportImage & OutImage)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127024)

Комментарий исходника

```
Import image file into generic image struct, may be easily copied to FTextureSource
```

<a id="sym-1115320"></a>

## UTextureFactory::ImportTexture

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 248 · prototype

```
UTexture * UTextureFactory::ImportTexture(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127027)

Комментарий исходника

```
used by CreateTexture()
```

<a id="sym-1115321"></a>

## UTextureFactory::ImportDDS

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 250 · prototype

```
UTexture * UTextureFactory::ImportDDS(const uint8 * Buffer,int64 Length,UObject * InParent,FName Name,EObjectFlags Flags,EImageImportFlags ImportFlags,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127026)

<a id="sym-1115322"></a>

## UTextureFactory::ImportTextureUDIM

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 252 · prototype

```
UTexture * UTextureFactory::ImportTextureUDIM(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,const TCHAR * Type,const TMap<int32,FString> & UDIMIndexToFile,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127025)

<a id="sym-1115323"></a>

## UTextureFactory::ApplyAutoImportSettings

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 255 · prototype

```
void UTextureFactory::ApplyAutoImportSettings(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127030)

Комментарий исходника

```
Applies import settings directly to the texture after import
```

<a id="sym-1115324"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 261 · prototype

```
ENUM_CLASS_FLAGS(UTextureFactory::EImageImportFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1115325"></a>

## UUDIMTextureFunctionLibrary::MakeUDIMVirtualTextureFromTexture2Ds

Source/Editor/UnrealEd/Classes/Factories/TextureFactory.h, строка 278 · prototype

```
UTexture2D * UUDIMTextureFunctionLibrary::MakeUDIMVirtualTextureFromTexture2Ds(FString OutputPathName,const TArray<UTexture2D * > & SourceTextures,const TArray<FIntPoint> & BlockCoords,bool bKeepExistingSettings=false,bool bCheckOutAndSave=false)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127222)

Комментарий исходника

```
Make a UDIM virtual texture from a list of regular 2D textures
@param OutputPathName			Path name of the UDIM texture (e.g. /Game/MyTexture)
@param SourceTextures			List of regular 2D textures to be packed into the atlas
@param BlockCoords			Coordinates of the corresponding texture in the atlas
@param bKeepExistingSettings	Whether to keep existing settings if a texture with the same path name exists. Otherwise, settings will be copied from the first source texture
@param bCheckOutAndSave		Whether to check out and save the UDIM texture
@return UTexture2D*			Pointer to the UDIM texture or null if failed
```

<a id="sym-1115326"></a>

## UTextureRenderTarget2DArrayFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/TextureRenderTarget2DArrayFactoryNew.h, строка 36 · prototype

```
UObject * UTextureRenderTarget2DArrayFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127004)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115327"></a>

## UTextureRenderTargetCubeFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/TextureRenderTargetCubeFactoryNew.h, строка 29 · prototype

```
UObject * UTextureRenderTargetCubeFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127006)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115328"></a>

## UTextureRenderTargetFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/TextureRenderTargetFactoryNew.h, строка 33 · prototype

```
UObject * UTextureRenderTargetFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126997)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115329"></a>

## UTextureRenderTargetVolumeFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/TextureRenderTargetVolumeFactoryNew.h, строка 37 · prototype

```
UObject * UTextureRenderTargetVolumeFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127008)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115330"></a>

## UToonProfileFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/ToonProfileFactory.h, строка 16 · prototype

```
UObject * UToonProfileFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127208)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115331"></a>

## UTouchInterfaceFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/TouchInterfaceFactory.h, строка 17 · prototype

```
UObject * UTouchInterfaceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127210)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115332"></a>

## UTransformProviderDataFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/TransformProviderFactory.h, строка 21 · prototype

```
bool UTransformProviderDataFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127430)

<a id="sym-1115333"></a>

## UTransformProviderDataFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/TransformProviderFactory.h, строка 22 · prototype

```
UObject * UTransformProviderDataFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127431)

<a id="sym-1115334"></a>

## UTrueTypeFontFactory::PostInitProperties

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 36 · prototype

```
void UTrueTypeFontFactory::PostInitProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127379)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115335"></a>

## UTrueTypeFontFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 40 · prototype

```
bool UTrueTypeFontFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127381)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115336"></a>

## UTrueTypeFontFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 41 · prototype

```
UObject * UTrueTypeFontFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127382)

<a id="sym-1115337"></a>

## UTrueTypeFontFactory::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 42 · function

```
bool UTrueTypeFontFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–46

```
45 Возвращает false
```

<a id="sym-1115338"></a>

## UTrueTypeFontFactory::CanReimport

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 50 · prototype

```
bool UTrueTypeFontFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127383)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1115339"></a>

## UTrueTypeFontFactory::SetReimportPaths

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 51 · prototype

```
void UTrueTypeFontFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127384)

<a id="sym-1115340"></a>

## UTrueTypeFontFactory::Reimport

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 52 · prototype

```
EReimportResult::Type UTrueTypeFontFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127385)

<a id="sym-1115341"></a>

## UTrueTypeFontFactory::GetPriority

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 53 · prototype

```
int32 UTrueTypeFontFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127386)

<a id="sym-1115342"></a>

## UTrueTypeFontFactory::SetupFontImportOptions

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 57 · prototype

```
void UTrueTypeFontFactory::SetupFontImportOptions()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127380)

Комментарий исходника

```
Creates the import options structure for this font
```

<a id="sym-1115343"></a>

## UTrueTypeFontFactory::CreateTextureFromDC

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 70 · prototype

```
UTexture2D * UTrueTypeFontFactory::CreateTextureFromDC(UFont * Font,Windows::HDC dc,int32 BitmapWidth,int32 BitmapHeight,int32 TextureNum)
```

Комментарий исходника

```
Win32 Platform Only: Creates a single font texture using the Windows GDI

@param Font (In/Out) The font we're operating with
@param dc The device context configured to paint this font
@param RowHeight Height of a font row in pixels
@param TextureNum The current texture index

@return Returns the newly created texture, if successful, otherwise NULL
```

<a id="sym-1115344"></a>

## UTrueTypeFontFactory::LoadFontFace

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 74 · prototype

```
void * UTrueTypeFontFactory::LoadFontFace(void * FTLibrary,int32 Height,FFeedbackContext * Warn,void ** OutFontData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1128.md#sym-1127408) · [вариант 2](symbols-1128.md#sym-1127409) · [вариант 3](symbols-1128.md#sym-1127410)

<a id="sym-1115345"></a>

## UTrueTypeFontFactory::CreateTextureFromBitmap

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 75 · prototype

```
UTexture2D * UTrueTypeFontFactory::CreateTextureFromBitmap(UFont * Font,uint8 * BitmapData,int32 BitmapWidth,int32 BitmapHeight,int32 TextureNum)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127411)

<a id="sym-1115346"></a>

## UTrueTypeFontFactory::CreateFontTexture

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 76 · prototype

```
bool UTrueTypeFontFactory::CreateFontTexture(UFont * Font,FFeedbackContext * Warn,const int32 NumResolutions,const int32 CharsPerPage,const TMap<TCHAR,TCHAR> & InverseMap,const TArray<float> & ResHeights)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1128.md#sym-1127406) · [вариант 2](symbols-1128.md#sym-1127412)

<a id="sym-1115347"></a>

## UTrueTypeFontFactory::FindBitmapFontFile

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 80 · prototype

```
FString UTrueTypeFontFactory::FindBitmapFontFile()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127407)

<a id="sym-1115348"></a>

## UTrueTypeFontFactory::ImportTrueTypeFont

Source/Editor/UnrealEd/Classes/Factories/TrueTypeFontFactory.h, строка 93 · prototype

```
bool UTrueTypeFontFactory::ImportTrueTypeFont(UFont * Font,FFeedbackContext * Warn,const int32 NumResolutions,const TArray<float> & ResHeights)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127413)

Комментарий исходника

```
Windows/Mac Platform Only: Imports a TrueType font

@param Font (In/Out) The font object that we're importing into
@param Warn Feedback context for displaying warnings and errors
@param NumResolutions Number of resolution pages we should generate 
@param ResHeights Font height for each resolution (one array entry per resolution)

@return true if successful
```

<a id="sym-1115349"></a>

## UUIMaterialFactoryNew::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/UIMaterialFactoryNew.h, строка 20 · prototype

```
FText UUIMaterialFactoryNew::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126951)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115350"></a>

## UUIMaterialFactoryNew::GetMenuCategories

Source/Editor/UnrealEd/Classes/Factories/UIMaterialFactoryNew.h, строка 21 · prototype

```
uint32 UUIMaterialFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126952)

<a id="sym-1115351"></a>

## UUIMaterialFactoryNew::GetToolTip

Source/Editor/UnrealEd/Classes/Factories/UIMaterialFactoryNew.h, строка 22 · prototype

```
FText UUIMaterialFactoryNew::GetToolTip() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126953)

<a id="sym-1115352"></a>

## UUIMaterialFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/UIMaterialFactoryNew.h, строка 23 · prototype

```
UObject * UUIMaterialFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126954)

<a id="sym-1115353"></a>

## UUIMaterialFactoryNew::ShouldShowInNewMenu

Source/Editor/UnrealEd/Classes/Factories/UIMaterialFactoryNew.h, строка 24 · prototype

```
bool UUIMaterialFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126955)

<a id="sym-1115354"></a>

## UUIMaterialFactoryNew::GetDefaultNewAssetName

Source/Editor/UnrealEd/Classes/Factories/UIMaterialFactoryNew.h, строка 25 · prototype

```
FString UUIMaterialFactoryNew::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126956)

<a id="sym-1115355"></a>

## UVariableFrameStrippingSettingsFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/VariableFrameStrippingSettingsFactory.h, строка 15 · prototype

```
UObject * UVariableFrameStrippingSettingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127433)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115356"></a>

## UVectorFieldStaticFactory::FactoryCreateBinary

Source/Editor/UnrealEd/Classes/Factories/VectorFieldStaticFactory.h, строка 21 · prototype

```
UObject * UVectorFieldStaticFactory::FactoryCreateBinary(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127441)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115357"></a>

## UVectorFieldStaticFactory::FactoryCanImport

Source/Editor/UnrealEd/Classes/Factories/VectorFieldStaticFactory.h, строка 22 · prototype

```
bool UVectorFieldStaticFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127442)

<a id="sym-1115358"></a>

## UVolumeTextureFactory::GetDisplayName

Source/Editor/UnrealEd/Classes/Factories/VolumeTextureFactory.h, строка 21 · prototype

```
FText UVolumeTextureFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127451)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115359"></a>

## UVolumeTextureFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/VolumeTextureFactory.h, строка 22 · prototype

```
bool UVolumeTextureFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127452)

<a id="sym-1115360"></a>

## UVolumeTextureFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/VolumeTextureFactory.h, строка 23 · prototype

```
UObject * UVolumeTextureFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127453)

<a id="sym-1115361"></a>

## UWorldFactory::ConfigureProperties

Source/Editor/UnrealEd/Classes/Factories/WorldFactory.h, строка 29 · prototype

```
bool UWorldFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127455)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1115362"></a>

## UWorldFactory::FactoryCreateNew

Source/Editor/UnrealEd/Classes/Factories/WorldFactory.h, строка 30 · prototype

```
UObject * UWorldFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127456)

<a id="sym-1115363"></a>

## UWorldFactory::GetToolTip

Source/Editor/UnrealEd/Classes/Factories/WorldFactory.h, строка 31 · prototype

```
FText UWorldFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127457)

<a id="sym-1115364"></a>

## UWorldFactory::GetToolTipDocumentationPage

Source/Editor/UnrealEd/Classes/Factories/WorldFactory.h, строка 32 · prototype

```
FString UWorldFactory::GetToolTipDocumentationPage() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127458)

<a id="sym-1115365"></a>

## UWorldFactory::GetToolTipDocumentationExcerpt

Source/Editor/UnrealEd/Classes/Factories/WorldFactory.h, строка 33 · prototype

```
FString UWorldFactory::GetToolTipDocumentationExcerpt() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127459)

<a id="sym-1115366"></a>

## UDEditorDoubleVectorParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorDoubleVectorParameterValue.h, строка 19 · function

```
FName UDEditorDoubleVectorParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "Double Vector Parameter Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("Double Vector Parameter Values")
```

<a id="sym-1115367"></a>

## UDEditorDoubleVectorParameterValue::GetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorDoubleVectorParameterValue.h, строка 21 · function

```
bool UDEditorDoubleVectorParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 21–26

```
23 Вызывает UDEditorParameterValue::GetValue(OutResult)
24 Записывает в OutResult.Value значение ParameterValue
25 Возвращает true
```

<a id="sym-1115368"></a>

## UDEditorDoubleVectorParameterValue::SetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorDoubleVectorParameterValue.h, строка 28 · function

```
bool UDEditorDoubleVectorParameterValue::SetValue(const FMaterialParameterValue & Value)
```

AST · строки 28–36

```
30 Если (Value.Type == EMaterialParameterType::DoubleVector)
32   Записывает в ParameterValue значение Value.AsVector4d()
33   Возвращает true
35 Возвращает false
```

<a id="sym-1115369"></a>

## FDFontParameters::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorFontParameterValue.h, строка 14 · prototype

```
FDFontParameters::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115370"></a>

## UDEditorFontParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorFontParameterValue.h, строка 31 · function

```
FName UDEditorFontParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "Font Parameter Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("Font Parameter Values")
```

<a id="sym-1115371"></a>

## UDEditorFontParameterValue::GetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorFontParameterValue.h, строка 33 · function

```
bool UDEditorFontParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 33–38

```
35 Вызывает UDEditorParameterValue::GetValue(OutResult)
36 Записывает в OutResult.Value значение FMaterialParameterValue(ParameterValue.FontValue, ParameterValue.FontPage)
37 Возвращает true
```

<a id="sym-1115372"></a>

## UDEditorFontParameterValue::SetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorFontParameterValue.h, строка 40 · function

```
bool UDEditorFontParameterValue::SetValue(const FMaterialParameterValue & Value)
```

AST · строки 40–49

```
42 Если (Value.Type == EMaterialParameterType::Font)
44   Записывает в ParameterValue.FontValue значение Value.Font.Value
45   Записывает в ParameterValue.FontPage значение Value.Font.Page
46   Возвращает true
48 Возвращает false
```

<a id="sym-1115373"></a>

## UDEditorMaterialLayersParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorMaterialLayersParameterValue.h, строка 20 · function

```
FName UDEditorMaterialLayersParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "Material Layers Parameter Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("Material Layers Parameter Values")
```

<a id="sym-1115374"></a>

## UDEditorParameterCollectionParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorParameterCollectionParameterValue.h, строка 18 · function

```
FName UDEditorParameterCollectionParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "Parameter Collection Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("Parameter Collection Values")
```

<a id="sym-1115375"></a>

## UDEditorParameterCollectionParameterValue::GetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorParameterCollectionParameterValue.h, строка 20 · function

```
bool UDEditorParameterCollectionParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 20–25

```
22 Вызывает UDEditorParameterValue::GetValue(OutResult)
23 Записывает в OutResult.Value значение ParameterValue
24 Возвращает true
```

<a id="sym-1115376"></a>

## UDEditorParameterCollectionParameterValue::SetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorParameterCollectionParameterValue.h, строка 27 · function

```
bool UDEditorParameterCollectionParameterValue::SetValue(const FMaterialParameterValue & Value)
```

AST · строки 27–35

```
29 Если (Value.Type == EMaterialParameterType::ParameterCollection)
31   Записывает в ParameterValue значение Value.ParameterCollection
32   Возвращает true
34 Возвращает false
```

<a id="sym-1115377"></a>

## UDEditorParameterValue::Create

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorParameterValue.h, строка 19 · prototype

```
UDEditorParameterValue * UDEditorParameterValue::Create(UObject * Owner,EMaterialParameterType Type,const FMaterialParameterInfo & ParameterInfo,const FMaterialParameterMetadata & Meta)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125745)

<a id="sym-1115378"></a>

## UDEditorParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorParameterValue.h, строка 42 · function

```
FName UDEditorParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "None". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TEXT("None")
```

<a id="sym-1115379"></a>

## UDEditorParameterValue::SetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorParameterValue.h, строка 43 · function

```
bool UDEditorParameterValue::SetValue(const FMaterialParameterValue & Value)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-1115380"></a>

## UDEditorParameterValue::GetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorParameterValue.h, строка 45 · function

```
bool UDEditorParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 45–52

```
47 Записывает в OutResult.Description значение Description
48 Записывает в OutResult.ExpressionGuid значение ExpressionId
49 Записывает в OutResult.SortPriority значение SortPriority
50 Записывает в OutResult.bOverride значение bOverride
51 Возвращает false
```

<a id="sym-1115381"></a>

## UDEditorParameterValue::IsStaticParameter

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorParameterValue.h, строка 54 · function

```
bool UDEditorParameterValue::IsStaticParameter() const
```

AST · строки 54–58

```
56 Объявляет — EMaterialParameterType Type = GetParameterType();
57 Возвращает Type == EMaterialParameterType::StaticSwitch || Type == EMaterialParameterType::StaticComponentMask
```

<a id="sym-1115382"></a>

## UDEditorParameterValue::GetParameterType

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorParameterValue.h, строка 60 · function

```
EMaterialParameterType UDEditorParameterValue::GetParameterType() const
```

AST · строки 60–68

```
62 Объявляет — FMaterialParameterMetadata Result;
63 Если (GetValue(Result))
65   Возвращает Result.Value.Type
67 Возвращает EMaterialParameterType::None
```

<a id="sym-1115383"></a>

## UDEditorRuntimeVirtualTextureParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorRuntimeVirtualTextureParameterValue.h, строка 19 · function

```
FName UDEditorRuntimeVirtualTextureParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "Texture Parameter Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("Texture Parameter Values")
```

<a id="sym-1115384"></a>

## UDEditorRuntimeVirtualTextureParameterValue::GetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorRuntimeVirtualTextureParameterValue.h, строка 21 · function

```
bool UDEditorRuntimeVirtualTextureParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 21–26

```
23 Вызывает UDEditorParameterValue::GetValue(OutResult)
24 Записывает в OutResult.Value значение ParameterValue
25 Возвращает true
```

<a id="sym-1115385"></a>

## UDEditorRuntimeVirtualTextureParameterValue::SetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorRuntimeVirtualTextureParameterValue.h, строка 28 · function

```
bool UDEditorRuntimeVirtualTextureParameterValue::SetValue(const FMaterialParameterValue & Value)
```

AST · строки 28–36

```
30 Если (Value.Type == EMaterialParameterType::RuntimeVirtualTexture)
32   Записывает в ParameterValue значение Value.RuntimeVirtualTexture
33   Возвращает true
35 Возвращает false
```

<a id="sym-1115386"></a>

## UDEditorScalarParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorScalarParameterValue.h, строка 46 · function

```
FName UDEditorScalarParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "Scalar Parameter Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("Scalar Parameter Values")
```

<a id="sym-1115387"></a>

## UDEditorScalarParameterValue::GetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorScalarParameterValue.h, строка 48 · function

```
bool UDEditorScalarParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 48–58

```
50 Вызывает UDEditorParameterValue::GetValue(OutResult)
51 Записывает в OutResult.Value значение ParameterValue
52 Записывает в OutResult.ScalarMin значение SliderMin
53 Записывает в OutResult.ScalarMax значение SliderMax
54 Записывает в OutResult.ScalarCurve значение AtlasData.Curve
55 Записывает в OutResult.ScalarAtlas значение AtlasData.Atlas
56 Записывает в OutResult.bUsedAsAtlasPosition значение AtlasData.bIsUsedAsAtlasPosition
57 Возвращает true
```

<a id="sym-1115388"></a>

## UDEditorScalarParameterValue::SetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorScalarParameterValue.h, строка 60 · function

```
bool UDEditorScalarParameterValue::SetValue(const FMaterialParameterValue & Value)
```

AST · строки 60–68

```
62 Если (Value.Type == EMaterialParameterType::Scalar)
64   Записывает в ParameterValue значение Value.AsScalar()
65   Возвращает true
67 Возвращает false
```

<a id="sym-1115389"></a>

## UDEditorScalarParameterValue::GetAtlasCurvePath

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorScalarParameterValue.h, строка 70 · function

```
FString UDEditorScalarParameterValue::GetAtlasCurvePath() const
```

Возвращает результат AtlasData.Curve.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает AtlasData.Curve.ToString()
```

<a id="sym-1115390"></a>

## UDEditorSparseVolumeTextureParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorSparseVolumeTextureParameterValue.h, строка 19 · function

```
FName UDEditorSparseVolumeTextureParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "Texture Parameter Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("Texture Parameter Values")
```

<a id="sym-1115391"></a>

## UDEditorSparseVolumeTextureParameterValue::GetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorSparseVolumeTextureParameterValue.h, строка 21 · function

```
bool UDEditorSparseVolumeTextureParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 21–26

```
23 Вызывает UDEditorParameterValue::GetValue(OutResult)
24 Записывает в OutResult.Value значение ParameterValue
25 Возвращает true
```

<a id="sym-1115392"></a>

## UDEditorSparseVolumeTextureParameterValue::SetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorSparseVolumeTextureParameterValue.h, строка 28 · function

```
bool UDEditorSparseVolumeTextureParameterValue::SetValue(const FMaterialParameterValue & Value)
```

AST · строки 28–36

```
30 Если (Value.Type == EMaterialParameterType::SparseVolumeTexture)
32   Записывает в ParameterValue значение Value.SparseVolumeTexture
33   Возвращает true
35 Возвращает false
```

<a id="sym-1115393"></a>

## FDComponentMaskParameter::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorStaticComponentMaskParameterValue.h, строка 14 · prototype

```
FDComponentMaskParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115394"></a>

## FDComponentMaskParameter::FDComponentMaskParameter

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorStaticComponentMaskParameterValue.h, строка 31 · function

```
FDComponentMaskParameter::FDComponentMaskParameter(bool InR,bool InG,bool InB,bool InA)
```

AST · строки 31–37

```
31 Инициализирует — : R(InR), G(InG), B(InB), A(InA)
36 Пустое тело функции.
```

<a id="sym-1115395"></a>

## FDComponentMaskParameter::FDComponentMaskParameter

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorStaticComponentMaskParameterValue.h, строка 38 · function

```
FDComponentMaskParameter::FDComponentMaskParameter()
```

AST · строки 38–44

```
38 Инициализирует — : R(false), G(false), B(false), A(false)
43 Пустое тело функции.
```

<a id="sym-1115396"></a>

## UDEditorStaticComponentMaskParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorStaticComponentMaskParameterValue.h, строка 56 · function

```
FName UDEditorStaticComponentMaskParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "Static Component Mask Parameter Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает TEXT("Static Component Mask Parameter Values")
```

<a id="sym-1115397"></a>

## UDEditorStaticComponentMaskParameterValue::GetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorStaticComponentMaskParameterValue.h, строка 58 · function

```
bool UDEditorStaticComponentMaskParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 58–63

```
60 Вызывает UDEditorParameterValue::GetValue(OutResult)
61 Записывает в OutResult.Value значение FMaterialParameterValue(ParameterValue.R, ParameterValue.G, ParameterValue.B, ParameterValue.A)
62 Возвращает true
```

<a id="sym-1115398"></a>

## UDEditorStaticComponentMaskParameterValue::SetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorStaticComponentMaskParameterValue.h, строка 65 · function

```
bool UDEditorStaticComponentMaskParameterValue::SetValue(const FMaterialParameterValue & Value)
```

AST · строки 65–76

```
67 Если (Value.Type == EMaterialParameterType::StaticComponentMask)
69   Записывает в ParameterValue.R значение Value.Bool[0]
70   Записывает в ParameterValue.G значение Value.Bool[1]
71   Записывает в ParameterValue.B значение Value.Bool[2]
72   Записывает в ParameterValue.A значение Value.Bool[3]
73   Возвращает true
75 Возвращает false
```

<a id="sym-1115399"></a>

## UDEditorStaticSwitchParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorStaticSwitchParameterValue.h, строка 19 · function

```
FName UDEditorStaticSwitchParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "Static Switch Parameter Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("Static Switch Parameter Values")
```

<a id="sym-1115400"></a>

## UDEditorStaticSwitchParameterValue::GetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorStaticSwitchParameterValue.h, строка 21 · function

```
bool UDEditorStaticSwitchParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 21–26

```
23 Вызывает UDEditorParameterValue::GetValue(OutResult)
24 Записывает в OutResult.Value значение (bool)ParameterValue
25 Возвращает true
```

<a id="sym-1115401"></a>

## UDEditorStaticSwitchParameterValue::SetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorStaticSwitchParameterValue.h, строка 28 · function

```
bool UDEditorStaticSwitchParameterValue::SetValue(const FMaterialParameterValue & Value)
```

AST · строки 28–36

```
30 Если (Value.Type == EMaterialParameterType::StaticSwitch)
32   Записывает в ParameterValue значение Value.AsStaticSwitch()
33   Возвращает true
35 Возвращает false
```

<a id="sym-1115402"></a>

## UDEditorTextureCollectionParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorTextureCollectionParameterValue.h, строка 18 · function

```
FName UDEditorTextureCollectionParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "Texture Parameter Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("Texture Parameter Values")
```

<a id="sym-1115403"></a>

## UDEditorTextureCollectionParameterValue::GetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorTextureCollectionParameterValue.h, строка 20 · function

```
bool UDEditorTextureCollectionParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 20–25

```
22 Вызывает UDEditorParameterValue::GetValue(OutResult)
23 Записывает в OutResult.Value значение ParameterValue
24 Возвращает true
```

<a id="sym-1115404"></a>

## UDEditorTextureCollectionParameterValue::SetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorTextureCollectionParameterValue.h, строка 27 · function

```
bool UDEditorTextureCollectionParameterValue::SetValue(const FMaterialParameterValue & Value)
```

AST · строки 27–35

```
29 Если (Value.Type == EMaterialParameterType::TextureCollection)
31   Записывает в ParameterValue значение Value.TextureCollection
32   Возвращает true
34 Возвращает false
```

<a id="sym-1115405"></a>

## UDEditorTextureParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorTextureParameterValue.h, строка 22 · function

```
FName UDEditorTextureParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "Texture Parameter Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("Texture Parameter Values")
```

<a id="sym-1115406"></a>

## UDEditorTextureParameterValue::GetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorTextureParameterValue.h, строка 24 · function

```
bool UDEditorTextureParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 24–30

```
26 Вызывает UDEditorParameterValue::GetValue(OutResult)
27 Записывает в OutResult.Value значение ParameterValue
28 Записывает в OutResult.ChannelNames значение ChannelNames
29 Возвращает true
```

<a id="sym-1115407"></a>

## UDEditorTextureParameterValue::SetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorTextureParameterValue.h, строка 32 · function

```
bool UDEditorTextureParameterValue::SetValue(const FMaterialParameterValue & Value)
```

AST · строки 32–40

```
34 Если (Value.Type == EMaterialParameterType::Texture)
36   Записывает в ParameterValue значение Value.Texture
37   Возвращает true
39 Возвращает false
```

<a id="sym-1115408"></a>

## UDEditorVectorParameterValue::GetDefaultGroupName

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorVectorParameterValue.h, строка 28 · function

```
FName UDEditorVectorParameterValue::GetDefaultGroupName() const
```

Возвращает результат TEXT с аргументами "Vector Parameter Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("Vector Parameter Values")
```

<a id="sym-1115409"></a>

## UDEditorVectorParameterValue::GetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorVectorParameterValue.h, строка 30 · function

```
bool UDEditorVectorParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 30–37

```
32 Вызывает UDEditorParameterValue::GetValue(OutResult)
33 Записывает в OutResult.Value значение ParameterValue
34 Записывает в OutResult.bUsedAsChannelMask значение bIsUsedAsChannelMask
35 Записывает в OutResult.ChannelNames значение ChannelNames
36 Возвращает true
```

<a id="sym-1115410"></a>

## UDEditorVectorParameterValue::SetValue

Source/Editor/UnrealEd/Classes/MaterialEditor/DEditorVectorParameterValue.h, строка 39 · function

```
bool UDEditorVectorParameterValue::SetValue(const FMaterialParameterValue & Value)
```

AST · строки 39–47

```
41 Если (Value.Type == EMaterialParameterType::Vector)
43   Записывает в ParameterValue значение Value.AsLinearColor()
44   Возвращает true
46 Возвращает false
```

<a id="sym-1115411"></a>

## FEditorParameterGroup::FEditorParameterGroup

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 30 · function

```
GENERATED_USTRUCT_BODY () FEditorParameterGroup::FEditorParameterGroup()
```

AST · строки 30–33

```
31 Инициализирует — : GroupAssociation(GlobalParameter) , GroupSortPriority(0)
33 Пустое тело функции.
```

<a id="sym-1115412"></a>

## FEditorParameterValue::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 51 · prototype

```
FEditorParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115413"></a>

## FEditorParameterValue::FEditorParameterValue

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 62 · function

```
FEditorParameterValue::FEditorParameterValue()
```

AST · строки 62–65

```
63 Инициализирует — : bOverride(false)
64 Пустое тело функции.
```

<a id="sym-1115414"></a>

## FEditorVectorParameterValue::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 71 · prototype

```
FEditorVectorParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115415"></a>

## FEditorVectorParameterValue::FEditorVectorParameterValue

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 76 · function

```
FEditorVectorParameterValue::FEditorVectorParameterValue()
```

AST · строки 76–79

```
77 Инициализирует — : ParameterValue(ForceInit)
78 Пустое тело функции.
```

<a id="sym-1115416"></a>

## FEditorScalarParameterValue::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 85 · prototype

```
FEditorScalarParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115417"></a>

## FEditorScalarParameterValue::FEditorScalarParameterValue

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 90 · function

```
FEditorScalarParameterValue::FEditorScalarParameterValue()
```

AST · строки 90–93

```
91 Инициализирует — : ParameterValue(0)
92 Пустое тело функции.
```

<a id="sym-1115418"></a>

## FEditorTextureParameterValue::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 99 · prototype

```
FEditorTextureParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115419"></a>

## FEditorTextureParameterValue::FEditorTextureParameterValue

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 104 · function

```
FEditorTextureParameterValue::FEditorTextureParameterValue()
```

AST · строки 104–107

```
105 Инициализирует — : ParameterValue(NULL)
106 Пустое тело функции.
```

<a id="sym-1115420"></a>

## FEditorFontParameterValue::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 113 · prototype

```
FEditorFontParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115421"></a>

## FEditorFontParameterValue::FEditorFontParameterValue

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 121 · function

```
FEditorFontParameterValue::FEditorFontParameterValue()
```

AST · строки 121–125

```
122 Инициализирует — : FontValue(NULL) , FontPage(0)
124 Пустое тело функции.
```

<a id="sym-1115422"></a>

## FEditorMaterialLayersParameterValue::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 131 · prototype

```
FEditorMaterialLayersParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115423"></a>

## FEditorMaterialLayersParameterValue::FEditorMaterialLayersParameterValue

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 136 · function

```
FEditorMaterialLayersParameterValue::FEditorMaterialLayersParameterValue()
```

AST · строки 136–139

```
137 Инициализирует — : FunctionValue(NULL)
138 Пустое тело функции.
```

<a id="sym-1115424"></a>

## FEditorStaticSwitchParameterValue::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 145 · prototype

```
FEditorStaticSwitchParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115425"></a>

## FEditorStaticSwitchParameterValue::FEditorStaticSwitchParameterValue

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 150 · function

```
FEditorStaticSwitchParameterValue::FEditorStaticSwitchParameterValue()
```

AST · строки 150–153

```
151 Инициализирует — : ParameterValue(false)
152 Пустое тело функции.
```

<a id="sym-1115426"></a>

## FEditorStaticSwitchParameterValue::FEditorStaticSwitchParameterValue

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 156 · function

```
FEditorStaticSwitchParameterValue::FEditorStaticSwitchParameterValue(const FStaticSwitchParameter & InParameter)
```

AST · строки 156–163

```
157 Инициализирует — : ParameterValue(InParameter.Value)
160 Записывает в bOverride значение InParameter.bOverride
161 Записывает в ParameterInfo значение InParameter.ParameterInfo
162 Записывает в ExpressionId значение InParameter.ExpressionGUID
```

<a id="sym-1115427"></a>

## FComponentMaskParameter::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 169 · prototype

```
FComponentMaskParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115428"></a>

## FComponentMaskParameter::FComponentMaskParameter

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 183 · function

```
FComponentMaskParameter::FComponentMaskParameter()
```

AST · строки 183–189

```
184 Инициализирует — : R(false) , G(false) , B(false) , A(false)
188 Пустое тело функции.
```

<a id="sym-1115429"></a>

## FComponentMaskParameter::FComponentMaskParameter

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 192 · function

```
FComponentMaskParameter::FComponentMaskParameter(bool InR,bool InG,bool InB,bool InA)
```

AST · строки 192–198

```
192 Инициализирует — : R(InR), G(InG), B(InB), A(InA)
197 Пустое тело функции.
```

<a id="sym-1115430"></a>

## FEditorStaticComponentMaskParameterValue::FEditorStaticComponentMaskParameterValue

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 210 · function

```
FEditorStaticComponentMaskParameterValue::FEditorStaticComponentMaskParameterValue()
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-1115431"></a>

## FEditorStaticComponentMaskParameterValue::FEditorStaticComponentMaskParameterValue

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 211 · function

```
FEditorStaticComponentMaskParameterValue::FEditorStaticComponentMaskParameterValue(const FStaticComponentMaskParameter & InParameter)
```

AST · строки 211–218

```
212 Инициализирует — : ParameterValue(InParameter.R, InParameter.G, InParameter.B, InParameter.A)
215 Записывает в bOverride значение InParameter.bOverride
216 Записывает в ParameterInfo значение InParameter.ParameterInfo
217 Записывает в ExpressionId значение InParameter.ExpressionGUID
```

<a id="sym-1115432"></a>

## FEditorUserSceneTextureOverride::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 224 · prototype

```
FEditorUserSceneTextureOverride::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115433"></a>

## FMaterialEditorPostProcessOverrides::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 236 · prototype

```
FMaterialEditorPostProcessOverrides::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115434"></a>

## UMaterialEditorParameters::GetMaterialInterface

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 273 · function

```
TObjectPtr<UMaterialInterface> UMaterialEditorParameters::GetMaterialInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 273–273

```
273 Возвращает nullptr
```

<a id="sym-1115435"></a>

## UMaterialEditorParameters::GetParentMaterialInterface

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 274 · function

```
TObjectPtr<UMaterialInterface> UMaterialEditorParameters::GetParentMaterialInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 274–274

```
274 Возвращает nullptr
```

<a id="sym-1115436"></a>

## UMaterialEditorParameters::RegenerateArrays

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 288 · function

```
void UMaterialEditorParameters::RegenerateArrays()
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-1115437"></a>

## UMaterialEditorParameters::CleanParameterStack

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 292 · function

```
void UMaterialEditorParameters::CleanParameterStack(int32 Index,EMaterialParameterAssociation MaterialType)
```

AST · строки 292–292

```
292 Пустое тело функции.
```

<a id="sym-1115438"></a>

## UMaterialEditorParameters::ResetOverrides

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 295 · function

```
void UMaterialEditorParameters::ResetOverrides(int32 Index,EMaterialParameterAssociation MaterialType)
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-1115439"></a>

## UMaterialEditorParameters::CopyToSourceInstance

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 298 · function

```
void UMaterialEditorParameters::CopyToSourceInstance(const bool bForceStaticPermutationUpdate=false)
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-1115440"></a>

## UMaterialEditorInstanceConstant::GetEnumerationObject

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 397 · prototype

```
TSoftObjectPtr<UObject> UMaterialEditorInstanceConstant::GetEnumerationObject(int32 Index) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131904)

Комментарий исходника

```
Get enumeration object by index. If nothing is found at the index we also look at parent chain until we find something. Returns a null pointer if nothing is found.
```

<a id="sym-1115441"></a>

## UMaterialEditorInstanceConstant::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 405 · prototype

```
void UMaterialEditorInstanceConstant::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131894)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1115442"></a>

## UMaterialEditorInstanceConstant::PostEditUndo

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 407 · prototype

```
void UMaterialEditorInstanceConstant::PostEditUndo()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131911)

<a id="sym-1115443"></a>

## UMaterialEditorInstanceConstant::RegenerateArrays

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 412 · prototype

```
void UMaterialEditorInstanceConstant::RegenerateArrays()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131898)

Комментарий исходника

```
Regenerates the parameter arrays.
```

<a id="sym-1115444"></a>

## UMaterialEditorInstanceConstant::CleanParameterStack

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 416 · prototype

```
void UMaterialEditorInstanceConstant::CleanParameterStack(int32 Index,EMaterialParameterAssociation MaterialType)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131901)

Комментарий исходника

```
Sets back to zero the overrides for any parameters copied out of the layer stack
```

<a id="sym-1115445"></a>

## UMaterialEditorInstanceConstant::ResetOverrides

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 419 · prototype

```
void UMaterialEditorInstanceConstant::ResetOverrides(int32 Index,EMaterialParameterAssociation MaterialType)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131902)

Комментарий исходника

```
Copies the overrides for any parameters copied out of the layer stack from the layer or blend
```

<a id="sym-1115446"></a>

## UMaterialEditorInstanceConstant::ClearInvalidParameterOverrides

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 422 · prototype

```
void UMaterialEditorInstanceConstant::ClearInvalidParameterOverrides()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131903)

Комментарий исходника

```
Arrays and clears parameters no longer valid (e.g. curve atlases). It has the potential effect of regenerating parameter arrays.
```

<a id="sym-1115447"></a>

## UMaterialEditorInstanceConstant::CopyToSourceInstance

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 426 · prototype

```
void UMaterialEditorInstanceConstant::CopyToSourceInstance(const bool bForceStaticPermutationUpdate=false)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131905)

Комментарий исходника

```
Copies the parameter array values back to the source instance.
```

<a id="sym-1115448"></a>

## UMaterialEditorInstanceConstant::ApplySourceFunctionChanges

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 428 · prototype

```
void UMaterialEditorInstanceConstant::ApplySourceFunctionChanges()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131906)

<a id="sym-1115449"></a>

## UMaterialEditorInstanceConstant::SetSourceInstance

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 435 · prototype

```
void UMaterialEditorInstanceConstant::SetSourceInstance(UMaterialInstanceConstant * MaterialInterface)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131907)

Комментарий исходника

```
Sets the source instance for this object and regenerates arrays. 

@param MaterialInterface		Instance to use as the source for this material editor instance.
```

<a id="sym-1115450"></a>

## UMaterialEditorInstanceConstant::CopyBasePropertiesFromParent

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 437 · prototype

```
void UMaterialEditorInstanceConstant::CopyBasePropertiesFromParent()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131910)

<a id="sym-1115451"></a>

## UMaterialEditorInstanceConstant::SetSourceFunction

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 439 · prototype

```
void UMaterialEditorInstanceConstant::SetSourceFunction(UMaterialFunctionInstance * MaterialFunction)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131908)

<a id="sym-1115452"></a>

## UMaterialEditorInstanceConstant::UpdateSourceInstanceParent

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 444 · prototype

```
void UMaterialEditorInstanceConstant::UpdateSourceInstanceParent()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131909)

Комментарий исходника

```
Update the source instance parent to match this
```

<a id="sym-1115453"></a>

## UMaterialEditorInstanceConstant::GetParameterGroup

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 451 · prototype

```
FEditorParameterGroup & UMaterialEditorInstanceConstant::GetParameterGroup(FName & ParameterGroup)
```

Комментарий исходника

```
Returns group for parameter. Creates one if needed. 

@param ParameterGroup		Name to be looked for.
```

<a id="sym-1115454"></a>

## UMaterialEditorInstanceConstant::AssignParameterToGroup

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 458 · prototype

```
void UMaterialEditorInstanceConstant::AssignParameterToGroup(UDEditorParameterValue * ParameterValue,const FName & GroupName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131895)

Комментарий исходника

```
Creates/adds value to group retrieved from parent material . 

@param ParameterValue		Current data to be grouped
@param GroupName				Name of the group
```

<a id="sym-1115455"></a>

## UMaterialEditorInstanceConstant::GetMaterialInterface

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 460 · prototype

```
TObjectPtr<UMaterialInterface> UMaterialEditorInstanceConstant::GetMaterialInterface()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131896)

<a id="sym-1115456"></a>

## UMaterialEditorInstanceConstant::GetParentMaterialInterface

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorInstanceConstant.h, строка 461 · prototype

```
TObjectPtr<UMaterialInterface> UMaterialEditorInstanceConstant::GetParentMaterialInterface()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131897)

<a id="sym-1115457"></a>

## UMaterialEditorMeshComponent::CalcBounds

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorMeshComponent.h, строка 17 · prototype

```
FBoxSphereBounds UMaterialEditorMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130956)

Комментарий исходника

```
USceneComponent Interface
```

<a id="sym-1115458"></a>

## UMaterialEditorPreviewParameters::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorPreviewParameters.h, строка 45 · prototype

```
void UMaterialEditorPreviewParameters::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131884)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1115459"></a>

## UMaterialEditorPreviewParameters::PostEditUndo

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorPreviewParameters.h, строка 47 · prototype

```
void UMaterialEditorPreviewParameters::PostEditUndo()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131892)

<a id="sym-1115460"></a>

## UMaterialEditorPreviewParameters::RegenerateArrays

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorPreviewParameters.h, строка 52 · prototype

```
void UMaterialEditorPreviewParameters::RegenerateArrays()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131886)

Комментарий исходника

```
Regenerates the parameter arrays.
```

<a id="sym-1115461"></a>

## UMaterialEditorPreviewParameters::GetMaterialInterface

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorPreviewParameters.h, строка 54 · prototype

```
TObjectPtr<UMaterialInterface> UMaterialEditorPreviewParameters::GetMaterialInterface()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131889)

<a id="sym-1115462"></a>

## UMaterialEditorPreviewParameters::CopyToSourceInstance

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorPreviewParameters.h, строка 58 · prototype

```
void UMaterialEditorPreviewParameters::CopyToSourceInstance(const bool bForceStaticPermutationUpdate=false)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131890)

Комментарий исходника

```
Copies the parameter array values back to the source instance.
```

<a id="sym-1115463"></a>

## UMaterialEditorPreviewParameters::ApplySourceFunctionChanges

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorPreviewParameters.h, строка 60 · prototype

```
void UMaterialEditorPreviewParameters::ApplySourceFunctionChanges()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131891)

<a id="sym-1115464"></a>

## UMaterialEditorPreviewParameters::AssignParameterToGroup

Source/Editor/UnrealEd/Classes/MaterialEditor/MaterialEditorPreviewParameters.h, строка 68 · prototype

```
void UMaterialEditorPreviewParameters::AssignParameterToGroup(UDEditorParameterValue * ParameterValue,const FName & GroupName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131885)

Комментарий исходника

```
Creates/adds value to group retrieved from parent material .

@param ParameterValue		Current data to be grouped
@param GroupName			Name of the group
```

<a id="sym-1115465"></a>

## UPreviewMaterial::AllocateResource

Source/Editor/UnrealEd/Classes/MaterialEditor/PreviewMaterial.h, строка 17 · prototype

```
FMaterialResource * UPreviewMaterial::AllocateResource()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131881)

Комментарий исходника

```
~ Begin UMaterial Interface.
```

<a id="sym-1115466"></a>

## UPreviewMaterial::IsAsset

Source/Editor/UnrealEd/Classes/MaterialEditor/PreviewMaterial.h, строка 18 · function

```
bool UPreviewMaterial::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-1115467"></a>

## UPreviewMaterial::GetUsageFlags

Source/Editor/UnrealEd/Classes/MaterialEditor/PreviewMaterial.h, строка 19 · prototype

```
uint32 UPreviewMaterial::GetUsageFlags() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131882)

<a id="sym-1115468"></a>

## UPreviewMaterial::GetUsageByFlag

Source/Editor/UnrealEd/Classes/MaterialEditor/PreviewMaterial.h, строка 20 · prototype

```
bool UPreviewMaterial::GetUsageByFlag(EMaterialUsage Usage) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131883)

<a id="sym-1115469"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 16 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FRealtimeStateGetter)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRealtimeStateGetter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1115470"></a>

## DECLARE_DELEGATE

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 17 · prototype

```
DECLARE_DELEGATE(FSetMaterialDirty)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetMaterialDirty). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1115471"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 18 · prototype

```
DECLARE_DELEGATE_OneParam(FToggleExpressionCollapsed,UMaterialExpression *)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FToggleExpressionCollapsed,UMaterialExpression *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1115472"></a>

## FMaterialInputInfo::FMaterialInputInfo

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 26 · function

```
FMaterialInputInfo::FMaterialInputInfo()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1115473"></a>

## FMaterialInputInfo::FMaterialInputInfo

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 31 · function

```
FMaterialInputInfo::FMaterialInputInfo(const FText & InName,EMaterialProperty InProperty,const FText & InToolTip)
```

AST · строки 31–36

```
32 Инициализирует — : Name( InName ) , Property( InProperty ) , ToolTip( InToolTip )
35 Пустое тело функции.
```

<a id="sym-1115474"></a>

## FMaterialInputInfo::GetExpressionInput

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 38 · function

```
FExpressionInput & FMaterialInputInfo::GetExpressionInput(UMaterial * Material) const
```

Границы Ctags · строки 38–48

```
40 Вызывает check(Material)
42 Объявляет — auto Ret = Material->GetExpressionInputForProperty(Property);
45 Вызывает check(Ret)
47 Возвращает *Ret
```

<a id="sym-1115475"></a>

## FMaterialInputInfo::IsVisiblePin

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 50 · function

```
bool FMaterialInputInfo::IsVisiblePin(const UMaterial * Material,bool bIgnoreMaterialAttributes=false) const
```

AST · строки 50–131

```
52 Если (!Material->IsPropertySupported(Property) && !bIgnoreMaterialAttributes)
54   Возвращает false
57 Объявляет — const bool bSubstrateEnabled = Substrate::IsSubstrateEnabled();
58 Объявляет — const bool bSubstrateHiddenMaterialConversion = Substrate::IsHiddenMaterialAssetConversionEnabled();
59 Объявляет — const bool bFrontMaterialConnected = Material->HasSubstrateFrontMaterialConnected();
60 Объявляет — const bool bShowAsSubstrate = bSubstrateEnabled && (!bSubstrateHiddenMaterialConversion || bFrontMaterialConnected);
62 Если (!bSubstrateEnabled && Property == MP_FrontMaterial)
64   Возвращает false
67 Если (Material->bUseMaterialAttributes && !bIgnoreMaterialAttributes)
71   Возвращает Property == MP_MaterialAttributes || (Property == MP_FrontMaterial && Substrate::IsSubstrateEnabled())
73 Иначе
73   Если ( Material->IsUIMaterial() )
75     Если (bSubstrateEnabled && bSubstrateHiddenMaterialConversion && Property == MP_FrontMaterial)
77       Возвращает true
79     Если (bShowAsSubstrate)
81       Если (Property == MP_FrontMaterial || Property == MP_Opacity || Property == MP_OpacityMask || Property == MP_WorldPositionOffset)
83         Возвращает true
86     Иначе
88       Если (Property == MP_EmissiveColor || Property == MP_Opacity || Property == MP_OpacityMask || Property == MP_WorldPositionOffset)
90         Возвращает true
94     Если (Property >= MP_CustomizedUVs0 && Property <= MP_CustomizedUVs7)
96       Возвращает (Property - MP_CustomizedUVs0) < Material->NumCustomizedUVs
99     Возвращает false
102   Иначе
104     Если (Property == MP_MaterialAttributes)
106       Возвращает false
109     Если (Property >= MP_CustomizedUVs0 && Property <= MP_CustomizedUVs7)
111       Возвращает (Property - MP_CustomizedUVs0) < Material->NumCustomizedUVs
114     Если (bShowAsSubstrate)
117       Возвращает Property == MP_Opacity || Property == MP_OpacityMask || Property == MP_WorldPositionOffset || Property == MP_AmbientOcclusion || Property == MP_Refraction || Property == MP_PixelDepthOffset || Property == MP_FrontMaterial || Property == MP_SurfaceThickness || Property == MP_Displacement
129     Возвращает true
```

<a id="sym-1115476"></a>

## FMaterialInputInfo::GetName

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 133 · function

```
const FText & FMaterialInputInfo::GetName() const
```

Границы Ctags · строки 133–133

```
133 Возвращает Name
```

<a id="sym-1115477"></a>

## FMaterialInputInfo::GetProperty

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 135 · function

```
EMaterialProperty FMaterialInputInfo::GetProperty() const
```

AST · строки 135–135

```
135 Возвращает Property
```

<a id="sym-1115478"></a>

## FMaterialInputInfo::GetToolTip

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 137 · function

```
const FText & FMaterialInputInfo::GetToolTip() const
```

Границы Ctags · строки 137–137

```
137 Возвращает ToolTip
```

<a id="sym-1115479"></a>

## UMaterialGraph::NotifyGraphChanged

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 187 · prototype

```
void UMaterialGraph::NotifyGraphChanged()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130978)

Комментарий исходника

```
~ Begin UEdGraph interface
```

<a id="sym-1115480"></a>

## UMaterialGraph::NotifyGraphChanged

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 189 · prototype

```
void UMaterialGraph::NotifyGraphChanged(const FEdGraphEditAction & Action)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130977)

<a id="sym-1115481"></a>

## UMaterialGraph::UMaterialGraph

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 193 · prototype

```
UMaterialGraph::UMaterialGraph()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130958)

<a id="sym-1115482"></a>

## UMaterialGraph::UMaterialGraph

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 194 · prototype

```
UMaterialGraph::UMaterialGraph(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130959)

<a id="sym-1115483"></a>

## UMaterialGraph::~UMaterialGraph

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 195 · prototype

```
UMaterialGraph::~UMaterialGraph()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130960)

<a id="sym-1115484"></a>

## UMaterialGraph::RebuildGraph

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 200 · prototype

```
void UMaterialGraph::RebuildGraph()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130961)

Комментарий исходника

```
Completely rebuild the graph from the material, removing all old nodes
```

<a id="sym-1115485"></a>

## UMaterialGraph::AddExpression

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 209 · prototype

```
class:UMaterialGraphNode * UMaterialGraph::AddExpression(UMaterialExpression * Expression,bool bUserInvoked)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130966)

Комментарий исходника

```
Add an Expression to the Graph

@param	Expression	Expression to add

@return	UMaterialGraphNode*	Newly created Graph node to represent expression
```

<a id="sym-1115486"></a>

## UMaterialGraph::AddComment

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 219 · prototype

```
class:UMaterialGraphNode_Comment * UMaterialGraph::AddComment(UMaterialExpressionComment * Comment,bool bIsUserInvoked=false)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130967)

Комментарий исходника

```
Add a Comment to the Graph

@param	Comment			Comment to add
@param	bIsUserInvoked	Whether the comment has just been created by the user via the UI

@return	UMaterialGraphNode_Comment*	Newly created Graph node to represent comment
```

<a id="sym-1115487"></a>

## UMaterialGraph::AddSubGraph

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 228 · prototype

```
UMaterialGraph * UMaterialGraph::AddSubGraph(UMaterialExpression * InSubgraphExpression)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130968)

Комментарий исходника

```
Add a Subgraph to the Graph

@param	InSubgraphExpression, expression that will represent the new subgraph in this graph.

@return	UMaterialGraph* Newly created subgraph
```

<a id="sym-1115488"></a>

## UMaterialGraph::LinkGraphNodesFromMaterial

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 231 · prototype

```
void UMaterialGraph::LinkGraphNodesFromMaterial()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130969)

Комментарий исходника

```
Link all of the Graph nodes using the Material's connections
```

<a id="sym-1115489"></a>

## UMaterialGraph::LinkMaterialExpressionsFromGraph

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 234 · prototype

```
void UMaterialGraph::LinkMaterialExpressionsFromGraph()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130972)

Комментарий исходника

```
Link the Material using the Graph node's connections
```

<a id="sym-1115490"></a>

## UMaterialGraph::IsInputActive

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 241 · prototype

```
bool UMaterialGraph::IsInputActive(class UEdGraphPin * GraphPin) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130973)

Комментарий исходника

```
Check whether a material input should be marked as active

@param	GraphPin	Pin representing the material input
```

<a id="sym-1115491"></a>

## UMaterialGraph::GetInputIndexForProperty

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 244 · prototype

```
int32 UMaterialGraph::GetInputIndexForProperty(EMaterialProperty Property) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130974)

Комментарий исходника

```
Returns the input index associated with the given property
```

<a id="sym-1115492"></a>

## UMaterialGraph::GetUnusedExpressions

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 251 · prototype

```
void UMaterialGraph::GetUnusedExpressions(TArray<class UEdGraphNode * > & UnusedNodes) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130976)

Комментарий исходника

```
Get a list of nodes representing expressions that are not used in the Material

@param	UnusedNodes	Array to contain nodes representing unused expressions
```

<a id="sym-1115493"></a>

## UMaterialGraph::GetUnusedMaterialExpressions

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 260 · prototype

```
void UMaterialGraph::GetUnusedMaterialExpressions(UMaterial * Material,TArray<UMaterialExpression * > & OutUnused)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130975)

Комментарий исходника

```
Get a list of expressions not reachable from any material output. Does not require an
open editor and can be called headlessly via UMaterialEditingLibrary.

@param	Material	The Material to query.
@param	OutUnused	Array to contain unused expressions.
```

<a id="sym-1115494"></a>

## UMaterialGraph::UpdatePinTypes

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 262 · prototype

```
void UMaterialGraph::UpdatePinTypes()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130964)

<a id="sym-1115495"></a>

## UMaterialGraph::GetMaterialOrFunction

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 264 · function

```
UObject * UMaterialGraph::GetMaterialOrFunction() const
```

AST · строки 264–264

```
264 Возвращает MaterialFunction ? (UObject*)MaterialFunction : Material
```

<a id="sym-1115496"></a>

## UMaterialGraph::RemoveAllNodes

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 270 · prototype

```
void UMaterialGraph::RemoveAllNodes()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130979)

Комментарий исходника

```
Remove all Nodes from the graph
```

<a id="sym-1115497"></a>

## UMaterialGraph::RebuildGraphInternal

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 272 · prototype

```
void UMaterialGraph::RebuildGraphInternal(const TMap<UMaterialExpression *,TArray<UMaterialExpression * >> & SubgraphExpressionMap,const TMap<UMaterialExpression *,TArray<UMaterialExpressionComment * >> & SubgraphCommentMap)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130965)

<a id="sym-1115498"></a>

## UMaterialGraph::GetValidOutputIndex

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraph.h, строка 279 · prototype

```
int32 UMaterialGraph::GetValidOutputIndex(FExpressionInput * Input) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130980)

Комментарий исходника

```
Gets a valid output index, matching mask values if necessary

@param	Input	Input we are finding an output index for
```

<a id="sym-1115499"></a>

## UMaterialGraphNode::PostCopyNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 43 · prototype

```
void UMaterialGraphNode::PostCopyNode()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130982)

Комментарий исходника

```
Fix up the node's owner after being copied
```

<a id="sym-1115500"></a>

## UMaterialGraphNode::GetExpressionPreview

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 46 · prototype

```
FMaterialRenderProxy * UMaterialGraphNode::GetExpressionPreview()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130983)

Комментарий исходника

```
Get the expression preview for this node
```

<a id="sym-1115501"></a>

## UMaterialGraphNode::RecreateAndLinkNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 49 · prototype

```
void UMaterialGraphNode::RecreateAndLinkNode()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130984)

Комментарий исходника

```
Recreate this node's pins and relink the Graph from the Material
```

<a id="sym-1115502"></a>

## UMaterialGraphNode::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 55 · prototype

```
void UMaterialGraphNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130985)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115503"></a>

## UMaterialGraphNode::PostEditImport

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 56 · prototype

```
void UMaterialGraphNode::PostEditImport()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130986)

<a id="sym-1115504"></a>

## UMaterialGraphNode::PostDuplicate

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 57 · prototype

```
void UMaterialGraphNode::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130987)

<a id="sym-1115505"></a>

## UMaterialGraphNode::CanPasteHere

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 61 · prototype

```
bool UMaterialGraphNode::CanPasteHere(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130988)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1115506"></a>

## UMaterialGraphNode::GetNodeTitle

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 62 · prototype

```
FText UMaterialGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130989)

<a id="sym-1115507"></a>

## UMaterialGraphNode::GetNodeTitleColor

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 63 · prototype

```
FLinearColor UMaterialGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130990)

<a id="sym-1115508"></a>

## UMaterialGraphNode::GetTooltipText

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 64 · prototype

```
FText UMaterialGraphNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130991)

<a id="sym-1115509"></a>

## UMaterialGraphNode::PrepareForCopying

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 65 · prototype

```
void UMaterialGraphNode::PrepareForCopying()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130992)

<a id="sym-1115510"></a>

## UMaterialGraphNode::GetNodeContextMenuActions

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 66 · prototype

```
void UMaterialGraphNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130993)

<a id="sym-1115511"></a>

## UMaterialGraphNode::PostPlacedNewNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 67 · prototype

```
void UMaterialGraphNode::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131006)

<a id="sym-1115512"></a>

## UMaterialGraphNode::NodeConnectionListChanged

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 68 · prototype

```
void UMaterialGraphNode::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131007)

<a id="sym-1115513"></a>

## UMaterialGraphNode::OnRenameNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 69 · prototype

```
void UMaterialGraphNode::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131008)

<a id="sym-1115514"></a>

## UMaterialGraphNode::OnUpdateCommentText

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 70 · prototype

```
void UMaterialGraphNode::OnUpdateCommentText(const FString & NewComment)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131009)

<a id="sym-1115515"></a>

## UMaterialGraphNode::OnCommentBubbleToggled

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 71 · prototype

```
void UMaterialGraphNode::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131010)

<a id="sym-1115516"></a>

## UMaterialGraphNode::GetPinHoverText

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 72 · prototype

```
void UMaterialGraphNode::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131011)

<a id="sym-1115517"></a>

## UMaterialGraphNode::GetDocumentationExcerptName

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 73 · prototype

```
FString UMaterialGraphNode::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131019)

<a id="sym-1115518"></a>

## UMaterialGraphNode::CanUserDeleteNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 74 · prototype

```
bool UMaterialGraphNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131020)

<a id="sym-1115519"></a>

## UMaterialGraphNode::GetPinMaterialValueType

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 75 · prototype

```
EMaterialValueType UMaterialGraphNode::GetPinMaterialValueType(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130996)

<a id="sym-1115520"></a>

## UMaterialGraphNode::PinDefaultValueChanged

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 76 · prototype

```
void UMaterialGraphNode::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130997)

<a id="sym-1115521"></a>

## UMaterialGraphNode::CreateVisualWidget

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 77 · prototype

```
TSharedPtr<SGraphNode> UMaterialGraphNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130998)

<a id="sym-1115522"></a>

## UMaterialGraphNode::CanJumpToDefinition

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 78 · prototype

```
bool UMaterialGraphNode::CanJumpToDefinition() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130999)

<a id="sym-1115523"></a>

## UMaterialGraphNode::JumpToDefinition

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 79 · prototype

```
void UMaterialGraphNode::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1131000)

<a id="sym-1115524"></a>

## UMaterialGraphNode::GetMaterialNodeOwner

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 83 · function

```
UObject * UMaterialGraphNode::GetMaterialNodeOwner() const
```

AST · строки 83–83

```
83 Возвращает MaterialExpression
```

<a id="sym-1115525"></a>

## UMaterialGraphNode::CreateInputPins

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 84 · prototype

```
void UMaterialGraphNode::CreateInputPins()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131001)

<a id="sym-1115526"></a>

## UMaterialGraphNode::CreateOutputPins

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 85 · prototype

```
void UMaterialGraphNode::CreateOutputPins()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131002)

<a id="sym-1115527"></a>

## UMaterialGraphNode::GetShortenPinName

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 89 · prototype

```
FName UMaterialGraphNode::GetShortenPinName(const FName PinName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130995)

Комментарий исходника

```
Will return the shorten pin name to use based on long pin name
```

<a id="sym-1115528"></a>

## UMaterialGraphNode::PropagatePropertyChange

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 91 · prototype

```
void UMaterialGraphNode::PropagatePropertyChange()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131003)

<a id="sym-1115529"></a>

## UMaterialGraphNode::ToggleNodePreview

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 93 · prototype

```
void UMaterialGraphNode::ToggleNodePreview()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131004)

<a id="sym-1115530"></a>

## UMaterialGraphNode::ResetMaterialExpressionOwner

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 97 · prototype

```
void UMaterialGraphNode::ResetMaterialExpressionOwner()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131005)

Комментарий исходника

```
Make sure the MaterialExpression is owned by the Material
```

<a id="sym-1115531"></a>

## UMaterialGraphNode::GetParameterName

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 100 · prototype

```
FString UMaterialGraphNode::GetParameterName() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131012)

Комментарий исходника

```
Get the parameter name from the Material Expression
```

<a id="sym-1115532"></a>

## UMaterialGraphNode::SetParameterName

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 103 · prototype

```
void UMaterialGraphNode::SetParameterName(const FString & NewName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131013)

Комментарий исходника

```
Sets the Material Expression's parameter name
```

<a id="sym-1115533"></a>

## UMaterialGraphNode::UsesBoolColour

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 106 · prototype

```
bool UMaterialGraphNode::UsesBoolColour(UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131014)

Комментарий исходника

```
Should expression use the bool pin colour for its title
```

<a id="sym-1115534"></a>

## UMaterialGraphNode::UsesFloatColour

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 109 · prototype

```
bool UMaterialGraphNode::UsesFloatColour(UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131015)

Комментарий исходника

```
Should expression use the float pin colour for its title
```

<a id="sym-1115535"></a>

## UMaterialGraphNode::UsesVectorColour

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 112 · prototype

```
bool UMaterialGraphNode::UsesVectorColour(UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131016)

Комментарий исходника

```
Should expression use the vector pin colour for its title
```

<a id="sym-1115536"></a>

## UMaterialGraphNode::UsesObjectColour

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 115 · prototype

```
bool UMaterialGraphNode::UsesObjectColour(UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131017)

Комментарий исходника

```
Should expression use the object pin colour for its title
```

<a id="sym-1115537"></a>

## UMaterialGraphNode::UsesEventColour

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode.h, строка 118 · prototype

```
bool UMaterialGraphNode::UsesEventColour(UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131018)

Комментарий исходника

```
Should expression use the event node colour for its title
```

<a id="sym-1115538"></a>

## UMaterialGraphNode_Base::CreateInputPins

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 20 · function

```
void UMaterialGraphNode_Base::CreateInputPins()
```

Границы Ctags · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1115539"></a>

## UMaterialGraphNode_Base::CreateOutputPins

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 22 · function

```
void UMaterialGraphNode_Base::CreateOutputPins()
```

Границы Ctags · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1115540"></a>

## UMaterialGraphNode_Base::IsRootNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 24 · function

```
bool UMaterialGraphNode_Base::IsRootNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-1115541"></a>

## UMaterialGraphNode_Base::GetMaterialNodeOwner

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 26 · function

```
UObject * UMaterialGraphNode_Base::GetMaterialNodeOwner() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 26–26

```
26 Возвращает nullptr
```

<a id="sym-1115542"></a>

## UMaterialGraphNode_Base::GetSourceIndexForInputIndex

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 28 · prototype

```
int32 UMaterialGraphNode_Base::GetSourceIndexForInputIndex(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131022)

Комментарий исходника

```
Returns the SourceIndex associated with a particular FMaterialConnectionKey::InputIndex
```

<a id="sym-1115543"></a>

## UMaterialGraphNode_Base::GetInputPin

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 30 · prototype

```
class:UEdGraphPin * UMaterialGraphNode_Base::GetInputPin(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131023)

Комментарий исходника

```
Get a single Input Pin via its index
```

<a id="sym-1115544"></a>

## UMaterialGraphNode_Base::GetOutputPin

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 32 · prototype

```
class:UEdGraphPin * UMaterialGraphNode_Base::GetOutputPin(int32 OutputIndex) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131025)

Комментарий исходника

```
Get a single Output Pin via its index
```

<a id="sym-1115545"></a>

## UMaterialGraphNode_Base::GetExecInputPin

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 34 · prototype

```
class:UEdGraphPin * UMaterialGraphNode_Base::GetExecInputPin() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131026)

Комментарий исходника

```
Gets the exec input pin
```

<a id="sym-1115546"></a>

## UMaterialGraphNode_Base::GetExecOutputPin

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 36 · prototype

```
class:UEdGraphPin * UMaterialGraphNode_Base::GetExecOutputPin(int32 OutputIndex) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131027)

Комментарий исходника

```
Get a single exec Output Pin via its index
```

<a id="sym-1115547"></a>

## UMaterialGraphNode_Base::ReplaceNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 38 · prototype

```
void UMaterialGraphNode_Base::ReplaceNode(UMaterialGraphNode_Base * OldNode)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131031)

Комментарий исходника

```
Replace a given node with this one, changing all pin links
```

<a id="sym-1115548"></a>

## UMaterialGraphNode_Base::GetInputValueType

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 41 · prototype

```
EMaterialValueType UMaterialGraphNode_Base::GetInputValueType(const UEdGraphPin * InputPin) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131029)

Комментарий исходника

```
Get the Material value type of an input pin
```

<a id="sym-1115549"></a>

## UMaterialGraphNode_Base::GetOutputValueType

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 44 · prototype

```
EMaterialValueType UMaterialGraphNode_Base::GetOutputValueType(const UEdGraphPin * OutputPin) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131028)

Комментарий исходника

```
Get the Material value type of an output pin
```

<a id="sym-1115550"></a>

## UMaterialGraphNode_Base::GetOutputType

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 46 · function

```
uint32 UMaterialGraphNode_Base::GetOutputType(const UEdGraphPin * OutputPin)
```

AST с фрагментами · строки 46–51

```
48 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return static_cast<uint32>(GetOutputValueType(OutputPin));
50 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1115551"></a>

## UMaterialGraphNode_Base::InsertNewNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 60 · prototype

```
void UMaterialGraphNode_Base::InsertNewNode(UEdGraphPin * FromPin,UEdGraphPin * NewLinkPin,TSet<UEdGraphNode * > & OutNodeList)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131032)

Комментарий исходника

```
Handles inserting the node between the FromPin and what the FromPin was original connected to

@param FromPin			The pin this node is being spawned from
@param NewLinkPin		The new pin the FromPin will connect to
@param OutNodeList		Any nodes that are modified will get added to this list for notification purposes
```

<a id="sym-1115552"></a>

## UMaterialGraphNode_Base::AllocateDefaultPins

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 63 · prototype

```
void UMaterialGraphNode_Base::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131033)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1115553"></a>

## UMaterialGraphNode_Base::ReconstructNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 64 · prototype

```
void UMaterialGraphNode_Base::ReconstructNode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131036)

<a id="sym-1115554"></a>

## UMaterialGraphNode_Base::RemovePinAt

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 65 · prototype

```
void UMaterialGraphNode_Base::RemovePinAt(const int32 PinIndex,const EEdGraphPinDirection PinDirection)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131037)

<a id="sym-1115555"></a>

## UMaterialGraphNode_Base::AutowireNewNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 66 · prototype

```
void UMaterialGraphNode_Base::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131038)

<a id="sym-1115556"></a>

## UMaterialGraphNode_Base::CanCreateUnderSpecifiedSchema

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 67 · prototype

```
bool UMaterialGraphNode_Base::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131039)

<a id="sym-1115557"></a>

## UMaterialGraphNode_Base::GetDocumentationLink

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 68 · prototype

```
FString UMaterialGraphNode_Base::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131041)

<a id="sym-1115558"></a>

## UMaterialGraphNode_Base::PostPasteNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 69 · prototype

```
void UMaterialGraphNode_Base::PostPasteNode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131034)

<a id="sym-1115559"></a>

## UMaterialGraphNode_Base::ModifyAndCopyPersistentPinData

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 73 · prototype

```
void UMaterialGraphNode_Base::ModifyAndCopyPersistentPinData(UEdGraphPin & TargetPin,const UEdGraphPin & SourcePin) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131040)

<a id="sym-1115560"></a>

## UMaterialGraphNode_Base::GetPinMaterialValueType

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 75 · prototype

```
EMaterialValueType UMaterialGraphNode_Base::GetPinMaterialValueType(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131030)

<a id="sym-1115561"></a>

## UMaterialGraphNode_Base::EmptyPins

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 77 · prototype

```
void UMaterialGraphNode_Base::EmptyPins()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131035)

<a id="sym-1115562"></a>

## UMaterialGraphNode_Base::GetInputPin

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 80 · prototype

```
class:UEdGraphPin * UMaterialGraphNode_Base::GetInputPin(const FName & PinName) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131024)

Комментарий исходника

```
Return the first input pin matching the name
```

<a id="sym-1115563"></a>

## UMaterialGraphNode_Base::PropagatePropertyChange

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Base.h, строка 83 · function

```
void UMaterialGraphNode_Base::PropagatePropertyChange()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1115564"></a>

## UMaterialGraphNode_Comment::PostCopyNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 25 · prototype

```
void UMaterialGraphNode_Comment::PostCopyNode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131043)

Комментарий исходника

```
Fix up the node's owner after being copied
```

<a id="sym-1115565"></a>

## UMaterialGraphNode_Comment::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 28 · prototype

```
void UMaterialGraphNode_Comment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131044)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115566"></a>

## UMaterialGraphNode_Comment::PostEditImport

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 29 · prototype

```
void UMaterialGraphNode_Comment::PostEditImport()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131045)

<a id="sym-1115567"></a>

## UMaterialGraphNode_Comment::PostDuplicate

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 30 · prototype

```
void UMaterialGraphNode_Comment::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131046)

<a id="sym-1115568"></a>

## UMaterialGraphNode_Comment::PrepareForCopying

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 34 · prototype

```
void UMaterialGraphNode_Comment::PrepareForCopying()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131048)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1115569"></a>

## UMaterialGraphNode_Comment::GetNodeContextMenuActions

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 35 · prototype

```
void UMaterialGraphNode_Comment::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131049)

<a id="sym-1115570"></a>

## UMaterialGraphNode_Comment::CanCreateUnderSpecifiedSchema

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 36 · prototype

```
bool UMaterialGraphNode_Comment::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131051)

<a id="sym-1115571"></a>

## UMaterialGraphNode_Comment::PostPlacedNewNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 37 · prototype

```
void UMaterialGraphNode_Comment::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131052)

<a id="sym-1115572"></a>

## UMaterialGraphNode_Comment::OnRenameNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 38 · prototype

```
void UMaterialGraphNode_Comment::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131053)

<a id="sym-1115573"></a>

## UMaterialGraphNode_Comment::ResizeNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 39 · prototype

```
void UMaterialGraphNode_Comment::ResizeNode(const FVector2f & NewSize)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131054)

<a id="sym-1115574"></a>

## UMaterialGraphNode_Comment::GetFontSize

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 40 · prototype

```
int32 UMaterialGraphNode_Comment::GetFontSize() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131055)

<a id="sym-1115575"></a>

## UMaterialGraphNode_Comment::CreateVisualWidget

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 41 · prototype

```
TSharedPtr<SGraphNode> UMaterialGraphNode_Comment::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131047)

<a id="sym-1115576"></a>

## UMaterialGraphNode_Comment::ResetMaterialExpressionOwner

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Comment.h, строка 46 · prototype

```
void UMaterialGraphNode_Comment::ResetMaterialExpressionOwner()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131056)

Комментарий исходника

```
Make sure the MaterialExpressionComment is owned by the Material
```

<a id="sym-1115577"></a>

## UMaterialGraphNode_Composite::PostEditUndo

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Composite.h, строка 22 · prototype

```
void UMaterialGraphNode_Composite::PostEditUndo()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131058)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115578"></a>

## UMaterialGraphNode_Composite::PostCopyNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Composite.h, строка 26 · prototype

```
void UMaterialGraphNode_Composite::PostCopyNode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131059)

Комментарий исходника

```
~ Begin UMaterialGraphNode Interface
```

<a id="sym-1115579"></a>

## UMaterialGraphNode_Composite::GetJumpTargetForDoubleClick

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Composite.h, строка 30 · prototype

```
UObject * UMaterialGraphNode_Composite::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131060)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1115580"></a>

## UMaterialGraphNode_Composite::DestroyNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Composite.h, строка 31 · prototype

```
void UMaterialGraphNode_Composite::DestroyNode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131061)

<a id="sym-1115581"></a>

## UMaterialGraphNode_Composite::PrepareForCopying

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Composite.h, строка 32 · prototype

```
void UMaterialGraphNode_Composite::PrepareForCopying()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131062)

<a id="sym-1115582"></a>

## UMaterialGraphNode_Composite::PostPasteNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Composite.h, строка 33 · prototype

```
void UMaterialGraphNode_Composite::PostPasteNode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131063)

<a id="sym-1115583"></a>

## UMaterialGraphNode_Composite::OnRenameNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Composite.h, строка 34 · prototype

```
void UMaterialGraphNode_Composite::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131064)

<a id="sym-1115584"></a>

## UMaterialGraphNode_Composite::ReconstructNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Composite.h, строка 35 · prototype

```
void UMaterialGraphNode_Composite::ReconstructNode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131065)

<a id="sym-1115585"></a>

## UMaterialGraphNode_Composite::GetSubGraphs

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Composite.h, строка 36 · function

```
TArray<UEdGraph * > UMaterialGraphNode_Composite::GetSubGraphs() const
```

AST · строки 36–36

```
36 Возвращает TArray<UEdGraph*>( { BoundGraph } )
```

<a id="sym-1115586"></a>

## UMaterialGraphNode_Composite::CreateVisualWidget

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Composite.h, строка 37 · prototype

```
TSharedPtr<SGraphNode> UMaterialGraphNode_Composite::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131066)

<a id="sym-1115587"></a>

## UMaterialGraphNode_Composite::FixupInputAndOutputPinBases

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Composite.h, строка 43 · prototype

```
void UMaterialGraphNode_Composite::FixupInputAndOutputPinBases()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131067)

Комментарий исходника

```
Fixes up the input and output pin bases when needed, useful after PostEditUndo which changes which graph these nodes point to
```

<a id="sym-1115588"></a>

## UMaterialGraphNode_Custom::CreateVisualWidget

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Custom.h, строка 25 · prototype

```
TSharedPtr<SGraphNode> UMaterialGraphNode_Custom::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131069)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1115589"></a>

## UMaterialGraphNode_Custom::GetHlslText

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Custom.h, строка 28 · prototype

```
FText UMaterialGraphNode_Custom::GetHlslText() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131070)

<a id="sym-1115590"></a>

## UMaterialGraphNode_Custom::OnCustomHlslTextCommitted

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Custom.h, строка 29 · prototype

```
void UMaterialGraphNode_Custom::OnCustomHlslTextCommitted(const FText & InText,ETextCommit::Type InType)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131071)

<a id="sym-1115591"></a>

## UMaterialGraphNode_Custom::OnCodeViewChanged

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Custom.h, строка 30 · prototype

```
void UMaterialGraphNode_Custom::OnCodeViewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131072)

<a id="sym-1115592"></a>

## UMaterialGraphNode_Custom::IsCodeViewChecked

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Custom.h, строка 31 · prototype

```
ECheckBoxState UMaterialGraphNode_Custom::IsCodeViewChecked() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131073)

<a id="sym-1115593"></a>

## UMaterialGraphNode_Custom::ChangeProperty

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Custom.h, строка 34 · prototype

```
void UMaterialGraphNode_Custom::ChangeProperty(FString PropertyName,bool bUpdatePreview=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131074)

<a id="sym-1115594"></a>

## UMaterialGraphNode_Operator::CreateVisualWidget

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Operator.h, строка 20 · prototype

```
TSharedPtr<SGraphNode> UMaterialGraphNode_Operator::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131087)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1115595"></a>

## UMaterialGraphNode_PinBase::PostCopyNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_PinBase.h, строка 18 · prototype

```
void UMaterialGraphNode_PinBase::PostCopyNode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131088)

Комментарий исходника

```
~ Begin UMaterialGraphNode Interface
```

<a id="sym-1115596"></a>

## UMaterialGraphNode_PinBase::PrepareForCopying

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_PinBase.h, строка 22 · prototype

```
void UMaterialGraphNode_PinBase::PrepareForCopying()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131089)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1115597"></a>

## UMaterialGraphNode_PinBase::CanDuplicateNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_PinBase.h, строка 23 · function

```
bool UMaterialGraphNode_PinBase::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-1115598"></a>

## UMaterialGraphNode_Root::UpdateInputUseConstant

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 21 · prototype

```
void UMaterialGraphNode_Root::UpdateInputUseConstant(UEdGraphPin * Pin,bool bUseConstant)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131091)

<a id="sym-1115599"></a>

## UMaterialGraphNode_Root::GetNodeTitle

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 24 · prototype

```
FText UMaterialGraphNode_Root::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131092)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1115600"></a>

## UMaterialGraphNode_Root::GetNodeTitleColor

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 25 · prototype

```
FLinearColor UMaterialGraphNode_Root::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131093)

<a id="sym-1115601"></a>

## UMaterialGraphNode_Root::GetTooltipText

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 26 · prototype

```
FText UMaterialGraphNode_Root::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131094)

<a id="sym-1115602"></a>

## UMaterialGraphNode_Root::CanUserDeleteNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 27 · function

```
bool UMaterialGraphNode_Root::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1115603"></a>

## UMaterialGraphNode_Root::CanDuplicateNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 28 · function

```
bool UMaterialGraphNode_Root::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-1115604"></a>

## UMaterialGraphNode_Root::PostPlacedNewNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 29 · prototype

```
void UMaterialGraphNode_Root::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131095)

<a id="sym-1115605"></a>

## UMaterialGraphNode_Root::CreateVisualWidget

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 30 · prototype

```
TSharedPtr<SGraphNode> UMaterialGraphNode_Root::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131096)

<a id="sym-1115606"></a>

## UMaterialGraphNode_Root::PinDefaultValueChanged

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 31 · prototype

```
void UMaterialGraphNode_Root::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131097)

<a id="sym-1115607"></a>

## UMaterialGraphNode_Root::GetMaterialNodeOwner

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 35 · prototype

```
UObject * UMaterialGraphNode_Root::GetMaterialNodeOwner() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131098)

Комментарий исходника

```
~ Begin UMaterialGraphNode_Base Interface
```

<a id="sym-1115608"></a>

## UMaterialGraphNode_Root::GetSourceIndexForInputIndex

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 36 · prototype

```
int32 UMaterialGraphNode_Root::GetSourceIndexForInputIndex(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131099)

<a id="sym-1115609"></a>

## UMaterialGraphNode_Root::GetPinMaterialValueType

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 37 · prototype

```
EMaterialValueType UMaterialGraphNode_Root::GetPinMaterialValueType(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131100)

<a id="sym-1115610"></a>

## UMaterialGraphNode_Root::CreateInputPins

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 38 · prototype

```
void UMaterialGraphNode_Root::CreateInputPins()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131101)

<a id="sym-1115611"></a>

## UMaterialGraphNode_Root::IsRootNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphNode_Root.h, строка 39 · function

```
bool UMaterialGraphNode_Root::IsRootNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1115612"></a>

## FMaterialGraphSchemaAction_NewNode::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 25 · prototype

```
FMaterialGraphSchemaAction_NewNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115613"></a>

## FMaterialGraphSchemaAction_NewNode::StaticGetTypeId

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 35 · function

```
FName FMaterialGraphSchemaAction_NewNode::StaticGetTypeId()
```

AST · строки 35–35

```
35 Объявляет — static FName Type("FMaterialGraphSchemaAction_NewNode");
35 Возвращает Type
```

<a id="sym-1115614"></a>

## FMaterialGraphSchemaAction_NewNode::GetTypeId

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 36 · function

```
FName FMaterialGraphSchemaAction_NewNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает StaticGetTypeId()
```

<a id="sym-1115615"></a>

## FMaterialGraphSchemaAction_NewNode::FMaterialGraphSchemaAction_NewNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 38 · function

```
FMaterialGraphSchemaAction_NewNode::FMaterialGraphSchemaAction_NewNode()
```

AST · строки 38–41

```
39 Инициализирует — : FEdGraphSchemaAction() , MaterialExpressionClass(nullptr)
41 Пустое тело функции.
```

<a id="sym-1115616"></a>

## FMaterialGraphSchemaAction_NewNode::FMaterialGraphSchemaAction_NewNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 43 · function

```
FMaterialGraphSchemaAction_NewNode::FMaterialGraphSchemaAction_NewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords)
```

AST · строки 43–46

```
44 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, MoveTemp(InKeywords)) , MaterialExpressionClass(nullptr)
46 Пустое тело функции.
```

<a id="sym-1115617"></a>

## FMaterialGraphSchemaAction_NewNode::PerformAction

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 50 · prototype

```
UEdGraphNode * FMaterialGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131102)

<a id="sym-1115618"></a>

## FMaterialGraphSchemaAction_NewNode::SetFunctionInputType

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 60 · prototype

```
void FMaterialGraphSchemaAction_NewNode::SetFunctionInputType(class UMaterialExpressionFunctionInput * FunctionInput,uint32 MaterialValueType) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131103)

Комментарий исходника

```
Sets the type of a Function input based on an EMaterialValueType value.

@param	FunctionInput		The function input to set.
@param	MaterialValueType	Value type we want input to accept.
```

<a id="sym-1115619"></a>

## FMaterialGraphSchemaAction_NewNode::SetFunctionInputType

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 61 · prototype

```
void FMaterialGraphSchemaAction_NewNode::SetFunctionInputType(class UMaterialExpressionFunctionInput * FunctionInput,EMaterialValueType MaterialValueType) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131104)

<a id="sym-1115620"></a>

## FMaterialGraphSchemaAction_NewFunctionCall::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 68 · prototype

```
FMaterialGraphSchemaAction_NewFunctionCall::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115621"></a>

## FMaterialGraphSchemaAction_NewFunctionCall::StaticGetTypeId

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 75 · function

```
FName FMaterialGraphSchemaAction_NewFunctionCall::StaticGetTypeId()
```

AST · строки 75–75

```
75 Объявляет — static FName Type("FMaterialGraphSchemaAction_NewFunctionCall");
75 Возвращает Type
```

<a id="sym-1115622"></a>

## FMaterialGraphSchemaAction_NewFunctionCall::GetTypeId

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 76 · function

```
FName FMaterialGraphSchemaAction_NewFunctionCall::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает StaticGetTypeId()
```

<a id="sym-1115623"></a>

## FMaterialGraphSchemaAction_NewFunctionCall::FMaterialGraphSchemaAction_NewFunctionCall

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 78 · function

```
FMaterialGraphSchemaAction_NewFunctionCall::FMaterialGraphSchemaAction_NewFunctionCall()
```

AST · строки 78–80

```
79 Инициализирует — : FEdGraphSchemaAction()
80 Пустое тело функции.
```

<a id="sym-1115624"></a>

## FMaterialGraphSchemaAction_NewFunctionCall::FMaterialGraphSchemaAction_NewFunctionCall

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 82 · function

```
FMaterialGraphSchemaAction_NewFunctionCall::FMaterialGraphSchemaAction_NewFunctionCall(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 82–84

```
83 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
84 Пустое тело функции.
```

<a id="sym-1115625"></a>

## FMaterialGraphSchemaAction_NewFunctionCall::PerformAction

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 88 · prototype

```
UEdGraphNode * FMaterialGraphSchemaAction_NewFunctionCall::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131105)

<a id="sym-1115626"></a>

## FMaterialGraphSchemaAction_NewComposite::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 96 · prototype

```
FMaterialGraphSchemaAction_NewComposite::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115627"></a>

## FMaterialGraphSchemaAction_NewComposite::StaticGetTypeId

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 99 · function

```
FName FMaterialGraphSchemaAction_NewComposite::StaticGetTypeId()
```

AST · строки 99–99

```
99 Объявляет — static FName Type("FMaterialGraphSchemaAction_NewComposite");
99 Возвращает Type
```

<a id="sym-1115628"></a>

## FMaterialGraphSchemaAction_NewComposite::GetTypeId

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 100 · function

```
FName FMaterialGraphSchemaAction_NewComposite::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает StaticGetTypeId()
```

<a id="sym-1115629"></a>

## FMaterialGraphSchemaAction_NewComposite::FMaterialGraphSchemaAction_NewComposite

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 102 · function

```
FMaterialGraphSchemaAction_NewComposite::FMaterialGraphSchemaAction_NewComposite()
```

AST · строки 102–104

```
103 Инициализирует — : FEdGraphSchemaAction()
104 Пустое тело функции.
```

<a id="sym-1115630"></a>

## FMaterialGraphSchemaAction_NewComposite::FMaterialGraphSchemaAction_NewComposite

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 106 · function

```
FMaterialGraphSchemaAction_NewComposite::FMaterialGraphSchemaAction_NewComposite(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 106–108

```
107 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
108 Пустое тело функции.
```

<a id="sym-1115631"></a>

## FMaterialGraphSchemaAction_NewComposite::PerformAction

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 112 · prototype

```
UEdGraphNode * FMaterialGraphSchemaAction_NewComposite::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131106)

<a id="sym-1115632"></a>

## FMaterialGraphSchemaAction_NewComposite::SpawnNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 115 · prototype

```
UEdGraphNode * FMaterialGraphSchemaAction_NewComposite::SpawnNode(class UEdGraph * ParentGraph,const UE::Slate::FDeprecateVector2DParameter & Location)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131107)

<a id="sym-1115633"></a>

## FMaterialGraphSchemaAction_NewComment::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 122 · prototype

```
FMaterialGraphSchemaAction_NewComment::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115634"></a>

## FMaterialGraphSchemaAction_NewComment::StaticGetTypeId

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 125 · function

```
FName FMaterialGraphSchemaAction_NewComment::StaticGetTypeId()
```

AST · строки 125–125

```
125 Объявляет — static FName Type("FMaterialGraphSchemaAction_NewComment");
125 Возвращает Type
```

<a id="sym-1115635"></a>

## FMaterialGraphSchemaAction_NewComment::GetTypeId

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 126 · function

```
FName FMaterialGraphSchemaAction_NewComment::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает StaticGetTypeId()
```

<a id="sym-1115636"></a>

## FMaterialGraphSchemaAction_NewComment::FMaterialGraphSchemaAction_NewComment

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 128 · function

```
FMaterialGraphSchemaAction_NewComment::FMaterialGraphSchemaAction_NewComment()
```

AST · строки 128–130

```
129 Инициализирует — : FEdGraphSchemaAction()
130 Пустое тело функции.
```

<a id="sym-1115637"></a>

## FMaterialGraphSchemaAction_NewComment::FMaterialGraphSchemaAction_NewComment

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 132 · function

```
FMaterialGraphSchemaAction_NewComment::FMaterialGraphSchemaAction_NewComment(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 132–134

```
133 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
134 Пустое тело функции.
```

<a id="sym-1115638"></a>

## FMaterialGraphSchemaAction_NewComment::PerformAction

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 138 · prototype

```
UEdGraphNode * FMaterialGraphSchemaAction_NewComment::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131108)

<a id="sym-1115639"></a>

## FMaterialGraphSchemaAction_NewNamedRerouteUsage::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 146 · prototype

```
FMaterialGraphSchemaAction_NewNamedRerouteUsage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115640"></a>

## FMaterialGraphSchemaAction_NewNamedRerouteUsage::StaticGetTypeId

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 153 · function

```
FName FMaterialGraphSchemaAction_NewNamedRerouteUsage::StaticGetTypeId()
```

AST · строки 153–153

```
153 Объявляет — static FName Type("FMaterialGraphSchemaAction_NewNamedRerouteUsage");
153 Возвращает Type
```

<a id="sym-1115641"></a>

## FMaterialGraphSchemaAction_NewNamedRerouteUsage::GetTypeId

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 154 · function

```
FName FMaterialGraphSchemaAction_NewNamedRerouteUsage::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает StaticGetTypeId()
```

<a id="sym-1115642"></a>

## FMaterialGraphSchemaAction_NewNamedRerouteUsage::FMaterialGraphSchemaAction_NewNamedRerouteUsage

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 156 · function

```
FMaterialGraphSchemaAction_NewNamedRerouteUsage::FMaterialGraphSchemaAction_NewNamedRerouteUsage()
```

AST · строки 156–158

```
157 Инициализирует — : FEdGraphSchemaAction()
158 Пустое тело функции.
```

<a id="sym-1115643"></a>

## FMaterialGraphSchemaAction_NewNamedRerouteUsage::FMaterialGraphSchemaAction_NewNamedRerouteUsage

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 160 · function

```
FMaterialGraphSchemaAction_NewNamedRerouteUsage::FMaterialGraphSchemaAction_NewNamedRerouteUsage(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 160–162

```
161 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
162 Пустое тело функции.
```

<a id="sym-1115644"></a>

## FMaterialGraphSchemaAction_NewNamedRerouteUsage::PerformAction

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 166 · prototype

```
UEdGraphNode * FMaterialGraphSchemaAction_NewNamedRerouteUsage::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131109)

<a id="sym-1115645"></a>

## FMaterialGraphSchemaAction_Paste::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 174 · prototype

```
FMaterialGraphSchemaAction_Paste::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115646"></a>

## FMaterialGraphSchemaAction_Paste::StaticGetTypeId

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 177 · function

```
FName FMaterialGraphSchemaAction_Paste::StaticGetTypeId()
```

AST · строки 177–177

```
177 Объявляет — static FName Type("FMaterialGraphSchemaAction_Paste");
177 Возвращает Type
```

<a id="sym-1115647"></a>

## FMaterialGraphSchemaAction_Paste::GetTypeId

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 178 · function

```
FName FMaterialGraphSchemaAction_Paste::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает StaticGetTypeId()
```

<a id="sym-1115648"></a>

## FMaterialGraphSchemaAction_Paste::FMaterialGraphSchemaAction_Paste

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 180 · function

```
FMaterialGraphSchemaAction_Paste::FMaterialGraphSchemaAction_Paste()
```

AST · строки 180–182

```
181 Инициализирует — : FEdGraphSchemaAction()
182 Пустое тело функции.
```

<a id="sym-1115649"></a>

## FMaterialGraphSchemaAction_Paste::FMaterialGraphSchemaAction_Paste

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 184 · function

```
FMaterialGraphSchemaAction_Paste::FMaterialGraphSchemaAction_Paste(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 184–186

```
185 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
186 Пустое тело функции.
```

<a id="sym-1115650"></a>

## FMaterialGraphSchemaAction_Paste::PerformAction

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 190 · prototype

```
UEdGraphNode * FMaterialGraphSchemaAction_Paste::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131110)

<a id="sym-1115651"></a>

## UMaterialGraphSchema::GetNamedRerouteActionsForGraph

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 228 · prototype

```
void UMaterialGraphSchema::GetNamedRerouteActionsForGraph(FGraphActionListBuilderBase & OutAllActions,const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131142)

Комментарий исходника

```
Gathers Named Reroute Declaration actions from the given graph into the action list
```

<a id="sym-1115652"></a>

## UMaterialGraphSchema::OnConnectToFunctionOutput

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 236 · prototype

```
void UMaterialGraphSchema::OnConnectToFunctionOutput(UEdGraphPin * InGraphPin,UEdGraphPin * InFuncPin)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131112)

Комментарий исходника

```
Connect a pin to one of the Material Function's outputs

@param	InGraphPin	Pin we are connecting
@param	InFuncPin	Desired output pin
```

<a id="sym-1115653"></a>

## UMaterialGraphSchema::OnConnectToMaterial

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 244 · prototype

```
void UMaterialGraphSchema::OnConnectToMaterial(UEdGraphPin * InGraphPin,int32 ConnIndex)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131113)

Комментарий исходника

```
Connect a pin to one of the Material's inputs

@param	InGraphPin	Pin we are connecting
@param	ConnIndex	Index of the Material input to connect to
```

<a id="sym-1115654"></a>

## UMaterialGraphSchema::GetPaletteActions

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 247 · prototype

```
void UMaterialGraphSchema::GetPaletteActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FString & CategoryName,bool bMaterialFunction) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131114)

<a id="sym-1115655"></a>

## UMaterialGraphSchema::GetPaletteActions

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 248 · prototype

```
void UMaterialGraphSchema::GetPaletteActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FString & CategoryName,const UObject * MaterialOrFunction) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131115)

<a id="sym-1115656"></a>

## UMaterialGraphSchema::ConnectionCausesLoop

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 251 · prototype

```
bool UMaterialGraphSchema::ConnectionCausesLoop(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131116)

Комментарий исходника

```
Check whether connecting these pins would cause a loop
```

<a id="sym-1115657"></a>

## UMaterialGraphSchema::ArePinsCompatible_Internal

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 254 · prototype

```
bool UMaterialGraphSchema::ArePinsCompatible_Internal(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin,FText & ResponseMessage) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131117)

Комментарий исходника

```
Check whether the types of pins are compatible
```

<a id="sym-1115658"></a>

## UMaterialGraphSchema::UpdateMaterialOnDefaultValueChanged

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 257 · prototype

```
void UMaterialGraphSchema::UpdateMaterialOnDefaultValueChanged(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131133)

Комментарий исходника

```
update material when the default value of a material node's pin has changed
```

<a id="sym-1115659"></a>

## UMaterialGraphSchema::MarkMaterialDirty

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 260 · prototype

```
void UMaterialGraphSchema::MarkMaterialDirty(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131134)

Комментарий исходника

```
Mark the material as dirty (because of a change that shouldn't trigger recompile or preview update)
```

<a id="sym-1115660"></a>

## UMaterialGraphSchema::UpdateDetailView

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 263 · prototype

```
void UMaterialGraphSchema::UpdateDetailView(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131135)

Комментарий исходника

```
Update the detail view
```

<a id="sym-1115661"></a>

## UMaterialGraphSchema::GetMaterialValueType

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 267 · prototype

```
uint32 UMaterialGraphSchema::GetMaterialValueType(const UEdGraphPin * MaterialPin)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131118)

Комментарий исходника

```
Gets the type of this pin (must be part of a UMaterialGraphNode_Base)
```

<a id="sym-1115662"></a>

## UMaterialGraphSchema::GetMaterialIOValueType

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 268 · prototype

```
EMaterialValueType UMaterialGraphSchema::GetMaterialIOValueType(const UEdGraphPin * MaterialPin)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131119)

<a id="sym-1115663"></a>

## UMaterialGraphSchema::GetGraphContextActions

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 271 · prototype

```
void UMaterialGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131120)

Комментарий исходника

```
~ Begin UEdGraphSchema Interface
```

<a id="sym-1115664"></a>

## UMaterialGraphSchema::GetContextMenuActions

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 272 · prototype

```
void UMaterialGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131121)

<a id="sym-1115665"></a>

## UMaterialGraphSchema::CanCreateConnection

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 273 · prototype

```
const FPinConnectionResponse UMaterialGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131122)

<a id="sym-1115666"></a>

## UMaterialGraphSchema::TryCreateConnection

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 274 · prototype

```
bool UMaterialGraphSchema::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131123)

<a id="sym-1115667"></a>

## UMaterialGraphSchema::GetPinTypeColor

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 275 · prototype

```
FLinearColor UMaterialGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131125)

<a id="sym-1115668"></a>

## UMaterialGraphSchema::GetPinColor

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 276 · prototype

```
FLinearColor UMaterialGraphSchema::GetPinColor(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131126)

<a id="sym-1115669"></a>

## UMaterialGraphSchema::GetColorForConnectionType

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 279 · prototype

```
FLinearColor UMaterialGraphSchema::GetColorForConnectionType(UE::Shader::EValueType ConnectionType)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131124)

Комментарий исходника

```
Get the color for a connection based on its resolved shader value type (from material insights)
```

<a id="sym-1115670"></a>

## UMaterialGraphSchema::BreakNodeLinks

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 280 · prototype

```
void UMaterialGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131127)

<a id="sym-1115671"></a>

## UMaterialGraphSchema::BreakPinLinks

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 281 · prototype

```
void UMaterialGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131128)

<a id="sym-1115672"></a>

## UMaterialGraphSchema::BreakSinglePinLink

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 282 · prototype

```
void UMaterialGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131129)

<a id="sym-1115673"></a>

## UMaterialGraphSchema::CanEncapuslateNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 283 · prototype

```
bool UMaterialGraphSchema::CanEncapuslateNode(UEdGraphNode const & TestNode) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131130)

<a id="sym-1115674"></a>

## UMaterialGraphSchema::DroppedAssetsOnGraph

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 284 · prototype

```
void UMaterialGraphSchema::DroppedAssetsOnGraph(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131131)

<a id="sym-1115675"></a>

## UMaterialGraphSchema::DroppedAssetsOnNode

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 285 · prototype

```
void UMaterialGraphSchema::DroppedAssetsOnNode(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131132)

<a id="sym-1115676"></a>

## UMaterialGraphSchema::GetNodeSelectionCount

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 286 · prototype

```
int32 UMaterialGraphSchema::GetNodeSelectionCount(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131136)

<a id="sym-1115677"></a>

## UMaterialGraphSchema::GetCreateCommentAction

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 287 · prototype

```
TSharedPtr<FEdGraphSchemaAction> UMaterialGraphSchema::GetCreateCommentAction() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131137)

<a id="sym-1115678"></a>

## UMaterialGraphSchema::IsCacheVisualizationOutOfDate

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 288 · prototype

```
bool UMaterialGraphSchema::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131145)

<a id="sym-1115679"></a>

## UMaterialGraphSchema::GetCurrentVisualizationCacheID

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 289 · prototype

```
int32 UMaterialGraphSchema::GetCurrentVisualizationCacheID() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131146)

<a id="sym-1115680"></a>

## UMaterialGraphSchema::ForceVisualizationCacheClear

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 290 · prototype

```
void UMaterialGraphSchema::ForceVisualizationCacheClear() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131147)

<a id="sym-1115681"></a>

## UMaterialGraphSchema::OnPinConnectionDoubleCicked

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 291 · prototype

```
void UMaterialGraphSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131148)

<a id="sym-1115682"></a>

## UMaterialGraphSchema::SafeDeleteNodeFromGraph

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 292 · prototype

```
bool UMaterialGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * NodeToDelete) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131149)

<a id="sym-1115683"></a>

## UMaterialGraphSchema::GetAssetsGraphHoverMessage

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 293 · prototype

```
void UMaterialGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131150)

<a id="sym-1115684"></a>

## UMaterialGraphSchema::GetAssetsNodeHoverMessage

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 294 · prototype

```
void UMaterialGraphSchema::GetAssetsNodeHoverMessage(const TArray<struct FAssetData> & Assets,const UEdGraphNode * HoverNode,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131151)

<a id="sym-1115685"></a>

## UMaterialGraphSchema::GetActionFilteredWeight

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 296 · prototype

```
float UMaterialGraphSchema::GetActionFilteredWeight(const FEdGraphSchemaAction & InCurrentAction,const TArray<FString> & InFilterTerms,const TArray<FString> & InSanitizedFilterTerms,const TArray<UEdGraphPin * > & DraggedFromPins) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131153)

<a id="sym-1115686"></a>

## UMaterialGraphSchema::GetActionFilteredWeight

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 299 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float UMaterialGraphSchema::GetActionFilteredWeight(const FGraphActionListBuilderBase::ActionGroup & InCurrentAction,const TArray<FString> & InFilterTerms,const TArray<FString> & InSanitizedFilterTerms,const TArray<UEdGraphPin * > & DraggedFromPins) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131154)

<a id="sym-1115687"></a>

## UMaterialGraphSchema::GetSearchWeightModifiers

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 301 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FGraphSchemaSearchWeightModifiers UMaterialGraphSchema::GetSearchWeightModifiers() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131152)

<a id="sym-1115688"></a>

## UMaterialGraphSchema::GetMaterialFunctionActions

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 307 · prototype

```
void UMaterialGraphSchema::GetMaterialFunctionActions(FGraphActionMenuBuilder & ActionMenuBuilder) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131138)

Комментарий исходника

```
Adds actions for all Material Functions
```

<a id="sym-1115689"></a>

## UMaterialGraphSchema::GetCompositeAction

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 309 · prototype

```
void UMaterialGraphSchema::GetCompositeAction(FGraphActionMenuBuilder & ActionMenuBuilder,const UEdGraph * CurrentGraph=NULL) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131140)

Комментарий исходника

```
Adds action for creating a composite
```

<a id="sym-1115690"></a>

## UMaterialGraphSchema::GetCommentAction

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 311 · prototype

```
void UMaterialGraphSchema::GetCommentAction(FGraphActionMenuBuilder & ActionMenuBuilder,const UEdGraph * CurrentGraph=NULL) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131141)

Комментарий исходника

```
Adds action for creating a comment
```

<a id="sym-1115691"></a>

## UMaterialGraphSchema::GetNamedRerouteActions

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 313 · prototype

```
void UMaterialGraphSchema::GetNamedRerouteActions(FGraphActionMenuBuilder & ActionMenuBuilder,const UEdGraph * CurrentGraph) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131143)

Комментарий исходника

```
Adds actions for local variables
```

<a id="sym-1115692"></a>

## UMaterialGraphSchema::HasCompatibleConnection

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 321 · prototype

```
bool UMaterialGraphSchema::HasCompatibleConnection(const FAssetData & FunctionAssetData,EMaterialValueType TestType,EEdGraphPinDirection TestDirection) const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131144)

Комментарий исходника

```
Checks whether a Material Function has any connections that are compatible with a type/direction

@param	FunctionAssetData	Asset Data for function to test against (may need to be fully loaded).
@param	TestType			Material Value Type we are testing.
@param	TestDirection		Pin Direction we are testing.
```

<a id="sym-1115693"></a>

## UMaterialGraphSchema::OnPromoteToParameter

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 324 · prototype

```
void UMaterialGraphSchema::OnPromoteToParameter(const FToolMenuContext & InMenuContext)
```

Комментарий исходника

```
Will promote selected pin to a parameter of the pin type
```

<a id="sym-1115694"></a>

## UMaterialGraphSchema::OnCanPromoteToParameter

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 327 · prototype

```
bool UMaterialGraphSchema::OnCanPromoteToParameter(const FToolMenuContext & InMenuContext)
```

Комментарий исходника

```
Used to know if we can promote selected pin to a parameter of the pin type
```

<a id="sym-1115695"></a>

## UMaterialGraphSchema::GetOnPromoteToParameterClass

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialGraphSchema.h, строка 330 · prototype

```
UClass * UMaterialGraphSchema::GetOnPromoteToParameterClass(const UEdGraphPin * TargetPin) const
```

Комментарий исходника

```
Will  return the UClass to create from the Pin Type
```

<a id="sym-1115696"></a>

## UMaterialShaderValueTypeObject::Get

Source/Editor/UnrealEd/Classes/MaterialGraph/MaterialShaderValueTypeObject.h, строка 27 · prototype

```
UMaterialShaderValueTypeObject * UMaterialShaderValueTypeObject::Get(UE::Shader::EValueType InType)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131155)

Комментарий исходника

```
Get or create the flyweight singleton for a given EValueType. Returns nullptr for EValueType::Void or if GEditor is not available.
```

<a id="sym-1115697"></a>

## UMaterialEditorOptions::Get

Source/Editor/UnrealEd/Classes/Preferences/MaterialEditorOptions.h, строка 61 · prototype

```
UMaterialEditorOptions * UMaterialEditorOptions::Get()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131871)

<a id="sym-1115698"></a>

## UMaterialEditorOptions::GetPreviewMesh

Source/Editor/UnrealEd/Classes/Preferences/MaterialEditorOptions.h, строка 64 · prototype

```
UObject * UMaterialEditorOptions::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131872)

Комментарий исходника

```
Loads and returns the preview mesh or default preview mesh if none
```

<a id="sym-1115699"></a>

## UMaterialEditorOptions::SetPreviewMesh

Source/Editor/UnrealEd/Classes/Preferences/MaterialEditorOptions.h, строка 67 · prototype

```
void UMaterialEditorOptions::SetPreviewMesh(UObject * InPreviewMesh)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131873)

Комментарий исходника

```
Changes the preview mesh
```

<a id="sym-1115700"></a>

## FViewportConfigOptions::FViewportConfigOptions

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 70 · function

```
FViewportConfigOptions::FViewportConfigOptions()
```

AST · строки 70–76

```
71 Инициализирует — : ViewModeIndex(EViewModeIndex::VMI_Lit) , ViewFOV(53.43f) , CameraSpeedSetting_DEPRECATED(4) , CameraSpeedScalar_DEPRECATED(1.0f) , CameraFollowMode(EAnimationViewportCameraFollowMode::None)
76 Пустое тело функции.
```

<a id="sym-1115701"></a>

## FViewportConfigOptions::SetToDefault

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 78 · prototype

```
void FViewportConfigOptions::SetToDefault()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131847)

<a id="sym-1115702"></a>

## FAssetEditorOptions::FAssetEditorOptions

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 87 · function

```
FAssetEditorOptions::FAssetEditorOptions()
```

Передаёт управление SetViewportConfigsToDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает SetViewportConfigsToDefault()
```

<a id="sym-1115703"></a>

## FAssetEditorOptions::FAssetEditorOptions

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 92 · function

```
FAssetEditorOptions::FAssetEditorOptions(const FName & InContext)
```

AST · строки 92–96

```
93 Инициализирует — : Context(InContext)
95 Вызывает SetViewportConfigsToDefault()
```

<a id="sym-1115704"></a>

## FAssetEditorOptions::operator ==

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 106 · function

```
bool FAssetEditorOptions::operator ==(const FAssetEditorOptions & InOptions) const
```

Результат определяет оператор == для левого операнда InOptions.Context и правого операнда Context.

AST · строки 106–109

```
108 Возвращает InOptions.Context == Context
```

<a id="sym-1115705"></a>

## FAssetEditorOptions::SetViewportConfigsToDefault

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 111 · prototype

```
void FAssetEditorOptions::SetViewportConfigsToDefault()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131848)

<a id="sym-1115706"></a>

## UPersonaOptions::SetShowGrid

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 266 · prototype

```
void UPersonaOptions::SetShowGrid(bool bInShowGrid)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131850)

<a id="sym-1115707"></a>

## UPersonaOptions::SetHighlightOrigin

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 267 · prototype

```
void UPersonaOptions::SetHighlightOrigin(bool bInHighlightOrigin)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131851)

<a id="sym-1115708"></a>

## UPersonaOptions::SetAutoAlignFloorToMesh

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 268 · prototype

```
void UPersonaOptions::SetAutoAlignFloorToMesh(bool bInAutoAlignFloorToMesh)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131853)

<a id="sym-1115709"></a>

## UPersonaOptions::SetMuteAudio

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 269 · prototype

```
void UPersonaOptions::SetMuteAudio(bool bInMuteAudio)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131854)

<a id="sym-1115710"></a>

## UPersonaOptions::SetViewModeIndex

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 270 · prototype

```
void UPersonaOptions::SetViewModeIndex(FName InContext,EViewModeIndex InViewModeIndex,int32 InViewportIndex)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131852)

<a id="sym-1115711"></a>

## UPersonaOptions::SetViewFOV

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 271 · prototype

```
void UPersonaOptions::SetViewFOV(FName InContext,float InViewFOV,int32 InViewportIndex)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131855)

<a id="sym-1115712"></a>

## UPersonaOptions::SetCameraSpeedSettings

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 272 · prototype

```
void UPersonaOptions::SetCameraSpeedSettings(FName InContext,const FEditorViewportCameraSpeedSettings & SpeedSettings,int32 InViewportIndex)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131856)

<a id="sym-1115713"></a>

## UPersonaOptions::SetCameraSpeed

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 274 · prototype

```
void UPersonaOptions::SetCameraSpeed(FName InContext,int32 InCameraSpeed,int32 InViewportIndex)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131857)

<a id="sym-1115714"></a>

## UPersonaOptions::SetCameraSpeedScalar

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 276 · prototype

```
void UPersonaOptions::SetCameraSpeedScalar(FName InContext,float InCameraSpeedScalar,int32 InViewportIndex)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131858)

<a id="sym-1115715"></a>

## UPersonaOptions::SetViewCameraFollow

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 277 · prototype

```
void UPersonaOptions::SetViewCameraFollow(FName InContext,EAnimationViewportCameraFollowMode InCameraFollowMode,FName InCameraFollowBoneName,int32 InViewportIndex)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131859)

<a id="sym-1115716"></a>

## UPersonaOptions::SetDefaultLocalAxesSelection

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 278 · prototype

```
void UPersonaOptions::SetDefaultLocalAxesSelection(uint32 InDefaultLocalAxesSelection)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131860)

<a id="sym-1115717"></a>

## UPersonaOptions::SetDefaultBoneDrawSelection

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 279 · prototype

```
void UPersonaOptions::SetDefaultBoneDrawSelection(uint32 InDefaultBoneAxesSelection)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131861)

<a id="sym-1115718"></a>

## UPersonaOptions::SetShowMeshStats

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 280 · prototype

```
void UPersonaOptions::SetShowMeshStats(int32 InShowMeshStats)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131862)

<a id="sym-1115719"></a>

## UPersonaOptions::SetSectionTimingNodeColor

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 281 · prototype

```
void UPersonaOptions::SetSectionTimingNodeColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131863)

<a id="sym-1115720"></a>

## UPersonaOptions::SetNotifyTimingNodeColor

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 282 · prototype

```
void UPersonaOptions::SetNotifyTimingNodeColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131864)

<a id="sym-1115721"></a>

## UPersonaOptions::SetBranchingPointTimingNodeColor

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 283 · prototype

```
void UPersonaOptions::SetBranchingPointTimingNodeColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131865)

<a id="sym-1115722"></a>

## UPersonaOptions::GetAssetEditorOptions

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 284 · prototype

```
FAssetEditorOptions & UPersonaOptions::GetAssetEditorOptions(const FName & InContext)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131866)

<a id="sym-1115723"></a>

## UPersonaOptions::GetAllowIncompatibleSkeletonSelection

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 285 · prototype

```
bool UPersonaOptions::GetAllowIncompatibleSkeletonSelection() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131869)

<a id="sym-1115724"></a>

## UPersonaOptions::SetAllowIncompatibleSkeletonSelection

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 286 · prototype

```
void UPersonaOptions::SetAllowIncompatibleSkeletonSelection(bool bState)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131870)

<a id="sym-1115725"></a>

## UPersonaOptions::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 288 · prototype

```
UPersonaOptions::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnUpdateSettingsMulticaster,const UPersonaOptions *,EPropertyChangeType::Type)
```

Явное объявление · строки 288–288

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateSettingsMulticaster,const UPersonaOptions *,EPropertyChangeType::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1115726"></a>

## UPersonaOptions::RegisterOnUpdateSettings

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 291 · function

```
FDelegateHandle UPersonaOptions::RegisterOnUpdateSettings(const FOnUpdateSettingsMulticaster::FDelegate & Delegate)
```

Возвращает результат OnSettingsChange.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает OnSettingsChange.Add(Delegate)
```

<a id="sym-1115727"></a>

## UPersonaOptions::UnregisterOnUpdateSettings

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 296 · function

```
void UPersonaOptions::UnregisterOnUpdateSettings(FDelegateHandle Object)
```

Передаёт управление OnSettingsChange.Remove с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает OnSettingsChange.Remove(Object)
```

<a id="sym-1115728"></a>

## UPersonaOptions::GetAllowedAnimationEditorTracks

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 301 · function

```
FNamePermissionList & UPersonaOptions::GetAllowedAnimationEditorTracks()
```

Границы Ctags · строки 301–301

```
301 Возвращает AllowedAnimationEditorTracks
```

<a id="sym-1115729"></a>

## UPersonaOptions::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 307 · prototype

```
UPersonaOptions::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsClassAllowed,const UClass *)
```

Явное объявление · строки 307–307

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsClassAllowed,const UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1115730"></a>

## UPersonaOptions::SetOnIsClassAllowed

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 310 · function

```
void UPersonaOptions::SetOnIsClassAllowed(const FOnIsClassAllowed & InOnIsClassAllowed)
```

Выполняет присваивание OnIsClassAllowedDelegate из InOnIsClassAllowed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 310–313

```
312 Записывает в OnIsClassAllowedDelegate значение InOnIsClassAllowed
```

<a id="sym-1115731"></a>

## UPersonaOptions::IsAllowedClass

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 316 · function

```
bool UPersonaOptions::IsAllowedClass(const UClass * InClass) const
```

AST · строки 316–319

```
318 Возвращает OnIsClassAllowedDelegate.IsBound() == false || OnIsClassAllowedDelegate.Execute(InClass)
```

<a id="sym-1115732"></a>

## UPersonaOptions::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 321 · prototype

```
UPersonaOptions::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsPropertyAllowed,const FProperty *)
```

Явное объявление · строки 321–321

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsPropertyAllowed,const FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1115733"></a>

## UPersonaOptions::SetOnIsPropertyAllowed

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 324 · function

```
void UPersonaOptions::SetOnIsPropertyAllowed(const FOnIsPropertyAllowed & InOnIsPropertyAllowed)
```

Выполняет присваивание OnIsPropertyAllowedDelegate из InOnIsPropertyAllowed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–327

```
326 Записывает в OnIsPropertyAllowedDelegate значение InOnIsPropertyAllowed
```

<a id="sym-1115734"></a>

## UPersonaOptions::IsAllowedProperty

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 330 · function

```
bool UPersonaOptions::IsAllowedProperty(const FProperty * InProperty) const
```

AST · строки 330–333

```
332 Возвращает OnIsPropertyAllowedDelegate.IsBound() == false || OnIsPropertyAllowedDelegate.Execute(InProperty)
```

<a id="sym-1115735"></a>

## UPersonaOptions::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Preferences/PersonaOptions.h, строка 337 · prototype

```
void UPersonaOptions::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131868)

Комментарий исходника

```
UObject interface
```

<a id="sym-1115736"></a>

## FEditorKeyBinding::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdKeyBindings.h, строка 19 · prototype

```
FEditorKeyBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115737"></a>

## FEditorKeyBinding::FEditorKeyBinding

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdKeyBindings.h, строка 36 · function

```
FEditorKeyBinding::FEditorKeyBinding()
```

AST · строки 36–40

```
37 Инициализирует — : bCtrlDown(false) , bAltDown(false) , bShiftDown(false)
40 Пустое тело функции.
```

<a id="sym-1115738"></a>

## FEditorCommandCategory::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 20 · prototype

```
FEditorCommandCategory::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115739"></a>

## FEditorCommand::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 34 · prototype

```
FEditorCommand::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115740"></a>

## FClassPickerDefaults::FClassPickerDefaults

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 56 · function

```
GENERATED_USTRUCT_BODY () FClassPickerDefaults::FClassPickerDefaults()
```

AST · строки 56–57

```
57 Пустое тело функции.
```

<a id="sym-1115741"></a>

## FClassPickerDefaults::FClassPickerDefaults

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 59 · function

```
FClassPickerDefaults::FClassPickerDefaults(const FString & InClassName,const FString & InAssetClass)
```

AST · строки 59–62

```
60 Инициализирует — : ClassName(InClassName) , AssetClass(InAssetClass)
62 Пустое тело функции.
```

<a id="sym-1115742"></a>

## FClassPickerDefaults::FClassPickerDefaults

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 64 · function

```
FClassPickerDefaults::FClassPickerDefaults(FString && InClassName,FString && InAssetClass)
```

AST · строки 64–67

```
65 Инициализирует — : ClassName(MoveTemp(InClassName)) , AssetClass(MoveTemp(InAssetClass))
67 Пустое тело функции.
```

<a id="sym-1115743"></a>

## FClassPickerDefaults::GetName

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 78 · prototype

```
FText FClassPickerDefaults::GetName() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135263)

Комментарий исходника

```
Gets the localized name text for the class
```

<a id="sym-1115744"></a>

## FClassPickerDefaults::GetDescription

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 81 · prototype

```
FText FClassPickerDefaults::GetDescription() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135264)

Комментарий исходника

```
Gets the localized descriptive text for the class
```

<a id="sym-1115745"></a>

## UUnrealEdOptions::DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 111 · prototype

```
UUnrealEdOptions::DECLARE_DELEGATE_RetVal(const TArray<FClassPickerDefaults> &,FGetNewAssetDefaultClasses)
```

Явное объявление · строки 111–111

```
Объявляет одноадресный делегат. Аргументы объявления — (const TArray<FClassPickerDefaults> &,FGetNewAssetDefaultClasses). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1115746"></a>

## UUnrealEdOptions::OnGetNewAssetDefaultClasses

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 112 · function

```
FGetNewAssetDefaultClasses & UUnrealEdOptions::OnGetNewAssetDefaultClasses()
```

Границы Ctags · строки 112–112

```
112 Возвращает GetNewAssetDefaultClassesDelegate
```

<a id="sym-1115747"></a>

## UUnrealEdOptions::GetNewAssetDefaultClasses

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 115 · function

```
const TArray<FClassPickerDefaults> & UUnrealEdOptions::GetNewAssetDefaultClasses() const
```

Границы Ctags · строки 115–118

```
117 Возвращает GetNewAssetDefaultClassesDelegate.IsBound() ? GetNewAssetDefaultClassesDelegate.Execute() : NewAssetDefaultClasses
```

<a id="sym-1115748"></a>

## UUnrealEdOptions::DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 121 · prototype

```
UUnrealEdOptions::DECLARE_DELEGATE_RetVal(bool,FIsCPPAllowed)
```

Явное объявление · строки 121–121

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsCPPAllowed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1115749"></a>

## UUnrealEdOptions::OnIsCPPAllowed

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 122 · function

```
FIsCPPAllowed & UUnrealEdOptions::OnIsCPPAllowed()
```

Границы Ctags · строки 122–122

```
122 Возвращает IsCPPAllowedDelegate
```

<a id="sym-1115750"></a>

## UUnrealEdOptions::IsCPPAllowed

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 125 · function

```
bool UUnrealEdOptions::IsCPPAllowed()
```

AST · строки 125–125

```
125 Возвращает IsCPPAllowedDelegate.IsBound() ? IsCPPAllowedDelegate.Execute() : true
```

<a id="sym-1115751"></a>

## UUnrealEdOptions::PostInitProperties

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 131 · prototype

```
void UUnrealEdOptions::PostInitProperties()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135266)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115752"></a>

## UUnrealEdOptions::GenerateCommandMap

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 137 · prototype

```
void UUnrealEdOptions::GenerateCommandMap()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135292)

Комментарий исходника

```
Generates a mapping from commnands to their parent sets for quick lookup.
```

<a id="sym-1115753"></a>

## UUnrealEdOptions::GetExecCommand

Source/Editor/UnrealEd/Classes/Preferences/UnrealEdOptions.h, строка 148 · prototype

```
FString UUnrealEdOptions::GetExecCommand(FKey Key,bool bAltDown,bool bCtrlDown,bool bShiftDown,FName EditorSet)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135293)

Комментарий исходника

```
Attempts to locate a exec command bound to a hotkey.

@param Key			Key name
@param bAltDown		Whether or not ALT is pressed.
@param bCtrlDown		Whether or not CONTROL is pressed.
@param bShiftDown	Whether or not SHIFT is pressed.
@param EditorSet		Set of bindings to search in.
```

<a id="sym-1115754"></a>

## UClassViewerSettings::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Settings/ClassViewerSettings.h, строка 57 · prototype

```
UClassViewerSettings::DECLARE_EVENT_OneParam(UClassViewerSettings,FSettingChangedEvent,FName)
```

Явное объявление · строки 57–57

```
Объявляет событие. Аргументы объявления — (UClassViewerSettings,FSettingChangedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1115755"></a>

## UClassViewerSettings::OnSettingChanged

Source/Editor/UnrealEd/Classes/Settings/ClassViewerSettings.h, строка 58 · function

```
FSettingChangedEvent & UClassViewerSettings::OnSettingChanged()
```

Границы Ctags · строки 58–58

```
58 Возвращает SettingChangedEvent
```

<a id="sym-1115756"></a>

## UClassViewerSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Settings/ClassViewerSettings.h, строка 63 · prototype

```
void UClassViewerSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133121)

Комментарий исходника

```
UObject overrides
```

<a id="sym-1115757"></a>

## UClassViewerSettings::PostInitProperties

Source/Editor/UnrealEd/Classes/Settings/ClassViewerSettings.h, строка 64 · prototype

```
void UClassViewerSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133122)

<a id="sym-1115758"></a>

## UClassViewerSettings::PostLoad

Source/Editor/UnrealEd/Classes/Settings/ClassViewerSettings.h, строка 65 · prototype

```
void UClassViewerSettings::PostLoad()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133123)

<a id="sym-1115759"></a>

## UClassViewerSettings::FixupShortNames

Source/Editor/UnrealEd/Classes/Settings/ClassViewerSettings.h, строка 67 · prototype

```
void UClassViewerSettings::FixupShortNames()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133124)

<a id="sym-1115760"></a>

## UContentBrowserSettings::SetDisplayEngineFolder

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 79 · function

```
void UContentBrowserSettings::SetDisplayEngineFolder(bool bInDisplayEngineFolder)
```

Выполняет присваивание DisplayEngineFolder из bInDisplayEngineFolder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в DisplayEngineFolder значение bInDisplayEngineFolder
```

<a id="sym-1115761"></a>

## UContentBrowserSettings::GetDisplayEngineFolder

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 85 · function

```
bool UContentBrowserSettings::GetDisplayEngineFolder() const
```

AST · строки 85–88

```
87 Возвращает DisplayEngineFolder
```

<a id="sym-1115762"></a>

## UContentBrowserSettings::SetDisplayDevelopersFolder

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 91 · function

```
void UContentBrowserSettings::SetDisplayDevelopersFolder(bool bInDisplayDevelopersFolder)
```

Выполняет присваивание DisplayDevelopersFolder из bInDisplayDevelopersFolder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в DisplayDevelopersFolder значение bInDisplayDevelopersFolder
```

<a id="sym-1115763"></a>

## UContentBrowserSettings::GetDisplayDevelopersFolder

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 97 · function

```
bool UContentBrowserSettings::GetDisplayDevelopersFolder() const
```

AST · строки 97–100

```
99 Возвращает DisplayDevelopersFolder
```

<a id="sym-1115764"></a>

## UContentBrowserSettings::SetDisplayL10NFolder

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 103 · function

```
void UContentBrowserSettings::SetDisplayL10NFolder(bool bInDisplayL10NFolder)
```

Выполняет присваивание DisplayL10NFolder из bInDisplayL10NFolder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в DisplayL10NFolder значение bInDisplayL10NFolder
```

<a id="sym-1115765"></a>

## UContentBrowserSettings::GetDisplayL10NFolder

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 109 · function

```
bool UContentBrowserSettings::GetDisplayL10NFolder() const
```

AST · строки 109–112

```
111 Возвращает DisplayL10NFolder
```

<a id="sym-1115766"></a>

## UContentBrowserSettings::SetDisplayPluginFolders

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 115 · function

```
void UContentBrowserSettings::SetDisplayPluginFolders(bool bInDisplayPluginFolders)
```

Выполняет присваивание DisplayPluginFolders из bInDisplayPluginFolders. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в DisplayPluginFolders значение bInDisplayPluginFolders
```

<a id="sym-1115767"></a>

## UContentBrowserSettings::GetDisplayPluginFolders

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 121 · function

```
bool UContentBrowserSettings::GetDisplayPluginFolders() const
```

AST · строки 121–124

```
123 Возвращает DisplayPluginFolders
```

<a id="sym-1115768"></a>

## UContentBrowserSettings::SetDisplayFavorites

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 127 · function

```
void UContentBrowserSettings::SetDisplayFavorites(bool bInDisplayFavorites)
```

Выполняет присваивание DisplayFavorites из bInDisplayFavorites. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в DisplayFavorites значение bInDisplayFavorites
```

<a id="sym-1115769"></a>

## UContentBrowserSettings::GetDisplayFavorites

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 133 · function

```
bool UContentBrowserSettings::GetDisplayFavorites() const
```

AST · строки 133–136

```
135 Возвращает DisplayFavorites
```

<a id="sym-1115770"></a>

## UContentBrowserSettings::SetDockCollections

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 140 · function

```
void UContentBrowserSettings::SetDockCollections(bool bInDockCollections)
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-1115771"></a>

## UContentBrowserSettings::GetDockCollections

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 146 · function

```
bool UContentBrowserSettings::GetDockCollections() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 146–149

```
148 Возвращает true
```

<a id="sym-1115772"></a>

## UContentBrowserSettings::SetDisplayCppFolders

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 152 · function

```
void UContentBrowserSettings::SetDisplayCppFolders(bool bDisplay)
```

Выполняет присваивание DisplayCppFolders из bDisplay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в DisplayCppFolders значение bDisplay
```

<a id="sym-1115773"></a>

## UContentBrowserSettings::GetDisplayCppFolders

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 158 · function

```
bool UContentBrowserSettings::GetDisplayCppFolders() const
```

AST · строки 158–161

```
160 Возвращает DisplayCppFolders
```

<a id="sym-1115774"></a>

## UContentBrowserSettings::SetIncludeClassNames

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 164 · function

```
void UContentBrowserSettings::SetIncludeClassNames(bool bInclude)
```

Выполняет присваивание IncludeClassNames из bInclude. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–167

```
166 Записывает в IncludeClassNames значение bInclude
```

<a id="sym-1115775"></a>

## UContentBrowserSettings::GetIncludeClassNames

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 170 · function

```
bool UContentBrowserSettings::GetIncludeClassNames() const
```

AST · строки 170–173

```
172 Возвращает IncludeClassNames
```

<a id="sym-1115776"></a>

## UContentBrowserSettings::SetIncludeAssetPaths

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 176 · function

```
void UContentBrowserSettings::SetIncludeAssetPaths(bool bInclude)
```

Выполняет присваивание IncludeAssetPaths из bInclude. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в IncludeAssetPaths значение bInclude
```

<a id="sym-1115777"></a>

## UContentBrowserSettings::GetIncludeAssetPaths

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 182 · function

```
bool UContentBrowserSettings::GetIncludeAssetPaths() const
```

AST · строки 182–185

```
184 Возвращает IncludeAssetPaths
```

<a id="sym-1115778"></a>

## UContentBrowserSettings::SetIncludeCollectionNames

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 188 · function

```
void UContentBrowserSettings::SetIncludeCollectionNames(bool bInclude)
```

Выполняет присваивание IncludeCollectionNames из bInclude. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–191

```
190 Записывает в IncludeCollectionNames значение bInclude
```

<a id="sym-1115779"></a>

## UContentBrowserSettings::GetIncludeCollectionNames

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 194 · function

```
bool UContentBrowserSettings::GetIncludeCollectionNames() const
```

AST · строки 194–197

```
196 Возвращает IncludeCollectionNames
```

<a id="sym-1115780"></a>

## UContentBrowserSettings::SetAlwaysExpandTooltips

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 200 · function

```
void UContentBrowserSettings::SetAlwaysExpandTooltips(bool bIsExpanded)
```

Выполняет присваивание AlwaysExpandTooltips из bIsExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в AlwaysExpandTooltips значение bIsExpanded
```

<a id="sym-1115781"></a>

## UContentBrowserSettings::GetAlwaysExpandTooltips

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 206 · function

```
bool UContentBrowserSettings::GetAlwaysExpandTooltips() const
```

AST · строки 206–209

```
208 Возвращает AlwaysExpandTooltips
```

<a id="sym-1115782"></a>

## UContentBrowserSettings::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 216 · prototype

```
UContentBrowserSettings::DECLARE_EVENT_OneParam(UContentBrowserSettings,FSettingChangedEvent,FName)
```

Явное объявление · строки 216–216

```
Объявляет событие. Аргументы объявления — (UContentBrowserSettings,FSettingChangedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1115783"></a>

## UContentBrowserSettings::OnSettingChanged

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 217 · function

```
FSettingChangedEvent & UContentBrowserSettings::OnSettingChanged()
```

Границы Ctags · строки 217–217

```
217 Возвращает SettingChangedEvent
```

<a id="sym-1115784"></a>

## UContentBrowserSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Settings/ContentBrowserSettings.h, строка 223 · prototype

```
void UContentBrowserSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133119)

<a id="sym-1115785"></a>

## UEditorExperimentalSettings::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Settings/EditorExperimentalSettings.h, строка 163 · prototype

```
UEditorExperimentalSettings::DECLARE_EVENT_OneParam(UEditorExperimentalSettings,FSettingChangedEvent,FName)
```

Явное объявление · строки 163–163

```
Объявляет событие. Аргументы объявления — (UEditorExperimentalSettings,FSettingChangedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1115786"></a>

## UEditorExperimentalSettings::OnSettingChanged

Source/Editor/UnrealEd/Classes/Settings/EditorExperimentalSettings.h, строка 164 · function

```
FSettingChangedEvent & UEditorExperimentalSettings::OnSettingChanged()
```

Границы Ctags · строки 164–167

```
166 Возвращает SettingChangedEvent
```

<a id="sym-1115787"></a>

## UEditorExperimentalSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Settings/EditorExperimentalSettings.h, строка 172 · prototype

```
void UEditorExperimentalSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133129)

Комментарий исходника

```
UObject overrides
```

<a id="sym-1115788"></a>

## UEditorExperimentalSettings::PostInitProperties

Source/Editor/UnrealEd/Classes/Settings/EditorExperimentalSettings.h, строка 173 · prototype

```
void UEditorExperimentalSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133128)

<a id="sym-1115789"></a>

## FAutoReimportWildcard::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Settings/EditorLoadingSavingSettings.h, строка 49 · prototype

```
FAutoReimportWildcard::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115790"></a>

## FAutoReimportDirectoryConfig::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Settings/EditorLoadingSavingSettings.h, строка 65 · prototype

```
FAutoReimportDirectoryConfig::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115791"></a>

## FAutoReimportDirectoryConfig::FParseContext::FParseContext

Source/Editor/UnrealEd/Classes/Settings/EditorLoadingSavingSettings.h, строка 83 · prototype

```
FAutoReimportDirectoryConfig::FParseContext::FParseContext(bool bInEnableLogging=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133137)

<a id="sym-1115792"></a>

## FAutoReimportDirectoryConfig::ParseSourceDirectoryAndMountPoint

Source/Editor/UnrealEd/Classes/Settings/EditorLoadingSavingSettings.h, строка 87 · prototype

```
bool FAutoReimportDirectoryConfig::ParseSourceDirectoryAndMountPoint(FString & SourceDirectory,FString & MountPoint,const FParseContext & InContext=FParseContext ())
```

[Разбор связанной реализации](symbols-1134.md#sym-1133138)

Комментарий исходника

```
Parse and validate the specified source directory / mount point combination
```

<a id="sym-1115793"></a>

## UEditorLoadingSavingSettings::SccHackInitialize

Source/Editor/UnrealEd/Classes/Settings/EditorLoadingSavingSettings.h, строка 226 · prototype

```
void UEditorLoadingSavingSettings::SccHackInitialize()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133131)

Комментарий исходника

```
@todo thomass: proper settings support for source control module
```

<a id="sym-1115794"></a>

## UEditorLoadingSavingSettings::GetAutomaticallyCheckoutOnAssetModification

Source/Editor/UnrealEd/Classes/Settings/EditorLoadingSavingSettings.h, строка 228 · prototype

```
bool UEditorLoadingSavingSettings::GetAutomaticallyCheckoutOnAssetModification() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133134)

<a id="sym-1115795"></a>

## UEditorLoadingSavingSettings::SetAutomaticallyCheckoutOnAssetModificationOverride

Source/Editor/UnrealEd/Classes/Settings/EditorLoadingSavingSettings.h, строка 230 · prototype

```
void UEditorLoadingSavingSettings::SetAutomaticallyCheckoutOnAssetModificationOverride(bool InValue)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133135)

<a id="sym-1115796"></a>

## UEditorLoadingSavingSettings::ResetAutomaticallyCheckoutOnAssetModificationOverride

Source/Editor/UnrealEd/Classes/Settings/EditorLoadingSavingSettings.h, строка 232 · prototype

```
void UEditorLoadingSavingSettings::ResetAutomaticallyCheckoutOnAssetModificationOverride()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133136)

<a id="sym-1115797"></a>

## UEditorLoadingSavingSettings::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Settings/EditorLoadingSavingSettings.h, строка 241 · prototype

```
UEditorLoadingSavingSettings::DECLARE_EVENT_OneParam(UEditorLoadingSavingSettings,FSettingChangedEvent,FName)
```

Явное объявление · строки 241–241

```
Объявляет событие. Аргументы объявления — (UEditorLoadingSavingSettings,FSettingChangedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1115798"></a>

## UEditorLoadingSavingSettings::OnSettingChanged

Source/Editor/UnrealEd/Classes/Settings/EditorLoadingSavingSettings.h, строка 242 · function

```
FSettingChangedEvent & UEditorLoadingSavingSettings::OnSettingChanged()
```

Границы Ctags · строки 242–242

```
242 Возвращает SettingChangedEvent
```

<a id="sym-1115799"></a>

## UEditorLoadingSavingSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Settings/EditorLoadingSavingSettings.h, строка 246 · prototype

```
void UEditorLoadingSavingSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133132)

<a id="sym-1115800"></a>

## UEditorLoadingSavingSettings::PostInitProperties

Source/Editor/UnrealEd/Classes/Settings/EditorLoadingSavingSettings.h, строка 247 · prototype

```
void UEditorLoadingSavingSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133133)

<a id="sym-1115801"></a>

## UEditorStyleSettings::Init

Source/Editor/UnrealEd/Classes/Settings/EditorStyleSettings.h, строка 42 · prototype

```
void UEditorStyleSettings::Init()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132922)

<a id="sym-1115802"></a>

## UEditorStyleSettings::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Settings/EditorStyleSettings.h, строка 212 · prototype

```
UEditorStyleSettings::DECLARE_EVENT_OneParam(UEditorStyleSettings,FSettingChangedEvent,FName)
```

Явное объявление · строки 212–212

```
Объявляет событие. Аргументы объявления — (UEditorStyleSettings,FSettingChangedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1115803"></a>

## UEditorStyleSettings::OnSettingChanged

Source/Editor/UnrealEd/Classes/Settings/EditorStyleSettings.h, строка 213 · function

```
FSettingChangedEvent & UEditorStyleSettings::OnSettingChanged()
```

Границы Ctags · строки 213–213

```
213 Возвращает SettingChangedEvent
```

<a id="sym-1115804"></a>

## UEditorStyleSettings::GetSubduedSelectionColor

Source/Editor/UnrealEd/Classes/Settings/EditorStyleSettings.h, строка 216 · prototype

```
FLinearColor UEditorStyleSettings::GetSubduedSelectionColor() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132923)

Комментарий исходника

```
@return A subdued version of the users selection color (for use with inactive selection)
```

<a id="sym-1115805"></a>

## UEditorStyleSettings::OnImportBegin

Source/Editor/UnrealEd/Classes/Settings/EditorStyleSettings.h, строка 218 · prototype

```
bool UEditorStyleSettings::OnImportBegin(const FString & ImportFromPath)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132925)

<a id="sym-1115806"></a>

## UEditorStyleSettings::OnExportBegin

Source/Editor/UnrealEd/Classes/Settings/EditorStyleSettings.h, строка 219 · prototype

```
bool UEditorStyleSettings::OnExportBegin(const FString & ExportToPath)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132927)

<a id="sym-1115807"></a>

## UEditorStyleSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Settings/EditorStyleSettings.h, строка 224 · prototype

```
void UEditorStyleSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132924)

Комментарий исходника

```
UObject overrides
```

<a id="sym-1115808"></a>

## UEditorStyleSettings::OnPropertyChanged

Source/Editor/UnrealEd/Classes/Settings/EditorStyleSettings.h, строка 227 · prototype

```
void UEditorStyleSettings::OnPropertyChanged(FName InPropertyName)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132926)

<a id="sym-1115809"></a>

## ULevelEditorMiscSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Settings/LevelEditorMiscSettings.h, строка 111 · prototype

```
void ULevelEditorMiscSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133142)

<a id="sym-1115810"></a>

## FNetworkEmulationPacketSettings::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 19 · prototype

```
FNetworkEmulationPacketSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115811"></a>

## FLevelEditorPlayNetworkEmulationSettings::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 45 · prototype

```
FLevelEditorPlayNetworkEmulationSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115812"></a>

## FLevelEditorPlayNetworkEmulationSettings::IsCustomProfile

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 66 · prototype

```
bool FLevelEditorPlayNetworkEmulationSettings::IsCustomProfile() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133031)

<a id="sym-1115813"></a>

## FLevelEditorPlayNetworkEmulationSettings::IsEmulationEnabledForTarget

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 68 · prototype

```
bool FLevelEditorPlayNetworkEmulationSettings::IsEmulationEnabledForTarget(NetworkEmulationTarget CurrentTarget) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133032)

<a id="sym-1115814"></a>

## FLevelEditorPlayNetworkEmulationSettings::ConvertToNetDriverSettings

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 71 · prototype

```
void FLevelEditorPlayNetworkEmulationSettings::ConvertToNetDriverSettings(FPacketSimulationSettings & OutNetDriverSettings) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133033)

Комментарий исходника

```
Convert the PIE settings into NetDriver settings
```

<a id="sym-1115815"></a>

## FLevelEditorPlayNetworkEmulationSettings::BuildPacketSettingsForCmdLine

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 74 · prototype

```
FString FLevelEditorPlayNetworkEmulationSettings::BuildPacketSettingsForCmdLine() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133034)

Комментарий исходника

```
Convert the PIE settings into CmdLine settings
```

<a id="sym-1115816"></a>

## FLevelEditorPlayNetworkEmulationSettings::BuildPacketSettingsForURL

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 77 · prototype

```
FString FLevelEditorPlayNetworkEmulationSettings::BuildPacketSettingsForURL() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133035)

Комментарий исходника

```
Convert the PIE settings into URL settings
```

<a id="sym-1115817"></a>

## FLevelEditorPlayNetworkEmulationSettings::OnPostInitProperties

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 79 · prototype

```
void FLevelEditorPlayNetworkEmulationSettings::OnPostInitProperties()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133036)

<a id="sym-1115818"></a>

## FLevelEditorPlayNetworkEmulationSettings::OnPostEditChange

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 80 · prototype

```
void FLevelEditorPlayNetworkEmulationSettings::OnPostEditChange(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133037)

<a id="sym-1115819"></a>

## FLevelEditorPlayNetworkEmulationSettingsDetail::MakeInstance

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 88 · prototype

```
TSharedRef<IPropertyTypeCustomization> FLevelEditorPlayNetworkEmulationSettingsDetail::MakeInstance()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133023)

<a id="sym-1115820"></a>

## FLevelEditorPlayNetworkEmulationSettingsDetail::CustomizeHeader

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 91 · prototype

```
void FLevelEditorPlayNetworkEmulationSettingsDetail::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133024)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1115821"></a>

## FLevelEditorPlayNetworkEmulationSettingsDetail::CustomizeChildren

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 92 · prototype

```
void FLevelEditorPlayNetworkEmulationSettingsDetail::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133025)

<a id="sym-1115822"></a>

## FLevelEditorPlayNetworkEmulationSettingsDetail::GetSelectedNetworkEmulationProfile

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 94 · prototype

```
FText FLevelEditorPlayNetworkEmulationSettingsDetail::GetSelectedNetworkEmulationProfile() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133029)

<a id="sym-1115823"></a>

## FLevelEditorPlayNetworkEmulationSettingsDetail::OnGetProfilesMenuContent

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 97 · prototype

```
TSharedRef<SWidget> FLevelEditorPlayNetworkEmulationSettingsDetail::OnGetProfilesMenuContent() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133027)

Комментарий исходника

```
Combo button handlers
```

<a id="sym-1115824"></a>

## FLevelEditorPlayNetworkEmulationSettingsDetail::OnEmulationProfileChanged

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 98 · prototype

```
void FLevelEditorPlayNetworkEmulationSettingsDetail::OnEmulationProfileChanged(int32 Index) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133028)

<a id="sym-1115825"></a>

## FLevelEditorPlayNetworkEmulationSettingsDetail::HandleAreSettingsEnabled

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 100 · prototype

```
bool FLevelEditorPlayNetworkEmulationSettingsDetail::HandleAreSettingsEnabled() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133026)

<a id="sym-1115826"></a>

## FLevelEditorPlayNetworkEmulationSettingsDetail::IsNetworkEmulationAvailable

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlayNetworkEmulationSettings.h, строка 106 · prototype

```
bool FLevelEditorPlayNetworkEmulationSettingsDetail::IsNetworkEmulationAvailable() const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133030)

Комментарий исходника

```
Checks to see if separate server was launched, the number of player clients
is greater than one, or if the current net play mode is not standalone
```

<a id="sym-1115827"></a>

## FPlayScreenResolution::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 159 · prototype

```
FPlayScreenResolution::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115828"></a>

## FPlayScreenResolution::PostInitProperties

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 196 · prototype

```
void FPlayScreenResolution::PostInitProperties()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133146)

<a id="sym-1115829"></a>

## UCommonResolutionMenuContext::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 206 · prototype

```
UCommonResolutionMenuContext::DECLARE_DELEGATE_RetVal_OneParam(FUIAction,FGetUIActionFromLevelPlaySettings,const FPlayScreenResolution &)
```

Явное объявление · строки 206–206

```
Объявляет одноадресный делегат. Аргументы объявления — (FUIAction,FGetUIActionFromLevelPlaySettings,const FPlayScreenResolution &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1115830"></a>

## ULevelEditorPlaySettings::IsSimulateDeviceMappingPolicy

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 253 · function

```
bool ULevelEditorPlaySettings::IsSimulateDeviceMappingPolicy() const
```

AST · строки 253–253

```
253 Возвращает bSimulateDeviceMappingPolicy
```

<a id="sym-1115831"></a>

## ULevelEditorPlaySettings::GetSimulatedDeviceMappingPolicy

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 255 · function

```
EInputDeviceMappingPolicy ULevelEditorPlaySettings::GetSimulatedDeviceMappingPolicy() const
```

AST · строки 255–255

```
255 Возвращает SimulatedDeviceMappingPolicy
```

<a id="sym-1115832"></a>

## ULevelEditorPlaySettings::PushDebugDrawingSettings

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 472 · prototype

```
void ULevelEditorPlaySettings::PushDebugDrawingSettings()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133144)

<a id="sym-1115833"></a>

## ULevelEditorPlaySettings::ClampPIEClientValues

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 474 · prototype

```
void ULevelEditorPlaySettings::ClampPIEClientValues()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133145)

<a id="sym-1115834"></a>

## ULevelEditorPlaySettings::ShowServerDebugDrawingByDefault

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 477 · function

```
bool ULevelEditorPlaySettings::ShowServerDebugDrawingByDefault() const
```

AST · строки 477–480

```
479 Возвращает bShowServerDebugDrawingByDefault
```

<a id="sym-1115835"></a>

## ULevelEditorPlaySettings::IsNetworkEmulationEnabled

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 497 · function

```
bool ULevelEditorPlaySettings::IsNetworkEmulationEnabled() const
```

AST · строки 497–500

```
499 Возвращает NetworkEmulationSettings.bIsNetworkEmulationEnabled
```

<a id="sym-1115836"></a>

## ULevelEditorPlaySettings::SetPlayNetMode

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 511 · function

```
void ULevelEditorPlaySettings::SetPlayNetMode(const EPlayNetMode InPlayNetMode)
```

Выполняет присваивание PlayNetMode из InPlayNetMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 511–511

```
511 Записывает в PlayNetMode значение InPlayNetMode
```

<a id="sym-1115837"></a>

## ULevelEditorPlaySettings::IsPlayNetModeActive

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 512 · function

```
bool ULevelEditorPlaySettings::IsPlayNetModeActive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 512–512

```
512 Возвращает true
```

<a id="sym-1115838"></a>

## ULevelEditorPlaySettings::GetPlayNetMode

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 513 · function

```
bool ULevelEditorPlaySettings::GetPlayNetMode(EPlayNetMode & OutPlayNetMode) const
```

AST · строки 513–513

```
513 Записывает в OutPlayNetMode значение PlayNetMode
513 Возвращает IsPlayNetModeActive()
```

<a id="sym-1115839"></a>

## ULevelEditorPlaySettings::GetPlayNetModeVisibility

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 514 · function

```
EVisibility ULevelEditorPlaySettings::GetPlayNetModeVisibility() const
```

AST · строки 514–514

```
514 Возвращает (RunUnderOneProcess ? EVisibility::Hidden : EVisibility::Visible)
```

<a id="sym-1115840"></a>

## ULevelEditorPlaySettings::SetRunUnderOneProcess

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 516 · function

```
void ULevelEditorPlaySettings::SetRunUnderOneProcess(const bool InRunUnderOneProcess)
```

Выполняет присваивание RunUnderOneProcess из InRunUnderOneProcess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 516–516

```
516 Записывает в RunUnderOneProcess значение InRunUnderOneProcess
```

<a id="sym-1115841"></a>

## ULevelEditorPlaySettings::IsRunUnderOneProcessActive

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 517 · function

```
bool ULevelEditorPlaySettings::IsRunUnderOneProcessActive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 517–517

```
517 Возвращает true
```

<a id="sym-1115842"></a>

## ULevelEditorPlaySettings::GetRunUnderOneProcess

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 518 · function

```
bool ULevelEditorPlaySettings::GetRunUnderOneProcess(bool & OutRunUnderOneProcess) const
```

AST · строки 518–518

```
518 Записывает в OutRunUnderOneProcess значение RunUnderOneProcess
518 Возвращает IsRunUnderOneProcessActive()
```

<a id="sym-1115843"></a>

## ULevelEditorPlaySettings::SetPlayNumberOfClients

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 520 · function

```
void ULevelEditorPlaySettings::SetPlayNumberOfClients(const int32 InPlayNumberOfClients)
```

AST · строки 520–524

```
522 Записывает в PlayNumberOfClients значение InPlayNumberOfClients
523 Вызывает ClampPIEClientValues()
```

<a id="sym-1115844"></a>

## ULevelEditorPlaySettings::IsPlayNumberOfClientsActive

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 525 · function

```
bool ULevelEditorPlaySettings::IsPlayNumberOfClientsActive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 525–525

```
525 Возвращает true
```

<a id="sym-1115845"></a>

## ULevelEditorPlaySettings::GetPlayNumberOfClients

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 526 · function

```
bool ULevelEditorPlaySettings::GetPlayNumberOfClients(int32 & OutPlayNumberOfClients) const
```

AST · строки 526–526

```
526 Записывает в OutPlayNumberOfClients значение PlayNumberOfClients
526 Возвращает IsPlayNumberOfClientsActive()
```

<a id="sym-1115846"></a>

## ULevelEditorPlaySettings::GetPrimaryPIEClientIndex

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 528 · function

```
int ULevelEditorPlaySettings::GetPrimaryPIEClientIndex() const
```

AST · строки 528–528

```
528 Возвращает PrimaryPIEClientIndex
```

<a id="sym-1115847"></a>

## ULevelEditorPlaySettings::SetServerPort

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 530 · function

```
void ULevelEditorPlaySettings::SetServerPort(const uint16 InServerPort)
```

Выполняет присваивание ServerPort из InServerPort. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 530–530

```
530 Записывает в ServerPort значение InServerPort
```

<a id="sym-1115848"></a>

## ULevelEditorPlaySettings::IsServerPortActive

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 531 · function

```
bool ULevelEditorPlaySettings::IsServerPortActive() const
```

AST · строки 531–531

```
531 Возвращает (PlayNetMode != PIE_Standalone) || RunUnderOneProcess
```

<a id="sym-1115849"></a>

## ULevelEditorPlaySettings::GetServerPort

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 532 · function

```
bool ULevelEditorPlaySettings::GetServerPort(uint16 & OutServerPort) const
```

AST · строки 532–532

```
532 Записывает в OutServerPort значение ServerPort
532 Возвращает IsServerPortActive()
```

<a id="sym-1115850"></a>

## ULevelEditorPlaySettings::IsRouteGamepadToSecondWindowActive

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 534 · function

```
bool ULevelEditorPlaySettings::IsRouteGamepadToSecondWindowActive() const
```

Результат определяет оператор > для левого операнда PlayNumberOfClients и правого операнда 1.

AST · строки 534–534

```
534 Возвращает PlayNumberOfClients > 1
```

<a id="sym-1115851"></a>

## ULevelEditorPlaySettings::GetRouteGamepadToSecondWindow

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 535 · function

```
bool ULevelEditorPlaySettings::GetRouteGamepadToSecondWindow(bool & OutRouteGamepadToSecondWindow) const
```

AST · строки 535–535

```
535 Записывает в OutRouteGamepadToSecondWindow значение RouteGamepadToSecondWindow
535 Возвращает IsRouteGamepadToSecondWindowActive()
```

<a id="sym-1115852"></a>

## ULevelEditorPlaySettings::GetRouteGamepadToSecondWindowVisibility

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 536 · function

```
EVisibility ULevelEditorPlaySettings::GetRouteGamepadToSecondWindowVisibility() const
```

AST · строки 536–536

```
536 Возвращает (RunUnderOneProcess ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1115853"></a>

## ULevelEditorPlaySettings::GetNetworkEmulationVisibility

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 538 · function

```
EVisibility ULevelEditorPlaySettings::GetNetworkEmulationVisibility() const
```

AST · строки 538–538

```
538 Возвращает (PlayNumberOfClients > 1) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1115854"></a>

## ULevelEditorPlaySettings::IsServerMapNameOverrideActive

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 540 · function

```
bool ULevelEditorPlaySettings::IsServerMapNameOverrideActive() const
```

AST · строки 540–540

```
540 Возвращает false /*(PlayNetMode == PIE_StandaloneWithServer)*/
```

<a id="sym-1115855"></a>

## ULevelEditorPlaySettings::GetServerMapNameOverride

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 541 · function

```
bool ULevelEditorPlaySettings::GetServerMapNameOverride(FString & OutStandaloneServerMapName) const
```

AST · строки 541–541

```
541 Записывает в OutStandaloneServerMapName значение ServerMapNameOverride
541 Возвращает IsServerMapNameOverrideActive()
```

<a id="sym-1115856"></a>

## ULevelEditorPlaySettings::GetServerMapNameOverrideVisibility

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 542 · function

```
EVisibility ULevelEditorPlaySettings::GetServerMapNameOverrideVisibility() const
```

AST · строки 542–542

```
542 Возвращает /*(PlayNetMode == PIE_StandaloneWithServer ? */EVisibility::Visible /*: EVisibility::Hidden)*/
```

<a id="sym-1115857"></a>

## ULevelEditorPlaySettings::IsAdditionalServerGameOptionsActive

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 544 · function

```
bool ULevelEditorPlaySettings::IsAdditionalServerGameOptionsActive() const
```

AST · строки 544–544

```
544 Возвращает (PlayNetMode != PIE_Standalone) || RunUnderOneProcess
```

<a id="sym-1115858"></a>

## ULevelEditorPlaySettings::GetAdditionalServerGameOptions

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 545 · function

```
bool ULevelEditorPlaySettings::GetAdditionalServerGameOptions(FString & OutAdditionalServerGameOptions) const
```

AST · строки 545–545

```
545 Записывает в OutAdditionalServerGameOptions значение AdditionalServerGameOptions
545 Возвращает IsAdditionalServerGameOptionsActive()
```

<a id="sym-1115859"></a>

## ULevelEditorPlaySettings::SetClientWindowSize

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 547 · function

```
void ULevelEditorPlaySettings::SetClientWindowSize(const FIntPoint InClientWindowSize)
```

AST · строки 547–547

```
547 Записывает в ClientWindowWidth значение InClientWindowSize.X
547 Записывает в ClientWindowHeight значение InClientWindowSize.Y
```

<a id="sym-1115860"></a>

## ULevelEditorPlaySettings::IsClientWindowSizeActive

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 548 · function

```
bool ULevelEditorPlaySettings::IsClientWindowSizeActive() const
```

Результат определяет оператор > для левого операнда PlayNumberOfClients и правого операнда 1.

AST · строки 548–548

```
548 Возвращает PlayNumberOfClients > 1
```

<a id="sym-1115861"></a>

## ULevelEditorPlaySettings::GetClientWindowSize

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 549 · function

```
bool ULevelEditorPlaySettings::GetClientWindowSize(FIntPoint & OutClientWindowSize) const
```

AST · строки 549–549

```
549 Записывает в OutClientWindowSize значение FIntPoint(ClientWindowWidth, ClientWindowHeight)
549 Возвращает IsClientWindowSizeActive()
```

<a id="sym-1115862"></a>

## ULevelEditorPlaySettings::GetClientWindowSizeVisibility

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 550 · function

```
EVisibility ULevelEditorPlaySettings::GetClientWindowSizeVisibility() const
```

AST · строки 550–550

```
550 Возвращает (RunUnderOneProcess ? EVisibility::Hidden : EVisibility::Visible)
```

<a id="sym-1115863"></a>

## ULevelEditorPlaySettings::IsCreateAudioDeviceForEveryPlayer

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 551 · function

```
bool ULevelEditorPlaySettings::IsCreateAudioDeviceForEveryPlayer() const
```

AST · строки 551–551

```
551 Возвращает CreateAudioDeviceForEveryPlayer
```

<a id="sym-1115864"></a>

## ULevelEditorPlaySettings::GetLaunchBuildConfiguration

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 553 · function

```
EBuildConfiguration ULevelEditorPlaySettings::GetLaunchBuildConfiguration() const
```

AST · строки 553–568

```
555 Выбор ветви — switch (LaunchConfiguration)
557   Ветка LaunchConfig_Debug
558     Возвращает EBuildConfiguration::Debug
559   Ветка LaunchConfig_Development
560     Возвращает EBuildConfiguration::Development
561   Ветка LaunchConfig_Test
562     Возвращает EBuildConfiguration::Test
563   Ветка LaunchConfig_Shipping
564     Возвращает EBuildConfiguration::Shipping
565   Ветка default
566     Возвращает FApp::GetBuildConfiguration()
```

<a id="sym-1115865"></a>

## ULevelEditorPlaySettings::IsOneHeadsetEachProcess

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 571 · function

```
bool ULevelEditorPlaySettings::IsOneHeadsetEachProcess() const
```

AST с фрагментами · строки 571–576

```
573 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bOneHeadsetEachProcess_DEPRECATED;
575 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1115866"></a>

## ULevelEditorPlaySettings::IsHMDForPrimaryProcessOnly

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 578 · function

```
bool ULevelEditorPlaySettings::IsHMDForPrimaryProcessOnly() const
```

AST · строки 578–578

```
578 Возвращает bHMDForPrimaryProcessOnly
```

<a id="sym-1115867"></a>

## ULevelEditorPlaySettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 650 · prototype

```
void ULevelEditorPlaySettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133147)

Комментарий исходника

```
UObject interface
```

<a id="sym-1115868"></a>

## ULevelEditorPlaySettings::PostInitProperties

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 651 · prototype

```
void ULevelEditorPlaySettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133148)

<a id="sym-1115869"></a>

## ULevelEditorPlaySettings::CanEditChange

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 652 · prototype

```
bool ULevelEditorPlaySettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133149)

<a id="sym-1115870"></a>

## ULevelEditorPlaySettings::UpdateCustomSafeZones

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 657 · prototype

```
void ULevelEditorPlaySettings::UpdateCustomSafeZones()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133150)

Комментарий исходника

```
Recalculates and broadcasts safe zone size changes based on device to emulate and r.DebugSafeZone.TitleRatio values.
```

<a id="sym-1115871"></a>

## ULevelEditorPlaySettings::CalculateCustomUnsafeZones

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 660 · prototype

```
FMargin ULevelEditorPlaySettings::CalculateCustomUnsafeZones(TArray<FVector2D> & CustomSafeZoneStarts,TArray<FVector2D> & CustomSafeZoneDimensions,FString & DeviceType,FVector2D PreviewSize)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133151)

<a id="sym-1115872"></a>

## ULevelEditorPlaySettings::FlipCustomUnsafeZones

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 661 · prototype

```
FMargin ULevelEditorPlaySettings::FlipCustomUnsafeZones(TArray<FVector2D> & CustomSafeZoneStarts,TArray<FVector2D> & CustomSafeZoneDimensions,FString & DeviceType,FVector2D PreviewSize)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133152)

<a id="sym-1115873"></a>

## ULevelEditorPlaySettings::RescaleForMobilePreview

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 662 · prototype

```
void ULevelEditorPlaySettings::RescaleForMobilePreview(const class UDeviceProfile * DeviceProfile,int32 & PreviewWidth,int32 & PreviewHeight,float & ScaleFactor)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133153)

<a id="sym-1115874"></a>

## ULevelEditorPlaySettings::RegisterCommonResolutionsMenu

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 669 · prototype

```
void ULevelEditorPlaySettings::RegisterCommonResolutionsMenu()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133154)

Комментарий исходника

```
Creates a widget for the resolution picker.

@return The widget.
```

<a id="sym-1115875"></a>

## ULevelEditorPlaySettings::GetCommonResolutionsMenuName

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 670 · prototype

```
FName ULevelEditorPlaySettings::GetCommonResolutionsMenuName()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133156)

<a id="sym-1115876"></a>

## ULevelEditorPlaySettings::AddScreenResolutionSection

Source/Editor/UnrealEd/Classes/Settings/LevelEditorPlaySettings.h, строка 680 · prototype

```
void ULevelEditorPlaySettings::AddScreenResolutionSection(UToolMenu * InToolMenu,const TArray<FPlayScreenResolution> * Resolutions,const FString SectionName)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133157)

Комментарий исходника

```
Adds a section to the screen resolution menu.

@param MenuBuilder The menu builder to add the section to.
@param Resolutions The collection of screen resolutions to add.
@param SectionName The name of the section to add.
```

<a id="sym-1115877"></a>

## FLevelEditorViewportInstanceSettings::FLevelEditorViewportInstanceSettings

Source/Editor/UnrealEd/Classes/Settings/LevelEditorViewportSettings.h, строка 107 · function

```
GENERATED_USTRUCT_BODY () FLevelEditorViewportInstanceSettings::FLevelEditorViewportInstanceSettings()
```

AST · строки 107–135

```
108 Инициализирует — : ViewportType(LVT_Perspective) , PerspViewModeIndex(VMI_Lit) , OrthoViewModeIndex(VMI_Unlit) , EditorShowFlagsString() , GameShowFlagsString() , BufferVisualizationMode() , NaniteVisualizationMode() , LumenVisualizationMode() , MegaLightsVisualizationMode() , SubstrateVisualizationMode() , GroomVisualizationMode() , VirtualShadowMapVisualizationMode() , VirtualTextureVisualizationMode() , RayTracingDebugVisualizationMode() , GPUSkinCacheVisualizationMode() , ColorChannelMask(INDEX_NONE) , bInvertAlphaChannelMask(true) , bDrawAlphaBlendedCheckerboard(false) , ExposureSettings() , FOVAngle(EditorViewportDefs::DefaultPerspectiveFOVAngle) , FarViewPlane(0) , bIsRealtime(false) , bShowFPS_DEPRECATED(false) // Show 'lighting needs to be rebuilt' message by default, avoids confusion when artists think lighting is built until they PIE , bShowOnScreenStats(true) , bShowFullToolbar(true) , bAllowCinematicControl(true)
135 Пустое тело функции.
```

<a id="sym-1115878"></a>

## FLevelEditorViewportInstanceSettingsKeyValuePair::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Settings/LevelEditorViewportSettings.h, строка 259 · prototype

```
FLevelEditorViewportInstanceSettingsKeyValuePair::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115879"></a>

## FSnapToSurfaceSettings::FSnapToSurfaceSettings

Source/Editor/UnrealEd/Classes/Settings/LevelEditorViewportSettings.h, строка 279 · function

```
GENERATED_USTRUCT_BODY () FSnapToSurfaceSettings::FSnapToSurfaceSettings()
```

AST · строки 279–283

```
280 Инициализирует — : bEnabled(false) , SnapOffsetExtent(0.f) , bSnapRotation(true)
283 Пустое тело функции.
```

<a id="sym-1115880"></a>

## FLevelEditorViewporEditorViews::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Settings/LevelEditorViewportSettings.h, строка 301 · prototype

```
FLevelEditorViewporEditorViews::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115881"></a>

## ULevelEditorViewportSettings::GetViewportInstanceSettings

Source/Editor/UnrealEd/Classes/Settings/LevelEditorViewportSettings.h, строка 686 · function

```
const FLevelEditorViewportInstanceSettings * ULevelEditorViewportSettings::GetViewportInstanceSettings(const FString & InConfigName) const
```

AST · строки 686–698

```
688 Цикл — for(auto It = PerInstanceSettings.CreateConstIterator(); It; ++It)
690   Объявляет — const FLevelEditorViewportInstanceSettingsKeyValuePair& ConfigData = *It;
691   Если (ConfigData.ConfigName == InConfigName)
693     Возвращает &ConfigData.ConfigSettings
697 Возвращает nullptr
```

<a id="sym-1115882"></a>

## ULevelEditorViewportSettings::SetViewportInstanceSettings

Source/Editor/UnrealEd/Classes/Settings/LevelEditorViewportSettings.h, строка 703 · function

```
void ULevelEditorViewportSettings::SetViewportInstanceSettings(const FString & InConfigName,const FLevelEditorViewportInstanceSettings & InConfigSettings)
```

AST · строки 703–728

```
705 Вызывает check(!InConfigName.IsEmpty())
707 Объявляет — bool bWasFound = false;
708 Цикл — for(auto It = PerInstanceSettings.CreateIterator(); It; ++It)
710   Объявляет — FLevelEditorViewportInstanceSettingsKeyValuePair& ConfigData = *It;
711   Если (ConfigData.ConfigName == InConfigName)
713     Записывает в ConfigData.ConfigSettings значение InConfigSettings
714     Записывает в bWasFound значение true
715     Выходит из ближайшего цикла или switch — break;
719 Если (!bWasFound)
721   Объявляет — FLevelEditorViewportInstanceSettingsKeyValuePair ConfigData;
722   Записывает в ConfigData.ConfigName значение InConfigName
723   Записывает в ConfigData.ConfigSettings значение InConfigSettings
724   Вызывает PerInstanceSettings.Add(ConfigData)
727 Вызывает PostEditChange()
```

<a id="sym-1115883"></a>

## ULevelEditorViewportSettings::UsePercentageBasedScaling

Source/Editor/UnrealEd/Classes/Settings/LevelEditorViewportSettings.h, строка 735 · function

```
bool ULevelEditorViewportSettings::UsePercentageBasedScaling() const
```

AST · строки 735–738

```
737 Возвращает bUsePercentageBasedScaling
```

<a id="sym-1115884"></a>

## ULevelEditorViewportSettings::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Settings/LevelEditorViewportSettings.h, строка 747 · prototype

```
ULevelEditorViewportSettings::DECLARE_EVENT_OneParam(ULevelEditorViewportSettings,FSettingChangedEvent,FName)
```

Явное объявление · строки 747–747

```
Объявляет событие. Аргументы объявления — (ULevelEditorViewportSettings,FSettingChangedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1115885"></a>

## ULevelEditorViewportSettings::OnSettingChanged

Source/Editor/UnrealEd/Classes/Settings/LevelEditorViewportSettings.h, строка 748 · function

```
FSettingChangedEvent & ULevelEditorViewportSettings::OnSettingChanged()
```

Границы Ctags · строки 748–748

```
748 Возвращает SettingChangedEvent
```

<a id="sym-1115886"></a>

## ULevelEditorViewportSettings::PostInitProperties

Source/Editor/UnrealEd/Classes/Settings/LevelEditorViewportSettings.h, строка 754 · prototype

```
void ULevelEditorViewportSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133159)

<a id="sym-1115887"></a>

## ULevelEditorViewportSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Settings/LevelEditorViewportSettings.h, строка 755 · prototype

```
void ULevelEditorViewportSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133160)

<a id="sym-1115888"></a>

## UStructViewerSettings::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Settings/StructViewerSettings.h, строка 44 · prototype

```
UStructViewerSettings::DECLARE_EVENT_OneParam(UStructViewerSettings,FSettingChangedEvent,FName)
```

Явное объявление · строки 44–44

```
Объявляет событие. Аргументы объявления — (UStructViewerSettings,FSettingChangedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1115889"></a>

## UStructViewerSettings::OnSettingChanged

Source/Editor/UnrealEd/Classes/Settings/StructViewerSettings.h, строка 45 · function

```
FSettingChangedEvent & UStructViewerSettings::OnSettingChanged()
```

Границы Ctags · строки 45–45

```
45 Возвращает SettingChangedEvent
```

<a id="sym-1115890"></a>

## UStructViewerSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Settings/StructViewerSettings.h, строка 49 · prototype

```
void UStructViewerSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133125)

Комментарий исходника

```
~ UObject overrides
```

<a id="sym-1115891"></a>

## UTexAligner::PostInitProperties

Source/Editor/UnrealEd/Classes/TexAligner/TexAligner.h, строка 67 · prototype

```
void UTexAligner::PostInitProperties()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134064)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115892"></a>

## UTexAligner::Align

Source/Editor/UnrealEd/Classes/TexAligner/TexAligner.h, строка 71 · prototype

```
void UTexAligner::Align(UWorld * InWorld,ETexAlign InTexAlignType)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134065)

Комментарий исходника

```
@todo document
```

<a id="sym-1115893"></a>

## UTexAligner::Align

Source/Editor/UnrealEd/Classes/TexAligner/TexAligner.h, строка 74 · prototype

```
void UTexAligner::Align(UWorld * InWorld,ETexAlign InTexAlignType,UModel * InModel)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134066)

Комментарий исходника

```
@todo document
```

<a id="sym-1115894"></a>

## UTexAligner::AlignSurf

Source/Editor/UnrealEd/Classes/TexAligner/TexAligner.h, строка 77 · prototype

```
void UTexAligner::AlignSurf(ETexAlign InTexAlignType,UModel * InModel,FBspSurfIdx * InSurfIdx,FPoly * InPoly,FVector * InNormal)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134067)

Комментарий исходника

```
Aligns a specific BSP surface
```

<a id="sym-1115895"></a>

## UTexAlignerBox::PostInitProperties

Source/Editor/UnrealEd/Classes/TexAligner/TexAlignerBox.h, строка 27 · prototype

```
void UTexAlignerBox::PostInitProperties()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134075)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115896"></a>

## UTexAlignerBox::AlignSurf

Source/Editor/UnrealEd/Classes/TexAligner/TexAlignerBox.h, строка 31 · prototype

```
void UTexAlignerBox::AlignSurf(ETexAlign InTexAlignType,UModel * InModel,FBspSurfIdx * InSurfIdx,FPoly * InPoly,FVector * InNormal)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134076)

Комментарий исходника

```
~ Begin UTexAligner Interface
```

<a id="sym-1115897"></a>

## UTexAlignerDefault::PostInitProperties

Source/Editor/UnrealEd/Classes/TexAligner/TexAlignerDefault.h, строка 27 · prototype

```
void UTexAlignerDefault::PostInitProperties()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134072)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115898"></a>

## UTexAlignerDefault::AlignSurf

Source/Editor/UnrealEd/Classes/TexAligner/TexAlignerDefault.h, строка 31 · prototype

```
void UTexAlignerDefault::AlignSurf(ETexAlign InTexAlignType,UModel * InModel,FBspSurfIdx * InSurfIdx,FPoly * InPoly,FVector * InNormal)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134073)

Комментарий исходника

```
~ Begin UTexAligner Interface
```

<a id="sym-1115899"></a>

## UTexAlignerFit::PostInitProperties

Source/Editor/UnrealEd/Classes/TexAligner/TexAlignerFit.h, строка 27 · prototype

```
void UTexAlignerFit::PostInitProperties()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134078)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115900"></a>

## UTexAlignerFit::AlignSurf

Source/Editor/UnrealEd/Classes/TexAligner/TexAlignerFit.h, строка 31 · prototype

```
void UTexAlignerFit::AlignSurf(ETexAlign InTexAlignType,UModel * InModel,FBspSurfIdx * InSurfIdx,FPoly * InPoly,FVector * InNormal)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134079)

Комментарий исходника

```
~ Begin UTexAligner Interface
```

<a id="sym-1115901"></a>

## UTexAlignerPlanar::PostInitProperties

Source/Editor/UnrealEd/Classes/TexAligner/TexAlignerPlanar.h, строка 27 · prototype

```
void UTexAlignerPlanar::PostInitProperties()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134069)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115902"></a>

## UTexAlignerPlanar::AlignSurf

Source/Editor/UnrealEd/Classes/TexAligner/TexAlignerPlanar.h, строка 31 · prototype

```
void UTexAlignerPlanar::AlignSurf(ETexAlign InTexAlignType,UModel * InModel,FBspSurfIdx * InSurfIdx,FPoly * InPoly,FVector * InNormal)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134070)

Комментарий исходника

```
~ Begin UTexAligner Interface
```

<a id="sym-1115903"></a>

## UAnimBlueprintThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/AnimBlueprintThumbnailRenderer.h, строка 25 · prototype

```
bool UAnimBlueprintThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134276)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115904"></a>

## UAnimBlueprintThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/AnimBlueprintThumbnailRenderer.h, строка 26 · prototype

```
void UAnimBlueprintThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134277)

<a id="sym-1115905"></a>

## UAnimBlueprintThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/AnimBlueprintThumbnailRenderer.h, строка 30 · prototype

```
void UAnimBlueprintThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134278)

Комментарий исходника

```
UObject Implementation
```

<a id="sym-1115906"></a>

## UAnimSequenceThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/AnimSequenceThumbnailRenderer.h, строка 25 · prototype

```
bool UAnimSequenceThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134280)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115907"></a>

## UAnimSequenceThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/AnimSequenceThumbnailRenderer.h, строка 26 · prototype

```
void UAnimSequenceThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134281)

<a id="sym-1115908"></a>

## UAnimSequenceThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/AnimSequenceThumbnailRenderer.h, строка 30 · prototype

```
void UAnimSequenceThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134282)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1115909"></a>

## UBlendSpaceThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/BlendSpaceThumbnailRenderer.h, строка 25 · prototype

```
bool UBlendSpaceThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134284)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115910"></a>

## UBlendSpaceThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/BlendSpaceThumbnailRenderer.h, строка 26 · prototype

```
void UBlendSpaceThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134285)

<a id="sym-1115911"></a>

## UBlendSpaceThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/BlendSpaceThumbnailRenderer.h, строка 30 · prototype

```
void UBlendSpaceThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134286)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1115912"></a>

## UBlueprintThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/BlueprintThumbnailRenderer.h, строка 26 · prototype

```
bool UBlueprintThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134288)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115913"></a>

## UBlueprintThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/BlueprintThumbnailRenderer.h, строка 27 · prototype

```
void UBlueprintThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134290)

<a id="sym-1115914"></a>

## UBlueprintThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/BlueprintThumbnailRenderer.h, строка 31 · prototype

```
void UBlueprintThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134291)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1115915"></a>

## UBlueprintThumbnailRenderer::BlueprintChanged

Source/Editor/UnrealEd/Classes/ThumbnailRendering/BlueprintThumbnailRenderer.h, строка 35 · prototype

```
void UBlueprintThumbnailRenderer::BlueprintChanged(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134292)

Комментарий исходника

```
Notifies the thumbnail scene to refresh components for the specified blueprint
```

<a id="sym-1115916"></a>

## UBlueprintThumbnailRenderer::OnBlueprintUnloaded

Source/Editor/UnrealEd/Classes/ThumbnailRendering/BlueprintThumbnailRenderer.h, строка 38 · prototype

```
void UBlueprintThumbnailRenderer::OnBlueprintUnloaded(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134293)

<a id="sym-1115917"></a>

## UClassThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ClassThumbnailRenderer.h, строка 21 · prototype

```
bool UClassThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134295)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115918"></a>

## UClassThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ClassThumbnailRenderer.h, строка 22 · prototype

```
void UClassThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134296)

<a id="sym-1115919"></a>

## UClassThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ClassThumbnailRenderer.h, строка 26 · prototype

```
void UClassThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134297)

Комментарий исходника

```
UObject Implementation
```

<a id="sym-1115920"></a>

## UClassThumbnailRenderer::OnBlueprintGeneratedClassUnloaded

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ClassThumbnailRenderer.h, строка 30 · prototype

```
void UClassThumbnailRenderer::OnBlueprintGeneratedClassUnloaded(UBlueprintGeneratedClass * BPGC)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134298)

<a id="sym-1115921"></a>

## UCurveFloatThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/CurveThumbnailRenderer.h, строка 24 · prototype

```
void UCurveFloatThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134302)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115922"></a>

## UCurveFloatThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/CurveThumbnailRenderer.h, строка 25 · prototype

```
void UCurveFloatThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134304)

<a id="sym-1115923"></a>

## UCurveFloatThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/CurveThumbnailRenderer.h, строка 26 · prototype

```
bool UCurveFloatThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134305)

<a id="sym-1115924"></a>

## UCurveVector3ThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/CurveThumbnailRenderer.h, строка 37 · prototype

```
void UCurveVector3ThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134307)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115925"></a>

## UCurveVector3ThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/CurveThumbnailRenderer.h, строка 38 · prototype

```
void UCurveVector3ThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134306)

<a id="sym-1115926"></a>

## UCurveVector3ThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/CurveThumbnailRenderer.h, строка 39 · prototype

```
bool UCurveVector3ThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134308)

<a id="sym-1115927"></a>

## UCurveLinearColorThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/CurveThumbnailRenderer.h, строка 50 · prototype

```
void UCurveLinearColorThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134309)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115928"></a>

## UCurveLinearColorThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/CurveThumbnailRenderer.h, строка 51 · prototype

```
void UCurveLinearColorThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134310)

<a id="sym-1115929"></a>

## UCurveLinearColorThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/CurveThumbnailRenderer.h, строка 52 · prototype

```
bool UCurveLinearColorThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134311)

<a id="sym-1115930"></a>

## UDefaultSizedThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/DefaultSizedThumbnailRenderer.h, строка 34 · prototype

```
void UDefaultSizedThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134313)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115931"></a>

## UFontThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/FontThumbnailRenderer.h, строка 25 · prototype

```
void UFontThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134315)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115932"></a>

## UFontThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/FontThumbnailRenderer.h, строка 26 · prototype

```
void UFontThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134316)

<a id="sym-1115933"></a>

## ULevelThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/LevelThumbnailRenderer.h, строка 28 · prototype

```
void ULevelThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134318)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115934"></a>

## ULevelThumbnailRenderer::CreateView

Source/Editor/UnrealEd/Classes/ThumbnailRendering/LevelThumbnailRenderer.h, строка 33 · prototype

```
FSceneView * ULevelThumbnailRenderer::CreateView(ULevel * Level,FSceneViewFamily * ViewFamily,int32 X,int32 Y,uint32 SizeX,uint32 SizeY) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134319)

Комментарий исходника

```
Allocates then adds an FSceneView to the ViewFamily.
```

<a id="sym-1115935"></a>

## UMaterialFunctionThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/MaterialFunctionThumbnailRenderer.h, строка 25 · prototype

```
void UMaterialFunctionThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134321)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115936"></a>

## UMaterialFunctionThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/MaterialFunctionThumbnailRenderer.h, строка 26 · prototype

```
bool UMaterialFunctionThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134322)

<a id="sym-1115937"></a>

## UMaterialFunctionThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/MaterialFunctionThumbnailRenderer.h, строка 30 · prototype

```
void UMaterialFunctionThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134323)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1115938"></a>

## UMaterialInstanceThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/MaterialInstanceThumbnailRenderer.h, строка 25 · prototype

```
void UMaterialInstanceThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134325)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115939"></a>

## UMaterialInstanceThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/MaterialInstanceThumbnailRenderer.h, строка 26 · prototype

```
bool UMaterialInstanceThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134326)

<a id="sym-1115940"></a>

## UMaterialInstanceThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/MaterialInstanceThumbnailRenderer.h, строка 30 · prototype

```
void UMaterialInstanceThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134327)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1115941"></a>

## UNeuralProfileRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/NeuralProfileRenderer.h, строка 25 · prototype

```
void UNeuralProfileRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134329)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115942"></a>

## UNeuralProfileRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/NeuralProfileRenderer.h, строка 26 · prototype

```
void UNeuralProfileRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134330)

<a id="sym-1115943"></a>

## UParticleSystemThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ParticleSystemThumbnailRenderer.h, строка 31 · prototype

```
void UParticleSystemThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134333)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115944"></a>

## UParticleSystemThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ParticleSystemThumbnailRenderer.h, строка 32 · prototype

```
void UParticleSystemThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134334)

<a id="sym-1115945"></a>

## UParticleSystemThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ParticleSystemThumbnailRenderer.h, строка 36 · prototype

```
void UParticleSystemThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134335)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1115946"></a>

## UPhysicalMaterialMaskThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/PhysicalMaterialMaskThumbnailRenderer.h, строка 24 · prototype

```
void UPhysicalMaterialMaskThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134337)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115947"></a>

## UPhysicalMaterialMaskThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/PhysicalMaterialMaskThumbnailRenderer.h, строка 25 · prototype

```
void UPhysicalMaterialMaskThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134338)

<a id="sym-1115948"></a>

## UPhysicsAssetThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/PhysicsAssetThumbnailRenderer.h, строка 18 · prototype

```
bool UPhysicsAssetThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134340)

<a id="sym-1115949"></a>

## UPhysicsAssetThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/PhysicsAssetThumbnailRenderer.h, строка 21 · prototype

```
void UPhysicsAssetThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134341)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115950"></a>

## UPhysicsAssetThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/PhysicsAssetThumbnailRenderer.h, строка 25 · prototype

```
void UPhysicsAssetThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134342)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1115951"></a>

## USceneThumbnailInfo::Serialize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SceneThumbnailInfo.h, строка 21 · prototype

```
void USceneThumbnailInfo::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134346)

Комментарий исходника

```
UObject interface
```

<a id="sym-1115952"></a>

## USceneThumbnailInfo::ResetToDefault

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SceneThumbnailInfo.h, строка 36 · prototype

```
void USceneThumbnailInfo::ResetToDefault()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134344)

<a id="sym-1115953"></a>

## USceneThumbnailInfo::DiffersFromDefault

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SceneThumbnailInfo.h, строка 37 · prototype

```
bool USceneThumbnailInfo::DiffersFromDefault() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134345)

<a id="sym-1115954"></a>

## USceneThumbnailInfoWithPrimitive::Serialize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SceneThumbnailInfoWithPrimitive.h, строка 37 · prototype

```
void USceneThumbnailInfoWithPrimitive::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134348)

<a id="sym-1115955"></a>

## USceneThumbnailInfoWithPrimitive::PostLoad

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SceneThumbnailInfoWithPrimitive.h, строка 38 · prototype

```
void USceneThumbnailInfoWithPrimitive::PostLoad()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134349)

<a id="sym-1115956"></a>

## USceneThumbnailInfoWithPrimitive::ResetToDefault

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SceneThumbnailInfoWithPrimitive.h, строка 40 · prototype

```
void USceneThumbnailInfoWithPrimitive::ResetToDefault()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134350)

<a id="sym-1115957"></a>

## USceneThumbnailInfoWithPrimitive::DiffersFromDefault

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SceneThumbnailInfoWithPrimitive.h, строка 41 · prototype

```
bool USceneThumbnailInfoWithPrimitive::DiffersFromDefault() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134351)

<a id="sym-1115958"></a>

## USkeletalMeshThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SkeletalMeshThumbnailRenderer.h, строка 29 · prototype

```
void USkeletalMeshThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134353)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115959"></a>

## USkeletalMeshThumbnailRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SkeletalMeshThumbnailRenderer.h, строка 30 · prototype

```
EThumbnailRenderFrequency USkeletalMeshThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134354)

<a id="sym-1115960"></a>

## USkeletalMeshThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SkeletalMeshThumbnailRenderer.h, строка 31 · prototype

```
bool USkeletalMeshThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134355)

<a id="sym-1115961"></a>

## USkeletalMeshThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SkeletalMeshThumbnailRenderer.h, строка 35 · prototype

```
void USkeletalMeshThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134356)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1115962"></a>

## USkeletalMeshThumbnailRenderer::AddAdditionalPreviewSceneContent

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SkeletalMeshThumbnailRenderer.h, строка 37 · function

```
void USkeletalMeshThumbnailRenderer::AddAdditionalPreviewSceneContent(UObject * Object,UWorld * PreviewWorld)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1115963"></a>

## USkeletalMeshThumbnailRenderer::HandlePackageReloaded

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SkeletalMeshThumbnailRenderer.h, строка 43 · prototype

```
void USkeletalMeshThumbnailRenderer::HandlePackageReloaded(EPackageReloadPhase Phase,FPackageReloadedEvent * Event)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134357)

<a id="sym-1115964"></a>

## USkeletonThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SkeletonThumbnailRenderer.h, строка 29 · prototype

```
bool USkeletonThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134359)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115965"></a>

## USkeletonThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SkeletonThumbnailRenderer.h, строка 30 · prototype

```
void USkeletonThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134360)

<a id="sym-1115966"></a>

## USkeletonThumbnailRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SkeletonThumbnailRenderer.h, строка 31 · prototype

```
EThumbnailRenderFrequency USkeletonThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134361)

<a id="sym-1115967"></a>

## USkeletonThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SkeletonThumbnailRenderer.h, строка 35 · prototype

```
void USkeletonThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134362)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1115968"></a>

## USkeletonThumbnailRenderer::AddAdditionalPreviewSceneContent

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SkeletonThumbnailRenderer.h, строка 37 · function

```
void USkeletonThumbnailRenderer::AddAdditionalPreviewSceneContent(UObject * Object,UWorld * PreviewWorld)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1115969"></a>

## USkeletonThumbnailRenderer::HandlePackageReloaded

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SkeletonThumbnailRenderer.h, строка 43 · prototype

```
void USkeletonThumbnailRenderer::HandlePackageReloaded(EPackageReloadPhase Phase,FPackageReloadedEvent * Event)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134363)

<a id="sym-1115970"></a>

## USlateBrushThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SlateBrushThumbnailRenderer.h, строка 28 · prototype

```
void USlateBrushThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134365)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115971"></a>

## USlateBrushThumbnailRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SlateBrushThumbnailRenderer.h, строка 29 · prototype

```
EThumbnailRenderFrequency USlateBrushThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134366)

<a id="sym-1115972"></a>

## USlateBrushThumbnailRenderer::CreateThumbnailAsImage

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SlateBrushThumbnailRenderer.h, строка 32 · prototype

```
void USlateBrushThumbnailRenderer::CreateThumbnailAsImage(uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FSlateBrush & Brush)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134367)

<a id="sym-1115973"></a>

## USlateBrushThumbnailRenderer::CreateTextureThumbnailOnCanvas

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SlateBrushThumbnailRenderer.h, строка 33 · prototype

```
void USlateBrushThumbnailRenderer::CreateTextureThumbnailOnCanvas(int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FSlateBrush & Brush,FCanvas * Canvas,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134368)

<a id="sym-1115974"></a>

## USoundWaveThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SoundWaveThumbnailRenderer.h, строка 24 · prototype

```
bool USoundWaveThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134370)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115975"></a>

## USoundWaveThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SoundWaveThumbnailRenderer.h, строка 25 · prototype

```
void USoundWaveThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134371)

<a id="sym-1115976"></a>

## USoundWaveThumbnailRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SoundWaveThumbnailRenderer.h, строка 26 · prototype

```
EThumbnailRenderFrequency USoundWaveThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134372)

<a id="sym-1115977"></a>

## USpecularProfileRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SpecularProfileRenderer.h, строка 24 · prototype

```
void USpecularProfileRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134374)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115978"></a>

## USpecularProfileRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SpecularProfileRenderer.h, строка 25 · prototype

```
void USpecularProfileRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134375)

<a id="sym-1115979"></a>

## USpecularProfileRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SpecularProfileRenderer.h, строка 26 · prototype

```
bool USpecularProfileRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134376)

<a id="sym-1115980"></a>

## USpecularProfileRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SpecularProfileRenderer.h, строка 27 · prototype

```
EThumbnailRenderFrequency USpecularProfileRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134377)

<a id="sym-1115981"></a>

## UStaticMeshThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/StaticMeshThumbnailRenderer.h, строка 25 · prototype

```
void UStaticMeshThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134379)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115982"></a>

## UStaticMeshThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/StaticMeshThumbnailRenderer.h, строка 29 · prototype

```
void UStaticMeshThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134380)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1115983"></a>

## USubsurfaceProfileRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SubsurfaceProfileRenderer.h, строка 25 · prototype

```
void USubsurfaceProfileRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134382)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115984"></a>

## USubsurfaceProfileRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SubsurfaceProfileRenderer.h, строка 26 · prototype

```
void USubsurfaceProfileRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134383)

<a id="sym-1115985"></a>

## USubsurfaceProfileRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SubsurfaceProfileRenderer.h, строка 27 · prototype

```
bool USubsurfaceProfileRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134384)

<a id="sym-1115986"></a>

## USubsurfaceProfileRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Classes/ThumbnailRendering/SubsurfaceProfileRenderer.h, строка 28 · prototype

```
EThumbnailRenderFrequency USubsurfaceProfileRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134385)

<a id="sym-1115987"></a>

## UTextureThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/TextureThumbnailRenderer.h, строка 25 · prototype

```
void UTextureThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134396)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1115988"></a>

## UTextureThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/TextureThumbnailRenderer.h, строка 26 · prototype

```
void UTextureThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134397)

<a id="sym-1115989"></a>

## UTextureThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/TextureThumbnailRenderer.h, строка 27 · prototype

```
bool UTextureThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134398)

<a id="sym-1115990"></a>

## FThumbnailRenderingInfo::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 47 · prototype

```
FThumbnailRenderingInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1115991"></a>

## FThumbnailRenderingInfo::FThumbnailRenderingInfo

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 82 · function

```
FThumbnailRenderingInfo::FThumbnailRenderingInfo()
```

AST · строки 82–86

```
83 Инициализирует — : ClassNeedingThumbnail(NULL) , Renderer(NULL)
85 Пустое тело функции.
```

<a id="sym-1115992"></a>

## DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 90 · prototype

```
DECLARE_EVENT_OneParam(UThumbnailManager,FOnThumbnailDirtied,const FSoftObjectPath &)
```

Явное объявление · строки 90–90

```
Объявляет событие. Аргументы объявления — (UThumbnailManager,FOnThumbnailDirtied,const FSoftObjectPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1115993"></a>

## UThumbnailManager::Serialize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 134 · prototype

```
void UThumbnailManager::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134264)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1115994"></a>

## UThumbnailManager::Initialize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 140 · prototype

```
void UThumbnailManager::Initialize(void)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134259)

Комментарий исходника

```
Fixes up any classes that need to be loaded in the thumbnail types
```

<a id="sym-1115995"></a>

## UThumbnailManager::GetRenderingInfo

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 149 · prototype

```
FThumbnailRenderingInfo * UThumbnailManager::GetRenderingInfo(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134262)

Комментарий исходника

```
Returns the entry for the specified object

@param Object the object to find thumbnail rendering info for

@return A pointer to the rendering info if valid, otherwise NULL
```

<a id="sym-1115996"></a>

## UThumbnailManager::RegisterCustomRenderer

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 157 · prototype

```
void UThumbnailManager::RegisterCustomRenderer(UClass * Class,TSubclassOf<UThumbnailRenderer> RendererClass)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134265)

Комментарий исходника

```
Registers a custom thumbnail renderer for a specific class

@param Class	The class the custom thumbnail renderer is for
@param RendererClass The rendering class to use
```

<a id="sym-1115997"></a>

## UThumbnailManager::UnregisterCustomRenderer

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 164 · prototype

```
void UThumbnailManager::UnregisterCustomRenderer(UClass * Class)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134266)

Комментарий исходника

```
Unregisters a custom thumbnail renderer for a specific class

@param Class	The class with the custom thumbnail renderer to remove
```

<a id="sym-1115998"></a>

## UThumbnailManager::GetSharedThumbnailPool

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 169 · function

```
TSharedPtr<FAssetThumbnailPool> UThumbnailManager::GetSharedThumbnailPool() const
```

AST · строки 169–169

```
169 Возвращает SharedThumbnailPool
```

<a id="sym-1115999"></a>

## UThumbnailManager::GetOnThumbnailDirtied

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 175 · function

```
FOnThumbnailDirtied & UThumbnailManager::GetOnThumbnailDirtied()
```

Границы Ctags · строки 175–175

```
175 Возвращает OnThumbnailDirtied
```

<a id="sym-1116000"></a>

## UThumbnailManager::Get

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 221 · prototype

```
UThumbnailManager & UThumbnailManager::Get()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134267)

Комментарий исходника

```
Returns the thumbnail manager and creates it if missing
```

