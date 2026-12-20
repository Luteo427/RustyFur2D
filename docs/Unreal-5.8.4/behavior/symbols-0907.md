# Записи 906001–907000

[По модулям](README.md) · [Предыдущий том](symbols-0906.md) · [Следующий том](symbols-0908.md)

<a id="sym-906001"></a>

## FStormSyncAssetFolderContextMenu::GetDirtyAssets

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 58 · prototype

```
TArray<FAssetData> FStormSyncAssetFolderContextMenu::GetDirtyAssets(const TArray<FName> & InPackageNames,FText & OutDisabledReason)
```

[Разбор связанной реализации](symbols-0906.md#sym-905963)

Комментарий исходника

```
Static helper to check if a set of PackageNames contains any unsaved (dirty) assets, additionally returning a disabled reason
(useful for UI extensions and display tooltips) if there is any package names in dirty state.

@param InPackageNames List of package names to check for dirty state
@param OutDisabledReason FText with disabled reason and list of dirty package names displayed as a bullet list,
separated by new lines.

@return List of FAssetData with assets in dirty states, empty list otherwise
```

<a id="sym-906002"></a>

## FStormSyncAssetFolderContextMenu::RegisterMenus

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 62 · prototype

```
void FStormSyncAssetFolderContextMenu::RegisterMenus()
```

[Разбор связанной реализации](symbols-0906.md#sym-905965)

Комментарий исходника

```
Delegate handler to delay execution of menu extension until slate is ready
```

<a id="sym-906003"></a>

## FStormSyncAssetFolderContextMenu::PopulateAssetFolderContextMenu

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 65 · prototype

```
void FStormSyncAssetFolderContextMenu::PopulateAssetFolderContextMenu(UToolMenu * InMenu) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905968)

Комментарий исходника

```
Delegate to extend the content browser asset context menu
```

<a id="sym-906004"></a>

## FStormSyncAssetFolderContextMenu::PopulateAssetFileContextMenu

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 68 · prototype

```
void FStormSyncAssetFolderContextMenu::PopulateAssetFileContextMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0906.md#sym-905969)

Комментарий исходника

```
Delegate to extend the content browser asset context menu
```

<a id="sym-906005"></a>

## FStormSyncAssetFolderContextMenu::AddFileMenuOptions

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 71 · prototype

```
void FStormSyncAssetFolderContextMenu::AddFileMenuOptions(UToolMenu * InMenu,const TArray<FName> & InSelectedPackageNames)
```

[Разбор связанной реализации](symbols-0906.md#sym-905970)

Комментарий исходника

```
Extends menu with storm sync actions (when only files are selected)
```

<a id="sym-906006"></a>

## FStormSyncAssetFolderContextMenu::AddFolderMenuOptions

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 74 · prototype

```
void FStormSyncAssetFolderContextMenu::AddFolderMenuOptions(UToolMenu * InMenu,const TArray<FString> & InSelectedPackagePaths,const TArray<FString> & InSelectedAssetPackages)
```

[Разбор связанной реализации](symbols-0906.md#sym-905973)

Комментарий исходника

```
Extends menu with storm sync actions (when folders are selected)
```

<a id="sym-906007"></a>

## FStormSyncAssetFolderContextMenu::GetSelectedAssetsInPaths

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 77 · prototype

```
void FStormSyncAssetFolderContextMenu::GetSelectedAssetsInPaths(const TArray<FString> & InPaths,TArray<FName> & OutSelectedPackageNames)
```

[Разбор связанной реализации](symbols-0906.md#sym-905974)

Комментарий исходника

```
Asks asset registry for all the discovered files in the passed in paths (eg. folders)
```

<a id="sym-906008"></a>

## FStormSyncAssetFolderContextMenu::GetSelectedFilesAndFolders

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 80 · prototype

```
void FStormSyncAssetFolderContextMenu::GetSelectedFilesAndFolders(const UToolMenu * InMenu,TArray<FString> & OutSelectedPackagePaths,TArray<FString> & OutSelectedAssetPackages) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905975)

Комментарий исходника

```
Helper to return the list of selected assets and folders
```

<a id="sym-906009"></a>

## FStormSyncAssetFolderContextMenu::GetSelectedFiles

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 83 · prototype

```
void FStormSyncAssetFolderContextMenu::GetSelectedFiles(const UToolMenu * InMenu,TArray<FString> & OutSelectedAssetPackages) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905976)

Комментарий исходника

```
Helper to return the list of selected assets
```

<a id="sym-906010"></a>

## FStormSyncAssetFolderContextMenu::GetSelectedFiles

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 86 · prototype

```
void FStormSyncAssetFolderContextMenu::GetSelectedFiles(const UToolMenu * InMenu,TArray<FName> & OutSelectedAssetPackages) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905977)

Комментарий исходника

```
Helper to return the list of selected assets (as FNames)
```

<a id="sym-906011"></a>

## FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuEntries

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 106 · prototype

```
void FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuEntries(FMenuBuilder & InMenuBuilder,TArray<FName> InPackageNames,const bool bInIsPushing) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905979)

Комментарий исходника

```
Context menu builder helper to build submenu entries for Push and Pull actions

This will create a single menu entry if no registered connection is currently detected with a
"No valid connections currently detected on the network." message.

And create a menu entry for each registered connection if we have any. Both the UIAction delegate for the entry and their label
depends on bInIsPushing value.

The enabled / disabled state of each entry depends on their active state (see FStormSyncConnectedDevice::bIsValid). If a
connection becomes unresponsive, the entry for it will be disabled until it reaches the MessageBusTimeBeforeRemovingInactiveSource
value defined in StormSyncTransportSettings (in which case, the connection is cleaned up and removed from submenu) or becomes
responsive again

@param InMenuBuilder Instance of MenuBuilder provided by the top level menu extension
@param InPackageNames List of package names built from the selected assets (FAssetData) menu extensions provides
@param bInIsPushing Whether the delegate should build the submenu for Push (true) or Pull (false) action
```

<a id="sym-906012"></a>

## FStormSyncAssetFolderContextMenu::ExecuteSyncAssetsAction

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 109 · prototype

```
void FStormSyncAssetFolderContextMenu::ExecuteSyncAssetsAction(TArray<FName> InPackageNames)
```

[Разбор связанной реализации](symbols-0906.md#sym-905982)

Комментарий исходника

```
Synchronize a list of assets over storm sync connected devices
```

<a id="sym-906013"></a>

## FStormSyncAssetFolderContextMenu::ExecutePushAssetsAction

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 112 · prototype

```
void FStormSyncAssetFolderContextMenu::ExecutePushAssetsAction(TArray<FName> InPackageNames,FString InMessageAddressId)
```

[Разбор связанной реализации](symbols-0906.md#sym-905983)

Комментарий исходника

```
Action handler for Push Assets action in context menu for a given connected device
```

<a id="sym-906014"></a>

## FStormSyncAssetFolderContextMenu::ExecutePullAssetsAction

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 115 · prototype

```
void FStormSyncAssetFolderContextMenu::ExecutePullAssetsAction(TArray<FName> InPackageNames,FString InMessageAddressId)
```

[Разбор связанной реализации](symbols-0906.md#sym-905985)

Комментарий исходника

```
Action handler for Pull Assets action in context menu for a given connected device
```

<a id="sym-906015"></a>

## FStormSyncAssetFolderContextMenu::ExecuteCompareWithAction

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 118 · prototype

```
void FStormSyncAssetFolderContextMenu::ExecuteCompareWithAction(const TArray<FName> InPackageNames,const FString InMessageAddressId)
```

[Разбор связанной реализации](symbols-0906.md#sym-905987)

Комментарий исходника

```
Action handler for Push Assets action in context menu for a given connected device
```

<a id="sym-906016"></a>

## FStormSyncAssetFolderContextMenu::ExecuteExportAction

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 121 · prototype

```
void FStormSyncAssetFolderContextMenu::ExecuteExportAction(TArray<FName> InPackageNames)
```

[Разбор связанной реализации](symbols-0906.md#sym-905989)

Комментарий исходника

```
Export a list of assets locally as a storm sync archive file
```

<a id="sym-906017"></a>

## FStormSyncAssetFolderContextMenu::OnExportWizardCompleted

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 126 · prototype

```
void FStormSyncAssetFolderContextMenu::OnExportWizardCompleted(const TArray<FName> & InPackageNames,const FString & InFilepath)
```

[Разбор связанной реализации](symbols-0906.md#sym-905991)

Комментарий исходника

```
Handler for wizard completion, passing down the list of package to include and filepath destination
for the buffer to create.
```

<a id="sym-906018"></a>

## FStormSyncAssetFolderContextMenu::WarnOnInvalidPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 137 · prototype

```
bool FStormSyncAssetFolderContextMenu::WarnOnInvalidPackages(const TArray<FName> & InPackageNames,const FText & InHeadingText,const FSlateBrush * InBrush=nullptr)
```

[Разбор связанной реализации](symbols-0906.md#sym-905994)

Комментарий исходника

```
Helper validating a list of package names, checking if they exist on disk and display as an in-editor notification warning

@param InPackageNames List of package names to validate and check on file system
@param InHeadingText Message text displayed as a heading before the list of invalid files
@param InBrush Optional slate brush override. If not passed in, will use a default warning icon

@return true is all package names are valid (eg. exists on disk), false otherwise (meaning a warning notification has been displayed)
```

<a id="sym-906019"></a>

## FStormSyncAssetFolderContextMenu::GetEntryTooltipForRemote

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 140 · prototype

```
FText FStormSyncAssetFolderContextMenu::GetEntryTooltipForRemote(const FMessageAddress & InRemoteAddress,const FStormSyncConnectedDevice & InConnection)
```

[Разбор связанной реализации](symbols-0906.md#sym-905995)

Комментарий исходника

```
Static helper to return a formatted text to display as tooltip
```

<a id="sym-906020"></a>

## SStormSyncIpAddressComboBox::Construct

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/SStormSyncIpAddressComboBox.cpp, строка 11 · function

```
void SStormSyncIpAddressComboBox::Construct(const FArguments & InArgs)
```

AST · строки 11–30

```
13 Записывает в OnIPAddressSelectedDelegate значение InArgs._OnIPAddressSelected
14 Записывает в LocalAdapterAddressSource значение GetLocalNetworkInterfaceCardIPs()
16 Операция — ChildSlot [ SAssignNew(LocalAdapterAddressComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&LocalAdapterAddressSource) .OnGenerateWidget(this, &SStormSyncIpAddressComboBox::GenerateLocalAdapterAddressComboBoxEntry) .OnSelectionChanged(this, &SStormSyncIpAddressComboBox::OnIpAddressSelected) .Content() [ SAssignNew(IPAddressEditableTextBlock, SEditableText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromString(InArgs._InitialValue)) .OnTextCommitted(this, &SStormSyncIpAddressComboBox::OnIPAddressTextCommited) ] ]
```

<a id="sym-906021"></a>

## SStormSyncIpAddressComboBox::OnIpAddressSelected

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/SStormSyncIpAddressComboBox.cpp, строка 32 · function

```
void SStormSyncIpAddressComboBox::OnIpAddressSelected(const TSharedPtr<FString> InAddress,ESelectInfo::Type InType) const
```

AST · строки 32–40

```
34 Объявляет — const TSharedPtr<FString> SelectedIPAddress = LocalAdapterAddressComboBox->GetSelectedItem();
35 Если (SelectedIPAddress.IsValid())
37   Вызывает IPAddressEditableTextBlock->SetText(FText::FromString(*SelectedIPAddress))
38   Вызывает OnIPAddressSelectedDelegate.ExecuteIfBound(*InAddress.Get())
```

<a id="sym-906022"></a>

## SStormSyncIpAddressComboBox::OnIPAddressTextCommited

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/SStormSyncIpAddressComboBox.cpp, строка 42 · function

```
void SStormSyncIpAddressComboBox::OnIPAddressTextCommited(const FText & Text,ETextCommit::Type)
```

AST · строки 42–45

```
44 Вызывает OnIPAddressSelectedDelegate.ExecuteIfBound(Text.ToString())
```

<a id="sym-906023"></a>

## SStormSyncIpAddressComboBox::GenerateLocalAdapterAddressComboBoxEntry

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/SStormSyncIpAddressComboBox.cpp, строка 47 · function

```
TSharedRef<SWidget> SStormSyncIpAddressComboBox::GenerateLocalAdapterAddressComboBoxEntry(const TSharedPtr<FString> InAddress) const
```

AST · строки 47–52

```
49 Возвращает SNew(STextBlock) .Text(FText::FromString(*InAddress)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-906024"></a>

## SStormSyncIpAddressComboBox::GetLocalNetworkInterfaceCardIPs

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/SStormSyncIpAddressComboBox.cpp, строка 54 · function

```
TArray<TSharedPtr<FString>> SStormSyncIpAddressComboBox::GetLocalNetworkInterfaceCardIPs()
```

AST · строки 54–77

```
56 Объявляет — TArray<TSharedPtr<FString>> LocalNetworkInterfaceCardIPs;
58 Ветка препроцессора — #if PLATFORM_WINDOWS
60   Объявляет — const FString DefaultRouteLocalAdapterAddress = TEXT("0.0.0.0");
61   Вызывает LocalNetworkInterfaceCardIPs.Add(MakeShared<FString>(DefaultRouteLocalAdapterAddress))
65 Объявляет — const FString LocalHostIpAddress = TEXT("127.0.0.1");
66 Вызывает LocalNetworkInterfaceCardIPs.Add(MakeShared<FString>(LocalHostIpAddress))
68 Объявляет — TArray<TSharedPtr<FInternetAddr>> Addresses;
69 Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(Addresses)
70 Перебор — for (const TSharedPtr<FInternetAddr>& Address : Addresses)
73   Вызывает LocalNetworkInterfaceCardIPs.AddUnique(MakeShared<FString>(Address->ToString(false)))
76 Возвращает LocalNetworkInterfaceCardIPs
```

<a id="sym-906025"></a>

## SStormSyncIpAddressComboBox::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/SStormSyncIpAddressComboBox.h, строка 15 · function

```
SStormSyncIpAddressComboBox::DECLARE_DELEGATE_OneParam(FOnChooseIP,FString)
```

Границы Ctags · строки 15–17

```
17 Пустое тело функции.
```

<a id="sym-906026"></a>

## SStormSyncIpAddressComboBox::SLATE_ARGUMENT

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/SStormSyncIpAddressComboBox.h, строка 19 · prototype

```
SStormSyncIpAddressComboBox::SLATE_ARGUMENT(FString,InitialValue)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-906027"></a>

## SStormSyncIpAddressComboBox::OnIpAddressSelected

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/SStormSyncIpAddressComboBox.h, строка 40 · prototype

```
void SStormSyncIpAddressComboBox::OnIpAddressSelected(TSharedPtr<FString> InAddress,ESelectInfo::Type InType) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906021)

Комментарий исходника

```
Handles changes in the local adapter address combo box
```

<a id="sym-906028"></a>

## SStormSyncIpAddressComboBox::OnIPAddressTextCommited

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/SStormSyncIpAddressComboBox.h, строка 43 · prototype

```
void SStormSyncIpAddressComboBox::OnIPAddressTextCommited(const FText &,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0907.md#sym-906022)

Комментарий исходника

```
Called when the IP Address was commited in the editable text block
```

<a id="sym-906029"></a>

## SStormSyncIpAddressComboBox::GenerateLocalAdapterAddressComboBoxEntry

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/SStormSyncIpAddressComboBox.h, строка 46 · prototype

```
TSharedRef<SWidget> SStormSyncIpAddressComboBox::GenerateLocalAdapterAddressComboBoxEntry(TSharedPtr<FString> InAddress) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906023)

Комментарий исходника

```
Generates an entry in the local adapter address combo box
```

<a id="sym-906030"></a>

## SStormSyncIpAddressComboBox::GetLocalNetworkInterfaceCardIPs

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/SStormSyncIpAddressComboBox.h, строка 49 · prototype

```
TArray<TSharedPtr<FString>> SStormSyncIpAddressComboBox::GetLocalNetworkInterfaceCardIPs()
```

[Разбор связанной реализации](symbols-0907.md#sym-906024)

Комментарий исходника

```
Gets the list of addresses associated with the adapters on the local computer
```

<a id="sym-906031"></a>

## FStormSyncTransportSettingsDetailsCustomization::MakeInstance

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/StormSyncTransportSettingsDetailsCustomization.cpp, строка 10 · function

```
TSharedRef<IDetailCustomization> FStormSyncTransportSettingsDetailsCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FStormSyncTransportSettingsDetailsCustomization>()
```

<a id="sym-906032"></a>

## FStormSyncTransportSettingsDetailsCustomization::CustomizeDetails

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/StormSyncTransportSettingsDetailsCustomization.cpp, строка 15 · function

```
void FStormSyncTransportSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 15–19

```
17 Объявляет — const UStormSyncTransportSettings* Settings = GetMutableDefault<UStormSyncTransportSettings>();
18 Вызывает CustomizeStringAsIpDropDown(Settings->TcpServerAddress, DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStormSyncTransportSettings, TcpServerAddress)), DetailBuilder)
```

<a id="sym-906033"></a>

## FStormSyncTransportSettingsDetailsCustomization::CustomizeStringAsIpDropDown

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/StormSyncTransportSettingsDetailsCustomization.cpp, строка 21 · function

```
void FStormSyncTransportSettingsDetailsCustomization::CustomizeStringAsIpDropDown(const FString & InitialValue,TSharedPtr<IPropertyHandle> PropertyHandle,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 21–42

```
23 Объявляет — IDetailPropertyRow* Row = DetailBuilder.EditDefaultProperty(PropertyHandle);
25 Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
26 Вызывает Row->GetDefaultWidgets(NameWidget, ValueWidget)
28 Операция — Row->CustomWidget() .NameContent() [ NameWidget->AsShared() ] .ValueContent() [ SNew(SStormSyncIpAddressComboBox) .InitialValue(InitialValue) .OnIPAddressSelected_Lambda([PropertyHandle](const FString& SelectedIp) { PropertyHandle->SetPerObjectValue(0, SelectedIp); }) ]
```

<a id="sym-906034"></a>

## FStormSyncTransportSettingsDetailsCustomization::CustomizeStringAsIpDropDown::__anon4b513cce0102

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/StormSyncTransportSettingsDetailsCustomization.cpp, строка 38 · function

```
FStormSyncTransportSettingsDetailsCustomization::CustomizeStringAsIpDropDown::__anon4b513cce0102(const FString& SelectedIp)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [PropertyHandle]
39 Вызывает PropertyHandle->SetPerObjectValue(0, SelectedIp)
```

<a id="sym-906035"></a>

## FStormSyncTransportSettingsDetailsCustomization::MakeInstance

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/StormSyncTransportSettingsDetailsCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FStormSyncTransportSettingsDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0907.md#sym-906031)

<a id="sym-906036"></a>

## FStormSyncTransportSettingsDetailsCustomization::CustomizeDetails

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/StormSyncTransportSettingsDetailsCustomization.h, строка 17 · prototype

```
void FStormSyncTransportSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0907.md#sym-906032)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-906037"></a>

## FStormSyncTransportSettingsDetailsCustomization::CustomizeStringAsIpDropDown

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Customization/StormSyncTransportSettingsDetailsCustomization.h, строка 22 · prototype

```
void FStormSyncTransportSettingsDetailsCustomization::CustomizeStringAsIpDropDown(const FString & InitialValue,TSharedPtr<IPropertyHandle> PropertyHandle,IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0907.md#sym-906033)

Комментарий исходника

```
Replace standard FString with an ip dropdown combo box
```

<a id="sym-906038"></a>

## UStormSyncArchiveFactory::UStormSyncArchiveFactory

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.cpp, строка 13 · function

```
UStormSyncArchiveFactory::UStormSyncArchiveFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–25

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в SupportedClass значение UStormSyncArchiveData::StaticClass()
17 Вызывает Formats.Add(TEXT("spak;Storm Sync Paked Archive"))
19 Записывает в bCreateNew значение false
20 Записывает в bText значение false
21 Записывает в bEditorImport значение true
22 Записывает в bEditAfterNew значение false
24 Вызывает FStormSyncCoreDelegates::OnFileImported.AddUObject(this, &UStormSyncArchiveFactory::OnFileImported)
```

<a id="sym-906039"></a>

## UStormSyncArchiveFactory::~UStormSyncArchiveFactory

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.cpp, строка 27 · function

```
UStormSyncArchiveFactory::~UStormSyncArchiveFactory()
```

Передаёт управление FStormSyncCoreDelegates::OnFileImported.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FStormSyncCoreDelegates::OnFileImported.RemoveAll(this)
```

<a id="sym-906040"></a>

## UStormSyncArchiveFactory::FactoryCanImport

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.cpp, строка 33 · function

```
bool UStormSyncArchiveFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 33–37

```
36 Возвращает FPaths::GetExtension(Filename).Equals(TEXT("spak"))
```

<a id="sym-906041"></a>

## UStormSyncArchiveFactory::ImportObject

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.cpp, строка 39 · function

```
UObject * UStormSyncArchiveFactory::ImportObject(UClass * InClass,UObject * InOuter,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Params,bool & OutCanceled)
```

AST · строки 39–82

```
41 Вызывает UE_LOGF(LogStormSyncEditor, Display, "UStormSyncArchiveFactory::ImportObject InClass: %ls, InOuter: %ls, InName: %ls, Filename: %ls", *GetNameSafe(InClass), *GetNameSafe(InOuter), *InName.ToString(), *Filename)
45 Объявляет — UObject* Result = nullptr;
46 Вызывает AdditionalImportedObjects.Empty()
47 Записывает в CurrentFilename значение Filename
51 Объявляет — const int64 FileSize = IFileManager::Get().FileSize(*CurrentFilename);
53 Если (!Filename.IsEmpty())
55   Если (FileSize == INDEX_NONE)
57     Вызывает UE_LOGF(LogStormSyncEditor, Error, "Can't find file '%ls' for import", *Filename)
59   Иначе
61     Вызывает UE_LOGF(LogStormSyncEditor, Display, "FactoryCreateFile: %ls with %ls (%i %i %ls)", *InClass->GetName(), *GetClass()->GetName(), bCreateNew, bText, *Filename)
62     Записывает в Result значение FactoryCreateFile(InClass, InOuter, InName, Flags, *Filename, Params, GWarn, OutCanceled)
70 Если (Result != nullptr)
73   Если (UPackage* Package = Result->GetOutermost())
75     Вызывает Package->SetDirtyFlag(false)
79 Записывает в CurrentFilename значение TEXT("")
81 Возвращает Result
```

<a id="sym-906042"></a>

## UStormSyncArchiveFactory::FactoryCreateFile

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.cpp, строка 84 · function

```
UObject * UStormSyncArchiveFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Params,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 84–105

```
86 Вызывает UE_LOGF(LogStormSyncEditor, Display, "UStormSyncArchiveFactory::FactoryCreateFile InClass: %ls, InOuter: %ls, InName: %ls, Filename: %ls", *GetNameSafe(InClass), *GetNameSafe(InParent), *InName.ToString(), *Filename)
92 Объявляет — UStormSyncArchiveData* ArchiveData = NewObject<UStormSyncArchiveData>(InParent, InClass, InName, Flags | RF_Transient);
93 Вызывает check(ArchiveData)
94 Записывает в ArchiveData->Filename значение Filename
96 Вызывает PendingImports.Add(Filename, FSoftObjectPath(ArchiveData))
98 Вызывает UE_LOGF(LogStormSyncEditor, Display, "UStormSyncArchiveFactory::FactoryCreateFile for %ls", *GetNameSafe(ArchiveData))
102 Вызывает FStormSyncCoreDelegates::OnRequestImportFile.Broadcast(Filename)
104 Возвращает ArchiveData
```

<a id="sym-906043"></a>

## UStormSyncArchiveFactory::CanReimport

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.cpp, строка 107 · function

```
bool UStormSyncArchiveFactory::CanReimport(UObject * InObject,TArray<FString> & OutFilenames)
```

AST · строки 107–115

```
109 Если (const UStormSyncArchiveData* ArchiveData = Cast<UStormSyncArchiveData>(InObject))
111   Вызывает OutFilenames.Add(ArchiveData->Filename)
112   Возвращает true
114 Возвращает false
```

<a id="sym-906044"></a>

## UStormSyncArchiveFactory::SetReimportPaths

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.cpp, строка 117 · function

```
void UStormSyncArchiveFactory::SetReimportPaths(UObject * InObject,const TArray<FString> & InNewReimportPaths)
```

AST · строки 117–124

```
119 Объявляет — UStormSyncArchiveData* ArchiveData = Cast<UStormSyncArchiveData>(InObject);
120 Если (ArchiveData && ensure(InNewReimportPaths.Num() == 1))
122   Записывает в ArchiveData->Filename значение InNewReimportPaths[0]
```

<a id="sym-906045"></a>

## UStormSyncArchiveFactory::Reimport

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.cpp, строка 126 · function

```
EReimportResult::Type UStormSyncArchiveFactory::Reimport(UObject * InObject)
```

AST · строки 126–138

```
128 Если (UStormSyncArchiveData* ArchiveData = Cast<UStormSyncArchiveData>(InObject))
130   Вызывает PendingImports.Add(ArchiveData->Filename, FSoftObjectPath(ArchiveData))
134   Вызывает FStormSyncCoreDelegates::OnRequestImportFile.Broadcast(ArchiveData->Filename)
135   Возвращает EReimportResult::Succeeded
137 Возвращает EReimportResult::Failed
```

<a id="sym-906046"></a>

## UStormSyncArchiveFactory::OnFileImported

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.cpp, строка 140 · function

```
void UStormSyncArchiveFactory::OnFileImported(const FString & InFilename)
```

AST · строки 140–168

```
142 Если (const FSoftObjectPath* FoundAssetPath = PendingImports.Find(InFilename))
144   Если (const IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
147     Объявляет — const FAssetData AssetData = AssetRegistry->GetAssetByObjectPath(*FoundAssetPath);
148     Если (AssetData.IsValid())
150       Вызывает ObjectTools::DeleteAssets({}, false)
155   Если (UObject* AssetObject = FoundAssetPath->ResolveObject())
158     Вызывает AssetObject->Rename( nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
161     Вызывает AssetObject->RemoveFromRoot()
162     Вызывает AssetObject->ClearFlags(RF_Public | RF_Standalone)
163     Вызывает AssetObject->MarkAsGarbage()
166   Вызывает PendingImports.Remove(InFilename)
```

<a id="sym-906047"></a>

## UStormSyncArchiveFactory::UStormSyncArchiveFactory

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.h, строка 35 · prototype

```
UStormSyncArchiveFactory::UStormSyncArchiveFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0907.md#sym-906038)

<a id="sym-906048"></a>

## UStormSyncArchiveFactory::~UStormSyncArchiveFactory

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.h, строка 36 · prototype

```
UStormSyncArchiveFactory::~UStormSyncArchiveFactory()
```

[Разбор связанной реализации](symbols-0907.md#sym-906039)

<a id="sym-906049"></a>

## UStormSyncArchiveFactory::FactoryCanImport

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.h, строка 39 · prototype

```
bool UStormSyncArchiveFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0907.md#sym-906040)

Комментарий исходника

```
~ Begin UFactory interface
```

<a id="sym-906050"></a>

## UStormSyncArchiveFactory::ImportObject

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.h, строка 40 · prototype

```
UObject * UStormSyncArchiveFactory::ImportObject(UClass * InClass,UObject * InOuter,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Params,bool & OutCanceled)
```

[Разбор связанной реализации](symbols-0907.md#sym-906041)

<a id="sym-906051"></a>

## UStormSyncArchiveFactory::FactoryCreateFile

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.h, строка 41 · prototype

```
UObject * UStormSyncArchiveFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Params,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0907.md#sym-906042)

<a id="sym-906052"></a>

## UStormSyncArchiveFactory::CanReimport

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.h, строка 45 · prototype

```
bool UStormSyncArchiveFactory::CanReimport(UObject * InObject,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0907.md#sym-906043)

Комментарий исходника

```
~ Begin FReimportHandler
```

<a id="sym-906053"></a>

## UStormSyncArchiveFactory::SetReimportPaths

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.h, строка 46 · prototype

```
void UStormSyncArchiveFactory::SetReimportPaths(UObject * InObject,const TArray<FString> & InNewReimportPaths)
```

[Разбор связанной реализации](symbols-0907.md#sym-906044)

<a id="sym-906054"></a>

## UStormSyncArchiveFactory::Reimport

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.h, строка 47 · prototype

```
EReimportResult::Type UStormSyncArchiveFactory::Reimport(UObject * InObject)
```

[Разбор связанной реализации](symbols-0907.md#sym-906045)

<a id="sym-906055"></a>

## UStormSyncArchiveFactory::OnFileImported

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Factories/StormSyncArchiveFactory.h, строка 50 · prototype

```
void UStormSyncArchiveFactory::OnFileImported(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0907.md#sym-906046)

<a id="sym-906056"></a>

## SStormSyncExportWizard::Construct

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 31 · function

```
void SStormSyncExportWizard::Construct(const FArguments & InArgs,const TArray<FName> & InInitialPackageNames,const TArray<FName> & InPackageNames,const FOnExportWizardCompleted & InOnExportWizardCompleted)
```

AST · строки 31–240

```
33 Записывает в OnWizardCompleted значение InOnExportWizardCompleted
35 Записывает в InitialPackageNames значение InInitialPackageNames
36 Записывает в SelectedPackageNames значение InPackageNames
39 Записывает в ExportFilename значение FText::FromString(GetDefaultNameFromSelectedPackages(InitialPackageNames))
40 Записывает в ExportDirectory значение FText::FromString(FPaths::ProjectSavedDir() / TEXT("StormSync/"))
42 Записывает в bLastInputValidityCheckSuccessful значение true
44 Объявляет — const FText ReportMessage = LOCTEXT("ExportAs_ReportTitle", "The following assets will be saved to a local pak file.");
46 Записывает в ReportPackages значение MakeShareable(new TArray<FStormSyncReportPackageData>)
48 Перебор — for (const FName& PackageName : InPackageNames)
50   Вызывает ReportPackages.Get()->Add(FStormSyncReportPackageData(PackageName.ToString(), true))
53 Вызывает UpdateInputValidity()
55 Операция — ChildSlot [ SNew(SBorder) .Padding(18) .BorderImage(FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush")) [ SAssignNew(Wizard, SWizard) .OnCanceled(this, &SStormSyncExportWizard::OnCancelButtonClicked) .OnFinished(this, &SStormSyncExportWizard::OnFinish) .CanFinish(this, &SStormSyncExportWizard::CanFinish) .ShowPageList(false) // Report Dialog page - User choose files to include here +SWizard::Page() .CanShow(true) [ SAssignNew(ReportDialog, SStormSyncReportDialog, ReportMessage, *ReportPackages.Get()) ] // Choose destination page - User choose file destination here (and see the full list of included files) +SWizard::Page() .CanShow(this, &SStormSyncExportWizard::CanShowDestinationPage) .OnEnter(this, &SStormSyncExportWizard::OnDestinationPageEntered) [ SNew(SVerticalBox) // Title +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("HeadingExtraSmall")) .Text(LOCTEXT("Export_Title_02", "Choose File Path destination")) .TransformPolicy(ETextTransformPolicy::ToUpper) ] // Page Description +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("DestinationPageDescription_01", "Enter a name for your pak buffer. Pak buffer names may only contain alphanumeric characters, and may not contain a space.")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("DestinationPageDescription_02", "When you click the \"Finish\" button below, a pak buffer (.spak) file will be created using this name.")) ] +SVerticalBox::Slot() .Padding(0.f, 16.f, 0.f, 0.f) .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(LOCTEXT("Export_FileName_Label", "File Name")) ] +SVerticalBox::Slot() .Padding(0.f, 8.f, 0.f, 0.f) .AutoHeight() [ SAssignNew(FilenameEditBox, SEditableTextBox) .Text(this, &SStormSyncExportWizard::GetFileNameText) .OnTextChanged(this, &SStormSyncExportWizard::OnFileNameTextChanged) ] // File Destination +SVerticalBox::Slot() .Padding(0.f, 16.f, 0.f, 0.f) .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(LOCTEXT("Export_Filepath_Label", "File Path")) ] +SVerticalBox::Slot() .Padding(0.f, 8.f, 0.f, 0.f) .AutoHeight() [ SNew(SBox) .HeightOverride(26.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SEditableTextBox) .IsEnabled(false) .Text(this, &SStormSyncExportWizard::GetFilePathText) .OnTextChanged(this, &SStormSyncExportWizard::OnFilePathTextChanged) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(6.0f, 1.0f, 0.0f, 0.0f) [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SStormSyncExportWizard::HandleChooseFolderButtonClicked) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.FolderClosed")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] // File List +SVerticalBox::Slot() .Padding(0.f, 16.f, 0.f, 0.f) .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(LOCTEXT("Export_ListOfFiles_Label", "List of files to include")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("Export_ListOfFiles_Description", "Here is the list of files to be included in the pak buffer. You can go back to the previous step with the \"Back\" button below to edit this list.")) ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(0.f, 8.f) [ SAssignNew(FileDependenciesListView, SListView<TSharedPtr<FStormSyncFileDependency>>) .ListItemsSource(&FileDependencyList) .HeaderRow(SNew(SHeaderRow) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_PackageName) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_PackageName) .SortMode(this, &SStormSyncExportWizard::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_PackageName) .OnSort(this, &SStormSyncExportWizard::OnSortAttributeEntries) .FillWidth(0.4f) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_FileSize) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_FileSize) .SortMode(this, &SStormSyncExportWizard::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_FileSize) .OnSort(this, &SStormSyncExportWizard::OnSortAttributeEntries) .FillWidth(0.1f) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_Timestamp) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_Timestamp) .SortMode(this, &SStormSyncExportWizard::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_Timestamp) .OnSort(this, &SStormSyncExportWizard::OnSortAttributeEntries) .FillWidth(0.2f) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_FileHash) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_FileHash) .SortMode(this, &SStormSyncExportWizard::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_FileHash) .OnSort(this, &SStormSyncExportWizard::OnSortAttributeEntries) .FillWidth(0.2f) ) .OnGenerateRow(this, &SStormSyncExportWizard::MakeFileDependencyWidget) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(this, &SStormSyncExportWizard::GetExpectedFileSize) ] // Error validation +SVerticalBox::Slot() .Padding(0.f, 16.f) .AutoHeight() [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Visibility(this, &SStormSyncExportWizard::GetNameErrorLabelVisibility) .Message(this, &SStormSyncExportWizard::GetNameErrorLabelText) ] ] ] ]
```

<a id="sym-906057"></a>

## SStormSyncExportWizard::OpenWizard

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 242 · function

```
void SStormSyncExportWizard::OpenWizard(const TArray<FName> & InInitialPackageNames,const TArray<FName> & PackageNames,const FOnExportWizardCompleted & InOnExportWizardCompleted)
```

AST · строки 242–265

```
244 Объявляет — const TSharedRef<SWindow> ReportWindow = SNew(SWindow) .Title(LOCTEXT("Window_Title", "Storm Sync | Export files to local pak")) .ClientSize(FVector2D(960, 700)) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew(SStormSyncExportWizard, InInitialPackageNames, PackageNames, InOnExportWizardCompleted) ];
254 Объявляет — const IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
255 Объявляет — const TSharedPtr<SWindow> ParentWindow = MainFrameModule.GetParentWindow();
257 Если (ParentWindow.IsValid())
259   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(ReportWindow, MainFrameModule.GetParentWindow().ToSharedRef())
261 Иначе
263   Вызывает FSlateApplication::Get().AddWindow(ReportWindow)
```

<a id="sym-906058"></a>

## SStormSyncExportWizard::CloseDialog

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 267 · function

```
void SStormSyncExportWizard::CloseDialog()
```

AST · строки 267–274

```
269 Объявляет — const TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
270 Если (ContainingWindow.IsValid())
272   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-906059"></a>

## SStormSyncExportWizard::GetDefaultNameFromSelectedPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 276 · function

```
FString SStormSyncExportWizard::GetDefaultNameFromSelectedPackages(const TArray<FName> & InPackageNames)
```

AST · строки 276–304

```
278 Если (InPackageNames.IsEmpty())
280   Возвращает TEXT("")
283 Объявляет — FString PackageShortName;
284 Если (InPackageNames.Num() == 1 && InPackageNames.IsValidIndex(0))
286   Записывает в PackageShortName значение FPackageName::GetShortName(InPackageNames[0])
288 Иначе
291   Записывает в PackageShortName значение FApp::GetProjectName()
294 Объявляет — const UStormSyncCoreSettings* Settings = GetDefault<UStormSyncCoreSettings>();
295 Вызывает check(Settings)
297 Если (Settings->ExportDefaultNameFormatString.IsEmpty())
299   Возвращает PackageShortName
302 Объявляет — const FDateTime Now = FDateTime::Now();
303 Возвращает FString::Printf(TEXT("%s_%s"), *PackageShortName, *Now.ToString(*Settings->ExportDefaultNameFormatString))
```

<a id="sym-906060"></a>

## SStormSyncExportWizard::OnDestinationPageEntered

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 306 · function

```
void SStormSyncExportWizard::OnDestinationPageEntered()
```

AST · строки 306–352

```
308 Вызывает FileDependencyList.Empty()
310 Объявляет — const TArray<FName> PackageNamesToExport = GetPackageNamesFromReportsData();
311 Если (PackageNamesToExport.IsEmpty())
313   Вызывает UE_LOGF(LogStormSyncEditor, Error, "FStormSyncEditorModule::OnDestinationPageEntered - Can't proceed with empty list of files to include")
314   Если (FileDependenciesListView.IsValid())
316     Вызывает FileDependenciesListView->RebuildList()
319   Вызывает UpdateInputValidity()
320   Завершает вызов без значения
323 Объявляет — FScopedSlowTask SlowTask(PackageNamesToExport.Num(), LOCTEXT("MigratePackages_GatheringDependencies", "Gathering Dependencies..."));
324 Вызывает SlowTask.MakeDialog()
325 Вызывает SlowTask.EnterProgressFrame()
327 Объявляет — TArray<FStormSyncFileDependency> FileDependencies = FStormSyncCoreUtils::GetAvaFileDependenciesFromPackageNames(PackageNamesToExport);
328 Перебор — for (const FStormSyncFileDependency& FileDependency : FileDependencies)
330   Вызывает UE_LOGF(LogStormSyncEditor, Display, "\tFileDependency: %ls", *FileDependency.ToString())
331   Вызывает FileDependencyList.Add(MakeShared<FStormSyncFileDependency>(FileDependency))
334 Если (FileDependenciesListView.IsValid())
336   Вызывает FileDependenciesListView->RebuildList()
339 Вызывает UpdateInputValidity()
341 Объявляет — TWeakPtr<SStormSyncExportWizard> LocalWeakThis = SharedThis(this);
342 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([LocalWeakThis]() { if (const TSharedPtr<SStormSyncExportWizard> StrongThis = LocalWeakThis.Pin(); StrongThis.IsValid()) { // Set focus to the filename box on creation FSlateApplication::Get().SetKeyboardFocus(StrongThis->FilenameEditBox); FSlateApplication::Get().SetUserFocus(0, StrongThis->FilenameEditBox); StrongThis->FilenameEditBox->SelectAllText(); } })
```

<a id="sym-906061"></a>

## SStormSyncExportWizard::OnDestinationPageEntered::__anon4baea8370102

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 343 · function

```
SStormSyncExportWizard::OnDestinationPageEntered::__anon4baea8370102()
```

Лямбда AST · строки 343–351

```
342 Захват лямбды — [LocalWeakThis]
344 Если (const TSharedPtr<SStormSyncExportWizard> StrongThis = LocalWeakThis.Pin(); StrongThis.IsValid())
347   Вызывает FSlateApplication::Get().SetKeyboardFocus(StrongThis->FilenameEditBox)
348   Вызывает FSlateApplication::Get().SetUserFocus(0, StrongThis->FilenameEditBox)
349   Вызывает StrongThis->FilenameEditBox->SelectAllText()
```

<a id="sym-906062"></a>

## SStormSyncExportWizard::GetPackageNamesFromReportsData

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 354 · function

```
TArray<FName> SStormSyncExportWizard::GetPackageNamesFromReportsData() const
```

AST · строки 354–374

```
356 Объявляет — TArray<FName> PackageNames;
357 Объявляет — const TArray<FStormSyncReportPackageData>* ReportsDataPtr = ReportPackages.Get();
358 Если (!ReportsDataPtr)
360   Вызывает UE_LOGF(LogStormSyncEditor, Error, "SStormSyncExportWizard::GetPackageNamesFromReportsData - Unable to get report data from dialog")
361   Возвращает PackageNames
364 Объявляет — TArray<FStormSyncReportPackageData> ReportsData = *ReportsDataPtr;
365 Перебор — for (const FStormSyncReportPackageData& ReportData : ReportsData)
367   Если (ReportData.bShouldIncludePackage)
369     Вызывает PackageNames.AddUnique(FName(*ReportData.Name))
373 Возвращает PackageNames
```

<a id="sym-906063"></a>

## SStormSyncExportWizard::GetExpectedFileSize

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 376 · function

```
FText SStormSyncExportWizard::GetExpectedFileSize() const
```

AST · строки 376–386

```
378 Объявляет — uint64 TotalFileSize = 0;
379 Перебор — for (const TSharedPtr<FStormSyncFileDependency>& FileDependency : FileDependencyList)
381   Обновляет TotalFileSize операцией += с FileDependency->FileSize
384 Объявляет — const FString ExpectedFileSize = FStormSyncCoreUtils::GetHumanReadableByteSize(TotalFileSize);
385 Возвращает FText::Format(LOCTEXT("ExpectedFileSize", "File buffer with {0} assets will have an expected size of {1}"), FText::AsNumber(FileDependencyList.Num()), FText::FromString(ExpectedFileSize))
```

<a id="sym-906064"></a>

## SStormSyncExportWizard::CanShowDestinationPage

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 388 · function

```
bool SStormSyncExportWizard::CanShowDestinationPage() const
```

AST · строки 388–391

```
390 Возвращает !GetPackageNamesFromReportsData().IsEmpty()
```

<a id="sym-906065"></a>

## SStormSyncExportWizard::MakeFileDependencyWidget

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 393 · function

```
TSharedRef<ITableRow> SStormSyncExportWizard::MakeFileDependencyWidget(const TSharedPtr<FStormSyncFileDependency> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 393–398

```
395 Объявляет — FStormSyncImportFileInfo FileInfo;
396 Записывает в FileInfo.FileDependency значение *InItem.Get()
397 Возвращает SNew(SStormSyncFileDependencyWidgetRow, OwnerTable).Item(MakeShared<FStormSyncImportFileInfo>(FileInfo))
```

<a id="sym-906066"></a>

## SStormSyncExportWizard::OnCancelButtonClicked

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 400 · function

```
void SStormSyncExportWizard::OnCancelButtonClicked()
```

Передаёт управление CloseDialog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 400–403

```
402 Вызывает CloseDialog()
```

<a id="sym-906067"></a>

## SStormSyncExportWizard::OnFinish

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 405 · function

```
void SStormSyncExportWizard::OnFinish()
```

AST · строки 405–415

```
407 Вызывает check(CanFinish())
409 Вызывает CloseDialog()
411 Объявляет — const TArray<FName> PackageNames = GetPackageNamesFromReportsData();
412 Объявляет — const FString Filepath = ExportDirectory.ToString() / ExportFilename.ToString() + StormSync::ExportWizardInternal::Default_FileExtension;
414 Вызывает OnWizardCompleted.ExecuteIfBound(PackageNames, Filepath)
```

<a id="sym-906068"></a>

## SStormSyncExportWizard::CanFinish

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 417 · function

```
bool SStormSyncExportWizard::CanFinish() const
```

AST · строки 417–420

```
419 Возвращает bLastInputValidityCheckSuccessful
```

<a id="sym-906069"></a>

## SStormSyncExportWizard::GetFileNameText

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 422 · function

```
FText SStormSyncExportWizard::GetFileNameText() const
```

AST · строки 422–425

```
424 Возвращает ExportFilename
```

<a id="sym-906070"></a>

## SStormSyncExportWizard::OnFileNameTextChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 427 · function

```
void SStormSyncExportWizard::OnFileNameTextChanged(const FText & InNewText)
```

AST · строки 427–431

```
429 Записывает в ExportFilename значение InNewText
430 Вызывает UpdateInputValidity()
```

<a id="sym-906071"></a>

## SStormSyncExportWizard::GetFilePathText

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 433 · function

```
FText SStormSyncExportWizard::GetFilePathText() const
```

AST · строки 433–436

```
435 Возвращает ExportDirectory
```

<a id="sym-906072"></a>

## SStormSyncExportWizard::OnFilePathTextChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 438 · function

```
void SStormSyncExportWizard::OnFilePathTextChanged(const FText & InNewText)
```

AST · строки 438–442

```
440 Записывает в ExportDirectory значение InNewText
441 Вызывает UpdateInputValidity()
```

<a id="sym-906073"></a>

## SStormSyncExportWizard::HandleChooseFolderButtonClicked

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 444 · function

```
FReply SStormSyncExportWizard::HandleChooseFolderButtonClicked()
```

AST · строки 444–468

```
446 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
448   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
449   Объявляет — const void* ParentWindowWindowHandle = (ParentWindow.IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
451   Объявляет — FString FolderName;
452   Объявляет — const FString Title = LOCTEXT("ExportWizardBrowseTitle", "Choose a file location").ToString();
454   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, Title, ExportDirectory.ToString(), FolderName))
456     Если (!FolderName.EndsWith(TEXT("/")))
458       Обновляет FolderName операцией += с TEXT("/")
461     Записывает в ExportDirectory значение FText::FromString(FolderName)
463     Вызывает UpdateInputValidity()
467 Возвращает FReply::Handled()
```

<a id="sym-906074"></a>

## SStormSyncExportWizard::GetNameErrorLabelVisibility

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 470 · function

```
EVisibility SStormSyncExportWizard::GetNameErrorLabelVisibility() const
```

Выбирает возвращаемое выражение по условию bLastInputValidityCheckSuccessful. При истинном условии вычисляется EVisibility::Hidden, при ложном — EVisibility::Visible.

AST · строки 470–473

```
472 Возвращает bLastInputValidityCheckSuccessful ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-906075"></a>

## SStormSyncExportWizard::GetNameErrorLabelText

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 475 · function

```
FText SStormSyncExportWizard::GetNameErrorLabelText() const
```

AST · строки 475–483

```
477 Если (!bLastInputValidityCheckSuccessful)
479   Возвращает LastInputValidityErrorText
482 Возвращает FText::GetEmpty()
```

<a id="sym-906076"></a>

## SStormSyncExportWizard::UpdateInputValidity

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 485 · function

```
void SStormSyncExportWizard::UpdateInputValidity()
```

AST · строки 485–499

```
488 Записывает в bLastInputValidityCheckSuccessful значение IsValidFilenameForCreation(ExportFilename.ToString(), LastInputValidityErrorText)
494 Если (bLastInputValidityCheckSuccessful && FileDependencyList.IsEmpty())
496   Записывает в bLastInputValidityCheckSuccessful значение false
497   Записывает в LastInputValidityErrorText значение LOCTEXT("Export_FileList_Empty", "At least one file must be selected to include in a pak buffer")
```

<a id="sym-906077"></a>

## SStormSyncExportWizard::IsValidFilenameForCreation

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 501 · function

```
bool SStormSyncExportWizard::IsValidFilenameForCreation(const FString & InFilename,FText & OutFailReason)
```

AST · строки 501–533

```
503 Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(InFilename);
505 Если (BaseFilename.IsEmpty())
507   Записывает в OutFailReason значение LOCTEXT("NoFileName", "You must specify a file name.")
508   Возвращает false
511 Если (BaseFilename.Contains(TEXT(" ")))
513   Записывает в OutFailReason значение LOCTEXT("FileNameContainsSpace", "File names may not contain a space.")
514   Возвращает false
517 Если (!FChar::IsAlpha(BaseFilename[0]))
519   Записывает в OutFailReason значение LOCTEXT("FileNameMustBeginWithACharacter", "File names must begin with an alphabetic character.")
520   Возвращает false
523 Объявляет — FString IllegalNameCharacters;
524 Если (!NameContainsOnlyLegalCharacters(BaseFilename, IllegalNameCharacters))
526   Объявляет — FFormatNamedArguments Args;
527   Вызывает Args.Add(TEXT("IllegalNameCharacters"), FText::FromString(IllegalNameCharacters))
528   Записывает в OutFailReason значение FText::Format(LOCTEXT("FileNameContainsIllegalCharacters", "File names may not contain the following characters: {IllegalNameCharacters}"), Args)
529   Возвращает false
532 Возвращает true
```

<a id="sym-906078"></a>

## SStormSyncExportWizard::NameContainsOnlyLegalCharacters

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 535 · function

```
bool SStormSyncExportWizard::NameContainsOnlyLegalCharacters(const FString & TestName,FString & OutIllegalCharacters)
```

AST · строки 535–555

```
537 Объявляет — bool bContainsIllegalCharacters = false;
540 Цикл — for (int32 CharIdx = 0; CharIdx < TestName.Len(); ++CharIdx)
542   Объявляет — const FString& Char = TestName.Mid(CharIdx, 1);
543   Если (!FChar::IsAlnum(Char[0]) && Char != TEXT("_"))
545     Если (!OutIllegalCharacters.Contains(Char))
547       Обновляет OutIllegalCharacters операцией += с Char
550     Записывает в bContainsIllegalCharacters значение true
554 Возвращает !bContainsIllegalCharacters
```

<a id="sym-906079"></a>

## SStormSyncExportWizard::GetSortModeForColumn

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 557 · function

```
EColumnSortMode::Type SStormSyncExportWizard::GetSortModeForColumn(FName InColumnId) const
```

AST · строки 557–565

```
559 Если (ColumnIdToSort == InColumnId)
561   Возвращает ActiveSortMode
564 Возвращает EColumnSortMode::None
```

<a id="sym-906080"></a>

## SStormSyncExportWizard::OnSortAttributeEntries

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 567 · function

```
void SStormSyncExportWizard::OnSortAttributeEntries(EColumnSortPriority::Type InPriority,const FName & InColumnId,EColumnSortMode::Type InSortMode)
```

AST · строки 567–604

```
570 Записывает в ColumnIdToSort значение InColumnId
571 Записывает в ActiveSortMode значение InSortMode
573 Вызывает FileDependencyList.Sort([InColumnId, InSortMode](const TSharedPtr<FStormSyncFileDependency>& Left, const TSharedPtr<FStormSyncFileDependency>& Right) { if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_FileSize) { return InSortMode == EColumnSortMode::Ascending ? Left->FileSize < Right->FileSize : Left->FileSize > Right->FileSize; } if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_Timestamp) { return InSortMode == EColumnSortMode::Ascending ? Left->Timestamp < Right->Timestamp : Left->Timestamp > Right->Timestamp; } int32 CompareResult = 0; if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_PackageName) { CompareResult = Left->PackageName.Compare(Right->PackageName); } if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_FileHash) { CompareResult = Left->FileHash.Compare(Right->FileHash); } return InSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0; })
603 Вызывает FileDependenciesListView->RequestListRefresh()
```

<a id="sym-906081"></a>

## SStormSyncExportWizard::OnSortAttributeEntries::__anon4baea8370202

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.cpp, строка 574 · function

```
SStormSyncExportWizard::OnSortAttributeEntries::__anon4baea8370202(const TSharedPtr<FStormSyncFileDependency>& Left, const TSharedPtr<FStormSyncFileDependency>& Right)
```

Лямбда AST · строки 574–601

```
573 Захват лямбды — [InColumnId, InSortMode]
575 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_FileSize)
577   Возвращает InSortMode == EColumnSortMode::Ascending ? Left->FileSize < Right->FileSize : Left->FileSize > Right->FileSize
582 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_Timestamp)
584   Возвращает InSortMode == EColumnSortMode::Ascending ? Left->Timestamp < Right->Timestamp : Left->Timestamp > Right->Timestamp
589 Объявляет — int32 CompareResult = 0;
590 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_PackageName)
592   Записывает в CompareResult значение Left->PackageName.Compare(Right->PackageName)
595 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_FileHash)
597   Записывает в CompareResult значение Left->FileHash.Compare(Right->FileHash)
600 Возвращает InSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0
```

<a id="sym-906082"></a>

## SStormSyncExportWizard::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 20 · function

```
SStormSyncExportWizard::DECLARE_DELEGATE_TwoParams(FOnExportWizardCompleted,const TArray<FName> &,const FString &)
```

Границы Ctags · строки 20–22

```
22 Пустое тело функции.
```

<a id="sym-906083"></a>

## SStormSyncExportWizard::SLATE_END_ARGS

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 23 · prototype

```
SStormSyncExportWizard::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-906084"></a>

## SStormSyncExportWizard::OpenWizard

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 29 · prototype

```
void SStormSyncExportWizard::OpenWizard(const TArray<FName> & InInitialPackageNames,const TArray<FName> & PackageNames,const FOnExportWizardCompleted & InOnExportWizardCompleted)
```

[Разбор связанной реализации](symbols-0907.md#sym-906057)

Комментарий исходника

```
Opens the dialog in a new window
```

<a id="sym-906085"></a>

## SStormSyncExportWizard::CloseDialog

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 32 · prototype

```
void SStormSyncExportWizard::CloseDialog()
```

[Разбор связанной реализации](symbols-0907.md#sym-906058)

Комментарий исходника

```
Closes the dialog
```

<a id="sym-906086"></a>

## SStormSyncExportWizard::GetDefaultNameFromSelectedPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 42 · prototype

```
FString SStormSyncExportWizard::GetDefaultNameFromSelectedPackages(const TArray<FName> & InPackageNames)
```

[Разбор связанной реализации](symbols-0907.md#sym-906059)

Комментарий исходника

```
Tries to find a default suitable name for the pak name export (based on user selection in content browser)

Will either use the package name if only one asset is selected, or use project name if more than one asset
is currently selected in content browser.

Appends the current date time to the default name.
```

<a id="sym-906087"></a>

## SStormSyncExportWizard::OnDestinationPageEntered

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 90 · prototype

```
void SStormSyncExportWizard::OnDestinationPageEntered()
```

[Разбор связанной реализации](symbols-0907.md#sym-906060)

Комментарий исходника

```
Handler for when the user enters the "choose file destination" page
```

<a id="sym-906088"></a>

## SStormSyncExportWizard::GetPackageNamesFromReportsData

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 93 · prototype

```
TArray<FName> SStormSyncExportWizard::GetPackageNamesFromReportsData() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906062)

Комментарий исходника

```
Filters out reports data for package names to be included and returns a flatten list of Package Names
```

<a id="sym-906089"></a>

## SStormSyncExportWizard::GetExpectedFileSize

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 96 · prototype

```
FText SStormSyncExportWizard::GetExpectedFileSize() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906063)

Комментарий исходника

```
Returns expected file size from selected package names to include
```

<a id="sym-906090"></a>

## SStormSyncExportWizard::CanShowDestinationPage

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 99 · prototype

```
bool SStormSyncExportWizard::CanShowDestinationPage() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906064)

Комментарий исходника

```
Whether wizard can proceed to destination page
```

<a id="sym-906091"></a>

## SStormSyncExportWizard::MakeFileDependencyWidget

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 102 · prototype

```
TSharedRef<ITableRow> SStormSyncExportWizard::MakeFileDependencyWidget(TSharedPtr<FStormSyncFileDependency> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906065)

Комментарий исходника

```
Generate table row for file dependency list view
```

<a id="sym-906092"></a>

## SStormSyncExportWizard::OnCancelButtonClicked

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 105 · prototype

```
void SStormSyncExportWizard::OnCancelButtonClicked()
```

[Разбор связанной реализации](symbols-0907.md#sym-906066)

Комментарий исходника

```
Handler for cancel button, which closes the dialog
```

<a id="sym-906093"></a>

## SStormSyncExportWizard::OnFinish

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 111 · prototype

```
void SStormSyncExportWizard::OnFinish()
```

[Разбор связанной реализации](symbols-0907.md#sym-906067)

Комментарий исходника

```
Handler for finish wizard button, which closes the dialog and invokes OnWizardCompleted delegate with
selected package names and destination path
```

<a id="sym-906094"></a>

## SStormSyncExportWizard::CanFinish

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 114 · prototype

```
bool SStormSyncExportWizard::CanFinish() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906068)

Комментарий исходника

```
Returns whether wizard can be completed
```

<a id="sym-906095"></a>

## SStormSyncExportWizard::GetFileNameText

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 117 · prototype

```
FText SStormSyncExportWizard::GetFileNameText() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906069)

Комментарий исходника

```
Returns the text in the file name edit box
```

<a id="sym-906096"></a>

## SStormSyncExportWizard::OnFileNameTextChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 120 · prototype

```
void SStormSyncExportWizard::OnFileNameTextChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0907.md#sym-906070)

Комментарий исходника

```
Handler for when the text in the file name edit box has changed
```

<a id="sym-906097"></a>

## SStormSyncExportWizard::GetFilePathText

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 123 · prototype

```
FText SStormSyncExportWizard::GetFilePathText() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906071)

Комментарий исходника

```
Returns the text in the file path edit box
```

<a id="sym-906098"></a>

## SStormSyncExportWizard::OnFilePathTextChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 126 · prototype

```
void SStormSyncExportWizard::OnFilePathTextChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0907.md#sym-906072)

Комментарий исходника

```
Handler for when the text in the file path edit box has changed
```

<a id="sym-906099"></a>

## SStormSyncExportWizard::HandleChooseFolderButtonClicked

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 129 · prototype

```
FReply SStormSyncExportWizard::HandleChooseFolderButtonClicked()
```

[Разбор связанной реализации](symbols-0907.md#sym-906073)

Комментарий исходника

```
Handler for when the "Choose Folder" button is clicked
```

<a id="sym-906100"></a>

## SStormSyncExportWizard::GetNameErrorLabelVisibility

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 132 · prototype

```
EVisibility SStormSyncExportWizard::GetNameErrorLabelVisibility() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906074)

Комментарий исходника

```
Gets the visibility of the name error label
```

<a id="sym-906101"></a>

## SStormSyncExportWizard::GetNameErrorLabelText

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 135 · prototype

```
FText SStormSyncExportWizard::GetNameErrorLabelText() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906075)

Комментарий исходника

```
Gets the text to display in the name error label
```

<a id="sym-906102"></a>

## SStormSyncExportWizard::UpdateInputValidity

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 138 · prototype

```
void SStormSyncExportWizard::UpdateInputValidity()
```

[Разбор связанной реализации](symbols-0907.md#sym-906076)

Комментарий исходника

```
Checks the current file name/path for validity and updates cached values accordingly
```

<a id="sym-906103"></a>

## SStormSyncExportWizard::IsValidFilenameForCreation

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 141 · prototype

```
bool SStormSyncExportWizard::IsValidFilenameForCreation(const FString & InFilename,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-0907.md#sym-906077)

Комментарий исходника

```
Returns true if the project filename is properly formed and does not conflict with another project
```

<a id="sym-906104"></a>

## SStormSyncExportWizard::NameContainsOnlyLegalCharacters

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 144 · prototype

```
bool SStormSyncExportWizard::NameContainsOnlyLegalCharacters(const FString & TestName,FString & OutIllegalCharacters)
```

[Разбор связанной реализации](symbols-0907.md#sym-906078)

Комментарий исходника

```
Checks the name for illegal characters
```

<a id="sym-906105"></a>

## SStormSyncExportWizard::GetSortModeForColumn

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 147 · prototype

```
EColumnSortMode::Type SStormSyncExportWizard::GetSortModeForColumn(FName InColumnId) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906079)

Комментарий исходника

```
Returns last stored sort mode for column id if it matches last column being sorted
```

<a id="sym-906106"></a>

## SStormSyncExportWizard::OnSortAttributeEntries

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncExportWizard.h, строка 150 · prototype

```
void SStormSyncExportWizard::OnSortAttributeEntries(EColumnSortPriority::Type InPriority,const FName & InColumnId,EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0907.md#sym-906080)

Комментарий исходника

```
Updates both ColumnIdToSort and ActiveSortMode before performing the sort
```

<a id="sym-906107"></a>

## SStormSyncFileDependencyWidgetRow::Construct

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncFileDependencyWidgetRow.cpp, строка 10 · function

```
void SStormSyncFileDependencyWidgetRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 10–18

```
12 Записывает в WidgetItem значение InArgs._Item
14 Вызывает SMultiColumnTableRow<TSharedPtr<FStormSyncFileDependency>>::Construct( FSuperRowType::FArguments().Padding(1.0f), InOwnerTableView )
```

<a id="sym-906108"></a>

## SStormSyncFileDependencyWidgetRow::GenerateWidgetForColumn

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncFileDependencyWidgetRow.cpp, строка 20 · function

```
TSharedRef<SWidget> SStormSyncFileDependencyWidgetRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 20–64

```
22 Объявляет — TSharedRef<SBox> BoxWrapper = SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center);
26 Если (InColumnName == StormSync::SlateWidgetRow::HeaderRow_PackageName)
28   Вызывает BoxWrapper->SetContent(SNew(STextBlock) .Text(FText::FromString(WidgetItem->FileDependency.PackageName.ToString())) .ToolTipText(FText::FromString(WidgetItem->FileDependency.ToString())) )
33 Иначе
33   Если (InColumnName == StormSync::SlateWidgetRow::HeaderRow_FileSize)
35     Вызывает BoxWrapper->SetContent(SNew(STextBlock) .Text(FText::FromString(FStormSyncCoreUtils::GetHumanReadableByteSize(WidgetItem->FileDependency.FileSize))) .ToolTipText(FText::FromString(FString::Printf(TEXT("%lld bytes"), WidgetItem->FileDependency.FileSize))) )
40   Иначе
40     Если (InColumnName == StormSync::SlateWidgetRow::HeaderRow_Timestamp)
42       Вызывает BoxWrapper->SetContent(SNew(STextBlock) .Text(FText::AsDateTime(FDateTime::FromUnixTimestamp(WidgetItem->FileDependency.Timestamp), EDateTimeStyle::Default)) .ToolTipText(FText::FromString(FString::Printf(TEXT("Timestamp: %lld"), WidgetItem->FileDependency.Timestamp))) )
47     Иначе
47       Если (InColumnName == StormSync::SlateWidgetRow::HeaderRow_FileHash)
49         Объявляет — const FString ShortHash = FString::Printf(TEXT("%s…"), *WidgetItem->FileDependency.FileHash.Mid(0, 16));
50         Вызывает BoxWrapper->SetContent(SNew(STextBlock) .Text(FText::FromString(ShortHash)) .ToolTipText(FText::FromString(FString::Printf(TEXT("File Hash: %s"), *WidgetItem->FileDependency.FileHash))) )
55       Иначе
55         Если (InColumnName == StormSync::SlateWidgetRow::HeaderRow_ImportReason)
57           Вызывает BoxWrapper->SetContent(SNew(STextBlock) .Text(WidgetItem->ImportReason) .ToolTipText(WidgetItem->ImportReasonTooltip.IsEmpty() ? WidgetItem->ImportReason : WidgetItem->ImportReasonTooltip) )
63 Возвращает BoxWrapper
```

<a id="sym-906109"></a>

## SStormSyncFileDependencyWidgetRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncFileDependencyWidgetRow.h, строка 29 · function

```
SStormSyncFileDependencyWidgetRow::SLATE_BEGIN_ARGS(SStormSyncFileDependencyWidgetRow)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-906110"></a>

## SStormSyncFileDependencyWidgetRow::SLATE_ARGUMENT

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncFileDependencyWidgetRow.h, строка 31 · prototype

```
SStormSyncFileDependencyWidgetRow::SLATE_ARGUMENT(TSharedPtr<FStormSyncImportFileInfo>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-906111"></a>

## SStormSyncFileDependencyWidgetRow::GenerateWidgetForColumn

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncFileDependencyWidgetRow.h, строка 39 · prototype

```
TSharedRef<SWidget> SStormSyncFileDependencyWidgetRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0907.md#sym-906108)

Комментарий исходника

```
Generates appropriate widget for the given column name ID
```

<a id="sym-906112"></a>

## SStormSyncImportWizard::Construct

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 16 · function

```
void SStormSyncImportWizard::Construct(const FArguments & InArgs,const TArray<FStormSyncImportFileInfo> & InFilesToImport,const TArray<FStormSyncImportFileInfo> & InBufferFiles)
```

AST · строки 16–172

```
18 Записывает в FilesToImport значение InFilesToImport
19 Записывает в BufferFiles значение InBufferFiles
20 Записывает в CurrentTab значение EStormSyncImportWizardActiveTab::FilesToImport
22 Вызывает InitListSources()
24 Операция — ChildSlot [ SAssignNew(Wizard, SWizard) .OnCanceled(this, &SStormSyncImportWizard::OnCancelButtonClicked) .OnFinished(this, &SStormSyncImportWizard::OnFinish) .CanFinish(this, &SStormSyncImportWizard::CanFinish) .FinishButtonText(LOCTEXT("Import", "Import")) .FinishButtonToolTip(this, &SStormSyncImportWizard::GetFinishButtonTooltip) .ShowPageList(false) // Main page - right now wizard has only one page +SWizard::Page() .CanShow(true) [ // Populate the widget SNew(SBorder) .Padding(18) .BorderImage(FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush")) [ SNew(SVerticalBox) // Page Description +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("PageDescription_01", "You are currently trying to import files from a storm sync archive / pak. Here is the list of files that are about to be imported.")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("PageDescription_02", "When you click the \"Import\" button, files listed below will be imported to the local project, in the path they are associated with.")) ] // File List +SVerticalBox::Slot() .Padding(0.f, 16.f, 0.f, 0.f) .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(LOCTEXT("Import_ListOfFiles_Label", "Files List")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("Import_ListOfFiles_Description", "Here is the list of files with different state (between local project and files in buffer), as well as the full list of files coming from buffer.")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("Import_ListOfFiles_Description_02", "You can display each list by clicking the button controls below.")) ] +SVerticalBox::Slot() .Padding(120.f, 8.f) .AutoHeight() [ SNew(SSegmentedControl<EStormSyncImportWizardActiveTab>) .Value(CurrentTab) .OnValueChanged(this, &SStormSyncImportWizard::OnTabViewChanged) +SSegmentedControl<EStormSyncImportWizardActiveTab>::Slot(EStormSyncImportWizardActiveTab::FilesToImport) .Icon(FAppStyle::Get().GetBrush("Icons.SaveModified")) .Text(LOCTEXT("Tab_FilesToImport", "List of files to import")) .ToolTip(LOCTEXT("Tab_FilesToImport_Tooltip", "Click to see the list of files to import due to mismatched file state (File not existing locally or mismatched File Size or Hash)")) +SSegmentedControl<EStormSyncImportWizardActiveTab>::Slot(EStormSyncImportWizardActiveTab::BufferFiles) .Icon(FAppStyle::Get().GetBrush("Icons.Save")) .Text(LOCTEXT("Tab_FilesToImportFullList", "Full list of files from buffer")) .ToolTip(LOCTEXT("Tab_FilesToImportFullList_Tooltip", "Click to see the original list of files included in buffer")) ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(0.f, 8.f) [ SAssignNew(TabContentSwitcher, SWidgetSwitcher) .WidgetIndex(0) +SWidgetSwitcher::Slot() [ SAssignNew(ListViewFilesToImport, SListView<TSharedPtr<FStormSyncImportFileInfo>>) .ListItemsSource(&FilesToImportListSource) .HeaderRow(SNew(SHeaderRow) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_PackageName) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_PackageName) .SortMode(this, &SStormSyncImportWizard::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_PackageName) .OnSort(this, &SStormSyncImportWizard::OnSortAttributeEntries) .FillWidth(0.4f) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_ImportReason) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_ImportReason) .SortMode(this, &SStormSyncImportWizard::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_ImportReason) .OnSort(this, &SStormSyncImportWizard::OnSortAttributeEntries) .FillWidth(0.6f) ) .OnGenerateRow(this, &SStormSyncImportWizard::MakeFileDependencyWidget) ] +SWidgetSwitcher::Slot() [ SAssignNew(ListViewBufferFiles, SListView<TSharedPtr<FStormSyncImportFileInfo>>) .ListItemsSource(&BufferFilesListSource) .HeaderRow(SNew(SHeaderRow) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_PackageName) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_PackageName) .SortMode(this, &SStormSyncImportWizard::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_PackageName) .OnSort(this, &SStormSyncImportWizard::OnSortAttributeEntries) .FillWidth(0.4f) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_FileSize) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_FileSize) .SortMode(this, &SStormSyncImportWizard::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_FileSize) .OnSort(this, &SStormSyncImportWizard::OnSortAttributeEntries) .FillWidth(0.1f) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_Timestamp) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_Timestamp) .SortMode(this, &SStormSyncImportWizard::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_Timestamp) .OnSort(this, &SStormSyncImportWizard::OnSortAttributeEntries) .FillWidth(0.2f) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_FileHash) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_FileHash) .SortMode(this, &SStormSyncImportWizard::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_FileHash) .OnSort(this, &SStormSyncImportWizard::OnSortAttributeEntries) .FillWidth(0.2f) ) .OnGenerateRow(this, &SStormSyncImportWizard::MakeFileDependencyWidget) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 0.f) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("ImportUntrustedContentWarningMessage", "Only import packages from sources you trust.\n" "Files listed above either add or overwrite assets in your project, " "and opening imported assets can execute Blueprint or editor script code.")) ] ] ] ]
```

<a id="sym-906113"></a>

## SStormSyncImportWizard::InitListSources

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 174 · function

```
void SStormSyncImportWizard::InitListSources()
```

AST · строки 174–185

```
176 Перебор — for (const FStormSyncImportFileInfo& FileInfo : FilesToImport)
178   Вызывает FilesToImportListSource.AddUnique(MakeShared<FStormSyncImportFileInfo>(FileInfo))
181 Перебор — for (const FStormSyncImportFileInfo& FileInfo : BufferFiles)
183   Вызывает BufferFilesListSource.AddUnique(MakeShared<FStormSyncImportFileInfo>(FileInfo))
```

<a id="sym-906114"></a>

## SStormSyncImportWizard::ShouldImport

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 187 · function

```
bool SStormSyncImportWizard::ShouldImport() const
```

AST · строки 187–190

```
189 Возвращает bShouldImport
```

<a id="sym-906115"></a>

## SStormSyncImportWizard::MakeFileDependencyWidget

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 192 · function

```
TSharedRef<ITableRow> SStormSyncImportWizard::MakeFileDependencyWidget(const TSharedPtr<FStormSyncImportFileInfo> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 192–195

```
194 Возвращает SNew(SStormSyncFileDependencyWidgetRow, OwnerTable).Item(InItem)
```

<a id="sym-906116"></a>

## SStormSyncImportWizard::OnCancelButtonClicked

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 197 · function

```
void SStormSyncImportWizard::OnCancelButtonClicked()
```

Передаёт управление CloseDialog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает CloseDialog()
```

<a id="sym-906117"></a>

## SStormSyncImportWizard::OnFinish

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 202 · function

```
void SStormSyncImportWizard::OnFinish()
```

AST · строки 202–209

```
204 Вызывает check(CanFinish())
206 Записывает в bShouldImport значение true
208 Вызывает CloseDialog()
```

<a id="sym-906118"></a>

## SStormSyncImportWizard::CanFinish

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 211 · function

```
bool SStormSyncImportWizard::CanFinish() const
```

AST · строки 211–214

```
213 Возвращает !FilesToImport.IsEmpty()
```

<a id="sym-906119"></a>

## SStormSyncImportWizard::CloseDialog

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 216 · function

```
void SStormSyncImportWizard::CloseDialog()
```

AST · строки 216–223

```
218 Объявляет — const TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
219 Если (ContainingWindow.IsValid())
221   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-906120"></a>

## SStormSyncImportWizard::OnTabViewChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 225 · function

```
void SStormSyncImportWizard::OnTabViewChanged(EStormSyncImportWizardActiveTab InActiveTab)
```

AST · строки 225–237

```
227 Записывает в CurrentTab значение InActiveTab
229 Если (InActiveTab == EStormSyncImportWizardActiveTab::FilesToImport)
231   Вызывает TabContentSwitcher->SetActiveWidgetIndex(0)
233 Иначе
233   Если (InActiveTab == EStormSyncImportWizardActiveTab::BufferFiles)
235     Вызывает TabContentSwitcher->SetActiveWidgetIndex(1)
```

<a id="sym-906121"></a>

## SStormSyncImportWizard::GetFinishButtonTooltip

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 239 · function

```
FText SStormSyncImportWizard::GetFinishButtonTooltip() const
```

AST · строки 239–244

```
241 Возвращает CanFinish() ? FText::Format(LOCTEXT("ImportButtonTooltip_Enabled", "Import {0} files to local project"), FText::AsNumber(FilesToImport.Num())) : LOCTEXT("ImportButtonTooltip_Disabled", "No Files to import")
```

<a id="sym-906122"></a>

## SStormSyncImportWizard::GetSortModeForColumn

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 246 · function

```
EColumnSortMode::Type SStormSyncImportWizard::GetSortModeForColumn(const FName InColumnId) const
```

AST · строки 246–254

```
248 Если (ColumnIdToSort == InColumnId)
250   Возвращает ActiveSortMode
253 Возвращает EColumnSortMode::None
```

<a id="sym-906123"></a>

## SStormSyncImportWizard::OnSortAttributeEntries

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 256 · function

```
void SStormSyncImportWizard::OnSortAttributeEntries(EColumnSortPriority::Type InPriority,const FName & InColumnId,EColumnSortMode::Type InSortMode)
```

AST · строки 256–300

```
258 Записывает в ColumnIdToSort значение InColumnId
259 Записывает в ActiveSortMode значение InSortMode
261 Объявляет — TArray<TSharedPtr<FStormSyncImportFileInfo>>* ListSource = TabContentSwitcher->GetActiveWidgetIndex() == 0 ? &FilesToImportListSource : &BufferFilesListSource;
262 Объявляет — const TSharedPtr<STableViewBase> ListView = TabContentSwitcher->GetActiveWidgetIndex() == 0 ? ListViewFilesToImport : ListViewBufferFiles;
264 Вызывает ListSource->Sort([InColumnId, InSortMode](const TSharedPtr<FStormSyncImportFileInfo>& Left, const TSharedPtr<FStormSyncImportFileInfo>& Right) { if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_FileSize) { return InSortMode == EColumnSortMode::Ascending ? Left->FileDependency.FileSize < Right->FileDependency.FileSize : Left->FileDependency.FileSize > Right->FileDependency.FileSize; } if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_Timestamp) { return InSortMode == EColumnSortMode::Ascending ? Left->FileDependency.Timestamp < Right->FileDependency.Timestamp : Left->FileDependency.Timestamp > Right->FileDependency.Timestamp; } int32 CompareResult = 0; if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_PackageName) { CompareResult = Left->FileDependency.PackageName.Compare(Right->FileDependency.PackageName); } if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_FileHash) { CompareResult = Left->FileDependency.FileHash.Compare(Right->FileDependency.FileHash); } if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_ImportReason) { CompareResult = Left->ImportReason.ToString().Compare(Right->ImportReason.ToString()); } return InSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0; })
299 Вызывает ListView->RequestListRefresh()
```

<a id="sym-906124"></a>

## SStormSyncImportWizard::OnSortAttributeEntries::__anon787188700102

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.cpp, строка 265 · function

```
SStormSyncImportWizard::OnSortAttributeEntries::__anon787188700102(const TSharedPtr<FStormSyncImportFileInfo>& Left, const TSharedPtr<FStormSyncImportFileInfo>& Right)
```

Лямбда AST · строки 265–297

```
264 Захват лямбды — [InColumnId, InSortMode]
266 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_FileSize)
268   Возвращает InSortMode == EColumnSortMode::Ascending ? Left->FileDependency.FileSize < Right->FileDependency.FileSize : Left->FileDependency.FileSize > Right->FileDependency.FileSize
273 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_Timestamp)
275   Возвращает InSortMode == EColumnSortMode::Ascending ? Left->FileDependency.Timestamp < Right->FileDependency.Timestamp : Left->FileDependency.Timestamp > Right->FileDependency.Timestamp
280 Объявляет — int32 CompareResult = 0;
281 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_PackageName)
283   Записывает в CompareResult значение Left->FileDependency.PackageName.Compare(Right->FileDependency.PackageName)
286 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_FileHash)
288   Записывает в CompareResult значение Left->FileDependency.FileHash.Compare(Right->FileDependency.FileHash)
291 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_ImportReason)
293   Записывает в CompareResult значение Left->ImportReason.ToString().Compare(Right->ImportReason.ToString())
296 Возвращает InSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0
```

<a id="sym-906125"></a>

## SStormSyncImportWizard::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 32 · function

```
SStormSyncImportWizard::SLATE_BEGIN_ARGS(SStormSyncImportWizard)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-906126"></a>

## SStormSyncImportWizard::SLATE_END_ARGS

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 33 · prototype

```
SStormSyncImportWizard::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-906127"></a>

## SStormSyncImportWizard::ShouldImport

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 40 · prototype

```
bool SStormSyncImportWizard::ShouldImport() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906114)

Комментарий исходника

```
~ Begin IStormSyncImportWizard
```

<a id="sym-906128"></a>

## SStormSyncImportWizard::InitListSources

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 81 · prototype

```
void SStormSyncImportWizard::InitListSources()
```

[Разбор связанной реализации](symbols-0907.md#sym-906113)

Комментарий исходника

```
Initializes sources for the list views from FilesToImport / BufferFiles
```

<a id="sym-906129"></a>

## SStormSyncImportWizard::MakeFileDependencyWidget

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 84 · prototype

```
TSharedRef<ITableRow> SStormSyncImportWizard::MakeFileDependencyWidget(TSharedPtr<FStormSyncImportFileInfo> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906115)

Комментарий исходника

```
Generate table row for file dependency list view
```

<a id="sym-906130"></a>

## SStormSyncImportWizard::OnCancelButtonClicked

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 87 · prototype

```
void SStormSyncImportWizard::OnCancelButtonClicked()
```

[Разбор связанной реализации](symbols-0907.md#sym-906116)

Комментарий исходника

```
Handler for cancel button, which closes the dialog
```

<a id="sym-906131"></a>

## SStormSyncImportWizard::OnFinish

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 90 · prototype

```
void SStormSyncImportWizard::OnFinish()
```

[Разбор связанной реализации](symbols-0907.md#sym-906117)

Комментарий исходника

```
Handler for finish wizard button, which closes the dialog and sets up bShouldImport to true before exiting
```

<a id="sym-906132"></a>

## SStormSyncImportWizard::CanFinish

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 93 · prototype

```
bool SStormSyncImportWizard::CanFinish() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906118)

Комментарий исходника

```
Returns whether wizard can be completed
```

<a id="sym-906133"></a>

## SStormSyncImportWizard::CloseDialog

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 96 · prototype

```
void SStormSyncImportWizard::CloseDialog()
```

[Разбор связанной реализации](symbols-0907.md#sym-906119)

Комментарий исходника

```
Closes the dialog
```

<a id="sym-906134"></a>

## SStormSyncImportWizard::OnTabViewChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 99 · prototype

```
void SStormSyncImportWizard::OnTabViewChanged(EStormSyncImportWizardActiveTab InActiveTab)
```

[Разбор связанной реализации](symbols-0907.md#sym-906120)

Комментарий исходника

```
Handler for segmented control tab view changed
```

<a id="sym-906135"></a>

## SStormSyncImportWizard::GetFinishButtonTooltip

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 102 · prototype

```
FText SStormSyncImportWizard::GetFinishButtonTooltip() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906121)

Комментарий исходника

```
Adjust finish button depending on wizard is able to finish (has files to import)
```

<a id="sym-906136"></a>

## SStormSyncImportWizard::GetSortModeForColumn

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 105 · prototype

```
EColumnSortMode::Type SStormSyncImportWizard::GetSortModeForColumn(FName InColumnId) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906122)

Комментарий исходника

```
Returns last stored sort mode for column id if it matches last column being sorted
```

<a id="sym-906137"></a>

## SStormSyncImportWizard::OnSortAttributeEntries

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncImportWizard.h, строка 108 · prototype

```
void SStormSyncImportWizard::OnSortAttributeEntries(EColumnSortPriority::Type InPriority,const FName & InColumnId,EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0907.md#sym-906123)

Комментарий исходника

```
Updates both ColumnIdToSort and ActiveSortMode before performing the sort
```

<a id="sym-906138"></a>

## SStormSyncProgressBarNotification::Construct

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.cpp, строка 14 · function

```
void SStormSyncProgressBarNotification::Construct(const FArguments & InArgs)
```

AST · строки 14–67

```
16 Записывает в TotalBytes значение InArgs._TotalBytes
17 Записывает в CurrentBytes значение InArgs._CurrentBytes
18 Записывает в EndpointAddress значение InArgs._EndpointAddress
19 Записывает в HostName значение InArgs._HostName
20 Записывает в OnDismissClicked значение InArgs._OnDismissClicked
22 Объявляет — const TSharedPtr<SProgressBar> ProgressBar = SNew(SProgressBar) .Percent(this, &SStormSyncProgressBarNotification::GetProgressBarPercent) .FillColorAndOpacity(FSlateColor(FLinearColor(0.0f, 1.0f, 1.0f)));
26 Операция — ChildSlot [ SNew(SBox) .Padding(15.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SStormSyncProgressBarNotification::GetTextContent) .Font(FAppStyle::Get().GetFontStyle(TEXT("NotificationList.FontBold"))) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("Sending_To", "Sending to {0} ({1})..."), FText::FromString(EndpointAddress), FText::FromString(HostName))) .Font(FAppStyle::Get().GetFontStyle(TEXT("NotificationList.FontLight"))) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 10.0f, 0.0f, 2.0f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ ProgressBar.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 10.0f, 0.0f, 2.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SHyperlink) .Text(LOCTEXT("Hyperlink_Dismiss_Text", "Dismiss")) .OnNavigate(this, &SStormSyncProgressBarNotification::OnHyperlinkClicked) ] ] ]
```

<a id="sym-906139"></a>

## SStormSyncProgressBarNotification::GetPercent

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.cpp, строка 69 · function

```
float SStormSyncProgressBarNotification::GetPercent() const
```

AST · строки 69–77

```
71 Если (TotalBytes == 0)
73   Возвращает 0.f
76 Возвращает static_cast<float>(CurrentBytes) / static_cast<float>(TotalBytes)
```

<a id="sym-906140"></a>

## SStormSyncProgressBarNotification::GetProgressBarPercent

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.cpp, строка 79 · function

```
TOptional<float> SStormSyncProgressBarNotification::GetProgressBarPercent() const
```

Возвращает результат GetPercent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает GetPercent()
```

<a id="sym-906141"></a>

## SStormSyncProgressBarNotification::GetTextContent

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.cpp, строка 84 · function

```
FText SStormSyncProgressBarNotification::GetTextContent() const
```

AST · строки 84–95

```
86 Если (TotalBytes == 0)
88   Возвращает LOCTEXT("Heading_Text_PreparingPak", "Preparing pak for transfer ...")
91 Объявляет — const FString Current = FStormSyncCoreUtils::GetHumanReadableByteSize(CurrentBytes);
92 Объявляет — const FString Total = FStormSyncCoreUtils::GetHumanReadableByteSize(TotalBytes);
94 Возвращает FText::FromString(FString::Printf(TEXT("%s / %s (%.02lf%%)"), *Current, *Total, GetPercent() * 100))
```

<a id="sym-906142"></a>

## SStormSyncProgressBarNotification::OnHyperlinkClicked

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.cpp, строка 97 · function

```
void SStormSyncProgressBarNotification::OnHyperlinkClicked()
```

Передаёт управление OnDismissClicked.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает OnDismissClicked.ExecuteIfBound()
```

<a id="sym-906143"></a>

## SStormSyncProgressBarNotification::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.h, строка 16 · function

```
SStormSyncProgressBarNotification::SLATE_BEGIN_ARGS(SStormSyncProgressBarNotification)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-906144"></a>

## SStormSyncProgressBarNotification::SLATE_ARGUMENT

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.h, строка 19 · prototype

```
SStormSyncProgressBarNotification::SLATE_ARGUMENT(int32,TotalBytes)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Represents the total number of bytes for a buffer that is sent to a remote
```

<a id="sym-906145"></a>

## SStormSyncProgressBarNotification::OnSetCompletionState

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.h, строка 39 · function

```
void SStormSyncProgressBarNotification::OnSetCompletionState(SNotificationItem::ECompletionState State)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-906146"></a>

## SStormSyncProgressBarNotification::AsWidget

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.h, строка 40 · function

```
TSharedRef<SWidget> SStormSyncProgressBarNotification::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает AsShared()
```

<a id="sym-906147"></a>

## SStormSyncProgressBarNotification::SetCurrentBytes

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.h, строка 47 · function

```
void SStormSyncProgressBarNotification::SetCurrentBytes(const int32 InCurrentBytes)
```

Выполняет присваивание CurrentBytes из InCurrentBytes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в CurrentBytes значение InCurrentBytes
```

<a id="sym-906148"></a>

## SStormSyncProgressBarNotification::SetTotalBytes

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.h, строка 53 · function

```
void SStormSyncProgressBarNotification::SetTotalBytes(const int32 InTotalBytes)
```

Выполняет присваивание TotalBytes из InTotalBytes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в TotalBytes значение InTotalBytes
```

<a id="sym-906149"></a>

## SStormSyncProgressBarNotification::GetPercent

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.h, строка 59 · prototype

```
float SStormSyncProgressBarNotification::GetPercent() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906139)

Комментарий исходника

```
Returns the actual progression based on TotalBytes and CurrentBytes, ranging from 0.f to 1.f
```

<a id="sym-906150"></a>

## SStormSyncProgressBarNotification::GetProgressBarPercent

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.h, строка 63 · prototype

```
TOptional<float> SStormSyncProgressBarNotification::GetProgressBarPercent() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906140)

Комментарий исходника

```
Returns the actual progression based on TotalBytes and CurrentBytes, ranging from 0.f to 1.f
```

<a id="sym-906151"></a>

## SStormSyncProgressBarNotification::GetTextContent

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.h, строка 70 · prototype

```
FText SStormSyncProgressBarNotification::GetTextContent() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906141)

Комментарий исходника

```
Returns text content for TextBlock heading of the widget

If TotalBytes is set (not 0), will return CurrentBytes / TotalBytes in human readable form.
```

<a id="sym-906152"></a>

## SStormSyncProgressBarNotification::OnHyperlinkClicked

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncProgressBarNotification.h, строка 73 · prototype

```
void SStormSyncProgressBarNotification::OnHyperlinkClicked()
```

[Разбор связанной реализации](symbols-0907.md#sym-906142)

Комментарий исходника

```
OnNavigate handler for the "dismiss" hyperlink
```

<a id="sym-906153"></a>

## FStormSyncCompareNodeByName::operator ()

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 14 · function

```
bool FStormSyncCompareNodeByName::operator ()(TSharedPtr<FStormSyncPackageReportNode> A,TSharedPtr<FStormSyncPackageReportNode> B) const
```

Результат определяет оператор < для левого операнда A->NodeName и правого операнда B->NodeName.

AST · строки 14–17

```
16 Возвращает A->NodeName < B->NodeName
```

<a id="sym-906154"></a>

## FStormSyncReportPackageData::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 20 · function

```
FString FStormSyncReportPackageData::ToString() const
```

AST · строки 20–23

```
22 Возвращает FString::Printf(TEXT("Name: %s, bShouldMigratePackage: %s"), *Name, bShouldIncludePackage ? TEXT("true") : TEXT("false"))
```

<a id="sym-906155"></a>

## FStormSyncPackageReportNode::AddPackage

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 25 · function

```
void FStormSyncPackageReportNode::AddPackage(const FString & PackageName,bool * bInShouldMigratePackage)
```

AST · строки 25–32

```
27 Объявляет — TArray<FString> PathElements;
28 Объявляет — constexpr bool bCullEmpty = true;
29 Вызывает PackageName.ParseIntoArray(PathElements, TEXT("/"), bCullEmpty)
31 Вызывает AddPackage_Recursive(PathElements, bInShouldMigratePackage)
```

<a id="sym-906156"></a>

## FStormSyncPackageReportNode::ExpandChildrenRecursively

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 34 · function

```
void FStormSyncPackageReportNode::ExpandChildrenRecursively(const TSharedRef<SStormSyncReportTreeView> & InTreeView)
```

AST · строки 34–41

```
36 Перебор — for (TSharedPtr<FStormSyncPackageReportNode> Child : Children)
38   Вызывает InTreeView->SetItemExpansion(Child, Child->CheckedState != ECheckBoxState::Unchecked)
39   Вызывает Child->ExpandChildrenRecursively(InTreeView)
```

<a id="sym-906157"></a>

## FStormSyncPackageReportNode::AddPackage_Recursive

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 43 · function

```
FStormSyncPackageReportNode::FChildrenState FStormSyncPackageReportNode::AddPackage_Recursive(TArray<FString> & PathElements,bool * bInShouldMigratePackage)
```

AST · строки 43–93

```
45 Объявляет — FChildrenState ChildrenState;
46 Записывает в ChildrenState.bAnyChildIsChecked значение false
47 Записывает в ChildrenState.bAllChildrenAreChecked значение true
49 Если (PathElements.Num() > 0)
52   Объявляет — const FString ChildNodeName = PathElements[0];
53   Вызывает PathElements.RemoveAt(0)
56   Объявляет — TSharedPtr<FStormSyncPackageReportNode> Child;
57   Цикл — for (auto ChildIt = Children.CreateConstIterator(); ChildIt; ++ChildIt)
59     Если ((*ChildIt)->NodeName == ChildNodeName)
61       Записывает в Child значение (*ChildIt)
62       Выходит из ближайшего цикла или switch — break;
67   Если (!Child.IsValid())
69     Объявляет — const bool bIsAFolder = (PathElements.Num() > 0);
70     Объявляет — const int32 ChildIdx = Children.Add(MakeShareable(new FStormSyncPackageReportNode(ChildNodeName, bIsAFolder)));
71     Записывает в Child значение Children[ChildIdx]
72     Записывает в Child.Get()->Parent значение this
73     Вызывает Children.Sort(FStormSyncCompareNodeByName())
76   Если (ensure(Child.IsValid()))
78     Объявляет — const FChildrenState ChildChildrenState = Child->AddPackage_Recursive(PathElements, bInShouldMigratePackage);
79     Обновляет ChildrenState.bAnyChildIsChecked операцией |= с ChildChildrenState.bAnyChildIsChecked
80     Обновляет ChildrenState.bAllChildrenAreChecked операцией &= с ChildChildrenState.bAllChildrenAreChecked
83   Записывает в CheckedState значение ChildrenState.bAllChildrenAreChecked ? ECheckBoxState::Checked : (ChildrenState.bAnyChildIsChecked ? ECheckBoxState::Undetermined : ECheckBoxState::Unchecked)
85 Иначе
87   Записывает в CheckedState значение *bInShouldMigratePackage ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
88   Записывает в ChildrenState.bAnyChildIsChecked значение ChildrenState.bAllChildrenAreChecked = CheckedState == ECheckBoxState::Checked
89   Записывает в bShouldMigratePackage значение bInShouldMigratePackage
92 Возвращает ChildrenState
```

<a id="sym-906158"></a>

## SStormSyncReportDialog::Construct

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 95 · function

```
void SStormSyncReportDialog::Construct(const FArguments & InArgs,const FText & InReportMessage,TArray<FStormSyncReportPackageData> & InPackageNames)
```

AST · строки 95–142

```
97 Записывает в FolderOpenBrush значение FAppStyle::GetBrush("ContentBrowser.AssetTreeFolderOpen")
98 Записывает в FolderClosedBrush значение FAppStyle::GetBrush("ContentBrowser.AssetTreeFolderClosed")
99 Записывает в PackageBrush значение FAppStyle::GetBrush("ContentBrowser.ColumnViewAssetIcon")
101 Вызывает ConstructNodeTree(InPackageNames)
103 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush")) .Padding(FMargin(4, 8, 4, 4)) [ SNew(SVerticalBox) // Report Message +SVerticalBox::Slot() .AutoHeight() .Padding(0, 4) [ SNew(STextBlock) .Text(InReportMessage) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] // Tree of packages in the report +SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(ReportTreeView, SStormSyncReportTreeView) .TreeItemsSource(&PackageReportRootNode.Children) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SStormSyncReportDialog::GenerateTreeRow) .OnGetChildren_Static(&SStormSyncReportDialog::GetChildrenForTree) ] ] ] ]
138 Если (ensure(ReportTreeView.IsValid()))
140   Вызывает PackageReportRootNode.ExpandChildrenRecursively(ReportTreeView.ToSharedRef())
```

<a id="sym-906159"></a>

## SStormSyncReportDialog::CloseDialog

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 144 · function

```
void SStormSyncReportDialog::CloseDialog()
```

AST · строки 144–152

```
146 Объявляет — const TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
148 Если (Window.IsValid())
150   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-906160"></a>

## SStormSyncReportDialog::SetStateRecursive

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 154 · function

```
void SStormSyncReportDialog::SetStateRecursive(TSharedPtr<FStormSyncPackageReportNode> TreeItem,bool bIsChecked)
```

AST · строки 154–180

```
156 Если (!TreeItem.IsValid())
158   Завершает вызов без значения
161 Записывает в TreeItem->CheckedState значение bIsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
163 Если (TreeItem->bShouldMigratePackage)
165   Записывает в *(TreeItem->bShouldMigratePackage) значение bIsChecked
168 Объявляет — TArray<TSharedPtr<FStormSyncPackageReportNode>> Children;
169 Вызывает GetChildrenForTree(TreeItem, Children)
171 Перебор — for (const TSharedPtr<FStormSyncPackageReportNode>& Child : Children)
173   Если (!Child.IsValid())
175     Переходит к следующей итерации — continue;
178   Вызывает SetStateRecursive(Child, bIsChecked)
```

<a id="sym-906161"></a>

## SStormSyncReportDialog::GetEnabledCheckState

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 182 · function

```
ECheckBoxState SStormSyncReportDialog::GetEnabledCheckState(TSharedPtr<FStormSyncPackageReportNode> TreeItem)
```

AST · строки 182–185

```
184 Возвращает TreeItem->CheckedState
```

<a id="sym-906162"></a>

## SStormSyncReportDialog::CheckBoxStateChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 187 · function

```
void SStormSyncReportDialog::CheckBoxStateChanged(ECheckBoxState InCheckBoxState,TSharedPtr<FStormSyncPackageReportNode> TreeItem,TSharedRef<STableViewBase> OwnerTable)
```

AST · строки 187–208

```
189 Вызывает SetStateRecursive(TreeItem, InCheckBoxState == ECheckBoxState::Checked)
191 Объявляет — FStormSyncPackageReportNode* CurrentParent = TreeItem->Parent;
192 Цикл с условием — while (CurrentParent != nullptr)
194   Объявляет — bool bAnyChildIsChecked = false;
195   Объявляет — bool bAllChildrenAreChecked = true;
197   Перебор — for (const TSharedPtr<FStormSyncPackageReportNode>& Child : CurrentParent->Children)
199     Обновляет bAnyChildIsChecked операцией |= с Child->CheckedState != ECheckBoxState::Unchecked
200     Обновляет bAllChildrenAreChecked операцией &= с Child->CheckedState != ECheckBoxState::Unchecked
203   Записывает в CurrentParent->CheckedState значение bAllChildrenAreChecked ? ECheckBoxState::Checked : (bAnyChildIsChecked ? ECheckBoxState::Undetermined : ECheckBoxState::Unchecked)
204   Записывает в CurrentParent значение CurrentParent->Parent
207 Вызывает OwnerTable.Get().RebuildList()
```

<a id="sym-906163"></a>

## SStormSyncReportDialog::ConstructNodeTree

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 210 · function

```
void SStormSyncReportDialog::ConstructNodeTree(TArray<FStormSyncReportPackageData> & PackageNames)
```

AST · строки 210–216

```
212 Перебор — for (FStormSyncReportPackageData& Package : PackageNames)
214   Вызывает PackageReportRootNode.AddPackage(Package.Name, &Package.bShouldIncludePackage)
```

<a id="sym-906164"></a>

## SStormSyncReportDialog::GenerateTreeRow

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 218 · function

```
TSharedRef<ITableRow> SStormSyncReportDialog::GenerateTreeRow(TSharedPtr<FStormSyncPackageReportNode> TreeItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 218–250

```
220 Вызывает check(TreeItem.IsValid())
222 Объявляет — const FSlateBrush* IconBrush = GetNodeIcon(TreeItem);
224 Возвращает SNew(STableRow<TSharedPtr<FStormSyncPackageReportNode>>, OwnerTable) [ // Icon SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .OnCheckStateChanged_Static(&SStormSyncReportDialog::CheckBoxStateChanged, TreeItem, OwnerTable) .IsChecked_Static(&SStormSyncReportDialog::GetEnabledCheckState, TreeItem) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(IconBrush) ] // Name + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(STextBlock) .Text(FText::FromString(TreeItem->NodeName)) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-906165"></a>

## SStormSyncReportDialog::GetChildrenForTree

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 252 · function

```
void SStormSyncReportDialog::GetChildrenForTree(const TSharedPtr<FStormSyncPackageReportNode> TreeItem,TArray<TSharedPtr<FStormSyncPackageReportNode>> & OutChildren)
```

Выполняет присваивание OutChildren из TreeItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–255

```
254 Записывает в OutChildren значение TreeItem->Children
```

<a id="sym-906166"></a>

## SStormSyncReportDialog::GetNodeIcon

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.cpp, строка 257 · function

```
const FSlateBrush * SStormSyncReportDialog::GetNodeIcon(const TSharedPtr<FStormSyncPackageReportNode> & ReportNode) const
```

AST · строки 257–270

```
259 Если (!ReportNode->bIsFolder)
261   Возвращает PackageBrush
264 Если (ReportTreeView->IsItemExpanded(ReportNode))
266   Возвращает FolderOpenBrush
269 Возвращает FolderClosedBrush
```

<a id="sym-906167"></a>

## FStormSyncReportPackageData::FStormSyncReportPackageData

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 20 · function

```
FStormSyncReportPackageData::FStormSyncReportPackageData(const FString & InName,const bool bInShouldMigratePackage)
```

AST · строки 20–24

```
21 Инициализирует — : Name(InName) , bShouldIncludePackage(bInShouldMigratePackage)
23 Пустое тело функции.
```

<a id="sym-906168"></a>

## FStormSyncReportPackageData::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 26 · prototype

```
FString FStormSyncReportPackageData::ToString() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906154)

<a id="sym-906169"></a>

## FStormSyncPackageReportNode::FStormSyncPackageReportNode

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 51 · function

```
FStormSyncPackageReportNode::FStormSyncPackageReportNode()
```

AST · строки 51–57

```
52 Инициализирует — : CheckedState(ECheckBoxState::Undetermined) , bShouldMigratePackage(nullptr) , bIsFolder(false) , Parent(nullptr)
56 Пустое тело функции.
```

<a id="sym-906170"></a>

## FStormSyncPackageReportNode::FStormSyncPackageReportNode

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 59 · function

```
FStormSyncPackageReportNode::FStormSyncPackageReportNode(const FString & InNodeName,bool InIsFolder)
```

AST · строки 59–66

```
60 Инициализирует — : NodeName(InNodeName) , CheckedState(ECheckBoxState::Undetermined) , bShouldMigratePackage(nullptr) , bIsFolder(InIsFolder) , Parent(nullptr)
65 Пустое тело функции.
```

<a id="sym-906171"></a>

## FStormSyncPackageReportNode::AddPackage

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 69 · prototype

```
void FStormSyncPackageReportNode::AddPackage(const FString & PackageName,bool * bInShouldMigratePackage)
```

[Разбор связанной реализации](symbols-0907.md#sym-906155)

Комментарий исходника

```
Adds the path to the tree relative to this node, creating nodes as needed.
```

<a id="sym-906172"></a>

## FStormSyncPackageReportNode::ExpandChildrenRecursively

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 72 · prototype

```
void FStormSyncPackageReportNode::ExpandChildrenRecursively(const TSharedRef<SStormSyncReportTreeView> & InTreeView)
```

[Разбор связанной реализации](symbols-0907.md#sym-906156)

Комментарий исходника

```
Expands this node and all its children
```

<a id="sym-906173"></a>

## FStormSyncPackageReportNode::AddPackage_Recursive

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 82 · prototype

```
FChildrenState FStormSyncPackageReportNode::AddPackage_Recursive(TArray<FString> & PathElements,bool * bInShouldMigratePackage)
```

[Разбор связанной реализации](symbols-0907.md#sym-906157)

Комментарий исходника

```
Helper function for AddPackage. PathElements is the tokenized path delimited by "/"
```

<a id="sym-906174"></a>

## SStormSyncReportDialog::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 94 · function

```
SStormSyncReportDialog::SLATE_BEGIN_ARGS(SStormSyncReportDialog)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-906175"></a>

## SStormSyncReportDialog::SLATE_END_ARGS

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 95 · prototype

```
SStormSyncReportDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-906176"></a>

## SStormSyncReportDialog::CloseDialog

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 101 · prototype

```
void SStormSyncReportDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-0907.md#sym-906159)

Комментарий исходника

```
Closes the dialog.
```

<a id="sym-906177"></a>

## SStormSyncReportDialog::SetStateRecursive

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 113 · prototype

```
void SStormSyncReportDialog::SetStateRecursive(TSharedPtr<FStormSyncPackageReportNode> TreeItem,bool bIsChecked)
```

[Разбор связанной реализации](symbols-0907.md#sym-906160)

Комментарий исходника

```
Recursively sets the checked/active state of every child of this node in the tree when a checkbox is toggled.
```

<a id="sym-906178"></a>

## SStormSyncReportDialog::GetEnabledCheckState

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 116 · prototype

```
ECheckBoxState SStormSyncReportDialog::GetEnabledCheckState(TSharedPtr<FStormSyncPackageReportNode> TreeItem)
```

[Разбор связанной реализации](symbols-0907.md#sym-906161)

Комментарий исходника

```
Callback to check whether a checkbox is checked or not.
```

<a id="sym-906179"></a>

## SStormSyncReportDialog::CheckBoxStateChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 119 · prototype

```
void SStormSyncReportDialog::CheckBoxStateChanged(ECheckBoxState InCheckBoxState,TSharedPtr<FStormSyncPackageReportNode> TreeItem,TSharedRef<STableViewBase> OwnerTable)
```

[Разбор связанной реализации](symbols-0907.md#sym-906162)

Комментарий исходника

```
Callback called whenever a checkbox is toggled.
```

<a id="sym-906180"></a>

## SStormSyncReportDialog::ConstructNodeTree

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 122 · prototype

```
void SStormSyncReportDialog::ConstructNodeTree(TArray<FStormSyncReportPackageData> & PackageNames)
```

[Разбор связанной реализации](symbols-0907.md#sym-906163)

Комментарий исходника

```
Constructs the node tree given the list of package names
```

<a id="sym-906181"></a>

## SStormSyncReportDialog::GenerateTreeRow

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 125 · prototype

```
TSharedRef<ITableRow> SStormSyncReportDialog::GenerateTreeRow(TSharedPtr<FStormSyncPackageReportNode> TreeItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906164)

Комментарий исходника

```
Handler to generate a row in the report tree
```

<a id="sym-906182"></a>

## SStormSyncReportDialog::GetChildrenForTree

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 128 · prototype

```
void SStormSyncReportDialog::GetChildrenForTree(TSharedPtr<FStormSyncPackageReportNode> TreeItem,TArray<TSharedPtr<FStormSyncPackageReportNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0907.md#sym-906165)

Комментарий исходника

```
Gets the children for the specified tree item
```

<a id="sym-906183"></a>

## SStormSyncReportDialog::GetNodeIcon

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/SStormSyncReportDialog.h, строка 131 · prototype

```
const FSlateBrush * SStormSyncReportDialog::GetNodeIcon(const TSharedPtr<FStormSyncPackageReportNode> & ReportNode) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906166)

Комментарий исходника

```
Determines which image to display next to a node
```

<a id="sym-906184"></a>

## SStormSyncStatusWidget::Construct

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 17 · function

```
void SStormSyncStatusWidget::Construct(const FArguments & InArgs,const TSharedRef<FStormSyncTransportStatusResponse> & InStatusResponse)
```

AST · строки 17–189

```
19 Объявляет — FStormSyncTransportStatusResponse& StatusResponse = InStatusResponse.Get();
20 Вызывает UE_LOGF(LogStormSyncEditor, Display, "Construct StormSyncStatusWidget with %ls", *StatusResponse.ToString())
22 Объявляет — const FStormSyncConnectionInfo RemoteInfo = InStatusResponse->ConnectionInfo;
23 Вызывает UE_LOGF(LogStormSyncEditor, Display, "\t Remote: %ls", *RemoteInfo.ToString())
25 Перебор — for (const FStormSyncFileModifierInfo& Modifier : StatusResponse.Modifiers)
27   Вызывает UE_LOGF(LogStormSyncEditor, Display, "\t\t Modifier: %ls", *Modifier.ToString())
29   Объявляет — FStormSyncImportFileInfo Info;
32   Записывает в Info.ImportReason значение UEnum::GetDisplayValueAsText(Modifier.ModifierOperation)
33   Записывает в Info.ImportReasonTooltip значение GetModifierOperationTooltip(Modifier.ModifierOperation)
34   Записывает в Info.FileDependency значение Modifier.FileDependency
36   Вызывает ListSource.Add(MakeShared<FStormSyncImportFileInfo>(Info))
39 Объявляет — const TSharedRef<SWidget> StatusPanel = InStatusResponse->bNeedsSynchronization ? CreateModifiersListPanel() : CreateInSyncPanel();
41 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush")) .Padding(18) [ SAssignNew(Wizard, SWizard) .OnCanceled(this, &SStormSyncStatusWidget::OnCancelButtonClicked) .OnFinished(this, &SStormSyncStatusWidget::OnFinish) .CanFinish(this, &SStormSyncStatusWidget::CanFinish) .ShowPageList(false) // Main page +SWizard::Page() [ SNew(SVerticalBox) // Page Description +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("PageDescription_01", "This is the result of a status request from the following remote instance:")) ] // Remote information (TODO: Might rework in its standalone widget) +SVerticalBox::Slot() .Padding(16.f, 8.f, 0.f, 4.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(LOCTEXT("Remote_Hostname", "Remote Hostname:")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.f) .Padding(4.f, 0.f) [ SNew(STextBlock) .Text(FText::FromString(RemoteInfo.HostName)) ] ] +SVerticalBox::Slot() .Padding(16.f, 8.f, 0.f, 4.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(LOCTEXT("Remote_ProjectName", "Remote Project Name:")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.f) .Padding(4.f, 0.f) [ SNew(STextBlock) .Text(FText::FromString(RemoteInfo.ProjectName)) ] ] +SVerticalBox::Slot() .Padding(16.f, 8.f, 0.f, 4.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(LOCTEXT("Remote_ProjectDir", "Remote Project Directory:")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.f) .Padding(4.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("Remote_ProjectDir_Value", "Dir")) .Text(FText::FromString(RemoteInfo.ProjectDir)) ] ] +SVerticalBox::Slot() .Padding(16.f, 8.f, 0.f, 4.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(LOCTEXT("Remote_InstanceId", "Remote Instance ID:")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.f) .Padding(4.f, 0.f) [ SNew(STextBlock) .Text(FText::FromString(RemoteInfo.InstanceId.ToString())) ] ] +SVerticalBox::Slot() .Padding(16.f, 8.f, 0.f, 4.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(LOCTEXT("Remote_InstanceType", "Remote Instance Type:")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.f) .Padding(4.f, 0.f) [ SNew(STextBlock) .Text(UEnum::GetDisplayValueAsText(RemoteInfo.InstanceType)) ] ] // Status Panel +SVerticalBox::Slot() .FillHeight(1.f) .Padding(0.f, 8.f) [ StatusPanel ] ] ] ]
```

<a id="sym-906185"></a>

## SStormSyncStatusWidget::CreateWindow

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 191 · function

```
TSharedRef<SWindow> SStormSyncStatusWidget::CreateWindow(const TSharedRef<FStormSyncTransportStatusResponse> & InStatusResponse)
```

AST · строки 191–201

```
193 Возвращает SNew(SWindow) .Title(LOCTEXT("Window_Title", "Storm Sync | Status Response")) .ClientSize(FVector2D(960, 700)) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew(SStormSyncStatusWidget, InStatusResponse) ]
```

<a id="sym-906186"></a>

## SStormSyncStatusWidget::OpenDialog

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 203 · function

```
void SStormSyncStatusWidget::OpenDialog(const TSharedRef<FStormSyncTransportStatusResponse> & InStatusResponse)
```

AST · строки 203–218

```
205 Объявляет — const TSharedRef<SWindow> Window = CreateWindow(InStatusResponse);
207 Объявляет — const IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
208 Объявляет — const TSharedPtr<SWindow> ParentWindow = MainFrameModule.GetParentWindow();
210 Если (ParentWindow.IsValid())
212   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window, MainFrameModule.GetParentWindow().ToSharedRef())
214 Иначе
216   Вызывает FSlateApplication::Get().AddWindow(Window)
```

<a id="sym-906187"></a>

## SStormSyncStatusWidget::GetSortModeForColumn

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 220 · function

```
EColumnSortMode::Type SStormSyncStatusWidget::GetSortModeForColumn(const FName InColumnId) const
```

AST · строки 220–228

```
222 Если (ColumnIdToSort == InColumnId)
224   Возвращает ActiveSortMode
227 Возвращает EColumnSortMode::None
```

<a id="sym-906188"></a>

## SStormSyncStatusWidget::OnSortAttributeEntries

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 230 · function

```
void SStormSyncStatusWidget::OnSortAttributeEntries(EColumnSortPriority::Type InPriority,const FName & InColumnId,EColumnSortMode::Type InSortMode)
```

AST · строки 230–271

```
232 Записывает в ColumnIdToSort значение InColumnId
233 Записывает в ActiveSortMode значение InSortMode
235 Вызывает ListSource.Sort([InColumnId, InSortMode](const TSharedPtr<FStormSyncImportFileInfo>& Left, const TSharedPtr<FStormSyncImportFileInfo>& Right) { if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_FileSize) { return InSortMode == EColumnSortMode::Ascending ? Left->FileDependency.FileSize < Right->FileDependency.FileSize : Left->FileDependency.FileSize > Right->FileDependency.FileSize; } if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_Timestamp) { return InSortMode == EColumnSortMode::Ascending ? Left->FileDependency.Timestamp < Right->FileDependency.Timestamp : Left->FileDependency.Timestamp > Right->FileDependency.Timestamp; } int32 CompareResult = 0; if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_PackageName) { CompareResult = Left->FileDependency.PackageName.Compare(Right->FileDependency.PackageName); } if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_FileHash) { CompareResult = Left->FileDependency.FileHash.Compare(Right->FileDependency.FileHash); } if (InColumnId == StormSync::SlateWidgetRow::HeaderRow_ImportReason) { CompareResult = Left->ImportReason.ToString().Compare(Right->ImportReason.ToString()); } return InSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0; })
270 Вызывает ListView->RequestListRefresh()
```

<a id="sym-906189"></a>

## SStormSyncStatusWidget::OnSortAttributeEntries::__anon4c5c5d9f0102

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 236 · function

```
SStormSyncStatusWidget::OnSortAttributeEntries::__anon4c5c5d9f0102(const TSharedPtr<FStormSyncImportFileInfo>& Left, const TSharedPtr<FStormSyncImportFileInfo>& Right)
```

Лямбда AST · строки 236–268

```
235 Захват лямбды — [InColumnId, InSortMode]
237 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_FileSize)
239   Возвращает InSortMode == EColumnSortMode::Ascending ? Left->FileDependency.FileSize < Right->FileDependency.FileSize : Left->FileDependency.FileSize > Right->FileDependency.FileSize
244 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_Timestamp)
246   Возвращает InSortMode == EColumnSortMode::Ascending ? Left->FileDependency.Timestamp < Right->FileDependency.Timestamp : Left->FileDependency.Timestamp > Right->FileDependency.Timestamp
251 Объявляет — int32 CompareResult = 0;
252 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_PackageName)
254   Записывает в CompareResult значение Left->FileDependency.PackageName.Compare(Right->FileDependency.PackageName)
257 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_FileHash)
259   Записывает в CompareResult значение Left->FileDependency.FileHash.Compare(Right->FileDependency.FileHash)
262 Если (InColumnId == StormSync::SlateWidgetRow::HeaderRow_ImportReason)
264   Записывает в CompareResult значение Left->ImportReason.ToString().Compare(Right->ImportReason.ToString())
267 Возвращает InSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0
```

<a id="sym-906190"></a>

## SStormSyncStatusWidget::MakeFileDependencyWidget

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 273 · function

```
TSharedRef<ITableRow> SStormSyncStatusWidget::MakeFileDependencyWidget(const TSharedPtr<FStormSyncImportFileInfo> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 273–276

```
275 Возвращает SNew(SStormSyncFileDependencyWidgetRow, OwnerTable).Item(InItem)
```

<a id="sym-906191"></a>

## SStormSyncStatusWidget::GetModifierOperationTooltip

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 278 · function

```
FText SStormSyncStatusWidget::GetModifierOperationTooltip(EStormSyncModifierOperation InModifierOperation)
```

AST · строки 278–292

```
280 Выбор ветви — switch (InModifierOperation)
282   Ветка EStormSyncModifierOperation::Addition
283     Возвращает LOCTEXT("Operation_Addition_Description", "This is an addition, meaning remote is missing the file.")
284   Ветка EStormSyncModifierOperation::Missing
285     Возвращает LOCTEXT("Operation_Missing_Description", "This is a missing situation, meaning remote has the file but local has not.")
286   Ветка EStormSyncModifierOperation::Overwrite
287     Возвращает LOCTEXT("Operation_Overwrite_Description", "This is an overwrite, meaning both remote and local have the file, but in a different state (mismatch filesize, hash, etc.)")
288   Ветка default
289     Вызывает UE_LOGF(LogStormSyncEditor, Warning, "SStormSyncStatusWidget::GetModifierOperationTooltip: Invalid operation %d", static_cast<int32>(InModifierOperation))
290     Возвращает FText::GetEmpty()
```

<a id="sym-906192"></a>

## SStormSyncStatusWidget::CreateModifiersListPanel

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 294 · function

```
TSharedRef<SWidget> SStormSyncStatusWidget::CreateModifiersListPanel()
```

AST · строки 294–341

```
296 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f) [ SNew(STextBlock) .Text(LOCTEXT("File_Diff_Description", "Here is the list of files with different states (between local project and remote).")) ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(0.f, 8.f) [ SAssignNew(ListView, SListView<TSharedPtr<FStormSyncImportFileInfo>>) .ListItemsSource(&ListSource) .HeaderRow(SNew(SHeaderRow) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_PackageName) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_PackageName) .SortMode(this, &SStormSyncStatusWidget::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_PackageName) .OnSort(this, &SStormSyncStatusWidget::OnSortAttributeEntries) .FillWidth(0.3f) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_ImportReason) // Slightly repurpose import reason to display modifier operation .DefaultLabel(LOCTEXT("MimatchReason", "Mismatch Reason")) .SortMode(this, &SStormSyncStatusWidget::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_ImportReason) .OnSort(this, &SStormSyncStatusWidget::OnSortAttributeEntries) .FillWidth(0.2f) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_FileSize) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_FileSize) .SortMode(this, &SStormSyncStatusWidget::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_FileSize) .OnSort(this, &SStormSyncStatusWidget::OnSortAttributeEntries) .FillWidth(0.1f) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_Timestamp) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_Timestamp) .SortMode(this, &SStormSyncStatusWidget::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_Timestamp) .OnSort(this, &SStormSyncStatusWidget::OnSortAttributeEntries) .FillWidth(0.2f) +SHeaderRow::Column(StormSync::SlateWidgetRow::HeaderRow_FileHash) .DefaultLabel(StormSync::SlateWidgetRow::DefaultLabel_FileHash) .SortMode(this, &SStormSyncStatusWidget::GetSortModeForColumn, StormSync::SlateWidgetRow::HeaderRow_FileHash) .OnSort(this, &SStormSyncStatusWidget::OnSortAttributeEntries) .FillWidth(0.2f) ) .OnGenerateRow(this, &SStormSyncStatusWidget::MakeFileDependencyWidget) ]
```

<a id="sym-906193"></a>

## SStormSyncStatusWidget::CreateInSyncPanel

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 343 · function

```
TSharedRef<SWidget> SStormSyncStatusWidget::CreateInSyncPanel()
```

AST · строки 343–371

```
345 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(32.f) .HAlign(HAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2d(48.f)) .Image(FAppStyle::GetBrush("Icons.Check")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 16.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("Font.Large.Bold")) .Text(LOCTEXT("Status_InSync", "In Sync!")) ] ]
```

<a id="sym-906194"></a>

## SStormSyncStatusWidget::OnCancelButtonClicked

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 373 · function

```
void SStormSyncStatusWidget::OnCancelButtonClicked()
```

Передаёт управление CloseDialog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает CloseDialog()
```

<a id="sym-906195"></a>

## SStormSyncStatusWidget::OnFinish

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 378 · function

```
void SStormSyncStatusWidget::OnFinish()
```

AST · строки 378–382

```
380 Вызывает check(CanFinish())
381 Вызывает CloseDialog()
```

<a id="sym-906196"></a>

## SStormSyncStatusWidget::CanFinish

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 384 · function

```
bool SStormSyncStatusWidget::CanFinish() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 384–387

```
386 Возвращает true
```

<a id="sym-906197"></a>

## SStormSyncStatusWidget::CloseDialog

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.cpp, строка 389 · function

```
void SStormSyncStatusWidget::CloseDialog()
```

AST · строки 389–396

```
391 Объявляет — const TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
392 Если (ContainingWindow.IsValid())
394   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-906198"></a>

## SStormSyncStatusWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 17 · function

```
SStormSyncStatusWidget::SLATE_BEGIN_ARGS(SStormSyncStatusWidget)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-906199"></a>

## SStormSyncStatusWidget::SLATE_END_ARGS

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 18 · prototype

```
SStormSyncStatusWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-906200"></a>

## SStormSyncStatusWidget::CreateWindow

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 24 · prototype

```
TSharedRef<SWindow> SStormSyncStatusWidget::CreateWindow(const TSharedRef<FStormSyncTransportStatusResponse> & InStatusResponse)
```

[Разбор связанной реализации](symbols-0907.md#sym-906185)

Комментарий исходника

```
Create a new SWindow with a single status widget child
```

<a id="sym-906201"></a>

## SStormSyncStatusWidget::OpenDialog

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 27 · prototype

```
void SStormSyncStatusWidget::OpenDialog(const TSharedRef<FStormSyncTransportStatusResponse> & InStatusResponse)
```

[Разбор связанной реализации](symbols-0907.md#sym-906186)

Комментарий исходника

```
Creates and opens a new status widget window
```

<a id="sym-906202"></a>

## SStormSyncStatusWidget::GetSortModeForColumn

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 51 · prototype

```
EColumnSortMode::Type SStormSyncStatusWidget::GetSortModeForColumn(FName InColumnId) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906187)

Комментарий исходника

```
Returns last stored sort mode for column id if it matches last column being sorted
```

<a id="sym-906203"></a>

## SStormSyncStatusWidget::OnSortAttributeEntries

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 54 · prototype

```
void SStormSyncStatusWidget::OnSortAttributeEntries(EColumnSortPriority::Type InPriority,const FName & InColumnId,EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0907.md#sym-906188)

Комментарий исходника

```
Updates both ColumnIdToSort and ActiveSortMode before performing the sort
```

<a id="sym-906204"></a>

## SStormSyncStatusWidget::MakeFileDependencyWidget

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 57 · prototype

```
TSharedRef<ITableRow> SStormSyncStatusWidget::MakeFileDependencyWidget(TSharedPtr<FStormSyncImportFileInfo> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906190)

Комментарий исходника

```
Generate table row for file dependency list view
```

<a id="sym-906205"></a>

## SStormSyncStatusWidget::GetModifierOperationTooltip

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 60 · prototype

```
FText SStormSyncStatusWidget::GetModifierOperationTooltip(EStormSyncModifierOperation InModifierOperation)
```

[Разбор связанной реализации](symbols-0907.md#sym-906191)

Комментарий исходника

```
Returns the display text for a given modifier operation
```

<a id="sym-906206"></a>

## SStormSyncStatusWidget::CreateModifiersListPanel

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 63 · prototype

```
TSharedRef<SWidget> SStormSyncStatusWidget::CreateModifiersListPanel()
```

[Разбор связанной реализации](symbols-0907.md#sym-906192)

Комментарий исходника

```
Create widget panel showing list of modifiers (if response bNeedsSynchronization is true)
```

<a id="sym-906207"></a>

## SStormSyncStatusWidget::CreateInSyncPanel

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 66 · prototype

```
TSharedRef<SWidget> SStormSyncStatusWidget::CreateInSyncPanel()
```

[Разбор связанной реализации](symbols-0907.md#sym-906193)

Комментарий исходника

```
Create widget panel showing the "In Sync" text (if response bNeedsSynchronization is false)
```

<a id="sym-906208"></a>

## SStormSyncStatusWidget::OnCancelButtonClicked

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 69 · prototype

```
void SStormSyncStatusWidget::OnCancelButtonClicked()
```

[Разбор связанной реализации](symbols-0907.md#sym-906194)

Комментарий исходника

```
Handler for cancel button, which closes the dialog
```

<a id="sym-906209"></a>

## SStormSyncStatusWidget::OnFinish

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 72 · prototype

```
void SStormSyncStatusWidget::OnFinish()
```

[Разбор связанной реализации](symbols-0907.md#sym-906195)

Комментарий исходника

```
Handler for finish wizard button, which simply closes the dialog
```

<a id="sym-906210"></a>

## SStormSyncStatusWidget::CanFinish

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 75 · prototype

```
bool SStormSyncStatusWidget::CanFinish() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906196)

Комментарий исходника

```
Returns whether wizard can be completed
```

<a id="sym-906211"></a>

## SStormSyncStatusWidget::CloseDialog

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Slate/Status/SStormSyncStatusWidget.h, строка 78 · prototype

```
void SStormSyncStatusWidget::CloseDialog()
```

[Разбор связанной реализации](symbols-0907.md#sym-906197)

Комментарий исходника

```
Closes the dialog
```

<a id="sym-906212"></a>

## FStormSyncEditorModule::StartupModule

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 20 · function

```
void FStormSyncEditorModule::StartupModule()
```

AST · строки 20–39

```
23 Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryConnection.AddRaw(this, &FStormSyncEditorModule::OnServiceDiscoveryConnection)
24 Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryStateChange.AddRaw(this, &FStormSyncEditorModule::OnServiceDiscoveryStateChange)
25 Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryServerStatusChange.AddRaw(this, &FStormSyncEditorModule::OnServiceDiscoveryServerStatusChange)
26 Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryDisconnection.AddRaw(this, &FStormSyncEditorModule::OnServiceDiscoveryDisconnection)
29 Записывает в AssetFolderContextMenu значение MakeShared<FStormSyncAssetFolderContextMenu>()
30 Вызывает AssetFolderContextMenu->Initialize()
33 Вызывает RegisterDetailsCustomizations()
35 Если (GIsEditor && !IsRunningCommandlet())
37   Вызывает RegisterConsoleCommands()
```

<a id="sym-906213"></a>

## FStormSyncEditorModule::ShutdownModule

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 41 · function

```
void FStormSyncEditorModule::ShutdownModule()
```

AST · строки 41–60

```
44 Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryConnection.RemoveAll(this)
45 Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryStateChange.RemoveAll(this)
46 Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryServerStatusChange.RemoveAll(this)
47 Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryDisconnection.RemoveAll(this)
49 Если (AssetFolderContextMenu.IsValid())
51   Вызывает AssetFolderContextMenu->Shutdown()
52   Вызывает AssetFolderContextMenu.Reset()
56 Вызывает UnregisterDetailsCustomizations()
59 Вызывает UnregisterConsoleCommands()
```

<a id="sym-906214"></a>

## FStormSyncEditorModule::CreateWizard

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 62 · function

```
TSharedRef<IStormSyncImportWizard> FStormSyncEditorModule::CreateWizard(const TArray<FStormSyncImportFileInfo> & InFilesToImport,const TArray<FStormSyncImportFileInfo> & InBufferFiles)
```

AST · строки 62–85

```
64 Объявляет — const TSharedRef<SStormSyncImportWizard> ImportWizard = SNew(SStormSyncImportWizard, InFilesToImport, InBufferFiles);
66 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("Window_Title", "Storm Sync | Import files from local pak")) .ClientSize(FVector2D(960, 700)) .SupportsMaximize(false) .SupportsMinimize(false) [ ImportWizard->AsShared() ];
75 Объявляет — TSharedPtr<SWindow> ParentWindow;
77 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
79   Объявляет — const IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
80   Записывает в ParentWindow значение MainFrame.GetParentWindow()
83 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
84 Возвращает ImportWizard
```

<a id="sym-906215"></a>

## FStormSyncEditorModule::BuildPushAssetsMenuSection

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 87 · function

```
void FStormSyncEditorModule::BuildPushAssetsMenuSection(FMenuBuilder & InMenuBuilder,const TArray<FName> InPackageNames,const bool bInIsPushing) const
```

AST · строки 87–94

```
90 Если (AssetFolderContextMenu.IsValid())
92   Вызывает AssetFolderContextMenu->BuildPushAssetsMenuSection(InMenuBuilder, InPackageNames, bInIsPushing)
```

<a id="sym-906216"></a>

## FStormSyncEditorModule::BuildCompareWithMenuSection

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 96 · function

```
void FStormSyncEditorModule::BuildCompareWithMenuSection(FMenuBuilder & InMenuBuilder,const TArray<FName> InPackageNames) const
```

AST · строки 96–103

```
99 Если (AssetFolderContextMenu.IsValid())
101   Вызывает AssetFolderContextMenu->BuildCompareWithMenuSection(InMenuBuilder, InPackageNames)
```

<a id="sym-906217"></a>

## FStormSyncEditorModule::GetDirtyAssets

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 105 · function

```
TArray<FAssetData> FStormSyncEditorModule::GetDirtyAssets(const TArray<FName> & InPackageNames,FText & OutDisabledReason) const
```

AST · строки 105–116

```
108 Объявляет — TArray<FAssetData> AssetsData;
110 Если (AssetFolderContextMenu.IsValid())
112   Записывает в AssetsData значение AssetFolderContextMenu->GetDirtyAssets(InPackageNames, OutDisabledReason)
115 Возвращает AssetsData
```

<a id="sym-906218"></a>

## FStormSyncEditorModule::GetRegisteredConnections

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 118 · function

```
TMap<FMessageAddress,FStormSyncConnectedDevice> FStormSyncEditorModule::GetRegisteredConnections()
```

AST · строки 118–122

```
120 Объявляет — FScopeLock ConnectionsLock(&ConnectionsCriticalSection);
121 Возвращает RegisteredConnections
```

<a id="sym-906219"></a>

## FStormSyncEditorModule::RegisterDetailsCustomizations

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 124 · function

```
void FStormSyncEditorModule::RegisterDetailsCustomizations() const
```

AST · строки 124–132

```
127 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
128 Вызывает PropertyModule.RegisterCustomClassLayout( UStormSyncTransportSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FStormSyncTransportSettingsDetailsCustomization::MakeInstance) )
```

<a id="sym-906220"></a>

## FStormSyncEditorModule::UnregisterDetailsCustomizations

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 134 · function

```
void FStormSyncEditorModule::UnregisterDetailsCustomizations() const
```

AST · строки 134–145

```
136 Если (!UObjectInitialized())
138   Завершает вызов без значения
141 Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
143   Вызывает PropertyEditorModule->UnregisterCustomClassLayout(UStormSyncTransportSettings::StaticClass()->GetFName())
```

<a id="sym-906221"></a>

## FStormSyncEditorModule::RegisterConsoleCommands

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 147 · function

```
void FStormSyncEditorModule::RegisterConsoleCommands()
```

AST · строки 147–162

```
149 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSync.Debug.DumpConnections"), TEXT("Dump to console state of registered connections (service discovery related)"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FStormSyncEditorModule::ExecuteDumpConnections), ECVF_Default ))
156 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSync.Debug.RequestStatus"), TEXT("Sends a status request and outputs sync state for a remote. Usage: <PackageNames>... [-remote=<AddressId>]"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FStormSyncEditorModule::ExecuteRequestStatusCommand), ECVF_Default ))
```

<a id="sym-906222"></a>

## FStormSyncEditorModule::ExecuteDumpConnections

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 164 · function

```
void FStormSyncEditorModule::ExecuteDumpConnections(const TArray<FString> & Args)
```

AST · строки 164–179

```
166 Объявляет — FScopeLock ConnectionsLock(&ConnectionsCriticalSection);
167 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncEditorModule::ExecuteDumpConnections - Listing active connections (%d)", RegisteredConnections.Num())
169 Перебор — for (const TPair<FMessageAddress, FStormSyncConnectedDevice>& RegisteredConnection : RegisteredConnections)
171   Объявляет — FMessageAddress MessageAddress = RegisteredConnection.Key;
172   Объявляет — FStormSyncConnectedDevice Connection = RegisteredConnection.Value;
174   Объявляет — FText Tooltip = GetEntryTooltipForRemote(MessageAddress, Connection);
176   Объявляет — FString ConnectionDescription = FString::Printf(TEXT("\n\n%s\n\n"), *Tooltip.ToString());
177   Вызывает UE_LOGF(LogStormSyncEditor, Display, "%ls (%ls) %ls", *Connection.StormSyncServerAddressId, *Connection.HostName, *ConnectionDescription)
```

<a id="sym-906223"></a>

## FStormSyncEditorModule::UnregisterConsoleCommands

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 181 · function

```
void FStormSyncEditorModule::UnregisterConsoleCommands()
```

AST · строки 181–189

```
183 Перебор — for (IConsoleObject* Cmd : ConsoleCommands)
185   Вызывает IConsoleManager::Get().UnregisterConsoleObject(Cmd)
188 Вызывает ConsoleCommands.Empty()
```

<a id="sym-906224"></a>

## FStormSyncEditorModule::ExecuteRequestStatusCommand

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 191 · function

```
void FStormSyncEditorModule::ExecuteRequestStatusCommand(const TArray<FString> & Args) const
```

AST · строки 191–229

```
193 Объявляет — const FString Argv = FString::Join(Args, TEXT(" "));
194 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncEditorModule::ExecuteStatusCommand - Argv: %ls", *Argv)
197 Объявляет — TArray<FName> PackageNames;
198 Вызывает FStormSyncCommandLineUtils::Parse(*Argv, PackageNames)
200 Если (PackageNames.IsEmpty())
202   Вызывает UE_LOGF(LogStormSyncEditor, Error, "FStormSyncEditorModule::ExecuteStatusCommand - Missing at least one package name to request status.")
203   Завершает вызов без значения
206 Объявляет — FString RemoteAddressId;
207 Вызывает FParse::Value(*Argv, TEXT("-remote="), RemoteAddressId)
208 Если (RemoteAddressId.IsEmpty())
210   Вызывает UE_LOGF(LogStormSyncEditor, Error, "FStormSyncEditorModule::ExecuteStatusCommand - Missing -remote parameter")
211   Завершает вызов без значения
214 Объявляет — FMessageAddress RemoteAddress;
215 Если (!FMessageAddress::Parse(RemoteAddressId, RemoteAddress))
217   Вызывает UE_LOGF(LogStormSyncEditor, Error, "FStormSyncEditorModule::ExecuteStatusCommand - Unable to parse %ls into a Message Address", *RemoteAddressId)
218   Завершает вызов без значения
221 Объявляет — const FOnStormSyncRequestStatusComplete DoneDelegate = FOnStormSyncRequestStatusComplete::CreateLambda([](const TSharedPtr<FStormSyncTransportStatusResponse>& Response) { UE_LOGF(LogStormSyncEditor, Display, "FStormSyncEditorModule::ExecuteStatusCommand - Received response! %ls", *Response->ToString()); SStormSyncStatusWidget::OpenDialog(Response.ToSharedRef()); });
227 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncEditorModule::ExecuteStatusCommand - Send status request on %ls", *RemoteAddress.ToString())
228 Вызывает IStormSyncTransportClientModule::Get().RequestPackagesStatus(RemoteAddress, PackageNames, DoneDelegate)
```

<a id="sym-906225"></a>

## FStormSyncEditorModule::ExecuteRequestStatusCommand::__anoncd74a4500102

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 222 · function

```
FStormSyncEditorModule::ExecuteRequestStatusCommand::__anoncd74a4500102(const TSharedPtr<FStormSyncTransportStatusResponse>& Response)
```

Лямбда AST · строки 222–225

```
221 Захват лямбды — []
223 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncEditorModule::ExecuteStatusCommand - Received response! %ls", *Response->ToString())
224 Вызывает SStormSyncStatusWidget::OpenDialog(Response.ToSharedRef())
```

<a id="sym-906226"></a>

## FStormSyncEditorModule::OnServiceDiscoveryConnection

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 231 · function

```
void FStormSyncEditorModule::OnServiceDiscoveryConnection(const FString & MessageAddressUID,const FStormSyncConnectedDevice & ConnectedDevice)
```

AST · строки 231–242

```
233 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncEditorModule::OnServiceDiscoveryConnection - MessageAddressUID: %ls, Hostname: %ls, ProjectName: %ls", *MessageAddressUID, *ConnectedDevice.HostName, *ConnectedDevice.ProjectName)
235 Объявляет — FScopeLock ConnectionsLock(&ConnectionsCriticalSection);
237 Объявляет — FMessageAddress RemoteMessageAddress;
238 Если (FMessageAddress::Parse(MessageAddressUID, RemoteMessageAddress) && !RegisteredConnections.Contains(RemoteMessageAddress))
240   Вызывает RegisteredConnections.Add(RemoteMessageAddress, ConnectedDevice)
```

<a id="sym-906227"></a>

## FStormSyncEditorModule::OnServiceDiscoveryStateChange

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 244 · function

```
void FStormSyncEditorModule::OnServiceDiscoveryStateChange(const FString & MessageAddressUID,EStormSyncConnectedDeviceState State)
```

AST · строки 244–257

```
246 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncEditorModule::OnServiceDiscoveryStateChange - MessageAddressUID: %ls", *MessageAddressUID)
248 Объявляет — FScopeLock ConnectionsLock(&ConnectionsCriticalSection);
250 Объявляет — FMessageAddress RemoteMessageAddress;
251 Если (FMessageAddress::Parse(MessageAddressUID, RemoteMessageAddress) && RegisteredConnections.Contains(RemoteMessageAddress))
253   Вызывает UE_LOGF(LogStormSyncEditor, Display, "\tRemote State Changed to %ls", *UEnum::GetValueAsString(State))
254   Объявляет — FStormSyncConnectedDevice& Connection = RegisteredConnections.FindChecked(RemoteMessageAddress);
255   Записывает в Connection.State значение State
```

<a id="sym-906228"></a>

## FStormSyncEditorModule::OnServiceDiscoveryServerStatusChange

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 259 · function

```
void FStormSyncEditorModule::OnServiceDiscoveryServerStatusChange(const FString & MessageAddressUID,bool bIsServerRunning)
```

AST · строки 259–272

```
261 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncEditorModule::OnServiceDiscoveryServerStatusChange - MessageAddressUID: %ls", *MessageAddressUID)
263 Объявляет — FScopeLock ConnectionsLock(&ConnectionsCriticalSection);
265 Объявляет — FMessageAddress RemoteMessageAddress;
266 Если (FMessageAddress::Parse(MessageAddressUID, RemoteMessageAddress) && RegisteredConnections.Contains(RemoteMessageAddress))
268   Вызывает UE_LOGF(LogStormSyncEditor, Display, "\tRemote Server Endpoint State Changed to %ls", bIsServerRunning ? TEXT("running") : TEXT("stopped"))
269   Объявляет — FStormSyncConnectedDevice& Connection = RegisteredConnections.FindChecked(RemoteMessageAddress);
270   Записывает в Connection.bIsServerRunning значение bIsServerRunning
```

<a id="sym-906229"></a>

## FStormSyncEditorModule::OnServiceDiscoveryDisconnection

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 274 · function

```
void FStormSyncEditorModule::OnServiceDiscoveryDisconnection(const FString & MessageAddressUID)
```

AST · строки 274–285

```
276 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncEditorModule::OnServiceDiscoveryDisconnection - MessageAddressUID: %ls", *MessageAddressUID)
278 Объявляет — FScopeLock ConnectionsLock(&ConnectionsCriticalSection);
280 Объявляет — FMessageAddress RemoteMessageAddress;
281 Если (FMessageAddress::Parse(MessageAddressUID, RemoteMessageAddress) && RegisteredConnections.Contains(RemoteMessageAddress))
283   Вызывает RegisteredConnections.Remove(RemoteMessageAddress)
```

<a id="sym-906230"></a>

## FStormSyncEditorModule::GetEntryTooltipForRemote

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditor.cpp, строка 287 · function

```
FText FStormSyncEditorModule::GetEntryTooltipForRemote(const FMessageAddress & InRemoteAddress,const FStormSyncConnectedDevice & InConnection)
```

AST · строки 287–301

```
289 Возвращает FText::FromString(FString::Printf( TEXT("State: %s\nAddress ID: %s\nServer State: %s\nStorm Sync Server Address ID: %s,\nStorm Sync Client Address ID: %s,\nHostname: %s\nInstance Type: %s\nProject Name: %s\nProject Directory: %s"), *UEnum::GetValueAsString(InConnection.State), *InRemoteAddress.ToString(), InConnection.bIsServerRunning ? TEXT("Running") : TEXT("Stopped"), *InConnection.StormSyncServerAddressId, *InConnection.StormSyncClientAddressId, *InConnection.HostName, *UEnum::GetValueAsString(InConnection.InstanceType), *InConnection.ProjectName, *InConnection.ProjectDir ))
```

<a id="sym-906231"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditorLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogStormSyncEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-906232"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/StormSyncEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStormSyncEditor,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-906233"></a>

## UStormSyncNotificationSubsystem::Initialize

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 16 · function

```
void UStormSyncNotificationSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

AST · строки 16–37

```
18 Вызывает Super::Initialize(InCollection)
19 Вызывает UE_LOGF(LogStormSyncEditor, Display, "UStormSyncNotificationSubsystem initialized")
22 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
23 Объявляет — FMessageLogInitializationOptions InitOptions;
24 Записывает в InitOptions.bShowFilters значение true
25 Записывает в InitOptions.bShowPages значение true
26 Записывает в InitOptions.bAllowClear значение true
27 Записывает в InitOptions.bDiscardDuplicates значение false
28 Записывает в InitOptions.bShowInLogWindow значение true
29 Записывает в InitOptions.bScrollToBottom значение true
30 Вызывает MessageLogModule.RegisterLogListing(LogName, LOCTEXT("StormSyncLogLabel", "Storm Sync Notifications"), InitOptions)
32 Записывает в MessageLog значение MakeUnique<FMessageLog>(LogName)
34 Вызывает FStormSyncCoreDelegates::OnReceivingBytes.AddUObject(this, &UStormSyncNotificationSubsystem::OnReceivingBytes)
35 Вызывает FStormSyncCoreDelegates::OnStartSendingBuffer.AddUObject(this, &UStormSyncNotificationSubsystem::OnStartSendingBuffer)
36 Вызывает FStormSyncCoreDelegates::OnPreStartSendingBuffer.AddUObject(this, &UStormSyncNotificationSubsystem::OnPreStartSendingBuffer)
```

<a id="sym-906234"></a>

## UStormSyncNotificationSubsystem::Deinitialize

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 39 · function

```
void UStormSyncNotificationSubsystem::Deinitialize()
```

AST · строки 39–61

```
41 Вызывает Super::Deinitialize()
42 Вызывает UE_LOGF(LogStormSyncEditor, Display, "UStormSyncNotificationSubsystem shutdown")
44 Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
47   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::GetModuleChecked<FMessageLogModule>("MessageLog");
48   Вызывает MessageLogModule.UnregisterLogListing(LogName)
51 Если (MessageLog.IsValid())
53   Вызывает MessageLog.Reset()
56 Вызывает FStormSyncCoreDelegates::OnReceivingBytes.RemoveAll(this)
57 Вызывает FStormSyncCoreDelegates::OnStartSendingBuffer.RemoveAll(this)
58 Вызывает FStormSyncCoreDelegates::OnPreStartSendingBuffer.RemoveAll(this)
60 Вызывает Notifications.Empty()
```

<a id="sym-906235"></a>

## UStormSyncNotificationSubsystem::Get

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 63 · function

```
UStormSyncNotificationSubsystem & UStormSyncNotificationSubsystem::Get()
```

Границы Ctags · строки 63–67

```
65 Вызывает check(GEditor)
66 Возвращает *GEditor->GetEditorSubsystem<UStormSyncNotificationSubsystem>()
```

<a id="sym-906236"></a>

## UStormSyncNotificationSubsystem::AddSimpleNotification

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 69 · function

```
TSharedPtr<SNotificationItem> UStormSyncNotificationSubsystem::AddSimpleNotification(const FText & InNotificationText)
```

AST · строки 69–73

```
71 Объявляет — const FNotificationInfo NotifyInfo(InNotificationText);
72 Возвращает FSlateNotificationManager::Get().AddNotification(NotifyInfo)
```

<a id="sym-906237"></a>

## UStormSyncNotificationSubsystem::AddSimpleNotification

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 75 · function

```
TSharedPtr<SNotificationItem> UStormSyncNotificationSubsystem::AddSimpleNotification(const FNotificationInfo & InInfo)
```

AST · строки 75–78

```
77 Возвращает FSlateNotificationManager::Get().AddNotification(InInfo)
```

<a id="sym-906238"></a>

## UStormSyncNotificationSubsystem::NewPage

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 80 · function

```
void UStormSyncNotificationSubsystem::NewPage(const FText & InLabel,const bool bInAppendDateTime)
```

AST · строки 80–93

```
82 Вызывает check(MessageLog.IsValid())
84 Если (bInAppendDateTime)
86   Объявляет — const FText PageLabel = FText::Format(LOCTEXT("PageLabel_DateTime_Format", "{0} - {1}"), InLabel, FText::AsDateTime(FDateTime::UtcNow()));
87   Вызывает MessageLog->NewPage(PageLabel)
89 Иначе
91   Вызывает MessageLog->NewPage(InLabel)
```

<a id="sym-906239"></a>

## UStormSyncNotificationSubsystem::Info

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 95 · function

```
void UStormSyncNotificationSubsystem::Info(const FText & InMessageLogText)
```

AST · строки 95–99

```
97 Вызывает check(MessageLog.IsValid())
98 Вызывает MessageLog->Info(InMessageLogText)
```

<a id="sym-906240"></a>

## UStormSyncNotificationSubsystem::Warning

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 101 · function

```
void UStormSyncNotificationSubsystem::Warning(const FText & InMessageLogText)
```

AST · строки 101–105

```
103 Вызывает check(MessageLog.IsValid())
104 Вызывает MessageLog->Warning(InMessageLogText)
```

<a id="sym-906241"></a>

## UStormSyncNotificationSubsystem::Error

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 107 · function

```
void UStormSyncNotificationSubsystem::Error(const FText & InMessageLogText)
```

AST · строки 107–111

```
109 Вызывает check(MessageLog.IsValid())
110 Вызывает MessageLog->Error(InMessageLogText)
```

<a id="sym-906242"></a>

## UStormSyncNotificationSubsystem::Notify

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 113 · function

```
void UStormSyncNotificationSubsystem::Notify(const EMessageSeverity::Type InSeverity,const FText & InMessageLogText,const bool bInForce)
```

AST · строки 113–124

```
115 Объявляет — const FName LocalLogName = LogName;
116 Объявляет — const FText LocalMessageLogText = InMessageLogText;
119 Вызывает AsyncTask(ENamedThreads::GameThread, [LocalLogName, InSeverity, LocalMessageLogText, bInForce]() { FMessageLog LocalMessageLog(LocalLogName); LocalMessageLog.Notify(LocalMessageLogText, InSeverity, bInForce); })
```

<a id="sym-906243"></a>

## UStormSyncNotificationSubsystem::Notify::__anonf01ce6300102

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 120 · function

```
UStormSyncNotificationSubsystem::Notify::__anonf01ce6300102()
```

Лямбда AST · строки 120–123

```
119 Захват лямбды — [LocalLogName, InSeverity, LocalMessageLogText, bInForce]
121 Объявляет — FMessageLog LocalMessageLog(LocalLogName);
122 Вызывает LocalMessageLog.Notify(LocalMessageLogText, InSeverity, bInForce)
```

<a id="sym-906244"></a>

## UStormSyncNotificationSubsystem::HandlePushResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 126 · function

```
void UStormSyncNotificationSubsystem::HandlePushResponse(const TSharedPtr<FStormSyncTransportPushResponse> & InResponse)
```

AST с фрагментами · строки 126–136

```
128 Вызывает check(InResponse.IsValid())
129 Вызывает UE_LOGF(LogStormSyncEditor, Display, "UStormSyncNotificationSubsystem::HandlePushResponse - Response message: %ls", *InResponse->ToString())
131 Вызывает HandleSyncResponse( InResponse, LOCTEXT("Success_PushAssets", "Succesfully pushed to\n\nHostname: {0}\nProject: {1}\nDirectory: {2}\nInstance Type: {3}\n\n{4}"), LOCTEXT("Error_PushAssets", "Error pushing to\n\nHostname: {0}\nProject: {1}\nDirectory: {2}\nInstance Type: {3}\n\n{4}") )
```

<a id="sym-906245"></a>

## UStormSyncNotificationSubsystem::HandlePullResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 138 · function

```
void UStormSyncNotificationSubsystem::HandlePullResponse(const TSharedPtr<FStormSyncTransportPullResponse> & InResponse)
```

AST с фрагментами · строки 138–148

```
140 Вызывает check(InResponse.IsValid())
141 Вызывает UE_LOGF(LogStormSyncEditor, Display, "UStormSyncNotificationSubsystem::HandlePullResponse - Response message: %ls", *InResponse->ToString())
143 Вызывает HandleSyncResponse( InResponse, LOCTEXT("Success_PullAssets", "Succesfully pulled from\n\nHostname: {0}\nProject: {1}\nDirectory: {2}\nInstance Type: {3}\n\n{4}"), LOCTEXT("Error_PullAssets", "Error pulling from\n\nHostname: {0}\nProject: {1}\nDirectory: {2}\nInstance Type: {3}\n\n{4}") )
```

<a id="sym-906246"></a>

## UStormSyncNotificationSubsystem::HandleSyncResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 150 · function

```
void UStormSyncNotificationSubsystem::HandleSyncResponse(const TSharedPtr<FStormSyncTransportSyncResponse> & InResponse,const FText & InSuccessTextFormat,const FText & InErrorTextFormat)
```

AST с фрагментами · строки 150–191

```
152 Вызывает check(InResponse.IsValid())
153 Вызывает UE_LOGF(LogStormSyncEditor, Display, "UStormSyncNotificationSubsystem::HandleSyncResponse - Response message: %ls", *InResponse->ToString())
155 Объявляет — FText NotifyMessage;
156 Объявляет — EMessageSeverity::Type Severity = EMessageSeverity::Info;
157 Если (InResponse->Status == EStormSyncResponseResult::Success)
159   Записывает в Severity значение EMessageSeverity::Info
160   Записывает в NotifyMessage значение FText::Format( InSuccessTextFormat, FText::FromString(InResponse->ConnectionInfo.HostName), FText::FromString(InResponse->ConnectionInfo.ProjectName), FText::FromString(InResponse->ConnectionInfo.ProjectDir), UEnum::GetDisplayValueAsText(InResponse->ConnectionInfo.InstanceType), InResponse->StatusText )
169   Вызывает Info(InResponse->StatusText)
171 Иначе
171   Если (InResponse->Status == EStormSyncResponseResult::Error)
173     Записывает в Severity значение EMessageSeverity::Error
174     Записывает в NotifyMessage значение FText::Format( InErrorTextFormat, FText::FromString(InResponse->ConnectionInfo.HostName), FText::FromString(InResponse->ConnectionInfo.ProjectName), FText::FromString(InResponse->ConnectionInfo.ProjectDir), UEnum::GetDisplayValueAsText(InResponse->ConnectionInfo.InstanceType), InResponse->StatusText )
183     Вызывает Error(InResponse->StatusText)
185   Иначе
187     Вызывает checkf(false, TEXT("Got a response with an invalid status"))
190 Вызывает Notify(Severity, NotifyMessage)
```

<a id="sym-906247"></a>

## UStormSyncNotificationSubsystem::OnPreStartSendingBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 193 · function

```
void UStormSyncNotificationSubsystem::OnPreStartSendingBuffer(const FString & InRemoteAddress,const FString & InRemoteHostname,const int32 InFileCount)
```

AST · строки 193–197

```
195 Вызывает UE_LOGF(LogStormSyncEditor, Display, "UStormSyncNotificationSubsystem OnPreStartSendingBuffer InFileCount: %d", InFileCount)
196 Вызывает AddProgressBarNotification(InRemoteAddress, InRemoteHostname)
```

<a id="sym-906248"></a>

## UStormSyncNotificationSubsystem::OnStartSendingBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 199 · function

```
void UStormSyncNotificationSubsystem::OnStartSendingBuffer(const FString & InRemoteAddress,const int32 InBufferSize)
```

AST · строки 199–203

```
201 Вызывает UE_LOGF(LogStormSyncEditor, Display, "UStormSyncNotificationSubsystem OnStartSendingBuffer InBufferSize: %d InRemoteAddress: %ls", InBufferSize, *InRemoteAddress)
202 Вызывает UpdateProgressBarNotificationOnStart(InRemoteAddress, InBufferSize)
```

<a id="sym-906249"></a>

## UStormSyncNotificationSubsystem::OnReceivingBytes

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 205 · function

```
void UStormSyncNotificationSubsystem::OnReceivingBytes(const FString & InRemoteAddress,const int32 InBytesCount)
```

AST · строки 205–209

```
207 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "UStormSyncNotificationSubsystem OnReceivingBytes InBytesCount: %d InRemoteAddress: %ls", InBytesCount, *InRemoteAddress)
208 Вызывает UpdateProgressBarNotificationOnIncomingBytes(InRemoteAddress, InBytesCount)
```

<a id="sym-906250"></a>

## UStormSyncNotificationSubsystem::AddProgressBarNotification

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 211 · function

```
void UStormSyncNotificationSubsystem::AddProgressBarNotification(const FString & InRemoteAddress,const FString & InRemoteHostName)
```

AST · строки 211–240

```
213 Если (Notifications.Contains(InRemoteAddress))
215   Вызывает UE_LOGF(LogStormSyncEditor, Warning, "Trying to add a notification currently active")
216   Завершает вызов без значения
219 Объявляет — FStormSyncNotificationTask ProgressTask;
221 Записывает в ProgressTask.Widget значение SNew(SStormSyncProgressBarNotification) .EndpointAddress(InRemoteAddress) .HostName(InRemoteHostName) .OnDismissClicked(FSimpleDelegate::CreateUObject(this, &UStormSyncNotificationSubsystem::OnDismissButtonClicked, InRemoteAddress))
226 Вызывает ProgressTask.Widget->SetTotalBytes(0)
227 Вызывает ProgressTask.Widget->SetCurrentBytes(0)
229 Объявляет — FNotificationInfo Info(ProgressTask.Widget);
230 Записывает в Info.WidthOverride значение 380.f
231 Записывает в Info.FadeInDuration значение 0.2f
232 Записывает в Info.ExpireDuration значение 2.f
233 Записывает в Info.FadeOutDuration значение 1.f
234 Записывает в Info.bFireAndForget значение false
236 Записывает в ProgressTask.Notification значение FSlateNotificationManager::Get().AddNotification(Info)
237 Вызывает ProgressTask.Notification->SetCompletionState(SNotificationItem::CS_Pending)
239 Вызывает Notifications.Add(InRemoteAddress, ProgressTask)
```

<a id="sym-906251"></a>

## UStormSyncNotificationSubsystem::UpdateProgressBarNotificationOnStart

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 242 · function

```
void UStormSyncNotificationSubsystem::UpdateProgressBarNotificationOnStart(const FString & InRemoteAddress,const int32 InBufferSize)
```

AST · строки 242–257

```
244 Если (!Notifications.Contains(InRemoteAddress))
246   Вызывает UE_LOGF(LogStormSyncEditor, Warning, "Trying to update notification for %ls, but it's not active", *InRemoteAddress)
247   Завершает вызов без значения
250 Объявляет — const FStormSyncNotificationTask NotificationTask = Notifications.FindChecked(InRemoteAddress);
252 Если (NotificationTask.Widget.IsValid())
254   Вызывает NotificationTask.Widget->SetCurrentBytes(0)
255   Вызывает NotificationTask.Widget->SetTotalBytes(InBufferSize)
```

<a id="sym-906252"></a>

## UStormSyncNotificationSubsystem::UpdateProgressBarNotificationOnIncomingBytes

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 259 · function

```
void UStormSyncNotificationSubsystem::UpdateProgressBarNotificationOnIncomingBytes(const FString & InRemoteAddress,const int32 InReceivedBytes)
```

AST · строки 259–282

```
261 Если (!Notifications.Contains(InRemoteAddress))
263   Вызывает UE_LOGF(LogStormSyncEditor, Warning, "Trying to update notification for %ls, but it's not active", *InRemoteAddress)
264   Завершает вызов без значения
267 Объявляет — const FStormSyncNotificationTask NotificationTask = Notifications.FindChecked(InRemoteAddress);
269 Если (NotificationTask.Widget.IsValid())
271   Вызывает NotificationTask.Widget->SetCurrentBytes(InReceivedBytes)
273   Объявляет — const float Percent = NotificationTask.Widget->GetPercent();
275   Если (Percent >= 1.f && NotificationTask.Notification)
277     Вызывает UE_LOGF(LogStormSyncEditor, Display, "Received 100%% bytes, expire and fadeout notif %f", Percent)
278     Вызывает NotificationTask.Notification->ExpireAndFadeout()
279     Вызывает Notifications.Remove(InRemoteAddress)
```

<a id="sym-906253"></a>

## UStormSyncNotificationSubsystem::OnDismissButtonClicked

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Subsystems/StormSyncNotificationSubsystem.cpp, строка 284 · function

```
void UStormSyncNotificationSubsystem::OnDismissButtonClicked(const FString InRemoteAddress)
```

AST · строки 284–304

```
286 Если (!Notifications.Contains(InRemoteAddress))
288   Вызывает UE_LOGF(LogStormSyncEditor, Warning, "Trying to dismiss notification for %ls, but it's not active", *InRemoteAddress)
289   Завершает вызов без значения
292 Объявляет — const FStormSyncNotificationTask NotificationTask = Notifications.FindChecked(InRemoteAddress);
294 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "OnDismissButtonClicked")
295 Если (NotificationTask.Notification)
298   Вызывает NotificationTask.Notification->SetExpireDuration(0.0f)
299   Вызывает NotificationTask.Notification->SetFadeOutDuration(0.5f)
300   Вызывает NotificationTask.Notification->ExpireAndFadeout()
302   Вызывает Notifications.Remove(InRemoteAddress)
```

<a id="sym-906254"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncArchiveFactory.spec.cpp, строка 11 · function

```
END_DEFINE_SPEC(FStormSyncArchiveFactorySpec)
```

Границы Ctags · строки 11–94

```
15 Вызывает BeforeEach([this]() { // This creates with transient package outer by default Factory = NewObject<UStormSyncArchiveFactory>(); Factory->AddToRoot(); })
22 Вызывает Describe(TEXT("Sanity check"), [this]() { It(TEXT("should init member variables as expected"), [this]() { TestTrue(TEXT("SupportedClass"), Factory->SupportedClass == UStormSyncArchiveData::StaticClass()); TestEqual(TEXT("Formats"), Factory->Formats, { TEXT("spak;Storm Sync Paked Archive") }); TestEqual(TEXT("bCreateNew"), Factory->CanCreateNew(), false); TestEqual(TEXT("bText"), Factory->bText, false); TestEqual(TEXT("bEditorImport"), Factory->bEditorImport, true); TestEqual(TEXT("bEditAfterNew"), Factory->bEditAfterNew, false); }); })
35 Вызывает Describe(TEXT("FactoryCanImport"), [this]() { It(TEXT("should import only on .spak files"), [this]() { TestTrue(TEXT("Foo.spak returns true"), Factory->FactoryCanImport(TEXT("Foo.spak"))); TestTrue(TEXT(".spak returns true"), Factory->FactoryCanImport(TEXT(".spak"))); TestTrue(TEXT("Bar/Foo.spak returns true"), Factory->FactoryCanImport(TEXT("Bar/Foo.spak"))); TestFalse(TEXT("Empty filename returns false"), Factory->FactoryCanImport(TEXT(""))); TestFalse(TEXT("Foo.foo filename returns false"), Factory->FactoryCanImport(TEXT("Foo.foo"))); TestFalse(TEXT(".foo filename returns false"), Factory->FactoryCanImport(TEXT(".foo"))); TestFalse(TEXT("Bar/Foo.foo filename returns false"), Factory->FactoryCanImport(TEXT("Bar/Foo.foo"))); }); })
50 Вызывает Describe(TEXT("ImportObject"), [this]() { It(TEXT("should return nullptr on invalid input"), [this]() { AddExpectedError(TEXT("Can't find file 'invalid file' for import"), EAutomationExpectedErrorFlags::Contains, 1); bool bCanceled = false; const UObject* Result = Factory->ImportObject(nullptr, nullptr, NAME_None, RF_Public | RF_Standalone, TEXT("invalid file"), nullptr, bCanceled); TestNull(TEXT("Result is nullptr"), Result); }); })
62 Вызывает Describe(TEXT("FactoryCreateFile"), [this]() { It(TEXT("Should queue up import next tick but raise error on invalid file"), [this]() { const FString Filename = TEXT("invalid file"); AddExpectedError(TEXT("Failed to read file 'invalid file' error"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("Failed to load file 'invalid file' to array"), EAutomationExpectedErrorFlags::Contains, 1); UPackage* const Package = GetTransientPackage(); bool bCanceled = false; const UObject* Result = Factory->FactoryCreateFile(UStormSyncArchiveData::StaticClass(), Package, NAME_None, RF_Public | RF_Standalone, Filename, nullptr, GWarn, bCanceled); TestNotNull(TEXT("Result is StormSyncArchiveData object"), Result); TestTrue(TEXT("Result is StormSyncArchiveData object"), Result->IsA(UStormSyncArchiveData::StaticClass())); TestEqual(TEXT("Result.Filename"), Cast<UStormSyncArchiveData>(Result)->Filename, Filename); }); })
81 Вызывает AfterEach([this]() { if (Factory) { Factory->RemoveFromRoot(); Factory->MarkAsGarbage(); CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS); Factory = nullptr; } })
```

<a id="sym-906255"></a>

## END_DEFINE_SPEC::__anon9fb82d9e0102

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncArchiveFactory.spec.cpp, строка 16 · function

```
END_DEFINE_SPEC::__anon9fb82d9e0102()
```

Лямбда AST · строки 16–20

```
15 Захват лямбды — [this]
18 Записывает в Factory значение NewObject<UStormSyncArchiveFactory>()
19 Вызывает Factory->AddToRoot()
```

<a id="sym-906256"></a>

## END_DEFINE_SPEC::__anon9fb82d9e0202

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncArchiveFactory.spec.cpp, строка 23 · function

```
END_DEFINE_SPEC::__anon9fb82d9e0202()
```

Лямбда AST · строки 23–33

```
22 Захват лямбды — [this]
24 Вызывает It(TEXT("should init member variables as expected"), [this]() { TestTrue(TEXT("SupportedClass"), Factory->SupportedClass == UStormSyncArchiveData::StaticClass()); TestEqual(TEXT("Formats"), Factory->Formats, { TEXT("spak;Storm Sync Paked Archive") }); TestEqual(TEXT("bCreateNew"), Factory->CanCreateNew(), false); TestEqual(TEXT("bText"), Factory->bText, false); TestEqual(TEXT("bEditorImport"), Factory->bEditorImport, true); TestEqual(TEXT("bEditAfterNew"), Factory->bEditAfterNew, false); })
```

<a id="sym-906257"></a>

## END_DEFINE_SPEC::__anon9fb82d9e0202::__anon9fb82d9e0302

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncArchiveFactory.spec.cpp, строка 25 · function

```
END_DEFINE_SPEC::__anon9fb82d9e0202::__anon9fb82d9e0302()
```

Лямбда AST · строки 25–32

```
24 Захват лямбды — [this]
26 Вызывает TestTrue(TEXT("SupportedClass"), Factory->SupportedClass == UStormSyncArchiveData::StaticClass())
27 Вызывает TestEqual(TEXT("Formats"), Factory->Formats, { TEXT("spak;Storm Sync Paked Archive") })
28 Вызывает TestEqual(TEXT("bCreateNew"), Factory->CanCreateNew(), false)
29 Вызывает TestEqual(TEXT("bText"), Factory->bText, false)
30 Вызывает TestEqual(TEXT("bEditorImport"), Factory->bEditorImport, true)
31 Вызывает TestEqual(TEXT("bEditAfterNew"), Factory->bEditAfterNew, false)
```

<a id="sym-906258"></a>

## END_DEFINE_SPEC::__anon9fb82d9e0402

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncArchiveFactory.spec.cpp, строка 36 · function

```
END_DEFINE_SPEC::__anon9fb82d9e0402()
```

Лямбда AST · строки 36–48

```
35 Захват лямбды — [this]
37 Вызывает It(TEXT("should import only on .spak files"), [this]() { TestTrue(TEXT("Foo.spak returns true"), Factory->FactoryCanImport(TEXT("Foo.spak"))); TestTrue(TEXT(".spak returns true"), Factory->FactoryCanImport(TEXT(".spak"))); TestTrue(TEXT("Bar/Foo.spak returns true"), Factory->FactoryCanImport(TEXT("Bar/Foo.spak"))); TestFalse(TEXT("Empty filename returns false"), Factory->FactoryCanImport(TEXT(""))); TestFalse(TEXT("Foo.foo filename returns false"), Factory->FactoryCanImport(TEXT("Foo.foo"))); TestFalse(TEXT(".foo filename returns false"), Factory->FactoryCanImport(TEXT(".foo"))); TestFalse(TEXT("Bar/Foo.foo filename returns false"), Factory->FactoryCanImport(TEXT("Bar/Foo.foo"))); })
```

<a id="sym-906259"></a>

## END_DEFINE_SPEC::__anon9fb82d9e0402::__anon9fb82d9e0502

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncArchiveFactory.spec.cpp, строка 38 · function

```
END_DEFINE_SPEC::__anon9fb82d9e0402::__anon9fb82d9e0502()
```

Лямбда AST · строки 38–47

```
37 Захват лямбды — [this]
39 Вызывает TestTrue(TEXT("Foo.spak returns true"), Factory->FactoryCanImport(TEXT("Foo.spak")))
40 Вызывает TestTrue(TEXT(".spak returns true"), Factory->FactoryCanImport(TEXT(".spak")))
41 Вызывает TestTrue(TEXT("Bar/Foo.spak returns true"), Factory->FactoryCanImport(TEXT("Bar/Foo.spak")))
43 Вызывает TestFalse(TEXT("Empty filename returns false"), Factory->FactoryCanImport(TEXT("")))
44 Вызывает TestFalse(TEXT("Foo.foo filename returns false"), Factory->FactoryCanImport(TEXT("Foo.foo")))
45 Вызывает TestFalse(TEXT(".foo filename returns false"), Factory->FactoryCanImport(TEXT(".foo")))
46 Вызывает TestFalse(TEXT("Bar/Foo.foo filename returns false"), Factory->FactoryCanImport(TEXT("Bar/Foo.foo")))
```

<a id="sym-906260"></a>

## END_DEFINE_SPEC::__anon9fb82d9e0602

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncArchiveFactory.spec.cpp, строка 51 · function

```
END_DEFINE_SPEC::__anon9fb82d9e0602()
```

Лямбда AST · строки 51–60

```
50 Захват лямбды — [this]
52 Вызывает It(TEXT("should return nullptr on invalid input"), [this]() { AddExpectedError(TEXT("Can't find file 'invalid file' for import"), EAutomationExpectedErrorFlags::Contains, 1); bool bCanceled = false; const UObject* Result = Factory->ImportObject(nullptr, nullptr, NAME_None, RF_Public | RF_Standalone, TEXT("invalid file"), nullptr, bCanceled); TestNull(TEXT("Result is nullptr"), Result); })
```

<a id="sym-906261"></a>

## END_DEFINE_SPEC::__anon9fb82d9e0602::__anon9fb82d9e0702

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncArchiveFactory.spec.cpp, строка 53 · function

```
END_DEFINE_SPEC::__anon9fb82d9e0602::__anon9fb82d9e0702()
```

Лямбда AST · строки 53–59

```
52 Захват лямбды — [this]
54 Вызывает AddExpectedError(TEXT("Can't find file 'invalid file' for import"), EAutomationExpectedErrorFlags::Contains, 1)
56 Объявляет — bool bCanceled = false;
57 Объявляет — const UObject* Result = Factory->ImportObject(nullptr, nullptr, NAME_None, RF_Public | RF_Standalone, TEXT("invalid file"), nullptr, bCanceled);
58 Вызывает TestNull(TEXT("Result is nullptr"), Result)
```

<a id="sym-906262"></a>

## END_DEFINE_SPEC::__anon9fb82d9e0802

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncArchiveFactory.spec.cpp, строка 63 · function

```
END_DEFINE_SPEC::__anon9fb82d9e0802()
```

Лямбда AST · строки 63–79

```
62 Захват лямбды — [this]
64 Вызывает It(TEXT("Should queue up import next tick but raise error on invalid file"), [this]() { const FString Filename = TEXT("invalid file"); AddExpectedError(TEXT("Failed to read file 'invalid file' error"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("Failed to load file 'invalid file' to array"), EAutomationExpectedErrorFlags::Contains, 1); UPackage* const Package = GetTransientPackage(); bool bCanceled = false; const UObject* Result = Factory->FactoryCreateFile(UStormSyncArchiveData::StaticClass(), Package, NAME_None, RF_Public | RF_Standalone, Filename, nullptr, GWarn, bCanceled); TestNotNull(TEXT("Result is StormSyncArchiveData object"), Result); TestTrue(TEXT("Result is StormSyncArchiveData object"), Result->IsA(UStormSyncArchiveData::StaticClass())); TestEqual(TEXT("Result.Filename"), Cast<UStormSyncArchiveData>(Result)->Filename, Filename); })
```

<a id="sym-906263"></a>

## END_DEFINE_SPEC::__anon9fb82d9e0802::__anon9fb82d9e0902

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncArchiveFactory.spec.cpp, строка 65 · function

```
END_DEFINE_SPEC::__anon9fb82d9e0802::__anon9fb82d9e0902()
```

Лямбда AST · строки 65–78

```
64 Захват лямбды — [this]
66 Объявляет — const FString Filename = TEXT("invalid file");
68 Вызывает AddExpectedError(TEXT("Failed to read file 'invalid file' error"), EAutomationExpectedErrorFlags::Contains, 1)
69 Вызывает AddExpectedError(TEXT("Failed to load file 'invalid file' to array"), EAutomationExpectedErrorFlags::Contains, 1)
71 Объявляет — UPackage* const Package = GetTransientPackage();
73 Объявляет — bool bCanceled = false;
74 Объявляет — const UObject* Result = Factory->FactoryCreateFile(UStormSyncArchiveData::StaticClass(), Package, NAME_None, RF_Public | RF_Standalone, Filename, nullptr, GWarn, bCanceled);
75 Вызывает TestNotNull(TEXT("Result is StormSyncArchiveData object"), Result)
76 Вызывает TestTrue(TEXT("Result is StormSyncArchiveData object"), Result->IsA(UStormSyncArchiveData::StaticClass()))
77 Вызывает TestEqual(TEXT("Result.Filename"), Cast<UStormSyncArchiveData>(Result)->Filename, Filename)
```

<a id="sym-906264"></a>

## END_DEFINE_SPEC::__anon9fb82d9e0a02

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncArchiveFactory.spec.cpp, строка 82 · function

```
END_DEFINE_SPEC::__anon9fb82d9e0a02()
```

Лямбда AST · строки 82–92

```
81 Захват лямбды — [this]
83 Если (Factory)
85   Вызывает Factory->RemoveFromRoot()
87   Вызывает Factory->MarkAsGarbage()
88   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
90   Записывает в Factory значение nullptr
```

<a id="sym-906265"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncExportWizard.spec.cpp, строка 11 · function

```
FStormSyncExportWizardSpec,"StormSync.StormSyncEditor.SStormSyncExportWizard",EAutomationTestFlags::ProductFilter|EAutomationTestFlags_ApplicationContextMask END_DEFINE_SPEC(FStormSyncExportWizardSpec)
```

Границы Ctags · строки 11–33

```
15 Вызывает Describe(TEXT("GetDefaultNameFromSelectedPackages"), [this]() { It(TEXT("should return appropriate default generated name"), [this]() { const FDateTime Now = FDateTime::Now(); const UStormSyncCoreSettings* Settings = GetDefault<UStormSyncCoreSettings>(); check(Settings); TArray<FName> PackageNames = { TEXT("/Game/AvalancheExamples/A_LiveNews1") }; FString Result = SStormSyncExportWizard::GetDefaultNameFromSelectedPackages(PackageNames); TestEqual(TEXT("One package result"), Result, FString::Printf(TEXT("A_LiveNews1_%s"), *Now.ToString(*Settings->ExportDefaultNameFormatString))); PackageNames.Add(TEXT("/Game/AvalancheExamples/A_LiveNews2")); Result = SStormSyncExportWizard::GetDefaultNameFromSelectedPackages(PackageNames); TestEqual(TEXT("Multi package result"), Result, FString::Printf(TEXT("%s_%s"), FApp::GetProjectName(), *Now.ToString(*Settings->ExportDefaultNameFormatString))); }); })
```

<a id="sym-906266"></a>

## END_DEFINE_SPEC::__anon74619af70102

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncExportWizard.spec.cpp, строка 16 · function

```
END_DEFINE_SPEC::__anon74619af70102()
```

Лямбда AST · строки 16–32

```
15 Захват лямбды — [this]
17 Вызывает It(TEXT("should return appropriate default generated name"), [this]() { const FDateTime Now = FDateTime::Now(); const UStormSyncCoreSettings* Settings = GetDefault<UStormSyncCoreSettings>(); check(Settings); TArray<FName> PackageNames = { TEXT("/Game/AvalancheExamples/A_LiveNews1") }; FString Result = SStormSyncExportWizard::GetDefaultNameFromSelectedPackages(PackageNames); TestEqual(TEXT("One package result"), Result, FString::Printf(TEXT("A_LiveNews1_%s"), *Now.ToString(*Settings->ExportDefaultNameFormatString))); PackageNames.Add(TEXT("/Game/AvalancheExamples/A_LiveNews2")); Result = SStormSyncExportWizard::GetDefaultNameFromSelectedPackages(PackageNames); TestEqual(TEXT("Multi package result"), Result, FString::Printf(TEXT("%s_%s"), FApp::GetProjectName(), *Now.ToString(*Settings->ExportDefaultNameFormatString))); })
```

<a id="sym-906267"></a>

## END_DEFINE_SPEC::__anon74619af70102::__anon74619af70202

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/Tests/StormSyncExportWizard.spec.cpp, строка 18 · function

```
END_DEFINE_SPEC::__anon74619af70102::__anon74619af70202()
```

Лямбда AST · строки 18–31

```
17 Захват лямбды — [this]
19 Объявляет — const FDateTime Now = FDateTime::Now();
21 Объявляет — const UStormSyncCoreSettings* Settings = GetDefault<UStormSyncCoreSettings>();
22 Вызывает check(Settings)
24 Объявляет — TArray<FName> PackageNames = { TEXT("/Game/AvalancheExamples/A_LiveNews1") };
25 Объявляет — FString Result = SStormSyncExportWizard::GetDefaultNameFromSelectedPackages(PackageNames);
26 Вызывает TestEqual(TEXT("One package result"), Result, FString::Printf(TEXT("A_LiveNews1_%s"), *Now.ToString(*Settings->ExportDefaultNameFormatString)))
28 Вызывает PackageNames.Add(TEXT("/Game/AvalancheExamples/A_LiveNews2"))
29 Записывает в Result значение SStormSyncExportWizard::GetDefaultNameFromSelectedPackages(PackageNames)
30 Вызывает TestEqual(TEXT("Multi package result"), Result, FString::Printf(TEXT("%s_%s"), FApp::GetProjectName(), *Now.ToString(*Settings->ExportDefaultNameFormatString)))
```

<a id="sym-906268"></a>

## IStormSyncImportWizard::ShouldImport

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/IStormSyncImportWizard.h, строка 9 · prototype

```
bool IStormSyncImportWizard::ShouldImport() const
```

Явное объявление · строки 9–9

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906269"></a>

## FStormSyncEditorModule::Get

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 27 · function

```
FStormSyncEditorModule & FStormSyncEditorModule::Get()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static const FName ModuleName = "StormSyncEditor";
30 Возвращает FModuleManager::LoadModuleChecked<FStormSyncEditorModule>(ModuleName)
```

<a id="sym-906270"></a>

## FStormSyncEditorModule::StartupModule

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 34 · prototype

```
void FStormSyncEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0907.md#sym-906212)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-906271"></a>

## FStormSyncEditorModule::ShutdownModule

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 35 · prototype

```
void FStormSyncEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0907.md#sym-906213)

<a id="sym-906272"></a>

## FStormSyncEditorModule::CreateWizard

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 39 · prototype

```
TSharedRef<IStormSyncImportWizard> FStormSyncEditorModule::CreateWizard(const TArray<FStormSyncImportFileInfo> & InFilesToImport,const TArray<FStormSyncImportFileInfo> & InBufferFiles)
```

[Разбор связанной реализации](symbols-0907.md#sym-906214)

Комментарий исходника

```
Opens the dialog in a modal new window
```

<a id="sym-906273"></a>

## FStormSyncEditorModule::BuildPushAssetsMenuSection

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 50 · prototype

```
void FStormSyncEditorModule::BuildPushAssetsMenuSection(FMenuBuilder & InMenuBuilder,TArray<FName> InPackageNames,const bool bInIsPushing) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906215)

Комментарий исходника

```
Submenu extension delegate to build submenu for Push and Pull actions (useful for UI extensions)

This will create a new section and forward entries building to `FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuEntries`

@param InMenuBuilder Instance of MenuBuilder provided by the top level menu extension
@param InPackageNames List of package names built from the selected assets (FAssetData) menu extensions provides
@param bInIsPushing Whether the delegate should build the submenu for Push (true) or Pull (false) action
```

<a id="sym-906274"></a>

## FStormSyncEditorModule::BuildCompareWithMenuSection

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 58 · prototype

```
void FStormSyncEditorModule::BuildCompareWithMenuSection(FMenuBuilder & InMenuBuilder,TArray<FName> InPackageNames) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906216)

Комментарий исходника

```
Submenu extension delegate to build submenu for compare actions (useful for UI extensions)

@param InMenuBuilder Instance of MenuBuilder provided by the top level menu extension
@param InPackageNames List of package names built from the selected assets (FAssetData) menu extensions provides
```

<a id="sym-906275"></a>

## FStormSyncEditorModule::GetDirtyAssets

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 70 · prototype

```
TArray<FAssetData> FStormSyncEditorModule::GetDirtyAssets(const TArray<FName> & InPackageNames,FText & OutDisabledReason) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906217)

Комментарий исходника

```
Exposed helper from `FStormSyncAssetFolderContextMenu` utilities to check if a set of PackageNames contains any unsaved (dirty) assets
(useful for UI extensions).

@param InPackageNames List of package names to check for dirty state
@param OutDisabledReason FText with disabled reason and list of dirty package names displayed as a bullet list,
separated by new lines.

@return List of FAssetData with assets in dirty states, empty list otherwise
```

<a id="sym-906276"></a>

## FStormSyncEditorModule::GetRegisteredConnections

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 73 · prototype

```
TMap<FMessageAddress,FStormSyncConnectedDevice> FStormSyncEditorModule::GetRegisteredConnections()
```

[Разбор связанной реализации](symbols-0907.md#sym-906218)

Комментарий исходника

```
Returns a copy of the map of active connections
```

<a id="sym-906277"></a>

## FStormSyncEditorModule::RegisterDetailsCustomizations

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 89 · prototype

```
void FStormSyncEditorModule::RegisterDetailsCustomizations() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906219)

Комментарий исходника

```
Register Storm Sync Details Customizations
```

<a id="sym-906278"></a>

## FStormSyncEditorModule::UnregisterDetailsCustomizations

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 92 · prototype

```
void FStormSyncEditorModule::UnregisterDetailsCustomizations() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906220)

Комментарий исходника

```
Unregister Storm Sync Details Customizations
```

<a id="sym-906279"></a>

## FStormSyncEditorModule::RegisterConsoleCommands

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 95 · prototype

```
void FStormSyncEditorModule::RegisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0907.md#sym-906221)

Комментарий исходника

```
Called from StartupModule and sets up console commands for the plugin via IConsoleManager
```

<a id="sym-906280"></a>

## FStormSyncEditorModule::ExecuteDumpConnections

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 98 · prototype

```
void FStormSyncEditorModule::ExecuteDumpConnections(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0907.md#sym-906222)

Комментарий исходника

```
Simple debug helper to log to output console the list of active connections
```

<a id="sym-906281"></a>

## FStormSyncEditorModule::UnregisterConsoleCommands

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 101 · prototype

```
void FStormSyncEditorModule::UnregisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0907.md#sym-906223)

Комментарий исходника

```
Called from ShutdownModule and clears out previously registered console commands
```

<a id="sym-906282"></a>

## FStormSyncEditorModule::ExecuteRequestStatusCommand

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 104 · prototype

```
void FStormSyncEditorModule::ExecuteRequestStatusCommand(const TArray<FString> & Args) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906224)

Комментарий исходника

```
Command handler for request status command
```

<a id="sym-906283"></a>

## FStormSyncEditorModule::OnServiceDiscoveryConnection

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 111 · prototype

```
void FStormSyncEditorModule::OnServiceDiscoveryConnection(const FString & MessageAddressUID,const FStormSyncConnectedDevice & ConnectedDevice)
```

[Разбор связанной реализации](symbols-0907.md#sym-906226)

Комментарий исходника

```
Event handler triggered when a new connection on storm sync network is detected.

The incoming message address ID will be parsed and added to internal RegisteredConnections map if it doesn't exist yet.
```

<a id="sym-906284"></a>

## FStormSyncEditorModule::OnServiceDiscoveryStateChange

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 119 · prototype

```
void FStormSyncEditorModule::OnServiceDiscoveryStateChange(const FString & MessageAddressUID,EStormSyncConnectedDeviceState State)
```

[Разбор связанной реализации](symbols-0907.md#sym-906227)

Комментарий исходника

```
Event handler when a storm sync connected device changes state (active / inactive).

This will update the connection bIsValid value in our internal map, which is used to generate context menu entries
enabled / disabled state.
```

<a id="sym-906285"></a>

## FStormSyncEditorModule::OnServiceDiscoveryServerStatusChange

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 127 · prototype

```
void FStormSyncEditorModule::OnServiceDiscoveryServerStatusChange(const FString & MessageAddressUID,bool bIsServerRunning)
```

[Разбор связанной реализации](symbols-0907.md#sym-906228)

Комментарий исходника

```
Event handler when remote server status for storm sync connected device has changed (running and listening or stopped).

This will update the connection bIsServerRunning value in our internal map, which is used to generate context menu entries
enabled / disabled state.
```

<a id="sym-906286"></a>

## FStormSyncEditorModule::OnServiceDiscoveryDisconnection

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 135 · prototype

```
void FStormSyncEditorModule::OnServiceDiscoveryDisconnection(const FString & MessageAddressUID)
```

[Разбор связанной реализации](symbols-0907.md#sym-906229)

Комментарий исходника

```
Event handler triggered when a connection on storm sync network has been inactive for a certain amount of time (configured via
MessageBusTimeBeforeRemovingInactiveSource in StormSyncTransportSettings).

At this point, the connection is considered lost and cleaned up from our internal RegisteredConnections map.
```

<a id="sym-906287"></a>

## FStormSyncEditorModule::GetEntryTooltipForRemote

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/StormSyncEditor.h, строка 137 · prototype

```
FText FStormSyncEditorModule::GetEntryTooltipForRemote(const FMessageAddress & InRemoteAddress,const FStormSyncConnectedDevice & InConnection)
```

[Разбор связанной реализации](symbols-0907.md#sym-906230)

<a id="sym-906288"></a>

## FStormSyncNotificationTask::FStormSyncNotificationTask

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 25 · prototype

```
FStormSyncNotificationTask::FStormSyncNotificationTask()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906289"></a>

## UStormSyncNotificationSubsystem::Get

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 39 · prototype

```
UStormSyncNotificationSubsystem & UStormSyncNotificationSubsystem::Get()
```

[Разбор связанной реализации](symbols-0907.md#sym-906235)

Комментарий исходника

```
Static convenience method to return storm sync notification subsystem
```

<a id="sym-906290"></a>

## UStormSyncNotificationSubsystem::AddSimpleNotification

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 41 · prototype

```
TSharedPtr<SNotificationItem> UStormSyncNotificationSubsystem::AddSimpleNotification(const FText & InNotificationText)
```

[Разбор связанной реализации](symbols-0907.md#sym-906236)

<a id="sym-906291"></a>

## UStormSyncNotificationSubsystem::AddSimpleNotification

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 42 · prototype

```
TSharedPtr<SNotificationItem> UStormSyncNotificationSubsystem::AddSimpleNotification(const FNotificationInfo & InInfo)
```

[Разбор связанной реализации](symbols-0907.md#sym-906237)

<a id="sym-906292"></a>

## UStormSyncNotificationSubsystem::NewPage

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 44 · prototype

```
void UStormSyncNotificationSubsystem::NewPage(const FText & InLabel,const bool bInAppendDateTime=true)
```

[Разбор связанной реализации](symbols-0907.md#sym-906238)

<a id="sym-906293"></a>

## UStormSyncNotificationSubsystem::Info

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 45 · prototype

```
void UStormSyncNotificationSubsystem::Info(const FText & InMessageLogText)
```

[Разбор связанной реализации](symbols-0907.md#sym-906239)

<a id="sym-906294"></a>

## UStormSyncNotificationSubsystem::Warning

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 46 · prototype

```
void UStormSyncNotificationSubsystem::Warning(const FText & InMessageLogText)
```

[Разбор связанной реализации](symbols-0907.md#sym-906240)

<a id="sym-906295"></a>

## UStormSyncNotificationSubsystem::Error

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 47 · prototype

```
void UStormSyncNotificationSubsystem::Error(const FText & InMessageLogText)
```

[Разбор связанной реализации](symbols-0907.md#sym-906241)

<a id="sym-906296"></a>

## UStormSyncNotificationSubsystem::Notify

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 48 · prototype

```
void UStormSyncNotificationSubsystem::Notify(const EMessageSeverity::Type InSeverity,const FText & InMessageLogText,const bool bInForce=true)
```

[Разбор связанной реализации](symbols-0907.md#sym-906242)

<a id="sym-906297"></a>

## UStormSyncNotificationSubsystem::HandlePushResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 50 · prototype

```
void UStormSyncNotificationSubsystem::HandlePushResponse(const TSharedPtr<FStormSyncTransportPushResponse> & InResponse)
```

[Разбор связанной реализации](symbols-0907.md#sym-906244)

<a id="sym-906298"></a>

## UStormSyncNotificationSubsystem::HandlePullResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 51 · prototype

```
void UStormSyncNotificationSubsystem::HandlePullResponse(const TSharedPtr<FStormSyncTransportPullResponse> & InResponse)
```

[Разбор связанной реализации](symbols-0907.md#sym-906245)

<a id="sym-906299"></a>

## UStormSyncNotificationSubsystem::HandleSyncResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 53 · prototype

```
void UStormSyncNotificationSubsystem::HandleSyncResponse(const TSharedPtr<FStormSyncTransportSyncResponse> & InResponse,const FText & InSuccessTextFormat,const FText & InErrorTextFormat)
```

[Разбор связанной реализации](symbols-0907.md#sym-906246)

<a id="sym-906300"></a>

## UStormSyncNotificationSubsystem::Initialize

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 57 · prototype

```
void UStormSyncNotificationSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

[Разбор связанной реализации](symbols-0907.md#sym-906233)

Комментарий исходника

```
~ Begin UEditorSubsystem interface
```

<a id="sym-906301"></a>

## UStormSyncNotificationSubsystem::Deinitialize

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 58 · prototype

```
void UStormSyncNotificationSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0907.md#sym-906234)

<a id="sym-906302"></a>

## UStormSyncNotificationSubsystem::OnPreStartSendingBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 65 · prototype

```
void UStormSyncNotificationSubsystem::OnPreStartSendingBuffer(const FString & InRemoteAddress,const FString & InRemoteHostname,int32 InFileCount)
```

[Разбор связанной реализации](symbols-0907.md#sym-906247)

Комментарий исходника

```
Callback handler for FStormSyncCoreDelegates::OnPreStartSendingBuffer delegate
```

<a id="sym-906303"></a>

## UStormSyncNotificationSubsystem::OnStartSendingBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 68 · prototype

```
void UStormSyncNotificationSubsystem::OnStartSendingBuffer(const FString & InRemoteAddress,int32 InBufferSize)
```

[Разбор связанной реализации](symbols-0907.md#sym-906248)

Комментарий исходника

```
Callback handler for FStormSyncCoreDelegates::OnStartSendingBuffer delegate
```

<a id="sym-906304"></a>

## UStormSyncNotificationSubsystem::OnReceivingBytes

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 71 · prototype

```
void UStormSyncNotificationSubsystem::OnReceivingBytes(const FString & InRemoteAddress,int32 InBytesCount)
```

[Разбор связанной реализации](symbols-0907.md#sym-906249)

Комментарий исходника

```
Callback handler for FStormSyncCoreDelegates::OnPreStartSendingBuffer delegate
```

<a id="sym-906305"></a>

## UStormSyncNotificationSubsystem::AddProgressBarNotification

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 74 · prototype

```
void UStormSyncNotificationSubsystem::AddProgressBarNotification(const FString & InRemoteAddress,const FString & InRemoteHostName)
```

[Разбор связанной реализации](symbols-0907.md#sym-906250)

Комментарий исходника

```
Called on OnPreStartSendingBuffer(), creates and display a new notification widget, displaying current status of buffer upload.
```

<a id="sym-906306"></a>

## UStormSyncNotificationSubsystem::UpdateProgressBarNotificationOnStart

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 79 · prototype

```
void UStormSyncNotificationSubsystem::UpdateProgressBarNotificationOnStart(const FString & InRemoteAddress,const int32 InBufferSize)
```

[Разбор связанной реализации](symbols-0907.md#sym-906251)

Комментарий исходника

```
Called from OnStartSendingBuffer() right before sending the stream. Used to update the total expected size based on buffer to send.
```

<a id="sym-906307"></a>

## UStormSyncNotificationSubsystem::UpdateProgressBarNotificationOnIncomingBytes

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 84 · prototype

```
void UStormSyncNotificationSubsystem::UpdateProgressBarNotificationOnIncomingBytes(const FString & InRemoteAddress,const int32 InReceivedBytes)
```

[Разбор связанной реализации](symbols-0907.md#sym-906252)

Комментарий исходника

```
Called from OnReceivingBytes() and updates notification widget with received bytes count
```

<a id="sym-906308"></a>

## UStormSyncNotificationSubsystem::OnDismissButtonClicked

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Public/Subsystems/StormSyncNotificationSubsystem.h, строка 87 · prototype

```
void UStormSyncNotificationSubsystem::OnDismissButtonClicked(const FString InRemoteAddress)
```

[Разбор связанной реализации](symbols-0907.md#sym-906253)

Комментарий исходника

```
Dismiss button click handler
```

<a id="sym-906309"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/StormSyncImport.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogStormSyncImport)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-906310"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/StormSyncImportLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStormSyncImport,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-906311"></a>

## UStormSyncImportSubsystem::Initialize

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 46 · function

```
void UStormSyncImportSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 46–57

```
48 Вызывает UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportSubsystem::Initialize (World: %ls)", *GetNameSafe(GetWorld()))
50 Ветка препроцессора — #if WITH_EDITOR
52   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
53   Объявляет — FMessageLogInitializationOptions InitOptions;
54   Записывает в InitOptions.bShowPages значение true
55   Вызывает MessageLogModule.RegisterLogListing(LogName, LOCTEXT("StormSyncLogLabel", "Storm Sync Editor"), InitOptions)
```

<a id="sym-906312"></a>

## UStormSyncImportSubsystem::Deinitialize

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 59 · function

```
void UStormSyncImportSubsystem::Deinitialize()
```

AST · строки 59–75

```
61 Вызывает UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportSubsystem::Deinitialize (World: %ls)", *GetNameSafe(GetWorld()))
63 Ветка препроцессора — #if WITH_EDITOR
64   Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
67     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::GetModuleChecked<FMessageLogModule>("MessageLog");
68     Вызывает MessageLogModule.UnregisterLogListing(LogName)
73 Вызывает FStormSyncCoreDelegates::OnRequestImportBuffer.RemoveAll(this)
74 Вызывает FStormSyncCoreDelegates::OnRequestImportFile.RemoveAll(this)
```

<a id="sym-906313"></a>

## UStormSyncImportSubsystem::Get

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 77 · function

```
UStormSyncImportSubsystem & UStormSyncImportSubsystem::Get()
```

Границы Ctags · строки 77–80

```
79 Возвращает *GEngine->GetEngineSubsystem<UStormSyncImportSubsystem>()
```

<a id="sym-906314"></a>

## UStormSyncImportSubsystem::EnqueueImportTask

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 82 · function

```
bool UStormSyncImportSubsystem::EnqueueImportTask(const TSharedPtr<IStormSyncImportSubsystemTask> & InImportTask,const UWorld * InWorld)
```

AST · строки 82–113

```
84 Если (!InWorld)
86   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::EnqueueImportTask failed because of invalid world (World: %ls)", *GetNameSafe(InWorld))
87   Возвращает false
99 Если (!PendingTasks.IsEmpty())
101   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::EnqueueImportTask failed because of existing pending tasks (World: %ls)", *GetNameSafe(InWorld))
102   Возвращает false
105 Объявляет — const bool bIsQueued = PendingTasks.Enqueue(InImportTask);
107 Если (!NextTickHandler.IsValid())
109   Записывает в NextTickHandler значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UStormSyncImportSubsystem::HandleNextTick))
112 Возвращает bIsQueued
```

<a id="sym-906315"></a>

## UStormSyncImportSubsystem::PerformFileImport

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 115 · function

```
bool UStormSyncImportSubsystem::PerformFileImport(const FString & InFilename)
```

AST · строки 115–132

```
117 Вызывает UE_LOGF(LogStormSyncImport, Display, "FStormSyncEditorUtils::PerformImport for %ls", *InFilename)
119 Объявляет — const FStormSyncArchivePtr Reader = FStormSyncArchivePtr(IFileManager::Get().CreateFileReader(*InFilename));
120 Если (!Reader)
122   Вызывает UE_LOGF(LogStormSyncImport, Error, "Failed to open file '%ls'", *InFilename)
123   Возвращает false
127 Объявляет — FStormSyncPackageDescriptor PackageDescriptor;
128 Записывает в PackageDescriptor.Name значение FPaths::GetBaseFilename(InFilename)
130 Объявляет — constexpr bool bShowWizard = true;
131 Возвращает PerformImport(PackageDescriptor, Reader, bShowWizard)
```

<a id="sym-906316"></a>

## UStormSyncImportSubsystem::PerformBufferImport

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 134 · function

```
bool UStormSyncImportSubsystem::PerformBufferImport(const FStormSyncPackageDescriptor & InPackageDescriptor,const FStormSyncArchivePtr & InArchive)
```

AST · строки 134–148

```
136 Если (!InArchive.IsValid())
138   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::PerformBufferImport failed to import from invalid archive")
139   Возвращает false
142 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
143 Вызывает check(Settings)
145 Объявляет — const bool bTcpDryRun = Settings->IsTcpDryRun();
146 Объявляет — const bool bShowWizard = Settings->ShouldShowImportWizard();
147 Возвращает PerformImport(InPackageDescriptor, InArchive, bShowWizard, bTcpDryRun)
```

<a id="sym-906317"></a>

## UStormSyncImportSubsystem::ParsePak

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 150 · function

```
bool UStormSyncImportSubsystem::ParsePak(const FStormSyncArchivePtr & InArchive,TArray<FStormSyncImportFileInfo> & OutFileInfos)
```

AST · строки 150–190

```
152 Если (!InArchive.IsValid())
154   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::ParsePak failed to import from invalid archive")
155   Возвращает false
158 Если (!InArchive->IsLoading())
160   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::ParsePak archive \"%ls\" is not loading", *InArchive->GetArchiveName())
161   Возвращает false
164 Объявляет — FStormSyncCoreExtractArgs ParseArgs;
166 Вызывает ParseArgs.OnGetArchiveForExtract.BindLambda([&OutFileInfos](const FStormSyncFileDependency& InFileDependency, const FString& InDestFilepath) -> FStormSyncArchivePtr { OutFileInfos.Add(FStormSyncImportFileInfo(InFileDependency, InDestFilepath)); return nullptr; // Returning null results in skipping the content of the file in the source archive. })
172 Объявляет — TArray<FText> Errors;
173 Если (!FStormSyncCoreUtils::ExtractPakBuffer(*InArchive.Get(), ParseArgs, Errors))
175   Ветка препроцессора — #if WITH_EDITOR
176     Если (GIsEditor)
178       Вызывает UStormSyncNotificationSubsystem::Get().AddSimpleNotification(LOCTEXT("StormSyncParsePak_Error", "Error extracting package. See log for details"))
182   Вызывает UE_LOGF(LogStormSyncImport, Warning, "FStormSyncEditorUtils::PerformImport - Error extracting package ...")
183   Перебор — for (const FText& Error : Errors)
185     Вызывает UE_LOGF(LogStormSyncImport, Warning, "\t %ls", *Error.ToString())
187   Возвращает false
189 Возвращает true
```

<a id="sym-906318"></a>

## UStormSyncImportSubsystem::ParsePak::__anonb3f0d2f80102

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 167 · function

```
FStormSyncArchivePtr UStormSyncImportSubsystem::ParsePak::__anonb3f0d2f80102(const FStormSyncFileDependency& InFileDependency, const FString& InDestFilepath)
```

Лямбда AST · строки 167–170

```
166 Захват лямбды — [&OutFileInfos]
168 Вызывает OutFileInfos.Add(FStormSyncImportFileInfo(InFileDependency, InDestFilepath))
169 Возвращает nullptr
```

<a id="sym-906319"></a>

## UStormSyncImportSubsystem::PerformImport

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 193 · function

```
bool UStormSyncImportSubsystem::PerformImport(const FStormSyncPackageDescriptor & InPackageDescriptor,const FStormSyncArchivePtr & InArchive,bool bShowWizard,bool bDryRun)
```

AST · строки 193–387

```
195 Если (!InArchive.IsValid())
197   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::PerformImport failed to import from invalid archive")
198   Возвращает false
201 Если (!InArchive->IsLoading())
203   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::PerformBufferImport archive \"%ls\" is not loading", *InArchive->GetArchiveName())
204   Возвращает false
208 Объявляет — FStormSyncPackageDescriptor PackageDescriptor = InPackageDescriptor;
211 Объявляет — TArray<FStormSyncImportFileInfo> AllFileInfos;
214 Объявляет — int64 StartPosition = InArchive->Tell();
216 Если (StartPosition < 0)
218   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::PerformBufferImport archive \"%ls\" is not seekable", *InArchive->GetArchiveName())
219   Возвращает false
223 Если (!ParsePak(InArchive, AllFileInfos))
225   Возвращает false
228 Если (bDryRun)
230   Вызывает UE_LOGF(LogStormSyncImport, Display, "\tOnPakExtract - File Count: %d", AllFileInfos.Num())
231   Перебор — for (const FStormSyncImportFileInfo& FileInfo : AllFileInfos)
233     Вызывает UE_LOGF(LogStormSyncImport, Display, "\tOnFileExtract")
234     Вызывает UE_LOGF(LogStormSyncImport, Display, "\t\tPackageName: %ls", *FileInfo.FileDependency.PackageName.ToString())
235     Вызывает UE_LOGF(LogStormSyncImport, Display, "\t\tDestFilepath: %ls", *FileInfo.DestFilepath)
236     Вызывает UE_LOGF(LogStormSyncImport, Display, "\t\tFileSize: %lld", FileInfo.FileDependency.FileSize)
238   Возвращает true
242 Объявляет — TArray<FStormSyncImportFileInfo> FilesToImport;
245 Объявляет — FScopedSlowTask SlowTaskHash(AllFileInfos.Num(), LOCTEXT("FiguringOutFileStates", "Figuring out file states..."));
246 Вызывает SlowTaskHash.MakeDialog()
248 Перебор — for (const FStormSyncImportFileInfo& FileInfo : AllFileInfos)
250   Вызывает SlowTaskHash.EnterProgressFrame()
251   Объявляет — FStormSyncImportFileInfo FileInfoToImport = FileInfo;
252   Если (UStormSyncImportSubsystem::Get().ShouldFileBeImported(FileInfoToImport))
254     Записывает в FileInfoToImport.bNewAsset значение !FPaths::FileExists(FileInfo.DestFilepath)
255     Вызывает FilesToImport.Add(MoveTemp(FileInfoToImport))
261 Объявляет — TArray<const FStormSyncImportFileInfo*> ExistingFilesToImport;
262 Объявляет — TArray<const FStormSyncImportFileInfo*> NewFilesToImport;
263 Объявляет — TMap<FString, const FStormSyncImportFileInfo*> FilesToImportMap;
265 Вызывает ExistingFilesToImport.Reserve(FilesToImport.Num())
266 Вызывает NewFilesToImport.Reserve(FilesToImport.Num())
267 Вызывает FilesToImportMap.Reserve(FilesToImport.Num())
269 Перебор — for (const FStormSyncImportFileInfo& FileInfo : FilesToImport)
271   Если (FileInfo.bNewAsset)
273     Вызывает NewFilesToImport.Add(&FileInfo)
275   Иначе
277     Вызывает ExistingFilesToImport.Add(&FileInfo)
279   Вызывает FilesToImportMap.Add(FileInfo.DestFilepath, &FileInfo)
282 Ветка препроцессора — #if WITH_EDITOR
283   Если (bShowWizard)
286     Объявляет — const TSharedRef<IStormSyncImportWizard> Wizard = FStormSyncEditorModule::Get().CreateWizard(FilesToImport, AllFileInfos);
289     Если (!Wizard->ShouldImport())
291       Вызывает UStormSyncImportSubsystem::Get().HandlePakPostExtract(PackageDescriptor, 0)
292       Возвращает true
297 Объявляет — TArray<FText> ExtractErrors;
298 Объявляет — bool bExtractSuccess;
302 Объявляет — FScopedSlowTask SlowTaskExtract(FilesToImport.Num() + ExistingFilesToImport.Num() + NewFilesToImport.Num() , LOCTEXT("ImportingFilesToProject", "Importing files to project..."));
304 Вызывает SlowTaskExtract.MakeDialog()
307 Вызывает SlowTaskExtract.EnterProgressFrame(ExistingFilesToImport.Num())
308 Вызывает UStormSyncImportSubsystem::Get().HandleExistingAssetsPreExtract(ExistingFilesToImport, bShowWizard)
311 Объявляет — FStormSyncCoreExtractArgs ExtractArgs;
313 Вызывает ExtractArgs.OnPakPreExtract.BindLambda([&PackageDescriptor](const int32 FileCount) { UE_LOGF(LogStormSyncImport, Display, "\tOnPakPreExtract - File Count: %d", FileCount); UStormSyncImportSubsystem::Get().HandlePakPreExtract(PackageDescriptor, FileCount); })
319 Вызывает ExtractArgs.OnPakPostExtract.BindLambda([&PackageDescriptor, &FilesToImport](const int32 FileCount) { // Extract completion UStormSyncImportSubsystem::Get().HandlePakPostExtract(PackageDescriptor, FilesToImport.Num()); })
325 Вызывает ExtractArgs.OnGetArchiveForExtract.BindLambda([&SlowTaskExtract, &FilesToImportMap](const FStormSyncFileDependency& InFileDependency, const FString& InDestFilepath) -> FStormSyncArchivePtr { if (const FStormSyncImportFileInfo** FoundFileInfo = FilesToImportMap.Find(InDestFilepath)) { SlowTaskExtract.EnterProgressFrame(); if (UStormSyncImportSubsystem::Get().HandlePakAssetPreExtract(**FoundFileInfo)) { FStormSyncArchivePtr FileWriter(IFileManager::Get().CreateFileWriter(*InDestFilepath)); if (FileWriter) { UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportSubsystem::WriteFile - Creating file `%ls`", *InDestFilepath); } else { // failed report UStormSyncImportSubsystem::Get().HandlePakAssetPostExtract(**FoundFileInfo, /*bFileWritten*/ false); } return FileWriter; } } else { UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::PerformImport - FileInfo `%ls` not found in import map.", *InDestFilepath); } // If the files is not different, we don't need to import it nor load it. It will be skipped in the serializer. (not an error) return nullptr; })
355 Вызывает ExtractArgs.OnArchiveExtracted.BindLambda([&FilesToImportMap](const FStormSyncFileDependency& InFileDependency, const FString& InDestFilepath, const FStormSyncArchivePtr& InArchive) { // Check that we wrote the expected amount of data. const bool bFileWritten = InArchive && InArchive->Tell() == InFileDependency.FileSize; if (const FStormSyncImportFileInfo** FoundFileInfo = FilesToImportMap.Find(InDestFilepath)) { UStormSyncImportSubsystem::Get().HandlePakAssetPostExtract(**FoundFileInfo, bFileWritten); } else { UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::PerformImport - FileInfo `%ls` not found in import map.", *InDestFilepath); } })
369 Вызывает InArchive->Seek(StartPosition)
370 Записывает в bExtractSuccess значение FStormSyncCoreUtils::ExtractPakBuffer(*InArchive.Get(), ExtractArgs, ExtractErrors)
373 Вызывает SlowTaskExtract.EnterProgressFrame(NewFilesToImport.Num())
374 Вызывает UStormSyncImportSubsystem::Get().HandleNewAssetsPostExtract(NewFilesToImport, bShowWizard)
377 Если (!bExtractSuccess)
379   Вызывает UE_LOGF(LogStormSyncImport, Warning, "FStormSyncEditorUtils::PerformImport - Error extracting package ...")
380   Перебор — for (const FText& Error : ExtractErrors)
382     Вызывает UE_LOGF(LogStormSyncImport, Warning, "\t %ls", *Error.ToString())
386 Возвращает bExtractSuccess
```

<a id="sym-906320"></a>

## UStormSyncImportSubsystem::PerformImport::__anonb3f0d2f80202

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 314 · function

```
UStormSyncImportSubsystem::PerformImport::__anonb3f0d2f80202(const int32 FileCount)
```

Лямбда AST · строки 314–317

```
313 Захват лямбды — [&PackageDescriptor]
315 Вызывает UE_LOGF(LogStormSyncImport, Display, "\tOnPakPreExtract - File Count: %d", FileCount)
316 Вызывает UStormSyncImportSubsystem::Get().HandlePakPreExtract(PackageDescriptor, FileCount)
```

<a id="sym-906321"></a>

## UStormSyncImportSubsystem::PerformImport::__anonb3f0d2f80302

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 320 · function

```
UStormSyncImportSubsystem::PerformImport::__anonb3f0d2f80302(const int32 FileCount)
```

Лямбда AST · строки 320–323

```
319 Захват лямбды — [&PackageDescriptor, &FilesToImport]
322 Вызывает UStormSyncImportSubsystem::Get().HandlePakPostExtract(PackageDescriptor, FilesToImport.Num())
```

<a id="sym-906322"></a>

## UStormSyncImportSubsystem::PerformImport::__anonb3f0d2f80402

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 326 · function

```
FStormSyncArchivePtr UStormSyncImportSubsystem::PerformImport::__anonb3f0d2f80402(const FStormSyncFileDependency& InFileDependency, const FString& InDestFilepath)
```

Лямбда AST · строки 326–353

```
325 Захват лямбды — [&SlowTaskExtract, &FilesToImportMap]
327 Если (const FStormSyncImportFileInfo** FoundFileInfo = FilesToImportMap.Find(InDestFilepath))
329   Вызывает SlowTaskExtract.EnterProgressFrame()
331   Если (UStormSyncImportSubsystem::Get().HandlePakAssetPreExtract(**FoundFileInfo))
333     Объявляет — FStormSyncArchivePtr FileWriter(IFileManager::Get().CreateFileWriter(*InDestFilepath));
334     Если (FileWriter)
336       Вызывает UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportSubsystem::WriteFile - Creating file `%ls`", *InDestFilepath)
338     Иначе
341       Вызывает UStormSyncImportSubsystem::Get().HandlePakAssetPostExtract(**FoundFileInfo, /*bFileWritten*/ false)
343     Возвращает FileWriter
346 Иначе
348   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::PerformImport - FileInfo `%ls` not found in import map.", *InDestFilepath)
352 Возвращает nullptr
```

<a id="sym-906323"></a>

## UStormSyncImportSubsystem::PerformImport::__anonb3f0d2f80502

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 356 · function

```
UStormSyncImportSubsystem::PerformImport::__anonb3f0d2f80502(const FStormSyncFileDependency& InFileDependency, const FString& InDestFilepath, const FStormSyncArchivePtr& InArchive)
```

Лямбда AST · строки 356–367

```
355 Захват лямбды — [&FilesToImportMap]
358 Объявляет — const bool bFileWritten = InArchive && InArchive->Tell() == InFileDependency.FileSize;
359 Если (const FStormSyncImportFileInfo** FoundFileInfo = FilesToImportMap.Find(InDestFilepath))
361   Вызывает UStormSyncImportSubsystem::Get().HandlePakAssetPostExtract(**FoundFileInfo, bFileWritten)
363 Иначе
365   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::PerformImport - FileInfo `%ls` not found in import map.", *InDestFilepath)
```

<a id="sym-906324"></a>

## UStormSyncImportSubsystem::HandleNextTick

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 389 · function

```
bool UStormSyncImportSubsystem::HandleNextTick(float InDeltaTime)
```

AST · строки 389–404

```
391 Если (!PendingTasks.IsEmpty())
393   Объявляет — TSharedPtr<IStormSyncImportSubsystemTask> Task;
394   Цикл с условием — while (PendingTasks.Dequeue(Task))
396     Если (Task.IsValid())
398       Вызывает Task->Run()
402 Вызывает NextTickHandler.Reset()
403 Возвращает false
```

<a id="sym-906325"></a>

## UStormSyncImportSubsystem::ShouldFileBeImported

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 406 · function

```
bool UStormSyncImportSubsystem::ShouldFileBeImported(FStormSyncImportFileInfo & InFileInfo)
```

AST · строки 406–461

```
408 Объявляет — const FStormSyncFileDependency FileDependency = InFileInfo.FileDependency;
410 Объявляет — const int64 DestFileSize = IFileManager::Get().FileSize(*InFileInfo.DestFilepath);
412 Если (DestFileSize == INDEX_NONE)
414   Вызывает UE_LOGF(LogStormSyncImport, Verbose, "\t\tFile %ls does not exist", *InFileInfo.DestFilepath)
415   Объявляет — FString ShortPath = InFileInfo.DestFilepath;
416   Вызывает ShortPath.RemoveFromStart(FPaths::ProjectContentDir())
417   Записывает в InFileInfo.ImportReason значение FText::Format(LOCTEXT("FileInfo_MissingFile", "Missing file in local project ({0})"), FText::FromString(ShortPath))
418   Записывает в InFileInfo.ImportReasonTooltip значение FText::Format(LOCTEXT("FileInfo_MissingFile_Tooltip", "File {0} does not exist locally"), FText::FromString(InFileInfo.DestFilepath))
419   Возвращает true
422 Вызывает UE_LOGF(LogStormSyncImport, Verbose, "\t\tFile %ls exist", *InFileInfo.DestFilepath)
424 Объявляет — const bool bSameSize = FileDependency.FileSize == DestFileSize;
425 Вызывает UE_LOGF(LogStormSyncImport, Verbose, "\t\t\tSame Size: %ls (%lld vs %lld)", bSameSize ? TEXT("true") : TEXT("false"), FileDependency.FileSize, DestFileSize)
428 Объявляет — const FMD5Hash ExistingFileMD5 = FMD5Hash::HashFile(*InFileInfo.DestFilepath);
429 Объявляет — const FString ExistingFileHash = LexToString(ExistingFileMD5);
431 Объявляет — const bool bSameHash = FileDependency.FileHash == ExistingFileHash;
434 Если (!bSameSize)
436   Записывает в InFileInfo.ImportReason значение FText::Format( LOCTEXT("FileInfo_MismatchedSize", "Files have different sizes ({0} vs {1})"), FText::FromString(FStormSyncCoreUtils::GetHumanReadableByteSize(DestFileSize)), FText::FromString(FStormSyncCoreUtils::GetHumanReadableByteSize(FileDependency.FileSize)) )
441   Записывает в InFileInfo.ImportReasonTooltip значение FText::Format( LOCTEXT("FileInfo_MismatchedSize_Tooltip", "Mismatched file size ({0} vs {1})"), FText::AsNumber(DestFileSize), FText::AsNumber(FileDependency.FileSize) )
446   Возвращает true
449 Если (!bSameHash)
451   Записывает в InFileInfo.ImportReason значение LOCTEXT("FileInfo_MismatchedHash", "Files hash are not matching.")
452   Записывает в InFileInfo.ImportReasonTooltip значение FText::Format( LOCTEXT("FileInfo_MismatchedHash_Tooltip", "Mismatched file hash ({0} vs {1})"), FText::FromString(ExistingFileHash), FText::FromString(FileDependency.FileHash) )
457   Возвращает true
460 Возвращает false
```

<a id="sym-906326"></a>

## UStormSyncImportSubsystem::HandlePakPreExtract

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 463 · function

```
void UStormSyncImportSubsystem::HandlePakPreExtract(const FStormSyncPackageDescriptor & InPackageDescriptor,const int32 FileCount)
```

AST · строки 463–481

```
465 Вызывает UE_LOGF(LogStormSyncImport, Display, "UStormSyncImportSubsystem::HandlePakPreExtract - About to extract %d files for %ls", FileCount, *InPackageDescriptor.ToString())
468 Вызывает ClosedPackageNames.Empty()
471 Вызывает ExtractedFileReports.Empty()
473 Ветка препроцессора — #if WITH_EDITOR
475   Объявляет — FMessageLog MessageLog(LogName);
477   Объявляет — const FText PageMessage = FText::Format(LOCTEXT("PakPreExtract_Incoming_Pak", "Handle incoming pak \"{0}\" ({1})"), FText::FromString(InPackageDescriptor.Name), FText::AsDateTime(FDateTime::UtcNow()));
478   Вызывает MessageLog.NewPage(PageMessage)
479   Вызывает MessageLog.Info(FText::FromString(InPackageDescriptor.ToString()))
```

<a id="sym-906327"></a>

## UStormSyncImportSubsystem::HandlePakPostExtract

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 483 · function

```
void UStormSyncImportSubsystem::HandlePakPostExtract(const FStormSyncPackageDescriptor & InPackageDescriptor,const int32 FileCount) const
```

AST · строки 483–525

```
485 Вызывает UE_LOGF(LogStormSyncImport, Display, "UStormSyncImportSubsystem::HandlePakPostExtract - Extracted %d files for %ls", FileCount, *InPackageDescriptor.ToString())
486 Вызывает UE_LOGF(LogStormSyncImport, Display, "UStormSyncImportSubsystem::HandlePakPostExtract - Should handle reopening of %d assets", ClosedPackageNames.Num())
488 Если (GetDefault<UStormSyncCoreSettings>()->bEnableHotReloadPackages)
490   Вызывает HotReloadPackages(ExtractedFileReports, false)
493 Вызывает OpenClosedEditors(ClosedPackageNames)
495 Перебор — for (const FStormSyncEditorFileReport& FileReport : ExtractedFileReports)
497   Если (FileReport.bSuccess)
499     Вызывает FStormSyncCoreDelegates::OnPakAssetExtracted.Broadcast(FileReport.PackageName, FileReport.DestFilepath)
503 Ветка препроцессора — #if WITH_EDITOR
505   Объявляет — EMessageSeverity::Type Severity = EMessageSeverity::Info;
506   Объявляет — FText LogMessage = FText::Format(LOCTEXT("PakPostExtract_Extract_Success", "Extracted {0} files successfully."), FText::AsNumber(FileCount));
508   Объявляет — const TArray<FStormSyncEditorFileReport> ErrorFileReports = ExtractedFileReports.FilterByPredicate([](const FStormSyncEditorFileReport& Report) { return Report.bSuccess == false; });
513   Если (!ErrorFileReports.IsEmpty())
515     Записывает в Severity значение EMessageSeverity::Error
516     Записывает в LogMessage значение FText::Format(LOCTEXT("PakPostExtract_Extract_Failed", "Extracted {0} files. Some content could not be extracted."), FText::AsNumber(FileCount))
519   Объявляет — const FText LogHeading = FText::Format(LOCTEXT("PakPostExtract_Heading", "Received content spak \"{0}\"."), FText::FromString(InPackageDescriptor.Name));
520   Объявляет — const FText NotifyMessage = FText::Format(LOCTEXT("PakPostExtract_Message_Notification", "{0}\n{1}"), LogHeading, LogMessage);
522   Объявляет — FMessageLog MessageLog(LogName);
523   Вызывает MessageLog.Notify(NotifyMessage, Severity, true)
```

<a id="sym-906328"></a>

## UStormSyncImportSubsystem::HandlePakPostExtract::__anonb3f0d2f80602

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 509 · function

```
UStormSyncImportSubsystem::HandlePakPostExtract::__anonb3f0d2f80602(const FStormSyncEditorFileReport& Report)
```

Лямбда AST · строки 509–511

```
508 Захват лямбды — []
510 Возвращает Report.bSuccess == false
```

<a id="sym-906329"></a>

## UStormSyncImportSubsystem::HandleExistingAssetsPreExtract

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 527 · function

```
void UStormSyncImportSubsystem::HandleExistingAssetsPreExtract(TConstArrayView<const FStormSyncImportFileInfo * > InExistingFiles,bool bInShowPrompt)
```

AST · строки 527–603

```
529 Ветка препроцессора — #if WITH_EDITOR
530   Вызывает UE_LOGF(LogStormSyncImport, Display, "UStormSyncImportSubsystem::HandleExistingAssets - Package Count: %d", InExistingFiles.Num())
532   Объявляет — TArray<UPackage*> ExistingPackages;
535   Вызывает ExistingPackages.Reserve(InExistingFiles.Num())
537   Перебор — for (const FStormSyncImportFileInfo* FileInfo : InExistingFiles)
539     Объявляет — const FString PackageName = FileInfo->FileDependency.PackageName.ToString();
541     Если (UPackage* const Package = LoadPackage(nullptr, *PackageName, LOAD_None))
543       Вызывает UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportSubsystem::HandleExistingAssets - Existing Package found for: %ls", *PackageName)
544       Вызывает ExistingPackages.Add(Package)
546     Иначе
548       Вызывает UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportSubsystem::HandleExistingAssets - Package not found for: %ls. Not an Existing Asset", *PackageName)
552   Объявляет — bool bSucceeded;
554   Объявляет — TArray<UPackage*> PackagesCheckedOut;
555   Объявляет — TArray<UPackage*> PackagesNotNeedingCheckout;
557   Если (bInShowPrompt)
559     Объявляет — constexpr bool bCheckDirty = false;
560     Объявляет — constexpr bool bAllowSkip = false;
561     Объявляет — constexpr bool bPromptingAfterModify = false;
563     Записывает в bSucceeded значение FEditorFileUtils::PromptToCheckoutPackages(bCheckDirty , ExistingPackages , &PackagesCheckedOut , &PackagesNotNeedingCheckout , bPromptingAfterModify , bAllowSkip)
570   Иначе
572     Объявляет — constexpr bool bErrorIfAlreadyCheckedOut = false;
573     Объявляет — constexpr bool bConfirmPackageBranchCheckOutStatus = false;
575     Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
577     Если (SourceControlProvider.IsEnabled())
579       Вызывает UE_LOGF(LogStormSyncImport, Log, "UStormSyncImportSubsystem::HandleExistingAssets - Checking out %d packages with %ls" , ExistingPackages.Num() , *SourceControlProvider.GetName().ToString())
583       Записывает в bSucceeded значение ECommandResult::Succeeded == FEditorFileUtils::CheckoutPackages(ExistingPackages , &PackagesCheckedOut , bErrorIfAlreadyCheckedOut , bConfirmPackageBranchCheckOutStatus)
588     Иначе
590       Вызывает UE_LOGF(LogStormSyncImport, Log, "UStormSyncImportSubsystem::HandleExistingAssets - No Source Control found. Making %d packages writeable" , ExistingPackages.Num())
593       Записывает в bSucceeded значение UStormSyncImportSubsystem::MakePackagesWriteable(ExistingPackages) > 0
597   Если (!bSucceeded)
600     Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::HandleExistingAssets - CheckoutPackages failed")
```

<a id="sym-906330"></a>

## UStormSyncImportSubsystem::HandleNewAssetsPostExtract

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 605 · function

```
bool UStormSyncImportSubsystem::HandleNewAssetsPostExtract(TConstArrayView<const FStormSyncImportFileInfo * > InNewFiles,bool bInShowPrompt)
```

AST · строки 605–647

```
607 Ветка препроцессора — #if WITH_EDITOR
608   Если (!GEditor || GIsAutomationTesting || IsRunningCommandlet())
610     Возвращает false
613   Если (!ISourceControlModule::Get().IsEnabled())
615     Вызывает UE_LOGF(LogStormSyncImport, Log, "UStormSyncImportSubsystem::HandleNewAssets - No Source Control found")
616     Возвращает false
619   Если (!GetDefault<UEditorLoadingSavingSettings>()->bSCCAutoAddNewFiles)
621     Вызывает UE_LOGF(LogStormSyncImport, Log, "UStormSyncImportSubsystem::HandleNewAssets - Source Control Auto Add New Files is disabled.")
622     Возвращает false
625   Если (!ISourceControlModule::Get().GetProvider().IsAvailable())
627     Вызывает UE_LOGF(LogStormSyncImport, Log, "UStormSyncImportSubsystem::HandleNewAssets - Source Control Provider is not available.")
628     Возвращает false
631   Объявляет — TArray<FString> FilesToAutoAdd;
632   Вызывает FilesToAutoAdd.Reserve(InNewFiles.Num())
634   Вызывает Algo::Transform(InNewFiles, FilesToAutoAdd, [](const FStormSyncImportFileInfo* InFileInfo) { return InFileInfo->DestFilepath; })
640   Вызывает UE_LOGF(LogStormSyncImport, Log, "UStormSyncImportSubsystem::HandleNewAssets - Found %d files to auto-add", FilesToAutoAdd.Num())
642   Объявляет — const bool bSilent = !bInShowPrompt;
643   Возвращает USourceControlHelpers::CheckOutOrAddFiles(FilesToAutoAdd, bSilent)
644   Ветка препроцессора — #else
645     Возвращает false
```

<a id="sym-906331"></a>

## UStormSyncImportSubsystem::HandleNewAssetsPostExtract::__anonb3f0d2f80702

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 636 · function

```
UStormSyncImportSubsystem::HandleNewAssetsPostExtract::__anonb3f0d2f80702(const FStormSyncImportFileInfo* InFileInfo)
```

Лямбда AST · строки 636–638

```
635 Захват лямбды — []
637 Возвращает InFileInfo->DestFilepath
```

<a id="sym-906332"></a>

## UStormSyncImportSubsystem::HandlePakAssetPreExtract

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 649 · function

```
bool UStormSyncImportSubsystem::HandlePakAssetPreExtract(const FStormSyncImportFileInfo & InFileInfo)
```

AST · строки 649–709

```
651 Объявляет — const FStormSyncFileDependency& FileDependency = InFileInfo.FileDependency;
652 Объявляет — const FString& DestFilepath = InFileInfo.DestFilepath;
654 Вызывает UE_LOGF(LogStormSyncImport, Display, "UStormSyncImportSubsystem::HandlePakAssetPreExtract - Handle extracted package: %ls", *FileDependency.ToString())
655 Вызывает UE_LOGF(LogStormSyncImport, Display, "\tshould extract to %ls", *DestFilepath)
657 Объявляет — FStormSyncEditorFileReport FileReport;
658 Записывает в FileReport.PackageName значение FileDependency.PackageName
659 Записывает в FileReport.DestFilepath значение DestFilepath
661 Если (InFileInfo.bNewAsset)
663   Возвращает true
674 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
677 Объявляет — TArray<FAssetData> AssetsToDelete;
678 Вызывает AssetRegistryModule.Get().GetAssetsByPackageName(FileDependency.PackageName, AssetsToDelete)
680 Объявляет — TArray<FAssetData> ClosedAssets;
681 Вызывает CloseEditors(AssetsToDelete, ClosedAssets)
684 Перебор — for (FAssetData& AssetData : ClosedAssets)
686   Вызывает ClosedPackageNames.AddUnique(AssetData.PackageName.ToString())
692 Если (!GetDefault<UStormSyncCoreSettings>()->bEnableHotReloadPackages)
694   Если (!DeleteAssets(AssetsToDelete))
696     Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::HandlePakAssetPreExtract - Unable to unload asset for package: %ls", *FileDependency.PackageName.ToString())
697     Записывает в FileReport.bSuccess значение false
698     Вызывает ExtractedFileReports.Add(FileReport)
699     Возвращает false
702 Иначе
705   Вызывает FlushPackageLoading(FileDependency.PackageName.ToString())
708 Возвращает true
```

<a id="sym-906333"></a>

## UStormSyncImportSubsystem::HandlePakAssetPostExtract

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 711 · function

```
void UStormSyncImportSubsystem::HandlePakAssetPostExtract(const FStormSyncImportFileInfo & InFileInfo,bool bInFileWritten)
```

AST · строки 711–743

```
713 Объявляет — const FStormSyncFileDependency& FileDependency = InFileInfo.FileDependency;
714 Объявляет — const FString& DestFilepath = InFileInfo.DestFilepath;
716 Объявляет — FStormSyncEditorFileReport FileReport;
717 Записывает в FileReport.PackageName значение FileDependency.PackageName
718 Записывает в FileReport.DestFilepath значение DestFilepath
719 Записывает в FileReport.bSuccess значение bInFileWritten
721 Если (FileReport.bSuccess)
723   Вызывает UE_LOGF(LogStormSyncImport, Display, "UStormSyncImportSubsystem::HandlePakAssetPostExtract - Package: \"%ls\" was extracted to \"%ls\"", *FileDependency.ToString(), *DestFilepath)
725 Иначе
727   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::HandlePakAssetPostExtract - Package: \"%ls\" failed to extract to \"%ls\"", *FileDependency.ToString(), *DestFilepath)
730 Ветка препроцессора — #if WITH_EDITOR
731   Объявляет — FMessageLog MessageLog(LogName);
732   Если (FileReport.bSuccess)
734     Вызывает MessageLog.Info(FText::Format(LOCTEXT("PakAssetExtract_SucessfulExtract", "Extracted {0} file to {1}."), FText::FromName(FileDependency.PackageName), FText::FromString(DestFilepath)))
736   Иначе
738     Вызывает MessageLog.Error(FText::Format(LOCTEXT("PakAssetExtract_FileWrite_Failed", "Failed to extract {0} file to {1}"), FText::FromName(FileDependency.PackageName), FText::FromString(DestFilepath)))
742 Вызывает ExtractedFileReports.Add(MoveTemp(FileReport))
```

<a id="sym-906334"></a>

## UStormSyncImportSubsystem::CloseEditors

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 745 · function

```
void UStormSyncImportSubsystem::CloseEditors(const TArray<FAssetData> & InAssets,TArray<FAssetData> & OutClosedAssets)
```

AST · строки 745–768

```
747 Ветка препроцессора — #if WITH_EDITOR
748   Перебор — for (const FAssetData& AssetData : InAssets)
750     Объявляет — const UObject* Asset = AssetData.FastGetAsset();
751     Вызывает UE_LOGF(LogStormSyncImport, Verbose, "\tClosing asset: %ls (UObject: %ls)", *AssetData.GetFullName(), *GetNameSafe(Asset))
753     Если (!Asset)
755       Переходит к следующей итерации — continue;
758     Объявляет — const TSharedPtr<IToolkit> AssetEditor = FToolkitManager::Get().FindEditorForAsset(Asset);
759     Если (AssetEditor.IsValid() && IsAssetCurrentlyBeingEdited(AssetEditor, Asset))
761       Вызывает FToolkitManager::Get().CloseToolkit(AssetEditor.ToSharedRef())
764       Вызывает OutClosedAssets.Add(AssetData)
```

<a id="sym-906335"></a>

## UStormSyncImportSubsystem::OpenClosedEditors

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 770 · function

```
void UStormSyncImportSubsystem::OpenClosedEditors(const TArray<FString> & ClosedPackageNames)
```

AST · строки 770–794

```
772 Вызывает UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportSubsystem::OpenClosedEditors - ClosedPackageNames: %d", ClosedPackageNames.Num())
773 Ветка препроцессора — #if WITH_EDITOR
774   Если (!GEditor)
776     Завершает вызов без значения
779   Вызывает UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportSubsystem::OpenClosedEditors - ClosedPackageNames: %d (WITH_EDITOR)", ClosedPackageNames.Num())
780   Объявляет — TArray<UObject*> ObjectsToReopen;
781   Перебор — for (FString ClosedPackageName : ClosedPackageNames)
783     Если (UObject* Object = StaticLoadObject(UObject::StaticClass(), nullptr, *ClosedPackageName))
785       Вызывает ObjectsToReopen.Add(Object)
789   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
791     Вызывает AssetEditorSubsystem->OpenEditorForAssets(ObjectsToReopen)
```

<a id="sym-906336"></a>

## UStormSyncImportSubsystem::DeleteAssets

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 796 · function

```
bool UStormSyncImportSubsystem::DeleteAssets(const TArray<FAssetData> & AssetsToDelete,const bool bShowConfirmation)
```

AST · строки 796–868

```
798 Ветка препроцессора — #if WITH_EDITOR
799   Объявляет — TArray<TWeakObjectPtr<UPackage>> PackageFilesToDelete;
800   Объявляет — TArray<UObject*> ObjectsToDelete;
802   Перебор — for (const FAssetData& AssetData : AssetsToDelete)
804     Объявляет — UObject* ObjectToDelete = AssetData.GetAsset({ULevel::LoadAllExternalObjectsTag});
806     Если (ObjectToDelete != nullptr)
808       Вызывает ObjectsToDelete.Add(ObjectToDelete)
810     Иначе
810       Если (AssetData.IsUAsset())
813         Объявляет — FString PackageFilename;
814         Если (!FPackageName::DoesPackageExist(AssetData.PackageName.ToString(), &PackageFilename))
817           Вызывает ensureMsgf(false, TEXT("Could not determine filename for package %s so we can not delete"), *AssetData.PackageName.ToString())
818           Переходит к следующей итерации — continue;
821         Если (UPackage* Package = FindPackage(nullptr, *AssetData.PackageName.ToString()))
823           Вызывает PackageFilesToDelete.Add(Package)
828   Объявляет — int32 NumObjectsToDelete = ObjectsToDelete.Num();
829   Если (NumObjectsToDelete > 0)
832     Записывает в NumObjectsToDelete значение ObjectTools::DeleteObjects(ObjectsToDelete, bShowConfirmation)
833     Если (NumObjectsToDelete != ObjectsToDelete.Num())
836       Записывает в NumObjectsToDelete значение ObjectTools::ForceDeleteObjects(ObjectsToDelete, bShowConfirmation)
840   Объявляет — const int32 NumPackagesToDelete = PackageFilesToDelete.Num();
841   Если (NumPackagesToDelete > 0)
843     Объявляет — TArray<UPackage*> PackagePointers;
844     Перебор — for (const TWeakObjectPtr<UPackage>& PkgIt : PackageFilesToDelete)
846       Если (UPackage* Package = PkgIt.Get())
848         Вызывает PackagePointers.Add(Package)
852     Если (PackagePointers.Num() > 0)
854       Объявляет — constexpr bool bPerformReferenceCheck = true;
855       Вызывает ObjectTools::CleanupAfterSuccessfulDelete(PackagePointers, bPerformReferenceCheck)
859   Объявляет — const int32 TotalDeletedObjects = NumPackagesToDelete + NumObjectsToDelete;
860   Если (TotalDeletedObjects != AssetsToDelete.Num())
862     Вызывает UE_LOGF(LogStormSyncImport, Warning, "Failed to delete assets (Deleted %d assets while we were expecting to delete %d assets)", TotalDeletedObjects, AssetsToDelete.Num())
863     Возвращает false
867 Возвращает true
```

<a id="sym-906337"></a>

## UStormSyncImportSubsystem::MakePackagesWriteable

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 870 · function

```
int32 UStormSyncImportSubsystem::MakePackagesWriteable(TConstArrayView<UPackage * > InPackages)
```

AST · строки 870–895

```
872 Объявляет — int32 PackagesMadeWriteable = 0;
874 Перебор — for (UPackage* Package : InPackages)
876   Если (!Package)
878     Переходит к следующей итерации — continue;
881   Объявляет — FString Filename;
882   Если (!FPackageName::DoesPackageExist(Package->GetName(), &Filename))
884     Переходит к следующей итерации — continue;
888   Если (FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*Filename, false))
890     Операция — ++PackagesMadeWriteable
894 Возвращает PackagesMadeWriteable
```

<a id="sym-906338"></a>

## UStormSyncImportSubsystem::IsAssetCurrentlyBeingEdited

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 897 · function

```
bool UStormSyncImportSubsystem::IsAssetCurrentlyBeingEdited(const TSharedPtr<IToolkit> & InAssetEditor,const UObject * InAsset)
```

AST · строки 897–921

```
899 Ветка препроцессора — #if WITH_EDITOR
900   Если (!InAsset)
902     Возвращает false
905   Если (InAssetEditor.IsValid() && InAssetEditor->IsAssetEditor())
907     Если (const TArray<UObject*>* EditedObjects = InAssetEditor->GetObjectsCurrentlyBeingEdited())
909       Перебор — for (const UObject* EditedObject : *EditedObjects)
911         Если (EditedObject == InAsset)
913           Возвращает true
920 Возвращает false
```

<a id="sym-906339"></a>

## UStormSyncImportSubsystem::WriteFile

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 923 · function

```
bool UStormSyncImportSubsystem::WriteFile(const FString & DestFilepath,const uint64 & FileSize,uint8 * FileBuffer)
```

AST · строки 923–941

```
925 Объявляет — TUniquePtr<FArchive> AssetHandle(IFileManager::Get().CreateFileWriter(*DestFilepath));
926 Если (!AssetHandle.IsValid())
928   Возвращает false
931 Вызывает UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportSubsystem::WriteFile - Creating file `%ls`", *DestFilepath)
934 Вызывает AssetHandle->Serialize(FileBuffer, FileSize)
937 Вызывает AssetHandle->Close()
938 Вызывает AssetHandle.Reset()
940 Возвращает true
```

<a id="sym-906340"></a>

## UStormSyncImportSubsystem::FlushPackageLoading

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 944 · function

```
void UStormSyncImportSubsystem::FlushPackageLoading(const FString & InPackageName,bool bInForceBulkDataLoad)
```

AST · строки 944–963

```
946 Если (UPackage* ExistingPackage = FindPackage(nullptr, *InPackageName))
948   Если (!ExistingPackage->IsFullyLoaded())
950     Вызывает FlushAsyncLoading()
951     Вызывает ExistingPackage->FullyLoad()
954   Если (bInForceBulkDataLoad)
956     Вызывает ResetLoaders(ExistingPackage)
958   Иначе
958     Если (ExistingPackage->GetLinker())
960       Вызывает ExistingPackage->GetLinker()->Detach()
```

<a id="sym-906341"></a>

## UStormSyncImportSubsystem::HotReloadPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.cpp, строка 967 · function

```
void UStormSyncImportSubsystem::HotReloadPackages(const TArray<FStormSyncEditorFileReport> & InExtractedFileReports,bool bInInteractiveHotReload)
```

AST · строки 967–1035

```
969 Объявляет — TArray<FName> PackageNames;
970 Вызывает PackageNames.Reserve(InExtractedFileReports.Num())
971 Перебор — for (const FStormSyncEditorFileReport& FileReport : InExtractedFileReports)
973   Если (FileReport.bSuccess)
975     Вызывает PackageNames.Add(FileReport.PackageName)
979 Если (PackageNames.IsEmpty())
981   Завершает вызов без значения
984 Вызывает UE_LOGF(LogStormSyncImport, Display, "UStormSyncImportSubsystem::HotReloadPackages - Reloading %d packages.", PackageNames.Num())
987 Вызывает FlushAsyncLoading()
989 Объявляет — bool bRunGC = false;
990 Перебор — for (const FName& PackageName : PackageNames)
992   Обновляет bRunGC операцией |= с FLinkerLoad::RemoveKnownMissingPackage(PackageName)
994 Если (bRunGC)
996   Вызывает UE_LOGF(LogStormSyncImport, Display, "UStormSyncImportSubsystem::HotReloadPackages - Garbage Collecting...")
997   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
1002 Объявляет — TArray<UPackage*> ExistingPackages;
1003 Вызывает ExistingPackages.Reserve(PackageNames.Num())
1005 Перебор — for (const FName& PackageName : PackageNames)
1007   Если (UPackage* ExistingPackage = FindPackage(nullptr, *PackageName.ToString()))
1009     Если (ExistingPackage->HasAnyPackageFlags(PKG_NewlyCreated))
1011       Вызывает ExistingPackage->ClearPackageFlags(PKG_NewlyCreated)
1013     Вызывает ExistingPackages.Add(ExistingPackage)
1017 Если (!ExistingPackages.IsEmpty())
1019   Вызывает FlushRenderingCommands()
1021   Объявляет — FText ErrorMessage;
1022   Ветка препроцессора — #if WITH_EDITOR
1023     Объявляет — const UPackageTools::EReloadPackagesInteractionMode InteractionMode = bInInteractiveHotReload ? UPackageTools::EReloadPackagesInteractionMode::Interactive : UPackageTools::EReloadPackagesInteractionMode::AssumePositive;
1027     Вызывает UPackageTools::ReloadPackages(ExistingPackages, ErrorMessage,InteractionMode)
1030   Если (!ErrorMessage.IsEmpty())
1032     Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::HotReloadPackages: %ls", *ErrorMessage.ToString())
```

<a id="sym-906342"></a>

## FStormSyncEditorFileReport::FStormSyncEditorFileReport

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 28 · prototype

```
FStormSyncEditorFileReport::FStormSyncEditorFileReport()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906343"></a>

## UStormSyncImportSubsystem::Initialize

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 45 · prototype

```
void UStormSyncImportSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0907.md#sym-906311)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-906344"></a>

## UStormSyncImportSubsystem::Deinitialize

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 46 · prototype

```
void UStormSyncImportSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0907.md#sym-906312)

<a id="sym-906345"></a>

## UStormSyncImportSubsystem::Get

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 50 · prototype

```
UStormSyncImportSubsystem & UStormSyncImportSubsystem::Get()
```

[Разбор связанной реализации](symbols-0907.md#sym-906313)

Комментарий исходника

```
Static Convenience method to return storm sync import subsystem
```

<a id="sym-906346"></a>

## UStormSyncImportSubsystem::EnqueueImportTask

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 59 · prototype

```
bool UStormSyncImportSubsystem::EnqueueImportTask(const TSharedPtr<IStormSyncImportSubsystemTask> & InImportTask,const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0907.md#sym-906314)

Комментарий исходника

```
Enqueue an import task (and handle on next tick) only if no pending existing task already exist

@param InImportTask Task to enqueue
@param InWorld World to get the timer manager from
@return true if the task was added, false otherwise.
```

<a id="sym-906347"></a>

## UStormSyncImportSubsystem::PerformFileImport

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 71 · prototype

```
bool UStormSyncImportSubsystem::PerformFileImport(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0907.md#sym-906315)

Комментарий исходника

```
Takes an absolute filename (a storm sync pak) and begins extraction process

Comparison between file coming from buffer and current file state in local file system is done to figure out
the list of files that needs to be extracted and updated in this editor instance.

@param InFilename Absolute path name for the storm sync archive to import

@return Operation status, true if successful
```

<a id="sym-906348"></a>

## UStormSyncImportSubsystem::PerformBufferImport

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 84 · prototype

```
bool UStormSyncImportSubsystem::PerformBufferImport(const FStormSyncPackageDescriptor & InPackageDescriptor,const FStormSyncArchivePtr & InArchive)
```

[Разбор связанной реализации](symbols-0907.md#sym-906316)

Комментарий исходника

```
Takes a raw buffer (a storm sync pak) and begins extraction process

Comparison between file coming from buffer and current file state in local file system is done to figure out
the list of files that needs to be extracted and updated in this editor instance.

@param InPackageDescriptor The package descriptor for this buffer extraction. Only used for UI message logs.
@param InBuffer Raw buffer we'd like to extract files from to local project

@return Operation status, true if successful
```

<a id="sym-906349"></a>

## UStormSyncImportSubsystem::PerformImport

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 99 · prototype

```
bool UStormSyncImportSubsystem::PerformImport(const FStormSyncPackageDescriptor & InPackageDescriptor,const FStormSyncArchivePtr & InArchive,bool bShowWizard=false,bool bDryRun=false)
```

[Разбор связанной реализации](symbols-0907.md#sym-906319)

Комментарий исходника

```
Takes a raw buffer (a storm sync pak) and begins extraction process

Comparison between file coming from buffer and current file state in local file system is done to figure out
the list of files that needs to be extracted and updated in this editor instance.

@param InPackageDescriptor The package descriptor for this buffer extraction. Only used for UI message logs.
@param InArchive Source archive to be parsed to extract content
@param bShowWizard Whether or not to show the import wizard
@param bDryRun Whether we should proceed to extraction or simply log to console buffer content

@return Operation status, true if successful
```

<a id="sym-906350"></a>

## UStormSyncImportSubsystem::ParsePak

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 108 · prototype

```
bool UStormSyncImportSubsystem::ParsePak(const FStormSyncArchivePtr & InArchive,TArray<FStormSyncImportFileInfo> & OutFileInfos)
```

[Разбор связанной реализации](symbols-0907.md#sym-906317)

Комментарий исходника

```
Parse the buffer to extract all the file information (but skip content)
@param InArchive Source archive of the pak
@param OutFileInfos File info in the pak.
@return true if parsing was successful.
```

<a id="sym-906351"></a>

## UStormSyncImportSubsystem::HandleNextTick

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 126 · prototype

```
bool UStormSyncImportSubsystem::HandleNextTick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0907.md#sym-906324)

Комментарий исходника

```
Run deferred logic waiting to be run next tick
```

<a id="sym-906352"></a>

## UStormSyncImportSubsystem::ShouldFileBeImported

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 134 · prototype

```
bool UStormSyncImportSubsystem::ShouldFileBeImported(FStormSyncImportFileInfo & InFileInfo)
```

[Разбор связанной реализации](symbols-0907.md#sym-906325)

Комментарий исходника

```
Checks local project file for diff against provided file info and dest path.

If a change is detected (either missing locally or mismatched file size / hash), OutFilesToImport is filled with a new file info indicating that the
file needs an import.
```

<a id="sym-906353"></a>

## UStormSyncImportSubsystem::HandlePakPreExtract

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 137 · prototype

```
void UStormSyncImportSubsystem::HandlePakPreExtract(const FStormSyncPackageDescriptor & InPackageDescriptor,int32 FileCount)
```

[Разбор связанной реализации](symbols-0907.md#sym-906326)

Комментарий исходника

```
Event handler for core delegate when a pak extraction starts
```

<a id="sym-906354"></a>

## UStormSyncImportSubsystem::HandlePakPostExtract

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 140 · prototype

```
void UStormSyncImportSubsystem::HandlePakPostExtract(const FStormSyncPackageDescriptor & InPackageDescriptor,int32 FileCount) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906327)

Комментарий исходника

```
Event handler for core delegate when a pak extraction is ended
```

<a id="sym-906355"></a>

## UStormSyncImportSubsystem::HandleExistingAssetsPreExtract

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 143 · prototype

```
void UStormSyncImportSubsystem::HandleExistingAssetsPreExtract(TConstArrayView<const FStormSyncImportFileInfo * > InExistingFiles,bool bInShowPrompt)
```

[Разбор связанной реализации](symbols-0907.md#sym-906329)

Комментарий исходника

```
Event handler for existing asset checkout prior to extracting the new overwriting assets
```

<a id="sym-906356"></a>

## UStormSyncImportSubsystem::HandleNewAssetsPostExtract

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 146 · prototype

```
bool UStormSyncImportSubsystem::HandleNewAssetsPostExtract(TConstArrayView<const FStormSyncImportFileInfo * > InNewFiles,bool bInShowPrompt)
```

[Разбор связанной реализации](symbols-0907.md#sym-906330)

Комментарий исходника

```
Event handler for auto-adding new assets post extracting them
```

<a id="sym-906357"></a>

## UStormSyncImportSubsystem::HandlePakAssetPreExtract

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 149 · prototype

```
bool UStormSyncImportSubsystem::HandlePakAssetPreExtract(const FStormSyncImportFileInfo & InFileInfo)
```

[Разбор связанной реализации](symbols-0907.md#sym-906332)

Комментарий исходника

```
Event handler for when a file is about to be extracted from an incoming pak
```

<a id="sym-906358"></a>

## UStormSyncImportSubsystem::HandlePakAssetPostExtract

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 152 · prototype

```
void UStormSyncImportSubsystem::HandlePakAssetPostExtract(const FStormSyncImportFileInfo & InFileInfo,bool bInFileWritten)
```

[Разбор связанной реализации](symbols-0907.md#sym-906333)

Комментарий исходника

```
Event handler for when a file has been extracted from an incoming pak
```

<a id="sym-906359"></a>

## UStormSyncImportSubsystem::CloseEditors

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 155 · prototype

```
void UStormSyncImportSubsystem::CloseEditors(const TArray<FAssetData> & InAssets,TArray<FAssetData> & OutClosedAssets)
```

[Разбор связанной реализации](symbols-0907.md#sym-906334)

Комментарий исходника

```
Checks if given asset is currently being edited, and if so, closes the editor (required prior to file deletion)
```

<a id="sym-906360"></a>

## UStormSyncImportSubsystem::OpenClosedEditors

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 158 · prototype

```
void UStormSyncImportSubsystem::OpenClosedEditors(const TArray<FString> & ClosedPackageNames)
```

[Разбор связанной реализации](symbols-0907.md#sym-906335)

Комментарий исходника

```
Takes a list of package names to ask the Asset Editor subsystem to open
```

<a id="sym-906361"></a>

## UStormSyncImportSubsystem::DeleteAssets

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 168 · prototype

```
bool UStormSyncImportSubsystem::DeleteAssets(const TArray<FAssetData> & AssetsToDelete,bool bShowConfirmation=false)
```

[Разбор связанной реализации](symbols-0907.md#sym-906336)

Комментарий исходника

```
Our own custom version of ObjectTools::DeleteAssets

We want to force delete the file, to allow assets with on disk references (for things like Textures in a Motion Design asset) to be properly overwritten,
if referenced in memory, opened in editor etc.

ObjectTools::DeleteAssets will only succeed if the AssetDeleteModel doesn't have on disk references (see CanDelete / CanForceDelete)
```

<a id="sym-906362"></a>

## UStormSyncImportSubsystem::MakePackagesWriteable

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 171 · prototype

```
int32 UStormSyncImportSubsystem::MakePackagesWriteable(TConstArrayView<UPackage * > InPackages)
```

[Разбор связанной реализации](symbols-0907.md#sym-906337)

Комментарий исходника

```
Makes the given packages writeable. Should only be used if Source Control is disabled. Returns number of packages that succeeded
```

<a id="sym-906363"></a>

## UStormSyncImportSubsystem::IsAssetCurrentlyBeingEdited

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 174 · prototype

```
bool UStormSyncImportSubsystem::IsAssetCurrentlyBeingEdited(const TSharedPtr<IToolkit> & InAssetEditor,const UObject * InAsset)
```

[Разбор связанной реализации](symbols-0907.md#sym-906338)

Комментарий исходника

```
Checks if given UObject asset is currently being edited by an Asset Editor (is it opened in editor right now?)
```

<a id="sym-906364"></a>

## UStormSyncImportSubsystem::WriteFile

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 177 · prototype

```
bool UStormSyncImportSubsystem::WriteFile(const FString & DestFilepath,const uint64 & FileSize,uint8 * FileBuffer)
```

[Разбор связанной реализации](symbols-0907.md#sym-906339)

Комментарий исходника

```
Write file buffer to destination filepath
```

<a id="sym-906365"></a>

## UStormSyncImportSubsystem::FlushPackageLoading

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 180 · prototype

```
void UStormSyncImportSubsystem::FlushPackageLoading(const FString & InPackageName,bool bInForceBulkDataLoad=true)
```

[Разбор связанной реализации](symbols-0907.md#sym-906340)

Комментарий исходника

```
Blocks till all pending package/ linker requests are fulfilled.
```

<a id="sym-906366"></a>

## UStormSyncImportSubsystem::HotReloadPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportSubsystem.h, строка 183 · prototype

```
void UStormSyncImportSubsystem::HotReloadPackages(const TArray<FStormSyncEditorFileReport> & InExtractedFileReports,bool bInInteractiveHotReload)
```

[Разбор связанной реализации](symbols-0907.md#sym-906341)

Комментарий исходника

```
Attempts to reload the specified top-level packages.
```

<a id="sym-906367"></a>

## UStormSyncImportWorldSubsystem::Initialize

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportWorldSubsystem.cpp, строка 13 · function

```
void UStormSyncImportWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 13–20

```
15 Вызывает Super::Initialize(Collection)
16 Вызывает UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportWorldSubsystem::Initialize (World: %ls) - %ls", *GetNameSafe(GetWorld()), *GetName())
18 Вызывает FStormSyncCoreDelegates::OnRequestImportFile.AddUObject(this, &UStormSyncImportWorldSubsystem::HandleImportFile)
19 Вызывает FStormSyncCoreDelegates::OnRequestImportBuffer.AddUObject(this, &UStormSyncImportWorldSubsystem::HandleImportBuffer)
```

<a id="sym-906368"></a>

## UStormSyncImportWorldSubsystem::Deinitialize

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportWorldSubsystem.cpp, строка 22 · function

```
void UStormSyncImportWorldSubsystem::Deinitialize()
```

AST · строки 22–29

```
24 Вызывает Super::Deinitialize()
25 Вызывает UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportWorldSubsystem::Deinitialize (World: %ls) - %ls", *GetNameSafe(GetWorld()), *GetName())
27 Вызывает FStormSyncCoreDelegates::OnRequestImportFile.RemoveAll(this)
28 Вызывает FStormSyncCoreDelegates::OnRequestImportBuffer.RemoveAll(this)
```

<a id="sym-906369"></a>

## UStormSyncImportWorldSubsystem::HandleImportFile

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportWorldSubsystem.cpp, строка 31 · function

```
void UStormSyncImportWorldSubsystem::HandleImportFile(const FString & InFilename) const
```

AST · строки 31–42

```
33 Вызывает UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportWorldSubsystem::HandleImportFile InFilename: %ls (World: %ls)", *InFilename, *GetNameSafe(GetWorld()))
34 Объявляет — const UWorld* World = GetWorld();
35 Если (!World)
37   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportWorldSubsystem::ImportNextTick failed because of invalid world (World: %ls)", *GetNameSafe(GetWorld()))
38   Завершает вызов без значения
41 Вызывает UStormSyncImportSubsystem::Get().EnqueueImportTask(MakeShared<FStormSyncImportFilesTask>(InFilename), GetWorld())
```

<a id="sym-906370"></a>

## UStormSyncImportWorldSubsystem::HandleImportBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportWorldSubsystem.cpp, строка 44 · function

```
void UStormSyncImportWorldSubsystem::HandleImportBuffer(const FStormSyncPackageDescriptor & InPackageDescriptor,const FStormSyncArchivePtr & InArchive) const
```

AST · строки 44–68

```
46 Если (!InArchive.IsValid())
48   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportSubsystem::HandleImportBuffer failed from invalid archive")
49   Завершает вызов без значения
52 Вызывает UE_LOGF(LogStormSyncImport, Verbose, "UStormSyncImportWorldSubsystem::HandleImportBuffer InPackageDescriptor: %ls, BufferSize: %lld (World: %ls)", *InPackageDescriptor.ToString(), InArchive->TotalSize(), *GetNameSafe(GetWorld()) )
60 Объявляет — const UWorld* World = GetWorld();
61 Если (!World)
63   Вызывает UE_LOGF(LogStormSyncImport, Error, "UStormSyncImportWorldSubsystem::HandleImportBuffer failed because of invalid world (World: %ls)", *GetNameSafe(GetWorld()))
64   Завершает вызов без значения
67 Вызывает UStormSyncImportSubsystem::Get().EnqueueImportTask(MakeShared<FStormSyncImportBufferTask>(InPackageDescriptor, InArchive), GetWorld())
```

<a id="sym-906371"></a>

## UStormSyncImportWorldSubsystem::Initialize

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportWorldSubsystem.h, строка 25 · prototype

```
void UStormSyncImportWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0907.md#sym-906367)

<a id="sym-906372"></a>

## UStormSyncImportWorldSubsystem::Deinitialize

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportWorldSubsystem.h, строка 26 · prototype

```
void UStormSyncImportWorldSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0907.md#sym-906368)

<a id="sym-906373"></a>

## UStormSyncImportWorldSubsystem::HandleImportFile

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportWorldSubsystem.h, строка 28 · prototype

```
void UStormSyncImportWorldSubsystem::HandleImportFile(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906369)

<a id="sym-906374"></a>

## UStormSyncImportWorldSubsystem::HandleImportBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Subsystems/StormSyncImportWorldSubsystem.h, строка 29 · prototype

```
void UStormSyncImportWorldSubsystem::HandleImportBuffer(const FStormSyncPackageDescriptor & InPackageDescriptor,const FStormSyncArchivePtr & InArchive) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906370)

<a id="sym-906375"></a>

## IStormSyncImportSubsystemTask::~IStormSyncImportSubsystemTask

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Tasks/IStormSyncImportTask.h, строка 9 · prototype

```
IStormSyncImportSubsystemTask::~IStormSyncImportSubsystemTask()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906376"></a>

## IStormSyncImportSubsystemTask::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Tasks/IStormSyncImportTask.h, строка 11 · prototype

```
void IStormSyncImportSubsystemTask::Run()
```

Явное объявление · строки 11–11

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906377"></a>

## FStormSyncImportBufferTask::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Tasks/StormSyncImportBufferTask.cpp, строка 8 · function

```
void FStormSyncImportBufferTask::Run()
```

AST · строки 8–18

```
10 Если (!Archive.IsValid())
12   Вызывает UE_LOGF(LogStormSyncImport, Error, "FStormSyncImportBufferTask::Run failed on invalid archive")
13   Завершает вызов без значения
16 Вызывает UE_LOGF(LogStormSyncImport, Display, "FStormSyncImportBufferTask::Run for buffer of size %lld", Archive->TotalSize())
17 Вызывает UStormSyncImportSubsystem::Get().PerformBufferImport(PackageDescriptor, MoveTemp(Archive))
```

<a id="sym-906378"></a>

## FStormSyncImportBufferTask::FStormSyncImportBufferTask

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Tasks/StormSyncImportBufferTask.h, строка 13 · function

```
FStormSyncImportBufferTask::FStormSyncImportBufferTask(const FStormSyncPackageDescriptor & InPackageDescriptor,const FStormSyncArchivePtr & InArchive)
```

AST · строки 13–17

```
14 Инициализирует — : PackageDescriptor(InPackageDescriptor) , Archive(InArchive)
16 Пустое тело функции.
```

<a id="sym-906379"></a>

## FStormSyncImportBufferTask::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Tasks/StormSyncImportBufferTask.h, строка 19 · prototype

```
void FStormSyncImportBufferTask::Run()
```

[Разбор связанной реализации](symbols-0907.md#sym-906377)

<a id="sym-906380"></a>

## FStormSyncImportFilesTask::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Tasks/StormSyncImportFilesTask.cpp, строка 9 · function

```
void FStormSyncImportFilesTask::Run()
```

AST · строки 9–14

```
11 Вызывает UE_LOGF(LogStormSyncImport, Display, "FStormSyncImportFilesTask::Run for %ls", *Filename)
12 Вызывает UStormSyncImportSubsystem::Get().PerformFileImport(Filename)
13 Вызывает FStormSyncCoreDelegates::OnFileImported.Broadcast(Filename)
```

<a id="sym-906381"></a>

## FStormSyncImportFilesTask::FStormSyncImportFilesTask

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Tasks/StormSyncImportFilesTask.h, строка 12 · function

```
FStormSyncImportFilesTask::FStormSyncImportFilesTask(const FString & InFilename)
```

AST · строки 12–15

```
12 Инициализирует — : Filename(InFilename)
14 Пустое тело функции.
```

<a id="sym-906382"></a>

## FStormSyncImportFilesTask::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/Private/Tasks/StormSyncImportFilesTask.h, строка 17 · prototype

```
void FStormSyncImportFilesTask::Run()
```

[Разбор связанной реализации](symbols-0907.md#sym-906380)

<a id="sym-906383"></a>

## GetExpectedDependenciesForAsset

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 54 · function

```
TArray<FName> GetExpectedDependenciesForAsset(const FName PackageName)
```

AST · строки 54–64

```
56 Объявляет — const TArray<FName>* ExpectedDependenciesPtr = ExpectedPackages.Find(PackageName);
57 Если (!ExpectedDependenciesPtr)
59   Вызывает AddError(FString::Printf(TEXT("Unable to get expected list of dependencies (test suite internals)")))
60   Возвращает {}
63 Возвращает *ExpectedDependenciesPtr
```

<a id="sym-906384"></a>

## TestArrayEqual

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 67 · function

```
bool TestArrayEqual(const TArray<FName> & Actual,const TArray<FName> & Expected)
```

AST · строки 67–90

```
69 Объявляет — const int32 ArrayANum = Actual.Num();
70 Если (!TestEqual(TEXT("Both arrays have same number of Elements"), ArrayANum, Expected.Num()))
72   Возвращает false
75 Цикл — for (int32 Index = 0; Index < ArrayANum; ++Index)
77   Если (!TestTrue(TEXT("Expected array invalid index"), Expected.IsValidIndex(Index)))
79     Возвращает false
82   Если (!TestEqual(TEXT("Both arrays have same inner elements ()"), Actual[Index], Expected[Index]))
84     Вызывает AddError(FString::Printf(TEXT("TestArrayEqual Actual: %s, Expected: %s"), *Actual[Index].ToString(), *Expected[Index].ToString()))
85     Возвращает false
89 Возвращает true
```

<a id="sym-906385"></a>

## TestEqualFileDependencies

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 93 · function

```
bool TestEqualFileDependencies(const TArray<FStormSyncFileDependency> & ActualDependencies,const TArray<FName> & ExpectedDependencies)
```

AST · строки 93–117

```
95 Если (!TestEqual(TEXT("Expected number of file dependencies"), ActualDependencies.Num(), ExpectedDependencies.Num()))
97   Возвращает false
100 Цикл — for (int32 Index = 0; Index < ActualDependencies.Num(); ++Index)
102   Если (!TestTrue(TEXT("Expected array invalid index"), ExpectedDependencies.IsValidIndex(Index)))
104     Возвращает false
107   Объявляет — FStormSyncFileDependency Dependency = ActualDependencies[Index];
109   Если (!TestEqual(TEXT("Both arrays have same inner elements ()"), Dependency.PackageName, ExpectedDependencies[Index]))
111     Вызывает AddError(FString::Printf(TEXT("TestArrayEqual Actual: %s, Expected: %s"), *Dependency.PackageName.ToString(), *ExpectedDependencies[Index].ToString()))
112     Возвращает false
116 Возвращает true
```

<a id="sym-906386"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 119 · function

```
END_DEFINE_SPEC(FStormSyncCoreSpec)
```

Границы Ctags · строки 119–754

```
124 Вызывает BeforeEach([this]() { // Since we rely on fixture files within /StormSync/Fixtures, make sure we allow export of non /Game content // or else, dependencies outside of /Game content will not be considered, thus failing the tests below UStormSyncCoreSettings* Settings = GetMutableDefault<UStormSyncCoreSettings>(); check(Settings); bPrevExportOnlyGameContent = Settings->bExportOnlyGameContent; Settings->bExportOnlyGameContent= false; })
136 Вызывает Describe(TEXT("FStormSyncCoreUtils::GetAssetData"), [this]() { TArray<FName> FixturePackageNames; ExpectedPackages.GetKeys(FixturePackageNames); for (FName FixturePackageName : FixturePackageNames) { It(FString::Printf(TEXT("should return list of dependencies (%s)"), *FixturePackageName.ToString()), [this, FixturePackageName]() { TArray<FName> Dependencies; TArray<FAssetData> Assets; const bool bResult = FStormSyncCoreUtils::GetAssetData(FixturePackageName.ToString(), Assets, Dependencies); TestTrue(TEXT("GetAssetData result is true"), bResult); const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName); TestEqual(TEXT("Expected number of file dependencies"), Dependencies.Num(), ExpectedDependencies.Num()); // GetAssetData does not sort list of dependencies, GetDependenciesForPackages does Dependencies.Sort(FNameLexicalLess()); AddInfo(FString::Printf(TEXT("\t Dependencies: %d (Expected: %d)"), Dependencies.Num(), ExpectedDependencies.Num())); for (const FName& Dependency : Dependencies) { AddInfo(FString::Printf(TEXT("\t Dependency: %s"), *Dependency.ToString())); } TestArrayEqual(Dependencies, ExpectedDependencies); }); } })
167 Вызывает Describe(TEXT("FStormSyncCoreUtils::GetDependenciesForPackages"), [this]() { It(TEXT("should fail if entries input is empty"), [this]() { FText ErrorText; const TArray<FName> Entries; TArray<FName> FilesToAdd; const bool bResult = FStormSyncCoreUtils::GetDependenciesForPackages(Entries, FilesToAdd, ErrorText); TestFalse(TEXT("GetDependenciesForPackages result is false"), bResult); TestTrue(TEXT("Expected number of file dependncies"), FilesToAdd.IsEmpty()); // Might be better to not test against error text equality. Checking not empty might be enough. TestEqual(TEXT("GetDependenciesForPackages ErrorText is the expected one"), ErrorText.ToString(), TEXT("Provided PackageNames array is empty.")); }); It(TEXT("should fail if one entry is not a valid package name"), [this]() { FText ErrorText; TArray<FName> FilesToAdd; TArray<FName> Entries; Entries.Add(FName(*InvalidWidgetFixturePath)); const bool bResult = FStormSyncCoreUtils::GetDependenciesForPackages(Entries, FilesToAdd, ErrorText); TestFalse(TEXT("GetDependenciesForPackages result is false"), bResult); TestTrue(TEXT("Expected number of file dependencies"), FilesToAdd.IsEmpty()); // Might be better to not test against error text equality. Checking not empty might be enough. TestEqual( TEXT("GetDependenciesForPackages ErrorText is the expected one"), ErrorText.ToString(), TEXT("/StormSync/Fixtures/Invalid does not exist on disk.") ); }); TArray<FName> FixturePackageNames; ExpectedPackages.GetKeys(FixturePackageNames); for (FName FixturePackageName : FixturePackageNames) { It(FString::Printf(TEXT("should return list of dependencies (%s)"), *FixturePackageName.ToString()), [this, FixturePackageName]() { FText ErrorText; TArray<FName> FilesToAdd; TArray<FName> Entries; Entries.Add(FixturePackageName); const bool bResult = FStormSyncCoreUtils::GetDependenciesForPackages(Entries, FilesToAdd, ErrorText); TestTrue(TEXT("GetDependenciesForPackages result is true"), bResult); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName); TestEqual(TEXT("Expected number of file dependencies"), FilesToAdd.Num(), ExpectedDependencies.Num()); TestArrayEqual(FilesToAdd, ExpectedDependencies); }); } })
225 Вызывает Describe(TEXT("FStormSyncCoreUtils::GetAvaFileDependenciesForPackages"), [this] { It(TEXT("should fail if entries input is empty"), [this]() { FText ErrorText; const TArray<FName> Entries; TArray<FStormSyncFileDependency> FileDependencies; const bool bResult = FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(Entries, FileDependencies, ErrorText); TestFalse(TEXT("GetAvaFileDependenciesForPackages result is false"), bResult); TestTrue(TEXT("Expected number of file dependencies"), FileDependencies.IsEmpty()); // Might be better to not test against error text equality. Checking not empty might be enough. TestEqual(TEXT("GetAvaFileDependenciesForPackages ErrorText is the expected one"), ErrorText.ToString(), TEXT("Provided PackageNames array is empty.")); }); It(TEXT("should fail if one entry is not a valid package name"), [this]() { FText ErrorText; TArray<FName> Entries; Entries.Add(FName(*InvalidWidgetFixturePath)); TArray<FStormSyncFileDependency> FileDependencies; const bool bResult = FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(Entries, FileDependencies, ErrorText); TestFalse(TEXT("GetAvaFileDependenciesForPackages result is false"), bResult); TestTrue(TEXT("Expected number of file dependencies"), FileDependencies.IsEmpty()); // Might be better to not test against error text equality. Checking not empty might be enough. TestEqual( TEXT("GetAvaFileDependenciesForPackages ErrorText is the expected one"), ErrorText.ToString(), TEXT("/StormSync/Fixtures/Invalid does not exist on disk.") ); }); TArray<FName> FixturePackageNames; ExpectedPackages.GetKeys(FixturePackageNames); for (FName FixturePackageName : FixturePackageNames) { It(FString::Printf(TEXT("should return list of dependencies (%s)"), *FixturePackageName.ToString()), [this, FixturePackageName]() { FText ErrorText; TArray<FName> Entries; Entries.Add(FixturePackageName); TArray<FStormSyncFileDependency> FileDependencies; const bool bResult = FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(Entries, FileDependencies, ErrorText); TestTrue(TEXT("GetDependenciesForPackages result is true"), bResult); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName); TestEqual(TEXT("Expected number of file dependencies"), FileDependencies.Num(), ExpectedDependencies.Num()); // Check against expected package names TestEqualFileDependencies(FileDependencies, ExpectedDependencies); for (FStormSyncFileDependency& ActualDependency : FileDependencies) { AddInfo(FString::Printf(TEXT("FileDependency - %s"), *ActualDependency.ToString())); FName PackageName = ActualDependency.PackageName; FStormSyncFileDependency ExpectedDependency; ExpectedDependency.PackageName = PackageName; FString PackageFilepath; if (!FPackageName::DoesPackageExist(PackageName.ToString(), &PackageFilepath)) { AddError(FString::Printf(TEXT("Attempting to read file with \"%s\" which is not a file."), *PackageName.ToString())); return; } const TUniquePtr<FArchive> FileHandle(IFileManager::Get().CreateFileReader(*PackageFilepath)); if (!FileHandle.IsValid()) { AddError(FString::Printf(TEXT("Invalid file handle \"%s\""), *PackageFilepath)); return; } ExpectedDependency.FileSize = FileHandle->TotalSize(); ExpectedDependency.Timestamp = IFileManager::Get().GetTimeStamp(*PackageFilepath).ToUnixTimestamp(); // Note: Consider another hashing algorithm (as per Matt's suggestion) FMD5Hash FileHash = FMD5Hash::HashFile(*PackageFilepath); ExpectedDependency.FileHash = LexToString(FileHash); AddInfo(FString::Printf(TEXT("ExpectedDependency - %s"), *ExpectedDependency.ToString())); TestEqual(TEXT("Package Name is correct"), ActualDependency.PackageName, ExpectedDependency.PackageName); TestEqual(TEXT("FileSize is correct"), ActualDependency.FileSize, ExpectedDependency.FileSize); TestEqual(TEXT("Timestamp is correct"), ActualDependency.Timestamp, ExpectedDependency.Timestamp); TestEqual(TEXT("FileHash is correct"), ActualDependency.FileHash, ExpectedDependency.FileHash); // Close the file FileHandle->Close(); } }); } })
325 Вызывает Describe(TEXT("FStormSyncCoreUtils::CreatePakBufferWithDependencies"), [this] { It(TEXT("should fail if entries input is empty"), [this]() { FText ErrorText; FStormSyncBuffer PakBuffer; FMemoryWriter64 PakArchiveWriter(PakBuffer); const TArray<FName> PackageNames; const bool bResult = FStormSyncCoreUtils::CreatePakBufferWithDependencies(PackageNames, PakArchiveWriter, ErrorText); TestFalse(TEXT("CreatePakBufferWithDependencies result is false"), bResult); TestEqual(TEXT("CreatePakBufferWithDependencies ErrorText is the expected one"), ErrorText.ToString(), TEXT("Provided PackageNames array is empty.")); TestEqual(TEXT("CreatePakBufferWithDependencies PakBuffer remains empty"), PakBuffer.Num(), static_cast<int64>(0)); }); TArray<FName> FixturePackageNames; ExpectedPackages.GetKeys(FixturePackageNames); for (FName FixturePackageName : FixturePackageNames) { It(FString::Printf(TEXT("should create package descriptor (%s)"), *FixturePackageName.ToString()), [this, FixturePackageName]() { FText ErrorText; FStormSyncBuffer PakBuffer; FMemoryWriter64 PakArchiveWriter(PakBuffer); TArray<FName> PackageNames; PackageNames.Add(FixturePackageName); FStormSyncPackageDescriptor PackageDescriptor; PackageDescriptor.Name = TEXT("TestPak"); PackageDescriptor.Description = TEXT("Example description"); const FStormSyncCoreUtils::FOnFileAdded Delegate = FStormSyncCoreUtils::FOnFileAdded::CreateLambda([&PackageDescriptor](const FStormSyncFileDependency& FileDependency) { PackageDescriptor.Dependencies.Add(FileDependency); }); const bool bResult = FStormSyncCoreUtils::CreatePakBufferWithDependencies(PackageNames, PakArchiveWriter, ErrorText, Delegate); TestTrue(TEXT("CreatePakBufferWithDependencies result is true"), bResult); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestEqual(TEXT("Package descriptor name is correct"), PackageDescriptor.Name, TEXT("TestPak")); TestEqual(TEXT("Package descriptor version is correct"), PackageDescriptor.Version, TEXT("1.0.0")); TestEqual(TEXT("Package descriptor description is correct"), PackageDescriptor.Description, TEXT("Example description")); TestEqual(TEXT("Package descriptor author is correct"), PackageDescriptor.Author, FPlatformProcess::UserName()); TestTrue(TEXT("Pak buffer is non empty"), !PakBuffer.IsEmpty()); const TArray<FStormSyncFileDependency> Dependencies = PackageDescriptor.Dependencies; const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName); TestEqual(TEXT("Expected number of file dependencies"), Dependencies.Num(), ExpectedDependencies.Num()); TestEqualFileDependencies(Dependencies, ExpectedDependencies); }); } })
386 Вызывает Describe(TEXT("FStormSyncCoreUtils::CreatePakBuffer"), [this] { It(TEXT("should fail if entries input is empty"), [this]() { FText ErrorText; const TArray<FName> PackageNames; FStormSyncBuffer PakBuffer; FMemoryWriter64 PakArchiveWriter(PakBuffer); const bool bResult = FStormSyncCoreUtils::CreatePakBuffer(PackageNames, PakArchiveWriter, ErrorText); TestFalse(TEXT("CreatePakBuffer result is false"), bResult); TestEqual(TEXT("CreatePakBuffer ErrorText is the expected one"), ErrorText.ToString(), TEXT("Provided PackageNames array is empty.")); }); TArray<FName> FixturePackageNames; ExpectedPackages.GetKeys(FixturePackageNames); for (FName FixturePackageName : FixturePackageNames) { It(FString::Printf(TEXT("should create pak buffer (%s)"), *FixturePackageName.ToString()), [this, FixturePackageName]() { const FString AvaPackageName = TEXT("TestPak"); FText ErrorText; TArray<FName> PackageNames; PackageNames.Add(FixturePackageName); TArray<FName> PackageDependencies; if (!FStormSyncCoreUtils::GetDependenciesForPackages(PackageNames, PackageDependencies, ErrorText)) { AddError(FString::Printf(TEXT("GetDependenciesForPackages Error: %s"), *ErrorText.ToString())); return; } FStormSyncBuffer PakBuffer; FMemoryWriter64 PakArchiveWriter(PakBuffer); TArray<FStormSyncFileDependency> SuccessfullyPackedFiles; const FStormSyncCoreUtils::FOnFileAdded Delegate = FStormSyncCoreUtils::FOnFileAdded::CreateLambda([&SuccessfullyPackedFiles](const FStormSyncFileDependency& FileDependency) { SuccessfullyPackedFiles.Add(FileDependency); }); const bool bResult = FStormSyncCoreUtils::CreatePakBuffer(PackageDependencies, PakArchiveWriter, ErrorText, Delegate); TestTrue(TEXT("CreatePakBufferWithDependencies result is true"), bResult); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestTrue(TEXT("Pak buffer is non empty"), !PakBuffer.IsEmpty()); const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName); TestEqual(TEXT("Expected number of file dependencies"), SuccessfullyPackedFiles.Num(), ExpectedDependencies.Num()); TestEqualFileDependencies(SuccessfullyPackedFiles, ExpectedDependencies); }); } })
446 Вызывает Describe(TEXT("FStormSyncCoreUtils::ExtractPakBuffer"), [this] { TArray<FName> FixturePackageNames; ExpectedPackages.GetKeys(FixturePackageNames); for (FName FixturePackageName : FixturePackageNames) { It(FString::Printf(TEXT("should extract package descriptor (%s)"), *FixturePackageName.ToString()), [this, FixturePackageName]() { FText ErrorText; FStormSyncBuffer PakBuffer; FMemoryWriter64 PakArchiveWriter(PakBuffer); TArray<FName> PackageNames; PackageNames.Add(FixturePackageName); FStormSyncPackageDescriptor PackageDescriptor; PackageDescriptor.Name = TEXT("TestPak"); const FStormSyncCoreUtils::FOnFileAdded Delegate = FStormSyncCoreUtils::FOnFileAdded::CreateLambda([&PackageDescriptor](const FStormSyncFileDependency& FileDependency) { PackageDescriptor.Dependencies.Add(FileDependency); }); if (!FStormSyncCoreUtils::CreatePakBufferWithDependencies(PackageNames, PakArchiveWriter, ErrorText, Delegate)) { AddError(FString::Printf(TEXT("CreatePakBufferWithDependencies Error: %s"), *ErrorText.ToString())); return; } TArray<FText> Errors; TMap<FString, FString> SuccessfullyExtractedPackages; FStormSyncCoreExtractArgs ExtractArgs; ExtractArgs.OnPakPreExtract.BindLambda([this](const int32 FileCount) { AddInfo(FString::Printf(TEXT("\tOnPakPreExtract %d"), FileCount)); }); ExtractArgs.OnPakPostExtract.BindLambda([this](const int32 FileCount) { AddInfo(FString::Printf(TEXT("\tOnPakPostExtract %d"), FileCount)); }); ExtractArgs.OnFileExtract.BindLambda([this, &SuccessfullyExtractedPackages](const FStormSyncFileDependency& FileDependency, const FString DestFilepath, const FStormSyncBufferPtr& FileBuffer) { AddInfo(FString::Printf(TEXT("\tOnFileExtract"))); AddInfo(FString::Printf(TEXT("\t\tPackageName: %s"), *FileDependency.PackageName.ToString())); AddInfo(FString::Printf(TEXT("\t\tDestFilepath: %s"), *DestFilepath)); AddInfo(FString::Printf(TEXT("\t\tFileSize: %lld"), FileDependency.FileSize)); AddInfo(FString::Printf(TEXT("\t\tFileBuffer valid: %s"), FileBuffer.IsValid() ? TEXT("valid") : TEXT("invalid"))); if (FileBuffer.IsValid()) { AddInfo(FString::Printf(TEXT("\t\tFileBuffer size: %lld"), FileBuffer->Num())); } SuccessfullyExtractedPackages.Add(FileDependency.PackageName.ToString(), DestFilepath); }); FMemoryReaderView PakArchiveReader(PakBuffer); const bool bResult = FStormSyncCoreUtils::ExtractPakBuffer(PakArchiveReader, ExtractArgs, Errors); TestTrue(TEXT("ExtractPakBuffer result is true"), bResult); TestEqual(TEXT("ExtractPakBuffer SuccessfullyExtractedPackages number is equal to the original file numbers"), SuccessfullyExtractedPackages.Num(), PackageDescriptor.Dependencies.Num()); TestTrue(TEXT("ExtractPakBuffer errors is empty"), Errors.IsEmpty()); for (auto Entry : SuccessfullyExtractedPackages) { FName PackageName = FName(*Entry.Key); FString DestFilepath = Entry.Value; FStormSyncFileDependency* FileDependency = PackageDescriptor.Dependencies.FindByPredicate([PackageName](const FStormSyncFileDependency& Item) { return Item.PackageName == PackageName; }); if (!TestTrue(TEXT("Found expected file dependency in SuccessfullyExtractedPackages"), FileDependency != nullptr)) { AddError(FString::Printf(TEXT("Wasn't able to get %s from original list of file dependencies"), *PackageName.ToString())); } else { FText FailReason; FString ExpectedDestFilepath = FileDependency->GetDestFilepath(FileDependency->PackageName, FailReason) + TEXT(".uasset"); TestEqual(TEXT("Destination filepath is correct"), DestFilepath, ExpectedDestFilepath); } } }); } })
536 Вызывает Describe(TEXT("FStormSyncCoreUtils::GetHumanReadableByteSize"), [this] { It(TEXT("should return human readable size"), [this] { TestEqual(TEXT("Size 1500"), FStormSyncCoreUtils::GetHumanReadableByteSize(1500), TEXT("1.46 KB")); TestEqual(TEXT("Size 1.00 GB"), FStormSyncCoreUtils::GetHumanReadableByteSize(1024 * 1024 * 1024), TEXT("1.00 GB")); TestEqual(TEXT("Size 1892830"), FStormSyncCoreUtils::GetHumanReadableByteSize(1892830), TEXT("1.80 MB")); TestEqual(TEXT("Size 424592198"), FStormSyncCoreUtils::GetHumanReadableByteSize(424592198), TEXT("404.92 MB")); }); })
548 Вызывает Describe(TEXT("FStormSyncCoreUtils::GetSyncFileModifiers"), [this] { BeforeEach([this] { FText ErrorText; // This is our base list of files with initial state TArray<FStormSyncFileDependency> LocalFileDependencies; if (!FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(FilesList, LocalFileDependencies, ErrorText)) { AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies for file list"))); return; } CachedFileDependencies = MoveTemp(LocalFileDependencies); for (const FStormSyncFileDependency& FileDependency : CachedFileDependencies) { AddInfo(FString::Printf(TEXT("CachedFileDependency: %s"), *FileDependency.ToString())); } }); It(TEXT("should return no modifications if both list of files are the same state"), [this] { if (CachedFileDependencies.IsEmpty()) { AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies"))); return; } // Since we're diffing against local files, we expect no diff between the two
			const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, CachedFileDependencies);
			TestTrue(TEXT("ModifierInfos is empty"), ModifierInfos.IsEmpty());
		});

		It(TEXT("should return some modifications if both list of files have different states"), [this]
		{
			if (CachedFileDependencies.IsEmpty())
			{
				AddError(FString::Printf(TEXT("Wasn't able to compute file dependencies")));
				return;
			}

			// TODO: Ensure asset registry is up to date.
			//
			// This is not necessary running tests in editor via Session Frontend, but it appears asset registry is not in the same state
			// when tests are run from command line. Currently test is failing because GetAvaFileDependenciesForPackages fails to load inner
			// dependencies when run from command line
			//
			// For now, skip the test in this case.
			if (CachedFileDependencies.Num() <= 1)
			{
				AddWarning(TEXT("Wasn't able to compute file depdencies (AssetRegistry not up to date when run from CLI)"));
				return;
			}

			TArray<FStormSyncFileDependency> DiffingFileDependencies;
			DiffingFileDependencies.Append(CachedFileDependencies);
			
			FStormSyncFileDependency& TopLvlFile = DiffingFileDependencies[0];
			FStormSyncFileDependency& FirstFile = DiffingFileDependencies[1];

			// Slightly change file size to mark it dirty
			TopLvlFile.FileSize += 1;

			// Slightly change file hash to mark it dirty
			FirstFile.FileHash += TEXT("__dirty");

			// We expect two modifications with overwrite modifier operation
			const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, DiffingFileDependencies);
			TestEqual(TEXT("ModifierInfos ..."), ModifierInfos.Num(), 2);

			if (!ModifierInfos.IsValidIndex(0) || !ModifierInfos.IsValidIndex(1))
			{
				AddError(FString::Printf(TEXT("ModifierInfos invalid indexes, most likely empty")));
				return;
			}

			const FStormSyncFileModifierInfo FirstModifier = ModifierInfos[0];
			const FStormSyncFileModifierInfo SecondModifier = ModifierInfos[1];

			TestEqual(TEXT("ModifierInfos FirstModifier Op"), FirstModifier.ModifierOperation, EStormSyncModifierOperation::Overwrite);
			TestEqual(TEXT("ModifierInfos SecondModifier Op"), SecondModifier.ModifierOperation, EStormSyncModifierOperation::Overwrite);
		});

		It(TEXT("should return addition modification is a file is missing"), [this]
		{
			if (CachedFileDependencies.IsEmpty())
			{
				AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies")));
				return;
			}

			TArray<FStormSyncFileDependency> DiffingFileDependencies;
			DiffingFileDependencies.Append(CachedFileDependencies);

			const FString DummyFile = TEXT("/StormSync/Fixtures/Test_Layout/WB_Dummy");

			FStormSyncFileDependency DummyDependency;
			DummyDependency.PackageName = FName(*DummyFile);
			DiffingFileDependencies.Add(DummyDependency);

			// We expect one modification with addition modifier operation
			const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, DiffingFileDependencies);
			TestEqual(TEXT("ModifierInfos ..."), ModifierInfos.Num(), 1);

			if (!ModifierInfos.IsValidIndex(0))
			{
				AddError(FString::Printf(TEXT("ModifierInfos invalid indexes, most likely empty")));
				return;
			}

			const FStormSyncFileModifierInfo FirstModifier = ModifierInfos[0];
			TestEqual(TEXT("ModifierInfos FirstModifier Op"), FirstModifier.ModifierOperation, EStormSyncModifierOperation::Addition);
			TestEqual(TEXT("ModifierInfos FirstModifier File"), FirstModifier.FileDependency.PackageName.ToString(), DummyFile);
		});

		Describe(TEXT("should return addition modification if top lvl file is missing"), [this]
		{
			BeforeEach([this]
			{
				const FStormSyncFileDependency TopLvlFile = CachedFileDependencies[0];

				FString PackageFilepath;
				if (!FPackageName::DoesPackageExist(TopLvlFile.PackageName.ToString(), &PackageFilepath))
				{
					AddError(FString::Printf(TEXT("Wasn't able to compute package path for %s"), *TopLvlFile.PackageName.ToString()));
					return;
				}

				// Create a backup to be able to restore it on tear down
				BackupFilePath = PackageFilepath + TEXT(".backup");
				if (IFileManager::Get().Copy(*BackupFilePath, *PackageFilepath) != COPY_OK)
				{
					AddError(FString::Printf(TEXT("Wasn't able to copy file %s to %s"), *PackageFilepath, *BackupFilePath));
					return;
				}

				// Temporary remove top lvl file
				if (!IFileManager::Get().Delete(*PackageFilepath, false, true, false))
				{
					AddError(FString::Printf(TEXT("Wasn't able to delete file %s"), *PackageFilepath));
				}
			});

			It(TEXT("should return addition modification if top lvl file is missing"), [this]
			{
				// This is the use case that wasn't covered properly by previous implementation if (CachedFileDependencies.IsEmpty()) { AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies"))); return; } const FStormSyncFileDependency TopLvlFile = CachedFileDependencies[0]; // We'll get a warning about missing file we just deleted in BeforeEach
				AddExpectedError(FString::Printf(TEXT("GetAssetData failed to load assets for %s"), *TopLvlFile.PackageName.ToString()));

				// We expect one modification with addition modifier operation
				const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, CachedFileDependencies);
				TestEqual(TEXT("ModifierInfos ..."), ModifierInfos.Num(), 1);

				if (!ModifierInfos.IsValidIndex(0))
				{
					AddError(FString::Printf(TEXT("ModifierInfos invalid indexes, most likely empty")));
					return;
				}

				const FStormSyncFileModifierInfo FirstModifier = ModifierInfos[0];
				AddInfo(FString::Printf(TEXT("Got modifier: %s"), *FirstModifier.ToString()));
				TestEqual(TEXT("ModifierInfos FirstModifier Op"), FirstModifier.ModifierOperation, EStormSyncModifierOperation::Addition);
				TestEqual(TEXT("ModifierInfos FirstModifier File"), FirstModifier.FileDependency.PackageName, TopLvlFile.PackageName);
			});

			AfterEach([this]
			{
				FString PackageFilePath = BackupFilePath;
				PackageFilePath.RemoveFromEnd(TEXT(".backup"));

				if (IFileManager::Get().Copy(*PackageFilePath, *BackupFilePath, true, true) != COPY_OK)
				{
					AddError(FString::Printf(TEXT("Wasn't able to copy file %s to %s"), *BackupFilePath, *PackageFilePath));
					return;
				}

				// Remove backup file
				if (!IFileManager::Get().Delete(*BackupFilePath, false, true, false))
				{
					AddError(FString::Printf(TEXT("Wasn't able to delete file %s"), *BackupFilePath)); } }); }); AfterEach([this] { CachedFileDependencies.Empty(); }); })
747 Вызывает AfterEach([this]() { UStormSyncCoreSettings* Settings = GetMutableDefault<UStormSyncCoreSettings>(); check(Settings); Settings->bExportOnlyGameContent = bPrevExportOnlyGameContent; })
```

<a id="sym-906387"></a>

## END_DEFINE_SPEC::__anon5683ad170102

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 125 · function

```
END_DEFINE_SPEC::__anon5683ad170102()
```

Лямбда AST · строки 125–134

```
124 Захват лямбды — [this]
129 Объявляет — UStormSyncCoreSettings* Settings = GetMutableDefault<UStormSyncCoreSettings>();
130 Вызывает check(Settings)
132 Записывает в bPrevExportOnlyGameContent значение Settings->bExportOnlyGameContent
133 Записывает в Settings->bExportOnlyGameContent значение false
```

<a id="sym-906388"></a>

## END_DEFINE_SPEC::__anon5683ad170202

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 137 · function

```
END_DEFINE_SPEC::__anon5683ad170202()
```

Лямбда AST · строки 137–165

```
136 Захват лямбды — [this]
138 Объявляет — TArray<FName> FixturePackageNames;
139 Вызывает ExpectedPackages.GetKeys(FixturePackageNames)
141 Перебор — for (FName FixturePackageName : FixturePackageNames)
143   Вызывает It(FString::Printf(TEXT("should return list of dependencies (%s)"), *FixturePackageName.ToString()), [this, FixturePackageName]() { TArray<FName> Dependencies; TArray<FAssetData> Assets; const bool bResult = FStormSyncCoreUtils::GetAssetData(FixturePackageName.ToString(), Assets, Dependencies); TestTrue(TEXT("GetAssetData result is true"), bResult); const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName); TestEqual(TEXT("Expected number of file dependencies"), Dependencies.Num(), ExpectedDependencies.Num()); // GetAssetData does not sort list of dependencies, GetDependenciesForPackages does Dependencies.Sort(FNameLexicalLess()); AddInfo(FString::Printf(TEXT("\t Dependencies: %d (Expected: %d)"), Dependencies.Num(), ExpectedDependencies.Num())); for (const FName& Dependency : Dependencies) { AddInfo(FString::Printf(TEXT("\t Dependency: %s"), *Dependency.ToString())); } TestArrayEqual(Dependencies, ExpectedDependencies); })
```

<a id="sym-906389"></a>

## END_DEFINE_SPEC::__anon5683ad170202::__anon5683ad170302

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 144 · function

```
END_DEFINE_SPEC::__anon5683ad170202::__anon5683ad170302()
```

Лямбда AST · строки 144–163

```
143 Захват лямбды — [this, FixturePackageName]
145 Объявляет — TArray<FName> Dependencies;
146 Объявляет — TArray<FAssetData> Assets;
147 Объявляет — const bool bResult = FStormSyncCoreUtils::GetAssetData(FixturePackageName.ToString(), Assets, Dependencies);
148 Вызывает TestTrue(TEXT("GetAssetData result is true"), bResult)
150 Объявляет — const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName);
151 Вызывает TestEqual(TEXT("Expected number of file dependencies"), Dependencies.Num(), ExpectedDependencies.Num())
154 Вызывает Dependencies.Sort(FNameLexicalLess())
156 Вызывает AddInfo(FString::Printf(TEXT("\t Dependencies: %d (Expected: %d)"), Dependencies.Num(), ExpectedDependencies.Num()))
157 Перебор — for (const FName& Dependency : Dependencies)
159   Вызывает AddInfo(FString::Printf(TEXT("\t Dependency: %s"), *Dependency.ToString()))
162 Вызывает TestArrayEqual(Dependencies, ExpectedDependencies)
```

<a id="sym-906390"></a>

## END_DEFINE_SPEC::__anon5683ad170402

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 168 · function

```
END_DEFINE_SPEC::__anon5683ad170402()
```

Лямбда AST · строки 168–223

```
167 Захват лямбды — [this]
169 Вызывает It(TEXT("should fail if entries input is empty"), [this]() { FText ErrorText; const TArray<FName> Entries; TArray<FName> FilesToAdd; const bool bResult = FStormSyncCoreUtils::GetDependenciesForPackages(Entries, FilesToAdd, ErrorText); TestFalse(TEXT("GetDependenciesForPackages result is false"), bResult); TestTrue(TEXT("Expected number of file dependncies"), FilesToAdd.IsEmpty()); // Might be better to not test against error text equality. Checking not empty might be enough. TestEqual(TEXT("GetDependenciesForPackages ErrorText is the expected one"), ErrorText.ToString(), TEXT("Provided PackageNames array is empty.")); })
182 Вызывает It(TEXT("should fail if one entry is not a valid package name"), [this]() { FText ErrorText; TArray<FName> FilesToAdd; TArray<FName> Entries; Entries.Add(FName(*InvalidWidgetFixturePath)); const bool bResult = FStormSyncCoreUtils::GetDependenciesForPackages(Entries, FilesToAdd, ErrorText); TestFalse(TEXT("GetDependenciesForPackages result is false"), bResult); TestTrue(TEXT("Expected number of file dependencies"), FilesToAdd.IsEmpty()); // Might be better to not test against error text equality. Checking not empty might be enough. TestEqual( TEXT("GetDependenciesForPackages ErrorText is the expected one"), ErrorText.ToString(), TEXT("/StormSync/Fixtures/Invalid does not exist on disk.") ); })
201 Объявляет — TArray<FName> FixturePackageNames;
202 Вызывает ExpectedPackages.GetKeys(FixturePackageNames)
204 Перебор — for (FName FixturePackageName : FixturePackageNames)
206   Вызывает It(FString::Printf(TEXT("should return list of dependencies (%s)"), *FixturePackageName.ToString()), [this, FixturePackageName]() { FText ErrorText; TArray<FName> FilesToAdd; TArray<FName> Entries; Entries.Add(FixturePackageName); const bool bResult = FStormSyncCoreUtils::GetDependenciesForPackages(Entries, FilesToAdd, ErrorText); TestTrue(TEXT("GetDependenciesForPackages result is true"), bResult); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName); TestEqual(TEXT("Expected number of file dependencies"), FilesToAdd.Num(), ExpectedDependencies.Num()); TestArrayEqual(FilesToAdd, ExpectedDependencies); })
```

<a id="sym-906391"></a>

## END_DEFINE_SPEC::__anon5683ad170402::__anon5683ad170502

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 170 · function

```
END_DEFINE_SPEC::__anon5683ad170402::__anon5683ad170502()
```

Лямбда AST · строки 170–180

```
169 Захват лямбды — [this]
171 Объявляет — FText ErrorText;
172 Объявляет — const TArray<FName> Entries;
173 Объявляет — TArray<FName> FilesToAdd;
175 Объявляет — const bool bResult = FStormSyncCoreUtils::GetDependenciesForPackages(Entries, FilesToAdd, ErrorText);
176 Вызывает TestFalse(TEXT("GetDependenciesForPackages result is false"), bResult)
177 Вызывает TestTrue(TEXT("Expected number of file dependncies"), FilesToAdd.IsEmpty())
179 Вызывает TestEqual(TEXT("GetDependenciesForPackages ErrorText is the expected one"), ErrorText.ToString(), TEXT("Provided PackageNames array is empty."))
```

<a id="sym-906392"></a>

## END_DEFINE_SPEC::__anon5683ad170402::__anon5683ad170602

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 183 · function

```
END_DEFINE_SPEC::__anon5683ad170402::__anon5683ad170602()
```

Лямбда AST · строки 183–199

```
182 Захват лямбды — [this]
184 Объявляет — FText ErrorText;
185 Объявляет — TArray<FName> FilesToAdd;
187 Объявляет — TArray<FName> Entries;
188 Вызывает Entries.Add(FName(*InvalidWidgetFixturePath))
190 Объявляет — const bool bResult = FStormSyncCoreUtils::GetDependenciesForPackages(Entries, FilesToAdd, ErrorText);
191 Вызывает TestFalse(TEXT("GetDependenciesForPackages result is false"), bResult)
192 Вызывает TestTrue(TEXT("Expected number of file dependencies"), FilesToAdd.IsEmpty())
194 Вызывает TestEqual( TEXT("GetDependenciesForPackages ErrorText is the expected one"), ErrorText.ToString(), TEXT("/StormSync/Fixtures/Invalid does not exist on disk.") )
```

<a id="sym-906393"></a>

## END_DEFINE_SPEC::__anon5683ad170402::__anon5683ad170702

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 207 · function

```
END_DEFINE_SPEC::__anon5683ad170402::__anon5683ad170702()
```

Лямбда AST · строки 207–221

```
206 Захват лямбды — [this, FixturePackageName]
208 Объявляет — FText ErrorText;
209 Объявляет — TArray<FName> FilesToAdd;
211 Объявляет — TArray<FName> Entries;
212 Вызывает Entries.Add(FixturePackageName)
214 Объявляет — const bool bResult = FStormSyncCoreUtils::GetDependenciesForPackages(Entries, FilesToAdd, ErrorText);
215 Вызывает TestTrue(TEXT("GetDependenciesForPackages result is true"), bResult)
216 Вызывает TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty())
218 Объявляет — const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName);
219 Вызывает TestEqual(TEXT("Expected number of file dependencies"), FilesToAdd.Num(), ExpectedDependencies.Num())
220 Вызывает TestArrayEqual(FilesToAdd, ExpectedDependencies)
```

<a id="sym-906394"></a>

## END_DEFINE_SPEC::__anon5683ad170802

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 226 · function

```
END_DEFINE_SPEC::__anon5683ad170802
```

Лямбда AST · строки 226–323

```
225 Захват лямбды — [this]
227 Вызывает It(TEXT("should fail if entries input is empty"), [this]() { FText ErrorText; const TArray<FName> Entries; TArray<FStormSyncFileDependency> FileDependencies; const bool bResult = FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(Entries, FileDependencies, ErrorText); TestFalse(TEXT("GetAvaFileDependenciesForPackages result is false"), bResult); TestTrue(TEXT("Expected number of file dependencies"), FileDependencies.IsEmpty()); // Might be better to not test against error text equality. Checking not empty might be enough. TestEqual(TEXT("GetAvaFileDependenciesForPackages ErrorText is the expected one"), ErrorText.ToString(), TEXT("Provided PackageNames array is empty.")); })
240 Вызывает It(TEXT("should fail if one entry is not a valid package name"), [this]() { FText ErrorText; TArray<FName> Entries; Entries.Add(FName(*InvalidWidgetFixturePath)); TArray<FStormSyncFileDependency> FileDependencies; const bool bResult = FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(Entries, FileDependencies, ErrorText); TestFalse(TEXT("GetAvaFileDependenciesForPackages result is false"), bResult); TestTrue(TEXT("Expected number of file dependencies"), FileDependencies.IsEmpty()); // Might be better to not test against error text equality. Checking not empty might be enough. TestEqual( TEXT("GetAvaFileDependenciesForPackages ErrorText is the expected one"), ErrorText.ToString(), TEXT("/StormSync/Fixtures/Invalid does not exist on disk.") ); })
259 Объявляет — TArray<FName> FixturePackageNames;
260 Вызывает ExpectedPackages.GetKeys(FixturePackageNames)
262 Перебор — for (FName FixturePackageName : FixturePackageNames)
264   Вызывает It(FString::Printf(TEXT("should return list of dependencies (%s)"), *FixturePackageName.ToString()), [this, FixturePackageName]() { FText ErrorText; TArray<FName> Entries; Entries.Add(FixturePackageName); TArray<FStormSyncFileDependency> FileDependencies; const bool bResult = FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(Entries, FileDependencies, ErrorText); TestTrue(TEXT("GetDependenciesForPackages result is true"), bResult); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName); TestEqual(TEXT("Expected number of file dependencies"), FileDependencies.Num(), ExpectedDependencies.Num()); // Check against expected package names TestEqualFileDependencies(FileDependencies, ExpectedDependencies); for (FStormSyncFileDependency& ActualDependency : FileDependencies) { AddInfo(FString::Printf(TEXT("FileDependency - %s"), *ActualDependency.ToString())); FName PackageName = ActualDependency.PackageName; FStormSyncFileDependency ExpectedDependency; ExpectedDependency.PackageName = PackageName; FString PackageFilepath; if (!FPackageName::DoesPackageExist(PackageName.ToString(), &PackageFilepath)) { AddError(FString::Printf(TEXT("Attempting to read file with \"%s\" which is not a file."), *PackageName.ToString())); return; } const TUniquePtr<FArchive> FileHandle(IFileManager::Get().CreateFileReader(*PackageFilepath)); if (!FileHandle.IsValid()) { AddError(FString::Printf(TEXT("Invalid file handle \"%s\""), *PackageFilepath)); return; } ExpectedDependency.FileSize = FileHandle->TotalSize(); ExpectedDependency.Timestamp = IFileManager::Get().GetTimeStamp(*PackageFilepath).ToUnixTimestamp(); // Note: Consider another hashing algorithm (as per Matt's suggestion) FMD5Hash FileHash = FMD5Hash::HashFile(*PackageFilepath); ExpectedDependency.FileHash = LexToString(FileHash); AddInfo(FString::Printf(TEXT("ExpectedDependency - %s"), *ExpectedDependency.ToString())); TestEqual(TEXT("Package Name is correct"), ActualDependency.PackageName, ExpectedDependency.PackageName); TestEqual(TEXT("FileSize is correct"), ActualDependency.FileSize, ExpectedDependency.FileSize); TestEqual(TEXT("Timestamp is correct"), ActualDependency.Timestamp, ExpectedDependency.Timestamp); TestEqual(TEXT("FileHash is correct"), ActualDependency.FileHash, ExpectedDependency.FileHash); // Close the file FileHandle->Close(); } })
```

<a id="sym-906395"></a>

## END_DEFINE_SPEC::__anon5683ad170802::__anon5683ad170902

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 228 · function

```
END_DEFINE_SPEC::__anon5683ad170802::__anon5683ad170902()
```

Лямбда AST · строки 228–238

```
227 Захват лямбды — [this]
229 Объявляет — FText ErrorText;
230 Объявляет — const TArray<FName> Entries;
232 Объявляет — TArray<FStormSyncFileDependency> FileDependencies;
233 Объявляет — const bool bResult = FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(Entries, FileDependencies, ErrorText);
234 Вызывает TestFalse(TEXT("GetAvaFileDependenciesForPackages result is false"), bResult)
235 Вызывает TestTrue(TEXT("Expected number of file dependencies"), FileDependencies.IsEmpty())
237 Вызывает TestEqual(TEXT("GetAvaFileDependenciesForPackages ErrorText is the expected one"), ErrorText.ToString(), TEXT("Provided PackageNames array is empty."))
```

<a id="sym-906396"></a>

## END_DEFINE_SPEC::__anon5683ad170802::__anon5683ad170a02

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 241 · function

```
END_DEFINE_SPEC::__anon5683ad170802::__anon5683ad170a02()
```

Лямбда AST · строки 241–257

```
240 Захват лямбды — [this]
242 Объявляет — FText ErrorText;
244 Объявляет — TArray<FName> Entries;
245 Вызывает Entries.Add(FName(*InvalidWidgetFixturePath))
247 Объявляет — TArray<FStormSyncFileDependency> FileDependencies;
248 Объявляет — const bool bResult = FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(Entries, FileDependencies, ErrorText);
249 Вызывает TestFalse(TEXT("GetAvaFileDependenciesForPackages result is false"), bResult)
250 Вызывает TestTrue(TEXT("Expected number of file dependencies"), FileDependencies.IsEmpty())
252 Вызывает TestEqual( TEXT("GetAvaFileDependenciesForPackages ErrorText is the expected one"), ErrorText.ToString(), TEXT("/StormSync/Fixtures/Invalid does not exist on disk.") )
```

<a id="sym-906397"></a>

## END_DEFINE_SPEC::__anon5683ad170802::__anon5683ad170b02

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 265 · function

```
END_DEFINE_SPEC::__anon5683ad170802::__anon5683ad170b02()
```

Лямбда AST · строки 265–321

```
264 Захват лямбды — [this, FixturePackageName]
266 Объявляет — FText ErrorText;
268 Объявляет — TArray<FName> Entries;
269 Вызывает Entries.Add(FixturePackageName)
271 Объявляет — TArray<FStormSyncFileDependency> FileDependencies;
272 Объявляет — const bool bResult = FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(Entries, FileDependencies, ErrorText);
273 Вызывает TestTrue(TEXT("GetDependenciesForPackages result is true"), bResult)
274 Вызывает TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty())
276 Объявляет — const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName);
277 Вызывает TestEqual(TEXT("Expected number of file dependencies"), FileDependencies.Num(), ExpectedDependencies.Num())
279 Вызывает TestEqualFileDependencies(FileDependencies, ExpectedDependencies)
281 Перебор — for (FStormSyncFileDependency& ActualDependency : FileDependencies)
283   Вызывает AddInfo(FString::Printf(TEXT("FileDependency - %s"), *ActualDependency.ToString()))
285   Объявляет — FName PackageName = ActualDependency.PackageName;
287   Объявляет — FStormSyncFileDependency ExpectedDependency;
288   Записывает в ExpectedDependency.PackageName значение PackageName
290   Объявляет — FString PackageFilepath;
291   Если (!FPackageName::DoesPackageExist(PackageName.ToString(), &PackageFilepath))
293     Вызывает AddError(FString::Printf(TEXT("Attempting to read file with \"%s\" which is not a file."), *PackageName.ToString()))
294     Завершает вызов без значения
297   Объявляет — const TUniquePtr<FArchive> FileHandle(IFileManager::Get().CreateFileReader(*PackageFilepath));
298   Если (!FileHandle.IsValid())
300     Вызывает AddError(FString::Printf(TEXT("Invalid file handle \"%s\""), *PackageFilepath))
301     Завершает вызов без значения
304   Записывает в ExpectedDependency.FileSize значение FileHandle->TotalSize()
305   Записывает в ExpectedDependency.Timestamp значение IFileManager::Get().GetTimeStamp(*PackageFilepath).ToUnixTimestamp()
308   Объявляет — FMD5Hash FileHash = FMD5Hash::HashFile(*PackageFilepath);
309   Записывает в ExpectedDependency.FileHash значение LexToString(FileHash)
311   Вызывает AddInfo(FString::Printf(TEXT("ExpectedDependency - %s"), *ExpectedDependency.ToString()))
313   Вызывает TestEqual(TEXT("Package Name is correct"), ActualDependency.PackageName, ExpectedDependency.PackageName)
314   Вызывает TestEqual(TEXT("FileSize is correct"), ActualDependency.FileSize, ExpectedDependency.FileSize)
315   Вызывает TestEqual(TEXT("Timestamp is correct"), ActualDependency.Timestamp, ExpectedDependency.Timestamp)
316   Вызывает TestEqual(TEXT("FileHash is correct"), ActualDependency.FileHash, ExpectedDependency.FileHash)
319   Вызывает FileHandle->Close()
```

<a id="sym-906398"></a>

## END_DEFINE_SPEC::__anon5683ad170c02

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 326 · function

```
END_DEFINE_SPEC::__anon5683ad170c02
```

Лямбда AST · строки 326–384

```
325 Захват лямбды — [this]
327 Вызывает It(TEXT("should fail if entries input is empty"), [this]() { FText ErrorText; FStormSyncBuffer PakBuffer; FMemoryWriter64 PakArchiveWriter(PakBuffer); const TArray<FName> PackageNames; const bool bResult = FStormSyncCoreUtils::CreatePakBufferWithDependencies(PackageNames, PakArchiveWriter, ErrorText); TestFalse(TEXT("CreatePakBufferWithDependencies result is false"), bResult); TestEqual(TEXT("CreatePakBufferWithDependencies ErrorText is the expected one"), ErrorText.ToString(), TEXT("Provided PackageNames array is empty.")); TestEqual(TEXT("CreatePakBufferWithDependencies PakBuffer remains empty"), PakBuffer.Num(), static_cast<int64>(0)); })
341 Объявляет — TArray<FName> FixturePackageNames;
342 Вызывает ExpectedPackages.GetKeys(FixturePackageNames)
344 Перебор — for (FName FixturePackageName : FixturePackageNames)
346   Вызывает It(FString::Printf(TEXT("should create package descriptor (%s)"), *FixturePackageName.ToString()), [this, FixturePackageName]() { FText ErrorText; FStormSyncBuffer PakBuffer; FMemoryWriter64 PakArchiveWriter(PakBuffer); TArray<FName> PackageNames; PackageNames.Add(FixturePackageName); FStormSyncPackageDescriptor PackageDescriptor; PackageDescriptor.Name = TEXT("TestPak"); PackageDescriptor.Description = TEXT("Example description"); const FStormSyncCoreUtils::FOnFileAdded Delegate = FStormSyncCoreUtils::FOnFileAdded::CreateLambda([&PackageDescriptor](const FStormSyncFileDependency& FileDependency) { PackageDescriptor.Dependencies.Add(FileDependency); }); const bool bResult = FStormSyncCoreUtils::CreatePakBufferWithDependencies(PackageNames, PakArchiveWriter, ErrorText, Delegate); TestTrue(TEXT("CreatePakBufferWithDependencies result is true"), bResult); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestEqual(TEXT("Package descriptor name is correct"), PackageDescriptor.Name, TEXT("TestPak")); TestEqual(TEXT("Package descriptor version is correct"), PackageDescriptor.Version, TEXT("1.0.0")); TestEqual(TEXT("Package descriptor description is correct"), PackageDescriptor.Description, TEXT("Example description")); TestEqual(TEXT("Package descriptor author is correct"), PackageDescriptor.Author, FPlatformProcess::UserName()); TestTrue(TEXT("Pak buffer is non empty"), !PakBuffer.IsEmpty()); const TArray<FStormSyncFileDependency> Dependencies = PackageDescriptor.Dependencies; const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName); TestEqual(TEXT("Expected number of file dependencies"), Dependencies.Num(), ExpectedDependencies.Num()); TestEqualFileDependencies(Dependencies, ExpectedDependencies); })
```

<a id="sym-906399"></a>

## END_DEFINE_SPEC::__anon5683ad170c02::__anon5683ad170d02

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 328 · function

```
END_DEFINE_SPEC::__anon5683ad170c02::__anon5683ad170d02()
```

Лямбда AST · строки 328–339

```
327 Захват лямбды — [this]
329 Объявляет — FText ErrorText;
330 Объявляет — FStormSyncBuffer PakBuffer;
331 Объявляет — FMemoryWriter64 PakArchiveWriter(PakBuffer);
332 Объявляет — const TArray<FName> PackageNames;
334 Объявляет — const bool bResult = FStormSyncCoreUtils::CreatePakBufferWithDependencies(PackageNames, PakArchiveWriter, ErrorText);
336 Вызывает TestFalse(TEXT("CreatePakBufferWithDependencies result is false"), bResult)
337 Вызывает TestEqual(TEXT("CreatePakBufferWithDependencies ErrorText is the expected one"), ErrorText.ToString(), TEXT("Provided PackageNames array is empty."))
338 Вызывает TestEqual(TEXT("CreatePakBufferWithDependencies PakBuffer remains empty"), PakBuffer.Num(), static_cast<int64>(0))
```

<a id="sym-906400"></a>

## END_DEFINE_SPEC::__anon5683ad170c02::__anon5683ad170e02

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 347 · function

```
END_DEFINE_SPEC::__anon5683ad170c02::__anon5683ad170e02()
```

Лямбда AST · строки 347–382

```
346 Захват лямбды — [this, FixturePackageName]
348 Объявляет — FText ErrorText;
350 Объявляет — FStormSyncBuffer PakBuffer;
351 Объявляет — FMemoryWriter64 PakArchiveWriter(PakBuffer);
353 Объявляет — TArray<FName> PackageNames;
354 Вызывает PackageNames.Add(FixturePackageName)
356 Объявляет — FStormSyncPackageDescriptor PackageDescriptor;
357 Записывает в PackageDescriptor.Name значение TEXT("TestPak")
358 Записывает в PackageDescriptor.Description значение TEXT("Example description")
360 Объявляет — const FStormSyncCoreUtils::FOnFileAdded Delegate = FStormSyncCoreUtils::FOnFileAdded::CreateLambda([&PackageDescriptor](const FStormSyncFileDependency& FileDependency) { PackageDescriptor.Dependencies.Add(FileDependency); });
365 Объявляет — const bool bResult = FStormSyncCoreUtils::CreatePakBufferWithDependencies(PackageNames, PakArchiveWriter, ErrorText, Delegate);
367 Вызывает TestTrue(TEXT("CreatePakBufferWithDependencies result is true"), bResult)
368 Вызывает TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty())
371 Вызывает TestEqual(TEXT("Package descriptor name is correct"), PackageDescriptor.Name, TEXT("TestPak"))
372 Вызывает TestEqual(TEXT("Package descriptor version is correct"), PackageDescriptor.Version, TEXT("1.0.0"))
373 Вызывает TestEqual(TEXT("Package descriptor description is correct"), PackageDescriptor.Description, TEXT("Example description"))
374 Вызывает TestEqual(TEXT("Package descriptor author is correct"), PackageDescriptor.Author, FPlatformProcess::UserName())
375 Вызывает TestTrue(TEXT("Pak buffer is non empty"), !PakBuffer.IsEmpty())
377 Объявляет — const TArray<FStormSyncFileDependency> Dependencies = PackageDescriptor.Dependencies;
378 Объявляет — const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName);
380 Вызывает TestEqual(TEXT("Expected number of file dependencies"), Dependencies.Num(), ExpectedDependencies.Num())
381 Вызывает TestEqualFileDependencies(Dependencies, ExpectedDependencies)
```

<a id="sym-906401"></a>

## END_DEFINE_SPEC::__anon5683ad170c02::__anon5683ad170e02::__anon5683ad170f02

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 361 · function

```
END_DEFINE_SPEC::__anon5683ad170c02::__anon5683ad170e02::__anon5683ad170f02(const FStormSyncFileDependency& FileDependency)
```

Лямбда AST · строки 361–363

```
360 Захват лямбды — [&PackageDescriptor]
362 Вызывает PackageDescriptor.Dependencies.Add(FileDependency)
```

<a id="sym-906402"></a>

## END_DEFINE_SPEC::__anon5683ad171002

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 387 · function

```
END_DEFINE_SPEC::__anon5683ad171002
```

Лямбда AST · строки 387–444

```
386 Захват лямбды — [this]
388 Вызывает It(TEXT("should fail if entries input is empty"), [this]() { FText ErrorText; const TArray<FName> PackageNames; FStormSyncBuffer PakBuffer; FMemoryWriter64 PakArchiveWriter(PakBuffer); const bool bResult = FStormSyncCoreUtils::CreatePakBuffer(PackageNames, PakArchiveWriter, ErrorText); TestFalse(TEXT("CreatePakBuffer result is false"), bResult); TestEqual(TEXT("CreatePakBuffer ErrorText is the expected one"), ErrorText.ToString(), TEXT("Provided PackageNames array is empty.")); })
401 Объявляет — TArray<FName> FixturePackageNames;
402 Вызывает ExpectedPackages.GetKeys(FixturePackageNames)
404 Перебор — for (FName FixturePackageName : FixturePackageNames)
406   Вызывает It(FString::Printf(TEXT("should create pak buffer (%s)"), *FixturePackageName.ToString()), [this, FixturePackageName]() { const FString AvaPackageName = TEXT("TestPak"); FText ErrorText; TArray<FName> PackageNames; PackageNames.Add(FixturePackageName); TArray<FName> PackageDependencies; if (!FStormSyncCoreUtils::GetDependenciesForPackages(PackageNames, PackageDependencies, ErrorText)) { AddError(FString::Printf(TEXT("GetDependenciesForPackages Error: %s"), *ErrorText.ToString())); return; } FStormSyncBuffer PakBuffer; FMemoryWriter64 PakArchiveWriter(PakBuffer); TArray<FStormSyncFileDependency> SuccessfullyPackedFiles; const FStormSyncCoreUtils::FOnFileAdded Delegate = FStormSyncCoreUtils::FOnFileAdded::CreateLambda([&SuccessfullyPackedFiles](const FStormSyncFileDependency& FileDependency) { SuccessfullyPackedFiles.Add(FileDependency); }); const bool bResult = FStormSyncCoreUtils::CreatePakBuffer(PackageDependencies, PakArchiveWriter, ErrorText, Delegate); TestTrue(TEXT("CreatePakBufferWithDependencies result is true"), bResult); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestTrue(TEXT("Pak buffer is non empty"), !PakBuffer.IsEmpty()); const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName); TestEqual(TEXT("Expected number of file dependencies"), SuccessfullyPackedFiles.Num(), ExpectedDependencies.Num()); TestEqualFileDependencies(SuccessfullyPackedFiles, ExpectedDependencies); })
```

<a id="sym-906403"></a>

## END_DEFINE_SPEC::__anon5683ad171002::__anon5683ad171102

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 389 · function

```
END_DEFINE_SPEC::__anon5683ad171002::__anon5683ad171102()
```

Лямбда AST · строки 389–399

```
388 Захват лямбды — [this]
390 Объявляет — FText ErrorText;
391 Объявляет — const TArray<FName> PackageNames;
393 Объявляет — FStormSyncBuffer PakBuffer;
394 Объявляет — FMemoryWriter64 PakArchiveWriter(PakBuffer);
395 Объявляет — const bool bResult = FStormSyncCoreUtils::CreatePakBuffer(PackageNames, PakArchiveWriter, ErrorText);
397 Вызывает TestFalse(TEXT("CreatePakBuffer result is false"), bResult)
398 Вызывает TestEqual(TEXT("CreatePakBuffer ErrorText is the expected one"), ErrorText.ToString(), TEXT("Provided PackageNames array is empty."))
```

<a id="sym-906404"></a>

## END_DEFINE_SPEC::__anon5683ad171002::__anon5683ad171202

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 407 · function

```
END_DEFINE_SPEC::__anon5683ad171002::__anon5683ad171202()
```

Лямбда AST · строки 407–442

```
406 Захват лямбды — [this, FixturePackageName]
408 Объявляет — const FString AvaPackageName = TEXT("TestPak");
410 Объявляет — FText ErrorText;
412 Объявляет — TArray<FName> PackageNames;
413 Вызывает PackageNames.Add(FixturePackageName)
415 Объявляет — TArray<FName> PackageDependencies;
416 Если (!FStormSyncCoreUtils::GetDependenciesForPackages(PackageNames, PackageDependencies, ErrorText))
418   Вызывает AddError(FString::Printf(TEXT("GetDependenciesForPackages Error: %s"), *ErrorText.ToString()))
419   Завершает вызов без значения
422 Объявляет — FStormSyncBuffer PakBuffer;
423 Объявляет — FMemoryWriter64 PakArchiveWriter(PakBuffer);
425 Объявляет — TArray<FStormSyncFileDependency> SuccessfullyPackedFiles;
426 Объявляет — const FStormSyncCoreUtils::FOnFileAdded Delegate = FStormSyncCoreUtils::FOnFileAdded::CreateLambda([&SuccessfullyPackedFiles](const FStormSyncFileDependency& FileDependency) { SuccessfullyPackedFiles.Add(FileDependency); });
431 Объявляет — const bool bResult = FStormSyncCoreUtils::CreatePakBuffer(PackageDependencies, PakArchiveWriter, ErrorText, Delegate);
433 Вызывает TestTrue(TEXT("CreatePakBufferWithDependencies result is true"), bResult)
434 Вызывает TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty())
436 Вызывает TestTrue(TEXT("Pak buffer is non empty"), !PakBuffer.IsEmpty())
438 Объявляет — const TArray<FName> ExpectedDependencies = GetExpectedDependenciesForAsset(FixturePackageName);
440 Вызывает TestEqual(TEXT("Expected number of file dependencies"), SuccessfullyPackedFiles.Num(), ExpectedDependencies.Num())
441 Вызывает TestEqualFileDependencies(SuccessfullyPackedFiles, ExpectedDependencies)
```

<a id="sym-906405"></a>

## END_DEFINE_SPEC::__anon5683ad171002::__anon5683ad171202::__anon5683ad171302

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 427 · function

```
END_DEFINE_SPEC::__anon5683ad171002::__anon5683ad171202::__anon5683ad171302(const FStormSyncFileDependency& FileDependency)
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [&SuccessfullyPackedFiles]
428 Вызывает SuccessfullyPackedFiles.Add(FileDependency)
```

<a id="sym-906406"></a>

## END_DEFINE_SPEC::__anon5683ad171402

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 447 · function

```
END_DEFINE_SPEC::__anon5683ad171402
```

Лямбда AST · строки 447–534

```
446 Захват лямбды — [this]
448 Объявляет — TArray<FName> FixturePackageNames;
449 Вызывает ExpectedPackages.GetKeys(FixturePackageNames)
451 Перебор — for (FName FixturePackageName : FixturePackageNames)
453   Вызывает It(FString::Printf(TEXT("should extract package descriptor (%s)"), *FixturePackageName.ToString()), [this, FixturePackageName]() { FText ErrorText; FStormSyncBuffer PakBuffer; FMemoryWriter64 PakArchiveWriter(PakBuffer); TArray<FName> PackageNames; PackageNames.Add(FixturePackageName); FStormSyncPackageDescriptor PackageDescriptor; PackageDescriptor.Name = TEXT("TestPak"); const FStormSyncCoreUtils::FOnFileAdded Delegate = FStormSyncCoreUtils::FOnFileAdded::CreateLambda([&PackageDescriptor](const FStormSyncFileDependency& FileDependency) { PackageDescriptor.Dependencies.Add(FileDependency); }); if (!FStormSyncCoreUtils::CreatePakBufferWithDependencies(PackageNames, PakArchiveWriter, ErrorText, Delegate)) { AddError(FString::Printf(TEXT("CreatePakBufferWithDependencies Error: %s"), *ErrorText.ToString())); return; } TArray<FText> Errors; TMap<FString, FString> SuccessfullyExtractedPackages; FStormSyncCoreExtractArgs ExtractArgs; ExtractArgs.OnPakPreExtract.BindLambda([this](const int32 FileCount) { AddInfo(FString::Printf(TEXT("\tOnPakPreExtract %d"), FileCount)); }); ExtractArgs.OnPakPostExtract.BindLambda([this](const int32 FileCount) { AddInfo(FString::Printf(TEXT("\tOnPakPostExtract %d"), FileCount)); }); ExtractArgs.OnFileExtract.BindLambda([this, &SuccessfullyExtractedPackages](const FStormSyncFileDependency& FileDependency, const FString DestFilepath, const FStormSyncBufferPtr& FileBuffer) { AddInfo(FString::Printf(TEXT("\tOnFileExtract"))); AddInfo(FString::Printf(TEXT("\t\tPackageName: %s"), *FileDependency.PackageName.ToString())); AddInfo(FString::Printf(TEXT("\t\tDestFilepath: %s"), *DestFilepath)); AddInfo(FString::Printf(TEXT("\t\tFileSize: %lld"), FileDependency.FileSize)); AddInfo(FString::Printf(TEXT("\t\tFileBuffer valid: %s"), FileBuffer.IsValid() ? TEXT("valid") : TEXT("invalid"))); if (FileBuffer.IsValid()) { AddInfo(FString::Printf(TEXT("\t\tFileBuffer size: %lld"), FileBuffer->Num())); } SuccessfullyExtractedPackages.Add(FileDependency.PackageName.ToString(), DestFilepath); }); FMemoryReaderView PakArchiveReader(PakBuffer); const bool bResult = FStormSyncCoreUtils::ExtractPakBuffer(PakArchiveReader, ExtractArgs, Errors); TestTrue(TEXT("ExtractPakBuffer result is true"), bResult); TestEqual(TEXT("ExtractPakBuffer SuccessfullyExtractedPackages number is equal to the original file numbers"), SuccessfullyExtractedPackages.Num(), PackageDescriptor.Dependencies.Num()); TestTrue(TEXT("ExtractPakBuffer errors is empty"), Errors.IsEmpty()); for (auto Entry : SuccessfullyExtractedPackages) { FName PackageName = FName(*Entry.Key); FString DestFilepath = Entry.Value; FStormSyncFileDependency* FileDependency = PackageDescriptor.Dependencies.FindByPredicate([PackageName](const FStormSyncFileDependency& Item) { return Item.PackageName == PackageName; }); if (!TestTrue(TEXT("Found expected file dependency in SuccessfullyExtractedPackages"), FileDependency != nullptr)) { AddError(FString::Printf(TEXT("Wasn't able to get %s from original list of file dependencies"), *PackageName.ToString())); } else { FText FailReason; FString ExpectedDestFilepath = FileDependency->GetDestFilepath(FileDependency->PackageName, FailReason) + TEXT(".uasset"); TestEqual(TEXT("Destination filepath is correct"), DestFilepath, ExpectedDestFilepath); } } })
```

<a id="sym-906407"></a>

## END_DEFINE_SPEC::__anon5683ad171402::__anon5683ad171502

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 454 · function

```
END_DEFINE_SPEC::__anon5683ad171402::__anon5683ad171502()
```

Лямбда AST · строки 454–532

```
453 Захват лямбды — [this, FixturePackageName]
455 Объявляет — FText ErrorText;
456 Объявляет — FStormSyncBuffer PakBuffer;
457 Объявляет — FMemoryWriter64 PakArchiveWriter(PakBuffer);
459 Объявляет — TArray<FName> PackageNames;
460 Вызывает PackageNames.Add(FixturePackageName)
462 Объявляет — FStormSyncPackageDescriptor PackageDescriptor;
463 Записывает в PackageDescriptor.Name значение TEXT("TestPak")
465 Объявляет — const FStormSyncCoreUtils::FOnFileAdded Delegate = FStormSyncCoreUtils::FOnFileAdded::CreateLambda([&PackageDescriptor](const FStormSyncFileDependency& FileDependency) { PackageDescriptor.Dependencies.Add(FileDependency); });
470 Если (!FStormSyncCoreUtils::CreatePakBufferWithDependencies(PackageNames, PakArchiveWriter, ErrorText, Delegate))
472   Вызывает AddError(FString::Printf(TEXT("CreatePakBufferWithDependencies Error: %s"), *ErrorText.ToString()))
473   Завершает вызов без значения
476 Объявляет — TArray<FText> Errors;
477 Объявляет — TMap<FString, FString> SuccessfullyExtractedPackages;
478 Объявляет — FStormSyncCoreExtractArgs ExtractArgs;
479 Вызывает ExtractArgs.OnPakPreExtract.BindLambda([this](const int32 FileCount) { AddInfo(FString::Printf(TEXT("\tOnPakPreExtract %d"), FileCount)); })
484 Вызывает ExtractArgs.OnPakPostExtract.BindLambda([this](const int32 FileCount) { AddInfo(FString::Printf(TEXT("\tOnPakPostExtract %d"), FileCount)); })
489 Вызывает ExtractArgs.OnFileExtract.BindLambda([this, &SuccessfullyExtractedPackages](const FStormSyncFileDependency& FileDependency, const FString DestFilepath, const FStormSyncBufferPtr& FileBuffer) { AddInfo(FString::Printf(TEXT("\tOnFileExtract"))); AddInfo(FString::Printf(TEXT("\t\tPackageName: %s"), *FileDependency.PackageName.ToString())); AddInfo(FString::Printf(TEXT("\t\tDestFilepath: %s"), *DestFilepath)); AddInfo(FString::Printf(TEXT("\t\tFileSize: %lld"), FileDependency.FileSize)); AddInfo(FString::Printf(TEXT("\t\tFileBuffer valid: %s"), FileBuffer.IsValid() ? TEXT("valid") : TEXT("invalid"))); if (FileBuffer.IsValid()) { AddInfo(FString::Printf(TEXT("\t\tFileBuffer size: %lld"), FileBuffer->Num())); } SuccessfullyExtractedPackages.Add(FileDependency.PackageName.ToString(), DestFilepath); })
504 Объявляет — FMemoryReaderView PakArchiveReader(PakBuffer);
505 Объявляет — const bool bResult = FStormSyncCoreUtils::ExtractPakBuffer(PakArchiveReader, ExtractArgs, Errors);
507 Вызывает TestTrue(TEXT("ExtractPakBuffer result is true"), bResult)
508 Вызывает TestEqual(TEXT("ExtractPakBuffer SuccessfullyExtractedPackages number is equal to the original file numbers"), SuccessfullyExtractedPackages.Num(), PackageDescriptor.Dependencies.Num())
509 Вызывает TestTrue(TEXT("ExtractPakBuffer errors is empty"), Errors.IsEmpty())
511 Перебор — for (auto Entry : SuccessfullyExtractedPackages)
513   Объявляет — FName PackageName = FName(*Entry.Key);
514   Объявляет — FString DestFilepath = Entry.Value;
516   Объявляет — FStormSyncFileDependency* FileDependency = PackageDescriptor.Dependencies.FindByPredicate([PackageName](const FStormSyncFileDependency& Item) { return Item.PackageName == PackageName; });
521   Если (!TestTrue(TEXT("Found expected file dependency in SuccessfullyExtractedPackages"), FileDependency != nullptr))
523     Вызывает AddError(FString::Printf(TEXT("Wasn't able to get %s from original list of file dependencies"), *PackageName.ToString()))
525   Иначе
527     Объявляет — FText FailReason;
528     Объявляет — FString ExpectedDestFilepath = FileDependency->GetDestFilepath(FileDependency->PackageName, FailReason) + TEXT(".uasset");
529     Вызывает TestEqual(TEXT("Destination filepath is correct"), DestFilepath, ExpectedDestFilepath)
```

<a id="sym-906408"></a>

## END_DEFINE_SPEC::__anon5683ad171402::__anon5683ad171502::__anon5683ad171602

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 466 · function

```
END_DEFINE_SPEC::__anon5683ad171402::__anon5683ad171502::__anon5683ad171602(const FStormSyncFileDependency& FileDependency)
```

Лямбда AST · строки 466–468

```
465 Захват лямбды — [&PackageDescriptor]
467 Вызывает PackageDescriptor.Dependencies.Add(FileDependency)
```

<a id="sym-906409"></a>

## END_DEFINE_SPEC::__anon5683ad171402::__anon5683ad171502::__anon5683ad171702

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 480 · function

```
END_DEFINE_SPEC::__anon5683ad171402::__anon5683ad171502::__anon5683ad171702(const int32 FileCount)
```

Лямбда AST · строки 480–482

```
479 Захват лямбды — [this]
481 Вызывает AddInfo(FString::Printf(TEXT("\tOnPakPreExtract %d"), FileCount))
```

<a id="sym-906410"></a>

## END_DEFINE_SPEC::__anon5683ad171402::__anon5683ad171502::__anon5683ad171802

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 485 · function

```
END_DEFINE_SPEC::__anon5683ad171402::__anon5683ad171502::__anon5683ad171802(const int32 FileCount)
```

Лямбда AST · строки 485–487

```
484 Захват лямбды — [this]
486 Вызывает AddInfo(FString::Printf(TEXT("\tOnPakPostExtract %d"), FileCount))
```

<a id="sym-906411"></a>

## END_DEFINE_SPEC::__anon5683ad171402::__anon5683ad171502::__anon5683ad171902

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 490 · function

```
END_DEFINE_SPEC::__anon5683ad171402::__anon5683ad171502::__anon5683ad171902(const FStormSyncFileDependency& FileDependency, const FString DestFilepath, const FStormSyncBufferPtr& FileBuffer)
```

Лямбда AST · строки 490–502

```
489 Захват лямбды — [this, &SuccessfullyExtractedPackages]
491 Вызывает AddInfo(FString::Printf(TEXT("\tOnFileExtract")))
492 Вызывает AddInfo(FString::Printf(TEXT("\t\tPackageName: %s"), *FileDependency.PackageName.ToString()))
493 Вызывает AddInfo(FString::Printf(TEXT("\t\tDestFilepath: %s"), *DestFilepath))
494 Вызывает AddInfo(FString::Printf(TEXT("\t\tFileSize: %lld"), FileDependency.FileSize))
495 Вызывает AddInfo(FString::Printf(TEXT("\t\tFileBuffer valid: %s"), FileBuffer.IsValid() ? TEXT("valid") : TEXT("invalid")))
496 Если (FileBuffer.IsValid())
498   Вызывает AddInfo(FString::Printf(TEXT("\t\tFileBuffer size: %lld"), FileBuffer->Num()))
501 Вызывает SuccessfullyExtractedPackages.Add(FileDependency.PackageName.ToString(), DestFilepath)
```

<a id="sym-906412"></a>

## END_DEFINE_SPEC::__anon5683ad171402::__anon5683ad171502::__anon5683ad171a02

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 517 · function

```
END_DEFINE_SPEC::__anon5683ad171402::__anon5683ad171502::__anon5683ad171a02(const FStormSyncFileDependency& Item)
```

Лямбда AST · строки 517–519

```
516 Захват лямбды — [PackageName]
518 Возвращает Item.PackageName == PackageName
```

<a id="sym-906413"></a>

## END_DEFINE_SPEC::__anon5683ad171b02

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 537 · function

```
END_DEFINE_SPEC::__anon5683ad171b02
```

Лямбда AST · строки 537–546

```
536 Захват лямбды — [this]
538 Вызывает It(TEXT("should return human readable size"), [this] { TestEqual(TEXT("Size 1500"), FStormSyncCoreUtils::GetHumanReadableByteSize(1500), TEXT("1.46 KB")); TestEqual(TEXT("Size 1.00 GB"), FStormSyncCoreUtils::GetHumanReadableByteSize(1024 * 1024 * 1024), TEXT("1.00 GB")); TestEqual(TEXT("Size 1892830"), FStormSyncCoreUtils::GetHumanReadableByteSize(1892830), TEXT("1.80 MB")); TestEqual(TEXT("Size 424592198"), FStormSyncCoreUtils::GetHumanReadableByteSize(424592198), TEXT("404.92 MB")); })
```

<a id="sym-906414"></a>

## END_DEFINE_SPEC::__anon5683ad171b02::__anon5683ad171c02

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 539 · function

```
END_DEFINE_SPEC::__anon5683ad171b02::__anon5683ad171c02
```

Лямбда AST · строки 539–545

```
538 Захват лямбды — [this]
540 Вызывает TestEqual(TEXT("Size 1500"), FStormSyncCoreUtils::GetHumanReadableByteSize(1500), TEXT("1.46 KB"))
541 Вызывает TestEqual(TEXT("Size 1.00 GB"), FStormSyncCoreUtils::GetHumanReadableByteSize(1024 * 1024 * 1024), TEXT("1.00 GB"))
543 Вызывает TestEqual(TEXT("Size 1892830"), FStormSyncCoreUtils::GetHumanReadableByteSize(1892830), TEXT("1.80 MB"))
544 Вызывает TestEqual(TEXT("Size 424592198"), FStormSyncCoreUtils::GetHumanReadableByteSize(424592198), TEXT("404.92 MB"))
```

<a id="sym-906415"></a>

## END_DEFINE_SPEC::__anon5683ad171d02

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 549 · function

```
END_DEFINE_SPEC::__anon5683ad171d02
```

Лямбда AST · строки 549–745

```
548 Захват лямбды — [this]
550 Вызывает BeforeEach([this] { FText ErrorText; // This is our base list of files with initial state TArray<FStormSyncFileDependency> LocalFileDependencies; if (!FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(FilesList, LocalFileDependencies, ErrorText)) { AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies for file list"))); return; } CachedFileDependencies = MoveTemp(LocalFileDependencies); for (const FStormSyncFileDependency& FileDependency : CachedFileDependencies) { AddInfo(FString::Printf(TEXT("CachedFileDependency: %s"), *FileDependency.ToString())); } })
569 Вызывает It(TEXT("should return no modifications if both list of files are the same state"), [this] { if (CachedFileDependencies.IsEmpty()) { AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies"))); return; } // Since we're diffing against local files, we expect no diff between the two const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, CachedFileDependencies); TestTrue(TEXT("ModifierInfos is empty"), ModifierInfos.IsEmpty()); })
582 Вызывает It(TEXT("should return some modifications if both list of files have different states"), [this] { if (CachedFileDependencies.IsEmpty()) { AddError(FString::Printf(TEXT("Wasn't able to compute file dependencies"))); return; } // TODO: Ensure asset registry is up to date. // // This is not necessary running tests in editor via Session Frontend, but it appears asset registry is not in the same state // when tests are run from command line. Currently test is failing because GetAvaFileDependenciesForPackages fails to load inner // dependencies when run from command line // // For now, skip the test in this case. if (CachedFileDependencies.Num() <= 1) { AddWarning(TEXT("Wasn't able to compute file depdencies (AssetRegistry not up to date when run from CLI)")); return; } TArray<FStormSyncFileDependency> DiffingFileDependencies; DiffingFileDependencies.Append(CachedFileDependencies); FStormSyncFileDependency& TopLvlFile = DiffingFileDependencies[0]; FStormSyncFileDependency& FirstFile = DiffingFileDependencies[1]; // Slightly change file size to mark it dirty TopLvlFile.FileSize += 1; // Slightly change file hash to mark it dirty FirstFile.FileHash += TEXT("__dirty"); // We expect two modifications with overwrite modifier operation const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, DiffingFileDependencies); TestEqual(TEXT("ModifierInfos ..."), ModifierInfos.Num(), 2); if (!ModifierInfos.IsValidIndex(0) || !ModifierInfos.IsValidIndex(1)) { AddError(FString::Printf(TEXT("ModifierInfos invalid indexes, most likely empty"))); return; } const FStormSyncFileModifierInfo FirstModifier = ModifierInfos[0]; const FStormSyncFileModifierInfo SecondModifier = ModifierInfos[1]; TestEqual(TEXT("ModifierInfos FirstModifier Op"), FirstModifier.ModifierOperation, EStormSyncModifierOperation::Overwrite); TestEqual(TEXT("ModifierInfos SecondModifier Op"), SecondModifier.ModifierOperation, EStormSyncModifierOperation::Overwrite); })
632 Вызывает It(TEXT("should return addition modification is a file is missing"), [this] { if (CachedFileDependencies.IsEmpty()) { AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies"))); return; } TArray<FStormSyncFileDependency> DiffingFileDependencies; DiffingFileDependencies.Append(CachedFileDependencies); const FString DummyFile = TEXT("/StormSync/Fixtures/Test_Layout/WB_Dummy"); FStormSyncFileDependency DummyDependency; DummyDependency.PackageName = FName(*DummyFile); DiffingFileDependencies.Add(DummyDependency); // We expect one modification with addition modifier operation const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, DiffingFileDependencies); TestEqual(TEXT("ModifierInfos ..."), ModifierInfos.Num(), 1); if (!ModifierInfos.IsValidIndex(0)) { AddError(FString::Printf(TEXT("ModifierInfos invalid indexes, most likely empty"))); return; } const FStormSyncFileModifierInfo FirstModifier = ModifierInfos[0]; TestEqual(TEXT("ModifierInfos FirstModifier Op"), FirstModifier.ModifierOperation, EStormSyncModifierOperation::Addition); TestEqual(TEXT("ModifierInfos FirstModifier File"), FirstModifier.FileDependency.PackageName.ToString(), DummyFile); })
664 Вызывает Describe(TEXT("should return addition modification if top lvl file is missing"), [this] { BeforeEach([this] { const FStormSyncFileDependency TopLvlFile = CachedFileDependencies[0]; FString PackageFilepath; if (!FPackageName::DoesPackageExist(TopLvlFile.PackageName.ToString(), &PackageFilepath)) { AddError(FString::Printf(TEXT("Wasn't able to compute package path for %s"), *TopLvlFile.PackageName.ToString())); return; } // Create a backup to be able to restore it on tear down BackupFilePath = PackageFilepath + TEXT(".backup"); if (IFileManager::Get().Copy(*BackupFilePath, *PackageFilepath) != COPY_OK) { AddError(FString::Printf(TEXT("Wasn't able to copy file %s to %s"), *PackageFilepath, *BackupFilePath)); return; } // Temporary remove top lvl file if (!IFileManager::Get().Delete(*PackageFilepath, false, true, false)) { AddError(FString::Printf(TEXT("Wasn't able to delete file %s"), *PackageFilepath)); } }); It(TEXT("should return addition modification if top lvl file is missing"), [this] { // This is the use case that wasn't covered properly by previous implementation
				if (CachedFileDependencies.IsEmpty())
				{
					AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies")));
					return;
				}

				const FStormSyncFileDependency TopLvlFile = CachedFileDependencies[0];

				// We'll get a warning about missing file we just deleted in BeforeEach
				AddExpectedError(FString::Printf(TEXT("GetAssetData failed to load assets for %s"), *TopLvlFile.PackageName.ToString()));

				// We expect one modification with addition modifier operation
				const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, CachedFileDependencies);
				TestEqual(TEXT("ModifierInfos ..."), ModifierInfos.Num(), 1);

				if (!ModifierInfos.IsValidIndex(0))
				{
					AddError(FString::Printf(TEXT("ModifierInfos invalid indexes, most likely empty")));
					return;
				}

				const FStormSyncFileModifierInfo FirstModifier = ModifierInfos[0];
				AddInfo(FString::Printf(TEXT("Got modifier: %s"), *FirstModifier.ToString()));
				TestEqual(TEXT("ModifierInfos FirstModifier Op"), FirstModifier.ModifierOperation, EStormSyncModifierOperation::Addition);
				TestEqual(TEXT("ModifierInfos FirstModifier File"), FirstModifier.FileDependency.PackageName, TopLvlFile.PackageName);
			});

			AfterEach([this]
			{
				FString PackageFilePath = BackupFilePath;
				PackageFilePath.RemoveFromEnd(TEXT(".backup"));

				if (IFileManager::Get().Copy(*PackageFilePath, *BackupFilePath, true, true) != COPY_OK)
				{
					AddError(FString::Printf(TEXT("Wasn't able to copy file %s to %s"), *BackupFilePath, *PackageFilePath));
					return;
				}

				// Remove backup file
				if (!IFileManager::Get().Delete(*BackupFilePath, false, true, false))
				{
					AddError(FString::Printf(TEXT("Wasn't able to delete file %s"), *BackupFilePath)); } }); })
741 Вызывает AfterEach([this] { CachedFileDependencies.Empty(); })
```

<a id="sym-906416"></a>

## END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad171e02

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 551 · function

```
END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad171e02
```

Лямбда AST · строки 551–567

```
550 Захват лямбды — [this]
552 Объявляет — FText ErrorText;
555 Объявляет — TArray<FStormSyncFileDependency> LocalFileDependencies;
556 Если (!FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(FilesList, LocalFileDependencies, ErrorText))
558   Вызывает AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies for file list")))
559   Завершает вызов без значения
562 Записывает в CachedFileDependencies значение MoveTemp(LocalFileDependencies)
563 Перебор — for (const FStormSyncFileDependency& FileDependency : CachedFileDependencies)
565   Вызывает AddInfo(FString::Printf(TEXT("CachedFileDependency: %s"), *FileDependency.ToString()))
```

<a id="sym-906417"></a>

## END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad171f02

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 570 · function

```
END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad171f02
```

Лямбда AST · строки 570–580

```
569 Захват лямбды — [this]
571 Если (CachedFileDependencies.IsEmpty())
573   Вызывает AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies")))
574   Завершает вызов без значения
578 Объявляет — const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, CachedFileDependencies);
579 Вызывает TestTrue(TEXT("ModifierInfos is empty"), ModifierInfos.IsEmpty())
```

<a id="sym-906418"></a>

## END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172002

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 583 · function

```
END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172002
```

Лямбда AST · строки 583–630

```
582 Захват лямбды — [this]
584 Если (CachedFileDependencies.IsEmpty())
586   Вызывает AddError(FString::Printf(TEXT("Wasn't able to compute file dependencies")))
587   Завершает вызов без значения
597 Если (CachedFileDependencies.Num() <= 1)
599   Вызывает AddWarning(TEXT("Wasn't able to compute file depdencies (AssetRegistry not up to date when run from CLI)"))
600   Завершает вызов без значения
603 Объявляет — TArray<FStormSyncFileDependency> DiffingFileDependencies;
604 Вызывает DiffingFileDependencies.Append(CachedFileDependencies)
606 Объявляет — FStormSyncFileDependency& TopLvlFile = DiffingFileDependencies[0];
607 Объявляет — FStormSyncFileDependency& FirstFile = DiffingFileDependencies[1];
610 Обновляет TopLvlFile.FileSize операцией += с 1
613 Обновляет FirstFile.FileHash операцией += с TEXT("__dirty")
616 Объявляет — const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, DiffingFileDependencies);
617 Вызывает TestEqual(TEXT("ModifierInfos ..."), ModifierInfos.Num(), 2)
619 Если (!ModifierInfos.IsValidIndex(0) || !ModifierInfos.IsValidIndex(1))
621   Вызывает AddError(FString::Printf(TEXT("ModifierInfos invalid indexes, most likely empty")))
622   Завершает вызов без значения
625 Объявляет — const FStormSyncFileModifierInfo FirstModifier = ModifierInfos[0];
626 Объявляет — const FStormSyncFileModifierInfo SecondModifier = ModifierInfos[1];
628 Вызывает TestEqual(TEXT("ModifierInfos FirstModifier Op"), FirstModifier.ModifierOperation, EStormSyncModifierOperation::Overwrite)
629 Вызывает TestEqual(TEXT("ModifierInfos SecondModifier Op"), SecondModifier.ModifierOperation, EStormSyncModifierOperation::Overwrite)
```

<a id="sym-906419"></a>

## END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172102

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 633 · function

```
END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172102
```

Лямбда AST · строки 633–662

```
632 Захват лямбды — [this]
634 Если (CachedFileDependencies.IsEmpty())
636   Вызывает AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies")))
637   Завершает вызов без значения
640 Объявляет — TArray<FStormSyncFileDependency> DiffingFileDependencies;
641 Вызывает DiffingFileDependencies.Append(CachedFileDependencies)
643 Объявляет — const FString DummyFile = TEXT("/StormSync/Fixtures/Test_Layout/WB_Dummy");
645 Объявляет — FStormSyncFileDependency DummyDependency;
646 Записывает в DummyDependency.PackageName значение FName(*DummyFile)
647 Вызывает DiffingFileDependencies.Add(DummyDependency)
650 Объявляет — const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, DiffingFileDependencies);
651 Вызывает TestEqual(TEXT("ModifierInfos ..."), ModifierInfos.Num(), 1)
653 Если (!ModifierInfos.IsValidIndex(0))
655   Вызывает AddError(FString::Printf(TEXT("ModifierInfos invalid indexes, most likely empty")))
656   Завершает вызов без значения
659 Объявляет — const FStormSyncFileModifierInfo FirstModifier = ModifierInfos[0];
660 Вызывает TestEqual(TEXT("ModifierInfos FirstModifier Op"), FirstModifier.ModifierOperation, EStormSyncModifierOperation::Addition)
661 Вызывает TestEqual(TEXT("ModifierInfos FirstModifier File"), FirstModifier.FileDependency.PackageName.ToString(), DummyFile)
```

<a id="sym-906420"></a>

## END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172202

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 665 · function

```
END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172202
```

Лямбда AST · строки 665–739

```
664 Захват лямбды — [this]
666 Вызывает BeforeEach([this] { const FStormSyncFileDependency TopLvlFile = CachedFileDependencies[0]; FString PackageFilepath; if (!FPackageName::DoesPackageExist(TopLvlFile.PackageName.ToString(), &PackageFilepath)) { AddError(FString::Printf(TEXT("Wasn't able to compute package path for %s"), *TopLvlFile.PackageName.ToString())); return; } // Create a backup to be able to restore it on tear down BackupFilePath = PackageFilepath + TEXT(".backup"); if (IFileManager::Get().Copy(*BackupFilePath, *PackageFilepath) != COPY_OK) { AddError(FString::Printf(TEXT("Wasn't able to copy file %s to %s"), *PackageFilepath, *BackupFilePath)); return; } // Temporary remove top lvl file if (!IFileManager::Get().Delete(*PackageFilepath, false, true, false)) { AddError(FString::Printf(TEXT("Wasn't able to delete file %s"), *PackageFilepath)); } })
692 Вызывает It(TEXT("should return addition modification if top lvl file is missing"), [this] { // This is the use case that wasn't covered properly by previous implementation
				if (CachedFileDependencies.IsEmpty())
				{
					AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies")));
					return;
				}

				const FStormSyncFileDependency TopLvlFile = CachedFileDependencies[0];

				// We'll get a warning about missing file we just deleted in BeforeEach
				AddExpectedError(FString::Printf(TEXT("GetAssetData failed to load assets for %s"), *TopLvlFile.PackageName.ToString()));

				// We expect one modification with addition modifier operation
				const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, CachedFileDependencies);
				TestEqual(TEXT("ModifierInfos ..."), ModifierInfos.Num(), 1);

				if (!ModifierInfos.IsValidIndex(0))
				{
					AddError(FString::Printf(TEXT("ModifierInfos invalid indexes, most likely empty")));
					return;
				}

				const FStormSyncFileModifierInfo FirstModifier = ModifierInfos[0];
				AddInfo(FString::Printf(TEXT("Got modifier: %s"), *FirstModifier.ToString()));
				TestEqual(TEXT("ModifierInfos FirstModifier Op"), FirstModifier.ModifierOperation, EStormSyncModifierOperation::Addition);
				TestEqual(TEXT("ModifierInfos FirstModifier File"), FirstModifier.FileDependency.PackageName, TopLvlFile.PackageName); })
722 Вызывает AfterEach([this] { FString PackageFilePath = BackupFilePath; PackageFilePath.RemoveFromEnd(TEXT(".backup")); if (IFileManager::Get().Copy(*PackageFilePath, *BackupFilePath, true, true) != COPY_OK) { AddError(FString::Printf(TEXT("Wasn't able to copy file %s to %s"), *BackupFilePath, *PackageFilePath)); return; } // Remove backup file if (!IFileManager::Get().Delete(*BackupFilePath, false, true, false)) { AddError(FString::Printf(TEXT("Wasn't able to delete file %s"), *BackupFilePath)); } })
```

<a id="sym-906421"></a>

## END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172202::__anon5683ad172302

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 667 · function

```
END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172202::__anon5683ad172302
```

Лямбда AST · строки 667–690

```
666 Захват лямбды — [this]
668 Объявляет — const FStormSyncFileDependency TopLvlFile = CachedFileDependencies[0];
670 Объявляет — FString PackageFilepath;
671 Если (!FPackageName::DoesPackageExist(TopLvlFile.PackageName.ToString(), &PackageFilepath))
673   Вызывает AddError(FString::Printf(TEXT("Wasn't able to compute package path for %s"), *TopLvlFile.PackageName.ToString()))
674   Завершает вызов без значения
678 Записывает в BackupFilePath значение PackageFilepath + TEXT(".backup")
679 Если (IFileManager::Get().Copy(*BackupFilePath, *PackageFilepath) != COPY_OK)
681   Вызывает AddError(FString::Printf(TEXT("Wasn't able to copy file %s to %s"), *PackageFilepath, *BackupFilePath))
682   Завершает вызов без значения
686 Если (!IFileManager::Get().Delete(*PackageFilepath, false, true, false))
688   Вызывает AddError(FString::Printf(TEXT("Wasn't able to delete file %s"), *PackageFilepath))
```

<a id="sym-906422"></a>

## END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172202::__anon5683ad172402

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 693 · function

```
END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172202::__anon5683ad172402
```

Лямбда AST · строки 693–720

```
692 Захват лямбды — [this]
695 Если (CachedFileDependencies.IsEmpty())
697   Вызывает AddError(FString::Printf(TEXT("Wasn't able to compute file depdencies")))
698   Завершает вызов без значения
701 Объявляет — const FStormSyncFileDependency TopLvlFile = CachedFileDependencies[0];
704 Вызывает AddExpectedError(FString::Printf(TEXT("GetAssetData failed to load assets for %s"), *TopLvlFile.PackageName.ToString()))
707 Объявляет — const TArray<FStormSyncFileModifierInfo> ModifierInfos = FStormSyncCoreUtils::GetSyncFileModifiers(FilesList, CachedFileDependencies);
708 Вызывает TestEqual(TEXT("ModifierInfos ..."), ModifierInfos.Num(), 1)
710 Если (!ModifierInfos.IsValidIndex(0))
712   Вызывает AddError(FString::Printf(TEXT("ModifierInfos invalid indexes, most likely empty")))
713   Завершает вызов без значения
716 Объявляет — const FStormSyncFileModifierInfo FirstModifier = ModifierInfos[0];
717 Вызывает AddInfo(FString::Printf(TEXT("Got modifier: %s"), *FirstModifier.ToString()))
718 Вызывает TestEqual(TEXT("ModifierInfos FirstModifier Op"), FirstModifier.ModifierOperation, EStormSyncModifierOperation::Addition)
719 Вызывает TestEqual(TEXT("ModifierInfos FirstModifier File"), FirstModifier.FileDependency.PackageName, TopLvlFile.PackageName)
```

<a id="sym-906423"></a>

## END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172202::__anon5683ad172502

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 723 · function

```
END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172202::__anon5683ad172502
```

Лямбда AST · строки 723–738

```
722 Захват лямбды — [this]
724 Объявляет — FString PackageFilePath = BackupFilePath;
725 Вызывает PackageFilePath.RemoveFromEnd(TEXT(".backup"))
727 Если (IFileManager::Get().Copy(*PackageFilePath, *BackupFilePath, true, true) != COPY_OK)
729   Вызывает AddError(FString::Printf(TEXT("Wasn't able to copy file %s to %s"), *BackupFilePath, *PackageFilePath))
730   Завершает вызов без значения
734 Если (!IFileManager::Get().Delete(*BackupFilePath, false, true, false))
736   Вызывает AddError(FString::Printf(TEXT("Wasn't able to delete file %s"), *BackupFilePath))
```

<a id="sym-906424"></a>

## END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172602

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 742 · function

```
END_DEFINE_SPEC::__anon5683ad171d02::__anon5683ad172602
```

Лямбда AST · строки 742–744

```
741 Захват лямбды — [this]
743 Вызывает CachedFileDependencies.Empty()
```

<a id="sym-906425"></a>

## END_DEFINE_SPEC::__anon5683ad172702

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncCore.spec.cpp, строка 748 · function

```
END_DEFINE_SPEC::__anon5683ad172702()
```

Лямбда AST · строки 748–753

```
747 Захват лямбды — [this]
749 Объявляет — UStormSyncCoreSettings* Settings = GetMutableDefault<UStormSyncCoreSettings>();
750 Вызывает check(Settings)
752 Записывает в Settings->bExportOnlyGameContent значение bPrevExportOnlyGameContent
```

<a id="sym-906426"></a>

## GetPluginContentPath

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncPackageDescriptor.spec.cpp, строка 24 · function

```
FString GetPluginContentPath(const FString & InPluginName)
```

AST · строки 24–35

```
26 Объявляет — FString ContentPath;
28 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(InPluginName);
29 Если (Plugin.IsValid() && Plugin->IsEnabled())
31   Возвращает Plugin->GetContentDir()
34 Возвращает ContentPath
```

<a id="sym-906427"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncPackageDescriptor.spec.cpp, строка 37 · function

```
END_DEFINE_SPEC(FStormSyncPackageDescriptorSpec)
```

Границы Ctags · строки 37–130

```
41 Вызывает Describe(TEXT("FStormSyncFileDependency::GetDestFilepath"), [this]() { BeforeEach([this]() { if (!IFileManager::Get().DirectoryExists(*TestMountDirectory)) { if (!IFileManager::Get().MakeDirectory(*TestMountDirectory)) { AddError(FString::Printf(TEXT("Failed to create directory %s for automated tests"), *TestMountDirectory)); return; } } // Temporarily mount /StormSyncTests_Temp. FText ErrorText; if (!IStormSyncDrivesModule::Get().RegisterMountPoint(FStormSyncMountPointConfig(TestMountPoint, TestMountDirectory), ErrorText)) { AddError(FString::Printf(TEXT("Failed to mount %s - Error: %s"), *TestMountPoint, *ErrorText.ToString())); } }); It(TEXT("should return expected path, if it is a package from a valid mount point"), [this]() { // Map of PackageNames => ExpectedFilePath TMap<FName, FString> TestCases = { {TEXT("/Game/Foo/Bar"), FPaths::ProjectContentDir() / TEXT("Foo/Bar")}, {TEXT("/StormSync/Foo/Bar"), GetPluginContentPath(TEXT("StormSync")) / TEXT("Foo/Bar")}, {TEXT("/StormSyncTests_Temp/Foo/Bar"), TestMountDirectory / TEXT("Foo/Bar")} }; for (const TPair<FName, FString>& TestCase : TestCases) { FName PackageName = TestCase.Key; FString ExpectedFilepath = TestCase.Value; AddInfo(FString::Printf(TEXT("Testing PackageName: %s, ExpectedFilepath: %s"), *PackageName.ToString(), *ExpectedFilepath)); FText ErrorText; FString DestFilepath = FStormSyncFileDependency::GetDestFilepath(PackageName, ErrorText); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); if (!ErrorText.IsEmpty()) { AddError(ErrorText.ToString()); } TestTrue(FString::Printf(TEXT("Has expected filepath for %s"), *PackageName.ToString()), FPaths::IsSamePath(DestFilepath, ExpectedFilepath)); } }); It(TEXT("should reject package paths that escape mounted points via path traversal (UE-368657)"), [this]() { // A malformed/malicious .spak file can contain PackageName entries containing ../ sequences to escape // the project's mount points and write to arbitrary locations on disk. GetDestFilepath // must return an empty path and a populated failure reason for any such input. const TArray<FName> TestPackageNames = { TEXT("/Game/../../Foo/Bar"), TEXT("/StormSyncTests_Temp/../../Foo/Bar"), TEXT("/StormSync/../../Foo/Bar") }; for (const FName& PackageName : TestPackageNames) { AddInfo(FString::Printf(TEXT("Testing malicious/malformed PackageName: %s"), *PackageName.ToString())); FText ErrorText; const FString DestFilepath = FStormSyncFileDependency::GetDestFilepath(PackageName, ErrorText); TestTrue(FString::Printf(TEXT("DestFilepath is empty for traversal attempt %s"), *PackageName.ToString()), DestFilepath.IsEmpty()); TestFalse(FString::Printf(TEXT("ErrorText is set for traversal attempt %s"), *PackageName.ToString()), ErrorText.IsEmpty()); } }); AfterEach([this]() { FText ErrorText; if (!IStormSyncDrivesModule::Get().UnregisterMountPoint(FStormSyncMountPointConfig(TestMountPoint, TestMountDirectory), ErrorText)) { AddError(FString::Printf(TEXT("Failed to unmount %s - Error: %s"), *TestMountDirectory, *ErrorText.ToString())); return; } if (IFileManager::Get().DirectoryExists(*TestMountDirectory)) { if (!IFileManager::Get().DeleteDirectory(*TestMountDirectory)) { AddError(FString::Printf(TEXT("Failed to delete directory %s for automated tests"), *TestMountDirectory)); } } }); })
```

<a id="sym-906428"></a>

## END_DEFINE_SPEC::__anona48f57590102

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncPackageDescriptor.spec.cpp, строка 42 · function

```
END_DEFINE_SPEC::__anona48f57590102()
```

Лямбда AST · строки 42–129

```
41 Захват лямбды — [this]
43 Вызывает BeforeEach([this]() { if (!IFileManager::Get().DirectoryExists(*TestMountDirectory)) { if (!IFileManager::Get().MakeDirectory(*TestMountDirectory)) { AddError(FString::Printf(TEXT("Failed to create directory %s for automated tests"), *TestMountDirectory)); return; } } // Temporarily mount /StormSyncTests_Temp. FText ErrorText; if (!IStormSyncDrivesModule::Get().RegisterMountPoint(FStormSyncMountPointConfig(TestMountPoint, TestMountDirectory), ErrorText)) { AddError(FString::Printf(TEXT("Failed to mount %s - Error: %s"), *TestMountPoint, *ErrorText.ToString())); } })
62 Вызывает It(TEXT("should return expected path, if it is a package from a valid mount point"), [this]() { // Map of PackageNames => ExpectedFilePath TMap<FName, FString> TestCases = { {TEXT("/Game/Foo/Bar"), FPaths::ProjectContentDir() / TEXT("Foo/Bar")}, {TEXT("/StormSync/Foo/Bar"), GetPluginContentPath(TEXT("StormSync")) / TEXT("Foo/Bar")}, {TEXT("/StormSyncTests_Temp/Foo/Bar"), TestMountDirectory / TEXT("Foo/Bar")} }; for (const TPair<FName, FString>& TestCase : TestCases) { FName PackageName = TestCase.Key; FString ExpectedFilepath = TestCase.Value; AddInfo(FString::Printf(TEXT("Testing PackageName: %s, ExpectedFilepath: %s"), *PackageName.ToString(), *ExpectedFilepath)); FText ErrorText; FString DestFilepath = FStormSyncFileDependency::GetDestFilepath(PackageName, ErrorText); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); if (!ErrorText.IsEmpty()) { AddError(ErrorText.ToString()); } TestTrue(FString::Printf(TEXT("Has expected filepath for %s"), *PackageName.ToString()), FPaths::IsSamePath(DestFilepath, ExpectedFilepath)); } })
91 Вызывает It(TEXT("should reject package paths that escape mounted points via path traversal (UE-368657)"), [this]() { // A malformed/malicious .spak file can contain PackageName entries containing ../ sequences to escape // the project's mount points and write to arbitrary locations on disk. GetDestFilepath // must return an empty path and a populated failure reason for any such input. const TArray<FName> TestPackageNames = { TEXT("/Game/../../Foo/Bar"), TEXT("/StormSyncTests_Temp/../../Foo/Bar"), TEXT("/StormSync/../../Foo/Bar") }; for (const FName& PackageName : TestPackageNames) { AddInfo(FString::Printf(TEXT("Testing malicious/malformed PackageName: %s"), *PackageName.ToString())); FText ErrorText; const FString DestFilepath = FStormSyncFileDependency::GetDestFilepath(PackageName, ErrorText); TestTrue(FString::Printf(TEXT("DestFilepath is empty for traversal attempt %s"), *PackageName.ToString()), DestFilepath.IsEmpty()); TestFalse(FString::Printf(TEXT("ErrorText is set for traversal attempt %s"), *PackageName.ToString()), ErrorText.IsEmpty()); } })
112 Вызывает AfterEach([this]() { FText ErrorText; if (!IStormSyncDrivesModule::Get().UnregisterMountPoint(FStormSyncMountPointConfig(TestMountPoint, TestMountDirectory), ErrorText)) { AddError(FString::Printf(TEXT("Failed to unmount %s - Error: %s"), *TestMountDirectory, *ErrorText.ToString())); return; } if (IFileManager::Get().DirectoryExists(*TestMountDirectory)) { if (!IFileManager::Get().DeleteDirectory(*TestMountDirectory)) { AddError(FString::Printf(TEXT("Failed to delete directory %s for automated tests"), *TestMountDirectory)); } } })
```

<a id="sym-906429"></a>

## END_DEFINE_SPEC::__anona48f57590102::__anona48f57590202

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncPackageDescriptor.spec.cpp, строка 44 · function

```
END_DEFINE_SPEC::__anona48f57590102::__anona48f57590202()
```

Лямбда AST · строки 44–60

```
43 Захват лямбды — [this]
45 Если (!IFileManager::Get().DirectoryExists(*TestMountDirectory))
47   Если (!IFileManager::Get().MakeDirectory(*TestMountDirectory))
49     Вызывает AddError(FString::Printf(TEXT("Failed to create directory %s for automated tests"), *TestMountDirectory))
50     Завершает вызов без значения
55 Объявляет — FText ErrorText;
56 Если (!IStormSyncDrivesModule::Get().RegisterMountPoint(FStormSyncMountPointConfig(TestMountPoint, TestMountDirectory), ErrorText))
58   Вызывает AddError(FString::Printf(TEXT("Failed to mount %s - Error: %s"), *TestMountPoint, *ErrorText.ToString()))
```

<a id="sym-906430"></a>

## END_DEFINE_SPEC::__anona48f57590102::__anona48f57590302

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncPackageDescriptor.spec.cpp, строка 63 · function

```
END_DEFINE_SPEC::__anona48f57590102::__anona48f57590302()
```

Лямбда AST · строки 63–89

```
62 Захват лямбды — [this]
65 Объявляет — TMap<FName, FString> TestCases = { {TEXT("/Game/Foo/Bar"), FPaths::ProjectContentDir() / TEXT("Foo/Bar")}, {TEXT("/StormSync/Foo/Bar"), GetPluginContentPath(TEXT("StormSync")) / TEXT("Foo/Bar")}, {TEXT("/StormSyncTests_Temp/Foo/Bar"), TestMountDirectory / TEXT("Foo/Bar")} };
71 Перебор — for (const TPair<FName, FString>& TestCase : TestCases)
73   Объявляет — FName PackageName = TestCase.Key;
74   Объявляет — FString ExpectedFilepath = TestCase.Value;
76   Вызывает AddInfo(FString::Printf(TEXT("Testing PackageName: %s, ExpectedFilepath: %s"), *PackageName.ToString(), *ExpectedFilepath))
78   Объявляет — FText ErrorText;
79   Объявляет — FString DestFilepath = FStormSyncFileDependency::GetDestFilepath(PackageName, ErrorText);
81   Вызывает TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty())
82   Если (!ErrorText.IsEmpty())
84     Вызывает AddError(ErrorText.ToString())
87   Вызывает TestTrue(FString::Printf(TEXT("Has expected filepath for %s"), *PackageName.ToString()), FPaths::IsSamePath(DestFilepath, ExpectedFilepath))
```

<a id="sym-906431"></a>

## END_DEFINE_SPEC::__anona48f57590102::__anona48f57590402

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncPackageDescriptor.spec.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anona48f57590102::__anona48f57590402()
```

Лямбда AST · строки 92–110

```
91 Захват лямбды — [this]
96 Объявляет — const TArray<FName> TestPackageNames = { TEXT("/Game/../../Foo/Bar"), TEXT("/StormSyncTests_Temp/../../Foo/Bar"), TEXT("/StormSync/../../Foo/Bar") };
101 Перебор — for (const FName& PackageName : TestPackageNames)
103   Вызывает AddInfo(FString::Printf(TEXT("Testing malicious/malformed PackageName: %s"), *PackageName.ToString()))
105   Объявляет — FText ErrorText;
106   Объявляет — const FString DestFilepath = FStormSyncFileDependency::GetDestFilepath(PackageName, ErrorText);
107   Вызывает TestTrue(FString::Printf(TEXT("DestFilepath is empty for traversal attempt %s"), *PackageName.ToString()), DestFilepath.IsEmpty())
108   Вызывает TestFalse(FString::Printf(TEXT("ErrorText is set for traversal attempt %s"), *PackageName.ToString()), ErrorText.IsEmpty())
```

<a id="sym-906432"></a>

## END_DEFINE_SPEC::__anona48f57590102::__anona48f57590502

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/Private/StormSyncPackageDescriptor.spec.cpp, строка 113 · function

```
END_DEFINE_SPEC::__anona48f57590102::__anona48f57590502()
```

Лямбда AST · строки 113–128

```
112 Захват лямбды — [this]
114 Объявляет — FText ErrorText;
115 Если (!IStormSyncDrivesModule::Get().UnregisterMountPoint(FStormSyncMountPointConfig(TestMountPoint, TestMountDirectory), ErrorText))
117   Вызывает AddError(FString::Printf(TEXT("Failed to unmount %s - Error: %s"), *TestMountDirectory, *ErrorText.ToString()))
118   Завершает вызов без значения
121 Если (IFileManager::Get().DirectoryExists(*TestMountDirectory))
123   Если (!IFileManager::Get().DeleteDirectory(*TestMountDirectory))
125     Вызывает AddError(FString::Printf(TEXT("Failed to delete directory %s for automated tests"), *TestMountDirectory))
```

<a id="sym-906433"></a>

## FStormSyncPullMessageService::FStormSyncPullMessageService

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 17 · function

```
FStormSyncPullMessageService::FStormSyncPullMessageService(const TSharedPtr<IStormSyncTransportLocalEndpoint,ESPMode::ThreadSafe> InLocalEndpoint)
```

AST · строки 17–20

```
18 Инициализирует — : LocalEndpointWeak(InLocalEndpoint)
19 Пустое тело функции.
```

<a id="sym-906434"></a>

## FStormSyncPullMessageService::~FStormSyncPullMessageService

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 22 · function

```
FStormSyncPullMessageService::~FStormSyncPullMessageService()
```

Передаёт управление PendingResponseHandlers.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает PendingResponseHandlers.Empty()
```

<a id="sym-906435"></a>

## FStormSyncPullMessageService::InitializeMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 27 · function

```
void FStormSyncPullMessageService::InitializeMessageEndpoint(FMessageEndpointBuilder & InEndpointBuilder)
```

AST · строки 27–32

```
29 Вызывает InEndpointBuilder .Handling<FStormSyncTransportPullRequest>(this, &FStormSyncPullMessageService::HandlePullRequestMessage) .Handling<FStormSyncTransportPullResponse>(this, &FStormSyncPullMessageService::HandlePullResponseMessage)
```

<a id="sym-906436"></a>

## FStormSyncPullMessageService::RequestPullPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 34 · function

```
void FStormSyncPullMessageService::RequestPullPackages(const FMessageAddress & InRemoteAddress,const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FOnStormSyncPullComplete & InDoneDelegate)
```

AST · строки 34–111

```
36 Объявляет — FMessageAddress MessageAddress = InRemoteAddress;
37 Объявляет — TArray<FName> LocalPackageNames = InPackageNames;
38 Объявляет — FStormSyncPackageDescriptor LocalPackageDescriptor = InPackageDescriptor;
40 Объявляет — TWeakPtr<FStormSyncPullMessageService, ESPMode::ThreadSafe> LocalWeakThis(SharedThis(this));
42 Объявляет — constexpr bool bShouldValidatePackages = false;
43 Вызывает FStormSyncCoreUtils::GetAvaFileDependenciesAsync(InPackageNames, bShouldValidatePackages) .Then([LocalWeakThis, PackageNames = MoveTemp(LocalPackageNames), PackageDescriptor = MoveTemp(LocalPackageDescriptor), Recipient = MoveTemp(MessageAddress), InDoneDelegate](const TFuture<TArray<FStormSyncFileDependency>> Result) { const TSharedPtr<FStormSyncPullMessageService, ESPMode::ThreadSafe> LocalThis = LocalWeakThis.Pin(); if (!LocalThis) { return; } const TArray<FStormSyncFileDependency> FileDependencies = Result.Get(); // Validate we have at least some file dependencies that were resolved if (FileDependencies.IsEmpty()) { const FText ErrorText = LOCTEXT("FileDependencies_Error", "Error before pulling: File dependencies array is empty, something went wrong"); UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::RequestPullPackages - %ls", *ErrorText.ToString()); FStormSyncTransportPullResponse Payload = LocalThis->CreatePullResponsePayload(PackageNames, PackageDescriptor); Payload.Status = EStormSyncResponseResult::Error; Payload.StatusText = ErrorText; InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncTransportPullResponse>(Payload)); return; } const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = LocalThis->GetMessageEndpoint(); if (!MessageEndpoint.IsValid()) { const FText ErrorText = LOCTEXT("InvalidMessageEndpoint_Error", "Error before pulling: Unable to get message endpoint"); UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::RequestPullPackages - %ls", *ErrorText.ToString()); FStormSyncTransportPullResponse Payload = LocalThis->CreatePullResponsePayload(PackageNames, PackageDescriptor); Payload.Status = EStormSyncResponseResult::Error; Payload.StatusText = ErrorText; InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncTransportPullResponse>(Payload)); return; } // Build sync request message that is going to be sent over the network for a specific recipient TUniquePtr<FStormSyncTransportPullRequest> PullRequestMessage(FMessageEndpoint::MakeMessage<FStormSyncTransportPullRequest>(PackageNames, PackageDescriptor)); if (!PullRequestMessage.IsValid()) { const FText ErrorText = LOCTEXT("InvalidPullRequestMessage_Error", "Error before pulling: Pull request message is invalid"); UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::RequestPullPackages - %ls", *ErrorText.ToString()); FStormSyncTransportPullResponse Payload = LocalThis->CreatePullResponsePayload(PackageNames, PackageDescriptor); Payload.Status = EStormSyncResponseResult::Error; Payload.StatusText = ErrorText; InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncTransportPullResponse>(Payload)); return; } // Store completion callback for later invocation when receiving back a pull response LocalThis->AddResponseHandler(PullRequestMessage->MessageId, InDoneDelegate); PullRequestMessage->PackageDescriptor.Dependencies = FileDependencies; // Fill in Pull Request Message with network info for this device PullRequestMessage->HostName = FStormSyncTransportNetworkUtils::GetServerName(); PullRequestMessage->HostAddress = FStormSyncTransportNetworkUtils::GetCurrentTcpServerEndpointAddress(); PullRequestMessage->HostAdapterAddresses = FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses(); UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::RequestPullPackages - FileDependencies: %d", FileDependencies.Num()); UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::RequestPullPackages - Message: %ls", *PullRequestMessage->ToString()); UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::RequestPullPackages - Syncing package descriptor %ls", *PullRequestMessage->PackageDescriptor.ToString()); MessageEndpoint->Send(PullRequestMessage.Release(), Recipient); })
```

<a id="sym-906437"></a>

## FStormSyncPullMessageService::RequestPullPackages::__anon0550a7b40102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 45 · function

```
FStormSyncPullMessageService::RequestPullPackages::__anon0550a7b40102(const TFuture<TArray<FStormSyncFileDependency>> Result)
```

Лямбда AST · строки 45–110

```
44 Захват лямбды — [LocalWeakThis, PackageNames = MoveTemp(LocalPackageNames), PackageDescriptor = MoveTemp(LocalPackageDescriptor), Recipient = MoveTemp(MessageAddress), InDoneDelegate]
46 Объявляет — const TSharedPtr<FStormSyncPullMessageService, ESPMode::ThreadSafe> LocalThis = LocalWeakThis.Pin();
47 Если (!LocalThis)
49   Завершает вызов без значения
52 Объявляет — const TArray<FStormSyncFileDependency> FileDependencies = Result.Get();
55 Если (FileDependencies.IsEmpty())
57   Объявляет — const FText ErrorText = LOCTEXT("FileDependencies_Error", "Error before pulling: File dependencies array is empty, something went wrong");
58   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::RequestPullPackages - %ls", *ErrorText.ToString())
60   Объявляет — FStormSyncTransportPullResponse Payload = LocalThis->CreatePullResponsePayload(PackageNames, PackageDescriptor);
61   Записывает в Payload.Status значение EStormSyncResponseResult::Error
62   Записывает в Payload.StatusText значение ErrorText
63   Вызывает InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncTransportPullResponse>(Payload))
64   Завершает вызов без значения
67 Объявляет — const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = LocalThis->GetMessageEndpoint();
68 Если (!MessageEndpoint.IsValid())
70   Объявляет — const FText ErrorText = LOCTEXT("InvalidMessageEndpoint_Error", "Error before pulling: Unable to get message endpoint");
71   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::RequestPullPackages - %ls", *ErrorText.ToString())
73   Объявляет — FStormSyncTransportPullResponse Payload = LocalThis->CreatePullResponsePayload(PackageNames, PackageDescriptor);
74   Записывает в Payload.Status значение EStormSyncResponseResult::Error
75   Записывает в Payload.StatusText значение ErrorText
76   Вызывает InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncTransportPullResponse>(Payload))
77   Завершает вызов без значения
81 Объявляет — TUniquePtr<FStormSyncTransportPullRequest> PullRequestMessage(FMessageEndpoint::MakeMessage<FStormSyncTransportPullRequest>(PackageNames, PackageDescriptor));
82 Если (!PullRequestMessage.IsValid())
84   Объявляет — const FText ErrorText = LOCTEXT("InvalidPullRequestMessage_Error", "Error before pulling: Pull request message is invalid");
85   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::RequestPullPackages - %ls", *ErrorText.ToString())
87   Объявляет — FStormSyncTransportPullResponse Payload = LocalThis->CreatePullResponsePayload(PackageNames, PackageDescriptor);
88   Записывает в Payload.Status значение EStormSyncResponseResult::Error
89   Записывает в Payload.StatusText значение ErrorText
90   Вызывает InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncTransportPullResponse>(Payload))
92   Завершает вызов без значения
96 Вызывает LocalThis->AddResponseHandler(PullRequestMessage->MessageId, InDoneDelegate)
98 Записывает в PullRequestMessage->PackageDescriptor.Dependencies значение FileDependencies
101 Записывает в PullRequestMessage->HostName значение FStormSyncTransportNetworkUtils::GetServerName()
102 Записывает в PullRequestMessage->HostAddress значение FStormSyncTransportNetworkUtils::GetCurrentTcpServerEndpointAddress()
103 Записывает в PullRequestMessage->HostAdapterAddresses значение FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses()
105 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::RequestPullPackages - FileDependencies: %d", FileDependencies.Num())
106 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::RequestPullPackages - Message: %ls", *PullRequestMessage->ToString())
107 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::RequestPullPackages - Syncing package descriptor %ls", *PullRequestMessage->PackageDescriptor.ToString())
109 Вызывает MessageEndpoint->Send(PullRequestMessage.Release(), Recipient)
```

<a id="sym-906438"></a>

## FStormSyncPullMessageService::AbortPullRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 113 · function

```
void FStormSyncPullMessageService::AbortPullRequest(const FGuid & InPullRequestId)
```

AST · строки 113–117

```
115 Объявляет — FScopeLock ScopeLock(&HandlersCriticalSection);
116 Вызывает PendingResponseHandlers.Remove(InPullRequestId)
```

<a id="sym-906439"></a>

## FStormSyncPullMessageService::AddResponseHandler

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 119 · function

```
void FStormSyncPullMessageService::AddResponseHandler(const FGuid & InId,const FOnStormSyncPullComplete & InDelegate)
```

AST · строки 119–123

```
121 Объявляет — FScopeLock ScopeLock(&HandlersCriticalSection);
122 Вызывает PendingResponseHandlers.Add(InId, InDelegate)
```

<a id="sym-906440"></a>

## FStormSyncPullMessageService::HandlePullRequestMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 125 · function

```
void FStormSyncPullMessageService::HandlePullRequestMessage(const FStormSyncTransportPullRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

AST · строки 125–226

```
127 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::HandlePullRequestMessage - Received pull request Message from %ls (%ls)", *InMessageContext->GetSender().ToString(), *InMessage.ToString())
132 Объявляет — FStormSyncTransportPullRequest PullRequestMessage = InMessage;
133 Объявляет — TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> LocalMessageEndpoint = GetMessageEndpoint();
134 Объявляет — FMessageAddress SenderAddress = InMessageContext->GetSender();
136 Объявляет — TWeakPtr<FStormSyncPullMessageService, ESPMode::ThreadSafe> LocalWeakThis(SharedThis(this));
138 Объявляет — FText ValidationErrorText;
140 Если (!ValidateIncomingPullMessage(InMessage, ValidationErrorText))
142   Объявляет — FStormSyncTransportPullResponse Payload = CreatePullResponsePayload(InMessage);
143   Записывает в Payload.Status значение EStormSyncResponseResult::Error
144   Записывает в Payload.StatusText значение ValidationErrorText
145   Вызывает SendPullResponse(Payload, SenderAddress)
146   Завершает вызов без значения
149 Вызывает Async(EAsyncExecution::Thread, [LocalWeakThis, IncomingMessage = MoveTemp(PullRequestMessage), RemoteAddress = MoveTemp(SenderAddress)]() { const TSharedPtr<FStormSyncPullMessageService, ESPMode::ThreadSafe> LocalThis = LocalWeakThis.Pin(); if (!LocalThis) { return; } const TSharedPtr<FStormSyncTransportClientEndpoint> LocalEndpoint = LocalThis->GetLocalEndpoint(); if (!LocalEndpoint.IsValid()) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::HandlePullRequestMessage - Invalid local endpoint."); return; } // Prepare response message payload FStormSyncTransportPullResponse Response = LocalThis->CreatePullResponsePayload(IncomingMessage, true); UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::HandlePullRequestMessage - Initializing tcp connection for %ls and message: %ls", *RemoteAddress.ToString(), *Response.ToString() ); // Case of no modifiers (both remote in sync), early out and respond with payload if (Response.Modifiers.IsEmpty()) { const FText ErrorText = LOCTEXT("State_In_Sync", "Detected empty list of modifiers, meaning assets are in the same state."); UE_LOGF(LogStormSyncClient, Display, "\t FStormSyncPullMessageService::HandlePullRequestMessage - %ls", *ErrorText.ToString()); // No modifiers found, meaning both ends are in sync Response.Status = EStormSyncResponseResult::Success; Response.StatusText = ErrorText; LocalThis->SendPullResponse(Response, RemoteAddress); return; } TSharedPtr<FStormSyncTransportClientSocket> Connection; // Delegate to catch up any errors during pak buffer creation that happens in a background thread const FOnStormSyncSendBufferCallback DoneDelegate = FOnStormSyncSendBufferCallback::CreateLambda([Connection, IncomingMessage, LocalThis, RemoteAddress](const TSharedPtr<FStormSyncSendingBufferPayload>& Payload) { check(Payload.IsValid()); check(LocalThis.IsValid()); // If text is non empty, indicates an error happened if (!Payload->bSuccess) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::HandlePullRequestMessage - %ls", *Payload->ErrorText.ToString()); // Got an error, send it back to remote requester FStormSyncTransportPullResponse ErrorResponse = LocalThis->CreatePullResponsePayload(IncomingMessage); ErrorResponse.Status = EStormSyncResponseResult::Error; ErrorResponse.StatusText = Payload->ErrorText; LocalThis->SendPullResponse(ErrorResponse, RemoteAddress); } }); LocalEndpoint->StartSendingBuffer(Response, Connection, DoneDelegate); if (!Connection.IsValid()) { const FText ErrorText = LOCTEXT("Error_Active_Connection", "Returned active connection is invalid from endpoint StartSendingBuffer()"); UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::HandlePullRequestMessage - %ls", *ErrorText.ToString()); // Something went wrong with the tcp connection, send it back as an error to remote requester FStormSyncTransportPullResponse ErrorResponse = LocalThis->CreatePullResponsePayload(IncomingMessage); ErrorResponse.Status = EStormSyncResponseResult::Error; ErrorResponse.StatusText = ErrorText; LocalThis->SendPullResponse(ErrorResponse, RemoteAddress); return; } // Bind to transfer complete delegate, when tcp transfer is done Connection->OnTransferComplete().BindThreadSafeSP(LocalThis.Get(), &FStormSyncPullMessageService::HandleTransferComplete, Response, RemoteAddress); })
```

<a id="sym-906441"></a>

## FStormSyncPullMessageService::HandlePullRequestMessage::__anon0550a7b40202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 150 · function

```
FStormSyncPullMessageService::HandlePullRequestMessage::__anon0550a7b40202()
```

Лямбда AST · строки 150–225

```
149 Захват лямбды — [LocalWeakThis, IncomingMessage = MoveTemp(PullRequestMessage), RemoteAddress = MoveTemp(SenderAddress)]
151 Объявляет — const TSharedPtr<FStormSyncPullMessageService, ESPMode::ThreadSafe> LocalThis = LocalWeakThis.Pin();
152 Если (!LocalThis)
154   Завершает вызов без значения
157 Объявляет — const TSharedPtr<FStormSyncTransportClientEndpoint> LocalEndpoint = LocalThis->GetLocalEndpoint();
158 Если (!LocalEndpoint.IsValid())
160   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::HandlePullRequestMessage - Invalid local endpoint.")
161   Завершает вызов без значения
165 Объявляет — FStormSyncTransportPullResponse Response = LocalThis->CreatePullResponsePayload(IncomingMessage, true);
167 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::HandlePullRequestMessage - Initializing tcp connection for %ls and message: %ls", *RemoteAddress.ToString(), *Response.ToString() )
175 Если (Response.Modifiers.IsEmpty())
177   Объявляет — const FText ErrorText = LOCTEXT("State_In_Sync", "Detected empty list of modifiers, meaning assets are in the same state.");
178   Вызывает UE_LOGF(LogStormSyncClient, Display, "\t FStormSyncPullMessageService::HandlePullRequestMessage - %ls", *ErrorText.ToString())
181   Записывает в Response.Status значение EStormSyncResponseResult::Success
182   Записывает в Response.StatusText значение ErrorText
184   Вызывает LocalThis->SendPullResponse(Response, RemoteAddress)
185   Завершает вызов без значения
188 Объявляет — TSharedPtr<FStormSyncTransportClientSocket> Connection;
191 Объявляет — const FOnStormSyncSendBufferCallback DoneDelegate = FOnStormSyncSendBufferCallback::CreateLambda([Connection, IncomingMessage, LocalThis, RemoteAddress](const TSharedPtr<FStormSyncSendingBufferPayload>& Payload) { check(Payload.IsValid()); check(LocalThis.IsValid()); // If text is non empty, indicates an error happened if (!Payload->bSuccess) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::HandlePullRequestMessage - %ls", *Payload->ErrorText.ToString()); // Got an error, send it back to remote requester FStormSyncTransportPullResponse ErrorResponse = LocalThis->CreatePullResponsePayload(IncomingMessage); ErrorResponse.Status = EStormSyncResponseResult::Error; ErrorResponse.StatusText = Payload->ErrorText; LocalThis->SendPullResponse(ErrorResponse, RemoteAddress); } });
209 Вызывает LocalEndpoint->StartSendingBuffer(Response, Connection, DoneDelegate)
210 Если (!Connection.IsValid())
212   Объявляет — const FText ErrorText = LOCTEXT("Error_Active_Connection", "Returned active connection is invalid from endpoint StartSendingBuffer()");
213   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::HandlePullRequestMessage - %ls", *ErrorText.ToString())
216   Объявляет — FStormSyncTransportPullResponse ErrorResponse = LocalThis->CreatePullResponsePayload(IncomingMessage);
217   Записывает в ErrorResponse.Status значение EStormSyncResponseResult::Error
218   Записывает в ErrorResponse.StatusText значение ErrorText
219   Вызывает LocalThis->SendPullResponse(ErrorResponse, RemoteAddress)
220   Завершает вызов без значения
224 Вызывает Connection->OnTransferComplete().BindThreadSafeSP(LocalThis.Get(), &FStormSyncPullMessageService::HandleTransferComplete, Response, RemoteAddress)
```

<a id="sym-906442"></a>

## FStormSyncPullMessageService::HandlePullRequestMessage::__anon0550a7b40202::__anon0550a7b40302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 192 · function

```
FStormSyncPullMessageService::HandlePullRequestMessage::__anon0550a7b40202::__anon0550a7b40302(const TSharedPtr<FStormSyncSendingBufferPayload>& Payload)
```

Лямбда AST · строки 192–207

```
191 Захват лямбды — [Connection, IncomingMessage, LocalThis, RemoteAddress]
193 Вызывает check(Payload.IsValid())
194 Вызывает check(LocalThis.IsValid())
197 Если (!Payload->bSuccess)
199   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::HandlePullRequestMessage - %ls", *Payload->ErrorText.ToString())
202   Объявляет — FStormSyncTransportPullResponse ErrorResponse = LocalThis->CreatePullResponsePayload(IncomingMessage);
203   Записывает в ErrorResponse.Status значение EStormSyncResponseResult::Error
204   Записывает в ErrorResponse.StatusText значение Payload->ErrorText
205   Вызывает LocalThis->SendPullResponse(ErrorResponse, RemoteAddress)
```

<a id="sym-906443"></a>

## FStormSyncPullMessageService::HandlePullResponseMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 228 · function

```
void FStormSyncPullMessageService::HandlePullResponseMessage(const FStormSyncTransportPullResponse & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

AST · строки 228–239

```
230 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::HandlePullResponseMessage - Sender: %ls, Message: %ls", *InMessageContext->GetSender().ToString(), *InMessage.ToString())
232 Объявляет — FScopeLock ScopeLock(&HandlersCriticalSection);
233 Объявляет — const FOnStormSyncPullComplete* ResponseHandler = PendingResponseHandlers.Find(InMessage.MessageId);
234 Если (ResponseHandler && ResponseHandler->IsBound())
236   Вызывает ResponseHandler->Execute(MakeShared<FStormSyncTransportPullResponse>(InMessage))
237   Вызывает PendingResponseHandlers.Remove(InMessage.MessageId)
```

<a id="sym-906444"></a>

## FStormSyncPullMessageService::HandleTransferComplete

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 241 · function

```
void FStormSyncPullMessageService::HandleTransferComplete(const FStormSyncTransportPullResponse InResponseMessage,const FMessageAddress InRemoteAddress) const
```

AST · строки 241–249

```
243 Объявляет — FStormSyncTransportPullResponse Response = InResponseMessage;
244 Записывает в Response.Status значение EStormSyncResponseResult::Success
245 Записывает в Response.StatusText значение FText::Format(LOCTEXT("Pull_Success_TransferComplete", "Successfully pulled {0} package names"), FText::AsNumber(InResponseMessage.PackageNames.Num()))
247 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::HandleTransferComplete - TCP transfer done for message with ID: %ls (Remote: %ls)", *Response.MessageId.ToString(), *InRemoteAddress.ToString())
248 Вызывает SendPullResponse(Response, InRemoteAddress)
```

<a id="sym-906445"></a>

## FStormSyncPullMessageService::SendPullResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 251 · function

```
void FStormSyncPullMessageService::SendPullResponse(const FStormSyncTransportPullResponse & InResponsePayload,const FMessageAddress & InRemoteAddress) const
```

AST · строки 251–278

```
253 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::SendPullResponse - Sending to remote %ls payload: %ls", *InRemoteAddress.ToString(), *InResponsePayload.ToString())
255 Объявляет — const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = GetMessageEndpoint();
256 Если (!MessageEndpoint.IsValid())
258   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::SendPullResponse - Unable to get client message endpoint (trying sending to remote: %ls)", *InRemoteAddress.ToString())
259   Завершает вызов без значения
262 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::SendPullResponse - Sending Pull Response with ID: %ls (Remote: %ls) - Message: %ls", *InResponsePayload.MessageId.ToString(), *InRemoteAddress.ToString(), *InResponsePayload.ToString() )
270 Объявляет — TUniquePtr<FStormSyncTransportPullResponse> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportPullResponse>(InResponsePayload));
271 Если (!Message.IsValid())
273   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPullMessageService::SendPullResponse - Pull response message is invalid")
274   Завершает вызов без значения
277 Вызывает MessageEndpoint->Send(Message.Release(), InRemoteAddress)
```

<a id="sym-906446"></a>

## FStormSyncPullMessageService::ValidateIncomingPullMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 280 · function

```
bool FStormSyncPullMessageService::ValidateIncomingPullMessage(const FStormSyncTransportPullRequest & InMessage,FText & OutErrorText) const
```

AST · строки 280–315

```
282 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::ValidateIncomingPullMessage - Validate incoming pull message: %ls", *InMessage.ToString())
284 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPullMessageService::ValidateIncomingPullMessage - Checking for missing package names on disk ... (%ls)", *InMessage.ToString())
286 Объявляет — TArray<FName> PackageNames = InMessage.PackageNames;
287 Объявляет — TArray<FString> MissingPackageNames;
289 Перебор — for (const FName& PackageName : PackageNames)
291   Если (!FPackageName::DoesPackageExist(PackageName.ToString()))
293     Вызывает MissingPackageNames.AddUnique(PackageName.ToString())
297 Если (!MissingPackageNames.IsEmpty())
299   Если (MissingPackageNames.Num() == 1)
301     Вызывает check(MissingPackageNames.IsValidIndex(0))
302     Объявляет — const FString PackageName = MissingPackageNames[0];
303     Записывает в OutErrorText значение FText::Format(LOCTEXT("Missing_Package_OnDisk", "Requesting a pull on package \"{0}\" which does not exist on disk"), FText::FromString(PackageName))
305   Иначе
307     Объявляет — const FString DisplayPackageNames = FString::Join(MissingPackageNames, TEXT(", "));
308     Записывает в OutErrorText значение FText::Format(LOCTEXT("Missing_Packages_OnDisk", "Requesting a pull on packages \"{0}\" which do not exist on disk"), FText::FromString(DisplayPackageNames))
311   Возвращает false
314 Возвращает true
```

<a id="sym-906447"></a>

## FStormSyncPullMessageService::CreatePullResponsePayload

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 317 · function

```
FStormSyncTransportPullResponse FStormSyncPullMessageService::CreatePullResponsePayload(const FStormSyncTransportPullRequest & InPullMessage,const bool bInWithModifiers)
```

AST · строки 317–336

```
319 Объявляет — FStormSyncTransportPullResponse Payload = FStormSyncTransportPullResponse(InPullMessage.MessageId);
321 Записывает в Payload.PackageNames значение InPullMessage.PackageNames
322 Записывает в Payload.PackageDescriptor значение InPullMessage.PackageDescriptor
325 Записывает в Payload.HostName значение InPullMessage.HostName
326 Записывает в Payload.HostAddress значение InPullMessage.HostAddress
327 Записывает в Payload.HostAdapterAddresses значение InPullMessage.HostAdapterAddresses
329 Если (bInWithModifiers)
332   Записывает в Payload.Modifiers значение FStormSyncCoreUtils::GetSyncFileModifiers(InPullMessage.PackageNames, InPullMessage.PackageDescriptor.Dependencies)
335 Возвращает Payload
```

<a id="sym-906448"></a>

## FStormSyncPullMessageService::CreatePullResponsePayload

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 338 · function

```
FStormSyncTransportPullResponse FStormSyncPullMessageService::CreatePullResponsePayload(const TArray<FName> & InPackageNames,const FStormSyncPackageDescriptor & InPackageDescriptor)
```

AST · строки 338–350

```
340 Объявляет — FStormSyncTransportPullResponse Payload = FStormSyncTransportPullResponse(FGuid::NewGuid());
341 Записывает в Payload.PackageNames значение InPackageNames
342 Записывает в Payload.PackageDescriptor значение InPackageDescriptor
345 Записывает в Payload.HostName значение FStormSyncTransportNetworkUtils::GetServerName()
346 Записывает в Payload.HostAddress значение FStormSyncTransportNetworkUtils::GetCurrentTcpServerEndpointAddress()
347 Записывает в Payload.HostAdapterAddresses значение FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses()
349 Возвращает Payload
```

<a id="sym-906449"></a>

## FStormSyncPullMessageService::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 352 · function

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FStormSyncPullMessageService::GetMessageEndpoint() const
```

AST · строки 352–360

```
354 Если (const TSharedPtr<IStormSyncTransportLocalEndpoint> LocalEndpoint = GetLocalEndpoint())
356   Возвращает LocalEndpoint->GetMessageEndpoint()
359 Возвращает nullptr
```

<a id="sym-906450"></a>

## FStormSyncPullMessageService::GetLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.cpp, строка 362 · function

```
TSharedPtr<FStormSyncTransportClientEndpoint> FStormSyncPullMessageService::GetLocalEndpoint() const
```

AST · строки 362–365

```
364 Возвращает StaticCastSharedPtr<FStormSyncTransportClientEndpoint>(LocalEndpointWeak.Pin())
```

<a id="sym-906451"></a>

## FStormSyncPullMessageService::FStormSyncPullMessageService

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 31 · prototype

```
FStormSyncPullMessageService::FStormSyncPullMessageService(TSharedPtr<IStormSyncTransportLocalEndpoint,ESPMode::ThreadSafe> InLocalEndpoint)
```

[Разбор связанной реализации](symbols-0907.md#sym-906433)

<a id="sym-906452"></a>

## FStormSyncPullMessageService::~FStormSyncPullMessageService

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 32 · prototype

```
FStormSyncPullMessageService::~FStormSyncPullMessageService()
```

[Разбор связанной реализации](symbols-0907.md#sym-906434)

<a id="sym-906453"></a>

## FStormSyncPullMessageService::InitializeMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 35 · prototype

```
void FStormSyncPullMessageService::InitializeMessageEndpoint(FMessageEndpointBuilder & InEndpointBuilder)
```

[Разбор связанной реализации](symbols-0907.md#sym-906435)

Комментарий исходника

```
~ Begin IStormSyncTransportMessageService interface
```

<a id="sym-906454"></a>

## FStormSyncPullMessageService::RequestPullPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 39 · prototype

```
void FStormSyncPullMessageService::RequestPullPackages(const FMessageAddress & InRemoteAddress,const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FOnStormSyncPullComplete & InDoneDelegate)
```

[Разбор связанной реализации](symbols-0907.md#sym-906436)

Комментарий исходника

```
Sends a pull synchronization request to the passed in remote address, and waits for the remote to respond triggering the completion delegate
```

<a id="sym-906455"></a>

## FStormSyncPullMessageService::AbortPullRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 42 · prototype

```
void FStormSyncPullMessageService::AbortPullRequest(const FGuid & InPullRequestId)
```

[Разбор связанной реализации](symbols-0907.md#sym-906438)

Комментарий исходника

```
Abort a request using the GUID previously obtained via a call to RequestPullPackages
```

<a id="sym-906456"></a>

## FStormSyncPullMessageService::AddResponseHandler

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 54 · prototype

```
void FStormSyncPullMessageService::AddResponseHandler(const FGuid & InId,const FOnStormSyncPullComplete & InDelegate)
```

[Разбор связанной реализации](symbols-0907.md#sym-906439)

Комментарий исходника

```
Helper to register a completion delegate protected by a critical section
```

<a id="sym-906457"></a>

## FStormSyncPullMessageService::HandlePullRequestMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 57 · prototype

```
void FStormSyncPullMessageService::HandlePullRequestMessage(const FStormSyncTransportPullRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906440)

Комментарий исходника

```
Callback handler to receive FStormSyncTransportPushRequest messages
```

<a id="sym-906458"></a>

## FStormSyncPullMessageService::HandlePullResponseMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 60 · prototype

```
void FStormSyncPullMessageService::HandlePullResponseMessage(const FStormSyncTransportPullResponse & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906443)

Комментарий исходника

```
Callback handler to receive FStormSyncTransportPullResponse messages
```

<a id="sym-906459"></a>

## FStormSyncPullMessageService::HandleTransferComplete

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 63 · prototype

```
void FStormSyncPullMessageService::HandleTransferComplete(const FStormSyncTransportPullResponse InResponseMessage,const FMessageAddress InRemoteAddress) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906444)

Комментарий исходника

```
Callback handler when sending tcp buffer to handle transfer completion
```

<a id="sym-906460"></a>

## FStormSyncPullMessageService::SendPullResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 70 · prototype

```
void FStormSyncPullMessageService::SendPullResponse(const FStormSyncTransportPullResponse & InResponsePayload,const FMessageAddress & InRemoteAddress) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906445)

Комментарий исходника

```
Helper to send a PullResponse to the specified remote address recipient.

If the response message is tagged with the proper GUID, remote will invoke the stored delegate (if any) with the response.
```

<a id="sym-906461"></a>

## FStormSyncPullMessageService::ValidateIncomingPullMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 77 · prototype

```
bool FStormSyncPullMessageService::ValidateIncomingPullMessage(const FStormSyncTransportPullRequest & InMessage,FText & OutErrorText) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906446)

Комментарий исходника

```
Prior to preparing a buffer to send, this method can be used to validate an incoming message and return an error in case of:

- Missing package names on disk (remote wants to pull an asset that doesn't exist on this editor instance)
```

<a id="sym-906462"></a>

## FStormSyncPullMessageService::CreatePullResponsePayload

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 86 · prototype

```
FStormSyncTransportPullResponse FStormSyncPullMessageService::CreatePullResponsePayload(const FStormSyncTransportPullRequest & InPullMessage,const bool bInWithModifiers=false)
```

[Разбор связанной реализации](symbols-0907.md#sym-906447)

Комментарий исходника

```
Helper to create a pull response payload and initialize its field based on incoming pull message

@param InPullMessage Incoming pull message to use to initialize field of payload
@param bInWithModifiers When set to true, payload modifiers will be filled (careful, this operation might
be slow and may be better to be called within an async task)
```

<a id="sym-906463"></a>

## FStormSyncPullMessageService::CreatePullResponsePayload

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 89 · prototype

```
FStormSyncTransportPullResponse FStormSyncPullMessageService::CreatePullResponsePayload(const TArray<FName> & InPackageNames,const FStormSyncPackageDescriptor & InPackageDescriptor)
```

[Разбор связанной реализации](symbols-0907.md#sym-906448)

Комментарий исходника

```
Static helper to create a new response payload, in case of an early error during the request phase
```

<a id="sym-906464"></a>

## FStormSyncPullMessageService::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 94 · prototype

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FStormSyncPullMessageService::GetMessageEndpoint() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906449)

Комментарий исходника

```
Returns message endpoint associated with local endpoint
```

<a id="sym-906465"></a>

## FStormSyncPullMessageService::GetLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPullMessageService.h, строка 97 · prototype

```
TSharedPtr<FStormSyncTransportClientEndpoint> FStormSyncPullMessageService::GetLocalEndpoint() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906450)

Комментарий исходника

```
Returns local endpoint from locally cached WeakPtr
```

<a id="sym-906466"></a>

## FStormSyncPushMessageService::FStormSyncPushMessageService

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 15 · function

```
FStormSyncPushMessageService::FStormSyncPushMessageService(const TSharedPtr<IStormSyncTransportLocalEndpoint,ESPMode::ThreadSafe> InLocalEndpoint)
```

AST · строки 15–18

```
16 Инициализирует — : LocalEndpointWeak(InLocalEndpoint)
17 Пустое тело функции.
```

<a id="sym-906467"></a>

## FStormSyncPushMessageService::~FStormSyncPushMessageService

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 20 · function

```
FStormSyncPushMessageService::~FStormSyncPushMessageService()
```

Передаёт управление PendingResponseHandlers.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает PendingResponseHandlers.Empty()
```

<a id="sym-906468"></a>

## FStormSyncPushMessageService::InitializeMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 25 · function

```
void FStormSyncPushMessageService::InitializeMessageEndpoint(FMessageEndpointBuilder & InEndpointBuilder)
```

AST · строки 25–30

```
27 Вызывает InEndpointBuilder .Handling<FStormSyncTransportPushRequest>(this, &FStormSyncPushMessageService::HandlePushRequestMessage) .Handling<FStormSyncTransportPushResponse>(this, &FStormSyncPushMessageService::HandlePushResponseMessage)
```

<a id="sym-906469"></a>

## FStormSyncPushMessageService::RequestPushPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 32 · function

```
void FStormSyncPushMessageService::RequestPushPackages(const FMessageAddress & InRemoteAddress,const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FOnStormSyncPushComplete & InDoneDelegate)
```

AST · строки 32–103

```
34 Объявляет — FMessageAddress MessageAddress = InRemoteAddress;
35 Объявляет — TArray<FName> LocalPackageNames = InPackageNames;
36 Объявляет — FStormSyncPackageDescriptor LocalPackageDescriptor = InPackageDescriptor;
38 Объявляет — TWeakPtr<FStormSyncPushMessageService, ESPMode::ThreadSafe> LocalWeakThis(SharedThis(this));
40 Вызывает FStormSyncCoreUtils::GetAvaFileDependenciesAsync(InPackageNames) .Then([LocalWeakThis, PackageNames = MoveTemp(LocalPackageNames), PackageDescriptor = MoveTemp(LocalPackageDescriptor), Recipient = MoveTemp(MessageAddress), InDoneDelegate](const TFuture<TArray<FStormSyncFileDependency>> Result) { const TSharedPtr<FStormSyncPushMessageService, ESPMode::ThreadSafe> LocalThis = LocalWeakThis.Pin(); if (!LocalThis) { return; } const TArray<FStormSyncFileDependency> FileDependencies = Result.Get(); // Validate we have at least some file dependencies that were resolved if (FileDependencies.IsEmpty()) { const FText ErrorText = LOCTEXT("FileDependencies_Error", "Error before pushing: File dependencies array is empty, something went wrong"); UE_LOGF(LogStormSyncClient, Error, "FStormSyncPushMessageService::RequestPushPackages - %ls", *ErrorText.ToString()); FStormSyncTransportPushResponse Payload = LocalThis->CreatePushResponsePayload(PackageNames, PackageDescriptor); Payload.Status = EStormSyncResponseResult::Error; Payload.StatusText = ErrorText; InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncTransportPushResponse>(Payload)); return; } const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = LocalThis->GetMessageEndpoint(); if (!MessageEndpoint.IsValid()) { const FText ErrorText = LOCTEXT("InvalidMessageEndpoint_Error", "Error before pushing: Unable to get message endpoint"); UE_LOGF(LogStormSyncClient, Error, "FStormSyncPushMessageService::RequestPushPackages - %ls", *ErrorText.ToString()); FStormSyncTransportPushResponse Payload = LocalThis->CreatePushResponsePayload(PackageNames, PackageDescriptor); Payload.Status = EStormSyncResponseResult::Error; Payload.StatusText = ErrorText; InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncTransportPushResponse>(Payload)); return; } // Build sync request message that is going to be sent over the network for a specific recipient TUniquePtr<FStormSyncTransportPushRequest> PushRequestMessage(FMessageEndpoint::MakeMessage<FStormSyncTransportPushRequest>(PackageNames, PackageDescriptor)); if (!PushRequestMessage.IsValid()) { const FText ErrorText = LOCTEXT("InvalidPullRequestMessage_Error", "Error before pushing: Push request message is invalid"); UE_LOGF(LogStormSyncClient, Error, "FStormSyncPushMessageService::RequestPushPackages - %ls", *ErrorText.ToString()); FStormSyncTransportPushResponse Payload = LocalThis->CreatePushResponsePayload(PackageNames, PackageDescriptor); Payload.Status = EStormSyncResponseResult::Error; Payload.StatusText = ErrorText; InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncTransportPushResponse>(Payload)); return; } // Store completion callback for later invocation when receiving back a status response LocalThis->AddResponseHandler(PushRequestMessage->MessageId, InDoneDelegate); PushRequestMessage->PackageDescriptor.Dependencies = FileDependencies; UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::RequestPushPackages - FileDependencies: %d", FileDependencies.Num()); UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::RequestPushPackages - Message: %ls", *PushRequestMessage->ToString()); UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::RequestPushPackages - Syncing package descriptor %ls", *PushRequestMessage->PackageDescriptor.ToString()); MessageEndpoint->Send(PushRequestMessage.Release(), Recipient); })
```

<a id="sym-906470"></a>

## FStormSyncPushMessageService::RequestPushPackages::__anond6f953570102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 42 · function

```
FStormSyncPushMessageService::RequestPushPackages::__anond6f953570102(const TFuture<TArray<FStormSyncFileDependency>> Result)
```

Лямбда AST · строки 42–102

```
41 Захват лямбды — [LocalWeakThis, PackageNames = MoveTemp(LocalPackageNames), PackageDescriptor = MoveTemp(LocalPackageDescriptor), Recipient = MoveTemp(MessageAddress), InDoneDelegate]
43 Объявляет — const TSharedPtr<FStormSyncPushMessageService, ESPMode::ThreadSafe> LocalThis = LocalWeakThis.Pin();
44 Если (!LocalThis)
46   Завершает вызов без значения
49 Объявляет — const TArray<FStormSyncFileDependency> FileDependencies = Result.Get();
52 Если (FileDependencies.IsEmpty())
54   Объявляет — const FText ErrorText = LOCTEXT("FileDependencies_Error", "Error before pushing: File dependencies array is empty, something went wrong");
55   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPushMessageService::RequestPushPackages - %ls", *ErrorText.ToString())
57   Объявляет — FStormSyncTransportPushResponse Payload = LocalThis->CreatePushResponsePayload(PackageNames, PackageDescriptor);
58   Записывает в Payload.Status значение EStormSyncResponseResult::Error
59   Записывает в Payload.StatusText значение ErrorText
61   Вызывает InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncTransportPushResponse>(Payload))
62   Завершает вызов без значения
65 Объявляет — const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = LocalThis->GetMessageEndpoint();
66 Если (!MessageEndpoint.IsValid())
68   Объявляет — const FText ErrorText = LOCTEXT("InvalidMessageEndpoint_Error", "Error before pushing: Unable to get message endpoint");
69   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPushMessageService::RequestPushPackages - %ls", *ErrorText.ToString())
71   Объявляет — FStormSyncTransportPushResponse Payload = LocalThis->CreatePushResponsePayload(PackageNames, PackageDescriptor);
72   Записывает в Payload.Status значение EStormSyncResponseResult::Error
73   Записывает в Payload.StatusText значение ErrorText
74   Вызывает InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncTransportPushResponse>(Payload))
75   Завершает вызов без значения
79 Объявляет — TUniquePtr<FStormSyncTransportPushRequest> PushRequestMessage(FMessageEndpoint::MakeMessage<FStormSyncTransportPushRequest>(PackageNames, PackageDescriptor));
80 Если (!PushRequestMessage.IsValid())
82   Объявляет — const FText ErrorText = LOCTEXT("InvalidPullRequestMessage_Error", "Error before pushing: Push request message is invalid");
83   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPushMessageService::RequestPushPackages - %ls", *ErrorText.ToString())
85   Объявляет — FStormSyncTransportPushResponse Payload = LocalThis->CreatePushResponsePayload(PackageNames, PackageDescriptor);
86   Записывает в Payload.Status значение EStormSyncResponseResult::Error
87   Записывает в Payload.StatusText значение ErrorText
88   Вызывает InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncTransportPushResponse>(Payload))
89   Завершает вызов без значения
93 Вызывает LocalThis->AddResponseHandler(PushRequestMessage->MessageId, InDoneDelegate)
95 Записывает в PushRequestMessage->PackageDescriptor.Dependencies значение FileDependencies
97 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::RequestPushPackages - FileDependencies: %d", FileDependencies.Num())
98 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::RequestPushPackages - Message: %ls", *PushRequestMessage->ToString())
99 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::RequestPushPackages - Syncing package descriptor %ls", *PushRequestMessage->PackageDescriptor.ToString())
101 Вызывает MessageEndpoint->Send(PushRequestMessage.Release(), Recipient)
```

<a id="sym-906471"></a>

## FStormSyncPushMessageService::AbortPushRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 105 · function

```
void FStormSyncPushMessageService::AbortPushRequest(const FGuid & InPushRequestId)
```

AST · строки 105–109

```
107 Объявляет — FScopeLock ScopeLock(&HandlersCriticalSection);
108 Вызывает PendingResponseHandlers.Remove(InPushRequestId)
```

<a id="sym-906472"></a>

## FStormSyncPushMessageService::AddResponseHandler

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 111 · function

```
void FStormSyncPushMessageService::AddResponseHandler(const FGuid & InId,const FOnStormSyncPushComplete & InDelegate)
```

AST · строки 111–115

```
113 Объявляет — FScopeLock ScopeLock(&HandlersCriticalSection);
114 Вызывает PendingResponseHandlers.Add(InId, InDelegate)
```

<a id="sym-906473"></a>

## FStormSyncPushMessageService::HandlePushRequestMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 117 · function

```
void FStormSyncPushMessageService::HandlePushRequestMessage(const FStormSyncTransportPushRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

AST · строки 117–164

```
119 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::HandlePushRequestMessage - Received push request Message from %ls (%ls)", *InMessageContext->GetSender().ToString(), *InMessage.ToString())
121 Объявляет — FGuid MessageId = InMessage.MessageId;
122 Объявляет — TArray<FName> LocalPackageNames = InMessage.PackageNames;
123 Объявляет — FStormSyncPackageDescriptor LocalPackageDescriptor = InMessage.PackageDescriptor;
124 Объявляет — TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> LocalMessageEndpoint = GetMessageEndpoint();
125 Объявляет — FMessageAddress SenderAddress = InMessageContext->GetSender();
127 Объявляет — TWeakPtr<FStormSyncPushMessageService, ESPMode::ThreadSafe> LocalWeakThis(SharedThis(this));
129 Вызывает Async(EAsyncExecution::Thread, [MessageId, MessageEndpointPtr = MoveTemp(LocalMessageEndpoint), PackageNames = MoveTemp(LocalPackageNames), RemotePackageDescriptor = MoveTemp(LocalPackageDescriptor), RemoteAddress = MoveTemp(SenderAddress)]() { if (!MessageEndpointPtr.IsValid()) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncPushMessageService::HandlePushRequestMessage - Invalid MessageEndpoint, can't sync response back"); return; } // Build sync response message that is going to be sent over the network for a specific recipient TUniquePtr<FStormSyncTransportPushResponse> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportPushResponse>(MessageId)); if (!Message.IsValid()) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncStatusMessageService::RequestStatus - Sync response message is invalid"); return; } // Perform diff here ... const TArray<FStormSyncFileModifierInfo> FileModifiers = FStormSyncCoreUtils::GetSyncFileModifiers(PackageNames, RemotePackageDescriptor.Dependencies); Message->PackageNames = PackageNames; Message->PackageDescriptor = RemotePackageDescriptor; Message->Modifiers = FileModifiers; Message->HostName = FStormSyncTransportNetworkUtils::GetServerName(); Message->HostAddress = FStormSyncTransportNetworkUtils::GetCurrentTcpServerEndpointAddress(); Message->HostAdapterAddresses = FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses(); UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::HandlePushRequestMessage - Sending back to %ls sync response: %ls", *RemoteAddress.ToString(), *Message->ToString()); if (FileModifiers.IsEmpty()) { UE_LOGF(LogStormSyncClient, Display, "\tSending back empty list of modifiers, meaning pak are synced."); } MessageEndpointPtr->Send(Message.Release(), RemoteAddress); })
```

<a id="sym-906474"></a>

## FStormSyncPushMessageService::HandlePushRequestMessage::__anond6f953570202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 130 · function

```
FStormSyncPushMessageService::HandlePushRequestMessage::__anond6f953570202()
```

Лямбда AST · строки 130–163

```
129 Захват лямбды — [MessageId, MessageEndpointPtr = MoveTemp(LocalMessageEndpoint), PackageNames = MoveTemp(LocalPackageNames), RemotePackageDescriptor = MoveTemp(LocalPackageDescriptor), RemoteAddress = MoveTemp(SenderAddress)]
131 Если (!MessageEndpointPtr.IsValid())
133   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPushMessageService::HandlePushRequestMessage - Invalid MessageEndpoint, can't sync response back")
134   Завершает вызов без значения
138 Объявляет — TUniquePtr<FStormSyncTransportPushResponse> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportPushResponse>(MessageId));
139 Если (!Message.IsValid())
141   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncStatusMessageService::RequestStatus - Sync response message is invalid")
142   Завершает вызов без значения
146 Объявляет — const TArray<FStormSyncFileModifierInfo> FileModifiers = FStormSyncCoreUtils::GetSyncFileModifiers(PackageNames, RemotePackageDescriptor.Dependencies);
148 Записывает в Message->PackageNames значение PackageNames
149 Записывает в Message->PackageDescriptor значение RemotePackageDescriptor
150 Записывает в Message->Modifiers значение FileModifiers
152 Записывает в Message->HostName значение FStormSyncTransportNetworkUtils::GetServerName()
153 Записывает в Message->HostAddress значение FStormSyncTransportNetworkUtils::GetCurrentTcpServerEndpointAddress()
154 Записывает в Message->HostAdapterAddresses значение FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses()
156 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::HandlePushRequestMessage - Sending back to %ls sync response: %ls", *RemoteAddress.ToString(), *Message->ToString())
157 Если (FileModifiers.IsEmpty())
159   Вызывает UE_LOGF(LogStormSyncClient, Display, "\tSending back empty list of modifiers, meaning pak are synced.")
162 Вызывает MessageEndpointPtr->Send(Message.Release(), RemoteAddress)
```

<a id="sym-906475"></a>

## FStormSyncPushMessageService::HandlePushResponseMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 166 · function

```
void FStormSyncPushMessageService::HandlePushResponseMessage(const FStormSyncTransportPushResponse & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

AST · строки 166–240

```
168 Объявляет — const FMessageAddress Sender = InMessageContext->GetSender();
170 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::HandlePushResponseMessage - Received sync response from %ls - Message: %ls", *Sender.ToString(), *InMessage.ToString())
172 Если (InMessage.Modifiers.IsEmpty())
175   Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::HandlePushResponseMessage - Remote sent back empty list of modifiers, meaning pak are synced. Do nothing.")
177   Объявляет — const FText ErrorText = LOCTEXT("State_In_Sync", "Detected empty list of modifiers, meaning assets are in the same state.");
178   Вызывает UE_LOGF(LogStormSyncClient, Display, "\t FStormSyncPushMessageService::HandlePushResponseMessage - %ls", *ErrorText.ToString())
181   Объявляет — const TSharedPtr<FStormSyncTransportPushResponse> ErrorResponse = MakeShared<FStormSyncTransportPushResponse>(InMessage);
184   Записывает в ErrorResponse->Status значение EStormSyncResponseResult::Success
185   Записывает в ErrorResponse->StatusText значение ErrorText
187   Вызывает InvokePendingResponseHandler(ErrorResponse)
188   Завершает вызов без значения
191 Объявляет — const TSharedPtr<FStormSyncTransportClientEndpoint> LocalEndpoint = GetLocalEndpoint();
192 Если (!LocalEndpoint.IsValid())
194   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPushMessageService::HandlePushResponseMessage - Invalid local endpoint.")
195   Завершает вызов без значения
198 Объявляет — TSharedPtr<FStormSyncTransportClientSocket> Connection;
199 Объявляет — TWeakPtr<FStormSyncPushMessageService, ESPMode::ThreadSafe> LocalWeakThis(SharedThis(this));
200 Объявляет — FStormSyncTransportPushResponse PushResponseMessage = InMessage;
203 Объявляет — const FOnStormSyncSendBufferCallback DoneDelegate = FOnStormSyncSendBufferCallback::CreateLambda([LocalWeakThis, IncomingMessage = MoveTemp(PushResponseMessage)](const TSharedPtr<FStormSyncSendingBufferPayload>& Payload) { const TSharedPtr<FStormSyncPushMessageService, ESPMode::ThreadSafe> LocalThis = LocalWeakThis.Pin(); check(Payload.IsValid()); check(LocalThis.IsValid()); // If text is non empty, indicates an error happened if (!Payload->bSuccess) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncPushMessageService::HandlePushResponseMessage - %ls", *Payload->ErrorText.ToString()); const TSharedPtr<FStormSyncTransportPushResponse> ErrorResponse = MakeShared<FStormSyncTransportPushResponse>(IncomingMessage); // Got an error, invoke any stored delegate matching the message ID back to the caller ErrorResponse->Status = EStormSyncResponseResult::Error; ErrorResponse->StatusText = Payload->ErrorText; LocalThis->InvokePendingResponseHandler(ErrorResponse); } });
223 Вызывает LocalEndpoint->StartSendingBuffer(InMessage, Connection, DoneDelegate)
224 Если (!Connection.IsValid())
226   Объявляет — const FText ErrorText = LOCTEXT("Error_Active_Connection", "Returned active connection is invalid from endpoint StartSendingBuffer()");
227   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPushMessageService::HandlePushResponseMessage - %ls", *ErrorText.ToString())
230   Объявляет — const TSharedPtr<FStormSyncTransportPushResponse> ErrorResponse = MakeShared<FStormSyncTransportPushResponse>(InMessage);
232   Записывает в ErrorResponse->Status значение EStormSyncResponseResult::Error
233   Записывает в ErrorResponse->StatusText значение ErrorText
234   Вызывает InvokePendingResponseHandler(ErrorResponse)
235   Завершает вызов без значения
239 Вызывает Connection->OnTransferComplete().BindThreadSafeSP(this, &FStormSyncPushMessageService::HandleTransferComplete, InMessage)
```

<a id="sym-906476"></a>

## FStormSyncPushMessageService::HandlePushResponseMessage::__anond6f953570302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 204 · function

```
FStormSyncPushMessageService::HandlePushResponseMessage::__anond6f953570302(const TSharedPtr<FStormSyncSendingBufferPayload>& Payload)
```

Лямбда AST · строки 204–221

```
203 Захват лямбды — [LocalWeakThis, IncomingMessage = MoveTemp(PushResponseMessage)]
205 Объявляет — const TSharedPtr<FStormSyncPushMessageService, ESPMode::ThreadSafe> LocalThis = LocalWeakThis.Pin();
206 Вызывает check(Payload.IsValid())
207 Вызывает check(LocalThis.IsValid())
210 Если (!Payload->bSuccess)
212   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncPushMessageService::HandlePushResponseMessage - %ls", *Payload->ErrorText.ToString())
214   Объявляет — const TSharedPtr<FStormSyncTransportPushResponse> ErrorResponse = MakeShared<FStormSyncTransportPushResponse>(IncomingMessage);
217   Записывает в ErrorResponse->Status значение EStormSyncResponseResult::Error
218   Записывает в ErrorResponse->StatusText значение Payload->ErrorText
219   Вызывает LocalThis->InvokePendingResponseHandler(ErrorResponse)
```

<a id="sym-906477"></a>

## FStormSyncPushMessageService::HandleTransferComplete

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 242 · function

```
void FStormSyncPushMessageService::HandleTransferComplete(const FStormSyncTransportPushResponse InResponseMessage)
```

AST · строки 242–252

```
244 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::HandleTransferComplete - TCP transfer done for message with ID: %ls", *InResponseMessage.MessageId.ToString())
246 Объявляет — const TSharedPtr<FStormSyncTransportPushResponse> Response = MakeShared<FStormSyncTransportPushResponse>(InResponseMessage);
247 Вызывает check(Response.IsValid())
249 Записывает в Response->Status значение EStormSyncResponseResult::Success
250 Записывает в Response->StatusText значение FText::Format(LOCTEXT("Pull_Success_TransferComplete", "Successfully pushed {0} package names"), FText::AsNumber(InResponseMessage.PackageNames.Num()))
251 Вызывает InvokePendingResponseHandler(Response)
```

<a id="sym-906478"></a>

## FStormSyncPushMessageService::InvokePendingResponseHandler

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 254 · function

```
void FStormSyncPushMessageService::InvokePendingResponseHandler(const TSharedPtr<FStormSyncTransportPushResponse,ESPMode::ThreadSafe> & InResponseMessage)
```

AST · строки 254–266

```
256 Вызывает check(InResponseMessage.IsValid())
257 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncPushMessageService::InvokePendingResponseHandler - Trying to invoke callback (if any) for message with ID: %ls", *InResponseMessage->ToString())
259 Объявляет — FScopeLock ScopeLock(&HandlersCriticalSection);
260 Объявляет — const FOnStormSyncPushComplete* ResponseHandler = PendingResponseHandlers.Find(InResponseMessage->MessageId);
261 Если (ResponseHandler && ResponseHandler->IsBound())
263   Вызывает ResponseHandler->Execute(InResponseMessage)
264   Вызывает PendingResponseHandlers.Remove(InResponseMessage->MessageId)
```

<a id="sym-906479"></a>

## FStormSyncPushMessageService::CreatePushResponsePayload

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 268 · function

```
FStormSyncTransportPushResponse FStormSyncPushMessageService::CreatePushResponsePayload(const TArray<FName> & InPackageNames,const FStormSyncPackageDescriptor & InPackageDescriptor)
```

AST · строки 268–280

```
270 Объявляет — FStormSyncTransportPushResponse Payload = FStormSyncTransportPushResponse(FGuid::NewGuid());
271 Записывает в Payload.PackageNames значение InPackageNames
272 Записывает в Payload.PackageDescriptor значение InPackageDescriptor
275 Записывает в Payload.HostName значение FStormSyncTransportNetworkUtils::GetServerName()
276 Записывает в Payload.HostAddress значение FStormSyncTransportNetworkUtils::GetCurrentTcpServerEndpointAddress()
277 Записывает в Payload.HostAdapterAddresses значение FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses()
279 Возвращает Payload
```

<a id="sym-906480"></a>

## FStormSyncPushMessageService::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 282 · function

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FStormSyncPushMessageService::GetMessageEndpoint() const
```

AST · строки 282–290

```
284 Если (const TSharedPtr<IStormSyncTransportLocalEndpoint> LocalEndpoint = GetLocalEndpoint())
286   Возвращает LocalEndpoint->GetMessageEndpoint()
289 Возвращает nullptr
```

<a id="sym-906481"></a>

## FStormSyncPushMessageService::GetLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.cpp, строка 292 · function

```
TSharedPtr<FStormSyncTransportClientEndpoint> FStormSyncPushMessageService::GetLocalEndpoint() const
```

AST · строки 292–295

```
294 Возвращает StaticCastSharedPtr<FStormSyncTransportClientEndpoint>(LocalEndpointWeak.Pin())
```

<a id="sym-906482"></a>

## FStormSyncPushMessageService::FStormSyncPushMessageService

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.h, строка 16 · prototype

```
FStormSyncPushMessageService::FStormSyncPushMessageService(TSharedPtr<IStormSyncTransportLocalEndpoint,ESPMode::ThreadSafe> InLocalEndpoint)
```

[Разбор связанной реализации](symbols-0907.md#sym-906466)

<a id="sym-906483"></a>

## FStormSyncPushMessageService::InitializeMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.h, строка 20 · prototype

```
void FStormSyncPushMessageService::InitializeMessageEndpoint(FMessageEndpointBuilder & InEndpointBuilder)
```

[Разбор связанной реализации](symbols-0907.md#sym-906468)

Комментарий исходника

```
~ Begin IStormSyncTransportMessageService interface
```

<a id="sym-906484"></a>

## FStormSyncPushMessageService::RequestPushPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.h, строка 24 · prototype

```
void FStormSyncPushMessageService::RequestPushPackages(const FMessageAddress & InRemoteAddress,const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FOnStormSyncPushComplete & InDoneDelegate)
```

[Разбор связанной реализации](symbols-0907.md#sym-906469)

Комментарий исходника

```
Sends a push synchronization request to the passed in remote address, and waits for the remote to respond triggering the completion delegate
```

<a id="sym-906485"></a>

## FStormSyncPushMessageService::AbortPushRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.h, строка 27 · prototype

```
void FStormSyncPushMessageService::AbortPushRequest(const FGuid & InPushRequestId)
```

[Разбор связанной реализации](symbols-0907.md#sym-906471)

Комментарий исходника

```
Abort a request using the GUID previously obtained via a call to RequestPushPackages
```

<a id="sym-906486"></a>

## FStormSyncPushMessageService::AddResponseHandler

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.h, строка 40 · prototype

```
void FStormSyncPushMessageService::AddResponseHandler(const FGuid & InId,const FOnStormSyncPushComplete & InDelegate)
```

[Разбор связанной реализации](symbols-0907.md#sym-906472)

Комментарий исходника

```
Helper to register a completion delegate protected by a critical section
```

<a id="sym-906487"></a>

## FStormSyncPushMessageService::HandlePushRequestMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.h, строка 43 · prototype

```
void FStormSyncPushMessageService::HandlePushRequestMessage(const FStormSyncTransportPushRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906473)

Комментарий исходника

```
Callback handler to receive FStormSyncTransportPushRequest messages
```

<a id="sym-906488"></a>

## FStormSyncPushMessageService::HandlePushResponseMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.h, строка 46 · prototype

```
void FStormSyncPushMessageService::HandlePushResponseMessage(const FStormSyncTransportPushResponse & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906475)

Комментарий исходника

```
Callback handler to receive FStormSyncTransportPushResponse messages
```

<a id="sym-906489"></a>

## FStormSyncPushMessageService::HandleTransferComplete

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.h, строка 49 · prototype

```
void FStormSyncPushMessageService::HandleTransferComplete(const FStormSyncTransportPushResponse InResponseMessage)
```

[Разбор связанной реализации](symbols-0907.md#sym-906477)

Комментарий исходника

```
Callback handler when sending tcp buffer to handle transfer completion
```

<a id="sym-906490"></a>

## FStormSyncPushMessageService::InvokePendingResponseHandler

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.h, строка 56 · prototype

```
void FStormSyncPushMessageService::InvokePendingResponseHandler(const TSharedPtr<FStormSyncTransportPushResponse,ESPMode::ThreadSafe> & InResponseMessage)
```

[Разбор связанной реализации](symbols-0907.md#sym-906478)

Комментарий исходника

```
Helper to invoke a pending response handler based on the provided message (and ID)

If a previously stored delegate is matching the message ID in PendingResponseHandlers, it will be invoked and cleaned up.
```

<a id="sym-906491"></a>

## FStormSyncPushMessageService::CreatePushResponsePayload

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.h, строка 59 · prototype

```
FStormSyncTransportPushResponse FStormSyncPushMessageService::CreatePushResponsePayload(const TArray<FName> & InPackageNames,const FStormSyncPackageDescriptor & InPackageDescriptor)
```

[Разбор связанной реализации](symbols-0907.md#sym-906479)

Комментарий исходника

```
Static helper to create a new response payload, in case of an early error during the request phase
```

<a id="sym-906492"></a>

## FStormSyncPushMessageService::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.h, строка 62 · prototype

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FStormSyncPushMessageService::GetMessageEndpoint() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906480)

Комментарий исходника

```
Returns message endpoint associated with local endpoint
```

<a id="sym-906493"></a>

## FStormSyncPushMessageService::GetLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncPushMessageService.h, строка 65 · prototype

```
TSharedPtr<FStormSyncTransportClientEndpoint> FStormSyncPushMessageService::GetLocalEndpoint() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906481)

Комментарий исходника

```
Returns local endpoint from locally cached WeakPtr
```

<a id="sym-906494"></a>

## FStormSyncStatusMessageService::FStormSyncStatusMessageService

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 12 · function

```
FStormSyncStatusMessageService::FStormSyncStatusMessageService(const TSharedPtr<IStormSyncTransportLocalEndpoint,ESPMode::ThreadSafe> InLocalEndpoint)
```

AST · строки 12–15

```
13 Инициализирует — : LocalEndpointWeak(InLocalEndpoint)
14 Пустое тело функции.
```

<a id="sym-906495"></a>

## FStormSyncStatusMessageService::~FStormSyncStatusMessageService

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 17 · function

```
FStormSyncStatusMessageService::~FStormSyncStatusMessageService()
```

Передаёт управление PendingStatusResponseHandlers.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает PendingStatusResponseHandlers.Empty()
```

<a id="sym-906496"></a>

## FStormSyncStatusMessageService::InitializeMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 22 · function

```
void FStormSyncStatusMessageService::InitializeMessageEndpoint(FMessageEndpointBuilder & InEndpointBuilder)
```

AST · строки 22–28

```
24 Вызывает InEndpointBuilder .Handling<FStormSyncTransportStatusPing>(this, &FStormSyncStatusMessageService::HandleStatusPing) .Handling<FStormSyncTransportStatusRequest>(this, &FStormSyncStatusMessageService::HandleStatusRequest) .Handling<FStormSyncTransportStatusResponse>(this, &FStormSyncStatusMessageService::HandleStatusResponse)
```

<a id="sym-906497"></a>

## FStormSyncStatusMessageService::RequestStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 30 · function

```
void FStormSyncStatusMessageService::RequestStatus(const FMessageAddress & InRemoteAddress,const TArray<FName> & InPackageNames,const FOnStormSyncRequestStatusComplete & DoneDelegate)
```

AST · строки 30–76

```
32 Объявляет — TArray<FName> LocalPackageNames = InPackageNames;
33 Объявляет — FMessageAddress MessageAddress = InRemoteAddress;
35 Объявляет — TWeakPtr<FStormSyncStatusMessageService, ESPMode::ThreadSafe> LocalWeakThis(SharedThis(this));
37 Вызывает FStormSyncCoreUtils::GetAvaFileDependenciesAsync(InPackageNames) .Then([LocalWeakThis, PackageNames = MoveTemp(LocalPackageNames), RemoteAddress = MoveTemp(MessageAddress), DoneDelegate](const TFuture<TArray<FStormSyncFileDependency>> Result) { const TArray<FStormSyncFileDependency> FileDependencies = Result.Get(); if (FileDependencies.IsEmpty()) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncStatusMessageService::RequestStatus - Async FileDependencies is empty, something went wrong"); return; } const TSharedPtr<FStormSyncStatusMessageService, ESPMode::ThreadSafe> LocalThis = LocalWeakThis.Pin(); if (!LocalThis) { return; } const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = LocalThis->GetMessageEndpoint(); if (!MessageEndpoint.IsValid()) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncStatusMessageService::RequestStatus - Unable to get message endpoint"); return; } // Build sync request message that is going to be sent over the network for a specific recipient TUniquePtr<FStormSyncTransportStatusRequest> RequestStatusMessage(FMessageEndpoint::MakeMessage<FStormSyncTransportStatusRequest>(PackageNames, FileDependencies)); if (!RequestStatusMessage.IsValid()) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncStatusMessageService::RequestStatus - Push request message is invalid"); return; } // Store completion callback for later invocation when receiving back a status response LocalThis->AddResponseHandler(RequestStatusMessage->MessageId, DoneDelegate); UE_LOGF(LogStormSyncClient, Display, "FStormSyncStatusMessageService::RequestStatus - FileDependencies: %d", FileDependencies.Num()); UE_LOGF(LogStormSyncClient, Display, "FStormSyncStatusMessageService::RequestStatus - Message: %ls", *RequestStatusMessage->ToString()); MessageEndpoint->Send(RequestStatusMessage.Release(), RemoteAddress); })
```

<a id="sym-906498"></a>

## FStormSyncStatusMessageService::RequestStatus::__anonbddf3d7b0102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 39 · function

```
FStormSyncStatusMessageService::RequestStatus::__anonbddf3d7b0102(const TFuture<TArray<FStormSyncFileDependency>> Result)
```

Лямбда AST · строки 39–75

```
38 Захват лямбды — [LocalWeakThis, PackageNames = MoveTemp(LocalPackageNames), RemoteAddress = MoveTemp(MessageAddress), DoneDelegate]
40 Объявляет — const TArray<FStormSyncFileDependency> FileDependencies = Result.Get();
41 Если (FileDependencies.IsEmpty())
43   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncStatusMessageService::RequestStatus - Async FileDependencies is empty, something went wrong")
44   Завершает вызов без значения
47 Объявляет — const TSharedPtr<FStormSyncStatusMessageService, ESPMode::ThreadSafe> LocalThis = LocalWeakThis.Pin();
48 Если (!LocalThis)
50   Завершает вызов без значения
53 Объявляет — const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = LocalThis->GetMessageEndpoint();
54 Если (!MessageEndpoint.IsValid())
56   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncStatusMessageService::RequestStatus - Unable to get message endpoint")
57   Завершает вызов без значения
61 Объявляет — TUniquePtr<FStormSyncTransportStatusRequest> RequestStatusMessage(FMessageEndpoint::MakeMessage<FStormSyncTransportStatusRequest>(PackageNames, FileDependencies));
62 Если (!RequestStatusMessage.IsValid())
64   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncStatusMessageService::RequestStatus - Push request message is invalid")
65   Завершает вызов без значения
69 Вызывает LocalThis->AddResponseHandler(RequestStatusMessage->MessageId, DoneDelegate)
71 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncStatusMessageService::RequestStatus - FileDependencies: %d", FileDependencies.Num())
72 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncStatusMessageService::RequestStatus - Message: %ls", *RequestStatusMessage->ToString())
74 Вызывает MessageEndpoint->Send(RequestStatusMessage.Release(), RemoteAddress)
```

<a id="sym-906499"></a>

## FStormSyncStatusMessageService::AbortStatusRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 78 · function

```
void FStormSyncStatusMessageService::AbortStatusRequest(const FGuid & InStatusRequestId)
```

AST · строки 78–82

```
80 Объявляет — FScopeLock ScopeLock(&HandlersCriticalSection);
81 Вызывает PendingStatusResponseHandlers.Remove(InStatusRequestId)
```

<a id="sym-906500"></a>

## FStormSyncStatusMessageService::AddResponseHandler

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 84 · function

```
void FStormSyncStatusMessageService::AddResponseHandler(const FGuid & InId,const FOnStormSyncRequestStatusComplete & InDelegate)
```

AST · строки 84–88

```
86 Объявляет — FScopeLock ScopeLock(&HandlersCriticalSection);
87 Вызывает PendingStatusResponseHandlers.Add(InId, InDelegate)
```

<a id="sym-906501"></a>

## FStormSyncStatusMessageService::HandleStatusPing

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 90 · function

```
void FStormSyncStatusMessageService::HandleStatusPing(const FStormSyncTransportStatusPing & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

AST · строки 90–105

```
92 Объявляет — const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = GetMessageEndpoint();
93 Если (!MessageEndpoint.IsValid())
95   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncStatusMessageService::HandleStatusPing - Unable to get client endpoint")
96   Завершает вызов без значения
99 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncStatusMessageService::HandleStatusPing - Sender: %ls", *MessageContext->GetSender().ToString())
102 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncStatusMessageService::HandleStatusPing - Send pong Message back to %ls...", *MessageContext->GetSender().ToString())
103 Объявляет — FStormSyncTransportStatusPong* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportStatusPong>();
104 Вызывает MessageEndpoint->Send(Message, MessageContext->GetSender())
```

<a id="sym-906502"></a>

## FStormSyncStatusMessageService::HandleStatusRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 107 · function

```
void FStormSyncStatusMessageService::HandleStatusRequest(const FStormSyncTransportStatusRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

AST · строки 107–143

```
109 Объявляет — FMessageAddress Sender = MessageContext->GetSender();
111 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncStatusMessageService::HandleStatusRequest - Message: %ls, Sender: %ls", *InMessage.ToString(), *Sender.ToString())
114 Объявляет — const TWeakPtr<FMessageEndpoint> MessageEndpointWeak = GetMessageEndpoint();
116 Вызывает Async(EAsyncExecution::Thread, [Sender, MessageEndpointWeak, MessageId = InMessage.MessageId, PackageNames = InMessage.PackageNames, Dependencies = InMessage.Dependencies]() { TUniquePtr<FStormSyncTransportStatusResponse> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportStatusResponse>(MessageId)); UE_LOGF(LogStormSyncClient, Display, "GetSyncFileModifiers for Packages %ls", *FString::JoinBy(PackageNames, TEXT(" ,"), [](const FName& InName){return InName.ToString();})); // Compute the diff Message->Modifiers = FStormSyncCoreUtils::GetSyncFileModifiers(PackageNames, Dependencies); Message->bNeedsSynchronization = !Message->Modifiers.IsEmpty(); UE_LOGF(LogStormSyncClient, Display, "GetSyncFileModifiers ... - Modifiers: %d", Message->Modifiers.Num()); for (const FStormSyncFileModifierInfo& Modifier : Message->Modifiers) { UE_LOGF(LogStormSyncClient, Display, "\t Modifier: %ls", *Modifier.ToString()); } const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = MessageEndpointWeak.Pin(); if (!MessageEndpoint.IsValid()) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncStatusMessageService::HandleStatusRequest - Unable to get client endpoint"); return; } // Send back result MessageEndpoint->Send(Message.Release(), Sender); })
```

<a id="sym-906503"></a>

## FStormSyncStatusMessageService::HandleStatusRequest::__anonbddf3d7b0202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 117 · function

```
FStormSyncStatusMessageService::HandleStatusRequest::__anonbddf3d7b0202()
```

Лямбда AST · строки 117–142

```
116 Захват лямбды — [Sender, MessageEndpointWeak, MessageId = InMessage.MessageId, PackageNames = InMessage.PackageNames, Dependencies = InMessage.Dependencies]
118 Объявляет — TUniquePtr<FStormSyncTransportStatusResponse> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportStatusResponse>(MessageId));
120 Вызывает UE_LOGF(LogStormSyncClient, Display, "GetSyncFileModifiers for Packages %ls", *FString::JoinBy(PackageNames, TEXT(" ,"), [](const FName& InName){return InName.ToString();}))
124 Записывает в Message->Modifiers значение FStormSyncCoreUtils::GetSyncFileModifiers(PackageNames, Dependencies)
125 Записывает в Message->bNeedsSynchronization значение !Message->Modifiers.IsEmpty()
127 Вызывает UE_LOGF(LogStormSyncClient, Display, "GetSyncFileModifiers ... - Modifiers: %d", Message->Modifiers.Num())
128 Перебор — for (const FStormSyncFileModifierInfo& Modifier : Message->Modifiers)
130   Вызывает UE_LOGF(LogStormSyncClient, Display, "\t Modifier: %ls", *Modifier.ToString())
133 Объявляет — const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = MessageEndpointWeak.Pin();
134 Если (!MessageEndpoint.IsValid())
136   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncStatusMessageService::HandleStatusRequest - Unable to get client endpoint")
137   Завершает вызов без значения
141 Вызывает MessageEndpoint->Send(Message.Release(), Sender)
```

<a id="sym-906504"></a>

## FStormSyncStatusMessageService::HandleStatusRequest::__anonbddf3d7b0202::__anonbddf3d7b0302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 121 · function

```
FStormSyncStatusMessageService::HandleStatusRequest::__anonbddf3d7b0202::__anonbddf3d7b0302(const FName& InName)
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — []
121 Возвращает InName.ToString()
```

<a id="sym-906505"></a>

## FStormSyncStatusMessageService::HandleStatusResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 145 · function

```
void FStormSyncStatusMessageService::HandleStatusResponse(const FStormSyncTransportStatusResponse & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

AST · строки 145–204

```
147 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncStatusMessageService::HandleStatusResponse - Message: %ls, Sender: %ls (Id: %ls)", *InMessage.ToString(), *MessageContext->GetSender().ToString(), *InMessage.StatusRequestId.ToString())
149 Объявляет — TArray<FStormSyncFileModifierInfo> NewModifiers;
150 Объявляет — TArray<FStormSyncFileModifierInfo> Modifiers = InMessage.Modifiers;
151 Перебор — for (const FStormSyncFileModifierInfo& Modifier : Modifiers)
153   Вызывает UE_LOGF(LogStormSyncClient, Display, "\t Original Modifier: %ls", *Modifier.ToString())
157   Если (Modifier.ModifierOperation == EStormSyncModifierOperation::Missing)
159     Объявляет — FStormSyncFileDependency FileDependency = FStormSyncCoreUtils::CreateStormSyncFile(Modifier.FileDependency.PackageName);
162     Если (!FileDependency.IsValid())
164       Вызывает UE_LOGF(LogStormSyncClient, Display, "\t\t Adding as missing locally, Modifier: %ls", *Modifier.ToString())
165       Вызывает NewModifiers.Add(Modifier)
166       Переходит к следующей итерации — continue;
170     Объявляет — FStormSyncFileDependency RemoteDependency = Modifier.FileDependency;
172     Объявляет — const bool bSameSize = FileDependency.FileSize == RemoteDependency.FileSize;
173     Объявляет — const bool bSameHash = FileDependency.FileHash == RemoteDependency.FileHash;
175     Если (!bSameSize || !bSameHash)
177       Вызывает UE_LOGF(LogStormSyncClient, Display, "\t\t Mismatched state locally, add it as overwrite operation. Modifier: %ls", *Modifier.ToString())
180       Вызывает NewModifiers.Add(FStormSyncFileModifierInfo(EStormSyncModifierOperation::Overwrite, RemoteDependency))
183   Иначе
185     Вызывает NewModifiers.Add(Modifier)
189 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncStatusMessageService::HandleStatusResponse - NewModifiers: %d", NewModifiers.Num())
190 Перебор — for (const FStormSyncFileModifierInfo& Modifier : NewModifiers)
192   Вызывает UE_LOGF(LogStormSyncClient, Display, "\t New Modifier: %ls", *Modifier.ToString())
196 Объявляет — FScopeLock ScopeLock(&HandlersCriticalSection);
197 Объявляет — const FOnStormSyncRequestStatusComplete* ResponseHandler = PendingStatusResponseHandlers.Find(InMessage.StatusRequestId);
198 Если (ResponseHandler && ResponseHandler->IsBound())
200   Вызывает ResponseHandler->Execute(MakeShared<FStormSyncTransportStatusResponse>(InMessage))
201   Вызывает PendingStatusResponseHandlers.Remove(InMessage.StatusRequestId)
```

<a id="sym-906506"></a>

## FStormSyncStatusMessageService::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 206 · function

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FStormSyncStatusMessageService::GetMessageEndpoint() const
```

AST · строки 206–214

```
208 Если (const TSharedPtr<IStormSyncTransportLocalEndpoint> LocalEndpoint = GetLocalEndpoint())
210   Возвращает LocalEndpoint->GetMessageEndpoint()
213 Возвращает nullptr
```

<a id="sym-906507"></a>

## FStormSyncStatusMessageService::GetLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.cpp, строка 216 · function

```
TSharedPtr<IStormSyncTransportLocalEndpoint> FStormSyncStatusMessageService::GetLocalEndpoint() const
```

Возвращает результат LocalEndpointWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает LocalEndpointWeak.Pin()
```

<a id="sym-906508"></a>

## FStormSyncStatusMessageService::FStormSyncStatusMessageService

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.h, строка 15 · prototype

```
FStormSyncStatusMessageService::FStormSyncStatusMessageService(TSharedPtr<IStormSyncTransportLocalEndpoint,ESPMode::ThreadSafe> InLocalEndpoint)
```

[Разбор связанной реализации](symbols-0907.md#sym-906494)

<a id="sym-906509"></a>

## FStormSyncStatusMessageService::InitializeMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.h, строка 19 · prototype

```
void FStormSyncStatusMessageService::InitializeMessageEndpoint(FMessageEndpointBuilder & InEndpointBuilder)
```

[Разбор связанной реализации](symbols-0907.md#sym-906496)

Комментарий исходника

```
~ Begin IStormSyncTransportMessageService interface
```

<a id="sym-906510"></a>

## FStormSyncStatusMessageService::RequestStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.h, строка 23 · prototype

```
void FStormSyncStatusMessageService::RequestStatus(const FMessageAddress & InRemoteAddress,const TArray<FName> & InPackageNames,const FOnStormSyncRequestStatusComplete & DoneDelegate)
```

[Разбор связанной реализации](symbols-0907.md#sym-906497)

Комментарий исходника

```
Request a status from the given remote address. The given delegate will be called when the response comes in
```

<a id="sym-906511"></a>

## FStormSyncStatusMessageService::AbortStatusRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.h, строка 26 · prototype

```
void FStormSyncStatusMessageService::AbortStatusRequest(const FGuid & InStatusRequestId)
```

[Разбор связанной реализации](symbols-0907.md#sym-906499)

Комментарий исходника

```
Abort a request using the GUID previously obtained via a call to RequestStatus
```

<a id="sym-906512"></a>

## FStormSyncStatusMessageService::AddResponseHandler

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.h, строка 39 · prototype

```
void FStormSyncStatusMessageService::AddResponseHandler(const FGuid & InId,const FOnStormSyncRequestStatusComplete & InDelegate)
```

[Разбор связанной реализации](symbols-0907.md#sym-906500)

Комментарий исходника

```
Helper to register a completion delegate protected by a critical section
```

<a id="sym-906513"></a>

## FStormSyncStatusMessageService::HandleStatusPing

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.h, строка 42 · prototype

```
void FStormSyncStatusMessageService::HandleStatusPing(const FStormSyncTransportStatusPing & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906501)

Комментарий исходника

```
TODO: Why do we have receive a message first
```

<a id="sym-906514"></a>

## FStormSyncStatusMessageService::HandleStatusRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.h, строка 45 · prototype

```
void FStormSyncStatusMessageService::HandleStatusRequest(const FStormSyncTransportStatusRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906502)

Комментарий исходника

```
Callback handler to receive status requests
```

<a id="sym-906515"></a>

## FStormSyncStatusMessageService::HandleStatusResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.h, строка 48 · prototype

```
void FStormSyncStatusMessageService::HandleStatusResponse(const FStormSyncTransportStatusResponse & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906505)

Комментарий исходника

```
Callback handler to receive status responses
```

<a id="sym-906516"></a>

## FStormSyncStatusMessageService::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.h, строка 51 · prototype

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FStormSyncStatusMessageService::GetMessageEndpoint() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906506)

Комментарий исходника

```
Returns message endpoint associated with local endpoint
```

<a id="sym-906517"></a>

## FStormSyncStatusMessageService::GetLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Services/StormSyncStatusMessageService.h, строка 53 · prototype

```
TSharedPtr<IStormSyncTransportLocalEndpoint> FStormSyncStatusMessageService::GetLocalEndpoint() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906507)

<a id="sym-906518"></a>

## FStormSyncTransportClientSocket::FStormSyncTransportClientSocket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 15 · function

```
FStormSyncTransportClientSocket::FStormSyncTransportClientSocket(const FIPv4Endpoint & InEndpoint)
```

AST · строки 15–23

```
16 Инициализирует — : ConnectionState(State_Connecting) , RemoteEndpoint(InEndpoint) , Thread(nullptr) , Socket(nullptr)
21 Записывает в Settings значение GetDefault<UStormSyncTransportSettings>()
22 Записывает в ConnectionRetryDelay значение Settings->GetConnectionRetryDelay()
```

<a id="sym-906519"></a>

## FStormSyncTransportClientSocket::~FStormSyncTransportClientSocket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 25 · function

```
FStormSyncTransportClientSocket::~FStormSyncTransportClientSocket()
```

AST · строки 25–53

```
27 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientSocket::~FStormSyncTransportClientSocket Destructor Closing socket and runnable to '%ls'", *RemoteEndpoint.ToString())
29 Если (Thread != nullptr)
31   Если (!bStopping)
33     Записывает в bStopping значение true
34     Вызывает Thread->WaitForCompletion()
36   Операция — delete Thread
39 Если (Socket)
41   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(Socket)
44 Если (ConnectionClosedDelegate.IsBound())
46   Вызывает ConnectionClosedDelegate.Unbind()
49 Если (ConnectionStateChangedDelegate.IsBound())
51   Вызывает ConnectionStateChangedDelegate.Unbind()
```

<a id="sym-906520"></a>

## FStormSyncTransportClientSocket::StartTransport

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 55 · function

```
void FStormSyncTransportClientSocket::StartTransport()
```

AST · строки 55–60

```
57 Вызывает check(Thread == nullptr)
58 Записывает в bStopping значение false
59 Записывает в Thread значение FRunnableThread::Create(this, *FString::Printf(TEXT("FStormSyncTransportClientSocket %s"), *RemoteEndpoint.ToString()), 128 * 1024, TPri_Normal)
```

<a id="sym-906521"></a>

## FStormSyncTransportClientSocket::StopTransport

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 62 · function

```
void FStormSyncTransportClientSocket::StopTransport()
```

AST · строки 62–81

```
64 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientSocket::StopTransport Closing socket and runnable to '%ls'", *RemoteEndpoint.ToString())
67 Если (Thread != nullptr)
69   Записывает в bStopping значение true
70   Вызывает Thread->WaitForCompletion()
71   Операция — delete Thread
72   Записывает в Thread значение nullptr
76 Если (Socket)
78   Вызывает Socket->Close()
79   Вызывает ConnectionClosedDelegate.ExecuteIfBound(RemoteEndpoint)
```

<a id="sym-906522"></a>

## FStormSyncTransportClientSocket::IsTransportRunning

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 83 · function

```
bool FStormSyncTransportClientSocket::IsTransportRunning() const
```

AST · строки 83–86

```
85 Возвращает !bStopping && Thread != nullptr
```

<a id="sym-906523"></a>

## FStormSyncTransportClientSocket::Init

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 88 · function

```
bool FStormSyncTransportClientSocket::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–93

```
92 Возвращает true
```

<a id="sym-906524"></a>

## FStormSyncTransportClientSocket::Stop

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 95 · function

```
void FStormSyncTransportClientSocket::Stop()
```

AST · строки 95–103

```
97 Если (Socket)
99   Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientSocket::Stop Closing socket to '%ls'", *RemoteEndpoint.ToString())
100   Вызывает Socket->Close()
101   Вызывает ConnectionClosedDelegate.ExecuteIfBound(RemoteEndpoint)
```

<a id="sym-906525"></a>

## FStormSyncTransportClientSocket::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 105 · function

```
uint32 FStormSyncTransportClientSocket::Run()
```

AST · строки 105–153

```
107 Вызывает UE_LOGF(LogStormSyncClient, Log, "Started Connection to '%ls'", *RemoteEndpoint.ToString())
109 Объявляет — double LastTime = FPlatformTime::Seconds();
110 Объявляет — constexpr float IdealFrameTime = 1.0f / 30.0f;
112 Объявляет — bool bListenerIsRunning = true;
114 Цикл с условием — while (bListenerIsRunning && !bStopping)
116   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
117   Объявляет — const double DeltaTime = CurrentTime - LastTime;
118   Записывает в LastTime значение CurrentTime
120   Если (DeltaTime > 1.2f)
122     Вызывает UE_LOGF(LogStormSyncClient, Warning, "Hitch detected; %.3f seconds since prior tick", DeltaTime)
125   Объявляет — FString StopReason;
126   Записывает в bListenerIsRunning значение Tick(StopReason)
128   Вызывает UE_LOGF(LogStormSyncClient, Verbose, "Running ... Connected: %ls (%ls), State: %ls, bListenerIsRunning: %ls %ls", IsConnected() ? TEXT("true") : TEXT("false"), *RemoteEndpoint.ToString(), *GetReadableConnectionState(ConnectionState), bListenerIsRunning ? TEXT("true") : TEXT("false"), *StopReason )
138   Если (!bListenerIsRunning && GetConnectionState() == State_Closed && ConnectionRetryDelay > 0)
140     Записывает в bListenerIsRunning значение TryReconnect()
143   Если (!bListenerIsRunning)
145     Вызывает UE_LOGF(LogStormSyncClient, Display, "Stopped. Reason: %ls", *StopReason)
149   Вызывает FPlatformProcess::Sleep(FMath::Max<float>(0.01f, IdealFrameTime - (FPlatformTime::Seconds() - CurrentTime)))
152 Возвращает 0
```

<a id="sym-906526"></a>

## FStormSyncTransportClientSocket::Tick

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 155 · function

```
bool FStormSyncTransportClientSocket::Tick(FString & StopReason)
```

AST · строки 155–234

```
157 Если (!Socket)
160   Возвращает true
165 Объявляет — int32 BytesRead;
166 Объявляет — uint8 Dummy;
167 Если (!Socket->Recv(&Dummy, 1, BytesRead, ESocketReceiveFlags::Peek))
169   Объявляет — const FString ErrorCode = GetSocketReadableErrorCode();
170   Записывает в StopReason значение FString::Printf(TEXT("Dummy read failed with code %s. Socket has closed [%s]"), *ErrorCode, *RemoteEndpoint.ToString())
171   Вызывает UE_LOGF(LogStormSyncClient, Verbose, "%ls", *StopReason)
174   Объявляет — FScopeLock SendLock(&SendCriticalSection);
175   Записывает в ConnectionState значение State_Closed
176   Записывает в bSending значение false
178   Вызывает ConnectionStateChangedDelegate.ExecuteIfBound()
180   Возвращает false
185 Если (!Socket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromSeconds(SocketWaitForReadTimeSeconds)))
187   Объявляет — const bool bConnectionOk = Socket->GetConnectionState() != SCS_ConnectionError;
188   Если (!bConnectionOk)
190     Записывает в StopReason значение FString::Printf(TEXT("Wait for read failed. Socket connection state is errored [%s]"), *RemoteEndpoint.ToString())
193   Возвращает bConnectionOk
196 Объявляет — uint32 BufferSize = 0;
197 Если (Socket->HasPendingData(BufferSize))
199   Объявляет — TArray<uint8> ReceiveBuffer;
200   Вызывает ReceiveBuffer.SetNumUninitialized(BufferSize)
202   Объявляет — int32 BytesRead = 0;
203   Если (!Socket->Recv(ReceiveBuffer.GetData(), ReceiveBuffer.Num(), BytesRead))
205     Объявляет — const FString ErrorCode = GetSocketReadableErrorCode();
206     Записывает в StopReason значение FString::Printf(TEXT("Read failed with code %s [%s]"), *ErrorCode, *RemoteEndpoint.ToString())
207     Вызывает UE_LOGF(LogStormSyncClient, Verbose, "%ls", *StopReason)
208     Возвращает false
211   Вызывает UpdateConnectionState(State_Connected)
213   Если (BytesRead > 0)
215     Вызывает check(BytesRead == ReceiveBuffer.Num())
216     Обновляет TotalBytesReceived операцией += с BytesRead
218     Вызывает ParseIncomingBytes(BytesRead, ReceiveBuffer)
220   Иначе
223     Возвращает true
227 Если (IsEngineExitRequested())
229   Записывает в StopReason значение FString::Printf(TEXT("Engine is requesting exit"))
230   Возвращает false
233 Возвращает true
```

<a id="sym-906527"></a>

## FStormSyncTransportClientSocket::TryReconnect

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 236 · function

```
bool FStormSyncTransportClientSocket::TryReconnect()
```

AST · строки 236–268

```
238 Объявляет — bool bReconnectPending;
242 Объявляет — FScopeLock SendLock(&SendCriticalSection);
244 Если (Socket)
246   Вызывает Socket->Close()
247   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(Socket)
248   Записывает в Socket значение nullptr
250   Вызывает ConnectionClosedDelegate.ExecuteIfBound(RemoteEndpoint)
253 Вызывает FPlatformProcess::Sleep(ConnectionRetryDelay)
255 Записывает в bReconnectPending значение Connect()
256 Если (bReconnectPending)
258   Записывает в ConnectionState значение State_DisconnectReconnectPending
262 Если (bReconnectPending)
264   Вызывает ConnectionStateChangedDelegate.ExecuteIfBound()
267 Возвращает bReconnectPending
```

<a id="sym-906528"></a>

## FStormSyncTransportClientSocket::Connect

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 270 · function

```
bool FStormSyncTransportClientSocket::Connect()
```

AST · строки 270–371

```
272 Объявляет — bool bSuccess = false;
273 Вызывает UE_LOGF(LogStormSyncClient, Verbose, "Connection to '%ls', trying...", *RemoteEndpoint.ToString())
275 Записывает в Socket значение FTcpSocketBuilder(SocketDescription) .WithSendBufferSize(SocketBufferSize) .WithReceiveBufferSize(SocketBufferSize)
279 Если (Socket && Socket->Connect(RemoteEndpoint.ToInternetAddr().Get()))
281   Объявляет — const ESocketConnectionState SocketConnectionState = Socket->GetConnectionState();
286   Если (SocketConnectionState != SCS_ConnectionError)
288     Записывает в bSuccess значение true
290     Объявляет — FScopeLock SendLock(&SendCriticalSection);
291     Записывает в ConnectionState значение State_Connected
293     Вызывает ConnectionStateChangedDelegate.ExecuteIfBound()
295     Вызывает UE_LOGF(LogStormSyncClient, Display, "Connection to %ls successful. Connection State: %ls", *RemoteEndpoint.ToString(), *GetSocketReadableConnectionState(SocketConnectionState) )
302   Иначе
304     Записывает в bSuccess значение false
306     Объявляет — const FString SocketErrorCode = GetSocketReadableErrorCode();
307     Вызывает UE_LOGF(LogStormSyncClient, Warning, "Socket connected to %ls with invalid state: %ls (Last Error Code: %ls)", *RemoteEndpoint.ToString(), *GetSocketReadableConnectionState(SocketConnectionState), *SocketErrorCode )
314     Вызывает UE_LOGF(LogStormSyncClient, Warning, "\t- Ensure the connection is on the correct subnet.")
315     Вызывает UE_LOGF(LogStormSyncClient, Warning, "\t- Ensure the firewall settings are not blocking the connection.")
319 Если (!bSuccess)
321   Если (Socket)
323     Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(Socket)
324     Записывает в Socket значение nullptr
326   Возвращает false
330 Если (Socket)
333   Если (!Socket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromSeconds(SocketWaitForReadTimeSeconds)))
335     Вызывает UE_LOGF(LogStormSyncClient, Warning, "Connect wait for state packet failed. We were able to connect to %ls but server didn't respond (Last Error Code: %ls)", *RemoteEndpoint.ToString(), *GetSocketReadableErrorCode() )
341     Возвращает false
344   Объявляет — uint32 PendingDataSize = 0;
345   Если (Socket->HasPendingData(PendingDataSize))
347     Объявляет — TArray<uint8> Buffer;
348     Вызывает Buffer.AddUninitialized(PendingDataSize)
349     Объявляет — int32 BytesRead = 0;
350     Если (!Socket->Recv(Buffer.GetData(), PendingDataSize, BytesRead, ESocketReceiveFlags::None))
352       Вызывает UE_LOGF(LogStormSyncClient, Error, "Error while receiving data via endpoint %ls", *RemoteEndpoint.ToString())
353       Возвращает false
356     Объявляет — TArray<uint8> MessageBuffer;
357     Цикл — for (int32 i = 0; i < BytesRead; ++i)
359       Вызывает MessageBuffer.Add(Buffer[i])
360       Если (Buffer[i] == '\x00')
362         Объявляет — const FString Message(UTF8_TO_TCHAR(MessageBuffer.GetData()));
363         Вызывает ParseIncomingMessage(Message, RemoteEndpoint)
364         Вызывает MessageBuffer.Empty()
370 Возвращает bSuccess
```

<a id="sym-906529"></a>

## FStormSyncTransportClientSocket::CloseSocket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 373 · function

```
void FStormSyncTransportClientSocket::CloseSocket(const bool bShouldTriggerEvent)
```

AST · строки 373–385

```
375 Если (Socket)
377   Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientSocket::CloseSocket Closing socket to '%ls'", *RemoteEndpoint.ToString())
378   Вызывает Socket->Close()
380   Если (bShouldTriggerEvent)
382     Вызывает ConnectionClosedDelegate.ExecuteIfBound(RemoteEndpoint)
```

<a id="sym-906530"></a>

## FStormSyncTransportClientSocket::IsConnected

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 387 · function

```
bool FStormSyncTransportClientSocket::IsConnected() const
```

AST · строки 387–390

```
389 Возвращает Socket && Socket->GetConnectionState() == SCS_Connected
```

<a id="sym-906531"></a>

## FStormSyncTransportClientSocket::SendBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 392 · function

```
void FStormSyncTransportClientSocket::SendBuffer(const FStormSyncBuffer & InBuffer)
```

AST · строки 392–412

```
394 Объявляет — const int32 BufferSize = InBuffer.Num();
396 Записывает в CurrentBytes значение 0
397 Записывает в TotalBytes значение BufferSize
399 Объявляет — const EConnectionState State = GetConnectionState();
401 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientSocket::SendBuffer - Sending buffer of size %d to %ls:%d endpoint (State: %ls)", BufferSize, *RemoteEndpoint.Address.ToString(), RemoteEndpoint.Port, *GetReadableConnectionState(State) )
411 Записывает в bSending значение Send(InBuffer.GetData(), BufferSize)
```

<a id="sym-906532"></a>

## FStormSyncTransportClientSocket::GetConnectionState

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 414 · function

```
FStormSyncTransportClientSocket::EConnectionState FStormSyncTransportClientSocket::GetConnectionState() const
```

AST · строки 414–417

```
416 Возвращает ConnectionState
```

<a id="sym-906533"></a>

## FStormSyncTransportClientSocket::GetReadableConnectionState

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 419 · function

```
FString FStormSyncTransportClientSocket::GetReadableConnectionState(const EConnectionState State)
```

AST · строки 419–429

```
421 Выбор ветви — switch (State)
423   Ветка State_Connecting
423     Возвращает TEXT("STATE_Connecting")
424   Ветка State_Connected
424     Возвращает TEXT("STATE_Connected")
425   Ветка State_DisconnectReconnectPending
425     Возвращает TEXT("STATE_DisconnectReconnectPending")
426   Ветка State_Closed
426     Возвращает TEXT("STATE_Closed")
427   Ветка default
427     Возвращает TEXT("Unknown State")
428 Операция — ;
```

<a id="sym-906534"></a>

## FStormSyncTransportClientSocket::Send

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 431 · function

```
bool FStormSyncTransportClientSocket::Send(const uint8 * Data,uint32 Size,const bool bPrependSize)
```

AST · строки 431–482

```
433 Если (!Socket)
435   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientSocket::Send - Socket is not active. Make sure to call Connect() prior to sending buffers.")
436   Возвращает false
439 Если (ConnectionState != State_Connected)
441   Вызывает UE_LOGF(LogStormSyncClient, Warning, "FStormSyncTransportClientSocket::Send - Connection State seems to be invalid: %ls (Socket State: %ls, Last Socket Error: %ls)", *GetReadableConnectionState(ConnectionState), *GetSocketReadableConnectionState(Socket->GetConnectionState()), *GetSocketReadableErrorCode() )
449   Вызывает UE_LOGF(LogStormSyncClient, Warning, "Attempted to send a socket message but no socket connected, ignoring...")
450   Возвращает false
453 Объявляет — FScopeLock SendLock(&SendCriticalSection);
456 Если (!Socket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::FromSeconds(SocketWaitForWriteTimeSeconds)))
458   Возвращает false
461 Объявляет — TArray<uint8> Buffer;
463 Если (bPrependSize)
466   Вызывает Buffer.Append(reinterpret_cast<uint8*>(&Size), sizeof(uint32))
469 Вызывает Buffer.Append(Data, Size)
471 Вызывает UE_LOGF(LogStormSyncClient, Display, "Client: Sending %d bytes (Size: %d) ...", Buffer.Num(), Size)
472 Если (!BlockingSend(Buffer.GetData(), Buffer.Num()))
474   Объявляет — const FString ErrorCode = GetSocketReadableErrorCode();
475   Вызывает UE_LOGF(LogStormSyncClient, Warning, "FStormSyncTransportClientSocket::BlockingSend failed with code %ls", *ErrorCode)
476   Возвращает false
479 Обновляет TotalBytesSent операцией += с Buffer.Num()
481 Возвращает true
```

<a id="sym-906535"></a>

## FStormSyncTransportClientSocket::BlockingSend

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 484 · function

```
bool FStormSyncTransportClientSocket::BlockingSend(const uint8 * Data,int32 BytesToSend)
```

AST · строки 484–507

```
486 Цикл с условием — while (BytesToSend > 0)
488   Цикл с условием — while (!Socket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::FromSeconds(SocketWaitForWriteTimeSeconds)))
490     Если (Socket->GetConnectionState() == SCS_ConnectionError)
492       Возвращает false
496   Объявляет — int32 BytesSent = 0;
497   Если (!Socket->Send(Data, BytesToSend, BytesSent))
499     Возвращает false
502   Обновляет BytesToSend операцией -= с BytesSent
503   Обновляет Data операцией += с BytesSent
506 Возвращает true
```

<a id="sym-906536"></a>

## FStormSyncTransportClientSocket::ParseIncomingBytes

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 509 · function

```
void FStormSyncTransportClientSocket::ParseIncomingBytes(const int32 InNumBytesRead,const TArray<uint8> & InBytes)
```

AST · строки 509–524

```
511 Объявляет — TArray<uint8> MessageBuffer;
512 Вызывает MessageBuffer.Reserve(InNumBytesRead)
514 Цикл — for (int32 i = 0; i < InNumBytesRead; ++i)
516   Вызывает MessageBuffer.Add(InBytes[i])
517   Если (InBytes[i] == '\x00')
519     Объявляет — const FString Message(UTF8_TO_TCHAR(MessageBuffer.GetData()));
520     Вызывает ParseIncomingMessage(Message, RemoteEndpoint)
521     Вызывает MessageBuffer.Reset()
```

<a id="sym-906537"></a>

## FStormSyncTransportClientSocket::ParseIncomingMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 526 · function

```
bool FStormSyncTransportClientSocket::ParseIncomingMessage(const FString & InMessage,const FIPv4Endpoint & InEndpoint)
```

AST · строки 526–586

```
528 Вызывает UE_LOGF(LogStormSyncClient, VeryVerbose, "FStormSyncTransportClientSocket::ParseIncomingMessage from %ls - Message: %ls", *InEndpoint.ToString(), *InMessage)
530 Объявляет — const TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(InMessage);
531 Объявляет — TSharedPtr<FJsonObject> JsonData;
533 Если (!FJsonSerializer::Deserialize(Reader, JsonData))
535   Возвращает false
538 Объявляет — const TSharedPtr<FJsonValue> CommandField = JsonData->TryGetField(TEXT("command"));
539 Если (!CommandField.IsValid())
541   Возвращает false
544 Объявляет — const FString CommandName = CommandField->AsString().ToLower();
547 Если (CommandName == TEXT("size"))
549   Объявляет — const FString FieldName = TEXT("receivedBytes");
550   Объявляет — double ReceivedBytes;
551   Если (!JsonData->TryGetNumberField(FieldName, ReceivedBytes))
553     Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientSocket::ParseIncomingMessage \"size\" command missing required field \"%ls\" or not able to convert to number", *FieldName )
558     Возвращает false
562   Объявляет — TWeakPtr<FStormSyncTransportClientSocket, ESPMode::ThreadSafe> LocalWeakThis(SharedThis(this));
563   Вызывает AsyncTask(ENamedThreads::GameThread, [LocalWeakThis, ReceivedBytes]() { if (const TSharedPtr<FStormSyncTransportClientSocket, ESPMode::ThreadSafe> StrongThis = LocalWeakThis.Pin(); StrongThis.IsValid()) { StrongThis->ReceivedSizeDelegate.ExecuteIfBound(ReceivedBytes); } })
572 Иначе
572   Если (CommandName == TEXT("transfer_complete"))
575     Объявляет — TWeakPtr<FStormSyncTransportClientSocket, ESPMode::ThreadSafe> LocalWeakThis(SharedThis(this));
576     Вызывает AsyncTask(ENamedThreads::GameThread, [LocalWeakThis]() { if (const TSharedPtr<FStormSyncTransportClientSocket, ESPMode::ThreadSafe> StrongThis = LocalWeakThis.Pin(); StrongThis.IsValid()) { StrongThis->TransferCompleteDelegate.ExecuteIfBound(); } })
585 Возвращает true
```

<a id="sym-906538"></a>

## FStormSyncTransportClientSocket::ParseIncomingMessage::__anonc14e62bb0102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 564 · function

```
FStormSyncTransportClientSocket::ParseIncomingMessage::__anonc14e62bb0102()
```

Лямбда AST · строки 564–569

```
563 Захват лямбды — [LocalWeakThis, ReceivedBytes]
565 Если (const TSharedPtr<FStormSyncTransportClientSocket, ESPMode::ThreadSafe> StrongThis = LocalWeakThis.Pin(); StrongThis.IsValid())
567   Вызывает StrongThis->ReceivedSizeDelegate.ExecuteIfBound(ReceivedBytes)
```

<a id="sym-906539"></a>

## FStormSyncTransportClientSocket::ParseIncomingMessage::__anonc14e62bb0202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 577 · function

```
FStormSyncTransportClientSocket::ParseIncomingMessage::__anonc14e62bb0202()
```

Лямбда AST · строки 577–582

```
576 Захват лямбды — [LocalWeakThis]
578 Если (const TSharedPtr<FStormSyncTransportClientSocket, ESPMode::ThreadSafe> StrongThis = LocalWeakThis.Pin(); StrongThis.IsValid())
580   Вызывает StrongThis->TransferCompleteDelegate.ExecuteIfBound()
```

<a id="sym-906540"></a>

## FStormSyncTransportClientSocket::UpdateConnectionState

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 588 · function

```
void FStormSyncTransportClientSocket::UpdateConnectionState(const EConnectionState InNewState)
```

AST · строки 588–600

```
590 Объявляет — const EConnectionState PrevState = GetConnectionState();
592 Объявляет — FScopeLock SendLock(&SendCriticalSection);
593 Записывает в ConnectionState значение InNewState
596 Если (PrevState != ConnectionState)
598   Вызывает ConnectionStateChangedDelegate.ExecuteIfBound()
```

<a id="sym-906541"></a>

## FStormSyncTransportClientSocket::GetSocketReadableErrorCode

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 602 · function

```
FString FStormSyncTransportClientSocket::GetSocketReadableErrorCode()
```

AST · строки 602–607

```
604 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
605 Объявляет — const ESocketErrors LastError = SocketSubsystem->GetLastErrorCode();
606 Возвращает FString::Printf(TEXT("%s (%d)"), SocketSubsystem->GetSocketError(LastError), static_cast<int32>(LastError))
```

<a id="sym-906542"></a>

## FStormSyncTransportClientSocket::GetSocketReadableConnectionState

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.cpp, строка 609 · function

```
FString FStormSyncTransportClientSocket::GetSocketReadableConnectionState(const ESocketConnectionState InState)
```

AST · строки 609–618

```
611 Выбор ветви — switch (InState)
613   Ветка SCS_NotConnected
613     Возвращает TEXT("SCS_NotConnected")
614   Ветка SCS_Connected
614     Возвращает TEXT("SCS_Connected")
615   Ветка SCS_ConnectionError
615     Возвращает TEXT("SCS_ConnectionError (Indicates that the end point refused the connection or couldn't be reached)")
616   Ветка default
616     Возвращает TEXT("Unknown State")
```

<a id="sym-906543"></a>

## FStormSyncTransportClientSocket::FStormSyncTransportClientSocket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 51 · prototype

```
FStormSyncTransportClientSocket::FStormSyncTransportClientSocket(const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0907.md#sym-906518)

Комментарий исходника

```
Creates and initializes a new instance.

@param InEndpoint The IP endpoint of the remote listener
```

<a id="sym-906544"></a>

## FStormSyncTransportClientSocket::~FStormSyncTransportClientSocket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 54 · prototype

```
FStormSyncTransportClientSocket::~FStormSyncTransportClientSocket()
```

[Разбор связанной реализации](symbols-0907.md#sym-906519)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-906545"></a>

## FStormSyncTransportClientSocket::StartTransport

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 57 · prototype

```
void FStormSyncTransportClientSocket::StartTransport()
```

[Разбор связанной реализации](symbols-0907.md#sym-906520)

Комментарий исходника

```
Starts processing of the connection. Needs to be called immediately after construction
```

<a id="sym-906546"></a>

## FStormSyncTransportClientSocket::StopTransport

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 60 · prototype

```
void FStormSyncTransportClientSocket::StopTransport()
```

[Разбор связанной реализации](symbols-0907.md#sym-906521)

Комментарий исходника

```
Stops processing of the connection
```

<a id="sym-906547"></a>

## FStormSyncTransportClientSocket::IsTransportRunning

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 63 · prototype

```
bool FStormSyncTransportClientSocket::IsTransportRunning() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906522)

Комментарий исходника

```
Returns whether processing of the connection is currently active
```

<a id="sym-906548"></a>

## FStormSyncTransportClientSocket::Init

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 66 · prototype

```
bool FStormSyncTransportClientSocket::Init()
```

[Разбор связанной реализации](symbols-0907.md#sym-906523)

Комментарий исходника

```
~ Begin FRunnable interface
```

<a id="sym-906549"></a>

## FStormSyncTransportClientSocket::Stop

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 67 · prototype

```
void FStormSyncTransportClientSocket::Stop()
```

[Разбор связанной реализации](symbols-0907.md#sym-906524)

<a id="sym-906550"></a>

## FStormSyncTransportClientSocket::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 68 · prototype

```
uint32 FStormSyncTransportClientSocket::Run()
```

[Разбор связанной реализации](symbols-0907.md#sym-906525)

<a id="sym-906551"></a>

## FStormSyncTransportClientSocket::Tick

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 76 · prototype

```
bool FStormSyncTransportClientSocket::Tick(FString & StopReason)
```

[Разбор связанной реализации](symbols-0907.md#sym-906526)

Комментарий исходника

```
Main tick handler and throttled by Run(). Listens for incoming data on our connected socket.

Returns false if RequestEngineExit was called.
```

<a id="sym-906552"></a>

## FStormSyncTransportClientSocket::TryReconnect

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 79 · prototype

```
bool FStormSyncTransportClientSocket::TryReconnect()
```

[Разбор связанной реализации](symbols-0907.md#sym-906527)

Комментарий исходника

```
Attempts to reconnect to configured endpoint
```

<a id="sym-906553"></a>

## FStormSyncTransportClientSocket::Connect

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 86 · prototype

```
bool FStormSyncTransportClientSocket::Connect()
```

[Разбор связанной реализации](symbols-0907.md#sym-906528)

Комментарий исходника

```
Create the tcp socket and tries to establish connection on the configured endpoint.

@return true if we wera able to connect
```

<a id="sym-906554"></a>

## FStormSyncTransportClientSocket::CloseSocket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 89 · prototype

```
void FStormSyncTransportClientSocket::CloseSocket(const bool bShouldTriggerEvent=false)
```

[Разбор связанной реализации](symbols-0907.md#sym-906529)

Комментарий исходника

```
Explicitly close the underlying socket (usually prior to reconnecting)
```

<a id="sym-906555"></a>

## FStormSyncTransportClientSocket::IsConnected

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 92 · prototype

```
bool FStormSyncTransportClientSocket::IsConnected() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906530)

Комментарий исходника

```
Returns whether socket is valid and connection status is ok
```

<a id="sym-906556"></a>

## FStormSyncTransportClientSocket::SendBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 99 · prototype

```
void FStormSyncTransportClientSocket::SendBuffer(const FStormSyncBuffer & InBuffer)
```

[Разбор связанной реализации](symbols-0907.md#sym-906531)

Комментарий исходника

```
Main utility method to send a buffer over the tcp connection (Connection must have been established before using Connect())

@param InBuffer The raw buffer to send
```

<a id="sym-906557"></a>

## FStormSyncTransportClientSocket::GetConnectionState

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 106 · prototype

```
EConnectionState FStormSyncTransportClientSocket::GetConnectionState() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906532)

Комментарий исходника

```
Gets the current state of the connection.

@return EConnectionState current state.
```

<a id="sym-906558"></a>

## FStormSyncTransportClientSocket::GetReadableConnectionState

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 113 · prototype

```
FString FStormSyncTransportClientSocket::GetReadableConnectionState(EConnectionState State)
```

[Разбор связанной реализации](symbols-0907.md#sym-906533)

Комментарий исходника

```
Returns a human readable string from a connection state

@param State the state to convert to string
```

<a id="sym-906559"></a>

## FStormSyncTransportClientSocket::OnConnectionClosed

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 120 · function

```
FStormSyncOnConnectionClosed & FStormSyncTransportClientSocket::OnConnectionClosed()
```

Границы Ctags · строки 120–120

```
120 Возвращает ConnectionClosedDelegate
```

<a id="sym-906560"></a>

## FStormSyncTransportClientSocket::OnConnectionStateChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 127 · function

```
FStormSyncOnConnectionStateChanged & FStormSyncTransportClientSocket::OnConnectionStateChanged()
```

Границы Ctags · строки 127–127

```
127 Возвращает ConnectionStateChangedDelegate
```

<a id="sym-906561"></a>

## FStormSyncTransportClientSocket::OnReceivedSizeDelegate

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 134 · function

```
FStormSyncOnReceivedSize & FStormSyncTransportClientSocket::OnReceivedSizeDelegate()
```

Границы Ctags · строки 134–134

```
134 Возвращает ReceivedSizeDelegate
```

<a id="sym-906562"></a>

## FStormSyncTransportClientSocket::OnTransferComplete

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 141 · function

```
FStormSyncOnTransferComplete & FStormSyncTransportClientSocket::OnTransferComplete()
```

Границы Ctags · строки 141–141

```
141 Возвращает TransferCompleteDelegate
```

<a id="sym-906563"></a>

## FStormSyncTransportClientSocket::GetRemoteEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 148 · function

```
FIPv4Endpoint FStormSyncTransportClientSocket::GetRemoteEndpoint() const
```

AST · строки 148–148

```
148 Возвращает RemoteEndpoint
```

<a id="sym-906564"></a>

## FStormSyncTransportClientSocket::GetTotalBytesReceived

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 155 · function

```
uint64 FStormSyncTransportClientSocket::GetTotalBytesReceived() const
```

AST · строки 155–155

```
155 Возвращает TotalBytesReceived
```

<a id="sym-906565"></a>

## FStormSyncTransportClientSocket::GetTotalBytesSent

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 162 · function

```
uint64 FStormSyncTransportClientSocket::GetTotalBytesSent() const
```

AST · строки 162–162

```
162 Возвращает TotalBytesReceived
```

<a id="sym-906566"></a>

## FStormSyncTransportClientSocket::IsSending

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 169 · function

```
bool FStormSyncTransportClientSocket::IsSending() const
```

AST · строки 169–169

```
169 Возвращает bSending
```

<a id="sym-906567"></a>

## FStormSyncTransportClientSocket::Send

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 243 · prototype

```
bool FStormSyncTransportClientSocket::Send(const uint8 * Data,uint32 Size,bool bPrependSize=true)
```

[Разбор связанной реализации](symbols-0907.md#sym-906534)

Комментарий исходника

```
Main utility method to send an arbitrary data buffer over the tcp socket.

If bPrependSize is set to true (the default), the raw size of the buffer is sent as an "header" in the tcp stream, so that remote
knows how many bytes it's gonna receive.

Connection must have been established before using Connect().
```

<a id="sym-906568"></a>

## FStormSyncTransportClientSocket::BlockingSend

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 246 · prototype

```
bool FStormSyncTransportClientSocket::BlockingSend(const uint8 * Data,int32 BytesToSend)
```

[Разбор связанной реализации](symbols-0907.md#sym-906535)

Комментарий исходника

```
Try to send data, but if all data is not sent in one go, block on send until data is sent or an error occurs
```

<a id="sym-906569"></a>

## FStormSyncTransportClientSocket::ParseIncomingBytes

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 254 · prototype

```
void FStormSyncTransportClientSocket::ParseIncomingBytes(const int32 InNumBytesRead,const TArray<uint8> & InBytes)
```

[Разбор связанной реализации](symbols-0907.md#sym-906536)

Комментарий исходника

```
Called from Tick and handles an incoming chunk of data.

We expect server to respond with the overall number of bytes it received so far, which we use
here to update the notification widget progress bar.
```

<a id="sym-906570"></a>

## FStormSyncTransportClientSocket::ParseIncomingMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 264 · prototype

```
bool FStormSyncTransportClientSocket::ParseIncomingMessage(const FString & InMessage,const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0907.md#sym-906537)

Комментарий исходника

```
Parses an incoming message from server (JSON serialized struct). It is right now:

- (state) used on connection, while we wait for server to respond with a FStormSyncTransportTcpStatePacket indicating connection was successful.
- (size) used when remote is receiving bytes, responding back with the total amount of bytes received so far.

On "size" packets, the ReceivedSizeDelegate is triggered with the amount of bytes received.
```

<a id="sym-906571"></a>

## FStormSyncTransportClientSocket::UpdateConnectionState

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 267 · prototype

```
void FStormSyncTransportClientSocket::UpdateConnectionState(EConnectionState InNewState)
```

[Разбор связанной реализации](symbols-0907.md#sym-906540)

Комментарий исходника

```
Updates connection state and triggers delegate if it changed
```

<a id="sym-906572"></a>

## FStormSyncTransportClientSocket::GetSocketReadableErrorCode

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 270 · prototype

```
FString FStormSyncTransportClientSocket::GetSocketReadableErrorCode()
```

[Разбор связанной реализации](symbols-0907.md#sym-906541)

Комментарий исходника

```
Internal helper returning a formatted string with last error encountered by underlying socket subsystem (Format: ErrorCodeString (ErrorCode))
```

<a id="sym-906573"></a>

## FStormSyncTransportClientSocket::GetSocketReadableConnectionState

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Socket/StormSyncTransportClientSocket.h, строка 273 · prototype

```
FString FStormSyncTransportClientSocket::GetSocketReadableConnectionState(ESocketConnectionState InState)
```

[Разбор связанной реализации](symbols-0907.md#sym-906542)

Комментарий исходника

```
Internal helper returning a formatted string with current socket connection state (Format: State (Description))
```

<a id="sym-906574"></a>

## FStormSyncTransportClientEndpoint::FStormSyncTransportClientEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 22 · function

```
FStormSyncTransportClientEndpoint::FStormSyncTransportClientEndpoint()
```

AST · строки 22–26

```
24 Записывает в MessageBusPtr значение IMessagingModule::Get().GetDefaultBus()
25 Вызывает check(MessageBusPtr.IsValid())
```

<a id="sym-906575"></a>

## FStormSyncTransportClientEndpoint::~FStormSyncTransportClientEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 28 · function

```
FStormSyncTransportClientEndpoint::~FStormSyncTransportClientEndpoint()
```

Передаёт управление ShutdownMessaging без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает ShutdownMessaging()
```

<a id="sym-906576"></a>

## FStormSyncTransportClientEndpoint::InitializeMessaging

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 33 · function

```
void FStormSyncTransportClientEndpoint::InitializeMessaging(const FString & InEndpointFriendlyName)
```

AST · строки 33–75

```
36 Если (MessageEndpoint.IsValid())
38   Вызывает UE_LOGF(LogStormSyncClient, Warning, "FStormSyncTransportClientEndpoint::InitializeMessaging - Message endpoint already initialized")
39   Завершает вызов без значения
42 Объявляет — const IMessageBusPtr MessageBus = MessageBusPtr.Pin();
43 Если (!MessageBus.IsValid())
45   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientEndpoint::InitializeMessaging - Default message bus is invalid")
46   Завершает вызов без значения
50 Объявляет — const FString MessageEndpointName = FString::Printf(TEXT("StormSync%sEndpoint"), *InEndpointFriendlyName);
51 Вызывает UE_LOGF(LogStormSyncClient, Verbose, "FStormSyncTransportClientEndpoint::InitializeMessaging - Setting up %ls message endpoint", *MessageEndpointName)
53 Объявляет — FMessageEndpointBuilder EndpointBuilder = FMessageEndpoint::Builder(*MessageEndpointName, MessageBus.ToSharedRef()) .ReceivingOnThread(ENamedThreads::Type::GameThread);
56 Вызывает EndpointBuilder.Handling<FStormSyncTransportPongMessage>(this, &FStormSyncTransportClientEndpoint::HandlePongMessage)
59 Записывает в StatusService значение MakeShared<FStormSyncStatusMessageService>(AsShared())
60 Вызывает StatusService->InitializeMessageEndpoint(EndpointBuilder)
62 Записывает в PushService значение MakeShared<FStormSyncPushMessageService>(AsShared())
63 Вызывает PushService->InitializeMessageEndpoint(EndpointBuilder)
65 Записывает в PullService значение MakeShared<FStormSyncPullMessageService>(AsShared())
66 Вызывает PullService->InitializeMessageEndpoint(EndpointBuilder)
69 Записывает в MessageEndpoint значение EndpointBuilder.Build()
70 Вызывает check(MessageEndpoint.IsValid())
73 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::InitializeMessaging - Subscribe to messages")
74 Вызывает MessageEndpoint->Subscribe<FStormSyncTransportStatusPing>()
```

<a id="sym-906577"></a>

## FStormSyncTransportClientEndpoint::ShutdownMessaging

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 77 · function

```
void FStormSyncTransportClientEndpoint::ShutdownMessaging()
```

AST · строки 77–93

```
80 Если (MessageEndpoint.IsValid())
82   Вызывает MessageEndpoint->Disable()
83   Вызывает MessageEndpoint.Reset()
86 Если (StatusService.IsValid())
88   Вызывает StatusService.Reset()
92 Вызывает Connections.Empty()
```

<a id="sym-906578"></a>

## FStormSyncTransportClientEndpoint::IsRunning

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 95 · function

```
bool FStormSyncTransportClientEndpoint::IsRunning() const
```

AST · строки 95–98

```
97 Возвращает MessageEndpoint.IsValid() && MessageEndpoint->IsEnabled()
```

<a id="sym-906579"></a>

## FStormSyncTransportClientEndpoint::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 100 · function

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FStormSyncTransportClientEndpoint::GetMessageEndpoint() const
```

AST · строки 100–103

```
102 Возвращает MessageEndpoint
```

<a id="sym-906580"></a>

## FStormSyncTransportClientEndpoint::RequestStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 105 · function

```
void FStormSyncTransportClientEndpoint::RequestStatus(const FMessageAddress & InRemoteAddress,const TArray<FName> & InPackageNames,const FOnStormSyncRequestStatusComplete & InDoneDelegate) const
```

AST · строки 105–114

```
107 Если (!StatusService.IsValid())
109   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientEndpoint::RequestStatus - Status message service is invalid")
110   Завершает вызов без значения
113 Вызывает StatusService->RequestStatus(InRemoteAddress, InPackageNames, InDoneDelegate)
```

<a id="sym-906581"></a>

## FStormSyncTransportClientEndpoint::RequestPushPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 116 · function

```
void FStormSyncTransportClientEndpoint::RequestPushPackages(const FMessageAddress & InRemoteAddress,const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FOnStormSyncPushComplete & InDoneDelegate) const
```

AST · строки 116–125

```
118 Если (!PushService.IsValid())
120   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientEndpoint::RequestPushPackages - Push message service is invalid")
121   Завершает вызов без значения
124 Вызывает PushService->RequestPushPackages(InRemoteAddress, InPackageDescriptor, InPackageNames, InDoneDelegate)
```

<a id="sym-906582"></a>

## FStormSyncTransportClientEndpoint::RequestPullPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 127 · function

```
void FStormSyncTransportClientEndpoint::RequestPullPackages(const FMessageAddress & InRemoteAddress,const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FOnStormSyncPullComplete & InDoneDelegate) const
```

AST · строки 127–136

```
129 Если (!PullService.IsValid())
131   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientEndpoint::RequestPullPackages - Pull message service is invalid")
132   Завершает вызов без значения
135 Вызывает PullService->RequestPullPackages(InRemoteAddress, InPackageDescriptor, InPackageNames, InDoneDelegate)
```

<a id="sym-906583"></a>

## FStormSyncTransportClientEndpoint::AbortStatusRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 138 · function

```
void FStormSyncTransportClientEndpoint::AbortStatusRequest(const FGuid & InStatusRequestId) const
```

AST · строки 138–147

```
140 Если (!StatusService.IsValid())
142   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientEndpoint::AbortStatusRequest - Status message service is invalid")
143   Завершает вызов без значения
146 Вызывает StatusService->AbortStatusRequest(InStatusRequestId)
```

<a id="sym-906584"></a>

## FStormSyncTransportClientEndpoint::AbortPushRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 149 · function

```
void FStormSyncTransportClientEndpoint::AbortPushRequest(const FGuid & InPushRequestId) const
```

AST · строки 149–158

```
151 Если (!PushService.IsValid())
153   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientEndpoint::AbortPushRequest - Status message service is invalid")
154   Завершает вызов без значения
157 Вызывает PushService->AbortPushRequest(InPushRequestId)
```

<a id="sym-906585"></a>

## FStormSyncTransportClientEndpoint::AbortPullRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 160 · function

```
void FStormSyncTransportClientEndpoint::AbortPullRequest(const FGuid & InPullRequestId) const
```

AST · строки 160–169

```
162 Если (!PullService.IsValid())
164   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientEndpoint::AbortPullRequest - Status message service is invalid")
165   Завершает вызов без значения
168 Вызывает PullService->AbortPullRequest(InPullRequestId)
```

<a id="sym-906586"></a>

## FStormSyncTransportClientEndpoint::StartSendingBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 171 · function

```
void FStormSyncTransportClientEndpoint::StartSendingBuffer(const FStormSyncTransportSyncResponse & InMessage,TSharedPtr<FStormSyncTransportClientSocket> & OutActiveConnection,const FOnStormSyncSendBufferCallback & InDoneDelegate)
```

AST · строки 171–247

```
173 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::StartSendingBuffer - Message: %ls", *InMessage.ToString())
175 Если (InMessage.Modifiers.IsEmpty())
179   Вызывает InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncSendingBufferPayload>(LOCTEXT("Error_Modifiers_Empty", "Remote sent back empty list of modifiers, meaning pak are synced. Do nothing.")))
180   Завершает вызов без значения
183 Объявляет — const TSharedPtr<FStormSyncTransportClientSocket> ActiveConnection = GetActiveConnection(InMessage.HostAddress, InMessage.HostAdapterAddresses);
184 Если (!ActiveConnection)
188   Объявляет — const FText ErrorText = FText::Format(LOCTEXT("Error_Active_Connection", "Error trying to determine an active connection for {0}"), FText::FromString(InMessage.ToString()));
189   Вызывает InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncSendingBufferPayload>(ErrorText))
190   Завершает вызов без значения
194 Записывает в OutActiveConnection значение ActiveConnection
196 Объявляет — FString ServerAddress = ActiveConnection->GetRemoteEndpoint().ToString();
198 Если (ActiveConnection->IsSending())
201   Вызывает InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncSendingBufferPayload>(LOCTEXT("Error_Already_Sending", "We are currently sending data to %s. Please wait for it to complete before trying to send new data again.")))
202   Завершает вызов без значения
206 Объявляет — TArray<FName> PackageNames = GetPackageNamesFromModifierInfos(InMessage.Modifiers);
210 Записывает в PackageNames значение PackageNames.FilterByPredicate([](const FName& PackageName) { return FPackageName::DoesPackageExist(PackageName.ToString()); })
216 Объявляет — FString RemoteHostName = InMessage.HostName;
217 Вызывает AsyncTask(ENamedThreads::GameThread, [ServerAddress, HostName = MoveTemp(RemoteHostName), NumPackageNames = PackageNames.Num()]() { FStormSyncCoreDelegates::OnPreStartSendingBuffer.Broadcast(ServerAddress, HostName, NumPackageNames); })
222 Объявляет — TWeakPtr<FStormSyncTransportClientEndpoint, ESPMode::ThreadSafe> LocalWeakThis(SharedThis(this));
223 Вызывает Async(EAsyncExecution::Thread, [LocalWeakThis, ServerAddress, PackageNames, InDoneDelegate]() { FText ErrorText; FStormSyncBuffer PakBuffer; FMemoryWriter64 PakArchiveWriter(PakBuffer); if (!FStormSyncCoreUtils::CreatePakBuffer(PackageNames, PakArchiveWriter, ErrorText)) { UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::StartSendingBuffer - CreatePakBuffer Error: %ls", *ErrorText.ToString()); InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncSendingBufferPayload>(ErrorText)); return; } const TSharedPtr<FStormSyncTransportClientEndpoint, ESPMode::ThreadSafe> StrongThis = LocalWeakThis.Pin(); if (!StrongThis.IsValid()) { InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncSendingBufferPayload>(LOCTEXT("StartSendingBuffer_Error_WeakThis", "Internal error trying to get a hold on local weak this."))); return; } UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::StartSendingBuffer - Try sending on %ls", *ServerAddress); StrongThis->SendTcpBuffer(ServerAddress, PakBuffer); InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncSendingBufferPayload>()); })
```

<a id="sym-906587"></a>

## FStormSyncTransportClientEndpoint::StartSendingBuffer::__anon21b281bb0102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 211 · function

```
FStormSyncTransportClientEndpoint::StartSendingBuffer::__anon21b281bb0102(const FName& PackageName)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — []
212 Возвращает FPackageName::DoesPackageExist(PackageName.ToString())
```

<a id="sym-906588"></a>

## FStormSyncTransportClientEndpoint::StartSendingBuffer::__anon21b281bb0202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 218 · function

```
FStormSyncTransportClientEndpoint::StartSendingBuffer::__anon21b281bb0202()
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [ServerAddress, HostName = MoveTemp(RemoteHostName), NumPackageNames = PackageNames.Num()]
219 Вызывает FStormSyncCoreDelegates::OnPreStartSendingBuffer.Broadcast(ServerAddress, HostName, NumPackageNames)
```

<a id="sym-906589"></a>

## FStormSyncTransportClientEndpoint::StartSendingBuffer::__anon21b281bb0302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 224 · function

```
FStormSyncTransportClientEndpoint::StartSendingBuffer::__anon21b281bb0302()
```

Лямбда AST · строки 224–246

```
223 Захват лямбды — [LocalWeakThis, ServerAddress, PackageNames, InDoneDelegate]
225 Объявляет — FText ErrorText;
226 Объявляет — FStormSyncBuffer PakBuffer;
227 Объявляет — FMemoryWriter64 PakArchiveWriter(PakBuffer);
228 Если (!FStormSyncCoreUtils::CreatePakBuffer(PackageNames, PakArchiveWriter, ErrorText))
230   Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::StartSendingBuffer - CreatePakBuffer Error: %ls", *ErrorText.ToString())
231   Вызывает InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncSendingBufferPayload>(ErrorText))
232   Завершает вызов без значения
235 Объявляет — const TSharedPtr<FStormSyncTransportClientEndpoint, ESPMode::ThreadSafe> StrongThis = LocalWeakThis.Pin();
236 Если (!StrongThis.IsValid())
238   Вызывает InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncSendingBufferPayload>(LOCTEXT("StartSendingBuffer_Error_WeakThis", "Internal error trying to get a hold on local weak this.")))
239   Завершает вызов без значения
242 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::StartSendingBuffer - Try sending on %ls", *ServerAddress)
243 Вызывает StrongThis->SendTcpBuffer(ServerAddress, PakBuffer)
245 Вызывает InDoneDelegate.ExecuteIfBound(MakeShared<FStormSyncSendingBufferPayload>())
```

<a id="sym-906590"></a>

## FStormSyncTransportClientEndpoint::GetOrCreateClientSocket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 249 · function

```
TSharedPtr<FStormSyncTransportClientSocket> FStormSyncTransportClientEndpoint::GetOrCreateClientSocket(const FString & InAddress)
```

AST · строки 249–284

```
251 Объявляет — FIPv4Endpoint Endpoint(FIPv4Address::Any, 0);
252 Если (!FIPv4Endpoint::Parse(InAddress, Endpoint))
254   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientSocket::GetOrCreateClientSocket - Failed to parse endpoint '%ls'.", *InAddress)
255   Возвращает nullptr
258 Объявляет — FScopeLock ScopeLock(&ConnectionsCriticalSection);
261 Если (Connections.Contains(Endpoint))
263   Возвращает Connections.FindChecked(Endpoint)
266 Объявляет — const TSharedPtr<FStormSyncTransportClientSocket> Connection = MakeShared<FStormSyncTransportClientSocket>(Endpoint);
267 Вызывает check(Connection)
269 Вызывает Connection->OnConnectionClosed().BindThreadSafeSP(this, &FStormSyncTransportClientEndpoint::OnConnectionClosedForSocket)
270 Вызывает Connection->OnConnectionStateChanged().BindThreadSafeSP(this, &FStormSyncTransportClientEndpoint::OnConnectionStateChanged, Connection)
271 Вызывает Connection->OnReceivedSizeDelegate().BindThreadSafeSP(this, &FStormSyncTransportClientEndpoint::OnConnectionReceivedBytes, InAddress)
272 Вызывает Connection->OnTransferComplete().BindThreadSafeSP(this, &FStormSyncTransportClientEndpoint::OnTransferComplete, InAddress)
274 Вызывает Connection->StartTransport()
276 Если (!Connection->Connect())
278   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientSocket::GetOrCreateClientSocket - Connect failed on socket for %ls", *Endpoint.ToString())
279   Возвращает nullptr
282 Вызывает Connections.Add(Endpoint, Connection)
283 Возвращает Connection
```

<a id="sym-906591"></a>

## FStormSyncTransportClientEndpoint::GetActiveConnection

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 286 · function

```
TSharedPtr<FStormSyncTransportClientSocket> FStormSyncTransportClientEndpoint::GetActiveConnection(const FString & InHostAddress,const TArray<FString> & InHostAdapterAddresses)
```

AST · строки 286–315

```
288 Объявляет — TArray<FString> ServerAddresses;
291 Если (InHostAddress.StartsWith(FIPv4Address::Any.ToString()))
295   Вызывает ServerAddresses.Append(InHostAdapterAddresses)
297 Иначе
300   Вызывает ServerAddresses.Add(InHostAddress)
304 Перебор — for (FString ServerAddress : ServerAddresses)
306   Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::GetActiveConnection - Try connection on %ls", *ServerAddress)
307   Если (TSharedPtr<FStormSyncTransportClientSocket> Connection = GetOrCreateClientSocket(ServerAddress))
309     Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::GetActiveConnection - Succesfful connection on %ls", *ServerAddress)
310     Возвращает Connection
314 Возвращает nullptr
```

<a id="sym-906592"></a>

## FStormSyncTransportClientEndpoint::HandlePongMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 317 · function

```
void FStormSyncTransportClientEndpoint::HandlePongMessage(const FStormSyncTransportPongMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

AST · строки 317–320

```
319 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::HandlePongMessage - Received pong Message %ls from %ls", *InMessage.ToString(), *InMessageContext->GetSender().ToString())
```

<a id="sym-906593"></a>

## FStormSyncTransportClientEndpoint::GetPackageNamesFromModifierInfos

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 322 · function

```
TArray<FName> FStormSyncTransportClientEndpoint::GetPackageNamesFromModifierInfos(const TArray<FStormSyncFileModifierInfo> & InModifierInfos)
```

AST · строки 322–333

```
324 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::GetPackageNamesFromModifierInfos - ModifierInfos: %d", InModifierInfos.Num())
326 Объявляет — TArray<FName> PackageNames;
327 Вызывает Algo::Transform(InModifierInfos, PackageNames, [](const FStormSyncFileModifierInfo& ModifierInfo) { return ModifierInfo.FileDependency.PackageName; })
332 Возвращает PackageNames
```

<a id="sym-906594"></a>

## FStormSyncTransportClientEndpoint::GetPackageNamesFromModifierInfos::__anon21b281bb0402

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 328 · function

```
FStormSyncTransportClientEndpoint::GetPackageNamesFromModifierInfos::__anon21b281bb0402(const FStormSyncFileModifierInfo& ModifierInfo)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — []
329 Возвращает ModifierInfo.FileDependency.PackageName
```

<a id="sym-906595"></a>

## FStormSyncTransportClientEndpoint::SendTcpBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 335 · function

```
void FStormSyncTransportClientEndpoint::SendTcpBuffer(const FString & InAddress,const FStormSyncBuffer & InBuffer)
```

AST · строки 335–377

```
337 Объявляет — const TSharedPtr<FStormSyncTransportClientSocket> Connection = GetOrCreateClientSocket(InAddress);
338 Если (!Connection)
340   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientEndpoint::SendTcpBuffer - Failed to GetOrCreateClientSocket client socket to '%ls'. TCP Client sending buffer will be disabled!", *InAddress)
341   Завершает вызов без значения
344 Объявляет — const FIPv4Endpoint Endpoint = Connection->GetRemoteEndpoint();
345 Объявляет — const FStormSyncTransportClientSocket::EConnectionState State = Connection->GetConnectionState();
347 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::SendTcpBuffer for %ls (State: %ls, Sending: %ls)", *Endpoint.ToString(), *Connection->GetReadableConnectionState(State), Connection->IsSending() ? TEXT("true") : TEXT("false") )
356 Если (!Connection->IsSending())
359   Объявляет — const int32 BufferSize = InBuffer.Num();
360   Объявляет — FString LocalAddress = InAddress;
361   Вызывает AsyncTask(ENamedThreads::GameThread, [Address = MoveTemp(LocalAddress), BufferSize]() { FStormSyncCoreDelegates::OnStartSendingBuffer.Broadcast(Address, BufferSize); })
367   Вызывает Connection->SendBuffer(InBuffer)
369 Иначе
371   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientEndpoint::SendTcpBuffer - We are currently sending data to %ls. Please wait for it to complete before trying to send new data again.", *Endpoint.ToString() )
```

<a id="sym-906596"></a>

## FStormSyncTransportClientEndpoint::SendTcpBuffer::__anon21b281bb0502

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 362 · function

```
FStormSyncTransportClientEndpoint::SendTcpBuffer::__anon21b281bb0502()
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — [Address = MoveTemp(LocalAddress), BufferSize]
363 Вызывает FStormSyncCoreDelegates::OnStartSendingBuffer.Broadcast(Address, BufferSize)
```

<a id="sym-906597"></a>

## FStormSyncTransportClientEndpoint::OnConnectionClosedForSocket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 379 · function

```
void FStormSyncTransportClientEndpoint::OnConnectionClosedForSocket(const FIPv4Endpoint & InEndpoint)
```

AST · строки 379–382

```
381 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::OnConnectionClosedForSocket - TCP socket closed for %ls", *InEndpoint.ToString())
```

<a id="sym-906598"></a>

## FStormSyncTransportClientEndpoint::OnConnectionStateChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 384 · function

```
void FStormSyncTransportClientEndpoint::OnConnectionStateChanged(const TSharedPtr<FStormSyncTransportClientSocket> InConnection)
```

AST · строки 384–400

```
386 Объявляет — const FIPv4Endpoint Endpoint = InConnection->GetRemoteEndpoint();
387 Объявляет — const FStormSyncTransportClientSocket::EConnectionState State = InConnection->GetConnectionState();
389 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::OnConnectionStateChanged for %ls (State: %ls)", *Endpoint.ToString(), *InConnection->GetReadableConnectionState(State))
391 Объявляет — const bool bHasConnectionRetryDelay = GetDefault<UStormSyncTransportSettings>()->HasConnectionRetryDelay();
394 Если (!bHasConnectionRetryDelay && State == FStormSyncTransportClientSocket::State_Closed)
396   Объявляет — FScopeLock ScopeLock(&ConnectionsCriticalSection);
397   Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::OnConnectionStateChanged - Closed, dispose of %ls connection", *InConnection->GetRemoteEndpoint().ToString())
398   Вызывает Connections.Remove(InConnection->GetRemoteEndpoint())
```

<a id="sym-906599"></a>

## FStormSyncTransportClientEndpoint::OnConnectionReceivedBytes

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 402 · function

```
void FStormSyncTransportClientEndpoint::OnConnectionReceivedBytes(const int32 InReceivedSize,const FString InConnectionAddress)
```

Передаёт управление FStormSyncCoreDelegates::OnReceivingBytes.Broadcast с аргументами InConnectionAddress, InReceivedSize. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает FStormSyncCoreDelegates::OnReceivingBytes.Broadcast(InConnectionAddress, InReceivedSize)
```

<a id="sym-906600"></a>

## FStormSyncTransportClientEndpoint::OnTransferComplete

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.cpp, строка 407 · function

```
void FStormSyncTransportClientEndpoint::OnTransferComplete(const FString InConnectionAddress)
```

AST · строки 407–411

```
409 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientEndpoint::OnTransferComplete - TCP socket done transfering for %ls", *InConnectionAddress)
410 Вызывает FStormSyncCoreDelegates::OnTransferComplete.Broadcast(InConnectionAddress)
```

<a id="sym-906601"></a>

## FStormSyncSendingBufferPayload::FStormSyncSendingBufferPayload

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 25 · prototype

```
FStormSyncSendingBufferPayload::FStormSyncSendingBufferPayload()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906602"></a>

## FStormSyncSendingBufferPayload::~FStormSyncSendingBufferPayload

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 26 · function

```
FStormSyncSendingBufferPayload::~FStormSyncSendingBufferPayload()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-906603"></a>

## FStormSyncSendingBufferPayload::FStormSyncSendingBufferPayload

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 29 · function

```
FStormSyncSendingBufferPayload::FStormSyncSendingBufferPayload(const FText & ErrorText)
```

AST · строки 29–33

```
30 Инициализирует — : bSuccess(false) , ErrorText(ErrorText)
32 Пустое тело функции.
```

<a id="sym-906604"></a>

## FStormSyncTransportClientEndpoint::FStormSyncTransportClientEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 44 · prototype

```
FStormSyncTransportClientEndpoint::FStormSyncTransportClientEndpoint()
```

[Разбор связанной реализации](symbols-0907.md#sym-906574)

<a id="sym-906605"></a>

## FStormSyncTransportClientEndpoint::InitializeMessaging

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 48 · prototype

```
void FStormSyncTransportClientEndpoint::InitializeMessaging(const FString & InEndpointFriendlyName=TEXT ("Client"))
```

[Разбор связанной реализации](symbols-0907.md#sym-906576)

Комментарий исходника

```
Initializes the message endpoint.
```

<a id="sym-906606"></a>

## FStormSyncTransportClientEndpoint::ShutdownMessaging

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 51 · prototype

```
void FStormSyncTransportClientEndpoint::ShutdownMessaging()
```

[Разбор связанной реализации](symbols-0907.md#sym-906577)

Комментарий исходника

```
Initializes the message endpoint.
```

<a id="sym-906607"></a>

## FStormSyncTransportClientEndpoint::IsRunning

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 55 · prototype

```
bool FStormSyncTransportClientEndpoint::IsRunning() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906578)

Комментарий исходника

```
Returns whether message endpoint is currently active
```

<a id="sym-906608"></a>

## FStormSyncTransportClientEndpoint::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 58 · prototype

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FStormSyncTransportClientEndpoint::GetMessageEndpoint() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906579)

Комментарий исходника

```
Returns underlying message endpoint
```

<a id="sym-906609"></a>

## FStormSyncTransportClientEndpoint::RequestStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 62 · prototype

```
void FStormSyncTransportClientEndpoint::RequestStatus(const FMessageAddress & InRemoteAddress,const TArray<FName> & InPackageNames,const FOnStormSyncRequestStatusComplete & InDoneDelegate) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906580)

Комментарий исходника

```
~ Begin IStormSyncTransportClientLocalEndpoint
```

<a id="sym-906610"></a>

## FStormSyncTransportClientEndpoint::RequestPushPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 63 · prototype

```
void FStormSyncTransportClientEndpoint::RequestPushPackages(const FMessageAddress & InRemoteAddress,const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FOnStormSyncPushComplete & InDoneDelegate) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906581)

<a id="sym-906611"></a>

## FStormSyncTransportClientEndpoint::RequestPullPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 64 · prototype

```
void FStormSyncTransportClientEndpoint::RequestPullPackages(const FMessageAddress & InRemoteAddress,const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FOnStormSyncPullComplete & InDoneDelegate) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906582)

<a id="sym-906612"></a>

## FStormSyncTransportClientEndpoint::AbortStatusRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 65 · prototype

```
void FStormSyncTransportClientEndpoint::AbortStatusRequest(const FGuid & InStatusRequestId) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906583)

<a id="sym-906613"></a>

## FStormSyncTransportClientEndpoint::AbortPushRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 66 · prototype

```
void FStormSyncTransportClientEndpoint::AbortPushRequest(const FGuid & InPushRequestId) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906584)

<a id="sym-906614"></a>

## FStormSyncTransportClientEndpoint::AbortPullRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 67 · prototype

```
void FStormSyncTransportClientEndpoint::AbortPullRequest(const FGuid & InPullRequestId) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906585)

<a id="sym-906615"></a>

## FStormSyncTransportClientEndpoint::StartSendingBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 87 · prototype

```
void FStormSyncTransportClientEndpoint::StartSendingBuffer(const FStormSyncTransportSyncResponse & InMessage,TSharedPtr<FStormSyncTransportClientSocket> & OutActiveConnection,const FOnStormSyncSendBufferCallback & InDoneDelegate=FOnStormSyncSendBufferCallback ())
```

[Разбор связанной реализации](symbols-0907.md#sym-906586)

Комментарий исходника

```
Async operation to initialize a new tcp connection based on the provided sync response (either a push or pull case)

Will attempt to:

- Find the best suited remote tcp address to connect to based on provided message HostAddress and Adapters
- Creates a new buffer based on the provided message sync modifiers
- Starts sending buffer via tcp to the remote storm sync tcp server address

The InDoneDelegate callback can be used to gather any errors that can arise during the process. It will be invoked with a payload (FStormSyncSendingBufferPayload) describing the error in case of errors,
or simply with an empty payload marked as "success" in case of no errors.

@param InMessage The sync response message to initialize the tcp connection and create the pak buffer from (should include info such remote network host / adapters, a list of sync modifiers, etc.)
@param OutActiveConnection Will be filled with a shared ptr to the underlying active socket connection (FStormSyncTransportClientSocket)
@param InDoneDelegate An optional callback that can be used to be notified about completion (with error or success payload)
```

<a id="sym-906616"></a>

## FStormSyncTransportClientEndpoint::FAsyncBufferPayload::FAsyncBufferPayload

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 97 · prototype

```
FStormSyncTransportClientEndpoint::FAsyncBufferPayload::FAsyncBufferPayload()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906617"></a>

## FStormSyncTransportClientEndpoint::GetOrCreateClientSocket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 123 · prototype

```
TSharedPtr<FStormSyncTransportClientSocket> FStormSyncTransportClientEndpoint::GetOrCreateClientSocket(const FString & InAddress)
```

[Разбор связанной реализации](symbols-0907.md#sym-906590)

Комментарий исходника

```
Helper to return a currently active connection or create a new one
```

<a id="sym-906618"></a>

## FStormSyncTransportClientEndpoint::GetActiveConnection

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 126 · prototype

```
TSharedPtr<FStormSyncTransportClientSocket> FStormSyncTransportClientEndpoint::GetActiveConnection(const FString & InHostAddress,const TArray<FString> & InHostAdapterAddresses)
```

[Разбор связанной реализации](symbols-0907.md#sym-906591)

Комментарий исходника

```
Goes over connected clients and returns the first successful connection based on host address and possible adapters config from remote
```

<a id="sym-906619"></a>

## FStormSyncTransportClientEndpoint::GetPackageNamesFromModifierInfos

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 129 · prototype

```
TArray<FName> FStormSyncTransportClientEndpoint::GetPackageNamesFromModifierInfos(const TArray<FStormSyncFileModifierInfo> & InModifierInfos)
```

[Разбор связанной реализации](symbols-0907.md#sym-906593)

Комментарий исходника

```
Transforms a list of modifier infos into their Package Name equivalent
```

<a id="sym-906620"></a>

## FStormSyncTransportClientEndpoint::HandlePongMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 132 · prototype

```
void FStormSyncTransportClientEndpoint::HandlePongMessage(const FStormSyncTransportPongMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906592)

Комментарий исходника

```
Callback handler to receive FStormSyncTransportPongMessage messages
```

<a id="sym-906621"></a>

## FStormSyncTransportClientEndpoint::SendTcpBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 135 · prototype

```
void FStormSyncTransportClientEndpoint::SendTcpBuffer(const FString & InAddress,const FStormSyncBuffer & InBuffer)
```

[Разбор связанной реализации](symbols-0907.md#sym-906595)

Комментарий исходника

```
Forwards sending of raw buffer over a tcp connection
```

<a id="sym-906622"></a>

## FStormSyncTransportClientEndpoint::OnConnectionClosedForSocket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 138 · prototype

```
void FStormSyncTransportClientEndpoint::OnConnectionClosedForSocket(const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0907.md#sym-906597)

Комментарий исходника

```
Handler for when a tcp socket is closing
```

<a id="sym-906623"></a>

## FStormSyncTransportClientEndpoint::OnConnectionStateChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 141 · prototype

```
void FStormSyncTransportClientEndpoint::OnConnectionStateChanged(TSharedPtr<FStormSyncTransportClientSocket> InConnection)
```

[Разбор связанной реализации](symbols-0907.md#sym-906598)

Комментарий исходника

```
Handler for when a connection state changes
```

<a id="sym-906624"></a>

## FStormSyncTransportClientEndpoint::OnConnectionReceivedBytes

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 144 · prototype

```
void FStormSyncTransportClientEndpoint::OnConnectionReceivedBytes(const int32 InReceivedSize,const FString InConnectionAddress)
```

[Разбор связанной реализации](symbols-0907.md#sym-906599)

Комментарий исходника

```
Handler for a connection receiving bytes
```

<a id="sym-906625"></a>

## FStormSyncTransportClientEndpoint::OnTransferComplete

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientEndpoint.h, строка 147 · prototype

```
void FStormSyncTransportClientEndpoint::OnTransferComplete(const FString InConnectionAddress)
```

[Разбор связанной реализации](symbols-0907.md#sym-906600)

Комментарий исходника

```
Handler for a connection done with tcp transfer
```

<a id="sym-906626"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogStormSyncClient)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-906627"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStormSyncClient,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-906628"></a>

## FStormSyncTransportClientModule::StartupModule

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 18 · function

```
void FStormSyncTransportClientModule::StartupModule()
```

AST · строки 18–34

```
21 Если (!IsRunningCommandlet())
23   Вызывает StartClientEndpoint(DefaultClientEndpointName)
26 Вызывает RegisterConsoleCommands()
29 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FStormSyncTransportClientModule::OnPostEngineInit)
31 Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryReceivedWakeup.AddRaw(this, &FStormSyncTransportClientModule::OnWakeup)
33 Вызывает IStormSyncTransportCoreModule::Get().OnGetClientEndpointMessageAddress().BindRaw(this, &FStormSyncTransportClientModule::GetClientEndpointMessageAddressId)
```

<a id="sym-906629"></a>

## FStormSyncTransportClientModule::ShutdownModule

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 36 · function

```
void FStormSyncTransportClientModule::ShutdownModule()
```

AST · строки 36–52

```
38 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
39 Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryReceivedWakeup.RemoveAll(this)
41 Если (IStormSyncTransportCoreModule::IsAvailable())
43   Вызывает IStormSyncTransportCoreModule::Get().OnGetClientEndpointMessageAddress().Unbind()
46 Если (ClientEndpoint.IsValid())
48   Вызывает ClientEndpoint.Reset()
51 Вызывает UnregisterConsoleCommands()
```

<a id="sym-906630"></a>

## FStormSyncTransportClientModule::StartClientEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 54 · function

```
void FStormSyncTransportClientModule::StartClientEndpoint(const FString & InEndpointFriendlyName)
```

AST · строки 54–70

```
56 Если (!ClientEndpoint.IsValid())
58   Записывает в ClientEndpoint значение CreateClientLocalEndpoint(InEndpointFriendlyName)
59   Если (!ClientEndpoint.IsValid())
61     Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientModule::StartClientEndpoint - Failed to create Client Local Endpoint")
62     Завершает вызов без значения
66 Если (bEngineInitComplete)
68   Вызывает PublishStatusPingMessage()
```

<a id="sym-906631"></a>

## FStormSyncTransportClientModule::CreateClientLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 72 · function

```
TSharedPtr<IStormSyncTransportClientLocalEndpoint> FStormSyncTransportClientModule::CreateClientLocalEndpoint(const FString & InEndpointFriendlyName) const
```

AST · строки 72–78

```
74 Объявляет — TSharedPtr<FStormSyncTransportClientEndpoint, ESPMode::ThreadSafe> Endpoint = MakeShared<FStormSyncTransportClientEndpoint>();
75 Вызывает check(Endpoint.IsValid())
76 Вызывает Endpoint->InitializeMessaging(InEndpointFriendlyName)
77 Возвращает Endpoint
```

<a id="sym-906632"></a>

## FStormSyncTransportClientModule::GetClientEndpointMessageAddressId

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 80 · function

```
FString FStormSyncTransportClientModule::GetClientEndpointMessageAddressId() const
```

AST · строки 80–83

```
82 Возвращает ClientEndpoint.IsValid() && ClientEndpoint->IsRunning() ? ClientEndpoint->GetMessageEndpoint()->GetAddress().ToString() : TEXT("")
```

<a id="sym-906633"></a>

## FStormSyncTransportClientModule::GetClientMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 85 · function

```
FMessageEndpointSharedPtr FStormSyncTransportClientModule::GetClientMessageEndpoint() const
```

AST · строки 85–100

```
87 Если (!ClientEndpoint.IsValid())
89   Вызывает UE_LOGF(LogStormSyncClient, Warning, "FStormSyncTransportClientModule::GetClientMessageEndpoint - Client endpoint not valid")
90   Возвращает nullptr
93 Если (!ClientEndpoint->IsRunning())
95   Вызывает UE_LOGF(LogStormSyncClient, Warning, "FStormSyncTransportClientModule::GetClientMessageEndpoint - Client endpoint not running")
96   Возвращает nullptr
99 Возвращает ClientEndpoint->GetMessageEndpoint()
```

<a id="sym-906634"></a>

## FStormSyncTransportClientModule::SynchronizePackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 102 · function

```
void FStormSyncTransportClientModule::SynchronizePackages(const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames) const
```

AST · строки 102–140

```
104 Объявляет — const FMessageEndpointSharedPtr MessageEndpoint = GetClientMessageEndpoint();
106 Объявляет — TArray<FName> LocalPackageNames = InPackageNames;
107 Объявляет — FStormSyncPackageDescriptor LocalPackageDescriptor = InPackageDescriptor;
109 Вызывает FStormSyncCoreUtils::GetAvaFileDependenciesAsync(InPackageNames) .Then([MessageEndpoint, PackageNames = MoveTemp(LocalPackageNames), PackageDescriptor = MoveTemp(LocalPackageDescriptor)](const TFuture<TArray<FStormSyncFileDependency>> Result) { const TArray<FStormSyncFileDependency> FileDependencies = Result.Get(); if (FileDependencies.IsEmpty()) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientModule::SynchronizePackages - Async FileDependencies is empty, something went wrong"); return; } if (!MessageEndpoint.IsValid()) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientModule::SynchronizePackages - Unable to get client message endpoint"); return; } // Build sync request message that is going to be sent over the network for a specific recipient TUniquePtr<FStormSyncTransportSyncRequest> SyncRequestMessage(FMessageEndpoint::MakeMessage<FStormSyncTransportSyncRequest>(PackageNames, PackageDescriptor)); if (!SyncRequestMessage.IsValid()) { UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientModule::SynchronizePackages - Push request message is invalid"); return; } SyncRequestMessage->PackageDescriptor.Dependencies = FileDependencies; UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientModule::SynchronizePackages - FileDependencies: %d", FileDependencies.Num()); UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientModule::SynchronizePackages - Message: %ls", *SyncRequestMessage->ToString()); UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientModule::SynchronizePackages - Syncing package descriptor %ls", *SyncRequestMessage->PackageDescriptor.ToString()); MessageEndpoint->Publish(SyncRequestMessage.Release()); })
```

<a id="sym-906635"></a>

## FStormSyncTransportClientModule::SynchronizePackages::__anon1b7af6000102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 111 · function

```
FStormSyncTransportClientModule::SynchronizePackages::__anon1b7af6000102(const TFuture<TArray<FStormSyncFileDependency>> Result)
```

Лямбда AST · строки 111–139

```
110 Захват лямбды — [MessageEndpoint, PackageNames = MoveTemp(LocalPackageNames), PackageDescriptor = MoveTemp(LocalPackageDescriptor)]
112 Объявляет — const TArray<FStormSyncFileDependency> FileDependencies = Result.Get();
113 Если (FileDependencies.IsEmpty())
115   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientModule::SynchronizePackages - Async FileDependencies is empty, something went wrong")
116   Завершает вызов без значения
119 Если (!MessageEndpoint.IsValid())
121   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientModule::SynchronizePackages - Unable to get client message endpoint")
122   Завершает вызов без значения
126 Объявляет — TUniquePtr<FStormSyncTransportSyncRequest> SyncRequestMessage(FMessageEndpoint::MakeMessage<FStormSyncTransportSyncRequest>(PackageNames, PackageDescriptor));
127 Если (!SyncRequestMessage.IsValid())
129   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientModule::SynchronizePackages - Push request message is invalid")
130   Завершает вызов без значения
133 Записывает в SyncRequestMessage->PackageDescriptor.Dependencies значение FileDependencies
135 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientModule::SynchronizePackages - FileDependencies: %d", FileDependencies.Num())
136 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientModule::SynchronizePackages - Message: %ls", *SyncRequestMessage->ToString())
137 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientModule::SynchronizePackages - Syncing package descriptor %ls", *SyncRequestMessage->PackageDescriptor.ToString())
138 Вызывает MessageEndpoint->Publish(SyncRequestMessage.Release())
```

<a id="sym-906636"></a>

## FStormSyncTransportClientModule::PushPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 142 · function

```
void FStormSyncTransportClientModule::PushPackages(const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FMessageAddress & InMessageAddress,const FOnStormSyncPushComplete & InDoneDelegate) const
```

AST · строки 142–153

```
144 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientModule::PushPackages - PackageDescriptor: %ls, InPackageNames: %d, MessageAddressId: %ls", *InPackageDescriptor.ToString(), InPackageNames.Num(), *InMessageAddress.ToString())
146 Если (!ClientEndpoint.IsValid())
148   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientModule::PushPackages - Unable to get client endpoint")
149   Завершает вызов без значения
152 Вызывает ClientEndpoint->RequestPushPackages(InMessageAddress, InPackageDescriptor, InPackageNames, InDoneDelegate)
```

<a id="sym-906637"></a>

## FStormSyncTransportClientModule::PullPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 155 · function

```
void FStormSyncTransportClientModule::PullPackages(const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FMessageAddress & InMessageAddress,const FOnStormSyncPullComplete & InDoneDelegate) const
```

AST · строки 155–166

```
157 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientModule::PullPackages - PackageDescriptor: %ls, InPackageNames: %d, MessageAddressId: %ls", *InPackageDescriptor.ToString(), InPackageNames.Num(), *InMessageAddress.ToString())
159 Если (!ClientEndpoint.IsValid())
161   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientModule::PullPackages - Unable to get client endpoint")
162   Завершает вызов без значения
165 Вызывает ClientEndpoint->RequestPullPackages(InMessageAddress, InPackageDescriptor, InPackageNames, InDoneDelegate)
```

<a id="sym-906638"></a>

## FStormSyncTransportClientModule::RequestPackagesStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 168 · function

```
void FStormSyncTransportClientModule::RequestPackagesStatus(const FMessageAddress & InRemoteAddress,const TArray<FName> & InPackageNames,const FOnStormSyncRequestStatusComplete & InDoneDelegate) const
```

AST · строки 168–179

```
170 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientModule::RequestPackagesStatus - InRemoteAddress: %ls, InPackageNames: %d", *InRemoteAddress.ToString(), InPackageNames.Num())
172 Если (!ClientEndpoint.IsValid())
174   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientModule::RequestPackagesStatus - Unable to get client endpoint")
175   Завершает вызов без значения
178 Вызывает ClientEndpoint->RequestStatus(InRemoteAddress, InPackageNames, InDoneDelegate)
```

<a id="sym-906639"></a>

## FStormSyncTransportClientModule::RegisterConsoleCommands

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 181 · function

```
void FStormSyncTransportClientModule::RegisterConsoleCommands()
```

AST · строки 181–217

```
183 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSync.Client.Start"), TEXT("Starts Storm Sync Client. Usage: [EndpointName]"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FStormSyncTransportClientModule::ExecuteStartClient), ECVF_Default ))
190 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSync.Client.Ping"), TEXT("Sends a ping message on Storm Sync message bus"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FStormSyncTransportClientModule::ExecutePing), ECVF_Default ))
197 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSync.Client.SyncPak"), TEXT("Synchronize a pak file on Storm Sync message bus. Usage: <PackageName>... [-name=<AvaPackageName> -version=<AvaPackageVersion>] [-description=<AvaPackageVersion>] [-author=<AvaPackageAuthor>]"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FStormSyncTransportClientModule::ExecuteSyncPak), ECVF_Default ))
204 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSync.Client.Debug"), TEXT("Prints out client address enpoint id to the console"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FStormSyncTransportClientModule::ExecuteDebug), ECVF_Default ))
211 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSync.Client.Debug.Ping"), TEXT("Sends status ping"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FStormSyncTransportClientModule::ExecuteDebugPing), ECVF_Default ))
```

<a id="sym-906640"></a>

## FStormSyncTransportClientModule::UnregisterConsoleCommands

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 219 · function

```
void FStormSyncTransportClientModule::UnregisterConsoleCommands()
```

AST · строки 219–227

```
221 Перебор — for (IConsoleObject* Cmd : ConsoleCommands)
223   Вызывает IConsoleManager::Get().UnregisterConsoleObject(Cmd)
226 Вызывает ConsoleCommands.Empty()
```

<a id="sym-906641"></a>

## FStormSyncTransportClientModule::OnPostEngineInit

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 229 · function

```
void FStormSyncTransportClientModule::OnPostEngineInit()
```

AST · строки 229–237

```
231 Записывает в bEngineInitComplete значение true
233 Если (ClientEndpoint.IsValid())
235   Вызывает PublishStatusPingMessage()
```

<a id="sym-906642"></a>

## FStormSyncTransportClientModule::PublishStatusPingMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 239 · function

```
void FStormSyncTransportClientModule::PublishStatusPingMessage() const
```

AST · строки 239–252

```
241 Объявляет — const FMessageEndpointSharedPtr MessageEndpoint = GetClientMessageEndpoint();
242 Если (!MessageEndpoint.IsValid())
244   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientModule::PublishStatusPingMessage - Unable to send Connect Message cause Message Endpoint is invalid")
245   Завершает вызов без значения
249 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientModule::PublishStatusPingMessage - Publish Client Connect Message ...")
250 Объявляет — FStormSyncTransportStatusPing* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportStatusPing>();
251 Вызывает MessageEndpoint->Publish(Message)
```

<a id="sym-906643"></a>

## FStormSyncTransportClientModule::OnWakeup

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 254 · function

```
void FStormSyncTransportClientModule::OnWakeup()
```

AST · строки 254–263

```
256 Объявляет — const FMessageEndpointSharedPtr MessageEndpoint = GetClientMessageEndpoint();
257 Если (!MessageEndpoint.IsValid())
259   Вызывает UE_LOGF(LogStormSyncClient, Warning, "FStormSyncTransportClientModule::OnWakeup - Unable to get client message endpoint")
260   Завершает вызов без значения
262 Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FStormSyncTransportPingMessage>())
```

<a id="sym-906644"></a>

## FStormSyncTransportClientModule::ExecuteStartClient

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 265 · function

```
void FStormSyncTransportClientModule::ExecuteStartClient(const TArray<FString> & InArgs)
```

AST · строки 265–268

```
267 Вызывает StartClientEndpoint(InArgs.Num() ? InArgs[0] : DefaultClientEndpointName)
```

<a id="sym-906645"></a>

## FStormSyncTransportClientModule::ExecutePing

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 270 · function

```
void FStormSyncTransportClientModule::ExecutePing(const TArray<FString> & InArgs)
```

AST · строки 270–283

```
272 Объявляет — const FString Argv = FString::Join(InArgs, TEXT(""));
273 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientModule::ExecutePing - %ls", *Argv)
275 Объявляет — const FMessageEndpointSharedPtr MessageEndpoint = GetClientMessageEndpoint();
276 Если (!MessageEndpoint.IsValid())
278   Вызывает UE_LOGF(LogStormSyncClient, Warning, "FStormSyncTransportClientModule::ExecutePing - Unable to get client message endpoint")
279   Завершает вызов без значения
282 Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FStormSyncTransportPingMessage>())
```

<a id="sym-906646"></a>

## FStormSyncTransportClientModule::CreatePackageDescriptorFromCommandLine

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 285 · function

```
FStormSyncPackageDescriptor FStormSyncTransportClientModule::CreatePackageDescriptorFromCommandLine(const FString & InArgv)
```

AST · строки 285–299

```
287 Объявляет — FStormSyncPackageDescriptor PackageDescriptor;
288 Если (!FParse::Value(*InArgv, TEXT("-name="), PackageDescriptor.Name))
290   Записывает в PackageDescriptor.Name значение DefaultPakName
291   Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncEditorModule::CreatePackageDescriptorFromCommandLine - Missing -name parameter, using default \"%ls\"", *PackageDescriptor.Name)
294 Вызывает FParse::Value(*InArgv, TEXT("-version="), PackageDescriptor.Version)
295 Вызывает FParse::Value(*InArgv, TEXT("-description="), PackageDescriptor.Description)
296 Вызывает FParse::Value(*InArgv, TEXT("-author="), PackageDescriptor.Author)
298 Возвращает PackageDescriptor
```

<a id="sym-906647"></a>

## FStormSyncTransportClientModule::ExecuteSyncPak

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 301 · function

```
void FStormSyncTransportClientModule::ExecuteSyncPak(const TArray<FString> & InArgs)
```

AST · строки 301–321

```
303 Объявляет — const FString Argv = FString::Join(InArgs, TEXT(" "));
304 Вызывает UE_LOGF(LogStormSyncClient, Display, "FStormSyncTransportClientModule::ExecuteSyncPak - Argv: %ls", *Argv)
307 Объявляет — TArray<FName> PackageNames;
308 Вызывает FStormSyncCommandLineUtils::Parse(*Argv, PackageNames)
310 Если (PackageNames.IsEmpty())
312   Вызывает UE_LOGF(LogStormSyncClient, Error, "FStormSyncTransportClientModule::ExecuteSyncPak - Missing at least one package name to sync.")
313   Завершает вызов без значения
317 Объявляет — const FStormSyncPackageDescriptor PackageDescriptor = CreatePackageDescriptorFromCommandLine(Argv);
320 Вызывает SynchronizePackages(PackageDescriptor, PackageNames)
```

<a id="sym-906648"></a>

## FStormSyncTransportClientModule::ExecuteDebug

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 323 · function

```
void FStormSyncTransportClientModule::ExecuteDebug(const TArray<FString> & InArgs)
```

AST · строки 323–329

```
325 Объявляет — const FString AddressId = GetClientEndpointMessageAddressId();
326 Вызывает UE_LOGF(LogStormSyncClient, Display, "StormSync.Client.Debug - EndpointId: %ls", *AddressId)
327 Объявляет — const FString InstanceId = FApp::GetInstanceId().ToString();
328 Вызывает UE_LOGF(LogStormSyncClient, Display, "StormSync.Client.Debug - InstanceId: %ls", *InstanceId)
```

<a id="sym-906649"></a>

## FStormSyncTransportClientModule::ExecuteDebugPing

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.cpp, строка 331 · function

```
void FStormSyncTransportClientModule::ExecuteDebugPing(const TArray<FString> & InArgs)
```

AST · строки 331–343

```
333 Объявляет — const FMessageEndpointSharedPtr MessageEndpoint = GetClientMessageEndpoint();
334 Если (!MessageEndpoint.IsValid())
336   Вызывает UE_LOGF(LogStormSyncClient, Error, "StormSync.Client.Debug.Ping - Unable to send Connect Message cause Message Endpoint is invalid")
337   Завершает вызов без значения
340 Вызывает UE_LOGF(LogStormSyncClient, Display, "StormSync.Client.Debug.Ping - Publish Client Connect Message ...")
341 Объявляет — FStormSyncTransportStatusPing* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportStatusPing>();
342 Вызывает MessageEndpoint->Publish(Message)
```

<a id="sym-906650"></a>

## FStormSyncTransportClientModule::StartupModule

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 18 · prototype

```
void FStormSyncTransportClientModule::StartupModule()
```

[Разбор связанной реализации](symbols-0907.md#sym-906628)

<a id="sym-906651"></a>

## FStormSyncTransportClientModule::ShutdownModule

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 19 · prototype

```
void FStormSyncTransportClientModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0907.md#sym-906629)

<a id="sym-906652"></a>

## FStormSyncTransportClientModule::StartClientEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 22 · prototype

```
void FStormSyncTransportClientModule::StartClientEndpoint(const FString & InEndpointFriendlyName)
```

[Разбор связанной реализации](symbols-0907.md#sym-906630)

Комментарий исходника

```
~ Begin IStormSyncTransportClientModule
```

<a id="sym-906653"></a>

## FStormSyncTransportClientModule::CreateClientLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 23 · prototype

```
TSharedPtr<IStormSyncTransportClientLocalEndpoint> FStormSyncTransportClientModule::CreateClientLocalEndpoint(const FString & InEndpointFriendlyName) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906631)

<a id="sym-906654"></a>

## FStormSyncTransportClientModule::GetClientEndpointMessageAddressId

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 24 · prototype

```
FString FStormSyncTransportClientModule::GetClientEndpointMessageAddressId() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906632)

<a id="sym-906655"></a>

## FStormSyncTransportClientModule::GetClientMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 25 · prototype

```
FMessageEndpointSharedPtr FStormSyncTransportClientModule::GetClientMessageEndpoint() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906633)

<a id="sym-906656"></a>

## FStormSyncTransportClientModule::SynchronizePackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 26 · prototype

```
void FStormSyncTransportClientModule::SynchronizePackages(const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906634)

<a id="sym-906657"></a>

## FStormSyncTransportClientModule::PushPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 27 · prototype

```
void FStormSyncTransportClientModule::PushPackages(const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FMessageAddress & InMessageAddress,const FOnStormSyncPushComplete & InDoneDelegate) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906636)

<a id="sym-906658"></a>

## FStormSyncTransportClientModule::PullPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 28 · prototype

```
void FStormSyncTransportClientModule::PullPackages(const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FMessageAddress & InMessageAddress,const FOnStormSyncPullComplete & InDoneDelegate) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906637)

<a id="sym-906659"></a>

## FStormSyncTransportClientModule::RequestPackagesStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 29 · prototype

```
void FStormSyncTransportClientModule::RequestPackagesStatus(const FMessageAddress & InRemoteAddress,const TArray<FName> & InPackageNames,const FOnStormSyncRequestStatusComplete & InDoneDelegate) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906638)

<a id="sym-906660"></a>

## FStormSyncTransportClientModule::RegisterConsoleCommands

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 34 · prototype

```
void FStormSyncTransportClientModule::RegisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0907.md#sym-906639)

Комментарий исходника

```
Called from StartupModule and sets up console commands for the plugin via IConsoleManager
```

<a id="sym-906661"></a>

## FStormSyncTransportClientModule::UnregisterConsoleCommands

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 37 · prototype

```
void FStormSyncTransportClientModule::UnregisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0907.md#sym-906640)

Комментарий исходника

```
Called from ShutdownModule and clears out previously registered console commands
```

<a id="sym-906662"></a>

## FStormSyncTransportClientModule::OnPostEngineInit

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 40 · prototype

```
void FStormSyncTransportClientModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0907.md#sym-906641)

Комментарий исходника

```
Event handler to kick in operations once engine is fully initialized (to publish a client connect message)
```

<a id="sym-906663"></a>

## FStormSyncTransportClientModule::PublishStatusPingMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 43 · prototype

```
void FStormSyncTransportClientModule::PublishStatusPingMessage() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906642)

Комментарий исходника

```
Publish the client endpoint's ping message.
```

<a id="sym-906664"></a>

## FStormSyncTransportClientModule::OnWakeup

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 46 · prototype

```
void FStormSyncTransportClientModule::OnWakeup()
```

[Разбор связанной реализации](symbols-0907.md#sym-906643)

Комментарий исходника

```
Handler for wake up event.
```

<a id="sym-906665"></a>

## FStormSyncTransportClientModule::ExecuteStartClient

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 49 · prototype

```
void FStormSyncTransportClientModule::ExecuteStartClient(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0907.md#sym-906644)

Комментарий исходника

```
Command handler for starting the client.
```

<a id="sym-906666"></a>

## FStormSyncTransportClientModule::ExecutePing

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 52 · prototype

```
void FStormSyncTransportClientModule::ExecutePing(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0907.md#sym-906645)

Комментарий исходника

```
Command handler for ping command
```

<a id="sym-906667"></a>

## FStormSyncTransportClientModule::ExecuteSyncPak

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 55 · prototype

```
void FStormSyncTransportClientModule::ExecuteSyncPak(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0907.md#sym-906647)

Комментарий исходника

```
Command handler for sync pak command
```

<a id="sym-906668"></a>

## FStormSyncTransportClientModule::ExecuteDebug

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 58 · prototype

```
void FStormSyncTransportClientModule::ExecuteDebug(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0907.md#sym-906648)

Комментарий исходника

```
Command handler for displaying debug info.
```

<a id="sym-906669"></a>

## FStormSyncTransportClientModule::ExecuteDebugPing

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 61 · prototype

```
void FStormSyncTransportClientModule::ExecuteDebugPing(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0907.md#sym-906649)

Комментарий исходника

```
Command handler for sending a status ping.
```

<a id="sym-906670"></a>

## FStormSyncTransportClientModule::CreatePackageDescriptorFromCommandLine

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/StormSyncTransportClientModule.h, строка 64 · prototype

```
FStormSyncPackageDescriptor FStormSyncTransportClientModule::CreatePackageDescriptorFromCommandLine(const FString & InArgv)
```

[Разбор связанной реализации](symbols-0907.md#sym-906646)

Комментарий исходника

```
Returns a new package descriptor pulling info from command line options
```

<a id="sym-906671"></a>

## FMockTcpServer::FMockTcpServer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 21 · function

```
FMockTcpServer::FMockTcpServer()
```

AST · строки 21–32

```
23 Записывает в SleepTime значение FTimespan::FromSeconds(1)
25 Объявляет — FIPv4Endpoint ServerEndpoint;
26 Вызывает FIPv4Endpoint::Parse(GetDefault<UStormSyncTransportSettings>()->GetServerEndpoint(), ServerEndpoint)
29 Объявляет — const uint16 ServerPort = GetDefault<UStormSyncTransportSettings>()->GetTcpServerPort();
30 Записывает в Endpoint значение MakeUnique<FIPv4Endpoint>(FIPv4Address::InternalLoopback, ServerPort + 1)
31 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FMockTcpServer"), 128 * 1024, TPri_Normal)
```

<a id="sym-906672"></a>

## FMockTcpServer::~FMockTcpServer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 34 · function

```
FMockTcpServer::~FMockTcpServer()
```

AST · строки 34–43

```
36 Если (Thread != nullptr)
38   Вызывает Thread->Kill(true)
39   Операция — delete Thread
42 Вызывает StopListening()
```

<a id="sym-906673"></a>

## FMockTcpServer::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 45 · prototype

```
FMockTcpServer::DECLARE_DELEGATE_OneParam(FOnReceivedBufferDelegate,const FStormSyncBufferPtr &)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReceivedBufferDelegate,const FStormSyncBufferPtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-906674"></a>

## FMockTcpServer::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 48 · prototype

```
FMockTcpServer::DECLARE_DELEGATE_OneParam(FOnReceivedConnection,const FIPv4Endpoint &)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReceivedConnection,const FIPv4Endpoint &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-906675"></a>

## FMockTcpServer::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 51 · prototype

```
FMockTcpServer::DECLARE_DELEGATE_OneParam(FOnReceivedSizeHeader,const uint32)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReceivedSizeHeader,const uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-906676"></a>

## FMockTcpServer::Init

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 54 · function

```
bool FMockTcpServer::Init()
```

AST · строки 54–68

```
56 Вызывает check(!SocketListener)
58 Записывает в SocketListener значение MakeUnique<FTcpListener>(*Endpoint, FTimespan::FromSeconds(1), false)
59 Если (SocketListener->IsActive())
61   Вызывает SocketListener->OnConnectionAccepted().BindRaw(this, &FMockTcpServer::OnConnectionAccepted)
62   Вызывает UE_LOGF(LogTemp, Display, "FMockTcpServer: Started listening on %ls:%d", *SocketListener->GetLocalEndpoint().Address.ToString(), SocketListener->GetLocalEndpoint().Port)
63   Возвращает true
66 Вызывает UE_LOGF(LogTemp, Error, "FMockTcpServer: Could not create Tcp Listener!")
67 Возвращает false
```

<a id="sym-906677"></a>

## FMockTcpServer::Stop

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 70 · function

```
void FMockTcpServer::Stop()
```

Выполняет присваивание bStopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в bStopping значение true
```

<a id="sym-906678"></a>

## FMockTcpServer::StopListening

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 75 · function

```
void FMockTcpServer::StopListening()
```

AST · строки 75–88

```
77 Если (SocketListener.IsValid())
79   Вызывает UE_LOGF(LogTemp, Display, "FMockTcpServer: No longer listening on %ls:%d", *SocketListener->GetLocalEndpoint().Address.ToString(), SocketListener->GetLocalEndpoint().Port)
80   Вызывает SocketListener.Reset()
83 Если (RemoteConnection.IsValid())
85   Вызывает RemoteConnection->Close()
86   Вызывает RemoteConnection.Reset()
```

<a id="sym-906679"></a>

## FMockTcpServer::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 90 · function

```
uint32 FMockTcpServer::Run()
```

AST · строки 90–150

```
92 Цикл с условием — while (!bStopping)
94   Если (RemoteConnection.IsValid())
96     Объявляет — uint32 PendingDataSize = 0;
97     Цикл с условием — while (RemoteConnection->HasPendingData(PendingDataSize))
99       Объявляет — TArray<uint8> Buffer;
100       Вызывает Buffer.AddUninitialized(PendingDataSize)
101       Объявляет — int32 BytesRead = 0;
102       Если (!RemoteConnection->Recv(Buffer.GetData(), PendingDataSize, BytesRead, ESocketReceiveFlags::None))
104         Вызывает UE_LOGF(LogTemp, Error, "FMockTcpServer: Error while receiving data via endpoint %ls", *RemoteEndpoint.ToString())
105         Переходит к следующей итерации — continue;
108       Объявляет — TArray<uint8>& MessageBuffer = ReceiveBuffer;
109       Цикл — for (int32 i = 0; i < BytesRead; ++i)
111         Вызывает MessageBuffer.Add(Buffer[i])
114         Если (!bHasReceivedSize && i == 3)
116           Объявляет — const uint32 Size = *reinterpret_cast<const uint32*>(MessageBuffer.GetData());
118           Вызывает UE_LOGF(LogTemp, Verbose, "FMockTcpServer: Received size: %d. Setting it for %ls", Size, *RemoteEndpoint.ToString())
119           Записывает в BufferExpectedSize значение Size
120           Записывает в bHasReceivedSize значение true
121           Вызывает MessageBuffer.Empty()
123           Вызывает OnReceivedSizeHeader.ExecuteIfBound(Size)
127       Если (bHasReceivedSize)
129         Объявляет — const int32 BufferSize = MessageBuffer.Num();
132         Вызывает SendMessage(CreateMessage(FStormSyncTransportTcpSizePacket(BufferSize)))
134         Если (BufferSize == BufferExpectedSize)
137           Вызывает SendMessage(CreateMessage(FStormSyncTransportTcpTransferCompletePacket()))
139           Вызывает UE_LOGF(LogTemp, Display, "\tFMockTcpServer: We received full buffer!!")
140           Вызывает OnReceivedBuffer.ExecuteIfBound(MakeShared<FStormSyncBuffer>(MessageBuffer))
146   Вызывает FPlatformProcess::Sleep(SleepTime.GetSeconds())
149 Возвращает 0
```

<a id="sym-906680"></a>

## FMockTcpServer::GetEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 152 · function

```
FString FMockTcpServer::GetEndpointAddress() const
```

Возвращает результат Endpoint->ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает Endpoint->ToString()
```

<a id="sym-906681"></a>

## FMockTcpServer::GetBufferExpectedSize

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 157 · function

```
uint32 FMockTcpServer::GetBufferExpectedSize() const
```

AST · строки 157–160

```
159 Возвращает BufferExpectedSize
```

<a id="sym-906682"></a>

## FMockTcpServer::CreateMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 195 · function

```
FString FMockTcpServer::CreateMessage(const InStructType & InStruct)
```

AST · строки 195–201

```
197 Объявляет — FString Message;
198 Объявляет — const bool bMessageOk = FJsonObjectConverter::UStructToJsonObjectString(InStruct, Message);
199 Вызывает check(bMessageOk)
200 Возвращает Message
```

<a id="sym-906683"></a>

## FMockTcpServer::SendMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 209 · function

```
bool FMockTcpServer::SendMessage(const FString & InMessage) const
```

AST · строки 209–213

```
211 Объявляет — int32 BytesSent = 0;
212 Возвращает RemoteConnection->Send(reinterpret_cast<uint8*>(TCHAR_TO_UTF8(*InMessage)), InMessage.Len() + 1, BytesSent)
```

<a id="sym-906684"></a>

## FMockTcpServer::OnConnectionAccepted

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 215 · function

```
bool FMockTcpServer::OnConnectionAccepted(FSocket * InSocket,const FIPv4Endpoint & InEndpoint)
```

AST · строки 215–242

```
217 Вызывает UE_LOGF(LogTemp, Display, "FMockTcpServer: Incoming connection -> %ls", *InEndpoint.ToString())
220 Если (RemoteConnection.IsValid())
222   Вызывает RemoteConnection->Close()
223   Вызывает RemoteConnection.Reset()
225 Записывает в bHasReceivedSize значение false
226 Записывает в BufferExpectedSize значение 0
227 Вызывает ReceiveBuffer.Empty()
230 Вызывает InSocket->SetNoDelay(true)
231 Записывает в RemoteConnection значение MakeShareable(InSocket)
232 Записывает в RemoteEndpoint значение InEndpoint
236 Объявляет — int32 BytesSent = 0;
237 Объявляет — const FString DummyMessage = TEXT("__state_dummy_packet__");
238 Вызывает RemoteConnection->Send(reinterpret_cast<uint8*>(TCHAR_TO_UTF8(*DummyMessage)), DummyMessage.Len() + 1, BytesSent)
240 Вызывает OnReceivedConnection.ExecuteIfBound(InEndpoint)
241 Возвращает true
```

<a id="sym-906685"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 254 · function

```
END_DEFINE_SPEC(FStormSyncTransportClientEndpointSpec)
```

Границы Ctags · строки 254–344

```
258 Вызывает Describe(TEXT("Message System"), [this]() { BeforeEach([this]() { ClientEndpoint = MakeShared<FStormSyncTransportClientEndpoint>(); ClientEndpoint->InitializeMessaging(EndpointFriendlyName); LocalMessageEndpoint = FMessageEndpoint::Builder(EndpointFriendlyName); MockTcpServer = MakeUnique<FMockTcpServer>(); }); It(TEXT("Should be running"), [this]() { TestTrue(TEXT("is running"), ClientEndpoint->IsRunning()); const TSharedPtr<FMessageEndpoint> MessageEndpoint = ClientEndpoint->GetMessageEndpoint(); TestTrue(TEXT("message endpoint is valid and connected"), MessageEndpoint->IsEnabled() && MessageEndpoint->IsConnected()); }); LatentIt(TEXT("Should send tcp buffer to local server when it receives a sync response message"), [this](const FDoneDelegate& Done) { // In this test, we simple try to send a "sync response" message with an arbitrary list of modifiers, and check in return // our mock server is getting the expected size as an header and getting buffer data. Test will move on when the buffer is fully received (or test will timeout) // where we do an additional test against the expected size mock server received and the overall size of the buffer. // // This is not really a unit test, but rather an integration test where we check the overall behavior of ClientEndpoint / ClientSocket interactions. MockTcpServer->OnReceivedConnection.BindLambda([this, Done](const FIPv4Endpoint& Endpoint) { AddInfo(FString::Printf(TEXT("Mock TCP Server Received Connection: %s"), *Endpoint.ToString())); }); MockTcpServer->OnReceivedSizeHeader.BindLambda([this, Done](const uint32 Size) { AddInfo(FString::Printf(TEXT("Mock TCP Server Received Size Header: %d"), Size)); }); MockTcpServer->OnReceivedBuffer.BindLambda([this, Done](const FStormSyncBufferPtr& Buffer) { AddInfo(FString::Printf(TEXT("Mock TCP Server Received Buffer of size %lld"), Buffer->Num())); TestEqual(TEXT("Received buffer has the expected size"), Buffer->Num(), MockTcpServer->GetBufferExpectedSize()); Done.Execute(); }); // Build sync request message that is going to be sent over the network for a specific recipient TUniquePtr<FStormSyncTransportPushResponse> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportPushResponse>(FGuid::NewGuid())); if (!Message.IsValid()) { AddInfo(FString::Printf(TEXT("FStormSyncStatusMessageService::RequestStatus - Sync response message is invalid"))); return; } // T_Fixture_Noise_Background is roughly 20Mb in size, so we expect a buffer with an approximate size of 100Mb // Right now using fixtures files from StormSyncTests plugin, this breaks encapsulation. const TArray<FName> PackageNames = { TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), }; Message->HostName = FStormSyncTransportNetworkUtils::GetServerName(); Message->HostAddress = MockTcpServer->GetEndpointAddress(); Message->HostAdapterAddresses = FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses(); TArray<FStormSyncFileModifierInfo> FileModifiers; Algo::Transform(PackageNames, FileModifiers, [](const FName PackageName) { return FStormSyncFileModifierInfo(EStormSyncModifierOperation::Addition, FStormSyncFileDependency(PackageName)); }); Message->Modifiers = FileModifiers; AddInfo(FString::Printf(TEXT("Send sync response message to %s"), *ClientEndpoint->GetMessageEndpoint()->GetAddress().ToString())); LocalMessageEndpoint->Send(Message.Release(), ClientEndpoint->GetMessageEndpoint()->GetAddress()); }); AfterEach([this]() { ClientEndpoint.Reset(); LocalMessageEndpoint->Disable(); LocalMessageEndpoint.Reset(); MockTcpServer.Reset(); }); })
```

<a id="sym-906686"></a>

## END_DEFINE_SPEC::__anond7c517560102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 259 · function

```
END_DEFINE_SPEC::__anond7c517560102()
```

Лямбда AST · строки 259–343

```
258 Захват лямбды — [this]
260 Вызывает BeforeEach([this]() { ClientEndpoint = MakeShared<FStormSyncTransportClientEndpoint>(); ClientEndpoint->InitializeMessaging(EndpointFriendlyName); LocalMessageEndpoint = FMessageEndpoint::Builder(EndpointFriendlyName); MockTcpServer = MakeUnique<FMockTcpServer>(); })
269 Вызывает It(TEXT("Should be running"), [this]() { TestTrue(TEXT("is running"), ClientEndpoint->IsRunning()); const TSharedPtr<FMessageEndpoint> MessageEndpoint = ClientEndpoint->GetMessageEndpoint(); TestTrue(TEXT("message endpoint is valid and connected"), MessageEndpoint->IsEnabled() && MessageEndpoint->IsConnected()); })
276 Вызывает LatentIt(TEXT("Should send tcp buffer to local server when it receives a sync response message"), [this](const FDoneDelegate& Done) { // In this test, we simple try to send a "sync response" message with an arbitrary list of modifiers, and check in return // our mock server is getting the expected size as an header and getting buffer data. Test will move on when the buffer is fully received (or test will timeout) // where we do an additional test against the expected size mock server received and the overall size of the buffer. // // This is not really a unit test, but rather an integration test where we check the overall behavior of ClientEndpoint / ClientSocket interactions. MockTcpServer->OnReceivedConnection.BindLambda([this, Done](const FIPv4Endpoint& Endpoint) { AddInfo(FString::Printf(TEXT("Mock TCP Server Received Connection: %s"), *Endpoint.ToString())); }); MockTcpServer->OnReceivedSizeHeader.BindLambda([this, Done](const uint32 Size) { AddInfo(FString::Printf(TEXT("Mock TCP Server Received Size Header: %d"), Size)); }); MockTcpServer->OnReceivedBuffer.BindLambda([this, Done](const FStormSyncBufferPtr& Buffer) { AddInfo(FString::Printf(TEXT("Mock TCP Server Received Buffer of size %lld"), Buffer->Num())); TestEqual(TEXT("Received buffer has the expected size"), Buffer->Num(), MockTcpServer->GetBufferExpectedSize()); Done.Execute(); }); // Build sync request message that is going to be sent over the network for a specific recipient TUniquePtr<FStormSyncTransportPushResponse> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportPushResponse>(FGuid::NewGuid())); if (!Message.IsValid()) { AddInfo(FString::Printf(TEXT("FStormSyncStatusMessageService::RequestStatus - Sync response message is invalid"))); return; } // T_Fixture_Noise_Background is roughly 20Mb in size, so we expect a buffer with an approximate size of 100Mb // Right now using fixtures files from StormSyncTests plugin, this breaks encapsulation. const TArray<FName> PackageNames = { TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), }; Message->HostName = FStormSyncTransportNetworkUtils::GetServerName(); Message->HostAddress = MockTcpServer->GetEndpointAddress(); Message->HostAdapterAddresses = FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses(); TArray<FStormSyncFileModifierInfo> FileModifiers; Algo::Transform(PackageNames, FileModifiers, [](const FName PackageName) { return FStormSyncFileModifierInfo(EStormSyncModifierOperation::Addition, FStormSyncFileDependency(PackageName)); }); Message->Modifiers = FileModifiers; AddInfo(FString::Printf(TEXT("Send sync response message to %s"), *ClientEndpoint->GetMessageEndpoint()->GetAddress().ToString())); LocalMessageEndpoint->Send(Message.Release(), ClientEndpoint->GetMessageEndpoint()->GetAddress()); })
336 Вызывает AfterEach([this]() { ClientEndpoint.Reset(); LocalMessageEndpoint->Disable(); LocalMessageEndpoint.Reset(); MockTcpServer.Reset(); })
```

<a id="sym-906687"></a>

## END_DEFINE_SPEC::__anond7c517560102::__anond7c517560202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 261 · function

```
END_DEFINE_SPEC::__anond7c517560102::__anond7c517560202()
```

Лямбда AST · строки 261–267

```
260 Захват лямбды — [this]
262 Записывает в ClientEndpoint значение MakeShared<FStormSyncTransportClientEndpoint>()
263 Вызывает ClientEndpoint->InitializeMessaging(EndpointFriendlyName)
264 Записывает в LocalMessageEndpoint значение FMessageEndpoint::Builder(EndpointFriendlyName)
266 Записывает в MockTcpServer значение MakeUnique<FMockTcpServer>()
```

<a id="sym-906688"></a>

## END_DEFINE_SPEC::__anond7c517560102::__anond7c517560302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 270 · function

```
END_DEFINE_SPEC::__anond7c517560102::__anond7c517560302()
```

Лямбда AST · строки 270–274

```
269 Захват лямбды — [this]
271 Вызывает TestTrue(TEXT("is running"), ClientEndpoint->IsRunning())
272 Объявляет — const TSharedPtr<FMessageEndpoint> MessageEndpoint = ClientEndpoint->GetMessageEndpoint();
273 Вызывает TestTrue(TEXT("message endpoint is valid and connected"), MessageEndpoint->IsEnabled() && MessageEndpoint->IsConnected())
```

<a id="sym-906689"></a>

## END_DEFINE_SPEC::__anond7c517560102::__anond7c517560402

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 277 · function

```
END_DEFINE_SPEC::__anond7c517560102::__anond7c517560402(const FDoneDelegate& Done)
```

Лямбда AST · строки 277–334

```
276 Захват лямбды — [this]
284 Вызывает MockTcpServer->OnReceivedConnection.BindLambda([this, Done](const FIPv4Endpoint& Endpoint) { AddInfo(FString::Printf(TEXT("Mock TCP Server Received Connection: %s"), *Endpoint.ToString())); })
289 Вызывает MockTcpServer->OnReceivedSizeHeader.BindLambda([this, Done](const uint32 Size) { AddInfo(FString::Printf(TEXT("Mock TCP Server Received Size Header: %d"), Size)); })
294 Вызывает MockTcpServer->OnReceivedBuffer.BindLambda([this, Done](const FStormSyncBufferPtr& Buffer) { AddInfo(FString::Printf(TEXT("Mock TCP Server Received Buffer of size %lld"), Buffer->Num())); TestEqual(TEXT("Received buffer has the expected size"), Buffer->Num(), MockTcpServer->GetBufferExpectedSize()); Done.Execute(); })
303 Объявляет — TUniquePtr<FStormSyncTransportPushResponse> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportPushResponse>(FGuid::NewGuid()));
304 Если (!Message.IsValid())
306   Вызывает AddInfo(FString::Printf(TEXT("FStormSyncStatusMessageService::RequestStatus - Sync response message is invalid")))
307   Завершает вызов без значения
312 Объявляет — const TArray<FName> PackageNames = { TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), TEXT("/StormSync/Fixtures/T_Fixture_Noise_Background"), };
320 Записывает в Message->HostName значение FStormSyncTransportNetworkUtils::GetServerName()
321 Записывает в Message->HostAddress значение MockTcpServer->GetEndpointAddress()
322 Записывает в Message->HostAdapterAddresses значение FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses()
324 Объявляет — TArray<FStormSyncFileModifierInfo> FileModifiers;
325 Вызывает Algo::Transform(PackageNames, FileModifiers, [](const FName PackageName) { return FStormSyncFileModifierInfo(EStormSyncModifierOperation::Addition, FStormSyncFileDependency(PackageName)); })
330 Записывает в Message->Modifiers значение FileModifiers
332 Вызывает AddInfo(FString::Printf(TEXT("Send sync response message to %s"), *ClientEndpoint->GetMessageEndpoint()->GetAddress().ToString()))
333 Вызывает LocalMessageEndpoint->Send(Message.Release(), ClientEndpoint->GetMessageEndpoint()->GetAddress())
```

<a id="sym-906690"></a>

## END_DEFINE_SPEC::__anond7c517560102::__anond7c517560402::__anond7c517560502

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 285 · function

```
END_DEFINE_SPEC::__anond7c517560102::__anond7c517560402::__anond7c517560502(const FIPv4Endpoint& Endpoint)
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [this, Done]
286 Вызывает AddInfo(FString::Printf(TEXT("Mock TCP Server Received Connection: %s"), *Endpoint.ToString()))
```

<a id="sym-906691"></a>

## END_DEFINE_SPEC::__anond7c517560102::__anond7c517560402::__anond7c517560602

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 290 · function

```
END_DEFINE_SPEC::__anond7c517560102::__anond7c517560402::__anond7c517560602(const uint32 Size)
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [this, Done]
291 Вызывает AddInfo(FString::Printf(TEXT("Mock TCP Server Received Size Header: %d"), Size))
```

<a id="sym-906692"></a>

## END_DEFINE_SPEC::__anond7c517560102::__anond7c517560402::__anond7c517560702

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 295 · function

```
END_DEFINE_SPEC::__anond7c517560102::__anond7c517560402::__anond7c517560702(const FStormSyncBufferPtr& Buffer)
```

Лямбда AST · строки 295–300

```
294 Захват лямбды — [this, Done]
296 Вызывает AddInfo(FString::Printf(TEXT("Mock TCP Server Received Buffer of size %lld"), Buffer->Num()))
298 Вызывает TestEqual(TEXT("Received buffer has the expected size"), Buffer->Num(), MockTcpServer->GetBufferExpectedSize())
299 Вызывает Done.Execute()
```

<a id="sym-906693"></a>

## END_DEFINE_SPEC::__anond7c517560102::__anond7c517560402::__anond7c517560802

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 326 · function

```
END_DEFINE_SPEC::__anond7c517560102::__anond7c517560402::__anond7c517560802(const FName PackageName)
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — []
327 Возвращает FStormSyncFileModifierInfo(EStormSyncModifierOperation::Addition, FStormSyncFileDependency(PackageName))
```

<a id="sym-906694"></a>

## END_DEFINE_SPEC::__anond7c517560102::__anond7c517560902

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Private/Tests/StormSyncTransportClientEndpoint.spec.cpp, строка 337 · function

```
END_DEFINE_SPEC::__anond7c517560102::__anond7c517560902()
```

Лямбда AST · строки 337–342

```
336 Захват лямбды — [this]
338 Вызывает ClientEndpoint.Reset()
339 Вызывает LocalMessageEndpoint->Disable()
340 Вызывает LocalMessageEndpoint.Reset()
341 Вызывает MockTcpServer.Reset()
```

<a id="sym-906695"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientLocalEndpoint.h, строка 10 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStormSyncRequestStatusComplete,const TSharedPtr<FStormSyncTransportStatusResponse> &)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStormSyncRequestStatusComplete,const TSharedPtr<FStormSyncTransportStatusResponse> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-906696"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientLocalEndpoint.h, строка 11 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStormSyncPushComplete,const TSharedPtr<FStormSyncTransportPushResponse> &)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStormSyncPushComplete,const TSharedPtr<FStormSyncTransportPushResponse> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-906697"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientLocalEndpoint.h, строка 12 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStormSyncPullComplete,const TSharedPtr<FStormSyncTransportPullResponse> &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStormSyncPullComplete,const TSharedPtr<FStormSyncTransportPullResponse> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-906698"></a>

## IStormSyncTransportClientLocalEndpoint::RequestStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientLocalEndpoint.h, строка 19 · prototype

```
void IStormSyncTransportClientLocalEndpoint::RequestStatus(const FMessageAddress & InRemoteAddress,const TArray<FName> & InPackageNames,const FOnStormSyncRequestStatusComplete & InDoneDelegate) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906699"></a>

## IStormSyncTransportClientLocalEndpoint::RequestPushPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientLocalEndpoint.h, строка 22 · prototype

```
void IStormSyncTransportClientLocalEndpoint::RequestPushPackages(const FMessageAddress & InRemoteAddress,const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FOnStormSyncPushComplete & InDoneDelegate) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906700"></a>

## IStormSyncTransportClientLocalEndpoint::RequestPullPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientLocalEndpoint.h, строка 25 · prototype

```
void IStormSyncTransportClientLocalEndpoint::RequestPullPackages(const FMessageAddress & InRemoteAddress,const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FOnStormSyncPullComplete & InDoneDelegate) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906701"></a>

## IStormSyncTransportClientLocalEndpoint::AbortStatusRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientLocalEndpoint.h, строка 28 · prototype

```
void IStormSyncTransportClientLocalEndpoint::AbortStatusRequest(const FGuid & InStatusRequestId) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906702"></a>

## IStormSyncTransportClientLocalEndpoint::AbortPushRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientLocalEndpoint.h, строка 31 · prototype

```
void IStormSyncTransportClientLocalEndpoint::AbortPushRequest(const FGuid & InPushRequestId) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906703"></a>

## IStormSyncTransportClientLocalEndpoint::AbortPullRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientLocalEndpoint.h, строка 34 · prototype

```
void IStormSyncTransportClientLocalEndpoint::AbortPullRequest(const FGuid & InPullRequestId) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906704"></a>

## IStormSyncTransportClientModule::Get

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientModule.h, строка 24 · function

```
IStormSyncTransportClientModule & IStormSyncTransportClientModule::Get()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static const FName ModuleName = "StormSyncTransportClient";
27 Возвращает FModuleManager::LoadModuleChecked<IStormSyncTransportClientModule>(ModuleName)
```

<a id="sym-906705"></a>

## IStormSyncTransportClientModule::IsAvailable

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientModule.h, строка 35 · function

```
bool IStormSyncTransportClientModule::IsAvailable()
```

AST · строки 35–39

```
37 Объявляет — static const FName ModuleName = "StormSyncTransportClient";
38 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-906706"></a>

## IStormSyncTransportClientModule::StartClientEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientModule.h, строка 42 · prototype

```
void IStormSyncTransportClientModule::StartClientEndpoint(const FString & InEndpointFriendlyName)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906707"></a>

## IStormSyncTransportClientModule::CreateClientLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientModule.h, строка 45 · prototype

```
TSharedPtr<IStormSyncTransportClientLocalEndpoint> IStormSyncTransportClientModule::CreateClientLocalEndpoint(const FString & InEndpointFriendlyName) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906708"></a>

## IStormSyncTransportClientModule::GetClientEndpointMessageAddressId

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientModule.h, строка 48 · prototype

```
FString IStormSyncTransportClientModule::GetClientEndpointMessageAddressId() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906709"></a>

## IStormSyncTransportClientModule::GetClientMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientModule.h, строка 51 · prototype

```
FMessageEndpointSharedPtr IStormSyncTransportClientModule::GetClientMessageEndpoint() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906710"></a>

## IStormSyncTransportClientModule::SynchronizePackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientModule.h, строка 54 · prototype

```
void IStormSyncTransportClientModule::SynchronizePackages(const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & PackageNames) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906711"></a>

## IStormSyncTransportClientModule::PushPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientModule.h, строка 57 · prototype

```
void IStormSyncTransportClientModule::PushPackages(const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FMessageAddress & InMessageAddress,const FOnStormSyncPushComplete & InDoneDelegate=FOnStormSyncPushComplete ()) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906712"></a>

## IStormSyncTransportClientModule::PullPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientModule.h, строка 60 · prototype

```
void IStormSyncTransportClientModule::PullPackages(const FStormSyncPackageDescriptor & InPackageDescriptor,const TArray<FName> & InPackageNames,const FMessageAddress & InMessageAddress,const FOnStormSyncPullComplete & InDoneDelegate=FOnStormSyncPullComplete ()) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906713"></a>

## IStormSyncTransportClientModule::RequestPackagesStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/Public/IStormSyncTransportClientModule.h, строка 63 · prototype

```
void IStormSyncTransportClientModule::RequestPackagesStatus(const FMessageAddress & InRemoteAddress,const TArray<FName> & InPackageNames,const FOnStormSyncRequestStatusComplete & InDoneDelegate) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906714"></a>

## IStormSyncTransportCoreModule::Get

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Internal/IStormSyncTransportCoreModule.h, строка 17 · function

```
IStormSyncTransportCoreModule & IStormSyncTransportCoreModule::Get()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static const FName ModuleName = "StormSyncTransportCore";
20 Возвращает FModuleManager::LoadModuleChecked<IStormSyncTransportCoreModule>(ModuleName)
```

<a id="sym-906715"></a>

## IStormSyncTransportCoreModule::IsAvailable

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Internal/IStormSyncTransportCoreModule.h, строка 28 · function

```
bool IStormSyncTransportCoreModule::IsAvailable()
```

AST · строки 28–32

```
30 Объявляет — static const FName ModuleName = "StormSyncTransportCore";
31 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-906716"></a>

## IStormSyncTransportCoreModule::DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Internal/IStormSyncTransportCoreModule.h, строка 35 · prototype

```
IStormSyncTransportCoreModule::DECLARE_DELEGATE_RetVal(FString,FOnGetEndpointConfig)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FOnGetEndpointConfig). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-906717"></a>

## IStormSyncTransportCoreModule::OnGetCurrentTcpServerEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Internal/IStormSyncTransportCoreModule.h, строка 38 · prototype

```
FOnGetEndpointConfig & IStormSyncTransportCoreModule::OnGetCurrentTcpServerEndpointAddress()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906718"></a>

## IStormSyncTransportCoreModule::OnGetServerEndpointMessageAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Internal/IStormSyncTransportCoreModule.h, строка 41 · prototype

```
FOnGetEndpointConfig & IStormSyncTransportCoreModule::OnGetServerEndpointMessageAddress()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906719"></a>

## IStormSyncTransportCoreModule::OnGetClientEndpointMessageAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Internal/IStormSyncTransportCoreModule.h, строка 44 · prototype

```
FOnGetEndpointConfig & IStormSyncTransportCoreModule::OnGetClientEndpointMessageAddress()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906720"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportCoreLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogStormSyncTransportCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-906721"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportCoreLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStormSyncTransportCore,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-906722"></a>

## FStormSyncTransportCoreModule::OnGetCurrentTcpServerEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportCoreModule.h, строка 16 · function

```
FOnGetEndpointConfig & FStormSyncTransportCoreModule::OnGetCurrentTcpServerEndpointAddress()
```

Границы Ctags · строки 16–16

```
16 Возвращает OnGetCurrentTcpServerAddressDelegate
```

<a id="sym-906723"></a>

## FStormSyncTransportCoreModule::OnGetServerEndpointMessageAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportCoreModule.h, строка 17 · function

```
FOnGetEndpointConfig & FStormSyncTransportCoreModule::OnGetServerEndpointMessageAddress()
```

Границы Ctags · строки 17–17

```
17 Возвращает OnGetServerEndpointMessageAddressDelegate
```

<a id="sym-906724"></a>

## FStormSyncTransportCoreModule::OnGetClientEndpointMessageAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportCoreModule.h, строка 18 · function

```
FOnGetEndpointConfig & FStormSyncTransportCoreModule::OnGetClientEndpointMessageAddress()
```

Границы Ctags · строки 18–18

```
18 Возвращает OnGetClientEndpointMessageAddressDelegate
```

<a id="sym-906725"></a>

## FStormSyncConnectionInfo::FStormSyncConnectionInfo

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportMessages.cpp, строка 8 · function

```
FStormSyncConnectionInfo::FStormSyncConnectionInfo()
```

AST · строки 8–43

```
9 Инициализирует — : EngineVersion(FNetworkVersion::GetLocalNetworkVersion()) , InstanceId(FApp::GetInstanceId()) , SessionId(FApp::GetSessionId()) , HostName(FPlatformProcess::ComputerName()) , ProjectName(FApp::GetProjectName())
16 Записывает в ProjectDir значение GetBasename(FPaths::ProjectDir())
19 Если (GEngine == nullptr)
21   Записывает в InstanceType значение EStormSyncEngineType::Unknown
23 Иначе
23   Если (IsRunningDedicatedServer())
25     Записывает в InstanceType значение EStormSyncEngineType::Server
27   Иначе
27     Если (IsRunningCommandlet())
29       Записывает в InstanceType значение EStormSyncEngineType::Commandlet
31     Иначе
31       Если (GEngine->IsEditor())
33         Записывает в InstanceType значение EStormSyncEngineType::Editor
35       Иначе
35         Если (IsRunningGame())
37           Записывает в InstanceType значение EStormSyncEngineType::Game
39         Иначе
41           Записывает в InstanceType значение EStormSyncEngineType::Other
```

<a id="sym-906726"></a>

## FStormSyncConnectionInfo::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportMessages.cpp, строка 45 · function

```
FString FStormSyncConnectionInfo::ToString() const
```

AST · строки 45–58

```
47 Возвращает FString::Printf( TEXT("EngineVersion: %d, HostName: %s, InstanceId: %s, InstanceType: %s, SessionId: %s, ProjectName: %s, ProjectDir: %s, StormSyncServerAddressId: %s"), EngineVersion, *HostName, *InstanceId.ToString(), *UEnum::GetValueAsString(InstanceType), *SessionId.ToString(), *ProjectName, *ProjectDir, *StormSyncServerAddressId )
```

<a id="sym-906727"></a>

## FStormSyncConnectionInfo::GetBasename

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportMessages.cpp, строка 60 · function

```
FString FStormSyncConnectionInfo::GetBasename(const FString & InPath)
```

AST · строки 60–65

```
62 Объявляет — FString LocalPath = InPath;
63 Вызывает LocalPath.RemoveFromEnd(TEXT("/"))
64 Возвращает FPaths::GetBaseFilename(LocalPath)
```

<a id="sym-906728"></a>

## FStormSyncTransportSyncRequest::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportMessages.cpp, строка 67 · function

```
FString FStormSyncTransportSyncRequest::ToString() const
```

AST · строки 67–76

```
69 Объявляет — TArray<FString> PackageNamesStr;
70 Перебор — for (const FName& PackageName : PackageNames)
72   Вызывает PackageNamesStr.Add(PackageName.ToString())
75 Возвращает FString::Printf(TEXT("(ID: %s) PackageDescriptor: %s, PackageNames:\n\t%s"), *MessageId.ToString(), *PackageDescriptor.ToString(), *FString::Join(PackageNamesStr, TEXT("\n\t")))
```

<a id="sym-906729"></a>

## FStormSyncTransportSyncResponse::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportMessages.cpp, строка 78 · function

```
FString FStormSyncTransportSyncResponse::ToString() const
```

AST · строки 78–82

```
80 Объявляет — const FString RequestDebugStr = Super::ToString();
81 Возвращает FString::Printf(TEXT("HostName: %s, HostAddress: %s, HostAdapterAddresses: %s, %s"), *HostName, *HostAddress, *FString::Join(HostAdapterAddresses, TEXT(", ")), *RequestDebugStr)
```

<a id="sym-906730"></a>

## FStormSyncTransportPullResponse::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportMessages.cpp, строка 84 · function

```
FString FStormSyncTransportPullResponse::ToString() const
```

AST · строки 84–103

```
86 Объявляет — TArray<FString> PackageNamesStr;
87 Перебор — for (const FName& PackageName : PackageNames)
89   Вызывает PackageNamesStr.Add(PackageName.ToString())
92 Возвращает FString::Printf( TEXT("StormSyncTransportPullResponse (Id: %s, Status: %s, StatusText: %s) - Hostname: %s, HostAddress: %s, HostAdapterAddresses: %s, PackageDescriptor: %s, PackageNames:\n\t%s"), *MessageId.ToString(), *UEnum::GetValueAsString(Status), *StatusText.ToString(), *HostName, *HostAddress, *FString::Join(HostAdapterAddresses, TEXT(", ")), *PackageDescriptor.ToString(), *FString::Join(PackageNamesStr, TEXT("\n\t")) )
```

<a id="sym-906731"></a>

## FStormSyncTransportPingMessage::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportMessages.cpp, строка 105 · function

```
FString FStormSyncTransportPingMessage::ToString() const
```

AST · строки 105–108

```
107 Возвращает FString::Printf(TEXT("Hostname %s, Username %s, ProjectName: %s"), *Hostname, *Username, *ProjectName)
```

<a id="sym-906732"></a>

## UE::StormSyncTransportCore::Utils::Private::ExecuteIfBound

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportNetworkUtils.cpp, строка 13 · function

```
FString UE::StormSyncTransportCore::Utils::Private::ExecuteIfBound(IStormSyncTransportCoreModule::FOnGetEndpointConfig & InDelegate,const FString & InDefaultValue)
```

AST · строки 13–16

```
15 Возвращает InDelegate.IsBound() ? InDelegate.Execute() : InDefaultValue
```

<a id="sym-906733"></a>

## FStormSyncTransportNetworkUtils::GetServerName

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportNetworkUtils.cpp, строка 19 · function

```
FString FStormSyncTransportNetworkUtils::GetServerName()
```

AST · строки 19–26

```
21 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
22 Вызывает check(Settings)
24 Объявляет — const FString ServerName = Settings->GetServerName();
25 Возвращает ServerName.IsEmpty() ? FPlatformProcess::ComputerName() : ServerName
```

<a id="sym-906734"></a>

## FStormSyncTransportNetworkUtils::GetTcpEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportNetworkUtils.cpp, строка 28 · function

```
FString FStormSyncTransportNetworkUtils::GetTcpEndpointAddress()
```

AST · строки 28–43

```
30 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
31 Вызывает check(Settings)
33 Объявляет — const FString ServerEndpoint = Settings->GetServerEndpoint();
35 Объявляет — FIPv4Endpoint Endpoint;
36 Если (!FIPv4Endpoint::Parse(ServerEndpoint, Endpoint))
38   Вызывает UE_LOGF(LogStormSyncTransportCore, Error, "UStormSyncTransportServerUtils::GetTcpEndpointAddress - Failed to parse endpoint '%ls'", *ServerEndpoint)
39   Возвращает TEXT("")
42 Возвращает Endpoint.ToString()
```

<a id="sym-906735"></a>

## FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportNetworkUtils.cpp, строка 45 · function

```
TArray<FString> FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses()
```

AST · строки 45–79

```
47 Объявляет — TArray<FString> AdapterAddresses;
51 Объявляет — FString ServerEndpoint = GetCurrentTcpServerEndpointAddress();
54 Если (ServerEndpoint.IsEmpty())
56   Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
57   Если (ensure(Settings))
59     Записывает в ServerEndpoint значение Settings->GetServerEndpoint()
63 Объявляет — FIPv4Endpoint Endpoint;
64 Если (!FIPv4Endpoint::Parse(ServerEndpoint, Endpoint))
66   Вызывает UE_LOGF(LogStormSyncTransportCore, Error, "UStormSyncTransportServerUtils::GetLocalAdapterAddresses - Failed to parse endpoint '%ls'", *ServerEndpoint)
67   Возвращает AdapterAddresses
70 Объявляет — TArray<TSharedPtr<FInternetAddr>> Addresses;
71 Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(Addresses)
73 Вызывает Algo::Transform(Addresses, AdapterAddresses, [ServerPort = Endpoint.Port](const TSharedPtr<FInternetAddr>& Address) { return FString::Printf(TEXT("%s:%d"), *Address->ToString(false), ServerPort); })
78 Возвращает AdapterAddresses
```

<a id="sym-906736"></a>

## FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses::__anon7f1553200102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportNetworkUtils.cpp, строка 74 · function

```
FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses::__anon7f1553200102(const TSharedPtr<FInternetAddr>& Address)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [ServerPort = Endpoint.Port]
75 Возвращает FString::Printf(TEXT("%s:%d"), *Address->ToString(false), ServerPort)
```

<a id="sym-906737"></a>

## FStormSyncTransportNetworkUtils::GetCurrentTcpServerEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportNetworkUtils.cpp, строка 81 · function

```
FString FStormSyncTransportNetworkUtils::GetCurrentTcpServerEndpointAddress()
```

AST · строки 81–85

```
83 Объявляет — using namespace UE::StormSyncTransportCore::Utils::Private;
84 Возвращает ExecuteIfBound(IStormSyncTransportCoreModule::Get().OnGetCurrentTcpServerEndpointAddress(), FString())
```

<a id="sym-906738"></a>

## FStormSyncTransportNetworkUtils::GetServerEndpointMessageAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportNetworkUtils.cpp, строка 87 · function

```
FString FStormSyncTransportNetworkUtils::GetServerEndpointMessageAddress()
```

AST · строки 87–91

```
89 Объявляет — using namespace UE::StormSyncTransportCore::Utils::Private;
90 Возвращает ExecuteIfBound(IStormSyncTransportCoreModule::Get().OnGetServerEndpointMessageAddress(), FString())
```

<a id="sym-906739"></a>

## FStormSyncTransportNetworkUtils::GetClientEndpointMessageAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportNetworkUtils.cpp, строка 93 · function

```
FString FStormSyncTransportNetworkUtils::GetClientEndpointMessageAddress()
```

AST · строки 93–97

```
95 Объявляет — using namespace UE::StormSyncTransportCore::Utils::Private;
96 Возвращает ExecuteIfBound(IStormSyncTransportCoreModule::Get().OnGetClientEndpointMessageAddress(), FString())
```

<a id="sym-906740"></a>

## UStormSyncTransportSettings::UStormSyncTransportSettings

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 15 · function

```
UStormSyncTransportSettings::UStormSyncTransportSettings()
```

AST · строки 15–20

```
16 Инициализирует — : TcpServerAddress(TEXT("0.0.0.0"))
18 Записывает в CategoryName значение TEXT("StormSync")
19 Записывает в SectionName значение TEXT("Transport & Network")
```

<a id="sym-906741"></a>

## UStormSyncTransportSettings::Get

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 22 · function

```
const UStormSyncTransportSettings & UStormSyncTransportSettings::Get()
```

Границы Ctags · строки 22–27

```
24 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
25 Вызывает check(Settings)
26 Возвращает *Settings
```

<a id="sym-906742"></a>

## UStormSyncTransportSettings::OpenEditorSettingsWindow

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 30 · function

```
void UStormSyncTransportSettings::OpenEditorSettingsWindow() const
```

AST · строки 30–34

```
32 Объявляет — static ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
33 Вызывает SettingsModule.ShowViewer(GetContainerName(), GetCategoryName(), SectionName)
```

<a id="sym-906743"></a>

## UStormSyncTransportSettings::GetServerEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 37 · function

```
FString UStormSyncTransportSettings::GetServerEndpoint() const
```

AST · строки 37–74

```
39 Объявляет — bool bReportUdpSettingError = false;
40 Объявляет — FString ServerAddress = TcpServerAddress;
41 Если (!bOverrideServerAddress)
45   Объявляет — FString UnicastPort;
46   Объявляет — FString UnicastHostname;
47   Если (GetUdpMessagingUnicastEndpoint(UnicastHostname, UnicastPort))
49     Записывает в ServerAddress значение UnicastHostname
51   Иначе
54     Записывает в bReportUdpSettingError значение true
59 Объявляет — FString CommandLineOverride;
60 Если (UE::StormSync::Transport::Private::GetServerEndpointParam(CommandLineOverride, ServerAddress))
62   Возвращает CommandLineOverride
66 Если (bReportUdpSettingError)
68   Вызывает UE_LOGF(LogStormSyncTransportCore, Display, "UStormSyncTransportSettings::GetServerEndpoint - Was unable to get UnicastEndpoint from UDPMessagingSettings, using \"%ls\" instead." , *ServerAddress)
73 Возвращает FString::Printf(TEXT("%s:%d"), *ServerAddress, TcpServerPort)
```

<a id="sym-906744"></a>

## UStormSyncTransportSettings::GetTcpServerAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 76 · function

```
FString UStormSyncTransportSettings::GetTcpServerAddress() const
```

AST · строки 76–79

```
78 Возвращает TcpServerAddress
```

<a id="sym-906745"></a>

## UStormSyncTransportSettings::GetTcpServerPort

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 81 · function

```
uint16 UStormSyncTransportSettings::GetTcpServerPort() const
```

AST · строки 81–84

```
83 Возвращает TcpServerPort
```

<a id="sym-906746"></a>

## UStormSyncTransportSettings::GetInactiveTimeoutSeconds

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 86 · function

```
uint32 UStormSyncTransportSettings::GetInactiveTimeoutSeconds() const
```

AST · строки 86–89

```
88 Возвращает InactiveTimeoutSeconds
```

<a id="sym-906747"></a>

## UStormSyncTransportSettings::IsTcpDryRun

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 91 · function

```
bool UStormSyncTransportSettings::IsTcpDryRun() const
```

AST · строки 91–94

```
93 Возвращает bTcpDryRun
```

<a id="sym-906748"></a>

## UStormSyncTransportSettings::GetConnectionRetryDelay

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 96 · function

```
uint32 UStormSyncTransportSettings::GetConnectionRetryDelay() const
```

AST · строки 96–99

```
98 Возвращает ConnectionRetryDelay
```

<a id="sym-906749"></a>

## UStormSyncTransportSettings::HasConnectionRetryDelay

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 101 · function

```
bool UStormSyncTransportSettings::HasConnectionRetryDelay() const
```

Результат определяет оператор > для левого операнда ConnectionRetryDelay и правого операнда 0.

AST · строки 101–104

```
103 Возвращает ConnectionRetryDelay > 0
```

<a id="sym-906750"></a>

## UStormSyncTransportSettings::GetServerName

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 106 · function

```
FString UStormSyncTransportSettings::GetServerName() const
```

AST · строки 106–109

```
108 Возвращает ServerName
```

<a id="sym-906751"></a>

## UStormSyncTransportSettings::IsAutoStartServer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 111 · function

```
bool UStormSyncTransportSettings::IsAutoStartServer() const
```

AST · строки 111–114

```
113 Возвращает bAutoStartServer
```

<a id="sym-906752"></a>

## UStormSyncTransportSettings::GetMessageBusHeartbeatPeriod

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 116 · function

```
float UStormSyncTransportSettings::GetMessageBusHeartbeatPeriod() const
```

AST · строки 116–119

```
118 Возвращает MessageBusHeartbeatPeriod
```

<a id="sym-906753"></a>

## UStormSyncTransportSettings::GetMessageBusHeartbeatTimeout

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 121 · function

```
double UStormSyncTransportSettings::GetMessageBusHeartbeatTimeout() const
```

AST · строки 121–124

```
123 Возвращает MessageBusHeartbeatTimeout
```

<a id="sym-906754"></a>

## UStormSyncTransportSettings::GetDiscoveryManagerTickInterval

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 126 · function

```
float UStormSyncTransportSettings::GetDiscoveryManagerTickInterval() const
```

AST · строки 126–129

```
128 Возвращает DiscoveryManagerTickInterval
```

<a id="sym-906755"></a>

## UStormSyncTransportSettings::GetMessageBusTimeBeforeRemovingInactiveSource

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 131 · function

```
double UStormSyncTransportSettings::GetMessageBusTimeBeforeRemovingInactiveSource() const
```

AST · строки 131–134

```
133 Возвращает MessageBusTimeBeforeRemovingInactiveSource
```

<a id="sym-906756"></a>

## UStormSyncTransportSettings::IsDiscoveryPeriodicPublishEnabled

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 136 · function

```
bool UStormSyncTransportSettings::IsDiscoveryPeriodicPublishEnabled() const
```

AST · строки 136–139

```
138 Возвращает bEnableDiscoveryPeriodicPublish
```

<a id="sym-906757"></a>

## UStormSyncTransportSettings::ShouldShowImportWizard

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 141 · function

```
bool UStormSyncTransportSettings::ShouldShowImportWizard() const
```

AST · строки 141–144

```
143 Возвращает bShowImportWizard
```

<a id="sym-906758"></a>

## UStormSyncTransportSettings::GetUdpMessagingUnicastEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/StormSyncTransportSettings.cpp, строка 146 · function

```
bool UStormSyncTransportSettings::GetUdpMessagingUnicastEndpoint(FString & OutUnicastHostname,FString & OutUnicastPort) const
```

AST · строки 146–173

```
148 Объявляет — const FConfigFile* EngineConfig = GConfig ? GConfig->FindConfigFileWithBaseName(TEXT("Engine")) : nullptr;
149 Если (!EngineConfig)
151   Возвращает false
155 Объявляет — FString UnicastEndpoint;
156 Если (!EngineConfig->GetString(TEXT("/Script/UdpMessaging.UdpMessagingSettings"), TEXT("UnicastEndpoint"), UnicastEndpoint) || UnicastEndpoint.IsEmpty())
158   Возвращает false
162 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-UDPMESSAGING_TRANSPORT_UNICAST="), UnicastEndpoint)
164 Объявляет — TArray<FString> Settings;
165 Если (UnicastEndpoint.ParseIntoArray(Settings, TEXT(":"), false) == 2)
167   Записывает в OutUnicastHostname значение Settings[0]
168   Записывает в OutUnicastPort значение Settings[1]
169   Возвращает true
172 Возвращает false
```

<a id="sym-906759"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportCommandUtils.spec.cpp, строка 10 · function

```
END_DEFINE_SPEC(FStormSyncTransportCommandUtilsSpec)
```

Границы Ctags · строки 10–182

```
14 Вызывает Describe(TEXT("StormSyncServerUtils"), [this]() { using namespace UE::StormSync::Transport::Private; BeforeEach([this]() { OriginalCmdLine = FCommandLine::Get(); }); It(TEXT("IsServerAutoStartDisabled()"), [this]() { FCommandLine::Set(TEXT("...")); TestFalse(TEXT("IsServerAutoStarted() returns false with no command line flag"), IsServerAutoStartDisabled()); FCommandLine::Set(TEXT("... -NoStormSyncServerAutoStart")); TestTrue(TEXT("IsServerAutoStarted() returns true with -NoStormSyncServerAutoStart flag"), IsServerAutoStartDisabled()); FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=1234")); TestFalse(TEXT("IsServerAutoStarted() returns false with -StormSyncServerEndpoint=1234 flag"), IsServerAutoStartDisabled()); FCommandLine::Set(TEXT("... -NoStormSyncServerAutoStart -StormSyncServerEndpoint=1234")); TestTrue(TEXT("IsServerAutoStarted() returns true with both flag"), IsServerAutoStartDisabled()); }); It(TEXT("UStormSyncTransportSettings::GetServerEndpoint() should use CLI overrides when present"), [this]() { const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>(); check(Settings); const FString DefaultHostname = Settings->GetTcpServerAddress(); const uint16 DefaultPort = Settings->GetTcpServerPort(); const FString DefaultServerEndpoint = Settings->GetServerEndpoint(); // When command line has no -StormSyncServerEndpoint flag, returns the settings value FCommandLine::Set(TEXT("...")); TestEqual(TEXT("DefaultServerEndpoint with no flags"), DefaultServerEndpoint, FString::Printf(TEXT("%s:%d"), *DefaultHostname, DefaultPort)); // With override, returns the CLI flag value { FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=1234")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, FString::Printf(TEXT("%s:%d"), *DefaultHostname, 1234)); TestEqual(TEXT("UStormSyncTransportSettings::GetServerEndpoint() returns correct ServerEndpoint"), Settings->GetServerEndpoint(), ServerEndpoint); TestEqual(TEXT("UStormSyncTransportSettings::GetServerEndpoint() returns correct ServerEndpoint"), Settings->GetServerEndpoint(), FString::Printf(TEXT("%s:%d"), *DefaultHostname, 1234)); } { FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=192.0.0.110:1234")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=192.0.0.110 flag"), bValidEndpoint); TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, TEXT("192.0.0.110:1234")); TestEqual(TEXT("UStormSyncTransportSettings::GetServerEndpoint() returns correct ServerEndpoint"), Settings->GetServerEndpoint(), ServerEndpoint); TestEqual(TEXT("UStormSyncTransportSettings::GetServerEndpoint() returns correct ServerEndpoint"), Settings->GetServerEndpoint(), TEXT("192.0.0.110:1234")); } }); It(TEXT("GetServerEndpointParam()"), [this]() { const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>(); check(Settings); const FString DefaultHostname = Settings->GetTcpServerAddress(); { FCommandLine::Set(TEXT("... ")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestFalse(TEXT("GetServerEndpointParam() returns false with no command line flag"), bValidEndpoint); TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty()); } { FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=1234")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=1234 flag"), bValidEndpoint); TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, FString::Printf(TEXT("%s:%d"), *DefaultHostname, 1234)); } { // given invalid port FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=1ze2")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestFalse(TEXT("GetServerEndpointParam() returns false with -StormSyncServerEndpoint=1ze2 flag"), bValidEndpoint); TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty()); } { // missing port part FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=localhost")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestFalse(TEXT("GetServerEndpointParam() returns false with -StormSyncServerEndpoint=localhost flag"), bValidEndpoint); TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty()); } { // port not a valid int FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=localhost:1ze2")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestFalse(TEXT("GetServerEndpointParam() returns false with -StormSyncServerEndpoint=localhost::1ze2 flag"), bValidEndpoint); TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty()); } { // port not a valid int FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=localhost:foo")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestFalse(TEXT("GetServerEndpointParam() returns false with -StormSyncServerEndpoint=localhost::foo flag"), bValidEndpoint); TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty()); } { FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=localhost:1234")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=localhost:1234 flag"), bValidEndpoint); TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, TEXT("localhost:1234")); } { FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=0.0.0.0:1234")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=0.0.0.0:1234 flag"), bValidEndpoint); TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, TEXT("0.0.0.0:1234")); } { FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=192.0.0.110:1234")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=192.0.0.110 flag"), bValidEndpoint); TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, TEXT("192.0.0.110:1234")); } }); AfterEach([this]() { FCommandLine::Set(*OriginalCmdLine); }); })
```

<a id="sym-906760"></a>

## END_DEFINE_SPEC::__anoneb9cde300102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportCommandUtils.spec.cpp, строка 15 · function

```
END_DEFINE_SPEC::__anoneb9cde300102()
```

Лямбда AST · строки 15–181

```
14 Захват лямбды — [this]
16 Объявляет — using namespace UE::StormSync::Transport::Private;
17 Вызывает BeforeEach([this]() { OriginalCmdLine = FCommandLine::Get(); })
22 Вызывает It(TEXT("IsServerAutoStartDisabled()"), [this]() { FCommandLine::Set(TEXT("...")); TestFalse(TEXT("IsServerAutoStarted() returns false with no command line flag"), IsServerAutoStartDisabled()); FCommandLine::Set(TEXT("... -NoStormSyncServerAutoStart")); TestTrue(TEXT("IsServerAutoStarted() returns true with -NoStormSyncServerAutoStart flag"), IsServerAutoStartDisabled()); FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=1234")); TestFalse(TEXT("IsServerAutoStarted() returns false with -StormSyncServerEndpoint=1234 flag"), IsServerAutoStartDisabled()); FCommandLine::Set(TEXT("... -NoStormSyncServerAutoStart -StormSyncServerEndpoint=1234")); TestTrue(TEXT("IsServerAutoStarted() returns true with both flag"), IsServerAutoStartDisabled()); })
37 Вызывает It(TEXT("UStormSyncTransportSettings::GetServerEndpoint() should use CLI overrides when present"), [this]() { const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>(); check(Settings); const FString DefaultHostname = Settings->GetTcpServerAddress(); const uint16 DefaultPort = Settings->GetTcpServerPort(); const FString DefaultServerEndpoint = Settings->GetServerEndpoint(); // When command line has no -StormSyncServerEndpoint flag, returns the settings value FCommandLine::Set(TEXT("...")); TestEqual(TEXT("DefaultServerEndpoint with no flags"), DefaultServerEndpoint, FString::Printf(TEXT("%s:%d"), *DefaultHostname, DefaultPort)); // With override, returns the CLI flag value { FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=1234")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, FString::Printf(TEXT("%s:%d"), *DefaultHostname, 1234)); TestEqual(TEXT("UStormSyncTransportSettings::GetServerEndpoint() returns correct ServerEndpoint"), Settings->GetServerEndpoint(), ServerEndpoint); TestEqual(TEXT("UStormSyncTransportSettings::GetServerEndpoint() returns correct ServerEndpoint"), Settings->GetServerEndpoint(), FString::Printf(TEXT("%s:%d"), *DefaultHostname, 1234)); } { FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=192.0.0.110:1234")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=192.0.0.110 flag"), bValidEndpoint); TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, TEXT("192.0.0.110:1234")); TestEqual(TEXT("UStormSyncTransportSettings::GetServerEndpoint() returns correct ServerEndpoint"), Settings->GetServerEndpoint(), ServerEndpoint); TestEqual(TEXT("UStormSyncTransportSettings::GetServerEndpoint() returns correct ServerEndpoint"), Settings->GetServerEndpoint(), TEXT("192.0.0.110:1234")); } })
75 Вызывает It(TEXT("GetServerEndpointParam()"), [this]() { const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>(); check(Settings); const FString DefaultHostname = Settings->GetTcpServerAddress(); { FCommandLine::Set(TEXT("... ")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestFalse(TEXT("GetServerEndpointParam() returns false with no command line flag"), bValidEndpoint); TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty()); } { FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=1234")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=1234 flag"), bValidEndpoint); TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, FString::Printf(TEXT("%s:%d"), *DefaultHostname, 1234)); } { // given invalid port FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=1ze2")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestFalse(TEXT("GetServerEndpointParam() returns false with -StormSyncServerEndpoint=1ze2 flag"), bValidEndpoint); TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty()); } { // missing port part FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=localhost")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestFalse(TEXT("GetServerEndpointParam() returns false with -StormSyncServerEndpoint=localhost flag"), bValidEndpoint); TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty()); } { // port not a valid int FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=localhost:1ze2")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestFalse(TEXT("GetServerEndpointParam() returns false with -StormSyncServerEndpoint=localhost::1ze2 flag"), bValidEndpoint); TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty()); } { // port not a valid int FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=localhost:foo")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestFalse(TEXT("GetServerEndpointParam() returns false with -StormSyncServerEndpoint=localhost::foo flag"), bValidEndpoint); TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty()); } { FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=localhost:1234")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=localhost:1234 flag"), bValidEndpoint); TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, TEXT("localhost:1234")); } { FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=0.0.0.0:1234")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=0.0.0.0:1234 flag"), bValidEndpoint); TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, TEXT("0.0.0.0:1234")); } { FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=192.0.0.110:1234")); FString ServerEndpoint; const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint); AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false"))); TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=192.0.0.110 flag"), bValidEndpoint); TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, TEXT("192.0.0.110:1234")); } })
177 Вызывает AfterEach([this]() { FCommandLine::Set(*OriginalCmdLine); })
```

<a id="sym-906761"></a>

## END_DEFINE_SPEC::__anoneb9cde300102::__anoneb9cde300202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportCommandUtils.spec.cpp, строка 18 · function

```
END_DEFINE_SPEC::__anoneb9cde300102::__anoneb9cde300202()
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [this]
19 Записывает в OriginalCmdLine значение FCommandLine::Get()
```

<a id="sym-906762"></a>

## END_DEFINE_SPEC::__anoneb9cde300102::__anoneb9cde300302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportCommandUtils.spec.cpp, строка 23 · function

```
END_DEFINE_SPEC::__anoneb9cde300102::__anoneb9cde300302()
```

Лямбда AST · строки 23–35

```
22 Захват лямбды — [this]
24 Вызывает FCommandLine::Set(TEXT("..."))
25 Вызывает TestFalse(TEXT("IsServerAutoStarted() returns false with no command line flag"), IsServerAutoStartDisabled())
27 Вызывает FCommandLine::Set(TEXT("... -NoStormSyncServerAutoStart"))
28 Вызывает TestTrue(TEXT("IsServerAutoStarted() returns true with -NoStormSyncServerAutoStart flag"), IsServerAutoStartDisabled())
30 Вызывает FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=1234"))
31 Вызывает TestFalse(TEXT("IsServerAutoStarted() returns false with -StormSyncServerEndpoint=1234 flag"), IsServerAutoStartDisabled())
33 Вызывает FCommandLine::Set(TEXT("... -NoStormSyncServerAutoStart -StormSyncServerEndpoint=1234"))
34 Вызывает TestTrue(TEXT("IsServerAutoStarted() returns true with both flag"), IsServerAutoStartDisabled())
```

<a id="sym-906763"></a>

## END_DEFINE_SPEC::__anoneb9cde300102::__anoneb9cde300402

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportCommandUtils.spec.cpp, строка 38 · function

```
END_DEFINE_SPEC::__anoneb9cde300102::__anoneb9cde300402()
```

Лямбда AST · строки 38–73

```
37 Захват лямбды — [this]
39 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
40 Вызывает check(Settings)
42 Объявляет — const FString DefaultHostname = Settings->GetTcpServerAddress();
43 Объявляет — const uint16 DefaultPort = Settings->GetTcpServerPort();
44 Объявляет — const FString DefaultServerEndpoint = Settings->GetServerEndpoint();
47 Вызывает FCommandLine::Set(TEXT("..."))
48 Вызывает TestEqual(TEXT("DefaultServerEndpoint with no flags"), DefaultServerEndpoint, FString::Printf(TEXT("%s:%d"), *DefaultHostname, DefaultPort))
52 Вызывает FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=1234"))
54 Объявляет — FString ServerEndpoint;
55 Объявляет — const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint);
56 Вызывает AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false")))
57 Вызывает TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, FString::Printf(TEXT("%s:%d"), *DefaultHostname, 1234))
58 Вызывает TestEqual(TEXT("UStormSyncTransportSettings::GetServerEndpoint() returns correct ServerEndpoint"), Settings->GetServerEndpoint(), ServerEndpoint)
59 Вызывает TestEqual(TEXT("UStormSyncTransportSettings::GetServerEndpoint() returns correct ServerEndpoint"), Settings->GetServerEndpoint(), FString::Printf(TEXT("%s:%d"), *DefaultHostname, 1234))
63 Вызывает FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=192.0.0.110:1234"))
65 Объявляет — FString ServerEndpoint;
66 Объявляет — const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint);
67 Вызывает AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false")))
68 Вызывает TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=192.0.0.110 flag"), bValidEndpoint)
69 Вызывает TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, TEXT("192.0.0.110:1234"))
70 Вызывает TestEqual(TEXT("UStormSyncTransportSettings::GetServerEndpoint() returns correct ServerEndpoint"), Settings->GetServerEndpoint(), ServerEndpoint)
71 Вызывает TestEqual(TEXT("UStormSyncTransportSettings::GetServerEndpoint() returns correct ServerEndpoint"), Settings->GetServerEndpoint(), TEXT("192.0.0.110:1234"))
```

<a id="sym-906764"></a>

## END_DEFINE_SPEC::__anoneb9cde300102::__anoneb9cde300502

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportCommandUtils.spec.cpp, строка 76 · function

```
END_DEFINE_SPEC::__anoneb9cde300102::__anoneb9cde300502()
```

Лямбда AST · строки 76–175

```
75 Захват лямбды — [this]
77 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
78 Вызывает check(Settings)
80 Объявляет — const FString DefaultHostname = Settings->GetTcpServerAddress();
83 Вызывает FCommandLine::Set(TEXT("... "))
85 Объявляет — FString ServerEndpoint;
86 Объявляет — const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint);
87 Вызывает AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false")))
88 Вызывает TestFalse(TEXT("GetServerEndpointParam() returns false with no command line flag"), bValidEndpoint)
89 Вызывает TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty())
93 Вызывает FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=1234"))
95 Объявляет — FString ServerEndpoint;
96 Объявляет — const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint);
97 Вызывает AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false")))
98 Вызывает TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=1234 flag"), bValidEndpoint)
99 Вызывает TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, FString::Printf(TEXT("%s:%d"), *DefaultHostname, 1234))
104 Вызывает FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=1ze2"))
106 Объявляет — FString ServerEndpoint;
107 Объявляет — const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint);
108 Вызывает AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false")))
109 Вызывает TestFalse(TEXT("GetServerEndpointParam() returns false with -StormSyncServerEndpoint=1ze2 flag"), bValidEndpoint)
110 Вызывает TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty())
115 Вызывает FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=localhost"))
117 Объявляет — FString ServerEndpoint;
118 Объявляет — const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint);
119 Вызывает AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false")))
120 Вызывает TestFalse(TEXT("GetServerEndpointParam() returns false with -StormSyncServerEndpoint=localhost flag"), bValidEndpoint)
121 Вызывает TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty())
126 Вызывает FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=localhost:1ze2"))
128 Объявляет — FString ServerEndpoint;
129 Объявляет — const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint);
130 Вызывает AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false")))
131 Вызывает TestFalse(TEXT("GetServerEndpointParam() returns false with -StormSyncServerEndpoint=localhost::1ze2 flag"), bValidEndpoint)
132 Вызывает TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty())
137 Вызывает FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=localhost:foo"))
139 Объявляет — FString ServerEndpoint;
140 Объявляет — const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint);
141 Вызывает AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false")))
142 Вызывает TestFalse(TEXT("GetServerEndpointParam() returns false with -StormSyncServerEndpoint=localhost::foo flag"), bValidEndpoint)
143 Вызывает TestTrue(TEXT("GetServerEndpointParam() returns empty ServerEndpoint"), ServerEndpoint.IsEmpty())
147 Вызывает FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=localhost:1234"))
149 Объявляет — FString ServerEndpoint;
150 Объявляет — const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint);
151 Вызывает AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false")))
152 Вызывает TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=localhost:1234 flag"), bValidEndpoint)
153 Вызывает TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, TEXT("localhost:1234"))
157 Вызывает FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=0.0.0.0:1234"))
159 Объявляет — FString ServerEndpoint;
160 Объявляет — const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint);
161 Вызывает AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false")))
162 Вызывает TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=0.0.0.0:1234 flag"), bValidEndpoint)
163 Вызывает TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, TEXT("0.0.0.0:1234"))
167 Вызывает FCommandLine::Set(TEXT("... -StormSyncServerEndpoint=192.0.0.110:1234"))
169 Объявляет — FString ServerEndpoint;
170 Объявляет — const bool bValidEndpoint = GetServerEndpointParam(ServerEndpoint);
171 Вызывает AddInfo(FString::Printf(TEXT("Result - ServerEndpoint: %s, bValidEndpoint: %s"), *ServerEndpoint, bValidEndpoint ? TEXT("true") : TEXT("false")))
172 Вызывает TestTrue(TEXT("GetServerEndpointParam() returns true with -StormSyncServerEndpoint=192.0.0.110 flag"), bValidEndpoint)
173 Вызывает TestEqual(TEXT("GetServerEndpointParam() returns correct ServerEndpoint"), ServerEndpoint, TEXT("192.0.0.110:1234"))
```

<a id="sym-906765"></a>

## END_DEFINE_SPEC::__anoneb9cde300102::__anoneb9cde300602

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportCommandUtils.spec.cpp, строка 178 · function

```
END_DEFINE_SPEC::__anoneb9cde300102::__anoneb9cde300602()
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [this]
179 Вызывает FCommandLine::Set(*OriginalCmdLine)
```

<a id="sym-906766"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportMessages.spec.cpp, строка 11 · function

```
FStormSyncTransportMessagesSpec,"StormSync.StormSyncTransportCore.StormSyncTransportMessages",EAutomationTestFlags::ProductFilter|EAutomationTestFlags_ApplicationContextMask END_DEFINE_SPEC(FStormSyncTransportMessagesSpec)
```

Границы Ctags · строки 11–58

```
15 Вызывает Describe(TEXT("StormSyncTransportConnectMessage"), [this]() { It(TEXT("has correct instance type"), [this]() { const FStormSyncTransportConnectMessage ConnectMessage; const EStormSyncEngineType ExpectedType = GEngine == nullptr ? EStormSyncEngineType::Unknown : GEngine->IsEditor() ? EStormSyncEngineType::Editor : IsRunningGame() ? EStormSyncEngineType::Game : EStormSyncEngineType::Other; TestEqual(TEXT("InstanceType"), ConnectMessage.InstanceType, ExpectedType); }); It(TEXT("has correct project dir"), [this]() { const FStormSyncTransportConnectMessage ConnectMessage; FString ProjectDir = FPaths::ProjectDir(); ProjectDir.RemoveFromEnd(TEXT("/")); TestEqual(TEXT("ProjectDir"), ConnectMessage.ProjectDir, *FPaths::GetBaseFilename(ProjectDir, true)); }); It(TEXT("has other expected variables"), [this]() { const FStormSyncTransportConnectMessage ConnectMessage; TestEqual(TEXT("EngineVersion"), ConnectMessage.EngineVersion, FNetworkVersion::GetLocalNetworkVersion()); TestEqual(TEXT("InstanceId"), ConnectMessage.InstanceId, FApp::GetInstanceId()); TestEqual(TEXT("SessionId"), ConnectMessage.SessionId, FApp::GetSessionId()); TestEqual(TEXT("HostName"), ConnectMessage.HostName, FPlatformProcess::ComputerName()); TestEqual(TEXT("ProjectName"), ConnectMessage.ProjectName, FApp::GetProjectName()); }); Describe(TEXT("GetBasename"), [this]() { It(TEXT("returns the last portion of a path"), [this]() { TestEqual(TEXT("is correct value"), FStormSyncTransportConnectMessage::GetBasename(TEXT("foo/bar/baz")), TEXT("baz")); TestEqual(TEXT("deals with trailing slash"), FStormSyncTransportConnectMessage::GetBasename(TEXT("foo/bar/baz/")), TEXT("baz")); TestEqual(TEXT("deals with leading slash"), FStormSyncTransportConnectMessage::GetBasename(TEXT("/foo/bar/baz/")), TEXT("baz")); }); }); })
```

<a id="sym-906767"></a>

## END_DEFINE_SPEC::__anonbb7603b80102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportMessages.spec.cpp, строка 16 · function

```
END_DEFINE_SPEC::__anonbb7603b80102()
```

Лямбда AST · строки 16–57

```
15 Захват лямбды — [this]
17 Вызывает It(TEXT("has correct instance type"), [this]() { const FStormSyncTransportConnectMessage ConnectMessage; const EStormSyncEngineType ExpectedType = GEngine == nullptr ? EStormSyncEngineType::Unknown : GEngine->IsEditor() ? EStormSyncEngineType::Editor : IsRunningGame() ? EStormSyncEngineType::Game : EStormSyncEngineType::Other; TestEqual(TEXT("InstanceType"), ConnectMessage.InstanceType, ExpectedType); })
29 Вызывает It(TEXT("has correct project dir"), [this]() { const FStormSyncTransportConnectMessage ConnectMessage; FString ProjectDir = FPaths::ProjectDir(); ProjectDir.RemoveFromEnd(TEXT("/")); TestEqual(TEXT("ProjectDir"), ConnectMessage.ProjectDir, *FPaths::GetBaseFilename(ProjectDir, true)); })
38 Вызывает It(TEXT("has other expected variables"), [this]() { const FStormSyncTransportConnectMessage ConnectMessage; TestEqual(TEXT("EngineVersion"), ConnectMessage.EngineVersion, FNetworkVersion::GetLocalNetworkVersion()); TestEqual(TEXT("InstanceId"), ConnectMessage.InstanceId, FApp::GetInstanceId()); TestEqual(TEXT("SessionId"), ConnectMessage.SessionId, FApp::GetSessionId()); TestEqual(TEXT("HostName"), ConnectMessage.HostName, FPlatformProcess::ComputerName()); TestEqual(TEXT("ProjectName"), ConnectMessage.ProjectName, FApp::GetProjectName()); })
48 Вызывает Describe(TEXT("GetBasename"), [this]() { It(TEXT("returns the last portion of a path"), [this]() { TestEqual(TEXT("is correct value"), FStormSyncTransportConnectMessage::GetBasename(TEXT("foo/bar/baz")), TEXT("baz")); TestEqual(TEXT("deals with trailing slash"), FStormSyncTransportConnectMessage::GetBasename(TEXT("foo/bar/baz/")), TEXT("baz")); TestEqual(TEXT("deals with leading slash"), FStormSyncTransportConnectMessage::GetBasename(TEXT("/foo/bar/baz/")), TEXT("baz")); }); })
```

<a id="sym-906768"></a>

## END_DEFINE_SPEC::__anonbb7603b80102::__anonbb7603b80202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportMessages.spec.cpp, строка 18 · function

```
END_DEFINE_SPEC::__anonbb7603b80102::__anonbb7603b80202()
```

Лямбда AST · строки 18–27

```
17 Захват лямбды — [this]
19 Объявляет — const FStormSyncTransportConnectMessage ConnectMessage;
21 Объявляет — const EStormSyncEngineType ExpectedType = GEngine == nullptr ? EStormSyncEngineType::Unknown : GEngine->IsEditor() ? EStormSyncEngineType::Editor : IsRunningGame() ? EStormSyncEngineType::Game : EStormSyncEngineType::Other;
26 Вызывает TestEqual(TEXT("InstanceType"), ConnectMessage.InstanceType, ExpectedType)
```

<a id="sym-906769"></a>

## END_DEFINE_SPEC::__anonbb7603b80102::__anonbb7603b80302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportMessages.spec.cpp, строка 30 · function

```
END_DEFINE_SPEC::__anonbb7603b80102::__anonbb7603b80302()
```

Лямбда AST · строки 30–36

```
29 Захват лямбды — [this]
31 Объявляет — const FStormSyncTransportConnectMessage ConnectMessage;
33 Объявляет — FString ProjectDir = FPaths::ProjectDir();
34 Вызывает ProjectDir.RemoveFromEnd(TEXT("/"))
35 Вызывает TestEqual(TEXT("ProjectDir"), ConnectMessage.ProjectDir, *FPaths::GetBaseFilename(ProjectDir, true))
```

<a id="sym-906770"></a>

## END_DEFINE_SPEC::__anonbb7603b80102::__anonbb7603b80402

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportMessages.spec.cpp, строка 39 · function

```
END_DEFINE_SPEC::__anonbb7603b80102::__anonbb7603b80402()
```

Лямбда AST · строки 39–46

```
38 Захват лямбды — [this]
40 Объявляет — const FStormSyncTransportConnectMessage ConnectMessage;
41 Вызывает TestEqual(TEXT("EngineVersion"), ConnectMessage.EngineVersion, FNetworkVersion::GetLocalNetworkVersion())
42 Вызывает TestEqual(TEXT("InstanceId"), ConnectMessage.InstanceId, FApp::GetInstanceId())
43 Вызывает TestEqual(TEXT("SessionId"), ConnectMessage.SessionId, FApp::GetSessionId())
44 Вызывает TestEqual(TEXT("HostName"), ConnectMessage.HostName, FPlatformProcess::ComputerName())
45 Вызывает TestEqual(TEXT("ProjectName"), ConnectMessage.ProjectName, FApp::GetProjectName())
```

<a id="sym-906771"></a>

## END_DEFINE_SPEC::__anonbb7603b80102::__anonbb7603b80502

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportMessages.spec.cpp, строка 49 · function

```
END_DEFINE_SPEC::__anonbb7603b80102::__anonbb7603b80502()
```

Лямбда AST · строки 49–56

```
48 Захват лямбды — [this]
50 Вызывает It(TEXT("returns the last portion of a path"), [this]() { TestEqual(TEXT("is correct value"), FStormSyncTransportConnectMessage::GetBasename(TEXT("foo/bar/baz")), TEXT("baz")); TestEqual(TEXT("deals with trailing slash"), FStormSyncTransportConnectMessage::GetBasename(TEXT("foo/bar/baz/")), TEXT("baz")); TestEqual(TEXT("deals with leading slash"), FStormSyncTransportConnectMessage::GetBasename(TEXT("/foo/bar/baz/")), TEXT("baz")); })
```

<a id="sym-906772"></a>

## END_DEFINE_SPEC::__anonbb7603b80102::__anonbb7603b80502::__anonbb7603b80602

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportMessages.spec.cpp, строка 51 · function

```
END_DEFINE_SPEC::__anonbb7603b80102::__anonbb7603b80502::__anonbb7603b80602()
```

Лямбда AST · строки 51–55

```
50 Захват лямбды — [this]
52 Вызывает TestEqual(TEXT("is correct value"), FStormSyncTransportConnectMessage::GetBasename(TEXT("foo/bar/baz")), TEXT("baz"))
53 Вызывает TestEqual(TEXT("deals with trailing slash"), FStormSyncTransportConnectMessage::GetBasename(TEXT("foo/bar/baz/")), TEXT("baz"))
54 Вызывает TestEqual(TEXT("deals with leading slash"), FStormSyncTransportConnectMessage::GetBasename(TEXT("/foo/bar/baz/")), TEXT("baz"))
```

<a id="sym-906773"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportNetworkUtils.spec.cpp, строка 10 · function

```
FStormSyncTransportNetworkUtilsSpec,"StormSync.StormSyncTransportCore.StormSyncTransportNetworkUtils",EAutomationTestFlags::ProductFilter|EAutomationTestFlags_ApplicationContextMask END_DEFINE_SPEC(FStormSyncTransportNetworkUtilsSpec)
```

Границы Ctags · строки 10–88

```
14 Вызывает Describe(TEXT("GetServerName"), [this]() { It(TEXT("should return the configured server name in settings if it's not empty, computer name otherwise"), [this]() { const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>(); const FString ServerName = Settings->GetServerName(); const FString ComputerName = FPlatformProcess::ComputerName(); AddInfo(FString::Printf(TEXT("Server Name Setting: %s"), *ServerName)); AddInfo(FString::Printf(TEXT("ComputerName: %s"), *ComputerName)); const FString Result = FStormSyncTransportNetworkUtils::GetServerName(); AddInfo(FString::Printf(TEXT("GetServerName() => %s"), *ComputerName)); if (ServerName.IsEmpty()) { TestEqual(TEXT("should return the computer name if server name settings is empty"), Result, ComputerName); } else { TestEqual(TEXT("should return the server name in settings if it's not empty"), Result, ServerName); } }); })
39 Вызывает Describe(TEXT("GetTcpEndpointAddress"), [this]() { It(TEXT("Should return server endpoint settings"), [this]() { const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>(); const FString ServerEndpoint = Settings->GetServerEndpoint(); const FString Result = FStormSyncTransportNetworkUtils::GetTcpEndpointAddress(); TestEqual(TEXT("should return the server endpoint settings"), Result, ServerEndpoint); FIPv4Endpoint Endpoint; FIPv4Endpoint::Parse(ServerEndpoint, Endpoint); TestEqual(TEXT("should return the same as IPv4Endpoint parsed address"), Result, Endpoint.ToString()); }); })
55 Вызывает Describe(TEXT("GetLocalAdapterAddresses"), [this]() { It(TEXT("should return the list of local adapter addresses as returned by the socket subsystem"), [this]() { // Get port as configured in project settings for server endpoint const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>(); const FString ServerEndpoint = Settings->GetServerEndpoint(); // Parse it so that we can get the port part FIPv4Endpoint Endpoint; if (!FIPv4Endpoint::Parse(ServerEndpoint, Endpoint)) { AddError(FString::Printf(TEXT("GetLocalAdapterAddresses - Failed to parse endpoint '%s'"), *ServerEndpoint)); return; } // Actual test TArray<TSharedPtr<FInternetAddr>> Addresses; ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(Addresses); TArray<FString> AdapterAddresses = FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses(); for (int32 i = 0; i < AdapterAddresses.Num(); ++i) { FString Result = AdapterAddresses[i]; FString Expected = Addresses.IsValidIndex(i) ? Addresses[i]->ToString(false) : TEXT(""); TestEqual( TEXT("should match socket subsystem returned local adapter addresses"), Result, FString::Printf(TEXT("%s:%d"), *Expected, Endpoint.Port) ); } }); })
```

<a id="sym-906774"></a>

## END_DEFINE_SPEC::__anon402ce6db0102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportNetworkUtils.spec.cpp, строка 15 · function

```
END_DEFINE_SPEC::__anon402ce6db0102()
```

Лямбда AST · строки 15–37

```
14 Захват лямбды — [this]
16 Вызывает It(TEXT("should return the configured server name in settings if it's not empty, computer name otherwise"), [this]() { const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>(); const FString ServerName = Settings->GetServerName(); const FString ComputerName = FPlatformProcess::ComputerName(); AddInfo(FString::Printf(TEXT("Server Name Setting: %s"), *ServerName)); AddInfo(FString::Printf(TEXT("ComputerName: %s"), *ComputerName)); const FString Result = FStormSyncTransportNetworkUtils::GetServerName(); AddInfo(FString::Printf(TEXT("GetServerName() => %s"), *ComputerName)); if (ServerName.IsEmpty()) { TestEqual(TEXT("should return the computer name if server name settings is empty"), Result, ComputerName); } else { TestEqual(TEXT("should return the server name in settings if it's not empty"), Result, ServerName); } })
```

<a id="sym-906775"></a>

## END_DEFINE_SPEC::__anon402ce6db0102::__anon402ce6db0202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportNetworkUtils.spec.cpp, строка 17 · function

```
END_DEFINE_SPEC::__anon402ce6db0102::__anon402ce6db0202()
```

Лямбда AST · строки 17–36

```
16 Захват лямбды — [this]
18 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
19 Объявляет — const FString ServerName = Settings->GetServerName();
20 Объявляет — const FString ComputerName = FPlatformProcess::ComputerName();
22 Вызывает AddInfo(FString::Printf(TEXT("Server Name Setting: %s"), *ServerName))
23 Вызывает AddInfo(FString::Printf(TEXT("ComputerName: %s"), *ComputerName))
25 Объявляет — const FString Result = FStormSyncTransportNetworkUtils::GetServerName();
26 Вызывает AddInfo(FString::Printf(TEXT("GetServerName() => %s"), *ComputerName))
28 Если (ServerName.IsEmpty())
30   Вызывает TestEqual(TEXT("should return the computer name if server name settings is empty"), Result, ComputerName)
32 Иначе
34   Вызывает TestEqual(TEXT("should return the server name in settings if it's not empty"), Result, ServerName)
```

<a id="sym-906776"></a>

## END_DEFINE_SPEC::__anon402ce6db0302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportNetworkUtils.spec.cpp, строка 40 · function

```
END_DEFINE_SPEC::__anon402ce6db0302()
```

Лямбда AST · строки 40–53

```
39 Захват лямбды — [this]
41 Вызывает It(TEXT("Should return server endpoint settings"), [this]() { const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>(); const FString ServerEndpoint = Settings->GetServerEndpoint(); const FString Result = FStormSyncTransportNetworkUtils::GetTcpEndpointAddress(); TestEqual(TEXT("should return the server endpoint settings"), Result, ServerEndpoint); FIPv4Endpoint Endpoint; FIPv4Endpoint::Parse(ServerEndpoint, Endpoint); TestEqual(TEXT("should return the same as IPv4Endpoint parsed address"), Result, Endpoint.ToString()); })
```

<a id="sym-906777"></a>

## END_DEFINE_SPEC::__anon402ce6db0302::__anon402ce6db0402

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportNetworkUtils.spec.cpp, строка 42 · function

```
END_DEFINE_SPEC::__anon402ce6db0302::__anon402ce6db0402()
```

Лямбда AST · строки 42–52

```
41 Захват лямбды — [this]
43 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
44 Объявляет — const FString ServerEndpoint = Settings->GetServerEndpoint();
46 Объявляет — const FString Result = FStormSyncTransportNetworkUtils::GetTcpEndpointAddress();
47 Вызывает TestEqual(TEXT("should return the server endpoint settings"), Result, ServerEndpoint)
49 Объявляет — FIPv4Endpoint Endpoint;
50 Вызывает FIPv4Endpoint::Parse(ServerEndpoint, Endpoint)
51 Вызывает TestEqual(TEXT("should return the same as IPv4Endpoint parsed address"), Result, Endpoint.ToString())
```

<a id="sym-906778"></a>

## END_DEFINE_SPEC::__anon402ce6db0502

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportNetworkUtils.spec.cpp, строка 56 · function

```
END_DEFINE_SPEC::__anon402ce6db0502()
```

Лямбда AST · строки 56–87

```
55 Захват лямбды — [this]
57 Вызывает It(TEXT("should return the list of local adapter addresses as returned by the socket subsystem"), [this]() { // Get port as configured in project settings for server endpoint const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>(); const FString ServerEndpoint = Settings->GetServerEndpoint(); // Parse it so that we can get the port part FIPv4Endpoint Endpoint; if (!FIPv4Endpoint::Parse(ServerEndpoint, Endpoint)) { AddError(FString::Printf(TEXT("GetLocalAdapterAddresses - Failed to parse endpoint '%s'"), *ServerEndpoint)); return; } // Actual test TArray<TSharedPtr<FInternetAddr>> Addresses; ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(Addresses); TArray<FString> AdapterAddresses = FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses(); for (int32 i = 0; i < AdapterAddresses.Num(); ++i) { FString Result = AdapterAddresses[i]; FString Expected = Addresses.IsValidIndex(i) ? Addresses[i]->ToString(false) : TEXT(""); TestEqual( TEXT("should match socket subsystem returned local adapter addresses"), Result, FString::Printf(TEXT("%s:%d"), *Expected, Endpoint.Port) ); } })
```

<a id="sym-906779"></a>

## END_DEFINE_SPEC::__anon402ce6db0502::__anon402ce6db0602

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Tests/StormSyncTransportNetworkUtils.spec.cpp, строка 58 · function

```
END_DEFINE_SPEC::__anon402ce6db0502::__anon402ce6db0602()
```

Лямбда AST · строки 58–86

```
57 Захват лямбды — [this]
60 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
61 Объявляет — const FString ServerEndpoint = Settings->GetServerEndpoint();
64 Объявляет — FIPv4Endpoint Endpoint;
65 Если (!FIPv4Endpoint::Parse(ServerEndpoint, Endpoint))
67   Вызывает AddError(FString::Printf(TEXT("GetLocalAdapterAddresses - Failed to parse endpoint '%s'"), *ServerEndpoint))
68   Завершает вызов без значения
72 Объявляет — TArray<TSharedPtr<FInternetAddr>> Addresses;
73 Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(Addresses)
75 Объявляет — TArray<FString> AdapterAddresses = FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses();
76 Цикл — for (int32 i = 0; i < AdapterAddresses.Num(); ++i)
78   Объявляет — FString Result = AdapterAddresses[i];
79   Объявляет — FString Expected = Addresses.IsValidIndex(i) ? Addresses[i]->ToString(false) : TEXT("");
80   Вызывает TestEqual( TEXT("should match socket subsystem returned local adapter addresses"), Result, FString::Printf(TEXT("%s:%d"), *Expected, Endpoint.Port) )
```

<a id="sym-906780"></a>

## UE::StormSync::Transport::Private::GetServerEndpointParam

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Utils/StormSyncTransportCommandUtils.cpp, строка 9 · function

```
bool UE::StormSync::Transport::Private::GetServerEndpointParam(FString & OutEndpointValue,const FString & InDefaultHostName)
```

Границы Ctags · строки 9–50

```
11 Объявляет — FString ServerEndpoint;
12 Если (!FParse::Value(FCommandLine::Get(), ServerEndpointFlag, ServerEndpoint))
14   Возвращает false
17 Объявляет — FString Host;
18 Объявляет — FString Port;
19 Если (!ServerEndpoint.Split(TEXT(":"), &Host, &Port, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
21   Если (!ServerEndpoint.IsNumeric())
23     Возвращает false
27   Объявляет — uint16 ServerPort;
28   Если (FParse::Value(FCommandLine::Get(), ServerEndpointFlag, ServerPort))
30     Объявляет — const FString DefaultHostname = !InDefaultHostName.IsEmpty() ? InDefaultHostName : GetDefault<UStormSyncTransportSettings>()->GetTcpServerAddress();
31     Записывает в OutEndpointValue значение FString::Printf(TEXT("%s:%d"), *DefaultHostname, ServerPort)
32     Возвращает true
36 Вызывает Host.TrimStartAndEndInline()
37 Вызывает Port.TrimStartAndEndInline()
38 Если (Host.IsEmpty() || Port.IsEmpty())
40   Возвращает false
43 Если (!Port.IsNumeric())
45   Возвращает false
48 Записывает в OutEndpointValue значение FString::Printf(TEXT("%s:%s"), *Host, *Port)
49 Возвращает true
```

<a id="sym-906781"></a>

## UE::StormSync::Transport::Private::IsServerAutoStartDisabled

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Private/Utils/StormSyncTransportCommandUtils.cpp, строка 52 · function

```
bool UE::StormSync::Transport::Private::IsServerAutoStartDisabled()
```

Границы Ctags · строки 52–55

```
54 Возвращает FParse::Param(FCommandLine::Get(), NoServerAutoStartFlag)
```

<a id="sym-906782"></a>

## IStormSyncTransportLocalEndpoint::~IStormSyncTransportLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/IStormSyncTransportLocalEndpoint.h, строка 16 · prototype

```
IStormSyncTransportLocalEndpoint::~IStormSyncTransportLocalEndpoint()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906783"></a>

## IStormSyncTransportLocalEndpoint::IsRunning

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/IStormSyncTransportLocalEndpoint.h, строка 19 · prototype

```
bool IStormSyncTransportLocalEndpoint::IsRunning() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906784"></a>

## IStormSyncTransportLocalEndpoint::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/IStormSyncTransportLocalEndpoint.h, строка 22 · prototype

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> IStormSyncTransportLocalEndpoint::GetMessageEndpoint() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906785"></a>

## IStormSyncTransportMessageService::~IStormSyncTransportMessageService

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/IStormSyncTransportMessageService.h, строка 18 · prototype

```
IStormSyncTransportMessageService::~IStormSyncTransportMessageService()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906786"></a>

## IStormSyncTransportMessageService::InitializeMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/IStormSyncTransportMessageService.h, строка 21 · prototype

```
void IStormSyncTransportMessageService::InitializeMessageEndpoint(FMessageEndpointBuilder & InEndpointBuilder)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-906787"></a>

## FStormSyncTransportHeartbeatMessage::FStormSyncTransportHeartbeatMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 21 · prototype

```
FStormSyncTransportHeartbeatMessage::FStormSyncTransportHeartbeatMessage()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906788"></a>

## FStormSyncConnectionInfo::FStormSyncConnectionInfo

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 67 · prototype

```
FStormSyncConnectionInfo::FStormSyncConnectionInfo()
```

[Разбор связанной реализации](symbols-0907.md#sym-906725)

Комментарий исходника

```
Default constructor
```

<a id="sym-906789"></a>

## FStormSyncConnectionInfo::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 70 · prototype

```
FString FStormSyncConnectionInfo::ToString() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906726)

Комментарий исходника

```
Returns debug string for this message
```

<a id="sym-906790"></a>

## FStormSyncConnectionInfo::GetBasename

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 73 · prototype

```
FString FStormSyncConnectionInfo::GetBasename(const FString & InPath)
```

[Разбор связанной реализации](symbols-0907.md#sym-906727)

Комментарий исходника

```
Internal helper to return the last portion of a path, similar to the Unix basename command. Trailing directory separators are ignored
```

<a id="sym-906791"></a>

## FStormSyncTransportSyncRequest::FStormSyncTransportSyncRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 119 · prototype

```
FStormSyncTransportSyncRequest::FStormSyncTransportSyncRequest()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906792"></a>

## FStormSyncTransportSyncRequest::FStormSyncTransportSyncRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 121 · function

```
FStormSyncTransportSyncRequest::FStormSyncTransportSyncRequest(const FGuid & InMessageId)
```

AST · строки 121–124

```
122 Инициализирует — : MessageId(InMessageId)
123 Пустое тело функции.
```

<a id="sym-906793"></a>

## FStormSyncTransportSyncRequest::FStormSyncTransportSyncRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 126 · function

```
FStormSyncTransportSyncRequest::FStormSyncTransportSyncRequest(const TArray<FName> & InPackageNames,const FStormSyncPackageDescriptor & InPackageDescriptor)
```

AST · строки 126–131

```
127 Инициализирует — : MessageId(FGuid::NewGuid()) , PackageNames( InPackageNames) , PackageDescriptor(InPackageDescriptor)
130 Пустое тело функции.
```

<a id="sym-906794"></a>

## FStormSyncTransportSyncRequest::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 133 · prototype

```
FString FStormSyncTransportSyncRequest::ToString() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906728)

<a id="sym-906795"></a>

## FStormSyncTransportPushRequest::FStormSyncTransportPushRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 150 · prototype

```
FStormSyncTransportPushRequest::FStormSyncTransportPushRequest()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906796"></a>

## FStormSyncTransportPushRequest::FStormSyncTransportPushRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 152 · function

```
FStormSyncTransportPushRequest::FStormSyncTransportPushRequest(const TArray<FName> & InPackageNames,const FStormSyncPackageDescriptor & InPackageDescriptor)
```

AST · строки 152–155

```
153 Инициализирует — : FStormSyncTransportSyncRequest(InPackageNames, InPackageDescriptor)
154 Пустое тело функции.
```

<a id="sym-906797"></a>

## FStormSyncTransportPullRequest::FStormSyncTransportPullRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 186 · prototype

```
FStormSyncTransportPullRequest::FStormSyncTransportPullRequest()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906798"></a>

## FStormSyncTransportPullRequest::FStormSyncTransportPullRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 188 · function

```
FStormSyncTransportPullRequest::FStormSyncTransportPullRequest(const TArray<FName> & InPackageNames,const FStormSyncPackageDescriptor & InPackageDescriptor)
```

AST · строки 188–191

```
189 Инициализирует — : FStormSyncTransportSyncRequest(InPackageNames, InPackageDescriptor)
190 Пустое тело функции.
```

<a id="sym-906799"></a>

## FStormSyncTransportSyncResponse::FStormSyncTransportSyncResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 263 · prototype

```
FStormSyncTransportSyncResponse::FStormSyncTransportSyncResponse()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906800"></a>

## FStormSyncTransportSyncResponse::FStormSyncTransportSyncResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 265 · function

```
FStormSyncTransportSyncResponse::FStormSyncTransportSyncResponse(const FGuid & InMessageId)
```

AST · строки 265–268

```
266 Инициализирует — : FStormSyncTransportSyncRequest(InMessageId)
267 Пустое тело функции.
```

<a id="sym-906801"></a>

## FStormSyncTransportSyncResponse::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 270 · prototype

```
FString FStormSyncTransportSyncResponse::ToString() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906729)

<a id="sym-906802"></a>

## FStormSyncTransportPushResponse::FStormSyncTransportPushResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 282 · prototype

```
FStormSyncTransportPushResponse::FStormSyncTransportPushResponse()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906803"></a>

## FStormSyncTransportPushResponse::FStormSyncTransportPushResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 284 · function

```
FStormSyncTransportPushResponse::FStormSyncTransportPushResponse(const FGuid & InMessageId)
```

AST · строки 284–287

```
285 Инициализирует — : FStormSyncTransportSyncResponse(InMessageId)
286 Пустое тело функции.
```

<a id="sym-906804"></a>

## FStormSyncTransportPullResponse::FStormSyncTransportPullResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 299 · prototype

```
FStormSyncTransportPullResponse::FStormSyncTransportPullResponse()
```

Явное объявление · строки 299–299

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906805"></a>

## FStormSyncTransportPullResponse::FStormSyncTransportPullResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 301 · function

```
FStormSyncTransportPullResponse::FStormSyncTransportPullResponse(const FGuid & InMessageId)
```

AST · строки 301–304

```
302 Инициализирует — : FStormSyncTransportSyncResponse(InMessageId)
303 Пустое тело функции.
```

<a id="sym-906806"></a>

## FStormSyncTransportPullResponse::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 306 · prototype

```
FString FStormSyncTransportPullResponse::ToString() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906730)

<a id="sym-906807"></a>

## FStormSyncTransportStatusRequest::FStormSyncTransportStatusRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 326 · prototype

```
FStormSyncTransportStatusRequest::FStormSyncTransportStatusRequest()
```

Явное объявление · строки 326–326

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906808"></a>

## FStormSyncTransportStatusRequest::FStormSyncTransportStatusRequest

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 328 · function

```
FStormSyncTransportStatusRequest::FStormSyncTransportStatusRequest(const TArray<FName> & InPackageNames,const TArray<FStormSyncFileDependency> & InFileDependencies)
```

AST · строки 328–333

```
329 Инициализирует — : MessageId(FGuid::NewGuid()) , PackageNames(InPackageNames) , Dependencies(InFileDependencies)
332 Пустое тело функции.
```

<a id="sym-906809"></a>

## FStormSyncTransportStatusRequest::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 335 · function

```
FString FStormSyncTransportStatusRequest::ToString() const
```

AST · строки 335–338

```
337 Возвращает FString::Printf(TEXT("PackageNames: %d, Dependencies: %d (RequestId: %s)"), PackageNames.Num(), Dependencies.Num(), *MessageId.ToString())
```

<a id="sym-906810"></a>

## FStormSyncTransportStatusResponse::FStormSyncTransportStatusResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 362 · prototype

```
FStormSyncTransportStatusResponse::FStormSyncTransportStatusResponse()
```

Явное объявление · строки 362–362

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906811"></a>

## FStormSyncTransportStatusResponse::FStormSyncTransportStatusResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 364 · function

```
FStormSyncTransportStatusResponse::FStormSyncTransportStatusResponse(const FGuid & InId)
```

AST · строки 364–367

```
365 Инициализирует — : StatusRequestId(InId)
366 Пустое тело функции.
```

<a id="sym-906812"></a>

## FStormSyncTransportStatusResponse::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 369 · function

```
FString FStormSyncTransportStatusResponse::ToString() const
```

AST · строки 369–372

```
371 Возвращает FString::Printf(TEXT("bNeedsSynchronization: %s, Modifiers: %d (RequestId: %s)"), bNeedsSynchronization ? TEXT("true") : TEXT("false"), Modifiers.Num(), *StatusRequestId.ToString())
```

<a id="sym-906813"></a>

## FStormSyncTransportPingMessage::FStormSyncTransportPingMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 406 · function

```
FStormSyncTransportPingMessage::FStormSyncTransportPingMessage()
```

AST · строки 406–411

```
407 Инициализирует — : Hostname(FPlatformProcess::ComputerName()), Username(FPlatformProcess::UserName()), ProjectName(FApp::GetProjectName())
410 Пустое тело функции.
```

<a id="sym-906814"></a>

## FStormSyncTransportPingMessage::FStormSyncTransportPingMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 413 · function

```
FStormSyncTransportPingMessage::FStormSyncTransportPingMessage(const FString & Hostname,const FString & Username)
```

AST · строки 413–418

```
414 Инициализирует — : Hostname(Hostname), Username(Username), ProjectName(FApp::GetProjectName())
417 Пустое тело функции.
```

<a id="sym-906815"></a>

## FStormSyncTransportPingMessage::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 420 · prototype

```
FString FStormSyncTransportPingMessage::ToString() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906731)

<a id="sym-906816"></a>

## FStormSyncTransportPongMessage::FStormSyncTransportPongMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 430 · prototype

```
FStormSyncTransportPongMessage::FStormSyncTransportPongMessage()
```

Явное объявление · строки 430–430

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906817"></a>

## FStormSyncTransportPongMessage::FStormSyncTransportPongMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportMessages.h, строка 432 · function

```
FStormSyncTransportPongMessage::FStormSyncTransportPongMessage(const FString & Hostname,const FString & Username)
```

AST · строки 432–435

```
433 Инициализирует — : FStormSyncTransportPingMessage(Hostname, Username)
434 Пустое тело функции.
```

<a id="sym-906818"></a>

## FStormSyncTransportNetworkUtils::GetServerName

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportNetworkUtils.h, строка 19 · prototype

```
FString FStormSyncTransportNetworkUtils::GetServerName()
```

[Разбор связанной реализации](symbols-0907.md#sym-906733)

Комментарий исходника

```
Returns either the configured Server Name in settings, or falls back to platform computer name
```

<a id="sym-906819"></a>

## FStormSyncTransportNetworkUtils::GetTcpEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportNetworkUtils.h, строка 22 · prototype

```
FString FStormSyncTransportNetworkUtils::GetTcpEndpointAddress()
```

[Разбор связанной реализации](symbols-0907.md#sym-906734)

Комментарий исходника

```
Parses and return configured server endpoint in settings, or an empty string if setting is invalid
```

<a id="sym-906820"></a>

## FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportNetworkUtils.h, строка 28 · prototype

```
TArray<FString> FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses()
```

[Разбор связанной реализации](symbols-0907.md#sym-906735)

Комментарий исходника

```
Returns the list of local adapter addresses as returned by the socket subsystem, with current port from server
endpoint appended to the address list.
```

<a id="sym-906821"></a>

## FStormSyncTransportNetworkUtils::GetCurrentTcpServerEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportNetworkUtils.h, строка 34 · prototype

```
FString FStormSyncTransportNetworkUtils::GetCurrentTcpServerEndpointAddress()
```

[Разбор связанной реализации](symbols-0907.md#sym-906737)

Комментарий исходника

```
Returns the current tcp server endpoint address (ip:port).
@remark This is potentially different from the configured endpoint address in case of port collisions, it may be on a different one.
```

<a id="sym-906822"></a>

## FStormSyncTransportNetworkUtils::GetServerEndpointMessageAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportNetworkUtils.h, строка 37 · prototype

```
FString FStormSyncTransportNetworkUtils::GetServerEndpointMessageAddress()
```

[Разбор связанной реализации](symbols-0907.md#sym-906738)

Комментарий исходника

```
Returns the current message bus server endpoint address.
```

<a id="sym-906823"></a>

## FStormSyncTransportNetworkUtils::GetClientEndpointMessageAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportNetworkUtils.h, строка 40 · prototype

```
FString FStormSyncTransportNetworkUtils::GetClientEndpointMessageAddress()
```

[Разбор связанной реализации](symbols-0907.md#sym-906739)

Комментарий исходника

```
Returns the current message bus client endpoint address.
```

<a id="sym-906824"></a>

## UStormSyncTransportSettings::UStormSyncTransportSettings

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 24 · prototype

```
UStormSyncTransportSettings::UStormSyncTransportSettings()
```

[Разбор связанной реализации](symbols-0907.md#sym-906740)

<a id="sym-906825"></a>

## UStormSyncTransportSettings::Get

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 26 · prototype

```
const UStormSyncTransportSettings & UStormSyncTransportSettings::Get()
```

[Разбор связанной реализации](symbols-0907.md#sym-906741)

<a id="sym-906826"></a>

## UStormSyncTransportSettings::OpenEditorSettingsWindow

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 30 · prototype

```
void UStormSyncTransportSettings::OpenEditorSettingsWindow() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906742)

Комментарий исходника

```
Helper to bring focus on transport settings in editor
```

<a id="sym-906827"></a>

## UStormSyncTransportSettings::GetServerEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 40 · prototype

```
FString UStormSyncTransportSettings::GetServerEndpoint() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906743)

Комментарий исходника

```
Gets the listen endpoint endpoint to listen to when starting off the tcp socket server listener.

The format is IP_ADDRESS:PORT_NUMBER.

0.0.0.0 will bind to the default network adapter on Windows, and all available network adapters on other operating systems.
```

<a id="sym-906828"></a>

## UStormSyncTransportSettings::GetTcpServerAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 43 · prototype

```
FString UStormSyncTransportSettings::GetTcpServerAddress() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906744)

Комментарий исходника

```
Returns the hostname tcp server is configured to run on
```

<a id="sym-906829"></a>

## UStormSyncTransportSettings::GetTcpServerPort

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 46 · prototype

```
uint16 UStormSyncTransportSettings::GetTcpServerPort() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906745)

Комментарий исходника

```
Returns the port tcp server is configured to run on
```

<a id="sym-906830"></a>

## UStormSyncTransportSettings::GetTcpServerPortMaxOffset

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 51 · function

```
uint16 UStormSyncTransportSettings::GetTcpServerPortMaxOffset() const
```

AST · строки 51–51

```
51 Возвращает TcpServerPortMaxOffset
```

<a id="sym-906831"></a>

## UStormSyncTransportSettings::GetInactiveTimeoutSeconds

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 54 · prototype

```
uint32 UStormSyncTransportSettings::GetInactiveTimeoutSeconds() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906746)

Комментарий исходника

```
Returns inactive timeout period. The amount of time in seconds to consider a client to be inactive
```

<a id="sym-906832"></a>

## UStormSyncTransportSettings::IsTcpDryRun

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 57 · prototype

```
bool UStormSyncTransportSettings::IsTcpDryRun() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906747)

Комментарий исходника

```
Returns true if we are in debug mode dry mode and shouldn't extract incoming buffer to local project
```

<a id="sym-906833"></a>

## UStormSyncTransportSettings::GetConnectionRetryDelay

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 60 · prototype

```
uint32 UStormSyncTransportSettings::GetConnectionRetryDelay() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906748)

Комментарий исходника

```
Returns connection delay
```

<a id="sym-906834"></a>

## UStormSyncTransportSettings::HasConnectionRetryDelay

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 63 · prototype

```
bool UStormSyncTransportSettings::HasConnectionRetryDelay() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906749)

Комментарий исходника

```
Returns connection delay
```

<a id="sym-906835"></a>

## UStormSyncTransportSettings::GetServerName

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 66 · prototype

```
FString UStormSyncTransportSettings::GetServerName() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906750)

Комментарий исходника

```
Returns user friendly name to describe this server on the network (defaults to hostname if left to empty)
```

<a id="sym-906836"></a>

## UStormSyncTransportSettings::IsAutoStartServer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 69 · prototype

```
bool UStormSyncTransportSettings::IsAutoStartServer() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906751)

Комментарий исходника

```
Whether we should start the server endpoint on startup
```

<a id="sym-906837"></a>

## UStormSyncTransportSettings::GetMessageBusHeartbeatPeriod

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 72 · prototype

```
float UStormSyncTransportSettings::GetMessageBusHeartbeatPeriod() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906752)

Комментарий исходника

```
Returns message bus heartbeat frequency in seconds
```

<a id="sym-906838"></a>

## UStormSyncTransportSettings::GetDiscoveryManagerTickInterval

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 75 · prototype

```
float UStormSyncTransportSettings::GetDiscoveryManagerTickInterval() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906754)

Комментарий исходника

```
Returns message bus heartbeat frequency in seconds, tick interval for the discovery manager to check for heartbeats timeouts
```

<a id="sym-906839"></a>

## UStormSyncTransportSettings::GetMessageBusHeartbeatTimeout

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 78 · prototype

```
double UStormSyncTransportSettings::GetMessageBusHeartbeatTimeout() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906753)

Комментарий исходника

```
Returns message bus heartbeat timeout in seconds, to determine when a connected device becomes unresponsive
```

<a id="sym-906840"></a>

## UStormSyncTransportSettings::GetMessageBusTimeBeforeRemovingInactiveSource

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 81 · prototype

```
double UStormSyncTransportSettings::GetMessageBusTimeBeforeRemovingInactiveSource() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906755)

Комментарий исходника

```
Returns message bus inactive timeout in seconds, to determine when a connected device is considered disconnected
```

<a id="sym-906841"></a>

## UStormSyncTransportSettings::IsDiscoveryPeriodicPublishEnabled

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 84 · prototype

```
bool UStormSyncTransportSettings::IsDiscoveryPeriodicPublishEnabled() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906756)

Комментарий исходника

```
Returns whether discovery manager should send a connect message at a regular interval (broadcast / publish)
```

<a id="sym-906842"></a>

## UStormSyncTransportSettings::ShouldShowImportWizard

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 87 · prototype

```
bool UStormSyncTransportSettings::ShouldShowImportWizard() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906757)

Комментарий исходника

```
Returns true if we are in debug mode dry mode and shouldn't extract incoming buffer to local project
```

<a id="sym-906843"></a>

## UStormSyncTransportSettings::GetUdpMessagingUnicastEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportSettings.h, строка 195 · prototype

```
bool UStormSyncTransportSettings::GetUdpMessagingUnicastEndpoint(FString & OutUnicastHostname,FString & OutUnicastPort) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906758)

Комментарий исходника

```
Internal helper to return the value of UdpMessagingSettings UnicastEndpoint
```

<a id="sym-906844"></a>

## FStormSyncTransportTcpPacket::FStormSyncTransportTcpPacket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportTcpPackets.h, строка 24 · function

```
FStormSyncTransportTcpPacket::FStormSyncTransportTcpPacket()
```

AST · строки 24–27

```
25 Инициализирует — : HostName(FPlatformProcess::ComputerName())
26 Пустое тело функции.
```

<a id="sym-906845"></a>

## FStormSyncTransportTcpStatePacket::FStormSyncTransportTcpStatePacket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportTcpPackets.h, строка 36 · function

```
FStormSyncTransportTcpStatePacket::FStormSyncTransportTcpStatePacket()
```

AST · строки 36–40

```
37 Инициализирует — : FStormSyncTransportTcpPacket()
39 Записывает в Command значение TEXT("state")
```

<a id="sym-906846"></a>

## FStormSyncTransportTcpSizePacket::FStormSyncTransportTcpSizePacket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportTcpPackets.h, строка 53 · prototype

```
FStormSyncTransportTcpSizePacket::FStormSyncTransportTcpSizePacket()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906847"></a>

## FStormSyncTransportTcpSizePacket::FStormSyncTransportTcpSizePacket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportTcpPackets.h, строка 55 · function

```
FStormSyncTransportTcpSizePacket::FStormSyncTransportTcpSizePacket(const uint32 InReceivedBytes)
```

AST · строки 55–60

```
56 Инициализирует — : FStormSyncTransportTcpPacket() , ReceivedBytes(InReceivedBytes)
59 Записывает в Command значение TEXT("size")
```

<a id="sym-906848"></a>

## FStormSyncTransportTcpTransferCompletePacket::FStormSyncTransportTcpTransferCompletePacket

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/StormSyncTransportTcpPackets.h, строка 69 · function

```
FStormSyncTransportTcpTransferCompletePacket::FStormSyncTransportTcpTransferCompletePacket()
```

AST · строки 69–73

```
70 Инициализирует — : FStormSyncTransportTcpPacket()
72 Записывает в Command значение TEXT("transfer_complete")
```

<a id="sym-906849"></a>

## UE::StormSync::Transport::Private::GetServerEndpointParam

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/Utils/StormSyncTransportCommandUtils.h, строка 21 · prototype

```
bool UE::StormSync::Transport::Private::GetServerEndpointParam(FString & OutEndpointValue,const FString & InDefaultHostName=FString ())
```

[Разбор связанной реализации](symbols-0907.md#sym-906780)

Комментарий исходника

```
Returns value of command line -StormSyncServerEndpoint=hostname:1234 flag.

Port value must be a valid digit. If "hostname" is omitted then the value of UStormSyncTransportSettings::TcpServerAddress
is used from project settings with whatever Port value was given via command line (eg. 0.0.0.0:1234)

OutEndpointValue will be updated only if the parsing was successful.
```

<a id="sym-906850"></a>

## UE::StormSync::Transport::Private::IsServerAutoStartDisabled

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/Public/Utils/StormSyncTransportCommandUtils.h, строка 24 · prototype

```
bool UE::StormSync::Transport::Private::IsServerAutoStartDisabled()
```

[Разбор связанной реализации](symbols-0907.md#sym-906781)

Комментарий исходника

```
Returns whether command line has either -StormSyncServerAutoStart or a valid -StormSyncServerEndpoint=<Port>
```

<a id="sym-906851"></a>

## FStormSyncDiscoveryManager::FStormSyncDiscoveryManager

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 15 · function

```
FStormSyncDiscoveryManager::FStormSyncDiscoveryManager(double InHeartbeatTimeout,double InInactiveSourceTimeout,float InTickInterval,bool bInEnableDiscoveryPeriodicPublish)
```

AST · строки 15–38

```
16 Инициализирует — : bRunning(true) , Thread(nullptr) , DefaultHeartbeatTimeout(InHeartbeatTimeout) , DefaultDeadSourceTimeout(InInactiveSourceTimeout) , DefaultTickInterval(InTickInterval) , bEnableDiscoveryPeriodicPublish(bInEnableDiscoveryPeriodicPublish)
23 Записывает в MessageEndpoint значение FMessageEndpoint::Builder(TEXT("StormSyncMessageHeartbeatManager (StormSyncDiscoveryManager)")) .ReceivingOnThread(ENamedThreads::GameThread) .Handling<FStormSyncTransportConnectMessage>(this, &FStormSyncDiscoveryManager::HandleConnectMessage) .Handling<FStormSyncTransportHeartbeatMessage>(this, &FStormSyncDiscoveryManager::HandleHeartbeatMessage) .Handling<FStormSyncTransportWakeupRequest>(this, &FStormSyncDiscoveryManager::HandleWakeupMessage)
29 Записывает в bRunning значение MessageEndpoint.IsValid()
30 Если (bRunning)
32   Вызывает UE_LOGF(LogStormSyncServer, Display, "FStormSyncDiscoveryManager::FStormSyncDiscoveryManager - Subscribe to messages")
33   Вызывает MessageEndpoint->Subscribe<FStormSyncTransportConnectMessage>()
35   Вызывает UE_LOGF(LogStormSyncServer, Display, "FStormSyncDiscoveryManager::FStormSyncDiscoveryManager - Start Thread")
36   Записывает в Thread значение FRunnableThread::Create(this, TEXT("StormSyncDiscoveryManager"))
```

<a id="sym-906852"></a>

## FStormSyncDiscoveryManager::~FStormSyncDiscoveryManager

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 40 · function

```
FStormSyncDiscoveryManager::~FStormSyncDiscoveryManager()
```

AST · строки 40–60

```
43 Объявляет — FScopeLock Lock(&ConnectionLastActiveSection);
46 Если (MessageEndpoint)
48   Вызывает MessageEndpoint->Disable()
49   Вызывает MessageEndpoint.Reset()
53 Записывает в bRunning значение false
55 Если (Thread)
57   Вызывает Thread->Kill(true)
58   Записывает в Thread значение nullptr
```

<a id="sym-906853"></a>

## FStormSyncDiscoveryManager::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 62 · function

```
uint32 FStormSyncDiscoveryManager::Run()
```

AST · строки 62–143

```
64 Цикл с условием — while (bRunning)
66   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
68   Объявляет — TArray<FStormSyncDelegateItem> DelegateQueue;
70   Объявляет — FScopeLock Lock(&ConnectionLastActiveSection);
73   Объявляет — TArray<FMessageAddress> DisconnectedAddresses;
74   Перебор — for (TPair<FMessageAddress, FStormSyncConnectedMessageBusAddress>& Entry : ConnectedAddresses)
76     Объявляет — FMessageAddress MessageAddress = Entry.Key;
77     Объявляет — FStormSyncConnectedMessageBusAddress& ConnectedAddress = Entry.Value;
78     Объявляет — const FString MessageAddressUID = MessageAddress.ToString();
80     Объявляет — const bool bPrevState = ConnectedAddress.bIsValid;
82     Объявляет — const double ElapsedTime = CurrentTime - ConnectedAddress.LastActivityTime;
83     Объявляет — const bool bIsValid = ElapsedTime < DefaultHeartbeatTimeout;
85     Если (bPrevState != bIsValid)
88       Вызывает DelegateQueue.Add(FStormSyncDelegateItem( FStormSyncDelegateItem::StateChange, MessageAddress, bIsValid ? EStormSyncConnectedDeviceState::State_Active : EStormSyncConnectedDeviceState::State_Unresponsive ))
96     Записывает в ConnectedAddress.bIsValid значение bIsValid
99     Если (!bIsValid)
102       Если (ElapsedTime > DefaultDeadSourceTimeout)
104         Вызывает DisconnectedAddresses.Add(MessageAddress)
110   Перебор — for (FMessageAddress MessageAddress : DisconnectedAddresses)
112     Вызывает UE_LOGF(LogStormSyncServer, Display, "FStormSyncDiscoveryManager::Run - %ls became invalid", *MessageAddress.ToString())
115     Объявляет — FStormSyncHeartbeatEmitter& HeartbeatEmitter = IStormSyncTransportServerModule::Get().GetHeartbeatEmitter();
116     Вызывает HeartbeatEmitter.StopHeartbeat(MessageAddress, MessageEndpoint)
119     Объявляет — FStormSyncDelegateItem Item = FStormSyncDelegateItem(FStormSyncDelegateItem::Disconnection, MessageAddress, EStormSyncConnectedDeviceState::State_Disconnected);
120     Вызывает DelegateQueue.Add(Item)
123     Вызывает ConnectedAddresses.Remove(MessageAddress)
128   Вызывает BroadcastCoreDelegatesFromQueue(DelegateQueue)
131   Если (bEnableDiscoveryPeriodicPublish)
133     Объявляет — const double ElapsedTime = CurrentTime - LastPublishTime;
134     Если (ElapsedTime > DefaultDeadSourceTimeout)
136       Вызывает PublishConnectMessage()
140   Вызывает FPlatformProcess::Sleep(FMath::Max<float>(0.1f, DefaultTickInterval))
142 Возвращает 0
```

<a id="sym-906854"></a>

## FStormSyncDiscoveryManager::Stop

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 145 · function

```
void FStormSyncDiscoveryManager::Stop()
```

Выполняет присваивание bRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–148

```
147 Записывает в bRunning значение false
```

<a id="sym-906855"></a>

## FStormSyncDiscoveryManager::PublishConnectMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 150 · function

```
void FStormSyncDiscoveryManager::PublishConnectMessage()
```

AST · строки 150–168

```
152 Если (!MessageEndpoint.IsValid())
154   Вызывает UE_LOGF(LogStormSyncServer, Error, "FStormSyncDiscoveryManager::PublishConnectMessage - Unable to send Connect Message cause Message Endpoint is invalid")
155   Завершает вызов без значения
158 Вызывает UE_LOGF(LogStormSyncServer, VeryVerbose, "FStormSyncTransportClientModule::PublishConnectMessage - Publish Connect Message ...")
159 Объявляет — TUniquePtr<FStormSyncTransportConnectMessage> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportConnectMessage>());
160 Если (Message.IsValid())
162   Записывает в Message->StormSyncServerAddressId значение FStormSyncTransportNetworkUtils::GetServerEndpointMessageAddress()
163   Записывает в Message->StormSyncClientAddressId значение FStormSyncTransportNetworkUtils::GetClientEndpointMessageAddress()
165   Записывает в LastPublishTime значение FPlatformTime::Seconds()
166   Вызывает MessageEndpoint->Publish(Message.Release())
```

<a id="sym-906856"></a>

## FStormSyncDiscoveryManager::SendWakeUp

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 170 · function

```
void FStormSyncDiscoveryManager::SendWakeUp()
```

AST · строки 170–188

```
172 Если (!MessageEndpoint.IsValid())
174   Вызывает UE_LOGF(LogStormSyncServer, Error, "FStormSyncDiscoveryManager::SendWakeUp - Unable to send Connect Message cause Message Endpoint is invalid")
175   Завершает вызов без значения
178 Вызывает UE_LOGF(LogStormSyncServer, VeryVerbose, "FStormSyncTransportClientModule::SendWakeUp - Sending Wakeup Request to all connections.")
179 Объявляет — FStormSyncTransportWakeupRequest* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportWakeupRequest>();
181 Объявляет — TArray<FMessageAddress> Connections;
183 Объявляет — FScopeLock ConnectionTimeLock(&ConnectionLastActiveSection);
184 Вызывает ConnectedAddresses.GetKeys(Connections)
187 Вызывает MessageEndpoint->Send(Message, Connections)
```

<a id="sym-906857"></a>

## FStormSyncDiscoveryManager::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 190 · function

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FStormSyncDiscoveryManager::GetMessageEndpoint() const
```

AST · строки 190–193

```
192 Возвращает MessageEndpoint
```

<a id="sym-906858"></a>

## FStormSyncDiscoveryManager::BroadcastCoreDelegatesFromQueue

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 195 · function

```
void FStormSyncDiscoveryManager::BroadcastCoreDelegatesFromQueue(const TArray<FStormSyncDelegateItem> & InDelegateQueue)
```

AST · строки 195–210

```
197 Перебор — for (const FStormSyncDelegateItem& DelegateItem : InDelegateQueue)
199   Если (DelegateItem.DelegateType == FStormSyncDelegateItem::EDelegateType::StateChange)
202     Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryStateChange.Broadcast(DelegateItem.Address.ToString(), DelegateItem.State)
204   Иначе
204     Если (DelegateItem.DelegateType == FStormSyncDelegateItem::EDelegateType::Disconnection)
207       Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryDisconnection.Broadcast(DelegateItem.Address.ToString())
```

<a id="sym-906859"></a>

## FStormSyncDiscoveryManager::HandleConnectMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 212 · function

```
void FStormSyncDiscoveryManager::HandleConnectMessage(const FStormSyncTransportConnectMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

AST · строки 212–256

```
214 Объявляет — const FMessageAddress SenderMessageAddress = MessageContext->GetSender();
215 Вызывает UE_LOGF(LogStormSyncServer, VeryVerbose, "FStormSyncDiscoveryManager::HandleConnectMessage - Received connect Message from %ls: %ls", *SenderMessageAddress.ToString(), *InMessage.ToString())
217 Объявляет — const FMessageAddress MessageEndpointAddress = MessageEndpoint->GetAddress();
219 Вызывает UE_LOGF(LogStormSyncServer, VeryVerbose, "FStormSyncDiscoveryManager::HandleConnectMessage - SenderMessageAddress: %ls, MessageEndpointAddress: %ls (Same: %ls)", *SenderMessageAddress.ToString(), *MessageEndpointAddress.ToString(), SenderMessageAddress == MessageEndpointAddress ? TEXT("true") : TEXT("false"))
221 Если (SenderMessageAddress != MessageEndpointAddress)
223   Если (!IsConnectionRegistered(SenderMessageAddress))
226     Вызывает RegisterConnection(SenderMessageAddress, !InMessage.StormSyncServerAddressId.IsEmpty())
229   Объявляет — bool bNotifyConnectionInfo = false;
231   Объявляет — FScopeLock ConnectionTimeLock(&ConnectionLastActiveSection);
232   Если (FStormSyncConnectedMessageBusAddress* FoundConnection = ConnectedAddresses.Find(SenderMessageAddress))
234     Записывает в bNotifyConnectionInfo значение !FoundConnection->bReceivedConnectionInfo
235     Записывает в FoundConnection->bReceivedConnectionInfo значение true
239   Если (bNotifyConnectionInfo)
242     Объявляет — FStormSyncConnectedDevice ConnectedDevice;
243     Записывает в ConnectedDevice.State значение EStormSyncConnectedDeviceState::State_Active
244     Записывает в ConnectedDevice.MessageAddressId значение SenderMessageAddress.ToString()
245     Записывает в ConnectedDevice.bIsServerRunning значение !InMessage.StormSyncServerAddressId.IsEmpty()
246     Записывает в ConnectedDevice.StormSyncServerAddressId значение InMessage.StormSyncServerAddressId
247     Записывает в ConnectedDevice.StormSyncClientAddressId значение InMessage.StormSyncClientAddressId
248     Записывает в ConnectedDevice.HostName значение InMessage.HostName
249     Записывает в ConnectedDevice.ProjectName значение InMessage.ProjectName
250     Записывает в ConnectedDevice.ProjectDir значение InMessage.ProjectDir
251     Записывает в ConnectedDevice.InstanceType значение InMessage.InstanceType
253     Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryConnection.Broadcast(SenderMessageAddress.ToString(), ConnectedDevice)
```

<a id="sym-906860"></a>

## FStormSyncDiscoveryManager::HandleWakeupMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 258 · function

```
void FStormSyncDiscoveryManager::HandleWakeupMessage(const FStormSyncTransportWakeupRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

Передаёт управление FStormSyncCoreDelegates::OnServiceDiscoveryReceivedWakeup.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryReceivedWakeup.Broadcast()
```

<a id="sym-906861"></a>

## FStormSyncDiscoveryManager::RegisterConnection

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 263 · function

```
void FStormSyncDiscoveryManager::RegisterConnection(const FMessageAddress & InMessageAddress,bool bInIsServerRunning)
```

AST · строки 263–290

```
266 Объявляет — FScopeLock ConnectionTimeLock(&ConnectionLastActiveSection);
267 Вызывает check(ConnectedAddresses.Contains(InMessageAddress) == false)
269 Объявляет — FStormSyncConnectedMessageBusAddress ConnectedAddress;
270 Записывает в ConnectedAddress.bIsValid значение true
271 Записывает в ConnectedAddress.bIsServerRunning значение bInIsServerRunning
272 Записывает в ConnectedAddress.LastActivityTime значение FPlatformTime::Seconds()
274 Вызывает ConnectedAddresses.Add(InMessageAddress, ConnectedAddress)
278 Объявляет — FStormSyncHeartbeatEmitter& HeartbeatEmitter = IStormSyncTransportServerModule::Get().GetHeartbeatEmitter();
279 Вызывает HeartbeatEmitter.StartHeartbeat(InMessageAddress, MessageEndpoint)
282 Вызывает UE_LOGF(LogStormSyncServer, Display, "FStormSyncDiscoveryManager::HandleConnectMessage - Send Connect Message to %ls...", *InMessageAddress.ToString())
283 Объявляет — TUniquePtr<FStormSyncTransportConnectMessage> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportConnectMessage>());
284 Если (Message.IsValid())
286   Записывает в Message->StormSyncServerAddressId значение FStormSyncTransportNetworkUtils::GetServerEndpointMessageAddress()
287   Записывает в Message->StormSyncClientAddressId значение FStormSyncTransportNetworkUtils::GetClientEndpointMessageAddress()
288   Вызывает MessageEndpoint->Send(Message.Release(), InMessageAddress)
```

<a id="sym-906862"></a>

## FStormSyncDiscoveryManager::HandleHeartbeatMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 292 · function

```
void FStormSyncDiscoveryManager::HandleHeartbeatMessage(const FStormSyncTransportHeartbeatMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

AST · строки 292–316

```
294 Объявляет — const FMessageAddress MessageAddress = MessageContext->GetSender();
296 Вызывает UE_LOGF(LogStormSyncServer, VeryVerbose, "FStormSyncDiscoveryManager::HandleHeartbeatMessage - Received Heartbeat Message from %ls", *MessageAddress.ToString())
303 Если (!IsConnectionRegistered(MessageAddress))
305   Вызывает RegisterConnection(MessageAddress, InMessage.bIsServerRunning)
308 Вызывает UpdateConnectionLastActive(MessageAddress)
311 Если (UpdateServerStatus(MessageAddress, InMessage.bIsServerRunning))
314   Вызывает FStormSyncCoreDelegates::OnServiceDiscoveryServerStatusChange.Broadcast(MessageAddress.ToString(), InMessage.bIsServerRunning)
```

<a id="sym-906863"></a>

## FStormSyncDiscoveryManager::UpdateConnectionLastActive

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 318 · function

```
void FStormSyncDiscoveryManager::UpdateConnectionLastActive(const FMessageAddress & InAddress)
```

AST · строки 318–325

```
320 Объявляет — FScopeLock ConnectionTimeLock(&ConnectionLastActiveSection);
321 Если (FStormSyncConnectedMessageBusAddress* ConnectedMessageBusAddress = ConnectedAddresses.Find(InAddress))
323   Записывает в ConnectedMessageBusAddress->LastActivityTime значение FPlatformTime::Seconds()
```

<a id="sym-906864"></a>

## FStormSyncDiscoveryManager::UpdateServerStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.cpp, строка 327 · function

```
bool FStormSyncDiscoveryManager::UpdateServerStatus(const FMessageAddress & InAddress,const bool bIsServerRunning)
```

AST · строки 327–340

```
329 Объявляет — FScopeLock ConnectionTimeLock(&ConnectionLastActiveSection);
330 Если (FStormSyncConnectedMessageBusAddress* ConnectedMessageBusAddress = ConnectedAddresses.Find(InAddress))
333   Если (ConnectedMessageBusAddress->bIsServerRunning != bIsServerRunning)
335     Записывает в ConnectedMessageBusAddress->bIsServerRunning значение bIsServerRunning
336     Возвращает true
339 Возвращает false
```

<a id="sym-906865"></a>

## FStormSyncConnectedMessageBusAddress::FStormSyncConnectedMessageBusAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 30 · prototype

```
FStormSyncConnectedMessageBusAddress::FStormSyncConnectedMessageBusAddress()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-906866"></a>

## FStormSyncDelegateItem::FStormSyncDelegateItem

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 64 · function

```
FStormSyncDelegateItem::FStormSyncDelegateItem(const EDelegateType InDelegateType,const FMessageAddress & InAddress,const EStormSyncConnectedDeviceState InState)
```

AST · строки 64–69

```
65 Инициализирует — : DelegateType(InDelegateType) , Address(InAddress) , State(InState)
68 Пустое тело функции.
```

<a id="sym-906867"></a>

## FStormSyncDiscoveryManager::FStormSyncDiscoveryManager

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 76 · prototype

```
FStormSyncDiscoveryManager::FStormSyncDiscoveryManager(double InHeartbeatTimeout,double InInactiveSourceTimeout,float InTickInterval,bool bInEnableDiscoveryPeriodicPublish)
```

[Разбор связанной реализации](symbols-0907.md#sym-906851)

<a id="sym-906868"></a>

## FStormSyncDiscoveryManager::~FStormSyncDiscoveryManager

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 77 · prototype

```
FStormSyncDiscoveryManager::~FStormSyncDiscoveryManager()
```

[Разбор связанной реализации](symbols-0907.md#sym-906852)

<a id="sym-906869"></a>

## FStormSyncDiscoveryManager::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 80 · prototype

```
uint32 FStormSyncDiscoveryManager::Run()
```

[Разбор связанной реализации](symbols-0907.md#sym-906853)

Комментарий исходника

```
~ Begin FRunnable interface
```

<a id="sym-906870"></a>

## FStormSyncDiscoveryManager::Stop

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 81 · prototype

```
void FStormSyncDiscoveryManager::Stop()
```

[Разбор связанной реализации](symbols-0907.md#sym-906854)

<a id="sym-906871"></a>

## FStormSyncDiscoveryManager::PublishConnectMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 85 · prototype

```
void FStormSyncDiscoveryManager::PublishConnectMessage()
```

[Разбор связанной реализации](symbols-0907.md#sym-906855)

Комментарий исходника

```
Broadcasts / Publish a FStormSyncTransportConnectMessage over the network
```

<a id="sym-906872"></a>

## FStormSyncDiscoveryManager::SendWakeUp

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 87 · prototype

```
void FStormSyncDiscoveryManager::SendWakeUp()
```

[Разбор связанной реализации](symbols-0907.md#sym-906856)

<a id="sym-906873"></a>

## FStormSyncDiscoveryManager::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 90 · prototype

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FStormSyncDiscoveryManager::GetMessageEndpoint() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906857)

Комментарий исходника

```
Returns the underlying endpoint so that outside code could send message directly to it (w/o relying on publish)
```

<a id="sym-906874"></a>

## FStormSyncDiscoveryManager::BroadcastCoreDelegatesFromQueue

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 131 · prototype

```
void FStormSyncDiscoveryManager::BroadcastCoreDelegatesFromQueue(const TArray<FStormSyncDelegateItem> & InDelegateQueue)
```

[Разбор связанной реализации](symbols-0907.md#sym-906858)

Комментарий исходника

```
Goes through the delegate queue and broadcast appropriate core delegate to notify
outside code of any changes in service discovery.
```

<a id="sym-906875"></a>

## FStormSyncDiscoveryManager::HandleConnectMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 134 · prototype

```
void FStormSyncDiscoveryManager::HandleConnectMessage(const FStormSyncTransportConnectMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906859)

Комментарий исходника

```
Callback handler to receive FStormSyncTransportConnectMessage messages
```

<a id="sym-906876"></a>

## FStormSyncDiscoveryManager::HandleWakeupMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 136 · prototype

```
void FStormSyncDiscoveryManager::HandleWakeupMessage(const FStormSyncTransportWakeupRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906860)

<a id="sym-906877"></a>

## FStormSyncDiscoveryManager::IsConnectionRegistered

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 138 · function

```
bool FStormSyncDiscoveryManager::IsConnectionRegistered(const FMessageAddress & InMessageAddress)
```

AST · строки 138–142

```
140 Объявляет — FScopeLock ConnectionTimeLock(&ConnectionLastActiveSection);
141 Возвращает ConnectedAddresses.Contains(InMessageAddress)
```

<a id="sym-906878"></a>

## FStormSyncDiscoveryManager::RegisterConnection

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 150 · prototype

```
void FStormSyncDiscoveryManager::RegisterConnection(const FMessageAddress & InMessageAddress,bool bInIsServerRunning)
```

[Разбор связанной реализации](symbols-0907.md#sym-906861)

Комментарий исходника

```
Handles an incoming connect message by registering a new connection internally (adding to ConnectedAddresses), starting heartbeats for this recipient
and sending back a connect message to original sender.

You must ensure connection is not already registered before calling this method.
```

<a id="sym-906879"></a>

## FStormSyncDiscoveryManager::HandleHeartbeatMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 153 · prototype

```
void FStormSyncDiscoveryManager::HandleHeartbeatMessage(const FStormSyncTransportHeartbeatMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906862)

Комментарий исходника

```
Callback handler to receive FStormSyncTransportHeartbeatMessage messages
```

<a id="sym-906880"></a>

## FStormSyncDiscoveryManager::UpdateConnectionLastActive

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 156 · prototype

```
void FStormSyncDiscoveryManager::UpdateConnectionLastActive(const FMessageAddress & InAddress)
```

[Разбор связанной реализации](symbols-0907.md#sym-906863)

Комментарий исходника

```
ThreadSafe update of the last active time
```

<a id="sym-906881"></a>

## FStormSyncDiscoveryManager::UpdateServerStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncDiscoveryManager.h, строка 163 · prototype

```
bool FStormSyncDiscoveryManager::UpdateServerStatus(const FMessageAddress & InAddress,const bool bIsServerRunning)
```

[Разбор связанной реализации](symbols-0907.md#sym-906864)

Комментарий исходника

```
ThreadSafe update of the server status for remote address.

Returns whether server running state changed since last heartbeat, and whether server status change event should be broadcast.
```

<a id="sym-906882"></a>

## FStormSyncHeartbeatEmitter::FHeartbeatRecipient::operator ==

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncHeartbeatEmitter.cpp, строка 11 · function

```
bool FStormSyncHeartbeatEmitter::FHeartbeatRecipient::operator ==(const FHeartbeatRecipient & Other) const
```

Границы Ctags · строки 11–14

```
13 Возвращает Other.MessageEndpoint == MessageEndpoint && Other.ConnectionAddress == ConnectionAddress
```

<a id="sym-906883"></a>

## FStormSyncHeartbeatEmitter::FStormSyncHeartbeatEmitter

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncHeartbeatEmitter.cpp, строка 16 · function

```
FStormSyncHeartbeatEmitter::FStormSyncHeartbeatEmitter()
```

AST · строки 16–21

```
17 Инициализирует — : bIsRunning(false) , HeartbeatFrequencyInMs(FMath::Max(0.1f, GetDefault<UStormSyncTransportSettings>()->GetMessageBusHeartbeatPeriod()) * 1000.0f) , HeartbeatEvent(nullptr)
20 Пустое тело функции.
```

<a id="sym-906884"></a>

## FStormSyncHeartbeatEmitter::StartHeartbeat

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncHeartbeatEmitter.cpp, строка 23 · function

```
void FStormSyncHeartbeatEmitter::StartHeartbeat(const FMessageAddress & RecipientAddress,const TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> & MessageEndpoint)
```

AST · строки 23–37

```
25 Вызывает UE_LOGF(LogStormSyncServer, Verbose, "Start Heartbeat for %ls", *RecipientAddress.ToString())
27 Если (!bIsRunning)
29   Записывает в bIsRunning значение true
30   Записывает в HeartbeatEvent значение FGenericPlatformProcess::GetSynchEventFromPool()
31   Вызывает check(HeartbeatEvent)
32   Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("StormSyncHeartbeatEmitter")))
35 Объявляет — FScopeLock Lock(&CriticalSection);
36 Вызывает HeartbeatRecipients.Add({ MessageEndpoint, RecipientAddress })
```

<a id="sym-906885"></a>

## FStormSyncHeartbeatEmitter::StopHeartbeat

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncHeartbeatEmitter.cpp, строка 39 · function

```
void FStormSyncHeartbeatEmitter::StopHeartbeat(const FMessageAddress & RecipientAddress,const TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> & MessageEndpoint)
```

AST · строки 39–43

```
41 Объявляет — FScopeLock Lock(&CriticalSection);
42 Вызывает HeartbeatRecipients.Remove({ MessageEndpoint, RecipientAddress })
```

<a id="sym-906886"></a>

## FStormSyncHeartbeatEmitter::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncHeartbeatEmitter.cpp, строка 45 · function

```
uint32 FStormSyncHeartbeatEmitter::Run()
```

AST · строки 45–78

```
47 Цикл с условием — while (bIsRunning)
49   Вызывает check(HeartbeatEvent)
50   Вызывает HeartbeatEvent->Wait(HeartbeatFrequencyInMs)
52   Объявляет — FScopeLock Lock(&CriticalSection);
55   Если (bIsRunning)
57     Перебор — for (const FHeartbeatRecipient& Recipient : HeartbeatRecipients)
59       Если (const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = Recipient.MessageEndpoint.Pin())
61         Вызывает UE_LOGF(LogStormSyncServer, VeryVerbose, "Sending Heartbeat Message to %ls", *Recipient.ConnectionAddress.ToString())
62         Если (FStormSyncTransportHeartbeatMessage* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportHeartbeatMessage>())
64           Записывает в Message->bIsServerRunning значение false
65           Если (const IStormSyncTransportServerModule* ServerModule = FModuleManager::GetModulePtr<IStormSyncTransportServerModule>("StormSyncTransportServer"))
67             Записывает в Message->bIsServerRunning значение ServerModule->IsRunning()
70           Вызывает MessageEndpoint->Send(Message, Recipient.ConnectionAddress)
77 Возвращает 0
```

<a id="sym-906887"></a>

## FStormSyncHeartbeatEmitter::Exit

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncHeartbeatEmitter.cpp, строка 80 · function

```
void FStormSyncHeartbeatEmitter::Exit()
```

AST · строки 80–105

```
82 Если (!bIsRunning)
84   Завершает вызов без значения
87 Записывает в bIsRunning значение false
89 Объявляет — FScopeLock Lock(&CriticalSection);
90 Вызывает HeartbeatRecipients.Empty()
93 Если (HeartbeatEvent)
95   Вызывает HeartbeatEvent->Trigger()
98 Вызывает Thread->WaitForCompletion()
100 Если (HeartbeatEvent)
102   Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(HeartbeatEvent)
103   Записывает в HeartbeatEvent значение nullptr
```

<a id="sym-906888"></a>

## FStormSyncHeartbeatEmitter::FStormSyncHeartbeatEmitter

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncHeartbeatEmitter.h, строка 23 · prototype

```
FStormSyncHeartbeatEmitter::FStormSyncHeartbeatEmitter()
```

[Разбор связанной реализации](symbols-0907.md#sym-906883)

<a id="sym-906889"></a>

## FStormSyncHeartbeatEmitter::StartHeartbeat

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncHeartbeatEmitter.h, строка 30 · prototype

```
void FStormSyncHeartbeatEmitter::StartHeartbeat(const FMessageAddress & RecipientAddress,const TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> & MessageEndpoint)
```

[Разбор связанной реализации](symbols-0907.md#sym-906884)

Комментарий исходника

```
Start sending a heartbeat to the specified Recipient by using the given MessageEndpoint.
@note This will spawn a new thread when first called.
@note It is assumed that each source that sends out heartbeats has its own MessageEndpoint.
```

<a id="sym-906890"></a>

## FStormSyncHeartbeatEmitter::StopHeartbeat

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncHeartbeatEmitter.h, строка 35 · prototype

```
void FStormSyncHeartbeatEmitter::StopHeartbeat(const FMessageAddress & RecipientAddress,const TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> & MessageEndpoint)
```

[Разбор связанной реализации](symbols-0907.md#sym-906885)

Комментарий исходника

```
Stop sending a heartbeat to the specified Recipient.
```

<a id="sym-906891"></a>

## FStormSyncHeartbeatEmitter::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncHeartbeatEmitter.h, строка 38 · prototype

```
uint32 FStormSyncHeartbeatEmitter::Run()
```

[Разбор связанной реализации](symbols-0907.md#sym-906886)

Комментарий исходника

```
~ Begin FRunnable interface
```

<a id="sym-906892"></a>

## FStormSyncHeartbeatEmitter::Exit

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncHeartbeatEmitter.h, строка 39 · prototype

```
void FStormSyncHeartbeatEmitter::Exit()
```

[Разбор связанной реализации](symbols-0907.md#sym-906887)

<a id="sym-906893"></a>

## FStormSyncHeartbeatEmitter::FHeartbeatRecipient::operator ==

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/ServiceDiscovery/StormSyncHeartbeatEmitter.h, строка 52 · prototype

```
bool FStormSyncHeartbeatEmitter::FHeartbeatRecipient::operator ==(const FHeartbeatRecipient & Other) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906882)

<a id="sym-906894"></a>

## FStormSyncTransportTcpServer::FStormSyncTransportTcpServer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 10 · function

```
FStormSyncTransportTcpServer::FStormSyncTransportTcpServer(const FIPv4Address & InEndpointAddress,const uint16 InEndpointPort,const uint32 InInactiveTimeoutSeconds)
```

AST · строки 10–15

```
11 Инициализирует — : DefaultInactiveTimeoutSeconds(InInactiveTimeoutSeconds) , DesiredEndpoint(InEndpointAddress, InEndpointPort)
14 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FStormSyncServerListener"), 128 * 1024, TPri_Normal)
```

<a id="sym-906895"></a>

## FStormSyncTransportTcpServer::~FStormSyncTransportTcpServer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 17 · function

```
FStormSyncTransportTcpServer::~FStormSyncTransportTcpServer()
```

AST · строки 17–28

```
19 Если (Thread != nullptr)
21   Вызывает Thread->Kill(true)
22   Операция — delete Thread
25 Вызывает ReceivedBufferEvent.Clear()
27 Вызывает StopListening()
```

<a id="sym-906896"></a>

## FStormSyncTransportTcpServer::Init

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 30 · function

```
bool FStormSyncTransportTcpServer::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-906897"></a>

## FStormSyncTransportTcpServer::Stop

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 35 · function

```
void FStormSyncTransportTcpServer::Stop()
```

Выполняет присваивание bStopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в bStopping значение true
```

<a id="sym-906898"></a>

## FStormSyncTransportTcpServer::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 40 · function

```
uint32 FStormSyncTransportTcpServer::Run()
```

AST · строки 40–65

```
42 Объявляет — double LastTime = FPlatformTime::Seconds();
43 Объявляет — constexpr float IdealFrameTime = 1.0f / 30.0f;
45 Объявляет — bool bListenerIsRunning = true;
47 Цикл с условием — while (bListenerIsRunning && !bStopping)
49   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
50   Объявляет — const double DeltaTime = CurrentTime - LastTime;
51   Записывает в LastTime значение CurrentTime
53   Если (DeltaTime > 0.1)
55     Вызывает UE_LOGF(LogStormSyncServer, Warning, "Hitch detected; %.3f seconds since prior tick", DeltaTime)
58   Записывает в bListenerIsRunning значение Tick()
61   Вызывает FPlatformProcess::Sleep(FMath::Max<float>(0.01f, IdealFrameTime - (FPlatformTime::Seconds() - CurrentTime)))
64 Возвращает 0
```

<a id="sym-906899"></a>

## FStormSyncTransportTcpServer::Tick

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 67 · function

```
bool FStormSyncTransportTcpServer::Tick()
```

AST · строки 67–150

```
71 Объявляет — TPair<FIPv4Endpoint, TSharedPtr<FSocket>> Connection;
72 Цикл с условием — while (PendingConnections.Dequeue(Connection))
74   Объявляет — FIPv4Endpoint ClientEndpoint = Connection.Key;
76   Объявляет — TUniquePtr<FClientConnection> ClientConnection = MakeUnique<FClientConnection>(Connection.Value);
77   Записывает в ClientConnection->InactiveTimeout значение DefaultInactiveTimeoutSeconds
78   Записывает в ClientConnection->LastActivityTime значение FPlatformTime::Seconds()
80   Вызывает ClientConnections.Add(ClientEndpoint, MoveTemp(ClientConnection))
83   Объявляет — FStormSyncTransportTcpStatePacket StatePacket;
84   Вызывает SendMessage(CreateMessage(StatePacket), ClientEndpoint)
89 Перебор — for (const TPair<FIPv4Endpoint, TUniquePtr<FClientConnection>>& Connection : ClientConnections)
91   Объявляет — const FIPv4Endpoint& ClientEndpoint = Connection.Key;
93   Если (!Connection.Value)
96     Переходит к следующей итерации — continue;
99   Объявляет — TSharedPtr<FSocket> ClientSocket = Connection.Value->Socket;
101   Объявляет — uint32 PendingDataSize = 0;
102   Цикл с условием — while (ClientSocket->HasPendingData(PendingDataSize))
104     Объявляет — TArray<uint8> Buffer;
105     Вызывает Buffer.AddUninitialized(PendingDataSize)
106     Объявляет — int32 BytesRead = 0;
107     Если (!ClientSocket->Recv(Buffer.GetData(), PendingDataSize, BytesRead, ESocketReceiveFlags::None))
109       Вызывает UE_LOGF(LogStormSyncServer, Error, "Error while receiving data via endpoint %ls", *ClientEndpoint.ToString())
110       Переходит к следующей итерации — continue;
113     Записывает в Connection.Value->LastActivityTime значение FPlatformTime::Seconds()
114     Объявляет — TArray<uint8>& MessageBuffer = Connection.Value->ReceiveBuffer;
116     Объявляет — bool bHasReceivedSize = Connection.Value->BufferExpectedSize != 0;
118     Цикл — for (int32 i = 0; i < BytesRead; ++i)
120       Вызывает MessageBuffer.Add(Buffer[i])
123       Если (!bHasReceivedSize && i == 3)
125         Объявляет — const uint32 Size = *reinterpret_cast<const uint32*>(MessageBuffer.GetData());
127         Вызывает UE_LOGF(LogStormSyncServer, Verbose, "Received size: %d. Setting it for %ls", Size, *ClientEndpoint.ToString())
128         Записывает в Connection.Value->BufferExpectedSize значение Size
129         Записывает в Connection.Value->BufferStartTime значение FPlatformTime::Seconds()
130         Записывает в bHasReceivedSize значение true
131         Вызывает MessageBuffer.Empty()
135     Если (bHasReceivedSize)
137       Вызывает HandleIncomingBuffer(ClientEndpoint, ClientSocket, MessageBuffer)
142 Вызывает CleanUpDisconnectedSockets()
144 Если (IsEngineExitRequested())
146   Возвращает false
149 Возвращает true
```

<a id="sym-906900"></a>

## FStormSyncTransportTcpServer::StartListening

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 152 · function

```
bool FStormSyncTransportTcpServer::StartListening()
```

AST · строки 152–191

```
154 Вызывает check(!SocketListener)
156 Объявляет — const uint16 MaxPortOffset = UStormSyncTransportSettings::Get().GetTcpServerPortMaxOffset();
158 Объявляет — FSocket* RawSocket = nullptr;
160 Цикл — for (uint16 PortOffset = 0; PortOffset < MaxPortOffset && !RawSocket; ++PortOffset)
162   Объявляет — FIPv4Endpoint ListenEndPoint(DesiredEndpoint.Address, DesiredEndpoint.Port + PortOffset);
164   Записывает в RawSocket значение FTcpSocketBuilder(TEXT("FStormSyncTransportTcpServer")) .BoundToEndpoint(ListenEndPoint) .Listening(8) // Max number of connections in queue before refusing them .WithSendBufferSize(2 * 1024 * 1024).Build()
170 Если (RawSocket)
173   Вызывает Socket.Reset(RawSocket)
175   Объявляет — const FTimespan SleepTime = FTimespan::FromSeconds(1);
176   Объявляет — constexpr bool bSocketReusable = false;
178   Записывает в SocketListener значение MakeUnique<FTcpListener>(*Socket, SleepTime, bSocketReusable)
180   Если (SocketListener->IsActive())
182     Вызывает SocketListener->OnConnectionAccepted().BindRaw(this, &FStormSyncTransportTcpServer::OnIncomingConnection)
183     Вызывает UE_LOGF(LogStormSyncServer, Display, "Started listening on %ls", *SocketListener->GetLocalEndpoint().ToString())
184     Возвращает true
188 Вызывает Socket.Reset()
189 Вызывает UE_LOGF(LogStormSyncServer, Error, "Could not create Tcp Listener!")
190 Возвращает false
```

<a id="sym-906901"></a>

## FStormSyncTransportTcpServer::StopListening

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 193 · function

```
void FStormSyncTransportTcpServer::StopListening()
```

AST · строки 193–216

```
195 Записывает в bStopping значение true
197 Если (SocketListener.IsValid())
199   Вызывает UE_LOGF(LogStormSyncServer, Display, "No longer listening on %ls", *SocketListener->GetLocalEndpoint().ToString())
200   Вызывает SocketListener.Reset()
203 Вызывает Socket.Reset()
205 Перебор — for (const TTuple<FIPv4Endpoint, TUniquePtr<FClientConnection>>& Connection : ClientConnections)
207   Если (Connection.Value && Connection.Value->Socket.IsValid())
209     Вызывает Connection.Value->Socket->Close()
213 Вызывает ClientConnections.Empty()
214 Вызывает PendingConnections.Empty()
215 Вызывает PendingConnectionsToDisconnect.Empty()
```

<a id="sym-906902"></a>

## FStormSyncTransportTcpServer::GetEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 218 · function

```
FString FStormSyncTransportTcpServer::GetEndpointAddress() const
```

AST · строки 218–226

```
220 Если (SocketListener && SocketListener->IsActive())
222   Возвращает SocketListener->GetLocalEndpoint().ToString()
225 Возвращает FString()
```

<a id="sym-906903"></a>

## FStormSyncTransportTcpServer::IsActive

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 228 · function

```
bool FStormSyncTransportTcpServer::IsActive() const
```

AST · строки 228–231

```
230 Возвращает SocketListener.IsValid() && SocketListener->IsActive()
```

<a id="sym-906904"></a>

## FStormSyncTransportTcpServer::OnIncomingConnection

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 233 · function

```
bool FStormSyncTransportTcpServer::OnIncomingConnection(FSocket * InSocket,const FIPv4Endpoint & InEndpoint)
```

AST · строки 233–241

```
235 Вызывает UE_LOGF(LogStormSyncServer, Display, "Incoming connection via %ls:%d", *InEndpoint.Address.ToString(), InEndpoint.Port)
237 Вызывает InSocket->SetNoDelay(true)
238 Вызывает PendingConnections.Enqueue(TPair<FIPv4Endpoint, TSharedPtr<FSocket>>(InEndpoint, MakeShareable(InSocket)))
240 Возвращает true
```

<a id="sym-906905"></a>

## FStormSyncTransportTcpServer::HandleIncomingBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 243 · function

```
void FStormSyncTransportTcpServer::HandleIncomingBuffer(const FIPv4Endpoint & InEndpoint,const TSharedPtr<FSocket> & InClientSocket,const TArray<uint8> & InBytes)
```

AST · строки 243–266

```
245 Объявляет — const int32 ReceivedBufferSize = InBytes.Num();
246 Вызывает UE_LOGF(LogStormSyncServer, Verbose, "\tHandle Incoming buffer via %ls:%d (Total Buffer Size: %d)", *InEndpoint.Address.ToString(), InEndpoint.Port, ReceivedBufferSize)
249 Вызывает SendMessage(CreateMessage(FStormSyncTransportTcpSizePacket(ReceivedBufferSize)), InEndpoint)
251 Если (ClientConnections.Contains(InEndpoint))
253   Объявляет — const uint32 BufferExpectedSize = ClientConnections.FindChecked(InEndpoint)->BufferExpectedSize;
254   Если (ReceivedBufferSize == BufferExpectedSize)
256     Вызывает UE_LOGF(LogStormSyncServer, Display, "\tWe received full buffer!!")
259     Вызывает SendMessage(CreateMessage(FStormSyncTransportTcpTransferCompletePacket()), InEndpoint)
262     Вызывает HandleReceivedBuffer(InEndpoint, InClientSocket, InBytes)
```

<a id="sym-906906"></a>

## FStormSyncTransportTcpServer::HandleReceivedBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 268 · function

```
void FStormSyncTransportTcpServer::HandleReceivedBuffer(const FIPv4Endpoint & InEndpoint,const TSharedPtr<FSocket> & InClientSocket,const TArray<uint8> & InBytes)
```

AST · строки 268–275

```
270 Вызывает UE_LOGF(LogStormSyncServer, Display, "Handle received buffer via %ls (Buffer Size: %d)", *InEndpoint.ToString(), InBytes.Num())
271 Вызывает ReceivedBufferEvent.Broadcast(InEndpoint, InClientSocket, MakeShared<FStormSyncBuffer>(InBytes))
274 Вызывает PendingConnectionsToDisconnect.Enqueue(InEndpoint)
```

<a id="sym-906907"></a>

## FStormSyncTransportTcpServer::CleanUpDisconnectedSockets

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 277 · function

```
void FStormSyncTransportTcpServer::CleanUpDisconnectedSockets()
```

AST · строки 277–307

```
279 Объявляет — TArray<FIPv4Endpoint> DisconnectedClients;
282 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
283 Перебор — for (const TTuple<FIPv4Endpoint, TUniquePtr<FClientConnection>>& Connection : ClientConnections)
285   Объявляет — const FIPv4Endpoint& RemoteEndpoint = Connection.Key;
286   Объявляет — const float ClientTimeout = Connection.Value->InactiveTimeout;
287   Если (CurrentTime - Connection.Value->LastActivityTime > ClientTimeout)
289     Вызывает UE_LOGF(LogStormSyncServer, Warning, "Client %ls has been inactive for more than %.1fs -- closing connection", *RemoteEndpoint.ToString(), ClientTimeout)
290     Вызывает DisconnectedClients.Add(RemoteEndpoint)
296 Объявляет — FIPv4Endpoint ClientEndpoint;
297 Цикл с условием — while (PendingConnectionsToDisconnect.Dequeue(ClientEndpoint))
299   Вызывает DisconnectedClients.AddUnique(ClientEndpoint)
303 Перебор — for (const FIPv4Endpoint& DisconnectedClient : DisconnectedClients)
305   Вызывает DisconnectClient(DisconnectedClient)
```

<a id="sym-906908"></a>

## FStormSyncTransportTcpServer::DisconnectClient

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 309 · function

```
void FStormSyncTransportTcpServer::DisconnectClient(const FIPv4Endpoint & InClientEndpoint)
```

AST · строки 309–314

```
311 Вызывает UE_LOGF(LogStormSyncServer, Display, "Client %ls disconnected", *InClientEndpoint.ToString())
313 Вызывает ClientConnections.Remove(InClientEndpoint)
```

<a id="sym-906909"></a>

## FStormSyncTransportTcpServer::SendMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 316 · function

```
bool FStormSyncTransportTcpServer::SendMessage(const FString & InMessage,const FIPv4Endpoint & InEndpoint)
```

AST · строки 316–333

```
318 Если (ClientConnections.Contains(InEndpoint))
320   Объявляет — const TSharedPtr<FSocket> ClientSocket = ClientConnections.FindChecked(InEndpoint)->Socket;
321   Если (!ClientSocket.IsValid())
323     Возвращает false
326   Вызывает UE_LOGF(LogStormSyncServer, Verbose, "Sending message to %ls - Message: %ls", *InEndpoint.ToString(), *InMessage)
327   Объявляет — int32 BytesSent = 0;
328   Возвращает ClientSocket->Send(reinterpret_cast<uint8*>(TCHAR_TO_UTF8(*InMessage)), InMessage.Len() + 1, BytesSent)
331 Вызывает UE_LOGF(LogStormSyncServer, Verbose, "Trying to send message to disconnected client %ls - Message: %ls", *InEndpoint.ToString(), *InMessage)
332 Возвращает false
```

<a id="sym-906910"></a>

## FStormSyncTransportTcpServer::FSocketDeleter::operator ()

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.cpp, строка 335 · function

```
void FStormSyncTransportTcpServer::FSocketDeleter::operator ()(FSocket * InSocket) const
```

Границы Ctags · строки 335–341

```
337 Если (InSocket)
339   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(InSocket)
```

<a id="sym-906911"></a>

## FClientConnection::FClientConnection

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 40 · function

```
FClientConnection::FClientConnection(const TSharedPtr<FSocket> & Socket)
```

AST · строки 40–47

```
41 Инициализирует — : Socket(Socket) , InactiveTimeout(0) , LastActivityTime(0) , BufferExpectedSize(0) , BufferStartTime(0)
46 Пустое тело функции.
```

<a id="sym-906912"></a>

## FStormSyncTransportTcpServer::FStormSyncTransportTcpServer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 60 · prototype

```
FStormSyncTransportTcpServer::FStormSyncTransportTcpServer(const FIPv4Address & InEndpointAddress,const uint16 InEndpointPort,const uint32 InInactiveTimeoutSeconds)
```

[Разбор связанной реализации](symbols-0907.md#sym-906894)

<a id="sym-906913"></a>

## FStormSyncTransportTcpServer::Init

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 64 · prototype

```
bool FStormSyncTransportTcpServer::Init()
```

[Разбор связанной реализации](symbols-0907.md#sym-906896)

Комментарий исходника

```
~ Begin FRunnable interface
```

<a id="sym-906914"></a>

## FStormSyncTransportTcpServer::Stop

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 65 · prototype

```
void FStormSyncTransportTcpServer::Stop()
```

[Разбор связанной реализации](symbols-0907.md#sym-906897)

<a id="sym-906915"></a>

## FStormSyncTransportTcpServer::Run

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 66 · prototype

```
uint32 FStormSyncTransportTcpServer::Run()
```

[Разбор связанной реализации](symbols-0907.md#sym-906898)

<a id="sym-906916"></a>

## FStormSyncTransportTcpServer::DECLARE_EVENT_ThreeParams

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 76 · prototype

```
FStormSyncTransportTcpServer::DECLARE_EVENT_ThreeParams(FStormSyncServerListener,FOnReceivedBufferEvent,const FIPv4Endpoint &,const TSharedPtr<FSocket> &,const FStormSyncBufferPtr &)
```

Явное объявление · строки 76–76

```
Объявляет событие. Аргументы объявления — (FStormSyncServerListener,FOnReceivedBufferEvent,const FIPv4Endpoint &,const TSharedPtr<FSocket> &,const FStormSyncBufferPtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-906917"></a>

## FStormSyncTransportTcpServer::OnReceivedBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 79 · function

```
FOnReceivedBufferEvent & FStormSyncTransportTcpServer::OnReceivedBuffer()
```

Границы Ctags · строки 79–82

```
81 Возвращает ReceivedBufferEvent
```

<a id="sym-906918"></a>

## FStormSyncTransportTcpServer::Tick

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 90 · prototype

```
bool FStormSyncTransportTcpServer::Tick()
```

[Разбор связанной реализации](symbols-0907.md#sym-906899)

Комментарий исходника

```
Main tick handler and throttled by Run(). Dequeues pending connections, parse incoming data and cleans up
disconnected clients.

Returns false if RequestEngineExit was called.
```

<a id="sym-906919"></a>

## FStormSyncTransportTcpServer::StartListening

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 99 · prototype

```
bool FStormSyncTransportTcpServer::StartListening()
```

[Разбор связанной реализации](symbols-0907.md#sym-906900)

Комментарий исходника

```
Creates a new FTcpListener from configured Endpoint.

Must be called (once) from outside code.

@return true if we were able to create the listener
```

<a id="sym-906920"></a>

## FStormSyncTransportTcpServer::StopListening

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 104 · prototype

```
void FStormSyncTransportTcpServer::StopListening()
```

[Разбор связанной реализации](symbols-0907.md#sym-906901)

Комментарий исходника

```
Stops the runnable (Run() will go through on next tick), dispose of created socket listener and close any active connect clients.
```

<a id="sym-906921"></a>

## FStormSyncTransportTcpServer::GetEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 107 · prototype

```
FString FStormSyncTransportTcpServer::GetEndpointAddress() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906902)

Комментарий исходника

```
Returns endpoint address we're currently listening on (ip:port) or empty string if not active.
```

<a id="sym-906922"></a>

## FStormSyncTransportTcpServer::IsActive

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 110 · prototype

```
bool FStormSyncTransportTcpServer::IsActive() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906903)

Комментарий исходника

```
Returns whether underlying FTcpListener has been created, is currently active and listening for incoming connections
```

<a id="sym-906923"></a>

## FStormSyncTransportTcpServer::FSocketDeleter::operator ()

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 121 · prototype

```
void FStormSyncTransportTcpServer::FSocketDeleter::operator ()(FSocket * InSocket) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906910)

<a id="sym-906924"></a>

## FStormSyncTransportTcpServer::OnIncomingConnection

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 147 · prototype

```
bool FStormSyncTransportTcpServer::OnIncomingConnection(FSocket * InSocket,const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0907.md#sym-906904)

Комментарий исходника

```
Handler for tcp listener OnConnectionAccepted. Queues the incoming socket / endpoint to pending connections
```

<a id="sym-906925"></a>

## FStormSyncTransportTcpServer::HandleIncomingBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 155 · prototype

```
void FStormSyncTransportTcpServer::HandleIncomingBuffer(const FIPv4Endpoint & InEndpoint,const TSharedPtr<FSocket> & InClientSocket,const TArray<uint8> & InBytes)
```

[Разбор связанной реализации](symbols-0907.md#sym-906905)

Комментарий исходника

```
Called from Tick and handles an incoming chunk of data for a given connection.

We respond back to clients the overall number of bytes we received so far, and checks against expected size (parsed from tcp stream "header")
if we fully received the buffer in which case we trigger the ReceivedBufferEvent delegate.
```

<a id="sym-906926"></a>

## FStormSyncTransportTcpServer::HandleReceivedBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 158 · prototype

```
void FStormSyncTransportTcpServer::HandleReceivedBuffer(const FIPv4Endpoint & InEndpoint,const TSharedPtr<FSocket> & InClientSocket,const TArray<uint8> & InBytes)
```

[Разбор связанной реализации](symbols-0907.md#sym-906906)

Комментарий исходника

```
Called from HandleIncomingBuffer() and simply broadcast ReceivedBufferEvent delegate with endpoint, connected socket and received buffer.
```

<a id="sym-906927"></a>

## FStormSyncTransportTcpServer::CleanUpDisconnectedSockets

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 165 · prototype

```
void FStormSyncTransportTcpServer::CleanUpDisconnectedSockets()
```

[Разбор связанной реализации](symbols-0907.md#sym-906907)

Комментарий исходника

```
Called from Tick() and checks if any connected clients has been inactive more than our DefaultInactiveTimeoutSeconds (5 seconds).

If it's inactive, clears up the connect by calling DisconnectClient()
```

<a id="sym-906928"></a>

## FStormSyncTransportTcpServer::DisconnectClient

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 168 · prototype

```
void FStormSyncTransportTcpServer::DisconnectClient(const FIPv4Endpoint & InClientEndpoint)
```

[Разбор связанной реализации](symbols-0907.md#sym-906908)

Комментарий исходника

```
Clears up the connected client by disposing every map related to that client endpoint
```

<a id="sym-906929"></a>

## FStormSyncTransportTcpServer::CreateMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 172 · function

```
FString FStormSyncTransportTcpServer::CreateMessage(const InStructType & InStruct)
```

AST · строки 172–178

```
174 Объявляет — FString Message;
175 Объявляет — const bool bMessageOk = FJsonObjectConverter::UStructToJsonObjectString(InStruct, Message);
176 Вызывает check(bMessageOk)
177 Возвращает Message
```

<a id="sym-906930"></a>

## FStormSyncTransportTcpServer::SendMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/Socket/StormSyncTransportTcpServer.h, строка 186 · prototype

```
bool FStormSyncTransportTcpServer::SendMessage(const FString & InMessage,const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0907.md#sym-906909)

Комментарий исходника

```
To use in conjunction with CreateMessage()

Takes a raw string and send it on provided endpoint, if we have a current active connection for it
(in ClientConnections map)
```

<a id="sym-906931"></a>

## FStormSyncTransportServerEndpoint::FStormSyncTransportServerEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 23 · function

```
FStormSyncTransportServerEndpoint::FStormSyncTransportServerEndpoint()
```

AST · строки 23–27

```
25 Записывает в MessageBusPtr значение IMessagingModule::Get().GetDefaultBus()
26 Вызывает check(MessageBusPtr.IsValid())
```

<a id="sym-906932"></a>

## FStormSyncTransportServerEndpoint::~FStormSyncTransportServerEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 29 · function

```
FStormSyncTransportServerEndpoint::~FStormSyncTransportServerEndpoint()
```

AST · строки 29–33

```
31 Вызывает ShutdownMessaging()
32 Вызывает ShutdownTcpListener()
```

<a id="sym-906933"></a>

## FStormSyncTransportServerEndpoint::StartTcpListener

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 35 · function

```
bool FStormSyncTransportServerEndpoint::StartTcpListener(const FIPv4Endpoint & InEndpoint)
```

AST · строки 35–77

```
37 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
39 Вызывает UE_LOGF(LogStormSyncServer, Display, "FStormSyncTransportServerEndpoint::StartTcpListener - Starting TCP listener with endpoint: %ls", *InEndpoint.ToString())
41 Записывает в TcpServer значение MakeUnique<FStormSyncTransportTcpServer>(InEndpoint.Address, InEndpoint.Port, Settings->GetInactiveTimeoutSeconds())
42 Вызывает TcpServer->OnReceivedBuffer().AddRaw(this, &FStormSyncTransportServerEndpoint::HandleReceivedTcpBuffer)
44 Если (!TcpServer->StartListening())
46   Объявляет — FNumberFormattingOptions NumberFormattingOptions;
48   Записывает в NumberFormattingOptions.UseGrouping значение false
50   Объявляет — const FText ErrorMessage = FText::Format( LOCTEXT( "FailedStartStormSyncServer", "Storm Sync: Tcp server couldn't be started on port {0}\n\n" "If another editor with Storm Sync is running, please use a different port in Project Settings." ), FText::AsNumber(InEndpoint.Port, &NumberFormattingOptions) );
59   Ветка препроцессора — #if WITH_EDITOR
60     Объявляет — FNotificationInfo Info(ErrorMessage);
61     Записывает в Info.ExpireDuration значение 5.0f
62     Записывает в Info.bUseLargeFont значение false
63     Записывает в Info.HyperlinkText значение LOCTEXT("Notification_OpenSettings", "Open Settings")
64     Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([]() { UStormSyncTransportSettings::Get().OpenEditorSettingsWindow(); })
69     Вызывает FSlateNotificationManager::Get().AddNotification(MoveTemp(Info))
72   Вызывает UE_LOGF(LogStormSyncServer, Error, "FStormSyncTransportServerEndpoint::StartTcpListener - %ls", *ErrorMessage.ToString())
73   Возвращает false
76 Возвращает true
```

<a id="sym-906934"></a>

## FStormSyncTransportServerEndpoint::StartTcpListener::__anon599ef6eb0102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 65 · function

```
FStormSyncTransportServerEndpoint::StartTcpListener::__anon599ef6eb0102()
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Вызывает UStormSyncTransportSettings::Get().OpenEditorSettingsWindow()
```

<a id="sym-906935"></a>

## FStormSyncTransportServerEndpoint::StartTcpListener

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 79 · function

```
bool FStormSyncTransportServerEndpoint::StartTcpListener()
```

AST · строки 79–95

```
82 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
83 Вызывает check(Settings)
85 Объявляет — const FString ServerEndpoint = Settings->GetServerEndpoint();
87 Объявляет — FIPv4Endpoint Endpoint;
88 Если (FIPv4Endpoint::Parse(ServerEndpoint, Endpoint) || FIPv4Endpoint::FromHostAndPort(ServerEndpoint, Endpoint))
90   Возвращает StartTcpListener(Endpoint)
93 Вызывает UE_LOGF(LogStormSyncServer, Error, "FStormSyncTransportServerEndpoint::StartTcpListener - Failed to parse endpoint '%ls'. TCP Socket listener will be disabled!", *ServerEndpoint)
94 Возвращает false
```

<a id="sym-906936"></a>

## FStormSyncTransportServerEndpoint::IsRunning

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 97 · function

```
bool FStormSyncTransportServerEndpoint::IsRunning() const
```

AST · строки 97–100

```
99 Возвращает MessageEndpoint.IsValid() && MessageEndpoint->IsEnabled()
```

<a id="sym-906937"></a>

## FStormSyncTransportServerEndpoint::IsTcpServerActive

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 102 · function

```
bool FStormSyncTransportServerEndpoint::IsTcpServerActive() const
```

AST · строки 102–105

```
104 Возвращает TcpServer.IsValid() && TcpServer->IsActive()
```

<a id="sym-906938"></a>

## FStormSyncTransportServerEndpoint::GetTcpServerEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 107 · function

```
FString FStormSyncTransportServerEndpoint::GetTcpServerEndpointAddress() const
```

AST · строки 107–117

```
109 Объявляет — FString Result;
110 Если (!IsTcpServerActive())
112   Возвращает Result
115 Записывает в Result значение TcpServer->GetEndpointAddress()
116 Возвращает Result
```

<a id="sym-906939"></a>

## FStormSyncTransportServerEndpoint::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 119 · function

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FStormSyncTransportServerEndpoint::GetMessageEndpoint() const
```

AST · строки 119–122

```
121 Возвращает MessageEndpoint
```

<a id="sym-906940"></a>

## FStormSyncTransportServerEndpoint::InitializeMessaging

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 124 · function

```
void FStormSyncTransportServerEndpoint::InitializeMessaging(const FString & InEndpointFriendlyName)
```

AST · строки 124–157

```
127 Если (MessageEndpoint.IsValid())
129   Вызывает UE_LOGF(LogStormSyncServer, Warning, "Message endpoint already initialized")
130   Завершает вызов без значения
133 Объявляет — const IMessageBusPtr MessageBus = MessageBusPtr.Pin();
134 Если (!MessageBus.IsValid())
136   Вызывает UE_LOGF(LogStormSyncServer, Warning, "Default message bus is invalid")
137   Завершает вызов без значения
140 Объявляет — const FString MessageEndpointName = FString::Printf(TEXT("StormSync%sEndpoint"), *InEndpointFriendlyName);
141 Вызывает UE_LOGF(LogStormSyncServer, Verbose, "FStormSyncTransportServerEndpoint::InitializeMessaging - Setting up %ls message endpoint", *MessageEndpointName)
143 Объявляет — FMessageEndpointBuilder EndpointBuilder = FMessageEndpoint::Builder(*MessageEndpointName, MessageBus.ToSharedRef()) .ReceivingOnThread(ENamedThreads::Type::GameThread) .Handling<FStormSyncTransportPingMessage>(this, &FStormSyncTransportServerEndpoint::HandlePingMessage) .Handling<FStormSyncTransportPongMessage>(this, &FStormSyncTransportServerEndpoint::HandlePongMessage) .Handling<FStormSyncTransportSyncRequest>(this, &FStormSyncTransportServerEndpoint::HandleSyncRequestMessage);
150 Записывает в MessageEndpoint значение EndpointBuilder.Build()
151 Вызывает check(MessageEndpoint.IsValid())
154 Вызывает UE_LOGF(LogStormSyncServer, Display, "FStormSyncTransportServerEndpoint::InitializeMessaging - Subscribe to messages")
155 Вызывает MessageEndpoint->Subscribe<FStormSyncTransportPingMessage>()
156 Вызывает MessageEndpoint->Subscribe<FStormSyncTransportSyncRequest>()
```

<a id="sym-906941"></a>

## FStormSyncTransportServerEndpoint::ShutdownMessaging

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 159 · function

```
void FStormSyncTransportServerEndpoint::ShutdownMessaging()
```

AST · строки 159–167

```
162 Если (MessageEndpoint.IsValid())
164   Вызывает MessageEndpoint->Disable()
165   Вызывает MessageEndpoint.Reset()
```

<a id="sym-906942"></a>

## FStormSyncTransportServerEndpoint::ShutdownTcpListener

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 169 · function

```
void FStormSyncTransportServerEndpoint::ShutdownTcpListener()
```

AST · строки 169–176

```
171 Если (TcpServer.IsValid())
173   Вызывает TcpServer->OnReceivedBuffer().RemoveAll(this)
174   Вызывает TcpServer.Reset()
```

<a id="sym-906943"></a>

## FStormSyncTransportServerEndpoint::HandlePingMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 178 · function

```
void FStormSyncTransportServerEndpoint::HandlePingMessage(const FStormSyncTransportPingMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

AST · строки 178–189

```
180 Вызывает UE_LOGF(LogStormSyncServer, Display, "FStormSyncTransportServerEndpoint::HandlePingMessage - Received ping Message %ls", *InMessage.ToString())
181 Если (!MessageEndpoint.IsValid())
183   Вызывает UE_LOGF(LogStormSyncServer, Display, "FStormSyncTransportServerEndpoint::HandlePingMessage - Invalid MessageEndpoint, can't pong back")
184   Завершает вызов без значения
187 Объявляет — FStormSyncTransportPongMessage* Message = FMessageEndpoint::MakeMessage<FStormSyncTransportPongMessage>();
188 Вызывает MessageEndpoint->Send(Message, InMessageContext->GetSender())
```

<a id="sym-906944"></a>

## FStormSyncTransportServerEndpoint::HandlePongMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 191 · function

```
void FStormSyncTransportServerEndpoint::HandlePongMessage(const FStormSyncTransportPongMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

AST · строки 191–194

```
193 Вызывает UE_LOGF(LogStormSyncServer, Display, "FStormSyncTransportServerEndpoint::HandlePongMessage - Received pong Message %ls", *InMessage.ToString())
```

<a id="sym-906945"></a>

## FStormSyncTransportServerEndpoint::HandleReceivedTcpBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 196 · function

```
void FStormSyncTransportServerEndpoint::HandleReceivedTcpBuffer(const FIPv4Endpoint & InEndpoint,const TSharedPtr<FSocket> & InSocket,const FStormSyncBufferPtr & InBuffer)
```

AST · строки 196–221

```
198 Если (!InBuffer.IsValid())
200   Вызывает UE_LOGF(LogStormSyncServer, Error, "Error received tcp buffer via %ls:%d (Buffer is invalid)", *InEndpoint.Address.ToString(), InEndpoint.Port)
201   Завершает вызов без значения
204 Вызывает UE_LOGF(LogStormSyncServer, Display, "Handle received tcp buffer via %ls:%d (Buffer Size: %lld)", *InEndpoint.Address.ToString(), InEndpoint.Port, InBuffer->Num())
207 Объявляет — FIPv4Endpoint Endpoint = InEndpoint;
209 Вызывает AsyncTask(ENamedThreads::GameThread, [InBuffer, Endpoint]() { // Dummy package descriptor with name set to imported filename (Note: Should consider serialize package descriptor along buffer header) FStormSyncPackageDescriptor PackageDescriptor; PackageDescriptor.Name = FText::Format( NSLOCTEXT("StormSyncTransportServerEndpoint", "ImportRequest", "Buffer Import request from {0}"), FText::FromString(Endpoint.Address.ToString()) ).ToString(); const FStormSyncArchivePtr MemoryReader = MakeShared<FStormSyncMemoryReader>(InBuffer); FStormSyncCoreDelegates::OnRequestImportBuffer.Broadcast(PackageDescriptor, MemoryReader); })
```

<a id="sym-906946"></a>

## FStormSyncTransportServerEndpoint::HandleReceivedTcpBuffer::__anon599ef6eb0202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 210 · function

```
FStormSyncTransportServerEndpoint::HandleReceivedTcpBuffer::__anon599ef6eb0202()
```

Лямбда AST · строки 210–220

```
209 Захват лямбды — [InBuffer, Endpoint]
212 Объявляет — FStormSyncPackageDescriptor PackageDescriptor;
213 Записывает в PackageDescriptor.Name значение FText::Format( NSLOCTEXT("StormSyncTransportServerEndpoint", "ImportRequest", "Buffer Import request from {0}"), FText::FromString(Endpoint.Address.ToString()) ).ToString()
218 Объявляет — const FStormSyncArchivePtr MemoryReader = MakeShared<FStormSyncMemoryReader>(InBuffer);
219 Вызывает FStormSyncCoreDelegates::OnRequestImportBuffer.Broadcast(PackageDescriptor, MemoryReader)
```

<a id="sym-906947"></a>

## FStormSyncTransportServerEndpoint::HandleSyncRequestMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 223 · function

```
void FStormSyncTransportServerEndpoint::HandleSyncRequestMessage(const FStormSyncTransportSyncRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

AST · строки 223–227

```
225 Вызывает UE_LOGF(LogStormSyncServer, Display, "FStormSyncTransportServerEndpoint::HandleSyncRequestMessage - Received sync request Message %ls (from %ls)", *InMessage.ToString(), *InMessageContext->GetSender().ToString())
226 Вызывает SendSyncResponse(InMessage, InMessageContext)
```

<a id="sym-906948"></a>

## FStormSyncTransportServerEndpoint::SendSyncResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 229 · function

```
void FStormSyncTransportServerEndpoint::SendSyncResponse(const FStormSyncTransportSyncRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext) const
```

AST · строки 229–266

```
231 Объявляет — FGuid MessageId = InMessage.MessageId;
232 Объявляет — TArray<FName> LocalPackageNames = InMessage.PackageNames;
233 Объявляет — FStormSyncPackageDescriptor LocalPackageDescriptor = InMessage.PackageDescriptor;
234 Объявляет — TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> LocalMessageEndpoint = GetMessageEndpoint();
235 Объявляет — FMessageAddress SenderAddress = InMessageContext->GetSender();
237 Вызывает Async(EAsyncExecution::Thread, [MessageId, MessageEndpointPtr = MoveTemp(LocalMessageEndpoint), PackageNames = MoveTemp(LocalPackageNames), RemotePackageDescriptor = MoveTemp(LocalPackageDescriptor), RemoteAddress = MoveTemp(SenderAddress)]() { // Build sync response message that is going to be sent over the network for a specific recipient TUniquePtr<FStormSyncTransportPushResponse> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportPushResponse>(MessageId)); if (!Message.IsValid()) { UE_LOGF(LogStormSyncServer, Error, "FStormSyncTransportServerEndpoint::SendSyncResponse - Sync response message is invalid"); return; } // Perform diff here ... const TArray<FStormSyncFileModifierInfo> FileModifiers = FStormSyncCoreUtils::GetSyncFileModifiers(PackageNames, RemotePackageDescriptor.Dependencies); Message->PackageNames = PackageNames; Message->PackageDescriptor = RemotePackageDescriptor; Message->Modifiers = FileModifiers; Message->HostName = FStormSyncTransportNetworkUtils::GetServerName(); Message->HostAddress = FStormSyncTransportNetworkUtils::GetCurrentTcpServerEndpointAddress(); Message->HostAdapterAddresses = FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses(); UE_LOGF(LogStormSyncServer, Display, "FStormSyncTransportServerEndpoint::SendSyncResponse - Sending back to %ls sync response: %ls", *RemoteAddress.ToString(), *Message->ToString()); if (FileModifiers.IsEmpty()) { UE_LOGF(LogStormSyncServer, Display, "\tSending back empty list of modifiers, meaning pak are synced."); } MessageEndpointPtr->Send(Message.Release(), RemoteAddress); })
```

<a id="sym-906949"></a>

## FStormSyncTransportServerEndpoint::SendSyncResponse::__anon599ef6eb0302

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.cpp, строка 238 · function

```
FStormSyncTransportServerEndpoint::SendSyncResponse::__anon599ef6eb0302()
```

Лямбда AST · строки 238–265

```
237 Захват лямбды — [MessageId, MessageEndpointPtr = MoveTemp(LocalMessageEndpoint), PackageNames = MoveTemp(LocalPackageNames), RemotePackageDescriptor = MoveTemp(LocalPackageDescriptor), RemoteAddress = MoveTemp(SenderAddress)]
240 Объявляет — TUniquePtr<FStormSyncTransportPushResponse> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportPushResponse>(MessageId));
241 Если (!Message.IsValid())
243   Вызывает UE_LOGF(LogStormSyncServer, Error, "FStormSyncTransportServerEndpoint::SendSyncResponse - Sync response message is invalid")
244   Завершает вызов без значения
248 Объявляет — const TArray<FStormSyncFileModifierInfo> FileModifiers = FStormSyncCoreUtils::GetSyncFileModifiers(PackageNames, RemotePackageDescriptor.Dependencies);
250 Записывает в Message->PackageNames значение PackageNames
251 Записывает в Message->PackageDescriptor значение RemotePackageDescriptor
252 Записывает в Message->Modifiers значение FileModifiers
254 Записывает в Message->HostName значение FStormSyncTransportNetworkUtils::GetServerName()
255 Записывает в Message->HostAddress значение FStormSyncTransportNetworkUtils::GetCurrentTcpServerEndpointAddress()
256 Записывает в Message->HostAdapterAddresses значение FStormSyncTransportNetworkUtils::GetLocalAdapterAddresses()
258 Вызывает UE_LOGF(LogStormSyncServer, Display, "FStormSyncTransportServerEndpoint::SendSyncResponse - Sending back to %ls sync response: %ls", *RemoteAddress.ToString(), *Message->ToString())
259 Если (FileModifiers.IsEmpty())
261   Вызывает UE_LOGF(LogStormSyncServer, Display, "\tSending back empty list of modifiers, meaning pak are synced.")
264 Вызывает MessageEndpointPtr->Send(Message.Release(), RemoteAddress)
```

<a id="sym-906950"></a>

## FStormSyncTransportServerEndpoint::FStormSyncTransportServerEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 23 · prototype

```
FStormSyncTransportServerEndpoint::FStormSyncTransportServerEndpoint()
```

[Разбор связанной реализации](symbols-0907.md#sym-906931)

<a id="sym-906951"></a>

## FStormSyncTransportServerEndpoint::StartTcpListener

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 28 · prototype

```
bool FStormSyncTransportServerEndpoint::StartTcpListener(const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0907.md#sym-906933)

Комментарий исходника

```
Creates and starts tcp listener
```

<a id="sym-906952"></a>

## FStormSyncTransportServerEndpoint::StartTcpListener

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 31 · prototype

```
bool FStormSyncTransportServerEndpoint::StartTcpListener()
```

[Разбор связанной реализации](symbols-0907.md#sym-906935)

Комментарий исходника

```
Creates and starts tcp listener with endpoint configured in project settings
```

<a id="sym-906953"></a>

## FStormSyncTransportServerEndpoint::IsRunning

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 34 · prototype

```
bool FStormSyncTransportServerEndpoint::IsRunning() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906936)

Комментарий исходника

```
Returns whether message endpoint is currently active
```

<a id="sym-906954"></a>

## FStormSyncTransportServerEndpoint::IsTcpServerActive

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 37 · prototype

```
bool FStormSyncTransportServerEndpoint::IsTcpServerActive() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906937)

Комментарий исходника

```
Returns whether underlying FTcpListener has been created, is currently active and listening for incoming connections
```

<a id="sym-906955"></a>

## FStormSyncTransportServerEndpoint::GetTcpServerEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 40 · prototype

```
FString FStormSyncTransportServerEndpoint::GetTcpServerEndpointAddress() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906938)

Комментарий исходника

```
Returns endpoint address tcp server is currently listening on (ip:port), empty string otherwise (if not active / listening)
```

<a id="sym-906956"></a>

## FStormSyncTransportServerEndpoint::GetMessageEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 43 · prototype

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FStormSyncTransportServerEndpoint::GetMessageEndpoint() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906939)

Комментарий исходника

```
Returns underlying message endpoint
```

<a id="sym-906957"></a>

## FStormSyncTransportServerEndpoint::InitializeMessaging

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 47 · prototype

```
void FStormSyncTransportServerEndpoint::InitializeMessaging(const FString & InEndpointFriendlyName=TEXT ("Default"))
```

[Разбор связанной реализации](symbols-0907.md#sym-906940)

Комментарий исходника

```
Initializes the message endpoint.
```

<a id="sym-906958"></a>

## FStormSyncTransportServerEndpoint::ShutdownMessaging

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 51 · prototype

```
void FStormSyncTransportServerEndpoint::ShutdownMessaging()
```

[Разбор связанной реализации](symbols-0907.md#sym-906941)

Комментарий исходника

```
Shutdown the message endpoint.
```

<a id="sym-906959"></a>

## FStormSyncTransportServerEndpoint::ShutdownTcpListener

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 54 · prototype

```
void FStormSyncTransportServerEndpoint::ShutdownTcpListener()
```

[Разбор связанной реализации](symbols-0907.md#sym-906942)

Комментарий исходника

```
Shutdown the tcp server listener.
```

<a id="sym-906960"></a>

## FStormSyncTransportServerEndpoint::HandlePingMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 71 · prototype

```
void FStormSyncTransportServerEndpoint::HandlePingMessage(const FStormSyncTransportPingMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906943)

Комментарий исходника

```
Callback handler to receive FStormSyncTransportPingMessage messages
```

<a id="sym-906961"></a>

## FStormSyncTransportServerEndpoint::HandlePongMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 74 · prototype

```
void FStormSyncTransportServerEndpoint::HandlePongMessage(const FStormSyncTransportPongMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906944)

Комментарий исходника

```
Callback handler to receive FStormSyncTransportPongMessage messages
```

<a id="sym-906962"></a>

## FStormSyncTransportServerEndpoint::HandleReceivedTcpBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 77 · prototype

```
void FStormSyncTransportServerEndpoint::HandleReceivedTcpBuffer(const FIPv4Endpoint & InEndpoint,const TSharedPtr<FSocket> & InSocket,const FStormSyncBufferPtr & InBuffer)
```

[Разбор связанной реализации](symbols-0907.md#sym-906945)

Комментарий исходника

```
Callback handler executed when a buffer is fully received over tcp socket and ready to be extracted
```

<a id="sym-906963"></a>

## FStormSyncTransportServerEndpoint::HandleSyncRequestMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 80 · prototype

```
void FStormSyncTransportServerEndpoint::HandleSyncRequestMessage(const FStormSyncTransportSyncRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext)
```

[Разбор связанной реализации](symbols-0907.md#sym-906947)

Комментарий исходника

```
Callback handler to receive FStormSyncTransportSyncRequest messages
```

<a id="sym-906964"></a>

## FStormSyncTransportServerEndpoint::SendSyncResponse

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerEndpoint.h, строка 83 · prototype

```
void FStormSyncTransportServerEndpoint::SendSyncResponse(const FStormSyncTransportSyncRequest & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906948)

Комментарий исходника

```
Figures out the diffing state between remote package dependencies and local, and sends back a sync (push) response to sender to kick in the transfer process
```

<a id="sym-906965"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogStormSyncServer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-906966"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStormSyncServer,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-906967"></a>

## FStormSyncTransportServerModule::StartupModule

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 19 · function

```
void FStormSyncTransportServerModule::StartupModule()
```

AST · строки 19–38

```
21 Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
24 Объявляет — const bool bIsCommandLineAutoStartDisabled = IsRunningCommandlet() || UE::StormSync::Transport::Private::IsServerAutoStartDisabled();
26 Если (!bIsCommandLineAutoStartDisabled && Settings->IsAutoStartServer())
28   Вызывает ExecuteStartServer({})
31 Вызывает RegisterConsoleCommands()
34 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FStormSyncTransportServerModule::OnPostEngineInit)
36 Вызывает IStormSyncTransportCoreModule::Get().OnGetCurrentTcpServerEndpointAddress().BindRaw(this, &FStormSyncTransportServerModule::GetCurrentTcpServerEndpointAddress)
37 Вызывает IStormSyncTransportCoreModule::Get().OnGetServerEndpointMessageAddress().BindRaw(this, &FStormSyncTransportServerModule::GetServerEndpointMessageAddressId)
```

<a id="sym-906968"></a>

## FStormSyncTransportServerModule::ShutdownModule

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 40 · function

```
void FStormSyncTransportServerModule::ShutdownModule()
```

AST · строки 40–67

```
42 Если (IStormSyncTransportCoreModule::IsAvailable())
44   Вызывает IStormSyncTransportCoreModule::Get().OnGetCurrentTcpServerEndpointAddress().Unbind()
45   Вызывает IStormSyncTransportCoreModule::Get().OnGetServerEndpointMessageAddress().Unbind()
48 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
50 Если (ServerEndpoint.IsValid())
52   Вызывает ServerEndpoint.Reset()
53   Вызывает FStormSyncCoreDelegates::OnStormSyncServerStopped.Broadcast()
56 Если (HeartbeatEmitter.IsValid())
58   Вызывает HeartbeatEmitter->Exit()
61 Если (DiscoveryManager.IsValid())
63   Вызывает DiscoveryManager->Stop()
66 Вызывает UnregisterConsoleCommands()
```

<a id="sym-906969"></a>

## FStormSyncTransportServerModule::StartDiscoveryManager

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 69 · function

```
void FStormSyncTransportServerModule::StartDiscoveryManager()
```

AST · строки 69–73

```
71 Вызывает ConditionalStartHeartBeatEmitter()
72 Вызывает ConditionalStartDiscoveryManager()
```

<a id="sym-906970"></a>

## FStormSyncTransportServerModule::StartServerEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 75 · function

```
void FStormSyncTransportServerModule::StartServerEndpoint(const FString & InEndpointFriendlyName)
```

AST · строки 75–104

```
77 Вызывает StartDiscoveryManager()
79 Если (!ServerEndpoint.IsValid())
81   Записывает в ServerEndpoint значение CreateServerLocalEndpoint(TEXT("Server"))
82   Если (!ServerEndpoint.IsValid())
84     Вызывает UE_LOGF(LogStormSyncServer, Error, "FStormSyncTransportServerModule::StartServerEndpoint - Failed to create Server Local Endpoint")
85     Завершает вызов без значения
89 Если (IsRunning())
91   Вызывает UE_LOGF(LogStormSyncServer, Warning, "FStormSyncTransportServerModule::StartServerEndpoint - Server endpoint TCP listener already running")
92   Завершает вызов без значения
95 Если (ServerEndpoint->StartTcpListener() && IsRunning())
97   Вызывает FStormSyncCoreDelegates::OnStormSyncServerStarted.Broadcast()
100 Если (bEngineInitComplete)
102   Вызывает PublishPingMessage()
```

<a id="sym-906971"></a>

## FStormSyncTransportServerModule::CreateServerLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 106 · function

```
TSharedPtr<IStormSyncTransportServerLocalEndpoint> FStormSyncTransportServerModule::CreateServerLocalEndpoint(const FString & InEndpointFriendlyName) const
```

AST · строки 106–112

```
108 Объявляет — TSharedPtr<FStormSyncTransportServerEndpoint, ESPMode::ThreadSafe> Endpoint = MakeShared<FStormSyncTransportServerEndpoint>();
109 Вызывает check(Endpoint.IsValid())
110 Вызывает Endpoint->InitializeMessaging(InEndpointFriendlyName)
111 Возвращает Endpoint
```

<a id="sym-906972"></a>

## FStormSyncTransportServerModule::GetServerEndpointMessageAddressId

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 114 · function

```
FString FStormSyncTransportServerModule::GetServerEndpointMessageAddressId() const
```

AST · строки 114–117

```
116 Возвращает ServerEndpoint.IsValid() && ServerEndpoint->IsRunning() ? ServerEndpoint->GetMessageEndpoint()->GetAddress().ToString() : TEXT("")
```

<a id="sym-906973"></a>

## FStormSyncTransportServerModule::GetDiscoveryManagerMessageAddressId

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 119 · function

```
FString FStormSyncTransportServerModule::GetDiscoveryManagerMessageAddressId() const
```

AST · строки 119–122

```
121 Возвращает DiscoveryManager.IsValid() ? DiscoveryManager->GetMessageEndpoint()->GetAddress().ToString() : TEXT("")
```

<a id="sym-906974"></a>

## FStormSyncTransportServerModule::GetHeartbeatEmitter

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 124 · function

```
FStormSyncHeartbeatEmitter & FStormSyncTransportServerModule::GetHeartbeatEmitter() const
```

Границы Ctags · строки 124–127

```
126 Возвращает *HeartbeatEmitter
```

<a id="sym-906975"></a>

## FStormSyncTransportServerModule::IsRunning

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 129 · function

```
bool FStormSyncTransportServerModule::IsRunning() const
```

AST · строки 129–132

```
131 Возвращает ServerEndpoint.IsValid() && ServerEndpoint->IsRunning() && ServerEndpoint->IsTcpServerActive()
```

<a id="sym-906976"></a>

## FStormSyncTransportServerModule::GetServerStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 134 · function

```
bool FStormSyncTransportServerModule::GetServerStatus(FText & OutStatusText) const
```

AST · строки 134–157

```
136 Если (!ServerEndpoint.IsValid())
138   Записывает в OutStatusText значение LOCTEXT("ServerStatusEndpointInvalid", "Server is not active.")
139   Возвращает false
142 Объявляет — const bool bIsRunning = ServerEndpoint->IsRunning() && ServerEndpoint->IsTcpServerActive();
144 Если (bIsRunning)
146   Записывает в OutStatusText значение FText::Format( LOCTEXT("ServerStatusEndpointRunning", "Server is currently running and listening for incoming connections on {0}"), FText::FromString(ServerEndpoint->GetTcpServerEndpointAddress()) )
151 Иначе
153   Записывает в OutStatusText значение LOCTEXT("ServerStatusEndpointNotRunning", "Server is not running.")
156 Возвращает bIsRunning
```

<a id="sym-906977"></a>

## FStormSyncTransportServerModule::GetCurrentTcpServerEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 159 · function

```
FString FStormSyncTransportServerModule::GetCurrentTcpServerEndpointAddress() const
```

AST · строки 159–162

```
161 Возвращает ServerEndpoint ? ServerEndpoint->GetTcpServerEndpointAddress() : FString()
```

<a id="sym-906978"></a>

## FStormSyncTransportServerModule::ConditionalStartHeartBeatEmitter

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 164 · function

```
void FStormSyncTransportServerModule::ConditionalStartHeartBeatEmitter()
```

AST · строки 164–170

```
166 Если (!HeartbeatEmitter)
168   Записывает в HeartbeatEmitter значение MakeUnique<FStormSyncHeartbeatEmitter>()
```

<a id="sym-906979"></a>

## FStormSyncTransportServerModule::ConditionalStartDiscoveryManager

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 172 · function

```
void FStormSyncTransportServerModule::ConditionalStartDiscoveryManager()
```

AST · строки 172–190

```
174 Если (!DiscoveryManager)
176   Объявляет — const UStormSyncTransportSettings* Settings = GetDefault<UStormSyncTransportSettings>();
178   Записывает в DiscoveryManager значение MakeUnique<FStormSyncDiscoveryManager>( Settings->GetMessageBusHeartbeatTimeout(), Settings->GetMessageBusTimeBeforeRemovingInactiveSource(), Settings->GetDiscoveryManagerTickInterval(), Settings->IsDiscoveryPeriodicPublishEnabled() )
185   Если (bEngineInitComplete)
187     Вызывает PublishConnectMessage()
```

<a id="sym-906980"></a>

## FStormSyncTransportServerModule::RegisterConsoleCommands

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 192 · function

```
void FStormSyncTransportServerModule::RegisterConsoleCommands()
```

AST · строки 192–238

```
194 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSync.Server.Start"), TEXT("Starts Storm Sync Server"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FStormSyncTransportServerModule::ExecuteStartServer), ECVF_Default ))
201 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSync.Server.Stop"), TEXT("Stops Storm Sync Server"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FStormSyncTransportServerModule::ExecuteStopServer), ECVF_Default ))
208 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSync.Server.Status"), TEXT("Prints Storm Sync Server status"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FStormSyncTransportServerModule::ExecuteServerStatus), ECVF_Default ))
215 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSync.Server.Debug"), TEXT("Prints out server address enpoint id to the console"), FConsoleCommandWithArgsDelegate::CreateLambda([this](const TArray<FString>& Args) { const FString AddressId = GetServerEndpointMessageAddressId(); UE_LOGF(LogStormSyncServer, Display, "StormSync.Server.Debug - EndpointId: %ls", *AddressId); }), ECVF_Default ))
226 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("StormSync.Discovery.Wakeup"), TEXT("Send a wakeup request through discovery manager."), FConsoleCommandWithArgsDelegate::CreateLambda([this](const TArray<FString>& Args) { if (DiscoveryManager) { DiscoveryManager->SendWakeUp(); } }), ECVF_Default ))
```

<a id="sym-906981"></a>

## FStormSyncTransportServerModule::RegisterConsoleCommands::__anone2685f300102

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 219 · function

```
FStormSyncTransportServerModule::RegisterConsoleCommands::__anone2685f300102(const TArray<FString>& Args)
```

Лямбда AST · строки 219–222

```
218 Захват лямбды — [this]
220 Объявляет — const FString AddressId = GetServerEndpointMessageAddressId();
221 Вызывает UE_LOGF(LogStormSyncServer, Display, "StormSync.Server.Debug - EndpointId: %ls", *AddressId)
```

<a id="sym-906982"></a>

## FStormSyncTransportServerModule::RegisterConsoleCommands::__anone2685f300202

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 230 · function

```
FStormSyncTransportServerModule::RegisterConsoleCommands::__anone2685f300202(const TArray<FString>& Args)
```

Лямбда AST · строки 230–235

```
229 Захват лямбды — [this]
231 Если (DiscoveryManager)
233   Вызывает DiscoveryManager->SendWakeUp()
```

<a id="sym-906983"></a>

## FStormSyncTransportServerModule::UnregisterConsoleCommands

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 240 · function

```
void FStormSyncTransportServerModule::UnregisterConsoleCommands()
```

AST · строки 240–248

```
242 Перебор — for (IConsoleObject* Cmd : ConsoleCommands)
244   Вызывает IConsoleManager::Get().UnregisterConsoleObject(Cmd)
247 Вызывает ConsoleCommands.Empty()
```

<a id="sym-906984"></a>

## FStormSyncTransportServerModule::OnPostEngineInit

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 250 · function

```
void FStormSyncTransportServerModule::OnPostEngineInit()
```

AST · строки 250–263

```
252 Вызывает UE_LOGF(LogStormSyncServer, Verbose, "FStormSyncTransportServerModule::OnPostEngineInit - Publish ping messages for discover manager and server endpoint ...")
254 Записывает в bEngineInitComplete значение true
259 Вызывает PublishConnectMessage()
262 Вызывает PublishPingMessage()
```

<a id="sym-906985"></a>

## FStormSyncTransportServerModule::PublishConnectMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 265 · function

```
void FStormSyncTransportServerModule::PublishConnectMessage() const
```

AST · строки 265–271

```
267 Если (DiscoveryManager.IsValid())
269   Вызывает DiscoveryManager->PublishConnectMessage()
```

<a id="sym-906986"></a>

## FStormSyncTransportServerModule::PublishPingMessage

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 273 · function

```
void FStormSyncTransportServerModule::PublishPingMessage() const
```

AST · строки 273–284

```
275 Если (ServerEndpoint.IsValid())
277   Объявляет — const TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = ServerEndpoint->GetMessageEndpoint();
278   Объявляет — TUniquePtr<FStormSyncTransportPingMessage> Message(FMessageEndpoint::MakeMessage<FStormSyncTransportPingMessage>());
279   Если (MessageEndpoint.IsValid() && Message.IsValid())
281     Вызывает MessageEndpoint->Publish(Message.Release())
```

<a id="sym-906987"></a>

## FStormSyncTransportServerModule::ExecuteStartServer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 286 · function

```
void FStormSyncTransportServerModule::ExecuteStartServer(const TArray<FString> & InArgs)
```

AST · строки 286–289

```
288 Вызывает StartServerEndpoint(TEXT("Server"))
```

<a id="sym-906988"></a>

## FStormSyncTransportServerModule::ExecuteStopServer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 291 · function

```
void FStormSyncTransportServerModule::ExecuteStopServer(const TArray<FString> & InArgs)
```

AST · строки 291–302

```
293 Если (ServerEndpoint.IsValid())
295   Вызывает ServerEndpoint.Reset()
296   Вызывает FStormSyncCoreDelegates::OnStormSyncServerStopped.Broadcast()
298 Иначе
300   Вызывает UE_LOGF(LogStormSyncServer, Warning, "FStormSyncTransportServerModule::ExecuteStopServer - Server endpoint already inactive")
```

<a id="sym-906989"></a>

## FStormSyncTransportServerModule::ExecuteServerStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.cpp, строка 304 · function

```
void FStormSyncTransportServerModule::ExecuteServerStatus(const TArray<FString> & InArgs) const
```

AST · строки 304–310

```
306 Объявляет — FText StatusText;
307 Вызывает GetServerStatus(StatusText)
309 Вызывает UE_LOGF(LogStormSyncServer, Display, "FStormSyncTransportServerModule::ExecuteServerStatus - %ls", *StatusText.ToString())
```

<a id="sym-906990"></a>

## FStormSyncTransportServerModule::StartupModule

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 15 · prototype

```
void FStormSyncTransportServerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0907.md#sym-906967)

<a id="sym-906991"></a>

## FStormSyncTransportServerModule::ShutdownModule

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 16 · prototype

```
void FStormSyncTransportServerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0907.md#sym-906968)

<a id="sym-906992"></a>

## FStormSyncTransportServerModule::StartDiscoveryManager

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 19 · prototype

```
void FStormSyncTransportServerModule::StartDiscoveryManager()
```

[Разбор связанной реализации](symbols-0907.md#sym-906969)

Комментарий исходника

```
~ Begin IStormSyncTransportServerModule
```

<a id="sym-906993"></a>

## FStormSyncTransportServerModule::StartServerEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 20 · prototype

```
void FStormSyncTransportServerModule::StartServerEndpoint(const FString & InEndpointFriendlyName)
```

[Разбор связанной реализации](symbols-0907.md#sym-906970)

<a id="sym-906994"></a>

## FStormSyncTransportServerModule::CreateServerLocalEndpoint

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 21 · prototype

```
TSharedPtr<IStormSyncTransportServerLocalEndpoint> FStormSyncTransportServerModule::CreateServerLocalEndpoint(const FString & InEndpointFriendlyName) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906971)

<a id="sym-906995"></a>

## FStormSyncTransportServerModule::GetServerEndpointMessageAddressId

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 22 · prototype

```
FString FStormSyncTransportServerModule::GetServerEndpointMessageAddressId() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906972)

<a id="sym-906996"></a>

## FStormSyncTransportServerModule::GetDiscoveryManagerMessageAddressId

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 23 · prototype

```
FString FStormSyncTransportServerModule::GetDiscoveryManagerMessageAddressId() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906973)

<a id="sym-906997"></a>

## FStormSyncTransportServerModule::GetHeartbeatEmitter

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 24 · prototype

```
FStormSyncHeartbeatEmitter & FStormSyncTransportServerModule::GetHeartbeatEmitter() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906974)

<a id="sym-906998"></a>

## FStormSyncTransportServerModule::IsRunning

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 25 · prototype

```
bool FStormSyncTransportServerModule::IsRunning() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906975)

<a id="sym-906999"></a>

## FStormSyncTransportServerModule::GetServerStatus

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 26 · prototype

```
bool FStormSyncTransportServerModule::GetServerStatus(FText & OutStatusText) const
```

[Разбор связанной реализации](symbols-0907.md#sym-906976)

<a id="sym-907000"></a>

## FStormSyncTransportServerModule::GetCurrentTcpServerEndpointAddress

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/Private/StormSyncTransportServerModule.h, строка 31 · prototype

```
FString FStormSyncTransportServerModule::GetCurrentTcpServerEndpointAddress() const
```

[Разбор связанной реализации](symbols-0907.md#sym-906977)

Комментарий исходника

```
Returns the current address (ip:port) the tcp server is bound to.
```

