# Записи 1147001–1148000

[По модулям](README.md) · [Предыдущий том](symbols-1147.md) · [Следующий том](symbols-1149.md)

<a id="sym-1147001"></a>

## FWorkspaceMenuStructure::GetAutomationToolsCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 113 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetAutomationToolsCategory() const
```

Возвращает результат AutomationToolsCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает AutomationToolsCategory.ToSharedRef()
```

<a id="sym-1147002"></a>

## FWorkspaceMenuStructure::GetEditOptions

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 118 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetEditOptions() const
```

Возвращает результат EditOptions.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает EditOptions.ToSharedRef()
```

<a id="sym-1147003"></a>

## FWorkspaceMenuStructure::ResetLevelEditorCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 123 · function

```
void FWorkspaceMenuStructure::ResetLevelEditorCategory()
```

AST · строки 123–157

```
125 Вызывает LevelEditorCategory->ClearItems()
126 Записывает в LevelEditorViewportsCategory значение LevelEditorCategory->AddGroup("Viewports", LOCTEXT("WorkspaceMenu_LevelEditorViewportCategory", "Viewports"), LOCTEXT("WorkspaceMenu_LevelEditorViewportCategoryTooltip", "Open a Viewport tab."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Tabs.Viewports"), true)
130 Записывает в LevelEditorDetailsCategory значение LevelEditorCategory->AddGroup("Details", LOCTEXT("WorkspaceMenu_LevelEditorDetailCategory", "Details"), LOCTEXT("WorkspaceMenu_LevelEditorDetailCategoryTooltip", "Open a Details tab."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Tabs.Details"), true)
134 Записывает в LevelEditorCinematicsCategory значение LevelEditorCategory->AddGroup("Cinematics", LOCTEXT("WorkspaceMenu_LevelEditorCinematicsCategory", "Cinematics"), LOCTEXT("WorkspaceMenu_LevelEditorCinematicsCategoryTooltip", "Open a Cinematics tab."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Tabs.Cinematics"), true)
138 Записывает в LevelEditorMediaCategory значение LevelEditorCategory->AddGroup("Media", LOCTEXT("WorkspaceMenu_LevelEditorMediaCategory", "Media"), LOCTEXT("WorkspaceMenu_LevelEditorMediaCategoryTooltip", "Open a Media tab."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Tabs.Media"), true)
142 Записывает в LevelEditorVirtualProductionCategory значение LevelEditorCategory->AddGroup("VirtualProduction", LOCTEXT("WorkspaceMenu_LevelEditorVirtualProductionCategory", "Virtual Production"), LOCTEXT("WorkspaceMenu_LevelEditorVirtualProductionCategoryTooltip", "Open a Virtual Production tab."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Tabs.VirtualProduction"), true)
146 Записывает в LevelEditorModesCategory значение LevelEditorCategory->AddGroup("EditorModes", LOCTEXT("WorkspaceMenu_LevelEditorToolsCategory", "Editor Modes"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Tabs.EditorModes"), true)
149 Записывает в LevelEditorWorldPartitionCategory значение LevelEditorCategory->AddGroup("WorldPartition", LOCTEXT("WorkspaceMenu_LevelEditorWorldPartitionCategory", "World Partition"), LOCTEXT("WorkspaceMenu_LevelEditorWorldPartitionCategoryTooltip", "Open a World Partition tab."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Tabs.WorldPartition"), true)
153 Записывает в LevelEditorOutlinerCategory значение LevelEditorCategory->AddGroup("Outliner", LOCTEXT("WorkspaceMenu_LevelEditorOutlinerCategory", "Outliner"), LOCTEXT("WorkspaceMenu_LevelEditorOutlinerCategoryTooltip", "Open an Outliner tab."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"), true)
```

<a id="sym-1147004"></a>

## FWorkspaceMenuStructure::ResetToolsCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 159 · function

```
void FWorkspaceMenuStructure::ResetToolsCategory()
```

AST · строки 159–183

```
162 Вызывает DeveloperToolsCategory->ClearItems()
163 Записывает в DeveloperToolsSubMenuDebugCategory значение DeveloperToolsCategory->AddGroup("Debug", LOCTEXT("WorkspaceMenu_DeveloperToolsDebugCategory", "Debug"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Tabs.Debug"), true)
167 Записывает в DeveloperToolsDebugCategory значение DeveloperToolsSubMenuDebugCategory->AddGroup( "Debug", LOCTEXT("WorkspaceMenu_DeveloperToolsDebugCategory", "Debug"), FSlateIcon(), true)
169 Записывает в AutomationToolsCategory значение DeveloperToolsSubMenuDebugCategory->AddGroup( "Testing", LOCTEXT("WorkspaceMenu_AutomationToolsCategory", "Testing"), FSlateIcon(), true)
172 Записывает в DeveloperToolsProfilingCategory значение DeveloperToolsCategory->AddGroup("Profile", LOCTEXT("WorkspaceMenu_DeveloperToolsProfilingCategory", "Profile"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Profile"), true)
175 Записывает в DeveloperToolsAuditCategory значение DeveloperToolsCategory->AddGroup("Audit", LOCTEXT("WorkspaceMenu_DeveloperToolsAuditCategory", "Audit"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Audit"), true)
178 Записывает в DeveloperToolsPlatformsCategory значение DeveloperToolsCategory->AddGroup("Platforms", LOCTEXT("WorkspaceMenu_DeveloperToolsPlatforms:WCategory", "Platforms"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Platforms"), true)
181 Записывает в DeveloperToolsMiscCategory значение DeveloperToolsCategory->AddGroup("Miscellaneous", LOCTEXT("WorkspaceMenu_DeveloperToolsMiscCategory", "Miscellaneous"), FSlateIcon(), true)
```

<a id="sym-1147005"></a>

## FWorkspaceMenuStructure::FWorkspaceMenuStructure

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 186 · function

```
FWorkspaceMenuStructure::FWorkspaceMenuStructure()
```

AST · строки 186–201

```
187 Инициализирует — : MenuRoot(FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenu_Root", "Menu Root"))) , ToolsMenuRoot(FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceToolsMenu_Root", "Tools Menu Root"))) , LevelEditorCategory(MenuRoot->AddGroup( "LevelEditor", LOCTEXT("WorkspaceMenu_LevelEditorCategory", "Level Editor"), FSlateIcon(), true)) , ToolsCategory( ToolsMenuRoot->AddGroup("Tools", LOCTEXT("WorkspaceMenu_ToolsCategory", "Tools"), FSlateIcon(), true)) , DeveloperToolsCategory(ToolsMenuRoot->AddGroup( "Instrumentation", LOCTEXT("WorkspaceMenu_DeveloperToolsCategory", "Instrumentation"), FSlateIcon())) , DeveloperToolsLogCategory( MenuRoot->AddGroup("Log", LOCTEXT("WorkspaceMenu_DeveloperToolsLogCategory", "Log"), FSlateIcon(), true)) , EditOptions(FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceEdit_Options", "Edit Options")))
199 Вызывает ResetLevelEditorCategory()
200 Вызывает ResetToolsCategory()
```

<a id="sym-1147006"></a>

## FWorkspaceMenuStructure::~FWorkspaceMenuStructure

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 203 · function

```
FWorkspaceMenuStructure::~FWorkspaceMenuStructure()
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1147007"></a>

## FWorkspaceMenuStructureModule::StartupModule

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 234 · function

```
void FWorkspaceMenuStructureModule::StartupModule()
```

AST · строки 234–242

```
236 Ветка препроцессора — #if WITH_EDITOR
238   Вызывает FModuleManager::LoadModuleChecked<IEditorStyleModule>("EditorStyle")
241 Записывает в WorkspaceMenuStructure значение MakeShareable(new FWorkspaceMenuStructure)
```

<a id="sym-1147008"></a>

## FWorkspaceMenuStructureModule::ShutdownModule

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 244 · function

```
void FWorkspaceMenuStructureModule::ShutdownModule()
```

Передаёт управление WorkspaceMenuStructure.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает WorkspaceMenuStructure.Reset()
```

<a id="sym-1147009"></a>

## FWorkspaceMenuStructureModule::GetWorkspaceMenuStructure

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 249 · function

```
const IWorkspaceMenuStructure & FWorkspaceMenuStructureModule::GetWorkspaceMenuStructure() const
```

Границы Ctags · строки 249–253

```
251 Вызывает check(WorkspaceMenuStructure.IsValid())
252 Возвращает *WorkspaceMenuStructure
```

<a id="sym-1147010"></a>

## FWorkspaceMenuStructureModule::ResetLevelEditorCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 255 · function

```
void FWorkspaceMenuStructureModule::ResetLevelEditorCategory()
```

AST · строки 255–259

```
257 Вызывает check(WorkspaceMenuStructure.IsValid())
258 Вызывает WorkspaceMenuStructure->ResetLevelEditorCategory()
```

<a id="sym-1147011"></a>

## FWorkspaceMenuStructureModule::ResetToolsCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 261 · function

```
void FWorkspaceMenuStructureModule::ResetToolsCategory()
```

AST · строки 261–265

```
263 Вызывает check(WorkspaceMenuStructure.IsValid())
264 Вызывает WorkspaceMenuStructure->ResetToolsCategory()
```

<a id="sym-1147012"></a>

## IWorkspaceMenuStructure::GetStructureRoot

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 32 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetStructureRoot() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147013"></a>

## IWorkspaceMenuStructure::GetToolsStructureRoot

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 35 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetToolsStructureRoot() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147014"></a>

## IWorkspaceMenuStructure::GetLevelEditorCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 38 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetLevelEditorCategory() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147015"></a>

## IWorkspaceMenuStructure::GetLevelEditorViewportsCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 41 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetLevelEditorViewportsCategory() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147016"></a>

## IWorkspaceMenuStructure::GetLevelEditorDetailsCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 44 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetLevelEditorDetailsCategory() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147017"></a>

## IWorkspaceMenuStructure::GetLevelEditorCinematicsCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 47 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetLevelEditorCinematicsCategory() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147018"></a>

## IWorkspaceMenuStructure::GetLevelEditorMediaCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 50 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetLevelEditorMediaCategory() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147019"></a>

## IWorkspaceMenuStructure::GetLevelEditorVirtualProductionCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 53 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetLevelEditorVirtualProductionCategory() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147020"></a>

## IWorkspaceMenuStructure::GetLevelEditorWorldPartitionCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 56 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetLevelEditorWorldPartitionCategory() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147021"></a>

## IWorkspaceMenuStructure::GetLevelEditorOutlinerCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 59 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetLevelEditorOutlinerCategory() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147022"></a>

## IWorkspaceMenuStructure::GetLevelEditorModesCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 62 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetLevelEditorModesCategory() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147023"></a>

## IWorkspaceMenuStructure::GetToolsCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 65 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetToolsCategory() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147024"></a>

## IWorkspaceMenuStructure::GetDeveloperToolsDebugCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 68 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetDeveloperToolsDebugCategory() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147025"></a>

## IWorkspaceMenuStructure::GetDeveloperToolsLogCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 71 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetDeveloperToolsLogCategory() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147026"></a>

## IWorkspaceMenuStructure::GetDeveloperToolsProfilingCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 74 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetDeveloperToolsProfilingCategory() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147027"></a>

## IWorkspaceMenuStructure::GetDeveloperToolsAuditCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 77 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetDeveloperToolsAuditCategory() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147028"></a>

## IWorkspaceMenuStructure::GetDeveloperToolsPlatformsCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 80 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetDeveloperToolsPlatformsCategory() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147029"></a>

## IWorkspaceMenuStructure::GetDeveloperToolsMiscCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 83 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetDeveloperToolsMiscCategory() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147030"></a>

## IWorkspaceMenuStructure::GetAutomationToolsCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 86 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetAutomationToolsCategory() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147031"></a>

## IWorkspaceMenuStructure::GetEditOptions

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructure.h, строка 89 · prototype

```
TSharedRef<FWorkspaceItem> IWorkspaceMenuStructure::GetEditOptions() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147032"></a>

## FWorkspaceMenuStructureModule::~FWorkspaceMenuStructureModule

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructureModule.h, строка 22 · prototype

```
FWorkspaceMenuStructureModule::~FWorkspaceMenuStructureModule()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1147033"></a>

## FWorkspaceMenuStructureModule::StartupModule

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructureModule.h, строка 24 · prototype

```
void FWorkspaceMenuStructureModule::StartupModule()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147007)

<a id="sym-1147034"></a>

## FWorkspaceMenuStructureModule::ShutdownModule

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructureModule.h, строка 26 · prototype

```
void FWorkspaceMenuStructureModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147008)

<a id="sym-1147035"></a>

## FWorkspaceMenuStructureModule::GetWorkspaceMenuStructure

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructureModule.h, строка 29 · prototype

```
const IWorkspaceMenuStructure & FWorkspaceMenuStructureModule::GetWorkspaceMenuStructure() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147009)

Комментарий исходника

```
@return The menu structure that is populated by tab spawners
```

<a id="sym-1147036"></a>

## FWorkspaceMenuStructureModule::ResetLevelEditorCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructureModule.h, строка 32 · prototype

```
void FWorkspaceMenuStructureModule::ResetLevelEditorCategory()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147010)

Комментарий исходника

```
Reset the "Level Editor" category to its default state
```

<a id="sym-1147037"></a>

## FWorkspaceMenuStructureModule::ResetToolsCategory

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructureModule.h, строка 35 · prototype

```
void FWorkspaceMenuStructureModule::ResetToolsCategory()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147011)

Комментарий исходника

```
Reset the "Tools" category to its default state
```

<a id="sym-1147038"></a>

## WorkspaceMenu::GetModule

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructureModule.h, строка 44 · function

```
FWorkspaceMenuStructureModule & WorkspaceMenu::GetModule()
```

Границы Ctags · строки 44–47

```
46 Возвращает FModuleManager::LoadModuleChecked<FWorkspaceMenuStructureModule>("WorkspaceMenuStructure")
```

<a id="sym-1147039"></a>

## WorkspaceMenu::GetMenuStructure

Source/Editor/WorkspaceMenuStructure/Public/WorkspaceMenuStructureModule.h, строка 49 · function

```
const IWorkspaceMenuStructure & WorkspaceMenu::GetMenuStructure()
```

Границы Ctags · строки 49–52

```
51 Возвращает GetModule().GetWorkspaceMenuStructure()
```

<a id="sym-1147040"></a>

## UAssetDefinition_WorldBookmark::ActivateAssets

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.cpp, строка 15 · function

```
EAssetCommandResult UAssetDefinition_WorldBookmark::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

AST · строки 15–19

```
17 Записывает в bOpenFromContentBrowser значение true
18 Возвращает Super::ActivateAssets(ActivateArgs)
```

<a id="sym-1147041"></a>

## UAssetDefinition_WorldBookmark::OpenAssets

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.cpp, строка 21 · function

```
EAssetCommandResult UAssetDefinition_WorldBookmark::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 21–44

```
23 Объявляет — const TArray<UWorldBookmark*> WorldBookmarks = OpenArgs.LoadObjects<UWorldBookmark>();
24 Вызывает check(WorldBookmarks.Num() > 0)
26 Объявляет — bool bEditAsset = bOpenFromContentBrowser;
27 Записывает в bOpenFromContentBrowser значение false
29 Если (bEditAsset)
31   Перебор — for (UWorldBookmark* WorldBookmark : WorldBookmarks)
33     Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, WorldBookmark)
36 Иначе
38   Объявляет — UWorldBookmark* WorldBookmark = WorldBookmarks[0];
39   Вызывает check(WorldBookmark != nullptr)
40   Вызывает WorldBookmark->Load()
43 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1147042"></a>

## MenuExtension_Bookmark::GetBookmarkFromContext

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.cpp, строка 52 · function

```
UWorldBookmark * MenuExtension_Bookmark::GetBookmarkFromContext(const FToolMenuContext & InContext)
```

AST · строки 52–62

```
54 Если (UContentBrowserAssetContextMenuContext::GetNumAssetsSelected(InContext) != 1)
56   Возвращает nullptr
59 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
60 Объявляет — const TArray<UWorldBookmark*> WorldBookmarks = Context->LoadSelectedObjects<UWorldBookmark>();
61 Возвращает WorldBookmarks.Num() == 1 ? WorldBookmarks[0] : nullptr
```

<a id="sym-1147043"></a>

## MenuExtension_Bookmark::CanExecuteGoToWorldBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.cpp, строка 64 · function

```
bool MenuExtension_Bookmark::CanExecuteGoToWorldBookmark(const FToolMenuContext & InContext)
```

AST · строки 64–68

```
66 Объявляет — UWorldBookmark* WorldBookmark = GetBookmarkFromContext(InContext);
67 Возвращает WorldBookmark && WorldBookmark->CanLoad()
```

<a id="sym-1147044"></a>

## MenuExtension_Bookmark::CanExecuteUpdateWorldBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.cpp, строка 70 · function

```
bool MenuExtension_Bookmark::CanExecuteUpdateWorldBookmark(const FToolMenuContext & InContext)
```

AST · строки 70–74

```
72 Объявляет — UWorldBookmark* WorldBookmark = GetBookmarkFromContext(InContext);
73 Возвращает WorldBookmark && WorldBookmark->CanUpdate()
```

<a id="sym-1147045"></a>

## MenuExtension_Bookmark::ExecuteGoToWorldBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.cpp, строка 76 · function

```
void MenuExtension_Bookmark::ExecuteGoToWorldBookmark(const FToolMenuContext & InContext)
```

AST · строки 76–82

```
78 Если (UWorldBookmark* WorldBookmark = GetBookmarkFromContext(InContext))
80   Вызывает WorldBookmark->Load()
```

<a id="sym-1147046"></a>

## MenuExtension_Bookmark::ExecuteUpdateWorldBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.cpp, строка 84 · function

```
void MenuExtension_Bookmark::ExecuteUpdateWorldBookmark(const FToolMenuContext & InContext)
```

AST · строки 84–90

```
86 Если (UWorldBookmark* WorldBookmark = GetBookmarkFromContext(InContext))
88   Вызывает WorldBookmark->Update()
```

<a id="sym-1147047"></a>

## MenuExtension_Bookmark::__anone092bc560102

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.cpp, строка 93 · function

```
MenuExtension_Bookmark::__anone092bc560102
```

Лямбда AST · строки 93–118

```
92 Захват лямбды — []
94 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UWorldBookmark::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { auto AddMenuEntry = [&InSection](TSharedPtr<FUICommandInfo> InCommandInfo, FToolUIAction InUIAction) { InSection.AddMenuEntry(InCommandInfo->GetCommandName(), InCommandInfo->GetLabel(), InCommandInfo->GetDescription(), InCommandInfo->GetIcon(), InUIAction); }; FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteGoToWorldBookmark); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteGoToWorldBookmark); AddMenuEntry(FWorldBookmarkCommands::Get().LoadBookmark, UIAction); UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteUpdateWorldBookmark); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteUpdateWorldBookmark); AddMenuEntry(FWorldBookmarkCommands::Get().UpdateBookmark, UIAction); })); }))
```

<a id="sym-1147048"></a>

## MenuExtension_Bookmark::__anone092bc560102::__anone092bc560202

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.cpp, строка 95 · function

```
MenuExtension_Bookmark::__anone092bc560102::__anone092bc560202()
```

Лямбда AST · строки 95–117

```
94 Захват лямбды — []
96 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
97 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UWorldBookmark::StaticClass());
99 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
100 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { auto AddMenuEntry = [&InSection](TSharedPtr<FUICommandInfo> InCommandInfo, FToolUIAction InUIAction) { InSection.AddMenuEntry(InCommandInfo->GetCommandName(), InCommandInfo->GetLabel(), InCommandInfo->GetDescription(), InCommandInfo->GetIcon(), InUIAction); }; FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteGoToWorldBookmark); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteGoToWorldBookmark); AddMenuEntry(FWorldBookmarkCommands::Get().LoadBookmark, UIAction); UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteUpdateWorldBookmark); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteUpdateWorldBookmark); AddMenuEntry(FWorldBookmarkCommands::Get().UpdateBookmark, UIAction); }))
```

<a id="sym-1147049"></a>

## MenuExtension_Bookmark::__anone092bc560102::__anone092bc560202::__anone092bc560302

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.cpp, строка 101 · function

```
MenuExtension_Bookmark::__anone092bc560102::__anone092bc560202::__anone092bc560302(FToolMenuSection& InSection)
```

Лямбда AST · строки 101–116

```
100 Захват лямбды — []
102 Объявляет — auto AddMenuEntry = [&InSection](TSharedPtr<FUICommandInfo> InCommandInfo, FToolUIAction InUIAction) { InSection.AddMenuEntry(InCommandInfo->GetCommandName(), InCommandInfo->GetLabel(), InCommandInfo->GetDescription(), InCommandInfo->GetIcon(), InUIAction); };
107 Объявляет — FToolUIAction UIAction;
109 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteGoToWorldBookmark)
110 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExecuteGoToWorldBookmark)
111 Вызывает AddMenuEntry(FWorldBookmarkCommands::Get().LoadBookmark, UIAction)
113 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteUpdateWorldBookmark)
114 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExecuteUpdateWorldBookmark)
115 Вызывает AddMenuEntry(FWorldBookmarkCommands::Get().UpdateBookmark, UIAction)
```

<a id="sym-1147050"></a>

## MenuExtension_Bookmark::__anone092bc560102::__anone092bc560202::__anone092bc560302::__anone092bc560402

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.cpp, строка 103 · function

```
MenuExtension_Bookmark::__anone092bc560102::__anone092bc560202::__anone092bc560302::__anone092bc560402(TSharedPtr<FUICommandInfo> InCommandInfo, FToolUIAction InUIAction)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [&InSection]
104 Вызывает InSection.AddMenuEntry(InCommandInfo->GetCommandName(), InCommandInfo->GetLabel(), InCommandInfo->GetDescription(), InCommandInfo->GetIcon(), InUIAction)
```

<a id="sym-1147051"></a>

## UAssetDefinition_WorldBookmark::GetAssetDisplayName

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.h, строка 18 · function

```
FText UAssetDefinition_WorldBookmark::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_WorldBookmark", "Bookmark". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_WorldBookmark", "Bookmark")
```

<a id="sym-1147052"></a>

## UAssetDefinition_WorldBookmark::GetAssetColor

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.h, строка 19 · function

```
FLinearColor UAssetDefinition_WorldBookmark::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(255, 0, 0))
```

<a id="sym-1147053"></a>

## UAssetDefinition_WorldBookmark::GetAssetClass

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_WorldBookmark::GetAssetClass() const
```

Возвращает результат UWorldBookmark::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UWorldBookmark::StaticClass()
```

<a id="sym-1147054"></a>

## UAssetDefinition_WorldBookmark::CanLocalize

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.h, строка 21 · function

```
FAssetSupportResponse UAssetDefinition_WorldBookmark::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-1147055"></a>

## UAssetDefinition_WorldBookmark::GetAssetCategories

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.h, строка 23 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_WorldBookmark::GetAssetCategories() const
```

AST · строки 23–27

```
25 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::World, NSLOCTEXT("AssetDefinition", "WorldBookmark_SubMenu", "World"), ECategoryMenuType::Section) };
26 Возвращает Categories
```

<a id="sym-1147056"></a>

## UAssetDefinition_WorldBookmark::ShouldFindEditorForAsset

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.h, строка 29 · function

```
bool UAssetDefinition_WorldBookmark::ShouldFindEditorForAsset() const
```

AST · строки 29–29

```
29 Возвращает bOpenFromContentBrowser
```

<a id="sym-1147057"></a>

## UAssetDefinition_WorldBookmark::ActivateAssets

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.h, строка 30 · prototype

```
EAssetCommandResult UAssetDefinition_WorldBookmark::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147040)

<a id="sym-1147058"></a>

## UAssetDefinition_WorldBookmark::OpenAssets

Source/Editor/WorldBookmark/Private/WorldBookmark/AssetDefinition_WorldBookmark.h, строка 31 · prototype

```
EAssetCommandResult UAssetDefinition_WorldBookmark::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147041)

<a id="sym-1147059"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::Construct

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.cpp, строка 23 · function

```
void UE::WorldBookmark::Browser::FWorldBookmarkTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,FWorldBookmarkTreeItemRef InItem)
```

AST · строки 23–30

```
25 Записывает в WeakTreeItem значение InItem
26 Вызывает SMultiColumnTableRow<FWorldBookmarkTreeItemPtr>::Construct( STableRow::FArguments(InArgs) .OnDragDetected(this, &FWorldBookmarkTableRowBase::OnRowDragDetected), OwnerTable)
```

<a id="sym-1147060"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GenerateWidgetForColumn

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.cpp, строка 32 · function

```
TSharedRef<SWidget> UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 32–95

```
34 Если (UWorldBookmark* WorldBookmark = GetBookmark())
36   Если (ColumnName == Columns::Favorite.Id)
38     Если (WorldBookmark->GetIsUserFavorite())
40       Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16, 16)) .ColorAndOpacity(this, &FWorldBookmarkTableRow::GetIconColor) .Image(GetFavoriteWorldBookmarkIcon(true).GetIcon()) ]
51   Иначе
51     Если (ColumnName == Columns::RecentlyUsed.Id)
53       Объявляет — FTimespan LastLoaded = FDateTime::UtcNow() - WorldBookmark->GetUserLastLoadedTimeStampUTC();
54       Если (LastLoaded < FTimespan::FromDays(14))
56         Возвращает CreateIconWidget(GetRecentlyUsedWorldBookmarkIcon(), GetLastAccessedText())
59     Иначе
59       Если (ColumnName == Columns::Label.Id)
61         Если (UWorldBookmarkBrowserSettings::IsViewMode(EWorldBookmarkBrowserViewMode::TreeView))
63           Возвращает GenerateLabelForTreeView()
65         Иначе
67           Возвращает GenerateLabelForListView()
70       Иначе
70         Если (ColumnName == Columns::World.Id)
72           Возвращает SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FWorldBookmarkTableRow::GetWorldNameText) ]
80         Иначе
80           Если (ColumnName == Columns::Category.Id)
82             Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(this, &FWorldBookmarkTableRow::GetCategoryColor) .ToolTipText(this, &FWorldBookmarkTableRow::GetCategoryText) .CornerRadius(FVector4(4.0f, 4.0f, 4.0f, 4.0f)) ]
94 Возвращает SNullWidget::NullWidget
```

<a id="sym-1147061"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GenerateLabelForTreeView

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.cpp, строка 97 · function

```
TSharedRef<SWidget> UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GenerateLabelForTreeView()
```

AST · строки 97–100

```
99 Возвращает CreateTreeLabelWidget(SharedThis(this))
```

<a id="sym-1147062"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GenerateLabelForListView

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.cpp, строка 102 · function

```
TSharedRef<SWidget> UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GenerateLabelForListView()
```

AST · строки 102–125

```
104 Возвращает SNew(SBox) .VAlign(EVerticalAlignment::VAlign_Center) .HeightOverride(35) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(10, 0, 0, 0) .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) [ CreateEditableLabelWidget(SharedThis(this)) ] + SVerticalBox::Slot() .Padding(10, 0, 0, 0) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(this, &FWorldBookmarkTableRow::GetLastAccessedText) .Visibility(this, &FWorldBookmarkTableRow::GetLastAccessedTextVisibility) ] ]
```

<a id="sym-1147063"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.cpp, строка 127 · function

```
UWorldBookmark * UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetBookmark() const
```

AST · строки 127–135

```
129 Если (FWorldBookmarkTreeItemPtr WorldBookmarkTreeItem = GetTreeItem())
131   Возвращает Cast<UWorldBookmark>(WorldBookmarkTreeItem->BookmarkAsset.GetAsset())
134 Возвращает nullptr
```

<a id="sym-1147064"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetLastAccessedText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.cpp, строка 137 · function

```
FText UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetLastAccessedText() const
```

AST · строки 137–153

```
139 Если (UWorldBookmark* WorldBookmark = GetBookmark())
141   Объявляет — FDateTime LastLoadedUTC = WorldBookmark->GetUserLastLoadedTimeStampUTC();
142   Если (LastLoadedUTC != FDateTime::MinValue())
144     Объявляет — FTimespan UTCOffset = FDateTime::UtcNow() - FDateTime::Now();
145     Объявляет — uint64 AdjustedTicks = LastLoadedUTC.GetTicks() - UTCOffset.GetTicks();
146     Объявляет — FDateTime LastLoadedLocal = FDateTime(AdjustedTicks);
148     Возвращает FText::Format(LOCTEXT("LastAccessedDateTime", "Last accessed {0}"), FText::AsDateTime(LastLoadedUTC, TEXT("%Y-%m-%d %H:%M")))
152 Возвращает FText()
```

<a id="sym-1147065"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetLastAccessedTextVisibility

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.cpp, строка 155 · function

```
EVisibility UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetLastAccessedTextVisibility() const
```

AST · строки 155–167

```
157 Если (UWorldBookmark* WorldBookmark = GetBookmark())
159   Объявляет — FDateTime LastLoadedUTC = WorldBookmark->GetUserLastLoadedTimeStampUTC();
160   Если (LastLoadedUTC != FDateTime::MinValue())
162     Возвращает EVisibility::Visible
166 Возвращает EVisibility::Collapsed
```

<a id="sym-1147066"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetWorldNameText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.cpp, строка 169 · function

```
FText UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetWorldNameText() const
```

AST · строки 169–177

```
171 Если (FWorldBookmarkTreeItemPtr WorldBookmarkTreeItem = GetTreeItem())
173   Возвращает FText::FromString(WorldBookmarkTreeItem->GetBookmarkWorld().GetAssetName())
176 Возвращает FText()
```

<a id="sym-1147067"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetCategoryColor

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.cpp, строка 179 · function

```
FLinearColor UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetCategoryColor() const
```

AST · строки 179–190

```
181 Если (UWorldBookmark* WorldBookmark = GetBookmark())
183   Если (WorldBookmark->GetBookmarkCategory().Name != NAME_None)
185     Возвращает WorldBookmark->GetBookmarkCategory().Color
189 Возвращает FLinearColor::Transparent
```

<a id="sym-1147068"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetCategoryText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.cpp, строка 192 · function

```
FText UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetCategoryText() const
```

AST · строки 192–200

```
194 Если (UWorldBookmark* WorldBookmark = GetBookmark())
196   Возвращает FText::FromName(WorldBookmark->GetBookmarkCategory().Name)
199 Возвращает FText()
```

<a id="sym-1147069"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetIconColor

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.cpp, строка 202 · function

```
FSlateColor UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetIconColor() const
```

AST · строки 202–207

```
204 Объявляет — FLinearColor IconColor = GetCategoryColor();
206 Возвращает IconColor == FLinearColor::Transparent ? FSlateColor::UseForeground() : IconColor
```

<a id="sym-1147070"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::Construct

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.h, строка 18 · prototype

```
void UE::WorldBookmark::Browser::FWorldBookmarkTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,FWorldBookmarkTreeItemRef InItem)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147059)

<a id="sym-1147071"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GenerateWidgetForColumn

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.h, строка 20 · prototype

```
TSharedRef<SWidget> UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147060)

<a id="sym-1147072"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GenerateLabelForTreeView

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.h, строка 22 · prototype

```
TSharedRef<SWidget> UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GenerateLabelForTreeView()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147061)

<a id="sym-1147073"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GenerateLabelForListView

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.h, строка 23 · prototype

```
TSharedRef<SWidget> UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GenerateLabelForListView()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147062)

<a id="sym-1147074"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetLastAccessedText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.h, строка 25 · prototype

```
FText UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetLastAccessedText() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147064)

<a id="sym-1147075"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetLastAccessedTextVisibility

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.h, строка 26 · prototype

```
EVisibility UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetLastAccessedTextVisibility() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147065)

<a id="sym-1147076"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetWorldNameText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.h, строка 28 · prototype

```
FText UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetWorldNameText() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147066)

<a id="sym-1147077"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetCategoryColor

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.h, строка 30 · prototype

```
FLinearColor UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetCategoryColor() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147067)

<a id="sym-1147078"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetCategoryText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.h, строка 31 · prototype

```
FText UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetCategoryText() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147068)

<a id="sym-1147079"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetIconColor

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.h, строка 33 · prototype

```
FSlateColor UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetIconColor() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147069)

<a id="sym-1147080"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTableRow.h, строка 35 · prototype

```
UWorldBookmark * UE::WorldBookmark::Browser::FWorldBookmarkTableRow::GetBookmark() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147063)

<a id="sym-1147081"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::Type

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.cpp, строка 15 · prototype

```
const ETreeItemType UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::Type(ETreeItemType::WorldBookmark)
```

Реализация для этой записи пока не установлена.

<a id="sym-1147082"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.cpp, строка 17 · function

```
FName UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetName() const
```

AST · строки 17–20

```
19 Возвращает BookmarkAsset.AssetName
```

<a id="sym-1147083"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetAssetName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.cpp, строка 22 · function

```
FName UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetAssetName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает GetName()
```

<a id="sym-1147084"></a>

## UE::WorldBookmark::Browser::GetRenamedObjectPath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.cpp, строка 27 · function

```
FSoftObjectPath UE::WorldBookmark::Browser::GetRenamedObjectPath(FName PackagePath,FName InNewPackageName)
```

AST · строки 27–31

```
29 Объявляет — const FString NewObjectPath = FString::Format(TEXT("{0}/{1}.{1}"), { *PackagePath.ToString(), *InNewPackageName.ToString() });
30 Возвращает FSoftObjectPath(NewObjectPath)
```

<a id="sym-1147085"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::CanRename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.cpp, строка 33 · function

```
bool UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::CanRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-1147086"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::TryRename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.cpp, строка 38 · function

```
bool UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::TryRename(FName InNewName,FText & OutErrorMessage) const
```

AST · строки 38–42

```
40 Объявляет — const FSoftObjectPath NewObjectPath = GetRenamedObjectPath(BookmarkAsset.PackagePath, InNewName);
41 Возвращает AssetViewUtils::IsValidObjectPathForCreate(NewObjectPath.ToString(), OutErrorMessage)
```

<a id="sym-1147087"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::Rename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.cpp, строка 44 · function

```
bool UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::Rename(FName InNewName)
```

AST · строки 44–60

```
46 Объявляет — FText ErrorMessage;
47 Если (TryRename(InNewName, ErrorMessage))
49   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
51   Объявляет — TArray<FAssetRenameData> AssetsAndNames;
52   Объявляет — const FSoftObjectPath OldObjectPath = BookmarkAsset.GetSoftObjectPath();
53   Объявляет — const FSoftObjectPath NewObjectPath = GetRenamedObjectPath(BookmarkAsset.PackagePath, InNewName);
54   Операция — new (AssetsAndNames) FAssetRenameData(OldObjectPath, NewObjectPath)
56   Возвращает AssetToolsModule.Get().RenameAssetsWithDialog(AssetsAndNames) == EAssetRenameResult::Success
59 Возвращает false
```

<a id="sym-1147088"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::Delete

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.cpp, строка 62 · function

```
bool UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::Delete()
```

AST · строки 62–65

```
64 Возвращает ObjectTools::DeleteAssets({ BookmarkAsset }) == 1
```

<a id="sym-1147089"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetIconName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.cpp, строка 67 · function

```
FName UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetIconName() const
```

AST · строки 67–70

```
69 Возвращает "ClassIcon.WorldBookmark"
```

<a id="sym-1147090"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.cpp, строка 72 · function

```
FText UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetText() const
```

Возвращает результат FText::FromName с аргументами BookmarkAsset.AssetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FText::FromName(BookmarkAsset.AssetName)
```

<a id="sym-1147091"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetTooltipText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.cpp, строка 77 · function

```
FText UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetTooltipText() const
```

AST · строки 77–80

```
79 Возвращает FText::FromString(GetAssetPath())
```

<a id="sym-1147092"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::ShowInContentBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.cpp, строка 82 · function

```
void UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::ShowInContentBrowser() const
```

AST · строки 82–86

```
84 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
85 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(TArray<FAssetData>({ BookmarkAsset }))
```

<a id="sym-1147093"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::FWorldBookmarkTreeItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.h, строка 14 · function

```
UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::FWorldBookmarkTreeItem(const FAssetData & InBookmarkAsset)
```

AST · строки 14–18

```
15 Инициализирует — : ITreeItem(Type) , BookmarkAsset(InBookmarkAsset)
17 Пустое тело функции.
```

<a id="sym-1147094"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.h, строка 25 · prototype

```
FName UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetName() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147082)

<a id="sym-1147095"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetAssetName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.h, строка 26 · prototype

```
FName UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetAssetName() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147083)

<a id="sym-1147096"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::CanRename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.h, строка 27 · prototype

```
bool UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::CanRename() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147085)

<a id="sym-1147097"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::TryRename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.h, строка 28 · prototype

```
bool UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::TryRename(FName InNewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147086)

<a id="sym-1147098"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::Rename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.h, строка 29 · prototype

```
bool UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::Rename(FName InNewName)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147087)

<a id="sym-1147099"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::Delete

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.h, строка 30 · prototype

```
bool UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::Delete()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147088)

<a id="sym-1147100"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetIconName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.h, строка 31 · prototype

```
FName UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetIconName() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147089)

<a id="sym-1147101"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.h, строка 32 · prototype

```
FText UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetText() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147090)

<a id="sym-1147102"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetTooltipText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.h, строка 33 · prototype

```
FText UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147091)

<a id="sym-1147103"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::ShowInContentBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.h, строка 34 · prototype

```
void UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::ShowInContentBrowser() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147092)

<a id="sym-1147104"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetBookmarkWorld

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/BookmarkTreeItem.h, строка 36 · prototype

```
const FSoftObjectPath & UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetBookmarkWorld() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147233)

<a id="sym-1147105"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::GetTreeItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 23 · function

```
TSharedPtr<TItemType> UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::GetTreeItem() const
```

AST · строки 23–34

```
25 Если (FTreeItemPtr TreeItem = WeakTreeItem.Pin())
27   Если (TreeItem->IsA<TItemType>())
29     Возвращает StaticCastSharedPtr<TItemType>(TreeItem)
33 Возвращает nullptr
```

<a id="sym-1147106"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::GetText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 36 · function

```
FText UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::GetText() const
```

AST · строки 36–44

```
38 Если (FTreeItemPtr TreeItem = GetTreeItem())
40   Возвращает FText::FromName(TreeItem->GetName())
43 Возвращает FText()
```

<a id="sym-1147107"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::GetTooltipText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 46 · function

```
FText UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::GetTooltipText() const
```

AST · строки 46–54

```
48 Если (FTreeItemPtr TreeItem = GetTreeItem())
50   Возвращает FText::FromString(TreeItem->GetAssetPath())
53 Возвращает FText()
```

<a id="sym-1147108"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::GetIcon

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 56 · function

```
const FSlateBrush * UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::GetIcon() const
```

AST · строки 56–64

```
58 Если (FTreeItemPtr TreeItem = GetTreeItem())
60   Возвращает FSlateIcon(FWorldBookmarkStyle::Get().GetStyleSetName(), TreeItem->GetIconName()).GetIcon()
63 Возвращает nullptr
```

<a id="sym-1147109"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::GetIconColor

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 66 · function

```
FSlateColor UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::GetIconColor() const
```

Возвращает результат FSlateColor::UseForeground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1147110"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::GetRenameRequestedDelegate

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 71 · function

```
FSimpleDelegate & UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::GetRenameRequestedDelegate()
```

Границы Ctags · строки 71–74

```
73 Возвращает WeakTreeItem.Pin()->OnRenameRequested
```

<a id="sym-1147111"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::IsReadOnly

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 76 · function

```
bool UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::IsReadOnly() const
```

AST · строки 76–84

```
78 Если (FTreeItemPtr TreeItem = GetTreeItem())
80   Возвращает !TreeItem->CanRename()
83 Возвращает true
```

<a id="sym-1147112"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnLabelTextVerifyChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 86 · function

```
bool UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnLabelTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 86–97

```
88 Если (FTreeItemPtr TreeItem = GetTreeItem())
90   Объявляет — FName OldName(TreeItem->GetName());
91   Объявляет — FName NewName(InNewText.ToString());
93   Возвращает OldName == NewName || TreeItem->TryRename(FName(InNewText.ToString()), OutErrorMessage)
96 Возвращает false
```

<a id="sym-1147113"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnLabelTextCommitted

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 99 · function

```
void UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnLabelTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 99–111

```
101 Если (FTreeItemPtr TreeItem = GetTreeItem())
103   Объявляет — FName OldName(TreeItem->GetName());
104   Объявляет — FName NewName(InNewText.ToString());
106   Если (OldName != NewName)
108     Вызывает TreeItem->Rename(FName(InNewText.ToString()))
```

<a id="sym-1147114"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnEnterEditingMode

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 113 · function

```
void UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnEnterEditingMode()
```

AST · строки 113–119

```
115 Если (FTreeItemPtr TreeItem = GetTreeItem())
117   Записывает в TreeItem->bInEditingMode значение true
```

<a id="sym-1147115"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnExitEditingMode

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 121 · function

```
void UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnExitEditingMode()
```

AST · строки 121–127

```
123 Если (FTreeItemPtr TreeItem = GetTreeItem())
125   Записывает в TreeItem->bInEditingMode значение false
```

<a id="sym-1147116"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnRowDragDetected

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 129 · function

```
FReply UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnRowDragDetected(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

AST · строки 129–141

```
131 Если (FTreeItemPtr TreeItem = GetTreeItem())
133   Объявляет — const TSharedPtr<FTableRowDragDropOp> DragDropOp = FTableRowDragDropOp::New(TreeItem);
134   Если (DragDropOp.IsValid())
136     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
140 Возвращает FReply::Unhandled()
```

<a id="sym-1147117"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnRowCanAcceptDrop

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 143 · function

```
TOptional<EItemDropZone> UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnRowCanAcceptDrop(const FDragDropEvent & Event,EItemDropZone Zone,TSharedPtr<TItemType> Item)
```

AST · строки 143–152

```
145 Объявляет — const TSharedPtr<FTableRowDragDropOp> DragDropOp = Event.GetOperationAs<FTableRowDragDropOp>();
146 Если (DragDropOp.IsValid())
148   Возвращает DragDropOp->CanAcceptDrop(Item)
151 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1147118"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnRowAcceptDrop

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 154 · function

```
FReply UE::WorldBookmark::Browser::FWorldBookmarkTableRowBase::OnRowAcceptDrop(const FDragDropEvent & Event,EItemDropZone Zone,TSharedPtr<TItemType> Item)
```

AST · строки 154–163

```
156 Объявляет — const TSharedPtr<FTableRowDragDropOp> DragDropOp = Event.GetOperationAs<FTableRowDragDropOp>();
157 Если (DragDropOp.IsValid())
159   Возвращает DragDropOp->AcceptDrop(Item)
162 Возвращает FReply::Unhandled()
```

<a id="sym-1147119"></a>

## UE::WorldBookmark::Browser::CreateEditableLabelWidget

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 170 · function

```
TSharedRef<SWidget> UE::WorldBookmark::Browser::CreateEditableLabelWidget(TSharedRef<TTableRow> TableRow)
```

AST · строки 170–185

```
172 Объявляет — TSharedRef<SInlineEditableTextBlock> InlineEditableTextBlock = SNew(SInlineEditableTextBlock) .Text(TableRow->GetText()) .ToolTipText(TableRow->GetTooltipText()) .OnVerifyTextChanged(TableRow, &TTableRow::OnLabelTextVerifyChanged) .OnTextCommitted(TableRow, &TTableRow::OnLabelTextCommitted) .OnEnterEditingMode(TableRow, &TTableRow::OnEnterEditingMode) .OnExitEditingMode(TableRow, &TTableRow::OnExitEditingMode) .IsReadOnly(TableRow, &TTableRow::IsReadOnly) .IsSelected(TableRow, &TTableRow::IsSelected);
182 Вызывает TableRow->GetRenameRequestedDelegate().BindSP(InlineEditableTextBlock, &SInlineEditableTextBlock::EnterEditingMode)
184 Возвращает InlineEditableTextBlock
```

<a id="sym-1147120"></a>

## UE::WorldBookmark::Browser::CreateTreeLabelWidget

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 188 · function

```
TSharedRef<SWidget> UE::WorldBookmark::Browser::CreateTreeLabelWidget(TSharedRef<TTableRow> TableRow)
```

AST · строки 188–236

```
190 Объявляет — static const int32 RowHeight = 20;
191 Объявляет — static const int32 IconSize = 16;
192 Объявляет — static const FMargin IconPadding(0.f, 1.f, 3.f, 1.f);
194 Возвращает SNew(SBox) .MinDesiredHeight(RowHeight) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0, 0, 0) [ SNew(SExpanderArrow, TableRow).IndentAmount(12) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(IconPadding) [ SNew(SBox) .WidthOverride(IconSize) .HeightOverride(IconSize) [ SNew(SImage) .Image_Lambda([TableRow] { return TableRow->GetIcon(); }) .ToolTipText(TableRow->GetTooltipText()) .ColorAndOpacity_Lambda([TableRow] { return TableRow->GetIconColor(); }) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f) [ CreateEditableLabelWidget(TableRow) ] ] ]
```

<a id="sym-1147121"></a>

## UE::WorldBookmark::Browser::CreateTreeLabelWidget::__anon8c62e1910102

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 221 · function

```
UE::WorldBookmark::Browser::CreateTreeLabelWidget::__anon8c62e1910102
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [TableRow]
221 Возвращает TableRow->GetIcon()
```

<a id="sym-1147122"></a>

## UE::WorldBookmark::Browser::CreateTreeLabelWidget::__anon8c62e1910202

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/CommonTableRow.h, строка 223 · function

```
UE::WorldBookmark::Browser::CreateTreeLabelWidget::__anon8c62e1910202
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [TableRow]
223 Возвращает TableRow->GetIconColor()
```

<a id="sym-1147123"></a>

## UE::WorldBookmark::Browser::FTableRowDragDropOp::New

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/DragDropOperation.cpp, строка 13 · function

```
TSharedPtr<FTableRowDragDropOp> UE::WorldBookmark::Browser::FTableRowDragDropOp::New(FTreeItemPtr InTreeItem)
```

AST · строки 13–36

```
15 Если (UWorldBookmarkBrowserSettings::IsViewMode(EWorldBookmarkBrowserViewMode::TreeView))
17   Если (InTreeItem.IsValid())
19     Если (InTreeItem->CanRename())
21       Объявляет — TSharedRef<FTableRowDragDropOp> Operation = MakeShared<FTableRowDragDropOp>();
23       Записывает в Operation->CurrentHoverText значение InTreeItem->GetText()
24       Записывает в Operation->CurrentIconBrush значение FSlateIcon(FWorldBookmarkStyle::Get().GetStyleSetName(), InTreeItem->GetIconName()).GetIcon()
25       Вызывает Operation->SetupDefaults()
27       Записывает в Operation->DraggedItem значение InTreeItem
28       Вызывает Operation->Construct()
30       Возвращает Operation.ToSharedPtr()
35 Возвращает nullptr
```

<a id="sym-1147124"></a>

## UE::WorldBookmark::Browser::FTableRowDragDropOp::CanAcceptDrop

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/DragDropOperation.cpp, строка 38 · function

```
TOptional<EItemDropZone> UE::WorldBookmark::Browser::FTableRowDragDropOp::CanAcceptDrop(FTreeItemPtr DropTarget) const
```

AST · строки 38–52

```
40 Если (DropTarget.IsValid())
42   Если (FFolderTreeItem* FolderTreeItem = DropTarget->Cast<FFolderTreeItem>())
44     Если (!FolderTreeItem->IsVirtual())
46       Возвращает EItemDropZone::OntoItem
51 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1147125"></a>

## UE::WorldBookmark::Browser::FTableRowDragDropOp::AcceptDrop

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/DragDropOperation.cpp, строка 54 · function

```
FReply UE::WorldBookmark::Browser::FTableRowDragDropOp::AcceptDrop(FTreeItemPtr DropTarget) const
```

AST · строки 54–65

```
56 Если (ensure(CanAcceptDrop(DropTarget) == EItemDropZone::OntoItem))
58   Если (FFolderTreeItem* FolderTreeItem = DropTarget->Cast<FFolderTreeItem>())
60     Вызывает FolderTreeItem->Move(DraggedItem.Pin())
64 Возвращает FReply::Handled().EndDragDrop()
```

<a id="sym-1147126"></a>

## UE::WorldBookmark::Browser::FTableRowDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/DragDropOperation.h, строка 15 · prototype

```
UE::WorldBookmark::Browser::FTableRowDragDropOp::DRAG_DROP_OPERATOR_TYPE(FTableRowDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1147127"></a>

## UE::WorldBookmark::Browser::FTableRowDragDropOp::CanAcceptDrop

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/DragDropOperation.h, строка 18 · prototype

```
TOptional<EItemDropZone> UE::WorldBookmark::Browser::FTableRowDragDropOp::CanAcceptDrop(FTreeItemPtr DropTarget) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147124)

<a id="sym-1147128"></a>

## UE::WorldBookmark::Browser::FTableRowDragDropOp::AcceptDrop

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/DragDropOperation.h, строка 19 · prototype

```
FReply UE::WorldBookmark::Browser::FTableRowDragDropOp::AcceptDrop(FTreeItemPtr DropTarget) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147125)

<a id="sym-1147129"></a>

## UE::WorldBookmark::Browser::FFolderTableRow::Construct

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTableRow.cpp, строка 13 · function

```
void UE::WorldBookmark::Browser::FFolderTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,FFolderTreeItemRef InItem)
```

AST · строки 13–27

```
15 Записывает в WeakTreeItem значение InItem
16 Вызывает STableRow::Construct( STableRow::FArguments(InArgs) .OnDragDetected(this, &FWorldBookmarkTableRowBase::OnRowDragDetected) .OnCanAcceptDrop(this, &FWorldBookmarkTableRowBase::OnRowCanAcceptDrop) .OnAcceptDrop(this, &FWorldBookmarkTableRowBase::OnRowAcceptDrop), InOwnerTableView)
23 Операция — ChildSlot [ CreateTreeLabelWidget(SharedThis(this)) ]
```

<a id="sym-1147130"></a>

## UE::WorldBookmark::Browser::FFolderTableRow::Construct

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTableRow.h, строка 16 · prototype

```
void UE::WorldBookmark::Browser::FFolderTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,FFolderTreeItemRef InItem)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147129)

<a id="sym-1147131"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Type

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 16 · prototype

```
const ETreeItemType UE::WorldBookmark::Browser::FFolderTreeItem::Type(ETreeItemType::Folder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1147132"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::FFolderTreeItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 19 · function

```
UE::WorldBookmark::Browser::FFolderTreeItem::FFolderTreeItem(const FName InName)
```

AST · строки 19–26

```
20 Инициализирует — : ITreeItem(Type) , Name(InName) , bIsExpanded(true) , bIsVirtual(false) , bIsMountPoint(false)
25 Пустое тело функции.
```

<a id="sym-1147133"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::GetName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 28 · function

```
FName UE::WorldBookmark::Browser::FFolderTreeItem::GetName() const
```

AST · строки 28–31

```
30 Возвращает Name
```

<a id="sym-1147134"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::GetAssetName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 33 · function

```
FName UE::WorldBookmark::Browser::FFolderTreeItem::GetAssetName() const
```

AST · строки 33–47

```
35 Если (bIsVirtual)
37   Возвращает NAME_None
39 Иначе
39   Если (bIsMountPoint)
41     Возвращает MountPointName
43   Иначе
45     Возвращает Name
```

<a id="sym-1147135"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::CanRename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 49 · function

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::CanRename() const
```

AST · строки 49–52

```
51 Возвращает !IsVirtual() && !IsMountPoint()
```

<a id="sym-1147136"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::TryRename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 54 · function

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::TryRename(FName InNewName,FText & OutErrorMessage) const
```

AST · строки 54–57

```
56 Возвращает AssetViewUtils::IsValidFolderPathForCreate(GetAssetPath(), InNewName.ToString(), OutErrorMessage)
```

<a id="sym-1147137"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Rename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 59 · function

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::Rename(FName InNewName)
```

AST · строки 59–77

```
61 Вызывает check(!bIsVirtual && !bIsMountPoint)
63 Объявляет — FString OldPathToFolder = GetAssetPath();
64 Объявляет — FString NewPathToFolder = (GetParent() ? GetParent()->GetAssetPath() : FString()) / InNewName.ToString();
66 Объявляет — TArray<FAssetRenameData> AssetsAndNames;
68 Вызывает ForEachChildRecursive<FWorldBookmarkTreeItem>([&AssetsAndNames, &OldPathToFolder, &NewPathToFolder](FWorldBookmarkTreeItemPtr WorldBookmarkItem) { FSoftObjectPath OldObjectPath = WorldBookmarkItem->BookmarkAsset.GetSoftObjectPath(); FSoftObjectPath NewObjectPath = OldObjectPath.ToString().Replace(*OldPathToFolder, *NewPathToFolder); new (AssetsAndNames) FAssetRenameData(OldObjectPath, NewObjectPath); })
75 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
76 Возвращает AssetToolsModule.Get().RenameAssetsWithDialog(AssetsAndNames) == EAssetRenameResult::Success
```

<a id="sym-1147138"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Rename::__anon2006b13e0102

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 69 · function

```
UE::WorldBookmark::Browser::FFolderTreeItem::Rename::__anon2006b13e0102(FWorldBookmarkTreeItemPtr WorldBookmarkItem)
```

Лямбда AST · строки 69–73

```
68 Захват лямбды — [&AssetsAndNames, &OldPathToFolder, &NewPathToFolder]
70 Объявляет — FSoftObjectPath OldObjectPath = WorldBookmarkItem->BookmarkAsset.GetSoftObjectPath();
71 Объявляет — FSoftObjectPath NewObjectPath = OldObjectPath.ToString().Replace(*OldPathToFolder, *NewPathToFolder);
72 Операция — new (AssetsAndNames) FAssetRenameData(OldObjectPath, NewObjectPath)
```

<a id="sym-1147139"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Move

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 79 · function

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::Move(FTreeItemPtr NewChild)
```

AST · строки 79–107

```
81 Объявляет — TArray<FAssetRenameData> AssetsAndNames;
83 Объявляет — FString OldPathToItem = NewChild->GetAssetPath();
84 Объявляет — FString NewPathToItem = GetAssetPath() / NewChild->GetName().ToString();
86 Объявляет — auto AddAssetToRename = [&AssetsAndNames, &OldPathToItem, &NewPathToItem](FWorldBookmarkTreeItem* WorldBookmarkItem) { FSoftObjectPath OldObjectPath = WorldBookmarkItem->BookmarkAsset.GetSoftObjectPath(); FSoftObjectPath NewObjectPath = OldObjectPath.ToString().Replace(*OldPathToItem, *NewPathToItem); new (AssetsAndNames) FAssetRenameData(OldObjectPath, NewObjectPath); };
93 Если (FWorldBookmarkTreeItem* WorldBookmarkItem = NewChild->Cast<FWorldBookmarkTreeItem>())
95   Вызывает AddAssetToRename(WorldBookmarkItem)
97 Иначе
97   Если (FFolderTreeItem* FolderTreeItem = NewChild->Cast<FFolderTreeItem>())
99     Вызывает FolderTreeItem->ForEachChildRecursive<FWorldBookmarkTreeItem>([&AddAssetToRename](FWorldBookmarkTreeItemPtr WorldBookmarkItem) { AddAssetToRename(WorldBookmarkItem.Get()); })
105 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
106 Возвращает AssetToolsModule.Get().RenameAssetsWithDialog(AssetsAndNames) == EAssetRenameResult::Success
```

<a id="sym-1147140"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Move::__anon2006b13e0202

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 87 · function

```
UE::WorldBookmark::Browser::FFolderTreeItem::Move::__anon2006b13e0202(FWorldBookmarkTreeItem* WorldBookmarkItem)
```

Лямбда AST · строки 87–91

```
86 Захват лямбды — [&AssetsAndNames, &OldPathToItem, &NewPathToItem]
88 Объявляет — FSoftObjectPath OldObjectPath = WorldBookmarkItem->BookmarkAsset.GetSoftObjectPath();
89 Объявляет — FSoftObjectPath NewObjectPath = OldObjectPath.ToString().Replace(*OldPathToItem, *NewPathToItem);
90 Операция — new (AssetsAndNames) FAssetRenameData(OldObjectPath, NewObjectPath)
```

<a id="sym-1147141"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Move::__anon2006b13e0302

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 100 · function

```
UE::WorldBookmark::Browser::FFolderTreeItem::Move::__anon2006b13e0302(FWorldBookmarkTreeItemPtr WorldBookmarkItem)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [&AddAssetToRename]
101 Вызывает AddAssetToRename(WorldBookmarkItem.Get())
```

<a id="sym-1147142"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Delete

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 109 · function

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::Delete()
```

AST · строки 109–119

```
111 Объявляет — TArray<FAssetData> AssetsToDelete;
113 Вызывает ForEachChildRecursive<FWorldBookmarkTreeItem>([&AssetsToDelete](FWorldBookmarkTreeItemPtr WorldBookmarkItem) { AssetsToDelete.Add(WorldBookmarkItem->BookmarkAsset); })
118 Возвращает ObjectTools::DeleteAssets({ AssetsToDelete }) == AssetsToDelete.Num()
```

<a id="sym-1147143"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Delete::__anon2006b13e0402

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 114 · function

```
UE::WorldBookmark::Browser::FFolderTreeItem::Delete::__anon2006b13e0402(FWorldBookmarkTreeItemPtr WorldBookmarkItem)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [&AssetsToDelete]
115 Вызывает AssetsToDelete.Add(WorldBookmarkItem->BookmarkAsset)
```

<a id="sym-1147144"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::GetIconName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 121 · function

```
FName UE::WorldBookmark::Browser::FFolderTreeItem::GetIconName() const
```

AST · строки 121–124

```
123 Возвращает bIsExpanded ? "WorldBookmark.FolderOpen" : "WorldBookmark.FolderClosed"
```

<a id="sym-1147145"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::GetText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 126 · function

```
FText UE::WorldBookmark::Browser::FFolderTreeItem::GetText() const
```

Возвращает результат FText::FromName с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает FText::FromName(Name)
```

<a id="sym-1147146"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::GetTooltipText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 131 · function

```
FText UE::WorldBookmark::Browser::FFolderTreeItem::GetTooltipText() const
```

AST · строки 131–134

```
133 Возвращает FText::FromString(GetAssetPath())
```

<a id="sym-1147147"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ShowInContentBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 136 · function

```
void UE::WorldBookmark::Browser::FFolderTreeItem::ShowInContentBrowser() const
```

AST · строки 136–140

```
138 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
139 Вызывает ContentBrowserModule.Get().SyncBrowserToFolders({ GetAssetPath() })
```

<a id="sym-1147148"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::GetChildren

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 142 · function

```
const TArray<FTreeItemPtr> & UE::WorldBookmark::Browser::FFolderTreeItem::GetChildren() const
```

Границы Ctags · строки 142–145

```
144 Возвращает Children
```

<a id="sym-1147149"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::AddChild

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 147 · function

```
void UE::WorldBookmark::Browser::FFolderTreeItem::AddChild(FTreeItemPtr InChildItem)
```

AST · строки 147–151

```
149 Вызывает Children.Add(InChildItem)
150 Вызывает InChildItem->SetParent(this)
```

<a id="sym-1147150"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::CreateMountPoint

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 153 · function

```
FFolderTreeItemPtr UE::WorldBookmark::Browser::FFolderTreeItem::CreateMountPoint(const FString & InPath,const FString & InMountPointName)
```

AST · строки 153–159

```
155 Объявляет — FFolderTreeItemPtr MountPoint = CreatePath(InPath, true);
156 Записывает в MountPoint->bIsMountPoint значение true
157 Записывает в MountPoint->MountPointName значение FName(InMountPointName)
158 Возвращает MountPoint
```

<a id="sym-1147151"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 161 · function

```
FFolderTreeItemPtr UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath(const FString & InPath)
```

Возвращает результат CreatePath с аргументами InPath, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает CreatePath(InPath, false)
```

<a id="sym-1147152"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 166 · function

```
FFolderTreeItemPtr UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath(const FString & InPath,bool bInIsMountPoint)
```

AST · строки 166–174

```
168 Объявляет — TArray<FString> PathAsStringArray;
169 Вызывает InPath.ParseIntoArray(PathAsStringArray, TEXT("/"), true)
171 Объявляет — TArray<FName> PathAsNameArray;
172 Вызывает Algo::Transform(PathAsStringArray, PathAsNameArray, [](const FString& InString) { return FName(InString); })
173 Возвращает CreatePath(PathAsNameArray, bInIsMountPoint)
```

<a id="sym-1147153"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath::__anon2006b13e0502

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 172 · function

```
UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath::__anon2006b13e0502(const FString& InString)
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — []
172 Возвращает FName(InString)
```

<a id="sym-1147154"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 176 · function

```
FFolderTreeItemPtr UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath(const TArrayView<FName> & InPath,bool bInIsCreatingMountPoint)
```

AST · строки 176–213

```
178 Если (InPath.IsEmpty())
180   Возвращает StaticCastSharedPtr<FFolderTreeItem>(AsShared().ToSharedPtr())
183 Объявляет — FFolderTreeItemPtr NextFolder = nullptr;
184 Перебор — for (TSharedPtr<ITreeItem>& Child : Children)
186   Если (Child->IsA<FFolderTreeItem>() && Child->GetName() == InPath[0])
188     Записывает в NextFolder значение StaticCastSharedPtr<FFolderTreeItem>(Child)
189     Выходит из ближайшего цикла или switch — break;
193 Если (NextFolder == nullptr)
195   Записывает в NextFolder значение MakeShared<FFolderTreeItem>(InPath[0])
196   Вызывает NextFolder->SetParent(this)
197   Вызывает Children.Add(NextFolder)
200 Если (InPath.Num() == 1)
203   Возвращает NextFolder
205 Иначе
208   Записывает в NextFolder->bIsVirtual значение bInIsCreatingMountPoint
211   Возвращает NextFolder->CreatePath(InPath.RightChop(1), bInIsCreatingMountPoint)
```

<a id="sym-1147155"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ExpandPath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 215 · function

```
void UE::WorldBookmark::Browser::FFolderTreeItem::ExpandPath(const FName InPath) const
```

AST · строки 215–223

```
217 Объявляет — TArray<FString> PathAsStringArray;
218 Вызывает InPath.ToString().ParseIntoArray(PathAsStringArray, TEXT("/"), true)
220 Объявляет — TArray<FName> PathAsNameArray;
221 Вызывает Algo::Transform(PathAsStringArray, PathAsNameArray, [](const FString& InString) { return FName(InString); })
222 Возвращает ExpandPath(PathAsNameArray)
```

<a id="sym-1147156"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ExpandPath::__anon2006b13e0602

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 221 · function

```
UE::WorldBookmark::Browser::FFolderTreeItem::ExpandPath::__anon2006b13e0602(const FString& InString)
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — []
221 Возвращает FName(InString)
```

<a id="sym-1147157"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ExpandPath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 225 · function

```
void UE::WorldBookmark::Browser::FFolderTreeItem::ExpandPath(const TArrayView<FName> & InPath) const
```

AST · строки 225–228

```
226 Пустое тело функции.
```

<a id="sym-1147158"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::IsExpanded

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 230 · function

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::IsExpanded() const
```

AST · строки 230–233

```
232 Возвращает bIsExpanded
```

<a id="sym-1147159"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::SetExpanded

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 235 · function

```
void UE::WorldBookmark::Browser::FFolderTreeItem::SetExpanded(bool bInExpanded)
```

Выполняет присваивание bIsExpanded из bInExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–238

```
237 Записывает в bIsExpanded значение bInExpanded
```

<a id="sym-1147160"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::IsVirtual

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 240 · function

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::IsVirtual() const
```

AST · строки 240–243

```
242 Возвращает bIsVirtual
```

<a id="sym-1147161"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::IsMountPoint

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 245 · function

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::IsMountPoint() const
```

AST · строки 245–248

```
247 Возвращает bIsMountPoint
```

<a id="sym-1147162"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ClearBookmarkItems

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 250 · function

```
void UE::WorldBookmark::Browser::FFolderTreeItem::ClearBookmarkItems()
```

AST · строки 250–264

```
252 Цикл — for (TArray<FTreeItemPtr>::TIterator It = Children; It; ++It)
254   Объявляет — TSharedPtr<ITreeItem>& Child = *It;
255   Если (FWorldBookmarkTreeItem* BookmarkTreeItem = Child->Cast<FWorldBookmarkTreeItem>())
257     Вызывает It.RemoveCurrent()
259   Иначе
259     Если (FFolderTreeItem* ChildFolder = Child->Cast<FFolderTreeItem>())
261       Вызывает ChildFolder->ClearBookmarkItems()
```

<a id="sym-1147163"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ClearEmptyFolders

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 266 · function

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::ClearEmptyFolders()
```

AST · строки 266–282

```
268 Цикл — for (TArray<FTreeItemPtr>::TIterator It = Children; It; ++It)
270   Объявляет — TSharedPtr<ITreeItem>& Child = *It;
271   Если (FFolderTreeItem* ChildFolder = Child->Cast<FFolderTreeItem>())
273     Объявляет — bool bIsEmpty = ChildFolder->ClearEmptyFolders();
274     Если (bIsEmpty)
276       Вызывает It.RemoveCurrent()
281 Возвращает Children.IsEmpty()
```

<a id="sym-1147164"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Sort

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 284 · function

```
void UE::WorldBookmark::Browser::FFolderTreeItem::Sort(TFunctionRef<bool (const FTreeItemPtr & A,const FTreeItemPtr & B)> SortFunc)
```

AST · строки 284–295

```
286 Вызывает Children.Sort(SortFunc)
288 Перебор — for (TSharedPtr<ITreeItem>& Child : Children)
290   Если (FFolderTreeItem* ChildFolder = Child->Cast<FFolderTreeItem>())
292     Вызывает ChildFolder->Sort(SortFunc)
```

<a id="sym-1147165"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Reset

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.cpp, строка 297 · function

```
void UE::WorldBookmark::Browser::FFolderTreeItem::Reset()
```

Передаёт управление Children.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает Children.Reset()
```

<a id="sym-1147166"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::FFolderTreeItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 15 · prototype

```
UE::WorldBookmark::Browser::FFolderTreeItem::FFolderTreeItem(const FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147132)

<a id="sym-1147167"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::GetName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 17 · prototype

```
FName UE::WorldBookmark::Browser::FFolderTreeItem::GetName() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147133)

<a id="sym-1147168"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::GetAssetName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 18 · prototype

```
FName UE::WorldBookmark::Browser::FFolderTreeItem::GetAssetName() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147134)

<a id="sym-1147169"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::CanRename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 19 · prototype

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::CanRename() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147135)

<a id="sym-1147170"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::TryRename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 20 · prototype

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::TryRename(FName InNewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147136)

<a id="sym-1147171"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Rename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 21 · prototype

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::Rename(FName InNewName)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147137)

<a id="sym-1147172"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Delete

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 22 · prototype

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::Delete()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147142)

<a id="sym-1147173"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::GetIconName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 23 · prototype

```
FName UE::WorldBookmark::Browser::FFolderTreeItem::GetIconName() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147144)

<a id="sym-1147174"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::GetText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 24 · prototype

```
FText UE::WorldBookmark::Browser::FFolderTreeItem::GetText() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147145)

<a id="sym-1147175"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::GetTooltipText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 25 · prototype

```
FText UE::WorldBookmark::Browser::FFolderTreeItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147146)

<a id="sym-1147176"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ShowInContentBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 26 · prototype

```
void UE::WorldBookmark::Browser::FFolderTreeItem::ShowInContentBrowser() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147147)

<a id="sym-1147177"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::GetChildren

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 28 · prototype

```
const TArray<FTreeItemPtr> & UE::WorldBookmark::Browser::FFolderTreeItem::GetChildren() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147148)

<a id="sym-1147178"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::AddChild

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 29 · prototype

```
void UE::WorldBookmark::Browser::FFolderTreeItem::AddChild(FTreeItemPtr InChildItem)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147149)

<a id="sym-1147179"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::CreateMountPoint

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 31 · prototype

```
TSharedPtr<FFolderTreeItem> UE::WorldBookmark::Browser::FFolderTreeItem::CreateMountPoint(const FString & InPath,const FString & InMountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1147180"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 32 · prototype

```
TSharedPtr<FFolderTreeItem> UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath(const FString & InPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1147181"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ExpandPath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 33 · prototype

```
void UE::WorldBookmark::Browser::FFolderTreeItem::ExpandPath(FName InPath) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147155)

<a id="sym-1147182"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::IsExpanded

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 35 · prototype

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::IsExpanded() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147158)

<a id="sym-1147183"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::SetExpanded

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 36 · prototype

```
void UE::WorldBookmark::Browser::FFolderTreeItem::SetExpanded(bool bInExpanded)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147159)

<a id="sym-1147184"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::IsVirtual

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 38 · prototype

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::IsVirtual() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147160)

<a id="sym-1147185"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::IsMountPoint

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 39 · prototype

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::IsMountPoint() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147161)

<a id="sym-1147186"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Sort

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 41 · prototype

```
void UE::WorldBookmark::Browser::FFolderTreeItem::Sort(TFunctionRef<bool (const FTreeItemPtr &,const FTreeItemPtr &)> SortFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1147187"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Reset

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 43 · prototype

```
void UE::WorldBookmark::Browser::FFolderTreeItem::Reset()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147165)

<a id="sym-1147188"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ClearBookmarkItems

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 45 · prototype

```
void UE::WorldBookmark::Browser::FFolderTreeItem::ClearBookmarkItems()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147162)

<a id="sym-1147189"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ClearEmptyFolders

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 46 · prototype

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::ClearEmptyFolders()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147163)

<a id="sym-1147190"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::Move

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 48 · prototype

```
bool UE::WorldBookmark::Browser::FFolderTreeItem::Move(FTreeItemPtr NewChild)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147139)

<a id="sym-1147191"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ForEachChild

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 51 · function

```
void UE::WorldBookmark::Browser::FFolderTreeItem::ForEachChild(TFunctionRef<void (TSharedPtr<T>)> InFunc)
```

AST · строки 51–60

```
53 Перебор — for (FTreeItemPtr& Child : Children)
55   Если (Child->IsA<T>())
57     Вызывает InFunc(StaticCastSharedPtr<T>(Child))
```

<a id="sym-1147192"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ForEachChildRecursive

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 63 · function

```
void UE::WorldBookmark::Browser::FFolderTreeItem::ForEachChildRecursive(TFunctionRef<void (TSharedPtr<T>)> InFunc)
```

AST · строки 63–77

```
65 Перебор — for (FTreeItemPtr& Child : Children)
67   Если (Child->IsA<T>())
69     Вызывает InFunc(StaticCastSharedPtr<T>(Child))
72   Если (FFolderTreeItem* Folder = Child->Cast<FFolderTreeItem>())
74     Вызывает Folder->ForEachChildRecursive(InFunc)
```

<a id="sym-1147193"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 80 · prototype

```
TSharedPtr<FFolderTreeItem> UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath(const FString & InPath,bool bIsCreatingMountPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1147194"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 81 · prototype

```
TSharedPtr<FFolderTreeItem> UE::WorldBookmark::Browser::FFolderTreeItem::CreatePath(const TArrayView<FName> & InPath,bool bIsCreatingMountPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1147195"></a>

## UE::WorldBookmark::Browser::FFolderTreeItem::ExpandPath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/FolderTreeItem.h, строка 82 · prototype

```
void UE::WorldBookmark::Browser::FFolderTreeItem::ExpandPath(const TArrayView<FName> & InPath) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147157)

<a id="sym-1147196"></a>

## UE::WorldBookmark::Browser::GetFavoriteWorldBookmarkIcon

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Icons.cpp, строка 13 · function

```
FSlateIcon UE::WorldBookmark::Browser::GetFavoriteWorldBookmarkIcon(bool bIsFavorite)
```

AST · строки 13–17

```
15 Объявляет — const FName FavoriteIconName = bIsFavorite ? "WorldBookmark.IsFavorite" : "WorldBookmark.IsNotFavorite";
16 Возвращает FSlateIcon(FWorldBookmarkStyle::Get().GetStyleSetName(), FavoriteIconName)
```

<a id="sym-1147197"></a>

## UE::WorldBookmark::Browser::GetRecentlyUsedWorldBookmarkIcon

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Icons.cpp, строка 19 · function

```
FSlateIcon UE::WorldBookmark::Browser::GetRecentlyUsedWorldBookmarkIcon()
```

AST · строки 19–23

```
21 Объявляет — const FName RecentlyUsedIconName = "WorldBookmark.RecentlyUsed";
22 Возвращает FSlateIcon(FWorldBookmarkStyle::Get().GetStyleSetName(), RecentlyUsedIconName)
```

<a id="sym-1147198"></a>

## UE::WorldBookmark::Browser::GetFolderIcon

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Icons.cpp, строка 25 · function

```
FSlateIcon UE::WorldBookmark::Browser::GetFolderIcon(bool bIsExpanded)
```

AST · строки 25–29

```
27 Объявляет — const FName FolderIconName = bIsExpanded ? "WorldBookmark.FolderOpen" : "WorldBookmark.FolderClosed";
28 Возвращает FSlateIcon(FWorldBookmarkStyle::Get().GetStyleSetName(), FolderIconName)
```

<a id="sym-1147199"></a>

## UE::WorldBookmark::Browser::GetWorldBookmarkIcon

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Icons.cpp, строка 31 · function

```
FSlateIcon UE::WorldBookmark::Browser::GetWorldBookmarkIcon()
```

AST · строки 31–35

```
33 Объявляет — const FName WorldBookmarkIconName = "ClassIcon.WorldBookmark";
34 Возвращает FSlateIcon(FWorldBookmarkStyle::Get().GetStyleSetName(), WorldBookmarkIconName)
```

<a id="sym-1147200"></a>

## UE::WorldBookmark::Browser::CreateIconWidget

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Icons.cpp, строка 37 · function

```
TSharedRef<SWidget> UE::WorldBookmark::Browser::CreateIconWidget(const FSlateIcon & SlateIcon,const FText & ToolTip)
```

AST · строки 37–49

```
39 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16, 16)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(SlateIcon.GetIcon()) .ToolTipText(ToolTip) ]
```

<a id="sym-1147201"></a>

## UE::WorldBookmark::Browser::GetFavoriteWorldBookmarkIcon

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Icons.h, строка 11 · prototype

```
FSlateIcon UE::WorldBookmark::Browser::GetFavoriteWorldBookmarkIcon(bool bIsFavorite)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147196)

<a id="sym-1147202"></a>

## UE::WorldBookmark::Browser::GetRecentlyUsedWorldBookmarkIcon

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Icons.h, строка 12 · prototype

```
FSlateIcon UE::WorldBookmark::Browser::GetRecentlyUsedWorldBookmarkIcon()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147197)

<a id="sym-1147203"></a>

## UE::WorldBookmark::Browser::GetFolderIcon

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Icons.h, строка 13 · prototype

```
FSlateIcon UE::WorldBookmark::Browser::GetFolderIcon(bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147198)

<a id="sym-1147204"></a>

## UE::WorldBookmark::Browser::GetWorldBookmarkIcon

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Icons.h, строка 14 · prototype

```
FSlateIcon UE::WorldBookmark::Browser::GetWorldBookmarkIcon()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147199)

<a id="sym-1147205"></a>

## UE::WorldBookmark::Browser::CreateIconWidget

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Icons.h, строка 15 · prototype

```
TSharedRef<SWidget> UE::WorldBookmark::Browser::CreateIconWidget(const FSlateIcon & SlateIcon,const FText & ToolTip=FText ())
```

[Разбор связанной реализации](symbols-1148.md#sym-1147200)

<a id="sym-1147206"></a>

## UE::WorldBookmark::Browser::GetCurrentWorld

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 54 · function

```
UWorld * UE::WorldBookmark::Browser::GetCurrentWorld()
```

AST · строки 54–64

```
56 Если (GEditor)
58   Если (UWorld* EditorWorld = GEditor->GetEditorWorldContext().World())
60     Возвращает EditorWorld
63 Возвращает nullptr
```

<a id="sym-1147207"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SWorldBookmarkBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 66 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SWorldBookmarkBrowser()
```

AST · строки 66–90

```
67 Инициализирует — : bIsInTick(false) , bPendingRefresh(false) , bExpandAllItemsOnNextRefresh(false)
72 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
73 Записывает в OnAssetAddedHandle значение AssetRegistry.OnAssetsAdded().AddRaw(this, &SWorldBookmarkBrowser::OnAssetsAdded)
74 Записывает в OnAssetRemovedHandle значение AssetRegistry.OnAssetRemoved().AddRaw(this, &SWorldBookmarkBrowser::OnAssetRemoved)
75 Записывает в OnAssetRenamedHandle значение AssetRegistry.OnAssetRenamed().AddRaw(this, &SWorldBookmarkBrowser::OnAssetRenamed)
76 Записывает в OnAssetUpdatedHandle значение AssetRegistry.OnAssetUpdated().AddRaw(this, &SWorldBookmarkBrowser::OnAssetUpdated)
77 Записывает в OnAssetUpdatedOnDiskHandle значение AssetRegistry.OnAssetUpdatedOnDisk().AddRaw(this, &SWorldBookmarkBrowser::OnAssetUpdatedOnDisk)
80 Записывает в OnObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &SWorldBookmarkBrowser::OnObjectPropertyChanged)
83 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
84 Записывает в OnMapChangedHandle значение LevelEditorModule.OnMapChanged().AddRaw(this, &SWorldBookmarkBrowser::OnMapChanged)
86 Записывает в ColumnsSortingParams[EColumnSortPriority::Primary] значение { Columns::Favorite.Id, EColumnSortMode::Ascending }
87 Записывает в ColumnsSortingParams[EColumnSortPriority::Secondary] значение { Columns::Label.Id, EColumnSortMode::Ascending }
89 Записывает в OnSettingsChangedHandle значение UWorldBookmarkBrowserSettings::OnSettingsChanged().AddRaw(this, &SWorldBookmarkBrowser::OnSettingsChanged)
```

<a id="sym-1147208"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::~SWorldBookmarkBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 92 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::~SWorldBookmarkBrowser()
```

AST · строки 92–107

```
94 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
95 Вызывает AssetRegistry.OnAssetsAdded().Remove(OnAssetAddedHandle)
96 Вызывает AssetRegistry.OnAssetRemoved().Remove(OnAssetRemovedHandle)
97 Вызывает AssetRegistry.OnAssetRenamed().Remove(OnAssetRenamedHandle)
98 Вызывает AssetRegistry.OnAssetUpdated().Remove(OnAssetUpdatedHandle)
99 Вызывает AssetRegistry.OnAssetUpdatedOnDisk().Remove(OnAssetUpdatedOnDiskHandle)
101 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnObjectPropertyChangedHandle)
103 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
104 Вызывает LevelEditorModule.OnMapChanged().Remove(OnMapChangedHandle)
106 Вызывает UWorldBookmarkBrowserSettings::OnSettingsChanged().Remove(OnSettingsChangedHandle)
```

<a id="sym-1147209"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Construct

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 109 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Construct(const FArguments & InArgs)
```

AST · строки 109–277

```
111 Записывает в TreeRoot значение MakeShared<FFolderTreeItem>()
114 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
115 Объявляет — FDetailsViewArgs DetailsViewArgs;
116 Записывает в DetailsViewArgs.bAllowSearch значение false
117 Записывает в DetailsViewArgs.bHideSelectionTip значение true
118 Записывает в PropertyView значение EditModule.CreateDetailView(DetailsViewArgs)
119 Вызывает PropertyView->SetObject(nullptr, true)
121 Записывает в HeaderRow значение SNew(SHeaderRow) .CanSelectGeneratedColumn(true) .OnHiddenColumnsListChanged_Lambda([this]() { UWorldBookmarkBrowserSettings::SetHiddenColumns(BookmarksView->GetHeaderRow()->GetHiddenColumnIds()); })
128 Записывает в BookmarksView значение SNew(STreeView<FTreeItemPtr>) .TreeItemsSource(&TreeRoot->GetChildren()) .SelectionMode(ESelectionMode::Single) .OnGetChildren(this, &SWorldBookmarkBrowser::OnGetChildren) .OnGenerateRow(this, &SWorldBookmarkBrowser::OnGenerateRow) .OnSelectionChanged(this, &SWorldBookmarkBrowser::OnSelectionChanged) .OnMouseButtonDoubleClick(this, &SWorldBookmarkBrowser::OnMouseButtonDoubleClicked) .OnContextMenuOpening(this, &SWorldBookmarkBrowser::OnContextMenuOpening) .OnItemScrolledIntoView(this, &SWorldBookmarkBrowser::OnItemScrolledIntoView) .OnExpansionChanged(this, &SWorldBookmarkBrowser::OnItemExpansionChanged) .OnSetExpansionRecursive(this, &SWorldBookmarkBrowser::SetItemExpansionRecursive) .HeaderRow ( HeaderRow )
144 Объявляет — TSharedRef<SSearchBox> SearchBoxRef = SNew(SSearchBox) .OnTextChanged(this, &SWorldBookmarkBrowser::OnSearchBoxTextChanged);
147 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Vertical) .Style(FAppStyle::Get(), "DetailsView.Splitter") // Bookmark List + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 8.0f, 8.0f, 4.0f) .VAlign(VAlign_Top) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(1.0f) [ SearchBoxRef ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("CreateNewWorldBookmak", "Create a new world bookmark")) .OnClicked(this, &SWorldBookmarkBrowser::OnCreateNewWorldBookmarkClicked) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FWorldBookmarkStyle::Get().GetBrush("WorldBookmark.CreateBookmark")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") .OnGetMenuContent(this, &SWorldBookmarkBrowser::GetSettingsMenuContent) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ] ] + SVerticalBox::Slot() [ BookmarksView.ToSharedRef() ] ] // Details Property View + SSplitter::Slot() [ SAssignNew(DetailsBox, SVerticalBox) ] ]
218 Записывает в Commands значение MakeShareable(new FUICommandList())
220 Вызывает Commands->MapAction(FGlobalEditorCommonCommands::Get().FindInContentBrowser, FExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::FindSelectedItemInContentBrowser), FCanExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::IsValidItemSelected))
224 Вызывает Commands->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::RequestRenameSelectedItem), FCanExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::CanRenameOrDeleteSelectedItem))
228 Вызывает Commands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::DeleteSelectedItem), FCanExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::CanRenameOrDeleteSelectedItem))
232 Вызывает Commands->MapAction(FWorldBookmarkCommands::Get().LoadBookmark, FExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::LoadSelectedBookmark), FCanExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::CanExecuteBookmarkAction))
236 Вызывает Commands->MapAction(FWorldBookmarkCommands::Get().UpdateBookmark, FExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::UpdateSelectedBookmark), FCanExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::CanExecuteBookmarkAction))
240 Вызывает Commands->MapAction(FWorldBookmarkCommands::Get().AddToFavorite, FExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::AddSelectedBookmarkToFavorites), FCanExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::IsValidBookmarkSelected), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SWorldBookmarkBrowser::IsSelectedBookmarkNotFavorite))
246 Вызывает Commands->MapAction(FWorldBookmarkCommands::Get().RemoveFromFavorite, FExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::RemoveSelectedBookmarkFromFavorites), FCanExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::IsValidBookmarkSelected), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SWorldBookmarkBrowser::IsSelectedBookmarkFavorite))
252 Вызывает Commands->MapAction(FWorldBookmarkCommands::Get().PlayFromLocation, FExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::PlayFromSelectedBookmarkLocation), FCanExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::CanGoToSelectedBookmarkLocation))
256 Вызывает Commands->MapAction(FWorldBookmarkCommands::Get().MoveCameraToLocation, FExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::GoToSelectedBookmarkLocation), FCanExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::CanGoToSelectedBookmarkLocation))
260 Вызывает Commands->MapAction(FWorldBookmarkCommands::Get().MoveBookmarkToNewFolder, FExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::MoveSelectedBookmarkToNewFolder), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this]() { return GetSelectedBookmark() != nullptr; }))
266 Вызывает Commands->MapAction(FWorldBookmarkCommands::Get().CreateBookmarkInFolder, FExecuteAction::CreateSP(this, &SWorldBookmarkBrowser::CreateBookmarkInSelectedFolder), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this]() { return GetSelectedTreeItem() != nullptr; }))
272 Вызывает UpdateDetailsView(/*InSelectedWorldBookmark=*/nullptr)
274 Вызывает RefreshItems(/*bForceRefresh=*/true)
276 Вызывает RecreateColumns()
```

<a id="sym-1147210"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Construct::__anon0fb4b0580102

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 124 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Construct::__anon0fb4b0580102()
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [this]
125 Вызывает UWorldBookmarkBrowserSettings::SetHiddenColumns(BookmarksView->GetHeaderRow()->GetHiddenColumnIds())
```

<a id="sym-1147211"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Construct::__anon0fb4b0580202

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 264 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Construct::__anon0fb4b0580202()
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [this]
264 Возвращает GetSelectedBookmark() != nullptr
```

<a id="sym-1147212"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Construct::__anon0fb4b0580302

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 270 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Construct::__anon0fb4b0580302()
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — [this]
270 Возвращает GetSelectedTreeItem() != nullptr
```

<a id="sym-1147213"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RecreateColumns

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 279 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RecreateColumns()
```

AST · строки 279–366

```
281 Вызывает HeaderRow->ClearColumns()
283 Объявляет — auto HeaderRowColumn = [this](const Columns::FColumnDefinition& InColumn) -> SHeaderRow::FColumn::FArguments { return SHeaderRow::Column(InColumn.Id) .SortMode(this, &SWorldBookmarkBrowser::GetColumnSortMode, InColumn.Id) .SortPriority(this, &SWorldBookmarkBrowser::GetColumnSortPriority, InColumn.Id) .OnSort(this, &SWorldBookmarkBrowser::OnColumnSortChanged) .DefaultLabel(InColumn.DisplayText) .DefaultTooltip(InColumn.ToolTipText); };
293 Объявляет — auto HeaderRowIconColumn = [this, &HeaderRowColumn](const Columns::FColumnDefinition& InColumn)->SHeaderRow::FColumn::FArguments { return HeaderRowColumn(InColumn) .FixedWidth(24.f) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .HeaderContentPadding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)); };
306 Объявляет — SHeaderRow::FColumn::FArguments FavoriteColumn = HeaderRowIconColumn(Columns::Favorite) [ CreateIconWidget(GetFavoriteWorldBookmarkIcon(true)) ];
313 Объявляет — SHeaderRow::FColumn::FArguments RecentlyUsedColumn = HeaderRowIconColumn(Columns::RecentlyUsed) [ CreateIconWidget(GetRecentlyUsedWorldBookmarkIcon()) ];
320 Объявляет — SHeaderRow::FColumn::FArguments LabelColumn = HeaderRowColumn(Columns::Label) .ShouldGenerateWidget(true);
325 Объявляет — SHeaderRow::FColumn::FArguments WorldColumn = HeaderRowColumn(Columns::World) .FillWidth(0.65f);
330 Объявляет — SHeaderRow::FColumn::FArguments CategoryColumn = HeaderRowIconColumn(Columns::Category) [ SNew(SColorBlock) .Color(FStyleColors::Foreground.GetSpecifiedColor()) .CornerRadius(FVector4(4.0f, 4.0f, 4.0f, 4.0f)) .IsEnabled(false) .Size(FVector2D(14,14)) ];
341 Если (UWorldBookmarkBrowserSettings::IsViewMode(EWorldBookmarkBrowserViewMode::TreeView))
343   Вызывает HeaderRow->AddColumn(LabelColumn)
344   Вызывает HeaderRow->AddColumn(WorldColumn)
345   Вызывает HeaderRow->AddColumn(CategoryColumn)
346   Вызывает HeaderRow->AddColumn(FavoriteColumn)
347   Вызывает HeaderRow->AddColumn(RecentlyUsedColumn)
349 Иначе
351   Вызывает HeaderRow->AddColumn(FavoriteColumn)
352   Вызывает HeaderRow->AddColumn(RecentlyUsedColumn)
353   Вызывает HeaderRow->AddColumn(CategoryColumn)
354   Вызывает HeaderRow->AddColumn(LabelColumn)
355   Вызывает HeaderRow->AddColumn(WorldColumn)
359 Объявляет — const TArray<FName>& HiddenColumnsIds = UWorldBookmarkBrowserSettings::GetHiddenColumns();
360 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRow->GetColumns())
362   Объявляет — SHeaderRow::FColumn& Col = const_cast<SHeaderRow::FColumn&>(Column);
363   Записывает в Col.bIsVisible значение !HiddenColumnsIds.Contains(Column.ColumnId)
365 Вызывает HeaderRow->RefreshColumns()
```

<a id="sym-1147214"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RecreateColumns::__anon0fb4b0580402

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 284 · function

```
SHeaderRow::FColumn::FArguments UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RecreateColumns::__anon0fb4b0580402(const Columns::FColumnDefinition& InColumn)
```

Лямбда AST · строки 284–291

```
283 Захват лямбды — [this]
285 Возвращает SHeaderRow::Column(InColumn.Id) .SortMode(this, &SWorldBookmarkBrowser::GetColumnSortMode, InColumn.Id) .SortPriority(this, &SWorldBookmarkBrowser::GetColumnSortPriority, InColumn.Id) .OnSort(this, &SWorldBookmarkBrowser::OnColumnSortChanged) .DefaultLabel(InColumn.DisplayText) .DefaultTooltip(InColumn.ToolTipText)
```

<a id="sym-1147215"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RecreateColumns::__anon0fb4b0580502

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 294 · function

```
SHeaderRow::FColumn::FArguments UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RecreateColumns::__anon0fb4b0580502(const Columns::FColumnDefinition& InColumn)
```

Лямбда AST · строки 294–302

```
293 Захват лямбды — [this, &HeaderRowColumn]
295 Возвращает HeaderRowColumn(InColumn) .FixedWidth(24.f) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .HeaderContentPadding(FMargin(4.0f, 0.0f, 0.0f, 0.0f))
```

<a id="sym-1147216"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSettingsMenuContent

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 368 · function

```
TSharedRef<SWidget> UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSettingsMenuContent()
```

AST · строки 368–478

```
370 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
373 Вызывает MenuBuilder.BeginSection(TEXT("SettingsMenuSection_ViewType"), LOCTEXT("SettingsMenuSection_ViewType", "View Type"))
376 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Settings_ViewType_ListView", "List"), LOCTEXT("Settings_ViewType_ListView_Tooltip", "View bookmarks as a list"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&UWorldBookmarkBrowserSettings::SetViewMode, EWorldBookmarkBrowserViewMode::ListView), FCanExecuteAction(), FIsActionChecked::CreateStatic(&UWorldBookmarkBrowserSettings::IsViewMode, EWorldBookmarkBrowserViewMode::ListView) ), NAME_None, EUserInterfaceActionType::RadioButton )
390 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Settings_ViewType_TreeView", "Tree"), LOCTEXT("Settings_ViewType_TreeView_Tooltip", "View bookmarks as a tree based on the asset path"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&UWorldBookmarkBrowserSettings::SetViewMode, EWorldBookmarkBrowserViewMode::TreeView), FCanExecuteAction(), FIsActionChecked::CreateStatic(&UWorldBookmarkBrowserSettings::IsViewMode, EWorldBookmarkBrowserViewMode::TreeView) ), NAME_None, EUserInterfaceActionType::RadioButton )
403 Вызывает MenuBuilder.EndSection()
406 Вызывает MenuBuilder.BeginSection(TEXT("SettingsMenuSection_Show"), LOCTEXT("SettingsMenuSection_Show", "Show"))
409 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Settings_ShowOnlyForCurrentWorld", "Show Only For Current World"), LOCTEXT("Settings_ShowOnlyForCurrentWorld_Tooltip", "Displays only bookmarks that are bound to the current world"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&UWorldBookmarkBrowserSettings::ToggleShowOnlyBookmarksForCurrentWorld), FCanExecuteAction(), FIsActionChecked::CreateStatic(&UWorldBookmarkBrowserSettings::GetShowOnlyBookmarksForCurrentWorld) ), NAME_None, EUserInterfaceActionType::ToggleButton )
423 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Settings_ShowOnlyUncontrolledBookmarks", "Show Only Uncontrolled Bookmarks"), LOCTEXT("Settings_ShowOnlyUncontrolledBookmarks_Tooltip", "Displays only local bookmarks that are kept in an uncontrolled changelist"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&UWorldBookmarkBrowserSettings::ToggleShowOnlyUncontrolledBookmarks), FCanExecuteAction(), FIsActionChecked::CreateStatic(&UWorldBookmarkBrowserSettings::GetShowOnlyUncontrolledBookmarks) ), NAME_None, EUserInterfaceActionType::ToggleButton )
437 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Settings_ShowOnlyFavoriteBookmarks", "Show Only Favorite Bookmarks"), LOCTEXT("Settings_ShowOnlyFavoriteBookmarks_Tooltip", "Displays only bookmarks that were flagged as favorite"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&UWorldBookmarkBrowserSettings::ToggleShowOnlyFavoriteBookmarks), FCanExecuteAction(), FIsActionChecked::CreateStatic(&UWorldBookmarkBrowserSettings::GetShowOnlyFavoriteBookmarks) ), NAME_None, EUserInterfaceActionType::ToggleButton )
451 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Settings_ShowOnlyLastRecentlyUsedBookmarks", "Show Only Last Recently Used Bookmarks"), LOCTEXT("Settings_ShowOnlyLastRecentlyUsedBookmarks_Tooltip", "Displays only bookmarks that were recently used"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&UWorldBookmarkBrowserSettings::ToggleShowOnlyLastRecentlyUsedBookmarks), FCanExecuteAction(), FIsActionChecked::CreateStatic(&UWorldBookmarkBrowserSettings::GetShowOnlyLastRecentlyUsedBookmarks) ), NAME_None, EUserInterfaceActionType::ToggleButton )
465 Объявляет — TSharedRef<SSpinBox<int32>> Slider = SNew(SSpinBox<int32>) .MinValue(0) .MaxValue(10) .ToolTipText(LOCTEXT("Settings_MaxLastRecentlyUsedItems_Tooltip", "Maximum number of last recently used items to display")) .Value_Static(&UWorldBookmarkBrowserSettings::GetMaxLastRecentlyUsedItems) .OnValueChanged_Static(UWorldBookmarkBrowserSettings::SetMaxLastRecentlyUsedItems);
472 Объявляет — const bool bNoIndent = true;
473 Вызывает MenuBuilder.AddWidget(Slider, LOCTEXT("Settings_MaxLastRecentlyUsedItems", "Last recently used items"), bNoIndent)
475 Вызывает MenuBuilder.EndSection()
477 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1147217"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnKeyDown

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 480 · function

```
FReply UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 480–493

```
482 Объявляет — bool bIsRenamingItem = false;
483 Если (FTreeItemPtr SelectedTreeItem = GetSelectedTreeItem())
485   Записывает в bIsRenamingItem значение SelectedTreeItem->bInEditingMode
488 Если (bIsRenamingItem || Commands->ProcessCommandBindings(InKeyEvent))
490   Возвращает FReply::Handled()
492 Возвращает FReply::Unhandled()
```

<a id="sym-1147218"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 495 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems(bool bForceRefresh)
```

AST · строки 495–695

```
498 Если (!bIsInTick && !bForceRefresh)
500   Записывает в bPendingRefresh значение true
501   Завершает вызов без значения
504 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
505 Объявляет — TArray<FAssetData> AssetsData;
506 Объявляет — const bool bSearchSubClasses = true;
507 Вызывает AssetRegistry.GetAssetsByClass(UWorldBookmark::StaticClass()->GetClassPathName(), AssetsData, bSearchSubClasses)
509 Объявляет — UWorldBookmark* PreviousSelection = GetSelectedBookmark();
511 Объявляет — FSoftObjectPath CurrentWorldPath = FSoftObjectPath(GetCurrentWorld());
513 Объявляет — TArray<FUncontrolledChangelistStateRef> UncontrolledChangelistsStates;
514 Если (UWorldBookmarkBrowserSettings::GetShowOnlyUncontrolledBookmarks())
516   Записывает в UncontrolledChangelistsStates значение FUncontrolledChangelistsModule::Get().GetChangelistStates()
520 Объявляет — auto FilterForCurrentWorld = [&CurrentWorldPath](const FAssetData& AssetData) { if (UWorldBookmarkBrowserSettings::GetShowOnlyBookmarksForCurrentWorld()) { static const FName NAME_BookmarkWorld(TEXT("WorldName")); FString WorldAssetName; if (!AssetData.GetTagValue(NAME_BookmarkWorld, WorldAssetName)) { return false; } FSoftObjectPath WorldAssetPath = FSoftObjectPath(WorldAssetName); UAssetRegistryHelpers::FixupRedirectedAssetPath(WorldAssetPath); if (CurrentWorldPath != WorldAssetPath) { return false; } } return true; };
544 Объявляет — auto FilterUncontrolledBookmarks = [&UncontrolledChangelistsStates](const FAssetData& AssetData) { if (UWorldBookmarkBrowserSettings::GetShowOnlyUncontrolledBookmarks()) { const FString BookmarkFileName = USourceControlHelpers::PackageFilename(AssetData.PackageName.ToString()); bool bIsUncontrolledFile = false; for (const FUncontrolledChangelistStateRef& UncontrolledChangelistState : UncontrolledChangelistsStates) { if (UncontrolledChangelistState->GetFilenames().Contains(BookmarkFileName)) { bIsUncontrolledFile = true; break; } } if (!bIsUncontrolledFile) { return false; } } return true; };
570 Объявляет — auto FilterFavoriteBookmarks = [](const FAssetData& AssetData) { if (UWorldBookmarkBrowserSettings::GetShowOnlyFavoriteBookmarks()) { UWorldBookmark* WorldBookmark = Cast<UWorldBookmark>(AssetData.GetAsset()); if (!WorldBookmark->GetIsUserFavorite()) { return false; } } return true; };
585 Объявляет — auto FilterLRUBookmarks = [](const FAssetData& AssetData) { if (UWorldBookmarkBrowserSettings::GetShowOnlyLastRecentlyUsedBookmarks()) { UWorldBookmark* WorldBookmark = Cast<UWorldBookmark>(AssetData.GetAsset()); if (WorldBookmark->GetUserLastLoadedTimeStampUTC() == FDateTime::MinValue()) { return false; } } return true; };
600 Объявляет — auto FilterSearch = [this](const FAssetData& AssetData) { if (!CurrentSearchString.IsEmpty() && !AssetData.AssetName.ToString().Contains(CurrentSearchString.ToString())) { return false; } return true; };
610 Операция — using FAssetDataFilterPredicate = TFunction<bool(const FAssetData&)>;
611 Объявляет — TArray<FAssetDataFilterPredicate> AssetFiltering = { FilterForCurrentWorld, FilterUncontrolledBookmarks, FilterFavoriteBookmarks, FilterLRUBookmarks, FilterSearch };
621 Вызывает AssetsData.RemoveAllSwap([&AssetFiltering](const FAssetData& AssetData) { // Remove the element if any of the filter return false. return Algo::AnyOf(AssetFiltering, [&AssetData](const FAssetDataFilterPredicate& Pred) { return !Pred(AssetData); }); })
631 Если (UWorldBookmarkBrowserSettings::GetShowOnlyLastRecentlyUsedBookmarks() && AssetsData.Num() > UWorldBookmarkBrowserSettings::GetMaxLastRecentlyUsedItems())
634   Вызывает AssetsData.Sort([](const FAssetData& AssetA, const FAssetData& AssetB) { UWorldBookmark* WorldBookmarkA = Cast<UWorldBookmark>(AssetA.GetAsset()); UWorldBookmark* WorldBookmarkB = Cast<UWorldBookmark>(AssetB.GetAsset()); return WorldBookmarkA->GetUserLastLoadedTimeStampUTC() > WorldBookmarkB->GetUserLastLoadedTimeStampUTC(); })
640   Вызывает AssetsData.SetNum(UWorldBookmarkBrowserSettings::GetMaxLastRecentlyUsedItems())
644 Вызывает TreeRoot->ClearBookmarkItems()
646 Вызывает BookmarkTreeItems.Reset()
648 Перебор — for (const FAssetData& AssetData : AssetsData)
650   Объявляет — FWorldBookmarkTreeItemPtr WorldBookmarkTreeItem = MakeShared<FWorldBookmarkTreeItem>(AssetData);
651   Вызывает BookmarkTreeItems.Emplace(AssetData.PackageName, WorldBookmarkTreeItem)
654   Если (UWorldBookmarkBrowserSettings::GetViewMode() == EWorldBookmarkBrowserViewMode::ListView)
656     Вызывает TreeRoot->AddChild(WorldBookmarkTreeItem)
658   Иначе
660     Объявляет — FString PackagePath = AssetData.PackagePath.ToString();
663     Объявляет — const FStringView MountPoint = FPathViews::GetMountPointNameFromPath(PackagePath);
666     Объявляет — UContentBrowserDataSubsystem* ContentBrowserDataSubsystem = IContentBrowserDataModule::Get().GetSubsystem();
667     Объявляет — FName VirtualPathName;
668     Вызывает ContentBrowserDataSubsystem->ConvertInternalPathToVirtual(FString("/") + MountPoint, VirtualPathName)
671     Объявляет — FFolderTreeItemPtr MountPointFolder = TreeRoot->CreateMountPoint(VirtualPathName.ToString(), FString(MountPoint));
672     Объявляет — FString VirtualAssetPath = PackagePath.RightChop(MountPoint.Len() + 1);
675     Объявляет — FFolderTreeItemPtr FolderTreeItem = MountPointFolder->CreatePath(VirtualAssetPath);
676     Вызывает FolderTreeItem->AddChild(WorldBookmarkTreeItem)
681 Вызывает TreeRoot->ClearEmptyFolders()
683 Вызывает SortItems()
685 Если (bExpandAllItemsOnNextRefresh || bForceRefresh)
687   Вызывает SetItemExpansionRecursive(TreeRoot, true)
691 Вызывает SetSelectedBookmark(PreviousSelection)
693 Записывает в bPendingRefresh значение false
694 Записывает в bExpandAllItemsOnNextRefresh значение false
```

<a id="sym-1147219"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580602

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 521 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580602(const FAssetData& AssetData)
```

Лямбда AST · строки 521–541

```
520 Захват лямбды — [&CurrentWorldPath]
522 Если (UWorldBookmarkBrowserSettings::GetShowOnlyBookmarksForCurrentWorld())
524   Объявляет — static const FName NAME_BookmarkWorld(TEXT("WorldName"));
526   Объявляет — FString WorldAssetName;
527   Если (!AssetData.GetTagValue(NAME_BookmarkWorld, WorldAssetName))
529     Возвращает false
532   Объявляет — FSoftObjectPath WorldAssetPath = FSoftObjectPath(WorldAssetName);
533   Вызывает UAssetRegistryHelpers::FixupRedirectedAssetPath(WorldAssetPath)
534   Если (CurrentWorldPath != WorldAssetPath)
536     Возвращает false
540 Возвращает true
```

<a id="sym-1147220"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580702

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 545 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580702(const FAssetData& AssetData)
```

Лямбда AST · строки 545–567

```
544 Захват лямбды — [&UncontrolledChangelistsStates]
546 Если (UWorldBookmarkBrowserSettings::GetShowOnlyUncontrolledBookmarks())
548   Объявляет — const FString BookmarkFileName = USourceControlHelpers::PackageFilename(AssetData.PackageName.ToString());
549   Объявляет — bool bIsUncontrolledFile = false;
551   Перебор — for (const FUncontrolledChangelistStateRef& UncontrolledChangelistState : UncontrolledChangelistsStates)
553     Если (UncontrolledChangelistState->GetFilenames().Contains(BookmarkFileName))
555       Записывает в bIsUncontrolledFile значение true
556       Выходит из ближайшего цикла или switch — break;
560   Если (!bIsUncontrolledFile)
562     Возвращает false
566 Возвращает true
```

<a id="sym-1147221"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580802

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 571 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580802(const FAssetData& AssetData)
```

Лямбда AST · строки 571–582

```
570 Захват лямбды — []
572 Если (UWorldBookmarkBrowserSettings::GetShowOnlyFavoriteBookmarks())
574   Объявляет — UWorldBookmark* WorldBookmark = Cast<UWorldBookmark>(AssetData.GetAsset());
575   Если (!WorldBookmark->GetIsUserFavorite())
577     Возвращает false
581 Возвращает true
```

<a id="sym-1147222"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580902

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 586 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580902(const FAssetData& AssetData)
```

Лямбда AST · строки 586–597

```
585 Захват лямбды — []
587 Если (UWorldBookmarkBrowserSettings::GetShowOnlyLastRecentlyUsedBookmarks())
589   Объявляет — UWorldBookmark* WorldBookmark = Cast<UWorldBookmark>(AssetData.GetAsset());
590   Если (WorldBookmark->GetUserLastLoadedTimeStampUTC() == FDateTime::MinValue())
592     Возвращает false
596 Возвращает true
```

<a id="sym-1147223"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580a02

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 601 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580a02(const FAssetData& AssetData)
```

Лямбда AST · строки 601–608

```
600 Захват лямбды — [this]
602 Если (!CurrentSearchString.IsEmpty() && !AssetData.AssetName.ToString().Contains(CurrentSearchString.ToString()))
604   Возвращает false
607 Возвращает true
```

<a id="sym-1147224"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580b02

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 622 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580b02(const FAssetData& AssetData)
```

Лямбда AST · строки 622–628

```
621 Захват лямбды — [&AssetFiltering]
624 Возвращает Algo::AnyOf(AssetFiltering, [&AssetData](const FAssetDataFilterPredicate& Pred) { return !Pred(AssetData); })
```

<a id="sym-1147225"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580b02::__anon0fb4b0580c02

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 625 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580b02::__anon0fb4b0580c02(const FAssetDataFilterPredicate& Pred)
```

Лямбда AST · строки 625–627

```
624 Захват лямбды — [&AssetData]
626 Возвращает !Pred(AssetData)
```

<a id="sym-1147226"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580d02

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 635 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems::__anon0fb4b0580d02(const FAssetData& AssetA, const FAssetData& AssetB)
```

Лямбда AST · строки 635–639

```
634 Захват лямбды — []
636 Объявляет — UWorldBookmark* WorldBookmarkA = Cast<UWorldBookmark>(AssetA.GetAsset());
637 Объявляет — UWorldBookmark* WorldBookmarkB = Cast<UWorldBookmark>(AssetB.GetAsset());
638 Возвращает WorldBookmarkA->GetUserLastLoadedTimeStampUTC() > WorldBookmarkB->GetUserLastLoadedTimeStampUTC()
```

<a id="sym-1147227"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 697 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems()
```

AST · строки 697–789

```
699 Объявляет — auto CompareFolderTreeItems = [this](const FFolderTreeItem* A, const FFolderTreeItem* B) -> bool { const bool bReverseSort = (ColumnsSortingParams[EColumnSortPriority::Primary].Key == Columns::Label.Id && ColumnsSortingParams[EColumnSortPriority::Primary].Value == EColumnSortMode::Descending) || (ColumnsSortingParams[EColumnSortPriority::Secondary].Key == Columns::Label.Id && ColumnsSortingParams[EColumnSortPriority::Secondary].Value == EColumnSortMode::Descending); return bReverseSort ? B->GetName().LexicalLess(A->GetName()) : A->GetName().LexicalLess(B->GetName()); };
707 Объявляет — auto CompareWorldBookmarkTreeItems = [this](const FWorldBookmarkTreeItem* A, const FWorldBookmarkTreeItem* B) -> bool { auto CompareItems = [&](const TPair<FName, EColumnSortMode::Type>& SortOrder) -> int32 { auto ApplySortMode = [&](int32 SortResult) { return SortOrder.Value == EColumnSortMode::Ascending ? SortResult : -SortResult; }; UWorldBookmark* WorldBookmarkA = Cast<UWorldBookmark>(A->BookmarkAsset.GetAsset()); UWorldBookmark* WorldBookmarkB = Cast<UWorldBookmark>(B->BookmarkAsset.GetAsset()); if (!WorldBookmarkA || !WorldBookmarkB) { return WorldBookmarkA ? -1 : 0; } if (SortOrder.Key == Columns::Favorite.Id) { return ApplySortMode(WorldBookmarkA->GetIsUserFavorite() == WorldBookmarkB->GetIsUserFavorite() ? 0 : WorldBookmarkA->GetIsUserFavorite() ? -1 : 1); } else if (SortOrder.Key == Columns::RecentlyUsed.Id) { return ApplySortMode(WorldBookmarkA->GetUserLastLoadedTimeStampUTC() == WorldBookmarkB->GetUserLastLoadedTimeStampUTC() ? 0 : WorldBookmarkA->GetUserLastLoadedTimeStampUTC() < WorldBookmarkB->GetUserLastLoadedTimeStampUTC() ? -1 : 1); } else if (SortOrder.Key == Columns::Label.Id) { return ApplySortMode(WorldBookmarkA->GetName() == WorldBookmarkB->GetName() ? 0 : WorldBookmarkA->GetName() < WorldBookmarkB->GetName() ? -1 : 1); } else if (SortOrder.Key == Columns::World.Id) { return ApplySortMode(A->GetBookmarkWorld().GetAssetName() == B->GetBookmarkWorld().GetAssetName() ? 0 : A->GetBookmarkWorld().GetAssetName() < B->GetBookmarkWorld().GetAssetName() ? -1 : 1); } else if (SortOrder.Key == Columns::Category.Id) { return ApplySortMode(WorldBookmarkA->GetBookmarkCategory().Name == WorldBookmarkB->GetBookmarkCategory().Name ? 0 : WorldBookmarkA->GetBookmarkCategory() < WorldBookmarkB->GetBookmarkCategory() ? -1 : 1); } checkf(false, TEXT("Unsupported sort order: %s"), *SortOrder.Key.ToString()); return 0; }; // Primary Sort int32 PrimarySortOrder = CompareItems(ColumnsSortingParams[EColumnSortPriority::Primary]); if (PrimarySortOrder != 0) { return PrimarySortOrder < 0; } // Secondary Sort int32 SecondarySortOrder = CompareItems(ColumnsSortingParams[EColumnSortPriority::Secondary]); return SecondarySortOrder < 0; };
761 Вызывает TreeRoot->Sort([this, &CompareWorldBookmarkTreeItems, &CompareFolderTreeItems](const FTreeItemPtr& LHS, const FTreeItemPtr& RHS) { if (!LHS.IsValid() || !RHS.IsValid()) { return LHS.IsValid(); } if (LHS->IsA<FFolderTreeItem>() != RHS->IsA<FFolderTreeItem>()) { // Folders should always come first return LHS->IsA<FFolderTreeItem>(); } else if (LHS->IsA<FFolderTreeItem>()) { // Sorting two folders return CompareFolderTreeItems(LHS->Cast<FFolderTreeItem>(), RHS->Cast<FFolderTreeItem>()); } else { // Sorting two bookmarks return CompareWorldBookmarkTreeItems(LHS->Cast<FWorldBookmarkTreeItem>(), RHS->Cast<FWorldBookmarkTreeItem>()); } })
785 Если (BookmarksView)
787   Вызывает BookmarksView->RequestListRefresh()
```

<a id="sym-1147228"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems::__anon0fb4b0580e02

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 700 · function

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems::__anon0fb4b0580e02(const FFolderTreeItem* A, const FFolderTreeItem* B)
```

Лямбда AST · строки 700–705

```
699 Захват лямбды — [this]
701 Объявляет — const bool bReverseSort = (ColumnsSortingParams[EColumnSortPriority::Primary].Key == Columns::Label.Id && ColumnsSortingParams[EColumnSortPriority::Primary].Value == EColumnSortMode::Descending) || (ColumnsSortingParams[EColumnSortPriority::Secondary].Key == Columns::Label.Id && ColumnsSortingParams[EColumnSortPriority::Secondary].Value == EColumnSortMode::Descending);
704 Возвращает bReverseSort ? B->GetName().LexicalLess(A->GetName()) : A->GetName().LexicalLess(B->GetName())
```

<a id="sym-1147229"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems::__anon0fb4b0580f02

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 708 · function

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems::__anon0fb4b0580f02(const FWorldBookmarkTreeItem* A, const FWorldBookmarkTreeItem* B)
```

Лямбда AST · строки 708–759

```
707 Захват лямбды — [this]
709 Объявляет — auto CompareItems = [&](const TPair<FName, EColumnSortMode::Type>& SortOrder) -> int32 { auto ApplySortMode = [&](int32 SortResult) { return SortOrder.Value == EColumnSortMode::Ascending ? SortResult : -SortResult; }; UWorldBookmark* WorldBookmarkA = Cast<UWorldBookmark>(A->BookmarkAsset.GetAsset()); UWorldBookmark* WorldBookmarkB = Cast<UWorldBookmark>(B->BookmarkAsset.GetAsset()); if (!WorldBookmarkA || !WorldBookmarkB) { return WorldBookmarkA ? -1 : 0; } if (SortOrder.Key == Columns::Favorite.Id) { return ApplySortMode(WorldBookmarkA->GetIsUserFavorite() == WorldBookmarkB->GetIsUserFavorite() ? 0 : WorldBookmarkA->GetIsUserFavorite() ? -1 : 1); } else if (SortOrder.Key == Columns::RecentlyUsed.Id) { return ApplySortMode(WorldBookmarkA->GetUserLastLoadedTimeStampUTC() == WorldBookmarkB->GetUserLastLoadedTimeStampUTC() ? 0 : WorldBookmarkA->GetUserLastLoadedTimeStampUTC() < WorldBookmarkB->GetUserLastLoadedTimeStampUTC() ? -1 : 1); } else if (SortOrder.Key == Columns::Label.Id) { return ApplySortMode(WorldBookmarkA->GetName() == WorldBookmarkB->GetName() ? 0 : WorldBookmarkA->GetName() < WorldBookmarkB->GetName() ? -1 : 1); } else if (SortOrder.Key == Columns::World.Id) { return ApplySortMode(A->GetBookmarkWorld().GetAssetName() == B->GetBookmarkWorld().GetAssetName() ? 0 : A->GetBookmarkWorld().GetAssetName() < B->GetBookmarkWorld().GetAssetName() ? -1 : 1); } else if (SortOrder.Key == Columns::Category.Id) { return ApplySortMode(WorldBookmarkA->GetBookmarkCategory().Name == WorldBookmarkB->GetBookmarkCategory().Name ? 0 : WorldBookmarkA->GetBookmarkCategory() < WorldBookmarkB->GetBookmarkCategory() ? -1 : 1); } checkf(false, TEXT("Unsupported sort order: %s"), *SortOrder.Key.ToString()); return 0; };
750 Объявляет — int32 PrimarySortOrder = CompareItems(ColumnsSortingParams[EColumnSortPriority::Primary]);
751 Если (PrimarySortOrder != 0)
753   Возвращает PrimarySortOrder < 0
757 Объявляет — int32 SecondarySortOrder = CompareItems(ColumnsSortingParams[EColumnSortPriority::Secondary]);
758 Возвращает SecondarySortOrder < 0
```

<a id="sym-1147230"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems::__anon0fb4b0580f02::__anon0fb4b0581002

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 710 · function

```
int32 UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems::__anon0fb4b0580f02::__anon0fb4b0581002(const TPair<FName, EColumnSortMode::Type>& SortOrder)
```

Лямбда AST · строки 710–747

```
709 Захват лямбды — [&]
711 Объявляет — auto ApplySortMode = [&](int32 SortResult) { return SortOrder.Value == EColumnSortMode::Ascending ? SortResult : -SortResult; };
716 Объявляет — UWorldBookmark* WorldBookmarkA = Cast<UWorldBookmark>(A->BookmarkAsset.GetAsset());
717 Объявляет — UWorldBookmark* WorldBookmarkB = Cast<UWorldBookmark>(B->BookmarkAsset.GetAsset());
719 Если (!WorldBookmarkA || !WorldBookmarkB)
721   Возвращает WorldBookmarkA ? -1 : 0
724 Если (SortOrder.Key == Columns::Favorite.Id)
726   Возвращает ApplySortMode(WorldBookmarkA->GetIsUserFavorite() == WorldBookmarkB->GetIsUserFavorite() ? 0 : WorldBookmarkA->GetIsUserFavorite() ? -1 : 1)
728 Иначе
728   Если (SortOrder.Key == Columns::RecentlyUsed.Id)
730     Возвращает ApplySortMode(WorldBookmarkA->GetUserLastLoadedTimeStampUTC() == WorldBookmarkB->GetUserLastLoadedTimeStampUTC() ? 0 : WorldBookmarkA->GetUserLastLoadedTimeStampUTC() < WorldBookmarkB->GetUserLastLoadedTimeStampUTC() ? -1 : 1)
732   Иначе
732     Если (SortOrder.Key == Columns::Label.Id)
734       Возвращает ApplySortMode(WorldBookmarkA->GetName() == WorldBookmarkB->GetName() ? 0 : WorldBookmarkA->GetName() < WorldBookmarkB->GetName() ? -1 : 1)
736     Иначе
736       Если (SortOrder.Key == Columns::World.Id)
738         Возвращает ApplySortMode(A->GetBookmarkWorld().GetAssetName() == B->GetBookmarkWorld().GetAssetName() ? 0 : A->GetBookmarkWorld().GetAssetName() < B->GetBookmarkWorld().GetAssetName() ? -1 : 1)
740       Иначе
740         Если (SortOrder.Key == Columns::Category.Id)
742           Возвращает ApplySortMode(WorldBookmarkA->GetBookmarkCategory().Name == WorldBookmarkB->GetBookmarkCategory().Name ? 0 : WorldBookmarkA->GetBookmarkCategory() < WorldBookmarkB->GetBookmarkCategory() ? -1 : 1)
745 Вызывает checkf(false, TEXT("Unsupported sort order: %s"), *SortOrder.Key.ToString())
746 Возвращает 0
```

<a id="sym-1147231"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems::__anon0fb4b0580f02::__anon0fb4b0581002::__anon0fb4b0581102

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 712 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems::__anon0fb4b0580f02::__anon0fb4b0581002::__anon0fb4b0581102(int32 SortResult)
```

Лямбда AST · строки 712–714

```
711 Захват лямбды — [&]
713 Возвращает SortOrder.Value == EColumnSortMode::Ascending ? SortResult : -SortResult
```

<a id="sym-1147232"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems::__anon0fb4b0581202

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 762 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems::__anon0fb4b0581202(const FTreeItemPtr& LHS, const FTreeItemPtr& RHS)
```

Лямбда AST · строки 762–783

```
761 Захват лямбды — [this, &CompareWorldBookmarkTreeItems, &CompareFolderTreeItems]
763 Если (!LHS.IsValid() || !RHS.IsValid())
765   Возвращает LHS.IsValid()
768 Если (LHS->IsA<FFolderTreeItem>() != RHS->IsA<FFolderTreeItem>())
771   Возвращает LHS->IsA<FFolderTreeItem>()
773 Иначе
773   Если (LHS->IsA<FFolderTreeItem>())
776     Возвращает CompareFolderTreeItems(LHS->Cast<FFolderTreeItem>(), RHS->Cast<FFolderTreeItem>())
778   Иначе
781     Возвращает CompareWorldBookmarkTreeItems(LHS->Cast<FWorldBookmarkTreeItem>(), RHS->Cast<FWorldBookmarkTreeItem>())
```

<a id="sym-1147233"></a>

## UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetBookmarkWorld

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 791 · function

```
const FSoftObjectPath & UE::WorldBookmark::Browser::FWorldBookmarkTreeItem::GetBookmarkWorld() const
```

Границы Ctags · строки 791–799

```
793 Если (CachedBookmarkWorld.IsNull())
795   Записывает в CachedBookmarkWorld значение UWorldBookmark::GetWorldFromAssetData(BookmarkAsset)
798 Возвращает CachedBookmarkWorld
```

<a id="sym-1147234"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnGetChildren

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 801 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnGetChildren(FTreeItemPtr InItem,TArray<FTreeItemPtr> & OutChildren)
```

AST · строки 801–807

```
803 Если (FFolderTreeItem* FolderTreeItem = InItem->Cast<FFolderTreeItem>())
805   Записывает в OutChildren значение FolderTreeItem->GetChildren()
```

<a id="sym-1147235"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnGenerateRow

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 809 · function

```
TSharedRef<ITableRow> UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnGenerateRow(FTreeItemPtr InTreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 809–821

```
811 Если (InTreeItem->IsA<FWorldBookmarkTreeItem>())
813   Возвращает SNew(FWorldBookmarkTableRow, OwnerTable, StaticCastSharedPtr<FWorldBookmarkTreeItem>(InTreeItem).ToSharedRef())
815 Иначе
815   Если (InTreeItem->IsA<FFolderTreeItem>())
817     Возвращает SNew(FFolderTableRow, OwnerTable, StaticCastSharedPtr<FFolderTreeItem>(InTreeItem).ToSharedRef())
820 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable)
```

<a id="sym-1147236"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnSelectionChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 823 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnSelectionChanged(FTreeItemPtr InTreeItem,ESelectInfo::Type SelectionType)
```

AST · строки 823–828

```
825 Объявляет — UWorldBookmark* SelectedWorldBookmark = GetSelectedBookmark();
826 Вызывает PropertyView->SetObject(SelectedWorldBookmark)
827 Вызывает UpdateDetailsView(SelectedWorldBookmark)
```

<a id="sym-1147237"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnMouseButtonDoubleClicked

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 830 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnMouseButtonDoubleClicked(FTreeItemPtr InTreeItem)
```

AST · строки 830–844

```
832 Если (UWorldBookmark* WorldBookmark = GetSelectedBookmark())
834   Если (!AskForWorldChangeConfirmation(WorldBookmark))
836     Завершает вызов без значения
839   Вызывает WorldBookmark->Load()
842   Вызывает RefreshItems()
```

<a id="sym-1147238"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnCreateNewWorldBookmarkClicked

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 846 · function

```
FReply UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnCreateNewWorldBookmarkClicked()
```

AST · строки 846–866

```
848 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
849 Объявляет — UWorldBookmarkFactory* Factory = NewObject<UWorldBookmarkFactory>();
852 Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAssetWithDialog(UWorldBookmark::StaticClass(), Factory);
853 Если (UWorldBookmark* NewWorldBookmark = Cast<UWorldBookmark>(NewAsset))
856   Вызывает GEditor->SyncBrowserToObject(NewWorldBookmark)
859   Вызывает RefreshItems(/*bForceRefresh=*/true)
862   Вызывает SetSelectedBookmark(NewWorldBookmark)
865 Возвращает FReply::Handled()
```

<a id="sym-1147239"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnSearchBoxTextChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 868 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnSearchBoxTextChanged(const FText & InSearchText)
```

AST · строки 868–876

```
870 Если (!CurrentSearchString.EqualTo(InSearchText))
872   Записывает в CurrentSearchString значение InSearchText
873   Записывает в bExpandAllItemsOnNextRefresh значение true
874   Вызывает RefreshItems()
```

<a id="sym-1147240"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetColumnSortMode

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 878 · function

```
EColumnSortMode::Type UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetColumnSortMode(const FName InColumnId) const
```

AST · строки 878–891

```
880 Если (ColumnsSortingParams[EColumnSortPriority::Primary].Key == InColumnId)
882   Возвращает ColumnsSortingParams[EColumnSortPriority::Primary].Value
885 Если (ColumnsSortingParams[EColumnSortPriority::Secondary].Key == InColumnId)
887   Возвращает ColumnsSortingParams[EColumnSortPriority::Secondary].Value
890 Возвращает EColumnSortMode::None
```

<a id="sym-1147241"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetColumnSortPriority

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 893 · function

```
EColumnSortPriority::Type UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetColumnSortPriority(const FName InColumnId) const
```

AST · строки 893–906

```
895 Если (ColumnsSortingParams[EColumnSortPriority::Primary].Key == InColumnId)
897   Возвращает EColumnSortPriority::Primary
900 Если (ColumnsSortingParams[EColumnSortPriority::Secondary].Key == InColumnId)
902   Возвращает EColumnSortPriority::Secondary
905 Возвращает EColumnSortPriority::None
```

<a id="sym-1147242"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnColumnSortChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 908 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnColumnSortChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 908–914

```
910 Записывает в ColumnsSortingParams[InSortPriority].Key значение InColumnId
911 Записывает в ColumnsSortingParams[InSortPriority].Value значение InSortMode
913 Вызывает SortItems()
```

<a id="sym-1147243"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnContextMenuOpening

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 916 · function

```
TSharedPtr<SWidget> UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnContextMenuOpening()
```

AST · строки 916–974

```
918 Объявляет — FMenuBuilder MenuBuilder(true, Commands);
920 Объявляет — FTreeItemPtr SelectedItem = GetSelectedTreeItem();
921 Объявляет — FWorldBookmarkTreeItem* BookmarkTreeItem = SelectedItem.IsValid() ? SelectedItem->Cast<FWorldBookmarkTreeItem>() : nullptr;
922 Объявляет — FFolderTreeItem* FolderTreeItem = SelectedItem.IsValid() ? SelectedItem->Cast<FFolderTreeItem>() : nullptr;
925 Если (FolderTreeItem && FolderTreeItem->IsVirtual())
927   Возвращает SNullWidget::NullWidget
931 Если (BookmarkTreeItem)
933   Вызывает MenuBuilder.BeginSection(TEXT("WorldBookmarkMenuSection"), LOCTEXT("WorldBookmarkMenuSection_Label", "World Bookmark"))
934   Вызывает MenuBuilder.AddMenuEntry(FWorldBookmarkCommands::Get().LoadBookmark)
935   Вызывает MenuBuilder.AddMenuEntry(FWorldBookmarkCommands::Get().UpdateBookmark)
936   Вызывает MenuBuilder.AddMenuEntry(FWorldBookmarkCommands::Get().AddToFavorite)
937   Вызывает MenuBuilder.AddMenuEntry(FWorldBookmarkCommands::Get().RemoveFromFavorite)
938   Вызывает MenuBuilder.AddMenuEntry(FWorldBookmarkCommands::Get().PlayFromLocation)
939   Вызывает MenuBuilder.AddMenuEntry(FWorldBookmarkCommands::Get().MoveCameraToLocation)
940   Вызывает MenuBuilder.EndSection()
944 Если (FolderTreeItem)
946   Вызывает MenuBuilder.BeginSection(TEXT("FolderOptionsSection"), LOCTEXT("FolderOptionsText", "Folder Options"))
948 Иначе
950   Вызывает MenuBuilder.BeginSection(TEXT("AssetOptionsSection"), LOCTEXT("AssetOptionsText", "Asset Options"))
954 Вызывает MenuBuilder.AddMenuEntry(FGlobalEditorCommonCommands::Get().FindInContentBrowser)
957 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
960 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
962 Если (FolderTreeItem)
964   Вызывает MenuBuilder.AddMenuEntry(FWorldBookmarkCommands::Get().CreateBookmarkInFolder)
966 Иначе
968   Вызывает MenuBuilder.AddMenuEntry(FWorldBookmarkCommands::Get().MoveBookmarkToNewFolder)
971 Вызывает MenuBuilder.EndSection()
973 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1147244"></a>

## UE::WorldBookmark::Browser::IsWorldBookmarkAsset

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 976 · function

```
bool UE::WorldBookmark::Browser::IsWorldBookmarkAsset(const FAssetData & InAssetData)
```

AST · строки 976–979

```
978 Возвращает InAssetData.AssetClassPath == UWorldBookmark::StaticClass()->GetClassPathName()
```

<a id="sym-1147245"></a>

## UE::WorldBookmark::Browser::IsWorldBookmarkAsset

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 981 · function

```
bool UE::WorldBookmark::Browser::IsWorldBookmarkAsset(UObject * InObject)
```

AST · строки 981–984

```
983 Возвращает InObject->IsA<UWorldBookmark>()
```

<a id="sym-1147246"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetsAdded

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 986 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetsAdded(TConstArrayView<FAssetData> InAssets)
```

AST · строки 986–995

```
988 Перебор — for (const FAssetData& InAssetData : InAssets)
990   Если (IsWorldBookmarkAsset(InAssetData))
992     Вызывает RefreshItems()
```

<a id="sym-1147247"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetRemoved

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 997 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 997–1003

```
999 Если (IsWorldBookmarkAsset(InAssetData))
1001   Вызывает RefreshItems()
```

<a id="sym-1147248"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetRenamed

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1005 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

AST · строки 1005–1021

```
1007 Если (IsWorldBookmarkAsset(InAssetData))
1009   Если (FWorldBookmarkTreeItemPtr SelectedBookmarkTreeItem = GetSelectedBookmarkTreeItem())
1013     Если (SelectedBookmarkTreeItem->BookmarkAsset.GetObjectPathString() == InOldObjectPath)
1015       Записывает в SelectedBookmarkTreeItem->BookmarkAsset значение InAssetData
1019   Вызывает RefreshItems()
```

<a id="sym-1147249"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetUpdated

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1023 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetUpdated(const FAssetData & InAssetData)
```

AST · строки 1023–1029

```
1025 Если (IsWorldBookmarkAsset(InAssetData))
1027   Вызывает RefreshItems()
```

<a id="sym-1147250"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetUpdatedOnDisk

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1031 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetUpdatedOnDisk(const FAssetData & InAssetData)
```

AST · строки 1031–1037

```
1033 Если (IsWorldBookmarkAsset(InAssetData))
1035   Вызывает RefreshItems()
```

<a id="sym-1147251"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnObjectPropertyChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1039 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1039–1045

```
1041 Если (IsWorldBookmarkAsset(InObject))
1043   Вызывает RefreshItems()
```

<a id="sym-1147252"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnObjectPreSave

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1047 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnObjectPreSave(UObject * InObject,FObjectPreSaveContext InObjectPreSaveContext)
```

AST · строки 1047–1053

```
1049 Если (IsWorldBookmarkAsset(InObject))
1051   Вызывает RefreshItems()
```

<a id="sym-1147253"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnMapChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1055 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnMapChanged(UWorld * World,EMapChangeType MapChangeType)
```

Передаёт управление RefreshItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1055–1058

```
1057 Вызывает RefreshItems()
```

<a id="sym-1147254"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnSettingsChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1060 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnSettingsChanged()
```

AST · строки 1060–1077

```
1062 Если (UWorldBookmarkBrowserSettings::GetShowOnlyUncontrolledBookmarks())
1064   Если (!OnUncontrolledChangelistModuleChangedHandle.IsValid())
1066     Записывает в OnUncontrolledChangelistModuleChangedHandle значение FUncontrolledChangelistsModule::Get().OnUncontrolledChangelistModuleChanged.AddRaw(this, &SWorldBookmarkBrowser::OnUncontrolledChangelistModuleChanged)
1069 Иначе
1069   Если (OnUncontrolledChangelistModuleChangedHandle.IsValid())
1071     Вызывает FUncontrolledChangelistsModule::Get().OnUncontrolledChangelistModuleChanged.Remove(OnUncontrolledChangelistModuleChangedHandle)
1072     Вызывает OnUncontrolledChangelistModuleChangedHandle.Reset()
1075 Вызывает RecreateColumns()
1076 Вызывает RefreshItems()
```

<a id="sym-1147255"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnUncontrolledChangelistModuleChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1079 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnUncontrolledChangelistModuleChanged()
```

Передаёт управление RefreshItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1079–1082

```
1081 Вызывает RefreshItems()
```

<a id="sym-1147256"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CanExecuteBookmarkAction

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1084 · function

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CanExecuteBookmarkAction() const
```

AST · строки 1084–1094

```
1087 Если (GEditor->PlayWorld != nullptr || GEditor->bIsSimulatingInEditor)
1089   Возвращает false
1093 Возвращает IsValidBookmarkSelected()
```

<a id="sym-1147257"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::LoadSelectedBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1096 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::LoadSelectedBookmark()
```

AST · строки 1096–1107

```
1098 Если (UWorldBookmark* SelectedBookmark = GetSelectedBookmark())
1100   Если (!AskForWorldChangeConfirmation(SelectedBookmark))
1102     Завершает вызов без значения
1105   Вызывает SelectedBookmark->Load()
```

<a id="sym-1147258"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::UpdateSelectedBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1109 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::UpdateSelectedBookmark()
```

AST · строки 1109–1116

```
1111 Если (UWorldBookmark* SelectedBookmark = GetSelectedBookmark())
1113   Вызывает SelectedBookmark->Update()
1114   Вызывает PropertyView->ForceRefresh()
```

<a id="sym-1147259"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::FindSelectedItemInContentBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1118 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::FindSelectedItemInContentBrowser()
```

AST · строки 1118–1124

```
1120 Если (FTreeItemPtr SelectedTreeItem = GetSelectedTreeItem())
1122   Вызывает SelectedTreeItem->ShowInContentBrowser()
```

<a id="sym-1147260"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::AddSelectedBookmarkToFavorites

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1126 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::AddSelectedBookmarkToFavorites()
```

AST · строки 1126–1133

```
1128 Если (UWorldBookmark* SelectedBookmark = GetSelectedBookmark())
1130   Вызывает SelectedBookmark->SetIsUserFavorite(true)
1131   Вызывает RefreshItems()
```

<a id="sym-1147261"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RemoveSelectedBookmarkFromFavorites

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1135 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RemoveSelectedBookmarkFromFavorites()
```

AST · строки 1135–1142

```
1137 Если (UWorldBookmark* SelectedBookmark = GetSelectedBookmark())
1139   Вызывает SelectedBookmark->SetIsUserFavorite(false)
1140   Вызывает RefreshItems()
```

<a id="sym-1147262"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsSelectedBookmarkFavorite

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1144 · function

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsSelectedBookmarkFavorite() const
```

AST · строки 1144–1152

```
1146 Если (UWorldBookmark* SelectedBookmark = GetSelectedBookmark())
1148   Возвращает SelectedBookmark->GetIsUserFavorite()
1151 Возвращает false
```

<a id="sym-1147263"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsSelectedBookmarkNotFavorite

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1154 · function

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsSelectedBookmarkNotFavorite() const
```

AST · строки 1154–1162

```
1156 Если (UWorldBookmark* SelectedBookmark = GetSelectedBookmark())
1158   Возвращает !SelectedBookmark->GetIsUserFavorite()
1161 Возвращает true
```

<a id="sym-1147264"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsValidBookmarkSelected

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1164 · function

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsValidBookmarkSelected() const
```

AST · строки 1164–1167

```
1166 Возвращает GetSelectedBookmark() != nullptr
```

<a id="sym-1147265"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSelectedTreeItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1169 · function

```
FTreeItemPtr UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSelectedTreeItem() const
```

AST · строки 1169–1183

```
1171 Если (!BookmarksView)
1173   Возвращает nullptr
1176 Объявляет — const TArray<FTreeItemPtr> Selection = BookmarksView->GetSelectedItems();
1177 Если (Selection.Num() != 1)
1179   Возвращает nullptr
1182 Возвращает Selection[0]
```

<a id="sym-1147266"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsValidItemSelected

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1185 · function

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsValidItemSelected() const
```

AST · строки 1185–1188

```
1187 Возвращает GetSelectedTreeItem() != nullptr
```

<a id="sym-1147267"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSelectedBookmarkTreeItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1190 · function

```
FWorldBookmarkTreeItemPtr UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSelectedBookmarkTreeItem() const
```

AST · строки 1190–1205

```
1192 Объявляет — FTreeItemPtr SelectedTreeItem = GetSelectedTreeItem();
1193 Если (!SelectedTreeItem || !SelectedTreeItem->IsA<FWorldBookmarkTreeItem>())
1195   Возвращает nullptr
1198 Объявляет — FWorldBookmarkTreeItemPtr SelectedWorldBookmarkTreeItem = StaticCastSharedPtr<FWorldBookmarkTreeItem>(SelectedTreeItem);
1199 Если (!SelectedWorldBookmarkTreeItem->BookmarkAsset.IsValid())
1201   Возвращает nullptr
1204 Возвращает SelectedWorldBookmarkTreeItem
```

<a id="sym-1147268"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSelectedBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1207 · function

```
UWorldBookmark * UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSelectedBookmark() const
```

AST · строки 1207–1216

```
1209 Объявляет — FWorldBookmarkTreeItemPtr SelectedItem = GetSelectedBookmarkTreeItem();
1210 Если (!SelectedItem)
1212   Возвращает nullptr
1215 Возвращает Cast<UWorldBookmark>(SelectedItem->BookmarkAsset.GetAsset())
```

<a id="sym-1147269"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SetSelectedBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1218 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SetSelectedBookmark(UWorldBookmark * InBookmark)
```

AST · строки 1218–1238

```
1220 Если (!BookmarksView)
1222   Завершает вызов без значения
1225 Если (InBookmark)
1227   Объявляет — FWorldBookmarkTreeItemPtr* BookmarkTreeItem = BookmarkTreeItems.Find(InBookmark->GetPackage()->GetFName());
1228   Если (BookmarkTreeItem)
1230     Вызывает BookmarksView->SetSelection(*BookmarkTreeItem)
1231     Вызывает BookmarksView->RequestNavigateToItem(*BookmarkTreeItem)
1234 Иначе
1236   Вызывает BookmarksView->ClearSelection()
```

<a id="sym-1147270"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnItemScrolledIntoView

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1240 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnItemScrolledIntoView(FTreeItemPtr InTreeItem,const TSharedPtr<ITableRow> & InWidget)
```

AST · строки 1240–1254

```
1242 Если (TreeItemPendingRename && InTreeItem == TreeItemPendingRename)
1245   Объявляет — TSharedPtr<SWindow> OwnerWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
1246   Если (OwnerWindow && OwnerWindow->HasAnyUserFocusOrFocusedDescendants())
1249     Вызывает TreeItemPendingRename->OnRenameRequested.ExecuteIfBound()
1252   Вызывает TreeItemPendingRename.Reset()
```

<a id="sym-1147271"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RequestRenameSelectedItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1256 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RequestRenameSelectedItem()
```

AST · строки 1256–1264

```
1258 Если (FTreeItemPtr SelectedTreeItem = GetSelectedTreeItem())
1261   Записывает в TreeItemPendingRename значение SelectedTreeItem
1262   Вызывает BookmarksView->RequestScrollIntoView(SelectedTreeItem)
```

<a id="sym-1147272"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CanRenameOrDeleteSelectedItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1266 · function

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CanRenameOrDeleteSelectedItem() const
```

AST · строки 1266–1274

```
1268 Если (FTreeItemPtr SelectedTreeItem = GetSelectedTreeItem())
1270   Возвращает SelectedTreeItem->CanRename()
1273 Возвращает false
```

<a id="sym-1147273"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::DeleteSelectedItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1276 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::DeleteSelectedItem()
```

AST · строки 1276–1282

```
1278 Если (FTreeItemPtr SelectedTreeItem = GetSelectedTreeItem())
1280   Вызывает SelectedTreeItem->Delete()
```

<a id="sym-1147274"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::AskForWorldChangeConfirmation

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1284 · function

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::AskForWorldChangeConfirmation(UWorldBookmark * WorldBookmark) const
```

AST · строки 1284–1305

```
1286 Если (const UWorldEditorState* WorldEditorState = WorldBookmark->GetEditorState<UWorldEditorState>())
1288   Объявляет — TSoftObjectPtr<UWorld> BookmarkWorld = WorldEditorState->GetStateWorld();
1289   Если (BookmarkWorld != GetCurrentWorld())
1291     Объявляет — const FText MessageBoxTitle = LOCTEXT("WorldBookmark_DifferentWorldDlg_Title", "Open Bookmark World?");
1292     Объявляет — const FText MessageBoxText = LOCTEXT("WorldBookmark_DifferentWorldDlg_Text", "This bookmark is for a different world, are you sure you want to open it?");
1294     Объявляет — FSuppressableWarningDialog::FSetupInfo Info(MessageBoxText, MessageBoxTitle, "WorldBookmark_AskForWorldChangeConfirmation");
1295     Записывает в Info.ConfirmText значение FCoreTexts::Get().Yes
1296     Записывает в Info.CancelText значение FCoreTexts::Get().No
1298     Объявляет — FSuppressableWarningDialog AddLevelWarning(Info);
1299     Объявляет — const FSuppressableWarningDialog::EResult Response = AddLevelWarning.ShowModal();
1300     Возвращает Response != FSuppressableWarningDialog::EResult::Cancel
1304 Возвращает true
```

<a id="sym-1147275"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CanGoToSelectedBookmarkLocation

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1307 · function

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CanGoToSelectedBookmarkLocation() const
```

AST · строки 1307–1323

```
1309 Если (!CanExecuteBookmarkAction())
1311   Возвращает false
1314 Если (UWorldBookmark* SelectedBookmark = GetSelectedBookmark())
1316   Если (SelectedBookmark->HasEditorState<ULevelEditorCameraEditorState>())
1318     Возвращает true
1322 Возвращает false
```

<a id="sym-1147276"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::PlayFromSelectedBookmarkLocation

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1325 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::PlayFromSelectedBookmarkLocation()
```

AST · строки 1325–1347

```
1327 Если (UWorldBookmark* SelectedBookmark = GetSelectedBookmark())
1330   Если (SelectedBookmark->HasEditorState<ULevelEditorCameraEditorState>())
1332     Если (!AskForWorldChangeConfirmation(SelectedBookmark))
1334       Завершает вызов без значения
1337     Вызывает SelectedBookmark->LoadStates({ UWorldEditorState::StaticClass() })
1339     Если (const ULevelEditorCameraEditorState* CameraEditorState = SelectedBookmark->GetEditorState<ULevelEditorCameraEditorState>())
1341       Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1342       Объявляет — TSharedPtr<IAssetViewport> ActiveViewport = LevelEditorModule.GetFirstActiveViewport();
1343       Вызывает FPlayWorldCommandCallbacks::StartPlayFromHere(CameraEditorState->GetCameraLocation(), CameraEditorState->GetCameraRotation(), ActiveViewport)
```

<a id="sym-1147277"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GoToSelectedBookmarkLocation

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1349 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GoToSelectedBookmarkLocation()
```

AST · строки 1349–1364

```
1351 Если (UWorldBookmark* SelectedBookmark = GetSelectedBookmark())
1354   Если (SelectedBookmark->HasEditorState<ULevelEditorCameraEditorState>())
1356     Если (!AskForWorldChangeConfirmation(SelectedBookmark))
1358       Завершает вызов без значения
1361     Вызывает SelectedBookmark->LoadStates({ ULevelEditorCameraEditorState::StaticClass() })
```

<a id="sym-1147278"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Tick

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1366 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1366–1376

```
1368 Объявляет — TGuardValue<bool> IsInTickGuard(bIsInTick, true);
1370 Если (bPendingRefresh)
1372   Вызывает RefreshItems()
1375 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1147279"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnItemExpansionChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1378 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnItemExpansionChanged(FTreeItemPtr InTreeItem,bool bIsExpanded)
```

AST · строки 1378–1393

```
1380 Если (FFolderTreeItem* FolderItem = InTreeItem->Cast<FFolderTreeItem>())
1382   Вызывает FolderItem->SetExpanded(bIsExpanded)
1385   Вызывает FolderItem->ForEachChildRecursive<FFolderTreeItem>([this](FFolderTreeItemPtr ChildFolderItem) { if (ChildFolderItem->IsExpanded()) { BookmarksView->SetItemExpansion(ChildFolderItem, true); } })
```

<a id="sym-1147280"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnItemExpansionChanged::__anon0fb4b0581302

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1386 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnItemExpansionChanged::__anon0fb4b0581302(FFolderTreeItemPtr ChildFolderItem)
```

Лямбда AST · строки 1386–1391

```
1385 Захват лямбды — [this]
1387 Если (ChildFolderItem->IsExpanded())
1389   Вызывает BookmarksView->SetItemExpansion(ChildFolderItem, true)
```

<a id="sym-1147281"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SetItemExpansionRecursive

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1395 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SetItemExpansionRecursive(FTreeItemPtr InTreeItem,bool bIsExpanded)
```

AST · строки 1395–1407

```
1397 Если (FFolderTreeItem* FolderItem = InTreeItem->Cast<FFolderTreeItem>())
1399   Вызывает BookmarksView->SetItemExpansion(InTreeItem, bIsExpanded)
1402   Вызывает FolderItem->ForEachChildRecursive<FFolderTreeItem>([this](FFolderTreeItemPtr ChildFolderItem) { BookmarksView->SetItemExpansion(ChildFolderItem, true); })
```

<a id="sym-1147282"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SetItemExpansionRecursive::__anon0fb4b0581402

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1403 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SetItemExpansionRecursive::__anon0fb4b0581402(FFolderTreeItemPtr ChildFolderItem)
```

Лямбда AST · строки 1403–1405

```
1402 Захват лямбды — [this]
1404 Вызывает BookmarksView->SetItemExpansion(ChildFolderItem, true)
```

<a id="sym-1147283"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::UpdateDetailsView

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1409 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::UpdateDetailsView(UWorldBookmark * SelectedWorldBookmark)
```

AST · строки 1409–1447

```
1411 Вызывает DetailsBox->ClearChildren()
1414 Если (SelectedWorldBookmark == nullptr)
1416   Операция — DetailsBox->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) .Padding(2.0f, 24.0f, 2.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("NoBookmarkSelected", "Select a world bookmark to view details.")) .TextStyle(FAppStyle::Get(), "HintText") ]
1427 Иначе
1427   Если (!SelectedWorldBookmark->HasEditorStates())
1429     Операция — DetailsBox->AddSlot() .HAlign(HAlign_Center) .Padding(2.0f, 24.0f, 2.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("UninitializedBookmarkSelected", "Bookmark is empty. Update it to view details.")) .TextStyle(FAppStyle::Get(), "HintText") ]
1439   Иначе
1441     Операция — DetailsBox->AddSlot() .Padding(2, 4, 0, 0) [ PropertyView.ToSharedRef() ]
```

<a id="sym-1147284"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::MoveSelectedBookmarkToNewFolder

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1449 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::MoveSelectedBookmarkToNewFolder()
```

AST · строки 1449–1483

```
1451 Объявляет — FTreeItemPtr ItemToMove = GetSelectedTreeItem();
1452 Если (ItemToMove)
1454   Объявляет — FFolderTreeItem* ParentFolder = ItemToMove->GetParent()->Cast<FFolderTreeItem>();
1455   Если (ParentFolder)
1457     Объявляет — bool bValidName = true;
1458     Объявляет — FString BaseFolderName(TEXT("NewFolder"));
1459     Объявляет — FString NewFolderName(BaseFolderName);
1460     Объявляет — int32 FolderCounter = 0;
1461     Тело цикла — do
1463       Записывает в bValidName значение true
1464       Вызывает ParentFolder->ForEachChild<FFolderTreeItem>([NewFolderName, &bValidName](FFolderTreeItemPtr ChildFolder) { bValidName &= ChildFolder->GetName() == NewFolderName; })
1469       Если (!bValidName)
1471         Записывает в NewFolderName значение FString::Printf(TEXT("%s%d"), *BaseFolderName, FolderCounter)
1472         Операция — FolderCounter++
1461     Условие продолжения — (!bValidName)
1476     Объявляет — FFolderTreeItemPtr NewFolder = ParentFolder->CreatePath(NewFolderName);
1478     Вызывает NewFolder->Move(ItemToMove)
1479     Вызывает BookmarksView->SetSelection(NewFolder)
1480     Вызывает RequestRenameSelectedItem()
```

<a id="sym-1147285"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::MoveSelectedBookmarkToNewFolder::__anon0fb4b0581502

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1465 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::MoveSelectedBookmarkToNewFolder::__anon0fb4b0581502(FFolderTreeItemPtr ChildFolder)
```

Лямбда AST · строки 1465–1467

```
1464 Захват лямбды — [NewFolderName, &bValidName]
1466 Обновляет bValidName операцией &= с ChildFolder->GetName() == NewFolderName
```

<a id="sym-1147286"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CreateBookmarkInSelectedFolder

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.cpp, строка 1485 · function

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CreateBookmarkInSelectedFolder()
```

AST · строки 1485–1516

```
1487 Если (FTreeItemPtr SelectedTreeItem = GetSelectedTreeItem())
1489   Если (FFolderTreeItem* SelectedFolder = SelectedTreeItem->Cast<FFolderTreeItem>())
1491     Объявляет — FString AssetPath = SelectedFolder->GetAssetPath();
1493     Объявляет — FString AssetName;
1494     Объявляет — FString PackageName;
1496     Объявляет — IAssetTools* AssetTools = &FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
1497     Вызывает AssetTools->CreateUniqueAssetName(AssetPath / TEXT("NewWorldBookmark"), FString(), PackageName, AssetName)
1498     Объявляет — UObject* NewAsset = AssetTools->CreateAsset(AssetName, AssetPath, UWorldBookmark::StaticClass(), nullptr);
1500     Если (UWorldBookmark* NewWorldBookmark = Cast<UWorldBookmark>(NewAsset))
1503       Вызывает GEditor->SyncBrowserToObject(NewWorldBookmark)
1506       Вызывает RefreshItems(/*bForceRefresh=*/true)
1509       Вызывает SetSelectedBookmark(NewWorldBookmark)
1512       Вызывает RequestRenameSelectedItem()
```

<a id="sym-1147287"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SLATE_BEGIN_ARGS

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 24 · function

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SLATE_BEGIN_ARGS(SWorldBookmarkBrowser)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-1147288"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SWorldBookmarkBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 28 · prototype

```
SLATE_END_ARGS () UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SWorldBookmarkBrowser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1147289"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::~SWorldBookmarkBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 29 · prototype

```
UE::WorldBookmark::Browser::SWorldBookmarkBrowser::~SWorldBookmarkBrowser()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147208)

<a id="sym-1147290"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Construct

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 31 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147209)

<a id="sym-1147291"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnGetChildren

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 35 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnGetChildren(FTreeItemPtr InItem,TArray<FTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147234)

Комментарий исходника

```
~Begin STreeView delegates
```

<a id="sym-1147292"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnGenerateRow

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 36 · prototype

```
TSharedRef<ITableRow> UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnGenerateRow(FTreeItemPtr InTreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147235)

<a id="sym-1147293"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnSelectionChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 37 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnSelectionChanged(FTreeItemPtr InTreeItem,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147236)

<a id="sym-1147294"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnMouseButtonDoubleClicked

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 38 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnMouseButtonDoubleClicked(FTreeItemPtr InTreeItem)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147237)

<a id="sym-1147295"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnContextMenuOpening

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 39 · prototype

```
TSharedPtr<SWidget> UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147243)

<a id="sym-1147296"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnItemScrolledIntoView

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 40 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnItemScrolledIntoView(FTreeItemPtr WorldBookmarkTreeItem,const TSharedPtr<ITableRow> & Widget)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147270)

<a id="sym-1147297"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnCreateNewWorldBookmarkClicked

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 43 · prototype

```
FReply UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnCreateNewWorldBookmarkClicked()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147238)

<a id="sym-1147298"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnSearchBoxTextChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 44 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnSearchBoxTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147239)

<a id="sym-1147299"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnColumnSortChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 45 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnColumnSortChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147242)

<a id="sym-1147300"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSettingsMenuContent

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 46 · prototype

```
TSharedRef<SWidget> UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSettingsMenuContent()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147216)

<a id="sym-1147301"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Tick

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 49 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147278)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1147302"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnKeyDown

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 50 · prototype

```
FReply UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147217)

<a id="sym-1147303"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 52 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RefreshItems(bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147218)

<a id="sym-1147304"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 53 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SortItems()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147227)

<a id="sym-1147305"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RecreateColumns

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 55 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RecreateColumns()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147213)

<a id="sym-1147306"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetColumnSortMode

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 56 · prototype

```
EColumnSortMode::Type UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147240)

<a id="sym-1147307"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetColumnSortPriority

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 57 · prototype

```
EColumnSortPriority::Type UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetColumnSortPriority(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147241)

<a id="sym-1147308"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetCustomColumns

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 58 · prototype

```
TArray<FAssetViewCustomColumn> UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetCustomColumns() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1147309"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetsAdded

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 60 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetsAdded(TConstArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147246)

<a id="sym-1147310"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetRemoved

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 61 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147247)

<a id="sym-1147311"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetRenamed

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 62 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147248)

<a id="sym-1147312"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetUpdated

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 63 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetUpdated(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147249)

<a id="sym-1147313"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetUpdatedOnDisk

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 64 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnAssetUpdatedOnDisk(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147250)

<a id="sym-1147314"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnObjectPropertyChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 65 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147251)

<a id="sym-1147315"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnObjectPreSave

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 66 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnObjectPreSave(UObject * InObject,FObjectPreSaveContext InObjectPreSaveContext)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147252)

<a id="sym-1147316"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnMapChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 68 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnMapChanged(UWorld * World,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147253)

<a id="sym-1147317"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnSettingsChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 70 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnSettingsChanged()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147254)

<a id="sym-1147318"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnUncontrolledChangelistModuleChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 72 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnUncontrolledChangelistModuleChanged()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147255)

<a id="sym-1147319"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSelectedTreeItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 74 · prototype

```
FTreeItemPtr UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSelectedTreeItem() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147265)

<a id="sym-1147320"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSelectedBookmarkTreeItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 75 · prototype

```
FWorldBookmarkTreeItemPtr UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSelectedBookmarkTreeItem() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147267)

<a id="sym-1147321"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSelectedBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 76 · prototype

```
UWorldBookmark * UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GetSelectedBookmark() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147268)

<a id="sym-1147322"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SetSelectedBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 77 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SetSelectedBookmark(UWorldBookmark * InBookmark)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147269)

<a id="sym-1147323"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsValidBookmarkSelected

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 78 · prototype

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsValidBookmarkSelected() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147264)

<a id="sym-1147324"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsValidItemSelected

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 79 · prototype

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsValidItemSelected() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147266)

<a id="sym-1147325"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CanExecuteBookmarkAction

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 81 · prototype

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CanExecuteBookmarkAction() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147256)

<a id="sym-1147326"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::LoadSelectedBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 83 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::LoadSelectedBookmark()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147257)

<a id="sym-1147327"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::UpdateSelectedBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 84 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::UpdateSelectedBookmark()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147258)

<a id="sym-1147328"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsSelectedBookmarkFavorite

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 86 · prototype

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsSelectedBookmarkFavorite() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147262)

<a id="sym-1147329"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsSelectedBookmarkNotFavorite

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 87 · prototype

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::IsSelectedBookmarkNotFavorite() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147263)

<a id="sym-1147330"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::AddSelectedBookmarkToFavorites

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 88 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::AddSelectedBookmarkToFavorites()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147260)

<a id="sym-1147331"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RemoveSelectedBookmarkFromFavorites

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 89 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RemoveSelectedBookmarkFromFavorites()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147261)

<a id="sym-1147332"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::FindSelectedItemInContentBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 91 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::FindSelectedItemInContentBrowser()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147259)

<a id="sym-1147333"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RequestRenameSelectedItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 92 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::RequestRenameSelectedItem()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147271)

<a id="sym-1147334"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CanRenameOrDeleteSelectedItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 94 · prototype

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CanRenameOrDeleteSelectedItem() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147272)

<a id="sym-1147335"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::DeleteSelectedItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 95 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::DeleteSelectedItem()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147273)

<a id="sym-1147336"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CanGoToSelectedBookmarkLocation

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 97 · prototype

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CanGoToSelectedBookmarkLocation() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147275)

<a id="sym-1147337"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::PlayFromSelectedBookmarkLocation

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 98 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::PlayFromSelectedBookmarkLocation()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147276)

<a id="sym-1147338"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GoToSelectedBookmarkLocation

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 99 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::GoToSelectedBookmarkLocation()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147277)

<a id="sym-1147339"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::UpdateDetailsView

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 101 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::UpdateDetailsView(UWorldBookmark * InSelectedWorldBookmark)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147283)

<a id="sym-1147340"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnItemExpansionChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 103 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::OnItemExpansionChanged(FTreeItemPtr InTreeItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147279)

<a id="sym-1147341"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SetItemExpansionRecursive

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 104 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::SetItemExpansionRecursive(FTreeItemPtr InTreeItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147281)

<a id="sym-1147342"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::MoveSelectedBookmarkToNewFolder

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 106 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::MoveSelectedBookmarkToNewFolder()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147284)

<a id="sym-1147343"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CreateBookmarkInSelectedFolder

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 107 · prototype

```
void UE::WorldBookmark::Browser::SWorldBookmarkBrowser::CreateBookmarkInSelectedFolder()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147286)

<a id="sym-1147344"></a>

## UE::WorldBookmark::Browser::SWorldBookmarkBrowser::AskForWorldChangeConfirmation

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/SWorldBookmarkBrowser.h, строка 109 · prototype

```
bool UE::WorldBookmark::Browser::SWorldBookmarkBrowser::AskForWorldChangeConfirmation(UWorldBookmark * WorldBookmark) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147274)

<a id="sym-1147345"></a>

## UWorldBookmarkBrowserSettings::Get

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 11 · function

```
UWorldBookmarkBrowserSettings & UWorldBookmarkBrowserSettings::Get()
```

Границы Ctags · строки 11–24

```
13 Если (!Instance)
15   Записывает в Instance значение NewObject<UWorldBookmarkBrowserSettings>()
17   Записывает в Instance->HiddenColumns значение UE::WorldBookmark::Browser::Columns::DefaultHiddenColumns
19   Вызывает Instance->LoadEditorConfig()
20   Вызывает Instance->AddToRoot()
23 Возвращает *Instance
```

<a id="sym-1147346"></a>

## UWorldBookmarkBrowserSettings::ApplySettingsChanges

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 26 · function

```
void UWorldBookmarkBrowserSettings::ApplySettingsChanges()
```

AST · строки 26–30

```
28 Вызывает SaveEditorConfig()
29 Вызывает OnSettingsChangedDelegate.Broadcast()
```

<a id="sym-1147347"></a>

## UWorldBookmarkBrowserSettings::OnSettingsChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 32 · function

```
UWorldBookmarkBrowserSettings::FWorldBookmarkBrowserSettingChanged & UWorldBookmarkBrowserSettings::OnSettingsChanged()
```

Границы Ctags · строки 32–36

```
34 Объявляет — UWorldBookmarkBrowserSettings& Settings = Get();
35 Возвращает Settings.OnSettingsChangedDelegate
```

<a id="sym-1147348"></a>

## UWorldBookmarkBrowserSettings::GetShowOnlyBookmarksForCurrentWorld

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 38 · function

```
bool UWorldBookmarkBrowserSettings::GetShowOnlyBookmarksForCurrentWorld()
```

AST · строки 38–41

```
40 Возвращает Get().bShowOnlyBookmarksForCurrentWorld
```

<a id="sym-1147349"></a>

## UWorldBookmarkBrowserSettings::ToggleShowOnlyBookmarksForCurrentWorld

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 43 · function

```
void UWorldBookmarkBrowserSettings::ToggleShowOnlyBookmarksForCurrentWorld()
```

AST · строки 43–48

```
45 Объявляет — UWorldBookmarkBrowserSettings& Settings = Get();
46 Записывает в Settings.bShowOnlyBookmarksForCurrentWorld значение !Settings.bShowOnlyBookmarksForCurrentWorld
47 Вызывает Settings.ApplySettingsChanges()
```

<a id="sym-1147350"></a>

## UWorldBookmarkBrowserSettings::GetShowOnlyUncontrolledBookmarks

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 50 · function

```
bool UWorldBookmarkBrowserSettings::GetShowOnlyUncontrolledBookmarks()
```

AST · строки 50–53

```
52 Возвращает Get().bShowOnlyUncontrolledBookmarks
```

<a id="sym-1147351"></a>

## UWorldBookmarkBrowserSettings::ToggleShowOnlyUncontrolledBookmarks

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 55 · function

```
void UWorldBookmarkBrowserSettings::ToggleShowOnlyUncontrolledBookmarks()
```

AST · строки 55–60

```
57 Объявляет — UWorldBookmarkBrowserSettings& Settings = Get();
58 Записывает в Settings.bShowOnlyUncontrolledBookmarks значение !Settings.bShowOnlyUncontrolledBookmarks
59 Вызывает Settings.ApplySettingsChanges()
```

<a id="sym-1147352"></a>

## UWorldBookmarkBrowserSettings::GetShowOnlyFavoriteBookmarks

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 62 · function

```
bool UWorldBookmarkBrowserSettings::GetShowOnlyFavoriteBookmarks()
```

AST · строки 62–65

```
64 Возвращает Get().bShowOnlyFavoriteBookmarks
```

<a id="sym-1147353"></a>

## UWorldBookmarkBrowserSettings::ToggleShowOnlyFavoriteBookmarks

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 67 · function

```
void UWorldBookmarkBrowserSettings::ToggleShowOnlyFavoriteBookmarks()
```

AST · строки 67–72

```
69 Объявляет — UWorldBookmarkBrowserSettings& Settings = Get();
70 Записывает в Settings.bShowOnlyFavoriteBookmarks значение !Settings.bShowOnlyFavoriteBookmarks
71 Вызывает Settings.ApplySettingsChanges()
```

<a id="sym-1147354"></a>

## UWorldBookmarkBrowserSettings::GetShowOnlyLastRecentlyUsedBookmarks

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 74 · function

```
bool UWorldBookmarkBrowserSettings::GetShowOnlyLastRecentlyUsedBookmarks()
```

AST · строки 74–77

```
76 Возвращает Get().bShowOnlyLastRecentlyUsedBookmarks
```

<a id="sym-1147355"></a>

## UWorldBookmarkBrowserSettings::ToggleShowOnlyLastRecentlyUsedBookmarks

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 79 · function

```
void UWorldBookmarkBrowserSettings::ToggleShowOnlyLastRecentlyUsedBookmarks()
```

AST · строки 79–84

```
81 Объявляет — UWorldBookmarkBrowserSettings& Settings = Get();
82 Записывает в Settings.bShowOnlyLastRecentlyUsedBookmarks значение !Settings.bShowOnlyLastRecentlyUsedBookmarks
83 Вызывает Settings.ApplySettingsChanges()
```

<a id="sym-1147356"></a>

## UWorldBookmarkBrowserSettings::GetHiddenColumns

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 86 · function

```
TArray<FName> UWorldBookmarkBrowserSettings::GetHiddenColumns()
```

AST · строки 86–89

```
88 Возвращает Get().HiddenColumns
```

<a id="sym-1147357"></a>

## UWorldBookmarkBrowserSettings::SetHiddenColumns

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 91 · function

```
void UWorldBookmarkBrowserSettings::SetHiddenColumns(const TArray<FName> & InHiddenColumns)
```

AST · строки 91–99

```
93 Объявляет — UWorldBookmarkBrowserSettings& Settings = Get();
94 Если (Settings.HiddenColumns != InHiddenColumns)
96   Записывает в Settings.HiddenColumns значение InHiddenColumns
97   Вызывает Settings.ApplySettingsChanges()
```

<a id="sym-1147358"></a>

## UWorldBookmarkBrowserSettings::GetMaxLastRecentlyUsedItems

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 101 · function

```
int32 UWorldBookmarkBrowserSettings::GetMaxLastRecentlyUsedItems()
```

AST · строки 101–104

```
103 Возвращает Get().MaxLastRecentlyUsedItems
```

<a id="sym-1147359"></a>

## UWorldBookmarkBrowserSettings::SetMaxLastRecentlyUsedItems

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 106 · function

```
void UWorldBookmarkBrowserSettings::SetMaxLastRecentlyUsedItems(int32 InMaxLastRecentlyUsedItems)
```

AST · строки 106–114

```
108 Объявляет — UWorldBookmarkBrowserSettings& Settings = Get();
109 Если (Settings.MaxLastRecentlyUsedItems != InMaxLastRecentlyUsedItems)
111   Записывает в Settings.MaxLastRecentlyUsedItems значение InMaxLastRecentlyUsedItems
112   Вызывает Settings.ApplySettingsChanges()
```

<a id="sym-1147360"></a>

## UWorldBookmarkBrowserSettings::GetViewMode

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 116 · function

```
EWorldBookmarkBrowserViewMode UWorldBookmarkBrowserSettings::GetViewMode()
```

AST · строки 116–119

```
118 Возвращает Get().ViewMode
```

<a id="sym-1147361"></a>

## UWorldBookmarkBrowserSettings::IsViewMode

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 121 · function

```
bool UWorldBookmarkBrowserSettings::IsViewMode(EWorldBookmarkBrowserViewMode InViewMode)
```

AST · строки 121–124

```
123 Возвращает GetViewMode() == InViewMode
```

<a id="sym-1147362"></a>

## UWorldBookmarkBrowserSettings::SetViewMode

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.cpp, строка 126 · function

```
void UWorldBookmarkBrowserSettings::SetViewMode(EWorldBookmarkBrowserViewMode InViewMode)
```

AST · строки 126–134

```
128 Объявляет — UWorldBookmarkBrowserSettings& Settings = Get();
129 Если (Settings.ViewMode != InViewMode)
131   Записывает в Settings.ViewMode значение InViewMode
132   Вызывает Settings.ApplySettingsChanges()
```

<a id="sym-1147363"></a>

## UWorldBookmarkBrowserSettings::DECLARE_MULTICAST_DELEGATE

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 21 · prototype

```
UWorldBookmarkBrowserSettings::DECLARE_MULTICAST_DELEGATE(FWorldBookmarkBrowserSettingChanged)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FWorldBookmarkBrowserSettingChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1147364"></a>

## UWorldBookmarkBrowserSettings::GetShowOnlyBookmarksForCurrentWorld

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 25 · prototype

```
bool UWorldBookmarkBrowserSettings::GetShowOnlyBookmarksForCurrentWorld()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147348)

<a id="sym-1147365"></a>

## UWorldBookmarkBrowserSettings::ToggleShowOnlyBookmarksForCurrentWorld

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 26 · prototype

```
void UWorldBookmarkBrowserSettings::ToggleShowOnlyBookmarksForCurrentWorld()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147349)

<a id="sym-1147366"></a>

## UWorldBookmarkBrowserSettings::GetShowOnlyUncontrolledBookmarks

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 28 · prototype

```
bool UWorldBookmarkBrowserSettings::GetShowOnlyUncontrolledBookmarks()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147350)

<a id="sym-1147367"></a>

## UWorldBookmarkBrowserSettings::ToggleShowOnlyUncontrolledBookmarks

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 29 · prototype

```
void UWorldBookmarkBrowserSettings::ToggleShowOnlyUncontrolledBookmarks()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147351)

<a id="sym-1147368"></a>

## UWorldBookmarkBrowserSettings::GetShowOnlyFavoriteBookmarks

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 31 · prototype

```
bool UWorldBookmarkBrowserSettings::GetShowOnlyFavoriteBookmarks()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147352)

<a id="sym-1147369"></a>

## UWorldBookmarkBrowserSettings::ToggleShowOnlyFavoriteBookmarks

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 32 · prototype

```
void UWorldBookmarkBrowserSettings::ToggleShowOnlyFavoriteBookmarks()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147353)

<a id="sym-1147370"></a>

## UWorldBookmarkBrowserSettings::GetShowOnlyLastRecentlyUsedBookmarks

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 34 · prototype

```
bool UWorldBookmarkBrowserSettings::GetShowOnlyLastRecentlyUsedBookmarks()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147354)

<a id="sym-1147371"></a>

## UWorldBookmarkBrowserSettings::ToggleShowOnlyLastRecentlyUsedBookmarks

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 35 · prototype

```
void UWorldBookmarkBrowserSettings::ToggleShowOnlyLastRecentlyUsedBookmarks()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147355)

<a id="sym-1147372"></a>

## UWorldBookmarkBrowserSettings::GetHiddenColumns

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 37 · prototype

```
TArray<FName> UWorldBookmarkBrowserSettings::GetHiddenColumns()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147356)

<a id="sym-1147373"></a>

## UWorldBookmarkBrowserSettings::SetHiddenColumns

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 38 · prototype

```
void UWorldBookmarkBrowserSettings::SetHiddenColumns(const TArray<FName> & InHiddenColumns)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147357)

<a id="sym-1147374"></a>

## UWorldBookmarkBrowserSettings::GetMaxLastRecentlyUsedItems

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 40 · prototype

```
int32 UWorldBookmarkBrowserSettings::GetMaxLastRecentlyUsedItems()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147358)

<a id="sym-1147375"></a>

## UWorldBookmarkBrowserSettings::SetMaxLastRecentlyUsedItems

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 41 · prototype

```
void UWorldBookmarkBrowserSettings::SetMaxLastRecentlyUsedItems(int32 InMaxLastRecentlyUsedItems)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147359)

<a id="sym-1147376"></a>

## UWorldBookmarkBrowserSettings::GetViewMode

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 43 · prototype

```
EWorldBookmarkBrowserViewMode UWorldBookmarkBrowserSettings::GetViewMode()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147360)

<a id="sym-1147377"></a>

## UWorldBookmarkBrowserSettings::IsViewMode

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 44 · prototype

```
bool UWorldBookmarkBrowserSettings::IsViewMode(EWorldBookmarkBrowserViewMode InViewMode)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147361)

<a id="sym-1147378"></a>

## UWorldBookmarkBrowserSettings::SetViewMode

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 45 · prototype

```
void UWorldBookmarkBrowserSettings::SetViewMode(EWorldBookmarkBrowserViewMode InViewMode)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147362)

<a id="sym-1147379"></a>

## UWorldBookmarkBrowserSettings::Get

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 48 · prototype

```
UWorldBookmarkBrowserSettings & UWorldBookmarkBrowserSettings::Get()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147345)

<a id="sym-1147380"></a>

## UWorldBookmarkBrowserSettings::ApplySettingsChanges

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/Settings.h, строка 50 · prototype

```
void UWorldBookmarkBrowserSettings::ApplySettingsChanges()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147346)

<a id="sym-1147381"></a>

## UE::WorldBookmark::Browser::ITreeItem::ITreeItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.cpp, строка 8 · function

```
UE::WorldBookmark::Browser::ITreeItem::ITreeItem(ETreeItemType InType)
```

AST · строки 8–12

```
9 Инициализирует — : TreeItemType(InType) , ParentItem(nullptr)
11 Пустое тело функции.
```

<a id="sym-1147382"></a>

## UE::WorldBookmark::Browser::ITreeItem::~ITreeItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.cpp, строка 14 · function

```
UE::WorldBookmark::Browser::ITreeItem::~ITreeItem()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1147383"></a>

## UE::WorldBookmark::Browser::ITreeItem::GetParent

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.cpp, строка 18 · function

```
ITreeItem * UE::WorldBookmark::Browser::ITreeItem::GetParent() const
```

AST · строки 18–21

```
20 Возвращает ParentItem
```

<a id="sym-1147384"></a>

## UE::WorldBookmark::Browser::ITreeItem::SetParent

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.cpp, строка 23 · function

```
void UE::WorldBookmark::Browser::ITreeItem::SetParent(ITreeItem * InParent)
```

Выполняет присваивание ParentItem из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в ParentItem значение InParent
```

<a id="sym-1147385"></a>

## UE::WorldBookmark::Browser::ITreeItem::GetAssetPath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.cpp, строка 28 · function

```
FString UE::WorldBookmark::Browser::ITreeItem::GetAssetPath() const
```

AST с фрагментами · строки 28–43

```
30 Объявляет — TStringBuilder<256> FullPathBuilder;
32 Объявляет — const ITreeItem* CurrentItem = this;
33 Тело цикла — do
35   Если (!CurrentItem->GetAssetName().IsNone())
37     Вызывает FullPathBuilder.Prepend(CurrentItem->GetAssetName().ToString())
38     Вызывает FullPathBuilder.Prepend(TEXT("/"))
33 Условие продолжения — (CurrentItem = CurrentItem->GetParent(), CurrentItem)
42 Возвращает FString(FullPathBuilder)
```

<a id="sym-1147386"></a>

## UE::WorldBookmark::Browser::ITreeItem::Cast

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 22 · function

```
T * UE::WorldBookmark::Browser::ITreeItem::Cast()
```

AST · строки 22–25

```
24 Возвращает IsA<T>() ? StaticCast<T*>(this) : nullptr
```

<a id="sym-1147387"></a>

## UE::WorldBookmark::Browser::ITreeItem::Cast

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 29 · function

```
const T * UE::WorldBookmark::Browser::ITreeItem::Cast() const
```

AST · строки 29–32

```
31 Возвращает IsA<T>() ? StaticCast<const T*>(this) : nullptr
```

<a id="sym-1147388"></a>

## UE::WorldBookmark::Browser::ITreeItem::IsA

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 36 · function

```
bool UE::WorldBookmark::Browser::ITreeItem::IsA() const
```

Результат определяет оператор == для левого операнда TreeItemType и правого операнда T::Type.

AST · строки 36–39

```
38 Возвращает TreeItemType == T::Type
```

<a id="sym-1147389"></a>

## UE::WorldBookmark::Browser::ITreeItem::IsA

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 42 · function

```
bool UE::WorldBookmark::Browser::ITreeItem::IsA() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–45

```
44 Возвращает true
```

<a id="sym-1147390"></a>

## UE::WorldBookmark::Browser::ITreeItem::GetName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 47 · prototype

```
FName UE::WorldBookmark::Browser::ITreeItem::GetName() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147391"></a>

## UE::WorldBookmark::Browser::ITreeItem::GetAssetName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 49 · prototype

```
FName UE::WorldBookmark::Browser::ITreeItem::GetAssetName() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147392"></a>

## UE::WorldBookmark::Browser::ITreeItem::CanRename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 51 · prototype

```
bool UE::WorldBookmark::Browser::ITreeItem::CanRename() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147393"></a>

## UE::WorldBookmark::Browser::ITreeItem::TryRename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 53 · prototype

```
bool UE::WorldBookmark::Browser::ITreeItem::TryRename(FName InNewName,FText & OutErrorMessage) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147394"></a>

## UE::WorldBookmark::Browser::ITreeItem::Rename

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 55 · prototype

```
bool UE::WorldBookmark::Browser::ITreeItem::Rename(FName InNewName)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147395"></a>

## UE::WorldBookmark::Browser::ITreeItem::Delete

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 57 · prototype

```
bool UE::WorldBookmark::Browser::ITreeItem::Delete()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147396"></a>

## UE::WorldBookmark::Browser::ITreeItem::GetIconName

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 59 · prototype

```
FName UE::WorldBookmark::Browser::ITreeItem::GetIconName() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147397"></a>

## UE::WorldBookmark::Browser::ITreeItem::GetText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 61 · prototype

```
FText UE::WorldBookmark::Browser::ITreeItem::GetText() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147398"></a>

## UE::WorldBookmark::Browser::ITreeItem::GetTooltipText

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 63 · prototype

```
FText UE::WorldBookmark::Browser::ITreeItem::GetTooltipText() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147399"></a>

## UE::WorldBookmark::Browser::ITreeItem::ShowInContentBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 65 · prototype

```
void UE::WorldBookmark::Browser::ITreeItem::ShowInContentBrowser() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1147400"></a>

## UE::WorldBookmark::Browser::ITreeItem::DECLARE_DELEGATE

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 70 · prototype

```
UE::WorldBookmark::Browser::ITreeItem::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1147401"></a>

## UE::WorldBookmark::Browser::ITreeItem::GetParent

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 76 · prototype

```
ITreeItem * UE::WorldBookmark::Browser::ITreeItem::GetParent() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147383)

<a id="sym-1147402"></a>

## UE::WorldBookmark::Browser::ITreeItem::SetParent

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 78 · prototype

```
void UE::WorldBookmark::Browser::ITreeItem::SetParent(ITreeItem * InParent)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147384)

<a id="sym-1147403"></a>

## UE::WorldBookmark::Browser::ITreeItem::GetAssetPath

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 80 · prototype

```
FString UE::WorldBookmark::Browser::ITreeItem::GetAssetPath() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147385)

<a id="sym-1147404"></a>

## UE::WorldBookmark::Browser::ITreeItem::ITreeItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 86 · prototype

```
UE::WorldBookmark::Browser::ITreeItem::ITreeItem(ETreeItemType InType)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147381)

<a id="sym-1147405"></a>

## UE::WorldBookmark::Browser::ITreeItem::~ITreeItem

Source/Editor/WorldBookmark/Private/WorldBookmark/Browser/TreeItem.h, строка 87 · prototype

```
UE::WorldBookmark::Browser::ITreeItem::~ITreeItem()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147382)

<a id="sym-1147406"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogWorldBookmark)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1147407"></a>

## UWorldBookmark::UWorldBookmark

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 24 · function

```
UWorldBookmark::UWorldBookmark(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–27

```
25 Инициализирует — : Super(ObjectInitializer)
26 Пустое тело функции.
```

<a id="sym-1147408"></a>

## UWorldBookmark::PostInitProperties

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 29 · function

```
void UWorldBookmark::PostInitProperties()
```

AST · строки 29–43

```
31 Вызывает Super::PostInitProperties()
33 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
35   Записывает в BookmarkGuid значение FGuid::NewGuid()
36   Записывает в BookmarkAssetPath значение GetPathName()
38   Если (CanUpdate())
40     Вызывает Update()
```

<a id="sym-1147409"></a>

## UWorldBookmark::PostDuplicate

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 45 · function

```
void UWorldBookmark::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 45–51

```
47 Вызывает Super::PostDuplicate(bDuplicateForPIE)
49 Записывает в BookmarkGuid значение FGuid::NewGuid()
50 Записывает в BookmarkAssetPath значение GetPathName()
```

<a id="sym-1147410"></a>

## UWorldBookmark::PostLoad

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 53 · function

```
void UWorldBookmark::PostLoad()
```

AST · строки 53–59

```
55 Вызывает Super::PostLoad()
57 Вызывает check(BookmarkGuid.IsValid())
58 Записывает в BookmarkAssetPath значение GetPathName()
```

<a id="sym-1147411"></a>

## UWorldBookmark::PreSave

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 61 · function

```
void UWorldBookmark::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 61–65

```
63 Вызывает Super::PreSave(ObjectSaveContext)
64 Вызывает SaveConfig()
```

<a id="sym-1147412"></a>

## UWorldBookmark::OverridePerObjectConfigSection

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 67 · function

```
void UWorldBookmark::OverridePerObjectConfigSection(FString & SectionName)
```

AST · строки 67–70

```
69 Записывает в SectionName значение FString::Printf(TEXT("WorldBookmark %s"), *BookmarkGuid.ToString())
```

<a id="sym-1147413"></a>

## UWorldBookmark::GetWorldNameAssetTag

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 72 · function

```
FName UWorldBookmark::GetWorldNameAssetTag()
```

AST · строки 72–76

```
74 Объявляет — static const FName NAME_WorldName = "WorldName";
75 Возвращает NAME_WorldName
```

<a id="sym-1147414"></a>

## UWorldBookmark::GetCategoryAssetTag

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 78 · function

```
FName UWorldBookmark::GetCategoryAssetTag()
```

AST · строки 78–82

```
80 Объявляет — static const FName NAME_WorldBookmarkCategory = "WorldBookmarkCategory";
81 Возвращает NAME_WorldBookmarkCategory
```

<a id="sym-1147415"></a>

## UWorldBookmark::GetWorldFromAssetData

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 84 · function

```
FSoftObjectPath UWorldBookmark::GetWorldFromAssetData(const FAssetData & InAssetData)
```

AST · строки 84–96

```
86 Объявляет — FSoftObjectPath WorldPath;
88 Объявляет — FString WorldAssetName;
89 Если (InAssetData.GetTagValue(GetWorldNameAssetTag(), WorldAssetName))
91   Записывает в WorldPath значение FSoftObjectPath(WorldAssetName)
92   Вызывает UAssetRegistryHelpers::FixupRedirectedAssetPath(WorldPath)
95 Возвращает WorldPath
```

<a id="sym-1147416"></a>

## UWorldBookmark::GetAssetRegistryTags

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 98 · function

```
void UWorldBookmark::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 98–113

```
100 Вызывает Super::GetAssetRegistryTags(Context)
102 Если (EditorState.HasState<UWorldEditorState>())
104   Объявляет — TSoftObjectPtr<UWorld> World = EditorState.GetStateChecked<UWorldEditorState>().GetStateWorld();
105   Если (!World.IsNull())
107     Объявляет — FSoftObjectPath WorldPath = FSoftObjectPath(World.ToString());
108     Вызывает UAssetRegistryHelpers::FixupRedirectedAssetPath(WorldPath)
110     Вызывает Context.AddTag(FAssetRegistryTag(GetWorldNameAssetTag(), WorldPath.ToString(), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1147417"></a>

## UWorldBookmark::CanLoad

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 115 · function

```
bool UWorldBookmark::CanLoad(FText * FailureReason) const
```

AST · строки 115–148

```
117 Если (!GIsEditor)
119   Если (FailureReason)
121     Записывает в *FailureReason значение LOCTEXT("CanLoadFailure_NotInEditor", "Can't load bookmark outside of the editor")
124   Возвращает false
127 Если (GEditor->PlayWorld || GIsPlayInEditorWorld)
129   Если (FailureReason)
131     Записывает в *FailureReason значение LOCTEXT("CanLoadFailure_IsInPIE", "Can't load bookmark while in PIE")
134   Возвращает false
137 Если (!HasEditorStates())
139   Если (FailureReason)
141     Записывает в *FailureReason значение LOCTEXT("CanLoadFailure_IsUninitialized", "Can't load empty bookmark")
144   Возвращает false
147 Возвращает true
```

<a id="sym-1147418"></a>

## UWorldBookmark::Load

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 150 · function

```
void UWorldBookmark::Load()
```

Передаёт управление LoadStates с аргументами {}. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает LoadStates({})
```

<a id="sym-1147419"></a>

## UWorldBookmark::LoadStates

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 155 · function

```
void UWorldBookmark::LoadStates(const TArray<TSubclassOf<UEditorState>> & InStatesToLoad)
```

AST · строки 155–180

```
157 Объявляет — FText CanLoadFailureReason;
158 Если (CanLoad(&CanLoadFailureReason))
160   Вызывает UEditorStateSubsystem::Get()->RestoreEditorState(EditorState, InStatesToLoad)
162   Вызывает SetUserLastLoadedTimeStampUTC(FDateTime::UtcNow())
163   Вызывает SaveConfig()
165 Иначе
167   Если (GIsEditor)
169     Объявляет — FNotificationInfo Info(LOCTEXT("CantLoadBookmark", "Failed to load bookmark!"));
170     Записывает в Info.SubText значение CanLoadFailureReason
171     Записывает в Info.ExpireDuration значение 5.0f
172     Записывает в Info.bFireAndForget значение true
173     Записывает в Info.bUseLargeFont значение false
174     Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
175     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
178   Вызывает UE_LOGF(LogWorldBookmark, Error, "Failed to load bookmark: %ls", *CanLoadFailureReason.ToString())
```

<a id="sym-1147420"></a>

## UWorldBookmark::CanUpdate

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 182 · function

```
bool UWorldBookmark::CanUpdate(FText * FailureReason) const
```

AST · строки 182–226

```
184 Если (!GIsEditor)
186   Если (FailureReason)
188     Записывает в *FailureReason значение LOCTEXT("CanUpdateFailure_NotInEditor", "Can't update bookmark outside of the editor")
191   Возвращает false
194 Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
195 Если (CurrentWorld == nullptr)
197   Если (FailureReason)
199     Записывает в *FailureReason значение LOCTEXT("CanUpdateFailure_InvalidWorld", "Current world is invalid")
202   Возвращает false
205 Если (GEditor->PlayWorld || GIsPlayInEditorWorld)
207   Если (FailureReason)
209     Записывает в *FailureReason значение LOCTEXT("CanUpdateFailure_IsInPIE", "Can't update bookmark while in PIE")
212   Возвращает false
215 Если (FPackageName::IsTempPackage(CurrentWorld->GetPackage()->GetName()))
217   Если (FailureReason)
219     Записывает в *FailureReason значение LOCTEXT("CanUpdateFailure_UnsavedWorld", "Unsaved world")
222   Возвращает false
225 Возвращает true
```

<a id="sym-1147421"></a>

## UWorldBookmark::Update

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 228 · function

```
void UWorldBookmark::Update()
```

Передаёт управление UpdateStates с аргументами {}. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает UpdateStates({})
```

<a id="sym-1147422"></a>

## UWorldBookmark::UpdateStates

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 233 · function

```
void UWorldBookmark::UpdateStates(const TArray<TSubclassOf<UEditorState>> & InStatesToUpdate)
```

AST · строки 233–261

```
235 Объявляет — FText CanUpdateFailureReason;
236 Если (CanUpdate(&CanUpdateFailureReason))
238   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("UpdateWorldBookmarkTransaction", "Update World Bookmark"));
240   Вызывает Modify()
242   Вызывает UEditorStateSubsystem::Get()->CaptureEditorState(EditorState, InStatesToUpdate, this)
244   Вызывает PostEditChange()
246 Иначе
248   Если (GIsEditor)
250     Объявляет — FNotificationInfo Info(LOCTEXT("CantUpdateBookmark", "Failed to update bookmark!"));
251     Записывает в Info.SubText значение CanUpdateFailureReason
252     Записывает в Info.ExpireDuration значение 5.0f
253     Записывает в Info.bFireAndForget значение true
254     Записывает в Info.bUseLargeFont значение false
255     Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
256     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
259   Вызывает UE_LOGF(LogWorldBookmark, Error, "Failed to update bookmark: %ls", *CanUpdateFailureReason.ToString())
```

<a id="sym-1147423"></a>

## UWorldBookmark::HasEditorStates

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 263 · function

```
bool UWorldBookmark::HasEditorStates() const
```

Возвращает результат EditorState.HasStates без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает EditorState.HasStates()
```

<a id="sym-1147424"></a>

## UWorldBookmark::GetIsUserFavorite

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 268 · function

```
bool UWorldBookmark::GetIsUserFavorite() const
```

AST · строки 268–271

```
270 Возвращает bFavorite
```

<a id="sym-1147425"></a>

## UWorldBookmark::SetIsUserFavorite

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 273 · function

```
void UWorldBookmark::SetIsUserFavorite(bool bIsUserFavorite)
```

AST · строки 273–280

```
275 Если (bIsUserFavorite != bFavorite)
277   Записывает в bFavorite значение bIsUserFavorite
278   Вызывает SaveConfig()
```

<a id="sym-1147426"></a>

## UWorldBookmark::GetUserLastLoadedTimeStampUTC

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 282 · function

```
FDateTime UWorldBookmark::GetUserLastLoadedTimeStampUTC() const
```

AST · строки 282–285

```
284 Возвращает LastLoadedTimeStampUTC
```

<a id="sym-1147427"></a>

## UWorldBookmark::SetUserLastLoadedTimeStampUTC

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 287 · function

```
void UWorldBookmark::SetUserLastLoadedTimeStampUTC(const FDateTime & InLastLoadedTimeStampUTC)
```

AST · строки 287–291

```
289 Записывает в LastLoadedTimeStampUTC значение InLastLoadedTimeStampUTC
290 Вызывает SaveConfig()
```

<a id="sym-1147428"></a>

## UWorldBookmark::GetBookmarkCategory

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 293 · function

```
const FWorldBookmarkCategory & UWorldBookmark::GetBookmarkCategory() const
```

Возвращает результат UWorldBookmarkEditorSettings::GetCategory с аргументами CategoryGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 293–296

```
295 Возвращает UWorldBookmarkEditorSettings::GetCategory(CategoryGuid)
```

<a id="sym-1147429"></a>

## FWorldBookmarkCategory::FWorldBookmarkCategory

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 300 · function

```
FWorldBookmarkCategory::FWorldBookmarkCategory()
```

AST · строки 300–303

```
301 Инициализирует — : FWorldBookmarkCategory(TEXT("New Category"), FColor::MakeRandomSeededColor(GetTypeHash(FString(TEXT("New Category")))))
302 Пустое тело функции.
```

<a id="sym-1147430"></a>

## FWorldBookmarkCategory::FWorldBookmarkCategory

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 305 · function

```
FWorldBookmarkCategory::FWorldBookmarkCategory(FName InName,FColor InColor)
```

AST · строки 305–310

```
306 Инициализирует — : Name(InName) , Color(InColor) , Guid(InName == NAME_None ? FGuid() : FGuid::NewGuid())
309 Пустое тело функции.
```

<a id="sym-1147431"></a>

## FWorldBookmarkCategory::operator <

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmark.cpp, строка 312 · function

```
bool FWorldBookmarkCategory::operator <(const FWorldBookmarkCategory & Other) const
```

AST · строки 312–320

```
314 Если (Name.IsNone() || Other.Name.IsNone())
316   Возвращает Name.IsNone()
319 Возвращает Name.LexicalLess(Other.Name)
```

<a id="sym-1147432"></a>

## FWorldBookmarkCommands::FWorldBookmarkCommands

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkCommands.cpp, строка 7 · function

```
FWorldBookmarkCommands::FWorldBookmarkCommands()
```

AST · строки 7–15

```
8 Инициализирует — : TCommands<FWorldBookmarkCommands> ( "WorldBookmark", LOCTEXT("WorldBookmark", "World Bookmark"), NAME_None, FWorldBookmarkStyle::Get().GetStyleSetName() )
15 Пустое тело функции.
```

<a id="sym-1147433"></a>

## FWorldBookmarkCommands::RegisterCommands

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkCommands.cpp, строка 17 · function

```
void FWorldBookmarkCommands::RegisterCommands()
```

AST · строки 17–28

```
19 Вызывает UI_COMMAND(LoadBookmark, "Load Bookmark", "Load this bookmark and apply it's state to the world.", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(UpdateBookmark, "Update Bookmark", "Update this bookmark using the current state of the world.", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(AddToFavorite, "Add to Favorite", "Add this bookmark to your favorites.", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(RemoveFromFavorite, "Remove from Favorite", "Remove this bookmark from your favorites.", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(PlayFromLocation, "Play From Here", "Play from here.", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(MoveCameraToLocation, "Move Camera Here", "Move the camera to the selected location.", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(MoveBookmarkToNewFolder, "Move to New Folder", "Create a new folder containing the current selection.", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(CreateBookmarkInFolder, "Create Bookmark", "Create a new bookmark in the selected folder.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1147434"></a>

## FWorldBookmarkCommands::FWorldBookmarkCommands

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkCommands.h, строка 9 · prototype

```
FWorldBookmarkCommands::FWorldBookmarkCommands()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147432)

<a id="sym-1147435"></a>

## FWorldBookmarkCommands::RegisterCommands

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkCommands.h, строка 24 · prototype

```
void FWorldBookmarkCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147433)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1147436"></a>

## FWorldBookmarkDetailsCustomization::FWorldBookmarkDetailsCustomization

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 28 · function

```
FWorldBookmarkDetailsCustomization::FWorldBookmarkDetailsCustomization()
```

AST · строки 28–34

```
29 Инициализирует — : CachedDetailBuilder()
31 Вызывает GEditor->RegisterForUndo(this)
33 Записывает в OnWorldBookmarkEditorSettingsChangedHandle значение UWorldBookmarkEditorSettings::OnSettingsChanged().AddRaw(this, &FWorldBookmarkDetailsCustomization::OnWorldBookmarkSettingsChanged)
```

<a id="sym-1147437"></a>

## FWorldBookmarkDetailsCustomization::~FWorldBookmarkDetailsCustomization

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 36 · function

```
FWorldBookmarkDetailsCustomization::~FWorldBookmarkDetailsCustomization()
```

AST · строки 36–41

```
38 Вызывает GEditor->UnregisterForUndo(this)
40 Вызывает UWorldBookmarkEditorSettings::OnSettingsChanged().Remove(OnWorldBookmarkEditorSettingsChangedHandle)
```

<a id="sym-1147438"></a>

## FWorldBookmarkDetailsCustomization::MakeInstance

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 43 · function

```
TSharedRef<IDetailCustomization> FWorldBookmarkDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWorldBookmarkDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает MakeShareable(new FWorldBookmarkDetailsCustomization)
```

<a id="sym-1147439"></a>

## FWorldBookmarkDetailsCustomization::CustomizeDetails

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 48 · function

```
void FWorldBookmarkDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 48–123

```
50 Записывает в CachedDetailBuilder значение &DetailBuilder
52 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
53 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
54 Если (ObjectsBeingCustomized.Num() > 1)
56   Завершает вызов без значения
59 Записывает в WorldBookmark значение Cast<UWorldBookmark>(ObjectsBeingCustomized[0].Get())
60 Если (WorldBookmark == nullptr)
62   Завершает вызов без значения
65 Вызывает RefreshBookmarkCategoriesList()
68 Объявляет — TSharedRef<IPropertyHandle> GuidPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UWorldBookmark, CategoryGuid));
69 Объявляет — IDetailPropertyRow* GuidPropertyRow = DetailBuilder.EditDefaultProperty(GuidPropertyHandle);
71 Операция — GuidPropertyRow->CustomWidget() .NameContent() [ GuidPropertyHandle->CreatePropertyNameWidget() // Use the default name widget ] .ValueContent() .MinDesiredWidth(200) [ SAssignNew(CategoriesComboBox, SComboBox<TSharedPtr<FWorldBookmarkCategory>>) .OptionsSource(&KnownCategories) .OnGenerateWidget(this, &FWorldBookmarkDetailsCustomization::MakeCategoryComboWidget) .OnSelectionChanged(this, &FWorldBookmarkDetailsCustomization::OnCategoryChanged) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MaxWidth(20) [ SNew(SBox) .Visibility(this, &FWorldBookmarkDetailsCustomization::GetCategoryColorVisibility) .Padding(0, 0, 4, 0) [ SNew(SColorBlock) .Color(this, &FWorldBookmarkDetailsCustomization::GetCategoryColor) .CornerRadius(FVector4(4.0f, 4.0f, 4.0f, 4.0f)) .Size(FVector2D(20, 16)) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &FWorldBookmarkDetailsCustomization::GetCategoryText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
112 Объявляет — TArray<UEditorState*> SortedEditorStateObjects = WorldBookmark->EditorState.GetStates();
113 Вызывает SortedEditorStateObjects.Sort([](UEditorState& A, UEditorState& B) { return A.GetCategoryText().CompareTo(B.GetCategoryText()) < 0; })
118 Перебор — for (UEditorState* EditorStateObject : SortedEditorStateObjects)
120   Объявляет — IDetailCategoryBuilder& EditorStateObjectCategory = DetailBuilder.EditCategory(EditorStateObject->GetFName(), EditorStateObject->GetCategoryText());
121   Вызывает EditorStateObjectCategory.AddExternalObjects({ EditorStateObject }, EPropertyLocation::Default, FAddPropertyParams().HideRootObjectNode(true).CreateCategoryNodes(false))
```

<a id="sym-1147440"></a>

## FWorldBookmarkDetailsCustomization::CustomizeDetails::__anon7868d5cd0102

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 114 · function

```
FWorldBookmarkDetailsCustomization::CustomizeDetails::__anon7868d5cd0102(UEditorState& A, UEditorState& B)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — []
115 Возвращает A.GetCategoryText().CompareTo(B.GetCategoryText()) < 0
```

<a id="sym-1147441"></a>

## FWorldBookmarkDetailsCustomization::OnWorldBookmarkSettingsChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 125 · function

```
void FWorldBookmarkDetailsCustomization::OnWorldBookmarkSettingsChanged(UObject * InSettingsObj,FPropertyChangedEvent & InEvent)
```

Передаёт управление RefreshCustomDetail без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает RefreshCustomDetail()
```

<a id="sym-1147442"></a>

## FWorldBookmarkDetailsCustomization::RefreshCustomDetail

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 130 · function

```
void FWorldBookmarkDetailsCustomization::RefreshCustomDetail()
```

AST · строки 130–138

```
132 Если (CachedDetailBuilder)
134   Вызывает RefreshBookmarkCategoriesList()
136   Вызывает CachedDetailBuilder->ForceRefreshDetails()
```

<a id="sym-1147443"></a>

## FWorldBookmarkDetailsCustomization::RefreshBookmarkCategoriesList

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 140 · function

```
void FWorldBookmarkDetailsCustomization::RefreshBookmarkCategoriesList()
```

AST · строки 140–161

```
142 Вызывает KnownCategories.Reset()
145 Вызывает KnownCategories.Emplace(MakeShared<FWorldBookmarkCategory>(FWorldBookmarkCategory{ NAME_None, FColor::Black }))
148 Перебор — for (const FWorldBookmarkCategory& Category : UWorldBookmarkEditorSettings::GetCategories())
150   Вызывает KnownCategories.Emplace(MakeShared<FWorldBookmarkCategory>(Category))
154 Вызывает KnownCategories.Emplace(MakeShared<FWorldBookmarkCategory>(FWorldBookmarkCategory{ NAME_NewCategory, FColor::Black }))
157 Если (CategoriesComboBox)
159   Вызывает CategoriesComboBox->RefreshOptions()
```

<a id="sym-1147444"></a>

## FWorldBookmarkDetailsCustomization::PostUndo

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 163 · function

```
void FWorldBookmarkDetailsCustomization::PostUndo(bool bSuccess)
```

Передаёт управление RefreshCustomDetail без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–167

```
166 Вызывает RefreshCustomDetail()
```

<a id="sym-1147445"></a>

## FWorldBookmarkDetailsCustomization::PostRedo

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 169 · function

```
void FWorldBookmarkDetailsCustomization::PostRedo(bool bSuccess)
```

Передаёт управление RefreshCustomDetail без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–173

```
172 Вызывает RefreshCustomDetail()
```

<a id="sym-1147446"></a>

## FWorldBookmarkDetailsCustomization::GetCategoryColor

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 175 · function

```
FLinearColor FWorldBookmarkDetailsCustomization::GetCategoryColor() const
```

AST · строки 175–178

```
177 Возвращает WorldBookmark->GetBookmarkCategory().Color
```

<a id="sym-1147447"></a>

## FWorldBookmarkDetailsCustomization::GetCategoryColorVisibility

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 180 · function

```
EVisibility FWorldBookmarkDetailsCustomization::GetCategoryColorVisibility() const
```

AST · строки 180–183

```
182 Возвращает WorldBookmark->GetBookmarkCategory().Name.IsNone() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1147448"></a>

## FWorldBookmarkDetailsCustomization::GetCategoryText

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 185 · function

```
FText FWorldBookmarkDetailsCustomization::GetCategoryText() const
```

AST · строки 185–188

```
187 Возвращает FText::FromName(WorldBookmark->GetBookmarkCategory().Name)
```

<a id="sym-1147449"></a>

## FWorldBookmarkDetailsCustomization::MakeCategoryComboWidget

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 190 · function

```
TSharedRef<SWidget> FWorldBookmarkDetailsCustomization::MakeCategoryComboWidget(TSharedPtr<FWorldBookmarkCategory> InItem)
```

AST · строки 190–217

```
192 Объявляет — TSharedRef<SHorizontalBox> ItemWidget = SNew(SHorizontalBox);
194 Объявляет — const bool bShowColorBlock = (InItem->Name != NAME_None) && (InItem->Name != NAME_NewCategory);
195 Если (bShowColorBlock)
197   Операция — ItemWidget->AddSlot() .MaxWidth(16) [ SNew(SColorBlock) .Color(InItem->Color) .CornerRadius(FVector4(4.0f, 4.0f, 4.0f, 4.0f)) ]
206 Операция — ItemWidget->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(bShowColorBlock ? 4 : 0, 0, 0, 0) [ SNew(STextBlock) .Text(FText::FromName(InItem->Name)) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
216 Возвращает ItemWidget
```

<a id="sym-1147450"></a>

## FWorldBookmarkDetailsCustomization::OnCategoryChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 219 · function

```
void FWorldBookmarkDetailsCustomization::OnCategoryChanged(TSharedPtr<FWorldBookmarkCategory> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 219–258

```
221 Если (NewSelection.IsValid())
223   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeBookmarkCategory", "Change Bookmark Category"));
225   Объявляет — bool bShouldAssign = true;
226   Объявляет — FWorldBookmarkCategory CategoryToAssign = *NewSelection;
228   Если (CategoryToAssign.Name == NAME_NewCategory)
230     Объявляет — bool bCreatedNewCategory = CreateNewCategory(CategoryToAssign);
231     Если (bCreatedNewCategory)
233       Вызывает UWorldBookmarkEditorSettings::AddCategory(CategoryToAssign)
235     Иначе
237       Если (CachedDetailBuilder)
239         Вызывает CachedDetailBuilder->ForceRefreshDetails()
242     Записывает в bShouldAssign значение bCreatedNewCategory
245   Если (bShouldAssign && WorldBookmark->CategoryGuid != CategoryToAssign.Guid)
247     Вызывает WorldBookmark->Modify()
248     Записывает в WorldBookmark->CategoryGuid значение CategoryToAssign.Guid
250     Объявляет — TSharedRef<IPropertyHandle> GuidPropertyHandle = CachedDetailBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UWorldBookmark, CategoryGuid));
251     Вызывает GuidPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
253   Иначе
255     Вызывает Transaction.Cancel()
```

<a id="sym-1147451"></a>

## FWorldBookmarkDetailsCustomization::CreateNewCategory

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 260 · function

```
bool FWorldBookmarkDetailsCustomization::CreateNewCategory(FWorldBookmarkCategory & OutNewCategory)
```

AST · строки 260–354

```
262 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
264 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
265 Записывает в StructureViewArgs.bShowObjects значение true
266 Записывает в StructureViewArgs.bShowAssets значение true
267 Записывает в StructureViewArgs.bShowClasses значение true
268 Записывает в StructureViewArgs.bShowInterfaces значение true
270 Объявляет — FDetailsViewArgs ViewArgs;
271 Записывает в ViewArgs.bAllowSearch значение false
272 Записывает в ViewArgs.bHideSelectionTip значение false
273 Записывает в ViewArgs.bShowObjectLabel значение false
275 Объявляет — FWorldBookmarkCategory NewCategoryTemplate;
276 Записывает в NewCategoryTemplate.Color значение FColor::MakeRandomColor()
277 Объявляет — TSharedPtr<TStructOnScope<FWorldBookmarkCategory>> NewCategory;
278 Записывает в NewCategory значение MakeShared<TStructOnScope<FWorldBookmarkCategory>>()
279 Вызывает NewCategory->InitializeAs<FWorldBookmarkCategory>(NewCategoryTemplate)
281 Объявляет — TSharedPtr<IStructureDetailsView> DetailsView = PropertyEditorModule.CreateStructureDetailView(ViewArgs, StructureViewArgs, TSharedPtr<FStructOnScope>());
284 Вызывает DetailsView->SetStructureData(NewCategory)
286 Объявляет — bool bCreatedNewCategory = false;
288 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("NewWorldBookmarkCategoryTitle", "New World Bookmark Category")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false) .ClientSize(FVector2D(350, 450));
295 Вызывает Window->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block .Padding(2, 2, 2, 4) [ DetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8.f, 16.f) [ SNew(SUniformGridPanel) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) + SUniformGridPanel::Slot(0, 0) [ SNew(SPrimaryButton) .Text(LOCTEXT("Ok", "Ok")) .OnClicked_Lambda([&bCreatedNewCategory, Window] { bCreatedNewCategory = true; Window->RequestDestroyWindow(); return FReply::Handled(); }) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked_Lambda([&bCreatedNewCategory, Window] { bCreatedNewCategory = false; Window->RequestDestroyWindow(); return FReply::Handled(); }) ] ] )
340 Вызывает GEditor->EditorAddModalWindow(Window)
342 Если (bCreatedNewCategory)
344   Объявляет — const bool bValidCategoryName = NewCategory->Get()->Name.ToString().ToLower() != FName(NAME_None).ToString().ToLower() && NewCategory->Get()->Name.ToString().ToLower() != NAME_NewCategory.ToString().ToLower();
346   Записывает в bCreatedNewCategory значение bValidCategoryName
347   Если (bCreatedNewCategory)
349     Записывает в OutNewCategory значение FWorldBookmarkCategory(NewCategory->Get()->Name, NewCategory->Get()->Color)
353 Возвращает bCreatedNewCategory
```

<a id="sym-1147452"></a>

## FWorldBookmarkDetailsCustomization::CreateNewCategory::__anon7868d5cd0202

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 319 · function

```
FWorldBookmarkDetailsCustomization::CreateNewCategory::__anon7868d5cd0202
```

Лямбда AST · строки 319–323

```
318 Захват лямбды — [&bCreatedNewCategory, Window]
320 Записывает в bCreatedNewCategory значение true
321 Вызывает Window->RequestDestroyWindow()
322 Возвращает FReply::Handled()
```

<a id="sym-1147453"></a>

## FWorldBookmarkDetailsCustomization::CreateNewCategory::__anon7868d5cd0302

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 331 · function

```
FWorldBookmarkDetailsCustomization::CreateNewCategory::__anon7868d5cd0302
```

Лямбда AST · строки 331–335

```
330 Захват лямбды — [&bCreatedNewCategory, Window]
332 Записывает в bCreatedNewCategory значение false
333 Вызывает Window->RequestDestroyWindow()
334 Возвращает FReply::Handled()
```

<a id="sym-1147454"></a>

## FWorldBookmarkCategoryCustomization::MakeInstance

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 356 · function

```
TSharedRef<IPropertyTypeCustomization> FWorldBookmarkCategoryCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWorldBookmarkCategoryCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает MakeShareable(new FWorldBookmarkCategoryCustomization)
```

<a id="sym-1147455"></a>

## FWorldBookmarkCategoryCustomization::CustomizeHeader

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 361 · function

```
void FWorldBookmarkCategoryCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 361–398

```
363 Записывает в CachedStructPropertyHandle значение InStructPropertyHandle
366 Операция — InHeaderRow.NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .MaxWidth(20) [ SNew(SBox) .Padding(0, 0, 4, 0) [ SNew(SColorBlock) .Color_Lambda([this]() { return GetEditedCategory().Color; }) .CornerRadius(FVector4(4.0f, 4.0f, 4.0f, 4.0f)) .Size(FVector2D(16, 16)) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromName(GetEditedCategory().Name); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-1147456"></a>

## FWorldBookmarkCategoryCustomization::CustomizeHeader::__anon7868d5cd0402

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 383 · function

```
FWorldBookmarkCategoryCustomization::CustomizeHeader::__anon7868d5cd0402()
```

Лямбда AST · строки 383–383

```
383 Захват лямбды — [this]
383 Возвращает GetEditedCategory().Color
```

<a id="sym-1147457"></a>

## FWorldBookmarkCategoryCustomization::CustomizeHeader::__anon7868d5cd0502

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 394 · function

```
FWorldBookmarkCategoryCustomization::CustomizeHeader::__anon7868d5cd0502()
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — [this]
394 Возвращает FText::FromName(GetEditedCategory().Name)
```

<a id="sym-1147458"></a>

## FWorldBookmarkCategoryCustomization::GetEditedCategory

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 400 · function

```
const FWorldBookmarkCategory & FWorldBookmarkCategoryCustomization::GetEditedCategory() const
```

Границы Ctags · строки 400–406

```
402 Объявляет — TArray<void*> RawData;
403 Вызывает CachedStructPropertyHandle->AccessRawData(RawData)
404 Объявляет — FWorldBookmarkCategory* CurrentCategory = reinterpret_cast<FWorldBookmarkCategory*>(RawData[0]);
405 Возвращает CurrentCategory ? *CurrentCategory : FWorldBookmarkCategory::None
```

<a id="sym-1147459"></a>

## FWorldBookmarkCategoryCustomization::CustomizeChildren

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.cpp, строка 409 · function

```
void FWorldBookmarkCategoryCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 409–418

```
411 Объявляет — uint32 NumChildren;
412 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
414 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
416   Вызывает ChildBuilder.AddProperty(StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef())
```

<a id="sym-1147460"></a>

## FWorldBookmarkDetailsCustomization::MakeInstance

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FWorldBookmarkDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147438)

<a id="sym-1147461"></a>

## FWorldBookmarkDetailsCustomization::FWorldBookmarkDetailsCustomization

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 20 · prototype

```
FWorldBookmarkDetailsCustomization::FWorldBookmarkDetailsCustomization()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147436)

<a id="sym-1147462"></a>

## FWorldBookmarkDetailsCustomization::~FWorldBookmarkDetailsCustomization

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 21 · prototype

```
FWorldBookmarkDetailsCustomization::~FWorldBookmarkDetailsCustomization()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147437)

<a id="sym-1147463"></a>

## FWorldBookmarkDetailsCustomization::CustomizeDetails

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 25 · prototype

```
void FWorldBookmarkDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147439)

Комментарий исходника

```
~ Begin IDetailCustomization Interface.
```

<a id="sym-1147464"></a>

## FWorldBookmarkDetailsCustomization::PostUndo

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 29 · prototype

```
void FWorldBookmarkDetailsCustomization::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147444)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1147465"></a>

## FWorldBookmarkDetailsCustomization::PostRedo

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 30 · prototype

```
void FWorldBookmarkDetailsCustomization::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147445)

<a id="sym-1147466"></a>

## FWorldBookmarkDetailsCustomization::RefreshCustomDetail

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 33 · prototype

```
void FWorldBookmarkDetailsCustomization::RefreshCustomDetail()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147442)

<a id="sym-1147467"></a>

## FWorldBookmarkDetailsCustomization::MakeCategoryComboWidget

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 36 · prototype

```
TSharedRef<SWidget> FWorldBookmarkDetailsCustomization::MakeCategoryComboWidget(TSharedPtr<FWorldBookmarkCategory> InItem)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147449)

<a id="sym-1147468"></a>

## FWorldBookmarkDetailsCustomization::OnCategoryChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 38 · prototype

```
void FWorldBookmarkDetailsCustomization::OnCategoryChanged(TSharedPtr<FWorldBookmarkCategory> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147450)

<a id="sym-1147469"></a>

## FWorldBookmarkDetailsCustomization::CreateNewCategory

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 39 · prototype

```
bool FWorldBookmarkDetailsCustomization::CreateNewCategory(FWorldBookmarkCategory & OutNewCategory)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147451)

<a id="sym-1147470"></a>

## FWorldBookmarkDetailsCustomization::GetCategoryColor

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 41 · prototype

```
FLinearColor FWorldBookmarkDetailsCustomization::GetCategoryColor() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147446)

<a id="sym-1147471"></a>

## FWorldBookmarkDetailsCustomization::GetCategoryColorVisibility

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 42 · prototype

```
EVisibility FWorldBookmarkDetailsCustomization::GetCategoryColorVisibility() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147447)

<a id="sym-1147472"></a>

## FWorldBookmarkDetailsCustomization::GetCategoryText

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 43 · prototype

```
FText FWorldBookmarkDetailsCustomization::GetCategoryText() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147448)

<a id="sym-1147473"></a>

## FWorldBookmarkDetailsCustomization::OnWorldBookmarkSettingsChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 45 · prototype

```
void FWorldBookmarkDetailsCustomization::OnWorldBookmarkSettingsChanged(UObject * InSettings,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147441)

<a id="sym-1147474"></a>

## FWorldBookmarkDetailsCustomization::RefreshBookmarkCategoriesList

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 47 · prototype

```
void FWorldBookmarkDetailsCustomization::RefreshBookmarkCategoriesList()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147443)

<a id="sym-1147475"></a>

## FWorldBookmarkCategoryCustomization::MakeInstance

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 66 · prototype

```
TSharedRef<IPropertyTypeCustomization> FWorldBookmarkCategoryCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147454)

Комментарий исходника

```
Factory method to create an instance
```

<a id="sym-1147476"></a>

## FWorldBookmarkCategoryCustomization::CustomizeHeader

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 69 · prototype

```
void FWorldBookmarkCategoryCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147455)

Комментарий исходника

```
IPropertyTypeCustomization overrides
```

<a id="sym-1147477"></a>

## FWorldBookmarkCategoryCustomization::CustomizeChildren

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 70 · prototype

```
void FWorldBookmarkCategoryCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147459)

<a id="sym-1147478"></a>

## FWorldBookmarkCategoryCustomization::GetEditedCategory

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkDetailsCustomization.h, строка 72 · prototype

```
const FWorldBookmarkCategory & FWorldBookmarkCategoryCustomization::GetEditedCategory() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147458)

<a id="sym-1147479"></a>

## UWorldBookmarkEditorSettings::OnSettingsChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.cpp, строка 7 · function

```
UDeveloperSettings::FOnSettingsChanged & UWorldBookmarkEditorSettings::OnSettingsChanged()
```

Границы Ctags · строки 7–11

```
9 Объявляет — UWorldBookmarkEditorSettings& Settings = *GetMutableDefault<UWorldBookmarkEditorSettings>();
10 Возвращает Settings.OnSettingChanged()
```

<a id="sym-1147480"></a>

## UWorldBookmarkEditorSettings::GetCategory

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.cpp, строка 13 · function

```
const FWorldBookmarkCategory & UWorldBookmarkEditorSettings::GetCategory(const FGuid & InCategoryGuid)
```

Границы Ctags · строки 13–27

```
15 Объявляет — const UWorldBookmarkEditorSettings& Settings = *GetDefault<UWorldBookmarkEditorSettings>();
16 Объявляет — const FWorldBookmarkCategory* FoundCategory = Settings.Categories.FindByPredicate([&InCategoryGuid](const FWorldBookmarkCategory& InCategory) { return InCategory.Guid == InCategoryGuid; });
21 Если (FoundCategory)
23   Возвращает *FoundCategory
26 Возвращает FWorldBookmarkCategory::None
```

<a id="sym-1147481"></a>

## UWorldBookmarkEditorSettings::GetCategory::__anon705b2fe60102

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.cpp, строка 17 · function

```
UWorldBookmarkEditorSettings::GetCategory::__anon705b2fe60102(const FWorldBookmarkCategory& InCategory)
```

Лямбда AST · строки 17–19

```
16 Захват лямбды — [&InCategoryGuid]
18 Возвращает InCategory.Guid == InCategoryGuid
```

<a id="sym-1147482"></a>

## UWorldBookmarkEditorSettings::AddCategory

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.cpp, строка 29 · function

```
void UWorldBookmarkEditorSettings::AddCategory(const FWorldBookmarkCategory & InCategory)
```

AST · строки 29–56

```
31 Объявляет — UWorldBookmarkEditorSettings* Settings = GetMutableDefault<UWorldBookmarkEditorSettings>();
32 Вызывает Settings->SetFlags(RF_Transactional)
34 Объявляет — FWorldBookmarkCategory* ExistingCategory = Settings->Categories.FindByPredicate([&InCategory](const FWorldBookmarkCategory& Category) { return Category.Guid == InCategory.Guid; });
39 Объявляет — bool bSettingsChanged = !ExistingCategory || (ExistingCategory->Name != InCategory.Name && ExistingCategory->Color != InCategory.Color);
40 Если (bSettingsChanged)
42   Вызывает Settings->Modify()
44   Если (ExistingCategory)
46     Записывает в ExistingCategory->Name значение InCategory.Name
47     Записывает в ExistingCategory->Color значение InCategory.Color
49   Иначе
51     Вызывает Settings->Categories.Add(InCategory)
54   Вызывает Settings->PostEditChange()
```

<a id="sym-1147483"></a>

## UWorldBookmarkEditorSettings::AddCategory::__anon705b2fe60202

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.cpp, строка 35 · function

```
UWorldBookmarkEditorSettings::AddCategory::__anon705b2fe60202(const FWorldBookmarkCategory& Category)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [&InCategory]
36 Возвращает Category.Guid == InCategory.Guid
```

<a id="sym-1147484"></a>

## UWorldBookmarkEditorSettings::PostEditChangeProperty

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.cpp, строка 58 · function

```
void UWorldBookmarkEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 58–69

```
61 Вызывает Categories.StableSort([](const FWorldBookmarkCategory& LHS, const FWorldBookmarkCategory& RHS) { return LHS.Name.LexicalLess(RHS.Name); })
66 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
68 Вызывает TryUpdateDefaultConfigFile()
```

<a id="sym-1147485"></a>

## UWorldBookmarkEditorSettings::PostEditChangeProperty::__anon705b2fe60302

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.cpp, строка 62 · function

```
UWorldBookmarkEditorSettings::PostEditChangeProperty::__anon705b2fe60302(const FWorldBookmarkCategory& LHS, const FWorldBookmarkCategory& RHS)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Возвращает LHS.Name.LexicalLess(RHS.Name)
```

<a id="sym-1147486"></a>

## UWorldBookmarkEditorSettings::GetCategories

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.cpp, строка 71 · function

```
const TArray<FWorldBookmarkCategory> & UWorldBookmarkEditorSettings::GetCategories()
```

Границы Ctags · строки 71–74

```
73 Возвращает GetDefault<UWorldBookmarkEditorSettings>()->Categories
```

<a id="sym-1147487"></a>

## UWorldBookmarkEditorPerProjectUserSettings::UWorldBookmarkEditorPerProjectUserSettings

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.cpp, строка 76 · function

```
UWorldBookmarkEditorPerProjectUserSettings::UWorldBookmarkEditorPerProjectUserSettings()
```

AST · строки 76–80

```
78 Записывает в bEnableDefaultBookmarks значение true
79 Записывает в bEnableHomeBookmark значение true
```

<a id="sym-1147488"></a>

## UWorldBookmarkEditorSettings::DECLARE_MULTICAST_DELEGATE

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.h, строка 18 · prototype

```
UWorldBookmarkEditorSettings::DECLARE_MULTICAST_DELEGATE(UWorldBookmarkEditorSettingsChanged)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (UWorldBookmarkEditorSettingsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1147489"></a>

## UWorldBookmarkEditorSettings::GetCategory

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.h, строка 22 · prototype

```
const FWorldBookmarkCategory & UWorldBookmarkEditorSettings::GetCategory(const FGuid & InCategoryGuid)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147480)

<a id="sym-1147490"></a>

## UWorldBookmarkEditorSettings::AddCategory

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.h, строка 23 · prototype

```
void UWorldBookmarkEditorSettings::AddCategory(const FWorldBookmarkCategory & InCategory)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147482)

<a id="sym-1147491"></a>

## UWorldBookmarkEditorSettings::GetCategories

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.h, строка 25 · prototype

```
const TArray<FWorldBookmarkCategory> & UWorldBookmarkEditorSettings::GetCategories()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147486)

<a id="sym-1147492"></a>

## UWorldBookmarkEditorSettings::PostEditChangeProperty

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.h, строка 28 · prototype

```
void UWorldBookmarkEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147484)

<a id="sym-1147493"></a>

## UWorldBookmarkEditorPerProjectUserSettings::UWorldBookmarkEditorPerProjectUserSettings

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkEditorSettings.h, строка 42 · prototype

```
UWorldBookmarkEditorPerProjectUserSettings::UWorldBookmarkEditorPerProjectUserSettings()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147487)

<a id="sym-1147494"></a>

## UWorldBookmarkFactory::UWorldBookmarkFactory

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkFactory.cpp, строка 11 · function

```
UWorldBookmarkFactory::UWorldBookmarkFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–19

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в SupportedClass значение UWorldBookmark::StaticClass()
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
18 Записывает в bEditorImport значение false
```

<a id="sym-1147495"></a>

## UWorldBookmarkFactory::FactoryCreateNew

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkFactory.cpp, строка 21 · function

```
UObject * UWorldBookmarkFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 21–26

```
23 Объявляет — UWorldBookmark* Bookmark = NewObject<UWorldBookmark>(InParent, Name, Flags);
24 Вызывает check(Bookmark)
25 Возвращает Bookmark
```

<a id="sym-1147496"></a>

## UWorldBookmarkFactory::FactoryCreateNew

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkFactory.h, строка 21 · prototype

```
UObject * UWorldBookmarkFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147495)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1147497"></a>

## IMPLEMENT_MODULE

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FWorldBookmarkModule,WorldBookmark)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1147498"></a>

## __anon3ad2a5740102

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 42 · function

```
__anon3ad2a5740102(const TArray<FString>& Args)
```

Лямбда AST · строки 42–45

```
41 Захват лямбды — []
43 Объявляет — FString Str = FWorldBookmarkModule::CaptureToString();
44 Вызывает UE_LOGF(LogWorldBookmark, Display, "Restore the bookmark with 'WorldBookmark.Restore' and the following argument:\n%ls", *Str)
```

<a id="sym-1147499"></a>

## __anon3ad2a5740202

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 52 · function

```
__anon3ad2a5740202(const TArray<FString>& Args)
```

Лямбда AST · строки 52–55

```
51 Захват лямбды — []
53 Вызывает FWorldBookmarkModule::CaptureToClipboard()
54 Вызывает UE_LOGF(LogWorldBookmark, Display, "WorldBookmark captured to clipboard")
```

<a id="sym-1147500"></a>

## __anon3ad2a5740302

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 62 · function

```
__anon3ad2a5740302(const TArray<FString>& Args)
```

Лямбда AST · строки 62–85

```
61 Захват лямбды — []
63 Объявляет — TArray<FString> History;
64 Вызывает IConsoleManager::Get().GetConsoleHistory(TEXT(""), History)
66 Объявляет — bool bRestoredFromConsoleHistory = false;
69 Если (!History.IsEmpty())
71   Объявляет — FString BookmarkString = History.Last();
72   Если (BookmarkString.RemoveFromStart(TEXT("WorldBookmark.Restore ")))
74     Записывает в bRestoredFromConsoleHistory значение true
75     Вызывает FWorldBookmarkModule::RestoreFromString(BookmarkString)
81 Если (!bRestoredFromConsoleHistory && Args.Num() == 1)
83   Вызывает FWorldBookmarkModule::RestoreFromString(Args[0])
```

<a id="sym-1147501"></a>

## __anon3ad2a5740402

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 92 · function

```
__anon3ad2a5740402(const TArray<FString>& Args)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — []
93 Вызывает FWorldBookmarkModule::RestoreFromClipboard()
```

<a id="sym-1147502"></a>

## FWorldBookmarkModule::StartupModule

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 97 · function

```
void FWorldBookmarkModule::StartupModule()
```

AST · строки 97–126

```
99 Вызывает FEditorDelegates::OnEditorBoot.AddLambda([this](double) { FWorldBookmarkCommands::Register(); FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor"); LevelEditorModule.OnRegisterTabs().AddRaw(this, &FWorldBookmarkModule::RegisterWorldBookmarkBrowserTab); FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor"); ClassesToUnregisterOnShutdown.Add(UWorldBookmark::StaticClass()->GetFName()); PropertyModule.RegisterCustomClassLayout(UWorldBookmark::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FWorldBookmarkDetailsCustomization::MakeInstance)); StructsToUnregisterOnShutdown.Add(FWorldBookmarkCategory::StaticStruct()->GetFName()); PropertyModule.RegisterCustomPropertyTypeLayout(FWorldBookmarkCategory::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWorldBookmarkCategoryCustomization::MakeInstance)); // When deleting a world, also delete associated bookmarks OnAddExtraObjectsToDeleteDelegateHandle = FEditorDelegates::OnAddExtraObjectsToDelete.AddRaw(this, &FWorldBookmarkModule::OnAddExtraObjectsToDelete); // Override the loading of the default startup map if the user specified a Home Bookmark OnEditorLoadDefaultStartupMapHandle = FEditorDelegates::OnEditorLoadDefaultStartupMap.AddRaw(this, &FWorldBookmarkModule::OnEditorLoadDefaultStartupMap); // Listen for map change events OnMapChangedHandle = LevelEditorModule.OnMapChanged().AddRaw(this, &FWorldBookmarkModule::OnMapChanged); // Validate level default bookmark changes OnDefaultBookmarkChangedHandle = AWorldSettings::OnDefaultBookmarkChanged.AddRaw(this, &FWorldBookmarkModule::OnDefaultBookmarkChanged); })
```

<a id="sym-1147503"></a>

## FWorldBookmarkModule::StartupModule::__anon3ad2a5740502

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 100 · function

```
FWorldBookmarkModule::StartupModule::__anon3ad2a5740502(double)
```

Лямбда AST · строки 100–125

```
99 Захват лямбды — [this]
101 Вызывает FWorldBookmarkCommands::Register()
103 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
104 Вызывает LevelEditorModule.OnRegisterTabs().AddRaw(this, &FWorldBookmarkModule::RegisterWorldBookmarkBrowserTab)
106 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
108 Вызывает ClassesToUnregisterOnShutdown.Add(UWorldBookmark::StaticClass()->GetFName())
109 Вызывает PropertyModule.RegisterCustomClassLayout(UWorldBookmark::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FWorldBookmarkDetailsCustomization::MakeInstance))
111 Вызывает StructsToUnregisterOnShutdown.Add(FWorldBookmarkCategory::StaticStruct()->GetFName())
112 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FWorldBookmarkCategory::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWorldBookmarkCategoryCustomization::MakeInstance))
115 Записывает в OnAddExtraObjectsToDeleteDelegateHandle значение FEditorDelegates::OnAddExtraObjectsToDelete.AddRaw(this, &FWorldBookmarkModule::OnAddExtraObjectsToDelete)
118 Записывает в OnEditorLoadDefaultStartupMapHandle значение FEditorDelegates::OnEditorLoadDefaultStartupMap.AddRaw(this, &FWorldBookmarkModule::OnEditorLoadDefaultStartupMap)
121 Записывает в OnMapChangedHandle значение LevelEditorModule.OnMapChanged().AddRaw(this, &FWorldBookmarkModule::OnMapChanged)
124 Записывает в OnDefaultBookmarkChangedHandle значение AWorldSettings::OnDefaultBookmarkChanged.AddRaw(this, &FWorldBookmarkModule::OnDefaultBookmarkChanged)
```

<a id="sym-1147504"></a>

## FWorldBookmarkModule::ShutdownModule

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 128 · function

```
void FWorldBookmarkModule::ShutdownModule()
```

AST · строки 128–165

```
130 Если (GIsEditor && !IsRunningCommandlet())
132   Если (FLevelEditorModule* LevelEditorModule = FModuleManager::Get().GetModulePtr<FLevelEditorModule>("LevelEditor"))
134     Вызывает LevelEditorModule->OnRegisterTabs().RemoveAll(this)
136     Если (TSharedPtr<FTabManager> TabManager = LevelEditorModule->GetLevelEditorTabManager())
138       Вызывает TabManager->UnregisterTabSpawner(WorldBookmarkBrowserTabId)
141     Вызывает LevelEditorModule->OnMapChanged().Remove(OnMapChangedHandle)
144   Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
146     Перебор — for (const FName& ClassName : ClassesToUnregisterOnShutdown)
148       Вызывает PropertyModule->UnregisterCustomClassLayout(ClassName)
151     Перебор — for (const FName& StructName : StructsToUnregisterOnShutdown)
153       Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(StructName)
157   Вызывает AWorldSettings::OnDefaultBookmarkChanged.Remove(OnDefaultBookmarkChangedHandle)
159   Вызывает ClassesToUnregisterOnShutdown.Empty()
160   Вызывает StructsToUnregisterOnShutdown.Empty()
162   Вызывает FEditorDelegates::OnAddExtraObjectsToDelete.Remove(OnAddExtraObjectsToDeleteDelegateHandle)
163   Вызывает FEditorDelegates::OnEditorLoadDefaultStartupMap.Remove(OnEditorLoadDefaultStartupMapHandle)
```

<a id="sym-1147505"></a>

## FWorldBookmarkModule::RegisterWorldBookmarkBrowserTab

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 167 · function

```
void FWorldBookmarkModule::RegisterWorldBookmarkBrowserTab(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 167–179

```
169 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
171 Объявляет — const FSlateIcon WorldPartitionIcon(FWorldBookmarkStyle::Get().GetStyleSetName(), "WorldBookmark.TabIcon");
173 Вызывает InTabManager->RegisterTabSpawner(WorldBookmarkBrowserTabId, FOnSpawnTab::CreateRaw(this, &FWorldBookmarkModule::SpawnWorldBookmarkBrowserTab)) .SetDisplayName(LOCTEXT("WorldBookmarks", "World Bookmarks")) .SetTooltipText(LOCTEXT("WorldBookmarksTooltipText", "Open the World Bookmarks browser.")) .SetGroup(MenuStructure.GetLevelEditorWorldPartitionCategory()) .SetIcon(WorldPartitionIcon)
```

<a id="sym-1147506"></a>

## FWorldBookmarkModule::SpawnWorldBookmarkBrowserTab

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 181 · function

```
TSharedRef<SDockTab> FWorldBookmarkModule::SpawnWorldBookmarkBrowserTab(const FSpawnTabArgs & Args)
```

AST · строки 181–191

```
183 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .Label(LOCTEXT("WorldBookmarkBrowserTab", "World Bookmarks")) [ CreateWorldBookmarkBrowser() ];
190 Возвращает NewTab
```

<a id="sym-1147507"></a>

## FWorldBookmarkModule::CreateWorldBookmarkBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 193 · function

```
TSharedRef<SWidget> FWorldBookmarkModule::CreateWorldBookmarkBrowser()
```

Возвращает результат SNew с аргументами UE::WorldBookmark::Browser::SWorldBookmarkBrowser. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает SNew(UE::WorldBookmark::Browser::SWorldBookmarkBrowser)
```

<a id="sym-1147508"></a>

## FWorldBookmarkModule::OnAddExtraObjectsToDelete

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 198 · function

```
void FWorldBookmarkModule::OnAddExtraObjectsToDelete(const TArray<UObject * > & InObjectsToDelete,TSet<UObject * > & OutSecondaryObjects)
```

AST · строки 198–260

```
201 Объявляет — TArray<const UWorld*> WorldsPendingDelete;
202 Перебор — for (const UObject* Object : InObjectsToDelete)
204   Если (const UWorld* World = Cast<UWorld>(Object))
206     Вызывает WorldsPendingDelete.Add(World)
211 Если (!WorldsPendingDelete.IsEmpty())
214   Объявляет — FARFilter ArFilter;
215   Вызывает ArFilter.ClassPaths.Add(UWorldBookmark::StaticClass()->GetClassPathName())
216   Записывает в ArFilter.bRecursiveClasses значение true
217   Перебор — for (const UWorld* WorldPendingDelete : WorldsPendingDelete)
219     Вызывает ArFilter.TagsAndValues.Emplace(UWorldBookmark::GetWorldNameAssetTag(), WorldPendingDelete->GetPathName())
221   Объявляет — TArray<FAssetData> AssetsData;
222   Вызывает IAssetRegistry::GetChecked().GetAssets(ArFilter, AssetsData)
225   Если (!AssetsData.IsEmpty())
227     Объявляет — FTextBuilder TextBuilder;
229     Объявляет — int32 NbLines = 0;
230     Объявляет — const int32 MaxNbLines = 5;
231     Перебор — for (const FAssetData& AssetData : AssetsData)
233       Если (++NbLines > MaxNbLines)
235         Вызывает TextBuilder.AppendLineFormat(LOCTEXT("DeleteMatchingBookmarks_OverflowList", "    ({0} more assets...)"), FText::AsNumber(AssetsData.Num() - MaxNbLines))
236         Выходит из ближайшего цикла или switch — break;
239       Вызывает TextBuilder.AppendLineFormat(LOCTEXT("DeleteMatchingBookmarks_AssetList", "    {0}"), FText::FromString(AssetData.PackageName.ToString()))
242     Объявляет — const FText AllAssetsText = TextBuilder.ToText();
243     Объявляет — const FText MessageBoxTitle = LOCTEXT("DeleteMatchingBookmarks_Title", "Delete World Bookmark(s)?");
244     Объявляет — const FText MessageBoxTextSingleAsset = FText::Format(LOCTEXT("DeleteMatchingBookmark_Text", "This world is referenced by a World Bookmark. Do you wish to delete this asset too?\n{0}"), AllAssetsText);
245     Объявляет — const FText MessageBoxTextMultipleAssets = FText::Format(LOCTEXT("DeleteMatchingBookmarks_Text", "This world is referenced by {0} World Bookmarks. Do you wish to delete those assets too?\n{1}"), FText::AsNumber(AssetsData.Num()), AllAssetsText);
247     Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgCategory::Info, EAppMsgType::YesNo, AssetsData.Num() > 1 ? MessageBoxTextMultipleAssets : MessageBoxTextSingleAsset, MessageBoxTitle);
248     Если (Response == EAppReturnType::Yes)
250       Перебор — for (const FAssetData& AssetData : AssetsData)
252         Если (UWorldBookmark* WorldBookmark = Cast<UWorldBookmark>(AssetData.GetAsset()))
254           Вызывает OutSecondaryObjects.Add(WorldBookmark)
```

<a id="sym-1147509"></a>

## FWorldBookmarkModule::OnMapChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 262 · function

```
void FWorldBookmarkModule::OnMapChanged(UWorld * InWorld,EMapChangeType InMapChangeType)
```

AST · строки 262–291

```
264 Если (InMapChangeType != EMapChangeType::LoadMap)
266   Завершает вызов без значения
270 Объявляет — const UWorldBookmarkEditorPerProjectUserSettings* Settings = GetDefault<UWorldBookmarkEditorPerProjectUserSettings>();
271 Если (Settings->bEnableDefaultBookmarks)
274   Если (!UEditorStateSubsystem::Get()->IsRestoringEditorState())
276     Если (IsDefaultBookmarkValid(InWorld->GetWorldSettings()))
279       Если (UWorldBookmark* WorldBookmark = Cast<UWorldBookmark>(InWorld->GetWorldSettings()->GetDefaultBookmark()))
281         Вызывает UE_LOGF(LogWorldBookmark, Display, "Loading default bookmark %ls", *WorldBookmark->GetPathName())
282         Вызывает WorldBookmark->Load()
285     Иначе
287       Вызывает ShowInvalidDefaultBookmarkNotification(LOCTEXT("DefaultBookmarkIncorrectWorld_OnMapChanged", "Default bookmark not applied"))
```

<a id="sym-1147510"></a>

## FWorldBookmarkModule::OnDefaultBookmarkChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 293 · function

```
void FWorldBookmarkModule::OnDefaultBookmarkChanged(AWorldSettings * InWorldSettings)
```

AST · строки 293–300

```
295 Если (!IsDefaultBookmarkValid(InWorldSettings))
297   Вызывает ShowInvalidDefaultBookmarkNotification(LOCTEXT("DefaultBookmarkIncorrectWorld_OnDefaultBookmarkChanged", "Invalid default bookmark"))
298   Вызывает InWorldSettings->SetDefaultBookmark(nullptr)
```

<a id="sym-1147511"></a>

## FWorldBookmarkModule::IsDefaultBookmarkValid

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 302 · function

```
bool FWorldBookmarkModule::IsDefaultBookmarkValid(const AWorldSettings * InWorldSettings) const
```

AST · строки 302–314

```
304 Объявляет — UWorldBookmark* WorldBookmark = InWorldSettings ? Cast<UWorldBookmark>(InWorldSettings->GetDefaultBookmark()) : nullptr;
305 Если (!WorldBookmark)
307   Возвращает true
311 Объявляет — const UWorldEditorState* WorldEditorState = WorldBookmark->GetEditorState<UWorldEditorState>();
312 Объявляет — TSoftObjectPtr<UWorld> BookmarkWorld = WorldEditorState ? WorldEditorState->GetStateWorld() : nullptr;
313 Возвращает BookmarkWorld == InWorldSettings->GetWorld()
```

<a id="sym-1147512"></a>

## FWorldBookmarkModule::ShowInvalidDefaultBookmarkNotification

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 316 · function

```
void FWorldBookmarkModule::ShowInvalidDefaultBookmarkNotification(const FText & InNotificationTitle) const
```

AST · строки 316–333

```
319 Объявляет — FNotificationInfo Info(InNotificationTitle);
320 Записывает в Info.SubText значение LOCTEXT("DefaultBookmarkIncorrectWorld_NotificationSubText", "The default bookmark is referencing another world")
321 Записывает в Info.ExpireDuration значение 5.0f
322 Записывает в Info.bFireAndForget значение true
323 Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
324 Записывает в Info.HyperlinkText значение LOCTEXT("DefaultBookmarkIncorrectWorld_ShowWorldSettings", "Show World Settings")
325 Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([=]() { // Open the World Settings tab FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor"); LevelEditorModule.GetLevelEditorTabManager()->TryInvokeTab(FName("WorldSettingsTab")); })
332 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1147513"></a>

## FWorldBookmarkModule::ShowInvalidDefaultBookmarkNotification::__anon3ad2a5740602

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 326 · function

```
FWorldBookmarkModule::ShowInvalidDefaultBookmarkNotification::__anon3ad2a5740602()
```

Лямбда AST · строки 326–330

```
325 Захват лямбды — [=]
328 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
329 Вызывает LevelEditorModule.GetLevelEditorTabManager()->TryInvokeTab(FName("WorldSettingsTab"))
```

<a id="sym-1147514"></a>

## FWorldBookmarkModule::OnEditorLoadDefaultStartupMap

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 335 · function

```
void FWorldBookmarkModule::OnEditorLoadDefaultStartupMap(FCanLoadMap & InOutCanLoadDefaultStartupMap)
```

AST · строки 335–357

```
337 Объявляет — const UWorldBookmarkEditorPerProjectUserSettings* Settings = GetDefault<UWorldBookmarkEditorPerProjectUserSettings>();
338 Если (Settings->bEnableHomeBookmark)
340   Если (UWorldBookmark* HomeBookmark = Settings->HomeBookmark.LoadSynchronous())
342     Вызывает UE_LOGF(LogWorldBookmark, Display, "Loading home bookmark %ls", *Settings->HomeBookmark.ToString())
343     Вызывает HomeBookmark->Load()
347     Если (const UWorldEditorState* WorldEditorState = HomeBookmark->GetEditorState<UWorldEditorState>())
349       Объявляет — TSoftObjectPtr<UWorld> BookmarkWorld = WorldEditorState->GetStateWorld();
350       Если (GEditor->GetEditorWorldContext().World() == BookmarkWorld)
352         Вызывает InOutCanLoadDefaultStartupMap.SetFalse()
```

<a id="sym-1147515"></a>

## FBookmarkTextExport::ExportPropertyToJSon

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 361 · function

```
TSharedPtr<FJsonValue> FBookmarkTextExport::ExportPropertyToJSon(FProperty * Property,const void * Value)
```

AST · строки 361–398

```
363 Объявляет — static const UScriptStruct* BoxStruct = FindObject<UScriptStruct>(nullptr, TEXT("/Script/CoreUObject.Box"), EFindObjectFlags::ExactClass);
364 Объявляет — static const UScriptStruct* VectorStruct = FindObject<UScriptStruct>(nullptr, TEXT("/Script/CoreUObject.Vector"), EFindObjectFlags::ExactClass);
365 Объявляет — static const UScriptStruct* RotatorStruct = FindObject<UScriptStruct>(nullptr, TEXT("/Script/CoreUObject.Rotator"), EFindObjectFlags::ExactClass);
367 Если (FStructProperty* PropertyAsStruct = CastField<FStructProperty>(Property))
369   Объявляет — auto Round = [](double Val) { return FMath::RoundToInt(Val * 100) / 100.0; };
374   Если (PropertyAsStruct->Struct == BoxStruct)
376     Объявляет — FBox Box;
377     Вызывает PropertyAsStruct->CopySingleValue(&Box, Value)
378     Объявляет — FString AsString = Box.IsValid ? FString::Printf(TEXT("%.2f %.2f %.2f %.2f %.2f %.2f"), Round(Box.Min.X), Round(Box.Min.Y), Round(Box.Min.Z), Round(Box.Max.X), Round(Box.Max.Y), Round(Box.Min.Z)) : TEXT("");
379     Возвращает MakeShared<FJsonValueString>(*AsString)
381   Иначе
381     Если (PropertyAsStruct->Struct == VectorStruct)
383       Объявляет — FVector Vec;
384       Вызывает PropertyAsStruct->CopySingleValue(&Vec, Value)
385       Объявляет — FString AsString = !Vec.IsNearlyZero() ? FString::Printf(TEXT("%.2f %.2f %.2f"), Round(Vec.X), Round(Vec.Y), Round(Vec.Z)) : TEXT("");
386       Возвращает MakeShared<FJsonValueString>(*AsString)
388     Иначе
388       Если (PropertyAsStruct->Struct == RotatorStruct)
390         Объявляет — FRotator Rot;
391         Вызывает PropertyAsStruct->CopySingleValue(&Rot, Value)
392         Объявляет — FString AsString = !Rot.IsNearlyZero() ? FString::Printf(TEXT("%.2f %.2f %.2f"), Round(Rot.Pitch), Round(Rot.Yaw), Round(Rot.Roll)) : TEXT("");
393         Возвращает MakeShared<FJsonValueString>(*AsString)
397 Возвращает nullptr
```

<a id="sym-1147516"></a>

## FBookmarkTextExport::ExportPropertyToJSon::__anon3ad2a5740702

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 370 · function

```
FBookmarkTextExport::ExportPropertyToJSon::__anon3ad2a5740702(double Val)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — []
371 Возвращает FMath::RoundToInt(Val * 100) / 100.0
```

<a id="sym-1147517"></a>

## FBookmarkTextExport::ImportPropertyFromJSon

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 400 · function

```
bool FBookmarkTextExport::ImportPropertyFromJSon(const TSharedPtr<FJsonValue> & JsonValue,FProperty * Property,void * Value)
```

AST · строки 400–450

```
402 Объявляет — static const UScriptStruct* BoxStruct = FindObject<UScriptStruct>(nullptr, TEXT("/Script/CoreUObject.Box"), EFindObjectFlags::ExactClass);
403 Объявляет — static const UScriptStruct* VectorStruct = FindObject<UScriptStruct>(nullptr, TEXT("/Script/CoreUObject.Vector"), EFindObjectFlags::ExactClass);
404 Объявляет — static const UScriptStruct* RotatorStruct = FindObject<UScriptStruct>(nullptr, TEXT("/Script/CoreUObject.Rotator"), EFindObjectFlags::ExactClass);
406 Если (FStructProperty* PropertyAsStruct = CastField<FStructProperty>(Property))
408   Объявляет — TArray<double> DoubleArray;
410   Объявляет — auto ToDoubleArray = [](const FString& InString, TArray<double>& OutDoubles) -> int { TArray<FString> StringArray; InString.ParseIntoArray(StringArray, TEXT(" ")); Algo::Transform(StringArray, OutDoubles, [](const FString& String) { return FCString::Atod(*String); }); return OutDoubles.Num(); };
421   Если (PropertyAsStruct->Struct == BoxStruct)
423     Объявляет — FBox& Box = *static_cast<FBox*>(Value);
424     Если (ToDoubleArray(JsonValue->AsString(), DoubleArray) == 6)
426       Вызывает FMemory::Memcpy(Value, DoubleArray.GetData(), 6 * sizeof(double))
427       Записывает в Box.IsValid значение true
429     Иначе
431       Записывает в Box.IsValid значение false
433     Возвращает true
435   Иначе
435     Если ((PropertyAsStruct->Struct == VectorStruct) || (PropertyAsStruct->Struct == RotatorStruct))
437       Если (ToDoubleArray(JsonValue->AsString(), DoubleArray) == 3)
439         Вызывает FMemory::Memcpy(Value, DoubleArray.GetData(), 3 * sizeof(double))
441       Иначе
443         Вызывает FMemory::Memzero(Value, 3 * sizeof(double))
445       Возвращает true
449 Возвращает false
```

<a id="sym-1147518"></a>

## FBookmarkTextExport::ImportPropertyFromJSon::__anon3ad2a5740802

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 411 · function

```
int FBookmarkTextExport::ImportPropertyFromJSon::__anon3ad2a5740802(const FString& InString, TArray<double>& OutDoubles)
```

Лямбда AST · строки 411–419

```
410 Захват лямбды — []
412 Объявляет — TArray<FString> StringArray;
413 Вызывает InString.ParseIntoArray(StringArray, TEXT(" "))
414 Вызывает Algo::Transform(StringArray, OutDoubles, [](const FString& String) { return FCString::Atod(*String); })
418 Возвращает OutDoubles.Num()
```

<a id="sym-1147519"></a>

## FBookmarkTextExport::ImportPropertyFromJSon::__anon3ad2a5740802::__anon3ad2a5740902

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 415 · function

```
FBookmarkTextExport::ImportPropertyFromJSon::__anon3ad2a5740802::__anon3ad2a5740902(const FString& String)
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — []
416 Возвращает FCString::Atod(*String)
```

<a id="sym-1147520"></a>

## FormatBookmarkString

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 458 · function

```
FString FormatBookmarkString(const FString & InBookmarkString,const int32 InMaxLineLength)
```

AST · строки 458–497

```
460 Объявляет — FString Result;
461 Объявляет — int32 InputLength = InBookmarkString.Len();
462 Объявляет — int32 CurrentIndex = 0;
465 Цикл с условием — while (CurrentIndex < InputLength)
468   Объявляет — int32 RemainingCharacters = InputLength - CurrentIndex;
469   Объявляет — int32 ChunkLength = FMath::Min(RemainingCharacters, InMaxLineLength);
472   Объявляет — FString Chunk = InBookmarkString.Mid(CurrentIndex, ChunkLength);
473   Обновляет Result операцией += с Chunk
476   Обновляет CurrentIndex операцией += с ChunkLength
477   Если (CurrentIndex < InputLength)
479     Обновляет Result операцией += с TEXT("\n")
484 Объявляет — int32 LastLineStart = Result.Find(TEXT("\n"), ESearchCase::IgnoreCase, ESearchDir::FromEnd) + 1;
485 Если (LastLineStart == 0)
487   Записывает в LastLineStart значение 0
490 Объявляет — int32 LastLineLength = Result.Len() - LastLineStart;
491 Если (LastLineLength < InMaxLineLength)
493   Обновляет Result операцией += с FString::ChrN(InMaxLineLength - LastLineLength, TEXT('='))
496 Возвращает Result
```

<a id="sym-1147521"></a>

## FWorldBookmarkModule::CaptureToString

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 499 · function

```
FString FWorldBookmarkModule::CaptureToString()
```

AST · строки 499–535

```
502 Объявляет — FEditorStateCollection EditorStateCollection;
503 Вызывает UEditorStateSubsystem::Get()->CaptureEditorState(EditorStateCollection, GetTransientPackage())
506 Объявляет — FString BookmarkAsJson;
507 Объявляет — FJsonObjectConverter::CustomExportCallback CustomExportCallback;
508 Вызывает CustomExportCallback.BindStatic(FBookmarkTextExport::ExportPropertyToJSon)
509 Вызывает FJsonObjectConverter::UStructToJsonObjectString(EditorStateCollection, BookmarkAsJson, 0, CPF_Deprecated | CPF_Transient | CPF_DuplicateTransient | CPF_TextExportTransient, 0, &CustomExportCallback, false)
512 Объявляет — const FTCHARToUTF8 BufferString(*BookmarkAsJson);
514 Объявляет — FBookmarkTextExport BookmarkTextExport;
515 Записывает в BookmarkTextExport.UncompressedSize значение BufferString.Length()
516 Вызывает BookmarkTextExport.CompressedData.SetNumUninitialized(BookmarkTextExport.UncompressedSize)
519 Объявляет — int32 CompressedSize = BufferString.Length();
520 Вызывает FCompression::CompressMemory(NAME_Zlib, BookmarkTextExport.CompressedData.GetData(), CompressedSize, BufferString.Get(), BufferString.Length(), COMPRESS_BiasSize)
521 Вызывает BookmarkTextExport.CompressedData.SetNum(CompressedSize)
524 Объявляет — TArray<uint8> ExportBuffer;
525 Объявляет — FMemoryWriter MemoryWriter(ExportBuffer);
526 Операция — MemoryWriter << BookmarkTextExport.Version
527 Операция — MemoryWriter << BookmarkTextExport.UncompressedSize
528 Операция — MemoryWriter << BookmarkTextExport.CompressedData
531 Объявляет — FString Result = FString("BM") + FBase64::Encode(ExportBuffer);
533 Объявляет — const int32 MAX_LINE_LENGTH = 100;
534 Возвращает FormatBookmarkString(Result, MAX_LINE_LENGTH)
```

<a id="sym-1147522"></a>

## FWorldBookmarkModule::CaptureToClipboard

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 537 · function

```
void FWorldBookmarkModule::CaptureToClipboard()
```

AST · строки 537–541

```
539 Объявляет — FString BookmarkAsString = CaptureToString();
540 Вызывает FPlatformApplicationMisc::ClipboardCopy(*BookmarkAsString)
```

<a id="sym-1147523"></a>

## FWorldBookmarkModule::RestoreFromString

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 543 · function

```
bool FWorldBookmarkModule::RestoreFromString(const FString & InBookmarkAsString)
```

AST · строки 543–624

```
545 Объявляет — auto ShowInvalidBookmarkDataNotification = []() { // Show toast. FNotificationInfo Info(LOCTEXT("BookmarkFromString_Invalid_Text", "Invalid bookmark data")); Info.SubText = LOCTEXT("BookmarkFromString_Invalid_SubText", "The bookmark was not restored."); Info.ExpireDuration = 3.0f; Info.bFireAndForget = true; Info.Image = FCoreStyle::Get().GetBrush(TEXT("MessageLog.Error")); FSlateNotificationManager::Get().AddNotification(Info); };
556 Если (!InBookmarkAsString.StartsWith("BM"))
558   Вызывает UE_LOGF(LogWorldBookmark, Error, "RestoreFromString: Invalid bookmark string")
559   Вызывает ShowInvalidBookmarkDataNotification()
560   Возвращает false
564 Объявляет — FString Base64String = InBookmarkAsString.RightChop(2);
565 Вызывает Base64String.ReplaceInline(TEXT("\n"), TEXT(""))
566 Вызывает Base64String.ReplaceInline(TEXT("\r"), TEXT(""))
567 Вызывает Base64String.ReplaceInline(TEXT(" "), TEXT(""))
570 Объявляет — TArray<uint8> ImportBuffer;
571 Если (!FBase64::Decode(Base64String, ImportBuffer))
573   Вызывает UE_LOGF(LogWorldBookmark, Error, "RestoreFromString: Failed to decode base64 bookmark data")
574   Вызывает ShowInvalidBookmarkDataNotification()
575   Возвращает false
578 Объявляет — FMemoryReader MemoryReader(ImportBuffer);
581 Объявляет — FBookmarkTextExport BookmarkTextImport;
582 Если (MemoryReader.TotalSize() > sizeof(FBookmarkTextExport))
584   Операция — MemoryReader << BookmarkTextImport.Version
585   Операция — MemoryReader << BookmarkTextImport.UncompressedSize
586   Операция — MemoryReader << BookmarkTextImport.CompressedData
588 Иначе
590   Вызывает UE_LOGF(LogWorldBookmark, Error, "RestoreFromString: Failed to read compressed bookmark data")
591   Вызывает ShowInvalidBookmarkDataNotification()
592   Возвращает false
596 Объявляет — TArray<uint8> UncompressedData;
597 Вызывает UncompressedData.SetNum(BookmarkTextImport.UncompressedSize)
598 Если (!FCompression::UncompressMemory(NAME_Zlib, UncompressedData.GetData(), BookmarkTextImport.UncompressedSize, BookmarkTextImport.CompressedData.GetData(), BookmarkTextImport.CompressedData.Num(), COMPRESS_BiasSize))
600   Вызывает UE_LOGF(LogWorldBookmark, Error, "RestoreFromString: Failed to uncompress bookmark data")
601   Вызывает ShowInvalidBookmarkDataNotification()
602   Возвращает false
606 Объявляет — FUTF8ToTCHAR BufferToString((const ANSICHAR*)UncompressedData.GetData(), UncompressedData.Num());
607 Объявляет — FString BookmarkAsJson = FString::ConstructFromPtrSize(BufferToString.Get(), BufferToString.Length());
607 Операция — ;
610 Объявляет — FEditorStateCollectionGCObject EditorStateCollectionGCObject;
611 Объявляет — FJsonObjectConverter::CustomImportCallback CustomImportCallback;
612 Вызывает CustomImportCallback.BindStatic(FBookmarkTextExport::ImportPropertyFromJSon)
613 Если (!FJsonObjectConverter::JsonObjectStringToUStruct(BookmarkAsJson, &EditorStateCollectionGCObject.EditorStateCollection, 0, CPF_Deprecated | CPF_Transient | CPF_DuplicateTransient | CPF_TextExportTransient, false, nullptr, &CustomImportCallback))
615   Вызывает UE_LOGF(LogWorldBookmark, Error, "RestoreFromString: Failed to restore bookmark data")
616   Вызывает ShowInvalidBookmarkDataNotification()
617   Возвращает false
621 Вызывает UEditorStateSubsystem::Get()->RestoreEditorState(EditorStateCollectionGCObject.EditorStateCollection)
623 Возвращает true
```

<a id="sym-1147524"></a>

## FWorldBookmarkModule::RestoreFromString::__anon3ad2a5740a02

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 546 · function

```
FWorldBookmarkModule::RestoreFromString::__anon3ad2a5740a02()
```

Лямбда AST · строки 546–554

```
545 Захват лямбды — []
548 Объявляет — FNotificationInfo Info(LOCTEXT("BookmarkFromString_Invalid_Text", "Invalid bookmark data"));
549 Записывает в Info.SubText значение LOCTEXT("BookmarkFromString_Invalid_SubText", "The bookmark was not restored.")
550 Записывает в Info.ExpireDuration значение 3.0f
551 Записывает в Info.bFireAndForget значение true
552 Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Error"))
553 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1147525"></a>

## FWorldBookmarkModule::RestoreFromClipboard

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.cpp, строка 626 · function

```
bool FWorldBookmarkModule::RestoreFromClipboard()
```

AST · строки 626–631

```
628 Объявляет — FString BookmarkAsString;
629 Вызывает FPlatformApplicationMisc::ClipboardPaste(BookmarkAsString)
630 Возвращает RestoreFromString(BookmarkAsString)
```

<a id="sym-1147526"></a>

## FWorldBookmarkModule::StartupModule

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 24 · prototype

```
void FWorldBookmarkModule::StartupModule()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147502)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1147527"></a>

## FWorldBookmarkModule::ShutdownModule

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 29 · prototype

```
void FWorldBookmarkModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147504)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1147528"></a>

## FWorldBookmarkModule::CaptureToString

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 34 · prototype

```
FString FWorldBookmarkModule::CaptureToString()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147521)

Комментарий исходника

```
Capture a bookmark as a string, can be restored with RestoreFromString().
```

<a id="sym-1147529"></a>

## FWorldBookmarkModule::CaptureToClipboard

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 39 · prototype

```
void FWorldBookmarkModule::CaptureToClipboard()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147522)

Комментарий исходника

```
Capture a bookmark to the clipboard, can be restored with RestoreFromClipboard().
```

<a id="sym-1147530"></a>

## FWorldBookmarkModule::RestoreFromString

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 44 · prototype

```
bool FWorldBookmarkModule::RestoreFromString(const FString & InBookmarkAsString)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147523)

Комментарий исходника

```
Restore a bookmark from the provided string.
```

<a id="sym-1147531"></a>

## FWorldBookmarkModule::RestoreFromClipboard

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 49 · prototype

```
bool FWorldBookmarkModule::RestoreFromClipboard()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147525)

Комментарий исходника

```
Restore a bookmark from the clipboard.
```

<a id="sym-1147532"></a>

## FWorldBookmarkModule::RegisterWorldBookmarkBrowserTab

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 52 · prototype

```
void FWorldBookmarkModule::RegisterWorldBookmarkBrowserTab(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147505)

<a id="sym-1147533"></a>

## FWorldBookmarkModule::SpawnWorldBookmarkBrowserTab

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 53 · prototype

```
TSharedRef<SDockTab> FWorldBookmarkModule::SpawnWorldBookmarkBrowserTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147506)

<a id="sym-1147534"></a>

## FWorldBookmarkModule::CreateWorldBookmarkBrowser

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 54 · prototype

```
TSharedRef<SWidget> FWorldBookmarkModule::CreateWorldBookmarkBrowser()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147507)

<a id="sym-1147535"></a>

## FWorldBookmarkModule::OnAddExtraObjectsToDelete

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 56 · prototype

```
void FWorldBookmarkModule::OnAddExtraObjectsToDelete(const TArray<UObject * > & InObjectsToDelete,TSet<UObject * > & OutSecondaryObjects)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147508)

<a id="sym-1147536"></a>

## FWorldBookmarkModule::OnMapChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 57 · prototype

```
void FWorldBookmarkModule::OnMapChanged(UWorld * InWorld,EMapChangeType InMapChangeType)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147509)

<a id="sym-1147537"></a>

## FWorldBookmarkModule::OnDefaultBookmarkChanged

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 58 · prototype

```
void FWorldBookmarkModule::OnDefaultBookmarkChanged(AWorldSettings * InWorldSettings)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147510)

<a id="sym-1147538"></a>

## FWorldBookmarkModule::OnEditorLoadDefaultStartupMap

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 59 · prototype

```
void FWorldBookmarkModule::OnEditorLoadDefaultStartupMap(FCanLoadMap & InOutCanLoadDefaultStartupMap)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147514)

<a id="sym-1147539"></a>

## FWorldBookmarkModule::IsDefaultBookmarkValid

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 61 · prototype

```
bool FWorldBookmarkModule::IsDefaultBookmarkValid(const AWorldSettings * InWorldSettings) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147511)

<a id="sym-1147540"></a>

## FWorldBookmarkModule::ShowInvalidDefaultBookmarkNotification

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkModule.h, строка 62 · prototype

```
void FWorldBookmarkModule::ShowInvalidDefaultBookmarkNotification(const FText & InNotificationTitle) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147512)

<a id="sym-1147541"></a>

## FWorldBookmarkStyle::FWorldBookmarkStyle

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkStyle.cpp, строка 10 · function

```
FWorldBookmarkStyle::FWorldBookmarkStyle()
```

AST · строки 10–47

```
11 Инициализирует — : FSlateStyleSet("WorldBookmark")
13 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
14 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
15 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
16 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
18 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
20 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
21 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
24 Вызывает Set("ClassIcon.WorldBookmark", new IMAGE_BRUSH_SVG("Starship/AssetIcons/WorldBookmark_16", Icon16x16))
25 Вызывает Set("ClassThumbnail.WorldBookmark", new IMAGE_BRUSH_SVG("Starship/AssetIcons/WorldBookmark_64", Icon64x64))
28 Вызывает Set("WorldBookmark.LoadBookmark", new IMAGE_BRUSH_SVG("Starship/Common/NextArrow", Icon16x16))
29 Вызывает Set("WorldBookmark.UpdateBookmark", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Update", Icon20x20))
30 Вызывает Set("WorldBookmark.CreateBookmark", new CORE_IMAGE_BRUSH_SVG("Starship/Common/plus", Icon16x16, FStyleColors::AccentGreen))
31 Вызывает Set("WorldBookmark.AddToFavorite", new IMAGE_BRUSH("Icons/Star_16x", Icon16x16))
32 Вызывает Set("WorldBookmark.RemoveFromFavorite", new IMAGE_BRUSH("Icons/EmptyStar_16x", Icon16x16))
33 Вызывает Set("WorldBookmark.PlayFromLocation", new IMAGE_BRUSH_SVG("Starship/Common/play", Icon20x20))
34 Вызывает Set("WorldBookmark.MoveCameraToLocation", new IMAGE_BRUSH_SVG("Starship/EditorViewport/actor-pilot-camera", Icon16x16))
35 Вызывает Set("WorldBookmark.MoveBookmarkToNewFolder", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-plus", Icon16x16))
36 Вызывает Set("WorldBookmark.CreateBookmarkInFolder", new IMAGE_BRUSH_SVG("Starship/AssetIcons/WorldBookmark_16", Icon16x16))
39 Вызывает Set("WorldBookmark.TabIcon", new IMAGE_BRUSH_SVG("Starship/Common/Bookmarks", Icon16x16))
40 Вызывает Set("WorldBookmark.IsFavorite", new IMAGE_BRUSH("Icons/Star_16x", Icon16x16))
41 Вызывает Set("WorldBookmark.IsNotFavorite", new IMAGE_BRUSH("Icons/EmptyStar_16x", Icon16x16))
42 Вызывает Set("WorldBookmark.RecentlyUsed", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Recent", Icon20x20))
43 Вызывает Set("WorldBookmark.FolderClosed", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-closed", Icon16x16, FStyleColors::AccentFolder))
44 Вызывает Set("WorldBookmark.FolderOpen", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-open", Icon16x16, FStyleColors::AccentFolder))
46 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-1147542"></a>

## FWorldBookmarkStyle::~FWorldBookmarkStyle

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkStyle.cpp, строка 49 · function

```
FWorldBookmarkStyle::~FWorldBookmarkStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-1147543"></a>

## FWorldBookmarkStyle::Get

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkStyle.cpp, строка 54 · function

```
FWorldBookmarkStyle & FWorldBookmarkStyle::Get()
```

Границы Ctags · строки 54–58

```
56 Объявляет — static FWorldBookmarkStyle Inst;
57 Возвращает Inst
```

<a id="sym-1147544"></a>

## FWorldBookmarkStyle::FWorldBookmarkStyle

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkStyle.h, строка 11 · prototype

```
FWorldBookmarkStyle::FWorldBookmarkStyle()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147541)

<a id="sym-1147545"></a>

## FWorldBookmarkStyle::~FWorldBookmarkStyle

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkStyle.h, строка 12 · prototype

```
FWorldBookmarkStyle::~FWorldBookmarkStyle()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147542)

<a id="sym-1147546"></a>

## FWorldBookmarkStyle::Get

Source/Editor/WorldBookmark/Private/WorldBookmark/WorldBookmarkStyle.h, строка 14 · prototype

```
FWorldBookmarkStyle & FWorldBookmarkStyle::Get()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147543)

<a id="sym-1147547"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWorldBookmark,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1147548"></a>

## FWorldBookmarkCategory::FWorldBookmarkCategory

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 23 · prototype

```
FWorldBookmarkCategory::FWorldBookmarkCategory()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147429)

<a id="sym-1147549"></a>

## FWorldBookmarkCategory::FWorldBookmarkCategory

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 24 · prototype

```
FWorldBookmarkCategory::FWorldBookmarkCategory(FName InName,FColor InColor)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147430)

<a id="sym-1147550"></a>

## FWorldBookmarkCategory::operator <

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 26 · prototype

```
bool FWorldBookmarkCategory::operator <(const FWorldBookmarkCategory & Other) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147431)

<a id="sym-1147551"></a>

## UWorldBookmark::CanLoad

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 47 · prototype

```
bool UWorldBookmark::CanLoad(FText * FailureReason=nullptr) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147417)

Комментарий исходника

```
Test whether it's possible to load this bookmark given the current state of the editor.
```

<a id="sym-1147552"></a>

## UWorldBookmark::CanUpdate

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 50 · prototype

```
bool UWorldBookmark::CanUpdate(FText * FailureReason=nullptr) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147420)

Комментарий исходника

```
Test whether it's possible to update this bookmark given the current state of the editor.
```

<a id="sym-1147553"></a>

## UWorldBookmark::Load

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 53 · prototype

```
void UWorldBookmark::Load()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147418)

Комментарий исходника

```
Load the bookmark data, restoring the editor state (loaded world, camera location, etc) to what is defined by the bookmark.
```

<a id="sym-1147554"></a>

## UWorldBookmark::Update

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 56 · prototype

```
void UWorldBookmark::Update()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147421)

Комментарий исходника

```
Update the bookmark so that it reflects the current state of the editor.
```

<a id="sym-1147555"></a>

## UWorldBookmark::LoadStates

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 59 · prototype

```
void UWorldBookmark::LoadStates(const TArray<TSubclassOf<UEditorState>> & InStatesToLoad)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147419)

Комментарий исходника

```
Load the bookmark data, restoring only a specific set of editor states.
```

<a id="sym-1147556"></a>

## UWorldBookmark::UpdateStates

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 62 · prototype

```
void UWorldBookmark::UpdateStates(const TArray<TSubclassOf<UEditorState>> & InStatesToUpdate)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147422)

Комментарий исходника

```
Update a set of states for the bookmark.
```

<a id="sym-1147557"></a>

## UWorldBookmark::HasEditorStates

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 65 · prototype

```
bool UWorldBookmark::HasEditorStates() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147423)

Комментарий исходника

```
Return true if the world bookmark contains states that can be restored.
```

<a id="sym-1147558"></a>

## UWorldBookmark::GetIsUserFavorite

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 68 · prototype

```
bool UWorldBookmark::GetIsUserFavorite() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147424)

Комментарий исходника

```
Return true if this bookmark was flagged as being a favorite bookmark of the user.
```

<a id="sym-1147559"></a>

## UWorldBookmark::SetIsUserFavorite

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 71 · prototype

```
void UWorldBookmark::SetIsUserFavorite(bool bIsUserFavorite)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147425)

Комментарий исходника

```
Mark this bookmark as being a favorite bookmark of the user.
```

<a id="sym-1147560"></a>

## UWorldBookmark::GetUserLastLoadedTimeStampUTC

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 74 · prototype

```
FDateTime UWorldBookmark::GetUserLastLoadedTimeStampUTC() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147426)

Комментарий исходника

```
Retrieve the last time that bookmark was loaded, in UTC.
```

<a id="sym-1147561"></a>

## UWorldBookmark::SetUserLastLoadedTimeStampUTC

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 77 · prototype

```
void UWorldBookmark::SetUserLastLoadedTimeStampUTC(const FDateTime & InLastLoadedTimeStampUTC)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147427)

Комментарий исходника

```
Store the last time that bookmark was loaded, in UTC.
```

<a id="sym-1147562"></a>

## UWorldBookmark::GetBookmarkCategory

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 80 · prototype

```
const FWorldBookmarkCategory & UWorldBookmark::GetBookmarkCategory() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147428)

Комментарий исходника

```
Retrieve the world bookmark category for this bookmark.
```

<a id="sym-1147563"></a>

## UWorldBookmark::GetWorldNameAssetTag

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 83 · prototype

```
FName UWorldBookmark::GetWorldNameAssetTag()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147413)

Комментарий исходника

```
Get the asset registry tag used to store the matching world's name.
```

<a id="sym-1147564"></a>

## UWorldBookmark::GetCategoryAssetTag

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 86 · prototype

```
FName UWorldBookmark::GetCategoryAssetTag()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147414)

Комментарий исходника

```
Get the asset registry tag used to store bookmark category info.
```

<a id="sym-1147565"></a>

## UWorldBookmark::GetWorldFromAssetData

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 89 · prototype

```
FSoftObjectPath UWorldBookmark::GetWorldFromAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147415)

Комментарий исходника

```
Get the world associated with a bookmark's asset data.
```

<a id="sym-1147566"></a>

## UWorldBookmark::HasEditorState

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 92 · function

```
TEnableIf<TIsDerivedFrom<TEditorStateType,UEditorState>::IsDerived,bool>::Type UWorldBookmark::HasEditorState() const
```

AST · строки 92–95

```
94 Возвращает EditorState.HasState<TEditorStateType>()
```

<a id="sym-1147567"></a>

## UWorldBookmark::GetEditorState

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 98 · function

```
TEnableIf<TIsDerivedFrom<TEditorStateType,UEditorState>::IsDerived,const TEditorStateType * >::Type UWorldBookmark::GetEditorState() const
```

AST · строки 98–101

```
100 Возвращает EditorState.GetState<TEditorStateType>()
```

<a id="sym-1147568"></a>

## UWorldBookmark::PostLoad

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 107 · prototype

```
void UWorldBookmark::PostLoad()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147410)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1147569"></a>

## UWorldBookmark::PreSave

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 108 · prototype

```
void UWorldBookmark::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147411)

<a id="sym-1147570"></a>

## UWorldBookmark::GetAssetRegistryTags

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 109 · prototype

```
void UWorldBookmark::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147416)

<a id="sym-1147571"></a>

## UWorldBookmark::PostInitProperties

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 110 · prototype

```
void UWorldBookmark::PostInitProperties()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147408)

<a id="sym-1147572"></a>

## UWorldBookmark::PostDuplicate

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 111 · prototype

```
void UWorldBookmark::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147409)

<a id="sym-1147573"></a>

## UWorldBookmark::OverridePerObjectConfigSection

Source/Editor/WorldBookmark/Public/WorldBookmark/WorldBookmark.h, строка 112 · prototype

```
void UWorldBookmark::OverridePerObjectConfigSection(FString & SectionName)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147412)

<a id="sym-1147574"></a>

## FLevelCollectionCommands::FLevelCollectionCommands

Source/Editor/WorldBrowser/Private/LevelCollectionCommands.h, строка 20 · function

```
FLevelCollectionCommands::FLevelCollectionCommands()
```

AST · строки 20–29

```
21 Инициализирует — : TCommands<FLevelCollectionCommands> ( "WorldBrowser", // Context name for fast lookup NSLOCTEXT("Contexts", "WorldBrowser", "World Browser"), // Localized context name for displaying NAME_None, // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
28 Пустое тело функции.
```

<a id="sym-1147575"></a>

## FLevelCollectionCommands::RegisterCommands

Source/Editor/WorldBrowser/Private/LevelCollectionCommands.h, строка 32 · function

```
void FLevelCollectionCommands::RegisterCommands()
```

AST · строки 32–142

```
34 Вызывает UI_COMMAND( RefreshBrowser, "Refresh", "Refreshes opened world", EUserInterfaceActionType::Button, FInputChord(EKeys::F5) )
37 Вызывает UI_COMMAND( FixUpInvalidReference, "Replace Selected Level","Removes the broken level and replaces it with the level browsed to", EUserInterfaceActionType::Button, FInputChord() )
38 Вызывает UI_COMMAND( RemoveInvalidReference, "Remove Selected Level", "Removes the reference to the missing level from the map", EUserInterfaceActionType::Button, FInputChord() )
41 Вызывает UI_COMMAND( World_MakeLevelCurrent, "Make Current", "Make this Level the Current Level", EUserInterfaceActionType::Button, FInputChord( EKeys::Enter ) )
42 Вызывает UI_COMMAND( World_FindInContentBrowser, "Find in Content Browser", "Find the selected levels in the Content Browser", EUserInterfaceActionType::Button, FInputChord() )
43 Вызывает UI_COMMAND( World_LoadLevel, "Load", "Load selected level into world", EUserInterfaceActionType::Button, FInputChord() )
44 Вызывает UI_COMMAND( World_UnloadLevel, "Unload", "Unload selected level from world", EUserInterfaceActionType::Button, FInputChord(EKeys::Platform_Delete) )
45 Вызывает UI_COMMAND( World_SaveSelectedLevels, "Save", "Saves selected levels", EUserInterfaceActionType::Button, FInputChord() )
46 Вызывает UI_COMMAND( World_SaveSelectedLevelAs, "Save As...", "Save the selected level as...", EUserInterfaceActionType::Button, FInputChord() )
47 Вызывает UI_COMMAND( World_MigrateSelectedLevels, "Migrate...", "Copies the selected levels and all their dependencies to a different game", EUserInterfaceActionType::Button, FInputChord() )
48 Вызывает UI_COMMAND( World_MergeSelectedLevels, "Merge...", "Merges the selected levels into a new level, removing the original levels from the persistent", EUserInterfaceActionType::Button, FInputChord() )
49 Вызывает UI_COMMAND( World_CreateNewLevel, "Create New...", "Creates a new level, or choose a level template to start from.", EUserInterfaceActionType::Button, FInputChord() )
50 Вызывает UI_COMMAND( World_AddExistingLevel, "Add Existing...", "Adds an existing level", EUserInterfaceActionType::Button, FInputChord() )
51 Вызывает UI_COMMAND( World_AddSelectedActorsToNewLevel, "Create New with Selected Actors...", "Adds the actors currently selected in the active viewport to a new Level", EUserInterfaceActionType::Button, FInputChord() )
52 Вызывает UI_COMMAND( World_RemoveSelectedLevels, "Remove Selected", "Removes selected levels from the base streaming level", EUserInterfaceActionType::Button, FInputChord() )
54 Вызывает UI_COMMAND( MoveWorldOrigin, "Move World Origin to Level Position", "Moves world origin to level position", EUserInterfaceActionType::Button, FInputChord() )
55 Вызывает UI_COMMAND( ResetWorldOrigin, "Reset World Origin", "Moves world origin to zero", EUserInterfaceActionType::Button, FInputChord() )
56 Вызывает UI_COMMAND( ResetLevelOrigin, "Reset Level Position", "Moves level to zero", EUserInterfaceActionType::Button, FInputChord() )
59 Вызывает UI_COMMAND( SelectAllLevels, "Select All Levels", "Selects all levels", EUserInterfaceActionType::Button, FInputChord() )
60 Вызывает UI_COMMAND( DeselectAllLevels, "De-select All Levels", "De-selects all levels", EUserInterfaceActionType::Button, FInputChord() )
61 Вызывает UI_COMMAND( InvertLevelSelection, "Invert Level Selection", "Inverts level selection", EUserInterfaceActionType::Button, FInputChord() )
64 Вызывает UI_COMMAND( SCCCheckOut, "Check Out", "Checks out the selected asset from revision control.", EUserInterfaceActionType::Button, FInputChord() )
65 Вызывает UI_COMMAND( SCCCheckIn, "Check In", "Checks in the selected asset to revision control.", EUserInterfaceActionType::Button, FInputChord() )
66 Вызывает UI_COMMAND( SCCOpenForAdd, "Mark For Add", "Adds the selected asset to revision control.", EUserInterfaceActionType::Button, FInputChord() )
67 Вызывает UI_COMMAND( SCCHistory, "History", "Displays the history of the selected asset in revision control.", EUserInterfaceActionType::Button, FInputChord() )
68 Вызывает UI_COMMAND( SCCRefresh, "Refresh", "Updates the revision control status of the asset.", EUserInterfaceActionType::Button, FInputChord() )
69 Вызывает UI_COMMAND( SCCDiffAgainstDepot, "Diff Against Depot", "Look at differences between your version of the asset and that in revision control.", EUserInterfaceActionType::Button, FInputChord() )
70 Вызывает UI_COMMAND( SCCConnect, "Connect To Revision Control", "Connect to a revision control system for tracking changes to your content and levels.", EUserInterfaceActionType::Button, FInputChord() )
73 Вызывает UI_COMMAND( SetAddStreamingMethod_Blueprint, "Set Blueprint Streaming Method", "Sets the streaming method for new or added levels to Blueprint streaming", EUserInterfaceActionType::RadioButton, FInputChord() )
74 Вызывает UI_COMMAND( SetAddStreamingMethod_AlwaysLoaded, "Set Streaming to Always Loaded", "Sets the streaming method new or added selected levels to be always loaded", EUserInterfaceActionType::RadioButton, FInputChord() )
77 Вызывает UI_COMMAND( SetStreamingMethod_Blueprint, "Change Blueprint Streaming Method", "Changes the streaming method for the selected levels to Blueprint streaming", EUserInterfaceActionType::Check, FInputChord() )
78 Вызывает UI_COMMAND( SetStreamingMethod_AlwaysLoaded, "Change Streaming to Always Loaded", "Changes the streaming method for the selected levels to be always loaded", EUserInterfaceActionType::Check, FInputChord() )
81 Вызывает UI_COMMAND( SetLightingScenario_Enabled, "Make level a Lighting Scenario", "Changes the level to be a Lighting Scenario.  Lighting is built separately for each Lighting Scenario, with all other Scenarios hidden.", EUserInterfaceActionType::Check, FInputChord() )
82 Вызывает UI_COMMAND( SetLightingScenario_Disabled, "Make level not a Lighting Scenario", "Changes the level to not be a Lighting Scenario", EUserInterfaceActionType::Check, FInputChord() )
85 Вызывает UI_COMMAND( AssignLevelToLayer, "Assign to layer", "Assign selected levels to current layer", EUserInterfaceActionType::Button, FInputChord() )
88 Вызывает UI_COMMAND( AddsActors, "Select Actors", "Adds the Actors in the selected Levels from the viewport's existing selection", EUserInterfaceActionType::Button, FInputChord() )
89 Вызывает UI_COMMAND( RemovesActors, "Deselect Actors", "Removes the Actors in the selected Levels from the viewport's existing selection", EUserInterfaceActionType::Button, FInputChord() )
90 Вызывает UI_COMMAND (ConvertLevelToExternalActors, "Convert Level to External Actors", "Enable selected levels to use external actors and convert their actors to external packaging", EUserInterfaceActionType::Button, FInputChord() )
91 Вызывает UI_COMMAND( ConvertLevelToInternalActors, "Convert Level to Internal Actors", "Disable selected levels to use external actors and convert their actors to internal packaging", EUserInterfaceActionType::Button, FInputChord() )
92 Вызывает UI_COMMAND( MoveActorsToSelected, "Move Selected Actors to Level", "Moves the selected actors to this level", EUserInterfaceActionType::Button, FInputChord() )
93 Вызывает UI_COMMAND( MoveFoliageToSelected, "Move Selected Foliage to Level", "Moves the selected foliage instances to this level. Keeps cross-level references to original bases", EUserInterfaceActionType::Button, FInputChord() )
94 Вызывает UI_COMMAND( SelectStreamingVolumes, "Select Streaming Volumes", "Selects the streaming volumes associated with the selected levels", EUserInterfaceActionType::Button, FInputChord() )
97 Вызывает UI_COMMAND( World_ShowInEditorSelectedLevels, "Show Selected", "Toggles selected levels to a visible state in the viewports for editor worlds", EUserInterfaceActionType::Button, FInputChord() )
98 Вызывает UI_COMMAND( World_HideInEditorSelectedLevels, "Hide Selected", "Toggles selected levels to an invisible state in the viewports for editor worlds", EUserInterfaceActionType::Button, FInputChord() )
99 Вызывает UI_COMMAND( World_ShowInEditorOnlySelectedLevels, "Show Only Selected", "Toggles the selected levels to a visible state for editor worlds; toggles all other levels to an invisible state", EUserInterfaceActionType::Button, FInputChord() )
100 Вызывает UI_COMMAND( World_ShowInEditorAllButSelectedLevels, "Show All But Selected", "Toggles the selected levels to an invisible state for editor worlds; toggles all other levels to a visible state", EUserInterfaceActionType::Button, FInputChord())
101 Вызывает UI_COMMAND( World_ShowInEditorAllLevels, "Show All", "Toggles all levels to a visible state in the viewports for editor worlds", EUserInterfaceActionType::Button, FInputChord())
102 Вызывает UI_COMMAND( World_HideInEditorAllLevels, "Hide All", "Hides all levels to an invisible state in the viewports for editor worlds", EUserInterfaceActionType::Button, FInputChord() )
105 Вызывает UI_COMMAND( World_ShowInGameSelectedLevels, "Show Selected", "Toggles selected levels to a visible state in the viewports for game worlds", EUserInterfaceActionType::Button, FInputChord() )
106 Вызывает UI_COMMAND( World_HideInGameSelectedLevels, "Hide Selected", "Toggles selected levels to an invisible state in the viewports for game worlds", EUserInterfaceActionType::Button, FInputChord() )
107 Вызывает UI_COMMAND( World_ShowInGameOnlySelectedLevels, "Show Only Selected", "Toggles the selected levels to a visible state for game worlds; toggles all other levels to an invisible state", EUserInterfaceActionType::Button, FInputChord() )
108 Вызывает UI_COMMAND( World_ShowInGameAllButSelectedLevels, "Show All But Selected", "Toggles the selected levels to an invisible state for game worlds; toggles all other levels to a visible state", EUserInterfaceActionType::Button, FInputChord())
109 Вызывает UI_COMMAND( World_ShowInGameAllLevels, "Show All", "Toggles all levels to a visible state in the viewports for game worlds", EUserInterfaceActionType::Button, FInputChord())
110 Вызывает UI_COMMAND( World_HideInGameAllLevels, "Hide All", "Hides all levels to an invisible state in the viewports for game worlds", EUserInterfaceActionType::Button, FInputChord() )
113 Вызывает UI_COMMAND( World_LockSelectedLevels, "Lock Selected", "Locks selected levels", EUserInterfaceActionType::Button, FInputChord() )
114 Вызывает UI_COMMAND( World_UnlockSelectedLevels, "Unlock Selected", "Unlocks selected levels", EUserInterfaceActionType::Button, FInputChord() )
115 Вызывает UI_COMMAND( World_LockOnlySelectedLevels, "Lock Only Selected", "Toggles the selected levels to a locked state; toggles all other levels to an unlocked state", EUserInterfaceActionType::Button, FInputChord() )
116 Вызывает UI_COMMAND( World_LockAllButSelectedLevels, "Lock All But Selected", "Toggles the selected levels to an unlocked state; toggles all other levels to a locked state", EUserInterfaceActionType::Button, FInputChord() )
117 Вызывает UI_COMMAND( World_LockAllLevels, "Lock All", "Locks all levels", EUserInterfaceActionType::Button, FInputChord() )
118 Вызывает UI_COMMAND( World_UnlockAllLevels, "Unlock All", "Unlocks all levels", EUserInterfaceActionType::Button, FInputChord() )
119 Вызывает UI_COMMAND( World_LockReadOnlyLevels, "Lock Read-Only Levels", "Locks all read-only levels", EUserInterfaceActionType::Button, FInputChord() )
120 Вызывает UI_COMMAND( World_UnlockReadOnlyLevels, "Unlock Read-Only Levels", "Unlocks all read-only levels", EUserInterfaceActionType::Button, FInputChord() )
123 Вызывает UI_COMMAND( FitToSelection, "Fit to Selection", "Fits view to selected levels", EUserInterfaceActionType::Button, FInputChord(EKeys::F) )
124 Вызывает UI_COMMAND( ExpandSelectedItems, "Expand Selected", "Expands all children of a selected items", EUserInterfaceActionType::Button, FInputChord() )
127 Вызывает UI_COMMAND( ClearParentLink, "Clear Parent Link", "Clears parent link for selected items", EUserInterfaceActionType::Button, FInputChord() )
129 Вызывает UI_COMMAND( MoveLevelLeft, "Move Level Left", "Moves level to the left by 1 unit", EUserInterfaceActionType::Button, FInputChord(EKeys::Left) )
130 Вызывает UI_COMMAND( MoveLevelRight, "Move Level Right", "Moves level to the right by 1 unit", EUserInterfaceActionType::Button, FInputChord(EKeys::Right) )
131 Вызывает UI_COMMAND( MoveLevelUp, "Move Level Up", "Moves level up by 1 unit", EUserInterfaceActionType::Button, FInputChord(EKeys::Up) )
132 Вызывает UI_COMMAND( MoveLevelDown, "Move Level Down", "Moves level down by 1 unit", EUserInterfaceActionType::Button, FInputChord(EKeys::Down) )
135 Вызывает UI_COMMAND( ImportTiledLandscape, "Import Tiled Landscape...", "Imports landscape from a tiled heightmap files (<name>X<n>_Y<n>.png)", EUserInterfaceActionType::Button, FInputChord() )
136 Вызывает UI_COMMAND( AddLandscapeLevelXNegative, "-X", "Add a new adjacent level with landscape proxy", EUserInterfaceActionType::Button, FInputChord() )
137 Вызывает UI_COMMAND( AddLandscapeLevelXPositive, "+X", "Add a new adjacent level with landscape proxy", EUserInterfaceActionType::Button, FInputChord() )
138 Вызывает UI_COMMAND( AddLandscapeLevelYNegative, "-Y", "Add a new adjacent level with landscape proxy", EUserInterfaceActionType::Button, FInputChord() )
139 Вызывает UI_COMMAND( AddLandscapeLevelYPositive, "+Y", "Add a new adjacent level with landscape proxy", EUserInterfaceActionType::Button, FInputChord() )
141 Вызывает UI_COMMAND( LockTilesLocation, "Lock tiles location", "When enabled all tiles location will be locked, content inside tiles can still be edited", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-1147576"></a>

## FLevelCollectionModel::FLevelCollectionModel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 43 · function

```
FLevelCollectionModel::FLevelCollectionModel()
```

AST · строки 43–59

```
44 Инициализирует — : bRequestedUpdateAllLevels(false) , bRequestedRedrawAllLevels(false) , bRequestedUpdateActorsCount(false) , CommandList(MakeShareable(new FUICommandList)) , Filters(MakeShareable(new LevelFilterCollection)) , WorldSize(FIntPoint::ZeroValue) , bDisplayPaths(false) , bCanExecuteSCCCheckOut(false) , bCanExecuteSCCOpenForAdd(false) , bCanExecuteSCCCheckIn(false) , bCanExecuteSCC(false) , bSelectionHasChanged(true) , bUpdatingLevelsSelection(false)
58 Вызывает FEditorDelegates::RefreshLevelBrowser.AddRaw(this, &FLevelCollectionModel::PopulateLevelsList)
```

<a id="sym-1147577"></a>

## FLevelCollectionModel::~FLevelCollectionModel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 61 · function

```
FLevelCollectionModel::~FLevelCollectionModel()
```

AST · строки 61–77

```
63 Вызывает SaveSettings()
65 Вызывает Filters->OnChanged().RemoveAll(this)
66 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
67 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
68 Вызывает FEditorSupportDelegates::RedrawAllViewports.RemoveAll(this)
69 Вызывает GEditor->OnLevelActorAdded().RemoveAll(this)
70 Вызывает GEditor->OnLevelActorDeleted().RemoveAll(this)
71 Если (CurrentWorld.IsValid())
73   Вызывает CurrentWorld->OnSelectedLevelsChanged().RemoveAll(this)
76 Вызывает FEditorDelegates::RefreshLevelBrowser.RemoveAll(this)
```

<a id="sym-1147578"></a>

## FLevelCollectionModel::Initialize

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 79 · function

```
void FLevelCollectionModel::Initialize(UWorld * InWorld)
```

AST · строки 79–96

```
81 Вызывает LoadSettings()
83 Записывает в CurrentWorld значение InWorld
85 Вызывает Filters->OnChanged().AddSP(this, &FLevelCollectionModel::OnFilterChanged)
86 Вызывает FWorldDelegates::LevelAddedToWorld.AddSP(this, &FLevelCollectionModel::OnLevelAddedToWorld)
87 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddSP(this, &FLevelCollectionModel::OnLevelRemovedFromWorld)
88 Вызывает FEditorSupportDelegates::RedrawAllViewports.AddSP(this, &FLevelCollectionModel::OnRedrawAllViewports)
89 Вызывает GEditor->OnLevelActorAdded().AddSP( this, &FLevelCollectionModel::OnLevelActorAdded)
90 Вызывает GEditor->OnLevelActorDeleted().AddSP( this, &FLevelCollectionModel::OnLevelActorDeleted)
91 Вызывает USelection::SelectionChangedEvent.AddSP(this, &FLevelCollectionModel::OnActorSelectionChanged)
92 Вызывает SelectionChanged.AddSP(this, &FLevelCollectionModel::OnActorOrLevelSelectionChanged)
93 Вызывает CurrentWorld->OnSelectedLevelsChanged().AddSP(this, &FLevelCollectionModel::OnLevelsSelectionChangedOutside)
95 Вызывает PopulateLevelsList()
```

<a id="sym-1147579"></a>

## FLevelCollectionModel::BindCommands

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 98 · function

```
void FLevelCollectionModel::BindCommands()
```

AST · строки 98–259

```
100 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
101 Объявляет — FUICommandList& ActionList = *CommandList;
103 Вызывает ActionList.MapAction(Commands.RefreshBrowser, FExecuteAction::CreateSP(this, &FLevelCollectionModel::RefreshBrowser_Executed))
106 Вызывает ActionList.MapAction(Commands.ExpandSelectedItems, FExecuteAction::CreateSP(this, &FLevelCollectionModel::ExpandSelectedItems_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::AreAnyLevelsSelected))
110 Вызывает ActionList.MapAction(Commands.World_MakeLevelCurrent, FExecuteAction::CreateSP(this, &FLevelCollectionModel::MakeLevelCurrent_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::IsOneLevelSelected))
114 Вызывает ActionList.MapAction(Commands.World_FindInContentBrowser, FExecuteAction::CreateSP(this, &FLevelCollectionModel::FindInContentBrowser_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::IsValidFindInContentBrowser))
118 Вызывает ActionList.MapAction(Commands.MoveActorsToSelected, FExecuteAction::CreateSP(this, &FLevelCollectionModel::MoveActorsToSelected_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::IsValidMoveActorsToLevel))
122 Вызывает ActionList.MapAction(Commands.MoveFoliageToSelected, FExecuteAction::CreateSP(this, &FLevelCollectionModel::MoveFoliageToSelected_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::IsValidMoveFoliageToLevel))
126 Вызывает ActionList.MapAction(Commands.World_SaveSelectedLevels, FExecuteAction::CreateSP(this, &FLevelCollectionModel::SaveSelectedLevels_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::AreAnySelectedLevelsDirty))
130 Вызывает ActionList.MapAction(Commands.World_SaveSelectedLevelAs, FExecuteAction::CreateSP(this, &FLevelCollectionModel::SaveSelectedLevelAs_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::IsSelectedLevelEditable))
134 Вызывает ActionList.MapAction(Commands.World_LoadLevel, FExecuteAction::CreateSP(this, &FLevelCollectionModel::LoadSelectedLevels_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::AreAnySelectedLevelsUnloaded))
138 Вызывает ActionList.MapAction(Commands.World_UnloadLevel, FExecuteAction::CreateSP(this, &FLevelCollectionModel::UnloadSelectedLevels_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::AreAllSelectedLevelsUserManaged))
142 Вызывает ActionList.MapAction( Commands.World_MigrateSelectedLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::MigrateSelectedLevels_Executed), FCanExecuteAction::CreateSP( this, &FLevelCollectionModel::AreAllSelectedLevelsEditable))
147 Вызывает ActionList.MapAction(Commands.AddsActors, FExecuteAction::CreateSP(this, &FLevelCollectionModel::SelectActors_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::AreAnySelectedLevelsEditable))
151 Вызывает ActionList.MapAction(Commands.RemovesActors, FExecuteAction::CreateSP(this, &FLevelCollectionModel::DeselectActors_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::AreAnySelectedLevelsEditable))
155 Вызывает ActionList.MapAction(Commands.ConvertLevelToExternalActors, FExecuteAction::CreateSP(this, &FLevelCollectionModel::ConvertLevelToExternalActors_Executed, true), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::CanConvertAnyLevelToExternalActors, true))
159 Вызывает ActionList.MapAction(Commands.ConvertLevelToInternalActors, FExecuteAction::CreateSP(this, &FLevelCollectionModel::ConvertLevelToExternalActors_Executed, false), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::CanConvertAnyLevelToExternalActors, false))
164 Вызывает ActionList.MapAction( Commands.World_ShowInEditorSelectedLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::ShowInEditorSelectedLevels_Executed ), FCanExecuteAction::CreateSP( this, &FLevelCollectionModel::AreAnySelectedLevelsLoaded ) )
167 Вызывает ActionList.MapAction( Commands.World_HideInEditorSelectedLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::HideInEditorSelectedLevels_Executed ), FCanExecuteAction::CreateSP( this, &FLevelCollectionModel::AreAnySelectedLevelsLoaded ) )
170 Вызывает ActionList.MapAction( Commands.World_ShowInEditorOnlySelectedLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::ShowInEditorOnlySelectedLevels_Executed ), FCanExecuteAction::CreateSP( this, &FLevelCollectionModel::AreAnySelectedLevelsLoaded ) )
173 Вызывает ActionList.MapAction(Commands.World_ShowInEditorAllButSelectedLevels, FExecuteAction::CreateSP(this, &FLevelCollectionModel::ShowInEditorAllButSelectedLevels_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::AreAnySelectedLevelsLoaded))
176 Вызывает ActionList.MapAction(Commands.World_ShowInEditorAllLevels, FExecuteAction::CreateSP(this, &FLevelCollectionModel::ShowInEditorAllLevels_Executed))
178 Вызывает ActionList.MapAction(Commands.World_HideInEditorAllLevels, FExecuteAction::CreateSP(this, &FLevelCollectionModel::HideInEditorAllLevels_Executed))
182 Вызывает ActionList.MapAction( Commands.World_ShowInGameSelectedLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::ShowInGameSelectedLevels_Executed ), FCanExecuteAction::CreateSP( this, &FLevelCollectionModel::CanExecuteGameVisibilityCommandsForSelectedLevels ) )
185 Вызывает ActionList.MapAction( Commands.World_HideInGameSelectedLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::HideInGameSelectedLevels_Executed ), FCanExecuteAction::CreateSP( this, &FLevelCollectionModel::CanExecuteGameVisibilityCommandsForSelectedLevels ) )
188 Вызывает ActionList.MapAction( Commands.World_ShowInGameOnlySelectedLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::ShowInGameOnlySelectedLevels_Executed ), FCanExecuteAction::CreateSP( this, &FLevelCollectionModel::CanExecuteGameVisibilityCommandsForSelectedLevels ) )
191 Вызывает ActionList.MapAction(Commands.World_ShowInGameAllButSelectedLevels, FExecuteAction::CreateSP(this, &FLevelCollectionModel::ShowInGameAllButSelectedLevels_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::CanExecuteGameVisibilityCommandsForSelectedLevels))
194 Вызывает ActionList.MapAction(Commands.World_ShowInGameAllLevels, FExecuteAction::CreateSP(this, &FLevelCollectionModel::ShowInGameAllLevels_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::CanExecuteGameVisibilityCommands))
197 Вызывает ActionList.MapAction(Commands.World_HideInGameAllLevels, FExecuteAction::CreateSP(this, &FLevelCollectionModel::HideInGameAllLevels_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::CanExecuteGameVisibilityCommands))
202 Вызывает ActionList.MapAction( Commands.World_LockSelectedLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::LockSelectedLevels_Executed ) )
205 Вызывает ActionList.MapAction( Commands.World_UnlockSelectedLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::UnlockSelectedLevels_Executed ) )
208 Вызывает ActionList.MapAction(Commands.World_LockOnlySelectedLevels, FExecuteAction::CreateSP(this, &FLevelCollectionModel::LockOnlySelectedLevels_Executed))
211 Вызывает ActionList.MapAction(Commands.World_LockAllButSelectedLevels, FExecuteAction::CreateSP(this, &FLevelCollectionModel::LockAllButSelectedLevels_Executed))
214 Вызывает ActionList.MapAction( Commands.World_LockAllLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::LockAllLevels_Executed ) )
217 Вызывает ActionList.MapAction( Commands.World_UnlockAllLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::UnlockAllLevels_Executed ) )
220 Вызывает ActionList.MapAction( Commands.World_LockReadOnlyLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::ToggleReadOnlyLevels_Executed ) )
223 Вызывает ActionList.MapAction( Commands.World_UnlockReadOnlyLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::ToggleReadOnlyLevels_Executed ) )
228 Вызывает ActionList.MapAction( Commands.SelectAllLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::SelectAllLevels_Executed ) )
231 Вызывает ActionList.MapAction( Commands.DeselectAllLevels, FExecuteAction::CreateSP( this, &FLevelCollectionModel::DeselectAllLevels_Executed ) )
234 Вызывает ActionList.MapAction( Commands.InvertLevelSelection, FExecuteAction::CreateSP( this, &FLevelCollectionModel::InvertSelection_Executed ) )
238 Вызывает ActionList.MapAction( Commands.SCCCheckOut, FExecuteAction::CreateSP( this, &FLevelCollectionModel::OnSCCCheckOut ) )
241 Вызывает ActionList.MapAction( Commands.SCCCheckIn, FExecuteAction::CreateSP( this, &FLevelCollectionModel::OnSCCCheckIn ) )
244 Вызывает ActionList.MapAction( Commands.SCCOpenForAdd, FExecuteAction::CreateSP( this, &FLevelCollectionModel::OnSCCOpenForAdd ) )
247 Вызывает ActionList.MapAction( Commands.SCCHistory, FExecuteAction::CreateSP( this, &FLevelCollectionModel::OnSCCHistory ) )
250 Вызывает ActionList.MapAction( Commands.SCCRefresh, FExecuteAction::CreateSP( this, &FLevelCollectionModel::OnSCCRefresh ) )
253 Вызывает ActionList.MapAction( Commands.SCCDiffAgainstDepot, FExecuteAction::CreateSP( this, &FLevelCollectionModel::OnSCCDiffAgainstDepot ) )
256 Вызывает ActionList.MapAction( Commands.SCCConnect, FExecuteAction::CreateSP( this, &FLevelCollectionModel::OnSCCConnect ) )
```

<a id="sym-1147580"></a>

## FLevelCollectionModel::PopulateLevelsList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 261 · function

```
void FLevelCollectionModel::PopulateLevelsList()
```

AST · строки 261–270

```
263 Вызывает RootLevelsList.Empty()
264 Вызывает AllLevelsList.Empty()
265 Вызывает FilteredLevelsList.Empty()
266 Вызывает SelectedLevelsList.Empty()
267 Вызывает AllLevelsMap.Empty()
269 Вызывает OnLevelsCollectionChanged()
```

<a id="sym-1147581"></a>

## FLevelCollectionModel::PopulateFilteredLevelsList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 272 · function

```
void FLevelCollectionModel::PopulateFilteredLevelsList()
```

AST · строки 272–292

```
274 Вызывает FilteredLevelsList.Empty()
277 Перебор — for (auto& LevelModel : AllLevelsList)
279   Вызывает LevelModel->SetLevelFilteredOutFlag(true)
280   Если (LevelModel->IsPersistent() || PassesAllFilters(*LevelModel))
282     Вызывает FilteredLevelsList.Add(LevelModel)
283     Вызывает LevelModel->SetLevelFilteredOutFlag(false)
288 Цикл — for (auto It = RootLevelsList.CreateIterator(); It; ++It)
290   Вызывает (*It)->OnFilterChanged()
```

<a id="sym-1147582"></a>

## FLevelCollectionModel::Tick

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 294 · function

```
void FLevelCollectionModel::Tick(float DeltaTime)
```

AST · строки 294–340

```
296 Если (GEditor == nullptr)
299   Завершает вызов без значения
302 Если (bRequestedUpdateAllLevels)
304   Вызывает UpdateAllLevels()
307 Если (bRequestedRedrawAllLevels)
309   Вызывает RedrawAllLevels()
312 Если (bRequestedUpdateActorsCount)
314   Вызывает UpdateLevelActorsCount()
317 Если (IsSimulating())
320   Перебор — for (TSharedPtr<FLevelModel>& LevelModel : AllLevelsList)
322     Вызывает LevelModel->UpdateSimulationStatus(nullptr)
326   Перебор — for (ULevelStreaming* StreamingLevel : GetSimulationWorld()->GetStreamingLevels())
329     Объявляет — const FString PrefixedPackageName = StreamingLevel->GetWorldAssetPackageName();
330     Объявляет — const FString NonPrefixedPackageName = FPackageName::GetLongPackagePath(PrefixedPackageName) + "/" + FPackageName::GetLongPackageAssetName(PrefixedPackageName).RightChop(GetSimulationWorld()->StreamingLevelsPrefix.Len());
333     Объявляет — TSharedPtr<FLevelModel> LevelModel = FindLevelModel(FName(*NonPrefixedPackageName));
334     Если (LevelModel.IsValid())
336       Вызывает LevelModel->UpdateSimulationStatus(StreamingLevel)
```

<a id="sym-1147583"></a>

## FLevelCollectionModel::GetStatId

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 342 · function

```
TStatId FLevelCollectionModel::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FLevelCollectionModel, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FLevelCollectionModel, STATGROUP_Tickables)
```

<a id="sym-1147584"></a>

## FLevelCollectionModel::IsReadOnly

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 347 · function

```
bool FLevelCollectionModel::IsReadOnly() const
```

Возвращает результат IsSimulating без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–351

```
350 Возвращает IsSimulating()
```

<a id="sym-1147585"></a>

## FLevelCollectionModel::IsSimulating

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 353 · function

```
bool FLevelCollectionModel::IsSimulating() const
```

AST · строки 353–356

```
355 Возвращает (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != NULL)
```

<a id="sym-1147586"></a>

## FLevelCollectionModel::GetSimulationWorld

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 358 · function

```
UWorld * FLevelCollectionModel::GetSimulationWorld() const
```

AST · строки 358–361

```
360 Возвращает GEditor->PlayWorld
```

<a id="sym-1147587"></a>

## FLevelCollectionModel::IsOriginRebasingEnabled

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 363 · function

```
bool FLevelCollectionModel::IsOriginRebasingEnabled() const
```

AST · строки 363–367

```
365 Объявляет — UWorld* ThisWorld = GetWorld();
366 Возвращает ThisWorld && ThisWorld->GetWorldSettings()->bEnableWorldOriginRebasing
```

<a id="sym-1147588"></a>

## FLevelCollectionModel::GetRootLevelList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 369 · function

```
FLevelModelList & FLevelCollectionModel::GetRootLevelList()
```

Границы Ctags · строки 369–372

```
371 Возвращает RootLevelsList
```

<a id="sym-1147589"></a>

## FLevelCollectionModel::GetAllLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 374 · function

```
const FLevelModelList & FLevelCollectionModel::GetAllLevels() const
```

Границы Ctags · строки 374–377

```
376 Возвращает AllLevelsList
```

<a id="sym-1147590"></a>

## FLevelCollectionModel::GetFilteredLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 379 · function

```
const FLevelModelList & FLevelCollectionModel::GetFilteredLevels() const
```

Границы Ctags · строки 379–382

```
381 Возвращает FilteredLevelsList
```

<a id="sym-1147591"></a>

## FLevelCollectionModel::GetSelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 384 · function

```
const FLevelModelList & FLevelCollectionModel::GetSelectedLevels() const
```

Границы Ctags · строки 384–387

```
386 Возвращает SelectedLevelsList
```

<a id="sym-1147592"></a>

## FLevelCollectionModel::AddFilter

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 389 · function

```
void FLevelCollectionModel::AddFilter(const TSharedRef<LevelFilter> & InFilter)
```

AST · строки 389–393

```
391 Вызывает Filters->Add(InFilter)
392 Вызывает OnFilterChanged()
```

<a id="sym-1147593"></a>

## FLevelCollectionModel::RemoveFilter

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 395 · function

```
void FLevelCollectionModel::RemoveFilter(const TSharedRef<LevelFilter> & InFilter)
```

AST · строки 395–399

```
397 Вызывает Filters->Remove(InFilter)
398 Вызывает OnFilterChanged()
```

<a id="sym-1147594"></a>

## FLevelCollectionModel::IsFilterActive

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 401 · function

```
bool FLevelCollectionModel::IsFilterActive() const
```

AST · строки 401–404

```
403 Возвращает (AllLevelsList.Num() != FilteredLevelsList.Num())
```

<a id="sym-1147595"></a>

## FLevelCollectionModel::SetSelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 406 · function

```
void FLevelCollectionModel::SetSelectedLevels(const FLevelModelList & InList)
```

AST · строки 406–427

```
409 Перебор — for (auto LevelModel : SelectedLevelsList)
411   Вызывает LevelModel->SetLevelSelectionFlag(false)
414 Вызывает SelectedLevelsList.Empty()
417 Перебор — for (auto& LevelModel : InList)
419   Если (LevelModel.IsValid() && PassesAllFilters(*LevelModel))
421     Вызывает LevelModel->SetLevelSelectionFlag(true)
422     Вызывает SelectedLevelsList.Add(LevelModel)
426 Вызывает OnLevelsSelectionChanged()
```

<a id="sym-1147596"></a>

## FLevelCollectionModel::SetSelectedLevelsFromWorld

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 429 · function

```
void FLevelCollectionModel::SetSelectedLevelsFromWorld()
```

AST · строки 429–443

```
431 Объявляет — TArray<TObjectPtr<ULevel>>& SelectedLevelObjects = CurrentWorld->GetSelectedLevels();
432 Объявляет — FLevelModelList LevelsToSelect;
433 Перебор — for (ULevel* LevelObject : SelectedLevelObjects)
435   Объявляет — TSharedPtr<FLevelModel> LevelModel = FindLevelModel(LevelObject);
436   Если (LevelModel.IsValid())
438     Вызывает LevelsToSelect.Add(LevelModel)
442 Вызывает SetSelectedLevels(LevelsToSelect)
```

<a id="sym-1147597"></a>

## FLevelCollectionModel::FindLevelModel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 445 · function

```
TSharedPtr<FLevelModel> FLevelCollectionModel::FindLevelModel(ULevel * InLevel) const
```

AST · строки 445–460

```
447 Если (InLevel)
449   Цикл — for (auto It = AllLevelsList.CreateConstIterator(); It; ++It)
451     Если ((*It)->GetLevelObject() == InLevel)
453       Возвращает (*It)
459 Возвращает TSharedPtr<FLevelModel>()
```

<a id="sym-1147598"></a>

## FLevelCollectionModel::FindLevelModel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 462 · function

```
TSharedPtr<FLevelModel> FLevelCollectionModel::FindLevelModel(const FName & PackageName) const
```

AST · строки 462–472

```
464 Объявляет — const TSharedPtr<FLevelModel>* LevelModel = AllLevelsMap.Find(PackageName);
465 Если (LevelModel != NULL)
467   Возвращает *LevelModel
471 Возвращает TSharedPtr<FLevelModel>()
```

<a id="sym-1147599"></a>

## FLevelCollectionModel::IterateHierarchy

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 474 · function

```
void FLevelCollectionModel::IterateHierarchy(FLevelModelVisitor & Visitor)
```

AST · строки 474–480

```
476 Цикл — for (auto It = RootLevelsList.CreateIterator(); It; ++It)
478   Вызывает (*It)->Accept(Visitor)
```

<a id="sym-1147600"></a>

## FLevelCollectionModel::HideLevelsInEditor

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 482 · function

```
void FLevelCollectionModel::HideLevelsInEditor(const FLevelModelList & InLevelList)
```

AST с фрагментами · строки 482–515

```
484 Если (IsReadOnly())
486   Завершает вызов без значения
490 Объявляет — UWorldComposition* WorldComposition = GetWorld()->WorldComposition;
491 Если (WorldComposition)
493   Записывает в WorldComposition->bTemporarilyDisableOriginTracking значение true
495 Операция — ON_SCOPE_EXIT { // Reenable Origin Tracking if (WorldComposition) { WorldComposition->bTemporarilyDisableOriginTracking = false; } }
505 Объявляет — TArray<FLevelModel*> LevelModels;
506 Объявляет — TArray<bool> bVisible;
507 Цикл — for (auto It = InLevelList.CreateConstIterator(); It; ++It)
509   Вызывает LevelModels.Add(It->Get())
510   Вызывает bVisible.Add(false)
512 Вызывает FLevelModel::SetVisibleInEditor(LevelModels, bVisible)
514 Вызывает RequestUpdateAllLevels()
```

<a id="sym-1147601"></a>

## FLevelCollectionModel::ShowLevelsInEditor

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 517 · function

```
void FLevelCollectionModel::ShowLevelsInEditor(const FLevelModelList & InLevelList)
```

AST с фрагментами · строки 517–552

```
519 Если (IsReadOnly())
521   Завершает вызов без значения
525 Объявляет — UWorldComposition* WorldComposition = GetWorld()->WorldComposition;
526 Если (WorldComposition)
528   Записывает в WorldComposition->bTemporarilyDisableOriginTracking значение true
530 Операция — ON_SCOPE_EXIT { // Reenable Origin Tracking if (WorldComposition) { WorldComposition->bTemporarilyDisableOriginTracking = false; } }
539 Вызывает OnPreShowLevels(InLevelList)
542 Объявляет — TArray<FLevelModel*> LevelModels;
543 Объявляет — TArray<bool> bVisible;
544 Цикл — for (auto It = InLevelList.CreateConstIterator(); It; ++It)
546   Вызывает LevelModels.Add(It->Get())
547   Вызывает bVisible.Add(true)
549 Вызывает FLevelModel::SetVisibleInEditor(LevelModels, bVisible)
551 Вызывает RequestUpdateAllLevels()
```

<a id="sym-1147602"></a>

## FLevelCollectionModel::ShowInEditorOnlySelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 554 · function

```
void FLevelCollectionModel::ShowInEditorOnlySelectedLevels()
```

Передаёт управление ShowInEditorOnlySelectedLevels_Executed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 554–557

```
556 Вызывает ShowInEditorOnlySelectedLevels_Executed()
```

<a id="sym-1147603"></a>

## FLevelCollectionModel::ShowInEditorAllButSelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 559 · function

```
void FLevelCollectionModel::ShowInEditorAllButSelectedLevels()
```

Передаёт управление ShowInEditorAllButSelectedLevels_Executed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает ShowInEditorAllButSelectedLevels_Executed()
```

<a id="sym-1147604"></a>

## FLevelCollectionModel::HideLevelsInGame

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 564 · function

```
void FLevelCollectionModel::HideLevelsInGame(const FLevelModelList & InLevelList)
```

AST · строки 564–575

```
567 Объявляет — TArray<FLevelModel*> LevelModels;
568 Объявляет — TArray<bool> bVisible;
569 Цикл — for (auto It = InLevelList.CreateConstIterator(); It; ++It)
571   Вызывает LevelModels.Add(It->Get())
572   Вызывает bVisible.Add(false)
574 Вызывает FLevelModel::SetVisibleInGame(LevelModels, bVisible)
```

<a id="sym-1147605"></a>

## FLevelCollectionModel::ShowLevelsInGame

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 577 · function

```
void FLevelCollectionModel::ShowLevelsInGame(const FLevelModelList & InLevelList)
```

AST · строки 577–588

```
580 Объявляет — TArray<FLevelModel*> LevelModels;
581 Объявляет — TArray<bool> bVisible;
582 Цикл — for (auto It = InLevelList.CreateConstIterator(); It; ++It)
584   Вызывает LevelModels.Add(It->Get())
585   Вызывает bVisible.Add(true)
587 Вызывает FLevelModel::SetVisibleInGame(LevelModels, bVisible)
```

<a id="sym-1147606"></a>

## FLevelCollectionModel::ShowInGameOnlySelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 590 · function

```
void FLevelCollectionModel::ShowInGameOnlySelectedLevels()
```

Передаёт управление ShowInGameOnlySelectedLevels_Executed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 590–593

```
592 Вызывает ShowInGameOnlySelectedLevels_Executed()
```

<a id="sym-1147607"></a>

## FLevelCollectionModel::ShowInGameAllButSelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 595 · function

```
void FLevelCollectionModel::ShowInGameAllButSelectedLevels()
```

Передаёт управление ShowInGameAllButSelectedLevels_Executed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 595–598

```
597 Вызывает ShowInGameAllButSelectedLevels_Executed()
```

<a id="sym-1147608"></a>

## FLevelCollectionModel::UnlockLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 600 · function

```
void FLevelCollectionModel::UnlockLevels(const FLevelModelList & InLevelList)
```

AST · строки 600–615

```
602 Если (!IsReadOnly())
604   Объявляет — const FText UndoTransactionText = (InLevelList.Num() == 1) ? LOCTEXT("UnlockLevel", "Unlock Level") : LOCTEXT("UnlockMultipleLevels", "Unlock Multiple Levels");
608   Объявляет — const FScopedTransaction Transaction(UndoTransactionText);
610   Цикл — for (auto It = InLevelList.CreateConstIterator(); It; ++It)
612     Вызывает (*It)->SetLocked(false)
```

<a id="sym-1147609"></a>

## FLevelCollectionModel::LockLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 617 · function

```
void FLevelCollectionModel::LockLevels(const FLevelModelList & InLevelList)
```

AST · строки 617–632

```
619 Если (!IsReadOnly())
621   Объявляет — const FText UndoTransactionText = (InLevelList.Num() == 1) ? LOCTEXT("LockLevel", "Lock Level") : LOCTEXT("LockMultipleLevels", "Lock Multiple Levels");
625   Объявляет — const FScopedTransaction Transaction(UndoTransactionText);
627   Цикл — for (auto It = InLevelList.CreateConstIterator(); It; ++It)
629     Вызывает (*It)->SetLocked(true)
```

<a id="sym-1147610"></a>

## FLevelCollectionModel::LockOnlySelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 634 · function

```
void FLevelCollectionModel::LockOnlySelectedLevels()
```

Передаёт управление LockOnlySelectedLevels_Executed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 634–637

```
636 Вызывает LockOnlySelectedLevels_Executed()
```

<a id="sym-1147611"></a>

## FLevelCollectionModel::LockAllButSelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 639 · function

```
void FLevelCollectionModel::LockAllButSelectedLevels()
```

Передаёт управление LockAllButSelectedLevels_Executed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает LockAllButSelectedLevels_Executed()
```

<a id="sym-1147612"></a>

## FLevelCollectionModel::SaveLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 644 · function

```
void FLevelCollectionModel::SaveLevels(const FLevelModelList & InLevelList)
```

AST · строки 644–715

```
646 Если (IsReadOnly())
648   Завершает вызов без значения
652 Объявляет — FLevelModelList LevelModelsToSave;
653 Объявляет — TArray<ULevel*> LevelsToSave;
654 Цикл — for (auto It = InLevelList.CreateConstIterator(); It; ++It)
656   Если ((*It)->GetLevelObject())
658     Если (!(*It)->IsVisibleInEditor())
660       Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "UnableToSaveInvisibleLevels", "Save aborted.  Levels must be made visible before they can be saved.") )
661       Завершает вызов без значения
663     Иначе
663       Если ((*It)->IsLocked())
665         Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "UnableToSaveLockedLevels", "Save aborted.  Level must be unlocked before it can be saved.") )
666         Завершает вызов без значения
669     Вызывает LevelModelsToSave.Add(*It)
670     Вызывает LevelsToSave.Add((*It)->GetLevelObject())
674 Объявляет — TArray< UPackage* > PackagesNotNeedingCheckout;
677 Объявляет — bool bCheckDirty = Algo::AnyOf(LevelsToSave, [](const ULevel* InLevel) -> bool { return (InLevel != nullptr) && InLevel->IsUsingExternalActors(); });
680 Если (FEditorFileUtils::PromptToCheckoutLevels(bCheckDirty, LevelsToSave, &PackagesNotNeedingCheckout))
682   Цикл — for (auto It = LevelsToSave.CreateIterator(); It; ++It)
684     Вызывает FEditorFileUtils::SaveLevel(*It)
688   Если (GEditor)
690     Вызывает GEditor->RunDeferredMarkForAddFiles()
693 Иначе
693   Если (PackagesNotNeedingCheckout.Num() > 0)
697     Цикл — for (int32 LevelIdx = 0; LevelIdx < LevelsToSave.Num(); ++LevelIdx)
699       Объявляет — ULevel* Level = LevelsToSave[LevelIdx];
700       Если (PackagesNotNeedingCheckout.Contains(Level->GetOutermost()))
702         Вызывает FEditorFileUtils::SaveLevel(Level)
704       Иначе
707         Вызывает LevelModelsToSave.RemoveAt(LevelIdx)
708         Вызывает LevelsToSave.RemoveAt(LevelIdx)
714 Вызывает SetSelectedLevels(LevelModelsToSave)
```

<a id="sym-1147613"></a>

## FLevelCollectionModel::SaveLevels::__anon01b05dc60102

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 677 · function

```
bool FLevelCollectionModel::SaveLevels::__anon01b05dc60102(const ULevel* InLevel)
```

Лямбда AST · строки 677–677

```
677 Захват лямбды — []
677 Возвращает (InLevel != nullptr) && InLevel->IsUsingExternalActors()
```

<a id="sym-1147614"></a>

## FLevelCollectionModel::LoadLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 717 · function

```
void FLevelCollectionModel::LoadLevels(const FLevelModelList & InLevelList)
```

AST · строки 717–744

```
719 Если (IsReadOnly())
721   Завершает вызов без значения
724 Вызывает GWarn->BeginSlowTask(LOCTEXT("LoadWorldTiles", "Loading levels"), true)
726 Вызывает OnPreLoadLevels(InLevelList)
728 Объявляет — int32 LevelIdx = 0;
729 Перебор — for (TSharedPtr<FLevelModel> LevelModel : InLevelList)
731   Вызывает GWarn->StatusUpdate(LevelIdx++, InLevelList.Num(), FText::Format(LOCTEXT("LoadingWorldTiles", "Loading: {0}..." ), FText::FromString(LevelModel->GetLongPackageName().ToString())) )
735   Вызывает LevelModel->LoadLevel()
738 Если (InLevelList.Num() > 0)
740   Вызывает GEditor->ResetTransaction(LOCTEXT("LoadingWorldTilesTransReset", "Loading Levels"))
743 Вызывает GWarn->EndSlowTask()
```

<a id="sym-1147615"></a>

## FLevelCollectionModel::UnloadLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 746 · function

```
void FLevelCollectionModel::UnloadLevels(const FLevelModelList & InLevelList)
```

AST · строки 746–811

```
748 Если (InLevelList.Num() == 0)
750   Завершает вызов без значения
753 Объявляет — UWorld* ThisWorld = GetWorld();
754 Вызывает check(ThisWorld != nullptr)
756 Если (GLevelEditorModeTools().IsModeActive(FBuiltinEditorModes::EM_Landscape))
758   Вызывает GLevelEditorModeTools().ActivateDefaultMode()
761 Вызывает BroadcastPreLevelsUnloaded()
764 Объявляет — const FLevelModelList LevelListCopy = InLevelList;
765 Цикл — for (auto It = LevelListCopy.CreateConstIterator(); It; ++It)
767   Объявляет — TSharedPtr<FLevelModel> LevelModel = (*It);
768   Объявляет — ULevel* Level = LevelModel->GetLevelObject();
770   Если (Level != nullptr && !LevelModel->IsPersistent() && LevelModel->IsUserManaged())
774     Цикл — for (auto ActorIt = Level->Actors.CreateIterator(); ActorIt; ++ActorIt)
776       Вызывает GEditor->SelectActor((*ActorIt), /*bInSelected=*/ false, /*bSelectEvenIfHidden=*/ false)
781     Объявляет — FName LevelPackageName = LevelModel->GetLongPackageName();
782     Объявляет — auto Predicate = [&](ULevelStreaming* StreamingLevel) { return (StreamingLevel && StreamingLevel->GetWorldAssetPackageFName() == LevelPackageName && StreamingLevel->HasAnyFlags(RF_Transient)); };
787     Если (ULevelStreaming*const* StreamingLevel = ThisWorld->GetStreamingLevels().FindByPredicate(Predicate))
789       Вызывает (*StreamingLevel)->MarkAsGarbage()
790       Вызывает ThisWorld->RemoveStreamingLevel(*StreamingLevel)
794     Вызывает EditorLevelUtils::RemoveLevelFromWorld(Level)
796   Иначе
796     Если (ULevelStreaming* StreamingLevel = Cast<ULevelStreaming>(LevelModel->GetNodeObject()))
798       Вызывает StreamingLevel->MarkAsGarbage()
799       Вызывает ThisWorld->RemoveStreamingLevel(StreamingLevel)
803 Вызывает BroadcastPostLevelsUnloaded()
805 Вызывает GEditor->ResetTransaction( LOCTEXT("RemoveLevelTransReset", "Removing Levels from World") )
808 Вызывает CollectGarbage( GARBAGE_COLLECTION_KEEPFLAGS )
810 Вызывает PopulateLevelsList()
```

<a id="sym-1147616"></a>

## FLevelCollectionModel::UnloadLevels::__anon01b05dc60202

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 783 · function

```
FLevelCollectionModel::UnloadLevels::__anon01b05dc60202(ULevelStreaming* StreamingLevel)
```

Лямбда AST · строки 783–785

```
782 Захват лямбды — [&]
784 Возвращает (StreamingLevel && StreamingLevel->GetWorldAssetPackageFName() == LevelPackageName && StreamingLevel->HasAnyFlags(RF_Transient))
```

<a id="sym-1147617"></a>

## FLevelCollectionModel::TranslateLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 813 · function

```
void FLevelCollectionModel::TranslateLevels(const FLevelModelList & InLevels,FVector2D InDelta,bool bSnapDelta)
```

AST · строки 813–815

```
814 Пустое тело функции.
```

<a id="sym-1147618"></a>

## FLevelCollectionModel::SnapTranslationDelta

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 817 · function

```
FVector2D FLevelCollectionModel::SnapTranslationDelta(const FLevelModelList & InLevelList,FVector2D InTranslationDelta,bool bBoundsSnapping,FVector2D::FReal InSnappingValue)
```

AST · строки 817–820

```
819 Возвращает InTranslationDelta
```

<a id="sym-1147619"></a>

## FLevelCollectionModel::UpdateTranslationDelta

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 822 · function

```
void FLevelCollectionModel::UpdateTranslationDelta(const FLevelModelList & InLevelList,FVector2D InTranslationDelta,bool bBoundsSnapping,FVector2D::FReal InSnappingValue)
```

AST · строки 822–844

```
824 Объявляет — FLevelModelList EditableLevels;
826 Цикл — for (auto It = InLevelList.CreateConstIterator(); It; ++It)
828   Если ((*It)->IsEditable())
830     Вызывает EditableLevels.Add(*It)
835 Если (InTranslationDelta != FVector2D::ZeroVector)
837   Записывает в InTranslationDelta значение SnapTranslationDelta(EditableLevels, InTranslationDelta, bBoundsSnapping, InSnappingValue)
840 Цикл — for (auto It = EditableLevels.CreateIterator(); It; ++It)
842   Вызывает (*It)->SetLevelTranslationDelta(InTranslationDelta)
```

<a id="sym-1147620"></a>

## FLevelCollectionModel::AssignParent

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 846 · function

```
void FLevelCollectionModel::AssignParent(const FLevelModelList & InLevels,TSharedPtr<FLevelModel> InParent)
```

AST · строки 846–855

```
849 Цикл — for (auto It = InLevels.CreateConstIterator(); It; ++It)
851   Вызывает (*It)->AttachTo(InParent)
854 Вызывает OnLevelsHierarchyChanged()
```

<a id="sym-1147621"></a>

## FLevelCollectionModel::AddExistingLevelsFromAssetData

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 857 · function

```
void FLevelCollectionModel::AddExistingLevelsFromAssetData(const TArray<FAssetData> & WorldList)
```

AST · строки 857–860

```
858 Пустое тело функции.
```

<a id="sym-1147622"></a>

## FLevelCollectionModel::CreateDragDropOp

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 862 · function

```
TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> FLevelCollectionModel::CreateDragDropOp() const
```

Возвращает результат MakeShareable с аргументами  new WorldHierarchy::FWorldBrowserDragDropOp . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–865

```
864 Возвращает MakeShareable( new WorldHierarchy::FWorldBrowserDragDropOp )
```

<a id="sym-1147623"></a>

## FLevelCollectionModel::CreateDragDropOp

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 867 · function

```
TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> FLevelCollectionModel::CreateDragDropOp(const FLevelModelList & InLevels) const
```

AST · строки 867–870

```
869 Возвращает TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp>()
```

<a id="sym-1147624"></a>

## FLevelCollectionModel::PassesAllFilters

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 872 · function

```
bool FLevelCollectionModel::PassesAllFilters(const FLevelModel & Item) const
```

AST · строки 872–880

```
874 Если (Item.IsPersistent() || Filters->PassesAllFilters(&Item))
876   Возвращает true
879 Возвращает false
```

<a id="sym-1147625"></a>

## FLevelCollectionModel::BuildHierarchyMenu

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 882 · function

```
void FLevelCollectionModel::BuildHierarchyMenu(FMenuBuilder & InMenuBuilder,EBuildHierarchyMenuFlags Flags) const
```

AST · строки 882–884

```
883 Пустое тело функции.
```

<a id="sym-1147626"></a>

## FLevelCollectionModel::CustomizeFileMainMenu

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 886 · function

```
void FLevelCollectionModel::CustomizeFileMainMenu(FMenuBuilder & InMenuBuilder) const
```

AST · строки 886–904

```
888 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
891 Вызывает CacheCanExecuteSourceControlVars()
893 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("SourceControl", "Revision Control"), LOCTEXT("SourceControl_ToolTip", "Revision Control Options"), FNewMenuDelegate::CreateSP(const_cast<FLevelCollectionModel*>(this), &FLevelCollectionModel::FillSourceControlSubMenu))
898 Если (AreAnyLevelsSelected())
900   Вызывает InMenuBuilder.AddMenuEntry( Commands.World_SaveSelectedLevels )
901   Вызывает InMenuBuilder.AddMenuEntry( Commands.World_SaveSelectedLevelAs )
902   Вызывает InMenuBuilder.AddMenuEntry( Commands.World_MigrateSelectedLevels )
```

<a id="sym-1147627"></a>

## FLevelCollectionModel::GetPlayerView

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 906 · function

```
bool FLevelCollectionModel::GetPlayerView(FVector & Location,FRotator & Rotation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 906–909

```
908 Возвращает false
```

<a id="sym-1147628"></a>

## FLevelCollectionModel::GetObserverView

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 911 · function

```
bool FLevelCollectionModel::GetObserverView(FVector & Location,FRotator & Rotation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 911–914

```
913 Возвращает false
```

<a id="sym-1147629"></a>

## FLevelCollectionModel::CompareLevelsZOrder

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 916 · function

```
bool FLevelCollectionModel::CompareLevelsZOrder(TSharedPtr<FLevelModel> InA,TSharedPtr<FLevelModel> InB) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 916–919

```
918 Возвращает false
```

<a id="sym-1147630"></a>

## FLevelCollectionModel::RegisterDetailsCustomization

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 921 · function

```
void FLevelCollectionModel::RegisterDetailsCustomization(FPropertyEditorModule & InPropertyModule,TSharedPtr<IDetailsView> InDetailsView)
```

AST · строки 921–924

```
923 Пустое тело функции.
```

<a id="sym-1147631"></a>

## FLevelCollectionModel::UnregisterDetailsCustomization

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 926 · function

```
void FLevelCollectionModel::UnregisterDetailsCustomization(FPropertyEditorModule & InPropertyModule,TSharedPtr<IDetailsView> InDetailsView)
```

AST · строки 926–929

```
928 Пустое тело функции.
```

<a id="sym-1147632"></a>

## FLevelCollectionModel::RequestUpdateAllLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 931 · function

```
void FLevelCollectionModel::RequestUpdateAllLevels()
```

Выполняет присваивание bRequestedUpdateAllLevels из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 931–934

```
933 Записывает в bRequestedUpdateAllLevels значение true
```

<a id="sym-1147633"></a>

## FLevelCollectionModel::RequestRedrawAllLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 936 · function

```
void FLevelCollectionModel::RequestRedrawAllLevels()
```

Выполняет присваивание bRequestedRedrawAllLevels из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 936–939

```
938 Записывает в bRequestedRedrawAllLevels значение true
```

<a id="sym-1147634"></a>

## FLevelCollectionModel::UpdateAllLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 941 · function

```
void FLevelCollectionModel::UpdateAllLevels()
```

AST · строки 941–954

```
943 Записывает в bRequestedUpdateAllLevels значение false
945 Цикл — for (auto It = AllLevelsList.CreateConstIterator(); It; ++It)
947   Вызывает (*It)->Update()
951 Объявляет — FBox WorldBounds = GetLevelsBoundingBox(AllLevelsList, false);
952 Записывает в WorldSize.X значение FMath::RoundToInt(WorldBounds.GetSize().X)
953 Записывает в WorldSize.Y значение FMath::RoundToInt(WorldBounds.GetSize().Y)
```

<a id="sym-1147635"></a>

## FLevelCollectionModel::RedrawAllLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 956 · function

```
void FLevelCollectionModel::RedrawAllLevels()
```

AST · строки 956–964

```
958 Записывает в bRequestedRedrawAllLevels значение false
960 Цикл — for (auto It = AllLevelsList.CreateConstIterator(); It; ++It)
962   Вызывает (*It)->UpdateVisuals()
```

<a id="sym-1147636"></a>

## FLevelCollectionModel::UpdateLevelActorsCount

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 966 · function

```
void FLevelCollectionModel::UpdateLevelActorsCount()
```

AST · строки 966–974

```
968 Цикл — for( auto It = AllLevelsList.CreateIterator(); It; ++It )
970   Вызывает (*It)->UpdateLevelActorsCount()
973 Записывает в bRequestedUpdateActorsCount значение false
```

<a id="sym-1147637"></a>

## FLevelCollectionModel::IsOneLevelSelected

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 976 · function

```
bool FLevelCollectionModel::IsOneLevelSelected() const
```

AST · строки 976–979

```
978 Возвращает SelectedLevelsList.Num() == 1
```

<a id="sym-1147638"></a>

## FLevelCollectionModel::AreAnyLevelsSelected

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 981 · function

```
bool FLevelCollectionModel::AreAnyLevelsSelected() const
```

AST · строки 981–984

```
983 Возвращает SelectedLevelsList.Num() > 0
```

<a id="sym-1147639"></a>

## FLevelCollectionModel::AreAllSelectedLevelsUserManaged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 986 · function

```
bool FLevelCollectionModel::AreAllSelectedLevelsUserManaged() const
```

AST · строки 986–997

```
988 Цикл — for (int32 LevelIdx = 0; LevelIdx < SelectedLevelsList.Num(); LevelIdx++)
990   Если (!SelectedLevelsList[LevelIdx]->IsUserManaged())
992     Возвращает false
996 Возвращает AreAnyLevelsSelected()
```

<a id="sym-1147640"></a>

## FLevelCollectionModel::AreAllSelectedLevelsLoaded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 999 · function

```
bool FLevelCollectionModel::AreAllSelectedLevelsLoaded() const
```

AST · строки 999–1010

```
1001 Цикл — for (int32 LevelIdx = 0; LevelIdx < SelectedLevelsList.Num(); LevelIdx++)
1003   Если (SelectedLevelsList[LevelIdx]->IsLoaded() == false)
1005     Возвращает false
1009 Возвращает AreAnyLevelsSelected()
```

<a id="sym-1147641"></a>

## FLevelCollectionModel::AreAnySelectedLevelsLoaded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1012 · function

```
bool FLevelCollectionModel::AreAnySelectedLevelsLoaded() const
```

AST · строки 1012–1015

```
1014 Возвращает !AreAllSelectedLevelsUnloaded()
```

<a id="sym-1147642"></a>

## FLevelCollectionModel::AreAllSelectedLevelsUnloaded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1017 · function

```
bool FLevelCollectionModel::AreAllSelectedLevelsUnloaded() const
```

AST · строки 1017–1028

```
1019 Цикл — for (int32 LevelIdx = 0; LevelIdx < SelectedLevelsList.Num(); LevelIdx++)
1021   Если (SelectedLevelsList[LevelIdx]->IsLoaded() == true)
1023     Возвращает false
1027 Возвращает true
```

<a id="sym-1147643"></a>

## FLevelCollectionModel::AreAnySelectedLevelsUnloaded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1030 · function

```
bool FLevelCollectionModel::AreAnySelectedLevelsUnloaded() const
```

AST · строки 1030–1033

```
1032 Возвращает !AreAllSelectedLevelsLoaded()
```

<a id="sym-1147644"></a>

## FLevelCollectionModel::AreAllSelectedLevelsEditable

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1035 · function

```
bool FLevelCollectionModel::AreAllSelectedLevelsEditable() const
```

AST · строки 1035–1046

```
1037 Цикл — for (auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
1039   Если ((*It)->IsEditable() == false)
1041     Возвращает false
1045 Возвращает AreAnyLevelsSelected()
```

<a id="sym-1147645"></a>

## FLevelCollectionModel::AreAllSelectedLevelsEditableAndNotPersistent

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1048 · function

```
bool FLevelCollectionModel::AreAllSelectedLevelsEditableAndNotPersistent() const
```

AST · строки 1048–1059

```
1050 Цикл — for (auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
1052   Если ((*It)->IsEditable() == false || (*It)->IsPersistent() || !(*It)->IsUserManaged())
1054     Возвращает false
1058 Возвращает AreAnyLevelsSelected()
```

<a id="sym-1147646"></a>

## FLevelCollectionModel::AreAllSelectedLevelsEditableAndVisible

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1061 · function

```
bool FLevelCollectionModel::AreAllSelectedLevelsEditableAndVisible() const
```

AST · строки 1061–1073

```
1063 Цикл — for (auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
1065   Если ((*It)->IsEditable() == false || (*It)->IsVisibleInEditor() == false)
1068     Возвращает false
1072 Возвращает AreAnyLevelsSelected()
```

<a id="sym-1147647"></a>

## FLevelCollectionModel::AreAnySelectedLevelsEditable

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1075 · function

```
bool FLevelCollectionModel::AreAnySelectedLevelsEditable() const
```

AST · строки 1075–1086

```
1077 Цикл — for (auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
1079   Если ((*It)->IsEditable() == true)
1081     Возвращает true
1085 Возвращает false
```

<a id="sym-1147648"></a>

## FLevelCollectionModel::AreAnySelectedLevelsEditableAndVisible

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1088 · function

```
bool FLevelCollectionModel::AreAnySelectedLevelsEditableAndVisible() const
```

AST · строки 1088–1100

```
1090 Цикл — for (auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
1092   Если ((*It)->IsEditable() == true && (*It)->IsVisibleInEditor() == true)
1095     Возвращает true
1099 Возвращает false
```

<a id="sym-1147649"></a>

## FLevelCollectionModel::CanExecuteGameVisibilityCommandsForSelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1102 · function

```
bool FLevelCollectionModel::CanExecuteGameVisibilityCommandsForSelectedLevels() const
```

AST · строки 1102–1105

```
1104 Возвращает AreAnySelectedLevelsLoaded() && CanExecuteGameVisibilityCommands()
```

<a id="sym-1147650"></a>

## FLevelCollectionModel::CanExecuteGameVisibilityCommands

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1107 · function

```
bool FLevelCollectionModel::CanExecuteGameVisibilityCommands() const
```

AST · строки 1107–1110

```
1109 Возвращает !WorldHierarchy::IsInPie()
```

<a id="sym-1147651"></a>

## FLevelCollectionModel::IsSelectedLevelEditable

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1112 · function

```
bool FLevelCollectionModel::IsSelectedLevelEditable() const
```

AST · строки 1112–1120

```
1114 Если (SelectedLevelsList.Num() == 1)
1116   Возвращает SelectedLevelsList[0]->IsEditable()
1119 Возвращает false
```

<a id="sym-1147652"></a>

## FLevelCollectionModel::IsNewLightingScenarioState

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1122 · function

```
bool FLevelCollectionModel::IsNewLightingScenarioState(bool bExistingState) const
```

AST · строки 1122–1130

```
1124 Если (SelectedLevelsList.Num() == 1)
1126   Возвращает SelectedLevelsList[0]->IsLightingScenario() != bExistingState
1129 Возвращает false
```

<a id="sym-1147653"></a>

## FLevelCollectionModel::SetIsLightingScenario

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1132 · function

```
void FLevelCollectionModel::SetIsLightingScenario(bool bNewLightingScenario)
```

AST · строки 1132–1138

```
1134 Если (SelectedLevelsList.Num() == 1)
1136   Вызывает SelectedLevelsList[0]->SetIsLightingScenario(bNewLightingScenario)
```

<a id="sym-1147654"></a>

## FLevelCollectionModel::AreAnySelectedLevelsDirty

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1140 · function

```
bool FLevelCollectionModel::AreAnySelectedLevelsDirty() const
```

AST · строки 1140–1151

```
1142 Цикл — for (auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
1144   Если ((*It)->IsLoaded() == true && (*It)->IsDirty() == true)
1146     Возвращает true
1150 Возвращает false
```

<a id="sym-1147655"></a>

## FLevelCollectionModel::AreActorsSelected

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1153 · function

```
bool FLevelCollectionModel::AreActorsSelected() const
```

AST · строки 1153–1156

```
1155 Возвращает GEditor->GetSelectedActorCount() > 0
```

<a id="sym-1147656"></a>

## FLevelCollectionModel::CanConvertAnyLevelToExternalActors

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1158 · function

```
bool FLevelCollectionModel::CanConvertAnyLevelToExternalActors(bool bExternal) const
```

AST · строки 1158–1172

```
1160 Если (SelectedLevelsList.Num())
1162   Перебор — for (const TSharedPtr<FLevelModel>& LevelModel : SelectedLevelsList)
1164     Если (!LevelModel->CanConvertLevelToExternalActors(bExternal))
1166       Возвращает false
1169   Возвращает true
1171 Возвращает false
```

<a id="sym-1147657"></a>

## FLevelCollectionModel::GetDisplayPathsState

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1174 · function

```
bool FLevelCollectionModel::GetDisplayPathsState() const
```

AST · строки 1174–1177

```
1176 Возвращает bDisplayPaths
```

<a id="sym-1147658"></a>

## FLevelCollectionModel::SetDisplayPathsState

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1179 · function

```
void FLevelCollectionModel::SetDisplayPathsState(bool InDisplayPaths)
```

AST · строки 1179–1187

```
1181 Записывает в bDisplayPaths значение InDisplayPaths
1183 Цикл — for (auto It = AllLevelsList.CreateIterator(); It; ++It)
1185   Вызывает (*It)->UpdateDisplayName()
```

<a id="sym-1147659"></a>

## FLevelCollectionModel::GetDisplayActorsCountState

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1189 · function

```
bool FLevelCollectionModel::GetDisplayActorsCountState() const
```

AST · строки 1189–1192

```
1191 Возвращает bDisplayActorsCount
```

<a id="sym-1147660"></a>

## FLevelCollectionModel::SetDisplayActorsCountState

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1194 · function

```
void FLevelCollectionModel::SetDisplayActorsCountState(bool InDisplayActorsCount)
```

AST · строки 1194–1202

```
1196 Записывает в bDisplayActorsCount значение InDisplayActorsCount
1198 Цикл — for (auto It = AllLevelsList.CreateIterator(); It; ++It)
1200   Вызывает (*It)->UpdateDisplayName()
```

<a id="sym-1147661"></a>

## FLevelCollectionModel::BroadcastSelectionChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1204 · function

```
void FLevelCollectionModel::BroadcastSelectionChanged()
```

Передаёт управление SelectionChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1204–1207

```
1206 Вызывает SelectionChanged.Broadcast()
```

<a id="sym-1147662"></a>

## FLevelCollectionModel::BroadcastCollectionChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1209 · function

```
void FLevelCollectionModel::BroadcastCollectionChanged()
```

Передаёт управление CollectionChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1209–1212

```
1211 Вызывает CollectionChanged.Broadcast()
```

<a id="sym-1147663"></a>

## FLevelCollectionModel::BroadcastHierarchyChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1214 · function

```
void FLevelCollectionModel::BroadcastHierarchyChanged()
```

Передаёт управление HierarchyChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1214–1217

```
1216 Вызывает HierarchyChanged.Broadcast()
```

<a id="sym-1147664"></a>

## FLevelCollectionModel::BroadcastPreLevelsUnloaded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1219 · function

```
void FLevelCollectionModel::BroadcastPreLevelsUnloaded()
```

Передаёт управление PreLevelsUnloaded.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1219–1222

```
1221 Вызывает PreLevelsUnloaded.Broadcast()
```

<a id="sym-1147665"></a>

## FLevelCollectionModel::BroadcastPostLevelsUnloaded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1224 · function

```
void FLevelCollectionModel::BroadcastPostLevelsUnloaded()
```

Передаёт управление PostLevelsUnloaded.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1224–1227

```
1226 Вызывает PostLevelsUnloaded.Broadcast()
```

<a id="sym-1147666"></a>

## FLevelCollectionModel::EditableAxisLength

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1229 · function

```
double FLevelCollectionModel::EditableAxisLength()
```

AST · строки 1229–1232

```
1231 Возвращает HALF_WORLD_MAX
```

<a id="sym-1147667"></a>

## FLevelCollectionModel::EditableWorldArea

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1234 · function

```
FBox FLevelCollectionModel::EditableWorldArea()
```

AST · строки 1234–1242

```
1236 Объявляет — FVector::FReal AxisLength = EditableAxisLength();
1238 Возвращает FBox( FVector(-AxisLength, -AxisLength, -AxisLength), FVector(+AxisLength, +AxisLength, +AxisLength) )
```

<a id="sym-1147668"></a>

## FLevelCollectionModel::SCCCheckOut

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1244 · function

```
void FLevelCollectionModel::SCCCheckOut(const FLevelModelList & InList)
```

AST · строки 1244–1255

```
1246 Объявляет — TArray<FString> FilenamesToCheckOut = GetFilenamesList(InList);
1249 Вызывает ISourceControlModule::Get().GetProvider().Execute( ISourceControlOperation::Create<FUpdateStatus>(), FilenamesToCheckOut )
1254 Вызывает FEditorFileUtils::CheckoutPackages(FilenamesToCheckOut)
```

<a id="sym-1147669"></a>

## FLevelCollectionModel::SCCCheckIn

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1257 · function

```
void FLevelCollectionModel::SCCCheckIn(const FLevelModelList & InList)
```

AST · строки 1257–1285

```
1259 Объявляет — TArray<UPackage*> PackagesToCheckIn = GetPackagesList(InList);
1260 Объявляет — TArray<FString> FilenamesToCheckIn = GetFilenamesList(InList);
1263 Объявляет — const auto UserResponse = FEditorFileUtils::PromptForCheckoutAndSave(PackagesToCheckIn, true, true);
1267 Объявляет — const bool bShouldProceed = UserResponse == FEditorFileUtils::EPromptReturnCode::PR_Success || UserResponse == FEditorFileUtils::EPromptReturnCode::PR_Declined;
1269 Если (bShouldProceed)
1271   Объявляет — const bool bUseSourceControlStateCache = false;
1272   Вызывает FSourceControlWindows::PromptForCheckin(bUseSourceControlStateCache, FilenamesToCheckIn)
1274 Иначе
1278   Если (UserResponse == FEditorFileUtils::EPromptReturnCode::PR_Failure)
1280     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "SCC_Checkin_Aborted", "Check-in aborted as a result of save failure.") )
```

<a id="sym-1147670"></a>

## FLevelCollectionModel::SCCOpenForAdd

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1287 · function

```
void FLevelCollectionModel::SCCOpenForAdd(const FLevelModelList & InList)
```

AST · строки 1287–1326

```
1289 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1290 Объявляет — TArray<FString> FilenamesList = GetFilenamesList(InList);
1291 Объявляет — TArray<FString> FilenamesToAdd;
1292 Объявляет — TArray<UPackage*> PackagesToSave;
1294 Цикл — for (auto It = FilenamesList.CreateConstIterator(); It; ++It)
1296   Объявляет — const FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(*It, EStateCacheUsage::Use);
1297   Если (SourceControlState.IsValid() && !SourceControlState->IsSourceControlled())
1299     Вызывает FilenamesToAdd.Add(*It)
1302     Объявляет — FString LongPackageName = FPackageName::FilenameToLongPackageName(*It);
1303     Если (!FPackageName::DoesPackageExist(LongPackageName))
1305       Объявляет — UPackage* Package = FindPackage(NULL, *LongPackageName);
1306       Если (Package)
1308         Вызывает PackagesToSave.Add(Package)
1314 Если (FilenamesToAdd.Num() > 0)
1317   Если (PackagesToSave.Num() > 0)
1319     Объявляет — const bool bCheckDirty = false;
1320     Объявляет — const bool bPromptToSave = false;
1321     Объявляет — const auto Return = FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave);
1324   Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), FilenamesToAdd)
```

<a id="sym-1147671"></a>

## FLevelCollectionModel::SCCHistory

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1328 · function

```
void FLevelCollectionModel::SCCHistory(const FLevelModelList & InList)
```

AST · строки 1328–1341

```
1331 Объявляет — TArray<FString> PackageNames;
1332 Цикл — for (auto It = InList.CreateConstIterator(); It; ++It)
1334   Если ((*It)->HasValidPackage())
1336     Вызывает PackageNames.Add((*It)->GetLongPackageName().ToString())
1340 Вызывает FSourceControlWindows::DisplayRevisionHistory(PackageNames)
```

<a id="sym-1147672"></a>

## FLevelCollectionModel::SCCRefresh

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1343 · function

```
void FLevelCollectionModel::SCCRefresh(const FLevelModelList & InList)
```

AST · строки 1343–1349

```
1345 Если (ISourceControlModule::Get().IsEnabled())
1347   Вызывает ISourceControlModule::Get().QueueStatusUpdate(GetFilenamesList(InList))
```

<a id="sym-1147673"></a>

## FLevelCollectionModel::SCCDiffAgainstDepot

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1351 · function

```
void FLevelCollectionModel::SCCDiffAgainstDepot(const FLevelModelList & InList,UEditorEngine * InEditor)
```

AST · строки 1351–1425

```
1354 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
1356 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1359 Цикл — for (auto It = InList.CreateConstIterator(); It; ++It)
1361   Объявляет — ULevel* Level = (*It)->GetLevelObject();
1362   Если (Level == NULL)
1364     Завершает вызов без значения
1367   Объявляет — UPackage* OriginalPackage = Level->GetOutermost();
1368   Объявляет — FString PackageName = OriginalPackage->GetName();
1371   Объявляет — auto UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
1372   Вызывает UpdateStatusOperation->SetUpdateHistory(true)
1373   Вызывает SourceControlProvider.Execute(UpdateStatusOperation, OriginalPackage)
1376   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState( OriginalPackage, EStateCacheUsage::Use );
1381   Если (SourceControlState.IsValid() && SourceControlState->IsSourceControlled())
1384     Объявляет — FString RelativeFileName;
1385     Если (FPackageName::DoesPackageExist(PackageName, &RelativeFileName))
1387       Если (SourceControlState->GetHistorySize() > 0)
1389         Объявляет — auto Revision = SourceControlState->GetHistoryItem(0);
1390         Вызывает check(Revision.IsValid())
1393         Объявляет — FString AbsoluteFileName = FPaths::ConvertRelativePathToFull(RelativeFileName);
1394         Объявляет — FString TempFileName;
1395         Если (UPackage* OldPackage = DiffUtils::LoadPackageForDiff(Revision))
1398           Объявляет — FText NotMapReason;
1399           Если (InEditor->PackageIsAMapFile(*TempFileName, NotMapReason))
1402             Объявляет — UPackage* Package = OriginalPackage;
1404             Объявляет — FRevisionInfo OldRevision;
1405             Записывает в OldRevision.Changelist значение Revision->GetCheckInIdentifier()
1406             Записывает в OldRevision.Date значение Revision->GetDate()
1407             Записывает в OldRevision.Revision значение Revision->GetRevision()
1409             Объявляет — FRevisionInfo NewRevision;
1410             Записывает в NewRevision.Revision значение TEXT("")
1413             Объявляет — FString OldTextFilename = AssetToolsModule.Get().DumpAssetToTempFile(OldPackage);
1414             Объявляет — FString NewTextFilename = AssetToolsModule.Get().DumpAssetToTempFile(OriginalPackage);
1415             Объявляет — FString DiffCommand = GetDefault<UEditorLoadingSavingSettings>()->TextDiffToolPath.FilePath;
1417             Вызывает AssetToolsModule.Get().CreateDiffProcess(DiffCommand, OldTextFilename, NewTextFilename)
1418             Вызывает AssetToolsModule.Get().DiffAssets(OldPackage, OriginalPackage, OldRevision, NewRevision)
```

<a id="sym-1147674"></a>

## FLevelCollectionModel::GetPackageNamesList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1427 · function

```
TArray<FName> FLevelCollectionModel::GetPackageNamesList(const FLevelModelList & InList)
```

AST · строки 1427–1440

```
1429 Объявляет — TArray<FName> ResultList;
1431 Цикл — for (auto It = InList.CreateConstIterator(); It; ++It)
1433   Если ((*It)->HasValidPackage())
1435     Вызывает ResultList.Add((*It)->GetLongPackageName())
1439 Возвращает ResultList
```

<a id="sym-1147675"></a>

## FLevelCollectionModel::GetFilenamesList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1442 · function

```
TArray<FString> FLevelCollectionModel::GetFilenamesList(const FLevelModelList & InList)
```

AST · строки 1442–1455

```
1444 Объявляет — TArray<FString> ResultList;
1446 Цикл — for (auto It = InList.CreateConstIterator(); It; ++It)
1448   Если ((*It)->HasValidPackage())
1450     Вызывает ResultList.Add((*It)->GetPackageFileName())
1454 Возвращает ResultList
```

<a id="sym-1147676"></a>

## FLevelCollectionModel::GetPackagesList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1457 · function

```
TArray<UPackage * > FLevelCollectionModel::GetPackagesList(const FLevelModelList & InList)
```

AST · строки 1457–1471

```
1459 Объявляет — TArray<UPackage*> ResultList;
1461 Цикл — for (auto It = InList.CreateConstIterator(); It; ++It)
1463   Объявляет — ULevel* Level = (*It)->GetLevelObject();
1464   Если (Level)
1466     Вызывает ResultList.Add(Level->GetOutermost())
1470 Возвращает ResultList
```

<a id="sym-1147677"></a>

## FLevelCollectionModel::GetLevelObjectList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1473 · function

```
TArray<ULevel * > FLevelCollectionModel::GetLevelObjectList(const FLevelModelList & InList)
```

AST · строки 1473–1487

```
1475 Объявляет — TArray<ULevel*> ResultList;
1477 Цикл — for (auto It = InList.CreateConstIterator(); It; ++It)
1479   Объявляет — ULevel* Level = (*It)->GetLevelObject();
1480   Если (Level)
1482     Вызывает ResultList.Add(Level)
1486 Возвращает ResultList
```

<a id="sym-1147678"></a>

## FLevelCollectionModel::GetLoadedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1489 · function

```
FLevelModelList FLevelCollectionModel::GetLoadedLevels(const FLevelModelList & InList)
```

AST · строки 1489–1501

```
1491 Объявляет — FLevelModelList ResultList;
1492 Цикл — for (auto It = InList.CreateConstIterator(); It; ++It)
1494   Если ((*It)->IsLoaded())
1496     Вызывает ResultList.Add(*It)
1500 Возвращает ResultList
```

<a id="sym-1147679"></a>

## FLevelCollectionModel::GetLevelsHierarchy

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1503 · function

```
FLevelModelList FLevelCollectionModel::GetLevelsHierarchy(const FLevelModelList & InList)
```

AST · строки 1503–1522

```
1505 Операция — struct FHierarchyCollector : public FLevelModelVisitor { virtual void Visit(FLevelModel& Item) override { ResultList.AddUnique(Item.AsShared()); } FLevelModelList ResultList; }
1515 Объявляет — FHierarchyCollector HierarchyCollector;
1516 Цикл — for (auto It = InList.CreateConstIterator(); It; ++It)
1518   Вызывает (*It)->Accept(HierarchyCollector)
1521 Возвращает HierarchyCollector.ResultList
```

<a id="sym-1147680"></a>

## FLevelCollectionModel::GetLevelsHierarchy::FHierarchyCollector::Visit

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1507 · function

```
void FLevelCollectionModel::GetLevelsHierarchy::FHierarchyCollector::Visit(FLevelModel & Item)
```

AST · строки 1507–1510

```
1509 Вызывает ResultList.AddUnique(Item.AsShared())
```

<a id="sym-1147681"></a>

## FLevelCollectionModel::GetLevelsBoundingBox

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1524 · function

```
FBox FLevelCollectionModel::GetLevelsBoundingBox(const FLevelModelList & InList,bool bIncludeChildren)
```

AST · строки 1524–1538

```
1526 Объявляет — FBox TotalBounds(ForceInit);
1527 Цикл — for (auto It = InList.CreateConstIterator(); It; ++It)
1529   Если (bIncludeChildren)
1531     Обновляет TotalBounds операцией += с GetVisibleLevelsBoundingBox((*It)->GetChildren(), bIncludeChildren)
1534   Обновляет TotalBounds операцией += с (*It)->GetLevelBounds()
1537 Возвращает TotalBounds
```

<a id="sym-1147682"></a>

## FLevelCollectionModel::GetVisibleLevelsBoundingBox

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1540 · function

```
FBox FLevelCollectionModel::GetVisibleLevelsBoundingBox(const FLevelModelList & InList,bool bIncludeChildren)
```

AST · строки 1540–1557

```
1542 Объявляет — FBox TotalBounds(ForceInit);
1543 Цикл — for (auto It = InList.CreateConstIterator(); It; ++It)
1545   Если (bIncludeChildren)
1547     Обновляет TotalBounds операцией += с GetVisibleLevelsBoundingBox((*It)->GetChildren(), bIncludeChildren)
1550   Если ((*It)->IsVisibleInEditor())
1552     Обновляет TotalBounds операцией += с (*It)->GetLevelBounds()
1556 Возвращает TotalBounds
```

<a id="sym-1147683"></a>

## FLevelCollectionModel::GetCommandList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1559 · function

```
const TSharedRef<FUICommandList> FLevelCollectionModel::GetCommandList() const
```

AST · строки 1559–1562

```
1561 Возвращает CommandList
```

<a id="sym-1147684"></a>

## FLevelCollectionModel::LoadSettings

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1566 · function

```
void FLevelCollectionModel::LoadSettings()
```

AST · строки 1566–1577

```
1569 Объявляет — bool bDisplayPathsSetting = false;
1570 Вызывает GConfig->GetBool(*ConfigIniSection, TEXT("DisplayPaths"), bDisplayPathsSetting, GEditorPerProjectIni)
1571 Вызывает SetDisplayPathsState(bDisplayPathsSetting)
1574 Объявляет — bool bDisplayActorsCountSetting = false;
1575 Вызывает GConfig->GetBool(*ConfigIniSection, TEXT("DisplayActorsCount"), bDisplayActorsCountSetting, GEditorPerProjectIni)
1576 Вызывает SetDisplayActorsCountState(bDisplayActorsCountSetting)
```

<a id="sym-1147685"></a>

## FLevelCollectionModel::SaveSettings

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1579 · function

```
void FLevelCollectionModel::SaveSettings()
```

AST · строки 1579–1586

```
1582 Вызывает GConfig->SetBool(*ConfigIniSection, TEXT("DisplayPaths"), GetDisplayPathsState(), GEditorPerProjectIni)
1585 Вызывает GConfig->SetBool(*ConfigIniSection, TEXT("DisplayActorsCount"), GetDisplayActorsCountState(), GEditorPerProjectIni)
```

<a id="sym-1147686"></a>

## FLevelCollectionModel::RefreshBrowser_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1588 · function

```
void FLevelCollectionModel::RefreshBrowser_Executed()
```

Передаёт управление PopulateLevelsList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1588–1591

```
1590 Вызывает PopulateLevelsList()
```

<a id="sym-1147687"></a>

## FLevelCollectionModel::LoadSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1593 · function

```
void FLevelCollectionModel::LoadSelectedLevels_Executed()
```

AST · строки 1593–1596

```
1595 Вызывает LoadLevels(GetSelectedLevels())
```

<a id="sym-1147688"></a>

## FLevelCollectionModel::UnloadSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1598 · function

```
void FLevelCollectionModel::UnloadSelectedLevels_Executed()
```

AST · строки 1598–1601

```
1600 Вызывает UnloadLevels(GetSelectedLevels())
```

<a id="sym-1147689"></a>

## FLevelCollectionModel::OnSCCCheckOut

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1603 · function

```
void FLevelCollectionModel::OnSCCCheckOut()
```

AST · строки 1603–1606

```
1605 Вызывает SCCCheckOut(GetSelectedLevels())
```

<a id="sym-1147690"></a>

## FLevelCollectionModel::OnSCCCheckIn

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1608 · function

```
void FLevelCollectionModel::OnSCCCheckIn()
```

AST · строки 1608–1611

```
1610 Вызывает SCCCheckIn(GetSelectedLevels())
```

<a id="sym-1147691"></a>

## FLevelCollectionModel::OnSCCOpenForAdd

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1613 · function

```
void FLevelCollectionModel::OnSCCOpenForAdd()
```

AST · строки 1613–1616

```
1615 Вызывает SCCOpenForAdd(GetSelectedLevels())
```

<a id="sym-1147692"></a>

## FLevelCollectionModel::OnSCCHistory

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1618 · function

```
void FLevelCollectionModel::OnSCCHistory()
```

AST · строки 1618–1621

```
1620 Вызывает SCCHistory(GetSelectedLevels())
```

<a id="sym-1147693"></a>

## FLevelCollectionModel::OnSCCRefresh

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1623 · function

```
void FLevelCollectionModel::OnSCCRefresh()
```

AST · строки 1623–1626

```
1625 Вызывает SCCRefresh(GetSelectedLevels())
```

<a id="sym-1147694"></a>

## FLevelCollectionModel::OnSCCDiffAgainstDepot

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1628 · function

```
void FLevelCollectionModel::OnSCCDiffAgainstDepot()
```

AST · строки 1628–1631

```
1630 Вызывает SCCDiffAgainstDepot(GetSelectedLevels(), GEditor)
```

<a id="sym-1147695"></a>

## FLevelCollectionModel::OnSCCConnect

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1633 · function

```
void FLevelCollectionModel::OnSCCConnect() const
```

AST · строки 1633–1636

```
1635 Вызывает ISourceControlModule::Get().ShowLoginDialog(FSourceControlLoginClosed(), ELoginWindowMode::Modeless)
```

<a id="sym-1147696"></a>

## FLevelCollectionModel::SaveSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1638 · function

```
void FLevelCollectionModel::SaveSelectedLevels_Executed()
```

AST · строки 1638–1641

```
1640 Вызывает SaveLevels(GetSelectedLevels())
```

<a id="sym-1147697"></a>

## FLevelCollectionModel::SaveSelectedLevelAs_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1643 · function

```
void FLevelCollectionModel::SaveSelectedLevelAs_Executed()
```

AST · строки 1643–1653

```
1645 Если (SelectedLevelsList.Num() > 0)
1647   Объявляет — ULevel* Level = SelectedLevelsList[0]->GetLevelObject();
1648   Если (Level)
1650     Вызывает FEditorFileUtils::SaveLevelAs(Level)
```

<a id="sym-1147698"></a>

## FLevelCollectionModel::MigrateSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1655 · function

```
void FLevelCollectionModel::MigrateSelectedLevels_Executed()
```

AST · строки 1655–1661

```
1658 Объявляет — TArray<FName> PackageNames = GetPackageNamesList(GetSelectedLevels());
1659 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
1660 Вызывает AssetToolsModule.Get().MigratePackages(PackageNames)
```

<a id="sym-1147699"></a>

## FLevelCollectionModel::SelectAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1663 · function

```
void FLevelCollectionModel::SelectAllLevels_Executed()
```

Передаёт управление SetSelectedLevels с аргументами FilteredLevelsList. Сам вызов записан как отдельная инструкция.

AST · строки 1663–1666

```
1665 Вызывает SetSelectedLevels(FilteredLevelsList)
```

<a id="sym-1147700"></a>

## FLevelCollectionModel::DeselectAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1668 · function

```
void FLevelCollectionModel::DeselectAllLevels_Executed()
```

AST · строки 1668–1672

```
1670 Объявляет — FLevelModelList NoLevels;
1671 Вызывает SetSelectedLevels(NoLevels)
```

<a id="sym-1147701"></a>

## FLevelCollectionModel::InvertSelection_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1674 · function

```
void FLevelCollectionModel::InvertSelection_Executed()
```

AST · строки 1674–1687

```
1676 Объявляет — FLevelModelList InvertedLevels;
1678 Цикл — for (auto It = FilteredLevelsList.CreateIterator(); It; ++It)
1680   Если (!SelectedLevelsList.Contains(*It))
1682     Вызывает InvertedLevels.Add(*It)
1686 Вызывает SetSelectedLevels(InvertedLevels)
```

<a id="sym-1147702"></a>

## FLevelCollectionModel::ShowInEditorSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1689 · function

```
void FLevelCollectionModel::ShowInEditorSelectedLevels_Executed()
```

AST · строки 1689–1692

```
1691 Вызывает ShowLevelsInEditor(GetSelectedLevels())
```

<a id="sym-1147703"></a>

## FLevelCollectionModel::HideInEditorSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1694 · function

```
void FLevelCollectionModel::HideInEditorSelectedLevels_Executed()
```

AST · строки 1694–1697

```
1696 Вызывает HideLevelsInEditor(GetSelectedLevels())
```

<a id="sym-1147704"></a>

## FLevelCollectionModel::ShowInEditorOnlySelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1699 · function

```
void FLevelCollectionModel::ShowInEditorOnlySelectedLevels_Executed()
```

AST · строки 1699–1708

```
1702 Объявляет — FLevelModelList SelectedLevelsCopy = GetSelectedLevels();
1704 Вызывает InvertSelection_Executed()
1705 Вызывает HideInEditorSelectedLevels_Executed()
1706 Вызывает SetSelectedLevels(SelectedLevelsCopy)
1707 Вызывает ShowInEditorSelectedLevels_Executed()
```

<a id="sym-1147705"></a>

## FLevelCollectionModel::ShowInEditorAllButSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1710 · function

```
void FLevelCollectionModel::ShowInEditorAllButSelectedLevels_Executed()
```

AST · строки 1710–1719

```
1713 Объявляет — FLevelModelList SelectedLevelsCopy = GetSelectedLevels();
1715 Вызывает InvertSelection_Executed()
1716 Вызывает ShowInEditorSelectedLevels_Executed()
1717 Вызывает SetSelectedLevels(SelectedLevelsCopy)
1718 Вызывает HideInEditorSelectedLevels_Executed()
```

<a id="sym-1147706"></a>

## FLevelCollectionModel::ShowInEditorAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1722 · function

```
void FLevelCollectionModel::ShowInEditorAllLevels_Executed()
```

AST · строки 1722–1725

```
1724 Вызывает ShowLevelsInEditor(GetFilteredLevels())
```

<a id="sym-1147707"></a>

## FLevelCollectionModel::HideInEditorAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1727 · function

```
void FLevelCollectionModel::HideInEditorAllLevels_Executed()
```

AST · строки 1727–1730

```
1729 Вызывает HideLevelsInEditor(GetFilteredLevels())
```

<a id="sym-1147708"></a>

## FLevelCollectionModel::ShowInGameSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1732 · function

```
void FLevelCollectionModel::ShowInGameSelectedLevels_Executed()
```

AST · строки 1732–1735

```
1734 Вызывает ShowLevelsInGame(GetSelectedLevels())
```

<a id="sym-1147709"></a>

## FLevelCollectionModel::HideInGameSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1737 · function

```
void FLevelCollectionModel::HideInGameSelectedLevels_Executed()
```

AST · строки 1737–1740

```
1739 Вызывает HideLevelsInGame(GetSelectedLevels())
```

<a id="sym-1147710"></a>

## FLevelCollectionModel::ShowInGameOnlySelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1742 · function

```
void FLevelCollectionModel::ShowInGameOnlySelectedLevels_Executed()
```

AST · строки 1742–1751

```
1745 Объявляет — FLevelModelList SelectedLevelsCopy = GetSelectedLevels();
1747 Вызывает InvertSelection_Executed()
1748 Вызывает HideInGameSelectedLevels_Executed()
1749 Вызывает SetSelectedLevels(SelectedLevelsCopy)
1750 Вызывает ShowInGameSelectedLevels_Executed()
```

<a id="sym-1147711"></a>

## FLevelCollectionModel::ShowInGameAllButSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1753 · function

```
void FLevelCollectionModel::ShowInGameAllButSelectedLevels_Executed()
```

AST · строки 1753–1762

```
1756 Объявляет — FLevelModelList SelectedLevelsCopy = GetSelectedLevels();
1758 Вызывает InvertSelection_Executed()
1759 Вызывает ShowInGameSelectedLevels_Executed()
1760 Вызывает SetSelectedLevels(SelectedLevelsCopy)
1761 Вызывает HideInGameSelectedLevels_Executed()
```

<a id="sym-1147712"></a>

## FLevelCollectionModel::ShowInGameAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1764 · function

```
void FLevelCollectionModel::ShowInGameAllLevels_Executed()
```

AST · строки 1764–1767

```
1766 Вызывает ShowLevelsInGame(GetFilteredLevels())
```

<a id="sym-1147713"></a>

## FLevelCollectionModel::HideInGameAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1769 · function

```
void FLevelCollectionModel::HideInGameAllLevels_Executed()
```

AST · строки 1769–1772

```
1771 Вызывает HideLevelsInGame(GetFilteredLevels())
```

<a id="sym-1147714"></a>

## FLevelCollectionModel::LockSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1774 · function

```
void FLevelCollectionModel::LockSelectedLevels_Executed()
```

AST · строки 1774–1777

```
1776 Вызывает LockLevels(GetSelectedLevels())
```

<a id="sym-1147715"></a>

## FLevelCollectionModel::UnlockSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1779 · function

```
void FLevelCollectionModel::UnlockSelectedLevels_Executed()
```

AST · строки 1779–1782

```
1781 Вызывает UnlockLevels(GetSelectedLevels())
```

<a id="sym-1147716"></a>

## FLevelCollectionModel::LockOnlySelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1784 · function

```
void FLevelCollectionModel::LockOnlySelectedLevels_Executed()
```

AST · строки 1784–1793

```
1787 Объявляет — FLevelModelList SelectedLevelsCopy = GetSelectedLevels();
1789 Вызывает InvertSelection_Executed()
1790 Вызывает UnlockSelectedLevels_Executed()
1791 Вызывает SetSelectedLevels(SelectedLevelsCopy)
1792 Вызывает LockSelectedLevels_Executed()
```

<a id="sym-1147717"></a>

## FLevelCollectionModel::LockAllButSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1795 · function

```
void FLevelCollectionModel::LockAllButSelectedLevels_Executed()
```

AST · строки 1795–1804

```
1798 Объявляет — FLevelModelList SelectedLevelsCopy = GetSelectedLevels();
1800 Вызывает InvertSelection_Executed()
1801 Вызывает LockSelectedLevels_Executed()
1802 Вызывает SetSelectedLevels(SelectedLevelsCopy)
1803 Вызывает UnlockSelectedLevels_Executed()
```

<a id="sym-1147718"></a>

## FLevelCollectionModel::LockAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1806 · function

```
void FLevelCollectionModel::LockAllLevels_Executed()
```

AST · строки 1806–1813

```
1808 Если (!IsReadOnly())
1810   Объявляет — const FScopedTransaction Transaction(LOCTEXT("LockAllLevels", "Lock All Levels"));
1811   Вызывает LockLevels(GetFilteredLevels())
```

<a id="sym-1147719"></a>

## FLevelCollectionModel::UnlockAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1815 · function

```
void FLevelCollectionModel::UnlockAllLevels_Executed()
```

AST · строки 1815–1822

```
1817 Если (!IsReadOnly())
1819   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnlockAllLevels", "Unlock All Levels"));
1820   Вызывает UnlockLevels(GetFilteredLevels())
```

<a id="sym-1147720"></a>

## FLevelCollectionModel::ToggleReadOnlyLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1824 · function

```
void FLevelCollectionModel::ToggleReadOnlyLevels_Executed()
```

AST · строки 1824–1836

```
1827 Если (!GEditor->bLockReadOnlyLevels)
1829   Вызывает DeselectActorsInAllReadOnlyLevel(GetAllLevels())
1830   Вызывает DeselectSurfaceInAllReadOnlyLevel(GetAllLevels())
1832   Вызывает GEditor->NoteSelectionChange()
1835 Записывает в GEditor->bLockReadOnlyLevels значение !GEditor->bLockReadOnlyLevels
```

<a id="sym-1147721"></a>

## FLevelCollectionModel::MakeLevelCurrent_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1838 · function

```
void FLevelCollectionModel::MakeLevelCurrent_Executed()
```

AST · строки 1838–1842

```
1840 Вызывает check( SelectedLevelsList.Num() == 1 )
1841 Вызывает SelectedLevelsList[0]->MakeLevelCurrent()
```

<a id="sym-1147722"></a>

## FLevelCollectionModel::FindInContentBrowser_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1844 · function

```
void FLevelCollectionModel::FindInContentBrowser_Executed()
```

AST · строки 1844–1862

```
1846 Объявляет — TArray<UObject*> Objects;
1847 Цикл — for (auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
1849   Объявляет — ULevel* Level = (*It)->GetLevelObject();
1850   Если (Level)
1852     Объявляет — UObject* LevelOuter = Level->GetOuter();
1853     Если (LevelOuter)
1856       Вызывает Objects.AddUnique(LevelOuter)
1861 Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-1147723"></a>

## FLevelCollectionModel::IsValidFindInContentBrowser

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1864 · function

```
bool FLevelCollectionModel::IsValidFindInContentBrowser()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1864–1867

```
1866 Возвращает true
```

<a id="sym-1147724"></a>

## FLevelCollectionModel::MoveActorsToSelected_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1869 · function

```
void FLevelCollectionModel::MoveActorsToSelected_Executed()
```

AST · строки 1869–1890

```
1871 Вызывает MakeLevelCurrent_Executed()
1873 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoveSelectedActorsToSelectedLevel", "Move Selected Actors to Level"));
1876 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
1877 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
1879   Объявляет — AInstancedFoliageActor* Actor = Cast<AInstancedFoliageActor>(*Iter);
1881   Если (Actor != nullptr)
1883     Вызывает FFoliageEditUtility::MoveActorFoliageInstancesToLevel(GetWorld()->GetCurrentLevel(), Actor)
1887 Вызывает UEditorLevelUtils::MoveSelectedActorsToLevel(GetWorld()->GetCurrentLevel())
1889 Вызывает RequestUpdateAllLevels()
```

<a id="sym-1147725"></a>

## FLevelCollectionModel::MoveFoliageToSelected_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1892 · function

```
void FLevelCollectionModel::MoveFoliageToSelected_Executed()
```

AST · строки 1892–1905

```
1894 Если (GetSelectedLevels().Num() == 1)
1896   Объявляет — ULevel* TargetLevel = GetSelectedLevels()[0]->GetLevelObject();
1899   Если (GLevelEditorModeTools().IsModeActive(FBuiltinEditorModes::EM_Foliage))
1901     Объявляет — IFoliageEditModule& FoliageModule = FModuleManager::GetModuleChecked<IFoliageEditModule>("FoliageEdit");
1902     Вызывает FoliageModule.MoveSelectedFoliageToLevel(TargetLevel)
```

<a id="sym-1147726"></a>

## FLevelCollectionModel::SelectActors_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1907 · function

```
void FLevelCollectionModel::SelectActors_Executed()
```

AST · строки 1907–1918

```
1910 Объявляет — const FScopedTransaction Transaction( LOCTEXT("SelectActors", "Select Actors in Level") );
1911 Вызывает GEditor->GetSelectedActors()->Modify()
1912 Вызывает GEditor->SelectNone( false, true )
1914 Цикл — for(auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
1916   Вызывает (*It)->SelectActors(/*bSelect*/ true, /*bNotify*/ true, /*bSelectEvenIfHidden*/ true)
```

<a id="sym-1147727"></a>

## FLevelCollectionModel::DeselectActors_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1920 · function

```
void FLevelCollectionModel::DeselectActors_Executed()
```

AST · строки 1920–1928

```
1922 Объявляет — const FScopedTransaction Transaction( LOCTEXT("DeselectActors", "Deselect Actors in Level") );
1924 Цикл — for(auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
1926   Вызывает (*It)->SelectActors(/*bSelect*/ false, /*bNotify*/ true, /*bSelectEvenIfHidden*/ true)
```

<a id="sym-1147728"></a>

## FLevelCollectionModel::ConvertLevelToExternalActors_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1930 · function

```
void FLevelCollectionModel::ConvertLevelToExternalActors_Executed(bool bExternal)
```

AST · строки 1930–1937

```
1932 Объявляет — FScopedTransaction Transaction(LOCTEXT("WorldUseExternalActors", "Change World Use External Actors"));
1933 Перебор — for (const TSharedPtr<FLevelModel>& LevelModel : SelectedLevelsList)
1935   Вызывает LevelModel->ConvertLevelToExternalActors(bExternal)
```

<a id="sym-1147729"></a>

## FLevelCollectionModel::ExpandSelectedItems_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1939 · function

```
void FLevelCollectionModel::ExpandSelectedItems_Executed()
```

AST · строки 1939–1952

```
1941 Объявляет — struct FExpandLevelVisitor : public FLevelModelVisitor { virtual void Visit(FLevelModel& Item) override { Item.SetLevelExpansionFlag(true); } } Expander;
1946 Перебор — for (TSharedPtr<FLevelModel> LevelModel: SelectedLevelsList)
1948   Вызывает LevelModel->Accept(Expander)
1951 Вызывает BroadcastHierarchyChanged()
```

<a id="sym-1147730"></a>

## FLevelCollectionModel::ExpandSelectedItems_Executed::FExpandLevelVisitor::Visit

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1943 · function

```
void FLevelCollectionModel::ExpandSelectedItems_Executed::FExpandLevelVisitor::Visit(FLevelModel & Item)
```

Передаёт управление Item.SetLevelExpansionFlag с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 1943–1943

```
1943 Вызывает Item.SetLevelExpansionFlag(true)
```

<a id="sym-1147731"></a>

## FLevelCollectionModel::FillLockSubMenu

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1955 · function

```
void FLevelCollectionModel::FillLockSubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 1955–1974

```
1957 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
1959 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_LockSelectedLevels )
1960 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_UnlockSelectedLevels )
1961 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_LockOnlySelectedLevels )
1962 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_LockAllButSelectedLevels )
1963 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_LockAllLevels )
1964 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_UnlockAllLevels )
1966 Если (GEditor->bLockReadOnlyLevels)
1968   Вызывает InMenuBuilder.AddMenuEntry( Commands.World_UnlockReadOnlyLevels )
1970 Иначе
1972   Вызывает InMenuBuilder.AddMenuEntry( Commands.World_LockReadOnlyLevels )
```

<a id="sym-1147732"></a>

## FLevelCollectionModel::FillEditorVisibilitySubMenu

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1976 · function

```
void FLevelCollectionModel::FillEditorVisibilitySubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 1976–1986

```
1978 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
1980 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_ShowInEditorSelectedLevels )
1981 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_HideInEditorSelectedLevels )
1982 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_ShowInEditorOnlySelectedLevels )
1983 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_ShowInEditorAllButSelectedLevels )
1984 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_ShowInEditorAllLevels )
1985 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_HideInEditorAllLevels )
```

<a id="sym-1147733"></a>

## FLevelCollectionModel::FillGameVisibilitySubMenu

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 1988 · function

```
void FLevelCollectionModel::FillGameVisibilitySubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 1988–1998

```
1990 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
1992 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_ShowInGameSelectedLevels )
1993 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_HideInGameSelectedLevels )
1994 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_ShowInGameOnlySelectedLevels )
1995 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_ShowInGameAllButSelectedLevels )
1996 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_ShowInGameAllLevels )
1997 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_HideInGameAllLevels )
```

<a id="sym-1147734"></a>

## FLevelCollectionModel::FillSourceControlSubMenu

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2000 · function

```
void FLevelCollectionModel::FillSourceControlSubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 2000–2029

```
2002 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
2004 Если (CanExecuteSCC())
2006   Если (CanExecuteSCCCheckOut())
2008     Вызывает InMenuBuilder.AddMenuEntry( Commands.SCCCheckOut )
2011   Если (CanExecuteSCCOpenForAdd())
2013     Вызывает InMenuBuilder.AddMenuEntry( Commands.SCCOpenForAdd )
2016   Если (CanExecuteSCCCheckIn())
2018     Вызывает InMenuBuilder.AddMenuEntry( Commands.SCCCheckIn )
2021   Вызывает InMenuBuilder.AddMenuEntry( Commands.SCCRefresh )
2022   Вызывает InMenuBuilder.AddMenuEntry( Commands.SCCHistory )
2023   Вызывает InMenuBuilder.AddMenuEntry( Commands.SCCDiffAgainstDepot )
2025 Иначе
2027   Вызывает InMenuBuilder.AddMenuEntry( Commands.SCCConnect )
```

<a id="sym-1147735"></a>

## FLevelCollectionModel::DeselectActorsInAllReadOnlyLevel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2031 · function

```
void FLevelCollectionModel::DeselectActorsInAllReadOnlyLevel(const FLevelModelList & InLevelList)
```

AST · строки 2031–2042

```
2033 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeselectActorsInReadOnlyLevel", "Deselect Actors in all read only Level"));
2035 Цикл — for (auto It = InLevelList.CreateConstIterator(); It; ++It)
2037   Если ((*It)->IsFileReadOnly())
2039     Вызывает (*It)->SelectActors(/*bSelect*/ false, /*bNotify*/ true, /*bSelectEvenIfHidden*/ true)
```

<a id="sym-1147736"></a>

## FLevelCollectionModel::DeselectSurfaceInAllReadOnlyLevel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2044 · function

```
void FLevelCollectionModel::DeselectSurfaceInAllReadOnlyLevel(const FLevelModelList & InLevelList)
```

AST · строки 2044–2055

```
2046 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeselectSurfacesInReadOnlyLevel", "Deselect Surfaces in all read only Level"));
2048 Цикл — for (auto It = InLevelList.CreateConstIterator(); It; ++It)
2050   Если ((*It)->IsFileReadOnly())
2052     Вызывает (*It)->DeselectAllSurfaces()
```

<a id="sym-1147737"></a>

## FLevelCollectionModel::OnLevelsCollectionChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2058 · function

```
void FLevelCollectionModel::OnLevelsCollectionChanged()
```

AST · строки 2058–2064

```
2060 Вызывает UpdateAllLevels()
2061 Вызывает PopulateFilteredLevelsList()
2063 Вызывает BroadcastCollectionChanged()
```

<a id="sym-1147738"></a>

## FLevelCollectionModel::OnLevelsSelectionChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2066 · function

```
void FLevelCollectionModel::OnLevelsSelectionChanged()
```

AST · строки 2066–2097

```
2068 Если (bUpdatingLevelsSelection)
2070   Завершает вызов без значения
2073 Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingLevelsSelection, true);
2076 Вызывает CurrentWorld->SetSelectedLevels( GetLevelObjectList(SelectedLevelsList) )
2081 Вызывает ISourceControlModule::Get().QueueStatusUpdate( GetFilenamesList(SelectedLevelsList) )
2086 Цикл — for (auto It = SelectedLevelsList.CreateIterator(); It; ++It)
2088   Объявляет — TSharedPtr<FLevelModel> ParentLevelModel = (*It)->GetParent();
2089   Цикл с условием — while (ParentLevelModel.IsValid())
2091     Вызывает ParentLevelModel->SetLevelExpansionFlag(true)
2092     Записывает в ParentLevelModel значение ParentLevelModel->GetParent()
2096 Вызывает BroadcastSelectionChanged()
```

<a id="sym-1147739"></a>

## FLevelCollectionModel::OnLevelsSelectionChangedOutside

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2099 · function

```
void FLevelCollectionModel::OnLevelsSelectionChangedOutside()
```

AST · строки 2099–2105

```
2101 Если (!bUpdatingLevelsSelection)
2103   Вызывает SetSelectedLevelsFromWorld()
```

<a id="sym-1147740"></a>

## FLevelCollectionModel::OnLevelsHierarchyChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2107 · function

```
void FLevelCollectionModel::OnLevelsHierarchyChanged()
```

Передаёт управление BroadcastHierarchyChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2107–2110

```
2109 Вызывает BroadcastHierarchyChanged()
```

<a id="sym-1147741"></a>

## FLevelCollectionModel::OnLevelAddedToWorld

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2112 · function

```
void FLevelCollectionModel::OnLevelAddedToWorld(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 2112–2122

```
2114 Если (InWorld == GetWorld())
2116   Объявляет — TSharedPtr<FLevelModel> LevelModel = FindLevelModel(InLevel->GetOutermost()->GetFName());
2117   Если (LevelModel.IsValid())
2119     Вызывает LevelModel->OnLevelAddedToWorld(InLevel)
```

<a id="sym-1147742"></a>

## FLevelCollectionModel::OnLevelRemovedFromWorld

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2124 · function

```
void FLevelCollectionModel::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 2124–2134

```
2126 Если (InWorld == GetWorld())
2128   Объявляет — TSharedPtr<FLevelModel> LevelModel = FindLevelModel(InLevel->GetOutermost()->GetFName());
2129   Если (LevelModel.IsValid())
2131     Вызывает LevelModel->OnLevelRemovedFromWorld()
```

<a id="sym-1147743"></a>

## FLevelCollectionModel::OnRedrawAllViewports

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2136 · function

```
void FLevelCollectionModel::OnRedrawAllViewports()
```

AST · строки 2136–2146

```
2138 Если (GShaderCompilingManager && GShaderCompilingManager->IsCompiling())
2142   Завершает вызов без значения
2145 Вызывает RequestRedrawAllLevels()
```

<a id="sym-1147744"></a>

## FLevelCollectionModel::OnLevelActorAdded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2148 · function

```
void FLevelCollectionModel::OnLevelActorAdded(AActor * InActor)
```

AST · строки 2148–2155

```
2150 Если (InActor && InActor->GetWorld() == CurrentWorld.Get())
2153   Записывает в bRequestedUpdateActorsCount значение true
```

<a id="sym-1147745"></a>

## FLevelCollectionModel::OnLevelActorDeleted

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2157 · function

```
void FLevelCollectionModel::OnLevelActorDeleted(AActor * InActor)
```

Выполняет присваивание bRequestedUpdateActorsCount из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2157–2160

```
2159 Записывает в bRequestedUpdateActorsCount значение true
```

<a id="sym-1147746"></a>

## FLevelCollectionModel::OnFilterChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2162 · function

```
void FLevelCollectionModel::OnFilterChanged()
```

AST · строки 2162–2166

```
2164 Вызывает PopulateFilteredLevelsList()
2165 Вызывает BroadcastCollectionChanged()
```

<a id="sym-1147747"></a>

## FLevelCollectionModel::CacheCanExecuteSourceControlVars

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2168 · function

```
void FLevelCollectionModel::CacheCanExecuteSourceControlVars() const
```

AST · строки 2168–2214

```
2170 Записывает в bCanExecuteSCCCheckOut значение false
2171 Записывает в bCanExecuteSCCOpenForAdd значение false
2172 Записывает в bCanExecuteSCCCheckIn значение false
2173 Записывает в bCanExecuteSCC значение false
2175 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
2176 Цикл — for (auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
2178   Если (ISourceControlModule::Get().IsEnabled() && SourceControlProvider.IsAvailable())
2180     Записывает в bCanExecuteSCC значение true
2182     Объявляет — ULevel* Level = (*It)->GetLevelObject();
2183     Если (Level)
2186       Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(Level->GetOutermost(), EStateCacheUsage::Use);
2188       Если (SourceControlState.IsValid())
2190         Если (SourceControlState->CanCheckout())
2192           Записывает в bCanExecuteSCCCheckOut значение true
2194         Иначе
2194           Если (!SourceControlState->IsSourceControlled())
2196             Записывает в bCanExecuteSCCOpenForAdd значение true
2198           Иначе
2198             Если (SourceControlState->IsCheckedOut() || SourceControlState->IsAdded())
2200               Записывает в bCanExecuteSCCCheckIn значение true
2206   Если (bCanExecuteSCCCheckOut && bCanExecuteSCCOpenForAdd && bCanExecuteSCCCheckIn)
2211     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1147748"></a>

## FLevelCollectionModel::IsValidMoveActorsToLevel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2216 · function

```
bool FLevelCollectionModel::IsValidMoveActorsToLevel() const
```

AST · строки 2216–2250

```
2218 Объявляет — static bool bCachedIsValidActorMoveResult = false;
2219 Если (bSelectionHasChanged)
2221   Записывает в bSelectionHasChanged значение false
2222   Записывает в bCachedIsValidActorMoveResult значение false
2225   Если ( SelectedLevelsList.Num() == 1 )
2227     Объявляет — ULevel* Level = SelectedLevelsList[0]->GetLevelObject();
2228     Если (Level)
2231       Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
2232       Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
2234         Объявляет — AActor* Actor = CastChecked<AActor>(*Iter);
2235         Если (Actor != nullptr)
2237           Если (Actor->GetLevel() != Level)
2239             Записывает в bCachedIsValidActorMoveResult значение true
2240             Выходит из ближайшего цикла или switch — break;
2249 Возвращает bCachedIsValidActorMoveResult && AreAllSelectedLevelsEditableAndVisible()
```

<a id="sym-1147749"></a>

## FLevelCollectionModel::IsValidMoveFoliageToLevel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2252 · function

```
bool FLevelCollectionModel::IsValidMoveFoliageToLevel() const
```

AST · строки 2252–2265

```
2254 Если (IsOneLevelSelected() && AreAllSelectedLevelsEditableAndVisible() && GLevelEditorModeTools().IsModeActive(FBuiltinEditorModes::EM_Foliage))
2258   Объявляет — IFoliageEditModule& FoliageModule = FModuleManager::GetModuleChecked<IFoliageEditModule>("FoliageEdit");
2259   Объявляет — ULevel* TargetLevel = GetSelectedLevels()[0]->GetLevelObject();
2261   Возвращает FoliageModule.CanMoveSelectedFoliageToLevel(TargetLevel)
2264 Возвращает false
```

<a id="sym-1147750"></a>

## FLevelCollectionModel::OnActorSelectionChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2267 · function

```
void FLevelCollectionModel::OnActorSelectionChanged(UObject * obj)
```

Передаёт управление OnActorOrLevelSelectionChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2267–2270

```
2269 Вызывает OnActorOrLevelSelectionChanged()
```

<a id="sym-1147751"></a>

## FLevelCollectionModel::OnActorOrLevelSelectionChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.cpp, строка 2272 · function

```
void FLevelCollectionModel::OnActorOrLevelSelectionChanged()
```

Выполняет присваивание bSelectionHasChanged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2272–2275

```
2274 Записывает в bSelectionHasChanged значение true
```

<a id="sym-1147752"></a>

## ENUM_CLASS_FLAGS

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 31 · prototype

```
ENUM_CLASS_FLAGS(EBuildHierarchyMenuFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1147753"></a>

## FLevelCollectionModel::DECLARE_EVENT_OneParam

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 40 · prototype

```
FLevelCollectionModel::DECLARE_EVENT_OneParam(FLevelCollectionModel,FOnNewItemAdded,TSharedPtr<FLevelModel>)
```

Явное объявление · строки 40–40

```
Объявляет событие. Аргументы объявления — (FLevelCollectionModel,FOnNewItemAdded,TSharedPtr<FLevelModel>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1147754"></a>

## FLevelCollectionModel::DECLARE_EVENT

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 41 · prototype

```
FLevelCollectionModel::DECLARE_EVENT(FLevelCollectionModel,FSimpleEvent)
```

Явное объявление · строки 41–41

```
Объявляет событие. Аргументы объявления — (FLevelCollectionModel,FSimpleEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1147755"></a>

## FLevelCollectionModel::FLevelCollectionModel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 43 · prototype

```
UE_API FLevelCollectionModel::FLevelCollectionModel()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147576)

<a id="sym-1147756"></a>

## FLevelCollectionModel::~FLevelCollectionModel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 44 · prototype

```
UE_API FLevelCollectionModel::~FLevelCollectionModel()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147577)

<a id="sym-1147757"></a>

## FLevelCollectionModel::Tick

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 47 · prototype

```
UE_API void FLevelCollectionModel::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147582)

Комментарий исходника

```
FTickableEditorObject interface
```

<a id="sym-1147758"></a>

## FLevelCollectionModel::GetTickableTickType

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 48 · function

```
ETickableTickType FLevelCollectionModel::GetTickableTickType() const
```

AST · строки 48–48

```
48 Возвращает ETickableTickType::Always
```

<a id="sym-1147759"></a>

## FLevelCollectionModel::GetStatId

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 49 · prototype

```
UE_API TStatId FLevelCollectionModel::GetStatId() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147583)

<a id="sym-1147760"></a>

## FLevelCollectionModel::IsReadOnly

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 53 · prototype

```
UE_API bool FLevelCollectionModel::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147584)

Комментарий исходника

```
@return	Whether level collection is read only now
```

<a id="sym-1147761"></a>

## FLevelCollectionModel::IsSimulating

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 56 · prototype

```
UE_API bool FLevelCollectionModel::IsSimulating() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147585)

Комментарий исходника

```
@return	Whether level collection is in PIE/SIE mode
```

<a id="sym-1147762"></a>

## FLevelCollectionModel::GetSimulationWorld

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 59 · prototype

```
UE_API UWorld * FLevelCollectionModel::GetSimulationWorld() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147586)

Комментарий исходника

```
@return	Current simulation world
```

<a id="sym-1147763"></a>

## FLevelCollectionModel::GetWorld

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 62 · function

```
UWorld * FLevelCollectionModel::GetWorld(bool bEvenIfPendingKill=false) const
```

Возвращает результат CurrentWorld.Get с аргументами bEvenIfPendingKill. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает CurrentWorld.Get(bEvenIfPendingKill)
```

<a id="sym-1147764"></a>

## FLevelCollectionModel::IsOriginRebasingEnabled

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 65 · prototype

```
UE_API bool FLevelCollectionModel::IsOriginRebasingEnabled() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147587)

Комментарий исходника

```
@return	Whether current world has world origin rebasing enabled
```

<a id="sym-1147765"></a>

## FLevelCollectionModel::GetWorldSize

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 68 · function

```
FIntPoint FLevelCollectionModel::GetWorldSize() const
```

AST · строки 68–68

```
68 Возвращает WorldSize
```

<a id="sym-1147766"></a>

## FLevelCollectionModel::GetRootLevelList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 71 · prototype

```
UE_API FLevelModelList & FLevelCollectionModel::GetRootLevelList()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147588)

Комментарий исходника

```
@return	Root list of levels in hierarchy
```

<a id="sym-1147767"></a>

## FLevelCollectionModel::GetAllLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 74 · prototype

```
UE_API const FLevelModelList & FLevelCollectionModel::GetAllLevels() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147589)

Комментарий исходника

```
@return	All level list managed by this level collection
```

<a id="sym-1147768"></a>

## FLevelCollectionModel::GetFilteredLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 77 · prototype

```
UE_API const FLevelModelList & FLevelCollectionModel::GetFilteredLevels() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147590)

Комментарий исходника

```
@return	List of filtered levels
```

<a id="sym-1147769"></a>

## FLevelCollectionModel::GetSelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 80 · prototype

```
UE_API const FLevelModelList & FLevelCollectionModel::GetSelectedLevels() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147591)

Комментарий исходника

```
@return	Currently selected level list
```

<a id="sym-1147770"></a>

## FLevelCollectionModel::AddFilter

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 83 · prototype

```
UE_API void FLevelCollectionModel::AddFilter(const TSharedRef<LevelFilter> & InFilter)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147592)

Комментарий исходника

```
Adds a filter which restricts the Levels shown in UI
```

<a id="sym-1147771"></a>

## FLevelCollectionModel::RemoveFilter

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 86 · prototype

```
UE_API void FLevelCollectionModel::RemoveFilter(const TSharedRef<LevelFilter> & InFilter)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147593)

Комментарий исходника

```
Removes a filter which restricted the Levels shown in UI
```

<a id="sym-1147772"></a>

## FLevelCollectionModel::IsFilterActive

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 89 · prototype

```
UE_API bool FLevelCollectionModel::IsFilterActive() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147594)

Комментарий исходника

```
@return	Whether level filtering is active now
```

<a id="sym-1147773"></a>

## FLevelCollectionModel::IterateHierarchy

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 92 · prototype

```
UE_API void FLevelCollectionModel::IterateHierarchy(FLevelModelVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147599)

Комментарий исходника

```
Iterates through level hierarchy with given Visitor
```

<a id="sym-1147774"></a>

## FLevelCollectionModel::SetSelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 95 · prototype

```
UE_API void FLevelCollectionModel::SetSelectedLevels(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147595)

Комментарий исходника

```
Sets selected level list
```

<a id="sym-1147775"></a>

## FLevelCollectionModel::SetSelectedLevelsFromWorld

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 98 · prototype

```
UE_API void FLevelCollectionModel::SetSelectedLevelsFromWorld()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147596)

Комментарий исходника

```
Sets selection to a levels that is currently marked as selected in UWorld
```

<a id="sym-1147776"></a>

## FLevelCollectionModel::FindLevelModel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 101 · prototype

```
UE_API TSharedPtr<FLevelModel> FLevelCollectionModel::FindLevelModel(ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147597)

Комментарий исходника

```
@return	Found level model which represents specified level object
```

<a id="sym-1147777"></a>

## FLevelCollectionModel::FindLevelModel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 104 · prototype

```
UE_API TSharedPtr<FLevelModel> FLevelCollectionModel::FindLevelModel(const FName & PackageName) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147598)

Комментарий исходника

```
@return	Found level model with specified level package name
```

<a id="sym-1147778"></a>

## FLevelCollectionModel::HideLevelsInEditor

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 107 · prototype

```
UE_API void FLevelCollectionModel::HideLevelsInEditor(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147600)

Комментарий исходника

```
Hides level in editor worlds
```

<a id="sym-1147779"></a>

## FLevelCollectionModel::ShowLevelsInEditor

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 110 · prototype

```
UE_API void FLevelCollectionModel::ShowLevelsInEditor(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147601)

Комментарий исходника

```
Shows level in editor worlds
```

<a id="sym-1147780"></a>

## FLevelCollectionModel::ShowInEditorOnlySelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 113 · prototype

```
UE_API void FLevelCollectionModel::ShowInEditorOnlySelectedLevels()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147602)

Комментарий исходника

```
Toggles the selected levels to a visible state; toggles all other levels to an invisible state
```

<a id="sym-1147781"></a>

## FLevelCollectionModel::ShowInEditorAllButSelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 116 · prototype

```
UE_API void FLevelCollectionModel::ShowInEditorAllButSelectedLevels()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147603)

Комментарий исходника

```
Toggles the selected levels to an invisible state; toggles all other levels to a visible state
```

<a id="sym-1147782"></a>

## FLevelCollectionModel::HideLevelsInGame

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 119 · prototype

```
UE_API void FLevelCollectionModel::HideLevelsInGame(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147604)

Комментарий исходника

```
Hides level in game worlds
```

<a id="sym-1147783"></a>

## FLevelCollectionModel::ShowLevelsInGame

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 122 · prototype

```
UE_API void FLevelCollectionModel::ShowLevelsInGame(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147605)

Комментарий исходника

```
Shows level in game worlds
```

<a id="sym-1147784"></a>

## FLevelCollectionModel::ShowInGameOnlySelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 125 · prototype

```
UE_API void FLevelCollectionModel::ShowInGameOnlySelectedLevels()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147606)

Комментарий исходника

```
Toggles the selected levels to a visible state for game worlds; toggles all other levels to an invisible state
```

<a id="sym-1147785"></a>

## FLevelCollectionModel::ShowInGameAllButSelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 128 · prototype

```
UE_API void FLevelCollectionModel::ShowInGameAllButSelectedLevels()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147607)

Комментарий исходника

```
Toggles the selected levels to an invisible state for game worlds; toggles all other levels to a visible state
```

<a id="sym-1147786"></a>

## FLevelCollectionModel::UnlockLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 131 · prototype

```
UE_API void FLevelCollectionModel::UnlockLevels(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147608)

Комментарий исходника

```
Unlocks level in the world
```

<a id="sym-1147787"></a>

## FLevelCollectionModel::LockLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 133 · prototype

```
UE_API void FLevelCollectionModel::LockLevels(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147609)

Комментарий исходника

```
Locks level in the world
```

<a id="sym-1147788"></a>

## FLevelCollectionModel::LockOnlySelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 136 · prototype

```
UE_API void FLevelCollectionModel::LockOnlySelectedLevels()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147610)

Комментарий исходника

```
Toggles the selected levels to a locked state; toggles all other levels to an unlocked state
```

<a id="sym-1147789"></a>

## FLevelCollectionModel::LockAllButSelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 139 · prototype

```
UE_API void FLevelCollectionModel::LockAllButSelectedLevels()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147611)

Комментарий исходника

```
Toggles the selected levels to an unlocked state; toggles all other levels to a locked state
```

<a id="sym-1147790"></a>

## FLevelCollectionModel::SaveLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 142 · prototype

```
UE_API void FLevelCollectionModel::SaveLevels(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147612)

Комментарий исходника

```
Saves level to disk
```

<a id="sym-1147791"></a>

## FLevelCollectionModel::LoadLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 145 · prototype

```
UE_API void FLevelCollectionModel::LoadLevels(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147614)

Комментарий исходника

```
Loads level from disk
```

<a id="sym-1147792"></a>

## FLevelCollectionModel::UnloadLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 147 · prototype

```
UE_API void FLevelCollectionModel::UnloadLevels(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147615)

Комментарий исходника

```
Unloads levels from the editor
```

<a id="sym-1147793"></a>

## FLevelCollectionModel::TranslateLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 150 · prototype

```
UE_API void FLevelCollectionModel::TranslateLevels(const FLevelModelList & InLevelList,FVector2D InAbsoluteDelta,bool bSnapDelta=true)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147617)

Комментарий исходника

```
Translate levels by specified delta
```

<a id="sym-1147794"></a>

## FLevelCollectionModel::SnapTranslationDelta

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 153 · prototype

```
UE_API FVector2D FLevelCollectionModel::SnapTranslationDelta(const FLevelModelList & InLevelList,FVector2D InAbsoluteDelta,bool bBoundsSnapping,FVector2D::FReal SnappingValue)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147618)

Комментарий исходника

```
Snaps translation delta
```

<a id="sym-1147795"></a>

## FLevelCollectionModel::UpdateTranslationDelta

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 156 · prototype

```
UE_API void FLevelCollectionModel::UpdateTranslationDelta(const FLevelModelList & InLevelList,FVector2D InTranslationDelta,bool bBoundsSnapping,FVector2D::FReal SnappingValue)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147619)

Комментарий исходника

```
Updates current translation delta, when user drags levels on minimap
```

<a id="sym-1147796"></a>

## FLevelCollectionModel::AssignParent

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 159 · prototype

```
UE_API void FLevelCollectionModel::AssignParent(const FLevelModelList & InLevels,TSharedPtr<FLevelModel> InParent)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147620)

Комментарий исходника

```
Attach levels as children to specified level
```

<a id="sym-1147797"></a>

## FLevelCollectionModel::AddExistingLevelsFromAssetData

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 162 · prototype

```
UE_API void FLevelCollectionModel::AddExistingLevelsFromAssetData(const TArray<struct FAssetData> & WorldList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147621)

Комментарий исходника

```
Adds all levels in worlds represented by the supplied world list as sublevels
```

<a id="sym-1147798"></a>

## FLevelCollectionModel::CreateDragDropOp

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 165 · prototype

```
UE_API TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> FLevelCollectionModel::CreateDragDropOp() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147622)

Комментарий исходника

```
Create drag drop operation for a selected level models
```

<a id="sym-1147799"></a>

## FLevelCollectionModel::CreateDragDropOp

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 168 · prototype

```
UE_API TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> FLevelCollectionModel::CreateDragDropOp(const FLevelModelList & InLevels) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147623)

Комментарий исходника

```
Create a drag and drop operation for the specified level models
```

<a id="sym-1147800"></a>

## FLevelCollectionModel::PassesAllFilters

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 171 · prototype

```
UE_API bool FLevelCollectionModel::PassesAllFilters(const FLevelModel & InLevelModel) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147624)

Комментарий исходника

```
@return	Whether specified level passes all filters
```

<a id="sym-1147801"></a>

## FLevelCollectionModel::BuildHierarchyMenu

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 174 · prototype

```
UE_API void FLevelCollectionModel::BuildHierarchyMenu(FMenuBuilder & InMenuBuilder,EBuildHierarchyMenuFlags Flags) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147625)

Комментарий исходника

```
Builds 'hierarchy' commands menu for a selected levels
```

<a id="sym-1147802"></a>

## FLevelCollectionModel::CustomizeFileMainMenu

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 177 · prototype

```
UE_API void FLevelCollectionModel::CustomizeFileMainMenu(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147626)

Комментарий исходника

```
Customize 'File' section in main menu
```

<a id="sym-1147803"></a>

## FLevelCollectionModel::GetPlayerView

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 180 · prototype

```
UE_API bool FLevelCollectionModel::GetPlayerView(FVector & Location,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147627)

Комментарий исходника

```
@return	Player view in the PIE/Simulation world
```

<a id="sym-1147804"></a>

## FLevelCollectionModel::GetObserverView

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 183 · prototype

```
UE_API bool FLevelCollectionModel::GetObserverView(FVector & Location,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147628)

Комментарий исходника

```
@return	Observer view in the Editor/Similuation world
```

<a id="sym-1147805"></a>

## FLevelCollectionModel::CompareLevelsZOrder

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 186 · prototype

```
UE_API bool FLevelCollectionModel::CompareLevelsZOrder(TSharedPtr<FLevelModel> InA,TSharedPtr<FLevelModel> InB) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147629)

Комментарий исходника

```
Compares 2 levels by Z order
```

<a id="sym-1147806"></a>

## FLevelCollectionModel::RegisterDetailsCustomization

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 189 · prototype

```
UE_API void FLevelCollectionModel::RegisterDetailsCustomization(class FPropertyEditorModule & PropertyModule,TSharedPtr<class IDetailsView> InDetailsView)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147630)

Комментарий исходника

```
Registers level details customizations
```

<a id="sym-1147807"></a>

## FLevelCollectionModel::UnregisterDetailsCustomization

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 192 · prototype

```
UE_API void FLevelCollectionModel::UnregisterDetailsCustomization(class FPropertyEditorModule & PropertyModule,TSharedPtr<class IDetailsView> InDetailsView)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147631)

Комментарий исходника

```
Unregisters level details customizations
```

<a id="sym-1147808"></a>

## FLevelCollectionModel::IsTileWorld

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 195 · function

```
bool FLevelCollectionModel::IsTileWorld() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 195–195

```
195 Возвращает false
```

<a id="sym-1147809"></a>

## FLevelCollectionModel::HasFolderSupport

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 198 · function

```
bool FLevelCollectionModel::HasFolderSupport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 198–198

```
198 Возвращает false
```

<a id="sym-1147810"></a>

## FLevelCollectionModel::PopulateLevelsList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 201 · prototype

```
UE_API void FLevelCollectionModel::PopulateLevelsList()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147580)

Комментарий исходника

```
Rebuilds levels collection
```

<a id="sym-1147811"></a>

## FLevelCollectionModel::PopulateFilteredLevelsList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 204 · prototype

```
UE_API void FLevelCollectionModel::PopulateFilteredLevelsList()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147581)

Комментарий исходника

```
Rebuilds the list of filtered Levels
```

<a id="sym-1147812"></a>

## FLevelCollectionModel::RequestUpdateAllLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 207 · prototype

```
UE_API void FLevelCollectionModel::RequestUpdateAllLevels()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147632)

Комментарий исходника

```
Request to update levels cached information
```

<a id="sym-1147813"></a>

## FLevelCollectionModel::RequestRedrawAllLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 210 · prototype

```
UE_API void FLevelCollectionModel::RequestRedrawAllLevels()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147633)

Комментарий исходника

```
Request to redraw all levels
```

<a id="sym-1147814"></a>

## FLevelCollectionModel::UpdateAllLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 213 · prototype

```
UE_API void FLevelCollectionModel::UpdateAllLevels()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147634)

Комментарий исходника

```
Updates all levels cached information
```

<a id="sym-1147815"></a>

## FLevelCollectionModel::RedrawAllLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 216 · prototype

```
UE_API void FLevelCollectionModel::RedrawAllLevels()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147635)

Комментарий исходника

```
Redraws all levels
```

<a id="sym-1147816"></a>

## FLevelCollectionModel::UpdateLevelActorsCount

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 219 · prototype

```
UE_API void FLevelCollectionModel::UpdateLevelActorsCount()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147636)

Комментарий исходника

```
Updates level actor count for all levels
```

<a id="sym-1147817"></a>

## FLevelCollectionModel::IsOneLevelSelected

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 222 · prototype

```
UE_API bool FLevelCollectionModel::IsOneLevelSelected() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147637)

Комментарий исходника

```
@return	whether exactly one level is selected
```

<a id="sym-1147818"></a>

## FLevelCollectionModel::AreAnyLevelsSelected

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 225 · prototype

```
UE_API bool FLevelCollectionModel::AreAnyLevelsSelected() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147638)

Комментарий исходника

```
@return	whether at least one level is selected
```

<a id="sym-1147819"></a>

## FLevelCollectionModel::AreAllSelectedLevelsUserManaged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 228 · prototype

```
UE_API bool FLevelCollectionModel::AreAllSelectedLevelsUserManaged() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147639)

Комментарий исходника

```
@return wether all selected levels are user managed
```

<a id="sym-1147820"></a>

## FLevelCollectionModel::AreAllSelectedLevelsLoaded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 231 · prototype

```
UE_API bool FLevelCollectionModel::AreAllSelectedLevelsLoaded() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147640)

Комментарий исходника

```
@return whether all the currently selected levels are loaded
```

<a id="sym-1147821"></a>

## FLevelCollectionModel::AreAnySelectedLevelsLoaded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 234 · prototype

```
UE_API bool FLevelCollectionModel::AreAnySelectedLevelsLoaded() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147641)

Комментарий исходника

```
@return whether any of the currently selected levels is loaded
```

<a id="sym-1147822"></a>

## FLevelCollectionModel::AreAllSelectedLevelsUnloaded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 237 · prototype

```
UE_API bool FLevelCollectionModel::AreAllSelectedLevelsUnloaded() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147642)

Комментарий исходника

```
@return whether all the currently selected levels are unloaded
```

<a id="sym-1147823"></a>

## FLevelCollectionModel::AreAnySelectedLevelsUnloaded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 240 · prototype

```
UE_API bool FLevelCollectionModel::AreAnySelectedLevelsUnloaded() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147643)

Комментарий исходника

```
@return whether any of the currently selected levels is unloaded
```

<a id="sym-1147824"></a>

## FLevelCollectionModel::AreAllSelectedLevelsEditable

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 243 · prototype

```
UE_API bool FLevelCollectionModel::AreAllSelectedLevelsEditable() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147644)

Комментарий исходника

```
@return whether all the currently selected levels are editable
```

<a id="sym-1147825"></a>

## FLevelCollectionModel::AreAllSelectedLevelsEditableAndNotPersistent

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 246 · prototype

```
UE_API bool FLevelCollectionModel::AreAllSelectedLevelsEditableAndNotPersistent() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147645)

Комментарий исходника

```
@return whether all the currently selected levels are editable and not persistent
```

<a id="sym-1147826"></a>

## FLevelCollectionModel::AreAllSelectedLevelsEditableAndVisible

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 249 · prototype

```
UE_API bool FLevelCollectionModel::AreAllSelectedLevelsEditableAndVisible() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147646)

Комментарий исходника

```
@return whether all the currently selected levels are editable and visible
```

<a id="sym-1147827"></a>

## FLevelCollectionModel::AreAnySelectedLevelsEditable

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 252 · prototype

```
UE_API bool FLevelCollectionModel::AreAnySelectedLevelsEditable() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147647)

Комментарий исходника

```
@return whether any of the currently selected levels is editable
```

<a id="sym-1147828"></a>

## FLevelCollectionModel::AreAnySelectedLevelsEditableAndVisible

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 255 · prototype

```
UE_API bool FLevelCollectionModel::AreAnySelectedLevelsEditableAndVisible() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147648)

Комментарий исходника

```
@return whether any of the currently selected levels is editable and visible
```

<a id="sym-1147829"></a>

## FLevelCollectionModel::CanExecuteGameVisibilityCommandsForSelectedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 258 · prototype

```
UE_API bool FLevelCollectionModel::CanExecuteGameVisibilityCommandsForSelectedLevels() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147649)

Комментарий исходника

```
@return Whether game visibility of the selected levels is allowed to be changed.
```

<a id="sym-1147830"></a>

## FLevelCollectionModel::CanExecuteGameVisibilityCommands

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 261 · prototype

```
UE_API bool FLevelCollectionModel::CanExecuteGameVisibilityCommands() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147650)

Комментарий исходника

```
@return Whether game visibility of levels is allowed to be changed.
```

<a id="sym-1147831"></a>

## FLevelCollectionModel::IsSelectedLevelEditable

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 264 · prototype

```
UE_API bool FLevelCollectionModel::IsSelectedLevelEditable() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147651)

Комментарий исходника

```
@return whether currently only one level selected and it is editable
```

<a id="sym-1147832"></a>

## FLevelCollectionModel::IsNewLightingScenarioState

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 267 · prototype

```
UE_API bool FLevelCollectionModel::IsNewLightingScenarioState(bool bExistingState) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147652)

Комментарий исходника

```
@return whether currently only one level selected and a lighting scenario
```

<a id="sym-1147833"></a>

## FLevelCollectionModel::SetIsLightingScenario

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 269 · prototype

```
UE_API void FLevelCollectionModel::SetIsLightingScenario(bool bNewLightingScenario)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147653)

<a id="sym-1147834"></a>

## FLevelCollectionModel::AreAnySelectedLevelsDirty

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 272 · prototype

```
UE_API bool FLevelCollectionModel::AreAnySelectedLevelsDirty() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147654)

Комментарий исходника

```
@return whether any of the currently selected levels is dirty
```

<a id="sym-1147835"></a>

## FLevelCollectionModel::AreActorsSelected

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 275 · prototype

```
UE_API bool FLevelCollectionModel::AreActorsSelected() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147655)

Комментарий исходника

```
@return	whether at least one actor is selected
```

<a id="sym-1147836"></a>

## FLevelCollectionModel::CanConvertAnyLevelToExternalActors

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 278 · prototype

```
UE_API bool FLevelCollectionModel::CanConvertAnyLevelToExternalActors(bool bExternal) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147656)

Комментарий исходника

```
@return whether any of the currently selected levels can be converted to the specified actor bExternal packaging
```

<a id="sym-1147837"></a>

## FLevelCollectionModel::IsValidMoveActorsToLevel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 281 · prototype

```
UE_API bool FLevelCollectionModel::IsValidMoveActorsToLevel() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147748)

Комментарий исходника

```
@return whether moving the selected actors to the selected level is a valid action
```

<a id="sym-1147838"></a>

## FLevelCollectionModel::IsValidMoveFoliageToLevel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 284 · prototype

```
UE_API bool FLevelCollectionModel::IsValidMoveFoliageToLevel() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147749)

Комментарий исходника

```
@return whether moving the selected foliage to the selected level is a valid action
```

<a id="sym-1147839"></a>

## FLevelCollectionModel::OnActorSelectionChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 287 · prototype

```
UE_API void FLevelCollectionModel::OnActorSelectionChanged(UObject * obj)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147750)

Комментарий исходника

```
delegate used to pickup when the selection has changed
```

<a id="sym-1147840"></a>

## FLevelCollectionModel::OnActorOrLevelSelectionChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 290 · prototype

```
UE_API void FLevelCollectionModel::OnActorOrLevelSelectionChanged()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147751)

Комментарий исходника

```
Sets a flag to re-cache whether the selected actors move to the selected level is valid
```

<a id="sym-1147841"></a>

## FLevelCollectionModel::GetDisplayPathsState

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 293 · prototype

```
UE_API bool FLevelCollectionModel::GetDisplayPathsState() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147657)

Комментарий исходника

```
@return	whether 'display paths' is enabled
```

<a id="sym-1147842"></a>

## FLevelCollectionModel::SetDisplayPathsState

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 296 · prototype

```
UE_API void FLevelCollectionModel::SetDisplayPathsState(bool bDisplayPaths)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147658)

Комментарий исходника

```
Sets 'display paths', whether to show long package name in level display name
```

<a id="sym-1147843"></a>

## FLevelCollectionModel::GetDisplayActorsCountState

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 299 · prototype

```
UE_API bool FLevelCollectionModel::GetDisplayActorsCountState() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147659)

Комментарий исходника

```
@return	whether 'display actors count' is enabled
```

<a id="sym-1147844"></a>

## FLevelCollectionModel::SetDisplayActorsCountState

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 302 · prototype

```
UE_API void FLevelCollectionModel::SetDisplayActorsCountState(bool bDisplayActorsCount)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147660)

Комментарий исходника

```
Sets 'display actors count', whether to show actors count next to level name
```

<a id="sym-1147845"></a>

## FLevelCollectionModel::BroadcastSelectionChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 306 · prototype

```
UE_API void FLevelCollectionModel::BroadcastSelectionChanged()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147661)

<a id="sym-1147846"></a>

## FLevelCollectionModel::BroadcastCollectionChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 310 · prototype

```
UE_API void FLevelCollectionModel::BroadcastCollectionChanged()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147662)

<a id="sym-1147847"></a>

## FLevelCollectionModel::BroadcastHierarchyChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 314 · prototype

```
UE_API void FLevelCollectionModel::BroadcastHierarchyChanged()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147663)

<a id="sym-1147848"></a>

## FLevelCollectionModel::BroadcastPreLevelsUnloaded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 318 · prototype

```
UE_API void FLevelCollectionModel::BroadcastPreLevelsUnloaded()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147664)

<a id="sym-1147849"></a>

## FLevelCollectionModel::BroadcastPostLevelsUnloaded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 322 · prototype

```
UE_API void FLevelCollectionModel::BroadcastPostLevelsUnloaded()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147665)

<a id="sym-1147850"></a>

## FLevelCollectionModel::EditableAxisLength

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 325 · prototype

```
UE_API double FLevelCollectionModel::EditableAxisLength()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147666)

Комментарий исходника

```
Editable world axis length
```

<a id="sym-1147851"></a>

## FLevelCollectionModel::EditableWorldArea

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 328 · prototype

```
UE_API FBox FLevelCollectionModel::EditableWorldArea()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147667)

Комментарий исходника

```
Editable world bounds
```

<a id="sym-1147852"></a>

## FLevelCollectionModel::SCCCheckOut

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 331 · prototype

```
UE_API void FLevelCollectionModel::SCCCheckOut(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147668)

<a id="sym-1147853"></a>

## FLevelCollectionModel::SCCCheckIn

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 332 · prototype

```
UE_API void FLevelCollectionModel::SCCCheckIn(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147669)

<a id="sym-1147854"></a>

## FLevelCollectionModel::SCCOpenForAdd

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 333 · prototype

```
UE_API void FLevelCollectionModel::SCCOpenForAdd(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147670)

<a id="sym-1147855"></a>

## FLevelCollectionModel::SCCHistory

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 334 · prototype

```
UE_API void FLevelCollectionModel::SCCHistory(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147671)

<a id="sym-1147856"></a>

## FLevelCollectionModel::SCCRefresh

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 335 · prototype

```
UE_API void FLevelCollectionModel::SCCRefresh(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147672)

<a id="sym-1147857"></a>

## FLevelCollectionModel::SCCDiffAgainstDepot

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 336 · prototype

```
UE_API void FLevelCollectionModel::SCCDiffAgainstDepot(const FLevelModelList & InList,UEditorEngine * InEditor)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147673)

<a id="sym-1147858"></a>

## FLevelCollectionModel::GetPackageNamesList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 339 · prototype

```
UE_API TArray<FName> FLevelCollectionModel::GetPackageNamesList(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147674)

Комментарий исходника

```
@return	List of valid level package names from a specified level model list
```

<a id="sym-1147859"></a>

## FLevelCollectionModel::GetFilenamesList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 342 · prototype

```
UE_API TArray<FString> FLevelCollectionModel::GetFilenamesList(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147675)

Комментарий исходника

```
@return	List of valid level package filenames from a specified level model list
```

<a id="sym-1147860"></a>

## FLevelCollectionModel::GetPackagesList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 345 · prototype

```
UE_API TArray<UPackage * > FLevelCollectionModel::GetPackagesList(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147676)

Комментарий исходника

```
@return	List of valid packages from a specified level model list
```

<a id="sym-1147861"></a>

## FLevelCollectionModel::GetLevelObjectList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 348 · prototype

```
UE_API TArray<ULevel * > FLevelCollectionModel::GetLevelObjectList(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147677)

Комментарий исходника

```
@return	List of valid level objects from a specified level model list
```

<a id="sym-1147862"></a>

## FLevelCollectionModel::GetLoadedLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 351 · prototype

```
UE_API FLevelModelList FLevelCollectionModel::GetLoadedLevels(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147678)

Комментарий исходника

```
@return	List of loaded level models from a specified level model list
```

<a id="sym-1147863"></a>

## FLevelCollectionModel::GetLevelsHierarchy

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 354 · prototype

```
UE_API FLevelModelList FLevelCollectionModel::GetLevelsHierarchy(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147679)

Комментарий исходника

```
@return	List of all level models found while traversing hierarchy of specified level models
```

<a id="sym-1147864"></a>

## FLevelCollectionModel::GetLevelsBoundingBox

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 357 · prototype

```
UE_API FBox FLevelCollectionModel::GetLevelsBoundingBox(const FLevelModelList & InList,bool bIncludeChildren)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147681)

Комментарий исходника

```
@return	Total bounding box of specified level models
```

<a id="sym-1147865"></a>

## FLevelCollectionModel::GetVisibleLevelsBoundingBox

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 360 · prototype

```
UE_API FBox FLevelCollectionModel::GetVisibleLevelsBoundingBox(const FLevelModelList & InList,bool bIncludeChildren)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147682)

Комментарий исходника

```
@return	Total bounding box of specified visible level models
```

<a id="sym-1147866"></a>

## FLevelCollectionModel::GetCommandList

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 363 · prototype

```
UE_API const TSharedRef<FUICommandList> FLevelCollectionModel::GetCommandList() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147683)

Комментарий исходника

```
@return	The UICommandList supported by this collection
```

<a id="sym-1147867"></a>

## FLevelCollectionModel::LoadSettings

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 366 · prototype

```
UE_API void FLevelCollectionModel::LoadSettings()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147684)

<a id="sym-1147868"></a>

## FLevelCollectionModel::SaveSettings

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 369 · prototype

```
UE_API void FLevelCollectionModel::SaveSettings()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147685)

<a id="sym-1147869"></a>

## FLevelCollectionModel::RefreshBrowser_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 373 · prototype

```
UE_API void FLevelCollectionModel::RefreshBrowser_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147686)

Комментарий исходника

```
Refreshes current cached data
```

<a id="sym-1147870"></a>

## FLevelCollectionModel::LoadSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 376 · prototype

```
UE_API void FLevelCollectionModel::LoadSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147687)

Комментарий исходника

```
Load selected levels to the world
```

<a id="sym-1147871"></a>

## FLevelCollectionModel::UnloadSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 379 · prototype

```
UE_API void FLevelCollectionModel::UnloadSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147688)

Комментарий исходника

```
Unload selected level from the world
```

<a id="sym-1147872"></a>

## FLevelCollectionModel::MakeLevelCurrent_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 382 · prototype

```
UE_API void FLevelCollectionModel::MakeLevelCurrent_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147721)

Комментарий исходника

```
Make this Level the Current Level
```

<a id="sym-1147873"></a>

## FLevelCollectionModel::FindInContentBrowser_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 385 · prototype

```
UE_API void FLevelCollectionModel::FindInContentBrowser_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147722)

Комментарий исходника

```
Find selected levels in Content Browser
```

<a id="sym-1147874"></a>

## FLevelCollectionModel::IsValidFindInContentBrowser

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 388 · prototype

```
UE_API bool FLevelCollectionModel::IsValidFindInContentBrowser()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147723)

Комментарий исходника

```
Is FindInContentBrowser a valid action
```

<a id="sym-1147875"></a>

## FLevelCollectionModel::MoveActorsToSelected_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 391 · prototype

```
UE_API void FLevelCollectionModel::MoveActorsToSelected_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147724)

Комментарий исходника

```
Moves the selected actors to this level
```

<a id="sym-1147876"></a>

## FLevelCollectionModel::MoveFoliageToSelected_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 394 · prototype

```
UE_API void FLevelCollectionModel::MoveFoliageToSelected_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147725)

Комментарий исходника

```
Moves the selected foliage to this level
```

<a id="sym-1147877"></a>

## FLevelCollectionModel::SaveSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 397 · prototype

```
UE_API void FLevelCollectionModel::SaveSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147696)

Комментарий исходника

```
Saves selected levels
```

<a id="sym-1147878"></a>

## FLevelCollectionModel::SaveSelectedLevelAs_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 400 · prototype

```
UE_API void FLevelCollectionModel::SaveSelectedLevelAs_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147697)

Комментарий исходника

```
Saves selected level under new name
```

<a id="sym-1147879"></a>

## FLevelCollectionModel::MigrateSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 403 · prototype

```
UE_API void FLevelCollectionModel::MigrateSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147698)

Комментарий исходника

```
Migrate selected levels
```

<a id="sym-1147880"></a>

## FLevelCollectionModel::ExpandSelectedItems_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 406 · prototype

```
UE_API void FLevelCollectionModel::ExpandSelectedItems_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147729)

Комментарий исходника

```
Expand selected items hierarchy
```

<a id="sym-1147881"></a>

## FLevelCollectionModel::OnSCCCheckOut

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 409 · prototype

```
UE_API void FLevelCollectionModel::OnSCCCheckOut()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147689)

Комментарий исходника

```
Check-Out selected levels from SCC
```

<a id="sym-1147882"></a>

## FLevelCollectionModel::OnSCCOpenForAdd

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 412 · prototype

```
UE_API void FLevelCollectionModel::OnSCCOpenForAdd()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147691)

Комментарий исходника

```
Mark for Add selected levels from SCC
```

<a id="sym-1147883"></a>

## FLevelCollectionModel::OnSCCCheckIn

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 415 · prototype

```
UE_API void FLevelCollectionModel::OnSCCCheckIn()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147690)

Комментарий исходника

```
Check-In selected levels from SCC
```

<a id="sym-1147884"></a>

## FLevelCollectionModel::OnSCCHistory

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 418 · prototype

```
UE_API void FLevelCollectionModel::OnSCCHistory()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147692)

Комментарий исходника

```
Shows the SCC History of selected levels
```

<a id="sym-1147885"></a>

## FLevelCollectionModel::OnSCCRefresh

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 421 · prototype

```
UE_API void FLevelCollectionModel::OnSCCRefresh()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147693)

Комментарий исходника

```
Refreshes the states selected levels from SCC
```

<a id="sym-1147886"></a>

## FLevelCollectionModel::OnSCCDiffAgainstDepot

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 424 · prototype

```
UE_API void FLevelCollectionModel::OnSCCDiffAgainstDepot()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147694)

Комментарий исходника

```
Diffs selected levels from with those in the SCC depot
```

<a id="sym-1147887"></a>

## FLevelCollectionModel::OnSCCConnect

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 427 · prototype

```
UE_API void FLevelCollectionModel::OnSCCConnect() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147695)

Комментарий исходника

```
Enable source control features
```

<a id="sym-1147888"></a>

## FLevelCollectionModel::SelectAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 430 · prototype

```
UE_API void FLevelCollectionModel::SelectAllLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147699)

Комментарий исходника

```
Selects all levels in the collection view model
```

<a id="sym-1147889"></a>

## FLevelCollectionModel::DeselectAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 433 · prototype

```
UE_API void FLevelCollectionModel::DeselectAllLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147700)

Комментарий исходника

```
De-selects all levels in the collection view model
```

<a id="sym-1147890"></a>

## FLevelCollectionModel::InvertSelection_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 436 · prototype

```
UE_API void FLevelCollectionModel::InvertSelection_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147701)

Комментарий исходника

```
Inverts level selection in the collection view model
```

<a id="sym-1147891"></a>

## FLevelCollectionModel::SelectActors_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 439 · prototype

```
UE_API void FLevelCollectionModel::SelectActors_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147726)

Комментарий исходника

```
Adds the Actors in the selected Levels from the viewport's existing selection
```

<a id="sym-1147892"></a>

## FLevelCollectionModel::DeselectActors_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 442 · prototype

```
UE_API void FLevelCollectionModel::DeselectActors_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147727)

Комментарий исходника

```
Removes the Actors in the selected Levels from the viewport's existing selection
```

<a id="sym-1147893"></a>

## FLevelCollectionModel::ConvertLevelToExternalActors_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 445 · prototype

```
UE_API void FLevelCollectionModel::ConvertLevelToExternalActors_Executed(bool bExternal)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147728)

Комментарий исходника

```
Set level `Use External Actors` to bExternal
```

<a id="sym-1147894"></a>

## FLevelCollectionModel::ShowInEditorSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 448 · prototype

```
UE_API void FLevelCollectionModel::ShowInEditorSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147702)

Комментарий исходника

```
Toggles selected levels to a visible state in the viewports for editor worlds
```

<a id="sym-1147895"></a>

## FLevelCollectionModel::HideInEditorSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 451 · prototype

```
UE_API void FLevelCollectionModel::HideInEditorSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147703)

Комментарий исходника

```
Toggles selected levels to an invisible state in the viewports for editor worlds
```

<a id="sym-1147896"></a>

## FLevelCollectionModel::ShowInEditorOnlySelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 454 · prototype

```
UE_API void FLevelCollectionModel::ShowInEditorOnlySelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147704)

Комментарий исходника

```
Toggles the selected levels to a visible state for editor worlds; toggles all other levels to an invisible state.
```

<a id="sym-1147897"></a>

## FLevelCollectionModel::ShowInEditorAllButSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 457 · prototype

```
UE_API void FLevelCollectionModel::ShowInEditorAllButSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147705)

Комментарий исходника

```
Toggles the selected levels to an invisible state for editor worlds; toggles all other levels to a visible state.
```

<a id="sym-1147898"></a>

## FLevelCollectionModel::ShowInEditorAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 460 · prototype

```
UE_API void FLevelCollectionModel::ShowInEditorAllLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147706)

Комментарий исходника

```
Toggles all levels to a visible state in the viewports for editor worlds
```

<a id="sym-1147899"></a>

## FLevelCollectionModel::HideInEditorAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 463 · prototype

```
UE_API void FLevelCollectionModel::HideInEditorAllLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147707)

Комментарий исходника

```
Hides all levels to an invisible state in the viewports for editor worlds
```

<a id="sym-1147900"></a>

## FLevelCollectionModel::ShowInGameSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 466 · prototype

```
UE_API void FLevelCollectionModel::ShowInGameSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147708)

Комментарий исходника

```
Toggles selected levels to a visible state in the viewports for game worlds
```

<a id="sym-1147901"></a>

## FLevelCollectionModel::HideInGameSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 469 · prototype

```
UE_API void FLevelCollectionModel::HideInGameSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147709)

Комментарий исходника

```
Toggles selected levels to an invisible state in the viewports
```

<a id="sym-1147902"></a>

## FLevelCollectionModel::ShowInGameOnlySelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 472 · prototype

```
UE_API void FLevelCollectionModel::ShowInGameOnlySelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147710)

Комментарий исходника

```
Toggles the selected levels to a visible state for game worlds; toggles all other levels to an invisible state.
```

<a id="sym-1147903"></a>

## FLevelCollectionModel::ShowInGameAllButSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 475 · prototype

```
UE_API void FLevelCollectionModel::ShowInGameAllButSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147711)

Комментарий исходника

```
Toggles the selected levels to an invisible state for game worlds; toggles all other levels to a visible state.
```

<a id="sym-1147904"></a>

## FLevelCollectionModel::ShowInGameAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 478 · prototype

```
UE_API void FLevelCollectionModel::ShowInGameAllLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147712)

Комментарий исходника

```
Toggles all levels to a visible state in the viewports for game worlds
```

<a id="sym-1147905"></a>

## FLevelCollectionModel::HideInGameAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 481 · prototype

```
UE_API void FLevelCollectionModel::HideInGameAllLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147713)

Комментарий исходника

```
Hides all levels to an invisible state in the viewports for game worlds
```

<a id="sym-1147906"></a>

## FLevelCollectionModel::LockSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 484 · prototype

```
UE_API void FLevelCollectionModel::LockSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147714)

Комментарий исходника

```
Locks selected levels
```

<a id="sym-1147907"></a>

## FLevelCollectionModel::UnlockSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 487 · prototype

```
UE_API void FLevelCollectionModel::UnlockSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147715)

Комментарий исходника

```
Unlocks selected levels
```

<a id="sym-1147908"></a>

## FLevelCollectionModel::LockOnlySelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 490 · prototype

```
UE_API void FLevelCollectionModel::LockOnlySelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147716)

Комментарий исходника

```
Toggles the selected levels to a locked state; toggles all other levels to an unlocked state
```

<a id="sym-1147909"></a>

## FLevelCollectionModel::LockAllButSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 493 · prototype

```
UE_API void FLevelCollectionModel::LockAllButSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147717)

Комментарий исходника

```
Toggles the selected levels to an unlocked state; toggles all other levels to a locked state
```

<a id="sym-1147910"></a>

## FLevelCollectionModel::LockAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 496 · prototype

```
UE_API void FLevelCollectionModel::LockAllLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147718)

Комментарий исходника

```
Locks all levels
```

<a id="sym-1147911"></a>

## FLevelCollectionModel::UnlockAllLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 499 · prototype

```
UE_API void FLevelCollectionModel::UnlockAllLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147719)

Комментарий исходника

```
Unlocks all levels
```

<a id="sym-1147912"></a>

## FLevelCollectionModel::ToggleReadOnlyLevels_Executed

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 502 · prototype

```
UE_API void FLevelCollectionModel::ToggleReadOnlyLevels_Executed()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147720)

Комментарий исходника

```
Toggle all read-only levels
```

<a id="sym-1147913"></a>

## FLevelCollectionModel::CanExecuteSCCCheckOut

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 505 · function

```
bool FLevelCollectionModel::CanExecuteSCCCheckOut() const
```

AST · строки 505–508

```
507 Возвращает bCanExecuteSCCCheckOut
```

<a id="sym-1147914"></a>

## FLevelCollectionModel::CanExecuteSCCCheckIn

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 511 · function

```
bool FLevelCollectionModel::CanExecuteSCCCheckIn() const
```

AST · строки 511–514

```
513 Возвращает bCanExecuteSCCCheckIn
```

<a id="sym-1147915"></a>

## FLevelCollectionModel::CanExecuteSCCOpenForAdd

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 517 · function

```
bool FLevelCollectionModel::CanExecuteSCCOpenForAdd() const
```

AST · строки 517–520

```
519 Возвращает bCanExecuteSCCOpenForAdd
```

<a id="sym-1147916"></a>

## FLevelCollectionModel::CanExecuteSCC

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 523 · function

```
bool FLevelCollectionModel::CanExecuteSCC() const
```

AST · строки 523–526

```
525 Возвращает bCanExecuteSCC
```

<a id="sym-1147917"></a>

## FLevelCollectionModel::FillLockSubMenu

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 529 · prototype

```
UE_API void FLevelCollectionModel::FillLockSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147731)

Комментарий исходника

```
Fills MenuBulder with Lock level related commands
```

<a id="sym-1147918"></a>

## FLevelCollectionModel::FillEditorVisibilitySubMenu

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 532 · prototype

```
UE_API void FLevelCollectionModel::FillEditorVisibilitySubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147732)

Комментарий исходника

```
Fills MenuBulder with level visisbility related commands
```

<a id="sym-1147919"></a>

## FLevelCollectionModel::FillGameVisibilitySubMenu

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 535 · prototype

```
UE_API void FLevelCollectionModel::FillGameVisibilitySubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147733)

Комментарий исходника

```
Fills MenuBulder with level visisbility related commands
```

<a id="sym-1147920"></a>

## FLevelCollectionModel::FillSourceControlSubMenu

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 538 · prototype

```
UE_API void FLevelCollectionModel::FillSourceControlSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147734)

Комментарий исходника

```
Fills MenuBulder with SCC related commands
```

<a id="sym-1147921"></a>

## FLevelCollectionModel::Initialize

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 542 · prototype

```
UE_API void FLevelCollectionModel::Initialize(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147578)

<a id="sym-1147922"></a>

## FLevelCollectionModel::BindCommands

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 545 · prototype

```
UE_API void FLevelCollectionModel::BindCommands()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147579)

<a id="sym-1147923"></a>

## FLevelCollectionModel::DeselectActorsInAllReadOnlyLevel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 548 · prototype

```
UE_API void FLevelCollectionModel::DeselectActorsInAllReadOnlyLevel(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147735)

Комментарий исходника

```
Removes the Actors in all read-only Levels from the viewport's existing selection
```

<a id="sym-1147924"></a>

## FLevelCollectionModel::DeselectSurfaceInAllReadOnlyLevel

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 551 · prototype

```
UE_API void FLevelCollectionModel::DeselectSurfaceInAllReadOnlyLevel(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147736)

Комментарий исходника

```
Removes the Actors in all read-only Levels from the viewport's existing selection
```

<a id="sym-1147925"></a>

## FLevelCollectionModel::OnLevelsCollectionChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 554 · prototype

```
UE_API void FLevelCollectionModel::OnLevelsCollectionChanged()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147737)

Комментарий исходника

```
Called whenever level collection has been changed
```

<a id="sym-1147926"></a>

## FLevelCollectionModel::OnLevelsSelectionChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 557 · prototype

```
UE_API void FLevelCollectionModel::OnLevelsSelectionChanged()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147738)

Комментарий исходника

```
Called whenever level selection has been changed
```

<a id="sym-1147927"></a>

## FLevelCollectionModel::OnLevelsSelectionChangedOutside

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 560 · prototype

```
UE_API void FLevelCollectionModel::OnLevelsSelectionChangedOutside()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147739)

Комментарий исходника

```
Called whenever level selection has been changed outside of this module, usually via World->SetSelectedLevels
```

<a id="sym-1147928"></a>

## FLevelCollectionModel::OnLevelsHierarchyChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 563 · prototype

```
UE_API void FLevelCollectionModel::OnLevelsHierarchyChanged()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147740)

Комментарий исходника

```
Called whenever level collection hierarchy has been changed
```

<a id="sym-1147929"></a>

## FLevelCollectionModel::OnPreLoadLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 566 · function

```
void FLevelCollectionModel::OnPreLoadLevels(const FLevelModelList & InList)
```

Границы Ctags · строки 566–566

```
566 Пустое тело функции.
```

<a id="sym-1147930"></a>

## FLevelCollectionModel::OnPreShowLevels

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 569 · function

```
void FLevelCollectionModel::OnPreShowLevels(const FLevelModelList & InList)
```

Границы Ctags · строки 569–569

```
569 Пустое тело функции.
```

<a id="sym-1147931"></a>

## FLevelCollectionModel::OnLevelAddedToWorld

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 572 · prototype

```
UE_API void FLevelCollectionModel::OnLevelAddedToWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147741)

Комментарий исходника

```
Called when level was added to the world
```

<a id="sym-1147932"></a>

## FLevelCollectionModel::OnLevelRemovedFromWorld

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 575 · prototype

```
UE_API void FLevelCollectionModel::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147742)

Комментарий исходника

```
Called when level was removed from the world
```

<a id="sym-1147933"></a>

## FLevelCollectionModel::OnRedrawAllViewports

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 578 · prototype

```
UE_API void FLevelCollectionModel::OnRedrawAllViewports()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147743)

Комментарий исходника

```
Handler for FEditorSupportDelegates::RedrawAllViewports event
```

<a id="sym-1147934"></a>

## FLevelCollectionModel::OnLevelActorAdded

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 581 · prototype

```
UE_API void FLevelCollectionModel::OnLevelActorAdded(AActor * InActor)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147744)

Комментарий исходника

```
Handler for when an actor was added to a level
```

<a id="sym-1147935"></a>

## FLevelCollectionModel::OnLevelActorDeleted

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 584 · prototype

```
UE_API void FLevelCollectionModel::OnLevelActorDeleted(AActor * InActor)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147745)

Комментарий исходника

```
Handler for when an actor was removed from a level
```

<a id="sym-1147936"></a>

## FLevelCollectionModel::OnFilterChanged

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 587 · prototype

```
UE_API void FLevelCollectionModel::OnFilterChanged()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147746)

Комментарий исходника

```
Handler for level filter collection changes
```

<a id="sym-1147937"></a>

## FLevelCollectionModel::CacheCanExecuteSourceControlVars

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 590 · prototype

```
UE_API void FLevelCollectionModel::CacheCanExecuteSourceControlVars() const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147747)

Комментарий исходника

```
Caches the variables for which SCC menu options are available
```

<a id="sym-1147938"></a>

## FUnmodifiableObject::FUnmodifiableObject

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 660 · function

```
FUnmodifiableObject::FUnmodifiableObject(UObject * InObject)
```

AST · строки 660–668

```
661 Инициализирует — : ImmuneObject(InObject) , bTransient(InObject->HasAnyFlags(RF_Transient))
664 Если (!bTransient)
666   Вызывает ImmuneObject->SetFlags(RF_Transient)
```

<a id="sym-1147939"></a>

## FUnmodifiableObject::~FUnmodifiableObject

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 670 · function

```
FUnmodifiableObject::~FUnmodifiableObject()
```

AST · строки 670–676

```
672 Если (!bTransient)
674   Вызывает ImmuneObject->ClearFlags(RF_Transient)
```

<a id="sym-1147940"></a>

## FTiledLandscapeImportSettings::FTiledLandscapeImportSettings

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 686 · function

```
FTiledLandscapeImportSettings::FTiledLandscapeImportSettings()
```

AST · строки 686–694

```
687 Инициализирует — : Scale3D(100.f,100.f,100.f) , ComponentsNum(8) , QuadsPerSection(63) , SectionsPerComponent(1) , TilesCoordinatesOffset(0,0) , SizeX(1009) , bFlipYAxis(true)
694 Пустое тело функции.
```

<a id="sym-1147941"></a>

## FTiledLandscapeImportSettings::LandscapeLayerSettings::LandscapeLayerSettings

Source/Editor/WorldBrowser/Private/LevelCollectionModel.h, строка 713 · function

```
FTiledLandscapeImportSettings::LandscapeLayerSettings::LandscapeLayerSettings()
```

AST · строки 713–715

```
714 Инициализирует — : bNoBlendWeight(false)
715 Пустое тело функции.
```

<a id="sym-1147942"></a>

## GetLevelModelFilename

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 21 · function

```
FString GetLevelModelFilename(TSharedPtr<FLevelModel> LevelModel)
```

AST · строки 21–26

```
23 Объявляет — const FString LevelPackage = LevelModel->GetLongPackageName().ToString();
24 Объявляет — const uint32 PackageNameCrc = FCrc::MemCrc32(*LevelPackage, sizeof(TCHAR)*LevelPackage.Len());
25 Возвращает FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Config"), TEXT("LevelState"), *FString::Printf(TEXT("%u.json"), PackageNameCrc))
```

<a id="sym-1147943"></a>

## OldPathToNewPath

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 28 · function

```
FName OldPathToNewPath(const FString & InOldBranch,const FString & InNewBranch,const FString & PathToMove)
```

AST · строки 28–31

```
30 Возвращает FName(*(InNewBranch + PathToMove.RightChop(InOldBranch.Len())))
```

<a id="sym-1147944"></a>

## GetLevelModelKey

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 33 · function

```
FLevelModelKey GetLevelModelKey(TSharedRef<FLevelModel> LevelModel)
```

AST · строки 33–37

```
35 Объявляет — ULevel* LevelObject = LevelModel->GetLevelObject();
36 Возвращает LevelObject != nullptr ? *LevelObject->GetPathName() : FName()
```

<a id="sym-1147945"></a>

## UEditorLevelFolders::Serialize

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 39 · function

```
void UEditorLevelFolders::Serialize(FArchive & Ar)
```

AST · строки 39–42

```
41 Операция — Ar << Folders
```

<a id="sym-1147946"></a>

## FLevelFolders::FLevelFolders

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 49 · function

```
FLevelFolders::FLevelFolders()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1147947"></a>

## FLevelFolders::~FLevelFolders

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 53 · function

```
FLevelFolders::~FLevelFolders()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1147948"></a>

## FLevelFolders::AddReferencedObjects

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 57 · function

```
void FLevelFolders::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами TemporaryLevelFolders. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Collector.AddReferencedObjects(TemporaryLevelFolders)
```

<a id="sym-1147949"></a>

## FLevelFolders::Get

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 62 · function

```
FLevelFolders & FLevelFolders::Get()
```

Границы Ctags · строки 62–66

```
64 Вызывает check(Singleton != nullptr)
65 Возвращает *Singleton
```

<a id="sym-1147950"></a>

## FLevelFolders::Init

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 68 · function

```
void FLevelFolders::Init()
```

AST · строки 68–71

```
70 Записывает в Singleton значение new FLevelFolders()
```

<a id="sym-1147951"></a>

## FLevelFolders::Cleanup

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 73 · function

```
void FLevelFolders::Cleanup()
```

AST · строки 73–77

```
75 Операция — delete Singleton
76 Записывает в Singleton значение nullptr
```

<a id="sym-1147952"></a>

## FLevelFolders::SaveLevel

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 79 · function

```
void FLevelFolders::SaveLevel(TSharedRef<FLevelModel> LevelModel)
```

AST · строки 79–112

```
81 Вызывает Housekeeping()
84 Объявляет — const auto* Folders = TemporaryLevelFolders.Find(GetLevelModelKey(LevelModel));
86 Если (Folders)
88   Объявляет — const FString Filename = GetLevelModelFilename(LevelModel);
89   Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*Filename));
91   Если (Ar)
93     Объявляет — TSharedRef<FJsonObject> RootObject = MakeShareable(new FJsonObject);
94     Объявляет — TSharedRef<FJsonObject> JsonFolders = MakeShareable(new FJsonObject);
96     Перебор — for (const auto& Pair : (*Folders)->Folders)
98       Объявляет — TSharedRef<FJsonObject> JsonFolder = MakeShareable(new FJsonObject);
99       Вызывает JsonFolder->SetBoolField(TEXT("bExpanded"), Pair.Value.bExpanded)
101       Вызывает JsonFolders->SetObjectField(Pair.Key.ToString(), JsonFolder)
104     Вызывает RootObject->SetObjectField(TEXT("Folders"), JsonFolders)
106     Объявляет — auto Writer = TJsonWriterFactory<TCHAR>::Create(Ar.Get());
107     Вызывает FJsonSerializer::Serialize(RootObject, Writer)
108     Вызывает Ar->Close()
```

<a id="sym-1147953"></a>

## FLevelFolders::Housekeeping

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 114 · function

```
void FLevelFolders::Housekeeping()
```

AST · строки 114–125

```
116 Цикл — for (auto It = TemporaryModelObjects.CreateIterator(); It; ++It)
119   Если (!It.Value().IsValid())
121     Вызывает TemporaryLevelFolders.Remove(It.Key())
122     Вызывает It.RemoveCurrent()
```

<a id="sym-1147954"></a>

## FLevelFolders::GetFolderProperties

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 127 · function

```
TMap<FName,FLevelFolderProps> & FLevelFolders::GetFolderProperties(TSharedRef<FLevelModel> LevelModel)
```

Границы Ctags · строки 127–130

```
129 Возвращает GetOrCreateFoldersForLevel(LevelModel).Folders
```

<a id="sym-1147955"></a>

## FLevelFolders::GetFolderProperties

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 132 · function

```
FLevelFolderProps * FLevelFolders::GetFolderProperties(TSharedRef<FLevelModel> LevelModel,FName InPath)
```

AST · строки 132–135

```
134 Возвращает GetFolderProperties(LevelModel).Find(InPath)
```

<a id="sym-1147956"></a>

## FLevelFolders::GetDefaultFolderName

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 137 · function

```
FName FLevelFolders::GetDefaultFolderName(TSharedRef<FLevelModel> LevelModel,FName ParentPath)
```

AST · строки 137–167

```
140 Объявляет — const TMap<FName, FLevelFolderProps>& Folders = GetFolderProperties(LevelModel);
143 Объявляет — uint32 NewFolderSuffix = 1;
144 Объявляет — FText NewFolderFormat = LOCTEXT("DefaultFolderNamePattern", "NewFolder{0}");
146 Объявляет — FString ParentFolderPath;
147 Если (!ParentPath.IsNone())
149   Записывает в ParentFolderPath значение ParentPath.ToString() + TEXT('/')
152 Объявляет — FName FolderName;
154 Тело цикла — do
156   Объявляет — FText LeafName = FText::Format(NewFolderFormat, FText::AsNumber(NewFolderSuffix++));
157   Записывает в FolderName значение FName(*(ParentFolderPath + LeafName.ToString()))
159   Если (NewFolderSuffix == 0)
162     Вызывает check(false)
154 Условие продолжения — (Folders.Contains(FolderName))
166 Возвращает FolderName
```

<a id="sym-1147957"></a>

## FLevelFolders::GetOrCreateFoldersForLevel

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 169 · function

```
UEditorLevelFolders & FLevelFolders::GetOrCreateFoldersForLevel(TSharedRef<FLevelModel> LevelModel)
```

Границы Ctags · строки 169–177

```
171 Если (auto* Folders = TemporaryLevelFolders.Find(GetLevelModelKey(LevelModel)))
173   Возвращает **Folders
176 Возвращает Initialize(LevelModel)
```

<a id="sym-1147958"></a>

## FLevelFolders::CreateFolder

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 179 · function

```
void FLevelFolders::CreateFolder(TSharedRef<FLevelModel> LevelModel,FName InPath)
```

AST · строки 179–191

```
181 Объявляет — FScopedTransaction Transaction(LOCTEXT("UndoAction_CreateFolder", "Create Folder"));
183 Если (AddFolder(LevelModel, InPath))
185   Вызывает OnFolderCreate.Broadcast(LevelModel, InPath)
187 Иначе
189   Вызывает Transaction.Cancel()
```

<a id="sym-1147959"></a>

## FLevelFolders::RebuildFolderList

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 193 · function

```
void FLevelFolders::RebuildFolderList(TSharedRef<FLevelModel> LevelModel)
```

AST · строки 193–208

```
195 Если (TemporaryLevelFolders.Contains(GetLevelModelKey(LevelModel)))
199   Перебор — for (TSharedPtr<FLevelModel> Child : LevelModel->GetChildren())
201     Вызывает AddFolder(LevelModel, Child->GetFolderPath())
204 Иначе
206   Вызывает Initialize(LevelModel)
```

<a id="sym-1147960"></a>

## FLevelFolders::CreateFolderContainingSelectedLevels

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 210 · function

```
void FLevelFolders::CreateFolderContainingSelectedLevels(TSharedRef<FLevelCollectionModel> WorldModel,TSharedRef<FLevelModel> LevelModel,FName InPath)
```

AST · строки 210–215

```
212 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_CreateFolder", "Create Folder"));
213 Вызывает CreateFolder(LevelModel, InPath)
214 Вызывает SetSelectedLevelFolderPath(WorldModel, LevelModel, InPath)
```

<a id="sym-1147961"></a>

## FLevelFolders::SetSelectedLevelFolderPath

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 217 · function

```
void FLevelFolders::SetSelectedLevelFolderPath(TSharedRef<FLevelCollectionModel> WorldModel,TSharedRef<FLevelModel> LevelModel,FName InPath) const
```

AST · строки 217–225

```
219 Объявляет — FLevelModelList SelectedLevels = GetSelectedLevels(WorldModel, LevelModel);
221 Перебор — for (TSharedPtr<FLevelModel> Level : SelectedLevels)
223   Вызывает Level->SetFolderPath(InPath)
```

<a id="sym-1147962"></a>

## FLevelFolders::Initialize

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 227 · function

```
UEditorLevelFolders & FLevelFolders::Initialize(TSharedRef<FLevelModel> LevelModel)
```

Границы Ctags · строки 227–275

```
230 Вызывает Housekeeping()
233 Объявляет — UEditorLevelFolders* Folders = NewObject<UEditorLevelFolders>(GetTransientPackage(), NAME_None, RF_NoFlags);
234 Вызывает Folders->SetFlags(RF_Transactional)
236 Объявляет — FLevelModelKey LevelModelKey = GetLevelModelKey(LevelModel);
239 Если (!LevelModelKey.IsNone())
241   Вызывает TemporaryLevelFolders.Add(LevelModelKey, Folders)
242   Вызывает TemporaryModelObjects.Add(LevelModelKey, LevelModel)
245   Перебор — for (TSharedPtr<FLevelModel> ChildLevel : LevelModel->GetChildren())
247     Вызывает AddFolder(LevelModel, ChildLevel->GetFolderPath())
251   Объявляет — const FString Filename = GetLevelModelFilename(LevelModel);
252   Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*Filename));
253   Если (Ar)
255     Объявляет — TSharedPtr<FJsonObject> RootObject = MakeShareable(new FJsonObject);
257     Объявляет — auto Reader = TJsonReaderFactory<TCHAR>::Create(Ar.Get());
258     Если (FJsonSerializer::Deserialize(Reader, RootObject))
260       Объявляет — const TSharedPtr<FJsonObject>& JsonFolders = RootObject->GetObjectField(TEXT("Folders"));
261       Перебор — for (const auto& Pair : JsonFolders->Values)
264         Если (FLevelFolderProps* FolderInWorld = Folders->Folders.Find(FName(*Pair.Key)))
266           Объявляет — const TSharedPtr<FJsonObject>& FolderProps = Pair.Value->AsObject();
267           Записывает в FolderInWorld->bExpanded значение FolderProps->GetBoolField(TEXT("bExpanded"))
274 Возвращает *Folders
```

<a id="sym-1147963"></a>

## FLevelFolders::AddFolder

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 277 · function

```
bool FLevelFolders::AddFolder(TSharedRef<FLevelModel> LevelModel,FName InPath)
```

AST · строки 277–298

```
279 Объявляет — bool bFolderAdded = false;
281 Если (!InPath.IsNone())
283   Объявляет — UEditorLevelFolders& LevelFolders = GetOrCreateFoldersForLevel(LevelModel);
285   Если (!LevelFolders.Folders.Contains(InPath))
288     Вызывает AddFolder(LevelModel, WorldHierarchy::GetParentPath(InPath))
290     Вызывает LevelFolders.Modify()
291     Вызывает LevelFolders.Folders.Add(InPath)
293     Записывает в bFolderAdded значение true
297 Возвращает bFolderAdded
```

<a id="sym-1147964"></a>

## FLevelFolders::RenameFolder

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 300 · function

```
bool FLevelFolders::RenameFolder(TSharedRef<FLevelModel> LevelModel,FName OldPath,FName NewPath)
```

AST · строки 300–353

```
302 Объявляет — const FString OldPathString = OldPath.ToString();
303 Объявляет — const FString NewPathString = NewPath.ToString();
305 Если (OldPath.IsNone() || NewPath.IsNone() || OldPath == NewPath || PathIsChildOf(NewPathString, OldPathString))
307   Возвращает false
310 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_RenameFolder", "Rename Folder"));
312 Объявляет — TSet<FName> RenamedFolders;
315 Объявляет — UEditorLevelFolders& Folders = GetOrCreateFoldersForLevel(LevelModel);
316 Вызывает Folders.Modify()
318 Объявляет — auto FoldersCopy = Folders.Folders;
319 Перебор — for (const auto& Pair : FoldersCopy)
321   Объявляет — FName Path = Pair.Key;
323   Объявляет — const FString FolderPath = Path.ToString();
324   Если (OldPath == Path || PathIsChildOf(FolderPath, OldPathString))
326     Объявляет — const FName NewFolder = OldPathToNewPath(OldPathString, NewPathString, FolderPath);
327     Если (!Folders.Folders.Contains(NewFolder))
330       Если (FLevelFolderProps* Props = Folders.Folders.Find(Path))
332         Вызывает Folders.Folders.Add(NewFolder, *Props)
334       Иначе
336         Вызывает Folders.Folders.Add(NewFolder)
338       Вызывает OnFolderMove.Broadcast(LevelModel, Path, NewFolder)
339       Вызывает OnFolderCreate.Broadcast(LevelModel, NewFolder)
341     Вызывает RenamedFolders.Add(Path)
346 Перебор — for (const FName& Path : RenamedFolders)
348   Вызывает Folders.Folders.Remove(Path)
349   Вызывает OnFolderDelete.Broadcast(LevelModel, Path)
352 Возвращает true
```

<a id="sym-1147965"></a>

## FLevelFolders::DeleteFolder

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 355 · function

```
void FLevelFolders::DeleteFolder(TSharedRef<FLevelModel> LevelModel,FName FolderToDelete)
```

AST · строки 355–366

```
357 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_DeleteFolder", "Delete Folder"));
359 Объявляет — UEditorLevelFolders& Folders = GetOrCreateFoldersForLevel(LevelModel);
360 Если (Folders.Folders.Contains(FolderToDelete))
362   Вызывает Folders.Modify()
363   Вызывает Folders.Folders.Remove(FolderToDelete)
364   Вызывает OnFolderDelete.Broadcast(LevelModel, FolderToDelete)
```

<a id="sym-1147966"></a>

## FLevelFolders::PathIsChildOf

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 368 · function

```
bool FLevelFolders::PathIsChildOf(const FString & InPotentialChild,const FString & InParent)
```

AST · строки 368–374

```
370 Объявляет — const int32 ParentLen = InParent.Len();
371 Возвращает InPotentialChild.Len() > ParentLen && (InPotentialChild[ParentLen] == '/' || InPotentialChild[ParentLen] == '\\') && InPotentialChild.Left(ParentLen) == InParent
```

<a id="sym-1147967"></a>

## FLevelFolders::GetSelectedLevels

Source/Editor/WorldBrowser/Private/LevelFolders.cpp, строка 376 · function

```
FLevelModelList FLevelFolders::GetSelectedLevels(TSharedRef<FLevelCollectionModel> WorldModel,TSharedRef<FLevelModel> LevelModel) const
```

AST · строки 376–390

```
378 Объявляет — FLevelModelList WorldModelSelectedLevels = WorldModel->GetSelectedLevels();
379 Объявляет — FLevelModelList SelectedLevels;
381 Перебор — for (TSharedPtr<FLevelModel> Model : WorldModelSelectedLevels)
383   Если (LevelModel->HasDescendant(Model))
385     Вызывает SelectedLevels.Add(Model)
389 Возвращает SelectedLevels
```

<a id="sym-1147968"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLevelFolderCreate,TSharedPtr<FLevelModel>,FName)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelFolderCreate,TSharedPtr<FLevelModel>,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1147969"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLevelFolderDelete,TSharedPtr<FLevelModel>,FName)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelFolderDelete,TSharedPtr<FLevelModel>,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1147970"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 26 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnLevelFolderMove,TSharedPtr<FLevelModel>,FName,FName)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelFolderMove,TSharedPtr<FLevelModel>,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1147971"></a>

## FLevelFolderProps::FLevelFolderProps

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 35 · function

```
GENERATED_USTRUCT_BODY () FLevelFolderProps::FLevelFolderProps()
```

AST · строки 35–35

```
35 Инициализирует — : bExpanded(true)
35 Пустое тело функции.
```

<a id="sym-1147972"></a>

## operator <<

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 38 · function

```
FArchive & operator <<(FArchive & Ar,FLevelFolderProps & Folder)
```

Границы Ctags · строки 38–41

```
40 Возвращает Ar << Folder.bExpanded
```

<a id="sym-1147973"></a>

## UEditorLevelFolders::Serialize

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 54 · prototype

```
void UEditorLevelFolders::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147945)

<a id="sym-1147974"></a>

## FLevelFolders::FLevelFolders

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 63 · prototype

```
UE_API FLevelFolders::FLevelFolders()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147946)

<a id="sym-1147975"></a>

## FLevelFolders::~FLevelFolders

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 64 · prototype

```
UE_API FLevelFolders::~FLevelFolders()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147947)

<a id="sym-1147976"></a>

## FLevelFolders::AddReferencedObjects

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 69 · prototype

```
UE_API void FLevelFolders::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147948)

Комментарий исходника

```
~ FGCObject
```

<a id="sym-1147977"></a>

## FLevelFolders::GetReferencerName

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 70 · function

```
FString FLevelFolders::GetReferencerName() const
```

AST · строки 70–73

```
72 Возвращает "FLevelFolders"
```

<a id="sym-1147978"></a>

## FLevelFolders::IsAvailable

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 78 · function

```
bool FLevelFolders::IsAvailable()
```

Результат определяет оператор != для левого операнда Singleton и правого операнда nullptr.

AST · строки 78–78

```
78 Возвращает Singleton != nullptr
```

<a id="sym-1147979"></a>

## FLevelFolders::Get

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 81 · prototype

```
UE_API FLevelFolders & FLevelFolders::Get()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147949)

Комментарий исходника

```
Grants access to the singleton object if it's available
```

<a id="sym-1147980"></a>

## FLevelFolders::Init

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 84 · prototype

```
UE_API void FLevelFolders::Init()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147950)

Комментарий исходника

```
Initialize the singleton
```

<a id="sym-1147981"></a>

## FLevelFolders::Cleanup

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 87 · prototype

```
UE_API void FLevelFolders::Cleanup()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147951)

Комментарий исходника

```
Clean up the singleton
```

<a id="sym-1147982"></a>

## FLevelFolders::GetFolderProperties

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 96 · prototype

```
UE_API TMap<FName,FLevelFolderProps> & FLevelFolders::GetFolderProperties(TSharedRef<FLevelModel> LevelModel)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147954)

Комментарий исходника

```
Gets all folder properties for a specified level
```

<a id="sym-1147983"></a>

## FLevelFolders::GetFolderProperties

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 99 · prototype

```
UE_API FLevelFolderProps * FLevelFolders::GetFolderProperties(TSharedRef<FLevelModel> LevelModel,FName InPath)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147955)

Комментарий исходника

```
Gets the folder properties for a specified path within the level
```

<a id="sym-1147984"></a>

## FLevelFolders::GetDefaultFolderName

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 102 · prototype

```
UE_API FName FLevelFolders::GetDefaultFolderName(TSharedRef<FLevelModel> LevelModel,FName ParentPath)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147956)

Комментарий исходника

```
Gets the default folder name for the given path.
```

<a id="sym-1147985"></a>

## FLevelFolders::CreateFolderContainingSelectedLevels

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 105 · prototype

```
UE_API void FLevelFolders::CreateFolderContainingSelectedLevels(TSharedRef<FLevelCollectionModel> WorldModel,TSharedRef<FLevelModel> LevelModel,FName InPath)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147960)

Комментарий исходника

```
Creates a new folder with the given name for the current level selection
```

<a id="sym-1147986"></a>

## FLevelFolders::CreateFolder

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 108 · prototype

```
UE_API void FLevelFolders::CreateFolder(TSharedRef<FLevelModel> LevelModel,FName InPath)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147958)

Комментарий исходника

```
Creates a folder for the level model with the given path name
```

<a id="sym-1147987"></a>

## FLevelFolders::RenameFolder

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 111 · prototype

```
UE_API bool FLevelFolders::RenameFolder(TSharedRef<FLevelModel> LevelModel,FName OldPath,FName NewPath)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147964)

Комментарий исходника

```
Renames a folder. The folder with the old name is removed from the folder props
```

<a id="sym-1147988"></a>

## FLevelFolders::DeleteFolder

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 114 · prototype

```
UE_API void FLevelFolders::DeleteFolder(TSharedRef<FLevelModel> LevelModel,FName FolderToDelete)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147965)

Комментарий исходника

```
Deletes a folder and all saved properties
```

<a id="sym-1147989"></a>

## FLevelFolders::RebuildFolderList

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 117 · prototype

```
UE_API void FLevelFolders::RebuildFolderList(TSharedRef<FLevelModel> LevelModel)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147959)

Комментарий исходника

```
Rebuilds the folder list for the level
```

<a id="sym-1147990"></a>

## FLevelFolders::SaveLevel

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 120 · prototype

```
UE_API void FLevelFolders::SaveLevel(TSharedRef<FLevelModel> LevelModel)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147952)

Комментарий исходника

```
Saves the level model when the world is saved
```

<a id="sym-1147991"></a>

## FLevelFolders::SetSelectedLevelFolderPath

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 125 · prototype

```
UE_API void FLevelFolders::SetSelectedLevelFolderPath(TSharedRef<FLevelCollectionModel> WorldModel,TSharedRef<FLevelModel> LevelModel,FName InPath) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147961)

Комментарий исходника

```
Sets the folder path for the current level selection
```

<a id="sym-1147992"></a>

## FLevelFolders::Housekeeping

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 128 · prototype

```
UE_API void FLevelFolders::Housekeeping()
```

[Разбор связанной реализации](symbols-1148.md#sym-1147953)

Комментарий исходника

```
Remove references to folder arrays for unloaded levels
```

<a id="sym-1147993"></a>

## FLevelFolders::InitializeForLevel

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 131 · prototype

```
UE_API UEditorLevelFolders & FLevelFolders::InitializeForLevel(TSharedRef<FLevelModel> LevelModel)
```

Комментарий исходника

```
Create a folder container for the specified level model
```

<a id="sym-1147994"></a>

## FLevelFolders::PathIsChildOf

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 134 · prototype

```
UE_API bool FLevelFolders::PathIsChildOf(const FString & InPotentialChild,const FString & InParent)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147966)

Комментарий исходника

```
Checks if the supplied path is a descendant of the parent path
```

<a id="sym-1147995"></a>

## FLevelFolders::GetOrCreateFoldersForLevel

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 137 · prototype

```
UE_API UEditorLevelFolders & FLevelFolders::GetOrCreateFoldersForLevel(TSharedRef<FLevelModel> LevelModel)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147957)

Комментарий исходника

```
Gets the folder information for the given level, or creates it if it's not in memory
```

<a id="sym-1147996"></a>

## FLevelFolders::Initialize

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 140 · prototype

```
UE_API UEditorLevelFolders & FLevelFolders::Initialize(TSharedRef<FLevelModel> LevelModel)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147962)

Комментарий исходника

```
Creates new folder information for the level
```

<a id="sym-1147997"></a>

## FLevelFolders::AddFolder

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 143 · prototype

```
UE_API bool FLevelFolders::AddFolder(TSharedRef<FLevelModel> LevelModel,FName InPath)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147963)

Комментарий исходника

```
Adds a folder for the level without triggering any events
```

<a id="sym-1147998"></a>

## FLevelFolders::GetSelectedLevels

Source/Editor/WorldBrowser/Private/LevelFolders.h, строка 146 · prototype

```
UE_API FLevelModelList FLevelFolders::GetSelectedLevels(TSharedRef<FLevelCollectionModel> WorldModel,TSharedRef<FLevelModel> LevelModel) const
```

[Разбор связанной реализации](symbols-1148.md#sym-1147967)

Комментарий исходника

```
Gets the selected levels in the world model
```

<a id="sym-1147999"></a>

## FLevelModel::FLevelModel

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 30 · function

```
FLevelModel::FLevelModel(FLevelCollectionModel & InLevelCollectionModel)
```

AST · строки 30–43

```
31 Инициализирует — : LevelCollectionModel(InLevelCollectionModel) , bSelected(false) , bExpanded(false) , bLoadingLevel(false) , bFilteredOut(false) , LevelTranslationDelta(0,0) , LevelActorsCount(0)
39 Записывает в SimulationStatus значение FSimulationLevelStatus()
41 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
42 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddRaw(this, &FLevelModel::OnAssetRenamed)
```

<a id="sym-1148000"></a>

## FLevelModel::~FLevelModel

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 45 · function

```
FLevelModel::~FLevelModel()
```

AST · строки 45–49

```
47 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
48 Вызывает AssetRegistryModule.Get().OnAssetRenamed().RemoveAll(this)
```

