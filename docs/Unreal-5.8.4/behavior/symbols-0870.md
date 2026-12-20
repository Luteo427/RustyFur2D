# Записи 869001–870000

[По модулям](README.md) · [Предыдущий том](symbols-0869.md) · [Следующий том](symbols-0871.md)

<a id="sym-869001"></a>

## FDMXFixturePatchSharedData::PostRedo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixturePatchSharedData.h, строка 39 · prototype

```
void FDMXFixturePatchSharedData::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0867.md#sym-866612)

<a id="sym-869002"></a>

## FDMXFixturePatchSharedData::SelectUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixturePatchSharedData.h, строка 49 · prototype

```
void FDMXFixturePatchSharedData::SelectUniverse(int32 UniverseID)
```

[Разбор связанной реализации](symbols-0867.md#sym-866614)

Комментарий исходника

```
Selects the universe
```

<a id="sym-869003"></a>

## FDMXFixturePatchSharedData::GetSelectedUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixturePatchSharedData.h, строка 52 · prototype

```
int32 FDMXFixturePatchSharedData::GetSelectedUniverse()
```

[Разбор связанной реализации](symbols-0867.md#sym-866615)

Комментарий исходника

```
Returns the selected universe
```

<a id="sym-869004"></a>

## FDMXFixturePatchSharedData::SelectFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixturePatchSharedData.h, строка 55 · prototype

```
void FDMXFixturePatchSharedData::SelectFixturePatch(TWeakObjectPtr<UDMXEntityFixturePatch> Patch)
```

[Разбор связанной реализации](symbols-0867.md#sym-866616)

Комментарий исходника

```
Selects the patch node
```

<a id="sym-869005"></a>

## FDMXFixturePatchSharedData::AddFixturePatchToSelection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixturePatchSharedData.h, строка 58 · prototype

```
void FDMXFixturePatchSharedData::AddFixturePatchToSelection(TWeakObjectPtr<UDMXEntityFixturePatch> Patch)
```

[Разбор связанной реализации](symbols-0867.md#sym-866617)

Комментарий исходника

```
Selects the patch node, does not clear selection
```

<a id="sym-869006"></a>

## FDMXFixturePatchSharedData::SelectFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixturePatchSharedData.h, строка 61 · prototype

```
void FDMXFixturePatchSharedData::SelectFixturePatches(const TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> & Patches)
```

[Разбор связанной реализации](symbols-0867.md#sym-866618)

Комментарий исходника

```
Selects the patch nodes
```

<a id="sym-869007"></a>

## FDMXFixturePatchSharedData::GetSelectedFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixturePatchSharedData.h, строка 64 · prototype

```
const TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> & FDMXFixturePatchSharedData::GetSelectedFixturePatches() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866619)

Комментарий исходника

```
Returns the selected patch node or nullptr if nothing is selected
```

<a id="sym-869008"></a>

## FDMXFixtureTypeSharedData::FDMXFixtureTypeSharedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 32 · prototype

```
FDMXFixtureTypeSharedData::FDMXFixtureTypeSharedData(TWeakPtr<FDMXEditor> InDMXEditorPtr)
```

[Разбор связанной реализации](symbols-0867.md#sym-866622)

Комментарий исходника

```
Constructor
```

<a id="sym-869009"></a>

## FDMXFixtureTypeSharedData::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 35 · prototype

```
void FDMXFixtureTypeSharedData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0867.md#sym-866623)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-869010"></a>

## FDMXFixtureTypeSharedData::GetReferencerName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 36 · function

```
FString FDMXFixtureTypeSharedData::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "DMXEditor::DMXFixtureTypeSharedData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает TEXT("DMXEditor::DMXFixtureTypeSharedData")
```

<a id="sym-869011"></a>

## FDMXFixtureTypeSharedData::PostUndo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 43 · prototype

```
void FDMXFixtureTypeSharedData::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0867.md#sym-866624)

Комментарий исходника

```
~Begin EditorUndoClient interface
```

<a id="sym-869012"></a>

## FDMXFixtureTypeSharedData::PostRedo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 44 · prototype

```
void FDMXFixtureTypeSharedData::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0867.md#sym-866626)

<a id="sym-869013"></a>

## FDMXFixtureTypeSharedData::SelectFixtureTypes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 48 · prototype

```
void FDMXFixtureTypeSharedData::SelectFixtureTypes(const TArray<TWeakObjectPtr<UDMXEntityFixtureType>> & InFixtureTypes)
```

[Разбор связанной реализации](symbols-0867.md#sym-866628)

Комментарий исходника

```
Selects specified Fixture Types
```

<a id="sym-869014"></a>

## FDMXFixtureTypeSharedData::SelectModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 51 · prototype

```
void FDMXFixtureTypeSharedData::SelectModes(const TArray<int32> & InModeIndices)
```

[Разбор связанной реализации](symbols-0867.md#sym-866629)

Комментарий исходника

```
Selects specified Modes
```

<a id="sym-869015"></a>

## FDMXFixtureTypeSharedData::SetFunctionAndMatrixSelection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 54 · prototype

```
void FDMXFixtureTypeSharedData::SetFunctionAndMatrixSelection(const TArray<int32> & InFunctionIndices,bool bMatrixSelected)
```

[Разбор связанной реализации](symbols-0867.md#sym-866630)

Комментарий исходника

```
Selects specified Functions
```

<a id="sym-869016"></a>

## FDMXFixtureTypeSharedData::SelectFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 58 · prototype

```
void FDMXFixtureTypeSharedData::SelectFunctions(const TArray<int32> & InFunctionIndices)
```

[Разбор связанной реализации](symbols-0867.md#sym-866643)

Комментарий исходника

```
Selects specified Functions
```

<a id="sym-869017"></a>

## FDMXFixtureTypeSharedData::GetSelectedFixtureTypes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 60 · prototype

```
const TArray<TWeakObjectPtr<UDMXEntityFixtureType>> & FDMXFixtureTypeSharedData::GetSelectedFixtureTypes() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866644)

<a id="sym-869018"></a>

## FDMXFixtureTypeSharedData::GetSelectedModeIndices

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 61 · prototype

```
const TArray<int32> & FDMXFixtureTypeSharedData::GetSelectedModeIndices() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866645)

<a id="sym-869019"></a>

## FDMXFixtureTypeSharedData::GetSelectedFunctionIndices

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 62 · prototype

```
const TArray<int32> & FDMXFixtureTypeSharedData::GetSelectedFunctionIndices() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866646)

<a id="sym-869020"></a>

## FDMXFixtureTypeSharedData::IsFixtureMatrixSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 63 · prototype

```
bool FDMXFixtureTypeSharedData::IsFixtureMatrixSelected() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866647)

<a id="sym-869021"></a>

## FDMXFixtureTypeSharedData::CanCopyModesToClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 66 · prototype

```
bool FDMXFixtureTypeSharedData::CanCopyModesToClipboard() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866631)

Комментарий исходника

```
Returns true if selected Modes can be copied
```

<a id="sym-869022"></a>

## FDMXFixtureTypeSharedData::CopyModesToClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 69 · prototype

```
void FDMXFixtureTypeSharedData::CopyModesToClipboard()
```

[Разбор связанной реализации](symbols-0867.md#sym-866632)

Комментарий исходника

```
Copies selected Modes. Only should be called when CanCopyModesToClipboard
```

<a id="sym-869023"></a>

## FDMXFixtureTypeSharedData::CanPasteModesFromClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 72 · prototype

```
bool FDMXFixtureTypeSharedData::CanPasteModesFromClipboard() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866633)

Комментарий исходника

```
Returns true if Modes can be pasted
```

<a id="sym-869024"></a>

## FDMXFixtureTypeSharedData::PasteModesFromClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 75 · prototype

```
void FDMXFixtureTypeSharedData::PasteModesFromClipboard(TArray<int32> & OutNewlyAddedModeIndices)
```

[Разбор связанной реализации](symbols-0867.md#sym-866634)

Комментарий исходника

```
Pastes the Modes clipboard to selected Modes, returns the newly added Mode indices. Only should be called when CanPasteModesFromClipboard
```

<a id="sym-869025"></a>

## FDMXFixtureTypeSharedData::CanCopyFunctionsToClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 78 · prototype

```
bool FDMXFixtureTypeSharedData::CanCopyFunctionsToClipboard() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866636)

Комментарий исходника

```
Returns true if selected Functions can be copied
```

<a id="sym-869026"></a>

## FDMXFixtureTypeSharedData::CopyFunctionsToClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 81 · prototype

```
void FDMXFixtureTypeSharedData::CopyFunctionsToClipboard()
```

[Разбор связанной реализации](symbols-0867.md#sym-866637)

Комментарий исходника

```
Copies selected Functions. Only should be called when CanCopyFunctionsToClipboard
```

<a id="sym-869027"></a>

## FDMXFixtureTypeSharedData::CanPasteFunctionsFromClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 84 · prototype

```
bool FDMXFixtureTypeSharedData::CanPasteFunctionsFromClipboard() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866639)

Комментарий исходника

```
Returns true if Functions can be pasted
```

<a id="sym-869028"></a>

## FDMXFixtureTypeSharedData::PasteFunctionsFromClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 87 · prototype

```
void FDMXFixtureTypeSharedData::PasteFunctionsFromClipboard(TArray<int32> & OutNewlyAddedFunctionIndices)
```

[Разбор связанной реализации](symbols-0867.md#sym-866640)

Комментарий исходника

```
Pastes the Modes clipboard to selected Functions, returns the newly added Function indices. Only should be called when CanPasteFunctionsFromClipboard
```

<a id="sym-869029"></a>

## FDMXFixtureTypeSharedData::CanAddMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 90 · prototype

```
bool FDMXFixtureTypeSharedData::CanAddMode() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866648)

<a id="sym-869030"></a>

## FDMXFixtureTypeSharedData::AddMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 93 · prototype

```
void FDMXFixtureTypeSharedData::AddMode()
```

[Разбор связанной реализации](symbols-0867.md#sym-866649)

<a id="sym-869031"></a>

## FDMXFixtureTypeSharedData::DuplicateModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 96 · prototype

```
void FDMXFixtureTypeSharedData::DuplicateModes(const TArray<int32> & ModeIndicesToDuplicate)
```

[Разбор связанной реализации](symbols-0867.md#sym-866650)

<a id="sym-869032"></a>

## FDMXFixtureTypeSharedData::DeleteModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 99 · prototype

```
void FDMXFixtureTypeSharedData::DeleteModes(const TArray<int32> & ModeIndicesToDelete)
```

[Разбор связанной реализации](symbols-0867.md#sym-866651)

<a id="sym-869033"></a>

## FDMXFixtureTypeSharedData::PasteClipboardToModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 102 · prototype

```
void FDMXFixtureTypeSharedData::PasteClipboardToModes(const TArray<int32> & ModeIndices)
```

[Разбор связанной реализации](symbols-0867.md#sym-866652)

<a id="sym-869034"></a>

## FDMXFixtureTypeSharedData::CanAddFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 105 · prototype

```
bool FDMXFixtureTypeSharedData::CanAddFunction() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866654)

<a id="sym-869035"></a>

## FDMXFixtureTypeSharedData::AddFunctionToSelectedMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 108 · prototype

```
void FDMXFixtureTypeSharedData::AddFunctionToSelectedMode()
```

[Разбор связанной реализации](symbols-0867.md#sym-866655)

<a id="sym-869036"></a>

## FDMXFixtureTypeSharedData::DuplicateFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 111 · prototype

```
void FDMXFixtureTypeSharedData::DuplicateFunctions(const TArray<int32> & FunctionIndicesToDuplicate)
```

[Разбор связанной реализации](symbols-0867.md#sym-866656)

<a id="sym-869037"></a>

## FDMXFixtureTypeSharedData::DeleteFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 114 · prototype

```
void FDMXFixtureTypeSharedData::DeleteFunctions(const TArray<int32> & FunctionIndicesToDelete)
```

[Разбор связанной реализации](symbols-0867.md#sym-866657)

<a id="sym-869038"></a>

## FDMXFixtureTypeSharedData::PasteClipboardToFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 117 · prototype

```
void FDMXFixtureTypeSharedData::PasteClipboardToFunctions(const TArray<int32> & FunctionIndices)
```

[Разбор связанной реализации](symbols-0867.md#sym-866658)

<a id="sym-869039"></a>

## FDMXFixtureTypeSharedData::CanAddCellAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 120 · prototype

```
bool FDMXFixtureTypeSharedData::CanAddCellAttribute() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866660)

<a id="sym-869040"></a>

## FDMXFixtureTypeSharedData::AddCellAttributeToSelectedMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixtureTypeSharedData.h, строка 123 · prototype

```
void FDMXFixtureTypeSharedData::AddCellAttributeToSelectedMode()
```

[Разбор связанной реализации](symbols-0867.md#sym-866661)

<a id="sym-869041"></a>

## FDMXPIEManager::FDMXPIEManager

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXPIEManager.h, строка 12 · prototype

```
FDMXPIEManager::FDMXPIEManager()
```

[Разбор связанной реализации](symbols-0867.md#sym-866662)

Комментарий исходника

```
Constructor
```

<a id="sym-869042"></a>

## FDMXPIEManager::~FDMXPIEManager

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXPIEManager.h, строка 15 · prototype

```
FDMXPIEManager::~FDMXPIEManager()
```

[Разбор связанной реализации](symbols-0867.md#sym-866663)

Комментарий исходника

```
Destructor
```

<a id="sym-869043"></a>

## FDMXPIEManager::OnBeginPIE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXPIEManager.h, строка 19 · prototype

```
void FDMXPIEManager::OnBeginPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0867.md#sym-866664)

Комментарий исходника

```
Called when play in editor starts
```

<a id="sym-869044"></a>

## FDMXPIEManager::OnEndPIE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXPIEManager.h, строка 22 · prototype

```
void FDMXPIEManager::OnEndPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0867.md#sym-866665)

Комментарий исходника

```
Called when play in editor ends
```

<a id="sym-869045"></a>

## UDMXEditorFactoryNew::UDMXEditorFactoryNew

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXEditorFactoryNew.h, строка 18 · prototype

```
UDMXEditorFactoryNew::UDMXEditorFactoryNew()
```

Вхождение вызова · строки 18–18

```
18 В теле другой функции вызывается UDMXEditorFactoryNew(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-869046"></a>

## UDMXEditorFactoryNew::GetDisplayName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXEditorFactoryNew.h, строка 21 · function

```
FText UDMXEditorFactoryNew::GetDisplayName() const
```

AST · строки 21–21

```
21 Возвращает FText::FromString(FString("DEPRECATED_DMXEditorFactoryNew"))
```

<a id="sym-869047"></a>

## UDMXEditorFactoryNew::FactoryCreateNew

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXEditorFactoryNew.h, строка 22 · prototype

```
UObject * UDMXEditorFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0867.md#sym-866812)

<a id="sym-869048"></a>

## UDMXEditorFactoryNew::MakeNewEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXEditorFactoryNew.h, строка 26 · prototype

```
UDMXLibrary * UDMXEditorFactoryNew::MakeNewEditor(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0867.md#sym-866813)

<a id="sym-869049"></a>

## UDMXLibraryFactory::UDMXLibraryFactory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXLibraryFactory.h, строка 18 · prototype

```
UDMXLibraryFactory::UDMXLibraryFactory()
```

[Разбор связанной реализации](symbols-0867.md#sym-866880)

<a id="sym-869050"></a>

## UDMXLibraryFactory::GetDisplayName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXLibraryFactory.h, строка 21 · function

```
FText UDMXLibraryFactory::GetDisplayName() const
```

AST · строки 21–21

```
21 Возвращает FText::FromString(TEXT("DMX Library"))
```

<a id="sym-869051"></a>

## UDMXLibraryFactory::FactoryCreateNew

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXLibraryFactory.h, строка 22 · prototype

```
UObject * UDMXLibraryFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0867.md#sym-866881)

<a id="sym-869052"></a>

## UDMXLibraryFactory::GetMenuCategories

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXLibraryFactory.h, строка 23 · prototype

```
uint32 UDMXLibraryFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866882)

<a id="sym-869053"></a>

## UDMXLibraryFromMVRFactory::UDMXLibraryFromMVRFactory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXLibraryFromMVRFactory.h, строка 22 · prototype

```
UDMXLibraryFromMVRFactory::UDMXLibraryFromMVRFactory()
```

[Разбор связанной реализации](symbols-0867.md#sym-866883)

Комментарий исходника

```
Constructor
```

<a id="sym-869054"></a>

## UDMXLibraryFromMVRFactory::FactoryCreateFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXLibraryFromMVRFactory.h, строка 25 · prototype

```
UObject * UDMXLibraryFromMVRFactory::FactoryCreateFile(UClass * InClass,UObject * Parent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCancelled)
```

[Разбор связанной реализации](symbols-0867.md#sym-866884)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-869055"></a>

## UDMXLibraryFromMVRFactory::FactoryCanImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXLibraryFromMVRFactory.h, строка 26 · prototype

```
bool UDMXLibraryFromMVRFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0867.md#sym-866885)

<a id="sym-869056"></a>

## UDMXLibraryFromMVRFactory::CanReimport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXLibraryFromMVRFactory.h, строка 34 · prototype

```
bool UDMXLibraryFromMVRFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0867.md#sym-866886)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-869057"></a>

## UDMXLibraryFromMVRFactory::SetReimportPaths

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXLibraryFromMVRFactory.h, строка 35 · prototype

```
void UDMXLibraryFromMVRFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0867.md#sym-866887)

<a id="sym-869058"></a>

## UDMXLibraryFromMVRFactory::Reimport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXLibraryFromMVRFactory.h, строка 36 · prototype

```
EReimportResult::Type UDMXLibraryFromMVRFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0867.md#sym-866888)

<a id="sym-869059"></a>

## UDMXLibraryFromMVRFactory::GetPriority

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXLibraryFromMVRFactory.h, строка 37 · prototype

```
int32 UDMXLibraryFromMVRFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866889)

<a id="sym-869060"></a>

## UDMXLibraryFromMVRFactory::GetMVRAssetImportData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Factories/DMXLibraryFromMVRFactory.h, строка 42 · prototype

```
UDMXMVRAssetImportData * UDMXLibraryFromMVRFactory::GetMVRAssetImportData(UObject * DMXLibraryObject) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866890)

Комментарий исходника

```
Returns the MVR Asset Import Data for the Object, or nullptr if it cannot be obtained
```

<a id="sym-869061"></a>

## IDMXNamedType::~IDMXNamedType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/IDMXNamedType.h, строка 15 · function

```
IDMXNamedType::~IDMXNamedType()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-869062"></a>

## IDMXNamedType::GetName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/IDMXNamedType.h, строка 18 · prototype

```
void IDMXNamedType::GetName(FString & OutUniqueName) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-869063"></a>

## IDMXNamedType::IsNameUnique

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/IDMXNamedType.h, строка 21 · prototype

```
bool IDMXNamedType::IsNameUnique(const FString & TestedName) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-869064"></a>

## IDMXNamedType::SetName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/IDMXNamedType.h, строка 24 · prototype

```
void IDMXNamedType::SetName(const FString & InDesiredName,FString & OutUniqueName)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-869065"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAssetSelected,const FAssetData &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetSelected,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-869066"></a>

## DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnParentIsHovered)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnParentIsHovered). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-869067"></a>

## SAssetPickerButton::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 21 · function

```
SAssetPickerButton::SLATE_BEGIN_ARGS(SAssetPickerButton)
```

AST · строки 21–28

```
22 Инициализирует — : _CurrentAssetValue(nullptr) , _AssetClass(UObject::StaticClass()) , _AllowedClasses() , _DisallowedClasses() , _OnParentIsHovered() , _OnAssetSelected()
28 Пустое тело функции.
```

<a id="sym-869068"></a>

## SAssetPickerButton::SLATE_ATTRIBUTE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 30 · prototype

```
SAssetPickerButton::SLATE_ATTRIBUTE(TWeakObjectPtr<UObject>,CurrentAssetValue)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The current asset value for the button label
```

<a id="sym-869069"></a>

## SAssetPickerButton::OnClickUse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 65 · prototype

```
FReply SAssetPickerButton::OnClickUse()
```

[Разбор связанной реализации](symbols-0869.md#sym-868698)

Комментарий исходника

```
Clicked Use button
```

<a id="sym-869070"></a>

## SAssetPickerButton::OnClickBrowse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 67 · prototype

```
FReply SAssetPickerButton::OnClickBrowse()
```

[Разбор связанной реализации](symbols-0869.md#sym-868699)

Комментарий исходника

```
Clicked Browse button
```

<a id="sym-869071"></a>

## SAssetPickerButton::GetObjectToolTip

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 69 · prototype

```
FText SAssetPickerButton::GetObjectToolTip() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868697)

Комментарий исходника

```
Get text tooltip for object
```

<a id="sym-869072"></a>

## SAssetPickerButton::GetDefaultComboText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 71 · prototype

```
FText SAssetPickerButton::GetDefaultComboText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868703)

Комментарий исходника

```
Get default text for the picker combo
```

<a id="sym-869073"></a>

## SAssetPickerButton::AllowSelfPinWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 73 · function

```
bool SAssetPickerButton::AllowSelfPinWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-869074"></a>

## SAssetPickerButton::GenerateAssetPicker

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 75 · prototype

```
TSharedRef<SWidget> SAssetPickerButton::GenerateAssetPicker()
```

[Разбор связанной реализации](symbols-0869.md#sym-868700)

Комментарий исходника

```
Generate asset picker window
```

<a id="sym-869075"></a>

## SAssetPickerButton::OnAssetSelectedFromPicker

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 77 · prototype

```
void SAssetPickerButton::OnAssetSelectedFromPicker(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0869.md#sym-868701)

Комментарий исходника

```
Called to validate selection from picker window
```

<a id="sym-869076"></a>

## SAssetPickerButton::OnAssetEnterPressedInPicker

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 79 · prototype

```
void SAssetPickerButton::OnAssetEnterPressedInPicker(const TArray<FAssetData> & InSelectedAssets)
```

[Разбор связанной реализации](symbols-0869.md#sym-868702)

Комментарий исходника

```
Called when enter is pressed when items are selected in the picker window
```

<a id="sym-869077"></a>

## SAssetPickerButton::OnGetComboTextValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 82 · prototype

```
FText SAssetPickerButton::OnGetComboTextValue() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868704)

Комментарий исходника

```
Used to update the combo button text
```

<a id="sym-869078"></a>

## SAssetPickerButton::GetIsParentHovered

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 84 · prototype

```
bool SAssetPickerButton::GetIsParentHovered() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868705)

Комментарий исходника

```
Returns whether the parent widget is hovered to use it's area for hovered state
```

<a id="sym-869079"></a>

## SAssetPickerButton::OnGetComboForeground

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 86 · prototype

```
FSlateColor SAssetPickerButton::OnGetComboForeground() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868706)

Комментарий исходника

```
Combo Button Color and Opacity delegate
```

<a id="sym-869080"></a>

## SAssetPickerButton::OnGetWidgetForeground

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 88 · prototype

```
FSlateColor SAssetPickerButton::OnGetWidgetForeground() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868707)

Комментарий исходника

```
Button Color and Opacity delegate
```

<a id="sym-869081"></a>

## SAssetPickerButton::OnGetWidgetBackground

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 90 · prototype

```
FSlateColor SAssetPickerButton::OnGetWidgetBackground() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868708)

Комментарий исходника

```
Button Color and Opacity delegate
```

<a id="sym-869082"></a>

## SAssetPickerButton::GetAssetData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SAssetPickerButton.h, строка 93 · prototype

```
const FAssetData & SAssetPickerButton::GetAssetData() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868709)

Комментарий исходника

```
Returns asset data of currently selected object, if bRuntimePath is true this will include _C for blueprint classes, for false it will point to UBlueprint instead
```

<a id="sym-869083"></a>

## FDMXEntityEntry::FDMXEntityEntry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 47 · function

```
FDMXEntityEntry::FDMXEntityEntry(const FText & InLabelText,EEntityEntryType InEntryType=EEntityEntryType::Heading)
```

AST · строки 47–51

```
48 Инициализирует — : Entity(nullptr) , LabelText(InLabelText) , EntryType(InEntryType)
51 Пустое тело функции.
```

<a id="sym-869084"></a>

## FDMXEntityEntry::FDMXEntityEntry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 54 · function

```
FDMXEntityEntry::FDMXEntityEntry(UDMXEntity * InEntity)
```

AST · строки 54–58

```
55 Инициализирует — : Entity(InEntity) , LabelText(FText::GetEmpty()) , EntryType(EEntityEntryType::ExistingEntity)
58 Пустое тело функции.
```

<a id="sym-869085"></a>

## FDMXEntityEntry::FDMXEntityEntry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 61 · function

```
FDMXEntityEntry::FDMXEntityEntry()
```

AST · строки 61–65

```
62 Инициализирует — : Entity(nullptr) , LabelText(FText::GetEmpty()) , EntryType(EEntityEntryType::Separator)
65 Пустое тело функции.
```

<a id="sym-869086"></a>

## FDMXEntityEntry::GetEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 68 · function

```
UDMXEntity * FDMXEntityEntry::GetEntity() const
```

AST · строки 68–68

```
68 Возвращает Entity
```

<a id="sym-869087"></a>

## FDMXEntityEntry::GetLabelText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 70 · function

```
FText FDMXEntityEntry::GetLabelText() const
```

AST · строки 70–77

```
72 Если (IsEntity())
74   Возвращает FText::FromString(Entity->GetDisplayName())
76 Возвращает LabelText
```

<a id="sym-869088"></a>

## FDMXEntityEntry::IsHeading

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 79 · function

```
bool FDMXEntityEntry::IsHeading() const
```

Результат определяет оператор == для левого операнда EntryType и правого операнда EEntityEntryType::Heading.

AST · строки 79–79

```
79 Возвращает EntryType == EEntityEntryType::Heading
```

<a id="sym-869089"></a>

## FDMXEntityEntry::IsSeparator

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 81 · function

```
bool FDMXEntityEntry::IsSeparator() const
```

Результат определяет оператор == для левого операнда EntryType и правого операнда EEntityEntryType::Separator.

AST · строки 81–81

```
81 Возвращает EntryType == EEntityEntryType::Separator
```

<a id="sym-869090"></a>

## FDMXEntityEntry::IsEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 83 · function

```
bool FDMXEntityEntry::IsEntity() const
```

Результат определяет оператор == для левого операнда EntryType и правого операнда EEntityEntryType::ExistingEntity.

AST · строки 83–83

```
83 Возвращает EntryType == EEntityEntryType::ExistingEntity
```

<a id="sym-869091"></a>

## FDMXEntityEntry::IsCreateNew

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 85 · function

```
bool FDMXEntityEntry::IsCreateNew() const
```

Результат определяет оператор == для левого операнда EntryType и правого операнда EEntityEntryType::NewEntity.

AST · строки 85–85

```
85 Возвращает EntryType == EEntityEntryType::NewEntity
```

<a id="sym-869092"></a>

## FDMXEntityEntry::GetEntryType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 87 · function

```
EEntityEntryType FDMXEntityEntry::GetEntryType() const
```

AST · строки 87–87

```
87 Возвращает EntryType
```

<a id="sym-869093"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 97 · prototype

```
DECLARE_DELEGATE_OneParam(FOnEntitySelected,UDMXEntity *)
```

Явное объявление · строки 97–97

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEntitySelected,UDMXEntity *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-869094"></a>

## DECLARE_DELEGATE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 98 · prototype

```
DECLARE_DELEGATE(FOnCreateNewEntitySelected)
```

Явное объявление · строки 98–98

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreateNewEntitySelected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-869095"></a>

## SDMXEntityDropdownMenu::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 111 · function

```
SDMXEntityDropdownMenu::SLATE_BEGIN_ARGS(SDMXEntityDropdownMenu)
```

AST · строки 111–117

```
112 Инициализирует — : _DMXEditor(nullptr) , _DMXLibrary(nullptr) , _EntityTypeFilter(nullptr) , _OnCreateNewEntitySelected() , _OnEntitySelected()
117 Пустое тело функции.
```

<a id="sym-869096"></a>

## SDMXEntityDropdownMenu::SLATE_ATTRIBUTE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 120 · function

```
SDMXEntityDropdownMenu::SLATE_ATTRIBUTE(TWeakPtr<FDMXEditor>,DMXEditor)
```

Границы Ctags с фрагментами · строки 120–195

```
137 Записывает в OnCreateNewEntityDelegate значение InArgs._OnCreateNewEntitySelected
138 Записывает в OnEntitySelectedDelegate значение InArgs._OnEntitySelected
139 Записывает в CurrentExistingEntitiesNum значение 0
140 Записывает в PrevSelectedIndex значение INDEX_NONE
142 Записывает в EntityTypeFilter значение InArgs._EntityTypeFilter
144 Записывает в EntityTypeName значение FDMXEditorUtils::GetEntityTypeNameText(GetEntityFilterClass())
146 Записывает в DMXEditor значение InArgs._DMXEditor
147 Записывает в DMXLibrary значение InArgs._DMXLibrary
149 Вызывает SAssignNew(EntitiesListView, SListView< TSharedPtr<FDMXEntityEntry> >) .ListItemsSource(&FilteredEntityEntries) .OnSelectionChanged(this, &SDMXDropdownMenuType::OnEntrySelectionChanged) .OnGenerateRow(this, &SDMXDropdownMenuType::GenerateEntryRow) .SelectionMode(ESelectionMode::Single)
155 Вызывает SAssignNew(SearchBox, SSearchBox) .HintText(FText::Format(LOCTEXT("EntitiesComboSearchBoxHint", "Search {0}"), EntityTypeName)) .OnTextChanged(this, &SDMXDropdownMenuType::OnSearchBoxTextChanged) .OnTextCommitted(this, &SDMXDropdownMenuType::OnSearchBoxTextCommitted)
161 Фрагмент с неоднозначным синтаксисом — SListViewSelectorDropdownMenu<TSharedPtr<FDMXEntityEntry>>::Construct ( // We need to use typename in order to compile on Linux typename SListViewSelectorDropdownMenu<TSharedPtr<FDMXEntityEntry> >::FArguments() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(2) [ SNew(SBox) .WidthOverride(250) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(1.f) .AutoHeight() [ SearchBox.ToSharedRef() ] +SVerticalBox::Slot() .MaxHeight(400) [ EntitiesListView.ToSharedRef() ] ] ] ], SearchBox, EntitiesListView )
190 Операция — ;
192 Вызывает EntitiesListView->EnableToolTipForceField(true)
194 Вызывает RefreshEntitiesList()
```

<a id="sym-869097"></a>

## SDMXEntityDropdownMenu::RefreshEntitiesList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 198 · function

```
void SDMXEntityDropdownMenu::RefreshEntitiesList()
```

AST · строки 198–256

```
200 Вызывает EntityEntries.Empty()
202 Объявляет — const UDMXLibrary* Library = DMXLibrary.Get().Get();
205 Если (Library == nullptr)
207   Если (TSharedPtr<FDMXEditor> Editor = DMXEditor.Get().Pin())
209     Записывает в Library значение Editor->GetDMXLibrary()
213 Если (Library == nullptr)
216   Объявляет — static const FText NoLibraryLabel(LOCTEXT("NoLibraryHeading", "No DMX Library Selected"));
217   Объявляет — TSharedPtr<FDMXEntityEntry> NoLibraryHeadingEntry = MakeShared<FDMXEntityEntry>(NoLibraryLabel);
218   Вызывает EntityEntries.Add(NoLibraryHeadingEntry)
220   Вызывает UpdateFilteredEntitiesList(SearchBox.IsValid() ? SearchBox->GetSearchText().ToString() : TEXT(""))
222   Завершает вызов без значения
225 Если (DMXEditor.Get().IsValid())
228   Объявляет — static const FText CreationHeadingLabel(LOCTEXT("CreationHeadingLabel", "Create"));
229   Объявляет — TSharedPtr<FDMXEntityEntry> CreationHeadingEntry = MakeShared<FDMXEntityEntry>(CreationHeadingLabel);
230   Вызывает EntityEntries.Add(CreationHeadingEntry)
233   Объявляет — static const FText CreationEntryLabel(FText::Format(LOCTEXT("CreationEntryLabel", "New {0}..."), EntityTypeName));
234   Объявляет — TSharedPtr<FDMXEntityEntry> CreationButtonEntry = MakeShared<FDMXEntityEntry>(CreationEntryLabel, EEntityEntryType::NewEntity);
235   Вызывает EntityEntries.Add(CreationButtonEntry)
238   Вызывает EntityEntries.Add(MakeShared<FDMXEntityEntry>())
241   Объявляет — static const FText ExistingTypesLabel(LOCTEXT("ExistingTypesLabel", "Select Existing"));
242   Объявляет — TSharedPtr<FDMXEntityEntry> ExistingHeadingEntry = MakeShared<FDMXEntityEntry>(ExistingTypesLabel);
243   Вызывает EntityEntries.Add(ExistingHeadingEntry)
247 Записывает в CurrentExistingEntitiesNum значение 0
248 Вызывает Library->ForEachEntityOfType(GetEntityFilterClass(), [this](UDMXEntity* Entity) { ++CurrentExistingEntitiesNum; TSharedPtr<FDMXEntityEntry> ExistingEntityEntry = MakeShared<FDMXEntityEntry>(Entity); EntityEntries.Add(ExistingEntityEntry); })
255 Вызывает UpdateFilteredEntitiesList(SearchBox.IsValid() ? SearchBox->GetSearchText().ToString() : TEXT(""))
```

<a id="sym-869098"></a>

## SDMXEntityDropdownMenu::RefreshEntitiesList::__anon277bd67d0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 249 · function

```
SDMXEntityDropdownMenu::RefreshEntitiesList::__anon277bd67d0102(UDMXEntity* Entity)
```

Лямбда AST · строки 249–253

```
248 Захват лямбды — [this]
250 Операция — ++CurrentExistingEntitiesNum
251 Объявляет — TSharedPtr<FDMXEntityEntry> ExistingEntityEntry = MakeShared<FDMXEntityEntry>(Entity);
252 Вызывает EntityEntries.Add(ExistingEntityEntry)
```

<a id="sym-869099"></a>

## SDMXEntityDropdownMenu::SetComboButton

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 263 · function

```
void SDMXEntityDropdownMenu::SetComboButton(TSharedPtr<SComboButton> InComboButton)
```

AST · строки 263–271

```
265 Если (InComboButton.IsValid())
267   Записывает в ComboButtonPtr значение InComboButton
269   Вызывает InComboButton->SetMenuContentWidgetToFocus(SearchBox)
```

<a id="sym-869100"></a>

## SDMXEntityDropdownMenu::ClearSelection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 273 · function

```
void SDMXEntityDropdownMenu::ClearSelection()
```

AST · строки 273–285

```
275 Вызывает SearchBox->SetText(FText::GetEmpty())
278 Вызывает EntitiesListView->SetSelection(nullptr, ESelectInfo::OnNavigation)
281 Если (CurrentExistingEntitiesNum > 0)
283   Вызывает EntitiesListView->RequestScrollIntoView(FilteredEntityEntries[0])
```

<a id="sym-869101"></a>

## SDMXEntityDropdownMenu::GetEntityFilterClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 288 · function

```
TSubclassOf<UDMXEntity> SDMXEntityDropdownMenu::GetEntityFilterClass() const
```

AST · строки 288–297

```
290 Объявляет — TSubclassOf<UDMXEntity> FromFilter = EntityTypeFilter.Get();
291 Если (FromFilter != nullptr)
293   Возвращает FromFilter
296 Возвращает TEntityType::StaticClass()
```

<a id="sym-869102"></a>

## SDMXEntityDropdownMenu::UpdateFilteredEntitiesList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 299 · function

```
void SDMXEntityDropdownMenu::UpdateFilteredEntitiesList(const FString & InSearchText)
```

AST · строки 299–333

```
302 Если (CurrentExistingEntitiesNum == 0 || InSearchText.IsEmpty())
304   Записывает в FilteredEntityEntries значение EntityEntries
306 Иначе
308   Вызывает FilteredEntityEntries.Empty()
310   Перебор — for (TSharedPtr<FDMXEntityEntry>& MenuEntry : EntityEntries)
313     Если (MenuEntry->IsHeading() || MenuEntry->IsSeparator())
315       Переходит к следующей итерации — continue;
318     Если (MenuEntry->GetLabelText().ToString().Contains(InSearchText))
320       Вызывает FilteredEntityEntries.Add(MenuEntry)
325   Если (FilteredEntityEntries.Num() > 0)
327     Вызывает EntitiesListView->SetSelection(FilteredEntityEntries[0], ESelectInfo::OnNavigation)
332 Вызывает EntitiesListView->RequestListRefresh()
```

<a id="sym-869103"></a>

## SDMXEntityDropdownMenu::OnEntrySelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 335 · function

```
void SDMXEntityDropdownMenu::OnEntrySelectionChanged(TSharedPtr<FDMXEntityEntry> InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 335–416

```
337 Если (InItem.IsValid() && (InItem->IsEntity() || InItem->IsCreateNew()) && SelectInfo != ESelectInfo::OnNavigation)
340   Вызывает ClearSelection()
342   Если (TSharedPtr<SComboButton> PinnedComboBtn = ComboButtonPtr.Pin())
344     Вызывает PinnedComboBtn->SetIsOpen(false)
347   Если (InItem->IsEntity())
349     Если (OnEntitySelectedDelegate.IsBound())
351       Объявляет — UDMXEntity* Entity = InItem->GetEntity();
352       Вызывает check(Entity != nullptr)
354       Вызывает OnEntitySelectedDelegate.ExecuteIfBound(Entity)
357   Иначе
357     Если (InItem->IsCreateNew())
359       Если (TSharedPtr<FDMXEditor> PinnedEditor = DMXEditor.Get().Pin())
361         Объявляет — const TSubclassOf<UDMXEntity>&& FilterClass = GetEntityFilterClass();
363         Объявляет — const FText TransactionText = FilterClass->IsChildOf(UDMXEntityFixtureType::StaticClass()) ? LOCTEXT("AddFixtureTypeTransaction", "Add Fixture Type") : LOCTEXT("AddFixturePatchTransaction", "Add Fixture Patch");
367         Объявляет — const FScopedTransaction AddEntityTransaction(TransactionText);
369         Если (FilterClass->IsChildOf(UDMXEntityFixtureType::StaticClass()))
371           Вызывает PinnedEditor->GetToolkitCommands()->ExecuteAction(FDMXEditorCommands::Get().AddNewEntityFixtureType.ToSharedRef())
373           Вызывает PinnedEditor->InvokeEditorTabFromEntityType(UDMXEntityFixtureType::StaticClass())
375         Иначе
375           Если (FilterClass->IsChildOf(UDMXEntityFixturePatch::StaticClass()))
377             Вызывает PinnedEditor->GetToolkitCommands()->ExecuteAction(FDMXEditorCommands::Get().AddNewEntityFixturePatch.ToSharedRef())
379             Вызывает PinnedEditor->InvokeEditorTabFromEntityType(UDMXEntityFixturePatch::StaticClass())
383       Вызывает OnCreateNewEntityDelegate.ExecuteIfBound()
386 Иначе
386   Если (InItem.IsValid() && SelectInfo != ESelectInfo::OnMouseClick)
388     Объявляет — int32 SelectedIdx = INDEX_NONE;
389     Если (FilteredEntityEntries.Find(InItem, /*out*/ SelectedIdx))
391       Если (InItem->IsSeparator() || InItem->IsHeading())
393         Объявляет — int32 SelectionDirection = SelectedIdx - PrevSelectedIndex;
396         Записывает в PrevSelectedIndex значение SelectedIdx
399         Если (SelectionDirection == 0)
401           Записывает в SelectionDirection значение 1
404         Если (SelectedIdx + SelectionDirection >= 0 && SelectedIdx + SelectionDirection < FilteredEntityEntries.Num())
406           Вызывает EntitiesListView->SetSelection(FilteredEntityEntries[SelectedIdx + SelectionDirection], ESelectInfo::OnNavigation)
409       Иначе
412         Записывает в PrevSelectedIndex значение SelectedIdx
```

<a id="sym-869104"></a>

## SDMXEntityDropdownMenu::GenerateEntryRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 418 · function

```
TSharedRef<ITableRow> SDMXEntityDropdownMenu::GenerateEntryRow(TSharedPtr<FDMXEntityEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 418–483

```
420 Если (Entry->IsHeading())
422   Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.NoHoverTableRow")) .ShowSelection(false) [ SNew(SBox) .Padding(1.f) [ SNew(STextBlock) .Text(Entry->GetLabelText()) .TextStyle(FAppStyle::Get(), TEXT("Menu.Heading")) ] ]
436 Иначе
436   Если (Entry->IsSeparator())
438     Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable ) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.NoHoverTableRow")) .ShowSelection(false) [ SNew(SBox) .Padding(1.f) [ SNew(SBorder) .Padding(FAppStyle::GetMargin(TEXT("Menu.Separator.Padding"))) .BorderImage(FAppStyle::GetBrush(TEXT("Menu.Separator"))) ] ]
452   Иначе
452     Если (Entry->IsEntity() || Entry->IsCreateNew())
454       Объявляет — static const FVector2D EntriesMargin( DMXEditor.Get().IsValid() ? 8.0f : 0.0f, 1.0f);
458       Возвращает SNew(SComboRow< TSharedPtr<FString> >, OwnerTable) .ToolTip(GetToolTipForEntry(Entry)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(EntriesMargin) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .HighlightText(this, &SDMXDropdownMenuType::GetCurrentSearchString) .Text(Entry->GetLabelText()) ] ]
481 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable)
```

<a id="sym-869105"></a>

## SDMXEntityDropdownMenu::OnSearchBoxTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 485 · function

```
void SDMXEntityDropdownMenu::OnSearchBoxTextChanged(const FText & InSearchText)
```

AST · строки 485–489

```
488 Вызывает UpdateFilteredEntitiesList(InSearchText.ToString())
```

<a id="sym-869106"></a>

## SDMXEntityDropdownMenu::OnSearchBoxTextCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 491 · function

```
void SDMXEntityDropdownMenu::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 491–501

```
493 Если (CommitInfo == ETextCommit::OnEnter)
495   Объявляет — TArray<TSharedPtr<FDMXEntityEntry>> SelectedItems = EntitiesListView->GetSelectedItems();
496   Если (SelectedItems.Num() > 0)
498     Вызывает EntitiesListView->SetSelection(SelectedItems[0])
```

<a id="sym-869107"></a>

## SDMXEntityDropdownMenu::GetCurrentSearchString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 503 · function

```
FText SDMXEntityDropdownMenu::GetCurrentSearchString() const
```

Возвращает результат SearchBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает SearchBox->GetText()
```

<a id="sym-869108"></a>

## SDMXEntityDropdownMenu::GetToolTipForEntry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 508 · function

```
TSharedRef<SToolTip> SDMXEntityDropdownMenu::GetToolTipForEntry(TSharedPtr<FDMXEntityEntry> Entry) const
```

AST · строки 508–528

```
510 Если (Entry->IsCreateNew())
512   Возвращает SNew(SToolTip) .Text(FText::Format(LOCTEXT("AddEntityToolTip", "Create a new {0}"), EntityTypeName))
515 Иначе
515   Если (Entry->IsEntity())
517     Возвращает SNew(SToolTip) .Text(FText::Format( LOCTEXT("UseEntityToolTip", "Existing {0}: {1}"), EntityTypeName, FText::FromString(Entry->GetEntity()->GetDisplayName()) ))
526 Возвращает SNew(SToolTip) .Text(FText::GetEmpty())
```

<a id="sym-869109"></a>

## SDMXEntityPickerButton::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 566 · function

```
SDMXEntityPickerButton::SLATE_BEGIN_ARGS(SDMXEntityPickerButton)
```

AST · строки 566–575

```
567 Инициализирует — : _CurrentEntity(nullptr) , _HasMultipleValues(false) , _DMXEditor(nullptr) , _DMXLibrary(nullptr) , _EntityTypeFilter(nullptr) , _ForegroundColor(FLinearColor::White) , _OnCreateNewEntitySelected() , _OnEntitySelected()
575 Пустое тело функции.
```

<a id="sym-869110"></a>

## SDMXEntityPickerButton::SLATE_ATTRIBUTE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 578 · function

```
SDMXEntityPickerButton::SLATE_ATTRIBUTE(TWeakObjectPtr<TEntityType>,CurrentEntity)
```

Границы Ctags · строки 578–701

```
603 Записывает в OnCreateNewEntityDelegate значение InArgs._OnCreateNewEntitySelected
604 Записывает в OnEntitySelectedDelegate значение InArgs._OnEntitySelected
606 Записывает в CurrentEntity значение InArgs._CurrentEntity
607 Записывает в HasMultipleValues значение InArgs._HasMultipleValues
608 Записывает в EntityTypeFilter значение InArgs._EntityTypeFilter
610 Записывает в DMXEditor значение InArgs._DMXEditor
611 Записывает в DMXLibrary значение InArgs._DMXLibrary
614 Объявляет — TSharedPtr<SComboButton> ComboButton;
615 Объявляет — TSharedPtr<SDMXEntityDropdownMenu<TEntityType>> EntitiesDropdownList;
616 Объявляет — TSharedPtr<SHorizontalBox> ButtonsContainer;
618 Операция — ChildSlot [ // The border allow us to have transparency on all of its widgets at once SNew(SBorder) .BorderBackgroundColor(FLinearColor(0, 0, 0, 0)) .ColorAndOpacity(InArgs._ForegroundColor) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(ComboButton, SComboButton) .ButtonContent() [ // Show the name of the asset or actor SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(this, &SDMXEntityPickerType::OnGetSelectedEntityName) ] .MenuContent() [ SAssignNew(EntitiesDropdownList, SDMXEntityDropdownMenu<TEntityType>) .DMXEditor(DMXEditor) .EntityTypeFilter(this, &SDMXEntityPickerType::GetEntityFilterClass) .DMXLibrary(InArgs._DMXLibrary) .OnEntitySelected(this, &SDMXEntityPickerType::OnEntitySelected) .OnCreateNewEntitySelected(InArgs._OnCreateNewEntitySelected) ] .IsFocusable(true) .ToolTipText(this, &SDMXEntityPickerType::OnGetSelectedEntityName) .ContentPadding(2.0f) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OnComboBoxOpened(FOnComboBoxOpened::CreateLambda([EntitiesDropdownList]() { EntitiesDropdownList->ClearSelection(); EntitiesDropdownList->RefreshEntitiesList(); })) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ // Wrapper to optionally hide the buttons when the editor is not available SNew(SBox) .Visibility(this, &SDMXEntityPickerType::GetEditorButtonsVisibility) [ PropertyCustomizationHelpers::MakeUseSelectedButton( FSimpleDelegate::CreateSP(this, &SDMXEntityPickerType::OnUseSelectedEntityClicked), FText::Format( LOCTEXT("UseSelectedButtonLabel", "Use selected from {0} tab"), FDMXEditorUtils::GetEntityTypeNameText(GetEntityFilterClass(), true) )) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ // Wrapper to optionally hide the buttons when the editor is not available SNew(SBox) .Visibility(this, &SDMXEntityPickerType::GetEditorButtonsVisibility) [ PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP(this, &SDMXEntityPickerType::OnBrowseEntityClicked), FText::Format( LOCTEXT("BrowseButtonLabel", "Browse to {0} in its tab"), FDMXEditorUtils::GetEntityTypeNameText(GetEntityFilterClass(), false) ), TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &SDMXEntityPickerType::GetCanBrowseEntity)) ) ] ] ] ]
700 Вызывает EntitiesDropdownList->SetComboButton(ComboButton)
```

<a id="sym-869111"></a>

## SDMXEntityPickerButton::SLATE_ATTRIBUTE::__anon277bd67d0202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 654 · function

```
SDMXEntityPickerButton::SLATE_ATTRIBUTE::__anon277bd67d0202()
```

Лямбда AST · строки 654–657

```
653 Захват лямбды — [EntitiesDropdownList]
655 Вызывает EntitiesDropdownList->ClearSelection()
656 Вызывает EntitiesDropdownList->RefreshEntitiesList()
```

<a id="sym-869112"></a>

## SDMXEntityPickerButton::GetEntityFilterClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 704 · function

```
TSubclassOf<UDMXEntity> SDMXEntityPickerButton::GetEntityFilterClass() const
```

AST · строки 704–713

```
706 Объявляет — TSubclassOf<UDMXEntity> FromFilter = EntityTypeFilter.Get();
707 Если (FromFilter != nullptr)
709   Возвращает FromFilter
712 Возвращает TEntityType::StaticClass()
```

<a id="sym-869113"></a>

## SDMXEntityPickerButton::GetEditorButtonsVisibility

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 715 · function

```
EVisibility SDMXEntityPickerButton::GetEditorButtonsVisibility() const
```

AST · строки 715–718

```
717 Возвращает DMXEditor.Get().IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-869114"></a>

## SDMXEntityPickerButton::OnBrowseEntityClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 720 · function

```
void SDMXEntityPickerButton::OnBrowseEntityClicked() const
```

AST · строки 720–729

```
722 Объявляет — UDMXEntity* Entity = CurrentEntity.Get().Get();
724 Объявляет — TSharedPtr<FDMXEditor> PinnedEditor = DMXEditor.Get().Pin();
725 Если (PinnedEditor.IsValid() && Entity != nullptr)
727   Вызывает PinnedEditor->SelectEntityInItsTypeTab(Entity, ESelectInfo::OnMouseClick)
```

<a id="sym-869115"></a>

## SDMXEntityPickerButton::OnUseSelectedEntityClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 731 · function

```
void SDMXEntityPickerButton::OnUseSelectedEntityClicked()
```

AST · строки 731–743

```
733 Если (TSharedPtr<FDMXEditor> PinnedEditor = DMXEditor.Get().Pin())
735   Объявляет — const TArray<UDMXEntity*>&& SelectedEntities = PinnedEditor->GetSelectedEntitiesFromTypeTab(GetEntityFilterClass());
738   Если (SelectedEntities.Num() == 1)
740     Вызывает OnEntitySelected(SelectedEntities[0])
```

<a id="sym-869116"></a>

## SDMXEntityPickerButton::OnEntitySelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 745 · function

```
void SDMXEntityPickerButton::OnEntitySelected(UDMXEntity * InEntity)
```

AST · строки 745–752

```
747 Вызывает check(InEntity != nullptr)
748 Если (OnEntitySelectedDelegate.IsBound())
750   Вызывает OnEntitySelectedDelegate.Execute(InEntity)
```

<a id="sym-869117"></a>

## SDMXEntityPickerButton::OnGetSelectedEntityName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 754 · function

```
FText SDMXEntityPickerButton::OnGetSelectedEntityName() const
```

AST · строки 754–769

```
756 Если (HasMultipleValues.Get())
758   Возвращает LOCTEXT("MultipleValues_Label", "Multiple Values")
760 Иначе
760   Если (const UDMXEntity* Entity = CurrentEntity.Get().Get())
762     Возвращает FText::FromString(Entity->GetDisplayName())
765 Возвращает FText::Format( LOCTEXT("NullReference_Label", "Select {0}"), FDMXEditorUtils::GetEntityTypeNameText(GetEntityFilterClass(), false) )
```

<a id="sym-869118"></a>

## SDMXEntityPickerButton::GetCanBrowseEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXEntityDropdownMenu.h, строка 771 · function

```
bool SDMXEntityPickerButton::GetCanBrowseEntity() const
```

AST · строки 771–774

```
773 Возвращает !HasMultipleValues.Get() && CurrentEntity.Get().Get() != nullptr
```

<a id="sym-869119"></a>

## FDMXReadOnlyFixturePatchListDescriptor::FDMXReadOnlyFixturePatchListDescriptor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 55 · function

```
FDMXReadOnlyFixturePatchListDescriptor::FDMXReadOnlyFixturePatchListDescriptor()
```

AST · строки 55–65

```
56 Инициализирует — : SortedByColumnID(FDMXReadOnlyFixturePatchListCollumnIDs::Patch) , ColumnIDToShowStateMap(TMap<FName, bool>())
59 Записывает в ColumnIDToShowStateMap.Add(FDMXReadOnlyFixturePatchListCollumnIDs::EditorColor) значение true
60 Записывает в ColumnIDToShowStateMap.Add(FDMXReadOnlyFixturePatchListCollumnIDs::FixturePatchName) значение true
61 Записывает в ColumnIDToShowStateMap.Add(FDMXReadOnlyFixturePatchListCollumnIDs::FixtureID) значение true
62 Записывает в ColumnIDToShowStateMap.Add(FDMXReadOnlyFixturePatchListCollumnIDs::FixtureType) значение false
63 Записывает в ColumnIDToShowStateMap.Add(FDMXReadOnlyFixturePatchListCollumnIDs::Mode) значение false
64 Записывает в ColumnIDToShowStateMap.Add(FDMXReadOnlyFixturePatchListCollumnIDs::Patch) значение true
```

<a id="sym-869120"></a>

## SDMXReadOnlyFixturePatchList::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 82 · function

```
SDMXReadOnlyFixturePatchList::DECLARE_DELEGATE_OneParam(FDMXFixturePatchListRowDelegate,TSharedPtr<FDMXReadOnlyFixturePatchListItem>)
```

Границы Ctags · строки 82–89

```
89 Пустое тело функции.
```

<a id="sym-869121"></a>

## SDMXReadOnlyFixturePatchList::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 91 · prototype

```
SDMXReadOnlyFixturePatchList::SLATE_ARGUMENT(FDMXReadOnlyFixturePatchListDescriptor,ListDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Descriptor of the list, useful for loading and storing the state of the list to disk
```

<a id="sym-869122"></a>

## SDMXReadOnlyFixturePatchList::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 126 · prototype

```
void SDMXReadOnlyFixturePatchList::RequestRefresh()
```

[Разбор связанной реализации](symbols-0868.md#sym-867867)

Комментарий исходника

```
Updates the List on the next tick
```

<a id="sym-869123"></a>

## SDMXReadOnlyFixturePatchList::GetFixturePatchesInDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 129 · prototype

```
TArray<UDMXEntityFixturePatch * > SDMXReadOnlyFixturePatchList::GetFixturePatchesInDMXLibrary() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867868)

Комментарий исходника

```
Gets all fixture patches in the DMX Library
```

<a id="sym-869124"></a>

## SDMXReadOnlyFixturePatchList::GetFixturePatchesInList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 132 · prototype

```
TArray<UDMXEntityFixturePatch * > SDMXReadOnlyFixturePatchList::GetFixturePatchesInList() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867869)

Комментарий исходника

```
Gets all fixture patches displayed in the list. Note, the result does not contain excluded fixture patches.
```

<a id="sym-869125"></a>

## SDMXReadOnlyFixturePatchList::GetSelectedFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 135 · prototype

```
TArray<UDMXEntityFixturePatch * > SDMXReadOnlyFixturePatchList::GetSelectedFixturePatches() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867872)

Комментарий исходника

```
Gets current selected fixture patches in the list
```

<a id="sym-869126"></a>

## SDMXReadOnlyFixturePatchList::SetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 138 · prototype

```
void SDMXReadOnlyFixturePatchList::SetDMXLibrary(UDMXLibrary * InDMXLibrary)
```

[Разбор связанной реализации](symbols-0868.md#sym-867875)

Комментарий исходника

```
Sets the displayed DMX library. Note, this does not refresh the list. Call RequestRefresh() to update the list.
```

<a id="sym-869127"></a>

## SDMXReadOnlyFixturePatchList::SetExcludedFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 141 · prototype

```
void SDMXReadOnlyFixturePatchList::SetExcludedFixturePatches(const TArray<UDMXEntityFixturePatch * > & NewExcludedFixturePatches)
```

[Разбор связанной реализации](symbols-0868.md#sym-867876)

Комментарий исходника

```
Sets the excluded fixture patches. Note, this does not refresh the list. Call RequestRefresh() to update the list.
```

<a id="sym-869128"></a>

## SDMXReadOnlyFixturePatchList::SelectItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 144 · prototype

```
void SDMXReadOnlyFixturePatchList::SelectItems(const TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> & ItemsToSelect,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-0868.md#sym-867877)

Комментарий исходника

```
Selects specified items in the list
```

<a id="sym-869129"></a>

## SDMXReadOnlyFixturePatchList::SetItemSelection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 147 · prototype

```
void SDMXReadOnlyFixturePatchList::SetItemSelection(TSharedPtr<FDMXReadOnlyFixturePatchListItem> SelectedItem,bool bSelected,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-0868.md#sym-867878)

Комментарий исходника

```
Sets the selection state of the given item, if valid
```

<a id="sym-869130"></a>

## SDMXReadOnlyFixturePatchList::GetSelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 150 · prototype

```
TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> SDMXReadOnlyFixturePatchList::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867879)

Комментарий исходника

```
Returns the selected items
```

<a id="sym-869131"></a>

## SDMXReadOnlyFixturePatchList::MakeListDescriptor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 153 · prototype

```
FDMXReadOnlyFixturePatchListDescriptor SDMXReadOnlyFixturePatchList::MakeListDescriptor() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867880)

Комментарий исходника

```
Gets the a descriptor for the current parameters for this list
```

<a id="sym-869132"></a>

## SDMXReadOnlyFixturePatchList::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 156 · function

```
UDMXLibrary * SDMXReadOnlyFixturePatchList::GetDMXLibrary() const
```

Возвращает результат WeakDMXLibrary.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает WeakDMXLibrary.Get()
```

<a id="sym-869133"></a>

## SDMXReadOnlyFixturePatchList::GetListItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 159 · function

```
TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> SDMXReadOnlyFixturePatchList::GetListItems() const
```

AST · строки 159–159

```
159 Возвращает ListItems
```

<a id="sym-869134"></a>

## SDMXReadOnlyFixturePatchList::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 163 · prototype

```
void SDMXReadOnlyFixturePatchList::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0868.md#sym-867881)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-869135"></a>

## SDMXReadOnlyFixturePatchList::GetReferencerName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 164 · prototype

```
FString SDMXReadOnlyFixturePatchList::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867882)

<a id="sym-869136"></a>

## SDMXReadOnlyFixturePatchList::GetHeaderRowFilterMenuName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 168 · prototype

```
FName SDMXReadOnlyFixturePatchList::GetHeaderRowFilterMenuName() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867889)

Комментарий исходника

```
Returns the menu name of the header row filter menu. Useful to override the default menu and extend it only for a specfic inherited class
```

<a id="sym-869137"></a>

## SDMXReadOnlyFixturePatchList::ForceRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 171 · prototype

```
void SDMXReadOnlyFixturePatchList::ForceRefresh()
```

[Разбор связанной реализации](symbols-0868.md#sym-867883)

Комментарий исходника

```
Refreshes the Fixture Patch List
```

<a id="sym-869138"></a>

## SDMXReadOnlyFixturePatchList::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 174 · prototype

```
TSharedRef<SHeaderRow> SDMXReadOnlyFixturePatchList::GenerateHeaderRow()
```

[Разбор связанной реализации](symbols-0868.md#sym-867887)

Комментарий исходника

```
Called to generate the header row of the list
```

<a id="sym-869139"></a>

## SDMXReadOnlyFixturePatchList::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 177 · prototype

```
TSharedRef<ITableRow> SDMXReadOnlyFixturePatchList::OnGenerateRow(TSharedPtr<FDMXReadOnlyFixturePatchListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0868.md#sym-867888)

Комментарий исходника

```
Called to generate a row in the list
```

<a id="sym-869140"></a>

## SDMXReadOnlyFixturePatchList::ToggleColumnShowState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 180 · prototype

```
void SDMXReadOnlyFixturePatchList::ToggleColumnShowState(const FName ColumnID)
```

[Разбор связанной реализации](symbols-0868.md#sym-867909)

Комментарий исходника

```
Toggles show state of the column with the given ID
```

<a id="sym-869141"></a>

## SDMXReadOnlyFixturePatchList::GenerateHeaderRowFilterMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 184 · prototype

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchList::GenerateHeaderRowFilterMenu()
```

[Разбор связанной реализации](symbols-0868.md#sym-867890)

Комментарий исходника

```
Generates a filter menu fot the Header Row of the List
```

<a id="sym-869142"></a>

## SDMXReadOnlyFixturePatchList::ApplyListDescriptor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 187 · prototype

```
void SDMXReadOnlyFixturePatchList::ApplyListDescriptor(const FDMXReadOnlyFixturePatchListDescriptor & InListDescriptor)
```

[Разбор связанной реализации](symbols-0868.md#sym-867892)

Комментарий исходника

```
Applies settings of the list descriptor
```

<a id="sym-869143"></a>

## SDMXReadOnlyFixturePatchList::FilterListItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 190 · prototype

```
TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> SDMXReadOnlyFixturePatchList::FilterListItems(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0868.md#sym-867893)

Комментарий исходника

```
Filters ListItems array by the given search text
```

<a id="sym-869144"></a>

## SDMXReadOnlyFixturePatchList::SortByColumnID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 193 · prototype

```
void SDMXReadOnlyFixturePatchList::SortByColumnID(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0868.md#sym-867898)

Комментарий исходника

```
Sort the list by ColumnId
```

<a id="sym-869145"></a>

## SDMXReadOnlyFixturePatchList::OnSearchTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 196 · prototype

```
void SDMXReadOnlyFixturePatchList::OnSearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0868.md#sym-867905)

Комментарий исходника

```
Called when text from searchbox is changed
```

<a id="sym-869146"></a>

## SDMXReadOnlyFixturePatchList::OnEntityAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 199 · prototype

```
void SDMXReadOnlyFixturePatchList::OnEntityAddedOrRemoved(UDMXLibrary * InDMXLibrary,TArray<UDMXEntity * > Entities)
```

[Разбор связанной реализации](symbols-0868.md#sym-867906)

Комментарий исходника

```
Called when entities were added or removed from the DMX Library
```

<a id="sym-869147"></a>

## SDMXReadOnlyFixturePatchList::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 202 · prototype

```
void SDMXReadOnlyFixturePatchList::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

[Разбор связанной реализации](symbols-0868.md#sym-867907)

Комментарий исходника

```
Called when a Fixture Patch changed
```

<a id="sym-869148"></a>

## SDMXReadOnlyFixturePatchList::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 205 · prototype

```
void SDMXReadOnlyFixturePatchList::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0868.md#sym-867908)

Комментарий исходника

```
Called when a Fixture Type changed
```

<a id="sym-869149"></a>

## SDMXReadOnlyFixturePatchList::IsColumnShown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 208 · prototype

```
bool SDMXReadOnlyFixturePatchList::IsColumnShown(const FName ColumnID) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867910)

Комментарий исходника

```
Gets show state of the column with the given ID
```

<a id="sym-869150"></a>

## SDMXReadOnlyFixturePatchList::GetColumnSortMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchList.h, строка 211 · prototype

```
EColumnSortMode::Type SDMXReadOnlyFixturePatchList::GetColumnSortMode(const FName ColumnID) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867911)

Комментарий исходника

```
Returns the column sort mode for the list
```

<a id="sym-869151"></a>

## SDMXReadOnlyFixturePatchListRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchListRow.h, строка 17 · function

```
SDMXReadOnlyFixturePatchListRow::SLATE_BEGIN_ARGS(SDMXReadOnlyFixturePatchListRow)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-869152"></a>

## SDMXReadOnlyFixturePatchListRow::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchListRow.h, строка 20 · prototype

```
SDMXReadOnlyFixturePatchListRow::SLATE_EVENT(FOnDragDetected,OnRowDragDetected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-869153"></a>

## SDMXReadOnlyFixturePatchListRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchListRow.h, строка 29 · prototype

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0868.md#sym-867913)

Комментарий исходника

```
~ Begin SMultiColumnTableRow interface
```

<a id="sym-869154"></a>

## SDMXReadOnlyFixturePatchListRow::GenerateEditorColorRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchListRow.h, строка 34 · prototype

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GenerateEditorColorRow()
```

[Разбор связанной реализации](symbols-0868.md#sym-867914)

Комментарий исходника

```
Generates the row that displays the Fixture Patch Editor Color
```

<a id="sym-869155"></a>

## SDMXReadOnlyFixturePatchListRow::GenerateFixturePatchNameRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchListRow.h, строка 37 · prototype

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GenerateFixturePatchNameRow()
```

[Разбор связанной реализации](symbols-0868.md#sym-867915)

Комментарий исходника

```
Generates the row that displays the Fixture Patch Name
```

<a id="sym-869156"></a>

## SDMXReadOnlyFixturePatchListRow::GenerateFixtureIDRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchListRow.h, строка 40 · prototype

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GenerateFixtureIDRow()
```

[Разбор связанной реализации](symbols-0868.md#sym-867916)

Комментарий исходника

```
Generates the row that displays the Fixture ID
```

<a id="sym-869157"></a>

## SDMXReadOnlyFixturePatchListRow::GenerateFixtureTypeRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchListRow.h, строка 43 · prototype

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GenerateFixtureTypeRow()
```

[Разбор связанной реализации](symbols-0868.md#sym-867917)

Комментарий исходника

```
Generates the row that displays the Fixture Type
```

<a id="sym-869158"></a>

## SDMXReadOnlyFixturePatchListRow::GenerateModeRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchListRow.h, строка 46 · prototype

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GenerateModeRow()
```

[Разбор связанной реализации](symbols-0868.md#sym-867918)

Комментарий исходника

```
Generates the row that displays the Mode
```

<a id="sym-869159"></a>

## SDMXReadOnlyFixturePatchListRow::GeneratePatchRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SDMXReadOnlyFixturePatchListRow.h, строка 49 · prototype

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GeneratePatchRow()
```

[Разбор связанной реализации](symbols-0868.md#sym-867919)

Комментарий исходника

```
Generates the row that displays the Patch
```

<a id="sym-869160"></a>

## SNameListPicker::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 25 · prototype

```
SNameListPicker::DECLARE_DELEGATE_OneParam(FOnValueChanged,FName)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-869161"></a>

## SNameListPicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 29 · function

```
SNameListPicker::SLATE_BEGIN_ARGS(SNameListPicker)
```

AST · строки 29–39

```
30 Инициализирует — : _ComboButtonStyle(&FCoreStyle::Get().GetWidgetStyle< FComboButtonStyle >("ComboButton")) , _ButtonStyle(nullptr) , _bDisplayWarningIcon(false) , _bCanBeNone(false) , _ForegroundColor(FCoreStyle::Get().GetSlateColor("InvertedForeground")) , _ContentPadding(FMargin(2.f, 0.f)) , _HasMultipleValues(false) , _Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) , _MaxVisibleItems(15)
39 Пустое тело функции.
```

<a id="sym-869162"></a>

## SNameListPicker::SLATE_STYLE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 42 · prototype

```
SNameListPicker::SLATE_STYLE_ARGUMENT(FComboButtonStyle,ComboButtonStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The visual style of the combo button
```

<a id="sym-869163"></a>

## SNameListPicker::GetSearchBoxVisibility

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 83 · prototype

```
EVisibility SNameListPicker::GetSearchBoxVisibility() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868883)

<a id="sym-869164"></a>

## SNameListPicker::OnSearchBoxTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 84 · prototype

```
void SNameListPicker::OnSearchBoxTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0869.md#sym-868884)

<a id="sym-869165"></a>

## SNameListPicker::OnSearchBoxTextCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 85 · prototype

```
void SNameListPicker::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0869.md#sym-868885)

<a id="sym-869166"></a>

## SNameListPicker::UpdateFilteredOptions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 86 · prototype

```
void SNameListPicker::UpdateFilteredOptions(const FString & Filter)
```

[Разбор связанной реализации](symbols-0869.md#sym-868886)

<a id="sym-869167"></a>

## SNameListPicker::GetCurrentNameLabel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 88 · prototype

```
FText SNameListPicker::GetCurrentNameLabel() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868887)

<a id="sym-869168"></a>

## SNameListPicker::UpdateOptionsSource

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 90 · prototype

```
void SNameListPicker::UpdateOptionsSource()
```

[Разбор связанной реализации](symbols-0869.md#sym-868876)

<a id="sym-869169"></a>

## SNameListPicker::GenerateNameItemWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 93 · prototype

```
TSharedRef<ITableRow> SNameListPicker::GenerateNameItemWidget(TSharedPtr<FName> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868877)

Комментарий исходника

```
Create an option widget for the combo box
```

<a id="sym-869170"></a>

## SNameListPicker::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 95 · prototype

```
void SNameListPicker::OnSelectionChanged(const TSharedPtr<FName> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0869.md#sym-868878)

Комментарий исходника

```
Handles a selection change from the combo box
```

<a id="sym-869171"></a>

## SNameListPicker::OnClickItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 96 · prototype

```
void SNameListPicker::OnClickItem(const TSharedPtr<FName> Item)
```

[Разбор связанной реализации](symbols-0869.md#sym-868879)

<a id="sym-869172"></a>

## SNameListPicker::OnUserSelectedItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 97 · prototype

```
void SNameListPicker::OnUserSelectedItem(const TSharedPtr<FName> Item)
```

[Разбор связанной реализации](symbols-0869.md#sym-868880)

<a id="sym-869173"></a>

## SNameListPicker::GetSelectedItemFromCurrentValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 99 · prototype

```
TSharedPtr<FName> SNameListPicker::GetSelectedItemFromCurrentValue() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868881)

<a id="sym-869174"></a>

## SNameListPicker::OnMenuOpened

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 107 · prototype

```
void SNameListPicker::OnMenuOpened()
```

[Разбор связанной реализации](symbols-0869.md#sym-868882)

Комментарий исходника

```
Workaround to keep the correct option highlighted in the dropdown menu.
When code changes the current value of the property this button represents, it's possible
that the button will keep the previous value highlighted. So we set the currently highlighted
option every time the menu is opened.
```

<a id="sym-869175"></a>

## SNameListPicker::OnTextCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Widgets/SNameListPicker.h, строка 110 · prototype

```
void SNameListPicker::OnTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0869.md#sym-868888)

Комментарий исходника

```
Called when text was commited
```

<a id="sym-869176"></a>

## UE::DMX::FDMXAttributeToDefaultPhyiscalProperties::ResetToDefaultPhysicalProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Internal/DMXAttributeToDefaultPhyiscalProperties.h, строка 17 · prototype

```
void UE::DMX::FDMXAttributeToDefaultPhyiscalProperties::ResetToDefaultPhysicalProperties(FDMXFixtureFunction & InOutFunction)
```

[Разбор связанной реализации](symbols-0870.md#sym-869178)

Комментарий исходника

```
Returns the value range for specified physical unit
```

<a id="sym-869177"></a>

## UE::DMX::FDMXAttributeToDefaultPhyiscalProperties::FDefaultPhyicalProperties::FDefaultPhyicalProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Internal/DMXAttributeToDefaultPhyiscalProperties.h, строка 22 · function

```
UE::DMX::FDMXAttributeToDefaultPhyiscalProperties::FDefaultPhyicalProperties::FDefaultPhyicalProperties(EDMXGDTFPhysicalUnit InPhysicalUnit,double InPhysicalFrom,double InPhysicalTo)
```

AST · строки 22–26

```
23 Инициализирует — : PhysicalUnit(InPhysicalUnit) , PhysicalFrom(InPhysicalFrom) , PhysicalTo(InPhysicalTo)
26 Пустое тело функции.
```

<a id="sym-869178"></a>

## UE::DMX::FDMXAttributeToDefaultPhyiscalProperties::ResetToDefaultPhysicalProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXAttributeToDefaultPhyiscalProperties.cpp, строка 11 · function

```
void UE::DMX::FDMXAttributeToDefaultPhyiscalProperties::ResetToDefaultPhysicalProperties(FDMXFixtureFunction & InOutFunction)
```

AST · строки 11–24

```
13 Объявляет — const FDefaultPhyicalProperties* AttributeNameToDefaultPhysicalProperitesPtr = AttributeNameToDefaultPhysicalProperitesMap.Find(InOutFunction.Attribute.Name);
14 Если (AttributeNameToDefaultPhysicalProperitesPtr)
16   Если (InOutFunction.GetPhysicalUnit() == AttributeNameToDefaultPhysicalProperitesPtr->PhysicalUnit)
18     Завершает вызов без значения
21   Вызывает InOutFunction.SetPhysicalUnit(AttributeNameToDefaultPhysicalProperitesPtr->PhysicalUnit)
22   Вызывает InOutFunction.SetPhysicalValueRange(AttributeNameToDefaultPhysicalProperitesPtr->PhysicalFrom, AttributeNameToDefaultPhysicalProperitesPtr->PhysicalTo)
```

<a id="sym-869179"></a>

## FDMXRuntimeMainStreamObjectVersion::FDMXRuntimeMainStreamObjectVersion

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeMainStreamObjectVersion.h, строка 59 · function

```
FDMXRuntimeMainStreamObjectVersion::FDMXRuntimeMainStreamObjectVersion()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-869180"></a>

## FDMXRuntimeUtils::ParseGDTFMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 14 · function

```
FDMXOptionalTransform FDMXRuntimeUtils::ParseGDTFMatrix(const FString & String)
```

AST · строки 14–100

```
16 Объявляет — auto GetVectorStringsFromMatrixStringLambda([](const FString& MatrixString) -> TArray<FString> { TArray<FString> Result; int32 SubstringIndex = 0; for (int32 SubStringNumber = 0; SubStringNumber < 4; SubStringNumber++) { SubstringIndex = MatrixString.Find(TEXT("{"), ESearchCase::IgnoreCase, ESearchDir::FromStart, SubstringIndex) + 1; const int32 EndIndex = MatrixString.Find(TEXT("}"), ESearchCase::IgnoreCase, ESearchDir::FromStart, SubstringIndex); const FString SubString = MatrixString.Mid(SubstringIndex, EndIndex - SubstringIndex); if (!SubString.IsEmpty()) { Result.Add(SubString); } } return Result; });
36 Объявляет — auto GetVectorFromVectorStringLambda([](const FString& VectorString) -> FVector { const int32 XIndex = 0; const int32 YIndex = VectorString.Find(TEXT(","), ESearchCase::IgnoreCase, ESearchDir::FromStart, 0) + 1; const int32 ZIndex = VectorString.Find(TEXT(","), ESearchCase::IgnoreCase, ESearchDir::FromStart, YIndex) + 1; const FString XString = "X=" + VectorString.Mid(XIndex, YIndex - XIndex); const FString YString = "Y=" + VectorString.Mid(YIndex, ZIndex - YIndex); const FString ZString = "Z=" + VectorString.Mid(ZIndex, VectorString.Len() - ZIndex); FVector Vector; if (Vector.InitFromString(XString + YString + ZString)) { return Vector; } return FVector::ZeroVector; });
55 Объявляет — FDMXOptionalTransform OptionalResult;
56 Объявляет — const TArray<FString> SubStrings = GetVectorStringsFromMatrixStringLambda(String);
57 Если (SubStrings.Num() != 4)
59   Возвращает OptionalResult
63 Объявляет — const FVector U = GetVectorFromVectorStringLambda(SubStrings[0]) / 10.0;
64 Объявляет — const FVector V = GetVectorFromVectorStringLambda(SubStrings[1]) / 10.0;
65 Объявляет — const FVector W = GetVectorFromVectorStringLambda(SubStrings[2]) / 10.0;
66 Объявляет — const FVector O = GetVectorFromVectorStringLambda(SubStrings[3]) / 10.0;
68 Объявляет — FMatrix Matrix;
69 Записывает в Matrix.M[0][0] значение U.X
70 Записывает в Matrix.M[0][1] значение U.Y
71 Записывает в Matrix.M[0][2] значение U.Z
72 Записывает в Matrix.M[0][3] значение 0.0
74 Записывает в Matrix.M[1][0] значение V.X
75 Записывает в Matrix.M[1][1] значение V.Y
76 Записывает в Matrix.M[1][2] значение V.Z
77 Записывает в Matrix.M[1][3] значение 0.0
79 Записывает в Matrix.M[2][0] значение W.X
80 Записывает в Matrix.M[2][1] значение W.Y
81 Записывает в Matrix.M[2][2] значение W.Z
82 Записывает в Matrix.M[2][3] значение 0.0
84 Записывает в Matrix.M[3][0] значение O.X
85 Записывает в Matrix.M[3][1] значение -O.Y
86 Записывает в Matrix.M[3][2] значение O.Z
87 Записывает в Matrix.M[3][3] значение 1.0
89 Объявляет — FTransform Result(Matrix);
92 Вызывает Result.SetScale3D(Result.GetScale3D() * 10.0)
95 Объявляет — const FQuat InvertUpRotationQuaternion = FQuat(Result.GetRotation().GetAxisY(), PI);
96 Вызывает Result.SetRotation(Result.GetRotation() * InvertUpRotationQuaternion)
98 Записывает в OptionalResult значение Result
99 Возвращает OptionalResult
```

<a id="sym-869181"></a>

## FDMXRuntimeUtils::ParseGDTFMatrix::__anon5e81a6ce0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 17 · function

```
TArray<FString> FDMXRuntimeUtils::ParseGDTFMatrix::__anon5e81a6ce0102(const FString& MatrixString)
```

Лямбда AST · строки 17–34

```
16 Захват лямбды — []
18 Объявляет — TArray<FString> Result;
19 Объявляет — int32 SubstringIndex = 0;
20 Цикл — for (int32 SubStringNumber = 0; SubStringNumber < 4; SubStringNumber++)
22   Записывает в SubstringIndex значение MatrixString.Find(TEXT("{"), ESearchCase::IgnoreCase, ESearchDir::FromStart, SubstringIndex) + 1
23   Объявляет — const int32 EndIndex = MatrixString.Find(TEXT("}"), ESearchCase::IgnoreCase, ESearchDir::FromStart, SubstringIndex);
25   Объявляет — const FString SubString = MatrixString.Mid(SubstringIndex, EndIndex - SubstringIndex);
27   Если (!SubString.IsEmpty())
29     Вызывает Result.Add(SubString)
33 Возвращает Result
```

<a id="sym-869182"></a>

## FDMXRuntimeUtils::ParseGDTFMatrix::__anon5e81a6ce0202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 37 · function

```
FVector FDMXRuntimeUtils::ParseGDTFMatrix::__anon5e81a6ce0202(const FString& VectorString)
```

Лямбда AST · строки 37–53

```
36 Захват лямбды — []
38 Объявляет — const int32 XIndex = 0;
39 Объявляет — const int32 YIndex = VectorString.Find(TEXT(","), ESearchCase::IgnoreCase, ESearchDir::FromStart, 0) + 1;
40 Объявляет — const int32 ZIndex = VectorString.Find(TEXT(","), ESearchCase::IgnoreCase, ESearchDir::FromStart, YIndex) + 1;
42 Объявляет — const FString XString = "X=" + VectorString.Mid(XIndex, YIndex - XIndex);
43 Объявляет — const FString YString = "Y=" + VectorString.Mid(YIndex, ZIndex - YIndex);
44 Объявляет — const FString ZString = "Z=" + VectorString.Mid(ZIndex, VectorString.Len() - ZIndex);
46 Объявляет — FVector Vector;
47 Если (Vector.InitFromString(XString + YString + ZString))
49   Возвращает Vector
52 Возвращает FVector::ZeroVector
```

<a id="sym-869183"></a>

## FDMXRuntimeUtils::ConvertTransformToGDTF4x3MatrixString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 102 · function

```
FString FDMXRuntimeUtils::ConvertTransformToGDTF4x3MatrixString(FTransform Transform)
```

AST · строки 102–145

```
104 Если (!ensureAlwaysMsgf(Transform.IsValid(), TEXT("Got invalid tranform when trying to generate a GDTF Matrix String from it.")))
106   Записывает в Transform значение FTransform::Identity
110 Объявляет — const FQuat InvertUpRotationQuaternion = FQuat(Transform.GetRotation().GetAxisY(), PI);
111 Вызывает Transform.SetRotation(Transform.GetRotation() * InvertUpRotationQuaternion)
113 Объявляет — FMatrix Matrix = Transform.ToMatrixWithScale();
114 Записывает в Matrix.M[3][1] значение -Matrix.M[3][1]
116 Объявляет — FString Result;
117 Объявляет — constexpr int32 FractionalDigits = 6;
119 Обновляет Result операцией += с TEXT("{")
120 Обновляет Result операцией += с FString::SanitizeFloat(Matrix.M[0][0], FractionalDigits) + TEXT(",")
121 Обновляет Result операцией += с FString::SanitizeFloat(Matrix.M[0][1], FractionalDigits) + TEXT(",")
122 Обновляет Result операцией += с FString::SanitizeFloat(Matrix.M[0][2], FractionalDigits)
123 Обновляет Result операцией += с TEXT("}")
125 Обновляет Result операцией += с TEXT("{")
126 Обновляет Result операцией += с FString::SanitizeFloat(Matrix.M[1][0], FractionalDigits) + TEXT(",")
127 Обновляет Result операцией += с FString::SanitizeFloat(Matrix.M[1][1], FractionalDigits) + TEXT(",")
128 Обновляет Result операцией += с FString::SanitizeFloat(Matrix.M[1][2], FractionalDigits)
129 Обновляет Result операцией += с TEXT("}")
131 Обновляет Result операцией += с TEXT("{")
132 Обновляет Result операцией += с FString::SanitizeFloat(Matrix.M[2][0], FractionalDigits) + TEXT(",")
133 Обновляет Result операцией += с FString::SanitizeFloat(Matrix.M[2][1], FractionalDigits) + TEXT(",")
134 Обновляет Result операцией += с FString::SanitizeFloat(Matrix.M[2][2], FractionalDigits)
135 Обновляет Result операцией += с TEXT("}")
138 Обновляет Result операцией += с TEXT("{")
139 Обновляет Result операцией += с FString::SanitizeFloat(Matrix.M[3][0] * 10.0, FractionalDigits) + TEXT(",")
140 Обновляет Result операцией += с FString::SanitizeFloat(Matrix.M[3][1] * 10.0, FractionalDigits) + TEXT(",")
141 Обновляет Result операцией += с FString::SanitizeFloat(Matrix.M[3][2] * 10.0, FractionalDigits)
142 Обновляет Result операцией += с TEXT("}")
144 Возвращает Result
```

<a id="sym-869184"></a>

## FDMXRuntimeUtils::GenerateUniqueNameFromExisting

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 147 · function

```
FString FDMXRuntimeUtils::GenerateUniqueNameFromExisting(const TSet<FString> & InExistingNames,FString InDesiredName,uint8 MinNumDigitsInPostfix,bool bAlwaysGeneratePostfix)
```

AST · строки 147–240

```
149 Если (!bAlwaysGeneratePostfix && !InDesiredName.IsEmpty() && !InExistingNames.Contains(InDesiredName))
151   Возвращает InDesiredName
154 Если (!ensureAlwaysMsgf(!InDesiredName.IsEmpty(), TEXT("Empty name provided when generating unique name from exsiting. Using 'New'.")))
156   Записывает в InDesiredName значение TEXT("New")
160 Если (Algo::Find(InExistingNames, InDesiredName) == nullptr)
162   Возвращает InDesiredName
166 Объявляет — FName UniqueName = [&InDesiredName]() { int32 Len = InDesiredName.Len(); while (Len > 0 && FChar::IsDigit(InDesiredName[Len - 1])) { --Len; } int32 Number; if (!LexTryParseString(Number, *InDesiredName.RightChop(Len))) { return FName(*InDesiredName.Left(Len)); } if (Len > 0 && InDesiredName[Len - 1] == TCHAR('_')) { --Len; } return FName(*InDesiredName.Left(Len), Number++); }();
188 Объявляет — const auto IsUniqueLambda = [MinNumDigitsInPostfix](TArray<FString> Others, const FName& InName) { const FString NameString = InName.ToString(); const FString& PlainNameString = InName.GetPlainNameString(); const int32 Number = InName.GetNumber(); const FString PossibleNameString = FString::Printf(TEXT("%s_%0*d"), *PlainNameString, MinNumDigitsInPostfix, Number); for (const FString& Other : Others) { if (NameString == Other || PossibleNameString == Other) { return false; } } return true; };
209 Объявляет — TArray<FString> ExistingNames;
210 Вызывает Algo::TransformIf(InExistingNames, ExistingNames, [UniqueNameString = UniqueName.GetPlainNameString()](const FString& ExistingName) { return ExistingName.StartsWith(UniqueNameString); }, [](const FString& ExistingName) { return ExistingName; })
221 Вызывает Algo::Sort(ExistingNames, [](const FString& NameA, const FString& NameB) { return NameA > NameB; })
226 Цикл с условием — while (!IsUniqueLambda(ExistingNames, UniqueName))
228   Вызывает UniqueName.SetNumber(UniqueName.GetNumber() + 1)
231 Объявляет — const int32 UniqueNumber = UniqueName.GetNumber();
232 Если (UniqueNumber == 0)
234   Возвращает UniqueName.ToString()
236 Иначе
238   Возвращает FString::Printf(TEXT("%s_%0*d"), *UniqueName.GetPlainNameString(), MinNumDigitsInPostfix, UniqueName.GetNumber())
```

<a id="sym-869185"></a>

## FDMXRuntimeUtils::GenerateUniqueNameFromExisting::__anon5e81a6ce0302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 167 · function

```
FDMXRuntimeUtils::GenerateUniqueNameFromExisting::__anon5e81a6ce0302()
```

Лямбда AST · строки 167–186

```
166 Захват лямбды — [&InDesiredName]
168 Объявляет — int32 Len = InDesiredName.Len();
169 Цикл с условием — while (Len > 0 && FChar::IsDigit(InDesiredName[Len - 1]))
171   Операция — --Len
174 Объявляет — int32 Number;
175 Если (!LexTryParseString(Number, *InDesiredName.RightChop(Len)))
177   Возвращает FName(*InDesiredName.Left(Len))
180 Если (Len > 0 && InDesiredName[Len - 1] == TCHAR('_'))
182   Операция — --Len
185 Возвращает FName(*InDesiredName.Left(Len), Number++)
```

<a id="sym-869186"></a>

## FDMXRuntimeUtils::GenerateUniqueNameFromExisting::__anon5e81a6ce0402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 189 · function

```
FDMXRuntimeUtils::GenerateUniqueNameFromExisting::__anon5e81a6ce0402(TArray<FString> Others, const FName& InName)
```

Лямбда AST · строки 189–206

```
188 Захват лямбды — [MinNumDigitsInPostfix]
190 Объявляет — const FString NameString = InName.ToString();
192 Объявляет — const FString& PlainNameString = InName.GetPlainNameString();
193 Объявляет — const int32 Number = InName.GetNumber();
194 Объявляет — const FString PossibleNameString = FString::Printf(TEXT("%s_%0*d"), *PlainNameString, MinNumDigitsInPostfix, Number);
196 Перебор — for (const FString& Other : Others)
198   Если (NameString == Other || PossibleNameString == Other)
201     Возвращает false
205 Возвращает true
```

<a id="sym-869187"></a>

## FDMXRuntimeUtils::GenerateUniqueNameFromExisting::__anon5e81a6ce0502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 212 · function

```
FDMXRuntimeUtils::GenerateUniqueNameFromExisting::__anon5e81a6ce0502(const FString& ExistingName)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [UniqueNameString = UniqueName.GetPlainNameString()]
213 Возвращает ExistingName.StartsWith(UniqueNameString)
```

<a id="sym-869188"></a>

## FDMXRuntimeUtils::GenerateUniqueNameFromExisting::__anon5e81a6ce0602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 216 · function

```
FDMXRuntimeUtils::GenerateUniqueNameFromExisting::__anon5e81a6ce0602(const FString& ExistingName)
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — []
217 Возвращает ExistingName
```

<a id="sym-869189"></a>

## FDMXRuntimeUtils::GenerateUniqueNameFromExisting::__anon5e81a6ce0702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 222 · function

```
FDMXRuntimeUtils::GenerateUniqueNameFromExisting::__anon5e81a6ce0702(const FString& NameA, const FString& NameB)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — []
223 Возвращает NameA > NameB
```

<a id="sym-869190"></a>

## FDMXRuntimeUtils::FindUniqueEntityName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 242 · function

```
FString FDMXRuntimeUtils::FindUniqueEntityName(const UDMXLibrary * InLibrary,TSubclassOf<UDMXEntity> InEntityClass,const FString & InBaseName)
```

AST · строки 242–264

```
244 Вызывает check(InLibrary)
247 Объявляет — TSet<FString> EntityNames;
248 Вызывает InLibrary->ForEachEntityOfType(InEntityClass, [&EntityNames](UDMXEntity* Entity) { EntityNames.Add(Entity->GetDisplayName()); })
253 Объявляет — FString BaseName = InBaseName;
256 Если (BaseName.IsEmpty())
258   Записывает в BaseName значение *InEntityClass->GetName()
261 Объявляет — constexpr uint8 MinNumDigitsInPostfix = 3;
262 Объявляет — constexpr bool bAlwaysGeneratePostfix = true;
263 Возвращает FDMXRuntimeUtils::GenerateUniqueNameFromExisting(EntityNames, BaseName, MinNumDigitsInPostfix, bAlwaysGeneratePostfix)
```

<a id="sym-869191"></a>

## FDMXRuntimeUtils::FindUniqueEntityName::__anon5e81a6ce0802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 249 · function

```
FDMXRuntimeUtils::FindUniqueEntityName::__anon5e81a6ce0802(UDMXEntity* Entity)
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [&EntityNames]
250 Вызывает EntityNames.Add(Entity->GetDisplayName())
```

<a id="sym-869192"></a>

## FDMXRuntimeUtils::GetNameAndIndexFromString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 266 · function

```
bool FDMXRuntimeUtils::GetNameAndIndexFromString(const FString & InString,FString & OutName,int32 & OutIndex)
```

AST · строки 266–307

```
268 Записывает в OutName значение InString.TrimEnd()
271 Объявляет — int32 DigitIndex = OutName.Len();
272 Цикл с условием — while (DigitIndex > 0 && OutName[DigitIndex - 1] >= '0' && OutName[DigitIndex - 1] <= '9')
274   Операция — --DigitIndex
277 Объявляет — bool bHadIndex = false;
278 Если (DigitIndex < OutName.Len() && DigitIndex > -1)
280   Записывает в OutIndex значение FCString::Atoi(*OutName.RightChop(DigitIndex))
281   Вызывает OutName.LeftInline(DigitIndex)
282   Записывает в bHadIndex значение true
284 Иначе
286   Записывает в OutIndex значение 0
290 Вызывает OutName.TrimEndInline()
291 Записывает в DigitIndex значение OutName.Len()
293 Цикл с условием — while (DigitIndex > 0 && (OutName[DigitIndex - 1] == '_' || OutName[DigitIndex - 1] == '.' || OutName[DigitIndex - 1] == '-'))
298   Операция — --DigitIndex
301 Если (DigitIndex < OutName.Len() && DigitIndex > -1)
303   Вызывает OutName.LeftInline(DigitIndex)
306 Возвращает bHadIndex
```

<a id="sym-869193"></a>

## FDMXRuntimeUtils::MapToUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 309 · function

```
TMap<int32,TArray<UDMXEntityFixturePatch * >> FDMXRuntimeUtils::MapToUniverses(const TArray<UDMXEntityFixturePatch * > & AllPatches)
```

AST · строки 309–318

```
311 Объявляет — TMap<int32, TArray<UDMXEntityFixturePatch*>> Result;
312 Перебор — for (UDMXEntityFixturePatch* Patch : AllPatches)
314   Объявляет — TArray<UDMXEntityFixturePatch*>& UniverseGroup = Result.FindOrAdd(Patch->GetUniverseID());
315   Вызывает UniverseGroup.Add(Patch)
317 Возвращает Result
```

<a id="sym-869194"></a>

## FDMXRuntimeUtils::GenerateUniqueNameForImportFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXRuntimeUtils.cpp, строка 320 · function

```
FString FDMXRuntimeUtils::GenerateUniqueNameForImportFunction(TMap<FString,uint32> & OutPotentialFunctionNamesAndCount,const FString & InBaseName)
```

AST · строки 320–367

```
322 Если (!InBaseName.IsEmpty() && !OutPotentialFunctionNamesAndCount.Contains(InBaseName))
324   Возвращает InBaseName
327 Объявляет — FString BaseName;
329 Объявляет — int32 Index = 0;
330 Если (InBaseName.IsEmpty())
332   Записывает в BaseName значение TEXT("Default name")
334 Иначе
337   Вызывает FDMXRuntimeUtils::GetNameAndIndexFromString(InBaseName, BaseName, Index)
340 Объявляет — FString FinalName = BaseName;
343 Если (uint32* CountPointer = OutPotentialFunctionNamesAndCount.Find(InBaseName))
346   Объявляет — int32 CountLength = *CountPointer > 0 ? (int32)FGenericPlatformMath::LogX(10.0f, *CountPointer) + 2 : 2;
349   Если (CountLength + BaseName.Len() >= NAME_SIZE)
351     Записывает в BaseName значение BaseName.Left(NAME_SIZE - CountLength - 1)
354   Если (*CountPointer > 0)
356     Записывает в FinalName значение FString::Printf(TEXT("%s_%d"), *BaseName, *CountPointer)
358   Иначе
360     Записывает в FinalName значение FString::Printf(TEXT("%s"), *BaseName)
363   Записывает в *CountPointer значение *CountPointer + 1
366 Возвращает FinalName
```

<a id="sym-869195"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 35 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(DMXSubsystemLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-869196"></a>

## UDMXSubsystem::ClearDMXBuffers

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 37 · function

```
void UDMXSubsystem::ClearDMXBuffers()
```

AST · строки 37–57

```
40 Вызывает FDMXPortManager::Get().ClearBuffers()
43 Объявляет — UDMXSubsystem* Subsystem = UDMXSubsystem::GetDMXSubsystem_Callable();
44 Если (Subsystem && Subsystem->IsValidLowLevel())
46   Объявляет — TArray<TSoftObjectPtr<UDMXLibrary>> DMXLibraries = Subsystem->GetDMXLibraries();
47   Перебор — for (const TSoftObjectPtr<UDMXLibrary>& Library : DMXLibraries)
49     Если (Library.IsValid())
51       Вызывает Library.Get()->ForEachEntityOfType<UDMXEntityFixturePatch>([](UDMXEntityFixturePatch* Patch) { Patch->RebuildCache(); })
```

<a id="sym-869197"></a>

## UDMXSubsystem::ClearDMXBuffers::__anon034be2680102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 51 · function

```
UDMXSubsystem::ClearDMXBuffers::__anon034be2680102(UDMXEntityFixturePatch* Patch)
```

Лямбда AST · строки 51–53

```
51 Захват лямбды — []
52 Вызывает Patch->RebuildCache()
```

<a id="sym-869198"></a>

## UDMXSubsystem::SendDMX

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 59 · function

```
void UDMXSubsystem::SendDMX(UDMXEntityFixturePatch * FixturePatch,TMap<FDMXAttributeName,int32> AttributeMap,EDMXSendResult & OutResult)
```

AST · строки 59–66

```
61 Записывает в OutResult значение EDMXSendResult::Success
62 Если (FixturePatch)
64   Вызывает FixturePatch->SendDMX(AttributeMap)
```

<a id="sym-869199"></a>

## UDMXSubsystem::SendDMXRaw

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 68 · function

```
void UDMXSubsystem::SendDMXRaw(FDMXProtocolName SelectedProtocol,int32 RemoteUniverse,TMap<int32,uint8> ChannelToValueMap,EDMXSendResult & OutResult)
```

AST с фрагментами · строки 68–85

```
72 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : FDMXPortManager::Get().GetOutputPorts())
74   Объявляет — const IDMXProtocolPtr& Protocol = OutputPort->GetProtocol();
75   Если (Protocol.IsValid() && Protocol->GetProtocolName() == SelectedProtocol)
78     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OutputPort->SendDMXToRemoteUniverse(ChannelToValueMap, RemoteUniverse);
80     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
84 Записывает в OutResult значение EDMXSendResult::Success
```

<a id="sym-869200"></a>

## UDMXSubsystem::SendDMXToOutputPort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 87 · function

```
void UDMXSubsystem::SendDMXToOutputPort(FDMXOutputPortReference OutputPortReference,TMap<int32,uint8> ChannelToValueMap,int32 LocalUniverse)
```

AST · строки 87–103

```
89 Объявляет — const FGuid& PortGuid = OutputPortReference.GetPortGuid();
90 Объявляет — const FDMXOutputPortSharedRef* OutputPortPtr = FDMXPortManager::Get().GetOutputPorts().FindByPredicate([PortGuid](const FDMXOutputPortSharedRef& OutputPort) { return OutputPort->GetPortGuid() == PortGuid; });
94 Если (OutputPortPtr)
96   Вызывает UE_DMX_SCOPED_TRACE_SENDDMX("DMXSubsystem::SendDMXToOutputPort")
97   Вызывает (*OutputPortPtr)->SendDMX(LocalUniverse, ChannelToValueMap)
99 Иначе
101   Вызывает UE_LOGF(DMXSubsystemLog, Error, "Unexpected: Cannot find DMX Port, failed sending DMX with node Send DMX To Outputport.")
```

<a id="sym-869201"></a>

## UDMXSubsystem::SendDMXToOutputPort::__anon034be2680202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 90 · function

```
UDMXSubsystem::SendDMXToOutputPort::__anon034be2680202(const FDMXOutputPortSharedRef& OutputPort)
```

Лямбда AST · строки 90–92

```
90 Захват лямбды — [PortGuid]
91 Возвращает OutputPort->GetPortGuid() == PortGuid
```

<a id="sym-869202"></a>

## UDMXSubsystem::GetRawBuffer

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 105 · function

```
void UDMXSubsystem::GetRawBuffer(FDMXProtocolName SelectedProtocol,int32 RemoteUniverse,TArray<uint8> & DMXBuffer)
```

AST с фрагментами · строки 105–144

```
108 Объявляет — TMap<int32, uint8> ChannelToValueMap;
110 Перебор — for (const FDMXInputPortSharedRef& InputPort : FDMXPortManager::Get().GetInputPorts())
112   Объявляет — const IDMXProtocolPtr& Protocol = InputPort->GetProtocol();
113   Если (Protocol.IsValid() && Protocol->GetProtocolName() == SelectedProtocol)
115     Объявляет — FDMXSignalSharedPtr Signal;
118     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (InputPort->GameThreadGetDMXSignalFromRemoteUniverse(Signal, RemoteUniverse))
121     Записывает в DMXBuffer значение Signal->ChannelData
123     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
127 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : FDMXPortManager::Get().GetOutputPorts())
129   Объявляет — const IDMXProtocolPtr& Protocol = OutputPort->GetProtocol();
130   Если (Protocol.IsValid() && Protocol->GetProtocolName() == SelectedProtocol)
132     Объявляет — FDMXSignalSharedPtr Signal;
135     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS constexpr bool bWhenLoopbackIsDisabled = false;
137     Если (OutputPort->GameThreadGetDMXSignalFromRemoteUniverse(Signal, RemoteUniverse, bWhenLoopbackIsDisabled))
139       Записывает в DMXBuffer значение Signal->ChannelData
141     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-869203"></a>

## UDMXSubsystem::GetDMXDataFromInputPort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 146 · function

```
void UDMXSubsystem::GetDMXDataFromInputPort(FDMXInputPortReference InputPortReference,TArray<uint8> & DMXData,int32 LocalUniverse)
```

AST · строки 146–167

```
148 Объявляет — const FGuid& PortGuid = InputPortReference.GetPortGuid();
149 Объявляет — const FDMXInputPortSharedRef* InputPortPtr = FDMXPortManager::Get().GetInputPorts().FindByPredicate([PortGuid](const FDMXInputPortSharedRef& InputPort) { return InputPort->GetPortGuid() == PortGuid; });
153 Если (InputPortPtr)
155   Объявляет — const FDMXInputPortSharedRef& InputPort = *InputPortPtr;
157   Объявляет — FDMXSignalSharedPtr Signal;
158   Если (InputPort->GameThreadGetDMXSignal(LocalUniverse, Signal))
160     Записывает в DMXData значение Signal->ChannelData
163 Иначе
165   Вызывает UE_LOGF(DMXSubsystemLog, Error, "Unexpected: Cannot find DMX Port, failed reading DMX in node 'Get DMX Data from Input Port'.")
```

<a id="sym-869204"></a>

## UDMXSubsystem::GetDMXDataFromInputPort::__anon034be2680302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 149 · function

```
UDMXSubsystem::GetDMXDataFromInputPort::__anon034be2680302(const FDMXInputPortSharedRef& InputPort)
```

Лямбда AST · строки 149–151

```
149 Захват лямбды — [PortGuid]
150 Возвращает InputPort->GetPortGuid() == PortGuid
```

<a id="sym-869205"></a>

## UDMXSubsystem::GetDMXDataFromOutputPort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 169 · function

```
void UDMXSubsystem::GetDMXDataFromOutputPort(FDMXOutputPortReference OutputPortReference,TArray<uint8> & DMXData,int32 LocalUniverse)
```

AST · строки 169–191

```
171 Объявляет — const FGuid& PortGuid = OutputPortReference.GetPortGuid();
172 Объявляет — const FDMXOutputPortSharedRef* OutputPortPtr = FDMXPortManager::Get().GetOutputPorts().FindByPredicate([PortGuid](const FDMXOutputPortSharedRef& OutputPort) { return OutputPort->GetPortGuid() == PortGuid; });
176 Если (OutputPortPtr)
178   Объявляет — const FDMXOutputPortSharedRef& OutputPort = *OutputPortPtr;
180   Объявляет — FDMXSignalSharedPtr Signal;
181   Объявляет — constexpr bool bWhenLoopbackIsDisabled = false;
182   Если (OutputPort->GameThreadGetDMXSignal(LocalUniverse, Signal, bWhenLoopbackIsDisabled))
184     Записывает в DMXData значение Signal->ChannelData
187 Иначе
189   Вызывает UE_LOGF(DMXSubsystemLog, Error, "Unexpected: Cannot find DMX Port, failed reading DMX in node 'Get DMX Data from Input Port'.")
```

<a id="sym-869206"></a>

## UDMXSubsystem::GetDMXDataFromOutputPort::__anon034be2680402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 172 · function

```
UDMXSubsystem::GetDMXDataFromOutputPort::__anon034be2680402(const FDMXOutputPortSharedRef& OutputPort)
```

Лямбда AST · строки 172–174

```
172 Захват лямбды — [PortGuid]
173 Возвращает OutputPort->GetPortGuid() == PortGuid
```

<a id="sym-869207"></a>

## UDMXSubsystem::SetMatrixCellValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 193 · function

```
bool UDMXSubsystem::SetMatrixCellValue(UDMXEntityFixturePatch * FixturePatch,FIntPoint Cell,FDMXAttributeName Attribute,int32 Value)
```

AST · строки 193–201

```
195 Если (FixturePatch)
197   Возвращает FixturePatch->SendMatrixCellValue(Cell, Attribute, Value)
200 Возвращает false
```

<a id="sym-869208"></a>

## UDMXSubsystem::GetMatrixCellValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 203 · function

```
bool UDMXSubsystem::GetMatrixCellValue(UDMXEntityFixturePatch * FixturePatch,FIntPoint Cells,TMap<FDMXAttributeName,int32> & AttributeValueMap)
```

AST · строки 203–211

```
205 Если (FixturePatch)
207   Возвращает FixturePatch->GetMatrixCellValues(Cells, AttributeValueMap)
210 Возвращает false
```

<a id="sym-869209"></a>

## UDMXSubsystem::GetMatrixCellChannelsRelative

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 213 · function

```
bool UDMXSubsystem::GetMatrixCellChannelsRelative(UDMXEntityFixturePatch * FixturePatch,FIntPoint CellCoordinates,TMap<FDMXAttributeName,int32> & AttributeChannelMap)
```

AST · строки 213–221

```
215 Если (FixturePatch)
217   Возвращает FixturePatch->GetMatrixCellChannelsRelative(CellCoordinates, AttributeChannelMap)
220 Возвращает false
```

<a id="sym-869210"></a>

## UDMXSubsystem::GetMatrixCellChannelsAbsolute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 223 · function

```
bool UDMXSubsystem::GetMatrixCellChannelsAbsolute(UDMXEntityFixturePatch * FixturePatch,FIntPoint CellCoordinate,TMap<FDMXAttributeName,int32> & AttributeChannelMap)
```

AST · строки 223–231

```
225 Если (FixturePatch)
227   Возвращает FixturePatch->GetMatrixCellChannelsAbsolute(CellCoordinate, AttributeChannelMap)
230 Возвращает false
```

<a id="sym-869211"></a>

## UDMXSubsystem::GetMatrixProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 233 · function

```
bool UDMXSubsystem::GetMatrixProperties(UDMXEntityFixturePatch * FixturePatch,FDMXFixtureMatrix & MatrixProperties)
```

AST · строки 233–241

```
235 Если (FixturePatch)
237   Возвращает FixturePatch->GetMatrixProperties(MatrixProperties)
240 Возвращает false
```

<a id="sym-869212"></a>

## UDMXSubsystem::GetCellAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 243 · function

```
bool UDMXSubsystem::GetCellAttributes(UDMXEntityFixturePatch * FixturePatch,TArray<FDMXAttributeName> & CellAttributeNames)
```

AST · строки 243–251

```
245 Если (FixturePatch)
247   Возвращает FixturePatch->GetCellAttributes(CellAttributeNames)
250 Возвращает false
```

<a id="sym-869213"></a>

## UDMXSubsystem::GetMatrixCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 253 · function

```
bool UDMXSubsystem::GetMatrixCell(UDMXEntityFixturePatch * FixturePatch,FIntPoint Coordinate,FDMXCell & OutCell)
```

AST · строки 253–261

```
255 Если (FixturePatch)
257   Возвращает FixturePatch->GetMatrixCell(Coordinate, OutCell)
260 Возвращает false
```

<a id="sym-869214"></a>

## UDMXSubsystem::GetAllMatrixCells

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 263 · function

```
bool UDMXSubsystem::GetAllMatrixCells(UDMXEntityFixturePatch * FixturePatch,TArray<FDMXCell> & Cells)
```

AST · строки 263–271

```
265 Если (FixturePatch)
267   Возвращает FixturePatch->GetAllMatrixCells(Cells)
270 Возвращает false
```

<a id="sym-869215"></a>

## UDMXSubsystem::PixelMappingDistributionSort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 273 · function

```
void UDMXSubsystem::PixelMappingDistributionSort(EDMXPixelMappingDistribution InDistribution,int32 InNumXPanels,int32 InNumYPanels,const TArray<int32> & InUnorderedList,TArray<int32> & OutSortedList)
```

Передаёт управление FDMXRuntimeUtils::PixelMappingDistributionSort с аргументами InDistribution, InNumXPanels, InNumYPanels, InUnorderedList, OutSortedList. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает FDMXRuntimeUtils::PixelMappingDistributionSort(InDistribution, InNumXPanels, InNumYPanels, InUnorderedList, OutSortedList)
```

<a id="sym-869216"></a>

## UDMXSubsystem::GetAllFixturesOfType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 278 · function

```
void UDMXSubsystem::GetAllFixturesOfType(const FDMXEntityFixtureTypeRef & FixtureType,TArray<UDMXEntityFixturePatch * > & OutResult)
```

AST · строки 278–292

```
280 Вызывает OutResult.Reset()
282 Если (const UDMXEntityFixtureType* FixtureTypeObj = FixtureType.GetFixtureType())
284   Вызывает FixtureTypeObj->GetParentLibrary()->ForEachEntityOfType<UDMXEntityFixturePatch>([&](UDMXEntityFixturePatch* Fixture) { if (Fixture->GetFixtureType() == FixtureTypeObj) { OutResult.Add(Fixture); } })
```

<a id="sym-869217"></a>

## UDMXSubsystem::GetAllFixturesOfType::__anon034be2680502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 285 · function

```
UDMXSubsystem::GetAllFixturesOfType::__anon034be2680502(UDMXEntityFixturePatch* Fixture)
```

Лямбда AST · строки 285–290

```
284 Захват лямбды — [&]
286 Если (Fixture->GetFixtureType() == FixtureTypeObj)
288   Вызывает OutResult.Add(Fixture)
```

<a id="sym-869218"></a>

## UDMXSubsystem::GetAllFixturesOfCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 294 · function

```
void UDMXSubsystem::GetAllFixturesOfCategory(const UDMXLibrary * DMXLibrary,FDMXFixtureCategory Category,TArray<UDMXEntityFixturePatch * > & OutResult)
```

AST · строки 294–308

```
296 Вызывает OutResult.Reset()
298 Если (DMXLibrary != nullptr)
300   Вызывает DMXLibrary->ForEachEntityOfType<UDMXEntityFixturePatch>([&](UDMXEntityFixturePatch* FixturePatch) { if (FixturePatch->GetFixtureType() && FixturePatch->GetFixtureType()->DMXCategory == Category) { OutResult.Add(FixturePatch); } })
```

<a id="sym-869219"></a>

## UDMXSubsystem::GetAllFixturesOfCategory::__anon034be2680602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 301 · function

```
UDMXSubsystem::GetAllFixturesOfCategory::__anon034be2680602(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 301–306

```
300 Захват лямбды — [&]
302 Если (FixturePatch->GetFixtureType() && FixturePatch->GetFixtureType()->DMXCategory == Category)
304   Вызывает OutResult.Add(FixturePatch)
```

<a id="sym-869220"></a>

## UDMXSubsystem::GetAllFixturesInUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 310 · function

```
void UDMXSubsystem::GetAllFixturesInUniverse(const UDMXLibrary * DMXLibrary,int32 UniverseId,TArray<UDMXEntityFixturePatch * > & OutResult)
```

AST · строки 310–324

```
312 Вызывает OutResult.Reset()
314 Если (DMXLibrary != nullptr)
316   Вызывает DMXLibrary->ForEachEntityOfType<UDMXEntityFixturePatch>([&](UDMXEntityFixturePatch* Fixture) { if (Fixture->GetUniverseID() == UniverseId) { OutResult.Add(Fixture); } })
```

<a id="sym-869221"></a>

## UDMXSubsystem::GetAllFixturesInUniverse::__anon034be2680702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 317 · function

```
UDMXSubsystem::GetAllFixturesInUniverse::__anon034be2680702(UDMXEntityFixturePatch* Fixture)
```

Лямбда AST · строки 317–322

```
316 Захват лямбды — [&]
318 Если (Fixture->GetUniverseID() == UniverseId)
320   Вызывает OutResult.Add(Fixture)
```

<a id="sym-869222"></a>

## UDMXSubsystem::GetFixtureAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 326 · function

```
void UDMXSubsystem::GetFixtureAttributes(const UDMXEntityFixturePatch * InFixturePatch,const TArray<uint8> & DMXBuffer,TMap<FDMXAttributeName,int32> & OutResult)
```

AST · строки 326–364

```
328 Вызывает OutResult.Reset()
330 Если (InFixturePatch != nullptr)
332   Если (const UDMXEntityFixtureType* FixtureType = InFixturePatch->GetFixtureType())
334     Объявляет — const int32 StartingAddress = InFixturePatch->GetStartingChannel() - 1;
336     Объявляет — const FDMXFixtureMode* ActiveModePtr = InFixturePatch->GetActiveMode();
337     Если (ActiveModePtr)
339       Перебор — for (const FDMXFixtureFunction& Function : ActiveModePtr->Functions)
341         Если (Function.GetLastChannel() <= InFixturePatch->GetChannelSpan())
344           Выходит из ближайшего цикла или switch — break;
347         Объявляет — const int32 ChannelIndex = Function.Channel - 1 + StartingAddress;
348         Если (ChannelIndex >= DMXBuffer.Num())
350           Переходит к следующей итерации — continue;
352         Объявляет — const uint32 ChannelVal = UDMXEntityFixtureType::BytesToFunctionValue(Function, DMXBuffer.GetData() + ChannelIndex);
354         Вызывает OutResult.Add(Function.Attribute, ChannelVal)
357     Иначе
359       Вызывает UE_LOGF(DMXSubsystemLog, Error, "Tried to use Fixture Patch %ls, but its Fixture Type has no Modes set up.", *InFixturePatch->Name)
360       Завершает вызов без значения
```

<a id="sym-869223"></a>

## UDMXSubsystem::GetFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 366 · function

```
UDMXEntityFixtureType * UDMXSubsystem::GetFixtureType(FDMXEntityFixtureTypeRef InFixtureType)
```

Возвращает результат InFixtureType.GetFixtureType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает InFixtureType.GetFixtureType()
```

<a id="sym-869224"></a>

## UDMXSubsystem::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 371 · function

```
UDMXEntityFixturePatch * UDMXSubsystem::GetFixturePatch(FDMXEntityFixturePatchRef InFixturePatch)
```

Возвращает результат InFixturePatch.GetFixturePatch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает InFixturePatch.GetFixturePatch()
```

<a id="sym-869225"></a>

## UDMXSubsystem::GetFunctionsMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 376 · function

```
bool UDMXSubsystem::GetFunctionsMap(UDMXEntityFixturePatch * InFixturePatch,TMap<FDMXAttributeName,int32> & OutAttributesMap)
```

AST · строки 376–385

```
378 Если (InFixturePatch)
380   Вызывает InFixturePatch->GetAttributeValues(OutAttributesMap)
381   Возвращает true
384 Возвращает false
```

<a id="sym-869226"></a>

## UDMXSubsystem::GetFunctionsMapForPatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 387 · function

```
bool UDMXSubsystem::GetFunctionsMapForPatch(UDMXEntityFixturePatch * InFixturePatch,TMap<FDMXAttributeName,int32> & OutAttributesMap)
```

Возвращает результат GetFunctionsMap с аргументами InFixturePatch, OutAttributesMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–391

```
390 Возвращает GetFunctionsMap(InFixturePatch, OutAttributesMap)
```

<a id="sym-869227"></a>

## UDMXSubsystem::GetFunctionsValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 393 · function

```
int32 UDMXSubsystem::GetFunctionsValue(const FName FunctionAttributeName,const TMap<FDMXAttributeName,int32> & InAttributesMap)
```

AST · строки 393–408

```
395 Перебор — for (const TPair<FDMXAttributeName, int32>& kvp : InAttributesMap)
397   Если (kvp.Key.Name.IsEqual(FunctionAttributeName))
399     Объявляет — const int32* Result = InAttributesMap.Find(kvp.Key);
400     Если (Result != nullptr)
402       Возвращает *Result
407 Возвращает 0
```

<a id="sym-869228"></a>

## UDMXSubsystem::PatchIsOfSelectedType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 410 · function

```
bool UDMXSubsystem::PatchIsOfSelectedType(UDMXEntityFixturePatch * InFixturePatch,FString RefTypeValue)
```

AST · строки 410–431

```
412 Объявляет — FDMXEntityFixtureTypeRef FixtureTypeRef;
414 Вызывает FDMXEntityReference::StaticStruct() ->ImportText(*RefTypeValue, &FixtureTypeRef, nullptr, EPropertyPortFlags::PPF_None, GLog, FDMXEntityReference::StaticStruct()->GetName())
417 Если (FixtureTypeRef.DMXLibrary != nullptr)
419   Объявляет — UDMXEntityFixtureType* FixtureType = FixtureTypeRef.GetFixtureType();
421   Объявляет — TArray<UDMXEntityFixturePatch*> AllPatchesOfType;
422   Вызывает GetAllFixturesOfType(FixtureType, AllPatchesOfType)
424   Если (AllPatchesOfType.Contains(InFixturePatch))
426     Возвращает true
430 Возвращает false
```

<a id="sym-869229"></a>

## UDMXSubsystem::GetAttributeLabel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 433 · function

```
FName UDMXSubsystem::GetAttributeLabel(FDMXAttributeName AttributeName)
```

AST · строки 433–436

```
435 Возвращает AttributeName.Name
```

<a id="sym-869230"></a>

## UDMXSubsystem::GetDMXSubsystem_Pure

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 438 · function

```
UDMXSubsystem * UDMXSubsystem::GetDMXSubsystem_Pure()
```

AST · строки 438–442

```
440 Вызывает check(GEngine)
441 Возвращает GEngine->GetEngineSubsystem<UDMXSubsystem>()
```

<a id="sym-869231"></a>

## UDMXSubsystem::GetDMXSubsystem_Callable

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 444 · function

```
UDMXSubsystem * UDMXSubsystem::GetDMXSubsystem_Callable()
```

Возвращает результат UDMXSubsystem::GetDMXSubsystem_Pure без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает UDMXSubsystem::GetDMXSubsystem_Pure()
```

<a id="sym-869232"></a>

## UDMXSubsystem::GetAllFixturesWithTag

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 449 · function

```
TArray<UDMXEntityFixturePatch * > UDMXSubsystem::GetAllFixturesWithTag(const UDMXLibrary * DMXLibrary,FName CustomTag)
```

AST · строки 449–465

```
451 Объявляет — TArray<UDMXEntityFixturePatch*> FoundPatches;
453 Если (DMXLibrary != nullptr)
455   Вызывает DMXLibrary->ForEachEntityOfType<UDMXEntityFixturePatch>([&](UDMXEntityFixturePatch* Patch) { if (Patch->GetCustomTags().Contains(CustomTag)) { FoundPatches.Add(Patch); } })
464 Возвращает FoundPatches
```

<a id="sym-869233"></a>

## UDMXSubsystem::GetAllFixturesWithTag::__anon034be2680802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 456 · function

```
UDMXSubsystem::GetAllFixturesWithTag::__anon034be2680802(UDMXEntityFixturePatch* Patch)
```

Лямбда AST · строки 456–461

```
455 Захват лямбды — [&]
457 Если (Patch->GetCustomTags().Contains(CustomTag))
459   Вызывает FoundPatches.Add(Patch)
```

<a id="sym-869234"></a>

## UDMXSubsystem::GetAllFixturesInLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 467 · function

```
TArray<UDMXEntityFixturePatch * > UDMXSubsystem::GetAllFixturesInLibrary(const UDMXLibrary * DMXLibrary)
```

AST · строки 467–497

```
469 Объявляет — TArray<UDMXEntityFixturePatch*> FoundPatches;
471 Если (DMXLibrary != nullptr)
473   Вызывает DMXLibrary->ForEachEntityOfType<UDMXEntityFixturePatch>([&](UDMXEntityFixturePatch* Patch) { FoundPatches.Add(Patch); })
480 Вызывает FoundPatches.Sort([](const UDMXEntityFixturePatch& FixturePatchA, const UDMXEntityFixturePatch& FixturePatchB) { if (FixturePatchA.GetUniverseID() < FixturePatchB.GetUniverseID()) { return true; } bool bSameUniverse = FixturePatchA.GetUniverseID() == FixturePatchB.GetUniverseID(); if (bSameUniverse) { return FixturePatchA.GetStartingChannel() <= FixturePatchB.GetStartingChannel(); } return false; })
496 Возвращает FoundPatches
```

<a id="sym-869235"></a>

## UDMXSubsystem::GetAllFixturesInLibrary::__anon034be2680902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 474 · function

```
UDMXSubsystem::GetAllFixturesInLibrary::__anon034be2680902(UDMXEntityFixturePatch* Patch)
```

Лямбда AST · строки 474–476

```
473 Захват лямбды — [&]
475 Вызывает FoundPatches.Add(Patch)
```

<a id="sym-869236"></a>

## UDMXSubsystem::GetAllFixturesInLibrary::__anon034be2680a02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 480 · function

```
UDMXSubsystem::GetAllFixturesInLibrary::__anon034be2680a02(const UDMXEntityFixturePatch& FixturePatchA, const UDMXEntityFixturePatch& FixturePatchB)
```

Лямбда AST · строки 480–494

```
480 Захват лямбды — []
482 Если (FixturePatchA.GetUniverseID() < FixturePatchB.GetUniverseID())
484   Возвращает true
487 Объявляет — bool bSameUniverse = FixturePatchA.GetUniverseID() == FixturePatchB.GetUniverseID();
488 Если (bSameUniverse)
490   Возвращает FixturePatchA.GetStartingChannel() <= FixturePatchB.GetStartingChannel()
493 Возвращает false
```

<a id="sym-869237"></a>

## GetDMXEntityByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 500 · function

```
TEntityType * GetDMXEntityByName(const UDMXLibrary * DMXLibrary,const FString & Name)
```

AST · строки 500–519

```
502 Если (DMXLibrary != nullptr)
504   Объявляет — TEntityType* FoundEntity = nullptr;
505   Вызывает DMXLibrary->ForEachEntityOfTypeWithBreak<TEntityType>([&](TEntityType* Entity) { if (Entity->Name.Equals(Name)) { FoundEntity = Entity; return false; } return true; })
515   Возвращает FoundEntity
518 Возвращает nullptr
```

<a id="sym-869238"></a>

## GetDMXEntityByName::__anon034be2680b02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 506 · function

```
GetDMXEntityByName::__anon034be2680b02(TEntityType* Entity)
```

Лямбда AST · строки 506–513

```
505 Захват лямбды — [&]
507 Если (Entity->Name.Equals(Name))
509   Записывает в FoundEntity значение Entity
510   Возвращает false
512 Возвращает true
```

<a id="sym-869239"></a>

## UDMXSubsystem::GetFixtureByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 521 · function

```
UDMXEntityFixturePatch * UDMXSubsystem::GetFixtureByName(const UDMXLibrary * DMXLibrary,const FString & Name)
```

AST · строки 521–524

```
523 Возвращает GetDMXEntityByName<UDMXEntityFixturePatch>(DMXLibrary, Name)
```

<a id="sym-869240"></a>

## UDMXSubsystem::GetAllFixtureTypesInLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 526 · function

```
TArray<UDMXEntityFixtureType * > UDMXSubsystem::GetAllFixtureTypesInLibrary(const UDMXLibrary * DMXLibrary)
```

AST · строки 526–539

```
528 Объявляет — TArray<UDMXEntityFixtureType*> FoundTypes;
530 Если (DMXLibrary != nullptr)
532   Вызывает DMXLibrary->ForEachEntityOfType<UDMXEntityFixtureType>([&](UDMXEntityFixtureType* Type) { FoundTypes.Add(Type); })
538 Возвращает FoundTypes
```

<a id="sym-869241"></a>

## UDMXSubsystem::GetAllFixtureTypesInLibrary::__anon034be2680c02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 533 · function

```
UDMXSubsystem::GetAllFixtureTypesInLibrary::__anon034be2680c02(UDMXEntityFixtureType* Type)
```

Лямбда AST · строки 533–535

```
532 Захват лямбды — [&]
534 Вызывает FoundTypes.Add(Type)
```

<a id="sym-869242"></a>

## UDMXSubsystem::GetFixtureTypeByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 541 · function

```
UDMXEntityFixtureType * UDMXSubsystem::GetFixtureTypeByName(const UDMXLibrary * DMXLibrary,const FString & Name)
```

AST · строки 541–544

```
543 Возвращает GetDMXEntityByName<UDMXEntityFixtureType>(DMXLibrary, Name)
```

<a id="sym-869243"></a>

## UDMXSubsystem::GetAllControllersInLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 546 · function

```
TArray<UDMXEntityController * > UDMXSubsystem::GetAllControllersInLibrary(const UDMXLibrary * DMXLibrary)
```

AST · строки 546–551

```
549 Объявляет — TArray<UDMXEntityController*> EmptyArray;
550 Возвращает EmptyArray
```

<a id="sym-869244"></a>

## UDMXSubsystem::GetAllUniversesInController

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 553 · function

```
void UDMXSubsystem::GetAllUniversesInController(const UDMXLibrary * DMXLibrary,FString ControllerName,TArray<int32> & OutResult)
```

Передаёт управление OutResult.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 553–557

```
556 Вызывает OutResult.Reset()
```

<a id="sym-869245"></a>

## UDMXSubsystem::GetControllerByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 559 · function

```
UDMXEntityController * UDMXSubsystem::GetControllerByName(const UDMXLibrary * DMXLibrary,const FString & Name)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 559–563

```
562 Возвращает nullptr
```

<a id="sym-869246"></a>

## UDMXSubsystem::GetAllDMXLibraries

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 565 · function

```
TArray<UDMXLibrary * > UDMXSubsystem::GetAllDMXLibraries()
```

Возвращает результат LoadDMXLibrariesSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–569

```
568 Возвращает LoadDMXLibrariesSynchronous()
```

<a id="sym-869247"></a>

## UDMXSubsystem::LoadDMXLibrariesSynchronous

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 571 · function

```
TArray<UDMXLibrary * > UDMXSubsystem::LoadDMXLibrariesSynchronous() const
```

AST · строки 571–586

```
573 Объявляет — TArray<TSoftObjectPtr<UDMXLibrary>> SoftDMXLibraries = GetDMXLibraries();
574 Объявляет — TArray<UDMXLibrary*> DMXLibraries;
575 Вызывает Algo::TransformIf(SoftDMXLibraries, DMXLibraries, [](const TSoftObjectPtr<UDMXLibrary>& DMXLibrary) { return !DMXLibrary.IsNull(); }, [](const TSoftObjectPtr<UDMXLibrary>& DMXLibrary) { return DMXLibrary.LoadSynchronous(); })
585 Возвращает DMXLibraries
```

<a id="sym-869248"></a>

## UDMXSubsystem::LoadDMXLibrariesSynchronous::__anon034be2680d02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 577 · function

```
UDMXSubsystem::LoadDMXLibrariesSynchronous::__anon034be2680d02(const TSoftObjectPtr<UDMXLibrary>& DMXLibrary)
```

Лямбда AST · строки 577–579

```
576 Захват лямбды — []
578 Возвращает !DMXLibrary.IsNull()
```

<a id="sym-869249"></a>

## UDMXSubsystem::LoadDMXLibrariesSynchronous::__anon034be2680e02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 581 · function

```
UDMXSubsystem::LoadDMXLibrariesSynchronous::__anon034be2680e02(const TSoftObjectPtr<UDMXLibrary>& DMXLibrary)
```

Лямбда AST · строки 581–583

```
580 Захват лямбды — []
582 Возвращает DMXLibrary.LoadSynchronous()
```

<a id="sym-869250"></a>

## UDMXSubsystem::GetDMXLibraries

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 588 · function

```
TArray<TSoftObjectPtr<UDMXLibrary>> UDMXSubsystem::GetDMXLibraries() const
```

AST · строки 588–602

```
590 Объявляет — TArray<FAssetData> AssetDataArray;
591 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
592 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UDMXLibrary::StaticClass()->GetClassPathName(), AssetDataArray)
594 Объявляет — TArray<TSoftObjectPtr<UDMXLibrary>> DMXLibraries;
595 Вызывает Algo::Transform(AssetDataArray, DMXLibraries, [](const FAssetData& AssetData) { return TSoftObjectPtr<UDMXLibrary>(AssetData.GetSoftObjectPath()); })
601 Возвращает DMXLibraries
```

<a id="sym-869251"></a>

## UDMXSubsystem::GetDMXLibraries::__anon034be2680f02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 597 · function

```
UDMXSubsystem::GetDMXLibraries::__anon034be2680f02(const FAssetData& AssetData)
```

Лямбда AST · строки 597–599

```
596 Захват лямбды — []
598 Возвращает TSoftObjectPtr<UDMXLibrary>(AssetData.GetSoftObjectPath())
```

<a id="sym-869252"></a>

## SignalFormatFromBytesNum

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 604 · function

```
EDMXFixtureSignalFormat SignalFormatFromBytesNum(uint32 InBytesNum)
```

AST · строки 604–623

```
606 Выбор ветви — switch (InBytesNum)
608   Ветка 0
609     Вызывает UE_LOGF(DMXSubsystemLog, Error, "%s called with InBytesNum = 0", __FUNCTION__)
610     Возвращает EDMXFixtureSignalFormat::E8Bit
611   Ветка 1
612     Возвращает EDMXFixtureSignalFormat::E8Bit
613   Ветка 2
614     Возвращает EDMXFixtureSignalFormat::E16Bit
615   Ветка 3
616     Возвращает EDMXFixtureSignalFormat::E24Bit
617   Ветка 4
618     Возвращает EDMXFixtureSignalFormat::E32Bit
619   Ветка default
620     Вызывает UE_LOGF(DMXSubsystemLog, Warning, "%s called with InBytesNum > 4. Only 4 bytes will be used.", __FUNCTION__)
621     Возвращает EDMXFixtureSignalFormat::E32Bit
```

<a id="sym-869253"></a>

## UDMXSubsystem::BytesToInt

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 625 · function

```
int32 UDMXSubsystem::BytesToInt(const TArray<uint8> & Bytes,bool bUseLSB) const
```

AST · строки 625–634

```
627 Если (Bytes.Num() == 0)
629   Возвращает 0
632 Объявляет — const EDMXFixtureSignalFormat SignalFormat = SignalFormatFromBytesNum(Bytes.Num());
633 Возвращает UDMXEntityFixtureType::BytesToInt(SignalFormat, bUseLSB, Bytes.GetData())
```

<a id="sym-869254"></a>

## UDMXSubsystem::BytesToNormalizedValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 636 · function

```
float UDMXSubsystem::BytesToNormalizedValue(const TArray<uint8> & Bytes,bool bUseLSB) const
```

AST · строки 636–645

```
638 Если (Bytes.Num() == 0)
640   Возвращает 0
643 Объявляет — const EDMXFixtureSignalFormat SignalFormat = SignalFormatFromBytesNum(Bytes.Num());
644 Возвращает UDMXEntityFixtureType::BytesToNormalizedValue(SignalFormat, bUseLSB, Bytes.GetData())
```

<a id="sym-869255"></a>

## UDMXSubsystem::NormalizedValueToBytes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 647 · function

```
void UDMXSubsystem::NormalizedValueToBytes(float InValue,EDMXFixtureSignalFormat InSignalFormat,TArray<uint8> & Bytes,bool bUseLSB) const
```

AST · строки 647–655

```
649 Объявляет — const uint8 NumBytes = FDMXConversions::GetSizeOfSignalFormat(InSignalFormat);
651 Вызывает Bytes.Reset(NumBytes)
652 Вызывает Bytes.AddZeroed(NumBytes)
654 Вызывает UDMXEntityFixtureType::NormalizedValueToBytes(InSignalFormat, bUseLSB, InValue, Bytes.GetData())
```

<a id="sym-869256"></a>

## UDMXSubsystem::IntValueToBytes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 657 · function

```
void UDMXSubsystem::IntValueToBytes(int32 InValue,EDMXFixtureSignalFormat InSignalFormat,TArray<uint8> & Bytes,bool bUseLSB)
```

AST · строки 657–665

```
659 Объявляет — const uint8 NumBytes = FDMXConversions::GetSizeOfSignalFormat(InSignalFormat);
661 Вызывает Bytes.Reset(NumBytes)
662 Вызывает Bytes.AddZeroed(NumBytes)
664 Вызывает UDMXEntityFixtureType::IntToBytes(InSignalFormat, bUseLSB, InValue, Bytes.GetData())
```

<a id="sym-869257"></a>

## UDMXSubsystem::IntToNormalizedValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 667 · function

```
float UDMXSubsystem::IntToNormalizedValue(int32 InValue,EDMXFixtureSignalFormat InSignalFormat) const
```

AST · строки 667–670

```
669 Возвращает (float)(uint32)(InValue) / FDMXConversions::GetSignalFormatMaxValue(InSignalFormat)
```

<a id="sym-869258"></a>

## UDMXSubsystem::GetNormalizedAttributeValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/DMXSubsystem.cpp, строка 672 · function

```
float UDMXSubsystem::GetNormalizedAttributeValue(UDMXEntityFixturePatch * InFixturePatch,FDMXAttributeName InFunctionAttribute,int32 InValue) const
```

AST · строки 672–699

```
674 Если (InFixturePatch)
676   Объявляет — const FDMXFixtureMode* ActiveModePtr = InFixturePatch->GetActiveMode();
677   Если (ActiveModePtr)
680     Перебор — for (const FDMXFixtureFunction& Function : ActiveModePtr->Functions)
682       Если (Function.Attribute == InFunctionAttribute)
684         Возвращает IntToNormalizedValue(InValue, Function.DataType)
688   Иначе
690     Вызывает UE_LOGF(DMXSubsystemLog, Error, "%s: Cannot access the Mode of Fixture Patch %ls. Either it is of fixture type none, or the fixture type has no mode.", __FUNCTION__, *InFixturePatch->Name)
693 Иначе
695   Вызывает UE_LOGF(DMXSubsystemLog, Error, "%s: InFixturePatch is invalid.", __FUNCTION__)
698 Возвращает -1.0f
```

<a id="sym-869259"></a>

## UDMXComponent::UDMXComponent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 11 · function

```
UDMXComponent::UDMXComponent()
```

AST · строки 11–27

```
12 Инициализирует — : bReceiveDMXFromPatch(true)
14 Записывает в PrimaryComponentTick.bCanEverTick значение true
15 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
16 Записывает в PrimaryComponentTick.TickGroup значение ETickingGroup::TG_PrePhysics
17 Записывает в bTickInEditor значение true
19 Ветка препроцессора — #if WITH_EDITOR
20   Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
22     Объявляет — UDMXProtocolSettings* DMXProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
23     Вызывает DMXProtocolSettings->GetOnAllFixturePatchesReceiveDMXInEditorEnabled().AddUObject(this, &UDMXComponent::OnAllFixturePatchesReceiveDMXInEditorEnabled)
24     Вызывает UDMXEntityFixturePatch::GetOnFixturePatchChanged().AddUObject(this, &UDMXComponent::OnFixturePatchPropertiesChanged)
```

<a id="sym-869260"></a>

## UDMXComponent::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 29 · function

```
UDMXEntityFixturePatch * UDMXComponent::GetFixturePatch() const
```

Возвращает результат FixturePatchRef.GetFixturePatch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FixturePatchRef.GetFixturePatch()
```

<a id="sym-869261"></a>

## UDMXComponent::SetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 34 · function

```
void UDMXComponent::SetFixturePatch(UDMXEntityFixturePatch * InFixturePatch)
```

AST · строки 34–51

```
36 Объявляет — UDMXEntityFixturePatch* PreviousFixturePatch = FixturePatchRef.GetFixturePatch();
38 Если (InFixturePatch != PreviousFixturePatch)
41   Если (IsValid(PreviousFixturePatch))
43     Вызывает PreviousFixturePatch->OnFixturePatchReceivedDMXNative.RemoveAll(this)
47   Вызывает FixturePatchRef.SetEntity(InFixturePatch)
48   Вызывает SetupReceiveDMXBinding()
49   Вызывает UpdateTickEnabled()
```

<a id="sym-869262"></a>

## UDMXComponent::SetReceiveDMXFromPatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 53 · function

```
void UDMXComponent::SetReceiveDMXFromPatch(bool bReceive)
```

AST · строки 53–59

```
55 Записывает в bReceiveDMXFromPatch значение bReceive
57 Вызывает SetupReceiveDMXBinding()
58 Вызывает UpdateTickEnabled()
```

<a id="sym-869263"></a>

## UDMXComponent::OnFixturePatchReceivedDMX

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 61 · function

```
void UDMXComponent::OnFixturePatchReceivedDMX(UDMXEntityFixturePatch * FixturePatch,const FDMXNormalizedAttributeValueMap & NormalizedValuePerAttribute)
```

AST · строки 61–75

```
64 Если (FixturePatch != GetFixturePatch())
66   Вызывает FixturePatch->OnFixturePatchReceivedDMXNative.RemoveAll(this)
67   Завершает вызов без значения
70 Если (OnFixturePatchReceived.IsBound())
72   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
73   Вызывает OnFixturePatchReceived.Broadcast(FixturePatch, NormalizedValuePerAttribute)
```

<a id="sym-869264"></a>

## UDMXComponent::SetupReceiveDMXBinding

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 77 · function

```
void UDMXComponent::SetupReceiveDMXBinding()
```

AST · строки 77–116

```
79 Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch();
80 Если (IsValid(FixturePatch))
82   Объявляет — const bool bReceiveDMX = [this, FixturePatch]() { #if WITH_EDITOR if (bReceiveDMXFromPatch && GIsEditor && !GIsPlayInEditorWorld) { const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>(); const bool bFixturePatchReceivesDMXInEditor = FixturePatch->bReceiveDMXInEditor; const bool bAllFixturePatchesReceiveDMXInEditor = ProtocolSettings->ShouldAllFixturePatchesReceiveDMXInEditor(); return bFixturePatchReceivesDMXInEditor || bAllFixturePatchesReceiveDMXInEditor; } #endif return bReceiveDMXFromPatch; }();
97   Если (bReceiveDMX && !FixturePatch->OnFixturePatchReceivedDMXNative.IsBoundToObject(this))
100     Вызывает FixturePatch->OnFixturePatchReceivedDMXNative.AddUObject(this, &UDMXComponent::OnFixturePatchReceivedDMX)
102     Объявляет — FDMXNormalizedAttributeValueMap NormalizeAttributeValues;
103     Вызывает FixturePatch->GetNormalizedAttributeValues(NormalizeAttributeValues)
105     Если (NormalizeAttributeValues.Map.Num() > 0)
107       Вызывает OnFixturePatchReceived.Broadcast(FixturePatch, NormalizeAttributeValues)
110   Иначе
110     Если (!bReceiveDMX)
113       Вызывает FixturePatch->OnFixturePatchReceivedDMXNative.RemoveAll(this)
```

<a id="sym-869265"></a>

## UDMXComponent::SetupReceiveDMXBinding::__anon6a63bab50102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 83 · function

```
UDMXComponent::SetupReceiveDMXBinding::__anon6a63bab50102()
```

Лямбда AST · строки 83–95

```
82 Захват лямбды — [this, FixturePatch]
84 Ветка препроцессора — #if WITH_EDITOR
85   Если (bReceiveDMXFromPatch && GIsEditor && !GIsPlayInEditorWorld)
87     Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
88     Объявляет — const bool bFixturePatchReceivesDMXInEditor = FixturePatch->bReceiveDMXInEditor;
89     Объявляет — const bool bAllFixturePatchesReceiveDMXInEditor = ProtocolSettings->ShouldAllFixturePatchesReceiveDMXInEditor();
91     Возвращает bFixturePatchReceivesDMXInEditor || bAllFixturePatchesReceiveDMXInEditor
94 Возвращает bReceiveDMXFromPatch
```

<a id="sym-869266"></a>

## UDMXComponent::UpdateTickEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 118 · function

```
void UDMXComponent::UpdateTickEnabled()
```

AST · строки 118–152

```
120 Ветка препроцессора — #if WITH_EDITOR
121   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
124 Если (IsBeingDestroyed() || !OnDMXComponentTick.IsBound() || !bReceiveDMXFromPatch)
128   Вызывает SetComponentTickEnabled(false)
129   Завершает вызов без значения
132 Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch();
133 Если (!FixturePatch)
135   Вызывает SetComponentTickEnabled(false)
136   Завершает вызов без значения
139 Ветка препроцессора — #if WITH_EDITOR
140   Если (GIsEditor && !GIsPlayInEditorWorld)
142     Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
143     Если (!FixturePatch->bReceiveDMXInEditor && !ProtocolSettings->ShouldAllFixturePatchesReceiveDMXInEditor())
145       Вызывает SetComponentTickEnabled(false)
146       Завершает вызов без значения
151 Вызывает SetComponentTickEnabled(true)
```

<a id="sym-869267"></a>

## UDMXComponent::OnRegister

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 154 · function

```
void UDMXComponent::OnRegister()
```

AST · строки 154–160

```
156 Вызывает Super::OnRegister()
158 Вызывает SetupReceiveDMXBinding()
159 Вызывает UpdateTickEnabled()
```

<a id="sym-869268"></a>

## UDMXComponent::BeginPlay

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 162 · function

```
void UDMXComponent::BeginPlay()
```

AST · строки 162–179

```
164 Вызывает Super::BeginPlay()
166 Если (UDMXEntityFixturePatch* FixturePatch = GetFixturePatch())
168   Объявляет — FDMXNormalizedAttributeValueMap NormalizeAttributeValues;
169   Вызывает FixturePatch->GetNormalizedAttributeValues(NormalizeAttributeValues)
171   Если (NormalizeAttributeValues.Map.Num() > 0)
173     Вызывает OnFixturePatchReceived.Broadcast(FixturePatch, NormalizeAttributeValues)
177 Вызывает SetupReceiveDMXBinding()
178 Вызывает UpdateTickEnabled()
```

<a id="sym-869269"></a>

## UDMXComponent::TickComponent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 181 · function

```
void UDMXComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 181–190

```
183 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
185 Если (OnDMXComponentTick.IsBound())
187   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
188   Вызывает OnDMXComponentTick.Broadcast(DeltaTime)
```

<a id="sym-869270"></a>

## UDMXComponent::DestroyComponent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 192 · function

```
void UDMXComponent::DestroyComponent(bool bPromoteChildren)
```

AST · строки 192–201

```
194 Вызывает Super::DestroyComponent(bPromoteChildren)
196 Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch();
197 Если (IsValid(FixturePatch))
199   Вызывает FixturePatch->OnFixturePatchReceivedDMXNative.RemoveAll(this)
```

<a id="sym-869271"></a>

## UDMXComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 204 · function

```
void UDMXComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 204–219

```
206 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
208 Объявляет — FName PropertyName = PropertyChangedEvent.GetPropertyName();
210 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXComponent, FixturePatchRef))
212   Вызывает SetFixturePatch(FixturePatchRef.GetFixturePatch())
214 Иначе
214   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXComponent, bReceiveDMXFromPatch))
216     Вызывает SetupReceiveDMXBinding()
217     Вызывает UpdateTickEnabled()
```

<a id="sym-869272"></a>

## UDMXComponent::OnAllFixturePatchesReceiveDMXInEditorEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 223 · function

```
void UDMXComponent::OnAllFixturePatchesReceiveDMXInEditorEnabled(bool bEnabled)
```

AST · строки 223–227

```
225 Вызывает SetupReceiveDMXBinding()
226 Вызывает UpdateTickEnabled()
```

<a id="sym-869273"></a>

## UDMXComponent::OnFixturePatchPropertiesChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Game/DMXComponent.cpp, строка 231 · function

```
void UDMXComponent::OnFixturePatchPropertiesChanged(const UDMXEntityFixturePatch * FixturePatch)
```

AST · строки 231–246

```
235 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
236 Если (ProtocolSettings->ShouldAllFixturePatchesReceiveDMXInEditor() && IsComponentTickEnabled())
238   Завершает вызов без значения
241 Если (FixturePatch == GetFixturePatch())
243   Вызывает SetupReceiveDMXBinding()
244   Вызывает UpdateTickEnabled()
```

<a id="sym-869274"></a>

## UDMXEntity::UDMXEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntity.cpp, строка 11 · function

```
UDMXEntity::UDMXEntity()
```

Передаёт управление FPlatformMisc::CreateGuid с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает FPlatformMisc::CreateGuid(Id)
```

<a id="sym-869275"></a>

## UDMXEntity::PostInitProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntity.cpp, строка 16 · function

```
void UDMXEntity::PostInitProperties()
```

AST с фрагментами · строки 16–29

```
18 Вызывает Super::PostInitProperties()
20 Если (UDMXLibrary* DMXLibrary = Cast<UDMXLibrary>(GetOuter()))
22   Записывает в ParentLibrary значение DMXLibrary
23   Вызывает DMXLibrary->RegisterEntity(this)
25 Иначе
25   Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
27     Вызывает UE_LOGF(LogDMXRuntime, Fatal, "Entities must always be registered with a library")
```

<a id="sym-869276"></a>

## UDMXEntity::Destroy

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntity.cpp, строка 31 · function

```
void UDMXEntity::Destroy()
```

AST · строки 31–40

```
33 Если (UDMXLibrary* Library = ParentLibrary.Get())
35   Вызывает Library->UnregisterEntity(this)
36   Вызывает ParentLibrary.Reset()
37   Записывает в Id значение FGuid()
38   Вызывает SetName(TEXT("Destroyed_Entity"))
```

<a id="sym-869277"></a>

## UDMXEntity::GetDisplayName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntity.cpp, строка 42 · function

```
FString UDMXEntity::GetDisplayName() const
```

AST · строки 42–45

```
44 Возвращает Name
```

<a id="sym-869278"></a>

## UDMXEntity::SetName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntity.cpp, строка 47 · function

```
void UDMXEntity::SetName(const FString & InNewName)
```

AST · строки 47–52

```
49 Объявляет — const FName UniqueName = MakeUniqueObjectName(GetOuter(), UDMXEntity::StaticClass(), *InNewName);
50 Вызывает Rename(*UniqueName.ToString(), GetOuter())
51 Записывает в Name значение InNewName
```

<a id="sym-869279"></a>

## UDMXEntity::SetParentLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntity.cpp, строка 54 · function

```
void UDMXEntity::SetParentLibrary(UDMXLibrary * InParent)
```

Выполняет присваивание ParentLibrary из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в ParentLibrary значение InParent
```

<a id="sym-869280"></a>

## UDMXEntity::RefreshID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntity.cpp, строка 59 · function

```
void UDMXEntity::RefreshID()
```

Передаёт управление FPlatformMisc::CreateGuid с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает FPlatformMisc::CreateGuid(Id)
```

<a id="sym-869281"></a>

## UDMXEntity::ReplicateID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntity.cpp, строка 64 · function

```
void UDMXEntity::ReplicateID(UDMXEntity * Other)
```

Выполняет присваивание Id из Other->Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в Id значение Other->Id
```

<a id="sym-869282"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(DMXEntityFixturePatchLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-869283"></a>

## UDMXEntityFixturePatch::UDMXEntityFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 34 · function

```
UDMXEntityFixturePatch::UDMXEntityFixturePatch()
```

AST · строки 34–41

```
35 Инициализирует — : UniverseID(1) , ActiveMode(0) #if WITH_EDITORONLY_DATA , EditorColor(FLinearColor(1.0f, 0.0f, 1.0f)) , bReceiveDMXInEditor(false)
41 Пустое тело функции.
```

<a id="sym-869284"></a>

## UDMXEntityFixturePatch::CreateFixturePatchInLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 43 · function

```
UDMXEntityFixturePatch * UDMXEntityFixturePatch::CreateFixturePatchInLibrary(FDMXEntityFixturePatchConstructionParams ConstructionParams,const FString & DesiredName,bool bMarkDMXLibraryDirty)
```

AST · строки 43–135

```
45 Объявляет — UDMXEntityFixtureType* FixtureType = ConstructionParams.FixtureTypeRef.GetFixtureType();
47 Если (FixtureType)
49   Объявляет — UDMXLibrary* DMXLibrary = FixtureType->GetParentLibrary();
50   Если (ensureMsgf(DMXLibrary, TEXT("Cannot create Fixture Patch when Fixture Type's DMX Library is invalid.")))
52     Объявляет — const FString EntityName = FDMXRuntimeUtils::FindUniqueEntityName(DMXLibrary, UDMXEntityFixturePatch::StaticClass(), DesiredName);
53     Объявляет — UDMXEntityFixturePatch* NewFixturePatch = NewObject<UDMXEntityFixturePatch>(DMXLibrary, UDMXEntityFixturePatch::StaticClass(), NAME_None, RF_Transactional);
55     Ветка препроцессора — #if WITH_EDITOR
56       Если (bMarkDMXLibraryDirty)
58         Вызывает DMXLibrary->Modify()
59         Вызывает DMXLibrary->PreEditChange(UDMXLibrary::StaticClass()->FindPropertyByName(UDMXLibrary::GetEntitiesPropertyName()))
60         Вызывает NewFixturePatch->PreEditChange(nullptr)
64     Вызывает NewFixturePatch->SetName(EntityName)
65     Вызывает NewFixturePatch->SetFixtureType(FixtureType)
66     Вызывает NewFixturePatch->SetUniverseID(ConstructionParams.UniverseID)
67     Вызывает NewFixturePatch->SetStartingChannel(ConstructionParams.StartingAddress)
68     Вызывает NewFixturePatch->SetActiveModeIndex(ConstructionParams.ActiveMode)
70     Ветка препроцессора — #if WITH_EDITOR
71       Вызывает NewFixturePatch->SetDefaultTransform(ConstructionParams.DefaultTransform)
74     Если (ConstructionParams.MVRFixtureUUID.IsValid())
77       Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
78       Объявляет — const UDMXEntityFixturePatch* const* bOtherFixturePatchWithMVRFixtureUUIDPtr = FixturePatches.FindByPredicate([NewFixturePatch, &ConstructionParams](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch != NewFixturePatch && FixturePatch->GetMVRFixtureUUID() == ConstructionParams.MVRFixtureUUID; });
85       Если (bOtherFixturePatchWithMVRFixtureUUIDPtr)
87         Вызывает UE_LOGF(LogDMXRuntime, Error, "Trying to create Fixture Patch '%ls' with Unique MVR Fixture ID '%ls' in DMX Library '%ls'.", *DesiredName, *ConstructionParams.MVRFixtureUUID.ToString(), *DMXLibrary->GetName())
88         Вызывает UE_LOGF(LogDMXRuntime, Error, "However Fixture Patch '%ls' in the same Library already uses this Unique MVR Fixture ID.", *(*bOtherFixturePatchWithMVRFixtureUUIDPtr)->Name)
89         Вызывает UE_LOGF(LogDMXRuntime, Error, "Generating a new Unique MVR Fixture ID for the new Fixture Patch instead")
90         Вызывает ensureAlways(0)
92         Записывает в ConstructionParams.MVRFixtureUUID значение FGuid::NewGuid()
95     Иначе
98       Записывает в ConstructionParams.MVRFixtureUUID значение FGuid::NewGuid()
100     Записывает в NewFixturePatch->MVRFixtureUUID значение ConstructionParams.MVRFixtureUUID
102     Вызывает NewFixturePatch->GenerateFixtureID()
104     Ветка препроцессора — #if WITH_EDITOR
106       Объявляет — const FLinearColor EditorColor = [DMXLibrary, NewFixturePatch]() { const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>(); const UDMXEntityFixturePatch* const* FixturePatchOfSameTypePtr = Algo::FindByPredicate(FixturePatches, [NewFixturePatch](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch != NewFixturePatch && FixturePatch->GetFixtureType() == NewFixturePatch->GetFixtureType(); }); return FixturePatchOfSameTypePtr ? (*FixturePatchOfSameTypePtr)->EditorColor : FLinearColor::MakeRandomColor(); }();
118       Записывает в NewFixturePatch->EditorColor значение EditorColor
121     Ветка препроцессора — #if WITH_EDITOR
122       Если (bMarkDMXLibraryDirty)
124         Вызывает DMXLibrary->PostEditChange()
125         Вызывает NewFixturePatch->PostEditChange()
129     Вызывает OnFixturePatchChangedDelegate.Broadcast(NewFixturePatch)
130     Возвращает NewFixturePatch
134 Возвращает nullptr
```

<a id="sym-869285"></a>

## UDMXEntityFixturePatch::CreateFixturePatchInLibrary::__anon2f5928910102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 79 · function

```
UDMXEntityFixturePatch::CreateFixturePatchInLibrary::__anon2f5928910102(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 79–83

```
78 Захват лямбды — [NewFixturePatch, &ConstructionParams]
80 Возвращает FixturePatch != NewFixturePatch && FixturePatch->GetMVRFixtureUUID() == ConstructionParams.MVRFixtureUUID
```

<a id="sym-869286"></a>

## UDMXEntityFixturePatch::CreateFixturePatchInLibrary::__anon2f5928910202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 107 · function

```
UDMXEntityFixturePatch::CreateFixturePatchInLibrary::__anon2f5928910202()
```

Лямбда AST · строки 107–116

```
106 Захват лямбды — [DMXLibrary, NewFixturePatch]
108 Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
109 Объявляет — const UDMXEntityFixturePatch* const* FixturePatchOfSameTypePtr = Algo::FindByPredicate(FixturePatches, [NewFixturePatch](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch != NewFixturePatch && FixturePatch->GetFixtureType() == NewFixturePatch->GetFixtureType(); });
115 Возвращает FixturePatchOfSameTypePtr ? (*FixturePatchOfSameTypePtr)->EditorColor : FLinearColor::MakeRandomColor()
```

<a id="sym-869287"></a>

## UDMXEntityFixturePatch::CreateFixturePatchInLibrary::__anon2f5928910202::__anon2f5928910302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 110 · function

```
UDMXEntityFixturePatch::CreateFixturePatchInLibrary::__anon2f5928910202::__anon2f5928910302(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 110–114

```
109 Захват лямбды — [NewFixturePatch]
111 Возвращает FixturePatch != NewFixturePatch && FixturePatch->GetFixtureType() == NewFixturePatch->GetFixtureType()
```

<a id="sym-869288"></a>

## UDMXEntityFixturePatch::RemoveFixturePatchFromLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 137 · function

```
void UDMXEntityFixturePatch::RemoveFixturePatchFromLibrary(FDMXEntityFixturePatchRef FixturePatchRef)
```

AST · строки 137–149

```
139 Если (UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch())
141   Если (UDMXLibrary* DMXLibrary = FixturePatch->GetParentLibrary())
143     Вызывает DMXLibrary->Modify()
144     Вызывает FixturePatch->Modify()
146     Вызывает FixturePatch->Destroy()
```

<a id="sym-869289"></a>

## UDMXEntityFixturePatch::Modify

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 152 · function

```
bool UDMXEntityFixturePatch::Modify(bool bAlwaysMarkDirty)
```

AST · строки 152–160

```
154 Если (UDMXLibrary* DMXLibrary = ParentLibrary.Get())
156   Возвращает DMXLibrary->Modify(bAlwaysMarkDirty) && Super::Modify(bAlwaysMarkDirty)
159 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-869290"></a>

## UDMXEntityFixturePatch::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 163 · function

```
void UDMXEntityFixturePatch::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 163–184

```
165 Вызывает Super::Serialize(Ar)
167 Вызывает Ar.UsingCustomVersion(FDMXRuntimeMainStreamObjectVersion::GUID)
168 Если (Ar.IsLoading())
170   Если (Ar.CustomVer(FDMXRuntimeMainStreamObjectVersion::GUID) < FDMXRuntimeMainStreamObjectVersion::DMXFixturePatchHasMVRUUID)
172     Записывает в MVRFixtureUUID значение FGuid::NewGuid()
175   Ветка препроцессора — #if WITH_EDITOR
176     Если (Ar.CustomVer(FDMXRuntimeMainStreamObjectVersion::GUID) < FDMXRuntimeMainStreamObjectVersion::DMXFixturePatchNoLongerImplementsAutoAssign)
178       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS StartingChannel = ManualStartingAddress_DEPRECATED;
180       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-869291"></a>

## UDMXEntityFixturePatch::PostInitProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 186 · function

```
void UDMXEntityFixturePatch::PostInitProperties()
```

AST · строки 186–195

```
188 Вызывает Super::PostInitProperties()
190 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
192   Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddUObject(this, &UDMXEntityFixturePatch::OnFixtureTypeChanged)
193   Вызывает RebuildCache()
```

<a id="sym-869292"></a>

## UDMXEntityFixturePatch::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 197 · function

```
void UDMXEntityFixturePatch::PostLoad()
```

AST с фрагментами · строки 197–244

```
199 Вызывает Super::PostLoad()
201 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
204   Ветка препроцессора — #if WITH_EDITOR
206     Если (GetLinkerCustomVersion(FDMXRuntimeMainStreamObjectVersion::GUID) < FDMXRuntimeMainStreamObjectVersion::DMXFixturePatchHasFixtureID)
208       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UDMXLibrary* DMXLibrary = GetParentLibrary();
210       Объявляет — UDMXMVRGeneralSceneDescription* GeneralSceneDescription = DMXLibrary ? DMXLibrary->GetLazyGeneralSceneDescription() : nullptr;
211       Объявляет — UDMXMVRFixtureNode* FixtureNode = GeneralSceneDescription ? GeneralSceneDescription->FindFixtureNode(MVRFixtureUUID) : nullptr;
212       Если (FixtureNode)
214         Объявляет — int32 IntegralMVRFixtureID;
215         Если (LexTryParseString(IntegralMVRFixtureID, *FixtureNode->FixtureID))
217           Записывает в FixtureID значение IntegralMVRFixtureID
220       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
224     Если (GetLinkerCustomVersion(FDMXRuntimeMainStreamObjectVersion::GUID) < FDMXRuntimeMainStreamObjectVersion::DMXFixturePatchesHaveDefaultTransform)
226       Объявляет — UDMXLibrary* DMXLibrary = GetParentLibrary();
227       Объявляет — UDMXMVRGeneralSceneDescription* GeneralSceneDescription = DMXLibrary ? DMXLibrary->GetLazyGeneralSceneDescription() : nullptr;
228       Объявляет — UDMXMVRFixtureNode* FixtureNode = GeneralSceneDescription ? GeneralSceneDescription->FindFixtureNode(MVRFixtureUUID) : nullptr;
229       Если (FixtureNode)
231         Записывает в DefaultTransform значение FixtureNode->GetTransformAbsolute()
237   Если (FixtureID < 1)
239     Вызывает GenerateFixtureID()
242   Вызывает RebuildCache()
```

<a id="sym-869293"></a>

## UDMXEntityFixturePatch::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 247 · function

```
void UDMXEntityFixturePatch::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 247–256

```
249 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
251 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
253   Вызывает RebuildCache()
254   Вызывает OnFixturePatchChangedDelegate.Broadcast(this)
```

<a id="sym-869294"></a>

## UDMXEntityFixturePatch::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 260 · function

```
void UDMXEntityFixturePatch::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 260–269

```
262 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
264 Если (PropertyChangedChainEvent.ChangeType != EPropertyChangeType::Interactive)
266   Вызывает RebuildCache()
267   Вызывает OnFixturePatchChangedDelegate.Broadcast(this)
```

<a id="sym-869295"></a>

## UDMXEntityFixturePatch::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 272 · function

```
void UDMXEntityFixturePatch::Tick(float DeltaTime)
```

AST · строки 272–285

```
274 Объявляет — const bool bDataChanged = UpdateCache();
277 Если (bDataChanged)
279   Если (const FDMXNormalizedAttributeValueMap* NormalizedAttributeValuesPtr = Cache.GetAllNormalizedAttributeValues())
281     Вызывает OnFixturePatchReceivedDMXNative.Broadcast(this, *NormalizedAttributeValuesPtr)
282     Вызывает OnFixturePatchReceivedDMX.Broadcast(this, *NormalizedAttributeValuesPtr)
```

<a id="sym-869296"></a>

## UDMXEntityFixturePatch::IsTickable

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 287 · function

```
bool UDMXEntityFixturePatch::IsTickable() const
```

AST · строки 287–290

```
289 Возвращает OnFixturePatchReceivedDMXNative.IsBound() || OnFixturePatchReceivedDMX.IsBound()
```

<a id="sym-869297"></a>

## UDMXEntityFixturePatch::IsTickableInEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 292 · function

```
bool UDMXEntityFixturePatch::IsTickableInEditor() const
```

AST · строки 292–315

```
294 Объявляет — const bool bHasListener = OnFixturePatchReceivedDMXNative.IsBound() || OnFixturePatchReceivedDMX.IsBound();
295 Если (!bHasListener)
297   Возвращает false
300 Ветка препроцессора — #if WITH_EDITOR
301   Если (GIsEditor && !GIsPlayInEditorWorld)
303     Если (bReceiveDMXInEditor)
305       Возвращает true
308     Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
309     Объявляет — const bool bAllFixturePatchesReceiveDMXInEditor = ProtocolSettings->ShouldAllFixturePatchesReceiveDMXInEditor();
310     Возвращает bAllFixturePatchesReceiveDMXInEditor
314 Возвращает true
```

<a id="sym-869298"></a>

## UDMXEntityFixturePatch::GetTickableTickType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 317 · function

```
ETickableTickType UDMXEntityFixturePatch::GetTickableTickType() const
```

AST · строки 317–320

```
319 Возвращает ETickableTickType::Conditional
```

<a id="sym-869299"></a>

## UDMXEntityFixturePatch::GetStatId

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 322 · function

```
TStatId UDMXEntityFixturePatch::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDMXInputPort, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDMXInputPort, STATGROUP_Tickables)
```

<a id="sym-869300"></a>

## UDMXEntityFixturePatch::GetOnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 327 · function

```
FDMXOnFixturePatchChangedDelegate & UDMXEntityFixturePatch::GetOnFixturePatchChanged()
```

Границы Ctags · строки 327–330

```
329 Возвращает OnFixturePatchChangedDelegate
```

<a id="sym-869301"></a>

## UDMXEntityFixturePatch::SendDMX

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 332 · function

```
void UDMXEntityFixturePatch::SendDMX(TMap<FDMXAttributeName,int32> AttributeMap)
```

AST · строки 332–381

```
334 Объявляет — const FDMXFixtureMode* ModePtr = GetActiveMode();
335 Если (!ModePtr)
337   Вызывает UE_LOGF(LogDMXRuntime, Error, "Tried to send DMX via Fixture Patch %ls, but its Parent Fixture Type has no Modes set up.", *GetName())
338   Завершает вызов без значения
341 Объявляет — TMap<int32, uint8> DMXChannelToValueMap;
342 Перебор — for (const TPair<FDMXAttributeName, int32>& Elem : AttributeMap)
344   Перебор — for (const FDMXFixtureFunction& Function : ModePtr->Functions)
346     Объявляет — const FDMXAttributeName& FunctionAttribute = Function.Attribute;
347     Если (FunctionAttribute == Elem.Key)
349       Объявляет — const int32 LastFunctionChannel = Function.Channel + Function.GetNumChannels() - 1;
350       Объявляет — const bool bLastChannelExceedsChannelSpan = LastFunctionChannel > ModePtr->ChannelSpan;
351       Объявляет — const bool bLastChannelExceedsUniverseSize = LastFunctionChannel + GetStartingChannel() - 1 > DMX_MAX_ADDRESS;
353       Если (!bLastChannelExceedsChannelSpan && !bLastChannelExceedsUniverseSize)
355         Объявляет — const int32 Channel = Function.Channel + GetStartingChannel() - 1;
357         Объявляет — uint32 ChannelValue = 0;
358         Объявляет — uint8* ChannelValueBytes = reinterpret_cast<uint8*>(&ChannelValue);
359         Вызывает UDMXEntityFixtureType::FunctionValueToBytes(Function, Elem.Value, ChannelValueBytes)
361         Объявляет — const uint8 NumBytesInSignalFormat = FDMXConversions::GetSizeOfSignalFormat(Function.DataType);
362         Цикл — for (uint8 ChannelIt = 0; ChannelIt < NumBytesInSignalFormat; ++ChannelIt)
364           Вызывает DMXChannelToValueMap.Add(Channel + ChannelIt, ChannelValueBytes[ChannelIt])
372 Если (UDMXLibrary* DMXLibrary = ParentLibrary.Get())
374   Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(DMXLibrary->GetFName())
375   Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(*GetDisplayName())
376   Перебор — for (const FDMXOutputPortSharedRef& OutputPort : DMXLibrary->GetOutputPorts())
378     Вызывает OutputPort->SendDMX(UniverseID, DMXChannelToValueMap)
```

<a id="sym-869302"></a>

## UDMXEntityFixturePatch::SendDefaultValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 383 · function

```
void UDMXEntityFixturePatch::SendDefaultValues()
```

AST · строки 383–387

```
385 Объявляет — constexpr bool bSendDefaultValues = true;
386 Вызывает SendResetDataToAllAttributes(bSendDefaultValues)
```

<a id="sym-869303"></a>

## UDMXEntityFixturePatch::SendZeroValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 389 · function

```
void UDMXEntityFixturePatch::SendZeroValues()
```

AST · строки 389–393

```
391 Объявляет — constexpr bool bSendDefaultValues = false;
392 Вызывает SendResetDataToAllAttributes(bSendDefaultValues)
```

<a id="sym-869304"></a>

## UDMXEntityFixturePatch::RebuildCache

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 395 · function

```
void UDMXEntityFixturePatch::RebuildCache()
```

AST · строки 395–399

```
397 Вызывает LastDMXSignal.Reset()
398 Записывает в Cache значение FDMXEntityFixturePatchCache(GetStartingChannel(), GetActiveMode(), GetFixtureMatrix())
```

<a id="sym-869305"></a>

## UDMXEntityFixturePatch::UpdateCache

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 401 · function

```
bool UDMXEntityFixturePatch::UpdateCache()
```

AST · строки 401–466

```
403 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXFixturePatchCacheValues)
405 Если (!Cache.HasValidProperties())
407   Возвращает false
410 Если (UDMXLibrary* DMXLibrary = ParentLibrary.Get())
413   Объявляет — FDMXSignalSharedPtr NewDMXSignal;
414   Перебор — for (const FDMXInputPortSharedRef& InputPort : DMXLibrary->GetInputPorts())
416     Если (InputPort->GameThreadGetDMXSignal(UniverseID, NewDMXSignal))
418       Если (!LastDMXSignal.IsValid() || NewDMXSignal->Timestamp > LastDMXSignal->Timestamp)
421         Записывает в LastDMXSignal значение NewDMXSignal
426   Перебор — for (const FDMXOutputPortSharedRef& OutputPort : DMXLibrary->GetOutputPorts())
428     Объявляет — constexpr bool bGetSignalWithLoopbackDisabled = false;
429     Если (OutputPort->GameThreadGetDMXSignal(UniverseID, NewDMXSignal, bGetSignalWithLoopbackDisabled))
431       Если (!LastDMXSignal.IsValid() || NewDMXSignal->Timestamp > LastDMXSignal->Timestamp)
434         Записывает в LastDMXSignal значение NewDMXSignal
439   Если (LastDMXSignal.IsValid())
442     Объявляет — bool bDataChanged = Cache.InputDMXSignal(LastDMXSignal);
444     Если (bDataChanged)
447       Если (ParentFixtureTypeTemplate)
449         Перебор — for (UDMXModulator* InputModulator : ParentFixtureTypeTemplate->InputModulators)
451           Если (InputModulator)
453             Вызывает Cache.Modulate(this, InputModulator)
455             Записывает в bDataChanged значение true
461     Возвращает bDataChanged
465 Возвращает false
```

<a id="sym-869306"></a>

## UDMXEntityFixturePatch::IsValidEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 468 · function

```
bool UDMXEntityFixturePatch::IsValidEntity(FText & OutReason) const
```

AST · строки 468–517

```
470 Записывает в OutReason значение FText::GetEmpty()
472 Если (!ParentFixtureTypeTemplate)
474   Записывает в OutReason значение LOCTEXT("InvalidReason_NullParentTemplate", "Fixture Type is null")
476 Иначе
476   Если ((GetStartingChannel() + GetChannelSpan() - 1) > DMX_UNIVERSE_SIZE)
478     Записывает в OutReason значение FText::Format( LOCTEXT("InvalidReason_ChannelOverflow", "Channels range overflows max channel address ({0})"), FText::AsNumber(DMX_UNIVERSE_SIZE) )
483   Иначе
483     Если (ParentFixtureTypeTemplate->Modes.Num() == 0)
485       Записывает в OutReason значение FText::Format( LOCTEXT("InvalidReason_NoModesDefined", "'{0}' cannot be assigned as its parent Fixture Type '{1}' does not define any Modes."), FText::FromString(GetDisplayName()), FText::FromString(ParentFixtureTypeTemplate->GetDisplayName()) )
491     Иначе
491       Если (!ParentFixtureTypeTemplate->Modes.IsValidIndex(ActiveMode))
493         Записывает в OutReason значение FText::Format( LOCTEXT("InvalidReason_NoActiveModes", "'{0}' cannot be assigned as its parent Fixture Type '{1}' does no longer contain Active Mode."), FText::FromString(GetDisplayName()), FText::FromString(ParentFixtureTypeTemplate->GetDisplayName()) )
499       Иначе
499         Если ( ParentFixtureTypeTemplate->Modes[ActiveMode].Functions.Num() == 0 && ParentFixtureTypeTemplate->Modes[ActiveMode].FixtureMatrixConfig.CellAttributes.Num() == 0)
503           Записывает в OutReason значение FText::Format( LOCTEXT("InvalidReason_NoFunctionsDefined", "'{0}' cannot be assigned as its parent Fixture Type '{1}' does not define any Functions in the Active Mode."), FText::FromString(GetDisplayName()), FText::FromString(ParentFixtureTypeTemplate->GetDisplayName()))
508         Иначе
508           Если (GetChannelSpan() == 0)
510             Записывает в OutReason значение FText::Format( LOCTEXT("InvalidReason_ParentChannelSpanIsZero", "'{0}' cannot be assigned as its parent Fixture Type '{1}' overrides channel span with 0."), FText::FromString(GetDisplayName()), FText::FromString(ParentFixtureTypeTemplate->GetDisplayName()))
516 Возвращает OutReason.IsEmpty()
```

<a id="sym-869307"></a>

## UDMXEntityFixturePatch::ValidateActiveMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 519 · function

```
void UDMXEntityFixturePatch::ValidateActiveMode()
```

AST · строки 519–529

```
521 Если (ParentFixtureTypeTemplate && !ParentFixtureTypeTemplate->Modes.IsEmpty())
523   Записывает в ActiveMode значение FMath::Clamp(ActiveMode, 0, ParentFixtureTypeTemplate->Modes.Num() - 1)
525 Иначе
527   Записывает в ActiveMode значение INDEX_NONE
```

<a id="sym-869308"></a>

## UDMXEntityFixturePatch::GetActiveMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 531 · function

```
const FDMXFixtureMode * UDMXEntityFixturePatch::GetActiveMode() const
```

AST · строки 531–541

```
533 Если (ParentFixtureTypeTemplate && ParentFixtureTypeTemplate->IsValidLowLevelFast() && ParentFixtureTypeTemplate->Modes.IsValidIndex(ActiveMode))
537   Возвращает &ParentFixtureTypeTemplate->Modes[ActiveMode]
540 Возвращает nullptr
```

<a id="sym-869309"></a>

## UDMXEntityFixturePatch::SetFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 543 · function

```
void UDMXEntityFixturePatch::SetFixtureType(UDMXEntityFixtureType * NewFixtureType)
```

AST · строки 543–557

```
545 Если (!IsValid(NewFixtureType))
547   Записывает в ParentFixtureTypeTemplate значение nullptr
549 Иначе
549   Если (NewFixtureType && NewFixtureType != ParentFixtureTypeTemplate)
551     Записывает в ParentFixtureTypeTemplate значение NewFixtureType
553     Записывает в ActiveMode значение ParentFixtureTypeTemplate->Modes.Num() > 0 ? 0 : INDEX_NONE
556 Вызывает RebuildCache()
```

<a id="sym-869310"></a>

## UDMXEntityFixturePatch::SetUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 559 · function

```
void UDMXEntityFixturePatch::SetUniverseID(int32 NewUniverseID)
```

AST · строки 559–564

```
561 Записывает в UniverseID значение NewUniverseID
563 Вызывает RebuildCache()
```

<a id="sym-869311"></a>

## UDMXEntityFixturePatch::SetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 566 · function

```
void UDMXEntityFixturePatch::SetStartingChannel(int32 NewStartingChannel)
```

AST · строки 566–576

```
568 Если (NewStartingChannel == StartingChannel)
570   Завершает вызов без значения
573 Записывает в StartingChannel значение NewStartingChannel
575 Вызывает RebuildCache()
```

<a id="sym-869312"></a>

## UDMXEntityFixturePatch::GetChannelSpan

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 578 · function

```
int32 UDMXEntityFixturePatch::GetChannelSpan() const
```

Возвращает результат Cache.GetChannelSpan без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает Cache.GetChannelSpan()
```

<a id="sym-869313"></a>

## UDMXEntityFixturePatch::GetEndingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 583 · function

```
int32 UDMXEntityFixturePatch::GetEndingChannel() const
```

AST · строки 583–586

```
585 Возвращает GetStartingChannel() + GetChannelSpan() - 1
```

<a id="sym-869314"></a>

## UDMXEntityFixturePatch::SetActiveModeIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 588 · function

```
bool UDMXEntityFixturePatch::SetActiveModeIndex(int32 NewActiveModeIndex)
```

AST · строки 588–602

```
590 Если (IsValid(ParentFixtureTypeTemplate))
592   Если (ParentFixtureTypeTemplate->Modes.IsValidIndex(NewActiveModeIndex))
594     Записывает в ActiveMode значение NewActiveModeIndex
595     Вызывает RebuildCache()
597     Возвращает true
601 Возвращает false
```

<a id="sym-869315"></a>

## UDMXEntityFixturePatch::GenerateFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 604 · function

```
void UDMXEntityFixturePatch::GenerateFixtureID(int32 DesiredFixtureID)
```

AST · строки 604–648

```
606 Если (!ParentLibrary.IsValid())
608   Записывает в FixtureID значение 1
609   Завершает вызов без значения
612 Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = ParentLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
615 Если (DesiredFixtureID > 0)
617   Объявляет — const bool bCanUseDesiredFixtureID = Algo::NoneOf(FixturePatches, [DesiredFixtureID, this](const UDMXEntityFixturePatch* Other) { return Other && Other != this && Other->GetFixtureID() == DesiredFixtureID; });
624   Если (bCanUseDesiredFixtureID)
626     Записывает в FixtureID значение DesiredFixtureID
627     Завершает вызов без значения
632 Объявляет — const UDMXEntityFixturePatch* const* MaxFixtureIDPatchPtr = Algo::MaxElementBy(FixturePatches, [this](const UDMXEntityFixturePatch* Other) { if (Other && Other != this) { return Other->GetFixtureID(); } return 0; });
640 Если (MaxFixtureIDPatchPtr)
642   Записывает в FixtureID значение (*MaxFixtureIDPatchPtr)->GetFixtureID() + 1
644 Иначе
646   Записывает в FixtureID значение 1
```

<a id="sym-869316"></a>

## UDMXEntityFixturePatch::GenerateFixtureID::__anon2f5928910402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 618 · function

```
UDMXEntityFixturePatch::GenerateFixtureID::__anon2f5928910402(const UDMXEntityFixturePatch* Other)
```

Лямбда AST · строки 618–623

```
617 Захват лямбды — [DesiredFixtureID, this]
619 Возвращает Other && Other != this && Other->GetFixtureID() == DesiredFixtureID
```

<a id="sym-869317"></a>

## UDMXEntityFixturePatch::GenerateFixtureID::__anon2f5928910502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 633 · function

```
UDMXEntityFixturePatch::GenerateFixtureID::__anon2f5928910502(const UDMXEntityFixturePatch* Other)
```

Лямбда AST · строки 633–639

```
632 Захват лямбды — [this]
634 Если (Other && Other != this)
636   Возвращает Other->GetFixtureID()
638 Возвращает 0
```

<a id="sym-869318"></a>

## UDMXEntityFixturePatch::FindFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 650 · function

```
bool UDMXEntityFixturePatch::FindFixtureID(int32 & OutFixtureID) const
```

AST · строки 650–655

```
653 Записывает в OutFixtureID значение FixtureID
654 Возвращает true
```

<a id="sym-869319"></a>

## UDMXEntityFixturePatch::GetRemoteUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 658 · function

```
int32 UDMXEntityFixturePatch::GetRemoteUniverse() const
```

AST · строки 658–663

```
661 Вызывает UE_LOGF(LogDMXRuntime, Error, "No clear remote Universe can be deduced in DMXEntityFixturePatch::GetRemoteUniverse. Returning 0.")
662 Возвращает 0
```

<a id="sym-869320"></a>

## UDMXEntityFixturePatch::GetAllAttributesInActiveMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 666 · function

```
TArray<FDMXAttributeName> UDMXEntityFixturePatch::GetAllAttributesInActiveMode() const
```

AST · строки 666–678

```
668 Объявляет — TArray<FDMXAttributeName> AttributeNames;
669 Перебор — for (const FDMXFixtureFunction& Function : Cache.GetFunctions())
671   Если (Function.GetLastChannel() <= Cache.GetChannelSpan())
673     Вызывает AttributeNames.Add(Function.Attribute.Name)
677 Возвращает AttributeNames
```

<a id="sym-869321"></a>

## UDMXEntityFixturePatch::GetAttributeFunctionsMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 680 · function

```
TMap<FDMXAttributeName,FDMXFixtureFunction> UDMXEntityFixturePatch::GetAttributeFunctionsMap() const
```

AST · строки 680–694

```
682 Объявляет — TMap<FDMXAttributeName, FDMXFixtureFunction> FunctionMap;
683 Вызывает FunctionMap.Reserve(Cache.GetFunctions().Num())
685 Перебор — for (const FDMXFixtureFunction& Function : Cache.GetFunctions())
687   Если (Function.GetLastChannel() <= Cache.GetChannelSpan())
689     Вызывает FunctionMap.Add(Function.Attribute.Name, Function)
693 Возвращает FunctionMap
```

<a id="sym-869322"></a>

## UDMXEntityFixturePatch::GetAttributeDefaultMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 696 · function

```
TMap<FDMXAttributeName,int32> UDMXEntityFixturePatch::GetAttributeDefaultMap() const
```

AST · строки 696–710

```
698 Объявляет — TMap<FDMXAttributeName, int32> DefaultValueMap;
699 Вызывает DefaultValueMap.Reserve(Cache.GetFunctions().Num())
701 Перебор — for (const FDMXFixtureFunction& Function : Cache.GetFunctions())
703   Если (Function.GetLastChannel() <= Cache.GetChannelSpan())
705     Вызывает DefaultValueMap.Add(Function.Attribute, Function.DefaultValue)
709 Возвращает DefaultValueMap
```

<a id="sym-869323"></a>

## UDMXEntityFixturePatch::GetAttributeChannelAssignments

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 712 · function

```
TMap<FDMXAttributeName,int32> UDMXEntityFixturePatch::GetAttributeChannelAssignments() const
```

AST · строки 712–726

```
714 Объявляет — TMap<FDMXAttributeName, int32> ChannelMap;
715 Вызывает ChannelMap.Reserve(Cache.GetFunctions().Num())
717 Перебор — for (const FDMXFixtureFunction& Function : Cache.GetFunctions())
719   Если (Function.GetLastChannel() <= Cache.GetChannelSpan())
721     Вызывает ChannelMap.Add(Function.Attribute, Function.Channel + GetStartingChannel() - 1)
725 Возвращает ChannelMap
```

<a id="sym-869324"></a>

## UDMXEntityFixturePatch::GetAttributeSignalFormats

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 728 · function

```
TMap<FDMXAttributeName,EDMXFixtureSignalFormat> UDMXEntityFixturePatch::GetAttributeSignalFormats() const
```

AST · строки 728–741

```
730 Объявляет — TMap<FDMXAttributeName, EDMXFixtureSignalFormat> FormatMap;
731 Вызывает FormatMap.Reserve(Cache.GetFunctions().Num())
733 Перебор — for (const FDMXFixtureFunction& Function : Cache.GetFunctions())
735   Если (Function.GetLastChannel() <= Cache.GetChannelSpan())
737     Вызывает FormatMap.Add(Function.Attribute, Function.DataType)
740 Возвращает FormatMap
```

<a id="sym-869325"></a>

## UDMXEntityFixturePatch::ConvertRawMapToAttributeMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 743 · function

```
TMap<FDMXAttributeName,int32> UDMXEntityFixturePatch::ConvertRawMapToAttributeMap(const TMap<int32,uint8> & RawMap) const
```

AST с фрагментами · строки 743–777

```
746 Объявляет — TMap<FDMXAttributeName, int32> FunctionMap;
747 Вызывает FunctionMap.Reserve(Cache.GetFunctions().Num())
749 Перебор — for (const FDMXFixtureFunction& Function : Cache.GetFunctions())
751   Если (Function.GetLastChannel() <= Cache.GetChannelSpan())
753     Объявляет — const int32 FunctionStartingChannel = Function.Channel + (GetStartingChannel() - 1);
756     Если (RawMap.Contains(FunctionStartingChannel))
758       Объявляет — const uint8& RawValue(RawMap.FindRef(Function.Channel));
759       Объявляет — const uint8 ChannelsToAdd = FDMXConversions::GetSizeOfSignalFormat(Function.DataType);
761       Объявляет — TArray<uint8, TFixedAllocator<4>> Bytes;
762       Цикл — for (uint8 ChannelIt = 0; ChannelIt < ChannelsToAdd; ChannelIt++)
764         Если (const uint8* RawVal = RawMap.Find(FunctionStartingChannel + ChannelIt))
766           Вызывает Bytes.Add(*RawVal)
770       Объявляет — const uint32 IntValue = UDMXEntityFixtureType::BytesToInt(Function.DataType, Function.bUseLSBMode, Bytes.GetData());
771       Вызывает FunctionMap.Add(Function.Attribute, IntValue)
776 Возвращает FunctionMap
```

<a id="sym-869326"></a>

## UDMXEntityFixturePatch::ConvertAttributeMapToRawMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 779 · function

```
TMap<int32,uint8> UDMXEntityFixturePatch::ConvertAttributeMapToRawMap(const TMap<FDMXAttributeName,int32> & FunctionMap) const
```

AST · строки 779–818

```
781 Объявляет — TMap<int32, uint8> RawMap;
782 Вызывает RawMap.Reserve(FunctionMap.Num())
784 Перебор — for (const TPair<FDMXAttributeName, int32>& AttributeNameValuePair : FunctionMap)
787   Объявляет — const FDMXFixtureFunction* FunctionPtr = Cache.GetFunctions().FindByPredicate([&AttributeNameValuePair](const FDMXFixtureFunction& Function) { return AttributeNameValuePair.Key == Function.Attribute; });
792   Если (FunctionPtr && FunctionPtr->GetLastChannel() <= Cache.GetChannelSpan())
794     Объявляет — const int32 FunctionStartingChannel = FunctionPtr->Channel + (GetStartingChannel() - 1);
795     Объявляет — const uint8 NumChannels = FDMXConversions::GetSizeOfSignalFormat(FunctionPtr->DataType);
797     Объявляет — const uint32 SafeValue = FMath::Max(0, AttributeNameValuePair.Value);
798     Объявляет — const uint32 ClampedValue = FDMXConversions::ClampValueBySignalFormat(SafeValue, FunctionPtr->DataType);
802     Объявляет — const int8 ByteIndexStep = FunctionPtr->bUseLSBMode ? 1 : -1;
803     Объявляет — int8 ByteIndex = FunctionPtr->bUseLSBMode ? 0 : NumChannels - 1;
805     Цикл — for (uint8 ByteOffset = 0; ByteOffset < NumChannels; ++ByteOffset)
807       Объявляет — const uint8 ChannelVal = (ClampedValue >> (8 * ByteOffset)) & 0xFF;
809       Объявляет — const int32 FinalChannel = FunctionStartingChannel + ByteIndex;
810       Вызывает RawMap.Add(FinalChannel, ChannelVal)
812       Обновляет ByteIndex операцией += с ByteIndexStep
817 Возвращает RawMap
```

<a id="sym-869327"></a>

## UDMXEntityFixturePatch::ConvertAttributeMapToRawMap::__anon2f5928910602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 787 · function

```
UDMXEntityFixturePatch::ConvertAttributeMapToRawMap::__anon2f5928910602(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 787–789

```
787 Захват лямбды — [&AttributeNameValuePair]
788 Возвращает AttributeNameValuePair.Key == Function.Attribute
```

<a id="sym-869328"></a>

## UDMXEntityFixturePatch::IsMapValid

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 820 · function

```
bool UDMXEntityFixturePatch::IsMapValid(const TMap<FDMXAttributeName,int32> & FunctionMap) const
```

AST · строки 820–835

```
822 Перебор — for (const TPair<FDMXAttributeName, int32>& Elem : FunctionMap)
824   Объявляет — const bool bContainsAttributeName = Cache.GetFunctions().ContainsByPredicate([Elem](const FDMXFixtureFunction& Function) { return Function.Attribute.Name == Elem.Key; });
828   Если (!bContainsAttributeName)
830     Возвращает false
834 Возвращает true
```

<a id="sym-869329"></a>

## UDMXEntityFixturePatch::IsMapValid::__anon2f5928910702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 824 · function

```
UDMXEntityFixturePatch::IsMapValid::__anon2f5928910702(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 824–826

```
824 Захват лямбды — [Elem]
825 Возвращает Function.Attribute.Name == Elem.Key
```

<a id="sym-869330"></a>

## UDMXEntityFixturePatch::ContainsAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 837 · function

```
bool UDMXEntityFixturePatch::ContainsAttribute(FDMXAttributeName FunctionAttribute) const
```

AST · строки 837–844

```
839 Объявляет — const bool bContainsAttributeName = Cache.GetFunctions().ContainsByPredicate([&FunctionAttribute](const FDMXFixtureFunction& Function) { return Function.Attribute.Name == FunctionAttribute; });
843 Возвращает bContainsAttributeName
```

<a id="sym-869331"></a>

## UDMXEntityFixturePatch::ContainsAttribute::__anon2f5928910802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 839 · function

```
UDMXEntityFixturePatch::ContainsAttribute::__anon2f5928910802(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 839–841

```
839 Захват лямбды — [&FunctionAttribute]
840 Возвращает Function.Attribute.Name == FunctionAttribute
```

<a id="sym-869332"></a>

## UDMXEntityFixturePatch::ConvertToValidMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 846 · function

```
TMap<FDMXAttributeName,int32> UDMXEntityFixturePatch::ConvertToValidMap(const TMap<FDMXAttributeName,int32> & FunctionMap) const
```

AST · строки 846–866

```
848 Объявляет — TMap<FDMXAttributeName, int32> ValidMap;
849 Вызывает ValidMap.Reserve(FunctionMap.Num())
851 Перебор — for (const TPair<FDMXAttributeName, int32>& Elem : FunctionMap)
854   Объявляет — const FDMXFixtureFunction* FunctionPtr = Cache.GetFunctions().FindByPredicate([&Elem](const FDMXFixtureFunction& Function) { return Elem.Key == Function.Attribute; });
859   Если (FunctionPtr && FunctionPtr->GetLastChannel() <= Cache.GetChannelSpan())
861     Вызывает ValidMap.Add(Elem.Key, Elem.Value)
865 Возвращает ValidMap
```

<a id="sym-869333"></a>

## UDMXEntityFixturePatch::ConvertToValidMap::__anon2f5928910902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 854 · function

```
UDMXEntityFixturePatch::ConvertToValidMap::__anon2f5928910902(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 854–856

```
854 Захват лямбды — [&Elem]
855 Возвращает Elem.Key == Function.Attribute
```

<a id="sym-869334"></a>

## UDMXEntityFixturePatch::GetRelevantControllers

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 868 · function

```
TArray<UDMXEntityController * > UDMXEntityFixturePatch::GetRelevantControllers() const
```

AST · строки 868–873

```
871 Объявляет — TArray<UDMXEntityController*> EmptyArray;
872 Возвращает EmptyArray
```

<a id="sym-869335"></a>

## UDMXEntityFixturePatch::GetAttributeFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 875 · function

```
const FDMXFixtureFunction * UDMXEntityFixturePatch::GetAttributeFunction(const FDMXAttributeName & Attribute) const
```

AST · строки 875–888

```
877 Объявляет — const FDMXFixtureFunction* FixtureFunctionPtr = Cache.GetFunctions().FindByPredicate([Attribute](const FDMXFixtureFunction& Function) { return Function.Attribute.Name == Attribute; });
881 Если (FixtureFunctionPtr && GetStartingChannel() + FixtureFunctionPtr->GetNumChannels() - 1 < DMX_UNIVERSE_SIZE)
884   Возвращает FixtureFunctionPtr
887 Возвращает nullptr
```

<a id="sym-869336"></a>

## UDMXEntityFixturePatch::GetAttributeFunction::__anon2f5928910a02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 877 · function

```
UDMXEntityFixturePatch::GetAttributeFunction::__anon2f5928910a02(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 877–879

```
877 Захват лямбды — [Attribute]
878 Возвращает Function.Attribute.Name == Attribute
```

<a id="sym-869337"></a>

## UDMXEntityFixturePatch::GetAttributeValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 890 · function

```
int32 UDMXEntityFixturePatch::GetAttributeValue(FDMXAttributeName Attribute,bool & bSuccess)
```

AST · строки 890–905

```
893 Если (!IsTickable())
895   Вызывает UpdateCache()
898 Если (const int32* ValuePtr = Cache.GetRawAttributeValue(Attribute))
900   Записывает в bSuccess значение true
901   Возвращает *ValuePtr
904 Возвращает 0
```

<a id="sym-869338"></a>

## UDMXEntityFixturePatch::GetNormalizedAttributeValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 907 · function

```
float UDMXEntityFixturePatch::GetNormalizedAttributeValue(FDMXAttributeName Attribute,bool & bSuccess)
```

AST · строки 907–922

```
910 Если (!IsTickable())
912   Вызывает UpdateCache()
915 Если (const float* ValuePtr = Cache.GetNormalizedAttributeValue(Attribute))
917   Записывает в bSuccess значение true
918   Возвращает *ValuePtr
921 Возвращает 0.f
```

<a id="sym-869339"></a>

## UDMXEntityFixturePatch::GetAttributesValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 924 · function

```
void UDMXEntityFixturePatch::GetAttributesValues(TMap<FDMXAttributeName,int32> & AttributesValues)
```

Передаёт управление GetAttributeValues с аргументами AttributesValues. Сам вызов записан как отдельная инструкция.

AST · строки 924–928

```
927 Вызывает GetAttributeValues(AttributesValues)
```

<a id="sym-869340"></a>

## UDMXEntityFixturePatch::GetAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 930 · function

```
void UDMXEntityFixturePatch::GetAttributeValues(TMap<FDMXAttributeName,int32> & AttributeValues)
```

AST · строки 930–944

```
932 Вызывает AttributeValues.Reset()
935 Если (!IsTickable())
937   Вызывает UpdateCache()
940 Если (const TMap<FDMXAttributeName, int32>* AttributeValuesPtr = Cache.GetAllRawAttributeValues())
942   Записывает в AttributeValues значение *AttributeValuesPtr
```

<a id="sym-869341"></a>

## UDMXEntityFixturePatch::GetNormalizedAttributesValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 946 · function

```
void UDMXEntityFixturePatch::GetNormalizedAttributesValues(FDMXNormalizedAttributeValueMap & NormalizedAttributesValues)
```

Передаёт управление GetNormalizedAttributeValues с аргументами NormalizedAttributesValues. Сам вызов записан как отдельная инструкция.

AST · строки 946–950

```
949 Вызывает GetNormalizedAttributeValues(NormalizedAttributesValues)
```

<a id="sym-869342"></a>

## UDMXEntityFixturePatch::GetNormalizedAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 952 · function

```
void UDMXEntityFixturePatch::GetNormalizedAttributeValues(FDMXNormalizedAttributeValueMap & NormalizedAttributeValues)
```

AST · строки 952–964

```
955 Если (!IsTickable())
957   Вызывает UpdateCache()
960 Если (const FDMXNormalizedAttributeValueMap* NormalizedAttributeValuesPtr = Cache.GetAllNormalizedAttributeValues())
962   Записывает в NormalizedAttributeValues значение *NormalizedAttributeValuesPtr
```

<a id="sym-869343"></a>

## UDMXEntityFixturePatch::SendMatrixCellValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 966 · function

```
bool UDMXEntityFixturePatch::SendMatrixCellValue(const FIntPoint & CellCoordinate,const FDMXAttributeName & Attribute,int32 Value)
```

AST · строки 966–1010

```
968 Если (UDMXLibrary* DMXLibrary = ParentLibrary.Get())
970   Если (const FDMXFixtureMatrix* const FixtureMatrixPtr = GetFixtureMatrix())
972     Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(DMXLibrary->GetFName())
973     Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(*GetDisplayName())
975     Объявляет — const int32 DistributedCellIndex = Cache.GetDistributedCellIndex(CellCoordinate);
976     Объявляет — const int32 AbsoluteMatrixStartingChannel = Cache.GetMatrixStartingChannelAbsolute();
977     Объявляет — const int32 AbsoluteCellStartingChannel = AbsoluteMatrixStartingChannel + DistributedCellIndex * Cache.GetCellSize();
980     Объявляет — int32 AttributeOffset = 0;
981     Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : Cache.GetCellAttributes())
983       Если (CellAttribute.Attribute.Name == Attribute)
985         Объявляет — const uint32 SafeValue = FMath::Max(0, Value);
986         Объявляет — TArray<uint8> ByteArray = FDMXConversions::UnsignedInt32ToByteArray(SafeValue, CellAttribute.DataType, CellAttribute.bUseLSBMode);
988         Объявляет — TMap<int32, uint8> DMXChannelToValueMap;
989         Вызывает DMXChannelToValueMap.Reserve(ByteArray.Num())
990         Цикл — for (int32 ByteIndex = 0; ByteIndex < CellAttribute.GetNumChannels(); ByteIndex++)
992           Вызывает DMXChannelToValueMap.Add(AbsoluteCellStartingChannel + AttributeOffset + ByteIndex, ByteArray[ByteIndex])
996         Перебор — for (const FDMXOutputPortSharedRef& OutputPort : DMXLibrary->GetOutputPorts())
998           Вызывает OutputPort->SendDMX(UniverseID, DMXChannelToValueMap)
1001         Возвращает true
1004       Обновляет AttributeOffset операцией += с CellAttribute.GetNumChannels()
1009 Возвращает false
```

<a id="sym-869344"></a>

## UDMXEntityFixturePatch::SendMatrixCellValueWithAttributeMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1012 · function

```
bool UDMXEntityFixturePatch::SendMatrixCellValueWithAttributeMap(const FIntPoint & CellCoordinate,const FDMXAttributeName & Attribute,int32 Value,const TMap<FDMXAttributeName,int32> & InAttributeNameChannelMap)
```

AST · строки 1012–1069

```
1015 Объявляет — const FDMXFixtureMatrix* const FixtureMatrixPtr = GetFixtureMatrix();
1017 Если (!FixtureMatrixPtr)
1019   Возвращает false
1022 Объявляет — const FDMXFixtureMatrix& FixtureMatrix = *FixtureMatrixPtr;
1024 Если (!AreCoordinatesValid(FixtureMatrix, CellCoordinate))
1026   Возвращает false
1029 Если (!ensure(InAttributeNameChannelMap.Num()))
1031   Возвращает false
1034 Объявляет — TMap<int32, uint8> DMXChannelToValueMap;
1035 Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : FixtureMatrix.CellAttributes)
1037   Если (!InAttributeNameChannelMap.Contains(Attribute))
1039     Переходит к следующей итерации — continue;
1042   Объявляет — const int32 FirstChannel = InAttributeNameChannelMap[Attribute];
1043   Объявляет — const int32 LastChannel = FirstChannel + FDMXConversions::GetSizeOfSignalFormat(CellAttribute.DataType) - 1;
1045   Объявляет — TArray<uint8> ByteArr;
1046   Вызывает ByteArr.AddZeroed(4)
1047   Вызывает UDMXEntityFixtureType::IntToBytes(CellAttribute.DataType, CellAttribute.bUseLSBMode, Value, ByteArr.GetData())
1049   Объявляет — int32 ByteOffset = 0;
1050   Цикл — for (int32 Channel = FirstChannel; Channel <= LastChannel; Channel++)
1052     Вызывает DMXChannelToValueMap.Add(Channel, ByteArr[ByteOffset])
1053     Операция — ByteOffset++
1058 Если (UDMXLibrary* DMXLibrary = ParentLibrary.Get())
1060   Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(DMXLibrary->GetFName())
1061   Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(*GetDisplayName())
1062   Перебор — for (const FDMXOutputPortSharedRef& OutputPort : DMXLibrary->GetOutputPorts())
1064     Вызывает OutputPort->SendDMX(UniverseID, DMXChannelToValueMap)
1068 Возвращает true
```

<a id="sym-869345"></a>

## UDMXEntityFixturePatch::SendNormalizedMatrixCellValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1071 · function

```
bool UDMXEntityFixturePatch::SendNormalizedMatrixCellValue(const FIntPoint & CellCoordinate,const FDMXAttributeName & Attribute,float Value)
```

AST · строки 1071–1101

```
1073 Объявляет — const FDMXFixtureMatrix* FixtureMatrixPtr = GetFixtureMatrix();
1075 Если (!FixtureMatrixPtr)
1077   Возвращает false
1080 Объявляет — const FDMXFixtureMatrix& FixtureMatrix = *FixtureMatrixPtr;
1082 Объявляет — const FDMXFixtureCellAttribute* const ExistingAttributePtr = FixtureMatrix.CellAttributes.FindByPredicate([&Attribute](const FDMXFixtureCellAttribute& TestedCellAttribute) { return TestedCellAttribute.Attribute == Attribute; });
1086 Если (ExistingAttributePtr)
1088   Объявляет — const FDMXFixtureCellAttribute& ExistingAttribute = *ExistingAttributePtr;
1090   Записывает в Value значение FMath::Clamp(Value, 0.0f, 1.0f)
1092   Объявляет — const uint32 UnsignedIntValue = FDMXConversions::GetSignalFormatMaxValue(ExistingAttribute.DataType) * Value;
1093   Объявляет — const int32 IntValue = FMath::Clamp(UnsignedIntValue, static_cast<uint32>(0), static_cast<uint32>(TNumericLimits<int32>::Max()));
1095   Вызывает SendMatrixCellValue(CellCoordinate, Attribute, IntValue)
1097   Возвращает true
1100 Возвращает false
```

<a id="sym-869346"></a>

## UDMXEntityFixturePatch::SendNormalizedMatrixCellValue::__anon2f5928910b02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1082 · function

```
UDMXEntityFixturePatch::SendNormalizedMatrixCellValue::__anon2f5928910b02(const FDMXFixtureCellAttribute& TestedCellAttribute)
```

Лямбда AST · строки 1082–1084

```
1082 Захват лямбды — [&Attribute]
1083 Возвращает TestedCellAttribute.Attribute == Attribute
```

<a id="sym-869347"></a>

## UDMXEntityFixturePatch::GetMatrixCellValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1103 · function

```
bool UDMXEntityFixturePatch::GetMatrixCellValues(const FIntPoint & CellCoordinate,TMap<FDMXAttributeName,int32> & ValuePerAttribute)
```

AST · строки 1103–1123

```
1106 Если (!IsTickable())
1108   Вызывает UpdateCache()
1111 Объявляет — const int32 DistributedCellIndex = Cache.GetDistributedCellIndex(CellCoordinate);
1113 Если (DistributedCellIndex != INDEX_NONE)
1115   Если (const TMap<FDMXAttributeName, int32>* RawMatrixAttributeValuesPtr = Cache.GetAllRawMatrixAttributeValuesFromCell(DistributedCellIndex))
1117     Записывает в ValuePerAttribute значение *RawMatrixAttributeValuesPtr
1118     Возвращает true
1122 Возвращает false
```

<a id="sym-869348"></a>

## UDMXEntityFixturePatch::GetNormalizedMatrixCellValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1125 · function

```
bool UDMXEntityFixturePatch::GetNormalizedMatrixCellValues(const FIntPoint & CellCoordinate,TMap<FDMXAttributeName,float> & NormalizedValuePerAttribute)
```

AST · строки 1125–1142

```
1128 Если (!IsTickable())
1130   Вызывает UpdateCache()
1133 Объявляет — const int32 DistributedCellIndex = Cache.GetDistributedCellIndex(CellCoordinate);
1135 Если (const FDMXNormalizedAttributeValueMap* NormalizedMatrixAttributeValuesPtr = Cache.GetAllNormalizedMatrixAttributeValuesFromCell(DistributedCellIndex))
1137   Записывает в NormalizedValuePerAttribute значение NormalizedMatrixAttributeValuesPtr->Map
1138   Возвращает true
1141 Возвращает false
```

<a id="sym-869349"></a>

## UDMXEntityFixturePatch::GetMatrixCellChannelsRelative

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1144 · function

```
bool UDMXEntityFixturePatch::GetMatrixCellChannelsRelative(const FIntPoint & CellCoordinate,TMap<FDMXAttributeName,int32> & AttributeChannelMap)
```

AST · строки 1144–1161

```
1146 Если (Cache.IsFixtureMatrix())
1148   Объявляет — const int32 DistributedCellIndex = Cache.GetDistributedCellIndex(CellCoordinate);
1149   Объявляет — const int32 FirstRelativeMatrixStartingChannel = Cache.GetMatrixStartingChannelAbsolute() - GetStartingChannel() + 1;
1150   Объявляет — const int32 RelativeMatrixStartingChannel = FirstRelativeMatrixStartingChannel + DistributedCellIndex * Cache.GetCellSize();
1152   Объявляет — int32 AttributeOffset = 0;
1153   Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : Cache.GetCellAttributes())
1155     Вызывает AttributeChannelMap.Add(CellAttribute.Attribute.Name, RelativeMatrixStartingChannel + AttributeOffset)
1156     Обновляет AttributeOffset операцией += с CellAttribute.GetNumChannels()
1160 Возвращает true
```

<a id="sym-869350"></a>

## UDMXEntityFixturePatch::GetMatrixCellChannelsAbsolute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1163 · function

```
bool UDMXEntityFixturePatch::GetMatrixCellChannelsAbsolute(const FIntPoint & CellCoordinate,TMap<FDMXAttributeName,int32> & AttributeChannelMap)
```

AST · строки 1163–1182

```
1165 Если (Cache.IsFixtureMatrix())
1167   Объявляет — const int32 DistributedCellIndex = Cache.GetDistributedCellIndex(CellCoordinate);
1168   Объявляет — const int32 FirstAbsoluteMatrixStartingChannel = Cache.GetMatrixStartingChannelAbsolute();
1169   Объявляет — const int32 AbsoluteMatrixStartingChannel = FirstAbsoluteMatrixStartingChannel + DistributedCellIndex * Cache.GetCellSize();
1171   Объявляет — int32 AttributeOffset = 0;
1172   Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : Cache.GetCellAttributes())
1174     Вызывает AttributeChannelMap.Add(CellAttribute.Attribute.Name, AbsoluteMatrixStartingChannel + AttributeOffset)
1175     Обновляет AttributeOffset операцией += с CellAttribute.GetNumChannels()
1178   Возвращает true
1181 Возвращает false
```

<a id="sym-869351"></a>

## UDMXEntityFixturePatch::GetMatrixCellChannelsAbsoluteWithValidation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1184 · function

```
bool UDMXEntityFixturePatch::GetMatrixCellChannelsAbsoluteWithValidation(const FIntPoint & InCellCoordinate,TMap<FDMXAttributeName,int32> & OutAttributeChannelMap)
```

AST · строки 1184–1192

```
1186 Если (Cache.IsFixtureMatrix())
1188   Возвращает GetMatrixCellChannelsAbsolute(InCellCoordinate, OutAttributeChannelMap)
1191 Возвращает false
```

<a id="sym-869352"></a>

## UDMXEntityFixturePatch::GetMatrixProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1194 · function

```
bool UDMXEntityFixturePatch::GetMatrixProperties(FDMXFixtureMatrix & MatrixProperties) const
```

AST · строки 1194–1215

```
1196 Если (!ParentFixtureTypeTemplate)
1198   Возвращает false
1201 Объявляет — const FDMXFixtureMode* ModePtr = GetActiveMode();
1202 Если (!ModePtr)
1204   Возвращает false
1207 Если (!ModePtr->bFixtureMatrixEnabled)
1209   Возвращает false
1212 Записывает в MatrixProperties значение ModePtr->FixtureMatrixConfig
1214 Возвращает true
```

<a id="sym-869353"></a>

## UDMXEntityFixturePatch::GetCellAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1217 · function

```
bool UDMXEntityFixturePatch::GetCellAttributes(TArray<FDMXAttributeName> & CellAttributeNames)
```

AST · строки 1217–1227

```
1219 Если (Cache.IsFixtureMatrix())
1221   Записывает в CellAttributeNames значение Cache.GetCellAttributeNames()
1223   Возвращает CellAttributeNames.Num() > 0
1226 Возвращает false
```

<a id="sym-869354"></a>

## UDMXEntityFixturePatch::GetMatrixCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1229 · function

```
bool UDMXEntityFixturePatch::GetMatrixCell(const FIntPoint & CellCoordinate,FDMXCell & OutCell)
```

AST · строки 1229–1244

```
1231 Если (Cache.IsFixtureMatrix())
1233   Объявляет — const int32 DistributedCellIndex = Cache.GetDistributedCellIndex(CellCoordinate);
1234   Если (DistributedCellIndex != INDEX_NONE)
1236     Записывает в OutCell.Coordinate значение CellCoordinate
1237     Записывает в OutCell.CellID значение DistributedCellIndex + 1
1239     Возвращает true
1243 Возвращает false
```

<a id="sym-869355"></a>

## UDMXEntityFixturePatch::GetAllMatrixCells

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1246 · function

```
bool UDMXEntityFixturePatch::GetAllMatrixCells(TArray<FDMXCell> & Cells)
```

AST · строки 1246–1282

```
1248 Вызывает Cells.Reset()
1250 Если (Cache.IsFixtureMatrix())
1252   Объявляет — const int32 NumXCells = Cache.GetMatrixNumXCells();
1253   Объявляет — const int32 NumYCells = Cache.GetMatrixNumYCells();
1255   Цикл — for (int32 CellIndexY = 0; CellIndexY < NumYCells; CellIndexY++)
1257     Цикл — for (int32 CellIndexX = 0; CellIndexX < NumXCells; CellIndexX++)
1259       Объявляет — FIntPoint CellCoordinate;
1260       Записывает в CellCoordinate.X значение CellIndexX
1261       Записывает в CellCoordinate.Y значение CellIndexY
1263       Объявляет — const int32 DistributedCellIndex = Cache.GetDistributedCellIndex(CellIndexY * NumXCells + CellIndexX);
1264       Если (DistributedCellIndex == INDEX_NONE)
1266         Вызывает Cells.Reset()
1267         Возвращает false
1270       Объявляет — FDMXCell Cell;
1271       Записывает в Cell.Coordinate значение CellCoordinate
1272       Записывает в Cell.CellID значение DistributedCellIndex + 1
1274       Вызывает Cells.Add(Cell)
1278   Возвращает true
1281 Возвращает false
```

<a id="sym-869356"></a>

## UDMXEntityFixturePatch::SendResetDataToAllAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1284 · function

```
void UDMXEntityFixturePatch::SendResetDataToAllAttributes(bool bUseDefaultValues)
```

AST · строки 1284–1354

```
1286 Объявляет — UDMXLibrary* DMXLibrary = GetParentLibrary();
1287 Объявляет — const FDMXFixtureMode* ModePtr = GetActiveMode();
1288 Если (!DMXLibrary || !ModePtr)
1290   Завершает вызов без значения
1294 Объявляет — TMap<int32, uint8> DMXChannelToValueMap;
1295 Перебор — for (const FDMXFixtureFunction& Function : ModePtr->Functions)
1297   Объявляет — const FDMXAttributeName& FunctionAttribute = Function.Attribute;
1299   Объявляет — const int32 LastFunctionChannel = Function.Channel + Function.GetNumChannels() - 1;
1300   Объявляет — const bool bLastChannelExceedsChannelSpan = LastFunctionChannel > ModePtr->ChannelSpan;
1301   Объявляет — const bool bLastChannelExceedsUniverseSize = LastFunctionChannel + GetStartingChannel() - 1 > DMX_MAX_ADDRESS;
1303   Если (!bLastChannelExceedsChannelSpan && !bLastChannelExceedsUniverseSize)
1305     Объявляет — const int32 Channel = Function.Channel + GetStartingChannel() - 1;
1307     Объявляет — uint32 Value = bUseDefaultValues ? Function.DefaultValue : 0;
1308     Объявляет — uint8* ChannelValueBytes = reinterpret_cast<uint8*>(&Value);
1309     Вызывает UDMXEntityFixtureType::FunctionValueToBytes(Function, Value, ChannelValueBytes)
1311     Объявляет — const uint8 NumBytesInSignalFormat = FDMXConversions::GetSizeOfSignalFormat(Function.DataType);
1312     Цикл — for (uint8 ChannelIt = 0; ChannelIt < NumBytesInSignalFormat; ++ChannelIt)
1314       Вызывает DMXChannelToValueMap.Add(Channel + ChannelIt, ChannelValueBytes[ChannelIt])
1320 Объявляет — const FDMXFixtureMatrix* const FixtureMatrixPtr = GetFixtureMatrix();
1321 Если (FixtureMatrixPtr)
1323   Объявляет — TArray<FDMXCell> MatrixCells;
1324   Вызывает GetAllMatrixCells(MatrixCells)
1326   Перебор — for (const FDMXCell& MatrixCell : MatrixCells)
1328     Объявляет — const int32 DistributedCellIndex = Cache.GetDistributedCellIndex(MatrixCell.Coordinate);
1329     Объявляет — const int32 AbsoluteMatrixStartingChannel = Cache.GetMatrixStartingChannelAbsolute();
1330     Объявляет — const int32 AbsoluteCellStartingChannel = AbsoluteMatrixStartingChannel + DistributedCellIndex * Cache.GetCellSize();
1332     Объявляет — int32 AttributeOffset = 0;
1333     Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : Cache.GetCellAttributes())
1335       Объявляет — const uint32 Value = bUseDefaultValues ? CellAttribute.DefaultValue : 0;
1336       Объявляет — const TArray<uint8> ByteArray = FDMXConversions::UnsignedInt32ToByteArray(Value, CellAttribute.DataType, CellAttribute.bUseLSBMode);
1338       Вызывает DMXChannelToValueMap.Reserve(ByteArray.Num())
1339       Цикл — for (int32 ByteIndex = 0; ByteIndex < CellAttribute.GetNumChannels(); ByteIndex++)
1341         Вызывает DMXChannelToValueMap.Add(AbsoluteCellStartingChannel + AttributeOffset + ByteIndex, ByteArray[ByteIndex])
1344       Обновляет AttributeOffset операцией += с CellAttribute.GetNumChannels()
1350 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : DMXLibrary->GetOutputPorts())
1352   Вызывает OutputPort->SendDMX(UniverseID, DMXChannelToValueMap)
```

<a id="sym-869357"></a>

## UDMXEntityFixturePatch::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1356 · function

```
void UDMXEntityFixturePatch::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

AST · строки 1356–1365

```
1358 Если (ParentFixtureTypeTemplate == FixtureType)
1360   Вызывает ValidateActiveMode()
1361   Вызывает RebuildCache()
1363   Вызывает OnFixturePatchChangedDelegate.Broadcast(this)
```

<a id="sym-869358"></a>

## UDMXEntityFixturePatch::GetFixtureMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1367 · function

```
const FDMXFixtureMatrix * UDMXEntityFixturePatch::GetFixtureMatrix() const
```

AST · строки 1367–1381

```
1369 Если (ParentFixtureTypeTemplate)
1371   Если (const FDMXFixtureMode* ModePtr = GetActiveMode())
1373     Если (ModePtr->bFixtureMatrixEnabled)
1375       Возвращает &ModePtr->FixtureMatrixConfig
1380 Возвращает nullptr
```

<a id="sym-869359"></a>

## UDMXEntityFixturePatch::AreCoordinatesValid

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatch.cpp, строка 1383 · function

```
bool UDMXEntityFixturePatch::AreCoordinatesValid(const FDMXFixtureMatrix & FixtureMatrix,const FIntPoint & Coordinate,bool bLogged)
```

AST · строки 1383–1399

```
1385 Объявляет — bool bValidX = Coordinate.X < FixtureMatrix.XCells && Coordinate.X >= 0;
1386 Объявляет — bool bValidY = Coordinate.Y < FixtureMatrix.YCells && Coordinate.Y >= 0;
1388 Если (bValidX && bValidY)
1390   Возвращает true
1393 Если (bLogged)
1395   Вызывает UE_LOGF(DMXEntityFixturePatchLog, Error, "Invalid X Coordinate for patch (requested %d, expected in range 0-%d).", Coordinate.X, FixtureMatrix.XCells - 1)
1398 Возвращает false
```

<a id="sym-869360"></a>

## FDMXEntityFixturePatchCache::FDMXEntityFixturePatchCache

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 10 · function

```
FDMXEntityFixturePatchCache::FDMXEntityFixturePatchCache()
```

AST · строки 10–18

```
11 Инициализирует — : bValid(false) , bFixtureMatrix(false) , DataIndex(0) , DataSize(0) , MatrixOffset(0) , NumCells(0) , CellDataSize(0)
18 Пустое тело функции.
```

<a id="sym-869361"></a>

## FDMXEntityFixturePatchCache::FDMXEntityFixturePatchCache

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 20 · function

```
FDMXEntityFixturePatchCache::FDMXEntityFixturePatchCache(int32 InStartingChannel,const FDMXFixtureMode * InActiveModePtr,const FDMXFixtureMatrix * InFixtureMatrixPtr)
```

AST · строки 20–119

```
21 Инициализирует — : bValid(true) , bFixtureMatrix(false) , DataIndex(InStartingChannel - 1) , DataSize(0) , MatrixOffset(0) , NumCells(0) , CellDataSize(0)
30 Если (DataIndex < 0 || DataIndex > DMX_UNIVERSE_SIZE - 1)
32   Записывает в bValid значение false
33   Завершает вызов без значения
37 Если (!InActiveModePtr)
39   Записывает в bValid значение false
40   Завершает вызов без значения
44 Если (InActiveModePtr && InFixtureMatrixPtr && InActiveModePtr->Functions.Num() == 0 && InFixtureMatrixPtr->CellAttributes.Num() == 0)
49   Записывает в bValid значение false
50   Завершает вызов без значения
54 Записывает в Mode значение *InActiveModePtr
57 Если (InFixtureMatrixPtr && InFixtureMatrixPtr->CellAttributes.Num() > 0)
60   Записывает в FixtureMatrix значение *InFixtureMatrixPtr
61   Записывает в bFixtureMatrix значение true
64   Записывает в MatrixOffset значение FixtureMatrix.FirstCellChannel - 1
67   Записывает в NumCells значение FixtureMatrix.XCells * FixtureMatrix.YCells
70   Записывает в CellDataSize значение [this]() { int32 OutCellDataSize = 0; for (const FDMXFixtureCellAttribute& CellAttribute : FixtureMatrix.CellAttributes) { OutCellDataSize += CellAttribute.GetNumChannels(); } return OutCellDataSize; }()
81   Объявляет — TArray<int32> UnorderedCellIndicies;
82   Цикл — for (int32 IndexCell = 0; IndexCell < NumCells; IndexCell++)
84     Вызывает UnorderedCellIndicies.Add(IndexCell)
86   Вызывает FDMXRuntimeUtils::PixelMappingDistributionSort(FixtureMatrix.PixelMappingDistribution, FixtureMatrix.XCells, FixtureMatrix.YCells, UnorderedCellIndicies, OrderedCellIndicies)
90 Записывает в DataSize значение [this, InActiveModePtr]() { // We know functions are consecutive in front of the matrix int32 OutDataSize = 0; for (const FDMXFixtureFunction& Function : Mode.Functions) { OutDataSize += Function.GetNumChannels(); } // Append the matrix if (bFixtureMatrix) { OutDataSize = FMath::Max(OutDataSize, MatrixOffset); OutDataSize += FixtureMatrix.XCells * FixtureMatrix.YCells * CellDataSize; } // Evaluate manual channel span if (!InActiveModePtr->bAutoChannelSpan) { OutDataSize = FMath::Max(OutDataSize, InActiveModePtr->ChannelSpan); } // Clamp DataSize to not exceed DMX_UNIVERSE_SIZE constexpr int32 DMXIndexMax = DMX_UNIVERSE_SIZE - 1; const int32 LastDataIndex = DataIndex + OutDataSize - 1; OutDataSize = LastDataIndex > DMXIndexMax ? OutDataSize : LastDataIndex - DataIndex + 1; return OutDataSize; }()
```

<a id="sym-869362"></a>

## FDMXEntityFixturePatchCache::FDMXEntityFixturePatchCache::__anon112004050102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 71 · function

```
FDMXEntityFixturePatchCache::FDMXEntityFixturePatchCache::__anon112004050102()
```

Лямбда AST · строки 71–78

```
70 Захват лямбды — [this]
72 Объявляет — int32 OutCellDataSize = 0;
73 Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : FixtureMatrix.CellAttributes)
75   Обновляет OutCellDataSize операцией += с CellAttribute.GetNumChannels()
77 Возвращает OutCellDataSize
```

<a id="sym-869363"></a>

## FDMXEntityFixturePatchCache::FDMXEntityFixturePatchCache::__anon112004050202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 91 · function

```
FDMXEntityFixturePatchCache::FDMXEntityFixturePatchCache::__anon112004050202()
```

Лямбда AST · строки 91–118

```
90 Захват лямбды — [this, InActiveModePtr]
93 Объявляет — int32 OutDataSize = 0;
94 Перебор — for (const FDMXFixtureFunction& Function : Mode.Functions)
96   Обновляет OutDataSize операцией += с Function.GetNumChannels()
100 Если (bFixtureMatrix)
102   Записывает в OutDataSize значение FMath::Max(OutDataSize, MatrixOffset)
103   Обновляет OutDataSize операцией += с FixtureMatrix.XCells * FixtureMatrix.YCells * CellDataSize
107 Если (!InActiveModePtr->bAutoChannelSpan)
109   Записывает в OutDataSize значение FMath::Max(OutDataSize, InActiveModePtr->ChannelSpan)
113 Объявляет — constexpr int32 DMXIndexMax = DMX_UNIVERSE_SIZE - 1;
114 Объявляет — const int32 LastDataIndex = DataIndex + OutDataSize - 1;
115 Записывает в OutDataSize значение LastDataIndex > DMXIndexMax ? OutDataSize : LastDataIndex - DataIndex + 1
117 Возвращает OutDataSize
```

<a id="sym-869364"></a>

## FDMXEntityFixturePatchCache::InputDMXSignal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 121 · function

```
bool FDMXEntityFixturePatchCache::InputDMXSignal(const FDMXSignalSharedPtr & DMXSignal)
```

AST · строки 121–203

```
123 Если (bValid && DMXSignal.IsValid())
126   Если (CachedDMXValues.Num() < DataSize || FMemory::Memcmp(CachedDMXValues.GetData(), &DMXSignal->ChannelData[DataIndex], DataSize) != 0)
130     Записывает в CachedDMXValues значение TArray<uint8>(&DMXSignal->ChannelData[DataIndex], DataSize)
133     Вызывает CachedRawValuesPerAttribute.Reset()
134     Вызывает CachedNormalizedValuesPerAttribute.Map.Reset()
136     Перебор — for (const FDMXFixtureFunction& Function : Mode.Functions)
138       Объявляет — const int32 FunctionStartIndex = Function.Channel - 1;
139       Объявляет — const int32 FunctionLastIndex = FunctionStartIndex + Function.GetNumChannels() - 1;
140       Если (FunctionLastIndex >= CachedDMXValues.Num())
142         Выходит из ближайшего цикла или switch — break;
145       Объявляет — const uint32 IntValue = UDMXEntityFixtureType::BytesToFunctionValue(Function, CachedDMXValues.GetData() + FunctionStartIndex);
146       Вызывает CachedRawValuesPerAttribute.Add(Function.Attribute, IntValue)
148       Объявляет — const float NormalizedValue = (float)IntValue / (float)FDMXConversions::GetSignalFormatMaxValue(Function.DataType);
149       Вызывает CachedNormalizedValuesPerAttribute.Map.Add(Function.Attribute, NormalizedValue)
153     Вызывает CachedRawValuesPerMatrixCell.Reset()
154     Вызывает CachedNormalizedValuesPerMatrixCell.Reset()
156     Объявляет — int32 CurrentCellDataIndex = MatrixOffset;
157     Цикл — for (int32 CellIndex = 0; CellIndex < NumCells; CellIndex++)
159       Объявляет — TMap<FDMXAttributeName, int32> CellAttributeToRawValueMap;
160       Вызывает CellAttributeToRawValueMap.Reserve(FixtureMatrix.CellAttributes.Num())
162       Объявляет — FDMXNormalizedAttributeValueMap CellAttributeTNormalizedValueMap;
163       Вызывает CellAttributeTNormalizedValueMap.Map.Reserve(FixtureMatrix.CellAttributes.Num())
166       Объявляет — int32 CurrentAttributeOffset = 0;
167       Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : FixtureMatrix.CellAttributes)
169         Объявляет — const uint8 AttributeDataSize = CellAttribute.GetNumChannels();
171         Объявляет — const int32 FirstAttributeDataIndex = CurrentCellDataIndex + CurrentAttributeOffset;
172         Объявляет — const int32 LastAttributeDataIndex = CurrentCellDataIndex + CurrentAttributeOffset + AttributeDataSize - 1;
174         Если (CachedDMXValues.IsValidIndex(FirstAttributeDataIndex) && CachedDMXValues.IsValidIndex(LastAttributeDataIndex))
176           Объявляет — const uint32 IntValue = UDMXEntityFixtureType::BytesToInt(CellAttribute.DataType, CellAttribute.bUseLSBMode, CachedDMXValues.GetData() + FirstAttributeDataIndex);
177           Вызывает CellAttributeToRawValueMap.Add(CellAttribute.Attribute.Name, IntValue)
179           Объявляет — const float NormalizedValue = (float)IntValue / (float)FDMXConversions::GetSignalFormatMaxValue(CellAttribute.DataType);
180           Вызывает CellAttributeTNormalizedValueMap.Map.Add(CellAttribute.Attribute.Name, NormalizedValue)
183           Обновляет CurrentAttributeOffset операцией += с AttributeDataSize
185         Иначе
187           Выходит из ближайшего цикла или switch — break;
191       Вызывает CachedRawValuesPerMatrixCell.Add(MoveTemp(CellAttributeToRawValueMap))
192       Вызывает CachedNormalizedValuesPerMatrixCell.Add(MoveTemp(CellAttributeTNormalizedValueMap))
195       Обновляет CurrentCellDataIndex операцией += с CellDataSize
198     Возвращает true
202 Возвращает false
```

<a id="sym-869365"></a>

## FDMXEntityFixturePatchCache::Reset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 205 · function

```
void FDMXEntityFixturePatchCache::Reset()
```

AST · строки 205–217

```
207 Если (bValid)
209   Вызывает CachedDMXValues.Reset()
211   Вызывает CachedRawValuesPerAttribute.Reset()
212   Вызывает CachedNormalizedValuesPerAttribute.Map.Reset()
214   Вызывает CachedRawValuesPerMatrixCell.Reset()
215   Вызывает CachedNormalizedValuesPerMatrixCell.Reset()
```

<a id="sym-869366"></a>

## FDMXEntityFixturePatchCache::Modulate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 219 · function

```
void FDMXEntityFixturePatchCache::Modulate(UDMXEntityFixturePatch * FixturePatch,UDMXModulator * Modulator)
```

AST · строки 219–232

```
221 Если (IsValid(Modulator))
224   Вызывает Modulator->Modulate(FixturePatch, CachedNormalizedValuesPerAttribute.Map, CachedNormalizedValuesPerAttribute.Map)
227   Если (bFixtureMatrix)
229     Вызывает Modulator->ModulateMatrix(FixturePatch, CachedNormalizedValuesPerMatrixCell, CachedNormalizedValuesPerMatrixCell)
```

<a id="sym-869367"></a>

## FDMXEntityFixturePatchCache::GetRawAttributeValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 234 · function

```
const int32 * FDMXEntityFixturePatchCache::GetRawAttributeValue(const FDMXAttributeName & AttributeName) const
```

AST · строки 234–242

```
236 Если (bValid)
238   Возвращает CachedRawValuesPerAttribute.Find(AttributeName)
241 Возвращает nullptr
```

<a id="sym-869368"></a>

## FDMXEntityFixturePatchCache::GetAllRawAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 244 · function

```
const TMap<FDMXAttributeName,int32> * FDMXEntityFixturePatchCache::GetAllRawAttributeValues() const
```

AST · строки 244–252

```
246 Если (bValid)
248   Возвращает &CachedRawValuesPerAttribute
251 Возвращает nullptr
```

<a id="sym-869369"></a>

## FDMXEntityFixturePatchCache::GetNormalizedAttributeValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 254 · function

```
const float * FDMXEntityFixturePatchCache::GetNormalizedAttributeValue(const FDMXAttributeName & AttributeName) const
```

AST · строки 254–262

```
256 Если (bValid)
258   Возвращает CachedNormalizedValuesPerAttribute.Map.Find(AttributeName)
261 Возвращает nullptr
```

<a id="sym-869370"></a>

## FDMXEntityFixturePatchCache::GetAllNormalizedAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 264 · function

```
const FDMXNormalizedAttributeValueMap * FDMXEntityFixturePatchCache::GetAllNormalizedAttributeValues() const
```

AST · строки 264–272

```
266 Если (bValid)
268   Возвращает &CachedNormalizedValuesPerAttribute
271 Возвращает nullptr
```

<a id="sym-869371"></a>

## FDMXEntityFixturePatchCache::GetDistributedCellIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 274 · function

```
int32 FDMXEntityFixturePatchCache::GetDistributedCellIndex(const FIntPoint & CellCoordinate) const
```

AST · строки 274–287

```
276 Если (bFixtureMatrix)
278   Объявляет — const int32 CellIndex = FixtureMatrix.XCells * CellCoordinate.Y + CellCoordinate.X;
279   Объявляет — const int32 DistributedCellIndex = GetDistributedCellIndex(CellIndex);
281   Если (OrderedCellIndicies.IsValidIndex(CellIndex))
283     Возвращает OrderedCellIndicies[CellIndex]
286 Возвращает INDEX_NONE
```

<a id="sym-869372"></a>

## FDMXEntityFixturePatchCache::GetDistributedCellIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 289 · function

```
int32 FDMXEntityFixturePatchCache::GetDistributedCellIndex(int32 CellIndex) const
```

AST · строки 289–300

```
291 Если (bFixtureMatrix)
293   Если (OrderedCellIndicies.IsValidIndex(CellIndex))
295     Возвращает OrderedCellIndicies[CellIndex]
299 Возвращает INDEX_NONE
```

<a id="sym-869373"></a>

## FDMXEntityFixturePatchCache::GetRawMatrixAttributeValueFromCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 302 · function

```
const int32 * FDMXEntityFixturePatchCache::GetRawMatrixAttributeValueFromCell(int32 CellIndex,const FDMXAttributeName & AttributeName) const
```

AST · строки 302–310

```
304 Если (bValid && CachedRawValuesPerMatrixCell.IsValidIndex(CellIndex))
306   Возвращает CachedRawValuesPerMatrixCell[CellIndex].Find(AttributeName)
309 Возвращает nullptr
```

<a id="sym-869374"></a>

## FDMXEntityFixturePatchCache::GetAllRawMatrixAttributeValuesFromCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 312 · function

```
const TMap<FDMXAttributeName,int32> * FDMXEntityFixturePatchCache::GetAllRawMatrixAttributeValuesFromCell(int32 CellIndex) const
```

AST · строки 312–320

```
314 Если (bValid && CachedRawValuesPerMatrixCell.IsValidIndex(CellIndex))
316   Возвращает &CachedRawValuesPerMatrixCell[CellIndex]
319 Возвращает nullptr
```

<a id="sym-869375"></a>

## FDMXEntityFixturePatchCache::GetAllRawMatrixAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 322 · function

```
const TArray<TMap<FDMXAttributeName,int32>> * FDMXEntityFixturePatchCache::GetAllRawMatrixAttributeValues() const
```

AST · строки 322–330

```
324 Если (bValid)
326   Возвращает &CachedRawValuesPerMatrixCell
329 Возвращает nullptr
```

<a id="sym-869376"></a>

## FDMXEntityFixturePatchCache::GetNormalizedMatrixAttributeValueFromCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 332 · function

```
const float * FDMXEntityFixturePatchCache::GetNormalizedMatrixAttributeValueFromCell(int32 CellIndex,const FDMXAttributeName & AttributeName) const
```

AST · строки 332–340

```
334 Если (bValid && CachedNormalizedValuesPerMatrixCell.IsValidIndex(CellIndex))
336   Возвращает CachedNormalizedValuesPerMatrixCell[CellIndex].Map.Find(AttributeName)
339 Возвращает nullptr
```

<a id="sym-869377"></a>

## FDMXEntityFixturePatchCache::GetAllNormalizedMatrixAttributeValuesFromCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 342 · function

```
const FDMXNormalizedAttributeValueMap * FDMXEntityFixturePatchCache::GetAllNormalizedMatrixAttributeValuesFromCell(int32 CellIndex) const
```

AST · строки 342–350

```
344 Если (bValid && CachedNormalizedValuesPerMatrixCell.IsValidIndex(CellIndex))
346   Возвращает &CachedNormalizedValuesPerMatrixCell[CellIndex]
349 Возвращает nullptr
```

<a id="sym-869378"></a>

## FDMXEntityFixturePatchCache::GetAllNormalizedMatrixAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 352 · function

```
const TArray<FDMXNormalizedAttributeValueMap> * FDMXEntityFixturePatchCache::GetAllNormalizedMatrixAttributeValues() const
```

AST · строки 352–360

```
354 Если (bValid)
356   Возвращает &CachedNormalizedValuesPerMatrixCell
359 Возвращает nullptr
```

<a id="sym-869379"></a>

## FDMXEntityFixturePatchCache::GetAttributeNames

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 362 · function

```
TArray<FDMXAttributeName> FDMXEntityFixturePatchCache::GetAttributeNames() const
```

AST · строки 362–374

```
364 Объявляет — TArray<FDMXAttributeName> AttributeNames;
365 Если (bValid)
367   Перебор — for (const FDMXFixtureFunction& Function : Mode.Functions)
369     Вызывает AttributeNames.Add(Function.Attribute.Name)
373 Возвращает AttributeNames
```

<a id="sym-869380"></a>

## FDMXEntityFixturePatchCache::GetCellAttributeNames

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixturePatchCache.cpp, строка 376 · function

```
TArray<FDMXAttributeName> FDMXEntityFixturePatchCache::GetCellAttributeNames() const
```

AST · строки 376–390

```
378 Объявляет — TArray<FDMXAttributeName> MatrixAttributeNames;
379 Если (bValid)
381   Вызывает MatrixAttributeNames.Reserve(FixtureMatrix.CellAttributes.Num())
383   Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : FixtureMatrix.CellAttributes)
385     Вызывает MatrixAttributeNames.Add(CellAttribute.Attribute.Name)
389 Возвращает MatrixAttributeNames
```

<a id="sym-869381"></a>

## FDMXFixtureFunction::PostSerialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 20 · function

```
void FDMXFixtureFunction::PostSerialize(const FArchive & Ar)
```

AST · строки 20–35

```
22 Ветка препроцессора — #if WITH_EDITOR
23   Если (Ar.IsLoading())
25     Вызывает UpdatePhysicalDefaultValue()
28     Если (Ar.CustomVer(FDMXRuntimeMainStreamObjectVersion::GUID) < FDMXRuntimeMainStreamObjectVersion::DMXUpgradeFixtureFunctionsToUsePhysicalProperties)
30       Объявляет — using namespace UE::DMX;
31       Вызывает FDMXAttributeToDefaultPhyiscalProperties::ResetToDefaultPhysicalProperties(*this)
```

<a id="sym-869382"></a>

## FDMXFixtureFunction::GetLastChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 37 · function

```
int32 FDMXFixtureFunction::GetLastChannel() const
```

AST · строки 37–40

```
39 Возвращает Channel + GetNumChannels() - 1
```

<a id="sym-869383"></a>

## FDMXFixtureFunction::SetPhysicalDefaultValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 43 · function

```
void FDMXFixtureFunction::SetPhysicalDefaultValue(double InPhysicalDefaultValue)
```

AST · строки 43–56

```
45 Объявляет — const double PhysicalMin = FMath::Min(PhysicalFrom, PhysicalTo);
46 Объявляет — const double PhysicalMax = FMath::Max(PhysicalFrom, PhysicalTo);
48 Записывает в PhysicalDefaultValue значение FMath::Clamp(InPhysicalDefaultValue, PhysicalMin, PhysicalMax)
50 Объявляет — const double PhysicalValueRange = PhysicalTo > PhysicalFrom ? PhysicalTo - PhysicalFrom : PhysicalFrom - PhysicalTo;
51 Объявляет — const double RelativePhysicalDefaultValue = PhysicalDefaultValue > PhysicalFrom ? PhysicalDefaultValue - PhysicalFrom : PhysicalFrom - PhysicalDefaultValue;
52 Объявляет — const double NormalizedPhysicalDefaultValue = FMath::IsNearlyZero(PhysicalValueRange) ? 0.0 : RelativePhysicalDefaultValue / PhysicalValueRange;
54 Объявляет — const uint32 MaxValue = FDMXConversions::GetSignalFormatMaxValue(DataType);
55 Записывает в DefaultValue значение FMath::Lerp(0, MaxValue, NormalizedPhysicalDefaultValue)
```

<a id="sym-869384"></a>

## FDMXFixtureFunction::SetPhysicalValueRange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 60 · function

```
void FDMXFixtureFunction::SetPhysicalValueRange(double InPhysicalFrom,double InPhysicalTo)
```

AST · строки 60–73

```
62 Объявляет — const double PhysicalValueRange = PhysicalTo > PhysicalFrom ? PhysicalTo - PhysicalFrom : PhysicalFrom - PhysicalTo;
63 Объявляет — const double RelativePhysicalDefaultValue = PhysicalDefaultValue > PhysicalFrom ? PhysicalDefaultValue - PhysicalFrom : PhysicalFrom - PhysicalDefaultValue;
64 Объявляет — const double NormalizedPhysicalDefaultValue = FMath::IsNearlyZero(PhysicalValueRange) ? 0.0 : RelativePhysicalDefaultValue / PhysicalValueRange;
66 Записывает в PhysicalFrom значение InPhysicalFrom
67 Записывает в PhysicalTo значение InPhysicalTo
69 Объявляет — const double NewPhysicalDefaultValue = FMath::Lerp(PhysicalFrom, PhysicalTo, NormalizedPhysicalDefaultValue);
72 Вызывает SetPhysicalDefaultValue(NewPhysicalDefaultValue)
```

<a id="sym-869385"></a>

## FDMXFixtureFunction::UpdatePhysicalDefaultValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 77 · function

```
void FDMXFixtureFunction::UpdatePhysicalDefaultValue()
```

AST · строки 77–88

```
79 Объявляет — const uint32 MaxValue = FDMXConversions::GetSignalFormatMaxValue(DataType);
80 Объявляет — const double NormalizedDefaultValue = static_cast<double>(DefaultValue) / MaxValue;
82 Объявляет — const double NewPhysicalValue = FMath::Lerp(PhysicalFrom, PhysicalTo, NormalizedDefaultValue);
84 Объявляет — constexpr double Tolerance = 0.01;
85 Объявляет — const double RoundedPhysicalValue = FMath::RoundToDouble(NewPhysicalValue / Tolerance) * Tolerance;
87 Записывает в PhysicalDefaultValue значение RoundedPhysicalValue
```

<a id="sym-869386"></a>

## FDMXFixtureMatrix::FDMXFixtureMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 91 · function

```
FDMXFixtureMatrix::FDMXFixtureMatrix()
```

AST · строки 91–97

```
94 Объявляет — FDMXFixtureCellAttribute RedCellAttribute;
95 Записывает в RedCellAttribute.Attribute значение FName("Red")
96 Записывает в CellAttributes значение { RedCellAttribute }
```

<a id="sym-869387"></a>

## FDMXFixtureMatrix::GetNumChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 99 · function

```
int32 FDMXFixtureMatrix::GetNumChannels() const
```

AST · строки 99–108

```
101 Объявляет — int32 NumChannelsPerCell = 0;
102 Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : CellAttributes)
104   Обновляет NumChannelsPerCell операцией += с CellAttribute.GetNumChannels()
107 Возвращает XCells * YCells * NumChannelsPerCell
```

<a id="sym-869388"></a>

## FDMXFixtureMatrix::GetLastChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 110 · function

```
int32 FDMXFixtureMatrix::GetLastChannel() const
```

AST · строки 110–125

```
112 Объявляет — const int32 NumCells = XCells * YCells;
113 Если (NumCells == 0)
115   Возвращает FirstCellChannel
118 Объявляет — int32 NumChannelsPerCell = 0;
119 Перебор — for (const FDMXFixtureCellAttribute& Attribute : CellAttributes)
121   Обновляет NumChannelsPerCell операцией += с Attribute.GetNumChannels()
124 Возвращает FirstCellChannel + NumCells * NumChannelsPerCell - 1
```

<a id="sym-869389"></a>

## FDMXFixtureMode::AddOrInsertFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 128 · function

```
int32 FDMXFixtureMode::AddOrInsertFunction(int32 IndexOfFunction,FDMXFixtureFunction InFunction)
```

AST · строки 128–156

```
131 Объявляет — int32 Index = 0;
132 Объявляет — FDMXFixtureFunction FunctionToAdd = InFunction;
135 Объявляет — uint8 DataTypeBytes = FDMXConversions::GetSizeOfSignalFormat(InFunction.DataType);
136 Записывает в FunctionToAdd.Channel значение InFunction.Channel + DataTypeBytes
138 Если (Functions.IsValidIndex(IndexOfFunction + 1))
140   Записывает в Index значение Functions.Insert(InFunction, IndexOfFunction + 1)
143   Цикл — for (int32 FunctionIndex = Index + 1; FunctionIndex < Functions.Num(); FunctionIndex++)
145     Объявляет — FDMXFixtureFunction& Function = Functions[FunctionIndex];
146     Записывает в Function.Channel значение Function.Channel + DataTypeBytes
149 Иначе
151   Записывает в InFunction.Channel значение Functions.Num() > 0 ? Functions.Last().Channel + Functions.Last().GetNumChannels() : 1
152   Записывает в Index значение Functions.Add(InFunction)
155 Возвращает Index
```

<a id="sym-869390"></a>

## UDMXEntityFixtureType::UDMXEntityFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 162 · function

```
UDMXEntityFixtureType::UDMXEntityFixtureType()
```

AST · строки 162–163

```
163 Пустое тело функции.
```

<a id="sym-869391"></a>

## UDMXEntityFixtureType::CreateFixtureTypeInLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 165 · function

```
UDMXEntityFixtureType * UDMXEntityFixtureType::CreateFixtureTypeInLibrary(FDMXEntityFixtureTypeConstructionParams ConstructionParams,const FString & DesiredName,bool bMarkDMXLibraryDirty)
```

AST · строки 165–204

```
167 Объявляет — UDMXLibrary* ParentDMXLibrary = ConstructionParams.ParentDMXLibrary;
168 Если (ensureMsgf(IsValid(ConstructionParams.ParentDMXLibrary), TEXT("Create New Fixture Type cannot create Fixture Type when Parent Library is null.")))
170   Ветка препроцессора — #if WITH_EDITOR
171     Если (bMarkDMXLibraryDirty)
173       Вызывает ParentDMXLibrary->Modify()
174       Вызывает ParentDMXLibrary->PreEditChange(UDMXLibrary::StaticClass()->FindPropertyByName(UDMXLibrary::GetEntitiesPropertyName()))
178   Объявляет — FString EntityName = FDMXRuntimeUtils::FindUniqueEntityName(ParentDMXLibrary, UDMXEntityFixtureType::StaticClass(), DesiredName);
180   Объявляет — UDMXEntityFixtureType* NewFixtureType = NewObject<UDMXEntityFixtureType>(ParentDMXLibrary, UDMXEntityFixtureType::StaticClass(), NAME_None, RF_Transactional);
181   Вызывает NewFixtureType->SetName(EntityName)
182   Записывает в NewFixtureType->DMXCategory значение ConstructionParams.DMXCategory
183   Записывает в NewFixtureType->Modes значение ConstructionParams.Modes
186   Цикл — for (int32 ModeIndex = 0; ModeIndex < NewFixtureType->Modes.Num(); ModeIndex++)
188     Вызывает NewFixtureType->UpdateChannelSpan(ModeIndex)
192   Ветка препроцессора — #if WITH_EDITOR
193     Если (bMarkDMXLibraryDirty)
195       Вызывает ParentDMXLibrary->PostEditChange()
198   Вызывает OnFixtureTypeChangedDelegate.Broadcast(NewFixtureType)
200   Возвращает NewFixtureType
203 Возвращает nullptr
```

<a id="sym-869392"></a>

## UDMXEntityFixtureType::RemoveFixtureTypeFromLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 206 · function

```
void UDMXEntityFixtureType::RemoveFixtureTypeFromLibrary(FDMXEntityFixtureTypeRef FixtureTypeRef)
```

AST · строки 206–226

```
208 Если (UDMXEntityFixtureType* FixtureType = FixtureTypeRef.GetFixtureType())
210   Если (UDMXLibrary* DMXLibrary = FixtureType->GetParentLibrary())
212     Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
213     Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
215       Если (FixturePatch->GetFixtureType() == FixtureType)
217         Вызывает FixturePatch->SetFixtureType(nullptr)
221     Вызывает DMXLibrary->Modify()
222     Вызывает FixtureType->Modify()
223     Вызывает FixtureType->Destroy()
```

<a id="sym-869393"></a>

## UDMXEntityFixtureType::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 228 · function

```
void UDMXEntityFixtureType::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 228–262

```
230 Вызывает Super::Serialize(Ar)
232 Вызывает Ar.UsingCustomVersion(FDMXRuntimeMainStreamObjectVersion::GUID)
234 Ветка препроцессора — #if WITH_EDITOR
235   Если (Ar.IsLoading())
237     Если (Ar.CustomVer(FDMXRuntimeMainStreamObjectVersion::GUID) < FDMXRuntimeMainStreamObjectVersion::DMXFixtureTypeAllowMatrixInEachFixtureMode)
240       Перебор — for (FDMXFixtureMode& Mode : Modes)
242         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Mode.bFixtureMatrixEnabled = bFixtureMatrixEnabled_DEPRECATED;
244         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
249     Если (Ar.CustomVer(FDMXRuntimeMainStreamObjectVersion::GUID) < FDMXRuntimeMainStreamObjectVersion::DMXImportGDTFIsASoftObjectPtr)
251       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (DMXImport && DMXImport->GetClass() == UDMXImportGDTF::StaticClass())
254       Объявляет — UDMXImportGDTF* DMXImportGDTF = CastChecked<UDMXImportGDTF>(DMXImport);
255       Записывает в GDTFSource значение DMXImportGDTF
256       Записывает в DMXImport значение nullptr
258       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-869394"></a>

## UDMXEntityFixtureType::Modify

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 265 · function

```
bool UDMXEntityFixtureType::Modify(bool bAlwaysMarkDirty)
```

AST · строки 265–273

```
267 Если (UDMXLibrary* DMXLibrary = ParentLibrary.Get())
269   Возвращает DMXLibrary->Modify(bAlwaysMarkDirty) && Super::Modify(bAlwaysMarkDirty)
272 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-869395"></a>

## UDMXEntityFixtureType::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 277 · function

```
void UDMXEntityFixtureType::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 277–292

```
279 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
281 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
284   Цикл — for (int32 ModeIndex = 0; ModeIndex < Modes.Num(); ModeIndex++)
286     Вызывает AlignFunctionChannels(ModeIndex)
287     Вызывает UpdateChannelSpan(ModeIndex)
290   Вызывает OnFixtureTypeChangedDelegate.Broadcast(this)
```

<a id="sym-869396"></a>

## UDMXEntityFixtureType::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 296 · function

```
void UDMXEntityFixtureType::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 296–313

```
298 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
300 Объявляет — const FName PropertyName = PropertyChangedChainEvent.GetPropertyName();
302 Если (PropertyChangedChainEvent.ChangeType != EPropertyChangeType::Interactive)
305   Цикл — for (int32 ModeIndex = 0; ModeIndex < Modes.Num(); ModeIndex++)
307     Вызывает AlignFunctionChannels(ModeIndex)
308     Вызывает UpdateChannelSpan(ModeIndex)
311   Вызывает OnFixtureTypeChangedDelegate.Broadcast(this)
```

<a id="sym-869397"></a>

## UDMXEntityFixtureType::PostEditUndo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 317 · function

```
void UDMXEntityFixtureType::PostEditUndo()
```

AST · строки 317–322

```
319 Вызывает Super::PostEditUndo()
321 Вызывает OnFixtureTypeChangedDelegate.Broadcast(this)
```

<a id="sym-869398"></a>

## UDMXEntityFixtureType::GetCleanGDTFFileNameSynchronous

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 326 · function

```
FString UDMXEntityFixtureType::GetCleanGDTFFileNameSynchronous(bool bWithExtension) const
```

AST · строки 326–348

```
328 Если (GDTFSource.IsValid())
331   Объявляет — UDMXImportGDTF* GDTF = GDTFSource.LoadSynchronous();
333   Объявляет — const FString GDTFFilename = FPaths::GetBaseFilename(GDTF->GetGDTFAssetImportData()->GetFilePathAndName());
334   Объявляет — const FString Extension = bWithExtension ? TEXT(".gdtf") : TEXT("");
336   Возвращает GDTFFilename + Extension
338 Иначе
341   Объявляет — const FString EngineVersion = FString::Printf(TEXT("%u_%u"), FEngineVersion::Current().GetMajor(), FEngineVersion::Current().GetMinor());
342   Объявляет — const FString DateTime = FDateTime::Now().ToString(TEXT("%d_%m_%y"));
343   Объявляет — const FString GeneratedGDTFFilename = FString::Printf(TEXT("EpicGames@UE%s_Generated_%s@%s"), *EngineVersion, *Name, *DateTime);
344   Объявляет — const FString Extension = bWithExtension ? TEXT(".gdtf") : TEXT("");
346   Возвращает GeneratedGDTFFilename + Extension
```

<a id="sym-869399"></a>

## UDMXEntityFixtureType::SetModesFromDMXImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 352 · function

```
void UDMXEntityFixtureType::SetModesFromDMXImport(UDMXImport * DMXImportAsset)
```

AST с фрагментами · строки 352–485

```
356 Если (!IsValid(DMXImportAsset))
358   Завершает вызов без значения
361 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GDTFSource = DMXImportAsset;
363 Если (UDMXImportGDTFDMXModes* GDTFDMXModes = Cast<UDMXImportGDTFDMXModes>(GDTFSource->DMXModes_DEPRECATED))
366   Вызывает Modes.Empty(GDTFSource->DMXModes_DEPRECATED != nullptr ? GDTFDMXModes->DMXModes.Num() : 0)
369   Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
371   Объявляет — TMap< FName, TArray<FString> > AttributesKeywords;
372   Перебор — for (const FDMXAttribute& Attribute : ProtocolSettings->Attributes)
374     Объявляет — TArray<FString> Keywords = Attribute.GetKeywords();
376     Вызывает AttributesKeywords.Emplace(Attribute.Name, MoveTemp(Keywords))
380   Перебор — for (const FDMXImportGDTFDMXMode& AssetMode : GDTFDMXModes->DMXModes)
382     Объявляет — FDMXFixtureMode& Mode = Modes[Modes.Emplace()];
383     Записывает в Mode.ModeName значение AssetMode.Name.ToString()
386     Объявляет — TArray<FName> MappedAttributes;
389     Объявляет — TMap<FString, uint32> PotentialFunctionNamesAndCount;
390     Перебор — for (const FDMXImportGDTFDMXChannel& ModeChannel : AssetMode.DMXChannels)
392       Объявляет — FString FunctionName = ModeChannel.LogicalChannel.Attribute.Name.ToString();
394       Вызывает PotentialFunctionNamesAndCount.Add(FunctionName, 0)
397     Объявляет — int32 FunctionStartingChannel = 1;
398     Перебор — for (const FDMXImportGDTFDMXChannel& ModeChannel : AssetMode.DMXChannels)
400       Объявляет — FDMXFixtureFunction& Function = Mode.Functions[Mode.Functions.Emplace()];
401       Записывает в Function.FunctionName значение FDMXRuntimeUtils::GenerateUniqueNameForImportFunction(PotentialFunctionNamesAndCount, ModeChannel.LogicalChannel.Attribute.Name.ToString())
402       Записывает в Function.DefaultValue значение ModeChannel.Default.Value
403       Записывает в Function.Channel значение FunctionStartingChannel
407       Если (!Function.FunctionName.IsEmpty() && AttributesKeywords.Num())
410         Объявляет — FString FilteredFunctionName;
411         Объявляет — int32 IndexFromName;
412         Вызывает FDMXRuntimeUtils::GetNameAndIndexFromString(Function.FunctionName, FilteredFunctionName, IndexFromName)
415         Перебор — for (const TPair< FName, TArray<FString> >& Keywords : AttributesKeywords)
417           Если (MappedAttributes.Contains(Keywords.Key))
419             Переходит к следующей итерации — continue;
422           Объявляет — auto CompareStringCaseInsensitive = [&FilteredFunctionName](const FString& Keyword) { return Keyword.Equals(FilteredFunctionName, ESearchCase::IgnoreCase); };
428           Если (CompareStringCaseInsensitive(Keywords.Key.ToString()) || Keywords.Value.ContainsByPredicate(CompareStringCaseInsensitive))
431             Записывает в Function.Attribute значение Keywords.Key
432             Вызывает MappedAttributes.Emplace(Keywords.Key)
438       Если (ModeChannel.Offset.Num() > 0)
442         Объявляет — int32 AddressMin = DMX_MAX_ADDRESS;
443         Объявляет — int32 AddressMax = 0;
444         Перебор — for (const int32& Address : ModeChannel.Offset)
446           Записывает в AddressMin значение FMath::Min(AddressMin, Address)
447           Записывает в AddressMax значение FMath::Max(AddressMax, Address)
449         Объявляет — const int32 NumUsedAddresses = FMath::Clamp(AddressMax - AddressMin + 1, 1, DMX_MAX_FUNCTION_SIZE);
450         Обновляет FunctionStartingChannel операцией += с NumUsedAddresses
452         Записывает в Function.DataType значение static_cast<EDMXFixtureSignalFormat>(NumUsedAddresses - 1)
458         Если (ModeChannel.Offset.Num() > 1)
460           Записывает в Function.bUseLSBMode значение ModeChannel.Offset[0] > ModeChannel.Offset[1]
462         Иначе
464           Записывает в Function.bUseLSBMode значение false
467       Иначе
469         Обновляет FunctionStartingChannel операцией += с 1
471         Записывает в Function.DataType значение EDMXFixtureSignalFormat::E8Bit
477   Цикл — for (int32 ModeIndex = 0; ModeIndex < Modes.Num(); ModeIndex++)
479     Вызывает UpdateChannelSpan(ModeIndex)
482 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnFixtureTypeChangedDelegate.Broadcast(this);
```

<a id="sym-869400"></a>

## UDMXEntityFixtureType::SetModesFromDMXImport::__anon7401d1430102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 423 · function

```
UDMXEntityFixtureType::SetModesFromDMXImport::__anon7401d1430102(const FString& Keyword)
```

Лямбда AST · строки 423–425

```
422 Захват лямбды — [&FilteredFunctionName]
424 Возвращает Keyword.Equals(FilteredFunctionName, ESearchCase::IgnoreCase)
```

<a id="sym-869401"></a>

## UDMXEntityFixtureType::GetOnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 488 · function

```
FDMXOnFixtureTypeChangedDelegate & UDMXEntityFixtureType::GetOnFixtureTypeChanged()
```

Границы Ctags · строки 488–491

```
490 Возвращает OnFixtureTypeChangedDelegate
```

<a id="sym-869402"></a>

## UDMXEntityFixtureType::AddMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 493 · function

```
int32 UDMXEntityFixtureType::AddMode(FString BaseModeName)
```

AST · строки 493–508

```
495 Объявляет — FDMXFixtureMode NewMode;
498 Объявляет — TSet<FString> ModeNames;
499 Перебор — for (const FDMXFixtureMode& Mode : Modes)
501   Вызывает ModeNames.Add(Mode.ModeName)
503 Записывает в NewMode.ModeName значение FDMXRuntimeUtils::GenerateUniqueNameFromExisting(ModeNames, BaseModeName)
505 Объявляет — const int32 NewModeIndex = Modes.Add(NewMode);
507 Возвращает NewModeIndex
```

<a id="sym-869403"></a>

## UDMXEntityFixtureType::DuplicateModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 510 · function

```
void UDMXEntityFixtureType::DuplicateModes(TArray<int32> InModeÎndiciesToDuplicate,TArray<int32> & OutNewModeIndices)
```

AST · строки 510–539

```
512 Объявляет — int32 NumModesDuplicated = 0;
513 Перебор — for (int32 ModeIndex : InModeÎndiciesToDuplicate)
515   Если (Modes.IsValidIndex(ModeIndex))
518     Объявляет — FDMXFixtureMode NewMode = Modes[ModeIndex];
520     Объявляет — int32 IndexOfDuplicate = ModeIndex + 1 + NumModesDuplicated;
521     Если (Modes.IsValidIndex(IndexOfDuplicate))
523       Записывает в IndexOfDuplicate значение Modes.Insert(NewMode, IndexOfDuplicate)
525     Иначе
527       Записывает в IndexOfDuplicate значение Modes.Add(NewMode)
530     Вызывает OutNewModeIndices.Add(IndexOfDuplicate)
533     Объявляет — FString UnusedString;
534     Вызывает SetModeName(IndexOfDuplicate, NewMode.ModeName, UnusedString)
536     Операция — NumModesDuplicated++
```

<a id="sym-869404"></a>

## UDMXEntityFixtureType::RemoveModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 541 · function

```
void UDMXEntityFixtureType::RemoveModes(const TArray<int32> & ModeIndicesToDelete)
```

AST · строки 541–553

```
543 Объявляет — int32 NumDeletedModes = 0;
544 Перебор — for (const int32 ModeIndex : ModeIndicesToDelete)
546   Объявляет — const int32 DeleteAtIndex = ModeIndex - NumDeletedModes;
547   Если (Modes.IsValidIndex(DeleteAtIndex))
549     Вызывает Modes.RemoveAt(DeleteAtIndex)
550     Операция — NumDeletedModes++
```

<a id="sym-869405"></a>

## UDMXEntityFixtureType::SetModeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 555 · function

```
void UDMXEntityFixtureType::SetModeName(int32 InModeIndex,const FString & InDesiredModeName,FString & OutUniqueModeName)
```

AST · строки 555–579

```
557 Если (ensureMsgf(Modes.IsValidIndex(InModeIndex), TEXT("Invalid Mode Index when setting Mode Name.")))
559   Объявляет — FDMXFixtureMode& Mode = Modes[InModeIndex];
561   Объявляет — FString OldName = Mode.ModeName;
563   Объявляет — const FString UniqueModeNameString = [InModeIndex, InDesiredModeName, this]() { TSet<FString> OtherModeNames; for (int32 OtherModeIndex = 0; OtherModeIndex < Modes.Num(); OtherModeIndex++) { if (OtherModeIndex != InModeIndex) { OtherModeNames.Add(Modes[OtherModeIndex].ModeName); } } return FDMXRuntimeUtils::GenerateUniqueNameFromExisting(OtherModeNames, InDesiredModeName); }();
576   Записывает в Mode.ModeName значение UniqueModeNameString
577   Записывает в OutUniqueModeName значение UniqueModeNameString
```

<a id="sym-869406"></a>

## UDMXEntityFixtureType::SetModeName::__anon7401d1430202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 564 · function

```
UDMXEntityFixtureType::SetModeName::__anon7401d1430202()
```

Лямбда AST · строки 564–574

```
563 Захват лямбды — [InModeIndex, InDesiredModeName, this]
565 Объявляет — TSet<FString> OtherModeNames;
566 Цикл — for (int32 OtherModeIndex = 0; OtherModeIndex < Modes.Num(); OtherModeIndex++)
568   Если (OtherModeIndex != InModeIndex)
570     Вызывает OtherModeNames.Add(Modes[OtherModeIndex].ModeName)
573 Возвращает FDMXRuntimeUtils::GenerateUniqueNameFromExisting(OtherModeNames, InDesiredModeName)
```

<a id="sym-869407"></a>

## UDMXEntityFixtureType::SetFixtureMatrixEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 581 · function

```
void UDMXEntityFixtureType::SetFixtureMatrixEnabled(int32 ModeIndex,bool bEnableMatrix)
```

AST · строки 581–600

```
583 Если (ensureMsgf(Modes.IsValidIndex(ModeIndex), TEXT("Trying Update Channel Span, but Mode Index is not valid.")))
585   Объявляет — FDMXFixtureMode& Mode = Modes[ModeIndex];
586   Объявляет — FDMXFixtureMatrix& Matrix = Mode.FixtureMatrixConfig;
588   Если (bEnableMatrix != Mode.bFixtureMatrixEnabled)
590     Записывает в Mode.bFixtureMatrixEnabled значение bEnableMatrix
593     Записывает в Mode.FixtureMatrixConfig.XCells значение FMath::Max(Mode.FixtureMatrixConfig.XCells, 1)
594     Записывает в Mode.FixtureMatrixConfig.YCells значение FMath::Max(Mode.FixtureMatrixConfig.YCells, 1)
596     Вызывает AlignFunctionChannels(ModeIndex)
597     Вызывает UpdateChannelSpan(ModeIndex)
```

<a id="sym-869408"></a>

## UDMXEntityFixtureType::UpdateChannelSpan

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 602 · function

```
void UDMXEntityFixtureType::UpdateChannelSpan(int32 ModeIndex)
```

AST · строки 602–631

```
604 Если (ensureMsgf(Modes.IsValidIndex(ModeIndex), TEXT("Trying Update Channel Span, but Mode Index is not valid.")))
606   Объявляет — FDMXFixtureMode& Mode = Modes[ModeIndex];
608   Если (Mode.bAutoChannelSpan)
610     Объявляет — int32 LowestChannel = TNumericLimits<int32>::Max();
611     Объявляет — int32 HighestChannel = TNumericLimits<int32>::Min();
613     Перебор — for (const FDMXFixtureFunction& Function : Mode.Functions)
615       Объявляет — const int32 FirstChannelOfFunction = Function.Channel;
616       Записывает в LowestChannel значение FirstChannelOfFunction < LowestChannel ? FirstChannelOfFunction : LowestChannel
618       Объявляет — const int32 LastChannelOfFunction = FirstChannelOfFunction + Function.GetNumChannels() - 1;
619       Записывает в HighestChannel значение LastChannelOfFunction > HighestChannel ? LastChannelOfFunction : HighestChannel
622     Объявляет — const int32 FirstChannelOfMatrix = Mode.FixtureMatrixConfig.FirstCellChannel;
623     Записывает в LowestChannel значение FirstChannelOfMatrix < LowestChannel ? FirstChannelOfMatrix : LowestChannel
625     Объявляет — const int32 LastChannelOfMatrix = FirstChannelOfMatrix + Mode.FixtureMatrixConfig.GetNumChannels() - 1;
626     Записывает в HighestChannel значение LastChannelOfMatrix > HighestChannel ? LastChannelOfMatrix : HighestChannel
628     Записывает в Mode.ChannelSpan значение FMath::Max(HighestChannel - LowestChannel + 1, 0)
```

<a id="sym-869409"></a>

## UDMXEntityFixtureType::AlignFunctionChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 633 · function

```
void UDMXEntityFixtureType::AlignFunctionChannels(int32 ModeIndex)
```

AST · строки 633–658

```
635 Если (ensureMsgf(Modes.IsValidIndex(ModeIndex), TEXT("Invalid Mode Index when aligning the Channels of all Functions in a Mode.")))
637   Объявляет — FDMXFixtureMode& Mode = Modes[ModeIndex];
640   Объявляет — int32 NextFreeChannel = 1;
641   Объявляет — bool bHandledMatrix = !Mode.bFixtureMatrixEnabled;
642   Перебор — for (FDMXFixtureFunction& Function : Mode.Functions)
644     Если (!bHandledMatrix && (Mode.FixtureMatrixConfig.FirstCellChannel <= NextFreeChannel || Mode.FixtureMatrixConfig.FirstCellChannel <= Function.Channel))
647       Записывает в Mode.FixtureMatrixConfig.FirstCellChannel значение NextFreeChannel
648       Записывает в NextFreeChannel значение NextFreeChannel + Mode.FixtureMatrixConfig.GetNumChannels()
649       Записывает в bHandledMatrix значение true
652     Записывает в Function.Channel значение NextFreeChannel
655     Записывает в NextFreeChannel значение Function.GetLastChannel() + 1
```

<a id="sym-869410"></a>

## UDMXEntityFixtureType::AddFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 660 · function

```
int32 UDMXEntityFixtureType::AddFunction(int32 InModeIndex)
```

AST · строки 660–691

```
662 Если (ensureMsgf(Modes.IsValidIndex(InModeIndex), TEXT("Invalid Mode Index when setting Mode Name.")))
664   Объявляет — FDMXFixtureMode& Mode = Modes[InModeIndex];
665   Объявляет — FDMXFixtureFunction NewFunction;
668   Объявляет — TSet<FString> FunctionNames;
669   Перебор — for (const FDMXFixtureFunction& Function : Mode.Functions)
671     Вызывает FunctionNames.Add(Function.FunctionName)
673   Записывает в NewFunction.FunctionName значение FDMXRuntimeUtils::GenerateUniqueNameFromExisting(FunctionNames, LOCTEXT("DMXFixtureTypeSharedData.DefaultFunctionName", "Function").ToString())
676   Записывает в NewFunction.Channel значение [Mode]() { const int32 LastFunctionChannel = Mode.Functions.Num() > 0 ? Mode.Functions.Last().GetLastChannel() : 0; const int32 LastMatrixChannel = Mode.bFixtureMatrixEnabled ? Mode.FixtureMatrixConfig.GetLastChannel() : 0; return FMath::Max(LastFunctionChannel, LastMatrixChannel) + 1; }()
684   Объявляет — const int32 NewFunctionIndex = Mode.Functions.Add(NewFunction);
685   Вызывает UpdateChannelSpan(InModeIndex)
687   Возвращает NewFunctionIndex
690 Возвращает INDEX_NONE
```

<a id="sym-869411"></a>

## UDMXEntityFixtureType::AddFunction::__anon7401d1430302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 677 · function

```
UDMXEntityFixtureType::AddFunction::__anon7401d1430302()
```

Лямбда AST · строки 677–681

```
676 Захват лямбды — [Mode]
678 Объявляет — const int32 LastFunctionChannel = Mode.Functions.Num() > 0 ? Mode.Functions.Last().GetLastChannel() : 0;
679 Объявляет — const int32 LastMatrixChannel = Mode.bFixtureMatrixEnabled ? Mode.FixtureMatrixConfig.GetLastChannel() : 0;
680 Возвращает FMath::Max(LastFunctionChannel, LastMatrixChannel) + 1
```

<a id="sym-869412"></a>

## UDMXEntityFixtureType::InsertFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 693 · function

```
int32 UDMXEntityFixtureType::InsertFunction(int32 InModeIndex,int32 InInsertAtIndex,FDMXFixtureFunction & InOutNewFunction)
```

AST · строки 693–737

```
695 Если (ensureMsgf(Modes.IsValidIndex(InModeIndex), TEXT("Invalid Mode Index when setting Mode Name.")))
697   Объявляет — FDMXFixtureMode& Mode = Modes[InModeIndex];
700   Объявляет — TSet<FString> FunctionNames;
701   Перебор — for (const FDMXFixtureFunction& Function : Mode.Functions)
703     Вызывает FunctionNames.Add(Function.FunctionName)
705   Записывает в InOutNewFunction.FunctionName значение FDMXRuntimeUtils::GenerateUniqueNameFromExisting(FunctionNames, InOutNewFunction.FunctionName)
707   Объявляет — int32 NewFunctionIndex = INDEX_NONE;
708   Если (Mode.Functions.IsValidIndex(InInsertAtIndex))
711     Записывает в InOutNewFunction.Channel значение TNumericLimits<int32>::Max()
712     Объявляет — const int32 TempFunctionIndex = Mode.Functions.Add(InOutNewFunction);
714     Вызывает ReorderFunction(InModeIndex, TempFunctionIndex, InInsertAtIndex)
715     Записывает в NewFunctionIndex значение InInsertAtIndex
717   Иначе
720     Записывает в InOutNewFunction.Channel значение [Mode]() { const int32 LastFunctionChannel = Mode.Functions.Num() > 0 ? Mode.Functions.Last().GetLastChannel() : 0; const int32 LastMatrixChannel = Mode.bFixtureMatrixEnabled ? Mode.FixtureMatrixConfig.GetLastChannel() : 0; return FMath::Max(LastFunctionChannel, LastMatrixChannel) + 1; }()
727     Записывает в NewFunctionIndex значение Mode.Functions.Add(InOutNewFunction)
730   Вызывает UpdateChannelSpan(InModeIndex)
732   Вызывает check(NewFunctionIndex != INDEX_NONE)
733   Возвращает NewFunctionIndex
736 Возвращает INDEX_NONE
```

<a id="sym-869413"></a>

## UDMXEntityFixtureType::InsertFunction::__anon7401d1430402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 721 · function

```
UDMXEntityFixtureType::InsertFunction::__anon7401d1430402()
```

Лямбда AST · строки 721–725

```
720 Захват лямбды — [Mode]
722 Объявляет — const int32 LastFunctionChannel = Mode.Functions.Num() > 0 ? Mode.Functions.Last().GetLastChannel() : 0;
723 Объявляет — const int32 LastMatrixChannel = Mode.bFixtureMatrixEnabled ? Mode.FixtureMatrixConfig.GetLastChannel() : 0;
724 Возвращает FMath::Max(LastFunctionChannel, LastMatrixChannel) + 1
```

<a id="sym-869414"></a>

## UDMXEntityFixtureType::DuplicateFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 739 · function

```
void UDMXEntityFixtureType::DuplicateFunctions(int32 InModeIndex,const TArray<int32> & InFunctionIndicesToDuplicate,TArray<int32> & OutNewFunctionIndices)
```

AST · строки 739–792

```
741 Если (Modes.IsValidIndex(InModeIndex))
743   Объявляет — FDMXFixtureMode& Mode = Modes[InModeIndex];
745   Объявляет — int32 NumDuplicatedFunctions = 0;
746   Перебор — for (const int32 FunctionToDuplicateIndex : InFunctionIndicesToDuplicate)
748     Если (ensureMsgf(Mode.Functions.IsValidIndex(FunctionToDuplicateIndex), TEXT("Trying to duplicate Function, but Function index is not valid.")))
750       Объявляет — FDMXFixtureFunction DuplicatedFunction = Mode.Functions[FunctionToDuplicateIndex];
753       Записывает в DuplicatedFunction.Channel значение DuplicatedFunction.GetLastChannel() + 1
754       Объявляет — const int32 Offset = DuplicatedFunction.GetNumChannels();
755       Перебор — for (FDMXFixtureFunction& Function : Mode.Functions)
757         Если (Function.Channel >= DuplicatedFunction.Channel)
759           Обновляет Function.Channel операцией += с Offset
762       Если (Mode.FixtureMatrixConfig.FirstCellChannel >= DuplicatedFunction.Channel)
764         Обновляет Mode.FixtureMatrixConfig.FirstCellChannel операцией += с Offset
768       Объявляет — int32 IndexOfNewlyAddedFunction = FunctionToDuplicateIndex + 1 + NumDuplicatedFunctions;
769       Если (Mode.Functions.IsValidIndex(IndexOfNewlyAddedFunction))
771         Записывает в IndexOfNewlyAddedFunction значение Mode.Functions.Insert(DuplicatedFunction, IndexOfNewlyAddedFunction)
773       Иначе
775         Записывает в IndexOfNewlyAddedFunction значение Mode.Functions.Add(DuplicatedFunction)
777       Вызывает OutNewFunctionIndices.Add(IndexOfNewlyAddedFunction)
780       Объявляет — FString UnusedString;
781       Вызывает SetFunctionName(InModeIndex, IndexOfNewlyAddedFunction, DuplicatedFunction.FunctionName, UnusedString)
783       Операция — NumDuplicatedFunctions++
787   Если (NumDuplicatedFunctions > 0)
789     Вызывает UpdateChannelSpan(InModeIndex)
```

<a id="sym-869415"></a>

## UDMXEntityFixtureType::RemoveFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 794 · function

```
void UDMXEntityFixtureType::RemoveFunctions(int32 ModeIndex,TArray<int32> FunctionIndicesToDelete)
```

AST · строки 794–841

```
796 Если (ensureMsgf(Modes.IsValidIndex(ModeIndex), TEXT("Trying to remove Function, but Mode index is invalid.")))
798   Объявляет — FDMXFixtureMode& Mode = Modes[ModeIndex];
801   Вызывает FunctionIndicesToDelete.Sort([](int32 IndexToDeleteA, int32 IndexToDeleteB) { return IndexToDeleteA > IndexToDeleteB; })
806   Перебор — for (const int32 FunctionToRemoveIndex : FunctionIndicesToDelete)
808     Если (ensureMsgf(Mode.Functions.IsValidIndex(FunctionToRemoveIndex), TEXT("Trying to remove Function, but Function index is invalid.")))
810       Объявляет — const FDMXFixtureFunction& FunctionToRemove = Mode.Functions[FunctionToRemoveIndex];
811       Объявляет — const int32 Offset = FunctionToRemove.GetNumChannels();
814       Объявляет — const int32 RealignAtIndex = FunctionToRemoveIndex + 1;
815       Если (Mode.Functions.IsValidIndex(RealignAtIndex))
817         Цикл — for (int32 FunctionToReorderIndex = RealignAtIndex; FunctionToReorderIndex < Mode.Functions.Num(); FunctionToReorderIndex++)
819           Обновляет Mode.Functions[FunctionToReorderIndex].Channel операцией -= с Offset
824       Если (Mode.bFixtureMatrixEnabled)
826         Объявляет — const int32 LastRemovedFunctionChannel = FunctionToRemove.GetLastChannel();
827         Объявляет — const int32 FirstMatrixChannel = Mode.FixtureMatrixConfig.FirstCellChannel;
829         Если (FirstMatrixChannel >= LastRemovedFunctionChannel)
831           Обновляет Mode.FixtureMatrixConfig.FirstCellChannel операцией -= с Offset
835       Вызывает Mode.Functions.RemoveAt(FunctionToRemoveIndex)
839   Вызывает UpdateChannelSpan(ModeIndex)
```

<a id="sym-869416"></a>

## UDMXEntityFixtureType::RemoveFunctions::__anon7401d1430502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 802 · function

```
UDMXEntityFixtureType::RemoveFunctions::__anon7401d1430502(int32 IndexToDeleteA, int32 IndexToDeleteB)
```

Лямбда AST · строки 802–804

```
801 Захват лямбды — []
803 Возвращает IndexToDeleteA > IndexToDeleteB
```

<a id="sym-869417"></a>

## UDMXEntityFixtureType::ReorderFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 843 · function

```
void UDMXEntityFixtureType::ReorderFunction(int32 ModeIndex,int32 FunctionToReorderIndex,int32 InsertAtIndex)
```

AST · строки 843–910

```
845 Если (ensureMsgf(Modes.IsValidIndex(ModeIndex), TEXT("Trying to reorder Function, but Mode Index is not valid.")))
847   Объявляет — FDMXFixtureMode& Mode = Modes[ModeIndex];
848   Объявляет — FDMXFixtureMatrix& Matrix = Mode.FixtureMatrixConfig;
850   Если (ensureMsgf(Mode.Functions.IsValidIndex(FunctionToReorderIndex) && Mode.Functions.IsValidIndex(InsertAtIndex), TEXT("Trying to reorder Function, but Function Indices are not valid.")))
852     Если (FunctionToReorderIndex != InsertAtIndex)
854       Объявляет — FDMXFixtureFunction FunctionToReorder = Mode.Functions[FunctionToReorderIndex];
855       Объявляет — const FDMXFixtureFunction& InsertAtFunction = Mode.Functions[InsertAtIndex];
857       Объявляет — const bool bForward = FunctionToReorderIndex < InsertAtIndex;
858       Объявляет — const int32 Offset = bForward ? -FunctionToReorder.GetNumChannels() : FunctionToReorder.GetNumChannels();
861       Если (Mode.bFixtureMatrixEnabled)
863         Объявляет — const bool bInRangeOfMatrixStart = bForward ? Matrix.FirstCellChannel >= FunctionToReorder.Channel : Matrix.FirstCellChannel >= InsertAtFunction.Channel;
867         Объявляет — const bool bInRangeOfMatrixEnd = bForward ? Matrix.FirstCellChannel <= InsertAtFunction.GetLastChannel() : Matrix.FirstCellChannel <= FunctionToReorder.GetLastChannel();
871         Если (bInRangeOfMatrixStart && bInRangeOfMatrixEnd)
873           Обновляет Matrix.FirstCellChannel операцией += с Offset
878       Записывает в FunctionToReorder.Channel значение bForward ? InsertAtFunction.Channel + InsertAtFunction.GetNumChannels() - FunctionToReorder.GetNumChannels() : InsertAtFunction.Channel
881       Объявляет — const int32 StartIndex = bForward ? FunctionToReorderIndex + 1 : InsertAtIndex;
882       Объявляет — const int32 EndIndex = bForward ? InsertAtIndex : FunctionToReorderIndex - 1;
883       Цикл — for (int32 FunctionIndex = StartIndex; FunctionIndex <= EndIndex; FunctionIndex++)
885         Если (Mode.Functions.IsValidIndex(FunctionIndex))
887           Объявляет — FDMXFixtureFunction& Function = Mode.Functions[FunctionIndex];
888           Обновляет Function.Channel операцией += с Offset
893       Если (bForward && Mode.Functions.IsValidIndex(InsertAtIndex + 1))
895         Вызывает Mode.Functions.Insert(FunctionToReorder, InsertAtIndex + 1)
897       Иначе
897         Если (bForward)
899           Вызывает Mode.Functions.Add(FunctionToReorder)
901         Иначе
903           Вызывает Mode.Functions.Insert(FunctionToReorder, InsertAtIndex)
905       Вызывает Mode.Functions.RemoveAt(bForward ? FunctionToReorderIndex : FunctionToReorderIndex + 1)
```

<a id="sym-869418"></a>

## UDMXEntityFixtureType::SetFunctionName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 912 · function

```
void UDMXEntityFixtureType::SetFunctionName(int32 InModeIndex,int32 InFunctionIndex,const FString & InDesiredFunctionName,FString & OutUniqueFunctionName)
```

AST · строки 912–937

```
914 Если (ensureMsgf(Modes.IsValidIndex(InModeIndex) && Modes[InModeIndex].Functions.IsValidIndex(InFunctionIndex), TEXT("Invalid Mode Index or Function Index when setting Function Name.")))
916   Объявляет — FDMXFixtureMode& Mode = Modes[InModeIndex];
917   Объявляет — FDMXFixtureFunction& Function = Mode.Functions[InFunctionIndex];
919   Объявляет — FString OldName = Function.FunctionName;
921   Объявляет — const FString UniqueFunctionNameString = [InModeIndex, InFunctionIndex, InDesiredFunctionName, this]() { TSet<FString> OtherFunctionNames; for (int32 OtherFunctionIndex = 0; OtherFunctionIndex < Modes[InModeIndex].Functions.Num(); OtherFunctionIndex++) { if (OtherFunctionIndex != InFunctionIndex) { OtherFunctionNames.Add(Modes[InModeIndex].Functions[OtherFunctionIndex].FunctionName); } } return FDMXRuntimeUtils::GenerateUniqueNameFromExisting(OtherFunctionNames, InDesiredFunctionName); }();
934   Записывает в Function.FunctionName значение UniqueFunctionNameString
935   Записывает в OutUniqueFunctionName значение UniqueFunctionNameString
```

<a id="sym-869419"></a>

## UDMXEntityFixtureType::SetFunctionName::__anon7401d1430602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 922 · function

```
UDMXEntityFixtureType::SetFunctionName::__anon7401d1430602()
```

Лямбда AST · строки 922–932

```
921 Захват лямбды — [InModeIndex, InFunctionIndex, InDesiredFunctionName, this]
923 Объявляет — TSet<FString> OtherFunctionNames;
924 Цикл — for (int32 OtherFunctionIndex = 0; OtherFunctionIndex < Modes[InModeIndex].Functions.Num(); OtherFunctionIndex++)
926   Если (OtherFunctionIndex != InFunctionIndex)
928     Вызывает OtherFunctionNames.Add(Modes[InModeIndex].Functions[OtherFunctionIndex].FunctionName)
931 Возвращает FDMXRuntimeUtils::GenerateUniqueNameFromExisting(OtherFunctionNames, InDesiredFunctionName)
```

<a id="sym-869420"></a>

## UDMXEntityFixtureType::SetFunctionStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 939 · function

```
void UDMXEntityFixtureType::SetFunctionStartingChannel(int32 InModeIndex,int32 InFunctionIndex,int32 InDesiredStartingChannel,int32 & OutStartingChannel)
```

AST · строки 939–975

```
941 Если (ensureMsgf(Modes.IsValidIndex(InModeIndex) && Modes[InModeIndex].Functions.IsValidIndex(InFunctionIndex), TEXT("Invalid Mode Index or Function Index when setting Function Starting Channel.")))
943   Объявляет — FDMXFixtureMode& Mode = Modes[InModeIndex];
944   Объявляет — FDMXFixtureFunction& Function = Mode.Functions[InFunctionIndex];
946   Объявляет — const int32 FunctionOverNewChannelIndex = Mode.Functions.IndexOfByPredicate([InDesiredStartingChannel](const FDMXFixtureFunction& Function) { return Function.Channel >= InDesiredStartingChannel && Function.GetLastChannel() <= InDesiredStartingChannel; });
954   Объявляет — const int32 DesiredIndex = [&]() { if (FunctionOverNewChannelIndex != INDEX_NONE) { return FunctionOverNewChannelIndex; } else { const bool bDesiredIndexAfterLastFunction = Mode.Functions.Num() > 0 && Mode.Functions.Last().GetLastChannel() < InDesiredStartingChannel; return bDesiredIndexAfterLastFunction ? Mode.Functions.Num() - 1 : INDEX_NONE; } }();
970   Если (Mode.Functions.IsValidIndex(DesiredIndex))
972     Вызывает ReorderFunction(InModeIndex, InFunctionIndex, DesiredIndex)
```

<a id="sym-869421"></a>

## UDMXEntityFixtureType::SetFunctionStartingChannel::__anon7401d1430702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 947 · function

```
UDMXEntityFixtureType::SetFunctionStartingChannel::__anon7401d1430702(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 947–951

```
946 Захват лямбды — [InDesiredStartingChannel]
948 Возвращает Function.Channel >= InDesiredStartingChannel && Function.GetLastChannel() <= InDesiredStartingChannel
```

<a id="sym-869422"></a>

## UDMXEntityFixtureType::SetFunctionStartingChannel::__anon7401d1430802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 955 · function

```
UDMXEntityFixtureType::SetFunctionStartingChannel::__anon7401d1430802()
```

Лямбда AST · строки 955–968

```
954 Захват лямбды — [&]
956 Если (FunctionOverNewChannelIndex != INDEX_NONE)
958   Возвращает FunctionOverNewChannelIndex
960 Иначе
962   Объявляет — const bool bDesiredIndexAfterLastFunction = Mode.Functions.Num() > 0 && Mode.Functions.Last().GetLastChannel() < InDesiredStartingChannel;
966   Возвращает bDesiredIndexAfterLastFunction ? Mode.Functions.Num() - 1 : INDEX_NONE
```

<a id="sym-869423"></a>

## UDMXEntityFixtureType::ClampFunctionDefautValueByDataType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 977 · function

```
void UDMXEntityFixtureType::ClampFunctionDefautValueByDataType(int32 ModeIndex,int32 FunctionIndex)
```

AST · строки 977–997

```
980 Если (ensureMsgf(Modes.IsValidIndex(ModeIndex), TEXT("Trying to clamp Function Default Value, but Mode Index is not valid.")))
982   Объявляет — FDMXFixtureMode& Mode = Modes[ModeIndex];
984   Если (ensureMsgf(Mode.Functions.IsValidIndex(FunctionIndex), TEXT("Trying to clamp Function Default Value, but Function Index is not valid.")))
986     Объявляет — FDMXFixtureFunction& Function = Mode.Functions[FunctionIndex];
987     Объявляет — const uint32 SafeDefaultValue = FMath::Min(static_cast<int64>(TNumericLimits<uint32>::Max()), Function.DefaultValue);
988     Объявляет — const uint32 ClampedDefaultValue = FDMXConversions::ClampValueBySignalFormat(SafeDefaultValue, Function.DataType);
990     Записывает в Function.DefaultValue значение ClampedDefaultValue
992     Ветка препроцессора — #if WITH_EDITOR
993       Вызывает Function.UpdatePhysicalDefaultValue()
```

<a id="sym-869424"></a>

## UDMXEntityFixtureType::AddCellAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 999 · function

```
void UDMXEntityFixtureType::AddCellAttribute(int32 ModeIndex)
```

AST · строки 999–1018

```
1001 Если (ensureMsgf(Modes.IsValidIndex(ModeIndex), TEXT("Trying to add a Cell Attribute, but Mode Index is not valid.")))
1003   Объявляет — FDMXFixtureMode& Mode = Modes[ModeIndex];
1004   Объявляет — FDMXFixtureMatrix& Matrix = Mode.FixtureMatrixConfig;
1006   Объявляет — FDMXFixtureCellAttribute NewAttribute;
1007   Объявляет — TArray<FName> AvailableAttributes = FDMXAttributeName::GetPredefinedValues();
1008   Записывает в NewAttribute.Attribute значение AvailableAttributes.Num() > 0 ? FDMXAttributeName(AvailableAttributes[0]) : FDMXAttributeName()
1011   Вызывает SetFixtureMatrixEnabled(ModeIndex, false)
1013   Вызывает Mode.FixtureMatrixConfig.CellAttributes.Add(NewAttribute)
1015   Вызывает SetFixtureMatrixEnabled(ModeIndex, true)
1016   Вызывает UpdateChannelSpan(ModeIndex)
```

<a id="sym-869425"></a>

## UDMXEntityFixtureType::RemoveCellAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 1020 · function

```
void UDMXEntityFixtureType::RemoveCellAttribute(int32 ModeIndex,int32 CellAttributeIndex)
```

AST · строки 1020–1034

```
1022 Если (ensureMsgf(Modes.IsValidIndex(ModeIndex) && Modes[ModeIndex].FixtureMatrixConfig.CellAttributes.IsValidIndex(CellAttributeIndex), TEXT("Trying to remove a Cell Attribute, but Mode Index or Cell Attribute Index is invalid.")))
1024   Объявляет — FDMXFixtureMode& Mode = Modes[ModeIndex];
1025   Объявляет — FDMXFixtureMatrix& Matrix = Mode.FixtureMatrixConfig;
1028   Вызывает SetFixtureMatrixEnabled(ModeIndex, false)
1030   Вызывает Matrix.CellAttributes.RemoveAt(CellAttributeIndex)
1032   Вызывает SetFixtureMatrixEnabled(ModeIndex, true)
```

<a id="sym-869426"></a>

## UDMXEntityFixtureType::ReorderMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 1036 · function

```
void UDMXEntityFixtureType::ReorderMatrix(int32 ModeIndex,int32 InsertAtFunctionIndex)
```

AST · строки 1036–1079

```
1038 Если (ensureMsgf(Modes.IsValidIndex(ModeIndex), TEXT("Trying to reorder Matrix after Function, but Mode Index is not valid.")))
1040   Объявляет — FDMXFixtureMode& Mode = Modes[ModeIndex];
1041   Объявляет — FDMXFixtureMatrix& Matrix = Mode.FixtureMatrixConfig;
1043   Если (ensureMsgf(Mode.bFixtureMatrixEnabled, TEXT("Trying to reorder Matrix after Function, but Matrix is not enabled or Function Indices are not valid.")))
1046     Объявляет — const bool bReorderMatrixForward = Mode.Functions[InsertAtFunctionIndex].Channel < Matrix.FirstCellChannel;
1047     Записывает в InsertAtFunctionIndex значение bReorderMatrixForward ? InsertAtFunctionIndex : InsertAtFunctionIndex + 1
1050     Перебор — for (FDMXFixtureFunction& Function : Mode.Functions)
1052       Если (Function.Channel >= Matrix.FirstCellChannel)
1054         Обновляет Function.Channel операцией -= с Mode.FixtureMatrixConfig.GetNumChannels()
1059     Если (Mode.Functions.IsValidIndex(InsertAtFunctionIndex))
1061       Объявляет — const FDMXFixtureFunction& InsertAtFunction = Mode.Functions[InsertAtFunctionIndex];
1062       Записывает в Matrix.FirstCellChannel значение InsertAtFunction.Channel
1064     Иначе
1064       Если (Mode.Functions.Num() > 0)
1066         Записывает в Matrix.FirstCellChannel значение Mode.Functions.Last().Channel + Mode.Functions.Last().GetNumChannels()
1070     Перебор — for (FDMXFixtureFunction& Function : Mode.Functions)
1072       Если (Function.Channel >= Matrix.FirstCellChannel)
1074         Обновляет Function.Channel операцией += с Mode.FixtureMatrixConfig.GetNumChannels()
```

<a id="sym-869427"></a>

## UDMXEntityFixtureType::UpdateYCellsFromXCells

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 1081 · function

```
void UDMXEntityFixtureType::UpdateYCellsFromXCells(int32 ModeIndex)
```

AST · строки 1081–1100

```
1083 Если (ensureMsgf(Modes.IsValidIndex(ModeIndex), TEXT("Trying to update YCells from XCells, but Mode Index is not valid.")))
1085   Объявляет — FDMXFixtureMode& Mode = Modes[ModeIndex];
1086   Объявляет — FDMXFixtureMatrix& Matrix = Mode.FixtureMatrixConfig;
1087   Если (ensureMsgf(Mode.bFixtureMatrixEnabled, TEXT("Trying to update YCells from XCells, but Fixture Matrix is not enabled.")))
1089     Объявляет — int32 NumChannelsOfCell = 0;
1090     Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : Matrix.CellAttributes)
1092       Обновляет NumChannelsOfCell операцией += с CellAttribute.GetNumChannels()
1094     Записывает в Matrix.YCells значение DMX_MAX_ADDRESS / (Matrix.XCells * NumChannelsOfCell)
1096     Вызывает AlignFunctionChannels(ModeIndex)
1097     Вызывает UpdateChannelSpan(ModeIndex)
```

<a id="sym-869428"></a>

## UDMXEntityFixtureType::UpdateXCellsFromYCells

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 1102 · function

```
void UDMXEntityFixtureType::UpdateXCellsFromYCells(int32 ModeIndex)
```

AST · строки 1102–1125

```
1104 Если (ensureMsgf(Modes.IsValidIndex(ModeIndex), TEXT("Trying to update XCells from YCells, but Mode Index is not valid.")))
1106   Объявляет — FDMXFixtureMode& Mode = Modes[ModeIndex];
1107   Объявляет — FDMXFixtureMatrix& Matrix = Mode.FixtureMatrixConfig;
1108   Если (ensureMsgf(Mode.bFixtureMatrixEnabled, TEXT("Trying to update XCells from YCells, but Fixture Matrix is not enabled.")))
1110     Если (Matrix.GetNumChannels() > DMX_MAX_ADDRESS)
1112       Объявляет — int32 NumChannelsOfCell = 0;
1113       Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : Matrix.CellAttributes)
1115         Обновляет NumChannelsOfCell операцией += с CellAttribute.GetNumChannels()
1118       Записывает в Matrix.XCells значение DMX_MAX_ADDRESS / (Matrix.YCells * NumChannelsOfCell)
1120       Вызывает AlignFunctionChannels(ModeIndex)
1121       Вызывает UpdateChannelSpan(ModeIndex)
```

<a id="sym-869429"></a>

## UDMXEntityFixtureType::FunctionValueToBytes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 1127 · function

```
void UDMXEntityFixtureType::FunctionValueToBytes(const FDMXFixtureFunction & InFunction,uint32 InValue,uint8 * OutBytes)
```

Передаёт управление IntToBytes с аргументами InFunction.DataType, InFunction.bUseLSBMode, InValue, OutBytes. Сам вызов записан как отдельная инструкция.

AST · строки 1127–1130

```
1129 Вызывает IntToBytes(InFunction.DataType, InFunction.bUseLSBMode, InValue, OutBytes)
```

<a id="sym-869430"></a>

## UDMXEntityFixtureType::IntToBytes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 1132 · function

```
void UDMXEntityFixtureType::IntToBytes(EDMXFixtureSignalFormat InSignalFormat,bool bUseLSB,uint32 InValue,uint8 * OutBytes)
```

AST · строки 1132–1156

```
1135 Записывает в InValue значение FDMXConversions::ClampValueBySignalFormat(InValue, InSignalFormat)
1138 Объявляет — const uint8 NumBytes = FDMXConversions::GetSizeOfSignalFormat(InSignalFormat);
1140 Если (NumBytes == 1)
1142   Записывает в OutBytes[0] значение (uint8)InValue
1143   Завершает вызов без значения
1148 Объявляет — const int8 ByteIndexStep = bUseLSB ? 1 : -1;
1149 Объявляет — int8 OutByteIndex = bUseLSB ? 0 : NumBytes - 1;
1151 Цикл — for (uint8 ValueByte = 0; ValueByte < NumBytes; ++ValueByte)
1153   Записывает в OutBytes[OutByteIndex] значение InValue >> 8 * ValueByte & 0xFF
1154   Обновляет OutByteIndex операцией += с ByteIndexStep
```

<a id="sym-869431"></a>

## UDMXEntityFixtureType::BytesToFunctionValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 1158 · function

```
uint32 UDMXEntityFixtureType::BytesToFunctionValue(const FDMXFixtureFunction & InFunction,const uint8 * InBytes)
```

Возвращает результат BytesToInt с аргументами InFunction.DataType, InFunction.bUseLSBMode, InBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1158–1161

```
1160 Возвращает BytesToInt(InFunction.DataType, InFunction.bUseLSBMode, InBytes)
```

<a id="sym-869432"></a>

## UDMXEntityFixtureType::BytesToInt

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 1163 · function

```
uint32 UDMXEntityFixtureType::BytesToInt(EDMXFixtureSignalFormat InSignalFormat,bool bUseLSB,const uint8 * InBytes)
```

AST · строки 1163–1186

```
1166 Объявляет — const uint8 NumBytes = FDMXConversions::GetSizeOfSignalFormat(InSignalFormat);
1168 Если (NumBytes == 1)
1170   Возвращает *InBytes
1175 Объявляет — const int8 ByteIndexStep = bUseLSB ? 1 : -1;
1176 Объявляет — int8 InByteIndex = bUseLSB ? 0 : NumBytes - 1;
1178 Объявляет — uint32 Result = 0;
1179 Цикл — for (uint8 ValueByte = 0; ValueByte < NumBytes; ++ValueByte)
1181   Обновляет Result операцией += с InBytes[InByteIndex] << 8 * ValueByte
1182   Обновляет InByteIndex операцией += с ByteIndexStep
1185 Возвращает Result
```

<a id="sym-869433"></a>

## UDMXEntityFixtureType::FunctionNormalizedValueToBytes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 1188 · function

```
void UDMXEntityFixtureType::FunctionNormalizedValueToBytes(const FDMXFixtureFunction & InFunction,float InValue,uint8 * OutBytes)
```

Передаёт управление NormalizedValueToBytes с аргументами InFunction.DataType, InFunction.bUseLSBMode, InValue, OutBytes. Сам вызов записан как отдельная инструкция.

AST · строки 1188–1191

```
1190 Вызывает NormalizedValueToBytes(InFunction.DataType, InFunction.bUseLSBMode, InValue, OutBytes)
```

<a id="sym-869434"></a>

## UDMXEntityFixtureType::NormalizedValueToBytes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 1193 · function

```
void UDMXEntityFixtureType::NormalizedValueToBytes(EDMXFixtureSignalFormat InSignalFormat,bool bUseLSB,float InValue,uint8 * OutBytes)
```

AST · строки 1193–1202

```
1196 Записывает в InValue значение FMath::Clamp(InValue, 0.0f, 1.0f)
1198 Объявляет — const uint32 IntValue = FDMXConversions::GetSignalFormatMaxValue(InSignalFormat) * InValue;
1201 Вызывает IntToBytes(InSignalFormat, bUseLSB, IntValue, OutBytes)
```

<a id="sym-869435"></a>

## UDMXEntityFixtureType::BytesToFunctionNormalizedValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 1204 · function

```
float UDMXEntityFixtureType::BytesToFunctionNormalizedValue(const FDMXFixtureFunction & InFunction,const uint8 * InBytes)
```

Возвращает результат BytesToNormalizedValue с аргументами InFunction.DataType, InFunction.bUseLSBMode, InBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1204–1207

```
1206 Возвращает BytesToNormalizedValue(InFunction.DataType, InFunction.bUseLSBMode, InBytes)
```

<a id="sym-869436"></a>

## UDMXEntityFixtureType::BytesToNormalizedValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityFixtureType.cpp, строка 1209 · function

```
float UDMXEntityFixtureType::BytesToNormalizedValue(EDMXFixtureSignalFormat InSignalFormat,bool bUseLSB,const uint8 * InBytes)
```

AST · строки 1209–1216

```
1212 Объявляет — const float Value = BytesToInt(InSignalFormat, bUseLSB, InBytes);
1215 Возвращает Value / FDMXConversions::GetSignalFormatMaxValue(InSignalFormat)
```

<a id="sym-869437"></a>

## FDMXEntityReference::FDMXEntityReference

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 10 · function

```
FDMXEntityReference::FDMXEntityReference()
```

AST · строки 10–14

```
11 Инициализирует — : DMXLibrary(nullptr) , bDisplayLibraryPicker(true) , EntityId(0, 0, 0, 0)
14 Пустое тело функции.
```

<a id="sym-869438"></a>

## FDMXEntityReference::FDMXEntityReference

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 16 · function

```
FDMXEntityReference::FDMXEntityReference(UDMXEntity * InEntity)
```

AST · строки 16–20

```
17 Инициализирует — : FDMXEntityReference()
19 Вызывает SetEntity(InEntity)
```

<a id="sym-869439"></a>

## FDMXEntityReference::SetEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 22 · function

```
void FDMXEntityReference::SetEntity(UDMXEntity * NewEntity)
```

AST · строки 22–38

```
24 Если (NewEntity)
26   Записывает в DMXLibrary значение NewEntity->GetParentLibrary()
27   Записывает в EntityId значение NewEntity->GetID()
28   Записывает в EntityType значение NewEntity->GetClass()
30   Записывает в CachedEntity значение NewEntity
32 Иначе
34   Записывает в DMXLibrary значение nullptr
35   Вызывает EntityId.Invalidate()
36   Вызывает CachedEntity.Reset()
```

<a id="sym-869440"></a>

## FDMXEntityReference::GetEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 40 · function

```
UDMXEntity * FDMXEntityReference::GetEntity() const
```

AST · строки 40–62

```
42 Если (CachedEntity.IsValid() && CachedEntity->GetID() == EntityId && CachedEntity->GetParentLibrary() == DMXLibrary)
46   Возвращает CachedEntity.Get()
48 Иначе
48   Если (IsValid(DMXLibrary) && EntityId.IsValid())
50     Объявляет — UDMXEntity* Entity = DMXLibrary->FindEntity(EntityId);
51     Если (IsValid(Entity) && Entity->GetClass()->IsChildOf(GetEntityType()))
53       Записывает в CachedEntity значение Entity
54       Возвращает Entity
56     Иначе
58       Вызывает CachedEntity.Reset()
61 Возвращает nullptr
```

<a id="sym-869441"></a>

## FDMXEntityReference::GetEntityType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 64 · function

```
TSubclassOf<UDMXEntity> FDMXEntityReference::GetEntityType() const
```

AST · строки 64–67

```
66 Возвращает EntityType
```

<a id="sym-869442"></a>

## FDMXEntityReference::operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 69 · function

```
bool FDMXEntityReference::operator ==(const FDMXEntityReference & Other) const
```

AST · строки 69–72

```
71 Возвращает DMXLibrary == Other.DMXLibrary && EntityId == Other.EntityId
```

<a id="sym-869443"></a>

## FDMXEntityReference::operator !=

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 74 · function

```
bool FDMXEntityReference::operator !=(const FDMXEntityReference & Other) const
```

AST · строки 74–77

```
76 Возвращает !(*this == Other)
```

<a id="sym-869444"></a>

## FDMXEntityControllerRef::FDMXEntityControllerRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 79 · function

```
FDMXEntityControllerRef::FDMXEntityControllerRef()
```

AST · строки 79–82

```
81 Записывает в EntityType значение UDMXEntityController::StaticClass()
```

<a id="sym-869445"></a>

## FDMXEntityControllerRef::FDMXEntityControllerRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 84 · function

```
FDMXEntityControllerRef::FDMXEntityControllerRef(UDMXEntityController * InController)
```

AST · строки 84–86

```
85 Инициализирует — : FDMXEntityReference(InController)
86 Пустое тело функции.
```

<a id="sym-869446"></a>

## FDMXEntityControllerRef::GetController

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 89 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDMXEntityController * FDMXEntityControllerRef::GetController() const
```

AST · строки 89–92

```
91 Возвращает Cast<UDMXEntityController>(GetEntity())
```

<a id="sym-869447"></a>

## FDMXEntityFixtureTypeRef::FDMXEntityFixtureTypeRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 95 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FDMXEntityFixtureTypeRef::FDMXEntityFixtureTypeRef()
```

AST · строки 95–98

```
97 Записывает в EntityType значение UDMXEntityFixtureType::StaticClass()
```

<a id="sym-869448"></a>

## FDMXEntityFixtureTypeRef::FDMXEntityFixtureTypeRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 100 · function

```
FDMXEntityFixtureTypeRef::FDMXEntityFixtureTypeRef(UDMXEntityFixtureType * InFixtureType)
```

AST · строки 100–102

```
101 Инициализирует — : FDMXEntityReference(InFixtureType)
102 Пустое тело функции.
```

<a id="sym-869449"></a>

## FDMXEntityFixtureTypeRef::GetFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 104 · function

```
UDMXEntityFixtureType * FDMXEntityFixtureTypeRef::GetFixtureType() const
```

AST · строки 104–107

```
106 Возвращает Cast<UDMXEntityFixtureType>(GetEntity())
```

<a id="sym-869450"></a>

## FDMXEntityFixturePatchRef::FDMXEntityFixturePatchRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 109 · function

```
FDMXEntityFixturePatchRef::FDMXEntityFixturePatchRef()
```

AST · строки 109–112

```
111 Записывает в EntityType значение UDMXEntityFixturePatch::StaticClass()
```

<a id="sym-869451"></a>

## FDMXEntityFixturePatchRef::FDMXEntityFixturePatchRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 114 · function

```
FDMXEntityFixturePatchRef::FDMXEntityFixturePatchRef(UDMXEntityFixturePatch * InFixturePatch)
```

AST · строки 114–116

```
115 Инициализирует — : FDMXEntityReference(InFixturePatch)
116 Пустое тело функции.
```

<a id="sym-869452"></a>

## FDMXEntityFixturePatchRef::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 118 · function

```
UDMXEntityFixturePatch * FDMXEntityFixturePatchRef::GetFixturePatch() const
```

AST · строки 118–121

```
120 Возвращает Cast<UDMXEntityFixturePatch>(GetEntity())
```

<a id="sym-869453"></a>

## UDMXEntityReferenceConversions::Conv_ControllerRefToObj

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 125 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDMXEntityController * UDMXEntityReferenceConversions::Conv_ControllerRefToObj(const FDMXEntityControllerRef & InControllerRef)
```

Возвращает результат InControllerRef.GetController без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает InControllerRef.GetController()
```

<a id="sym-869454"></a>

## UDMXEntityReferenceConversions::Conv_FixtureTypeRefToObj

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 131 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UDMXEntityFixtureType * UDMXEntityReferenceConversions::Conv_FixtureTypeRefToObj(const FDMXEntityFixtureTypeRef & InFixtureTypeRef)
```

Возвращает результат InFixtureTypeRef.GetFixtureType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает InFixtureTypeRef.GetFixtureType()
```

<a id="sym-869455"></a>

## UDMXEntityReferenceConversions::Conv_FixturePatchRefToObj

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 136 · function

```
UDMXEntityFixturePatch * UDMXEntityReferenceConversions::Conv_FixturePatchRefToObj(const FDMXEntityFixturePatchRef & InFixturePatchRef)
```

Возвращает результат InFixturePatchRef.GetFixturePatch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает InFixturePatchRef.GetFixturePatch()
```

<a id="sym-869456"></a>

## UDMXEntityReferenceConversions::Conv_ControllerObjToRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 142 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDMXEntityControllerRef UDMXEntityReferenceConversions::Conv_ControllerObjToRef(UDMXEntityController * InController)
```

Возвращает результат FDMXEntityControllerRef с аргументами InController. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает FDMXEntityControllerRef(InController)
```

<a id="sym-869457"></a>

## UDMXEntityReferenceConversions::Conv_FixtureTypeObjToRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 148 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FDMXEntityFixtureTypeRef UDMXEntityReferenceConversions::Conv_FixtureTypeObjToRef(UDMXEntityFixtureType * InFixtureType)
```

Возвращает результат FDMXEntityFixtureTypeRef с аргументами InFixtureType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FDMXEntityFixtureTypeRef(InFixtureType)
```

<a id="sym-869458"></a>

## UDMXEntityReferenceConversions::Conv_FixturePatchObjToRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXEntityReference.cpp, строка 153 · function

```
FDMXEntityFixturePatchRef UDMXEntityReferenceConversions::Conv_FixturePatchObjToRef(UDMXEntityFixturePatch * InFixturePatch)
```

Возвращает результат FDMXEntityFixturePatchRef с аргументами InFixturePatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает FDMXEntityFixturePatchRef(InFixturePatch)
```

<a id="sym-869459"></a>

## UDMXGDTFAssetImportData::SetSourceFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXGDTFAssetImportData.cpp, строка 10 · function

```
void UDMXGDTFAssetImportData::SetSourceFile(const FString & InFilePathAndName)
```

AST · строки 10–25

```
12 Записывает в FilePathAndName значение InFilePathAndName
14 Объявляет — FAssetImportInfo Info;
15 Вызывает Info.Insert(FAssetImportInfo::FSourceFile(FilePathAndName))
16 Записывает в SourceData значение Info
18 Если (!FPaths::FileExists(FilePathAndName))
20   Завершает вызов без значения
23 Вызывает RawSourceData.ByteArray.Reset()
24 Вызывает FFileHelper::LoadFileToArray(RawSourceData.ByteArray, *FilePathAndName)
```

<a id="sym-869460"></a>

## UDMXGDTFAssetImportData::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXGDTFAssetImportData.cpp, строка 28 · function

```
void UDMXGDTFAssetImportData::PostLoad()
```

AST · строки 28–37

```
30 Вызывает Super::PostLoad()
32 Ветка препроцессора — #if WITH_EDITOR
33   Объявляет — FAssetImportInfo Info;
34   Вызывает Info.Insert(FAssetImportInfo::FSourceFile(FilePathAndName))
35   Записывает в SourceData значение Info
```

<a id="sym-869461"></a>

## DMXImport::ParseColorCIE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXImport.cpp, строка 9 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDMXColorCIE DMXImport::ParseColorCIE(const FString & InColor)
```

AST · строки 9–36

```
11 Объявляет — TArray<FString> ColorCIEArray;
12 Объявляет — FDMXColorCIE ColorCIE;
14 Если (!InColor.IsEmpty())
16   Вызывает InColor.ParseIntoArray(ColorCIEArray, TEXT(","))
18   Цикл — for (int32 ColorStrIndex = 0; ColorStrIndex < ColorCIEArray.Num(); ++ColorStrIndex)
20     Если (ColorStrIndex == 0)
22       Вызывает LexTryParseString<float>(ColorCIE.X, *ColorCIEArray[0])
24     Иначе
24       Если (ColorStrIndex == 1)
26         Вызывает LexTryParseString<float>(ColorCIE.Y, *ColorCIEArray[1])
28       Иначе
28         Если (ColorStrIndex == 2)
30           Вызывает LexTryParseString<uint8>(ColorCIE.YY, *ColorCIEArray[2])
35 Возвращает MoveTemp(ColorCIE)
```

<a id="sym-869462"></a>

## DMXImport::ParseMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXImport.cpp, строка 40 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FMatrix DMXImport::ParseMatrix(FString && InMatrixStr)
```

AST · строки 40–77

```
42 Объявляет — FMatrix Matrix = FMatrix::Identity;
44 Если (!InMatrixStr.IsEmpty())
47   Объявляет — FString ValuesString;
48   Цикл — for (int32 CharIndex = 0; CharIndex < InMatrixStr.Len(); ++CharIndex)
50     Если (InMatrixStr[CharIndex] != '{' && InMatrixStr[CharIndex] != '}')
52       Вызывает ValuesString.AppendChar(InMatrixStr[CharIndex])
56   Объявляет — TArray<FString> MatrixMStrArray;
57   Вызывает InMatrixStr.ParseIntoArray(MatrixMStrArray, TEXT(","))
59   Объявляет — uint32 PlaneIndex = 0;
60   Цикл — for (int32 MatrixMIndex = 0; MatrixMIndex < MatrixMStrArray.Num(); ++MatrixMIndex)
62     Объявляет — float Value = 0.f;
63     Вызывает LexTryParseString(Value, *MatrixMStrArray[MatrixMIndex])
65     Объявляет — uint32 ValueIndex = MatrixMIndex % 4;
67     Если (MatrixMIndex != 0 && ValueIndex == 0)
69       Операция — PlaneIndex++
72     Записывает в Matrix.M[PlaneIndex][ValueIndex] значение Value
76 Возвращает MoveTemp(Matrix)
```

<a id="sym-869463"></a>

## UDMXImportGDTF::UDMXImportGDTF

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXImportGDTF.cpp, строка 13 · function

```
UDMXImportGDTF::UDMXImportGDTF()
```

AST · строки 13–16

```
15 Записывает в GDTFAssetImportData значение NewObject<UDMXGDTFAssetImportData>(this, TEXT("GDTFAssetImportData"), RF_Public)
```

<a id="sym-869464"></a>

## UDMXImportGDTF::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXImportGDTF.cpp, строка 18 · function

```
void UDMXImportGDTF::PostLoad()
```

AST с фрагментами · строки 18–38

```
20 Вызывает Super::PostLoad()
23 Если (!GDTFAssetImportData)
25   Записывает в GDTFAssetImportData значение NewObject<UDMXGDTFAssetImportData>(this, TEXT("GDTFAssetImportData"))
28 Ветка препроцессора — #if WITH_EDITORONLY_DATA
29   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!SourceFilename_DEPRECATED.IsEmpty())
32   Вызывает GDTFAssetImportData->SetSourceFile(SourceFilename_DEPRECATED)
34   Вызывает SourceFilename_DEPRECATED.Empty()
36   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-869465"></a>

## UDMXImportGDTF::LoadGDTF

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXImportGDTF.cpp, строка 40 · function

```
UDMXGDTF * UDMXImportGDTF::LoadGDTF() const
```

AST · строки 40–49

```
42 Объявляет — UDMXGDTF* GDTF = NewObject<UDMXGDTF>();
43 Если (GDTFAssetImportData)
45   Вызывает GDTF->InitializeFromData(GDTFAssetImportData->GetRawSourceData())
48 Возвращает GDTF
```

<a id="sym-869466"></a>

## UDMXImportGDTFAttributeDefinitions::FindFeature

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXImportGDTF.cpp, строка 52 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UDMXImportGDTFAttributeDefinitions::FindFeature(const FString & InQuery,FDMXImportGDTFFeature & OutFeature) const
```

AST · строки 52–83

```
56 Если (InQuery.IsEmpty())
58   Возвращает false
61 Объявляет — FString Left;
62 Объявляет — FString Right;
63 Вызывает InQuery.Split(TEXT("."), &Left, &Right)
64 Объявляет — const FName Name_Left = FName(*Left);
65 Объявляет — const FName Name_Right = FName(*Right);
67 Перебор — for (const FDMXImportGDTFFeatureGroup& FeatureGroup : FeatureGroups)
69   Если (FeatureGroup.Name == Name_Left)
71     Перебор — for (const FDMXImportGDTFFeature& Feature : FeatureGroup.Features)
73       Если (Feature.Name == Name_Right)
75         Записывает в OutFeature значение Feature
76         Возвращает true
82 Возвращает false
```

<a id="sym-869467"></a>

## UDMXImportGDTFAttributeDefinitions::FindAtributeByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXImportGDTF.cpp, строка 87 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UDMXImportGDTFAttributeDefinitions::FindAtributeByName(const FName & InName,FDMXImportGDTFAttribute & OutAttribute) const
```

AST · строки 87–106

```
91 Если (InName.IsNone())
93   Возвращает false
96 Перебор — for (const FDMXImportGDTFAttribute& Attribute : Attributes)
98   Если (Attribute.Name == InName)
100     Записывает в OutAttribute значение Attribute
101     Возвращает true
105 Возвращает false
```

<a id="sym-869468"></a>

## UDMXImportGDTFWheels::FindWeelByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXImportGDTF.cpp, строка 110 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UDMXImportGDTFWheels::FindWeelByName(const FName & InName,FDMXImportGDTFWheel & OutWheel) const
```

AST · строки 110–129

```
114 Если (InName.IsNone())
116   Возвращает false
119 Перебор — for (const FDMXImportGDTFWheel& Wheel : Wheels)
121   Если (Wheel.Name == InName)
123     Записывает в OutWheel значение Wheel
124     Возвращает true
128 Возвращает false
```

<a id="sym-869469"></a>

## UDMXImportGDTFPhysicalDescriptions::FindEmitterByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXImportGDTF.cpp, строка 133 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UDMXImportGDTFPhysicalDescriptions::FindEmitterByName(const FName & InName,FDMXImportGDTFEmitter & OutEmitter) const
```

AST · строки 133–152

```
137 Если (InName.IsNone())
139   Возвращает false
142 Перебор — for (const FDMXImportGDTFEmitter& Emitter : Emitters)
144   Если (Emitter.Name == InName)
146     Записывает в OutEmitter значение Emitter
147     Возвращает true
151 Возвращает false
```

<a id="sym-869470"></a>

## FDMXImportGDTFDMXValue::FDMXImportGDTFDMXValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXImportGDTF.cpp, строка 156 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FDMXImportGDTFDMXValue::FDMXImportGDTFDMXValue(const FString & InDMXValueStr)
```

AST · строки 156–178

```
157 Инициализирует — : Value(0) , ValueSize(1)
162 Если (!InDMXValueStr.IsEmpty())
164   Если (InDMXValueStr.Equals("None"))
166     Записывает в ValueSize значение 0
168   Иначе
170     Объявляет — FString Left;
171     Объявляет — FString Right;
172     Вызывает InDMXValueStr.Split(TEXT("/"), &Left, &Right)
174     Вызывает LexTryParseString(this->Value, *Left)
175     Вызывает LexTryParseString(this->ValueSize, *Right)
```

<a id="sym-869471"></a>

## FDMXImportGDTFDMXChannel::ParseOffset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXImportGDTF.cpp, строка 182 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FDMXImportGDTFDMXChannel::ParseOffset(const FString & InOffsetStr)
```

AST · строки 182–203

```
186 Если (InOffsetStr.IsEmpty())
188   Возвращает false
191 Вызывает Offset.Empty()
192 Объявляет — TArray<FString> OffsetStrArray;
193 Вызывает InOffsetStr.ParseIntoArray(OffsetStrArray, TEXT(","))
195 Цикл — for (int32 OffsetIndex = 0; OffsetIndex < OffsetStrArray.Num(); ++OffsetIndex)
197   Объявляет — int32 OffsetValue;
198   Вызывает LexTryParseString(OffsetValue, *OffsetStrArray[OffsetIndex])
199   Вызывает Offset.Add(OffsetValue)
202 Возвращает true
```

<a id="sym-869472"></a>

## UDMXImportGDTFDMXModes::GetDMXChannelFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXImportGDTF.cpp, строка 207 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FDMXImportGDTFChannelFunction> UDMXImportGDTFDMXModes::GetDMXChannelFunctions(const FDMXImportGDTFDMXMode & InMode)
```

AST · строки 207–217

```
211 Объявляет — TArray<FDMXImportGDTFChannelFunction> Channels;
212 Перебор — for (const FDMXImportGDTFDMXChannel& ModeChannel : InMode.DMXChannels)
214   Вызывает Channels.Add(ModeChannel.LogicalChannel.ChannelFunction)
216 Возвращает MoveTemp(Channels)
```

<a id="sym-869473"></a>

## UDMXLibrary::UDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 28 · function

```
UDMXLibrary::UDMXLibrary()
```

AST · строки 28–32

```
30 Объявляет — const FName GeneralSceneDescriptionName = FName(GetName() + TEXT("_MVRGeneralSceneDescription"));
31 Записывает в GeneralSceneDescription значение NewObject<UDMXMVRGeneralSceneDescription>(this, GeneralSceneDescriptionName, RF_Public)
```

<a id="sym-869474"></a>

## UDMXLibrary::PostInitProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 34 · function

```
void UDMXLibrary::PostInitProperties()
```

AST · строки 34–43

```
36 Вызывает Super::PostInitProperties()
38 Если (!IsTemplate())
40   Вызывает FDMXPortManager::Get().OnPortsChanged.AddUObject(this, &UDMXLibrary::UpdatePorts)
41   Вызывает UpdatePorts()
```

<a id="sym-869475"></a>

## UDMXLibrary::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 45 · function

```
void UDMXLibrary::Serialize(FArchive & Ar)
```

AST · строки 45–62

```
47 Вызывает Super::Serialize(Ar)
49 Ветка препроцессора — #if WITH_EDITOR
50   Если (Ar.IsLoading())
52     Если (Ar.CustomVer(FDMXRuntimeMainStreamObjectVersion::GUID) < FDMXRuntimeMainStreamObjectVersion::DMXFixturePatchHasFixtureID)
54       Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = GetEntitiesTypeCast<UDMXEntityFixturePatch>();
55       Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
57         Вызывает FixturePatch->GenerateFixtureID()
```

<a id="sym-869476"></a>

## UDMXLibrary::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 64 · function

```
void UDMXLibrary::PostLoad()
```

AST · строки 64–95

```
66 Вызывает Super::PostLoad()
68 Если (!HasAnyFlags(RF_ClassDefaultObject))
70   Ветка препроцессора — #if WITH_EDITOR
72     Объявляет — bool bNeedsUpgradeFromControllersToPorts = Entities.ContainsByPredicate([](UDMXEntity* Entity) { return Cast<UDMXEntityController>(Entity) != nullptr; });
75     Если (bNeedsUpgradeFromControllersToPorts)
77       Вызывает UpgradeFromControllersToPorts()
81   Вызывает UpdatePorts()
84   Объявляет — TArray<UDMXEntity*> CachedEntities = Entities;
85   Перебор — for (UDMXEntity* Entity : CachedEntities)
88     Если (!ensure(Entity))
90       Вызывает UE_LOGF(LogDMXRuntime, Warning, "Invalid Entity found in Library %ls. Please resave the library.", *GetName())
91       Вызывает Entities.Remove(Entity)
```

<a id="sym-869477"></a>

## UDMXLibrary::PostLoad::__anonfce82fd20102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 72 · function

```
UDMXLibrary::PostLoad::__anonfce82fd20102(UDMXEntity* Entity)
```

Лямбда AST · строки 72–74

```
72 Захват лямбды — []
73 Возвращает Cast<UDMXEntityController>(Entity) != nullptr
```

<a id="sym-869478"></a>

## UDMXLibrary::PostDuplicate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 97 · function

```
void UDMXLibrary::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 97–124

```
99 Вызывает Super::PostDuplicate(DuplicateMode)
101 Если (DuplicateMode != EDuplicateMode::Normal)
103   Завершает вызов без значения
108 Объявляет — TArray<UDMXEntity*> ValidEntities;
109 Перебор — for (UDMXEntity* Entity : Entities)
112   Если (ensure(Entity))
114     Вызывает Entity->RefreshID()
115     Вызывает ValidEntities.Add(Entity)
120 Записывает в Entities значение ValidEntities
123 Вызывает UpdatePorts()
```

<a id="sym-869479"></a>

## UDMXLibrary::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 127 · function

```
void UDMXLibrary::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 127–150

```
129 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
131 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
132 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
133 Объявляет — const UScriptStruct* InputPortReferenceStruct = FDMXInputPortReference::StaticStruct();
134 Объявляет — const UScriptStruct* OutputPortReferenceStruct = FDMXOutputPortReference::StaticStruct();
135 Объявляет — const UStruct* PropertyOwnerStruct = Property ? Property->GetOwnerStruct() : nullptr;
137 Если (PropertyName == FDMXInputPortReference::GetEnabledFlagPropertyName() || PropertyName == FDMXOutputPortReference::GetEnabledFlagPropertyName() || (InputPortReferenceStruct && InputPortReferenceStruct == PropertyOwnerStruct) || (OutputPortReferenceStruct && OutputPortReferenceStruct == PropertyOwnerStruct))
142   Вызывает UpdatePorts()
146 Вызывает Entities.RemoveAll([](UDMXEntity* Entity) { return !IsValid(Entity); })
```

<a id="sym-869480"></a>

## UDMXLibrary::PostEditChangeProperty::__anonfce82fd20202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 147 · function

```
UDMXLibrary::PostEditChangeProperty::__anonfce82fd20202(UDMXEntity* Entity)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — []
148 Возвращает !IsValid(Entity)
```

<a id="sym-869481"></a>

## UDMXLibrary::RegisterEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 153 · function

```
void UDMXLibrary::RegisterEntity(UDMXEntity * Entity)
```

AST · строки 153–169

```
155 Если (!ensureAlwaysMsgf(IsValid(Entity), TEXT("Trying to register Entity with DMX Library, but DMX Entity is not valid.")))
157   Завершает вызов без значения
160 Если (!ensureAlwaysMsgf(!Entities.Contains(Entity), TEXT("Trying to register Entity %s with DMX Library, but Entity was already added."), *Entity->Name))
162   Завершает вызов без значения
165 Вызывает Entities.Add(Entity)
166 Записывает в LastAddedEntity значение Entity
168 Вызывает OnEntitiesAddedDelegate.Broadcast(this, TArray<UDMXEntity*>({ Entity }))
```

<a id="sym-869482"></a>

## UDMXLibrary::UnregisterEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 171 · function

```
void UDMXLibrary::UnregisterEntity(UDMXEntity * Entity)
```

AST · строки 171–178

```
173 Если (Entities.Contains(Entity))
175   Вызывает Entities.Remove(Entity)
176   Вызывает OnEntitiesRemovedDelegate.Broadcast(this, TArray<UDMXEntity*>({ Entity }))
```

<a id="sym-869483"></a>

## UDMXLibrary::GetOrCreateEntityObject

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 180 · function

```
UDMXEntity * UDMXLibrary::GetOrCreateEntityObject(const FString & InName,TSubclassOf<UDMXEntity> DMXEntityClass)
```

AST с фрагментами · строки 180–205

```
182 Если (DMXEntityClass == nullptr)
184   Записывает в DMXEntityClass значение UDMXEntity::StaticClass()
187 Если (!InName.IsEmpty())
189   Перебор — for (UDMXEntity* Entity : Entities)
191     Если (Entity != nullptr && Entity->IsA(DMXEntityClass) && Entity->GetDisplayName() == InName)
193       Возвращает Entity
198 Объявляет — UDMXEntity* Entity = NewObject<UDMXEntity>(this, DMXEntityClass, NAME_None, RF_Transactional);
199 Вызывает Entity->SetName(InName)
200 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AddEntity(Entity);
202 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Entity;
```

<a id="sym-869484"></a>

## UDMXLibrary::FindEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 207 · function

```
UDMXEntity * UDMXLibrary::FindEntity(const FString & InSearchName) const
```

AST · строки 207–219

```
209 Объявляет — TObjectPtr<UDMXEntity> const* Entity = Entities.FindByPredicate([&InSearchName](const UDMXEntity* InEntity)->bool { return InEntity && InEntity->GetDisplayName().Equals(InSearchName); });
214 Если (Entity != nullptr)
216   Возвращает *Entity
218 Возвращает nullptr
```

<a id="sym-869485"></a>

## UDMXLibrary::FindEntity::__anonfce82fd20302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 210 · function

```
bool UDMXLibrary::FindEntity::__anonfce82fd20302(const UDMXEntity* InEntity)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [&InSearchName]
211 Возвращает InEntity && InEntity->GetDisplayName().Equals(InSearchName)
```

<a id="sym-869486"></a>

## UDMXLibrary::FindEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 221 · function

```
UDMXEntity * UDMXLibrary::FindEntity(const FGuid & Id)
```

AST · строки 221–232

```
223 Перебор — for (UDMXEntity* Entity : Entities)
225   Если (IsValid(Entity) && Entity->GetID() == Id)
227     Возвращает Entity
231 Возвращает nullptr
```

<a id="sym-869487"></a>

## UDMXLibrary::FindEntityIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 234 · function

```
int32 UDMXLibrary::FindEntityIndex(UDMXEntity * InEntity) const
```

Возвращает результат Entities.Find с аргументами InEntity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает Entities.Find(InEntity)
```

<a id="sym-869488"></a>

## UDMXLibrary::AddEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 239 · function

```
void UDMXLibrary::AddEntity(UDMXEntity * InEntity)
```

AST с фрагментами · строки 239–263

```
243 Вызывает check(InEntity)
244 Вызывает check(!Entities.Contains(InEntity))
246 Вызывает Entities.Add(InEntity)
247 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InEntity->SetParentLibrary(this);
249 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Check for unique Id for (UDMXEntity* Entity : Entities)
254 Если (Entity && InEntity->GetID() == Entity->GetID())
256   Вызывает InEntity->RefreshID()
257   Выходит из ближайшего цикла или switch — break;
261 Вызывает OnEntitiesAddedDelegate.Broadcast(this, TArray<UDMXEntity*>({ InEntity }))
262 Вызывает OnEntitiesUpdated_DEPRECATED.Broadcast(this)
```

<a id="sym-869489"></a>

## UDMXLibrary::SetEntityIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 265 · function

```
void UDMXLibrary::SetEntityIndex(UDMXEntity * InEntity,const int32 NewIndex)
```

AST · строки 265–321

```
267 Если (NewIndex < 0)
269   Завершает вызов без значения
272 Объявляет — const int32&& OldIndex = Entities.Find(InEntity);
273 Если (OldIndex == INDEX_NONE || OldIndex == NewIndex)
275   Завершает вызов без значения
278 Если (NewIndex == OldIndex + 1)
280   Завершает вызов без значения
284 Если (NewIndex == OldIndex - 1)
286   Вызывает Entities.SwapMemory(OldIndex, NewIndex)
288 Иначе
290   Если (NewIndex >= Entities.Num())
292     Вызывает Entities.RemoveAt(OldIndex, EAllowShrinking::No)
293     Вызывает Entities.Add(InEntity)
294     Завершает вызов без значения
302   Если (NewIndex > OldIndex)
305     Цикл — for (int32 EntityIndex = OldIndex; EntityIndex < NewIndex - 1; ++EntityIndex)
307       Записывает в Entities[EntityIndex] значение Entities[EntityIndex + 1]
309     Записывает в Entities[NewIndex - 1] значение InEntity
311   Иначе
314     Цикл — for (int32 EntityIndex = OldIndex; EntityIndex > NewIndex; --EntityIndex)
316       Записывает в Entities[EntityIndex] значение Entities[EntityIndex - 1]
318     Записывает в Entities[NewIndex] значение InEntity
```

<a id="sym-869490"></a>

## UDMXLibrary::RemoveEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 323 · function

```
void UDMXLibrary::RemoveEntity(const FString & EntityName)
```

AST с фрагментами · строки 323–342

```
327 Объявляет — int32 EntityIndex = Entities.IndexOfByPredicate([&EntityName] (const UDMXEntity* Entity)->bool { return Entity && Entity->GetDisplayName().Equals(EntityName); });
332 Если (EntityIndex != INDEX_NONE)
334   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Entities[EntityIndex]->SetParentLibrary(nullptr);
336   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Entities.RemoveAt(EntityIndex);
339   Вызывает OnEntitiesRemovedDelegate.Broadcast(this, TArray<UDMXEntity*>({ Entities[EntityIndex] }))
340   Вызывает OnEntitiesUpdated_DEPRECATED.Broadcast(this)
```

<a id="sym-869491"></a>

## UDMXLibrary::RemoveEntity::__anonfce82fd20402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 328 · function

```
bool UDMXLibrary::RemoveEntity::__anonfce82fd20402(const UDMXEntity* Entity)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [&EntityName]
329 Возвращает Entity && Entity->GetDisplayName().Equals(EntityName)
```

<a id="sym-869492"></a>

## UDMXLibrary::RemoveEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 344 · function

```
void UDMXLibrary::RemoveEntity(UDMXEntity * InEntity)
```

AST с фрагментами · строки 344–355

```
348 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InEntity->SetParentLibrary(nullptr);
350 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Entities.Remove(InEntity);
353 Вызывает OnEntitiesRemovedDelegate.Broadcast(this, TArray<UDMXEntity*>({ InEntity }))
354 Вызывает OnEntitiesUpdated_DEPRECATED.Broadcast(this)
```

<a id="sym-869493"></a>

## UDMXLibrary::RemoveAllEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 357 · function

```
void UDMXLibrary::RemoveAllEntities()
```

AST с фрагментами · строки 357–375

```
361 Объявляет — TArray<UDMXEntity*> OldEntities = Entities;
362 Перебор — for (UDMXEntity* Entity : Entities)
364   Если (Entity)
366     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Entity->SetParentLibrary(nullptr);
368     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
371 Вызывает Entities.Empty()
373 Вызывает OnEntitiesRemovedDelegate.Broadcast(this, TArray<UDMXEntity*>({ OldEntities }))
374 Вызывает OnEntitiesUpdated_DEPRECATED.Broadcast(this)
```

<a id="sym-869494"></a>

## UDMXLibrary::GetEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 377 · function

```
const TArray<UDMXEntity * > & UDMXLibrary::GetEntities() const
```

Границы Ctags · строки 377–380

```
379 Возвращает Entities
```

<a id="sym-869495"></a>

## UDMXLibrary::GetEntitiesOfType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 382 · function

```
TArray<UDMXEntity * > UDMXLibrary::GetEntitiesOfType(TSubclassOf<UDMXEntity> InEntityClass) const
```

AST · строки 382–388

```
384 Возвращает Entities.FilterByPredicate([&InEntityClass](const UDMXEntity* Entity) { return Entity && Entity->IsA(InEntityClass); })
```

<a id="sym-869496"></a>

## UDMXLibrary::GetEntitiesOfType::__anonfce82fd20502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 385 · function

```
UDMXLibrary::GetEntitiesOfType::__anonfce82fd20502(const UDMXEntity* Entity)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [&InEntityClass]
386 Возвращает Entity && Entity->IsA(InEntityClass)
```

<a id="sym-869497"></a>

## UDMXLibrary::ForEachEntityOfTypeWithBreak

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 390 · function

```
void UDMXLibrary::ForEachEntityOfTypeWithBreak(TSubclassOf<UDMXEntity> InEntityClass,TFunction<bool (UDMXEntity *)> Predicate) const
```

AST · строки 390–402

```
392 Перебор — for (UDMXEntity* Entity : Entities)
394   Если (Entity != nullptr && Entity->IsA(InEntityClass))
396     Если (!Predicate(Entity))
398       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-869498"></a>

## UDMXLibrary::ForEachEntityOfType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 404 · function

```
void UDMXLibrary::ForEachEntityOfType(TSubclassOf<UDMXEntity> InEntityClass,TFunction<void (UDMXEntity *)> Predicate) const
```

AST · строки 404–413

```
406 Перебор — for (UDMXEntity* Entity : Entities)
408   Если (Entity != nullptr && Entity->IsA(InEntityClass))
410     Вызывает Predicate(Entity)
```

<a id="sym-869499"></a>

## UDMXLibrary::GetOnEntitiesAdded

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 415 · function

```
FDMXOnEntityArrayChangedDelegate & UDMXLibrary::GetOnEntitiesAdded()
```

Границы Ctags · строки 415–418

```
417 Возвращает OnEntitiesAddedDelegate
```

<a id="sym-869500"></a>

## UDMXLibrary::GetOnEntitiesRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 420 · function

```
FDMXOnEntityArrayChangedDelegate & UDMXLibrary::GetOnEntitiesRemoved()
```

Границы Ctags · строки 420–423

```
422 Возвращает OnEntitiesRemovedDelegate
```

<a id="sym-869501"></a>

## UDMXLibrary::GetOnEntitiesUpdated

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 425 · function

```
FOnEntitiesUpdated_DEPRECATED & UDMXLibrary::GetOnEntitiesUpdated()
```

Границы Ctags · строки 425–428

```
427 Возвращает OnEntitiesUpdated_DEPRECATED
```

<a id="sym-869502"></a>

## UDMXLibrary::GetAllLocalUniversesIDsInPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 430 · function

```
TSet<int32> UDMXLibrary::GetAllLocalUniversesIDsInPorts() const
```

AST · строки 430–445

```
432 Объявляет — TSet<int32> Result;
433 Перебор — for (const FDMXPortSharedRef& Port : GenerateAllPortsSet())
435   Цикл — for (int32 UniverseID = Port->GetLocalUniverseStart(); UniverseID <= Port->GetLocalUniverseEnd(); UniverseID++)
437     Если (!Result.Contains(UniverseID))
439       Вызывает Result.Add(UniverseID)
444 Возвращает Result
```

<a id="sym-869503"></a>

## UDMXLibrary::GenerateAllPortsSet

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 447 · function

```
TSet<FDMXPortSharedRef> UDMXLibrary::GenerateAllPortsSet() const
```

AST · строки 447–461

```
449 Объявляет — TSet<FDMXPortSharedRef> Result;
450 Перебор — for (const FDMXInputPortSharedRef& InputPort : InputPorts)
452   Вызывает Result.Add(InputPort)
455 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : OutputPorts)
457   Вызывает Result.Add(OutputPort)
460 Возвращает Result
```

<a id="sym-869504"></a>

## UDMXLibrary::UpdatePorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 463 · function

```
void UDMXLibrary::UpdatePorts()
```

AST · строки 463–569

```
465 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
466 Вызывает check(ProtocolSettings)
469 Вызывает PortReferences.InputPortReferences.RemoveAll([ProtocolSettings](const FDMXInputPortReference& InputPortReference) { const FGuid& PortGuid = InputPortReference.GetPortGuid(); bool bPortExists = ProtocolSettings->InputPortConfigs.ContainsByPredicate([PortGuid](const FDMXInputPortConfig & InputPortConfig) { return InputPortConfig.GetPortGuid() == PortGuid; }); return !bPortExists; })
479 Вызывает PortReferences.OutputPortReferences.RemoveAll([ProtocolSettings](const FDMXOutputPortReference& OutputPortReference) { const FGuid& PortGuid = OutputPortReference.GetPortGuid(); bool bPortExists = ProtocolSettings->OutputPortConfigs.ContainsByPredicate([PortGuid](const FDMXOutputPortConfig& OutputPortConfig) { return OutputPortConfig.GetPortGuid() == PortGuid; }); return !bPortExists; })
490 Цикл — for (int32 IndexInputPortConfig = 0; IndexInputPortConfig < ProtocolSettings->InputPortConfigs.Num(); IndexInputPortConfig++)
492   Объявляет — const FGuid& InputPortGuid = ProtocolSettings->InputPortConfigs[IndexInputPortConfig].GetPortGuid();
494   Объявляет — bool bInputPortExists = PortReferences.InputPortReferences.ContainsByPredicate([InputPortGuid](const FDMXInputPortReference& InputPortReference) { return InputPortReference.GetPortGuid() == InputPortGuid; });
498   Если (!bInputPortExists)
501     Объявляет — bool bEnabled = true;
503     Если (PortReferences.InputPortReferences.IsValidIndex(IndexInputPortConfig))
505       Вызывает PortReferences.InputPortReferences.Insert(FDMXInputPortReference(InputPortGuid, bEnabled), IndexInputPortConfig)
507     Иначе
509       Вызывает PortReferences.InputPortReferences.Add(FDMXInputPortReference(InputPortGuid, bEnabled))
514 Цикл — for (int32 IndexOutputPortConfig = 0; IndexOutputPortConfig < ProtocolSettings->OutputPortConfigs.Num(); IndexOutputPortConfig++)
516   Объявляет — const FGuid& OutputPortGuid = ProtocolSettings->OutputPortConfigs[IndexOutputPortConfig].GetPortGuid();
518   Объявляет — bool bOutputPortExists = PortReferences.OutputPortReferences.ContainsByPredicate([OutputPortGuid](const FDMXOutputPortReference& OutputPortReference) { return OutputPortReference.GetPortGuid() == OutputPortGuid; });
522   Если (!bOutputPortExists)
525     Объявляет — bool bEnabled = true;
527     Если (PortReferences.OutputPortReferences.IsValidIndex(IndexOutputPortConfig))
529       Вызывает PortReferences.OutputPortReferences.Insert(FDMXOutputPortReference(OutputPortGuid, bEnabled), IndexOutputPortConfig)
531     Иначе
533       Вызывает PortReferences.OutputPortReferences.Add(FDMXOutputPortReference(OutputPortGuid, bEnabled))
539 Вызывает InputPorts.Reset()
540 Вызывает OutputPorts.Reset()
542 Перебор — for (const FDMXInputPortReference& InputPortReference : PortReferences.InputPortReferences)
544   Если (InputPortReference.IsEnabledFlagSet())
546     Объявляет — const FGuid& PortGuid = InputPortReference.GetPortGuid();
547     Объявляет — FDMXInputPortSharedPtr InputPort = FDMXPortManager::Get().FindInputPortByGuid(PortGuid);
549     Если (InputPort.IsValid())
551       Вызывает InputPorts.Add(InputPort.ToSharedRef())
556 Перебор — for (const FDMXOutputPortReference& OutputPortReference : PortReferences.OutputPortReferences)
558   Если (OutputPortReference.IsEnabledFlagSet())
560     Объявляет — const FGuid& PortGuid = OutputPortReference.GetPortGuid();
561     Объявляет — FDMXOutputPortSharedPtr OutputPort = FDMXPortManager::Get().FindOutputPortByGuid(PortGuid);
563     Если (OutputPort)
565       Вызывает OutputPorts.Add(OutputPort.ToSharedRef())
```

<a id="sym-869505"></a>

## UDMXLibrary::UpdatePorts::__anonfce82fd20602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 469 · function

```
UDMXLibrary::UpdatePorts::__anonfce82fd20602(const FDMXInputPortReference& InputPortReference)
```

Лямбда AST · строки 469–477

```
469 Захват лямбды — [ProtocolSettings]
470 Объявляет — const FGuid& PortGuid = InputPortReference.GetPortGuid();
472 Объявляет — bool bPortExists = ProtocolSettings->InputPortConfigs.ContainsByPredicate([PortGuid](const FDMXInputPortConfig & InputPortConfig) { return InputPortConfig.GetPortGuid() == PortGuid; });
476 Возвращает !bPortExists
```

<a id="sym-869506"></a>

## UDMXLibrary::UpdatePorts::__anonfce82fd20602::__anonfce82fd20702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 472 · function

```
UDMXLibrary::UpdatePorts::__anonfce82fd20602::__anonfce82fd20702(const FDMXInputPortConfig & InputPortConfig)
```

Лямбда AST · строки 472–474

```
472 Захват лямбды — [PortGuid]
473 Возвращает InputPortConfig.GetPortGuid() == PortGuid
```

<a id="sym-869507"></a>

## UDMXLibrary::UpdatePorts::__anonfce82fd20802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 479 · function

```
UDMXLibrary::UpdatePorts::__anonfce82fd20802(const FDMXOutputPortReference& OutputPortReference)
```

Лямбда AST · строки 479–487

```
479 Захват лямбды — [ProtocolSettings]
480 Объявляет — const FGuid& PortGuid = OutputPortReference.GetPortGuid();
482 Объявляет — bool bPortExists = ProtocolSettings->OutputPortConfigs.ContainsByPredicate([PortGuid](const FDMXOutputPortConfig& OutputPortConfig) { return OutputPortConfig.GetPortGuid() == PortGuid; });
486 Возвращает !bPortExists
```

<a id="sym-869508"></a>

## UDMXLibrary::UpdatePorts::__anonfce82fd20802::__anonfce82fd20902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 482 · function

```
UDMXLibrary::UpdatePorts::__anonfce82fd20802::__anonfce82fd20902(const FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 482–484

```
482 Захват лямбды — [PortGuid]
483 Возвращает OutputPortConfig.GetPortGuid() == PortGuid
```

<a id="sym-869509"></a>

## UDMXLibrary::UpdatePorts::__anonfce82fd20a02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 494 · function

```
UDMXLibrary::UpdatePorts::__anonfce82fd20a02(const FDMXInputPortReference& InputPortReference)
```

Лямбда AST · строки 494–496

```
494 Захват лямбды — [InputPortGuid]
495 Возвращает InputPortReference.GetPortGuid() == InputPortGuid
```

<a id="sym-869510"></a>

## UDMXLibrary::UpdatePorts::__anonfce82fd20b02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 518 · function

```
UDMXLibrary::UpdatePorts::__anonfce82fd20b02(const FDMXOutputPortReference& OutputPortReference)
```

Лямбда AST · строки 518–520

```
518 Захват лямбды — [OutputPortGuid]
519 Возвращает OutputPortReference.GetPortGuid() == OutputPortGuid
```

<a id="sym-869511"></a>

## UDMXLibrary::SetMVRGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 571 · function

```
void UDMXLibrary::SetMVRGeneralSceneDescription(UDMXMVRGeneralSceneDescription * NewGeneralSceneDescription)
```

Выполняет присваивание GeneralSceneDescription из NewGeneralSceneDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 571–574

```
573 Записывает в GeneralSceneDescription значение NewGeneralSceneDescription
```

<a id="sym-869512"></a>

## UDMXLibrary::UpdateGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 577 · function

```
UDMXMVRGeneralSceneDescription * UDMXLibrary::UpdateGeneralSceneDescription()
```

AST · строки 577–586

```
579 Если (ensureAlwaysMsgf(GeneralSceneDescription, TEXT("Trying to update General Scene Description of %s, but the General Scene Description is not valid."), *GetName()))
581   Вызывает GeneralSceneDescription->WriteDMXLibrary(*this)
582   Возвращает GeneralSceneDescription
585 Возвращает nullptr
```

<a id="sym-869513"></a>

## UDMXLibrary::UpgradeFromControllersToPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 590 · function

```
void UDMXLibrary::UpgradeFromControllersToPorts()
```

AST с фрагментами · строки 590–822

```
595 Объявляет — bool bNeedsUpgradeFromControllersToPorts = Entities.ContainsByPredicate([](UDMXEntity* Entity) { return Cast<UDMXEntityController>(Entity) != nullptr; });
599 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
821 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-869514"></a>

## UDMXLibrary::UpgradeFromControllersToPorts::__anonfce82fd20c02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 595 · function

```
UDMXLibrary::UpgradeFromControllersToPorts::__anonfce82fd20c02(UDMXEntity* Entity)
```

Лямбда AST · строки 595–597

```
595 Захват лямбды — []
596 Возвращает Cast<UDMXEntityController>(Entity) != nullptr
```

<a id="sym-869515"></a>

## UDMXLibrary::UpgradeFromControllersToPorts::Local::EnableInputPortRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 607 · function

```
void UDMXLibrary::UpgradeFromControllersToPorts::Local::EnableInputPortRef(UDMXLibrary * ThisLibrary,const FGuid & PortGuid)
```

AST · строки 607–616

```
609 Вызывает ThisLibrary->UpdatePorts()
611 Объявляет — FDMXInputPortReference* ExistingPortRef = ThisLibrary->PortReferences.InputPortReferences.FindByPredicate([PortGuid](const FDMXInputPortReference& InputPortRef) { return InputPortRef.GetPortGuid() == PortGuid; });
615 Записывает в *ExistingPortRef значение FDMXInputPortReference(PortGuid, true)
```

<a id="sym-869516"></a>

## UDMXLibrary::UpgradeFromControllersToPorts::Local::EnableInputPortRef::__anonfce82fd20d02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 611 · function

```
UDMXLibrary::UpgradeFromControllersToPorts::Local::EnableInputPortRef::__anonfce82fd20d02(const FDMXInputPortReference& InputPortRef)
```

Лямбда AST · строки 611–613

```
611 Захват лямбды — [PortGuid]
612 Возвращает InputPortRef.GetPortGuid() == PortGuid
```

<a id="sym-869517"></a>

## UDMXLibrary::UpgradeFromControllersToPorts::Local::EnableOutputPortRef

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 618 · function

```
void UDMXLibrary::UpgradeFromControllersToPorts::Local::EnableOutputPortRef(UDMXLibrary * ThisLibrary,const FGuid & PortGuid)
```

AST · строки 618–627

```
620 Вызывает ThisLibrary->UpdatePorts()
622 Объявляет — FDMXOutputPortReference* ExistingPortRef = ThisLibrary->PortReferences.OutputPortReferences.FindByPredicate([PortGuid](const FDMXOutputPortReference& OutputPortRef) { return OutputPortRef.GetPortGuid() == PortGuid; });
626 Записывает в *ExistingPortRef значение FDMXOutputPortReference(PortGuid, true)
```

<a id="sym-869518"></a>

## UDMXLibrary::UpgradeFromControllersToPorts::Local::EnableOutputPortRef::__anonfce82fd20e02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 622 · function

```
UDMXLibrary::UpgradeFromControllersToPorts::Local::EnableOutputPortRef::__anonfce82fd20e02(const FDMXOutputPortReference& OutputPortRef)
```

Лямбда AST · строки 622–624

```
622 Захват лямбды — [PortGuid]
623 Возвращает OutputPortRef.GetPortGuid() == PortGuid
```

<a id="sym-869519"></a>

## UDMXLibrary::UpgradeFromControllersToPorts::__anonfce82fd20f02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 681 · function

```
UDMXLibrary::UpgradeFromControllersToPorts::__anonfce82fd20f02(FDMXInputPortConfig& InputPortConfig)
```

Лямбда AST · строки 681–685

```
681 Захват лямбды — [VoidController, &InterfaceIPAddress_DEPRECATED, &ProtocolName, FixedExternUniverseStart]
682 Возвращает InputPortConfig.GetProtocolName() == ProtocolName && InputPortConfig.GetExternUniverseStart() == FixedExternUniverseStart
```

<a id="sym-869520"></a>

## UDMXLibrary::UpgradeFromControllersToPorts::__anonfce82fd21002

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 720 · function

```
UDMXLibrary::UpgradeFromControllersToPorts::__anonfce82fd21002(FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 720–724

```
720 Захват лямбды — [VoidController, &InterfaceIPAddress_DEPRECATED, &ProtocolName, FixedExternUniverseStart]
721 Возвращает OutputPortConfig.GetProtocolName() == ProtocolName && OutputPortConfig.GetExternUniverseStart() == FixedExternUniverseStart
```

<a id="sym-869521"></a>

## UDMXLibrary::UpgradeFromControllersToPorts::__anonfce82fd21102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Library/DMXLibrary.cpp, строка 761 · function

```
UDMXLibrary::UpgradeFromControllersToPorts::__anonfce82fd21102(FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 761–766

```
761 Захват лямбды — [VoidController, &InterfaceIPAddress_DEPRECATED, &ProtocolName]
762 Возвращает OutputPortConfig.GetDeviceAddress() == InterfaceIPAddress_DEPRECATED && OutputPortConfig.GetProtocolName() == ProtocolName && OutputPortConfig.GetCommunicationType() == EDMXCommunicationType::Unicast
```

<a id="sym-869522"></a>

## UDMXMVRAssetImportData::SetSourceFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRAssetImportData.cpp, строка 10 · function

```
void UDMXMVRAssetImportData::SetSourceFile(const FString & InFilePathAndName)
```

AST · строки 10–25

```
12 Записывает в FilePathAndName значение InFilePathAndName
14 Объявляет — FAssetImportInfo Info;
15 Вызывает Info.Insert(FAssetImportInfo::FSourceFile(FilePathAndName))
16 Записывает в SourceData значение Info
18 Если (!FPaths::FileExists(FilePathAndName))
20   Завершает вызов без значения
23 Вызывает RawSourceData.ByteArray.Reset()
24 Вызывает FFileHelper::LoadFileToArray(RawSourceData.ByteArray, *FilePathAndName)
```

<a id="sym-869523"></a>

## UDMXMVRAssetImportData::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRAssetImportData.cpp, строка 28 · function

```
void UDMXMVRAssetImportData::PostLoad()
```

AST · строки 28–37

```
30 Вызывает Super::PostLoad()
32 Ветка препроцессора — #if WITH_EDITOR
33   Объявляет — FAssetImportInfo Info;
34   Вызывает Info.Insert(FAssetImportInfo::FSourceFile(FilePathAndName))
35   Записывает в SourceData значение Info
```

<a id="sym-869524"></a>

## UDMXMVRAssetUserData::GetMVRAssetUserData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRAssetUserData.cpp, строка 12 · function

```
UDMXMVRAssetUserData * UDMXMVRAssetUserData::GetMVRAssetUserData(const AActor & Actor)
```

AST · строки 12–20

```
14 Если (UActorComponent* RootComponent = Actor.GetRootComponent())
16   Возвращает RootComponent->GetAssetUserData<UDMXMVRAssetUserData>()
19 Возвращает nullptr
```

<a id="sym-869525"></a>

## UDMXMVRAssetUserData::GetMVRAssetUserDataValueForKey

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRAssetUserData.cpp, строка 22 · function

```
FString UDMXMVRAssetUserData::GetMVRAssetUserDataValueForKey(const AActor & Actor,const FName Key)
```

AST · строки 22–31

```
24 Если (UDMXMVRAssetUserData* MVRAssetUserData = GetMVRAssetUserData(Actor))
26   Объявляет — const FString* const ValuePtr = MVRAssetUserData->MetaData.Find(Key);
27   Возвращает ValuePtr ? *ValuePtr : FString()
30 Возвращает FString()
```

<a id="sym-869526"></a>

## UDMXMVRAssetUserData::SetMVRAssetUserDataValueForKey

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRAssetUserData.cpp, строка 33 · function

```
bool UDMXMVRAssetUserData::SetMVRAssetUserDataValueForKey(AActor & InOutActor,FName InKey,const FString & InValue)
```

AST · строки 33–53

```
36 Если (UActorComponent* RootComponent = InOutActor.GetRootComponent())
38   Объявляет — UDMXMVRAssetUserData* MVRUserData = RootComponent->GetAssetUserData<UDMXMVRAssetUserData>();
39   Если (!MVRUserData)
41     Записывает в MVRUserData значение NewObject<UDMXMVRAssetUserData>(&InOutActor, NAME_None, RF_Public | RF_Transactional)
42     Вызывает RootComponent->AddAssetUserData(MVRUserData)
46   Вызывает MVRUserData->MetaData.Add(InKey, InValue)
47   Вызывает MVRUserData->MetaData.KeySort(FNameLexicalLess())
49   Возвращает true
52 Возвращает false
```

<a id="sym-869527"></a>

## FDMXMVRFixtureActorAssetHierarchy::FDMXVRAssetNode::FDMXVRAssetNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 27 · function

```
FDMXMVRFixtureActorAssetHierarchy::FDMXVRAssetNode::FDMXVRAssetNode(FTopLevelAssetPath InClassPath,FString InClassName)
```

AST · строки 27–30

```
28 Инициализирует — : ClassName(InClassName) , ClassPath(InClassPath)
30 Пустое тело функции.
```

<a id="sym-869528"></a>

## FDMXMVRFixtureActorAssetHierarchy::FDMXVRAssetNode::AppendClassPathsOfSelfAndChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 35 · function

```
void FDMXMVRFixtureActorAssetHierarchy::FDMXVRAssetNode::AppendClassPathsOfSelfAndChildren(TArray<FTopLevelAssetPath> & OutChildClassPaths) const
```

AST · строки 35–42

```
37 Вызывает OutChildClassPaths.Add(ClassPath)
38 Перебор — for (const TSharedRef<FDMXVRAssetNode>& ChildNode : Children)
40   Вызывает ChildNode->AppendClassPathsOfSelfAndChildren(OutChildClassPaths)
```

<a id="sym-869529"></a>

## FDMXMVRFixtureActorAssetHierarchy::GetClassPathsWithInterface

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 52 · function

```
void FDMXMVRFixtureActorAssetHierarchy::GetClassPathsWithInterface(const FString & InInterfaceClassPathName,TArray<FTopLevelAssetPath> & OutClassPaths)
```

AST · строки 52–61

```
54 Объявляет — FDMXMVRFixtureActorAssetHierarchy MVRAssetHierarchy;
56 Если (MVRAssetHierarchy.ObjectClassRoot.IsValid())
58   Объявляет — const TSharedRef<FDMXVRAssetNode> StartNode = MVRAssetHierarchy.ObjectClassRoot.ToSharedRef();
59   Вызывает MVRAssetHierarchy.GetClassPathsWithInterface(InInterfaceClassPathName, OutClassPaths, StartNode)
```

<a id="sym-869530"></a>

## FDMXMVRFixtureActorAssetHierarchy::GetClassPathsWithInterface

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 64 · function

```
void FDMXMVRFixtureActorAssetHierarchy::GetClassPathsWithInterface(const FString & InInterfaceClassPathName,TArray<FTopLevelAssetPath> & OutClassPaths,const TSharedRef<FDMXVRAssetNode> & StartNode)
```

AST · строки 64–77

```
66 Если (StartNode->ImplementedInterfaces.Contains(InInterfaceClassPathName))
68   Вызывает StartNode->AppendClassPathsOfSelfAndChildren(OutClassPaths)
69   Завершает вызов без значения
73 Перебор — for (const TSharedRef<FDMXVRAssetNode>& ChildNode : StartNode->Children)
75   Вызывает GetClassPathsWithInterface(InInterfaceClassPathName, OutClassPaths, ChildNode)
```

<a id="sym-869531"></a>

## FDMXMVRFixtureActorAssetHierarchy::FDMXMVRFixtureActorAssetHierarchy

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 79 · function

```
FDMXMVRFixtureActorAssetHierarchy::FDMXMVRFixtureActorAssetHierarchy()
```

AST · строки 79–145

```
84 Объявляет — TMap<FTopLevelAssetPath, TSharedPtr<FDMXVRAssetNode>> ClassPathToNode;
88 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
89 Объявляет — TArray<FAssetData> BlueprintList;
90 Объявляет — FARFilter Filter;
91 Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
92 Вызывает Filter.RecursiveClassPathsExclusionSet.FindOrAdd(USkeletalMesh::StaticClass()->GetClassPathName())
93 Записывает в Filter.bRecursiveClasses значение true
95 Вызывает AssetRegistryModule.Get().GetAssets(Filter, BlueprintList)
97 Объявляет — FString ClassPathString;
98 Перебор — for (FAssetData& AssetData : BlueprintList)
100   Объявляет — FTopLevelAssetPath ClassPath;
101   Если (AssetData.GetTagValue(FBlueprintTags::GeneratedClassPath, ClassPathString))
103     Записывает в ClassPath значение FTopLevelAssetPath(FPackageName::ExportTextPathToObjectPath(ClassPathString))
105   Если (ClassPath.IsNull())
107     Переходит к следующей итерации — continue;
110   Объявляет — TSharedPtr<FDMXVRAssetNode>& Node = ClassPathToNode.FindOrAdd(ClassPath);
111   Если (!Node.IsValid())
113     Объявляет — const FString ClassName = AssetData.AssetName.ToString();
114     Записывает в Node значение MakeShared<FDMXVRAssetNode>(ClassPath, ClassName)
117   Вызывает SetAssetDataFields(Node, AssetData)
121 Вызывает BuildHierarchyFromLoadedClassees(ObjectClassRoot, ClassPathToNode)
124 Перебор — for (TPair<FTopLevelAssetPath, TSharedPtr<FDMXVRAssetNode>>& KVPair : ClassPathToNode)
126   Объявляет — TSharedPtr<FDMXVRAssetNode>& Node = KVPair.Value;
127   Если (Node == ObjectClassRoot)
130     Переходит к следующей итерации — continue;
132   Объявляет — TSharedPtr<FDMXVRAssetNode>* ParentNodePtr = nullptr;
133   Если (!Node->ParentClassPath.IsNull())
135     Записывает в ParentNodePtr значение ClassPathToNode.Find(Node->ParentClassPath)
137   Если (!ParentNodePtr)
139     Переходит к следующей итерации — continue;
141   Объявляет — TSharedPtr<FDMXVRAssetNode>& ParentNode = *ParentNodePtr;
142   Вызывает check(ParentNode)
143   Вызывает ParentNode->Children.Add(Node.ToSharedRef())
```

<a id="sym-869532"></a>

## FDMXMVRFixtureActorAssetHierarchy::BuildHierarchyFromLoadedClassees

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 147 · function

```
void FDMXMVRFixtureActorAssetHierarchy::BuildHierarchyFromLoadedClassees(TSharedPtr<FDMXVRAssetNode> & OutRootNode,TMap<FTopLevelAssetPath,TSharedPtr<FDMXVRAssetNode>> & InOutClassPathToNode)
```

AST · строки 147–167

```
149 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
151   Объявляет — UClass* CurrentClass = *ClassIt;
153   Если (CurrentClass->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Hidden))
155     Переходит к следующей итерации — continue;
157   Объявляет — TSharedPtr<FDMXVRAssetNode>& Node = InOutClassPathToNode.FindOrAdd(FTopLevelAssetPath(CurrentClass->GetPathName()));
158   Если (!Node.IsValid())
160     Записывает в Node значение MakeShared<FDMXVRAssetNode>(FTopLevelAssetPath(CurrentClass->GetPathName()), CurrentClass->GetPathName())
162   Вызывает SetClassFields(Node, *CurrentClass)
164 Объявляет — TSharedPtr<FDMXVRAssetNode>* ExistingRoot = InOutClassPathToNode.Find(FTopLevelAssetPath(AActor::StaticClass()->GetPathName()));
165 Вызывает check(ExistingRoot && ExistingRoot->IsValid())
166 Записывает в OutRootNode значение *ExistingRoot
```

<a id="sym-869533"></a>

## FDMXMVRFixtureActorAssetHierarchy::SetClassFields

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 169 · function

```
void FDMXMVRFixtureActorAssetHierarchy::SetClassFields(TSharedPtr<FDMXVRAssetNode> & InOutClassNode,UClass & Class)
```

AST · строки 169–188

```
172 Если (InOutClassNode->ClassPath.IsNull())
174   Записывает в InOutClassNode->ClassPath значение FTopLevelAssetPath(Class.GetPathName())
176 Если (InOutClassNode->ParentClassPath.IsNull())
178   Если (Class.GetSuperClass())
180     Записывает в InOutClassNode->ParentClassPath значение FTopLevelAssetPath(Class.GetSuperClass()->GetPathName())
184 Перебор — for (const FImplementedInterface& Interface : Class.Interfaces)
186   Вызывает InOutClassNode->ImplementedInterfaces.Add(Interface.Class->GetPathName())
```

<a id="sym-869534"></a>

## FDMXMVRFixtureActorAssetHierarchy::FindNodeByGeneratedClassPath

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 190 · function

```
TSharedPtr<FDMXVRAssetNode> FDMXMVRFixtureActorAssetHierarchy::FindNodeByGeneratedClassPath(const TSharedRef<FDMXVRAssetNode> & InRootNode,FTopLevelAssetPath InGeneratedClassPath)
```

AST · строки 190–211

```
192 Если (InRootNode->ClassPath == InGeneratedClassPath)
194   Возвращает InRootNode
197 Объявляет — TSharedPtr<FDMXVRAssetNode> ReturnNode;
199 Цикл — for (int32 ChildClassIndex = 0; !ReturnNode.IsValid() && ChildClassIndex < InRootNode->Children.Num(); ChildClassIndex++)
202   Записывает в ReturnNode значение FindNodeByGeneratedClassPath(InRootNode->Children[ChildClassIndex], InGeneratedClassPath)
204   Если (ReturnNode.IsValid())
206     Возвращает ReturnNode
210 Возвращает nullptr
```

<a id="sym-869535"></a>

## FDMXMVRFixtureActorAssetHierarchy::SetAssetDataFields

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 213 · function

```
void FDMXMVRFixtureActorAssetHierarchy::SetAssetDataFields(TSharedPtr<FDMXVRAssetNode> & InOutMXVRAssetNode,const FAssetData & InAssetData)
```

AST · строки 213–244

```
215 Если (InOutMXVRAssetNode->ClassPath.IsNull())
217   Объявляет — FString GeneratedClassPath;
218   Объявляет — UClass* AssetClass = InAssetData.GetClass();
219   Если (AssetClass && AssetClass->IsChildOf(UBlueprintGeneratedClass::StaticClass()))
221     Записывает в InOutMXVRAssetNode->ClassPath значение InAssetData.GetSoftObjectPath().GetAssetPath()
223   Иначе
223     Если (InAssetData.GetTagValue(FBlueprintTags::GeneratedClassPath, GeneratedClassPath))
225       Записывает в InOutMXVRAssetNode->ClassPath значение FTopLevelAssetPath(FPackageName::ExportTextPathToObjectPath(GeneratedClassPath))
228 Если (InOutMXVRAssetNode->ParentClassPath.IsNull())
230   Объявляет — FString ParentClassPathString;
231   Если (InAssetData.GetTagValue(FBlueprintTags::ParentClassPath, ParentClassPathString))
233     Записывает в InOutMXVRAssetNode->ParentClassPath значение FTopLevelAssetPath(FPackageName::ExportTextPathToObjectPath(ParentClassPathString))
238 Записывает в InOutMXVRAssetNode->BlueprintAssetPath значение InAssetData.GetSoftObjectPath()
241 Объявляет — TArray<FString> ImplementedInterfaces;
242 Вызывает GetImplementedInterfaceClassPathsFromAsset(InAssetData, ImplementedInterfaces)
243 Записывает в InOutMXVRAssetNode->ImplementedInterfaces значение ImplementedInterfaces
```

<a id="sym-869536"></a>

## FDMXMVRFixtureActorAssetHierarchy::GetImplementedInterfaceClassPathsFromAsset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 246 · function

```
void FDMXMVRFixtureActorAssetHierarchy::GetImplementedInterfaceClassPathsFromAsset(const FAssetData & InAssetData,TArray<FString> & OutClassPaths)
```

AST · строки 246–284

```
248 Если (!InAssetData.IsValid())
250   Завершает вызов без значения
253 Объявляет — const FString ImplementedInterfaces = InAssetData.GetTagValueRef<FString>(FBlueprintTags::ImplementedInterfaces);
254 Если (!ImplementedInterfaces.IsEmpty())
259   Объявляет — FString FullInterface;
260   Объявляет — FString CurrentString = *ImplementedInterfaces;
261   Цикл с условием — while (CurrentString.Split(TEXT("Interface="), nullptr, &FullInterface))
264     Объявляет — int32 RightParen = INDEX_NONE;
265     Если (FullInterface.FindChar(TCHAR(')'), RightParen))
268       Записывает в CurrentString значение FullInterface.Mid(RightParen)
271       Записывает в FullInterface значение *FPackageName::ExportTextPathToObjectPath(FullInterface.Left(RightParen))
274       Объявляет — FString InterfacePath;
275       Объявляет — const TCHAR* NewBuffer = FPropertyHelpers::ReadToken(*FullInterface, InterfacePath, true);
277       Если (NewBuffer)
279         Вызывает OutClassPaths.Add(InterfacePath)
```

<a id="sym-869537"></a>

## FDMXMVRFixtureActorLibrary::FDMXMVRFixtureActorLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 290 · function

```
FDMXMVRFixtureActorLibrary::FDMXMVRFixtureActorLibrary()
```

AST · строки 290–313

```
292 Объявляет — TArray<FTopLevelAssetPath> ClassPaths;
293 Вызывает FDMXMVRFixtureActorAssetHierarchy::GetClassPathsWithInterface(UDMXMVRFixtureActorInterface::StaticClass()->GetPathName(), ClassPaths)
294 Вызывает ClassPaths.RemoveAll([](const FTopLevelAssetPath& ClassPath) { return ClassPath.ToString().Contains(TEXT(".SKEL_")) || ClassPath.ToString().Contains(TEXT(".REINST_")); })
301 Объявляет — FPreviewScene PreviewScene;
302 Объявляет — TArray<UClass*> MVRFixtureActorClasses;
303 Перебор — for (const FTopLevelAssetPath& ClassPath : ClassPaths)
305   Объявляет — UClass* Class = LoadClass<UObject>(nullptr, *ClassPath.ToString());
306   Объявляет — AActor* Actor = Class ? PreviewScene.GetWorld()->SpawnActor<AActor>(Class) : nullptr;
308   Если (Actor)
310     Вызывает MVRActors.Add(Actor)
```

<a id="sym-869538"></a>

## FDMXMVRFixtureActorLibrary::FDMXMVRFixtureActorLibrary::__anon62d720470102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 295 · function

```
FDMXMVRFixtureActorLibrary::FDMXMVRFixtureActorLibrary::__anon62d720470102(const FTopLevelAssetPath& ClassPath)
```

Лямбда AST · строки 295–299

```
294 Захват лямбды — []
296 Возвращает ClassPath.ToString().Contains(TEXT(".SKEL_")) || ClassPath.ToString().Contains(TEXT(".REINST_"))
```

<a id="sym-869539"></a>

## FDMXMVRFixtureActorLibrary::FindMostAppropriateActorClassForPatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 315 · function

```
UClass * FDMXMVRFixtureActorLibrary::FindMostAppropriateActorClassForPatch(const UDMXEntityFixturePatch * Patch) const
```

AST · строки 315–399

```
317 Если (!ensureMsgf(Patch, TEXT("Invalid Fixture Patch provided when trying to find most appropriate actor class for patch. Cannot spawn Fixture Patch")))
319   Возвращает nullptr
322 Объявляет — UDMXEntityFixtureType* FixtureType = Patch->GetFixtureType();
323 Если (!FixtureType)
326   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Cannot spawn Actor for Fixture Patch, Fixture Patch '%ls'. Fixture Patch has no valid Fixture Type.", *Patch->Name)
327   Возвращает nullptr
330 Ветка препроцессора — #if WITH_EDITOR
332   Если (!FixtureType->ActorClassToSpawn.IsNull())
334     Возвращает FixtureType->ActorClassToSpawn.LoadSynchronous()
339 Объявляет — const FDMXFixtureMode* const ModePtr = Patch->GetActiveMode();
340 Если (!ModePtr)
342   Возвращает nullptr
345 Объявляет — TArray<FName> AttributesOfPatch;
346 Перебор — for (const FDMXFixtureFunction& Function : ModePtr->Functions)
348   Вызывает AttributesOfPatch.Add(Function.Attribute.Name)
350 Объявляет — TArray<FName> MatrixAttributesOfPatch;
351 Если (ModePtr->bFixtureMatrixEnabled)
353   Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : ModePtr->FixtureMatrixConfig.CellAttributes)
355     Вызывает MatrixAttributesOfPatch.Add(CellAttribute.Attribute.Name)
360 Объявляет — AActor* BestMatch = nullptr;
361 Объявляет — TArray<FName> BestMatchingAttributes;
362 Объявляет — TArray<FName> BestMatchingMatrixAttributes;
365 Объявляет — TArray<FName> SupportedAttributes;
366 Объявляет — TArray<FName> SupportedMatrixAttributes;
367 Объявляет — TArray<FName> MatchingAttributes;
368 Объявляет — TArray<FName> MatchingMatrixAttributes;
369 Перебор — for (auto& MVRActor : MVRActors)
372   Вызывает SupportedAttributes.Reset()
373   Вызывает SupportedMatrixAttributes.Reset()
374   Вызывает IDMXMVRFixtureActorInterface::Execute_OnMVRGetSupportedDMXAttributes(MVRActor, SupportedAttributes, SupportedMatrixAttributes)
376   Вызывает MatchingAttributes.Reset()
377   Вызывает MatchingMatrixAttributes.Reset()
378   Перебор — for (const FName& AttributeName : SupportedAttributes)
380     Если (AttributesOfPatch.Contains(AttributeName))
382       Вызывает MatchingAttributes.AddUnique(AttributeName)
384     Иначе
384       Если (ModePtr->bFixtureMatrixEnabled && MatrixAttributesOfPatch.Contains(AttributeName))
386         Вызывает MatchingMatrixAttributes.AddUnique(AttributeName)
390   Если (BestMatchingAttributes.Num() + BestMatchingMatrixAttributes.Num() < MatchingAttributes.Num() + MatchingMatrixAttributes.Num())
392     Записывает в BestMatch значение MVRActor
393     Записывает в BestMatchingAttributes значение MatchingAttributes
394     Записывает в BestMatchingMatrixAttributes значение MatchingMatrixAttributes
398 Возвращает BestMatch ? BestMatch->GetClass() : nullptr
```

<a id="sym-869540"></a>

## FDMXMVRFixtureActorLibrary::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRFixtureActorLibrary.cpp, строка 401 · function

```
void FDMXMVRFixtureActorLibrary::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами MVRActors. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает Collector.AddReferencedObjects(MVRActors)
```

<a id="sym-869541"></a>

## UDMXMVRGeneralSceneDescription::UDMXMVRGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 24 · function

```
UDMXMVRGeneralSceneDescription::UDMXMVRGeneralSceneDescription()
```

AST · строки 24–31

```
26 Записывает в RootNode значение CreateDefaultSubobject<UDMXMVRRootNode>("MVRRootNode")
28 Ветка препроцессора — #if WITH_EDITORONLY_DATA
29   Записывает в MVRAssetImportData значение CreateDefaultSubobject<UDMXMVRAssetImportData>(TEXT("MVRAssetImportData"))
```

<a id="sym-869542"></a>

## UDMXMVRGeneralSceneDescription::GetFixtureNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 33 · function

```
void UDMXMVRGeneralSceneDescription::GetFixtureNodes(TArray<UDMXMVRFixtureNode * > & OutFixtureNodes) const
```

AST · строки 33–39

```
35 Вызывает checkf(RootNode, TEXT("Unexpected: MVR General Scene Description Root Node is invalid."))
37 Вызывает OutFixtureNodes.Reset()
38 Вызывает RootNode->GetFixtureNodes(OutFixtureNodes)
```

<a id="sym-869543"></a>

## UDMXMVRGeneralSceneDescription::FindFixtureNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 41 · function

```
UDMXMVRFixtureNode * UDMXMVRGeneralSceneDescription::FindFixtureNode(const FGuid & FixtureUUID) const
```

AST · строки 41–50

```
43 Вызывает checkf(RootNode, TEXT("Unexpected: MVR General Scene Description Root Node is invalid."))
45 Если (TObjectPtr<UDMXMVRParametricObjectNodeBase>* ObjectNodePtr = RootNode->FindParametricObjectNodeByUUID(FixtureUUID))
47   Возвращает Cast<UDMXMVRFixtureNode>(*ObjectNodePtr)
49 Возвращает nullptr
```

<a id="sym-869544"></a>

## UDMXMVRGeneralSceneDescription::CreateFromXmlFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 53 · function

```
UDMXMVRGeneralSceneDescription * UDMXMVRGeneralSceneDescription::CreateFromXmlFile(TSharedRef<FXmlFile> GeneralSceneDescriptionXml,UObject * Outer,FName Name,EObjectFlags Flags)
```

AST · строки 53–62

```
55 Объявляет — UDMXMVRGeneralSceneDescription* GeneralSceneDescription = NewObject<UDMXMVRGeneralSceneDescription>(Outer, Name, Flags);
56 Если (GeneralSceneDescription->ParseGeneralSceneDescriptionXml(GeneralSceneDescriptionXml))
58   Возвращает GeneralSceneDescription
61 Возвращает nullptr
```

<a id="sym-869545"></a>

## UDMXMVRGeneralSceneDescription::CreateFromDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 66 · function

```
UDMXMVRGeneralSceneDescription * UDMXMVRGeneralSceneDescription::CreateFromDMXLibrary(const UDMXLibrary & DMXLibrary,UObject * Outer,FName Name,EObjectFlags Flags)
```

AST · строки 66–72

```
68 Объявляет — UDMXMVRGeneralSceneDescription* GeneralSceneDescription = NewObject<UDMXMVRGeneralSceneDescription>(Outer, Name, Flags);
69 Вызывает GeneralSceneDescription->WriteDMXLibrary(DMXLibrary)
71 Возвращает GeneralSceneDescription
```

<a id="sym-869546"></a>

## UDMXMVRGeneralSceneDescription::WriteDMXLibraryToGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 76 · function

```
void UDMXMVRGeneralSceneDescription::WriteDMXLibraryToGeneralSceneDescription(const UDMXLibrary & DMXLibrary)
```

Передаёт управление WriteDMXLibrary с аргументами DMXLibrary. Сам вызов записан как отдельная инструкция.

AST · строки 76–80

```
79 Вызывает WriteDMXLibrary(DMXLibrary)
```

<a id="sym-869547"></a>

## UDMXMVRGeneralSceneDescription::WriteDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 84 · function

```
void UDMXMVRGeneralSceneDescription::WriteDMXLibrary(const UDMXLibrary & DMXLibrary,FDMXMVRGeneralSceneDescriptionWorldParams WorldParams)
```

AST · строки 84–192

```
86 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary.GetEntitiesTypeCast<UDMXEntityFixturePatch>();
87 Вызывает Algo::Sort(FixturePatches, [](const UDMXEntityFixturePatch* FixturePatchA, const UDMXEntityFixturePatch* FixturePatchB) { const uint64 AbsoluteAddressA = static_cast<uint64>(FixturePatchA->GetUniverseID()) * DMX_UNIVERSE_SIZE + FixturePatchA->GetStartingChannel(); const uint64 AbsoluteAddressB = static_cast<uint64>(FixturePatchB->GetUniverseID()) * DMX_UNIVERSE_SIZE + FixturePatchB->GetStartingChannel(); return AbsoluteAddressA <= AbsoluteAddressB; })
94 Вызывает FixturePatches.Remove(nullptr)
97 Объявляет — TArray<FGuid> MVRFixtureUUIDsInUse;
98 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
100   Вызывает MVRFixtureUUIDsInUse.Add(FixturePatch->GetMVRFixtureUUID())
103 Объявляет — TArray<UDMXMVRFixtureNode*> FixtureNodes;
104 Вызывает RootNode->GetFixtureNodes(FixtureNodes)
105 Перебор — for (UDMXMVRFixtureNode* FixtureNode : FixtureNodes)
107   Если (!FixtureNode || !MVRFixtureUUIDsInUse.Contains(FixtureNode->UUID))
109     Вызывает RootNode->RemoveParametricObjectNode(FixtureNode)
114 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
116   Если (FixturePatch)
118     Вызывает WriteFixturePatch(*FixturePatch, FixturePatch->GetDefaultTransform())
123 Если (!WorldParams.World)
125   Завершает вызов без значения
129 Объявляет — const TMap<const UDMXComponent*, const AActor*> DMXComponentToActorMap = GetDMXComponentToActorMap(WorldParams.World);
132 Перебор — for (const UDMXEntityFixturePatch* FixturePatchInLibrary : FixturePatches)
134   Объявляет — FGuid MultiPatchUUID;
135   Перебор — for (const TTuple<const UDMXComponent*, const AActor*>& DMXComponentToActorPair : DMXComponentToActorMap)
137     Объявляет — const UDMXEntityFixturePatch* FixturePatchInWorld = DMXComponentToActorPair.Key ? DMXComponentToActorPair.Key->GetFixturePatch() : nullptr;
138     Объявляет — const AActor* Actor = DMXComponentToActorPair.Value;
139     Если (!FixturePatchInWorld || !Actor || FixturePatchInWorld != FixturePatchInLibrary)
141       Переходит к следующей итерации — continue;
144     Если (!MultiPatchUUID.IsValid())
147       Записывает в MultiPatchUUID значение FixturePatchInWorld->GetMVRFixtureUUID()
149       Объявляет — const FTransform Transform = WorldParams.bUseTransformsFromLevel ? Actor->GetTransform() : FixturePatchInLibrary->GetDefaultTransform();
150       Вызывает WriteFixturePatch(*FixturePatchInLibrary, Transform)
152     Иначе
152       Если (WorldParams.bCreateMultiPatchFixtures)
154         Объявляет — const FTransform Transform = WorldParams.bUseTransformsFromLevel ? Actor->GetTransform() : FixturePatchInLibrary->GetDefaultTransform();
155         Вызывает WriteFixturePatch(*FixturePatchInLibrary, Transform, MultiPatchUUID)
161 Вызывает RootNode->GetFixtureNodes(FixtureNodes)
165 Если (!WorldParams.bExportPatchesNotPresentInWorld)
167   Перебор — for (const UDMXEntityFixturePatch* FixturePatchInLibrary : FixturePatches)
169     Объявляет — const bool bPatchUsedInWorldAndLibrary = Algo::AnyOf(DMXComponentToActorMap, [FixturePatchInLibrary](const TTuple<const UDMXComponent*, const AActor*>& DMXComponentToActorPair) { return DMXComponentToActorPair.Key && DMXComponentToActorPair.Key->GetFixturePatch() == FixturePatchInLibrary; });
174     Если (!bPatchUsedInWorldAndLibrary && FixturePatchInLibrary)
176       Перебор — for (UDMXMVRFixtureNode* FixtureNode : FixtureNodes)
178         Если (!FixtureNode)
180           Переходит к следующей итерации — continue;
183         Если (FixtureNode->UUID == FixturePatchInLibrary->GetMVRFixtureUUID() || (FixtureNode->MultiPatch.IsSet() && FixtureNode->MultiPatch.GetValue() == FixturePatchInLibrary->GetMVRFixtureUUID()))
186           Вызывает RootNode->RemoveParametricObjectNode(FixtureNode)
```

<a id="sym-869548"></a>

## UDMXMVRGeneralSceneDescription::WriteDMXLibrary::__anon97a37ea20102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 88 · function

```
UDMXMVRGeneralSceneDescription::WriteDMXLibrary::__anon97a37ea20102(const UDMXEntityFixturePatch* FixturePatchA, const UDMXEntityFixturePatch* FixturePatchB)
```

Лямбда AST · строки 88–93

```
87 Захват лямбды — []
89 Объявляет — const uint64 AbsoluteAddressA = static_cast<uint64>(FixturePatchA->GetUniverseID()) * DMX_UNIVERSE_SIZE + FixturePatchA->GetStartingChannel();
90 Объявляет — const uint64 AbsoluteAddressB = static_cast<uint64>(FixturePatchB->GetUniverseID()) * DMX_UNIVERSE_SIZE + FixturePatchB->GetStartingChannel();
92 Возвращает AbsoluteAddressA <= AbsoluteAddressB
```

<a id="sym-869549"></a>

## UDMXMVRGeneralSceneDescription::WriteDMXLibrary::__anon97a37ea20202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 170 · function

```
UDMXMVRGeneralSceneDescription::WriteDMXLibrary::__anon97a37ea20202(const TTuple<const UDMXComponent*, const AActor*>& DMXComponentToActorPair)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [FixturePatchInLibrary]
171 Возвращает DMXComponentToActorPair.Key && DMXComponentToActorPair.Key->GetFixturePatch() == FixturePatchInLibrary
```

<a id="sym-869550"></a>

## UDMXMVRGeneralSceneDescription::RemoveFixtureNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 196 · function

```
void UDMXMVRGeneralSceneDescription::RemoveFixtureNode(const FGuid & FixtureUUID)
```

AST · строки 196–208

```
198 Если (!ensureMsgf(RootNode, TEXT("Unexpected: MVR General Scene Description Root Node is invalid.")))
200   Завершает вызов без значения
203 Объявляет — const TObjectPtr<UDMXMVRParametricObjectNodeBase>* ParametricObjectNodePtr = RootNode->FindParametricObjectNodeByUUID(FixtureUUID);
204 Если (ParametricObjectNodePtr && (*ParametricObjectNodePtr)->GetClass() == UDMXMVRFixtureNode::StaticClass())
206   Вызывает RootNode->RemoveParametricObjectNode(*ParametricObjectNodePtr)
```

<a id="sym-869551"></a>

## UDMXMVRGeneralSceneDescription::CanCreateXmlFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 212 · function

```
bool UDMXMVRGeneralSceneDescription::CanCreateXmlFile(FText & OutReason) const
```

AST · строки 212–222

```
214 Объявляет — TArray<UDMXMVRFixtureNode*> FixtureNodes;
215 Вызывает GetFixtureNodes(FixtureNodes)
216 Если (FixtureNodes.IsEmpty())
218   Записывает в OutReason значение LOCTEXT("CannotCreateXmlFileBecauseNoFixtures", "DMX Library does not define valid MVR fixtures.")
219   Возвращает false
221 Возвращает true
```

<a id="sym-869552"></a>

## UDMXMVRGeneralSceneDescription::CreateXmlFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 226 · function

```
TSharedPtr<FXmlFile> UDMXMVRGeneralSceneDescription::CreateXmlFile() const
```

AST · строки 226–229

```
228 Возвращает RootNode ? RootNode->CreateXmlFile() : nullptr
```

<a id="sym-869553"></a>

## UDMXMVRGeneralSceneDescription::WriteFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 233 · function

```
void UDMXMVRGeneralSceneDescription::WriteFixturePatch(const UDMXEntityFixturePatch & FixturePatch,const FTransform & Transform,const FGuid & MultiPatchUUID)
```

AST с фрагментами · строки 233–314

```
235 Объявляет — TArray<UDMXMVRFixtureNode*> FixtureNodes;
236 Вызывает RootNode->GetFixtureNodes(FixtureNodes)
238 Объявляет — UDMXMVRFixtureNode* MVRFixtureNode = nullptr;
239 Объявляет — const UDMXMVRFixtureNode* const* ParentMultiPatchFixtureNodePtr = [&FixtureNodes, &MultiPatchUUID]() -> const UDMXMVRFixtureNode* const* { if (MultiPatchUUID.IsValid()) { const UDMXMVRFixtureNode* const* ResultPtr = Algo::FindByPredicate(FixtureNodes, [&MultiPatchUUID](const UDMXMVRFixtureNode* Other) { return Other->UUID == MultiPatchUUID; }); ensureMsgf(ResultPtr, TEXT("MultiPatch UUID provided but no corresponding node can be found")); return ResultPtr; } return nullptr; }();
255 Если (ParentMultiPatchFixtureNodePtr)
258   Объявляет — UDMXMVRChildListNode& AnyChildList = RootNode->GetOrCreateFirstChildListNode();
259   Записывает в MVRFixtureNode значение AnyChildList.CreateParametricObject<UDMXMVRFixtureNode>()
261   Записывает в MVRFixtureNode->Name значение FixturePatch.Name
262   Записывает в MVRFixtureNode->UUID значение FGuid::NewGuid()
263   Записывает в MVRFixtureNode->MultiPatch значение (*ParentMultiPatchFixtureNodePtr)->UUID
265 Иначе
267   Объявляет — const FGuid& MVRFixtureUUID = FixturePatch.GetMVRFixtureUUID();
270   Объявляет — const TObjectPtr<UDMXMVRParametricObjectNodeBase>* ParametricObjectNodePtr = RootNode->FindParametricObjectNodeByUUID(MVRFixtureUUID);
271   Записывает в MVRFixtureNode значение ParametricObjectNodePtr ? Cast<UDMXMVRFixtureNode>(*ParametricObjectNodePtr) : nullptr
273   Если (!MVRFixtureNode)
276     Объявляет — UDMXMVRChildListNode& AnyChildList = RootNode->GetOrCreateFirstChildListNode();
277     Записывает в MVRFixtureNode значение AnyChildList.CreateParametricObject<UDMXMVRFixtureNode>()
279     Записывает в MVRFixtureNode->Name значение FixturePatch.Name
280     Записывает в MVRFixtureNode->Name значение FixturePatch.Name
281     Записывает в MVRFixtureNode->UUID значение MVRFixtureUUID
282     Записывает в MVRFixtureNode->FixtureID значение FString::FromInt(FixturePatch.GetFixtureID())
285 Вызывает check(MVRFixtureNode)
287 Вызывает MVRFixtureNode->SetTransformAbsolute(Transform)
288 Вызывает MVRFixtureNode->SetUniverseID(FixturePatch.GetUniverseID())
289 Вызывает MVRFixtureNode->SetStartingChannel(FixturePatch.GetStartingChannel())
291 Объявляет — UDMXEntityFixtureType* FixtureType = FixturePatch.GetFixtureType();
292 Объявляет — const int32 ModeIndex = FixturePatch.GetActiveModeIndex();
293 Объявляет — bool bSetGDTFSpec = false;
295 Если (FixtureType && FixtureType->Modes.IsValidIndex(ModeIndex))
298   Записывает в MVRFixtureNode->GDTFMode значение FixtureType->Modes[ModeIndex].ModeName
300   Объявляет — constexpr bool bWithExtension = false;
301   Записывает в MVRFixtureNode->GDTFSpec значение FixtureType->GetCleanGDTFFileNameSynchronous(bWithExtension)
303   Записывает в bSetGDTFSpec значение true
306 Если (!bSetGDTFSpec)
309   Записывает в MVRFixtureNode->GDTFMode значение TEXT("")
310   Записывает в MVRFixtureNode->GDTFSpec значение TEXT("")
313 Вызывает SanetizeFixtureNode(*MVRFixtureNode)
```

<a id="sym-869554"></a>

## UDMXMVRGeneralSceneDescription::WriteFixturePatch::__anon97a37ea20302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 240 · function

```
const UDMXMVRFixtureNode * const * UDMXMVRGeneralSceneDescription::WriteFixturePatch::__anon97a37ea20302()
```

Лямбда AST · строки 240–253

```
239 Захват лямбды — [&FixtureNodes, &MultiPatchUUID]
241 Если (MultiPatchUUID.IsValid())
243   Объявляет — const UDMXMVRFixtureNode* const* ResultPtr = Algo::FindByPredicate(FixtureNodes, [&MultiPatchUUID](const UDMXMVRFixtureNode* Other) { return Other->UUID == MultiPatchUUID; });
247   Вызывает ensureMsgf(ResultPtr, TEXT("MultiPatch UUID provided but no corresponding node can be found"))
249   Возвращает ResultPtr
252 Возвращает nullptr
```

<a id="sym-869555"></a>

## UDMXMVRGeneralSceneDescription::WriteFixturePatch::__anon97a37ea20302::__anon97a37ea20402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 244 · function

```
UDMXMVRGeneralSceneDescription::WriteFixturePatch::__anon97a37ea20302::__anon97a37ea20402(const UDMXMVRFixtureNode* Other)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [&MultiPatchUUID]
245 Возвращает Other->UUID == MultiPatchUUID
```

<a id="sym-869556"></a>

## UDMXMVRGeneralSceneDescription::SanetizeFixtureNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 318 · function

```
void UDMXMVRGeneralSceneDescription::SanetizeFixtureNode(UDMXMVRFixtureNode & FixtureNode)
```

AST · строки 318–358

```
320 Объявляет — TArray<UDMXMVRFixtureNode*> FixtureNodes;
321 Вызывает GetFixtureNodes(FixtureNodes)
323 Если (FixtureNode.MultiPatch.IsSet())
325   Записывает в FixtureNode.FixtureID значение TEXT("")
326   Вызывает FixtureNode.CustomId.Reset()
328 Иначе
330   Объявляет — const bool bInvalidFixtureID = Algo::AnyOf(FixtureNodes, [&FixtureNode](const UDMXMVRFixtureNode* Other) { return Other != &FixtureNode && Other->FixtureID == FixtureNode.FixtureID; });
336   Если (bInvalidFixtureID)
338     Объявляет — const UDMXMVRFixtureNode* const* MaxFixtureNodePtr = Algo::MaxElementBy(FixtureNodes, [](const UDMXMVRFixtureNode* FixtureNode) { int32 IntegralFixtureID; return LexTryParseString(IntegralFixtureID, *FixtureNode->FixtureID) ? IntegralFixtureID : 1; });
344     Записывает в FixtureNode.FixtureID значение MaxFixtureNodePtr ? (*MaxFixtureNodePtr)->FixtureID : TEXT("1")
347   Объявляет — const bool bInvalidMVRUUID = Algo::AnyOf(FixtureNodes, [&FixtureNode](const UDMXMVRFixtureNode* Other) { return Other != &FixtureNode && Other->UUID == FixtureNode.UUID; });
353   Если (bInvalidMVRUUID)
355     Записывает в FixtureNode.UUID значение FGuid::NewGuid()
```

<a id="sym-869557"></a>

## UDMXMVRGeneralSceneDescription::SanetizeFixtureNode::__anon97a37ea20502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 331 · function

```
UDMXMVRGeneralSceneDescription::SanetizeFixtureNode::__anon97a37ea20502(const UDMXMVRFixtureNode* Other)
```

Лямбда AST · строки 331–335

```
330 Захват лямбды — [&FixtureNode]
332 Возвращает Other != &FixtureNode && Other->FixtureID == FixtureNode.FixtureID
```

<a id="sym-869558"></a>

## UDMXMVRGeneralSceneDescription::SanetizeFixtureNode::__anon97a37ea20602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 339 · function

```
UDMXMVRGeneralSceneDescription::SanetizeFixtureNode::__anon97a37ea20602(const UDMXMVRFixtureNode* FixtureNode)
```

Лямбда AST · строки 339–342

```
338 Захват лямбды — []
340 Объявляет — int32 IntegralFixtureID;
341 Возвращает LexTryParseString(IntegralFixtureID, *FixtureNode->FixtureID) ? IntegralFixtureID : 1
```

<a id="sym-869559"></a>

## UDMXMVRGeneralSceneDescription::SanetizeFixtureNode::__anon97a37ea20702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 348 · function

```
UDMXMVRGeneralSceneDescription::SanetizeFixtureNode::__anon97a37ea20702(const UDMXMVRFixtureNode* Other)
```

Лямбда AST · строки 348–352

```
347 Захват лямбды — [&FixtureNode]
349 Возвращает Other != &FixtureNode && Other->UUID == FixtureNode.UUID
```

<a id="sym-869560"></a>

## UDMXMVRGeneralSceneDescription::ParseGeneralSceneDescriptionXml

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 362 · function

```
bool UDMXMVRGeneralSceneDescription::ParseGeneralSceneDescriptionXml(const TSharedRef<FXmlFile> & GeneralSceneDescriptionXml)
```

AST · строки 362–367

```
364 Вызывает checkf(RootNode, TEXT("Unexpected: MVR General Scene Description Root Node is invalid."))
366 Возвращает RootNode->InitializeFromGeneralSceneDescriptionXml(GeneralSceneDescriptionXml)
```

<a id="sym-869561"></a>

## UDMXMVRGeneralSceneDescription::GetDMXComponentToActorMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 371 · function

```
TMap<const UDMXComponent *,const AActor * > UDMXMVRGeneralSceneDescription::GetDMXComponentToActorMap(const UWorld * World) const
```

AST · строки 371–409

```
373 Объявляет — TMap<const UDMXComponent*, const AActor*> DMXComponentToActorMap;
374 Если (!World)
376   Возвращает DMXComponentToActorMap
379 Цикл — for (TActorIterator<AActor> It(World, AActor::StaticClass()); It; ++It)
381   Объявляет — const AActor* Actor = *It;
382   Если (!Actor)
384     Переходит к следующей итерации — continue;
387   Объявляет — const TSet<UActorComponent*> Components = Actor->GetComponents();
389   Объявляет — TArray<const UDMXComponent*> DMXComponents;
390   Вызывает Algo::TransformIf(Components, DMXComponents, [](const UActorComponent* Component) { return Component && Component->IsA(UDMXComponent::StaticClass()) && CastChecked<UDMXComponent>(Component)->GetFixturePatch(); }, [](const UActorComponent* Component) { return CastChecked<UDMXComponent>(Component); })
402   Перебор — for (const UDMXComponent* DMXComponent : DMXComponents)
404     Вызывает DMXComponentToActorMap.Add(TTuple<const UDMXComponent*, const AActor*>(DMXComponent, Actor))
408 Возвращает DMXComponentToActorMap
```

<a id="sym-869562"></a>

## UDMXMVRGeneralSceneDescription::GetDMXComponentToActorMap::__anon97a37ea20802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 392 · function

```
UDMXMVRGeneralSceneDescription::GetDMXComponentToActorMap::__anon97a37ea20802(const UActorComponent* Component)
```

Лямбда AST · строки 392–396

```
391 Захват лямбды — []
393 Возвращает Component && Component->IsA(UDMXComponent::StaticClass()) && CastChecked<UDMXComponent>(Component)->GetFixturePatch()
```

<a id="sym-869563"></a>

## UDMXMVRGeneralSceneDescription::GetDMXComponentToActorMap::__anon97a37ea20902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 398 · function

```
UDMXMVRGeneralSceneDescription::GetDMXComponentToActorMap::__anon97a37ea20902(const UActorComponent* Component)
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — []
399 Возвращает CastChecked<UDMXComponent>(Component)
```

<a id="sym-869564"></a>

## UDMXMVRGeneralSceneDescription::GetNumericalFixtureIDsInUse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 412 · function

```
TArray<int32> UDMXMVRGeneralSceneDescription::GetNumericalFixtureIDsInUse(const UDMXLibrary & DMXLibrary)
```

AST · строки 412–446

```
414 Вызывает checkf(RootNode, TEXT("Unexpected: MVR General Scene Description Root Node is invalid."))
416 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary.GetEntitiesTypeCast<UDMXEntityFixturePatch>();
418 Объявляет — TArray<FGuid> MVRFixtureUUIDsInUse;
419 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
421   Вызывает MVRFixtureUUIDsInUse.Add(FixturePatch->GetMVRFixtureUUID())
424 Объявляет — TArray<int32> FixtureIDsInUse;
425 Перебор — for (const FGuid& MVRFixtureUUID : MVRFixtureUUIDsInUse)
427   Если (TObjectPtr<UDMXMVRParametricObjectNodeBase>* ObjectNodePtr = RootNode->FindParametricObjectNodeByUUID(MVRFixtureUUID))
429     Если (UDMXMVRFixtureNode* FixtureNode = Cast<UDMXMVRFixtureNode>(*ObjectNodePtr))
431       Объявляет — int32 FixtureIDNumerical;
432       Если (LexTryParseString(FixtureIDNumerical, *FixtureNode->FixtureID))
434         Вызывает FixtureIDsInUse.Add(FixtureIDNumerical)
440 Вызывает FixtureIDsInUse.Sort([](int32 FixtureIDA, int32 FixtureIDB) { return FixtureIDA < FixtureIDB; })
445 Возвращает FixtureIDsInUse
```

<a id="sym-869565"></a>

## UDMXMVRGeneralSceneDescription::GetNumericalFixtureIDsInUse::__anon97a37ea20a02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRGeneralSceneDescription.cpp, строка 441 · function

```
UDMXMVRGeneralSceneDescription::GetNumericalFixtureIDsInUse::__anon97a37ea20a02(int32 FixtureIDA, int32 FixtureIDB)
```

Лямбда AST · строки 441–443

```
440 Захват лямбды — []
442 Возвращает FixtureIDA < FixtureIDB
```

<a id="sym-869566"></a>

## ADMXMVRSceneActor::ADMXMVRSceneActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 28 · function

```
ADMXMVRSceneActor::ADMXMVRSceneActor()
```

AST · строки 28–52

```
30 Ветка препроцессора — #if WITH_EDITOR
31   Если (IsTemplate())
33     Завершает вызов без значения
36   Вызывает FEditorDelegates::MapChange.AddUObject(this, &ADMXMVRSceneActor::OnMapChange)
38   Если (GEngine)
40     Вызывает GEngine->OnLevelActorDeleted().AddUObject(this, &ADMXMVRSceneActor::OnActorDeleted)
43   Если (GEditor)
45     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.AddUObject(this, &ADMXMVRSceneActor::OnAssetPostImport)
49 Записывает в MVRSceneRoot значение CreateDefaultSubobject<USceneComponent>("MVRSceneRoot")
50 Вызывает SetRootComponent(MVRSceneRoot)
51 Вызывает AddInstanceComponent(MVRSceneRoot)
```

<a id="sym-869567"></a>

## ADMXMVRSceneActor::~ADMXMVRSceneActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 55 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ADMXMVRSceneActor::~ADMXMVRSceneActor()
```

AST с фрагментами · строки 55–77

```
57 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
59 Ветка препроцессора — #if WITH_EDITOR
60   Если (IsTemplate())
62     Завершает вызов без значения
65   Вызывает FEditorDelegates::MapChange.RemoveAll(this)
67   Если (GEngine)
69     Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
72   Если (GEditor)
74     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.RemoveAll(this)
```

<a id="sym-869568"></a>

## ADMXMVRSceneActor::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 79 · function

```
void ADMXMVRSceneActor::Serialize(FArchive & Ar)
```

AST · строки 79–95

```
81 Вызывает Super::Serialize(Ar)
83 Вызывает Ar.UsingCustomVersion(FDMXRuntimeMainStreamObjectVersion::GUID)
85 Ветка препроцессора — #if WITH_EDITOR
86   Если (Ar.IsLoading())
89     Если (Ar.CustomVer(FDMXRuntimeMainStreamObjectVersion::GUID) < FDMXRuntimeMainStreamObjectVersion::DMXMVRSceneActorSpawnsActorsPerFixtureType)
91       Вызывает UpgradeToFixtureTypeToActorClasses()
```

<a id="sym-869569"></a>

## ADMXMVRSceneActor::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 97 · function

```
void ADMXMVRSceneActor::PostLoad()
```

AST · строки 97–101

```
99 Вызывает Super::PostLoad()
100 Вызывает EnsureMVRUUIDsForRelatedActors()
```

<a id="sym-869570"></a>

## ADMXMVRSceneActor::PostRegisterAllComponents

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 103 · function

```
void ADMXMVRSceneActor::PostRegisterAllComponents()
```

AST · строки 103–122

```
105 Вызывает Super::PostRegisterAllComponents()
107 Ветка препроцессора — #if WITH_EDITOR
109   Объявляет — const FString DMXLibraryPathString = UDatasmithAssetUserData::GetDatasmithUserDataValueForKey(this, TEXT("DMXLibraryPath"));
110   Если (!DMXLibraryPathString.IsEmpty() && !DMXLibrary)
112     Объявляет — const FSoftObjectPath DMXLibraryPath(DMXLibraryPathString);
113     Объявляет — UObject* NewDMXLibraryObject = DMXLibraryPath.TryLoad();
114     Если (UDMXLibrary* NewDMXLibrary = Cast<UDMXLibrary>(NewDMXLibraryObject))
116       Вызывает SetDMXLibrary(NewDMXLibrary)
120   Вызывает EnsureMVRUUIDsForRelatedActors()
```

<a id="sym-869571"></a>

## ADMXMVRSceneActor::PreEditChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 125 · function

```
void ADMXMVRSceneActor::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 125–133

```
127 Вызывает Super::PreEditChange(PropertyAboutToChange)
129 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(FDMXMVRSceneFixtureTypeToActorClassPair, ActorClass))
131   Записывает в FixtureTypeToActorClasses_PreEditChange значение FixtureTypeToActorClasses
```

<a id="sym-869572"></a>

## ADMXMVRSceneActor::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 137 · function

```
void ADMXMVRSceneActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 137–147

```
139 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
141 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
143 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXMVRSceneFixtureTypeToActorClassPair, ActorClass))
145   Вызывает HandleDefaultActorClassForFixtureTypeChanged()
```

<a id="sym-869573"></a>

## ADMXMVRSceneActor::GetFixturePatchFromActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 150 · function

```
UDMXEntityFixturePatch * ADMXMVRSceneActor::GetFixturePatchFromActor(AActor * Actor) const
```

AST · строки 150–163

```
152 Объявляет — TArray<UDMXComponent*> DMXComponents;
153 Вызывает Actor->GetComponents<UDMXComponent>(DMXComponents)
154 Если (!ensureAlwaysMsgf(!DMXComponents.IsEmpty(), TEXT("'%s' implements the DMXMVRFixtureActorInterface, but has no DMX component. The DMX Component is needed to patch and identify the fixture in the MVR Scene."), *Actor->GetName()))
156   Возвращает nullptr
158 Вызывает ensureAlwaysMsgf(DMXComponents.Num() == 1, TEXT("'%s' implements the DMXMVRFixtureActorInterface, but has more than one DMX component. A single DMX component is required to clearly identify the fixture by MVR UUID in the MVR Scene."), *Actor->GetName())
160 Объявляет — UDMXEntityFixturePatch* FixturePatch = DMXComponents[0]->GetFixturePatch();
162 Возвращает FixturePatch
```

<a id="sym-869574"></a>

## ADMXMVRSceneActor::SetFixturePatchOnActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 165 · function

```
void ADMXMVRSceneActor::SetFixturePatchOnActor(AActor * Actor,UDMXEntityFixturePatch * FixturePatch)
```

AST · строки 165–181

```
167 Если (!ensureMsgf(Actor && FixturePatch, TEXT("Trying to Set Fixture Patch on Actor, but Actor or Fixture Patch are invalid.")))
169   Завершает вызов без значения
172 Объявляет — TArray<UDMXComponent*> DMXComponents;
173 Вызывает Actor->GetComponents<UDMXComponent>(DMXComponents)
174 Если (!ensureAlwaysMsgf(!DMXComponents.IsEmpty(), TEXT("'%s' implements the DMXMVRFixtureActorInterface, but has no DMX component. The DMX Component is needed to patch and identify the fixture in the MVR Scene."), *Actor->GetName()))
176   Завершает вызов без значения
178 Вызывает ensureAlwaysMsgf(DMXComponents.Num() == 1, TEXT("'%s' implements the DMXMVRFixtureActorInterface, but has more than one DMX component. A single DMX component is required to clearly identify the fixture by MVR UUID in the MVR Scene."), *Actor->GetName())
180 Вызывает DMXComponents[0]->SetFixturePatch(FixturePatch)
```

<a id="sym-869575"></a>

## ADMXMVRSceneActor::SetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 185 · function

```
void ADMXMVRSceneActor::SetDMXLibrary(UDMXLibrary * NewDMXLibrary)
```

AST · строки 185–199

```
187 Если (!ensureAlwaysMsgf(!DMXLibrary, TEXT("Tried to set the DMXLibrary for %s, but it already has one set. Changing the library is not supported."), *GetName()))
189   Завершает вызов без значения
192 Если (!NewDMXLibrary || NewDMXLibrary == DMXLibrary)
194   Завершает вызов без значения
196 Записывает в DMXLibrary значение NewDMXLibrary
198 Вызывает RefreshFromDMXLibrary()
```

<a id="sym-869576"></a>

## ADMXMVRSceneActor::RefreshFromDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 203 · function

```
void ADMXMVRSceneActor::RefreshFromDMXLibrary()
```

AST · строки 203–317

```
205 Если (!ensureMsgf(DMXLibrary, TEXT("Trying to update MVR Scene from DMX Library, but DMX Library was never set or no longer exists.")))
207   Завершает вызов без значения
210 Вызывает DMXLibrary->UpdateGeneralSceneDescription()
211 Объявляет — UDMXMVRGeneralSceneDescription* GeneralSceneDescription = DMXLibrary->GetLazyGeneralSceneDescription();
212 Если (!GeneralSceneDescription)
214   Завершает вызов без значения
217 Объявляет — const UWorld* World = GetWorld();
218 Если (!ensureMsgf(World, TEXT("Invalid world when trying to update MVR Scene from DMX Library.")))
220   Завершает вызов без значения
223 Если (bRespawnDeletedActorsOnRefresh)
225   Вызывает DeletedMVRFixtureUUIDs.Reset()
228 Объявляет — const TSharedRef<FDMXMVRFixtureActorLibrary> MVRFixtureActorLibrary = MakeShared<FDMXMVRFixtureActorLibrary>();
229 Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
232 Объявляет — TMap<UDMXEntityFixturePatch*, AActor*> FixturePatchToSpawnedActorMap;
233 Перебор — for (const TSoftObjectPtr<AActor>& SoftActorPtr : RelatedActors)
235   Если (!SoftActorPtr.IsValid())
237     Переходит к следующей итерации — continue;
239   Объявляет — AActor* Actor = SoftActorPtr.Get();
241   Объявляет — UDMXEntityFixturePatch* FixturePatch = GetFixturePatchFromActor(Actor);
242   Если (!FixturePatch || !FixturePatches.Contains(FixturePatch))
244     Вызывает Actor->Destroy()
245     Переходит к следующей итерации — continue;
248   Вызывает FixturePatchToSpawnedActorMap.Add(FixturePatch, Actor)
252 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
254   Если (!FixturePatch || FixturePatchToSpawnedActorMap.Contains(FixturePatch))
257     Переходит к следующей итерации — continue;
260   Если (!bRespawnDeletedActorsOnRefresh && DeletedMVRFixtureUUIDs.Contains(FixturePatch->GetMVRFixtureUUID()))
263     Переходит к следующей итерации — continue;
266   Объявляет — const UDMXEntityFixtureType* FixtureType = FixturePatch->GetFixtureType();
267   Если (!FixtureType)
269     Переходит к следующей итерации — continue;
272   Объявляет — const FDMXMVRSceneFixtureTypeToActorClassPair* FixtureTypeToActorClassPairPtr = Algo::FindBy(FixtureTypeToActorClasses, FixtureType, &FDMXMVRSceneFixtureTypeToActorClassPair::FixtureType);
275   Объявляет — UClass* ActorClass = FixtureTypeToActorClassPairPtr ? (*FixtureTypeToActorClassPairPtr).ActorClass.LoadSynchronous() : MVRFixtureActorLibrary->FindMostAppropriateActorClassForPatch(FixturePatch);
279   Если (!ActorClass)
281     Переходит к следующей итерации — continue;
284   Объявляет — const FGuid& MVRFixtureUUID = FixturePatch->GetMVRFixtureUUID();
285   Объявляет — const UDMXMVRFixtureNode* FixtureNode = GeneralSceneDescription->FindFixtureNode(MVRFixtureUUID);
286   Объявляет — const FTransform Transform = FixtureNode ? FixtureNode->GetTransformAbsolute() : FTransform::Identity;
288   Вызывает SpawnMVRActor(ActorClass, FixturePatch, Transform)
292 Если (bUpdateTransformsOnRefresh)
294   Перебор — for (const TSoftObjectPtr<AActor>& SoftRelatedActor : RelatedActors)
296     Если (!SoftRelatedActor.IsValid())
298       Переходит к следующей итерации — continue;
301     Объявляет — AActor* RelatedActor = SoftRelatedActor.Get();
302     Объявляет — UDMXEntityFixturePatch* FixturePatch = GetFixturePatchFromActor(RelatedActor);
303     Если (!FixturePatch)
305       Переходит к следующей итерации — continue;
308     Объявляет — const FGuid& MVRFixtureUUID = FixturePatch->GetMVRFixtureUUID();
309     Объявляет — const UDMXMVRFixtureNode* FixtureNode = GeneralSceneDescription->FindFixtureNode(MVRFixtureUUID);
310     Объявляет — const FTransform Transform = FixtureNode ? FixtureNode->GetTransformAbsolute() : FTransform::Identity;
312     Вызывает RelatedActor->SetActorTransform(Transform)
316 Вызывает UpdateFixtureTypeToDefaultActorClasses(MVRFixtureActorLibrary)
```

<a id="sym-869577"></a>

## ADMXMVRSceneActor::GetActorsSpawnedForFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 321 · function

```
TArray<AActor * > ADMXMVRSceneActor::GetActorsSpawnedForFixtureType(const UDMXEntityFixtureType * FixtureType) const
```

AST · строки 321–351

```
324 Объявляет — TArray<AActor*> Result;
325 Если (!FixtureType)
327   Возвращает Result
330 Перебор — for (const TSoftObjectPtr<AActor>& SoftActorPtr : RelatedActors)
332   Если (!SoftActorPtr.IsValid())
334     Переходит к следующей итерации — continue;
336   Объявляет — AActor* Actor = SoftActorPtr.Get();
338   Объявляет — UDMXEntityFixturePatch* FixturePatch = GetFixturePatchFromActor(Actor);
339   Если (!FixturePatch || !FixturePatch->GetFixtureType())
341     Переходит к следующей итерации — continue;
344   Если (FixturePatch->GetFixtureType() == FixtureType)
346     Вызывает Result.Add(Actor)
350 Возвращает Result
```

<a id="sym-869578"></a>

## ADMXMVRSceneActor::GetActorsSpawnedForGDTF

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 355 · function

```
TArray<AActor * > ADMXMVRSceneActor::GetActorsSpawnedForGDTF(const UDMXImportGDTF * GDTF) const
```

AST · строки 355–384

```
357 Объявляет — TArray<AActor*> Result;
358 Если (!GDTF)
360   Возвращает Result
363 Перебор — for (const TSoftObjectPtr<AActor>& SoftActorPtr : RelatedActors)
365   Если (!SoftActorPtr.IsValid())
367     Переходит к следующей итерации — continue;
369   Объявляет — AActor* Actor = SoftActorPtr.Get();
371   Объявляет — UDMXEntityFixturePatch* FixturePatch = GetFixturePatchFromActor(Actor);
372   Если (!FixturePatch || !FixturePatch->GetFixtureType())
374     Переходит к следующей итерации — continue;
377   Если (FixturePatch->GetFixtureType()->GDTFSource == GDTF)
379     Вызывает Result.Add(Actor)
383 Возвращает Result
```

<a id="sym-869579"></a>

## ADMXMVRSceneActor::EnsureMVRUUIDsForRelatedActors

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 387 · function

```
void ADMXMVRSceneActor::EnsureMVRUUIDsForRelatedActors()
```

AST · строки 387–404

```
389 Перебор — for (const TSoftObjectPtr<AActor>& RelatedActor : RelatedActors)
391   Если (AActor* Actor = RelatedActor.Get())
393     Объявляет — const FString MVRFixtureUUID = UDMXMVRAssetUserData::GetMVRAssetUserDataValueForKey(*Actor, UDMXMVRAssetUserData::MVRFixtureUUIDMetaDataKey);
394     Если (MVRFixtureUUID.IsEmpty())
397       Если (UDMXEntityFixturePatch* FixturePatch = GetFixturePatchFromActor(Actor))
399         Вызывает UDMXMVRAssetUserData::SetMVRAssetUserDataValueForKey(*Actor, UDMXMVRAssetUserData::MVRFixtureUUIDMetaDataKey, FixturePatch->GetMVRFixtureUUID().ToString())
```

<a id="sym-869580"></a>

## ADMXMVRSceneActor::UpdateFixtureTypeToDefaultActorClasses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 407 · function

```
void ADMXMVRSceneActor::UpdateFixtureTypeToDefaultActorClasses(const TSharedRef<FDMXMVRFixtureActorLibrary> & MVRFixtureActorLibrary)
```

AST · строки 407–432

```
409 Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
410 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
412   Объявляет — UDMXEntityFixtureType* FixtureType = FixturePatch->GetFixtureType();
413   Если (FixtureType)
415     Объявляет — const FDMXMVRSceneFixtureTypeToActorClassPair* ExistingFixtureTypeToActorClassPairPtr = Algo::FindByPredicate(FixtureTypeToActorClasses, [FixtureType](const FDMXMVRSceneFixtureTypeToActorClassPair& FixtureTypeToActorClassPair) { return FixtureTypeToActorClassPair.FixtureType == FixtureType; });
419     Если (ExistingFixtureTypeToActorClassPairPtr)
421       Переходит к следующей итерации — continue;
424     Объявляет — UClass* ActorClass = MVRFixtureActorLibrary->FindMostAppropriateActorClassForPatch(FixturePatch);
425     Объявляет — FDMXMVRSceneFixtureTypeToActorClassPair FixtureTypeToActorClassPair;
426     Записывает в FixtureTypeToActorClassPair.FixtureType значение FixtureType
427     Записывает в FixtureTypeToActorClassPair.ActorClass значение ActorClass
429     Вызывает FixtureTypeToActorClasses.Add(FixtureTypeToActorClassPair)
```

<a id="sym-869581"></a>

## ADMXMVRSceneActor::UpdateFixtureTypeToDefaultActorClasses::__anon3bcec0590102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 416 · function

```
ADMXMVRSceneActor::UpdateFixtureTypeToDefaultActorClasses::__anon3bcec0590102(const FDMXMVRSceneFixtureTypeToActorClassPair& FixtureTypeToActorClassPair)
```

Лямбда AST · строки 416–418

```
415 Захват лямбды — [FixtureType]
417 Возвращает FixtureTypeToActorClassPair.FixtureType == FixtureType
```

<a id="sym-869582"></a>

## ADMXMVRSceneActor::OnMapChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 436 · function

```
void ADMXMVRSceneActor::OnMapChange(uint32 MapEventFlags)
```

AST · строки 436–443

```
439 Если (MapEventFlags == MapChangeEventFlags::NewMap)
441   Вызывает EnsureMVRUUIDsForRelatedActors()
```

<a id="sym-869583"></a>

## ADMXMVRSceneActor::OnActorDeleted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 447 · function

```
void ADMXMVRSceneActor::OnActorDeleted(AActor * DeletedActor)
```

AST · строки 447–477

```
449 Если (DeletedActor == this)
451   Перебор — for (const TSoftObjectPtr<AActor>& RelatedActor : RelatedActors)
453     Если (AActor* Actor = RelatedActor.IsValid() ? RelatedActor.Get() : nullptr)
455       Вызывает Actor->Modify()
456       Вызывает Actor->Destroy()
460 Иначе
462   Объявляет — const int32 RelatedActorIndex = RelatedActors.Find(DeletedActor);
463   Если (RelatedActorIndex != INDEX_NONE)
466     Вызывает Modify()
468     Объявляет — const UDMXEntityFixturePatch* FixturePatch = GetFixturePatchFromActor(DeletedActor);
469     Если (FixturePatch)
471       Вызывает DeletedMVRFixtureUUIDs.Add(FixturePatch->GetMVRFixtureUUID())
474     Вызывает RelatedActors[RelatedActorIndex]->Reset()
```

<a id="sym-869584"></a>

## ADMXMVRSceneActor::OnAssetPostImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 481 · function

```
void ADMXMVRSceneActor::OnAssetPostImport(UFactory * InFactory,UObject * ActorAdded)
```

AST · строки 481–496

```
483 Цикл — for (TObjectIterator<AActor> It; It; ++It)
485   Объявляет — AActor* Actor = *It;
487   Объявляет — const int32 RelatedActorIndex = RelatedActors.Find(Actor);
488   Если (RelatedActorIndex != INDEX_NONE)
491     Вызывает Modify()
493     Записывает в RelatedActors[RelatedActorIndex] значение Actor
```

<a id="sym-869585"></a>

## ADMXMVRSceneActor::HandleDefaultActorClassForFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 500 · function

```
void ADMXMVRSceneActor::HandleDefaultActorClassForFixtureTypeChanged()
```

AST · строки 500–551

```
503 Если (FixtureTypeToActorClasses_PreEditChange.Num() != FixtureTypeToActorClasses.Num())
505   Завершает вызов без значения
508 Объявляет — int32 IndexOfChangedElement = INDEX_NONE;
509 Перебор — for (const FDMXMVRSceneFixtureTypeToActorClassPair& FixtureTypeToActorClassPair : FixtureTypeToActorClasses)
511   Записывает в IndexOfChangedElement значение FixtureTypeToActorClasses_PreEditChange.IndexOfByPredicate([&FixtureTypeToActorClassPair](const FDMXMVRSceneFixtureTypeToActorClassPair& OtherFixtureTypeoActorClassPair) { return OtherFixtureTypeoActorClassPair.FixtureType == FixtureTypeToActorClassPair.FixtureType && OtherFixtureTypeoActorClassPair.ActorClass != FixtureTypeToActorClassPair.ActorClass; })
518   Если (IndexOfChangedElement != INDEX_NONE)
520     Выходит из ближайшего цикла или switch — break;
524 Если (IndexOfChangedElement == INDEX_NONE)
526   Завершает вызов без значения
529 Объявляет — const TSubclassOf<AActor> Class = FixtureTypeToActorClasses[IndexOfChangedElement].ActorClass.Get();
530 Если (!Class.Get())
532   Завершает вызов без значения
535 Перебор — for (const TSoftObjectPtr<AActor>& RelatedActor : TArray<TSoftObjectPtr<AActor>>(RelatedActors))
537   Объявляет — AActor* Actor = RelatedActor.Get();
538   Если (!Actor)
540     Переходит к следующей итерации — continue;
543   Объявляет — UDMXEntityFixturePatch* FixturePatch = GetFixturePatchFromActor(Actor);
544   Если (FixturePatch && FixturePatch->GetFixtureType() && FixturePatch->GetFixtureType() == FixtureTypeToActorClasses[IndexOfChangedElement].FixtureType)
548     Вызывает ReplaceMVRActor(Actor, Class)
```

<a id="sym-869586"></a>

## ADMXMVRSceneActor::HandleDefaultActorClassForFixtureTypeChanged::__anon3bcec0590202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 512 · function

```
ADMXMVRSceneActor::HandleDefaultActorClassForFixtureTypeChanged::__anon3bcec0590202(const FDMXMVRSceneFixtureTypeToActorClassPair& OtherFixtureTypeoActorClassPair)
```

Лямбда AST · строки 512–516

```
511 Захват лямбды — [&FixtureTypeToActorClassPair]
513 Возвращает OtherFixtureTypeoActorClassPair.FixtureType == FixtureTypeToActorClassPair.FixtureType && OtherFixtureTypeoActorClassPair.ActorClass != FixtureTypeToActorClassPair.ActorClass
```

<a id="sym-869587"></a>

## ADMXMVRSceneActor::SpawnMVRActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 555 · function

```
AActor * ADMXMVRSceneActor::SpawnMVRActor(const TSubclassOf<AActor> & ActorClass,UDMXEntityFixturePatch * FixturePatch,const FTransform & Transform,AActor * Template)
```

AST · строки 555–623

```
557 Объявляет — UWorld* World = GetWorld();
558 Если (!ensureAlwaysMsgf(World, TEXT("Trying to spawn MVR Fixture in MVR Scene, but the world is not valid.")))
560   Возвращает nullptr
563 Если (!ensureAlwaysMsgf(FixturePatch, TEXT("Trying to spawn MVR Fixture in MVR Scene, but the Fixture Patch is not valid.")))
565   Возвращает nullptr
568 Если (!FixturePatch->GetFixtureType())
570   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Cannot spawn fixture for Fixture Patch '%ls'. Fixture Patch has no Fixture Type set.", *FixturePatch->Name)
571   Возвращает nullptr
574 Объявляет — FName ActorName = *FixturePatch->Name;
575 Если (!IsGloballyUniqueObjectName(*FixturePatch->Name))
577   Записывает в ActorName значение MakeUniqueObjectName(World, AActor::StaticClass(), *FixturePatch->Name)
580 Объявляет — FActorSpawnParameters ActorSpawnParameters;
581 Записывает в ActorSpawnParameters.Template значение Template
582 Записывает в ActorSpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
583 Записывает в ActorSpawnParameters.Name значение ActorName
584 Записывает в ActorSpawnParameters.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
585 Объявляет — AActor* NewFixtureActor = World->SpawnActor<AActor>(ActorClass, Transform, ActorSpawnParameters);
586 Если (!NewFixtureActor)
588   Возвращает nullptr
590 Вызывает NewFixtureActor->SetActorLabel(FixturePatch->Name)
592 Вызывает NewFixtureActor->RegisterAllComponents()
593 Объявляет — USceneComponent* RootComponentOfChildActor = NewFixtureActor->GetRootComponent();
594 Если (!RootComponentOfChildActor)
596   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Cannot spawn MVR Fixture Actor of Class %ls, the Actor does not specifiy a root component.", *ActorClass->GetName())
597   Вызывает NewFixtureActor->Destroy()
598   Возвращает nullptr
601 Ветка препроцессора — #if WITH_EDITOR
603   Вызывает PreEditChange(ADMXMVRSceneActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ADMXMVRSceneActor, RelatedActors)))
604   Вызывает NewFixtureActor->PreEditChange(nullptr)
608 Вызывает RootComponentOfChildActor->SetMobility(EComponentMobility::Movable)
609 Вызывает RootComponentOfChildActor->AttachToComponent(MVRSceneRoot, FAttachmentTransformRules::KeepWorldTransform)
610 Объявляет — const FGuid& MVRFixtureUUID = FixturePatch->GetMVRFixtureUUID();
611 Вызывает UDMXMVRAssetUserData::SetMVRAssetUserDataValueForKey(*NewFixtureActor, UDMXMVRAssetUserData::MVRFixtureUUIDMetaDataKey, MVRFixtureUUID.ToString())
612 Вызывает SetFixturePatchOnActor(NewFixtureActor, FixturePatch)
613 Вызывает RelatedActors.Add(NewFixtureActor)
615 Вызывает DeletedMVRFixtureUUIDs.Remove(FixturePatch->GetMVRFixtureUUID())
617 Ветка препроцессора — #if WITH_EDITOR
618   Вызывает PostEditChange()
619   Вызывает NewFixtureActor->PostEditChange()
622 Возвращает NewFixtureActor
```

<a id="sym-869588"></a>

## ADMXMVRSceneActor::ReplaceMVRActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 627 · function

```
AActor * ADMXMVRSceneActor::ReplaceMVRActor(AActor * ActorToReplace,const TSubclassOf<AActor> & ClassOfNewActor)
```

AST · строки 627–685

```
629 Если (!ensureAlwaysMsgf(ActorToReplace, TEXT("Trying to replace MVR Fixture in MVR Scene, but the Actor to replace is not valid.")))
631   Возвращает nullptr
634 Если (ActorToReplace->GetClass() == ClassOfNewActor)
637   Возвращает nullptr
640 Объявляет — const FString MVRFixtureUUIDString = UDMXMVRAssetUserData::GetMVRAssetUserDataValueForKey(*ActorToReplace, UDMXMVRAssetUserData::MVRFixtureUUIDMetaDataKey);
641 Объявляет — FGuid MVRFixtureUUID;
642 Если (FGuid::Parse(MVRFixtureUUIDString, MVRFixtureUUID))
648   Объявляет — UDMXEntityFixturePatch* FixturePatch = nullptr;
649   Если (IDMXMVRFixtureActorInterface* MVRFixtureActorInterface = Cast<IDMXMVRFixtureActorInterface>(ActorToReplace))
651     Записывает в FixturePatch значение GetFixturePatchFromActor(ActorToReplace)
654   Если (!FixturePatch)
656     Если (UActorComponent* Component = ActorToReplace->GetComponentByClass(UDMXComponent::StaticClass()))
658       Записывает в FixturePatch значение CastChecked<UDMXComponent>(Component)->GetFixturePatch()
662   Если (!FixturePatch && DMXLibrary)
664     Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
665     Объявляет — UDMXEntityFixturePatch* const* FixturePatchPtr = FixturePatches.FindByPredicate([&MVRFixtureUUID](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch->GetMVRFixtureUUID() == MVRFixtureUUID; });
670     Если (FixturePatchPtr)
672       Записывает в FixturePatch значение *FixturePatchPtr
676   Если (AActor* NewFixtureActor = SpawnMVRActor(ClassOfNewActor, FixturePatch, ActorToReplace->GetTransform()))
678     Вызывает RelatedActors.Remove(ActorToReplace)
679     Вызывает ActorToReplace->Destroy()
680     Возвращает NewFixtureActor
684 Возвращает nullptr
```

<a id="sym-869589"></a>

## ADMXMVRSceneActor::ReplaceMVRActor::__anon3bcec0590302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 666 · function

```
ADMXMVRSceneActor::ReplaceMVRActor::__anon3bcec0590302(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 666–668

```
665 Захват лямбды — [&MVRFixtureUUID]
667 Возвращает FixturePatch->GetMVRFixtureUUID() == MVRFixtureUUID
```

<a id="sym-869590"></a>

## ADMXMVRSceneActor::UpgradeToFixtureTypeToActorClasses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 689 · function

```
void ADMXMVRSceneActor::UpgradeToFixtureTypeToActorClasses()
```

AST с фрагментами · строки 689–768

```
691 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!DMXLibrary)
694 Завершает вызов без значения
697 Объявляет — const TArray<UDMXEntityFixtureType*> FixtureTypes = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixtureType>();
699 Объявляет — TArray<UDMXEntityFixtureType*> PreviouslyIgnoredFixtureTypes;
700 Перебор — for (UDMXEntityFixtureType* FixtureType : FixtureTypes)
702   Если (!FixtureType)
704     Переходит к следующей итерации — continue;
707   Объявляет — const FDMXMVRSceneGDTFToActorClassPair* GDTFToActorClassPairPtr = Algo::FindByPredicate(GDTFToDefaultActorClasses_DEPRECATED, [&FixtureType](const FDMXMVRSceneGDTFToActorClassPair& GDTFToActorClassPair) { return GDTFToActorClassPair.ActorClass && !GDTFToActorClassPair.GDTF.IsNull() && GDTFToActorClassPair.GDTF == FixtureType->GDTFSource; });
716   Если (GDTFToActorClassPairPtr)
718     Объявляет — FDMXMVRSceneFixtureTypeToActorClassPair FixtureTypeToActorClassPair;
719     Записывает в FixtureTypeToActorClassPair.FixtureType значение FixtureType
720     Записывает в FixtureTypeToActorClassPair.ActorClass значение GDTFToActorClassPairPtr->ActorClass
722     Вызывает FixtureTypeToActorClasses.Add(FixtureTypeToActorClassPair)
724   Иначе
726     Вызывает PreviouslyIgnoredFixtureTypes.Add(FixtureType)
731 Если (PreviouslyIgnoredFixtureTypes.IsEmpty())
733   Завершает вызов без значения
736 Объявляет — const TSharedRef<FDMXMVRFixtureActorLibrary> MVRFixtureActorLibrary = MakeShared<FDMXMVRFixtureActorLibrary>();
737 Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
739 Объявляет — TArray<const UDMXEntityFixtureType*> UpgradedFixtureTypes;
740 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
742   Объявляет — const UDMXEntityFixtureType* FixtureType = FixturePatch ? FixturePatch->GetFixtureType() : nullptr;
743   Если (!FixturePatch || !FixtureType)
745     Переходит к следующей итерации — continue;
748   Если (PreviouslyIgnoredFixtureTypes.Contains(FixtureType))
751     Вызывает DeletedMVRFixtureUUIDs.Add(FixturePatch->GetMVRFixtureUUID())
753     Если (!UpgradedFixtureTypes.Contains(FixtureType))
756       Объявляет — FDMXMVRSceneFixtureTypeToActorClassPair FixtureTypeToActorClassPair;
757       Записывает в FixtureTypeToActorClassPair.FixtureType значение FixtureType
758       Записывает в FixtureTypeToActorClassPair.ActorClass значение MVRFixtureActorLibrary->FindMostAppropriateActorClassForPatch(FixturePatch)
760       Вызывает FixtureTypeToActorClasses.Add(FixtureTypeToActorClassPair)
762       Вызывает UpgradedFixtureTypes.Add(FixtureType)
767 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-869591"></a>

## ADMXMVRSceneActor::UpgradeToFixtureTypeToActorClasses::__anon3bcec0590402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRSceneActor.cpp, строка 709 · function

```
ADMXMVRSceneActor::UpgradeToFixtureTypeToActorClasses::__anon3bcec0590402(const FDMXMVRSceneGDTFToActorClassPair& GDTFToActorClassPair)
```

Лямбда AST · строки 709–714

```
708 Захват лямбды — [&FixtureType]
710 Возвращает GDTFToActorClassPair.ActorClass && !GDTFToActorClassPair.GDTF.IsNull() && GDTFToActorClassPair.GDTF == FixtureType->GDTFSource
```

<a id="sym-869592"></a>

## FDMXMVRVersion::GetMajorVersionAsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRVersion.cpp, строка 6 · function

```
const FString FDMXMVRVersion::GetMajorVersionAsString()
```

Возвращает результат FString::FromInt с аргументами FDMXMVRVersion::MajorVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает FString::FromInt(FDMXMVRVersion::MajorVersion)
```

<a id="sym-869593"></a>

## FDMXMVRVersion::GetMinorVersionAsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/DMXMVRVersion.cpp, строка 11 · function

```
const FString FDMXMVRVersion::GetMinorVersionAsString()
```

Возвращает результат FString::FromInt с аргументами FDMXMVRVersion::MinorVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FString::FromInt(FDMXMVRVersion::MinorVersion)
```

<a id="sym-869594"></a>

## UDMXMVRChildListNode::InitializeFromChildListXmlNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRChildListNode.cpp, строка 13 · function

```
void UDMXMVRChildListNode::InitializeFromChildListXmlNode(const FXmlNode & ChildListXmlNode)
```

AST · строки 13–34

```
15 Вызывает checkf(ChildListXmlNode.GetTag() == TEXT("ChildList"), TEXT("Trying to initialize a Child List Node from Xml Node, but the Node's Tag is '%s' instead of 'ChildList'."), *ChildListXmlNode.GetTag())
17 Вызывает ParametricObjectNodes.Reset()
18 Перебор — for (const FXmlNode* XmlNode : ChildListXmlNode.GetChildrenNodes())
20   Объявляет — constexpr TCHAR GroupObjectTag[] = TEXT("GroupObject");
21   Объявляет — constexpr TCHAR FixtureTag[] = TEXT("Fixture");
23   Если (XmlNode->GetTag() == GroupObjectTag)
25     Объявляет — UDMXMVRGroupObjectNode* NewGroupObjectNode = CreateParametricObject<UDMXMVRGroupObjectNode>();
26     Вызывает NewGroupObjectNode->InitializeFromGroupObjectXmlNode(*XmlNode)
28   Иначе
28     Если (XmlNode->GetTag() == FixtureTag)
30       Объявляет — UDMXMVRFixtureNode* NewFixtureNode = CreateParametricObject<UDMXMVRFixtureNode>();
31       Вызывает NewFixtureNode->InitializeFromFixtureXmlNode(*XmlNode)
```

<a id="sym-869595"></a>

## UDMXMVRChildListNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRChildListNode.cpp, строка 36 · function

```
void UDMXMVRChildListNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

AST · строки 36–55

```
38 Вызывает checkf(ParentNode.GetTag() == TEXT("layer") || ParentNode.GetTag() == TEXT("groupobject"), TEXT("Child List Nodes have to be created in a Layer Or Group Object node, but parent node is %s."), *ParentNode.GetTag())
41 Если (ParametricObjectNodes.IsEmpty())
43   Завершает вызов без значения
46 Объявляет — constexpr TCHAR Tag[] = TEXT("ChildList");
47 Вызывает ParentNode.AppendChildNode(Tag)
48 Объявляет — FXmlNode* ChildListXmlNode = ParentNode.GetChildrenNodes().Last();
49 Вызывает check(ChildListXmlNode)
51 Перебор — for (const UDMXMVRParametricObjectNodeBase* ParametricObject : ParametricObjectNodes)
53   Вызывает ParametricObject->CreateXmlNodeInParent(*ChildListXmlNode)
```

<a id="sym-869596"></a>

## UDMXMVRChildListNode::GetFixtureNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRChildListNode.cpp, строка 57 · function

```
void UDMXMVRChildListNode::GetFixtureNodes(TArray<UDMXMVRFixtureNode * > & OutFixtureNodes) const
```

AST · строки 57–71

```
59 Перебор — for (UDMXMVRParametricObjectNodeBase* Node : ParametricObjectNodes)
61   Если (UDMXMVRFixtureNode* FixtureNode = Cast<UDMXMVRFixtureNode>(Node))
63     Вызывает OutFixtureNodes.Add(FixtureNode)
65   Иначе
65     Если (UDMXMVRGroupObjectNode* GroupObjectNode = Cast<UDMXMVRGroupObjectNode>(Node))
68       Вызывает GroupObjectNode->GetFixtureNodes(OutFixtureNodes)
```

<a id="sym-869597"></a>

## UDMXMVRChildListNode::Contains

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRChildListNode.cpp, строка 73 · function

```
bool UDMXMVRChildListNode::Contains(UDMXMVRParametricObjectNodeBase * ParametricObjectNode)
```

AST · строки 73–93

```
75 Перебор — for (UDMXMVRParametricObjectNodeBase* Other : ParametricObjectNodes)
77   Если (UDMXMVRGroupObjectNode* GroupObjectNode = Cast<UDMXMVRGroupObjectNode>(Other))
80     Если (GroupObjectNode->Contains(ParametricObjectNode))
82       Возвращает true
86   Если (Other == ParametricObjectNode)
88     Возвращает true
92 Возвращает false
```

<a id="sym-869598"></a>

## UDMXMVRChildListNode::FindParametricObjectNodeByUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRChildListNode.cpp, строка 95 · function

```
TObjectPtr<UDMXMVRParametricObjectNodeBase> * UDMXMVRChildListNode::FindParametricObjectNodeByUUID(const FGuid & UUID)
```

AST · строки 95–119

```
97 Объявляет — TObjectPtr<UDMXMVRParametricObjectNodeBase>* ParametricObjectNodePtr = Algo::FindByPredicate(ParametricObjectNodes, [UUID](UDMXMVRParametricObjectNodeBase* ParametricObjectNode) { return ParametricObjectNode->UUID == UUID; });
101 Если (ParametricObjectNodePtr)
103   Возвращает ParametricObjectNodePtr
106 Перебор — for (UDMXMVRParametricObjectNodeBase* Node : ParametricObjectNodes)
108   Если (UDMXMVRGroupObjectNode* GroupObjectNode = Cast<UDMXMVRGroupObjectNode>(Node))
110     Записывает в ParametricObjectNodePtr значение GroupObjectNode->FindParametricObjectNodeByUUID(UUID)
111     Если (ParametricObjectNodePtr)
113       Возвращает ParametricObjectNodePtr
118 Возвращает nullptr
```

<a id="sym-869599"></a>

## UDMXMVRChildListNode::FindParametricObjectNodeByUUID::__anon1d6915fc0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRChildListNode.cpp, строка 98 · function

```
UDMXMVRChildListNode::FindParametricObjectNodeByUUID::__anon1d6915fc0102(UDMXMVRParametricObjectNodeBase* ParametricObjectNode)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [UUID]
99 Возвращает ParametricObjectNode->UUID == UUID
```

<a id="sym-869600"></a>

## UDMXMVRChildListNode::RemoveParametricObject

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRChildListNode.cpp, строка 121 · function

```
bool UDMXMVRChildListNode::RemoveParametricObject(UDMXMVRParametricObjectNodeBase * ParametricObjectNode)
```

AST · строки 121–141

```
123 Объявляет — const int32 NumRemovedElements = ParametricObjectNodes.RemoveSingle(ParametricObjectNode);
124 Если (NumRemovedElements == 1)
126   Возвращает true
129 Перебор — for (UDMXMVRParametricObjectNodeBase* Node : ParametricObjectNodes)
131   Если (UDMXMVRGroupObjectNode* GroupObjectNode = Cast<UDMXMVRGroupObjectNode>(Node))
133     Если (GroupObjectNode->RemoveParametricObjectNode(ParametricObjectNode))
135       Возвращает true
140 Возвращает false
```

<a id="sym-869601"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 16 · function

```
bool UE::DMXRuntime::DMXMVRFixture::Private::ParseName(const FXmlNode & InFixtureNode,FString & OutName)
```

AST · строки 16–26

```
18 Объявляет — constexpr TCHAR NameTag[] = TEXT("Name");
19 Записывает в OutName значение InFixtureNode.GetAttribute(NameTag)
20 Если (!OutName.IsEmpty())
22   Возвращает true
25 Возвращает false
```

<a id="sym-869602"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 29 · function

```
bool UE::DMXRuntime::DMXMVRFixture::Private::ParseUUID(const FXmlNode & InFixtureNode,FGuid & OutUUID)
```

AST · строки 29–38

```
31 Объявляет — constexpr TCHAR UUIDTag[] = TEXT("UUID");
32 Объявляет — const FString UUIDString = InFixtureNode.GetAttribute(UUIDTag);
33 Если (FGuid::Parse(UUIDString, OutUUID))
35   Возвращает true
37 Возвращает false
```

<a id="sym-869603"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 41 · function

```
void UE::DMXRuntime::DMXMVRFixture::Private::ParseMatrix(const FXmlNode & InFixtureNode,FDMXOptionalTransform & OutTransform)
```

AST · строки 41–54

```
43 Вызывает OutTransform.Reset()
45 Объявляет — constexpr TCHAR MatrixTag[] = TEXT("Matrix");
46 Объявляет — const FXmlNode* MatrixNode = InFixtureNode.FindChildNode(MatrixTag);
48 Если (!MatrixNode)
50   Завершает вызов без значения
53 Записывает в OutTransform значение FDMXRuntimeUtils::ParseGDTFMatrix(MatrixNode->GetContent())
```

<a id="sym-869604"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseGDTFSpec

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 57 · function

```
bool UE::DMXRuntime::DMXMVRFixture::Private::ParseGDTFSpec(const FXmlNode & InFixtureNode,FString & OutGDTFSpec)
```

AST · строки 57–75

```
59 Объявляет — constexpr TCHAR GDTFSpecTag[] = TEXT("GDTFSpec");
60 Объявляет — const FXmlNode* GDTFSpecNode = InFixtureNode.FindChildNode(GDTFSpecTag);
61 Если (GDTFSpecNode)
63   Записывает в OutGDTFSpec значение GDTFSpecNode->GetContent()
66   Если (FPaths::GetExtension(OutGDTFSpec) != TEXT("gdtf"))
68     Обновляет OutGDTFSpec операцией += с TEXT(".gdtf")
71   Возвращает true
74 Возвращает false
```

<a id="sym-869605"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseGDTFMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 78 · function

```
bool UE::DMXRuntime::DMXMVRFixture::Private::ParseGDTFMode(const FXmlNode & InFixtureNode,FString & OutGDTFMode)
```

AST · строки 78–88

```
80 Объявляет — constexpr TCHAR GDTFModeTag[] = TEXT("GDTFMode");
81 Объявляет — const FXmlNode* GDTFModeNode = InFixtureNode.FindChildNode(GDTFModeTag);
82 Если (GDTFModeNode)
84   Записывает в OutGDTFMode значение GDTFModeNode->GetContent()
85   Возвращает true
87 Возвращает true
```

<a id="sym-869606"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseFocus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 91 · function

```
void UE::DMXRuntime::DMXMVRFixture::Private::ParseFocus(const FXmlNode & InFixtureNode,FDMXOptionalGuid & OutFocus)
```

AST · строки 91–106

```
93 Вызывает OutFocus.Reset()
95 Объявляет — constexpr TCHAR FocusTag[] = TEXT("Focus");
96 Объявляет — const FXmlNode* FocusNode = InFixtureNode.FindChildNode(FocusTag);
97 Если (FocusNode)
99   Объявляет — const FString FocusString = InFixtureNode.GetContent();
100   Объявляет — FGuid FocusGuid;
101   Если (FGuid::Parse(FocusString, FocusGuid))
103     Записывает в OutFocus значение FocusGuid
105 Операция — ;
```

<a id="sym-869607"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseCastShadow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 109 · function

```
void UE::DMXRuntime::DMXMVRFixture::Private::ParseCastShadow(const FXmlNode & InFixtureNode,FDMXOptionalBool & OutCastShadow)
```

AST · строки 109–123

```
111 Вызывает OutCastShadow.Reset()
113 Объявляет — constexpr TCHAR CastShadowTag[] = TEXT("CastShadow");
114 Объявляет — const FXmlNode* CastShadowNode = InFixtureNode.FindChildNode(CastShadowTag);
115 Если (CastShadowNode)
117   Объявляет — bool bCastShadow = CastShadowNode->GetContent() != TEXT("0") || CastShadowNode->GetContent().Equals(TEXT("true"), ESearchCase::IgnoreCase);
121   Записывает в OutCastShadow значение bCastShadow
```

<a id="sym-869608"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParsePosition

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 126 · function

```
void UE::DMXRuntime::DMXMVRFixture::Private::ParsePosition(const FXmlNode & InFixtureNode,FDMXOptionalGuid & OutPosition)
```

AST · строки 126–140

```
128 Вызывает OutPosition.Reset()
130 Объявляет — constexpr TCHAR PositionTag[] = TEXT("Position");
131 Объявляет — const FXmlNode* PositionNode = InFixtureNode.FindChildNode(PositionTag);
132 Если (PositionNode)
134   Объявляет — FGuid PositionGuid;
135   Если (FGuid::Parse(PositionNode->GetContent(), PositionGuid))
137     Записывает в OutPosition значение PositionGuid
```

<a id="sym-869609"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 143 · function

```
bool UE::DMXRuntime::DMXMVRFixture::Private::ParseFixtureID(const FXmlNode & InFixtureNode,FString & OutFixtureId)
```

AST · строки 143–156

```
145 Вызывает OutFixtureId.Reset()
147 Объявляет — constexpr TCHAR FixtureIdTag[] = TEXT("FixtureID");
148 Объявляет — const FXmlNode* FixtureIdNode = InFixtureNode.FindChildNode(FixtureIdTag);
149 Если (FixtureIdNode)
151   Записывает в OutFixtureId значение FixtureIdNode->GetContent()
152   Возвращает true
155 Возвращает false
```

<a id="sym-869610"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseUnitNumber

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 159 · function

```
bool UE::DMXRuntime::DMXMVRFixture::Private::ParseUnitNumber(const FXmlNode & InFixtureNode,int32 & OutUnitNumber)
```

AST · строки 159–174

```
162 Объявляет — constexpr TCHAR UnitNumberTag[] = TEXT("UnitNumber");
163 Объявляет — const FXmlNode* UnitNumberNode = InFixtureNode.FindChildNode(UnitNumberTag);
164 Если (UnitNumberNode)
166   Объявляет — int32 UnitNumber;
167   Если (LexTryParseString(UnitNumber, *UnitNumberNode->GetContent()))
169     Записывает в OutUnitNumber значение UnitNumber
170     Возвращает true
173 Возвращает false
```

<a id="sym-869611"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseAddresses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 177 · function

```
bool UE::DMXRuntime::DMXMVRFixture::Private::ParseAddresses(const FXmlNode & InFixtureNode,FDMXMVRFixtureAddresses & OutAddresses)
```

AST · строки 177–233

```
179 Объявляет — constexpr TCHAR AddressesTag[] = TEXT("Addresses");
180 Объявляет — const FXmlNode* AddressesNode = InFixtureNode.FindChildNode(AddressesTag);
182 Объявляет — constexpr TCHAR AddressTag[] = TEXT("Address");
183 Объявляет — const FXmlNode* AddressNode = AddressesNode ? AddressesNode->FindChildNode(AddressTag) : nullptr;
185 Если (AddressNode)
187   Объявляет — int32 Universe = -1;
188   Объявляет — int32 Address = -1;
190   Объявляет — auto ParseAddressStringLambda = [](const FXmlNode& InAddressNode, int32& OutUniverse, int32& OutAddress) -> const bool { const FString InAddressString = InAddressNode.GetContent(); int32 SeparatorIndex = INDEX_NONE; if (InAddressString.FindChar('.', SeparatorIndex)) { if (SeparatorIndex > 0 && SeparatorIndex < InAddressString.Len() - 2) { const FString UniverseString = InAddressString.Left(SeparatorIndex); const FString AddressString = InAddressString.RightChop(SeparatorIndex + 1); const bool bValidUniverse = LexTryParseString(OutUniverse, *UniverseString) && OutUniverse >= 0 && OutUniverse <= DMX_MAX_UNIVERSE; const bool bValidAddress = LexTryParseString(OutAddress, *UniverseString) && OutAddress >= 0 && OutAddress <= DMX_MAX_ADDRESS; return bValidUniverse && bValidAddress; } } else if (LexTryParseString(OutAddress, *InAddressString)) { static const int32 UniverseSize = 512; OutUniverse = OutAddress / UniverseSize; OutAddress = OutAddress % UniverseSize; return OutUniverse >= 0 && OutUniverse <= DMX_MAX_UNIVERSE && OutAddress >= 0 && OutAddress <= DMX_MAX_ADDRESS; } return false; }(*AddressNode, Universe, Address);
224   Если (ParseAddressStringLambda)
226     Записывает в OutAddresses.Universe значение Universe
227     Записывает в OutAddresses.Address значение Address
229     Возвращает true
232 Возвращает false
```

<a id="sym-869612"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseAddresses::__anon0c2754e30102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 191 · function

```
const bool UE::DMXRuntime::DMXMVRFixture::Private::ParseAddresses::__anon0c2754e30102(const FXmlNode& InAddressNode, int32& OutUniverse, int32& OutAddress)
```

Лямбда AST · строки 191–223

```
190 Захват лямбды — []
192 Объявляет — const FString InAddressString = InAddressNode.GetContent();
194 Объявляет — int32 SeparatorIndex = INDEX_NONE;
195 Если (InAddressString.FindChar('.', SeparatorIndex))
197   Если (SeparatorIndex > 0 && SeparatorIndex < InAddressString.Len() - 2)
199     Объявляет — const FString UniverseString = InAddressString.Left(SeparatorIndex);
200     Объявляет — const FString AddressString = InAddressString.RightChop(SeparatorIndex + 1);
202     Объявляет — const bool bValidUniverse = LexTryParseString(OutUniverse, *UniverseString) && OutUniverse >= 0 && OutUniverse <= DMX_MAX_UNIVERSE;
203     Объявляет — const bool bValidAddress = LexTryParseString(OutAddress, *UniverseString) && OutAddress >= 0 && OutAddress <= DMX_MAX_ADDRESS;
205     Возвращает bValidUniverse && bValidAddress
208 Иначе
208   Если (LexTryParseString(OutAddress, *InAddressString))
210     Объявляет — static const int32 UniverseSize = 512;
212     Записывает в OutUniverse значение OutAddress / UniverseSize
213     Записывает в OutAddress значение OutAddress % UniverseSize
215     Возвращает OutUniverse >= 0 && OutUniverse <= DMX_MAX_UNIVERSE && OutAddress >= 0 && OutAddress <= DMX_MAX_ADDRESS
222 Возвращает false
```

<a id="sym-869613"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseCIEColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 236 · function

```
void UE::DMXRuntime::DMXMVRFixture::Private::ParseCIEColor(const FXmlNode & InFixtureNode,FDMXOptionalColorCIE1931 & OutColorCIE1931)
```

AST · строки 236–268

```
238 Вызывает OutColorCIE1931.Reset()
240 Объявляет — constexpr TCHAR CIEColorTag[] = TEXT("CIEColor");
241 Объявляет — const FXmlNode* CIEColorNode = InFixtureNode.FindChildNode(CIEColorTag);
242 Если (CIEColorNode)
244   Объявляет — const FString CIEColorString = CIEColorNode->GetContent();
245   Если (CIEColorString.IsEmpty())
247     Завершает вызов без значения
250   Объявляет — TArray<FString> CIEColorArray;
251   Вызывает CIEColorString.ParseIntoArray(CIEColorArray, TEXT(","))
253   Если (CIEColorArray.Num() != 3 )
255     Завершает вызов без значения
258   Объявляет — FDMXGDTFColorCIE1931xyY Result;
259   Объявляет — bool bSuccess = LexTryParseString<float>(Result.X, *CIEColorArray[0]);
260   Записывает в bSuccess значение bSuccess && LexTryParseString<float>(Result.Y, *CIEColorArray[1])
261   Записывает в bSuccess значение bSuccess && LexTryParseString<float>(Result.YY, *CIEColorArray[2])
263   Если (bSuccess)
265     Записывает в OutColorCIE1931 значение Result
```

<a id="sym-869614"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseFixtureTypeId

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 271 · function

```
void UE::DMXRuntime::DMXMVRFixture::Private::ParseFixtureTypeId(const FXmlNode & InFixtureNode,FDMXOptionalInt32 & OutFixtureTypeId)
```

AST · строки 271–285

```
273 Вызывает OutFixtureTypeId.Reset()
275 Объявляет — constexpr TCHAR FixtureTypeIdTag[] = TEXT("FixtureTypeId");
276 Объявляет — const FXmlNode* FixtureTypeIdNode = InFixtureNode.FindChildNode(FixtureTypeIdTag);
277 Если (FixtureTypeIdNode)
279   Объявляет — int32 FixtureTypeId;
280   Если (LexTryParseString(FixtureTypeId, *FixtureTypeIdNode->GetContent()))
282     Записывает в OutFixtureTypeId значение FixtureTypeId
```

<a id="sym-869615"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseCustomId

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 288 · function

```
void UE::DMXRuntime::DMXMVRFixture::Private::ParseCustomId(const FXmlNode & InFixtureNode,FDMXOptionalInt32 & OutCustomId)
```

AST · строки 288–302

```
290 Вызывает OutCustomId.Reset()
292 Объявляет — constexpr TCHAR PositionTag[] = TEXT("Position");
293 Объявляет — const FXmlNode* PositionNode = InFixtureNode.FindChildNode(PositionTag);
294 Если (PositionNode)
296   Объявляет — int32 FixtureTypeId;
297   Если (LexTryParseString(FixtureTypeId, *PositionNode->GetContent()))
299     Записывает в OutCustomId значение FixtureTypeId
```

<a id="sym-869616"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseMappings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 305 · function

```
void UE::DMXRuntime::DMXMVRFixture::Private::ParseMappings(const FXmlNode & InFixtureNode,TArray<FDMXMVRFixtureMapping> & OutMappings)
```

AST · строки 305–368

```
307 Вызывает OutMappings.Reset()
309 Объявляет — constexpr TCHAR MappingsTag[] = TEXT("Mappings");
310 Объявляет — const FXmlNode* MappingsNode = InFixtureNode.FindChildNode(MappingsTag);
311 Если (MappingsNode)
313   Перебор — for (const FXmlNode* MappingNode : MappingsNode->GetChildrenNodes())
315     Объявляет — FDMXMVRFixtureMapping Mapping;
317     Объявляет — constexpr TCHAR ChildNodenName_LinkDef[] = TEXT("LinkDef");
318     Объявляет — const FXmlNode* LinkDefNode = MappingNode->FindChildNode(ChildNodenName_LinkDef);
319     Если (LinkDefNode && !FGuid::Parse(LinkDefNode->GetContent(), Mapping.LinkedDef))
321       Переходит к следующей итерации — continue;
324     Объявляет — constexpr TCHAR ChildNodenName_UX[] = TEXT("UX");
325     Объявляет — const FXmlNode* UXNode = InFixtureNode.FindChildNode(ChildNodenName_UX);
326     Объявляет — int32 UX;
327     Если (UXNode && LexTryParseString(UX, *UXNode->GetContent()))
329       Записывает в Mapping.UX значение UX
332     Объявляет — constexpr TCHAR ChildNodenName_UY[] = TEXT("UY");
333     Объявляет — const FXmlNode* UYNode = InFixtureNode.FindChildNode(ChildNodenName_UY);
334     Объявляет — int32 UY;
335     Если (UYNode && LexTryParseString(UY, *UYNode->GetContent()))
337       Записывает в Mapping.UY значение UY
340     Объявляет — constexpr TCHAR ChildNodenName_OX[] = TEXT("OX");
341     Объявляет — const FXmlNode* OXNode = InFixtureNode.FindChildNode(ChildNodenName_OX);
342     Объявляет — int32 OX;
343     Если (OXNode && LexTryParseString(OX, *OXNode->GetContent()))
345       Записывает в Mapping.OX значение OX
348     Объявляет — constexpr TCHAR ChildNodenName_OY[] = TEXT("OY");
349     Объявляет — const FXmlNode* OYNode = InFixtureNode.FindChildNode(ChildNodenName_OY);
350     Объявляет — int32 OY;
351     Если (OYNode && LexTryParseString(OY, *OYNode->GetContent()))
353       Записывает в Mapping.OY значение OY
357     Объявляет — constexpr TCHAR ChildNodenName_RZ[] = TEXT("RZ");
358     Объявляет — const FXmlNode* RZNode = InFixtureNode.FindChildNode(ChildNodenName_RZ);
359     Объявляет — int32 RZ;
360     Если (RZNode && !LexTryParseString(RZ, *RZNode->GetContent()))
362       Записывает в Mapping.RZ значение RZ
365     Вызывает OutMappings.Add(Mapping)
```

<a id="sym-869617"></a>

## UE::DMXRuntime::DMXMVRFixture::Private::ParseGobo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 371 · function

```
void UE::DMXRuntime::DMXMVRFixture::Private::ParseGobo(const FXmlNode & InFixtureNode,FDMXOptionalMVRFixtureGobo & OutGobo)
```

AST · строки 371–393

```
373 Вызывает OutGobo.Value.Reset()
375 Объявляет — constexpr TCHAR GoboTag[] = TEXT("Gobo");
376 Объявляет — const FXmlNode* GoboNode = InFixtureNode.FindChildNode(GoboTag);
377 Если (GoboNode)
379   Объявляет — FDMXMVRFixtureGobo FixtureGobo;
380   Объявляет — const FString& GoboResource = GoboNode->GetContent();
381   Записывает в FixtureGobo.Value значение GoboResource
383   Объявляет — constexpr TCHAR RotationTag[] = TEXT("Rotation");
384   Объявляет — const FXmlNode* GoboRotationNode = GoboNode->FindChildNode(RotationTag);
385   Объявляет — float GoboRotation;
386   Если (GoboRotationNode && LexTryParseString(GoboRotation, *GoboRotationNode->GetContent()))
388     Записывает в FixtureGobo.Rotation значение GoboRotation
391   Записывает в OutGobo.Value значение FixtureGobo
```

<a id="sym-869618"></a>

## FDMXMVRFixtureAddresses::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 396 · function

```
void FDMXMVRFixtureAddresses::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

AST · строки 396–410

```
398 Объявляет — const int32 AbsoluteChannel = Universe * DMX_UNIVERSE_SIZE + Address;
399 Объявляет — constexpr TCHAR Tag[] = TEXT("Address");
400 Объявляет — const FString Content = FString::FromInt(AbsoluteChannel);
402 Объявляет — constexpr TCHAR BreakAttributeName[] = TEXT("break");
403 Объявляет — constexpr TCHAR BreakAttributeValue[] = TEXT("0");
404 Объявляет — const TArray<FXmlAttribute> Attributes = { FXmlAttribute(BreakAttributeName, BreakAttributeValue) };
409 Вызывает ParentNode.AppendChildNode(Tag, Content, Attributes)
```

<a id="sym-869619"></a>

## FDMXOptionalMVRFixtureGobo::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 412 · function

```
void FDMXOptionalMVRFixtureGobo::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

AST · строки 412–433

```
414 Объявляет — const TOptional<float>& OptionalRotation = Value.GetValue().Rotation.Value;
415 Объявляет — const FString& Content = Value.GetValue().Value;
417 Если (!Content.IsEmpty() && OptionalRotation.IsSet())
420   Объявляет — constexpr TCHAR Tag[] = TEXT("Gobo");
422   Объявляет — TArray<FXmlAttribute> Attributes;
423   Если (OptionalRotation.IsSet())
425     Объявляет — constexpr TCHAR RotationAttributeName[] = TEXT("rotation");
426     Объявляет — constexpr int32 MinFractionalDigitsOfValue = 6;
427     Объявляет — const FString RotationAttributeValue = FString::SanitizeFloat(OptionalRotation.GetValue(), MinFractionalDigitsOfValue);
429     Вызывает Attributes.Add(FXmlAttribute(RotationAttributeName, RotationAttributeValue))
431   Вызывает ParentNode.AppendChildNode(Tag, Content, Attributes)
```

<a id="sym-869620"></a>

## FDMXMVRFixtureMapping::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 435 · function

```
void FDMXMVRFixtureMapping::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

AST · строки 435–481

```
437 Объявляет — constexpr TCHAR Tag[] = TEXT("Mapping");
438 Объявляет — constexpr TCHAR LinkDefAttributeName[] = TEXT("linkedDef");
439 Объявляет — const TArray<FXmlAttribute> Attributes { FXmlAttribute(LinkDefAttributeName, LinkedDef.ToString(EGuidFormats::DigitsWithHyphens)) };
443 Вызывает ParentNode.AppendChildNode(Tag)
444 Объявляет — FXmlNode* MappingXmlNode = ParentNode.GetChildrenNodes().Last();
445 Вызывает check(MappingXmlNode)
447 Если (UX.IsSet())
449   Объявляет — constexpr TCHAR UxTag[] = TEXT("ux");
450   Объявляет — const FString ChildContent = FString::FromInt(UX.GetValue());
451   Вызывает MappingXmlNode->AppendChildNode(UxTag, ChildContent)
454 Если (UY.IsSet())
456   Объявляет — constexpr TCHAR UyTag[] = TEXT("uy");
457   Объявляет — const FString ChildContent = FString::FromInt(UY.GetValue());
458   Вызывает MappingXmlNode->AppendChildNode(UyTag, ChildContent)
461 Если (OX.IsSet())
463   Объявляет — constexpr TCHAR OxTag[] = TEXT("ox");
464   Объявляет — const FString ChildContent = FString::FromInt(OX.GetValue());
465   Вызывает MappingXmlNode->AppendChildNode(OxTag, ChildContent)
468 Если (OY.IsSet())
470   Объявляет — constexpr TCHAR OyTag[] = TEXT("oy");
471   Объявляет — const FString ChildContent = FString::FromInt(OY.GetValue());
472   Вызывает MappingXmlNode->AppendChildNode(OyTag, ChildContent)
475 Если (RZ.IsSet())
477   Объявляет — constexpr TCHAR RzTag[] = TEXT("rz");
478   Объявляет — const FString ChildContent = FString::FromInt(RZ.GetValue());
479   Вызывает MappingXmlNode->AppendChildNode(RzTag, ChildContent)
```

<a id="sym-869621"></a>

## UDMXMVRFixtureNode::InitializeFromFixtureXmlNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 483 · function

```
bool UDMXMVRFixtureNode::InitializeFromFixtureXmlNode(const FXmlNode & FixtureXmlNode)
```

AST · строки 483–563

```
485 Вызывает checkf(FixtureXmlNode.GetTag() == TEXT("fixture"), TEXT("Trying to initialize a Fixture Node from Xml Node, but the Node's Tag is '%s' instead of 'Fixture'."), *FixtureXmlNode.GetTag())
487 Объявляет — constexpr TCHAR NodeName_Fixture[] = TEXT("Fixture");
488 Если (!ensureAlwaysMsgf(FixtureXmlNode.GetTag() == NodeName_Fixture, TEXT("Trying to parse MVR Fixture Node, but node name doesn't match.")))
490   Возвращает false
494 Объявляет — using namespace UE::DMXRuntime::DMXMVRFixture::Private;
495 Если (!ParseName(FixtureXmlNode, Name))
498   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Cannot parse Fixture Node as MVR Fixture Name. Failed to parse MVR Node %ls.", *FixtureXmlNode.GetTag())
499   Возвращает false
502 Если (!ParseUUID(FixtureXmlNode, UUID))
505   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Cannot parse Fixture '%ls' from MVR. Failed to parse MVR UUID.", *Name)
506   Возвращает false
509 Вызывает ParseMatrix(FixtureXmlNode, Matrix)
510 Если (Matrix.IsSet() && !Matrix.GetValue().IsValid())
513   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Imported Fixture '%ls' from MVR but its Transformation Matrix is not valid, using Identity instead.", *Name)
514   Записывает в Matrix значение FTransform::Identity
517 Если (!ParseGDTFSpec(FixtureXmlNode, GDTFSpec))
520   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Cannot parse Fixture '%ls' from MVR. No valid GDTF Spec specified.", *Name)
521   Возвращает false
524 Если (!ParseGDTFMode(FixtureXmlNode, GDTFMode))
527   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Cannot parse Fixture '%ls' from MVR. No valid GDTF Mode specified.", *Name)
528   Возвращает false
531 Вызывает ParseFocus(FixtureXmlNode, Focus)
532 Вызывает ParseCastShadow(FixtureXmlNode, CastShadow)
533 Вызывает ParsePosition(FixtureXmlNode, Position)
535 Если (!ParseFixtureID(FixtureXmlNode, FixtureID))
538   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Imported Fixture '%ls' from MVR. No valid Fixture Id specified. Fixture Id set to Fixture Name.", *Name)
539   Записывает в FixtureID значение TEXT("")
542 Если (!ParseUnitNumber(FixtureXmlNode, UnitNumber))
545   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Imported Fixture '%ls' from MVR. No valid Unit Number specified. Unit Number set to ''0'.", *Name)
546   Записывает в UnitNumber значение 0
549 Если (!ParseAddresses(FixtureXmlNode, Addresses))
552   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Cannot parse Fixture '%ls' from MVR. No valid Addresses specified.", *Name)
553   Возвращает false
556 Вызывает ParseCIEColor(FixtureXmlNode, CIEColor)
557 Вызывает ParseFixtureTypeId(FixtureXmlNode, FixtureTypeId)
558 Вызывает ParseCustomId(FixtureXmlNode, CustomId)
559 Вызывает ParseMappings(FixtureXmlNode, Mappings)
560 Вызывает ParseGobo(FixtureXmlNode, Gobo)
562 Возвращает true
```

<a id="sym-869622"></a>

## UDMXMVRFixtureNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 565 · function

```
void UDMXMVRFixtureNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

AST · строки 565–726

```
567 Вызывает checkf(ParentNode.GetTag() == TEXT("childlist"), TEXT("Fixture Nodes have to be created in a Child List, but parent node is %s."), *ParentNode.GetTag())
569 Объявляет — constexpr bool bLogInvalidReason = true;
570 Если (!IsValid(bLogInvalidReason))
572   Завершает вызов без значения
575 Объявляет — constexpr TCHAR FixtureTag[] = TEXT("Fixture");
576 Вызывает ParentNode.AppendChildNode(FixtureTag)
577 Объявляет — FXmlNode* FixtureXmlNode = ParentNode.GetChildrenNodes().Last();
578 Вызывает check(FixtureXmlNode)
580 Объявляет — TArray<FXmlAttribute> Attributes;
583 Объявляет — constexpr TCHAR NameAttributeName[] = TEXT("name");
584 Объявляет — FXmlAttribute NameAttribute(NameAttributeName, Name);
585 Вызывает Attributes.Add(NameAttribute)
588 Если (!ensureAlwaysMsgf(UUID.IsValid(), TEXT("Cannot export MVR Fixture '%s'. Invalid UUID specified."), *Name))
590   Завершает вызов без значения
593 Объявляет — constexpr TCHAR UUIDAttributeName[] = TEXT("uuid");
594 Объявляет — FXmlAttribute UUIDAttribute(UUIDAttributeName, UUID.ToString(EGuidFormats::DigitsWithHyphens));
595 Вызывает Attributes.Add(UUIDAttribute)
598 Если (MultiPatch.IsSet())
600   Объявляет — constexpr TCHAR MultiPatchAttributeName[] = TEXT("multipatch");
601   Объявляет — FXmlAttribute MultiPatchAttribute(MultiPatchAttributeName, MultiPatch.GetValue().ToString(EGuidFormats::DigitsWithHyphens));
602   Вызывает Attributes.Add(MultiPatchAttribute)
605 Вызывает FixtureXmlNode->SetAttributes(Attributes)
612 Если (Matrix.IsSet())
614   Объявляет — constexpr TCHAR Tag[] = TEXT("Matrix");
615   Объявляет — const FString Content = FDMXRuntimeUtils::ConvertTransformToGDTF4x3MatrixString(Matrix.GetValue());
616   Вызывает FixtureXmlNode->AppendChildNode(Tag, Content)
621 Объявляет — constexpr TCHAR Tag[] = TEXT("GDTFSpec");
622 Вызывает FixtureXmlNode->AppendChildNode(Tag, GDTFSpec)
627 Объявляет — constexpr TCHAR Tag[] = TEXT("GDTFMode");
628 Вызывает FixtureXmlNode->AppendChildNode(Tag, GDTFMode)
632 Если (Focus.IsSet())
634   Объявляет — constexpr TCHAR Tag[] = TEXT("Focus");
635   Объявляет — const FString Content = Focus.GetValue().ToString(EGuidFormats::DigitsWithHyphens);
636   Вызывает FixtureXmlNode->AppendChildNode(Tag, Content)
640 Если (CastShadow.IsSet())
642   Объявляет — constexpr TCHAR Tag[] = TEXT("CastShadow");
643   Объявляет — const FString Content = CastShadow.GetValue() ? TEXT("true") : TEXT("false");
644   Вызывает FixtureXmlNode->AppendChildNode(Tag, Content)
648 Если (Position.IsSet())
650   Объявляет — constexpr TCHAR Tag[] = TEXT("Position");
651   Объявляет — const FString Content = Position.GetValue().ToString(EGuidFormats::DigitsWithHyphens);
652   Вызывает FixtureXmlNode->AppendChildNode(Tag, Content)
657 Объявляет — constexpr TCHAR Tag[] = TEXT("FixtureID");
658 Вызывает FixtureXmlNode->AppendChildNode(Tag, FixtureID)
663 Объявляет — constexpr TCHAR Tag[] = TEXT("UnitNumber");
664 Объявляет — const FString Content = FString::FromInt(UnitNumber);
665 Вызывает FixtureXmlNode->AppendChildNode(Tag, Content)
670 Объявляет — constexpr TCHAR Tag[] = TEXT("Addresses");
671 Вызывает FixtureXmlNode->AppendChildNode(Tag)
672 Объявляет — FXmlNode* AddressesXmlNode = FixtureXmlNode->GetChildrenNodes().Last();
673 Вызывает check(AddressesXmlNode)
675 Вызывает Addresses.CreateXmlNodeInParent(*AddressesXmlNode)
679 Если (CIEColor.IsSet())
681   Объявляет — constexpr TCHAR Tag[] = TEXT("CIEColor");
682   Объявляет — const FString Content = CIEColor.GetValue().ToString();
683   Вызывает FixtureXmlNode->AppendChildNode(Tag, Content)
687 Если (FixtureTypeId.IsSet())
689   Объявляет — constexpr TCHAR Tag[] = TEXT("FixtureTypeId");
690   Объявляет — const FString Content = FString::FromInt(FixtureTypeId.GetValue());
691   Вызывает FixtureXmlNode->AppendChildNode(Tag, Content)
695 Если (CustomId.IsSet())
697   Объявляет — constexpr TCHAR Tag[] = TEXT("CustomId");
698   Объявляет — const FString Content = FString::FromInt(CustomId.GetValue());
699   Вызывает FixtureXmlNode->AppendChildNode(Tag, Content)
703 Если (Mappings.Num() > 0)
705   Объявляет — constexpr TCHAR Tag[] = TEXT("Mappings");
706   Вызывает FixtureXmlNode->AppendChildNode(Tag)
707   Объявляет — FXmlNode* MappingsXmlNode = FixtureXmlNode->GetChildrenNodes().Last();
708   Вызывает check(MappingsXmlNode)
710   Перебор — for (const FDMXMVRFixtureMapping& Mapping : Mappings)
712     Вызывает Mapping.CreateXmlNodeInParent(*MappingsXmlNode)
717 Если (Gobo.Value.IsSet())
719   Объявляет — constexpr TCHAR Tag[] = TEXT("Gobo");
720   Вызывает FixtureXmlNode->AppendChildNode(Tag)
721   Объявляет — FXmlNode* GoboXmlNode = FixtureXmlNode->GetChildrenNodes().Last();
722   Вызывает check(GoboXmlNode)
724   Вызывает Gobo.CreateXmlNodeInParent(*GoboXmlNode)
```

<a id="sym-869623"></a>

## UDMXMVRFixtureNode::IsValid

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRFixtureNode.cpp, строка 728 · function

```
bool UDMXMVRFixtureNode::IsValid(bool bLogInvalidReason) const
```

AST · строки 728–778

```
730 Объявляет — const FString BeautifulName = Name.IsEmpty() ? TEXT("unnamed") : Name;
732 Если (!UUID.IsValid())
734   Если (bLogInvalidReason)
736     Вызывает UE_LOGF(LogDMXRuntime, Warning, "Fixture '%ls' is not a valid MVR Fixture, its Fixture UUID is invalid.", *BeautifulName)
738   Возвращает false
741 Если (GDTFSpec.IsEmpty())
743   Если (bLogInvalidReason)
745     Вызывает UE_LOGF(LogDMXRuntime, Warning, "Fixture '%ls' is not a valid MVR Fixture, its GDTFSpec is empty.", *BeautifulName)
747   Возвращает false
750 Если (GDTFMode.IsEmpty())
752   Если (bLogInvalidReason)
754     Вызывает UE_LOGF(LogDMXRuntime, Warning, "Fixture '%ls' is not a valid MVR Fixture, its GDTFMode is empty.", *BeautifulName)
756   Возвращает false
759 Если (Addresses.Universe < 0 || Addresses.Universe > DMX_MAX_UNIVERSE)
761   Если (bLogInvalidReason)
763     Вызывает UE_LOGF(LogDMXRuntime, Warning, "Fixture '%ls' is not a valid MVR Fixture, its Universe is < 0 or larger than the Range supported by UE.", *BeautifulName)
765   Возвращает false
768 Если (Addresses.Address < 1 || Addresses.Address > DMX_MAX_ADDRESS)
770   Если (bLogInvalidReason)
772     Вызывает UE_LOGF(LogDMXRuntime, Warning, "Fixture '%ls' is not a valid MVR Fixture, its Address is < 1 or > 512.", *BeautifulName)
774   Возвращает false
777 Возвращает true
```

<a id="sym-869624"></a>

## UDMXMVRGroupObjectNode::UDMXMVRGroupObjectNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRGroupObjectNode.cpp, строка 14 · function

```
UDMXMVRGroupObjectNode::UDMXMVRGroupObjectNode()
```

AST · строки 14–17

```
16 Записывает в ChildListNode значение CreateDefaultSubobject<UDMXMVRChildListNode>("ChildListNode")
```

<a id="sym-869625"></a>

## UDMXMVRGroupObjectNode::InitializeFromGroupObjectXmlNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRGroupObjectNode.cpp, строка 19 · function

```
void UDMXMVRGroupObjectNode::InitializeFromGroupObjectXmlNode(const FXmlNode & GroupObjectXmlNode)
```

AST с фрагментами · строки 19–51

```
21 Вызывает checkf(GroupObjectXmlNode.GetTag() == TEXT("groupobject"), TEXT("Trying to initialize a Group Object Node from Xml Node, but the Node's Tag is '%s' instead of 'GroupObject'."), *GroupObjectXmlNode.GetTag())
22 Вызывает checkf(ChildListNode, TEXT("Default Subobject 'ChildListNode' is invalid, this is not expected."))
25 Объявляет — constexpr TCHAR AttributeName_UUID[] = TEXT("UUID");
26 Объявляет — const FString UUIDString = GroupObjectXmlNode.GetAttribute(AttributeName_UUID);
27 Если (!FGuid::Parse(UUIDString, UUID))
29   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Found invalid UUID of Group Object when parsing MVR File. Skipping Group Object.")
32 Объявляет — constexpr TCHAR AttributeName_Name[] = TEXT("Name");
33 Объявляет — const FString NameString = GroupObjectXmlNode.GetAttribute(AttributeName_Name);
34 Если (!NameString.IsEmpty())
36   Записывает в Name.Value значение NameString
39 Объявляет — static const FString AttributeName_Matrix = TEXT("Matrix");
40 Объявляет — const FString MatrixString = GroupObjectXmlNode.GetAttribute(AttributeName_Matrix);
41 Записывает в Matrix значение FDMXRuntimeUtils::ParseGDTFMatrix(MatrixString)
44 Объявляет — static const FString NodeName_ChildList = TEXT("ChildList");
45 Объявляет — const FXmlNode* ChildListXmlNode = GroupObjectXmlNode.FindChildNode(NodeName_ChildList);
47 Если (ChildListXmlNode)
49   Вызывает ChildListNode->InitializeFromChildListXmlNode(*ChildListXmlNode)
```

<a id="sym-869626"></a>

## UDMXMVRGroupObjectNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRGroupObjectNode.cpp, строка 53 · function

```
void UDMXMVRGroupObjectNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

AST · строки 53–72

```
55 Вызывает checkf(ParentNode.GetTag() == TEXT("childlist"), TEXT("Group Object Nodes have to be created in a Child List node, but parent node is %s."), *ParentNode.GetTag())
58 Если (!ChildListNode || ChildListNode->GetParametricObjectNodes().IsEmpty())
60   Завершает вызов без значения
63 Объявляет — constexpr TCHAR GroupObjectTag[] = TEXT("GroupObject");
64 Вызывает ParentNode.AppendChildNode(GroupObjectTag)
65 Объявляет — FXmlNode* GroupObjectXmlNode = ParentNode.GetChildrenNodes().Last();
66 Вызывает check(GroupObjectXmlNode)
68 Если (ChildListNode)
70   Вызывает ChildListNode->CreateXmlNodeInParent(*GroupObjectXmlNode)
```

<a id="sym-869627"></a>

## UDMXMVRGroupObjectNode::GetFixtureNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRGroupObjectNode.cpp, строка 74 · function

```
void UDMXMVRGroupObjectNode::GetFixtureNodes(TArray<UDMXMVRFixtureNode * > & OutFixtureNodes) const
```

AST · строки 74–79

```
76 Вызывает checkf(ChildListNode, TEXT("Default Subobject 'ChildListNode' is invalid, this is not expected."))
78 Вызывает ChildListNode->GetFixtureNodes(OutFixtureNodes)
```

<a id="sym-869628"></a>

## UDMXMVRGroupObjectNode::Contains

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRGroupObjectNode.cpp, строка 81 · function

```
bool UDMXMVRGroupObjectNode::Contains(UDMXMVRParametricObjectNodeBase * ParametricObjectNode)
```

AST · строки 81–102

```
83 Вызывает checkf(ChildListNode, TEXT("Default Subobject 'ChildListNode' is invalid, this is not expected."))
85 Перебор — for (UDMXMVRParametricObjectNodeBase* Other : ChildListNode->GetParametricObjectNodes())
87   Если (UDMXMVRGroupObjectNode* GroupObjectNode = Cast<UDMXMVRGroupObjectNode>(Other))
89     Если (GroupObjectNode->Contains(ParametricObjectNode))
91       Возвращает true
95   Если (Other == ParametricObjectNode)
97     Возвращает true
101 Возвращает false
```

<a id="sym-869629"></a>

## UDMXMVRGroupObjectNode::FindParametricObjectNodeByUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRGroupObjectNode.cpp, строка 104 · function

```
TObjectPtr<UDMXMVRParametricObjectNodeBase> * UDMXMVRGroupObjectNode::FindParametricObjectNodeByUUID(const FGuid & InUUID)
```

AST · строки 104–109

```
106 Вызывает checkf(ChildListNode, TEXT("Default Subobject 'ChildListNode' is invalid, this is not expected."))
108 Возвращает ChildListNode->FindParametricObjectNodeByUUID(InUUID)
```

<a id="sym-869630"></a>

## UDMXMVRGroupObjectNode::RemoveParametricObjectNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRGroupObjectNode.cpp, строка 111 · function

```
bool UDMXMVRGroupObjectNode::RemoveParametricObjectNode(UDMXMVRParametricObjectNodeBase * ParametricObjectNode)
```

AST · строки 111–116

```
113 Вызывает checkf(ChildListNode, TEXT("Default Subobject 'ChildListNode' is invalid, this is not expected."))
115 Возвращает ChildListNode->RemoveParametricObject(ParametricObjectNode)
```

<a id="sym-869631"></a>

## UDMXMVRLayerNode::UDMXMVRLayerNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRLayerNode.cpp, строка 14 · function

```
UDMXMVRLayerNode::UDMXMVRLayerNode()
```

AST · строки 14–18

```
16 Записывает в UUID значение FGuid::NewGuid()
17 Записывает в ChildListNode значение CreateDefaultSubobject<UDMXMVRChildListNode>("ChildListNode")
```

<a id="sym-869632"></a>

## UDMXMVRLayerNode::InitializeFromLayerXmlNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRLayerNode.cpp, строка 20 · function

```
void UDMXMVRLayerNode::InitializeFromLayerXmlNode(const FXmlNode & LayerXmlNode)
```

AST с фрагментами · строки 20–53

```
22 Вызывает checkf(ChildListNode, TEXT("Default Subobject 'ChildListNode' is invalid, this is not expected."))
23 Вызывает checkf(LayerXmlNode.GetTag() == TEXT("layer"), TEXT("Trying to initialize a Layer Node from Xml Node, but the Node's Tag is '%s' instead of 'Layer'."), *LayerXmlNode.GetTag())
26 Объявляет — constexpr TCHAR AttributeName_UUID[] = TEXT("UUID");
27 Объявляет — const FString UUIDString = LayerXmlNode.GetAttribute(AttributeName_UUID);
28 Если (!FGuid::Parse(UUIDString, UUID))
30   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Found invalid UUID of Layer when parsing MVR File. Skipping Layer.")
33 Объявляет — constexpr TCHAR AttributeName_Name[] = TEXT("Name");
34 Объявляет — const FString NameString = LayerXmlNode.GetAttribute(AttributeName_Name);
35 Если (!NameString.IsEmpty())
37   Записывает в Name.Value значение NameString
41 Объявляет — static const FString AttributeName_Matrix = TEXT("Matrix");
42 Объявляет — const FString MatrixString = LayerXmlNode.GetAttribute(AttributeName_Matrix);
43 Записывает в Matrix значение FDMXRuntimeUtils::ParseGDTFMatrix(MatrixString)
46 Объявляет — static const FString NodeName_ChildList = TEXT("ChildList");
47 Объявляет — const FXmlNode* ChildListXmlNode = LayerXmlNode.FindChildNode(NodeName_ChildList);
49 Если (ChildListXmlNode)
51   Вызывает ChildListNode->InitializeFromChildListXmlNode(*ChildListXmlNode)
```

<a id="sym-869633"></a>

## UDMXMVRLayerNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRLayerNode.cpp, строка 55 · function

```
void UDMXMVRLayerNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

AST · строки 55–104

```
57 Вызывает checkf(ChildListNode, TEXT("Default Subobject 'ChildListNode' is invalid, this is not expected."))
58 Вызывает checkf(ParentNode.GetTag() == TEXT("layers"), TEXT("Layer Nodes have to be created in a Layers node, but parent node is %s."), *ParentNode.GetTag())
61 Объявляет — constexpr TCHAR Tag[] = TEXT("Layer");
62 Вызывает ParentNode.AppendChildNode(Tag)
63 Объявляет — FXmlNode* LayerXmlNode = ParentNode.GetChildrenNodes().Last();
64 Вызывает check(LayerXmlNode)
66 Объявляет — TArray<FXmlAttribute> Attributes;
68 Если (Name.IsSet())
70   Объявляет — constexpr TCHAR NameAttributeName[] = TEXT("name");
71   Объявляет — FXmlAttribute Attribute = FXmlAttribute(NameAttributeName, Name.GetValue());
72   Вызывает Attributes.Add(Attribute)
74 Объявляет — const FString NonOptionalName = Name.IsSet() ? Name.GetValue() : TEXT("Unnamed");
76 Если (!UUID.IsValid())
78   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Cannot export MVR Layer '%ls'. Invalid UUID specified.", *NonOptionalName)
79   Завершает вызов без значения
82 Объявляет — constexpr TCHAR UUIDAttributeName[] = TEXT("uuid");
83 Объявляет — FXmlAttribute Attribute = FXmlAttribute(UUIDAttributeName, UUID.ToString(EGuidFormats::DigitsWithHyphens));
84 Вызывает Attributes.Add(Attribute)
86 Вызывает LayerXmlNode->SetAttributes(Attributes)
90 Если (Matrix.IsSet())
92   Объявляет — constexpr TCHAR MatrixTag[] = TEXT("Matrix");
93   Объявляет — const FString MatrixContent = FDMXRuntimeUtils::ConvertTransformToGDTF4x3MatrixString(Matrix.GetValue());
94   Вызывает ParentNode.AppendChildNode(MatrixTag, MatrixContent)
95   Объявляет — FXmlNode* MatrixXmlNode = ParentNode.GetChildrenNodes().Last();
96   Вызывает check(MatrixXmlNode)
100 Если (ChildListNode)
102   Вызывает ChildListNode->CreateXmlNodeInParent(*LayerXmlNode)
```

<a id="sym-869634"></a>

## UDMXMVRLayerNode::GetFixtureNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRLayerNode.cpp, строка 106 · function

```
void UDMXMVRLayerNode::GetFixtureNodes(TArray<UDMXMVRFixtureNode * > & OutFixtureNodes) const
```

AST · строки 106–110

```
108 Вызывает checkf(ChildListNode, TEXT("Unexpected: ChildListNode is instanced, but its pointer is invalid."))
109 Вызывает ChildListNode->GetFixtureNodes(OutFixtureNodes)
```

<a id="sym-869635"></a>

## UDMXMVRLayerNode::Contains

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRLayerNode.cpp, строка 112 · function

```
bool UDMXMVRLayerNode::Contains(UDMXMVRParametricObjectNodeBase * ParametricObjectNode)
```

AST · строки 112–121

```
114 Вызывает checkf(ChildListNode, TEXT("Unexpected: ChildListNode is instanced, but its pointer is invalid."))
115 Если (ChildListNode->Contains(ParametricObjectNode))
117   Возвращает true
120 Возвращает false
```

<a id="sym-869636"></a>

## UDMXMVRLayerNode::FindParametricObjectNodeByUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRLayerNode.cpp, строка 123 · function

```
TObjectPtr<UDMXMVRParametricObjectNodeBase> * UDMXMVRLayerNode::FindParametricObjectNodeByUUID(const FGuid & InUUID) const
```

AST · строки 123–133

```
125 Вызывает checkf(ChildListNode, TEXT("Unexpected: ChildListNode is instanced, but its pointer is invalid."))
126 Объявляет — TObjectPtr<UDMXMVRParametricObjectNodeBase>* ParametricObjectNodePtr = ChildListNode->FindParametricObjectNodeByUUID(InUUID);
127 Если (ParametricObjectNodePtr)
129   Возвращает ParametricObjectNodePtr
132 Возвращает nullptr
```

<a id="sym-869637"></a>

## UDMXMVRLayersNode::InitializeFromLayersXmlNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRLayersNode.cpp, строка 12 · function

```
void UDMXMVRLayersNode::InitializeFromLayersXmlNode(const FXmlNode & LayersXmlNode)
```

AST · строки 12–23

```
14 Вызывает checkf(LayersXmlNode.GetTag() == TEXT("layers"), TEXT("Trying to initialize a Layers Node from Xml Node, but the Node's Tag is '%s' instead of 'Layers'."), *LayersXmlNode.GetTag())
17 Вызывает LayerNodes.Reset()
18 Перебор — for (const FXmlNode* LayerXmlNode : LayersXmlNode.GetChildrenNodes())
20   Объявляет — UDMXMVRLayerNode* NewLayer = CreateLayer();
21   Вызывает NewLayer->InitializeFromLayerXmlNode(*LayerXmlNode)
```

<a id="sym-869638"></a>

## UDMXMVRLayersNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRLayersNode.cpp, строка 25 · function

```
void UDMXMVRLayersNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

AST · строки 25–38

```
27 Вызывает checkf(ParentNode.GetTag() == TEXT("scene"), TEXT("The Layers Node has to be created in a Scene node, but parent node is %s."), *ParentNode.GetTag())
29 Объявляет — constexpr TCHAR Tag[] = TEXT("Layers");
30 Вызывает ParentNode.AppendChildNode(Tag)
31 Объявляет — FXmlNode* LayersXmlNode = ParentNode.GetChildrenNodes().Last();
32 Вызывает check(LayersXmlNode)
34 Перебор — for (const UDMXMVRLayerNode* LayerNode : LayerNodes)
36   Вызывает LayerNode->CreateXmlNodeInParent(*LayersXmlNode)
```

<a id="sym-869639"></a>

## UDMXMVRLayersNode::GetFixtureNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRLayersNode.cpp, строка 40 · function

```
void UDMXMVRLayersNode::GetFixtureNodes(TArray<UDMXMVRFixtureNode * > & OutFixtureNodes) const
```

AST · строки 40–46

```
42 Перебор — for (UDMXMVRLayerNode* Layer : LayerNodes)
44   Вызывает Layer->GetFixtureNodes(OutFixtureNodes)
```

<a id="sym-869640"></a>

## UDMXMVRLayersNode::FindParametricObjectNodeByUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRLayersNode.cpp, строка 48 · function

```
TObjectPtr<UDMXMVRParametricObjectNodeBase> * UDMXMVRLayersNode::FindParametricObjectNodeByUUID(const FGuid & UUID) const
```

AST · строки 48–59

```
50 Перебор — for (UDMXMVRLayerNode* Layer : LayerNodes)
52   Объявляет — TObjectPtr<UDMXMVRParametricObjectNodeBase>* ParametricObjectNodePtr = Layer->FindParametricObjectNodeByUUID(UUID);
53   Если (ParametricObjectNodePtr)
55     Возвращает ParametricObjectNodePtr
58 Возвращает nullptr
```

<a id="sym-869641"></a>

## UDMXMVRLayersNode::CreateLayer

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRLayersNode.cpp, строка 61 · function

```
UDMXMVRLayerNode * UDMXMVRLayersNode::CreateLayer()
```

AST · строки 61–67

```
63 Объявляет — UDMXMVRLayerNode* NewLayerNode = NewObject<UDMXMVRLayerNode>(this);
64 Вызывает LayerNodes.Add(NewLayerNode)
66 Возвращает NewLayerNode
```

<a id="sym-869642"></a>

## UDMXMVRLayersNode::RemoveLayer

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRLayersNode.cpp, строка 69 · function

```
void UDMXMVRLayersNode::RemoveLayer(UDMXMVRLayerNode * LayerNodeToRemove)
```

AST · строки 69–73

```
71 Объявляет — const int32 NumRemovedElements = LayerNodes.RemoveSingle(LayerNodeToRemove);
72 Вызывает ensureMsgf(NumRemovedElements == 1, TEXT("Tried to remove Layer from MVR Layers Node, but the Layer was not contained in the Layers Node."))
```

<a id="sym-869643"></a>

## UDMXMVRParametricObjectNodeBase::UDMXMVRParametricObjectNodeBase

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRParametricObjectNodeBase.cpp, строка 9 · function

```
UDMXMVRParametricObjectNodeBase::UDMXMVRParametricObjectNodeBase()
```

AST · строки 9–12

```
11 Записывает в UUID значение FGuid::NewGuid()
```

<a id="sym-869644"></a>

## UDMXMVRParametricObjectNodeBase::GetLayer

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRParametricObjectNodeBase.cpp, строка 14 · function

```
UDMXMVRLayerNode * UDMXMVRParametricObjectNodeBase::GetLayer()
```

AST · строки 14–17

```
16 Возвращает const_cast<UDMXMVRLayerNode*>(const_cast<const UDMXMVRParametricObjectNodeBase*>(this)->GetLayer())
```

<a id="sym-869645"></a>

## UDMXMVRParametricObjectNodeBase::GetLayer

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRParametricObjectNodeBase.cpp, строка 19 · function

```
const UDMXMVRLayerNode * UDMXMVRParametricObjectNodeBase::GetLayer() const
```

AST · строки 19–33

```
22 Цикл — for (const UObject* Object = this; Object; Object = Object->GetOuter())
24   Если (Object->GetClass() == UDMXMVRLayerNode::StaticClass())
26     Возвращает Cast<UDMXMVRLayerNode>(Object)
28   Записывает в Object значение Object->GetOuter()
31 Вызывает ensureMsgf(0, TEXT("Unexpected: No outer Layer found for Parametric Object Node."))
32 Возвращает nullptr
```

<a id="sym-869646"></a>

## UDMXMVRParametricObjectNodeBase::GetGroup

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRParametricObjectNodeBase.cpp, строка 35 · function

```
UDMXMVRGroupObjectNode * UDMXMVRParametricObjectNodeBase::GetGroup()
```

AST · строки 35–38

```
37 Возвращает const_cast<UDMXMVRGroupObjectNode*>(const_cast<const UDMXMVRParametricObjectNodeBase*>(this)->GetGroup())
```

<a id="sym-869647"></a>

## UDMXMVRParametricObjectNodeBase::GetGroup

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRParametricObjectNodeBase.cpp, строка 40 · function

```
const UDMXMVRGroupObjectNode * UDMXMVRParametricObjectNodeBase::GetGroup() const
```

AST · строки 40–53

```
43 Цикл — for (const UObject* Object = this; Object; Object = Object->GetOuter())
45   Если (Object->GetClass() == UDMXMVRLayerNode::StaticClass())
47     Возвращает Cast<UDMXMVRGroupObjectNode>(Object)
49   Записывает в Object значение Object->GetOuter()
52 Возвращает nullptr
```

<a id="sym-869648"></a>

## UDMXMVRParametricObjectNodeBase::GetTransformAbsolute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRParametricObjectNodeBase.cpp, строка 55 · function

```
FTransform UDMXMVRParametricObjectNodeBase::GetTransformAbsolute() const
```

AST · строки 55–74

```
57 Объявляет — FTransform Result = Matrix.IsSet() ? Matrix.GetValue() : FTransform::Identity;
59 Цикл — for (const UDMXMVRGroupObjectNode* Group = GetGroup(); Group; Group = Group->GetGroup())
61   Если (Group->Matrix.IsSet())
63     Обновляет Result операцией *= с Group->Matrix.GetValue()
67 Объявляет — const UDMXMVRLayerNode* Layer = GetLayer();
68 Если (Layer && Layer->Matrix.IsSet())
70   Обновляет Result операцией *= с Layer->Matrix.GetValue()
73 Возвращает Result
```

<a id="sym-869649"></a>

## UDMXMVRParametricObjectNodeBase::SetTransformAbsolute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRParametricObjectNodeBase.cpp, строка 76 · function

```
void UDMXMVRParametricObjectNodeBase::SetTransformAbsolute(FTransform NewTransform)
```

AST · строки 76–93

```
78 Цикл — for (UDMXMVRGroupObjectNode* Group = GetGroup(); Group; Group = Group->GetGroup())
80   Если (Group->Matrix.IsSet())
82     Записывает в NewTransform значение NewTransform.Inverse() * Group->Matrix.GetValue()
86 Объявляет — UDMXMVRLayerNode* Layer = GetLayer();
87 Если (Layer && Layer->Matrix.IsSet())
89   Записывает в NewTransform значение NewTransform.Inverse() * Layer->Matrix.GetValue()
92 Записывает в Matrix значение NewTransform
```

<a id="sym-869650"></a>

## UDMXMVRRootNode::UDMXMVRRootNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRRootNode.cpp, строка 19 · function

```
UDMXMVRRootNode::UDMXMVRRootNode()
```

AST · строки 19–23

```
21 Записывает в UserDataNode значение CreateDefaultSubobject<UDMXMVRUserDataNode>("UserDataNode")
22 Записывает в SceneNode значение CreateDefaultSubobject<UDMXMVRSceneNode>("SceneNode")
```

<a id="sym-869651"></a>

## UDMXMVRRootNode::InitializeFromGeneralSceneDescriptionXml

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRRootNode.cpp, строка 25 · function

```
bool UDMXMVRRootNode::InitializeFromGeneralSceneDescriptionXml(const TSharedRef<FXmlFile> & GeneralSceneDescriptionXml)
```

AST · строки 25–79

```
27 Вызывает checkf(SceneNode, TEXT("Default Subobject 'SceneNode' is invalid, this is not expected."))
30 Объявляет — FXmlNode* RootNode = GeneralSceneDescriptionXml->GetRootNode();
31 Если (!RootNode)
33   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Cannot parse MVR file. Root node is invalid.")
34   Возвращает false
37 Объявляет — constexpr TCHAR VerMajorAttributeName[] = TEXT("verMajor");
38 Объявляет — const FString VerMajorString = RootNode->GetAttribute(VerMajorAttributeName);
39 Объявляет — int32 VerMajor;
40 Если (!LexTryParseString<int32>(VerMajor, *VerMajorString))
42   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Invalid MVR GeneralSceneDescription.xml. Major Version is not set.")
43   Возвращает false
46 Объявляет — constexpr TCHAR VerMinorAttributeName[] = TEXT("verMinor");
47 Объявляет — const FString VerMinorString = RootNode->GetAttribute(VerMinorAttributeName);
48 Объявляет — int32 VerMinor;
49 Если (!LexTryParseString<int32>(VerMinor, *VerMinorString))
51   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Invalid MVR GeneralSceneDescription.xml. Minor Version is not set.")
52   Возвращает false
55 Если (FDMXMVRVersion::MajorVersion < VerMajor || (FDMXMVRVersion::MajorVersion == VerMajor && FDMXMVRVersion::MinorVersion < VerMinor))
58   Объявляет — const FText VerMajorText = FText::FromString(VerMajorString);
59   Объявляет — const FText VerMinorText = FText::FromString(VerMinorString);
60   Объявляет — const FText EngineMajorVerText = FText::FromString(FDMXMVRVersion::GetMajorVersionAsString());
61   Объявляет — const FText EngineMinorVerText = FText::FromString(FDMXMVRVersion::GetMinorVersionAsString());
63   Объявляет — const EAppReturnType::Type DialogResult = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(NSLOCTEXT("DMXMVRRootNode", "TryLoadMVRWithVersionNewThanEngineDialog", "Warning: Version '{0}.{1}' of MVR is newer than the MVR Version supported by the Engine, '{2}.{3}'. Do you want to try to load the MVR anyways (not recommended)?"), VerMajorText, VerMinorText, EngineMajorVerText, EngineMinorVerText));
64   Если (DialogResult == EAppReturnType::No)
66     Возвращает false
71 Объявляет — static const FString NodeName_Scene = TEXT("Scene");
72 Объявляет — FXmlNode* SceneXmlNode = RootNode->FindChildNode(NodeName_Scene);
73 Если (SceneXmlNode)
75   Вызывает SceneNode->InitializeFromSceneXmlNode(*SceneXmlNode)
78 Возвращает true
```

<a id="sym-869652"></a>

## UDMXMVRRootNode::CreateXmlFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRRootNode.cpp, строка 81 · function

```
TSharedPtr<FXmlFile> UDMXMVRRootNode::CreateXmlFile()
```

AST · строки 81–129

```
83 Вызывает checkf(UserDataNode, TEXT("Default Subobject 'UserDataNode' is invalid, this is not expected."))
84 Вызывает checkf(SceneNode, TEXT("Default Subobject 'SceneNode' is invalid, this is not expected."))
87 Объявляет — TArray<UDMXMVRFixtureNode*> FixtureNodes;
88 Вызывает GetFixtureNodes(FixtureNodes)
89 Если (FixtureNodes.IsEmpty())
91   Возвращает nullptr
95 Объявляет — const FString Buffer = "<?xml version=\"1.0\" encoding=\"UTF - 8\" standalone=\"no\" ?>\n<GeneralSceneDescription>\n</GeneralSceneDescription>";
97 Объявляет — TSharedRef<FXmlFile> XmlFile = MakeShared<FXmlFile>();
98 Объявляет — const bool bCreatedNewFile = XmlFile->LoadFile(Buffer, EConstructMethod::ConstructFromBuffer);
100 Объявляет — FXmlNode* RootNode = XmlFile->GetRootNode();
101 Если (!ensureAlwaysMsgf(bCreatedNewFile && RootNode, TEXT("Unexpected failed to create a new MVR General Scene Description in memory. MVR Export failed.")))
103   Возвращает nullptr
105 Вызывает check(RootNode)
108 Объявляет — constexpr TCHAR VerMajorAttributeName[] = TEXT("verMajor");
109 Объявляет — constexpr TCHAR VerMinorAttributeName[] = TEXT("verMinor");
110 Объявляет — TArray<FXmlAttribute> Attributes = { FXmlAttribute(VerMajorAttributeName, FDMXMVRVersion::GetMajorVersionAsString()), FXmlAttribute(VerMinorAttributeName, FDMXMVRVersion::GetMinorVersionAsString()) };
115 Вызывает RootNode->SetAttributes(Attributes)
118 Если (UserDataNode)
120   Вызывает UserDataNode->CreateXmlNodeInParent(*RootNode)
123 Если (SceneNode)
125   Вызывает SceneNode->CreateXmlNodeInParent(*RootNode)
128 Возвращает XmlFile
```

<a id="sym-869653"></a>

## UDMXMVRRootNode::GetFixtureNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRRootNode.cpp, строка 131 · function

```
void UDMXMVRRootNode::GetFixtureNodes(TArray<UDMXMVRFixtureNode * > & OutFixtureNodes) const
```

AST · строки 131–137

```
133 Вызывает checkf(SceneNode, TEXT("Default Subobject 'SceneNode' is invalid, this is not expected."))
134 Объявляет — UDMXMVRLayersNode* LayersNode = SceneNode ? SceneNode->GetLayersNode() : nullptr;
135 Вызывает checkf(LayersNode, TEXT("Cannot Find Layer node in Scene Node."))
136 Вызывает LayersNode->GetFixtureNodes(OutFixtureNodes)
```

<a id="sym-869654"></a>

## UDMXMVRRootNode::GetOrCreateFirstChildListNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRRootNode.cpp, строка 139 · function

```
UDMXMVRChildListNode & UDMXMVRRootNode::GetOrCreateFirstChildListNode()
```

Границы Ctags · строки 139–159

```
141 Вызывает checkf(SceneNode, TEXT("Default Subobject 'SceneNode' is invalid, this is not expected."))
142 Объявляет — UDMXMVRLayersNode* LayersNode = SceneNode ? SceneNode->GetLayersNode() : nullptr;
143 Вызывает checkf(LayersNode, TEXT("Cannot Find Layers node in Scene Node. This is not expected."))
145 Объявляет — UDMXMVRLayerNode* LayerNode = nullptr;
146 Если (LayersNode->GetLayerNodes().IsEmpty())
148   Записывает в LayerNode значение LayersNode->CreateLayer()
150 Иначе
152   Записывает в LayerNode значение LayersNode->GetLayerNodes()[0]
154 Вызывает check(LayerNode)
156 Объявляет — UDMXMVRChildListNode* ChildListNode = LayerNode->GetChildListNode();
157 Вызывает checkf(ChildListNode, TEXT("Cannot Find Child List node in Layer Node. This is not expected."))
158 Возвращает *ChildListNode
```

<a id="sym-869655"></a>

## UDMXMVRRootNode::FindParametricObjectNodeByUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRRootNode.cpp, строка 161 · function

```
TObjectPtr<UDMXMVRParametricObjectNodeBase> * UDMXMVRRootNode::FindParametricObjectNodeByUUID(const FGuid & UUID) const
```

AST · строки 161–169

```
163 Объявляет — UDMXMVRLayersNode* LayersNode = SceneNode ? SceneNode->GetLayersNode() : nullptr;
164 Если (LayersNode)
166   Возвращает LayersNode->FindParametricObjectNodeByUUID(UUID)
168 Возвращает nullptr
```

<a id="sym-869656"></a>

## UDMXMVRRootNode::RemoveParametricObjectNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRRootNode.cpp, строка 171 · function

```
bool UDMXMVRRootNode::RemoveParametricObjectNode(UDMXMVRParametricObjectNodeBase * ParametricObjectNode)
```

AST · строки 171–189

```
173 Вызывает checkf(SceneNode, TEXT("Default Subobject 'SceneNode' is invalid, this is not expected."))
174 Объявляет — UDMXMVRLayersNode* LayersNode = SceneNode ? SceneNode->GetLayersNode() : nullptr;
175 Вызывает checkf(LayersNode, TEXT("Cannot Find Layers node in Scene Node. This is not expected."))
177 Перебор — for (UDMXMVRLayerNode* Layer : LayersNode->GetLayerNodes())
179   Если (UDMXMVRChildListNode* ChildList = Layer->GetChildListNode())
181     Если (ChildList->RemoveParametricObject(ParametricObjectNode))
183       Возвращает true
188 Возвращает false
```

<a id="sym-869657"></a>

## UDMXMVRSceneNode::UDMXMVRSceneNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRSceneNode.cpp, строка 10 · function

```
UDMXMVRSceneNode::UDMXMVRSceneNode()
```

AST · строки 10–13

```
12 Записывает в LayersNode значение CreateDefaultSubobject<UDMXMVRLayersNode>("LayersNode")
```

<a id="sym-869658"></a>

## UDMXMVRSceneNode::InitializeFromSceneXmlNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRSceneNode.cpp, строка 15 · function

```
void UDMXMVRSceneNode::InitializeFromSceneXmlNode(const FXmlNode & SceneXmlNode)
```

AST · строки 15–27

```
17 Вызывает checkf(LayersNode, TEXT("Default Subobject 'LayersNode' is invalid, this is not expected."))
18 Вызывает checkf(SceneXmlNode.GetTag() == TEXT("scene"), TEXT("Trying to initialize a Scene Node from Xml Node, but the Node's Tag is '%s' instead of 'Scene'."), *SceneXmlNode.GetTag())
21 Объявляет — static const FString LayersTag = TEXT("Layers");
22 Объявляет — const FXmlNode* LayersXmlNode = SceneXmlNode.FindChildNode(LayersTag);
23 Если (LayersXmlNode)
25   Вызывает LayersNode->InitializeFromLayersXmlNode(*LayersXmlNode)
```

<a id="sym-869659"></a>

## UDMXMVRSceneNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRSceneNode.cpp, строка 29 · function

```
void UDMXMVRSceneNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

AST · строки 29–44

```
31 Вызывает checkf(LayersNode, TEXT("Default Subobject 'LayersNode' is invalid, this is not expected."))
32 Вызывает checkf(ParentNode.GetTag() == TEXT("generalscenedescription"), TEXT("The Scene Node has to be created in a General Scene Description node, but parent node is %s."), *ParentNode.GetTag())
34 Объявляет — constexpr TCHAR Tag[] = TEXT("Scene");
35 Объявляет — constexpr TCHAR Content[] = TEXT("Content");
36 Вызывает ParentNode.AppendChildNode(Tag, Content)
37 Объявляет — FXmlNode* SceneXmlNode = ParentNode.GetChildrenNodes().Last();
38 Вызывает check(SceneXmlNode)
40 Если (LayersNode)
42   Вызывает LayersNode->CreateXmlNodeInParent(*SceneXmlNode)
```

<a id="sym-869660"></a>

## UDMXMVRUnrealEngineDataNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRUnrealEngineDataNode.cpp, строка 9 · function

```
void UDMXMVRUnrealEngineDataNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

AST · строки 9–37

```
11 Вызывает checkf(ParentNode.GetTag() == TEXT("userdata"), TEXT("The Data Node has to be created in a General Scene Description node, but parent node is %s."), *ParentNode.GetTag())
13 Объявляет — constexpr TCHAR Tag[] = TEXT("Data");
14 Вызывает ParentNode.AppendChildNode(Tag)
15 Объявляет — FXmlNode* DataXmlNode = ParentNode.GetChildrenNodes().Last();
16 Вызывает check(DataXmlNode)
18 Объявляет — constexpr TCHAR ProviderAttributeName[] = TEXT("provider");
19 Объявляет — constexpr TCHAR VerAttributeName[] = TEXT("ver");
20 Объявляет — const FString VersionString = FString::FromInt(FEngineVersion::Current().GetMajor()) + TEXT(".") + FString::FromInt(FEngineVersion::Current().GetMinor()) + TEXT(".") + FString::FromInt(FEngineVersion::Current().GetChangelist());
27 Объявляет — const TArray<FXmlAttribute> Attributes = { FXmlAttribute(ProviderAttributeName, ProviderNameUnrealEngine), FXmlAttribute(VerAttributeName, VersionString) };
32 Вызывает DataXmlNode->SetAttributes(Attributes)
35 Объявляет — constexpr TCHAR ChildTag_Date[] = TEXT("CreationDate");
36 Вызывает DataXmlNode->AppendChildNode(ChildTag_Date, FDateTime::Now().ToString())
```

<a id="sym-869661"></a>

## UDMXMVRUserDataNode::UDMXMVRUserDataNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRUserDataNode.cpp, строка 10 · function

```
UDMXMVRUserDataNode::UDMXMVRUserDataNode()
```

AST · строки 10–13

```
12 Записывает в UnrealEngineDataNode значение CreateDefaultSubobject<UDMXMVRUnrealEngineDataNode>("UnrealEngineDataNode")
```

<a id="sym-869662"></a>

## UDMXMVRUserDataNode::CreateXmlNodeInParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/MVR/Types/DMXMVRUserDataNode.cpp, строка 15 · function

```
void UDMXMVRUserDataNode::CreateXmlNodeInParent(FXmlNode & ParentNode) const
```

AST · строки 15–26

```
17 Вызывает checkf(UnrealEngineDataNode, TEXT("Default Subobject 'UnrealEngineDataNode' is invalid, this is not expected."))
18 Вызывает checkf(ParentNode.GetTag() == TEXT("generalscenedescription"), TEXT("The User Data Node has to be created in the General Scene Description node, but parent node is %s."), *ParentNode.GetTag())
20 Объявляет — constexpr TCHAR Tag[] = TEXT("UserData");
21 Вызывает ParentNode.AppendChildNode(Tag)
22 Объявляет — FXmlNode* UserDataXmlNode = ParentNode.GetChildrenNodes().Last();
23 Вызывает check(UserDataXmlNode)
25 Вызывает UnrealEngineDataNode->CreateXmlNodeInParent(*UserDataXmlNode)
```

<a id="sym-869663"></a>

## UDMXModulator_CMYtoRGB::UDMXModulator_CMYtoRGB

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_CMYtoRGB.cpp, строка 6 · function

```
UDMXModulator_CMYtoRGB::UDMXModulator_CMYtoRGB()
```

AST · строки 6–11

```
8 Вызывает AttributeCyanToRed.SetFromName("Cyan")
9 Вызывает AttributeMagentaToGreen.SetFromName("Magenta")
10 Вызывает AttributeYellowToBlue.SetFromName("Yellow")
```

<a id="sym-869664"></a>

## UDMXModulator_CMYtoRGB::Modulate_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_CMYtoRGB.cpp, строка 13 · function

```
void UDMXModulator_CMYtoRGB::Modulate_Implementation(UDMXEntityFixturePatch * FixturePatch,const TMap<FDMXAttributeName,float> & InNormalizedAttributeValues,TMap<FDMXAttributeName,float> & OutNormalizedAttributeValues)
```

AST · строки 13–26

```
16 Записывает в OutNormalizedAttributeValues значение InNormalizedAttributeValues
17 Перебор — for (TTuple<FDMXAttributeName, float>& NormalizedAttributeValue : OutNormalizedAttributeValues)
19   Если (NormalizedAttributeValue.Key.Name == AttributeCyanToRed || NormalizedAttributeValue.Key.Name == AttributeMagentaToGreen || NormalizedAttributeValue.Key.Name == AttributeYellowToBlue)
23     Записывает в NormalizedAttributeValue.Value значение FMath::Abs(NormalizedAttributeValue.Value - 1.f)
```

<a id="sym-869665"></a>

## UDMXModulator_CMYtoRGB::ModulateMatrix_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_CMYtoRGB.cpp, строка 28 · function

```
void UDMXModulator_CMYtoRGB::ModulateMatrix_Implementation(UDMXEntityFixturePatch * FixturePatch,const TArray<FDMXNormalizedAttributeValueMap> & InNormalizedMatrixAttributeValues,TArray<FDMXNormalizedAttributeValueMap> & OutNormalizedMatrixAttributeValues)
```

AST · строки 28–45

```
31 Записывает в OutNormalizedMatrixAttributeValues значение InNormalizedMatrixAttributeValues
31 Операция — ;
33 Перебор — for (FDMXNormalizedAttributeValueMap& NormalizedAttributeValueMap : OutNormalizedMatrixAttributeValues)
35   Перебор — for (TTuple<FDMXAttributeName, float>& AttributeNameNormalizedValuePair : NormalizedAttributeValueMap.Map)
37     Если (AttributeNameNormalizedValuePair.Key.Name == AttributeCyanToRed || AttributeNameNormalizedValuePair.Key.Name == AttributeMagentaToGreen || AttributeNameNormalizedValuePair.Key.Name == AttributeYellowToBlue)
41       Записывает в AttributeNameNormalizedValuePair.Value значение FMath::Abs(AttributeNameNormalizedValuePair.Value - 1.f)
```

<a id="sym-869666"></a>

## UDMXModulator_CMYtoRGB::UDMXModulator_CMYtoRGB

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_CMYtoRGB.h, строка 18 · prototype

```
UDMXModulator_CMYtoRGB::UDMXModulator_CMYtoRGB()
```

[Разбор связанной реализации](symbols-0870.md#sym-869663)

<a id="sym-869667"></a>

## UDMXModulator_CMYtoRGB::Modulate_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_CMYtoRGB.h, строка 21 · prototype

```
void UDMXModulator_CMYtoRGB::Modulate_Implementation(UDMXEntityFixturePatch * FixturePatch,const TMap<FDMXAttributeName,float> & InNormalizedAttributeValues,TMap<FDMXAttributeName,float> & OutNormalizedAttributeValues)
```

[Разбор связанной реализации](symbols-0870.md#sym-869664)

Комментарий исходника

```
RGB to CMY implementation
```

<a id="sym-869668"></a>

## UDMXModulator_CMYtoRGB::ModulateMatrix_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_CMYtoRGB.h, строка 24 · prototype

```
void UDMXModulator_CMYtoRGB::ModulateMatrix_Implementation(UDMXEntityFixturePatch * FixturePatch,const TArray<FDMXNormalizedAttributeValueMap> & InNormalizedMatrixAttributeValues,TArray<FDMXNormalizedAttributeValueMap> & OutNormalizedMatrixAttributeValues)
```

[Разбор связанной реализации](symbols-0870.md#sym-869665)

Комментарий исходника

```
Matrix RGB to CMY implementation
```

<a id="sym-869669"></a>

## UDMXModulator_ExtraAttributes::UDMXModulator_ExtraAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_ExtraAttributes.cpp, строка 6 · function

```
UDMXModulator_ExtraAttributes::UDMXModulator_ExtraAttributes()
```

AST · строки 6–11

```
8 Объявляет — FDMXAttributeName Dimmer;
9 Вызывает Dimmer.SetFromName("Dimmer")
10 Вызывает ExtraAttributeNameToNormalizedValueMap.Add(Dimmer, 1.f)
```

<a id="sym-869670"></a>

## UDMXModulator_ExtraAttributes::Modulate_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_ExtraAttributes.cpp, строка 13 · function

```
void UDMXModulator_ExtraAttributes::Modulate_Implementation(UDMXEntityFixturePatch * FixturePatch,const TMap<FDMXAttributeName,float> & InNormalizedAttributeValues,TMap<FDMXAttributeName,float> & OutNormalizedAttributeValues)
```

AST · строки 13–21

```
15 Записывает в OutNormalizedAttributeValues значение InNormalizedAttributeValues
17 Перебор — for (const TTuple<FDMXAttributeName, float>& ExtraAttributeNormalizedValuePair : ExtraAttributeNameToNormalizedValueMap)
19   Вызывает OutNormalizedAttributeValues.Add(ExtraAttributeNormalizedValuePair.Key, ExtraAttributeNormalizedValuePair.Value)
```

<a id="sym-869671"></a>

## UDMXModulator_ExtraAttributes::UDMXModulator_ExtraAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_ExtraAttributes.h, строка 19 · prototype

```
UDMXModulator_ExtraAttributes::UDMXModulator_ExtraAttributes()
```

[Разбор связанной реализации](symbols-0870.md#sym-869669)

<a id="sym-869672"></a>

## UDMXModulator_ExtraAttributes::Modulate_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_ExtraAttributes.h, строка 22 · prototype

```
void UDMXModulator_ExtraAttributes::Modulate_Implementation(UDMXEntityFixturePatch * FixturePatch,const TMap<FDMXAttributeName,float> & InNormalizedAttributeValues,TMap<FDMXAttributeName,float> & OutNormalizedAttributeValues)
```

[Разбор связанной реализации](symbols-0870.md#sym-869670)

Комментарий исходника

```
Attribute value override implementation
```

<a id="sym-869673"></a>

## UDMXModulator_ExtraCellAttributes::UDMXModulator_ExtraCellAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_ExtraCellAttributes.cpp, строка 6 · function

```
UDMXModulator_ExtraCellAttributes::UDMXModulator_ExtraCellAttributes()
```

AST · строки 6–7

```
7 Пустое тело функции.
```

<a id="sym-869674"></a>

## UDMXModulator_ExtraCellAttributes::ModulateMatrix_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_ExtraCellAttributes.cpp, строка 9 · function

```
void UDMXModulator_ExtraCellAttributes::ModulateMatrix_Implementation(UDMXEntityFixturePatch * FixturePatch,const TArray<FDMXNormalizedAttributeValueMap> & InNormalizedMatrixAttributeValues,TArray<FDMXNormalizedAttributeValueMap> & OutNormalizedMatrixAttributeValues)
```

AST · строки 9–20

```
11 Записывает в OutNormalizedMatrixAttributeValues значение InNormalizedMatrixAttributeValues
11 Операция — ;
13 Перебор — for (FDMXNormalizedAttributeValueMap& NormalizedAttributeValueMap : OutNormalizedMatrixAttributeValues)
15   Перебор — for (const TTuple<FDMXAttributeName, float>& ExtraAttributeNormalizedValuePair : ExtraAttributeNameToNormalizedValueMap)
17     Вызывает NormalizedAttributeValueMap.Map.Add(ExtraAttributeNormalizedValuePair.Key, ExtraAttributeNormalizedValuePair.Value)
```

<a id="sym-869675"></a>

## UDMXModulator_ExtraCellAttributes::UDMXModulator_ExtraCellAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_ExtraCellAttributes.h, строка 19 · prototype

```
UDMXModulator_ExtraCellAttributes::UDMXModulator_ExtraCellAttributes()
```

[Разбор связанной реализации](symbols-0870.md#sym-869673)

<a id="sym-869676"></a>

## UDMXModulator_ExtraCellAttributes::ModulateMatrix_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_ExtraCellAttributes.h, строка 22 · prototype

```
void UDMXModulator_ExtraCellAttributes::ModulateMatrix_Implementation(UDMXEntityFixturePatch * FixturePatch,const TArray<FDMXNormalizedAttributeValueMap> & InNormalizedMatrixAttributeValues,TArray<FDMXNormalizedAttributeValueMap> & OutNormalizedMatrixAttributeValues)
```

[Разбор связанной реализации](symbols-0870.md#sym-869674)

Комментарий исходника

```
Matrix Attribute value override implementation
```

<a id="sym-869677"></a>

## UDMXModulator_RGBtoCMY::UDMXModulator_RGBtoCMY

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_RGBtoCMY.cpp, строка 6 · function

```
UDMXModulator_RGBtoCMY::UDMXModulator_RGBtoCMY()
```

AST · строки 6–11

```
8 Вызывает AttributeRedToCyan.SetFromName("Red")
9 Вызывает AttributeGreenToMagenta.SetFromName("Green")
10 Вызывает AttributeBlueToYellow.SetFromName("Blue")
```

<a id="sym-869678"></a>

## UDMXModulator_RGBtoCMY::Modulate_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_RGBtoCMY.cpp, строка 13 · function

```
void UDMXModulator_RGBtoCMY::Modulate_Implementation(UDMXEntityFixturePatch * FixturePatch,const TMap<FDMXAttributeName,float> & InNormalizedAttributeValues,TMap<FDMXAttributeName,float> & OutNormalizedAttributeValues)
```

AST · строки 13–26

```
16 Записывает в OutNormalizedAttributeValues значение InNormalizedAttributeValues
17 Перебор — for (TTuple<FDMXAttributeName, float>& NormalizedAttributeValue : OutNormalizedAttributeValues)
19   Если (NormalizedAttributeValue.Key.Name == AttributeRedToCyan || NormalizedAttributeValue.Key.Name == AttributeGreenToMagenta || NormalizedAttributeValue.Key.Name == AttributeBlueToYellow)
23     Записывает в NormalizedAttributeValue.Value значение FMath::Abs(NormalizedAttributeValue.Value - 1.f)
```

<a id="sym-869679"></a>

## UDMXModulator_RGBtoCMY::ModulateMatrix_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_RGBtoCMY.cpp, строка 28 · function

```
void UDMXModulator_RGBtoCMY::ModulateMatrix_Implementation(UDMXEntityFixturePatch * FixturePatch,const TArray<FDMXNormalizedAttributeValueMap> & InNormalizedMatrixAttributeValues,TArray<FDMXNormalizedAttributeValueMap> & OutNormalizedMatrixAttributeValues)
```

AST · строки 28–45

```
31 Записывает в OutNormalizedMatrixAttributeValues значение InNormalizedMatrixAttributeValues
31 Операция — ;
33 Перебор — for (FDMXNormalizedAttributeValueMap& NormalizedAttributeValueMap : OutNormalizedMatrixAttributeValues)
35   Перебор — for (TTuple<FDMXAttributeName, float>& AttributeNameNormalizedValuePair : NormalizedAttributeValueMap.Map)
37     Если (AttributeNameNormalizedValuePair.Key.Name == AttributeRedToCyan || AttributeNameNormalizedValuePair.Key.Name == AttributeGreenToMagenta || AttributeNameNormalizedValuePair.Key.Name == AttributeBlueToYellow)
41       Записывает в AttributeNameNormalizedValuePair.Value значение FMath::Abs(AttributeNameNormalizedValuePair.Value - 1.f)
```

<a id="sym-869680"></a>

## UDMXModulator_RGBtoCMY::UDMXModulator_RGBtoCMY

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_RGBtoCMY.h, строка 19 · prototype

```
UDMXModulator_RGBtoCMY::UDMXModulator_RGBtoCMY()
```

[Разбор связанной реализации](symbols-0870.md#sym-869677)

<a id="sym-869681"></a>

## UDMXModulator_RGBtoCMY::Modulate_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_RGBtoCMY.h, строка 22 · prototype

```
void UDMXModulator_RGBtoCMY::Modulate_Implementation(UDMXEntityFixturePatch * FixturePatch,const TMap<FDMXAttributeName,float> & InNormalizedAttributeValues,TMap<FDMXAttributeName,float> & OutNormalizedAttributeValues)
```

[Разбор связанной реализации](symbols-0870.md#sym-869678)

Комментарий исходника

```
RGB to CMY implementation
```

<a id="sym-869682"></a>

## UDMXModulator_RGBtoCMY::ModulateMatrix_Implementation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Modulators/DMXModulator_RGBtoCMY.h, строка 25 · prototype

```
void UDMXModulator_RGBtoCMY::ModulateMatrix_Implementation(UDMXEntityFixturePatch * FixturePatch,const TArray<FDMXNormalizedAttributeValueMap> & InNormalizedMatrixAttributeValues,TArray<FDMXNormalizedAttributeValueMap> & OutNormalizedMatrixAttributeValues)
```

[Разбор связанной реализации](symbols-0870.md#sym-869679)

Комментарий исходника

```
Matrix RGB to CMY implementation
```

<a id="sym-869683"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(MovieSceneDMXLibrarySectionLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-869684"></a>

## FDMXFixturePatchChannel::SetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 26 · function

```
void FDMXFixturePatchChannel::SetFixturePatch(UDMXEntityFixturePatch * InPatch)
```

AST · строки 26–36

```
28 Если (InPatch != nullptr && InPatch->IsValidLowLevelFast())
30   Записывает в DMXLibrary значение InPatch->GetParentLibrary()
31   Записывает в ActiveMode значение InPatch->GetActiveModeIndex()
34 Вызывает Reference.SetEntity(InPatch)
35 Вызывает UpdateNumberOfChannels()
```

<a id="sym-869685"></a>

## FDMXFixturePatchChannel::UpdateNumberOfChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 38 · function

```
void FDMXFixturePatchChannel::UpdateNumberOfChannels(bool bResetDefaultValues)
```

AST · строки 38–143

```
42 Объявляет — UDMXEntityFixturePatch* Patch = Reference.GetFixturePatch();
43 Объявляет — UDMXEntityFixtureType* FixtureType = Patch ? Patch->GetFixtureType() : nullptr;
44 Если (!Patch || !FixtureType || !FixtureType->Modes.IsValidIndex(ActiveMode))
48   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Cannot find patch for Sequence. Likely it was removed from its DMX Library. Corresponding DMX Channel are not created.")
50   Если (!FixtureType)
52     Вызывает UE_LOGF(LogDMXRuntime, Warning, "Sequence has no valid Parent Fixture Type set. Corresponding DMX Channel removed from Sequencer.")
54   Иначе
54     Если (!FixtureType->Modes.IsValidIndex(ActiveMode))
56       Вызывает UE_LOGF(LogDMXRuntime, Warning, "Recorded referenced Mode no longer exists in Sequence. Channel Removed from Sequencer.")
59   Вызывает FunctionChannels.Empty()
60   Записывает в ActiveMode значение INDEX_NONE
61   Завершает вызов без значения
64 Объявляет — const FDMXFixtureMode& Mode = FixtureType->Modes[ActiveMode];
65 Если (Patch->GetActiveModeIndex() != ActiveMode)
67   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Active Mode of '%ls' changed. Its channel in Sequencer uses recorded Mode.", *FixtureType->Name)
68   Вызывает UE_LOGF(LogDMXRuntime, Warning, "Only channels with matching attribute will be displayed and played, potentially resulting in empty channels.")
71 Объявляет — const int32 PatchChannelOffset = Patch->GetStartingChannel() - 1;
73 Объявляет — int32 IdxFunctionChannel = 0;
74 Перебор — for (const FDMXFixtureFunction& Function : Mode.Functions)
78   Если (Function.GetLastChannel() <= Patch->GetChannelSpan() && !Function.Attribute.Name.IsNone())
81     Объявляет — bool bNewChannel = false;
82     Если (!FunctionChannels.IsValidIndex(IdxFunctionChannel))
84       Вызывает FunctionChannels.Add(FDMXFixtureFunctionChannel())
85       Записывает в bNewChannel значение true
88     Записывает в FunctionChannels[IdxFunctionChannel].AttributeName значение Function.Attribute.Name
90     Если (bResetDefaultValues || bNewChannel)
92       Объявляет — const int64& FunctionDefaultValue = Function.DefaultValue;
93       Записывает в FunctionChannels[IdxFunctionChannel].DefaultValue значение (int32)FunctionDefaultValue
94       Вызывает FunctionChannels[IdxFunctionChannel].Channel.Reset()
95       Вызывает FunctionChannels[IdxFunctionChannel].Channel.SetDefault((float)FunctionDefaultValue)
98     Операция — ++IdxFunctionChannel
102 Если (Mode.bFixtureMatrixEnabled)
104   Объявляет — int32 NumXCells = Mode.FixtureMatrixConfig.XCells;
105   Объявляет — int32 NumYCells = Mode.FixtureMatrixConfig.YCells;
107   Цикл — for (int32 IdxCellY = 0; IdxCellY < NumYCells; IdxCellY++)
109     Цикл — for (int32 IdxCellX = 0; IdxCellX < NumXCells; IdxCellX++)
111       Объявляет — FIntPoint CellCoordinates = FIntPoint(IdxCellX, IdxCellY);
113       Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : Mode.FixtureMatrixConfig.CellAttributes)
115         Объявляет — bool bNewChannel = false;
116         Если (!FunctionChannels.IsValidIndex(IdxFunctionChannel))
118           Вызывает FunctionChannels.Add(FDMXFixtureFunctionChannel())
119           Записывает в bNewChannel значение true
122         Записывает в FunctionChannels[IdxFunctionChannel].AttributeName значение CellAttribute.Attribute.Name
123         Записывает в FunctionChannels[IdxFunctionChannel].CellCoordinate значение CellCoordinates
125         Если (bResetDefaultValues || bNewChannel)
127           Объявляет — const int64& FunctionDefaultValue = CellAttribute.DefaultValue;
128           Записывает в FunctionChannels[IdxFunctionChannel].DefaultValue значение (int32)FunctionDefaultValue
129           Вызывает FunctionChannels[IdxFunctionChannel].Channel.Reset()
130           Вызывает FunctionChannels[IdxFunctionChannel].Channel.SetDefault((float)FunctionDefaultValue)
133         Операция — ++IdxFunctionChannel
139 Если (FunctionChannels.Num() > IdxFunctionChannel + 1)
141   Вызывает FunctionChannels.SetNum(IdxFunctionChannel + 1)
```

<a id="sym-869686"></a>

## FDMXCachedFunctionChannelInfo::FDMXCachedFunctionChannelInfo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 145 · function

```
FDMXCachedFunctionChannelInfo::FDMXCachedFunctionChannelInfo(const TArray<FDMXFixturePatchChannel> & FixturePatchChannels,int32 InPatchChannelIndex,int32 InFunctionChannelIndex)
```

AST · строки 145–251

```
146 Инициализирует — : bNeedsInitialization(false) , bNeedsEvaluation(false) , PatchChannelIndex(InPatchChannelIndex) , FunctionChannelIndex(InFunctionChannelIndex) , AttributeName(NAME_None) , UniverseID(-1) , StartingChannel(-1) , SignalFormat(EDMXFixtureSignalFormat::E8Bit) , bLSBMode(false)
156 Вызывает check(FixturePatchChannels.IsValidIndex(PatchChannelIndex))
157 Объявляет — const FDMXFixturePatchChannel& FixturePatchChannel = FixturePatchChannels[PatchChannelIndex];
159 Вызывает check(FixturePatchChannel.FunctionChannels.IsValidIndex(FunctionChannelIndex))
160 Объявляет — const FDMXFixtureFunctionChannel& FunctionChannel = FixturePatchChannel.FunctionChannels[FunctionChannelIndex];
163 Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchChannel.Reference.GetFixturePatch();
164 Если (!FixturePatch || !FixturePatch->IsValidLowLevelFast())
166   Вызывает UE_LOGF(MovieSceneDMXLibrarySectionLog, Error, "%s: A Fixture Patch is null.", __FUNCTION__)
167   Завершает вызов без значения
171 Если (!FunctionChannel.bEnabled)
173   Завершает вызов без значения
177 Объявляет — const UDMXEntityFixtureType* FixtureType = FixturePatch->GetFixtureType();
178 Если (!FixtureType || !FixtureType->IsValidLowLevelFast())
180   Вызывает UE_LOGF(MovieSceneDMXLibrarySectionLog, Error, "%s: Patch %ls has invalid Fixture Type template.", __FUNCTION__, *FixturePatch->GetDisplayName())
181   Завершает вызов без значения
184 Если (FixturePatchChannel.ActiveMode >= FixtureType->Modes.Num())
186   Вызывает UE_LOGF(MovieSceneDMXLibrarySectionLog, Error, "%s: Patch track %ls ActiveMode is invalid.", __FUNCTION__, *FixturePatch->GetDisplayName())
187   Завершает вызов без значения
190 Объявляет — const FDMXFixtureMode& Mode = FixtureType->Modes[FixturePatchChannel.ActiveMode];
193 Если (FunctionChannel.IsCellFunction())
195   Объявляет — const FDMXFixtureMatrix& MatrixConfig = Mode.FixtureMatrixConfig;
196   Объявляет — const TArray<FDMXFixtureCellAttribute>& CellAttributes = MatrixConfig.CellAttributes;
198   Объявляет — TMap<FName, int32> AttributeNameChannelMap;
199   Вызывает GetMatrixCellChannelsAbsoluteNoSorting(FixturePatch, FunctionChannel.CellCoordinate, AttributeNameChannelMap)
201   Объявляет — const FDMXFixtureCellAttribute* CellAttributePtr = CellAttributes.FindByPredicate([&FunctionChannel](const FDMXFixtureCellAttribute& CellAttribute) { return CellAttribute.Attribute == FunctionChannel.AttributeName; });
205   Объявляет — const bool bMissingFunction = !AttributeNameChannelMap.Contains(FunctionChannel.AttributeName) || !CellAttributePtr;
206   Если (!CellAttributePtr || bMissingFunction)
208     Вызывает UE_LOGF(MovieSceneDMXLibrarySectionLog, Warning, "%s: Function with attribute %ls from %ls doesn't have a counterpart Fixture Function.", __FUNCTION__, *FunctionChannel.AttributeName.ToString(), *FixturePatch->GetDisplayName())
209     Вызывает UE_LOGF(MovieSceneDMXLibrarySectionLog, Warning, "%s: Further attributes may be missing. Warnings ommited to avoid overflowing the log.", __FUNCTION__)
211     Завершает вызов без значения
214   Объявляет — const FDMXFixtureCellAttribute& CellAttribute = *CellAttributePtr;
216   Записывает в AttributeName значение CellAttribute.Attribute.Name
217   Записывает в StartingChannel значение AttributeNameChannelMap[FunctionChannel.AttributeName]
218   Записывает в SignalFormat значение CellAttribute.DataType
219   Записывает в bLSBMode значение CellAttribute.bUseLSBMode
221 Иначе
223   Объявляет — const TArray<FDMXFixtureFunction>& Functions = Mode.Functions;
225   Объявляет — const FDMXFixtureFunction* FunctionPtr = Functions.FindByPredicate([&FunctionChannel](const FDMXFixtureFunction& TestedFunction) { return TestedFunction.Attribute == FunctionChannel.AttributeName; });
229   Если (!FunctionPtr)
231     Вызывает UE_LOGF(MovieSceneDMXLibrarySectionLog, Warning, "%s: Function with attribute %ls from %ls doesn't have a counterpart Fixture Function.", __FUNCTION__, *FunctionChannel.AttributeName.ToString(), *FixturePatch->GetDisplayName())
233     Завершает вызов без значения
236   Объявляет — const FDMXFixtureFunction& Function = *FunctionPtr;
238   Записывает в AttributeName значение Function.Attribute.Name
240   Объявляет — const int32 PatchChannelOffset = FixturePatch->GetStartingChannel() - 1;
241   Записывает в StartingChannel значение Function.Channel + PatchChannelOffset
242   Записывает в SignalFormat значение Function.DataType
243   Записывает в bLSBMode значение Function.bUseLSBMode
246 Записывает в UniverseID значение FixturePatch->GetUniverseID()
249 Записывает в bNeedsInitialization значение FunctionChannel.Channel.GetNumKeys() > 0
250 Записывает в bNeedsEvaluation значение FunctionChannel.Channel.GetNumKeys() > 1
```

<a id="sym-869687"></a>

## FDMXCachedFunctionChannelInfo::FDMXCachedFunctionChannelInfo::__anond573676b0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 201 · function

```
FDMXCachedFunctionChannelInfo::FDMXCachedFunctionChannelInfo::__anond573676b0102(const FDMXFixtureCellAttribute& CellAttribute)
```

Лямбда AST · строки 201–203

```
201 Захват лямбды — [&FunctionChannel]
202 Возвращает CellAttribute.Attribute == FunctionChannel.AttributeName
```

<a id="sym-869688"></a>

## FDMXCachedFunctionChannelInfo::FDMXCachedFunctionChannelInfo::__anond573676b0202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 225 · function

```
FDMXCachedFunctionChannelInfo::FDMXCachedFunctionChannelInfo::__anond573676b0202(const FDMXFixtureFunction& TestedFunction)
```

Лямбда AST · строки 225–227

```
225 Захват лямбды — [&FunctionChannel]
226 Возвращает TestedFunction.Attribute == FunctionChannel.AttributeName
```

<a id="sym-869689"></a>

## FDMXCachedFunctionChannelInfo::TryGetFunctionChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 253 · function

```
const FDMXFixtureFunctionChannel * FDMXCachedFunctionChannelInfo::TryGetFunctionChannel(const TArray<FDMXFixturePatchChannel> & FixturePatchChannels) const
```

AST · строки 253–271

```
255 Если (FixturePatchChannels.IsValidIndex(PatchChannelIndex))
257   Объявляет — const FDMXFixturePatchChannel& FixturePatchChannel = FixturePatchChannels[PatchChannelIndex];
259   Если (FixturePatchChannel.FunctionChannels.IsValidIndex(FunctionChannelIndex))
261     Объявляет — const FDMXFixtureFunctionChannel& FunctionChannel = FixturePatchChannel.FunctionChannels[FunctionChannelIndex];
263     Если (FunctionChannel.AttributeName == AttributeName)
265       Возвращает &FunctionChannel
270 Возвращает nullptr
```

<a id="sym-869690"></a>

## FDMXCachedFunctionChannelInfo::GetMatrixCellChannelsAbsoluteNoSorting

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 273 · function

```
void FDMXCachedFunctionChannelInfo::GetMatrixCellChannelsAbsoluteNoSorting(UDMXEntityFixturePatch * FixturePatch,const FIntPoint & CellCoordinate,TMap<FName,int32> & OutAttributeToAbsoluteChannelMap) const
```

AST · строки 273–306

```
275 Объявляет — UDMXEntityFixtureType* FixtureType = FixturePatch ? FixturePatch->GetFixtureType() : nullptr;
276 Объявляет — const FDMXFixtureMode* FixtureModePtr = FixturePatch ? FixturePatch->GetActiveMode() : nullptr;
277 Если (FixturePatch && FixtureType && FixtureModePtr && FixtureModePtr->bFixtureMatrixEnabled)
279   Объявляет — const FDMXFixtureMatrix& FixtureMatrix = FixtureModePtr->FixtureMatrixConfig;
281   Объявляет — TMap<const FDMXFixtureCellAttribute*, int32> AttributeToRelativeChannelOffsetMap;
282   Объявляет — int32 CellDataSize = 0;
283   Объявляет — int32 AttributeChannelOffset = 0;
284   Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : FixtureMatrix.CellAttributes)
286     Вызывает AttributeToRelativeChannelOffsetMap.Add(&CellAttribute, AttributeChannelOffset)
287     Объявляет — const int32 AttributeSize = FDMXConversions::GetSizeOfSignalFormat(CellAttribute.DataType);
289     Обновляет CellDataSize операцией += с AttributeSize
290     Обновляет AttributeChannelOffset операцией += с FDMXConversions::GetSizeOfSignalFormat(CellAttribute.DataType)
293   Объявляет — const int32 FixtureMatrixAbsoluteStartingChannel = FixturePatch->GetStartingChannel() + FixtureMatrix.FirstCellChannel - 1;
294   Объявляет — const int32 CellChannelOffset = (CellCoordinate.Y * FixtureMatrix.XCells + CellCoordinate.X) * CellDataSize;
295   Объявляет — const int32 AbsoluteCellStartingChannel = FixtureMatrixAbsoluteStartingChannel + CellChannelOffset;
297   Перебор — for (const TTuple<const FDMXFixtureCellAttribute*, int32>& AttributeToRelativeChannelOffsetKvp : AttributeToRelativeChannelOffsetMap)
299     Объявляет — const FName FunctionAttributeName = AttributeToRelativeChannelOffsetKvp.Key->Attribute.Name;
300     Объявляет — const int32 AbsoluteChannel = AbsoluteCellStartingChannel + AttributeToRelativeChannelOffsetKvp.Value;
302     Вызывает check(AbsoluteChannel > 0 && AbsoluteChannel <= DMX_UNIVERSE_SIZE)
303     Вызывает OutAttributeToAbsoluteChannelMap.Add(FunctionAttributeName, AbsoluteChannel)
```

<a id="sym-869691"></a>

## UMovieSceneDMXLibrarySection::UMovieSceneDMXLibrarySection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 308 · function

```
UMovieSceneDMXLibrarySection::UMovieSceneDMXLibrarySection()
```

AST · строки 308–319

```
309 Инициализирует — : bUseNormalizedValues(true) , bIsRecording(false) , bNeedsSendChannelsToInitialize(true)
313 Записывает в BlendType значение EMovieSceneBlendType::Absolute
315 Если (!HasAnyFlags(RF_ClassDefaultObject))
317   Вызывает FDMXPortManager::Get().OnPortsChanged.AddUObject(this, &UMovieSceneDMXLibrarySection::RebuildPlaybackCache)
```

<a id="sym-869692"></a>

## UMovieSceneDMXLibrarySection::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 321 · function

```
void UMovieSceneDMXLibrarySection::Serialize(FArchive & Ar)
```

AST · строки 321–360

```
323 Вызывает Super::Serialize(Ar)
325 Вызывает Ar.UsingCustomVersion(FDMXRuntimeMainStreamObjectVersion::GUID)
326 Если (Ar.IsLoading())
328   Если (Ar.CustomVer(FDMXRuntimeMainStreamObjectVersion::GUID) < FDMXRuntimeMainStreamObjectVersion::DefaultToNormalizedValuesInDMXLibrarySection)
331     Записывает в bUseNormalizedValues значение false
334   Если (Ar.CustomVer(FDMXRuntimeMainStreamObjectVersion::GUID) < FDMXRuntimeMainStreamObjectVersion::ReplaceWeakWithStrongFixturePatchReferncesInLibrarySection)
338     Перебор — for (FDMXFixturePatchChannel& Channel : FixturePatchChannels)
340       Если (UDMXEntityFixturePatch* FixturePatch = Channel.Reference.GetFixturePatch())
342         Записывает в Channel.DMXLibrary значение FixturePatch->GetParentLibrary()
344       Иначе
346         Объявляет — static const bool bIssueLogged = false;
347         Если (!bIssueLogged)
349           Вызывает UE_LOGF(LogDMXRuntime, Error, "Found Fixture Patch being used in a dynamically created 4.26 DMX Sequence, e.g. a level sequence player in a blueprint. This caused a issues in 4.26, the sequence would not play.")
350           Вызывает UE_LOGF(LogDMXRuntime, Error, "To restore functionality, please follow these steps:")
351           Вызывает UE_LOGF(LogDMXRuntime, Error, "1. Remove the blueprint that uses the sequence player from the level and save the level.")
352           Вызывает UE_LOGF(LogDMXRuntime, Error, "2. Restart the engine: This message should no longer appear and dmx tracks should show in the sequence. Resave your sequence.")
353           Вызывает UE_LOGF(LogDMXRuntime, Error, "3. Restart the engine again. Now add the blueprint back to the level, save the level.")
354           Вызывает UE_LOGF(LogDMXRuntime, Error, "From hereon the sequence should play fine. These steps will not be required with newly recorded sequences from 4.27 on. Appologies for the inconveniences.")
```

<a id="sym-869693"></a>

## UMovieSceneDMXLibrarySection::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 362 · function

```
void UMovieSceneDMXLibrarySection::PostLoad()
```

AST · строки 362–367

```
364 Вызывает Super::PostLoad()
366 Вызывает UpdateChannelProxy()
```

<a id="sym-869694"></a>

## UMovieSceneDMXLibrarySection::PostEditImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 369 · function

```
void UMovieSceneDMXLibrarySection::PostEditImport()
```

AST · строки 369–374

```
371 Вызывает Super::PostEditImport()
373 Вызывает UpdateChannelProxy()
```

<a id="sym-869695"></a>

## UMovieSceneDMXLibrarySection::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 377 · function

```
void UMovieSceneDMXLibrarySection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 377–382

```
379 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
381 Вызывает UpdateChannelProxy()
```

<a id="sym-869696"></a>

## UMovieSceneDMXLibrarySection::RefreshChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 385 · function

```
void UMovieSceneDMXLibrarySection::RefreshChannels()
```

Передаёт управление UpdateChannelProxy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает UpdateChannelProxy()
```

<a id="sym-869697"></a>

## UMovieSceneDMXLibrarySection::AddFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 390 · function

```
void UMovieSceneDMXLibrarySection::AddFixturePatch(UDMXEntityFixturePatch * InPatch)
```

AST · строки 390–402

```
392 Если (InPatch == nullptr || !InPatch->IsValidLowLevelFast())
394   Завершает вызов без значения
397 Объявляет — FDMXFixturePatchChannel NewPatchChannel;
398 Вызывает NewPatchChannel.SetFixturePatch(InPatch)
399 Вызывает FixturePatchChannels.Add(NewPatchChannel)
401 Вызывает UpdateChannelProxy()
```

<a id="sym-869698"></a>

## UMovieSceneDMXLibrarySection::AddFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 404 · function

```
void UMovieSceneDMXLibrarySection::AddFixturePatches(const TArray<FDMXEntityFixturePatchRef> & InFixturePatchRefs)
```

AST · строки 404–418

```
406 Перебор — for (const FDMXEntityFixturePatchRef& PatchRef : InFixturePatchRefs)
408   Объявляет — UDMXEntityFixturePatch* FixturePatch = PatchRef.GetFixturePatch();
409   Если (IsValid(FixturePatch))
411     Объявляет — FDMXFixturePatchChannel NewPatchChannel;
412     Вызывает NewPatchChannel.SetFixturePatch(FixturePatch)
413     Вызывает FixturePatchChannels.Add(NewPatchChannel)
417 Вызывает UpdateChannelProxy()
```

<a id="sym-869699"></a>

## UMovieSceneDMXLibrarySection::RemoveFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 420 · function

```
void UMovieSceneDMXLibrarySection::RemoveFixturePatch(UDMXEntityFixturePatch * InPatch)
```

AST · строки 420–433

```
422 Объявляет — int32 PatchIndex = FixturePatchChannels.IndexOfByPredicate([InPatch](const FDMXFixturePatchChannel& PatchChannel) { return PatchChannel.Reference.GetFixturePatch() == InPatch; });
427 Если (PatchIndex != INDEX_NONE)
429   Вызывает FixturePatchChannels.RemoveAt(PatchIndex)
431   Вызывает UpdateChannelProxy()
```

<a id="sym-869700"></a>

## UMovieSceneDMXLibrarySection::RemoveFixturePatch::__anond573676b0302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 423 · function

```
UMovieSceneDMXLibrarySection::RemoveFixturePatch::__anond573676b0302(const FDMXFixturePatchChannel& PatchChannel)
```

Лямбда AST · строки 423–425

```
422 Захват лямбды — [InPatch]
424 Возвращает PatchChannel.Reference.GetFixturePatch() == InPatch
```

<a id="sym-869701"></a>

## UMovieSceneDMXLibrarySection::RemoveFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 435 · function

```
void UMovieSceneDMXLibrarySection::RemoveFixturePatch(const FName & InPatchName)
```

AST · строки 435–452

```
438 Объявляет — const FString&& TargetPatchName = InPatchName.ToString();
440 Перебор — for (const FDMXFixturePatchChannel& PatchChannel : FixturePatchChannels)
442   Если (UDMXEntityFixturePatch* Patch = PatchChannel.Reference.GetFixturePatch())
444     Если (Patch->GetDisplayName().Equals(TargetPatchName))
446       Вызывает RemoveFixturePatch(Patch)
447       Вызывает UpdateChannelProxy()
448       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-869702"></a>

## UMovieSceneDMXLibrarySection::ContainsFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 454 · function

```
bool UMovieSceneDMXLibrarySection::ContainsFixturePatch(UDMXEntityFixturePatch * InPatch) const
```

AST · строки 454–461

```
456 Объявляет — int32 PatchIndex = FixturePatchChannels.IndexOfByPredicate([InPatch](const FDMXFixturePatchChannel& PatchChannel) { return PatchChannel.Reference.GetFixturePatch() == InPatch; });
460 Возвращает PatchIndex != INDEX_NONE
```

<a id="sym-869703"></a>

## UMovieSceneDMXLibrarySection::ContainsFixturePatch::__anond573676b0402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 456 · function

```
UMovieSceneDMXLibrarySection::ContainsFixturePatch::__anond573676b0402(const FDMXFixturePatchChannel& PatchChannel)
```

Лямбда AST · строки 456–458

```
456 Захват лямбды — [InPatch]
457 Возвращает PatchChannel.Reference.GetFixturePatch() == InPatch
```

<a id="sym-869704"></a>

## UMovieSceneDMXLibrarySection::SetFixturePatchActiveMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 463 · function

```
void UMovieSceneDMXLibrarySection::SetFixturePatchActiveMode(UDMXEntityFixturePatch * InPatch,int32 InActiveMode)
```

AST · строки 463–494

```
465 Если (InPatch == nullptr || !InPatch->IsValidLowLevelFast())
467   Завершает вызов без значения
471 Объявляет — const UDMXEntityFixtureType* FixtureType = InPatch->GetFixtureType();
472 Если (!IsValid(FixtureType))
474   Завершает вызов без значения
476 Если (InActiveMode < 0 || InActiveMode >= FixtureType->Modes.Num())
478   Завершает вызов без значения
482 Перебор — for (FDMXFixturePatchChannel& PatchChannel : FixturePatchChannels)
484   Объявляет — UDMXEntityFixturePatch* Patch = PatchChannel.Reference.GetFixturePatch();
485   Если (Patch == InPatch)
487     Записывает в PatchChannel.ActiveMode значение InActiveMode
488     Объявляет — const bool bResetFunctionChannelsValues = true;
489     Вызывает UpdateChannelProxy(bResetFunctionChannelsValues)
491     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-869705"></a>

## UMovieSceneDMXLibrarySection::ToggleFixturePatchChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 496 · function

```
void UMovieSceneDMXLibrarySection::ToggleFixturePatchChannel(UDMXEntityFixturePatch * InPatch,int32 InChannelIndex)
```

AST · строки 496–517

```
498 Если (IsValid(InPatch))
501   Перебор — for (FDMXFixturePatchChannel& PatchChannel : FixturePatchChannels)
503     Объявляет — UDMXEntityFixturePatch* Patch = PatchChannel.Reference.GetFixturePatch();
504     Если (Patch == InPatch)
506       Вызывает PatchChannel.UpdateNumberOfChannels()
508       Объявляет — FDMXFixtureFunctionChannel& FunctionChannel = PatchChannel.FunctionChannels[InChannelIndex];
509       Записывает в FunctionChannel.bEnabled значение !FunctionChannel.bEnabled
511       Вызывает UpdateChannelProxy()
513       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-869706"></a>

## UMovieSceneDMXLibrarySection::ToggleFixturePatchChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 519 · function

```
void UMovieSceneDMXLibrarySection::ToggleFixturePatchChannel(const FName & InPatchName,const FName & InChannelName)
```

AST · строки 519–567

```
522 Объявляет — const FString&& TargetPatchName = InPatchName.ToString();
524 Перебор — for (FDMXFixturePatchChannel& PatchChannel : FixturePatchChannels)
526   Если (UDMXEntityFixturePatch* Patch = PatchChannel.Reference.GetFixturePatch())
528     Если (Patch->GetDisplayName().Equals(TargetPatchName))
530       Объявляет — const UDMXEntityFixtureType* FixtureType = Patch->GetFixtureType();
531       Если (!IsValid(FixtureType))
533         Завершает вызов без значения
536       Если (FixtureType->Modes.Num() <= PatchChannel.ActiveMode)
538         Завершает вызов без значения
542       Объявляет — const FString&& TargetFunctionName = InChannelName.ToString();
543       Объявляет — int32 FunctionIndex = 0;
544       Перебор — for (const FDMXFixtureFunction& Function : FixtureType->Modes[PatchChannel.ActiveMode].Functions)
546         Если (Function.FunctionName.Equals(TargetFunctionName))
549           Если (PatchChannel.FunctionChannels.Num() <= FunctionIndex)
551             Вызывает PatchChannel.UpdateNumberOfChannels()
554           Объявляет — FDMXFixtureFunctionChannel& FunctionChannel = PatchChannel.FunctionChannels[FunctionIndex];
555           Записывает в FunctionChannel.bEnabled значение !FunctionChannel.bEnabled
557           Вызывает UpdateChannelProxy()
558           Завершает вызов без значения
560         Операция — ++FunctionIndex
563       Завершает вызов без значения
```

<a id="sym-869707"></a>

## UMovieSceneDMXLibrarySection::GetFixturePatchChannelEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 569 · function

```
bool UMovieSceneDMXLibrarySection::GetFixturePatchChannelEnabled(UDMXEntityFixturePatch * InPatch,int32 InChannelIndex) const
```

AST · строки 569–586

```
571 Если (IsValid(InPatch))
574   Перебор — for (const FDMXFixturePatchChannel& PatchChannel : FixturePatchChannels)
576     Объявляет — UDMXEntityFixturePatch* Patch = PatchChannel.Reference.GetFixturePatch();
577     Если (Patch == InPatch && PatchChannel.FunctionChannels.IsValidIndex(InChannelIndex))
580       Возвращает PatchChannel.FunctionChannels[InChannelIndex].bEnabled
585 Возвращает false
```

<a id="sym-869708"></a>

## UMovieSceneDMXLibrarySection::GetFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 588 · function

```
TArray<UDMXEntityFixturePatch * > UMovieSceneDMXLibrarySection::GetFixturePatches() const
```

AST · строки 588–604

```
590 Объявляет — TArray<UDMXEntityFixturePatch*> Result;
591 Вызывает Result.Reserve(FixturePatchChannels.Num())
593 Перебор — for (const FDMXFixturePatchChannel& PatchRef : FixturePatchChannels)
596   Объявляет — UDMXEntityFixturePatch* Patch = PatchRef.Reference.GetFixturePatch();
597   Если (IsValid(Patch))
599     Вызывает Result.Add(Patch)
603 Возвращает Result
```

<a id="sym-869709"></a>

## UMovieSceneDMXLibrarySection::GetPatchChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 606 · function

```
FDMXFixturePatchChannel * UMovieSceneDMXLibrarySection::GetPatchChannel(UDMXEntityFixturePatch * Patch)
```

AST · строки 606–612

```
608 Возвращает FixturePatchChannels.FindByPredicate([Patch](const FDMXFixturePatchChannel& Channel) { return Channel.Reference.GetFixturePatch() == Patch; })
```

<a id="sym-869710"></a>

## UMovieSceneDMXLibrarySection::GetPatchChannel::__anond573676b0502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 609 · function

```
UMovieSceneDMXLibrarySection::GetPatchChannel::__anond573676b0502(const FDMXFixturePatchChannel& Channel)
```

Лямбда AST · строки 609–611

```
609 Захват лямбды — [Patch]
610 Возвращает Channel.Reference.GetFixturePatch() == Patch
```

<a id="sym-869711"></a>

## UMovieSceneDMXLibrarySection::RebuildPlaybackCache

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 614 · function

```
void UMovieSceneDMXLibrarySection::RebuildPlaybackCache() const
```

AST · строки 614–654

```
618 Вызывает CachedOutputPorts.Reset()
619 Вызывает CachedChannelsToEvaluate.Reset()
620 Вызывает CachedChannelsToInitialize.Reset()
623 Цикл — for (int32 IndexPatchChannel = 0; IndexPatchChannel < FixturePatchChannels.Num(); IndexPatchChannel++)
625   Если (UDMXEntityFixturePatch* FixturePatch = FixturePatchChannels[IndexPatchChannel].Reference.GetFixturePatch())
627     Если (UDMXLibrary* Library = FixturePatch->GetParentLibrary())
629       Перебор — for (const FDMXOutputPortSharedRef& OutputPort : Library->GetOutputPorts())
631         Если (!CachedOutputPorts.Contains(OutputPort))
633           Вызывает CachedOutputPorts.Add(OutputPort)
637       Цикл — for (int32 IndexFunctionChannel = 0; IndexFunctionChannel < FixturePatchChannels[IndexPatchChannel].FunctionChannels.Num(); IndexFunctionChannel++)
639         Объявляет — FDMXCachedFunctionChannelInfo CachedFunctionChannelInfo = FDMXCachedFunctionChannelInfo(FixturePatchChannels, IndexPatchChannel, IndexFunctionChannel);
640         Если (CachedFunctionChannelInfo.NeedsEvaluation())
642           Вызывает CachedChannelsToEvaluate.Add(CachedFunctionChannelInfo)
644         Иначе
644           Если (CachedFunctionChannelInfo.NeedsInitialization())
646             Вызывает CachedChannelsToInitialize.Add(CachedFunctionChannelInfo)
653 Записывает в bNeedsSendChannelsToInitialize значение true
```

<a id="sym-869712"></a>

## UMovieSceneDMXLibrarySection::EvaluateAndSendDMX

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 656 · function

```
void UMovieSceneDMXLibrarySection::EvaluateAndSendDMX(const FFrameTime & FrameTime) const
```

AST · строки 656–708

```
659 Если (bNeedsSendChannelsToInitialize)
661   Вызывает SendDMXForChannelsToInitialize()
662   Записывает в bNeedsSendChannelsToInitialize значение false
665 Объявляет — UDMXSubsystem* DMXSubsystem = UDMXSubsystem::GetDMXSubsystem_Pure();
666 Вызывает check(DMXSubsystem)
668 Объявляет — TMap<int32 /** Universe */, TMap<int32, uint8> /** ChannelToValueMap */> UniverseToChannelToValueMap;
670 Перебор — for (const FDMXCachedFunctionChannelInfo& InfoForChannelToEvaluate : CachedChannelsToEvaluate)
672   Объявляет — bool bIsCacheValid = true;
673   Если (const FDMXFixtureFunctionChannel* FixtureFunctionChannelPtr = InfoForChannelToEvaluate.TryGetFunctionChannel(GetFixturePatchChannels()))
675     Объявляет — float ChannelValue = 0.0f;
676     Если (FixtureFunctionChannelPtr->Channel.Evaluate(FrameTime, ChannelValue))
678       Объявляет — TArray<uint8> ByteArr;
679       Если (bUseNormalizedValues)
681         Вызывает DMXSubsystem->NormalizedValueToBytes(ChannelValue, InfoForChannelToEvaluate.GetSignalFormat(), ByteArr, InfoForChannelToEvaluate.ShouldUseLSBMode())
683       Иначе
686         Объявляет — const int32 RoundedAbsoluteValue = FMath::RoundToInt(ChannelValue);
687         Вызывает DMXSubsystem->IntValueToBytes(RoundedAbsoluteValue, InfoForChannelToEvaluate.GetSignalFormat(), ByteArr, InfoForChannelToEvaluate.ShouldUseLSBMode())
690       Объявляет — TMap<int32, uint8>& ChannelToValueMap = UniverseToChannelToValueMap.FindOrAdd(InfoForChannelToEvaluate.GetUniverseID());
691       Цикл — for (int32 ByteIdx = 0; ByteIdx < ByteArr.Num(); ByteIdx++)
693         Объявляет — uint8& Value = ChannelToValueMap.FindOrAdd(InfoForChannelToEvaluate.GetStartingChannel() + ByteIdx);
694         Записывает в Value значение ByteArr[ByteIdx]
700 Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(GetOutermost()->GetFName())
701 Перебор — for (const TPair<int32, TMap<int32, uint8>>& UniverseToChannelToValueMapKvp : UniverseToChannelToValueMap)
703   Перебор — for (const FDMXOutputPortSharedRef& OutputPort : CachedOutputPorts)
705     Вызывает OutputPort->SendDMX(UniverseToChannelToValueMapKvp.Key, UniverseToChannelToValueMapKvp.Value)
```

<a id="sym-869713"></a>

## UMovieSceneDMXLibrarySection::SendDMXForChannelsToInitialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 710 · function

```
void UMovieSceneDMXLibrarySection::SendDMXForChannelsToInitialize() const
```

AST · строки 710–759

```
712 Объявляет — UDMXSubsystem* DMXSubsystem = UDMXSubsystem::GetDMXSubsystem_Pure();
713 Вызывает check(DMXSubsystem)
715 Объявляет — TMap<int32 /** Universe */, TMap<int32, uint8> /** ChannelToValueMap */> UniverseToChannelToValueMap;
717 Перебор — for (const FDMXCachedFunctionChannelInfo& InfoForChannelToInitialize : CachedChannelsToInitialize)
719   Если (const FDMXFixtureFunctionChannel* FixtureFunctionChannelPtr = InfoForChannelToInitialize.TryGetFunctionChannel(GetFixturePatchChannels()))
721     Объявляет — TArrayView<const FMovieSceneFloatValue> ValueArr = FixtureFunctionChannelPtr->Channel.GetValues();
723     Если (ensureMsgf(ValueArr.Num() == 1, TEXT("Error in CachedChannelsToInitialize. Contains channel with more or less than one value. Cannot be 'initialized only' alike.")))
725       Объявляет — const float ChannelValue = ValueArr[0].Value;
727       Объявляет — TArray<uint8> ByteArr;
728       Если (bUseNormalizedValues)
730         Вызывает DMXSubsystem->NormalizedValueToBytes(ChannelValue, InfoForChannelToInitialize.GetSignalFormat(), ByteArr, InfoForChannelToInitialize.ShouldUseLSBMode())
732       Иначе
735         Объявляет — const uint32 RoundedAbsoluteValue = FMath::RoundToInt(ChannelValue);
737         Вызывает DMXSubsystem->IntValueToBytes(RoundedAbsoluteValue, InfoForChannelToInitialize.GetSignalFormat(), ByteArr, InfoForChannelToInitialize.ShouldUseLSBMode())
740       Объявляет — TMap<int32, uint8>& ChannelToValueMap = UniverseToChannelToValueMap.FindOrAdd(InfoForChannelToInitialize.GetUniverseID());
742       Цикл — for (int32 ByteIdx = 0; ByteIdx < ByteArr.Num(); ByteIdx++)
744         Объявляет — uint8& Value = ChannelToValueMap.FindOrAdd(InfoForChannelToInitialize.GetStartingChannel() + ByteIdx);
745         Записывает в Value значение ByteArr[ByteIdx]
751 Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(GetOutermost()->GetFName())
752 Перебор — for (const TPair<int32, TMap<int32, uint8>>& UniverseToChannelToValueMapKvp : UniverseToChannelToValueMap)
754   Перебор — for (const FDMXOutputPortSharedRef& OutputPort : CachedOutputPorts)
756     Вызывает OutputPort->SendDMX(UniverseToChannelToValueMapKvp.Key, UniverseToChannelToValueMapKvp.Value)
```

<a id="sym-869714"></a>

## UMovieSceneDMXLibrarySection::UpdateChannelProxy

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 761 · function

```
void UMovieSceneDMXLibrarySection::UpdateChannelProxy(bool bResetDefaultChannelValues)
```

AST · строки 761–903

```
765 Объявляет — UDMXSubsystem* Subsystem = UDMXSubsystem::GetDMXSubsystem_Callable();
766 Объявляет — TArray<TSoftObjectPtr<UDMXLibrary>> DMXLibraries = Subsystem->GetDMXLibraries();
767 Объявляет — TArray<TSoftObjectPtr<UDMXLibrary>> RelevantDMXLibraries;
769 Вызывает Algo::TransformIf(DMXLibraries, RelevantDMXLibraries, [this](const TSoftObjectPtr<UDMXLibrary>& DMXLibrary) { return DMXLibrary.IsValid() && Algo::FindBy(FixturePatchChannels, DMXLibrary, [](const FDMXFixturePatchChannel& Channel) { return Channel.DMXLibrary.Get(); }) != nullptr; }, [](const TSoftObjectPtr<UDMXLibrary>& DMXLibrary) { return DMXLibrary; })
779 Перебор — for (const TSoftObjectPtr<UDMXLibrary>& DMXLibrary : RelevantDMXLibraries)
781   Вызывает DMXLibrary.Get()->ForEachEntityOfType<UDMXEntityFixturePatch>([](UDMXEntityFixturePatch* Patch) { Patch->RebuildCache(); })
787 Объявляет — FMovieSceneChannelProxyData ChannelProxyData;
788 Объявляет — TArray<int32> InvalidPatchChannelIndices;
790 Объявляет — int32 PatchChannelIndex = 0;
791 Перебор — for (FDMXFixturePatchChannel& PatchChannel : FixturePatchChannels)
793   Если (!IsValid(PatchChannel.DMXLibrary))
795     Вызывает UE_LOGF(MovieSceneDMXLibrarySectionLog, Warning, "%s: Missing library for sequence section.", __FUNCTION__)
798   Вызывает PatchChannel.UpdateNumberOfChannels(bResetDefaultChannelValues)
800   Объявляет — UDMXEntityFixturePatch* Patch = PatchChannel.Reference.GetFixturePatch();
801   Если (!IsValid(Patch))
803     Вызывает UE_LOGF(MovieSceneDMXLibrarySectionLog, Warning, "%s: Ignoring null Patch. Presumably the library changed and patches were removed or changed. This is not supported.", __FUNCTION__)
804     Вызывает InvalidPatchChannelIndices.Add(PatchChannelIndex)
805     Переходит к следующей итерации — continue;
810   Если (PatchChannel.FunctionChannels.Num() == 0)
816     Вызывает UE_LOGF(MovieSceneDMXLibrarySectionLog, Warning, "%s: Ignoring patch without functions %ls", __FUNCTION__, *Patch->GetDisplayName())
817     Вызывает InvalidPatchChannelIndices.Add(PatchChannelIndex)
818     Переходит к следующей итерации — continue;
821   Объявляет — UDMXEntityFixtureType* FixtureType = Patch->GetFixtureType();
822   Если (!FixtureType)
824     Вызывает UE_LOGF(MovieSceneDMXLibrarySectionLog, Warning, "%s: Ignoring patch  %ls without valid parent fixture type", __FUNCTION__, *Patch->GetDisplayName())
825     Переходит к следующей итерации — continue;
828   Если (!FixtureType->Modes.IsValidIndex(PatchChannel.ActiveMode))
830     Вызывает UE_LOGF(MovieSceneDMXLibrarySectionLog, Warning, "%s: Recorded active mode no longer valid. Ignoring Patch %ls.", __FUNCTION__, *Patch->GetDisplayName())
831     Переходит к следующей итерации — continue;
834   Объявляет — const FDMXFixtureMode& Mode = FixtureType->Modes[PatchChannel.ActiveMode];
835   Объявляет — const TArray<FDMXFixtureFunction>& Functions = Mode.Functions;
836   Объявляет — TArray<FDMXFixtureFunctionChannel>& FunctionChannels = PatchChannel.FunctionChannels;
842   Объявляет — int32 SortOrder = 0;
843   Перебор — for (FDMXFixtureFunctionChannel& FunctionChannel : PatchChannel.FunctionChannels)
845     Если (!FunctionChannel.bEnabled)
847       Переходит к следующей итерации — continue;
850     Ветка препроцессора — #if WITH_EDITOR
851       Объявляет — FString AttributeName = FunctionChannel.AttributeName.ToString();
853       Объявляет — FString ChannelDisplayNameString;
854       Если (FunctionChannel.IsCellFunction())
856         Записывает в ChannelDisplayNameString значение TEXT(" Cell ") + FString::FromInt(FunctionChannel.CellCoordinate.X) + TEXT("x") + FString::FromInt(FunctionChannel.CellCoordinate.Y)
863         Если (ChannelDisplayNameString.Len() < 10)
865           Записывает в ChannelDisplayNameString значение ChannelDisplayNameString + TCString<TCHAR>::Tab(4)
869         Иначе
871           Записывает в ChannelDisplayNameString значение ChannelDisplayNameString + TCString<TCHAR>::Tab(3)
876         Записывает в ChannelDisplayNameString значение ChannelDisplayNameString + AttributeName
878       Иначе
880         Записывает в ChannelDisplayNameString значение AttributeName
883       Объявляет — const FText ChannelDisplayName(FText::FromString(ChannelDisplayNameString));
884       Объявляет — const FName ChannelPropertyName(*FString::Printf(TEXT("%s.%s"), *Patch->GetDisplayName(), *ChannelDisplayNameString));
886       Объявляет — FMovieSceneChannelMetaData MetaData;
887       Вызывает MetaData.SetIdentifiers(ChannelPropertyName, ChannelDisplayName, FText::FromString(Patch->GetDisplayName()))
888       Записывает в MetaData.SortOrder значение SortOrder++
889       Записывает в MetaData.bCanCollapseToTrack значение false
891       Вызывает ChannelProxyData.Add(FunctionChannel.Channel, MetaData, TMovieSceneExternalValue<float>())
892       Ветка препроцессора — #else
893         Вызывает ChannelProxyData.Add(FunctionChannel.Channel)
897   Операция — ++PatchChannelIndex
900 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(ChannelProxyData))
902 Вызывает RebuildPlaybackCache()
```

<a id="sym-869715"></a>

## UMovieSceneDMXLibrarySection::UpdateChannelProxy::__anond573676b0602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 771 · function

```
UMovieSceneDMXLibrarySection::UpdateChannelProxy::__anond573676b0602(const TSoftObjectPtr<UDMXLibrary>& DMXLibrary)
```

Лямбда AST · строки 771–773

```
770 Захват лямбды — [this]
772 Возвращает DMXLibrary.IsValid() && Algo::FindBy(FixturePatchChannels, DMXLibrary, [](const FDMXFixturePatchChannel& Channel) { return Channel.DMXLibrary.Get(); }) != nullptr
```

<a id="sym-869716"></a>

## UMovieSceneDMXLibrarySection::UpdateChannelProxy::__anond573676b0602::__anond573676b0702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 772 · function

```
UMovieSceneDMXLibrarySection::UpdateChannelProxy::__anond573676b0602::__anond573676b0702(const FDMXFixturePatchChannel& Channel)
```

Лямбда AST · строки 772–772

```
772 Захват лямбды — []
772 Возвращает Channel.DMXLibrary.Get()
```

<a id="sym-869717"></a>

## UMovieSceneDMXLibrarySection::UpdateChannelProxy::__anond573676b0802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 775 · function

```
UMovieSceneDMXLibrarySection::UpdateChannelProxy::__anond573676b0802(const TSoftObjectPtr<UDMXLibrary>& DMXLibrary)
```

Лямбда AST · строки 775–777

```
774 Захват лямбды — []
776 Возвращает DMXLibrary
```

<a id="sym-869718"></a>

## UMovieSceneDMXLibrarySection::UpdateChannelProxy::__anond573676b0902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibrarySection.cpp, строка 782 · function

```
UMovieSceneDMXLibrarySection::UpdateChannelProxy::__anond573676b0902(UDMXEntityFixturePatch* Patch)
```

Лямбда AST · строки 782–784

```
781 Захват лямбды — []
783 Вызывает Patch->RebuildCache()
```

<a id="sym-869719"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTemplate.cpp, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(MovieSceneDMXLibraryTemplateLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-869720"></a>

## FDMXLibraryExecutionToken::FDMXLibraryExecutionToken

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTemplate.cpp, строка 26 · function

```
FDMXLibraryExecutionToken::FDMXLibraryExecutionToken(const UMovieSceneDMXLibrarySection * InSection)
```

AST · строки 26–28

```
27 Инициализирует — : Section(InSection)
28 Пустое тело функции.
```

<a id="sym-869721"></a>

## FDMXLibraryExecutionToken::FDMXLibraryExecutionToken

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTemplate.cpp, строка 30 · prototype

```
FDMXLibraryExecutionToken::FDMXLibraryExecutionToken(FDMXLibraryExecutionToken &&)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-869722"></a>

## FDMXLibraryExecutionToken::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTemplate.cpp, строка 31 · prototype

```
FDMXLibraryExecutionToken & FDMXLibraryExecutionToken::operator =(FDMXLibraryExecutionToken &&)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-869723"></a>

## FDMXLibraryExecutionToken::FDMXLibraryExecutionToken

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTemplate.cpp, строка 34 · prototype

```
FDMXLibraryExecutionToken::FDMXLibraryExecutionToken(const FDMXLibraryExecutionToken &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-869724"></a>

## FDMXLibraryExecutionToken::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTemplate.cpp, строка 35 · prototype

```
FDMXLibraryExecutionToken & FDMXLibraryExecutionToken::operator =(const FDMXLibraryExecutionToken &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-869725"></a>

## FDMXLibraryExecutionToken::Execute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTemplate.cpp, строка 41 · function

```
void FDMXLibraryExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 41–47

```
43 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXSequencerExecuteExecutionToken)
45 Вызывает check(Section)
46 Вызывает Section->EvaluateAndSendDMX(Context.GetTime())
```

<a id="sym-869726"></a>

## FMovieSceneDMXLibraryTemplate::FMovieSceneDMXLibraryTemplate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTemplate.cpp, строка 50 · function

```
FMovieSceneDMXLibraryTemplate::FMovieSceneDMXLibraryTemplate(const UMovieSceneDMXLibrarySection & InSection)
```

AST · строки 50–54

```
51 Инициализирует — : Section(&InSection)
53 Вызывает check(IsValid(Section))
```

<a id="sym-869727"></a>

## FMovieSceneDMXLibraryTemplate::Setup

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTemplate.cpp, строка 56 · function

```
void FMovieSceneDMXLibraryTemplate::Setup(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

Передаёт управление Section->RebuildPlaybackCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Section->RebuildPlaybackCache()
```

<a id="sym-869728"></a>

## FMovieSceneDMXLibraryTemplate::Evaluate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTemplate.cpp, строка 61 · function

```
void FMovieSceneDMXLibraryTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 61–73

```
63 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXSequencerCreateExecutionTokens)
66 Если (Section->GetIsRecording())
68   Завершает вызов без значения
71 Объявляет — FDMXLibraryExecutionToken ExecutionToken(Section);
72 Вызывает ExecutionTokens.Add(MoveTemp(ExecutionToken))
```

<a id="sym-869729"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(MovieSceneDMXLibraryTrackLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-869730"></a>

## UMovieSceneDMXLibraryTrack::SetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 13 · function

```
void UMovieSceneDMXLibraryTrack::SetDMXLibrary(UDMXLibrary * InLibrary)
```

AST · строки 13–25

```
15 Если (Library == InLibrary)
17   Завершает вызов без значения
20 Записывает в Library значение InLibrary
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Вызывает SetDisplayName(FText::FromString(Library->GetName()))
```

<a id="sym-869731"></a>

## UMovieSceneDMXLibraryTrack::UMovieSceneDMXLibraryTrack

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 27 · function

```
UMovieSceneDMXLibraryTrack::UMovieSceneDMXLibraryTrack()
```

AST · строки 27–34

```
29 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
31 Ветка препроцессора — #if WITH_EDITORONLY_DATA
32   Записывает в TrackTint значение FColor(0, 125, 255, 65)
```

<a id="sym-869732"></a>

## UMovieSceneDMXLibraryTrack::CreateNewSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 36 · function

```
UMovieSceneSection * UMovieSceneDMXLibraryTrack::CreateNewSection()
```

AST · строки 36–40

```
38 Объявляет — UMovieSceneDMXLibrarySection* NewSection = NewObject<UMovieSceneDMXLibrarySection>(this, NAME_None, RF_Transactional);
39 Возвращает NewSection
```

<a id="sym-869733"></a>

## UMovieSceneDMXLibraryTrack::AddSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 42 · function

```
void UMovieSceneDMXLibraryTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 42–48

```
44 Если (Section.IsA<UMovieSceneDMXLibrarySection>())
46   Вызывает Sections.Add(&Section)
```

<a id="sym-869734"></a>

## UMovieSceneDMXLibraryTrack::RemoveSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 50 · function

```
void UMovieSceneDMXLibraryTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 50–54

```
52 Завершает вызов без значения
```

<a id="sym-869735"></a>

## UMovieSceneDMXLibraryTrack::RemoveSectionAt

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 56 · function

```
void UMovieSceneDMXLibraryTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 56–60

```
58 Завершает вызов без значения
```

<a id="sym-869736"></a>

## UMovieSceneDMXLibraryTrack::GetAllSections

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 62 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneDMXLibraryTrack::GetAllSections() const
```

Границы Ctags · строки 62–65

```
64 Возвращает Sections
```

<a id="sym-869737"></a>

## UMovieSceneDMXLibraryTrack::IsEmpty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 67 · function

```
bool UMovieSceneDMXLibraryTrack::IsEmpty() const
```

AST · строки 67–70

```
69 Возвращает Sections.Num() == 0
```

<a id="sym-869738"></a>

## UMovieSceneDMXLibraryTrack::HasSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 72 · function

```
bool UMovieSceneDMXLibraryTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Sections.Contains(&Section)
```

<a id="sym-869739"></a>

## UMovieSceneDMXLibraryTrack::RemoveAllAnimationData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 77 · function

```
void UMovieSceneDMXLibraryTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Sections.Empty()
```

<a id="sym-869740"></a>

## UMovieSceneDMXLibraryTrack::SupportsType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 82 · function

```
bool UMovieSceneDMXLibraryTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 82–85

```
84 Возвращает SectionClass == UMovieSceneDMXLibrarySection::StaticClass()
```

<a id="sym-869741"></a>

## UMovieSceneDMXLibraryTrack::SupportsMultipleRows

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 87 · function

```
bool UMovieSceneDMXLibraryTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–90

```
89 Возвращает false
```

<a id="sym-869742"></a>

## UMovieSceneDMXLibraryTrack::CreateTemplateForSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Private/Sequencer/MovieSceneDMXLibraryTrack.cpp, строка 92 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneDMXLibraryTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 92–95

```
94 Возвращает FMovieSceneDMXLibraryTemplate(*CastChecked<UMovieSceneDMXLibrarySection>(&InSection))
```

<a id="sym-869743"></a>

## FDMXOptionalBool::Reset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 22 · function

```
void FDMXOptionalBool::Reset()
```

Передаёт управление Value.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает Value.Reset()
```

<a id="sym-869744"></a>

## FDMXOptionalBool::IsSet

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 25 · function

```
bool FDMXOptionalBool::IsSet() const
```

Возвращает результат Value.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает Value.IsSet()
```

<a id="sym-869745"></a>

## FDMXOptionalBool::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 28 · function

```
const bool & FDMXOptionalBool::GetValue() const
```

Возвращает результат Value.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–28

```
28 Возвращает Value.GetValue()
```

<a id="sym-869746"></a>

## FDMXOptionalBool::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 30 · function

```
const FDMXOptionalBool & FDMXOptionalBool::operator =(const bool & Transform)
```

Границы Ctags · строки 30–34

```
32 Записывает в Value значение Transform
33 Возвращает *this
```

<a id="sym-869747"></a>

## operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 36 · function

```
bool operator ==(const FDMXOptionalBool & A,const FDMXOptionalBool & B)
```

AST · строки 36–47

```
38 Объявляет — const bool bBothSet = A.Value.IsSet() && B.Value.IsSet();
39 Если (bBothSet)
41   Возвращает A.Value.GetValue() == B.Value.GetValue()
43 Иначе
45   Возвращает A.Value.IsSet() == B.Value.IsSet()
```

<a id="sym-869748"></a>

## operator !=

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 49 · function

```
bool operator !=(const FDMXOptionalBool & A,const FDMXOptionalBool & B)
```

AST · строки 49–52

```
51 Возвращает !(A == B)
```

<a id="sym-869749"></a>

## FDMXOptionalBool::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 54 · function

```
bool FDMXOptionalBool::Serialize(FArchive & Ar)
```

AST · строки 54–58

```
56 Операция — Ar << Value
57 Возвращает true
```

<a id="sym-869750"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 60 · function

```
FArchive & operator <<(FArchive & Ar,FDMXOptionalBool & Struct)
```

Границы Ctags · строки 60–64

```
62 Операция — Ar << Struct.Value
63 Возвращает Ar
```

<a id="sym-869751"></a>

## FDMXOptionalInt32::Reset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 88 · function

```
void FDMXOptionalInt32::Reset()
```

Передаёт управление Value.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает Value.Reset()
```

<a id="sym-869752"></a>

## FDMXOptionalInt32::IsSet

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 91 · function

```
bool FDMXOptionalInt32::IsSet() const
```

Возвращает результат Value.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает Value.IsSet()
```

<a id="sym-869753"></a>

## FDMXOptionalInt32::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 94 · function

```
const int32 & FDMXOptionalInt32::GetValue() const
```

Возвращает результат Value.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–94

```
94 Возвращает Value.GetValue()
```

<a id="sym-869754"></a>

## FDMXOptionalInt32::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 96 · function

```
const FDMXOptionalInt32 & FDMXOptionalInt32::operator =(const int32 & Transform)
```

Границы Ctags · строки 96–100

```
98 Записывает в Value значение Transform
99 Возвращает *this
```

<a id="sym-869755"></a>

## operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 102 · function

```
bool operator ==(const FDMXOptionalInt32 & A,const FDMXOptionalInt32 & B)
```

AST · строки 102–113

```
104 Объявляет — const bool bBothSet = A.Value.IsSet() && B.Value.IsSet();
105 Если (bBothSet)
107   Возвращает A.Value.GetValue() == B.Value.GetValue()
109 Иначе
111   Возвращает A.Value.IsSet() == B.Value.IsSet()
```

<a id="sym-869756"></a>

## operator !=

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 115 · function

```
bool operator !=(const FDMXOptionalInt32 & A,const FDMXOptionalInt32 & B)
```

AST · строки 115–118

```
117 Возвращает !(A == B)
```

<a id="sym-869757"></a>

## FDMXOptionalInt32::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 120 · function

```
bool FDMXOptionalInt32::Serialize(FArchive & Ar)
```

AST · строки 120–124

```
122 Операция — Ar << Value
123 Возвращает true
```

<a id="sym-869758"></a>

## FDMXOptionalInt32::operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 126 · function

```
FArchive & FDMXOptionalInt32::operator <<(FArchive & Ar)
```

Границы Ctags · строки 126–130

```
128 Операция — Ar << Value
129 Возвращает Ar
```

<a id="sym-869759"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 132 · function

```
FArchive & operator <<(FArchive & Ar,FDMXOptionalInt32 & Struct)
```

Границы Ctags · строки 132–136

```
134 Операция — Ar << Struct.Value
135 Возвращает Ar
```

<a id="sym-869760"></a>

## FDMXOptionalFloat::Reset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 160 · function

```
void FDMXOptionalFloat::Reset()
```

Передаёт управление Value.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–160

```
160 Вызывает Value.Reset()
```

<a id="sym-869761"></a>

## FDMXOptionalFloat::IsSet

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 163 · function

```
bool FDMXOptionalFloat::IsSet() const
```

Возвращает результат Value.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает Value.IsSet()
```

<a id="sym-869762"></a>

## FDMXOptionalFloat::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 166 · function

```
const float & FDMXOptionalFloat::GetValue() const
```

Возвращает результат Value.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 166–166

```
166 Возвращает Value.GetValue()
```

<a id="sym-869763"></a>

## FDMXOptionalFloat::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 168 · function

```
const FDMXOptionalFloat & FDMXOptionalFloat::operator =(const float & Transform)
```

Границы Ctags · строки 168–172

```
170 Записывает в Value значение Transform
171 Возвращает *this
```

<a id="sym-869764"></a>

## operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 174 · function

```
bool operator ==(const FDMXOptionalFloat & A,const FDMXOptionalFloat & B)
```

AST · строки 174–185

```
176 Объявляет — const bool bBothSet = A.Value.IsSet() && B.Value.IsSet();
177 Если (bBothSet)
179   Возвращает A.Value.GetValue() == B.Value.GetValue()
181 Иначе
183   Возвращает A.Value.IsSet() == B.Value.IsSet()
```

<a id="sym-869765"></a>

## operator !=

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 187 · function

```
bool operator !=(const FDMXOptionalFloat & A,const FDMXOptionalFloat & B)
```

AST · строки 187–190

```
189 Возвращает !(A == B)
```

<a id="sym-869766"></a>

## FDMXOptionalFloat::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 192 · function

```
bool FDMXOptionalFloat::Serialize(FArchive & Ar)
```

AST · строки 192–196

```
194 Операция — Ar << Value
195 Возвращает true
```

<a id="sym-869767"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 198 · function

```
FArchive & operator <<(FArchive & Ar,FDMXOptionalFloat & Struct)
```

Границы Ctags · строки 198–202

```
200 Операция — Ar << Struct.Value
201 Возвращает Ar
```

<a id="sym-869768"></a>

## FDMXOptionalGuid::Reset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 226 · function

```
void FDMXOptionalGuid::Reset()
```

Передаёт управление Value.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 226–226

```
226 Вызывает Value.Reset()
```

<a id="sym-869769"></a>

## FDMXOptionalGuid::IsSet

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 229 · function

```
bool FDMXOptionalGuid::IsSet() const
```

Возвращает результат Value.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает Value.IsSet()
```

<a id="sym-869770"></a>

## FDMXOptionalGuid::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 232 · function

```
const FGuid & FDMXOptionalGuid::GetValue() const
```

Возвращает результат Value.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 232–232

```
232 Возвращает Value.GetValue()
```

<a id="sym-869771"></a>

## FDMXOptionalGuid::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 234 · function

```
const FDMXOptionalGuid & FDMXOptionalGuid::operator =(const FGuid & Transform)
```

Границы Ctags · строки 234–238

```
236 Записывает в Value значение Transform
237 Возвращает *this
```

<a id="sym-869772"></a>

## operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 240 · function

```
bool operator ==(const FDMXOptionalGuid & A,const FDMXOptionalGuid & B)
```

AST · строки 240–251

```
242 Объявляет — const bool bBothSet = A.Value.IsSet() && B.Value.IsSet();
243 Если (bBothSet)
245   Возвращает A.Value.GetValue() == B.Value.GetValue()
247 Иначе
249   Возвращает A.Value.IsSet() == B.Value.IsSet()
```

<a id="sym-869773"></a>

## operator !=

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 253 · function

```
bool operator !=(const FDMXOptionalGuid & A,const FDMXOptionalGuid & B)
```

AST · строки 253–256

```
255 Возвращает !(A == B)
```

<a id="sym-869774"></a>

## FDMXOptionalGuid::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 258 · function

```
bool FDMXOptionalGuid::Serialize(FArchive & Ar)
```

AST · строки 258–262

```
260 Операция — Ar << Value
261 Возвращает true
```

<a id="sym-869775"></a>

## FDMXOptionalGuid::operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 264 · function

```
FArchive & FDMXOptionalGuid::operator <<(FArchive & Ar)
```

Границы Ctags · строки 264–268

```
266 Операция — Ar << Value
267 Возвращает Ar
```

<a id="sym-869776"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 270 · function

```
FArchive & operator <<(FArchive & Ar,FDMXOptionalGuid & Struct)
```

Границы Ctags · строки 270–274

```
272 Операция — Ar << Struct.Value
273 Возвращает Ar
```

<a id="sym-869777"></a>

## FDMXOptionalVector2D::Reset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 299 · function

```
void FDMXOptionalVector2D::Reset()
```

Передаёт управление Value.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 299–299

```
299 Вызывает Value.Reset()
```

<a id="sym-869778"></a>

## FDMXOptionalVector2D::IsSet

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 302 · function

```
bool FDMXOptionalVector2D::IsSet() const
```

Возвращает результат Value.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает Value.IsSet()
```

<a id="sym-869779"></a>

## FDMXOptionalVector2D::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 305 · function

```
const FVector2D & FDMXOptionalVector2D::GetValue() const
```

Возвращает результат Value.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 305–305

```
305 Возвращает Value.GetValue()
```

<a id="sym-869780"></a>

## FDMXOptionalVector2D::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 307 · function

```
const FDMXOptionalVector2D & FDMXOptionalVector2D::operator =(const FVector2D & Vector2D)
```

Границы Ctags · строки 307–311

```
309 Записывает в Value значение Vector2D
310 Возвращает *this
```

<a id="sym-869781"></a>

## operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 313 · function

```
bool operator ==(const FDMXOptionalVector2D & A,const FDMXOptionalVector2D & B)
```

AST · строки 313–324

```
315 Объявляет — const bool bBothSet = A.Value.IsSet() && B.Value.IsSet();
316 Если (bBothSet)
318   Возвращает A.Value.GetValue() == B.Value.GetValue()
320 Иначе
322   Возвращает A.Value.IsSet() == B.Value.IsSet()
```

<a id="sym-869782"></a>

## operator !=

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 326 · function

```
bool operator !=(const FDMXOptionalVector2D & A,const FDMXOptionalVector2D & B)
```

AST · строки 326–329

```
328 Возвращает !(A == B)
```

<a id="sym-869783"></a>

## FDMXOptionalVector2D::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 331 · function

```
bool FDMXOptionalVector2D::Serialize(FArchive & Ar)
```

AST · строки 331–335

```
333 Операция — Ar << Value
334 Возвращает true
```

<a id="sym-869784"></a>

## FDMXOptionalVector2D::operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 337 · function

```
FArchive & FDMXOptionalVector2D::operator <<(FArchive & Ar)
```

Границы Ctags · строки 337–341

```
339 Операция — Ar << Value
340 Возвращает Ar
```

<a id="sym-869785"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 343 · function

```
FArchive & operator <<(FArchive & Ar,FDMXOptionalVector2D & Struct)
```

Границы Ctags · строки 343–347

```
345 Операция — Ar << Struct.Value
346 Возвращает Ar
```

<a id="sym-869786"></a>

## FDMXOptionalTransform::Reset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 371 · function

```
void FDMXOptionalTransform::Reset()
```

Передаёт управление Value.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 371–371

```
371 Вызывает Value.Reset()
```

<a id="sym-869787"></a>

## FDMXOptionalTransform::IsSet

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 374 · function

```
bool FDMXOptionalTransform::IsSet() const
```

Возвращает результат Value.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–374

```
374 Возвращает Value.IsSet()
```

<a id="sym-869788"></a>

## FDMXOptionalTransform::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 377 · function

```
const FTransform & FDMXOptionalTransform::GetValue() const
```

Возвращает результат Value.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 377–377

```
377 Возвращает Value.GetValue()
```

<a id="sym-869789"></a>

## FDMXOptionalTransform::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 379 · function

```
const FDMXOptionalTransform & FDMXOptionalTransform::operator =(const FTransform & Transform)
```

Границы Ctags · строки 379–383

```
381 Записывает в Value значение Transform
382 Возвращает *this
```

<a id="sym-869790"></a>

## operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 385 · function

```
bool operator ==(const FDMXOptionalTransform & A,const FDMXOptionalTransform & B)
```

AST · строки 385–396

```
387 Объявляет — const bool bBothSet = A.Value.IsSet() && B.Value.IsSet();
388 Если (bBothSet)
390   Возвращает A.Value.GetValue().Equals(B.Value.GetValue(), 0.0)
392 Иначе
394   Возвращает A.Value.IsSet() == B.Value.IsSet()
```

<a id="sym-869791"></a>

## operator !=

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 398 · function

```
bool operator !=(const FDMXOptionalTransform & A,const FDMXOptionalTransform & B)
```

AST · строки 398–401

```
400 Возвращает !(A == B)
```

<a id="sym-869792"></a>

## FDMXOptionalTransform::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 403 · function

```
bool FDMXOptionalTransform::Serialize(FArchive & Ar)
```

AST · строки 403–407

```
405 Операция — Ar << Value
406 Возвращает true
```

<a id="sym-869793"></a>

## FDMXOptionalTransform::operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 409 · function

```
FArchive & FDMXOptionalTransform::operator <<(FArchive & Ar)
```

Границы Ctags · строки 409–413

```
411 Операция — Ar << Value
412 Возвращает Ar
```

<a id="sym-869794"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 415 · function

```
FArchive & operator <<(FArchive & Ar,FDMXOptionalTransform & Struct)
```

Границы Ctags · строки 415–419

```
417 Операция — Ar << Struct.Value
418 Возвращает Ar
```

<a id="sym-869795"></a>

## FDMXOptionalColorCIE1931::Reset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 443 · function

```
void FDMXOptionalColorCIE1931::Reset()
```

Передаёт управление Value.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 443–443

```
443 Вызывает Value.Reset()
```

<a id="sym-869796"></a>

## FDMXOptionalColorCIE1931::IsSet

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 446 · function

```
bool FDMXOptionalColorCIE1931::IsSet() const
```

Возвращает результат Value.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–446

```
446 Возвращает Value.IsSet()
```

<a id="sym-869797"></a>

## FDMXOptionalColorCIE1931::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 449 · function

```
const FDMXGDTFColorCIE1931xyY & FDMXOptionalColorCIE1931::GetValue() const
```

Возвращает результат Value.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 449–449

```
449 Возвращает Value.GetValue()
```

<a id="sym-869798"></a>

## FDMXOptionalColorCIE1931::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 451 · function

```
const FDMXOptionalColorCIE1931 & FDMXOptionalColorCIE1931::operator =(const FDMXGDTFColorCIE1931xyY & Transform)
```

Границы Ctags · строки 451–455

```
453 Записывает в Value значение Transform
454 Возвращает *this
```

<a id="sym-869799"></a>

## operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 457 · function

```
bool operator ==(const FDMXOptionalColorCIE1931 & A,const FDMXOptionalColorCIE1931 & B)
```

AST · строки 457–468

```
459 Объявляет — const bool bBothSet = A.Value.IsSet() && B.Value.IsSet();
460 Если (bBothSet)
462   Возвращает A.Value.GetValue() == B.Value.GetValue()
464 Иначе
466   Возвращает A.Value.IsSet() == B.Value.IsSet()
```

<a id="sym-869800"></a>

## operator !=

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 470 · function

```
bool operator !=(const FDMXOptionalColorCIE1931 & A,const FDMXOptionalColorCIE1931 & B)
```

AST · строки 470–473

```
472 Возвращает !(A == B)
```

<a id="sym-869801"></a>

## FDMXOptionalColorCIE1931::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 475 · function

```
bool FDMXOptionalColorCIE1931::Serialize(FArchive & Ar)
```

AST · строки 475–479

```
477 Операция — Ar << Value
478 Возвращает true
```

<a id="sym-869802"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 481 · function

```
FArchive & operator <<(FArchive & Ar,FDMXOptionalColorCIE1931 & Struct)
```

Границы Ctags · строки 481–485

```
483 Операция — Ar << Struct.Value
484 Возвращает Ar
```

<a id="sym-869803"></a>

## FDMXOptionalString::Reset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 509 · function

```
void FDMXOptionalString::Reset()
```

Передаёт управление Value.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 509–509

```
509 Вызывает Value.Reset()
```

<a id="sym-869804"></a>

## FDMXOptionalString::IsSet

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 512 · function

```
bool FDMXOptionalString::IsSet() const
```

Возвращает результат Value.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–512

```
512 Возвращает Value.IsSet()
```

<a id="sym-869805"></a>

## FDMXOptionalString::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 515 · function

```
const FString & FDMXOptionalString::GetValue() const
```

Возвращает результат Value.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 515–515

```
515 Возвращает Value.GetValue()
```

<a id="sym-869806"></a>

## FDMXOptionalString::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 517 · function

```
const FDMXOptionalString & FDMXOptionalString::operator =(const FString & Transform)
```

Границы Ctags · строки 517–521

```
519 Записывает в Value значение Transform
520 Возвращает *this
```

<a id="sym-869807"></a>

## operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 523 · function

```
bool operator ==(const FDMXOptionalString & A,const FDMXOptionalString & B)
```

AST · строки 523–534

```
525 Объявляет — const bool bBothSet = A.Value.IsSet() && B.Value.IsSet();
526 Если (bBothSet)
528   Возвращает A.Value.GetValue() == B.Value.GetValue()
530 Иначе
532   Возвращает A.Value.IsSet() == B.Value.IsSet()
```

<a id="sym-869808"></a>

## operator !=

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 536 · function

```
bool operator !=(const FDMXOptionalString & A,const FDMXOptionalString & B)
```

AST · строки 536–539

```
538 Возвращает !(A == B)
```

<a id="sym-869809"></a>

## FDMXOptionalString::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 541 · function

```
bool FDMXOptionalString::Serialize(FArchive & Ar)
```

AST · строки 541–545

```
543 Операция — Ar << Value
544 Возвращает true
```

<a id="sym-869810"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXOptionalTypes.h, строка 547 · function

```
FArchive & operator <<(FArchive & Ar,FDMXOptionalString & Struct)
```

Границы Ctags · строки 547–551

```
549 Операция — Ar << Struct.Value
550 Возвращает Ar
```

<a id="sym-869811"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXRuntimeLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogDMXRuntime,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-869812"></a>

## FDMXRuntimeUtils::ParseGDTFMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXRuntimeUtils.h, строка 20 · prototype

```
FDMXOptionalTransform FDMXRuntimeUtils::ParseGDTFMatrix(const FString & String)
```

[Разбор связанной реализации](symbols-0870.md#sym-869180)

Комментарий исходника

```
Parses a GDTF (or MVR) Transformation Matrix from a String. Result is optional and set if parsing succeeded.
```

<a id="sym-869813"></a>

## FDMXRuntimeUtils::ConvertTransformToGDTF4x3MatrixString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXRuntimeUtils.h, строка 23 · prototype

```
FString FDMXRuntimeUtils::ConvertTransformToGDTF4x3MatrixString(FTransform Transform)
```

[Разбор связанной реализации](symbols-0870.md#sym-869183)

Комментарий исходника

```
Converts a UE transform to a GDTF style string
```

<a id="sym-869814"></a>

## FDMXRuntimeUtils::GenerateUniqueNameFromExisting

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXRuntimeUtils.h, строка 34 · prototype

```
FString FDMXRuntimeUtils::GenerateUniqueNameFromExisting(const TSet<FString> & InExistingNames,FString InDesiredName,uint8 NumDigitsInPostfix=2,bool bAlwaysGeneratePostfix=false)
```

[Разбор связанной реализации](symbols-0870.md#sym-869184)

Комментарий исходника

```
Generates a unique name given a base one and a list of existing ones, by appending an index.

@param InExistingNames					Set of exiting names the new name should not be using.
@param InDesiredName						The desired Name. Note, desired name should not be empty (ensured). Generates 'New' if desired name is empty.
@param NumDigitsInPostfix (optional)		The min num digits to generate when appending a post fix.
@param bAlwaysGeneratePostfix (optional)	If true, always generates digits as postfix.
@return									Returns the unique name.
```

<a id="sym-869815"></a>

## FDMXRuntimeUtils::FindUniqueEntityName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXRuntimeUtils.h, строка 43 · prototype

```
FString FDMXRuntimeUtils::FindUniqueEntityName(const UDMXLibrary * InLibrary,TSubclassOf<UDMXEntity> InEntityClass,const FString & InBaseName=TEXT (""))
```

[Разбор связанной реализации](symbols-0870.md#sym-869190)

Комментарий исходника

```
Creates an unique name for an Entity from a specific type, using the type name as base.
@param InLibrary		The DMXLibrary object the entity will belong to.
@param InEntityClass	The class of the Entity, to check the name against others from same type.
@param InBaseName	Optional base name to use instead of the type name.
@return Unique name for an Entity amongst others from the same type.
```

<a id="sym-869816"></a>

## FDMXRuntimeUtils::GetNameAndIndexFromString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXRuntimeUtils.h, строка 53 · prototype

```
bool FDMXRuntimeUtils::GetNameAndIndexFromString(const FString & InString,FString & OutName,int32 & OutIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869192)

Комментарий исходника

```
Utility to separate a name from an index at the end.
@param InString	The string to be separated.
@param OutName	The string without an index at the end. White spaces and '_' are also removed.
@param OutIndex	Index that was separated from the name. If there was none, it's zero.
				Check the return value to know if there was an index on InString.
@return True if there was an index on InString.
```

<a id="sym-869817"></a>

## FDMXRuntimeUtils::MapToUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXRuntimeUtils.h, строка 62 · prototype

```
TMap<int32,TArray<UDMXEntityFixturePatch * >> FDMXRuntimeUtils::MapToUniverses(const TArray<UDMXEntityFixturePatch * > & AllPatches)
```

[Разбор связанной реализации](symbols-0870.md#sym-869193)

Комментарий исходника

```
Maps each patch to its universe.

@param AllPatches Patches to map

@return Key: universe Value: patches in universe with associated key
```

<a id="sym-869818"></a>

## FDMXRuntimeUtils::GenerateUniqueNameForImportFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXRuntimeUtils.h, строка 67 · prototype

```
FString FDMXRuntimeUtils::GenerateUniqueNameForImportFunction(TMap<FString,uint32> & OutPotentialFunctionNamesAndCount,const FString & InBaseName)
```

[Разбор связанной реализации](symbols-0870.md#sym-869194)

Комментарий исходника

```
Generates a unique name given a base one and a list of potential ones
```

<a id="sym-869819"></a>

## FDMXRuntimeUtils::PixelMappingDistributionSort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXRuntimeUtils.h, строка 78 · function

```
void FDMXRuntimeUtils::PixelMappingDistributionSort(EDMXPixelMappingDistribution InDistribution,int32 InNumXPanels,int32 InNumYPanels,const TArray<T> & InUnorderedList,TArray<T> & OutSortedList)
```

AST · строки 78–347

```
80 Если (InDistribution == EDMXPixelMappingDistribution::TopLeftToRight)
83   Записывает в OutSortedList значение InUnorderedList
85 Иначе
85   Если (InDistribution == EDMXPixelMappingDistribution::TopLeftToBottom)
87     Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
89       Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
91         Вызывает OutSortedList.Add(InUnorderedList[YIndex + XIndex * InNumYPanels])
95   Иначе
95     Если (InDistribution == EDMXPixelMappingDistribution::TopLeftToClockwise)
97       Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
99         Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
101           Если ((YIndex % 2) == 0)
103             Вызывает OutSortedList.Add(InUnorderedList[XIndex + YIndex * InNumXPanels])
105           Иначе
107             Вызывает OutSortedList.Add(InUnorderedList[((YIndex + 1) * InNumXPanels) - (XIndex + 1)])
112     Иначе
112       Если (InDistribution == EDMXPixelMappingDistribution::TopLeftToAntiClockwise)
114         Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
116           Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
118             Если ((XIndex % 2) == 0)
120               Вызывает OutSortedList.Add(InUnorderedList[YIndex + (XIndex * InNumYPanels)])
122             Иначе
124               Вызывает OutSortedList.Add(InUnorderedList[((XIndex + 1) * InNumYPanels) - (YIndex + 1)])
129       Иначе
129         Если (InDistribution == EDMXPixelMappingDistribution::TopRightToLeft)
131           Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
133             Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
135               Вызывает OutSortedList.Add(InUnorderedList[InNumXPanels - 1 - XIndex + YIndex * InNumXPanels])
139         Иначе
139           Если (InDistribution == EDMXPixelMappingDistribution::BottomLeftToTop)
141             Цикл — for (int32 YIndex = InNumYPanels - 1; YIndex >= 0; --YIndex)
143               Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
145                 Вызывает OutSortedList.Add(InUnorderedList[YIndex + XIndex * InNumYPanels])
149           Иначе
149             Если (InDistribution == EDMXPixelMappingDistribution::TopRightToAntiClockwise)
151               Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
153                 Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
155                   Если ((YIndex % 2) == 0)
157                     Вызывает OutSortedList.Add(InUnorderedList[(InNumXPanels - XIndex - 1) + (YIndex * InNumXPanels)])
159                   Иначе
161                     Вызывает OutSortedList.Add(InUnorderedList[XIndex + YIndex * InNumXPanels])
166             Иначе
166               Если (InDistribution == EDMXPixelMappingDistribution::BottomLeftToClockwise)
168                 Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
170                   Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
172                     Если ((XIndex % 2) == 0)
174                       Вызывает OutSortedList.Add(InUnorderedList[(InNumYPanels * (XIndex + 1)) - (YIndex + 1)])
176                     Иначе
178                       Вызывает OutSortedList.Add(InUnorderedList[YIndex + (XIndex * InNumYPanels)])
183               Иначе
183                 Если (InDistribution == EDMXPixelMappingDistribution::BottomLeftToRight)
185                   Цикл — for (int32 YIndex = InNumYPanels - 1; YIndex >= 0; --YIndex)
187                     Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
189                       Вызывает OutSortedList.Add(InUnorderedList[YIndex * InNumXPanels + XIndex])
193                 Иначе
193                   Если (InDistribution == EDMXPixelMappingDistribution::TopRightToBottom)
195                     Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
197                       Цикл — for (int32 XIndex = InNumXPanels - 1; XIndex >= 0; --XIndex)
199                         Вызывает OutSortedList.Add(InUnorderedList[YIndex + XIndex * InNumYPanels])
203                   Иначе
203                     Если (InDistribution == EDMXPixelMappingDistribution::BottomLeftAntiClockwise)
205                       Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
207                         Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
209                           Если ((InNumYPanels) % 2 == 0)
211                             Если ((YIndex % 2) == 0)
213                               Вызывает OutSortedList.Add(InUnorderedList[(InNumXPanels * InNumYPanels) - (YIndex * InNumXPanels) - (1 + XIndex)])
215                             Иначе
217                               Вызывает OutSortedList.Add(InUnorderedList[(InNumXPanels * InNumYPanels) - ((1 + YIndex) * InNumXPanels) + XIndex])
220                           Иначе
222                             Если ((YIndex % 2) == 0)
224                               Вызывает OutSortedList.Add(InUnorderedList[(InNumXPanels * InNumYPanels) - ((1 + YIndex) * InNumXPanels) + XIndex])
226                             Иначе
228                               Вызывает OutSortedList.Add(InUnorderedList[(InNumXPanels * InNumYPanels) - (YIndex * InNumXPanels) - (1 + XIndex)])
234                     Иначе
234                       Если (InDistribution == EDMXPixelMappingDistribution::TopRightToClockwise)
236                         Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
238                           Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
240                             Если ((InNumXPanels) % 2 == 0)
242                               Если ((XIndex % 2) == 0)
244                                 Вызывает OutSortedList.Add(InUnorderedList[((InNumXPanels - XIndex) * InNumYPanels) - (YIndex + 1)])
246                               Иначе
248                                 Вызывает OutSortedList.Add(InUnorderedList[((InNumXPanels - XIndex) * InNumYPanels) - (InNumYPanels - YIndex)])
251                             Иначе
253                               Если ((XIndex % 2) == 0)
255                                 Вызывает OutSortedList.Add(InUnorderedList[((InNumXPanels - XIndex) * InNumYPanels) - (InNumYPanels - YIndex)])
257                               Иначе
259                                 Вызывает OutSortedList.Add(InUnorderedList[((InNumXPanels - XIndex) * InNumYPanels) - (YIndex + 1)])
265                       Иначе
265                         Если (InDistribution == EDMXPixelMappingDistribution::BottomRightToLeft)
267                           Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
269                             Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
271                               Вызывает OutSortedList.Add(InUnorderedList[InNumXPanels * InNumYPanels - 1 - (XIndex + YIndex * InNumXPanels)])
275                         Иначе
275                           Если (InDistribution == EDMXPixelMappingDistribution::BottomRightToTop)
277                             Цикл — for (int32 YIndex = InNumYPanels - 1; YIndex >= 0; --YIndex)
279                               Цикл — for (int32 XIndex = InNumXPanels - 1; XIndex >= 0; --XIndex)
281                                 Вызывает OutSortedList.Add(InUnorderedList[YIndex + XIndex * InNumYPanels])
285                           Иначе
285                             Если (InDistribution == EDMXPixelMappingDistribution::BottomRightToClockwise)
287                               Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
289                                 Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
291                                   Если ((InNumYPanels) % 2 == 0)
293                                     Если ((YIndex % 2) == 0)
295                                       Вызывает OutSortedList.Add(InUnorderedList[(InNumXPanels * InNumYPanels) - ((1 + YIndex) * InNumXPanels) + XIndex])
297                                     Иначе
299                                       Вызывает OutSortedList.Add(InUnorderedList[(InNumXPanels * InNumYPanels) - (YIndex * InNumXPanels) - (1 + XIndex)])
302                                   Иначе
304                                     Если ((YIndex % 2) == 0)
306                                       Вызывает OutSortedList.Add(InUnorderedList[(InNumXPanels * InNumYPanels) - (YIndex * InNumXPanels) - (1 + XIndex)])
308                                     Иначе
310                                       Вызывает OutSortedList.Add(InUnorderedList[(InNumXPanels * InNumYPanels) - ((1 + YIndex) * InNumXPanels) + XIndex])
316                             Иначе
316                               Если (InDistribution == EDMXPixelMappingDistribution::BottomRightToAntiClockwise)
318                                 Цикл — for (int32 YIndex = 0; YIndex < InNumYPanels; ++YIndex)
320                                   Цикл — for (int32 XIndex = 0; XIndex < InNumXPanels; ++XIndex)
322                                     Если ((InNumXPanels) % 2 == 0)
324                                       Если ((XIndex % 2) == 0)
326                                         Вызывает OutSortedList.Add(InUnorderedList[(InNumXPanels * InNumYPanels) - ((XIndex + 1) * InNumYPanels) + YIndex])
328                                       Иначе
330                                         Вызывает OutSortedList.Add(InUnorderedList[(InNumYPanels * (InNumXPanels - XIndex)) - (YIndex + 1)])
333                                     Иначе
335                                       Если ((XIndex % 2) == 0)
337                                         Вызывает OutSortedList.Add(InUnorderedList[(InNumYPanels * (InNumXPanels - XIndex)) - (YIndex + 1)])
339                                       Иначе
341                                         Вызывает OutSortedList.Add(InUnorderedList[(InNumXPanels * InNumYPanels) - ((XIndex + 1) * InNumYPanels) + YIndex])
```

<a id="sym-869820"></a>

## FDMXRuntimeUtils::SerializeStructToString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXRuntimeUtils.h, строка 351 · function

```
TOptional<FString> FDMXRuntimeUtils::SerializeStructToString(const StructType & Struct)
```

AST · строки 351–370

```
353 Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
355 Вызывает FJsonObjectConverter::UStructToJsonObject(StructType::StaticStruct(), &Struct, RootJsonObject, 0, 0)
357 Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
358 Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
360 Объявляет — FString CopyStr;
361 Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
362 Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
364 Если (!CopyStr.IsEmpty())
366   Возвращает CopyStr
369 Возвращает TOptional<FString>()
```

<a id="sym-869821"></a>

## FDMXRuntimeUtils::FDMXRuntimeUtils

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXRuntimeUtils.h, строка 373 · prototype

```
FDMXRuntimeUtils::FDMXRuntimeUtils()
```

Явное объявление · строки 373–373

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-869822"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FProtocolReceivedDelegate,FDMXProtocolName,Protocol,int32,RemoteUniverse,const TArray<uint8> &,DMXBuffer)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FProtocolReceivedDelegate,FDMXProtocolName,Protocol,int32,RemoteUniverse,const TArray<uint8> &,DMXBuffer). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-869823"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDMXOnDMXLibraryAssetDelegate,UDMXLibrary *)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXOnDMXLibraryAssetDelegate,UDMXLibrary *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-869824"></a>

## UDMXSubsystem::ClearDMXBuffers

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 39 · prototype

```
void UDMXSubsystem::ClearDMXBuffers()
```

[Разбор связанной реализации](symbols-0870.md#sym-869196)

Комментарий исходника

```
Clears all buffered DMX data of Ports and Fixture Patches. 
Note, this function clears the buffers, it does not zero them out.
To reset to default or zero, see Fixture Patch members Send Default Values and Send Zero Values.
```

<a id="sym-869825"></a>

## UDMXSubsystem::SendDMX

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 44 · prototype

```
void UDMXSubsystem::SendDMX(UDMXEntityFixturePatch * FixturePatch,TMap<FDMXAttributeName,int32> AttributeMap,EDMXSendResult & OutResult)
```

[Разбор связанной реализации](symbols-0870.md#sym-869198)

Комментарий исходника

```
Send DMX using function names and integer values.
```

<a id="sym-869826"></a>

## UDMXSubsystem::SendDMXRaw

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 49 · prototype

```
void UDMXSubsystem::SendDMXRaw(FDMXProtocolName SelectedProtocol,int32 RemoteUniverse,TMap<int32,uint8> AddressValueMap,EDMXSendResult & OutResult)
```

[Разбор связанной реализации](symbols-0870.md#sym-869199)

Комментарий исходника

```
DEPRECATED 4.27
```

<a id="sym-869827"></a>

## UDMXSubsystem::SendDMXToOutputPort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 53 · prototype

```
void UDMXSubsystem::SendDMXToOutputPort(FDMXOutputPortReference OutputPortReference,TMap<int32,uint8> ChannelToValueMap,int32 LocalUniverse=1)
```

[Разбор связанной реализации](symbols-0870.md#sym-869200)

Комментарий исходника

```
Sends DMX via an Output Port.
```

<a id="sym-869828"></a>

## UDMXSubsystem::GetRawBuffer

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 58 · prototype

```
void UDMXSubsystem::GetRawBuffer(FDMXProtocolName SelectedProtocol,int32 RemoteUniverse,TArray<uint8> & DMXBuffer)
```

[Разбор связанной реализации](symbols-0870.md#sym-869202)

Комментарий исходника

```
DEPRECATED 4.27
```

<a id="sym-869829"></a>

## UDMXSubsystem::GetDMXDataFromInputPort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 62 · prototype

```
void UDMXSubsystem::GetDMXDataFromInputPort(FDMXInputPortReference InputPortReference,TArray<uint8> & DMXData,int32 LocalUniverse=1)
```

[Разбор связанной реализации](symbols-0870.md#sym-869203)

Комментарий исходника

```
Gets latest DMX Values from a DMX Universe of a DMX Input Port. If no DMX was received the resulting array will be empty.
```

<a id="sym-869830"></a>

## UDMXSubsystem::GetDMXDataFromOutputPort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 66 · prototype

```
void UDMXSubsystem::GetDMXDataFromOutputPort(FDMXOutputPortReference OutputPortReference,TArray<uint8> & DMXData,int32 LocalUniverse=1)
```

[Разбор связанной реализации](symbols-0870.md#sym-869205)

Комментарий исходника

```
Gets latest DMX Values from a DMX Universe of a DMX Output Port. If no DMX was received the resulting array will be empty.
```

<a id="sym-869831"></a>

## UDMXSubsystem::GetAllFixturesOfType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 70 · prototype

```
void UDMXSubsystem::GetAllFixturesOfType(const FDMXEntityFixtureTypeRef & FixtureType,TArray<UDMXEntityFixturePatch * > & OutResult)
```

[Разбор связанной реализации](symbols-0870.md#sym-869216)

Комментарий исходника

```
Return an array of Fixture Patches that use the provided Fixture Type.
```

<a id="sym-869832"></a>

## UDMXSubsystem::GetAllFixturesOfCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 74 · prototype

```
void UDMXSubsystem::GetAllFixturesOfCategory(const UDMXLibrary * DMXLibrary,FDMXFixtureCategory Category,TArray<UDMXEntityFixturePatch * > & OutResult)
```

[Разбор связанной реализации](symbols-0870.md#sym-869218)

Комментарий исходника

```
Return an array of Fixture Patches that use the provided category.
```

<a id="sym-869833"></a>

## UDMXSubsystem::GetAllFixturesInUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 78 · prototype

```
void UDMXSubsystem::GetAllFixturesInUniverse(const UDMXLibrary * DMXLibrary,int32 UniverseId,TArray<UDMXEntityFixturePatch * > & OutResult)
```

[Разбор связанной реализации](symbols-0870.md#sym-869220)

Комментарий исходника

```
Return an array of Fixture Patches that reside in the provided universe.
```

<a id="sym-869834"></a>

## UDMXSubsystem::GetFixtureAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 83 · prototype

```
void UDMXSubsystem::GetFixtureAttributes(const UDMXEntityFixturePatch * InFixturePatch,const TArray<uint8> & DMXBuffer,TMap<FDMXAttributeName,int32> & OutResult)
```

[Разбор связанной реализации](symbols-0870.md#sym-869222)

Комментарий исходника

```
Return a map with all DMX functions and their associated values provided DMX buffer and desired universe.
```

<a id="sym-869835"></a>

## UDMXSubsystem::GetAllFixturesWithTag

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 87 · prototype

```
TArray<UDMXEntityFixturePatch * > UDMXSubsystem::GetAllFixturesWithTag(const UDMXLibrary * DMXLibrary,FName CustomTag)
```

[Разбор связанной реализации](symbols-0870.md#sym-869232)

Комментарий исходника

```
Return an array of Fixture Patches that have the custom tag set.
```

<a id="sym-869836"></a>

## UDMXSubsystem::GetAllFixturesInLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 91 · prototype

```
TArray<UDMXEntityFixturePatch * > UDMXSubsystem::GetAllFixturesInLibrary(const UDMXLibrary * DMXLibrary)
```

[Разбор связанной реализации](symbols-0870.md#sym-869234)

Комментарий исходника

```
Return an array of Fixture Patches in the provided DMX Library.
```

<a id="sym-869837"></a>

## UDMXSubsystem::GetFixtureByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 95 · prototype

```
UDMXEntityFixturePatch * UDMXSubsystem::GetFixtureByName(const UDMXLibrary * DMXLibrary,const FString & Name)
```

[Разбор связанной реализации](symbols-0870.md#sym-869239)

Комментарий исходника

```
Return the Fixture Patch with given name or an invalid object if no Fixture Patch matches the name.
```

<a id="sym-869838"></a>

## UDMXSubsystem::GetAllFixtureTypesInLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 99 · prototype

```
TArray<UDMXEntityFixtureType * > UDMXSubsystem::GetAllFixtureTypesInLibrary(const UDMXLibrary * DMXLibrary)
```

[Разбор связанной реализации](symbols-0870.md#sym-869240)

Комментарий исходника

```
Returns all Fixture Types in a DMX Library.
```

<a id="sym-869839"></a>

## UDMXSubsystem::GetFixtureTypeByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 103 · prototype

```
UDMXEntityFixtureType * UDMXSubsystem::GetFixtureTypeByName(const UDMXLibrary * DMXLibrary,const FString & Name)
```

[Разбор связанной реализации](symbols-0870.md#sym-869242)

Комментарий исходника

```
Return the Fixture Type with provided name or an invalid object if no Fixture Type matches the name.
```

<a id="sym-869840"></a>

## UDMXSubsystem::GetAllUniversesInController

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 108 · prototype

```
void UDMXSubsystem::GetAllUniversesInController(const UDMXLibrary * DMXLibrary,FString ControllerName,TArray<int32> & OutResult)
```

[Разбор связанной реализации](symbols-0870.md#sym-869244)

Комментарий исходника

```
DEPRECATED 4.27
```

<a id="sym-869841"></a>

## UDMXSubsystem::GetAllControllersInLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 113 · prototype

```
TArray<UDMXEntityController * > UDMXSubsystem::GetAllControllersInLibrary(const UDMXLibrary * DMXLibrary)
```

[Разбор связанной реализации](symbols-0870.md#sym-869243)

Комментарий исходника

```
DEPRECATED 4.27
```

<a id="sym-869842"></a>

## UDMXSubsystem::GetControllerByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 118 · prototype

```
UDMXEntityController * UDMXSubsystem::GetControllerByName(const UDMXLibrary * DMXLibrary,const FString & Name)
```

[Разбор связанной реализации](symbols-0870.md#sym-869245)

Комментарий исходника

```
DEPRECATED 4.27
```

<a id="sym-869843"></a>

## UDMXSubsystem::GetAllDMXLibraries

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 122 · prototype

```
TArray<UDMXLibrary * > UDMXSubsystem::GetAllDMXLibraries()
```

[Разбор связанной реализации](symbols-0870.md#sym-869246)

Комментарий исходника

```
DEPRECATED 5.5, instead use 'Load All DMX Libraries Synchronous'
```

<a id="sym-869844"></a>

## UDMXSubsystem::LoadDMXLibrariesSynchronous

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 126 · prototype

```
TArray<UDMXLibrary * > UDMXSubsystem::LoadDMXLibrariesSynchronous() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869247)

Комментарий исходника

```
Loads all DMX Libraries in this project synchronous, returns an array of DMX Libraries
```

<a id="sym-869845"></a>

## UDMXSubsystem::GetDMXLibraries

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 130 · prototype

```
TArray<TSoftObjectPtr<UDMXLibrary>> UDMXSubsystem::GetDMXLibraries() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869250)

Комментарий исходника

```
Gets all DMX Libraries in this project, returns an array of Soft Object References to the DMX Libraries without loading them.
```

<a id="sym-869846"></a>

## UDMXSubsystem::BytesToInt

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 141 · prototype

```
int32 UDMXSubsystem::BytesToInt(const TArray<uint8> & Bytes,bool bUseLSB=false) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869253)

Комментарий исходника

```
Converts consecutive DMX channel values to a signed 32bit integer value.

@param Bytes				The byte array that is converted to a normalized value. Up to 3 bytes (24 bits) are supported.
@param bUseLSB			When true, the byte array is interpreted in little endian format (least significant byte first) otherwise big endian.

@return					The signed 32bit integer value.
```

<a id="sym-869847"></a>

## UDMXSubsystem::BytesToNormalizedValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 152 · prototype

```
float UDMXSubsystem::BytesToNormalizedValue(const TArray<uint8> & Bytes,bool bUseLSB=false) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869254)

Комментарий исходника

```
Converts consecutive DMX channel values to a normalized value.

@param Bytes				The byte array that is converted to a normalized value. Up to 4 bytes (32 bits) are supported.
@param bUseLSB			When true, the byte array is returned in little endian format (least significant byte first) otherwise big endian.

@return					The normalized value.
```

<a id="sym-869848"></a>

## UDMXSubsystem::NormalizedValueToBytes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 163 · prototype

```
void UDMXSubsystem::NormalizedValueToBytes(float InValue,EDMXFixtureSignalFormat InSignalFormat,TArray<uint8> & Bytes,bool bUseLSB=false) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869255)

Комментарий исходника

```
Converts a normalized value to an array of DMX channel values.

@param InValue			The normalized floating point value in the range of 0.0 - 1.0. Other values get clamped.
@param InSignalFormat	Specifies the resolution of the resulting byte array, hence the precision of resulting data (e.g. 0-65535 for 16bit).
@param Bytes				The resulting byte array.
@param bUseLSB			When true, the byte array is returned in little endian format (least significant byte first) otherwise big endian.
```

<a id="sym-869849"></a>

## UDMXSubsystem::IntValueToBytes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 174 · prototype

```
void UDMXSubsystem::IntValueToBytes(int32 InValue,EDMXFixtureSignalFormat InSignalFormat,TArray<uint8> & Bytes,bool bUseLSB=false)
```

[Разбор связанной реализации](symbols-0870.md#sym-869256)

Комментарий исходника

```
Converts a signed 32bit integer value to an array of DMX channel values.

@param InValue			The signed 32bit integer value. The value range depends on the signal format. Excess values get clamped.
@param InSignalFormat	Specifies the resolution of the resulting byte array, hence the precision of resulting data (e.g. 0-65535 for 16bit).
@param Bytes				The resulting byte array.
@param bUseLSB			When true, the byte array is returned in little endian format (least significant byte first) otherwise big endian.
```

<a id="sym-869850"></a>

## UDMXSubsystem::IntToNormalizedValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 185 · prototype

```
float UDMXSubsystem::IntToNormalizedValue(int32 InValue,EDMXFixtureSignalFormat InSignalFormat) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869257)

Комментарий исходника

```
Converts a signed 32bit integer value to a normalized value.

@param InValue			The signed 32bit integer value. The value range depends on the signal format (e.g. 0-65535 for 16bit). Excess values get clamped.
@param bUseLSB			When true, the byte array is returned in little endian format (least significant byte first) otherwise big endian.
 
@return					The normalized value.
```

<a id="sym-869851"></a>

## UDMXSubsystem::GetNormalizedAttributeValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 194 · prototype

```
float UDMXSubsystem::GetNormalizedAttributeValue(UDMXEntityFixturePatch * InFixturePatch,FDMXAttributeName InFunctionAttribute,int32 InValue) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869258)

Комментарий исходника

```
Return the normalized value of an Int value from a Fixture Patch function.
@return	The normalized value of the passed in Int using the Function's signal format.
		-1.0 if the Function is not found in the Fixture Patch.
```

<a id="sym-869852"></a>

## UDMXSubsystem::GetFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 203 · prototype

```
UDMXEntityFixtureType * UDMXSubsystem::GetFixtureType(FDMXEntityFixtureTypeRef InFixtureType)
```

[Разбор связанной реализации](symbols-0870.md#sym-869223)

Комментарий исходника

```
Gets the Fixture Type from a Fixture Type Reference.

@param	InFixtureType		Can be used to set the Fixture Type of the reference.
@return						The referenced Fixture Type or nullptr if no valid Fixture Type is referenced.
```

<a id="sym-869853"></a>

## UDMXSubsystem::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 212 · prototype

```
UDMXEntityFixturePatch * UDMXSubsystem::GetFixturePatch(FDMXEntityFixturePatchRef InFixturePatch)
```

[Разбор связанной реализации](symbols-0870.md#sym-869224)

Комментарий исходника

```
Gets the Fixture Patch from a Fixture Patch Reference.

@param	InFixturePatch		Can be used to set the referenced Fixture Patch of the reference.
@return						The referenced Fixture Patch or nullptr if no valid Fixture Patch is referenced.
```

<a id="sym-869854"></a>

## UDMXSubsystem::GetFunctionsMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 221 · prototype

```
bool UDMXSubsystem::GetFunctionsMap(UDMXEntityFixturePatch * InFixturePatch,TMap<FDMXAttributeName,int32> & OutAttributesMap)
```

[Разбор связанной реализации](symbols-0870.md#sym-869225)

Комментарий исходника

```
Gets a function map based on you active mode from FixturePatch
@param	InFixturePatch Selected Patch
@param	OutAttributesMap Function and Channel value output map
@return	True if outputting was successfully
```

<a id="sym-869855"></a>

## UDMXSubsystem::GetFunctionsMapForPatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 232 · prototype

```
bool UDMXSubsystem::GetFunctionsMapForPatch(UDMXEntityFixturePatch * InFixturePatch,TMap<FDMXAttributeName,int32> & OutAttributesMap)
```

[Разбор связанной реализации](symbols-0870.md#sym-869226)

Комментарий исходника

```
Gets a function map based on you active mode from FixturePatch, but instead of passing a Protocol as parameters, it looks for
the first Protocol found in the Patch's universe and use that one
@param	InFixturePatch Selected Patch
@param	OutAttributesMap Function and Channel value output map
@return	True if outputting was successfully
```

<a id="sym-869856"></a>

## UDMXSubsystem::GetFunctionsValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 241 · prototype

```
int32 UDMXSubsystem::GetFunctionsValue(const FName FunctionAttributeName,const TMap<FDMXAttributeName,int32> & InAttributesMap)
```

[Разбор связанной реализации](symbols-0870.md#sym-869227)

Комментарий исходника

```
Gets function channel value by input function name
@param	InName Looking fixture function name
@param	InAttributesMap Function and Channel value input map
@return	Function channel value
```

<a id="sym-869857"></a>

## UDMXSubsystem::PatchIsOfSelectedType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 251 · prototype

```
bool UDMXSubsystem::PatchIsOfSelectedType(UDMXEntityFixturePatch * InFixturePatch,FString RefTypeValue)
```

[Разбор связанной реализации](symbols-0870.md#sym-869228)

Комментарий исходника

```
Returns true if a Fixture Patch is of a given FixtureType

@param	InFixturePatch Fixture Patch to check
@param	RefTypeValue a FixtureTypeRef to check against the Fixture Patch.
@return	Returns true if the Fixture Patch matches the Fixture Type.
```

<a id="sym-869858"></a>

## UDMXSubsystem::GetDMXSubsystem_Pure

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 255 · prototype

```
UDMXSubsystem * UDMXSubsystem::GetDMXSubsystem_Pure()
```

[Разбор связанной реализации](symbols-0870.md#sym-869230)

Комментарий исходника

```
Get the DMX Subsystem, pure.
```

<a id="sym-869859"></a>

## UDMXSubsystem::GetDMXSubsystem_Callable

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 259 · prototype

```
UDMXSubsystem * UDMXSubsystem::GetDMXSubsystem_Callable()
```

[Разбор связанной реализации](symbols-0870.md#sym-869231)

Комментарий исходника

```
Get the DMX Subsystem, callable.
```

<a id="sym-869860"></a>

## UDMXSubsystem::GetAttributeLabel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 268 · prototype

```
FName UDMXSubsystem::GetAttributeLabel(FDMXAttributeName AttributeName)
```

[Разбор связанной реализации](symbols-0870.md#sym-869229)

Комментарий исходника

```
Gets the FName of an Attribute Name.

@param AttributeName		The Attribute Name struct.
@return					The name of the Attribute
```

<a id="sym-869861"></a>

## UDMXSubsystem::SetMatrixCellValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 277 · prototype

```
bool UDMXSubsystem::SetMatrixCellValue(UDMXEntityFixturePatch * FixturePatch,FIntPoint Coordinate,FDMXAttributeName Attribute,int32 Value)
```

[Разбор связанной реализации](symbols-0870.md#sym-869207)

Комментарий исходника

```
Set DMX Cell value using matrix coordinates.
```

<a id="sym-869862"></a>

## UDMXSubsystem::GetMatrixCellValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 282 · prototype

```
bool UDMXSubsystem::GetMatrixCellValue(UDMXEntityFixturePatch * FixturePatch,FIntPoint Coordinate,TMap<FDMXAttributeName,int32> & AttributeValueMap)
```

[Разбор связанной реализации](symbols-0870.md#sym-869208)

Комментарий исходника

```
Get DMX Cell value using matrix coordinates.
```

<a id="sym-869863"></a>

## UDMXSubsystem::GetMatrixCellChannelsRelative

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 287 · prototype

```
bool UDMXSubsystem::GetMatrixCellChannelsRelative(UDMXEntityFixturePatch * FixturePatch,FIntPoint Coordinate,TMap<FDMXAttributeName,int32> & AttributeChannelMap)
```

[Разбор связанной реализации](symbols-0870.md#sym-869209)

Комментарий исходника

```
Gets the starting channel of each cell attribute at given coordinate, relative to the Starting Channel of the patch.
```

<a id="sym-869864"></a>

## UDMXSubsystem::GetMatrixCellChannelsAbsolute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 292 · prototype

```
bool UDMXSubsystem::GetMatrixCellChannelsAbsolute(UDMXEntityFixturePatch * FixturePatch,FIntPoint Coordinate,TMap<FDMXAttributeName,int32> & AttributeChannelMap)
```

[Разбор связанной реализации](symbols-0870.md#sym-869210)

Комментарий исходника

```
Gets the absolute starting channel of each cell attribute at given coordinate
```

<a id="sym-869865"></a>

## UDMXSubsystem::GetMatrixProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 297 · prototype

```
bool UDMXSubsystem::GetMatrixProperties(UDMXEntityFixturePatch * FixturePatch,FDMXFixtureMatrix & MatrixProperties)
```

[Разбор связанной реализации](symbols-0870.md#sym-869211)

Комментарий исходника

```
Get Matrix Fixture properties
```

<a id="sym-869866"></a>

## UDMXSubsystem::GetCellAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 302 · prototype

```
bool UDMXSubsystem::GetCellAttributes(UDMXEntityFixturePatch * FixturePatch,TArray<FDMXAttributeName> & CellAttributes)
```

[Разбор связанной реализации](symbols-0870.md#sym-869212)

Комментарий исходника

```
Get all attributes for the Fixture Patch.
```

<a id="sym-869867"></a>

## UDMXSubsystem::GetMatrixCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 307 · prototype

```
bool UDMXSubsystem::GetMatrixCell(UDMXEntityFixturePatch * FixturePatch,FIntPoint Coordinate,FDMXCell & Cell)
```

[Разбор связанной реализации](symbols-0870.md#sym-869213)

Комментарий исходника

```
Get data for single cell.
```

<a id="sym-869868"></a>

## UDMXSubsystem::GetAllMatrixCells

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 312 · prototype

```
bool UDMXSubsystem::GetAllMatrixCells(UDMXEntityFixturePatch * FixturePatch,TArray<FDMXCell> & Cells)
```

[Разбор связанной реализации](symbols-0870.md#sym-869214)

Комментарий исходника

```
Get array of all cells and associated data.
```

<a id="sym-869869"></a>

## UDMXSubsystem::PixelMappingDistributionSort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXSubsystem.h, строка 316 · prototype

```
void UDMXSubsystem::PixelMappingDistributionSort(EDMXPixelMappingDistribution InDistribution,int32 InNumXPanels,int32 InNumYPanels,const TArray<int32> & InUnorderedList,TArray<int32> & OutSortedList)
```

[Разбор связанной реализации](symbols-0870.md#sym-869215)

Комментарий исходника

```
Sort an array according to the selected distribution pattern.
```

<a id="sym-869870"></a>

## FDMXByteArray64::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXTypes.h, строка 33 · function

```
const FDMXByteArray64 & FDMXByteArray64::operator =(const FDMXByteArray64 & Rhs)
```

Границы Ctags · строки 33–37

```
35 Записывает в ByteArray значение Rhs.ByteArray
36 Возвращает *this
```

<a id="sym-869871"></a>

## FDMXByteArray64::operator =

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXTypes.h, строка 38 · function

```
const FDMXByteArray64 & FDMXByteArray64::operator =(const TArray64<uint8> & Rhs)
```

Границы Ctags · строки 38–42

```
40 Записывает в ByteArray значение Rhs
41 Возвращает *this
```

<a id="sym-869872"></a>

## operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXTypes.h, строка 44 · function

```
bool operator ==(const FDMXByteArray64 & A,const FDMXByteArray64 & B)
```

Результат определяет оператор == для левого операнда A.ByteArray и правого операнда B.ByteArray.

AST · строки 44–47

```
46 Возвращает A.ByteArray == B.ByteArray
```

<a id="sym-869873"></a>

## operator !=

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXTypes.h, строка 49 · function

```
bool operator !=(const FDMXByteArray64 & A,const FDMXByteArray64 & B)
```

AST · строки 49–52

```
51 Возвращает !(A == B)
```

<a id="sym-869874"></a>

## FDMXByteArray64::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXTypes.h, строка 54 · function

```
bool FDMXByteArray64::Serialize(FArchive & Ar)
```

AST · строки 54–58

```
56 Операция — Ar << ByteArray
57 Возвращает true
```

<a id="sym-869875"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/DMXTypes.h, строка 60 · function

```
FArchive & operator <<(FArchive & Ar,FDMXByteArray64 & Struct)
```

Границы Ctags · строки 60–64

```
62 Операция — Ar << Struct.ByteArray
63 Возвращает Ar
```

<a id="sym-869876"></a>

## UDMXComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 28 · prototype

```
UDMXComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FDMXComponentFixturePatchReceivedSignature,UDMXEntityFixturePatch *,FixturePatch,const FDMXNormalizedAttributeValueMap &,ValuePerAttribute)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXComponentFixturePatchReceivedSignature,UDMXEntityFixturePatch *,FixturePatch,const FDMXNormalizedAttributeValueMap &,ValuePerAttribute). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-869877"></a>

## UDMXComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 29 · prototype

```
UDMXComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FDMXOnDMXComponentTickSignature,float,DeltaTime)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXOnDMXComponentTickSignature,float,DeltaTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-869878"></a>

## UDMXComponent::UDMXComponent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 32 · prototype

```
UDMXComponent::UDMXComponent()
```

[Разбор связанной реализации](symbols-0870.md#sym-869259)

<a id="sym-869879"></a>

## UDMXComponent::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 48 · prototype

```
UDMXEntityFixturePatch * UDMXComponent::GetFixturePatch() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869260)

Комментарий исходника

```
Gets the fixture patch used in the component
```

<a id="sym-869880"></a>

## UDMXComponent::SetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 52 · prototype

```
void UDMXComponent::SetFixturePatch(UDMXEntityFixturePatch * InFixturePatch)
```

[Разбор связанной реализации](symbols-0870.md#sym-869261)

Комментарий исходника

```
Sets the fixture patch used in the component
```

<a id="sym-869881"></a>

## UDMXComponent::SetReceiveDMXFromPatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 56 · prototype

```
void UDMXComponent::SetReceiveDMXFromPatch(bool bReceive)
```

[Разбор связанной реализации](symbols-0870.md#sym-869262)

Комментарий исходника

```
Sets whether the component receives dmx from the patch. Note, this is saved with the component when called in editor.
```

<a id="sym-869882"></a>

## UDMXComponent::OnFixturePatchReceivedDMX

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 64 · prototype

```
void UDMXComponent::OnFixturePatchReceivedDMX(UDMXEntityFixturePatch * FixturePatch,const FDMXNormalizedAttributeValueMap & NormalizedValuePerAttribute)
```

[Разбор связанной реализации](symbols-0870.md#sym-869263)

Комментарий исходника

```
Called when the fixture patch received DMX
```

<a id="sym-869883"></a>

## UDMXComponent::SetupReceiveDMXBinding

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 67 · prototype

```
void UDMXComponent::SetupReceiveDMXBinding()
```

[Разбор связанной реализации](symbols-0870.md#sym-869264)

Комментарий исходника

```
Sets up binding for receiving depending on the patch's and the component's properties
```

<a id="sym-869884"></a>

## UDMXComponent::UpdateTickEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 70 · prototype

```
void UDMXComponent::UpdateTickEnabled()
```

[Разбор связанной реализации](symbols-0870.md#sym-869266)

Комментарий исходника

```
Enables or disables the component tick depending of it being required for the OnDXMComponentTick function
```

<a id="sym-869885"></a>

## UDMXComponent::OnRegister

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 77 · prototype

```
void UDMXComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0870.md#sym-869267)

Комментарий исходника

```
~Begin UActorComponent interface
```

<a id="sym-869886"></a>

## UDMXComponent::BeginPlay

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 78 · prototype

```
void UDMXComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0870.md#sym-869268)

<a id="sym-869887"></a>

## UDMXComponent::TickComponent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 79 · prototype

```
void UDMXComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0870.md#sym-869269)

<a id="sym-869888"></a>

## UDMXComponent::DestroyComponent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 80 · prototype

```
void UDMXComponent::DestroyComponent(bool bPromoteChildren)
```

[Разбор связанной реализации](symbols-0870.md#sym-869270)

<a id="sym-869889"></a>

## UDMXComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 83 · prototype

```
void UDMXComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0870.md#sym-869271)

<a id="sym-869890"></a>

## UDMXComponent::OnAllFixturePatchesReceiveDMXInEditorEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 88 · prototype

```
void UDMXComponent::OnAllFixturePatchesReceiveDMXInEditorEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0870.md#sym-869272)

Комментарий исходника

```
Called when receive DMX in Editor was enabled or disabled for DMX Components (via DMXProtocolSettings)
```

<a id="sym-869891"></a>

## UDMXComponent::OnFixturePatchPropertiesChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Game/DMXComponent.h, строка 91 · prototype

```
void UDMXComponent::OnFixturePatchPropertiesChanged(const UDMXEntityFixturePatch * FixturePatch)
```

[Разбор связанной реализации](symbols-0870.md#sym-869273)

Комментарий исходника

```
Called when the fixture patch changed. Can be editor only as we only want to update the component tick
```

<a id="sym-869892"></a>

## UDMXEntity::UDMXEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 28 · prototype

```
UDMXEntity::UDMXEntity()
```

[Разбор связанной реализации](symbols-0870.md#sym-869274)

Комментарий исходника

```
Constructor, for default objects only
```

<a id="sym-869893"></a>

## UDMXEntity::UDMXEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 31 · prototype

```
UDMXEntity::UDMXEntity(UDMXLibrary * InParentLibrary)
```

Комментарий исходника

```
Constructor that specifies the outer Library
```

<a id="sym-869894"></a>

## UDMXEntity::PostInitProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 34 · prototype

```
void UDMXEntity::PostInitProperties()
```

[Разбор связанной реализации](symbols-0870.md#sym-869275)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-869895"></a>

## UDMXEntity::Destroy

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 38 · prototype

```
void UDMXEntity::Destroy()
```

[Разбор связанной реализации](symbols-0870.md#sym-869276)

Комментарий исходника

```
Destroys the Entity
```

<a id="sym-869896"></a>

## UDMXEntity::GetDisplayName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 41 · prototype

```
FString UDMXEntity::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869277)

Комментарий исходника

```
Returns the entity name to be used in UI elements
```

<a id="sym-869897"></a>

## UDMXEntity::SetName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 44 · prototype

```
void UDMXEntity::SetName(const FString & InNewName)
```

[Разбор связанной реализации](symbols-0870.md#sym-869278)

Комментарий исходника

```
Updates this Entity's name and the UI friendly display name
```

<a id="sym-869898"></a>

## UDMXEntity::IsValidEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 51 · function

```
bool UDMXEntity::IsValidEntity(FText & OutReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-869899"></a>

## UDMXEntity::IsValidEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 57 · function

```
bool UDMXEntity::IsValidEntity() const
```

AST · строки 57–61

```
59 Объявляет — FText OutReason = FText::GetEmpty();
60 Возвращает IsValidEntity(OutReason)
```

<a id="sym-869900"></a>

## UDMXEntity::SetParentLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 64 · prototype

```
void UDMXEntity::SetParentLibrary(UDMXLibrary * InParent)
```

[Разбор связанной реализации](symbols-0870.md#sym-869279)

Комментарий исходника

```
Sets the DMX Library of the entity
```

<a id="sym-869901"></a>

## UDMXEntity::GetParentLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 67 · function

```
UDMXLibrary * UDMXEntity::GetParentLibrary() const
```

Возвращает результат ParentLibrary.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает ParentLibrary.Get()
```

<a id="sym-869902"></a>

## UDMXEntity::GetID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 70 · function

```
const FGuid & UDMXEntity::GetID() const
```

Границы Ctags · строки 70–70

```
70 Возвращает Id
```

<a id="sym-869903"></a>

## UDMXEntity::RefreshID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 73 · prototype

```
void UDMXEntity::RefreshID()
```

[Разбор связанной реализации](symbols-0870.md#sym-869280)

Комментарий исходника

```
Used by DMX Library to resolve ID conflicts among entities
```

<a id="sym-869904"></a>

## UDMXEntity::ReplicateID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntity.h, строка 76 · prototype

```
void UDMXEntity::ReplicateID(UDMXEntity * Other)
```

[Разбор связанной реализации](symbols-0870.md#sym-869281)

Комментарий исходника

```
Copy another Entity's ID. Used when copying, to not lose the original Entity's reference
```

<a id="sym-869905"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 25 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDMXOnFixturePatchChangedDelegate,const UDMXEntityFixturePatch *)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXOnFixturePatchChangedDelegate,const UDMXEntityFixturePatch *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-869906"></a>

## UDMXEntityFixturePatch::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 79 · prototype

```
UDMXEntityFixturePatch::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FDMXOnFixturePatchReceivedDMXDelegate,UDMXEntityFixturePatch *,FixturePatch,const FDMXNormalizedAttributeValueMap &,ValuePerAttribute)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXOnFixturePatchReceivedDMXDelegate,UDMXEntityFixturePatch *,FixturePatch,const FDMXNormalizedAttributeValueMap &,ValuePerAttribute). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-869907"></a>

## UDMXEntityFixturePatch::UDMXEntityFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 84 · prototype

```
UDMXEntityFixturePatch::UDMXEntityFixturePatch()
```

[Разбор связанной реализации](symbols-0870.md#sym-869283)

<a id="sym-869908"></a>

## UDMXEntityFixturePatch::CreateFixturePatchInLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 88 · prototype

```
UDMXEntityFixturePatch * UDMXEntityFixturePatch::CreateFixturePatchInLibrary(FDMXEntityFixturePatchConstructionParams ConstructionParams,const FString & DesiredName=TEXT (""),bool bMarkDMXLibraryDirty=true)
```

[Разбор связанной реализации](symbols-0870.md#sym-869284)

Комментарий исходника

```
Creates a new Fixture Patch in the DMX Library using the specified Fixture Type
```

<a id="sym-869909"></a>

## UDMXEntityFixturePatch::RemoveFixturePatchFromLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 92 · prototype

```
void UDMXEntityFixturePatch::RemoveFixturePatchFromLibrary(FDMXEntityFixturePatchRef FixturePatchRef)
```

[Разбор связанной реализации](symbols-0870.md#sym-869288)

Комментарий исходника

```
Removes a fixture patch from the DMX Library
```

<a id="sym-869910"></a>

## UDMXEntityFixturePatch::Modify

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 96 · prototype

```
bool UDMXEntityFixturePatch::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0870.md#sym-869289)

<a id="sym-869911"></a>

## UDMXEntityFixturePatch::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 99 · prototype

```
void UDMXEntityFixturePatch::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0870.md#sym-869290)

<a id="sym-869912"></a>

## UDMXEntityFixturePatch::PostInitProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 100 · prototype

```
void UDMXEntityFixturePatch::PostInitProperties()
```

[Разбор связанной реализации](symbols-0870.md#sym-869291)

<a id="sym-869913"></a>

## UDMXEntityFixturePatch::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 101 · prototype

```
void UDMXEntityFixturePatch::PostLoad()
```

[Разбор связанной реализации](symbols-0870.md#sym-869292)

<a id="sym-869914"></a>

## UDMXEntityFixturePatch::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 104 · prototype

```
void UDMXEntityFixturePatch::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0870.md#sym-869293)

<a id="sym-869915"></a>

## UDMXEntityFixturePatch::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 105 · prototype

```
void UDMXEntityFixturePatch::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0870.md#sym-869294)

<a id="sym-869916"></a>

## UDMXEntityFixturePatch::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 110 · prototype

```
void UDMXEntityFixturePatch::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0870.md#sym-869295)

Комментарий исходника

```
~Begin FTickableGameObject interface
```

<a id="sym-869917"></a>

## UDMXEntityFixturePatch::IsTickable

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 111 · prototype

```
bool UDMXEntityFixturePatch::IsTickable() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869296)

<a id="sym-869918"></a>

## UDMXEntityFixturePatch::IsTickableInEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 112 · prototype

```
bool UDMXEntityFixturePatch::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869297)

<a id="sym-869919"></a>

## UDMXEntityFixturePatch::GetTickableTickType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 113 · prototype

```
ETickableTickType UDMXEntityFixturePatch::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869298)

<a id="sym-869920"></a>

## UDMXEntityFixturePatch::GetStatId

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 114 · prototype

```
TStatId UDMXEntityFixturePatch::GetStatId() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869299)

<a id="sym-869921"></a>

## UDMXEntityFixturePatch::GetOnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 119 · prototype

```
FDMXOnFixturePatchChangedDelegate & UDMXEntityFixturePatch::GetOnFixturePatchChanged()
```

[Разбор связанной реализации](symbols-0870.md#sym-869300)

Комментарий исходника

```
Returns a delegate that is and should be broadcast whenever a Fixture Type changed
```

<a id="sym-869922"></a>

## UDMXEntityFixturePatch::SendDMX

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 123 · prototype

```
void UDMXEntityFixturePatch::SendDMX(TMap<FDMXAttributeName,int32> AttributeMap)
```

[Разбор связанной реализации](symbols-0870.md#sym-869301)

Комментарий исходника

```
Send DMX using attribute names and integer values.
```

<a id="sym-869923"></a>

## UDMXEntityFixturePatch::SendDefaultValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 130 · prototype

```
void UDMXEntityFixturePatch::SendDefaultValues()
```

[Разбор связанной реализации](symbols-0870.md#sym-869302)

Комментарий исходника

```
Sends the default value for all attributes, including matrix attributes. 
Note, calls will not be considered by the DMX Conflict Monitor.
```

<a id="sym-869924"></a>

## UDMXEntityFixturePatch::SendZeroValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 137 · prototype

```
void UDMXEntityFixturePatch::SendZeroValues()
```

[Разбор связанной реализации](symbols-0870.md#sym-869303)

Комментарий исходника

```
Sends zeroes for all attributes, including matrix attributes.
Note, calls will not be considered by the DMX Conflict Monitor.
```

<a id="sym-869925"></a>

## UDMXEntityFixturePatch::RebuildCache

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 143 · prototype

```
void UDMXEntityFixturePatch::RebuildCache()
```

[Разбор связанной реализации](symbols-0870.md#sym-869304)

Комментарий исходника

```
Rebuilds the cache. Should be called when relevant properties, for example the starting channel changed. 
This will not clear cached DMX data.
```

<a id="sym-869926"></a>

## UDMXEntityFixturePatch::GetLastReceivedDMXSignal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 146 · function

```
const FDMXSignalSharedPtr & UDMXEntityFixturePatch::GetLastReceivedDMXSignal() const
```

Границы Ctags · строки 146–146

```
146 Возвращает LastDMXSignal
```

<a id="sym-869927"></a>

## UDMXEntityFixturePatch::UpdateCache

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 167 · prototype

```
bool UDMXEntityFixturePatch::UpdateCache()
```

[Разбор связанной реализации](symbols-0870.md#sym-869305)

Комментарий исходника

```
Updates the cache. Returns true if the values got updated (if the values changed)
```

<a id="sym-869928"></a>

## UDMXEntityFixturePatch::IsValidEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 177 · prototype

```
bool UDMXEntityFixturePatch::IsValidEntity(FText & OutReason) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869306)

Комментарий исходника

```
~ Begin UDMXEntity Interface
```

<a id="sym-869929"></a>

## UDMXEntityFixturePatch::ValidateActiveMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 181 · prototype

```
void UDMXEntityFixturePatch::ValidateActiveMode()
```

[Разбор связанной реализации](symbols-0870.md#sym-869307)

Комментарий исходника

```
Called from Fixture Type to keep ActiveMode in valid range when Modes are removed from the Type
```

<a id="sym-869930"></a>

## UDMXEntityFixturePatch::GetActiveMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 184 · prototype

```
const FDMXFixtureMode * UDMXEntityFixturePatch::GetActiveMode() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869308)

Комментарий исходника

```
Returns the active mode, or nullptr if there is no valid active mode
```

<a id="sym-869931"></a>

## UDMXEntityFixturePatch::GetFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 187 · function

```
UDMXEntityFixtureType * UDMXEntityFixturePatch::GetFixtureType() const
```

AST · строки 187–187

```
187 Возвращает ParentFixtureTypeTemplate
```

<a id="sym-869932"></a>

## UDMXEntityFixturePatch::SetFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 191 · prototype

```
void UDMXEntityFixturePatch::SetFixtureType(UDMXEntityFixtureType * NewFixtureType)
```

[Разбор связанной реализации](symbols-0870.md#sym-869309)

Комментарий исходника

```
Sets the fixture type this is using
```

<a id="sym-869933"></a>

## UDMXEntityFixturePatch::GetUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 194 · function

```
int32 UDMXEntityFixturePatch::GetUniverseID() const
```

AST · строки 194–194

```
194 Возвращает UniverseID
```

<a id="sym-869934"></a>

## UDMXEntityFixturePatch::SetUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 198 · prototype

```
void UDMXEntityFixturePatch::SetUniverseID(int32 NewUniverseID)
```

[Разбор связанной реализации](symbols-0870.md#sym-869310)

Комментарий исходника

```
Sets the Universe ID of the patch
```

<a id="sym-869935"></a>

## UDMXEntityFixturePatch::SetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 202 · prototype

```
void UDMXEntityFixturePatch::SetStartingChannel(int32 NewStartingChannel)
```

[Разбор связанной реализации](symbols-0870.md#sym-869311)

Комментарий исходника

```
Sets the starting channel of the Fixture Patch.
```

<a id="sym-869936"></a>

## UDMXEntityFixturePatch::GetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 206 · function

```
int32 UDMXEntityFixturePatch::GetStartingChannel() const
```

AST · строки 206–206

```
206 Возвращает StartingChannel
```

<a id="sym-869937"></a>

## UDMXEntityFixturePatch::GetChannelSpan

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 210 · prototype

```
int32 UDMXEntityFixturePatch::GetChannelSpan() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869312)

Комментарий исходника

```
Returns the number of channels this Patch occupies with the Fixture functions from its Active Mode or 0 if the patch has no valid Active Mode
```

<a id="sym-869938"></a>

## UDMXEntityFixturePatch::GetEndingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 214 · prototype

```
int32 UDMXEntityFixturePatch::GetEndingChannel() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869313)

Комментарий исходника

```
Returns the last channel of the patch
```

<a id="sym-869939"></a>

## UDMXEntityFixturePatch::SetActiveModeIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 217 · prototype

```
bool UDMXEntityFixturePatch::SetActiveModeIndex(int32 NewActiveModeIndex)
```

[Разбор связанной реализации](symbols-0870.md#sym-869314)

Комментарий исходника

```
Sets the index of the Mode the Patch uses from its Fixture Type
```

<a id="sym-869940"></a>

## UDMXEntityFixturePatch::GetActiveModeIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 220 · function

```
int32 UDMXEntityFixturePatch::GetActiveModeIndex() const
```

AST · строки 220–220

```
220 Возвращает ActiveMode
```

<a id="sym-869941"></a>

## UDMXEntityFixturePatch::GetCustomTags

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 223 · function

```
const TArray<FName> & UDMXEntityFixturePatch::GetCustomTags() const
```

Границы Ctags · строки 223–223

```
223 Возвращает CustomTags
```

<a id="sym-869942"></a>

## UDMXEntityFixturePatch::GetMVRFixtureUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 226 · function

```
const FGuid & UDMXEntityFixturePatch::GetMVRFixtureUUID() const
```

Границы Ctags · строки 226–226

```
226 Возвращает MVRFixtureUUID
```

<a id="sym-869943"></a>

## UDMXEntityFixturePatch::GetFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 229 · function

```
int32 UDMXEntityFixturePatch::GetFixtureID() const
```

AST · строки 229–229

```
229 Возвращает FixtureID
```

<a id="sym-869944"></a>

## UDMXEntityFixturePatch::GenerateFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 235 · prototype

```
void UDMXEntityFixturePatch::GenerateFixtureID(int32 DesiredFixtureID=-1)
```

[Разбор связанной реализации](symbols-0870.md#sym-869315)

Комментарий исходника

```
Generates a unique Fixture ID for this patch. 
If DesiredFixtureID is > 0, tries to use this fixture ID, generates a unique one if the desired Fixture ID was already in use.
```

<a id="sym-869945"></a>

## UDMXEntityFixturePatch::FindFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 242 · prototype

```
bool UDMXEntityFixturePatch::FindFixtureID(int32 & OutFixtureID) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869318)

Комментарий исходника

```
Tries to find the fixture ID of the patch. Looks up the general scene description resulting in a relatively slow operation. 
Returns false if the patch has no fixture ID could be found, typically the case when the patch is no valid MVR Fixture.
```

<a id="sym-869946"></a>

## UDMXEntityFixturePatch::SetDefaultTransform

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 250 · function

```
void UDMXEntityFixturePatch::SetDefaultTransform(const FTransform & NewDefaultTransform)
```

Выполняет присваивание DefaultTransform из NewDefaultTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–250

```
250 Записывает в DefaultTransform значение NewDefaultTransform
```

<a id="sym-869947"></a>

## UDMXEntityFixturePatch::GetDefaultTransform

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 257 · function

```
const FTransform & UDMXEntityFixturePatch::GetDefaultTransform() const
```

Границы Ctags · строки 257–257

```
257 Возвращает DefaultTransform
```

<a id="sym-869948"></a>

## UDMXEntityFixturePatch::GetUniverseIDPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 260 · function

```
FName UDMXEntityFixturePatch::GetUniverseIDPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXEntityFixturePatch, UniverseID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает GET_MEMBER_NAME_CHECKED(UDMXEntityFixturePatch, UniverseID)
```

<a id="sym-869949"></a>

## UDMXEntityFixturePatch::GetParentFixtureTypeTemplatePropertyNameChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 261 · function

```
FName UDMXEntityFixturePatch::GetParentFixtureTypeTemplatePropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXEntityFixturePatch, ParentFixtureTypeTemplate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает GET_MEMBER_NAME_CHECKED(UDMXEntityFixturePatch, ParentFixtureTypeTemplate)
```

<a id="sym-869950"></a>

## UDMXEntityFixturePatch::GetActiveModePropertyNameChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 262 · function

```
FName UDMXEntityFixturePatch::GetActiveModePropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXEntityFixturePatch, ActiveMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает GET_MEMBER_NAME_CHECKED(UDMXEntityFixturePatch, ActiveMode)
```

<a id="sym-869951"></a>

## UDMXEntityFixturePatch::GetDefaultTransformPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 263 · function

```
FName UDMXEntityFixturePatch::GetDefaultTransformPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXEntityFixturePatch, DefaultTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает GET_MEMBER_NAME_CHECKED(UDMXEntityFixturePatch, DefaultTransform)
```

<a id="sym-869952"></a>

## UDMXEntityFixturePatch::GetMVRFixtureUUIDPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 264 · function

```
FName UDMXEntityFixturePatch::GetMVRFixtureUUIDPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXEntityFixturePatch, MVRFixtureUUID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает GET_MEMBER_NAME_CHECKED(UDMXEntityFixturePatch, MVRFixtureUUID)
```

<a id="sym-869953"></a>

## UDMXEntityFixturePatch::GetFixtureIDPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 265 · function

```
FName UDMXEntityFixturePatch::GetFixtureIDPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXEntityFixturePatch, FixtureID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает GET_MEMBER_NAME_CHECKED(UDMXEntityFixturePatch, FixtureID)
```

<a id="sym-869954"></a>

## UDMXEntityFixturePatch::GetStartingChannelPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 266 · function

```
FName UDMXEntityFixturePatch::GetStartingChannelPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXEntityFixturePatch, StartingChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает GET_MEMBER_NAME_CHECKED(UDMXEntityFixturePatch, StartingChannel)
```

<a id="sym-869955"></a>

## UDMXEntityFixturePatch::GetRemoteUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 344 · prototype

```
int32 UDMXEntityFixturePatch::GetRemoteUniverse() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869319)

Комментарий исходника

```
DEPRECATED 4.27
```

<a id="sym-869956"></a>

## UDMXEntityFixturePatch::GetAllAttributesInActiveMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 352 · prototype

```
TArray<FDMXAttributeName> UDMXEntityFixturePatch::GetAllAttributesInActiveMode() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869320)

Комментарий исходника

```
Returns an array of attributes for the currently active mode.
Attributes outside the Active Mode's channel span range are ignored.
```

<a id="sym-869957"></a>

## UDMXEntityFixturePatch::GetAttributeFunctionsMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 359 · prototype

```
TMap<FDMXAttributeName,FDMXFixtureFunction> UDMXEntityFixturePatch::GetAttributeFunctionsMap() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869321)

Комментарий исходника

```
Returns a map of attributes and function names.
Attributes outside the Active Mode's channel span range are ignored.
```

<a id="sym-869958"></a>

## UDMXEntityFixturePatch::GetAttributeDefaultMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 366 · prototype

```
TMap<FDMXAttributeName,int32> UDMXEntityFixturePatch::GetAttributeDefaultMap() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869322)

Комментарий исходника

```
Returns a map of function names and default values.
Functions outside the Active Mode's channel span range are ignored.
```

<a id="sym-869959"></a>

## UDMXEntityFixturePatch::GetAttributeChannelAssignments

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 370 · prototype

```
TMap<FDMXAttributeName,int32> UDMXEntityFixturePatch::GetAttributeChannelAssignments() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869323)

Комментарий исходника

```
Returns a map of Attributes and their assigned channels
```

<a id="sym-869960"></a>

## UDMXEntityFixturePatch::GetAttributeSignalFormats

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 374 · prototype

```
TMap<FDMXAttributeName,EDMXFixtureSignalFormat> UDMXEntityFixturePatch::GetAttributeSignalFormats() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869324)

Комментарий исходника

```
Returns a map of function names and their Data Types.
```

<a id="sym-869961"></a>

## UDMXEntityFixturePatch::ConvertRawMapToAttributeMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 379 · prototype

```
TMap<FDMXAttributeName,int32> UDMXEntityFixturePatch::ConvertRawMapToAttributeMap(const TMap<int32,uint8> & RawMap) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869325)

Комментарий исходника

```
DEPRECATED 4.27
```

<a id="sym-869962"></a>

## UDMXEntityFixturePatch::ConvertAttributeMapToRawMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 383 · prototype

```
TMap<int32,uint8> UDMXEntityFixturePatch::ConvertAttributeMapToRawMap(const TMap<FDMXAttributeName,int32> & FunctionMap) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869326)

Комментарий исходника

```
Converts a map of Attribute Names with their DMX values to a map of DMX channels and with their DMX Values.
```

<a id="sym-869963"></a>

## UDMXEntityFixturePatch::IsMapValid

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 387 · prototype

```
bool UDMXEntityFixturePatch::IsMapValid(const TMap<FDMXAttributeName,int32> & FunctionMap) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869328)

Комментарий исходника

```
Returns true if the Fixture Patch contains all Attributes in an Attribute Name to DMX Value Map.
```

<a id="sym-869964"></a>

## UDMXEntityFixturePatch::ContainsAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 391 · prototype

```
bool UDMXEntityFixturePatch::ContainsAttribute(FDMXAttributeName FunctionAttribute) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869330)

Комментарий исходника

```
Returns true if the Fixture Patch contains the specified attribute and can use it to send and receive DMX
```

<a id="sym-869965"></a>

## UDMXEntityFixturePatch::ConvertToValidMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 395 · prototype

```
TMap<FDMXAttributeName,int32> UDMXEntityFixturePatch::ConvertToValidMap(const TMap<FDMXAttributeName,int32> & FunctionMap) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869332)

Комментарий исходника

```
Removes any Attribute Name that can not be sent or received by a Fixture Patch from an Attribute Name to DMX Value Map
```

<a id="sym-869966"></a>

## UDMXEntityFixturePatch::GetRelevantControllers

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 400 · prototype

```
TArray<UDMXEntityController * > UDMXEntityFixturePatch::GetRelevantControllers() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869334)

Комментарий исходника

```
DEPRECATED 4.27
```

<a id="sym-869967"></a>

## UDMXEntityFixturePatch::IsInControllerRange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 405 · function

```
bool UDMXEntityFixturePatch::IsInControllerRange(const UDMXEntityController * InController) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 405–405

```
405 Возвращает false
```

<a id="sym-869968"></a>

## UDMXEntityFixturePatch::IsInControllersRange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 410 · function

```
bool UDMXEntityFixturePatch::IsInControllersRange(const TArray<UDMXEntityController * > & InControllers) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 410–410

```
410 Возвращает false
```

<a id="sym-869969"></a>

## UDMXEntityFixturePatch::GetAttributeFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 420 · prototype

```
const FDMXFixtureFunction * UDMXEntityFixturePatch::GetAttributeFunction(const FDMXAttributeName & Attribute) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869335)

Комментарий исходника

```
Returns the function currently mapped to the passed in Attribute, if any.
If no function is mapped to it, returns nullptr.

@param Attribute The attribute name to search for.
@return			The function mapped to the passed in Attribute or nullptr
				if no function is mapped to it.
```

<a id="sym-869970"></a>

## UDMXEntityFixturePatch::GetAttributeValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 430 · prototype

```
int32 UDMXEntityFixturePatch::GetAttributeValue(FDMXAttributeName Attribute,bool & bSuccess)
```

[Разбор связанной реализации](symbols-0870.md#sym-869337)

Комментарий исходника

```
Retrieves the value of an Attribute. Will fail and return 0 if the Attribute doesn't exist.

@param Attribute	The Attribute to try to get the value from.
@param bSuccess	Whether the Attribute was found in this Fixture Patch
@return			The value of the Function mapped to the selected Attribute, if found.
```

<a id="sym-869971"></a>

## UDMXEntityFixturePatch::GetNormalizedAttributeValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 440 · prototype

```
float UDMXEntityFixturePatch::GetNormalizedAttributeValue(FDMXAttributeName Attribute,bool & bSuccess)
```

[Разбор связанной реализации](symbols-0870.md#sym-869338)

Комментарий исходника

```
Retrieves the normalized value of an Attribute. Will fail and return 0 if the Attribute doesn't exist.

@param Attribute	The Attribute to try to get the value from.
@param bSuccess	Whether the Attribute was found in this Fixture Patch
@return			The value of the Function mapped to the selected Attribute, if found.
```

<a id="sym-869972"></a>

## UDMXEntityFixturePatch::GetAttributesValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 445 · prototype

```
void UDMXEntityFixturePatch::GetAttributesValues(TMap<FDMXAttributeName,int32> & AttributesValues)
```

[Разбор связанной реализации](symbols-0870.md#sym-869339)

Комментарий исходника

```
DEPRECATED 5.5, renamed to GetAttributeValues.
```

<a id="sym-869973"></a>

## UDMXEntityFixturePatch::GetAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 453 · prototype

```
void UDMXEntityFixturePatch::GetAttributeValues(TMap<FDMXAttributeName,int32> & AttributeValues)
```

[Разбор связанной реализации](symbols-0870.md#sym-869340)

Комментарий исходника

```
Returns the value of each attribute, or zero if no value was ever received.

@param AttributesValues	Out: Resulting map of Attributes with their values
```

<a id="sym-869974"></a>

## UDMXEntityFixturePatch::GetNormalizedAttributesValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 457 · prototype

```
void UDMXEntityFixturePatch::GetNormalizedAttributesValues(FDMXNormalizedAttributeValueMap & NormalizedAttributeValues)
```

[Разбор связанной реализации](symbols-0870.md#sym-869341)

Комментарий исходника

```
DEPRECATED 5.5, renamed to GetNormalizedAttributeValues.
```

<a id="sym-869975"></a>

## UDMXEntityFixturePatch::GetNormalizedAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 465 · prototype

```
void UDMXEntityFixturePatch::GetNormalizedAttributeValues(FDMXNormalizedAttributeValueMap & NormalizedAttributesValues)
```

[Разбор связанной реализации](symbols-0870.md#sym-869342)

Комментарий исходника

```
Returns the normalized value of each attribute, or zero if no value was ever received.

@param AttributesValues	Out: Resulting map of Attributes with their normalized values
```

<a id="sym-869976"></a>

## UDMXEntityFixturePatch::SendMatrixCellValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 469 · prototype

```
bool UDMXEntityFixturePatch::SendMatrixCellValue(const FIntPoint & CellCoordinate,const FDMXAttributeName & Attribute,int32 Value)
```

[Разбор связанной реализации](symbols-0870.md#sym-869343)

Комментарий исходника

```
Sends the DMX value of the Attribute to specified matrix coordinates
```

<a id="sym-869977"></a>

## UDMXEntityFixturePatch::SendMatrixCellValueWithAttributeMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 474 · prototype

```
bool UDMXEntityFixturePatch::SendMatrixCellValueWithAttributeMap(const FIntPoint & CellCoordinate,const FDMXAttributeName & Attribute,int32 Value,const TMap<FDMXAttributeName,int32> & InAttributeNameChannelMap)
```

[Разбор связанной реализации](symbols-0870.md#sym-869344)

Комментарий исходника

```
Sends the DMX value of the Attribute to specified matrix coordinates with given Attribute Name Channel Map
```

<a id="sym-869978"></a>

## UDMXEntityFixturePatch::SendNormalizedMatrixCellValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 478 · prototype

```
bool UDMXEntityFixturePatch::SendNormalizedMatrixCellValue(const FIntPoint & CellCoordinate,const FDMXAttributeName & Attribute,float RelativeValue)
```

[Разбор связанной реализации](symbols-0870.md#sym-869345)

Комментарий исходника

```
Maps the normalized value to the Attribute's full value range and sends it to specified matrix coordinates
```

<a id="sym-869979"></a>

## UDMXEntityFixturePatch::GetMatrixCellValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 482 · prototype

```
bool UDMXEntityFixturePatch::GetMatrixCellValues(const FIntPoint & CellCoordinate,TMap<FDMXAttributeName,int32> & ValuePerAttribute)
```

[Разбор связанной реализации](symbols-0870.md#sym-869347)

Комментарий исходника

```
Gets the DMX Cell value using matrix coordinates
```

<a id="sym-869980"></a>

## UDMXEntityFixturePatch::GetNormalizedMatrixCellValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 486 · prototype

```
bool UDMXEntityFixturePatch::GetNormalizedMatrixCellValues(const FIntPoint & CellCoordinate,TMap<FDMXAttributeName,float> & NormalizedValuePerAttribute)
```

[Разбор связанной реализации](symbols-0870.md#sym-869348)

Комментарий исходника

```
Gets the DMX Cell value using matrix coordinates.
```

<a id="sym-869981"></a>

## UDMXEntityFixturePatch::GetMatrixCellChannelsRelative

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 490 · prototype

```
bool UDMXEntityFixturePatch::GetMatrixCellChannelsRelative(const FIntPoint & CellCoordinate,TMap<FDMXAttributeName,int32> & AttributeChannelMap)
```

[Разбор связанной реализации](symbols-0870.md#sym-869349)

Комментарий исходника

```
Gets the starting channel of each cell attribute at given coordinate, relative to the Starting Channel of the patch.
```

<a id="sym-869982"></a>

## UDMXEntityFixturePatch::GetMatrixCellChannelsAbsolute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 494 · prototype

```
bool UDMXEntityFixturePatch::GetMatrixCellChannelsAbsolute(const FIntPoint & CellCoordinate,TMap<FDMXAttributeName,int32> & AttributeChannelMap)
```

[Разбор связанной реализации](symbols-0870.md#sym-869350)

Комментарий исходника

```
Gets the absolute starting channel of each cell attribute at given coordinate
```

<a id="sym-869983"></a>

## UDMXEntityFixturePatch::GetMatrixCellChannelsAbsoluteWithValidation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 498 · prototype

```
bool UDMXEntityFixturePatch::GetMatrixCellChannelsAbsoluteWithValidation(const FIntPoint & InCellCoordinate,TMap<FDMXAttributeName,int32> & OutAttributeChannelMap)
```

[Разбор связанной реализации](symbols-0870.md#sym-869351)

Комментарий исходника

```
Validates and gets the absolute starting channel of each cell attribute at given coordinate
```

<a id="sym-869984"></a>

## UDMXEntityFixturePatch::GetMatrixProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 502 · prototype

```
bool UDMXEntityFixturePatch::GetMatrixProperties(FDMXFixtureMatrix & MatrixProperties) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869352)

Комментарий исходника

```
Gets the Matrix Fixture properties, returns false if the patch is not using a matrix fixture
```

<a id="sym-869985"></a>

## UDMXEntityFixturePatch::GetCellAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 506 · prototype

```
bool UDMXEntityFixturePatch::GetCellAttributes(TArray<FDMXAttributeName> & CellAttributes)
```

[Разбор связанной реализации](symbols-0870.md#sym-869353)

Комментарий исходника

```
Gets all attributes names of a cell
```

<a id="sym-869986"></a>

## UDMXEntityFixturePatch::GetMatrixCell

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 510 · prototype

```
bool UDMXEntityFixturePatch::GetMatrixCell(const FIntPoint & CellCoordinate,FDMXCell & Cell)
```

[Разбор связанной реализации](symbols-0870.md#sym-869354)

Комментарий исходника

```
Gets the cell corresponding to the passed in coordinate
```

<a id="sym-869987"></a>

## UDMXEntityFixturePatch::GetAllMatrixCells

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 514 · prototype

```
bool UDMXEntityFixturePatch::GetAllMatrixCells(TArray<FDMXCell> & Cells)
```

[Разбор связанной реализации](symbols-0870.md#sym-869355)

Комментарий исходника

```
Gets all matrix cells
```

<a id="sym-869988"></a>

## UDMXEntityFixturePatch::SendResetDataToAllAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 521 · prototype

```
void UDMXEntityFixturePatch::SendResetDataToAllAttributes(bool bUseDefaultValues)
```

[Разбор связанной реализации](symbols-0870.md#sym-869356)

Комментарий исходника

```
Sends reset data to all channels. If bUseDefaultValues is true, sends default values. If it's false it sends zeroes.
Note, this call will not raise send DMX traces.
```

<a id="sym-869989"></a>

## UDMXEntityFixturePatch::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 524 · prototype

```
void UDMXEntityFixturePatch::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0870.md#sym-869357)

Комментарий исходника

```
Called when a Fixture Type changed
```

<a id="sym-869990"></a>

## UDMXEntityFixturePatch::GetFixtureMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 527 · prototype

```
const FDMXFixtureMatrix * UDMXEntityFixturePatch::GetFixtureMatrix() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869358)

Комментарий исходника

```
Tries to access the FixtureMatrix config of this patch and logs issues. Returns the matrix of nullptr if it isn't valid.
```

<a id="sym-869991"></a>

## UDMXEntityFixturePatch::AreCoordinatesValid

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatch.h, строка 530 · prototype

```
bool UDMXEntityFixturePatch::AreCoordinatesValid(const FDMXFixtureMatrix & FixtureMatrix,const FIntPoint & Coordinate,bool bLogged=true)
```

[Разбор связанной реализации](symbols-0870.md#sym-869359)

Комментарий исходника

```
Returns true if the specified coordinates are valid for the specified matrix
```

<a id="sym-869992"></a>

## FDMXEntityFixturePatchCache::FDMXEntityFixturePatchCache

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 23 · prototype

```
FDMXEntityFixturePatchCache::FDMXEntityFixturePatchCache()
```

[Разбор связанной реализации](symbols-0870.md#sym-869360)

Комментарий исходника

```
Default constructor
```

<a id="sym-869993"></a>

## FDMXEntityFixturePatchCache::FDMXEntityFixturePatchCache

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 32 · prototype

```
FDMXEntityFixturePatchCache::FDMXEntityFixturePatchCache(int32 InStartingChannel,const FDMXFixtureMode * InActiveModePtr,const FDMXFixtureMatrix * InFixtureMatrixPtr)
```

[Разбор связанной реализации](symbols-0870.md#sym-869361)

Комментарий исходника

```
Constructs the cache. Arguments are used to determine what's cached.

@Param InStartingChannel		The Starting Channel of the patch.
@Param InActiveModePtr		Pointer to the Active Mode of the patch, or nullptr if no Active Mode is available.
@Param InFixtureMatrixPtr	Pointer to the fixture matrix of the patch, or nullptr if no Fixture Matrix is available
```

<a id="sym-869994"></a>

## FDMXEntityFixturePatchCache::HasValidProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 35 · function

```
bool FDMXEntityFixturePatchCache::HasValidProperties() const
```

AST · строки 35–35

```
35 Возвращает bValid
```

<a id="sym-869995"></a>

## FDMXEntityFixturePatchCache::IsFixtureMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 38 · function

```
bool FDMXEntityFixturePatchCache::IsFixtureMatrix() const
```

AST · строки 38–38

```
38 Возвращает bFixtureMatrix
```

<a id="sym-869996"></a>

## FDMXEntityFixturePatchCache::InputDMXSignal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 45 · prototype

```
bool FDMXEntityFixturePatchCache::InputDMXSignal(const FDMXSignalSharedPtr & DMXSignal)
```

[Разбор связанной реализации](symbols-0870.md#sym-869364)

Комментарий исходника

```
Inputs a signal into the cache. Returns true if cached data changed.
```

<a id="sym-869997"></a>

## FDMXEntityFixturePatchCache::Reset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 48 · prototype

```
void FDMXEntityFixturePatchCache::Reset()
```

[Разбор связанной реализации](symbols-0870.md#sym-869365)

Комментарий исходника

```
Resets cached data
```

<a id="sym-869998"></a>

## FDMXEntityFixturePatchCache::Modulate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 51 · prototype

```
void FDMXEntityFixturePatchCache::Modulate(UDMXEntityFixturePatch * FixturePatch,UDMXModulator * Modulator)
```

[Разбор связанной реализации](symbols-0870.md#sym-869366)

Комментарий исходника

```
Applies the modulator to the cache
```

<a id="sym-869999"></a>

## FDMXEntityFixturePatchCache::GetRawAttributeValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 57 · prototype

```
const int32 * FDMXEntityFixturePatchCache::GetRawAttributeValue(const FDMXAttributeName & AttributeName) const
```

[Разбор связанной реализации](symbols-0870.md#sym-869367)

Комментарий исходника

```
Returns the raw attribute value for the specified Attribute Name. Returns nullptr if the attribute cannot be found.
```

<a id="sym-870000"></a>

## FDMXEntityFixturePatchCache::GetAllRawAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/Public/Library/DMXEntityFixturePatchCache.h, строка 60 · prototype

```
const TMap<FDMXAttributeName,int32> * FDMXEntityFixturePatchCache::GetAllRawAttributeValues() const
```

[Разбор связанной реализации](symbols-0870.md#sym-869368)

Комментарий исходника

```
Returns all raw attribute values. Returns nullptr if there is no data
```

