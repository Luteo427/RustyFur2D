# Записи 326001–327000

[По модулям](README.md) · [Предыдущий том](symbols-0326.md) · [Следующий том](symbols-0328.md)

<a id="sym-326001"></a>

## FShotgridStyle::SetIcon

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.cpp, строка 57 · function

```
void FShotgridStyle::SetIcon(const FString & StyleName,const FString & ResourcePath)
```

AST · строки 57–69

```
59 Объявляет — FSlateStyleSet* Style = ShotgridStyleInstance.Get();
61 Объявляет — FString Name(GetContextName().ToString());
62 Записывает в Name значение Name + "." + StyleName
63 Вызывает Style->Set(*Name, new IMAGE_BRUSH(ResourcePath, Icon40x40))
65 Обновляет Name операцией += с ".Small"
66 Вызывает Style->Set(*Name, new IMAGE_BRUSH(ResourcePath, Icon20x20))
68 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-326002"></a>

## FShotgridStyle::Get

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.cpp, строка 73 · function

```
const ISlateStyle & FShotgridStyle::Get()
```

Границы Ctags · строки 73–77

```
75 Вызывает check(ShotgridStyleInstance)
76 Возвращает *ShotgridStyleInstance
```

<a id="sym-326003"></a>

## FShotgridStyle::Initialize

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.h, строка 14 · prototype

```
void FShotgridStyle::Initialize()
```

[Разбор связанной реализации](symbols-0326.md#sym-325996)

<a id="sym-326004"></a>

## FShotgridStyle::Shutdown

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.h, строка 15 · prototype

```
void FShotgridStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0326.md#sym-325997)

<a id="sym-326005"></a>

## FShotgridStyle::Get

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.h, строка 16 · prototype

```
const ISlateStyle & FShotgridStyle::Get()
```

[Разбор связанной реализации](symbols-0327.md#sym-326002)

<a id="sym-326006"></a>

## FShotgridStyle::GetStyleSetName

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.h, строка 17 · prototype

```
FName FShotgridStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0326.md#sym-325998)

<a id="sym-326007"></a>

## FShotgridStyle::GetContextName

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.h, строка 18 · prototype

```
FName FShotgridStyle::GetContextName()
```

[Разбор связанной реализации](symbols-0326.md#sym-325999)

<a id="sym-326008"></a>

## FShotgridStyle::SetIcon

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.h, строка 21 · prototype

```
void FShotgridStyle::SetIcon(const FString & StyleName,const FString & ResourcePath)
```

[Разбор связанной реализации](symbols-0327.md#sym-326001)

Комментарий исходника

```
Adds an icon (.png in the given ResourcePath) with the given style name to this style set
```

<a id="sym-326009"></a>

## FShotgridStyle::Create

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.h, строка 24 · prototype

```
TUniquePtr<FSlateStyleSet> FShotgridStyle::Create()
```

[Разбор связанной реализации](symbols-0326.md#sym-326000)

<a id="sym-326010"></a>

## UE::Private::Shotgrid::GenerateShotgridMenuContent

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 26 · function

```
void UE::Private::Shotgrid::GenerateShotgridMenuContent(FMenuBuilder & MenuBuilder,const TArray<FAssetData> * SelectedAssets,const TArray<AActor * > * SelectedActors)
```

AST · строки 26–67

```
28 Если (UShotgridEngine* Engine = UShotgridEngine::GetInstance())
30   Вызывает Engine->SetSelection(SelectedAssets, SelectedActors)
33   Объявляет — TArray<FShotgridMenuItem> MenuItems = Engine->GetShotgridMenuItems();
34   Перебор — for (const FShotgridMenuItem& MenuItem : MenuItems)
36     Если (MenuItem.Type == TEXT("context_begin"))
38       Вызывает MenuBuilder.BeginSection(NAME_None, FText::FromString(MenuItem.Title))
40     Иначе
40       Если (MenuItem.Type == TEXT("context_end"))
42         Вызывает MenuBuilder.EndSection()
44       Иначе
44         Если (MenuItem.Type == TEXT("separator"))
46           Вызывает MenuBuilder.AddMenuSeparator()
48         Иначе
51           Объявляет — FString CommandName = MenuItem.Title;
52           Вызывает MenuBuilder.AddMenuEntry( FText::FromString(CommandName), FText::FromString(MenuItem.Description), FSlateIcon(), FExecuteAction::CreateLambda([CommandName]() { if (UShotgridEngine* Engine = UShotgridEngine::GetInstance()) { Engine->ExecuteCommand(CommandName); } }) )
```

<a id="sym-326011"></a>

## UE::Private::Shotgrid::GenerateShotgridMenuContent::__anon322a5ef10102

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 57 · function

```
UE::Private::Shotgrid::GenerateShotgridMenuContent::__anon322a5ef10102()
```

Лямбда AST · строки 57–62

```
56 Захват лямбды — [CommandName]
58 Если (UShotgridEngine* Engine = UShotgridEngine::GetInstance())
60   Вызывает Engine->ExecuteCommand(CommandName)
```

<a id="sym-326012"></a>

## UE::Private::Shotgrid::IsEnabledWithEnvironmentVariable

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 69 · function

```
bool UE::Private::Shotgrid::IsEnabledWithEnvironmentVariable(FString EnvironmentVariableBase)
```

AST · строки 69–98

```
71 Объявляет — const FString EnvBootstrapString = "UE_" + EnvironmentVariableBase + "_BOOTSTRAP";
72 Объявляет — const FString EnvEngine = EnvironmentVariableBase + "_ENGINE";
73 Объявляет — const FString EnvEntityType = EnvironmentVariableBase + "_ENTITY_TYPE";
74 Объявляет — const FString EnvEntityId = EnvironmentVariableBase + "_ENTITY_ID";
75 Объявляет — const FString EnvEnabled = "UE_" + EnvironmentVariableBase + "_ENABLED";
77 Объявляет — bool bIsEnabled = false;
79 Объявляет — FString ShotgridBootstrap = FPlatformMisc::GetEnvironmentVariable(*EnvBootstrapString);
80 Если (!ShotgridBootstrap.IsEmpty() && FPaths::FileExists(ShotgridBootstrap))
84   Объявляет — FString ShotgridEngine = FPlatformMisc::GetEnvironmentVariable(*EnvEngine);
85   Объявляет — FString ShotgridEntityType = FPlatformMisc::GetEnvironmentVariable(*EnvEntityType);
86   Объявляет — FString ShotgridEntityId = FPlatformMisc::GetEnvironmentVariable(*EnvEntityId);
88   Если (ShotgridEngine == TEXT("tk-unreal") && !ShotgridEntityType.IsEmpty() && !ShotgridEntityId.IsEmpty())
90     Записывает в bIsEnabled значение true
93     Объявляет — FString ExecCommand = FString::Printf(TEXT("import os\nos.environ['%s']='True'"), *EnvEnabled);
94     Вызывает IPythonScriptPlugin::Get()->ExecPythonCommand(*ExecCommand)
97 Возвращает bIsEnabled
```

<a id="sym-326013"></a>

## FShotgridMenuEntryImpl::FShotgridMenuEntryImpl

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 104 · function

```
FShotgridMenuEntryImpl::FShotgridMenuEntryImpl()
```

AST · строки 104–119

```
106 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
107 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Shotgrid");
109 Объявляет — const FToolMenuEntry ShotgridComboEntry = FToolMenuEntry::InitComboButton( TEXT("Shotgrid"), FUIAction(), FOnGetContent::CreateRaw(this, &FShotgridMenuEntryImpl::GenerateShotgridToolbarMenu), LOCTEXT("ShotgridCombo_Label", "Flow Production Tracking"), LOCTEXT("ShotgridCombo_Tooltip", "Available Flow Production commands"), FSlateIcon(FShotgridStyle::GetStyleSetName(), "Shotgrid.Logo"));
117 Вызывает Section.AddEntry(ShotgridComboEntry)
```

<a id="sym-326014"></a>

## FShotgridMenuEntryImpl::~FShotgridMenuEntryImpl

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 121 · function

```
FShotgridMenuEntryImpl::~FShotgridMenuEntryImpl()
```

AST · строки 121–127

```
123 Если (!IsEngineExitRequested() && UObjectInitialized())
125   Вызывает UToolMenus::Get()->RemoveSection("LevelEditor.LevelEditorToolBar.User", "Shotgrid")
```

<a id="sym-326015"></a>

## FShotgridMenuEntryImpl::GenerateShotgridToolbarMenu

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 129 · function

```
TSharedRef<SWidget> FShotgridMenuEntryImpl::GenerateShotgridToolbarMenu()
```

AST · строки 129–137

```
131 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
132 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
134 Вызывает UE::Private::Shotgrid::GenerateShotgridMenuContent(MenuBuilder, nullptr, nullptr)
136 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-326016"></a>

## FShotgridUIManagerImpl::Initialize

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 146 · prototype

```
void FShotgridUIManagerImpl::Initialize()
```

[Разбор связанной реализации](symbols-0327.md#sym-326026)

<a id="sym-326017"></a>

## FShotgridUIManagerImpl::Shutdown

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 147 · prototype

```
void FShotgridUIManagerImpl::Shutdown()
```

[Разбор связанной реализации](symbols-0327.md#sym-326027)

<a id="sym-326018"></a>

## FShotgridUIManagerImpl::SetupShotgridContextMenus

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 150 · prototype

```
void FShotgridUIManagerImpl::SetupShotgridContextMenus()
```

[Разбор связанной реализации](symbols-0327.md#sym-326028)

<a id="sym-326019"></a>

## FShotgridUIManagerImpl::RemoveShotgridContextMenus

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 151 · prototype

```
void FShotgridUIManagerImpl::RemoveShotgridContextMenus()
```

[Разбор связанной реализации](symbols-0327.md#sym-326029)

<a id="sym-326020"></a>

## FShotgridUIManagerImpl::FillToolbar

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 153 · prototype

```
void FShotgridUIManagerImpl::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-326021"></a>

## FShotgridUIManagerImpl::GenerateShotgridToolbarMenu

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 154 · prototype

```
TSharedRef<SWidget> FShotgridUIManagerImpl::GenerateShotgridToolbarMenu()
```

Реализация для этой записи пока не установлена.

<a id="sym-326022"></a>

## FShotgridUIManagerImpl::GenerateShotgridAssetContextMenu

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 156 · prototype

```
void FShotgridUIManagerImpl::GenerateShotgridAssetContextMenu(FMenuBuilder & MenuBuilder,TArray<FAssetData> SelectedAssets)
```

[Разбор связанной реализации](symbols-0327.md#sym-326032)

<a id="sym-326023"></a>

## FShotgridUIManagerImpl::GenerateShotgridActorContextMenu

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 157 · prototype

```
void FShotgridUIManagerImpl::GenerateShotgridActorContextMenu(FMenuBuilder & MenuBuilder,TArray<AActor * > SelectedActors)
```

[Разбор связанной реализации](symbols-0327.md#sym-326033)

<a id="sym-326024"></a>

## FShotgridUIManagerImpl::OnExtendLevelEditor

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 160 · prototype

```
TSharedRef<FExtender> FShotgridUIManagerImpl::OnExtendLevelEditor(const TSharedRef<FUICommandList> CommandList,const TArray<AActor * > SelectedActors)
```

[Разбор связанной реализации](symbols-0327.md#sym-326036)

Комментарий исходника

```
Menu extender callbacks
```

<a id="sym-326025"></a>

## FShotgridUIManagerImpl::OnExtendContentBrowserAssetSelectionMenu

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 161 · prototype

```
TSharedRef<FExtender> FShotgridUIManagerImpl::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0327.md#sym-326034)

<a id="sym-326026"></a>

## FShotgridUIManagerImpl::Initialize

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 172 · function

```
void FShotgridUIManagerImpl::Initialize()
```

AST · строки 172–191

```
174 Записывает в bIsShotgridEnabled значение UE::Private::Shotgrid::IsEnabledWithEnvironmentVariable(TEXT("SHOTGUN")) || UE::Private::Shotgrid::IsEnabledWithEnvironmentVariable(TEXT("SHOTGRID"))
177 Если (bIsShotgridEnabled)
179   Вызывает FShotgridStyle::Initialize()
182   Вызывает FShotgridStyle::SetIcon("Logo", "W18_SG_QAT_40x40")
183   Вызывает FShotgridStyle::SetIcon("ContextLogo", "W20_SG_QAT_24x24")
185   Если (!IsRunningCommandlet())
187     Записывает в Toolbar значение MakeUnique<FShotgridMenuEntryImpl>()
189   Вызывает SetupShotgridContextMenus()
```

<a id="sym-326027"></a>

## FShotgridUIManagerImpl::Shutdown

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 193 · function

```
void FShotgridUIManagerImpl::Shutdown()
```

AST · строки 193–202

```
195 Если (bIsShotgridEnabled)
197   Записывает в Toolbar значение {}
198   Вызывает RemoveShotgridContextMenus()
200   Вызывает FShotgridStyle::Shutdown()
```

<a id="sym-326028"></a>

## FShotgridUIManagerImpl::SetupShotgridContextMenus

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 204 · function

```
void FShotgridUIManagerImpl::SetupShotgridContextMenus()
```

AST · строки 204–219

```
207 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(CONTENTBROWSER_MODULE_NAME);
209 Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBAssetMenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
210 Вызывает CBAssetMenuExtenderDelegates.Add(FContentBrowserMenuExtender_SelectedAssets::CreateRaw(this, &FShotgridUIManagerImpl::OnExtendContentBrowserAssetSelectionMenu))
211 Записывает в ContentBrowserAssetExtenderDelegateHandle значение CBAssetMenuExtenderDelegates.Last().GetHandle()
214 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LEVELEDITOR_MODULE_NAME);
216 Объявляет — TArray<FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors>& LevelEditorMenuExtenderDelegates = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
217 Вызывает LevelEditorMenuExtenderDelegates.Add(FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors::CreateRaw(this, &FShotgridUIManagerImpl::OnExtendLevelEditor))
218 Записывает в LevelEditorExtenderDelegateHandle значение LevelEditorMenuExtenderDelegates.Last().GetHandle()
```

<a id="sym-326029"></a>

## FShotgridUIManagerImpl::RemoveShotgridContextMenus

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 221 · function

```
void FShotgridUIManagerImpl::RemoveShotgridContextMenus()
```

AST · строки 221–236

```
223 Если (FModuleManager::Get().IsModuleLoaded(LEVELEDITOR_MODULE_NAME))
225   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LEVELEDITOR_MODULE_NAME);
226   Объявляет — TArray<FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors>& LevelEditorMenuExtenderDelegates = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
227   Вызывает LevelEditorMenuExtenderDelegates.RemoveAll([this](const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate) { return Delegate.GetHandle() == LevelEditorExtenderDelegateHandle; })
230 Если (FModuleManager::Get().IsModuleLoaded(CONTENTBROWSER_MODULE_NAME))
232   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>(CONTENTBROWSER_MODULE_NAME);
233   Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBAssetMenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
234   Вызывает CBAssetMenuExtenderDelegates.RemoveAll([this](const FContentBrowserMenuExtender_SelectedAssets& Delegate) { return Delegate.GetHandle() == ContentBrowserAssetExtenderDelegateHandle; })
```

<a id="sym-326030"></a>

## FShotgridUIManagerImpl::RemoveShotgridContextMenus::__anon322a5ef10202

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 227 · function

```
FShotgridUIManagerImpl::RemoveShotgridContextMenus::__anon322a5ef10202(const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — [this]
227 Возвращает Delegate.GetHandle() == LevelEditorExtenderDelegateHandle
```

<a id="sym-326031"></a>

## FShotgridUIManagerImpl::RemoveShotgridContextMenus::__anon322a5ef10302

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 234 · function

```
FShotgridUIManagerImpl::RemoveShotgridContextMenus::__anon322a5ef10302(const FContentBrowserMenuExtender_SelectedAssets& Delegate)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [this]
234 Возвращает Delegate.GetHandle() == ContentBrowserAssetExtenderDelegateHandle
```

<a id="sym-326032"></a>

## FShotgridUIManagerImpl::GenerateShotgridAssetContextMenu

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 238 · function

```
void FShotgridUIManagerImpl::GenerateShotgridAssetContextMenu(FMenuBuilder & MenuBuilder,TArray<FAssetData> SelectedAssets)
```

Передаёт управление UE::Private::Shotgrid::GenerateShotgridMenuContent с аргументами MenuBuilder, &SelectedAssets, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает UE::Private::Shotgrid::GenerateShotgridMenuContent(MenuBuilder, &SelectedAssets, nullptr)
```

<a id="sym-326033"></a>

## FShotgridUIManagerImpl::GenerateShotgridActorContextMenu

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 243 · function

```
void FShotgridUIManagerImpl::GenerateShotgridActorContextMenu(FMenuBuilder & MenuBuilder,TArray<AActor * > SelectedActors)
```

Передаёт управление UE::Private::Shotgrid::GenerateShotgridMenuContent с аргументами MenuBuilder, nullptr, &SelectedActors. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает UE::Private::Shotgrid::GenerateShotgridMenuContent(MenuBuilder, nullptr, &SelectedActors)
```

<a id="sym-326034"></a>

## FShotgridUIManagerImpl::OnExtendContentBrowserAssetSelectionMenu

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 248 · function

```
TSharedRef<FExtender> FShotgridUIManagerImpl::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 248–270

```
251 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
253 Если (SelectedAssets.Num() > 0)
255   Вызывает Extender->AddMenuExtension("AssetContextReferences", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda( [this, SelectedAssets](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuSeparator(); MenuBuilder.AddSubMenu( LOCTEXT("Shotgrid_ContextMenu", "ShotGrid"), FText(), FNewMenuDelegate::CreateRaw(this, &FShotgridUIManagerImpl::GenerateShotgridAssetContextMenu, SelectedAssets), false, FSlateIcon(FShotgridStyle::GetStyleSetName(), "Shotgrid.ContextLogo") ); }))
269 Возвращает Extender
```

<a id="sym-326035"></a>

## FShotgridUIManagerImpl::OnExtendContentBrowserAssetSelectionMenu::__anon322a5ef10402

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 257 · function

```
FShotgridUIManagerImpl::OnExtendContentBrowserAssetSelectionMenu::__anon322a5ef10402(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 257–266

```
256 Захват лямбды — [this, SelectedAssets]
258 Вызывает MenuBuilder.AddMenuSeparator()
259 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Shotgrid_ContextMenu", "ShotGrid"), FText(), FNewMenuDelegate::CreateRaw(this, &FShotgridUIManagerImpl::GenerateShotgridAssetContextMenu, SelectedAssets), false, FSlateIcon(FShotgridStyle::GetStyleSetName(), "Shotgrid.ContextLogo") )
```

<a id="sym-326036"></a>

## FShotgridUIManagerImpl::OnExtendLevelEditor

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 272 · function

```
TSharedRef<FExtender> FShotgridUIManagerImpl::OnExtendLevelEditor(const TSharedRef<FUICommandList> CommandList,const TArray<AActor * > SelectedActors)
```

AST · строки 272–293

```
275 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
277 Если (SelectedActors.Num() > 0)
279   Вызывает Extender->AddMenuExtension("ActorUETools", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda( [this, SelectedActors](FMenuBuilder& MenuBuilder) { MenuBuilder.AddSubMenu( LOCTEXT("Shotgrid_ContextMenu", "ShotGrid"), FText(), FNewMenuDelegate::CreateRaw(this, &FShotgridUIManagerImpl::GenerateShotgridActorContextMenu, SelectedActors), false, FSlateIcon(FShotgridStyle::GetStyleSetName(), "Shotgrid.ContextLogo") ); }))
292 Возвращает Extender
```

<a id="sym-326037"></a>

## FShotgridUIManagerImpl::OnExtendLevelEditor::__anon322a5ef10502

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 281 · function

```
FShotgridUIManagerImpl::OnExtendLevelEditor::__anon322a5ef10502(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 281–289

```
280 Захват лямбды — [this, SelectedActors]
282 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Shotgrid_ContextMenu", "ShotGrid"), FText(), FNewMenuDelegate::CreateRaw(this, &FShotgridUIManagerImpl::GenerateShotgridActorContextMenu, SelectedActors), false, FSlateIcon(FShotgridStyle::GetStyleSetName(), "Shotgrid.ContextLogo") )
```

<a id="sym-326038"></a>

## FShotgridUIManager::Initialize

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 295 · function

```
void FShotgridUIManager::Initialize()
```

AST · строки 295–302

```
297 Если (!Instance.IsValid())
299   Записывает в Instance значение MakeUnique<FShotgridUIManagerImpl>()
300   Вызывает Instance->Initialize()
```

<a id="sym-326039"></a>

## FShotgridUIManager::Shutdown

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.cpp, строка 304 · function

```
void FShotgridUIManager::Shutdown()
```

AST · строки 304–311

```
306 Если (Instance.IsValid())
308   Вызывает Instance->Shutdown()
309   Вызывает Instance.Reset()
```

<a id="sym-326040"></a>

## FShotgridUIManager::Initialize

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.h, строка 12 · prototype

```
void FShotgridUIManager::Initialize()
```

[Разбор связанной реализации](symbols-0327.md#sym-326038)

<a id="sym-326041"></a>

## FShotgridUIManager::Shutdown

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridUIManager.h, строка 13 · prototype

```
void FShotgridUIManager::Shutdown()
```

[Разбор связанной реализации](symbols-0327.md#sym-326039)

<a id="sym-326042"></a>

## IShotgridModule::Get

Plugins/Experimental/Shotgrid/Source/Shotgrid/Public/IShotgridModule.h, строка 23 · function

```
IShotgridModule & IShotgridModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<IShotgridModule>(SHOTGUN_MODULE_NAME)
```

<a id="sym-326043"></a>

## IShotgridModule::IsAvailable

Plugins/Experimental/Shotgrid/Source/Shotgrid/Public/IShotgridModule.h, строка 33 · function

```
bool IShotgridModule::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded(SHOTGUN_MODULE_NAME)
```

<a id="sym-326044"></a>

## FSimpleHMDPlugin::CreateTrackingSystem

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 20 · prototype

```
TSharedPtr<class IXRTrackingSystem,ESPMode::ThreadSafe> FSimpleHMDPlugin::CreateTrackingSystem()
```

Комментарий исходника

```
IHeadMountedDisplayModule implementation
```

<a id="sym-326045"></a>

## FSimpleHMDPlugin::GetModuleKeyName

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 22 · function

```
FString FSimpleHMDPlugin::GetModuleKeyName() const
```

AST · строки 22–25

```
24 Возвращает FString(TEXT("SimpleHMD"))
```

<a id="sym-326046"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 28 · function

```
IMPLEMENT_MODULE(FSimpleHMDPlugin,SimpleHMD)
```

Границы Ctags · строки 28–39

```
32 Объявляет — auto SimpleHMD = FSceneViewExtensions::NewExtension<FSimpleHMD>();
33 Если ( SimpleHMD->IsInitialized() )
35   Вызывает FGenericCrashContext::SetEngineData(TEXT("XR"), TEXT("XR SimpleHMD"))
36   Возвращает SimpleHMD
38 Возвращает nullptr
```

<a id="sym-326047"></a>

## FSimpleHMD::GetWorldToMetersScale

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 42 · function

```
float FSimpleHMD::GetWorldToMetersScale() const
```

AST · строки 42–45

```
44 Возвращает WorldToMeters
```

<a id="sym-326048"></a>

## FSimpleHMD::IsHMDEnabled

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 51 · function

```
bool FSimpleHMD::IsHMDEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–54

```
53 Возвращает true
```

<a id="sym-326049"></a>

## FSimpleHMD::EnableHMD

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 56 · function

```
void FSimpleHMD::EnableHMD(bool enable)
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-326050"></a>

## FSimpleHMD::GetHMDMonitorInfo

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 60 · function

```
bool FSimpleHMD::GetHMDMonitorInfo(MonitorInfo & MonitorDesc)
```

AST · строки 60–66

```
62 Записывает в MonitorDesc.MonitorName значение ""
63 Записывает в MonitorDesc.MonitorId значение 0
64 Записывает в MonitorDesc.DesktopX значение MonitorDesc.DesktopY = MonitorDesc.ResolutionX = MonitorDesc.ResolutionY = 0
65 Возвращает false
```

<a id="sym-326051"></a>

## FSimpleHMD::GetFieldOfView

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 68 · function

```
void FSimpleHMD::GetFieldOfView(float & OutHFOVInDegrees,float & OutVFOVInDegrees) const
```

AST · строки 68–72

```
70 Записывает в OutHFOVInDegrees значение 0.0f
71 Записывает в OutVFOVInDegrees значение 0.0f
```

<a id="sym-326052"></a>

## FSimpleHMD::EnumerateTrackedDevices

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 74 · function

```
bool FSimpleHMD::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type)
```

AST · строки 74–82

```
76 Если (Type == EXRTrackedDeviceType::Any || Type == EXRTrackedDeviceType::HeadMountedDisplay)
78   Вызывает OutDevices.Add(IXRTrackingSystem::HMDDeviceId)
79   Возвращает true
81 Возвращает false
```

<a id="sym-326053"></a>

## FSimpleHMD::SetInterpupillaryDistance

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 84 · function

```
void FSimpleHMD::SetInterpupillaryDistance(float NewInterpupillaryDistance)
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-326054"></a>

## FSimpleHMD::GetInterpupillaryDistance

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 88 · function

```
float FSimpleHMD::GetInterpupillaryDistance() const
```

AST · строки 88–91

```
90 Возвращает 0.064f
```

<a id="sym-326055"></a>

## FSimpleHMD::GetHMDOrientation

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 93 · function

```
void FSimpleHMD::GetHMDOrientation(FQuat & CurrentOrientation)
```

AST · строки 93–120

```
96 Объявляет — ULocalPlayer* Player = GEngine->GetDebugLocalPlayer();
98 Если (Player != NULL && Player->PlayerController != NULL)
100   Объявляет — FVector RotationRate = Player->PlayerController->GetInputVectorKeyState(EKeys::RotationRate);
102   Объявляет — double CurrentTime = FApp::GetCurrentTime();
103   Объявляет — double DeltaTime = 0.0;
105   Если (LastSensorTime >= 0.0)
107     Записывает в DeltaTime значение CurrentTime - LastSensorTime
110   Записывает в LastSensorTime значение CurrentTime
113   Обновляет RotationRate операцией *= с DeltaTime
114   Обновляет CurrentOrientation операцией *= с FQuat(FRotator(FMath::RadiansToDegrees(-RotationRate.X), FMath::RadiansToDegrees(-RotationRate.Y), FMath::RadiansToDegrees(-RotationRate.Z)))
116 Иначе
118   Записывает в CurrentOrientation значение FQuat(FRotator(0.0f, 0.0f, 0.0f))
```

<a id="sym-326056"></a>

## FSimpleHMD::GetCurrentPose

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 122 · function

```
bool FSimpleHMD::GetCurrentPose(int32 DeviceId,FQuat & CurrentOrientation,FVector & CurrentPosition)
```

AST · строки 122–133

```
124 Если (DeviceId != IXRTrackingSystem::HMDDeviceId)
126   Возвращает false
128 Записывает в CurrentOrientation значение CurHmdOrientation
129 Записывает в CurrentPosition значение FVector(0.0f, 0.0f, 0.0f)
130 Вызывает GetHMDOrientation(CurrentOrientation)
131 Записывает в CurHmdOrientation значение LastHmdOrientation = CurrentOrientation
132 Возвращает true
```

<a id="sym-326057"></a>

## FSimpleHMD::IsChromaAbCorrectionEnabled

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 135 · function

```
bool FSimpleHMD::IsChromaAbCorrectionEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–138

```
137 Возвращает false
```

<a id="sym-326058"></a>

## FSimpleHMD::ResetOrientationAndPosition

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 140 · function

```
void FSimpleHMD::ResetOrientationAndPosition(float yaw)
```

AST · строки 140–144

```
142 Вызывает ResetOrientation(yaw)
143 Вызывает ResetPosition()
```

<a id="sym-326059"></a>

## FSimpleHMD::ResetOrientation

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 146 · function

```
void FSimpleHMD::ResetOrientation(float Yaw)
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-326060"></a>

## FSimpleHMD::ResetPosition

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 150 · function

```
void FSimpleHMD::ResetPosition()
```

AST · строки 150–152

```
151 Пустое тело функции.
```

<a id="sym-326061"></a>

## FSimpleHMD::SetBaseRotation

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 154 · function

```
void FSimpleHMD::SetBaseRotation(const FRotator & BaseRot)
```

AST · строки 154–156

```
155 Пустое тело функции.
```

<a id="sym-326062"></a>

## FSimpleHMD::GetBaseRotation

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 158 · function

```
FRotator FSimpleHMD::GetBaseRotation() const
```

AST · строки 158–161

```
160 Возвращает FRotator::ZeroRotator
```

<a id="sym-326063"></a>

## FSimpleHMD::SetBaseOrientation

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 163 · function

```
void FSimpleHMD::SetBaseOrientation(const FQuat & BaseOrient)
```

AST · строки 163–165

```
164 Пустое тело функции.
```

<a id="sym-326064"></a>

## FSimpleHMD::GetBaseOrientation

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 167 · function

```
FQuat FSimpleHMD::GetBaseOrientation() const
```

AST · строки 167–170

```
169 Возвращает FQuat::Identity
```

<a id="sym-326065"></a>

## FSimpleHMD::DrawDistortionMesh_RenderThread

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 172 · function

```
void FSimpleHMD::DrawDistortionMesh_RenderThread(struct FHeadMountedDisplayPassContext & Context,const FIntPoint & TextureSize)
```

AST · строки 172–214

```
174 Объявляет — float ClipSpaceQuadZ = 0.0f;
175 Объявляет — FMatrix QuadTexTransform = FMatrix::Identity;
176 Объявляет — FMatrix QuadPosTransform = FMatrix::Identity;
177 Объявляет — const FSceneView& View = Context.View;
178 Объявляет — const FIntRect SrcRect = View.UnscaledViewRect;
180 Объявляет — FRHICommandListImmediate& RHICmdList = Context.RHICmdList;
181 Объявляет — const FSceneViewFamily& ViewFamily = *(View.Family);
182 Объявляет — FIntPoint ViewportSize = ViewFamily.RenderTarget->GetSizeXY();
183 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, ViewportSize.X, ViewportSize.Y, 1.0f)
185 Объявляет — static const uint32 NumVerts = 4;
186 Объявляет — static const uint32 NumTris = 2;
188 Объявляет — static const FDistortionVertex MeshVerts[][NumVerts] = { { // left eye { FVector2f(-0.9f, -0.9f), FVector2f(0.0f, 1.0f), FVector2f(0.0f, 1.0f), FVector2f(0.0f, 1.0f), 1.0f, 0.0f }, { FVector2f(-0.1f, -0.9f), FVector2f(0.5f, 1.0f), FVector2f(0.5f, 1.0f), FVector2f(0.5f, 1.0f), 1.0f, 0.0f }, { FVector2f(-0.1f, 0.9f), FVector2f(0.5f, 0.0f), FVector2f(0.5f, 0.0f), FVector2f(0.5f, 0.0f), 1.0f, 0.0f }, { FVector2f(-0.9f, 0.9f), FVector2f(0.0f, 0.0f), FVector2f(0.0f, 0.0f), FVector2f(0.0f, 0.0f), 1.0f, 0.0f }, }, { // right eye { FVector2f(0.1f, -0.9f), FVector2f(0.5f, 1.0f), FVector2f(0.5f, 1.0f), FVector2f(0.5f, 1.0f), 1.0f, 0.0f }, { FVector2f(0.9f, -0.9f), FVector2f(1.0f, 1.0f), FVector2f(1.0f, 1.0f), FVector2f(1.0f, 1.0f), 1.0f, 0.0f }, { FVector2f(0.9f, 0.9f), FVector2f(1.0f, 0.0f), FVector2f(1.0f, 0.0f), FVector2f(1.0f, 0.0f), 1.0f, 0.0f }, { FVector2f(0.1f, 0.9f), FVector2f(0.5f, 0.0f), FVector2f(0.5f, 0.0f), FVector2f(0.5f, 0.0f), 1.0f, 0.0f }, } };
204 Объявляет — static const uint16 Indices[] = { 0, 1, 2, 0, 2, 3 };
206 Объявляет — FBufferRHIRef VertexBufferRHI = UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("FSimpleHMD"), EBufferUsageFlags::Volatile, MakeConstArrayView(MeshVerts[View.StereoViewIndex]));
207 Объявляет — FBufferRHIRef IndexBufferRHI = UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FSimpleHMD"), EBufferUsageFlags::Volatile, MakeConstArrayView(Indices));
209 Вызывает RHICmdList.SetStreamSource(0, VertexBufferRHI, 0)
210 Вызывает RHICmdList.DrawIndexedPrimitive(IndexBufferRHI, 0, 0, NumVerts, 0, NumTris, 1)
212 Вызывает IndexBufferRHI.SafeRelease()
213 Вызывает VertexBufferRHI.SafeRelease()
```

<a id="sym-326066"></a>

## FSimpleHMD::IsStereoEnabled

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 216 · function

```
bool FSimpleHMD::IsStereoEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 216–219

```
218 Возвращает true
```

<a id="sym-326067"></a>

## FSimpleHMD::EnableStereo

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 221 · function

```
bool FSimpleHMD::EnableStereo(bool stereo)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–224

```
223 Возвращает true
```

<a id="sym-326068"></a>

## FSimpleHMD::AdjustViewRect

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 226 · function

```
void FSimpleHMD::AdjustViewRect(int32 ViewIndex,int32 & X,int32 & Y,uint32 & SizeX,uint32 & SizeY) const
```

AST · строки 226–230

```
228 Записывает в SizeX значение SizeX / 2
229 Обновляет X операцией += с SizeX * ViewIndex
```

<a id="sym-326069"></a>

## FSimpleHMD::CalculateStereoViewOffset

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 232 · function

```
void FSimpleHMD::CalculateStereoViewOffset(const int32 ViewIndex,FRotator & ViewRotation,const float InWorldToMeters,FVector & ViewLocation)
```

AST · строки 232–240

```
234 Если ( ViewIndex != INDEX_NONE)
236   Объявляет — float EyeOffset = 3.20000005f;
237   Объявляет — const float PassOffset = (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? EyeOffset : -EyeOffset;
238   Обновляет ViewLocation операцией += с ViewRotation.Quaternion().RotateVector(FVector(0,PassOffset,0))
```

<a id="sym-326070"></a>

## FSimpleHMD::GetStereoProjectionMatrix

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 242 · function

```
FMatrix FSimpleHMD::GetStereoProjectionMatrix(const int32 ViewIndex) const
```

AST · строки 242–261

```
244 Объявляет — const float ProjectionCenterOffset = 0.151976421f;
245 Объявляет — const float PassProjectionOffset = (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? ProjectionCenterOffset : -ProjectionCenterOffset;
247 Объявляет — const float HalfFov = 2.19686294f / 2.f;
248 Объявляет — const float InWidth = 640.f;
249 Объявляет — const float InHeight = 480.f;
250 Объявляет — const float XS = 1.0f / tan(HalfFov);
251 Объявляет — const float YS = InWidth / tan(HalfFov) / InHeight;
253 Объявляет — const float InNearZ = GNearClippingPlane;
254 Возвращает FMatrix( FPlane(XS, 0.0f, 0.0f, 0.0f), FPlane(0.0f, YS, 0.0f, 0.0f), FPlane(0.0f, 0.0f, 0.0f, 1.0f), FPlane(0.0f, 0.0f, InNearZ, 0.0f)) * FTranslationMatrix(FVector(PassProjectionOffset,0,0))
```

<a id="sym-326071"></a>

## FSimpleHMD::GetEyeRenderParams_RenderThread

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 263 · function

```
void FSimpleHMD::GetEyeRenderParams_RenderThread(const FHeadMountedDisplayPassContext & Context,FVector2D & EyeToSrcUVScaleValue,FVector2D & EyeToSrcUVOffsetValue) const
```

AST · строки 263–267

```
265 Записывает в EyeToSrcUVOffsetValue значение FVector2D::ZeroVector
266 Записывает в EyeToSrcUVScaleValue значение FVector2D(1.0f, 1.0f)
```

<a id="sym-326072"></a>

## FSimpleHMD::SetupViewFamily

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 270 · function

```
void FSimpleHMD::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 270–280

```
272 Записывает в InViewFamily.EngineShowFlags.MotionBlur значение 0
273 Записывает в InViewFamily.EngineShowFlags.HMDDistortion значение true
274 Записывает в InViewFamily.EngineShowFlags.StereoRendering значение IsStereoEnabled()
276 Если (UWorld* World = GWorld)
278   Записывает в WorldToMeters значение World->GetWorldSettings()->WorldToMeters
```

<a id="sym-326073"></a>

## FSimpleHMD::SetupView

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 282 · function

```
void FSimpleHMD::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 282–286

```
284 Записывает в InView.BaseHmdOrientation значение FQuat(FRotator(0.0f,0.0f,0.0f))
285 Записывает в InView.BaseHmdLocation значение FVector(0.f)
```

<a id="sym-326074"></a>

## FSimpleHMD::FSimpleHMD

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 288 · function

```
FSimpleHMD::FSimpleHMD(const FAutoRegister & AutoRegister)
```

AST · строки 288–298

```
288 Инициализирует — : FHeadMountedDisplayBase(nullptr), FHMDSceneViewExtension(AutoRegister), CurHmdOrientation(FQuat::Identity), LastHmdOrientation(FQuat::Identity), DeltaControlRotation(FRotator::ZeroRotator), DeltaControlOrientation(FQuat::Identity), LastSensorTime(-1.0), WorldToMeters(100.0f)
297 Пустое тело функции.
```

<a id="sym-326075"></a>

## FSimpleHMD::~FSimpleHMD

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 300 · function

```
FSimpleHMD::~FSimpleHMD()
```

AST · строки 300–302

```
301 Пустое тело функции.
```

<a id="sym-326076"></a>

## FSimpleHMD::IsInitialized

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.cpp, строка 304 · function

```
bool FSimpleHMD::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 304–307

```
306 Возвращает true
```

<a id="sym-326077"></a>

## FSimpleHMD::GetSystemName

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 20 · function

```
FName FSimpleHMD::GetSystemName() const
```

AST · строки 20–24

```
22 Объявляет — static FName DefaultName(TEXT("SimpleHMD"));
23 Возвращает DefaultName
```

<a id="sym-326078"></a>

## FSimpleHMD::GetXRSystemFlags

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 26 · function

```
int32 FSimpleHMD::GetXRSystemFlags() const
```

AST · строки 26–29

```
28 Возвращает EXRSystemFlags::IsHeadMounted
```

<a id="sym-326079"></a>

## FSimpleHMD::EnumerateTrackedDevices

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 31 · prototype

```
bool FSimpleHMD::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type=EXRTrackedDeviceType::Any)
```

[Разбор связанной реализации](symbols-0327.md#sym-326052)

<a id="sym-326080"></a>

## FSimpleHMD::SetInterpupillaryDistance

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 33 · prototype

```
void FSimpleHMD::SetInterpupillaryDistance(float NewInterpupillaryDistance)
```

[Разбор связанной реализации](symbols-0327.md#sym-326053)

<a id="sym-326081"></a>

## FSimpleHMD::GetInterpupillaryDistance

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 34 · prototype

```
float FSimpleHMD::GetInterpupillaryDistance() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326054)

<a id="sym-326082"></a>

## FSimpleHMD::ResetOrientationAndPosition

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 36 · prototype

```
void FSimpleHMD::ResetOrientationAndPosition(float yaw=0.f)
```

[Разбор связанной реализации](symbols-0327.md#sym-326058)

<a id="sym-326083"></a>

## FSimpleHMD::ResetOrientation

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 37 · prototype

```
void FSimpleHMD::ResetOrientation(float Yaw=0.f)
```

[Разбор связанной реализации](symbols-0327.md#sym-326059)

<a id="sym-326084"></a>

## FSimpleHMD::ResetPosition

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 38 · prototype

```
void FSimpleHMD::ResetPosition()
```

[Разбор связанной реализации](symbols-0327.md#sym-326060)

<a id="sym-326085"></a>

## FSimpleHMD::GetCurrentPose

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 40 · prototype

```
bool FSimpleHMD::GetCurrentPose(int32 DeviceId,FQuat & CurrentOrientation,FVector & CurrentPosition)
```

[Разбор связанной реализации](symbols-0327.md#sym-326056)

<a id="sym-326086"></a>

## FSimpleHMD::SetBaseRotation

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 41 · prototype

```
void FSimpleHMD::SetBaseRotation(const FRotator & BaseRot)
```

[Разбор связанной реализации](symbols-0327.md#sym-326061)

<a id="sym-326087"></a>

## FSimpleHMD::GetBaseRotation

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 42 · prototype

```
FRotator FSimpleHMD::GetBaseRotation() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326062)

<a id="sym-326088"></a>

## FSimpleHMD::SetBaseOrientation

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 44 · prototype

```
void FSimpleHMD::SetBaseOrientation(const FQuat & BaseOrient)
```

[Разбор связанной реализации](symbols-0327.md#sym-326063)

<a id="sym-326089"></a>

## FSimpleHMD::GetBaseOrientation

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 45 · prototype

```
FQuat FSimpleHMD::GetBaseOrientation() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326064)

<a id="sym-326090"></a>

## FSimpleHMD::GetHMDDevice

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 47 · function

```
class:IHeadMountedDisplay * FSimpleHMD::GetHMDDevice()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 47–50

```
49 Возвращает this
```

<a id="sym-326091"></a>

## FSimpleHMD::GetStereoRenderingDevice

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 52 · function

```
class:TSharedPtr FSimpleHMD::GetStereoRenderingDevice()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает SharedThis(this)
```

<a id="sym-326092"></a>

## FSimpleHMD::GetWorldToMetersScale

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 59 · prototype

```
float FSimpleHMD::GetWorldToMetersScale() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326047)

Комментарий исходника

```
FXRTrackingSystemBase protected interface
```

<a id="sym-326093"></a>

## FSimpleHMD::IsHMDConnected

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 63 · function

```
bool FSimpleHMD::IsHMDConnected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-326094"></a>

## FSimpleHMD::IsHMDEnabled

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 64 · prototype

```
bool FSimpleHMD::IsHMDEnabled() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326048)

<a id="sym-326095"></a>

## FSimpleHMD::EnableHMD

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 65 · prototype

```
void FSimpleHMD::EnableHMD(bool allow=true)
```

[Разбор связанной реализации](symbols-0327.md#sym-326049)

<a id="sym-326096"></a>

## FSimpleHMD::GetHMDMonitorInfo

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 66 · prototype

```
bool FSimpleHMD::GetHMDMonitorInfo(MonitorInfo &)
```

[Разбор связанной реализации](symbols-0327.md#sym-326050)

<a id="sym-326097"></a>

## FSimpleHMD::GetFieldOfView

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 67 · prototype

```
void FSimpleHMD::GetFieldOfView(float & OutHFOVInDegrees,float & OutVFOVInDegrees) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326051)

<a id="sym-326098"></a>

## FSimpleHMD::IsChromaAbCorrectionEnabled

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 68 · prototype

```
bool FSimpleHMD::IsChromaAbCorrectionEnabled() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326057)

<a id="sym-326099"></a>

## FSimpleHMD::DrawDistortionMesh_RenderThread

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 69 · prototype

```
void FSimpleHMD::DrawDistortionMesh_RenderThread(struct FHeadMountedDisplayPassContext & Context,const FIntPoint & TextureSize)
```

[Разбор связанной реализации](symbols-0327.md#sym-326065)

<a id="sym-326100"></a>

## FSimpleHMD::IsStereoEnabled

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 72 · prototype

```
bool FSimpleHMD::IsStereoEnabled() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326066)

Комментарий исходника

```
IStereoRendering interface
```

<a id="sym-326101"></a>

## FSimpleHMD::EnableStereo

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 73 · prototype

```
bool FSimpleHMD::EnableStereo(bool stereo=true)
```

[Разбор связанной реализации](symbols-0327.md#sym-326067)

<a id="sym-326102"></a>

## FSimpleHMD::AdjustViewRect

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 74 · prototype

```
void FSimpleHMD::AdjustViewRect(int32 ViewIndex,int32 & X,int32 & Y,uint32 & SizeX,uint32 & SizeY) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326068)

<a id="sym-326103"></a>

## FSimpleHMD::CalculateStereoViewOffset

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 75 · prototype

```
void FSimpleHMD::CalculateStereoViewOffset(const int32 ViewIndex,FRotator & ViewRotation,const float InWorldToMeters,FVector & ViewLocation)
```

[Разбор связанной реализации](symbols-0327.md#sym-326069)

<a id="sym-326104"></a>

## FSimpleHMD::GetStereoProjectionMatrix

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 77 · prototype

```
FMatrix FSimpleHMD::GetStereoProjectionMatrix(const int32 ViewIndex) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326070)

<a id="sym-326105"></a>

## FSimpleHMD::GetEyeRenderParams_RenderThread

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 78 · prototype

```
void FSimpleHMD::GetEyeRenderParams_RenderThread(const struct FHeadMountedDisplayPassContext & Context,FVector2D & EyeToSrcUVScaleValue,FVector2D & EyeToSrcUVOffsetValue) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326071)

<a id="sym-326106"></a>

## FSimpleHMD::SetupViewFamily

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 81 · prototype

```
void FSimpleHMD::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0327.md#sym-326072)

Комментарий исходника

```
ISceneViewExtension interface
```

<a id="sym-326107"></a>

## FSimpleHMD::SetupView

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 82 · prototype

```
void FSimpleHMD::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0327.md#sym-326073)

<a id="sym-326108"></a>

## FSimpleHMD::FSimpleHMD

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 86 · prototype

```
FSimpleHMD::FSimpleHMD(const FAutoRegister &)
```

[Разбор связанной реализации](symbols-0327.md#sym-326074)

Комментарий исходника

```
Constructor
```

<a id="sym-326109"></a>

## FSimpleHMD::~FSimpleHMD

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 89 · prototype

```
FSimpleHMD::~FSimpleHMD()
```

[Разбор связанной реализации](symbols-0327.md#sym-326075)

Комментарий исходника

```
Destructor
```

<a id="sym-326110"></a>

## FSimpleHMD::IsInitialized

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 92 · prototype

```
bool FSimpleHMD::IsInitialized() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326076)

Комментарий исходника

```
@return	True if the HMD was initialized OK
```

<a id="sym-326111"></a>

## FSimpleHMD::GetHMDOrientation

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Private/SimpleHMD.h, строка 105 · prototype

```
void FSimpleHMD::GetHMDOrientation(FQuat & CurrentOrientation)
```

[Разбор связанной реализации](symbols-0327.md#sym-326055)

<a id="sym-326112"></a>

## ISimpleHMDPlugin::Get

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Public/ISimpleHMDPlugin.h, строка 24 · function

```
ISimpleHMDPlugin & ISimpleHMDPlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< ISimpleHMDPlugin >( "SimpleHMD" )
```

<a id="sym-326113"></a>

## ISimpleHMDPlugin::IsAvailable

Plugins/Experimental/SimpleHMD/Source/SimpleHMD/Public/ISimpleHMDPlugin.h, строка 34 · function

```
bool ISimpleHMDPlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "SimpleHMD" )
```

<a id="sym-326114"></a>

## FQuadricSkeletalMeshReduction::FQuadricSkeletalMeshReduction

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 31 · function

```
FQuadricSkeletalMeshReduction::FQuadricSkeletalMeshReduction()
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-326115"></a>

## FQuadricSkeletalMeshReduction::~FQuadricSkeletalMeshReduction

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 34 · function

```
FQuadricSkeletalMeshReduction::~FQuadricSkeletalMeshReduction()
```

AST · строки 34–35

```
35 Пустое тело функции.
```

<a id="sym-326116"></a>

## FQuadricSkeletalMeshReduction::GetVersionString

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 37 · function

```
const FString & FQuadricSkeletalMeshReduction::GetVersionString() const
```

Границы Ctags · строки 37–44

```
42 Объявляет — static FString Version = TEXT("QuadricSkeletalMeshReduction_V0.1");
43 Возвращает Version
```

<a id="sym-326117"></a>

## FQuadricSkeletalMeshReduction::IsSupported

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 49 · function

```
bool FQuadricSkeletalMeshReduction::IsSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-326118"></a>

## FQuadricSkeletalMeshReduction::IsReductionActive

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 54 · function

```
bool FQuadricSkeletalMeshReduction::IsReductionActive(const struct FMeshReductionSettings & ReductionSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-326119"></a>

## FQuadricSkeletalMeshReduction::IsReductionActive

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 59 · function

```
bool FQuadricSkeletalMeshReduction::IsReductionActive(const struct FMeshReductionSettings & ReductionSettings,uint32 NumVertices,uint32 NumTriangles) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–62

```
61 Возвращает false
```

<a id="sym-326120"></a>

## FQuadricSkeletalMeshReduction::IsReductionActive

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 64 · function

```
bool FQuadricSkeletalMeshReduction::IsReductionActive(const FSkeletalMeshOptimizationSettings & ReductionSettings) const
```

Возвращает результат IsReductionActive с аргументами ReductionSettings, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает IsReductionActive(ReductionSettings, 0, 0)
```

<a id="sym-326121"></a>

## FQuadricSkeletalMeshReduction::IsReductionActive

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 69 · function

```
bool FQuadricSkeletalMeshReduction::IsReductionActive(const struct FSkeletalMeshOptimizationSettings & ReductionSettings,uint32 NumVertices,uint32 NumTriangles) const
```

AST · строки 69–103

```
71 Объявляет — float Threshold_One = (1.0f - KINDA_SMALL_NUMBER);
72 Объявляет — float Threshold_Zero = (0.0f + KINDA_SMALL_NUMBER);
73 Выбор ветви — switch (ReductionSettings.TerminationCriterion)
75   Ветка SkeletalMeshTerminationCriterion::SMTC_NumOfTriangles
77     Возвращает ReductionSettings.NumOfTrianglesPercentage < Threshold_One || ReductionSettings.MaxNumOfTrianglesPercentage < NumTriangles
79   Ветка SkeletalMeshTerminationCriterion::SMTC_NumOfVerts
81     Возвращает ReductionSettings.NumOfVertPercentage < Threshold_One || ReductionSettings.MaxNumOfVertsPercentage < NumVertices
83   Ветка SkeletalMeshTerminationCriterion::SMTC_TriangleOrVert
85     Возвращает ReductionSettings.NumOfTrianglesPercentage < Threshold_One || ReductionSettings.NumOfVertPercentage < Threshold_One
88   Ветка SkeletalMeshTerminationCriterion::SMTC_AbsNumOfVerts
90     Возвращает ReductionSettings.MaxNumOfVerts < NumVertices
92   Ветка SkeletalMeshTerminationCriterion::SMTC_AbsNumOfTriangles
94     Возвращает ReductionSettings.MaxNumOfTriangles < NumTriangles
96   Ветка SkeletalMeshTerminationCriterion::SMTC_AbsTriangleOrVert
98     Возвращает ReductionSettings.MaxNumOfVerts < NumVertices || ReductionSettings.MaxNumOfTriangles < NumTriangles
102 Возвращает false
```

<a id="sym-326122"></a>

## FQuadricSkeletalMeshReduction::ReduceSkeletalMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 109 · prototype

```
bool FQuadricSkeletalMeshReduction::ReduceSkeletalMesh(class USkeletalMesh * SkeletalMesh,int32 LODIndex,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0327.md#sym-326148)

Комментарий исходника

```
Reduces the provided skeletal mesh.
@returns true if reduction was successful.
```

<a id="sym-326123"></a>

## FQuadricSkeletalMeshReduction::ReduceMeshDescription

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 122 · function

```
void FQuadricSkeletalMeshReduction::ReduceMeshDescription(FMeshDescription & OutReducedMesh,float & OutMaxDeviation,const FMeshDescription & InMesh,const FOverlappingCorners & InOverlappingCorners,const struct FMeshReductionSettings & ReductionSettings)
```

Границы Ctags · строки 122–127

```
127 Пустое тело функции.
```

<a id="sym-326124"></a>

## FQuadricSkeletalMeshReduction::ReduceSkeletalMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 163 · prototype

```
bool FQuadricSkeletalMeshReduction::ReduceSkeletalMesh(USkeletalMesh & SkeletalMesh,FSkeletalMeshModel & SkeletalMeshModel,int32 LODIndex,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326169)

Комментарий исходника

```
Reduce the skeletal mesh
 @param SkeletalMesh      - the mesh to be reduced.
 @param SkeletalMeshModel - the Model that belongs to the skeletal mesh, i.e. SkeletalMesh->GetImportedModel();
 @param LODIndex          - target index for the LOD
```

<a id="sym-326125"></a>

## FQuadricSkeletalMeshReduction::ReduceSkeletalLODModel

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 178 · prototype

```
bool FQuadricSkeletalMeshReduction::ReduceSkeletalLODModel(const FSkeletalMeshLODModel & SrcLODModel,FSkeletalMeshLODModel & OutLODModel,const FString & SkeletalMeshName,const FBoxSphereBounds & Bounds,const FReferenceSkeleton & RefSkeleton,FSkeletalMeshOptimizationSettings Settings,const FPrioritizedFeatures & PrioritizedFeatures,const TArray<FMatrix> & BoneMatrices,const int32 LODIndex,const bool bReducingSourceModel,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326167)

Комментарий исходника

```
Reduce the skeletal mesh
 @param SrcLODModel       - Input mesh for simplification
 @param OutLODModel       - The result of simplification
 @param SkeletalMeshName  - Name of the skeletal mesh
 @param Bounds            - The bounds of the source geometry - can be used in computing simplification error threshold
 @param RefSkeleton       - The reference skeleton
 @param Settings          - Settings that control the reduction
 @param ImportantBones    - Bones and associated weight ( inhibit edge collapse of verts that rely on these bones)
 @param BoneMatrices      - Used to pose the mesh.
 @param LODIndex          - Target LOD index
```

<a id="sym-326126"></a>

## FQuadricSkeletalMeshReduction::RemoveMeshSection

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 195 · prototype

```
bool FQuadricSkeletalMeshReduction::RemoveMeshSection(FSkeletalMeshLODModel & Model,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326149)

Комментарий исходника

```
Remove the specified section from the mesh.
@param Model        - the model from which we remove the section
@param SectionIndex - the number of the section to remove
```

<a id="sym-326127"></a>

## FQuadricSkeletalMeshReduction::ConvertToFSkinnedSkeletalMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 207 · prototype

```
void FQuadricSkeletalMeshReduction::ConvertToFSkinnedSkeletalMesh(const FSkeletalMeshLODModel & SrcLODModel,const TArray<FMatrix> & BoneMatrices,const int32 LODIndex,SkeletalSimplifier::FSkinnedSkeletalMesh & OutSkinnedMesh,const FString & SkeletalMeshName,TArray<FVertexAttributeInfo> & VertexAttributeInfos,TArray<int32> * VertToSectionMap=nullptr) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326150)

Комментарий исходника

```
Generate a representation of the skined mesh in pose prescribed by Bone Weights and Matrices with attribute data on the verts for simplification
@param SrcLODModel    - the original model
@param BoneMatrices   - define the configuration of the model
@param LODIndex       - target index for the result.
@param OutSkinnedMesh - the posed mesh
@param VertexAttributeInfos The vertex attribute information from the original and how it is packed in the skinned mesh.
@param VerToSectionMap - if provided, on return this array will allow VertexID to SectionID lookup
```

<a id="sym-326128"></a>

## FQuadricSkeletalMeshReduction::ConvertToFSkeletalMeshLODModel

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 225 · prototype

```
void FQuadricSkeletalMeshReduction::ConvertToFSkeletalMeshLODModel(const FString & SkeletalMeshName,const int32 MaxBonesPerVert,const FSkeletalMeshLODModel & SrcLODModel,const SkeletalSimplifier::FSkinnedSkeletalMesh & SkinnedMesh,const FReferenceSkeleton & RefSkeleton,const TArray<FVertexAttributeInfo> & VertexAttributeInfos,FSkeletalMeshLODModel & NewModel,const bool bReducingSourceModel,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326166)

Комментарий исходника

```
Generate a SkeletalMeshLODModel from a SkinnedSkeletalMesh and ReferenceSkeleton
@param SkeletalMeshName - Name of the skeletal mesh
@param MaxBonesPerVert - Maximum number of bones per vert in the resulting LODModel.
@param SrcLODModel     - Reference model - provided in case some closest per-vertex data needs to be transfered (e.g. alternate weights) 
@param SkinnedMesh     - the source mesh
@param RefSkeleton    - reference skeleton
@param VertexAttributeInfos The vertex attribute information from the original and how it is packed in the skinned mesh.
@param NewModel       - resulting MeshLODModel
```

<a id="sym-326129"></a>

## FQuadricSkeletalMeshReduction::AddSourceModelInfluences

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 241 · prototype

```
void FQuadricSkeletalMeshReduction::AddSourceModelInfluences(const FSkeletalMeshLODModel & SrcLODModel,const SkeletalSimplifier::FSkinnedSkeletalMesh & SkinnedMesh,FSkeletalMeshLODModel & LODModel,const FString & SkeletalMeshName) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326164)

Комментарий исходника

```
Add the SourceModelInflunces to the LODModel in the case that alternate weights exists.
@param SrcLODModel       - reference LODModel that holds the Src WeightOverrideData
@param SkinnedMesh       - the source mesh, already used to generate the UpdatedModel
@param LODModel          - Updated MeshLODModel
```

<a id="sym-326130"></a>

## FQuadricSkeletalMeshReduction::UpdateAlternateWeights

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 251 · prototype

```
void FQuadricSkeletalMeshReduction::UpdateAlternateWeights(const int32 MaxBonesPerVertex,FSkeletalMeshLODModel & LODModel) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326165)

Комментарий исходника

```
Updates the alternate weights that correspond to the soft vertices
@param MaxBonesPerVert   - Limits the number of bones with non-zero weights on each vert.
@param LODModel          - Updated MeshLODModel
```

<a id="sym-326131"></a>

## FQuadricSkeletalMeshReduction::SimplifyMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 259 · prototype

```
float FQuadricSkeletalMeshReduction::SimplifyMesh(const FSkeletalMeshOptimizationSettings & Settings,const FBoxSphereBounds & Bounds,SkeletalSimplifier::FSkinnedSkeletalMesh & InOutSkinnedMesh) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326158)

Комментарий исходника

```
Simplify the mesh
@param Settings         - the settings that control the simplifier
@param Bounds           - the radius of the source mesh
@param InOutSkinnedMesh - the skinned mesh
```

<a id="sym-326132"></a>

## FQuadricSkeletalMeshReduction::ExtractFSkeletalData

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 270 · prototype

```
void FQuadricSkeletalMeshReduction::ExtractFSkeletalData(const SkeletalSimplifier::FSkinnedSkeletalMesh & SkinnedMesh,FSkeletalMeshData & SkeletalMeshData) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326159)

Комментарий исходника

```
Extract data in SOA form needed for the MeshUtilities.BuildSkeletalMesh
to build the new skeletal mesh.
@param SkinnedMesh      -  input format for the mesh
@param SkeletalMeshData - struct of array format needed for the mesh utilities
```

<a id="sym-326133"></a>

## FQuadricSkeletalMeshReduction::ComputeUVBounds

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 278 · prototype

```
void FQuadricSkeletalMeshReduction::ComputeUVBounds(const SkeletalSimplifier::FSkinnedSkeletalMesh & Mesh,FVector2f (& UVBounds)[2* SkeletalSimplifier::MeshVertType::BasicAttrContainerType::NumUVs]) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326156)

Комментарий исходника

```
Compute the UVBounds for the each channel on the mesh
@param Mesh     - Input mesh
@param UVBounds - Resulting UV bounds
```

<a id="sym-326134"></a>

## FQuadricSkeletalMeshReduction::ClampUVBounds

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 286 · prototype

```
void FQuadricSkeletalMeshReduction::ClampUVBounds(const FVector2f (& UVBounds)[2* SkeletalSimplifier::MeshVertType::BasicAttrContainerType::NumUVs],SkeletalSimplifier::FSkinnedSkeletalMesh & Mesh) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326157)

Комментарий исходника

```
Clamp the UVs on the mesh
@param UVBounds - per channel bounds for UVs
@param Mesh     - Mesh to update.
```

<a id="sym-326135"></a>

## FQuadricSkeletalMeshReduction::TrimBonesPerVert

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 295 · prototype

```
void FQuadricSkeletalMeshReduction::TrimBonesPerVert(SkeletalSimplifier::FSkinnedSkeletalMesh & Mesh,int32 MaxBonesPerVert) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326155)

Комментарий исходника

```
Reduce the number of bones on the Mesh to a max number.
This will re-normalize the weights.
@param Mesh            - the mesh to update
@param MaxBonesPerVert - the max number of bones on each vert.
```

<a id="sym-326136"></a>

## FQuadricSkeletalMeshReduction::UpdateSpecializedVertWeights

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 301 · prototype

```
void FQuadricSkeletalMeshReduction::UpdateSpecializedVertWeights(const FPrioritizedFeatures & PrioritizedFeatures,const TArray<int32> & VertToSectionId,SkeletalSimplifier::FSkinnedSkeletalMesh & SkinnedSkeletalMesh) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326154)

Комментарий исходника

```
If a vertex has one of the prioritized bones as its' major bone, associated the PrioritizedFeatures.Weight
Likewise if the section ID for the vert is in a prioritized section, associate the prioritized weight
```

<a id="sym-326137"></a>

## FQuadricSkeletalMeshReduction::FPrioritizedFeatures::HasFeatures

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 328 · function

```
bool FQuadricSkeletalMeshReduction::FPrioritizedFeatures::HasFeatures() const
```

AST · строки 328–331

```
330 Возвращает (BoneIds.Num() >0 || SectionIds.Num() > 0)
```

<a id="sym-326138"></a>

## FSkeletalMeshReduction::StartupModule

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 353 · prototype

```
void FSkeletalMeshReduction::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-326139"></a>

## FSkeletalMeshReduction::ShutdownModule

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 354 · prototype

```
void FSkeletalMeshReduction::ShutdownModule()
```

[Разбор связанной реализации](symbols-0327.md#sym-326147)

<a id="sym-326140"></a>

## FSkeletalMeshReduction::GetSkeletalMeshReductionInterface

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 358 · function

```
class:IMeshReduction * FSkeletalMeshReduction::GetSkeletalMeshReductionInterface()
```

AST · строки 358–367

```
360 Если (IsInGameThread())
363   Вызывает FModuleManager::Get().LoadModuleChecked<IMeshBoneReductionModule>("MeshBoneReduction")
364   Вызывает FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities")
366 Возвращает &SkeletalMeshReducer
```

<a id="sym-326141"></a>

## FSkeletalMeshReduction::GetStaticMeshReductionInterface

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 370 · function

```
class:IMeshReduction * FSkeletalMeshReduction::GetStaticMeshReductionInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 370–373

```
372 Возвращает nullptr
```

<a id="sym-326142"></a>

## FSkeletalMeshReduction::GetMeshMergingInterface

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 376 · function

```
class:IMeshMerging * FSkeletalMeshReduction::GetMeshMergingInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 376–379

```
378 Возвращает nullptr
```

<a id="sym-326143"></a>

## FSkeletalMeshReduction::GetDistributedMeshMergingInterface

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 382 · function

```
class:IMeshMerging * FSkeletalMeshReduction::GetDistributedMeshMergingInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 382–385

```
384 Возвращает nullptr
```

<a id="sym-326144"></a>

## FSkeletalMeshReduction::GetName

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 388 · function

```
FString FSkeletalMeshReduction::GetName()
```

Возвращает результат FString с аргументами "SkeletalMeshReduction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает FString("SkeletalMeshReduction")
```

<a id="sym-326145"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 397 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSkeletalMeshReduction,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-326146"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 399 · function

```
IMPLEMENT_MODULE(FSkeletalMeshReduction,SkeletalMeshReduction)
```

Границы Ctags · строки 399–406

```
405 Вызывает IModularFeatures::Get().RegisterModularFeature(IMeshReductionModule::GetModularFeatureName(), this)
```

<a id="sym-326147"></a>

## FSkeletalMeshReduction::ShutdownModule

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 409 · function

```
void FSkeletalMeshReduction::ShutdownModule()
```

AST · строки 409–414

```
412 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMeshReductionModule::GetModularFeatureName(), this)
```

<a id="sym-326148"></a>

## FQuadricSkeletalMeshReduction::ReduceSkeletalMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 416 · function

```
bool FQuadricSkeletalMeshReduction::ReduceSkeletalMesh(USkeletalMesh * SkeletalMesh,int32 LODIndex,const ITargetPlatform * TargetPlatform)
```

AST · строки 416–428

```
418 Вызывает check(SkeletalMesh)
419 Вызывает check(LODIndex >= 0)
420 Вызывает check(LODIndex <= SkeletalMesh->GetLODNum())
422 Объявляет — FSkeletalMeshModel* SkeletalMeshResource = SkeletalMesh->GetImportedModel();
423 Вызывает check(SkeletalMeshResource)
424 Вызывает check(LODIndex <= SkeletalMeshResource->LODModels.Num())
426 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMesh);
427 Возвращает ReduceSkeletalMesh(*SkeletalMesh, *SkeletalMeshResource, LODIndex, TargetPlatform)
```

<a id="sym-326149"></a>

## FQuadricSkeletalMeshReduction::RemoveMeshSection

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 430 · function

```
bool FQuadricSkeletalMeshReduction::RemoveMeshSection(FSkeletalMeshLODModel & Model,int32 SectionIndex) const
```

AST · строки 430–490

```
433 Если (!Model.Sections.IsValidIndex(SectionIndex))
435   Возвращает false
438 Объявляет — FSkelMeshSection& SectionToRemove = Model.Sections[SectionIndex];
440 Если (SectionToRemove.CorrespondClothAssetIndex != INDEX_NONE)
443   Возвращает false
446 Объявляет — const uint32 NumVertsToRemove = SectionToRemove.GetNumVertices();
447 Объявляет — const uint32 BaseVertToRemove = SectionToRemove.BaseVertexIndex;
448 Объявляет — const uint32 NumIndicesToRemove = SectionToRemove.NumTriangles * 3;
449 Объявляет — const uint32 BaseIndexToRemove = SectionToRemove.BaseIndex;
453 Вызывает Model.IndexBuffer.RemoveAt(BaseIndexToRemove, NumIndicesToRemove)
455 Вызывает Model.Sections.RemoveAt(SectionIndex)
458 Перебор — for (uint32& Index : Model.IndexBuffer)
460   Если (Index >= BaseVertToRemove)
462     Обновляет Index операцией -= с NumVertsToRemove
466 Обновляет Model.NumVertices операцией -= с NumVertsToRemove
469 Перебор — for (FSkelMeshSection& Section : Model.Sections)
472   Если (Section.CorrespondClothAssetIndex > SectionIndex)
474     Операция — Section.CorrespondClothAssetIndex--
478   Если (Section.BaseIndex > BaseIndexToRemove)
480     Обновляет Section.BaseIndex операцией -= с NumIndicesToRemove
484   Если (Section.BaseVertexIndex > BaseVertToRemove)
486     Обновляет Section.BaseVertexIndex операцией -= с NumVertsToRemove
489 Возвращает true
```

<a id="sym-326150"></a>

## FQuadricSkeletalMeshReduction::ConvertToFSkinnedSkeletalMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 493 · function

```
void FQuadricSkeletalMeshReduction::ConvertToFSkinnedSkeletalMesh(const FSkeletalMeshLODModel & SrcLODModel,const TArray<FMatrix> & BoneMatrices,const int32 LODIndex,SkeletalSimplifier::FSkinnedSkeletalMesh & OutSkinnedMesh,const FString & SkeletalMeshName,TArray<FVertexAttributeInfo> & VertexAttributeInfos,TArray<int32> * VertToSectionMap) const
```

AST · строки 493–911

```
506 Объявляет — auto ApplySkinning = [](const FMatrix& XForm, FSoftSkinVertex& Vertex)->bool { // Some imported models will have garbage tangent space bool bHasBadNTB = ( Vertex.TangentX.ContainsNaN() || Vertex.TangentY.ContainsNaN() || Vertex.TangentZ.ContainsNaN() ); // transform position FVector3f WeightedPosition = (FVector4f)XForm.TransformPosition((FVector)Vertex.Position); // transform tangent space FVector3f WeightedTangentX(1.f, 0.f, 0.f); FVector3f WeightedTangentY(0.f, 1.f, 0.f); FVector3f WeightedTangentZ(0.f, 0.f, 1.f); if (!bHasBadNTB) { WeightedTangentX = (FVector4f)XForm.TransformVector((FVector)Vertex.TangentX); WeightedTangentY = (FVector4f)XForm.TransformVector((FVector)Vertex.TangentY); WeightedTangentZ = (FVector4f)XForm.TransformVector((FVector4)Vertex.TangentZ); } Vertex.TangentX = WeightedTangentX.GetSafeNormal(); Vertex.TangentY = WeightedTangentY.GetSafeNormal(); float WComponent = (bHasBadNTB) ? 1.f : Vertex.TangentZ.W; Vertex.TangentZ = WeightedTangentZ.GetSafeNormal(); Vertex.TangentZ.W = WComponent; Vertex.Position = WeightedPosition; return bHasBadNTB; };
536 Объявляет — auto CreateSkinningMatrix = [&BoneMatrices](const FSoftSkinVertex& Vertex, const FSkelMeshSection& Section, bool& bValidBoneWeights)->FMatrix { // Compute the inverse of the total bone influence for this vertex. float InvTotalInfluence = UE::AnimationCore::InvMaxRawBoneWeightFloat; // expected default - anything else could indicate a problem with the asset. { int32 TotalInfluence = 0; for (int32 i = 0; i < MAX_TOTAL_INFLUENCES; ++i) { const uint16 BoneInfluence = Vertex.InfluenceWeights[i]; TotalInfluence += BoneInfluence; } if (TotalInfluence != UE::AnimationCore::MaxRawBoneWeight) // 255 is the expected value. This logic just allows for graceful failure. { // Not expected value - record that. bValidBoneWeights = false; if (TotalInfluence == 0) { InvTotalInfluence = 0.f; } else { InvTotalInfluence = 1.f / float(TotalInfluence); } } } // Build the blended matrix FMatrix BlendedMatrix(ForceInitToZero); int32 ValidInfluenceCount = 0; const TArray<uint16>& BoneMap = Section.BoneMap; for (int32 i = 0; i < MAX_TOTAL_INFLUENCES; ++i) { const uint16 BoneIndex = Vertex.InfluenceBones[i]; const uint16 BoneInfluence = Vertex.InfluenceWeights[i]; // Accumulate the bone influence for this vert into the BlendedMatrix if (BoneInfluence > 0) { check(BoneIndex < BoneMap.Num()); const uint16 SectionBoneId = BoneMap[BoneIndex]; // Third-party tool uses an additional indirection bode table here const float BoneWeight = BoneInfluence * InvTotalInfluence; // convert to [0,1] float if (BoneMatrices.IsValidIndex(SectionBoneId)) { ValidInfluenceCount++; const FMatrix BoneMatrix = BoneMatrices[SectionBoneId]; BlendedMatrix += (BoneMatrix * BoneWeight); } } } // default identity matrix for the special case of the vertex having no valid transforms.. if (ValidInfluenceCount == 0) { BlendedMatrix = FMatrix::Identity; } return BlendedMatrix; };
613 Объявляет — TArray<FSoftSkinVertex> SoftSkinVertices;
614 Вызывает SrcLODModel.GetVertices(SoftSkinVertices)
615 Объявляет — const int32 SectionCount = SrcLODModel.Sections.Num();
619 Объявляет — auto SkipSection = [&SrcLODModel, LODIndex](int32 SectionIndex)->bool { if (SrcLODModel.Sections[SectionIndex].bDisabled) { return true; } int32 MaxLODIndex = SrcLODModel.Sections[SectionIndex].GenerateUpToLodIndex; return (MaxLODIndex != -1 && MaxLODIndex < LODIndex); };
630 Вызывает VertexAttributeInfos.Reset()
631 Объявляет — int32 AttributeOffset = 0;
632 Перебор — for (const TPair<FName, FSkeletalMeshModelVertexAttribute>& Attribute: SrcLODModel.VertexAttributes)
634   Вызывает VertexAttributeInfos.Add({Attribute.Key, Attribute.Value.ComponentCount, AttributeOffset})
635   Обновляет AttributeOffset операцией += с Attribute.Value.ComponentCount
643 Объявляет — TArray<FSectionRange> SectionRangeArray;
645 Объявляет — int32 VertexCount = 0;
647 Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionCount; ++SectionIndex)
649   Объявляет — const FSkelMeshSection& Section = SrcLODModel.Sections[SectionIndex];
650   Объявляет — FSectionRange SectionRange;
651   Записывает в SectionRange.Begin значение VertexCount
652   Записывает в SectionRange.End значение VertexCount + Section.SoftVertices.Num()
654   Вызывает SectionRangeArray.Add(SectionRange)
656   Записывает в VertexCount значение SectionRange.End
660 Объявляет — const uint32 TexCoordCount = SrcLODModel.NumTexCoords;
661 Вызывает check(TexCoordCount <= MAX_TEXCOORDS)
665 Объявляет — int32 NumBadNTBSpace = 0;
666 Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionCount; ++SectionIndex)
668   Объявляет — const FSkelMeshSection& Section = SrcLODModel.Sections[SectionIndex];
669   Объявляет — const FSectionRange VertexRange = SectionRangeArray[SectionIndex];
672   Объявляет — bool bHasValidBoneWeights = true;
673   Цикл — for (int32 VertexIndex = VertexRange.Begin; VertexIndex < VertexRange.End; ++VertexIndex)
675     Объявляет — FSoftSkinVertex& SkinVertex = SoftSkinVertices[VertexIndex];
678     Объявляет — const FMatrix BlendedMatrix = CreateSkinningMatrix(SkinVertex, Section, bHasValidBoneWeights);
683     Объявляет — bool bHasBadNTB = ApplySkinning(BlendedMatrix, SkinVertex);
685     Если (bHasBadNTB)
687       Операция — NumBadNTBSpace++
692   Если (!bHasValidBoneWeights && !SkipSection(SectionIndex))
694     Вызывает UE_LOGF(LogSkeletalMeshReduction, Warning, "Building LOD %d - Encountered non normalized vertex weights in source. %ls", LODIndex, *SkeletalMeshName)
698 Если (NumBadNTBSpace > 0)
700   Вызывает UE_LOGF(LogSkeletalMeshReduction, Warning, "There were NaNs in the Tangent Space of %d source model vertices. %ls", NumBadNTBSpace, *SkeletalMeshName)
707 Объявляет — int32 NumTriangles = 0;
708 Цикл — for (int32 s = 0; s < SectionCount; ++s)
710   Если (SkipSection(s))
712     Переходит к следующей итерации — continue;
714   Обновляет NumTriangles операцией += с SrcLODModel.Sections[s].NumTriangles
717 Объявляет — const int32 NumIndices = NumTriangles * 3;
719 Вызывает OutSkinnedMesh.Resize(NumTriangles, VertexCount)
720 Вызывает OutSkinnedMesh.SetTexCoordCount(TexCoordCount)
723 Объявляет — uint32* OutIndexBuffer = OutSkinnedMesh.IndexBuffer;
724 Объявляет — SkeletalSimplifier::MeshVertType* OutVertexBuffer = OutSkinnedMesh.VertexBuffer;
729 Объявляет — int32 tmpId = 0;
730 Цикл — for (int32 s = 0; s < SectionCount; ++s)
732   Если (SkipSection(s))
734     Переходит к следующей итерации — continue;
736   Объявляет — const auto& SrcIndexBuffer = SrcLODModel.IndexBuffer;
738   Объявляет — const FSkelMeshSection& Section = SrcLODModel.Sections[s];
740   Объявляет — const uint32 FirstIndex = Section.BaseIndex;
741   Объявляет — const uint32 LastIndex = FirstIndex + Section.NumTriangles * 3;
743   Цикл — for (uint32 i = FirstIndex; i < LastIndex; ++i)
745     Объявляет — const uint32 vertexId = SrcIndexBuffer[i];
746     Записывает в OutIndexBuffer[tmpId] значение (int32)vertexId
747     Операция — tmpId++
756 Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionCount; ++SectionIndex)
758   Объявляет — const FSkelMeshSection& Section = SrcLODModel.Sections[SectionIndex];
759   Объявляет — const auto& BoneMap = Section.BoneMap;
761   Объявляет — const FSectionRange VertexRange = SectionRangeArray[SectionIndex];
763   Цикл — for (int32 v = VertexRange.Begin; v < VertexRange.End; ++v)
765     Объявляет — const auto& SkinnedVertex = SoftSkinVertices[v];
767     Объявляет — auto& BasicAttrs = OutVertexBuffer[v].BasicAttributes;
768     Объявляет — auto& SparseBones = OutVertexBuffer[v].SparseBones;
770     Записывает в BasicAttrs.Normal значение SkinnedVertex.TangentZ
771     Записывает в BasicAttrs.Tangent значение SkinnedVertex.TangentX
772     Записывает в BasicAttrs.BiTangent значение SkinnedVertex.TangentY
774     Цикл — for (uint32 t = 0; t < TexCoordCount; ++t)
776       Записывает в BasicAttrs.TexCoords[t].X значение FMath::Clamp(SkinnedVertex.UVs[t].X, -1024.f, 1024.f)
777       Записывает в BasicAttrs.TexCoords[t].Y значение FMath::Clamp(SkinnedVertex.UVs[t].Y, -1024.f, 1024.f)
779     Цикл — for (uint32 t = TexCoordCount; t < MAX_TEXCOORDS; ++t)
781       Записывает в BasicAttrs.TexCoords[t].X значение 0.f
782       Записывает в BasicAttrs.TexCoords[t].Y значение 0.f
785     Записывает в BasicAttrs.Color значение SkinnedVertex.Color
786     Записывает в OutVertexBuffer[v].ClosestSrcVertIndex значение v
787     Записывает в OutVertexBuffer[v].MaterialIndex значение 0
788     Записывает в OutVertexBuffer[v].Position значение SkinnedVertex.Position
790     Цикл — for (int32 i = 0; i < MAX_TOTAL_INFLUENCES; ++i)
792       Объявляет — int32 localBoneId = (int32)SkinnedVertex.InfluenceBones[i];
793       Объявляет — const uint16 boneId = BoneMap[localBoneId];
795       Объявляет — const uint16 Influence = SkinnedVertex.InfluenceWeights[i];
796       Объявляет — double boneWeight = ((double)Influence) / UE::AnimationCore::MaxRawBoneWeightFloat;
802       Если (Influence > 0)
804         Вызывает SparseBones.SetElement((int32)boneId, boneWeight)
810   Перебор — for (const FVertexAttributeInfo& AttributeInfo: VertexAttributeInfos)
812     Объявляет — const FSkeletalMeshModelVertexAttribute& VertexAttribute = SrcLODModel.VertexAttributes[AttributeInfo.AttributeName];
814     Цикл — for (int32 Vertex = VertexRange.Begin; Vertex < VertexRange.End; ++Vertex)
816       Объявляет — auto& VertexAttrs = OutVertexBuffer[Vertex].AdditionalAttributes;
817       Объявляет — const float* AttributeData = VertexAttribute.Values.GetData() + Vertex * VertexAttribute.ComponentCount;
819       Цикл — for (int32 Component = 0; Component < VertexAttribute.ComponentCount; Component++)
821         Вызывает VertexAttrs.SetElement(AttributeInfo.Offset + Component, AttributeData[Component])
829 Цикл — for (int32 s = 0; s < SectionCount; ++s)
831   Если (SkipSection(s))
833     Переходит к следующей итерации — continue;
835   Объявляет — uint16 MaterialId = SrcLODModel.Sections[s].MaterialIndex;
837   Объявляет — const FSectionRange VertexRange = SectionRangeArray[s];
839   Цикл — for (int32 v = VertexRange.Begin; v < VertexRange.End; ++v)
842     Записывает в OutVertexBuffer[v].MaterialIndex значение MaterialId
847 Если (VertToSectionMap != nullptr)
849   Объявляет — const int32 InvalidSectionId = -1;
850   Вызывает VertToSectionMap->Empty()
851   Вызывает VertToSectionMap->Init(InvalidSectionId, VertexCount)
853   Объявляет — TArray<int32>& ToSection = *VertToSectionMap;
854   Цикл — for (int32 s = 0; s < SectionCount; ++s)
856     Если (SkipSection(s))
858       Переходит к следующей итерации — continue;
860     Объявляет — int32 OriginalDataSectionIndex = SrcLODModel.Sections[s].OriginalDataSectionIndex;
862     Объявляет — const FSectionRange VertexRange = SectionRangeArray[s];
864     Цикл — for (int32 v = VertexRange.Begin; v < VertexRange.End; ++v)
866       Записывает в ToSection[v] значение OriginalDataSectionIndex
874 Цикл — for (int32 s = 0; s < SectionCount; ++s)
876   Если (SkipSection(s))
878     Переходит к следующей итерации — continue;
881   Объявляет — const FSectionRange VertexRange = SectionRangeArray[s];
883   Цикл — for (int32 v = VertexRange.Begin; v < VertexRange.End; ++v)
885     Вызывает OutVertexBuffer[v].Correct()
891 Объявляет — TArray<int32> CompactVertMap;
892 Вызывает OutSkinnedMesh.Compact(&CompactVertMap)
895 Если (VertToSectionMap != nullptr)
897   Объявляет — const int32 CompactVertCount = OutSkinnedMesh.NumVertices();
898   Объявляет — TArray<int32> TmpVertToSectionMap;
899   Объявляет — const int32 InvalidSectionId = -1;
900   Вызывает TmpVertToSectionMap.Empty()
901   Вызывает TmpVertToSectionMap.Init(InvalidSectionId, CompactVertCount)
902   Вызывает checkSlow(CompactVertCount == CompactVertMap.Num())
903   Цикл — for (int32 DstID = 0; DstID < CompactVertMap.Num(); DstID++)
905     Объявляет — const int32 SrcID = CompactVertMap[DstID];
906     Записывает в TmpVertToSectionMap[DstID] значение (*VertToSectionMap)[SrcID]
909   Вызывает Swap(TmpVertToSectionMap, *VertToSectionMap)
```

<a id="sym-326151"></a>

## FQuadricSkeletalMeshReduction::ConvertToFSkinnedSkeletalMesh::__anon943d3d3d0102

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 507 · function

```
bool FQuadricSkeletalMeshReduction::ConvertToFSkinnedSkeletalMesh::__anon943d3d3d0102(const FMatrix& XForm, FSoftSkinVertex& Vertex)
```

Лямбда AST · строки 507–534

```
506 Захват лямбды — []
509 Объявляет — bool bHasBadNTB = ( Vertex.TangentX.ContainsNaN() || Vertex.TangentY.ContainsNaN() || Vertex.TangentZ.ContainsNaN() );
512 Объявляет — FVector3f WeightedPosition = (FVector4f)XForm.TransformPosition((FVector)Vertex.Position);
515 Объявляет — FVector3f WeightedTangentX(1.f, 0.f, 0.f);
516 Объявляет — FVector3f WeightedTangentY(0.f, 1.f, 0.f);
517 Объявляет — FVector3f WeightedTangentZ(0.f, 0.f, 1.f);
519 Если (!bHasBadNTB)
521   Записывает в WeightedTangentX значение (FVector4f)XForm.TransformVector((FVector)Vertex.TangentX)
522   Записывает в WeightedTangentY значение (FVector4f)XForm.TransformVector((FVector)Vertex.TangentY)
523   Записывает в WeightedTangentZ значение (FVector4f)XForm.TransformVector((FVector4)Vertex.TangentZ)
526 Записывает в Vertex.TangentX значение WeightedTangentX.GetSafeNormal()
527 Записывает в Vertex.TangentY значение WeightedTangentY.GetSafeNormal()
528 Объявляет — float WComponent = (bHasBadNTB) ? 1.f : Vertex.TangentZ.W;
529 Записывает в Vertex.TangentZ значение WeightedTangentZ.GetSafeNormal()
530 Записывает в Vertex.TangentZ.W значение WComponent
531 Записывает в Vertex.Position значение WeightedPosition
533 Возвращает bHasBadNTB
```

<a id="sym-326152"></a>

## FQuadricSkeletalMeshReduction::ConvertToFSkinnedSkeletalMesh::__anon943d3d3d0202

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 537 · function

```
FMatrix FQuadricSkeletalMeshReduction::ConvertToFSkinnedSkeletalMesh::__anon943d3d3d0202(const FSoftSkinVertex& Vertex, const FSkelMeshSection& Section, bool& bValidBoneWeights)
```

Лямбда AST · строки 537–607

```
536 Захват лямбды — [&BoneMatrices]
540 Объявляет — float InvTotalInfluence = UE::AnimationCore::InvMaxRawBoneWeightFloat;
542 Объявляет — int32 TotalInfluence = 0;
544 Цикл — for (int32 i = 0; i < MAX_TOTAL_INFLUENCES; ++i)
546   Объявляет — const uint16 BoneInfluence = Vertex.InfluenceWeights[i];
547   Обновляет TotalInfluence операцией += с BoneInfluence
550 Если (TotalInfluence != UE::AnimationCore::MaxRawBoneWeight)
553   Записывает в bValidBoneWeights значение false
555   Если (TotalInfluence == 0)
557     Записывает в InvTotalInfluence значение 0.f
559   Иначе
561     Записывает в InvTotalInfluence значение 1.f / float(TotalInfluence)
569 Объявляет — FMatrix BlendedMatrix(ForceInitToZero);
571 Объявляет — int32 ValidInfluenceCount = 0;
573 Объявляет — const TArray<uint16>& BoneMap = Section.BoneMap;
575 Цикл — for (int32 i = 0; i < MAX_TOTAL_INFLUENCES; ++i)
577   Объявляет — const uint16 BoneIndex = Vertex.InfluenceBones[i];
578   Объявляет — const uint16 BoneInfluence = Vertex.InfluenceWeights[i];
582   Если (BoneInfluence > 0)
584     Вызывает check(BoneIndex < BoneMap.Num())
585     Объявляет — const uint16 SectionBoneId = BoneMap[BoneIndex];
586     Объявляет — const float BoneWeight = BoneInfluence * InvTotalInfluence;
588     Если (BoneMatrices.IsValidIndex(SectionBoneId))
590       Операция — ValidInfluenceCount++
591       Объявляет — const FMatrix BoneMatrix = BoneMatrices[SectionBoneId];
592       Обновляет BlendedMatrix операцией += с (BoneMatrix * BoneWeight)
599 Если (ValidInfluenceCount == 0)
601   Записывает в BlendedMatrix значение FMatrix::Identity
606 Возвращает BlendedMatrix
```

<a id="sym-326153"></a>

## FQuadricSkeletalMeshReduction::ConvertToFSkinnedSkeletalMesh::__anon943d3d3d0302

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 620 · function

```
bool FQuadricSkeletalMeshReduction::ConvertToFSkinnedSkeletalMesh::__anon943d3d3d0302(int32 SectionIndex)
```

Лямбда AST · строки 620–627

```
619 Захват лямбды — [&SrcLODModel, LODIndex]
621 Если (SrcLODModel.Sections[SectionIndex].bDisabled)
623   Возвращает true
625 Объявляет — int32 MaxLODIndex = SrcLODModel.Sections[SectionIndex].GenerateUpToLodIndex;
626 Возвращает (MaxLODIndex != -1 && MaxLODIndex < LODIndex)
```

<a id="sym-326154"></a>

## FQuadricSkeletalMeshReduction::UpdateSpecializedVertWeights

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 914 · function

```
void FQuadricSkeletalMeshReduction::UpdateSpecializedVertWeights(const FPrioritizedFeatures & PrioritizedFeatures,const TArray<int32> & VertToOriginalSectionId,SkeletalSimplifier::FSkinnedSkeletalMesh & SkinnedSkeletalMesh) const
```

AST · строки 914–957

```
917 Если (!PrioritizedFeatures.HasFeatures())
919   Завершает вызов без значения
922 Объявляет — const float Weight = PrioritizedFeatures.Weight;
924 Объявляет — int32 NumVerts = SkinnedSkeletalMesh.NumVertices();
925 Вызывает check(VertToOriginalSectionId.Num() == NumVerts)
927 Объявляет — const int32 InvalidSectionId = -1;
929 Цикл — for (int32 i = 0; i < NumVerts; ++i)
931   Объявляет — const int32 OriginalSectionId = VertToOriginalSectionId[i];
932   Объявляет — auto& Vert = SkinnedSkeletalMesh.VertexBuffer[i];
933   Записывает в Vert.SpecializedWeight значение 0.f
936   Объявляет — const auto& Bones = Vert.GetSparseBones();
937   Если (!Bones.bIsEmpty())
939     Объявляет — auto CIter = Bones.GetData().CreateConstIterator();
941     Объявляет — const int32 FirstBone = CIter.Key();
943     Если (PrioritizedFeatures.BoneIds.Contains(FirstBone))
945       Записывает в Vert.SpecializedWeight значение Weight
950   Если (OriginalSectionId != InvalidSectionId && PrioritizedFeatures.SectionIds.Contains(OriginalSectionId))
953     Обновляет Vert.SpecializedWeight операцией += с Weight
```

<a id="sym-326155"></a>

## FQuadricSkeletalMeshReduction::TrimBonesPerVert

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 961 · function

```
void FQuadricSkeletalMeshReduction::TrimBonesPerVert(SkeletalSimplifier::FSkinnedSkeletalMesh & Mesh,int32 MaxBonesPerVert) const
```

AST · строки 961–975

```
965 Объявляет — SkeletalSimplifier::MeshVertType* VertexBuffer = Mesh.VertexBuffer;
967 Цикл — for (int32 i = 0, I = Mesh.NumVertices(); i < I; ++i)
969   Объявляет — SkeletalSimplifier::MeshVertType& Vertex = VertexBuffer[i];
971   Объявляет — auto& SparseBones = Vertex.SparseBones;
972   Вызывает SparseBones.Correct(MaxBonesPerVert)
```

<a id="sym-326156"></a>

## FQuadricSkeletalMeshReduction::ComputeUVBounds

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 978 · function

```
void FQuadricSkeletalMeshReduction::ComputeUVBounds(const SkeletalSimplifier::FSkinnedSkeletalMesh & Mesh,FVector2f (& UVBounds)[2* SkeletalSimplifier::MeshVertType::BasicAttrContainerType::NumUVs]) const
```

AST · строки 978–1013

```
983 Объявляет — const int32 NumUVs = SkeletalSimplifier::MeshVertType::BasicAttrContainerType::NumUVs;
985 Цикл — for (int32 i = 0; i < 2 * NumUVs; ++i)
987   Записывает в UVBounds[i] значение FVector2f(ForceInitToZero)
993 Объявляет — const int32 NumValidUVs = Mesh.TexCoordCount();
994 Цикл — for (int32 i = 0; i < NumValidUVs; ++i)
996   Записывает в UVBounds[2 * i] значение FVector2f(FLT_MAX, FLT_MAX)
997   Записывает в UVBounds[2 * i + 1] значение FVector2f(-FLT_MAX, -FLT_MAX)
1000 Цикл — for (int32 i = 0; i < Mesh.NumVertices(); ++i)
1002   Объявляет — const auto& Attrs = Mesh.VertexBuffer[i].BasicAttributes;
1003   Цикл — for (int32 t = 0; t < NumValidUVs; ++t)
1005     Записывает в UVBounds[2 * t].X значение FMath::Min(Attrs.TexCoords[t].X, UVBounds[2 * t].X)
1006     Записывает в UVBounds[2 * t].Y значение FMath::Min(Attrs.TexCoords[t].Y, UVBounds[2 * t].Y)
1008     Записывает в UVBounds[2 * t + 1].X значение FMath::Max(Attrs.TexCoords[t].X, UVBounds[2 * t + 1].X)
1009     Записывает в UVBounds[2 * t + 1].Y значение FMath::Max(Attrs.TexCoords[t].Y, UVBounds[2 * t + 1].Y)
```

<a id="sym-326157"></a>

## FQuadricSkeletalMeshReduction::ClampUVBounds

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1015 · function

```
void FQuadricSkeletalMeshReduction::ClampUVBounds(const FVector2f (& UVBounds)[2* SkeletalSimplifier::MeshVertType::BasicAttrContainerType::NumUVs],SkeletalSimplifier::FSkinnedSkeletalMesh & Mesh) const
```

AST · строки 1015–1030

```
1018 Объявляет — const int32 NumValidUVs = Mesh.TexCoordCount();
1021 Цикл — for (int32 i = 0; i < Mesh.NumVertices(); ++i)
1023   Объявляет — auto& Attrs = Mesh.VertexBuffer[i].BasicAttributes;
1024   Цикл — for (int32 t = 0; t < NumValidUVs; ++t)
1026     Записывает в Attrs.TexCoords[t].X значение FMath::Clamp(Attrs.TexCoords[t].X, UVBounds[2 * t].X, UVBounds[2 * t + 1].X)
1027     Записывает в Attrs.TexCoords[t].Y значение FMath::Clamp(Attrs.TexCoords[t].Y, UVBounds[2 * t].Y, UVBounds[2 * t + 1].Y)
```

<a id="sym-326158"></a>

## FQuadricSkeletalMeshReduction::SimplifyMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1033 · function

```
float FQuadricSkeletalMeshReduction::SimplifyMesh(const FSkeletalMeshOptimizationSettings & Settings,const FBoxSphereBounds & Bounds,SkeletalSimplifier::FSkinnedSkeletalMesh & Mesh) const
```

AST · строки 1033–1250

```
1039 Объявляет — const bool bUseLegacyAttrGrad = Settings.bImproveTrianglesForCloth;
1044 Объявляет — const bool bUseVertexPercentCriterion = Settings.TerminationCriterion == SkeletalMeshTerminationCriterion::SMTC_NumOfVerts || Settings.TerminationCriterion == SkeletalMeshTerminationCriterion::SMTC_TriangleOrVert;
1045 Объявляет — const bool bUseTrianglePercentCriterion = Settings.TerminationCriterion == SkeletalMeshTerminationCriterion::SMTC_NumOfTriangles || Settings.TerminationCriterion == SkeletalMeshTerminationCriterion::SMTC_TriangleOrVert;
1047 Объявляет — const bool bUseMaxVertNumCriterion = Settings.TerminationCriterion == SkeletalMeshTerminationCriterion::SMTC_AbsNumOfVerts || Settings.TerminationCriterion == SkeletalMeshTerminationCriterion::SMTC_AbsTriangleOrVert;
1048 Объявляет — const bool bUseMaxTrisNumCriterion = Settings.TerminationCriterion == SkeletalMeshTerminationCriterion::SMTC_AbsNumOfTriangles || Settings.TerminationCriterion == SkeletalMeshTerminationCriterion::SMTC_AbsTriangleOrVert;
1052 Объявляет — const float MaxDist = FLT_MAX;
1053 Объявляет — const uint32 SrcTriNum = Mesh.NumIndices() / 3;
1054 Объявляет — const float TriangleRetainRatio = FMath::Clamp(Settings.NumOfTrianglesPercentage, 0.f, 1.f);
1055 Объявляет — uint32 TargetTriNum = (bUseTrianglePercentCriterion) ? FMath::CeilToInt(TriangleRetainRatio * SrcTriNum) : Settings.MaxNumOfTriangles;
1056 Если (Settings.TerminationCriterion == SkeletalMeshTerminationCriterion::SMTC_NumOfTriangles)
1058   Записывает в TargetTriNum значение FMath::Min(TargetTriNum, Settings.MaxNumOfTrianglesPercentage)
1061 Объявляет — const uint32 MinTriNumToRetain = (bUseTrianglePercentCriterion || bUseMaxTrisNumCriterion) ? FMath::Max((uint32)4, TargetTriNum) : 4;
1062 Объявляет — const float MaxCollapseCost = FLT_MAX;
1064 Объявляет — const uint32 SrcVertNum = Mesh.NumVertices();
1065 Объявляет — const float VertRetainRatio = FMath::Clamp(Settings.NumOfVertPercentage, 0.f, 1.f);
1066 Объявляет — uint32 TargetVertNum = (bUseVertexPercentCriterion) ? FMath::CeilToInt(VertRetainRatio * SrcVertNum) : Settings.MaxNumOfVerts + 1;
1067 Если (Settings.TerminationCriterion == SkeletalMeshTerminationCriterion::SMTC_NumOfVerts)
1069   Объявляет — uint32 Delta = Settings.MaxNumOfVertsPercentage < MAX_uint32 ? 1 : 0;
1070   Записывает в TargetVertNum значение FMath::Min(TargetVertNum, Settings.MaxNumOfVertsPercentage + Delta)
1073 Объявляет — const uint32 MinVerNumToRetain = (bUseVertexPercentCriterion || bUseMaxVertNumCriterion) ? FMath::Max((uint32)6, TargetVertNum) : 6;
1075 Объявляет — const float VolumeImportance = FMath::Clamp(Settings.VolumeImportance, 0.f, 2.f);
1076 Объявляет — const bool bLockEdges = Settings.bLockEdges;
1077 Объявляет — const bool bPreserveVolume = (VolumeImportance > 1.e-4);
1078 Объявляет — const bool bEnforceBoneBoundaries = Settings.bEnforceBoneBoundaries;
1079 Объявляет — const bool bMergeCoincidentVertBones = Settings.bMergeCoincidentVertBones;
1080 Объявляет — const bool bLockColorBoundaries = Settings.bLockColorBounaries;
1083 Объявляет — SkeletalSimplifier::FSimplifierTerminator Terminator(MinTriNumToRetain, SrcTriNum, MinVerNumToRetain, SrcVertNum, MaxCollapseCost, MaxDist);
1085 Объявляет — double NormalWeight =16.00;
1086 Объявляет — double TangentWeight = 0.10;
1087 Объявляет — double BiTangentWeight = 0.10;
1088 Объявляет — double UVWeight = 0.50;
1089 Объявляет — double BoneWeight = 0.25;
1090 Объявляет — double ColorWeight = 0.10;
1114 Объявляет — const int32 NumUVs = SkeletalSimplifier::MeshVertType::BasicAttrContainerType::NumUVs;
1116 Объявляет — FVector2f UVBounds[2 * SkeletalSimplifier::MeshVertType::BasicAttrContainerType::NumUVs];
1117 Вызывает ComputeUVBounds(Mesh, UVBounds)
1120 Объявляет — SkeletalSimplifier::FMeshSimplifier::WeightArrayType BasicAttrWeights;
1124 Записывает в BasicAttrWeights[0] значение NormalWeight
1125 Записывает в BasicAttrWeights[1] значение NormalWeight
1126 Записывает в BasicAttrWeights[2] значение NormalWeight
1129 Записывает в BasicAttrWeights[3] значение TangentWeight
1130 Записывает в BasicAttrWeights[4] значение TangentWeight
1131 Записывает в BasicAttrWeights[5] значение TangentWeight
1133 Записывает в BasicAttrWeights[6] значение BiTangentWeight
1134 Записывает в BasicAttrWeights[7] значение BiTangentWeight
1135 Записывает в BasicAttrWeights[8] значение BiTangentWeight
1138 Записывает в BasicAttrWeights[ 9] значение ColorWeight
1139 Записывает в BasicAttrWeights[10] значение ColorWeight
1140 Записывает в BasicAttrWeights[11] значение ColorWeight
1141 Записывает в BasicAttrWeights[12] значение ColorWeight
1144 Объявляет — const int32 NumNonUVAttrs = 13;
1145 Вызывает checkSlow(NumNonUVAttrs + NumUVs * 2 == BasicAttrWeights.Num())
1148 Объявляет — const int32 NumValidUVs = Mesh.TexCoordCount();
1149 Цикл — for (int32 i = 0; i < NumValidUVs; ++i)
1151   Объявляет — FVector2f& UVMin = UVBounds[2 * i];
1152   Объявляет — FVector2f& UVMax = UVBounds[2 * i + 1];
1154   Объявляет — double URange = UVMax.X - UVMin.X;
1155   Объявляет — double VRange = UVMax.Y - UVMin.Y;
1157   Объявляет — double UWeight = (FMath::Abs(URange) > 1.e-5) ? UVWeight / URange : 0.;
1158   Объявляет — double VWeight = (FMath::Abs(VRange) > 1.e-5) ? UVWeight / VRange : 0.;
1160   Записывает в BasicAttrWeights[NumNonUVAttrs + 2 * i ] значение UWeight
1161   Записывает в BasicAttrWeights[NumNonUVAttrs + 2 * i + 1] значение VWeight
1164 Цикл — for (int32 i = NumNonUVAttrs; i < NumNonUVAttrs + NumValidUVs * 2; ++i)
1166   Записывает в BasicAttrWeights[i] значение UVWeight
1169 Цикл — for (int32 i = NumNonUVAttrs + NumValidUVs * 2; i < NumNonUVAttrs + NumUVs * 2; ++i)
1171   Записывает в BasicAttrWeights[i] значение 0.
1178 Объявляет — const bool bWeldVertexColorAttributes = true;
1179 Объявляет — const float EdgeWeightValue = 128.f;
1181 Объявляет — const float CoAlignmentLimit = FMath::Cos(45.f * PI / 180.);
1185 Объявляет — SkeletalSimplifier::FMeshSimplifier Simplifier(Mesh.VertexBuffer, (uint32)Mesh.NumVertices(), Mesh.IndexBuffer, (uint32)Mesh.NumIndices(), CoAlignmentLimit, VolumeImportance, bPreserveVolume, bEnforceBoneBoundaries, bMergeCoincidentVertBones, bUseLegacyAttrGrad);
1193 Вызывает Mesh.Empty()
1195 Объявляет — float PercentNMEdges = FMath::FloorToInt(10000.f * Simplifier.FractionNonManifoldEdges())/100.f;
1196 Объявляет — FString PrettyPercentNMEdges = FString::SanitizeFloat(PercentNMEdges);
1198 Если (PercentNMEdges != 0.f)
1200   Вызывает UE_LOGF(LogSkeletalMeshReduction, Log, "%ls-percent of edges are shared by more than two triangles, these may cause problems.", *PrettyPercentNMEdges)
1207 Вызывает Simplifier.SetBoundaryConstraintWeight(EdgeWeightValue)
1211 Вызывает Simplifier.SetAttributeWeights(BasicAttrWeights)
1215 Объявляет — SkeletalSimplifier::FMeshSimplifier::SparseWeightContainerType BoneWeights(BoneWeight);
1216 Вызывает Simplifier.SetSparseAttributeWeights(BoneWeights)
1219 Если (bLockEdges)
1222   Вызывает Simplifier.SetBoundaryLocked()
1225 Если (bLockColorBoundaries)
1228   Вызывает Simplifier.SetColorEdgeLocked()
1235 Объявляет — const float ResultError = Simplifier.SimplifyMesh(Terminator);
1239 Вызывает Mesh.Resize(Simplifier.GetNumTris(), Simplifier.GetNumVerts())
1243 Вызывает Simplifier.OutputMesh(Mesh.VertexBuffer, Mesh.IndexBuffer, bWeldVertexColorAttributes, nullptr)
1247 Вызывает Mesh.Compact()
1249 Возвращает ResultError
```

<a id="sym-326159"></a>

## FQuadricSkeletalMeshReduction::ExtractFSkeletalData

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1253 · function

```
void FQuadricSkeletalMeshReduction::ExtractFSkeletalData(const SkeletalSimplifier::FSkinnedSkeletalMesh & SkinnedMesh,FSkeletalMeshData & MeshData) const
```

AST · строки 1253–1423

```
1256 Записывает в MeshData.TexCoordCount значение SkinnedMesh.TexCoordCount()
1258 Объявляет — const int32 NumVerts = SkinnedMesh.NumVertices();
1259 Объявляет — const int32 NumIndices = SkinnedMesh.NumIndices();
1260 Объявляет — const int32 NumTris = NumIndices / 3;
1263 Вызывает MeshData.Points.AddZeroed(NumVerts)
1264 Вызывает MeshData.Faces.AddZeroed(NumTris)
1265 Вызывает MeshData.Wedges.AddZeroed(NumIndices)
1267 Объявляет — TArray<FVector3f> PointNormals;
1268 Объявляет — TArray<uint32> PointList;
1269 Объявляет — TArray<uint32> PointInfluenceMap;
1271 Вызывает PointNormals.AddZeroed(NumVerts)
1273 Вызывает PointList.Reserve(NumVerts)
1274 Цикл — for (int32 i = 0; i < NumVerts; ++i)
1276   Вызывает PointList.Add(INDEX_NONE)
1279 Вызывает PointInfluenceMap.Reserve(NumVerts)
1280 Цикл — for (int32 i = 0; i < NumVerts; ++i)
1282   Вызывает PointInfluenceMap.Add(INDEX_NONE)
1288 Цикл — for (uint32 v = 0; v < (uint32)NumVerts; ++v)
1292   Объявляет — const auto& SimpVertex = SkinnedMesh.VertexBuffer[v];
1296   Записывает в MeshData.Points[v] значение SimpVertex.GetPos()
1300   Записывает в PointInfluenceMap[v] значение (uint32)MeshData.Influences.Num()
1304   Объявляет — const auto& SparseBones = SimpVertex.GetSparseBones().GetData();
1306   Объявляет — int32 NumBonesAdded = 0;
1307   Перебор — for (const auto& BoneData : SparseBones)
1309     Если (BoneData.Value > 0.)
1311       Объявляет — SkeletalMeshImportData::FVertInfluence VertInfluence = { (float) BoneData.Value, v, (uint16) BoneData.Key};
1313       Вызывает MeshData.Influences.Add(VertInfluence)
1314       Операция — NumBonesAdded++
1320   Если (NumBonesAdded == 0)
1322     Объявляет — SkeletalMeshImportData::FVertInfluence VertInfluence = { 0.f, v, (uint16)0 };
1324     Вызывает MeshData.Influences.Add(VertInfluence)
1330 Цикл — for (int32 t = 0; t < NumTris; ++t)
1332   Объявляет — SkeletalMeshImportData::FMeshFace& Face = MeshData.Faces[t];
1335   Объявляет — uint32 MatId[3];
1340   Цикл — for (uint32 c = 0; c < 3; ++c)
1342     Объявляет — const uint32 wedgeId = t * 3 + c;
1343     Объявляет — const uint32 vertId = SkinnedMesh.IndexBuffer[wedgeId];
1344     Объявляет — const auto& SimpVertex = SkinnedMesh.VertexBuffer[vertId];
1346     Объявляет — FVector3f WedgeNormal = SimpVertex.BasicAttributes.Normal;
1347     Вызывает WedgeNormal.Normalize()
1349     Записывает в Face.TangentX[c] значение SimpVertex.BasicAttributes.Tangent
1350     Записывает в Face.TangentY[c] значение SimpVertex.BasicAttributes.BiTangent
1351     Записывает в Face.TangentZ[c] значение WedgeNormal
1353     Записывает в Face.iWedge[c] значение wedgeId
1355     Записывает в MatId[c] значение SimpVertex.MaterialIndex
1358     Объявляет — uint32 tmpVertId = vertId;
1359     Объявляет — FVector3f PointNormal = PointNormals[tmpVertId];
1361     Если (PointNormal.SizeSquared() < KINDA_SMALL_NUMBER)
1363       Записывает в PointNormals[tmpVertId] значение WedgeNormal
1365     Иначе
1367       Цикл с условием — while (FVector3f::DotProduct(PointNormal, WedgeNormal) - 1.f < -KINDA_SMALL_NUMBER)
1369         Записывает в tmpVertId значение PointList[tmpVertId]
1370         Если (tmpVertId == INDEX_NONE)
1372           Выходит из ближайшего цикла или switch — break;
1374         Вызывает checkSlow(tmpVertId < (uint32)PointList.Num())
1375         Записывает в PointNormal значение PointNormals[tmpVertId]
1378       Если (tmpVertId == INDEX_NONE)
1381         Объявляет — FVector3f Point = MeshData.Points[vertId];
1382         Записывает в tmpVertId значение MeshData.Points.Add(Point)
1384         Вызывает PointNormals.Add(WedgeNormal)
1386         Объявляет — uint32 nextVertId = PointList[vertId];
1387         Записывает в PointList[vertId] значение tmpVertId
1388         Вызывает PointList.Add(nextVertId)
1389         Вызывает PointInfluenceMap.Add((uint32)MeshData.Influences.Num())
1391         Объявляет — int32 influenceId = PointInfluenceMap[vertId];
1392         Цикл с условием — while (MeshData.Influences[influenceId].VertIndex == vertId)
1394           Объявляет — const auto& Influence = MeshData.Influences[influenceId];
1396           Объявляет — SkeletalMeshImportData::FVertInfluence VertInfluence = { Influence.Weight, tmpVertId, Influence.BoneIndex };
1397           Вызывает MeshData.Influences.Add(VertInfluence)
1398           Операция — influenceId++
1405     Объявляет — SkeletalMeshImportData::FMeshWedge& Wedge = MeshData.Wedges[wedgeId];
1406     Записывает в Wedge.iVertex значение tmpVertId
1407     Записывает в Wedge.Color значение SimpVertex.BasicAttributes.Color.ToFColor(true/** sRGB**/)
1408     Цикл — for (int32 tcIdx = 0; tcIdx < MAX_TEXCOORDS; ++tcIdx)
1410       Записывает в Wedge.UVs[tcIdx] значение SimpVertex.BasicAttributes.TexCoords[tcIdx]
1419   Записывает в Face.MeshMaterialIndex значение (uint16)MatId[0]
```

<a id="sym-326160"></a>

## __anon943d3d3d0411::FIntBoneFloatWeight::FIntBoneFloatWeight

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1429 · function

```
__anon943d3d3d0411::FIntBoneFloatWeight::FIntBoneFloatWeight(float w,int32 b)
```

AST · строки 1429–1429

```
1429 Инициализирует — : Weight(w), BoneId(b)
1429 Пустое тело функции.
```

<a id="sym-326161"></a>

## __anon943d3d3d0411::CreateVertexToSectionMap

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1437 · function

```
void __anon943d3d3d0411::CreateVertexToSectionMap(const FSkeletalMeshLODModel & LODModel,TArray<int32> & VertIdxToSectionMap)
```

AST · строки 1437–1454

```
1440 Вызывает VertIdxToSectionMap.Empty(LODModel.NumVertices)
1441 Вызывает VertIdxToSectionMap.AddUninitialized(LODModel.NumVertices)
1443 Объявляет — int32 offset = 0;
1444 Цикл — for (int32 sectionIdx = 0; sectionIdx < LODModel.Sections.Num(); ++sectionIdx)
1446   Объявляет — const auto& Section = LODModel.Sections[sectionIdx];
1447   Цикл — for (int32 i = 0; i < Section.NumVertices; ++i)
1449     Записывает в VertIdxToSectionMap[i + offset] значение sectionIdx
1451   Обновляет offset операцией += с Section.NumVertices
```

<a id="sym-326162"></a>

## __anon943d3d3d0411::ZeroFRawSkinWeight

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1457 · function

```
void __anon943d3d3d0411::ZeroFRawSkinWeight(FRawSkinWeight & SkinWeight)
```

AST · строки 1457–1467

```
1459 Цикл — for (int b = 0; b < MAX_TOTAL_INFLUENCES; ++b)
1461   Записывает в SkinWeight.InfluenceBones[b] значение 0
1463 Цикл — for (int b = 0; b < MAX_TOTAL_INFLUENCES; ++b)
1465   Записывает в SkinWeight.InfluenceWeights[b] значение 0
```

<a id="sym-326163"></a>

## __anon943d3d3d0411::Empty

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1470 · function

```
void __anon943d3d3d0411::Empty(FSkeletalMeshLODModel & LODModel)
```

Передаёт управление LODModel.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1470–1473

```
1472 Вызывает LODModel.Empty()
```

<a id="sym-326164"></a>

## FQuadricSkeletalMeshReduction::AddSourceModelInfluences

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1477 · function

```
void FQuadricSkeletalMeshReduction::AddSourceModelInfluences(const FSkeletalMeshLODModel & SrcLODModel,const SkeletalSimplifier::FSkinnedSkeletalMesh & SkinnedMesh,FSkeletalMeshLODModel & NewModel,const FString & SkeletalMeshName) const
```

AST · строки 1477–1573

```
1483 Объявляет — const bool bSrcHasWeightOverrides = (SrcLODModel.SkinWeightProfiles.Num() != 0);
1484 Если (!bSrcHasWeightOverrides)
1486   Завершает вызов без значения
1489 Объявляет — const auto& SrcSkinWeightProfileData = SrcLODModel.SkinWeightProfiles;
1491 Объявляет — auto& DstSkinWeightProfileData = NewModel.SkinWeightProfiles;
1495 Объявляет — TArray<int32> SrcVertIdxToSectionMap;
1496 Вызывает CreateVertexToSectionMap(SrcLODModel, SrcVertIdxToSectionMap)
1501 Перебор — for (const auto& Profile : SrcSkinWeightProfileData)
1503   Объявляет — const FName& ProfileName = Profile.Key;
1504   Объявляет — const FImportedSkinWeightProfileData& SrcImportedProfileData = Profile.Value;
1505   Объявляет — const TArray<FRawSkinWeight>& SrcBonesAndWeights = SrcImportedProfileData.SkinWeights;
1506   Если (SrcBonesAndWeights.Num() < 1 || SrcImportedProfileData.SourceModelInfluences.Num() < 1)
1509     Переходит к следующей итерации — continue;
1514   Объявляет — TArray <SkeletalMeshImportData::FRawBoneInfluence> RawBoneInfluences;
1516   Цикл — for (int32 VIdx = 0; VIdx < SkinnedMesh.NumVertices(); ++VIdx)
1519     Объявляет — const int32 ClosestSrcVertId = SkinnedMesh.VertexBuffer[VIdx].ClosestSrcVertIndex;
1521     Если (ClosestSrcVertId != INDEX_NONE)
1523       Объявляет — const FRawSkinWeight& SrcRawSkinWeight = SrcBonesAndWeights[ClosestSrcVertId];
1526       Объявляет — const auto& BoneMap = SrcLODModel.Sections[SrcVertIdxToSectionMap[ClosestSrcVertId]].BoneMap;
1529       Цикл — for (int32 b = 0; b < MAX_TOTAL_INFLUENCES; ++b)
1531         Объявляет — FBoneIndexType LocalBoneId = SrcRawSkinWeight.InfluenceBones[b];
1532         Объявляет — uint16 Weight = SrcRawSkinWeight.InfluenceWeights[b];
1534         Если (Weight > 0 && ensure(BoneMap.IsValidIndex(LocalBoneId)))
1537           Объявляет — int32 BoneId = BoneMap[LocalBoneId];
1539           Объявляет — SkeletalMeshImportData::FRawBoneInfluence RawBoneInfluence = { (float)Weight / UE::AnimationCore::MaxRawBoneWeightFloat, VIdx, BoneId };
1541           Вызывает RawBoneInfluences.Add(RawBoneInfluence)
1548   Вызывает FLODUtilities::ProcessImportMeshInfluences(SkinnedMesh.NumIndices() /* = SkeletalMeshData.Wedges.Num()*/, RawBoneInfluences, SkeletalMeshName)
1552   Объявляет — FImportedSkinWeightProfileData& DstImportedProfileData = DstSkinWeightProfileData.Add(ProfileName, FImportedSkinWeightProfileData());
1557   Объявляет — TArray<SkeletalMeshImportData::FVertInfluence>& DstSrcModelInfluences = DstImportedProfileData.SourceModelInfluences;
1559   Вызывает DstSrcModelInfluences.Empty(RawBoneInfluences.Num())
1560   Вызывает DstSrcModelInfluences.AddUninitialized(RawBoneInfluences.Num())
1562   Цикл — for (int32 i = 0; i < RawBoneInfluences.Num(); ++i)
1564     Объявляет — const SkeletalMeshImportData::FRawBoneInfluence& RawBoneInfluence = RawBoneInfluences[i];
1565     Объявляет — SkeletalMeshImportData::FVertInfluence& DstSrcInfluence = DstSrcModelInfluences[i];
1567     Записывает в DstSrcInfluence.Weight значение RawBoneInfluence.Weight
1568     Записывает в DstSrcInfluence.VertIndex значение RawBoneInfluence.VertexIndex
1569     Записывает в DstSrcInfluence.BoneIndex значение (FBoneIndexType)RawBoneInfluence.BoneIndex
```

<a id="sym-326165"></a>

## FQuadricSkeletalMeshReduction::UpdateAlternateWeights

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1575 · function

```
void FQuadricSkeletalMeshReduction::UpdateAlternateWeights(const int32 MaxBonesPerVertex,FSkeletalMeshLODModel & LODModel) const
```

AST · строки 1575–1694

```
1577 Операция — typedef SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs BoneIdWeightMap;
1579 Объявляет — auto& SkinWeightProfileData = LODModel.SkinWeightProfiles;
1582 Объявляет — const bool bSrcHasWeightOverrides = (SkinWeightProfileData.Num() != 0);
1583 Если (!bSrcHasWeightOverrides)
1585   Завершает вызов без значения
1589 Объявляет — const int32 NumImportVertex = LODModel.MaxImportVertex + 1;
1593 Объявляет — TArray<int32> VertIdxToSectionMap;
1594 Вызывает CreateVertexToSectionMap(LODModel, VertIdxToSectionMap)
1597 Перебор — for (auto& Profile : SkinWeightProfileData)
1599   Объявляет — FImportedSkinWeightProfileData& ImportedProfileData = Profile.Value;
1600   Объявляет — const TArray<SkeletalMeshImportData::FVertInfluence>& SrcModelInfluences = ImportedProfileData.SourceModelInfluences;
1604   Объявляет — TArray<BoneIdWeightMap> VtxToBoneIdWeightMap;
1605   Вызывает VtxToBoneIdWeightMap.AddDefaulted(NumImportVertex)
1607   Цикл — for (int32 i = 0; i < SrcModelInfluences.Num(); ++i)
1609     Объявляет — const SkeletalMeshImportData::FVertInfluence& VertInfluence = SrcModelInfluences[i];
1610     Объявляет — const int32 VtxId = VertInfluence.VertIndex;
1611     Если (VtxId < NumImportVertex)
1613       Вызывает VtxToBoneIdWeightMap[VtxId].SetElement(VertInfluence.BoneIndex, VertInfluence.Weight)
1618   Цикл — for (int32 i = 0; i < NumImportVertex; ++i)
1620     Вызывает VtxToBoneIdWeightMap[i].Correct(MaxBonesPerVertex)
1624   Объявляет — TArray<FRawSkinWeight>& SkinWeights = ImportedProfileData.SkinWeights;
1625   Вызывает SkinWeights.Empty(LODModel.NumVertices)
1626   Вызывает SkinWeights.AddUninitialized(LODModel.NumVertices)
1629   Объявляет — const TArray<uint32>& ImportVertexMap = LODModel.GetRawPointIndices();
1630   Вызывает check(ImportVertexMap.Num() == (int32)LODModel.NumVertices)
1631   Объявляет — int32 MaxNumInfluences = 0;
1632   Цикл — for (int32 VertexIndex = 0; VertexIndex < (int32)LODModel.NumVertices; ++VertexIndex)
1636     Объявляет — const int32 SectionId = VertIdxToSectionMap[VertexIndex];
1637     Объявляет — const int32 SrcVertId = ImportVertexMap[VertexIndex];
1639     Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionId];
1642     Объявляет — const auto& BoneMap = Section.BoneMap;
1646     Объявляет — FRawSkinWeight& WeightAndBones = SkinWeights[VertexIndex];
1647     Вызывает ZeroFRawSkinWeight(WeightAndBones)
1651     Объявляет — const BoneIdWeightMap& BoneWeight = VtxToBoneIdWeightMap[SrcVertId];
1655     Объявляет — int32 InfluenceIndex = 0;
1656     Объявляет — FBoneIndexType InfluenceBones[MAX_TOTAL_INFLUENCES];
1657     Объявляет — float InfluenceWeights[MAX_TOTAL_INFLUENCES];
1658     Перебор — for (const auto& Pair : BoneWeight.GetData())
1660       Объявляет — const int32 BoneId = Pair.Key;
1661       Объявляет — const int32 LocalBoneId = BoneMap.Find(BoneId);
1662       Если (ensure(LocalBoneId != INDEX_NONE))
1664         Записывает в InfluenceBones[InfluenceIndex] значение LocalBoneId
1665         Записывает в InfluenceWeights[InfluenceIndex] значение static_cast<float>(Pair.Value)
1666         Операция — InfluenceIndex++
1670     Объявляет — using namespace UE::AnimationCore;
1671     Объявляет — FBoneWeights QuantizedWeights = FBoneWeights::Create(InfluenceBones, InfluenceWeights, InfluenceIndex);
1673     Если (QuantizedWeights.Num() > MaxNumInfluences)
1675       Записывает в MaxNumInfluences значение QuantizedWeights.Num()
1676       Если (MaxNumInfluences > Section.GetMaxBoneInfluences())
1678         Записывает в Section.MaxBoneInfluences значение MaxNumInfluences
1682     Записывает в InfluenceIndex значение 0
1683     Перебор — for (FBoneWeight QuantizedWeight: QuantizedWeights)
1685       Записывает в WeightAndBones.InfluenceBones[InfluenceIndex] значение QuantizedWeight.GetBoneIndex()
1686       Записывает в WeightAndBones.InfluenceWeights[InfluenceIndex] значение QuantizedWeight.GetRawWeight()
1687       Операция — InfluenceIndex++
```

<a id="sym-326166"></a>

## FQuadricSkeletalMeshReduction::ConvertToFSkeletalMeshLODModel

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1698 · function

```
void FQuadricSkeletalMeshReduction::ConvertToFSkeletalMeshLODModel(const FString & SkeletalMeshName,const int32 MaxBonesPerVertex,const FSkeletalMeshLODModel & SrcLODModel,const SkeletalSimplifier::FSkinnedSkeletalMesh & SkinnedMesh,const FReferenceSkeleton & RefSkeleton,const TArray<FVertexAttributeInfo> & VertexAttributeInfos,FSkeletalMeshLODModel & NewModel,const bool bReducingSourceModel,const ITargetPlatform * TargetPlatform) const
```

AST · строки 1698–1796

```
1711 Вызывает Empty(NewModel)
1715 Объявляет — FSkeletalMeshData SkeletalMeshData;
1716 Вызывает ExtractFSkeletalData(SkinnedMesh, SkeletalMeshData)
1724 Вызывает AddSourceModelInfluences(SrcLODModel, SkinnedMesh, NewModel, SkeletalMeshName)
1729 Объявляет — TArray<int32> DummyMap;
1730 Вызывает DummyMap.AddUninitialized(SkeletalMeshData.Points.Num())
1731 Цикл — for (int32 PointIdx = 0; PointIdx < SkeletalMeshData.Points.Num(); PointIdx++)
1733   Записывает в DummyMap[PointIdx] значение PointIdx
1738 Объявляет — IMeshUtilities::MeshBuildOptions Options;
1739 Записывает в Options.bComputeNormals значение false
1740 Записывает в Options.bComputeTangents значение false
1741 Записывает в Options.bUseMikkTSpace значение true
1742 Записывает в Options.bComputeWeightedNormals значение false
1744 Записывает в Options.bRemoveDegenerateTriangles значение false
1745 Записывает в Options.TargetPlatform значение TargetPlatform
1746 Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
1750 Вызывает MeshUtilities.BuildSkeletalMesh( NewModel, SkeletalMeshName, RefSkeleton, SkeletalMeshData.Influences, SkeletalMeshData.Wedges, SkeletalMeshData.Faces, SkeletalMeshData.Points, DummyMap, Options )
1763 Вызывает NewModel.SyncronizeUserSectionsDataArray()
1766 Записывает в NewModel.NumTexCoords значение SkeletalMeshData.TexCoordCount
1770 Перебор — for (const FVertexAttributeInfo& AttributeInfo: VertexAttributeInfos)
1772   Объявляет — FSkeletalMeshModelVertexAttribute& VertexAttribute = NewModel.VertexAttributes.FindOrAdd(AttributeInfo.AttributeName);
1774   Записывает в VertexAttribute.ComponentCount значение AttributeInfo.ComponentCount
1775   Вызывает VertexAttribute.Values.Reserve(SkinnedMesh.NumVertices() * VertexAttribute.ComponentCount)
1777   Цикл — for (int32 Index = 0; Index < SkinnedMesh.NumVertices(); Index++)
1779     Объявляет — const int32 OriginalIndex = NewModel.GetRawPointIndices()[Index];
1780     Объявляет — const auto& Vertex = SkinnedMesh.VertexBuffer[OriginalIndex];
1781     Цикл — for (int32 Component = 0; Component < VertexAttribute.ComponentCount; Component++)
1783       Вызывает VertexAttribute.Values.Add(static_cast<float>(Vertex.AdditionalAttributes.GetElement(AttributeInfo.Offset + Component)))
1794 Вызывает UpdateAlternateWeights(MaxBonesPerVertex, NewModel)
```

<a id="sym-326167"></a>

## FQuadricSkeletalMeshReduction::ReduceSkeletalLODModel

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1798 · function

```
bool FQuadricSkeletalMeshReduction::ReduceSkeletalLODModel(const FSkeletalMeshLODModel & SrcModel,FSkeletalMeshLODModel & OutSkeletalMeshLODModel,const FString & SkeletalMeshName,const FBoxSphereBounds & Bounds,const FReferenceSkeleton & RefSkeleton,FSkeletalMeshOptimizationSettings Settings,const FPrioritizedFeatures & PrioritizedFeatures,const TArray<FMatrix> & BoneMatrices,const int32 LODIndex,const bool bReducingSourceModel,const ITargetPlatform * TargetPlatform) const
```

AST · строки 1798–1927

```
1812 Объявляет — const uint32 SrcNumVerts = SrcModel.NumVertices;
1813 Объявляет — auto GetLODModelTriangleCount = [](const FSkeletalMeshLODModel& LODModel)->uint32 { uint32 NumTriangles = 0; for (const FSkelMeshSection& Section : LODModel.Sections) { NumTriangles += Section.NumTriangles; } return NumTriangles; };
1822 Объявляет — const uint32 SrcNumTriangles = GetLODModelTriangleCount(SrcModel);
1824 Объявляет — const int32 MaxBonesPerVert = FMath::Clamp(Settings.MaxBonesPerVertex, 0, MAX_TOTAL_INFLUENCES);
1827 Объявляет — const bool bUseVertexPercentCriterion = ((Settings.TerminationCriterion == SMTC_NumOfVerts || Settings.TerminationCriterion == SMTC_TriangleOrVert) && (Settings.NumOfVertPercentage < 1.f || Settings.MaxNumOfVertsPercentage < SrcNumVerts)) ;
1828 Объявляет — const bool bUseTrianglePercentCriterion = ((Settings.TerminationCriterion == SMTC_NumOfTriangles || Settings.TerminationCriterion == SMTC_TriangleOrVert) && (Settings.NumOfTrianglesPercentage < 1.f || Settings.MaxNumOfTrianglesPercentage < SrcNumTriangles));
1830 Объявляет — const bool bUseMaxVertexCriterion = ((Settings.TerminationCriterion == SMTC_AbsNumOfVerts || Settings.TerminationCriterion == SMTC_AbsTriangleOrVert) && SrcNumVerts);
1831 Объявляет — const bool bUseMaxTriangleCriterion = ((Settings.TerminationCriterion == SMTC_AbsNumOfTriangles || Settings.TerminationCriterion == SMTC_AbsTriangleOrVert) && Settings.MaxNumOfTriangles < INT32_MAX);
1833 Объявляет — const bool bProcessGeometry = (bUseTrianglePercentCriterion || bUseVertexPercentCriterion || bUseMaxTriangleCriterion || bUseMaxVertexCriterion);
1834 Объявляет — const bool bProcessBones = (MaxBonesPerVert < MAX_TOTAL_INFLUENCES);
1836 Объявляет — bool bOptimizeMesh = (bProcessGeometry || bProcessBones);
1838 Если (bOptimizeMesh)
1840   Вызывает UE_LOGF(LogSkeletalMeshReduction, Log, "Reducing skeletal mesh for LOD %d ", LODIndex)
1844 Объявляет — TArray<int32> VertToOriginalSectionId;
1845 Объявляет — TArray<FVertexAttributeInfo> VertexAttributeInfos;
1846 Объявляет — SkeletalSimplifier::FSkinnedSkeletalMesh SkinnedSkeletalMesh;
1847 Вызывает ConvertToFSkinnedSkeletalMesh(SrcModel, BoneMatrices, LODIndex, SkinnedSkeletalMesh, SkeletalMeshName, VertexAttributeInfos, &VertToOriginalSectionId)
1849 Объявляет — int32 IterationNum = 0;
1851 Объявляет — uint32 OriginalMaxNumVertsSetting = bUseVertexPercentCriterion ? Settings.MaxNumOfVertsPercentage : Settings.MaxNumOfVerts;
1852 Тело цикла — do
1854   Если (bOptimizeMesh)
1858     Вызывает UpdateSpecializedVertWeights(PrioritizedFeatures, VertToOriginalSectionId, SkinnedSkeletalMesh)
1860     Если (bProcessGeometry)
1863       Объявляет — FVector2f UVBounds[2 * SkeletalSimplifier::MeshVertType::BasicAttrContainerType::NumUVs];
1864       Вызывает ComputeUVBounds(SkinnedSkeletalMesh, UVBounds)
1867       Вызывает SimplifyMesh(Settings, Bounds, SkinnedSkeletalMesh)
1870       Вызывает ClampUVBounds(UVBounds, SkinnedSkeletalMesh)
1874     Если (bProcessBones)
1876       Вызывает TrimBonesPerVert(SkinnedSkeletalMesh, MaxBonesPerVert)
1881   Вызывает ConvertToFSkeletalMeshLODModel( SkeletalMeshName, Settings.MaxBonesPerVertex, SrcModel, SkinnedSkeletalMesh, RefSkeleton, VertexAttributeInfos, OutSkeletalMeshLODModel, bReducingSourceModel, TargetPlatform)
1887   Если ((bUseMaxVertexCriterion || bUseVertexPercentCriterion) && OutSkeletalMeshLODModel.NumVertices > OriginalMaxNumVertsSetting && OutSkeletalMeshLODModel.NumVertices > 6)
1889     Объявляет — const bool bTerminatedOnVertCount = ((Settings.TerminationCriterion == SMTC_NumOfVerts || Settings.TerminationCriterion == SMTC_TriangleOrVert) && (OutSkeletalMeshLODModel.NumVertices > OriginalMaxNumVertsSetting)) || (Settings.TerminationCriterion == SMTC_AbsNumOfVerts) || (Settings.TerminationCriterion == SMTC_AbsTriangleOrVert && !((uint32)SkinnedSkeletalMesh.NumIndices() / (uint32)3 <= Settings.MaxNumOfTriangles));
1893     Если (bTerminatedOnVertCount)
1896       Объявляет — uint32 ExcessVerts = OutSkeletalMeshLODModel.NumVertices - OriginalMaxNumVertsSetting;
1897       Если (bUseVertexPercentCriterion)
1899         Записывает в Settings.MaxNumOfVertsPercentage значение FMath::Max(Settings.MaxNumOfVertsPercentage - ExcessVerts, (uint32)6)
1901       Иначе
1903         Записывает в Settings.MaxNumOfVerts значение FMath::Max(Settings.MaxNumOfVerts - ExcessVerts, (uint32)6)
1906       Вызывает UE_LOGF(LogSkeletalMeshReduction, Log, "Chunking to limit unique bones per section generated additional vertices - continuing simplification of LOD %d ", LODIndex)
1907       Вызывает ConvertToFSkinnedSkeletalMesh(SrcModel, BoneMatrices, LODIndex, SkinnedSkeletalMesh, SkeletalMeshName, VertexAttributeInfos)
1909     Иначе
1911       Записывает в bOptimizeMesh значение false
1914     Операция — IterationNum++
1916   Иначе
1918     Записывает в bOptimizeMesh значение false
1852 Условие продолжения — (bOptimizeMesh && IterationNum < 5)
1923 Объявляет — bool bReturnValue = (OutSkeletalMeshLODModel.NumVertices > 0);
1926 Возвращает bReturnValue
```

<a id="sym-326168"></a>

## FQuadricSkeletalMeshReduction::ReduceSkeletalLODModel::__anon943d3d3d0502

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1814 · function

```
uint32 FQuadricSkeletalMeshReduction::ReduceSkeletalLODModel::__anon943d3d3d0502(const FSkeletalMeshLODModel& LODModel)
```

Лямбда AST · строки 1814–1821

```
1813 Захват лямбды — []
1815 Объявляет — uint32 NumTriangles = 0;
1816 Перебор — for (const FSkelMeshSection& Section : LODModel.Sections)
1818   Обновляет NumTriangles операцией += с Section.NumTriangles
1820 Возвращает NumTriangles
```

<a id="sym-326169"></a>

## FQuadricSkeletalMeshReduction::ReduceSkeletalMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 1930 · function

```
bool FQuadricSkeletalMeshReduction::ReduceSkeletalMesh(USkeletalMesh & SkeletalMesh,FSkeletalMeshModel & SkeletalMeshResource,int32 LODIndex,const ITargetPlatform * TargetPlatform) const
```

AST · строки 1930–2399

```
1932 Вызывает check(LODIndex <= SkeletalMeshResource.LODModels.Num())
1935 Объявляет — bool bOldLodWasFromFile = SkeletalMesh.IsValidLODIndex(LODIndex) && SkeletalMesh.GetLODInfo(LODIndex)->bHasBeenSimplified == false;
1938 Объявляет — bool bLODModelAdded = false;
1941 Если (LODIndex == SkeletalMeshResource.LODModels.Num())
1943   Объявляет — FSkeletalMeshLODModel* ModelPtr = nullptr;
1944   Вызывает SkeletalMeshResource.LODModels.Add(ModelPtr)
1945   Записывает в bLODModelAdded значение true
1949 Если (LODIndex == SkeletalMesh.GetLODNum())
1952   Вызывает SkeletalMesh.AddLODInfo()
1958 Объявляет — FSkeletalMeshLODModel** LODModels = SkeletalMeshResource.LODModels.GetData();
1962 Объявляет — FSkeletalMeshLODInfo* LODInfo = SkeletalMesh.GetLODInfo(LODIndex);
1963 Объявляет — const FSkeletalMeshOptimizationSettings& Settings = LODInfo->ReductionSettings;
1966 Объявляет — FSkeletalMeshLODModel DstModelBackup;
1967 Если (!bLODModelAdded)
1969   Записывает в DstModelBackup.Sections значение SkeletalMeshResource.LODModels[LODIndex].Sections
1970   Записывает в DstModelBackup.UserSectionsData значение SkeletalMeshResource.LODModels[LODIndex].UserSectionsData
1976 Объявляет — FPrioritizedFeatures PrioritizedFeatures;
1979 Объявляет — const float PrioritizationWeight = LODInfo->WeightOfPrioritization;
1980 Записывает в PrioritizedFeatures.Weight значение PrioritizationWeight
1982 Объявляет — const TArray<FBoneReference>& BonesToPrioritize = LODInfo->BonesToPrioritize;
1983 Перебор — for (const FBoneReference& BoneReference : BonesToPrioritize)
1985   Объявляет — int32 BoneId = SkeletalMesh.GetRefSkeleton().FindRawBoneIndex(BoneReference.BoneName);
1988   Вызывает PrioritizedFeatures.BoneIds.AddUnique(BoneId)
1991 Объявляет — const TArray<FSectionReference>& SectionsToPrioritize = LODInfo->SectionsToPrioritize;
1992 Перебор — for (const FSectionReference& SectionReference : SectionsToPrioritize)
1994   Если (SectionReference.IsValidToEvaluate(SkeletalMeshResource.LODModels[LODIndex]))
1996     Вызывает PrioritizedFeatures.SectionIds.AddUnique(SectionReference.SectionIndex)
2002 Объявляет — int32 BaseLOD = 0;
2003 Объявляет — FSkeletalMeshModel* SkelResource = SkeletalMesh.GetImportedModel();
2004 Объявляет — FSkeletalMeshLODModel* SrcModel = &SkelResource->LODModels[0];
2007 Если (Settings.BaseLOD > 0)
2009   Если (Settings.BaseLOD == LODIndex && !SkeletalMesh.HasMeshDescription(LODIndex))
2012     Вызывает UE_ASSET_LOG(LogSkeletalMeshReduction, Warning, &SkeletalMesh, TEXT("Building LOD %d - Cannot generate LOD with itself if the LOD do not have imported Data. Using Base LOD 0 instead"), LODIndex)
2014   Иначе
2014     Если (Settings.BaseLOD <= LODIndex && SkeletalMeshResource.LODModels.IsValidIndex(Settings.BaseLOD))
2016       Записывает в BaseLOD значение Settings.BaseLOD
2017       Записывает в SrcModel значение &SkeletalMeshResource.LODModels[BaseLOD]
2019     Иначе
2022       Вызывает UE_ASSET_LOG(LogSkeletalMeshReduction, Warning, &SkeletalMesh, TEXT("Building LOD %d - Invalid Base LOD entered. Using Base LOD 0 instead"), LODIndex)
2027 Объявляет — FSkeletalMeshLODModel SrcModelBackup;
2028 Записывает в SrcModelBackup.Sections значение SrcModel->Sections
2029 Записывает в SrcModelBackup.UserSectionsData значение SrcModel->UserSectionsData
2032 Объявляет — auto RestoreUserSectionsData = [](const FSkeletalMeshLODModel& SourceLODModel, FSkeletalMeshLODModel& DestinationLODModel, bool bAddMissingUserSectionData) { //Now restore the reduce section user change and adjust the originalDataSectionIndex to point on the correct UserSectionData TArray<int32> SourceSectionMatched; SourceSectionMatched.Reserve(SourceLODModel.Sections.Num()); for (int32 SourceSectionIndex = 0; SourceSectionIndex < SourceLODModel.Sections.Num(); ++SourceSectionIndex) { SourceSectionMatched.Add(INDEX_NONE); } for (int32 SectionIndex = 0; SectionIndex < DestinationLODModel.Sections.Num(); ++SectionIndex) { FSkelMeshSection& Section = DestinationLODModel.Sections[SectionIndex]; FSkelMeshSourceSectionUserData& DestinationUserData = FSkelMeshSourceSectionUserData::GetSourceSectionUserData(DestinationLODModel.UserSectionsData, Section); for (int32 SourceSectionIndex = 0; SourceSectionIndex < SourceLODModel.Sections.Num(); ++SourceSectionIndex) { if (SourceSectionMatched[SourceSectionIndex] != INDEX_NONE) { continue; } const FSkelMeshSection& SourceSection = SourceLODModel.Sections[SourceSectionIndex]; if (const FSkelMeshSourceSectionUserData* SourceUserData = SourceLODModel.UserSectionsData.Find(SourceSection.OriginalDataSectionIndex)) { //Section material index reflect the imported material slot, if the user change this value it will go in //FSkeletalMeshLODInfo::LODMaterialMap of the skeletalmesh. So we can count on the material index to be unique per //section that are not chunked. if (Section.MaterialIndex == SourceSection.MaterialIndex) { DestinationUserData = *SourceUserData; SourceSectionMatched[SourceSectionIndex] = SectionIndex; break; } } } } //If the reduction result have less "user section data" compare to the source, we have to make correction to the data //and copy back the source "user section data" into the destination const bool bHasSomeMissingData = DestinationLODModel.UserSectionsData.Num() < SourceLODModel.UserSectionsData.Num(); if (bAddMissingUserSectionData && bHasSomeMissingData) { //The goal is to reamp all destination LOD model sections FSkelMeshSection::OriginalDataSectionIndex to fit with the //original SourceModel FSkeletalMeshLODModel::UserSectionData. to do this we will use an offset we increment for any unmatched //source section. int32 OriginalSectionIndexOffset = 0; for (int32 SourceSectionIndex = 0; SourceSectionIndex < SourceLODModel.Sections.Num(); ++SourceSectionIndex) { const FSkelMeshSection& SourceSection = SourceLODModel.Sections[SourceSectionIndex]; //Skip chunked section, they do not affect the user section data if (SourceSection.ChunkedParentSectionIndex != INDEX_NONE) { continue; } //Skip the sections that already have the correct value, no user data section was missing yet if (OriginalSectionIndexOffset == 0 && SourceSectionMatched[SourceSectionIndex] == SourceSectionIndex) { //Nothing to change continue; } if (SourceSectionMatched[SourceSectionIndex] == INDEX_NONE) { //We need to increment the offset for every unmatched source section OriginalSectionIndexOffset++; } else { //Fix up the current section by adding the offset to the section OriginalDataSectionIndex. FSkelMeshSection& Section = DestinationLODModel.Sections[SourceSectionMatched[SourceSectionIndex]]; Section.OriginalDataSectionIndex += OriginalSectionIndexOffset; } } //We can now copy the user section data of the source since all destination sections has been converted to use the source UserSectionsData DestinationLODModel.UserSectionsData = SourceLODModel.UserSectionsData; } DestinationLODModel.SyncronizeUserSectionsDataArray(); };
2109 Объявляет — FString BackupLodModelBuildStringID = TEXT("");
2110 Объявляет — FString BackupRawSkeletalMeshBulkDataID = TEXT("");
2113 Объявляет — TArray<ClothingAssetUtils::FClothingAssetMeshBinding> ClothingBindings;
2115 Если (!bLODModelAdded)
2117   Вызывает FLODUtilities::UnbindClothingAndBackup(&SkeletalMesh, ClothingBindings, LODIndex)
2119   Записывает в BackupLodModelBuildStringID значение SkeletalMeshResource.LODModels[LODIndex].BuildStringID
2120   Записывает в BackupRawSkeletalMeshBulkDataID значение SkeletalMeshResource.LODModels[LODIndex].RawSkeletalMeshBulkDataID
2123 Объявляет — bool bReducingSourceModel = false;
2125 Если (BaseLOD == LODIndex)
2127   Если (SkeletalMesh.HasMeshDescription(LODIndex))
2129     Записывает в bReducingSourceModel значение true
2131   Иначе
2133     Вызывает UE_ASSET_LOG(LogSkeletalMeshReduction, Error, &SkeletalMesh, TEXT("LOD %d is performing an inline reduction but there is no source geometry available. Aborting."), LODIndex)
2134     Возвращает false
2137 Иначе
2139   Вызывает check(BaseLOD < LODIndex)
2142 Вызывает check(SrcModel)
2145 Объявляет — TMap<FBoneIndexType, FBoneIndexType> BonesToRemove;
2147 Объявляет — IMeshBoneReduction* MeshBoneReductionInterface = FModuleManager::Get().LoadModuleChecked<IMeshBoneReductionModule>("MeshBoneReduction").GetMeshBoneReductionInterface();
2149 Объявляет — TArray<FName> BoneNames;
2150 Объявляет — const int32 NumBones = SkeletalMesh.GetRefSkeleton().GetNum();
2151 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
2153   Вызывает BoneNames.Add(SkeletalMesh.GetRefSkeleton().GetBoneName(BoneIndex))
2157 Объявляет — TArray<FMatrix> RelativeToRefPoseMatrices;
2158 Вызывает RelativeToRefPoseMatrices.AddDefaulted(NumBones)
2161 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
2163   Записывает в RelativeToRefPoseMatrices[Index] значение FMatrix::Identity
2167 Если (const UAnimSequence* BakePoseAnim = SkeletalMesh.GetBakePose(LODIndex))
2169   Объявляет — FMemMark Mark(FMemStack::Get());
2171   Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh.GetRefSkeleton();
2174   Объявляет — TArray<FTransform> ComponentSpaceRefPose;
2175   Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(SkeletalMesh.GetRefSkeleton(), SkeletalMesh.GetRefSkeleton().GetRefBonePose(), ComponentSpaceRefPose)
2178   Если (MeshBoneReductionInterface != nullptr)
2180     Вызывает MeshBoneReductionInterface->GetBoneReductionData(&SkeletalMesh, LODIndex, BonesToRemove)
2184   Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
2185   Вызывает RequiredBoneIndexArray.AddUninitialized(RefSkeleton.GetNum())
2186   Цикл — for (int32 BoneIndex = 0; BoneIndex < RequiredBoneIndexArray.Num(); ++BoneIndex)
2188     Записывает в RequiredBoneIndexArray[BoneIndex] значение BoneIndex
2191   Объявляет — FBoneContainer RequiredBones(RequiredBoneIndexArray, UE::Anim::ECurveFilterMode::DisallowAll, SkeletalMesh);
2192   Вызывает RequiredBones.SetUseRAWData(true)
2194   Объявляет — FCompactPose Pose;
2195   Вызывает Pose.SetBoneContainer(&RequiredBones)
2196   Вызывает Pose.ResetToRefPose()
2198   Объявляет — FBlendedCurve TempCurve;
2199   Вызывает TempCurve.InitFrom(RequiredBones)
2200   Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
2202   Объявляет — FAnimationPoseData AnimPose(Pose, TempCurve, TempAttributes);
2205   Объявляет — const USkeleton* Skeleton = SkeletalMesh.GetSkeleton();
2206   Объявляет — const FName RetargetSource = Skeleton->GetRetargetSourceForMesh(&SkeletalMesh);
2207   Вызывает UE::Anim::BuildPoseFromModel(BakePoseAnim->GetDataModel(), AnimPose, 0.0, EAnimInterpolationType::Step, RetargetSource, Skeleton->GetRefLocalPoses(RetargetSource))
2210   Объявляет — TArray<FMatrix> ComponentSpaceAnimatedPose;
2211   Вызывает ComponentSpaceAnimatedPose.AddDefaulted(NumBones)
2213   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
2215     Объявляет — const FCompactPoseBoneIndex PoseBoneIndex(BoneIndex);
2216     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
2217     Если (ParentIndex != INDEX_NONE)
2220       Если (BonesToRemove.Contains(BoneIndex))
2222         Записывает в ComponentSpaceAnimatedPose[BoneIndex] значение Pose[PoseBoneIndex].ToMatrixWithScale() * ComponentSpaceAnimatedPose[ParentIndex]
2225       Иначе
2227         Записывает в ComponentSpaceAnimatedPose[BoneIndex] значение ComponentSpaceRefPose[BoneIndex].ToMatrixWithScale()
2230     Иначе
2233       Если (BonesToRemove.Contains(BoneIndex))
2235         Записывает в ComponentSpaceAnimatedPose[BoneIndex] значение Pose[PoseBoneIndex].ToMatrixWithScale()
2238       Иначе
2240         Записывает в ComponentSpaceAnimatedPose[BoneIndex] значение ComponentSpaceRefPose[BoneIndex].ToMatrixWithScale()
2246   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
2248     Записывает в RelativeToRefPoseMatrices[BoneIndex] значение ComponentSpaceRefPose[BoneIndex].ToMatrixWithScale().Inverse() * ComponentSpaceAnimatedPose[BoneIndex]
2252   Вызывает BonesToRemove.Empty()
2255 Объявляет — FSkeletalMeshLODModel* NewModel = new FSkeletalMeshLODModel();
2258 Объявляет — bool bPutBackRawMesh = false;
2260 Объявляет — FSkeletalMeshLODModel* Old = LODModels[LODIndex];
2262 Записывает в LODModels[LODIndex] значение NewModel
2264 Если (!bReducingSourceModel && Old)
2266   Объявляет — bool bIsOldRawSkelMeshEmpty = Old->bIsRawSkeletalMeshBulkDataEmpty;
2268   Если (!bLODModelAdded && !bIsOldRawSkelMeshEmpty)
2270     Записывает в bPutBackRawMesh значение true
2273   Если (Settings.OnDeleteLODModelDelegate.IsBound())
2275     Вызывает Settings.OnDeleteLODModelDelegate.Execute(Old)
2277   Иначе
2281     Если (IsInGameThread())
2283       Операция — delete Old
2285     Иначе
2287       Вызывает Async(EAsyncExecution::TaskGraphMainThread, [Old]() { delete Old; })
2291 Иначе
2291   Если (bReducingSourceModel)
2293     Записывает в bPutBackRawMesh значение true
2298 Если (SrcModel->NumVertices > 3 && ReduceSkeletalLODModel(*SrcModel, *NewModel, SkeletalMesh.GetPathName(), SkeletalMesh.GetImportedBounds(), SkeletalMesh.GetRefSkeleton(), Settings, PrioritizedFeatures, RelativeToRefPoseMatrices, LODIndex, bReducingSourceModel, TargetPlatform))
2300   Объявляет — FSkeletalMeshLODInfo* ReducedLODInfoPtr = SkeletalMesh.GetLODInfo(LODIndex);
2301   Вызывает check(ReducedLODInfoPtr)
2304   Если (MeshBoneReductionInterface != nullptr && MeshBoneReductionInterface->GetBoneReductionData(&SkeletalMesh, LODIndex, BonesToRemove))
2307     Цикл — for (int32 SectionIndex = 0; SectionIndex < NewModel->Sections.Num(); ++SectionIndex)
2309       Вызывает MeshBoneReductionInterface->FixUpSectionBoneMaps(NewModel->Sections[SectionIndex], BonesToRemove, NewModel->SkinWeightProfiles)
2313   Если (bOldLodWasFromFile)
2315     Вызывает ReducedLODInfoPtr->LODMaterialMap.Empty()
2318   Записывает в ReducedLODInfoPtr->bHasBeenSimplified значение true
2323   Объявляет — FSkeletalMeshLODModel& ImportedModelLOD = SkeletalMesh.GetImportedModel()->LODModels[LODIndex];
2325   Если (!bLODModelAdded)
2328     Объявляет — constexpr bool bAddMissingUserSectionData = true;
2329     Вызывает RestoreUserSectionsData(DstModelBackup, ImportedModelLOD, bAddMissingUserSectionData)
2331     Записывает в ImportedModelLOD.BuildStringID значение BackupLodModelBuildStringID
2332     Записывает в ImportedModelLOD.RawSkeletalMeshBulkDataID значение BackupRawSkeletalMeshBulkDataID
2334   Иначе
2336     Объявляет — constexpr bool bAddMissingUserSectionData = false;
2337     Вызывает RestoreUserSectionsData(SrcModelBackup, ImportedModelLOD, bAddMissingUserSectionData)
2341 Иначе
2343   Вызывает FSkeletalMeshLODModel::CopyStructure(NewModel, SrcModel)
2346   Если (MeshBoneReductionInterface != nullptr && MeshBoneReductionInterface->GetBoneReductionData(&SkeletalMesh, LODIndex, BonesToRemove))
2349     Цикл — for (int32 SectionIndex = 0; SectionIndex < NewModel->Sections.Num(); ++SectionIndex)
2351       Вызывает MeshBoneReductionInterface->FixUpSectionBoneMaps(NewModel->Sections[SectionIndex], BonesToRemove, NewModel->SkinWeightProfiles)
2357   Цикл — for (int32 SectionIndex = SrcModel->Sections.Num() - 1; SectionIndex >= 0; --SectionIndex)
2360     Записывает в NewModel->Sections[SectionIndex].GenerateUpToLodIndex значение -1
2361     Объявляет — int8 GenerateUpToLodIndex = SrcModel->Sections[SectionIndex].GenerateUpToLodIndex;
2362     Если (GenerateUpToLodIndex != -1 && GenerateUpToLodIndex < LODIndex)
2365       Вызывает RemoveMeshSection(*NewModel, SectionIndex)
2369   Записывает в SkeletalMesh.GetLODInfo(LODIndex)->LODMaterialMap значение SkeletalMesh.GetLODInfo(BaseLOD)->LODMaterialMap
2373   Вызывает NewModel->RequiredBones.Empty()
2374   Записывает в SkeletalMesh.GetLODInfo(LODIndex)->bHasBeenSimplified значение true
2377 Если (!bLODModelAdded)
2380   Если (ClothingBindings.Num() > 0)
2382     Вызывает FLODUtilities::RestoreClothingFromBackup(&SkeletalMesh, ClothingBindings, LODIndex)
2388 Если (bPutBackRawMesh && !bLODModelAdded)
2391   Объявляет — FSkeletalMeshLODModel& ImportedModelLOD = SkeletalMesh.GetImportedModel()->LODModels[LODIndex];
2392   Записывает в ImportedModelLOD.BuildStringID значение BackupLodModelBuildStringID
2393   Записывает в ImportedModelLOD.RawSkeletalMeshBulkDataID значение BackupRawSkeletalMeshBulkDataID
2396 Вызывает SkeletalMesh.CalculateRequiredBones(SkeletalMeshResource.LODModels[LODIndex], SkeletalMesh.GetRefSkeleton(), &BonesToRemove)
2398 Возвращает true
```

<a id="sym-326170"></a>

## FQuadricSkeletalMeshReduction::ReduceSkeletalMesh::__anon943d3d3d0602

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 2033 · function

```
FQuadricSkeletalMeshReduction::ReduceSkeletalMesh::__anon943d3d3d0602(const FSkeletalMeshLODModel& SourceLODModel, FSkeletalMeshLODModel& DestinationLODModel, bool bAddMissingUserSectionData)
```

Лямбда AST · строки 2033–2107

```
2032 Захват лямбды — []
2035 Объявляет — TArray<int32> SourceSectionMatched;
2036 Вызывает SourceSectionMatched.Reserve(SourceLODModel.Sections.Num())
2037 Цикл — for (int32 SourceSectionIndex = 0; SourceSectionIndex < SourceLODModel.Sections.Num(); ++SourceSectionIndex)
2039   Вызывает SourceSectionMatched.Add(INDEX_NONE)
2042 Цикл — for (int32 SectionIndex = 0; SectionIndex < DestinationLODModel.Sections.Num(); ++SectionIndex)
2044   Объявляет — FSkelMeshSection& Section = DestinationLODModel.Sections[SectionIndex];
2045   Объявляет — FSkelMeshSourceSectionUserData& DestinationUserData = FSkelMeshSourceSectionUserData::GetSourceSectionUserData(DestinationLODModel.UserSectionsData, Section);
2046   Цикл — for (int32 SourceSectionIndex = 0; SourceSectionIndex < SourceLODModel.Sections.Num(); ++SourceSectionIndex)
2048     Если (SourceSectionMatched[SourceSectionIndex] != INDEX_NONE)
2050       Переходит к следующей итерации — continue;
2052     Объявляет — const FSkelMeshSection& SourceSection = SourceLODModel.Sections[SourceSectionIndex];
2053     Если (const FSkelMeshSourceSectionUserData* SourceUserData = SourceLODModel.UserSectionsData.Find(SourceSection.OriginalDataSectionIndex))
2058       Если (Section.MaterialIndex == SourceSection.MaterialIndex)
2060         Записывает в DestinationUserData значение *SourceUserData
2061         Записывает в SourceSectionMatched[SourceSectionIndex] значение SectionIndex
2062         Выходит из ближайшего цикла или switch — break;
2069 Объявляет — const bool bHasSomeMissingData = DestinationLODModel.UserSectionsData.Num() < SourceLODModel.UserSectionsData.Num();
2070 Если (bAddMissingUserSectionData && bHasSomeMissingData)
2075   Объявляет — int32 OriginalSectionIndexOffset = 0;
2076   Цикл — for (int32 SourceSectionIndex = 0; SourceSectionIndex < SourceLODModel.Sections.Num(); ++SourceSectionIndex)
2078     Объявляет — const FSkelMeshSection& SourceSection = SourceLODModel.Sections[SourceSectionIndex];
2080     Если (SourceSection.ChunkedParentSectionIndex != INDEX_NONE)
2082       Переходит к следующей итерации — continue;
2085     Если (OriginalSectionIndexOffset == 0 && SourceSectionMatched[SourceSectionIndex] == SourceSectionIndex)
2088       Переходит к следующей итерации — continue;
2090     Если (SourceSectionMatched[SourceSectionIndex] == INDEX_NONE)
2093       Операция — OriginalSectionIndexOffset++
2095     Иначе
2098       Объявляет — FSkelMeshSection& Section = DestinationLODModel.Sections[SourceSectionMatched[SourceSectionIndex]];
2099       Обновляет Section.OriginalDataSectionIndex операцией += с OriginalSectionIndexOffset
2103   Записывает в DestinationLODModel.UserSectionsData значение SourceLODModel.UserSectionsData
2106 Вызывает DestinationLODModel.SyncronizeUserSectionsDataArray()
```

<a id="sym-326171"></a>

## FQuadricSkeletalMeshReduction::ReduceSkeletalMesh::__anon943d3d3d0702

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionPlugin.cpp, строка 2287 · function

```
FQuadricSkeletalMeshReduction::ReduceSkeletalMesh::__anon943d3d3d0702()
```

Лямбда AST · строки 2287–2287

```
2287 Захват лямбды — [Old]
2287 Операция — delete Old
```

<a id="sym-326172"></a>

## SkeletalSimplifier::TSkinnedSkeletalMesh::TSkinnedSkeletalMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionSkinnedMesh.h, строка 23 · function

```
SkeletalSimplifier::TSkinnedSkeletalMesh::TSkinnedSkeletalMesh()
```

AST · строки 23–29

```
23 Инициализирует — : IndexBuffer(NULL), VertexBuffer(NULL), NumTris(0), NumVerts(0), TexCoordNum(0)
29 Пустое тело функции.
```

<a id="sym-326173"></a>

## SkeletalSimplifier::TSkinnedSkeletalMesh::~TSkinnedSkeletalMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionSkinnedMesh.h, строка 31 · function

```
SkeletalSimplifier::TSkinnedSkeletalMesh::~TSkinnedSkeletalMesh()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Empty()
```

<a id="sym-326174"></a>

## SkeletalSimplifier::TSkinnedSkeletalMesh::TSkinnedSkeletalMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionSkinnedMesh.h, строка 39 · function

```
SkeletalSimplifier::TSkinnedSkeletalMesh::TSkinnedSkeletalMesh(int32 NumTriangles,int32 NumVertices)
```

AST · строки 39–47

```
39 Инициализирует — : IndexBuffer(NULL), VertexBuffer(NULL), NumTris(0), NumVerts(0), TexCoordNum(0)
46 Вызывает Resize(NumTriangles, NumVertices)
```

<a id="sym-326175"></a>

## SkeletalSimplifier::TSkinnedSkeletalMesh::Resize

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionSkinnedMesh.h, строка 53 · function

```
void SkeletalSimplifier::TSkinnedSkeletalMesh::Resize(int32 NumTriangles,int32 NumVertices)
```

AST · строки 53–63

```
55 Операция — delete[] IndexBuffer
56 Операция — delete[] VertexBuffer
58 Записывает в NumTris значение NumTriangles
59 Записывает в NumVerts значение NumVertices
61 Записывает в IndexBuffer значение new uint32[NumTriangles * 3]
62 Записывает в VertexBuffer значение new SimpVertexType[NumVerts]
```

<a id="sym-326176"></a>

## SkeletalSimplifier::TSkinnedSkeletalMesh::Empty

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionSkinnedMesh.h, строка 68 · function

```
void SkeletalSimplifier::TSkinnedSkeletalMesh::Empty()
```

AST · строки 68–78

```
70 Операция — delete[] IndexBuffer
71 Операция — delete[] VertexBuffer
73 Записывает в IndexBuffer значение NULL
74 Записывает в VertexBuffer значение NULL
76 Записывает в NumTris значение 0
77 Записывает в NumVerts значение 0
```

<a id="sym-326177"></a>

## SkeletalSimplifier::TSkinnedSkeletalMesh::NumIndices

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionSkinnedMesh.h, строка 83 · function

```
int32 SkeletalSimplifier::TSkinnedSkeletalMesh::NumIndices() const
```

AST · строки 83–83

```
83 Возвращает NumTris * 3
```

<a id="sym-326178"></a>

## SkeletalSimplifier::TSkinnedSkeletalMesh::NumVertices

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionSkinnedMesh.h, строка 88 · function

```
int32 SkeletalSimplifier::TSkinnedSkeletalMesh::NumVertices() const
```

AST · строки 88–88

```
88 Возвращает NumVerts
```

<a id="sym-326179"></a>

## SkeletalSimplifier::TSkinnedSkeletalMesh::TexCoordCount

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionSkinnedMesh.h, строка 93 · function

```
int32 SkeletalSimplifier::TSkinnedSkeletalMesh::TexCoordCount() const
```

AST · строки 93–93

```
93 Возвращает TexCoordNum
```

<a id="sym-326180"></a>

## SkeletalSimplifier::TSkinnedSkeletalMesh::SetTexCoordCount

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionSkinnedMesh.h, строка 95 · function

```
void SkeletalSimplifier::TSkinnedSkeletalMesh::SetTexCoordCount(int32 c)
```

Выполняет присваивание TexCoordNum из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в TexCoordNum значение c
```

<a id="sym-326181"></a>

## SkeletalSimplifier::TSkinnedSkeletalMesh::Compact

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionSkinnedMesh.h, строка 106 · function

```
void SkeletalSimplifier::TSkinnedSkeletalMesh::Compact(TArray<int32> * VertexRemap=nullptr)
```

AST · строки 106–216

```
108 Если (IndexBuffer == NULL)
110   Завершает вызов без значения
113 Объявляет — int32* Mask = new int32[NumVerts];
114 Цикл — for (int32 i = 0; i < NumVerts; ++i)
116   Записывает в Mask[i] значение 0
120 Цикл — for (int32 i = 0; i < NumTris * 3; ++i)
122   Объявляет — uint32 VertId = IndexBuffer[i];
123   Записывает в Mask[VertId] значение 1
127 Объявляет — int32 RequiredVertCount = 0;
128 Цикл — for (int32 i = 0; i < NumVerts; ++i)
130   Обновляет RequiredVertCount операцией += с Mask[i]
134 Если (VertexRemap)
136   Вызывает VertexRemap->Empty()
137   Вызывает VertexRemap->SetNumUninitialized(RequiredVertCount)
141 Если (RequiredVertCount == NumVerts)
143   Если (VertexRemap)
145     Цикл — for (int32 i = 0; i < RequiredVertCount; ++i)
147       Записывает в (*VertexRemap)[i] значение i
150   Операция — delete[] Mask
151   Завершает вызов без значения
155 Объявляет — uint32* OldIndexBuffer = IndexBuffer;
156 Объявляет — SimpVertexType* OldVertexBuffer = VertexBuffer;
158 Если (OldVertexBuffer != NULL && OldIndexBuffer != NULL)
160   Объявляет — int32 OldNumTris = NumTris;
161   Объявляет — int32 OldNumVerts = NumVerts;
164   Записывает в IndexBuffer значение NULL
165   Записывает в VertexBuffer значение NULL
168   Вызывает Resize(NumTris, RequiredVertCount)
172   Цикл — for (int32 i = 0, j = 0; i < OldNumVerts; ++i)
174     Если (Mask[i] == 0)
174       Переходит к следующей итерации — continue;
176     Вызывает checkSlow(j < RequiredVertCount)
178     Записывает в VertexBuffer[j] значение OldVertexBuffer[i]
179     Если (VertexRemap)
181       Записывает в (*VertexRemap)[j] значение i
183     Операция — j++
189   Объявляет — int32 VoidCount = 0;
190   Цикл — for (int32 i = 0; i < OldNumVerts; ++i)
192     Обновляет VoidCount операцией += с (1 - Mask[i])
193     Записывает в Mask[i] значение VoidCount
196   Вызывает check(OldNumTris == NumTris)
199   Цикл — for (int32 i = 0; i < OldNumTris * 3; ++i)
201     Объявляет — int32 OldVertIdx = OldIndexBuffer[i];
202     Объявляет — int32 VoidCount = Mask[OldVertIdx];
203     Объявляет — int32 NewVertIdx = OldVertIdx - VoidCount;
205     Вызывает checkSlow(NewVertIdx > -1)
207     Записывает в IndexBuffer[i] значение NewVertIdx
212   Операция — delete[] OldVertexBuffer
213   Операция — delete[] OldIndexBuffer
215 Операция — delete[] Mask
```

<a id="sym-326182"></a>

## SkeletalSimplifier::TSkinnedSkeletalMesh::TSkinnedSkeletalMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalMeshReductionSkinnedMesh.h, строка 225 · prototype

```
SkeletalSimplifier::TSkinnedSkeletalMesh::TSkinnedSkeletalMesh(const TSkinnedSkeletalMesh &)
```

Реализация для этой записи пока не установлена.

<a id="sym-326183"></a>

## SkeletalSimplifier::FMeshSimplifier::FMeshSimplifier

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 15 · function

```
SkeletalSimplifier::FMeshSimplifier::FMeshSimplifier(const MeshVertType * InSrcVerts,const uint32 InNumSrcVerts,const uint32 * InSrcIndexes,const uint32 InNumSrcIndexes,const float CoAlignmentLimit,const float VolumeImportanceValue,const bool VolumeConservation,const bool bEnforceBoundaries,const bool bMergeCoincidentVertBones,const bool bUseLegacyAttrGradient)
```

Границы Ctags · строки 15–48

```
30 Объявляет — int32 NumBaseAttrs = MeshVertType::NumBaseAttributes();
31 Вызывает BasicAttrWeights.Reset()
32 Вызывает checkSlow(NumBaseAttrs == BasicAttrWeights.Num())
34 Цикл — for (int32 i = 0; i < MeshVertType::NumBaseAttributes(); ++i)
36   Вызывает BasicAttrWeights.SetElement(i, 1.)
41 Объявляет — const int32 NumEdges = MeshManager.TotalNumEdges();
44 Вызывает this->CollapseCostHeap.Resize(NumEdges, NumEdges)
47 Вызывает QuadricCache.RegisterMesh(MeshManager)
```

<a id="sym-326184"></a>

## SkeletalSimplifier::FMeshSimplifier::~FMeshSimplifier

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 52 · function

```
SkeletalSimplifier::FMeshSimplifier::~FMeshSimplifier()
```

Границы Ctags · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-326185"></a>

## SkeletalSimplifier::FMeshSimplifier::SetBoundaryConstraintWeight

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 56 · function

```
void SkeletalSimplifier::FMeshSimplifier::SetBoundaryConstraintWeight(const double Weight)
```

Выполняет присваивание BoundaryConstraintWeight из Weight. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 56–59

```
58 Записывает в BoundaryConstraintWeight значение Weight
```

<a id="sym-326186"></a>

## SkeletalSimplifier::FMeshSimplifier::SetAttributeWeights

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 61 · function

```
void SkeletalSimplifier::FMeshSimplifier::SetAttributeWeights(const DenseVecDType & Weights)
```

Границы Ctags · строки 61–67

```
64 Вызывает check(Weights.Num() == MeshVertType::BasicAttrContainerType::Size())
66 Записывает в BasicAttrWeights значение Weights
```

<a id="sym-326187"></a>

## SkeletalSimplifier::FMeshSimplifier::SetSparseAttributeWeights

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 69 · function

```
void SkeletalSimplifier::FMeshSimplifier::SetSparseAttributeWeights(const SparseWeightContainerType & SparseWeights)
```

Выполняет присваивание AdditionalAttrWeights из SparseWeights. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 69–72

```
71 Записывает в AdditionalAttrWeights значение SparseWeights
```

<a id="sym-326188"></a>

## SkeletalSimplifier::FMeshSimplifier::SetBoundaryLocked

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 75 · function

```
void SkeletalSimplifier::FMeshSimplifier::SetBoundaryLocked()
```

Передаёт управление MeshManager.FlagBoundary с аргументами ESimpElementFlags::SIMP_LOCKED. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 75–79

```
77 Вызывает MeshManager.FlagBoundary(ESimpElementFlags::SIMP_LOCKED)
```

<a id="sym-326189"></a>

## SkeletalSimplifier::FMeshSimplifier::SetColorEdgeLocked

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 81 · function

```
void SkeletalSimplifier::FMeshSimplifier::SetColorEdgeLocked(float ColorDistThreshold)
```

Границы Ctags · строки 81–101

```
84 Объявляет — auto IsDifferntColor = [ColorDistThreshold](const SimpVertType* ASimpVert, const SimpVertType* BSimpVert)->bool { bool Result = true; if (ASimpVert!=nullptr && BSimpVert != nullptr) { const FLinearColor& AColor = ASimpVert->vert.BasicAttributes.Color; const FLinearColor& BColor = BSimpVert->vert.BasicAttributes.Color; Result = (FLinearColor::Dist(AColor, BColor) > ColorDistThreshold); } return Result; };
98 Вызывает MeshManager.FlagEdges(IsDifferntColor, ESimpElementFlags::SIMP_LOCKED)
```

<a id="sym-326190"></a>

## SkeletalSimplifier::FMeshSimplifier::SetColorEdgeLocked::__anon75bf9da80102

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 85 · function

```
bool SkeletalSimplifier::FMeshSimplifier::SetColorEdgeLocked::__anon75bf9da80102(const SimpVertType* ASimpVert, const SimpVertType* BSimpVert)
```

Лямбда AST · строки 85–96

```
84 Захват лямбды — [ColorDistThreshold]
86 Объявляет — bool Result = true;
87 Если (ASimpVert!=nullptr && BSimpVert != nullptr)
89   Объявляет — const FLinearColor& AColor = ASimpVert->vert.BasicAttributes.Color;
90   Объявляет — const FLinearColor& BColor = BSimpVert->vert.BasicAttributes.Color;
93   Записывает в Result значение (FLinearColor::Dist(AColor, BColor) > ColorDistThreshold)
95 Возвращает Result
```

<a id="sym-326191"></a>

## SkeletalSimplifier::FMeshSimplifier::SetBoxCornersLocked

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 103 · function

```
void SkeletalSimplifier::FMeshSimplifier::SetBoxCornersLocked()
```

Передаёт управление MeshManager.FlagBoxCorners с аргументами ESimpElementFlags::SIMP_LOCKED. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 103–107

```
106 Вызывает MeshManager.FlagBoxCorners(ESimpElementFlags::SIMP_LOCKED)
```

<a id="sym-326192"></a>

## SkeletalSimplifier::FMeshSimplifier::InitCosts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 110 · function

```
void SkeletalSimplifier::FMeshSimplifier::InitCosts()
```

Границы Ctags · строки 110–122

```
112 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkeletalSimplifier::InitCosts)
114 Объявляет — const int32 NumEdges = MeshManager.TotalNumEdges();
115 Цикл — for (int i = 0; i < NumEdges; ++i)
117   Объявляет — SimpEdgeType* edgePtr = MeshManager.GetEdgePtr(i);
118   Объявляет — double cost = ComputeEdgeCollapseCost(edgePtr);
119   Вызывает checkSlow(FMath::IsFinite(cost))
120   Вызывает CollapseCostHeap.Add(cost, i)
```

<a id="sym-326193"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsPos

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 126 · function

```
FVector SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsPos(SimpEdgeType * edge,EdgeUpdateTupleArray & EdgeAndNewVertArray,TArray<WedgeQuadricType,TInlineAllocator<16>> & wedgeQuadricArray,Quadrics::FEdgeQuadric & edgeQuadric)
```

Границы Ctags · строки 126–271

```
129 Операция — typedef SkeletalSimplifier::Quadrics::TQuadricOptimizer<WedgeQuadricType> OptimizerType;
133 Вызывает checkSlow(EdgeAndNewVertArray.Num() == 0)
134 Вызывает checkSlow(wedgeQuadricArray.Num() == 0)
136 Вызывает edgeQuadric.Zero()
138 Объявляет — SimpEdgeType* e;
139 Объявляет — SimpVertType* v;
141 Объявляет — OptimizerType Optimizer;
145 Вызывает edge->v0->EnableFlagsGroup(SIMP_MARK1)
146 Вызывает edge->v1->EnableFlagsGroup(SIMP_MARK1)
149 Записывает в e значение edge
150 Тело цикла — do
151   Вызывает checkSlow(e == MeshManager.FindEdge(e->v0, e->v1))
152   Вызывает checkSlow(e->v0->adjTris.Num() > 0)
153   Вызывает checkSlow(e->v1->adjTris.Num() > 0)
155   Вызывает EdgeAndNewVertArray.Emplace(e->v0, e->v1, e->v1->vert)
157   Объявляет — WedgeQuadricType quadric = GetWedgeQuadric(e->v0);
158   Обновляет quadric операцией += с GetWedgeQuadric(e->v1)
159   Вызывает wedgeQuadricArray.Add(quadric)
162   Вызывает e->v0->DisableFlags(SIMP_MARK1)
163   Вызывает e->v1->DisableFlags(SIMP_MARK1)
165   Записывает в e значение e->next
150 Условие продолжения — (e != edge)
169 Записывает в v значение edge->v0
170 Тело цикла — do
171   Если (v->TestFlags(SIMP_MARK1))
174     Вызывает EdgeAndNewVertArray.Emplace(v, nullptr, v->vert)
176     Объявляет — WedgeQuadricType quadric = GetWedgeQuadric(v);
177     Вызывает wedgeQuadricArray.Add(quadric)
180     Вызывает v->DisableFlags(SIMP_MARK1)
182   Записывает в v значение v->next
170 Условие продолжения — (v != edge->v0)
185 Записывает в v значение edge->v1
186 Тело цикла — do
187   Если (v->TestFlags(SIMP_MARK1))
189     Вызывает EdgeAndNewVertArray.Emplace(nullptr, v, v->vert)
191     Объявляет — WedgeQuadricType quadric = GetWedgeQuadric(v);
192     Вызывает wedgeQuadricArray.Add(quadric)
195     Вызывает v->DisableFlags(SIMP_MARK1)
197   Записывает в v значение v->next
186 Условие продолжения — (v != edge->v1)
202 Вызывает checkSlow(wedgeQuadricArray.Num() <= 256)
211 Записывает в v значение edge->v0
212 Тело цикла — do
214   Обновляет edgeQuadric операцией += с GetEdgeQuadric(v)
215   Записывает в v значение v->next
212 Условие продолжения — (v != edge->v0)
218 Записывает в v значение edge->v1
219 Тело цикла — do
221   Обновляет edgeQuadric операцией += с GetEdgeQuadric(v)
222   Записывает в v значение v->next
219 Условие продолжения — (v != edge->v1)
226 Вызывает Optimizer.AddEdgeQuadric(edgeQuadric)
227 Цикл — for (uint32 q = 0, qMax = wedgeQuadricArray.Num(); q < qMax; ++q)
229   Вызывает Optimizer.AddFaceQuadric(wedgeQuadricArray[q])
233 Объявляет — FVector newPos;
235 Объявляет — bool bLocked0 = edge->v0->TestFlags(SIMP_LOCKED);
236 Объявляет — bool bLocked1 = edge->v1->TestFlags(SIMP_LOCKED);
237 Вызывает checkSlow( !( bLocked0 && bLocked1) )
240 Если (bLocked0)
243   Записывает в newPos значение (FVector)edge->v0->GetPos()
245 Иначе
245   Если (bLocked1)
248     Записывает в newPos значение (FVector)edge->v1->GetPos()
250   Иначе
253     Объявляет — LinearAlgebra::Vec3d OptimalPos;
254     Объявляет — bool valid = Optimizer.Optimize(OptimalPos, bPreserveVolume, VolumeImportance);
255     Если (!valid)
258       Записывает в newPos значение (FVector)(edge->v0->GetPos() + edge->v1->GetPos()) * 0.5f
260     Иначе
262       Записывает в newPos[0] значение OptimalPos[0]
263       Записывает в newPos[1] значение OptimalPos[1]
264       Записывает в newPos[2] значение OptimalPos[2]
269 Возвращает newPos
```

<a id="sym-326194"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVerts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 274 · function

```
void SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVerts(SimpEdgeType * edge,EdgeUpdateTupleArray & EdgeAndNewVertArray)
```

Границы Ctags · строки 274–285

```
278 Вызывает checkSlow(EdgeAndNewVertArray.Num() == 0)
281 Объявляет — Quadrics::FEdgeQuadric edgeQuadric;
282 Объявляет — TArray< WedgeQuadricType, TInlineAllocator<16> > wedgeQuadricArray;
284 Вызывает ComputeEdgeCollapseVertsAndQuadrics(edge, EdgeAndNewVertArray, edgeQuadric, wedgeQuadricArray)
```

<a id="sym-326195"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsAndFixBones

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 287 · function

```
void SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsAndFixBones(SimpEdgeType * edge,EdgeUpdateTupleArray & EdgeAndNewVertArray)
```

Границы Ctags · строки 287–320

```
289 Вызывает ComputeEdgeCollapseVerts(edge, EdgeAndNewVertArray)
292 Объявляет — const SimpVertType* Vert0 = edge->v0;
293 Объявляет — const SimpVertType* Vert1 = edge->v1;
295 Объявляет — const FVector Pos0 = (FVector)Vert0->vert.GetPos();
296 Объявляет — const FVector Pos1 = (FVector)Vert1->vert.GetPos();
300 Объявляет — const FVector CollapsedPos = (FVector)EdgeAndNewVertArray[0].Get<2>().GetPos();
304 Объявляет — const float DstSqr0 = FVector::DistSquared(CollapsedPos, Pos0);
305 Объявляет — const float DstSqr1 = FVector::DistSquared(CollapsedPos, Pos1);
307 Объявляет — const auto& ClosestSimpliferVert = (DstSqr1 < DstSqr0) ? Vert1->vert : Vert0->vert;
309 Объявляет — const auto& SrcBones = ClosestSimpliferVert.GetSparseBones();
310 Объявляет — const int32 ClosestSrcVertIndex = ClosestSimpliferVert.ClosestSrcVertIndex;
311 Объявляет — const int32 NumNewVerts = EdgeAndNewVertArray.Num();
313 Цикл — for (int32 i = 0; i < NumNewVerts; ++i)
315   Объявляет — MeshVertType& simpVert = EdgeAndNewVertArray[i].Get<2>();
316   Записывает в simpVert.SparseBones значение SrcBones
317   Записывает в simpVert.ClosestSrcVertIndex значение ClosestSrcVertIndex
```

<a id="sym-326196"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsAndCost

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 323 · function

```
double SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsAndCost(SimpEdgeType * edge,EdgeUpdateTupleArray & EdgeAndNewVertArray)
```

Границы Ctags · строки 323–348

```
327 Вызывает checkSlow(EdgeAndNewVertArray.Num() == 0)
330 Объявляет — Quadrics::FEdgeQuadric edgeQuadric;
331 Объявляет — TArray< WedgeQuadricType, TInlineAllocator<16> > WedgeQuadricArray;
333 Вызывает ComputeEdgeCollapseVertsAndQuadrics(edge, EdgeAndNewVertArray, edgeQuadric, WedgeQuadricArray)
336 Объявляет — double cost = edgeQuadric.Evaluate(EdgeAndNewVertArray[0].Get<2>().GetPos());
339 Цикл — for (int i = 0; i < WedgeQuadricArray.Num(); i++)
341   Объявляет — MeshVertType& simpVert = EdgeAndNewVertArray[i].Get<2>();
344   Обновляет cost операцией += с WedgeQuadricArray[i].Evaluate(simpVert, BasicAttrWeights, AdditionalAttrWeights)
347 Возвращает cost
```

<a id="sym-326197"></a>

## SkeletalSimplifier::FMeshSimplifier::CalculateNormalShift

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 352 · function

```
float SkeletalSimplifier::FMeshSimplifier::CalculateNormalShift(const SimpTriType & tri,const SimpVertType * oldVert,const FVector & Pos) const
```

Границы Ctags · строки 352–380

```
354 Объявляет — uint32 k;
355 Если ( oldVert== tri.verts[0])
356   Записывает в k значение 0
357 Иначе
357   Если (oldVert == tri.verts[1])
358     Записывает в k значение 1
359   Иначе
360     Записывает в k значение 2
362 Объявляет — const FVector& v0 = (FVector)tri.verts[k]->GetPos();
363 Объявляет — const FVector& v1 = (FVector)tri.verts[k = (1 << k) & 3]->GetPos();
364 Объявляет — const FVector& v2 = (FVector)tri.verts[k = (1 << k) & 3]->GetPos();
366 Объявляет — const FVector d21 = v2 - v1;
367 Объявляет — const FVector d01 = v0 - v1;
368 Объявляет — const FVector dp1 = Pos - v1;
371 Объявляет — FVector n0 = FVector::CrossProduct(d01, d21);
374 Объявляет — FVector n1 = FVector::CrossProduct(dp1, d21);
376 Объявляет — bool bValid = n0.Normalize();
377 Записывает в bValid значение bValid && n1.Normalize()
379 Возвращает (bValid) ? FVector::DotProduct(n0, n1) : 1.f
```

<a id="sym-326198"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseCost

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 382 · function

```
double SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseCost(SimpEdgeType * edge)
```

Границы Ctags · строки 382–622

```
386 Если (edge->v0->TestFlags(SIMP_LOCKED) && edge->v1->TestFlags(SIMP_LOCKED))
388   Возвращает FLT_MAX
394 Объявляет — EdgeUpdateTupleArray EdgeAndNewVertArray;
395 Объявляет — double cost = ComputeEdgeCollapseVertsAndCost(edge, EdgeAndNewVertArray);
399 Объявляет — const FVector newPos = (FVector)EdgeAndNewVertArray[0].Get<2>().GetPos();
404 Объявляет — SimpVertType* u = edge->v0;
405 Объявляет — SimpVertType* v = edge->v1;
406 Объявляет — SimpVertType* vert;
408 Объявляет — double penalty = 0.;
411 Объявляет — const double P = this->DegreePenalty;
412 Объявляет — const uint32 L = this->DegreeLimit;
418 Объявляет — uint32 Degrees = MeshManager.GetDegree(*u);
419 Обновляет Degrees операцией += с MeshManager.GetDegree(*v)
422 Если (Degrees > L)
424   Обновляет penalty операцией += с P * (Degrees - L)
428 Если (bCheckBoneBoundaries)
431   Объявляет — const double BadBonePenalty = invalidPenalty;
433   Объявляет — bool bIsBoneBoundary = false;
438   Объявляет — SimpEdgeType* e = edge;
440   Тело цикла — do
443     Объявляет — const auto& UBones = e->v0->vert.GetSparseBones();
444     Объявляет — const auto& VBones = e->v1->vert.GetSparseBones();
446     Объявляет — auto UBoneIDIter = UBones.GetData().CreateConstIterator();
447     Объявляет — auto VBoneIDIter = VBones.GetData().CreateConstIterator();
449     Если (UBoneIDIter && VBoneIDIter)
451       Объявляет — int32 ULeadingBone = UBoneIDIter.Key();
452       Объявляет — int32 VLeadingBone = VBoneIDIter.Key();
454       Если (ULeadingBone != VLeadingBone)
456         Записывает в bIsBoneBoundary значение true
459     Ветка препроцессора — #if 0
460       Если (UBones.Num() != VBones.Num())
462         Обновляет penalty операцией += с BadBonePenalty
464       Иначе
466         Объявляет — auto UBoneIDIter = UBones.GetData().CreateConstIterator();
467         Объявляет — auto VBoneIDIter = VBones.GetData().CreateConstIterator();
469         Цикл — for (; UBoneIDIter && VBoneIDIter; ++UBoneIDIter, ++VBoneIDIter)
471           Объявляет — int32 ULeadingBone = UBoneIDIter.Key();
472           Объявляет — int32 VLeadingBone = VBoneIDIter.Key();
473           Если (ULeadingBone != VLeadingBone)
475             Обновляет penalty операцией += с BadBonePenalty
480     Записывает в e значение e->next
440   Условие продолжения — (e != edge && bIsBoneBoundary == false)
483   Если (bIsBoneBoundary)
485     Обновляет penalty операцией += с BadBonePenalty
488   Ветка препроцессора — #if (0)
492     Объявляет — auto VertexGroupBoneValidator = [BadBonePenalty](SimpVertType* v)->double { bool bValid = true; SimpVertType* vTmp = v; const auto& BoneArray = v->vert.GetSparseBones(); const int32 NumBones = BoneArray.Num(); while (vTmp->next != v) { vTmp = vTmp->next; const auto& OtherBoneArray = vTmp->vert.GetSparseBones(); if (NumBones != OtherBoneArray.Num()) { bValid = false;; } else { // Test that the bones are in the same order auto UBoneIDIter = BoneArray.GetData().CreateConstIterator(); auto VBoneIDIter = OtherBoneArray.GetData().CreateConstIterator(); for (; UBoneIDIter && VBoneIDIter; ++UBoneIDIter, ++VBoneIDIter) { int32 ULeadingBone = UBoneIDIter.Key(); int32 VLeadingBone = VBoneIDIter.Key(); if (ULeadingBone != VLeadingBone) // check the bone id { bValid = false; } } } } return (bValid)? 0. : BadBonePenalty; };
529     Обновляет penalty операцией += с VertexGroupBoneValidator(e->v0)
530     Обновляет penalty операцией += с VertexGroupBoneValidator(e->v1)
541 Объявляет — const double penaltyToPreventEdgeFolding = invalidPenalty;
542 Объявляет — const double penaltyAgainstCurvatureChange = 0.25 * invalidPenalty;
545 Объявляет — float SpecialWeight = 0.f;
547 Вызывает v->EnableAdjTriFlagsGroup(SIMP_MARK1)
550 Записывает в vert значение u
551 Тело цикла — do
552   Записывает в SpecialWeight значение FMath::Max(SpecialWeight, vert->vert.SpecializedWeight)
553   Цикл — for (TriIterator i = vert->adjTris.Begin(); i != vert->adjTris.End(); ++i)
555     Объявляет — SimpTriType* tri = *i;
556     Если (!tri->TestFlags(SIMP_MARK1))
559       Ветка препроцессора — #if 1
560         Если (!tri->ReplaceVertexIsValid(vert, (FVector3f)newPos))
562           Обновляет penalty операцией += с penaltyToPreventEdgeFolding
564         Ветка препроцессора — #else
566           Объявляет — float NormDotNorm = CalculateNormalShift(*tri, vert, newPos);
567           Если (NormDotNorm < 0.f)
569             Обновляет penalty операцией += с penaltyToPreventEdgeFolding
572           Иначе
572             Если (NormDotNorm < coAlignmentLimit)
574               Обновляет penalty операцией += с penaltyAgainstCurvatureChange
579     Вызывает tri->DisableFlags(SIMP_MARK1)
581   Записывает в vert значение vert->next
551 Условие продолжения — (vert != u)
585 Записывает в vert значение v
586 Тело цикла — do
587   Записывает в SpecialWeight значение FMath::Max(SpecialWeight, vert->vert.SpecializedWeight)
588   Цикл — for (TriIterator i = vert->adjTris.Begin(); i != vert->adjTris.End(); ++i)
590     Объявляет — SimpTriType* tri = *i;
591     Если (tri->TestFlags(SIMP_MARK1))
593       Ветка препроцессора — #if 1
594         Если (!tri->ReplaceVertexIsValid(vert, (FVector3f)newPos))
596           Обновляет penalty операцией += с penaltyToPreventEdgeFolding
598         Ветка препроцессора — #else
600           Объявляет — float NormDotNorm = CalculateNormalShift(*tri, vert, newPos);
601           Если (NormDotNorm < 0.f)
603             Обновляет penalty операцией += с penaltyToPreventEdgeFolding
606           Иначе
606             Если (NormDotNorm < coAlignmentLimit)
608               Обновляет penalty операцией += с penaltyAgainstCurvatureChange
613     Вызывает tri->DisableFlags(SIMP_MARK1)
615   Записывает в vert значение vert->next
586 Условие продолжения — (vert != v)
618 Обновляет penalty операцией += с SpecialWeight
621 Возвращает cost + penalty
```

<a id="sym-326199"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseCost::__anon75bf9da80202

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 493 · function

```
double SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseCost::__anon75bf9da80202(SimpVertType* v)
```

Лямбда AST · строки 493–527

```
492 Захват лямбды — [BadBonePenalty]
494 Объявляет — bool bValid = true;
495 Объявляет — SimpVertType* vTmp = v;
496 Объявляет — const auto& BoneArray = v->vert.GetSparseBones();
497 Объявляет — const int32 NumBones = BoneArray.Num();
499 Цикл с условием — while (vTmp->next != v)
501   Записывает в vTmp значение vTmp->next
502   Объявляет — const auto& OtherBoneArray = vTmp->vert.GetSparseBones();
503   Если (NumBones != OtherBoneArray.Num())
505     Записывает в bValid значение false
505     Операция — ;
507   Иначе
510     Объявляет — auto UBoneIDIter = BoneArray.GetData().CreateConstIterator();
511     Объявляет — auto VBoneIDIter = OtherBoneArray.GetData().CreateConstIterator();
513     Цикл — for (; UBoneIDIter && VBoneIDIter; ++UBoneIDIter, ++VBoneIDIter)
515       Объявляет — int32 ULeadingBone = UBoneIDIter.Key();
516       Объявляет — int32 VLeadingBone = VBoneIDIter.Key();
517       Если (ULeadingBone != VLeadingBone)
519         Записывает в bValid значение false
525 Возвращает (bValid)? 0. : BadBonePenalty
```

<a id="sym-326200"></a>

## SkeletalSimplifier::FMeshSimplifier::CountDegenerates

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 625 · function

```
int32 SkeletalSimplifier::FMeshSimplifier::CountDegenerates() const
```

Возвращает результат MeshManager.CountDegeneratesTris без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 625–628

```
627 Возвращает MeshManager.CountDegeneratesTris()
```

<a id="sym-326201"></a>

## SkeletalSimplifier::FMeshSimplifier::OutputMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.cpp, строка 631 · function

```
void SkeletalSimplifier::FMeshSimplifier::OutputMesh(MeshVertType * verts,uint32 * indexes,bool bWeldVtxColorAttrs,TArray<int32> * LockedVerts)
```

Границы Ctags · строки 631–670

```
634 Если (bMergeBonesOnCoincidentVerts)
640   Объявляет — VertPtrArray CoincidentVertGroups;
641   Вызывает MeshManager.GetCoincidentVertGroups(CoincidentVertGroups)
643   Объявляет — const int32 NumCoincidentVertGroups = CoincidentVertGroups.Num();
647   Цикл — for (int32 i = 0; i < NumCoincidentVertGroups; ++i)
649     Объявляет — SimpVertType* HeadVert = CoincidentVertGroups[i];
650     Объявляет — const auto& HeadSparseBones = HeadVert->vert.SparseBones;
651     Объявляет — SimpVertType* tmp = HeadVert->next;
652     Цикл с условием — while (tmp != HeadVert)
654       Записывает в tmp->vert.SparseBones значение HeadSparseBones
655       Записывает в tmp значение tmp->next
663 Если (bWeldVtxColorAttrs)
665   Вызывает MeshManager.WeldNonSplitBasicAttributes(FSimplifierMeshManager::EVtxElementWeld::Color)
668 Вызывает MeshManager.OutputMesh(verts, indexes, LockedVerts)
```

<a id="sym-326202"></a>

## SkeletalSimplifier::FSimplifierTerminatorBase::FSimplifierTerminatorBase

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 20 · function

```
SkeletalSimplifier::FSimplifierTerminatorBase::FSimplifierTerminatorBase(int32 MinTri,int32 MinVert,float MaxCost)
```

AST · строки 20–24

```
21 Инициализирует — : MaxFeatureCost(MaxCost) , MinTriNumToRetain(MinTri) , MinVertNumToRetain(MinVert)
24 Пустое тело функции.
```

<a id="sym-326203"></a>

## SkeletalSimplifier::FSimplifierTerminatorBase::operator ()

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 27 · function

```
bool SkeletalSimplifier::FSimplifierTerminatorBase::operator ()(const int32 TriNum,const int32 VertNum,const float SqrError)
```

AST · строки 27–34

```
29 Если (TriNum < MinTriNumToRetain || VertNum < MinVertNumToRetain || SqrError > MaxFeatureCost)
31   Возвращает true
33 Возвращает false
```

<a id="sym-326204"></a>

## SkeletalSimplifier::FSimplifierTerminator::FSimplifierTerminator

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 49 · function

```
SkeletalSimplifier::FSimplifierTerminator::FSimplifierTerminator(uint32 MinTri,uint32 MaxTri,uint32 MinVert,uint32 MaxVert,float MaxCost,float MaxDist)
```

AST · строки 49–54

```
50 Инициализирует — : FSimplifierTerminatorBase(MinTri, MinVert, MaxCost) , MaxTriNumToRetain(MaxTri) , MaxVertNumToRetain(MaxVert) , MaxDistance(MaxDist)
54 Пустое тело функции.
```

<a id="sym-326205"></a>

## SkeletalSimplifier::FSimplifierTerminator::operator ()

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 57 · function

```
bool SkeletalSimplifier::FSimplifierTerminator::operator ()(const uint32 TriNum,const uint32 VertNum,const float SqrError)
```

AST · строки 57–67

```
59 Если (FSimplifierTerminatorBase::operator()(TriNum, VertNum, SqrError) && TriNum < MaxTriNumToRetain && VertNum < MaxVertNumToRetain)
61   Возвращает true
63 Иначе
65   Возвращает false
```

<a id="sym-326206"></a>

## SkeletalSimplifier::UniformWeights::UniformWeights

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 82 · function

```
SkeletalSimplifier::UniformWeights::UniformWeights()
```

AST · строки 82–83

```
82 Инициализирует — : Weight(0.)
83 Пустое тело функции.
```

<a id="sym-326207"></a>

## SkeletalSimplifier::UniformWeights::UniformWeights

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 84 · function

```
SkeletalSimplifier::UniformWeights::UniformWeights(double w)
```

AST · строки 84–85

```
84 Инициализирует — : Weight(w)
85 Пустое тело функции.
```

<a id="sym-326208"></a>

## SkeletalSimplifier::UniformWeights::UniformWeights

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 87 · function

```
SkeletalSimplifier::UniformWeights::UniformWeights(const UniformWeights & other)
```

AST · строки 87–87

```
87 Инициализирует — : Weight(other.Weight)
87 Пустое тело функции.
```

<a id="sym-326209"></a>

## SkeletalSimplifier::UniformWeights::GetElement

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 89 · function

```
double SkeletalSimplifier::UniformWeights::GetElement(int32) const
```

AST · строки 89–89

```
89 Возвращает Weight
```

<a id="sym-326210"></a>

## SkeletalSimplifier::UniformWeights::operator =

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 91 · function

```
UniformWeights & SkeletalSimplifier::UniformWeights::operator =(const UniformWeights & other)
```

Границы Ctags · строки 91–95

```
93 Записывает в Weight значение other.Weight
94 Возвращает *this
```

<a id="sym-326211"></a>

## SkeletalSimplifier::FMeshSimplifier::FMeshSimplifier

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 133 · prototype

```
SkeletalSimplifier::FMeshSimplifier::FMeshSimplifier(const MeshVertType * InSrcVerts,const uint32 InNumSrcVerts,const uint32 * InSrcIndexes,const uint32 InNumSrcIndexes,const float CoAlignmentLimit,const float VolumeImportance,const bool bVolumePreservation,const bool bEnforceBoundaries,const bool bMergeCoincidentVertBones,const bool bUseLegacyAttrGradient)
```

[Разбор связанной реализации](symbols-0327.md#sym-326183)

<a id="sym-326212"></a>

## SkeletalSimplifier::FMeshSimplifier::~FMeshSimplifier

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 142 · prototype

```
SkeletalSimplifier::FMeshSimplifier::~FMeshSimplifier()
```

[Разбор связанной реализации](symbols-0327.md#sym-326184)

<a id="sym-326213"></a>

## SkeletalSimplifier::FMeshSimplifier::SetBoundaryConstraintWeight

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 148 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::SetBoundaryConstraintWeight(const double Weight)
```

[Разбор связанной реализации](symbols-0327.md#sym-326185)

Комментарий исходника

```
Weight used to insure that when a boundary edge collapses, the resulting vertex wont be far from that edge.
```

<a id="sym-326214"></a>

## SkeletalSimplifier::FMeshSimplifier::SetAttributeWeights

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 155 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::SetAttributeWeights(const DenseVecDType & Weights)
```

[Разбор связанной реализации](symbols-0327.md#sym-326186)

Комментарий исходника

```
Set Quadric weights for the standard attributes ( the attributes that are stored in TBasicVertexAttrs<NumTexCoords> )
The order of the weights corresponds to the order of the attributes :
 Normal (3 weights), Tangent (3 weights ), BiTangent (3 weights), Color (3 weights), TextureCoords( 2 * NumTexCoords weights).
```

<a id="sym-326215"></a>

## SkeletalSimplifier::FMeshSimplifier::SetSparseAttributeWeights

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 160 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::SetSparseAttributeWeights(const SparseWeightContainerType & SparseWeights)
```

[Разбор связанной реализации](symbols-0327.md#sym-326187)

Комментарий исходника

```
Set Quadric weights for sparse attributes
```

<a id="sym-326216"></a>

## SkeletalSimplifier::FMeshSimplifier::SetBoundaryLocked

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 165 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::SetBoundaryLocked()
```

[Разбор связанной реализации](symbols-0327.md#sym-326188)

Комментарий исходника

```
Lock mesh boundary edges to prevent simplification by using the vertex tag ESimpElementFlags::SIMP_LOCKED
```

<a id="sym-326217"></a>

## SkeletalSimplifier::FMeshSimplifier::SetColorEdgeLocked

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 170 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::SetColorEdgeLocked(float Threshold=1.e-3)
```

[Разбор связанной реализации](symbols-0327.md#sym-326189)

Комментарий исходника

```
Lock edges that connect different colors to prevent simplification by using the vertex tag ESimpElementFlags::SIMP_LOCKED
```

<a id="sym-326218"></a>

## SkeletalSimplifier::FMeshSimplifier::SetBoxCornersLocked

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 175 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::SetBoxCornersLocked()
```

[Разбор связанной реализации](symbols-0327.md#sym-326191)

Комментарий исходника

```
Lock vertices at corners of very simple 8-vert boxes.
```

<a id="sym-326219"></a>

## SkeletalSimplifier::FMeshSimplifier::SimplifyMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 187 · prototype

```
float SkeletalSimplifier::FMeshSimplifier::SimplifyMesh(TerminationCriterionType TerminationCriterion)
```

[Разбор связанной реализации](symbols-0327.md#sym-326251)

Комментарий исходника

```
Simplify the mesh.  Termination of the simplification is controlled by the TiminationCriterion class
The terminator must implement

            struct Terminator
            {
               inline bool operator()(const int32 TriNum, const float SqrError);
            };
```

<a id="sym-326220"></a>

## SkeletalSimplifier::FMeshSimplifier::GetNumVerts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 192 · function

```
int SkeletalSimplifier::FMeshSimplifier::GetNumVerts() const
```

AST · строки 192–192

```
192 Возвращает MeshManager.ReducedNumVerts
```

<a id="sym-326221"></a>

## SkeletalSimplifier::FMeshSimplifier::GetNumTris

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 197 · function

```
int SkeletalSimplifier::FMeshSimplifier::GetNumTris() const
```

AST · строки 197–197

```
197 Возвращает MeshManager.ReducedNumTris
```

<a id="sym-326222"></a>

## SkeletalSimplifier::FMeshSimplifier::FractionNonManifoldEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 202 · function

```
float SkeletalSimplifier::FMeshSimplifier::FractionNonManifoldEdges()
```

Возвращает результат MeshManager.FractionNonManifoldEdges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает MeshManager.FractionNonManifoldEdges()
```

<a id="sym-326223"></a>

## SkeletalSimplifier::FMeshSimplifier::OutputMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 213 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::OutputMesh(MeshVertType * Verts,uint32 * Indexes,bool bWeldVtxColorAttrs=true,TArray<int32> * LockedVerts=NULL)
```

[Разбор связанной реализации](symbols-0327.md#sym-326201)

Комментарий исходника

```
Export a copy of the simplified mesh.

@param Verts                 - pointer to an array to populate.  Should be least GetNumVerts() in size
@param Indexes               - pointer to index buffer to populate.  Should be at least 3 * GetNumTris() in size
@param  bWeldVtxColorAttrs   - Weld verts attributes (colors) that may have been artificially split by the reduction algorithm.
                               note: this could be extended to the other attributes (e.g. normals, uvs )  
@param LockedVerts           - optional pointer to array.  On return the array will hold the indices of any locked verts.
```

<a id="sym-326224"></a>

## SkeletalSimplifier::FMeshSimplifier::InitCosts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 220 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::InitCosts()
```

[Разбор связанной реализации](symbols-0327.md#sym-326192)

Комментарий исходника

```
Populate the cost heap by evaluating the collapse cost of each edge.
NB: must be called before simplification
```

<a id="sym-326225"></a>

## SkeletalSimplifier::FMeshSimplifier::CalculateNormalShift

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 223 · prototype

```
float SkeletalSimplifier::FMeshSimplifier::CalculateNormalShift(const SimpTriType & tri,const SimpVertType * vertToUpdate,const FVector & newPos) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326197)

Комментарий исходника

```
returns the dot product between current face normal and the face normal after vertToUpdate has been moved to newPos
```

<a id="sym-326226"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVerts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 225 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVerts(SimpEdgeType * edge,EdgeUpdateTupleArray & newVerts)
```

[Разбор связанной реализации](symbols-0327.md#sym-326194)

<a id="sym-326227"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsAndFixBones

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 226 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsAndFixBones(SimpEdgeType * edge,EdgeUpdateTupleArray & newVerts)
```

[Разбор связанной реализации](symbols-0327.md#sym-326195)

<a id="sym-326228"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsAndCost

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 229 · prototype

```
double SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsAndCost(SimpEdgeType * edge,EdgeUpdateTupleArray & newVerts)
```

[Разбор связанной реализации](symbols-0327.md#sym-326196)

<a id="sym-326229"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsPos

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 230 · prototype

```
FVector SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsPos(SimpEdgeType * edge,EdgeUpdateTupleArray & newVerts,TArray<WedgeQuadricType,TInlineAllocator<16>> & quadrics,Quadrics::FEdgeQuadric & edgeQuadric)
```

[Разбор связанной реализации](symbols-0327.md#sym-326193)

<a id="sym-326230"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsAndQuadrics

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 232 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsAndQuadrics(SimpEdgeType * edge,EdgeUpdateTupleArray & newVerts,Quadrics::FEdgeQuadric & newEdgeQuadric,TArray<WedgeQuadricType,TInlineAllocator<16>> & newQuadrics)
```

[Разбор связанной реализации](symbols-0327.md#sym-326247)

<a id="sym-326231"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseCost

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 234 · prototype

```
double SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseCost(SimpEdgeType * edge)
```

[Разбор связанной реализации](symbols-0327.md#sym-326198)

<a id="sym-326232"></a>

## SkeletalSimplifier::FMeshSimplifier::GetWedgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 237 · prototype

```
WedgeQuadricType SkeletalSimplifier::FMeshSimplifier::GetWedgeQuadric(SimpVertType * v)
```

[Разбор связанной реализации](symbols-0327.md#sym-326243)

Комментарий исходника

```
Quadric based on attributes and position (see section 4 in Hoppe's "New Quadric Metric for Simplifying Meshes.")
```

<a id="sym-326233"></a>

## SkeletalSimplifier::FMeshSimplifier::GetEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 241 · prototype

```
Quadrics::FEdgeQuadric SkeletalSimplifier::FMeshSimplifier::GetEdgeQuadric(SimpVertType * v)
```

[Разбор связанной реализации](symbols-0327.md#sym-326245)

Комментарий исходника

```
Quadric based on sharp edges. (See section 5 in Hoppe's "New Quadric Metric for Simplifying Meshes.")
This includes an edge quadric for every single-sided edge that shares this vert
```

<a id="sym-326234"></a>

## SkeletalSimplifier::FMeshSimplifier::DirtyTriQuadricCache

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 243 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::DirtyTriQuadricCache(TriPtrArray & DirtyTri)
```

[Разбор связанной реализации](symbols-0327.md#sym-326241)

<a id="sym-326235"></a>

## SkeletalSimplifier::FMeshSimplifier::DirtyVertAndEdgeQuadricsCache

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 244 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::DirtyVertAndEdgeQuadricsCache(VertPtrArray & DirtyVerts)
```

[Разбор связанной реализации](symbols-0327.md#sym-326242)

<a id="sym-326236"></a>

## SkeletalSimplifier::FMeshSimplifier::UpdateEdgeCollapseCost

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 248 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::UpdateEdgeCollapseCost(EdgePtrArray & DirtyEdges)
```

[Разбор связанной реализации](symbols-0327.md#sym-326250)

<a id="sym-326237"></a>

## SkeletalSimplifier::FMeshSimplifier::CountDegenerates

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 250 · prototype

```
int32 SkeletalSimplifier::FMeshSimplifier::CountDegenerates() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326200)

<a id="sym-326238"></a>

## SkeletalSimplifier::FMeshSimplifier::SnapToClosestSourceVertexColor

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 254 · prototype

```
void SkeletalSimplifier::FMeshSimplifier::SnapToClosestSourceVertexColor(EdgeUpdateTuple & UpdateTuple)
```

[Разбор связанной реализации](symbols-0327.md#sym-326249)

Комментарий исходника

```
Snap the interpolated vertex color in the third tuple element to the closest of the other two
```

<a id="sym-326239"></a>

## SkeletalSimplifier::FMeshSimplifier::SnapToClosestColor

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 257 · prototype

```
const FLinearColor & SkeletalSimplifier::FMeshSimplifier::SnapToClosestColor(const FLinearColor & AColor,const FLinearColor & BColor,const FLinearColor & SampleColor) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326248)

Комментарий исходника

```
Returns the closer (AColor or BColor) from the SampleColor
```

<a id="sym-326240"></a>

## SkeletalSimplifier::FMeshSimplifier::FMeshSimplifier

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 310 · prototype

```
SkeletalSimplifier::FMeshSimplifier::FMeshSimplifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-326241"></a>

## SkeletalSimplifier::FMeshSimplifier::DirtyTriQuadricCache

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 315 · function

```
void SkeletalSimplifier::FMeshSimplifier::DirtyTriQuadricCache(TriPtrArray & DirtyTriArray)
```

AST · строки 315–323

```
317 Перебор — for (SimpTriType* tri : DirtyTriArray)
321   Вызывает QuadricCache.DirtyTriQuadric(tri)
```

<a id="sym-326242"></a>

## SkeletalSimplifier::FMeshSimplifier::DirtyVertAndEdgeQuadricsCache

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 324 · function

```
void SkeletalSimplifier::FMeshSimplifier::DirtyVertAndEdgeQuadricsCache(VertPtrArray & DirtyVertArray)
```

AST · строки 324–334

```
326 Перебор — for (SimpVertType* vert : DirtyVertArray)
330   Объявляет — const uint32 VertIdx = MeshManager.GetVertIndex(vert);
331   Вызывает QuadricCache.DirtyVertQuadric(VertIdx)
332   Вызывает QuadricCache.DirtyEdgeQuadric(VertIdx)
```

<a id="sym-326243"></a>

## SkeletalSimplifier::FMeshSimplifier::GetWedgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 336 · function

```
FMeshSimplifier::WedgeQuadricType SkeletalSimplifier::FMeshSimplifier::GetWedgeQuadric(SimpVertType * v)
```

Границы Ctags · строки 336–347

```
339 Объявляет — const auto TriQuadricFatory = [this](const SimpTriType& tri)->FMeshSimplifier::WedgeQuadricType { return FMeshSimplifier::WedgeQuadricType( tri.verts[0]->vert, tri.verts[1]->vert, tri.verts[2]->vert, this->BasicAttrWeights, this->AdditionalAttrWeights, bUseLegacyAttrGrad); };
346 Возвращает QuadricCache.GetWedgeQuadric(v, TriQuadricFatory)
```

<a id="sym-326244"></a>

## SkeletalSimplifier::FMeshSimplifier::GetWedgeQuadric::__anon217d3ccd0102

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 340 · function

```
FMeshSimplifier::WedgeQuadricType SkeletalSimplifier::FMeshSimplifier::GetWedgeQuadric::__anon217d3ccd0102(const SimpTriType& tri)
```

Лямбда AST · строки 340–344

```
339 Захват лямбды — [this]
341 Возвращает FMeshSimplifier::WedgeQuadricType( tri.verts[0]->vert, tri.verts[1]->vert, tri.verts[2]->vert, this->BasicAttrWeights, this->AdditionalAttrWeights, bUseLegacyAttrGrad)
```

<a id="sym-326245"></a>

## SkeletalSimplifier::FMeshSimplifier::GetEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 350 · function

```
Quadrics::FEdgeQuadric SkeletalSimplifier::FMeshSimplifier::GetEdgeQuadric(SimpVertType * v)
```

Границы Ctags · строки 350–361

```
352 Объявляет — const double Weight = BoundaryConstraintWeight;
353 Объявляет — const auto EdgeQuadricFactory = [this, Weight](const FVector& Pos0, const FVector& Pos1, const FVector& Normal)->Quadrics::FEdgeQuadric { return Quadrics::FEdgeQuadric(Pos0, Pos1, Normal, Weight); };
358 Объявляет — Quadrics::FEdgeQuadric Quadric = QuadricCache.GetEdgeQuadric(v, EdgeQuadricFactory);
360 Возвращает Quadric
```

<a id="sym-326246"></a>

## SkeletalSimplifier::FMeshSimplifier::GetEdgeQuadric::__anon217d3ccd0202

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 354 · function

```
Quadrics::FEdgeQuadric SkeletalSimplifier::FMeshSimplifier::GetEdgeQuadric::__anon217d3ccd0202(const FVector& Pos0, const FVector& Pos1, const FVector& Normal)
```

Лямбда AST · строки 354–356

```
353 Захват лямбды — [this, Weight]
355 Возвращает Quadrics::FEdgeQuadric(Pos0, Pos1, Normal, Weight)
```

<a id="sym-326247"></a>

## SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsAndQuadrics

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 365 · function

```
void SkeletalSimplifier::FMeshSimplifier::ComputeEdgeCollapseVertsAndQuadrics(SimpEdgeType * edge,EdgeUpdateTupleArray & EdgeAndNewVertArray,Quadrics::FEdgeQuadric & newEdgeQuadric,TArray<WedgeQuadricType,TInlineAllocator<16>> & newWedgeQuadrics)
```

AST · строки 365–389

```
370 Объявляет — FVector newPos = ComputeEdgeCollapseVertsPos(edge, EdgeAndNewVertArray, newWedgeQuadrics, newEdgeQuadric);
373 Цикл — for (int i = 0; i < newWedgeQuadrics.Num(); ++i)
375   Объявляет — MeshVertType& simpVert = EdgeAndNewVertArray[i].Get<2>();
376   Записывает в simpVert.GetPos() значение (FVector3f)newPos
379   Если (newWedgeQuadrics[i].TotalArea() > 1.e-6)
382     Вызывает newWedgeQuadrics[i].CalcAttributes(simpVert, BasicAttrWeights, AdditionalAttrWeights)
384     Вызывает simpVert.Correct()
```

<a id="sym-326248"></a>

## SkeletalSimplifier::FMeshSimplifier::SnapToClosestColor

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 391 · function

```
const FLinearColor & SkeletalSimplifier::FMeshSimplifier::SnapToClosestColor(const FLinearColor & AColor,const FLinearColor & BColor,const FLinearColor & SampleColor) const
```

Границы Ctags · строки 391–400

```
394 Объявляет — float ADistSqrd = (AColor.R - SampleColor.R)*(AColor.R - SampleColor.R) + (AColor.G - SampleColor.G)*(AColor.G - SampleColor.G) + (AColor.B - SampleColor.B)*(AColor.B - SampleColor.B);
395 Объявляет — float BDistSqrt = (BColor.R - SampleColor.R)*(BColor.R - SampleColor.R) + (BColor.G - SampleColor.G)*(BColor.G - SampleColor.G) + (BColor.B - SampleColor.B)*(BColor.B - SampleColor.B);
398 Возвращает (ADistSqrd > BDistSqrt) ? BColor : AColor
```

<a id="sym-326249"></a>

## SkeletalSimplifier::FMeshSimplifier::SnapToClosestSourceVertexColor

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 402 · function

```
void SkeletalSimplifier::FMeshSimplifier::SnapToClosestSourceVertexColor(EdgeUpdateTuple & UpdateTuple)
```

AST · строки 402–416

```
404 Объявляет — MeshVertType& VertAttributes = UpdateTuple.Get<2>();
405 Объявляет — FLinearColor& InterpolatedColor = VertAttributes.BasicAttributes.Color;
407 Объявляет — const SimpVertType* AVtxPtr = UpdateTuple.Get<0>();
408 Объявляет — const SimpVertType* BVtxPtr = UpdateTuple.Get<1>();
410 Если (AVtxPtr != nullptr && BVtxPtr != nullptr)
413   Записывает в InterpolatedColor значение SnapToClosestColor(AVtxPtr->vert.BasicAttributes.Color, BVtxPtr->vert.BasicAttributes.Color, InterpolatedColor)
```

<a id="sym-326250"></a>

## SkeletalSimplifier::FMeshSimplifier::UpdateEdgeCollapseCost

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 418 · function

```
void SkeletalSimplifier::FMeshSimplifier::UpdateEdgeCollapseCost(EdgePtrArray & DirtyEdges)
```

AST · строки 418–441

```
420 Объявляет — uint32 NumEdges = DirtyEdges.Num();
422 Цикл — for (uint32 i = 0; i < NumEdges; i++)
424   Объявляет — SimpEdgeType* edge = DirtyEdges[i];
426   Если (edge->TestFlags(SIMP_REMOVED))
427     Переходит к следующей итерации — continue;
429   Объявляет — double cost = ComputeEdgeCollapseCost(edge);
431   Объявляет — SimpEdgeType* e = edge;
432   Тело цикла — do
433     Объявляет — uint32 EdgeIndex = MeshManager.GetEdgeIndex(e);
434     Если (CollapseCostHeap.IsPresent(EdgeIndex))
436       Вызывает CollapseCostHeap.Update(cost, EdgeIndex)
438     Записывает в e значение e->next
432   Условие продолжения — (e != edge)
```

<a id="sym-326251"></a>

## SkeletalSimplifier::FMeshSimplifier::SimplifyMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifier.h, строка 444 · function

```
float SkeletalSimplifier::FMeshSimplifier::SimplifyMesh(TerminationCriterionType TerminationCriterion)
```

AST · строки 444–700

```
446 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshSimplifier::SimplifyMesh)
449 Вызывает InitCosts()
452 Объявляет — const bool bCheckDistance = (TerminationCriterion.MaxDistance < FLT_MAX);
454 Объявляет — TriPtrArray DirtyTris;
455 Объявляет — VertPtrArray DirtyVerts;
456 Объявляет — EdgePtrArray DirtyEdges;
458 Объявляет — double maxError = 0.0f;
459 Объявляет — float distError = 0.0f;
461 Цикл с условием — while (CollapseCostHeap.Num() > 0)
466   Объявляет — uint32 TopIndex = CollapseCostHeap.Top();
468   Объявляет — const double error = CollapseCostHeap.GetKey(TopIndex);
472   Объявляет — const int32 numTris = MeshManager.ReducedNumTris;
473   Объявляет — const int32 numVerts = MeshManager.ReducedNumVerts;
474   Если (TerminationCriterion(numTris, numVerts, error) || distError > TerminationCriterion.MaxDistance)
476     Выходит из ближайшего цикла или switch — break;
480   Записывает в maxError значение FMath::Max(maxError, error)
482   Вызывает CollapseCostHeap.Pop()
485   Объявляет — SimpEdgeType* TopEdgePtr = MeshManager.GetEdgePtr(TopIndex);
486   Вызывает checkSlow(TopEdgePtr)
490   Объявляет — EdgePtrArray CoincidentEdges;
491   Вызывает MeshManager.GetEdgesInGroup(*TopEdgePtr, CoincidentEdges)
493   Если (MeshManager.HasLockedVerts(TopEdgePtr) || MeshManager.IsLockedGroup(CoincidentEdges))
496     Переходит к следующей итерации — continue;
502   Вызывает MeshManager.GetAdjacentTopology(*TopEdgePtr, DirtyTris, DirtyVerts, DirtyEdges)
504   Объявляет — const int32 NumCoincidentEdges = CoincidentEdges.Num();
508   Объявляет — FSimplifierMeshManager::IdxArray InvalidCostIdxArray;
509   Объявляет — const int32 NumRemovedEdges = MeshManager.RemoveEdgeIfInvalid(CoincidentEdges, InvalidCostIdxArray);
512   Если (NumCoincidentEdges == NumRemovedEdges)
514     Переходит к следующей итерации — continue;
518   Если (MeshManager.IsRemoved(TopEdgePtr) || MeshManager.IsInvalid(TopEdgePtr))
521     Перебор — for (SimpEdgeType* EPtr : CoincidentEdges)
523       Если (EPtr && !MeshManager.IsRemoved(EPtr))
525         Записывает в TopEdgePtr значение EPtr
526         Выходит из ближайшего цикла или switch — break;
532   Если (MeshManager.IsRemoved(TopEdgePtr) || MeshManager.IsInvalid(TopEdgePtr))
534     Переходит к следующей итерации — continue;
546   Объявляет — EdgeUpdateTupleArray VertexUpdateArray;
547   Вызывает ComputeEdgeCollapseVertsAndFixBones(TopEdgePtr, VertexUpdateArray)
551   Если (bCheckDistance)
553     Объявляет — const FVector NewPos = (FVector)VertexUpdateArray[0].Get<2>().GetPos();
555     Объявляет — float Dist = 0.f;
556     Перебор — for (SimpTriType* Tri : DirtyTris)
558       Объявляет — FVector TriNorm = (FVector)Tri->GetNormal();
559       Объявляет — FVector PosToTri = NewPos - (FVector)Tri->verts[0]->GetPos();
560       Записывает в Dist значение FMath::Max(FMath::Abs(FVector::DotProduct(TriNorm, PosToTri)), Dist)
563     Записывает в distError значение FMath::Max(distError, Dist)
570   Цикл — for (int32 i = 0, Imax = VertexUpdateArray.Num(); i < Imax; ++i)
572     Объявляет — EdgeUpdateTuple& EdgeUpdate = VertexUpdateArray[i];
576     Объявляет — const MeshVertType& CollapsedAttributes = EdgeUpdate.Get<2>();
579     Объявляет — SimpVertType* VtxPtr = EdgeUpdate.Get<0>();
580     Если (VtxPtr != nullptr)
582       Вызывает MeshManager.UpdateVertexAttributes(*VtxPtr, CollapsedAttributes)
586     Записывает в VtxPtr значение EdgeUpdate.Get<1>()
587     Если (VtxPtr != nullptr)
589       Вызывает MeshManager.UpdateVertexAttributes(*VtxPtr, CollapsedAttributes)
600   Вызывает MeshManager.UpdateVertexAttriuteIDs(CoincidentEdges)
607   Цикл — for (int i = 0; i < NumCoincidentEdges; ++i)
609     Объявляет — SimpEdgeType* EdgePtr = CoincidentEdges[i];
611     Объявляет — bool bSkip = !EdgePtr || MeshManager.IsRemoved(EdgePtr);
613     Если (bSkip)
613       Переходит к следующей итерации — continue;
618     Объявляет — bool bCollapsed = MeshManager.CollapseEdge(EdgePtr, InvalidCostIdxArray);
621     Если (bCollapsed)
623       Записывает в CoincidentEdges[i] значение NULL
628     Вызывает MeshManager.RemoveEdgeIfInvalid(CoincidentEdges, InvalidCostIdxArray)
638   Вызывает MeshManager.MergeGroups(TopEdgePtr->v0, TopEdgePtr->v1)
641   Вызывает MeshManager.PropagateFlag<SIMP_LOCKED>(*TopEdgePtr->v1)
644   Вызывает MeshManager.PruneVerts<SIMP_REMOVED>(*TopEdgePtr->v1)
652   Вызывает DirtyTriQuadricCache(DirtyTris)
653   Вызывает DirtyVertAndEdgeQuadricsCache(DirtyVerts)
657   Вызывает MeshManager.RemoveIfDegenerate(DirtyTris)
662   Вызывает MeshManager.RemoveIfDegenerate(DirtyVerts)
667   Вызывает MeshManager.RemoveIfDegenerate(DirtyEdges, InvalidCostIdxArray)
672   Вызывает MeshManager.RebuildEdgeLinkLists(DirtyEdges)
675   Объявляет — int32 NumRemoved = InvalidCostIdxArray.Num();
676   Цикл — for (int32 i = 0; i < NumRemoved; ++i)
678     Вызывает CollapseCostHeap.Remove(InvalidCostIdxArray[i])
682   Вызывает UpdateEdgeCollapseCost(DirtyEdges)
684   Вызывает DirtyTris.Reset()
685   Вызывает DirtyVerts.Reset()
686   Вызывает DirtyEdges.Reset()
691 Объявляет — int32 NumTrisIJustRemoved = MeshManager.RemoveDegenerateTris();
695 Объявляет — int32 NumVertsIJustRemoved = MeshManager.RemoveDegenerateVerts();
699 Возвращает (bCheckDistance) ? distError : maxError
```

<a id="sym-326252"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::ArrayBase

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 30 · function

```
SkeletalSimplifier::LinearAlgebra::ArrayBase::ArrayBase()
```

Передаёт управление checkSlow с аргументами SIZE > 0. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает checkSlow(SIZE > 0)
```

<a id="sym-326253"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::Reset

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 35 · function

```
void SkeletalSimplifier::LinearAlgebra::ArrayBase::Reset()
```

AST · строки 35–38

```
37 Вызывает memset(Data, 0, sizeof(Data))
```

<a id="sym-326254"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::operator () 

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 41 · function

```
ScalarType & SkeletalSimplifier::LinearAlgebra::ArrayBase::operator () (const int32 idx)
```

Границы Ctags · строки 41–45

```
43 Вызывает checkSlow(-1 < idx && idx < SIZE)
44 Возвращает Data[idx]
```

<a id="sym-326255"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::operator () 

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 48 · function

```
const ScalarType & SkeletalSimplifier::LinearAlgebra::ArrayBase::operator () (const int32 idx) const
```

Границы Ctags · строки 48–52

```
50 Вызывает checkSlow(-1 < idx && idx < SIZE)
51 Возвращает Data[idx]
```

<a id="sym-326256"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::operator [] 

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 55 · function

```
ScalarType & SkeletalSimplifier::LinearAlgebra::ArrayBase::operator [] (const int32 idx)
```

Границы Ctags · строки 55–55

```
55 Возвращает operator()(idx)
```

<a id="sym-326257"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::operator [] 

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 56 · function

```
const ScalarType & SkeletalSimplifier::LinearAlgebra::ArrayBase::operator [] (const int32 idx) const
```

Границы Ctags · строки 56–56

```
56 Возвращает operator()(idx)
```

<a id="sym-326258"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::operator =

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 58 · function

```
DerivedType & SkeletalSimplifier::LinearAlgebra::ArrayBase::operator =(const DerivedType & other)
```

Границы Ctags · строки 58–62

```
60 Вызывает memcpy(Data, other.Data, sizeof(Data))
61 Возвращает *static_cast<DerivedType*>(this)
```

<a id="sym-326259"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::operator +=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 66 · function

```
DerivedType & SkeletalSimplifier::LinearAlgebra::ArrayBase::operator +=(const DerivedType & other)
```

Границы Ctags · строки 66–70

```
68 Цикл — for (int32 i = 0; i < SIZE; ++i)
68   Обновляет Data[i] операцией += с other[i]
69 Возвращает *static_cast<DerivedType*>(this)
```

<a id="sym-326260"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::operator -=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 72 · function

```
DerivedType & SkeletalSimplifier::LinearAlgebra::ArrayBase::operator -=(const DerivedType & other)
```

Границы Ctags · строки 72–76

```
74 Цикл — for (int32 i = 0; i < SIZE; ++i)
74   Обновляет Data[i] операцией -= с other[i]
75 Возвращает *static_cast<DerivedType*>(this)
```

<a id="sym-326261"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::operator *=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 78 · function

```
DerivedType & SkeletalSimplifier::LinearAlgebra::ArrayBase::operator *=(double Scalar)
```

Границы Ctags · строки 78–82

```
80 Цикл — for (int32 i = 0; i < SIZE; ++i)
80   Обновляет Data[i] операцией *= с Scalar
81 Возвращает *static_cast<DerivedType*>(this)
```

<a id="sym-326262"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::operator +

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 84 · function

```
DerivedType SkeletalSimplifier::LinearAlgebra::ArrayBase::operator +(const DerivedType & other) const
```

AST · строки 84–90

```
86 Объявляет — DerivedType Result(*this);
87 Обновляет Result операцией += с other
89 Возвращает Result
```

<a id="sym-326263"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::operator -

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 92 · function

```
DerivedType SkeletalSimplifier::LinearAlgebra::ArrayBase::operator -(const DerivedType & other) const
```

AST · строки 92–98

```
94 Объявляет — DerivedType Result(*this);
95 Обновляет Result операцией -= с other
97 Возвращает Result
```

<a id="sym-326264"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::Num

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 101 · function

```
int32 SkeletalSimplifier::LinearAlgebra::ArrayBase::Num() const
```

AST · строки 101–101

```
101 Возвращает SIZE
```

<a id="sym-326265"></a>

## SkeletalSimplifier::LinearAlgebra::ArrayBase::L2NormSqr

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 103 · function

```
ScalarType SkeletalSimplifier::LinearAlgebra::ArrayBase::L2NormSqr() const
```

AST · строки 103–112

```
105 Объявляет — ScalarType Result = 0.;
107 Цикл — for (int32 i = 0; i < SIZE; ++i)
109   Обновляет Result операцией += с Data[i] * Data[i]
111 Возвращает Result
```

<a id="sym-326266"></a>

## SkeletalSimplifier::LinearAlgebra::Vec3d::Vec3d

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 127 · function

```
SkeletalSimplifier::LinearAlgebra::Vec3d::Vec3d()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–131

```
130 Вызывает Reset()
```

<a id="sym-326267"></a>

## SkeletalSimplifier::LinearAlgebra::Vec3d::Vec3d

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 133 · function

```
SkeletalSimplifier::LinearAlgebra::Vec3d::Vec3d(double x,double y,double z)
```

AST · строки 133–136

```
135 Записывает в Data[0] значение x
135 Записывает в Data[1] значение y
135 Записывает в Data[2] значение z
```

<a id="sym-326268"></a>

## SkeletalSimplifier::LinearAlgebra::Vec3d::Vec3d

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 138 · function

```
SkeletalSimplifier::LinearAlgebra::Vec3d::Vec3d(const MyBase & base)
```

AST · строки 138–140

```
138 Инициализирует — : MyBase(base)
140 Пустое тело функции.
```

<a id="sym-326269"></a>

## SkeletalSimplifier::LinearAlgebra::Vec3d::Vec3d

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 142 · function

```
SkeletalSimplifier::LinearAlgebra::Vec3d::Vec3d(const FVector3f & fvec)
```

AST · строки 142–145

```
144 Записывает в Data[0] значение fvec[0]
144 Записывает в Data[1] значение fvec[1]
144 Записывает в Data[2] значение fvec[2]
```

<a id="sym-326270"></a>

## SkeletalSimplifier::LinearAlgebra::Vec3d::Vec3d

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 147 · function

```
SkeletalSimplifier::LinearAlgebra::Vec3d::Vec3d(const FVector3d & fvec)
```

AST · строки 147–150

```
149 Записывает в Data[0] значение fvec[0]
149 Записывает в Data[1] значение fvec[1]
149 Записывает в Data[2] значение fvec[2]
```

<a id="sym-326271"></a>

## SkeletalSimplifier::LinearAlgebra::Vec3d::Zero

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 155 · function

```
void SkeletalSimplifier::LinearAlgebra::Vec3d::Zero()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает Reset()
```

<a id="sym-326272"></a>

## SkeletalSimplifier::LinearAlgebra::Vec3d::operator ==

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 163 · function

```
bool SkeletalSimplifier::LinearAlgebra::Vec3d::operator ==(const Vec3d & other) const
```

AST · строки 163–166

```
165 Возвращает (Data[0] == other[0] && Data[1] == other[1] && Data[2] == other[2])
```

<a id="sym-326273"></a>

## SkeletalSimplifier::LinearAlgebra::Vec3d::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 171 · function

```
Vec3d SkeletalSimplifier::LinearAlgebra::Vec3d::operator *(double Scalar)
```

AST · строки 171–176

```
173 Объявляет — Vec3d Result(*this);
174 Обновляет Result операцией *= с Scalar
175 Возвращает Result
```

<a id="sym-326274"></a>

## SkeletalSimplifier::LinearAlgebra::Vec3d::LengthSqrd

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 181 · function

```
double SkeletalSimplifier::LinearAlgebra::Vec3d::LengthSqrd() const
```

AST · строки 181–184

```
183 Возвращает Data[0] * Data[0] + Data[1] * Data[1] + Data[2] * Data[2]
```

<a id="sym-326275"></a>

## SkeletalSimplifier::LinearAlgebra::Vec3d::DotProduct

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 189 · function

```
double SkeletalSimplifier::LinearAlgebra::Vec3d::DotProduct(const Vec3d & other) const
```

AST · строки 189–192

```
191 Возвращает Data[0] * other[0] + Data[1] * other[1] + Data[2] * other[2]
```

<a id="sym-326276"></a>

## SkeletalSimplifier::LinearAlgebra::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 196 · function

```
Vec3d SkeletalSimplifier::LinearAlgebra::operator *(double Scalar,Vec3d B)
```

AST · строки 196–200

```
198 Обновляет B операцией *= с Scalar
199 Возвращает B
```

<a id="sym-326277"></a>

## SkeletalSimplifier::LinearAlgebra::NormalizeVector

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 210 · function

```
bool SkeletalSimplifier::LinearAlgebra::NormalizeVector(Vec3d & Vect)
```

AST · строки 210–222

```
212 Объявляет — double LengthSqrd = Vect.LengthSqrd();
213 Объявляет — double temp = std::sqrt(LengthSqrd);
214 Объявляет — bool Success = (FMath::Abs(temp) > 1.e-8);
215 Если (Success)
217   Записывает в temp значение 1. / temp
219   Обновляет Vect операцией *= с temp
221 Возвращает Success
```

<a id="sym-326278"></a>

## SkeletalSimplifier::LinearAlgebra::CrossProduct

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 233 · function

```
Vec3d SkeletalSimplifier::LinearAlgebra::CrossProduct(const Vec3d & tmpA,const Vec3d & tmpB)
```

AST · строки 233–239

```
235 Объявляет — Vec3d Result( tmpA[1] * tmpB[2] - tmpA[2] * tmpB[1], tmpA[2] * tmpB[0] - tmpA[0] * tmpB[2], tmpA[0] * tmpB[1] - tmpA[1] * tmpB[0] );
238 Возвращает Result
```

<a id="sym-326279"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::SymmetricMatrix

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 250 · function

```
SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::SymmetricMatrix()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 250–254

```
253 Вызывает Reset()
```

<a id="sym-326280"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::SymmetricMatrix

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 259 · function

```
SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::SymmetricMatrix(double a11,double a12,double a13,double a22,double a23,double a33)
```

AST · строки 259–266

```
263 Записывает в Data[0] значение a11
263 Записывает в Data[1] значение a12
263 Записывает в Data[2] значение a13
264 Записывает в Data[3] значение a22
264 Записывает в Data[4] значение a23
265 Записывает в Data[5] значение a33
```

<a id="sym-326281"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::SymmetricMatrix

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 268 · function

```
SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::SymmetricMatrix(const MyBase & base)
```

AST · строки 268–270

```
268 Инициализирует — : MyBase(base)
270 Пустое тело функции.
```

<a id="sym-326282"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::operator ()

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 278 · function

```
SymmetricMatrix::ScalarType SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::operator ()(int32 i,int32 j) const
```

AST · строки 278–283

```
280 Вызывает checkSlow(-1 < i && i < 3 && -1 < j && j < 3)
281 Объявляет — const int32 Idx = Mapping[j + i * 3];
282 Возвращает Data[Idx]
```

<a id="sym-326283"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::operator ()

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 290 · function

```
SymmetricMatrix::ScalarType & SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::operator ()(int32 i,int32 j)
```

Границы Ctags · строки 290–295

```
292 Вызывает checkSlow(-1 < i && i < 3 && -1 < j && j < 3)
293 Объявляет — const int32 Idx = Mapping[j + i * 3];
294 Возвращает Data[Idx]
```

<a id="sym-326284"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 305 · function

```
Vec3d SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::operator *(const Vec3d & Vect) const
```

AST · строки 305–314

```
307 Объявляет — Vec3d Result( Vect[0] * Data[0] + Vect[1] * Data[1] + Vect[2] * Data[2], Vect[0] * Data[1] + Vect[1] * Data[3] + Vect[2] * Data[4], Vect[0] * Data[2] + Vect[1] * Data[4] + Vect[2] * Data[5] );
313 Возвращает Result
```

<a id="sym-326285"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 324 · function

```
SymmetricMatrix SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::operator *(const SymmetricMatrix & Other) const
```

AST · строки 324–330

```
326 Объявляет — SymmetricMatrix Result( Data[0] * Other[0] + Data[1] * Other[1] + Data[2] * Other[2], Data[0] * Other[1] + Data[1] * Other[3] + Data[2] * Other[4], Data[0] * Other[2] + Data[1] * Other[4] + Data[2] * Other[5], Data[1] * Other[1] + Data[3] * Other[3] + Data[4] * Other[4], Data[1] * Other[2] + Data[3] * Other[4] + Data[4] * Other[5], Data[2] * Other[2] + Data[4] * Other[4] + Data[5] * Other[5] );
329 Возвращает Result
```

<a id="sym-326286"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 340 · function

```
SymmetricMatrix SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::operator *(const double Scalar) const
```

AST · строки 340–345

```
342 Объявляет — SymmetricMatrix Result(*this);
343 Обновляет Result операцией *= с Scalar
344 Возвращает Result
```

<a id="sym-326287"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::Zero

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 351 · function

```
void SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::Zero()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает Reset()
```

<a id="sym-326288"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::Identity

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 359 · function

```
void SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::Identity()
```

AST · строки 359–364

```
361 Записывает в Data[0] значение 1.
361 Записывает в Data[1] значение 0.
361 Записывает в Data[2] значение 0.
362 Записывает в Data[3] значение 1.
362 Записывает в Data[4] значение 0.
363 Записывает в Data[5] значение 1.
```

<a id="sym-326289"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::Det

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 369 · function

```
SymmetricMatrix::ScalarType SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::Det() const
```

AST · строки 369–377

```
372 Возвращает -Data[2] * Data[2] * Data[3] + 2. * Data[1] * Data[2] * Data[4] + -Data[0] * Data[4] * Data[4] + -Data[1] * Data[1] * Data[5] + Data[0] * Data[3] * Data[5]
```

<a id="sym-326290"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::Inverse

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 388 · function

```
SymmetricMatrix SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::Inverse(bool & Success,double Threshold=1.e-8) const
```

AST · строки 388–403

```
390 Объявляет — SymmetricMatrix Result( -Data[4] * Data[4] + Data[3] * Data[5], Data[2] * Data[4] - Data[1] * Data[5], -Data[2] * Data[3] + Data[1] * Data[4], -Data[2] * Data[2] + Data[0] * Data[5], Data[1] * Data[2] - Data[0] * Data[4], -Data[1] * Data[1] + Data[0] * Data[3] );
394 Объявляет — double InvDet = Det();
395 Записывает в Success значение (FMath::Abs(InvDet) > Threshold)
397 Записывает в InvDet значение 1. / InvDet
400 Обновляет Result операцией *= с InvDet
402 Возвращает Result
```

<a id="sym-326291"></a>

## SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::Inverse

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 411 · function

```
SymmetricMatrix SkeletalSimplifier::LinearAlgebra::SymmetricMatrix::Inverse() const
```

AST · строки 411–415

```
413 Объявляет — bool Success;
414 Возвращает Inverse(Success)
```

<a id="sym-326292"></a>

## SkeletalSimplifier::LinearAlgebra::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 429 · function

```
SymmetricMatrix SkeletalSimplifier::LinearAlgebra::operator *(double Scalar,SymmetricMatrix Mat)
```

AST · строки 429–432

```
431 Возвращает Mat * Scalar
```

<a id="sym-326293"></a>

## SkeletalSimplifier::LinearAlgebra::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 442 · function

```
Vec3d SkeletalSimplifier::LinearAlgebra::operator *(const Vec3d & LhsVector,const SymmetricMatrix & SymMatrix)
```

AST · строки 442–447

```
446 Возвращает SymMatrix * LhsVector
```

<a id="sym-326294"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::DMatrix

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 457 · function

```
SkeletalSimplifier::LinearAlgebra::DMatrix::DMatrix()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 457–460

```
459 Вызывает Reset()
```

<a id="sym-326295"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::DMatrix

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 464 · function

```
SkeletalSimplifier::LinearAlgebra::DMatrix::DMatrix(double a11,double a12,double a13,double a21,double a22,double a23,double a31,double a32,double a33)
```

AST · строки 464–471

```
468 Записывает в Data[0] значение a11
468 Записывает в Data[1] значение a12
468 Записывает в Data[2] значение a13
469 Записывает в Data[3] значение a21
469 Записывает в Data[4] значение a22
469 Записывает в Data[5] значение a23
470 Записывает в Data[6] значение a31
470 Записывает в Data[7] значение a32
470 Записывает в Data[8] значение a33
```

<a id="sym-326296"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::DMatrix

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 476 · function

```
SkeletalSimplifier::LinearAlgebra::DMatrix::DMatrix(const Vec3d & Row0,const Vec3d & Row1,const Vec3d & Row2)
```

AST · строки 476–483

```
480 Записывает в Data[0] значение Row0[0]
480 Записывает в Data[1] значение Row0[1]
480 Записывает в Data[2] значение Row0[2]
481 Записывает в Data[3] значение Row1[0]
481 Записывает в Data[4] значение Row1[1]
481 Записывает в Data[5] значение Row1[2]
482 Записывает в Data[6] значение Row2[0]
482 Записывает в Data[7] значение Row2[1]
482 Записывает в Data[8] значение Row2[2]
```

<a id="sym-326297"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::operator ()

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 491 · function

```
DMatrix::ScalarType SkeletalSimplifier::LinearAlgebra::DMatrix::operator ()(int32 i,int32 j) const
```

AST · строки 491–495

```
493 Вызывает checkSlow(-1 < i && i < 3 && -1 < j && j < 3)
494 Возвращает Data[j + i * 3]
```

<a id="sym-326298"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::operator ()

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 497 · function

```
DMatrix::ScalarType & SkeletalSimplifier::LinearAlgebra::DMatrix::operator ()(int32 i,int32 j)
```

Границы Ctags · строки 497–501

```
499 Вызывает checkSlow(-1 < i && i < 3 && -1 < j && j < 3)
500 Возвращает Data[j + i * 3]
```

<a id="sym-326299"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 511 · function

```
Vec3d SkeletalSimplifier::LinearAlgebra::DMatrix::operator *(const Vec3d & Vect) const
```

AST · строки 511–520

```
513 Объявляет — Vec3d Result( Vect(0) * Data[0] + Vect(1) * Data[1] + Vect(2) * Data[2], Vect(0) * Data[3] + Vect(1) * Data[4] + Vect(2) * Data[5], Vect(0) * Data[6] + Vect(1) * Data[7] + Vect(2) * Data[8] );
519 Возвращает Result
```

<a id="sym-326300"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 530 · function

```
DMatrix SkeletalSimplifier::LinearAlgebra::DMatrix::operator *(const DMatrix & B) const
```

AST · строки 530–540

```
533 Объявляет — DMatrix Result( Data[0] * B[0] + Data[1] * B[3] + Data[2] * B[6], Data[0] * B[1] + Data[1] * B[4] + Data[2] * B[7], Data[0] * B[2] + Data[1] * B[5] + Data[2] * B[8] , Data[3] * B[0] + Data[4] * B[3] + Data[5] * B[6], Data[3] * B[1] + Data[4] * B[4] + Data[5] * B[7], Data[3] * B[2] + Data[4] * B[5] + Data[5] * B[8] , Data[6] * B[0] + Data[7] * B[3] + Data[8] * B[6], Data[6] * B[1] + Data[7] * B[4] + Data[8] * B[7], Data[6] * B[2] + Data[7] * B[5] + Data[8] * B[8] );
539 Возвращает Result
```

<a id="sym-326301"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::Identity

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 545 · function

```
void SkeletalSimplifier::LinearAlgebra::DMatrix::Identity()
```

AST · строки 545–550

```
547 Записывает в Data[0] значение 1.
547 Записывает в Data[1] значение 0.
547 Записывает в Data[2] значение 0.
548 Записывает в Data[3] значение 0.
548 Записывает в Data[4] значение 1.
548 Записывает в Data[5] значение 0.
549 Записывает в Data[6] значение 0.
549 Записывает в Data[7] значение 0.
549 Записывает в Data[8] значение 1.
```

<a id="sym-326302"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::Det

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 555 · function

```
DMatrix::ScalarType SkeletalSimplifier::LinearAlgebra::DMatrix::Det() const
```

AST · строки 555–565

```
558 Возвращает -Data[2] * Data[4] * Data[6] + Data[1] * Data[5] * Data[6] + Data[2] * Data[3] * Data[7] + -Data[0] * Data[5] * Data[7] + -Data[1] * Data[3] * Data[8] + Data[0] * Data[4] * Data[8]
```

<a id="sym-326303"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::Inverse

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 574 · function

```
DMatrix SkeletalSimplifier::LinearAlgebra::DMatrix::Inverse(bool & sucess,double threshold=1.e-8) const
```

AST · строки 574–590

```
576 Объявляет — DMatrix Result( -Data[5] * Data[7] + Data[4] * Data[8], Data[2] * Data[7] - Data[1] * Data[8], -Data[2] * Data[4] + Data[1] * Data[5] , Data[5] * Data[6] - Data[3] * Data[8], -Data[2] * Data[6] + Data[0] * Data[8], Data[2] * Data[3] - Data[0] * Data[5] , -Data[4] * Data[6] + Data[3] * Data[7], Data[1] * Data[6] - Data[0] * Data[7], -Data[1] * Data[3] + Data[0] * Data[4] );
582 Объявляет — double InvDet = Det();
583 Записывает в sucess значение (FMath::Abs(InvDet) > threshold)
585 Записывает в InvDet значение 1. / InvDet
587 Обновляет Result операцией *= с InvDet
589 Возвращает Result
```

<a id="sym-326304"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::Inverse

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 598 · function

```
DMatrix SkeletalSimplifier::LinearAlgebra::DMatrix::Inverse() const
```

AST · строки 598–602

```
600 Объявляет — bool tmp;
601 Возвращает Inverse(tmp)
```

<a id="sym-326305"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::RowSum

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 607 · function

```
Vec3d SkeletalSimplifier::LinearAlgebra::DMatrix::RowSum() const
```

AST · строки 607–614

```
609 Объявляет — Vec3d Result( Data[0] + Data[1] + Data[2], Data[3] + Data[4] + Data[5], Data[6] + Data[7] + Data[8] );
613 Возвращает Result
```

<a id="sym-326306"></a>

## SkeletalSimplifier::LinearAlgebra::DMatrix::ColSum

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 619 · function

```
Vec3d SkeletalSimplifier::LinearAlgebra::DMatrix::ColSum() const
```

AST · строки 619–625

```
621 Объявляет — Vec3d Result( Data[0] + Data[3] + Data[6], Data[1] + Data[4] + Data[7], Data[2] + Data[5] + Data[8] );
624 Возвращает Result
```

<a id="sym-326307"></a>

## SkeletalSimplifier::LinearAlgebra::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 633 · function

```
Vec3d SkeletalSimplifier::LinearAlgebra::operator *(const Vec3d & VecTranspose,const DMatrix & M)
```

AST · строки 633–640

```
635 Объявляет — Vec3d Result( M[0] * VecTranspose[0] + M[3] * VecTranspose[1] + M[6] * VecTranspose[2], M[1] * VecTranspose[0] + M[4] * VecTranspose[1] + M[7] * VecTranspose[2], M[2] * VecTranspose[0] + M[5] * VecTranspose[1] + M[8] * VecTranspose[2] );
639 Возвращает Result
```

<a id="sym-326308"></a>

## SkeletalSimplifier::LinearAlgebra::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 645 · function

```
DMatrix SkeletalSimplifier::LinearAlgebra::operator *(const DMatrix & Dm,const SymmetricMatrix & Sm)
```

AST · строки 645–653

```
647 Объявляет — DMatrix Result( Sm[0] * Dm[0] + Sm[1] * Dm[1] + Sm[2] * Dm[2], Sm[1] * Dm[0] + Sm[3] * Dm[1] + Sm[4] * Dm[2], Sm[2] * Dm[0] + Sm[4] * Dm[1] + Sm[5] * Dm[2] , Sm[0] * Dm[3] + Sm[1] * Dm[4] + Sm[2] * Dm[5], Sm[1] * Dm[3] + Sm[3] * Dm[4] + Sm[4] * Dm[5], Sm[2] * Dm[3] + Sm[4] * Dm[4] + Sm[5] * Dm[5] , Sm[0] * Dm[6] + Sm[1] * Dm[7] + Sm[2] * Dm[8], Sm[1] * Dm[6] + Sm[3] * Dm[7] + Sm[4] * Dm[8], Sm[2] * Dm[6] + Sm[4] * Dm[7] + Sm[5] * Dm[8] );
652 Возвращает Result
```

<a id="sym-326309"></a>

## SkeletalSimplifier::LinearAlgebra::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 658 · function

```
DMatrix SkeletalSimplifier::LinearAlgebra::operator *(const SymmetricMatrix & Sm,const DMatrix & Dm)
```

AST · строки 658–665

```
660 Объявляет — DMatrix Result( Sm[0] * Dm[0] + Sm[1] * Dm[3] + Sm[2] * Dm[6], Sm[0] * Dm[1] + Sm[1] * Dm[4] + Sm[2] * Dm[7], Sm[0] * Dm[2] + Sm[1] * Dm[5] + Sm[2] * Dm[8] , Sm[1] * Dm[0] + Sm[3] * Dm[3] + Sm[4] * Dm[6], Sm[1] * Dm[1] + Sm[3] * Dm[4] + Sm[4] * Dm[7], Sm[1] * Dm[2] + Sm[3] * Dm[5] + Sm[4] * Dm[8] , Sm[2] * Dm[0] + Sm[4] * Dm[3] + Sm[5] * Dm[6], Sm[2] * Dm[1] + Sm[4] * Dm[4] + Sm[5] * Dm[7], Sm[2] * Dm[2] + Sm[4] * Dm[5] + Sm[5] * Dm[8] );
664 Возвращает Result
```

<a id="sym-326310"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::SparseVecD

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 677 · function

```
SkeletalSimplifier::LinearAlgebra::SparseVecD::SparseVecD()
```

AST · строки 677–678

```
678 Пустое тело функции.
```

<a id="sym-326311"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::SparseVecD

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 680 · function

```
SkeletalSimplifier::LinearAlgebra::SparseVecD::SparseVecD(const SparseVecD & Other)
```

Выполняет присваивание SparseData из Other.SparseData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 680–683

```
682 Записывает в SparseData значение Other.SparseData
```

<a id="sym-326312"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::bIsEmpty

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 688 · function

```
bool SkeletalSimplifier::LinearAlgebra::SparseVecD::bIsEmpty() const
```

AST · строки 688–691

```
690 Возвращает (0 == SparseData.Num())
```

<a id="sym-326313"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::Reset

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 696 · function

```
void SkeletalSimplifier::LinearAlgebra::SparseVecD::Reset()
```

AST · строки 696–699

```
698 Записывает в SparseData значение SparseContainer()
```

<a id="sym-326314"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::SetElement

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 704 · function

```
void SkeletalSimplifier::LinearAlgebra::SparseVecD::SetElement(const int32 j,double Value)
```

Передаёт управление SparseData.Add с аргументами j, Value. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает SparseData.Add(j, Value)
```

<a id="sym-326315"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::GetElement

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 713 · function

```
double SkeletalSimplifier::LinearAlgebra::SparseVecD::GetElement(const int32 j) const
```

AST · строки 713–718

```
715 Объявляет — const double* Result = SparseData.Find(j);
717 Возвращает (Result != nullptr) ? *Result : 0.
```

<a id="sym-326316"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::operator =

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 723 · function

```
SparseVecD & SkeletalSimplifier::LinearAlgebra::SparseVecD::operator =(const SparseVecD & Other)
```

Границы Ctags · строки 723–727

```
725 Записывает в SparseData значение Other.SparseData
726 Возвращает *this
```

<a id="sym-326317"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::operator +=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 732 · function

```
SparseVecD & SkeletalSimplifier::LinearAlgebra::SparseVecD::operator +=(const SparseVecD & other)
```

Границы Ctags · строки 732–740

```
734 Цикл — for (auto citer = other.SparseData.CreateConstIterator(); citer ; ++citer)
736   Вызывает AddToElement(citer->Key, citer->Value)
739 Возвращает *this
```

<a id="sym-326318"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::operator *=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 745 · function

```
SparseVecD & SkeletalSimplifier::LinearAlgebra::SparseVecD::operator *=(const double Scalar)
```

Границы Ctags · строки 745–753

```
747 Цикл — for (auto iter = SparseData.CreateIterator(); iter; ++iter)
749   Обновляет iter->Value операцией *= с Scalar
752 Возвращает *this
```

<a id="sym-326319"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::operator ==

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 758 · function

```
bool SkeletalSimplifier::LinearAlgebra::SparseVecD::operator ==(const SparseVecD & Other) const
```

AST · строки 758–775

```
761 Возвращает SparseData.OrderIndependentCompareEqual(Other.SparseData)
763 Ветка препроцессора — #if 0
766   Объявляет — bool bEqual = (SparseData.Num() == Other.SparseData.Num());
768   Цикл — for (auto citer = SparseData.CreateConstIterator(), citerOther = Other.SparseData.CreateConstIterator(); bEqual && citer; ++citer, ++citerOther)
770     Записывает в bEqual значение bEqual && (citer->Key == citerOther->Key) && (citer->Value == citerOther->Value)
773   Возвращает bEqual
```

<a id="sym-326320"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::operator !=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 777 · function

```
bool SkeletalSimplifier::LinearAlgebra::SparseVecD::operator !=(const SparseVecD & Other) const
```

AST · строки 777–780

```
779 Возвращает !operator==(Other)
```

<a id="sym-326321"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::DotProduct

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 785 · function

```
double SkeletalSimplifier::LinearAlgebra::SparseVecD::DotProduct(const SparseVecD & Other) const
```

AST · строки 785–794

```
787 Объявляет — double Result = 0.;
788 Цикл — for (auto citer = SparseData.CreateConstIterator(); citer; ++citer)
790   Обновляет Result операцией += с (citer->Value) * Other.GetElement(citer->Key)
793 Возвращает Result
```

<a id="sym-326322"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::L2NormSqr

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 799 · function

```
double SkeletalSimplifier::LinearAlgebra::SparseVecD::L2NormSqr() const
```

AST · строки 799–810

```
801 Объявляет — double Result = 0.;
802 Цикл — for (auto citer = SparseData.CreateConstIterator(); citer; ++citer)
804   Объявляет — const double Value = citer->Value;
805   Обновляет Result операцией += с Value * Value
808 Возвращает Result
```

<a id="sym-326323"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::SumValues

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 815 · function

```
double SkeletalSimplifier::LinearAlgebra::SparseVecD::SumValues() const
```

AST · строки 815–825

```
817 Объявляет — double Result = 0.;
818 Цикл — for (auto citer = SparseData.CreateConstIterator(); citer; ++citer)
820   Объявляет — const double Value = citer->Value;
821   Обновляет Result операцией += с Value
824 Возвращает Result
```

<a id="sym-326324"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::GetData

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 830 · function

```
SparseVecD::SparseContainer & SkeletalSimplifier::LinearAlgebra::SparseVecD::GetData()
```

Границы Ctags · строки 830–830

```
830 Возвращает SparseData
```

<a id="sym-326325"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::GetData

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 831 · function

```
const SparseVecD::SparseContainer & SkeletalSimplifier::LinearAlgebra::SparseVecD::GetData() const
```

Границы Ctags · строки 831–831

```
831 Возвращает SparseData
```

<a id="sym-326326"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::Num

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 837 · function

```
int32 SkeletalSimplifier::LinearAlgebra::SparseVecD::Num() const
```

Возвращает результат SparseData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–837

```
837 Возвращает SparseData.Num()
```

<a id="sym-326327"></a>

## SkeletalSimplifier::LinearAlgebra::SparseVecD::AddToElement

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 841 · function

```
void SkeletalSimplifier::LinearAlgebra::SparseVecD::AddToElement(const int32 j,const double Value)
```

AST · строки 841–852

```
843 Объявляет — double* Data = SparseData.Find(j);
844 Если (Data != nullptr)
846   Обновляет *Data операцией += с Value
848 Иначе
850   Вызывает SparseData.Add(j, Value)
```

<a id="sym-326328"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::TDenseArrayWrapper

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 868 · function

```
SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::TDenseArrayWrapper(DataType * data,int32 size)
```

AST · строки 868–872

```
870 Записывает в Data значение data
871 Записывает в Size значение size
```

<a id="sym-326329"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::TDenseArrayWrapper

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 874 · function

```
SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::TDenseArrayWrapper(TArrayView<DataType> InArrayView)
```

AST · строки 874–878

```
876 Записывает в Data значение InArrayView.GetData()
877 Записывает в Size значение InArrayView.Num()
```

<a id="sym-326330"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::Num

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 880 · function

```
int32 SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::Num() const
```

AST · строки 880–880

```
880 Возвращает Size
```

<a id="sym-326331"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::SetElement

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 882 · function

```
void SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::SetElement(const int32 j,const DataType Value)
```

AST · строки 882–882

```
882 Вызывает checkSlow(j < Size)
882 Записывает в Data[j] значение Value
```

<a id="sym-326332"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::GetElement

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 883 · function

```
DataType SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::GetElement(const int32 j) const
```

AST · строки 883–883

```
883 Вызывает checkSlow(j < Size)
883 Возвращает Data[j]
```

<a id="sym-326333"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator [] 

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 885 · function

```
DataType & SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator [] (const int32 j)
```

Границы Ctags · строки 885–885

```
885 Вызывает checkSlow(j < Size)
885 Возвращает Data[j]
```

<a id="sym-326334"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator [] 

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 886 · function

```
DataType SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator [] (const int32 j) const
```

AST · строки 886–886

```
886 Вызывает checkSlow(j < Size)
886 Возвращает Data[j]
```

<a id="sym-326335"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator () 

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 887 · function

```
DataType & SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator () (const int32 j)
```

Границы Ctags · строки 887–887

```
887 Возвращает operator[](j)
```

<a id="sym-326336"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator () 

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 888 · function

```
DataType SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator () (const int32 j) const
```

AST · строки 888–888

```
888 Возвращает operator[](j)
```

<a id="sym-326337"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator *=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 890 · function

```
TDenseArrayWrapper & SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator *=(double Scalar)
```

Границы Ctags · строки 890–896

```
892 Объявляет — int32 Num = Size;
893 Цикл — for (int32 i = 0; i < Num; ++i)
893   Обновляет Data[i] операцией *= с Scalar
895 Возвращает *this
```

<a id="sym-326338"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator +=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 897 · function

```
TDenseArrayWrapper & SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator +=(const TDenseArrayWrapper & Other)
```

Границы Ctags · строки 897–905

```
899 Объявляет — int32 Num = Size;
900 Вызывает checkSlow(Num == Other.Num())
902 Цикл — for (int32 i = 0; i < Num; ++i)
902   Обновляет Data[i] операцией += с Other.Data[i]
904 Возвращает *this
```

<a id="sym-326339"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::DotProduct

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 908 · function

```
DataType SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::DotProduct(const TDenseArrayWrapper & Other) const
```

AST · строки 908–919

```
910 Объявляет — int32 Num = FMath::Min(Size, Other.Num());
912 Объявляет — double Result = 0.;
913 Цикл — for (int32 i = 0; i < Num; ++i)
915   Обновляет Result операцией += с Data[i] * Other[i]
918 Возвращает Result
```

<a id="sym-326340"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::L2NormSqr

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 921 · function

```
double SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::L2NormSqr() const
```

Возвращает результат DotProduct с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 921–924

```
923 Возвращает DotProduct(*this)
```

<a id="sym-326341"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator ==

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 926 · function

```
bool SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator ==(const TDenseArrayWrapper & Other) const
```

AST · строки 926–937

```
928 Объявляет — int32 Num = Size;
929 Объявляет — bool Result = (Num == Other.Size);
931 Цикл — for (int32 i = 0; i < Num && Result; ++i)
933   Записывает в Result значение Result && (Data[i] == Other.Data[i])
936 Возвращает Result
```

<a id="sym-326342"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator !=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 939 · function

```
bool SkeletalSimplifier::LinearAlgebra::TDenseArrayWrapper::operator !=(const TDenseArrayWrapper & Other) const
```

AST · строки 939–942

```
941 Возвращает !operator==(Other)
```

<a id="sym-326343"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseVecD::TDenseVecD

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 969 · function

```
SkeletalSimplifier::LinearAlgebra::TDenseVecD::TDenseVecD()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 969–972

```
971 Вызывает Reset()
```

<a id="sym-326344"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseVecD::TDenseVecD

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 977 · function

```
SkeletalSimplifier::LinearAlgebra::TDenseVecD::TDenseVecD(const TDenseArrayWrapper<float> & FloatArrayWrapper)
```

AST · строки 977–986

```
979 Объявляет — int32 NumElements = FloatArrayWrapper.Num();
980 Вызывает checkSlow(NumElements == SIZE)
982 Цикл — for (int32 i = 0; i < SIZE; ++i)
984   Записывает в Data[i] значение FloatArrayWrapper[i]
```

<a id="sym-326345"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseVecD::TDenseVecD

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 988 · prototype

```
SkeletalSimplifier::LinearAlgebra::TDenseVecD::TDenseVecD(const TDenseVecD & Other)
```

Явное объявление · строки 988–988

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-326346"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseVecD::operator =

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 989 · prototype

```
TDenseVecD & SkeletalSimplifier::LinearAlgebra::TDenseVecD::operator =(const TDenseVecD & Other)
```

Явное объявление · строки 989–989

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-326347"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseVecD::SetElement

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 991 · function

```
void SkeletalSimplifier::LinearAlgebra::TDenseVecD::SetElement(const int32 j,const double Value)
```

AST · строки 991–991

```
991 Записывает в MyBase::operator[](j) значение Value
```

<a id="sym-326348"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseVecD::GetElement

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 992 · function

```
ScalarType SkeletalSimplifier::LinearAlgebra::TDenseVecD::GetElement(const int32 j) const
```

AST · строки 992–992

```
992 Возвращает MyBase::operator[](j)
```

<a id="sym-326349"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseVecD::DotProduct

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1000 · function

```
double SkeletalSimplifier::LinearAlgebra::TDenseVecD::DotProduct(const TDenseVecD & Other) const
```

AST · строки 1000–1009

```
1002 Объявляет — double Result = 0.;
1003 Цикл — for (int32 i = 0; i < SIZE; ++i)
1005   Обновляет Result операцией += с Data[i] * Other[i]
1008 Возвращает Result
```

<a id="sym-326350"></a>

## SkeletalSimplifier::LinearAlgebra::SparseBMatrix::Reset

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1028 · function

```
void SkeletalSimplifier::LinearAlgebra::SparseBMatrix::Reset()
```

AST · строки 1028–1032

```
1030 Записывает в SparseData значение SparseContainer()
```

<a id="sym-326351"></a>

## SkeletalSimplifier::LinearAlgebra::SparseBMatrix::SetColumn

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1039 · function

```
void SkeletalSimplifier::LinearAlgebra::SparseBMatrix::SetColumn(const int32 j,const Vec3d & ColumnVec)
```

Передаёт управление SparseData.Add с аргументами j, ColumnVec. Сам вызов записан как отдельная инструкция.

AST · строки 1039–1042

```
1041 Вызывает SparseData.Add(j, ColumnVec)
```

<a id="sym-326352"></a>

## SkeletalSimplifier::LinearAlgebra::SparseBMatrix::GetColumn

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1048 · function

```
Vec3d SkeletalSimplifier::LinearAlgebra::SparseBMatrix::GetColumn(const int32 j) const
```

AST · строки 1048–1053

```
1050 Объявляет — const Vec3d* Result = SparseData.Find(j);
1052 Возвращает (Result != nullptr) ? *Result : Vec3d(0., 0., 0.)
```

<a id="sym-326353"></a>

## SkeletalSimplifier::LinearAlgebra::SparseBMatrix::operator ()

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1058 · function

```
double SkeletalSimplifier::LinearAlgebra::SparseBMatrix::operator ()(int32 i,int32 j) const
```

AST · строки 1058–1061

```
1060 Возвращает GetColumn(j)[i]
```

<a id="sym-326354"></a>

## SkeletalSimplifier::LinearAlgebra::SparseBMatrix::operator +=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1068 · function

```
SparseBMatrix & SkeletalSimplifier::LinearAlgebra::SparseBMatrix::operator +=(const SparseBMatrix & Other)
```

Границы Ctags · строки 1068–1076

```
1070 Цикл — for (auto Citer = Other.SparseData.CreateConstIterator(); Citer; ++Citer)
1072   Вызывает AddToColumn(Citer->Key, Citer->Value)
1075 Возвращает *this
```

<a id="sym-326355"></a>

## SkeletalSimplifier::LinearAlgebra::SparseBMatrix::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1083 · function

```
Vec3d SkeletalSimplifier::LinearAlgebra::SparseBMatrix::operator *(const SparseVecD & SparseVec) const
```

AST · строки 1083–1093

```
1085 Объявляет — Vec3d Result;
1086 Цикл — for (auto Citer = SparseData.CreateConstIterator(); Citer; ++Citer)
1088   Объявляет — double Scalar = SparseVec.GetElement(Citer->Key);
1089   Обновляет Result операцией += с Scalar * (Citer->Value)
1092 Возвращает Result
```

<a id="sym-326356"></a>

## SkeletalSimplifier::LinearAlgebra::SparseBMatrix::operator *=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1099 · function

```
SparseBMatrix & SkeletalSimplifier::LinearAlgebra::SparseBMatrix::operator *=(const double Scalar)
```

Границы Ctags · строки 1099–1106

```
1101 Цикл — for (auto Citer = SparseData.CreateIterator(); Citer; ++Citer)
1103   Обновляет Citer->Value операцией *= с Scalar
1105 Возвращает *this
```

<a id="sym-326357"></a>

## SkeletalSimplifier::LinearAlgebra::SparseBMatrix::GetData

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1111 · function

```
const SparseBMatrix::SparseContainer & SkeletalSimplifier::LinearAlgebra::SparseBMatrix::GetData() const
```

Границы Ctags · строки 1111–1114

```
1113 Возвращает SparseData
```

<a id="sym-326358"></a>

## SkeletalSimplifier::LinearAlgebra::SparseBMatrix::AddToColumn

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1122 · function

```
void SkeletalSimplifier::LinearAlgebra::SparseBMatrix::AddToColumn(const int32 j,const Vec3d & ColumnVec)
```

AST · строки 1122–1133

```
1124 Объявляет — Vec3d* Data = SparseData.Find(j);
1125 Если (Data != nullptr)
1127   Обновляет *Data операцией += с ColumnVec
1129 Иначе
1131   Вызывает SparseData.Add(j, ColumnVec)
```

<a id="sym-326359"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::TDenseBMatrix

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1155 · function

```
SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::TDenseBMatrix()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1155–1159

```
1158 Вызывает Reset()
```

<a id="sym-326360"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::TDenseBMatrix

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1161 · function

```
SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::TDenseBMatrix(const TDenseBMatrix & Other)
```

AST · строки 1161–1164

```
1163 Вызывает memcpy(Data, Other.Data, sizeof(Data))
```

<a id="sym-326361"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::Reset

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1169 · function

```
void SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::Reset()
```

AST · строки 1169–1172

```
1171 Вызывает memset(Data, 0, sizeof(Data))
```

<a id="sym-326362"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::SetColumn

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1179 · function

```
void SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::SetColumn(const int32 j,const Vec3d & ColumnVec)
```

AST · строки 1179–1182

```
1181 Вызывает checkSlow(j < NUMCOLS)
1181 Записывает в Data[j] значение ColumnVec
```

<a id="sym-326363"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::GetColumn

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1187 · function

```
Vec3d & SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::GetColumn(const int32 j)
```

Границы Ctags · строки 1187–1191

```
1189 Вызывает checkSlow(j < NUMCOLS)
1190 Возвращает Data[j]
```

<a id="sym-326364"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::GetColumn

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1193 · function

```
const Vec3d & SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::GetColumn(const int32 j) const
```

Границы Ctags · строки 1193–1197

```
1195 Вызывает checkSlow(j < NUMCOLS)
1196 Возвращает Data[j]
```

<a id="sym-326365"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::operator ()

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1202 · function

```
double SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::operator ()(const int32 i,const int32 j) const
```

AST · строки 1202–1205

```
1204 Возвращает GetColumn(j)(i)
```

<a id="sym-326366"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::operator ()

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1209 · function

```
double & SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::operator ()(const int32 i,const int32 j)
```

Границы Ctags · строки 1209–1212

```
1211 Возвращает GetColumn(j)(i)
```

<a id="sym-326367"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::NumCols

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1217 · function

```
int32 SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::NumCols() const
```

AST · строки 1217–1217

```
1217 Возвращает NUMCOLS
```

<a id="sym-326368"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::operator =

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1222 · function

```
TDenseBMatrix & SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::operator =(const TDenseBMatrix & Other)
```

Границы Ctags · строки 1222–1226

```
1224 Вызывает memcpy(Data, Other.Data, sizeof(Data))
1225 Возвращает *this
```

<a id="sym-326369"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::operator +=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1231 · function

```
TDenseBMatrix & SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::operator +=(const TDenseBMatrix & Other)
```

Границы Ctags · строки 1231–1235

```
1233 Цикл — for (int32 i = 0; i < NUMCOLS; ++i)
1233   Обновляет Data[i] операцией += с Other.Data[i]
1234 Возвращает *this
```

<a id="sym-326370"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1241 · function

```
Vec3d SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::operator *(const TDenseVecD<NUMCOLS> & DenseVec) const
```

AST · строки 1241–1247

```
1243 Объявляет — Vec3d Result(0., 0., 0.);
1244 Цикл — for (int32 i = 0; i < NUMCOLS; ++i)
1244   Обновляет Result операцией += с DenseVec[i] * Data[i]
1246 Возвращает Result
```

<a id="sym-326371"></a>

## SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::operator *=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1253 · function

```
TDenseBMatrix & SkeletalSimplifier::LinearAlgebra::TDenseBMatrix::operator *=(const double Scalar)
```

Границы Ctags · строки 1253–1257

```
1255 Цикл — for (int32 i = 0; i < NUMCOLS; ++i)
1255   Обновляет Data[i] операцией *= с Scalar
1256 Возвращает *this
```

<a id="sym-326372"></a>

## SkeletalSimplifier::LinearAlgebra::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1270 · function

```
TDenseVecD<SIZE> SkeletalSimplifier::LinearAlgebra::operator *(const Vec3d VecTranspose,const TDenseBMatrix<SIZE> & DenseB)
```

AST · строки 1270–1280

```
1272 Объявляет — TDenseVecD<SIZE> Result;
1274 Цикл — for (int32 i = 0; i < SIZE; ++i)
1276   Записывает в Result(i) значение DenseB.GetColumn(i).DotProduct(VecTranspose)
1279 Возвращает Result
```

<a id="sym-326373"></a>

## SkeletalSimplifier::LinearAlgebra::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1286 · function

```
SparseVecD SkeletalSimplifier::LinearAlgebra::operator *(const Vec3d VecTranpose,const SparseBMatrix & SparseB)
```

AST · строки 1286–1297

```
1288 Объявляет — SparseVecD Result;
1289 Цикл — for (auto iter = SparseB.SparseData.CreateConstIterator(); iter; ++iter)
1291   Объявляет — const auto VecValue = iter->Value;
1292   Объявляет — double DotValue = VecValue.DotProduct(VecTranpose);
1293   Вызывает Result.SetElement(iter->Key, DotValue)
1296 Возвращает Result
```

<a id="sym-326374"></a>

## SkeletalSimplifier::LinearAlgebra::ScaledProjectionOperator

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1304 · function

```
SymmetricMatrix SkeletalSimplifier::LinearAlgebra::ScaledProjectionOperator(const Vec3d & Vect)
```

AST · строки 1304–1311

```
1306 Объявляет — SymmetricMatrix Result( Vect[0] * Vect[0], Vect[0] * Vect[1], Vect[0] * Vect[2], Vect[1] * Vect[1], Vect[1] * Vect[2], Vect[2] * Vect[2] );
1310 Возвращает Result
```

<a id="sym-326375"></a>

## SkeletalSimplifier::LinearAlgebra::OuterProductOperator

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1317 · function

```
SymmetricMatrix SkeletalSimplifier::LinearAlgebra::OuterProductOperator(const TDenseBMatrix<SIZE> & DenseB)
```

AST · строки 1317–1325

```
1320 Объявляет — SymmetricMatrix Result;
1322 Цикл — for (int32 i = 0; i < SIZE; ++i)
1322   Обновляет Result операцией += с ScaledProjectionOperator(DenseB.GetColumn(i))
1324 Возвращает Result
```

<a id="sym-326376"></a>

## SkeletalSimplifier::LinearAlgebra::OuterProductOperator

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1331 · function

```
SymmetricMatrix SkeletalSimplifier::LinearAlgebra::OuterProductOperator(const SparseBMatrix & SparseB)
```

AST · строки 1331–1342

```
1334 Объявляет — SymmetricMatrix Result;
1336 Цикл — for (auto citer = SparseB.SparseData.CreateConstIterator(); citer ; ++citer)
1338   Обновляет Result операцией += с ScaledProjectionOperator(citer->Value)
1341 Возвращает Result
```

<a id="sym-326377"></a>

## SkeletalSimplifier::LinearAlgebra::InverseGradientProjection::InverseGradientProjection

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1422 · function

```
SkeletalSimplifier::LinearAlgebra::InverseGradientProjection::InverseGradientProjection(const Vec3d & Pos0,const Vec3d & Pos1,const Vec3d & Pos2,const Vec3d & FaceNormal,bool bUseLegacyGradientMethod)
```

AST · строки 1422–1471

```
1423 Инициализирует — : bLegacyGradientMethod(bUseLegacyGradientMethod)
1426 Объявляет — constexpr double DetThreshold = 1.e-8;
1428 Если (bLegacyGradientMethod)
1431   Объявляет — DMatrix& PosInv = CoBasisMatrix;
1432   Объявляет — Vec3d& Dhat = Origin;
1435   Объявляет — DMatrix PositionMatrix(Pos0, Pos1, Pos2);
1438   Записывает в PosInv значение PositionMatrix.Inverse(bIsValid, DetThreshold)
1439   Если (bIsValid)
1442     Записывает в MInv1 значение PosInv.RowSum()
1445     Записывает в Dhat значение FaceNormal * PosInv
1448     Объявляет — double ReScale = Dhat[0] + Dhat[1] + Dhat[2];
1450     Записывает в bIsValid значение bIsValid && (FMath::Abs(ReScale) > 1.e-8)
1453     Обновляет Dhat операцией *= с (1. / ReScale)
1458 Иначе
1460   Записывает в Origin значение Pos0
1462   Объявляет — const Vec3d Side20 = Pos2 - Pos0;
1463   Объявляет — const Vec3d Side10 = Pos1 - Pos0;
1465   Объявляет — DMatrix BasisMatrix(Side20, Side10, FaceNormal);
1469   Записывает в CoBasisMatrix значение BasisMatrix.Inverse(bIsValid, DetThreshold)
```

<a id="sym-326378"></a>

## SkeletalSimplifier::LinearAlgebra::InverseGradientProjection::IsValid

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1474 · function

```
bool SkeletalSimplifier::LinearAlgebra::InverseGradientProjection::IsValid() const
```

AST · строки 1474–1477

```
1476 Возвращает bIsValid
```

<a id="sym-326379"></a>

## SkeletalSimplifier::LinearAlgebra::InverseGradientProjection::ComputeGradient

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1482 · function

```
double SkeletalSimplifier::LinearAlgebra::InverseGradientProjection::ComputeGradient(const Vec3d & PerVertexData,Vec3d & OutGradient) const
```

AST · строки 1482–1510

```
1484 Если (bLegacyGradientMethod)
1487   Объявляет — const DMatrix& PosInv = CoBasisMatrix;
1488   Объявляет — const Vec3d& Dhat = Origin;
1491   Объявляет — Vec3d MInvS = PosInv * PerVertexData;
1494   Объявляет — double Distance = Dhat.DotProduct(PerVertexData);
1497   Записывает в OutGradient значение MInvS - Distance * MInv1
1499   Возвращает Distance
1501 Иначе
1503   Объявляет — Vec3d DataVec(PerVertexData[2] - PerVertexData[0], PerVertexData[1] - PerVertexData[0], 0.);
1505   Записывает в OutGradient значение CoBasisMatrix * DataVec
1506   Объявляет — double Distance = PerVertexData[0] - Origin.DotProduct(OutGradient);
1508   Возвращает Distance
```

<a id="sym-326380"></a>

## SkeletalSimplifier::LinearAlgebra::GetIterationMask

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1553 · function

```
TArray<int32> SkeletalSimplifier::LinearAlgebra::GetIterationMask(const SparseVecD & Attr0,const SparseVecD & Attr1,const SparseVecD & Attr2)
```

AST · строки 1553–1599

```
1556 Объявляет — int32 MaxElement;
1558 Записывает в MaxElement значение -1
1559 Цикл — for (auto citer = Attr0.GetData().CreateConstIterator(); citer; ++citer)
1561   Записывает в MaxElement значение FMath::Max(MaxElement, citer->Key)
1563 Цикл — for (auto citer = Attr1.GetData().CreateConstIterator(); citer; ++citer)
1565   Записывает в MaxElement значение FMath::Max(MaxElement, citer->Key)
1567 Цикл — for (auto citer = Attr2.GetData().CreateConstIterator(); citer; ++citer)
1569   Записывает в MaxElement значение FMath::Max(MaxElement, citer->Key)
1575 Объявляет — TArray<int32> Result;
1577 Если (MaxElement > -1)
1581   Вызывает Result.AddZeroed(MaxElement + 1)
1584   Цикл — for (auto citer = Attr0.GetData().CreateConstIterator(); citer; ++citer)
1586     Записывает в Result[citer->Key] значение 1
1588   Цикл — for (auto citer = Attr1.GetData().CreateConstIterator(); citer; ++citer)
1590     Записывает в Result[citer->Key] значение 1
1592   Цикл — for (auto citer = Attr2.GetData().CreateConstIterator(); citer; ++citer)
1594     Записывает в Result[citer->Key] значение 1
1598 Возвращает Result
```

<a id="sym-326381"></a>

## SkeletalSimplifier::LinearAlgebra::DenseIterMask::operator []

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1604 · function

```
int32 SkeletalSimplifier::LinearAlgebra::DenseIterMask::operator [](int32 i) const
```

AST · строки 1604–1604

```
1604 Возвращает 1
```

<a id="sym-326382"></a>

## SkeletalSimplifier::LinearAlgebra::DenseIterMask::Num

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1606 · function

```
int32 SkeletalSimplifier::LinearAlgebra::DenseIterMask::Num() const
```

AST · строки 1606–1606

```
1606 Возвращает SIZE
```

<a id="sym-326383"></a>

## SkeletalSimplifier::LinearAlgebra::GetIterationMask

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1610 · function

```
DenseIterMask<SIZE> SkeletalSimplifier::LinearAlgebra::GetIterationMask(const TDenseVecD<SIZE> & Attr0,const TDenseVecD<SIZE> & Attr1,const TDenseVecD<SIZE> & Attr2)
```

AST · строки 1610–1613

```
1612 Возвращает DenseIterMask<SIZE>()
```

<a id="sym-326384"></a>

## SkeletalSimplifier::LinearAlgebra::FAABBox2d::FAABBox2d

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1626 · function

```
SkeletalSimplifier::LinearAlgebra::FAABBox2d::FAABBox2d()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1626–1629

```
1628 Вызывает Reset()
```

<a id="sym-326385"></a>

## SkeletalSimplifier::LinearAlgebra::FAABBox2d::FAABBox2d

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1631 · function

```
SkeletalSimplifier::LinearAlgebra::FAABBox2d::FAABBox2d(const FAABBox2d & Other)
```

AST · строки 1631–1637

```
1633 Записывает в MinMax[0] значение Other.MinMax[0]
1634 Записывает в MinMax[1] значение Other.MinMax[1]
1635 Записывает в MinMax[2] значение Other.MinMax[2]
1636 Записывает в MinMax[3] значение Other.MinMax[3]
```

<a id="sym-326386"></a>

## SkeletalSimplifier::LinearAlgebra::FAABBox2d::Reset

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1640 · function

```
void SkeletalSimplifier::LinearAlgebra::FAABBox2d::Reset()
```

AST · строки 1640–1647

```
1642 Записывает в MinMax[0] значение FLT_MAX
1643 Записывает в MinMax[1] значение FLT_MAX
1645 Записывает в MinMax[2] значение -FLT_MAX
1646 Записывает в MinMax[3] значение -FLT_MAX
```

<a id="sym-326387"></a>

## SkeletalSimplifier::LinearAlgebra::FAABBox2d::Union

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1652 · function

```
void SkeletalSimplifier::LinearAlgebra::FAABBox2d::Union(const FAABBox2d & Other)
```

AST · строки 1652–1659

```
1654 Записывает в MinMax[0] значение FMath::Min(MinMax[0], Other.MinMax[0])
1655 Записывает в MinMax[1] значение FMath::Min(MinMax[1], Other.MinMax[1])
1657 Записывает в MinMax[2] значение FMath::Max(MinMax[2], Other.MinMax[2])
1658 Записывает в MinMax[3] значение FMath::Max(MinMax[3], Other.MinMax[3])
```

<a id="sym-326388"></a>

## SkeletalSimplifier::LinearAlgebra::FAABBox2d::operator +=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1664 · function

```
FAABBox2d & SkeletalSimplifier::LinearAlgebra::FAABBox2d::operator +=(const FAABBox2d & Other)
```

Границы Ctags · строки 1664–1668

```
1666 Вызывает Union(Other)
1667 Возвращает *this
```

<a id="sym-326389"></a>

## SkeletalSimplifier::LinearAlgebra::FAABBox2d::operator =

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1670 · function

```
FAABBox2d & SkeletalSimplifier::LinearAlgebra::FAABBox2d::operator =(const FAABBox2d & Other)
```

Границы Ctags · строки 1670–1677

```
1672 Записывает в MinMax[0] значение Other.MinMax[0]
1673 Записывает в MinMax[1] значение Other.MinMax[1]
1674 Записывает в MinMax[2] значение Other.MinMax[2]
1675 Записывает в MinMax[3] значение Other.MinMax[3]
1676 Возвращает *this
```

<a id="sym-326390"></a>

## SkeletalSimplifier::LinearAlgebra::FAABBox2d::IsValid

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1682 · function

```
bool SkeletalSimplifier::LinearAlgebra::FAABBox2d::IsValid() const
```

AST · строки 1682–1686

```
1684 Объявляет — bool bIsValid = !(MinMax[0] > MinMax[2]) && !(MinMax[1] > MinMax[3]);
1685 Возвращает bIsValid
```

<a id="sym-326391"></a>

## SkeletalSimplifier::LinearAlgebra::FAABBox2d::ExpandToInclude

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1691 · function

```
void SkeletalSimplifier::LinearAlgebra::FAABBox2d::ExpandToInclude(const FVector2f & Point)
```

AST · строки 1691–1698

```
1693 Записывает в MinMax[0] значение FMath::Min(MinMax[0], Point.X)
1694 Записывает в MinMax[1] значение FMath::Min(MinMax[1], Point.Y)
1696 Записывает в MinMax[2] значение FMath::Max(MinMax[2], Point.X)
1697 Записывает в MinMax[3] значение FMath::Max(MinMax[3], Point.Y)
```

<a id="sym-326392"></a>

## SkeletalSimplifier::LinearAlgebra::FAABBox2d::ClampPoint

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1705 · function

```
void SkeletalSimplifier::LinearAlgebra::FAABBox2d::ClampPoint(FVector2f & Point) const
```

AST · строки 1705–1709

```
1707 Записывает в Point.X значение FMath::Clamp(Point.X, MinMax[0], MinMax[2])
1708 Записывает в Point.Y значение FMath::Clamp(Point.Y, MinMax[1], MinMax[3])
```

<a id="sym-326393"></a>

## SkeletalSimplifier::LinearAlgebra::FAABBox2d::ClampPoint

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1716 · function

```
void SkeletalSimplifier::LinearAlgebra::FAABBox2d::ClampPoint(FVector2f & Point,const float Fraction) const
```

AST · строки 1716–1724

```
1718 Объявляет — const float HalfFrac = Fraction * 0.5f;
1719 Объявляет — const float XPad = HalfFrac * (MinMax[2] - MinMax[0]);
1720 Объявляет — const float YPad = HalfFrac * (MinMax[3] - MinMax[1]);
1722 Записывает в Point.X значение FMath::Clamp(Point.X, MinMax[0] - XPad, MinMax[2] + XPad)
1723 Записывает в Point.Y значение FMath::Clamp(Point.Y, MinMax[1] - YPad, MinMax[3] + YPad)
```

<a id="sym-326394"></a>

## SkeletalSimplifier::LinearAlgebra::FAABBox2d::Min

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1729 · function

```
FVector2f SkeletalSimplifier::LinearAlgebra::FAABBox2d::Min() const
```

AST · строки 1729–1733

```
1731 Объявляет — FVector2f BBoxMin = { MinMax[0], MinMax[1] };
1732 Возвращает BBoxMin
```

<a id="sym-326395"></a>

## SkeletalSimplifier::LinearAlgebra::FAABBox2d::Max

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierLinearAlgebra.h, строка 1738 · function

```
FVector2f SkeletalSimplifier::LinearAlgebra::FAABBox2d::Max() const
```

AST · строки 1738–1742

```
1740 Объявляет — FVector2f BBoxMax = { MinMax[2], MinMax[3] };
1741 Возвращает BBoxMax
```

<a id="sym-326396"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FSimplifierMeshManager

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 15 · function

```
SkeletalSimplifier::FSimplifierMeshManager::FSimplifierMeshManager(const MeshVertType * InSrcVerts,const uint32 InNumSrcVerts,const uint32 * InSrcIndexes,const uint32 InNumSrcIndexes,const bool bMergeBonesIfSamePos)
```

Границы Ctags · строки 15–108

```
26 Вызывает VertArray.Empty()
27 Вызывает VertArray.AddDefaulted(NumSrcVerts)
29 Вызывает TriArray.Empty()
30 Вызывает TriArray.AddDefaulted(NumSrcTris)
34 Цикл — for (uint32 i = 0; i < InNumSrcVerts; ++i)
36   Записывает в VertArray[ i ].vert значение InSrcVerts[ i ]
41 Цикл — for (uint32 i = 0; i < (uint32)NumSrcTris; ++i)
43   Объявляет — uint32 Offset = 3 * i;
44   Цикл — for (uint32 j = 0; j < 3; ++j)
46     Объявляет — uint32 IndexIdx = Offset + j;
47     Объявляет — uint32 VertIdx = InSrcIndexes[ IndexIdx ];
49     Вызывает checkSlow(IndexIdx < InNumSrcIndexes)
50     Вызывает checkSlow(VertIdx < InNumSrcVerts)
52     Записывает в TriArray[ i ].verts[ j ] значение &VertArray[ VertIdx ]
59 Цикл — for (int32 i = 0; i < NumSrcTris; ++i)
61   Цикл — for (int32 j = 0; j < 3; ++j)
63     Объявляет — SimpTriType* TriPtr = &TriArray[ i ];
64     Объявляет — SimpVertType* VertPtr = TriPtr->verts[j];
66     Вызывает VertPtr->adjTris.Add(TriPtr)
73 Вызывает GroupVerts(VertArray)
78 Вызывает SetAttributeIDS(VertArray)
82 Вызывает MakeEdges(VertArray, NumSrcTris, EdgeArray)
85 Вызывает GroupEdges(EdgeArray)
88 Вызывает EdgeVertIdHashMap.Resize(EdgeArray.Num())
90 Объявляет — TArray<int32> HashValues;
91 Вызывает ResizeArray(HashValues, EdgeArray.Num())
93 Объявляет — const auto* Edges = EdgeArray.GetData();
95 Цикл — for (int32 i = 0, I = EdgeArray.Num(); i < I; ++i)
97   Записывает в HashValues[i] значение HashEdge(Edges[i].v0, Edges[i].v1)
101 Цикл — for (int32 i = 0, I = EdgeArray.Num(); i < I; i++)
103   Вызывает EdgeVertIdHashMap.Add(HashValues[i], i)
```

<a id="sym-326397"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GroupVerts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 110 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::GroupVerts(TArray<SimpVertType> & Verts)
```

Границы Ctags · строки 110–174

```
112 Объявляет — const int32 NumVerts = Verts.Num();
115 Объявляет — FHashTable HashTable(1 << FMath::Min(16u, FMath::FloorLog2(NumVerts / 2)), NumVerts);
117 Объявляет — TArray<uint32> HashValues;
118 Вызывает ResizeArray(HashValues, NumVerts)
122 Цикл — for (int32 i = 0; i < NumVerts; ++i)
124   Записывает в HashValues[i] значение HashPoint((FVector)Verts[i].GetPos())
128 Цикл — for (int i = 0; i < NumVerts; i++)
130   Вызывает HashTable.Add(HashValues[i], i)
133 Объявляет — const bool bTestCoincidentBones = !bWeldBonesIfSamePos;
135 Цикл — for (int i = 0; i < NumVerts; i++)
137   Объявляет — SimpVertType* v1 = &Verts[i];
140   Если (v1->next != v1)
142     Переходит к следующей итерации — continue;
146   Объявляет — const uint32 hash = HashValues[i];
149   Цикл — for (int j = HashTable.First(hash); HashTable.IsValid(j); j = HashTable.Next(j))
152     Объявляет — SimpVertType* v2 = &Verts[j];
154     Если (v1 == v2)
155       Переходит к следующей итерации — continue;
158     Если (IsCoincident(v1, v2, bTestCoincidentBones))
160       Вызывает checkSlow(v2->next == v2)
161       Вызывает checkSlow(v2->prev == v2)
164       Записывает в v2->next значение v1->next
165       Записывает в v2->next->prev значение v2
167       Записывает в v2->prev значение v1
168       Записывает в v1->next значение v2
```

<a id="sym-326398"></a>

## SkeletalSimplifier::FSimplifierMeshManager::SetAttributeIDS

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 176 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::SetAttributeIDS(TArray<SimpVertType> & Verts)
```

Границы Ctags · строки 176–322

```
179 Объявляет — const int32 NumVerts = Verts.Num();
183 Объявляет — VertPtrArray CoincidentSimpVerts;
184 Объявляет — int NormalID = 0;
185 Объявляет — int TangentID = 0;
186 Объявляет — int BiTangetID = 0;
187 Объявляет — int ColorID = 0;
188 Объявляет — int UVIDs[MAX_TEXCOORDS];
189 Цикл — for (int i = 0; i < MAX_TEXCOORDS; ++i)
189   Записывает в UVIDs[i] значение 0
191 Цикл — for (int i = 0; i < NumVerts; ++i)
193   Вызывает CoincidentSimpVerts.Reset()
194   Объявляет — SimpVertType& HeadSimpVert = Verts[i];
195   Объявляет — auto& HeadVertAttrs = HeadSimpVert.vert.BasicAttributes;
198   Если (HeadVertAttrs.ElementIDs.ColorID != -1)
198     Переходит к следующей итерации — continue;
201   Записывает в HeadVertAttrs.ElementIDs.NormalID значение NormalID++
202   Записывает в HeadVertAttrs.ElementIDs.TangentID значение TangentID++
203   Записывает в HeadVertAttrs.ElementIDs.BiTangentID значение BiTangetID++
204   Записывает в HeadVertAttrs.ElementIDs.ColorID значение ColorID++
206   Цикл — for (int t = 0; t < MAX_TEXCOORDS; ++t)
208     Записывает в HeadVertAttrs.ElementIDs.TexCoordsID[t] значение UVIDs[t]++
212   Вызывает GetVertsInGroup(HeadSimpVert, CoincidentSimpVerts)
215   Цикл — for (int j = 1; j < CoincidentSimpVerts.Num(); ++j)
217     Объявляет — SimpVertType* ActiveSimpVert = CoincidentSimpVerts[j];
218     Объявляет — auto& ActiveVertAttrs = ActiveSimpVert->vert.BasicAttributes;
219     Вызывает checkSlow(ActiveVertAttrs.ElementIDs.NormalID == -1)
222     Цикл — for (int k = 0; k < j; ++k)
224       Объявляет — SimpVertType* ProcessedSimpVert = CoincidentSimpVerts[k];
225       Объявляет — auto& ProcessedVertAttrs = ProcessedSimpVert->vert.BasicAttributes;
227       Если (ProcessedVertAttrs.Normal == ActiveVertAttrs.Normal)
229         Записывает в ActiveVertAttrs.ElementIDs.NormalID значение ProcessedVertAttrs.ElementIDs.NormalID
230         Выходит из ближайшего цикла или switch — break;
234     Если (ActiveVertAttrs.ElementIDs.NormalID == -1)
236       Записывает в ActiveVertAttrs.ElementIDs.NormalID значение NormalID++
240     Цикл — for (int k = 0; k < j; ++k)
242       Объявляет — SimpVertType* ProcessedSimpVert = CoincidentSimpVerts[k];
243       Объявляет — auto& ProcessedVertAttrs = ProcessedSimpVert->vert.BasicAttributes;
245       Если (ProcessedVertAttrs.Tangent == ActiveVertAttrs.Tangent)
247         Записывает в ActiveVertAttrs.ElementIDs.TangentID значение ProcessedVertAttrs.ElementIDs.TangentID
248         Выходит из ближайшего цикла или switch — break;
253     Если (ActiveVertAttrs.ElementIDs.TangentID == -1)
255       Записывает в ActiveVertAttrs.ElementIDs.TangentID значение TangentID++
259     Цикл — for (int k = 0; k < j; ++k)
261       Объявляет — SimpVertType* ProcessedSimpVert = CoincidentSimpVerts[k];
262       Объявляет — auto& ProcessedVertAttrs = ProcessedSimpVert->vert.BasicAttributes;
264       Если (ProcessedVertAttrs.BiTangent == ActiveVertAttrs.BiTangent)
266         Записывает в ActiveVertAttrs.ElementIDs.BiTangentID значение ProcessedVertAttrs.ElementIDs.BiTangentID
267         Выходит из ближайшего цикла или switch — break;
271     Если (ActiveVertAttrs.ElementIDs.BiTangentID == -1)
273       Записывает в ActiveVertAttrs.ElementIDs.BiTangentID значение BiTangetID++
277     Цикл — for (int k = 0; k < j; ++k)
279       Объявляет — SimpVertType* ProcessedSimpVert = CoincidentSimpVerts[k];
280       Объявляет — auto& ProcessedVertAttrs = ProcessedSimpVert->vert.BasicAttributes;
282       Если (ProcessedVertAttrs.Color == ActiveVertAttrs.Color)
284         Записывает в ActiveVertAttrs.ElementIDs.ColorID значение ProcessedVertAttrs.ElementIDs.ColorID
285         Выходит из ближайшего цикла или switch — break;
289     Если (ActiveVertAttrs.ElementIDs.ColorID == -1)
291       Записывает в ActiveVertAttrs.ElementIDs.ColorID значение ColorID++
294     Цикл — for (int t = 0; t < MAX_TEXCOORDS; ++t)
297       Цикл — for (int k = 0; k < j; ++k)
299         Объявляет — SimpVertType* ProcessedSimpVert = CoincidentSimpVerts[k];
300         Объявляет — auto& ProcessedVertAttrs = ProcessedSimpVert->vert.BasicAttributes;
302         Если (ProcessedVertAttrs.TexCoords[t] == ActiveVertAttrs.TexCoords[t])
304           Записывает в ActiveVertAttrs.ElementIDs.TexCoordsID[t] значение ProcessedVertAttrs.ElementIDs.TexCoordsID[t]
306           Выходит из ближайшего цикла или switch — break;
310       Если (ActiveVertAttrs.ElementIDs.TexCoordsID[t] == -1)
312         Записывает в ActiveVertAttrs.ElementIDs.TexCoordsID[t] значение UVIDs[t]++
```

<a id="sym-326399"></a>

## SkeletalSimplifier::FSimplifierMeshManager::MakeEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 324 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::MakeEdges(const TArray<SimpVertType> & Verts,const int32 NumTris,TArray<SimpEdgeType> & Edges)
```

Границы Ctags · строки 324–350

```
328 Объявляет — const int32 NumVerts = Verts.Num();
330 Объявляет — int32 maxEdgeSize = FMath::Min(3 * NumTris, 3 * FMath::Max(NumVerts,2) - 6);
331 Вызывает Edges.Empty(maxEdgeSize)
332 Цикл — for (int i = 0; i < NumVerts; i++)
334   Вызывает AppendConnectedEdges(&Verts[i], Edges)
339 Если (Edges.Num() > maxEdgeSize)
342   Цикл — for (int32 i = 0; i < Edges.Num(); ++i)
344     Объявляет — SimpEdgeType& edge = Edges[i];
345     Записывает в edge.next значение &edge
346     Записывает в edge.prev значение &edge
```

<a id="sym-326400"></a>

## SkeletalSimplifier::FSimplifierMeshManager::AppendConnectedEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 352 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::AppendConnectedEdges(const SimpVertType * Vert,TArray<SimpEdgeType> & Edges)
```

Границы Ctags · строки 352–376

```
357 Объявляет — SimpVertType* V = const_cast<SimpVertType*>(Vert);
359 Вызывает checkSlow(V->adjTris.Num() > 0)
361 Объявляет — TArray< SimpVertType*, TInlineAllocator<64> > adjVerts;
362 Вызывает V->FindAdjacentVerts(adjVerts)
364 Объявляет — SimpVertType* v0 = V;
365 Перебор — for (SimpVertType* v1 : adjVerts)
367   Если (v0 < v1)
370     Вызывает Edges.AddDefaulted()
371     Объявляет — SimpEdgeType& edge = Edges.Last();
372     Записывает в edge.v0 значение v0
373     Записывает в edge.v1 значение v1
```

<a id="sym-326401"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GroupEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 379 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::GroupEdges(TArray<SimpEdgeType> & Edges)
```

Границы Ctags · строки 379–454

```
381 Объявляет — FHashTable HashTable(1 << FMath::Min(16u, FMath::FloorLog2(Edges.Num() / 2)), Edges.Num());
383 Объявляет — TArray<uint32> HashValues;
384 Вызывает ResizeArray(HashValues, Edges.Num())
388 Цикл — for (int32 i = 0, I = Edges.Num(); i < I; ++i)
390   Объявляет — uint32 Hash0 = HashPoint((FVector)Edges[i].v0->GetPos());
391   Объявляет — uint32 Hash1 = HashPoint((FVector)Edges[i].v1->GetPos());
392   Записывает в HashValues[i] значение Murmur32({ FMath::Min(Hash0, Hash1), FMath::Max(Hash0, Hash1) })
397 Цикл — for (int32 i = 0, IMax = Edges.Num(); i < IMax; ++i)
399   Вызывает HashTable.Add(HashValues[i], i)
402 Объявляет — const bool bTestCoincidentBones = !bWeldBonesIfSamePos;
404 Цикл — for (int32 i = 0, IMax = Edges.Num(); i < IMax; ++i)
407   Если (Edges[i].next != &Edges[i])
409     Переходит к следующей итерации — continue;
413   Объявляет — uint32 Hash = HashValues[i];
414   Цикл — for (uint32 j = HashTable.First(Hash); HashTable.IsValid(j); j = HashTable.Next(j))
416     Объявляет — SimpEdgeType* e1 = &Edges[i];
417     Объявляет — SimpEdgeType* e2 = &Edges[j];
419     Если (e1 == e2)
420       Переходит к следующей итерации — continue;
422     Объявляет — bool m1 = (e1->v0 == e2->v0 || IsCoincident(e1->v0, e2->v0, bTestCoincidentBones) ) && (e1->v1 == e2->v1 || IsCoincident(e1->v1, e2->v1, bTestCoincidentBones) );
426     Объявляет — bool m2 = (e1->v0 == e2->v1 || IsCoincident(e1->v0, e2->v1, bTestCoincidentBones)) && (e1->v1 == e2->v0 || IsCoincident(e1->v1, e2->v0, bTestCoincidentBones));
433     Если (m2)
435       Вызывает Swap(e2->v0, e2->v1)
441     Если (m1 || m2)
444       Вызывает checkSlow(e2->next == e2)
445       Вызывает checkSlow(e2->prev == e2)
447       Записывает в e2->next значение e1->next
448       Записывает в e2->prev значение e1
449       Записывает в e2->next->prev значение e2
450       Записывает в e2->prev->next значение e2
```

<a id="sym-326402"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetCoincidentVertGroups

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 456 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::GetCoincidentVertGroups(VertPtrArray & CoincidentVertGroups)
```

Границы Ctags · строки 456–490

```
458 Цикл — for (int32 vId = 0; vId < NumSrcVerts; ++vId)
460   Объявляет — SimpVertType* Vert = &VertArray[vId];
463   Если (Vert->TestFlags(SIMP_REMOVED))
465     Переходит к следующей итерации — continue;
469   Если (Vert->next == Vert && Vert->prev == Vert)
471     Переходит к следующей итерации — continue;
476   Объявляет — SimpVertType* tmp = Vert;
477   Объявляет — SimpVertType* maxVert = Vert;
478   Цикл с условием — while (tmp->next != Vert)
480     Записывает в tmp значение tmp->next
481     Если (tmp > maxVert && !tmp->TestFlags(SIMP_REMOVED))
483       Записывает в maxVert значение tmp
487   Вызывает CoincidentVertGroups.AddUnique(maxVert)
```

<a id="sym-326403"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 492 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes(EVtxElementWeld WeldType)
```

Границы Ctags · строки 492–652

```
496 Объявляет — VertPtrArray CoincidentVertGroups;
497 Вызывает GetCoincidentVertGroups(CoincidentVertGroups)
500 Объявляет — int32 NumCoincidentVertGroups = CoincidentVertGroups.Num();
502 Цикл — for (int32 i = 0; i < NumCoincidentVertGroups; ++i)
504   Объявляет — SimpVertType* HeadVert = CoincidentVertGroups[i];
506   Если (!HeadVert)
506     Переходит к следующей итерации — continue;
509   Объявляет — VertPtrArray VertGroup;
510   Вызывает GetVertsInGroup(*HeadVert, VertGroup)
512   Объявляет — int32 NumVertsInGroup = VertGroup.Num();
515   Если (NumVertsInGroup < 2)
515     Переходит к следующей итерации — continue;
519   Объявляет — auto Weld = [&VertGroup, NumVertsInGroup](auto& IDAccessor, auto& ValueAccessor, auto ZeroValue) { // container used to sort coincident vert by ID. // used to find groups with same ID to weld together. TArray<FVertAndID, TInlineAllocator<5>> VertAndIDArray; for (SimpVertType* v : VertGroup) { VertAndIDArray.Emplace(v, IDAccessor(v)); } // sort by ID VertAndIDArray.Sort([](const FVertAndID& A, const FVertAndID& B)->bool {return A.ID < B.ID; }); // find and process the partitions. int32 PartitionStart = 0; while (PartitionStart < NumVertsInGroup) { auto AveValue = ZeroValue; int32 PartitionElID = VertAndIDArray[PartitionStart].ID; int32 PartitionEnd = NumVertsInGroup; for (int32 n = PartitionStart; n < NumVertsInGroup; ++n) { if (VertAndIDArray[n].ID == PartitionElID) { AveValue += ValueAccessor(VertAndIDArray[n].SrcVert); } else { PartitionEnd = n; break; } } AveValue /= (PartitionEnd - PartitionStart); for (int32 n = PartitionStart; n < PartitionEnd; ++n) { ValueAccessor(VertAndIDArray[n].SrcVert) = AveValue; } PartitionStart = PartitionEnd; } };
564   Если (WeldType == EVtxElementWeld::Normal)
566     Объявляет — auto NormalIDAccessor = [](SimpVertType* SimpVert)->int32 { return SimpVert->vert.BasicAttributes.ElementIDs.NormalID; };
570     Объявляет — auto NormalValueAccessor = [](SimpVertType* SimpVert)->FVector3f& { return SimpVert->vert.BasicAttributes.Normal; };
575     Объявляет — FVector3f ZeroValue(0, 0, 0);
576     Вызывает Weld(NormalIDAccessor, NormalValueAccessor, ZeroValue)
579   Если (WeldType == EVtxElementWeld::Tangent)
582     Объявляет — auto TangentIDAccessor = [](SimpVertType* SimpVert)->int32 { return SimpVert->vert.BasicAttributes.ElementIDs.TangentID; };
586     Объявляет — auto TangentValueAccessor = [](SimpVertType* SimpVert)->FVector3f& { return SimpVert->vert.BasicAttributes.Tangent; };
591     Объявляет — FVector3f ZeroValue(0, 0, 0);
592     Вызывает Weld(TangentIDAccessor, TangentValueAccessor, ZeroValue)
595   Если (WeldType == EVtxElementWeld::BiTangent)
597     Объявляет — auto BiTangentIDAccessor = [](SimpVertType* SimpVert)->int32 { return SimpVert->vert.BasicAttributes.ElementIDs.BiTangentID; };
601     Объявляет — auto BiTangentValueAccessor = [](SimpVertType* SimpVert)->FVector3f& { return SimpVert->vert.BasicAttributes.BiTangent; };
606     Объявляет — FVector3f ZeroValue(0, 0, 0);
607     Вызывает Weld(BiTangentIDAccessor, BiTangentValueAccessor, ZeroValue)
610   Если (WeldType == EVtxElementWeld::Color)
613     Объявляет — auto ColorIDAccessor = [](SimpVertType* SimpVert)->int32 { return SimpVert->vert.BasicAttributes.ElementIDs.ColorID; };
617     Объявляет — auto ColorValueAccessor = [](SimpVertType* SimpVert)->FLinearColor& { return SimpVert->vert.BasicAttributes.Color; };
622     Объявляет — FLinearColor ZeroValue = FLinearColor::Transparent;
623     Вызывает Weld(ColorIDAccessor, ColorValueAccessor, ZeroValue)
626   Если (WeldType == EVtxElementWeld::UV)
628     Объявляет — int32 NumTexCoords = SkeletalSimplifier::BasicAttrArray::NumUVs;
629     Цикл — for (int32 t = 0; t < NumTexCoords; ++t)
632       Объявляет — auto TexCoordIDAccessor = [t](SimpVertType* SimpVert)->int32 { return SimpVert->vert.BasicAttributes.ElementIDs.TexCoordsID[t]; };
636       Объявляет — auto TexCoordValueAccessor = [t](SimpVertType* SimpVert)->FVector2f& { return SimpVert->vert.BasicAttributes.TexCoords[t]; };
641       Объявляет — FVector2f ZeroValue(0, 0);
642       Вызывает Weld(TexCoordIDAccessor, TexCoordValueAccessor, ZeroValue)
647   Перебор — for (SimpVertType* v : VertGroup)
649     Вызывает v->vert.Correct()
```

<a id="sym-326404"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900102

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 520 · function

```
SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900102(auto& IDAccessor, auto& ValueAccessor, auto ZeroValue)
```

Лямбда AST · строки 520–561

```
519 Захват лямбды — [&VertGroup, NumVertsInGroup]
524 Объявляет — TArray<FVertAndID, TInlineAllocator<5>> VertAndIDArray;
525 Перебор — for (SimpVertType* v : VertGroup)
527   Вызывает VertAndIDArray.Emplace(v, IDAccessor(v))
530 Вызывает VertAndIDArray.Sort([](const FVertAndID& A, const FVertAndID& B)->bool {return A.ID < B.ID; })
534 Объявляет — int32 PartitionStart = 0;
535 Цикл с условием — while (PartitionStart < NumVertsInGroup)
537   Объявляет — auto AveValue = ZeroValue;
538   Объявляет — int32 PartitionElID = VertAndIDArray[PartitionStart].ID;
539   Объявляет — int32 PartitionEnd = NumVertsInGroup;
540   Цикл — for (int32 n = PartitionStart; n < NumVertsInGroup; ++n)
542     Если (VertAndIDArray[n].ID == PartitionElID)
544       Обновляет AveValue операцией += с ValueAccessor(VertAndIDArray[n].SrcVert)
546     Иначе
548       Записывает в PartitionEnd значение n
549       Выходит из ближайшего цикла или switch — break;
552   Обновляет AveValue операцией /= с (PartitionEnd - PartitionStart)
553   Цикл — for (int32 n = PartitionStart; n < PartitionEnd; ++n)
555     Записывает в ValueAccessor(VertAndIDArray[n].SrcVert) значение AveValue
558   Записывает в PartitionStart значение PartitionEnd
```

<a id="sym-326405"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900102::__anon26c0bd900202

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 530 · function

```
bool SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900102::__anon26c0bd900202(const FVertAndID& A, const FVertAndID& B)
```

Лямбда AST · строки 530–530

```
530 Захват лямбды — []
530 Возвращает A.ID < B.ID
```

<a id="sym-326406"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900302

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 567 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900302(SimpVertType* SimpVert)
```

Лямбда AST · строки 567–569

```
566 Захват лямбды — []
568 Возвращает SimpVert->vert.BasicAttributes.ElementIDs.NormalID
```

<a id="sym-326407"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900402

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 571 · function

```
FVector3f & SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900402(SimpVertType* SimpVert)
```

Лямбда AST · строки 571–573

```
570 Захват лямбды — []
572 Возвращает SimpVert->vert.BasicAttributes.Normal
```

<a id="sym-326408"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900502

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 583 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900502(SimpVertType* SimpVert)
```

Лямбда AST · строки 583–585

```
582 Захват лямбды — []
584 Возвращает SimpVert->vert.BasicAttributes.ElementIDs.TangentID
```

<a id="sym-326409"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900602

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 587 · function

```
FVector3f & SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900602(SimpVertType* SimpVert)
```

Лямбда AST · строки 587–589

```
586 Захват лямбды — []
588 Возвращает SimpVert->vert.BasicAttributes.Tangent
```

<a id="sym-326410"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900702

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 598 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900702(SimpVertType* SimpVert)
```

Лямбда AST · строки 598–600

```
597 Захват лямбды — []
599 Возвращает SimpVert->vert.BasicAttributes.ElementIDs.BiTangentID
```

<a id="sym-326411"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900802

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 602 · function

```
FVector3f & SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900802(SimpVertType* SimpVert)
```

Лямбда AST · строки 602–604

```
601 Захват лямбды — []
603 Возвращает SimpVert->vert.BasicAttributes.BiTangent
```

<a id="sym-326412"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900902

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 614 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900902(SimpVertType* SimpVert)
```

Лямбда AST · строки 614–616

```
613 Захват лямбды — []
615 Возвращает SimpVert->vert.BasicAttributes.ElementIDs.ColorID
```

<a id="sym-326413"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900a02

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 618 · function

```
FLinearColor & SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900a02(SimpVertType* SimpVert)
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — []
619 Возвращает SimpVert->vert.BasicAttributes.Color
```

<a id="sym-326414"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900b02

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 633 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900b02(SimpVertType* SimpVert)
```

Лямбда AST · строки 633–635

```
632 Захват лямбды — [t]
634 Возвращает SimpVert->vert.BasicAttributes.ElementIDs.TexCoordsID[t]
```

<a id="sym-326415"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900c02

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 637 · function

```
FVector2f & SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes::__anon26c0bd900c02(SimpVertType* SimpVert)
```

Лямбда AST · строки 637–639

```
636 Захват лямбды — [t]
638 Возвращает SimpVert->vert.BasicAttributes.TexCoords[t]
```

<a id="sym-326416"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RebuildEdgeLinkLists

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 656 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::RebuildEdgeLinkLists(EdgePtrArray & CandidateEdgePtrArray)
```

Границы Ctags · строки 656–743

```
658 Объявляет — const uint32 NumEdges = CandidateEdgePtrArray.Num();
661 Объявляет — FHashTable HashTable(128, NumEdges);
664 Цикл — for (uint32 i = 0; i < NumEdges; ++i)
666   Объявляет — SimpEdgeType* edge = CandidateEdgePtrArray[i];
668   Если (edge->TestFlags(SIMP_REMOVED))
669     Переходит к следующей итерации — continue;
671   Записывает в edge->next значение edge
672   Записывает в edge->prev значение edge
676 Цикл — for (uint32 i = 0; i < NumEdges; ++i)
678   Объявляет — SimpEdgeType& edge = *CandidateEdgePtrArray[i];
680   Если (edge.TestFlags(SIMP_REMOVED))
681     Переходит к следующей итерации — continue;
683   Вызывает HashTable.Add(HashEdgePosition(edge), i)
686 Объявляет — const bool bTestCoincidentBones = !bWeldBonesIfSamePos;
689 Цикл — for (uint32 i = 0; i < NumEdges; ++i)
691   Объявляет — SimpEdgeType* edge = CandidateEdgePtrArray[i];
693   Если (edge->TestFlags(SIMP_REMOVED))
694     Переходит к следующей итерации — continue;
697   Если (edge->next != edge)
698     Переходит к следующей итерации — continue;
701   Объявляет — uint32 hash = HashEdgePosition(*edge);
702   Объявляет — SimpEdgeType* e1 = edge;
703   Цикл — for (uint32 j = HashTable.First(hash); HashTable.IsValid(j); j = HashTable.Next(j))
706     Объявляет — SimpEdgeType* e2 = CandidateEdgePtrArray[j];
708     Если (e1 == e2)
709       Переходит к следующей итерации — continue;
711     Объявляет — bool m1 = (e1->v0 == e2->v0 && e1->v1 == e2->v1) || ( IsCoincident(e1->v0, e2->v0, bTestCoincidentBones) && IsCoincident(e1->v1, e2->v1, bTestCoincidentBones) );
718     Объявляет — bool m2 = (e1->v0 == e2->v1 && e1->v1 == e2->v0) || ( IsCoincident(e1->v0, e2->v1, bTestCoincidentBones) && IsCoincident(e1->v1, e2->v0, bTestCoincidentBones));
726     Если (m2)
727       Вызывает Swap(e2->v0, e2->v1)
730     Если (m1 || m2)
732       Вызывает checkSlow(e2->next == e2)
733       Вызывает checkSlow(e2->prev == e2)
735       Записывает в e2->next значение e1->next
736       Записывает в e2->prev значение e1
737       Записывает в e2->next->prev значение e2
738       Записывает в e2->prev->next значение e2
```

<a id="sym-326417"></a>

## SkeletalSimplifier::FSimplifierMeshManager::VisitEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 746 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::VisitEdges(TFunctionRef<void (SimpVertType *,SimpVertType *,int32)> EdgeVisitor)
```

Границы Ctags · строки 746–847

```
749 Объявляет — TArray< SimpVertType*, TInlineAllocator<64> > adjVerts;
750 Если (NumSrcVerts == 0 || NumSrcTris == 0)
753   Завершает вызов без значения
757 Цикл — for (int32 i = 0; i < NumSrcVerts; ++i)
759   Объявляет — SimpVertType* v0 = &VertArray[i];
760   Вызывает v0->DisableFlags(SIMP_MARK2)
763 Цикл — for (int i = 0; i < NumSrcVerts; i++)
766   Объявляет — SimpVertType* v0 = &VertArray[i];
767   Вызывает checkSlow(v0 != NULL)
768   Вызывает check(v0->adjTris.Num() > 0)
771   Если (v0->TestFlags(SIMP_MARK2))
773     Переходит к следующей итерации — continue;
776   Если (v0->TestFlags(SIMP_REMOVED))
778     Переходит к следующей итерации — continue;
782   Вызывает adjVerts.Reset()
783   Объявляет — SimpVertType* v0Smallest = v0;
785   Объявляет — SimpVertType* v = v0;
786   Тело цикла — do
787     Цикл — for (TriIterator triIter = v->adjTris.Begin(); triIter != v->adjTris.End(); ++triIter)
789       Цикл — for (int j = 0; j < 3; j++)
791         Объявляет — SimpVertType* TriVert = (*triIter)->verts[j];
792         Если (TriVert != v)
794           Вызывает adjVerts.AddUnique(TriVert)
798     Записывает в v значение v->next
799     Если (v0Smallest > v)
801       Записывает в v0Smallest значение v
786   Условие продолжения — (v != v0)
806   Перебор — for (SimpVertType* v1 : adjVerts)
810     Если (v0Smallest < v1)
815       Вызывает v0->EnableAdjTriFlagsGroup(SIMP_MARK1)
816       Вызывает v1->DisableAdjTriFlagsGroup(SIMP_MARK1)
818       Объявляет — int32 AdjFaceCount = 0;
819       Объявляет — SimpVertType* vert = v0;
820       Тело цикла — do
822         Цикл — for (TriIterator j = vert->adjTris.Begin(); j != vert->adjTris.End(); ++j)
824           Объявляет — SimpTriType* tri = *j;
825           Обновляет AdjFaceCount операцией += с tri->TestFlags(SIMP_MARK1) ? 0 : 1
827         Записывает в vert значение vert->next
820       Условие продолжения — (vert != v0)
831       Вызывает v0->DisableAdjTriFlagsGroup(SIMP_MARK1)
834       Вызывает EdgeVisitor(v0, v1, AdjFaceCount)
839   Вызывает v0->EnableFlagsGroup(SIMP_MARK2)
842 Цикл — for (int32 i = 0; i < NumSrcVerts; ++i)
844   Объявляет — SimpVertType* v0 = &VertArray[i];
845   Вызывает v0->DisableFlags(SIMP_MARK2)
```

<a id="sym-326418"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FlagBoundary

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 851 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::FlagBoundary(const ESimpElementFlags Flag)
```

Границы Ctags · строки 851–931

```
854 Объявляет — TArray< SimpVertType*, TInlineAllocator<64> > adjVerts;
855 Если (NumSrcVerts == 0 || NumSrcTris == 0)
858   Завершает вызов без значения
861 Цикл — for (int i = 0; i < NumSrcVerts; i++)
864   Объявляет — SimpVertType* v0 = &VertArray[i];
865   Вызывает checkSlow(v0 != NULL)
866   Вызывает check(v0->adjTris.Num() > 0)
869   Если (v0->TestFlags(Flag))
872     Переходит к следующей итерации — continue;
877   Вызывает adjVerts.Reset()
880   Объявляет — SimpVertType* v = v0;
881   Тело цикла — do
882     Цикл — for (TriIterator triIter = v->adjTris.Begin(); triIter != v->adjTris.End(); ++triIter)
884       Цикл — for (int j = 0; j < 3; j++)
886         Объявляет — SimpVertType* TriVert = (*triIter)->verts[j];
887         Если (TriVert != v)
889           Вызывает adjVerts.AddUnique(TriVert)
893     Записывает в v значение v->next
881   Условие продолжения — (v != v0)
897   Перебор — for (SimpVertType* v1 : adjVerts)
899     Если (v0 < v1)
904       Вызывает v0->EnableAdjTriFlagsGroup(SIMP_MARK1)
905       Вызывает v1->DisableAdjTriFlagsGroup(SIMP_MARK1)
907       Объявляет — int faceCount = 0;
908       Объявляет — SimpVertType* vert = v0;
909       Тело цикла — do
911         Цикл — for (TriIterator j = vert->adjTris.Begin(); j != vert->adjTris.End(); ++j)
913           Объявляет — SimpTriType* tri = *j;
914           Обновляет faceCount операцией += с tri->TestFlags(SIMP_MARK1) ? 0 : 1
916         Записывает в vert значение vert->next
909       Условие продолжения — (vert != v0)
920       Вызывает v0->DisableAdjTriFlagsGroup(SIMP_MARK1)
922       Если (faceCount == 1)
925         Вызывает v0->EnableFlagsGroup(Flag)
926         Вызывает v1->EnableFlagsGroup(Flag)
```

<a id="sym-326419"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FlagBoxCorners

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 933 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::FlagBoxCorners(const ESimpElementFlags Flag)
```

Границы Ctags · строки 933–1024

```
937 Объявляет — TArray<int32> VisitedMask;
938 Вызывает VisitedMask.AddZeroed(NumSrcVerts)
940 Цикл — for (int32 i = 0; i < NumSrcVerts; i++)
943   Если (VisitedMask[i] != 0)
945     Переходит к следующей итерации — continue;
950   Объявляет — TArray<FVector, TInlineAllocator<6>> FaceNormals;
952   Объявляет — SimpVertType* Vert = GetVertPtr(i);
953   Объявляет — SimpVertType* seedVert = Vert;
954   Тело цикла — do
956     Цикл — for (TriIterator triIter = Vert->adjTris.Begin(); triIter != Vert->adjTris.End(); ++triIter)
958       Объявляет — bool bIsDuplicate = false;
960       Объявляет — SimpTriType* tri = *triIter;
962       Объявляет — FVector Nrml = (FVector)tri->GetNormal();
964       Цикл — for (int32 fnIdx = 0; fnIdx < FaceNormals.Num(); ++fnIdx)
966         Объявляет — FVector ExistingNormal = FaceNormals[fnIdx];
967         Вызывает ExistingNormal.Normalize()
968         Объявляет — float DotValue = FVector::DotProduct(ExistingNormal, Nrml);
970         Если (1.f - DotValue < 0.133975f)
974           Записывает в bIsDuplicate значение true
975           Обновляет FaceNormals[fnIdx] операцией += с Nrml
976           Переходит к следующей итерации — continue;
982       Если (!bIsDuplicate)
984         Вызывает FaceNormals.Add(Nrml)
990     Объявляет — uint32 Idx = GetVertIndex(Vert);
991     Записывает в VisitedMask[Idx] значение 1
993     Записывает в Vert значение Vert->next
954   Условие продолжения — (Vert != seedVert)
998   Объявляет — int32 FaceCount = FaceNormals.Num();
1000   Если ( FaceNormals.Num() == 3 )
1002     Объявляет — FVector& A = FaceNormals[0];
1003     Объявляет — FVector& B = FaceNormals[1];
1004     Объявляет — FVector& C = FaceNormals[2];
1006     Вызывает A.Normalize()
1007     Вызывает B.Normalize()
1008     Вызывает C.Normalize()
1010     Объявляет — float AdotB = FVector::DotProduct(A, B);
1011     Объявляет — float BdotC = FVector::DotProduct(B, C);
1012     Объявляет — float AdotC = FVector::DotProduct(A, C);
1014     Если (FMath::Abs(AdotB) < 0.259f && FMath::Abs(BdotC) < 0.259f && FMath::Abs(AdotC) < 0.259f)
1016       Вызывает Vert->EnableFlagsGroup(Flag)
```

<a id="sym-326420"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FlagEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1026 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::FlagEdges(const TFunction<bool (const SimpVertType *,const SimpVertType *)> IsDifferent,const ESimpElementFlags Flag)
```

Границы Ctags · строки 1026–1080

```
1028 Объявляет — int32 NumEdges = EdgeArray.Num();
1030 Цикл — for (int32 i = 0; i < NumEdges; ++i)
1032   Объявляет — SimpEdgeType& Edge = EdgeArray[i];
1033   Если (IsDifferent(Edge.v0, Edge.v1))
1035     Вызывает Edge.EnableFlags(Flag)
1036     Вызывает Edge.v0->EnableFlags(Flag)
1037     Вызывает Edge.v1->EnableFlags(Flag)
1041 Цикл — for (int i = 0; i < NumSrcVerts; i++)
1043   Объявляет — SimpVertType* v = &VertArray[i];
1044   Объявляет — SimpVertType* v1 = v;
1046   Если (v1 == nullptr || v1->TestFlags(Flag))
1048     Переходит к следующей итерации — continue;
1051   Если (v1->next == v1)
1053     Переходит к следующей итерации — continue;
1056   Объявляет — bool bAddedFlag = false;
1057   Тело цикла — do
1059     Если (IsDifferent(v, v->next))
1062       Вызывает v->EnableFlags(Flag)
1063       Записывает в bAddedFlag значение true
1065     Записывает в v значение v->next
1057   Условие продолжения — (v != v1)
1069   Если (bAddedFlag)
1071     Записывает в v значение v1
1072     Тело цикла — do
1073       Вызывает v->EnableFlags(Flag)
1074       Записывает в v значение v->next
1072     Условие продолжения — (v != v1)
```

<a id="sym-326421"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetAdjacentTopology

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1082 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::GetAdjacentTopology(const SimpVertType * VertPtr,TriPtrArray & DirtyTris,VertPtrArray & DirtyVerts,EdgePtrArray & DirtyEdges)
```

Границы Ctags · строки 1082–1141

```
1087 Объявляет — SimpVertType* v = const_cast<SimpVertType*>(VertPtr);
1092 Цикл — for (TriIterator triIter = v->adjTris.Begin(); triIter != v->adjTris.End(); ++triIter)
1094   Вызывает DirtyTris.AddUnique(*triIter)
1099 Объявляет — TArray< SimpVertType*, TInlineAllocator<64> > adjVerts;
1100 Вызывает v->FindAdjacentVerts(adjVerts)
1104 Цикл — for (int i = 0, Num = adjVerts.Num(); i < Num; i++)
1106   Вызывает DirtyVerts.AddUnique(adjVerts[i])
1112 Цикл — for (int i = 0, Num = adjVerts.Num(); i < Num; i++)
1114   Вызывает adjVerts[i]->EnableFlags(SIMP_MARK2)
1118 Цикл — for (int i = 0, iMax = adjVerts.Num(); i < iMax; ++i)
1120   Объявляет — SimpVertType* AdjVert = adjVerts[i];
1121   Вызывает AdjVert->EnableAdjVertFlags(SIMP_MARK1)
1123   Цикл — for (TriIterator triIter = AdjVert->adjTris.Begin(); triIter != AdjVert->adjTris.End(); ++triIter)
1125     Объявляет — SimpTriType* tri = *triIter;
1126     Цикл — for (int k = 0; k < 3; k++)
1128       Объявляет — SimpVertType* vert = tri->verts[k];
1129       Если (vert->TestFlags(SIMP_MARK1) && !vert->TestFlags(SIMP_MARK2) && vert != AdjVert)
1131         Объявляет — SimpEdgeType* edge = FindEdge(AdjVert, vert);
1132         Вызывает DirtyEdges.AddUnique(edge)
1134       Вызывает vert->DisableFlags(SIMP_MARK1)
1137   Вызывает AdjVert->DisableFlags(SIMP_MARK2)
```

<a id="sym-326422"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetAdjacentTopology

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1143 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::GetAdjacentTopology(const SimpEdgeType & GroupedEdge,TriPtrArray & DirtyTris,VertPtrArray & DirtyVerts,EdgePtrArray & DirtyEdges)
```

Границы Ctags · строки 1143–1161

```
1149 Объявляет — const SimpVertType* v = GroupedEdge.v0;
1150 Тело цикла — do
1151   Вызывает GetAdjacentTopology(v, DirtyTris, DirtyVerts, DirtyEdges)
1152   Записывает в v значение v->next
1150 Условие продолжения — (v != GroupedEdge.v0)
1155 Записывает в v значение GroupedEdge.v1
1156 Тело цикла — do
1157   Вызывает GetAdjacentTopology(v, DirtyTris, DirtyVerts, DirtyEdges)
1158   Записывает в v значение v->next
1156 Условие продолжения — (v != GroupedEdge.v1)
```

<a id="sym-326423"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveEdgeIfInvalid

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1163 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::RemoveEdgeIfInvalid(EdgePtrArray & CandidateEdges,IdxArray & RemovedEdgeIdxArray)
```

Границы Ctags · строки 1163–1214

```
1166 Объявляет — const uint32 NumCandidateEdges = CandidateEdges.Num();
1167 Цикл — for (uint32 i = 0; i < NumCandidateEdges; ++i)
1170   Объявляет — SimpEdgeType* EdgePtr = CandidateEdges[i];
1173   Если (!EdgePtr)
1173     Переходит к следующей итерации — continue;
1177   Объявляет — auto HasAdjacentFace = [](SimpEdgeType* e)->bool { // Verify that this is truly an edge of a triangle e->v0->EnableAdjVertFlags(SIMP_MARK1); e->v1->DisableAdjVertFlags(SIMP_MARK1); if (e->v0->TestFlags(SIMP_MARK1)) { // Invalid edge results from collapsing a bridge tri // There are no actual triangles connecting these verts e->v0->DisableAdjVertFlags(SIMP_MARK1); return false; } return true; };
1197   Если ( IsInvalid(EdgePtr) || !HasAdjacentFace(EdgePtr) )
1201     Объявляет — const uint32 Idx = RemoveEdge(*EdgePtr);
1205     Если (Idx < INVALID_EDGE_ID)
1207       Вызывает RemovedEdgeIdxArray.AddUnique(Idx)
1209     Записывает в CandidateEdges[i] значение NULL
1213 Возвращает RemovedEdgeIdxArray.Num()
```

<a id="sym-326424"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveEdgeIfInvalid::__anon26c0bd900d02

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1178 · function

```
bool SkeletalSimplifier::FSimplifierMeshManager::RemoveEdgeIfInvalid::__anon26c0bd900d02(SimpEdgeType* e)
```

Лямбда AST · строки 1178–1194

```
1177 Захват лямбды — []
1181 Вызывает e->v0->EnableAdjVertFlags(SIMP_MARK1)
1182 Вызывает e->v1->DisableAdjVertFlags(SIMP_MARK1)
1184 Если (e->v0->TestFlags(SIMP_MARK1))
1188   Вызывает e->v0->DisableAdjVertFlags(SIMP_MARK1)
1190   Возвращает false
1193 Возвращает true
```

<a id="sym-326425"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveEdge

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1216 · function

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::RemoveEdge(const SimpVertType * VertAPtr,const SimpVertType * VertBPtr)
```

Границы Ctags · строки 1216–1249

```
1218 Объявляет — auto HashAndIdx = GetEdgeHashPair(VertAPtr, VertBPtr);
1220 Объявляет — uint32 Idx = HashAndIdx.Key;
1222 Если (Idx == INVALID_EDGE_ID)
1224   Возвращает Idx
1227 Объявляет — SimpEdgeType& Edge = EdgeArray[Idx];
1228 Если (Edge.TestFlags(SIMP_REMOVED))
1230   Записывает в Idx значение INVALID_EDGE_ID
1232 Иначе
1235   Вызывает Edge.EnableFlags(SIMP_REMOVED)
1236   Вызывает EdgeVertIdHashMap.Remove(HashAndIdx.Value, Idx)
1241 Записывает в Edge.prev->next значение Edge.next
1242 Записывает в Edge.next->prev значение Edge.prev
1244 Записывает в Edge.next значение &Edge
1245 Записывает в Edge.prev значение &Edge
1248 Возвращает Idx
```

<a id="sym-326426"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveEdge

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1251 · function

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::RemoveEdge(SimpEdgeType & Edge)
```

Границы Ctags · строки 1251–1278

```
1254 Записывает в Edge.prev->next значение Edge.next
1255 Записывает в Edge.next->prev значение Edge.prev
1257 Записывает в Edge.next значение &Edge
1258 Записывает в Edge.prev значение &Edge
1260 Объявляет — uint32 Idx = GetEdgeIndex(&Edge);
1262 Если (Edge.TestFlags(SIMP_REMOVED))
1264   Записывает в Idx значение INVALID_EDGE_ID
1266 Иначе
1270   Вызывает Edge.EnableFlags(SIMP_REMOVED)
1272   Объявляет — uint32 Hash = HashEdge(Edge.v0, Edge.v1);
1274   Вызывает EdgeVertIdHashMap.Remove(Hash, Idx)
1277 Возвращает Idx
```

<a id="sym-326427"></a>

## SkeletalSimplifier::FSimplifierMeshManager::ReplaceVertInEdge

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1280 · function

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::ReplaceVertInEdge(const SimpVertType * VertAPtr,const SimpVertType * VertBPtr,SimpVertType * VertAprimePtr)
```

Границы Ctags · строки 1280–1300

```
1283 Объявляет — TPair<uint32, uint32> HashAndIdx = GetEdgeHashPair(VertAPtr, VertBPtr);
1284 Объявляет — const uint32 Idx = HashAndIdx.Key;
1285 Объявляет — const uint32 HashValue = HashAndIdx.Value;
1287 Вызывает checkSlow(Idx != INVALID_EDGE_ID)
1288 Объявляет — SimpEdgeType* edge = &EdgeArray[Idx];
1290 Вызывает EdgeVertIdHashMap.Remove(HashValue, Idx)
1292 Вызывает EdgeVertIdHashMap.Add(HashEdge(VertAprimePtr, VertBPtr), Idx)
1294 Если (edge->v0 == VertAPtr)
1295   Записывает в edge->v0 значение VertAprimePtr
1296 Иначе
1297   Записывает в edge->v1 значение VertAprimePtr
1299 Возвращает Idx
```

<a id="sym-326428"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveIfDegenerate

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1302 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::RemoveIfDegenerate(TriPtrArray & CandidateTrisPtrArray)
```

Границы Ctags · строки 1302–1335

```
1304 Объявляет — int32 NumRemoved = 0;
1307 Перебор — for (SimpTriType* CandidateTriPtr : CandidateTrisPtrArray)
1309   Если (CandidateTriPtr->TestFlags(SIMP_REMOVED))
1310     Переходит к следующей итерации — continue;
1313   Объявляет — const FVector& p0 = (FVector)CandidateTriPtr->verts[0]->GetPos();
1314   Объявляет — const FVector& p1 = (FVector)CandidateTriPtr->verts[1]->GetPos();
1315   Объявляет — const FVector& p2 = (FVector)CandidateTriPtr->verts[2]->GetPos();
1316   Объявляет — const FVector n = (p2 - p0) ^ (p1 - p0);
1318   Если (n.SizeSquared() == 0.0f)
1320     Операция — NumRemoved++
1321     Вызывает CandidateTriPtr->EnableFlags(SIMP_REMOVED)
1324     Цикл — for (int j = 0; j < 3; j++)
1326       Объявляет — SimpVertType* vert = CandidateTriPtr->verts[j];
1327       Вызывает vert->adjTris.Remove(CandidateTriPtr)
1333 Обновляет ReducedNumTris операцией -= с NumRemoved
1334 Возвращает NumRemoved
```

<a id="sym-326429"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveDegenerateTris

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1339 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::RemoveDegenerateTris()
```

Границы Ctags · строки 1339–1353

```
1342 Объявляет — TriPtrArray TriPtrs;
1343 Вызывает ResizeArray(TriPtrs, NumSrcTris)
1346 Цикл — for (int32 i = 0, IMax = NumSrcTris; i < IMax; ++i)
1348   Записывает в TriPtrs[i] значение &TriArray[i]
1352 Возвращает RemoveIfDegenerate(TriPtrs)
```

<a id="sym-326430"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveIfDegenerate

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1355 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::RemoveIfDegenerate(VertPtrArray & CandidateVertPtrArray)
```

Границы Ctags · строки 1355–1379

```
1357 Объявляет — int32 NumRemoved = 0;
1359 Перебор — for (SimpVertType* VertPtr : CandidateVertPtrArray)
1361   Если (VertPtr->TestFlags(SIMP_REMOVED))
1362     Переходит к следующей итерации — continue;
1364   Если (VertPtr->adjTris.Num() == 0)
1366     Операция — NumRemoved++
1367     Вызывает VertPtr->EnableFlags(SIMP_REMOVED)
1370     Записывает в VertPtr->prev->next значение VertPtr->next
1371     Записывает в VertPtr->next->prev значение VertPtr->prev
1372     Записывает в VertPtr->next значение VertPtr
1373     Записывает в VertPtr->prev значение VertPtr
1377 Обновляет ReducedNumVerts операцией -= с NumRemoved
1378 Возвращает NumRemoved
```

<a id="sym-326431"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveDegenerateVerts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1381 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::RemoveDegenerateVerts()
```

Границы Ctags · строки 1381–1395

```
1384 Объявляет — VertPtrArray VertPtrs;
1385 Вызывает ResizeArray(VertPtrs, NumSrcVerts)
1389 Цикл — for (int32 i = 0, IMax = NumSrcVerts; i < IMax; ++i)
1391   Записывает в VertPtrs[i] значение &VertArray[i]
1394 Возвращает RemoveIfDegenerate(VertPtrs)
```

<a id="sym-326432"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveIfDegenerate

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1397 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::RemoveIfDegenerate(EdgePtrArray & CandidateEdges,IdxArray & RemovedEdgeIdxArray)
```

Границы Ctags · строки 1397–1447

```
1399 Объявляет — const uint32 NumCandidateEdges = CandidateEdges.Num();
1402 Цикл — for (uint32 i = 0; i < NumCandidateEdges; i++)
1404   Объявляет — SimpEdgeType* edge = CandidateEdges[i];
1406   Если (edge->TestFlags(SIMP_REMOVED))
1407     Переходит к следующей итерации — continue;
1409   Объявляет — SimpEdgeType* e = edge;
1410   Тело цикла — do
1411     Вызывает CandidateEdges.AddUnique(e)
1412     Записывает в e значение e->next
1410   Условие продолжения — (e != edge)
1417 Цикл — for (uint32 i = 0, Num = CandidateEdges.Num(); i < Num; i++)
1419   Объявляет — SimpEdgeType* edge = CandidateEdges[i];
1421   Если (edge->TestFlags(SIMP_REMOVED))
1422     Переходит к следующей итерации — continue;
1424   Если (edge->v0 == edge->v1)
1426     Вызывает edge->EnableFlags(SIMP_REMOVED)
1428     Объявляет — uint32 Idx = RemoveEdge(*edge);
1429     Если (Idx < INVALID_EDGE_ID)
1431       Вызывает RemovedEdgeIdxArray.AddUnique(Idx)
1434   Иначе
1434     Если (edge->v0->TestFlags(SIMP_REMOVED) || edge->v1->TestFlags(SIMP_REMOVED))
1438       Объявляет — uint32 Idx = RemoveEdge(*edge);
1439       Если (Idx < INVALID_EDGE_ID)
1441         Вызывает RemovedEdgeIdxArray.AddUnique(Idx)
1446 Возвращает RemovedEdgeIdxArray.Num()
```

<a id="sym-326433"></a>

## SkeletalSimplifier::FSimplifierMeshManager::UpdateVertexAttriuteIDs

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1449 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::UpdateVertexAttriuteIDs(EdgePtrArray & InCoincidentEdges)
```

Границы Ctags · строки 1449–1568

```
1454 Объявляет — EdgePtrArray CoincidentEdges;
1455 Перебор — for (SimpEdgeType* EdgePtr : InCoincidentEdges)
1457   Если (!EdgePtr || !EdgePtr->v0 || !EdgePtr->v1 || IsRemoved(EdgePtr))
1459     Переходит к следующей итерации — continue;
1462   Вызывает CoincidentEdges.Add(EdgePtr)
1466 Объявляет — int32 NumCoincidentEdges = CoincidentEdges.Num();
1468 Если (NumCoincidentEdges == 0)
1470   Завершает вызов без значения
1473 Если (NumCoincidentEdges > 2)
1476   Завершает вызов без значения
1481 Если (NumCoincidentEdges == 1)
1484   Объявляет — SimpEdgeType* EdgePtr = CoincidentEdges[0];
1487   Объявляет — auto v0IDs = EdgePtr->v0->vert.BasicAttributes.ElementIDs;
1488   Объявляет — auto v1IDs = EdgePtr->v1->vert.BasicAttributes.ElementIDs;
1491   Объявляет — SimpVertType* v0 = EdgePtr->v0;
1492   Объявляет — SimpVertType* vCurrent = v0;
1493   Цикл с условием — while (vCurrent->next != v0)
1495     Записывает в vCurrent значение vCurrent->next
1498     Объявляет — auto MaskIDs = vCurrent->vert.BasicAttributes.ElementIDs - v0IDs;
1501     Вызывает vCurrent->vert.BasicAttributes.ElementIDs.MaskedCopy(MaskIDs, v1IDs)
1506 Если (NumCoincidentEdges == 2)
1509   Объявляет — SimpVertType* v0[2];
1510   Объявляет — SimpVertType* v1[2];
1512   Цикл — for (int i = 0; i < 2; ++i)
1514     Объявляет — SimpEdgeType* EdgePtr = CoincidentEdges[i];
1516     Записывает в v0[i] значение EdgePtr->v0
1517     Записывает в v1[i] значение EdgePtr->v1
1530   Если (v1[0] != v1[1] && v0[0] != v0[1])
1533     Объявляет — auto v0MaskIDs = v0[0]->vert.BasicAttributes.ElementIDs - v0[1]->vert.BasicAttributes.ElementIDs;
1536     Объявляет — auto v1MaskIDs = v1[0]->vert.BasicAttributes.ElementIDs - v1[1]->vert.BasicAttributes.ElementIDs;
1539     Вызывает v1[0]->vert.BasicAttributes.ElementIDs.MaskedCopy(v1MaskIDs, v0MaskIDs, v0[0]->vert.BasicAttributes.ElementIDs)
1540     Вызывает v1[1]->vert.BasicAttributes.ElementIDs.MaskedCopy(v1MaskIDs, v0MaskIDs, v0[1]->vert.BasicAttributes.ElementIDs)
1545   Цикл — for (int i = 0; i < 2; ++i)
1547     Объявляет — SimpEdgeType* EdgePtr = CoincidentEdges[i];
1548     Объявляет — auto v0IDs = v0[i]->vert.BasicAttributes.ElementIDs;
1549     Объявляет — auto v1IDs = v1[i]->vert.BasicAttributes.ElementIDs;
1551     Объявляет — SimpVertType* vCurrent = v0[i];
1552     Цикл с условием — while (vCurrent->next != v0[i])
1554       Записывает в vCurrent значение vCurrent->next
1555       Если (vCurrent != v0[0] && vCurrent != v0[1])
1558         Объявляет — auto MaskIDs = vCurrent->vert.BasicAttributes.ElementIDs - v0IDs;
1561         Вызывает vCurrent->vert.BasicAttributes.ElementIDs.MaskedCopy(MaskIDs, v1IDs)
```

<a id="sym-326434"></a>

## SkeletalSimplifier::FSimplifierMeshManager::CollapseEdge

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1570 · function

```
bool SkeletalSimplifier::FSimplifierMeshManager::CollapseEdge(SimpEdgeType * EdgePtr,IdxArray & RemovedEdgeIdxArray)
```

Границы Ctags · строки 1570–1742

```
1572 Объявляет — SimpVertType* v0 = EdgePtr->v0;
1573 Объявляет — SimpVertType* v1 = EdgePtr->v1;
1576 Вызывает checkSlow(v0 && v1)
1577 Вызывает checkSlow(EdgePtr == FindEdge(v0, v1))
1579 Вызывает checkSlow(v0->adjTris.Num() > 0)
1580 Вызывает checkSlow(v1->adjTris.Num() > 0)
1589 Вызывает v0->EnableAdjVertFlags(SIMP_MARK1)
1590 Вызывает v1->DisableAdjVertFlags(SIMP_MARK1)
1592 Если (v0->TestFlags(SIMP_MARK1))
1596   Вызывает v0->DisableAdjVertFlags(SIMP_MARK1)
1598   Вызывает EdgePtr->EnableFlags(SIMP_REMOVED)
1599   Объявляет — const uint32 Idx = RemoveEdge(*EdgePtr);
1600   Если (Idx < INVALID_EDGE_ID)
1602     Вызывает RemovedEdgeIdxArray.AddUnique(Idx)
1606   Возвращает false
1613 Если (v0->TestFlags(SIMP_LOCKED))
1614   Вызывает v1->EnableFlags(SIMP_LOCKED)
1617 Вызывает v0->DisableFlags(SIMP_LOCKED)
1621 Цикл — for (TriIterator triIter = v0->adjTris.Begin(); triIter != v0->adjTris.End(); ++triIter)
1623   Объявляет — SimpTriType* TriPtr = *triIter;
1624   Цикл — for (int j = 0; j < 3; j++)
1626     Объявляет — SimpVertType* VertPtr = TriPtr->verts[j];
1627     Если (VertPtr->TestFlags(SIMP_MARK1))
1633       Объявляет — uint32 Idx = RemoveEdge(VertPtr, v1);
1634       Если (Idx < INVALID_EDGE_ID)
1636         Вызывает RemovedEdgeIdxArray.AddUnique(Idx)
1639       Вызывает ReplaceVertInEdge(v0, VertPtr, v1)
1641       Вызывает VertPtr->DisableFlags(SIMP_MARK1)
1648 Вызывает v0->EnableAdjVertFlags(SIMP_MARK1)
1649 Вызывает v0->DisableFlags(SIMP_MARK1)
1650 Вызывает v1->DisableFlags(SIMP_MARK1)
1652 Цикл — for (TriIterator triIter = v1->adjTris.Begin(); triIter != v1->adjTris.End(); ++triIter)
1654   Объявляет — SimpTriType* TriPtr = *triIter;
1655   Цикл — for (int j = 0; j < 3; j++)
1657     Объявляет — SimpVertType* VertPtr = TriPtr->verts[j];
1658     Если (VertPtr->TestFlags(SIMP_MARK1))
1660       Объявляет — const uint32 Idx = RemoveEdge(v0, VertPtr);
1661       Если (Idx < INVALID_EDGE_ID)
1663         Вызывает RemovedEdgeIdxArray.AddUnique(Idx)
1666       Вызывает VertPtr->DisableFlags(SIMP_MARK1)
1671 Вызывает v1->DisableAdjVertFlags(SIMP_MARK1)
1675 Объявляет — TriPtrArray v0AdjTris;
1677 Объявляет — uint32 i = 0;
1678 Вызывает ResizeArray(v0AdjTris, v0->adjTris.Num())
1681 Цикл — for (TriIterator triIter = v0->adjTris.Begin(); triIter != v0->adjTris.End(); ++triIter)
1683   Записывает в v0AdjTris[i] значение *triIter
1684   Операция — i++
1688 Цикл — for (int32 i = 0, iMax = v0AdjTris.Num(); i < iMax; ++i)
1690   Объявляет — SimpTriType* TriPtr = v0AdjTris[i];
1692   Вызывает checkSlow(!TriPtr->TestFlags(SIMP_REMOVED))
1693   Вызывает checkSlow(TriPtr->HasVertex(v0))
1695   Если (TriPtr->HasVertex(v1))
1698     Операция — ReducedNumTris--
1699     Вызывает RemoveTri(*TriPtr)
1701   Иначе
1704     Вызывает ReplaceTriVertex(*TriPtr, *v0, *v1)
1710 Вызывает v1->EnableAdjVertFlags(SIMP_MARK1)
1711 Цикл — for (TriIterator triIter = v1->adjTris.Begin(); triIter != v1->adjTris.End(); ++triIter)
1713   Объявляет — SimpTriType* TriPtr = *triIter;
1715   Цикл — for (int i = 0; i < 3; i++)
1717     Объявляет — SimpVertType* VertPtr = TriPtr->verts[i];
1718     Если (VertPtr->TestFlags(SIMP_MARK1))
1720       Вызывает VertPtr->DisableFlags(SIMP_MARK1)
1727 Вызывает v0->adjTris.Clear()
1728 Вызывает v0->EnableFlags(SIMP_REMOVED)
1731 Объявляет — const uint32 Idx = RemoveEdge(*EdgePtr);
1732 Если (Idx < INVALID_EDGE_ID)
1734   Вызывает RemovedEdgeIdxArray.AddUnique(Idx)
1739 Операция — ReducedNumVerts--
1741 Возвращает true
```

<a id="sym-326435"></a>

## SkeletalSimplifier::FSimplifierMeshManager::OutputMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1744 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::OutputMesh(MeshVertType * verts,uint32 * indexes,TArray<int32> * LockedVerts)
```

Границы Ctags · строки 1744–1807

```
1749 Объявляет — int32 NumValidVerts = 0;
1750 Цикл — for (int32 i = 0; i < NumSrcVerts; i++)
1751   Обновляет NumValidVerts операцией += с VertArray[i].TestFlags(SIMP_REMOVED) ? 0 : 1
1753 Вызывает check(NumValidVerts <= ReducedNumVerts)
1756 Объявляет — FHashTable HashTable(4096, NumValidVerts);
1757 Объявляет — int32 numV = 0;
1758 Объявляет — int32 numI = 0;
1760 Цикл — for (int32 i = 0; i < NumSrcTris; i++)
1762   Если (TriArray[i].TestFlags(SIMP_REMOVED))
1763     Переходит к следующей итерации — continue;
1766   Цикл — for (int j = 0; j < 3; j++)
1768     Объявляет — SimpVertType* vert = TriArray[i].verts[j];
1769     Вызывает checkSlow(!vert->TestFlags(SIMP_REMOVED))
1770     Вызывает checkSlow(vert->adjTris.Num() != 0)
1772     Объявляет — const FVector& p = (FVector)vert->GetPos();
1773     Объявляет — uint32 hash = HashPoint(p);
1774     Объявляет — uint32 f;
1775     Цикл — for (f = HashTable.First(hash); HashTable.IsValid(f); f = HashTable.Next(f))
1777       Если (vert->vert == verts[f])
1778         Выходит из ближайшего цикла или switch — break;
1780     Если (!HashTable.IsValid(f))
1783       Если (LockedVerts != NULL && vert->TestFlags(SIMP_LOCKED))
1785         Вызывает LockedVerts->Push(numV)
1788       Вызывает HashTable.Add(hash, numV)
1789       Записывает в verts[numV] значение vert->vert
1790       Записывает в indexes[numI++] значение numV
1791       Операция — numV++
1793     Иначе
1795       Записывает в indexes[numI++] значение f
1800 Ветка препроцессора — #if 0
1801   Вызывает check(numV <= NumValidVerts)
1802   Вызывает check(numI <= numTris * 3)
1804   Записывает в numVerts значение numV
1805   Записывает в numTris значение numI / 3
```

<a id="sym-326436"></a>

## SkeletalSimplifier::FSimplifierMeshManager::CountDegeneratesTris

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1810 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::CountDegeneratesTris() const
```

Границы Ctags · строки 1810–1834

```
1812 Объявляет — int32 DegenerateCount = 0;
1815 Цикл — for (int i = 0; i < NumSrcTris; i++)
1817   Объявляет — const SimpTriType* tri = &TriArray[i];
1819   Если (tri->TestFlags(SIMP_REMOVED))
1820     Переходит к следующей итерации — continue;
1822   Объявляет — const FVector& p0 = (FVector)tri->verts[0]->GetPos();
1823   Объявляет — const FVector& p1 = (FVector)tri->verts[1]->GetPos();
1824   Объявляет — const FVector& p2 = (FVector)tri->verts[2]->GetPos();
1825   Объявляет — const FVector n = (p2 - p0) ^ (p1 - p0);
1827   Если (n.SizeSquared() == 0.0f)
1829     Операция — DegenerateCount++
1833 Возвращает DegenerateCount
```

<a id="sym-326437"></a>

## SkeletalSimplifier::FSimplifierMeshManager::CountDegenerateEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1836 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::CountDegenerateEdges() const
```

Границы Ctags · строки 1836–1858

```
1839 Объявляет — int32 DegenerateCount = 0;
1840 Объявляет — const SkeletalSimplifier::SimpEdgeType* Edges = EdgeArray.GetData();
1841 Объявляет — int32 NumEdges = EdgeArray.Num();
1843 Цикл — for (int32 i = 0; i < NumEdges; ++i)
1845   Объявляет — const SkeletalSimplifier::SimpEdgeType& Edge = Edges[i];
1847   Если (Edge.TestFlags(SIMP_REMOVED))
1848     Переходит к следующей итерации — continue;
1850   Если (Edge.v0 == Edge.v1)
1852     Операция — DegenerateCount++
1857 Возвращает DegenerateCount
```

<a id="sym-326438"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FractionNonManifoldEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.cpp, строка 1883 · function

```
float SkeletalSimplifier::FSimplifierMeshManager::FractionNonManifoldEdges(bool bLockNonManifoldEdges)
```

Границы Ctags · строки 1883–2001

```
1886 Объявляет — int32 NumVisitedEdges = 0;
1887 Объявляет — int32 NumNonManifoldEdges = 0;
1889 Объявляет — TArray< SimpVertType*, TInlineAllocator<64> > adjVerts;
1890 Если (NumSrcVerts == 0 || NumSrcTris == 0)
1893   Возвращает 0.f
1897 Цикл — for (int32 i = 0; i < NumSrcVerts; ++i)
1899   Объявляет — SimpVertType* v0 = &VertArray[i];
1900   Вызывает v0->DisableFlags(SIMP_MARK2)
1903 Цикл — for (int i = 0; i < NumSrcVerts; i++)
1906   Объявляет — SimpVertType* v0 = &VertArray[i];
1907   Вызывает checkSlow(v0 != NULL)
1908   Вызывает check(v0->adjTris.Num() > 0)
1911   Если (v0->TestFlags(SIMP_MARK2))
1913     Переходит к следующей итерации — continue;
1916   Если (v0->TestFlags(SIMP_REMOVED))
1918     Переходит к следующей итерации — continue;
1922   Вызывает adjVerts.Reset()
1923   Объявляет — SimpVertType* v0Smallest = v0;
1925   Объявляет — SimpVertType* v = v0;
1926   Тело цикла — do
1927     Цикл — for (TriIterator triIter = v->adjTris.Begin(); triIter != v->adjTris.End(); ++triIter)
1929       Цикл — for (int j = 0; j < 3; j++)
1931         Объявляет — SimpVertType* TriVert = (*triIter)->verts[j];
1932         Если (TriVert != v)
1934           Вызывает adjVerts.AddUnique(TriVert)
1938     Записывает в v значение v->next
1939     Если (v0Smallest > v)
1941       Записывает в v0Smallest значение v
1926   Условие продолжения — (v != v0)
1946   Перебор — for (SimpVertType* v1 : adjVerts)
1950     Если (v0Smallest < v1)
1955       Вызывает v0->EnableAdjTriFlagsGroup(SIMP_MARK1)
1956       Вызывает v1->DisableAdjTriFlagsGroup(SIMP_MARK1)
1958       Объявляет — int32 AdjFaceCount = 0;
1959       Объявляет — SimpVertType* vert = v0;
1960       Тело цикла — do
1962         Цикл — for (TriIterator j = vert->adjTris.Begin(); j != vert->adjTris.End(); ++j)
1964           Объявляет — SimpTriType* tri = *j;
1965           Обновляет AdjFaceCount операцией += с tri->TestFlags(SIMP_MARK1) ? 0 : 1
1967         Записывает в vert значение vert->next
1960       Условие продолжения — (vert != v0)
1971       Вызывает v0->DisableAdjTriFlagsGroup(SIMP_MARK1)
1975       Операция — NumVisitedEdges++
1976       Если (AdjFaceCount > 2)
1978         Операция — NumNonManifoldEdges++
1979         Если (bLockNonManifoldEdges)
1982           Вызывает v0->EnableFlagsGroup(SIMP_LOCKED)
1983           Вызывает v1->EnableFlagsGroup(SIMP_LOCKED)
1991   Вызывает v0->EnableFlagsGroup(SIMP_MARK2)
1994 Цикл — for (int32 i = 0; i < NumSrcVerts; ++i)
1996   Объявляет — SimpVertType* v0 = &VertArray[i];
1997   Вызывает v0->DisableFlags(SIMP_MARK2)
2000 Возвращает float(NumNonManifoldEdges) / (float(NumVisitedEdges) +0.01f)
```

<a id="sym-326439"></a>

## SkeletalSimplifier::ResizeArray

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 16 · function

```
void SkeletalSimplifier::ResizeArray(TArray<ValueType,AllocatorType> & Array,const int32 Size)
```

AST · строки 16–20

```
18 Вызывает Array.Empty(Size)
19 Вызывает Array.AddUninitialized(Size)
```

<a id="sym-326440"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FSimplifierMeshManager

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 67 · prototype

```
SkeletalSimplifier::FSimplifierMeshManager::FSimplifierMeshManager(const MeshVertType * InSrcVerts,const uint32 InNumSrcVerts,const uint32 * InSrcIndexes,const uint32 InNumSrcIndexes,const bool bMergeBonesIfSamePos)
```

[Разбор связанной реализации](symbols-0327.md#sym-326396)

<a id="sym-326441"></a>

## SkeletalSimplifier::FSimplifierMeshManager::~FSimplifierMeshManager

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 70 · prototype

```
SkeletalSimplifier::FSimplifierMeshManager::~FSimplifierMeshManager()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-326442"></a>

## SkeletalSimplifier::FSimplifierMeshManager::OutputMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 74 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::OutputMesh(MeshVertType * verts,uint32 * indexes,TArray<int32> * LockedVerts=NULL)
```

[Разбор связанной реализации](symbols-0327.md#sym-326435)

Комментарий исходника

```
Extract the currently valid verts / indices from this object.  If LockedVerts != NULL
then the indices of verts that had locked state will be passed out too.
```

<a id="sym-326443"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FlagBoundary

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 79 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::FlagBoundary(const ESimpElementFlags Flag)
```

[Разбор связанной реализации](symbols-0327.md#sym-326418)

Комментарий исходника

```
Apply the flag to all verts on the edge of the mesh.
```

<a id="sym-326444"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FlagBoxCorners

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 82 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::FlagBoxCorners(const ESimpElementFlags Flag)
```

[Разбор связанной реализации](symbols-0327.md#sym-326419)

Комментарий исходника

```
Apply a flag to all verts that are identified as being at the corner of a box.
```

<a id="sym-326445"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FlagEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 85 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::FlagEdges(const TFunction<bool (const SimpVertType *,const SimpVertType *)> IsDifferent,const ESimpElementFlags Flag)
```

[Разбор связанной реализации](symbols-0327.md#sym-326420)

Комментарий исходника

```
Apply flag to edges when the IsDifferent(AVert, BVert) == true
```

<a id="sym-326446"></a>

## SkeletalSimplifier::FSimplifierMeshManager::VisitEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 88 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::VisitEdges(TFunctionRef<void (SimpVertType *,SimpVertType *,int32)> EdgeVisitor)
```

[Разбор связанной реализации](symbols-0327.md#sym-326417)

Комментарий исходника

```
Visit each edge group, and call EdgeVisitor(VertexA, VertexB, NumAdjacentFaces)
```

<a id="sym-326447"></a>

## SkeletalSimplifier::FSimplifierMeshManager::UpdateVertexAttributes

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 91 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::UpdateVertexAttributes(SimpVertType & Vertex,const MeshVertType & AttributeVert)
```

Выполняет присваивание Vertex.vert из AttributeVert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–95

```
94 Записывает в Vertex.vert значение AttributeVert
```

<a id="sym-326448"></a>

## SkeletalSimplifier::FSimplifierMeshManager::UpdateVertexAttriuteIDs

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 98 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::UpdateVertexAttriuteIDs(EdgePtrArray & CoincidentEdges)
```

[Разбор связанной реализации](symbols-0327.md#sym-326433)

Комментарий исходника

```
copy the element IDs for the correct attributes from v1 to v0 in preparation for collapse.
```

<a id="sym-326449"></a>

## SkeletalSimplifier::FSimplifierMeshManager::CountDegeneratesTris

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 101 · prototype

```
int32 SkeletalSimplifier::FSimplifierMeshManager::CountDegeneratesTris() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326436)

Комментарий исходника

```
Count the number of triangles with zero area.
```

<a id="sym-326450"></a>

## SkeletalSimplifier::FSimplifierMeshManager::CountDegenerateEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 104 · prototype

```
int32 SkeletalSimplifier::FSimplifierMeshManager::CountDegenerateEdges() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326437)

Комментарий исходника

```
Count the number of edges with zero length.
```

<a id="sym-326451"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FractionNonManifoldEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 107 · prototype

```
float SkeletalSimplifier::FSimplifierMeshManager::FractionNonManifoldEdges(bool bLockNonManifoldEdges=false)
```

[Разбор связанной реализации](symbols-0327.md#sym-326438)

Комментарий исходника

```
Fraction (0 to 1) of edge-groups with more than two adjacent tris, optionally lock these edges
```

<a id="sym-326452"></a>

## SkeletalSimplifier::FSimplifierMeshManager::HashPoint

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 110 · function

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::HashPoint(const FVector & p)
```

AST · строки 110–121

```
112 Объявляет — union { float f; uint32 i; } x;
113 Объявляет — union { float f; uint32 i; } y;
114 Объявляет — union { float f; uint32 i; } z;
116 Записывает в x.f значение p.X
117 Записывает в y.f значение p.Y
118 Записывает в z.f значение p.Z
120 Возвращает Murmur32({ x.i, y.i, z.i })
```

<a id="sym-326453"></a>

## SkeletalSimplifier::FSimplifierMeshManager::TotalNumEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 123 · function

```
int32 SkeletalSimplifier::FSimplifierMeshManager::TotalNumEdges() const
```

Возвращает результат EdgeArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает EdgeArray.Num()
```

<a id="sym-326454"></a>

## SkeletalSimplifier::FSimplifierMeshManager::IsInvalid

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 129 · function

```
bool SkeletalSimplifier::FSimplifierMeshManager::IsInvalid(const SimpEdgeType * EdgePtr) const
```

AST · строки 129–132

```
131 Возвращает (EdgePtr->v0->adjTris.Num() == 0 || EdgePtr->v1->adjTris.Num() == 0)
```

<a id="sym-326455"></a>

## SkeletalSimplifier::FSimplifierMeshManager::IsCoincident

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 135 · function

```
bool SkeletalSimplifier::FSimplifierMeshManager::IsCoincident(const SimpVertType * AVertPtr,const SimpVertType * BVertPtr,bool bCompairBones=true) const
```

AST · строки 135–139

```
137 Объявляет — bool bCoincident = ( AVertPtr->GetPos() == BVertPtr->GetPos() && (!bCompairBones || AVertPtr->vert.GetSparseBones().IsApproxEquals(BVertPtr->vert.GetSparseBones())) );
138 Возвращает bCoincident
```

<a id="sym-326456"></a>

## SkeletalSimplifier::FSimplifierMeshManager::IsRemoved

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 141 · function

```
bool SkeletalSimplifier::FSimplifierMeshManager::IsRemoved(const SimpEdgeType * EdgePtr) const
```

Возвращает результат EdgePtr->TestFlags с аргументами SIMP_REMOVED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает EdgePtr->TestFlags(SIMP_REMOVED)
```

<a id="sym-326457"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetEdgePtr

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 146 · function

```
SimpEdgeType * SkeletalSimplifier::FSimplifierMeshManager::GetEdgePtr(const uint32 Idx)
```

AST · строки 146–150

```
148 Вызывает checkSlow(Idx < uint32(EdgeArray.Num()))
149 Возвращает &EdgeArray[Idx]
```

<a id="sym-326458"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetEdgePtr

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 152 · function

```
const SimpEdgeType * SkeletalSimplifier::FSimplifierMeshManager::GetEdgePtr(const uint32 Idx) const
```

AST · строки 152–156

```
154 Вызывает checkSlow(Idx < uint32(EdgeArray.Num()))
155 Возвращает &EdgeArray[Idx]
```

<a id="sym-326459"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetVertPtr

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 158 · function

```
SimpVertType * SkeletalSimplifier::FSimplifierMeshManager::GetVertPtr(const uint32 Idx)
```

AST · строки 158–162

```
160 Вызывает checkSlow(Idx < uint32(NumSrcVerts))
161 Возвращает &VertArray[Idx]
```

<a id="sym-326460"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetVertPtr

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 164 · function

```
const SimpVertType * SkeletalSimplifier::FSimplifierMeshManager::GetVertPtr(const uint32 Idx) const
```

AST · строки 164–168

```
166 Вызывает checkSlow(Idx < uint32(NumSrcVerts))
167 Возвращает &VertArray[Idx]
```

<a id="sym-326461"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetVertIndex

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 172 · function

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::GetVertIndex(const SimpVertType * VertPtr) const
```

AST · строки 172–176

```
174 Объявляет — ptrdiff_t Index = VertPtr - &VertArray[0];
175 Возвращает (uint32)Index
```

<a id="sym-326462"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetTriIndex

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 178 · function

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::GetTriIndex(const SimpTriType * TriPtr) const
```

AST · строки 178–182

```
180 Объявляет — ptrdiff_t Index = TriPtr - &TriArray[0];
181 Возвращает (uint32)Index
```

<a id="sym-326463"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetEdgeIndex

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 184 · function

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::GetEdgeIndex(const SimpEdgeType * EdgePtr) const
```

AST · строки 184–188

```
186 Объявляет — ptrdiff_t Index = EdgePtr - &EdgeArray[0];
187 Возвращает (uint32)Index
```

<a id="sym-326464"></a>

## SkeletalSimplifier::FSimplifierMeshManager::MergeGroups

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 194 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::MergeGroups(SimpVertType * A,SimpVertType * B)
```

AST · строки 194–220

```
199 Записывает в A->next->prev значение B->prev
200 Записывает в B->prev->next значение A->next
202 Записывает в A->next значение B
203 Записывает в B->prev значение A
```

<a id="sym-326465"></a>

## SkeletalSimplifier::FSimplifierMeshManager::PropagateFlag

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 225 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::PropagateFlag(SimpVertType & MemberOfGroup)
```

AST · строки 225–241

```
228 Объявляет — uint32 flags = 0;
230 Объявляет — SimpVertType* v = &MemberOfGroup;
231 Тело цикла — do
232   Обновляет flags операцией |= с v->flags & FlagToPropagate
233   Записывает в v значение v->next
231 Условие продолжения — (v != &MemberOfGroup)
236 Записывает в v значение &MemberOfGroup
237 Тело цикла — do
238   Обновляет v->flags операцией |= с flags
239   Записывает в v значение v->next
237 Условие продолжения — (v != &MemberOfGroup)
```

<a id="sym-326466"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetEdgesInGroup

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 244 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::GetEdgesInGroup(const SimpEdgeType & seedEdge,EdgePtrArray & InOutEdgeGroup) const
```

AST · строки 244–251

```
246 Объявляет — SimpEdgeType* EdgePtr = const_cast<SimpEdgeType*>(&seedEdge);
247 Тело цикла — do
248   Вызывает InOutEdgeGroup.Add(EdgePtr)
249   Записывает в EdgePtr значение EdgePtr->next
247 Условие продолжения — (EdgePtr != &seedEdge)
```

<a id="sym-326467"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetVertsInGroup

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 254 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::GetVertsInGroup(const SimpVertType & seedVert,VertPtrArray & InOutVertGroup) const
```

AST · строки 254–262

```
256 Объявляет — SimpVertType* VertPtr = const_cast<SimpVertType*>(&seedVert);
257 Объявляет — SimpVertType* v0 = VertPtr;
258 Тело цикла — do
259   Вызывает InOutVertGroup.Add(v0)
260   Записывает в v0 значение v0->next
258 Условие продолжения — (v0 != VertPtr)
```

<a id="sym-326468"></a>

## SkeletalSimplifier::FSimplifierMeshManager::PruneVerts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 266 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::PruneVerts(SimpVertType & seedVert)
```

AST · строки 266–289

```
269 Объявляет — VertPtrArray VertsInVertGroup;
270 Вызывает GetVertsInGroup(seedVert, VertsInVertGroup)
273 Цикл — for (int32 i = 0, Imax = VertsInVertGroup.Num(); i < Imax; ++i)
275   Объявляет — SimpVertType* v = VertsInVertGroup[i];
276   Если (v->TestFlags(FlagValue))
279     Записывает в v->prev->next значение v->next
280     Записывает в v->next->prev значение v->prev
281     Записывает в v->next значение v
282     Записывает в v->prev значение v
285     Вызывает v->DisableFlags(SIMP_LOCKED)
```

<a id="sym-326469"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetDegree

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 292 · function

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::GetDegree(const SimpVertType & Vert) const
```

AST · строки 292–306

```
294 Объявляет — uint32 Degree = 0;
296 Объявляет — const SimpVertType* StartVertPtr = &Vert;
298 Объявляет — const SimpVertType* VertPtr = StartVertPtr;
299 Тело цикла — do
300   Обновляет Degree операцией += с VertPtr->adjTris.Num()
301   Записывает в VertPtr значение VertPtr->next
299 Условие продолжения — (VertPtr != StartVertPtr)
305 Возвращает Degree
```

<a id="sym-326470"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetAdjacentTopology

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 308 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::GetAdjacentTopology(const SimpVertType * VertPtr,TriPtrArray & AdjacentTris,VertPtrArray & AdjacentVerts,EdgePtrArray & AdjacentEdges)
```

[Разбор связанной реализации](symbols-0327.md#sym-326421)

Комментарий исходника

```
Gather all the tri, verts, and edges that will be affected by moving this vert.
```

<a id="sym-326471"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetAdjacentTopology

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 311 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::GetAdjacentTopology(const SimpEdgeType & GroupedEdge,TriPtrArray & AdjacentTris,VertPtrArray & AdjacentVerts,EdgePtrArray & AdjacentEdges)
```

[Разбор связанной реализации](symbols-0327.md#sym-326422)

<a id="sym-326472"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetCoincidentVertGroups

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 318 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::GetCoincidentVertGroups(VertPtrArray & CoincidentVertGroups)
```

[Разбор связанной реализации](symbols-0327.md#sym-326402)

<a id="sym-326473"></a>

## SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 331 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::WeldNonSplitBasicAttributes(EVtxElementWeld WeldType)
```

[Разбор связанной реализации](symbols-0327.md#sym-326403)

<a id="sym-326474"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RebuildEdgeLinkLists

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 334 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::RebuildEdgeLinkLists(EdgePtrArray & CandidateEdgePtrArray)
```

[Разбор связанной реализации](symbols-0327.md#sym-326416)

Комментарий исходника

```
note, this shares a lot of code with GroupEdges - they should be unified..
```

<a id="sym-326475"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveEdgeIfInvalid

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 340 · prototype

```
int32 SkeletalSimplifier::FSimplifierMeshManager::RemoveEdgeIfInvalid(EdgePtrArray & CandidateEdges,IdxArray & RemovedEdgeIdxArray)
```

[Разбор связанной реализации](symbols-0327.md#sym-326423)

Комментарий исходника

```
On return CandidateEdges[i] = NULL for any removed edge and the
Edge Idx of all the removed edges are stored in the RemovedEdgeIdArray
```

<a id="sym-326476"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveEdge

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 344 · prototype

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::RemoveEdge(const SimpVertType * VertAPtr,const SimpVertType * VertBPtr)
```

[Разбор связанной реализации](symbols-0327.md#sym-326425)

Комментарий исходника

```
@return the idx of this edge it if is currently in the VertIdHashMap
IF the edge has already been deleted, or doesn't exist, return numeric_limits<uint32>::max()
```

<a id="sym-326477"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveEdge

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 347 · prototype

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::RemoveEdge(SimpEdgeType & Edge)
```

[Разбор связанной реализации](symbols-0327.md#sym-326426)

Комментарий исходника

```
@return the idx of the edge after removal to allow the caller to clean up any associated data structures (e.g. heap)
```

<a id="sym-326478"></a>

## SkeletalSimplifier::FSimplifierMeshManager::ReplaceVertInEdge

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 352 · prototype

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::ReplaceVertInEdge(const SimpVertType * VertAPtr,const SimpVertType * VertBPtr,SimpVertType * VertAprimePtr)
```

[Разбор связанной реализации](symbols-0327.md#sym-326427)

Комментарий исходника

```
Change the edge VertA-VertB to  VertAprime-VertB
@return the Idx of the edge that was changed.
```

<a id="sym-326479"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveIfDegenerate

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 357 · prototype

```
int32 SkeletalSimplifier::FSimplifierMeshManager::RemoveIfDegenerate(TriPtrArray & CandidateTrisPtrArray)
```

[Разбор связанной реализации](symbols-0327.md#sym-326428)

Комментарий исходника

```
@return the number of removed tris.
Flags tris as SIMP_REMOVED and removes them from the verts that referenced them
```

<a id="sym-326480"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveDegenerateTris

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 359 · prototype

```
int32 SkeletalSimplifier::FSimplifierMeshManager::RemoveDegenerateTris()
```

[Разбор связанной реализации](symbols-0327.md#sym-326429)

<a id="sym-326481"></a>

## SkeletalSimplifier::FSimplifierMeshManager::CollapseEdge

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 369 · prototype

```
bool SkeletalSimplifier::FSimplifierMeshManager::CollapseEdge(SimpEdgeType * EdgePtr,IdxArray & RemovedEdgeIdxArray)
```

[Разбор связанной реализации](symbols-0327.md#sym-326434)

Комментарий исходника

```
Collapse the edge by moving edge-v0 to edge->v1. and record the
idx of the edges that are deleted by this action.
Note, collapsing a single edge may result in additional edges being
removed.  A triangle that shares this edge will be reduced
to a single edge
e.g. collapse edge 0-1 in the triangle 0-1,  1-2, 2-0
will result in the single edge 1-2
@returns true if the edge collapsed, false if the edge wasn't a true edge.
```

<a id="sym-326482"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveTri

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 372 · function

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::RemoveTri(SimpTriType & Tri)
```

AST · строки 372–384

```
374 Вызывает Tri.EnableFlags(SIMP_REMOVED)
377 Цикл — for (int j = 0; j < 3; ++j)
379   Объявляет — SimpVertType* V = Tri.verts[j];
380   Вызывает V->adjTris.Remove(&Tri)
383 Возвращает GetTriIndex(&Tri)
```

<a id="sym-326483"></a>

## SkeletalSimplifier::FSimplifierMeshManager::ReplaceTriVertex

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 387 · function

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::ReplaceTriVertex(SimpTriType & Tri,SimpVertType & OldVert,SimpVertType & NewVert)
```

AST · строки 387–394

```
389 Вызывает Tri.ReplaceVertex(&OldVert, &NewVert)
390 Вызывает NewVert.adjTris.Add(&Tri)
391 Вызывает OldVert.adjTris.Remove(&Tri)
393 Возвращает GetTriIndex(&Tri)
```

<a id="sym-326484"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveIfDegenerate

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 397 · prototype

```
int32 SkeletalSimplifier::FSimplifierMeshManager::RemoveIfDegenerate(VertPtrArray & CandidateVertPtrArray)
```

[Разбор связанной реализации](symbols-0327.md#sym-326430)

Комментарий исходника

```
@return the number of removed verts
Flags the removed verts link elements as SIMP_REMOVED and removes verts from vert link lists.
```

<a id="sym-326485"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveDegenerateVerts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 399 · prototype

```
int32 SkeletalSimplifier::FSimplifierMeshManager::RemoveDegenerateVerts()
```

[Разбор связанной реализации](symbols-0327.md#sym-326431)

<a id="sym-326486"></a>

## SkeletalSimplifier::FSimplifierMeshManager::RemoveIfDegenerate

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 404 · prototype

```
int32 SkeletalSimplifier::FSimplifierMeshManager::RemoveIfDegenerate(EdgePtrArray & CandidateEdges,IdxArray & RemovedEdgeIdxArray)
```

[Разбор связанной реализации](symbols-0327.md#sym-326432)

Комментарий исходника

```
On return CandidateEdges[i] = NULL for any removed edge and the
Edge Idx of all the removed edges are stored in the RemovedEdgeIdArray
```

<a id="sym-326487"></a>

## SkeletalSimplifier::FSimplifierMeshManager::IsLockedGroup

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 408 · function

```
bool SkeletalSimplifier::FSimplifierMeshManager::IsLockedGroup(const EdgePtrArray & EdgeGroup) const
```

AST · строки 408–423

```
410 Объявляет — bool locked = false;
411 Объявляет — int32 NumEdgesInGroup = EdgeGroup.Num();
412 Цикл — for (int32 i = 0; i < NumEdgesInGroup; ++i)
414   Объявляет — const SimpEdgeType* edge = EdgeGroup[i];
416   Если (edge->v0->TestFlags(SIMP_LOCKED) && edge->v1->TestFlags(SIMP_LOCKED))
418     Записывает в locked значение true
419     Выходит из ближайшего цикла или switch — break;
422 Возвращает locked
```

<a id="sym-326488"></a>

## SkeletalSimplifier::FSimplifierMeshManager::HasLockedVerts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 426 · function

```
bool SkeletalSimplifier::FSimplifierMeshManager::HasLockedVerts(const SimpEdgeType * Edge) const
```

AST · строки 426–429

```
428 Возвращает (Edge->v0->TestFlags(SIMP_LOCKED) || Edge->v1->TestFlags(SIMP_LOCKED))
```

<a id="sym-326489"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FindEdge

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 434 · function

```
SimpEdgeType * SkeletalSimplifier::FSimplifierMeshManager::FindEdge(const SimpVertType * u,const SimpVertType * v)
```

AST · строки 434–440

```
436 Объявляет — uint32 idx = GetEdgeHashPair(u, v).Key;
438 Возвращает (idx < UINT32_MAX ) ? &EdgeArray[idx] : NULL
```

<a id="sym-326490"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GroupVerts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 471 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::GroupVerts(TArray<SimpVertType> & Verts)
```

[Разбор связанной реализации](symbols-0327.md#sym-326397)

<a id="sym-326491"></a>

## SkeletalSimplifier::FSimplifierMeshManager::SetAttributeIDS

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 472 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::SetAttributeIDS(TArray<SimpVertType> & Verts)
```

[Разбор связанной реализации](symbols-0327.md#sym-326398)

<a id="sym-326492"></a>

## SkeletalSimplifier::FSimplifierMeshManager::MakeEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 473 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::MakeEdges(const TArray<SimpVertType> & Verts,const int32 NumTris,TArray<SimpEdgeType> & Edges)
```

[Разбор связанной реализации](symbols-0327.md#sym-326399)

<a id="sym-326493"></a>

## SkeletalSimplifier::FSimplifierMeshManager::AppendConnectedEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 474 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::AppendConnectedEdges(const SimpVertType * Vert,TArray<SimpEdgeType> & Edges)
```

[Разбор связанной реализации](symbols-0327.md#sym-326400)

<a id="sym-326494"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GroupEdges

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 475 · prototype

```
void SkeletalSimplifier::FSimplifierMeshManager::GroupEdges(TArray<SimpEdgeType> & Edges)
```

[Разбор связанной реализации](symbols-0327.md#sym-326401)

<a id="sym-326495"></a>

## SkeletalSimplifier::FSimplifierMeshManager::HashEdge

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 480 · function

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::HashEdge(const SimpVertType * u,const SimpVertType * v) const
```

AST · строки 480–486

```
482 Объявляет — uint32 ui = GetVertIndex(u);
483 Объявляет — uint32 vi = GetVertIndex(v);
485 Возвращает Murmur32({ FMath::Min(ui, vi), FMath::Max(ui, vi) })
```

<a id="sym-326496"></a>

## SkeletalSimplifier::FSimplifierMeshManager::HashEdgePosition

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 488 · function

```
uint32 SkeletalSimplifier::FSimplifierMeshManager::HashEdgePosition(const SimpEdgeType & Edge)
```

AST · строки 488–491

```
490 Возвращает HashPoint((FVector)Edge.v0->GetPos()) ^ HashPoint((FVector)Edge.v1->GetPos())
```

<a id="sym-326497"></a>

## SkeletalSimplifier::FSimplifierMeshManager::GetEdgeHashPair

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 493 · function

```
TPair<uint32,uint32> SkeletalSimplifier::FSimplifierMeshManager::GetEdgeHashPair(const SimpVertType * u,const SimpVertType * v) const
```

AST · строки 493–509

```
495 Объявляет — uint32 hashValue = HashEdge(u, v);
497 Объявляет — TPair<uint32, uint32> Result(UINT32_MAX, hashValue);
498 Цикл — for (uint32 i = EdgeVertIdHashMap.First(hashValue); EdgeVertIdHashMap.IsValid(i); i = EdgeVertIdHashMap.Next(i))
500   Если ((EdgeArray[i].v0 == u && EdgeArray[i].v1 == v) || (EdgeArray[i].v0 == v && EdgeArray[i].v1 == u))
503     Записывает в Result.Key значение i
504     Выходит из ближайшего цикла или switch — break;
508 Возвращает Result
```

<a id="sym-326498"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FVertAndID::FVertAndID

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 517 · function

```
SkeletalSimplifier::FSimplifierMeshManager::FVertAndID::FVertAndID()
```

AST · строки 517–517

```
517 Пустое тело функции.
```

<a id="sym-326499"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FVertAndID::FVertAndID

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 518 · function

```
SkeletalSimplifier::FSimplifierMeshManager::FVertAndID::FVertAndID(SimpVertType * SV,int32 InID)
```

AST · строки 518–522

```
520 Записывает в ID значение InID
521 Записывает в SrcVert значение SV
```

<a id="sym-326500"></a>

## SkeletalSimplifier::FSimplifierMeshManager::FNonManifoldEdgeCounter::operator ()

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierMeshManager.h, строка 532 · function

```
void SkeletalSimplifier::FSimplifierMeshManager::FNonManifoldEdgeCounter::operator ()(SimpVertType * v0,SimpVertType * v1,int32 AdjFaceCount)
```

AST · строки 532–546

```
534 Операция — EdgeCount++
535 Если (AdjFaceCount > 2)
537   Операция — NumNonManifoldEdges++
539   Если (bLockNonManifoldEdges)
542     Вызывает v0->EnableFlagsGroup(SIMP_LOCKED)
543     Вызывает v1->EnableFlagsGroup(SIMP_LOCKED)
```

<a id="sym-326501"></a>

## SkeletalSimplifier::TQuadricCache::TQuadricCache

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 20 · function

```
SkeletalSimplifier::TQuadricCache::TQuadricCache()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-326502"></a>

## SkeletalSimplifier::TQuadricCache::RegisterMesh

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 28 · function

```
void SkeletalSimplifier::TQuadricCache::RegisterMesh(const FSimplifierMeshManager & Mesh)
```

Передаёт управление RegisterCache с аргументами Mesh.VertArray, Mesh.TriArray. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает RegisterCache(Mesh.VertArray, Mesh.TriArray)
```

<a id="sym-326503"></a>

## SkeletalSimplifier::TQuadricCache::GetWedgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 44 · prototype

```
WedgeQuadricType SkeletalSimplifier::TQuadricCache::GetWedgeQuadric(SimpVertType * v,const TriQuadricFatoryType & TriQuadricFactory)
```

[Разбор связанной реализации](symbols-0327.md#sym-326518)

Комментарий исходника

```
Get the Quadric.
If the quadric for the requested SimplifierVert is out of date (dirty) then use
the supplied TriQuadricFactor functor to compute a new quadric (and add it to the cache)

QuadricType  TriQuadricFactor(SimpTriType& Tri);

@param v                  The vert
@param TriQuadricFactor   Method to compute new quadric from a triangle
```

<a id="sym-326504"></a>

## SkeletalSimplifier::TQuadricCache::GetEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 58 · prototype

```
EdgeQuadricType SkeletalSimplifier::TQuadricCache::GetEdgeQuadric(SimpVertType * v,const EdgeQuadricFatoryType & EdgeQuadricFatory)
```

Комментарий исходника

```
Get the Edge Quadric.
If the edge quadric for the requested SimplifierVert is out of date (dirty) then use
the supplied EdgeQuadricFatory functor to compute a new quadric (and add it to the cache)

FQuadric  EdgeQuadricFatory(v->GetPos(), vert->GetPos(), face->GetNormal());

@param v                  The vert
@param EdgeQuadricFatory   Method to compute new quadric from a triangle
```

<a id="sym-326505"></a>

## SkeletalSimplifier::TQuadricCache::DirtyVertQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 64 · prototype

```
void SkeletalSimplifier::TQuadricCache::DirtyVertQuadric(const SimpVertType * v)
```

[Разбор связанной реализации](symbols-0327.md#sym-326521)

Комментарий исходника

```
Mark the associated vertex quadric as dirty in the cache.
```

<a id="sym-326506"></a>

## SkeletalSimplifier::TQuadricCache::DirtyVertQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 65 · prototype

```
void SkeletalSimplifier::TQuadricCache::DirtyVertQuadric(const uint32 VertIdx)
```

[Разбор связанной реализации](symbols-0327.md#sym-326520)

<a id="sym-326507"></a>

## SkeletalSimplifier::TQuadricCache::DirtyTriQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 70 · prototype

```
void SkeletalSimplifier::TQuadricCache::DirtyTriQuadric(const SimpTriType * tri)
```

[Разбор связанной реализации](symbols-0327.md#sym-326523)

Комментарий исходника

```
Mark the associated triangle quadric as dirty in the cache.
```

<a id="sym-326508"></a>

## SkeletalSimplifier::TQuadricCache::DirtyTriQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 71 · prototype

```
void SkeletalSimplifier::TQuadricCache::DirtyTriQuadric(const uint32 TridIdx)
```

[Разбор связанной реализации](symbols-0327.md#sym-326522)

<a id="sym-326509"></a>

## SkeletalSimplifier::TQuadricCache::DirtyEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 76 · prototype

```
void SkeletalSimplifier::TQuadricCache::DirtyEdgeQuadric(const SimpVertType * v)
```

[Разбор связанной реализации](symbols-0327.md#sym-326525)

Комментарий исходника

```
Mark the associated edge quadric as dirty in the cache.
```

<a id="sym-326510"></a>

## SkeletalSimplifier::TQuadricCache::DirtyEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 77 · prototype

```
void SkeletalSimplifier::TQuadricCache::DirtyEdgeQuadric(const uint32 VertIdx)
```

[Разбор связанной реализации](symbols-0327.md#sym-326524)

<a id="sym-326511"></a>

## SkeletalSimplifier::TQuadricCache::GetVertIndex

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 81 · prototype

```
uint32 SkeletalSimplifier::TQuadricCache::GetVertIndex(const SimpVertType * vert) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326526)

<a id="sym-326512"></a>

## SkeletalSimplifier::TQuadricCache::GetTriIndex

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 83 · prototype

```
uint32 SkeletalSimplifier::TQuadricCache::GetTriIndex(const SimpTriType * tri) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326527)

<a id="sym-326513"></a>

## SkeletalSimplifier::TQuadricCache::RegisterCache

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 93 · prototype

```
void SkeletalSimplifier::TQuadricCache::RegisterCache(const TArray<SimpVertType> & VertArray,const TArray<SimpTriType> & TriArray)
```

[Разбор связанной реализации](symbols-0327.md#sym-326517)

Комментарий исходника

```
Associate the cache with the simplifier vert and triangle arrays.
This must be done before the cache can be used.

@param VertArray   Array of verts in the source mesh
@param TriArray    Array of Tris in the source mesh
```

<a id="sym-326514"></a>

## SkeletalSimplifier::TQuadricCache::AllocateCacheArrays

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 102 · prototype

```
void SkeletalSimplifier::TQuadricCache::AllocateCacheArrays(const int32 NumVerts,const int32 NumTris)
```

[Разбор связанной реализации](symbols-0327.md#sym-326516)

Комментарий исходника

```
Allocate the member arrays with the size required
This must be done before the cache can be used.

@param NumVerts    Number of Verts in the source mesh
@param NumTris     Number of tris in the source mesh
```

<a id="sym-326515"></a>

## SkeletalSimplifier::TQuadricCache::TQuadricCache

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 107 · prototype

```
SkeletalSimplifier::TQuadricCache::TQuadricCache(const TQuadricCache & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-326516"></a>

## SkeletalSimplifier::TQuadricCache::AllocateCacheArrays

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 133 · function

```
void SkeletalSimplifier::TQuadricCache::AllocateCacheArrays(const int32 NumSVerts,const int32 NumSTris)
```

AST · строки 133–143

```
135 Вызывает VertQuadricsValid.Init(false, NumSVerts)
136 Вызывает VertQuadrics.SetNum(NumSVerts)
138 Вызывает TriQuadricsValid.Init(false, NumSTris)
139 Вызывает TriQuadrics.SetNum(NumSTris)
141 Вызывает EdgeQuadricsValid.Init(false, NumSVerts)
142 Вызывает EdgeQuadrics.SetNum(NumSVerts)
```

<a id="sym-326517"></a>

## SkeletalSimplifier::TQuadricCache::RegisterCache

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 148 · function

```
void SkeletalSimplifier::TQuadricCache::RegisterCache(const TArray<SimpVertType> & VertArray,const TArray<SimpTriType> & TriArray)
```

AST · строки 148–157

```
150 Объявляет — const int32 NumVerts = VertArray.Num();
151 Объявляет — const int32 NumTris = TriArray.Num();
153 Записывает в sVerts значение VertArray.GetData()
154 Записывает в sTris значение TriArray.GetData()
156 Вызывает AllocateCacheArrays(NumVerts, NumTris)
```

<a id="sym-326518"></a>

## SkeletalSimplifier::TQuadricCache::GetWedgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 164 · function

```
WedgeQuadricType SkeletalSimplifier::TQuadricCache::GetWedgeQuadric(SimpVertType * v,const TriQuadricFatoryType & TriQuadricFactory)
```

AST · строки 164–204

```
167 Вызывает checkSlow(sVerts != NULL)
168 Вызывает checkSlow(sTris != NULL)
170 Объявляет — uint32 VertIndex = GetVertIndex(v);
171 Если (VertQuadricsValid[VertIndex])
173   Возвращает VertQuadrics[VertIndex]
176 Объявляет — static int32 NumBasicAttrs = WedgeQuadricType::SimpVertexType::NumBaseAttributes();
177 Объявляет — WedgeQuadricType vertQuadric;
182 Цикл — for (auto i = v->adjTris.Begin(); i != v->adjTris.End(); ++i)
184   Объявляет — SimpTriType* tri = *i;
185   Объявляет — uint32 TriIndex = GetTriIndex(tri);
186   Если (TriQuadricsValid[TriIndex])
188     Обновляет vertQuadric операцией += с TriQuadrics[TriIndex]
190   Иначе
192     Объявляет — WedgeQuadricType triQuadric = TriQuadricFactory(*tri);
193     Обновляет vertQuadric операцией += с triQuadric
195     Записывает в TriQuadricsValid[TriIndex] значение true
196     Записывает в TriQuadrics[TriIndex] значение triQuadric
200 Записывает в VertQuadricsValid[VertIndex] значение true
201 Записывает в VertQuadrics[VertIndex] значение vertQuadric
203 Возвращает vertQuadric
```

<a id="sym-326519"></a>

## SkeletalSimplifier::TQuadricCache::GetEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 210 · function

```
Quadrics::FEdgeQuadric SkeletalSimplifier::TQuadricCache::GetEdgeQuadric(SimpVertType * v,const EdgeQuadricFatoryType & EdgeQuadricFatory)
```

AST · строки 210–266

```
213 Вызывает checkSlow(sVerts != NULL)
214 Вызывает checkSlow(sTris != NULL)
216 Объявляет — uint32 VertIndex = GetVertIndex(v);
217 Если (EdgeQuadricsValid[VertIndex])
219   Возвращает EdgeQuadrics[VertIndex]
222 Объявляет — Quadrics::FEdgeQuadric edgeQuadric;
224 Вызывает edgeQuadric.Zero()
226 Объявляет — TArray< SimpVertType*, TInlineAllocator<64> > adjVerts;
227 Вызывает v->FindAdjacentVerts(adjVerts)
231 Вызывает v->EnableAdjTriFlags(SIMP_MARK1)
237 Перебор — for (SimpVertType* vert : adjVerts)
239   Объявляет — SimpTriType* face = NULL;
240   Объявляет — int faceCount = 0;
241   Цикл — for (auto j = vert->adjTris.Begin(); j != vert->adjTris.End(); ++j)
243     Объявляет — SimpTriType* tri = *j;
244     Если (tri->TestFlags(SIMP_MARK1))
246       Записывает в face значение tri
247       Операция — faceCount++
251   Если (faceCount == 1)
254     Обновляет edgeQuadric операцией += с EdgeQuadricFatory((FVector)v->GetPos(), (FVector)vert->GetPos(), (FVector)face->GetNormal())
259 Вызывает v->DisableAdjTriFlags(SIMP_MARK1)
262 Записывает в EdgeQuadricsValid[VertIndex] значение true
263 Записывает в EdgeQuadrics[VertIndex] значение edgeQuadric
265 Возвращает edgeQuadric
```

<a id="sym-326520"></a>

## SkeletalSimplifier::TQuadricCache::DirtyVertQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 269 · function

```
void SkeletalSimplifier::TQuadricCache::DirtyVertQuadric(const uint32 VertIdx)
```

AST · строки 269–272

```
271 Записывает в VertQuadricsValid[VertIdx] значение false
```

<a id="sym-326521"></a>

## SkeletalSimplifier::TQuadricCache::DirtyVertQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 275 · function

```
void SkeletalSimplifier::TQuadricCache::DirtyVertQuadric(const SimpVertType * v)
```

AST · строки 275–278

```
277 Вызывает DirtyVertQuadric(GetVertIndex(v))
```

<a id="sym-326522"></a>

## SkeletalSimplifier::TQuadricCache::DirtyTriQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 281 · function

```
void SkeletalSimplifier::TQuadricCache::DirtyTriQuadric(const uint32 TriIdx)
```

AST · строки 281–284

```
283 Записывает в TriQuadricsValid[TriIdx] значение false
```

<a id="sym-326523"></a>

## SkeletalSimplifier::TQuadricCache::DirtyTriQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 287 · function

```
void SkeletalSimplifier::TQuadricCache::DirtyTriQuadric(const SimpTriType * tri)
```

AST · строки 287–290

```
289 Вызывает DirtyTriQuadric(GetTriIndex(tri))
```

<a id="sym-326524"></a>

## SkeletalSimplifier::TQuadricCache::DirtyEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 293 · function

```
void SkeletalSimplifier::TQuadricCache::DirtyEdgeQuadric(const uint32 VertIdx)
```

AST · строки 293–296

```
295 Записывает в EdgeQuadricsValid[VertIdx] значение false
```

<a id="sym-326525"></a>

## SkeletalSimplifier::TQuadricCache::DirtyEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 299 · function

```
void SkeletalSimplifier::TQuadricCache::DirtyEdgeQuadric(const SimpVertType * v)
```

AST · строки 299–302

```
301 Вызывает DirtyEdgeQuadric(GetVertIndex(v))
```

<a id="sym-326526"></a>

## SkeletalSimplifier::TQuadricCache::GetVertIndex

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 305 · function

```
uint32 SkeletalSimplifier::TQuadricCache::GetVertIndex(const SimpVertType * vert) const
```

AST · строки 305–309

```
307 Объявляет — ptrdiff_t Index = vert - &sVerts[0];
308 Возвращает (uint32)Index
```

<a id="sym-326527"></a>

## SkeletalSimplifier::TQuadricCache::GetTriIndex

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadricCache.h, строка 312 · function

```
uint32 SkeletalSimplifier::TQuadricCache::GetTriIndex(const SimpTriType * tri) const
```

AST · строки 312–316

```
314 Объявляет — ptrdiff_t Index = tri - &sTris[0];
315 Возвращает (uint32)Index
```

<a id="sym-326528"></a>

## SkeletalSimplifier::Quadrics::FEdgeQuadric::FEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 23 · function

```
SkeletalSimplifier::Quadrics::FEdgeQuadric::FEdgeQuadric()
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-326529"></a>

## SkeletalSimplifier::Quadrics::FEdgeQuadric::FEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 26 · prototype

```
SkeletalSimplifier::Quadrics::FEdgeQuadric::FEdgeQuadric(const Vec3d & Vert0Pos,const Vec3d & Vert1Pos,const Vec3d & FaceNormal,const double EdgeWeight)
```

[Разбор связанной реализации](symbols-0327.md#sym-326565)

<a id="sym-326530"></a>

## SkeletalSimplifier::Quadrics::FEdgeQuadric::FEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 28 · prototype

```
SkeletalSimplifier::Quadrics::FEdgeQuadric::FEdgeQuadric(const FEdgeQuadric &)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-326531"></a>

## SkeletalSimplifier::Quadrics::FEdgeQuadric::operator =

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 29 · prototype

```
FEdgeQuadric & SkeletalSimplifier::Quadrics::FEdgeQuadric::operator =(const FEdgeQuadric &)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-326532"></a>

## SkeletalSimplifier::Quadrics::FEdgeQuadric::Evaluate

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 31 · prototype

```
double SkeletalSimplifier::Quadrics::FEdgeQuadric::Evaluate(const Vec3d & Pos) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326566)

<a id="sym-326533"></a>

## SkeletalSimplifier::Quadrics::FEdgeQuadric::operator +=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 34 · prototype

```
FEdgeQuadric & SkeletalSimplifier::Quadrics::FEdgeQuadric::operator +=(const FEdgeQuadric & Other)
```

[Разбор связанной реализации](symbols-0327.md#sym-326567)

<a id="sym-326534"></a>

## SkeletalSimplifier::Quadrics::FEdgeQuadric::Zero

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 36 · function

```
void SkeletalSimplifier::Quadrics::FEdgeQuadric::Zero()
```

AST · строки 36–42

```
38 Вызывает CMatrix.Zero()
39 Вызывает D0Vector.Zero()
41 Записывает в CScalar значение 0.
```

<a id="sym-326535"></a>

## SkeletalSimplifier::Quadrics::TQuadricBase::TQuadricBase

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 85 · function

```
SkeletalSimplifier::Quadrics::TQuadricBase::TQuadricBase()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-326536"></a>

## SkeletalSimplifier::Quadrics::TQuadricBase::TQuadricBase

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 88 · function

```
SkeletalSimplifier::Quadrics::TQuadricBase::TQuadricBase(const TQuadricBase & Other)
```

AST · строки 88–100

```
88 Инициализирует — : CMatrix(Other.CMatrix), B1Matrix(Other.B1Matrix), B2Matrix(Other.B2Matrix), Gamma(Other.Gamma), D0Vector(Other.D0Vector), D1Vector(Other.D1Vector), D2Vector(Other.D2Vector), CScalar(Other.CScalar), VolDistConstraint(Other.VolDistConstraint), VolGradConstraint(Other.VolGradConstraint), UVBBox(Other.UVBBox)
100 Пустое тело функции.
```

<a id="sym-326537"></a>

## SkeletalSimplifier::Quadrics::TQuadricBase::operator +=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 103 · prototype

```
TQuadricBase & SkeletalSimplifier::Quadrics::TQuadricBase::operator +=(const TQuadricBase & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-326538"></a>

## SkeletalSimplifier::Quadrics::TQuadricBase::operator =

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 105 · prototype

```
TQuadricBase & SkeletalSimplifier::Quadrics::TQuadricBase::operator =(const TQuadricBase & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-326539"></a>

## SkeletalSimplifier::Quadrics::TQuadricBase::EvaluateQaudric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 112 · prototype

```
double SkeletalSimplifier::Quadrics::TQuadricBase::EvaluateQaudric(const D0VectorType & Pos,const D1VectorType & S1,const D2VectorType & S2) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326562)

Комментарий исходника

```
The state vector is broken into three parts:  State = {Pos, S1, S2}

This returns double = < State, Quadic_Matrix * State> + 2 <State, Quadric_Vector> + Quadric_Scalar
```

<a id="sym-326540"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::TFaceQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 193 · prototype

```
SkeletalSimplifier::Quadrics::TFaceQuadric::TFaceQuadric(const SimpVertexType & TriVert0,const SimpVertexType & TriVert1,const SimpVertexType & TriVert2,const D1VectorType & BasicWeights,const SparseWeightContainerType & AdditionalWeights,const bool bUseLegacyAttrGrad)
```

[Разбор связанной реализации](symbols-0327.md#sym-326568)

Комментарий исходника

```
@param TriVert0  - The three verts that define the triangle face.
@param TriVert1  -
@param TriVert2  -
                   NB: These have to be some form of TSkeletalSimpVerts

@param BasicWeights       - The weights to be applied to the BasicAttributes
@param AdditionalWeights  - The weights to be applied to the AdditionalAttributes
```

<a id="sym-326541"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::TFaceQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 201 · prototype

```
SkeletalSimplifier::Quadrics::TFaceQuadric::TFaceQuadric()
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-326542"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::TFaceQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 202 · prototype

```
SkeletalSimplifier::Quadrics::TFaceQuadric::TFaceQuadric(const TFaceQuadric & Other)
```

Явное объявление · строки 202–202

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-326543"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::operator =

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 203 · prototype

```
TFaceQuadric & SkeletalSimplifier::Quadrics::TFaceQuadric::operator =(const TFaceQuadric & Other)
```

Явное объявление · строки 203–203

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-326544"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::Evaluate

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 209 · prototype

```
double SkeletalSimplifier::Quadrics::TFaceQuadric::Evaluate(const SimpVertexType & Vert,const D1VectorType & BasicWeights,const SparseWeightContainerType & AdditionalWeights) const
```

Комментарий исходника

```
Returns the quadric evaluation at this point  (vTr . A . v  + 2 bTr. v + c)  where A = quadric matrix, b = DVector, c = CScalar
                                          with bra-ket  <v|A v>  + 2 <b | v> + c
```

<a id="sym-326545"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::CalcAttributes

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 218 · prototype

```
void SkeletalSimplifier::Quadrics::TFaceQuadric::CalcAttributes(SimpVertexType & Vert,const D1VectorType & BasicWeights,const SparseWeightArrayType_ & AdditionalWeights) const
```

Комментарий исходника

```
@param Vert - Update Vert.BasicAttributes and Vert.AdditionalAttributes to the values interpolated at Vert.Position.
              NB: assumes Vert.Position is already defined

@param BasicWeights       - The weights to be applied to the BasicAttributes
@param AdditionalWeights  - The weights to be applied to the AdditionalAttributes
```

<a id="sym-326546"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::operator +=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 220 · function

```
TFaceQuadric & SkeletalSimplifier::Quadrics::TFaceQuadric::operator +=(const TFaceQuadric & Other)
```

Границы Ctags · строки 220–224

```
222 Вызывает MyBase::operator+=(Other)
223 Возвращает *this
```

<a id="sym-326547"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::TotalArea

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 226 · function

```
double SkeletalSimplifier::Quadrics::TFaceQuadric::TotalArea() const
```

AST · строки 226–226

```
226 Возвращает Gamma
```

<a id="sym-326548"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::EncodeAttrGradient

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 249 · prototype

```
bool SkeletalSimplifier::Quadrics::TFaceQuadric::EncodeAttrGradient(const InverseGradientProjection & GradientTool,const VectorType & Vert0Attrs,const VectorType & Vert1Attrs,const VectorType & Vert2Attrs,const WeightsArrayType & Weights,MatrixType & GradientMatrix,VectorType & DistanceVector)
```

[Разбор связанной реализации](symbols-0327.md#sym-326569)

Комментарий исходника

```
-- Private: Used in the constructor --

Computes the Gradient coefficient for each attribute index and stores them in the ResultMatrix.  The resulting "distances" are stored in the result vector

@param GradientTool  - Tool used to solve for the interpolating gradient and distances    (position0^t , 1)  ( g_i[0] )  = (vert0Attr[i])
                                                                                          (position1^t , 1)  ( g_i[1] )    (vert1Attr[i])
                                                                                          (position2^t,  1)  ( g_i[2] )    (vert2Attr[i])
                                                                                          (faceNormal^t, 0)  (  d_i )      (     0      )
@param Vert0Attrs - Attribute containers for each vertex in the triangle
@param Vert1Attrs
@param Vert2Attrs

@param Weights    - Weights to scale the attributes with.

@param GradientMatrix  - Matrix with columns that are the "-gradient"  (-g_i) of attributes
@param DistanceVector  - The "-distances"  (-d_i) for each attribute.

@return 'false' if the gradient encoding failed and the Gradient Matrix is empty.  In either event, the Distance Vector holds useful stuff.
```

<a id="sym-326549"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::WeightByArea

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 262 · prototype

```
void SkeletalSimplifier::Quadrics::TFaceQuadric::WeightByArea(double Area)
```

[Разбор связанной реализации](symbols-0327.md#sym-326570)

Комментарий исходника

```
-- Private: Used in the constructor --

Weight the quadric values by an area.
```

<a id="sym-326550"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::ComputeAttrs

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 272 · prototype

```
void SkeletalSimplifier::Quadrics::TFaceQuadric::ComputeAttrs(const double Area,const B1MatrixType & GradientMatrix,const D1VectorType & DistVector,const Vec3d & Pos,const D1VectorType & Weights,DenseAttrAccessor & Attrs)
```

[Разбор связанной реализации](symbols-0327.md#sym-326571)

<a id="sym-326551"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::ComputeAttrs

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 273 · prototype

```
void SkeletalSimplifier::Quadrics::TFaceQuadric::ComputeAttrs(const double Area,const SparseBMatrix & GradientMatrix,const SparseVecD & DistVector,const Vec3d & Pos,const SparseWeightContainerType & Weights,SparseVecD & Attrs)
```

[Разбор связанной реализации](symbols-0327.md#sym-326572)

<a id="sym-326552"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::SumOuterProducts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 275 · prototype

```
void SkeletalSimplifier::Quadrics::TFaceQuadric::SumOuterProducts(const B1MatrixType & GradientArray,const D1VectorType & DistArray,SymmetricMatrix & OuterProductSum,Vec3d & DistGradientSum)
```

[Разбор связанной реализации](symbols-0327.md#sym-326575)

<a id="sym-326553"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::SumOuterProducts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 276 · prototype

```
void SkeletalSimplifier::Quadrics::TFaceQuadric::SumOuterProducts(const SparseBMatrix & GradientArray,const SparseVecD & DistArray,SymmetricMatrix & OuterProductSum,Vec3d & DistGradientSum)
```

[Разбор связанной реализации](symbols-0327.md#sym-326576)

<a id="sym-326554"></a>

## SkeletalSimplifier::Quadrics::TQuadricOptimizer::TQuadricOptimizer

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 306 · function

```
SkeletalSimplifier::Quadrics::TQuadricOptimizer::TQuadricOptimizer()
```

AST · строки 306–308

```
306 Инициализирует — : MyBase()
308 Пустое тело функции.
```

<a id="sym-326555"></a>

## SkeletalSimplifier::Quadrics::TQuadricOptimizer::AddFaceQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 310 · function

```
void SkeletalSimplifier::Quadrics::TQuadricOptimizer::AddFaceQuadric(const FFaceQuadric & FaceQuadric)
```

AST · строки 310–313

```
312 Вызывает MyBase::operator+=(FaceQuadric)
```

<a id="sym-326556"></a>

## SkeletalSimplifier::Quadrics::TQuadricOptimizer::AddEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 315 · function

```
void SkeletalSimplifier::Quadrics::TQuadricOptimizer::AddEdgeQuadric(const FEdgeQuadric & EdgeQuadric)
```

AST · строки 315–321

```
318 Обновляет CMatrix операцией += с EdgeQuadric.CMatrix
319 Обновляет D0Vector операцией += с EdgeQuadric.D0Vector
320 Обновляет CScalar операцией += с EdgeQuadric.CScalar
```

<a id="sym-326557"></a>

## SkeletalSimplifier::Quadrics::TQuadricOptimizer::Optimize

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 330 · prototype

```
bool SkeletalSimplifier::Quadrics::TQuadricOptimizer::Optimize(Vec3d & OptimalPosition,const bool bPreserveVolume,const double VolumeImportance) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326577)

Комментарий исходника

```
@param OptimalPosition  - Result of optimizing the quadric

@param bPreserveVolume  - Controls the use of the volume conservation fixup.
@param VolumeImportance - Artificial scalar between 0, 1 that scales the amount of conservation fixup actually used.
the value 0 corresponds to no fixup, and 1 to full fixup
```

<a id="sym-326558"></a>

## SkeletalSimplifier::Quadrics::InitializeBMatrix

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 341 · function

```
void SkeletalSimplifier::Quadrics::InitializeBMatrix(const TArray<int32> & IterMask,SparseBMatrix & Matrix)
```

AST · строки 341–350

```
343 Вызывает Matrix.Reset()
344 Цикл — for (int i = 0, iMax = IterMask.Num(); i < iMax; ++i)
346   Если (IterMask[i] == 0)
346     Переходит к следующей итерации — continue;
348   Вызывает Matrix.SetColumn(i, Vec3d(0., 0., 0.))
```

<a id="sym-326559"></a>

## SkeletalSimplifier::Quadrics::InitializeBMatrix

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 353 · function

```
void SkeletalSimplifier::Quadrics::InitializeBMatrix(const DenseIterMask<SIZE> & IterMask,TDenseBMatrix<SIZE> & Matrix)
```

Передаёт управление Matrix.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 353–357

```
356 Вызывает Matrix.Reset()
```

<a id="sym-326560"></a>

## SkeletalSimplifier::Quadrics::InitializeBVector

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 360 · function

```
void SkeletalSimplifier::Quadrics::InitializeBVector(const TArray<int32> & IterMask,SparseVecD & Vec)
```

AST · строки 360–370

```
362 Вызывает Vec.Reset()
363 Цикл — for (int i = 0, iMax = IterMask.Num(); i < iMax; ++i)
365   Если (IterMask[i] == 0)
365     Переходит к следующей итерации — continue;
367   Вызывает Vec.SetElement(i, 0.)
```

<a id="sym-326561"></a>

## SkeletalSimplifier::Quadrics::InitializeBVector

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 373 · function

```
void SkeletalSimplifier::Quadrics::InitializeBVector(const DenseIterMask<SIZE> & IterMask,TDenseVecD<SIZE> & Vec)
```

Передаёт управление Vec.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 373–377

```
376 Вызывает Vec.Reset()
```

<a id="sym-326562"></a>

## SkeletalSimplifier::Quadrics::TQuadricBase::EvaluateQaudric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 384 · function

```
double SkeletalSimplifier::Quadrics::TQuadricBase::EvaluateQaudric(const D0VectorType & Pos,const D1VectorType & S1,const D2VectorType & S2) const
```

AST · строки 384–415

```
390 Объявляет — double SQmS = 0.;
392 Объявляет — double Pt1 = Pos.DotProduct(CMatrix * Pos);
393 Объявляет — double Pt2 = 2. * Pos.DotProduct(B1Matrix * S1 + B2Matrix * S2);
394 Объявляет — double Pt3 = Gamma * ( S1.L2NormSqr() + S2.L2NormSqr() );
396 Записывает в SQmS значение Pt1 + Pt2 + Pt3
403 Объявляет — double CrossTerm = 0.;
405 Объявляет — double Pt1 = Pos.DotProduct(D0Vector);
406 Объявляет — double Pt2 = S1.DotProduct(D1Vector);
407 Объявляет — double Pt3 = S2.DotProduct(D2Vector);
409 Записывает в CrossTerm значение 2. * (Pt1 + Pt2 + Pt3)
414 Возвращает SQmS + CrossTerm + CScalar
```

<a id="sym-326563"></a>

## SkeletalSimplifier::Quadrics::TQuadricBase::operator +=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 418 · function

```
TQuadricBase<BasicType,AddType> & SkeletalSimplifier::Quadrics::TQuadricBase::operator +=(const TQuadricBase<BasicType,AddType> & Other)
```

Границы Ctags · строки 418–439

```
420 Обновляет CMatrix операцией += с Other.CMatrix
422 Обновляет B1Matrix операцией += с Other.B1Matrix
423 Обновляет B2Matrix операцией += с Other.B2Matrix
425 Обновляет D0Vector операцией += с Other.D0Vector
426 Обновляет D1Vector операцией += с Other.D1Vector
427 Обновляет D2Vector операцией += с Other.D2Vector
429 Обновляет CScalar операцией += с Other.CScalar
431 Обновляет Gamma операцией += с Other.Gamma
433 Обновляет VolGradConstraint операцией += с Other.VolGradConstraint
434 Обновляет VolDistConstraint операцией += с Other.VolDistConstraint
436 Обновляет UVBBox операцией += с Other.UVBBox
438 Возвращает *this
```

<a id="sym-326564"></a>

## SkeletalSimplifier::Quadrics::TQuadricBase::operator =

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 442 · function

```
TQuadricBase<BasicType,AddType> & SkeletalSimplifier::Quadrics::TQuadricBase::operator =(const TQuadricBase<BasicType,AddType> & Other)
```

Границы Ctags · строки 442–463

```
444 Записывает в CMatrix значение Other.CMatrix
446 Записывает в B1Matrix значение Other.B1Matrix
447 Записывает в B2Matrix значение Other.B2Matrix
449 Записывает в D0Vector значение Other.D0Vector
450 Записывает в D1Vector значение Other.D1Vector
451 Записывает в D2Vector значение Other.D2Vector
453 Записывает в CScalar значение Other.CScalar
455 Записывает в Gamma значение Other.Gamma
457 Записывает в VolGradConstraint значение Other.VolGradConstraint
458 Записывает в VolDistConstraint значение Other.VolDistConstraint
460 Записывает в UVBBox значение Other.UVBBox
462 Возвращает *this
```

<a id="sym-326565"></a>

## SkeletalSimplifier::Quadrics::FEdgeQuadric::FEdgeQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 468 · function

```
SkeletalSimplifier::Quadrics::FEdgeQuadric::FEdgeQuadric(const Vec3d & Vert0Pos,const Vec3d & Vert1Pos,const Vec3d & FaceNormal,const double EdgeWeight)
```

AST · строки 468–530

```
476 Объявляет — double LenghtSqrd = FaceNormal.LengthSqrd();
477 Объявляет — bool bIsUnitLenght = (FMath::Abs(LenghtSqrd - 1.) < THRESH_VECTOR_NORMALIZED);
478 Если (!bIsUnitLenght)
480   Завершает вызов без значения
486 Объявляет — Vec3d Edge = Vert1Pos - Vert0Pos;
490 Объявляет — const double EdgeLength = std::sqrt(Edge.LengthSqrd());
491 Объявляет — const double Weight = EdgeWeight * EdgeLength;
493 Если (EdgeLength < 1.e-8)
495   Завершает вызов без значения
497 Иначе
499   Обновляет Edge операцией *= с 1. / EdgeLength
504 Объявляет — Vec3d N = CrossProduct(Edge, FaceNormal);
507 Объявляет — double Length = N.LengthSqrd();
508 Если (Length < 1.e-8)
511   Завершает вызов без значения
513 Иначе
516   Обновляет N операцией *= с 1. / std::sqrt(Length)
519 Объявляет — double Dist = -N.DotProduct(Vert0Pos);
521 Записывает в CMatrix значение ScaledProjectionOperator(N)
522 Записывает в D0Vector значение Dist * N
523 Записывает в CScalar значение Dist * Dist
527 Обновляет CMatrix операцией *= с Weight
528 Обновляет D0Vector операцией *= с Weight
529 Обновляет CScalar операцией *= с Weight
```

<a id="sym-326566"></a>

## SkeletalSimplifier::Quadrics::FEdgeQuadric::Evaluate

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 532 · function

```
double SkeletalSimplifier::Quadrics::FEdgeQuadric::Evaluate(const Vec3d & Pos) const
```

AST · строки 532–539

```
535 Объявляет — Vec3d CmPos = CMatrix * Pos;
537 Объявляет — double Result = Pos.DotProduct(CmPos) + 2. * Pos.DotProduct(D0Vector) + CScalar;
538 Возвращает Result
```

<a id="sym-326567"></a>

## SkeletalSimplifier::Quadrics::FEdgeQuadric::operator +=

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 541 · function

```
FEdgeQuadric & SkeletalSimplifier::Quadrics::FEdgeQuadric::operator +=(const FEdgeQuadric & Other)
```

Границы Ctags · строки 541–547

```
543 Обновляет CMatrix операцией += с Other.CMatrix
544 Обновляет D0Vector операцией += с Other.D0Vector
545 Обновляет CScalar операцией += с Other.CScalar
546 Возвращает *this
```

<a id="sym-326568"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::TFaceQuadric

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 553 · function

```
SkeletalSimplifier::Quadrics::TFaceQuadric::TFaceQuadric(const SimpVertexType & TriVert0,const SimpVertexType & TriVert1,const SimpVertexType & TriVert2,const D1VectorType & BasicWeights,const SparseWeightContainerType & AdditionalWeights,const bool bUseLegacyAttrGrad)
```

AST · строки 553–670

```
560 Объявляет — const Vec3d Vert0Pos(TriVert0.GetPos());
561 Объявляет — const Vec3d Vert1Pos(TriVert1.GetPos());
562 Объявляет — const Vec3d Vert2Pos(TriVert2.GetPos());
565 Объявляет — Vec3d FaceNormal = CrossProduct(Vert2Pos - Vert0Pos, Vert1Pos - Vert0Pos);
569 Объявляет — double LengthSqrd = FaceNormal.LengthSqrd();
570 Объявляет — double Area;
572 Если (LengthSqrd < SMALL_NUMBER)
577   Вызывает D1Vector.Reset()
578   Вызывает B1Matrix.Reset()
581   Завершает вызов без значения
583 Иначе
586   Объявляет — double Length = std::sqrt(LengthSqrd);
587   Обновляет FaceNormal операцией *= с 1. / Length
588   Записывает в Area значение 0.5 * Length
593 Объявляет — double Dist = -FaceNormal.DotProduct(Vert0Pos);
598 Записывает в VolGradConstraint значение FaceNormal * (1. / 3.)
599 Записывает в VolDistConstraint значение Dist * (1. / 3.)
603 Записывает в CMatrix значение ScaledProjectionOperator(FaceNormal)
604 Записывает в D0Vector значение Dist * FaceNormal
605 Записывает в CScalar значение Dist * Dist
610 Объявляет — InverseGradientProjection GradientTool(Vert0Pos, Vert1Pos, Vert2Pos, FaceNormal, bUseLegacyAttrGrad);
619 Вызывает UVBBox.ExpandToInclude(TriVert0.BasicAttributes.TexCoords[0])
620 Вызывает UVBBox.ExpandToInclude(TriVert1.BasicAttributes.TexCoords[0])
621 Вызывает UVBBox.ExpandToInclude(TriVert2.BasicAttributes.TexCoords[0])
626 Объявляет — const D1VectorType Vert0BasicAttrs(TriVert0.GetBasicAttrAccessor());
627 Объявляет — const D1VectorType Vert1BasicAttrs(TriVert1.GetBasicAttrAccessor());
628 Объявляет — const D1VectorType Vert2BasicAttrs(TriVert2.GetBasicAttrAccessor());
630 Объявляет — const bool bHasGradients = EncodeAttrGradient(GradientTool, Vert0BasicAttrs, Vert1BasicAttrs, Vert2BasicAttrs, BasicWeights, B1Matrix, D1Vector);
632 Обновляет CScalar операцией += с D1Vector.L2NormSqr()
635 Если (bHasGradients)
639   Вызывает SumOuterProducts(B1Matrix, D1Vector, CMatrix, D0Vector)
647 Объявляет — const D2VectorType& Vert0AdditionalAttrs = TriVert0.GetAdditionalAttrContainer();
648 Объявляет — const D2VectorType& Vert1AdditionalAttrs = TriVert1.GetAdditionalAttrContainer();
649 Объявляет — const D2VectorType& Vert2AdditionalAttrs = TriVert2.GetAdditionalAttrContainer();
652 Объявляет — const bool bHasGradeints = EncodeAttrGradient(GradientTool, Vert0AdditionalAttrs, Vert1AdditionalAttrs, Vert2AdditionalAttrs, AdditionalWeights, B2Matrix, D2Vector);
654 Обновляет CScalar операцией += с D2Vector.L2NormSqr()
656 Если (bHasGradeints)
660   Вызывает SumOuterProducts(B2Matrix, D2Vector, CMatrix, D0Vector)
665 Записывает в Gamma значение Area
668 Вызывает WeightByArea(Area)
```

<a id="sym-326569"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::EncodeAttrGradient

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 674 · function

```
bool SkeletalSimplifier::Quadrics::TFaceQuadric::EncodeAttrGradient(const InverseGradientProjection & GradientTool,const VectorType & Vert0Attrs,const VectorType & Vert1Attrs,const VectorType & Vert2Attrs,const WeightsArrayType & Weights,MatrixType & GradientMatrix,VectorType & DistanceVector)
```

AST · строки 674–757

```
684 Объявляет — auto IterMask = SkeletalSimplifier::LinearAlgebra::GetIterationMask(Vert0Attrs, Vert1Attrs, Vert2Attrs);
688 Вызывает InitializeBMatrix(IterMask, GradientMatrix)
689 Вызывает InitializeBVector(IterMask, DistanceVector)
692 Объявляет — const bool bCanFindGradients = GradientTool.IsValid();
696 Если (bCanFindGradients)
699   Объявляет — Vec3d PerVertexData;
700   Цикл — for ( int32 i = 0; i < IterMask.Num(); ++i )
703     Если (IterMask[i] == 0)
703       Переходит к следующей итерации — continue;
705     Объявляет — const double weight = Weights.GetElement(i);
706     Если (weight < 1.e-6)
706       Переходит к следующей итерации — continue;
710     Записывает в PerVertexData[0] значение Vert0Attrs.GetElement(i)
711     Записывает в PerVertexData[1] значение Vert1Attrs.GetElement(i)
712     Записывает в PerVertexData[2] значение Vert2Attrs.GetElement(i)
713     Обновляет PerVertexData операцией *= с weight
716     Объявляет — Vec3d AttrGrad;
717     Объявляет — double AttrDist = GradientTool.ComputeGradient(PerVertexData, AttrGrad);
720     Вызывает GradientMatrix.SetColumn(i, -1. * AttrGrad)
723     Вызывает DistanceVector.SetElement(i, -1. * AttrDist)
727 Иначе
731   Объявляет — Vec3d PerVertexData;
732   Цикл — for ( int32 i = 0; i < IterMask.Num(); ++i )
735     Если (IterMask[i] == 0)
735       Переходит к следующей итерации — continue;
737     Объявляет — const double weight = Weights.GetElement(i);
738     Если (weight < 1.e-6)
738       Переходит к следующей итерации — continue;
743     Записывает в PerVertexData[0] значение Vert0Attrs.GetElement(i)
744     Записывает в PerVertexData[1] значение Vert1Attrs.GetElement(i)
745     Записывает в PerVertexData[2] значение Vert2Attrs.GetElement(i)
746     Обновляет PerVertexData операцией *= с weight
748     Объявляет — double AverageAttr = (1. / 3.) * (PerVertexData[0] + PerVertexData[1] + PerVertexData[2]);
750     Вызывает GradientMatrix.SetColumn(i, Vec3d(0., 0., 0.))
751     Вызывает DistanceVector.SetElement(i, -1. * AverageAttr)
756 Возвращает bCanFindGradients
```

<a id="sym-326570"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::WeightByArea

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 760 · function

```
void SkeletalSimplifier::Quadrics::TFaceQuadric::WeightByArea(double Area)
```

AST · строки 760–776

```
764 Обновляет CMatrix операцией *= с Area
765 Обновляет B1Matrix операцией *= с Area
766 Обновляет B2Matrix операцией *= с Area
768 Обновляет D0Vector операцией *= с Area
769 Обновляет D1Vector операцией *= с Area
770 Обновляет D2Vector операцией *= с Area
771 Обновляет CScalar операцией *= с Area
773 Обновляет VolDistConstraint операцией *= с Area
774 Обновляет VolGradConstraint операцией *= с Area
```

<a id="sym-326571"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::ComputeAttrs

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 779 · function

```
void SkeletalSimplifier::Quadrics::TFaceQuadric::ComputeAttrs(const double Area,const B1MatrixType & GradientMatrix,const D1VectorType & DistVector,const Vec3d & Pos,const D1VectorType & Weights,DenseAttrAccessor & Attrs)
```

AST · строки 779–796

```
782 Вызывает checkSlow(Attrs.Num() == DistVector.Num())
784 Цикл — for (int32 i = 0; i < DistVector.Num(); ++i)
786   Объявляет — double weight = Weights.GetElement(i);
787   Объявляет — double AttrValue = 0.;
788   Если (!(weight < 1.e-6))
790     Записывает в AttrValue значение Pos.DotProduct( GradientMatrix.GetColumn(i) ) + DistVector.GetElement(i)
791     Обновляет AttrValue операцией /= с (weight * Area)
794   Записывает в Attrs[i] значение -AttrValue
```

<a id="sym-326572"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::ComputeAttrs

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 799 · function

```
void SkeletalSimplifier::Quadrics::TFaceQuadric::ComputeAttrs(const double Area,const SparseBMatrix & GradientMatrix,const SparseVecD & DistVector,const Vec3d & Pos,const SparseWeightContainerType & Weights,SparseVecD & Attrs)
```

AST · строки 799–816

```
801 Вызывает Attrs.Reset()
802 Цикл — for (auto citer = GradientMatrix.GetData().CreateConstIterator(); citer; ++citer)
804   Объявляет — int32 idx = citer->Key;
806   Объявляет — double weight = Weights.GetElement(idx);
807   Объявляет — double AttrValue = 0.;
808   Если (!(weight < 1.e-6))
810     Записывает в AttrValue значение Pos.DotProduct(citer->Value) + DistVector.GetElement(idx)
811     Обновляет AttrValue операцией /= с (weight * Area)
814   Вызывает Attrs.SetElement(idx, -AttrValue)
```

<a id="sym-326573"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::CalcAttributes

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 819 · function

```
void SkeletalSimplifier::Quadrics::TFaceQuadric::CalcAttributes(SimpVertexType & Vert,const D1VectorType & BasicWeights,const SparseWeightArrayType & AdditionalWeights) const
```

AST · строки 819–839

```
823 Объявляет — const Vec3d Pos = Vert.GetPos();
827 Объявляет — auto BasicAttrAccessor = Vert.GetBasicAttrAccessor();
828 Вызывает ComputeAttrs(Gamma, B1Matrix, D1Vector, Pos, BasicWeights, BasicAttrAccessor)
831 Объявляет — const float PaddingFactor = 0.2f;
832 Вызывает UVBBox.ClampPoint(Vert.BasicAttributes.TexCoords[0], PaddingFactor)
837 Объявляет — auto& AddionalAttrs = Vert.GetAdditionalAttrContainer();
838 Вызывает ComputeAttrs(Gamma, B2Matrix, D2Vector, Pos, AdditionalWeights, AddionalAttrs)
```

<a id="sym-326574"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::Evaluate

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 842 · function

```
double SkeletalSimplifier::Quadrics::TFaceQuadric::Evaluate(const SimpVertexType & Vert,const D1VectorType & BasicWeights,const SparseWeightArrayType & AdditionalWeights) const
```

AST · строки 842–877

```
847 Объявляет — const Vec3d Pos = Vert.GetPos();
851 Объявляет — const auto BasicAttrsAccessor = Vert.GetBasicAttrAccessor();
852 Объявляет — D1VectorType S1;
854 Вызывает checkSlow(BasicAttrsAccessor.Num() == BasicWeights.Num())
855 Вызывает checkSlow(S1.Num() == BasicAttrsAccessor.Num())
857 Цикл — for (int32 i = 0; i < S1.Num(); ++i)
859   Вызывает S1.SetElement(i, BasicAttrsAccessor[i] * BasicWeights[i])
862 Объявляет — const auto& AdditionalAttrs = Vert.GetAdditionalAttrContainer();
863 Объявляет — D2VectorType S2;
866 Цикл — for (auto citer = AdditionalAttrs.GetData().CreateConstIterator(); citer; ++citer)
868   Объявляет — const int32 idx = citer->Key;
869   Объявляет — double Value = citer->Value;
871   Объявляет — double weight = AdditionalWeights.GetElement(idx);
872   Вызывает S2.SetElement(idx, weight * Value)
876 Возвращает MyBase::EvaluateQaudric(Pos, S1, S2)
```

<a id="sym-326575"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::SumOuterProducts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 880 · function

```
void SkeletalSimplifier::Quadrics::TFaceQuadric::SumOuterProducts(const B1MatrixType & GradientArray,const D1VectorType & DistArray,SymmetricMatrix & OuterProductSum,Vec3d & DistGradientSum)
```

AST · строки 880–896

```
883 Вызывает checkSlow(DistArray.Num() == GradientArray.NumCols())
885 Объявляет — const int32 NumElements = DistArray.Num();
886 Цикл — for (int32 i = 0; i < NumElements; ++i)
888   Объявляет — double Dist = DistArray[i];
889   Объявляет — const Vec3d& Gradient = GradientArray.GetColumn(i);
891   Обновляет DistGradientSum операцией += с Dist * Gradient
893   Обновляет OuterProductSum операцией += с ScaledProjectionOperator(Gradient)
```

<a id="sym-326576"></a>

## SkeletalSimplifier::Quadrics::TFaceQuadric::SumOuterProducts

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 899 · function

```
void SkeletalSimplifier::Quadrics::TFaceQuadric::SumOuterProducts(const SparseBMatrix & GradientArray,const SparseVecD & DistArray,SymmetricMatrix & OuterProductSum,Vec3d & DistGradientSum)
```

AST · строки 899–913

```
902 Объявляет — const auto& SparseData = DistArray.GetData();
903 Цикл — for (auto citer = SparseData.CreateConstIterator(); citer; ++citer)
905   Объявляет — double Dist = citer->Value;
906   Объявляет — const Vec3d& Gradient = GradientArray.GetColumn(citer->Key);
908   Обновляет DistGradientSum операцией += с Dist * Gradient
910   Обновляет OuterProductSum операцией += с ScaledProjectionOperator(Gradient)
```

<a id="sym-326577"></a>

## SkeletalSimplifier::Quadrics::TQuadricOptimizer::Optimize

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierQuadrics.h, строка 918 · function

```
bool SkeletalSimplifier::Quadrics::TQuadricOptimizer::Optimize(Vec3d & OutPosition,const bool bPreserveVolume,const double VolumeImportance) const
```

AST · строки 918–1018

```
976 Объявляет — const double Threshold = 1.e-12;
978 Если (Gamma < Threshold)
978   Возвращает false
982 Объявляет — SymmetricMatrix LhsMatrix = CMatrix - (1. / Gamma) * ( OuterProductOperator(B1Matrix) + OuterProductOperator(B2Matrix) );
986 Объявляет — bool bSucces = true;
987 Объявляет — const SymmetricMatrix InvLhsMatrix = LhsMatrix.Inverse(bSucces, Threshold);
991 Если (bSucces)
996   Объявляет — Vec3d RhsVector = (1. / Gamma) * (B1Matrix * D1Vector + B2Matrix * D2Vector) - D0Vector;
1000   Записывает в OutPosition значение InvLhsMatrix * RhsVector
1002   Если (bPreserveVolume)
1004     Объявляет — const Vec3d InvLhsGVol = InvLhsMatrix * VolGradConstraint;
1005     Объявляет — const double GVolInvLhsGVol = VolGradConstraint.DotProduct(InvLhsGVol);
1008     Если (FMath::Abs(GVolInvLhsGVol) > Threshold)
1010       Объявляет — const double LagrangeMultiplier = (1. / GVolInvLhsGVol) * (VolDistConstraint + VolGradConstraint.DotProduct(OutPosition));
1011       Объявляет — const Vec3d VolumeCorrection = -LagrangeMultiplier * InvLhsGVol;
1013       Обновляет OutPosition операцией += с VolumeImportance * VolumeCorrection
1017 Возвращает bSucces
```

<a id="sym-326578"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::FElementIDs::FElementIDs

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 56 · function

```
SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::FElementIDs::FElementIDs()
```

AST · строки 56–66

```
58 Записывает в NormalID значение InvalidID
59 Записывает в TangentID значение InvalidID
60 Записывает в BiTangentID значение InvalidID
61 Записывает в ColorID значение InvalidID
62 Цикл — for (int32 i = 0; i < NumTexCoords; ++i)
64   Записывает в TexCoordsID[i] значение InvalidID
```

<a id="sym-326579"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::FElementIDs::FElementIDs

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 68 · function

```
SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::FElementIDs::FElementIDs(const FElementIDs & other)
```

AST · строки 68–78

```
70 Записывает в NormalID значение other.NormalID
71 Записывает в TangentID значение other.TangentID
72 Записывает в BiTangentID значение other.BiTangentID
73 Записывает в ColorID значение other.ColorID
74 Цикл — for (int32 i = 0; i < NumTexCoords; ++i)
76   Записывает в TexCoordsID[i] значение other.TexCoordsID[i]
```

<a id="sym-326580"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::FElementIDs::operator -

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 81 · function

```
FElementIDs SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::FElementIDs::operator -(const FElementIDs & other) const
```

AST · строки 81–93

```
83 Объявляет — FElementIDs Result;
84 Записывает в Result.NormalID значение NormalID - other.NormalID
85 Записывает в Result.TangentID значение TangentID - other.TangentID
86 Записывает в Result.BiTangentID значение BiTangentID - other.BiTangentID
87 Записывает в Result.ColorID значение ColorID - other.ColorID
88 Цикл — for (int i = 0; i < NumTexCoords; ++i)
90   Записывает в Result.TexCoordsID[i] значение TexCoordsID[i] - other.TexCoordsID[i]
92 Возвращает Result
```

<a id="sym-326581"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::FElementIDs::MaskedCopy

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 96 · function

```
void SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::FElementIDs::MaskedCopy(const FElementIDs & IDMask,const FElementIDs & other)
```

AST · строки 96–106

```
98 Записывает в NormalID значение (IDMask.NormalID == 0) ? other.NormalID : NormalID
99 Записывает в TangentID значение (IDMask.TangentID == 0) ? other.TangentID : TangentID
100 Записывает в BiTangentID значение (IDMask.BiTangentID == 0) ? other.BiTangentID : BiTangentID
101 Записывает в ColorID значение (IDMask.ColorID == 0) ? other.ColorID : ColorID
102 Цикл — for (int i = 0; i < NumTexCoords; ++i)
104   Записывает в TexCoordsID[i] значение (IDMask.TexCoordsID[i] == 0) ? other.TexCoordsID[i] : TexCoordsID[i]
```

<a id="sym-326582"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::FElementIDs::MaskedCopy

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 109 · function

```
void SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::FElementIDs::MaskedCopy(const FElementIDs & IDMask,const FElementIDs & InverseIDMask,const FElementIDs & BIDs)
```

AST · строки 109–134

```
111 Если (InverseIDMask.NormalID != 0 && IDMask.NormalID == 0)
113   Записывает в NormalID значение BIDs.NormalID
115 Если (InverseIDMask.TangentID != 0 && IDMask.TangentID == 0)
117   Записывает в TangentID значение BIDs.TangentID
119 Если (InverseIDMask.BiTangentID != 0 && IDMask.BiTangentID == 0)
121   Записывает в BiTangentID значение BIDs.BiTangentID
123 Если (InverseIDMask.ColorID != 0 && IDMask.ColorID == 0)
125   Записывает в ColorID значение BIDs.ColorID
127 Цикл — for (int i = 0; i < NumTexCoords; ++i)
129   Если (InverseIDMask.TexCoordsID[i] != 0 && IDMask.TexCoordsID[i] == 0)
131     Записывает в TexCoordsID[i] значение BIDs.TexCoordsID[i]
```

<a id="sym-326583"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::TBasicVertexAttrs

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 148 · function

```
SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::TBasicVertexAttrs()
```

AST · строки 148–158

```
148 Инициализирует — : Normal(ForceInitToZero), Tangent(ForceInitToZero), BiTangent(ForceInitToZero), Color(ForceInitToZero)
154 Цикл — for (int32 i = 0; i < NumTexCoords; ++i)
156   Записывает в TexCoords[i] значение FVector2f(ForceInitToZero)
```

<a id="sym-326584"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::TBasicVertexAttrs

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 163 · function

```
SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::TBasicVertexAttrs(const TBasicVertexAttrs & Other)
```

AST · строки 163–174

```
163 Инициализирует — : Normal(Other.Normal), Tangent(Other.Tangent), BiTangent(Other.BiTangent), Color(Other.Color), ElementIDs(Other.ElementIDs)
170 Цикл — for (int32 i = 0; i < NumTexCoords; ++i)
172   Записывает в TexCoords[i] значение Other.TexCoords[i]
```

<a id="sym-326585"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::Size

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 179 · function

```
int32 SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::Size()
```

AST · строки 179–179

```
179 Возвращает (sizeof(TBasicVertexAttrs) - sizeof(FElementIDs)) / sizeof(float)
```

<a id="sym-326586"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::AsDenseAttrAccessor

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 184 · function

```
DenseAttrAccessor SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::AsDenseAttrAccessor()
```

AST · строки 184–184

```
184 Возвращает DenseAttrAccessor((float*)&Normal, Size())
```

<a id="sym-326587"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::AsDenseAttrAccessor

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 185 · function

```
const DenseAttrAccessor SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::AsDenseAttrAccessor() const
```

AST · строки 185–185

```
185 Возвращает DenseAttrAccessor((float*)&Normal, Size())
```

<a id="sym-326588"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::operator =

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 190 · function

```
TBasicVertexAttrs & SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::operator =(const TBasicVertexAttrs & Other)
```

Границы Ctags · строки 190–202

```
192 Объявляет — DenseAttrAccessor MyData = AsDenseAttrAccessor();
193 Объявляет — const DenseAttrAccessor OtherData = Other.AsDenseAttrAccessor();
195 Объявляет — const int32 NumElements = MyData.Num();
196 Цикл — for (int32 i = 0; i < NumElements; ++i)
198   Записывает в MyData[i] значение OtherData[i]
201 Возвращает *this
```

<a id="sym-326589"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::Correct

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 208 · function

```
void SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::Correct()
```

AST · строки 208–217

```
210 Вызывает Normal.Normalize()
211 Обновляет Tangent операцией -= с FVector3f::DotProduct(Tangent, Normal) * Normal
212 Вызывает Tangent.Normalize()
213 Обновляет BiTangent операцией -= с FVector3f::DotProduct(BiTangent, Normal) * Normal
214 Обновляет BiTangent операцией -= с FVector3f::DotProduct(BiTangent, Tangent) * Tangent
215 Вызывает BiTangent.Normalize()
216 Записывает в Color значение Color.GetClamped()
```

<a id="sym-326590"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::operator ==

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 222 · function

```
bool SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::operator ==(const TBasicVertexAttrs & Other)
```

AST · строки 222–236

```
224 Объявляет — bool bIsEqual = Tangent == Other.Tangent && BiTangent == Other.BiTangent && Normal == Other.Normal && Color == Other.Color;
230 Цикл — for (int32 UVIndex = 0; bIsEqual && UVIndex < NumTexCoords; UVIndex++)
232   Записывает в bIsEqual значение bIsEqual && UVsEqual(TexCoords[UVIndex], Other.TexCoords[UVIndex])
235 Возвращает bIsEqual
```

<a id="sym-326591"></a>

## SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::IsApproxEquals

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 241 · function

```
bool SkeletalSimplifier::VertexTypes::TBasicVertexAttrs::IsApproxEquals(const TBasicVertexAttrs & Other) const
```

AST · строки 241–255

```
243 Объявляет — bool bIsApprxEqual = NormalsEqual(Tangent, Other.Tangent) && NormalsEqual(BiTangent, Other.BiTangent) && NormalsEqual(Normal, Other.Normal) && Color.Equals(Other.Color);
249 Цикл — for (int32 UVIndex = 0; bIsApprxEqual && UVIndex < NumTexCoords; UVIndex++)
251   Записывает в bIsApprxEqual значение bIsApprxEqual && UVsEqual(TexCoords[UVIndex], Other.TexCoords[UVIndex])
254 Возвращает bIsApprxEqual
```

<a id="sym-326592"></a>

## SkeletalSimplifier::VertexTypes::DynamicVertexAttrs::Correct

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 265 · function

```
void SkeletalSimplifier::VertexTypes::DynamicVertexAttrs::Correct()
```

AST · строки 265–268

```
266 Пустое тело функции.
```

<a id="sym-326593"></a>

## SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::Correct

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 285 · function

```
void SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::Correct(int32 MaxBoneNumber=8)
```

AST · строки 285–315

```
287 Если (!bIsEmpty())
290   Вызывает DeleteSmallBones()
294   Если (SparseData.Num() > MaxBoneNumber)
297     Вызывает SparseData.ValueSort([](double A, double B)->bool { return B < A; })
299     Объявляет — SparseContainer Tmp;
300     Объявляет — int32 Count = 0;
301     Перебор — for (const auto& BoneData : SparseData)
303       Если (Count == MaxBoneNumber)
303         Выходит из ближайшего цикла или switch — break;
304       Вызывает Tmp.Add(BoneData.Key, BoneData.Value)
305       Операция — Count++
307     Вызывает Swap(SparseData, Tmp)
311   Вызывает SparseData.ValueSort([](double A, double B)->bool { return B < A; })
313   Вызывает Normalize()
```

<a id="sym-326594"></a>

## SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::Correct::__anoneb9008ab0302

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 297 · function

```
bool SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::Correct::__anoneb9008ab0302(double A, double B)
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — []
297 Возвращает B < A
```

<a id="sym-326595"></a>

## SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::Correct::__anoneb9008ab0402

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 311 · function

```
bool SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::Correct::__anoneb9008ab0402(double A, double B)
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — []
311 Возвращает B < A
```

<a id="sym-326596"></a>

## SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::Normalize

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 320 · function

```
void SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::Normalize()
```

AST с фрагментами · строки 320–333

```
322 Объявляет — double SumOfWeights = SumValues();
323 Если (FMath::Abs(SumOfWeights) > 8 * SmallBoneSize)
325   Объявляет — double Inv = 1. / SumOfWeights;
327   Фрагмент с неоднозначным синтаксисом — operator*=(Inv)
327   Операция — ;
329 Иначе
331   Вызывает Empty()
```

<a id="sym-326597"></a>

## SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::DeleteSmallBones

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 338 · function

```
void SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::DeleteSmallBones()
```

AST · строки 338–346

```
340 Объявляет — SparseContainer Tmp;
341 Перебор — for (const auto& BoneData : SparseData)
343   Если (BoneData.Value > SmallBoneSize )
343     Вызывает Tmp.Add(BoneData.Key, BoneData.Value)
345 Вызывает Swap(SparseData, Tmp)
```

<a id="sym-326598"></a>

## SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::Empty

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 351 · function

```
void SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::Empty()
```

AST · строки 351–355

```
353 Объявляет — SparseContainer Tmp;
354 Вызывает Swap(SparseData, Tmp)
```

<a id="sym-326599"></a>

## SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::IsApproxEquals

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 360 · function

```
bool SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::IsApproxEquals(const BoneSparseVertexAttrs & Other,double Tolerance=(double)KINDA_SMALL_NUMBER) const
```

AST · строки 360–392

```
363 Объявляет — SparseVecD::SparseContainer Tmp = SparseData;
364 Объявляет — auto AddToElement = [&Tmp](const int32 j, const double Value) { double* Data = Tmp.Find(j); if (Data != nullptr) { *Data += Value; } else { Tmp.Add(j, Value); } };
378 Перебор — for (const auto& Data : Other.SparseData)
380   Вызывает AddToElement(Data.Key, -Data.Value)
383 Объявляет — bool bIsApproxEquals = true;
384 Перебор — for (const auto& Data : Tmp)
386   Записывает в bIsApproxEquals значение bIsApproxEquals && (Data.Value < Tolerance) && (-Data.Value < Tolerance)
390 Возвращает bIsApproxEquals
```

<a id="sym-326600"></a>

## SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::IsApproxEquals::__anoneb9008ab0502

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 365 · function

```
SkeletalSimplifier::VertexTypes::BoneSparseVertexAttrs::IsApproxEquals::__anoneb9008ab0502(const int32 j, const double Value)
```

Лямбда AST · строки 365–375

```
364 Захват лямбды — [&Tmp]
366 Объявляет — double* Data = Tmp.Find(j);
367 Если (Data != nullptr)
369   Обновляет *Data операцией += с Value
371 Иначе
373   Вызывает Tmp.Add(j, Value)
```

<a id="sym-326601"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::TSkeletalSimpVert

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 450 · function

```
SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::TSkeletalSimpVert()
```

AST · строки 450–459

```
450 Инициализирует — : ClosestSrcVertIndex(-1), MaterialIndex(0), Position(ForceInitToZero), SpecializedWeight(0.f), BasicAttributes(), AdditionalAttributes(), SparseBones()
458 Пустое тело функции.
```

<a id="sym-326602"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::TSkeletalSimpVert

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 462 · function

```
SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::TSkeletalSimpVert(const TSkeletalSimpVert & Other)
```

AST · строки 462–470

```
462 Инициализирует — : ClosestSrcVertIndex(Other.ClosestSrcVertIndex), MaterialIndex(Other.MaterialIndex), Position(Other.Position), SpecializedWeight(Other.SpecializedWeight), BasicAttributes(Other.BasicAttributes), AdditionalAttributes(Other.AdditionalAttributes), SparseBones(Other.SparseBones)
470 Пустое тело функции.
```

<a id="sym-326603"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetMaterialIndex

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 474 · function

```
uint32 SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetMaterialIndex() const
```

AST · строки 474–474

```
474 Возвращает MaterialIndex
```

<a id="sym-326604"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetPos

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 475 · function

```
FVector3f & SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetPos()
```

Границы Ctags · строки 475–475

```
475 Возвращает Position
```

<a id="sym-326605"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetPos

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 476 · function

```
const FVector3f & SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetPos() const
```

Границы Ctags · строки 476–476

```
476 Возвращает Position
```

<a id="sym-326606"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::NumBaseAttributes

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 481 · function

```
int32 SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::NumBaseAttributes()
```

Возвращает результат BasicAttrContainerType::Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–481

```
481 Возвращает BasicAttrContainerType::Size()
```

<a id="sym-326607"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetBasicAttrAccessor

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 482 · function

```
DenseAttrAccessor SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetBasicAttrAccessor()
```

Возвращает результат BasicAttributes.AsDenseAttrAccessor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–482

```
482 Возвращает BasicAttributes.AsDenseAttrAccessor()
```

<a id="sym-326608"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetBasicAttrAccessor

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 483 · function

```
const DenseAttrAccessor SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetBasicAttrAccessor() const
```

Возвращает результат BasicAttributes.AsDenseAttrAccessor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–483

```
483 Возвращает BasicAttributes.AsDenseAttrAccessor()
```

<a id="sym-326609"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetAdditionalAttrContainer

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 487 · function

```
AttrContainerType & SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetAdditionalAttrContainer()
```

Границы Ctags · строки 487–487

```
487 Возвращает AdditionalAttributes
```

<a id="sym-326610"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetAdditionalAttrContainer

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 488 · function

```
const AttrContainerType & SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetAdditionalAttrContainer() const
```

Границы Ctags · строки 488–488

```
488 Возвращает AdditionalAttributes
```

<a id="sym-326611"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetSparseBones

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 493 · function

```
BoneContainer & SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetSparseBones()
```

Границы Ctags · строки 493–493

```
493 Возвращает SparseBones
```

<a id="sym-326612"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetSparseBones

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 494 · function

```
const BoneContainer & SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::GetSparseBones() const
```

Границы Ctags · строки 494–494

```
494 Возвращает SparseBones
```

<a id="sym-326613"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::Correct

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 499 · function

```
void SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::Correct()
```

AST · строки 499–507

```
502 Вызывает BasicAttributes.Correct()
504 Вызывает AdditionalAttributes.Correct()
506 Вызывает SparseBones.Correct()
```

<a id="sym-326614"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::operator =

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 511 · function

```
TSkeletalSimpVert & SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::operator =(const TSkeletalSimpVert & Other)
```

Границы Ctags · строки 511–522

```
513 Записывает в ClosestSrcVertIndex значение Other.ClosestSrcVertIndex
514 Записывает в MaterialIndex значение Other.MaterialIndex
515 Записывает в Position значение Other.Position
516 Записывает в SpecializedWeight значение Other.SpecializedWeight
517 Записывает в BasicAttributes значение Other.BasicAttributes
518 Записывает в AdditionalAttributes значение Other.AdditionalAttributes
519 Записывает в SparseBones значение Other.SparseBones
521 Возвращает *this
```

<a id="sym-326615"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::Equals

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 528 · function

```
bool SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::Equals(const VertType & Other) const
```

AST · строки 528–547

```
530 Объявляет — bool bIsApprxEquals = (MaterialIndex == Other.MaterialIndex) && (ClosestSrcVertIndex == Other.ClosestSrcVertIndex) && PointsEqual(Position, Other.Position);
535 Записывает в bIsApprxEquals значение bIsApprxEquals && FMath::IsNearlyEqual(SpecializedWeight, Other.SpecializedWeight, 1.e-5)
538 Записывает в bIsApprxEquals значение bIsApprxEquals && BasicAttributes.IsApproxEquals(Other.BasicAttributes)
541 Записывает в bIsApprxEquals значение bIsApprxEquals && AdditionalAttributes.IsApproxEquals(Other.AdditionalAttributes)
544 Записывает в bIsApprxEquals значение bIsApprxEquals && SparseBones.IsApproxEquals(Other.SparseBones)
546 Возвращает bIsApprxEquals
```

<a id="sym-326616"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::operator ==

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 551 · function

```
bool SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::operator ==(const VertType & Other) const
```

AST · строки 551–562

```
553 Объявляет — bool bIsEqual = (MaterialIndex == Other.MaterialIndex) && (ClosestSrcVertIndex == Other.ClosestSrcVertIndex) && (Position == Other.Position);
556 Записывает в bIsEqual значение bIsEqual && (SpecializedWeight == Other.SpecializedWeight)
557 Записывает в bIsEqual значение bIsEqual && (GetBasicAttrAccessor() == Other.GetBasicAttrAccessor())
558 Записывает в bIsEqual значение bIsEqual && (GetAdditionalAttrContainer() == Other.GetAdditionalAttrContainer())
559 Записывает в bIsEqual значение bIsEqual && (SparseBones == Other.SparseBones)
561 Возвращает bIsEqual
```

<a id="sym-326617"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::operator +

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 567 · function

```
VertType SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::operator +(const VertType & Other) const
```

AST · строки 567–583

```
569 Объявляет — VertType Result(*this);
570 Обновляет Result.Position операцией += с Other.Position
572 Записывает в Result.SpecializedWeight значение FMath::Max(Result.SpecializedWeight, Other.SpecializedWeight)
574 Объявляет — auto BaseAttrs = Result.GetBasicAttrAccessor();
575 Обновляет BaseAttrs операцией += с Other.GetBasicAttrAccessor()
577 Объявляет — AttrContainerType& SparseAttrs = Result.GetAdditionalAttrContainer();
578 Обновляет SparseAttrs операцией += с Other.GetAdditionalAttrContainer()
580 Обновляет SparseBones операцией += с Other.SparseBones
582 Возвращает Result
```

<a id="sym-326618"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::operator -

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 585 · function

```
VertType SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::operator -(const VertType & Other) const
```

AST · строки 585–601

```
587 Объявляет — VertType Result(*this);
589 Обновляет Result.Position операцией -= с Other.Position
591 Записывает в Result.SpecializedWeight значение FMath::Max(Result.SpecializedWeight, Other.SpecializedWeight)
593 Объявляет — auto BaseAttrs = Result.GetBasicAttrAccessor();
594 Обновляет BaseAttrs операцией -= с Other.GetBasicAttrAccessor()
596 Объявляет — AttrContainerType& SparseAttrs = Result.GetAdditionalAttrContainer();
597 Обновляет SparseAttrs операцией -= с Other.GetAdditionalAttrContainer()
599 Обновляет SparseBones операцией -= с Other.SparseBones
600 Возвращает Result
```

<a id="sym-326619"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::operator *

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 603 · function

```
VertType SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::operator *(const float Scalar) const
```

AST · строки 603–618

```
605 Объявляет — VertType Result(*this);
606 Обновляет Result.Position операцией *= с Scalar
608 Объявляет — auto BaseAttrs = Result.GetBasicAttrAccessor();
609 Обновляет BaseAttrs операцией *= с Scalar
611 Объявляет — AttrContainerType& SparseAttrs = Result.GetAdditionalAttrContainer();
612 Обновляет SparseAttrs операцией *= с Scalar
614 Объявляет — BoneContainer& ResultBones = Result.GetSparseBones();
616 Обновляет ResultBones операцией *= с Scalar
617 Возвращает Result
```

<a id="sym-326620"></a>

## SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::operator /

Plugins/Experimental/SkeletalReduction/Source/Private/SkeletalSimplifierVertex.h, строка 620 · function

```
VertType SkeletalSimplifier::VertexTypes::TSkeletalSimpVert::operator /(const float Scalar) const
```

AST · строки 620–624

```
622 Объявляет — float invScalar = 1.0f / Scalar;
623 Возвращает (*this) * invScalar
```

<a id="sym-326621"></a>

## ISkeletalMeshReduction::Get

Plugins/Experimental/SkeletalReduction/Source/Public/ISkeletalMeshReduction.h, строка 27 · function

```
ISkeletalMeshReduction & ISkeletalMeshReduction::Get()
```

Границы Ctags · строки 27–30

```
29 Возвращает FModuleManager::LoadModuleChecked< ISkeletalMeshReduction >("SkeletalMeshReduction")
```

<a id="sym-326622"></a>

## ISkeletalMeshReduction::IsAvailable

Plugins/Experimental/SkeletalReduction/Source/Public/ISkeletalMeshReduction.h, строка 37 · function

```
bool ISkeletalMeshReduction::IsAvailable()
```

AST · строки 37–40

```
39 Возвращает FModuleManager::Get().IsModuleLoaded("SkeletalMeshReduction")
```

<a id="sym-326623"></a>

## ISkeletalMeshReduction::GetName

Plugins/Experimental/SkeletalReduction/Source/Public/ISkeletalMeshReduction.h, строка 42 · function

```
FString ISkeletalMeshReduction::GetName()
```

Возвращает результат FString с аргументами "SkeletalMeshReduction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FString("SkeletalMeshReduction")
```

<a id="sym-326624"></a>

## ISlateIMContainer::GetDebugName

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/ISlateIMContainer.h, строка 18 · function

```
FString ISlateIMContainer::GetDebugName()
```

AST · строки 18–18

```
18 Возвращает GetContainer().GetWidget() ? *GetContainer().GetWidget()->GetTypeAsString() : TEXT("UNKNOWN")
```

<a id="sym-326625"></a>

## ISlateIMContainer::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/ISlateIMContainer.h, строка 20 · prototype

```
int32 ISlateIMContainer::GetNumChildren()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-326626"></a>

## ISlateIMContainer::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/ISlateIMContainer.h, строка 21 · prototype

```
FSlateIMChild ISlateIMContainer::GetChild(int32 Index)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-326627"></a>

## ISlateIMContainer::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/ISlateIMContainer.h, строка 22 · prototype

```
void ISlateIMContainer::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-326628"></a>

## ISlateIMContainer::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/ISlateIMContainer.h, строка 24 · prototype

```
FSlateIMChild ISlateIMContainer::GetContainer()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-326629"></a>

## ISlateIMContainer::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/ISlateIMContainer.h, строка 26 · prototype

```
void ISlateIMContainer::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-326630"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.cpp, строка 9 · function

```
SLATE_IMPLEMENT_WIDGET(SImCompoundWidget)
```

Границы Ctags · строки 9–13

```
12 Пустое тело функции.
```

<a id="sym-326631"></a>

## SImCompoundWidget::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.cpp, строка 15 · function

```
int32 SImCompoundWidget::GetNumChildren()
```

AST · строки 15–23

```
17 Если (Container)
19   Возвращает Container->GetNumChildren()
22 Возвращает GetChildren()->Num()
```

<a id="sym-326632"></a>

## SImCompoundWidget::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.cpp, строка 25 · function

```
FSlateIMChild SImCompoundWidget::GetChild(int32 Index)
```

AST · строки 25–38

```
27 Если (Container)
29   Возвращает Container->GetChild(Index)
32 Если (Index >= 0 && Index < GetChildren()->Num())
34   Возвращает GetChildren()->GetChildAt(Index)
37 Возвращает nullptr
```

<a id="sym-326633"></a>

## SImCompoundWidget::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.cpp, строка 40 · function

```
void SImCompoundWidget::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

AST · строки 40–46

```
42 Если (Container)
44   Вызывает Container->RemoveUnusedChildren(LastUsedChildIndex)
```

<a id="sym-326634"></a>

## SImCompoundWidget::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.cpp, строка 48 · function

```
void SImCompoundWidget::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

AST · строки 48–64

```
50 Если (!Container)
52   Записывает в Container значение SNew(SImStackBox) .Orientation(Orient_Vertical)
54   Операция — ChildSlot .Padding(FMargin(0)) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ Container.ToSharedRef() ]
63 Вызывает Container->UpdateChild(Child, Index, AlignmentData)
```

<a id="sym-326635"></a>

## SImCompoundWidget::SetOrientation

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.cpp, строка 66 · function

```
void SImCompoundWidget::SetOrientation(EOrientation InOrientation)
```

AST · строки 66–72

```
68 Если (Container)
70   Вызывает Container->SetOrientation(InOrientation)
```

<a id="sym-326636"></a>

## SImCompoundWidget::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 16 · prototype

```
int32 SImCompoundWidget::GetNumChildren()
```

[Разбор связанной реализации](symbols-0327.md#sym-326631)

<a id="sym-326637"></a>

## SImCompoundWidget::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 17 · prototype

```
FSlateIMChild SImCompoundWidget::GetChild(int32 Index)
```

[Разбор связанной реализации](symbols-0327.md#sym-326632)

<a id="sym-326638"></a>

## SImCompoundWidget::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 19 · function

```
FSlateIMChild SImCompoundWidget::GetContainer()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает AsShared()
```

<a id="sym-326639"></a>

## SImCompoundWidget::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 24 · prototype

```
void SImCompoundWidget::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326633)

<a id="sym-326640"></a>

## SImCompoundWidget::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 26 · prototype

```
void SImCompoundWidget::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326634)

<a id="sym-326641"></a>

## SImCompoundWidget::SetBackgroundImage

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 28 · function

```
void SImCompoundWidget::SetBackgroundImage(const FSlateBrush * BorderBrush)
```

Передаёт управление SetBorderImage с аргументами BorderBrush. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает SetBorderImage(BorderBrush)
```

<a id="sym-326642"></a>

## SImCompoundWidget::SetContentPadding

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 33 · function

```
void SImCompoundWidget::SetContentPadding(const FMargin ContentPadding)
```

Передаёт управление SetPadding с аргументами ContentPadding. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает SetPadding(ContentPadding)
```

<a id="sym-326643"></a>

## SImCompoundWidget::SetAbsorbMouse

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 38 · function

```
void SImCompoundWidget::SetAbsorbMouse(bool bInAbsorb)
```

Выполняет присваивание bAbsorbMouse из bInAbsorb. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в bAbsorbMouse значение bInAbsorb
```

<a id="sym-326644"></a>

## SImCompoundWidget::SetOrientation

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 43 · prototype

```
void SImCompoundWidget::SetOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-0327.md#sym-326635)

<a id="sym-326645"></a>

## SImCompoundWidget::OnMouseButtonDown

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 45 · function

```
FReply SImCompoundWidget::OnMouseButtonDown(const FGeometry &,const FPointerEvent &)
```

AST · строки 45–48

```
47 Возвращает bAbsorbMouse ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-326646"></a>

## SImCompoundWidget::OnMouseButtonUp

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 50 · function

```
FReply SImCompoundWidget::OnMouseButtonUp(const FGeometry &,const FPointerEvent &)
```

AST · строки 50–53

```
52 Возвращает bAbsorbMouse ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-326647"></a>

## SImCompoundWidget::OnMouseButtonDoubleClick

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 55 · function

```
FReply SImCompoundWidget::OnMouseButtonDoubleClick(const FGeometry &,const FPointerEvent &)
```

AST · строки 55–58

```
57 Возвращает bAbsorbMouse ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-326648"></a>

## SImCompoundWidget::OnMouseMove

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 60 · function

```
FReply SImCompoundWidget::OnMouseMove(const FGeometry &,const FPointerEvent &)
```

AST · строки 60–63

```
62 Возвращает bAbsorbMouse ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-326649"></a>

## SImCompoundWidget::OnMouseWheel

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImCompoundWidget.h, строка 65 · function

```
FReply SImCompoundWidget::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 65–68

```
67 Возвращает bAbsorbMouse ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-326650"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 12 · function

```
SLATE_IMPLEMENT_WIDGET(SImContextMenuAnchor)
```

Границы Ctags · строки 12–16

```
15 Пустое тело функции.
```

<a id="sym-326651"></a>

## SImContextMenuAnchor::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 18 · function

```
void SImContextMenuAnchor::Construct(const FArguments & InArgs)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-326652"></a>

## SImContextMenuAnchor::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 22 · function

```
int32 SImContextMenuAnchor::GetNumChildren()
```

AST · строки 22–25

```
24 Возвращает GetChildren()->Num()
```

<a id="sym-326653"></a>

## SImContextMenuAnchor::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 27 · function

```
FSlateIMChild SImContextMenuAnchor::GetChild(int32 Index)
```

AST · строки 27–43

```
29 Если (Index >= 0 && Index < GetNumChildren())
31   Объявляет — TSharedRef<SWidget> Child = GetChildren()->GetChildAt(Index);
33   Если (Child->GetWidgetClass().GetWidgetType() == SBox::StaticWidgetClass().GetWidgetType())
35     Объявляет — TSharedRef<SBox> SlotBox = StaticCastSharedRef<SBox>(Child);
36     Записывает в Child значение (SlotBox->GetChildren() && SlotBox->GetChildren()->Num() > 0) ? SlotBox->GetChildren()->GetChildAt(0) : SNullWidget::NullWidget
39   Возвращает Child
42 Возвращает nullptr
```

<a id="sym-326654"></a>

## SImContextMenuAnchor::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 45 · function

```
void SImContextMenuAnchor::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

AST · строки 45–51

```
47 Операция — ChildSlot [ SNullWidget::NullWidget ]
```

<a id="sym-326655"></a>

## SImContextMenuAnchor::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 53 · function

```
void SImContextMenuAnchor::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

AST · строки 53–69

```
55 Операция — ChildSlot .Padding(AlignmentData.Padding) .HAlign(AlignmentData.HorizontalAlignment) .VAlign(AlignmentData.VerticalAlignment) [ SNew(SBox) .MinDesiredWidth(AlignmentData.MinWidth > 0 ? AlignmentData.MinWidth : FOptionalSize()) .MinDesiredHeight(AlignmentData.MinHeight > 0 ? AlignmentData.MinHeight : FOptionalSize()) .MaxDesiredWidth(AlignmentData.MaxWidth > 0 ? AlignmentData.MaxWidth : FOptionalSize()) .MaxDesiredHeight(AlignmentData.MaxHeight > 0 ? AlignmentData.MaxHeight : FOptionalSize()) [ Child.GetWidgetRef() ] ]
```

<a id="sym-326656"></a>

## SImContextMenuAnchor::Begin

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 71 · function

```
void SImContextMenuAnchor::Begin()
```

AST · строки 71–76

```
73 Записывает в bIsDirty значение false
74 Записывает в CurrentMenuIndex значение 0
75 Записывает в CurrentSubMenuLevel значение 0
```

<a id="sym-326657"></a>

## SImContextMenuAnchor::End

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 78 · function

```
void SImContextMenuAnchor::End()
```

AST · строки 78–108

```
80 Обновляет bIsDirty операцией |= с CurrentMenuIndex != MenuHashes.Num()
82 Если (bIsDirty)
84   Записывает в bIsDirty значение false
86   Объявляет — int32 NumMenuItems = CurrentMenuIndex;
87   Объявляет — int32 MenuHashCount = MenuHashes.Num();
89   Если (MenuHashCount > NumMenuItems)
91     Объявляет — const int32 NumToRemove = MenuHashCount - NumMenuItems;
93     Вызывает MenuHashes.RemoveAt(CurrentMenuIndex, NumToRemove)
94     Вызывает CheckStates.RemoveAt(CurrentMenuIndex, NumToRemove)
97   Вызывает SubMenuWidgets.Empty()
99   Объявляет — int32 StartIndex = 0;
100   Объявляет — const int32 MenuLevel = 0;
101   Записывает в MenuWidget значение BuildMenu_Recursive(StartIndex, MenuLevel)
105 Вызывает MenuDataList.Empty()
106 Вызывает MenuStringList.Empty()
107 Вызывает ActivatedIndices.Empty()
```

<a id="sym-326658"></a>

## SImContextMenuAnchor::AddMenuButton

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 110 · function

```
bool SImContextMenuAnchor::AddMenuButton(const FStringView & RowText,const FStringView & ToolTipText)
```

AST · строки 110–114

```
112 Объявляет — bool bCurrentStateIgnored = false;
113 Возвращает AddMenuInternal(RowText, ToolTipText, bCurrentStateIgnored, EMenuType::Button)
```

<a id="sym-326659"></a>

## SImContextMenuAnchor::AddMenuCheckButton

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 116 · function

```
bool SImContextMenuAnchor::AddMenuCheckButton(const FStringView & RowText,bool & InOutCurrentState,const FStringView & ToolTipText)
```

Возвращает результат AddMenuInternal с аргументами RowText, ToolTipText, InOutCurrentState, EMenuType::Check. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает AddMenuInternal(RowText, ToolTipText, InOutCurrentState, EMenuType::Check)
```

<a id="sym-326660"></a>

## SImContextMenuAnchor::AddMenuToggleButton

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 121 · function

```
bool SImContextMenuAnchor::AddMenuToggleButton(const FStringView & RowText,bool & InOutCurrentState,const FStringView & ToolTipText)
```

Возвращает результат AddMenuInternal с аргументами RowText, ToolTipText, InOutCurrentState, EMenuType::Toggle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает AddMenuInternal(RowText, ToolTipText, InOutCurrentState, EMenuType::Toggle)
```

<a id="sym-326661"></a>

## SImContextMenuAnchor::AddMenuSeparator

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 127 · function

```
void SImContextMenuAnchor::AddMenuSeparator()
```

AST · строки 127–131

```
129 Объявляет — bool bCurrentStateIgnored = false;
130 Вызывает AddMenuInternal(nullptr, nullptr, bCurrentStateIgnored, EMenuType::Separator)
```

<a id="sym-326662"></a>

## SImContextMenuAnchor::AddMenuSection

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 133 · function

```
void SImContextMenuAnchor::AddMenuSection(const FStringView & SectionText)
```

AST · строки 133–137

```
135 Объявляет — bool bCurrentStateIgnored = false;
136 Вызывает AddMenuInternal(SectionText, nullptr, bCurrentStateIgnored, EMenuType::Section)
```

<a id="sym-326663"></a>

## SImContextMenuAnchor::BeginSubMenu

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 139 · function

```
void SImContextMenuAnchor::BeginSubMenu(const FStringView & SectionText)
```

AST · строки 139–145

```
141 Объявляет — bool bCurrentStateIgnored = false;
142 Вызывает AddMenuInternal(SectionText, nullptr, bCurrentStateIgnored, EMenuType::SubMenu)
144 Операция — ++CurrentSubMenuLevel
```

<a id="sym-326664"></a>

## SImContextMenuAnchor::EndSubMenu

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 147 · function

```
void SImContextMenuAnchor::EndSubMenu()
```

AST · строки 147–151

```
149 Операция — --CurrentSubMenuLevel
150 Вызывает checkf(CurrentSubMenuLevel >= 0, TEXT("Too many calls to EndSubMenu. This means you called EndSubMenu more than BeginSubMenu"))
```

<a id="sym-326665"></a>

## SImContextMenuAnchor::OpenMenu

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 153 · function

```
void SImContextMenuAnchor::OpenMenu(const FVector2D & InScreenPosition,const FWidgetPath * InWidgetPath)
```

AST · строки 153–167

```
155 Если (IsMenuOpen())
157   Завершает вызов без значения
160 Записывает в OpenedMenu значение FSlateApplication::Get().PushMenu( AsShared(), InWidgetPath ? *InWidgetPath : FWidgetPath(), MenuWidget.ToSharedRef(), InScreenPosition, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-326666"></a>

## SImContextMenuAnchor::GetMenuContent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 169 · function

```
TSharedRef<SWidget> SImContextMenuAnchor::GetMenuContent() const
```

AST · строки 169–172

```
171 Возвращает MenuWidget.IsValid() ? MenuWidget.ToSharedRef() : SNullWidget::NullWidget
```

<a id="sym-326667"></a>

## SImContextMenuAnchor::OnMouseButtonUp

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 174 · function

```
FReply SImContextMenuAnchor::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 174–184

```
176 Если (MenuWidget && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
178   Вызывает OpenMenu(MouseEvent.GetScreenSpacePosition(), MouseEvent.GetEventPath())
180   Возвращает FReply::Handled()
183 Возвращает FReply::Unhandled()
```

<a id="sym-326668"></a>

## SImContextMenuAnchor::AddMenuInternal

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 186 · function

```
bool SImContextMenuAnchor::AddMenuInternal(const FStringView & RowText,const FStringView & ToolTipText,bool & InOutCurrentState,EMenuType MenuType)
```

AST · строки 186–267

```
188 Объявляет — bool bIsActivated = false;
189 Объявляет — uint64 RowHash = 0;
190 Если (RowText.Len() > 0)
192   Записывает в RowHash значение CityHash64(reinterpret_cast<const char*>(RowText.GetData()), RowText.Len() * sizeof(TCHAR))
195 Если (ToolTipText.Len() > 0)
197   Записывает в RowHash значение CityHash64WithSeed(reinterpret_cast<const char*>(ToolTipText.GetData()), ToolTipText.Len() * sizeof(TCHAR), RowHash)
200 Объявляет — FMenuItemData NewMenuItem;
202 Если (RowText.Len() > 0)
204   Записывает в NewMenuItem.TextOffset значение MenuStringList.AddUninitialized(RowText.Len())
205   Записывает в NewMenuItem.TextSize значение RowText.Len()
206   Вызывает RowText.CopyString(&MenuStringList[NewMenuItem.TextOffset], RowText.Len(), 0)
208 Иначе
210   Записывает в NewMenuItem.TextOffset значение INDEX_NONE
211   Записывает в NewMenuItem.TextSize значение 0
214 Если (ToolTipText.Len() > 0)
216   Записывает в NewMenuItem.ToolTipOffset значение MenuStringList.AddUninitialized(ToolTipText.Len())
217   Записывает в NewMenuItem.ToolTipSize значение ToolTipText.Len()
218   Вызывает ToolTipText.CopyString(&MenuStringList[NewMenuItem.ToolTipOffset], ToolTipText.Len(), 0)
220 Иначе
222   Записывает в NewMenuItem.ToolTipOffset значение INDEX_NONE
223   Записывает в NewMenuItem.ToolTipSize значение 0
227 Записывает в NewMenuItem.Type значение MenuType
228 Записывает в NewMenuItem.SubMenuLevel значение CurrentSubMenuLevel
230 Записывает в RowHash значение CityHash64WithSeed(reinterpret_cast<const char*>(&NewMenuItem), sizeof(NewMenuItem), RowHash)
232 Вызывает MenuDataList.Add(MoveTemp(NewMenuItem))
234 Обновляет bIsDirty операцией |= с MenuHashes.Num() > CurrentMenuIndex ? MenuHashes[CurrentMenuIndex] != RowHash : true
235 Если (bIsDirty)
237   Если (MenuHashes.Num() > CurrentMenuIndex)
239     Записывает в MenuHashes[CurrentMenuIndex] значение RowHash
240     Записывает в CheckStates[CurrentMenuIndex] значение InOutCurrentState
242   Иначе
244     Вызывает MenuHashes.Add(RowHash)
245     Вызывает CheckStates.Add(InOutCurrentState)
246     Вызывает check(MenuHashes.Num() - 1 == CurrentMenuIndex)
249 Иначе
251   Записывает в bIsActivated значение ActivatedIndices.Contains(CurrentMenuIndex)
253   Объявляет — bool bIsCheckType = MenuType == EMenuType::Check || MenuType == EMenuType::Toggle;
254   Если (bIsActivated && bIsCheckType)
256     Записывает в InOutCurrentState значение CheckStates[CurrentMenuIndex]
258   Иначе
258     Если (bIsCheckType)
260       Записывает в CheckStates[CurrentMenuIndex] значение InOutCurrentState
264 Операция — ++CurrentMenuIndex
266 Возвращает bIsActivated
```

<a id="sym-326669"></a>

## SImContextMenuAnchor::OnMenuItemExecuted

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 269 · function

```
void SImContextMenuAnchor::OnMenuItemExecuted(int32 MenuIndex,bool bIsCheck)
```

AST · строки 269–277

```
271 Вызывает ActivatedIndices.Add(MenuIndex)
273 Если (bIsCheck)
275   Записывает в CheckStates[MenuIndex] значение !CheckStates[MenuIndex]
```

<a id="sym-326670"></a>

## SImContextMenuAnchor::OnGetMenuItemCheckState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 279 · function

```
ECheckBoxState SImContextMenuAnchor::OnGetMenuItemCheckState(int32 MenuIndex)
```

AST · строки 279–282

```
281 Возвращает CheckStates[MenuIndex] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-326671"></a>

## SImContextMenuAnchor::OnGetSubMenuContent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 284 · function

```
TSharedRef<SWidget> SImContextMenuAnchor::OnGetSubMenuContent(int32 SubMenuIndex)
```

Возвращает результат индексирования SubMenuWidgets значением SubMenuIndex. Проверка допустимости индекса внутри оператора [] зависит от типа SubMenuWidgets.

AST · строки 284–289

```
288 Возвращает SubMenuWidgets[SubMenuIndex]
```

<a id="sym-326672"></a>

## SImContextMenuAnchor::BuildMenu_Recursive

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.cpp, строка 291 · function

```
TSharedRef<SWidget> SImContextMenuAnchor::BuildMenu_Recursive(int32 & InOutMenuIndex,int32 MenuLevel)
```

AST · строки 291–376

```
293 Объявляет — int32 NumMenuItems = CurrentMenuIndex;
295 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, false, &FCoreStyle::Get(), false);
297 Объявляет — bool bHasCurrentSection = false;
299 Цикл с условием — while(InOutMenuIndex < NumMenuItems)
301   Объявляет — const FMenuItemData& MenuItemData = MenuDataList[InOutMenuIndex];
303   Если (MenuItemData.SubMenuLevel < MenuLevel)
305     Выходит из ближайшего цикла или switch — break;
308   Объявляет — FStringView MenuText;
309   Объявляет — FStringView ToolTipText;
310   Если (MenuItemData.TextOffset != INDEX_NONE)
312     Записывает в MenuText значение FStringView(&MenuStringList[MenuItemData.TextOffset], MenuItemData.TextSize)
315   Если (MenuItemData.ToolTipOffset != INDEX_NONE)
317     Записывает в ToolTipText значение FStringView(&MenuStringList[MenuItemData.ToolTipOffset], MenuItemData.ToolTipSize)
320   Выбор ветви — switch (MenuItemData.Type)
322     Ветка EMenuType::Button
323     Ветка EMenuType::Check
324     Ветка EMenuType::Toggle
326       Объявляет — bool bIsCheckType = MenuItemData.Type == EMenuType::Check || MenuItemData.Type == EMenuType::Toggle;
328       Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &SImContextMenuAnchor::OnMenuItemExecuted, InOutMenuIndex, bIsCheckType));
330       Объявляет — EUserInterfaceActionType MenuBuilderType = EUserInterfaceActionType::Button;
332       Если (bIsCheckType)
334         Записывает в MenuBuilderType значение MenuItemData.Type == EMenuType::Check ? EUserInterfaceActionType::Check : EUserInterfaceActionType::ToggleButton
335         Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateSP(this, &SImContextMenuAnchor::OnGetMenuItemCheckState, InOutMenuIndex)
338       Вызывает MenuBuilder.AddMenuEntry(FText::FromStringView(MenuText), FText::FromStringView(ToolTipText), FSlateIcon(), Action, NAME_None, MenuBuilderType)
340       Выходит из ближайшего цикла или switch — break;
342     Ветка EMenuType::Separator
343       Вызывает MenuBuilder.AddMenuSeparator()
344       Выходит из ближайшего цикла или switch — break;
345     Ветка EMenuType::Section
346       Если (bHasCurrentSection)
348         Вызывает MenuBuilder.EndSection()
351       Записывает в bHasCurrentSection значение true
352       Вызывает MenuBuilder.BeginSection(NAME_None, FText::FromStringView(MenuText))
353       Выходит из ближайшего цикла или switch — break;
355     Ветка EMenuType::SubMenu
356       Операция — ++InOutMenuIndex
357       Объявляет — TSharedRef<SWidget> SubMenuWidget = BuildMenu_Recursive(InOutMenuIndex, MenuLevel+1);
358       Объявляет — int32 SubMenuIndex = SubMenuWidgets.Add(SubMenuWidget);
359       Вызывает MenuBuilder.AddWrapperSubMenu(FText::FromStringView(MenuText), FText::FromStringView(ToolTipText), FOnGetContent::CreateSP(this, &SImContextMenuAnchor::OnGetSubMenuContent, SubMenuIndex), FSlateIcon())
360       Выходит из ближайшего цикла или switch — break;
364   Если (MenuItemData.Type != EMenuType::SubMenu)
366     Операция — ++InOutMenuIndex
370 Если (bHasCurrentSection)
372   Вызывает MenuBuilder.EndSection()
375 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-326673"></a>

## SImContextMenuAnchor::SLATE_BEGIN_ARGS

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 27 · function

```
SImContextMenuAnchor::SLATE_BEGIN_ARGS(SImContextMenuAnchor)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-326674"></a>

## SImContextMenuAnchor::SLATE_END_ARGS

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 28 · prototype

```
SImContextMenuAnchor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-326675"></a>

## SImContextMenuAnchor::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 32 · prototype

```
int32 SImContextMenuAnchor::GetNumChildren()
```

[Разбор связанной реализации](symbols-0327.md#sym-326652)

<a id="sym-326676"></a>

## SImContextMenuAnchor::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 33 · prototype

```
FSlateIMChild SImContextMenuAnchor::GetChild(int32 Index)
```

[Разбор связанной реализации](symbols-0327.md#sym-326653)

<a id="sym-326677"></a>

## SImContextMenuAnchor::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 35 · function

```
FSlateIMChild SImContextMenuAnchor::GetContainer()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает AsShared()
```

<a id="sym-326678"></a>

## SImContextMenuAnchor::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 40 · prototype

```
void SImContextMenuAnchor::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326654)

<a id="sym-326679"></a>

## SImContextMenuAnchor::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 42 · prototype

```
void SImContextMenuAnchor::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326655)

<a id="sym-326680"></a>

## SImContextMenuAnchor::Begin

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 44 · prototype

```
void SImContextMenuAnchor::Begin()
```

[Разбор связанной реализации](symbols-0327.md#sym-326656)

<a id="sym-326681"></a>

## SImContextMenuAnchor::End

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 45 · prototype

```
void SImContextMenuAnchor::End()
```

[Разбор связанной реализации](symbols-0327.md#sym-326657)

<a id="sym-326682"></a>

## SImContextMenuAnchor::AddMenuButton

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 47 · prototype

```
bool SImContextMenuAnchor::AddMenuButton(const FStringView & RowText,const FStringView & ToolTipText)
```

[Разбор связанной реализации](symbols-0327.md#sym-326658)

<a id="sym-326683"></a>

## SImContextMenuAnchor::AddMenuCheckButton

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 48 · prototype

```
bool SImContextMenuAnchor::AddMenuCheckButton(const FStringView & RowText,bool & InOutCurrentState,const FStringView & ToolTipText)
```

[Разбор связанной реализации](symbols-0327.md#sym-326659)

<a id="sym-326684"></a>

## SImContextMenuAnchor::AddMenuToggleButton

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 49 · prototype

```
bool SImContextMenuAnchor::AddMenuToggleButton(const FStringView & RowText,bool & InOutCurrentState,const FStringView & ToolTipText)
```

[Разбор связанной реализации](symbols-0327.md#sym-326660)

<a id="sym-326685"></a>

## SImContextMenuAnchor::AddMenuSeparator

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 50 · prototype

```
void SImContextMenuAnchor::AddMenuSeparator()
```

[Разбор связанной реализации](symbols-0327.md#sym-326661)

<a id="sym-326686"></a>

## SImContextMenuAnchor::AddMenuSection

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 51 · prototype

```
void SImContextMenuAnchor::AddMenuSection(const FStringView & SectionText)
```

[Разбор связанной реализации](symbols-0327.md#sym-326662)

<a id="sym-326687"></a>

## SImContextMenuAnchor::BeginSubMenu

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 52 · prototype

```
void SImContextMenuAnchor::BeginSubMenu(const FStringView & SectionText)
```

[Разбор связанной реализации](symbols-0327.md#sym-326663)

<a id="sym-326688"></a>

## SImContextMenuAnchor::EndSubMenu

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 53 · prototype

```
void SImContextMenuAnchor::EndSubMenu()
```

[Разбор связанной реализации](symbols-0327.md#sym-326664)

<a id="sym-326689"></a>

## SImContextMenuAnchor::OpenMenu

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 54 · prototype

```
void SImContextMenuAnchor::OpenMenu(const FVector2D & InScreenPosition,const FWidgetPath * InWidgetPath=nullptr)
```

[Разбор связанной реализации](symbols-0327.md#sym-326665)

<a id="sym-326690"></a>

## SImContextMenuAnchor::IsMenuOpen

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 55 · function

```
bool SImContextMenuAnchor::IsMenuOpen() const
```

Возвращает результат OpenedMenu.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает OpenedMenu.IsValid()
```

<a id="sym-326691"></a>

## SImContextMenuAnchor::GetMenuContent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 56 · prototype

```
TSharedRef<SWidget> SImContextMenuAnchor::GetMenuContent() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326666)

<a id="sym-326692"></a>

## SImContextMenuAnchor::OnMouseButtonUp

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 58 · prototype

```
FReply SImContextMenuAnchor::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0327.md#sym-326667)

<a id="sym-326693"></a>

## SImContextMenuAnchor::AddMenuInternal

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 61 · prototype

```
bool SImContextMenuAnchor::AddMenuInternal(const FStringView & RowText,const FStringView & ToolTipText,bool & InOutCurrentState,EMenuType MenuType)
```

[Разбор связанной реализации](symbols-0327.md#sym-326668)

<a id="sym-326694"></a>

## SImContextMenuAnchor::OnMenuItemExecuted

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 62 · prototype

```
void SImContextMenuAnchor::OnMenuItemExecuted(int32 MenuIndex,bool bIsCheck)
```

[Разбор связанной реализации](symbols-0327.md#sym-326669)

<a id="sym-326695"></a>

## SImContextMenuAnchor::OnGetMenuItemCheckState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 63 · prototype

```
ECheckBoxState SImContextMenuAnchor::OnGetMenuItemCheckState(int32 MenuIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326670)

<a id="sym-326696"></a>

## SImContextMenuAnchor::OnGetSubMenuContent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 65 · prototype

```
TSharedRef<SWidget> SImContextMenuAnchor::OnGetSubMenuContent(int32 SubMenuIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326671)

Комментарий исходника

```
void OnGetSubMenuContent(FMenuBuilder& MenuBuilder, int32 SubMenuIndex);
```

<a id="sym-326697"></a>

## SImContextMenuAnchor::BuildMenu_Recursive

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImContextMenuAnchor.h, строка 66 · prototype

```
TSharedRef<SWidget> SImContextMenuAnchor::BuildMenu_Recursive(int32 & InOutMenuIndex,int32 MenuLevel)
```

[Разбор связанной реализации](symbols-0327.md#sym-326672)

<a id="sym-326698"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.cpp, строка 8 · function

```
SLATE_IMPLEMENT_WIDGET(SImPopUp)
```

Границы Ctags · строки 8–12

```
11 Пустое тело функции.
```

<a id="sym-326699"></a>

## SImPopUp::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.cpp, строка 14 · function

```
void SImPopUp::Construct(const FArguments & InArgs)
```

AST · строки 14–24

```
16 Записывает в ChildBox значение SNew(SBox) [ InArgs._Content.Widget ]
21 Вызывает SMenuAnchor::Construct(FArguments(InArgs) .UseApplicationMenuStack(false) .MenuContent(ChildBox.ToSharedRef()))
```

<a id="sym-326700"></a>

## SImPopUp::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.cpp, строка 26 · function

```
int32 SImPopUp::GetNumChildren()
```

AST · строки 26–36

```
28 Если (ChildBox.IsValid() && ChildBox->GetChildren() && ChildBox->GetChildren()->Num() > 0)
30   Объявляет — TSharedRef<SWidget> ChildWidget = ChildBox->GetChildren()->GetChildAt(0);
32   Возвращает (ChildWidget == SNullWidget::NullWidget) ? 0 : 1
35 Возвращает 0
```

<a id="sym-326701"></a>

## SImPopUp::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.cpp, строка 38 · function

```
FSlateIMChild SImPopUp::GetChild(int32 Index)
```

AST · строки 38–46

```
40 Если (ChildBox.IsValid() && ChildBox->GetChildren())
42   Возвращает ChildBox->GetChildren()->GetChildAt(Index)
45 Возвращает nullptr
```

<a id="sym-326702"></a>

## SImPopUp::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.cpp, строка 48 · function

```
void SImPopUp::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

AST · строки 48–62

```
50 Объявляет — TSharedPtr<SWidget> ChildWidget = Child.GetWidget();
51 Если (ensureMsgf(ChildWidget, TEXT("Invalid child in SlateIM Popup")))
53   Вызывает ChildBox->SetPadding(AlignmentData.Padding)
54   Вызывает ChildBox->SetHAlign(AlignmentData.HorizontalAlignment)
55   Вызывает ChildBox->SetVAlign(AlignmentData.VerticalAlignment)
56   Вызывает ChildBox->SetMinDesiredWidth(AlignmentData.MinWidth > 0 ? AlignmentData.MinWidth : FOptionalSize())
57   Вызывает ChildBox->SetMinDesiredHeight(AlignmentData.MinHeight > 0 ? AlignmentData.MinHeight : FOptionalSize())
58   Вызывает ChildBox->SetMaxDesiredWidth(AlignmentData.MaxWidth > 0 ? AlignmentData.MaxWidth : FOptionalSize())
59   Вызывает ChildBox->SetMaxDesiredHeight(AlignmentData.MaxHeight > 0 ? AlignmentData.MaxHeight : FOptionalSize())
60   Вызывает ChildBox->SetContent(ChildWidget.ToSharedRef())
```

<a id="sym-326703"></a>

## SImPopUp::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.cpp, строка 64 · function

```
void SImPopUp::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

AST · строки 64–70

```
66 Если (ChildBox.IsValid())
68   Вызывает ChildBox->SetContent(SNullWidget::NullWidget)
```

<a id="sym-326704"></a>

## SImPopUp::ComputeDesiredSize

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.cpp, строка 72 · function

```
FVector2D SImPopUp::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 72–75

```
74 Возвращает FVector2D::ZeroVector
```

<a id="sym-326705"></a>

## SImPopUp::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.h, строка 18 · prototype

```
UE_API void SImPopUp::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0327.md#sym-326699)

<a id="sym-326706"></a>

## SImPopUp::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.h, строка 20 · prototype

```
UE_API int32 SImPopUp::GetNumChildren()
```

[Разбор связанной реализации](symbols-0327.md#sym-326700)

<a id="sym-326707"></a>

## SImPopUp::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.h, строка 21 · prototype

```
UE_API FSlateIMChild SImPopUp::GetChild(int32 Index)
```

[Разбор связанной реализации](symbols-0327.md#sym-326701)

<a id="sym-326708"></a>

## SImPopUp::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.h, строка 22 · prototype

```
UE_API void SImPopUp::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326702)

<a id="sym-326709"></a>

## SImPopUp::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.h, строка 24 · function

```
FSlateIMChild SImPopUp::GetContainer()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает AsShared()
```

<a id="sym-326710"></a>

## SImPopUp::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.h, строка 29 · prototype

```
UE_API void SImPopUp::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326703)

<a id="sym-326711"></a>

## SImPopUp::ComputeDesiredSize

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImPopUp.h, строка 31 · prototype

```
UE_API FVector2D SImPopUp::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326704)

<a id="sym-326712"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImScrollBox.cpp, строка 7 · function

```
SLATE_IMPLEMENT_WIDGET(SImScrollBox)
```

Границы Ctags · строки 7–11

```
10 Пустое тело функции.
```

<a id="sym-326713"></a>

## SImScrollBox::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImScrollBox.cpp, строка 13 · function

```
int32 SImScrollBox::GetNumChildren()
```

AST · строки 13–16

```
15 Возвращает ScrollPanel->GetChildren()->Num()
```

<a id="sym-326714"></a>

## SImScrollBox::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImScrollBox.cpp, строка 18 · function

```
FSlateIMChild SImScrollBox::GetChild(int32 Index)
```

AST · строки 18–34

```
20 Если (Index >= 0 && Index < GetNumChildren())
22   Объявляет — TSharedRef<SWidget> Child = ScrollPanel->GetChildren()->GetChildAt(Index);
24   Если (Child->GetWidgetClass().GetWidgetType() == SBox::StaticWidgetClass().GetWidgetType())
26     Объявляет — TSharedRef<SBox> SlotBox = StaticCastSharedRef<SBox>(Child);
27     Записывает в Child значение (SlotBox->GetChildren() && SlotBox->GetChildren()->Num() > 0) ? SlotBox->GetChildren()->GetChildAt(0) : SNullWidget::NullWidget
30   Возвращает Child
33 Возвращает nullptr
```

<a id="sym-326715"></a>

## SImScrollBox::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImScrollBox.cpp, строка 36 · function

```
void SImScrollBox::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

AST · строки 36–84

```
38 Объявляет — SScrollBox::FSlot* Slot = nullptr;
40 Если (IsValidSlotIndex(Index))
42   Записывает в Slot значение &GetSlot(Index)
44 Иначе
46   Вызывает AddSlot().Expose(Slot)
49 Если (AlignmentData.bAutoSize)
51   Вызывает Slot->SetSizeToAuto()
53 Иначе
55   Вызывает Slot->SetSizeToStretchContent(1.0f)
58 Вызывает Slot->SetPadding(AlignmentData.Padding)
59 Вызывает Slot->SetHorizontalAlignment(AlignmentData.HorizontalAlignment)
60 Вызывает Slot->SetVerticalAlignment(AlignmentData.VerticalAlignment)
61 Если (Slot->GetWidget()->GetWidgetClass().GetWidgetType() != SBox::StaticWidgetClass().GetWidgetType())
63   Операция — (*Slot) [ SNew(SBox) .MinDesiredWidth(AlignmentData.MinWidth > 0 ? AlignmentData.MinWidth : FOptionalSize()) .MinDesiredHeight(AlignmentData.MinHeight > 0 ? AlignmentData.MinHeight : FOptionalSize()) .MaxDesiredWidth(AlignmentData.MaxWidth > 0 ? AlignmentData.MaxWidth : FOptionalSize()) .MaxDesiredHeight(AlignmentData.MaxHeight > 0 ? AlignmentData.MaxHeight : FOptionalSize()) [ Child.GetWidgetRef() ] ]
75 Иначе
77   Объявляет — TSharedRef<SBox> SlotBox = StaticCastSharedRef<SBox>(Slot->GetWidget());
78   Вызывает SlotBox->SetMinDesiredWidth(AlignmentData.MinWidth > 0 ? AlignmentData.MinWidth : FOptionalSize())
79   Вызывает SlotBox->SetMinDesiredHeight(AlignmentData.MinHeight > 0 ? AlignmentData.MinHeight : FOptionalSize())
80   Вызывает SlotBox->SetMaxDesiredWidth(AlignmentData.MaxWidth > 0 ? AlignmentData.MaxWidth : FOptionalSize())
81   Вызывает SlotBox->SetMaxDesiredHeight(AlignmentData.MaxHeight > 0 ? AlignmentData.MaxHeight : FOptionalSize())
82   Вызывает SlotBox->SetContent(Child.GetWidgetRef())
```

<a id="sym-326716"></a>

## SImScrollBox::IsValidSlotIndex

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImScrollBox.h, строка 14 · function

```
bool SImScrollBox::IsValidSlotIndex(int32 Index) const
```

Возвращает результат ScrollPanel->Children.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает ScrollPanel->Children.IsValidIndex(Index)
```

<a id="sym-326717"></a>

## SImScrollBox::SetOnUserScrolled

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImScrollBox.h, строка 19 · function

```
void SImScrollBox::SetOnUserScrolled(const FOnUserScrolled & InHandler)
```

Выполняет присваивание OnUserScrolled из InHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в OnUserScrolled значение InHandler
```

<a id="sym-326718"></a>

## SImScrollBox::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImScrollBox.h, строка 24 · prototype

```
int32 SImScrollBox::GetNumChildren()
```

[Разбор связанной реализации](symbols-0327.md#sym-326713)

<a id="sym-326719"></a>

## SImScrollBox::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImScrollBox.h, строка 25 · prototype

```
FSlateIMChild SImScrollBox::GetChild(int32 Index)
```

[Разбор связанной реализации](symbols-0327.md#sym-326714)

<a id="sym-326720"></a>

## SImScrollBox::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImScrollBox.h, строка 27 · function

```
FSlateIMChild SImScrollBox::GetContainer()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает AsShared()
```

<a id="sym-326721"></a>

## SImScrollBox::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImScrollBox.h, строка 32 · function

```
void SImScrollBox::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

AST · строки 32–38

```
34 Цикл — for (int32 IndexToRemove = GetNumChildren() - 1; IndexToRemove > LastUsedChildIndex; --IndexToRemove)
36   Вызывает ScrollPanel->Children.RemoveAt(IndexToRemove)
```

<a id="sym-326722"></a>

## SImScrollBox::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImScrollBox.h, строка 40 · prototype

```
void SImScrollBox::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326715)

<a id="sym-326723"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImStackBox.cpp, строка 8 · function

```
SLATE_IMPLEMENT_WIDGET(SImStackBox)
```

Границы Ctags · строки 8–12

```
11 Пустое тело функции.
```

<a id="sym-326724"></a>

## SImStackBox::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImStackBox.cpp, строка 14 · function

```
int32 SImStackBox::GetNumChildren()
```

AST · строки 14–17

```
16 Возвращает GetChildren()->Num()
```

<a id="sym-326725"></a>

## SImStackBox::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImStackBox.cpp, строка 19 · function

```
FSlateIMChild SImStackBox::GetChild(int32 Index)
```

AST · строки 19–35

```
21 Если (Index >= 0 && Index < GetNumChildren())
23   Объявляет — TSharedRef<SWidget> Child = GetChildren()->GetChildAt(Index);
25   Если (Child->GetWidgetClass().GetWidgetType() == SBox::StaticWidgetClass().GetWidgetType())
27     Объявляет — TSharedRef<SBox> SlotBox = StaticCastSharedRef<SBox>(Child);
28     Записывает в Child значение (SlotBox->GetChildren() && SlotBox->GetChildren()->Num() > 0) ? SlotBox->GetChildren()->GetChildAt(0) : SNullWidget::NullWidget
31   Возвращает Child
34 Возвращает nullptr
```

<a id="sym-326726"></a>

## SImStackBox::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImStackBox.cpp, строка 37 · function

```
void SImStackBox::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

AST · строки 37–43

```
39 Цикл — for (int32 IndexToRemove = GetChildren()->Num() - 1; IndexToRemove > LastUsedChildIndex; --IndexToRemove)
41   Вызывает RemoveSlot(GetChildren()->GetChildAt(IndexToRemove))
```

<a id="sym-326727"></a>

## SImStackBox::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImStackBox.cpp, строка 45 · function

```
void SImStackBox::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

AST · строки 45–93

```
47 Объявляет — SStackBox::FSlot* Slot = nullptr;
49 Если (IsValidSlotIndex(Index))
51   Записывает в Slot значение &GetSlot(Index)
53 Иначе
55   Вызывает AddSlot().Expose(Slot)
58 Если (AlignmentData.bAutoSize)
60   Вызывает Slot->SetSizeToAuto()
62 Иначе
64   Вызывает Slot->SetSizeToStretchContent(1.0f)
67 Вызывает Slot->SetHorizontalAlignment(AlignmentData.HorizontalAlignment)
68 Вызывает Slot->SetVerticalAlignment(AlignmentData.VerticalAlignment)
69 Вызывает Slot->SetPadding(AlignmentData.Padding)
70 Если (Slot->GetWidget()->GetWidgetClass().GetWidgetType() != SBox::StaticWidgetClass().GetWidgetType())
72   Операция — (*Slot) [ SNew(SBox) .MinDesiredWidth(AlignmentData.MinWidth > 0 ? AlignmentData.MinWidth : FOptionalSize()) .MinDesiredHeight(AlignmentData.MinHeight > 0 ? AlignmentData.MinHeight : FOptionalSize()) .MaxDesiredWidth(AlignmentData.MaxWidth > 0 ? AlignmentData.MaxWidth : FOptionalSize()) .MaxDesiredHeight(AlignmentData.MaxHeight > 0 ? AlignmentData.MaxHeight : FOptionalSize()) [ Child.GetWidgetRef() ] ]
84 Иначе
86   Объявляет — TSharedRef<SBox> SlotBox = StaticCastSharedRef<SBox>(Slot->GetWidget());
87   Вызывает SlotBox->SetMinDesiredWidth(AlignmentData.MinWidth > 0 ? AlignmentData.MinWidth : FOptionalSize())
88   Вызывает SlotBox->SetMinDesiredHeight(AlignmentData.MinHeight > 0 ? AlignmentData.MinHeight : FOptionalSize())
89   Вызывает SlotBox->SetMaxDesiredWidth(AlignmentData.MaxWidth > 0 ? AlignmentData.MaxWidth : FOptionalSize())
90   Вызывает SlotBox->SetMaxDesiredHeight(AlignmentData.MaxHeight > 0 ? AlignmentData.MaxHeight : FOptionalSize())
91   Вызывает SlotBox->SetContent(Child.GetWidgetRef())
```

<a id="sym-326728"></a>

## SImStackBox::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImStackBox.h, строка 14 · prototype

```
int32 SImStackBox::GetNumChildren()
```

[Разбор связанной реализации](symbols-0327.md#sym-326724)

<a id="sym-326729"></a>

## SImStackBox::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImStackBox.h, строка 15 · prototype

```
FSlateIMChild SImStackBox::GetChild(int32 Index)
```

[Разбор связанной реализации](symbols-0327.md#sym-326725)

<a id="sym-326730"></a>

## SImStackBox::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImStackBox.h, строка 17 · function

```
FSlateIMChild SImStackBox::GetContainer()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает AsShared()
```

<a id="sym-326731"></a>

## SImStackBox::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImStackBox.h, строка 22 · prototype

```
void SImStackBox::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326726)

<a id="sym-326732"></a>

## SImStackBox::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImStackBox.h, строка 24 · prototype

```
void SImStackBox::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326727)

<a id="sym-326733"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.cpp, строка 8 · function

```
SLATE_IMPLEMENT_WIDGET(SImTab)
```

Границы Ctags · строки 8–12

```
11 Пустое тело функции.
```

<a id="sym-326734"></a>

## SImTab::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.cpp, строка 14 · function

```
int32 SImTab::GetNumChildren()
```

AST · строки 14–22

```
16 Если (Container)
18   Возвращает Container->GetNumChildren()
21 Возвращает GetChildren()->Num()
```

<a id="sym-326735"></a>

## SImTab::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.cpp, строка 24 · function

```
FSlateIMChild SImTab::GetChild(int32 Index)
```

AST · строки 24–37

```
26 Если (Container)
28   Возвращает Container->GetChild(Index)
31 Если (Index >= 0 && Index < GetChildren()->Num())
33   Возвращает GetChildren()->GetChildAt(Index)
36 Возвращает nullptr
```

<a id="sym-326736"></a>

## SImTab::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.cpp, строка 39 · function

```
void SImTab::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

AST · строки 39–50

```
41 Если (!Container)
43   Записывает в Container значение SNew(SImStackBox) .Orientation(Orient_Vertical)
46   Вызывает SetContent(Container.ToSharedRef())
49 Вызывает Container->UpdateChild(Child, Index, AlignmentData)
```

<a id="sym-326737"></a>

## SImTab::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.cpp, строка 52 · function

```
void SImTab::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

AST · строки 52–58

```
54 Если (Container)
56   Вызывает Container->RemoveUnusedChildren(LastUsedChildIndex)
```

<a id="sym-326738"></a>

## SImTab::ForceCloseTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.cpp, строка 60 · function

```
void SImTab::ForceCloseTab()
```

AST · строки 60–64

```
62 Записывает в bCanEverClose значение true
63 Вызывает RequestCloseTab()
```

<a id="sym-326739"></a>

## SImTab::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.h, строка 18 · prototype

```
UE_API int32 SImTab::GetNumChildren()
```

[Разбор связанной реализации](symbols-0327.md#sym-326734)

<a id="sym-326740"></a>

## SImTab::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.h, строка 19 · prototype

```
UE_API FSlateIMChild SImTab::GetChild(int32 Index)
```

[Разбор связанной реализации](symbols-0327.md#sym-326735)

<a id="sym-326741"></a>

## SImTab::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.h, строка 20 · prototype

```
UE_API void SImTab::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326736)

<a id="sym-326742"></a>

## SImTab::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.h, строка 21 · prototype

```
UE_API void SImTab::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326737)

<a id="sym-326743"></a>

## SImTab::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.h, строка 23 · function

```
FSlateIMChild SImTab::GetContainer()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает AsShared()
```

<a id="sym-326744"></a>

## SImTab::ForceCloseTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.h, строка 28 · prototype

```
UE_API void SImTab::ForceCloseTab()
```

[Разбор связанной реализации](symbols-0327.md#sym-326738)

<a id="sym-326745"></a>

## SImTab::IsDrawerOpen

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.h, строка 30 · function

```
bool SImTab::IsDrawerOpen() const
```

AST · строки 30–33

```
32 Возвращает bDrawerOpen
```

<a id="sym-326746"></a>

## SImTab::OnDrawerOpened

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.h, строка 35 · function

```
void SImTab::OnDrawerOpened()
```

Выполняет присваивание bDrawerOpen из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в bDrawerOpen значение true
```

<a id="sym-326747"></a>

## SImTab::OnDrawerClosed

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTab.h, строка 40 · function

```
void SImTab::OnDrawerClosed()
```

Выполняет присваивание bDrawerOpen из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в bDrawerOpen значение false
```

<a id="sym-326748"></a>

## FSlateImTabStack::DoesContainTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 16 · function

```
bool FSlateImTabStack::DoesContainTab(const FName & TabId) const
```

AST · строки 16–22

```
18 Возвращает Tabs.ContainsByPredicate([TabId](const FTabManager::FTab& Tab) { return Tab.TabId.TabType == TabId; })
```

<a id="sym-326749"></a>

## FSlateImTabStack::DoesContainTab::__anon8968959c0102

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 19 · function

```
FSlateImTabStack::DoesContainTab::__anon8968959c0102(const FTabManager::FTab& Tab)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [TabId]
20 Возвращает Tab.TabId.TabType == TabId
```

<a id="sym-326750"></a>

## FSlateImTabStack::SetForegroundTabIfUnset

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 24 · function

```
void FSlateImTabStack::SetForegroundTabIfUnset(const FName & TabId)
```

AST · строки 24–30

```
26 Если (ForegroundTabId.TabType.IsNone())
28   Вызывает SetForegroundTab(TabId)
```

<a id="sym-326751"></a>

## FSlateImTabStack::IsTabForegrounded

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 32 · function

```
bool FSlateImTabStack::IsTabForegrounded(const FName & TabId) const
```

Результат определяет оператор == для левого операнда ForegroundTabId.TabType и правого операнда TabId.

AST · строки 32–35

```
34 Возвращает ForegroundTabId.TabType == TabId
```

<a id="sym-326752"></a>

## FSlateImTabSplitter::GetChildAsStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 41 · function

```
TSharedPtr<FTabManager::FStack> FSlateImTabSplitter::GetChildAsStack(int32 ChildIndex) const
```

AST · строки 41–49

```
43 Если (ChildNodes.IsValidIndex(ChildIndex))
45   Возвращает ChildNodes[ChildIndex]->AsStack()
48 Возвращает nullptr
```

<a id="sym-326753"></a>

## FSlateImTabSplitter::GetChildAsSplitter

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 51 · function

```
TSharedPtr<FTabManager::FSplitter> FSlateImTabSplitter::GetChildAsSplitter(int32 ChildIndex) const
```

AST · строки 51–59

```
53 Если (ChildNodes.IsValidIndex(ChildIndex))
55   Возвращает ChildNodes[ChildIndex]->AsSplitter()
58 Возвращает nullptr
```

<a id="sym-326754"></a>

## FSlateImTabSplitter::IsTabForegrounded

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 61 · function

```
bool FSlateImTabSplitter::IsTabForegrounded(const FName & TabId) const
```

AST · строки 61–82

```
63 Перебор — for (const TSharedRef<FTabManager::FLayoutNode>& ChildNode : ChildNodes)
65   Если (const TSharedPtr<FSlateImTabSplitter>& ChildSplitter = StaticCastSharedPtr<FSlateImTabSplitter>(ChildNode->AsSplitter()))
67     Если (ChildSplitter->IsTabForegrounded(TabId))
69       Возвращает true
72   Иначе
72     Если (const TSharedPtr<FSlateImTabStack>& ChildStack = StaticCastSharedPtr<FSlateImTabStack>(ChildNode->AsStack()))
74       Если (ChildStack->IsTabForegrounded(TabId))
76         Возвращает true
81 Возвращает false
```

<a id="sym-326755"></a>

## FSlateImTabSplitter::SplitAt

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 84 · function

```
bool FSlateImTabSplitter::SplitAt(int32 Index,TSharedRef<FLayoutNode> InNode)
```

AST · строки 84–93

```
86 Если (!ChildNodes.IsValidIndex(Index) || ChildNodes[Index] != InNode)
88   Вызывает ChildNodes.Insert(InNode, FMath::Min(Index, ChildNodes.Num()))
89   Возвращает true
92 Возвращает false
```

<a id="sym-326756"></a>

## FSlateImTabSplitter::RemoveChildAt

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 95 · function

```
void FSlateImTabSplitter::RemoveChildAt(int32 Index)
```

AST · строки 95–101

```
97 Если (ChildNodes.IsValidIndex(Index))
99   Вызывает ChildNodes.RemoveAt(Index)
```

<a id="sym-326757"></a>

## FSlateImTabSplitter::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 103 · function

```
bool FSlateImTabSplitter::RemoveUnusedChildren(int32 StartingIndex)
```

AST · строки 103–112

```
105 Если (ChildNodes.Num() > StartingIndex)
107   Вызывает ChildNodes.SetNumUninitialized(StartingIndex, EAllowShrinking::No)
108   Возвращает true
111 Возвращает false
```

<a id="sym-326758"></a>

## FSlateImTabLayout::IsTabForegrounded

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 118 · function

```
bool FSlateImTabLayout::IsTabForegrounded(const FName & TabId) const
```

AST · строки 118–129

```
120 Перебор — for (const TSharedRef<FTabManager::FArea>& Area : Areas)
122   Если (StaticCastSharedPtr<FSlateImTabSplitter>(Area->AsSplitter())->IsTabForegrounded(TabId))
124     Возвращает true
128 Возвращает false
```

<a id="sym-326759"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 132 · function

```
SLATE_IMPLEMENT_WIDGET(SImTabGroup)
```

Границы Ctags · строки 132–136

```
135 Пустое тело функции.
```

<a id="sym-326760"></a>

## SImTabGroup::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 138 · function

```
void SImTabGroup::Construct(const FArguments & InArgs)
```

AST · строки 138–160

```
140 Записывает в TabGroupId значение InArgs._TabGroupId
142 Если (TSharedPtr<SDockTab> ParentTab = SlateIM::FSlateIMManager::Get().FindMostRecentContainer<SImTab>())
144   Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(ParentTab.ToSharedRef())
146 Иначе
146   Если (SlateIM::FSlateIMManager::Get().HasCurrentRoot() && SlateIM::FSlateIMManager::Get().GetCurrentRoot().RootWidget.IsValid())
149     Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(SlateIM::FSlateIMManager::Get().GetCurrentRoot().RootWidget->GetRootTab())
151   Иначе
153     Вызывает ensureAlwaysMsgf(false, TEXT("Missing root widget when creating a tab. Are you missing a Begin Root?"))
154     Завершает вызов без значения
157 Объявляет — const TSharedRef<FTabManager::FArea> PrimaryArea = TabManager->NewPrimaryArea();
158 Вызывает WorkingLayoutNodeStack.Emplace(FImTabLayoutNode{ PrimaryArea })
159 Записывает в TabLayout значение FTabManager::NewLayout(TabGroupId)->AddArea(PrimaryArea)
```

<a id="sym-326761"></a>

## SImTabGroup::~SImTabGroup

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 162 · function

```
SImTabGroup::~SImTabGroup()
```

AST · строки 162–172

```
165 Перебор — for (const FImTab& Tab : Tabs)
167   Если (Tab.TabWidget.IsValid())
169     Вызывает Tab.TabWidget->ForceCloseTab()
```

<a id="sym-326762"></a>

## SImTabGroup::BeginTabGroupUpdates

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 174 · function

```
void SImTabGroup::BeginTabGroupUpdates()
```

AST · строки 174–179

```
176 Вызывает checkf(WorkingLayoutNodeStack.Num() == 1, TEXT("The Tab Group's WorkingLayoutNodeStack should have exactly 1 entry. Are your Begin and End function calls mismatched?"))
177 Вызывает WorkingLayoutNodeStack.SetNumUninitialized(1, EAllowShrinking::No)
178 Записывает в WorkingLayoutNodeStack[0].CurrentChildIndex значение 0
```

<a id="sym-326763"></a>

## SImTabGroup::FinalizeTabGroup

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 181 · function

```
void SImTabGroup::FinalizeTabGroup()
```

AST · строки 181–201

```
183 Если (!bIsLayoutUpToDate)
185   Вызывает check(TabLayout.IsValid())
186   Записывает в bIsLayoutUpToDate значение true
188   Объявляет — TSharedPtr<SWindow> TabWindow;
189   Объявляет — const TSharedPtr<ISlateIMRoot>& RootWidget = SlateIM::FSlateIMManager::Get().GetCurrentRoot().RootWidget;
190   Если (RootWidget.IsValid() && RootWidget->IsA<FSlateIMWindowRoot>())
192     Записывает в TabWindow значение StaticCastSharedPtr<FSlateIMWindowRoot>(RootWidget)->GetWindow()
196   Операция — ChildSlot [ TabManager->RestoreFrom(TabLayout.ToSharedRef(), TabWindow).ToSharedRef() ]
```

<a id="sym-326764"></a>

## SImTabGroup::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 203 · function

```
int32 SImTabGroup::GetNumChildren()
```

Возвращает результат Tabs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает Tabs.Num()
```

<a id="sym-326765"></a>

## SImTabGroup::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 208 · function

```
FSlateIMChild SImTabGroup::GetChild(int32 Index)
```

AST · строки 208–211

```
210 Возвращает (Tabs.IsValidIndex(Index) && Tabs[Index].TabWidget.IsValid()) ? FSlateIMChild(Tabs[Index].TabWidget.ToSharedRef()) : FSlateIMChild()
```

<a id="sym-326766"></a>

## SImTabGroup::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 213 · function

```
void SImTabGroup::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

AST · строки 213–266

```
215 Объявляет — TSharedPtr<SImTab> TabWidget = Child.GetWidget<SImTab>();
216 Если (!ensureMsgf(TabWidget.IsValid(), TEXT("Attempting to add a non-tab widget to a Tab Group, only Tabs can be added to Tab Groups")))
218   Завершает вызов без значения
221 Если (!ensureMsgf(!WorkingLayoutNodeStack.IsEmpty(), TEXT("The Tab Group's WorkingLayoutNodeStack should not be empty. Are your Begin and End function calls mismatched?")))
223   Завершает вызов без значения
226 Объявляет — const TSharedPtr<FSlateImTabStack> Stack = StaticCastSharedPtr<FSlateImTabStack>(WorkingLayoutNodeStack.Last().Node->AsStack());
227 Если (!ensureMsgf(Stack.IsValid(), TEXT("Cannot add a tab without a Tab Stack. Are your Begin and End function calls mismatched?")))
229   Завершает вызов без значения
232 Если (!Stack->DoesContainTab(TabWidget->TabId))
234   Вызывает Stack->AddTab(TabWidget->TabId, ETabState::OpenedTab)
235   Вызывает Stack->SetForegroundTabIfUnset(TabWidget->TabId)
236   Записывает в bIsLayoutUpToDate значение false
239 Если (!Tabs.IsValidIndex(Index))
241   Вызывает Tabs.SetNum(Index + 1)
242   Записывает в bIsLayoutUpToDate значение false
245 Если (Tabs[Index].TabId != TabWidget->TabId)
247   Записывает в Tabs[Index].TabId значение TabWidget->TabId
248   Записывает в bIsLayoutUpToDate значение false
251 Если (Tabs[Index].TabWidget != TabWidget)
253   Записывает в Tabs[Index].TabWidget значение TabWidget
254   Записывает в bIsLayoutUpToDate значение false
257 Вызывает check(TabManager.IsValid())
258 Если (!TabManager->HasTabSpawner(TabWidget->TabId))
260   Объявляет — FTabSpawnerEntry& Spawner = TabManager->RegisterTabSpawner(TabWidget->TabId, FOnSpawnTab::CreateSP(this, &SImTabGroup::SpawnTab));
261   Вызывает Spawner.SetReuseTabMethod(FOnFindTabToReuse::CreateSP(this, &SImTabGroup::ReuseTab))
262   Вызывает Spawner.SetDisplayName(TabWidget->TabTitle)
263   Вызывает Spawner.SetIcon(TabWidget->TabIcon)
264   Записывает в bIsLayoutUpToDate значение false
```

<a id="sym-326767"></a>

## SImTabGroup::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 268 · function

```
void SImTabGroup::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

AST · строки 268–278

```
270 Вызывает check(TabManager.IsValid())
271 Цикл — for (int32 ChildIndex = LastUsedChildIndex + 1; ChildIndex < Tabs.Num(); ++ChildIndex)
273   Вызывает TabManager->UnregisterTabSpawner(Tabs[ChildIndex].TabId)
274   Записывает в bIsLayoutUpToDate значение false
277 Вызывает Tabs.SetNum(LastUsedChildIndex + 1)
```

<a id="sym-326768"></a>

## SImTabGroup::GetTabGroupId

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 280 · function

```
FName SImTabGroup::GetTabGroupId() const
```

AST · строки 280–283

```
282 Возвращает TabLayout.IsValid() ? TabLayout->GetLayoutName() : NAME_None
```

<a id="sym-326769"></a>

## SImTabGroup::IsTabForegrounded

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 285 · function

```
bool SImTabGroup::IsTabForegrounded(const FName & TabId) const
```

AST · строки 285–310

```
288 Если (!bIsLayoutUpToDate)
290   Вызывает check(TabLayout.IsValid())
291   Возвращает StaticCastSharedPtr<FSlateImTabLayout>(TabLayout)->IsTabForegrounded(TabId)
293 Иначе
295   Перебор — for (const FImTab& Tab : Tabs)
297     Если (Tab.TabWidget.IsValid() && Tab.TabId == TabId)
299       Если (Tab.TabWidget->IsForeground())
301         Возвращает true
304       Возвращает (Tab.TabWidget->IsInSidebar() && Tab.TabWidget->IsDrawerOpen())
309 Возвращает false
```

<a id="sym-326770"></a>

## SImTabGroup::SetSizeCoefficient

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 312 · function

```
void SImTabGroup::SetSizeCoefficient(float SizeCoefficient)
```

Выполняет присваивание CurrentSizeCoefficient из SizeCoefficient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 312–315

```
314 Записывает в CurrentSizeCoefficient значение SizeCoefficient
```

<a id="sym-326771"></a>

## SImTabGroup::BeginTabSplitter

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 317 · function

```
void SImTabGroup::BeginTabSplitter(EOrientation Orientation)
```

AST · строки 317–347

```
319 Объявляет — TSharedRef<FTabManager::FSplitter> TabSplitter = [this, Orientation]() { checkf(!WorkingLayoutNodeStack.IsEmpty(), TEXT("The Tab Group's WorkingLayoutNodeStack should not be empty. Are your Begin and End function calls mismatched?")); FImTabLayoutNode& ParentNode = WorkingLayoutNodeStack.Last(); TSharedPtr<FSlateImTabSplitter> ParentSplitter = StaticCastSharedPtr<FSlateImTabSplitter>(ParentNode.Node->AsSplitter()); checkf(ParentSplitter.IsValid(), TEXT("Tab Splitters can only be added to the Tab Group or other Tab Splitters. Are your Begin and End function calls mismatched?")); if (TSharedPtr<FTabManager::FSplitter> ExistingSplitter = ParentSplitter->GetChildAsSplitter(ParentNode.CurrentChildIndex)) { if (ExistingSplitter->GetOrientation() != Orientation) { bIsLayoutUpToDate = false; ExistingSplitter->SetOrientation(Orientation); } return ExistingSplitter.ToSharedRef(); } ParentSplitter->RemoveChildAt(ParentNode.CurrentChildIndex); bIsLayoutUpToDate = false; TSharedRef<FTabManager::FSplitter> TabSplitter = FTabManager::NewSplitter() ->SetSizeCoefficient(CurrentSizeCoefficient) ->SetOrientation(Orientation); return TabSplitter; }();
345 Записывает в CurrentSizeCoefficient значение 1.f
346 Вызывает WorkingLayoutNodeStack.Emplace(FImTabLayoutNode{ TabSplitter })
```

<a id="sym-326772"></a>

## SImTabGroup::BeginTabSplitter::__anon8968959c0202

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 320 · function

```
SImTabGroup::BeginTabSplitter::__anon8968959c0202()
```

Лямбда AST · строки 320–342

```
319 Захват лямбды — [this, Orientation]
321 Вызывает checkf(!WorkingLayoutNodeStack.IsEmpty(), TEXT("The Tab Group's WorkingLayoutNodeStack should not be empty. Are your Begin and End function calls mismatched?"))
322 Объявляет — FImTabLayoutNode& ParentNode = WorkingLayoutNodeStack.Last();
323 Объявляет — TSharedPtr<FSlateImTabSplitter> ParentSplitter = StaticCastSharedPtr<FSlateImTabSplitter>(ParentNode.Node->AsSplitter());
324 Вызывает checkf(ParentSplitter.IsValid(), TEXT("Tab Splitters can only be added to the Tab Group or other Tab Splitters. Are your Begin and End function calls mismatched?"))
326 Если (TSharedPtr<FTabManager::FSplitter> ExistingSplitter = ParentSplitter->GetChildAsSplitter(ParentNode.CurrentChildIndex))
328   Если (ExistingSplitter->GetOrientation() != Orientation)
330     Записывает в bIsLayoutUpToDate значение false
331     Вызывает ExistingSplitter->SetOrientation(Orientation)
333   Возвращает ExistingSplitter.ToSharedRef()
336 Вызывает ParentSplitter->RemoveChildAt(ParentNode.CurrentChildIndex)
337 Записывает в bIsLayoutUpToDate значение false
338 Объявляет — TSharedRef<FTabManager::FSplitter> TabSplitter = FTabManager::NewSplitter() ->SetSizeCoefficient(CurrentSizeCoefficient) ->SetOrientation(Orientation);
341 Возвращает TabSplitter
```

<a id="sym-326773"></a>

## SImTabGroup::BeginTabStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 349 · function

```
void SImTabGroup::BeginTabStack()
```

AST · строки 349–374

```
351 Объявляет — TSharedRef<FTabManager::FStack> TabStack = [this]() { checkf(!WorkingLayoutNodeStack.IsEmpty(), TEXT("The Tab Group's WorkingLayoutNodeStack should not be empty. Are your Begin and End function calls mismatched?")); FImTabLayoutNode& ParentNode = WorkingLayoutNodeStack.Last(); TSharedPtr<FSlateImTabSplitter> ParentSplitter = StaticCastSharedPtr<FSlateImTabSplitter>(ParentNode.Node->AsSplitter()); checkf(ParentSplitter.IsValid(), TEXT("Tab Stacks can only be added to the Tab Group or other Tab Splitters. Are your Begin and End function calls mismatched?")); if (TSharedPtr<FTabManager::FStack> ExistingStack = ParentSplitter->GetChildAsStack(ParentNode.CurrentChildIndex)) { return ExistingStack.ToSharedRef(); } ParentSplitter->RemoveChildAt(ParentNode.CurrentChildIndex); bIsLayoutUpToDate = false; TSharedRef<FTabManager::FStack> TabStack = FTabManager::NewStack() ->SetSizeCoefficient(CurrentSizeCoefficient) ->SetHideTabWell(false); return TabStack; }();
372 Записывает в CurrentSizeCoefficient значение 1.f
373 Вызывает WorkingLayoutNodeStack.Emplace(FImTabLayoutNode{ TabStack })
```

<a id="sym-326774"></a>

## SImTabGroup::BeginTabStack::__anon8968959c0302

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 352 · function

```
SImTabGroup::BeginTabStack::__anon8968959c0302()
```

Лямбда AST · строки 352–369

```
351 Захват лямбды — [this]
353 Вызывает checkf(!WorkingLayoutNodeStack.IsEmpty(), TEXT("The Tab Group's WorkingLayoutNodeStack should not be empty. Are your Begin and End function calls mismatched?"))
354 Объявляет — FImTabLayoutNode& ParentNode = WorkingLayoutNodeStack.Last();
355 Объявляет — TSharedPtr<FSlateImTabSplitter> ParentSplitter = StaticCastSharedPtr<FSlateImTabSplitter>(ParentNode.Node->AsSplitter());
356 Вызывает checkf(ParentSplitter.IsValid(), TEXT("Tab Stacks can only be added to the Tab Group or other Tab Splitters. Are your Begin and End function calls mismatched?"))
358 Если (TSharedPtr<FTabManager::FStack> ExistingStack = ParentSplitter->GetChildAsStack(ParentNode.CurrentChildIndex))
360   Возвращает ExistingStack.ToSharedRef()
363 Вызывает ParentSplitter->RemoveChildAt(ParentNode.CurrentChildIndex)
364 Записывает в bIsLayoutUpToDate значение false
365 Объявляет — TSharedRef<FTabManager::FStack> TabStack = FTabManager::NewStack() ->SetSizeCoefficient(CurrentSizeCoefficient) ->SetHideTabWell(false);
368 Возвращает TabStack
```

<a id="sym-326775"></a>

## SImTabGroup::EndTabLayoutNode

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 376 · function

```
void SImTabGroup::EndTabLayoutNode()
```

AST · строки 376–411

```
378 Если (ensureMsgf(!WorkingLayoutNodeStack.IsEmpty(), TEXT("The Tab Group's WorkingLayoutNodeStack should not be empty. Are your Begin and End function calls mismatched?")))
380   Объявляет — const FImTabLayoutNode& Node = WorkingLayoutNodeStack.Pop(EAllowShrinking::No);
381   Если (ensureMsgf(!WorkingLayoutNodeStack.IsEmpty(), TEXT("The Tab Group's LayoutNodeStack should not be empty. Are your Begin and End function calls mismatched?")))
384     Если (const TSharedPtr<FSlateImTabSplitter> NodeSplitter = StaticCastSharedPtr<FSlateImTabSplitter>(Node.Node->AsSplitter()))
386       Если (NodeSplitter->RemoveUnusedChildren(Node.CurrentChildIndex))
388         Записывает в bIsLayoutUpToDate значение false
392     Объявляет — FImTabLayoutNode& ParentNode = WorkingLayoutNodeStack.Last();
393     Если (const TSharedPtr<FSlateImTabSplitter> Splitter = StaticCastSharedPtr<FSlateImTabSplitter>(ParentNode.Node->AsSplitter()))
395       Если (Splitter->SplitAt(ParentNode.CurrentChildIndex, Node.Node))
397         Записывает в bIsLayoutUpToDate значение false
399       Операция — ++ParentNode.CurrentChildIndex
401     Иначе
401       Если (ParentNode.Node->AsStack())
403         Вызывает ensureMsgf(false, TEXT("Tab Stacks can only contain tabs. Are your Begin and End function calls mismatched?"))
405       Иначе
407         Вызывает ensureMsgf(false, TEXT("Unhandled tab Layout Node type. Are your Begin and End function calls mismatched?"))
```

<a id="sym-326776"></a>

## SImTabGroup::SpawnTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 413 · function

```
TSharedRef<SDockTab> SImTabGroup::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 413–425

```
415 Если (TSharedPtr<SDockTab> ExistingTab = ReuseTab(Args.GetTabId()))
417   Возвращает ExistingTab.ToSharedRef()
420 Возвращает SNew(SDockTab) [ SNew(STextBlock) .Text(FText::Format(NSLOCTEXT("SlateIM", "InvalidTabIdFormat", "Attempting to display invalid Tab Id: {0}"), FText::FromString(Args.GetTabId().ToString()))) ]
```

<a id="sym-326777"></a>

## SImTabGroup::ReuseTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 427 · function

```
TSharedPtr<SDockTab> SImTabGroup::ReuseTab(const FTabId & TabId) const
```

AST · строки 427–440

```
429 Объявляет — const FImTab* TabPtr = Tabs.FindByPredicate([TabId](const FImTab& Tab) { return Tab.TabId == TabId.TabType; });
434 Если (TabPtr != nullptr && TabPtr->TabWidget.IsValid())
436   Возвращает TabPtr->TabWidget.ToSharedRef()
439 Возвращает nullptr
```

<a id="sym-326778"></a>

## SImTabGroup::ReuseTab::__anon8968959c0402

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.cpp, строка 430 · function

```
SImTabGroup::ReuseTab::__anon8968959c0402(const FImTab& Tab)
```

Лямбда AST · строки 430–432

```
429 Захват лямбды — [TabId]
431 Возвращает Tab.TabId == TabId.TabType
```

<a id="sym-326779"></a>

## SImTabGroup::SLATE_BEGIN_ARGS

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 19 · function

```
SImTabGroup::SLATE_BEGIN_ARGS(SImTabGroup)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-326780"></a>

## SImTabGroup::SLATE_ARGUMENT

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 21 · prototype

```
SImTabGroup::SLATE_ARGUMENT(FName,TabGroupId)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-326781"></a>

## SImTabGroup::~SImTabGroup

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 25 · prototype

```
UE_API SImTabGroup::~SImTabGroup()
```

[Разбор связанной реализации](symbols-0327.md#sym-326761)

<a id="sym-326782"></a>

## SImTabGroup::BeginTabGroupUpdates

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 27 · prototype

```
UE_API void SImTabGroup::BeginTabGroupUpdates()
```

[Разбор связанной реализации](symbols-0327.md#sym-326762)

<a id="sym-326783"></a>

## SImTabGroup::FinalizeTabGroup

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 28 · prototype

```
UE_API void SImTabGroup::FinalizeTabGroup()
```

[Разбор связанной реализации](symbols-0327.md#sym-326763)

<a id="sym-326784"></a>

## SImTabGroup::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 30 · prototype

```
UE_API int32 SImTabGroup::GetNumChildren()
```

[Разбор связанной реализации](symbols-0327.md#sym-326764)

<a id="sym-326785"></a>

## SImTabGroup::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 31 · prototype

```
UE_API FSlateIMChild SImTabGroup::GetChild(int32 Index)
```

[Разбор связанной реализации](symbols-0327.md#sym-326765)

<a id="sym-326786"></a>

## SImTabGroup::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 32 · prototype

```
UE_API void SImTabGroup::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326766)

<a id="sym-326787"></a>

## SImTabGroup::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 33 · prototype

```
UE_API void SImTabGroup::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326767)

<a id="sym-326788"></a>

## SImTabGroup::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 35 · function

```
FSlateIMChild SImTabGroup::GetContainer()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает AsShared()
```

<a id="sym-326789"></a>

## SImTabGroup::GetTabGroupId

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 40 · prototype

```
UE_API FName SImTabGroup::GetTabGroupId() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326768)

<a id="sym-326790"></a>

## SImTabGroup::IsTabForegrounded

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 41 · prototype

```
UE_API bool SImTabGroup::IsTabForegrounded(const FName & TabId) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326769)

<a id="sym-326791"></a>

## SImTabGroup::SetSizeCoefficient

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 43 · prototype

```
UE_API void SImTabGroup::SetSizeCoefficient(float SizeCoefficient)
```

[Разбор связанной реализации](symbols-0327.md#sym-326770)

<a id="sym-326792"></a>

## SImTabGroup::BeginTabSplitter

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 45 · prototype

```
UE_API void SImTabGroup::BeginTabSplitter(EOrientation Orientation)
```

[Разбор связанной реализации](symbols-0327.md#sym-326771)

<a id="sym-326793"></a>

## SImTabGroup::BeginTabStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 46 · prototype

```
UE_API void SImTabGroup::BeginTabStack()
```

[Разбор связанной реализации](symbols-0327.md#sym-326773)

<a id="sym-326794"></a>

## SImTabGroup::EndTabLayoutNode

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 47 · prototype

```
UE_API void SImTabGroup::EndTabLayoutNode()
```

[Разбор связанной реализации](symbols-0327.md#sym-326775)

<a id="sym-326795"></a>

## SImTabGroup::SpawnTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 49 · prototype

```
UE_API TSharedRef<SDockTab> SImTabGroup::SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0327.md#sym-326776)

<a id="sym-326796"></a>

## SImTabGroup::ReuseTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTabGroup.h, строка 50 · prototype

```
UE_API TSharedPtr<SDockTab> SImTabGroup::ReuseTab(const FTabId & TabId) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326777)

<a id="sym-326797"></a>

## SImTableHeader::PrivateRegisterAttributes

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 18 · function

```
void SImTableHeader::PrivateRegisterAttributes(FSlateAttributeInitializer &)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-326798"></a>

## FSlateIMTableHeader::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 22 · function

```
void FSlateIMTableHeader::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

AST · строки 22–51

```
24 Объявляет — const int32 NumChildren = FMath::Min(Children.Num(), LastUsedChildIndex + 1);
26 Если (Children.Num() != NumChildren)
28   Вызывает Children.SetNum(NumChildren)
30   Если (OwningTable)
32     Если (TSharedPtr<SHeaderRow> HeaderRow = OwningTable->GetHeaderRow())
34       Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = HeaderRow->GetColumns();
36       Объявляет — TArray<FName> ColumnsToRemove;
37       Вызывает ColumnsToRemove.Reserve(FMath::Max(0, Columns.Num() - LastUsedChildIndex - 1))
39       Цикл — for (int32 Index = Columns.Num() - 1; Index > LastUsedChildIndex; --Index)
41         Вызывает ColumnsToRemove.Add(Columns[Index].ColumnId)
44       Перебор — for (const FName& ColumnId : ColumnsToRemove)
46         Вызывает HeaderRow->RemoveColumn(ColumnId)
```

<a id="sym-326799"></a>

## FSlateIMTableHeader::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 53 · function

```
void FSlateIMTableHeader::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

AST · строки 53–63

```
55 Если (Children.IsValidIndex(Index))
57   Записывает в Children[Index] значение Child
59 Иначе
61   Вызывает Children.Add(Child)
```

<a id="sym-326800"></a>

## FSlateIMTableHeader::GetAsWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 65 · function

```
TSharedPtr<SWidget> FSlateIMTableHeader::GetAsWidget()
```

AST · строки 65–73

```
67 Если (OwningTable)
69   Возвращает OwningTable->GetHeaderRow()
72 Возвращает nullptr
```

<a id="sym-326801"></a>

## FSlateIMTableHeader::GetOwningTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 75 · function

```
TSharedPtr<SImTableView> FSlateIMTableHeader::GetOwningTable() const
```

AST · строки 75–78

```
77 Возвращает OwningTable
```

<a id="sym-326802"></a>

## FSlateIMRowExpansionStateData::HasSavedExpansionState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 80 · function

```
bool FSlateIMRowExpansionStateData::HasSavedExpansionState(uint32 InRowId) const
```

AST · строки 80–88

```
82 Если (InRowId != SlateIM::Private::NoRowId)
84   Возвращает ExpansionStates.Contains(InRowId)
87 Возвращает false
```

<a id="sym-326803"></a>

## FSlateIMRowExpansionStateData::GetSavedExpansionState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 90 · function

```
bool FSlateIMRowExpansionStateData::GetSavedExpansionState(uint32 InRowId,bool bDefaultState) const
```

AST · строки 90–101

```
92 Если (InRowId != SlateIM::Private::NoRowId)
94   Если (const bool* ExpandedState = ExpansionStates.Find(InRowId))
96     Возвращает *ExpandedState
100 Возвращает bDefaultState
```

<a id="sym-326804"></a>

## FSlateIMRowExpansionStateData::SetSavedExpansionState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 103 · function

```
void FSlateIMRowExpansionStateData::SetSavedExpansionState(uint32 InRowId,bool bState)
```

AST · строки 103–109

```
105 Если (InRowId != SlateIM::Private::NoRowId)
107   Записывает в ExpansionStates.FindOrAdd(InRowId) значение bState
```

<a id="sym-326805"></a>

## FSlateIMTableHeader::SetOwningTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 111 · function

```
void FSlateIMTableHeader::SetOwningTable(const TSharedPtr<SImTableView> & InOwningTable)
```

Выполняет присваивание OwningTable из InOwningTable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в OwningTable значение InOwningTable
```

<a id="sym-326806"></a>

## FSlateIMTableRow::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 116 · function

```
void FSlateIMTableRow::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

AST · строки 116–129

```
118 Объявляет — const int32 NumChildren = FMath::Min(Children.Num(), LastUsedChildIndex + 1);
119 Если (Children.Num() != NumChildren)
121   Вызывает Children.SetNum(NumChildren)
124   Если (OwningTable)
126     Вызывает OwningTable->RequestRebuild()
```

<a id="sym-326807"></a>

## FSlateIMTableRow::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 131 · function

```
void FSlateIMTableRow::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

AST · строки 131–153

```
133 Если (TSharedPtr<FSlateIMTableRow> ChildRow = Child.GetChild<FSlateIMTableRow>())
135   Вызывает ChildRow->UpdateColumnCount(ColumnCount)
136   Вызывает ChildRow->SetOwningTable(OwningTable)
139 Если (Children.IsValidIndex(Index))
141   Записывает в Children[Index] значение Child
143 Иначе
145   Вызывает Children.Add(Child)
148   Если (OwningTable)
150     Вызывает OwningTable->RequestRebuild()
```

<a id="sym-326808"></a>

## FSlateIMTableRow::GetAsWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 155 · function

```
TSharedPtr<SWidget> FSlateIMTableRow::GetAsWidget()
```

AST · строки 155–163

```
157 Если (OwningTable)
159   Возвращает StaticCastSharedPtr<SImTableRow>(OwningTable->WidgetFromItem(AsShared()))
162 Возвращает nullptr
```

<a id="sym-326809"></a>

## FSlateIMTableRow::GetChildRows

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 165 · function

```
void FSlateIMTableRow::GetChildRows(TArray<TSharedRef<FSlateIMTableRow>> & OutRows) const
```

AST · строки 165–174

```
167 Перебор — for (const FSlateIMChild& Child : Children)
169   Если (TSharedPtr<FSlateIMTableRow> ChildRow = Child.GetChild<FSlateIMTableRow>())
171     Вызывает OutRows.Add(ChildRow.ToSharedRef())
```

<a id="sym-326810"></a>

## FSlateIMTableRow::GetParent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 176 · function

```
TSharedPtr<ISlateIMContainer> FSlateIMTableRow::GetParent() const
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает Parent.Pin()
```

<a id="sym-326811"></a>

## FSlateIMTableRow::SetParent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 181 · function

```
void FSlateIMTableRow::SetParent(TSharedPtr<ISlateIMContainer> InParent)
```

Выполняет присваивание Parent из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–184

```
183 Записывает в Parent значение InParent
```

<a id="sym-326812"></a>

## FSlateIMTableRow::CountCellWidgetsUpToIndex

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 186 · function

```
int32 FSlateIMTableRow::CountCellWidgetsUpToIndex(int32 Index) const
```

AST · строки 186–200

```
188 Объявляет — int32 CellCount = 0;
190 Цикл — for (int32 i = 0; i < Children.Num() && i <= Index; ++i)
192   Объявляет — const FSlateIMChild& Child = Children[i];
193   Если (TSharedPtr<SWidget> ChildRow = Child.GetWidget())
195     Операция — ++CellCount
199 Возвращает CellCount
```

<a id="sym-326813"></a>

## FSlateIMTableRow::FindColumnIndex

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 202 · function

```
int32 FSlateIMTableRow::FindColumnIndex(const FName & ColumnName) const
```

AST · строки 202–205

```
204 Возвращает OwningTable ? OwningTable->FindColumnIndex(ColumnName) : INDEX_NONE
```

<a id="sym-326814"></a>

## FSlateIMTableRow::GetCellWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 207 · function

```
TSharedRef<SWidget> FSlateIMTableRow::GetCellWidget(int32 CellIndex) const
```

AST · строки 207–224

```
209 Объявляет — int32 CellCount = 0;
210 Перебор — for (const FSlateIMChild& Child : Children)
212   Если (TSharedPtr<SWidget> ChildRow = Child.GetWidget())
214     Если (CellIndex == CellCount)
216       Возвращает ChildRow.ToSharedRef()
219     Операция — ++CellCount
223 Возвращает SNullWidget::NullWidget
```

<a id="sym-326815"></a>

## FSlateIMTableRow::UpdateColumnCount

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 226 · function

```
void FSlateIMTableRow::UpdateColumnCount(int32 NewColumnCount)
```

AST · строки 226–237

```
228 Записывает в ColumnCount значение NewColumnCount
230 Перебор — for (const FSlateIMChild& Child : Children)
232   Если (TSharedPtr<FSlateIMTableRow> ChildRow = Child.GetChild<FSlateIMTableRow>())
234     Вызывает ChildRow->UpdateColumnCount(ColumnCount)
```

<a id="sym-326816"></a>

## FSlateIMTableRow::GetOwningTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 239 · function

```
TSharedPtr<SImTableView> FSlateIMTableRow::GetOwningTable() const
```

AST · строки 239–242

```
241 Возвращает OwningTable
```

<a id="sym-326817"></a>

## FSlateIMTableRow::SetOwningTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 244 · function

```
void FSlateIMTableRow::SetOwningTable(const TSharedPtr<SImTableView> & InOwningTable)
```

AST · строки 244–255

```
246 Записывает в OwningTable значение InOwningTable
248 Перебор — for (const FSlateIMChild& Child : Children)
250   Если (TSharedPtr<FSlateIMTableRow> ChildRow = Child.GetChild<FSlateIMTableRow>())
252     Вызывает ChildRow->SetOwningTable(OwningTable)
```

<a id="sym-326818"></a>

## FSlateIMTableRow::IsExpanded

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 257 · function

```
bool FSlateIMTableRow::IsExpanded()
```

AST · строки 257–265

```
259 Если (OwningTable)
261   Возвращает OwningTable->IsItemExpanded(AsShared())
264 Возвращает false
```

<a id="sym-326819"></a>

## FSlateIMTableRow::HasChildRows

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 267 · function

```
bool FSlateIMTableRow::HasChildRows() const
```

AST · строки 267–278

```
269 Перебор — for (const FSlateIMChild& Child : Children)
271   Если (TSharedPtr<FSlateIMTableRow> ChildRow = Child.GetChild<FSlateIMTableRow>())
273     Возвращает true
277 Возвращает false
```

<a id="sym-326820"></a>

## FSlateIMTableRow::ShouldDisplayExpander

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 280 · function

```
bool FSlateIMTableRow::ShouldDisplayExpander() const
```

AST · строки 280–283

```
282 Возвращает OwningTable && OwningTable->IsTree()
```

<a id="sym-326821"></a>

## FSlateIMTableRow::AreTableRowContentsRequired

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 285 · function

```
bool FSlateIMTableRow::AreTableRowContentsRequired()
```

AST · строки 285–310

```
287 Если (OwningTable)
289   Если (OwningTable->WidgetFromItem(AsShared()).IsValid())
292     Возвращает true
295   Объявляет — const float NumLiveWidgets = OwningTable->GetNumLiveWidgets();
296   Объявляет — const float CurrentScrollOffset = OwningTable->GetScrollOffset();
300   Объявляет — const float MinNearlyLiveWidget = FMath::Max(0.f, CurrentScrollOffset - NumLiveWidgets);
301   Объявляет — const float MaxNearlyLiveWidget = CurrentScrollOffset + (2.f * NumLiveWidgets);
302   Объявляет — const float ThisRowIndex = OwningTable->GetRowCount() - 1;
303   Если (ThisRowIndex >= MinNearlyLiveWidget && ThisRowIndex <= MaxNearlyLiveWidget)
305     Возвращает true
309 Возвращает false
```

<a id="sym-326822"></a>

## SImTableRow::PrivateRegisterAttributes

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 312 · function

```
void SImTableRow::PrivateRegisterAttributes(FSlateAttributeInitializer &)
```

AST · строки 312–314

```
313 Пустое тело функции.
```

<a id="sym-326823"></a>

## SImTableRow::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 316 · function

```
void SImTableRow::Construct(const FSuperRowType::FArguments & InArgs,const TSharedRef<SImTableView> & InOwnerTableView,const TSharedRef<FSlateIMTableRow> & InTableRow)
```

AST · строки 316–320

```
318 Записывает в TableRow значение InTableRow
319 Вызывает SMultiColumnTableRow<TSharedRef<FSlateIMTableRow>>::Construct(InArgs, InOwnerTableView)
```

<a id="sym-326824"></a>

## SImTableRow::GenerateWidgetForColumn

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 322 · function

```
TSharedRef<SWidget> SImTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 322–358

```
324 Если (ColumnName == SlateIM::Private::ExpanderColumnName)
326   Возвращает SAssignNew(ExpanderArrowWidget, SExpanderArrow, SharedThis(this)) .StyleSet(ExpanderStyleSet) .ShouldDrawWires(true)
330 Иначе
330   Если (TableRow)
332     Объявляет — const int32 ColumnIndex = TableRow->FindColumnIndex(ColumnName);
333     Если (ColumnIndex == 0 && TableRow->ShouldDisplayExpander())
335       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SAssignNew(ExpanderArrowWidget, SExpanderArrow, SharedThis(this)) .StyleSet(ExpanderStyleSet) .ShouldDrawWires(true) ] + SHorizontalBox::Slot() .FillWidth(1) [ TableRow->GetCellWidget(ColumnIndex) ]
351     Иначе
353       Возвращает TableRow->GetCellWidget(ColumnIndex)
357 Возвращает SNullWidget::NullWidget
```

<a id="sym-326825"></a>

## FSlateIMTableBody::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 360 · function

```
void FSlateIMTableBody::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

AST · строки 360–373

```
362 Объявляет — const int32 NumChildren = FMath::Min(Children.Num(), LastUsedChildIndex + 1);
363 Если (Children.Num() != NumChildren)
365   Вызывает Children.SetNum(NumChildren)
368   Если (OwningTable)
370     Вызывает OwningTable->RequestRebuild()
```

<a id="sym-326826"></a>

## FSlateIMTableBody::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 375 · function

```
void FSlateIMTableBody::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

AST · строки 375–405

```
377 Объявляет — TSharedPtr<FSlateIMTableRow> ChildRow = Child.GetChild<FSlateIMTableRow>();
379 Если (!ensureMsgf(ChildRow, TEXT("Table bodies may only contain rows.")))
381   Завершает вызов без значения
384 Если (OwningTable)
386   Вызывает ChildRow->UpdateColumnCount(OwningTable->GetColumnCount())
389 Вызывает ChildRow->SetOwningTable(OwningTable)
391 Если (Children.IsValidIndex(Index))
393   Записывает в Children[Index] значение ChildRow.ToSharedRef()
395 Иначе
397   Вызывает Children.Add(ChildRow.ToSharedRef())
400   Если (OwningTable)
402     Вызывает OwningTable->RequestRebuild()
```

<a id="sym-326827"></a>

## FSlateIMTableBody::GetOwningTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 407 · function

```
TSharedPtr<SImTableView> FSlateIMTableBody::GetOwningTable() const
```

AST · строки 407–410

```
409 Возвращает OwningTable
```

<a id="sym-326828"></a>

## FSlateIMTableBody::SetOwningTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 412 · function

```
void FSlateIMTableBody::SetOwningTable(const TSharedPtr<SImTableView> & InOwningTable)
```

Выполняет присваивание OwningTable из InOwningTable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 412–415

```
414 Записывает в OwningTable значение InOwningTable
```

<a id="sym-326829"></a>

## FSlateIMTableBody::GetRow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 417 · function

```
TSharedPtr<FSlateIMTableRow> FSlateIMTableBody::GetRow(int32 Index)
```

AST · строки 417–425

```
419 Если (Children.IsValidIndex(Index))
421   Возвращает Children[Index]
424 Возвращает nullptr
```

<a id="sym-326830"></a>

## FSlateIMTableBody::IsTree

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 427 · function

```
bool FSlateIMTableBody::IsTree() const
```

AST · строки 427–438

```
429 Перебор — for (const TSharedRef<FSlateIMTableRow>& TableRow : Children)
431   Если (TableRow->HasChildRows())
433     Возвращает true
437 Возвращает false
```

<a id="sym-326831"></a>

## FSlateIMTableBody::GetTableRows

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 440 · function

```
const TArray<TSharedRef<FSlateIMTableRow>> & FSlateIMTableBody::GetTableRows() const
```

Границы Ctags · строки 440–443

```
442 Возвращает Children
```

<a id="sym-326832"></a>

## SImTableView::PrivateRegisterAttributes

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 445 · function

```
void SImTableView::PrivateRegisterAttributes(FSlateAttributeInitializer &)
```

AST · строки 445–447

```
446 Пустое тело функции.
```

<a id="sym-326833"></a>

## SImTableView::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 449 · function

```
void SImTableView::Construct(const FArguments & InArgs)
```

AST · строки 449–468

```
451 Записывает в Header значение MakeShared<FSlateIMTableHeader>()
452 Вызывает Header->SetOwningTable(SharedThis(this))
454 Записывает в Body значение MakeShared<FSlateIMTableBody>()
455 Вызывает Body->SetOwningTable(SharedThis(this))
457 Вызывает Super::Construct( FArguments(InArgs) .TreeItemsSource(&Body->GetTableRows()) // Cannot set IItemsSource here, but still needs data. .HeaderRow(SNew(SImTableHeader, Header.ToSharedRef())) .OnGenerateRow(this, &SImTableView::GenerateRow) .OnGetChildren(this, &SImTableView::GatherChildren) .OnExpansionChanged(this, &SImTableView::HandleOnExpansionChanged) )
466 Вызывает SetRootItemsSource(MakeUnique<FRowSource>(*this))
467 Вызывает RequestListRefresh()
```

<a id="sym-326834"></a>

## SImTableView::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 470 · function

```
FSlateIMChild SImTableView::GetChild(int32 Index)
```

AST · строки 470–483

```
472 Выбор ветви — switch (Index)
474   Ветка 0
475     Возвращает FSlateIMChild(Header.ToSharedRef())
477   Ветка 1
478     Возвращает FSlateIMChild(Body.ToSharedRef())
480   Ветка default
481     Возвращает {}
```

<a id="sym-326835"></a>

## SImTableView::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 485 · function

```
void SImTableView::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

AST · строки 485–488

```
486 Пустое тело функции.
```

<a id="sym-326836"></a>

## SImTableView::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 490 · function

```
void SImTableView::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

AST · строки 490–518

```
492 Выбор ветви — switch (Index)
494   Ветка 0
495     Если (TSharedPtr<FSlateIMTableHeader> ChildHeader = Child.GetChild<FSlateIMTableHeader>())
497       Записывает в Header значение ChildHeader
499       Если (HeaderRow)
501         Вызывает HeaderRow->RefreshColumns()
504     Выходит из ближайшего цикла или switch — break;
506   Ветка 1
507     Если (TSharedPtr<FSlateIMTableBody> ChildBody = Child.GetChild<FSlateIMTableBody>())
509       Записывает в Body значение ChildBody
510       Вызывает RequestLayoutRefresh()
512     Выходит из ближайшего цикла или switch — break;
514   Ветка default
515     Вызывает checkNoEntry()
516     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-326837"></a>

## SImTableView::GetNumLiveWidgets

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 520 · function

```
float SImTableView::GetNumLiveWidgets() const
```

AST · строки 520–534

```
522 Если (ItemsPanel)
525   Объявляет — const int32 NumLiveWidgets = STreeView<TSharedRef<FSlateIMTableRow>>::GetNumLiveWidgets();
527   Если (NumLiveWidgets > 0)
529     Записывает в CachedNumLiveWidgets значение NumLiveWidgets
533 Возвращает CachedNumLiveWidgets
```

<a id="sym-326838"></a>

## SImTableView::GetHeader

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 536 · function

```
TSharedPtr<FSlateIMTableHeader> SImTableView::GetHeader() const
```

AST · строки 536–539

```
538 Возвращает Header
```

<a id="sym-326839"></a>

## SImTableView::GetBody

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 541 · function

```
TSharedPtr<FSlateIMTableBody> SImTableView::GetBody() const
```

AST · строки 541–544

```
543 Возвращает Body
```

<a id="sym-326840"></a>

## SImTableView::AddColumn

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 546 · function

```
void SImTableView::AddColumn(const FName & ColumnID,const FStringView & ColumnToolTip,const FSlateIMSlotData & SlotData)
```

AST · строки 546–567

```
549 Если (HeaderRow)
552   Объявляет — int32 ColumnIdx = HeaderRow->FindColumnIndex(ColumnID);
553   Объявляет — TSharedRef<SWidget> Content = SNullWidget::NullWidget;
555   Если (ColumnIdx == INDEX_NONE)
557     Вызывает AddColumn_Internal(ColumnID, ColumnToolTip, SlotData)
559   Иначе
559     Если (ColumnIdx != ColumnCount)
561       Вызывает HeaderRow->SwapColumns(ColumnIdx, ColumnCount)
562       Вызывает HeaderRow->RefreshColumns()
566 Операция — ++ColumnCount
```

<a id="sym-326841"></a>

## SImTableView::EndColumnUpdates

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 569 · function

```
void SImTableView::EndColumnUpdates()
```

AST · строки 569–580

```
571 Если (Header && HeaderRow)
573   Объявляет — TIndirectArray<SHeaderRow::FColumn>& Columns = const_cast<TIndirectArray<SHeaderRow::FColumn>&>(HeaderRow->GetColumns());
575   Цикл — for (int32 Index = 0; Index < Columns.Num(); ++Index)
577     Записывает в Columns[Index].HeaderContent.Widget значение Header->GetChild(Index).GetWidgetRef()
```

<a id="sym-326842"></a>

## SImTableView::BeginTableUpdates

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 582 · function

```
void SImTableView::BeginTableUpdates()
```

AST · строки 582–586

```
584 Записывает в ColumnCount значение 0
585 Записывает в RowCount значение 0
```

<a id="sym-326843"></a>

## SImTableView::EndTableUpdates

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 588 · function

```
void SImTableView::EndTableUpdates()
```

AST · строки 588–610

```
590 Если (DirtyState == NeedsRefresh)
592   Записывает в DirtyState значение Clean
593   Вызывает RequestListRefresh()
595   Если (HeaderRow)
597     Вызывает HeaderRow->RefreshColumns()
600 Иначе
600   Если (DirtyState == NeedsRebuild)
602     Записывает в DirtyState значение Clean
603     Вызывает RebuildList()
605     Если (HeaderRow)
607       Вызывает HeaderRow->RefreshColumns()
```

<a id="sym-326844"></a>

## SImTableView::BeginTableContent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 612 · function

```
void SImTableView::BeginTableContent()
```

AST · строки 612–619

```
614 Если (ColumnCount == 0)
618 Вызывает UpdateColumns()
```

<a id="sym-326845"></a>

## SImTableView::UpdateColumns

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 621 · function

```
void SImTableView::UpdateColumns()
```

AST · строки 621–631

```
623 Если (HeaderRow)
625   Объявляет — const int32 MaxColumnIndex = HeaderRow->GetColumns().Num();
626   Если (ColumnCount < MaxColumnIndex)
628     Вызывает HeaderRow->RemoveColumns(ColumnCount, MaxColumnIndex - ColumnCount)
```

<a id="sym-326846"></a>

## SImTableView::SetTableRowStyle

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 633 · function

```
void SImTableView::SetTableRowStyle(const FTableRowStyle * InRowStyle)
```

Выполняет присваивание RowStyle из InRowStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 633–636

```
635 Записывает в RowStyle значение InRowStyle
```

<a id="sym-326847"></a>

## SImTableView::IsTree

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 638 · function

```
bool SImTableView::IsTree() const
```

Возвращает результат Body->IsTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–641

```
640 Возвращает Body->IsTree()
```

<a id="sym-326848"></a>

## SImTableView::RequestRefresh

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 643 · function

```
void SImTableView::RequestRefresh()
```

Выполняет присваивание DirtyState из NeedsRefresh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 643–646

```
645 Записывает в DirtyState значение NeedsRefresh
```

<a id="sym-326849"></a>

## SImTableView::RequestRebuild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 648 · function

```
void SImTableView::RequestRebuild()
```

Выполняет присваивание DirtyState из NeedsRebuild. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 648–651

```
650 Записывает в DirtyState значение NeedsRebuild
```

<a id="sym-326850"></a>

## SImTableView::GenerateRow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 653 · function

```
TSharedRef<ITableRow> SImTableView::GenerateRow(TSharedRef<FSlateIMTableRow> InTableRow,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 653–657

```
655 Возвращает SNew(SImTableRow, SharedThis(this), InTableRow) .Style(RowStyle ? RowStyle : &FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row"))
```

<a id="sym-326851"></a>

## SImTableView::GatherChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 659 · function

```
void SImTableView::GatherChildren(TSharedRef<FSlateIMTableRow> Row,TArray<TSharedRef<FSlateIMTableRow>> & OutChildren) const
```

Передаёт управление Row->GetChildRows с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 659–662

```
661 Вызывает Row->GetChildRows(OutChildren)
```

<a id="sym-326852"></a>

## SImTableView::GetRow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 664 · function

```
TSharedPtr<FSlateIMTableRow> SImTableView::GetRow(int32 Index)
```

Возвращает результат Body->GetRow с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает Body->GetRow(Index)
```

<a id="sym-326853"></a>

## SImTableView::GetRowLinearizedIndex

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 669 · function

```
int32 SImTableView::GetRowLinearizedIndex(const TSharedRef<FSlateIMTableRow> & Row) const
```

Возвращает результат LinearizedItems.IndexOfByKey с аргументами Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает LinearizedItems.IndexOfByKey(Row)
```

<a id="sym-326854"></a>

## SImTableView::IsSameColumnCount

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 674 · function

```
bool SImTableView::IsSameColumnCount(const TSharedRef<FSlateIMTableRow> & Row) const
```

AST · строки 674–677

```
676 Возвращает Row->GetColumnCount() == ColumnCount
```

<a id="sym-326855"></a>

## SImTableView::FindColumnIndex

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 679 · function

```
int32 SImTableView::FindColumnIndex(const FName & ColumnName) const
```

AST · строки 679–682

```
681 Возвращает HeaderRow ? HeaderRow->FindColumnIndex(ColumnName) : INDEX_NONE
```

<a id="sym-326856"></a>

## SImTableView::OnRowAdded

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 684 · function

```
void SImTableView::OnRowAdded()
```

AST · строки 684–687

```
686 Операция — ++RowCount
```

<a id="sym-326857"></a>

## SImTableView::GetRowCount

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 689 · function

```
int32 SImTableView::GetRowCount() const
```

AST · строки 689–692

```
691 Возвращает RowCount
```

<a id="sym-326858"></a>

## SImTableView::AddColumn_Internal

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 694 · function

```
void SImTableView::AddColumn_Internal(const FName & ColumnId,const FStringView & ColumnToolTip,const FSlateIMSlotData & SlotData)
```

AST · строки 694–728

```
696 Объявляет — SHeaderRow::FColumn::FArguments Args = SHeaderRow::FColumn::FArguments() .ColumnId(ColumnId) .DefaultTooltip(FText::FromStringView(ColumnToolTip)) .HAlignHeader(HAlign_Fill) .VAlignHeader(VAlign_Fill) .HeaderContentPadding(SlotData.Padding);
703 Если (SlotData.bAutoSize && SlotData.MinWidth > 0)
705   Если (SlotData.MaxWidth > 0 && SlotData.MaxWidth <= SlotData.MinWidth)
707     Вызывает Args.FixedWidth(SlotData.MinWidth)
709   Иначе
711     Вызывает Args.ManualWidth(SlotData.MinWidth)
714 Иначе
716   Если (SlotData.MinWidth > 0)
718     Вызывает Args.FillSized(SlotData.MinWidth)
720   Иначе
722     Вызывает Args.FillWidth(1.f)
726 Вызывает HeaderRow->AddColumn(Args)
727 Вызывает RequestRefresh()
```

<a id="sym-326859"></a>

## SImTableView::HandleOnExpansionChanged

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 730 · function

```
void SImTableView::HandleOnExpansionChanged(TSharedRef<FSlateIMTableRow> InItem,bool bInExpanded)
```

AST · строки 730–743

```
732 Если (TSharedPtr<ISlateIMContainer> Parent = InItem->GetParent())
734   Если (Parent->IsA<FSlateIMTableBody>())
736     Вызывает StaticCastSharedPtr<FSlateIMTableBody>(Parent)->SetSavedExpansionState(InItem->GetRowId(), bInExpanded)
738   Иначе
740     Вызывает StaticCastSharedPtr<FSlateIMTableRow>(Parent)->SetSavedExpansionState(InItem->GetRowId(), bInExpanded)
```

<a id="sym-326860"></a>

## SImTableHeader::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 745 · function

```
void SImTableHeader::Construct(const SHeaderRow::FArguments & InArgs,const TSharedRef<FSlateIMTableHeader> InHeader)
```

AST · строки 745–750

```
747 Записывает в Header значение InHeader
749 Вызывает SHeaderRow::Construct(InArgs)
```

<a id="sym-326861"></a>

## SImTableHeader::GetHeader

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.cpp, строка 752 · function

```
TSharedPtr<FSlateIMTableHeader> SImTableHeader::GetHeader() const
```

AST · строки 752–755

```
754 Возвращает Header
```

<a id="sym-326862"></a>

## FSlateIMTableHeader::GetDebugName

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 24 · function

```
FString FSlateIMTableHeader::GetDebugName()
```

AST · строки 24–24

```
24 Возвращает GetTypeId().ToString()
```

<a id="sym-326863"></a>

## FSlateIMTableHeader::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 25 · function

```
int32 FSlateIMTableHeader::GetNumChildren()
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает Children.Num()
```

<a id="sym-326864"></a>

## FSlateIMTableHeader::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 26 · function

```
FSlateIMChild FSlateIMTableHeader::GetChild(int32 Index)
```

AST · строки 26–26

```
26 Возвращает Children.IsValidIndex(Index) ? Children[Index] : nullptr
```

<a id="sym-326865"></a>

## FSlateIMTableHeader::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 27 · function

```
FSlateIMChild FSlateIMTableHeader::GetContainer()
```

AST · строки 27–27

```
27 Возвращает TSharedRef<ISlateIMChild>(AsShared())
```

<a id="sym-326866"></a>

## FSlateIMTableHeader::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 28 · prototype

```
void FSlateIMTableHeader::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326798)

<a id="sym-326867"></a>

## FSlateIMTableHeader::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 29 · prototype

```
void FSlateIMTableHeader::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326799)

<a id="sym-326868"></a>

## FSlateIMTableHeader::GetAsWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 31 · prototype

```
TSharedPtr<SWidget> FSlateIMTableHeader::GetAsWidget()
```

[Разбор связанной реализации](symbols-0327.md#sym-326800)

<a id="sym-326869"></a>

## FSlateIMTableHeader::GetOwningTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 33 · prototype

```
TSharedPtr<SImTableView> FSlateIMTableHeader::GetOwningTable() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326801)

<a id="sym-326870"></a>

## FSlateIMTableHeader::SetOwningTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 34 · prototype

```
void FSlateIMTableHeader::SetOwningTable(const TSharedPtr<SImTableView> & InOwningTable)
```

[Разбор связанной реализации](symbols-0327.md#sym-326805)

<a id="sym-326871"></a>

## SImTableHeader::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 46 · prototype

```
void SImTableHeader::Construct(const SHeaderRow::FArguments & InArgs,const TSharedRef<FSlateIMTableHeader> InHeader)
```

[Разбор связанной реализации](symbols-0327.md#sym-326860)

<a id="sym-326872"></a>

## SImTableHeader::GetHeader

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 48 · prototype

```
TSharedPtr<FSlateIMTableHeader> SImTableHeader::GetHeader() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326861)

<a id="sym-326873"></a>

## FSlateIMRowExpansionStateData::HasSavedExpansionState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 58 · prototype

```
bool FSlateIMRowExpansionStateData::HasSavedExpansionState(uint32 InRowId) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326802)

<a id="sym-326874"></a>

## FSlateIMRowExpansionStateData::GetSavedExpansionState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 59 · prototype

```
bool FSlateIMRowExpansionStateData::GetSavedExpansionState(uint32 InRowId,bool bDefaultState=true) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326803)

<a id="sym-326875"></a>

## FSlateIMRowExpansionStateData::SetSavedExpansionState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 60 · prototype

```
void FSlateIMRowExpansionStateData::SetSavedExpansionState(uint32 InRowId,bool bState)
```

[Разбор связанной реализации](symbols-0327.md#sym-326804)

<a id="sym-326876"></a>

## FSlateIMTableRow::GetDebugName

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 76 · function

```
FString FSlateIMTableRow::GetDebugName()
```

AST · строки 76–76

```
76 Возвращает GetTypeId().ToString()
```

<a id="sym-326877"></a>

## FSlateIMTableRow::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 77 · function

```
int32 FSlateIMTableRow::GetNumChildren()
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает Children.Num()
```

<a id="sym-326878"></a>

## FSlateIMTableRow::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 78 · function

```
FSlateIMChild FSlateIMTableRow::GetChild(int32 Index)
```

AST · строки 78–78

```
78 Возвращает Children.IsValidIndex(Index) ? Children[Index] : nullptr
```

<a id="sym-326879"></a>

## FSlateIMTableRow::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 79 · function

```
FSlateIMChild FSlateIMTableRow::GetContainer()
```

AST · строки 79–79

```
79 Возвращает TSharedRef<ISlateIMChild>(AsShared())
```

<a id="sym-326880"></a>

## FSlateIMTableRow::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 80 · prototype

```
void FSlateIMTableRow::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326806)

<a id="sym-326881"></a>

## FSlateIMTableRow::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 81 · prototype

```
void FSlateIMTableRow::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326807)

<a id="sym-326882"></a>

## FSlateIMTableRow::GetAsWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 82 · prototype

```
TSharedPtr<SWidget> FSlateIMTableRow::GetAsWidget()
```

[Разбор связанной реализации](symbols-0327.md#sym-326808)

<a id="sym-326883"></a>

## FSlateIMTableRow::GetRowId

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 84 · function

```
uint32 FSlateIMTableRow::GetRowId() const
```

AST · строки 84–84

```
84 Возвращает RowId
```

<a id="sym-326884"></a>

## FSlateIMTableRow::SetRowId

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 85 · function

```
void FSlateIMTableRow::SetRowId(uint32 InRowId)
```

Выполняет присваивание RowId из InRowId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в RowId значение InRowId
```

<a id="sym-326885"></a>

## FSlateIMTableRow::GetChildRows

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 87 · prototype

```
void FSlateIMTableRow::GetChildRows(TArray<TSharedRef<FSlateIMTableRow>> & OutRows) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326809)

<a id="sym-326886"></a>

## FSlateIMTableRow::GetParent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 89 · prototype

```
TSharedPtr<ISlateIMContainer> FSlateIMTableRow::GetParent() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326810)

<a id="sym-326887"></a>

## FSlateIMTableRow::SetParent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 90 · prototype

```
void FSlateIMTableRow::SetParent(TSharedPtr<ISlateIMContainer> InParent)
```

[Разбор связанной реализации](symbols-0327.md#sym-326811)

<a id="sym-326888"></a>

## FSlateIMTableRow::CountCellWidgetsUpToIndex

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 92 · prototype

```
int32 FSlateIMTableRow::CountCellWidgetsUpToIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326812)

<a id="sym-326889"></a>

## FSlateIMTableRow::FindColumnIndex

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 93 · prototype

```
int32 FSlateIMTableRow::FindColumnIndex(const FName & ColumnName) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326813)

<a id="sym-326890"></a>

## FSlateIMTableRow::GetCellWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 95 · prototype

```
TSharedRef<SWidget> FSlateIMTableRow::GetCellWidget(int32 CellIndex) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326814)

<a id="sym-326891"></a>

## FSlateIMTableRow::GetColumnCount

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 97 · function

```
int32 FSlateIMTableRow::GetColumnCount() const
```

AST · строки 97–97

```
97 Возвращает ColumnCount
```

<a id="sym-326892"></a>

## FSlateIMTableRow::UpdateColumnCount

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 98 · prototype

```
void FSlateIMTableRow::UpdateColumnCount(int32 NewColumnCount)
```

[Разбор связанной реализации](symbols-0327.md#sym-326815)

<a id="sym-326893"></a>

## FSlateIMTableRow::GetOwningTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 100 · prototype

```
TSharedPtr<SImTableView> FSlateIMTableRow::GetOwningTable() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326816)

<a id="sym-326894"></a>

## FSlateIMTableRow::SetOwningTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 101 · prototype

```
void FSlateIMTableRow::SetOwningTable(const TSharedPtr<SImTableView> & InOwningTable)
```

[Разбор связанной реализации](symbols-0327.md#sym-326817)

<a id="sym-326895"></a>

## FSlateIMTableRow::IsExpanded

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 103 · prototype

```
bool FSlateIMTableRow::IsExpanded()
```

[Разбор связанной реализации](symbols-0327.md#sym-326818)

<a id="sym-326896"></a>

## FSlateIMTableRow::HasChildRows

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 104 · prototype

```
bool FSlateIMTableRow::HasChildRows() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326819)

<a id="sym-326897"></a>

## FSlateIMTableRow::ShouldDisplayExpander

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 105 · prototype

```
bool FSlateIMTableRow::ShouldDisplayExpander() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326820)

<a id="sym-326898"></a>

## FSlateIMTableRow::AreTableRowContentsRequired

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 106 · prototype

```
bool FSlateIMTableRow::AreTableRowContentsRequired()
```

[Разбор связанной реализации](symbols-0327.md#sym-326821)

<a id="sym-326899"></a>

## SImTableRow::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 121 · prototype

```
void SImTableRow::Construct(const FSuperRowType::FArguments & InArgs,const TSharedRef<SImTableView> & InOwnerTableView,const TSharedRef<FSlateIMTableRow> & InTableRow)
```

[Разбор связанной реализации](symbols-0327.md#sym-326823)

<a id="sym-326900"></a>

## SImTableRow::GenerateWidgetForColumn

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 123 · prototype

```
TSharedRef<SWidget> SImTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0327.md#sym-326824)

<a id="sym-326901"></a>

## FSlateIMTableBody::GetDebugName

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 141 · function

```
FString FSlateIMTableBody::GetDebugName()
```

AST · строки 141–141

```
141 Возвращает GetTypeId().ToString()
```

<a id="sym-326902"></a>

## FSlateIMTableBody::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 142 · function

```
int32 FSlateIMTableBody::GetNumChildren()
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает Children.Num()
```

<a id="sym-326903"></a>

## FSlateIMTableBody::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 143 · function

```
FSlateIMChild FSlateIMTableBody::GetChild(int32 Index)
```

AST · строки 143–143

```
143 Возвращает Children.IsValidIndex(Index) ? FSlateIMChild(Children[Index]) : nullptr
```

<a id="sym-326904"></a>

## FSlateIMTableBody::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 144 · function

```
FSlateIMChild FSlateIMTableBody::GetContainer()
```

AST · строки 144–144

```
144 Возвращает TSharedRef<ISlateIMChild>(AsShared())
```

<a id="sym-326905"></a>

## FSlateIMTableBody::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 145 · prototype

```
void FSlateIMTableBody::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326825)

<a id="sym-326906"></a>

## FSlateIMTableBody::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 146 · prototype

```
void FSlateIMTableBody::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326826)

<a id="sym-326907"></a>

## FSlateIMTableBody::GetAsWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 147 · function

```
TSharedPtr<SWidget> FSlateIMTableBody::GetAsWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 147–147

```
147 Возвращает nullptr
```

<a id="sym-326908"></a>

## FSlateIMTableBody::GetOwningTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 149 · prototype

```
TSharedPtr<SImTableView> FSlateIMTableBody::GetOwningTable() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326827)

<a id="sym-326909"></a>

## FSlateIMTableBody::SetOwningTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 150 · prototype

```
void FSlateIMTableBody::SetOwningTable(const TSharedPtr<SImTableView> & InOwningTable)
```

[Разбор связанной реализации](symbols-0327.md#sym-326828)

<a id="sym-326910"></a>

## FSlateIMTableBody::GetRow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 152 · prototype

```
TSharedPtr<FSlateIMTableRow> FSlateIMTableBody::GetRow(int32 Index)
```

[Разбор связанной реализации](symbols-0327.md#sym-326829)

<a id="sym-326911"></a>

## FSlateIMTableBody::IsTree

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 154 · prototype

```
bool FSlateIMTableBody::IsTree() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326830)

<a id="sym-326912"></a>

## FSlateIMTableBody::GetTableRows

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 156 · prototype

```
const TArray<TSharedRef<FSlateIMTableRow>> & FSlateIMTableBody::GetTableRows() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326831)

<a id="sym-326913"></a>

## SImTableView::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 176 · prototype

```
void SImTableView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0327.md#sym-326833)

<a id="sym-326914"></a>

## SImTableView::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 178 · function

```
int32 SImTableView::GetNumChildren()
```

AST · строки 178–178

```
178 Возвращает 2
```

<a id="sym-326915"></a>

## SImTableView::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 179 · prototype

```
FSlateIMChild SImTableView::GetChild(int32 Index)
```

[Разбор связанной реализации](symbols-0327.md#sym-326834)

<a id="sym-326916"></a>

## SImTableView::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 180 · function

```
FSlateIMChild SImTableView::GetContainer()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает AsShared()
```

<a id="sym-326917"></a>

## SImTableView::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 181 · prototype

```
void SImTableView::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326835)

<a id="sym-326918"></a>

## SImTableView::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 182 · prototype

```
void SImTableView::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326836)

<a id="sym-326919"></a>

## SImTableView::GetNumLiveWidgets

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 184 · prototype

```
float SImTableView::GetNumLiveWidgets() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326837)

<a id="sym-326920"></a>

## SImTableView::GetHeader

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 186 · prototype

```
TSharedPtr<FSlateIMTableHeader> SImTableView::GetHeader() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326838)

<a id="sym-326921"></a>

## SImTableView::GetBody

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 187 · prototype

```
TSharedPtr<FSlateIMTableBody> SImTableView::GetBody() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326839)

<a id="sym-326922"></a>

## SImTableView::AddColumn

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 189 · prototype

```
void SImTableView::AddColumn(const FName & ColumnID,const FStringView & ColumnToolTip,const FSlateIMSlotData & SlotData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326840)

<a id="sym-326923"></a>

## SImTableView::GetColumnCount

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 191 · function

```
int32 SImTableView::GetColumnCount() const
```

AST · строки 191–191

```
191 Возвращает ColumnCount
```

<a id="sym-326924"></a>

## SImTableView::EndColumnUpdates

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 193 · prototype

```
void SImTableView::EndColumnUpdates()
```

[Разбор связанной реализации](symbols-0327.md#sym-326841)

<a id="sym-326925"></a>

## SImTableView::BeginTableUpdates

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 195 · prototype

```
void SImTableView::BeginTableUpdates()
```

[Разбор связанной реализации](symbols-0327.md#sym-326842)

<a id="sym-326926"></a>

## SImTableView::EndTableUpdates

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 196 · prototype

```
void SImTableView::EndTableUpdates()
```

[Разбор связанной реализации](symbols-0327.md#sym-326843)

<a id="sym-326927"></a>

## SImTableView::BeginTableContent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 198 · prototype

```
void SImTableView::BeginTableContent()
```

[Разбор связанной реализации](symbols-0327.md#sym-326844)

<a id="sym-326928"></a>

## SImTableView::UpdateColumns

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 200 · prototype

```
void SImTableView::UpdateColumns()
```

[Разбор связанной реализации](symbols-0327.md#sym-326845)

<a id="sym-326929"></a>

## SImTableView::SetTableRowStyle

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 202 · prototype

```
void SImTableView::SetTableRowStyle(const FTableRowStyle * InRowStyle)
```

[Разбор связанной реализации](symbols-0327.md#sym-326846)

<a id="sym-326930"></a>

## SImTableView::IsTree

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 205 · prototype

```
bool SImTableView::IsTree() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326847)

Комментарий исходника

```
A table is a tree if any of its rows has children
```

<a id="sym-326931"></a>

## SImTableView::RequestRefresh

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 207 · prototype

```
void SImTableView::RequestRefresh()
```

[Разбор связанной реализации](symbols-0327.md#sym-326848)

<a id="sym-326932"></a>

## SImTableView::RequestRebuild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 208 · prototype

```
void SImTableView::RequestRebuild()
```

[Разбор связанной реализации](symbols-0327.md#sym-326849)

<a id="sym-326933"></a>

## SImTableView::GenerateRow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 210 · prototype

```
TSharedRef<ITableRow> SImTableView::GenerateRow(TSharedRef<FSlateIMTableRow> InTableRow,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0327.md#sym-326850)

<a id="sym-326934"></a>

## SImTableView::GatherChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 212 · prototype

```
void SImTableView::GatherChildren(TSharedRef<FSlateIMTableRow> Row,TArray<TSharedRef<FSlateIMTableRow>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326851)

<a id="sym-326935"></a>

## SImTableView::GetRow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 214 · prototype

```
TSharedPtr<FSlateIMTableRow> SImTableView::GetRow(int32 Index)
```

[Разбор связанной реализации](symbols-0327.md#sym-326852)

<a id="sym-326936"></a>

## SImTableView::GetRowLinearizedIndex

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 216 · prototype

```
int32 SImTableView::GetRowLinearizedIndex(const TSharedRef<FSlateIMTableRow> & Row) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326853)

<a id="sym-326937"></a>

## SImTableView::IsSameColumnCount

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 218 · prototype

```
bool SImTableView::IsSameColumnCount(const TSharedRef<FSlateIMTableRow> & Row) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326854)

<a id="sym-326938"></a>

## SImTableView::FindColumnIndex

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 219 · prototype

```
int32 SImTableView::FindColumnIndex(const FName & ColumnName) const
```

[Разбор связанной реализации](symbols-0327.md#sym-326855)

<a id="sym-326939"></a>

## SImTableView::OnRowAdded

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 221 · prototype

```
void SImTableView::OnRowAdded()
```

[Разбор связанной реализации](symbols-0327.md#sym-326856)

<a id="sym-326940"></a>

## SImTableView::GetRowCount

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 222 · prototype

```
int32 SImTableView::GetRowCount() const
```

[Разбор связанной реализации](symbols-0327.md#sym-326857)

<a id="sym-326941"></a>

## SImTableView::AddColumn_Internal

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 225 · prototype

```
void SImTableView::AddColumn_Internal(const FName & ColumnId,const FStringView & ColumnToolTip,const FSlateIMSlotData & SlotData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326858)

<a id="sym-326942"></a>

## SImTableView::HandleOnExpansionChanged

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 227 · prototype

```
void SImTableView::HandleOnExpansionChanged(TSharedRef<FSlateIMTableRow> InItem,bool bInExpanded)
```

[Разбор связанной реализации](symbols-0327.md#sym-326859)

<a id="sym-326943"></a>

## SImTableView::FRowSource::FRowSource

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 235 · function

```
SImTableView::FRowSource::FRowSource(SImTableView & InOwningTable)
```

AST · строки 235–237

```
236 Инициализирует — : OwningTable(InOwningTable)
237 Пустое тело функции.
```

<a id="sym-326944"></a>

## SImTableView::FRowSource::GetItems

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 239 · function

```
const TArrayView<const TSharedRef<FSlateIMTableRow>> SImTableView::FRowSource::GetItems() const
```

AST · строки 239–247

```
241 Если (TSharedPtr<FSlateIMTableBody> BodyLocal = OwningTable.GetBody())
243   Возвращает BodyLocal->GetTableRows()
246 Возвращает {}
```

<a id="sym-326945"></a>

## SImTableView::FRowSource::IsSame

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImTableView.h, строка 249 · function

```
bool SImTableView::FRowSource::IsSame(const void * RawPointer) const
```

Результат определяет оператор == для левого операнда this и правого операнда RawPointer.

AST · строки 249–252

```
251 Возвращает this == RawPointer
```

<a id="sym-326946"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImWrapBox.cpp, строка 8 · function

```
SLATE_IMPLEMENT_WIDGET(SImWrapBox)
```

Границы Ctags · строки 8–12

```
11 Пустое тело функции.
```

<a id="sym-326947"></a>

## SImWrapBox::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImWrapBox.cpp, строка 14 · function

```
int32 SImWrapBox::GetNumChildren()
```

AST · строки 14–17

```
16 Возвращает GetChildren()->Num()
```

<a id="sym-326948"></a>

## SImWrapBox::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImWrapBox.cpp, строка 19 · function

```
FSlateIMChild SImWrapBox::GetChild(int32 Index)
```

AST · строки 19–35

```
21 Если (Index >= 0 && Index < GetNumChildren())
23   Объявляет — TSharedRef<SWidget> Child = GetChildren()->GetChildAt(Index);
25   Если (Child->GetWidgetClass().GetWidgetType() == SBox::StaticWidgetClass().GetWidgetType())
27     Объявляет — TSharedRef<SBox> SlotBox = StaticCastSharedRef<SBox>(Child);
28     Записывает в Child значение (SlotBox->GetChildren() && SlotBox->GetChildren()->Num() > 0) ? SlotBox->GetChildren()->GetChildAt(0) : SNullWidget::NullWidget
31   Возвращает Child
34 Возвращает nullptr
```

<a id="sym-326949"></a>

## SImWrapBox::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImWrapBox.cpp, строка 37 · function

```
void SImWrapBox::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

AST · строки 37–43

```
39 Цикл — for (int32 IndexToRemove = GetChildren()->Num() - 1; IndexToRemove > LastUsedChildIndex; --IndexToRemove)
41   Вызывает RemoveSlot(GetChildren()->GetChildAt(IndexToRemove))
```

<a id="sym-326950"></a>

## SImWrapBox::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImWrapBox.cpp, строка 45 · function

```
void SImWrapBox::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

AST · строки 45–84

```
47 Объявляет — SWrapBox::FSlot* Slot = nullptr;
49 Если (Index >= 0 && Index < GetChildren()->Num())
51   Записывает в Slot значение &static_cast<SWrapBox::FSlot&>(const_cast<FSlotBase&>(GetChildren()->GetSlotAt(Index)))
53 Иначе
55   Вызывает AddSlot().Expose(Slot)
58 Вызывает Slot->SetHorizontalAlignment(AlignmentData.HorizontalAlignment)
59 Вызывает Slot->SetVerticalAlignment(AlignmentData.VerticalAlignment)
60 Вызывает Slot->SetPadding(AlignmentData.Padding)
61 Если (Slot->GetWidget()->GetWidgetClass().GetWidgetType() != SBox::StaticWidgetClass().GetWidgetType())
63   Операция — (*Slot) [ SNew(SBox) .MinDesiredWidth(AlignmentData.MinWidth > 0 ? AlignmentData.MinWidth : FOptionalSize()) .MinDesiredHeight(AlignmentData.MinHeight > 0 ? AlignmentData.MinHeight : FOptionalSize()) .MaxDesiredWidth(AlignmentData.MaxWidth > 0 ? AlignmentData.MaxWidth : FOptionalSize()) .MaxDesiredHeight(AlignmentData.MaxHeight > 0 ? AlignmentData.MaxHeight : FOptionalSize()) [ Child.GetWidgetRef() ] ]
75 Иначе
77   Объявляет — TSharedRef<SBox> SlotBox = StaticCastSharedRef<SBox>(Slot->GetWidget());
78   Вызывает SlotBox->SetMinDesiredWidth(AlignmentData.MinWidth > 0 ? AlignmentData.MinWidth : FOptionalSize())
79   Вызывает SlotBox->SetMinDesiredHeight(AlignmentData.MinHeight > 0 ? AlignmentData.MinHeight : FOptionalSize())
80   Вызывает SlotBox->SetMaxDesiredWidth(AlignmentData.MaxWidth > 0 ? AlignmentData.MaxWidth : FOptionalSize())
81   Вызывает SlotBox->SetMaxDesiredHeight(AlignmentData.MaxHeight > 0 ? AlignmentData.MaxHeight : FOptionalSize())
82   Вызывает SlotBox->SetContent(Child.GetWidgetRef())
```

<a id="sym-326951"></a>

## SImWrapBox::GetNumChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImWrapBox.h, строка 15 · prototype

```
int32 SImWrapBox::GetNumChildren()
```

[Разбор связанной реализации](symbols-0327.md#sym-326947)

<a id="sym-326952"></a>

## SImWrapBox::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImWrapBox.h, строка 16 · prototype

```
FSlateIMChild SImWrapBox::GetChild(int32 Index)
```

[Разбор связанной реализации](symbols-0327.md#sym-326948)

<a id="sym-326953"></a>

## SImWrapBox::GetContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImWrapBox.h, строка 18 · function

```
FSlateIMChild SImWrapBox::GetContainer()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает AsShared()
```

<a id="sym-326954"></a>

## SImWrapBox::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImWrapBox.h, строка 23 · prototype

```
void SImWrapBox::RemoveUnusedChildren(int32 LastUsedChildIndex)
```

[Разбор связанной реализации](symbols-0327.md#sym-326949)

<a id="sym-326955"></a>

## SImWrapBox::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Containers/SImWrapBox.h, строка 25 · prototype

```
void SImWrapBox::UpdateChild(FSlateIMChild Child,int32 Index,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0327.md#sym-326950)

<a id="sym-326956"></a>

## SlateIM::Canvas::GetCanvasBrush

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 28 · function

```
const FSlateBrush * SlateIM::Canvas::GetCanvasBrush(const TSharedRef<SImage> & CanvasImage,TWeakObjectPtr<UObject> WorldContextWeak,int32 Width,int32 Height)
```

AST · строки 28–95

```
31 Объявляет — UCanvasRenderTarget2D* CanvasRenderTarget = nullptr;
32 Объявляет — TSharedPtr<FSlateIMPinnedImageResourceDataStore> CanvasResource = CanvasImage->GetMetaData<FSlateIMPinnedImageResourceDataStore>();
34 Если (!CanvasResource)
36   Записывает в CanvasRenderTarget значение UCanvasRenderTarget2D::CreateCanvasRenderTarget2D( WorldContextWeak.Get(), UCanvasRenderTarget2D::StaticClass(), Width, Height )
43   Если (!CanvasRenderTarget)
45     Возвращает nullptr
48   Объявляет — FSlateBrush Brush;
49   Вызывает Brush.SetResourceObject(CanvasRenderTarget)
50   Записывает в Brush.ImageSize значение FVector2D(Width, Height)
52   Записывает в CanvasResource значение MakeShared<FSlateIMPinnedImageResourceDataStore>(FPinnedImageResource{ Brush, TStrongObjectPtr<UObject>(CanvasRenderTarget) })
53   Вызывает CanvasImage->AddMetadata(CanvasResource.ToSharedRef())
55 Иначе
57   Записывает в CanvasRenderTarget значение Cast<UCanvasRenderTarget2D>(CanvasResource->Data.PinnedResource.Get())
59   Если (!CanvasRenderTarget)
61     Возвращает nullptr
64   Объявляет — FIntPoint CurrentSize;
65   Вызывает CanvasRenderTarget->GetSize(CurrentSize.X, CurrentSize.Y)
67   Если (CurrentSize.X != Width || CurrentSize.Y != Height)
69     Вызывает CanvasRenderTarget->ResizeTarget(Width, Height)
70     Вызывает CanvasResource->Data.Brush.SetImageSize(FVector2D(Width, Height))
75 Объявляет — USlateIMEngineCanvasDrawCommandList* UpdateContainer = nullptr;
76 Объявляет — TSharedPtr<FSlateIMPinnedObjectResourceDataStore> UpdateResource = CanvasImage->GetMetaData<FSlateIMPinnedObjectResourceDataStore>();
78 Если (!UpdateResource)
80   Записывает в UpdateContainer значение NewObject<USlateIMEngineCanvasDrawCommandList>()
81   Записывает в UpdateResource значение MakeShared<FSlateIMPinnedObjectResourceDataStore>(FPinnedObjectResource{ TStrongObjectPtr<UObject>(UpdateContainer) })
82   Вызывает CanvasImage->AddMetadata(UpdateResource.ToSharedRef())
84 Иначе
86   Записывает в UpdateContainer значение CastChecked<USlateIMEngineCanvasDrawCommandList>(UpdateResource->Data.PinnedResource.Get())
89 Вызывает CanvasRenderTarget->OnCanvasRenderTargetUpdate.Clear()
90 Вызывает CanvasRenderTarget->OnCanvasRenderTargetUpdate.AddDynamic(UpdateContainer, &USlateIMEngineCanvasDrawCommandList::ProcessCommands)
94 Возвращает &CanvasResource->Data.Brush
```

<a id="sym-326957"></a>

## SlateIM::Canvas::GetCanvasCommandList

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 97 · function

```
USlateIMEngineCanvasDrawCommandList * SlateIM::Canvas::GetCanvasCommandList()
```

AST · строки 97–115

```
99 Объявляет — TSharedPtr<SImCompoundWidget> CanvasContainer = FSlateIMManager::Get().GetCurrentContainer<SImCompoundWidget>();
101 Если (CanvasContainer && CanvasContainer->GetTag() == CanvasContainerTag)
103   Если (TSharedPtr<SImage> CanvasImage = StaticCastSharedPtr<SImage>(CanvasContainer->GetChild(0).GetWidget()))
105     Если (TSharedPtr<FSlateIMPinnedObjectResourceDataStore> CanvasResource = CanvasImage->GetMetaData<FSlateIMPinnedObjectResourceDataStore>())
107       Возвращает CastChecked<USlateIMEngineCanvasDrawCommandList>(CanvasResource->Data.PinnedResource.Get())
112 Вызывает ensureAlwaysMsgf(false, TEXT("Current container should be a canvas - Is there a missing SlateIM::Canvas::BeginCanvas() statement?"))
114 Возвращает nullptr
```

<a id="sym-326958"></a>

## SlateIM::Canvas::BeginCanvas

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 117 · function

```
void SlateIM::Canvas::BeginCanvas(int32 Width,int32 Height,const FCanvasParams & CanvasParams)
```

AST · строки 117–139

```
119 Вызывает BeginContainer()
122 Объявляет — TSharedPtr<SImCompoundWidget> CanvasContainer = FSlateIMManager::Get().GetCurrentContainer<SImCompoundWidget>();
123 Вызывает CanvasContainer->SetTag(CanvasContainerTag)
124 Вызывает CanvasContainer->SetBackgroundImage(nullptr)
125 Вызывает CanvasContainer->SetAbsorbMouse(false)
127 Объявляет — auto GetBrush = [WorldContextWeak = TWeakObjectPtr<UObject>(CanvasParams.WorldContext), Width, Height] (const TSharedRef<SImage>& ImageWidget) -> const FSlateBrush* { return GetCanvasBrush(ImageWidget, WorldContextWeak, Width, Height); };
133 Вызывает Image_Internal({.ColorAndOpacity = CanvasParams.ColorAndOpacity, .DesiredSize = CanvasParams.DesiredSize}, GetBrush)
135 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
137   Вызывает CommandList->SetUpdateType(CanvasParams.UpdateType)
```

<a id="sym-326959"></a>

## SlateIM::Canvas::BeginCanvas::__anon28b951290102

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 129 · function

```
const FSlateBrush * SlateIM::Canvas::BeginCanvas::__anon28b951290102(const TSharedRef<SImage>& ImageWidget)
```

Лямбда AST · строки 129–131

```
127 Захват лямбды — [WorldContextWeak = TWeakObjectPtr<UObject>(CanvasParams.WorldContext), Width, Height]
130 Возвращает GetCanvasBrush(ImageWidget, WorldContextWeak, Width, Height)
```

<a id="sym-326960"></a>

## SlateIM::Canvas::EndCanvas

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 141 · function

```
void SlateIM::Canvas::EndCanvas()
```

AST · строки 141–181

```
143 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
145   Если (!CommandList->NeedsUpdate())
147     Вызывает EndContainer()
148     Завершает вызов без значения
152 Объявляет — TSharedPtr<SImCompoundWidget> CanvasContainer = FSlateIMManager::Get().GetCurrentContainer<SImCompoundWidget>();
154 Если (CanvasContainer && CanvasContainer->GetTag() == CanvasContainerTag)
156   Объявляет — bool bUpdated = false;
158   Если (TSharedPtr<SImage> CanvasImage = StaticCastSharedPtr<SImage>(CanvasContainer->GetChild(0).GetWidget()))
160     Если (TSharedPtr<FSlateIMPinnedImageResourceDataStore> CanvasResource = CanvasImage->GetMetaData<FSlateIMPinnedImageResourceDataStore>())
162       Если (UCanvasRenderTarget2D* CanvasRenderTarget = CastChecked<UCanvasRenderTarget2D>(CanvasResource->Data.PinnedResource.Get()))
164         Вызывает CanvasRenderTarget->UpdateResourceWithParams(UTexture::EUpdateResourceFlags::None)
165         Записывает в bUpdated значение true
170   Если (!bUpdated)
172     Вызывает ensureAlwaysMsgf(false, TEXT("Internal error."))
175   Вызывает EndContainer()
177 Иначе
179   Вызывает ensureAlwaysMsgf(false, TEXT("Current container should be a canvas - Is there a missing SlateIM::Canvas::BeginCanvas() statement?"))
```

<a id="sym-326961"></a>

## SlateIM::Canvas::Invalidate

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 183 · function

```
void SlateIM::Canvas::Invalidate()
```

AST · строки 183–189

```
185 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
187   Вызывает CommandList->Invalidate()
```

<a id="sym-326962"></a>

## SlateIM::Canvas::SetClip

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 191 · function

```
void SlateIM::Canvas::SetClip(const FVector2f & ClipPosition)
```

AST · строки 191–202

```
193 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
195   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [ClipPosition](UCanvas* InCanvas) { InCanvas->SetClip(ClipPosition.X, ClipPosition.Y); } ))
```

<a id="sym-326963"></a>

## SlateIM::Canvas::SetClip::__anon28b951290202

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 197 · function

```
SlateIM::Canvas::SetClip::__anon28b951290202(UCanvas* InCanvas)
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [ClipPosition]
198 Вызывает InCanvas->SetClip(ClipPosition.X, ClipPosition.Y)
```

<a id="sym-326964"></a>

## SlateIM::Canvas::SetDrawColor

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 204 · function

```
void SlateIM::Canvas::SetDrawColor(const FLinearColor & Color)
```

AST · строки 204–215

```
206 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
208   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [Color](UCanvas* InCanvas) { InCanvas->SetLinearDrawColor(Color); } ))
```

<a id="sym-326965"></a>

## SlateIM::Canvas::SetDrawColor::__anon28b951290302

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 210 · function

```
SlateIM::Canvas::SetDrawColor::__anon28b951290302(UCanvas* InCanvas)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [Color]
211 Вызывает InCanvas->SetLinearDrawColor(Color)
```

<a id="sym-326966"></a>

## SlateIM::Canvas::SetDrawColor

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 217 · function

```
void SlateIM::Canvas::SetDrawColor(const FColor & Color)
```

AST · строки 217–228

```
219 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
221   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [Color](UCanvas* InCanvas) { InCanvas->SetDrawColor(Color); } ))
```

<a id="sym-326967"></a>

## SlateIM::Canvas::SetDrawColor::__anon28b951290402

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 223 · function

```
SlateIM::Canvas::SetDrawColor::__anon28b951290402(UCanvas* InCanvas)
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [Color]
224 Вызывает InCanvas->SetDrawColor(Color)
```

<a id="sym-326968"></a>

## SlateIM::Canvas::DrawItem

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 230 · function

```
void SlateIM::Canvas::DrawItem(TSharedRef<FCanvasItem> ItemPtr,const FVector2f & CanvasPosition)
```

AST · строки 230–241

```
232 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
234   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [ItemPtr, CanvasPosition](UCanvas* InCanvas) { InCanvas->DrawItem(*ItemPtr, CanvasPosition.X, CanvasPosition.Y); } ))
```

<a id="sym-326969"></a>

## SlateIM::Canvas::DrawItem::__anon28b951290502

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 236 · function

```
SlateIM::Canvas::DrawItem::__anon28b951290502(UCanvas* InCanvas)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [ItemPtr, CanvasPosition]
237 Вызывает InCanvas->DrawItem(*ItemPtr, CanvasPosition.X, CanvasPosition.Y)
```

<a id="sym-326970"></a>

## SlateIM::Canvas::DrawIcon

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 243 · function

```
void SlateIM::Canvas::DrawIcon(const FCanvasIcon & Icon,const FVector2f & CanvasPosition,const FVector2f & Scale)
```

AST · строки 243–259

```
245 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
247   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [Icon, CanvasPosition, Scale](UCanvas* InCanvas) { InCanvas->DrawScaledIcon( Icon, CanvasPosition.X, CanvasPosition.Y, FVector(Scale.X, Scale.Y, 1) ); } ))
```

<a id="sym-326971"></a>

## SlateIM::Canvas::DrawIcon::__anon28b951290602

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 249 · function

```
SlateIM::Canvas::DrawIcon::__anon28b951290602(UCanvas* InCanvas)
```

Лямбда AST · строки 249–256

```
248 Захват лямбды — [Icon, CanvasPosition, Scale]
250 Вызывает InCanvas->DrawScaledIcon( Icon, CanvasPosition.X, CanvasPosition.Y, FVector(Scale.X, Scale.Y, 1) )
```

<a id="sym-326972"></a>

## SlateIM::Canvas::DrawLine

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 261 · function

```
void SlateIM::Canvas::DrawLine(const FVector2D & CanvasPositionA,const FVector2D & CanvasPositionB,float Thickness,const FLinearColor & RenderColor)
```

AST · строки 261–277

```
263 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
265   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [CanvasPositionA, CanvasPositionB, Thickness, RenderColor](UCanvas* InCanvas) { InCanvas->K2_DrawLine( CanvasPositionA, CanvasPositionB, Thickness, RenderColor ); } ))
```

<a id="sym-326973"></a>

## SlateIM::Canvas::DrawLine::__anon28b951290702

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 267 · function

```
SlateIM::Canvas::DrawLine::__anon28b951290702(UCanvas* InCanvas)
```

Лямбда AST · строки 267–274

```
266 Захват лямбды — [CanvasPositionA, CanvasPositionB, Thickness, RenderColor]
268 Вызывает InCanvas->K2_DrawLine( CanvasPositionA, CanvasPositionB, Thickness, RenderColor )
```

<a id="sym-326974"></a>

## SlateIM::Canvas::DrawTexture

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 279 · function

```
void SlateIM::Canvas::DrawTexture(UTexture * RenderTexture,const FVector2D & CanvasPosition,const FVector2D & CanvasSize,const FTileRenderParams & RenderParams)
```

AST · строки 279–300

```
281 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
283   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [RenderTexture, CanvasPosition, CanvasSize, RenderParams](UCanvas* InCanvas) { InCanvas->K2_DrawTexture( RenderTexture, CanvasPosition, CanvasSize, RenderParams.UVPosition, RenderParams.UVSize, RenderParams.RenderColor, RenderParams.BlendMode, RenderParams.Rotation, RenderParams.PivotPoint ); } ))
```

<a id="sym-326975"></a>

## SlateIM::Canvas::DrawTexture::__anon28b951290802

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 285 · function

```
SlateIM::Canvas::DrawTexture::__anon28b951290802(UCanvas* InCanvas)
```

Лямбда AST · строки 285–297

```
284 Захват лямбды — [RenderTexture, CanvasPosition, CanvasSize, RenderParams]
286 Вызывает InCanvas->K2_DrawTexture( RenderTexture, CanvasPosition, CanvasSize, RenderParams.UVPosition, RenderParams.UVSize, RenderParams.RenderColor, RenderParams.BlendMode, RenderParams.Rotation, RenderParams.PivotPoint )
```

<a id="sym-326976"></a>

## SlateIM::Canvas::DrawMaterial

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 302 · function

```
void SlateIM::Canvas::DrawMaterial(UMaterialInterface * RenderMaterial,const FVector2D & CanvasPosition,const FVector2D & CanvasSize,const FTileRenderParams & RenderParams)
```

AST · строки 302–321

```
304 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
306   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [RenderMaterial, CanvasPosition, CanvasSize, RenderParams](UCanvas* InCanvas) { InCanvas->K2_DrawMaterial( RenderMaterial, CanvasPosition, CanvasSize, RenderParams.UVPosition, RenderParams.UVSize, RenderParams.Rotation, RenderParams.PivotPoint ); } ))
```

<a id="sym-326977"></a>

## SlateIM::Canvas::DrawMaterial::__anon28b951290902

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 308 · function

```
SlateIM::Canvas::DrawMaterial::__anon28b951290902(UCanvas* InCanvas)
```

Лямбда AST · строки 308–318

```
307 Захват лямбды — [RenderMaterial, CanvasPosition, CanvasSize, RenderParams]
309 Вызывает InCanvas->K2_DrawMaterial( RenderMaterial, CanvasPosition, CanvasSize, RenderParams.UVPosition, RenderParams.UVSize, RenderParams.Rotation, RenderParams.PivotPoint )
```

<a id="sym-326978"></a>

## SlateIM::Canvas::DrawText

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 323 · function

```
void SlateIM::Canvas::DrawText(UFont * RenderFont,const FString & RenderText,const FVector2D & CanvasPosition,const FTextRenderParams & RenderParams)
```

AST · строки 323–347

```
325 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
327   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [RenderFont, RenderText, CanvasPosition, RenderParams](UCanvas* InCanvas) { InCanvas->K2_DrawText( RenderFont, RenderText, CanvasPosition, RenderParams.Scale, RenderParams.RenderColor, RenderParams.Kerning, RenderParams.ShadowColor, RenderParams.ShadowOffset, RenderParams.bCentreX, RenderParams.bCentreY, RenderParams.bOutlined, RenderParams.OutlineColor ); } ))
```

<a id="sym-326979"></a>

## SlateIM::Canvas::DrawText::__anon28b951290a02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 329 · function

```
SlateIM::Canvas::DrawText::__anon28b951290a02(UCanvas* InCanvas)
```

Лямбда AST · строки 329–344

```
328 Захват лямбды — [RenderFont, RenderText, CanvasPosition, RenderParams]
330 Вызывает InCanvas->K2_DrawText( RenderFont, RenderText, CanvasPosition, RenderParams.Scale, RenderParams.RenderColor, RenderParams.Kerning, RenderParams.ShadowColor, RenderParams.ShadowOffset, RenderParams.bCentreX, RenderParams.bCentreY, RenderParams.bOutlined, RenderParams.OutlineColor )
```

<a id="sym-326980"></a>

## SlateIM::Canvas::DrawText

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 349 · function

```
void SlateIM::Canvas::DrawText(UFont * RenderFont,const FString & RenderText,const FVector2f & CanvasPosition,const FVector2f & Scale,const FFontRenderInfo & RenderInfo)
```

AST · строки 349–368

```
351 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
353   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [RenderFont, RenderText, CanvasPosition, Scale, RenderInfo](UCanvas* InCanvas) { InCanvas->DrawText( RenderFont, RenderText, CanvasPosition.X, CanvasPosition.Y, Scale.X, Scale.Y, RenderInfo ); } ))
```

<a id="sym-326981"></a>

## SlateIM::Canvas::DrawText::__anon28b951290b02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 355 · function

```
SlateIM::Canvas::DrawText::__anon28b951290b02(UCanvas* InCanvas)
```

Лямбда AST · строки 355–365

```
354 Захват лямбды — [RenderFont, RenderText, CanvasPosition, Scale, RenderInfo]
356 Вызывает InCanvas->DrawText( RenderFont, RenderText, CanvasPosition.X, CanvasPosition.Y, Scale.X, Scale.Y, RenderInfo )
```

<a id="sym-326982"></a>

## SlateIM::Canvas::DrawWrappedText

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 370 · function

```
void SlateIM::Canvas::DrawWrappedText(const UFont * RenderFont,const FString & RenderText,const FVector2f & CanvasPosition,bool bCenterTextX,bool bCenterTextY,const FVector2f & Scale,const FFontRenderInfo & RenderInfo)
```

AST · строки 370–396

```
372 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
374   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [RenderFont, RenderText, CanvasPosition, Scale, bCenterTextX, bCenterTextY, RenderInfo](UCanvas* InCanvas) { int32 outXL, outYL; InCanvas->WrappedPrint( /* Draw */ true, CanvasPosition.X, CanvasPosition.Y, outXL, outYL, RenderFont, Scale.X, Scale.Y, bCenterTextX, bCenterTextY, RenderText, RenderInfo ); } ))
```

<a id="sym-326983"></a>

## SlateIM::Canvas::DrawWrappedText::__anon28b951290c02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 376 · function

```
SlateIM::Canvas::DrawWrappedText::__anon28b951290c02(UCanvas* InCanvas)
```

Лямбда AST · строки 376–393

```
375 Захват лямбды — [RenderFont, RenderText, CanvasPosition, Scale, bCenterTextX, bCenterTextY, RenderInfo]
377 Объявляет — int32 outXL, outYL;
379 Вызывает InCanvas->WrappedPrint( /* Draw */ true, CanvasPosition.X, CanvasPosition.Y, outXL, outYL, RenderFont, Scale.X, Scale.Y, bCenterTextX, bCenterTextY, RenderText, RenderInfo )
```

<a id="sym-326984"></a>

## SlateIM::Canvas::DrawBorder

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 398 · function

```
void SlateIM::Canvas::DrawBorder(UTexture * BorderTexture,UTexture * BackgroundTexture,UTexture * LeftBorderTexture,UTexture * RightBorderTexture,UTexture * TopBorderTexture,UTexture * BottomBorderTexture,const FVector2D & CanvasPosition,const FVector2D & CanvasSize,const FBorderRenderParams & RenderParams)
```

AST · строки 398–427

```
400 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
402   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [BorderTexture,BackgroundTexture, LeftBorderTexture, RightBorderTexture, TopBorderTexture, BottomBorderTexture, CanvasPosition, CanvasSize, RenderParams](UCanvas* InCanvas) { InCanvas->K2_DrawBorder( BorderTexture, BackgroundTexture, LeftBorderTexture, RightBorderTexture, TopBorderTexture, BottomBorderTexture, CanvasPosition, CanvasSize, RenderParams.UVPosition, RenderParams.UVSize, RenderParams.RenderColor, RenderParams.BorderScale, RenderParams.BackgroundScale, RenderParams.Rotation, RenderParams.PivotPoint, RenderParams.CornerSize ); } ))
```

<a id="sym-326985"></a>

## SlateIM::Canvas::DrawBorder::__anon28b951290d02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 405 · function

```
SlateIM::Canvas::DrawBorder::__anon28b951290d02(UCanvas* InCanvas)
```

Лямбда AST · строки 405–424

```
403 Захват лямбды — [BorderTexture,BackgroundTexture, LeftBorderTexture, RightBorderTexture, TopBorderTexture, BottomBorderTexture, CanvasPosition, CanvasSize, RenderParams]
406 Вызывает InCanvas->K2_DrawBorder( BorderTexture, BackgroundTexture, LeftBorderTexture, RightBorderTexture, TopBorderTexture, BottomBorderTexture, CanvasPosition, CanvasSize, RenderParams.UVPosition, RenderParams.UVSize, RenderParams.RenderColor, RenderParams.BorderScale, RenderParams.BackgroundScale, RenderParams.Rotation, RenderParams.PivotPoint, RenderParams.CornerSize )
```

<a id="sym-326986"></a>

## SlateIM::Canvas::DrawBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 429 · function

```
void SlateIM::Canvas::DrawBox(const FVector2D & CanvasPosition,const FVector2D & CanvasSize,float Thickness,FLinearColor RenderColor)
```

AST · строки 429–445

```
431 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
433   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [CanvasPosition, CanvasSize, Thickness, RenderColor](UCanvas* InCanvas) { InCanvas->K2_DrawBox( CanvasPosition, CanvasSize, Thickness, RenderColor ); } ))
```

<a id="sym-326987"></a>

## SlateIM::Canvas::DrawBox::__anon28b951290e02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 435 · function

```
SlateIM::Canvas::DrawBox::__anon28b951290e02(UCanvas* InCanvas)
```

Лямбда AST · строки 435–442

```
434 Захват лямбды — [CanvasPosition, CanvasSize, Thickness, RenderColor]
436 Вызывает InCanvas->K2_DrawBox( CanvasPosition, CanvasSize, Thickness, RenderColor )
```

<a id="sym-326988"></a>

## SlateIM::Canvas::DrawTriangles

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 447 · function

```
void SlateIM::Canvas::DrawTriangles(UTexture * RenderTexture,TSharedRef<TArray<FCanvasUVTri>> Triangles)
```

AST · строки 447–458

```
449 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
451   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [RenderTexture, Triangles](UCanvas* InCanvas) { InCanvas->K2_DrawTriangle(RenderTexture, *Triangles); } ))
```

<a id="sym-326989"></a>

## SlateIM::Canvas::DrawTriangles::__anon28b951290f02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 453 · function

```
SlateIM::Canvas::DrawTriangles::__anon28b951290f02(UCanvas* InCanvas)
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — [RenderTexture, Triangles]
454 Вызывает InCanvas->K2_DrawTriangle(RenderTexture, *Triangles)
```

<a id="sym-326990"></a>

## SlateIM::Canvas::DrawMaterialTriangles

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 460 · function

```
void SlateIM::Canvas::DrawMaterialTriangles(UMaterialInterface * RenderMaterial,TSharedRef<TArray<FCanvasUVTri>> Triangles)
```

AST · строки 460–471

```
462 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
464   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [RenderMaterial, Triangles](UCanvas* InCanvas) { InCanvas->K2_DrawMaterialTriangle(RenderMaterial, *Triangles); } ))
```

<a id="sym-326991"></a>

## SlateIM::Canvas::DrawMaterialTriangles::__anon28b951291002

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 466 · function

```
SlateIM::Canvas::DrawMaterialTriangles::__anon28b951291002(UCanvas* InCanvas)
```

Лямбда AST · строки 466–468

```
465 Захват лямбды — [RenderMaterial, Triangles]
467 Вызывает InCanvas->K2_DrawMaterialTriangle(RenderMaterial, *Triangles)
```

<a id="sym-326992"></a>

## SlateIM::Canvas::DrawPolygon

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 473 · function

```
void SlateIM::Canvas::DrawPolygon(UTexture * RenderTexture,const FVector2D & CanvasPosition,const FVector2D & Radius,int32 NumberOfSides,FLinearColor RenderColor)
```

AST · строки 473–490

```
475 Если (USlateIMEngineCanvasDrawCommandList* CommandList = GetCanvasCommandList())
477   Вызывает CommandList->EnqueueCommand(USlateIMEngineCanvasDrawCommandList::FCanvasDrawCommand::CreateLambda( [RenderTexture, CanvasPosition, Radius, NumberOfSides, RenderColor](UCanvas* InCanvas) { InCanvas->K2_DrawPolygon( RenderTexture, CanvasPosition, Radius, NumberOfSides, RenderColor ); } ))
```

<a id="sym-326993"></a>

## SlateIM::Canvas::DrawPolygon::__anon28b951291102

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Canvas.cpp, строка 479 · function

```
SlateIM::Canvas::DrawPolygon::__anon28b951291102(UCanvas* InCanvas)
```

Лямбда AST · строки 479–487

```
478 Захват лямбды — [RenderTexture, CanvasPosition, Radius, NumberOfSides, RenderColor]
480 Вызывает InCanvas->K2_DrawPolygon( RenderTexture, CanvasPosition, Radius, NumberOfSides, RenderColor )
```

<a id="sym-326994"></a>

## SlateIM::BeginContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 18 · function

```
void SlateIM::BeginContainer()
```

AST · строки 18–35

```
20 Объявляет — TSharedPtr<SImCompoundWidget> ContainerWidget;
24 Объявляет — FWidgetScope<SImCompoundWidget> Scope;
25 Записывает в ContainerWidget значение Scope.GetWidget()
27 Если (!ContainerWidget)
29   Записывает в ContainerWidget значение SNew(SImCompoundWidget)
30   Вызывает Scope.UpdateWidget(ContainerWidget)
34 Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(ContainerWidget))
```

<a id="sym-326995"></a>

## SlateIM::EndContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 37 · function

```
void SlateIM::EndContainer()
```

AST · строки 37–40

```
39 Вызывает FSlateIMManager::Get().PopContainer<SImCompoundWidget>()
```

<a id="sym-326996"></a>

## SlateIM::BeginStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 42 · function

```
void SlateIM::BeginStack(EOrientation Orientation)
```

AST · строки 42–61

```
44 Объявляет — TSharedPtr<SImStackBox> ContainerWidget;
48 Объявляет — FWidgetScope<SImStackBox> Scope;
49 Записывает в ContainerWidget значение Scope.GetWidget()
51 Если (!ContainerWidget)
53   Записывает в ContainerWidget значение SNew(SImStackBox)
54   Вызывает Scope.UpdateWidget(ContainerWidget)
57 Вызывает ContainerWidget->SetOrientation(Orientation)
60 Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(ContainerWidget))
```

<a id="sym-326997"></a>

## SlateIM::EndStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 63 · function

```
void SlateIM::EndStack()
```

AST · строки 63–66

```
65 Вызывает FSlateIMManager::Get().PopContainer<SImStackBox>()
```

<a id="sym-326998"></a>

## SlateIM::BeginWrap

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 68 · function

```
void SlateIM::BeginWrap(EOrientation Orientation)
```

AST · строки 68–90

```
70 Объявляет — TSharedPtr<SImWrapBox> ContainerWidget;
74 Объявляет — FWidgetScope<SImWrapBox> Scope;
75 Записывает в ContainerWidget значение Scope.GetWidget()
77 Если (!ContainerWidget)
81   Записывает в ContainerWidget значение SNew(SImWrapBox)
82   Вызывает Scope.UpdateWidget(ContainerWidget)
85 Вызывает ContainerWidget->SetUseAllottedSize(true)
86 Вызывает ContainerWidget->SetOrientation(Orientation)
89 Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(ContainerWidget))
```

<a id="sym-326999"></a>

## SlateIM::EndWrap

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 92 · function

```
void SlateIM::EndWrap()
```

AST · строки 92–95

```
94 Вызывает FSlateIMManager::Get().PopContainer<SImWrapBox>()
```

<a id="sym-327000"></a>

## SlateIM::BeginHorizontalStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 97 · function

```
void SlateIM::BeginHorizontalStack(bool bMaximizeContent)
```

AST · строки 97–105

```
99 Если (bMaximizeContent)
101   Вызывает SlateIM::Maximize()
104 Вызывает BeginStack(Orient_Horizontal)
```

