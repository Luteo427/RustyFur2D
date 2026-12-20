# Записи 360001–361000

[По модулям](README.md) · [Предыдущий том](symbols-0360.md) · [Следующий том](symbols-0362.md)

<a id="sym-360001"></a>

## UWorkspaceFactory::FactoryCreateNew

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceFactory.cpp, строка 58 · function

```
UObject * UWorkspaceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 58–70

```
60 Объявляет — UWorkspace* NewWorkspace = NewObject<UWorkspace>(InParent, Class, Name, Flags | RF_Public | RF_Standalone | RF_Transactional | RF_LoadCompleted);
61 Вызывает ensureMsgf(SchemaClass != nullptr, TEXT("UWorkspaceFactory requires a valid Schema Class"))
62 Записывает в NewWorkspace->SchemaClass значение SchemaClass
63 Записывает в NewWorkspace->Guid значение FGuid::NewGuid()
66 Объявляет — UPackage* Package = NewWorkspace->GetOutermost();
67 Вызывает Package->SetPackageFlags(Package->GetPackageFlags() | PKG_EditorOnly)
69 Возвращает NewWorkspace
```

<a id="sym-360002"></a>

## UE::Workspace::FWorkspaceGroupOutlinerItemDetails::~FWorkspaceGroupOutlinerItemDetails

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceGroupItemDetails.h, строка 16 · prototype

```
UE::Workspace::FWorkspaceGroupOutlinerItemDetails::~FWorkspaceGroupOutlinerItemDetails()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-360003"></a>

## UE::Workspace::FWorkspaceGroupOutlinerItemDetails::GetDisplayString

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceGroupItemDetails.h, строка 18 · function

```
FString UE::Workspace::FWorkspaceGroupOutlinerItemDetails::GetDisplayString(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 18–22

```
20 Объявляет — const FWorkspaceOutlinerGroupItemData& Data = Export.GetData().Get<FWorkspaceOutlinerGroupItemData>();
21 Возвращает Data.GroupName
```

<a id="sym-360004"></a>

## UE::Workspace::FWorkspaceGroupOutlinerItemDetails::HandleSelected

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceGroupItemDetails.h, строка 24 · function

```
bool UE::Workspace::FWorkspaceGroupOutlinerItemDetails::HandleSelected(const FToolMenuContext & ToolMenuContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-360005"></a>

## UE::Workspace::FWorkspaceGroupOutlinerItemDetails::GetItemIcon

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceGroupItemDetails.h, строка 26 · function

```
const FSlateBrush * UE::Workspace::FWorkspaceGroupOutlinerItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 26–30

```
28 Объявляет — const FWorkspaceOutlinerGroupItemData& Data = Export.GetData().Get<FWorkspaceOutlinerGroupItemData>();
29 Возвращает &Data.GroupIcon
```

<a id="sym-360006"></a>

## UE::Workspace::FWorkspaceGroupOutlinerItemDetails::IsExpandedByDefault

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceGroupItemDetails.h, строка 32 · function

```
bool UE::Workspace::FWorkspaceGroupOutlinerItemDetails::IsExpandedByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-360007"></a>

## UWorkspaceState::UWorkspaceState

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceState.cpp, строка 16 · function

```
UWorkspaceState::UWorkspaceState()
```

AST · строки 16–23

```
18 Если (!HasAnyFlags(RF_ClassDefaultObject))
20   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
21   Вызывает AssetRegistry.OnAssetRenamed().AddUObject(this, &UWorkspaceState::HandleAssetRenamed)
```

<a id="sym-360008"></a>

## UWorkspaceState::GetWorkspacePath

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceState.cpp, строка 25 · function

```
FString UWorkspaceState::GetWorkspacePath(const UWorkspace * InWorkspace)
```

AST · строки 25–34

```
28 Объявляет — TStringBuilder<512> PathBuilder;
29 Вызывает PathBuilder.Append(FPaths::ProjectSavedDir())
30 Вызывает PathBuilder.Append(TEXT("Config/Workspace/"))
31 Вызывает InWorkspace->Guid.AppendString(PathBuilder)
32 Вызывает PathBuilder.Append(TEXT(".json"))
33 Возвращает PathBuilder.ToString()
```

<a id="sym-360009"></a>

## UWorkspaceState::SaveToJson

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceState.cpp, строка 36 · function

```
void UWorkspaceState::SaveToJson(const UWorkspace * InWorkspace)
```

AST · строки 36–47

```
39 Записывает в WorkspacePath значение FSoftObjectPath(InWorkspace)
41 Объявляет — FString String;
42 Объявляет — const FString FileName = GetWorkspacePath(InWorkspace);
43 Если (FJsonObjectConverter::UStructToJsonObjectString(StaticClass(), this, String))
45   Вызывает FFileHelper::SaveStringToFile(String, *FileName)
```

<a id="sym-360010"></a>

## UWorkspaceState::LoadFromJson

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceState.cpp, строка 49 · function

```
void UWorkspaceState::LoadFromJson(const UWorkspace * InWorkspace)
```

AST · строки 49–60

```
51 Объявляет — FString String;
52 Объявляет — const FString FileName = GetWorkspacePath(InWorkspace);
53 Если (FFileHelper::LoadFileToString(String, *FileName))
55   Вызывает FJsonObjectConverter::JsonObjectStringToUStruct<UWorkspaceState>(String, this)
59 Записывает в WorkspacePath значение FSoftObjectPath(InWorkspace)
```

<a id="sym-360011"></a>

## UWorkspaceState::HandleAssetRenamed

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceState.cpp, строка 62 · function

```
void UWorkspaceState::HandleAssetRenamed(const FAssetData & InAssetData,const FString & InOldName)
```

AST · строки 62–75

```
64 Объявляет — const FSoftObjectPath OldPath(*InOldName);
67 Перебор — for(TInstancedStruct<FWorkspaceDocumentState>& DocumentState : DocumentStates)
69   Объявляет — FSoftObjectPath& DocumentPath = DocumentState.GetMutable().Object;
70   Если (DocumentPath == OldPath)
72     Записывает в DocumentPath значение InAssetData.GetSoftObjectPath()
```

<a id="sym-360012"></a>

## UWorkspaceState::UWorkspaceState

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceState.h, строка 22 · prototype

```
UWorkspaceState::UWorkspaceState()
```

[Разбор связанной реализации](symbols-0361.md#sym-360007)

<a id="sym-360013"></a>

## UWorkspaceState::GetWorkspacePath

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceState.h, строка 25 · prototype

```
FString UWorkspaceState::GetWorkspacePath(const UWorkspace * InWorkspace)
```

[Разбор связанной реализации](symbols-0361.md#sym-360008)

Комментарий исходника

```
Generate a file path used to persist workspace state
```

<a id="sym-360014"></a>

## UWorkspaceState::SaveToJson

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceState.h, строка 28 · prototype

```
void UWorkspaceState::SaveToJson(const UWorkspace * InWorkspace)
```

[Разбор связанной реализации](symbols-0361.md#sym-360009)

Комментарий исходника

```
Save this workspace state to JSON
```

<a id="sym-360015"></a>

## UWorkspaceState::LoadFromJson

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceState.h, строка 31 · prototype

```
void UWorkspaceState::LoadFromJson(const UWorkspace * InWorkspace)
```

[Разбор связанной реализации](symbols-0361.md#sym-360010)

Комментарий исходника

```
Load this workspace state from JSON
```

<a id="sym-360016"></a>

## UWorkspaceState::HandleAssetRenamed

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceState.h, строка 34 · prototype

```
void UWorkspaceState::HandleAssetRenamed(const FAssetData & InAssetData,const FString & InOldName)
```

[Разбор связанной реализации](symbols-0361.md#sym-360011)

Комментарий исходника

```
Update soft object paths to any assets we reference
```

<a id="sym-360017"></a>

## UWorkspaceState::SetUserState

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceState.h, строка 37 · function

```
void UWorkspaceState::SetUserState(FInstancedStruct && InUserState)
```

AST · строки 37–37

```
37 Записывает в UserState значение MoveTemp(InUserState)
```

<a id="sym-360018"></a>

## UWorkspaceState::GetUserState

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceState.h, строка 38 · function

```
const FInstancedStruct & UWorkspaceState::GetUserState() const
```

Границы Ctags · строки 38–38

```
38 Возвращает UserState
```

<a id="sym-360019"></a>

## UWorkspaceViewportSceneDescription::GetOnConfigChanged

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceViewportSceneDescription.cpp, строка 5 · function

```
FSimpleMulticastDelegate & UWorkspaceViewportSceneDescription::GetOnConfigChanged()
```

Границы Ctags · строки 5–8

```
7 Возвращает OnConfigChanged
```

<a id="sym-360020"></a>

## UWorkspaceViewportSceneDescription::BroadcastOnConfigChanged

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Private/WorkspaceViewportSceneDescription.cpp, строка 10 · function

```
void UWorkspaceViewportSceneDescription::BroadcastOnConfigChanged()
```

Передаёт управление OnConfigChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает OnConfigChanged.Broadcast()
```

<a id="sym-360021"></a>

## UE::Workspace::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 24 · prototype

```
UE::Workspace::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFocusedDocumentChanged,const FWorkspaceDocument &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFocusedDocumentChanged,const FWorkspaceDocument &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-360022"></a>

## UE::Workspace::FWorkspaceEditorSelectionScope::FWorkspaceEditorSelectionScope

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 29 · prototype

```
UE_API UE::Workspace::FWorkspaceEditorSelectionScope::FWorkspaceEditorSelectionScope(const TSharedPtr<class IWorkspaceEditor> & InWorkspaceEditor)
```

[Разбор связанной реализации](symbols-0360.md#sym-359771)

<a id="sym-360023"></a>

## UE::Workspace::FWorkspaceEditorSelectionScope::~FWorkspaceEditorSelectionScope

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 30 · prototype

```
UE_API UE::Workspace::FWorkspaceEditorSelectionScope::~FWorkspaceEditorSelectionScope()
```

[Разбор связанной реализации](symbols-0360.md#sym-359772)

<a id="sym-360024"></a>

## UE::Workspace::IWorkspaceEditor::IWorkspaceEditor

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 38 · function

```
UE::Workspace::IWorkspaceEditor::IWorkspaceEditor(UAssetEditor * InOwningAssetEditor)
```

AST · строки 38–38

```
38 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor)
38 Пустое тело функции.
```

<a id="sym-360025"></a>

## UE::Workspace::IWorkspaceEditor::OpenAssets

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 41 · prototype

```
void UE::Workspace::IWorkspaceEditor::OpenAssets(TConstArrayView<FAssetData> InAssets)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360026"></a>

## UE::Workspace::IWorkspaceEditor::OpenExports

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 44 · prototype

```
void UE::Workspace::IWorkspaceEditor::OpenExports(TConstArrayView<FWorkspaceOutlinerItemExport> InExports,TOptional<FDocumentTracker::EOpenDocumentCause> OpenCauseOverride=TOptional<FDocumentTracker::EOpenDocumentCause> ())
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360027"></a>

## UE::Workspace::IWorkspaceEditor::OpenObjects

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 47 · prototype

```
void UE::Workspace::IWorkspaceEditor::OpenObjects(TConstArrayView<UObject * > InObjects,TOptional<FDocumentTracker::EOpenDocumentCause> OpenCauseOverride=TOptional<FDocumentTracker::EOpenDocumentCause> ())
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360028"></a>

## UE::Workspace::IWorkspaceEditor::GetOpenedAssetsOfClass

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 50 · prototype

```
void UE::Workspace::IWorkspaceEditor::GetOpenedAssetsOfClass(TSubclassOf<UObject> InClass,TArray<UObject * > & OutObjects) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360029"></a>

## UE::Workspace::IWorkspaceEditor::GetOpenedAssets

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 53 · function

```
void UE::Workspace::IWorkspaceEditor::GetOpenedAssets(TArray<UObject * > & OutObjects) const
```

AST · строки 53–53

```
53 Вызывает GetOpenedAssetsOfClass(UObject::StaticClass(), OutObjects)
```

<a id="sym-360030"></a>

## UE::Workspace::IWorkspaceEditor::GetOpenedAssets

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 57 · function

```
void UE::Workspace::IWorkspaceEditor::GetOpenedAssets(TArray<UObject * > & OutObjects) const
```

AST · строки 57–57

```
57 Вызывает GetOpenedAssetsOfClass(AssetClass::StaticClass(), OutObjects)
```

<a id="sym-360031"></a>

## UE::Workspace::IWorkspaceEditor::GetAssets

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 60 · prototype

```
void UE::Workspace::IWorkspaceEditor::GetAssets(TArray<FAssetData> & OutAssets,bool bIncludeAssetReferences=false) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360032"></a>

## UE::Workspace::IWorkspaceEditor::CloseObjects

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 63 · prototype

```
void UE::Workspace::IWorkspaceEditor::CloseObjects(TConstArrayView<UObject * > InObjects)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360033"></a>

## UE::Workspace::IWorkspaceEditor::SetDetailsObjects

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 66 · prototype

```
void UE::Workspace::IWorkspaceEditor::SetDetailsObjects(const TArray<UObject * > & InObjects)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360034"></a>

## UE::Workspace::IWorkspaceEditor::RefreshDetails

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 69 · prototype

```
void UE::Workspace::IWorkspaceEditor::RefreshDetails()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360035"></a>

## UE::Workspace::IWorkspaceEditor::GetSchema

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 72 · prototype

```
UWorkspaceSchema * UE::Workspace::IWorkspaceEditor::GetSchema() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360036"></a>

## UE::Workspace::IWorkspaceEditor::SetGlobalSelection

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 75 · prototype

```
void UE::Workspace::IWorkspaceEditor::SetGlobalSelection(FGlobalSelectionId SelectionId,FOnClearGlobalSelection OnClearSelectionDelegate)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360037"></a>

## UE::Workspace::IWorkspaceEditor::GetFocusedDocumentOfClass

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 78 · prototype

```
const FWorkspaceDocument & UE::Workspace::IWorkspaceEditor::GetFocusedDocumentOfClass(const TObjectPtr<UClass> InClass) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360038"></a>

## UE::Workspace::IWorkspaceEditor::GetFocusedWorkspaceDocument

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 81 · prototype

```
const FWorkspaceDocument & UE::Workspace::IWorkspaceEditor::GetFocusedWorkspaceDocument() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360039"></a>

## UE::Workspace::IWorkspaceEditor::OnFocusedDocumentChanged

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 84 · prototype

```
FOnFocusedDocumentChanged & UE::Workspace::IWorkspaceEditor::OnFocusedDocumentChanged()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360040"></a>

## UE::Workspace::IWorkspaceEditor::GetOutlinerSelection

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 88 · prototype

```
bool UE::Workspace::IWorkspaceEditor::GetOutlinerSelection(TArray<FWorkspaceOutlinerItemExport> & OutExports) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360041"></a>

## UE::Workspace::IWorkspaceEditor::OnOutlinerSelectionChanged

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 92 · prototype

```
FOnOutlinerSelectionChanged & UE::Workspace::IWorkspaceEditor::OnOutlinerSelectionChanged()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360042"></a>

## UE::Workspace::IWorkspaceEditor::GetDetailsView

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 95 · prototype

```
TSharedPtr<IDetailsView> UE::Workspace::IWorkspaceEditor::GetDetailsView()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360043"></a>

## UE::Workspace::IWorkspaceEditor::GetWorkspaceAsset

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 98 · prototype

```
UObject * UE::Workspace::IWorkspaceEditor::GetWorkspaceAsset() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360044"></a>

## UE::Workspace::IWorkspaceEditor::GetPackageName

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 101 · prototype

```
FString UE::Workspace::IWorkspaceEditor::GetPackageName() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360045"></a>

## UE::Workspace::IWorkspaceEditor::GetWorkspaceEditorToolkitName

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 104 · function

```
FName UE::Workspace::IWorkspaceEditor::GetWorkspaceEditorToolkitName()
```

Возвращает результат FName с аргументами "WorkspaceEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает FName("WorkspaceEditor")
```

<a id="sym-360046"></a>

## UE::Workspace::IWorkspaceEditor::SetSceneDescription

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 107 · prototype

```
void UE::Workspace::IWorkspaceEditor::SetSceneDescription(TObjectPtr<UWorkspaceViewportSceneDescription> InSceneDescription)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360047"></a>

## UE::Workspace::IWorkspaceEditor::GetSceneDescription

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 110 · prototype

```
UWorkspaceViewportSceneDescription * UE::Workspace::IWorkspaceEditor::GetSceneDescription() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360048"></a>

## UE::Workspace::IWorkspaceEditor::GetFocusedAsset

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditor.h, строка 113 · prototype

```
UObject * UE::Workspace::IWorkspaceEditor::GetFocusedAsset() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360049"></a>

## UE::Workspace::FWorkspaceDocument::FWorkspaceDocument

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 57 · prototype

```
UE::Workspace::FWorkspaceDocument::FWorkspaceDocument()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-360050"></a>

## UE::Workspace::FWorkspaceDocument::FWorkspaceDocument

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 58 · prototype

```
UE_API UE::Workspace::FWorkspaceDocument::FWorkspaceDocument(const FWorkspaceOutlinerItemExport & InExport,UObject * InObject)
```

[Разбор связанной реализации](symbols-0360.md#sym-359940)

<a id="sym-360051"></a>

## UE::Workspace::FWorkspaceDocument::operator ==

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 60 · function

```
bool UE::Workspace::FWorkspaceDocument::operator ==(const FWorkspaceDocument & InOther) const
```

AST · строки 60–64

```
63 Возвращает Object == InOther.Object && GetTypeHash(Export) == GetTypeHash(InOther.Export)
```

<a id="sym-360052"></a>

## UE::Workspace::FWorkspaceDocument::GetObject

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 66 · function

```
UObject * UE::Workspace::FWorkspaceDocument::GetObject() const
```

AST · строки 66–66

```
66 Возвращает Object
```

<a id="sym-360053"></a>

## UE::Workspace::FWorkspaceDocument::GetTypedObject

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 69 · function

```
ObjectClass * UE::Workspace::FWorkspaceDocument::GetTypedObject() const
```

AST · строки 69–69

```
69 Возвращает Cast<ObjectClass>(Object)
```

<a id="sym-360054"></a>

## UE::Workspace::FWorkspaceDocument::GetTypedObjectChecked

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 72 · function

```
ObjectClass * UE::Workspace::FWorkspaceDocument::GetTypedObjectChecked() const
```

AST · строки 72–72

```
72 Возвращает CastChecked<ObjectClass>(Object)
```

<a id="sym-360055"></a>

## UE::Workspace::FWorkspaceEditorContext::FWorkspaceEditorContext

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 78 · prototype

```
UE_API UE::Workspace::FWorkspaceEditorContext::FWorkspaceEditorContext(const TSharedRef<IWorkspaceEditor> & InWorkspaceEditor,const FWorkspaceDocument & InDocument)
```

[Разбор связанной реализации](symbols-0360.md#sym-359942)

<a id="sym-360056"></a>

## UE::Workspace::FWorkspaceEditorContext::FWorkspaceEditorContext

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 79 · prototype

```
UE_API UE::Workspace::FWorkspaceEditorContext::FWorkspaceEditorContext(const TSharedRef<IWorkspaceEditor> & InWorkspaceEditor,UObject * InObject,const FWorkspaceOutlinerItemExport & InExport)
```

[Разбор связанной реализации](symbols-0360.md#sym-359941)

<a id="sym-360057"></a>

## UE::Workspace::FWorkspaceEditorContext::FWorkspaceEditorContext

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 80 · prototype

```
UE::Workspace::FWorkspaceEditorContext::FWorkspaceEditorContext()
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-360058"></a>

## UE::Workspace::FObjectDocumentArgs::FObjectDocumentArgs

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 123 · prototype

```
UE::Workspace::FObjectDocumentArgs::FObjectDocumentArgs()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-360059"></a>

## UE::Workspace::FObjectDocumentArgs::FObjectDocumentArgs

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 125 · function

```
UE::Workspace::FObjectDocumentArgs::FObjectDocumentArgs(const FOnMakeDocumentWidget & InOnMakeDocumentWidget,FName InSpawnLocation=WorkspaceTabs::TopMiddleDocumentArea)
```

AST · строки 125–128

```
126 Инициализирует — : OnMakeDocumentWidget(InOnMakeDocumentWidget) , SpawnLocation(InSpawnLocation)
128 Пустое тело функции.
```

<a id="sym-360060"></a>

## UE::Workspace::FObjectDocumentArgs::FObjectDocumentArgs

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 130 · function

```
UE::Workspace::FObjectDocumentArgs::FObjectDocumentArgs(const FOnRedirectWorkspaceContext & InOnRedirectWorkspaceContext)
```

AST · строки 130–132

```
131 Инициализирует — : OnRedirectWorkspaceContext(InOnRedirectWorkspaceContext)
132 Пустое тело функции.
```

<a id="sym-360061"></a>

## UE::Workspace::IWorkspaceEditorModule::OpenWorkspaceForObject

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 251 · prototype

```
IWorkspaceEditor * UE::Workspace::IWorkspaceEditorModule::OpenWorkspaceForObject(UObject * InObject,EOpenWorkspaceMethod InOpenMethod,const TSubclassOf<UWorkspaceFactory> WorkSpaceFactoryClass=UWorkspaceFactory::StaticClass ())
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360062"></a>

## UE::Workspace::IWorkspaceEditorModule::RegisterObjectDocumentType

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 254 · prototype

```
void UE::Workspace::IWorkspaceEditorModule::RegisterObjectDocumentType(const FTopLevelAssetPath & InClassPath,const FObjectDocumentArgs & InArgs)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360063"></a>

## UE::Workspace::IWorkspaceEditorModule::UnregisterObjectDocumentType

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 257 · prototype

```
void UE::Workspace::IWorkspaceEditorModule::UnregisterObjectDocumentType(const FTopLevelAssetPath & InClassPath)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360064"></a>

## UE::Workspace::IWorkspaceEditorModule::RegisterDocumentSubObjectType

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 260 · prototype

```
void UE::Workspace::IWorkspaceEditorModule::RegisterDocumentSubObjectType(const FTopLevelAssetPath & InClassPath,const FDocumentSubObjectArgs & InParams)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360065"></a>

## UE::Workspace::IWorkspaceEditorModule::UnregisterDocumentSubObjectType

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 263 · prototype

```
void UE::Workspace::IWorkspaceEditorModule::UnregisterDocumentSubObjectType(const FTopLevelAssetPath & InClassPath)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360066"></a>

## UE::Workspace::IWorkspaceEditorModule::CreateGraphDocumentArgs

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 266 · prototype

```
FObjectDocumentArgs UE::Workspace::IWorkspaceEditorModule::CreateGraphDocumentArgs(const FGraphDocumentWidgetArgs & InArgs)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360067"></a>

## UE::Workspace::IWorkspaceEditorModule::DECLARE_EVENT_TwoParams

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 269 · prototype

```
UE::Workspace::IWorkspaceEditorModule::DECLARE_EVENT_TwoParams(IWorkspaceEditorModule,FOnRegisterDetailCustomizations,const TWeakPtr<IWorkspaceEditor> &,TSharedPtr<IDetailsView> &)
```

Явное объявление · строки 269–269

```
Объявляет событие. Аргументы объявления — (IWorkspaceEditorModule,FOnRegisterDetailCustomizations,const TWeakPtr<IWorkspaceEditor> &,TSharedPtr<IDetailsView> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-360068"></a>

## UE::Workspace::IWorkspaceEditorModule::OnRegisterWorkspaceDetailsCustomization

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 270 · prototype

```
FOnRegisterDetailCustomizations & UE::Workspace::IWorkspaceEditorModule::OnRegisterWorkspaceDetailsCustomization()
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360069"></a>

## UE::Workspace::IWorkspaceEditorModule::RegisterWorkspaceItemDetails

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 272 · prototype

```
void UE::Workspace::IWorkspaceEditorModule::RegisterWorkspaceItemDetails(const FOutlinerItemDetailsId & InDetailsId,TSharedPtr<IWorkspaceOutlinerItemDetails> InDetails)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360070"></a>

## UE::Workspace::IWorkspaceEditorModule::UnregisterWorkspaceItemDetails

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 273 · prototype

```
void UE::Workspace::IWorkspaceEditorModule::UnregisterWorkspaceItemDetails(const FOutlinerItemDetailsId & InDetailsId)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360071"></a>

## UE::Workspace::IWorkspaceEditorModule::DECLARE_EVENT_ThreeParams

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 276 · prototype

```
UE::Workspace::IWorkspaceEditorModule::DECLARE_EVENT_ThreeParams(IWorkspaceEditorModule,FOnRegisterTabs,FWorkflowAllowedTabSet & TabFactories,const TSharedRef<FTabManager> &,TSharedPtr<IWorkspaceEditor>)
```

Явное объявление · строки 276–276

```
Объявляет событие. Аргументы объявления — (IWorkspaceEditorModule,FOnRegisterTabs,FWorkflowAllowedTabSet & TabFactories,const TSharedRef<FTabManager> &,TSharedPtr<IWorkspaceEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-360072"></a>

## UE::Workspace::IWorkspaceEditorModule::OnRegisterTabsForEditor

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 277 · prototype

```
FOnRegisterTabs & UE::Workspace::IWorkspaceEditorModule::OnRegisterTabsForEditor()
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360073"></a>

## UE::Workspace::IWorkspaceEditorModule::DECLARE_EVENT_TwoParams

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 280 · prototype

```
UE::Workspace::IWorkspaceEditorModule::DECLARE_EVENT_TwoParams(IWorkspaceEditorModule,FOnExtendTabs,FLayoutExtender &,TSharedPtr<IWorkspaceEditor>)
```

Явное объявление · строки 280–280

```
Объявляет событие. Аргументы объявления — (IWorkspaceEditorModule,FOnExtendTabs,FLayoutExtender &,TSharedPtr<IWorkspaceEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-360074"></a>

## UE::Workspace::IWorkspaceEditorModule::OnExtendTabs

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 281 · prototype

```
FOnExtendTabs & UE::Workspace::IWorkspaceEditorModule::OnExtendTabs()
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360075"></a>

## UE::Workspace::IWorkspaceEditorModule::DECLARE_EVENT_TwoParams

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 284 · prototype

```
UE::Workspace::IWorkspaceEditorModule::DECLARE_EVENT_TwoParams(IWorkspaceEditorModule,FOnExtendToolMenuContext,TSharedPtr<IWorkspaceEditor>,FToolMenuContext &)
```

Явное объявление · строки 284–284

```
Объявляет событие. Аргументы объявления — (IWorkspaceEditorModule,FOnExtendToolMenuContext,TSharedPtr<IWorkspaceEditor>,FToolMenuContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-360076"></a>

## UE::Workspace::IWorkspaceEditorModule::OnExtendToolMenuContext

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 285 · prototype

```
FOnExtendToolMenuContext & UE::Workspace::IWorkspaceEditorModule::OnExtendToolMenuContext()
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360077"></a>

## UE::Workspace::IWorkspaceEditorModule::CreateWorkspacePicker

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 287 · prototype

```
TSharedPtr<IWorkspacePicker> UE::Workspace::IWorkspaceEditorModule::CreateWorkspacePicker(const IWorkspacePicker::FConfig & Config) const
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360078"></a>

## UE::Workspace::IWorkspaceEditorModule::RegisterViewportControllerFactory

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 291 · prototype

```
void UE::Workspace::IWorkspaceEditorModule::RegisterViewportControllerFactory(const UClass * InClass,const FWorkspaceViewportControllerFactory InControllerFactory)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360079"></a>

## UE::Workspace::IWorkspaceEditorModule::UnregisterViewportControllerFactory

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceEditorModule.h, строка 294 · prototype

```
void UE::Workspace::IWorkspaceEditorModule::UnregisterViewportControllerFactory(const UClass * InClass)
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360080"></a>

## UE::Workspace::MakeOutlinerDetailsId

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 17 · function

```
FOutlinerItemDetailsId UE::Workspace::MakeOutlinerDetailsId(const FWorkspaceOutlinerItemExport & InExport)
```

AST · строки 17–20

```
19 Возвращает InExport.HasData() ? InExport.GetData().GetScriptStruct()->GetFName() : NAME_None
```

<a id="sym-360081"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::~IWorkspaceOutlinerItemDetails

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 25 · prototype

```
UE::Workspace::IWorkspaceOutlinerItemDetails::~IWorkspaceOutlinerItemDetails()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-360082"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::GetDisplayString

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 26 · function

```
FString UE::Workspace::IWorkspaceOutlinerItemDetails::GetDisplayString(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 26–29

```
28 Возвращает Export.GetIdentifier().ToString()
```

<a id="sym-360083"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::GetToolTipText

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 31 · function

```
FText UE::Workspace::IWorkspaceOutlinerItemDetails::GetToolTipText(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 31–34

```
33 Возвращает FText::Format(LOCTEXT("WorkspaceOutlinerToolTipFormat","Identifier: {0}\nPath: {1}\nType: {2}"), FText::FromString(GetDisplayString(Export)), FText::FromString(Export.GetFirstAssetPath().ToString()), Export.HasData() ? FText::FromString(Export.GetData().GetScriptStruct()->GetName()) : LOCTEXT("NoneTypeLabel", "None"))
```

<a id="sym-360084"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::GetItemIcon

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 36 · function

```
const FSlateBrush * UE::Workspace::IWorkspaceOutlinerItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–36

```
36 Возвращает nullptr
```

<a id="sym-360085"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::GetItemColor

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 37 · function

```
FSlateColor UE::Workspace::IWorkspaceOutlinerItemDetails::GetItemColor(const FWorkspaceOutlinerItemExport & Export) const
```

Возвращает результат FSlateColor::UseForeground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FSlateColor::UseForeground()
```

<a id="sym-360086"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::HandleDoubleClick

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 38 · function

```
bool UE::Workspace::IWorkspaceOutlinerItemDetails::HandleDoubleClick(const FToolMenuContext & ToolMenuContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-360087"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::CanDelete

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 39 · function

```
bool UE::Workspace::IWorkspaceOutlinerItemDetails::CanDelete(const FWorkspaceOutlinerItemExport & Export) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-360088"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::Delete

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 40 · function

```
void UE::Workspace::IWorkspaceOutlinerItemDetails::Delete(TConstArrayView<FWorkspaceOutlinerItemExport> Exports) const
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-360089"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::CanRename

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 41 · function

```
bool UE::Workspace::IWorkspaceOutlinerItemDetails::CanRename(const FWorkspaceOutlinerItemExport & Export) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-360090"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::Rename

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 42 · function

```
void UE::Workspace::IWorkspaceOutlinerItemDetails::Rename(const FWorkspaceOutlinerItemExport & Export,const FText & InName) const
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-360091"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::ValidateName

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 43 · function

```
bool UE::Workspace::IWorkspaceOutlinerItemDetails::ValidateName(const FWorkspaceOutlinerItemExport & Export,const FText & InName,FText & OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-360092"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::GetPackage

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 44 · function

```
UPackage * UE::Workspace::IWorkspaceOutlinerItemDetails::GetPackage(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 44–55

```
46 Объявляет — const FSoftObjectPath AssetPath = Export.GetFirstAssetPath();
47 Если (AssetPath.IsValid())
49   Если (UObject* AssetObject = AssetPath.ResolveObject())
51     Возвращает AssetObject->GetPackage()
54 Возвращает nullptr
```

<a id="sym-360093"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::HandleSelected

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 56 · function

```
bool UE::Workspace::IWorkspaceOutlinerItemDetails::HandleSelected(const FToolMenuContext & ToolMenuContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-360094"></a>

## UE::Workspace::IWorkspaceOutlinerItemDetails::IsExpandedByDefault

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspaceOutlinerItemDetails.h, строка 57 · function

```
bool UE::Workspace::IWorkspaceOutlinerItemDetails::IsExpandedByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-360095"></a>

## UE::Workspace::IWorkspacePicker::~IWorkspacePicker

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspacePicker.h, строка 15 · prototype

```
UE::Workspace::IWorkspacePicker::~IWorkspacePicker()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-360096"></a>

## UE::Workspace::IWorkspacePicker::ShowModal

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspacePicker.h, строка 29 · prototype

```
void UE::Workspace::IWorkspacePicker::ShowModal()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360097"></a>

## UE::Workspace::IWorkspacePicker::GetSelectedWorkspace

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/IWorkspacePicker.h, строка 31 · prototype

```
TObjectPtr<UObject> UE::Workspace::IWorkspacePicker::GetSelectedWorkspace() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360098"></a>

## UE::Workspace::SWorkspaceViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/SWorkspaceViewport.h, строка 17 · function

```
UE::Workspace::SWorkspaceViewport::SLATE_BEGIN_ARGS(SWorkspaceViewport)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-360099"></a>

## UE::Workspace::SWorkspaceViewport::SLATE_ARGUMENT

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/SWorkspaceViewport.h, строка 18 · prototype

```
UE::Workspace::SWorkspaceViewport::SLATE_ARGUMENT(TWeakPtr<FAssetEditorToolkit>,AssetEditorToolkit)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-360100"></a>

## UE::Workspace::SWorkspaceViewport::Construct

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/SWorkspaceViewport.h, строка 28 · prototype

```
UE_API void UE::Workspace::SWorkspaceViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0360.md#sym-359656)

<a id="sym-360101"></a>

## UE::Workspace::SWorkspaceViewport::BuildViewportToolbar

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/SWorkspaceViewport.h, строка 31 · prototype

```
UE_API TSharedPtr<SWidget> UE::Workspace::SWorkspaceViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0360.md#sym-359658)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-360102"></a>

## UE::Workspace::SWorkspaceViewport::MakeEditorViewportClient

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/SWorkspaceViewport.h, строка 32 · prototype

```
UE_API TSharedRef<FEditorViewportClient> UE::Workspace::SWorkspaceViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0360.md#sym-359657)

<a id="sym-360103"></a>

## UE::Workspace::SWorkspaceViewport::GetViewportWidget

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/SWorkspaceViewport.h, строка 35 · prototype

```
UE_API TSharedRef<SEditorViewport> UE::Workspace::SWorkspaceViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0360.md#sym-359665)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-360104"></a>

## UE::Workspace::SWorkspaceViewport::GetExtenders

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/SWorkspaceViewport.h, строка 36 · prototype

```
UE_API TSharedPtr<FExtender> UE::Workspace::SWorkspaceViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0360.md#sym-359666)

<a id="sym-360105"></a>

## UE::Workspace::SWorkspaceViewport::OnFloatingButtonClicked

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/SWorkspaceViewport.h, строка 37 · prototype

```
UE_API void UE::Workspace::SWorkspaceViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0360.md#sym-359667)

<a id="sym-360106"></a>

## UE::Workspace::SWorkspaceViewport::AddReferencedObjects

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/SWorkspaceViewport.h, строка 39 · prototype

```
UE_API void UE::Workspace::SWorkspaceViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0360.md#sym-359668)

<a id="sym-360107"></a>

## UE::Workspace::SWorkspaceViewport::GetReferencerName

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/SWorkspaceViewport.h, строка 40 · function

```
UE_API FString UE::Workspace::SWorkspaceViewport::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "UE::Workspace::SWorkspaceViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TEXT("UE::Workspace::SWorkspaceViewport")
```

<a id="sym-360108"></a>

## FWorkspaceOutlinerItemData::FWorkspaceOutlinerItemData

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 14 · prototype

```
FWorkspaceOutlinerItemData::FWorkspaceOutlinerItemData()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-360109"></a>

## FOutlinerItemPath::MakePath

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 28 · function

```
FOutlinerItemPath FOutlinerItemPath::MakePath(const FSoftObjectPath & InSoftObjectPath)
```

AST · строки 28–33

```
30 Объявляет — FOutlinerItemPath Path;
31 Вызывает Path.PathSegments.Add(*InSoftObjectPath.ToString())
32 Возвращает Path
```

<a id="sym-360110"></a>

## FOutlinerItemPath::AppendSegment

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 35 · function

```
FOutlinerItemPath FOutlinerItemPath::AppendSegment(const FName & InSegment) const
```

AST · строки 35–40

```
37 Объявляет — FOutlinerItemPath Path = *this;
38 Вызывает Path.PathSegments.Add(InSegment)
39 Возвращает Path
```

<a id="sym-360111"></a>

## FOutlinerItemPath::RemoveSegment

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 42 · function

```
FOutlinerItemPath FOutlinerItemPath::RemoveSegment() const
```

AST · строки 42–50

```
44 Объявляет — FOutlinerItemPath Path = *this;
45 Если (Path.PathSegments.Num())
47   Вызывает Path.PathSegments.Pop()
49 Возвращает Path
```

<a id="sym-360112"></a>

## GetTypeHash

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 52 · function

```
uint32 GetTypeHash(const FOutlinerItemPath & Path)
```

AST · строки 52–71

```
54 Объявляет — uint32 Hash = INDEX_NONE;
56 Если (Path.PathSegments.Num() == 1)
58   Записывает в Hash значение GetTypeHash(Path.PathSegments[0])
60 Иначе
60   Если (Path.PathSegments.Num() > 1)
62     Записывает в Hash значение GetTypeHash(Path.PathSegments[0])
63     Цикл — for (int32 Index = 1; Index < Path.PathSegments.Num(); ++Index)
65       Записывает в Hash значение HashCombine(Hash, GetTypeHash(Path.PathSegments[Index]))
67     Возвращает Hash
70 Возвращает Hash
```

<a id="sym-360113"></a>

## FWorkspaceOutlinerItemExport::FWorkspaceOutlinerItemExport

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 79 · prototype

```
FWorkspaceOutlinerItemExport::FWorkspaceOutlinerItemExport()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-360114"></a>

## FWorkspaceOutlinerItemExport::FWorkspaceOutlinerItemExport

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 81 · function

```
FWorkspaceOutlinerItemExport::FWorkspaceOutlinerItemExport(const FName InIdentifier,const FSoftObjectPath & InObjectPath)
```

AST · строки 81–85

```
83 Вызывает Path.PathSegments.Add(*InObjectPath.ToString())
84 Вызывает Path.PathSegments.Add(InIdentifier)
```

<a id="sym-360115"></a>

## FWorkspaceOutlinerItemExport::FWorkspaceOutlinerItemExport

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 87 · function

```
FWorkspaceOutlinerItemExport::FWorkspaceOutlinerItemExport(const FName InIdentifier,const FWorkspaceOutlinerItemExport & InParent)
```

AST · строки 87–90

```
88 Инициализирует — : Path(InParent.Path.AppendSegment(InIdentifier))
89 Пустое тело функции.
```

<a id="sym-360116"></a>

## FWorkspaceOutlinerItemExport::FWorkspaceOutlinerItemExport

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 92 · function

```
FWorkspaceOutlinerItemExport::FWorkspaceOutlinerItemExport(const FName InIdentifier,const FWorkspaceOutlinerItemExport & InParent,const TInstancedStruct<FWorkspaceOutlinerItemData> & InData)
```

AST · строки 92–96

```
93 Инициализирует — : Path(InParent.Path.AppendSegment(InIdentifier)) , Data(InData)
95 Пустое тело функции.
```

<a id="sym-360117"></a>

## FWorkspaceOutlinerItemExport::operator ==

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 98 · function

```
bool FWorkspaceOutlinerItemExport::operator ==(const FWorkspaceOutlinerItemExport & Other) const
```

AST · строки 98–101

```
100 Возвращает this->GetFullPath().Equals(Other.GetFullPath())
```

<a id="sym-360118"></a>

## FWorkspaceOutlinerItemExport::GetIdentifier

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 111 · function

```
FName FWorkspaceOutlinerItemExport::GetIdentifier() const
```

AST · строки 111–120

```
114 Если (Path.PathSegments.Num() > 1)
116   Возвращает Path.PathSegments.Last()
119 Возвращает NAME_None
```

<a id="sym-360119"></a>

## FWorkspaceOutlinerItemExport::GetParentIdentifier

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 122 · function

```
FName FWorkspaceOutlinerItemExport::GetParentIdentifier() const
```

AST · строки 122–132

```
125 Объявляет — const int32 NumSegments = Path.PathSegments.Num();
126 Если (NumSegments > 2)
128   Возвращает Path.PathSegments[FMath::Max(NumSegments - 2, 0)]
131 Возвращает NAME_None
```

<a id="sym-360120"></a>

## FWorkspaceOutlinerItemExport::GetFirstAssetOfType

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 135 · function

```
AssetClass * FWorkspaceOutlinerItemExport::GetFirstAssetOfType() const
```

AST · строки 135–156

```
137 Если (Path.PathSegments.Num() > 0)
139   Цикл — for (int32 SegmentIndex = Path.PathSegments.Num() - 1; SegmentIndex >= 0; SegmentIndex--)
141     Объявляет — FSoftObjectPath ObjectPath = Path.PathSegments[SegmentIndex].ToString();
142     Если (ObjectPath.IsValid() && ObjectPath.IsAsset())
144       Если (UObject* Object = ObjectPath.TryLoad())
146         Если (AssetClass* TypedObject = Cast<AssetClass>(Object))
148           Возвращает TypedObject
155 Возвращает nullptr
```

<a id="sym-360121"></a>

## FWorkspaceOutlinerItemExport::GetFirstObjectOfType

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 159 · function

```
AssetClass * FWorkspaceOutlinerItemExport::GetFirstObjectOfType() const
```

AST · строки 159–194

```
161 Если (Path.PathSegments.Num() > 0)
163   Цикл — for (int32 SegmentIndex = Path.PathSegments.Num() - 1; SegmentIndex >= 0; SegmentIndex--)
165     Объявляет — FSoftObjectPath ObjectPath = Path.PathSegments[SegmentIndex].ToString();
166     Если (ObjectPath.IsValid())
168       Если (!ObjectPath.IsSubobject() && !GetIdentifier().IsNone() && ObjectPath.GetAssetName() != GetIdentifier())
171         Вызывает ObjectPath.SetSubPathString(GetIdentifier().ToUtf8String())
172         Если (UObject* Object = ObjectPath.TryLoad())
174           Если (AssetClass* TypedObject = Cast<AssetClass>(Object))
176             Возвращает TypedObject
179         Вызывает ObjectPath.SetSubPathString(FUtf8String())
182       Если (UObject* Object = ObjectPath.TryLoad())
184         Если (AssetClass* TypedObject = Cast<AssetClass>(Object))
186           Возвращает TypedObject
193 Возвращает nullptr
```

<a id="sym-360122"></a>

## FWorkspaceOutlinerItemExport::GetFirstAssetPath

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 197 · function

```
FSoftObjectPath FWorkspaceOutlinerItemExport::GetFirstAssetPath() const
```

AST · строки 197–215

```
200 Если (Path.PathSegments.Num() > 0)
202   Цикл — for (int32 SegmentIndex = Path.PathSegments.Num() - 1; SegmentIndex >= 0; SegmentIndex--)
204     Объявляет — FSoftObjectPath ObjectPath = Path.PathSegments[SegmentIndex].ToString();
205     Если (ObjectPath.IsValid() && ObjectPath.IsAsset())
207       Возвращает ObjectPath
211   Возвращает FSoftObjectPath(Path.PathSegments[0].ToString())
214 Возвращает FSoftObjectPath()
```

<a id="sym-360123"></a>

## FWorkspaceOutlinerItemExport::GetFirstValidObjectPath

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 219 · function

```
FSoftObjectPath FWorkspaceOutlinerItemExport::GetFirstValidObjectPath(bool bForceLoad=true) const
```

AST · строки 219–253

```
221 Если (Path.PathSegments.Num() > 0)
223   Цикл — for (int32 SegmentIndex = Path.PathSegments.Num() - 1; SegmentIndex >= 0; SegmentIndex--)
225     Объявляет — FSoftObjectPath ObjectPath = Path.PathSegments[SegmentIndex].ToString();
226     Если (ObjectPath.IsValid())
228       Если (ObjectPath.IsSubobject())
231         Возвращает ObjectPath
233       Иначе
233         Если (ObjectPath.GetAssetName() != GetIdentifier())
236           Вызывает ObjectPath.SetSubPathString(GetIdentifier().ToUtf8String())
238           Объявляет — UObject* TestObject = ObjectPath.ResolveObject();
239           Записывает в TestObject значение TestObject ? TestObject : (bForceLoad ? ObjectPath.TryLoad() : nullptr)
240           Если (TestObject)
242             Возвращает ObjectPath
245           Вызывает ObjectPath.SetSubPathString(FUtf8String())
247       Возвращает ObjectPath
252 Возвращает FSoftObjectPath()
```

<a id="sym-360124"></a>

## FWorkspaceOutlinerItemExport::GetTopLevelAssetPath

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 258 · function

```
FSoftObjectPath FWorkspaceOutlinerItemExport::GetTopLevelAssetPath() const
```

AST · строки 258–267

```
261 Если (Path.PathSegments.Num() > 0)
263   Возвращает FSoftObjectPath(Path.PathSegments[0].ToString())
266 Возвращает FSoftObjectPath()
```

<a id="sym-360125"></a>

## FWorkspaceOutlinerItemExport::GetAssetPaths

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 272 · function

```
void FWorkspaceOutlinerItemExport::GetAssetPaths(TArray<FSoftObjectPath> & OutAssetPaths) const
```

AST · строки 272–285

```
274 Если (Path.PathSegments.Num() > 0)
276   Цикл — for (int32 SegmentIndex = Path.PathSegments.Num() - 1; SegmentIndex >= 0; SegmentIndex--)
278     Объявляет — FSoftObjectPath ObjectPath = Path.PathSegments[SegmentIndex].ToString();
279     Если (ObjectPath.IsValid() && ObjectPath.IsAsset())
281       Вызывает OutAssetPaths.Add(ObjectPath)
```

<a id="sym-360126"></a>

## FWorkspaceOutlinerItemExport::GetAssetsOfType

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 290 · function

```
void FWorkspaceOutlinerItemExport::GetAssetsOfType(TArray<AssetClass * > & OutAssets,bool bForceLoad=true) const
```

AST · строки 290–309

```
292 Если (Path.PathSegments.Num() > 0)
294   Цикл — for (int32 SegmentIndex = Path.PathSegments.Num() - 1; SegmentIndex >= 0; SegmentIndex--)
296     Объявляет — FSoftObjectPath ObjectPath = Path.PathSegments[SegmentIndex].ToString();
297     Если (ObjectPath.IsValid() && ObjectPath.IsAsset())
299       Объявляет — AssetClass* Asset = Cast<AssetClass>(ObjectPath.ResolveObject());
300       Записывает в Asset значение Asset ? Asset : (bForceLoad ? Cast<AssetClass>(ObjectPath.TryLoad()) : nullptr)
302       Если (Asset)
304         Вызывает OutAssets.Add(Asset)
```

<a id="sym-360127"></a>

## FWorkspaceOutlinerItemExport::GetExports

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 313 · function

```
void FWorkspaceOutlinerItemExport::GetExports(TArray<FWorkspaceOutlinerItemExport> & OutExports) const
```

AST · строки 313–331

```
315 Если (Path.PathSegments.Num() > 0)
317   Объявляет — bool bFirstExport = true;
318   Объявляет — const int32 NumSegments = Path.PathSegments.Num();
319   Цикл — for (int32 SegmentIndex = NumSegments - 1; SegmentIndex >= 0; SegmentIndex--)
321     Объявляет — FSoftObjectPath ObjectPath = Path.PathSegments[SegmentIndex].ToString();
322     Если (ObjectPath.IsValid() && ObjectPath.IsAsset())
324       Объявляет — FWorkspaceOutlinerItemExport Export;
325       Вызывает Export.Path.PathSegments.Append(&Path.PathSegments[0], bFirstExport ? NumSegments : SegmentIndex + 1)
326       Вызывает OutExports.Add(Export)
327       Записывает в bFirstExport значение false
```

<a id="sym-360128"></a>

## FWorkspaceOutlinerItemExport::GetRelativeAssetExport

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 335 · function

```
FWorkspaceOutlinerItemExport FWorkspaceOutlinerItemExport::GetRelativeAssetExport(const FSoftObjectPath & InAssetPath) const
```

AST · строки 335–354

```
337 Объявляет — FWorkspaceOutlinerItemExport Export;
339 Если (Path.PathSegments.Num() > 0)
341   Объявляет — const int32 NumSegments = Path.PathSegments.Num();
342   Цикл — for (int32 SegmentIndex = 0; SegmentIndex < NumSegments; SegmentIndex++)
344     Объявляет — FSoftObjectPath ObjectPath = Path.PathSegments[SegmentIndex].ToString();
345     Если (ObjectPath.IsValid() && ObjectPath == InAssetPath && SegmentIndex != 0)
347       Вызывает Export.Path.PathSegments.Append(&Path.PathSegments[0], SegmentIndex)
348       Выходит из ближайшего цикла или switch — break;
353 Возвращает Export
```

<a id="sym-360129"></a>

## FWorkspaceOutlinerItemExport::GetFullPath

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 356 · function

```
FString FWorkspaceOutlinerItemExport::GetFullPath() const
```

AST · строки 356–365

```
358 Объявляет — FString FullPath;
359 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Path.PathSegments.Num(); SegmentIndex++)
361   Вызывает FullPath.Append(Path.PathSegments[SegmentIndex].ToString())
364 Возвращает FullPath
```

<a id="sym-360130"></a>

## FWorkspaceOutlinerItemExport::GetParentHash

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 368 · function

```
uint32 FWorkspaceOutlinerItemExport::GetParentHash() const
```

AST · строки 368–368

```
368 Возвращает GetTypeHash(Path.RemoveSegment())
```

<a id="sym-360131"></a>

## FWorkspaceOutlinerItemExport::HasData

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 371 · function

```
bool FWorkspaceOutlinerItemExport::HasData() const
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает Data.IsValid()
```

<a id="sym-360132"></a>

## FWorkspaceOutlinerItemExport::GetData

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 373 · function

```
const TInstancedStruct<FWorkspaceOutlinerItemData> & FWorkspaceOutlinerItemExport::GetData() const
```

Границы Ctags · строки 373–373

```
373 Возвращает Data
```

<a id="sym-360133"></a>

## FWorkspaceOutlinerItemExport::GetData

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 374 · function

```
TInstancedStruct<FWorkspaceOutlinerItemData> & FWorkspaceOutlinerItemExport::GetData()
```

Границы Ctags · строки 374–374

```
374 Возвращает Data
```

<a id="sym-360134"></a>

## GetTypeHash

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 376 · function

```
uint32 GetTypeHash(const FWorkspaceOutlinerItemExport & Export)
```

Возвращает результат GetTypeHash с аргументами Export.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает GetTypeHash(Export.Path)
```

<a id="sym-360135"></a>

## FWorkspaceOutlinerItemExport::GetResolvedExport

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 382 · prototype

```
FWorkspaceOutlinerItemExport & FWorkspaceOutlinerItemExport::GetResolvedExport()
```

[Разбор связанной реализации](symbols-0360.md#sym-359766)

Комментарий исходника

```
Returns the inner ReferredExport from the item data only valid for asset references, otherwise will return *this
```

<a id="sym-360136"></a>

## FWorkspaceOutlinerItemExport::GetResolvedExport

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 383 · prototype

```
const FWorkspaceOutlinerItemExport & FWorkspaceOutlinerItemExport::GetResolvedExport() const
```

[Разбор связанной реализации](symbols-0360.md#sym-359767)

<a id="sym-360137"></a>

## FWorkspaceOutlinerAssetReferenceItemData::FWorkspaceOutlinerAssetReferenceItemData

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 391 · prototype

```
FWorkspaceOutlinerAssetReferenceItemData::FWorkspaceOutlinerAssetReferenceItemData()
```

Явное объявление · строки 391–391

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-360138"></a>

## FWorkspaceOutlinerAssetReferenceItemData::IsAssetReference

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 406 · function

```
bool FWorkspaceOutlinerAssetReferenceItemData::IsAssetReference(const FWorkspaceOutlinerItemExport & InExport)
```

AST · строки 406–409

```
408 Возвращает InExport.HasData() && InExport.GetData().GetScriptStruct() == FWorkspaceOutlinerAssetReferenceItemData::StaticStruct()
```

<a id="sym-360139"></a>

## FWorkspaceOutlinerGroupItemData::FWorkspaceOutlinerGroupItemData

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 417 · prototype

```
FWorkspaceOutlinerGroupItemData::FWorkspaceOutlinerGroupItemData()
```

Явное объявление · строки 417–417

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-360140"></a>

## FWorkspaceOutlinerGroupItemData::IsGroupItem

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 425 · function

```
bool FWorkspaceOutlinerGroupItemData::IsGroupItem(const FWorkspaceOutlinerItemExport & InExport)
```

AST · строки 425–428

```
427 Возвращает InExport.HasData() && InExport.GetData().GetScriptStruct() == FWorkspaceOutlinerGroupItemData::StaticStruct()
```

<a id="sym-360141"></a>

## FWorkspaceOutlinerItemExports::FWorkspaceOutlinerItemExports

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceAssetRegistryInfo.h, строка 443 · prototype

```
FWorkspaceOutlinerItemExports::FWorkspaceOutlinerItemExports()
```

Явное объявление · строки 443–443

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-360142"></a>

## FWorkspaceDocumentState::FWorkspaceDocumentState

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceDocumentState.h, строка 14 · prototype

```
FWorkspaceDocumentState::FWorkspaceDocumentState()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-360143"></a>

## FWorkspaceDocumentState::FWorkspaceDocumentState

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceDocumentState.h, строка 16 · function

```
FWorkspaceDocumentState::FWorkspaceDocumentState(const UObject * InObject,const FWorkspaceOutlinerItemExport & InExport)
```

AST · строки 16–18

```
17 Инициализирует — : Object(InObject), Export(InExport)
18 Пустое тело функции.
```

<a id="sym-360144"></a>

## operator ==

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceDocumentState.h, строка 27 · function

```
bool operator ==(const FWorkspaceDocumentState & LHS,const FWorkspaceDocumentState & RHS)
```

AST · строки 27–30

```
29 Возвращает LHS.Object == RHS.Object && GetTypeHash(LHS.Export) == GetTypeHash(RHS.Export)
```

<a id="sym-360145"></a>

## FWorkspaceDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceDragDropOperation.h, строка 14 · prototype

```
FWorkspaceDragDropOp::DRAG_DROP_OPERATOR_TYPE(FWorkspaceDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-360146"></a>

## FWorkspaceDragDropOp::Init

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceDragDropOperation.h, строка 19 · function

```
void FWorkspaceDragDropOp::Init(const TArray<FAssetData> & InAssetDatas)
```

AST · строки 19–38

```
21 Записывает в AssetDatas значение InAssetDatas
23 Если (AssetDatas.Num() == 0)
25   Записывает в CurrentHoverText значение NSLOCTEXT("FWorkspaceDragDropOp", "None", "None")
27 Иначе
29   Объявляет — const FText FirstAssetText = FText::FromName(AssetDatas[0].AssetName);
30   Объявляет — const FText ExtraAssetsText = FText::Format(NSLOCTEXT("FWorkspaceDragDropOp", "TooltipAssetsFormat", " and {0} {1}|plural(one=other, other=others)"), FText::AsNumber(AssetDatas.Num() - 1), AssetDatas.Num() - 1);
32   Записывает в CurrentHoverText значение FText::Format(NSLOCTEXT("FWorkspaceDragDropOp", "TooltipFormat", "{0}{1}"), FirstAssetText, AssetDatas.Num() > 1 ? ExtraAssetsText : FText::GetEmpty() )
35 Записывает в CurrentIconBrush значение FClassIconFinder::FindThumbnailForClass(UObject::StaticClass())
37 Вызывает SetupDefaults()
```

<a id="sym-360147"></a>

## UWorkspaceFactory::UWorkspaceFactory

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceFactory.h, строка 26 · prototype

```
UE_API UWorkspaceFactory::UWorkspaceFactory()
```

[Разбор связанной реализации](symbols-0360.md#sym-359997)

<a id="sym-360148"></a>

## UWorkspaceFactory::SetSchemaClass

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceFactory.h, строка 29 · function

```
void UWorkspaceFactory::SetSchemaClass(TSubclassOf<UWorkspaceSchema> InSchemaClass)
```

Выполняет присваивание SchemaClass из InSchemaClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в SchemaClass значение InSchemaClass
```

<a id="sym-360149"></a>

## UWorkspaceFactory::ConfigureProperties

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceFactory.h, строка 32 · prototype

```
UE_API bool UWorkspaceFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0360.md#sym-359998)

<a id="sym-360150"></a>

## UWorkspaceFactory::FactoryCreateNew

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceFactory.h, строка 33 · prototype

```
UE_API UObject * UWorkspaceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0361.md#sym-360001)

<a id="sym-360151"></a>

## UWorkspaceFactory::FactoryCreateNew

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceFactory.h, строка 34 · function

```
UObject * UWorkspaceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-360152"></a>

## UWorkspaceSchema::GetDisplayName

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceSchema.h, строка 25 · function

```
FText UWorkspaceSchema::GetDisplayName() const
```

Границы Ctags · строки 25–31

```
31 Пустое тело функции.
```

<a id="sym-360153"></a>

## UWorkspaceSchema::OnLoadWorkspaceState

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceSchema.h, строка 34 · function

```
void UWorkspaceSchema::OnLoadWorkspaceState(TSharedRef<UE::Workspace::IWorkspaceEditor> InWorkspaceEditor,const FInstancedStruct & InWorkspaceState) const
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-360154"></a>

## UWorkspaceSchema::SupportsViewport

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceSchema.h, строка 37 · function

```
bool UWorkspaceSchema::SupportsViewport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-360155"></a>

## UWorkspaceSchema::CreateSceneDescription

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceSchema.h, строка 40 · function

```
TObjectPtr<UWorkspaceViewportSceneDescription> UWorkspaceSchema::CreateSceneDescription() const
```

AST · строки 40–40

```
40 Возвращает NewObject<UWorkspaceViewportSceneDescription>()
```

<a id="sym-360156"></a>

## UWorkspaceSchema::SupportsMultipleAssets

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceSchema.h, строка 43 · function

```
bool UWorkspaceSchema::SupportsMultipleAssets() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-360157"></a>

## UWorkspaceSchema::HasPersistentRootAsset

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceSchema.h, строка 46 · function

```
bool UWorkspaceSchema::HasPersistentRootAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-360158"></a>

## UWorkspaceSchema::CanSaveWorkspace

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceSchema.h, строка 49 · function

```
bool UWorkspaceSchema::CanSaveWorkspace() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-360159"></a>

## UE::Workspace::FTabPayload_WorkspaceDocument::Make

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceTabPayload.h, строка 15 · function

```
TSharedRef<FTabPayload_WorkspaceDocument> UE::Workspace::FTabPayload_WorkspaceDocument::Make(const UObject * DocumentID,const FWorkspaceOutlinerItemExport & InExport)
```

AST · строки 15–19

```
17 Вызывает check(DocumentID)
18 Возвращает MakeShareable(new FTabPayload_WorkspaceDocument(const_cast<UObject*>(DocumentID), InExport))
```

<a id="sym-360160"></a>

## UE::Workspace::FTabPayload_WorkspaceDocument::Make

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceTabPayload.h, строка 21 · function

```
TSharedRef<FTabPayload_WorkspaceDocument> UE::Workspace::FTabPayload_WorkspaceDocument::Make(const UObject * DocumentID)
```

AST · строки 21–24

```
23 Возвращает MakeShareable(new FTabPayload_WorkspaceDocument(const_cast<UObject*>(DocumentID), FWorkspaceOutlinerItemExport()))
```

<a id="sym-360161"></a>

## UE::Workspace::FTabPayload_WorkspaceDocument::CastChecked

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceTabPayload.h, строка 27 · function

```
CastType * UE::Workspace::FTabPayload_WorkspaceDocument::CastChecked(TSharedRef<FTabPayload> Payload)
```

AST · строки 27–33

```
29 Вызывает check(Payload->PayloadType == FTabPayload_WorkspaceDocument::DocumentPayloadName)
31 Объявляет — UObject* UntypedObject = StaticCastSharedRef<FTabPayload_WorkspaceDocument>(Payload)->DocumentID.Get(true);
32 Возвращает ::CastChecked<CastType>(UntypedObject)
```

<a id="sym-360162"></a>

## UE::Workspace::FTabPayload_WorkspaceDocument::GetExport

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceTabPayload.h, строка 35 · function

```
const FWorkspaceOutlinerItemExport & UE::Workspace::FTabPayload_WorkspaceDocument::GetExport(const TSharedRef<FTabPayload> Payload)
```

Границы Ctags · строки 35–39

```
37 Вызывает check(Payload->PayloadType == FTabPayload_WorkspaceDocument::DocumentPayloadName)
38 Возвращает StaticCastSharedRef<FTabPayload_WorkspaceDocument>(Payload)->Export
```

<a id="sym-360163"></a>

## UE::Workspace::FTabPayload_WorkspaceDocument::IsEqual

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceTabPayload.h, строка 42 · function

```
bool UE::Workspace::FTabPayload_WorkspaceDocument::IsEqual(const TSharedRef<FTabPayload> & OtherPayload) const
```

AST · строки 42–52

```
44 Если (OtherPayload->PayloadType == PayloadType)
46   Возвращает this->DocumentID.HasSameIndexAndSerialNumber(StaticCastSharedRef<FTabPayload_WorkspaceDocument>(OtherPayload)->DocumentID) // Replace with ==operator && GetTypeHash(StaticCastSharedRef<FTabPayload_WorkspaceDocument>(OtherPayload)->Export) == GetTypeHash(Export)
51 Возвращает false
```

<a id="sym-360164"></a>

## UE::Workspace::FTabPayload_WorkspaceDocument::IsValid

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceTabPayload.h, строка 54 · function

```
bool UE::Workspace::FTabPayload_WorkspaceDocument::IsValid() const
```

AST · строки 54–57

```
56 Возвращает DocumentID.IsValid() && (Export.GetFirstAssetPath().IsValid() || Export.GetFirstAssetPath().IsNull())
```

<a id="sym-360165"></a>

## UE::Workspace::FTabPayload_WorkspaceDocument::~FTabPayload_WorkspaceDocument

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceTabPayload.h, строка 59 · function

```
UE::Workspace::FTabPayload_WorkspaceDocument::~FTabPayload_WorkspaceDocument()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-360166"></a>

## UE::Workspace::FTabPayload_WorkspaceDocument::FTabPayload_WorkspaceDocument

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceTabPayload.h, строка 62 · function

```
UE::Workspace::FTabPayload_WorkspaceDocument::FTabPayload_WorkspaceDocument(UObject * InDocumentID,const FWorkspaceOutlinerItemExport & InExport)
```

AST · строки 62–67

```
63 Инициализирует — : FTabPayload(DocumentPayloadName) , DocumentID(InDocumentID) , Export(InExport)
66 Пустое тело функции.
```

<a id="sym-360167"></a>

## UE::Workspace::IWorkspaceViewportController::~IWorkspaceViewportController

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceViewportController.h, строка 17 · prototype

```
UE::Workspace::IWorkspaceViewportController::~IWorkspaceViewportController()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-360168"></a>

## UE::Workspace::IWorkspaceViewportController::FViewportContext::GetReferencerName

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceViewportController.h, строка 27 · function

```
FString UE::Workspace::IWorkspaceViewportController::FViewportContext::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "IWorkspaceViewportController::FViewportContext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("IWorkspaceViewportController::FViewportContext")
```

<a id="sym-360169"></a>

## UE::Workspace::IWorkspaceViewportController::FViewportContext::AddReferencedObjects

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceViewportController.h, строка 28 · function

```
void UE::Workspace::IWorkspaceViewportController::FViewportContext::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 28–32

```
30 Вызывает Collector.AddReferencedObject(OutlinerObject)
31 Вызывает Collector.AddReferencedObject(SceneDescription)
```

<a id="sym-360170"></a>

## UE::Workspace::IWorkspaceViewportController::OnEnter

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceViewportController.h, строка 35 · prototype

```
void UE::Workspace::IWorkspaceViewportController::OnEnter(const FViewportContext & InContext)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360171"></a>

## UE::Workspace::IWorkspaceViewportController::OnExit

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceViewportController.h, строка 36 · prototype

```
void UE::Workspace::IWorkspaceViewportController::OnExit(FAdvancedPreviewScene * PreviewScene)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-360172"></a>

## UWorkspaceViewportSceneDescription::GetOnConfigChanged

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceViewportSceneDescription.h, строка 17 · prototype

```
UE_API FSimpleMulticastDelegate & UWorkspaceViewportSceneDescription::GetOnConfigChanged()
```

[Разбор связанной реализации](symbols-0361.md#sym-360019)

<a id="sym-360173"></a>

## UWorkspaceViewportSceneDescription::BroadcastOnConfigChanged

Plugins/Experimental/Workspace/Source/WorkspaceEditor/Public/WorkspaceViewportSceneDescription.h, строка 20 · prototype

```
UE_API void UWorkspaceViewportSceneDescription::BroadcastOnConfigChanged()
```

[Разбор связанной реализации](symbols-0361.md#sym-360020)

<a id="sym-360174"></a>

## __anon26cace2c0102

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.cpp, строка 17 · function

```
__anon26cace2c0102(const FInputDeviceRay& InRay)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — [this]
17 Возвращает DefaultTrace(InRay)
```

<a id="sym-360175"></a>

## UXRCreativeSelectionInteraction::UXRCreativeSelectionInteraction

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.cpp, строка 16 · function

```
UXRCreativeSelectionInteraction::UXRCreativeSelectionInteraction()
```

AST · строки 16–19

```
17 Инициализирует — : TraceCallback([this](const FInputDeviceRay& InRay) { return DefaultTrace(InRay); })
18 Пустое тело функции.
```

<a id="sym-360176"></a>

## UXRCreativeSelectionInteraction::Initialize

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.cpp, строка 21 · function

```
void UXRCreativeSelectionInteraction::Initialize(UTypedElementSelectionSet * InSelectionSet,FActorPredicate InCanSelectCallback,FTraceMethod InTraceCallback)
```

AST · строки 21–47

```
26 Вызывает ensure(InSelectionSet)
27 Записывает в WeakSelectionSet значение InSelectionSet
29 Если (InCanSelectCallback)
31   Записывает в CanSelectCallback значение MoveTemp(InCanSelectCallback)
34 Если (InTraceCallback)
36   Записывает в TraceCallback значение MoveTemp(InTraceCallback)
40 Записывает в ClickBehavior значение NewObject<USingleClickInputBehavior>()
41 Вызывает ClickBehavior->Modifiers.RegisterModifier(AddToSelectionModifier, FInputDeviceState::IsShiftKeyDown)
42 Вызывает ClickBehavior->Modifiers.RegisterModifier(ToggleSelectionModifier, FInputDeviceState::IsCtrlKeyDown)
43 Вызывает ClickBehavior->Initialize(this)
45 Записывает в BehaviorSet значение NewObject<UInputBehaviorSet>()
46 Вызывает BehaviorSet->Add(ClickBehavior, this)
```

<a id="sym-360177"></a>

## UXRCreativeSelectionInteraction::Shutdown

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.cpp, строка 50 · function

```
void UXRCreativeSelectionInteraction::Shutdown()
```

AST · строки 50–59

```
52 Перебор — for (const AActor* OwnedElementActor : OwnedElementActors)
54   Объявляет — TTypedElementOwner<FActorElementData> Element = ActorElementOwnerStore.UnregisterElementOwner(OwnedElementActor);
55   Вызывает UEngineElementsLibrary::DestroyActorElement(OwnedElementActor, Element)
58 Вызывает OwnedElementActors.Empty()
```

<a id="sym-360178"></a>

## UXRCreativeSelectionInteraction::OnUpdateModifierState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.cpp, строка 62 · function

```
void UXRCreativeSelectionInteraction::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 62–73

```
65 Если (ModifierID == AddToSelectionModifier)
67   Записывает в bAddToSelectionEnabled значение bIsOn
69 Иначе
69   Если (ModifierID == ToggleSelectionModifier)
71     Записывает в bToggleSelectionEnabled значение bIsOn
```

<a id="sym-360179"></a>

## UXRCreativeSelectionInteraction::IsHitByClick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.cpp, строка 76 · function

```
FInputRayHit UXRCreativeSelectionInteraction::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 76–91

```
78 Объявляет — FInputRayHit RayHit;
80 Объявляет — const FHitResult HitResult = TraceCallback(ClickPos);
81 Объявляет — AActor* HitActor = HitResult.GetActor();
82 Если (HitResult.bBlockingHit && CanSelectCallback(HitActor))
84   Записывает в RayHit.bHit значение true
85   Записывает в RayHit.HitDepth значение HitResult.Distance
86   Записывает в RayHit.bHasHitNormal значение true
87   Вызывает RayHit.SetHitObject(HitActor)
90 Возвращает RayHit
```

<a id="sym-360180"></a>

## UXRCreativeSelectionInteraction::AcquireActorElementHandle

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.cpp, строка 94 · function

```
FTypedElementHandle UXRCreativeSelectionInteraction::AcquireActorElementHandle(const AActor * Actor,const bool bAllowCreate)
```

AST · строки 94–113

```
96 Объявляет — TTypedElementOwnerScopedAccess<FActorElementData> ExistingElement = ActorElementOwnerStore.FindElementOwner(Actor);
97 Если (ExistingElement)
99   Возвращает ExistingElement->AcquireHandle()
102 Если (bAllowCreate)
104   Объявляет — TTypedElementOwnerScopedAccess<FActorElementData> NewElement = ActorElementOwnerStore.RegisterElementOwner(Actor, UEngineElementsLibrary::CreateActorElement(Actor));
105   Если (NewElement)
107     Вызывает OwnedElementActors.Add(Actor)
108     Возвращает NewElement->AcquireHandle()
112 Возвращает FTypedElementHandle()
```

<a id="sym-360181"></a>

## UXRCreativeSelectionInteraction::DefaultTrace

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.cpp, строка 116 · function

```
FHitResult UXRCreativeSelectionInteraction::DefaultTrace(const FInputDeviceRay & InRay) const
```

AST · строки 116–122

```
118 Объявляет — FCollisionObjectQueryParams QueryParams(FCollisionObjectQueryParams::AllObjects);
119 Объявляет — FHitResult Result;
120 Вызывает GetWorld()->LineTraceSingleByObjectType(Result, InRay.WorldRay.Origin, InRay.WorldRay.PointAt(RayLength), QueryParams)
121 Возвращает Result
```

<a id="sym-360182"></a>

## UXRCreativeSelectionInteraction::OnClicked

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.cpp, строка 125 · function

```
void UXRCreativeSelectionInteraction::OnClicked(const FInputDeviceRay & ClickPos)
```

AST с фрагментами · строки 125–160

```
127 Объявляет — UTypedElementSelectionSet* SelectionSet = WeakSelectionSet.Get();
128 Если (!ensure(SelectionSet))
130   Завершает вызов без значения
133 Объявляет — FCollisionObjectQueryParams QueryParams(FCollisionObjectQueryParams::AllObjects);
134 Объявляет — const FHitResult Result = TraceCallback(ClickPos);
135 Если (ensure(Result.bBlockingHit))
137   Вызывает ensure(CanSelectCallback(Result.GetActor()))
139   Объявляет — FTypedElementHandle HitActorHandle;
141   Ветка препроцессора — #if WITH_EDITOR
142     Если (GEditor && !GEditor->PlayWorld)
144       Записывает в HitActorHandle значение UEngineElementsLibrary::AcquireEditorActorElementHandle(Result.GetActor())
146     Фрагмент с неоднозначным синтаксисом — else
149   Записывает в HitActorHandle значение AcquireActorElementHandle(Result.GetActor(), true)
153   Вызывает SelectionSet->ClearSelection(FTypedElementSelectionOptions())
154   Вызывает SelectionSet->SelectElement(HitActorHandle, FTypedElementSelectionOptions())
156 Иначе
158   Вызывает SelectionSet->ClearSelection(FTypedElementSelectionOptions())
```

<a id="sym-360183"></a>

## UXRCreativeSelectionInteraction::UXRCreativeSelectionInteraction

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.h, строка 28 · prototype

```
UXRCreativeSelectionInteraction::UXRCreativeSelectionInteraction()
```

[Разбор связанной реализации](symbols-0361.md#sym-360175)

<a id="sym-360184"></a>

## UXRCreativeSelectionInteraction::Initialize

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.h, строка 37 · prototype

```
void UXRCreativeSelectionInteraction::Initialize(UTypedElementSelectionSet * InSelectionSet,FActorPredicate InCanSelectCallback=nullptr,FTraceMethod InTraceCallback=nullptr)
```

[Разбор связанной реализации](symbols-0361.md#sym-360176)

Комментарий исходника

```
Set up the Interaction, creates and registers Behaviors/etc. 

@param InSelectionSet the typed element selection set we maintain a weak pointer to and operate on
@param InCanSelectCallback this function will be called to determine if the selection can be changed to the specified actor (or null); when a tool is active, we may wish to lock selection
@param InTraceCallback can be provided to override the default scene trace implementation
```

<a id="sym-360185"></a>

## UXRCreativeSelectionInteraction::Shutdown

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.h, строка 42 · prototype

```
void UXRCreativeSelectionInteraction::Shutdown()
```

[Разбор связанной реализации](symbols-0361.md#sym-360177)

<a id="sym-360186"></a>

## UXRCreativeSelectionInteraction::GetInputBehaviors

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.h, строка 45 · function

```
const UInputBehaviorSet * UXRCreativeSelectionInteraction::GetInputBehaviors() const
```

AST · строки 45–45

```
45 Возвращает BehaviorSet
```

<a id="sym-360187"></a>

## UXRCreativeSelectionInteraction::IsHitByClick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.h, строка 48 · prototype

```
FInputRayHit UXRCreativeSelectionInteraction::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0361.md#sym-360179)

Комментарий исходника

```
IClickBehaviorTarget interface
```

<a id="sym-360188"></a>

## UXRCreativeSelectionInteraction::OnClicked

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.h, строка 49 · prototype

```
void UXRCreativeSelectionInteraction::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0361.md#sym-360182)

<a id="sym-360189"></a>

## UXRCreativeSelectionInteraction::OnUpdateModifierState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.h, строка 52 · prototype

```
void UXRCreativeSelectionInteraction::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0361.md#sym-360178)

Комментарий исходника

```
IModifierToggleBehaviorTarget interface
```

<a id="sym-360190"></a>

## UXRCreativeSelectionInteraction::AcquireActorElementHandle

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.h, строка 55 · prototype

```
FTypedElementHandle UXRCreativeSelectionInteraction::AcquireActorElementHandle(const AActor * Actor,const bool bAllowCreate)
```

[Разбор связанной реализации](symbols-0361.md#sym-360180)

<a id="sym-360191"></a>

## UXRCreativeSelectionInteraction::DefaultTrace

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.h, строка 57 · prototype

```
FHitResult UXRCreativeSelectionInteraction::DefaultTrace(const FInputDeviceRay & InRay) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360181)

<a id="sym-360192"></a>

## UXRCreativeSelectionInteraction::__anonae3a7c510102

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/SelectionInteraction.h, строка 75 · function

```
UXRCreativeSelectionInteraction::__anonae3a7c510102(AActor*)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — []
75 Возвращает true
```

<a id="sym-360193"></a>

## UXRCreativeTransformInteraction::Initialize

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.cpp, строка 21 · function

```
void UXRCreativeTransformInteraction::Initialize(TSharedRef<FCombinedTransformGizmoActorFactory> InGizmoActorFactory,UTypedElementSelectionSet * InSelectionSet,UInteractiveGizmoManager * InGizmoManager,TUniqueFunction<bool ()> InGizmoEnabledCallback)
```

AST · строки 21–45

```
27 Вызывает check(InSelectionSet && IsValid(InSelectionSet))
28 Вызывает check(InGizmoManager && IsValid(InGizmoManager))
30 Записывает в GizmoActorFactory значение InGizmoActorFactory
31 Записывает в WeakSelectionSet значение InSelectionSet
32 Записывает в WeakGizmoManager значение InGizmoManager
33 Записывает в GizmoEnabledCallback значение MoveTemp(InGizmoEnabledCallback)
35 Объявляет — UXRCreativeGizmoBuilder* GizmoBuilder = NewObject<UXRCreativeGizmoBuilder>();
36 Записывает в GizmoBuilder->GizmoActorBuilder значение GizmoActorFactory
37 Вызывает InGizmoManager->RegisterGizmoType(GizmoBuilderIdentifier, GizmoBuilder)
39 Записывает в SelectionChangedEventHandle значение InSelectionSet->OnChanged().AddWeakLambda(this, [this](const UTypedElementSelectionSet* InSelectionSet) { UpdateGizmoTargets(InSelectionSet); } )
```

<a id="sym-360194"></a>

## UXRCreativeTransformInteraction::Initialize::__anon63d989e20102

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.cpp, строка 41 · function

```
UXRCreativeTransformInteraction::Initialize::__anon63d989e20102(const UTypedElementSelectionSet* InSelectionSet)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [this]
42 Вызывает UpdateGizmoTargets(InSelectionSet)
```

<a id="sym-360195"></a>

## UXRCreativeTransformInteraction::Shutdown

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.cpp, строка 48 · function

```
void UXRCreativeTransformInteraction::Shutdown()
```

AST · строки 48–64

```
50 Если (SelectionChangedEventHandle.IsValid())
52   Если (UTypedElementSelectionSet* SelectionSet = WeakSelectionSet.Get())
54     Вызывает SelectionSet->OnChanged().Remove(SelectionChangedEventHandle)
57   Вызывает SelectionChangedEventHandle.Reset()
60 Если (WeakGizmoManager.IsValid())
62   Вызывает UpdateGizmoTargets(nullptr)
```

<a id="sym-360196"></a>

## UXRCreativeTransformInteraction::SetEnableScaling

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.cpp, строка 67 · function

```
void UXRCreativeTransformInteraction::SetEnableScaling(bool bEnable)
```

AST · строки 67–74

```
69 Если (bEnable != bEnableScaling)
71   Записывает в bEnableScaling значение bEnable
72   Вызывает ForceUpdateGizmoState()
```

<a id="sym-360197"></a>

## UXRCreativeTransformInteraction::SetEnableNonUniformScaling

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.cpp, строка 77 · function

```
void UXRCreativeTransformInteraction::SetEnableNonUniformScaling(bool bEnable)
```

AST · строки 77–84

```
79 Если (bEnable != bEnableNonUniformScaling)
81   Записывает в bEnableNonUniformScaling значение bEnable
82   Вызывает ForceUpdateGizmoState()
```

<a id="sym-360198"></a>

## UXRCreativeTransformInteraction::ForceUpdateGizmoState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.cpp, строка 87 · function

```
void UXRCreativeTransformInteraction::ForceUpdateGizmoState()
```

AST · строки 87–92

```
89 Объявляет — UTypedElementSelectionSet* SelectionSet = WeakSelectionSet.Get();
90 Вызывает ensure(SelectionSet)
91 Вызывает UpdateGizmoTargets(SelectionSet)
```

<a id="sym-360199"></a>

## UXRCreativeTransformInteraction::UpdateGizmoTargets

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.cpp, строка 95 · function

```
void UXRCreativeTransformInteraction::UpdateGizmoTargets(const UTypedElementSelectionSet * InSelectionSet)
```

AST · строки 95–178

```
97 Объявляет — UInteractiveGizmoManager* GizmoManager = WeakGizmoManager.Get();
98 Если (!ensure(GizmoManager))
100   Завершает вызов без значения
104 Если (TransformGizmo != nullptr)
106   Если (IsValid(TransformProxy))
108     Вызывает TransformProxy->OnEndTransformEdit.Remove(EndTransformEditHandle)
109     Вызывает TransformProxy->OnTransformChangedUndoRedo.Remove(TransformChangedUndoRedoHandle)
111   Вызывает EndTransformEditHandle.Reset()
112   Вызывает TransformChangedUndoRedoHandle.Reset()
113   Вызывает ManipulatedActors.Reset()
115   Вызывает GizmoManager->DestroyAllGizmosByOwner(this)
116   Записывает в TransformGizmo значение nullptr
117   Записывает в TransformProxy значение nullptr
121 Если (!InSelectionSet || GizmoEnabledCallback() == false)
123   Завершает вызов без значения
126 Объявляет — TArray<AActor*> Selection = InSelectionSet->GetSelectedObjects<AActor>();
127 Если (Selection.Num() == 0)
129   Завершает вызов без значения
132 Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
134 Вызывает ManipulatedActors.Reserve(Selection.Num())
135 Перебор — for (AActor* Actor : Selection)
137   Если (Actor && Actor->GetRootComponent())
139     Вызывает TransformProxy->AddComponent(Actor->GetRootComponent())
140     Вызывает ManipulatedActors.Add(Actor)
149 Записывает в EndTransformEditHandle значение TransformProxy->OnEndTransformEdit.AddWeakLambda(this, [this](UTransformProxy*) { NotifyActorsMoved(/*bFinished*/ true); })
152 Записывает в TransformChangedUndoRedoHandle значение TransformProxy->OnTransformChangedUndoRedo.AddWeakLambda(this, [this](UTransformProxy*, FTransform) { NotifyActorsMoved(/*bFinished*/ true); })
155 Объявляет — ETransformGizmoSubElements GizmoElements = ETransformGizmoSubElements::FullTranslateRotateScale;
156 Если (bEnableScaling == false)
158   Записывает в GizmoElements значение ETransformGizmoSubElements::StandardTranslateRotate
160 Иначе
160   Если (bEnableNonUniformScaling == false || Selection.Num() > 1)
163     Записывает в GizmoElements значение ETransformGizmoSubElements::TranslateRotateUniformScale
167 Записывает в GizmoActorFactory->EnableElements значение GizmoElements
168 Записывает в TransformGizmo значение CastChecked<UCombinedTransformGizmo>(GizmoManager->CreateGizmo(GizmoBuilderIdentifier, FString(), this))
169 Вызывает TransformGizmo->SetActiveTarget(TransformProxy)
171 Объявляет — AXRCreativeCombinedTransformGizmoActor* NewGizmoActor = CastChecked<AXRCreativeCombinedTransformGizmoActor>(TransformGizmo->GetGizmoActor());
173 Записывает в NewGizmoActor->WeakGizmoManager значение GizmoManager
```

<a id="sym-360200"></a>

## UXRCreativeTransformInteraction::UpdateGizmoTargets::__anon63d989e20202

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.cpp, строка 150 · function

```
UXRCreativeTransformInteraction::UpdateGizmoTargets::__anon63d989e20202(UTransformProxy*)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [this]
150 Вызывает NotifyActorsMoved(/*bFinished*/ true)
```

<a id="sym-360201"></a>

## UXRCreativeTransformInteraction::UpdateGizmoTargets::__anon63d989e20302

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.cpp, строка 153 · function

```
UXRCreativeTransformInteraction::UpdateGizmoTargets::__anon63d989e20302(UTransformProxy*, FTransform)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [this]
153 Вызывает NotifyActorsMoved(/*bFinished*/ true)
```

<a id="sym-360202"></a>

## UXRCreativeTransformInteraction::NotifyActorsMoved

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.cpp, строка 181 · function

```
void UXRCreativeTransformInteraction::NotifyActorsMoved(bool bFinished)
```

AST · строки 181–218

```
183 Ветка препроцессора — #if WITH_EDITOR
184   Если (!bFinished)
186     Завершает вызов без значения
189   Перебор — for (const TWeakObjectPtr<AActor>& WeakActor : ManipulatedActors)
191     Объявляет — AActor* Actor = WeakActor.Get();
192     Если (!Actor)
194       Переходит к следующей итерации — continue;
202     Перебор — for (UActorComponent* Comp : Actor->GetComponents())
204       Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Comp))
206         Если (PrimComp->IsRegistered() && PrimComp->IsPhysicsStateCreated())
208           Вызывает PrimComp->RecreatePhysicsState()
215     Вызывает Actor->PostEditMove(/*bFinished*/ true)
```

<a id="sym-360203"></a>

## UXRCreativeTransformInteraction::Initialize

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.h, строка 39 · prototype

```
void UXRCreativeTransformInteraction::Initialize(TSharedRef<FCombinedTransformGizmoActorFactory> InGizmoActorFactory,UTypedElementSelectionSet * InSelectionSet,UInteractiveGizmoManager * InGizmoManager,TUniqueFunction<bool ()> InGizmoEnabledCallback)
```

[Разбор связанной реализации](symbols-0361.md#sym-360193)

Комментарий исходника

```
Set up the transform interaction. 
@param InGizmoEnabledCallback callback that determines if Gizmo should be created and visible. For example during a Tool we generally want to hide the TRS Gizmo.
```

<a id="sym-360204"></a>

## UXRCreativeTransformInteraction::Shutdown

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.h, строка 44 · prototype

```
void UXRCreativeTransformInteraction::Shutdown()
```

[Разбор связанной реализации](symbols-0361.md#sym-360195)

<a id="sym-360205"></a>

## UXRCreativeTransformInteraction::SetEnableScaling

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.h, строка 47 · prototype

```
void UXRCreativeTransformInteraction::SetEnableScaling(bool bEnable)
```

[Разбор связанной реализации](symbols-0361.md#sym-360196)

<a id="sym-360206"></a>

## UXRCreativeTransformInteraction::SetEnableNonUniformScaling

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.h, строка 50 · prototype

```
void UXRCreativeTransformInteraction::SetEnableNonUniformScaling(bool bEnable)
```

[Разбор связанной реализации](symbols-0361.md#sym-360197)

<a id="sym-360207"></a>

## UXRCreativeTransformInteraction::ForceUpdateGizmoState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.h, строка 54 · prototype

```
void UXRCreativeTransformInteraction::ForceUpdateGizmoState()
```

[Разбор связанной реализации](symbols-0361.md#sym-360198)

Комментарий исходника

```
Recreate Gizmo. Call when external state changes, like set of selected objects
```

<a id="sym-360208"></a>

## UXRCreativeTransformInteraction::UpdateGizmoTargets

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.h, строка 78 · prototype

```
void UXRCreativeTransformInteraction::UpdateGizmoTargets(const UTypedElementSelectionSet * InSelectionSet)
```

[Разбор связанной реализации](symbols-0361.md#sym-360199)

<a id="sym-360209"></a>

## UXRCreativeTransformInteraction::NotifyActorsMoved

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.h, строка 80 · prototype

```
void UXRCreativeTransformInteraction::NotifyActorsMoved(bool bFinished)
```

[Разбор связанной реализации](symbols-0361.md#sym-360202)

<a id="sym-360210"></a>

## UXRCreativeTransformInteraction::__anon81dad2870102

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/TransformInteraction.h, строка 85 · function

```
UXRCreativeTransformInteraction::__anon81dad2870102()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [&]
85 Возвращает true
```

<a id="sym-360211"></a>

## UXRCreativeGizmoBuilder::UXRCreativeGizmoBuilder

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 17 · function

```
UXRCreativeGizmoBuilder::UXRCreativeGizmoBuilder()
```

AST · строки 17–22

```
19 Записывает в AxisPositionBuilderIdentifier значение UInteractiveGizmoManager::DefaultAxisPositionBuilderIdentifier
20 Записывает в PlanePositionBuilderIdentifier значение UInteractiveGizmoManager::DefaultPlanePositionBuilderIdentifier
21 Записывает в AxisAngleBuilderIdentifier значение UInteractiveGizmoManager::DefaultAxisAngleBuilderIdentifier
```

<a id="sym-360212"></a>

## UXRCreativeGizmoBuilder::BuildGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 24 · function

```
UInteractiveGizmo * UXRCreativeGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 24–51

```
28 Объявляет — UCombinedTransformGizmo* NewGizmo = NewObject<UXRCreativeGizmo>(SceneState.GizmoManager);
29 Вызывает NewGizmo->SetWorld(SceneState.World)
31 Объявляет — UGizmoViewContext* GizmoViewContext = SceneState.ToolManager->GetContextObjectStore()->FindContext<UGizmoViewContext>();
32 Вызывает check(IsValid(GizmoViewContext))
35 Вызывает NewGizmo->SetGizmoActorBuilder(GizmoActorBuilder ? GizmoActorBuilder : MakeShared<FCombinedTransformGizmoActorFactory>(GizmoViewContext))
37 Вызывает NewGizmo->SetSubGizmoBuilderIdentifiers(AxisPositionBuilderIdentifier, PlanePositionBuilderIdentifier, AxisAngleBuilderIdentifier)
40 Если (UpdateHoverFunction)
42   Вызывает NewGizmo->SetUpdateHoverFunction(UpdateHoverFunction)
45 Если (UpdateCoordSystemFunction)
47   Вызывает NewGizmo->SetUpdateCoordSystemFunction(UpdateCoordSystemFunction)
50 Возвращает NewGizmo
```

<a id="sym-360213"></a>

## UXRCreativeGizmo::Setup

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 57 · function

```
void UXRCreativeGizmo::Setup()
```

AST · строки 57–97

```
59 Вызывает Super::Setup()
62 Записывает в UpdateInteractingFunction значение [](UPrimitiveComponent* Component, bool bInteracting) { if (UXRCreativeGizmoMeshComponent* XrMeshComp = Cast<UXRCreativeGizmoMeshComponent>(Component)) { XrMeshComp->UpdateInteractingState(bInteracting); } }
73 Записывает в UpdateHoverFunction значение [](UPrimitiveComponent* Component, bool bHovering) { if (UXRCreativeGizmoMeshComponent* XrMeshComp = Cast<UXRCreativeGizmoMeshComponent>(Component)) { XrMeshComp->UpdateHoverState(bHovering); } }
81 Записывает в UpdateCoordSystemFunction значение [this](UPrimitiveComponent* Component, EToolContextCoordinateSystem CoordSystem) { const bool bWorld = CoordSystem == EToolContextCoordinateSystem::World; if (UGizmoBaseComponent* GizmoBase = Cast<UGizmoBaseComponent>(Component)) { GizmoBase->UpdateWorldLocalState(bWorld); } else if (UXRCreativeGizmoMeshComponent* XrMeshComp = Cast<UXRCreativeGizmoMeshComponent>(Component)) { FViewCameraState CameraState; GetGizmoManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState); const FTransform Transform = XrMeshComp->CalcViewDependent(CameraState, CoordSystem); XrMeshComp->SetRelativeTransform(Transform); } }
```

<a id="sym-360214"></a>

## UXRCreativeGizmo::Setup::__anona647c91c0102

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 63 · function

```
UXRCreativeGizmo::Setup::__anona647c91c0102(UPrimitiveComponent* Component, bool bInteracting)
```

Лямбда AST · строки 63–68

```
62 Захват лямбды — []
64 Если (UXRCreativeGizmoMeshComponent* XrMeshComp = Cast<UXRCreativeGizmoMeshComponent>(Component))
66   Вызывает XrMeshComp->UpdateInteractingState(bInteracting)
```

<a id="sym-360215"></a>

## UXRCreativeGizmo::Setup::__anona647c91c0202

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 74 · function

```
UXRCreativeGizmo::Setup::__anona647c91c0202(UPrimitiveComponent* Component, bool bHovering)
```

Лямбда AST · строки 74–79

```
73 Захват лямбды — []
75 Если (UXRCreativeGizmoMeshComponent* XrMeshComp = Cast<UXRCreativeGizmoMeshComponent>(Component))
77   Вызывает XrMeshComp->UpdateHoverState(bHovering)
```

<a id="sym-360216"></a>

## UXRCreativeGizmo::Setup::__anona647c91c0302

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 82 · function

```
UXRCreativeGizmo::Setup::__anona647c91c0302(UPrimitiveComponent* Component, EToolContextCoordinateSystem CoordSystem)
```

Лямбда AST · строки 82–96

```
81 Захват лямбды — [this]
83 Объявляет — const bool bWorld = CoordSystem == EToolContextCoordinateSystem::World;
84 Если (UGizmoBaseComponent* GizmoBase = Cast<UGizmoBaseComponent>(Component))
86   Вызывает GizmoBase->UpdateWorldLocalState(bWorld)
88 Иначе
88   Если (UXRCreativeGizmoMeshComponent* XrMeshComp = Cast<UXRCreativeGizmoMeshComponent>(Component))
90     Объявляет — FViewCameraState CameraState;
91     Вызывает GetGizmoManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
93     Объявляет — const FTransform Transform = XrMeshComp->CalcViewDependent(CameraState, CoordSystem);
94     Вызывает XrMeshComp->SetRelativeTransform(Transform)
```

<a id="sym-360217"></a>

## UXRCreativeGizmo::Tick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 100 · function

```
void UXRCreativeGizmo::Tick(float DeltaTime)
```

AST · строки 100–123

```
102 Вызывает Super::Tick(DeltaTime)
104 Если (ACombinedTransformGizmoActor* Actor = GetGizmoActor())
106   Объявляет — UInteractiveGizmoManager* GizmoManager = GetGizmoManager();
108   Объявляет — FViewCameraState CameraState;
109   Вызывает GizmoManager->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
111   Объявляет — const double GizmoDist = (Actor->GetActorLocation() - CameraState.Position).Length();
113   Объявляет — const double ConstantScreenSizeBeyondDist = 300.0;
114   Объявляет — const double ScaleFactor = FMath::Max(ConstantScreenSizeBeyondDist, GizmoDist) / ConstantScreenSizeBeyondDist;
115   Вызывает Actor->GetRootComponent()->SetRelativeScale3D(FVector(ScaleFactor))
117   Объявляет — const bool bLocal = GizmoManager->GetContextQueriesAPI()->GetCurrentCoordinateSystem() == EToolContextCoordinateSystem::Local;
118   Если (!bLocal)
120     Вызывает Actor->GetRootComponent()->SetWorldRotation(FQuat::Identity)
```

<a id="sym-360218"></a>

## UXRCreativeGizmo::AddAxisTranslationGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 126 · function

```
UInteractiveGizmo * UXRCreativeGizmo::AddAxisTranslationGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 126–157

```
129 Объявляет — UAxisPositionGizmo* Gizmo = Cast<UAxisPositionGizmo>(Super::AddAxisTranslationGizmo(Params, SharedState));
130 Если (!ensure(Gizmo))
132   Возвращает nullptr
135 Если (UpdateInteractingFunction)
137   Если (UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(Gizmo->HitTarget.GetObject()))
139     Записывает в HitTarget->UpdateInteractingFunction значение [Component = Params.Component, this](bool bInteracting) { this->UpdateInteractingFunction(Component, bInteracting); }
144     Записывает в HitTarget->UpdateHoverFunction значение [Component = Params.Component, this](bool bHovering) { this->UpdateHoverFunction(Component, bHovering); }
151 Если (UXRCreativeGizmoMeshComponent* XrMeshComp = Cast<UXRCreativeGizmoMeshComponent>(Params.Component))
153   Записывает в XrMeshComp->AxisSource значение Gizmo->AxisSource.GetInterface()
156 Возвращает Gizmo
```

<a id="sym-360219"></a>

## UXRCreativeGizmo::AddAxisTranslationGizmo::__anona647c91c0402

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 140 · function

```
UXRCreativeGizmo::AddAxisTranslationGizmo::__anona647c91c0402(bool bInteracting)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [Component = Params.Component, this]
141 Вызывает this->UpdateInteractingFunction(Component, bInteracting)
```

<a id="sym-360220"></a>

## UXRCreativeGizmo::AddAxisTranslationGizmo::__anona647c91c0502

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 145 · function

```
UXRCreativeGizmo::AddAxisTranslationGizmo::__anona647c91c0502(bool bHovering)
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [Component = Params.Component, this]
146 Вызывает this->UpdateHoverFunction(Component, bHovering)
```

<a id="sym-360221"></a>

## UXRCreativeGizmo::AddPlaneTranslationGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 159 · function

```
UInteractiveGizmo * UXRCreativeGizmo::AddPlaneTranslationGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 159–190

```
162 Объявляет — UPlanePositionGizmo* Gizmo = Cast<UPlanePositionGizmo>(Super::AddPlaneTranslationGizmo(Params, SharedState));
163 Если (!ensure(Gizmo))
165   Возвращает nullptr
168 Если (UpdateInteractingFunction)
170   Если (UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(Gizmo->HitTarget.GetObject()))
172     Записывает в HitTarget->UpdateInteractingFunction значение [Component = Params.Component, this](bool bInteracting) { this->UpdateInteractingFunction(Component, bInteracting); }
177     Записывает в HitTarget->UpdateHoverFunction значение [Component = Params.Component, this](bool bHovering) { this->UpdateHoverFunction(Component, bHovering); }
184 Если (UXRCreativeGizmoMeshComponent* XrMeshComp = Cast<UXRCreativeGizmoMeshComponent>(Params.Component))
186   Записывает в XrMeshComp->AxisSource значение Gizmo->AxisSource.GetInterface()
189 Возвращает Gizmo
```

<a id="sym-360222"></a>

## UXRCreativeGizmo::AddPlaneTranslationGizmo::__anona647c91c0602

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 173 · function

```
UXRCreativeGizmo::AddPlaneTranslationGizmo::__anona647c91c0602(bool bInteracting)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [Component = Params.Component, this]
174 Вызывает this->UpdateInteractingFunction(Component, bInteracting)
```

<a id="sym-360223"></a>

## UXRCreativeGizmo::AddPlaneTranslationGizmo::__anona647c91c0702

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 178 · function

```
UXRCreativeGizmo::AddPlaneTranslationGizmo::__anona647c91c0702(bool bHovering)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [Component = Params.Component, this]
179 Вызывает this->UpdateHoverFunction(Component, bHovering)
```

<a id="sym-360224"></a>

## UXRCreativeGizmo::AddAxisRotationGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 192 · function

```
UInteractiveGizmo * UXRCreativeGizmo::AddAxisRotationGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 192–223

```
195 Объявляет — UAxisAngleGizmo* Gizmo = Cast<UAxisAngleGizmo>(Super::AddAxisRotationGizmo(Params, SharedState));
196 Если (!ensure(Gizmo))
198   Возвращает nullptr
201 Если (UpdateInteractingFunction)
203   Если (UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(Gizmo->HitTarget.GetObject()))
205     Записывает в HitTarget->UpdateInteractingFunction значение [Component = Params.Component, this](bool bInteracting) { this->UpdateInteractingFunction(Component, bInteracting); }
210     Записывает в HitTarget->UpdateHoverFunction значение [Component = Params.Component, this](bool bHovering) { this->UpdateHoverFunction(Component, bHovering); }
217 Если (UXRCreativeGizmoMeshComponent* XrMeshComp = Cast<UXRCreativeGizmoMeshComponent>(Params.Component))
219   Записывает в XrMeshComp->AxisSource значение Gizmo->AxisSource.GetInterface()
222 Возвращает Gizmo
```

<a id="sym-360225"></a>

## UXRCreativeGizmo::AddAxisRotationGizmo::__anona647c91c0802

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 206 · function

```
UXRCreativeGizmo::AddAxisRotationGizmo::__anona647c91c0802(bool bInteracting)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [Component = Params.Component, this]
207 Вызывает this->UpdateInteractingFunction(Component, bInteracting)
```

<a id="sym-360226"></a>

## UXRCreativeGizmo::AddAxisRotationGizmo::__anona647c91c0902

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 211 · function

```
UXRCreativeGizmo::AddAxisRotationGizmo::__anona647c91c0902(bool bHovering)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [Component = Params.Component, this]
212 Вызывает this->UpdateHoverFunction(Component, bHovering)
```

<a id="sym-360227"></a>

## UXRCreativeGizmo::AddAxisScaleGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 225 · function

```
UInteractiveGizmo * UXRCreativeGizmo::AddAxisScaleGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 225–256

```
228 Объявляет — UAxisPositionGizmo* Gizmo = Cast<UAxisPositionGizmo>(Super::AddAxisScaleGizmo(Params, SharedState));
229 Если (!ensure(Gizmo))
231   Возвращает nullptr
234 Если (UpdateInteractingFunction)
236   Если (UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(Gizmo->HitTarget.GetObject()))
238     Записывает в HitTarget->UpdateInteractingFunction значение [Component = Params.Component, this](bool bInteracting) { this->UpdateInteractingFunction(Component, bInteracting); }
243     Записывает в HitTarget->UpdateHoverFunction значение [Component = Params.Component, this](bool bHovering) { this->UpdateHoverFunction(Component, bHovering); }
250 Если (UXRCreativeGizmoMeshComponent* XrMeshComp = Cast<UXRCreativeGizmoMeshComponent>(Params.Component))
252   Записывает в XrMeshComp->AxisSource значение Gizmo->AxisSource.GetInterface()
255 Возвращает Gizmo
```

<a id="sym-360228"></a>

## UXRCreativeGizmo::AddAxisScaleGizmo::__anona647c91c0a02

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 239 · function

```
UXRCreativeGizmo::AddAxisScaleGizmo::__anona647c91c0a02(bool bInteracting)
```

Лямбда AST · строки 239–241

```
238 Захват лямбды — [Component = Params.Component, this]
240 Вызывает this->UpdateInteractingFunction(Component, bInteracting)
```

<a id="sym-360229"></a>

## UXRCreativeGizmo::AddAxisScaleGizmo::__anona647c91c0b02

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 244 · function

```
UXRCreativeGizmo::AddAxisScaleGizmo::__anona647c91c0b02(bool bHovering)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [Component = Params.Component, this]
245 Вызывает this->UpdateHoverFunction(Component, bHovering)
```

<a id="sym-360230"></a>

## UXRCreativeGizmo::AddPlaneScaleGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 258 · function

```
UInteractiveGizmo * UXRCreativeGizmo::AddPlaneScaleGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 258–289

```
261 Объявляет — UPlanePositionGizmo* Gizmo = Cast<UPlanePositionGizmo>(Super::AddPlaneScaleGizmo(Params, SharedState));
262 Если (!ensure(Gizmo))
264   Возвращает nullptr
267 Если (UpdateInteractingFunction)
269   Если (UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(Gizmo->HitTarget.GetObject()))
271     Записывает в HitTarget->UpdateInteractingFunction значение [Component = Params.Component, this](bool bInteracting) { this->UpdateInteractingFunction(Component, bInteracting); }
276     Записывает в HitTarget->UpdateHoverFunction значение [Component = Params.Component, this](bool bHovering) { this->UpdateHoverFunction(Component, bHovering); }
283 Если (UXRCreativeGizmoMeshComponent* XrMeshComp = Cast<UXRCreativeGizmoMeshComponent>(Params.Component))
285   Записывает в XrMeshComp->AxisSource значение Gizmo->AxisSource.GetInterface()
288 Возвращает Gizmo
```

<a id="sym-360231"></a>

## UXRCreativeGizmo::AddPlaneScaleGizmo::__anona647c91c0c02

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 272 · function

```
UXRCreativeGizmo::AddPlaneScaleGizmo::__anona647c91c0c02(bool bInteracting)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [Component = Params.Component, this]
273 Вызывает this->UpdateInteractingFunction(Component, bInteracting)
```

<a id="sym-360232"></a>

## UXRCreativeGizmo::AddPlaneScaleGizmo::__anona647c91c0d02

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 277 · function

```
UXRCreativeGizmo::AddPlaneScaleGizmo::__anona647c91c0d02(bool bHovering)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [Component = Params.Component, this]
278 Вызывает this->UpdateHoverFunction(Component, bHovering)
```

<a id="sym-360233"></a>

## UXRCreativeGizmo::AddUniformScaleGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 291 · function

```
UInteractiveGizmo * UXRCreativeGizmo::AddUniformScaleGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 291–322

```
294 Объявляет — UPlanePositionGizmo* Gizmo = Cast<UPlanePositionGizmo>(Super::AddUniformScaleGizmo(Params, SharedState));
295 Если (!ensure(Gizmo))
297   Возвращает nullptr
300 Если (UpdateInteractingFunction)
302   Если (UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(Gizmo->HitTarget.GetObject()))
304     Записывает в HitTarget->UpdateInteractingFunction значение [Component = Params.Component, this](bool bInteracting) { this->UpdateInteractingFunction(Component, bInteracting); }
309     Записывает в HitTarget->UpdateHoverFunction значение [Component = Params.Component, this](bool bHovering) { this->UpdateHoverFunction(Component, bHovering); }
316 Если (UXRCreativeGizmoMeshComponent* XrMeshComp = Cast<UXRCreativeGizmoMeshComponent>(Params.Component))
318   Записывает в XrMeshComp->AxisSource значение Gizmo->AxisSource.GetInterface()
321 Возвращает Gizmo
```

<a id="sym-360234"></a>

## UXRCreativeGizmo::AddUniformScaleGizmo::__anona647c91c0e02

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 305 · function

```
UXRCreativeGizmo::AddUniformScaleGizmo::__anona647c91c0e02(bool bInteracting)
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [Component = Params.Component, this]
306 Вызывает this->UpdateInteractingFunction(Component, bInteracting)
```

<a id="sym-360235"></a>

## UXRCreativeGizmo::AddUniformScaleGizmo::__anona647c91c0f02

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 310 · function

```
UXRCreativeGizmo::AddUniformScaleGizmo::__anona647c91c0f02(bool bHovering)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [Component = Params.Component, this]
311 Вызывает this->UpdateHoverFunction(Component, bHovering)
```

<a id="sym-360236"></a>

## UXRCreativeGizmoMeshComponent::Initialize

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 328 · function

```
void UXRCreativeGizmoMeshComponent::Initialize()
```

AST · строки 328–339

```
330 Объявляет — const int32 NumMaterials = GetNumMaterials();
331 Вызывает Materials.Empty(NumMaterials)
332 Цикл — for (int MaterialIdx = 0; MaterialIdx < NumMaterials; ++MaterialIdx)
334   Объявляет — UMaterialInterface* BaseMaterial = GetMaterial(MaterialIdx);
335   Объявляет — UMaterialInstanceDynamic* Dynamic = UMaterialInstanceDynamic::Create(BaseMaterial, this);
336   Вызывает SetMaterial(MaterialIdx, Dynamic)
337   Вызывает Materials.Add(Dynamic)
```

<a id="sym-360237"></a>

## UXRCreativeGizmoMeshComponent::UpdateHoverState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 342 · function

```
void UXRCreativeGizmoMeshComponent::UpdateHoverState(bool bNewHovering)
```

AST · строки 342–358

```
344 Если (bHovering == bNewHovering)
346   Завершает вызов без значения
349 Записывает в bHovering значение bNewHovering
351 Вызывает OnHoveringChanged.Broadcast(this, bNewHovering)
353 Объявляет — static const FName HoverMaterialParameterName("GizmoComponentHovering");
354 Перебор — for (UMaterialInstanceDynamic* Material : Materials)
356   Вызывает Material->SetScalarParameterValue(HoverMaterialParameterName, bHovering ? 1.0f : 0.0f)
```

<a id="sym-360238"></a>

## UXRCreativeGizmoMeshComponent::UpdateInteractingState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 361 · function

```
void UXRCreativeGizmoMeshComponent::UpdateInteractingState(bool bNewInteracting)
```

AST · строки 361–377

```
363 Если (bInteracting == bNewInteracting)
365   Завершает вызов без значения
368 Записывает в bInteracting значение bNewInteracting
370 Вызывает OnInteractingChanged.Broadcast(this, bNewInteracting)
372 Объявляет — static const FName InteractingMaterialParameterName("GizmoComponentInteracting");
373 Перебор — for (UMaterialInstanceDynamic* Material : Materials)
375   Вызывает Material->SetScalarParameterValue(InteractingMaterialParameterName, bInteracting ? 1.0f : 0.0f)
```

<a id="sym-360239"></a>

## UXRCreativeGizmoMeshComponent::CalcViewDependent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 380 · function

```
FTransform UXRCreativeGizmoMeshComponent::CalcViewDependent(const FViewCameraState & InView,EToolContextCoordinateSystem InCoords) const
```

AST · строки 380–447

```
385 Вызывает check(AxisSource)
387 Объявляет — UXRCreativeGizmoMeshComponent* Archetype = CastChecked<UXRCreativeGizmoMeshComponent>(GetArchetype());
389 Объявляет — FTransform ResultTransform = Archetype->GetRelativeTransform();
391 Объявляет — FVector WorldAxisDirection, WorldAxisTangentX, WorldAxisTangentY;
392 Объявляет — FVector CompLocalAxisDirection, CompLocalAxisTangentX, CompLocalAxisTangentY;
394 Объявляет — const FTransform& GizmoTransform = GetAttachmentRoot()->GetComponentTransform();
396 Объявляет — const bool bWorld = InCoords == EToolContextCoordinateSystem::World;
397 Если (bWorld)
399   Вызывает AxisSource->GetAxisFrame(CompLocalAxisDirection, CompLocalAxisTangentX, CompLocalAxisTangentY)
400   Записывает в WorldAxisDirection значение CompLocalAxisDirection
401   Записывает в WorldAxisTangentX значение CompLocalAxisTangentX
402   Записывает в WorldAxisTangentY значение CompLocalAxisTangentY
404 Иначе
406   Вызывает AxisSource->GetAxisFrame(WorldAxisDirection, WorldAxisTangentX, WorldAxisTangentY)
407   Записывает в CompLocalAxisDirection значение GizmoTransform.InverseTransformVectorNoScale(WorldAxisDirection)
408   Записывает в CompLocalAxisTangentX значение GizmoTransform.InverseTransformVectorNoScale(WorldAxisTangentX)
409   Записывает в CompLocalAxisTangentY значение GizmoTransform.InverseTransformVectorNoScale(WorldAxisTangentY)
412 Объявляет — const FVector ViewDirection = (GizmoTransform.GetLocation() - InView.Position).GetSafeNormal();
413 Объявляет — const float ViewDotAxisDirection = ViewDirection.Dot(WorldAxisDirection);
414 Объявляет — const float ViewDotAxisTangentX = ViewDirection.Dot(WorldAxisTangentX);
415 Объявляет — const float ViewDotAxisTangentY = ViewDirection.Dot(WorldAxisTangentY);
417 Если (HideAbsoluteViewDotThreshold > 0.0f && FMath::Abs(ViewDotAxisDirection) <= HideAbsoluteViewDotThreshold)
419   Вызывает ResultTransform.SetScale3D(FVector::ZeroVector)
420   Возвращает ResultTransform
423 Объявляет — FVector ReflectionScale = FVector::OneVector;
425 Если (bReflectOnPrimaryAxis && ViewDotAxisDirection > 0.0f)
427   Обновляет ReflectionScale операцией += с CompLocalAxisDirection * -2.0
430 Если (bReflectOnTangentAxes)
432   Если (ViewDotAxisTangentX > 0.0f)
434     Обновляет ReflectionScale операцией += с CompLocalAxisTangentX * -2.0
437   Если (ViewDotAxisTangentY > 0.0f)
439     Обновляет ReflectionScale операцией += с CompLocalAxisTangentY * -2.0
443 Объявляет — const FTransform ReflectScale = FTransform(FQuat::Identity, FVector::ZeroVector, ReflectionScale);
444 Записывает в ResultTransform значение ResultTransform * ReflectScale
446 Возвращает ResultTransform
```

<a id="sym-360240"></a>

## AXRCreativeCombinedTransformGizmoActor::AXRCreativeCombinedTransformGizmoActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 453 · function

```
AXRCreativeCombinedTransformGizmoActor::AXRCreativeCombinedTransformGizmoActor()
```

AST · строки 453–492

```
455 Записывает в XRSceneRoot значение RootComponent
457 Записывает в TranslateX значение XRTranslateX = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("TranslateX")
458 Вызывает TranslateX->SetupAttachment(GetRootComponent())
459 Записывает в TranslateY значение XRTranslateY = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("TranslateY")
460 Вызывает TranslateY->SetupAttachment(GetRootComponent())
461 Записывает в TranslateZ значение XRTranslateZ = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("TranslateZ")
462 Вызывает TranslateZ->SetupAttachment(GetRootComponent())
463 Записывает в TranslateYZ значение XRTranslateYZ = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("TranslateYZ")
464 Вызывает TranslateYZ->SetupAttachment(GetRootComponent())
465 Записывает в TranslateXZ значение XRTranslateXZ = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("TranslateXZ")
466 Вызывает TranslateXZ->SetupAttachment(GetRootComponent())
467 Записывает в TranslateXY значение XRTranslateXY = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("TranslateXY")
468 Вызывает TranslateXY->SetupAttachment(GetRootComponent())
471 Записывает в RotateX значение XRRotateX = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("RotateX")
472 Вызывает RotateX->SetupAttachment(GetRootComponent())
473 Записывает в RotateY значение XRRotateY = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("RotateY")
474 Вызывает RotateY->SetupAttachment(GetRootComponent())
475 Записывает в RotateZ значение XRRotateZ = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("RotateZ")
476 Вызывает RotateZ->SetupAttachment(GetRootComponent())
478 Записывает в UniformScale значение XRUniformScale = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("UniformScale")
479 Вызывает UniformScale->SetupAttachment(GetRootComponent())
480 Записывает в AxisScaleX значение XRAxisScaleX = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("AxisScaleX")
481 Вызывает AxisScaleX->SetupAttachment(GetRootComponent())
482 Записывает в AxisScaleY значение XRAxisScaleY = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("AxisScaleY")
483 Вызывает AxisScaleY->SetupAttachment(GetRootComponent())
484 Записывает в AxisScaleZ значение XRAxisScaleZ = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("AxisScaleZ")
485 Вызывает AxisScaleZ->SetupAttachment(GetRootComponent())
486 Записывает в PlaneScaleYZ значение XRPlaneScaleYZ = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("AxisScaleYZ")
487 Вызывает PlaneScaleYZ->SetupAttachment(GetRootComponent())
488 Записывает в PlaneScaleXZ значение XRPlaneScaleXZ = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("AxisScaleXZ")
489 Вызывает PlaneScaleXZ->SetupAttachment(GetRootComponent())
490 Записывает в PlaneScaleXY значение XRPlaneScaleXY = CreateOptionalDefaultSubobject<UXRCreativeGizmoMeshComponent>("AxisScaleXY")
491 Вызывает PlaneScaleXY->SetupAttachment(GetRootComponent())
```

<a id="sym-360241"></a>

## AXRCreativeCombinedTransformGizmoActor::SetEnabledElements

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeGizmos.cpp, строка 495 · function

```
void AXRCreativeCombinedTransformGizmoActor::SetEnabledElements(ETransformGizmoSubElements EnableElements)
```

AST с фрагментами · строки 495–597

```
497 Объявляет — const bool bEnableTranslateAxisX = (EnableElements & ETransformGizmoSubElements::TranslateAxisX) != ETransformGizmoSubElements::None;
498 Объявляет — const bool bEnableTranslateAxisY = (EnableElements & ETransformGizmoSubElements::TranslateAxisY) != ETransformGizmoSubElements::None;
499 Объявляет — const bool bEnableTranslateAxisZ = (EnableElements & ETransformGizmoSubElements::TranslateAxisZ) != ETransformGizmoSubElements::None;
500 Если (TranslateX)
502   Вызывает TranslateX->SetVisibility(bEnableTranslateAxisX, true)
504 Если (TranslateY)
506   Вызывает TranslateY->SetVisibility(bEnableTranslateAxisY, true)
508 Если (TranslateZ)
510   Вызывает TranslateZ->SetVisibility(bEnableTranslateAxisZ, true)
513 Объявляет — const bool bEnableTransplatePlaneYZ = (EnableElements & ETransformGizmoSubElements::TranslatePlaneYZ) != ETransformGizmoSubElements::None;
514 Объявляет — const bool bEnableTransplatePlaneXZ = (EnableElements & ETransformGizmoSubElements::TranslatePlaneXZ) != ETransformGizmoSubElements::None;
515 Объявляет — const bool bEnableTransplatePlaneXY = (EnableElements & ETransformGizmoSubElements::TranslatePlaneXY) != ETransformGizmoSubElements::None;
516 Если (TranslateYZ)
518   Вызывает TranslateYZ->SetVisibility(bEnableTransplatePlaneYZ, true)
520 Если (TranslateXZ)
522   Вызывает TranslateXZ->SetVisibility(bEnableTransplatePlaneXZ, true)
524 Если (TranslateXY)
526   Вызывает TranslateXY->SetVisibility(bEnableTransplatePlaneXY, true)
529 Объявляет — const bool bEnableRotateAxisX = (EnableElements & ETransformGizmoSubElements::RotateAxisX) != ETransformGizmoSubElements::None;
530 Объявляет — const bool bEnableRotateAxisY = (EnableElements & ETransformGizmoSubElements::RotateAxisY) != ETransformGizmoSubElements::None;
531 Объявляет — const bool bEnableRotateAxisZ = (EnableElements & ETransformGizmoSubElements::RotateAxisZ) != ETransformGizmoSubElements::None;
532 Если (RotateX)
534   Вызывает RotateX->SetVisibility(bEnableRotateAxisX, true)
536 Если (RotateY)
538   Вызывает RotateY->SetVisibility(bEnableRotateAxisY, true)
540 Если (RotateZ)
542   Вызывает RotateZ->SetVisibility(bEnableRotateAxisZ, true)
545 Ветка препроцессора — #if 0
547   Объявляет — const bool bAnyRotate = bEnableRotateAxisX || bEnableRotateAxisY || bEnableRotateAxisZ;
548   Если (bAnyRotate)
550     Объявляет — UGizmoCircleComponent* RotationSphereComp = XR UGizmoCircleComponent* RotationSphereComp = CreateOptionalDefaultSubobject<UGizmoCircleComponent>("RotationSphere");
551     Вызывает RotationSphereComp->SetupAttachment(GetRootComponent())
552     Записывает в RotationSphereComp->Color значение FLinearColor::Gray
553     Записывает в RotationSphereComp->Thickness значение GizmoLineThickness * 0.5f
554     Записывает в RotationSphereComp->Radius значение 120.0f
555     Записывает в RotationSphereComp->bViewAligned значение true
556     Вызывает RotationSphereComp->NotifyExternalPropertyUpdates()
557     Записывает в RotationSphere значение RotationSphereComp
561 Объявляет — const bool bEnableScaleUniform = (EnableElements & ETransformGizmoSubElements::ScaleUniform) != ETransformGizmoSubElements::None;
562 Объявляет — const bool bEnableScaleAxisX = (EnableElements & ETransformGizmoSubElements::ScaleAxisX) != ETransformGizmoSubElements::None;
563 Объявляет — const bool bEnableScaleAxisY = (EnableElements & ETransformGizmoSubElements::ScaleAxisY) != ETransformGizmoSubElements::None;
564 Объявляет — const bool bEnableScaleAxisZ = (EnableElements & ETransformGizmoSubElements::ScaleAxisZ) != ETransformGizmoSubElements::None;
565 Если (UniformScale)
567   Вызывает UniformScale->SetVisibility(bEnableScaleUniform, true)
569 Если (AxisScaleX)
571   Вызывает AxisScaleX->SetVisibility(bEnableScaleAxisX, true)
573 Если (AxisScaleY)
575   Вызывает AxisScaleY->SetVisibility(bEnableScaleAxisY, true)
577 Если (AxisScaleZ)
579   Вызывает AxisScaleZ->SetVisibility(bEnableScaleAxisZ, true)
582 Объявляет — const bool bEnableScalePlaneYZ = (EnableElements & ETransformGizmoSubElements::ScalePlaneYZ) != ETransformGizmoSubElements::None;
583 Объявляет — const bool bEnableScalePlaneXZ = (EnableElements & ETransformGizmoSubElements::ScalePlaneXZ) != ETransformGizmoSubElements::None;
584 Объявляет — const bool bEnableScalePlaneXY = (EnableElements & ETransformGizmoSubElements::ScalePlaneXY) != ETransformGizmoSubElements::None;
585 Если (PlaneScaleYZ)
587   Вызывает PlaneScaleYZ->SetVisibility(bEnableScalePlaneYZ, true)
589 Если (PlaneScaleXZ)
591   Вызывает PlaneScaleXZ->SetVisibility(bEnableScalePlaneXZ, true)
593 Если (PlaneScaleXY)
595   Вызывает PlaneScaleXY->SetVisibility(bEnableScalePlaneXY, true)
```

<a id="sym-360242"></a>

## FXRCreativeToolsContextQueriesImpl::FXRCreativeToolsContextQueriesImpl

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 45 · function

```
FXRCreativeToolsContextQueriesImpl::FXRCreativeToolsContextQueriesImpl(UInteractiveToolsContext * InContext,UXRCreativeITFComponent * InToolsComp)
```

AST · строки 45–50

```
46 Инициализирует — : ToolsContext(InContext) , ToolsComp(InToolsComp) , ContextActor(Cast<APawn>(InToolsComp->GetOwner()))
49 Пустое тело функции.
```

<a id="sym-360243"></a>

## FXRCreativeToolsContextQueriesImpl::UpdateActiveViewport

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 52 · function

```
void FXRCreativeToolsContextQueriesImpl::UpdateActiveViewport(FViewport * Viewport)
```

Выполняет присваивание ActiveViewport из Viewport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в ActiveViewport значение Viewport
```

<a id="sym-360244"></a>

## FXRCreativeToolsContextQueriesImpl::GetCurrentEditingWorld

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 57 · function

```
UWorld * FXRCreativeToolsContextQueriesImpl::GetCurrentEditingWorld() const
```

Возвращает результат ToolsContext->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает ToolsContext->GetWorld()
```

<a id="sym-360245"></a>

## FXRCreativeToolsContextQueriesImpl::GetCurrentSelectionState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 62 · function

```
void FXRCreativeToolsContextQueriesImpl::GetCurrentSelectionState(FToolBuilderState & StateOut) const
```

AST · строки 62–72

```
64 Записывает в StateOut.ToolManager значение ToolsContext->ToolManager
65 Записывает в StateOut.TargetManager значение ToolsContext->TargetManager
66 Записывает в StateOut.GizmoManager значение ToolsContext->GizmoManager
67 Записывает в StateOut.World значение ToolsContext->GetWorld()
69 Объявляет — UTypedElementSelectionSet* SelectionSet = ToolsComp->GetSelectionSet();
70 Вызывает StateOut.SelectedActors.Append(SelectionSet->GetSelectedObjects<AActor>())
71 Вызывает StateOut.SelectedComponents.Append(SelectionSet->GetSelectedObjects<USceneComponent>())
```

<a id="sym-360246"></a>

## FXRCreativeToolsContextQueriesImpl::GetCurrentViewState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 74 · function

```
void FXRCreativeToolsContextQueriesImpl::GetCurrentViewState(FViewCameraState & StateOut) const
```

AST · строки 74–92

```
76 Если (!ContextActor)
78   Завершает вызов без значения
81 Объявляет — FVector Location;
82 Объявляет — FRotator Rotation;
83 Вызывает ContextActor->GetActorEyesViewPoint(Location, Rotation)
85 Записывает в StateOut.Position значение Location
86 Записывает в StateOut.Orientation значение Rotation.Quaternion()
87 Записывает в StateOut.HorizontalFOVDegrees значение 90
88 Записывает в StateOut.OrthoWorldCoordinateWidth значение 1
89 Записывает в StateOut.AspectRatio значение 1.0
90 Записывает в StateOut.bIsOrthographic значение false
91 Записывает в StateOut.bIsVR значение true
```

<a id="sym-360247"></a>

## FXRCreativeToolsContextQueriesImpl::GetCurrentCoordinateSystem

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 94 · function

```
EToolContextCoordinateSystem FXRCreativeToolsContextQueriesImpl::GetCurrentCoordinateSystem() const
```

Возвращает результат ToolsComp->GetCurrentCoordinateSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает ToolsComp->GetCurrentCoordinateSystem()
```

<a id="sym-360248"></a>

## FXRCreativeToolsContextQueriesImpl::GetCurrentTransformGizmoMode

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 99 · function

```
EToolContextTransformGizmoMode FXRCreativeToolsContextQueriesImpl::GetCurrentTransformGizmoMode() const
```

Возвращает результат ToolsComp->GetCurrentTransformGizmoMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает ToolsComp->GetCurrentTransformGizmoMode()
```

<a id="sym-360249"></a>

## FXRCreativeToolsContextQueriesImpl::GetCurrentSnappingSettings

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 104 · function

```
FToolContextSnappingConfiguration FXRCreativeToolsContextQueriesImpl::GetCurrentSnappingSettings() const
```

Возвращает результат FToolContextSnappingConfiguration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает FToolContextSnappingConfiguration()
```

<a id="sym-360250"></a>

## FXRCreativeToolsContextQueriesImpl::GetStandardMaterial

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 109 · function

```
UMaterialInterface * FXRCreativeToolsContextQueriesImpl::GetStandardMaterial(EStandardToolContextMaterials MaterialType) const
```

Возвращает результат UMaterial::GetDefaultMaterial с аргументами MD_Surface. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает UMaterial::GetDefaultMaterial(MD_Surface)
```

<a id="sym-360251"></a>

## FXRCreativeToolsContextQueriesImpl::GetHoveredViewport

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 114 · function

```
FViewport * FXRCreativeToolsContextQueriesImpl::GetHoveredViewport() const
```

AST · строки 114–117

```
116 Возвращает ActiveViewport
```

<a id="sym-360252"></a>

## FXRCreativeToolsContextQueriesImpl::GetFocusedViewport

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 119 · function

```
FViewport * FXRCreativeToolsContextQueriesImpl::GetFocusedViewport() const
```

AST · строки 119–122

```
121 Возвращает ActiveViewport
```

<a id="sym-360253"></a>

## FXRCreativeToolsFrameworkRenderImpl::FXRCreativeToolsFrameworkRenderImpl

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 143 · function

```
FXRCreativeToolsFrameworkRenderImpl::FXRCreativeToolsFrameworkRenderImpl(UXRCreativeITFRenderComponent * RenderComponentIn,const FSceneView * ViewIn,FViewCameraState CameraState)
```

AST · строки 143–147

```
144 Инициализирует — : RenderComponent(RenderComponentIn), SceneView(ViewIn), ViewCameraState(CameraState)
146 Записывает в PDI значение RenderComponentIn->GetPDIForView(ViewIn)
```

<a id="sym-360254"></a>

## FXRCreativeToolsFrameworkRenderImpl::GetPrimitiveDrawInterface

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 149 · function

```
FPrimitiveDrawInterface * FXRCreativeToolsFrameworkRenderImpl::GetPrimitiveDrawInterface()
```

Возвращает результат PDI.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает PDI.Get()
```

<a id="sym-360255"></a>

## FXRCreativeToolsFrameworkRenderImpl::GetSceneView

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 154 · function

```
const FSceneView * FXRCreativeToolsFrameworkRenderImpl::GetSceneView()
```

AST · строки 154–157

```
156 Возвращает SceneView
```

<a id="sym-360256"></a>

## FXRCreativeToolsFrameworkRenderImpl::GetCameraState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 159 · function

```
FViewCameraState FXRCreativeToolsFrameworkRenderImpl::GetCameraState()
```

AST · строки 159–162

```
161 Возвращает ViewCameraState
```

<a id="sym-360257"></a>

## FXRCreativeToolsFrameworkRenderImpl::GetViewInteractionState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 164 · function

```
EViewInteractionState FXRCreativeToolsFrameworkRenderImpl::GetViewInteractionState()
```

AST · строки 164–167

```
166 Возвращает EViewInteractionState::Focused
```

<a id="sym-360258"></a>

## FXRCreativeToolsContextTransactionImpl::FXRCreativeToolsContextTransactionImpl

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 177 · function

```
FXRCreativeToolsContextTransactionImpl::FXRCreativeToolsContextTransactionImpl(UInteractiveToolsContext * InToolsContext,UTypedElementSelectionSet * InSelectionSet,bool bInEditor)
```

AST · строки 177–191

```
178 Инициализирует — : WeakToolsContext(InToolsContext) , WeakSelectionSet(InSelectionSet) , bEditor(bInEditor)
182 Вызывает ensure(InToolsContext)
183 Вызывает ensure(InSelectionSet)
185 Ветка препроцессора — #if !WITH_EDITOR
186   Если (!ensure(bInEditor == false))
188     Записывает в bEditor значение false
```

<a id="sym-360259"></a>

## FXRCreativeToolsContextTransactionImpl::DisplayMessage

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 193 · function

```
void FXRCreativeToolsContextTransactionImpl::DisplayMessage(const FText & Message,EToolMessageLevel Level)
```

AST · строки 193–226

```
195 Если (UInteractiveToolsContext* ToolsContext = WeakToolsContext.Get())
197   Если (Level == EToolMessageLevel::UserNotification || Level == EToolMessageLevel::UserMessage)
199     Вызывает ToolsContext->PostToolNotificationMessage(Message)
201   Иначе
201     Если (Level == EToolMessageLevel::UserWarning || Level == EToolMessageLevel::UserError)
203       Вызывает ToolsContext->PostToolWarningMessage(Message)
207 Объявляет — ELogVerbosity::Type Verbosity;
209 Выбор ветви — switch (Level)
211   Ветка EToolMessageLevel::UserError
211     Записывает в Verbosity значение ELogVerbosity::Error
211     Выходит из ближайшего цикла или switch — break;
212   Ветка EToolMessageLevel::UserWarning
212     Записывает в Verbosity значение ELogVerbosity::Warning
212     Выходит из ближайшего цикла или switch — break;
213   Ветка EToolMessageLevel::UserNotification
213     Записывает в Verbosity значение ELogVerbosity::Display
213     Выходит из ближайшего цикла или switch — break;
214   Ветка EToolMessageLevel::UserMessage
214     Записывает в Verbosity значение ELogVerbosity::Log
214     Выходит из ближайшего цикла или switch — break;
215   Ветка EToolMessageLevel::Internal
215     Записывает в Verbosity значение ELogVerbosity::Verbose
215     Выходит из ближайшего цикла или switch — break;
216   Ветка default
217     Вызывает ensureMsgf(false, TEXT("Unhandled EToolMessageLevel: %X"), EnumToUnderlyingType(Level))
218     Записывает в Verbosity значение ELogVerbosity::Error
219     Выходит из ближайшего цикла или switch — break;
222 Ветка препроцессора — #if !NO_LOGGING
223   Вызывает FMsg::Logf(__FILE__, __LINE__, LogXRCreative.GetCategoryName(), Verbosity, TEXT("IToolsContextTransactionsAPI::DisplayMessage: %s"), *Message.ToString())
```

<a id="sym-360260"></a>

## FXRCreativeToolsContextTransactionImpl::PostInvalidation

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 228 · function

```
void FXRCreativeToolsContextTransactionImpl::PostInvalidation()
```

AST · строки 228–231

```
229 Пустое тело функции.
```

<a id="sym-360261"></a>

## FXRCreativeToolsContextTransactionImpl::BeginUndoTransaction

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 233 · function

```
void FXRCreativeToolsContextTransactionImpl::BeginUndoTransaction(const FText & Description)
```

AST с фрагментами · строки 233–247

```
235 Записывает в bInTransaction значение true
237 Ветка препроцессора — #if WITH_EDITOR
238   Если (bEditor)
240     Вызывает GEditor->BeginTransaction(Description)
242   Фрагмент с неоднозначным синтаксисом — else
```

<a id="sym-360262"></a>

## FXRCreativeToolsContextTransactionImpl::EndUndoTransaction

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 249 · function

```
void FXRCreativeToolsContextTransactionImpl::EndUndoTransaction()
```

AST с фрагментами · строки 249–263

```
251 Ветка препроцессора — #if WITH_EDITOR
252   Если (bEditor)
254     Вызывает GEditor->EndTransaction()
256   Фрагмент с неоднозначным синтаксисом — else
262 Записывает в bInTransaction значение false
```

<a id="sym-360263"></a>

## FXRCreativeToolsContextTransactionImpl::CancelUndoTransaction

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 265 · function

```
void FXRCreativeToolsContextTransactionImpl::CancelUndoTransaction()
```

AST с фрагментами · строки 265–279

```
267 Ветка препроцессора — #if WITH_EDITOR
268   Если (bEditor)
270     Вызывает GEditor->CancelTransaction(0)
272   Фрагмент с неоднозначным синтаксисом — else
278 Записывает в bInTransaction значение false
```

<a id="sym-360264"></a>

## FXRCreativeToolsContextTransactionImpl::AppendChange

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 281 · function

```
void FXRCreativeToolsContextTransactionImpl::AppendChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

AST с фрагментами · строки 281–309

```
283 Ветка препроцессора — #if WITH_EDITOR
284   Если (bEditor)
286     Объявляет — FScopedTransaction Transaction(Description);
287     Если (ensure(GUndo))
289       Вызывает GUndo->StoreUndo(TargetObject, MoveTemp(Change))
292   Фрагмент с неоднозначным синтаксисом — else
295 Объявляет — bool bCloseTransaction = false;
296 Если (!bInTransaction)
298   Вызывает BeginUndoTransaction(Description)
299   Записывает в bCloseTransaction значение true
304 Если (bCloseTransaction)
306   Вызывает EndUndoTransaction()
```

<a id="sym-360265"></a>

## FXRCreativeToolsContextTransactionImpl::RequestSelectionChange

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 311 · function

```
bool FXRCreativeToolsContextTransactionImpl::RequestSelectionChange(const FSelectedObjectsChangeList & SelectionChange)
```

AST с фрагментами · строки 311–361

```
313 Если (UTypedElementSelectionSet* SelectionSet = WeakSelectionSet.Get())
315   Если (SelectionChange.ModificationType == ESelectedObjectsModificationType::Clear)
317     Вызывает SelectionSet->ClearSelection(FTypedElementSelectionOptions())
318     Возвращает true
321   Объявляет — TArray<FTypedElementHandle> ChangeElements;
322   Вызывает ChangeElements.Reserve(SelectionChange.Actors.Num() + SelectionChange.Components.Num())
324   Ветка препроцессора — #if WITH_EDITOR
325     Если (bEditor)
327       Перебор — for (AActor* Actor : SelectionChange.Actors)
329         Вызывает ChangeElements.Add(UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor))
332       Перебор — for (UActorComponent* Comp : SelectionChange.Components)
334         Вызывает ChangeElements.Add(UEngineElementsLibrary::AcquireEditorComponentElementHandle(Comp))
337     Фрагмент с неоднозначным синтаксисом — else
343   Выбор ветви — switch (SelectionChange.ModificationType)
345     Ветка ESelectedObjectsModificationType::Add
346       Вызывает SelectionSet->SelectElements(ChangeElements, FTypedElementSelectionOptions())
347       Возвращает true
348     Ветка ESelectedObjectsModificationType::Replace
349       Вызывает SelectionSet->SetSelection(ChangeElements, FTypedElementSelectionOptions())
350       Возвращает true
351     Ветка ESelectedObjectsModificationType::Remove
352       Вызывает SelectionSet->DeselectElements(ChangeElements, FTypedElementSelectionOptions())
353       Возвращает true
354     Ветка default
355       Вызывает checkNoEntry()
359 Вызывает ensure(false)
360 Возвращает false
```

<a id="sym-360266"></a>

## FXRCreativeTransformGizmoActorFactory::FXRCreativeTransformGizmoActorFactory

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 377 · function

```
FXRCreativeTransformGizmoActorFactory::FXRCreativeTransformGizmoActorFactory(UGizmoViewContext * InGizmoViewContext,UXRCreativeITFComponent * InITFComponent)
```

AST · строки 377–386

```
381 Инициализирует — : FCombinedTransformGizmoActorFactory(InGizmoViewContext) , ITFComponent(InITFComponent)
384 Вызывает ensure(InGizmoViewContext)
385 Вызывает ensure(InITFComponent)
```

<a id="sym-360267"></a>

## FXRCreativeTransformGizmoActorFactory::CreateNewGizmoActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 388 · function

```
ACombinedTransformGizmoActor * FXRCreativeTransformGizmoActorFactory::CreateNewGizmoActor(UWorld * World) const
```

AST · строки 388–416

```
390 Объявляет — TSubclassOf<AXRCreativeCombinedTransformGizmoActor> GizmoClass = ITFComponent->GetCombinedGizmoActorClass();
393 Объявляет — AXRCreativeCombinedTransformGizmoActor* Gizmo = World->SpawnActor<AXRCreativeCombinedTransformGizmoActor>(GizmoClass);
396 Если (!GizmoClass || !ensure(Gizmo))
399   Возвращает FCombinedTransformGizmoActorFactory::CreateNewGizmoActor(World)
402 Вызывает Gizmo->SetEnabledElements(EnableElements)
404 Объявляет — TInlineComponentArray<UXRCreativeGizmoMeshComponent*> GizmoMeshes;
405 Вызывает Gizmo->GetComponents(GizmoMeshes)
406 Перебор — for (UXRCreativeGizmoMeshComponent* GizmoMesh : GizmoMeshes)
408   Вызывает GizmoMesh->Initialize()
411 Записывает в ITFComponent->GizmoActor значение Gizmo
413 Записывает в Gizmo->OwnerAvatar значение Cast<AXRCreativeAvatar>(ITFComponent->GetOwner())
415 Возвращает Gizmo
```

<a id="sym-360268"></a>

## UXRCreativeITFComponent::UXRCreativeITFComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 426 · function

```
UXRCreativeITFComponent::UXRCreativeITFComponent()
```

AST · строки 426–437

```
428 Записывает в PrimaryComponentTick.bCanEverTick значение true
429 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
430 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
431 Записывает в PrimaryComponentTick.bTickEvenWhenPaused значение true
433 Записывает в bAutoActivate значение true
434 Записывает в bWantsInitializeComponent значение true
436 Вызывает UnselectableActorClasses.Add(AXRCreativeAvatar::StaticClass())
```

<a id="sym-360269"></a>

## UXRCreativeITFComponent::SetPointerComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 440 · function

```
void UXRCreativeITFComponent::SetPointerComponent(UXRCreativePointerComponent * InPointer)
```

Выполняет присваивание PointerComponent из InPointer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 440–443

```
442 Записывает в PointerComponent значение InPointer
```

<a id="sym-360270"></a>

## UXRCreativeITFComponent::InitializeComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 446 · function

```
void UXRCreativeITFComponent::InitializeComponent()
```

AST · строки 446–556

```
448 Вызывает Super::InitializeComponent()
450 Ветка препроцессора — #if WITH_EDITOR
451   Если (GEditor)
453     Если (UTransBuffer* TransBuffer = Cast<UTransBuffer>(GEditor->Trans))
455       Вызывает TransBuffer->OnUndo().AddUObject(this, &UXRCreativeITFComponent::HandleTransactorUndo)
456       Вызывает TransBuffer->OnRedo().AddUObject(this, &UXRCreativeITFComponent::HandleTransactorRedo)
461 Вызывает ensure(IsValid(PointerComponent))
464 Вызывает PrimaryComponentTick.AddPrerequisite(PointerComponent, PointerComponent->PrimaryComponentTick)
466 Если (!GetSelectionSet())
468   Записывает в SelectionSet значение NewObject<UTypedElementSelectionSet>(this, NAME_None, RF_Transactional)
473 Записывает в ToolsContext значение NewObject<UInteractiveToolsContext>(this)
475 Записывает в ContextQueriesAPI значение MakeShared<FXRCreativeToolsContextQueriesImpl>(ToolsContext, this)
476 Записывает в ContextTransactionsAPI значение MakeShared<FXRCreativeToolsContextTransactionImpl>(ToolsContext, GetSelectionSet(), IsInEditor())
478 Вызывает ToolsContext->Initialize(ContextQueriesAPI.Get(), ContextTransactionsAPI.Get())
480 Ветка препроцессора — #if 0
482   Записывает в SceneHistory значение NewObject<USceneHistoryManager>(this)
483   Вызывает SceneHistory->OnHistoryStateChange.AddUObject(this, &UXRCreativeToolsSubsystem::OnSceneHistoryStateChange)
488 Объявляет — auto InteractionActorCallback = [this](AActor* SelectionCandidate) { if (HaveActiveTool() || !PointerComponent->IsEnabled()) { return false; } if (CanSelectPredicate.IsBound()) { return CanSelectPredicate.Execute(SelectionCandidate); } if (SelectionCandidate) { for (const TSubclassOf<AActor>& DisallowedClass : UnselectableActorClasses) { if (DisallowedClass.Get() && SelectionCandidate->IsA(DisallowedClass)) { return false; } } } return true; };
514 Объявляет — auto InteractionTraceCallback = [this](const FInputDeviceRay& InRay) -> FHitResult { FHitResult Result; if (ensure(PointerComponent)) { GetWorld()->LineTraceSingleByChannel(Result, InRay.WorldRay.Origin, InRay.WorldRay.PointAt(UXRCreativeSelectionInteraction::RayLength), ECC_Visibility, PointerComponent->GetQueryParams()); } return Result; };
526 Записывает в SelectionInteraction значение NewObject<UXRCreativeSelectionInteraction>(this)
527 Вызывает SelectionInteraction->Initialize(GetSelectionSet(), MoveTemp(InteractionActorCallback), MoveTemp(InteractionTraceCallback))
530 Вызывает ToolsContext->InputRouter->RegisterSource(SelectionInteraction)
534 Объявляет — UGizmoViewContext* GizmoViewContext = ToolsContext->GizmoManager->GetContextObjectStore()->FindContext<UGizmoViewContext>();
537 Объявляет — TSharedRef<FXRCreativeTransformGizmoActorFactory> GizmoActorFactory = MakeShared<FXRCreativeTransformGizmoActorFactory>(GizmoViewContext, this);
540 Записывает в TransformInteraction значение NewObject<UXRCreativeTransformInteraction>(this)
541 Вызывает TransformInteraction->Initialize( GizmoActorFactory, GetSelectionSet(), ToolsContext->GizmoManager, [this]() { return HaveActiveTool() == false; } )
547 Вызывает TransformInteraction->ForceUpdateGizmoState()
550 Записывает в PDIRenderComponent значение NewObject<UXRCreativeITFRenderComponent>(GetOwner())
551 Вызывает PDIRenderComponent->SetupAttachment(GetOwner()->GetRootComponent())
552 Вызывает PDIRenderComponent->RegisterComponent()
555 Вызывает UE::TransformGizmoUtil::RegisterTransformGizmoContextObject(ToolsContext)
```

<a id="sym-360271"></a>

## UXRCreativeITFComponent::InitializeComponent::__anoncb87e3390102

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 489 · function

```
UXRCreativeITFComponent::InitializeComponent::__anoncb87e3390102(AActor* SelectionCandidate)
```

Лямбда AST · строки 489–512

```
488 Захват лямбды — [this]
490 Если (HaveActiveTool() || !PointerComponent->IsEnabled())
492   Возвращает false
495 Если (CanSelectPredicate.IsBound())
497   Возвращает CanSelectPredicate.Execute(SelectionCandidate)
500 Если (SelectionCandidate)
502   Перебор — for (const TSubclassOf<AActor>& DisallowedClass : UnselectableActorClasses)
504     Если (DisallowedClass.Get() && SelectionCandidate->IsA(DisallowedClass))
506       Возвращает false
511 Возвращает true
```

<a id="sym-360272"></a>

## UXRCreativeITFComponent::InitializeComponent::__anoncb87e3390202

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 515 · function

```
FHitResult UXRCreativeITFComponent::InitializeComponent::__anoncb87e3390202(const FInputDeviceRay& InRay)
```

Лямбда AST · строки 515–524

```
514 Захват лямбды — [this]
516 Объявляет — FHitResult Result;
517 Если (ensure(PointerComponent))
519   Вызывает GetWorld()->LineTraceSingleByChannel(Result, InRay.WorldRay.Origin, InRay.WorldRay.PointAt(UXRCreativeSelectionInteraction::RayLength), ECC_Visibility, PointerComponent->GetQueryParams())
523 Возвращает Result
```

<a id="sym-360273"></a>

## UXRCreativeITFComponent::InitializeComponent::__anoncb87e3390302

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 545 · function

```
UXRCreativeITFComponent::InitializeComponent::__anoncb87e3390302()
```

Лямбда AST · строки 545–545

```
545 Захват лямбды — [this]
545 Возвращает HaveActiveTool() == false
```

<a id="sym-360274"></a>

## UXRCreativeITFComponent::UninitializeComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 559 · function

```
void UXRCreativeITFComponent::UninitializeComponent()
```

AST · строки 559–598

```
561 Записывает в bIsShuttingDown значение true
563 Ветка препроцессора — #if WITH_EDITOR
564   Если (GEditor)
566     Если (UTransBuffer* TransBuffer = Cast<UTransBuffer>(GEditor->Trans))
568       Вызывает TransBuffer->OnUndo().RemoveAll(this)
569       Вызывает TransBuffer->OnRedo().RemoveAll(this)
574 Если (ToolsContext)
578   Вызывает TransformInteraction->Shutdown()
579   Вызывает SelectionInteraction->Shutdown()
582   Вызывает UE::TransformGizmoUtil::DeregisterTransformGizmoContextObject(ToolsContext)
584   Вызывает ToolsContext->Shutdown()
587 Записывает в ToolsContext значение nullptr
589 Записывает в ContextQueriesAPI значение nullptr
590 Записывает в ContextTransactionsAPI значение nullptr
592 Записывает в SelectionInteraction значение nullptr
593 Записывает в TransformInteraction значение nullptr
595 Записывает в bIsShuttingDown значение false
597 Вызывает Super::UninitializeComponent()
```

<a id="sym-360275"></a>

## UXRCreativeITFComponent::IsInEditor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 601 · function

```
bool UXRCreativeITFComponent::IsInEditor() const
```

AST · строки 601–615

```
603 Ветка препроцессора — #if WITH_EDITOR
604   Если (IVREditorModule::IsAvailable())
606     Объявляет — UVREditorModeBase* VrMode = IVREditorModule::Get().GetVRModeBase();
607     Если (VrMode && (VrMode->GetWorld() == this->GetWorld()))
609       Возвращает true
614 Возвращает false
```

<a id="sym-360276"></a>

## UXRCreativeITFComponent::CanUndo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 618 · function

```
bool UXRCreativeITFComponent::CanUndo() const
```

AST · строки 618–628

```
620 Ветка препроцессора — #if WITH_EDITOR
621   Если (IsInEditor() && GUnrealEd && GUnrealEd->Trans)
623     Возвращает GUnrealEd->Trans->CanUndo() && FSlateApplication::Get().IsNormalExecution()
627 Возвращает false
```

<a id="sym-360277"></a>

## UXRCreativeITFComponent::CanRedo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 631 · function

```
bool UXRCreativeITFComponent::CanRedo() const
```

AST · строки 631–641

```
633 Ветка препроцессора — #if WITH_EDITOR
634   Если (IsInEditor() && GUnrealEd && GUnrealEd->Trans)
636     Возвращает GUnrealEd->Trans->CanRedo() && FSlateApplication::Get().IsNormalExecution()
640 Возвращает false
```

<a id="sym-360278"></a>

## UXRCreativeITFComponent::Undo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 644 · function

```
void UXRCreativeITFComponent::Undo()
```

AST · строки 644–652

```
646 Ветка препроцессора — #if WITH_EDITOR
647   Если (IsInEditor() && GUnrealEd)
649     Вызывает GUnrealEd->Exec(GetWorld(), TEXT("TRANSACTION UNDO"))
```

<a id="sym-360279"></a>

## UXRCreativeITFComponent::Redo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 655 · function

```
void UXRCreativeITFComponent::Redo()
```

AST · строки 655–663

```
657 Ветка препроцессора — #if WITH_EDITOR
658   Если (IsInEditor() && GUnrealEd)
660     Вызывает GUnrealEd->Exec(GetWorld(), TEXT("TRANSACTION REDO"))
```

<a id="sym-360280"></a>

## UXRCreativeITFComponent::TickComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 666 · function

```
void UXRCreativeITFComponent::TickComponent(float InDeltaTime,enum ELevelTick InTickType,FActorComponentTickFunction * InThisTickFunction)
```

AST · строки 666–688

```
668 Вызывает Super::TickComponent(InDeltaTime, InTickType, InThisTickFunction)
670 Если (!IsActive())
672   Завершает вызов без значения
675 Если (InTickType == LEVELTICK_ViewportsOnly)
677   Ветка препроцессора — #if WITH_EDITOR
678     Если (IsInEditor())
680       Объявляет — FEditorScriptExecutionGuard ScriptGuard;
681       Вызывает EditorToolsTick(InDeltaTime)
684   Завершает вызов без значения
687 Вызывает ToolsTick(InDeltaTime)
```

<a id="sym-360281"></a>

## UXRCreativeITFComponent::ToolsTick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 690 · function

```
void UXRCreativeITFComponent::ToolsTick(float InDeltaTime)
```

AST · строки 690–829

```
692 Объявляет — UGameViewportClient* ViewportClient = GetWorld()->GetGameViewport();
693 Если (!ensure(ViewportClient))
695   Завершает вызов без значения
698 Объявляет — FInputDeviceState InputState = CurrentMouseState;
699 Записывает в InputState.InputDevice значение EInputDevices::Mouse
701 Объявляет — FVector2D MousePosition = FSlateApplication::Get().GetCursorPos();
702 Объявляет — FModifierKeysState ModifierState = FSlateApplication::Get().GetModifierKeys();
705 Вызывает InputState.SetModifierKeyStates( ModifierState.IsLeftShiftDown(), ModifierState.IsAltDown(), ModifierState.IsControlDown(), ModifierState.IsCommandDown())
711 Ветка препроцессора — #ifdef XRCREATIVE_CALC_ITF_MOUSE_2D
712   Объявляет — TSharedPtr<IGameLayerManager> LayerManager = ViewportClient->GetGameLayerManager();
713   Объявляет — FGeometry ViewportGeometry;
714   Если (ensure(LayerManager.IsValid()))
716     Записывает в ViewportGeometry значение LayerManager->GetViewportWidgetHostGeometry()
720   Объявляет — FVector2D ViewportMousePos = ViewportGeometry.Scale * ViewportGeometry.AbsoluteToLocal(MousePosition);
723 Объявляет — FSceneViewport* Viewport = ViewportClient->GetGameViewport();
725 Объявляет — FEngineShowFlags* ShowFlags = ViewportClient->GetEngineShowFlags();
726 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, GetWorld()->Scene, *ShowFlags) .SetRealtimeUpdate(true));
732 Объявляет — APawn* OwnerPawn = CastChecked<APawn>(GetOwner());
733 Объявляет — APlayerController* PC = CastChecked<APlayerController>(OwnerPawn->GetController());
734 Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(PC->Player);
735 Объявляет — FVector ViewLocation;
736 Объявляет — FRotator ViewRotation;
737 Объявляет — const int32 StereoViewIndex = GEngine->IsStereoscopic3D(Viewport) ? eSSE_LEFT_EYE : eSSE_MONOSCOPIC;
738 Объявляет — FSceneView* SceneView = LocalPlayer->CalcSceneView(&ViewFamily, ViewLocation, ViewRotation, LocalPlayer->ViewportClient->Viewport, nullptr, StereoViewIndex);
740 Если (!SceneView)
742   Завершает вызов без значения
745 Объявляет — UGizmoViewContext* GizmoViewContext = ToolsContext->ContextObjectStore->FindContext<UGizmoViewContext>();
746 Если (GizmoViewContext)
748   Вызывает GizmoViewContext->ResetFromSceneView(*SceneView)
751 Вызывает ContextQueriesAPI->UpdateActiveViewport(Viewport)
753 Записывает в CurrentViewCameraState.Position значение ViewLocation
754 Записывает в CurrentViewCameraState.Orientation значение ViewRotation.Quaternion()
755 Записывает в CurrentViewCameraState.HorizontalFOVDegrees значение SceneView->FOV
756 Записывает в CurrentViewCameraState.AspectRatio значение Viewport->GetDesiredAspectRatio()
757 Записывает в CurrentViewCameraState.bIsOrthographic значение false
758 Записывает в CurrentViewCameraState.bIsVR значение true
759 Записывает в CurrentViewCameraState.OrthoWorldCoordinateWidth значение 1
761 Ветка препроцессора — #ifdef XRCREATIVE_CALC_ITF_MOUSE_2D
762   Объявляет — FVector4 ScreenPos = SceneView->PixelToScreen(ViewportMousePos.X, ViewportMousePos.Y, 0);
764   Объявляет — const FMatrix InvViewMatrix = SceneView->ViewMatrices.GetViewToWorld();
765   Объявляет — const FMatrix InvProjMatrix = SceneView->ViewMatrices.GetClipToView();
767   Объявляет — const float ScreenX = ScreenPos.X;
768   Объявляет — const float ScreenY = ScreenPos.Y;
770   Объявляет — FVector Origin;
771   Объявляет — FVector Direction;
772   Если (!ViewportClient->IsOrtho())
774     Записывает в Origin значение SceneView->ViewMatrices.GetViewOrigin()
775     Записывает в Direction значение InvViewMatrix.TransformVector(FVector(InvProjMatrix.TransformFVector4(FVector4(ScreenX * GNearClippingPlane, ScreenY * GNearClippingPlane, 0.0f, GNearClippingPlane)))).GetSafeNormal()
777   Иначе
779     Записывает в Origin значение InvViewMatrix.TransformFVector4(InvProjMatrix.TransformFVector4(FVector4(ScreenX, ScreenY, 0.5f, 1.0f)))
780     Записывает в Direction значение InvViewMatrix.TransformVector(FVector(0, 0, 1)).GetSafeNormal()
784   Обновляет Origin операцией += с 1.0 * Direction
786   Записывает в InputState.Mouse.Position2D значение ViewportMousePos
787   Записывает в InputState.Mouse.Delta2D значение CurrentMouseState.Mouse.Position2D - PrevMousePosition
788   Записывает в PrevMousePosition значение InputState.Mouse.Position2D
792 Объявляет — const FVector PointerDirection = (PointerComponent->GetFilteredTraceEnd(false) - PointerComponent->GetComponentLocation()).GetSafeNormal();
793 Записывает в InputState.Mouse.WorldRay значение FRay(PointerComponent->GetComponentLocation(), PointerDirection, true)
795 Если (bPendingMouseStateChange || ToolsContext->InputRouter->HasActiveMouseCapture())
797   Вызывает ToolsContext->InputRouter->PostInputEvent(InputState)
799 Иначе
801   Вызывает ToolsContext->InputRouter->PostHoverInputEvent(InputState)
805 Если (bPendingMouseStateChange)
807   Если (CurrentMouseState.Mouse.Left.bDown)
809     Вызывает CurrentMouseState.Mouse.Left.SetStates(false, true, false)
811   Иначе
813     Вызывает CurrentMouseState.Mouse.Left.SetStates(false, false, false)
815   Записывает в bPendingMouseStateChange значение false
819 Вызывает ToolsContext->ToolManager->Tick(InDeltaTime)
820 Вызывает ToolsContext->GizmoManager->Tick(InDeltaTime)
823 Объявляет — FXRCreativeToolsFrameworkRenderImpl RenderAPI(PDIRenderComponent, SceneView, CurrentViewCameraState);
824 Вызывает ToolsContext->ToolManager->Render(&RenderAPI)
825 Вызывает ToolsContext->GizmoManager->Render(&RenderAPI)
828 Вызывает FlushRenderingCommands()
```

<a id="sym-360282"></a>

## UXRCreativeITFComponent::EditorToolsTick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 833 · function

```
void UXRCreativeITFComponent::EditorToolsTick(float InDeltaTime)
```

AST · строки 833–940

```
835 Объявляет — UVREditorModeBase* Mode = IVREditorModule::Get().GetVRModeBase();
836 Если (!ensure(Mode))
838   Завершает вызов без значения
841 Объявляет — TSharedPtr<SLevelViewport> LevelViewport = Mode->GetVrLevelViewport();
842 Если (!ensure(LevelViewport))
844   Завершает вызов без значения
847 Объявляет — FInputDeviceState InputState = CurrentMouseState;
848 Записывает в InputState.InputDevice значение EInputDevices::Mouse
850 Объявляет — FModifierKeysState ModifierState = FSlateApplication::Get().GetModifierKeys();
851 Вызывает InputState.SetModifierKeyStates( ModifierState.IsLeftShiftDown(), ModifierState.IsAltDown(), ModifierState.IsControlDown(), ModifierState.IsCommandDown())
858 Объявляет — TSharedPtr<FEditorViewportClient> ViewportClient = LevelViewport->GetViewportClient();
859 Объявляет — FViewport* Viewport = ViewportClient->Viewport;
861 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Viewport, GetWorld()->Scene, ViewportClient->EngineShowFlags) .SetRealtimeUpdate(true));
867 Объявляет — FSceneView* SceneView = ViewportClient->CalcSceneView(&ViewFamily, EStereoscopicEye::eSSE_LEFT_EYE);
868 Если (!ensure(SceneView))
870   Завершает вызов без значения
873 Объявляет — UGizmoViewContext* GizmoViewContext = ToolsContext->ContextObjectStore->FindContext<UGizmoViewContext>();
874 Если (GizmoViewContext)
876   Вызывает GizmoViewContext->ResetFromSceneView(*SceneView)
879 Вызывает ContextQueriesAPI->UpdateActiveViewport(Viewport)
881 Записывает в CurrentViewCameraState.Position значение SceneView->ViewLocation
882 Записывает в CurrentViewCameraState.Orientation значение SceneView->ViewRotation.Quaternion()
883 Записывает в CurrentViewCameraState.HorizontalFOVDegrees значение SceneView->FOV
884 Записывает в CurrentViewCameraState.AspectRatio значение Viewport->GetDesiredAspectRatio()
885 Записывает в CurrentViewCameraState.bIsOrthographic значение false
886 Записывает в CurrentViewCameraState.bIsVR значение true
887 Записывает в CurrentViewCameraState.OrthoWorldCoordinateWidth значение 1
889 Ветка препроцессора — #ifdef XRCREATIVE_CALC_ITF_MOUSE_2D
890   Объявляет — const int32 MouseX = ViewportClient->GetCachedMouseX();
891   Объявляет — const int32 MouseY = ViewportClient->GetCachedMouseY();
893   Записывает в InputState.Mouse.Position2D значение FVector2D(MouseX, MouseY)
894   Записывает в InputState.Mouse.Delta2D значение CurrentMouseState.Mouse.Position2D - PrevMousePosition
895   Записывает в PrevMousePosition значение InputState.Mouse.Position2D
897   Объявляет — FViewportCursorLocation MouseViewportRay(SceneView, ViewportClient.Get(), MouseX, MouseY);
898   Объявляет — FVector RayOrigin = MouseViewportRay.GetOrigin();
899   Объявляет — FVector RayDirection = MouseViewportRay.GetDirection();
903 Объявляет — const FVector PointerDirection = (PointerComponent->GetFilteredTraceEnd(false) - PointerComponent->GetComponentLocation()).GetSafeNormal();
904 Записывает в InputState.Mouse.WorldRay значение FRay(PointerComponent->GetComponentLocation(), PointerDirection, true)
906 Если (bPendingMouseStateChange || ToolsContext->InputRouter->HasActiveMouseCapture())
908   Вызывает ToolsContext->InputRouter->PostInputEvent(InputState)
910 Иначе
912   Вызывает ToolsContext->InputRouter->PostHoverInputEvent(InputState)
916 Если (bPendingMouseStateChange)
918   Если (CurrentMouseState.Mouse.Left.bDown)
920     Вызывает CurrentMouseState.Mouse.Left.SetStates(false, true, false)
922   Иначе
924     Вызывает CurrentMouseState.Mouse.Left.SetStates(false, false, false)
926   Записывает в bPendingMouseStateChange значение false
930 Вызывает ToolsContext->ToolManager->Tick(InDeltaTime)
931 Вызывает ToolsContext->GizmoManager->Tick(InDeltaTime)
934 Объявляет — FXRCreativeToolsFrameworkRenderImpl RenderAPI(PDIRenderComponent, SceneView, CurrentViewCameraState);
935 Вызывает ToolsContext->ToolManager->Render(&RenderAPI)
936 Вызывает ToolsContext->GizmoManager->Render(&RenderAPI)
939 Вызывает FlushRenderingCommands()
```

<a id="sym-360283"></a>

## UXRCreativeITFComponent::HandleTransactorUndo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 943 · function

```
void UXRCreativeITFComponent::HandleTransactorUndo(const FTransactionContext & TransactionContext,bool bSucceeded)
```

AST · строки 943–949

```
945 Если (bSucceeded)
947   Вызывает OnUndo.Broadcast()
```

<a id="sym-360284"></a>

## UXRCreativeITFComponent::HandleTransactorRedo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 952 · function

```
void UXRCreativeITFComponent::HandleTransactorRedo(const FTransactionContext & TransactionContext,bool bSucceeded)
```

AST · строки 952–958

```
954 Если (bSucceeded)
956   Вызывает OnRedo.Broadcast()
```

<a id="sym-360285"></a>

## UXRCreativeITFComponent::LeftMousePressed

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 962 · function

```
void UXRCreativeITFComponent::LeftMousePressed()
```

AST · строки 962–971

```
964 Если (!IsActive())
966   Завершает вызов без значения
969 Вызывает CurrentMouseState.Mouse.Left.SetStates(true, false, false)
970 Записывает в bPendingMouseStateChange значение true
```

<a id="sym-360286"></a>

## UXRCreativeITFComponent::LeftMouseReleased

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 974 · function

```
void UXRCreativeITFComponent::LeftMouseReleased()
```

AST · строки 974–983

```
976 Если (!IsActive())
978   Завершает вызов без значения
981 Вызывает CurrentMouseState.Mouse.Left.SetStates(false, false, true)
982 Записывает в bPendingMouseStateChange значение true
```

<a id="sym-360287"></a>

## UXRCreativeITFComponent::GetSelectionSet

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 986 · function

```
UTypedElementSelectionSet * UXRCreativeITFComponent::GetSelectionSet() const
```

AST · строки 986–1002

```
988 Если (SelectionSet)
990   Возвращает SelectionSet
993 Ветка препроцессора — #if WITH_EDITOR
994   Если (IsInEditor())
996     Объявляет — ULevelEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
997     Возвращает EditorSubsystem->GetSelectionSet()
1001 Возвращает nullptr
```

<a id="sym-360288"></a>

## UXRCreativeITFComponent::HaveActiveTool

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 1005 · function

```
bool UXRCreativeITFComponent::HaveActiveTool()
```

AST · строки 1005–1014

```
1007 Если (!ToolsContext || !ToolsContext->ToolManager)
1009   Возвращает false
1012 Возвращает ToolsContext->ToolManager->HasActiveTool(EToolSide::Left) || ToolsContext->ToolManager->HasActiveTool(EToolSide::Right)
```

<a id="sym-360289"></a>

## UXRCreativeITFComponent::SetCurrentCoordinateSystem

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 1017 · function

```
void UXRCreativeITFComponent::SetCurrentCoordinateSystem(EToolContextCoordinateSystem CoordSystem)
```

AST · строки 1017–1025

```
1019 Если (IsValid(GetSelectionSet()))
1021   Записывает в CurrentCoordinateSystem значение CoordSystem
1022   Вызывает TransformInteraction->ForceUpdateGizmoState()
```

<a id="sym-360290"></a>

## UXRCreativeITFComponent::SetCurrentTransformGizmoMode

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 1028 · function

```
void UXRCreativeITFComponent::SetCurrentTransformGizmoMode(EToolContextTransformGizmoMode GizmoMode)
```

AST · строки 1028–1032

```
1030 Записывает в CurrentTransformGizmoMode значение GizmoMode
1031 Вызывает TransformInteraction->ForceUpdateGizmoState()
```

<a id="sym-360291"></a>

## UXRCreativeITFComponent::RecreateActorPhysicsState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFComponent.cpp, строка 1035 · function

```
void UXRCreativeITFComponent::RecreateActorPhysicsState(AActor * Actor)
```

AST · строки 1035–1054

```
1037 Ветка препроцессора — #if WITH_EDITOR
1038   Если (!Actor)
1040     Завершает вызов без значения
1043   Перебор — for (UActorComponent* Comp : Actor->GetComponents())
1045     Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Comp))
1047       Если (PrimComp->IsRegistered() && PrimComp->IsPhysicsStateCreated())
1049         Вызывает PrimComp->RecreatePhysicsState()
```

<a id="sym-360292"></a>

## UE::XRCreative::Private::FRenderComponentSceneProxy::GetTypeHash

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 16 · function

```
SIZE_T UE::XRCreative::Private::FRenderComponentSceneProxy::GetTypeHash() const
```

AST · строки 16–20

```
18 Объявляет — static size_t UniquePointer;
19 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-360293"></a>

## UE::XRCreative::Private::FRenderComponentSceneProxy::FRenderComponentSceneProxy

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 22 · function

```
UE::XRCreative::Private::FRenderComponentSceneProxy::FRenderComponentSceneProxy(const UXRCreativeITFRenderComponent * InComponent,TUniqueFunction<void (TArray<UXRCreativeITFRenderComponent::FPDILine> &,TArray<UXRCreativeITFRenderComponent::FPDIPoint> &)> && GeometryQueryFunc)
```

AST · строки 22–32

```
25 Инициализирует — : FPrimitiveSceneProxy(InComponent)
27 Записывает в GetGeometryQueryFunc значение MoveTemp(GeometryQueryFunc)
31 Записывает в bSinglePassGDME значение true
```

<a id="sym-360294"></a>

## UE::XRCreative::Private::FRenderComponentSceneProxy::GetDynamicMeshElements

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 34 · function

```
void UE::XRCreative::Private::FRenderComponentSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 34–58

```
36 Объявляет — TArray<UXRCreativeITFRenderComponent::FPDILine> Lines;
37 Объявляет — TArray<UXRCreativeITFRenderComponent::FPDIPoint> Points;
38 Вызывает GetGeometryQueryFunc(Lines, Points)
40 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
42   Если (VisibilityMap & (1 << ViewIndex))
44     Объявляет — const FSceneView* View = Views[ViewIndex];
45     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
47     Объявляет — int32 NumLines = Lines.Num(), NumPoints = Points.Num();
48     Цикл — for (int32 k = 0; k < NumLines; ++k)
50       Вызывает PDI->DrawLine(Lines[k].Start, Lines[k].End, Lines[k].Color, Lines[k].DepthPriorityGroup, Lines[k].Thickness, Lines[k].DepthBias, Lines[k].bScreenSpace)
52     Цикл — for (int32 k = 0; k < NumPoints; ++k)
54       Вызывает PDI->DrawPoint(Points[k].Position, Points[k].Color, Points[k].PointSize, Points[k].DepthPriorityGroup)
```

<a id="sym-360295"></a>

## UE::XRCreative::Private::FRenderComponentSceneProxy::GetViewRelevance

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 60 · function

```
FPrimitiveViewRelevance UE::XRCreative::Private::FRenderComponentSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 60–69

```
62 Объявляет — FPrimitiveViewRelevance Result;
63 Записывает в Result.bDrawRelevance значение IsShown(View)
64 Записывает в Result.bDynamicRelevance значение true
65 Записывает в Result.bShadowRelevance значение false
66 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
67 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
68 Возвращает Result
```

<a id="sym-360296"></a>

## UE::XRCreative::Private::FRenderComponentSceneProxy::GetMemoryFootprint

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 76 · function

```
uint32 UE::XRCreative::Private::FRenderComponentSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 76–76

```
76 Возвращает sizeof * this + GetAllocatedSize()
```

<a id="sym-360297"></a>

## UE::XRCreative::Private::FRenderComponentSceneProxy::GetAllocatedSize

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 77 · function

```
uint32 UE::XRCreative::Private::FRenderComponentSceneProxy::GetAllocatedSize(void) const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-360298"></a>

## UE::XRCreative::Private::FRenderComponentPDI::FRenderComponentPDI

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 93 · function

```
UE::XRCreative::Private::FRenderComponentPDI::FRenderComponentPDI(const FSceneView * InView,UXRCreativeITFRenderComponent * RenderComponentIn)
```

AST · строки 93–96

```
93 Инициализирует — : FPrimitiveDrawInterface(InView)
95 Записывает в RenderComponent значение RenderComponentIn
```

<a id="sym-360299"></a>

## UE::XRCreative::Private::FRenderComponentPDI::IsHitTesting

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 98 · function

```
bool UE::XRCreative::Private::FRenderComponentPDI::IsHitTesting()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-360300"></a>

## UE::XRCreative::Private::FRenderComponentPDI::SetHitProxy

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 99 · function

```
void UE::XRCreative::Private::FRenderComponentPDI::SetHitProxy(HHitProxy * HitProxy)
```

Границы Ctags · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-360301"></a>

## UE::XRCreative::Private::FRenderComponentPDI::RegisterDynamicResource

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 100 · function

```
void UE::XRCreative::Private::FRenderComponentPDI::RegisterDynamicResource(FDynamicPrimitiveResource * DynamicResource)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 100–100

```
100 Вызывает ensure(false)
```

<a id="sym-360302"></a>

## UE::XRCreative::Private::FRenderComponentPDI::AddReserveLines

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 101 · function

```
void UE::XRCreative::Private::FRenderComponentPDI::AddReserveLines(uint8 DepthPriorityGroup,int32 NumLines,bool bDepthBiased=false,bool bThickLines=false)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает ensure(false)
```

<a id="sym-360303"></a>

## UE::XRCreative::Private::FRenderComponentPDI::DrawMesh

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 102 · function

```
int32 UE::XRCreative::Private::FRenderComponentPDI::DrawMesh(const FMeshBatch & Mesh)
```

AST · строки 102–102

```
102 Вызывает ensure(false)
102 Возвращает 0
```

<a id="sym-360304"></a>

## UE::XRCreative::Private::FRenderComponentPDI::DrawSprite

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 103 · function

```
void UE::XRCreative::Private::FRenderComponentPDI::DrawSprite(const FVector & Position,float SizeX,float SizeY,const FTexture * Sprite,const FLinearColor & Color,uint8 DepthPriorityGroup,float U,float UL,float V,float VL,uint8 BlendMode=1,float OpacityMaskRefVal=0.5f)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 103–108

```
107 Вызывает ensure(false)
```

<a id="sym-360305"></a>

## UE::XRCreative::Private::FRenderComponentPDI::DrawLine

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 110 · function

```
void UE::XRCreative::Private::FRenderComponentPDI::DrawLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriorityGroup,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

Передаёт управление RenderComponent->DrawLine с аргументами Start, End, Color, DepthPriorityGroup, Thickness, DepthBias, bScreenSpace. Сам вызов записан как отдельная инструкция.

AST · строки 110–114

```
113 Вызывает RenderComponent->DrawLine(Start, End, Color, DepthPriorityGroup, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-360306"></a>

## UE::XRCreative::Private::FRenderComponentPDI::DrawTranslucentLine

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 116 · function

```
void UE::XRCreative::Private::FRenderComponentPDI::DrawTranslucentLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriorityGroup,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

Передаёт управление RenderComponent->DrawLine с аргументами Start, End, Color, DepthPriorityGroup, Thickness, DepthBias, bScreenSpace. Сам вызов записан как отдельная инструкция.

AST · строки 116–120

```
119 Вызывает RenderComponent->DrawLine(Start, End, Color, DepthPriorityGroup, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-360307"></a>

## UE::XRCreative::Private::FRenderComponentPDI::DrawPoint

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 122 · function

```
void UE::XRCreative::Private::FRenderComponentPDI::DrawPoint(const FVector & Position,const FLinearColor & Color,float PointSize,uint8 DepthPriorityGroup)
```

Передаёт управление RenderComponent->DrawPoint с аргументами Position, Color, PointSize, DepthPriorityGroup. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает RenderComponent->DrawPoint(Position, Color, PointSize, DepthPriorityGroup)
```

<a id="sym-360308"></a>

## UXRCreativeITFRenderComponent::GetPDIForView

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 131 · function

```
TSharedPtr<FPrimitiveDrawInterface> UXRCreativeITFRenderComponent::GetPDIForView(const FSceneView * InView)
```

AST · строки 131–134

```
133 Возвращает MakeShared<UE::XRCreative::Private::FRenderComponentPDI>(InView, this)
```

<a id="sym-360309"></a>

## UXRCreativeITFRenderComponent::DrawLine

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 137 · function

```
void UXRCreativeITFRenderComponent::DrawLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriorityGroupIn,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 137–150

```
147 Объявляет — FScopeLock Lock(&GeometryLock);
148 Вызывает CurrentLines.Add( FPDILine{ Start, End, Color, DepthPriorityGroupIn, Thickness, DepthBias, bScreenSpace })
```

<a id="sym-360310"></a>

## UXRCreativeITFRenderComponent::DrawPoint

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 153 · function

```
void UXRCreativeITFRenderComponent::DrawPoint(const FVector & Position,const FLinearColor & Color,float PointSize,uint8 DepthPriorityGroupIn)
```

AST · строки 153–163

```
160 Объявляет — FScopeLock Lock(&GeometryLock);
161 Вызывает CurrentPoints.Add( FPDIPoint{ Position, Color, PointSize, DepthPriorityGroupIn })
```

<a id="sym-360311"></a>

## UXRCreativeITFRenderComponent::MakeGetCurrentGeometryQueryFunc

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 166 · function

```
TUniqueFunction<void (TArray<UXRCreativeITFRenderComponent::FPDILine> &,TArray<UXRCreativeITFRenderComponent::FPDIPoint> &)> UXRCreativeITFRenderComponent::MakeGetCurrentGeometryQueryFunc()
```

AST · строки 166–174

```
168 Возвращает [this](TArray<FPDILine>& LineStorage, TArray<FPDIPoint>& PointStorage) { FScopeLock Lock(&GeometryLock); LineStorage = MoveTemp(CurrentLines); PointStorage = MoveTemp(CurrentPoints); }
```

<a id="sym-360312"></a>

## UXRCreativeITFRenderComponent::MakeGetCurrentGeometryQueryFunc::__anon1bda1df90102

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 169 · function

```
UXRCreativeITFRenderComponent::MakeGetCurrentGeometryQueryFunc::__anon1bda1df90102(TArray<FPDILine>& LineStorage, TArray<FPDIPoint>& PointStorage)
```

Лямбда AST · строки 169–173

```
168 Захват лямбды — [this]
170 Объявляет — FScopeLock Lock(&GeometryLock);
171 Записывает в LineStorage значение MoveTemp(CurrentLines)
172 Записывает в PointStorage значение MoveTemp(CurrentPoints)
```

<a id="sym-360313"></a>

## UXRCreativeITFRenderComponent::CreateSceneProxy

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 177 · function

```
FPrimitiveSceneProxy * UXRCreativeITFRenderComponent::CreateSceneProxy()
```

AST · строки 177–180

```
179 Возвращает new UE::XRCreative::Private::FRenderComponentSceneProxy(this, MakeGetCurrentGeometryQueryFunc())
```

<a id="sym-360314"></a>

## UXRCreativeITFRenderComponent::LineTraceComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 183 · function

```
bool UXRCreativeITFRenderComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 183–187

```
186 Возвращает false
```

<a id="sym-360315"></a>

## UXRCreativeITFRenderComponent::CalcBounds

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.cpp, строка 190 · function

```
FBoxSphereBounds UXRCreativeITFRenderComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 190–195

```
193 Объявляет — float f = 9999999.0f;
194 Возвращает FBoxSphereBounds(FBox(-FVector(f, f, f), FVector(f, f, f)))
```

<a id="sym-360316"></a>

## UXRCreativeITFRenderComponent::GetPDIForView

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.h, строка 57 · prototype

```
TSharedPtr<FPrimitiveDrawInterface> UXRCreativeITFRenderComponent::GetPDIForView(const FSceneView * InView)
```

[Разбор связанной реализации](symbols-0361.md#sym-360308)

Комментарий исходника

```
@return a new FPrimitiveDrawInterface implementation allocated for the given FSceneView. See .cpp for details.
```

<a id="sym-360317"></a>

## UXRCreativeITFRenderComponent::DrawLine

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.h, строка 60 · prototype

```
void UXRCreativeITFRenderComponent::DrawLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriorityGroup,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-0361.md#sym-360309)

Комментарий исходника

```
mirrors FPrimitiveDrawInterface::DrawLine()
```

<a id="sym-360318"></a>

## UXRCreativeITFRenderComponent::DrawPoint

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.h, строка 71 · prototype

```
void UXRCreativeITFRenderComponent::DrawPoint(const FVector & Position,const FLinearColor & Color,float PointSize,uint8 DepthPriorityGroup)
```

[Разбор связанной реализации](symbols-0361.md#sym-360310)

Комментарий исходника

```
mirrors FPrimitiveDrawInterface::DrawPoint()
```

<a id="sym-360319"></a>

## UXRCreativeITFRenderComponent::MakeGetCurrentGeometryQueryFunc

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.h, строка 92 · prototype

```
TUniqueFunction<void (TArray<FPDILine> &,TArray<FPDIPoint> &)> UXRCreativeITFRenderComponent::MakeGetCurrentGeometryQueryFunc()
```

Комментарий исходника

```
returns a lambda that will be passed to SceneProxy, which will then allow it to
steal values of CurrentLines and CurrentPoints
```

<a id="sym-360320"></a>

## UXRCreativeITFRenderComponent::CreateSceneProxy

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.h, строка 95 · prototype

```
FPrimitiveSceneProxy * UXRCreativeITFRenderComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0361.md#sym-360313)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-360321"></a>

## UXRCreativeITFRenderComponent::LineTraceComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.h, строка 96 · prototype

```
bool UXRCreativeITFRenderComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-0361.md#sym-360314)

<a id="sym-360322"></a>

## UXRCreativeITFRenderComponent::CalcBounds

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/ITF/XRCreativeITFRenderComponent.h, строка 100 · prototype

```
FBoxSphereBounds UXRCreativeITFRenderComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360315)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-360323"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/Module.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogXRCreative)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-360324"></a>

## FXRCreativeModule::StartupModule

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/Module.cpp, строка 13 · function

```
void FXRCreativeModule::StartupModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-360325"></a>

## FXRCreativeModule::ShutdownModule

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/Module.cpp, строка 18 · function

```
void FXRCreativeModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-360326"></a>

## FXRCreativeModule::StartupModule

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/Module.h, строка 12 · prototype

```
void FXRCreativeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0361.md#sym-360324)

<a id="sym-360327"></a>

## FXRCreativeModule::ShutdownModule

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/Module.h, строка 13 · prototype

```
void FXRCreativeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0361.md#sym-360325)

<a id="sym-360328"></a>

## UE::XRCreative::FOneEuroFilter::FLowpassFilter::FLowpassFilter

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 10 · function

```
UE::XRCreative::FOneEuroFilter::FLowpassFilter::FLowpassFilter()
```

Границы Ctags · строки 10–15

```
13 Пустое тело функции.
```

<a id="sym-360329"></a>

## UE::XRCreative::FOneEuroFilter::FLowpassFilter::Filter

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 17 · function

```
FVector UE::XRCreative::FOneEuroFilter::FLowpassFilter::Filter(const FVector & InValue,const FVector & InAlpha)
```

Границы Ctags · строки 17–31

```
19 Объявляет — FVector Result = InValue;
20 Если (!bFirstTime)
22   Цикл — for (int i = 0; i < 3; i++)
24     Записывает в Result[i] значение InAlpha[i] * InValue[i] + (1 - InAlpha[i]) * Previous[i]
28 Записывает в bFirstTime значение false
29 Записывает в Previous значение Result
30 Возвращает Result
```

<a id="sym-360330"></a>

## UE::XRCreative::FOneEuroFilter::FLowpassFilter::IsFirstTime

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 33 · function

```
bool UE::XRCreative::FOneEuroFilter::FLowpassFilter::IsFirstTime() const
```

Границы Ctags · строки 33–36

```
35 Возвращает bFirstTime
```

<a id="sym-360331"></a>

## UE::XRCreative::FOneEuroFilter::FLowpassFilter::GetPrevious

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 38 · function

```
FVector UE::XRCreative::FOneEuroFilter::FLowpassFilter::GetPrevious() const
```

Границы Ctags · строки 38–41

```
40 Возвращает Previous
```

<a id="sym-360332"></a>

## UE::XRCreative::FOneEuroFilter::FOneEuroFilter

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 43 · function

```
UE::XRCreative::FOneEuroFilter::FOneEuroFilter()
```

AST · строки 43–49

```
43 Инициализирует — : MinCutoff(1.0f), CutoffSlope(0.007f), DeltaCutoff(1.0f)
47 Пустое тело функции.
```

<a id="sym-360333"></a>

## UE::XRCreative::FOneEuroFilter::FOneEuroFilter

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 51 · function

```
UE::XRCreative::FOneEuroFilter::FOneEuroFilter(const double InMinCutoff,const double InCutoffSlope,const double InDeltaCutoff)
```

AST · строки 51–57

```
51 Инициализирует — : MinCutoff(InMinCutoff), CutoffSlope(InCutoffSlope), DeltaCutoff(InDeltaCutoff)
55 Пустое тело функции.
```

<a id="sym-360334"></a>

## UE::XRCreative::FOneEuroFilter::Filter

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 59 · function

```
FVector UE::XRCreative::FOneEuroFilter::Filter(const FVector & InRaw,const double InDeltaTime)
```

AST · строки 59–72

```
62 Объявляет — const FVector Delta = RawFilter.IsFirstTime() == true ? FVector::ZeroVector : (InRaw - RawFilter.GetPrevious()) * InDeltaTime;
65 Объявляет — const FVector Estimated = DeltaFilter.Filter(Delta, FVector(CalculateAlpha(DeltaCutoff, InDeltaTime)));
68 Объявляет — const FVector Cutoff = CalculateCutoff(Estimated);
71 Возвращает RawFilter.Filter(InRaw, CalculateAlpha(Cutoff, InDeltaTime))
```

<a id="sym-360335"></a>

## UE::XRCreative::FOneEuroFilter::SetMinCutoff

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 74 · function

```
void UE::XRCreative::FOneEuroFilter::SetMinCutoff(const double InMinCutoff)
```

Выполняет присваивание MinCutoff из InMinCutoff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в MinCutoff значение InMinCutoff
```

<a id="sym-360336"></a>

## UE::XRCreative::FOneEuroFilter::SetCutoffSlope

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 79 · function

```
void UE::XRCreative::FOneEuroFilter::SetCutoffSlope(const double InCutoffSlope)
```

Выполняет присваивание CutoffSlope из InCutoffSlope. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в CutoffSlope значение InCutoffSlope
```

<a id="sym-360337"></a>

## UE::XRCreative::FOneEuroFilter::SetDeltaCutoff

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 84 · function

```
void UE::XRCreative::FOneEuroFilter::SetDeltaCutoff(const double InDeltaCutoff)
```

Выполняет присваивание DeltaCutoff из InDeltaCutoff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в DeltaCutoff значение InDeltaCutoff
```

<a id="sym-360338"></a>

## UE::XRCreative::FOneEuroFilter::CalculateCutoff

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 89 · function

```
const FVector UE::XRCreative::FOneEuroFilter::CalculateCutoff(const FVector & InValue)
```

AST · строки 89–97

```
91 Объявляет — FVector Result;
92 Цикл — for (int i = 0; i < 3; i++)
94   Записывает в Result[i] значение MinCutoff + CutoffSlope * FMath::Abs(InValue[i])
96 Возвращает Result
```

<a id="sym-360339"></a>

## UE::XRCreative::FOneEuroFilter::CalculateAlpha

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 99 · function

```
const FVector UE::XRCreative::FOneEuroFilter::CalculateAlpha(const FVector & InCutoff,const double InDeltaTime) const
```

AST · строки 99–107

```
101 Объявляет — FVector Result;
102 Цикл — for (int i = 0; i < 3; i++)
104   Записывает в Result[i] значение CalculateAlpha(InCutoff[i], InDeltaTime)
106 Возвращает Result
```

<a id="sym-360340"></a>

## UE::XRCreative::FOneEuroFilter::CalculateAlpha

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.cpp, строка 109 · function

```
const double UE::XRCreative::FOneEuroFilter::CalculateAlpha(const double InCutoff,const double InDeltaTime) const
```

AST · строки 109–113

```
111 Объявляет — const double tau = 1.0 / (2 * UE_DOUBLE_PI * InCutoff);
112 Возвращает 1.0 / (1.0 + tau / InDeltaTime)
```

<a id="sym-360341"></a>

## UE::XRCreative::FOneEuroFilter::FLowpassFilter::FLowpassFilter

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 25 · prototype

```
UE::XRCreative::FOneEuroFilter::FLowpassFilter::FLowpassFilter()
```

[Разбор связанной реализации](symbols-0361.md#sym-360328)

Комментарий исходника

```
Default constructor
```

<a id="sym-360342"></a>

## UE::XRCreative::FOneEuroFilter::FLowpassFilter::Filter

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 28 · prototype

```
FVector UE::XRCreative::FOneEuroFilter::FLowpassFilter::Filter(const FVector & InValue,const FVector & InAlpha)
```

[Разбор связанной реализации](symbols-0361.md#sym-360329)

Комментарий исходника

```
Calculate
```

<a id="sym-360343"></a>

## UE::XRCreative::FOneEuroFilter::FLowpassFilter::IsFirstTime

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 31 · prototype

```
bool UE::XRCreative::FOneEuroFilter::FLowpassFilter::IsFirstTime() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360330)

Комментарий исходника

```
If the filter was not executed yet
```

<a id="sym-360344"></a>

## UE::XRCreative::FOneEuroFilter::FLowpassFilter::GetPrevious

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 34 · prototype

```
FVector UE::XRCreative::FOneEuroFilter::FLowpassFilter::GetPrevious() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360331)

Комментарий исходника

```
Get the previous filtered value
```

<a id="sym-360345"></a>

## UE::XRCreative::FOneEuroFilter::FOneEuroFilter

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 48 · prototype

```
UE::XRCreative::FOneEuroFilter::FOneEuroFilter()
```

[Разбор связанной реализации](symbols-0361.md#sym-360332)

Комментарий исходника

```
Default constructor
```

<a id="sym-360346"></a>

## UE::XRCreative::FOneEuroFilter::FOneEuroFilter

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 50 · prototype

```
UE::XRCreative::FOneEuroFilter::FOneEuroFilter(const double InMinCutoff,const double InCutoffSlope,const double InDeltaCutoff)
```

[Разбор связанной реализации](symbols-0361.md#sym-360333)

<a id="sym-360347"></a>

## UE::XRCreative::FOneEuroFilter::Filter

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 53 · prototype

```
FVector UE::XRCreative::FOneEuroFilter::Filter(const FVector & InRaw,const double InDeltaTime)
```

[Разбор связанной реализации](symbols-0361.md#sym-360334)

Комментарий исходника

```
Smooth vector
```

<a id="sym-360348"></a>

## UE::XRCreative::FOneEuroFilter::SetMinCutoff

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 56 · prototype

```
void UE::XRCreative::FOneEuroFilter::SetMinCutoff(const double InMinCutoff)
```

[Разбор связанной реализации](symbols-0361.md#sym-360335)

Комментарий исходника

```
Set the minimum cutoff
```

<a id="sym-360349"></a>

## UE::XRCreative::FOneEuroFilter::SetCutoffSlope

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 59 · prototype

```
void UE::XRCreative::FOneEuroFilter::SetCutoffSlope(const double InCutoffSlope)
```

[Разбор связанной реализации](symbols-0361.md#sym-360336)

Комментарий исходника

```
Set the cutoff slope
```

<a id="sym-360350"></a>

## UE::XRCreative::FOneEuroFilter::SetDeltaCutoff

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 62 · prototype

```
void UE::XRCreative::FOneEuroFilter::SetDeltaCutoff(const double InDeltaCutoff)
```

[Разбор связанной реализации](symbols-0361.md#sym-360337)

Комментарий исходника

```
Set the delta slope
```

<a id="sym-360351"></a>

## UE::XRCreative::FOneEuroFilter::CalculateCutoff

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 66 · prototype

```
const FVector UE::XRCreative::FOneEuroFilter::CalculateCutoff(const FVector & InValue)
```

[Разбор связанной реализации](symbols-0361.md#sym-360338)

<a id="sym-360352"></a>

## UE::XRCreative::FOneEuroFilter::CalculateAlpha

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 67 · prototype

```
const FVector UE::XRCreative::FOneEuroFilter::CalculateAlpha(const FVector & InCutoff,const double InDeltaTime) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360339)

<a id="sym-360353"></a>

## UE::XRCreative::FOneEuroFilter::CalculateAlpha

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/OneEuroFilter.h, строка 68 · prototype

```
const double UE::XRCreative::FOneEuroFilter::CalculateAlpha(const double InCutoff,const double InDeltaTime) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360340)

<a id="sym-360354"></a>

## AXRCreativeAvatar::AXRCreativeAvatar

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 43 · function

```
AXRCreativeAvatar::AXRCreativeAvatar(const FObjectInitializer & ObjectInitializer)
```

AST · строки 43–103

```
45 Объявляет — USceneComponent* SceneRoot = CreateDefaultSubobject<USceneComponent>("Root");
46 Вызывает SetRootComponent(SceneRoot)
48 Записывает в LeftController значение CreateDefaultSubobject<UMotionControllerComponent>("LeftController")
49 Вызывает LeftController->SetupAttachment(GetRootComponent())
50 Записывает в LeftController->bTickInEditor значение true
51 Записывает в LeftController->MotionSource значение "Left"
53 Записывает в LeftControllerAim значение CreateDefaultSubobject<UMotionControllerComponent>("LeftControllerAim")
54 Вызывает LeftControllerAim->SetupAttachment(GetRootComponent())
55 Записывает в LeftControllerAim->bTickInEditor значение true
56 Записывает в LeftControllerAim->MotionSource значение "LeftAim"
58 Записывает в LeftControllerPointer значение CreateDefaultSubobject<UXRCreativePointerComponent>("LeftControllerPointer")
59 Вызывает LeftControllerPointer->SetupAttachment(LeftControllerAim)
60 Записывает в LeftControllerPointer->bTickInEditor значение true
62 Записывает в LeftControllerModel значение CreateDefaultSubobject<USkeletalMeshComponent>("LeftControllerSkeletalMeshComponent")
63 Вызывает LeftControllerModel->SetupAttachment(LeftController)
64 Записывает в LeftControllerModel->bTickInEditor значение true
65 Вызывает LeftControllerModel->SetCastShadow(false)
67 Записывает в RightController значение CreateDefaultSubobject<UMotionControllerComponent>("RightController")
68 Вызывает RightController->SetupAttachment(GetRootComponent())
69 Записывает в RightController->bTickInEditor значение true
70 Записывает в RightController->MotionSource значение "Right"
72 Записывает в RightControllerAim значение CreateDefaultSubobject<UMotionControllerComponent>("RightControllerAim")
73 Вызывает RightControllerAim->SetupAttachment(GetRootComponent())
74 Записывает в RightControllerAim->bTickInEditor значение true
75 Записывает в RightControllerAim->MotionSource значение "RightAim"
77 Записывает в RightControllerPointer значение CreateDefaultSubobject<UXRCreativePointerComponent>("RightControllerPointer")
78 Вызывает RightControllerPointer->SetupAttachment(RightControllerAim)
79 Записывает в RightControllerPointer->bTickInEditor значение true
81 Записывает в RightControllerModel значение CreateDefaultSubobject<USkeletalMeshComponent>("RightControllerSkeletalMeshComponent")
82 Вызывает RightControllerModel->SetupAttachment(RightController)
83 Записывает в RightControllerModel->bTickInEditor значение true
84 Вызывает RightControllerModel->SetCastShadow(false)
86 Записывает в MenuWidget значение CreateDefaultSubobject<UWidgetComponent>("Widget")
87 Вызывает MenuWidget->SetupAttachment(LeftControllerAim)
88 Записывает в MenuWidget->bTickInEditor значение true
89 Вызывает MenuWidget->SetEditTimeUsable(true)
90 Вызывает MenuWidget->SetCastShadow(false)
92 Записывает в WidgetInteraction значение CreateDefaultSubobject<UWidgetInteractionComponent>("WidgetInteraction")
93 Вызывает WidgetInteraction->SetupAttachment(RightControllerAim)
94 Записывает в WidgetInteraction->bTickInEditor значение true
95 Записывает в WidgetInteraction->bShowDebug значение false
96 Записывает в WidgetInteraction->InteractionDistance значение 50.0
98 Записывает в ToolsComponent значение CreateDefaultSubobject<UXRCreativeITFComponent>("ToolsComponent")
99 Записывает в ToolsComponent->bTickInEditor значение true
100 Вызывает ToolsComponent->SetPointerComponent(RightControllerPointer)
102 Записывает в BaseEyeHeight значение 0.0f
```

<a id="sym-360355"></a>

## AXRCreativeAvatar::OnConstruction

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 106 · function

```
void AXRCreativeAvatar::OnConstruction(const FTransform & InTransform)
```

AST · строки 106–148

```
108 Вызывает Super::OnConstruction(InTransform)
110 Если (!HasAnyFlags(RF_ClassDefaultObject) && !InputComponent)
112   Записывает в InputComponent значение NewObject<UInputComponent>(this, UInputSettings::GetDefaultInputComponentClass(), TEXT("XRCreativeInput0"), RF_Transient)
113   Вызывает RegisterInputComponent()
114   Вызывает UInputDelegateBinding::BindInputDelegatesWithSubojects(this, InputComponent)
118 Объявляет — TInlineComponentArray<USkeletalMeshComponent*> SkeletalMeshComponents;
119 Вызывает GetComponents(SkeletalMeshComponents)
120 Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : SkeletalMeshComponents)
122   Вызывает SkeletalMeshComponent->SetUpdateAnimationInEditor(true)
125 Ветка препроцессора — #if WITH_EDITOR
126   Объявляет — UWorld* World = GetWorld();
127   Объявляет — const bool bActorsInitialized = World && World->AreActorsInitialized();
128   Если (!bActorsInitialized && !ToolsComponent->HasBeenInitialized())
131     Вызывает ToolsComponent->InitializeComponent()
133   Объявляет — UXRCreativeEditorSettings* Settings = UXRCreativeEditorSettings::GetXRCreativeEditorSettings();
134   Вызывает UE_LOGF(LogXRCreative, Log, "Handedness: %ls", *UEnum::GetValueAsString(Settings->Handedness) )
136   Если (Settings->Handedness == EXRCreativeHandedness::Left)
138     Вызывает ToolsComponent->SetPointerComponent(LeftControllerPointer)
142 Если (!IsTemplate())
144   Ветка препроцессора — #if WITH_EDITOR
145     Вызывает MultiUserStartup()
```

<a id="sym-360356"></a>

## AXRCreativeAvatar::BeginDestroy

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 150 · function

```
void AXRCreativeAvatar::BeginDestroy()
```

AST · строки 150–162

```
152 Вызывает UnregisterInputComponent()
154 Если (!IsTemplate())
156   Ветка препроцессора — #if WITH_EDITOR
157     Вызывает MultiUserShutdown()
161 Вызывает Super::BeginDestroy()
```

<a id="sym-360357"></a>

## AXRCreativeAvatar::Tick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 165 · function

```
void AXRCreativeAvatar::Tick(float InDeltaSeconds)
```

AST · строки 165–170

```
167 Вызывает Super::Tick(InDeltaSeconds)
169 Вызывает ProcessHaptics(InDeltaSeconds)
```

<a id="sym-360358"></a>

## AXRCreativeAvatar::BeginPlay

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 173 · function

```
void AXRCreativeAvatar::BeginPlay()
```

AST · строки 173–184

```
175 Если (AXRCreativeGameMode* GameMode = Cast<AXRCreativeGameMode>(GetWorld()->GetAuthGameMode()))
177   Если (UXRCreativeToolset* ModeToolset = GameMode->GetToolset())
179     Вызывает ConfigureToolset(ModeToolset)
183 Вызывает Super::BeginPlay()
```

<a id="sym-360359"></a>

## AXRCreativeAvatar::GetActorEyesViewPoint

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 187 · function

```
void AXRCreativeAvatar::GetActorEyesViewPoint(FVector & Location,FRotator & Rotation) const
```

AST · строки 187–192

```
189 Объявляет — FTransform HeadTransform = GetHeadTransform();
190 Записывает в Location значение HeadTransform.GetLocation()
191 Записывает в Rotation значение HeadTransform.GetRotation().Rotator()
```

<a id="sym-360360"></a>

## AXRCreativeAvatar::ConfigureToolset

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 195 · function

```
void AXRCreativeAvatar::ConfigureToolset(UXRCreativeToolset * InToolset)
```

AST · строки 195–210

```
197 Вызывает check(InToolset)
198 Вызывает ensure(Toolset == nullptr)
200 Записывает в Toolset значение InToolset
202 Перебор — for (const FXRCreativeToolEntry& ToolEntry : Toolset->Tools)
204   Если (ensure(ToolEntry.ToolClass))
206     Объявляет — UXRCreativeTool* NewTool = NewObject<UXRCreativeTool>(this, ToolEntry.ToolClass);
207     Вызывает Tools.Add(NewTool)
```

<a id="sym-360361"></a>

## AXRCreativeAvatar::GetHeadTransform

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 213 · function

```
FTransform AXRCreativeAvatar::GetHeadTransform() const
```

AST · строки 213–216

```
215 Возвращает GetHeadTransformRoomSpace() * GetActorTransform()
```

<a id="sym-360362"></a>

## AXRCreativeAvatar::GetHeadTransformRoomSpace

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 219 · function

```
FTransform AXRCreativeAvatar::GetHeadTransformRoomSpace() const
```

AST · строки 219–233

```
221 Объявляет — FQuat RoomSpaceHeadOrientation;
222 Объявляет — FVector RoomSpaceHeadLocation;
223 Если (GEngine && GEngine->XRSystem && GEngine->XRSystem->GetCurrentPose(IXRTrackingSystem::HMDDeviceId, RoomSpaceHeadOrientation, RoomSpaceHeadLocation))
226   Возвращает FTransform( RoomSpaceHeadOrientation, RoomSpaceHeadLocation, FVector(1.0f))
232 Возвращает FTransform()
```

<a id="sym-360363"></a>

## AXRCreativeAvatar::GetLaserForHand

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 236 · function

```
bool AXRCreativeAvatar::GetLaserForHand(EControllerHand InHand,FVector & OutLaserStart,FVector & OutLaserEnd) const
```

AST · строки 236–257

```
238 Объявляет — UXRCreativePointerComponent* Pointer = nullptr;
239 Выбор ветви — switch (InHand)
241   Ветка EControllerHand::Left
241     Записывает в Pointer значение LeftControllerPointer
241     Выходит из ближайшего цикла или switch — break;
242   Ветка EControllerHand::Right
242     Записывает в Pointer значение RightControllerPointer
242     Выходит из ближайшего цикла или switch — break;
245 Если (Pointer && Pointer->IsEnabled())
247   Объявляет — const FHitResult& LaserHitResult = Pointer->GetHitResult();
248   Записывает в OutLaserStart значение Pointer->GetComponentLocation()
249   Записывает в OutLaserEnd значение LaserHitResult.bBlockingHit ? LaserHitResult.ImpactPoint : LaserHitResult.TraceEnd
253   Возвращает true
256 Возвращает false
```

<a id="sym-360364"></a>

## AXRCreativeAvatar::SetComponentTickInEditor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 260 · function

```
void AXRCreativeAvatar::SetComponentTickInEditor(UActorComponent * InComponent,bool bInShouldTickInEditor)
```

AST · строки 260–268

```
262 Если (!InComponent || InComponent->GetOwner() != this)
264   Завершает вызов без значения
267 Записывает в InComponent->bTickInEditor значение bInShouldTickInEditor
```

<a id="sym-360365"></a>

## AXRCreativeAvatar::RegisterObjectForInput

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 271 · function

```
void AXRCreativeAvatar::RegisterObjectForInput(UObject * InObject)
```

AST · строки 271–278

```
273 Если (IsValid(InputComponent) && IsValid(InObject))
275   Вызывает InputComponent->ClearBindingsForObject(InObject)
276   Вызывает UInputDelegateBinding::BindInputDelegates(InObject->GetClass(), InputComponent, InObject)
```

<a id="sym-360366"></a>

## AXRCreativeAvatar::UnregisterObjectForInput

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 281 · function

```
void AXRCreativeAvatar::UnregisterObjectForInput(UObject * InObject)
```

AST · строки 281–287

```
283 Если (IsValid(InputComponent) && InObject)
285   Вызывает InputComponent->ClearBindingsForObject(InObject)
```

<a id="sym-360367"></a>

## AXRCreativeAvatar::AddInputMappingContext

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 290 · function

```
void AXRCreativeAvatar::AddInputMappingContext(UInputMappingContext * InContext,int32 InPriority,const FModifyContextOptions Options)
```

AST · строки 290–299

```
292 Если (IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetEnhancedInputSubsystemInterface())
294   Если (IsValid(InContext))
296     Вызывает EnhancedInputSubsystemInterface->AddMappingContext(InContext, InPriority, Options)
```

<a id="sym-360368"></a>

## AXRCreativeAvatar::RemoveInputMappingContext

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 302 · function

```
void AXRCreativeAvatar::RemoveInputMappingContext(UInputMappingContext * InContext,const FModifyContextOptions Options)
```

AST · строки 302–311

```
304 Если (IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetEnhancedInputSubsystemInterface())
306   Если (IsValid(InContext))
308     Вызывает EnhancedInputSubsystemInterface->RemoveMappingContext(InContext, Options)
```

<a id="sym-360369"></a>

## AXRCreativeAvatar::ClearAllInputMappings

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 313 · function

```
void AXRCreativeAvatar::ClearAllInputMappings()
```

AST · строки 313–319

```
315 Если (IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetEnhancedInputSubsystemInterface())
317   Вызывает EnhancedInputSubsystemInterface->ClearAllMappings()
```

<a id="sym-360370"></a>

## AXRCreativeAvatar::PlayHapticEffect

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 322 · function

```
void AXRCreativeAvatar::PlayHapticEffect(UHapticFeedbackEffect_Base * HapticEffect,const int ControllerID,const EControllerHand Hand,float Scale,bool bLoop)
```

AST · строки 322–340

```
324 Если (HapticEffect)
326   Выбор ветви — switch (Hand)
328     Ветка EControllerHand::Left
329       Вызывает ActiveHapticEffect_Left.Reset()
330       Записывает в ActiveHapticEffect_Left значение MakeShareable(new FActiveHapticFeedbackEffect (HapticEffect, Scale, bLoop))
331       Выходит из ближайшего цикла или switch — break;
332     Ветка EControllerHand::Right
333       Вызывает ActiveHapticEffect_Right.Reset()
334       Записывает в ActiveHapticEffect_Right значение MakeShareable(new FActiveHapticFeedbackEffect(HapticEffect, Scale, bLoop))
335       Выходит из ближайшего цикла или switch — break;
336     Ветка default
337       Вызывает UE_LOGF(LogXRCreative, Warning, "invalid hand specified (%d) for feedback effect %ls. Only left and right hand controllers supported", (int32)Hand, *HapticEffect->GetName())
```

<a id="sym-360371"></a>

## AXRCreativeAvatar::StopHapticEffect

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 342 · function

```
void AXRCreativeAvatar::StopHapticEffect(EControllerHand Hand,const int ControllerID)
```

AST · строки 342–359

```
344 Если (Hand == EControllerHand::Left)
346   Вызывает ActiveHapticEffect_Left.Reset()
348 Иначе
348   Если (Hand == EControllerHand::Right)
350     Вызывает ActiveHapticEffect_Right.Reset()
353 Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
354 Если (InputInterface)
356   Объявляет — FHapticFeedbackValues Values( 0.f, 0.f);
357   Вызывает InputInterface->SetHapticFeedbackValues(ControllerID, (int32)Hand, Values)
```

<a id="sym-360372"></a>

## AXRCreativeAvatar::ProcessHaptics

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 364 · function

```
void AXRCreativeAvatar::ProcessHaptics(const float DeltaTime)
```

AST · строки 364–407

```
366 Объявляет — FHapticFeedbackValues LeftHaptics, RightHaptics;
367 Объявляет — bool bLeftHapticsNeedUpdate = false;
368 Объявляет — bool bRightHapticsNeedUpdate = false;
370 Если (ActiveHapticEffect_Left.IsValid())
372   Объявляет — const bool bPlaying = ActiveHapticEffect_Left->Update(DeltaTime, LeftHaptics);
373   Если (!bPlaying)
375     Операция — ActiveHapticEffect_Left->bLoop ? ActiveHapticEffect_Left->Restart() : ActiveHapticEffect_Left.Reset()
377   Записывает в bLeftHapticsNeedUpdate значение true
380 Если (ActiveHapticEffect_Right.IsValid())
382   Объявляет — const bool bPlaying = ActiveHapticEffect_Right->Update(DeltaTime, RightHaptics);
383   Если (!bPlaying)
385     Операция — ActiveHapticEffect_Right->bLoop ? ActiveHapticEffect_Right->Restart() : ActiveHapticEffect_Right.Reset()
387   Записывает в bRightHapticsNeedUpdate значение true
390 Если (FSlateApplication::IsInitialized())
392   Объявляет — int32 ControllerID = 0;
394   Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
395   Если (InputInterface)
397     Если (bLeftHapticsNeedUpdate)
399       Вызывает InputInterface->SetHapticFeedbackValues(ControllerID, (int32) EControllerHand::Left, LeftHaptics)
401     Если (bRightHapticsNeedUpdate)
403       Вызывает InputInterface->SetHapticFeedbackValues(ControllerID, (int32) EControllerHand::Right, RightHaptics)
```

<a id="sym-360373"></a>

## AXRCreativeAvatar::GetEnhancedInputSubsystemInterface

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 409 · function

```
IEnhancedInputSubsystemInterface * AXRCreativeAvatar::GetEnhancedInputSubsystemInterface() const
```

AST · строки 409–425

```
411 Если (const UWorld* World = GetWorld(); IsValid(World) && World->IsGameWorld())
413   Если (const ULocalPlayer* FirstLocalPlayer = World->GetFirstLocalPlayerFromController())
415     Возвращает ULocalPlayer::GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(FirstLocalPlayer)
418 Ветка препроцессора — #if WITH_EDITOR
419   Вложенное определение — else if (GEditor)
424 Возвращает nullptr
```

<a id="sym-360374"></a>

## AXRCreativeAvatar::RegisterInputComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 428 · function

```
void AXRCreativeAvatar::RegisterInputComponent()
```

AST · строки 428–452

```
431 Вызывает UnregisterInputComponent()
433 Если (const UWorld* World = GetWorld(); IsValid(World) && World->IsGameWorld())
435   Если (APlayerController* PC = World->GetFirstPlayerController())
437     Вызывает PC->PushInputComponent(InputComponent)
438     Записывает в bIsInputRegistered значение true
441 Ветка препроцессора — #if WITH_EDITOR
442   Вложенное определение — else if (GEditor)
```

<a id="sym-360375"></a>

## AXRCreativeAvatar::UnregisterInputComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 455 · function

```
void AXRCreativeAvatar::UnregisterInputComponent()
```

AST · строки 455–476

```
458 Если (const UWorld* World = GetWorld(); IsValid(World) && World->IsGameWorld())
460   Если (APlayerController* PC = World->GetFirstPlayerController())
462     Вызывает PC->PopInputComponent(InputComponent)
465 Ветка препроцессора — #if WITH_EDITOR
466   Если (GEditor)
468     Если (UEnhancedInputEditorSubsystem* EditorInputSubsystem = GEditor->GetEditorSubsystem<UEnhancedInputEditorSubsystem>())
470       Вызывает EditorInputSubsystem->PopInputComponent(InputComponent)
475 Записывает в bIsInputRegistered значение false
```

<a id="sym-360376"></a>

## AXRCreativeAvatar::InternalSpawnTransientActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 479 · function

```
AActor * AXRCreativeAvatar::InternalSpawnTransientActor(TSubclassOf<AActor> ActorClass,const FString & ActorName,TOptional<TFunctionRef<void (AActor *)>> DeferredConstructionCallback)
```

AST · строки 479–529

```
484 Ветка препроцессора — #if 0 // TODO: Move defer support into UEditorWorldExtension if we want world transitions
485   Если (IVREditorModule::IsAvailable())
487     Объявляет — UVREditorModeBase* VrMode = IVREditorModule::Get().GetVRModeBase();
488     Если (VrMode && (VrMode->GetWorld() == this->GetWorld()))
490       Возвращает VrMode->SpawnTransientSceneActor(ActorClass, ActorName)
495 Объявляет — UWorld* World = GetWorld();
497 Ветка препроцессора — #if WITH_EDITOR
498   Объявляет — const bool bWasWorldPackageDirty = World->GetOutermost()->IsDirty();
501 Объявляет — FActorSpawnParameters ActorSpawnParameters;
502 Записывает в ActorSpawnParameters.Name значение MakeUniqueObjectName(World->GetCurrentLevel(), ActorClass, *ActorName)
503 Записывает в ActorSpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
504 Записывает в ActorSpawnParameters.ObjectFlags значение RF_Transient | RF_DuplicateTransient
506 Если (DeferredConstructionCallback.IsSet())
510   Записывает в ActorSpawnParameters.bDeferConstruction значение true
513 Объявляет — AActor* Actor = World->SpawnActor<AActor>(ActorClass, ActorSpawnParameters);
515 Если (DeferredConstructionCallback.IsSet())
517   Вызывает (*DeferredConstructionCallback)(Actor)
520 Ветка препроцессора — #if WITH_EDITOR
522   Если (!bWasWorldPackageDirty)
524     Вызывает World->GetOutermost()->SetDirtyFlag(false)
528 Возвращает Actor
```

<a id="sym-360377"></a>

## AXRCreativeAvatar::OpenLevelSequence

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 532 · function

```
ALevelSequenceActor * AXRCreativeAvatar::OpenLevelSequence(ULevelSequence * LevelSequence)
```

AST · строки 532–550

```
534 Если (!ensure(LevelSequence))
536   Возвращает nullptr
539 Объявляет — ALevelSequenceActor* Actor = CastChecked<ALevelSequenceActor>(SpawnTransientActor( ALevelSequenceActor::StaticClass(), TEXT("XRCreativeSequence"), [LevelSequence](AActor* NewActor) { ALevelSequenceActor* NewLSA = CastChecked<ALevelSequenceActor>(NewActor); NewLSA->SetSequence(LevelSequence); NewLSA->InitializePlayer(); NewLSA->FinishSpawning(FTransform::Identity); }));
549 Возвращает Actor
```

<a id="sym-360378"></a>

## AXRCreativeAvatar::OpenLevelSequence::__anon79d990b00102

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 542 · function

```
AXRCreativeAvatar::OpenLevelSequence::__anon79d990b00102(AActor* NewActor)
```

Лямбда AST · строки 542–547

```
541 Захват лямбды — [LevelSequence]
543 Объявляет — ALevelSequenceActor* NewLSA = CastChecked<ALevelSequenceActor>(NewActor);
544 Вызывает NewLSA->SetSequence(LevelSequence)
545 Вызывает NewLSA->InitializePlayer()
546 Вызывает NewLSA->FinishSpawning(FTransform::Identity)
```

<a id="sym-360379"></a>

## AXRCreativeAvatar::MultiUserStartup

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 555 · function

```
void AXRCreativeAvatar::MultiUserStartup()
```

AST · строки 555–571

```
557 Если (IMultiUserClientModule::IsAvailable())
559   Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
561     Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
562     Записывает в OnSessionStartupHandle значение ConcertClient->OnSessionStartup().AddUObject(this, &AXRCreativeAvatar::HandleSessionStartup)
563     Записывает в OnSessionShutdownHandle значение ConcertClient->OnSessionShutdown().AddUObject(this, &AXRCreativeAvatar::HandleSessionShutdown)
565     Если (TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession())
567       Вызывает HandleSessionStartup(ConcertClientSession.ToSharedRef())
```

<a id="sym-360380"></a>

## AXRCreativeAvatar::MultiUserShutdown

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 574 · function

```
void AXRCreativeAvatar::MultiUserShutdown()
```

AST · строки 574–594

```
576 Если (IMultiUserClientModule::IsAvailable())
578   Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
580     Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
582     Если (TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession())
584       Вызывает HandleSessionShutdown(ConcertClientSession.ToSharedRef())
587     Вызывает ConcertClient->OnSessionStartup().Remove(OnSessionStartupHandle)
588     Вызывает OnSessionStartupHandle.Reset()
590     Вызывает ConcertClient->OnSessionShutdown().Remove(OnSessionShutdownHandle)
591     Вызывает OnSessionShutdownHandle.Reset()
```

<a id="sym-360381"></a>

## AXRCreativeAvatar::HandleSessionStartup

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 597 · function

```
void AXRCreativeAvatar::HandleSessionStartup(TSharedRef<IConcertClientSession> InSession)
```

Выполняет присваивание WeakSession из InSession. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 597–602

```
599 Записывает в WeakSession значение InSession
```

<a id="sym-360382"></a>

## AXRCreativeAvatar::HandleSessionShutdown

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeAvatar.cpp, строка 605 · function

```
void AXRCreativeAvatar::HandleSessionShutdown(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 605–613

```
607 Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
612 Вызывает WeakSession.Reset()
```

<a id="sym-360383"></a>

## AXRCreativeGameMode::GetToolset

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeGameMode.cpp, строка 7 · function

```
UXRCreativeToolset * AXRCreativeGameMode::GetToolset() const
```

Возвращает результат ToolsetClass.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает ToolsetClass.LoadSynchronous()
```

<a id="sym-360384"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogXRCreative,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-360385"></a>

## UXRCreativePointerComponent::UXRCreativePointerComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativePointerComponent.cpp, строка 8 · function

```
UXRCreativePointerComponent::UXRCreativePointerComponent()
```

AST · строки 8–24

```
10 Записывает в PrimaryComponentTick.bCanEverTick значение true
11 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
12 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
13 Записывает в PrimaryComponentTick.bTickEvenWhenPaused значение true
15 Записывает в bAutoActivate значение true
16 Записывает в bWantsInitializeComponent значение true
18 Записывает в bEnabled значение true
19 Записывает в TraceMaxLength значение 30000.0f
20 Записывает в SmoothingLag значение 0.007f
21 Записывает в SmoothingMinCutoff значение 0.9f
23 Записывает в SmoothingFilter значение MakePimpl<UE::XRCreative::FOneEuroFilter>(SmoothingMinCutoff, SmoothingLag, 1.0f)
```

<a id="sym-360386"></a>

## UXRCreativePointerComponent::InitializeComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativePointerComponent.cpp, строка 27 · function

```
void UXRCreativePointerComponent::InitializeComponent()
```

AST · строки 27–41

```
29 Вызывает Super::InitializeComponent()
32 Объявляет — USceneComponent* Ancestor = this;
33 Цикл с условием — while (Ancestor->GetAttachParent())
35   Записывает в Ancestor значение Ancestor->GetAttachParent()
36   Если (UMotionControllerComponent* MotionParent = Cast<UMotionControllerComponent>(Ancestor))
38     Вызывает PrimaryComponentTick.AddPrerequisite(MotionParent, MotionParent->PrimaryComponentTick)
```

<a id="sym-360387"></a>

## UXRCreativePointerComponent::UninitializeComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativePointerComponent.cpp, строка 44 · function

```
void UXRCreativePointerComponent::UninitializeComponent()
```

Передаёт управление Super::UninitializeComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Super::UninitializeComponent()
```

<a id="sym-360388"></a>

## UXRCreativePointerComponent::GetQueryParams

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativePointerComponent.cpp, строка 50 · function

```
FCollisionQueryParams UXRCreativePointerComponent::GetQueryParams() const
```

AST · строки 50–57

```
52 Объявляет — FCollisionQueryParams QueryParams;
53 Вызывает QueryParams.AddIgnoredActors(IgnoredActors)
54 Вызывает QueryParams.AddIgnoredComponents(IgnoredComponents)
55 Записывает в QueryParams.bTraceComplex значение true
56 Возвращает QueryParams
```

<a id="sym-360389"></a>

## UXRCreativePointerComponent::TickComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativePointerComponent.cpp, строка 60 · function

```
void UXRCreativePointerComponent::TickComponent(float InDeltaTime,enum ELevelTick InTickType,FActorComponentTickFunction * InThisTickFunction)
```

AST · строки 60–68

```
62 Вызывает Super::TickComponent(InDeltaTime, InTickType, InThisTickFunction)
64 Записывает в RawTraceEnd значение GetComponentLocation() + (GetForwardVector() * TraceMaxLength)
65 Объявляет — const FVector FilteredTraceEnd = SmoothingFilter->Filter(RawTraceEnd, InDeltaTime);
67 Вызывает GetWorld()->LineTraceSingleByChannel(HitResult, GetComponentLocation(), FilteredTraceEnd, ECC_Visibility, GetQueryParams())
```

<a id="sym-360390"></a>

## UXRCreativePointerComponent::GetRawTraceEnd

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativePointerComponent.cpp, строка 71 · function

```
FVector UXRCreativePointerComponent::GetRawTraceEnd(const bool bScaledByImpact) const
```

AST · строки 71–83

```
73 Если (bScaledByImpact)
75   Объявляет — const FVector TraceStart = GetComponentLocation();
76   Возвращает TraceStart + ((RawTraceEnd - TraceStart) * HitResult.Time)
78 Иначе
80   Возвращает RawTraceEnd
```

<a id="sym-360391"></a>

## UXRCreativePointerComponent::GetFilteredTraceEnd

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativePointerComponent.cpp, строка 86 · function

```
FVector UXRCreativePointerComponent::GetFilteredTraceEnd(const bool bScaledByImpact) const
```

AST · строки 86–97

```
88 Если (bScaledByImpact)
90   Объявляет — const FVector TraceStart = GetComponentLocation();
91   Возвращает TraceStart + ((HitResult.TraceEnd - TraceStart) * HitResult.Time)
93 Иначе
95   Возвращает HitResult.TraceEnd
```

<a id="sym-360392"></a>

## UXRCreativeSettings::GetCategoryName

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeSettings.cpp, строка 12 · function

```
FName UXRCreativeSettings::GetCategoryName() const
```

AST · строки 12–15

```
14 Возвращает UE::XRCreative::Private::PluginsCategoryName
```

<a id="sym-360393"></a>

## UXRCreativeSettings::GetXRCreativeSettings

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeSettings.cpp, строка 17 · function

```
UXRCreativeSettings * UXRCreativeSettings::GetXRCreativeSettings()
```

AST · строки 17–20

```
19 Возвращает GetMutableDefault<UXRCreativeSettings>()
```

<a id="sym-360394"></a>

## UXRCreativeEditorSettings::GetCategoryName

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeSettings.cpp, строка 22 · function

```
FName UXRCreativeEditorSettings::GetCategoryName() const
```

AST · строки 22–25

```
24 Возвращает UE::XRCreative::Private::PluginsCategoryName
```

<a id="sym-360395"></a>

## UXRCreativeEditorSettings::GetXRCreativeEditorSettings

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeSettings.cpp, строка 27 · function

```
UXRCreativeEditorSettings * UXRCreativeEditorSettings::GetXRCreativeEditorSettings()
```

AST · строки 27–30

```
29 Возвращает GetMutableDefault<UXRCreativeEditorSettings>()
```

<a id="sym-360396"></a>

## UXRCreativeSubsystem::Initialize

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeSubsystem.cpp, строка 13 · function

```
void UXRCreativeSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 13–17

```
15 Вызывает Super::Initialize(Collection)
16 Записывает в ViewModelCollection значение NewObject<UMVVMViewModelCollectionObject>(this)
```

<a id="sym-360397"></a>

## UXRCreativeSubsystem::EnterVRMode

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeSubsystem.cpp, строка 21 · function

```
bool UXRCreativeSubsystem::EnterVRMode()
```

AST · строки 21–31

```
23 Объявляет — IVREditorModule& VREditorModule = IVREditorModule::Get();
24 Если (VREditorModule.IsVREditorAvailable())
26   Вызывает VREditorModule.EnableVREditor(true)
27   Возвращает true
30 Возвращает false
```

<a id="sym-360398"></a>

## UXRCreativeSubsystem::ExitVRMode

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeSubsystem.cpp, строка 34 · function

```
void UXRCreativeSubsystem::ExitVRMode()
```

AST · строки 34–41

```
36 Объявляет — IVREditorModule& VREditorModule = IVREditorModule::Get();
37 Если (VREditorModule.IsVREditorEnabled())
39   Вызывает VREditorModule.EnableVREditor(false)
```

<a id="sym-360399"></a>

## AXRCreativeTeleporter::AXRCreativeTeleporter

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeTeleporter.cpp, строка 9 · function

```
AXRCreativeTeleporter::AXRCreativeTeleporter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–45

```
12 Записывает в PrimaryActorTick.bCanEverTick значение true
14 Объявляет — USceneComponent* SceneRoot = CreateDefaultSubobject<USceneComponent>("Root");
15 Вызывает SetRootComponent(SceneRoot)
17 Записывает в LeftController значение CreateDefaultSubobject<UMotionControllerComponent>("LeftController")
18 Вызывает LeftController->SetupAttachment(GetRootComponent())
19 Записывает в LeftController->bTickInEditor значение true
20 Записывает в LeftController->MotionSource значение "Left"
22 Записывает в RightController значение CreateDefaultSubobject<UMotionControllerComponent>("RightController")
23 Вызывает RightController->SetupAttachment(GetRootComponent())
24 Записывает в RightController->bTickInEditor значение true
25 Записывает в RightController->MotionSource значение "Right"
27 Записывает в TeleportMesh значение CreateDefaultSubobject<UStaticMeshComponent>("TeleportMesh")
28 Вызывает TeleportMesh->SetupAttachment(GetRootComponent())
29 Вызывает TeleportMesh->SetMobility(EComponentMobility::Movable)
31 Записывает в HeadMountedDisplay значение CreateDefaultSubobject<UMotionControllerComponent>("HeadMountedDisplay")
32 Вызывает HeadMountedDisplay->SetupAttachment(GetRootComponent())
33 Записывает в HeadMountedDisplay->bTickInEditor значение true
34 Записывает в HeadMountedDisplay->MotionSource значение "HMD"
36 Записывает в LeftControllerVisual значение CreateDefaultSubobject<UStaticMeshComponent>("LeftControllerVisual")
37 Вызывает LeftControllerVisual->SetupAttachment(LeftController)
39 Записывает в RightControllerVisual значение CreateDefaultSubobject<UStaticMeshComponent>("RightControllerVisual")
40 Вызывает RightControllerVisual->SetupAttachment(RightController)
42 Записывает в HMDVisual значение CreateDefaultSubobject<UStaticMeshComponent>("HMDVisual")
43 Вызывает HMDVisual->SetupAttachment(HeadMountedDisplay)
```

<a id="sym-360400"></a>

## AXRCreativeTeleporter::BeginPlay

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeTeleporter.cpp, строка 48 · function

```
void AXRCreativeTeleporter::BeginPlay()
```

Передаёт управление Super::BeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–52

```
50 Вызывает Super::BeginPlay()
```

<a id="sym-360401"></a>

## AXRCreativeTeleporter::Tick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeTeleporter.cpp, строка 55 · function

```
void AXRCreativeTeleporter::Tick(float DeltaTime)
```

Передаёт управление Super::Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Super::Tick(DeltaTime)
```

<a id="sym-360402"></a>

## AXRCreativeToolActor::AXRCreativeToolActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeToolActor.cpp, строка 8 · function

```
AXRCreativeToolActor::AXRCreativeToolActor()
```

Выполняет присваивание PrimaryActorTick.bCanEverTick из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–12

```
11 Записывает в PrimaryActorTick.bCanEverTick значение true
```

<a id="sym-360403"></a>

## AXRCreativeToolActor::BeginPlay

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeToolActor.cpp, строка 15 · function

```
void AXRCreativeToolActor::BeginPlay()
```

Передаёт управление Super::BeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–19

```
17 Вызывает Super::BeginPlay()
```

<a id="sym-360404"></a>

## AXRCreativeToolActor::Tick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeToolActor.cpp, строка 22 · function

```
void AXRCreativeToolActor::Tick(float DeltaTime)
```

Передаёт управление Super::Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает Super::Tick(DeltaTime)
```

<a id="sym-360405"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeToolset.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogXRCreativeToolset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-360406"></a>

## UXRCreativeBlueprintableTool::GetToolInputMappingContext

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Private/XRCreativeToolset.cpp, строка 15 · function

```
UInputMappingContext * UXRCreativeBlueprintableTool::GetToolInputMappingContext()
```

AST · строки 15–35

```
17 Объявляет — UInputMappingContext* InputMappingContext = RightHandedInputMappingContext;
19 Ветка препроцессора — #if WITH_EDITOR
20   Объявляет — UXRCreativeEditorSettings* Settings = UXRCreativeEditorSettings::GetXRCreativeEditorSettings();
22   Если (Settings->Handedness == EXRCreativeHandedness::Left && LeftHandedInputMappingContext)
24     Записывает в InputMappingContext значение LeftHandedInputMappingContext
26   Иначе
26     Если (Settings->Handedness == EXRCreativeHandedness::Left && !LeftHandedInputMappingContext)
28       Записывает в InputMappingContext значение RightHandedInputMappingContext
29       Вызывает UE_LOGF(LogXRCreativeToolset, Warning, "Handedness is Left but no Left Handed Input Mapping Context found in Toolset - Using RightHand.")
34 Возвращает InputMappingContext
```

<a id="sym-360407"></a>

## AXRCreativeAvatar::AXRCreativeAvatar

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 39 · prototype

```
AXRCreativeAvatar::AXRCreativeAvatar(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0361.md#sym-360354)

<a id="sym-360408"></a>

## AXRCreativeAvatar::HasLocalNetOwner

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 41 · function

```
bool AXRCreativeAvatar::HasLocalNetOwner() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–45

```
44 Возвращает true
```

<a id="sym-360409"></a>

## AXRCreativeAvatar::OnConstruction

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 47 · prototype

```
void AXRCreativeAvatar::OnConstruction(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0361.md#sym-360355)

<a id="sym-360410"></a>

## AXRCreativeAvatar::BeginDestroy

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 48 · prototype

```
void AXRCreativeAvatar::BeginDestroy()
```

[Разбор связанной реализации](symbols-0361.md#sym-360356)

<a id="sym-360411"></a>

## AXRCreativeAvatar::Tick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 49 · prototype

```
void AXRCreativeAvatar::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0361.md#sym-360357)

<a id="sym-360412"></a>

## AXRCreativeAvatar::BeginPlay

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 50 · prototype

```
void AXRCreativeAvatar::BeginPlay()
```

[Разбор связанной реализации](symbols-0361.md#sym-360358)

<a id="sym-360413"></a>

## AXRCreativeAvatar::GetActorEyesViewPoint

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 51 · prototype

```
void AXRCreativeAvatar::GetActorEyesViewPoint(FVector & Location,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360359)

<a id="sym-360414"></a>

## AXRCreativeAvatar::ConfigureToolset

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 53 · prototype

```
void AXRCreativeAvatar::ConfigureToolset(UXRCreativeToolset * InToolset)
```

[Разбор связанной реализации](symbols-0361.md#sym-360360)

<a id="sym-360415"></a>

## AXRCreativeAvatar::GetToolset

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 54 · function

```
const UXRCreativeToolset * AXRCreativeAvatar::GetToolset() const
```

AST · строки 54–54

```
54 Возвращает Toolset
```

<a id="sym-360416"></a>

## AXRCreativeAvatar::GetTools

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 55 · function

```
const TArray<TObjectPtr<UXRCreativeTool>> & AXRCreativeAvatar::GetTools() const
```

Границы Ctags · строки 55–55

```
55 Возвращает Tools
```

<a id="sym-360417"></a>

## AXRCreativeAvatar::GetHeadTransform

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 58 · prototype

```
FTransform AXRCreativeAvatar::GetHeadTransform() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360361)

<a id="sym-360418"></a>

## AXRCreativeAvatar::GetHeadTransformRoomSpace

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 61 · prototype

```
FTransform AXRCreativeAvatar::GetHeadTransformRoomSpace() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360362)

<a id="sym-360419"></a>

## AXRCreativeAvatar::GetLaserForHand

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 63 · prototype

```
bool AXRCreativeAvatar::GetLaserForHand(EControllerHand InHand,FVector & OutLaserStart,FVector & OutLaserEnd) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360363)

<a id="sym-360420"></a>

## AXRCreativeAvatar::SetComponentTickInEditor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 66 · prototype

```
void AXRCreativeAvatar::SetComponentTickInEditor(UActorComponent * Component,bool bShouldTickInEditor)
```

[Разбор связанной реализации](symbols-0361.md#sym-360364)

<a id="sym-360421"></a>

## AXRCreativeAvatar::RegisterObjectForInput

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 76 · prototype

```
void AXRCreativeAvatar::RegisterObjectForInput(UObject * Object)
```

[Разбор связанной реализации](symbols-0361.md#sym-360365)

Комментарий исходника

```
Registers the given object with the Avatar's Input Component
This allows dynamic input bindings such as input events in blueprints to work correctly
Note: Ensure you call UnregisterObjectForInput when you are finished with the object
otherwise input events will still fire until GC actually destroys the object

@param Object The object to register
```

<a id="sym-360422"></a>

## AXRCreativeAvatar::UnregisterObjectForInput

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 83 · prototype

```
void AXRCreativeAvatar::UnregisterObjectForInput(UObject * Object)
```

[Разбор связанной реализации](symbols-0361.md#sym-360366)

Комментарий исходника

```
Unregisters the given object with the Avatar's Input Component

@param Object The object to unregister
```

<a id="sym-360423"></a>

## AXRCreativeAvatar::AddInputMappingContext

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 87 · prototype

```
void AXRCreativeAvatar::AddInputMappingContext(UInputMappingContext * Context,int32 Priority,const FModifyContextOptions Options)
```

[Разбор связанной реализации](symbols-0361.md#sym-360367)

Комментарий исходника

```
Adds an explicitly provided Input Mapping Context to the input system
```

<a id="sym-360424"></a>

## AXRCreativeAvatar::RemoveInputMappingContext

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 91 · prototype

```
void AXRCreativeAvatar::RemoveInputMappingContext(UInputMappingContext * Context,const FModifyContextOptions Options)
```

[Разбор связанной реализации](symbols-0361.md#sym-360368)

Комментарий исходника

```
Removes an explicitly provided Input Mapping Context to the input system
```

<a id="sym-360425"></a>

## AXRCreativeAvatar::ClearAllInputMappings

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 94 · prototype

```
void AXRCreativeAvatar::ClearAllInputMappings()
```

[Разбор связанной реализации](symbols-0361.md#sym-360369)

<a id="sym-360426"></a>

## AXRCreativeAvatar::BP_OnVRInitialize

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 100 · prototype

```
void AXRCreativeAvatar::BP_OnVRInitialize()
```

Явное объявление · строки 100–100

```
100 Объявляет событие AXRCreativeAvatar::BP_OnVRInitialize для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-360427"></a>

## AXRCreativeAvatar::PlayHapticEffect

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 109 · prototype

```
void AXRCreativeAvatar::PlayHapticEffect(UHapticFeedbackEffect_Base * HapticEffect,const int ControllerID,const EControllerHand Hand,float Scale,bool bLoop)
```

[Разбор связанной реализации](symbols-0361.md#sym-360370)

Комментарий исходника

```
Play haptic feedback asset on a given hand - only left and right supported
@param HapticEffect			The haptic effect to play
@param Hand					Which hand to play the haptic effect on
@param ControllerID			ID of PlayerController if in PIE or runtime (not required in-editor)
@param Scale					Scale between 0.0 and 1.0 on the intensity of playback
```

<a id="sym-360428"></a>

## AXRCreativeAvatar::StopHapticEffect

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 116 · prototype

```
void AXRCreativeAvatar::StopHapticEffect(EControllerHand Hand,const int ControllerID)
```

[Разбор связанной реализации](symbols-0361.md#sym-360371)

Комментарий исходника

```
Instantly stop a haptic feedback for a given hand - only left and right supported
@param Hand					Which hand to stop the haptic effect on
@param ControllerID			ID of PlayerController if in PIE or runtime (not required in-editor)
```

<a id="sym-360429"></a>

## AXRCreativeAvatar::SpawnTransientActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 121 · function

```
AActor * AXRCreativeAvatar::SpawnTransientActor(TSubclassOf<AActor> ActorClass,const FString & ActorName)
```

AST · строки 121–124

```
123 Возвращает InternalSpawnTransientActor(ActorClass, ActorName, TOptional<TFunctionRef<void (AActor*)>>())
```

<a id="sym-360430"></a>

## AXRCreativeAvatar::SpawnTransientActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 126 · function

```
AActor * AXRCreativeAvatar::SpawnTransientActor(TSubclassOf<AActor> ActorClass,const FString & ActorName,TFunctionRef<void (AActor *)> DeferredConstructionCallback)
```

Возвращает результат InternalSpawnTransientActor с аргументами ActorClass, ActorName, DeferredConstructionCallback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает InternalSpawnTransientActor(ActorClass, ActorName, DeferredConstructionCallback)
```

<a id="sym-360431"></a>

## AXRCreativeAvatar::OpenLevelSequence

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 133 · prototype

```
ALevelSequenceActor * AXRCreativeAvatar::OpenLevelSequence(ULevelSequence * LevelSequence)
```

[Разбор связанной реализации](symbols-0361.md#sym-360377)

<a id="sym-360432"></a>

## AXRCreativeAvatar::GetEnhancedInputSubsystemInterface

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 140 · prototype

```
IEnhancedInputSubsystemInterface * AXRCreativeAvatar::GetEnhancedInputSubsystemInterface() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360373)

Комментарий исходника

```
Gets the input interface for the currently active input method.
Will switch between editor and player based input as needed
```

<a id="sym-360433"></a>

## AXRCreativeAvatar::RegisterInputComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 143 · prototype

```
void AXRCreativeAvatar::RegisterInputComponent()
```

[Разбор связанной реализации](symbols-0361.md#sym-360374)

Комментарий исходника

```
Utility functions for registering and unregistering our input component with the correct input system
```

<a id="sym-360434"></a>

## AXRCreativeAvatar::UnregisterInputComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 144 · prototype

```
void AXRCreativeAvatar::UnregisterInputComponent()
```

[Разбор связанной реализации](symbols-0361.md#sym-360375)

<a id="sym-360435"></a>

## AXRCreativeAvatar::ProcessHaptics

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 148 · prototype

```
void AXRCreativeAvatar::ProcessHaptics(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0361.md#sym-360372)

<a id="sym-360436"></a>

## AXRCreativeAvatar::InternalSpawnTransientActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 155 · prototype

```
AActor * AXRCreativeAvatar::InternalSpawnTransientActor(TSubclassOf<AActor> ActorClass,const FString & ActorName,TOptional<TFunctionRef<void (AActor *)>> DeferredConstructionCallback)
```

[Разбор связанной реализации](symbols-0361.md#sym-360376)

Комментарий исходника

```
Includes special handling to not dirty editor worlds.
```

<a id="sym-360437"></a>

## AXRCreativeAvatar::MultiUserStartup

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 158 · prototype

```
void AXRCreativeAvatar::MultiUserStartup()
```

[Разбор связанной реализации](symbols-0361.md#sym-360379)

<a id="sym-360438"></a>

## AXRCreativeAvatar::MultiUserShutdown

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 159 · prototype

```
void AXRCreativeAvatar::MultiUserShutdown()
```

[Разбор связанной реализации](symbols-0361.md#sym-360380)

<a id="sym-360439"></a>

## AXRCreativeAvatar::HandleSessionStartup

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 161 · prototype

```
void AXRCreativeAvatar::HandleSessionStartup(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0361.md#sym-360381)

<a id="sym-360440"></a>

## AXRCreativeAvatar::HandleSessionShutdown

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeAvatar.h, строка 162 · prototype

```
void AXRCreativeAvatar::HandleSessionShutdown(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0361.md#sym-360382)

<a id="sym-360441"></a>

## AXRCreativeGameMode::GetToolset

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGameMode.h, строка 18 · prototype

```
UXRCreativeToolset * AXRCreativeGameMode::GetToolset() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360383)

<a id="sym-360442"></a>

## UXRCreativeGizmoBuilder::UXRCreativeGizmoBuilder

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 26 · prototype

```
UXRCreativeGizmoBuilder::UXRCreativeGizmoBuilder()
```

[Разбор связанной реализации](symbols-0361.md#sym-360211)

<a id="sym-360443"></a>

## UXRCreativeGizmoBuilder::BuildGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 28 · prototype

```
UInteractiveGizmo * UXRCreativeGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360212)

<a id="sym-360444"></a>

## UXRCreativeGizmo::Setup

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 39 · prototype

```
void UXRCreativeGizmo::Setup()
```

[Разбор связанной реализации](symbols-0361.md#sym-360213)

<a id="sym-360445"></a>

## UXRCreativeGizmo::Tick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 40 · prototype

```
void UXRCreativeGizmo::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0361.md#sym-360217)

<a id="sym-360446"></a>

## UXRCreativeGizmo::AddAxisTranslationGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 46 · prototype

```
UInteractiveGizmo * UXRCreativeGizmo::AddAxisTranslationGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

[Разбор связанной реализации](symbols-0361.md#sym-360218)

<a id="sym-360447"></a>

## UXRCreativeGizmo::AddPlaneTranslationGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 47 · prototype

```
UInteractiveGizmo * UXRCreativeGizmo::AddPlaneTranslationGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

[Разбор связанной реализации](symbols-0361.md#sym-360221)

<a id="sym-360448"></a>

## UXRCreativeGizmo::AddAxisRotationGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 48 · prototype

```
UInteractiveGizmo * UXRCreativeGizmo::AddAxisRotationGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

[Разбор связанной реализации](symbols-0361.md#sym-360224)

<a id="sym-360449"></a>

## UXRCreativeGizmo::AddAxisScaleGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 49 · prototype

```
UInteractiveGizmo * UXRCreativeGizmo::AddAxisScaleGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

[Разбор связанной реализации](symbols-0361.md#sym-360227)

<a id="sym-360450"></a>

## UXRCreativeGizmo::AddPlaneScaleGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 50 · prototype

```
UInteractiveGizmo * UXRCreativeGizmo::AddPlaneScaleGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

[Разбор связанной реализации](symbols-0361.md#sym-360230)

<a id="sym-360451"></a>

## UXRCreativeGizmo::AddUniformScaleGizmo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 51 · prototype

```
UInteractiveGizmo * UXRCreativeGizmo::AddUniformScaleGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

[Разбор связанной реализации](symbols-0361.md#sym-360233)

<a id="sym-360452"></a>

## AXRCreativeCombinedTransformGizmoActor::AXRCreativeCombinedTransformGizmoActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 67 · prototype

```
AXRCreativeCombinedTransformGizmoActor::AXRCreativeCombinedTransformGizmoActor()
```

[Разбор связанной реализации](symbols-0361.md#sym-360240)

<a id="sym-360453"></a>

## AXRCreativeCombinedTransformGizmoActor::SetEnabledElements

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 69 · prototype

```
void AXRCreativeCombinedTransformGizmoActor::SetEnabledElements(ETransformGizmoSubElements EnableElements)
```

[Разбор связанной реализации](symbols-0361.md#sym-360241)

<a id="sym-360454"></a>

## AXRCreativeCombinedTransformGizmoActor::GetOwnerAvatar

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 80 · function

```
AXRCreativeAvatar * AXRCreativeCombinedTransformGizmoActor::GetOwnerAvatar()
```

Возвращает результат OwnerAvatar.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает OwnerAvatar.Get()
```

<a id="sym-360455"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 177 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FXRCreativeGizmoStateChanged,UXRCreativeGizmoMeshComponent *,Component,bool,bNewState)
```

Явное объявление · строки 177–177

```
Объявляет многоадресный делегат. Аргументы объявления — (FXRCreativeGizmoStateChanged,UXRCreativeGizmoMeshComponent *,Component,bool,bNewState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-360456"></a>

## UXRCreativeGizmoMeshComponent::Initialize

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 186 · prototype

```
void UXRCreativeGizmoMeshComponent::Initialize()
```

[Разбор связанной реализации](symbols-0361.md#sym-360236)

<a id="sym-360457"></a>

## UXRCreativeGizmoMeshComponent::UpdateHoverState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 187 · prototype

```
void UXRCreativeGizmoMeshComponent::UpdateHoverState(bool bInHovering)
```

[Разбор связанной реализации](symbols-0361.md#sym-360237)

<a id="sym-360458"></a>

## UXRCreativeGizmoMeshComponent::UpdateInteractingState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 188 · prototype

```
void UXRCreativeGizmoMeshComponent::UpdateInteractingState(bool bInInteracting)
```

[Разбор связанной реализации](symbols-0361.md#sym-360238)

<a id="sym-360459"></a>

## UXRCreativeGizmoMeshComponent::CalcViewDependent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeGizmos.h, строка 196 · prototype

```
FTransform UXRCreativeGizmoMeshComponent::CalcViewDependent(const FViewCameraState & InView,EToolContextCoordinateSystem InCoords) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360239)

<a id="sym-360460"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 27 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(bool,FCanSelectActorPredicate,AActor *,SelectionCandidate)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanSelectActorPredicate,AActor *,SelectionCandidate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-360461"></a>

## UXRCreativeITFComponent::UXRCreativeITFComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 36 · prototype

```
UXRCreativeITFComponent::UXRCreativeITFComponent()
```

[Разбор связанной реализации](symbols-0361.md#sym-360268)

<a id="sym-360462"></a>

## UXRCreativeITFComponent::SetPointerComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 38 · prototype

```
void UXRCreativeITFComponent::SetPointerComponent(UXRCreativePointerComponent * InPointer)
```

[Разбор связанной реализации](symbols-0361.md#sym-360269)

<a id="sym-360463"></a>

## UXRCreativeITFComponent::InitializeComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 40 · prototype

```
void UXRCreativeITFComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0361.md#sym-360270)

<a id="sym-360464"></a>

## UXRCreativeITFComponent::UninitializeComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 41 · prototype

```
void UXRCreativeITFComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-0361.md#sym-360274)

<a id="sym-360465"></a>

## UXRCreativeITFComponent::TickComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 42 · prototype

```
void UXRCreativeITFComponent::TickComponent(float InDeltaTime,enum ELevelTick InTickType,FActorComponentTickFunction * InThisTickFunction)
```

[Разбор связанной реализации](symbols-0361.md#sym-360280)

<a id="sym-360466"></a>

## UXRCreativeITFComponent::IsInEditor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 44 · prototype

```
bool UXRCreativeITFComponent::IsInEditor() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360275)

<a id="sym-360467"></a>

## UXRCreativeITFComponent::CanUndo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 48 · prototype

```
bool UXRCreativeITFComponent::CanUndo() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360276)

<a id="sym-360468"></a>

## UXRCreativeITFComponent::CanRedo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 51 · prototype

```
bool UXRCreativeITFComponent::CanRedo() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360277)

<a id="sym-360469"></a>

## UXRCreativeITFComponent::Undo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 54 · prototype

```
void UXRCreativeITFComponent::Undo()
```

[Разбор связанной реализации](symbols-0361.md#sym-360278)

<a id="sym-360470"></a>

## UXRCreativeITFComponent::Redo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 57 · prototype

```
void UXRCreativeITFComponent::Redo()
```

[Разбор связанной реализации](symbols-0361.md#sym-360279)

<a id="sym-360471"></a>

## UXRCreativeITFComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 59 · prototype

```
UXRCreativeITFComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnUndoRedo)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUndoRedo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-360472"></a>

## UXRCreativeITFComponent::LeftMousePressed

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 69 · prototype

```
void UXRCreativeITFComponent::LeftMousePressed()
```

[Разбор связанной реализации](symbols-0361.md#sym-360285)

<a id="sym-360473"></a>

## UXRCreativeITFComponent::LeftMouseReleased

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 72 · prototype

```
void UXRCreativeITFComponent::LeftMouseReleased()
```

[Разбор связанной реализации](symbols-0361.md#sym-360286)

<a id="sym-360474"></a>

## UXRCreativeITFComponent::GetSelectionSet

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 76 · prototype

```
UTypedElementSelectionSet * UXRCreativeITFComponent::GetSelectionSet() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360287)

<a id="sym-360475"></a>

## UXRCreativeITFComponent::HaveActiveTool

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 80 · prototype

```
bool UXRCreativeITFComponent::HaveActiveTool()
```

[Разбор связанной реализации](symbols-0361.md#sym-360288)

<a id="sym-360476"></a>

## UXRCreativeITFComponent::GetCurrentCoordinateSystem

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 84 · function

```
EToolContextCoordinateSystem UXRCreativeITFComponent::GetCurrentCoordinateSystem() const
```

AST · строки 84–84

```
84 Возвращает CurrentCoordinateSystem
```

<a id="sym-360477"></a>

## UXRCreativeITFComponent::SetCurrentCoordinateSystem

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 87 · prototype

```
void UXRCreativeITFComponent::SetCurrentCoordinateSystem(EToolContextCoordinateSystem CoordSystem)
```

[Разбор связанной реализации](symbols-0361.md#sym-360289)

<a id="sym-360478"></a>

## UXRCreativeITFComponent::GetCurrentTransformGizmoMode

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 91 · function

```
EToolContextTransformGizmoMode UXRCreativeITFComponent::GetCurrentTransformGizmoMode() const
```

AST · строки 91–91

```
91 Возвращает CurrentTransformGizmoMode
```

<a id="sym-360479"></a>

## UXRCreativeITFComponent::SetCurrentTransformGizmoMode

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 94 · prototype

```
void UXRCreativeITFComponent::SetCurrentTransformGizmoMode(EToolContextTransformGizmoMode GizmoMode)
```

[Разбор связанной реализации](symbols-0361.md#sym-360290)

<a id="sym-360480"></a>

## UXRCreativeITFComponent::RecreateActorPhysicsState

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 97 · prototype

```
void UXRCreativeITFComponent::RecreateActorPhysicsState(AActor * Actor)
```

[Разбор связанной реализации](symbols-0361.md#sym-360291)

<a id="sym-360481"></a>

## UXRCreativeITFComponent::GetGizmoActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 103 · function

```
AXRCreativeCombinedTransformGizmoActor * UXRCreativeITFComponent::GetGizmoActor() const
```

Возвращает результат GizmoActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает GizmoActor.Get()
```

<a id="sym-360482"></a>

## UXRCreativeITFComponent::GetCombinedGizmoActorClass

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 105 · function

```
TSubclassOf<AXRCreativeCombinedTransformGizmoActor> UXRCreativeITFComponent::GetCombinedGizmoActorClass() const
```

AST · строки 105–105

```
105 Возвращает CombinedGizmoActorClass
```

<a id="sym-360483"></a>

## UXRCreativeITFComponent::ToolsTick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 142 · prototype

```
void UXRCreativeITFComponent::ToolsTick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0361.md#sym-360281)

<a id="sym-360484"></a>

## UXRCreativeITFComponent::EditorToolsTick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 145 · prototype

```
void UXRCreativeITFComponent::EditorToolsTick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0361.md#sym-360282)

<a id="sym-360485"></a>

## UXRCreativeITFComponent::HandleTransactorUndo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 147 · prototype

```
void UXRCreativeITFComponent::HandleTransactorUndo(const FTransactionContext & TransactionContext,bool Succeeded)
```

[Разбор связанной реализации](symbols-0361.md#sym-360283)

<a id="sym-360486"></a>

## UXRCreativeITFComponent::HandleTransactorRedo

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeITFComponent.h, строка 148 · prototype

```
void UXRCreativeITFComponent::HandleTransactorRedo(const FTransactionContext & TransactionContext,bool Succeeded)
```

[Разбор связанной реализации](symbols-0361.md#sym-360284)

<a id="sym-360487"></a>

## UXRCreativePointerComponent::UXRCreativePointerComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativePointerComponent.h, строка 23 · prototype

```
UXRCreativePointerComponent::UXRCreativePointerComponent()
```

[Разбор связанной реализации](symbols-0361.md#sym-360385)

<a id="sym-360488"></a>

## UXRCreativePointerComponent::InitializeComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativePointerComponent.h, строка 25 · prototype

```
void UXRCreativePointerComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0361.md#sym-360386)

<a id="sym-360489"></a>

## UXRCreativePointerComponent::UninitializeComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativePointerComponent.h, строка 26 · prototype

```
void UXRCreativePointerComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-0361.md#sym-360387)

<a id="sym-360490"></a>

## UXRCreativePointerComponent::TickComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativePointerComponent.h, строка 27 · prototype

```
void UXRCreativePointerComponent::TickComponent(float InDeltaTime,enum ELevelTick InTickType,FActorComponentTickFunction * InThisTickFunction)
```

[Разбор связанной реализации](symbols-0361.md#sym-360389)

<a id="sym-360491"></a>

## UXRCreativePointerComponent::GetRawTraceEnd

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativePointerComponent.h, строка 34 · prototype

```
FVector UXRCreativePointerComponent::GetRawTraceEnd(const bool bScaledByImpact=true) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360390)

Комментарий исходника

```
If bScaledByImpact is false, this returns the raw input to the smoothing filter, `TraceMaxLength` units away in the +X direction.
If bScaledByImpact is true, the magnitude is shortened to the length of the blocking hit (if any).
```

<a id="sym-360492"></a>

## UXRCreativePointerComponent::GetFilteredTraceEnd

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativePointerComponent.h, строка 41 · prototype

```
FVector UXRCreativePointerComponent::GetFilteredTraceEnd(const bool bScaledByImpact=true) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360391)

Комментарий исходника

```
If bScaledByImpact is false, this is the smoothed filter output, roughly `TraceMaxLength` units away, roughly in the +X direction.
If bScaledByImpact is true, the magnitude is shortened to match the length of a blocking hit (if any).
```

<a id="sym-360493"></a>

## UXRCreativePointerComponent::GetHitResult

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativePointerComponent.h, строка 44 · function

```
const FHitResult & UXRCreativePointerComponent::GetHitResult() const
```

Границы Ctags · строки 44–44

```
44 Возвращает HitResult
```

<a id="sym-360494"></a>

## UXRCreativePointerComponent::IsEnabled

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativePointerComponent.h, строка 47 · function

```
bool UXRCreativePointerComponent::IsEnabled() const
```

AST · строки 47–47

```
47 Возвращает bEnabled
```

<a id="sym-360495"></a>

## UXRCreativePointerComponent::SetEnabled

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativePointerComponent.h, строка 50 · function

```
void UXRCreativePointerComponent::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в bEnabled значение bInEnabled
```

<a id="sym-360496"></a>

## UXRCreativePointerComponent::GetQueryParams

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativePointerComponent.h, строка 52 · prototype

```
FCollisionQueryParams UXRCreativePointerComponent::GetQueryParams() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360388)

<a id="sym-360497"></a>

## UXRCreativeSettings::GetCategoryName

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeSettings.h, строка 27 · prototype

```
FName UXRCreativeSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360392)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-360498"></a>

## UXRCreativeSettings::GetXRCreativeSettings

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeSettings.h, строка 31 · prototype

```
UXRCreativeSettings * UXRCreativeSettings::GetXRCreativeSettings()
```

[Разбор связанной реализации](symbols-0361.md#sym-360393)

<a id="sym-360499"></a>

## UXRCreativeEditorSettings::GetCategoryName

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeSettings.h, строка 46 · prototype

```
FName UXRCreativeEditorSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360394)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-360500"></a>

## UXRCreativeEditorSettings::GetXRCreativeEditorSettings

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeSettings.h, строка 50 · prototype

```
UXRCreativeEditorSettings * UXRCreativeEditorSettings::GetXRCreativeEditorSettings()
```

[Разбор связанной реализации](symbols-0361.md#sym-360395)

<a id="sym-360501"></a>

## UXRCreativeSubsystem::Initialize

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeSubsystem.h, строка 18 · prototype

```
void UXRCreativeSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0361.md#sym-360396)

<a id="sym-360502"></a>

## UXRCreativeSubsystem::GetViewModelCollection

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeSubsystem.h, строка 21 · function

```
UMVVMViewModelCollectionObject * UXRCreativeSubsystem::GetViewModelCollection() const
```

AST · строки 21–24

```
23 Возвращает ViewModelCollection
```

<a id="sym-360503"></a>

## UXRCreativeSubsystem::EnterVRMode

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeSubsystem.h, строка 29 · prototype

```
bool UXRCreativeSubsystem::EnterVRMode()
```

[Разбор связанной реализации](symbols-0361.md#sym-360397)

Комментарий исходника

```
Enter VR Mode
```

<a id="sym-360504"></a>

## UXRCreativeSubsystem::ExitVRMode

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeSubsystem.h, строка 33 · prototype

```
void UXRCreativeSubsystem::ExitVRMode()
```

[Разбор связанной реализации](symbols-0361.md#sym-360398)

Комментарий исходника

```
Exit VR Mode
```

<a id="sym-360505"></a>

## AXRCreativeTeleporter::AXRCreativeTeleporter

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeTeleporter.h, строка 19 · prototype

```
AXRCreativeTeleporter::AXRCreativeTeleporter(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0361.md#sym-360399)

Комментарий исходника

```
Sets default values for this actor's properties
```

<a id="sym-360506"></a>

## AXRCreativeTeleporter::HasLocalNetOwner

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeTeleporter.h, строка 21 · function

```
bool AXRCreativeTeleporter::HasLocalNetOwner() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–25

```
24 Возвращает true
```

<a id="sym-360507"></a>

## AXRCreativeTeleporter::Tick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeTeleporter.h, строка 28 · prototype

```
void AXRCreativeTeleporter::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0361.md#sym-360401)

Комментарий исходника

```
Called every frame
```

<a id="sym-360508"></a>

## AXRCreativeTeleporter::BeginPlay

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeTeleporter.h, строка 32 · prototype

```
void AXRCreativeTeleporter::BeginPlay()
```

[Разбор связанной реализации](symbols-0361.md#sym-360400)

Комментарий исходника

```
Called when the game starts or when spawned
```

<a id="sym-360509"></a>

## AXRCreativeToolActor::AXRCreativeToolActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolActor.h, строка 18 · prototype

```
AXRCreativeToolActor::AXRCreativeToolActor()
```

[Разбор связанной реализации](symbols-0361.md#sym-360402)

Комментарий исходника

```
Sets default values for this actor's properties
```

<a id="sym-360510"></a>

## AXRCreativeToolActor::BeginPlay

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolActor.h, строка 25 · prototype

```
void AXRCreativeToolActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0361.md#sym-360403)

Комментарий исходника

```
Called when the game starts or when spawned
```

<a id="sym-360511"></a>

## AXRCreativeToolActor::Tick

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolActor.h, строка 29 · prototype

```
void AXRCreativeToolActor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0361.md#sym-360404)

Комментарий исходника

```
Called every frame
```

<a id="sym-360512"></a>

## AXRCreativeToolActor::InitializeTool

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolActor.h, строка 34 · prototype

```
void AXRCreativeToolActor::InitializeTool()
```

Явное объявление · строки 34–34

```
34 Объявляет событие AXRCreativeToolActor::InitializeTool для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-360513"></a>

## AXRCreativeToolActor::TickTool

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolActor.h, строка 37 · prototype

```
void AXRCreativeToolActor::TickTool(float DeltaSeconds)
```

Явное объявление · строки 37–37

```
37 Объявляет событие AXRCreativeToolActor::TickTool для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-360514"></a>

## AXRCreativeToolActor::ShutDownTool

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolActor.h, строка 40 · prototype

```
bool AXRCreativeToolActor::ShutDownTool()
```

Явное объявление · строки 40–40

```
40 Объявляет событие AXRCreativeToolActor::ShutDownTool для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-360515"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolset.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogXRCreativeToolset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-360516"></a>

## UXRCreativePalette::SetOwner

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolset.h, строка 32 · function

```
void UXRCreativePalette::SetOwner(class AXRCreativeAvatar * InOwner)
```

Выполняет присваивание Owner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в Owner значение InOwner
```

<a id="sym-360517"></a>

## UXRCreativeTool::GetToolName

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolset.h, строка 53 · prototype

```
FName UXRCreativeTool::GetToolName() const
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-360518"></a>

## UXRCreativeTool::GetDisplayName

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolset.h, строка 56 · prototype

```
FText UXRCreativeTool::GetDisplayName() const
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-360519"></a>

## UXRCreativeTool::GetPaletteTabClass

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolset.h, строка 59 · prototype

```
TSubclassOf<class UXRCreativePaletteToolTab> UXRCreativeTool::GetPaletteTabClass() const
```

Явное объявление · строки 59–59

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-360520"></a>

## UXRCreativeBlueprintableTool::GetToolName

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolset.h, строка 71 · function

```
FName UXRCreativeBlueprintableTool::GetToolName() const
```

AST · строки 71–71

```
71 Возвращает ToolName
```

<a id="sym-360521"></a>

## UXRCreativeBlueprintableTool::GetDisplayName

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolset.h, строка 72 · function

```
FText UXRCreativeBlueprintableTool::GetDisplayName() const
```

AST · строки 72–72

```
72 Возвращает DisplayName
```

<a id="sym-360522"></a>

## UXRCreativeBlueprintableTool::GetPaletteTabClass

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolset.h, строка 73 · function

```
TSubclassOf<UXRCreativePaletteToolTab> UXRCreativeBlueprintableTool::GetPaletteTabClass() const
```

AST · строки 73–73

```
73 Возвращает PaletteTabClass
```

<a id="sym-360523"></a>

## UXRCreativeBlueprintableTool::GetToolInputMappingContext

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolset.h, строка 76 · prototype

```
UInputMappingContext * UXRCreativeBlueprintableTool::GetToolInputMappingContext()
```

[Разбор связанной реализации](symbols-0361.md#sym-360406)

<a id="sym-360524"></a>

## UXRCreativeToolset::GetEnableUIMenuActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolset.h, строка 164 · function

```
bool UXRCreativeToolset::GetEnableUIMenuActor() const
```

AST · строки 164–164

```
164 Возвращает bEnableUIMenuActor
```

<a id="sym-360525"></a>

## UXRCreativeToolset::GetUIMenuActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreative/Public/XRCreativeToolset.h, строка 171 · function

```
TSubclassOf<AActor> UXRCreativeToolset::GetUIMenuActor() const
```

AST · строки 171–171

```
171 Возвращает UIMenuActor
```

<a id="sym-360526"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeEditorModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogXRCreativeEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-360527"></a>

## FXRCreativeEditorModule::StartupModule

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeEditorModule.cpp, строка 13 · function

```
void FXRCreativeEditorModule::StartupModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-360528"></a>

## FXRCreativeEditorModule::ShutdownModule

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeEditorModule.cpp, строка 17 · function

```
void FXRCreativeEditorModule::ShutdownModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-360529"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeEditorModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FXRCreativeEditorModule,XRCreativeEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-360530"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeEditorModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogXRCreativeEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-360531"></a>

## AXRCreativeEditorUtilityToolActor::AXRCreativeEditorUtilityToolActor

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeEditorUtilityToolActor.cpp, строка 11 · function

```
AXRCreativeEditorUtilityToolActor::AXRCreativeEditorUtilityToolActor(const FObjectInitializer & ObjectInitializer)
```

Выполняет присваивание PrimaryActorTick.bCanEverTick из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–15

```
14 Записывает в PrimaryActorTick.bCanEverTick значение true
```

<a id="sym-360532"></a>

## AXRCreativeEditorUtilityToolActor::OnConstruction

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeEditorUtilityToolActor.cpp, строка 17 · function

```
void AXRCreativeEditorUtilityToolActor::OnConstruction(const FTransform & Transform)
```

AST · строки 17–22

```
19 Вызывает Super::OnConstruction(Transform)
21 Вызывает CreateEditorInput()
```

<a id="sym-360533"></a>

## AXRCreativeEditorUtilityToolActor::CreateEditorInput

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeEditorUtilityToolActor.cpp, строка 24 · function

```
void AXRCreativeEditorUtilityToolActor::CreateEditorInput()
```

AST · строки 24–31

```
26 Если (bReceivesEditorInput && !HasAnyFlags(RF_ClassDefaultObject) && !EditorOnlyInputComponent)
28   Записывает в EditorOnlyInputComponent значение NewObject<UInputComponent>(this, UInputSettings::GetDefaultInputComponentClass(), TEXT("EdUtilActor_InputComponent0"), RF_Transient)
29   Вызывает UInputDelegateBinding::BindInputDelegatesWithSubojects(this, EditorOnlyInputComponent)
```

<a id="sym-360534"></a>

## AXRCreativeEditorUtilityToolActor::RemoveEditorInput

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeEditorUtilityToolActor.cpp, строка 33 · function

```
void AXRCreativeEditorUtilityToolActor::RemoveEditorInput()
```

AST · строки 33–42

```
35 Вызывает ensure(!bReceivesEditorInput)
37 Если (EditorOnlyInputComponent)
39   Вызывает EditorOnlyInputComponent->DestroyComponent()
41 Записывает в EditorOnlyInputComponent значение nullptr
```

<a id="sym-360535"></a>

## AXRCreativeEditorUtilityToolActor::PostEditChangeProperty

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeEditorUtilityToolActor.cpp, строка 45 · function

```
void AXRCreativeEditorUtilityToolActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 45–54

```
47 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
49 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
50 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AXRCreativeEditorUtilityToolActor, bReceivesEditorInput))
52   Вызывает SetReceivesEditorInput(bReceivesEditorInput)
```

<a id="sym-360536"></a>

## AXRCreativeEditorUtilityToolActor::SetReceivesEditorInput

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeEditorUtilityToolActor.cpp, строка 58 · function

```
void AXRCreativeEditorUtilityToolActor::SetReceivesEditorInput(bool bInValue)
```

AST · строки 58–69

```
60 Записывает в bReceivesEditorInput значение bInValue
61 Если (bReceivesEditorInput)
63   Вызывает CreateEditorInput()
65 Иначе
67   Вызывает RemoveEditorInput()
```

<a id="sym-360537"></a>

## UXRCreativeVREditorMode::UXRCreativeVREditorMode

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 24 · function

```
UXRCreativeVREditorMode::UXRCreativeVREditorMode()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-360538"></a>

## UXRCreativeVREditorMode::Enter

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 29 · function

```
void UXRCreativeVREditorMode::Enter()
```

AST · строки 29–51

```
31 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
33 Записывает в bWantsToExitMode значение false
34 Записывает в bFirstTick значение true
36 Если (!ValidateSettings())
38   Вызывает IVREditorModule::Get().EnableVREditor(false)
39   Завершает вызов без значения
42 Объявляет — UXRCreativeToolset* Toolset = ToolsetClass.LoadSynchronous();
43 Записывает в Avatar значение Cast<AXRCreativeAvatar>(SpawnTransientSceneActor(Toolset->Avatar, "XRCreativeAvatar"))
44 Вызывает Avatar->RegisterObjectForInput(this)
45 Вызывает Avatar->ConfigureToolset(Toolset)
47 Вызывает Super::Enter()
49 Вызывает BP_OnEnter()
50 Вызывает Avatar->BP_OnVRInitialize()
```

<a id="sym-360539"></a>

## UXRCreativeVREditorMode::Exit

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 54 · function

```
void UXRCreativeVREditorMode::Exit(bool bInShouldDisableStereo)
```

AST · строки 54–78

```
56 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
58 Вызывает BP_OnExit()
60 Если (bActuallyUsingVR && Avatar)
63   Объявляет — FTransform HeadTransform = Avatar->GetHeadTransform();
64   Объявляет — FRotator HeadRotator = HeadTransform.Rotator();
65   Записывает в HeadRotator.Roll значение 0.0
66   Вызывает HeadTransform.SetRotation(HeadRotator.Quaternion())
67   Вызывает SetRoomTransform(HeadTransform)
70 Если (Avatar)
72   Вызывает Avatar->UnregisterObjectForInput(this)
73   Вызывает DestroyTransientActor(Avatar)
74   Записывает в Avatar значение nullptr
77 Вызывает Super::Exit(bInShouldDisableStereo)
```

<a id="sym-360540"></a>

## UXRCreativeVREditorMode::Tick

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 81 · function

```
void UXRCreativeVREditorMode::Tick(float InDeltaSeconds)
```

AST · строки 81–100

```
83 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
85 Вызывает Super::Tick(InDeltaSeconds)
87 Вызывает Avatar->Tick(InDeltaSeconds)
90 Если (UNLIKELY(bFirstTick))
92   Вызывает SetHeadTransform(GetRoomTransform())
93   Вызывает Avatar->SetActorTransform(GetRoomTransform())
94   Записывает в bFirstTick значение false
97 Вызывает SetRoomTransform(Avatar->GetActorTransform())
99 Вызывает BP_Tick(InDeltaSeconds)
```

<a id="sym-360541"></a>

## UXRCreativeVREditorMode::InputKey

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 103 · function

```
bool UXRCreativeVREditorMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 103–135

```
105 Если (InEvent == IE_Pressed)
107   Объявляет — const FModifierKeysState Modifiers = FSlateApplication::Get().GetModifierKeys();
108   Объявляет — auto ChordMatched = [InKey, Modifiers](const FInputChord& Chord) -> bool { if (!Chord.IsValidChord()) { return false; } return Chord.Key == InKey && Chord.bAlt == Modifiers.IsAltDown() && Chord.bCmd == Modifiers.IsCommandDown() && Chord.bCtrl == Modifiers.IsControlDown() && Chord.bShift == Modifiers.IsShiftDown(); };
122   Объявляет — const FLevelEditorCommands& LevelEditorCommands = FLevelEditorCommands::Get();
123   Если (FUICommandInfo* ToggleVrCommand = LevelEditorCommands.ToggleVR.Get())
125     Если (ChordMatched(ToggleVrCommand->GetActiveChord(EMultipleKeyBindingIndex::Primary).Get()) || ChordMatched(ToggleVrCommand->GetActiveChord(EMultipleKeyBindingIndex::Secondary).Get()))
128       Записывает в bWantsToExitMode значение true
129       Возвращает true
134 Возвращает Super::InputKey(InViewportClient, InViewport, InKey, InEvent)
```

<a id="sym-360542"></a>

## UXRCreativeVREditorMode::InputKey::__anon4349f8ec0102

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 109 · function

```
bool UXRCreativeVREditorMode::InputKey::__anon4349f8ec0102(const FInputChord& Chord)
```

Лямбда AST · строки 109–120

```
108 Захват лямбды — [InKey, Modifiers]
110 Если (!Chord.IsValidChord())
112   Возвращает false
115 Возвращает Chord.Key == InKey && Chord.bAlt == Modifiers.IsAltDown() && Chord.bCmd == Modifiers.IsCommandDown() && Chord.bCtrl == Modifiers.IsControlDown() && Chord.bShift == Modifiers.IsShiftDown()
```

<a id="sym-360543"></a>

## UXRCreativeVREditorMode::GetRoomTransform

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 138 · function

```
FTransform UXRCreativeVREditorMode::GetRoomTransform() const
```

AST · строки 138–150

```
140 Если (TSharedPtr<const SLevelViewport> Viewport = GetVrLevelViewport())
142   Объявляет — const FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
143   Возвращает FTransform( ViewportClient.GetViewRotation().Quaternion(), ViewportClient.GetViewLocation(), FVector(1.0f))
149 Возвращает FTransform()
```

<a id="sym-360544"></a>

## UXRCreativeVREditorMode::GetHeadTransform

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 153 · function

```
FTransform UXRCreativeVREditorMode::GetHeadTransform() const
```

AST · строки 153–161

```
155 Если (Avatar)
157   Возвращает Avatar->GetHeadTransform()
160 Возвращает GetRoomTransform()
```

<a id="sym-360545"></a>

## UXRCreativeVREditorMode::GetLaserForHand

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 164 · function

```
bool UXRCreativeVREditorMode::GetLaserForHand(EControllerHand InHand,FVector & OutLaserStart,FVector & OutLaserEnd) const
```

AST · строки 164–172

```
166 Если (Avatar)
168   Возвращает Avatar->GetLaserForHand(InHand, OutLaserStart, OutLaserEnd)
171 Возвращает false
```

<a id="sym-360546"></a>

## UXRCreativeVREditorMode::SetRoomTransform

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 175 · function

```
void UXRCreativeVREditorMode::SetRoomTransform(const FTransform & RoomToWorld)
```

AST · строки 175–187

```
177 Если (TSharedPtr<SLevelViewport> Viewport = GetVrLevelViewport())
179   Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
180   Вызывает ViewportClient.SetViewLocation(RoomToWorld.GetLocation())
181   Вызывает ViewportClient.SetViewRotation(RoomToWorld.GetRotation().Rotator())
184   Объявляет — const bool bDollyCamera = false;
185   Вызывает ViewportClient.MoveViewportCamera(FVector::ZeroVector, FRotator::ZeroRotator, bDollyCamera)
```

<a id="sym-360547"></a>

## UXRCreativeVREditorMode::SetHeadTransform

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 190 · function

```
void UXRCreativeVREditorMode::SetHeadTransform(const FTransform & HeadToWorld)
```

AST · строки 190–211

```
192 Если (!Avatar)
194   Завершает вызов без значения
197 Объявляет — FRotator UseRotation(HeadToWorld.GetRotation().Rotator());
199 Объявляет — const FTransform HeadTransform = Avatar->GetHeadTransformRoomSpace() * GetRoomTransform();
200 Объявляет — float YawDifference = HeadTransform.GetRotation().Rotator().Yaw - UseRotation.Yaw;
201 Записывает в UseRotation.Yaw значение GetRoomTransform().GetRotation().Rotator().Yaw - YawDifference
202 Записывает в UseRotation.Pitch значение 0.0f
203 Записывает в UseRotation.Roll значение 0.0f
205 Объявляет — FVector Location = HeadToWorld.GetLocation();
206 Объявляет — FVector HMDLocationOffset = Avatar->GetHeadTransformRoomSpace().GetLocation();
207 Записывает в HMDLocationOffset значение UseRotation.RotateVector(HMDLocationOffset)
208 Обновляет Location операцией -= с HMDLocationOffset
210 Вызывает SetRoomTransform(FTransform(UseRotation.Quaternion(), Location))
```

<a id="sym-360548"></a>

## UXRCreativeVREditorMode::EnableStereo

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 216 · function

```
void UXRCreativeVREditorMode::EnableStereo()
```

AST · строки 216–256

```
218 Если (TSharedPtr<SLevelViewport> Viewport = GetVrLevelViewport(); ensure(Viewport))
220   Вызывает StereoViewportSetup(Viewport.ToSharedRef())
223 Объявляет — TSet<UInputMappingContext*> Contexts;
224 Перебор — for (const TObjectPtr<UXRCreativeTool>& Tool : Avatar->GetTools())
226   Если (UXRCreativeBlueprintableTool* BPTool = Cast<UXRCreativeBlueprintableTool>(Tool))
228     Если (UInputMappingContext* ToolIMC = BPTool->GetToolInputMappingContext())
230       Вызывает Contexts.Add(ToolIMC)
235 Если (const UXRCreativeToolset* Toolset = Avatar->GetToolset())
237   Если (Toolset->RightHandedInputMappingContext)
239     Вызывает Contexts.Add(Toolset->RightHandedInputMappingContext)
242   Если (Toolset->LeftHandedInputMappingContext)
244     Вызывает Contexts.Add(Toolset->LeftHandedInputMappingContext)
248 Если (Contexts.IsEmpty())
250   Вызывает UE_LOGF(LogXRCreativeEditor, Warning, "No UInputMappingContexts provided in the UXRCreativeToolset. Action bindings will not be visible to the OpenXR runtime.")
253 Вызывает Contexts.Empty()
255 Вызывает UOpenXRInputFunctionLibrary::BeginXRSession(Contexts)
```

<a id="sym-360549"></a>

## UXRCreativeVREditorMode::DisableStereo

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 261 · function

```
void UXRCreativeVREditorMode::DisableStereo()
```

AST · строки 261–269

```
263 Вызывает UOpenXRInputFunctionLibrary::EndXRSession()
265 Если (TSharedPtr<SLevelViewport> Viewport = GetVrLevelViewport())
267   Вызывает StereoViewportShutdown(Viewport.ToSharedRef())
```

<a id="sym-360550"></a>

## UXRCreativeVREditorMode::ValidateSettings

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 272 · function

```
bool UXRCreativeVREditorMode::ValidateSettings()
```

AST · строки 272–289

```
274 Объявляет — bool bSettingsValid = true;
276 Объявляет — UXRCreativeToolset* Toolset = ToolsetClass.LoadSynchronous();
277 Если (!Toolset)
279   Вызывает InvalidSettingNotification(FText::Format(LOCTEXT("InvalidToolsetClass", "Unable to load toolset class {0}."), FText::FromString(ToolsetClass.GetLongPackageName())))
280   Записывает в bSettingsValid значение false
282 Иначе
282   Если (!Toolset->Avatar)
284     Вызывает InvalidSettingNotification(FText::Format(LOCTEXT("InvalidToolsetAvatar", "Unable to load avatar class from toolset {0}."), FText::FromString(ToolsetClass.GetLongPackageName())))
285     Записывает в bSettingsValid значение false
288 Возвращает bSettingsValid
```

<a id="sym-360551"></a>

## UXRCreativeVREditorMode::InvalidSettingNotification

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.cpp, строка 292 · function

```
void UXRCreativeVREditorMode::InvalidSettingNotification(const FText & ErrorDetails)
```

AST · строки 292–305

```
294 Объявляет — FText NotificationHeading = LOCTEXT("InvalidSettingNotificationTitle", "Unable to initialize XR Creative mode");
296 Вызывает UE_LOGF(LogXRCreativeEditor, Error, "%ls: %ls", *NotificationHeading.ToString(), *ErrorDetails.ToString())
298 Объявляет — FNotificationInfo Info(NotificationHeading);
299 Записывает в Info.SubText значение ErrorDetails
300 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
301 Если (Notification)
303   Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-360552"></a>

## UXRCreativeVREditorMode::UXRCreativeVREditorMode

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 26 · prototype

```
UXRCreativeVREditorMode::UXRCreativeVREditorMode()
```

[Разбор связанной реализации](symbols-0361.md#sym-360537)

<a id="sym-360553"></a>

## UXRCreativeVREditorMode::Enter

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 29 · prototype

```
void UXRCreativeVREditorMode::Enter()
```

[Разбор связанной реализации](symbols-0361.md#sym-360538)

Комментарий исходника

```
~ Begin UVREditorModeBase interface
```

<a id="sym-360554"></a>

## UXRCreativeVREditorMode::Exit

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 30 · prototype

```
void UXRCreativeVREditorMode::Exit(bool bInShouldDisableStereo)
```

[Разбор связанной реализации](symbols-0361.md#sym-360539)

<a id="sym-360555"></a>

## UXRCreativeVREditorMode::WantsToExitMode

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 31 · function

```
bool UXRCreativeVREditorMode::WantsToExitMode() const
```

AST · строки 31–31

```
31 Возвращает bWantsToExitMode
```

<a id="sym-360556"></a>

## UXRCreativeVREditorMode::GetRoomTransform

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 34 · prototype

```
FTransform UXRCreativeVREditorMode::GetRoomTransform() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360543)

<a id="sym-360557"></a>

## UXRCreativeVREditorMode::GetHeadTransform

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 37 · prototype

```
FTransform UXRCreativeVREditorMode::GetHeadTransform() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360544)

<a id="sym-360558"></a>

## UXRCreativeVREditorMode::GetLaserForHand

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 39 · prototype

```
bool UXRCreativeVREditorMode::GetLaserForHand(EControllerHand InHand,FVector & OutLaserStart,FVector & OutLaserEnd) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360545)

<a id="sym-360559"></a>

## UXRCreativeVREditorMode::Tick

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 43 · prototype

```
void UXRCreativeVREditorMode::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0361.md#sym-360540)

Комментарий исходника

```
~ Begin UEditorWorldExtension interface
```

<a id="sym-360560"></a>

## UXRCreativeVREditorMode::InputKey

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 44 · prototype

```
bool UXRCreativeVREditorMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

[Разбор связанной реализации](symbols-0361.md#sym-360541)

<a id="sym-360561"></a>

## UXRCreativeVREditorMode::BP_OnEnter

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 48 · prototype

```
void UXRCreativeVREditorMode::BP_OnEnter()
```

Явное объявление · строки 48–48

```
48 Объявляет событие UXRCreativeVREditorMode::BP_OnEnter для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-360562"></a>

## UXRCreativeVREditorMode::BP_OnExit

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 51 · prototype

```
void UXRCreativeVREditorMode::BP_OnExit()
```

Явное объявление · строки 51–51

```
51 Объявляет событие UXRCreativeVREditorMode::BP_OnExit для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-360563"></a>

## UXRCreativeVREditorMode::BP_Tick

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 54 · prototype

```
void UXRCreativeVREditorMode::BP_Tick(float DeltaSeconds)
```

Явное объявление · строки 54–54

```
54 Объявляет событие UXRCreativeVREditorMode::BP_Tick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-360564"></a>

## UXRCreativeVREditorMode::SetRoomTransform

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 57 · prototype

```
void UXRCreativeVREditorMode::SetRoomTransform(const FTransform & RoomToWorld)
```

[Разбор связанной реализации](symbols-0361.md#sym-360546)

<a id="sym-360565"></a>

## UXRCreativeVREditorMode::SetHeadTransform

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 60 · prototype

```
void UXRCreativeVREditorMode::SetHeadTransform(const FTransform & HeadToWorld)
```

[Разбор связанной реализации](symbols-0361.md#sym-360547)

<a id="sym-360566"></a>

## UXRCreativeVREditorMode::EnableStereo

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 64 · prototype

```
void UXRCreativeVREditorMode::EnableStereo()
```

[Разбор связанной реализации](symbols-0361.md#sym-360548)

Комментарий исходника

```
~ Begin UVREditorModeBase interface
```

<a id="sym-360567"></a>

## UXRCreativeVREditorMode::DisableStereo

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 65 · prototype

```
void UXRCreativeVREditorMode::DisableStereo()
```

[Разбор связанной реализации](symbols-0361.md#sym-360549)

<a id="sym-360568"></a>

## UXRCreativeVREditorMode::ValidateSettings

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 68 · prototype

```
bool UXRCreativeVREditorMode::ValidateSettings()
```

[Разбор связанной реализации](symbols-0361.md#sym-360550)

<a id="sym-360569"></a>

## UXRCreativeVREditorMode::InvalidSettingNotification

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Private/XRCreativeVREditorMode.h, строка 70 · prototype

```
void UXRCreativeVREditorMode::InvalidSettingNotification(const FText & ErrorDetails)
```

[Разбор связанной реализации](symbols-0361.md#sym-360551)

<a id="sym-360570"></a>

## AXRCreativeEditorUtilityToolActor::Run

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Public/XRCreativeEditorUtilityToolActor.h, строка 34 · prototype

```
void AXRCreativeEditorUtilityToolActor::Run()
```

Явное объявление · строки 34–34

```
34 Объявляет событие AXRCreativeEditorUtilityToolActor::Run для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-360571"></a>

## AXRCreativeEditorUtilityToolActor::OnConstruction

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Public/XRCreativeEditorUtilityToolActor.h, строка 36 · prototype

```
void AXRCreativeEditorUtilityToolActor::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0361.md#sym-360532)

<a id="sym-360572"></a>

## AXRCreativeEditorUtilityToolActor::PostEditChangeProperty

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Public/XRCreativeEditorUtilityToolActor.h, строка 38 · prototype

```
void AXRCreativeEditorUtilityToolActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0361.md#sym-360535)

<a id="sym-360573"></a>

## AXRCreativeEditorUtilityToolActor::GetInputComponent

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Public/XRCreativeEditorUtilityToolActor.h, строка 43 · function

```
UInputComponent * AXRCreativeEditorUtilityToolActor::GetInputComponent() const
```

Возвращает результат EditorOnlyInputComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает EditorOnlyInputComponent.Get()
```

<a id="sym-360574"></a>

## AXRCreativeEditorUtilityToolActor::SetReceivesEditorInput

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Public/XRCreativeEditorUtilityToolActor.h, строка 49 · prototype

```
void AXRCreativeEditorUtilityToolActor::SetReceivesEditorInput(bool bInValue)
```

[Разбор связанной реализации](symbols-0361.md#sym-360536)

<a id="sym-360575"></a>

## AXRCreativeEditorUtilityToolActor::GetReceivesEditorInput

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Public/XRCreativeEditorUtilityToolActor.h, строка 52 · function

```
bool AXRCreativeEditorUtilityToolActor::GetReceivesEditorInput() const
```

AST · строки 52–55

```
54 Возвращает bReceivesEditorInput
```

<a id="sym-360576"></a>

## AXRCreativeEditorUtilityToolActor::CreateEditorInput

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Public/XRCreativeEditorUtilityToolActor.h, строка 60 · prototype

```
void AXRCreativeEditorUtilityToolActor::CreateEditorInput()
```

[Разбор связанной реализации](symbols-0361.md#sym-360533)

Комментарий исходника

```
Creates the EditorOnlyInputComponent if it does not already exist and registers all subobject callbacks to it
```

<a id="sym-360577"></a>

## AXRCreativeEditorUtilityToolActor::RemoveEditorInput

Plugins/Experimental/XRCreativeFramework/Source/XRCreativeEditor/Public/XRCreativeEditorUtilityToolActor.h, строка 63 · prototype

```
void AXRCreativeEditorUtilityToolActor::RemoveEditorInput()
```

[Разбор связанной реализации](symbols-0361.md#sym-360534)

Комментарий исходника

```
Removes the EditorOnlyInputComponent from this utility actor
```

<a id="sym-360578"></a>

## FModuleMenuMapper::GENERATED_USTRUCT_BODY

Plugins/FX/Cascade/Source/Cascade/Classes/CascadeConfiguration.h, строка 20 · prototype

```
FModuleMenuMapper::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-360579"></a>

## UCascadeConfiguration::IsModuleTypeValid

Plugins/FX/Cascade/Source/Cascade/Classes/CascadeConfiguration.h, строка 51 · prototype

```
bool UCascadeConfiguration::IsModuleTypeValid(FName TypeDataName,FName ModuleName)
```

[Разбор связанной реализации](symbols-0361.md#sym-360785)

Комментарий исходника

```
Returns true if the given module class name is valid for the type data class name.
```

<a id="sym-360580"></a>

## UCascadeConfiguration::CacheModuleRejections

Plugins/FX/Cascade/Source/Cascade/Classes/CascadeConfiguration.h, строка 55 · prototype

```
void UCascadeConfiguration::CacheModuleRejections()
```

[Разбор связанной реализации](symbols-0361.md#sym-360786)

Комментарий исходника

```
Cache module rejections for fast runtime lookups.
```

<a id="sym-360581"></a>

## UCascadeParticleSystemComponent::TickComponent

Plugins/FX/Cascade/Source/Cascade/Classes/CascadeParticleSystemComponent.h, строка 23 · prototype

```
void UCascadeParticleSystemComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0361.md#sym-360780)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-360582"></a>

## UCascadeParticleSystemComponent::CascadeTickComponent

Plugins/FX/Cascade/Source/Cascade/Classes/CascadeParticleSystemComponent.h, строка 32 · prototype

```
void UCascadeParticleSystemComponent::CascadeTickComponent(float DeltaTime,enum ELevelTick TickType)
```

[Разбор связанной реализации](symbols-0361.md#sym-360781)

Комментарий исходника

```
Updates time dependent state for this component, called from within Cascade.
Requires component to be registered
@param DeltaTime - The time since the last tick.
@param TickType - The kind of tick this is
```

<a id="sym-360583"></a>

## UCascadeParticleSystemComponent::ParticleLineCheck

Plugins/FX/Cascade/Source/Cascade/Classes/CascadeParticleSystemComponent.h, строка 35 · prototype

```
bool UCascadeParticleSystemComponent::ParticleLineCheck(FHitResult & Hit,AActor * SourceActor,const FVector & End,const FVector & Start,const FVector & Extent,const FCollisionObjectQueryParams &)
```

[Разбор связанной реализации](symbols-0361.md#sym-360782)

Комментарий исходника

```
Collision Handling...
```

<a id="sym-360584"></a>

## UCascadeParticleSystemComponent::Editor_CanBeTickManaged

Plugins/FX/Cascade/Source/Cascade/Classes/CascadeParticleSystemComponent.h, строка 37 · function

```
bool UCascadeParticleSystemComponent::Editor_CanBeTickManaged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-360585"></a>

## UCascadeParticleSystemComponent::UpdateLODInformation

Plugins/FX/Cascade/Source/Cascade/Classes/CascadeParticleSystemComponent.h, строка 40 · prototype

```
void UCascadeParticleSystemComponent::UpdateLODInformation()
```

[Разбор связанной реализации](symbols-0361.md#sym-360783)

<a id="sym-360586"></a>

## UAssetDefinition_ParticleSystem::OpenAssets

Plugins/FX/Cascade/Source/Cascade/Private/AssetDefinition_ParticleSystem.cpp, строка 14 · function

```
EAssetCommandResult UAssetDefinition_ParticleSystem::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 14–29

```
16 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
18 Объявляет — const TArray<UObject*>& Objects = OpenArgs.LoadObjects<UObject>();
19 Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
21   Объявляет — UParticleSystem* ParticleSystem = Cast<UParticleSystem>(*ObjIt);
22   Если (ParticleSystem != nullptr)
24     Объявляет — ICascadeModule* CascadeModule = &FModuleManager::LoadModuleChecked<ICascadeModule>("Cascade");
25     Вызывает CascadeModule->CreateCascade(Mode, OpenArgs.ToolkitHost, ParticleSystem)
28 Возвращает EAssetCommandResult::Handled
```

<a id="sym-360587"></a>

## MenuExtension::ParticleSystem::ExecuteCopyParameters

Plugins/FX/Cascade/Source/Cascade/Private/AssetDefinition_ParticleSystem.cpp, строка 33 · function

```
void MenuExtension::ParticleSystem::ExecuteCopyParameters(const FToolMenuContext & InContext)
```

AST · строки 33–89

```
35 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
36 Если (CBContext == nullptr)
38   Завершает вызов без значения
41 Объявляет — const TArray<UParticleSystem*> Objects = CBContext->LoadSelectedObjects<UParticleSystem>();
43 Объявляет — FString ClipboardString = TEXT("");
44 Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
46   Если (UParticleSystem* Object = *ObjIt)
48     Объявляет — TArray<TArray<FString>> ParticleSysParamList;
49     Объявляет — TArray<TArray<FString>> ParticleParameterList;
50     Вызывает Object->GetParametersUtilized(ParticleSysParamList, ParticleParameterList)
52     Обновляет ClipboardString операцией += с FString::Printf(TEXT("ParticleSystem parameters for %s\n"), *(Object->GetPathName()))
53     Цикл — for (int32 EmitterIndex = 0; EmitterIndex < Object->Emitters.Num(); EmitterIndex++)
55       Обновляет ClipboardString операцией += с FString::Printf(TEXT("\tEmitter %2d - "), EmitterIndex)
56       Если (UParticleEmitter* Emitter = Object->Emitters[EmitterIndex])
58         Обновляет ClipboardString операцией += с FString::Printf(TEXT("%s\n"), *(Emitter->GetEmitterName().ToString()))
60       Иначе
62         Обновляет ClipboardString операцией += с FString(TEXT("* EMPTY *\n"))
65       Объявляет — TArray<FString>& ParticleSysParams = ParticleSysParamList[EmitterIndex];
66       Цикл — for (int32 PSPIndex = 0; PSPIndex < ParticleSysParams.Num(); PSPIndex++)
68         Если (PSPIndex == 0)
70           Обновляет ClipboardString операцией += с FString(TEXT("\t\tParticleSysParam List\n"))
72         Обновляет ClipboardString операцией += с FString::Printf(TEXT("\t\t\t%s"), *(ParticleSysParams[PSPIndex]))
75       Объявляет — TArray<FString>& ParticleParameters = ParticleParameterList[EmitterIndex];
76       Цикл — for (int32 PPIndex = 0; PPIndex < ParticleParameters.Num(); PPIndex++)
78         Если (PPIndex == 0)
80           Обновляет ClipboardString операцией += с FString(TEXT("\t\tParticleParameter List\n"))
82         Обновляет ClipboardString операцией += с FString::Printf(TEXT("\t\t\t%s"), *(ParticleParameters[PPIndex]))
88 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardString)
```

<a id="sym-360588"></a>

## MenuExtension::ParticleSystem::ConvertToSeeded

Plugins/FX/Cascade/Source/Cascade/Private/AssetDefinition_ParticleSystem.cpp, строка 91 · function

```
void MenuExtension::ParticleSystem::ConvertToSeeded(const FToolMenuContext & InContext)
```

AST · строки 91–121

```
93 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
94 Если (CBContext == nullptr)
96   Завершает вызов без значения
99 Объявляет — const TArray<UParticleSystem*> Objects = CBContext->LoadSelectedObjects<UParticleSystem>();
101 Объявляет — ICascadeModule* CascadeModule = &FModuleManager::LoadModuleChecked<ICascadeModule>("Cascade");
103 Если (Objects.Num() > 0)
105   Вызывает GWarn->BeginSlowTask( LOCTEXT("ParticleSystem_ConvertToSeeded_SlowTask", "Converting Particle Systems to Seeded"), true )
106   Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
108     Если (UParticleSystem* Object = *ObjIt)
110       Вызывает GWarn->StatusUpdate( ObjIt.GetIndex(), Objects.Num(), FText::Format( LOCTEXT("ParticleSystem_ConvertToSeeded_StatusUpdate", "Converting {0} to Seeded"), FText::FromString( Object->GetName() ) ) )
115       Вызывает CascadeModule->ConvertModulesToSeeded(Object)
116       Вызывает CascadeModule->RefreshCascade(Object)
119   Вызывает GWarn->EndSlowTask()
```

<a id="sym-360589"></a>

## MenuExtension::ParticleSystem::__anon9f59bd050102

Plugins/FX/Cascade/Source/Cascade/Private/AssetDefinition_ParticleSystem.cpp, строка 123 · function

```
MenuExtension::ParticleSystem::__anon9f59bd050102
```

Лямбда AST · строки 123–169

```
122 Захват лямбды — []
124 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); // Particle System Action Registration { UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UParticleSystem::StaticClass()); FToolMenuSection& ParticleSystemSection = Menu->FindOrAddSection("GetAssetActions"); ParticleSystemSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == UParticleSystem::StaticClass()->GetClassPathName()) { // Copy { const TAttribute<FText> Label = LOCTEXT("ParticleSystem_CopyParameters", "Copy Parameters"); const TAttribute<FText> ToolTip = LOCTEXT("ParticleSystem_CopyParametersTooltip", "Copies particle system parameters to the clipboard."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCopyParameters); InSection.AddMenuEntry("ParticleSystem_CopyParameters", Label, ToolTip, Icon, UIAction); } // Convert { const TAttribute<FText> Label = LOCTEXT("ParticleSystem_ConvertToSeeded", "Convert To Seeded"); const TAttribute<FText> ToolTip = LOCTEXT("ParticleSystem_ConvertToSeededToolTip", "Convert all modules in this particle system to random seeded modules."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Refresh"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ConvertToSeeded); InSection.AddMenuEntry("ParticleSystem_ConvertToSeeded", Label, ToolTip, Icon, UIAction); } } } } })); } }))
```

<a id="sym-360590"></a>

## MenuExtension::ParticleSystem::__anon9f59bd050102::__anon9f59bd050202

Plugins/FX/Cascade/Source/Cascade/Private/AssetDefinition_ParticleSystem.cpp, строка 125 · function

```
MenuExtension::ParticleSystem::__anon9f59bd050102::__anon9f59bd050202()
```

Лямбда AST · строки 125–168

```
124 Захват лямбды — []
126 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
130 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UParticleSystem::StaticClass());
132 Объявляет — FToolMenuSection& ParticleSystemSection = Menu->FindOrAddSection("GetAssetActions");
133 Вызывает ParticleSystemSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == UParticleSystem::StaticClass()->GetClassPathName()) { // Copy { const TAttribute<FText> Label = LOCTEXT("ParticleSystem_CopyParameters", "Copy Parameters"); const TAttribute<FText> ToolTip = LOCTEXT("ParticleSystem_CopyParametersTooltip", "Copies particle system parameters to the clipboard."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCopyParameters); InSection.AddMenuEntry("ParticleSystem_CopyParameters", Label, ToolTip, Icon, UIAction); } // Convert { const TAttribute<FText> Label = LOCTEXT("ParticleSystem_ConvertToSeeded", "Convert To Seeded"); const TAttribute<FText> ToolTip = LOCTEXT("ParticleSystem_ConvertToSeededToolTip", "Convert all modules in this particle system to random seeded modules."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Refresh"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ConvertToSeeded); InSection.AddMenuEntry("ParticleSystem_ConvertToSeeded", Label, ToolTip, Icon, UIAction); } } } } }))
```

<a id="sym-360591"></a>

## MenuExtension::ParticleSystem::__anon9f59bd050102::__anon9f59bd050202::__anon9f59bd050302

Plugins/FX/Cascade/Source/Cascade/Private/AssetDefinition_ParticleSystem.cpp, строка 134 · function

```
MenuExtension::ParticleSystem::__anon9f59bd050102::__anon9f59bd050202::__anon9f59bd050302(FToolMenuSection& InSection)
```

Лямбда AST · строки 134–166

```
133 Захват лямбды — []
135 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
137   Если (Context->SelectedAssets.Num() > 0)
139     Объявляет — const FAssetData& AssetData = Context->SelectedAssets[0];
140     Если (AssetData.AssetClassPath == UParticleSystem::StaticClass()->GetClassPathName())
144       Объявляет — const TAttribute<FText> Label = LOCTEXT("ParticleSystem_CopyParameters", "Copy Parameters");
145       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ParticleSystem_CopyParametersTooltip", "Copies particle system parameters to the clipboard.");
146       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy");
148       Объявляет — FToolUIAction UIAction;
149       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCopyParameters)
150       Вызывает InSection.AddMenuEntry("ParticleSystem_CopyParameters", Label, ToolTip, Icon, UIAction)
155       Объявляет — const TAttribute<FText> Label = LOCTEXT("ParticleSystem_ConvertToSeeded", "Convert To Seeded");
156       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ParticleSystem_ConvertToSeededToolTip", "Convert all modules in this particle system to random seeded modules.");
157       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Refresh");
159       Объявляет — FToolUIAction UIAction;
160       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ConvertToSeeded)
161       Вызывает InSection.AddMenuEntry("ParticleSystem_ConvertToSeeded", Label, ToolTip, Icon, UIAction)
```

<a id="sym-360592"></a>

## UAssetDefinition_ParticleSystem::GetAssetDisplayName

Plugins/FX/Cascade/Source/Cascade/Private/AssetDefinition_ParticleSystem.h, строка 14 · function

```
FText UAssetDefinition_ParticleSystem::GetAssetDisplayName() const
```

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_ParticleSystem", "Cascade Particle System (Deprecated)")
```

<a id="sym-360593"></a>

## UAssetDefinition_ParticleSystem::GetAssetColor

Plugins/FX/Cascade/Source/Cascade/Private/AssetDefinition_ParticleSystem.h, строка 15 · function

```
FLinearColor UAssetDefinition_ParticleSystem::GetAssetColor() const
```

Возвращает результат FColor с аргументами 255,255,255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(255,255,255)
```

<a id="sym-360594"></a>

## UAssetDefinition_ParticleSystem::GetAssetClass

Plugins/FX/Cascade/Source/Cascade/Private/AssetDefinition_ParticleSystem.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ParticleSystem::GetAssetClass() const
```

Возвращает результат UParticleSystem::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает UParticleSystem::StaticClass()
```

<a id="sym-360595"></a>

## UAssetDefinition_ParticleSystem::GetAssetCategories

Plugins/FX/Cascade/Source/Cascade/Private/AssetDefinition_ParticleSystem.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ParticleSystem::GetAssetCategories() const
```

AST · строки 17–21

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::FX, NSLOCTEXT("AssetDefinition", "AssetDefinition_ParticleSystemSubMenu", "Deprecated"), ECategoryMenuType::Section) };
20 Возвращает Categories
```

<a id="sym-360596"></a>

## UAssetDefinition_ParticleSystem::OpenAssets

Plugins/FX/Cascade/Source/Cascade/Private/AssetDefinition_ParticleSystem.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_ParticleSystem::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360586)

<a id="sym-360597"></a>

## DEFINE_LOG_CATEGORY

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 75 · prototype

```
DEFINE_LOG_CATEGORY(LogCascade)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-360598"></a>

## FCascade::RandomStream

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 77 · prototype

```
FRandomStream FCascade::RandomStream(FPlatformTime::Cycles ())
```

Реализация для этой записи пока не установлена.

<a id="sym-360599"></a>

## FCascade::FCascade

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 79 · function

```
FCascade::FCascade()
```

AST · строки 79–91

```
80 Инициализирует — : ParticleSystem(nullptr) , ParticleSystemComponent(nullptr) , LocalVectorFieldPreviewComponent(nullptr) , EditorOptions(nullptr) , EditorConfig(nullptr) , SelectedModule(nullptr) , SelectedEmitter(nullptr) , CopyModule(nullptr) , CopyEmitter(nullptr) , CurveToReplace(nullptr)
90 Пустое тело функции.
```

<a id="sym-360600"></a>

## FCascade::RegisterTabSpawners

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 93 · function

```
void FCascade::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 93–119

```
95 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(NSLOCTEXT("Cascade", "WorkspaceMenu_Cascade", "Cascade"))
96 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
98 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
100 Вызывает InTabManager->RegisterTabSpawner( Cascade_PreviewViewportTab, FOnSpawnTab::CreateSP( this, &FCascade::SpawnTab, Cascade_PreviewViewportTab ) ) .SetDisplayName(NSLOCTEXT("Cascade", "SummonViewport", "Viewport")) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
105 Вызывает InTabManager->RegisterTabSpawner( Cascade_EmmitterCanvasTab, FOnSpawnTab::CreateSP( this, &FCascade::SpawnTab, Cascade_EmmitterCanvasTab ) ) .SetDisplayName(NSLOCTEXT("Cascade", "SummonCanvas", "Emitters")) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Emitter"))
110 Вызывает InTabManager->RegisterTabSpawner( Cascade_PropertiesTab, FOnSpawnTab::CreateSP( this, &FCascade::SpawnTab, Cascade_PropertiesTab ) ) .SetDisplayName(NSLOCTEXT("Cascade", "SummonProperties", "Details")) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
115 Вызывает InTabManager->RegisterTabSpawner( Cascade_CurveEditorTab, FOnSpawnTab::CreateSP( this, &FCascade::SpawnTab, Cascade_CurveEditorTab ) ) .SetDisplayName(NSLOCTEXT("Cascade", "SummonCurveEditor", "CurveEditor")) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.CurveBase"))
```

<a id="sym-360601"></a>

## FCascade::UnregisterTabSpawners

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 121 · function

```
void FCascade::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 121–129

```
123 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
125 Вызывает InTabManager->UnregisterTabSpawner( Cascade_PreviewViewportTab )
126 Вызывает InTabManager->UnregisterTabSpawner( Cascade_EmmitterCanvasTab )
127 Вызывает InTabManager->UnregisterTabSpawner( Cascade_PropertiesTab )
128 Вызывает InTabManager->UnregisterTabSpawner( Cascade_CurveEditorTab )
```

<a id="sym-360602"></a>

## FCascade::~FCascade

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 131 · function

```
FCascade::~FCascade()
```

AST · строки 131–209

```
133 Вызывает UE_LOGF(LogCascade,Log,"Quitting Cascade. FXSystem=0x%p",GetFXSystem())
135 Вызывает GEditor->UnregisterForUndo(this)
137 Объявляет — TSharedPtr<SWindow> WindowPtr = GeometryPropertiesWindow.Pin();
138 Записывает в GeometryPropertiesWindow значение NULL
140 Если ( WindowPtr.IsValid() )
142   Вызывает WindowPtr->RequestDestroyWindow()
145 Если (ParticleSystemComponent)
147   Вызывает ParticleSystemComponent->ResetParticles(/*bEmptyInstances=*/ true)
148   Записывает в ParticleSystemComponent->CascadePreviewViewportPtr значение nullptr
151   Цикл — for (TObjectIterator<UParticleSystemComponent> It; It; ++It)
153     Если (It->Template == ParticleSystemComponent->Template)
155       Записывает в It->EditorDetailMode значение -1
160 Если (ParticleSystem != NULL)
162   Вызывает ParticleSystem->TurnOffSoloing()
165 Вызывает DestroyColorPicker()
167 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
170   Вызывает PreviewViewport->GetViewportClient()->GetPreviewScene().SaveSettings(TEXT("CascadeEditor"))
172   Объявляет — UStaticMeshComponent* FloorComponent = PreviewViewport->GetViewportClient()->GetFloorComponent();
173   Если (FloorComponent)
175     Записывает в EditorOptions->FloorPosition значение FloorComponent->GetRelativeLocation()
176     Записывает в EditorOptions->FloorRotation значение FloorComponent->GetRelativeRotation()
177     Записывает в EditorOptions->FloorScale3D значение FloorComponent->GetRelativeScale3D()
179     Если (FloorComponent->GetStaticMesh())
181       Если (FloorComponent->GetStaticMesh()->GetOuter())
183         Записывает в EditorOptions->FloorMesh значение FloorComponent->GetStaticMesh()->GetOuter()->GetName()
184         Обновляет EditorOptions->FloorMesh операцией += с TEXT(".")
186       Иначе
188         Вызывает UE_LOGF(LogCascade, Warning, "Unable to locate Cascade floor mesh outer...")
189         Записывает в EditorOptions->FloorMesh значение TEXT("")
192       Обновляет EditorOptions->FloorMesh операцией += с FloorComponent->GetStaticMesh()->GetName()
194     Иначе
196       Обновляет EditorOptions->FloorMesh операцией += с FString::Printf(TEXT("/Engine/EditorMeshes/AnimTreeEd_PreviewFloor.AnimTreeEd_PreviewFloor"))
199     Объявляет — FString Name;
201     Записывает в Name значение EditorOptions->FloorMesh
203     Вызывает EditorOptions->SaveConfig()
207 Объявляет — ICascadeModule* CascadeModule = &FModuleManager::GetModuleChecked<ICascadeModule>("Cascade");
208 Вызывает CascadeModule->CascadeClosed(this)
```

<a id="sym-360603"></a>

## FCascade::OnComponentActivationChange

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 211 · function

```
void FCascade::OnComponentActivationChange(UParticleSystemComponent * PSC,bool bActivated)
```

AST · строки 211–225

```
213 Вызывает check(PSC)
215 Объявляет — UCascadeParticleSystemComponent* CPSC = Cast<UCascadeParticleSystemComponent>(PSC);
217 Если (CPSC && CPSC->CascadePreviewViewportPtr)
219   Если (FCascade* Cascade = CPSC->CascadePreviewViewportPtr->GetCascade())
221     Вызывает PSC->SetManagingSignificance(true)
222     Вызывает PSC->SetRequiredSignificance(Cascade->GetRequiredSignificance())
```

<a id="sym-360604"></a>

## FCascade::InitCascade

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 227 · function

```
void FCascade::InitCascade(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

AST · строки 227–396

```
229 Записывает в ParticleSystem значение CastChecked<UParticleSystem>(ObjectToEdit)
231 Записывает в ParticleSystem->EditorLODSetting значение 0
232 Вызывает ParticleSystem->SetupLODValidity()
235 Вызывает ParticleSystem->SetFlags(RF_Transactional)
237 Записывает в CurrentLODIdx значение 0
239 Записывает в EditorOptions значение NewObject<UCascadeOptions>()
240 Вызывает check(EditorOptions)
241 Записывает в EditorConfig значение NewObject<UCascadeConfiguration>()
242 Вызывает check(EditorConfig)
244 Объявляет — FString Description;
245 Цикл — for (int32 EmitterIdx = 0; EmitterIdx < ParticleSystem->Emitters.Num(); EmitterIdx++)
247   Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[EmitterIdx];
248   Если (Emitter)
250     Обновляет Description операцией += с FString::Printf(TEXT("Emitter%d["), EmitterIdx)
251     Вызывает Emitter->SetFlags(RF_Transactional)
252     Цикл — for (int32 LODIndex = 0; LODIndex < Emitter->LODLevels.Num(); LODIndex++)
254       Объявляет — UParticleLODLevel* LODLevel = Emitter->GetLODLevel(LODIndex);
255       Если (LODLevel)
257         Обновляет Description операцией += с FString::Printf(TEXT("LOD%d("), LODIndex)
258         Вызывает LODLevel->SetFlags(RF_Transactional)
259         Вызывает check(LODLevel->RequiredModule)
260         Вызывает LODLevel->RequiredModule->SetTransactionFlag()
261         Вызывает check(LODLevel->SpawnModule)
262         Вызывает LODLevel->SpawnModule->SetTransactionFlag()
263         Если (LODLevel->Modules.Num() > 0)
265           Обновляет Description операцией += с FString::Printf(TEXT("Modules%d"), LODLevel->Modules.Num())
266           Цикл — for (int32 ModuleIdx = 0; ModuleIdx < LODLevel->Modules.Num(); ModuleIdx++)
268             Объявляет — UParticleModule* pkModule = LODLevel->Modules[ModuleIdx];
269             Вызывает pkModule->SetTransactionFlag()
272         Обновляет Description операцией += с TEXT(")")
273         Если (Emitter->LODLevels.Num() > LODIndex + 1)
275           Обновляет Description операцией += с TEXT(",")
279     Обновляет Description операцией += с TEXT("]")
280     Если (ParticleSystem->Emitters.Num() > EmitterIdx + 1)
282       Обновляет Description операцией += с TEXT(",")
286 Если (Description.Len() > 0 && FEngineAnalytics::IsAvailable())
288   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Cascade.Init"), TEXT("Overview"), Description)
291 Записывает в ParticleSystemComponent значение NewObject<UCascadeParticleSystemComponent>()
293 Записывает в LocalVectorFieldPreviewComponent значение NewObject<UVectorFieldComponent>()
295 Записывает в bIsSoloing значение false
297 Записывает в bTransactionInProgress значение false
299 Вызывает SetSelectedModule(NULL, NULL)
301 Записывает в CopyModule значение NULL
302 Записывает в CopyEmitter значение NULL
304 Записывает в CurveToReplace значение NULL
305 Записывает в DetailMode значение GlobalDetailMode = GetCachedScalabilityCVars().DetailMode
306 Записывает в RequiredSignificance значение EParticleSignificanceLevel::Low
308 Записывает в bIsToggleMotion значение false
309 Записывает в MotionModeRadius значение EditorOptions->MotionModeRadius
310 Записывает в AccumulatedMotionTime значение 0.0f
311 Записывает в TimeScale значение CachedTimeScale = 1.0f
312 Записывает в bIsToggleLoopSystem значение true
313 Записывает в bIsPendingReset значение false
314 Записывает в ResetTime значение BIG_NUMBER
315 Записывает в TotalTime значение 0.0
316 Записывает в ParticleMemoryUpdateTime значение 5.0f
318 Записывает в bParticleModuleClassesInitialized значение false
320 Вызывает InitParticleModuleClasses()
323 Если (ParticleSystem->Emitters.Num() == 0)
325   Вызывает OnNewEmitter()
328 Вызывает GEditor->RegisterForUndo(this)
331 Вызывает FCascadeCommands::Register()
333 Вызывает BindCommands()
335 Вызывает CreateInternalWidgets()
337 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_Cascade_Layout_v3" ) ->AddArea( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.9f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.3f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab( Cascade_PreviewViewportTab, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->AddTab( Cascade_PropertiesTab, ETabState::OpenedTab ) ) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.7f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab( Cascade_EmmitterCanvasTab, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab( Cascade_CurveEditorTab, ETabState::OpenedTab ) ) ) ) );
377 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
378 Объявляет — const bool bCreateDefaultToolbar = true;
379 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, CascadeAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectToEdit)
381 Объявляет — ICascadeModule* CascadeModule = &FModuleManager::LoadModuleChecked<ICascadeModule>( "Cascade" );
382 Вызывает AddMenuExtender(CascadeModule->GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
384 Вызывает ExtendToolbar()
385 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-360605"></a>

## FCascade::GetParticleSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 398 · function

```
UParticleSystem * FCascade::GetParticleSystem() const
```

AST · строки 398–401

```
400 Возвращает ParticleSystem
```

<a id="sym-360606"></a>

## FCascade::GetParticleSystemComponent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 403 · function

```
UCascadeParticleSystemComponent * FCascade::GetParticleSystemComponent() const
```

AST · строки 403–406

```
405 Возвращает ParticleSystemComponent
```

<a id="sym-360607"></a>

## FCascade::GetLocalVectorFieldComponent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 408 · function

```
UVectorFieldComponent * FCascade::GetLocalVectorFieldComponent() const
```

AST · строки 408–411

```
410 Возвращает LocalVectorFieldPreviewComponent
```

<a id="sym-360608"></a>

## FCascade::GetFXSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 413 · function

```
FFXSystemInterface * FCascade::GetFXSystem() const
```

AST · строки 413–419

```
415 Вызывает check(PreviewViewport.IsValid())
416 Объявляет — auto World = PreviewViewport->GetViewportClient()->GetPreviewScene().GetWorld();
417 Вызывает check(World)
418 Возвращает World->FXSystem.Get()
```

<a id="sym-360609"></a>

## FCascade::GetSelectedEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 421 · function

```
UParticleEmitter * FCascade::GetSelectedEmitter() const
```

AST · строки 421–424

```
423 Возвращает SelectedEmitter
```

<a id="sym-360610"></a>

## FCascade::GetSelectedModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 426 · function

```
UParticleModule * FCascade::GetSelectedModule() const
```

AST · строки 426–429

```
428 Возвращает SelectedModule
```

<a id="sym-360611"></a>

## FCascade::GetSelectedModuleIndex

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 431 · function

```
int32 FCascade::GetSelectedModuleIndex()
```

AST · строки 431–434

```
433 Возвращает SelectedModuleIndex
```

<a id="sym-360612"></a>

## FCascade::GetCurrentlySelectedLODLevelIndex

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 436 · function

```
int32 FCascade::GetCurrentlySelectedLODLevelIndex() const
```

AST · строки 436–463

```
438 Объявляет — int32 SetLODLevelIndex = CurrentLODIdx;
439 Если (SetLODLevelIndex < 0)
441   Записывает в SetLODLevelIndex значение 0
443 Иначе
445   Если (ParticleSystem && (ParticleSystem->Emitters.Num() > 0))
447     Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[0];
448     Если (Emitter)
450       Если (SetLODLevelIndex >= Emitter->LODLevels.Num())
452         Записывает в SetLODLevelIndex значение Emitter->LODLevels.Num() - 1
456   Иначе
458     Записывает в SetLODLevelIndex значение 0
462 Возвращает SetLODLevelIndex
```

<a id="sym-360613"></a>

## FCascade::GetCurrentlySelectedLODLevel

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 465 · function

```
UParticleLODLevel * FCascade::GetCurrentlySelectedLODLevel() const
```

AST · строки 465–474

```
467 Объявляет — int32 CurrentLODLevel = GetCurrentlySelectedLODLevelIndex();
468 Если ((CurrentLODLevel >= 0) && SelectedEmitter)
470   Возвращает SelectedEmitter->GetLODLevel(CurrentLODLevel)
473 Возвращает NULL
```

<a id="sym-360614"></a>

## FCascade::GetCurrentlySelectedLODLevel

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 476 · function

```
UParticleLODLevel * FCascade::GetCurrentlySelectedLODLevel(UParticleEmitter * InEmitter)
```

AST · строки 476–488

```
478 Если (InEmitter)
480   Объявляет — UParticleEmitter* SaveSelectedEmitter = SelectedEmitter;
481   Записывает в SelectedEmitter значение InEmitter
482   Объявляет — UParticleLODLevel* ReturnLODLevel = GetCurrentlySelectedLODLevel();
483   Записывает в SelectedEmitter значение SaveSelectedEmitter
484   Возвращает ReturnLODLevel
487 Возвращает NULL
```

<a id="sym-360615"></a>

## FCascade::GetEditorOptions

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 490 · function

```
UCascadeOptions * FCascade::GetEditorOptions() const
```

AST · строки 490–493

```
492 Возвращает EditorOptions
```

<a id="sym-360616"></a>

## FCascade::GetEditorConfiguration

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 495 · function

```
UCascadeConfiguration * FCascade::GetEditorConfiguration() const
```

AST · строки 495–498

```
497 Возвращает EditorConfig
```

<a id="sym-360617"></a>

## FCascade::GetCurveEditor

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 500 · function

```
TSharedPtr<IDistributionCurveEditor> FCascade::GetCurveEditor()
```

AST · строки 500–503

```
502 Возвращает CurveEditor
```

<a id="sym-360618"></a>

## FCascade::GetPreviewViewport

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 505 · function

```
TSharedPtr<SCascadePreviewViewport> FCascade::GetPreviewViewport()
```

AST · строки 505–508

```
507 Возвращает PreviewViewport
```

<a id="sym-360619"></a>

## FCascade::GetIsSoloing

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 510 · function

```
bool FCascade::GetIsSoloing() const
```

AST · строки 510–513

```
512 Возвращает bIsSoloing
```

<a id="sym-360620"></a>

## FCascade::SetIsSoloing

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 515 · function

```
void FCascade::SetIsSoloing(bool bInIsSoloing)
```

Выполняет присваивание bIsSoloing из bInIsSoloing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 515–518

```
517 Записывает в bIsSoloing значение bInIsSoloing
```

<a id="sym-360621"></a>

## FCascade::GetDetailMode

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 520 · function

```
int32 FCascade::GetDetailMode() const
```

AST · строки 520–523

```
522 Возвращает DetailMode
```

<a id="sym-360622"></a>

## FCascade::GetRequiredSignificance

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 525 · function

```
EParticleSignificanceLevel FCascade::GetRequiredSignificance() const
```

AST · строки 525–528

```
527 Возвращает RequiredSignificance
```

<a id="sym-360623"></a>

## FCascade::GetIsModuleShared

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 530 · function

```
bool FCascade::GetIsModuleShared(UParticleModule * Module)
```

AST · строки 530–603

```
532 Объявляет — int32 FindCount = 0;
534 Объявляет — UParticleModuleSpawn* SpawnModule = Cast<UParticleModuleSpawn>(Module);
535 Объявляет — UParticleModuleRequired* RequiredModule = Cast<UParticleModuleRequired>(Module);
536 Объявляет — UParticleModuleTypeDataBase* TypeDataModule = Cast<UParticleModuleTypeDataBase>(Module);
538 Объявляет — int32 CurrLODSetting = GetCurrentlySelectedLODLevelIndex();
539 Если (CurrLODSetting < 0)
541   Возвращает false
544 Цикл — for (int32 i = 0; i < ParticleSystem->Emitters.Num(); i++)
546   Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[i];
547   Объявляет — UParticleLODLevel* LODLevel = Emitter->GetLODLevel(CurrLODSetting);
548   Если (LODLevel == NULL)
550     Переходит к следующей итерации — continue;
553   Если (SpawnModule)
555     Если (SpawnModule == LODLevel->SpawnModule)
557       Операция — FindCount++
558       Если (FindCount >= 2)
560         Возвращает true
564   Иначе
564     Если (RequiredModule)
566       Если (RequiredModule == LODLevel->RequiredModule)
568         Операция — FindCount++
569         Если (FindCount >= 2)
571           Возвращает true
575     Иначе
575       Если (TypeDataModule)
577         Если (TypeDataModule == LODLevel->TypeDataModule)
579           Операция — FindCount++
580           Если (FindCount >= 2)
582             Возвращает true
586       Иначе
588         Цикл — for (int32 j = 0; j < LODLevel->Modules.Num(); j++)
590           Если (LODLevel->Modules[j] == Module)
592             Операция — FindCount++
593             Если (FindCount == 2)
595               Возвращает true
602 Возвращает false
```

<a id="sym-360624"></a>

## FCascade::ToggleEnableOnSelectedEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 605 · function

```
void FCascade::ToggleEnableOnSelectedEmitter(UParticleEmitter * InEmitter)
```

AST · строки 605–650

```
607 Если (!InEmitter)
609   Завершает вызов без значения
612 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "ToggleEnableOnSelectedEmitter", "Toggle Enable on Emitter");
614 Если (bIsSoloing == true)
616   Если (PromptForCancellingSoloingMode( Transaction ) == false)
618     Завершает вызов без значения
622   Вызывает ParticleSystem->SetupSoloing()
623   Завершает вызов без значения
626 Объявляет — UParticleLODLevel* LODLevel = GetCurrentlySelectedLODLevel(InEmitter);
627 Если (LODLevel)
629   Вызывает BeginTransaction( Transaction )
631   Вызывает ModifyParticleSystem()
632   Вызывает ParticleSystem->PreEditChange(NULL)
634   Записывает в LODLevel->bEnabled значение !LODLevel->bEnabled
635   Записывает в LODLevel->RequiredModule->bEnabled значение LODLevel->bEnabled
637   Вызывает ParticleSystem->PostEditChange()
638   Вызывает ParticleSystem->SetupSoloing()
640   Вызывает OnRestartInLevel()
642   Если (EmitterCanvas.IsValid())
644     Вызывает EmitterCanvas->RefreshViewport()
647   Вызывает EndTransaction( Transaction )
648   Вызывает ParticleSystem->MarkPackageDirty()
```

<a id="sym-360625"></a>

## FCascade::AddSelectedToGraph

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 652 · function

```
bool FCascade::AddSelectedToGraph(TArray<const FCurveEdEntry * > & OutCurveEntries)
```

AST · строки 652–675

```
654 Объявляет — bool bNewCurve = false;
655 Если (SelectedEmitter)
657   Объявляет — int32 CurrLODSetting = GetCurrentlySelectedLODLevelIndex();
658   Если (SelectedEmitter->IsLODLevelValid(CurrLODSetting) )
660     Если (SelectedModule)
662       Объявляет — UParticleLODLevel* LODLevel = SelectedEmitter->GetLODLevel(CurrLODSetting);
663       Если (LODLevel->IsModuleEditable(SelectedModule))
665         Записывает в bNewCurve значение SelectedModule->AddModuleCurvesToEditor(ParticleSystem->CurveEdSetup, OutCurveEntries)
666         Вызывает CurveEditor->CurveChanged()
670     Вызывает SetSelectedInCurveEditor()
671     Вызывает CurveEditor->RefreshViewport()
674 Возвращает bNewCurve
```

<a id="sym-360626"></a>

## FCascade::ShowDesiredCurvesOnly

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 677 · function

```
void FCascade::ShowDesiredCurvesOnly(const TArray<const FCurveEdEntry * > & InCurveEntries)
```

AST · строки 677–687

```
679 Вызывает CurveEditor->ClearAllVisibleCurves()
680 Цикл — for( int32 CurveIndex = 0; CurveIndex < InCurveEntries.Num(); CurveIndex++ )
682   Объявляет — const FCurveEdEntry* CurveEntry = InCurveEntries[CurveIndex];
683   Вызывает check( CurveEntry )
684   Вызывает CurveEditor->SetCurveVisible( CurveEntry->CurveObject, true )
686 Вызывает CurveEditor->CurveChanged()
```

<a id="sym-360627"></a>

## FCascade::SetSelectedEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 689 · function

```
void FCascade::SetSelectedEmitter(UParticleEmitter * NewSelectedEmitter,bool bIsSimpleAssignment)
```

AST · строки 689–699

```
691 Если (!bIsSimpleAssignment)
693   Вызывает SetSelectedModule(NewSelectedEmitter, NULL)
695 Иначе
697   Записывает в SelectedEmitter значение NewSelectedEmitter
```

<a id="sym-360628"></a>

## FCascade::SetSelectedModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 701 · function

```
void FCascade::SetSelectedModule(UParticleModule * NewSelectedModule)
```

Выполняет присваивание SelectedModule из NewSelectedModule. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 701–704

```
703 Записывает в SelectedModule значение NewSelectedModule
```

<a id="sym-360629"></a>

## FCascade::SetSelectedModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 706 · function

```
void FCascade::SetSelectedModule(UParticleEmitter * NewSelectedEmitter,UParticleModule * NewSelectedModule)
```

AST · строки 706–861

```
708 Объявляет — bool bIsNewEmitter = SelectedEmitter != NewSelectedEmitter;
709 Объявляет — bool bIsNewModule = SelectedModule != NewSelectedModule;
711 Записывает в SelectedEmitter значение NewSelectedEmitter
713 Объявляет — int32 CurrLODIndex = GetCurrentlySelectedLODLevelIndex();
714 Если (CurrLODIndex < 0)
716   Завершает вызов без значения
719 Объявляет — UParticleLODLevel* LODLevel = NULL;
721 Если (SelectedEmitter)
723   Записывает в LODLevel значение SelectedEmitter->GetLODLevel(CurrLODIndex)
724   Если (NewSelectedModule)
726     Объявляет — int32 ModuleIndex = INDEX_NONE;
727     Цикл — for (int32 LODLevelCheck = 0; LODLevelCheck < SelectedEmitter->LODLevels.Num(); LODLevelCheck++)
729       Объявляет — UParticleLODLevel* CheckLODLevel = SelectedEmitter->LODLevels[LODLevelCheck];
730       Если (LODLevel)
733         Если (CheckLODLevel->TypeDataModule && (CheckLODLevel->TypeDataModule == NewSelectedModule))
736           Записывает в ModuleIndex значение INDEX_TYPEDATAMODULE
740         Если (ModuleIndex == INDEX_NONE)
742           Если (CheckLODLevel->RequiredModule == NewSelectedModule)
744             Записывает в ModuleIndex значение INDEX_REQUIREDMODULE
749         Если (ModuleIndex == INDEX_NONE)
751           Если (CheckLODLevel->SpawnModule == NewSelectedModule)
753             Записывает в ModuleIndex значение INDEX_SPAWNMODULE
758         Если (ModuleIndex == INDEX_NONE)
760           Цикл — for (int32 ModuleCheck = 0; ModuleCheck < CheckLODLevel->Modules.Num(); ModuleCheck++)
762             Если (CheckLODLevel->Modules[ModuleCheck] == NewSelectedModule)
764               Записывает в ModuleIndex значение ModuleCheck
765               Выходит из ближайшего цикла или switch — break;
771       Если (ModuleIndex != INDEX_NONE)
773         Выходит из ближайшего цикла или switch — break;
777     Выбор ветви — switch (ModuleIndex)
779       Ветка INDEX_NONE
780         Выходит из ближайшего цикла или switch — break;
781       Ветка INDEX_TYPEDATAMODULE
782         Записывает в NewSelectedModule значение LODLevel->TypeDataModule
783         Выходит из ближайшего цикла или switch — break;
784       Ветка INDEX_REQUIREDMODULE
785         Записывает в NewSelectedModule значение LODLevel->RequiredModule
786         Выходит из ближайшего цикла или switch — break;
787       Ветка INDEX_SPAWNMODULE
788         Записывает в NewSelectedModule значение LODLevel->SpawnModule
789         Выходит из ближайшего цикла или switch — break;
790       Ветка default
791         Записывает в NewSelectedModule значение LODLevel->Modules[ModuleIndex]
792         Выходит из ближайшего цикла или switch — break;
794     Записывает в SelectedModuleIndex значение ModuleIndex
798 Записывает в SelectedModule значение NewSelectedModule
800 Объявляет — TArray<UObject*> NewSelection;
801 Объявляет — bool bReadOnly = false;
802 Объявляет — UObject* PropObj = ParticleSystem;
803 Если (SelectedEmitter)
805   Если (SelectedModule)
807     Если (LODLevel != NULL)
809       Если (bReadOnly == false)
811         Если (LODLevel->Level != CurrLODIndex)
813           Записывает в bReadOnly значение true
815         Иначе
817           Записывает в bReadOnly значение !LODLevel->IsModuleEditable(SelectedModule)
821     Записывает в PropObj значение SelectedModule
823   Иначе
825     Если (bReadOnly == false)
829       Если (!(LODLevel && (LODLevel->Level == 0)))
831         Записывает в bReadOnly значение true
834     Записывает в PropObj значение SelectedEmitter
838   Если (bIsSoloing == true)
840     Если (SelectedEmitter->bIsSoloing == false)
842       Записывает в bReadOnly значение true
847 Вызывает NewSelection.Add(PropObj)
848 Вызывает SetSelection(NewSelection)
850 Если (Details.IsValid())
852   Вызывает Details->SetEnabled(!bReadOnly)
855 Вызывает SetSelectedInCurveEditor()
857 Если (EmitterCanvas.IsValid())
859   Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360630"></a>

## FCascade::SetSelection

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 863 · function

```
void FCascade::SetSelection(TArray<UObject * > SelectedObjects)
```

AST · строки 863–877

```
865 Если (Details.IsValid())
867   Цикл — for (int32 Idx = 0; Idx < SelectedObjects.Num(); ++Idx)
869     Если (!SelectedObjects[Idx])
871       Завершает вызов без значения
875   Вызывает Details->SetObjects(SelectedObjects)
```

<a id="sym-360631"></a>

## FCascade::GetParticleModuleBaseClasses

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 879 · function

```
TArray<UClass * > & FCascade::GetParticleModuleBaseClasses()
```

Границы Ctags · строки 879–882

```
881 Возвращает ParticleModuleBaseClasses
```

<a id="sym-360632"></a>

## FCascade::GetParticleModuleClasses

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 884 · function

```
TArray<UClass * > & FCascade::GetParticleModuleClasses()
```

Границы Ctags · строки 884–887

```
886 Возвращает ParticleModuleClasses
```

<a id="sym-360633"></a>

## FCascade::OnCustomModuleOption

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 889 · function

```
void FCascade::OnCustomModuleOption(int32 Idx)
```

AST · строки 889–901

```
891 Если (SelectedModule != NULL)
894   Если (SelectedModule->PerformCustomMenuEntry(Idx) == true)
896     Объявляет — UParticleModule* SaveModule = SelectedModule;
897     Вызывает SetSelectedModule(SelectedEmitter, NULL)
898     Вызывает SetSelectedModule(SelectedEmitter, SaveModule)
```

<a id="sym-360634"></a>

## FCascade::OnNewModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 903 · function

```
void FCascade::OnNewModule(int32 Idx)
```

AST · строки 903–1030

```
905 Если (SelectedEmitter == NULL)
907   Завершает вызов без значения
910 Объявляет — int32 CurrLODLevel = GetCurrentlySelectedLODLevelIndex();
911 Если (CurrLODLevel != 0)
914   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("Cascade", "CascadeLODAddError", "Must be on lowest LOD (0) to create modules"))
915   Завершает вызов без значения
918 Объявляет — UClass* NewModClass = ParticleModuleClasses[Idx];
919 Вызывает check(NewModClass->IsChildOf(UParticleModule::StaticClass()))
921 Объявляет — bool bIsEventGenerator = false;
923 Если (NewModClass->IsChildOf(UParticleModuleTypeDataBase::StaticClass()))
926   Объявляет — UParticleLODLevel* LODLevel = SelectedEmitter->GetLODLevel(0);
927   Если (LODLevel->TypeDataModule != 0)
929     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Error_TypeDataModuleAlreadyPresent", "A TypeData module is already present.\nPlease remove it first."))
930     Завершает вызов без значения
933 Иначе
933   Если (NewModClass == UParticleModuleEventGenerator::StaticClass())
935     Записывает в bIsEventGenerator значение true
937     Объявляет — UParticleLODLevel* LODLevel = SelectedEmitter->GetLODLevel(0);
938     Если (LODLevel->EventGenerator != NULL)
940       Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Error_EventGeneratorModuleAlreadyPresent", "An EventGenerator module is already present.\nPlease remove it first."))
941       Завершает вызов без значения
944   Иначе
944     Если (NewModClass == UParticleModuleParameterDynamic::StaticClass())
947       Объявляет — UParticleLODLevel* LODLevel = SelectedEmitter->GetLODLevel(0);
948       Цикл — for (int32 CheckMod = 0; CheckMod < LODLevel->Modules.Num(); CheckMod++)
950         Объявляет — UParticleModuleParameterDynamic* DynamicParamMod = Cast<UParticleModuleParameterDynamic>(LODLevel->Modules[CheckMod]);
951         Если (DynamicParamMod)
953           Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Error_DynamicParameterModuleAlreadyPresent", "A DynamicParameter module is already present.\nPlease remove it first."))
954           Завершает вызов без значения
959 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "CreateNewModule", "Create New Module");
961 Вызывает BeginTransaction( Transaction )
962 Вызывает ModifyParticleSystem()
963 Вызывает ModifySelectedObjects()
965 Если ( NewModClass == UParticleModuleTypeDataMesh::StaticClass() )
968   Объявляет — UParticleLODLevel* LODLevel = SelectedEmitter->GetLODLevel( 0 );
969   Если ( LODLevel->RequiredModule )
971     Вызывает LODLevel->RequiredModule->Modify()
975 Вызывает ParticleSystem->PreEditChange(NULL)
976 Вызывает ParticleSystemComponent->PreEditChange(NULL)
979 Объявляет — UParticleModule* NewModule = NewObject<UParticleModule>(ParticleSystem, NewModClass, NAME_None, RF_Transactional);
980 Записывает в NewModule->ModuleEditorColor значение FColor::MakeRandomColor()
981 Вызывает NewModule->SetToSensibleDefaults(SelectedEmitter)
982 Записывает в NewModule->LODValidity значение 1
983 Вызывает NewModule->SetTransactionFlag()
985 Объявляет — UParticleLODLevel* LODLevel = SelectedEmitter->GetLODLevel(0);
986 Если (bIsEventGenerator == true)
988   Вызывает LODLevel->Modules.Insert(NewModule, 0)
989   Записывает в LODLevel->EventGenerator значение Cast<UParticleModuleEventGenerator>(NewModule)
991 Иначе
993   Вызывает LODLevel->Modules.Add(NewModule)
996 Цикл — for (int32 LODIndex = 1; LODIndex < SelectedEmitter->LODLevels.Num(); LODIndex++)
998   Записывает в LODLevel значение SelectedEmitter->GetLODLevel(LODIndex)
999   Обновляет NewModule->LODValidity операцией |= с (1 << LODIndex)
1000   Если (bIsEventGenerator == true)
1002     Вызывает LODLevel->Modules.Insert(NewModule, 0)
1003     Записывает в LODLevel->EventGenerator значение Cast<UParticleModuleEventGenerator>(NewModule)
1005   Иначе
1007     Вызывает LODLevel->Modules.Add(NewModule)
1011 Вызывает SelectedEmitter->UpdateModuleLists()
1013 Вызывает ParticleSystemComponent->PostEditChange()
1014 Вызывает ParticleSystem->PostEditChange()
1016 Вызывает EndTransaction( Transaction )
1018 Если (FEngineAnalytics::IsAvailable())
1020   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Cascade.NewModule"), TEXT("Class"), NewModClass->GetName())
1023 Вызывает ParticleSystem->MarkPackageDirty()
1026 Если (EmitterCanvas.IsValid())
1028   Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360635"></a>

## FCascade::OnNewEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1032 · function

```
void FCascade::OnNewEmitter()
```

AST · строки 1032–1193

```
1034 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "NewEmitter", "Create New Emitter");
1036 Если (bIsSoloing == true)
1038   Если (PromptForCancellingSoloingMode( Transaction ) == false)
1040     Завершает вызов без значения
1044 Вызывает BeginTransaction( Transaction )
1045 Вызывает ParticleSystem->PreEditChange(NULL)
1046 Вызывает ParticleSystemComponent->PreEditChange(NULL)
1048 Объявляет — UClass* NewEmitClass = UParticleSpriteEmitter::StaticClass();
1051 Объявляет — UParticleEmitter* NewEmitter = NewObject<UParticleEmitter>(ParticleSystem, NewEmitClass, NAME_None, RF_Transactional);
1052 Объявляет — UParticleLODLevel* LODLevel = NewEmitter->GetLODLevel(0);
1053 Если (LODLevel == NULL)
1056   Объявляет — int32 Index = NewEmitter->CreateLODLevel(0);
1057   Записывает в LODLevel значение NewEmitter->GetLODLevel(0)
1060 Вызывает check(LODLevel)
1062 Записывает в NewEmitter->EmitterEditorColor значение FColor::MakeRandomColor()
1063 Записывает в NewEmitter->EmitterEditorColor.A значение 255
1066 Вызывает NewEmitter->SetToSensibleDefaults()
1069 Если (NewEmitClass == UParticleSpriteEmitter::StaticClass())
1072   Объявляет — UParticleSpriteEmitter* NewSpriteEmitter = (UParticleSpriteEmitter*)NewEmitter;
1073   Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
1074   Объявляет — UMaterialInterface* CurrentMaterial = GEditor->GetSelectedObjects()->GetTop<UMaterialInterface>();
1075   Если (CurrentMaterial)
1077     Записывает в LODLevel->RequiredModule->Material значение CurrentMaterial
1079   Иначе
1081     Записывает в LODLevel->RequiredModule->Material значение LoadObject<UMaterialInterface>(NULL, TEXT("/Engine/EngineMaterials/DefaultParticle.DefaultParticle"), NULL, LOAD_None, NULL)
1086 Если (ParticleSystem->Emitters.Num() > 0)
1088   Объявляет — UParticleEmitter* ExistingEmitter = ParticleSystem->Emitters[0];
1090   Если (ExistingEmitter->LODLevels.Num() > 1)
1092     Если (NewEmitter->AutogenerateLowestLODLevel(ParticleSystem->bRegenerateLODDuplicate) == false)
1094       Вызывает UE_LOGF(LogCascade, Warning, "Failed to autogenerate lowest LOD level!")
1098   Если (ExistingEmitter->LODLevels.Num() > 2)
1100     Вызывает UE_LOGF(LogCascade, Log, "Generating existing LOD levels...")
1103     Объявляет — UParticleLODLevel* ExistingLOD;
1104     Объявляет — UParticleLODLevel* NewLOD_Prev = NewEmitter->LODLevels[0];
1105     Объявляет — UParticleLODLevel* NewLOD_Next = NewEmitter->LODLevels[1];
1107     Вызывает check(NewLOD_Prev)
1108     Вызывает check(NewLOD_Next)
1110     Цикл — for (int32 LODIndex = 1; LODIndex < ExistingEmitter->LODLevels.Num() - 1; LODIndex++)
1112       Записывает в ExistingLOD значение ExistingEmitter->LODLevels[LODIndex]
1115       Объявляет — int32 ResultIndex = NewEmitter->CreateLODLevel(ExistingLOD->Level, true);
1117       Объявляет — UParticleLODLevel* NewLODLevel = NewEmitter->LODLevels[ResultIndex];
1118       Вызывает check(NewLODLevel)
1119       Вызывает NewLODLevel->UpdateModuleLists()
1124 Вызывает NewEmitter->UpdateModuleLists()
1126 Вызывает NewEmitter->PostEditChange()
1128 Вызывает NewEmitter->SetFlags(RF_Transactional)
1129 Цикл — for (int32 LODIndex = 0; LODIndex < NewEmitter->LODLevels.Num(); LODIndex++)
1131   Объявляет — UParticleLODLevel* NewEmitterLODLevel = NewEmitter->GetLODLevel(LODIndex);
1132   Если (NewEmitterLODLevel)
1134     Вызывает NewEmitterLODLevel->SetFlags(RF_Transactional)
1135     Вызывает check(NewEmitterLODLevel->RequiredModule)
1136     Вызывает NewEmitterLODLevel->RequiredModule->SetTransactionFlag()
1137     Вызывает check(NewEmitterLODLevel->SpawnModule)
1138     Вызывает NewEmitterLODLevel->SpawnModule->SetTransactionFlag()
1139     Цикл — for (int32 jj = 0; jj < NewEmitterLODLevel->Modules.Num(); jj++)
1141       Объявляет — UParticleModule* pkModule = NewEmitterLODLevel->Modules[jj];
1142       Вызывает pkModule->SetTransactionFlag()
1148 Вызывает ParticleSystem->Emitters.Add(NewEmitter)
1151 Если (ParticleSystem->LODDistances.Num() == 0)
1153   Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[0];
1154   Если (Emitter)
1156     Вызывает ParticleSystem->LODDistances.AddUninitialized(Emitter->LODLevels.Num())
1157     Цикл — for (int32 LODIndex = 0; LODIndex < ParticleSystem->LODDistances.Num(); LODIndex++)
1159       Записывает в ParticleSystem->LODDistances[LODIndex] значение LODIndex * 2500.0f
1163 Если (ParticleSystem->LODSettings.Num() == 0)
1165   Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[0];
1166   Если (Emitter)
1168     Вызывает ParticleSystem->LODSettings.AddUninitialized(Emitter->LODLevels.Num())
1169     Цикл — for (int32 LODIndex = 0; LODIndex < ParticleSystem->LODSettings.Num(); LODIndex++)
1171       Записывает в ParticleSystem->LODSettings[LODIndex] значение FParticleSystemLOD::CreateParticleSystemLOD()
1176 Вызывает ParticleSystemComponent->PostEditChange()
1177 Вызывает ParticleSystem->PostEditChange()
1179 Вызывает ParticleSystem->SetupSoloing()
1181 Вызывает EndTransaction( Transaction )
1183 Если (FEngineAnalytics::IsAvailable())
1185   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Cascade.NewEmitter"))
1189 Если (EmitterCanvas.IsValid())
1191   Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360636"></a>

## FCascade::SetCopyEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1195 · function

```
void FCascade::SetCopyEmitter(UParticleEmitter * NewEmitter)
```

Выполняет присваивание CopyEmitter из NewEmitter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1195–1198

```
1197 Записывает в CopyEmitter значение NewEmitter
```

<a id="sym-360637"></a>

## FCascade::SetCopyModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1200 · function

```
void FCascade::SetCopyModule(UParticleEmitter * NewEmitter,UParticleModule * NewModule)
```

AST · строки 1200–1204

```
1202 Записывает в CopyEmitter значение NewEmitter
1203 Записывает в CopyModule значение NewModule
```

<a id="sym-360638"></a>

## FCascade::GetDraggedModuleList

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1206 · function

```
TArray<UParticleModule * > & FCascade::GetDraggedModuleList()
```

Границы Ctags · строки 1206–1209

```
1208 Возвращает DraggedModuleList
```

<a id="sym-360639"></a>

## FCascade::InsertModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1211 · function

```
bool FCascade::InsertModule(UParticleModule * Module,UParticleEmitter * TargetEmitter,int32 TargetIndex,bool bSetSelected)
```

AST · строки 1211–1369

```
1213 Если (!Module || !TargetEmitter || TargetIndex == INDEX_NONE)
1215   Возвращает false
1218 Объявляет — int32 CurrLODIndex = GetCurrentlySelectedLODLevelIndex();
1219 Если (CurrLODIndex != 0)
1222   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("Cascade", "CascadeLODMoveError", "Must be on lowest LOD (0) to move modules"))
1223   Возвращает false
1227 Объявляет — UParticleLODLevel* LODLevel = TargetEmitter->GetLODLevel(0);
1228 Цикл — for(int32 i = 0; i < LODLevel->Modules.Num(); i++)
1230   Если (LODLevel->Modules[i] == Module)
1232     Объявляет — FNotificationInfo Info( NSLOCTEXT("UnrealEd", "Error_ModuleCanOnlyBeUsedInEmitterOnce", "A Module can only be used in each Emitter once.") );
1233     Записывает в Info.ExpireDuration значение 3.0f
1234     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1235     Возвращает false
1239 Если (Module->IsA(UParticleModuleParameterDynamic::StaticClass()))
1242   Цикл — for (int32 CheckMod = 0; CheckMod < LODLevel->Modules.Num(); CheckMod++)
1244     Объявляет — UParticleModuleParameterDynamic* DynamicParamMod = Cast<UParticleModuleParameterDynamic>(LODLevel->Modules[CheckMod]);
1245     Если (DynamicParamMod)
1247       Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Error_DynamicParameterModuleAlreadyPresent", "A DynamicParameter module is already present.\nPlease remove it first."))
1248       Возвращает false
1254 Если ((LODLevel->SpawnModule == Module) || (LODLevel->RequiredModule == Module))
1257   Возвращает false
1260 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "InsertModule", "Insert Module");
1262 Вызывает BeginTransaction( Transaction )
1263 Вызывает ModifyEmitter(TargetEmitter)
1264 Вызывает ModifyParticleSystem()
1267 Вызывает ParticleSystem->PreEditChange(NULL)
1269 Объявляет — TArray<UParticleModule*>& DraggedModules = EmitterCanvas->GetViewportClient()->GetDraggedModules();
1271 Если (Module->IsA(UParticleModuleTypeDataBase::StaticClass()))
1273   Объявляет — bool bInsert = true;
1274   Если (LODLevel->TypeDataModule != NULL)
1277     Записывает в bInsert значение EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo, NSLOCTEXT("UnrealEd", "Cascade_ReplaceTypeDataModule", "Replace the existing type data module?"))
1280   Если (bInsert == true)
1282     Записывает в LODLevel->TypeDataModule значение CastChecked<UParticleModuleTypeDataBase>(Module)
1284     Если (DraggedModules.Num() > 0)
1287       Цикл — for (int32 LODIndex = 1; LODIndex < TargetEmitter->LODLevels.Num(); LODIndex++)
1289         Объявляет — UParticleLODLevel* TargetEmitterLODLevel = TargetEmitter->GetLODLevel(LODIndex);
1290         Объявляет — UParticleModule* DraggedModule = DraggedModules[LODIndex];
1292         Записывает в TargetEmitterLODLevel->TypeDataModule значение CastChecked<UParticleModuleTypeDataBase>(DraggedModule)
1297 Иначе
1297   Если (Module->IsA(UParticleModuleSpawn::StaticClass()))
1300     Записывает в LODLevel->SpawnModule значение CastChecked<UParticleModuleSpawn>(Module)
1301     Если (DraggedModules.Num() > 0)
1304       Цикл — for (int32 LODIndex = 1; LODIndex < TargetEmitter->LODLevels.Num(); LODIndex++)
1306         Объявляет — UParticleLODLevel* TargetEmitterLODLevel = TargetEmitter->GetLODLevel(LODIndex);
1307         Объявляет — UParticleModuleSpawn* DraggedModule = CastChecked<UParticleModuleSpawn>(DraggedModules[LODIndex]);
1308         Записывает в TargetEmitterLODLevel->SpawnModule значение DraggedModule
1312   Иначе
1312     Если (Module->IsA(UParticleModuleRequired::StaticClass()))
1315       Записывает в LODLevel->RequiredModule значение CastChecked<UParticleModuleRequired>(Module)
1316       Если (DraggedModules.Num() > 0)
1319         Цикл — for (int32 LODIndex = 1; LODIndex < TargetEmitter->LODLevels.Num(); LODIndex++)
1321           Объявляет — UParticleLODLevel* TargetEmitterLODLevel = TargetEmitter->GetLODLevel(LODIndex);
1322           Объявляет — UParticleModuleRequired* DraggedModule = CastChecked<UParticleModuleRequired>(DraggedModules[LODIndex]);
1323           Записывает в TargetEmitterLODLevel->RequiredModule значение DraggedModule
1327     Иначе
1329       Объявляет — int32 NewModuleIndex = FMath::Clamp<int32>(TargetIndex, 0, LODLevel->Modules.Num());
1330       Вызывает LODLevel->Modules.InsertUninitialized(NewModuleIndex)
1331       Записывает в LODLevel->Modules[NewModuleIndex] значение Module
1333       Если (DraggedModules.Num() > 0)
1336         Цикл — for (int32 LODIndex = 1; LODIndex < TargetEmitter->LODLevels.Num(); LODIndex++)
1338           Объявляет — UParticleLODLevel* TargetEmitterLODLevel = TargetEmitter->GetLODLevel(LODIndex);
1339           Объявляет — UParticleModule* DraggedModule = DraggedModules[LODIndex];
1341           Вызывает TargetEmitterLODLevel->Modules.InsertUninitialized(NewModuleIndex)
1342           Записывает в TargetEmitterLODLevel->Modules[NewModuleIndex] значение DraggedModule
1347 Вызывает DraggedModules.Empty()
1349 Вызывает TargetEmitter->UpdateModuleLists()
1351 Вызывает ParticleSystem->PostEditChange()
1354 Если (bSetSelected)
1356   Вызывает SetSelectedModule(TargetEmitter, Module)
1359 Вызывает EndTransaction( Transaction )
1361 Вызывает ParticleSystem->MarkPackageDirty()
1363 Если (EmitterCanvas.IsValid())
1365   Вызывает EmitterCanvas->RefreshViewport()
1368 Возвращает true
```

<a id="sym-360640"></a>

## FCascade::CopyModuleToEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1371 · function

```
void FCascade::CopyModuleToEmitter(UParticleModule * pkSourceModule,UParticleEmitter * pkTargetEmitter,UParticleSystem * pkTargetSystem,int32 TargetIndex)
```

AST · строки 1371–1424

```
1373 Вызывает check(pkSourceModule)
1374 Вызывает check(pkTargetEmitter)
1375 Вызывает check(pkTargetSystem)
1377 Объявляет — int32 CurrLODIndex = GetCurrentlySelectedLODLevelIndex();
1378 Если (CurrLODIndex != 0)
1381   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("Cascade", "CascadeLODCopyError", "Must be on lowest LOD (0) to copy modules"))
1382   Завершает вызов без значения
1385 Объявляет — UObject* DupObject = StaticDuplicateObject(pkSourceModule, pkTargetSystem);
1386 Если (DupObject)
1388   Объявляет — UParticleModule* Module = Cast<UParticleModule>(DupObject);
1389   Записывает в Module->ModuleEditorColor значение FColor::MakeRandomColor()
1391   Объявляет — UParticleLODLevel* LODLevel;
1392   Объявляет — UParticleModule* DraggedModule = EmitterCanvas->GetViewportClient()->GetDraggedModule();
1393   Объявляет — TArray<UParticleModule*>& DraggedModules = EmitterCanvas->GetViewportClient()->GetDraggedModules();
1395   Если (DraggedModule == pkSourceModule)
1397     Записывает в DraggedModules[0] значение Module
1399     Цикл — for (int32 LODIndex = 1; LODIndex < pkTargetEmitter->LODLevels.Num(); LODIndex++)
1401       Записывает в LODLevel значение pkTargetEmitter->GetLODLevel(LODIndex)
1403       Объявляет — UParticleModule* CopySource = DraggedModules[LODIndex];
1404       Если (CopySource)
1406         Записывает в DupObject значение StaticDuplicateObject(CopySource, pkTargetSystem)
1407         Если (DupObject)
1409           Объявляет — UParticleModule* NewModule = Cast<UParticleModule>(DupObject);
1410           Записывает в NewModule->ModuleEditorColor значение Module->ModuleEditorColor
1411           Записывает в DraggedModules[LODIndex] значение NewModule
1414       Иначе
1416         Вызывает UE_LOGF(LogCascade, Warning, "Missing dragged module!")
1421   Записывает в LODLevel значение pkTargetEmitter->GetLODLevel(0)
1422   Вызывает InsertModule(Module, pkTargetEmitter, (TargetIndex != INDEX_NONE) ? TargetIndex : LODLevel->Modules.Num(), false)
```

<a id="sym-360641"></a>

## FCascade::GetToolkitFName

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1426 · function

```
FName FCascade::GetToolkitFName() const
```

Возвращает результат FName с аргументами "Cascade". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1426–1429

```
1428 Возвращает FName("Cascade")
```

<a id="sym-360642"></a>

## FCascade::GetBaseToolkitName

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1431 · function

```
FText FCascade::GetBaseToolkitName() const
```

Возвращает результат NSLOCTEXT с аргументами "Cascade", "AppLabel", "Cascade" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1431–1434

```
1433 Возвращает NSLOCTEXT("Cascade", "AppLabel", "Cascade" )
```

<a id="sym-360643"></a>

## FCascade::GetWorldCentricTabPrefix

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1436 · function

```
FString FCascade::GetWorldCentricTabPrefix() const
```

AST · строки 1436–1439

```
1438 Возвращает NSLOCTEXT("Cascade", "WorldCentricTabPrefix", "Cascade ").ToString()
```

<a id="sym-360644"></a>

## FCascade::GetWorldCentricTabColorScale

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1441 · function

```
FLinearColor FCascade::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1441–1444

```
1443 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-360645"></a>

## FCascade::SpawnTab

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1446 · function

```
TSharedRef<SDockTab> FCascade::SpawnTab(const FSpawnTabArgs & SpawnTabArgs,FName TabIdentifier)
```

AST · строки 1446–1505

```
1448 Если (TabIdentifier == FName(TEXT("Cascade_PreviewViewport")))
1450   Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label( NSLOCTEXT("Cascade", "CascadeViewportTitle", "Viewport")) [ PreviewViewport.ToSharedRef() ];
1456   Записывает в PreviewViewport->ParentTab значение SpawnedTab
1459   Вызывает ParticleSystemComponent->SetTemplate(ParticleSystem)
1461   Вызывает ParticleSystemComponent->InitializeSystem()
1462   Вызывает ParticleSystemComponent->ActivateSystem()
1465   Вызывает PreviewViewport->GetViewportClient()->SetPreviewCamera(ParticleSystem->ThumbnailAngle, ParticleSystem->ThumbnailDistance)
1466   Вызывает PreviewViewport->GetViewportClient()->SetViewLocationForOrbiting(FVector::ZeroVector)
1468   Возвращает SpawnedTab
1470 Иначе
1470   Если (TabIdentifier == FName(TEXT("Cascade_EmitterCanvas")))
1472     Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(NSLOCTEXT("Cascade", "CascadeGraphCanvasTitle", "Emitters")) [ EmitterCanvas.ToSharedRef() ];
1478     Записывает в EmitterCanvas->ParentTab значение SpawnedTab
1480     Возвращает SpawnedTab
1482   Иначе
1482     Если (TabIdentifier == FName(TEXT("Cascade_Properties")))
1484       Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(NSLOCTEXT("Cascade", "CascadePropertiesTitle", "Details")) [ Details.ToSharedRef() ];
1490       Возвращает SpawnedTab
1492     Иначе
1492       Если (TabIdentifier == FName(TEXT("Cascade_CurveEditor")))
1494         Возвращает SNew(SDockTab) .Label(NSLOCTEXT("Cascade", "CascadeCurveEditorTitle", "Curve Editor")) [ CurveEditor.ToSharedRef() ]
1500       Иначе
1502         Вызывает ensure(false)
1503         Возвращает SNew(SDockTab)
```

<a id="sym-360646"></a>

## FCascade::AddReferencedObjects

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1507 · function

```
void FCascade::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1507–1529

```
1509 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
1511   Вызывает PreviewViewport->GetViewportClient()->GetPreviewScene().AddReferencedObjects(Collector)
1514 Вызывает Collector.AddReferencedObject(ParticleSystem)
1515 Вызывает Collector.AddReferencedObject(ParticleSystemComponent)
1516 Вызывает Collector.AddReferencedObject(LocalVectorFieldPreviewComponent)
1517 Вызывает Collector.AddReferencedObject(EditorOptions)
1518 Вызывает Collector.AddReferencedObject(EditorConfig)
1519 Вызывает Collector.AddReferencedObject(SelectedModule)
1520 Вызывает Collector.AddReferencedObject(SelectedEmitter)
1521 Вызывает Collector.AddReferencedObject(CopyModule)
1522 Вызывает Collector.AddReferencedObject(CopyEmitter)
1523 Вызывает Collector.AddReferencedObject(CurveToReplace)
1525 Перебор — for (auto& Pair : EmitterToThumbnailMap)
1527   Вызывает Collector.AddReferencedObject(Pair.Value.Texture)
```

<a id="sym-360647"></a>

## FCascade::GetReferencerName

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1531 · function

```
FString FCascade::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCascade". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1531–1534

```
1533 Возвращает TEXT("FCascade")
```

<a id="sym-360648"></a>

## FCascade::Tick

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1536 · function

```
void FCascade::Tick(float DeltaTime)
```

AST · строки 1536–1683

```
1542 Если ( !PreviewViewport->HasJustTicked() )
1544   Завершает вызов без значения
1547 Вызывает PreviewViewport->ClearTickFlag()
1551 Объявляет — static const double ResetInterval = 0.5f;
1554 Записывает в DeltaTime значение FMath::Min<float>(DeltaTime, 0.040f)
1556 Объявляет — int32 DetailModeCVar = GetCachedScalabilityCVars().DetailMode;
1557 Если (GlobalDetailMode != DetailModeCVar)
1559   Записывает в GlobalDetailMode значение DetailModeCVar
1560   Вызывает OnDetailMode((EDetailMode)GlobalDetailMode)
1563 Объявляет — static float LastMemUpdateTime = 0.0f;
1564 Объявляет — bool bCurrentlySoloing = false;
1565 Если (ParticleSystem)
1567   Цикл — for (int32 EmitterIdx = 0; EmitterIdx < ParticleSystem->Emitters.Num(); EmitterIdx++)
1569     Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[EmitterIdx];
1570     Если (Emitter && (Emitter->bIsSoloing == true))
1572       Записывает в bCurrentlySoloing значение true
1573       Выходит из ближайшего цикла или switch — break;
1577   Обновляет LastMemUpdateTime операцией += с DeltaTime
1578   Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid() && LastMemUpdateTime > ParticleMemoryUpdateTime)
1581     Вызывает PreviewViewport->GetViewportClient()->UpdateMemoryInformation()
1582     Записывает в LastMemUpdateTime значение 0.0f
1587 Если (TimeScale > KINDA_SMALL_NUMBER)
1589   Вызывает check(ParticleSystem != NULL)
1590   Объявляет — const float fSaveUpdateDelta = ParticleSystem->UpdateTime_Delta;
1591   Если (TimeScale < 1.0f)
1593     Обновляет ParticleSystem->UpdateTime_Delta операцией *= с TimeScale
1596   Объявляет — float CurrDeltaTime = TimeScale * DeltaTime;
1598   Если (bIsToggleMotion == true)
1600     Обновляет AccumulatedMotionTime операцией += с CurrDeltaTime
1601     Объявляет — FVector Position;
1602     Записывает в Position.X значение MotionModeRadius * FMath::Sin(AccumulatedMotionTime)
1603     Записывает в Position.Y значение MotionModeRadius * FMath::Cos(AccumulatedMotionTime)
1604     Записывает в Position.Z значение 0.0f
1605     Вызывает ParticleSystemComponent->SetComponentToWorld(FTransform(Position))
1608   Если (ParticleSystemComponent->IsComponentTickEnabled())
1610     Вызывает ParticleSystemComponent->CascadeTickComponent(CurrDeltaTime, LEVELTICK_All)
1612   Вызывает ParticleSystemComponent->DoDeferredRenderUpdates_Concurrent()
1613   Объявляет — UWorld* World = PreviewViewport->GetViewportClient()->GetPreviewScene().GetWorld();
1614   Вызывает GetFXSystem()->Tick(World, CurrDeltaTime)
1615   Обновляет TotalTime операцией += с CurrDeltaTime
1616   Записывает в ParticleSystem->UpdateTime_Delta значение fSaveUpdateDelta
1619   Объявляет — FPhysScene* PhysScene = World->GetPhysicsScene();
1620   Объявляет — AWorldSettings * WorldSettings = World->GetWorldSettings();
1621   Вызывает check(WorldSettings)
1623   Вызывает World->SetupPhysicsTickFunctions(DeltaTime)
1624   Вызывает PhysScene->StartFrame()
1625   Вызывает PhysScene->WaitPhysScenes()
1626   Вызывает PhysScene->EndFrame()
1630 Если (SelectedModule && SelectedModule->IsA(UParticleModuleVectorFieldLocal::StaticClass()))
1632   Объявляет — UParticleModuleVectorFieldLocal* VectorFieldModule = (UParticleModuleVectorFieldLocal*)SelectedModule.Get();
1633   Записывает в LocalVectorFieldPreviewComponent->VectorField значение VectorFieldModule->VectorField
1634   Вызывает LocalVectorFieldPreviewComponent->SetRelativeLocation_Direct(VectorFieldModule->RelativeTranslation)
1635   Вызывает LocalVectorFieldPreviewComponent->SetRelativeRotation_Direct(VectorFieldModule->RelativeRotation)
1636   Вызывает LocalVectorFieldPreviewComponent->SetRelativeScale3D_Direct(VectorFieldModule->RelativeScale3D)
1637   Записывает в LocalVectorFieldPreviewComponent->Intensity значение VectorFieldModule->Intensity
1638   Вызывает LocalVectorFieldPreviewComponent->SetVisibleFlag(true)
1639   Записывает в LocalVectorFieldPreviewComponent->bHiddenInGame значение false
1640   Вызывает LocalVectorFieldPreviewComponent->ReregisterComponent()
1642 Иначе
1642   Если (LocalVectorFieldPreviewComponent->GetVisibleFlag())
1644     Вызывает LocalVectorFieldPreviewComponent->SetVisibleFlag(false)
1645     Вызывает LocalVectorFieldPreviewComponent->ReregisterComponent()
1649 Если (bIsToggleLoopSystem)
1651   Объявляет — UParticleSystemComponent* PartComp = ParticleSystemComponent;
1654   Если (bIsPendingReset)
1656     Если (TotalTime > ResetTime)
1658       Вызывает PartComp->ResetParticles()
1659       Вызывает PartComp->ActivateSystem()
1661       Записывает в bIsPendingReset значение false
1664   Иначе
1666     Если (PartComp->HasCompleted())
1668       Записывает в bIsPendingReset значение true
1669       Записывает в ResetTime значение TotalTime + ResetInterval
1674 Если (bCurrentlySoloing != bIsSoloing)
1676   Записывает в bIsSoloing значение bCurrentlySoloing
1678   Если (EmitterCanvas.IsValid())
1680     Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360649"></a>

## FCascade::GetStatId

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1685 · function

```
TStatId FCascade::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCascade, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1685–1688

```
1687 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCascade, STATGROUP_Tickables)
```

<a id="sym-360650"></a>

## FCascade::PostUndo

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1690 · function

```
void FCascade::PostUndo(bool bSuccess)
```

Передаёт управление ForceUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1690–1693

```
1692 Вызывает ForceUpdate()
```

<a id="sym-360651"></a>

## FCascade::GenerateAnimSpeedMenuContent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1695 · function

```
TSharedRef<SWidget> FCascade::GenerateAnimSpeedMenuContent(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 1695–1707

```
1697 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1698 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
1700 Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_100)
1701 Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_50)
1702 Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_25)
1703 Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_10)
1704 Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().AnimSpeed_1)
1706 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-360652"></a>

## FCascade::NotifyPostChange

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1709 · function

```
void FCascade::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 1709–1726

```
1711 Объявляет — FPropertyChangedEvent Event = PropertyChangedEvent;
1712 Если (SelectedModule)
1714   Вызывает SelectedModule->PostEditChangeProperty(Event)
1716 Иначе
1716   Если (SelectedEmitter)
1718     Вызывает SelectedEmitter->PostEditChangeProperty(Event)
1720   Иначе
1720     Если (ParticleSystem)
1722       Вызывает ParticleSystem->PostEditChangeProperty(Event)
1725 Вызывает OnRestartInLevel()
```

<a id="sym-360653"></a>

## FCascade::NotifyPreChange

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1728 · function

```
void FCascade::NotifyPreChange(FEditPropertyChain * PropertyChain)
```

AST · строки 1728–1800

```
1731 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "CascadePropertyChange", "Change Property");
1733 Вызывает BeginTransaction(Transaction)
1734 Вызывает ModifyParticleSystem()
1736 Записывает в CurveToReplace значение NULL
1739 Объявляет — FObjectPropertyBase* ObjProp = CastField<FObjectPropertyBase>(PropertyChain->GetActiveNode()->GetValue());
1740 Если (ObjProp && (ObjProp->PropertyClass->IsChildOf(UDistributionFloat::StaticClass()) || ObjProp->PropertyClass->IsChildOf(UDistributionVector::StaticClass())) )
1745   Объявляет — UParticleModuleParameterDynamic* DynParamModule = Cast<UParticleModuleParameterDynamic>(SelectedModule);
1746   Если (DynParamModule)
1749     Вызывает DynParamModule->GetCurveObjects(DynParamCurves)
1751   Иначе
1753     Объявляет — UObject* EditedObject = NULL;
1754     Если (SelectedModule)
1756       Записывает в EditedObject значение SelectedModule
1758     Иначе
1760       Записывает в EditedObject значение SelectedEmitter
1764     Объявляет — void* BaseObject = EditedObject;
1765     Цикл — for (FEditPropertyChain::TIterator It(PropertyChain->GetHead()); It; ++It)
1768       Если (*It == ObjProp)
1770         Выходит из ближайшего цикла или switch — break;
1773       Записывает в BaseObject значение It->ContainerPtrToValuePtr<void>(BaseObject)
1776       Объявляет — FObjectPropertyBase* ObjectPropertyBase = CastField<FObjectPropertyBase>(*It);
1777       Если (ObjectPropertyBase)
1779         Записывает в BaseObject значение ObjectPropertyBase->GetObjectPropertyValue(BaseObject)
1783     Объявляет — UObject* ObjPtr = ObjProp->GetObjectPropertyValue(ObjProp->ContainerPtrToValuePtr<void>(BaseObject));
1784     Записывает в CurveToReplace значение ObjPtr
1788 Если (SelectedModule)
1790   Если (PropertyChain->GetActiveNode()->GetValue()->GetName() == TEXT("InterpolationMethod"))
1792     Объявляет — UParticleModuleRequired* ReqMod = Cast<UParticleModuleRequired>(SelectedModule);
1793     Если (ReqMod)
1795       Записывает в PreviousInterpolationMethod значение (EParticleSubUVInterpMethod)(ReqMod->InterpolationMethod)
```

<a id="sym-360654"></a>

## FCascade::NotifyPostChange

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1802 · function

```
void FCascade::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyChain)
```

AST · строки 1802–1983

```
1804 Объявляет — UParticleModuleParameterDynamic* DynParamModule = Cast<UParticleModuleParameterDynamic>(SelectedModule);
1805 Если (DynParamModule)
1807   Если (DynParamCurves.Num() > 0)
1810     Объявляет — TArray<FParticleCurvePair> DPCurves;
1811     Вызывает DynParamModule->GetCurveObjects(DPCurves)
1813     Вызывает check(DPCurves.Num() == DynParamCurves.Num())
1814     Цикл — for (int32 CurveIndex = 0; CurveIndex < DynParamCurves.Num(); CurveIndex++)
1816       Объявляет — UObject* OldCurve = DynParamCurves[CurveIndex].CurveObject;
1817       Объявляет — UObject* NewCurve = DPCurves[CurveIndex].CurveObject;
1818       Если (OldCurve != NewCurve)
1820         Вызывает ParticleSystem->CurveEdSetup->ReplaceCurve(OldCurve, NewCurve)
1821         Вызывает CurveEditor->CurveChanged()
1824     Вызывает DynParamCurves.Empty()
1828 Если (CurveToReplace)
1831   Объявляет — FObjectPropertyBase* ObjProp = CastField<FObjectPropertyBase>(PropertyChain->GetActiveNode()->GetValue());
1832   Вызывает check(ObjProp)
1833   Вызывает check(ObjProp->PropertyClass->IsChildOf(UDistributionFloat::StaticClass()) || ObjProp->PropertyClass->IsChildOf(UDistributionVector::StaticClass()))
1835   Объявляет — UObject* EditedObject = NULL;
1836   Если (SelectedModule)
1838     Записывает в EditedObject значение SelectedModule
1840   Иначе
1842     Записывает в EditedObject значение SelectedEmitter
1846   Объявляет — void* BaseObject = EditedObject;
1847   Цикл — for (FEditPropertyChain::TIterator It(PropertyChain->GetHead()); It; ++It)
1850     Если (*It == ObjProp)
1852       Выходит из ближайшего цикла или switch — break;
1855     Записывает в BaseObject значение It->ContainerPtrToValuePtr<void>(BaseObject)
1858     Объявляет — FObjectPropertyBase* ObjectPropertyBase = CastField<FObjectPropertyBase>(*It);
1859     Если (ObjectPropertyBase)
1861       Записывает в BaseObject значение ObjectPropertyBase->GetObjectPropertyValue(BaseObject)
1865   Объявляет — UObject* NewCurve = ObjProp->GetObjectPropertyValue(ObjProp->ContainerPtrToValuePtr<void>(BaseObject));
1867   Если (NewCurve)
1869     Вызывает ParticleSystem->CurveEdSetup->ReplaceCurve(CurveToReplace, NewCurve)
1870     Вызывает CurveEditor->CurveChanged()
1874 Если (SelectedModule || SelectedEmitter)
1876   Если (PropertyChain->GetActiveNode()->GetValue()->GetName() == TEXT("InterpolationMethod"))
1878     Объявляет — UParticleModuleRequired* ReqMod = Cast<UParticleModuleRequired>(SelectedModule);
1879     Если (ReqMod && SelectedEmitter)
1881       Если (ReqMod->InterpolationMethod != PreviousInterpolationMethod)
1883         Объявляет — int32 CurrentLODLevel = GetCurrentlySelectedLODLevelIndex();
1884         Если (CurrentLODLevel == 0)
1888           Цикл — for (int32 LODIndex = 1; LODIndex < SelectedEmitter->LODLevels.Num(); LODIndex++)
1890             Объявляет — UParticleLODLevel* CheckLOD = SelectedEmitter->LODLevels[LODIndex];
1891             Если (CheckLOD)
1893               Объявляет — UParticleModuleRequired* CheckReq = CheckLOD->RequiredModule;
1894               Если (CheckReq)
1896                 Если (ReqMod->InterpolationMethod == PSUVIM_None)
1898                   Записывает в CheckReq->InterpolationMethod значение PSUVIM_None
1900                 Иначе
1902                   Если (CheckReq->InterpolationMethod == PSUVIM_None)
1904                     Записывает в CheckReq->InterpolationMethod значение ReqMod->InterpolationMethod
1911         Иначе
1915           Объявляет — UParticleLODLevel* CheckLOD = SelectedEmitter->LODLevels[0];
1916           Если (CheckLOD)
1918             Объявляет — bool bWarn = false;
1919             Объявляет — UParticleModuleRequired* CheckReq = CheckLOD->RequiredModule;
1920             Если (CheckReq)
1922               Если (ReqMod->InterpolationMethod == PSUVIM_None)
1924                 Если (CheckReq->InterpolationMethod != PSUVIM_None)
1926                   Записывает в ReqMod->InterpolationMethod значение PreviousInterpolationMethod
1927                   Записывает в bWarn значение true
1930               Иначе
1932                 Если (CheckReq->InterpolationMethod == PSUVIM_None)
1934                   Записывает в ReqMod->InterpolationMethod значение PreviousInterpolationMethod
1935                   Записывает в bWarn значение true
1940             Если (bWarn == true)
1942               Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Cascade_InterpolationMethodLODWarning", "Unable to change InterpolationMethod due to LOD level 0 setting."))
1950   Объявляет — FPropertyChangedEvent PropertyEvent(PropertyChain->GetActiveNode()->GetValue());
1951   Вызывает ParticleSystem->PostEditChangeProperty(PropertyEvent)
1953   Если (SelectedModule)
1955     Если (SelectedModule->IsDisplayedInCurveEd(CurveEditor->GetEdSetup()))
1957       Объявляет — TArray<FParticleCurvePair> Curves;
1958       Вызывает SelectedModule->GetCurveObjects(Curves)
1960       Цикл — for (int32 i=0; i<Curves.Num(); i++)
1962         Вызывает CurveEditor->GetEdSetup()->ChangeCurveColor(Curves[i].CurveObject, SelectedModule->ModuleEditorColor)
1968 Записывает в ParticleSystem->ThumbnailImageOutOfDate значение true
1971 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "CascadePropertyChange", "Change Property");
1973 Вызывает check(bTransactionInProgress)
1974 Вызывает EndTransaction( Transaction )
1976 Вызывает CurveEditor->CurveChanged()
1977 Если (EmitterCanvas.IsValid())
1979   Вызывает EmitterCanvas->RefreshViewport()
1982 Вызывает OnRestartInLevel()
```

<a id="sym-360655"></a>

## FCascade::PreEditCurve

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 1986 · function

```
void FCascade::PreEditCurve(TArray<UObject * > CurvesAboutToChange)
```

AST · строки 1986–2012

```
1988 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Mouse)
1991 Вызывает BeginTransaction( NSLOCTEXT("UnrealEd", "EditCurve", "Edit Curve") )
1992 Вызывает ModifyParticleSystem()
1993 Вызывает ModifySelectedObjects()
1996 Цикл — for (int32 i = 0; i < CurvesAboutToChange.Num(); i++)
1999   Объявляет — UDistributionFloat* DistFloat = Cast<UDistributionFloat>(CurvesAboutToChange[i]);
2000   Если (DistFloat)
2002     Вызывает DistFloat->SetFlags(RF_Transactional)
2003     Вызывает DistFloat->Modify()
2005   Объявляет — UDistributionVector* DistVector = Cast<UDistributionVector>(CurvesAboutToChange[i]);
2006   Если (DistVector)
2008     Вызывает DistVector->SetFlags(RF_Transactional)
2009     Вызывает DistVector->Modify()
```

<a id="sym-360656"></a>

## FCascade::PostEditCurve

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2014 · function

```
void FCascade::PostEditCurve()
```

AST · строки 2014–2020

```
2016 Вызывает ParticleSystem->BuildEmitters()
2019 Вызывает EndTransaction( NSLOCTEXT("UnrealEd", "EditCurve", "Edit Curve") )
```

<a id="sym-360657"></a>

## FCascade::MovedKey

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2022 · function

```
void FCascade::MovedKey()
```

AST · строки 2022–2024

```
2023 Пустое тело функции.
```

<a id="sym-360658"></a>

## FCascade::DesireUndo

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2026 · function

```
void FCascade::DesireUndo()
```

Передаёт управление OnUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2026–2029

```
2028 Вызывает OnUndo()
```

<a id="sym-360659"></a>

## FCascade::DesireRedo

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2031 · function

```
void FCascade::DesireRedo()
```

Передаёт управление OnRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2031–2034

```
2033 Вызывает OnRedo()
```

<a id="sym-360660"></a>

## FCascade::CreateInternalWidgets

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2036 · function

```
void FCascade::CreateInternalWidgets()
```

AST · строки 2036–2061

```
2038 Записывает в PreviewViewport значение SNew(SCascadePreviewViewport) .Cascade(SharedThis(this))
2042 Записывает в EmitterCanvas значение SNew(SCascadeEmitterCanvas) .Cascade(SharedThis(this))
2046 Объявляет — FDetailsViewArgs Args;
2047 Записывает в Args.bHideSelectionTip значение true
2048 Записывает в Args.NotifyHook значение this
2050 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
2051 Записывает в Details значение PropertyModule.CreateDetailView(Args)
2052 Вызывает Details->SetObject( ParticleSystem )
2054 Если (!ParticleSystem->CurveEdSetup)
2056   Записывает в ParticleSystem->CurveEdSetup значение NewObject<UInterpCurveEdSetup>(ParticleSystem, NAME_None, RF_Transactional)
2059 Объявляет — IDistributionCurveEditorModule* CurveEditorModule = &FModuleManager::LoadModuleChecked<IDistributionCurveEditorModule>( "DistCurveEditor" );
2060 Записывает в CurveEditor значение CurveEditorModule->CreateCurveEditorWidget(ParticleSystem->CurveEdSetup, this)
```

<a id="sym-360661"></a>

## FCascade::ExtendToolbar

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2064 · function

```
void FCascade::ExtendToolbar()
```

AST · строки 2064–2166

```
2066 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, TSharedRef< FUICommandList > ToolkitCommands, TSharedRef<SWidget> CurrentLOD) { ToolbarBuilder.BeginSection("CascadeRestart"); { ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().RestartSimulation); ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().RestartInLevel); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("CascadeHistory"); { ToolbarBuilder.AddToolBarButton(FGenericCommands::Get().Undo, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon( FAppStyle::GetAppStyleSetName(), TEXT("Cascade.Undo") ) ); ToolbarBuilder.AddToolBarButton(FGenericCommands::Get().Redo, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon( FAppStyle::GetAppStyleSetName(), TEXT("Cascade.Redo") ) ); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("CascadeThumbnail"); { ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().SaveThumbnailImage); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("CascadePreviewOptions"); { ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().ToggleBounds); ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateStatic(&FCascade::GenerateBoundsMenuContent, ToolkitCommands), LOCTEXT( "BoundsMenuCombo_Label", "Bounds Options" ), LOCTEXT( "BoundsMenuCombo_ToolTip", "Bounds options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Cascade.ToggleBounds"), true ); ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().ToggleOriginAxis); ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().CascadeBackgroundColor); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("CascadeLOD"); { ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().RegenerateLowestLODDuplicatingHighest); ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().RegenerateLowestLOD); ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().JumpToLowestLOD); ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().JumpToLowerLOD); ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().AddLODBeforeCurrent); ToolbarBuilder.AddSeparator(); // Show the current and total LODs between the buttons for clearer messaging to the user ToolbarBuilder.AddWidget(CurrentLOD); ToolbarBuilder.AddSeparator(); ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().AddLODAfterCurrent); ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().JumpToHigherLOD); ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().JumpToHighestLOD); ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().DeleteLOD); } ToolbarBuilder.EndSection(); } }
2128 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
2130 Объявляет — TSharedRef<SWidget> CurrentLOD = SNew(SBox) [ SNew(SHorizontalBox) .AddMetaData<FTagMetaData>(TEXT("Cascade.LODBOx")) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CurrentLOD", "LOD: ")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(0) .MaxValue(this, &FCascade::GetMaxLOD) .MinSliderValue(0) .MaxSliderValue(this, &FCascade::GetMaxLOD) .Value(this, &FCascade::GetCurrentLOD) .OnValueChanged(this, &FCascade::OnCurrentLODChanged) ] ];
2155 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic( &Local::FillToolbar, ToolkitCommands, CurrentLOD ) )
2162 Вызывает AddToolbarExtender(ToolbarExtender)
2164 Объявляет — ICascadeModule* CascadeModule = &FModuleManager::LoadModuleChecked<ICascadeModule>( "Cascade" );
2165 Вызывает AddToolbarExtender(CascadeModule->GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-360662"></a>

## FCascade::ExtendToolbar::Local::FillToolbar

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2068 · function

```
void FCascade::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,TSharedRef<FUICommandList> ToolkitCommands,TSharedRef<SWidget> CurrentLOD)
```

AST · строки 2068–2125

```
2070 Вызывает ToolbarBuilder.BeginSection("CascadeRestart")
2072 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().RestartSimulation)
2073 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().RestartInLevel)
2075 Вызывает ToolbarBuilder.EndSection()
2077 Вызывает ToolbarBuilder.BeginSection("CascadeHistory")
2079 Вызывает ToolbarBuilder.AddToolBarButton(FGenericCommands::Get().Undo, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon( FAppStyle::GetAppStyleSetName(), TEXT("Cascade.Undo") ) )
2080 Вызывает ToolbarBuilder.AddToolBarButton(FGenericCommands::Get().Redo, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon( FAppStyle::GetAppStyleSetName(), TEXT("Cascade.Redo") ) )
2082 Вызывает ToolbarBuilder.EndSection()
2084 Вызывает ToolbarBuilder.BeginSection("CascadeThumbnail")
2086 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().SaveThumbnailImage)
2088 Вызывает ToolbarBuilder.EndSection()
2090 Вызывает ToolbarBuilder.BeginSection("CascadePreviewOptions")
2092 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().ToggleBounds)
2093 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateStatic(&FCascade::GenerateBoundsMenuContent, ToolkitCommands), LOCTEXT( "BoundsMenuCombo_Label", "Bounds Options" ), LOCTEXT( "BoundsMenuCombo_ToolTip", "Bounds options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Cascade.ToggleBounds"), true )
2101 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().ToggleOriginAxis)
2102 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().CascadeBackgroundColor)
2104 Вызывает ToolbarBuilder.EndSection()
2106 Вызывает ToolbarBuilder.BeginSection("CascadeLOD")
2108 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().RegenerateLowestLODDuplicatingHighest)
2109 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().RegenerateLowestLOD)
2110 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().JumpToLowestLOD)
2111 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().JumpToLowerLOD)
2112 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().AddLODBeforeCurrent)
2113 Вызывает ToolbarBuilder.AddSeparator()
2116 Вызывает ToolbarBuilder.AddWidget(CurrentLOD)
2118 Вызывает ToolbarBuilder.AddSeparator()
2119 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().AddLODAfterCurrent)
2120 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().JumpToHigherLOD)
2121 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().JumpToHighestLOD)
2122 Вызывает ToolbarBuilder.AddToolBarButton(FCascadeCommands::Get().DeleteLOD)
2124 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-360663"></a>

## FCascade::BindCommands

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2169 · function

```
void FCascade::BindCommands()
```

AST · строки 2169–2546

```
2171 Объявляет — const FCascadeCommands& Commands = FCascadeCommands::Get();
2173 Вызывает ToolkitCommands->MapAction( Commands.ToggleOriginAxis, FExecuteAction::CreateSP(this, &FCascade::OnViewOriginAxis), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewOriginAxisChecked))
2179 Вызывает ToolkitCommands->MapAction( Commands.View_ParticleCounts, FExecuteAction::CreateSP(this, &FCascade::OnViewParticleCounts), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewParticleCountsChecked))
2185 Вызывает ToolkitCommands->MapAction( Commands.View_ParticleEventCounts, FExecuteAction::CreateSP(this, &FCascade::OnViewParticleEventCounts), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewParticleEventCountsChecked))
2191 Вызывает ToolkitCommands->MapAction( Commands.View_ParticleTimes, FExecuteAction::CreateSP(this, &FCascade::OnViewParticleTimes), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewParticleTimesChecked))
2197 Вызывает ToolkitCommands->MapAction( Commands.View_ParticleMemory, FExecuteAction::CreateSP(this, &FCascade::OnViewParticleMemory), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewParticleMemoryChecked))
2203 Вызывает ToolkitCommands->MapAction( Commands.View_SystemCompleted, FExecuteAction::CreateSP(this, &FCascade::OnViewSystemCompleted), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewSystemCompletedChecked))
2209 Вызывает ToolkitCommands->MapAction( Commands.View_EmitterTickTimes, FExecuteAction::CreateSP(this, &FCascade::OnViewEmitterTickTimes), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewEmitterTickTimesChecked))
2215 Вызывает ToolkitCommands->MapAction( Commands.ToggleGeometry, FExecuteAction::CreateSP(this, &FCascade::OnViewGeometry), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewGeometryChecked))
2221 Вызывает ToolkitCommands->MapAction( Commands.ToggleGeometry_Properties, FExecuteAction::CreateSP(this, &FCascade::OnViewGeometryProperties))
2225 Вызывает ToolkitCommands->MapAction( Commands.ToggleLocalVectorFields, FExecuteAction::CreateSP(this, &FCascade::OnViewLocalVectorFields), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewLocalVectorFieldsChecked))
2231 Вызывает ToolkitCommands->MapAction( Commands.RestartSimulation, FExecuteAction::CreateSP(this, &FCascade::OnRestartSimulation))
2235 Вызывает ToolkitCommands->MapAction( Commands.RestartInLevel, FExecuteAction::CreateSP(this, &FCascade::OnRestartInLevel))
2239 Вызывает ToolkitCommands->MapAction( Commands.SaveThumbnailImage, FExecuteAction::CreateSP(this, &FCascade::OnSaveThumbnailImage))
2243 Вызывает ToolkitCommands->MapAction( Commands.ToggleOrbitMode, FExecuteAction::CreateSP(this, &FCascade::OnToggleOrbitMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsToggleOrbitModeChecked))
2249 Вызывает ToolkitCommands->MapAction( Commands.ToggleMotion, FExecuteAction::CreateSP(this, &FCascade::OnToggleMotion), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsToggleMotionChecked))
2255 Вызывает ToolkitCommands->MapAction( Commands.SetMotionRadius, FExecuteAction::CreateSP(this, &FCascade::OnSetMotionRadius))
2259 Вызывает ToolkitCommands->MapAction( Commands.ViewMode_Wireframe, FExecuteAction::CreateSP(this, &FCascade::OnViewMode, VMI_Wireframe), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewModeChecked, VMI_Wireframe))
2265 Вызывает ToolkitCommands->MapAction( Commands.ViewMode_Unlit, FExecuteAction::CreateSP(this, &FCascade::OnViewMode, VMI_Unlit), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewModeChecked, VMI_Unlit))
2271 Вызывает ToolkitCommands->MapAction( Commands.ViewMode_Lit, FExecuteAction::CreateSP(this, &FCascade::OnViewMode, VMI_Lit), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewModeChecked, VMI_Lit))
2277 Вызывает ToolkitCommands->MapAction( Commands.ViewMode_ShaderComplexity, FExecuteAction::CreateSP(this, &FCascade::OnViewMode, VMI_ShaderComplexity), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsViewModeChecked, VMI_ShaderComplexity))
2283 Вызывает ToolkitCommands->MapAction( Commands.ToggleBounds, FExecuteAction::CreateSP(this, &FCascade::OnToggleBounds), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsToggleBoundsChecked))
2289 Вызывает ToolkitCommands->MapAction( Commands.ToggleBounds_SetFixedBounds, FExecuteAction::CreateSP(this, &FCascade::OnToggleBoundsSetFixedBounds))
2293 Вызывает ToolkitCommands->MapAction( Commands.TogglePostProcess, FExecuteAction::CreateSP(this, &FCascade::OnTogglePostProcess), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsTogglePostProcessChecked))
2299 Вызывает ToolkitCommands->MapAction( Commands.ToggleGrid, FExecuteAction::CreateSP(this, &FCascade::OnToggleGrid), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsToggleGridChecked))
2305 Вызывает ToolkitCommands->MapAction( Commands.CascadePlay, FExecuteAction::CreateSP(this, &FCascade::OnPlay), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsPlayChecked))
2311 Вызывает ToolkitCommands->MapAction( Commands.AnimSpeed_100, FExecuteAction::CreateSP(this, &FCascade::OnAnimSpeed, 1.0f), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsAnimSpeedChecked, 1.0f))
2317 Вызывает ToolkitCommands->MapAction( Commands.AnimSpeed_50, FExecuteAction::CreateSP(this, &FCascade::OnAnimSpeed, 0.5f), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsAnimSpeedChecked, 0.5f))
2323 Вызывает ToolkitCommands->MapAction( Commands.AnimSpeed_25, FExecuteAction::CreateSP(this, &FCascade::OnAnimSpeed, 0.25f), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsAnimSpeedChecked, 0.25f))
2329 Вызывает ToolkitCommands->MapAction( Commands.AnimSpeed_10, FExecuteAction::CreateSP(this, &FCascade::OnAnimSpeed, 0.1f), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsAnimSpeedChecked, 0.1f))
2335 Вызывает ToolkitCommands->MapAction( Commands.AnimSpeed_1, FExecuteAction::CreateSP(this, &FCascade::OnAnimSpeed, 0.01f), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsAnimSpeedChecked, 0.01f))
2341 Вызывает ToolkitCommands->MapAction( Commands.ToggleLoopSystem, FExecuteAction::CreateSP(this, &FCascade::OnToggleLoopSystem), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsToggleLoopSystemChecked))
2347 Вызывает ToolkitCommands->MapAction( Commands.ToggleRealtime, FExecuteAction::CreateSP(this, &FCascade::OnToggleRealtime), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsToggleRealtimeChecked))
2353 Вызывает ToolkitCommands->MapAction( Commands.CascadeBackgroundColor, FExecuteAction::CreateSP(this, &FCascade::OnBackgroundColor))
2357 Вызывает ToolkitCommands->MapAction( Commands.ToggleWireframeSphere, FExecuteAction::CreateSP(this, &FCascade::OnToggleWireframeSphere), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsToggleWireframeSphereChecked))
2363 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Undo, FExecuteAction::CreateSP(this, &FCascade::OnUndo))
2367 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Redo, FExecuteAction::CreateSP(this, &FCascade::OnRedo))
2371 Вызывает ToolkitCommands->MapAction( Commands.DetailMode_Low, FExecuteAction::CreateSP(this, &FCascade::OnDetailMode, DM_Low), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsDetailModeChecked, DM_Low))
2377 Вызывает ToolkitCommands->MapAction( Commands.DetailMode_Medium, FExecuteAction::CreateSP(this, &FCascade::OnDetailMode, DM_Medium), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsDetailModeChecked, DM_Medium))
2383 Вызывает ToolkitCommands->MapAction( Commands.DetailMode_High, FExecuteAction::CreateSP(this, &FCascade::OnDetailMode, DM_High), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsDetailModeChecked, DM_High))
2389 Вызывает ToolkitCommands->MapAction( Commands.DetailMode_Epic, FExecuteAction::CreateSP(this, &FCascade::OnDetailMode, DM_Epic), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsDetailModeChecked, DM_Epic))
2395 Вызывает ToolkitCommands->MapAction( Commands.Significance_Critical, FExecuteAction::CreateSP(this, &FCascade::OnSignificance, EParticleSignificanceLevel::Critical), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsSignificanceChecked, EParticleSignificanceLevel::Critical))
2401 Вызывает ToolkitCommands->MapAction( Commands.Significance_High, FExecuteAction::CreateSP(this, &FCascade::OnSignificance, EParticleSignificanceLevel::High), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsSignificanceChecked, EParticleSignificanceLevel::High))
2407 Вызывает ToolkitCommands->MapAction( Commands.Significance_Medium, FExecuteAction::CreateSP(this, &FCascade::OnSignificance, EParticleSignificanceLevel::Medium), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsSignificanceChecked, EParticleSignificanceLevel::Medium))
2413 Вызывает ToolkitCommands->MapAction( Commands.Significance_Low, FExecuteAction::CreateSP(this, &FCascade::OnSignificance, EParticleSignificanceLevel::Low), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCascade::IsSignificanceChecked, EParticleSignificanceLevel::Low))
2419 Вызывает ToolkitCommands->MapAction( Commands.RegenerateLowestLODDuplicatingHighest, FExecuteAction::CreateSP(this, &FCascade::OnRegenerateLowestLODDuplicatingHighest))
2423 Вызывает ToolkitCommands->MapAction( Commands.RegenerateLowestLOD, FExecuteAction::CreateSP(this, &FCascade::OnRegenerateLowestLOD))
2427 Вызывает ToolkitCommands->MapAction( Commands.JumpToHighestLOD, FExecuteAction::CreateSP(this, &FCascade::OnJumpToHighestLOD))
2431 Вызывает ToolkitCommands->MapAction( Commands.JumpToHigherLOD, FExecuteAction::CreateSP(this, &FCascade::OnJumpToHigherLOD))
2435 Вызывает ToolkitCommands->MapAction( Commands.AddLODBeforeCurrent, FExecuteAction::CreateSP(this, &FCascade::OnAddLODBeforeCurrent))
2439 Вызывает ToolkitCommands->MapAction( Commands.AddLODAfterCurrent, FExecuteAction::CreateSP(this, &FCascade::OnAddLODAfterCurrent))
2443 Вызывает ToolkitCommands->MapAction( Commands.JumpToLowerLOD, FExecuteAction::CreateSP(this, &FCascade::OnJumpToLowerLOD))
2447 Вызывает ToolkitCommands->MapAction( Commands.JumpToLowestLOD, FExecuteAction::CreateSP(this, &FCascade::OnJumpToLowestLOD))
2451 Вызывает ToolkitCommands->MapAction( Commands.DeleteLOD, FExecuteAction::CreateSP(this, &FCascade::OnDeleteLOD))
2455 Вызывает ToolkitCommands->MapAction( Commands.JumpToLOD0, FExecuteAction::CreateSP(this, &FCascade::OnJumpToLODIndex, 0))
2459 Вызывает ToolkitCommands->MapAction( Commands.JumpToLOD1, FExecuteAction::CreateSP(this, &FCascade::OnJumpToLODIndex, 1))
2463 Вызывает ToolkitCommands->MapAction( Commands.JumpToLOD2, FExecuteAction::CreateSP(this, &FCascade::OnJumpToLODIndex, 2))
2467 Вызывает ToolkitCommands->MapAction( Commands.JumpToLOD3, FExecuteAction::CreateSP(this, &FCascade::OnJumpToLODIndex, 3))
2471 Вызывает ToolkitCommands->MapAction( Commands.DeleteModule, FExecuteAction::CreateSP(this, &FCascade::OnDeleteModule, true))
2475 Вызывает ToolkitCommands->MapAction( Commands.RefreshModule, FExecuteAction::CreateSP(this, &FCascade::OnRefreshModule))
2479 Вызывает ToolkitCommands->MapAction( Commands.SyncMaterial, FExecuteAction::CreateSP(this, &FCascade::OnSyncMaterial))
2483 Вызывает ToolkitCommands->MapAction( Commands.UseMaterial, FExecuteAction::CreateSP(this, &FCascade::OnUseMaterial))
2487 Вызывает ToolkitCommands->MapAction( Commands.DupeFromHigher, FExecuteAction::CreateSP(this, &FCascade::OnDupeFromHigher))
2491 Вызывает ToolkitCommands->MapAction( Commands.ShareFromHigher, FExecuteAction::CreateSP(this, &FCascade::OnShareFromHigher))
2495 Вызывает ToolkitCommands->MapAction( Commands.DupeFromHighest, FExecuteAction::CreateSP(this, &FCascade::OnDupeFromHighest))
2499 Вызывает ToolkitCommands->MapAction( Commands.SetRandomSeed, FExecuteAction::CreateSP(this, &FCascade::OnSetRandomSeed))
2503 Вызывает ToolkitCommands->MapAction( Commands.ConvertToSeeded, FExecuteAction::CreateSP(this, &FCascade::OnConvertToSeeded))
2507 Вызывает ToolkitCommands->MapAction( Commands.RenameEmitter, FExecuteAction::CreateSP(this, &FCascade::OnRenameEmitter))
2511 Вызывает ToolkitCommands->MapAction( Commands.DuplicateEmitter, FExecuteAction::CreateSP(this, &FCascade::OnDuplicateEmitter, false))
2515 Вызывает ToolkitCommands->MapAction( Commands.DuplicateShareEmitter, FExecuteAction::CreateSP(this, &FCascade::OnDuplicateEmitter, true))
2519 Вызывает ToolkitCommands->MapAction( Commands.DeleteEmitter, FExecuteAction::CreateSP(this, &FCascade::OnDeleteEmitter))
2523 Вызывает ToolkitCommands->MapAction( Commands.ExportEmitter, FExecuteAction::CreateSP(this, &FCascade::OnExportEmitter))
2527 Вызывает ToolkitCommands->MapAction( Commands.ExportAllEmitters, FExecuteAction::CreateSP(this, &FCascade::OnExportAll))
2531 Вызывает ToolkitCommands->MapAction( Commands.SelectParticleSystem, FExecuteAction::CreateSP(this, &FCascade::OnSelectParticleSystem))
2535 Вызывает ToolkitCommands->MapAction( Commands.NewEmitterBefore, FExecuteAction::CreateSP(this, &FCascade::OnNewEmitterBefore))
2539 Вызывает ToolkitCommands->MapAction( Commands.NewEmitterAfter, FExecuteAction::CreateSP(this, &FCascade::OnNewEmitterAfter))
2543 Вызывает ToolkitCommands->MapAction( Commands.RemoveDuplicateModules, FExecuteAction::CreateSP(this, &FCascade::OnRemoveDuplicateModules))
```

<a id="sym-360664"></a>

## FCascade::InitParticleModuleClasses

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2548 · function

```
void FCascade::InitParticleModuleClasses()
```

AST · строки 2548–2570

```
2550 Если (bParticleModuleClassesInitialized)
2551   Завершает вызов без значения
2553 Цикл — for(TObjectIterator<UClass> It; It; ++It)
2556   Если (It->IsChildOf(UParticleModule::StaticClass()))
2558     Если (!(It->HasAnyClassFlags(CLASS_Abstract)))
2560       Вызывает ParticleModuleClasses.Add(*It)
2562     Иначе
2564       Вызывает ParticleModuleBaseClasses.Add(*It)
2569 Записывает в bParticleModuleClassesInitialized значение true
```

<a id="sym-360665"></a>

## FCascade::GetMaxLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2572 · function

```
TOptional<int32> FCascade::GetMaxLOD() const
```

AST · строки 2572–2576

```
2574 Объявляет — int32 LODCount = ParticleSystem ? (ParticleSystem->Emitters.Num() > 0) ? (ParticleSystem->Emitters[0]->LODLevels.Num() > 0 ) ? ParticleSystem->Emitters[0]->LODLevels.Num() - 1 : 0 : 0 : 0;
2575 Возвращает LODCount
```

<a id="sym-360666"></a>

## FCascade::GetCurrentLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2578 · function

```
TOptional<int32> FCascade::GetCurrentLOD() const
```

AST · строки 2578–2581

```
2580 Возвращает CurrentLODIdx
```

<a id="sym-360667"></a>

## FCascade::OnCurrentLODChanged

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2583 · function

```
void FCascade::OnCurrentLODChanged(int32 NewLOD)
```

AST · строки 2583–2596

```
2585 Вызывает SetLODValue(NewLOD)
2587 Если (PreviewViewport.IsValid())
2589   Вызывает PreviewViewport->RefreshViewport()
2592 Если (EmitterCanvas.IsValid())
2594   Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360668"></a>

## FCascade::MotionRadiusCommitted

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2598 · function

```
void FCascade::MotionRadiusCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

AST · строки 2598–2606

```
2600 Если (CommitInfo == ETextCommit::OnEnter)
2602   Записывает в MotionModeRadius значение atof(TCHAR_TO_ANSI( *CommentText.ToString() ))
2605 Вызывает CloseEntryPopup()
```

<a id="sym-360669"></a>

## FCascade::SphereRadiusCommitted

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2608 · function

```
void FCascade::SphereRadiusCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

AST · строки 2608–2617

```
2610 Если (CommitInfo == ETextCommit::OnEnter)
2612   Записывает в PreviewViewport->GetViewportClient()->GetWireSphereRadius() значение atof(TCHAR_TO_ANSI(*CommentText.ToString()))
2613   Вызывает ToggleDrawOption(FCascadeEdPreviewViewportClient::WireSphere)
2616 Вызывает CloseEntryPopup()
```

<a id="sym-360670"></a>

## FCascade::EmitterNameCommitted

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2619 · function

```
void FCascade::EmitterNameCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

AST · строки 2619–2646

```
2621 Если ((CommitInfo == ETextCommit::OnEnter) && SelectedEmitter)
2623   Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "EmitterRename", "Rename Emitter");
2625   Вызывает BeginTransaction( Transaction )
2627   Вызывает ParticleSystem->PreEditChange(NULL)
2628   Вызывает ParticleSystemComponent->PreEditChange(NULL)
2630   Вызывает SelectedEmitter->Modify()
2631   Вызывает SelectedEmitter->SetEmitterName( *CommentText.ToString() )
2633   Вызывает ParticleSystemComponent->PostEditChange()
2634   Вызывает ParticleSystem->PostEditChange()
2636   Вызывает EndTransaction( Transaction )
2639   Если (EmitterCanvas.IsValid())
2641     Вызывает EmitterCanvas->RefreshViewport()
2645 Вызывает CloseEntryPopup()
```

<a id="sym-360671"></a>

## FCascade::UpdateLODLevel

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2648 · function

```
void FCascade::UpdateLODLevel()
```

AST · строки 2648–2652

```
2650 Объявляет — int32 CurrentLODLevel = GetCurrentlySelectedLODLevelIndex();
2651 Вызывает SetLODValue(CurrentLODLevel)
```

<a id="sym-360672"></a>

## FCascade::SetLODValue

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2654 · function

```
void FCascade::SetLODValue(int32 LODSetting)
```

AST · строки 2654–2683

```
2656 Если (LODSetting >= 0)
2658   Если (ParticleSystem)
2660     Записывает в ParticleSystem->EditorLODSetting значение LODSetting
2662   Если (ParticleSystemComponent)
2664     Объявляет — const int32 OldEditorLODLevel = ParticleSystemComponent->EditorLODLevel;
2665     Записывает в ParticleSystemComponent->EditorLODLevel значение LODSetting
2666     Вызывает ParticleSystemComponent->SetLODLevel(LODSetting)
2669   Записывает в CurrentLODIdx значение LODSetting
2672 Если (!GEngine->bEnableEditorPSysRealtimeLOD && ParticleSystemComponent != NULL)
2674   Цикл — for (TObjectIterator<UParticleSystemComponent> It;It;++It)
2676     Если (It->Template == ParticleSystemComponent->Template)
2678       Записывает в It->EditorLODLevel значение LODSetting
2679       Вызывает It->SetLODLevel(LODSetting)
```

<a id="sym-360673"></a>

## FCascade::ReassociateParticleSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2685 · function

```
void FCascade::ReassociateParticleSystem() const
```

AST · строки 2685–2695

```
2687 Если (ParticleSystemComponent)
2689   Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
2691     Вызывает PreviewViewport->GetViewportClient()->GetPreviewScene().RemoveComponent(ParticleSystemComponent)
2692     Вызывает PreviewViewport->GetViewportClient()->GetPreviewScene().AddComponent(ParticleSystemComponent, FTransform::Identity)
```

<a id="sym-360674"></a>

## FCascade::RestartParticleSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2697 · function

```
void FCascade::RestartParticleSystem()
```

AST · строки 2697–2727

```
2699 Если (ParticleSystemComponent)
2701   Вызывает ParticleSystemComponent->ResetParticles()
2702   Вызывает ParticleSystemComponent->SetManagingSignificance(true)
2703   Вызывает ParticleSystemComponent->SetRequiredSignificance(RequiredSignificance)
2704   Вызывает ParticleSystemComponent->ActivateSystem()
2705   Если (ParticleSystemComponent->Template)
2707     Записывает в ParticleSystemComponent->Template->bShouldResetPeakCounts значение true
2709   Записывает в ParticleSystemComponent->bIsViewRelevanceDirty значение true
2710   Вызывает ParticleSystemComponent->CachedViewRelevanceFlags.Empty()
2711   Вызывает ParticleSystemComponent->ConditionalCacheViewRelevanceFlags()
2713   Вызывает ReassociateParticleSystem()
2716 Если (ParticleSystem)
2718   Вызывает ParticleSystem->CalculateMaxActiveParticleCounts()
2721 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
2723   Вызывает PreviewViewport->GetViewportClient()->UpdateMemoryInformation()
2726 Вызывает PreviewViewport->RefreshViewport()
```

<a id="sym-360675"></a>

## FCascade::ForceUpdate

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2729 · function

```
void FCascade::ForceUpdate()
```

AST · строки 2729–2758

```
2732 Вызывает ParticleSystem->UpdateAllModuleLists()
2733 Вызывает UpdateLODLevel()
2734 Вызывает ParticleSystemComponent->ResetParticles()
2735 Вызывает ParticleSystemComponent->InitializeSystem()
2738 Если (PreviewViewport.IsValid())
2740   Вызывает PreviewViewport->RefreshViewport()
2743 Если (EmitterCanvas.IsValid())
2745   Вызывает EmitterCanvas->RefreshViewport()
2748 Если (CurveEditor.IsValid())
2750   Вызывает CurveEditor->CurveChanged()
2753 Если ( Details.IsValid() )
2755   Объявляет — const TArray< TWeakObjectPtr<UObject> > NewSelectedObjects = Details->GetSelectedObjects();
2756   Вызывает Details->SetObjects( NewSelectedObjects, true )
```

<a id="sym-360676"></a>

## FCascade::PromptForCancellingSoloingMode

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2760 · function

```
bool FCascade::PromptForCancellingSoloingMode(const FText & InOperationDesc)
```

AST · строки 2760–2773

```
2762 Объявляет — FText DisplayMessage = FText::Format( NSLOCTEXT("UnrealEd", "CASCADE_CancelSoloing", "Disable soloing to perform the following:\n{0}"), InOperationDesc );
2764 Объявляет — bool bCancelSoloing = EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo, DisplayMessage);
2765 Если (bCancelSoloing)
2767   Вызывает ParticleSystem->TurnOffSoloing()
2768   Записывает в bIsSoloing значение false
2771 Вызывает ForceUpdate()
2772 Возвращает bCancelSoloing
```

<a id="sym-360677"></a>

## FCascade::DuplicateEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 2775 · function

```
bool FCascade::DuplicateEmitter(UParticleEmitter * SourceEmitter,UParticleSystem * DestSystem,bool bShare)
```

AST · строки 2775–3024

```
2777 Если (bIsSoloing == true)
2779   Если (PromptForCancellingSoloingMode( NSLOCTEXT("UnrealEd", "DuplicateEmitter", "Duplicate Emitter") ) == false)
2781     Возвращает false
2785 Объявляет — UObject* SourceOuter = SourceEmitter->GetOuter();
2786 Если (SourceOuter != DestSystem)
2788   Если (bShare == true)
2790     Вызывает UE_LOGF(LogCascade, Warning, "Can't share modules across particle systems!")
2791     Записывает в bShare значение false
2795 Объявляет — int32 InsertionIndex = -1;
2796 Если (SourceOuter == DestSystem)
2798   Объявляет — UParticleSystem* SourcePSys = Cast<UParticleSystem>(SourceOuter);
2799   Если (SourcePSys)
2802     Цикл — for (int32 CheckSourceIndex = 0; CheckSourceIndex < SourcePSys->Emitters.Num(); CheckSourceIndex++)
2804       Если (SourcePSys->Emitters[CheckSourceIndex] == SourceEmitter)
2806         Записывает в InsertionIndex значение CheckSourceIndex + 1
2807         Выходит из ближайшего цикла или switch — break;
2814 Объявляет — UClass* NewEmitClass = SourceEmitter->GetClass();
2815 Если (NewEmitClass == UParticleSpriteEmitter::StaticClass())
2818   Объявляет — UParticleEmitter* NewEmitter = NewObject<UParticleEmitter>(DestSystem, NewEmitClass, NAME_None, RF_Transactional);
2820   Вызывает check(NewEmitter)
2822   Объявляет — FString NewName = SourceEmitter->GetEmitterName().ToString();
2823   Вызывает NewEmitter->SetEmitterName(FName(*NewName))
2824   Записывает в NewEmitter->EmitterEditorColor значение FColor::MakeRandomColor()
2825   Записывает в NewEmitter->EmitterEditorColor.A значение 255
2827   Записывает в NewEmitter->InitialAllocationCount значение SourceEmitter->InitialAllocationCount
2828   Записывает в NewEmitter->QualityLevelSpawnRateScale значение SourceEmitter->QualityLevelSpawnRateScale
2829   Записывает в NewEmitter->DetailModeBitmask значение SourceEmitter->DetailModeBitmask
2830   Записывает в NewEmitter->DetailModeDisplay значение SourceEmitter->DetailModeDisplay
2831   Записывает в NewEmitter->bDisabledLODsKeepEmitterAlive значение SourceEmitter->bDisabledLODsKeepEmitterAlive
2832   Записывает в NewEmitter->bUseLegacySpawningBehavior значение SourceEmitter->bUseLegacySpawningBehavior
2833   Записывает в NewEmitter->bDisableWhenInsignficant значение SourceEmitter->bDisableWhenInsignficant
2834   Записывает в NewEmitter->SignificanceLevel значение SourceEmitter->SignificanceLevel
2835   Записывает в NewEmitter->EmitterRenderMode значение SourceEmitter->EmitterRenderMode
2836   Записывает в NewEmitter->bCollapsed значение false
2839   Объявляет — UObject* DupObject;
2840   Объявляет — UParticleLODLevel* SourceLODLevel;
2841   Объявляет — UParticleLODLevel* NewLODLevel;
2842   Объявляет — UParticleLODLevel* PrevSourceLODLevel = NULL;
2843   Объявляет — UParticleLODLevel* PrevLODLevel = NULL;
2845   Вызывает NewEmitter->LODLevels.InsertZeroed(0, SourceEmitter->LODLevels.Num())
2846   Цикл — for (int32 LODIndex = 0; LODIndex < SourceEmitter->LODLevels.Num(); LODIndex++)
2848     Записывает в SourceLODLevel значение SourceEmitter->LODLevels[LODIndex]
2849     Записывает в NewLODLevel значение NewObject<UParticleLODLevel>(NewEmitter, NAME_None, RF_Transactional)
2850     Вызывает check(NewLODLevel)
2852     Записывает в NewLODLevel->Level значение SourceLODLevel->Level
2853     Записывает в NewLODLevel->bEnabled значение SourceLODLevel->bEnabled
2856     Если (bShare)
2858       Записывает в NewLODLevel->RequiredModule значение SourceLODLevel->RequiredModule
2860     Иначе
2862       Если ((LODIndex > 0) && (PrevSourceLODLevel->RequiredModule == SourceLODLevel->RequiredModule))
2864         Обновляет PrevLODLevel->RequiredModule->LODValidity операцией |= с (1 << LODIndex)
2865         Записывает в NewLODLevel->RequiredModule значение PrevLODLevel->RequiredModule
2867       Иначе
2869         Записывает в DupObject значение StaticDuplicateObject(SourceLODLevel->RequiredModule, DestSystem)
2870         Вызывает check(DupObject)
2871         Записывает в NewLODLevel->RequiredModule значение Cast<UParticleModuleRequired>(DupObject)
2872         Записывает в NewLODLevel->RequiredModule->ModuleEditorColor значение FColor::MakeRandomColor()
2873         Записывает в NewLODLevel->RequiredModule->LODValidity значение (1 << LODIndex)
2878     Если (bShare)
2880       Записывает в NewLODLevel->SpawnModule значение SourceLODLevel->SpawnModule
2882     Иначе
2884       Если ((LODIndex > 0) && (PrevSourceLODLevel->SpawnModule == SourceLODLevel->SpawnModule))
2886         Обновляет PrevLODLevel->SpawnModule->LODValidity операцией |= с (1 << LODIndex)
2887         Записывает в NewLODLevel->SpawnModule значение PrevLODLevel->SpawnModule
2889       Иначе
2891         Записывает в DupObject значение StaticDuplicateObject(SourceLODLevel->SpawnModule, DestSystem)
2892         Вызывает check(DupObject)
2893         Записывает в NewLODLevel->SpawnModule значение Cast<UParticleModuleSpawn>(DupObject)
2894         Записывает в NewLODLevel->SpawnModule->ModuleEditorColor значение FColor::MakeRandomColor()
2895         Записывает в NewLODLevel->SpawnModule->LODValidity значение (1 << LODIndex)
2900     Вызывает NewLODLevel->Modules.InsertZeroed(0, SourceLODLevel->Modules.Num())
2901     Цикл — for (int32 ModuleIndex = 0; ModuleIndex < SourceLODLevel->Modules.Num(); ModuleIndex++)
2903       Объявляет — UParticleModule* SourceModule = SourceLODLevel->Modules[ModuleIndex];
2904       Если (bShare)
2906         Записывает в NewLODLevel->Modules[ModuleIndex] значение SourceModule
2908       Иначе
2910         Если ((LODIndex > 0) && (PrevSourceLODLevel->Modules[ModuleIndex] == SourceLODLevel->Modules[ModuleIndex]))
2912           Обновляет PrevLODLevel->Modules[ModuleIndex]->LODValidity операцией |= с (1 << LODIndex)
2913           Записывает в NewLODLevel->Modules[ModuleIndex] значение PrevLODLevel->Modules[ModuleIndex]
2915         Иначе
2917           Записывает в DupObject значение StaticDuplicateObject(SourceModule, DestSystem)
2918           Если (DupObject)
2920             Объявляет — UParticleModule* Module = Cast<UParticleModule>(DupObject);
2921             Записывает в Module->ModuleEditorColor значение FColor::MakeRandomColor()
2922             Записывает в NewLODLevel->Modules[ModuleIndex] значение Module
2929     Если (SourceLODLevel->TypeDataModule)
2931       Если (bShare)
2933         Записывает в NewLODLevel->TypeDataModule значение SourceLODLevel->TypeDataModule
2935       Иначе
2937         Если ((LODIndex > 0) && (PrevSourceLODLevel->TypeDataModule == SourceLODLevel->TypeDataModule))
2939           Обновляет PrevLODLevel->TypeDataModule->LODValidity операцией |= с (1 << LODIndex)
2940           Записывает в NewLODLevel->TypeDataModule значение PrevLODLevel->TypeDataModule
2942         Иначе
2944           Записывает в DupObject значение StaticDuplicateObject(SourceLODLevel->TypeDataModule, DestSystem)
2945           Если (DupObject)
2947             Объявляет — UParticleModule* Module = Cast<UParticleModule>(DupObject);
2948             Записывает в Module->ModuleEditorColor значение FColor::MakeRandomColor()
2949             Записывает в NewLODLevel->TypeDataModule значение CastChecked<UParticleModuleTypeDataBase>(Module)
2954     Записывает в NewLODLevel->ConvertedModules значение true
2955     Записывает в NewLODLevel->PeakActiveParticles значение SourceLODLevel->PeakActiveParticles
2957     Записывает в NewEmitter->LODLevels[LODIndex] значение NewLODLevel
2959     Записывает в PrevLODLevel значение NewLODLevel
2960     Записывает в PrevSourceLODLevel значение SourceLODLevel
2965   Если (DestSystem->Emitters.Num() > 0)
2967     Объявляет — int32 DestLODCount = 0;
2968     Объявляет — int32 NewLODCount = 0;
2971     Объявляет — UParticleEmitter* DestEmitter = DestSystem->Emitters[0];
2972     Записывает в DestLODCount значение DestEmitter->LODLevels.Num()
2973     Записывает в NewLODCount значение NewEmitter->LODLevels.Num()
2976     Если (DestLODCount != NewLODCount)
2978       Вызывает UE_LOGF(LogCascade, Log, "Generating existing LOD levels...")
2980       Если (DestLODCount < NewLODCount)
2982         Цикл — for (int32 DestEmitIndex = 0; DestEmitIndex < DestSystem->Emitters.Num(); DestEmitIndex++)
2984           Объявляет — UParticleEmitter* DestEmitter = DestSystem->Emitters[DestEmitIndex];
2985           Цикл — for (int32 InsertIndex = DestLODCount; InsertIndex < NewLODCount; InsertIndex++)
2987             Вызывает DestEmitter->CreateLODLevel(InsertIndex)
2989           Вызывает DestEmitter->UpdateModuleLists()
2992       Иначе
2994         Цикл — for (int32 InsertIndex = NewLODCount; InsertIndex < DestLODCount; InsertIndex++)
2996           Вызывает NewEmitter->CreateLODLevel(InsertIndex)
3002   Вызывает NewEmitter->UpdateModuleLists()
3005   Если ((InsertionIndex >= 0) && (InsertionIndex < DestSystem->Emitters.Num()))
3007     Вызывает DestSystem->Emitters.Insert(NewEmitter, InsertionIndex)
3009   Иначе
3011     Вызывает DestSystem->Emitters.Add(NewEmitter)
3014 Иначе
3016   Объявляет — FText Message = FText::Format( NSLOCTEXT("UnrealEd", "Prompt_4", "{0} support coming soon."), FText::FromString( NewEmitClass->GetDesc() ) );
3017   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
3018   Возвращает false
3021 Вызывает DestSystem->SetupSoloing()
3023 Возвращает true
```

<a id="sym-360678"></a>

## FCascade::MoveSelectedEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3026 · function

```
void FCascade::MoveSelectedEmitter(int32 MoveAmount)
```

AST · строки 3026–3070

```
3028 Если (!SelectedEmitter)
3029   Завершает вызов без значения
3031 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "MoveEmitter", "Move Selected Emitter");
3033 Если (bIsSoloing == true)
3035   Если (PromptForCancellingSoloingMode( Transaction ) == false)
3037     Завершает вызов без значения
3041 Вызывает BeginTransaction( Transaction )
3042 Вызывает ModifyParticleSystem()
3044 Объявляет — int32 CurrentEmitterIndex = ParticleSystem->Emitters.Find(SelectedEmitter);
3045 Вызывает check(CurrentEmitterIndex != INDEX_NONE)
3047 Объявляет — int32 NewEmitterIndex = FMath::Clamp<int32>(CurrentEmitterIndex + MoveAmount, 0, ParticleSystem->Emitters.Num() - 1);
3049 Если (NewEmitterIndex != CurrentEmitterIndex)
3051   Вызывает ParticleSystem->PreEditChange(NULL)
3053   Вызывает ParticleSystem->Emitters.Remove(SelectedEmitter)
3054   Вызывает ParticleSystem->Emitters.InsertZeroed(NewEmitterIndex)
3055   Записывает в ParticleSystem->Emitters[NewEmitterIndex] значение SelectedEmitter
3057   Вызывает ParticleSystem->PostEditChange()
3059   Вызывает ParticleSystem->SetupSoloing()
3061   Если (EmitterCanvas.IsValid())
3063     Вызывает EmitterCanvas->RefreshViewport()
3067 Вызывает EndTransaction( Transaction )
3069 Вызывает ParticleSystem->MarkPackageDirty()
```

<a id="sym-360679"></a>

## FCascade::AddNewEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3072 · function

```
void FCascade::AddNewEmitter(int32 PositionOffset)
```

AST · строки 3072–3108

```
3074 Если (SelectedEmitter == NULL)
3076   Завершает вызов без значения
3079 Объявляет — int32 EmitterCount = ParticleSystem->Emitters.Num();
3080 Объявляет — int32 EmitterIndex = -1;
3081 Цикл — for (int32 Index = 0; Index < EmitterCount; Index++)
3083   Объявляет — UParticleEmitter* CheckEmitter = ParticleSystem->Emitters[Index];
3084   Если (SelectedEmitter == CheckEmitter)
3086     Записывает в EmitterIndex значение Index
3087     Выходит из ближайшего цикла или switch — break;
3091 Если (EmitterIndex != -1)
3093   Вызывает UE_LOGF(LogCascade, Log, "Insert New Emitter Before %d", EmitterIndex)
3096   Вызывает OnNewEmitter()
3098   Если (EmitterCount + 1 == ParticleSystem->Emitters.Num())
3100     Объявляет — UParticleEmitter* NewEmitter = ParticleSystem->Emitters[EmitterCount];
3101     Вызывает SetSelectedEmitter(NewEmitter)
3102     Если ((PositionOffset == 0) || (EmitterIndex + PositionOffset < EmitterCount))
3104       Вызывает MoveSelectedEmitter(EmitterIndex - EmitterCount + PositionOffset)
```

<a id="sym-360680"></a>

## FCascade::DuplicateModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3110 · function

```
void FCascade::DuplicateModule(bool bDoShare,bool bUseHighest)
```

AST · строки 3110–3210

```
3112 Если (!SelectedModule && !SelectedEmitter)
3114   Завершает вызов без значения
3117 Объявляет — int32 CurrLODSetting = GetCurrentlySelectedLODLevelIndex();
3118 Если (SelectedEmitter->IsLODLevelValid(CurrLODSetting) == false)
3120   Завершает вызов без значения
3123 Если (CurrLODSetting == 0)
3126   Завершает вызов без значения
3129 Объявляет — UParticleLODLevel* SourceLODLevel = SelectedEmitter->GetLODLevel(bUseHighest? 0: CurrLODSetting - 1);
3130 Вызывает check(SourceLODLevel)
3131 Объявляет — UParticleModule* HighModule = SourceLODLevel->GetModuleAtIndex(SelectedModuleIndex);
3132 Если (HighModule == NULL)
3135   Завершает вызов без значения
3138 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "DupeSelectedModule", "Duplicate Selected Module");
3140 Вызывает BeginTransaction( Transaction )
3141 Вызывает ModifySelectedObjects()
3142 Вызывает ModifyParticleSystem()
3144 Вызывает ParticleSystem->PreEditChange(NULL)
3146 Объявляет — UParticleModule* NewModule = NULL;
3147 Объявляет — UParticleLODLevel* DestLODLevel;
3149 Объявляет — bool bIsShared = GetIsModuleShared(SelectedModule);
3152 Записывает в DestLODLevel значение SelectedEmitter->GetLODLevel(CurrLODSetting)
3153 Записывает в NewModule значение HighModule->GenerateLODModule(SourceLODLevel, DestLODLevel, 100.0f, false, !bDoShare)
3154 Вызывает check(NewModule)
3156 Цикл — for (int32 LODIndex = CurrLODSetting; LODIndex < SelectedEmitter->LODLevels.Num(); LODIndex++)
3158   Записывает в DestLODLevel значение SelectedEmitter->GetLODLevel(LODIndex)
3159   Если (SelectedModule->IsUsedInLODLevel(LODIndex))
3161     Если (bIsShared == false)
3164       Объявляет — int32 LODIndexToUse = bDoShare? DestLODLevel->Level: LODIndex;
3165       Обновляет SelectedModule->LODValidity операцией &= с ~(1 << LODIndexToUse)
3168     Обновляет NewModule->LODValidity операцией |= с (1 << LODIndex)
3171     Выбор ветви — switch (SelectedModuleIndex)
3173       Ветка INDEX_NONE
3174         Выходит из ближайшего цикла или switch — break;
3175       Ветка INDEX_REQUIREDMODULE
3176         Записывает в DestLODLevel->RequiredModule значение CastChecked<UParticleModuleRequired>(NewModule)
3177         Выходит из ближайшего цикла или switch — break;
3178       Ветка INDEX_SPAWNMODULE
3179         Записывает в DestLODLevel->SpawnModule значение CastChecked<UParticleModuleSpawn>(NewModule)
3180         Выходит из ближайшего цикла или switch — break;
3181       Ветка INDEX_TYPEDATAMODULE
3182         Записывает в DestLODLevel->TypeDataModule значение CastChecked<UParticleModuleTypeDataBase>(NewModule)
3183         Выходит из ближайшего цикла или switch — break;
3184       Ветка default
3185         Записывает в DestLODLevel->Modules[SelectedModuleIndex] значение NewModule
3186         Выходит из ближайшего цикла или switch — break;
3191 Записывает в SelectedModule значение NewModule
3192 Если (SelectedEmitter)
3194   Вызывает SelectedEmitter->UpdateModuleLists()
3197 Вызывает ParticleSystem->PostEditChange()
3199 Вызывает SetSelectedModule(SelectedEmitter, SelectedModule)
3201 Вызывает EndTransaction( Transaction )
3202 Вызывает ForceUpdate()
3204 Вызывает ParticleSystem->MarkPackageDirty()
3206 Если (EmitterCanvas.IsValid())
3208   Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360681"></a>

## FCascade::ExportSelectedEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3212 · function

```
void FCascade::ExportSelectedEmitter()
```

AST · строки 3212–3348

```
3214 Если (!SelectedEmitter)
3216   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Error_NoEmitterSelectedForExport", "No emitter selected for export"))
3217   Завершает вызов без значения
3220 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
3221 Цикл — for (FSelectionIterator Itor(*GEditor->GetSelectedObjects()) ; Itor ; ++Itor)
3223   Объявляет — UParticleSystem* DestPartSys = Cast<UParticleSystem>(*Itor);
3224   Если (DestPartSys && (DestPartSys != ParticleSystem))
3226     Объявляет — int32 NewCount = 0;
3227     Если (DestPartSys->Emitters.Num() > 0)
3229       Объявляет — UParticleEmitter* DestEmitter0 = DestPartSys->Emitters[0];
3231       Записывает в NewCount значение DestEmitter0->LODLevels.Num() - SelectedEmitter->LODLevels.Num()
3232       Если (NewCount > 0)
3235         Объявляет — int32 StartIndex = SelectedEmitter->LODLevels.Num();
3236         Цикл — for (int32 InsertIndex = 0; InsertIndex < NewCount; InsertIndex++)
3238           Вызывает SelectedEmitter->CreateLODLevel(StartIndex + InsertIndex, true)
3240         Вызывает SelectedEmitter->UpdateModuleLists()
3242       Иначе
3242         Если (NewCount < 0)
3244           Объявляет — int32 InsertCount = -NewCount;
3246           Объявляет — int32 StartIndex = DestEmitter0->LODLevels.Num();
3247           Цикл — for (int32 EmitterIndex = 0; EmitterIndex < DestPartSys->Emitters.Num(); EmitterIndex++)
3249             Объявляет — UParticleEmitter* DestEmitter = DestPartSys->Emitters[EmitterIndex];
3250             Если (DestEmitter)
3252               Цикл — for (int32 InsertIndex = 0; InsertIndex < InsertCount; InsertIndex++)
3254                 Вызывает DestEmitter->CreateLODLevel(StartIndex + InsertIndex, false)
3256               Вызывает DestEmitter->UpdateModuleLists()
3261           Вызывает DestPartSys->LODDistances.AddZeroed(InsertCount)
3262           Цикл — for (int32 DistIndex = StartIndex; DistIndex < DestPartSys->LODDistances.Num(); DistIndex++)
3264             Записывает в DestPartSys->LODDistances[DistIndex] значение DistIndex * 2500.0f
3266           Вызывает DestPartSys->LODSettings.AddZeroed(InsertCount)
3267           Цикл — for (int32 DistIndex = StartIndex; DistIndex < DestPartSys->LODSettings.Num(); DistIndex++)
3269             Записывает в DestPartSys->LODSettings[DistIndex] значение FParticleSystemLOD::CreateParticleSystemLOD()
3273     Иначе
3275       Объявляет — int32 InsertCount = SelectedEmitter->LODLevels.Num();
3277       Вызывает DestPartSys->LODSettings.Empty()
3278       Вызывает DestPartSys->LODDistances.Empty()
3279       Вызывает DestPartSys->LODDistances.AddZeroed(InsertCount)
3280       Цикл — for (int32 DistIndex = 0; DistIndex < InsertCount; DistIndex++)
3282         Записывает в DestPartSys->LODDistances[DistIndex] значение DistIndex * 2500.0f
3284       Вызывает DestPartSys->LODSettings.AddZeroed(InsertCount)
3285       Цикл — for (int32 DistIndex = 0; DistIndex < InsertCount; DistIndex++)
3287         Записывает в DestPartSys->LODSettings[DistIndex] значение FParticleSystemLOD::CreateParticleSystemLOD()
3291     Вызывает ParticleSystem->SetupSoloing()
3294     Если (!DuplicateEmitter(SelectedEmitter, DestPartSys, false))
3296       Объявляет — FText Message = FText::Format( NSLOCTEXT("UnrealEd", "Error_FailedToCopyFormatting", "Failed to copy {0} to {1}"), FText::FromName( SelectedEmitter->GetEmitterName() ), FText::FromString( DestPartSys->GetName() ) );
3300       Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
3303     Вызывает DestPartSys->MarkPackageDirty()
3307     Если (NewCount > 0)
3309       Объявляет — int32 CurrCount = SelectedEmitter->LODLevels.Num();
3310       Цикл — for (int32 RemoveIndex = CurrCount - 1; RemoveIndex >= (CurrCount - NewCount); RemoveIndex--)
3312         Вызывает SelectedEmitter->LODLevels.RemoveAt(RemoveIndex)
3314       Вызывает SelectedEmitter->UpdateModuleLists()
3318     Цикл — for (TObjectIterator<UParticleSystemComponent> It;It;++It)
3320       Если (It->Template == DestPartSys)
3322         Объявляет — UParticleSystemComponent* PSysComp = *It;
3328         Если (PSysComp->GetWorld())
3331           Записывает в PSysComp->bIsViewRelevanceDirty значение true
3332           Объявляет — bool bIsActive = PSysComp->IsActive();
3333           Вызывает PSysComp->DeactivateSystem()
3334           Вызывает PSysComp->ResetParticles()
3335           Если (bIsActive)
3337             Вызывает PSysComp->ActivateSystem()
3339           Вызывает PSysComp->ReregisterComponent()
3344     Объявляет — ICascadeModule* CascadeModule = &FModuleManager::GetModuleChecked<ICascadeModule>("Cascade");
3345     Вызывает CascadeModule->RefreshCascade(DestPartSys)
```

<a id="sym-360682"></a>

## FCascade::RegenerateLowestLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3350 · function

```
void FCascade::RegenerateLowestLOD(bool bDupeHighest)
```

AST · строки 3350–3437

```
3352 Если ((ParticleSystem == NULL) || (ParticleSystem->Emitters.Num() == 0))
3354   Завершает вызов без значения
3357 Записывает в ParticleSystem->bRegenerateLODDuplicate значение bDupeHighest
3359 Объявляет — const FText WarningMessage = NSLOCTEXT("UnrealEd", "CascadeRegenLowLODWarningLine1", "*** WARNING ***\nRegenerating the lowest LOD level will delete\nall other LOD levels from the particle system!\nAre you sure you want to do so?");
3361 Если ( EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage) )
3363   Вызывает UE_LOGF(LogCascade, Log, "Regenerate Lowest LOD levels!")
3365   Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "CascadeRegenerateLowestLOD", "Regenerate Lowest LOD");
3367   Вызывает BeginTransaction( Transaction )
3368   Вызывает ModifyParticleSystem(true)
3371   Цикл — for (int32 EmitterIndex = 0; EmitterIndex < ParticleSystem->Emitters.Num(); EmitterIndex++)
3373     Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[EmitterIndex];
3374     Если (Emitter)
3376       Цикл — for (int32 LODIndex = Emitter->LODLevels.Num() - 1; LODIndex > 0; LODIndex--)
3378         Вызывает Emitter->LODLevels.RemoveAt(LODIndex)
3380       Если (Emitter->AutogenerateLowestLODLevel(ParticleSystem->bRegenerateLODDuplicate) == false)
3382         Вызывает UE_LOGF(LogCascade, Warning, "Failed to autogenerate lowest LOD level!")
3385       Вызывает Emitter->UpdateModuleLists()
3390   Вызывает ParticleSystem->LODDistances.Empty()
3391   Вызывает ParticleSystem->LODSettings.Empty()
3392   Объявляет — UParticleEmitter* SourceEmitter = ParticleSystem->Emitters[0];
3393   Если (SourceEmitter)
3395     Вызывает ParticleSystem->LODDistances.AddUninitialized(SourceEmitter->LODLevels.Num())
3396     Цикл — for (int32 LODIndex = 0; LODIndex < ParticleSystem->LODDistances.Num(); LODIndex++)
3398       Записывает в ParticleSystem->LODDistances[LODIndex] значение LODIndex * 2500.0f
3400     Вызывает ParticleSystem->LODSettings.AddUninitialized(SourceEmitter->LODLevels.Num())
3401     Цикл — for (int32 LODIndex = 0; LODIndex < ParticleSystem->LODSettings.Num(); LODIndex++)
3403       Записывает в ParticleSystem->LODSettings[LODIndex] значение FParticleSystemLOD::CreateParticleSystemLOD()
3407   Вызывает ParticleSystem->SetupSoloing()
3409   Вызывает OnRestartInLevel()
3411   Вызывает check(bTransactionInProgress)
3412   Вызывает EndTransaction( Transaction )
3415   Если (PreviewViewport.IsValid())
3417     Вызывает PreviewViewport->RefreshViewport()
3420   Если (EmitterCanvas.IsValid())
3422     Вызывает EmitterCanvas->RefreshViewport()
3425   Если (ParticleSystemComponent)
3427     Вызывает ParticleSystemComponent->ResetParticles()
3428     Вызывает ParticleSystemComponent->InitializeSystem()
3431 Иначе
3433   Вызывает UE_LOGF(LogCascade, Log, "CANCELLED Regenerate Lowest LOD levels!")
3436 Вызывает UpdateLODLevel()
```

<a id="sym-360683"></a>

## FCascade::AddLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3439 · function

```
void FCascade::AddLOD(bool bBeforeCurrent)
```

AST · строки 3439–3530

```
3441 Если (bIsSoloing == true)
3443   Объявляет — FText Description = bBeforeCurrent ? NSLOCTEXT("UnrealEd", "CascadeLODAddBefore", "Add LOD Before Current") : NSLOCTEXT("UnrealEd", "CascadeLODAddAfter", "Add LOD After Current");
3444   Если (PromptForCancellingSoloingMode( Description ) == false)
3446     Завершает вызов без значения
3451 Если (ParticleSystem->Emitters.Num() > 0)
3453   Объявляет — UParticleEmitter* FirstEmitter = ParticleSystem->Emitters[0];
3454   Если (FirstEmitter)
3456     Если (FirstEmitter->LODLevels.Num() >= 8)
3458       Объявляет — FNotificationInfo Info( NSLOCTEXT("UnrealEd", "CascadeTooManyLODs", "Max LOD levels (8) already present") );
3459       Записывает в Info.ExpireDuration значение 3.0f
3460       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
3461       Завершает вызов без значения
3465   Объявляет — int32 CurrentLODIndex = GetCurrentlySelectedLODLevelIndex();
3466   Если (bBeforeCurrent && CurrentLODIndex < 0)
3468     Завершает вызов без значения
3470   Иначе
3470     Если (!bBeforeCurrent)
3472       Операция — CurrentLODIndex++
3475   Вызывает UE_LOGF(LogCascade, Log, "Inserting LOD level at %d", CurrentLODIndex)
3477   Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "CascadeLODAdd", "Add LOD");
3479   Вызывает BeginTransaction( Transaction )
3480   Вызывает ModifyParticleSystem(true)
3482   Цикл — for (int32 EmitterIndex = 0; EmitterIndex < ParticleSystem->Emitters.Num(); EmitterIndex++)
3484     Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[EmitterIndex];
3485     Если (Emitter)
3487       Вызывает Emitter->CreateLODLevel(CurrentLODIndex)
3492   Вызывает ParticleSystem->LODSettings.SetNumZeroed(FMath::Max(CurrentLODIndex, ParticleSystem->LODSettings.Num()))
3494   Вызывает ParticleSystem->LODDistances.InsertZeroed(CurrentLODIndex, 1)
3495   Если (CurrentLODIndex == 0)
3497     Записывает в ParticleSystem->LODDistances[CurrentLODIndex] значение 0.0f
3499   Иначе
3501     Записывает в ParticleSystem->LODDistances[CurrentLODIndex] значение ParticleSystem->LODDistances[CurrentLODIndex - 1]
3504   Вызывает ParticleSystem->LODSettings.InsertZeroed(CurrentLODIndex, 1)
3505   Если (CurrentLODIndex == 0)
3507     Записывает в ParticleSystem->LODSettings[CurrentLODIndex] значение FParticleSystemLOD::CreateParticleSystemLOD()
3509   Иначе
3511     Записывает в ParticleSystem->LODSettings[CurrentLODIndex] значение ParticleSystem->LODSettings[CurrentLODIndex - 1]
3514   Вызывает ParticleSystem->SetupSoloing()
3516   Вызывает check(bTransactionInProgress)
3517   Вызывает EndTransaction( Transaction )
3519   Если (FEngineAnalytics::IsAvailable())
3521     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Cascade.NewLOD"), FAnalyticsEventAttribute(TEXT("Index"), CurrentLODIndex))
3524   Вызывает UpdateLODLevel()
3525   Вызывает SetSelectedModule(SelectedEmitter, SelectedModule)
3526   Вызывает ForceUpdate()
3528   Вызывает OnRestartInLevel()
```

<a id="sym-360684"></a>

## FCascade::SetSelectedInCurveEditor

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3532 · function

```
void FCascade::SetSelectedInCurveEditor()
```

AST · строки 3532–3556

```
3534 Если (!CurveEditor.IsValid())
3536   Завершает вызов без значения
3539 Вызывает CurveEditor->ClearAllSelectedCurves()
3540 Если (SelectedModule)
3542   Объявляет — TArray<FParticleCurvePair> Curves;
3543   Вызывает SelectedModule->GetCurveObjects(Curves)
3544   Цикл — for (int32 CurveIndex = 0; CurveIndex < Curves.Num(); CurveIndex++)
3546     Объявляет — UObject* Distribution = Curves[CurveIndex].CurveObject;
3547     Если (Distribution)
3549       Вызывает CurveEditor->SetCurveSelected(Distribution, true)
3552   Вызывает CurveEditor->SetActiveTabToFirstSelected()
3553   Вызывает CurveEditor->ScrollToFirstSelected()
3555 Вызывает CurveEditor->RefreshViewport()
```

<a id="sym-360685"></a>

## FCascade::BeginTransaction

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3558 · function

```
bool FCascade::BeginTransaction(const FText & Description)
```

AST · строки 3558–3573

```
3560 Если (bTransactionInProgress)
3562   Объявляет — FString kError = TEXT("UNREALCASCADE: Failed to begin transaction - ");
3563   Обновляет kError операцией += с Description.ToString()
3564   Вызывает checkf(0, TEXT("%s"), *kError)
3565   Возвращает false
3568 Вызывает GEditor->Trans->Begin( NULL, Description )
3569 Записывает в TransactionDescription значение Description
3570 Записывает в bTransactionInProgress значение true
3572 Возвращает true
```

<a id="sym-360686"></a>

## FCascade::EndTransaction

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3575 · function

```
bool FCascade::EndTransaction(const FText & Description)
```

AST · строки 3575–3597

```
3577 Если (!bTransactionInProgress)
3579   Объявляет — FString kError = TEXT("UNREALCASCADE: Failed to end transaction - ");
3580   Обновляет kError операцией += с Description.ToString()
3581   Вызывает checkf(0, TEXT("%s"), *kError)
3582   Возвращает false
3585 Если ( !Description.EqualTo( TransactionDescription ) )
3587   Вызывает UE_LOGF(LogCascade, Log, "Cascade -   EndTransaction = %ls --- Curr = %ls", *Description.ToString(), *TransactionDescription.ToString())
3588   Возвращает false
3591 Вызывает GEditor->Trans->End()
3593 Записывает в TransactionDescription значение FText::GetEmpty()
3594 Записывает в bTransactionInProgress значение false
3596 Возвращает true
```

<a id="sym-360687"></a>

## FCascade::ModifySelectedObjects

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3599 · function

```
void FCascade::ModifySelectedObjects()
```

AST · строки 3599–3609

```
3601 Если (SelectedEmitter)
3603   Вызывает ModifyEmitter(SelectedEmitter)
3605 Если (SelectedModule)
3607   Вызывает SelectedModule->Modify()
```

<a id="sym-360688"></a>

## FCascade::ModifyParticleSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3611 · function

```
void FCascade::ModifyParticleSystem(bool bInModifyEmitters)
```

AST · строки 3611–3626

```
3613 Вызывает ParticleSystem->Modify()
3614 Если (bInModifyEmitters == true)
3616   Цикл — for (int32 EmitterIdx = 0; EmitterIdx < ParticleSystem->Emitters.Num(); EmitterIdx++)
3618     Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[EmitterIdx];
3619     Если (Emitter != NULL)
3621       Вызывает ModifyEmitter(Emitter)
3625 Вызывает ParticleSystemComponent->Modify()
```

<a id="sym-360689"></a>

## FCascade::ModifyEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3628 · function

```
void FCascade::ModifyEmitter(UParticleEmitter * Emitter)
```

AST · строки 3628–3642

```
3630 Если (Emitter)
3632   Вызывает Emitter->Modify()
3633   Цикл — for (int32 LODIndex = 0; LODIndex < Emitter->LODLevels.Num(); LODIndex++)
3635     Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[LODIndex];
3636     Если (LODLevel)
3638       Вызывает LODLevel->Modify()
```

<a id="sym-360690"></a>

## FCascade::GenerateBoundsMenuContent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3644 · function

```
TSharedRef<SWidget> FCascade::GenerateBoundsMenuContent(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 3644–3652

```
3646 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
3647 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
3649 Вызывает MenuBuilder.AddMenuEntry(FCascadeCommands::Get().ToggleBounds_SetFixedBounds)
3651 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-360691"></a>

## FCascade::ToggleDrawOption

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3654 · function

```
void FCascade::ToggleDrawOption(int32 Element)
```

AST · строки 3654–3661

```
3656 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
3658   Вызывает PreviewViewport->GetViewportClient()->ToggleDrawElement((FCascadeEdPreviewViewportClient::EDrawElements)Element)
3659   Вызывает PreviewViewport->RefreshViewport()
```

<a id="sym-360692"></a>

## FCascade::IsDrawOptionEnabled

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3663 · function

```
bool FCascade::IsDrawOptionEnabled(int32 Element) const
```

AST · строки 3663–3673

```
3665 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
3667   Возвращает PreviewViewport->GetViewportClient()->GetDrawElement((FCascadeEdPreviewViewportClient::EDrawElements)Element)
3669 Иначе
3671   Возвращает false
```

<a id="sym-360693"></a>

## FCascade::OnViewEmitterTickTimes

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3675 · function

```
void FCascade::OnViewEmitterTickTimes()
```

Передаёт управление ToggleDrawOption с аргументами FCascadeEdPreviewViewportClient::EmitterTickTimes. Сам вызов записан как отдельная инструкция.

AST · строки 3675–3678

```
3677 Вызывает ToggleDrawOption(FCascadeEdPreviewViewportClient::EmitterTickTimes)
```

<a id="sym-360694"></a>

## FCascade::IsViewEmitterTickTimesChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3680 · function

```
bool FCascade::IsViewEmitterTickTimesChecked() const
```

Возвращает результат IsDrawOptionEnabled с аргументами FCascadeEdPreviewViewportClient::EmitterTickTimes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3680–3683

```
3682 Возвращает IsDrawOptionEnabled(FCascadeEdPreviewViewportClient::EmitterTickTimes)
```

<a id="sym-360695"></a>

## FCascade::OnViewOriginAxis

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3686 · function

```
void FCascade::OnViewOriginAxis()
```

Передаёт управление ToggleDrawOption с аргументами FCascadeEdPreviewViewportClient::OriginAxis. Сам вызов записан как отдельная инструкция.

AST · строки 3686–3689

```
3688 Вызывает ToggleDrawOption(FCascadeEdPreviewViewportClient::OriginAxis)
```

<a id="sym-360696"></a>

## FCascade::IsViewOriginAxisChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3691 · function

```
bool FCascade::IsViewOriginAxisChecked() const
```

Возвращает результат IsDrawOptionEnabled с аргументами FCascadeEdPreviewViewportClient::OriginAxis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3691–3694

```
3693 Возвращает IsDrawOptionEnabled(FCascadeEdPreviewViewportClient::OriginAxis)
```

<a id="sym-360697"></a>

## FCascade::OnViewParticleCounts

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3696 · function

```
void FCascade::OnViewParticleCounts()
```

Передаёт управление ToggleDrawOption с аргументами FCascadeEdPreviewViewportClient::ParticleCounts. Сам вызов записан как отдельная инструкция.

AST · строки 3696–3699

```
3698 Вызывает ToggleDrawOption(FCascadeEdPreviewViewportClient::ParticleCounts)
```

<a id="sym-360698"></a>

## FCascade::IsViewParticleCountsChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3701 · function

```
bool FCascade::IsViewParticleCountsChecked() const
```

Возвращает результат IsDrawOptionEnabled с аргументами FCascadeEdPreviewViewportClient::ParticleCounts. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3701–3704

```
3703 Возвращает IsDrawOptionEnabled(FCascadeEdPreviewViewportClient::ParticleCounts)
```

<a id="sym-360699"></a>

## FCascade::OnViewParticleEventCounts

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3706 · function

```
void FCascade::OnViewParticleEventCounts()
```

Передаёт управление ToggleDrawOption с аргументами FCascadeEdPreviewViewportClient::ParticleEvents. Сам вызов записан как отдельная инструкция.

AST · строки 3706–3709

```
3708 Вызывает ToggleDrawOption(FCascadeEdPreviewViewportClient::ParticleEvents)
```

<a id="sym-360700"></a>

## FCascade::IsViewParticleEventCountsChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3711 · function

```
bool FCascade::IsViewParticleEventCountsChecked() const
```

Возвращает результат IsDrawOptionEnabled с аргументами FCascadeEdPreviewViewportClient::ParticleEvents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3711–3714

```
3713 Возвращает IsDrawOptionEnabled(FCascadeEdPreviewViewportClient::ParticleEvents)
```

<a id="sym-360701"></a>

## FCascade::OnViewParticleTimes

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3716 · function

```
void FCascade::OnViewParticleTimes()
```

Передаёт управление ToggleDrawOption с аргументами FCascadeEdPreviewViewportClient::ParticleTimes. Сам вызов записан как отдельная инструкция.

AST · строки 3716–3719

```
3718 Вызывает ToggleDrawOption(FCascadeEdPreviewViewportClient::ParticleTimes)
```

<a id="sym-360702"></a>

## FCascade::IsViewParticleTimesChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3721 · function

```
bool FCascade::IsViewParticleTimesChecked() const
```

Возвращает результат IsDrawOptionEnabled с аргументами FCascadeEdPreviewViewportClient::ParticleTimes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3721–3724

```
3723 Возвращает IsDrawOptionEnabled(FCascadeEdPreviewViewportClient::ParticleTimes)
```

<a id="sym-360703"></a>

## FCascade::OnViewParticleMemory

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3726 · function

```
void FCascade::OnViewParticleMemory()
```

Передаёт управление ToggleDrawOption с аргументами FCascadeEdPreviewViewportClient::ParticleMemory. Сам вызов записан как отдельная инструкция.

AST · строки 3726–3729

```
3728 Вызывает ToggleDrawOption(FCascadeEdPreviewViewportClient::ParticleMemory)
```

<a id="sym-360704"></a>

## FCascade::IsViewParticleMemoryChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3731 · function

```
bool FCascade::IsViewParticleMemoryChecked() const
```

Возвращает результат IsDrawOptionEnabled с аргументами FCascadeEdPreviewViewportClient::ParticleMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3731–3734

```
3733 Возвращает IsDrawOptionEnabled(FCascadeEdPreviewViewportClient::ParticleMemory)
```

<a id="sym-360705"></a>

## FCascade::OnViewSystemCompleted

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3736 · function

```
void FCascade::OnViewSystemCompleted()
```

Передаёт управление ToggleDrawOption с аргументами FCascadeEdPreviewViewportClient::ParticleSystemCompleted. Сам вызов записан как отдельная инструкция.

AST · строки 3736–3739

```
3738 Вызывает ToggleDrawOption(FCascadeEdPreviewViewportClient::ParticleSystemCompleted)
```

<a id="sym-360706"></a>

## FCascade::IsViewSystemCompletedChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3741 · function

```
bool FCascade::IsViewSystemCompletedChecked() const
```

Возвращает результат IsDrawOptionEnabled с аргументами FCascadeEdPreviewViewportClient::ParticleSystemCompleted. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3741–3744

```
3743 Возвращает IsDrawOptionEnabled(FCascadeEdPreviewViewportClient::ParticleSystemCompleted)
```

<a id="sym-360707"></a>

## FCascade::OnViewGeometry

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3746 · function

```
void FCascade::OnViewGeometry()
```

AST · строки 3746–3765

```
3748 Если ((PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid()) && PreviewViewport->GetViewportClient()->GetFloorComponent())
3751   Объявляет — UStaticMeshComponent* FloorComponent = PreviewViewport->GetViewportClient()->GetFloorComponent();
3752   Объявляет — FPreviewScene& PreviewScene = PreviewViewport->GetViewportClient()->GetPreviewScene();
3753   Объявляет — bool bIsVisible = !FloorComponent->IsVisible();
3755   Вызывает FloorComponent->SetVisibility(bIsVisible)
3757   Записывает в EditorOptions->bShowFloor значение bIsVisible
3758   Вызывает EditorOptions->SaveConfig()
3760   Вызывает PreviewScene.RemoveComponent(FloorComponent)
3761   Вызывает PreviewScene.AddComponent(FloorComponent, FTransform::Identity)
3763   Вызывает PreviewViewport->RefreshViewport()
```

<a id="sym-360708"></a>

## FCascade::IsViewGeometryChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3767 · function

```
bool FCascade::IsViewGeometryChecked() const
```

AST · строки 3767–3778

```
3769 Если ((PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid()) && PreviewViewport->GetViewportClient()->GetFloorComponent())
3772   Возвращает PreviewViewport->GetViewportClient()->GetFloorComponent()->IsVisible()
3774 Иначе
3776   Возвращает false
```

<a id="sym-360709"></a>

## FCascade::OnViewGeometryProperties

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3780 · function

```
void FCascade::OnViewGeometryProperties()
```

AST · строки 3780–3798

```
3782 Объявляет — TSharedPtr<SWindow> PinnedGeometryPropertiesWindow = GeometryPropertiesWindow.Pin();
3784 Если ((PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid()) && PreviewViewport->GetViewportClient()->GetFloorComponent() && !PinnedGeometryPropertiesWindow.IsValid() )
3788   Объявляет — UStaticMeshComponent* FloorComponent = PreviewViewport->GetViewportClient()->GetFloorComponent();
3789   Объявляет — TArray<UObject*> SelectedObjects;
3790   Вызывает SelectedObjects.Add(FloorComponent)
3792   Записывает в GeometryPropertiesWindow значение ObjectTools::OpenPropertiesForSelectedObjects(SelectedObjects)
3794 Иначе
3796   Вызывает PinnedGeometryPropertiesWindow->BringToFront(true)
```

<a id="sym-360710"></a>

## FCascade::OnViewLocalVectorFields

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3800 · function

```
void FCascade::OnViewLocalVectorFields()
```

Передаёт управление ToggleDrawOption с аргументами FCascadeEdPreviewViewportClient::VectorFields. Сам вызов записан как отдельная инструкция.

AST · строки 3800–3803

```
3802 Вызывает ToggleDrawOption(FCascadeEdPreviewViewportClient::VectorFields)
```

<a id="sym-360711"></a>

## FCascade::IsViewLocalVectorFieldsChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3805 · function

```
bool FCascade::IsViewLocalVectorFieldsChecked() const
```

Возвращает результат IsDrawOptionEnabled с аргументами FCascadeEdPreviewViewportClient::VectorFields. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3805–3808

```
3807 Возвращает IsDrawOptionEnabled(FCascadeEdPreviewViewportClient::VectorFields)
```

<a id="sym-360712"></a>

## FCascade::OnRestartSimulation

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3810 · function

```
void FCascade::OnRestartSimulation()
```

Передаёт управление RestartParticleSystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3810–3813

```
3812 Вызывает RestartParticleSystem()
```

<a id="sym-360713"></a>

## FCascade::OnRestartInLevel

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3815 · function

```
void FCascade::OnRestartInLevel()
```

AST · строки 3815–3841

```
3817 Вызывает RestartParticleSystem()
3819 Цикл — for (TObjectIterator<UParticleSystemComponent> It;It;++It)
3821   Если (It->Template && It->Template == ParticleSystemComponent->Template)
3823     Объявляет — UParticleSystemComponent* PSysComp = *It;
3825     Если (PSysComp->IsRegistered())
3828       Вызывает check(PSysComp->Template)
3829       Вызывает PSysComp->ResetParticles(true)
3830       Записывает в PSysComp->bIsViewRelevanceDirty значение true
3831       Вызывает PSysComp->CachedViewRelevanceFlags.Empty()
3832       Записывает в PSysComp->Template->bShouldResetPeakCounts значение true
3833       Вызывает PSysComp->ActivateSystem()
3834       Вызывает PSysComp->ConditionalCacheViewRelevanceFlags()
3835       Вызывает PSysComp->MarkRenderStateDirty()
3836       Вызывает PSysComp->SetManagingSignificance(true)
3837       Вызывает PSysComp->SetRequiredSignificance(RequiredSignificance)
```

<a id="sym-360714"></a>

## FCascade::OnSaveThumbnailImage

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3843 · function

```
void FCascade::OnSaveThumbnailImage()
```

AST · строки 3843–3849

```
3845 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
3847   Вызывает PreviewViewport->GetViewportClient()->CreateThumbnail()
```

<a id="sym-360715"></a>

## FCascade::OnToggleOrbitMode

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3851 · function

```
void FCascade::OnToggleOrbitMode()
```

Передаёт управление ToggleDrawOption с аргументами FCascadeEdPreviewViewportClient::Orbit. Сам вызов записан как отдельная инструкция.

AST · строки 3851–3854

```
3853 Вызывает ToggleDrawOption(FCascadeEdPreviewViewportClient::Orbit)
```

<a id="sym-360716"></a>

## FCascade::IsToggleOrbitModeChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3856 · function

```
bool FCascade::IsToggleOrbitModeChecked() const
```

Возвращает результат IsDrawOptionEnabled с аргументами FCascadeEdPreviewViewportClient::Orbit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3856–3859

```
3858 Возвращает IsDrawOptionEnabled(FCascadeEdPreviewViewportClient::Orbit)
```

<a id="sym-360717"></a>

## FCascade::OnToggleMotion

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3861 · function

```
void FCascade::OnToggleMotion()
```

AST · строки 3861–3864

```
3863 Записывает в bIsToggleMotion значение !bIsToggleMotion
```

<a id="sym-360718"></a>

## FCascade::IsToggleMotionChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3866 · function

```
bool FCascade::IsToggleMotionChecked() const
```

AST · строки 3866–3869

```
3868 Возвращает bIsToggleMotion
```

<a id="sym-360719"></a>

## FCascade::OnSetMotionRadius

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3871 · function

```
void FCascade::OnSetMotionRadius()
```

AST · строки 3871–3889

```
3873 Объявляет — FString DefaultText = FString::Printf(TEXT("%.2f"), MotionModeRadius);
3874 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(NSLOCTEXT("Cascade", "MotionRadius", "Motion Radius: ")) .DefaultText(FText::FromString( DefaultText ) ) .OnTextCommitted(this, &FCascade::MotionRadiusCommitted) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false);
3882 Записывает в EntryMenu значение FSlateApplication::Get().PushMenu( PreviewViewport.ToSharedRef(), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-360720"></a>

## FCascade::OnViewMode

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3891 · function

```
void FCascade::OnViewMode(EViewModeIndex ViewMode)
```

AST · строки 3891–3901

```
3893 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
3895   Вызывает PreviewViewport->GetViewportClient()->SetViewMode(ViewMode)
3897   Вызывает ReassociateParticleSystem()
3899   Вызывает PreviewViewport->RefreshViewport()
```

<a id="sym-360721"></a>

## FCascade::IsViewModeChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3903 · function

```
bool FCascade::IsViewModeChecked(EViewModeIndex ViewMode) const
```

AST · строки 3903–3913

```
3905 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
3907   Возвращает PreviewViewport->GetViewportClient()->IsViewModeEnabled( ViewMode )
3909 Иначе
3911   Возвращает false
```

<a id="sym-360722"></a>

## FCascade::OnToggleBounds

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3915 · function

```
void FCascade::OnToggleBounds()
```

Передаёт управление ToggleDrawOption с аргументами FCascadeEdPreviewViewportClient::Bounds. Сам вызов записан как отдельная инструкция.

AST · строки 3915–3918

```
3917 Вызывает ToggleDrawOption(FCascadeEdPreviewViewportClient::Bounds)
```

<a id="sym-360723"></a>

## FCascade::IsToggleBoundsChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3920 · function

```
bool FCascade::IsToggleBoundsChecked() const
```

Возвращает результат IsDrawOptionEnabled с аргументами FCascadeEdPreviewViewportClient::Bounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3920–3923

```
3922 Возвращает IsDrawOptionEnabled(FCascadeEdPreviewViewportClient::Bounds)
```

<a id="sym-360724"></a>

## FCascade::OnToggleBoundsSetFixedBounds

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3925 · function

```
void FCascade::OnToggleBoundsSetFixedBounds()
```

AST · строки 3925–3953

```
3927 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "CascadeSetFixedBounds", "Set Fixed Bounds");
3929 Вызывает BeginTransaction( Transaction )
3932 Вызывает ParticleSystemComponent->ForceUpdateBounds()
3935 Вызывает ParticleSystem->Modify()
3936 Записывает в ParticleSystem->FixedRelativeBoundingBox.Min значение ParticleSystemComponent->Bounds.GetBoxExtrema(0)
3937 Записывает в ParticleSystem->FixedRelativeBoundingBox.Max значение ParticleSystemComponent->Bounds.GetBoxExtrema(1)
3938 Записывает в ParticleSystem->FixedRelativeBoundingBox.IsValid значение true
3939 Записывает в ParticleSystem->bUseFixedRelativeBoundingBox значение true
3941 Вызывает ParticleSystem->MarkPackageDirty()
3943 Вызывает EndTransaction( Transaction )
3945 Если ((SelectedModule == NULL) && (SelectedEmitter == NULL))
3947   Объявляет — TArray<UObject*> NewSelection;
3948   Вызывает NewSelection.Add(ParticleSystem)
3949   Вызывает SetSelection(NewSelection)
3952 Вызывает ReassociateParticleSystem()
```

<a id="sym-360725"></a>

## FCascade::OnTogglePostProcess

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3955 · function

```
void FCascade::OnTogglePostProcess()
```

AST · строки 3955–3962

```
3957 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
3959   Записывает в PreviewViewport->GetViewportClient()->EngineShowFlags.PostProcessing значение !PreviewViewport->GetViewportClient()->EngineShowFlags.PostProcessing
3960   Вызывает PreviewViewport->RefreshViewport()
```

<a id="sym-360726"></a>

## FCascade::IsTogglePostProcessChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3964 · function

```
bool FCascade::IsTogglePostProcessChecked() const
```

AST · строки 3964–3974

```
3966 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
3968   Возвращает PreviewViewport->GetViewportClient()->EngineShowFlags.PostProcessing
3970 Иначе
3972   Возвращает false
```

<a id="sym-360727"></a>

## FCascade::OnToggleGrid

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3976 · function

```
void FCascade::OnToggleGrid()
```

AST · строки 3976–3990

```
3978 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
3981   Объявляет — FEditorCommonDrawHelper& DrawHelper = PreviewViewport->GetViewportClient()->GetDrawHelper();
3982   Объявляет — bool bShowGrid = !DrawHelper.bDrawGrid;
3983   Записывает в EditorOptions->bShowGrid значение bShowGrid
3984   Вызывает EditorOptions->SaveConfig()
3985   Записывает в DrawHelper.bDrawGrid значение bShowGrid
3987   Вызывает PreviewViewport->GetViewportClient()->EngineShowFlags.SetGrid(bShowGrid)
3988   Вызывает PreviewViewport->RefreshViewport()
```

<a id="sym-360728"></a>

## FCascade::IsToggleGridChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 3992 · function

```
bool FCascade::IsToggleGridChecked() const
```

AST · строки 3992–4002

```
3994 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
3996   Возвращает PreviewViewport->GetViewportClient()->GetDrawHelper().bDrawGrid
3998 Иначе
4000   Возвращает false
```

<a id="sym-360729"></a>

## FCascade::OnPlay

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4004 · function

```
void FCascade::OnPlay()
```

AST · строки 4004–4015

```
4006 Если (!FMath::IsNearlyZero(TimeScale))
4008   Записывает в CachedTimeScale значение TimeScale
4009   Записывает в TimeScale значение 0.0f
4011 Иначе
4013   Записывает в TimeScale значение CachedTimeScale
```

<a id="sym-360730"></a>

## FCascade::IsPlayChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4017 · function

```
bool FCascade::IsPlayChecked() const
```

Результат определяет оператор > для левого операнда TimeScale и правого операнда KINDA_SMALL_NUMBER.

AST · строки 4017–4020

```
4019 Возвращает TimeScale > KINDA_SMALL_NUMBER
```

<a id="sym-360731"></a>

## FCascade::OnAnimSpeed

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4022 · function

```
void FCascade::OnAnimSpeed(float Speed)
```

Выполняет присваивание TimeScale из Speed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4022–4025

```
4024 Записывает в TimeScale значение Speed
```

<a id="sym-360732"></a>

## FCascade::IsAnimSpeedChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4027 · function

```
bool FCascade::IsAnimSpeedChecked(float Speed) const
```

AST · строки 4027–4037

```
4029 Если (TimeScale > KINDA_SMALL_NUMBER)
4031   Возвращает FMath::IsNearlyEqual(TimeScale, Speed)
4033 Иначе
4035   Возвращает FMath::IsNearlyEqual(CachedTimeScale, Speed)
```

<a id="sym-360733"></a>

## FCascade::OnToggleLoopSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4039 · function

```
void FCascade::OnToggleLoopSystem()
```

AST · строки 4039–4047

```
4041 Записывает в bIsToggleLoopSystem значение !bIsToggleLoopSystem
4043 Если (!bIsToggleLoopSystem)
4045   Записывает в bIsPendingReset значение false
```

<a id="sym-360734"></a>

## FCascade::IsToggleLoopSystemChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4049 · function

```
bool FCascade::IsToggleLoopSystemChecked() const
```

AST · строки 4049–4052

```
4051 Возвращает bIsToggleLoopSystem
```

<a id="sym-360735"></a>

## FCascade::OnToggleRealtime

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4054 · function

```
void FCascade::OnToggleRealtime()
```

AST · строки 4054–4060

```
4056 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
4058   Вызывает PreviewViewport->GetViewportClient()->ToggleRealtime()
```

<a id="sym-360736"></a>

## FCascade::IsToggleRealtimeChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4062 · function

```
bool FCascade::IsToggleRealtimeChecked() const
```

AST · строки 4062–4072

```
4064 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
4066   Возвращает PreviewViewport->GetViewportClient()->IsRealtime()
4068 Иначе
4070   Возвращает false
```

<a id="sym-360737"></a>

## FCascade::OnBackgroundColor

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4074 · function

```
void FCascade::OnBackgroundColor()
```

AST · строки 4074–4095

```
4076 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
4078   Если (UParticleSystem* LocalParticleSystem = GetParticleSystem())
4080     Объявляет — TWeakObjectPtr<UParticleSystem> WeakParticleSystem = LocalParticleSystem;
4081     Объявляет — FColorPickerArgs PickerArgs = FColorPickerArgs(LocalParticleSystem->BackgroundColor, FOnLinearColorValueChanged::CreateLambda([WeakParticleSystem](FLinearColor NewValue) { if (UParticleSystem* PinnedParticleSystem = WeakParticleSystem.Get()) { PinnedParticleSystem->BackgroundColor = NewValue.ToFColorSRGB(); } }));
4088     Записывает в PickerArgs.bClampValue значение true
4089     Записывает в PickerArgs.ParentWidget значение PreviewViewport
4090     Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
4092     Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-360738"></a>

## FCascade::OnBackgroundColor::__anon273ba8680102

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4082 · function

```
FCascade::OnBackgroundColor::__anon273ba8680102(FLinearColor NewValue)
```

Лямбда AST · строки 4082–4087

```
4081 Захват лямбды — [WeakParticleSystem]
4083 Если (UParticleSystem* PinnedParticleSystem = WeakParticleSystem.Get())
4085   Записывает в PinnedParticleSystem->BackgroundColor значение NewValue.ToFColorSRGB()
```

<a id="sym-360739"></a>

## FCascade::OnToggleWireframeSphere

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4097 · function

```
void FCascade::OnToggleWireframeSphere()
```

AST · строки 4097–4122

```
4099 Если (!IsDrawOptionEnabled(FCascadeEdPreviewViewportClient::WireSphere))
4101   Объявляет — FString DefaultText = FString::Printf(TEXT("%.2f"), PreviewViewport->GetViewportClient()->GetWireSphereRadius());
4102   Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(NSLOCTEXT("Cascade", "SphereRadius", "Sphere Radius: ")) .DefaultText(FText::FromString(DefaultText)) .OnTextCommitted(this, &FCascade::SphereRadiusCommitted) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false);
4110   Записывает в EntryMenu значение FSlateApplication::Get().PushMenu( PreviewViewport.ToSharedRef(), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
4118 Иначе
4120   Вызывает ToggleDrawOption(FCascadeEdPreviewViewportClient::WireSphere)
```

<a id="sym-360740"></a>

## FCascade::IsToggleWireframeSphereChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4124 · function

```
bool FCascade::IsToggleWireframeSphereChecked() const
```

Возвращает результат IsDrawOptionEnabled с аргументами FCascadeEdPreviewViewportClient::WireSphere. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4124–4127

```
4126 Возвращает IsDrawOptionEnabled(FCascadeEdPreviewViewportClient::WireSphere)
```

<a id="sym-360741"></a>

## FCascade::OnUndo

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4129 · function

```
void FCascade::OnUndo()
```

AST · строки 4129–4136

```
4131 Если (GEditor->Trans->Undo())
4133   Вызывает ForceUpdate()
4134   Вызывает OnRestartInLevel()
```

<a id="sym-360742"></a>

## FCascade::OnRedo

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4138 · function

```
void FCascade::OnRedo()
```

AST · строки 4138–4145

```
4140 Если (GEditor->Trans->Redo())
4142   Вызывает ForceUpdate()
4143   Вызывает OnRestartInLevel()
```

<a id="sym-360743"></a>

## FCascade::OnRegenerateLowestLODDuplicatingHighest

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4147 · function

```
void FCascade::OnRegenerateLowestLODDuplicatingHighest()
```

AST · строки 4147–4151

```
4149 Объявляет — bool bDupeHighest = true;
4150 Вызывает RegenerateLowestLOD(bDupeHighest)
```

<a id="sym-360744"></a>

## FCascade::OnRegenerateLowestLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4153 · function

```
void FCascade::OnRegenerateLowestLOD()
```

AST · строки 4153–4157

```
4155 Объявляет — bool bDupeHighest = false;
4156 Вызывает RegenerateLowestLOD(bDupeHighest)
```

<a id="sym-360745"></a>

## FCascade::OnDetailMode

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4159 · function

```
void FCascade::OnDetailMode(EDetailMode InDetailMode)
```

AST · строки 4159–4181

```
4161 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
4163   Если (DetailMode == InDetailMode)
4165     Завершает вызов без значения
4169   Цикл — for (TObjectIterator<UParticleSystemComponent> It;It;++It)
4171     Если (It->Template == ParticleSystemComponent->Template)
4173       Записывает в It->EditorDetailMode значение GEngine->bEnableEditorPSysRealtimeLOD ? GetCachedScalabilityCVars().DetailMode : InDetailMode
4177   Записывает в DetailMode значение InDetailMode
4179   Вызывает RestartParticleSystem()
```

<a id="sym-360746"></a>

## FCascade::IsDetailModeChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4183 · function

```
bool FCascade::IsDetailModeChecked(EDetailMode InDetailMode) const
```

Результат определяет оператор == для левого операнда DetailMode и правого операнда InDetailMode.

AST · строки 4183–4186

```
4185 Возвращает DetailMode == InDetailMode
```

<a id="sym-360747"></a>

## FCascade::OnSignificance

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4188 · function

```
void FCascade::OnSignificance(EParticleSignificanceLevel InSignificance)
```

AST · строки 4188–4209

```
4190 Если (PreviewViewport.IsValid() && PreviewViewport->GetViewportClient().IsValid())
4192   Если (RequiredSignificance == InSignificance)
4194     Завершает вызов без значения
4198   Цикл — for (TObjectIterator<UParticleSystemComponent> It; It; ++It)
4200     Если (It->Template == ParticleSystemComponent->Template)
4202       Вызывает It->SetManagingSignificance(true)
4203       Вызывает It->SetRequiredSignificance(InSignificance)
4207   Записывает в RequiredSignificance значение InSignificance
```

<a id="sym-360748"></a>

## FCascade::IsSignificanceChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4211 · function

```
bool FCascade::IsSignificanceChecked(EParticleSignificanceLevel InSignificance) const
```

Результат определяет оператор == для левого операнда RequiredSignificance и правого операнда InSignificance.

AST · строки 4211–4214

```
4213 Возвращает RequiredSignificance == InSignificance
```

<a id="sym-360749"></a>

## FCascade::OnJumpToLowestLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4216 · function

```
void FCascade::OnJumpToLowestLOD()
```

AST · строки 4216–4237

```
4218 Если (ParticleSystem->Emitters.Num() == 0)
4220   Завершает вызов без значения
4223 Объявляет — int32 Value = 0;
4225 Вызывает SetLODValue(Value)
4226 Вызывает SetSelectedModule(SelectedEmitter, SelectedModule)
4228 Если (PreviewViewport.IsValid())
4230   Вызывает PreviewViewport->RefreshViewport()
4233 Если (EmitterCanvas.IsValid())
4235   Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360750"></a>

## FCascade::OnJumpToLowerLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4239 · function

```
void FCascade::OnJumpToLowerLOD()
```

AST · строки 4239–4279

```
4241 Если (ParticleSystem->Emitters.Num() == 0)
4243   Завершает вызов без значения
4246 Объявляет — int32 LODValue = GetCurrentlySelectedLODLevelIndex();
4250 Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[0];
4251 Если (Emitter)
4254   Цикл — for (int32 LODIndex = Emitter->LODLevels.Num() - 1; LODIndex >= 0; LODIndex--)
4256     Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[LODIndex];
4257     Если (LODLevel)
4259       Если (LODLevel->Level < LODValue)
4261         Вызывает SetLODValue(LODLevel->Level)
4262         Вызывает SetSelectedModule(SelectedEmitter, SelectedModule)
4264         Если (PreviewViewport.IsValid())
4266           Вызывает PreviewViewport->RefreshViewport()
4269         Если (EmitterCanvas.IsValid())
4271           Вызывает EmitterCanvas->RefreshViewport()
4274         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-360751"></a>

## FCascade::OnAddLODAfterCurrent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4281 · function

```
void FCascade::OnAddLODAfterCurrent()
```

AST · строки 4281–4285

```
4283 Объявляет — bool bBeforeCurrent = false;
4284 Вызывает AddLOD(bBeforeCurrent)
```

<a id="sym-360752"></a>

## FCascade::OnAddLODBeforeCurrent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4287 · function

```
void FCascade::OnAddLODBeforeCurrent()
```

AST · строки 4287–4291

```
4289 Объявляет — bool bBeforeCurrent = true;
4290 Вызывает AddLOD(bBeforeCurrent)
```

<a id="sym-360753"></a>

## FCascade::OnJumpToHigherLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4293 · function

```
void FCascade::OnJumpToHigherLOD()
```

AST · строки 4293–4331

```
4295 Если (ParticleSystem->Emitters.Num() == 0)
4297   Завершает вызов без значения
4300 Объявляет — int32 LODValue = GetCurrentlySelectedLODLevelIndex();
4303 Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[0];
4304 Если (Emitter)
4306   Цикл — for (int32 LODIndex = 0; LODIndex < Emitter->LODLevels.Num(); LODIndex++)
4308     Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[LODIndex];
4309     Если (LODLevel)
4311       Если (LODLevel->Level > LODValue)
4313         Вызывает SetLODValue(LODLevel->Level)
4314         Вызывает SetSelectedModule(SelectedEmitter, SelectedModule)
4316         Если (PreviewViewport.IsValid())
4318           Вызывает PreviewViewport->RefreshViewport()
4321         Если (EmitterCanvas.IsValid())
4323           Вызывает EmitterCanvas->RefreshViewport()
4326         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-360754"></a>

## FCascade::OnJumpToHighestLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4333 · function

```
void FCascade::OnJumpToHighestLOD()
```

AST · строки 4333–4354

```
4335 Если (ParticleSystem->Emitters.Num() == 0)
4337   Завершает вызов без значения
4340 Объявляет — int32 Value = ParticleSystem->Emitters[0]->LODLevels.Num() - 1;
4342 Вызывает SetLODValue(Value)
4343 Вызывает SetSelectedModule(SelectedEmitter, SelectedModule)
4345 Если (PreviewViewport.IsValid())
4347   Вызывает PreviewViewport->RefreshViewport()
4350 Если (EmitterCanvas.IsValid())
4352   Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360755"></a>

## FCascade::OnJumpToLODIndex

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4356 · function

```
void FCascade::OnJumpToLODIndex(int32 LODLevel)
```

AST · строки 4356–4377

```
4358 Если (ParticleSystem->Emitters.Num() == 0)
4360   Завершает вызов без значения
4363 Объявляет — int32 Value = FMath::Clamp(LODLevel, 0, ParticleSystem->Emitters[0]->LODLevels.Num() - 1);
4365 Вызывает SetLODValue(Value)
4366 Вызывает SetSelectedModule(SelectedEmitter, SelectedModule)
4368 Если (PreviewViewport.IsValid())
4370   Вызывает PreviewViewport->RefreshViewport()
4373 Если (EmitterCanvas.IsValid())
4375   Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360756"></a>

## FCascade::OnDeleteLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4379 · function

```
void FCascade::OnDeleteLOD()
```

AST · строки 4379–4498

```
4381 Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[0];
4382 Если (Emitter == NULL)
4384   Завершает вызов без значения
4387 Если (bIsSoloing == true)
4389   Если (PromptForCancellingSoloingMode( NSLOCTEXT("UnrealEd", "CascadeLODDelete", "Delete LOD") ) == false)
4391     Завершает вызов без значения
4395 Объявляет — int32 Selection = GetCurrentlySelectedLODLevelIndex();
4396 Если ((Selection < 0) || ((Selection == 0) && (Emitter->LODLevels.Num() == 1)))
4398   Объявляет — FNotificationInfo Info( NSLOCTEXT("UnrealEd", "CascadeCantDeleteLOD", "Can't delete - only LOD level") );
4399   Записывает в Info.ExpireDuration значение 3.0f
4400   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
4401   Завершает вызов без значения
4404 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "CascadeDeleteLOD", "Delete LOD");
4407 Вызывает BeginTransaction( Transaction )
4408 Вызывает ModifyParticleSystem(true)
4411 Цикл — for (int32 LODIndex = 0; LODIndex < Emitter->LODLevels.Num(); LODIndex++)
4413   Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[LODIndex];
4414   Если (LODLevel)
4416     Если ((LODLevel->Level == Selection) && (ParticleSystem->LODDistances.Num() > LODLevel->Level))
4418       Вызывает ParticleSystem->LODDistances.RemoveAt(LODLevel->Level)
4419       Выходит из ближайшего цикла или switch — break;
4424 Цикл — for (int32 LODIndex = 0; LODIndex < Emitter->LODLevels.Num(); LODIndex++)
4426   Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[LODIndex];
4427   Если (LODLevel)
4429     Если ((LODLevel->Level == Selection) && (ParticleSystem->LODSettings.Num() > LODLevel->Level))
4431       Вызывает ParticleSystem->LODSettings.RemoveAt(LODLevel->Level)
4432       Выходит из ближайшего цикла или switch — break;
4438 Цикл — for (int32 EmitterIndex = 0; EmitterIndex < ParticleSystem->Emitters.Num(); EmitterIndex++)
4440   Записывает в Emitter значение ParticleSystem->Emitters[EmitterIndex]
4441   Если (Emitter)
4443     Цикл — for (int32 LODIndex = 0; LODIndex < Emitter->LODLevels.Num(); LODIndex++)
4445       Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[LODIndex];
4446       Если (LODLevel)
4448         Если (LODLevel->Level == Selection)
4451           Обновляет LODLevel->RequiredModule->LODValidity операцией &= с ~(1 << LODLevel->Level)
4452           Обновляет LODLevel->SpawnModule->LODValidity операцией &= с ~(1 << LODLevel->Level)
4453           Если (LODLevel->TypeDataModule)
4455             Обновляет LODLevel->TypeDataModule->LODValidity операцией &= с ~(1 << LODLevel->Level)
4458           Цикл — for (int32 ModuleIndex = 0; ModuleIndex < LODLevel->Modules.Num(); ModuleIndex++)
4460             Объявляет — UParticleModule* PModule = LODLevel->Modules[ModuleIndex];
4461             Если (PModule)
4463               Обновляет PModule->LODValidity операцией &= с ~(1 << LODLevel->Level)
4468           Вызывает Emitter->LODLevels.RemoveAt(LODIndex)
4470           Цикл — for (; LODIndex < Emitter->LODLevels.Num(); LODIndex++)
4472             Объявляет — UParticleLODLevel* RemapLODLevel = Emitter->LODLevels[LODIndex];
4473             Если (RemapLODLevel)
4475               Вызывает RemapLODLevel->SetLevelIndex(RemapLODLevel->Level - 1)
4478           Выходит из ближайшего цикла или switch — break;
4485 Вызывает ParticleSystem->SetupSoloing()
4487 Вызывает check(bTransactionInProgress)
4488 Вызывает EndTransaction( Transaction )
4490 Если (FEngineAnalytics::IsAvailable())
4492   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Cascade.DeleteLOD"), FAnalyticsEventAttribute(TEXT("Index"), Selection))
4495 Вызывает ForceUpdate()
4497 Вызывает OnRestartInLevel()
```

<a id="sym-360757"></a>

## FCascade::OnDeleteModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4500 · function

```
void FCascade::OnDeleteModule(bool bConfirm)
```

AST · строки 4500–4685

```
4502 Если (!SelectedModule || !SelectedEmitter)
4504   Завершает вызов без значения
4507 Если (SelectedEmitter->bCollapsed == true)
4510   Завершает вызов без значения
4513 Если (SelectedModuleIndex == INDEX_NONE)
4515   Завершает вызов без значения
4518 Если ((SelectedModuleIndex == INDEX_REQUIREDMODULE) || (SelectedModuleIndex == INDEX_SPAWNMODULE))
4521   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Cascade_NoDeleteRequiredOrSpawn", "The Required and Spawn modules may not be deleted."))
4522   Завершает вызов без значения
4525 Объявляет — int32 CurrLODSetting = GetCurrentlySelectedLODLevelIndex();
4526 Если (CurrLODSetting != 0)
4529   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Cascade_ModuleDeleteLODWarning", "Attempting to delete module while not on highest LOD (0)"))
4530   Завершает вызов без значения
4536 Объявляет — UParticleLODLevel* LODLevel = SelectedEmitter->LODLevels[0];
4537 Объявляет — UParticleModule* CheckModule;
4538 Объявляет — bool bEnabledStateDifferent = false;
4539 Объявляет — bool bEnabled = SelectedModule->bEnabled;
4540 Цикл — for (int32 LODIndex = 1; (LODIndex < SelectedEmitter->LODLevels.Num()) && !bEnabledStateDifferent; LODIndex++)
4542   Записывает в LODLevel значение SelectedEmitter->LODLevels[LODIndex]
4543   Выбор ветви — switch (SelectedModuleIndex)
4545     Ветка INDEX_TYPEDATAMODULE
4546       Записывает в CheckModule значение LODLevel->TypeDataModule
4547       Выходит из ближайшего цикла или switch — break;
4548     Ветка default
4549       Записывает в CheckModule значение LODLevel->Modules[SelectedModuleIndex]
4550       Выходит из ближайшего цикла или switch — break;
4553   Вызывает check(CheckModule)
4555   Если (LODLevel->IsModuleEditable(CheckModule))
4557     Записывает в bEnabledStateDifferent значение true
4561 Если ((bConfirm == true) && (bEnabledStateDifferent == true))
4563   Если ( EAppReturnType::Yes != FMessageDialog::Open(EAppMsgType::YesNo, NSLOCTEXT("UnrealEd", "ModuleDeleteConfirm", "Module state is different in other LOD levels.\nAre you sure you want to delete it?")) )
4565     Завершает вызов без значения
4570 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "DeleteSelectedModule", "Delete Selected Module");
4572 Вызывает BeginTransaction( Transaction )
4573 Вызывает ModifySelectedObjects()
4574 Вызывает ModifyParticleSystem()
4576 Вызывает ParticleSystem->PreEditChange(NULL)
4579 Объявляет — int32 DeleteModuleIndex = -1;
4580 Объявляет — FString ModuleName;
4582 Объявляет — UParticleLODLevel* HighLODLevel = SelectedEmitter->GetLODLevel(0);
4583 Вызывает check(HighLODLevel)
4584 Цикл — for (int32 ModuleIndex = 0; ModuleIndex < HighLODLevel->Modules.Num(); ModuleIndex++)
4586   Объявляет — UParticleModule* CheckModule = HighLODLevel->Modules[ModuleIndex];
4587   Если (CheckModule == SelectedModule)
4589     Записывает в DeleteModuleIndex значение ModuleIndex
4590     Записывает в ModuleName значение CheckModule->GetClass()->GetName()
4591     Выходит из ближайшего цикла или switch — break;
4595 Если (SelectedModule->IsDisplayedInCurveEd(CurveEditor->GetEdSetup()) && !GetIsModuleShared(SelectedModule))
4598   Вызывает SelectedModule->RemoveModuleCurvesFromEditor(CurveEditor->GetEdSetup())
4599   Вызывает CurveEditor->CurveChanged()
4603 Цикл — for (int32 LODIndex = 1; LODIndex < SelectedEmitter->LODLevels.Num(); LODIndex++)
4605   Объявляет — UParticleLODLevel* LODLevel = SelectedEmitter->GetLODLevel(LODIndex);
4606   Если (LODLevel)
4608     Объявляет — UParticleModule* Module;
4610     Если (DeleteModuleIndex >= 0)
4612       Записывает в Module значение LODLevel->Modules[DeleteModuleIndex]
4614     Иначе
4616       Записывает в Module значение LODLevel->TypeDataModule
4619     Если (Module)
4621       Вызывает Module->RemoveModuleCurvesFromEditor(CurveEditor->GetEdSetup())
4622       Вызывает CurveEditor->CurveChanged()
4627 Вызывает CurveEditor->RefreshViewport()
4629 Объявляет — bool bNeedsListUpdated = false;
4631 Цикл — for (int32 LODIndex = 0; LODIndex < SelectedEmitter->LODLevels.Num(); LODIndex++)
4633   Объявляет — UParticleLODLevel* LODLevel = SelectedEmitter->GetLODLevel(LODIndex);
4636   Объявляет — UParticleModule* CheckModule;
4638   Если (DeleteModuleIndex >= 0)
4640     Записывает в CheckModule значение LODLevel->Modules[DeleteModuleIndex]
4642   Иначе
4644     Записывает в CheckModule значение LODLevel->TypeDataModule
4647   Если (CheckModule)
4649     Если (CheckModule->IsA(UParticleModuleTypeDataBase::StaticClass()))
4651       Вызывает check(LODLevel->TypeDataModule == CheckModule)
4652       Записывает в LODLevel->TypeDataModule значение NULL
4654     Иначе
4654       Если (CheckModule->IsA(UParticleModuleEventGenerator::StaticClass()))
4656         Записывает в LODLevel->EventGenerator значение NULL
4658     Вызывает LODLevel->Modules.Remove(CheckModule)
4659     Записывает в bNeedsListUpdated значение true
4663 Если (bNeedsListUpdated)
4665   Вызывает SelectedEmitter->UpdateModuleLists()
4668 Вызывает ParticleSystem->PostEditChange()
4670 Вызывает EndTransaction( Transaction )
4672 Если (FEngineAnalytics::IsAvailable())
4674   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Cascade.DeleteModule"), TEXT("Class"), ModuleName)
4677 Вызывает SetSelectedEmitter(SelectedEmitter)
4679 Если (EmitterCanvas.IsValid())
4681   Вызывает EmitterCanvas->RefreshViewport()
4684 Вызывает ParticleSystem->MarkPackageDirty()
```

<a id="sym-360758"></a>

## FCascade::OnRefreshModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4687 · function

```
void FCascade::OnRefreshModule()
```

AST · строки 4687–4693

```
4689 Если (SelectedModule && SelectedEmitter)
4691   Вызывает SelectedModule->RefreshModule(ParticleSystem->CurveEdSetup, SelectedEmitter, GetCurrentlySelectedLODLevelIndex())
```

<a id="sym-360759"></a>

## FCascade::OnSyncMaterial

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4695 · function

```
void FCascade::OnSyncMaterial()
```

AST · строки 4695–4710

```
4697 Объявляет — TArray<UObject*> Objects;
4699 Если (SelectedModule)
4701   Объявляет — UParticleModuleRequired* RequiredModule = Cast<UParticleModuleRequired>(SelectedModule);
4702   Если (RequiredModule)
4704     Вызывает Objects.Add(RequiredModule->Material)
4709 Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-360760"></a>

## FCascade::OnUseMaterial

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4712 · function

```
void FCascade::OnUseMaterial()
```

AST · строки 4712–4732

```
4714 Если (SelectedModule && SelectedEmitter)
4716   Объявляет — UParticleModuleRequired* RequiredModule = Cast<UParticleModuleRequired>(SelectedModule);
4717   Если (RequiredModule)
4719     Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
4720     Объявляет — UObject* Obj = GEditor->GetSelectedObjects()->GetTop(UMaterialInterface::StaticClass());
4721     Если (Obj)
4723       Объявляет — UMaterialInterface* SelectedMaterial = Cast<UMaterialInterface>(Obj);
4724       Если (SelectedMaterial)
4726         Записывает в RequiredModule->Material значение SelectedMaterial
4727         Вызывает SelectedEmitter->PostEditChange()
```

<a id="sym-360761"></a>

## FCascade::OnDupeFromHigher

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4734 · function

```
void FCascade::OnDupeFromHigher()
```

AST · строки 4734–4739

```
4736 Объявляет — bool bDoShare = false;
4737 Объявляет — bool bUseHighest = false;
4738 Вызывает DuplicateModule(bDoShare, bUseHighest)
```

<a id="sym-360762"></a>

## FCascade::OnShareFromHigher

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4741 · function

```
void FCascade::OnShareFromHigher()
```

AST · строки 4741–4746

```
4743 Объявляет — bool bDoShare = true;
4744 Объявляет — bool bUseHighest = false;
4745 Вызывает DuplicateModule(bDoShare, bUseHighest)
```

<a id="sym-360763"></a>

## FCascade::OnDupeFromHighest

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4748 · function

```
void FCascade::OnDupeFromHighest()
```

AST · строки 4748–4753

```
4750 Объявляет — bool bDoShare = false;
4751 Объявляет — bool bUseHighest = true;
4752 Вызывает DuplicateModule(bDoShare, bUseHighest)
```

<a id="sym-360764"></a>

## FCascade::OnSetRandomSeed

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4755 · function

```
void FCascade::OnSetRandomSeed()
```

AST · строки 4755–4783

```
4757 Если ((SelectedModule != NULL) && (SelectedModule->SupportsRandomSeed()))
4759   Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "CASC_SetRandomSeed", "Set Random Seed");
4761   Вызывает BeginTransaction( Transaction )
4763   Вызывает ParticleSystem->PreEditChange(NULL)
4764   Вызывает ParticleSystemComponent->PreEditChange(NULL)
4766   Объявляет — int32 RandomSeed = FMath::RoundToInt(static_cast<float>(RAND_MAX) * RandomStream.FRand());
4767   Если (SelectedModule->SetRandomSeedEntry(0, RandomSeed) == false)
4769     Вызывает UE_LOGF(LogCascade, Warning, "Failed to set random seed entry on module %ls", *(SelectedModule->GetClass()->GetName()))
4772   Вызывает ParticleSystemComponent->PostEditChange()
4773   Вызывает ParticleSystem->PostEditChange()
4775   Вызывает EndTransaction( Transaction )
4778   Если (EmitterCanvas.IsValid())
4780     Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360765"></a>

## FCascade::OnConvertToSeeded

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4785 · function

```
void FCascade::OnConvertToSeeded()
```

AST · строки 4785–4840

```
4787 Если ((SelectedModule != NULL) && (SelectedModule->SupportsRandomSeed() == false))
4790   Объявляет — UClass* CurrentClass = SelectedModule->GetClass();
4791   Вызывает check(CurrentClass)
4792   Объявляет — FString ClassName = CurrentClass->GetName();
4793   Вызывает UE_LOGF(LogCascade, Log, "Non-seeded module %ls", *ClassName)
4795   Объявляет — FString SeededClassName = ClassName + TEXT("_Seeded");
4796   Объявляет — UClass* SeededClass = UClass::TryFindTypeSlow<UClass>(SeededClassName);
4797   Если (SeededClass != NULL)
4800     Объявляет — UParticleLODLevel* BaseLODLevel = GetCurrentlySelectedLODLevel();
4801     Если (BaseLODLevel != NULL)
4803       Вызывает check(BaseLODLevel->Level == 0)
4805       Объявляет — int32 ConvertModuleIdx = INDEX_NONE;
4806       Цикл — for (int32 CheckModuleIdx = 0; CheckModuleIdx < BaseLODLevel->Modules.Num(); CheckModuleIdx++)
4808         Если (BaseLODLevel->Modules[CheckModuleIdx] == SelectedModule)
4810           Записывает в ConvertModuleIdx значение CheckModuleIdx
4811           Выходит из ближайшего цикла или switch — break;
4815       Вызывает check(ConvertModuleIdx != INDEX_NONE)
4817       Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "CASC_ConvertToSeeded", "Convert To Seeded");
4820       Вызывает BeginTransaction( Transaction )
4821       Если (ConvertModuleToSeeded(ParticleSystem, SelectedEmitter, ConvertModuleIdx, SeededClass, true) == false)
4823         Вызывает UE_LOGF(LogCascade, Warning, "Failed to convert module!")
4825       Вызывает EndTransaction(Transaction)
4828       Объявляет — FParticleResetContext ResetCtx;
4829       Вызывает ResetCtx.AddTemplate(ParticleSystem)
4831       Вызывает SetSelectedModule(SelectedEmitter, BaseLODLevel->Modules[ConvertModuleIdx])
4833       Если (EmitterCanvas.IsValid())
4835         Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360766"></a>

## ParticleSystem_DumpInfo

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4842 · function

```
void ParticleSystem_DumpInfo(UParticleSystem * InParticleSystem)
```

AST с фрагментами · строки 4842–4884

```
4844 Ветка препроцессора — #if UE_BUILD_DEBUG
4845   Если (InParticleSystem != NULL)
4847     Вызывает UE_LOGF(LogCascade, Log, "Dumping info for %ls", *(InParticleSystem->GetPathName()))
4848     Вызывает UE_LOGF(LogCascade, Log, "\tEmitterCount = %d", InParticleSystem->Emitters.Num())
4849     Цикл — for (int32 EmitterIdx = 0; EmitterIdx < InParticleSystem->Emitters.Num(); EmitterIdx++)
4851       Вызывает UE_LOGF(LogCascade, Log, "\t\tEmitter %d", EmitterIdx)
4852       Объявляет — UParticleEmitter* Emitter = InParticleSystem->Emitters[EmitterIdx];
4853       Если (Emitter != NULL)
4855         Вызывает UE_LOGF(LogCascade, Log, "\t\t\tLODLevels %d", Emitter->LODLevels.Num())
4856         Цикл — for (int32 LODIdx = 0; LODIdx < Emitter->LODLevels.Num(); LODIdx++)
4858           Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[LODIdx];
4859           Если (LODLevel != NULL)
4861             Вызывает UE_LOGF(LogCascade, Log, "\t\t\t\tLODLevel %d", LODIdx)
4862             Объявляет — FString ModuleDump = TEXT("\t\t\t\t");
4864             Цикл — for (int32 ModuleIdx = 0; ModuleIdx < LODLevel->Modules.Num(); ModuleIdx++)
4866               Объявляет — UParticleModule* Module = LODLevel->Modules[ModuleIdx];
4867               Обновляет ModuleDump операцией += с FString::Printf(TEXT("0x%08" PTRINT_FMT ","), PTRINT(Module))
4869             Вызывает UE_LOGF(LogCascade, Log, "%ls", *ModuleDump)
4871           Иначе
4873             Вызывает UE_LOGF(LogCascade, Log, "\t\t\t\t*** NULL")
4877       Иначе
4879         Вызывает UE_LOGF(LogCascade, Log, "\t\t\t*** NULL")
```

<a id="sym-360767"></a>

## FCascade::ConvertModuleToSeeded

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4886 · function

```
bool FCascade::ConvertModuleToSeeded(UParticleSystem * ParticleSystem,UParticleEmitter * InEmitter,int32 InModuleIdx,UClass * InSeededClass,bool bInUpdateModuleLists)
```

AST · строки 4886–4973

```
4888 Вызывает ParticleSystem_DumpInfo(ParticleSystem)
4890 Цикл — for (int32 LODIdx = 0; LODIdx < InEmitter->LODLevels.Num(); LODIdx++)
4892   Объявляет — UParticleLODLevel* LODLevel = InEmitter->LODLevels[LODIdx];
4893   Объявляет — UParticleModule* ConvertModule = LODLevel->Modules[InModuleIdx];
4894   Вызывает check(ConvertModule != NULL)
4896   Объявляет — UParticleModule* NewModule = ConvertModule;
4897   Если ((LODIdx == 0) || ((ConvertModule->LODValidity & (1 << (LODIdx - 1))) == 0))
4899     Записывает в NewModule значение CastChecked<UParticleModule>(StaticDuplicateObject(ConvertModule, ParticleSystem, NAME_None, RF_AllFlags, InSeededClass))
4902     Записывает в NewModule->bSupportsRandomSeed значение true
4904     Объявляет — FParticleRandomSeedInfo* RandSeedInfo = NewModule->GetRandomSeedInfo();
4905     Если (RandSeedInfo != NULL)
4907       Записывает в RandSeedInfo->bResetSeedOnEmitterLooping значение true
4908       Вызывает RandSeedInfo->RandomSeeds.Add(FMath::TruncToInt(RandomStream.FRand() * static_cast<float>(UINT_MAX)))
4913   Вызывает LODLevel->Modify()
4914   Записывает в LODLevel->Modules[InModuleIdx] значение NewModule
4915   Цикл — for (int32 SubLODIdx = LODIdx + 1; SubLODIdx < InEmitter->LODLevels.Num(); SubLODIdx++)
4918     Объявляет — UParticleLODLevel* SubLODLevel = InEmitter->LODLevels[SubLODIdx];
4919     Если (SubLODLevel != NULL)
4921       Если (SubLODLevel->Modules[InModuleIdx] == ConvertModule)
4923         Вызывает SubLODLevel->Modify()
4924         Записывает в SubLODLevel->Modules[InModuleIdx] значение NewModule
4930   Цикл — for (int32 EmitterIdx = 0; EmitterIdx < ParticleSystem->Emitters.Num(); EmitterIdx++)
4932     Объявляет — UParticleEmitter* OtherEmitter = ParticleSystem->Emitters[EmitterIdx];
4933     Если (OtherEmitter != InEmitter)
4935       Объявляет — UParticleLODLevel* OtherLODLevel = OtherEmitter->LODLevels[LODIdx];
4936       Если (OtherLODLevel != NULL)
4938         Цикл — for (int32 OtherModuleIdx = 0; OtherModuleIdx < OtherLODLevel->Modules.Num(); OtherModuleIdx++)
4940           Объявляет — UParticleModule* OtherModule = OtherLODLevel->Modules[OtherModuleIdx];
4941           Если (OtherModule == ConvertModule)
4943             Вызывает OtherLODLevel->Modify()
4944             Записывает в OtherLODLevel->Modules[OtherModuleIdx] значение NewModule
4945             Цикл — for (int32 OtherSubLODIdx = LODIdx + 1; OtherSubLODIdx < OtherEmitter->LODLevels.Num(); OtherSubLODIdx++)
4948               Объявляет — UParticleLODLevel* OtherSubLODLevel = OtherEmitter->LODLevels[OtherSubLODIdx];
4949               Если (OtherSubLODLevel != NULL)
4951                 Если (OtherSubLODLevel->Modules[InModuleIdx] == ConvertModule)
4953                   Вызывает OtherSubLODLevel->Modify()
4954                   Записывает в OtherSubLODLevel->Modules[InModuleIdx] значение NewModule
4965 Если (bInUpdateModuleLists == true)
4967   Вызывает ParticleSystem->UpdateAllModuleLists()
4970 Вызывает ParticleSystem_DumpInfo(ParticleSystem)
4972 Возвращает true
```

<a id="sym-360768"></a>

## FCascade::ConvertAllModulesToSeeded

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 4975 · function

```
bool FCascade::ConvertAllModulesToSeeded(UParticleSystem * ParticleSystem)
```

AST · строки 4975–5040

```
4977 Объявляет — bool bResult = true;
4978 Цикл — for (int32 EmitterIdx = 0; EmitterIdx < ParticleSystem->Emitters.Num(); EmitterIdx++)
4980   Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[EmitterIdx];
4981   Если (Emitter != NULL)
4983     Объявляет — UParticleLODLevel* LODLevel = Emitter->LODLevels[0];
4984     Если (LODLevel != NULL)
4986       Цикл — for (int32 ModuleIdx = 0; ModuleIdx < LODLevel->Modules.Num(); ModuleIdx++)
4988         Объявляет — UParticleModule* Module = LODLevel->Modules[ModuleIdx];
4989         Если ((Module != NULL) && (Module->SupportsRandomSeed() == false))
4992           Объявляет — UClass* CurrentClass = Module->GetClass();
4993           Вызывает check(CurrentClass)
4994           Объявляет — FString ClassName = CurrentClass->GetName();
4995           Вызывает UE_LOGF(LogCascade, Log, "Non-seeded module %ls", *ClassName)
4997           Объявляет — FString SeededClassName = ClassName + TEXT("_Seeded");
4998           Объявляет — UClass* SeededClass = UClass::TryFindTypeSlow<UClass>(SeededClassName);
4999           Если (SeededClass != NULL)
5001             Объявляет — TArray<FParticleCurvePair> DistCurves;
5002             Вызывает Module->GetCurveObjects(DistCurves)
5003             Объявляет — bool bHasUniformDistributions = false;
5004             Цикл — for (int32 DistCurveIdx = 0; DistCurveIdx < DistCurves.Num(); DistCurveIdx++)
5006               Объявляет — FParticleCurvePair& Pair = DistCurves[DistCurveIdx];
5007               Объявляет — UDistributionFloatUniform* FloatUniform = Cast<UDistributionFloatUniform>(Pair.CurveObject);
5008               Объявляет — UDistributionFloatUniformCurve* FloatUniformCurve = Cast<UDistributionFloatUniformCurve>(Pair.CurveObject);
5009               Объявляет — UDistributionVectorUniform* VectorUniform = Cast<UDistributionVectorUniform>(Pair.CurveObject);
5010               Объявляет — UDistributionVectorUniformCurve* VectorUniformCurve = Cast<UDistributionVectorUniformCurve>(Pair.CurveObject);
5011               Если (FloatUniform || FloatUniformCurve || VectorUniform || VectorUniformCurve)
5013                 Записывает в bHasUniformDistributions значение true
5014                 Выходит из ближайшего цикла или switch — break;
5018             Если (bHasUniformDistributions == true)
5020               Если (ConvertModuleToSeeded(ParticleSystem, Emitter, ModuleIdx, SeededClass, false) == false)
5022                 Записывает в bResult значение false
5032 Вызывает ParticleSystem->UpdateAllModuleLists()
5034 Если ( bResult )
5036   Вызывает ParticleSystem->MarkPackageDirty()
5039 Возвращает bResult
```

<a id="sym-360769"></a>

## FCascade::OnRenameEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5042 · function

```
void FCascade::OnRenameEmitter()
```

AST · строки 5042–5064

```
5044 Если (!SelectedEmitter)
5046   Завершает вызов без значения
5049 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(NSLOCTEXT("Cascade", "SetEmitterName", "Emitter Name: ")) .DefaultText(FText::FromName( SelectedEmitter->GetEmitterName() )) .OnTextCommitted(this, &FCascade::EmitterNameCommitted) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false);
5057 Записывает в EntryMenu значение FSlateApplication::Get().PushMenu( EmitterCanvas.ToSharedRef(), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-360770"></a>

## FCascade::OnDuplicateEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5066 · function

```
void FCascade::OnDuplicateEmitter(bool bIsShared)
```

AST · строки 5066–5093

```
5069 Если (!SelectedEmitter)
5071   Завершает вызов без значения
5074 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "EmitterDuplicate", "Duplicate Emitter");
5076 Вызывает BeginTransaction( Transaction )
5078 Вызывает ParticleSystem->PreEditChange(NULL)
5079 Вызывает ParticleSystemComponent->PreEditChange(NULL)
5081 Вызывает DuplicateEmitter(SelectedEmitter, ParticleSystem, bIsShared)
5083 Вызывает ParticleSystemComponent->PostEditChange()
5084 Вызывает ParticleSystem->PostEditChange()
5086 Вызывает EndTransaction( Transaction )
5089 Если (EmitterCanvas.IsValid())
5091   Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360771"></a>

## FCascade::OnDeleteEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5095 · function

```
void FCascade::OnDeleteEmitter()
```

AST · строки 5095–5202

```
5097 Если (!SelectedEmitter)
5099   Завершает вызов без значения
5102 Вызывает check(ParticleSystem->Emitters.Contains(SelectedEmitter))
5104 Объявляет — int32 CurrLODSetting = GetCurrentlySelectedLODLevelIndex();
5105 Если (SelectedEmitter->IsLODLevelValid(CurrLODSetting) == false)
5107   Завершает вызов без значения
5110 Если (SelectedEmitter->bCollapsed == true)
5112   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "EmitterDeleteCollapsed", "Can not delete a collapsed emitter.\nExpand it and then delete."))
5113   Завершает вызов без значения
5116 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "DeleteEmitter", "Delete Emitter");
5118 Если (bIsSoloing == true)
5120   Если (PromptForCancellingSoloingMode( Transaction ) == false)
5122     Завершает вызов без значения
5128 Объявляет — UParticleLODLevel* LODLevel = SelectedEmitter->LODLevels[0];
5129 Объявляет — bool bEnabledStateDifferent = false;
5130 Объявляет — bool bEnabled = LODLevel->bEnabled;
5131 Цикл — for (int32 LODIndex = 1; (LODIndex < SelectedEmitter->LODLevels.Num()) && !bEnabledStateDifferent; LODIndex++)
5133   Записывает в LODLevel значение SelectedEmitter->LODLevels[LODIndex]
5134   Если (bEnabled != LODLevel->bEnabled)
5136     Записывает в bEnabledStateDifferent значение true
5138   Иначе
5140     Если (LODLevel->IsModuleEditable(LODLevel->RequiredModule))
5142       Записывает в bEnabledStateDifferent значение true
5144     Если (LODLevel->IsModuleEditable(LODLevel->SpawnModule))
5146       Записывает в bEnabledStateDifferent значение true
5148     Если (LODLevel->TypeDataModule && LODLevel->IsModuleEditable(LODLevel->TypeDataModule))
5150       Записывает в bEnabledStateDifferent значение true
5153     Цикл — for (int32 CheckModIndex = 0; CheckModIndex < LODLevel->Modules.Num(); CheckModIndex++)
5155       Если (LODLevel->IsModuleEditable(LODLevel->Modules[CheckModIndex]))
5157         Записывает в bEnabledStateDifferent значение true
5163 Если (bEnabledStateDifferent == true)
5165   Если ( EAppReturnType::Yes != FMessageDialog::Open(EAppMsgType::YesNo, NSLOCTEXT("UnrealEd", "EmitterDeleteConfirm", "Emitter state is different in other LOD levels.\nAre you sure you want to delete it?")) )
5167     Завершает вызов без значения
5171 Вызывает BeginTransaction( Transaction )
5172 Вызывает ModifyParticleSystem()
5174 Вызывает ParticleSystem->PreEditChange(NULL)
5176 Вызывает SelectedEmitter->RemoveEmitterCurvesFromEditor(CurveEditor->GetEdSetup())
5177 Вызывает CurveEditor->CurveChanged()
5179 Вызывает ParticleSystem->Emitters.Remove(SelectedEmitter)
5181 Вызывает ParticleSystem->PostEditChange()
5183 Вызывает EmitterToThumbnailMap.Remove(SelectedEmitter)
5185 Вызывает SetSelectedEmitter(NULL)
5187 Вызывает ParticleSystem->SetupSoloing()
5189 Вызывает EndTransaction( Transaction )
5191 Если (FEngineAnalytics::IsAvailable())
5193   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Cascade.DeleteEmitter"))
5196 Вызывает ParticleSystem->MarkPackageDirty()
5198 Если (EmitterCanvas.IsValid())
5200   Вызывает EmitterCanvas->RefreshViewport()
```

<a id="sym-360772"></a>

## FCascade::OnExportEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5204 · function

```
void FCascade::OnExportEmitter()
```

Передаёт управление ExportSelectedEmitter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5204–5207

```
5206 Вызывает ExportSelectedEmitter()
```

<a id="sym-360773"></a>

## FCascade::OnExportAll

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5209 · function

```
void FCascade::OnExportAll()
```

AST · строки 5209–5243

```
5211 Если (ParticleSystem->Emitters.Num() <= 0)
5214   Завершает вызов без значения
5217 Объявляет — UParticleEmitter* SaveSelectedEmitter = SelectedEmitter;
5219 Цикл — for (int32 SrcIndex = 0; SrcIndex < ParticleSystem->Emitters.Num(); SrcIndex++)
5221   Объявляет — UParticleEmitter* SrcEmitter = ParticleSystem->Emitters[SrcIndex];
5222   Если (SrcEmitter)
5224     Объявляет — bool bSkipIt = true;
5225     Цикл — for (int32 LODIndex = 0; LODIndex < SrcEmitter->LODLevels.Num(); LODIndex++)
5227       Объявляет — UParticleLODLevel* LODLevel = SrcEmitter->LODLevels[LODIndex];
5228       Если (LODLevel && LODLevel->bEnabled)
5230         Записывает в bSkipIt значение false
5231         Выходит из ближайшего цикла или switch — break;
5235     Если (!bSkipIt)
5237       Записывает в SelectedEmitter значение SrcEmitter
5238       Вызывает ExportSelectedEmitter()
5242 Записывает в SelectedEmitter значение SaveSelectedEmitter
```

<a id="sym-360774"></a>

## FCascade::OnSelectParticleSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5245 · function

```
void FCascade::OnSelectParticleSystem()
```

Передаёт управление SetSelectedEmitter с аргументами NULL. Сам вызов записан как отдельная инструкция.

AST · строки 5245–5248

```
5247 Вызывает SetSelectedEmitter(NULL)
```

<a id="sym-360775"></a>

## FCascade::OnNewEmitterBefore

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5250 · function

```
void FCascade::OnNewEmitterBefore()
```

AST · строки 5250–5254

```
5252 Объявляет — int32 PositionOffset = 0;
5253 Вызывает AddNewEmitter(PositionOffset)
```

<a id="sym-360776"></a>

## FCascade::OnNewEmitterAfter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5256 · function

```
void FCascade::OnNewEmitterAfter()
```

AST · строки 5256–5260

```
5258 Объявляет — int32 PositionOffset = 1;
5259 Вызывает AddNewEmitter(PositionOffset)
```

<a id="sym-360777"></a>

## FCascade::OnRemoveDuplicateModules

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5262 · function

```
void FCascade::OnRemoveDuplicateModules()
```

AST · строки 5262–5278

```
5264 Объявляет — FText Transaction = NSLOCTEXT("UnrealEd", "RemoveDuplicateModules", "Remove Duplicate Modules");
5266 Вызывает BeginTransaction( Transaction )
5267 Вызывает ModifyParticleSystem(true)
5269 Вызывает ParticleSystem->RemoveAllDuplicateModules(false, NULL)
5271 Вызывает check(bTransactionInProgress)
5272 Вызывает EndTransaction( Transaction )
5274 Вызывает ParticleSystem->MarkPackageDirty()
5275 Вызывает ForceUpdate()
5277 Вызывает OnRestartInLevel()
```

<a id="sym-360778"></a>

## FCascade::CloseEntryPopup

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5280 · function

```
void FCascade::CloseEntryPopup()
```

AST · строки 5280–5286

```
5282 Если (EntryMenu.IsValid())
5284   Вызывает EntryMenu.Pin()->Dismiss()
```

<a id="sym-360779"></a>

## UCascadeParticleSystemComponent::UCascadeParticleSystemComponent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5291 · function

```
UCascadeParticleSystemComponent::UCascadeParticleSystemComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5291–5294

```
5292 Инициализирует — : Super(ObjectInitializer)
5293 Пустое тело функции.
```

<a id="sym-360780"></a>

## UCascadeParticleSystemComponent::TickComponent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5296 · function

```
void UCascadeParticleSystemComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 5296–5303

```
5299 Если ( bWarmingUp )
5301   Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-360781"></a>

## UCascadeParticleSystemComponent::CascadeTickComponent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5306 · function

```
void UCascadeParticleSystemComponent::CascadeTickComponent(float DeltaTime,enum ELevelTick TickType)
```

Передаёт управление Super::TickComponent с аргументами  DeltaTime, TickType, NULL . Сам вызов записан как отдельная инструкция.

AST · строки 5306–5310

```
5309 Вызывает Super::TickComponent( DeltaTime, TickType, NULL )
```

<a id="sym-360782"></a>

## UCascadeParticleSystemComponent::ParticleLineCheck

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5314 · function

```
bool UCascadeParticleSystemComponent::ParticleLineCheck(FHitResult & Hit,AActor * SourceActor,const FVector & End,const FVector & Start,const FVector & Extent,const FCollisionObjectQueryParams &)
```

AST · строки 5314–5326

```
5316 Если (bWarmingUp == false)
5318   Если (CascadePreviewViewportPtr && CascadePreviewViewportPtr->GetFloorComponent() && CascadePreviewViewportPtr->GetFloorComponent()->IsVisibleInEditor())
5320     Записывает в Hit значение FHitResult(1.f)
5321     Возвращает CascadePreviewViewportPtr->GetFloorComponent()->SweepComponent( Hit, Start, End, FQuat::Identity, FCollisionShape::MakeBox(Extent) )
5325 Возвращает false
```

<a id="sym-360783"></a>

## UCascadeParticleSystemComponent::UpdateLODInformation

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5328 · function

```
void UCascadeParticleSystemComponent::UpdateLODInformation()
```

AST · строки 5328–5334

```
5330 Если (GetLODLevel() != EditorLODLevel)
5332   Вызывает SetLODLevel(EditorLODLevel)
```

<a id="sym-360784"></a>

## UCascadeConfiguration::UCascadeConfiguration

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5336 · function

```
UCascadeConfiguration::UCascadeConfiguration(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5336–5339

```
5337 Инициализирует — : Super(ObjectInitializer)
5338 Пустое тело функции.
```

<a id="sym-360785"></a>

## UCascadeConfiguration::IsModuleTypeValid

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5345 · function

```
bool UCascadeConfiguration::IsModuleTypeValid(FName TypeDataName,FName ModuleName)
```

AST · строки 5345–5350

```
5347 Вызывает CacheModuleRejections()
5348 Возвращает !ModuleRejections.Contains(ModuleName) && !TypeDataModuleRejections.FindOrAdd(TypeDataName).Contains(ModuleName)
```

<a id="sym-360786"></a>

## UCascadeConfiguration::CacheModuleRejections

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.cpp, строка 5352 · function

```
void UCascadeConfiguration::CacheModuleRejections()
```

AST · строки 5352–5422

```
5354 Если (ModuleRejections.Num() == 0 && TypeDataModuleRejections.Num() == 0)
5356   Объявляет — TArray<UClass*> ParticleModuleClasses;
5357   Объявляет — TArray<UClass*> ParticleModuleBaseClasses;
5359   Цикл — for(TObjectIterator<UClass> It; It; ++It)
5362     Если (It->IsChildOf(UParticleModule::StaticClass()))
5364       Если (!(It->HasAnyClassFlags(CLASS_Abstract)))
5366         Вызывает ParticleModuleClasses.Add(*It)
5368       Иначе
5370         Вызывает ParticleModuleBaseClasses.Add(*It)
5375   Цикл — for (int32 ModuleIndex = 0; ModuleIndex < ModuleMenu_ModuleRejections.Num(); ++ModuleIndex)
5377     Вызывает ModuleRejections.Add(FName(*ModuleMenu_ModuleRejections[ModuleIndex]))
5380   Цикл — for (int32 TypeDataIndex = 0; TypeDataIndex < ModuleMenu_TypeDataToBaseModuleRejections.Num(); ++TypeDataIndex)
5382     Объявляет — FModuleMenuMapper& MenuMapper = ModuleMenu_TypeDataToBaseModuleRejections[TypeDataIndex];
5383     Объявляет — FName TypeDataName = FName(*MenuMapper.ObjName);
5384     Объявляет — TSet<FName>& Rejections = TypeDataModuleRejections.FindOrAdd(TypeDataName);
5385     Цикл — for (int32 BaseModuleIndex = 0; BaseModuleIndex < MenuMapper.InvalidObjNames.Num(); ++BaseModuleIndex)
5387       Объявляет — FName BaseClassName = *MenuMapper.InvalidObjNames[BaseModuleIndex];
5388       Объявляет — UClass* BaseClass = NULL;
5389       Цикл — for (int32 BaseClassIndex = 0; BaseClassIndex < ParticleModuleBaseClasses.Num(); ++BaseClassIndex)
5391         Если (ParticleModuleBaseClasses[BaseClassIndex]->GetFName() == BaseClassName)
5393           Записывает в BaseClass значение ParticleModuleBaseClasses[BaseClassIndex]
5394           Выходит из ближайшего цикла или switch — break;
5397       Если (BaseClass)
5399         Цикл — for (int32 ClassIndex = 0; ClassIndex < ParticleModuleClasses.Num(); ++ClassIndex)
5401           Объявляет — UClass* Class = ParticleModuleClasses[ClassIndex];
5402           Если (Class->IsChildOf(BaseClass))
5404             Вызывает Rejections.Add(Class->GetFName())
5411   Цикл — for (int32 TypeDataIndex = 0; TypeDataIndex < ModuleMenu_TypeDataToSpecificModuleRejections.Num(); ++TypeDataIndex)
5413     Объявляет — FModuleMenuMapper& MenuMapper = ModuleMenu_TypeDataToSpecificModuleRejections[TypeDataIndex];
5414     Объявляет — FName TypeDataName = FName(*MenuMapper.ObjName);
5415     Объявляет — TSet<FName>& Rejections = TypeDataModuleRejections.FindOrAdd(TypeDataName);
5416     Цикл — for (int32 ModuleIndex = 0; ModuleIndex < MenuMapper.InvalidObjNames.Num(); ++ModuleIndex)
5418       Вызывает Rejections.Add(FName(*MenuMapper.InvalidObjNames[ModuleIndex]))
```

<a id="sym-360787"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 60 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCascade,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-360788"></a>

## FParticleEmitterThumbnail::FParticleEmitterThumbnail

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 64 · function

```
FParticleEmitterThumbnail::FParticleEmitterThumbnail()
```

AST · строки 64–67

```
65 Инициализирует — : Material(nullptr) , Texture(nullptr)
67 Пустое тело функции.
```

<a id="sym-360789"></a>

## FCascade::FCascade

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 83 · prototype

```
FCascade::FCascade()
```

[Разбор связанной реализации](symbols-0361.md#sym-360599)

<a id="sym-360790"></a>

## FCascade::RegisterTabSpawners

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 85 · prototype

```
void FCascade::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0361.md#sym-360600)

<a id="sym-360791"></a>

## FCascade::UnregisterTabSpawners

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 86 · prototype

```
void FCascade::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0361.md#sym-360601)

<a id="sym-360792"></a>

## FCascade::SpawnTab

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 87 · prototype

```
TSharedRef<SDockTab> FCascade::SpawnTab(const FSpawnTabArgs & SpawnTabArgs,FName TabIdentifier)
```

[Разбор связанной реализации](symbols-0361.md#sym-360645)

<a id="sym-360793"></a>

## FCascade::~FCascade

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 90 · prototype

```
FCascade::~FCascade()
```

[Разбор связанной реализации](symbols-0361.md#sym-360602)

Комментарий исходника

```
Destructor
```

<a id="sym-360794"></a>

## FCascade::InitCascade

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 93 · prototype

```
void FCascade::InitCascade(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-0361.md#sym-360604)

Комментарий исходника

```
Edits the specified ParticleSystem object
```

<a id="sym-360795"></a>

## FCascade::GetParticleSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 96 · prototype

```
UParticleSystem * FCascade::GetParticleSystem() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360605)

Комментарий исходника

```
Returns the ParticleSystem asset inspected by the editor
```

<a id="sym-360796"></a>

## FCascade::GetParticleSystemComponent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 99 · prototype

```
UCascadeParticleSystemComponent * FCascade::GetParticleSystemComponent() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360606)

Комментарий исходника

```
Returns the particle system component
```

<a id="sym-360797"></a>

## FCascade::GetLocalVectorFieldComponent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 102 · prototype

```
UVectorFieldComponent * FCascade::GetLocalVectorFieldComponent() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360607)

Комментарий исходника

```
Returns the vector field component
```

<a id="sym-360798"></a>

## FCascade::GetFXSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 105 · prototype

```
FFXSystemInterface * FCascade::GetFXSystem() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360608)

Комментарий исходника

```
Returns the FX system
```

<a id="sym-360799"></a>

## FCascade::GetSelectedEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 108 · prototype

```
UParticleEmitter * FCascade::GetSelectedEmitter() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360609)

Комментарий исходника

```
Returns the currently selected emitter
```

<a id="sym-360800"></a>

## FCascade::GetSelectedModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 111 · prototype

```
UParticleModule * FCascade::GetSelectedModule() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360610)

Комментарий исходника

```
Returns the currently selected module
```

<a id="sym-360801"></a>

## FCascade::GetSelectedModuleIndex

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 114 · prototype

```
int32 FCascade::GetSelectedModuleIndex()
```

[Разбор связанной реализации](symbols-0361.md#sym-360611)

Комментарий исходника

```
Returns the index of the currently selected module
```

<a id="sym-360802"></a>

## FCascade::GetCurrentlySelectedLODLevelIndex

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 117 · prototype

```
int32 FCascade::GetCurrentlySelectedLODLevelIndex() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360612)

Комментарий исходника

```
Return the index of the currently selected LOD level
```

<a id="sym-360803"></a>

## FCascade::GetCurrentlySelectedLODLevel

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 120 · prototype

```
UParticleLODLevel * FCascade::GetCurrentlySelectedLODLevel() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360613)

Комментарий исходника

```
Return the currently selected LOD level
```

<a id="sym-360804"></a>

## FCascade::GetCurrentlySelectedLODLevel

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 123 · prototype

```
UParticleLODLevel * FCascade::GetCurrentlySelectedLODLevel(UParticleEmitter * InEmitter)
```

[Разбор связанной реализации](symbols-0361.md#sym-360614)

Комментарий исходника

```
Return the currently selected LOD level
```

<a id="sym-360805"></a>

## FCascade::GetEditorOptions

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 126 · prototype

```
UCascadeOptions * FCascade::GetEditorOptions() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360615)

Комментарий исходника

```
Returns the Cascade editor options
```

<a id="sym-360806"></a>

## FCascade::GetEditorConfiguration

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 129 · prototype

```
UCascadeConfiguration * FCascade::GetEditorConfiguration() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360616)

Комментарий исходника

```
Returns the Cascade editor configuration
```

<a id="sym-360807"></a>

## FCascade::GetCurveEditor

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 132 · prototype

```
TSharedPtr<IDistributionCurveEditor> FCascade::GetCurveEditor()
```

[Разбор связанной реализации](symbols-0361.md#sym-360617)

Комментарий исходника

```
Returns the curve editor
```

<a id="sym-360808"></a>

## FCascade::GetPreviewViewport

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 135 · prototype

```
TSharedPtr<SCascadePreviewViewport> FCascade::GetPreviewViewport()
```

[Разбор связанной реализации](symbols-0361.md#sym-360618)

Комментарий исходника

```
Returns the preview viewport
```

<a id="sym-360809"></a>

## FCascade::GetIsSoloing

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 138 · prototype

```
bool FCascade::GetIsSoloing() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360619)

Комментарий исходника

```
IsSoloing accesors
```

<a id="sym-360810"></a>

## FCascade::SetIsSoloing

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 139 · prototype

```
void FCascade::SetIsSoloing(bool bIsSoloing)
```

[Разбор связанной реализации](symbols-0361.md#sym-360620)

<a id="sym-360811"></a>

## FCascade::GetDetailMode

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 142 · prototype

```
int32 FCascade::GetDetailMode() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360621)

Комментарий исходника

```
Returns the current detail mode
```

<a id="sym-360812"></a>

## FCascade::GetRequiredSignificance

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 145 · prototype

```
EParticleSignificanceLevel FCascade::GetRequiredSignificance() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360622)

Комментарий исходника

```
Returns the required significance for the fx in the cascade viewport.
```

<a id="sym-360813"></a>

## FCascade::GetIsModuleShared

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 148 · prototype

```
bool FCascade::GetIsModuleShared(UParticleModule * Module)
```

[Разбор связанной реализации](symbols-0361.md#sym-360623)

Комментарий исходника

```
Returns true if the module is shared
```

<a id="sym-360814"></a>

## FCascade::ToggleEnableOnSelectedEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 151 · prototype

```
void FCascade::ToggleEnableOnSelectedEmitter(UParticleEmitter * InEmitter)
```

[Разбор связанной реализации](symbols-0361.md#sym-360624)

Комментарий исходника

```
Toggle the enabled setting on the given emitter
```

<a id="sym-360815"></a>

## FCascade::ForceUpdate

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 154 · prototype

```
void FCascade::ForceUpdate()
```

[Разбор связанной реализации](symbols-0361.md#sym-360675)

Комментарий исходника

```
Refreshes all viewports and controls
```

<a id="sym-360816"></a>

## FCascade::AddSelectedToGraph

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 163 · prototype

```
bool FCascade::AddSelectedToGraph(TArray<const FCurveEdEntry * > & OutCurveEntries)
```

[Разбор связанной реализации](symbols-0361.md#sym-360625)

Комментарий исходника

```
Adds curves belonging to the selected module to the curve editor 

@param	OutCurveEntries	Adds the curves which are for this graph node

@return	true, if new curves were added to the graph, otherwise they were already present
```

<a id="sym-360817"></a>

## FCascade::ShowDesiredCurvesOnly

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 170 · prototype

```
void FCascade::ShowDesiredCurvesOnly(const TArray<const FCurveEdEntry * > & InCurveEntries)
```

[Разбор связанной реализации](symbols-0361.md#sym-360626)

Комментарий исходника

```
Makes sure only the specified curves are shown in the graph, all others are hidden

@param	InCurveEntries	The curves which should be visible
```

<a id="sym-360818"></a>

## FCascade::SetSelectedEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 173 · prototype

```
void FCascade::SetSelectedEmitter(UParticleEmitter * NewSelectedEmitter,bool bIsSimpleAssignment=false)
```

[Разбор связанной реализации](symbols-0361.md#sym-360627)

Комментарий исходника

```
Methods for setting the currently selected object
```

<a id="sym-360819"></a>

## FCascade::SetSelectedModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 174 · prototype

```
void FCascade::SetSelectedModule(UParticleModule * NewSelectedModule)
```

[Разбор связанной реализации](symbols-0361.md#sym-360628)

<a id="sym-360820"></a>

## FCascade::SetSelectedModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 175 · prototype

```
void FCascade::SetSelectedModule(UParticleEmitter * NewSelectedEmitter,UParticleModule * NewSelectedModule)
```

[Разбор связанной реализации](symbols-0361.md#sym-360629)

<a id="sym-360821"></a>

## FCascade::SetSelection

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 178 · prototype

```
void FCascade::SetSelection(TArray<UObject * > SelectedObjects)
```

[Разбор связанной реализации](symbols-0361.md#sym-360630)

Комментарий исходника

```
Assigns the currently selected nodes to the property control
```

<a id="sym-360822"></a>

## FCascade::GetParticleModuleBaseClasses

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 181 · prototype

```
TArray<UClass * > & FCascade::GetParticleModuleBaseClasses()
```

[Разбор связанной реализации](symbols-0361.md#sym-360631)

Комментарий исходника

```
Return module class info
```

<a id="sym-360823"></a>

## FCascade::GetParticleModuleClasses

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 182 · prototype

```
TArray<UClass * > & FCascade::GetParticleModuleClasses()
```

[Разбор связанной реализации](symbols-0361.md#sym-360632)

<a id="sym-360824"></a>

## FCascade::SetCopyEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 185 · prototype

```
void FCascade::SetCopyEmitter(UParticleEmitter * NewEmitter)
```

[Разбор связанной реализации](symbols-0361.md#sym-360636)

Комментарий исходника

```
Caches the emitter/module to be copied
```

<a id="sym-360825"></a>

## FCascade::SetCopyModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 186 · prototype

```
void FCascade::SetCopyModule(UParticleEmitter * NewEmitter,UParticleModule * NewModule)
```

[Разбор связанной реализации](symbols-0361.md#sym-360637)

<a id="sym-360826"></a>

## FCascade::GetDraggedModuleList

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 189 · prototype

```
TArray<UParticleModule * > & FCascade::GetDraggedModuleList()
```

[Разбор связанной реализации](symbols-0361.md#sym-360638)

Комментарий исходника

```
Returns the dragged module list
```

<a id="sym-360827"></a>

## FCascade::MoveSelectedEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 192 · prototype

```
void FCascade::MoveSelectedEmitter(int32 MoveAmount)
```

[Разбор связанной реализации](symbols-0361.md#sym-360678)

Комментарий исходника

```
Move the selected emitter by MoveAmount in the array of emitters
```

<a id="sym-360828"></a>

## FCascade::InsertModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 195 · prototype

```
bool FCascade::InsertModule(UParticleModule * Module,UParticleEmitter * TargetEmitter,int32 TargetIndex,bool bSetSelected)
```

[Разбор связанной реализации](symbols-0361.md#sym-360639)

Комментарий исходника

```
Inserts a module at the specified index
```

<a id="sym-360829"></a>

## FCascade::CopyModuleToEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 198 · prototype

```
void FCascade::CopyModuleToEmitter(UParticleModule * pkSourceModule,UParticleEmitter * pkTargetEmitter,UParticleSystem * pkTargetSystem,int32 TargetIndex)
```

[Разбор связанной реализации](symbols-0361.md#sym-360640)

Комментарий исходника

```
Copies a module to an emitter
```

<a id="sym-360830"></a>

## FCascade::OnCustomModuleOption

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 201 · prototype

```
void FCascade::OnCustomModuleOption(int32 Idx)
```

[Разбор связанной реализации](symbols-0361.md#sym-360633)

Комментарий исходника

```
Toolbar/menu command methods
```

<a id="sym-360831"></a>

## FCascade::OnNewModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 202 · prototype

```
void FCascade::OnNewModule(int32 Idx)
```

[Разбор связанной реализации](symbols-0361.md#sym-360634)

<a id="sym-360832"></a>

## FCascade::OnNewEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 203 · prototype

```
void FCascade::OnNewEmitter()
```

[Разбор связанной реализации](symbols-0361.md#sym-360635)

<a id="sym-360833"></a>

## FCascade::OnRestartInLevel

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 204 · prototype

```
void FCascade::OnRestartInLevel()
```

[Разбор связанной реализации](symbols-0361.md#sym-360713)

<a id="sym-360834"></a>

## FCascade::OnDeleteEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 205 · prototype

```
void FCascade::OnDeleteEmitter()
```

[Разбор связанной реализации](symbols-0361.md#sym-360771)

<a id="sym-360835"></a>

## FCascade::OnDeleteModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 206 · prototype

```
void FCascade::OnDeleteModule(bool bConfirm)
```

[Разбор связанной реализации](symbols-0361.md#sym-360757)

<a id="sym-360836"></a>

## FCascade::OnJumpToHigherLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 207 · prototype

```
void FCascade::OnJumpToHigherLOD()
```

[Разбор связанной реализации](symbols-0361.md#sym-360753)

<a id="sym-360837"></a>

## FCascade::OnJumpToLowerLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 208 · prototype

```
void FCascade::OnJumpToLowerLOD()
```

[Разбор связанной реализации](symbols-0361.md#sym-360750)

<a id="sym-360838"></a>

## FCascade::OnUndo

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 209 · prototype

```
void FCascade::OnUndo()
```

[Разбор связанной реализации](symbols-0361.md#sym-360741)

<a id="sym-360839"></a>

## FCascade::OnRedo

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 210 · prototype

```
void FCascade::OnRedo()
```

[Разбор связанной реализации](symbols-0361.md#sym-360742)

<a id="sym-360840"></a>

## FCascade::GetToolkitFName

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 213 · prototype

```
FName FCascade::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360641)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-360841"></a>

## FCascade::GetBaseToolkitName

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 214 · prototype

```
FText FCascade::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360642)

<a id="sym-360842"></a>

## FCascade::GetWorldCentricTabPrefix

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 215 · prototype

```
FString FCascade::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360643)

<a id="sym-360843"></a>

## FCascade::GetWorldCentricTabColorScale

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 216 · prototype

```
FLinearColor FCascade::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360644)

<a id="sym-360844"></a>

## FCascade::GetDocumentationLink

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 219 · function

```
FString FCascade::GetDocumentationLink() const
```

AST · строки 219–222

```
221 Возвращает FString(TEXT("Engine/Rendering/ParticleSystems"))
```

<a id="sym-360845"></a>

## FCascade::AddReferencedObjects

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 225 · prototype

```
void FCascade::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0361.md#sym-360646)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-360846"></a>

## FCascade::GetReferencerName

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 226 · prototype

```
FString FCascade::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360647)

<a id="sym-360847"></a>

## FCascade::Tick

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 229 · prototype

```
void FCascade::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0361.md#sym-360648)

Комментарий исходника

```
FTickableEditorObject interface
```

<a id="sym-360848"></a>

## FCascade::GetTickableTickType

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 230 · function

```
ETickableTickType FCascade::GetTickableTickType() const
```

AST · строки 230–230

```
230 Возвращает ETickableTickType::Always
```

<a id="sym-360849"></a>

## FCascade::GetStatId

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 231 · prototype

```
TStatId FCascade::GetStatId() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360649)

<a id="sym-360850"></a>

## FCascade::NotifyPostChange

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 236 · prototype

```
void FCascade::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0361.md#sym-360652)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-360851"></a>

## FCascade::NotifyPreChange

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 237 · prototype

```
void FCascade::NotifyPreChange(FEditPropertyChain * PropertyChain)
```

[Разбор связанной реализации](symbols-0361.md#sym-360653)

<a id="sym-360852"></a>

## FCascade::NotifyPostChange

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 238 · prototype

```
void FCascade::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyChain)
```

[Разбор связанной реализации](symbols-0361.md#sym-360654)

<a id="sym-360853"></a>

## FCascade::PreEditCurve

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 241 · prototype

```
void FCascade::PreEditCurve(TArray<UObject * > CurvesAboutToChange)
```

[Разбор связанной реализации](symbols-0361.md#sym-360655)

Комментарий исходника

```
FCurveEdNotifyInterface
```

<a id="sym-360854"></a>

## FCascade::PostEditCurve

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 242 · prototype

```
void FCascade::PostEditCurve()
```

[Разбор связанной реализации](symbols-0361.md#sym-360656)

<a id="sym-360855"></a>

## FCascade::MovedKey

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 243 · prototype

```
void FCascade::MovedKey()
```

[Разбор связанной реализации](symbols-0361.md#sym-360657)

<a id="sym-360856"></a>

## FCascade::DesireUndo

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 244 · prototype

```
void FCascade::DesireUndo()
```

[Разбор связанной реализации](symbols-0361.md#sym-360658)

<a id="sym-360857"></a>

## FCascade::DesireRedo

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 245 · prototype

```
void FCascade::DesireRedo()
```

[Разбор связанной реализации](symbols-0361.md#sym-360659)

<a id="sym-360858"></a>

## FCascade::ConvertAllModulesToSeeded

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 252 · prototype

```
bool FCascade::ConvertAllModulesToSeeded(UParticleSystem * ParticleSystem)
```

[Разбор связанной реализации](symbols-0361.md#sym-360768)

Комментарий исходника

```
Convert all the modules in this particle system to their random seed variant if available

@return	bool			true if successful, false if not
```

<a id="sym-360859"></a>

## FCascade::OnComponentActivationChange

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 254 · prototype

```
void FCascade::OnComponentActivationChange(UParticleSystemComponent * PSC,bool bActivated)
```

[Разбор связанной реализации](symbols-0361.md#sym-360603)

<a id="sym-360860"></a>

## FCascade::GetEmitterToThumbnailMap

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 256 · function

```
FParticleEmitterThumbnailMap & FCascade::GetEmitterToThumbnailMap()
```

Границы Ctags · строки 256–256

```
256 Возвращает EmitterToThumbnailMap
```

<a id="sym-360861"></a>

## FCascade::PostUndo

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 260 · prototype

```
void FCascade::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0361.md#sym-360650)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-360862"></a>

## FCascade::PostRedo

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 261 · function

```
void FCascade::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 261–261

```
261 Вызывает PostUndo(bSuccess)
```

<a id="sym-360863"></a>

## FCascade::GenerateAnimSpeedMenuContent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 265 · prototype

```
TSharedRef<SWidget> FCascade::GenerateAnimSpeedMenuContent(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0361.md#sym-360651)

Комментарий исходника

```
Generates menu for the AnimSpeed sub menu
```

<a id="sym-360864"></a>

## FCascade::CreateInternalWidgets

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 268 · prototype

```
void FCascade::CreateInternalWidgets()
```

[Разбор связанной реализации](symbols-0361.md#sym-360660)

Комментарий исходника

```
Creates all internal widgets for the tabs to point at
```

<a id="sym-360865"></a>

## FCascade::ExtendToolbar

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 271 · prototype

```
void FCascade::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0361.md#sym-360661)

Комментарий исходника

```
Builds the toolbar widget for the ParticleSystem editor
```

<a id="sym-360866"></a>

## FCascade::BindCommands

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 274 · prototype

```
void FCascade::BindCommands()
```

[Разбор связанной реализации](symbols-0361.md#sym-360663)

Комментарий исходника

```
Binds our UI commands to delegates
```

<a id="sym-360867"></a>

## FCascade::ConvertModuleToSeeded

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 286 · prototype

```
bool FCascade::ConvertModuleToSeeded(UParticleSystem * ParticleSystem,UParticleEmitter * InEmitter,int32 InModuleIdx,UClass * InSeededClass,bool bInUpdateModuleLists)
```

[Разбор связанной реализации](symbols-0361.md#sym-360767)

Комментарий исходника

```
Convert the given module to its random seed variant.

@param	InEmitter				The emitter to convert
@param	InModuleIdx				The index of the module to convert
@param	InSeededClass			The seeded variant class
@param	bInUpdateModuleLists	If true, update the module lists after the conversion

@return	bool					true if successful, false if not
```

<a id="sym-360868"></a>

## FCascade::InitParticleModuleClasses

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 289 · prototype

```
void FCascade::InitParticleModuleClasses()
```

[Разбор связанной реализации](symbols-0361.md#sym-360664)

Комментарий исходника

```
Initializes the lists of module classes
```

<a id="sym-360869"></a>

## FCascade::GetMaxLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 292 · prototype

```
TOptional<int32> FCascade::GetMaxLOD() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360665)

Комментарий исходника

```
Delegate callbacks for the LOD toolbar spinbox
```

<a id="sym-360870"></a>

## FCascade::GetCurrentLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 293 · prototype

```
TOptional<int32> FCascade::GetCurrentLOD() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360666)

<a id="sym-360871"></a>

## FCascade::OnCurrentLODChanged

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 294 · prototype

```
void FCascade::OnCurrentLODChanged(int32 NewLOD)
```

[Разбор связанной реализации](symbols-0361.md#sym-360667)

<a id="sym-360872"></a>

## FCascade::MotionRadiusCommitted

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 297 · prototype

```
void FCascade::MotionRadiusCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0361.md#sym-360668)

Комментарий исходника

```
Callback for committing a motion radius
```

<a id="sym-360873"></a>

## FCascade::SphereRadiusCommitted

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 300 · prototype

```
void FCascade::SphereRadiusCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0361.md#sym-360669)

Комментарий исходника

```
Callback for committing a sphere radius
```

<a id="sym-360874"></a>

## FCascade::EmitterNameCommitted

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 303 · prototype

```
void FCascade::EmitterNameCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0361.md#sym-360670)

Комментарий исходника

```
Callback for renaming an emitter
```

<a id="sym-360875"></a>

## FCascade::UpdateLODLevel

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 306 · prototype

```
void FCascade::UpdateLODLevel()
```

[Разбор связанной реализации](symbols-0361.md#sym-360671)

Комментарий исходника

```
Sets the LOD level to the currently selected LOD index
```

<a id="sym-360876"></a>

## FCascade::SetLODValue

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 309 · prototype

```
void FCascade::SetLODValue(int32 LODSetting)
```

[Разбор связанной реализации](symbols-0361.md#sym-360672)

Комментарий исходника

```
Changes the LOD level
```

<a id="sym-360877"></a>

## FCascade::ReassociateParticleSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 312 · prototype

```
void FCascade::ReassociateParticleSystem() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360673)

Комментарий исходника

```
Removes and then Readds the particle system to the preview scene
```

<a id="sym-360878"></a>

## FCascade::RestartParticleSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 315 · prototype

```
void FCascade::RestartParticleSystem()
```

[Разбор связанной реализации](symbols-0361.md#sym-360674)

Комментарий исходника

```
Restarts the particle system
```

<a id="sym-360879"></a>

## FCascade::PromptForCancellingSoloingMode

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 318 · prototype

```
bool FCascade::PromptForCancellingSoloingMode(const FText & InOperationDesc)
```

[Разбор связанной реализации](symbols-0361.md#sym-360676)

Комментарий исходника

```
Prompt the user for canceling soloing mode to perform the selected operation
```

<a id="sym-360880"></a>

## FCascade::DuplicateEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 321 · prototype

```
bool FCascade::DuplicateEmitter(UParticleEmitter * SourceEmitter,UParticleSystem * DestSystem,bool bShare)
```

[Разбор связанной реализации](symbols-0361.md#sym-360677)

Комментарий исходника

```
Duplicates an existing emitter
```

<a id="sym-360881"></a>

## FCascade::AddNewEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 324 · prototype

```
void FCascade::AddNewEmitter(int32 PositionOffset)
```

[Разбор связанной реализации](symbols-0361.md#sym-360679)

Комментарий исходника

```
Adds a new emitter
```

<a id="sym-360882"></a>

## FCascade::DuplicateModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 327 · prototype

```
void FCascade::DuplicateModule(bool bDoShare,bool bUseHighest)
```

[Разбор связанной реализации](symbols-0361.md#sym-360680)

Комментарий исходника

```
Duplicates an existing module
```

<a id="sym-360883"></a>

## FCascade::ExportSelectedEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 330 · prototype

```
void FCascade::ExportSelectedEmitter()
```

[Разбор связанной реализации](symbols-0361.md#sym-360681)

Комментарий исходника

```
Export the selected emitter for importing into another particle system
```

<a id="sym-360884"></a>

## FCascade::RegenerateLowestLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 333 · prototype

```
void FCascade::RegenerateLowestLOD(bool bDupeHighest)
```

[Разбор связанной реализации](symbols-0361.md#sym-360682)

Комментарий исходника

```
Regenerates the lowest LOD
```

<a id="sym-360885"></a>

## FCascade::AddLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 336 · prototype

```
void FCascade::AddLOD(bool bBeforeCurrent)
```

[Разбор связанной реализации](symbols-0361.md#sym-360683)

Комментарий исходника

```
Adds a new LOD
```

<a id="sym-360886"></a>

## FCascade::SetSelectedInCurveEditor

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 339 · prototype

```
void FCascade::SetSelectedInCurveEditor()
```

[Разбор связанной реализации](symbols-0361.md#sym-360684)

Комментарий исходника

```
Sets the selection in the curve editor
```

<a id="sym-360887"></a>

## FCascade::BeginTransaction

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 342 · prototype

```
bool FCascade::BeginTransaction(const FText & Description)
```

[Разбор связанной реализации](symbols-0361.md#sym-360685)

Комментарий исходника

```
Undo/Redo support
```

<a id="sym-360888"></a>

## FCascade::EndTransaction

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 343 · prototype

```
bool FCascade::EndTransaction(const FText & Description)
```

[Разбор связанной реализации](symbols-0361.md#sym-360686)

<a id="sym-360889"></a>

## FCascade::ModifySelectedObjects

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 346 · prototype

```
void FCascade::ModifySelectedObjects()
```

[Разбор связанной реализации](symbols-0361.md#sym-360687)

Комментарий исходника

```
Modify methods
```

<a id="sym-360890"></a>

## FCascade::ModifyParticleSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 347 · prototype

```
void FCascade::ModifyParticleSystem(bool bInModifyEmitters=false)
```

[Разбор связанной реализации](symbols-0361.md#sym-360688)

<a id="sym-360891"></a>

## FCascade::ModifyEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 348 · prototype

```
void FCascade::ModifyEmitter(UParticleEmitter * Emitter)
```

[Разбор связанной реализации](symbols-0361.md#sym-360689)

<a id="sym-360892"></a>

## FCascade::GenerateBoundsMenuContent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 351 · prototype

```
TSharedRef<SWidget> FCascade::GenerateBoundsMenuContent(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0361.md#sym-360690)

Комментарий исходника

```
Generates menus for the Bounds toolbar button
```

<a id="sym-360893"></a>

## FCascade::ToggleDrawOption

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 354 · prototype

```
void FCascade::ToggleDrawOption(int32 Element)
```

[Разбор связанной реализации](symbols-0361.md#sym-360691)

Комментарий исходника

```
View option helper methods
```

<a id="sym-360894"></a>

## FCascade::IsDrawOptionEnabled

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 355 · prototype

```
bool FCascade::IsDrawOptionEnabled(int32 Element) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360692)

<a id="sym-360895"></a>

## FCascade::OnViewOriginAxis

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 358 · prototype

```
void FCascade::OnViewOriginAxis()
```

[Разбор связанной реализации](symbols-0361.md#sym-360695)

Комментарий исходника

```
Toolbar/menu command methods
```

<a id="sym-360896"></a>

## FCascade::IsViewOriginAxisChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 359 · prototype

```
bool FCascade::IsViewOriginAxisChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360696)

<a id="sym-360897"></a>

## FCascade::OnViewParticleCounts

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 360 · prototype

```
void FCascade::OnViewParticleCounts()
```

[Разбор связанной реализации](symbols-0361.md#sym-360697)

<a id="sym-360898"></a>

## FCascade::IsViewParticleCountsChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 361 · prototype

```
bool FCascade::IsViewParticleCountsChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360698)

<a id="sym-360899"></a>

## FCascade::OnViewParticleEventCounts

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 362 · prototype

```
void FCascade::OnViewParticleEventCounts()
```

[Разбор связанной реализации](symbols-0361.md#sym-360699)

<a id="sym-360900"></a>

## FCascade::IsViewParticleEventCountsChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 363 · prototype

```
bool FCascade::IsViewParticleEventCountsChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360700)

<a id="sym-360901"></a>

## FCascade::OnViewParticleTimes

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 364 · prototype

```
void FCascade::OnViewParticleTimes()
```

[Разбор связанной реализации](symbols-0361.md#sym-360701)

<a id="sym-360902"></a>

## FCascade::IsViewParticleTimesChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 365 · prototype

```
bool FCascade::IsViewParticleTimesChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360702)

<a id="sym-360903"></a>

## FCascade::OnViewParticleMemory

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 366 · prototype

```
void FCascade::OnViewParticleMemory()
```

[Разбор связанной реализации](symbols-0361.md#sym-360703)

<a id="sym-360904"></a>

## FCascade::IsViewParticleMemoryChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 367 · prototype

```
bool FCascade::IsViewParticleMemoryChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360704)

<a id="sym-360905"></a>

## FCascade::OnViewSystemCompleted

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 368 · prototype

```
void FCascade::OnViewSystemCompleted()
```

[Разбор связанной реализации](symbols-0361.md#sym-360705)

<a id="sym-360906"></a>

## FCascade::IsViewSystemCompletedChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 369 · prototype

```
bool FCascade::IsViewSystemCompletedChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360706)

<a id="sym-360907"></a>

## FCascade::OnViewEmitterTickTimes

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 370 · prototype

```
void FCascade::OnViewEmitterTickTimes()
```

[Разбор связанной реализации](symbols-0361.md#sym-360693)

<a id="sym-360908"></a>

## FCascade::IsViewEmitterTickTimesChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 371 · prototype

```
bool FCascade::IsViewEmitterTickTimesChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360694)

<a id="sym-360909"></a>

## FCascade::OnViewGeometry

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 372 · prototype

```
void FCascade::OnViewGeometry()
```

[Разбор связанной реализации](symbols-0361.md#sym-360707)

<a id="sym-360910"></a>

## FCascade::IsViewGeometryChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 373 · prototype

```
bool FCascade::IsViewGeometryChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360708)

<a id="sym-360911"></a>

## FCascade::OnViewGeometryProperties

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 374 · prototype

```
void FCascade::OnViewGeometryProperties()
```

[Разбор связанной реализации](symbols-0361.md#sym-360709)

<a id="sym-360912"></a>

## FCascade::IsViewGeometryPropertiesChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 375 · prototype

```
bool FCascade::IsViewGeometryPropertiesChecked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-360913"></a>

## FCascade::OnViewLocalVectorFields

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 376 · prototype

```
void FCascade::OnViewLocalVectorFields()
```

[Разбор связанной реализации](symbols-0361.md#sym-360710)

<a id="sym-360914"></a>

## FCascade::IsViewLocalVectorFieldsChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 377 · prototype

```
bool FCascade::IsViewLocalVectorFieldsChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360711)

<a id="sym-360915"></a>

## FCascade::OnRestartSimulation

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 378 · prototype

```
void FCascade::OnRestartSimulation()
```

[Разбор связанной реализации](symbols-0361.md#sym-360712)

<a id="sym-360916"></a>

## FCascade::OnSaveThumbnailImage

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 379 · prototype

```
void FCascade::OnSaveThumbnailImage()
```

[Разбор связанной реализации](symbols-0361.md#sym-360714)

<a id="sym-360917"></a>

## FCascade::OnToggleOrbitMode

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 380 · prototype

```
void FCascade::OnToggleOrbitMode()
```

[Разбор связанной реализации](symbols-0361.md#sym-360715)

<a id="sym-360918"></a>

## FCascade::IsToggleOrbitModeChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 381 · prototype

```
bool FCascade::IsToggleOrbitModeChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360716)

<a id="sym-360919"></a>

## FCascade::OnToggleMotion

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 382 · prototype

```
void FCascade::OnToggleMotion()
```

[Разбор связанной реализации](symbols-0361.md#sym-360717)

<a id="sym-360920"></a>

## FCascade::IsToggleMotionChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 383 · prototype

```
bool FCascade::IsToggleMotionChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360718)

<a id="sym-360921"></a>

## FCascade::OnSetMotionRadius

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 384 · prototype

```
void FCascade::OnSetMotionRadius()
```

[Разбор связанной реализации](symbols-0361.md#sym-360719)

<a id="sym-360922"></a>

## FCascade::OnViewMode

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 385 · prototype

```
void FCascade::OnViewMode(EViewModeIndex ViewMode)
```

[Разбор связанной реализации](symbols-0361.md#sym-360720)

<a id="sym-360923"></a>

## FCascade::IsViewModeChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 386 · prototype

```
bool FCascade::IsViewModeChecked(EViewModeIndex ViewMode) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360721)

<a id="sym-360924"></a>

## FCascade::OnToggleBounds

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 387 · prototype

```
void FCascade::OnToggleBounds()
```

[Разбор связанной реализации](symbols-0361.md#sym-360722)

<a id="sym-360925"></a>

## FCascade::IsToggleBoundsChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 388 · prototype

```
bool FCascade::IsToggleBoundsChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360723)

<a id="sym-360926"></a>

## FCascade::OnToggleBoundsSetFixedBounds

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 389 · prototype

```
void FCascade::OnToggleBoundsSetFixedBounds()
```

[Разбор связанной реализации](symbols-0361.md#sym-360724)

<a id="sym-360927"></a>

## FCascade::OnTogglePostProcess

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 390 · prototype

```
void FCascade::OnTogglePostProcess()
```

[Разбор связанной реализации](symbols-0361.md#sym-360725)

<a id="sym-360928"></a>

## FCascade::IsTogglePostProcessChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 391 · prototype

```
bool FCascade::IsTogglePostProcessChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360726)

<a id="sym-360929"></a>

## FCascade::OnToggleGrid

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 392 · prototype

```
void FCascade::OnToggleGrid()
```

[Разбор связанной реализации](symbols-0361.md#sym-360727)

<a id="sym-360930"></a>

## FCascade::IsToggleGridChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 393 · prototype

```
bool FCascade::IsToggleGridChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360728)

<a id="sym-360931"></a>

## FCascade::OnPlay

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 394 · prototype

```
void FCascade::OnPlay()
```

[Разбор связанной реализации](symbols-0361.md#sym-360729)

<a id="sym-360932"></a>

## FCascade::IsPlayChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 395 · prototype

```
bool FCascade::IsPlayChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360730)

<a id="sym-360933"></a>

## FCascade::OnAnimSpeed

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 396 · prototype

```
void FCascade::OnAnimSpeed(float Speed)
```

[Разбор связанной реализации](symbols-0361.md#sym-360731)

<a id="sym-360934"></a>

## FCascade::IsAnimSpeedChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 397 · prototype

```
bool FCascade::IsAnimSpeedChecked(float Speed) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360732)

<a id="sym-360935"></a>

## FCascade::OnToggleLoopSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 398 · prototype

```
void FCascade::OnToggleLoopSystem()
```

[Разбор связанной реализации](symbols-0361.md#sym-360733)

<a id="sym-360936"></a>

## FCascade::IsToggleLoopSystemChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 399 · prototype

```
bool FCascade::IsToggleLoopSystemChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360734)

<a id="sym-360937"></a>

## FCascade::OnToggleRealtime

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 400 · prototype

```
void FCascade::OnToggleRealtime()
```

[Разбор связанной реализации](symbols-0361.md#sym-360735)

<a id="sym-360938"></a>

## FCascade::IsToggleRealtimeChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 401 · prototype

```
bool FCascade::IsToggleRealtimeChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360736)

<a id="sym-360939"></a>

## FCascade::OnBackgroundColor

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 402 · prototype

```
void FCascade::OnBackgroundColor()
```

[Разбор связанной реализации](symbols-0361.md#sym-360737)

<a id="sym-360940"></a>

## FCascade::OnToggleWireframeSphere

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 403 · prototype

```
void FCascade::OnToggleWireframeSphere()
```

[Разбор связанной реализации](symbols-0361.md#sym-360739)

<a id="sym-360941"></a>

## FCascade::IsToggleWireframeSphereChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 404 · prototype

```
bool FCascade::IsToggleWireframeSphereChecked() const
```

[Разбор связанной реализации](symbols-0361.md#sym-360740)

<a id="sym-360942"></a>

## FCascade::OnRegenerateLowestLODDuplicatingHighest

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 405 · prototype

```
void FCascade::OnRegenerateLowestLODDuplicatingHighest()
```

[Разбор связанной реализации](symbols-0361.md#sym-360743)

<a id="sym-360943"></a>

## FCascade::OnRegenerateLowestLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 406 · prototype

```
void FCascade::OnRegenerateLowestLOD()
```

[Разбор связанной реализации](symbols-0361.md#sym-360744)

<a id="sym-360944"></a>

## FCascade::OnDetailMode

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 407 · prototype

```
void FCascade::OnDetailMode(EDetailMode DetailMode)
```

[Разбор связанной реализации](symbols-0361.md#sym-360745)

<a id="sym-360945"></a>

## FCascade::IsDetailModeChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 408 · prototype

```
bool FCascade::IsDetailModeChecked(EDetailMode DetailMode) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360746)

<a id="sym-360946"></a>

## FCascade::OnSignificance

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 409 · prototype

```
void FCascade::OnSignificance(EParticleSignificanceLevel InSignificance)
```

[Разбор связанной реализации](symbols-0361.md#sym-360747)

<a id="sym-360947"></a>

## FCascade::IsSignificanceChecked

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 410 · prototype

```
bool FCascade::IsSignificanceChecked(EParticleSignificanceLevel InSignificance) const
```

[Разбор связанной реализации](symbols-0361.md#sym-360748)

<a id="sym-360948"></a>

## FCascade::OnJumpToHighestLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 411 · prototype

```
void FCascade::OnJumpToHighestLOD()
```

[Разбор связанной реализации](symbols-0361.md#sym-360754)

<a id="sym-360949"></a>

## FCascade::OnAddLODAfterCurrent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 412 · prototype

```
void FCascade::OnAddLODAfterCurrent()
```

[Разбор связанной реализации](symbols-0361.md#sym-360751)

<a id="sym-360950"></a>

## FCascade::OnAddLODBeforeCurrent

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 413 · prototype

```
void FCascade::OnAddLODBeforeCurrent()
```

[Разбор связанной реализации](symbols-0361.md#sym-360752)

<a id="sym-360951"></a>

## FCascade::OnJumpToLowestLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 414 · prototype

```
void FCascade::OnJumpToLowestLOD()
```

[Разбор связанной реализации](symbols-0361.md#sym-360749)

<a id="sym-360952"></a>

## FCascade::OnDeleteLOD

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 415 · prototype

```
void FCascade::OnDeleteLOD()
```

[Разбор связанной реализации](symbols-0361.md#sym-360756)

<a id="sym-360953"></a>

## FCascade::OnJumpToLODIndex

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 416 · prototype

```
void FCascade::OnJumpToLODIndex(int32 LODLevel)
```

[Разбор связанной реализации](symbols-0361.md#sym-360755)

<a id="sym-360954"></a>

## FCascade::OnRefreshModule

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 417 · prototype

```
void FCascade::OnRefreshModule()
```

[Разбор связанной реализации](symbols-0361.md#sym-360758)

<a id="sym-360955"></a>

## FCascade::OnSyncMaterial

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 418 · prototype

```
void FCascade::OnSyncMaterial()
```

[Разбор связанной реализации](symbols-0361.md#sym-360759)

<a id="sym-360956"></a>

## FCascade::OnUseMaterial

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 419 · prototype

```
void FCascade::OnUseMaterial()
```

[Разбор связанной реализации](symbols-0361.md#sym-360760)

<a id="sym-360957"></a>

## FCascade::OnDupeFromHigher

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 420 · prototype

```
void FCascade::OnDupeFromHigher()
```

[Разбор связанной реализации](symbols-0361.md#sym-360761)

<a id="sym-360958"></a>

## FCascade::OnShareFromHigher

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 421 · prototype

```
void FCascade::OnShareFromHigher()
```

[Разбор связанной реализации](symbols-0361.md#sym-360762)

<a id="sym-360959"></a>

## FCascade::OnDupeFromHighest

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 422 · prototype

```
void FCascade::OnDupeFromHighest()
```

[Разбор связанной реализации](symbols-0361.md#sym-360763)

<a id="sym-360960"></a>

## FCascade::OnSetRandomSeed

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 423 · prototype

```
void FCascade::OnSetRandomSeed()
```

[Разбор связанной реализации](symbols-0361.md#sym-360764)

<a id="sym-360961"></a>

## FCascade::OnConvertToSeeded

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 424 · prototype

```
void FCascade::OnConvertToSeeded()
```

[Разбор связанной реализации](symbols-0361.md#sym-360765)

<a id="sym-360962"></a>

## FCascade::OnRenameEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 425 · prototype

```
void FCascade::OnRenameEmitter()
```

[Разбор связанной реализации](symbols-0361.md#sym-360769)

<a id="sym-360963"></a>

## FCascade::OnDuplicateEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 426 · prototype

```
void FCascade::OnDuplicateEmitter(bool bIsShared)
```

[Разбор связанной реализации](symbols-0361.md#sym-360770)

<a id="sym-360964"></a>

## FCascade::OnExportEmitter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 427 · prototype

```
void FCascade::OnExportEmitter()
```

[Разбор связанной реализации](symbols-0361.md#sym-360772)

<a id="sym-360965"></a>

## FCascade::OnExportAll

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 428 · prototype

```
void FCascade::OnExportAll()
```

[Разбор связанной реализации](symbols-0361.md#sym-360773)

<a id="sym-360966"></a>

## FCascade::OnSelectParticleSystem

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 429 · prototype

```
void FCascade::OnSelectParticleSystem()
```

[Разбор связанной реализации](symbols-0361.md#sym-360774)

<a id="sym-360967"></a>

## FCascade::OnNewEmitterBefore

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 430 · prototype

```
void FCascade::OnNewEmitterBefore()
```

[Разбор связанной реализации](symbols-0361.md#sym-360775)

<a id="sym-360968"></a>

## FCascade::OnNewEmitterAfter

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 431 · prototype

```
void FCascade::OnNewEmitterAfter()
```

[Разбор связанной реализации](symbols-0361.md#sym-360776)

<a id="sym-360969"></a>

## FCascade::OnRemoveDuplicateModules

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 432 · prototype

```
void FCascade::OnRemoveDuplicateModules()
```

[Разбор связанной реализации](symbols-0361.md#sym-360777)

<a id="sym-360970"></a>

## FCascade::CloseEntryPopup

Plugins/FX/Cascade/Source/Cascade/Private/Cascade.h, строка 434 · prototype

```
void FCascade::CloseEntryPopup()
```

[Разбор связанной реализации](symbols-0361.md#sym-360778)

<a id="sym-360971"></a>

## FCascadeCommands::RegisterCommands

Plugins/FX/Cascade/Source/Cascade/Private/CascadeActions.cpp, строка 15 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void FCascadeCommands::RegisterCommands()
```

AST · строки 15–93

```
17 Вызывает UI_COMMAND(RestartSimulation, "Restart Sim", "Restart Simulation", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(RestartInLevel, "Restart Level", "Restart in Level", EUserInterfaceActionType::Button, FInputChord(EKeys::SpaceBar))
19 Вызывает UI_COMMAND(SaveThumbnailImage, "Thumbnail", "Generate Thumbnail", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(CascadePlay, "Play/Pause", "Play/Pause Simulation", EUserInterfaceActionType::ToggleButton, FInputChord())
21 Вызывает UI_COMMAND(AnimSpeed_100, "100%", "100% Speed", EUserInterfaceActionType::RadioButton, FInputChord())
22 Вызывает UI_COMMAND(AnimSpeed_50, "50%", "50% Speed", EUserInterfaceActionType::RadioButton, FInputChord())
23 Вызывает UI_COMMAND(AnimSpeed_25, "25%", "25% Speed", EUserInterfaceActionType::RadioButton, FInputChord())
24 Вызывает UI_COMMAND(AnimSpeed_10, "10%", "10% Speed", EUserInterfaceActionType::RadioButton, FInputChord())
25 Вызывает UI_COMMAND(AnimSpeed_1, "1%", "1% Speed", EUserInterfaceActionType::RadioButton, FInputChord())
26 Вызывает UI_COMMAND(RegenerateLowestLODDuplicatingHighest, "Regen LOD", "Regenerate Lowest LOD, Duplicating Highest", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(RegenerateLowestLOD, "Regen LOD", "Regenerate Lowest LOD", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(JumpToHighestLOD, "Highest LOD", "Select Highest LOD", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(JumpToHigherLOD, "Higher LOD", "Select Higher LOD", EUserInterfaceActionType::Button, FInputChord())
30 Вызывает UI_COMMAND(AddLODAfterCurrent, "Add LOD", "Add LOD After Current", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(AddLODBeforeCurrent, "Add LOD", "Add LOD Before Current", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(JumpToLowerLOD, "Lower LOD", "Select Lower LOD", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(JumpToLowestLOD, "Lowest LOD", "Select Lowest LOD", EUserInterfaceActionType::Button, FInputChord())
34 Вызывает UI_COMMAND(DeleteLOD, "Delete LOD", "Delete Selected LOD", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND(JumpToLOD0, "Jump To LOD0", "LOD0", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::M))
36 Вызывает UI_COMMAND(JumpToLOD1, "Jump To LOD1", "LOD1", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Comma))
37 Вызывает UI_COMMAND(JumpToLOD2, "Jump To LOD2", "LOD2", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Period))
38 Вызывает UI_COMMAND(JumpToLOD3, "Jump To LOD3", "LOD3", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Slash))
40 Вызывает UI_COMMAND(ToggleOriginAxis, "Origin Axis", "Display Origin Axis", EUserInterfaceActionType::ToggleButton, FInputChord())
41 Вызывает UI_COMMAND(View_ParticleCounts, "Particle Counts", "Display Particle Counts", EUserInterfaceActionType::ToggleButton, FInputChord())
42 Вызывает UI_COMMAND(View_ParticleEventCounts, "Particle Event Counts", "Display Particle Event Counts", EUserInterfaceActionType::ToggleButton, FInputChord())
43 Вызывает UI_COMMAND(View_ParticleTimes, "Particle Times", "Display Particle Times", EUserInterfaceActionType::ToggleButton, FInputChord())
44 Вызывает UI_COMMAND(View_ParticleMemory, "Particle Memory", "Display Particle Memory", EUserInterfaceActionType::ToggleButton, FInputChord())
45 Вызывает UI_COMMAND(View_SystemCompleted, "System Completed", "Display 'Completed' when the particle system has finished playing and has not been reset (only for non-looping systems)", EUserInterfaceActionType::ToggleButton, FInputChord())
46 Вызывает UI_COMMAND(View_EmitterTickTimes, "Emitter Tick Times", "Show the tick duration for each emitter", EUserInterfaceActionType::ToggleButton, FInputChord())
47 Вызывает UI_COMMAND(ViewMode_Wireframe, "Wireframe", "Select Wireframe Render Mode", EUserInterfaceActionType::RadioButton, FInputChord())
48 Вызывает UI_COMMAND(ViewMode_Unlit, "Unlit", "Select Unlit Render Mode", EUserInterfaceActionType::RadioButton, FInputChord())
49 Вызывает UI_COMMAND(ViewMode_Lit, "Lit", "Select Lit Render Mode", EUserInterfaceActionType::RadioButton, FInputChord())
50 Вызывает UI_COMMAND(ViewMode_ShaderComplexity, "Shader Complexity", "Select Shader Complexity Render Mode", EUserInterfaceActionType::RadioButton, FInputChord())
51 Вызывает UI_COMMAND(DetailMode_Low, "Low", "Select Low Detail Mode", EUserInterfaceActionType::RadioButton, FInputChord())
52 Вызывает UI_COMMAND(DetailMode_Medium, "Medium", "Select Medium Detail Mode", EUserInterfaceActionType::RadioButton, FInputChord())
53 Вызывает UI_COMMAND(DetailMode_High, "High", "Select High Detail Mode", EUserInterfaceActionType::RadioButton, FInputChord())
54 Вызывает UI_COMMAND(DetailMode_Epic, "Epic", "Select Epic Detail Mode", EUserInterfaceActionType::RadioButton, FInputChord())
55 Вызывает UI_COMMAND(Significance_Critical, "Critical", "Require >= Critical Significance", EUserInterfaceActionType::RadioButton, FInputChord())
56 Вызывает UI_COMMAND(Significance_High, "High", "Require High >= Significance", EUserInterfaceActionType::RadioButton, FInputChord())
57 Вызывает UI_COMMAND(Significance_Medium, "Medium", "Require >= Medium Significance", EUserInterfaceActionType::RadioButton, FInputChord())
58 Вызывает UI_COMMAND(Significance_Low, "Low", "Require >= Low Significance", EUserInterfaceActionType::RadioButton, FInputChord())
59 Вызывает UI_COMMAND(ToggleGeometry, "Geometry", "Display preview mesh", EUserInterfaceActionType::ToggleButton, FInputChord())
60 Вызывает UI_COMMAND(ToggleGeometry_Properties, "Geometry Properties", "Display Preview Mesh Properties", EUserInterfaceActionType::Button, FInputChord())
61 Вызывает UI_COMMAND(ToggleLocalVectorFields, "Vector Fields", "Display Local Vector Fields", EUserInterfaceActionType::ToggleButton, FInputChord())
62 Вызывает UI_COMMAND(ToggleOrbitMode, "Orbit Mode", "Toggle Orbit Mode", EUserInterfaceActionType::ToggleButton, FInputChord())
63 Вызывает UI_COMMAND(ToggleMotion, "Motion", "Toggle Motion", EUserInterfaceActionType::ToggleButton, FInputChord())
64 Вызывает UI_COMMAND(SetMotionRadius, "Motion Radius", "Set Motion Radius", EUserInterfaceActionType::Button, FInputChord())
65 Вызывает UI_COMMAND(ToggleBounds, "Bounds", "Display Bounds", EUserInterfaceActionType::ToggleButton, FInputChord())
66 Вызывает UI_COMMAND(ToggleBounds_SetFixedBounds, "Set Fixed Bounds", "Set Fixed Bounds", EUserInterfaceActionType::Button, FInputChord())
67 Вызывает UI_COMMAND(TogglePostProcess, "Post Process", "Toggle Post Process", EUserInterfaceActionType::ToggleButton, FInputChord())
68 Вызывает UI_COMMAND(ToggleGrid, "Grid", "Display Grid", EUserInterfaceActionType::ToggleButton, FInputChord())
69 Вызывает UI_COMMAND(ToggleLoopSystem, "Loop", "Toggle Looping", EUserInterfaceActionType::ToggleButton, FInputChord())
70 Вызывает UI_COMMAND(ToggleRealtime, "Realtime", "Toggles real time rendering in this viewport", EUserInterfaceActionType::ToggleButton, FInputChord())
71 Вызывает UI_COMMAND(CascadeBackgroundColor, "Background Color", "Change Background Color", EUserInterfaceActionType::Button, FInputChord())
72 Вызывает UI_COMMAND(ToggleWireframeSphere, "Wireframe Sphere", "Display Wireframe Sphere", EUserInterfaceActionType::ToggleButton, FInputChord())
74 Вызывает UI_COMMAND(DeleteModule, "Delete Module", "Delete Module", EUserInterfaceActionType::Button, FInputChord())
75 Вызывает UI_COMMAND(RefreshModule, "Refresh Module", "Refresh Module", EUserInterfaceActionType::Button, FInputChord())
76 Вызывает UI_COMMAND(SyncMaterial, "Sync Material", "Sync Material", EUserInterfaceActionType::Button, FInputChord())
77 Вызывает UI_COMMAND(UseMaterial, "Use Material", "Use Material", EUserInterfaceActionType::Button, FInputChord())
78 Вызывает UI_COMMAND(DupeFromHigher, "Duplicate From Higher", "Duplicate From Higher LOD", EUserInterfaceActionType::Button, FInputChord())
79 Вызывает UI_COMMAND(ShareFromHigher, "Share From Higher", "Share From Higher LOD", EUserInterfaceActionType::Button, FInputChord())
80 Вызывает UI_COMMAND(DupeFromHighest, "Duplicate From Highest", "Duplicate From Second Highest LOD", EUserInterfaceActionType::Button, FInputChord())
81 Вызывает UI_COMMAND(SetRandomSeed, "Set Random Seed", "Set Random Seed", EUserInterfaceActionType::Button, FInputChord())
82 Вызывает UI_COMMAND(ConvertToSeeded, "Convert To Seeded", "Convert To Seeded Module", EUserInterfaceActionType::Button, FInputChord())
83 Вызывает UI_COMMAND(RenameEmitter, "Rename Emitter", "Rename Emitter", EUserInterfaceActionType::Button, FInputChord())
84 Вызывает UI_COMMAND(DuplicateEmitter, "Duplicate Emitter", "Duplicate Emitter", EUserInterfaceActionType::Button, FInputChord())
85 Вызывает UI_COMMAND(DuplicateShareEmitter, "Duplicate and Share Emitter", "Duplicate and Share Emitter", EUserInterfaceActionType::Button, FInputChord())
86 Вызывает UI_COMMAND(DeleteEmitter, "Delete Emitter", "Delete Emitter", EUserInterfaceActionType::Button, FInputChord())
87 Вызывает UI_COMMAND(ExportEmitter, "Export Emitter", "Export Emitter", EUserInterfaceActionType::Button, FInputChord())
88 Вызывает UI_COMMAND(ExportAllEmitters, "Export All", "Export All Emitters", EUserInterfaceActionType::Button, FInputChord())
89 Вызывает UI_COMMAND(SelectParticleSystem, "Select Particle System", "Select Particle System", EUserInterfaceActionType::Button, FInputChord())
90 Вызывает UI_COMMAND(NewEmitterBefore, "Add New Emitter Before", "Add New Emitter Before Selected", EUserInterfaceActionType::Button, FInputChord())
91 Вызывает UI_COMMAND(NewEmitterAfter, "Add New Emitter After", "Add New Emitter After Selected", EUserInterfaceActionType::Button, FInputChord())
92 Вызывает UI_COMMAND(RemoveDuplicateModules, "Remove Duplicate Modules", "Remove Duplicate Modules", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-360972"></a>

## FCascadeCommands::FCascadeCommands

Plugins/FX/Cascade/Source/Cascade/Private/CascadeActions.h, строка 22 · function

```
FCascadeCommands::FCascadeCommands()
```

AST · строки 22–25

```
23 Инициализирует — : TCommands<FCascadeCommands>("Cascade", NSLOCTEXT("Contexts", "Cascade", "Cascade"), NAME_None, FAppStyle::GetAppStyleSetName())
24 Пустое тело функции.
```

<a id="sym-360973"></a>

## FCascadeCommands::RegisterCommands

Plugins/FX/Cascade/Source/Cascade/Private/CascadeActions.h, строка 105 · prototype

```
void FCascadeCommands::RegisterCommands()
```

Комментарий исходника

```
Initialize commands
```

<a id="sym-360974"></a>

## FCascadeEmitterCanvasClient::FCascadeEmitterCanvasClient

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 41 · function

```
FCascadeEmitterCanvasClient::FCascadeEmitterCanvasClient(TSharedPtr<FCascade> InCascade,TWeakPtr<SCascadeEmitterCanvas> InCascadeViewport)
```

AST · строки 41–164

```
42 Инициализирует — : FEditorViewportClient(nullptr) , CascadePtr(InCascade) , CascadeViewportPtr(InCascadeViewport) , EmitterWidth(180) , EmitterCollapsedWidth(18) , EmitterHeadHeight(60) , EmitterThumbBorder(5) , ModuleHeight(40) , EmptyBackgroundColor(112, 112, 112) , EmitterBackgroundColor(130, 130, 130) , EmitterSelectedColor(255, 130, 30) , EmitterUnselectedColor(180, 180, 180) , RenderModeSelected(255,200,0) , RenderModeUnselected(112, 112, 112) , Module3DDrawModeEnabledColor(255, 200, 0) , Module3DDrawModeDisabledColor(112,112,112) , RequiredModuleOffset(1) , SpawnModuleOffset(2) , ModulesOffset(3) , bInitializedModuleEntries(false)
63 Вызывает check(CascadePtr.IsValid() && CascadeViewportPtr.IsValid())
65 Объявляет — UCascadeOptions* EditorOptions = CascadePtr.Pin()->GetEditorOptions();
67 Если (EditorOptions->bUseSlimCascadeDraw == true)
69   Записывает в ModuleHeight значение FMath::Max<int32>(EditorOptions->SlimCascadeDrawHeight, 20)
71 Иначе
73   Записывает в EditorOptions->bCenterCascadeModuleText значение false
77 Записывает в ViewportType значение LVT_None
79 Записывает в CanvasDimensions значение FIntPoint(0,0)
81 Записывает в CurrentMoveMode значение MoveMode_None
82 Записывает в MouseHoldOffset значение FIntPoint(0,0)
83 Записывает в MousePressPosition значение FIntPoint(0,0)
84 Записывает в bMouseDragging значение false
85 Записывает в bMouseDown значение false
86 Ветка препроцессора — #if defined(_CASCADE_ENABLE_MODULE_DUMP_)
87   Записывает в bDrawDraggedModule значение EditorOptions->bShowModuleDump
88   Ветка препроцессора — #else //#if defined(_CASCADE_ENABLE_MODULE_DUMP_)
89     Записывает в bDrawDraggedModule значение false
92 Записывает в DraggedModule значение NULL
94 Записывает в Origin2D значение FIntPoint(0,0)
96 Записывает в ResetDragModIndex значение INDEX_NONE
98 Записывает в EmptyBackgroundColor значение EditorOptions->Empty_Background
99 Записывает в EmptyBackgroundColor.A значение 255
100 Записывает в EmitterBackgroundColor значение EditorOptions->Emitter_Background
101 Записывает в EmitterBackgroundColor.A значение 255
102 Записывает в EmitterSelectedColor значение EditorOptions->Emitter_Unselected
103 Записывает в EmitterSelectedColor.A значение 255
104 Записывает в EmitterUnselectedColor значение EditorOptions->Emitter_Selected
105 Записывает в EmitterUnselectedColor.A значение 255
107 Объявляет — FColor ColorOptionsUnselected[EPMT_MAX] = { EditorOptions->ModuleColor_General_Unselected, EditorOptions->ModuleColor_TypeData_Unselected, EditorOptions->ModuleColor_Beam_Unselected, EditorOptions->ModuleColor_Trail_Unselected, EditorOptions->ModuleColor_Spawn_Unselected, EditorOptions->ModuleColor_Required_Unselected, EditorOptions->ModuleColor_Event_Unselected, EditorOptions->ModuleColor_Light_Unselected, EditorOptions->ModuleColor_SubUV_Unselected };
118 Объявляет — FColor ColorOptionsSelected[EPMT_MAX] = { EditorOptions->ModuleColor_General_Selected, EditorOptions->ModuleColor_TypeData_Selected, EditorOptions->ModuleColor_Beam_Selected, EditorOptions->ModuleColor_Trail_Selected, EditorOptions->ModuleColor_Spawn_Selected, EditorOptions->ModuleColor_Required_Selected, EditorOptions->ModuleColor_Event_Selected, EditorOptions->ModuleColor_Light_Selected, EditorOptions->ModuleColor_SubUV_Selected };
129 Цикл — for (int32 i = 0; i < EPMT_MAX; ++i)
131   Записывает в ModuleColors[i][Selection_Unselected] значение ColorOptionsUnselected[i]
132   Записывает в ModuleColors[i][Selection_Unselected].A значение 255
133   Записывает в ModuleColors[i][Selection_Selected] значение ColorOptionsSelected[i]
134   Записывает в ModuleColors[i][Selection_Selected].A значение 255
137 Записывает в IconTex[Icon_RenderNormal] значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_Normal.CASC_Normal"), NULL, LOAD_None, NULL)
138 Вызывает check(IconTex[Icon_RenderNormal])
139 Записывает в IconTex[Icon_RenderCross] значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_Cross.CASC_Cross"), NULL, LOAD_None, NULL)
140 Вызывает check(IconTex[Icon_RenderCross])
141 Записывает в IconTex[Icon_RenderPoint] значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_Point.CASC_Point"), NULL, LOAD_None, NULL)
142 Вызывает check(IconTex[Icon_RenderPoint])
143 Записывает в IconTex[Icon_RenderNone] значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_None.CASC_None"), NULL, LOAD_None, NULL)
144 Вызывает check(IconTex[Icon_RenderNone])
145 Записывает в IconTex[Icon_RenderLights] значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_Lights.CASC_Lights"), NULL, LOAD_None, NULL)
146 Вызывает check(IconTex[Icon_RenderLights])
147 Записывает в IconTex[Icon_CurveEdit] значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_CurveEd.CASC_CurveEd"), NULL, LOAD_None, NULL)
148 Вызывает check(IconTex[Icon_RenderLights])
149 Записывает в IconTex[Icon_3DDrawEnabled] значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_ModuleEnable.CASC_ModuleEnable"), NULL, LOAD_None, NULL)
150 Вызывает check(IconTex[Icon_3DDrawEnabled])
151 Записывает в IconTex[Icon_3DDrawDisabled] значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_ModuleDisable.CASC_ModuleDisable"), NULL, LOAD_None, NULL)
152 Вызывает check(IconTex[Icon_3DDrawDisabled])
153 Записывает в IconTex[Icon_ModuleEnabled] значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_ModuleEnable.CASC_ModuleEnable"), NULL, LOAD_None, NULL)
154 Вызывает check(IconTex[Icon_ModuleEnabled])
155 Записывает в IconTex[Icon_ModuleDisabled] значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_ModuleDisable.CASC_ModuleDisable"), NULL, LOAD_None, NULL)
156 Вызывает check(IconTex[Icon_ModuleDisabled])
157 Записывает в IconTex[Icon_SoloEnabled] значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_Solo_On.CASC_Solo_On"), NULL, LOAD_None, NULL)
158 Вызывает check(IconTex[Icon_SoloEnabled])
159 Записывает в IconTex[Icon_SoloDisabled] значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_Solo_Off.CASC_Solo_Off"), NULL, LOAD_None, NULL)
160 Вызывает check(IconTex[Icon_SoloDisabled])
162 Записывает в TexModuleDisabledBackground значение (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Cascade/CASC_DisabledModule.CASC_DisabledModule"), NULL, LOAD_None, NULL)
163 Вызывает check(TexModuleDisabledBackground)
```

<a id="sym-360975"></a>

## FCascadeEmitterCanvasClient::~FCascadeEmitterCanvasClient

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 166 · function

```
FCascadeEmitterCanvasClient::~FCascadeEmitterCanvasClient()
```

AST · строки 166–168

```
167 Пустое тело функции.
```

<a id="sym-360976"></a>

## FCascadeEmitterCanvasClient::Draw

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 170 · function

```
void FCascadeEmitterCanvasClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 170–274

```
172 Если (!CascadePtr.IsValid())
174   Завершает вызов без значения
177 Вызывает UpdateScrollBars()
179 Объявляет — FVector2D ScrollBarPos = GetViewportScrollBarPositions();
181 Записывает в Origin2D.X значение -ScrollBarPos.X
182 Записывает в Origin2D.Y значение -ScrollBarPos.Y
184 Записывает в NumRejectedModulesDrawn значение 0
185 Вызывает ModuleErrorStrings.Reset()
187 Вызывает Canvas->PushAbsoluteTransform(FTranslationMatrix(FVector(Origin2D.X,Origin2D.Y,0)))
190 Если (Canvas->IsHitTesting() == false)
192   Вызывает Canvas->Clear( EmptyBackgroundColor)
194 Иначе
196   Вызывает Canvas->Clear(FLinearColor(1.0f,1.0f,1.0f,1.0f))
199 Объявляет — int32 ViewX = InViewport->GetSizeXY().X;
200 Объявляет — int32 ViewY = InViewport->GetSizeXY().Y;
202 Объявляет — UParticleSystem* ParticleSystem = CascadePtr.Pin()->GetParticleSystem();
204 Объявляет — int32 EmitterOffset = 0;
205 Цикл — for(int32 i=0; i<ParticleSystem->Emitters.Num(); i++)
207   Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[i];
208   Если (Emitter)
210     Вызывает DrawEmitter(i, EmitterOffset, Emitter, InViewport, Canvas)
213   Если (Emitter && Emitter->bCollapsed)
215     Обновляет EmitterOffset операцией += с EmitterCollapsedWidth
217   Иначе
219     Обновляет EmitterOffset операцией += с EmitterWidth
222   Вызывает Canvas->DrawTile(EmitterOffset - 1, 0, 1, ViewY - Origin2D.Y, 0.f, 0.f, 0.f, 0.f, FLinearColor::Black)
226 Вызывает Canvas->DrawTile(0, EmitterHeadHeight-1, ViewX - Origin2D.X, 1, 0.f, 0.f, 0.f, 0.f, FLinearColor::Black)
229 Если (bDrawDraggedModule)
231   Вызывает DrawModuleDump(InViewport, Canvas)
235 Если ((CurrentMoveMode != MoveMode_None) && bMouseDragging)
237   Если (DraggedModule)
239     Вызывает DrawDraggedModule(DraggedModule, InViewport, Canvas)
243 Вызывает Canvas->PopTransform()
247 Объявляет — UFont* ErrorFont = GEngine->GetSmallFont();
248 Объявляет — const int32 LineHeight = FMath::TruncToInt( ErrorFont->GetMaxCharHeight() );
249 Объявляет — int32 DrawY = ViewY - 2 - LineHeight;
251 Цикл — for (int32 i = 0; i < ModuleErrorStrings.Num(); ++i)
253   Вызывает Canvas->DrawShadowedString( 2, DrawY, *ModuleErrorStrings[i], ErrorFont, FLinearColor::Red )
260   Обновляет DrawY операцией -= с LineHeight
263 Если (NumRejectedModulesDrawn != 0)
265   Вызывает Canvas->DrawShadowedText( 2, DrawY, NSLOCTEXT("UnrealEd", "InvalidModules", "An emitter has modules that are incompatible with its type data."), ErrorFont, FLinearColor::Red )
```

<a id="sym-360977"></a>

## FCascadeEmitterCanvasClient::InputKey

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 276 · function

```
bool FCascadeEmitterCanvasClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 276–700

```
278 Объявляет — bool bHandled = false;
280 Объявляет — bool bLODIsValid = true;
281 Объявляет — UParticleSystem* ParticleSystem = CascadePtr.Pin()->GetParticleSystem();
282 Объявляет — bool bCtrlDown = EventArgs.Viewport->KeyState(EKeys::LeftControl) || EventArgs.Viewport->KeyState(EKeys::RightControl);
283 Объявляет — bool bShiftDown = EventArgs.Viewport->KeyState(EKeys::LeftShift) || EventArgs.Viewport->KeyState(EKeys::RightShift);
284 Объявляет — bool bAltDown = EventArgs.Viewport->KeyState(EKeys::LeftAlt) || EventArgs.Viewport->KeyState(EKeys::RightAlt);
285 Объявляет — int32 HitX = EventArgs.Viewport->GetMouseX();
286 Объявляет — int32 HitY = EventArgs.Viewport->GetMouseY();
287 Объявляет — FIntPoint MousePos = FIntPoint(HitX, HitY);
289 Если (EventArgs.Key == EKeys::LeftMouseButton || EventArgs.Key == EKeys::RightMouseButton)
291   Записывает в bHandled значение true
293   Если (EventArgs.Event == IE_Pressed)
295     Если (EventArgs.Key == EKeys::LeftMouseButton)
297       Записывает в MousePressPosition значение MousePos
298       Записывает в bMouseDown значение true
301     Объявляет — HHitProxy* HitResult = EventArgs.Viewport->GetHitProxy(HitX,HitY);
304     Объявляет — bool bHandledHitProxy = true;
306     Если (HitResult)
308       Если (HitResult->IsA(HCascadeEdEmitterProxy::StaticGetType()))
310         Объявляет — UParticleEmitter* Emitter = ((HCascadeEdEmitterProxy*)HitResult)->Emitter;
311         Вызывает CascadePtr.Pin()->SetSelectedEmitter(Emitter)
313         Если (EventArgs.Key == EKeys::RightMouseButton)
315           Вызывает OpenEmitterMenu()
318       Иначе
318         Если (HitResult->IsA(HCascadeEdEmitterEnableProxy::StaticGetType()))
320           Если (bLODIsValid && (ParticleSystem != nullptr))
322             Вызывает CascadePtr.Pin()->ToggleEnableOnSelectedEmitter(((HCascadeEdDrawModeButtonProxy*)HitResult)->Emitter)
325         Иначе
325           Если (HitResult->IsA(HCascadeEdDrawModeButtonProxy::StaticGetType()))
327             Если (bLODIsValid)
329               Объявляет — UParticleEmitter* Emitter = ((HCascadeEdDrawModeButtonProxy*)HitResult)->Emitter;
330               Объявляет — EEmitterRenderMode DrawMode = (EEmitterRenderMode)((HCascadeEdDrawModeButtonProxy*)HitResult)->DrawMode;
332               Выбор ветви — switch (DrawMode)
334                 Ветка ERM_Normal
334                   Записывает в DrawMode значение ERM_Point
334                   Выходит из ближайшего цикла или switch — break;
335                 Ветка ERM_Point
335                   Записывает в DrawMode значение ERM_Cross
335                   Выходит из ближайшего цикла или switch — break;
336                 Ветка ERM_Cross
336                   Записывает в DrawMode значение ERM_LightsOnly
336                   Выходит из ближайшего цикла или switch — break;
337                 Ветка ERM_LightsOnly
337                   Записывает в DrawMode значение ERM_None
337                   Выходит из ближайшего цикла или switch — break;
338                 Ветка ERM_None
338                   Записывает в DrawMode значение ERM_Normal
338                   Выходит из ближайшего цикла или switch — break;
340               Вызывает CascadePtr.Pin()->SetSelectedEmitter(Emitter)
341               Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel(Emitter);
342               Если (LODLevel && LODLevel->IsModuleEditable(LODLevel->RequiredModule))
344                 Записывает в Emitter->EmitterRenderMode значение DrawMode
348           Иначе
348             Если (HitResult->IsA(HCascadeEdSoloButtonProxy::StaticGetType()))
350               Если (bLODIsValid)
352                 Объявляет — UParticleEmitter* Emitter = ((HCascadeEdSoloButtonProxy*)HitResult)->Emitter;
353                 Объявляет — bool bIsSoloing = CascadePtr.Pin()->GetParticleSystem()->ToggleSoloing(Emitter);
354                 Вызывает CascadePtr.Pin()->SetIsSoloing(bIsSoloing)
355                 Вызывает CascadePtr.Pin()->SetSelectedEmitter(Emitter)
358             Иначе
358               Если (HitResult->IsA(HCascadeEdColorButtonProxy::StaticGetType()))
360                 Если (bLODIsValid)
362                   Объявляет — UParticleEmitter* Emitter = ((HCascadeEdModuleProxy*)HitResult)->Emitter;
363                   Объявляет — UParticleModule* Module = ((HCascadeEdModuleProxy*)HitResult)->Module;
365                   Если (Module || Emitter)
367                     Объявляет — TWeakObjectPtr<UObject> WeakTarget;
368                     Объявляет — TOptional<FLinearColor> InitialColor;
369                     Если (Module)
371                       Записывает в InitialColor значение Module->ModuleEditorColor
372                       Записывает в WeakTarget значение Module
374                     Иначе
376                       Вызывает check(Emitter)
377                       Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel(Emitter);
378                       Если ( LODLevel )
380                         Записывает в InitialColor значение Emitter->EmitterEditorColor
381                         Записывает в WeakTarget значение Emitter
385                     Если (InitialColor.IsSet())
388                       Вызывает EventArgs.Viewport->LockMouseToViewport(false)
389                       Вызывает EventArgs.Viewport->CaptureMouse(false)
391                       Объявляет — FColorPickerArgs PickerArgs = FColorPickerArgs(InitialColor.GetValue(), FOnLinearColorValueChanged::CreateLambda([WeakTarget](FLinearColor NewValue) { if (UObject* Target = WeakTarget.Get()) { if (UParticleModule* Module = Cast<UParticleModule>(Target)) { Module->ModuleEditorColor = NewValue.ToFColorSRGB(); } else if (UParticleEmitter* Emitter = CastChecked<UParticleEmitter>(Target)) { Emitter->EmitterEditorColor = NewValue.ToFColorSRGB(); } } }));
406                       Записывает в PickerArgs.bClampValue значение true
407                       Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create( TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma) )
409                       Вызывает OpenColorPicker(PickerArgs)
414               Иначе
414                 Если (HitResult->IsA(HCascadeEdModuleProxy::StaticGetType()))
416                   Объявляет — UParticleEmitter* Emitter = ((HCascadeEdModuleProxy*)HitResult)->Emitter;
417                   Объявляет — UParticleModule* Module = ((HCascadeEdModuleProxy*)HitResult)->Module;
419                   Вызывает CascadePtr.Pin()->SetSelectedModule(Emitter, Module)
421                   Если (EventArgs.Key == EKeys::RightMouseButton)
423                     Если (bMouseDragging)
427                     Иначе
429                       Вызывает OpenModuleMenu()
432                   Иначе
434                     Вызывает check(CascadePtr.Pin()->GetSelectedModule())
437                     Если (bCtrlDown || bAltDown)
439                       Вызывает CascadePtr.Pin()->SetCopyModule(Emitter, Module)
440                       Записывает в CurrentMoveMode значение MoveMode_Copy
442                     Иначе
442                       Если (bShiftDown)
444                         Записывает в CurrentMoveMode значение MoveMode_Instance
446                       Иначе
448                         Записывает в CurrentMoveMode значение MoveMode_Move
452                     Объявляет — FVector2D ModuleTopLeft(FindModuleTopLeft(Emitter, Module, EventArgs.Viewport));
453                     Записывает в MouseHoldOffset значение (ModuleTopLeft*GetDPIScale()- FVector2D(MousePressPosition)).IntPoint()
456                 Иначе
456                   Если (HitResult->IsA(HCascadeEdGraphButton::StaticGetType()))
458                     Если (bLODIsValid)
460                       Объявляет — UParticleEmitter* Emitter = ((HCascadeEdModuleProxy*)HitResult)->Emitter;
461                       Объявляет — UParticleModule* Module = ((HCascadeEdModuleProxy*)HitResult)->Module;
463                       Если (Module)
465                         Вызывает CascadePtr.Pin()->SetSelectedModule(Emitter, Module)
467                       Иначе
469                         Вызывает CascadePtr.Pin()->SetSelectedEmitter(Emitter)
472                       Объявляет — TArray<const FCurveEdEntry*> CurveEntries;
473                       Объявляет — const bool bNewCurve = CascadePtr.Pin()->AddSelectedToGraph(CurveEntries);
474                       Если ( !bNewCurve )
476                         Вызывает CascadePtr.Pin()->ShowDesiredCurvesOnly(CurveEntries)
480                   Иначе
480                     Если (HitResult->IsA(HCascadeEd3DDrawModeButtonProxy::StaticGetType()))
482                       Если (bLODIsValid)
484                         Объявляет — UParticleModule* Module = ((HCascadeEdModuleProxy*)HitResult)->Module;
485                         Вызывает check(Module)
486                         Записывает в Module->b3DDrawMode значение !Module->b3DDrawMode
489                     Иначе
489                       Если (HitResult->IsA(HCascadeEd3DDrawModeOptionsButtonProxy::StaticGetType()))
491                         Если (bLODIsValid)
493                           Объявляет — UParticleModule* Module = ((HCascadeEdModuleProxy*)HitResult)->Module;
494                           Вызывает check(Module)
496                           Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Prompt_7", "3DDrawMode Options Menu!"))
499                       Иначе
499                         Если (HitResult->IsA(HCascadeEdEnableButtonProxy::StaticGetType()))
501                           Если (bLODIsValid)
503                             Объявляет — UParticleEmitter* Emitter = ((HCascadeEdModuleProxy*)HitResult)->Emitter;
504                             Вызывает check(Emitter)
505                             Объявляет — UParticleModule* Module = ((HCascadeEdModuleProxy*)HitResult)->Module;
506                             Вызывает check(Module)
507                             Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel(Emitter);
508                             Если (LODLevel && LODLevel->IsModuleEditable(Module))
510                               Записывает в Module->bEnabled значение !Module->bEnabled
511                               Вызывает Module->PostEditChange()
512                               Вызывает CascadePtr.Pin()->OnRestartInLevel()
516                         Иначе
518                           Записывает в bHandledHitProxy значение false
521     Иначе
523       Записывает в bHandledHitProxy значение false
526     Если (bHandledHitProxy == false)
528       Вызывает CascadePtr.Pin()->SetSelectedModule(nullptr, nullptr)
530       Если (EventArgs.Key == EKeys::RightMouseButton)
532         Вызывает OpenBackgroundMenu()
537   Иначе
537     Если (EventArgs.Event == IE_Released)
540       Если ((CurrentMoveMode != MoveMode_None) && bMouseDragging)
542         Объявляет — TArray<UParticleModule*>& ModuleDumpList = CascadePtr.Pin()->GetDraggedModuleList();
543         Если (DraggedModule)
546           Объявляет — UParticleEmitter* TargetEmitter = NULL;
547           Объявляет — int32 TargetIndex = INDEX_NONE;
548           Вызывает FindDesiredModulePosition(MousePos, TargetEmitter, TargetIndex)
550           Если (TargetEmitter && (TargetEmitter->bCollapsed == true))
552             Записывает в TargetEmitter значение NULL
555           Если (!TargetEmitter || TargetIndex == INDEX_NONE)
558             Если (bDrawDraggedModule)
560               Вызывает ModuleDumpList.Add(DraggedModule)
561               Записывает в DraggedModule значение nullptr
563             Иначе
563               Если (CurrentMoveMode == MoveMode_Move)
566                 Если ((ResetDragModIndex != INDEX_NONE) && CascadePtr.Pin()->GetSelectedEmitter())
568                   Вызывает CascadePtr.Pin()->InsertModule(DraggedModule, CascadePtr.Pin()->GetSelectedEmitter(), ResetDragModIndex, true)
569                   Вызывает CascadePtr.Pin()->GetSelectedEmitter()->UpdateModuleLists()
570                   Вызывает RemoveFromDraggedList(DraggedModule)
572                 Иначе
574                   Вызывает ModuleDumpList.Add(DraggedModule)
578           Иначе
581             Если ((CurrentMoveMode == MoveMode_Move) || (CurrentMoveMode == MoveMode_Instance) || (CurrentMoveMode == MoveMode_Copy))
583               Если (CurrentMoveMode == MoveMode_Copy)
585                 Вызывает CascadePtr.Pin()->CopyModuleToEmitter(DraggedModule, TargetEmitter, ParticleSystem, TargetIndex)
586                 Вызывает TargetEmitter->UpdateModuleLists()
587                 Вызывает RemoveFromDraggedList(DraggedModule)
589               Иначе
591                 Если (CascadePtr.Pin()->InsertModule(DraggedModule, TargetEmitter, TargetIndex, true))
593                   Вызывает TargetEmitter->UpdateModuleLists()
595                 Иначе
597                   Вызывает CascadePtr.Pin()->InsertModule(DraggedModule, CascadePtr.Pin()->GetSelectedEmitter(), ResetDragModIndex, true)
598                   Вызывает CascadePtr.Pin()->GetSelectedEmitter()->UpdateModuleLists()
600                 Вызывает RemoveFromDraggedList(DraggedModule)
603               Вызывает CascadePtr.Pin()->OnRestartInLevel()
609       Записывает в bMouseDown значение false
610       Записывает в bMouseDragging значение false
611       Записывает в CurrentMoveMode значение MoveMode_None
612       Записывает в DraggedModule значение nullptr
614       Вызывает EventArgs.Viewport->Invalidate()
616     Иначе
616       Если (EventArgs.Event == IE_DoubleClick)
618         Если (EventArgs.Key == EKeys::LeftMouseButton)
620           Объявляет — HHitProxy* HitResult = EventArgs.Viewport->GetHitProxy(HitX,HitY);
621           Если (HitResult)
623             Если (HitResult->IsA(HCascadeEdEmitterProxy::StaticGetType()))
625               Объявляет — UParticleEmitter* Emitter = ((HCascadeEdEmitterProxy*)HitResult)->Emitter;
626               Если (Emitter)
628                 Записывает в Emitter->bCollapsed значение !Emitter->bCollapsed
629                 Если (Emitter->bCollapsed == true)
631                   Вызывает CascadePtr.Pin()->SetSelectedModule(NULL)
633                 Вызывает EventArgs.Viewport->Invalidate()
641 Если (EventArgs.Event == IE_Pressed)
643   Если (bMouseDragging && (CurrentMoveMode != MoveMode_None))
646     Записывает в bHandled значение true
648   Иначе
650     Если ( EventArgs.Key == EKeys::Platform_Delete )
652       Если (CascadePtr.Pin()->GetSelectedModule())
654         Вызывает CascadePtr.Pin()->OnDeleteModule(true)
656       Иначе
658         Вызывает CascadePtr.Pin()->OnDeleteEmitter()
660       Записывает в bHandled значение true
662     Иначе
662       Если (EventArgs.Key == EKeys::Left)
664         Вызывает CascadePtr.Pin()->MoveSelectedEmitter(-1)
665         Записывает в bHandled значение true
667       Иначе
667         Если (EventArgs.Key == EKeys::Right)
669           Вызывает CascadePtr.Pin()->MoveSelectedEmitter(1)
670           Записывает в bHandled значение true
672         Иначе
672           Если ((EventArgs.Key == EKeys::Z) && bCtrlDown)
674             Вызывает CascadePtr.Pin()->OnUndo()
675             Записывает в bHandled значение true
677           Иначе
677             Если ((EventArgs.Key == EKeys::Y) && bCtrlDown)
679               Вызывает CascadePtr.Pin()->OnRedo()
680               Записывает в bHandled значение true
682             Иначе
682               Если (EventArgs.Key == EKeys::PageDown)
684                 Вызывает CascadePtr.Pin()->OnJumpToLowerLOD()
685                 Записывает в bHandled значение true
687               Иначе
687                 Если (EventArgs.Key == EKeys::PageUp)
689                   Вызывает CascadePtr.Pin()->OnJumpToHigherLOD()
690                   Записывает в bHandled значение true
697 Обновляет bHandled операцией |= с InputTakeScreenshot(EventArgs.Viewport, EventArgs.Key, EventArgs.Event)
699 Возвращает bHandled
```

<a id="sym-360978"></a>

## FCascadeEmitterCanvasClient::InputKey::__anon175bde1d0102

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 392 · function

```
FCascadeEmitterCanvasClient::InputKey::__anon175bde1d0102(FLinearColor NewValue)
```

Лямбда AST · строки 392–405

```
391 Захват лямбды — [WeakTarget]
393 Если (UObject* Target = WeakTarget.Get())
395   Если (UParticleModule* Module = Cast<UParticleModule>(Target))
397     Записывает в Module->ModuleEditorColor значение NewValue.ToFColorSRGB()
399   Иначе
399     Если (UParticleEmitter* Emitter = CastChecked<UParticleEmitter>(Target))
401       Записывает в Emitter->EmitterEditorColor значение NewValue.ToFColorSRGB()
```

<a id="sym-360979"></a>

## FCascadeEmitterCanvasClient::CapturedMouseMove

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 702 · function

```
void FCascadeEmitterCanvasClient::CapturedMouseMove(FViewport * InViewport,int32 X,int32 Y)
```

AST · строки 702–845

```
705 Если (bMouseDown && !bMouseDragging)
707   Объявляет — UParticleEmitter* SelectedEmitter = CascadePtr.Pin()->GetSelectedEmitter();
708   Объявляет — UParticleModule* SelectedModule = CascadePtr.Pin()->GetSelectedModule();
709   Объявляет — int32 SelectedModuleIndex = CascadePtr.Pin()->GetSelectedModuleIndex();
712   Объявляет — FIntPoint TotalMouseMove = FIntPoint(X,Y) - MousePressPosition;
714   Объявляет — int32 MoveThresh = CascadePtr.Pin()->GetEditorOptions() ? CascadePtr.Pin()->GetEditorOptions()->Cascade_MouseMoveThreshold : 4;
715   Записывает в MoveThresh значение FMath::Max<int32>(4,MoveThresh)
716   Если (TotalMouseMove.SizeSquared() > FMath::Square(MoveThresh))
718     Если ((SelectedModuleIndex == INDEX_REQUIREDMODULE) || (SelectedModuleIndex == INDEX_SPAWNMODULE))
722       Если ((InViewport->KeyState(EKeys::LeftControl) || InViewport->KeyState(EKeys::RightControl)) || (InViewport->KeyState(EKeys::LeftShift) || InViewport->KeyState(EKeys::RightShift)))
725         Записывает в bMouseDragging значение true
728     Иначе
730       Записывает в bMouseDragging значение true
734   Если (SelectedEmitter)
736     Объявляет — int32 CurrentLODIndex = CascadePtr.Pin()->GetCurrentlySelectedLODLevelIndex();
737     Если (CurrentLODIndex != 0)
739       Записывает в MousePressPosition значение FIntPoint(X,Y)
740       Записывает в bMouseDragging значение false
746   Если (bMouseDragging && (CurrentMoveMode != MoveMode_None))
748     Если (SelectedModule)
750       Записывает в DraggedModule значение SelectedModule
752       Если (SelectedEmitter)
755         Если (DraggedModules.Num() == 0)
758           Вызывает DraggedModules.InsertUninitialized(0, SelectedEmitter->LODLevels.Num())
761         Цикл — for (int32 LODIndex = 0; LODIndex < SelectedEmitter->LODLevels.Num(); LODIndex++)
763           Объявляет — UParticleLODLevel* LODLevel = SelectedEmitter->LODLevels[LODIndex];
764           Если (LODLevel)
766             Если (SelectedModuleIndex >= 0)
768               Записывает в DraggedModules[LODIndex] значение LODLevel->Modules[SelectedModuleIndex]
770             Иначе
772               Если (SelectedModuleIndex == INDEX_TYPEDATAMODULE)
774                 Записывает в DraggedModules[LODIndex] значение LODLevel->TypeDataModule
776               Иначе
776                 Если (SelectedModuleIndex == INDEX_REQUIREDMODULE)
778                   Записывает в DraggedModules[LODIndex] значение LODLevel->RequiredModule
780                 Иначе
780                   Если (SelectedModuleIndex == INDEX_SPAWNMODULE)
782                     Записывает в DraggedModules[LODIndex] значение LODLevel->SpawnModule
789       Если (CurrentMoveMode == MoveMode_Move)
792         Записывает в ResetDragModIndex значение INDEX_NONE
793         Если (SelectedEmitter)
795           Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel();
796           Если (LODLevel)
798             Цикл — for (int32 i=0; i < LODLevel->Modules.Num(); i++)
800               Если (LODLevel->Modules[i] == SelectedModule)
802                 Записывает в ResetDragModIndex значение i
807           Если (ResetDragModIndex == INDEX_NONE)
809             Если (SelectedModule->IsA(UParticleModuleTypeDataBase::StaticClass()))
811               Записывает в ResetDragModIndex значение INDEX_TYPEDATAMODULE
813             Иначе
813               Если (SelectedModule->IsA(UParticleModuleRequired::StaticClass()))
815                 Записывает в ResetDragModIndex значение INDEX_REQUIREDMODULE
817               Иначе
817                 Если (SelectedModule->IsA(UParticleModuleSpawn::StaticClass()))
819                   Записывает в ResetDragModIndex значение INDEX_SPAWNMODULE
823           Вызывает check(ResetDragModIndex != INDEX_NONE)
824           Если ((ResetDragModIndex != INDEX_SPAWNMODULE) && (ResetDragModIndex != INDEX_REQUIREDMODULE))
827             Вызывает CascadePtr.Pin()->OnDeleteModule(false)
830         Иначе
833           Вызывает RemoveFromDraggedList(SelectedModule)
841 Если (bMouseDragging && CurrentMoveMode != MoveMode_None)
843   Вызывает InViewport->Invalidate()
```

<a id="sym-360980"></a>

## FCascadeEmitterCanvasClient::GetViewportVerticalScrollBarRatio

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 847 · function

```
float FCascadeEmitterCanvasClient::GetViewportVerticalScrollBarRatio() const
```

AST · строки 847–861

```
849 Если (CanvasDimensions.Y == 0.0f)
851   Возвращает 1.0f
854 Объявляет — float WidgetHeight = 1.0f;
855 Если (CascadeViewportPtr.Pin()->GetVerticalScrollBar().IsValid())
857   Записывает в WidgetHeight значение CascadeViewportPtr.Pin()->GetViewport()->GetSizeXY().Y
860 Возвращает WidgetHeight / CanvasDimensions.Y
```

<a id="sym-360981"></a>

## FCascadeEmitterCanvasClient::GetViewportHorizontalScrollBarRatio

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 863 · function

```
float FCascadeEmitterCanvasClient::GetViewportHorizontalScrollBarRatio() const
```

AST · строки 863–872

```
865 Объявляет — float WidgetWidth = 1.0f;
866 Если (CascadeViewportPtr.Pin()->GetHorizontalScrollBar().IsValid())
868   Записывает в WidgetWidth значение CascadeViewportPtr.Pin()->GetViewport()->GetSizeXY().X
871 Возвращает WidgetWidth / CanvasDimensions.X
```

<a id="sym-360982"></a>

## FCascadeEmitterCanvasClient::GetDraggedModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 874 · function

```
UParticleModule * FCascadeEmitterCanvasClient::GetDraggedModule()
```

AST · строки 874–877

```
876 Возвращает DraggedModule
```

<a id="sym-360983"></a>

## FCascadeEmitterCanvasClient::GetDraggedModules

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 879 · function

```
TArray<UParticleModule * > & FCascadeEmitterCanvasClient::GetDraggedModules()
```

Границы Ctags · строки 879–882

```
881 Возвращает DraggedModules
```

<a id="sym-360984"></a>

## FCascadeEmitterCanvasClient::UpdateScrollBars

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 884 · function

```
void FCascadeEmitterCanvasClient::UpdateScrollBars()
```

AST · строки 884–955

```
886 Записывает в CanvasDimensions.Y значение 0
887 Записывает в CanvasDimensions.X значение 0
888 Объявляет — UParticleSystem* ParticleSystem = CascadePtr.Pin()->GetParticleSystem();
889 Цикл — for (int32 i = 0; i < ParticleSystem->Emitters.Num(); ++i)
891   Объявляет — int32 Height = 0;
892   Объявляет — UParticleEmitter* Emitter = ParticleSystem->Emitters[i];
894   Если (Emitter)
896     Если (Emitter->bCollapsed)
898       Обновляет CanvasDimensions.X операцией += с EmitterCollapsedWidth
900     Иначе
902       Обновляет CanvasDimensions.X операцией += с EmitterWidth
905     Записывает в Height значение EmitterHeadHeight + ModulesOffset * ModuleHeight
907     Объявляет — UParticleEmitter* SaveSelectedEmitter = CascadePtr.Pin()->GetSelectedEmitter();
908     Вызывает CascadePtr.Pin()->SetSelectedEmitter(Emitter, true)
909     Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel();
910     Если (LODLevel)
912       Обновляет Height операцией += с LODLevel->Modules.Num() * ModuleHeight
914     Вызывает CascadePtr.Pin()->SetSelectedEmitter(SaveSelectedEmitter, true)
916     Если (Height > CanvasDimensions.Y)
918       Записывает в CanvasDimensions.Y значение Height
922 Обновляет CanvasDimensions.X операцией += с EmitterWidth
924 Если (CascadeViewportPtr.Pin()->GetVerticalScrollBar().IsValid() && CascadeViewportPtr.Pin()->GetHorizontalScrollBar().IsValid())
926   Объявляет — float VRatio = GetViewportVerticalScrollBarRatio();
927   Объявляет — float HRatio = GetViewportHorizontalScrollBarRatio();
928   Объявляет — float VDistFromBottom = CascadeViewportPtr.Pin()->GetVerticalScrollBar()->DistanceFromBottom();
929   Объявляет — float HDistFromBottom = CascadeViewportPtr.Pin()->GetHorizontalScrollBar()->DistanceFromBottom();
931   Если (VRatio < 1.0f)
933     Если (VDistFromBottom < 1.0f)
935       Вызывает CascadeViewportPtr.Pin()->GetVerticalScrollBar()->SetState(FMath::Clamp(1.0f - VRatio - VDistFromBottom, 0.0f, 1.0f), VRatio)
937     Иначе
939       Вызывает CascadeViewportPtr.Pin()->GetVerticalScrollBar()->SetState(0.0f, VRatio)
943   Если (HRatio < 1.0f)
945     Если (HDistFromBottom < 1.0f)
947       Вызывает CascadeViewportPtr.Pin()->GetHorizontalScrollBar()->SetState(FMath::Clamp(1.0f - HRatio - HDistFromBottom, 0.0f, 1.0f), HRatio)
949     Иначе
951       Вызывает CascadeViewportPtr.Pin()->GetHorizontalScrollBar()->SetState(0.0f, HRatio)
```

<a id="sym-360985"></a>

## FCascadeEmitterCanvasClient::ChangeViewportScrollBarPosition

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 957 · function

```
void FCascadeEmitterCanvasClient::ChangeViewportScrollBarPosition(EScrollDirection Direction)
```

AST · строки 957–975

```
959 Если (CascadeViewportPtr.Pin()->GetVerticalScrollBar().IsValid())
961   Объявляет — float Ratio = GetViewportVerticalScrollBarRatio();
962   Объявляет — float DistFromBottom = CascadeViewportPtr.Pin()->GetVerticalScrollBar()->DistanceFromBottom();
963   Объявляет — float OneMinusRatio = 1.0f - Ratio;
964   Объявляет — float Diff = 0.1f * OneMinusRatio;
966   Если (Direction == Scroll_Down)
968     Обновляет Diff операцией *= с -1.0f
971   Вызывает CascadeViewportPtr.Pin()->GetVerticalScrollBar()->SetState(FMath::Clamp(OneMinusRatio - DistFromBottom + Diff, 0.0f, OneMinusRatio), Ratio)
973   Вызывает CascadeViewportPtr.Pin()->RefreshViewport()
```

<a id="sym-360986"></a>

## FCascadeEmitterCanvasClient::GetViewportScrollBarPositions

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 977 · function

```
FVector2D FCascadeEmitterCanvasClient::GetViewportScrollBarPositions() const
```

AST · строки 977–1009

```
979 Объявляет — FVector2D Positions = FVector2D::ZeroVector;
980 Если (CascadeViewportPtr.Pin()->GetVerticalScrollBar().IsValid() && CascadeViewportPtr.Pin()->GetHorizontalScrollBar().IsValid())
982   Объявляет — uint32 Width = CanvasDimensions.X;
983   Объявляет — uint32 Height = CanvasDimensions.Y;
984   Объявляет — float VRatio = GetViewportVerticalScrollBarRatio();
985   Объявляет — float HRatio = GetViewportHorizontalScrollBarRatio();
986   Объявляет — float VDistFromBottom = CascadeViewportPtr.Pin()->GetVerticalScrollBar()->DistanceFromBottom();
987   Объявляет — float HDistFromBottom = CascadeViewportPtr.Pin()->GetHorizontalScrollBar()->DistanceFromBottom();
989   Если ((CascadeViewportPtr.Pin()->GetVerticalScrollBar()->GetVisibility() == EVisibility::Visible) && VDistFromBottom < 1.0f)
991     Записывает в Positions.Y значение FMath::Clamp(1.0f - VRatio - VDistFromBottom, 0.0f, 1.0f) * Height
993   Иначе
995     Записывает в Positions.Y значение 0.0f
998   Если ((CascadeViewportPtr.Pin()->GetHorizontalScrollBar()->GetVisibility() == EVisibility::Visible) && HDistFromBottom < 1.0f)
1000     Записывает в Positions.X значение FMath::Clamp(1.0f - HRatio - HDistFromBottom, 0.0f, 1.0f) * Width
1002   Иначе
1004     Записывает в Positions.X значение 0.0f
1008 Возвращает Positions
```

<a id="sym-360987"></a>

## FCascadeEmitterCanvasClient::DrawEmitter

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1011 · function

```
void FCascadeEmitterCanvasClient::DrawEmitter(int32 Index,int32 XPos,UParticleEmitter * Emitter,FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 1011–1060

```
1013 Объявляет — int32 ViewY = InViewport->GetSizeXY().Y;
1015 Если (Emitter && (Emitter->bCollapsed == false))
1020   Вызывает DrawHeaderBlock(Index, XPos, Emitter, InViewport, Canvas)
1023   Вызывает DrawTypeDataBlock(XPos, Emitter, InViewport, Canvas)
1026   Вызывает DrawRequiredBlock(XPos, Emitter, InViewport, Canvas)
1029   Вызывает DrawSpawnBlock(XPos, Emitter, InViewport, Canvas)
1032   Объявляет — int32 YPos = EmitterHeadHeight + ModulesOffset * ModuleHeight;
1033   Объявляет — int32 j;
1035   Объявляет — UParticleEmitter* SaveSelectedEmitter = CascadePtr.Pin()->GetSelectedEmitter();
1037   Вызывает CascadePtr.Pin()->SetSelectedEmitter(Emitter, true)
1038   Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel();
1039   Если (LODLevel)
1041     Цикл — for(j = 0; j < LODLevel->Modules.Num(); j++)
1043       Объявляет — UParticleModule* Module = LODLevel->Modules[j];
1044       Вызывает check(Module)
1045       Если (!(Module->IsA(UParticleModuleTypeDataBase::StaticClass())))
1047         Вызывает DrawModule(XPos, YPos, Emitter, Module, InViewport, Canvas)
1049         Обновляет YPos операцией += с ModuleHeight
1053   Вызывает CascadePtr.Pin()->SetSelectedEmitter(SaveSelectedEmitter, true)
1055 Иначе
1058   Вызывает DrawCollapsedHeaderBlock(Index, XPos, Emitter, InViewport, Canvas)
```

<a id="sym-360988"></a>

## FCascadeEmitterCanvasClient::DrawHeaderBlock

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1062 · function

```
void FCascadeEmitterCanvasClient::DrawHeaderBlock(int32 Index,int32 XPos,UParticleEmitter * Emitter,FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 1062–1291

```
1064 Объявляет — int32 ViewY = InViewport->GetSizeXY().Y;
1065 Объявляет — FColor HeadColor = (Emitter == CascadePtr.Pin()->GetSelectedEmitter()) ? EmitterSelectedColor : EmitterUnselectedColor;
1067 Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel(Emitter);
1068 Если (LODLevel == NULL)
1070   Завершает вызов без значения
1073 Если (Canvas->IsHitTesting())
1075   Вызывает Canvas->SetHitProxy(new HCascadeEdEmitterProxy(Emitter))
1079 Если (LODLevel->bEnabled == true)
1081   Вызывает Canvas->DrawTile(XPos, 0, EmitterWidth, EmitterHeadHeight, 0.f, 0.f, 1.f, 1.f, HeadColor)
1083 Иначе
1085   Вызывает Canvas->DrawTile(XPos, 0, EmitterWidth, EmitterHeadHeight, 0.f, 0.f, 1.f, 1.f, HeadColor, TexModuleDisabledBackground->GetResource())
1088 Объявляет — UParticleSpriteEmitter* SpriteEmitter = Cast<UParticleSpriteEmitter>(Emitter);
1089 Если (!Canvas->IsHitTesting())
1091   Если (SpriteEmitter)
1093     Объявляет — FString TempString;
1095     Записывает в TempString значение SpriteEmitter->GetEmitterName().ToString()
1096     Вызывает Canvas->DrawShadowedString(XPos + 10, 5, *TempString, GEngine->GetSmallFont(), FLinearColor::White)
1098     Объявляет — int32 ThumbSize = EmitterHeadHeight - 2*EmitterThumbBorder;
1099     Объявляет — FIntPoint ThumbPos(XPos + EmitterWidth - ThumbSize - EmitterThumbBorder, EmitterThumbBorder);
1100     Обновляет ThumbPos.X операцией += с Origin2D.X
1101     Обновляет ThumbPos.Y операцией += с Origin2D.Y
1103     Объявляет — UParticleLODLevel* HighestLODLevel = Emitter->LODLevels[0];
1105     Записывает в TempString значение FString::Printf(TEXT("%4d"), HighestLODLevel->PeakActiveParticles)
1106     Вызывает Canvas->DrawShadowedString(XPos + 90, 25, *TempString, GEngine->GetSmallFont(), FLinearColor::White)
1108     Если (!Canvas->IsHitTesting())
1111       Вызывает check(LODLevel->RequiredModule)
1113       Объявляет — UMaterialInterface* MaterialInterface = LODLevel->RequiredModule->Material;
1115       Объявляет — UParticleModuleTypeDataMesh* MeshTD = Cast<UParticleModuleTypeDataMesh>(LODLevel->TypeDataModule);
1116       Если (MeshTD)
1118         Объявляет — UStaticMesh* Mesh = MeshTD->Mesh;
1120         Если (Mesh)
1123           Если (MeshTD->bOverrideMaterial == false)
1125             Записывает в MaterialInterface значение Mesh->GetMaterial(0)
1129           Цикл — for (int32 ModIndex = 0; ModIndex < LODLevel->Modules.Num(); ModIndex++)
1131             Объявляет — UParticleModuleMeshMaterial* MeshMatMod = Cast<UParticleModuleMeshMaterial>(LODLevel->Modules[ModIndex]);
1132             Если (MeshMatMod && MeshMatMod->bEnabled)
1134               Цикл — for (int32 MatIndex = 0; MatIndex < MeshMatMod->MeshMaterials.Num(); MatIndex++)
1136                 Если (MeshMatMod->MeshMaterials[MatIndex])
1138                   Записывает в MaterialInterface значение MeshMatMod->MeshMaterials[MatIndex]
1139                   Выходит из ближайшего цикла или switch — break;
1147       Если (MaterialInterface)
1150         Объявляет — FThumbnailRenderingInfo* RenderInfo = GUnrealEd->GetThumbnailManager()->GetRenderingInfo(MaterialInterface);
1153         Если (RenderInfo != NULL && RenderInfo->Renderer != NULL)
1155           Объявляет — FParticleEmitterThumbnail& Thumbnail = CascadePtr.Pin()->GetEmitterToThumbnailMap().FindOrAdd(Emitter);
1157           Объявляет — float DPIScale = Canvas->GetDPIScale();
1158           Объявляет — int32 ScaledSize = FMath::RoundToInt(ThumbSize*DPIScale);
1161           Объявляет — FIntPoint ThumbnailSize(ScaledSize, ScaledSize);
1163           Объявляет — const bool bNeedsResize = !Thumbnail.Texture || Thumbnail.Texture->GetSurfaceWidth() != ScaledSize || Thumbnail.Texture->GetSurfaceHeight() != ScaledSize;
1165           Если (bNeedsResize)
1167             Если (!Thumbnail.Texture)
1169               Объявляет — static const FName CascadeEmitterThumbnailName(TEXT("CascadeEmitterThumbnail"));
1170               Записывает в Thumbnail.Texture значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UTextureRenderTarget2D::StaticClass(), CascadeEmitterThumbnailName))
1173             Вызывает Thumbnail.Texture->InitCustomFormat(ScaledSize, ScaledSize, EPixelFormat::PF_B8G8R8A8, true)
1178           Объявляет — const bool bNeedsRerender = true;
1180           Если (bNeedsRerender)
1182             Записывает в Thumbnail.Material значение MaterialInterface
1185             Объявляет — FTextureRenderTargetResource* ThumbnailRTResource = Thumbnail.Texture->GameThread_GetRenderTargetResource();
1186             Объявляет — FCanvas ThumbnailCanvas(ThumbnailRTResource, nullptr, GetWorld(), GetWorld()->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, ShouldDPIScaleSceneCanvas() ? GetDPIScale() : 1.0f);
1187             Вызывает RenderInfo->Renderer->Draw(MaterialInterface, 0, 0, ScaledSize, ScaledSize, ThumbnailRTResource, &ThumbnailCanvas, false)
1189             Вызывает ENQUEUE_RENDER_COMMAND(TransitionThumbnail_RT) ( [RenderTargetResource=ThumbnailRTResource](FRHICommandListImmediate& RHICmdList) { RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVMask)); } )
1198           Вызывает Canvas->DrawTile(ThumbPos.X - Origin2D.X, ThumbPos.Y - Origin2D.Y, ThumbSize, ThumbSize, 0.f, 0.f, 1.f, 1.f, FLinearColor::White, Thumbnail.Texture->GameThread_GetRenderTargetResource(), false)
1201       Иначе
1203         Вызывает Canvas->DrawTile(ThumbPos.X - Origin2D.X, ThumbPos.Y - Origin2D.Y, ThumbSize, ThumbSize, 0.f, 0.f, 1.f, 1.f, FLinearColor::Black)
1210 Вызывает Canvas->DrawTile(XPos, EmitterHeadHeight, EmitterWidth, ViewY - EmitterHeadHeight - Origin2D.Y, 0.f, 0.f, 1.f, 1.f, EmitterBackgroundColor)
1211 Если (Canvas->IsHitTesting())
1213   Вызывает Canvas->SetHitProxy(NULL)
1217 Объявляет — FTexture* EnabledIconTxtr = NULL;
1218 Если (LODLevel->bEnabled == true)
1220   Записывает в EnabledIconTxtr значение GetIconTexture(Icon_ModuleEnabled)
1222 Иначе
1224   Записывает в EnabledIconTxtr значение GetIconTexture(Icon_ModuleDisabled)
1226 Вызывает check(EnabledIconTxtr)
1227 Если (Canvas->IsHitTesting())
1229   Вызывает Canvas->SetHitProxy(new HCascadeEdEmitterEnableProxy(Emitter))
1231 Вызывает Canvas->DrawTile(XPos + 12, 26, 16, 16, 0.f, 0.f, 1.f, 1.f, FLinearColor::White, EnabledIconTxtr)
1232 Если (Canvas->IsHitTesting())
1234   Вызывает Canvas->SetHitProxy(NULL)
1238 Объявляет — FTexture* IconTxtr = NULL;
1239 Выбор ветви — switch (SpriteEmitter->EmitterRenderMode)
1241   Ветка ERM_Normal
1242     Записывает в IconTxtr значение GetIconTexture(Icon_RenderNormal)
1243     Выходит из ближайшего цикла или switch — break;
1244   Ветка ERM_Point
1245     Записывает в IconTxtr значение GetIconTexture(Icon_RenderPoint)
1246     Выходит из ближайшего цикла или switch — break;
1247   Ветка ERM_Cross
1248     Записывает в IconTxtr значение GetIconTexture(Icon_RenderCross)
1249     Выходит из ближайшего цикла или switch — break;
1250   Ветка ERM_LightsOnly
1251     Записывает в IconTxtr значение GetIconTexture(Icon_RenderLights)
1252     Выходит из ближайшего цикла или switch — break;
1253   Ветка ERM_None
1254     Записывает в IconTxtr значение GetIconTexture(Icon_RenderNone)
1255     Выходит из ближайшего цикла или switch — break;
1257 Вызывает check(IconTxtr)
1259 Если (Canvas->IsHitTesting())
1261   Вызывает Canvas->SetHitProxy(new HCascadeEdDrawModeButtonProxy(Emitter, SpriteEmitter->EmitterRenderMode))
1263 Вызывает Canvas->DrawTile(XPos + 32, 26, 16, 16, 0.f, 0.f, 1.f, 1.f, FLinearColor::White, IconTxtr)
1264 Если (Canvas->IsHitTesting())
1266   Вызывает Canvas->SetHitProxy(NULL)
1269 Объявляет — FTexture* SoloIconTxr = NULL;
1270 Если (SpriteEmitter->bIsSoloing)
1272   Записывает в SoloIconTxr значение GetIconTexture(Icon_SoloEnabled)
1274 Иначе
1276   Записывает в SoloIconTxr значение GetIconTexture(Icon_SoloDisabled)
1278 Вызывает check(SoloIconTxr)
1280 Если (Canvas->IsHitTesting())
1282   Вызывает Canvas->SetHitProxy(new HCascadeEdSoloButtonProxy(Emitter))
1284 Вызывает Canvas->DrawTile(XPos + 52, 26, 16, 16, 0.f, 0.f, 1.f, 1.f, FLinearColor::White, SoloIconTxr)
1285 Если (Canvas->IsHitTesting())
1287   Вызывает Canvas->SetHitProxy(NULL)
1290 Вызывает DrawColorButton(XPos, Emitter, NULL, Canvas->IsHitTesting(), Canvas)
```

<a id="sym-360989"></a>

## FCascadeEmitterCanvasClient::DrawHeaderBlock::__anon175bde1d0202

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1192 · function

```
FCascadeEmitterCanvasClient::DrawHeaderBlock::__anon175bde1d0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1192–1194

```
1191 Захват лямбды — [RenderTargetResource=ThumbnailRTResource]
1193 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVMask))
```

<a id="sym-360990"></a>

## FCascadeEmitterCanvasClient::DrawCollapsedHeaderBlock

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1293 · function

```
void FCascadeEmitterCanvasClient::DrawCollapsedHeaderBlock(int32 Index,int32 XPos,UParticleEmitter * Emitter,FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 1293–1325

```
1295 Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel(Emitter);
1296 Если (LODLevel == nullptr)
1298   Завершает вызов без значения
1301 Объявляет — int32 ViewY = InViewport->GetSizeXY().Y;
1302 Объявляет — FColor HeadColor = Emitter->EmitterEditorColor;
1304 Если (Canvas->IsHitTesting())
1306   Вызывает Canvas->SetHitProxy(new HCascadeEdEmitterProxy(Emitter))
1310 Если (LODLevel->bEnabled == true)
1312   Вызывает Canvas->DrawTile(XPos, 0, EmitterCollapsedWidth, EmitterHeadHeight, 0.f, 0.f, 1.f, 1.f, HeadColor)
1314 Иначе
1316   Вызывает Canvas->DrawTile(XPos, 0, EmitterCollapsedWidth, EmitterHeadHeight, 0.f, 0.f, 1.f, 1.f, HeadColor, TexModuleDisabledBackground->GetResource())
1320 Вызывает Canvas->DrawTile(XPos, EmitterHeadHeight, EmitterCollapsedWidth, ViewY - EmitterHeadHeight - Origin2D.Y, 0.f, 0.f, 1.f, 1.f, EmitterBackgroundColor)
1321 Если (Canvas->IsHitTesting())
1323   Вызывает Canvas->SetHitProxy(NULL)
```

<a id="sym-360991"></a>

## FCascadeEmitterCanvasClient::DrawTypeDataBlock

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1327 · function

```
void FCascadeEmitterCanvasClient::DrawTypeDataBlock(int32 XPos,UParticleEmitter * Emitter,FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 1327–1339

```
1329 Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel(Emitter);
1330 Если (LODLevel)
1332   Объявляет — UParticleModule* Module = LODLevel->TypeDataModule;
1333   Если (Module)
1335     Вызывает check(Module->IsA(UParticleModuleTypeDataBase::StaticClass()))
1336     Вызывает DrawModule(XPos, EmitterHeadHeight, Emitter, Module, InViewport, Canvas, false)
```

<a id="sym-360992"></a>

## FCascadeEmitterCanvasClient::DrawRequiredBlock

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1341 · function

```
void FCascadeEmitterCanvasClient::DrawRequiredBlock(int32 XPos,UParticleEmitter * Emitter,FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 1341–1349

```
1343 Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel(Emitter);
1344 Если (LODLevel)
1346   Вызывает check(LODLevel->RequiredModule)
1347   Вызывает DrawModule(XPos, EmitterHeadHeight + RequiredModuleOffset * ModuleHeight, Emitter, LODLevel->RequiredModule, InViewport, Canvas, false)
```

<a id="sym-360993"></a>

## FCascadeEmitterCanvasClient::DrawSpawnBlock

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1351 · function

```
void FCascadeEmitterCanvasClient::DrawSpawnBlock(int32 XPos,UParticleEmitter * Emitter,FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 1351–1363

```
1353 Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel(Emitter);
1354 Если (LODLevel)
1356   Объявляет — UParticleModule* Module = LODLevel->SpawnModule;
1357   Если (Module)
1359     Вызывает check(Module->IsA(UParticleModuleSpawn::StaticClass()))
1360     Вызывает DrawModule(XPos, EmitterHeadHeight + SpawnModuleOffset * ModuleHeight, Emitter, Module, InViewport, Canvas)
```

<a id="sym-360994"></a>

## FCascadeEmitterCanvasClient::DrawModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1365 · function

```
void FCascadeEmitterCanvasClient::DrawModule(int32 XPos,int32 YPos,UParticleEmitter * Emitter,UParticleModule * Module,FViewport * InViewport,FCanvas * Canvas,bool bDrawEnableButton)
```

AST · строки 1365–1421

```
1369 Если (Module->ModuleEditorColor == FColor(0,0,0,0))
1371   Записывает в Module->ModuleEditorColor значение FColor::MakeRandomColor()
1375 Объявляет — FColor ModuleBkgColor;
1376 Если (CascadePtr.Pin()->GetIsSoloing() && (Emitter->bIsSoloing == false))
1378   Записывает в ModuleBkgColor значение FColor(0,0,0,0)
1380 Иначе
1380   Если (Module == CascadePtr.Pin()->GetSelectedModule())
1382     Записывает в ModuleBkgColor значение ModuleColors[Module->GetModuleType()][Selection_Selected]
1384   Иначе
1386     Записывает в ModuleBkgColor значение ModuleColors[Module->GetModuleType()][Selection_Unselected]
1390 Вызывает Canvas->PushRelativeTransform(FTranslationMatrix(FVector(XPos,YPos,0)))
1392 Объявляет — bool bCanvasHitTesting = Canvas->IsHitTesting();
1394 Вызывает DrawModule(Canvas, Module, ModuleBkgColor, Emitter)
1395 Если (CascadePtr.Pin()->GetIsModuleShared(Module) || (CascadePtr.Pin()->GetCurveEditor().IsValid() && Module->IsDisplayedInCurveEd(CascadePtr.Pin()->GetCurveEditor()->GetEdSetup())))
1397   Вызывает DrawColorButton(XPos, Emitter, Module, bCanvasHitTesting, Canvas)
1401 Если (Module->ModuleHasCurves())
1403   Вызывает DrawCurveButton(Emitter, Module, bCanvasHitTesting, Canvas)
1407 Если (CascadePtr.Pin()->GetEditorOptions()->bUseSlimCascadeDraw == false)
1409   Если (Module->bSupported3DDrawMode)
1411     Вызывает Draw3DDrawButton(Emitter, Module, bCanvasHitTesting, Canvas)
1415 Если (bDrawEnableButton == true)
1417   Вызывает DrawEnableButton(Emitter, Module, bCanvasHitTesting, Canvas)
1420 Вызывает Canvas->PopTransform()
```

<a id="sym-360995"></a>

## FCascadeEmitterCanvasClient::DrawModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1423 · function

```
void FCascadeEmitterCanvasClient::DrawModule(FCanvas * Canvas,UParticleModule * Module,FColor ModuleBkgColor,UParticleEmitter * Emitter)
```

AST · строки 1423–1504

```
1425 Если (Canvas->IsHitTesting())
1427   Вызывает Canvas->SetHitProxy(new HCascadeEdModuleProxy(Emitter, Module))
1430 Вызывает Canvas->DrawTile(-1, -1, EmitterWidth+1, ModuleHeight+2, 0.f, 0.f, 0.f, 0.f, FLinearColor::Black)
1432 Если (Canvas->IsHitTesting())
1434   Вызывает Canvas->SetHitProxy(NULL)
1435   Завершает вызов без значения
1438 Объявляет — int32 CurrLODSetting = CascadePtr.Pin()->GetCurrentlySelectedLODLevelIndex();
1439 Объявляет — UParticleLODLevel* LODLevel = CascadePtr.Pin()->GetCurrentlySelectedLODLevel(Emitter);
1441 Объявляет — bool bIsModuleValid = true;
1443 Если (LODLevel)
1446   Если (Module != LODLevel->SpawnModule && Module != LODLevel->RequiredModule)
1449     Объявляет — UCascadeConfiguration* EditorConfig = CascadePtr.Pin()->GetEditorConfiguration();
1450     Объявляет — FName TypeDataName = NAME_None;
1451     Если (LODLevel->TypeDataModule)
1453       Записывает в TypeDataName значение LODLevel->TypeDataModule->GetClass()->GetFName()
1455     Записывает в bIsModuleValid значение EditorConfig->IsModuleTypeValid(TypeDataName, Module->GetClass()->GetFName())
1457   Если (bIsModuleValid)
1459     Объявляет — FString ErrorString;
1460     Записывает в bIsModuleValid значение Module->IsValidForLODLevel(LODLevel,ErrorString)
1461     Если (!ErrorString.IsEmpty())
1463       Операция — new(ModuleErrorStrings) FString(FString::Printf(TEXT("%s: %s"), *Emitter->EmitterName.GetPlainNameString(), *ErrorString))
1466   Иначе
1468     Операция — NumRejectedModulesDrawn++
1474 Если (bIsModuleValid && LODLevel && LODLevel->IsModuleEditable(Module))
1476   Вызывает Canvas->DrawTile(0, 0, EmitterWidth-1, ModuleHeight, 0.f, 0.f, 1.f, 1.f, ModuleBkgColor)
1478 Иначе
1480   Объявляет — FColor BkgColor = ModuleBkgColor;
1481   Объявляет — FTexture* BkgTexture = TexModuleDisabledBackground->GetResource();
1482   Если (!bIsModuleValid)
1484     Записывает в BkgColor.R значение 255
1485     Записывает в BkgTexture значение GetIconTexture(Icon_ModuleDisabled)
1487   Вызывает Canvas->DrawTile(0, 0, EmitterWidth-1, ModuleHeight, 0.f, 0.f, 1.f, 1.f, BkgColor, BkgTexture)
1490 Объявляет — int32 XL, YL;
1491 Объявляет — FString ModuleName = Module->GetClass()->GetDescription();
1494 Если (CascadePtr.Pin()->GetIsModuleShared(Module))
1495   Записывает в ModuleName значение ModuleName + FString(TEXT("+"))
1497 Вызывает StringSize(GEngine->GetSmallFont(), XL, YL, *(ModuleName))
1498 Объявляет — int32 StartY = 3;
1499 Если (CascadePtr.Pin()->GetEditorOptions()->bCenterCascadeModuleText == true)
1501   Записывает в StartY значение FMath::Max<int32>((ModuleHeight - YL) / 2, 3)
1503 Вызывает Canvas->DrawShadowedString(10, StartY, *(ModuleName), GEngine->GetSmallFont(), FLinearColor::White)
```

<a id="sym-360996"></a>

## FCascadeEmitterCanvasClient::DrawDraggedModule

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1506 · function

```
void FCascadeEmitterCanvasClient::DrawDraggedModule(UParticleModule * Module,FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 1506–1537

```
1508 Объявляет — FIntPoint MousePos = FIntPoint(InViewport->GetMouseX(), InViewport->GetMouseY());
1511 Объявляет — UParticleEmitter* TargetEmitter = NULL;
1512 Объявляет — int32 TargetIndex = INDEX_NONE;
1513 Вызывает FindDesiredModulePosition(MousePos, TargetEmitter, TargetIndex)
1516 Объявляет — FVector Translate = FVector(MousePos.X +MouseHoldOffset.X, MousePos.Y+ MouseHoldOffset.Y, 0)/GetDPIScale();
1518 Если (!Module->IsA(UParticleModuleTypeDataBase::StaticClass()))
1520   Если (Module->GetModuleType() == EPMT_Required)
1522     Обновляет Translate.Y операцией += с RequiredModuleOffset * ModuleHeight
1524   Иначе
1524     Если (Module->GetModuleType() == EPMT_Spawn)
1526       Обновляет Translate.Y операцией += с SpawnModuleOffset * ModuleHeight
1528     Иначе
1530       Обновляет Translate.Y операцией += с ModulesOffset * ModuleHeight
1534 Вызывает Canvas->PushRelativeTransform(FTranslationMatrix(Translate))
1535 Вызывает DrawModule(Canvas, DraggedModule, EmitterSelectedColor, TargetEmitter)
1536 Вызывает Canvas->PopTransform()
```

<a id="sym-360997"></a>

## FCascadeEmitterCanvasClient::DrawCurveButton

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1539 · function

```
void FCascadeEmitterCanvasClient::DrawCurveButton(UParticleEmitter * Emitter,UParticleModule * Module,bool bHitTesting,FCanvas * Canvas)
```

AST · строки 1539–1554

```
1541 Если (bHitTesting)
1543   Вызывает Canvas->SetHitProxy(new HCascadeEdGraphButton(Emitter, Module))
1546 Объявляет — int32 YPosition = 2;
1547 Если (CascadePtr.Pin()->GetEditorOptions()->bCenterCascadeModuleText == true)
1549   Записывает в YPosition значение FMath::Max<int32>((ModuleHeight - 16) / 2, 2)
1551 Вызывает Canvas->DrawTile(EmitterWidth - 20, YPosition, 16, 16, 0.f, 0.f, 1.f, 1.f, FLinearColor::White, GetIconTexture(Icon_CurveEdit))
1552 Если (bHitTesting)
1553   Вызывает Canvas->SetHitProxy(NULL)
```

<a id="sym-360998"></a>

## FCascadeEmitterCanvasClient::DrawColorButton

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1556 · function

```
void FCascadeEmitterCanvasClient::DrawColorButton(int32 XPos,UParticleEmitter * Emitter,UParticleModule * Module,bool bHitTesting,FCanvas * Canvas)
```

AST · строки 1556–1570

```
1558 Если (bHitTesting)
1559   Вызывает Canvas->SetHitProxy(new HCascadeEdColorButtonProxy(Emitter, Module))
1560 Если (Module)
1562   Вызывает Canvas->DrawTile(0, 0, 5, ModuleHeight, 0.f, 0.f, 1.f, 1.f, Module->ModuleEditorColor)
1564 Иначе
1566   Вызывает Canvas->DrawTile(XPos, 0, 5, EmitterHeadHeight, 0.f, 0.f, 1.f, 1.f, Emitter->EmitterEditorColor)
1568 Если (bHitTesting)
1569   Вызывает Canvas->SetHitProxy(NULL)
```

<a id="sym-360999"></a>

## FCascadeEmitterCanvasClient::Draw3DDrawButton

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1572 · function

```
void FCascadeEmitterCanvasClient::Draw3DDrawButton(UParticleEmitter * Emitter,UParticleModule * Module,bool bHitTesting,FCanvas * Canvas)
```

AST · строки 1572–1598

```
1574 Если (bHitTesting)
1575   Вызывает Canvas->SetHitProxy(new HCascadeEd3DDrawModeButtonProxy(Emitter, Module))
1576 Если (Module->b3DDrawMode)
1578   Вызывает Canvas->DrawTile(EmitterWidth - 40, 21, 16, 16, 0.f, 0.f, 1.f, 1.f, FLinearColor::White, GetIconTexture(Icon_3DDrawEnabled))
1580 Иначе
1582   Вызывает Canvas->DrawTile(EmitterWidth - 40, 21, 16, 16, 0.f, 0.f, 1.f, 1.f, FLinearColor::White, GetIconTexture(Icon_3DDrawDisabled))
1584 Если (bHitTesting)
1585   Вызывает Canvas->SetHitProxy(NULL)
1587 Ветка препроцессора — #if defined(_CASCADE_ALLOW_3DDRAWOPTIONS_)
1588   Если (Module->b3DDrawMode)
1590     Если (bHitTesting)
1591       Вызывает Canvas->SetHitProxy(new HCascadeEd3DDrawModeOptionsButtonProxy(Emitter, Module))
1592     Вызывает Canvas->DrawTile(10 + 20, 20 + 10, 8, 8, 0.f, 0.f, 1.f, 1.f, FLinearColor::Black)
1593     Вызывает Canvas->DrawTile(11 + 20, 21 + 10, 6, 6, 0.f, 0.f, 1.f, 1.f, FColor(100,200,100))
1594     Если (bHitTesting)
1595       Вызывает Canvas->SetHitProxy(NULL)
```

<a id="sym-361000"></a>

## FCascadeEmitterCanvasClient::DrawEnableButton

Plugins/FX/Cascade/Source/Cascade/Private/CascadeEmitterCanvasClient.cpp, строка 1600 · function

```
void FCascadeEmitterCanvasClient::DrawEnableButton(UParticleEmitter * Emitter,UParticleModule * Module,bool bHitTesting,FCanvas * Canvas)
```

AST · строки 1600–1639

```
1602 Если (bHitTesting)
1604   Вызывает Canvas->SetHitProxy(new HCascadeEdEnableButtonProxy(Emitter, Module))
1607 Если (CascadePtr.Pin()->GetEditorOptions()->bUseSlimCascadeDraw == false)
1609   Если (Module->bEnabled)
1611     Вызывает Canvas->DrawTile(EmitterWidth - 20, 21, 16, 16, 0.f, 0.f, 1.f, 1.f, FLinearColor::White, GetIconTexture(Icon_ModuleEnabled))
1613   Иначе
1615     Вызывает Canvas->DrawTile(EmitterWidth - 20, 21, 16, 16, 0.f, 0.f, 1.f, 1.f, FLinearColor::White, GetIconTexture(Icon_ModuleDisabled))
1618 Иначе
1620   Объявляет — int32 YPosition = 2;
1621   Если (CascadePtr.Pin()->GetEditorOptions()->bCenterCascadeModuleText == true)
1623     Записывает в YPosition значение FMath::Max<int32>((ModuleHeight - 16) / 2, 2)
1625   Если (Module->bEnabled)
1627     Вызывает Canvas->DrawTile(EmitterWidth - 40, YPosition, 16, 16, 0.f, 0.f, 1.f, 1.f, FLinearColor::White, GetIconTexture(Icon_ModuleEnabled))
1629   Иначе
1631     Вызывает Canvas->DrawTile(EmitterWidth - 40, YPosition, 16, 16, 0.f, 0.f, 1.f, 1.f, FLinearColor::White, GetIconTexture(Icon_ModuleDisabled))
1635 Если (bHitTesting)
1637   Вызывает Canvas->SetHitProxy(NULL)
```

