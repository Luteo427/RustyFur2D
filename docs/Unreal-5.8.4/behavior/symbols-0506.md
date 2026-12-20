# Записи 505001–506000

[По модулям](README.md) · [Предыдущий том](symbols-0505.md) · [Следующий том](symbols-0507.md)

<a id="sym-505001"></a>

## FLiveLinkFaceSourceModule::ShutdownModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSourceModule.h, строка 13 · prototype

```
void FLiveLinkFaceSourceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0505.md#sym-504999)

<a id="sym-505002"></a>

## FLiveLinkFaceSourceModule::StartupModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSourceModule.h, строка 14 · prototype

```
void FLiveLinkFaceSourceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0505.md#sym-505000)

<a id="sym-505003"></a>

## ULiveLinkFaceSourceSettings::Init

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSourceSettings.cpp, строка 11 · function

```
void ULiveLinkFaceSourceSettings::Init(FLiveLinkFaceSource * InSource,const FString & InConnectionString)
```

AST с фрагментами · строки 11–38

```
13 Записывает в Source значение InSource
15 Если (InConnectionString.IsEmpty())
17   Завершает вызов без значения
20 Объявляет — FString ParsedAddress, PortString;
21 Объявляет — const bool bSplitSuccess = InConnectionString.Split(TEXT(":"), &ParsedAddress, &PortString);
23 Если (!bSplitSuccess)
25   Вызывает UE_LOGF(LogLiveLinkFaceSource, Error, "Failed to extract address and port from connection string: '%ls'", *InConnectionString)
29 Объявляет — const bool bIsIntegerPortString = PortString.IsNumeric() && !PortString.Contains(".");
30 Если (!bIsIntegerPortString)
32   Вызывает UE_LOGF(LogLiveLinkFaceSource, Error, "Port string '%ls' contains non-integer characters.", *PortString)
36 Записывает в Address значение ParsedAddress
37 Записывает в Port значение FCString::Atoi(*PortString)
```

<a id="sym-505004"></a>

## ULiveLinkFaceSourceSettings::SetAddress

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSourceSettings.cpp, строка 40 · function

```
void ULiveLinkFaceSourceSettings::SetAddress(const FString & InAddress)
```

Выполняет присваивание Address из InAddress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в Address значение InAddress
```

<a id="sym-505005"></a>

## ULiveLinkFaceSourceSettings::SetPort

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSourceSettings.cpp, строка 45 · function

```
void ULiveLinkFaceSourceSettings::SetPort(const uint16 InPort)
```

Выполняет присваивание Port из InPort. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в Port значение InPort
```

<a id="sym-505006"></a>

## ULiveLinkFaceSourceSettings::SetSubjectName

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSourceSettings.cpp, строка 50 · function

```
void ULiveLinkFaceSourceSettings::SetSubjectName(const FString & InSubjectName)
```

Выполняет присваивание SubjectName из InSubjectName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в SubjectName значение InSubjectName
```

<a id="sym-505007"></a>

## ULiveLinkFaceSourceSettings::RequestConnect

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSourceSettings.cpp, строка 55 · function

```
bool ULiveLinkFaceSourceSettings::RequestConnect()
```

AST · строки 55–69

```
57 Вызывает check(Source)
59 Если (!IsAddressValid())
61   Возвращает false
64 Вызывает Source->Connect(this)
66 Вызывает UpdateConnectionString()
68 Возвращает true
```

<a id="sym-505008"></a>

## ULiveLinkFaceSourceSettings::IsAddressValid

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSourceSettings.cpp, строка 71 · function

```
bool ULiveLinkFaceSourceSettings::IsAddressValid() const
```

AST · строки 71–76

```
73 Объявляет — const FRegexPattern RegexPattern = FRegexPattern(IPAddressRegex);
74 Объявляет — FRegexMatcher RegexMatcher(RegexPattern, Address);
75 Возвращает RegexMatcher.FindNext()
```

<a id="sym-505009"></a>

## ULiveLinkFaceSourceSettings::GetAddress

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSourceSettings.cpp, строка 78 · function

```
const FString & ULiveLinkFaceSourceSettings::GetAddress() const
```

Границы Ctags · строки 78–81

```
80 Возвращает Address
```

<a id="sym-505010"></a>

## ULiveLinkFaceSourceSettings::GetPort

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSourceSettings.cpp, строка 83 · function

```
const uint16 ULiveLinkFaceSourceSettings::GetPort() const
```

AST · строки 83–86

```
85 Возвращает Port
```

<a id="sym-505011"></a>

## ULiveLinkFaceSourceSettings::GetSubjectName

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSourceSettings.cpp, строка 88 · function

```
const FString & ULiveLinkFaceSourceSettings::GetSubjectName() const
```

Границы Ctags · строки 88–91

```
90 Возвращает SubjectName
```

<a id="sym-505012"></a>

## ULiveLinkFaceSourceSettings::UpdateConnectionString

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSourceSettings.cpp, строка 93 · function

```
void ULiveLinkFaceSourceSettings::UpdateConnectionString()
```

AST · строки 93–96

```
95 Записывает в ConnectionString значение FString::Format(TEXT("{0}:{1}"),{ Address, Port })
```

<a id="sym-505013"></a>

## ULiveLinkFaceSubjectSettings::SetHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSubjectSettings.cpp, строка 10 · function

```
void ULiveLinkFaceSubjectSettings::SetHeadOrientation(bool bInHeadOrientation)
```

Выполняет присваивание bHeadOrientation из bInHeadOrientation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в bHeadOrientation значение bInHeadOrientation
```

<a id="sym-505014"></a>

## ULiveLinkFaceSubjectSettings::GetHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSubjectSettings.cpp, строка 15 · function

```
void ULiveLinkFaceSubjectSettings::GetHeadOrientation(bool & bOutHeadOrientation) const
```

Выполняет присваивание bOutHeadOrientation из bHeadOrientation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в bOutHeadOrientation значение bHeadOrientation
```

<a id="sym-505015"></a>

## ULiveLinkFaceSubjectSettings::SetHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSubjectSettings.cpp, строка 20 · function

```
void ULiveLinkFaceSubjectSettings::SetHeadTranslation(bool bInHeadTranslation)
```

Выполняет присваивание bHeadTranslation из bInHeadTranslation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в bHeadTranslation значение bInHeadTranslation
```

<a id="sym-505016"></a>

## ULiveLinkFaceSubjectSettings::GetHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSubjectSettings.cpp, строка 25 · function

```
void ULiveLinkFaceSubjectSettings::GetHeadTranslation(bool & bOutHeadTranslation) const
```

Выполняет присваивание bOutHeadTranslation из bHeadTranslation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в bOutHeadTranslation значение bHeadTranslation
```

<a id="sym-505017"></a>

## ULiveLinkFaceSubjectSettings::SetHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSubjectSettings.h, строка 20 · prototype

```
void ULiveLinkFaceSubjectSettings::SetHeadOrientation(bool HeadOrientation)
```

[Разбор связанной реализации](symbols-0506.md#sym-505013)

<a id="sym-505018"></a>

## ULiveLinkFaceSubjectSettings::GetHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSubjectSettings.h, строка 23 · prototype

```
void ULiveLinkFaceSubjectSettings::GetHeadOrientation(bool & HeadOrientation) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505014)

<a id="sym-505019"></a>

## ULiveLinkFaceSubjectSettings::SetHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSubjectSettings.h, строка 29 · prototype

```
void ULiveLinkFaceSubjectSettings::SetHeadTranslation(bool HeadTranslation)
```

[Разбор связанной реализации](symbols-0506.md#sym-505015)

<a id="sym-505020"></a>

## ULiveLinkFaceSubjectSettings::GetHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Private/LiveLinkFaceSubjectSettings.h, строка 32 · prototype

```
void ULiveLinkFaceSubjectSettings::GetHeadTranslation(bool & HeadTranslation) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505016)

<a id="sym-505021"></a>

## ULiveLinkFaceSourceBlueprint::CreateLiveLinkFaceSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Public/LiveLinkFaceSourceBlueprint.h, строка 21 · prototype

```
void ULiveLinkFaceSourceBlueprint::CreateLiveLinkFaceSource(FLiveLinkSourceHandle & LiveLinkFaceSource,bool & Succeeded)
```

[Разбор связанной реализации](symbols-0505.md#sym-504987)

<a id="sym-505022"></a>

## ULiveLinkFaceSourceBlueprint::Connect

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Public/LiveLinkFaceSourceBlueprint.h, строка 24 · prototype

```
void ULiveLinkFaceSourceBlueprint::Connect(const FLiveLinkSourceHandle & LiveLinkFaceSource,const FString & SubjectName,const FString & Address,bool & Succeeded,int32 Port=14785)
```

[Разбор связанной реализации](symbols-0505.md#sym-504988)

<a id="sym-505023"></a>

## ULiveLinkFaceSourceSettings::Init

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Public/LiveLinkFaceSourceSettings.h, строка 20 · prototype

```
void ULiveLinkFaceSourceSettings::Init(FLiveLinkFaceSource * InSource,const FString & InConnectionString)
```

[Разбор связанной реализации](symbols-0506.md#sym-505003)

Комментарий исходника

```
Initialize the source settings with the owning source and a connection string in the format 'ADDRESS:PORT' *
```

<a id="sym-505024"></a>

## ULiveLinkFaceSourceSettings::SetAddress

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Public/LiveLinkFaceSourceSettings.h, строка 23 · prototype

```
void ULiveLinkFaceSourceSettings::SetAddress(const FString & InAddress)
```

[Разбор связанной реализации](symbols-0506.md#sym-505004)

Комментарий исходника

```
Update the stored address value *
```

<a id="sym-505025"></a>

## ULiveLinkFaceSourceSettings::SetPort

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Public/LiveLinkFaceSourceSettings.h, строка 26 · prototype

```
void ULiveLinkFaceSourceSettings::SetPort(const uint16 InPort)
```

[Разбор связанной реализации](symbols-0506.md#sym-505005)

Комментарий исходника

```
Update the stored port value *
```

<a id="sym-505026"></a>

## ULiveLinkFaceSourceSettings::SetSubjectName

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Public/LiveLinkFaceSourceSettings.h, строка 29 · prototype

```
void ULiveLinkFaceSourceSettings::SetSubjectName(const FString & InSubjectName)
```

[Разбор связанной реализации](symbols-0506.md#sym-505006)

Комментарий исходника

```
Update the stored subject name value *
```

<a id="sym-505027"></a>

## ULiveLinkFaceSourceSettings::RequestConnect

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Public/LiveLinkFaceSourceSettings.h, строка 32 · prototype

```
bool ULiveLinkFaceSourceSettings::RequestConnect()
```

[Разбор связанной реализации](symbols-0506.md#sym-505007)

Комментарий исходника

```
Request the owning Live Link source to connect to the server *
```

<a id="sym-505028"></a>

## ULiveLinkFaceSourceSettings::IsAddressValid

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Public/LiveLinkFaceSourceSettings.h, строка 35 · prototype

```
bool ULiveLinkFaceSourceSettings::IsAddressValid() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505008)

Комментарий исходника

```
Check whether the stored address is valid *
```

<a id="sym-505029"></a>

## ULiveLinkFaceSourceSettings::GetAddress

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Public/LiveLinkFaceSourceSettings.h, строка 38 · prototype

```
const FString & ULiveLinkFaceSourceSettings::GetAddress() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505009)

Комментарий исходника

```
Get the stored address value *
```

<a id="sym-505030"></a>

## ULiveLinkFaceSourceSettings::GetPort

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Public/LiveLinkFaceSourceSettings.h, строка 41 · prototype

```
const uint16 ULiveLinkFaceSourceSettings::GetPort() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505010)

Комментарий исходника

```
Get the stored port value *
```

<a id="sym-505031"></a>

## ULiveLinkFaceSourceSettings::GetSubjectName

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Public/LiveLinkFaceSourceSettings.h, строка 44 · prototype

```
const FString & ULiveLinkFaceSourceSettings::GetSubjectName() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505011)

Комментарий исходника

```
Get the store subject name value *
```

<a id="sym-505032"></a>

## ULiveLinkFaceSourceSettings::UpdateConnectionString

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSource/Public/LiveLinkFaceSourceSettings.h, строка 55 · prototype

```
void ULiveLinkFaceSourceSettings::UpdateConnectionString()
```

[Разбор связанной реализации](symbols-0506.md#sym-505012)

<a id="sym-505033"></a>

## FLiveLinkFaceSourceCustomization::FLiveLinkFaceSourceCustomization

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 17 · function

```
FLiveLinkFaceSourceCustomization::FLiveLinkFaceSourceCustomization()
```

AST · строки 17–45

```
18 Инициализирует — : LiveLinkFaceDiscovery(MakeShared<FLiveLinkFaceDiscovery>())
20 Вызывает LiveLinkFaceDiscovery->OnServersUpdated.BindLambda([this](const TSet<FLiveLinkFaceDiscovery::FServer>& InServers) { ListServers.Reset(); for (const FLiveLinkFaceDiscovery::FServer& Server : InServers) { ListServers.Add(MakeShared<FLiveLinkFaceDiscovery::FServer>(Server)); } ListServers.Sort([](const TSharedPtr<FLiveLinkFaceDiscovery::FServer>& Server1, const TSharedPtr<FLiveLinkFaceDiscovery::FServer>& Server2) { if (Server1->Name == Server2->Name) { return Server1->Id < Server2->Id; } else { return Server1->Name < Server2->Name; } }); if (DiscoveryPanel.IsValid()) { DiscoveryPanel->Refresh(); } })
44 Вызывает LiveLinkFaceDiscovery->Start()
```

<a id="sym-505034"></a>

## FLiveLinkFaceSourceCustomization::FLiveLinkFaceSourceCustomization::__anone162c2580102

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 21 · function

```
FLiveLinkFaceSourceCustomization::FLiveLinkFaceSourceCustomization::__anone162c2580102(const TSet<FLiveLinkFaceDiscovery::FServer>& InServers)
```

Лямбда AST · строки 21–43

```
20 Захват лямбды — [this]
22 Вызывает ListServers.Reset()
23 Перебор — for (const FLiveLinkFaceDiscovery::FServer& Server : InServers)
25   Вызывает ListServers.Add(MakeShared<FLiveLinkFaceDiscovery::FServer>(Server))
27 Вызывает ListServers.Sort([](const TSharedPtr<FLiveLinkFaceDiscovery::FServer>& Server1, const TSharedPtr<FLiveLinkFaceDiscovery::FServer>& Server2) { if (Server1->Name == Server2->Name) { return Server1->Id < Server2->Id; } else { return Server1->Name < Server2->Name; } })
39 Если (DiscoveryPanel.IsValid())
41   Вызывает DiscoveryPanel->Refresh()
```

<a id="sym-505035"></a>

## FLiveLinkFaceSourceCustomization::FLiveLinkFaceSourceCustomization::__anone162c2580102::__anone162c2580202

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 28 · function

```
FLiveLinkFaceSourceCustomization::FLiveLinkFaceSourceCustomization::__anone162c2580102::__anone162c2580202(const TSharedPtr<FLiveLinkFaceDiscovery::FServer>& Server1, const TSharedPtr<FLiveLinkFaceDiscovery::FServer>& Server2)
```

Лямбда AST · строки 28–37

```
27 Захват лямбды — []
29 Если (Server1->Name == Server2->Name)
31   Возвращает Server1->Id < Server2->Id
33 Иначе
35   Возвращает Server1->Name < Server2->Name
```

<a id="sym-505036"></a>

## FLiveLinkFaceSourceCustomization::~FLiveLinkFaceSourceCustomization

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 47 · function

```
FLiveLinkFaceSourceCustomization::~FLiveLinkFaceSourceCustomization()
```

AST · строки 47–51

```
49 Вызывает LiveLinkFaceDiscovery->OnServersUpdated.Unbind()
50 Вызывает LiveLinkFaceDiscovery->Stop()
```

<a id="sym-505037"></a>

## FLiveLinkFaceSourceCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 53 · function

```
void FLiveLinkFaceSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 53–185

```
55 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
56 Вызывает InDetailBuilder.GetObjectsBeingCustomized(Objects)
57 Вызывает check(Objects.Num() == 1)
58 Объявляет — ULiveLinkFaceSourceSettings* Settings = Cast<ULiveLinkFaceSourceSettings>(Objects[0]);
60 Объявляет — IDetailCategoryBuilder& CategoryBuilder = InDetailBuilder.EditCategory("Server", LOCTEXT("Server", "Server"), ECategoryPriority::Important);
62 Записывает в DiscoveryPanel значение SNew(SLiveLinkFaceDiscoveryPanel) .Servers(&ListServers) .OnServerSingleClicked_Lambda([this, Settings](const FString& InServerHost, const uint16 InServerPort) { Settings->SetAddress(InServerHost); Settings->SetPort(InServerPort); Validate(Settings); }) .OnServerDoubleClicked_Lambda([this, Settings](const FString& InServerHost, const uint16 InServerPort) { Settings->SetAddress(InServerHost); Settings->SetPort(InServerPort); if (Validate(Settings)) { Settings->RequestConnect(); } })
80 Операция — CategoryBuilder.AddCustomRow(LOCTEXT("Discovery", "Discovery")) .WholeRowContent() [ DiscoveryPanel.ToSharedRef() ]
86 Записывает в AddressTextBox значение SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([Settings] { return FText::FromString(Settings->GetAddress()); }) .OnTextChanged_Lambda([this, Settings](const FText& InAddress) { Settings->SetAddress(InAddress.ToString()); Validate(Settings); })
99 Объявляет — const FText AddressLabel = LOCTEXT("Address", "Address");
100 Операция — CategoryBuilder.AddCustomRow(AddressLabel) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("AddressTooltip", "The network address of the server.")) .Text(AddressLabel) ] .ValueContent() [ AddressTextBox.ToSharedRef() ]
113 Записывает в PortEntryBox значение SNew(SNumericEntryBox<uint16>) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value_Lambda([Settings] { return Settings->GetPort(); }) .OnValueChanged_Lambda([this, Settings](const uint16 InPort) { Settings->SetPort(InPort); Validate(Settings); })
125 Объявляет — const FText PortLabel = LOCTEXT("Port", "Port");
126 Операция — CategoryBuilder.AddCustomRow(PortLabel) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("PortTooltip", "The control port of the server.")) .Text(PortLabel) ] .ValueContent() [ PortEntryBox.ToSharedRef() ]
139 Записывает в SubjectNameTextBox значение SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([Settings] { return FText::FromString(Settings->GetSubjectName()); }) .OnTextChanged_Lambda([this, Settings](const FText& InSubjectName) { Settings->SetSubjectName(InSubjectName.ToString()); Validate(Settings); })
151 Объявляет — const FText SubjectNameLabel = LOCTEXT("SubjectName", "Subject Name");
152 Операция — CategoryBuilder.AddCustomRow(SubjectNameLabel) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("SubjectNameTooltip", "The subject name to assign to this animation stream.")) .Text(SubjectNameLabel) ] .ValueContent() [ SubjectNameTextBox.ToSharedRef() ]
165 Записывает в ButtonTextStyle значение FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("ButtonText")
166 Вызывает ButtonTextStyle.SetFont(IDetailLayoutBuilder::GetDetailFont())
168 Операция — CategoryBuilder.AddCustomRow(LOCTEXT("Connect", "Connect")) .ValueContent() [ SNew(SButton) .Text(LOCTEXT("Connect", "Connect")) .TextStyle(&ButtonTextStyle) .HAlign(HAlign_Center) .IsEnabled_Lambda([this] { return bIsConnectEnabled; }) .OnClicked_Lambda([Settings]() { Settings->RequestConnect(); return FReply::Handled(); }) ]
```

<a id="sym-505038"></a>

## FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580302

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 65 · function

```
FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580302(const FString& InServerHost, const uint16 InServerPort)
```

Лямбда AST · строки 65–69

```
64 Захват лямбды — [this, Settings]
66 Вызывает Settings->SetAddress(InServerHost)
67 Вызывает Settings->SetPort(InServerPort)
68 Вызывает Validate(Settings)
```

<a id="sym-505039"></a>

## FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580402

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 71 · function

```
FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580402(const FString& InServerHost, const uint16 InServerPort)
```

Лямбда AST · строки 71–78

```
70 Захват лямбды — [this, Settings]
72 Вызывает Settings->SetAddress(InServerHost)
73 Вызывает Settings->SetPort(InServerPort)
74 Если (Validate(Settings))
76   Вызывает Settings->RequestConnect()
```

<a id="sym-505040"></a>

## FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580502

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 90 · function

```
FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580502
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [Settings]
91 Возвращает FText::FromString(Settings->GetAddress())
```

<a id="sym-505041"></a>

## FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580602

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 94 · function

```
FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580602(const FText& InAddress)
```

Лямбда AST · строки 94–97

```
93 Захват лямбды — [this, Settings]
95 Вызывает Settings->SetAddress(InAddress.ToString())
96 Вызывает Validate(Settings)
```

<a id="sym-505042"></a>

## FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580702

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 116 · function

```
FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580702
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [Settings]
117 Возвращает Settings->GetPort()
```

<a id="sym-505043"></a>

## FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580802

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 120 · function

```
FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580802(const uint16 InPort)
```

Лямбда AST · строки 120–123

```
119 Захват лямбды — [this, Settings]
121 Вызывает Settings->SetPort(InPort)
122 Вызывает Validate(Settings)
```

<a id="sym-505044"></a>

## FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580902

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 142 · function

```
FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580902
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [Settings]
143 Возвращает FText::FromString(Settings->GetSubjectName())
```

<a id="sym-505045"></a>

## FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580a02

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 146 · function

```
FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580a02(const FText& InSubjectName)
```

Лямбда AST · строки 146–149

```
145 Захват лямбды — [this, Settings]
147 Вызывает Settings->SetSubjectName(InSubjectName.ToString())
148 Вызывает Validate(Settings)
```

<a id="sym-505046"></a>

## FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580b02

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 176 · function

```
FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580b02
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [this]
177 Возвращает bIsConnectEnabled
```

<a id="sym-505047"></a>

## FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580c02

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 180 · function

```
FLiveLinkFaceSourceCustomization::CustomizeDetails::__anone162c2580c02()
```

Лямбда AST · строки 180–183

```
179 Захват лямбды — [Settings]
181 Вызывает Settings->RequestConnect()
182 Возвращает FReply::Handled()
```

<a id="sym-505048"></a>

## FLiveLinkFaceSourceCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 187 · function

```
TSharedRef<IDetailCustomization> FLiveLinkFaceSourceCustomization::MakeInstance()
```

AST · строки 187–190

```
189 Возвращает MakeShared<FLiveLinkFaceSourceCustomization>()
```

<a id="sym-505049"></a>

## FLiveLinkFaceSourceCustomization::Validate

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.cpp, строка 192 · function

```
bool FLiveLinkFaceSourceCustomization::Validate(const ULiveLinkFaceSourceSettings * InSettings)
```

AST · строки 192–217

```
194 Объявляет — bool bIsAddressValid = false;
195 Объявляет — bool bIsSubjectValid = false;
197 Если (ensure(IsValid(InSettings)))
199   Записывает в bIsAddressValid значение InSettings->IsAddressValid()
200   Если (!bIsAddressValid)
202     Вызывает AddressTextBox->SetError(LOCTEXT("InvalidAddress", "Invalid address"))
204   Иначе
206     Вызывает AddressTextBox->SetError(TEXT(""))
209   Объявляет — FText InvalidReason;
210   Объявляет — const FName TestSubjectName(InSettings->GetSubjectName());
211   Записывает в bIsSubjectValid значение TestSubjectName.IsValidObjectName(InvalidReason)
212   Вызывает SubjectNameTextBox->SetError(InvalidReason)
215 Записывает в bIsConnectEnabled значение bIsAddressValid && bIsSubjectValid
216 Возвращает bIsConnectEnabled
```

<a id="sym-505050"></a>

## FLiveLinkFaceSourceCustomization::FLiveLinkFaceSourceCustomization

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.h, строка 18 · prototype

```
FLiveLinkFaceSourceCustomization::FLiveLinkFaceSourceCustomization()
```

[Разбор связанной реализации](symbols-0506.md#sym-505033)

<a id="sym-505051"></a>

## FLiveLinkFaceSourceCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.h, строка 22 · prototype

```
void FLiveLinkFaceSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0506.md#sym-505037)

Комментарий исходника

```
Start IDetailCustomization Interface
```

<a id="sym-505052"></a>

## FLiveLinkFaceSourceCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> FLiveLinkFaceSourceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0506.md#sym-505048)

<a id="sym-505053"></a>

## FLiveLinkFaceSourceCustomization::Validate

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceCustomization.h, строка 38 · prototype

```
bool FLiveLinkFaceSourceCustomization::Validate(const ULiveLinkFaceSourceSettings * InSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505049)

<a id="sym-505054"></a>

## FLiveLinkFaceSourceEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceEditorModule.cpp, строка 14 · function

```
void FLiveLinkFaceSourceEditorModule::StartupModule()
```

AST · строки 14–23

```
16 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FLiveLinkFaceSourceEditorModule::PostEngineInit)
17 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FLiveLinkFaceSourceEditorModule::EnginePreExit)
19 Объявляет — const FName& SettingsName = ULiveLinkFaceSourceSettings::StaticClass()->GetFName();
20 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
21 Вызывает PropertyEditorModule.RegisterCustomClassLayout(SettingsName, FOnGetDetailCustomizationInstance::CreateStatic(&FLiveLinkFaceSourceCustomization::MakeInstance))
22 Вызывает ClassesToUnregisterOnShutdown.Add(SettingsName)
```

<a id="sym-505055"></a>

## FLiveLinkFaceSourceEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceEditorModule.cpp, строка 25 · function

```
void FLiveLinkFaceSourceEditorModule::ShutdownModule()
```

AST · строки 25–33

```
27 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
29 Перебор — for (const FName& ClassToUnregisterOnShutdown : ClassesToUnregisterOnShutdown)
31   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(ClassToUnregisterOnShutdown)
```

<a id="sym-505056"></a>

## FLiveLinkFaceSourceEditorModule::PostEngineInit

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceEditorModule.cpp, строка 35 · function

```
void FLiveLinkFaceSourceEditorModule::PostEngineInit()
```

AST · строки 35–48

```
37 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
39   Объявляет — ULiveLinkFaceSourceDefaults* Settings = GetMutableDefault<ULiveLinkFaceSourceDefaults>();
40   Вызывает check(Settings)
42   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Live Link Face", LOCTEXT("LiveLinkFaceSourceSettingsDisplayName", "Live Link Face"), LOCTEXT("LiveLinkFaceSourceSettingsDescription", "Settings for the Live Link Face source."), Settings )
```

<a id="sym-505057"></a>

## FLiveLinkFaceSourceEditorModule::EnginePreExit

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceEditorModule.cpp, строка 50 · function

```
void FLiveLinkFaceSourceEditorModule::EnginePreExit()
```

AST · строки 50–56

```
52 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
54   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Live Link Face")
```

<a id="sym-505058"></a>

## FLiveLinkFaceSourceEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceEditorModule.h, строка 12 · prototype

```
void FLiveLinkFaceSourceEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0506.md#sym-505054)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-505059"></a>

## FLiveLinkFaceSourceEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceEditorModule.h, строка 13 · prototype

```
void FLiveLinkFaceSourceEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0506.md#sym-505055)

<a id="sym-505060"></a>

## FLiveLinkFaceSourceEditorModule::PostEngineInit

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceEditorModule.h, строка 20 · prototype

```
void FLiveLinkFaceSourceEditorModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0506.md#sym-505056)

<a id="sym-505061"></a>

## FLiveLinkFaceSourceEditorModule::EnginePreExit

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/LiveLinkFaceSourceEditorModule.h, строка 21 · prototype

```
void FLiveLinkFaceSourceEditorModule::EnginePreExit()
```

[Разбор связанной реализации](symbols-0506.md#sym-505057)

<a id="sym-505062"></a>

## SProviderPollRow::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.cpp, строка 20 · function

```
SProviderPollRow::SLATE_BEGIN_ARGS(SProviderPollRow)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-505063"></a>

## SProviderPollRow::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.cpp, строка 22 · function

```
SProviderPollRow::SLATE_ARGUMENT(TSharedPtr<FLiveLinkFaceDiscovery::FServer>,Server)
```

Границы Ctags · строки 22–34

```
27 Записывает в Server значение Args._Server
29 Вызывает SMultiColumnTableRow::Construct( FSuperRowType::FArguments() .Padding(FMargin(4.0f, 4.0f)), OwnerTableView )
```

<a id="sym-505064"></a>

## SProviderPollRow::GenerateWidgetForColumn

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.cpp, строка 37 · function

```
TSharedRef<SWidget> SProviderPollRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 37–59

```
39 Если (ColumnName == ServerPollUI::ServerName)
41   Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromString(Server->Name))
45 Иначе
45   Если (ColumnName == ServerPollUI::ServerAddress)
47     Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromString(Server->Address))
51   Иначе
51     Если (ColumnName == ServerPollUI::ServerPort)
53       Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromString(FString::FromInt(Server->ControlPort)))
58 Возвращает SNullWidget::NullWidget
```

<a id="sym-505065"></a>

## SLiveLinkFaceDiscoveryPanel::SLiveLinkFaceDiscoveryPanel

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.cpp, строка 65 · function

```
SLiveLinkFaceDiscoveryPanel::SLiveLinkFaceDiscoveryPanel()
```

AST · строки 65–68

```
66 Инициализирует — : DiscoveryListBorderBrush(FSlateColorBrush(FSlateColor::UseForeground()))
67 Пустое тело функции.
```

<a id="sym-505066"></a>

## SLiveLinkFaceDiscoveryPanel::Construct

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.cpp, строка 70 · function

```
void SLiveLinkFaceDiscoveryPanel::Construct(const FArguments & Args)
```

AST · строки 70–134

```
72 Записывает в OnServerSingleClicked значение Args._OnServerSingleClicked
73 Записывает в OnServerDoubleClicked значение Args._OnServerDoubleClicked
75 Операция — ChildSlot [ SNew(SBox) .Padding(0.0f, 0.0f, 0.0f, 8.0f) .MinDesiredHeight(58.0f) .MaxDesiredHeight(140.0f) [ SAssignNew(ListView, SListView<TSharedPtr<FLiveLinkFaceDiscovery::FServer>>) .ListItemsSource(Args._Servers) .SelectionMode(ESelectionMode::SingleToggle) .OnGenerateRow_Lambda([](const TSharedPtr<FLiveLinkFaceDiscovery::FServer>& Server, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SProviderPollRow, OwnerTable) .Server(Server); }) .OnSelectionChanged_Lambda([this](const TSharedPtr<FLiveLinkFaceDiscovery::FServer>& Server, ESelectInfo::Type SelectionType) { if (Server) { OnServerSingleClicked.ExecuteIfBound(Server->Address, Server->ControlPort); } }) .OnMouseButtonDoubleClick_Lambda([this](const TSharedPtr<FLiveLinkFaceDiscovery::FServer>& Server) { if (Server) { OnServerDoubleClicked.ExecuteIfBound(Server->Address, Server->ControlPort); } }) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ServerPollUI::ServerName) .DefaultLabel(LOCTEXT("ServerName", "Name")) .HeaderContentPadding(FMargin(6.0f)) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ServerName", "Name")) ] + SHeaderRow::Column(ServerPollUI::ServerAddress) .DefaultLabel(LOCTEXT("ServerAddress", "Address")) .HeaderContentPadding(FMargin(6.0f)) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ServerAddress", "Address")) ] + SHeaderRow::Column(ServerPollUI::ServerPort) .DefaultLabel(LOCTEXT("ServerPort", "Port")) .HeaderContentPadding(FMargin(6.0f)) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ServerPort", "Port")) ] ) ] ]
```

<a id="sym-505067"></a>

## SLiveLinkFaceDiscoveryPanel::Construct::__anon6a477c690102

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.cpp, строка 86 · function

```
SLiveLinkFaceDiscoveryPanel::Construct::__anon6a477c690102(const TSharedPtr<FLiveLinkFaceDiscovery::FServer>& Server, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 86–89

```
85 Захват лямбды — []
87 Возвращает SNew(SProviderPollRow, OwnerTable) .Server(Server)
```

<a id="sym-505068"></a>

## SLiveLinkFaceDiscoveryPanel::Construct::__anon6a477c690202

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.cpp, строка 91 · function

```
SLiveLinkFaceDiscoveryPanel::Construct::__anon6a477c690202(const TSharedPtr<FLiveLinkFaceDiscovery::FServer>& Server, ESelectInfo::Type SelectionType)
```

Лямбда AST · строки 91–96

```
90 Захват лямбды — [this]
92 Если (Server)
94   Вызывает OnServerSingleClicked.ExecuteIfBound(Server->Address, Server->ControlPort)
```

<a id="sym-505069"></a>

## SLiveLinkFaceDiscoveryPanel::Construct::__anon6a477c690302

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.cpp, строка 98 · function

```
SLiveLinkFaceDiscoveryPanel::Construct::__anon6a477c690302(const TSharedPtr<FLiveLinkFaceDiscovery::FServer>& Server)
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — [this]
99 Если (Server)
101   Вызывает OnServerDoubleClicked.ExecuteIfBound(Server->Address, Server->ControlPort)
```

<a id="sym-505070"></a>

## SLiveLinkFaceDiscoveryPanel::Refresh

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.cpp, строка 136 · function

```
void SLiveLinkFaceDiscoveryPanel::Refresh() const
```

Передаёт управление ListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает ListView->RequestListRefresh()
```

<a id="sym-505071"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.h, строка 18 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnLiveLinkFaceServerSelected,FString Address,uint16 Port)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLiveLinkFaceServerSelected,FString Address,uint16 Port). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-505072"></a>

## SLiveLinkFaceDiscoveryPanel::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.h, строка 22 · function

```
SLiveLinkFaceDiscoveryPanel::SLATE_BEGIN_ARGS(SLiveLinkFaceDiscoveryPanel)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-505073"></a>

## SLiveLinkFaceDiscoveryPanel::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.h, строка 23 · prototype

```
SLiveLinkFaceDiscoveryPanel::SLATE_ARGUMENT(TArray<TSharedPtr<FLiveLinkFaceDiscovery::FServer>> *,Servers)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-505074"></a>

## SLiveLinkFaceDiscoveryPanel::Construct

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.h, строка 30 · prototype

```
void SLiveLinkFaceDiscoveryPanel::Construct(const FArguments & Args)
```

[Разбор связанной реализации](symbols-0506.md#sym-505066)

<a id="sym-505075"></a>

## SLiveLinkFaceDiscoveryPanel::Refresh

Plugins/MetaHuman/MetaHumanLiveLink/Source/LiveLinkFaceSourceEditor/Private/SLiveLinkFaceDiscoveryPanel.h, строка 32 · prototype

```
void SLiveLinkFaceDiscoveryPanel::Refresh() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505070)

<a id="sym-505076"></a>

## UMetaHumanLiveLinkSourceBlueprint::PostInitProperties

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSourceBlueprint.cpp, строка 9 · function

```
void UMetaHumanLiveLinkSourceBlueprint::PostInitProperties()
```

AST · строки 9–28

```
11 Вызывает Super::PostInitProperties()
13 Если (HasAnyFlags(RF_ClassDefaultObject))
15   Завершает вызов без значения
18 Если (!IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
20   Завершает вызов без значения
23 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
25 Вызывает LiveLinkClient.OnLiveLinkSubjectsChanged().AddUObject(this, &UMetaHumanLiveLinkSourceBlueprint::OnSubjectChanged)
27 Записывает в Subjects значение LiveLinkClient.GetSubjects(true, true)
```

<a id="sym-505077"></a>

## UMetaHumanLiveLinkSourceBlueprint::OnSubjectChanged

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSourceBlueprint.cpp, строка 30 · function

```
void UMetaHumanLiveLinkSourceBlueprint::OnSubjectChanged()
```

AST · строки 30–50

```
32 Если (!IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
34   Завершает вызов без значения
37 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
39 Объявляет — TArray<FLiveLinkSubjectKey> CurrentSubjects = LiveLinkClient.GetSubjects(true, true);
41 Перебор — for (const FLiveLinkSubjectKey& Subject : CurrentSubjects)
43   Если (!Subjects.Contains(Subject))
45     Вызывает SubjectAdded.Broadcast(Subject)
49 Записывает в Subjects значение CurrentSubjects
```

<a id="sym-505078"></a>

## FMetaHumanLiveLinkSourceModule::StartupModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSourceModule.cpp, строка 5 · function

```
void FMetaHumanLiveLinkSourceModule::StartupModule()
```

Передаёт управление IModuleInterface::StartupModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает IModuleInterface::StartupModule()
```

<a id="sym-505079"></a>

## FMetaHumanLiveLinkSourceModule::ShutdownModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSourceModule.cpp, строка 10 · function

```
void FMetaHumanLiveLinkSourceModule::ShutdownModule()
```

Передаёт управление IModuleInterface::ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает IModuleInterface::ShutdownModule()
```

<a id="sym-505080"></a>

## FMetaHumanLiveLinkSourceModule::StartupModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSourceModule.h, строка 12 · prototype

```
void FMetaHumanLiveLinkSourceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0506.md#sym-505078)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-505081"></a>

## FMetaHumanLiveLinkSourceModule::ShutdownModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSourceModule.h, строка 13 · prototype

```
void FMetaHumanLiveLinkSourceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0506.md#sym-505079)

<a id="sym-505082"></a>

## FMetaHumanLiveLinkSourceStyle::FMetaHumanLiveLinkSourceStyle

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSourceStyle.cpp, строка 12 · function

```
FMetaHumanLiveLinkSourceStyle::FMetaHumanLiveLinkSourceStyle()
```

AST · строки 12–24

```
12 Инициализирует — : FSlateStyleSet(TEXT("MetaHumanLiveLinkSourceStyle"))
14 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
16 Вызывает Set("Refresh", new IMAGE_BRUSH_SVG("Starship/Common/Update", CoreStyleConstants::Icon16x16))
18 Вызывает SetContentRoot(IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir())
20 Вызывает Set("IncreaseSize", new IMAGE_BRUSH_SVG("Icons/WindowScaleUp_16", CoreStyleConstants::Icon16x16))
21 Вызывает Set("DecreaseSize", new IMAGE_BRUSH_SVG("Icons/WindowScaleDown_16", CoreStyleConstants::Icon16x16))
22 Вызывает Set("RestoreSize", new IMAGE_BRUSH_SVG("Icons/WindowScaleRestore_16", CoreStyleConstants::Icon16x16))
23 Вызывает Set("RestoreView", new IMAGE_BRUSH_SVG("Icons/WindowViewRestore_16", CoreStyleConstants::Icon16x16))
```

<a id="sym-505083"></a>

## FMetaHumanLiveLinkSourceStyle::Register

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSourceStyle.cpp, строка 26 · function

```
void FMetaHumanLiveLinkSourceStyle::Register()
```

AST · строки 26–29

```
28 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-505084"></a>

## FMetaHumanLiveLinkSourceStyle::Unregister

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSourceStyle.cpp, строка 31 · function

```
void FMetaHumanLiveLinkSourceStyle::Unregister()
```

AST · строки 31–34

```
33 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-505085"></a>

## FMetaHumanLiveLinkSourceStyle::Get

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSourceStyle.cpp, строка 36 · function

```
FMetaHumanLiveLinkSourceStyle & FMetaHumanLiveLinkSourceStyle::Get()
```

Границы Ctags · строки 36–40

```
38 Объявляет — static FMetaHumanLiveLinkSourceStyle Inst;
39 Возвращает Inst
```

<a id="sym-505086"></a>

## UMetaHumanLiveLinkSubjectSettings::UMetaHumanLiveLinkSubjectSettings

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 15 · function

```
UMetaHumanLiveLinkSubjectSettings::UMetaHumanLiveLinkSubjectSettings()
```

AST · строки 15–23

```
18 Записывает в Properties значение FMetaHumanRealtimeCalibration::GetDefaultProperties()
21 Объявляет — static constexpr const TCHAR* SmoothingPath = TEXT("/MetaHumanCoreTech/RealtimeMono/DefaultSmoothing.DefaultSmoothing");
22 Записывает в Parameters значение LoadObject<UMetaHumanRealtimeSmoothingParams>(GetTransientPackage(), SmoothingPath)
```

<a id="sym-505087"></a>

## UMetaHumanLiveLinkSubjectSettings::PostLoad

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 25 · function

```
void UMetaHumanLiveLinkSubjectSettings::PostLoad()
```

AST · строки 25–33

```
27 Вызывает Super::PostLoad()
29 Если (NeutralHeadTranslation != FVector::ZeroVector)
31   Записывает в NeutralHeadPoseInverse значение FTransform(NeutralHeadOrientation, NeutralHeadTranslation).Inverse()
```

<a id="sym-505088"></a>

## UMetaHumanLiveLinkSubjectSettings::PostEditChangeChainProperty

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 36 · function

```
void UMetaHumanLiveLinkSubjectSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & InPropertyChangedEvent)
```

AST · строки 36–75

```
38 Вызывает Super::PostEditChangeChainProperty(InPropertyChangedEvent)
40 Объявляет — const FProperty* Property = InPropertyChangedEvent.Property;
43 Если (Calibration)
45   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(ThisClass, Properties))
47     Вызывает Calibration->SetProperties(Properties)
49   Иначе
49     Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(ThisClass, Alpha))
51       Вызывает Calibration->SetAlpha(Alpha)
53     Иначе
53       Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(ThisClass, NeutralFrame))
55         Вызывает Calibration->SetNeutralFrame(NeutralFrame)
60 Если (Smoothing)
62   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(ThisClass, Parameters))
64     Вызывает Smoothing.Reset()
69 Если (Property->GetFName() == "NeutralHeadTranslation" || Property->GetFName() == "NeutralHeadOrientation" || Property->GetFName() == "X" || Property->GetFName() == "Y" || Property->GetFName() == "Z" || Property->GetFName() == "Roll" || Property->GetFName() == "Pitch" || Property->GetFName() == "Yaw")
73   Записывает в NeutralHeadPoseInverse значение FTransform(NeutralHeadOrientation, NeutralHeadTranslation).Inverse()
```

<a id="sym-505089"></a>

## UMetaHumanLiveLinkSubjectSettings::PreProcess

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 78 · function

```
bool UMetaHumanLiveLinkSubjectSettings::PreProcess(const FLiveLinkBaseStaticData & InStaticData,FLiveLinkBaseFrameData & InOutFrameData)
```

AST с фрагментами · строки 78–241

```
80 Объявляет — bool bOK = true;
82 Объявляет — TArray<float>& FrameData = InOutFrameData.PropertyValues;
84 Объявляет — const double Now = FPlatformTime::Seconds();
85 Объявляет — const double DeltaTime = Now - LastTime;
86 Записывает в LastTime значение Now
89 Если (!Calibration)
91   Записывает в Calibration значение MakeShared<FMetaHumanRealtimeCalibration>(Properties, NeutralFrame, Alpha)
94 Если (Calibration && CaptureNeutralFrameCountdown == -1)
96   Обновляет bOK операцией &= с Calibration->ProcessFrame(InStaticData.PropertyNames, FrameData)
100 Если (!Smoothing && Parameters)
102   Записывает в Smoothing значение MakeShared<FMetaHumanRealtimeSmoothing>(Parameters->Parameters)
105 Если (Smoothing)
107   Обновляет bOK операцией &= с Smoothing->ProcessFrame(InStaticData.PropertyNames, FrameData, DeltaTime)
111 Если (Calibration && CaptureNeutralFrameCountdown == 0)
113   Записывает в NeutralFrame значение FrameData
115   Вызывает Calibration->SetNeutralFrame(NeutralFrame)
118 Если (CaptureNeutralFrameCountdown != -1)
120   Операция — CaptureNeutralFrameCountdown--
124 Объявляет — const int32 HeadXIndex = InStaticData.PropertyNames.Find("HeadTranslationX");
125 Объявляет — const int32 HeadYIndex = InStaticData.PropertyNames.Find("HeadTranslationY");
126 Объявляет — const int32 HeadZIndex = InStaticData.PropertyNames.Find("HeadTranslationZ");
127 Объявляет — const int32 HeadRollIndex = InStaticData.PropertyNames.Find("HeadRoll");
128 Объявляет — const int32 HeadPitchIndex = InStaticData.PropertyNames.Find("HeadPitch");
129 Объявляет — const int32 HeadYawIndex = InStaticData.PropertyNames.Find("HeadYaw");
131 Если (!ensureMsgf(HeadXIndex != INDEX_NONE, TEXT("Can not find HeadTranslationX property")))
133   Возвращает false
136 Если (!ensureMsgf(HeadYIndex != INDEX_NONE, TEXT("Can not find HeadTranslationY property")))
138   Возвращает false
141 Если (!ensureMsgf(HeadZIndex != INDEX_NONE, TEXT("Can not find HeadTranslationZ property")))
143   Возвращает false
146 Если (!ensureMsgf(HeadRollIndex != INDEX_NONE, TEXT("Can not find HeadRoll property")))
148   Возвращает false
151 Если (!ensureMsgf(HeadPitchIndex != INDEX_NONE, TEXT("Can not find HeadPitch property")))
153   Возвращает false
156 Если (!ensureMsgf(HeadYawIndex != INDEX_NONE, TEXT("Can not find HeadYaw property")))
158   Возвращает false
161 Объявляет — FVector HeadTranslation = FVector(FrameData[HeadXIndex], FrameData[HeadYIndex], FrameData[HeadZIndex]);
162 Объявляет — FRotator HeadOrientation = FRotator(FrameData[HeadPitchIndex], FrameData[HeadYawIndex], FrameData[HeadRollIndex]);
164 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (CaptureNeutralHeadPoseCountdown == 0 || CaptureNeutralHeadTranslationCountdown == 0)
168 Записывает в NeutralHeadTranslation значение HeadTranslation
169 Записывает в NeutralHeadOrientation значение HeadOrientation
171 Записывает в NeutralHeadPoseInverse значение FTransform(NeutralHeadOrientation, NeutralHeadTranslation).Inverse()
173 Ветка препроцессора — #if WITH_EDITOR
175   Вызывает AsyncTask(ENamedThreads::GameThread, []() { FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor")); PropertyEditorModule.NotifyCustomizationModuleChanged(); })
182 Если (CaptureNeutralHeadPoseCountdown != -1)
184   Операция — CaptureNeutralHeadPoseCountdown--
187 Если (CaptureNeutralHeadTranslationCountdown != -1)
189   Операция — CaptureNeutralHeadTranslationCountdown--
192 Если (CaptureNeutralHeadPoseCountdown == -1 && CaptureNeutralHeadTranslationCountdown == -1)
194   Объявляет — const FTransform CalibratedHeadPose = FTransform(HeadOrientation, HeadTranslation) * NeutralHeadPoseInverse;
196   Записывает в HeadTranslation значение CalibratedHeadPose.GetTranslation()
197   Записывает в HeadOrientation значение CalibratedHeadPose.Rotator()
200 Если (NeutralHeadTranslation == FVector::ZeroVector)
202   Записывает в HeadTranslation значение FVector::ZeroVector
205 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS EMetaHumanLiveLinkHeadPoseMode HeadPoseMode = EMetaHumanLiveLinkHeadPoseMode::None;
209 Если (InOutFrameData.MetaData.StringMetaData.Contains("HeadPoseMode"))
211   Записывает в HeadPoseMode значение (EMetaHumanLiveLinkHeadPoseMode) FCString::Atoi(*InOutFrameData.MetaData.StringMetaData["HeadPoseMode"])
214 Если ((HeadPoseMode & EMetaHumanLiveLinkHeadPoseMode::CameraRelativeTranslation) != EMetaHumanLiveLinkHeadPoseMode::None)
216   Записывает в FrameData[HeadXIndex] значение HeadTranslation.X
217   Записывает в FrameData[HeadYIndex] значение HeadTranslation.Y
218   Записывает в FrameData[HeadZIndex] значение HeadTranslation.Z
220 Иначе
222   Записывает в FrameData[HeadXIndex] значение 0
223   Записывает в FrameData[HeadYIndex] значение 0
224   Записывает в FrameData[HeadZIndex] значение 0
227 Если ((HeadPoseMode & EMetaHumanLiveLinkHeadPoseMode::Orientation) != EMetaHumanLiveLinkHeadPoseMode::None)
229   Записывает в FrameData[HeadRollIndex] значение HeadOrientation.Roll
230   Записывает в FrameData[HeadPitchIndex] значение HeadOrientation.Pitch
231   Записывает в FrameData[HeadYawIndex] значение HeadOrientation.Yaw
233 Иначе
235   Записывает в FrameData[HeadRollIndex] значение 0
236   Записывает в FrameData[HeadPitchIndex] значение 0
237   Записывает в FrameData[HeadYawIndex] значение 0
240 Возвращает bOK
```

<a id="sym-505090"></a>

## UMetaHumanLiveLinkSubjectSettings::PreProcess::__anon3cf3aeca0102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 175 · function

```
UMetaHumanLiveLinkSubjectSettings::PreProcess::__anon3cf3aeca0102()
```

Лямбда AST · строки 175–178

```
175 Захват лямбды — []
176 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
177 Вызывает PropertyEditorModule.NotifyCustomizationModuleChanged()
```

<a id="sym-505091"></a>

## UMetaHumanLiveLinkSubjectSettings::CaptureNeutrals

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 243 · function

```
void UMetaHumanLiveLinkSubjectSettings::CaptureNeutrals()
```

AST · строки 243–247

```
245 Вызывает CaptureNeutralFrame()
246 Вызывает CaptureNeutralHeadPose()
```

<a id="sym-505092"></a>

## UMetaHumanLiveLinkSubjectSettings::CaptureNeutralFrame

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 249 · function

```
void UMetaHumanLiveLinkSubjectSettings::CaptureNeutralFrame()
```

Выполняет присваивание CaptureNeutralFrameCountdown из 5. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–261

```
260 Записывает в CaptureNeutralFrameCountdown значение 5
```

<a id="sym-505093"></a>

## UMetaHumanLiveLinkSubjectSettings::CaptureNeutralHeadPose

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 263 · function

```
void UMetaHumanLiveLinkSubjectSettings::CaptureNeutralHeadPose()
```

Выполняет присваивание CaptureNeutralHeadPoseCountdown из 10. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–269

```
268 Записывает в CaptureNeutralHeadPoseCountdown значение 10
```

<a id="sym-505094"></a>

## UMetaHumanLiveLinkSubjectSettings::SetCalibrationProperties

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 271 · function

```
void UMetaHumanLiveLinkSubjectSettings::SetCalibrationProperties(const TArray<FName> & InProperties)
```

AST · строки 271–279

```
273 Записывает в Properties значение InProperties
275 Если (Calibration)
277   Вызывает Calibration->SetProperties(Properties)
```

<a id="sym-505095"></a>

## UMetaHumanLiveLinkSubjectSettings::GetCalibrationProperties

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 281 · function

```
void UMetaHumanLiveLinkSubjectSettings::GetCalibrationProperties(TArray<FName> & OutProperties) const
```

Выполняет присваивание OutProperties из Properties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 281–284

```
283 Записывает в OutProperties значение Properties
```

<a id="sym-505096"></a>

## UMetaHumanLiveLinkSubjectSettings::SetCalibrationAlpha

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 286 · function

```
void UMetaHumanLiveLinkSubjectSettings::SetCalibrationAlpha(float InAlpha)
```

AST · строки 286–294

```
288 Записывает в Alpha значение InAlpha
290 Если (Calibration)
292   Вызывает Calibration->SetAlpha(Alpha)
```

<a id="sym-505097"></a>

## UMetaHumanLiveLinkSubjectSettings::GetCalibrationAlpha

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 296 · function

```
void UMetaHumanLiveLinkSubjectSettings::GetCalibrationAlpha(float & OutAlpha) const
```

Выполняет присваивание OutAlpha из Alpha. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–299

```
298 Записывает в OutAlpha значение Alpha
```

<a id="sym-505098"></a>

## UMetaHumanLiveLinkSubjectSettings::SetCalibrationNeutralFrame

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 301 · function

```
void UMetaHumanLiveLinkSubjectSettings::SetCalibrationNeutralFrame(const TArray<float> & InNeutralFrame)
```

AST · строки 301–309

```
303 Записывает в NeutralFrame значение InNeutralFrame
305 Если (Calibration)
307   Вызывает Calibration->SetNeutralFrame(NeutralFrame)
```

<a id="sym-505099"></a>

## UMetaHumanLiveLinkSubjectSettings::GetCalibrationNeutralFrame

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 311 · function

```
void UMetaHumanLiveLinkSubjectSettings::GetCalibrationNeutralFrame(TArray<float> & OutNeutralFrame) const
```

Выполняет присваивание OutNeutralFrame из NeutralFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–314

```
313 Записывает в OutNeutralFrame значение NeutralFrame
```

<a id="sym-505100"></a>

## UMetaHumanLiveLinkSubjectSettings::SetSmoothing

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 316 · function

```
void UMetaHumanLiveLinkSubjectSettings::SetSmoothing(UMetaHumanRealtimeSmoothingParams * InSmoothing)
```

AST · строки 316–321

```
318 Записывает в Parameters значение InSmoothing
320 Вызывает Smoothing.Reset()
```

<a id="sym-505101"></a>

## UMetaHumanLiveLinkSubjectSettings::GetSmoothing

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 323 · function

```
void UMetaHumanLiveLinkSubjectSettings::GetSmoothing(UMetaHumanRealtimeSmoothingParams * & OutSmoothing) const
```

Выполняет присваивание OutSmoothing из Parameters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 323–326

```
325 Записывает в OutSmoothing значение Parameters
```

<a id="sym-505102"></a>

## UMetaHumanLiveLinkSubjectSettings::SetNeutralHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 328 · function

```
void UMetaHumanLiveLinkSubjectSettings::SetNeutralHeadTranslation(const FVector & InNeutralHeadTranslation)
```

AST · строки 328–333

```
330 Записывает в NeutralHeadTranslation значение InNeutralHeadTranslation
332 Записывает в NeutralHeadPoseInverse значение FTransform(NeutralHeadOrientation, NeutralHeadTranslation).Inverse()
```

<a id="sym-505103"></a>

## UMetaHumanLiveLinkSubjectSettings::GetNeutralHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 335 · function

```
void UMetaHumanLiveLinkSubjectSettings::GetNeutralHeadTranslation(FVector & OutNeutralHeadTranslation) const
```

Выполняет присваивание OutNeutralHeadTranslation из NeutralHeadTranslation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–338

```
337 Записывает в OutNeutralHeadTranslation значение NeutralHeadTranslation
```

<a id="sym-505104"></a>

## UMetaHumanLiveLinkSubjectSettings::SetNeutralHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 340 · function

```
void UMetaHumanLiveLinkSubjectSettings::SetNeutralHeadOrientation(const FRotator & InNeutralHeadOrientation)
```

AST · строки 340–345

```
342 Записывает в NeutralHeadOrientation значение InNeutralHeadOrientation
344 Записывает в NeutralHeadPoseInverse значение FTransform(NeutralHeadOrientation, NeutralHeadTranslation).Inverse()
```

<a id="sym-505105"></a>

## UMetaHumanLiveLinkSubjectSettings::GetNeutralHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanLiveLinkSubjectSettings.cpp, строка 347 · function

```
void UMetaHumanLiveLinkSubjectSettings::GetNeutralHeadOrientation(FRotator & OutNeutralHeadOrientation) const
```

Выполняет присваивание OutNeutralHeadOrientation из NeutralHeadOrientation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–350

```
349 Записывает в OutNeutralHeadOrientation значение NeutralHeadOrientation
```

<a id="sym-505106"></a>

## UMetaHumanSmoothingPreProcessor::FMetaHumanSmoothingPreProcessorWorker::FMetaHumanSmoothingPreProcessorWorker

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanSmoothingPreProcessor.cpp, строка 9 · function

```
UMetaHumanSmoothingPreProcessor::FMetaHumanSmoothingPreProcessorWorker::FMetaHumanSmoothingPreProcessorWorker(const TMap<FName,FMetaHumanRealtimeSmoothingParam> & InSmoothingParams)
```

Границы Ctags · строки 9–12

```
11 Пустое тело функции.
```

<a id="sym-505107"></a>

## UMetaHumanSmoothingPreProcessor::FMetaHumanSmoothingPreProcessorWorker::GetRole

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanSmoothingPreProcessor.cpp, строка 14 · function

```
TSubclassOf<ULiveLinkRole> UMetaHumanSmoothingPreProcessor::FMetaHumanSmoothingPreProcessorWorker::GetRole() const
```

Возвращает результат ULiveLinkBasicRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–17

```
16 Возвращает ULiveLinkBasicRole::StaticClass()
```

<a id="sym-505108"></a>

## UMetaHumanSmoothingPreProcessor::FMetaHumanSmoothingPreProcessorWorker::PreProcessFrame

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanSmoothingPreProcessor.cpp, строка 19 · function

```
bool UMetaHumanSmoothingPreProcessor::FMetaHumanSmoothingPreProcessorWorker::PreProcessFrame(const FLiveLinkStaticDataStruct & InStaticData,FLiveLinkFrameDataStruct & InOutFrame)
```

Границы Ctags · строки 19–38

```
21 Объявляет — const FLiveLinkBaseStaticData* LiveLinkSourceStaticData = InStaticData.Cast<FLiveLinkBaseStaticData>();
22 Если (!ensureMsgf(LiveLinkSourceStaticData, TEXT("Unexpected static data type when applying MetaHuman smoothing pre-processor")))
24   Возвращает false
27 Объявляет — FLiveLinkBaseFrameData* LiveLinkSourceFrameData = InOutFrame.Cast<FLiveLinkBaseFrameData>();
28 Если (!ensureMsgf(LiveLinkSourceFrameData, TEXT("Unexpected frame data type when applying MetaHuman smoothing pre-processor")))
30   Возвращает false
33 Объявляет — const double Now = FPlatformTime::Seconds();
34 Объявляет — const double DeltaTime = Now - LastTime;
35 Записывает в LastTime значение Now
37 Возвращает ProcessFrame(LiveLinkSourceStaticData->PropertyNames, LiveLinkSourceFrameData->PropertyValues, DeltaTime)
```

<a id="sym-505109"></a>

## UMetaHumanSmoothingPreProcessor::UMetaHumanSmoothingPreProcessor

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanSmoothingPreProcessor.cpp, строка 40 · function

```
UMetaHumanSmoothingPreProcessor::UMetaHumanSmoothingPreProcessor()
```

AST · строки 40–44

```
42 Объявляет — static constexpr const TCHAR* SmoothingPath = TEXT("/MetaHumanCoreTech/RealtimeMono/DefaultSmoothing.DefaultSmoothing");
43 Записывает в Parameters значение LoadObject<UMetaHumanRealtimeSmoothingParams>(GetTransientPackage(), SmoothingPath)
```

<a id="sym-505110"></a>

## UMetaHumanSmoothingPreProcessor::PostEditChangeChainProperty

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanSmoothingPreProcessor.cpp, строка 48 · function

```
void UMetaHumanSmoothingPreProcessor::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 48–52

```
50 Вызывает Worker.Reset()
51 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-505111"></a>

## UMetaHumanSmoothingPreProcessor::GetRole

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanSmoothingPreProcessor.cpp, строка 56 · function

```
TSubclassOf<ULiveLinkRole> UMetaHumanSmoothingPreProcessor::GetRole() const
```

Возвращает результат ULiveLinkBasicRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает ULiveLinkBasicRole::StaticClass()
```

<a id="sym-505112"></a>

## UMetaHumanSmoothingPreProcessor::FetchWorker

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Private/MetaHumanSmoothingPreProcessor.cpp, строка 61 · function

```
ULiveLinkFramePreProcessor::FWorkerSharedPtr UMetaHumanSmoothingPreProcessor::FetchWorker()
```

AST · строки 61–69

```
63 Если (!Worker.IsValid() && Parameters)
65   Записывает в Worker значение MakeShared<FMetaHumanSmoothingPreProcessorWorker>(Parameters->Parameters)
68 Возвращает Worker
```

<a id="sym-505113"></a>

## UMetaHumanLiveLinkSourceBlueprint::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSourceBlueprint.h, строка 19 · prototype

```
UMetaHumanLiveLinkSourceBlueprint::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnSubjectAdded,FLiveLinkSubjectKey,Subject)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSubjectAdded,FLiveLinkSubjectKey,Subject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-505114"></a>

## UMetaHumanLiveLinkSourceBlueprint::PostInitProperties

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSourceBlueprint.h, строка 25 · prototype

```
void UMetaHumanLiveLinkSourceBlueprint::PostInitProperties()
```

[Разбор связанной реализации](symbols-0506.md#sym-505076)

Комментарий исходника

```
PostInitProperties override.
```

<a id="sym-505115"></a>

## UMetaHumanLiveLinkSourceBlueprint::OnSubjectChanged

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSourceBlueprint.h, строка 29 · prototype

```
void UMetaHumanLiveLinkSourceBlueprint::OnSubjectChanged()
```

[Разбор связанной реализации](symbols-0506.md#sym-505077)

<a id="sym-505116"></a>

## FMetaHumanLiveLinkSourceStyle::Get

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSourceStyle.h, строка 13 · prototype

```
FMetaHumanLiveLinkSourceStyle & FMetaHumanLiveLinkSourceStyle::Get()
```

[Разбор связанной реализации](symbols-0506.md#sym-505085)

<a id="sym-505117"></a>

## FMetaHumanLiveLinkSourceStyle::Register

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSourceStyle.h, строка 15 · prototype

```
void FMetaHumanLiveLinkSourceStyle::Register()
```

[Разбор связанной реализации](symbols-0506.md#sym-505083)

<a id="sym-505118"></a>

## FMetaHumanLiveLinkSourceStyle::Unregister

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSourceStyle.h, строка 16 · prototype

```
void FMetaHumanLiveLinkSourceStyle::Unregister()
```

[Разбор связанной реализации](symbols-0506.md#sym-505084)

<a id="sym-505119"></a>

## FMetaHumanLiveLinkSourceStyle::FMetaHumanLiveLinkSourceStyle

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSourceStyle.h, строка 20 · prototype

```
FMetaHumanLiveLinkSourceStyle::FMetaHumanLiveLinkSourceStyle()
```

[Разбор связанной реализации](symbols-0506.md#sym-505082)

<a id="sym-505120"></a>

## UMetaHumanLiveLinkSubjectSettings::UMetaHumanLiveLinkSubjectSettings

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 21 · prototype

```
UMetaHumanLiveLinkSubjectSettings::UMetaHumanLiveLinkSubjectSettings()
```

[Разбор связанной реализации](symbols-0506.md#sym-505086)

<a id="sym-505121"></a>

## UMetaHumanLiveLinkSubjectSettings::PostLoad

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 23 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0506.md#sym-505087)

<a id="sym-505122"></a>

## UMetaHumanLiveLinkSubjectSettings::PostEditChangeChainProperty

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 26 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0506.md#sym-505088)

<a id="sym-505123"></a>

## UMetaHumanLiveLinkSubjectSettings::SetCalibrationProperties

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 48 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::SetCalibrationProperties(const TArray<FName> & InProperties)
```

[Разбор связанной реализации](symbols-0506.md#sym-505094)

<a id="sym-505124"></a>

## UMetaHumanLiveLinkSubjectSettings::GetCalibrationProperties

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 51 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::GetCalibrationProperties(TArray<FName> & OutProperties) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505095)

<a id="sym-505125"></a>

## UMetaHumanLiveLinkSubjectSettings::SetCalibrationAlpha

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 57 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::SetCalibrationAlpha(float InAlpha)
```

[Разбор связанной реализации](symbols-0506.md#sym-505096)

<a id="sym-505126"></a>

## UMetaHumanLiveLinkSubjectSettings::GetCalibrationAlpha

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 60 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::GetCalibrationAlpha(float & OutAlpha) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505097)

<a id="sym-505127"></a>

## UMetaHumanLiveLinkSubjectSettings::SetCalibrationNeutralFrame

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 66 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::SetCalibrationNeutralFrame(const TArray<float> & InNeutralFrame)
```

[Разбор связанной реализации](symbols-0506.md#sym-505098)

<a id="sym-505128"></a>

## UMetaHumanLiveLinkSubjectSettings::GetCalibrationNeutralFrame

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 69 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::GetCalibrationNeutralFrame(TArray<float> & OutNeutralFrame) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505099)

<a id="sym-505129"></a>

## UMetaHumanLiveLinkSubjectSettings::SetSmoothing

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 79 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::SetSmoothing(UMetaHumanRealtimeSmoothingParams * Smoothing)
```

[Разбор связанной реализации](symbols-0506.md#sym-505100)

<a id="sym-505130"></a>

## UMetaHumanLiveLinkSubjectSettings::GetSmoothing

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 82 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::GetSmoothing(UMetaHumanRealtimeSmoothingParams * & Smoothing) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505101)

<a id="sym-505131"></a>

## UMetaHumanLiveLinkSubjectSettings::SetNeutralHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 91 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::SetNeutralHeadTranslation(const FVector & InNeutralHeadTranslation)
```

[Разбор связанной реализации](symbols-0506.md#sym-505102)

<a id="sym-505132"></a>

## UMetaHumanLiveLinkSubjectSettings::GetNeutralHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 94 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::GetNeutralHeadTranslation(FVector & OutNeutralHeadTranslation) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505103)

<a id="sym-505133"></a>

## UMetaHumanLiveLinkSubjectSettings::SetNeutralHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 101 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::SetNeutralHeadOrientation(const FRotator & InNeutralHeadOrientation)
```

[Разбор связанной реализации](symbols-0506.md#sym-505104)

<a id="sym-505134"></a>

## UMetaHumanLiveLinkSubjectSettings::GetNeutralHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 104 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::GetNeutralHeadOrientation(FRotator & OutNeutralHeadOrientation) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505105)

<a id="sym-505135"></a>

## UMetaHumanLiveLinkSubjectSettings::CaptureNeutrals

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 113 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::CaptureNeutrals()
```

[Разбор связанной реализации](symbols-0506.md#sym-505091)

<a id="sym-505136"></a>

## UMetaHumanLiveLinkSubjectSettings::CaptureNeutralFrame

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 116 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::CaptureNeutralFrame()
```

[Разбор связанной реализации](symbols-0506.md#sym-505092)

<a id="sym-505137"></a>

## UMetaHumanLiveLinkSubjectSettings::CaptureNeutralHeadPose

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 119 · prototype

```
void UMetaHumanLiveLinkSubjectSettings::CaptureNeutralHeadPose()
```

[Разбор связанной реализации](symbols-0506.md#sym-505093)

<a id="sym-505138"></a>

## UMetaHumanLiveLinkSubjectSettings::CaptureNeutralHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 122 · function

```
void UMetaHumanLiveLinkSubjectSettings::CaptureNeutralHeadTranslation()
```

Передаёт управление CaptureNeutralHeadPose без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–122

```
122 Вызывает CaptureNeutralHeadPose()
```

<a id="sym-505139"></a>

## UMetaHumanLiveLinkSubjectSettings::PreProcess

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 128 · prototype

```
bool UMetaHumanLiveLinkSubjectSettings::PreProcess(const FLiveLinkBaseStaticData & InStaticData,FLiveLinkBaseFrameData & InOutFrameData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505089)

<a id="sym-505140"></a>

## ENUM_CLASS_FLAGS

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanLiveLinkSubjectSettings.h, строка 147 · prototype

```
ENUM_CLASS_FLAGS(EMetaHumanLiveLinkHeadPoseMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-505141"></a>

## UMetaHumanSmoothingPreProcessor::FMetaHumanSmoothingPreProcessorWorker::FMetaHumanSmoothingPreProcessorWorker

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanSmoothingPreProcessor.h, строка 21 · prototype

```
UMetaHumanSmoothingPreProcessor::FMetaHumanSmoothingPreProcessorWorker::FMetaHumanSmoothingPreProcessorWorker(const TMap<FName,FMetaHumanRealtimeSmoothingParam> & InSmoothingParams)
```

[Разбор связанной реализации](symbols-0506.md#sym-505106)

<a id="sym-505142"></a>

## UMetaHumanSmoothingPreProcessor::FMetaHumanSmoothingPreProcessorWorker::GetRole

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanSmoothingPreProcessor.h, строка 25 · prototype

```
TSubclassOf<ULiveLinkRole> UMetaHumanSmoothingPreProcessor::FMetaHumanSmoothingPreProcessorWorker::GetRole() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505107)

<a id="sym-505143"></a>

## UMetaHumanSmoothingPreProcessor::FMetaHumanSmoothingPreProcessorWorker::PreProcessFrame

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanSmoothingPreProcessor.h, строка 26 · prototype

```
bool UMetaHumanSmoothingPreProcessor::FMetaHumanSmoothingPreProcessorWorker::PreProcessFrame(const FLiveLinkStaticDataStruct & InStaticData,FLiveLinkFrameDataStruct & InOutFrame)
```

[Разбор связанной реализации](symbols-0506.md#sym-505108)

<a id="sym-505144"></a>

## UMetaHumanSmoothingPreProcessor::UMetaHumanSmoothingPreProcessor

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanSmoothingPreProcessor.h, строка 35 · prototype

```
UMetaHumanSmoothingPreProcessor::UMetaHumanSmoothingPreProcessor()
```

[Разбор связанной реализации](symbols-0506.md#sym-505109)

<a id="sym-505145"></a>

## UMetaHumanSmoothingPreProcessor::PostEditChangeChainProperty

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanSmoothingPreProcessor.h, строка 40 · prototype

```
void UMetaHumanSmoothingPreProcessor::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0506.md#sym-505110)

<a id="sym-505146"></a>

## UMetaHumanSmoothingPreProcessor::GetRole

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanSmoothingPreProcessor.h, строка 47 · prototype

```
TSubclassOf<ULiveLinkRole> UMetaHumanSmoothingPreProcessor::GetRole() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505111)

<a id="sym-505147"></a>

## UMetaHumanSmoothingPreProcessor::FetchWorker

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSource/Public/MetaHumanSmoothingPreProcessor.h, строка 48 · prototype

```
FWorkerSharedPtr UMetaHumanSmoothingPreProcessor::FetchWorker()
```

[Разбор связанной реализации](symbols-0506.md#sym-505112)

<a id="sym-505148"></a>

## FMetaHumanLiveLinkSourceEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanLiveLinkSourceEditorModule.cpp, строка 14 · function

```
void FMetaHumanLiveLinkSourceEditorModule::StartupModule()
```

AST · строки 14–27

```
16 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
18 Объявляет — const FName& SmoothingPreProcessorClassName = UMetaHumanSmoothingPreProcessor::StaticClass()->GetFName();
19 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(SmoothingPreProcessorClassName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMetaHumanSmoothingPreProcessorCustomization::MakeInstance))
21 Вызывает PropertiesToUnregisterOnShutdown.Add(SmoothingPreProcessorClassName)
23 Вызывает PropertyEditorModule.RegisterCustomClassLayout(UMetaHumanLiveLinkSubjectSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanLiveLinkSubjectSettingsCustomization::MakeInstance))
24 Вызывает ClassesToUnregisterOnShutdown.Add(UMetaHumanLiveLinkSubjectSettings::StaticClass()->GetFName())
26 Вызывает FMetaHumanLiveLinkSourceStyle::Register()
```

<a id="sym-505149"></a>

## FMetaHumanLiveLinkSourceEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanLiveLinkSourceEditorModule.cpp, строка 29 · function

```
void FMetaHumanLiveLinkSourceEditorModule::ShutdownModule()
```

AST · строки 29–44

```
31 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
33 Перебор — for (const FName& PropertyToUnregisterOnShutdown : PropertiesToUnregisterOnShutdown)
35   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout(PropertyToUnregisterOnShutdown)
38 Перебор — for (const FName& ClassToUnregisterOnShutdown : ClassesToUnregisterOnShutdown)
40   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(ClassToUnregisterOnShutdown)
43 Вызывает FMetaHumanLiveLinkSourceStyle::Unregister()
```

<a id="sym-505150"></a>

## FMetaHumanLiveLinkSourceEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanLiveLinkSourceEditorModule.h, строка 12 · prototype

```
void FMetaHumanLiveLinkSourceEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0506.md#sym-505148)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-505151"></a>

## FMetaHumanLiveLinkSourceEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanLiveLinkSourceEditorModule.h, строка 13 · prototype

```
void FMetaHumanLiveLinkSourceEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0506.md#sym-505149)

<a id="sym-505152"></a>

## FMetaHumanLiveLinkSubjectSettingsCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanLiveLinkSubjectSettingsCustomization.cpp, строка 17 · function

```
TSharedRef<IDetailCustomization> FMetaHumanLiveLinkSubjectSettingsCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FMetaHumanLiveLinkSubjectSettingsCustomization>()
```

<a id="sym-505153"></a>

## FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanLiveLinkSubjectSettingsCustomization.cpp, строка 22 · function

```
void FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST с фрагментами · строки 22–139

```
24 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
25 Вызывает InDetailBuilder.GetObjectsBeingCustomized(Objects)
27 Вызывает check(Objects.Num() == 1)
28 Объявляет — UMetaHumanLiveLinkSubjectSettings* Settings = Cast<UMetaHumanLiveLinkSubjectSettings>(Objects[0]);
30 Если (!Settings->bIsLiveProcessing)
32   Завершает вызов без значения
35 Записывает в ButtonTextStyle значение FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("ButtonText")
36 Вызывает ButtonTextStyle.SetFont(IDetailLayoutBuilder::GetDetailFont())
38 Объявляет — TSharedRef<IPropertyHandle> CaptureNeutralsProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanLiveLinkSubjectSettings, CaptureNeutralsProperty));
39 Объявляет — IDetailPropertyRow* CaptureNeutralsRow = InDetailBuilder.EditDefaultProperty(CaptureNeutralsProperty);
40 Вызывает check(CaptureNeutralsRow)
42 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CaptureNeutralsRow->CustomWidget() .NameContent() [ SNew(STextBlock) ] .ValueContent() [ SNew(SButton) .TextStyle(&ButtonTextStyle) .ToolTipText(LOCTEXT("CaptureNeutralsTooltip", "Capture a frame with both a neutral facial expression and neutral head pose")) .Text_Lambda([Settings]() { int32 MaxFrameCountdown = FMath::Max(Settings->CaptureNeutralFrameCountdown, FMath::Max(Settings->CaptureNeutralHeadPoseCountdown, Settings->CaptureNeutralHeadTranslationCountdown)); if (MaxFrameCountdown == -1) { return LOCTEXT("CaptureNeutrals", "Capture Neutrals"); } else { return FText::FromString(FString::Printf(TEXT("Hold neutral pose %i"), MaxFrameCountdown)); } }) .OnClicked_Lambda([Settings]() { Settings->CaptureNeutrals(); return FReply::Handled(); }) ];
74 Объявляет — TSharedRef<IPropertyHandle> CaptureNeutralFrameProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanLiveLinkSubjectSettings, CaptureNeutralFrameCountdown));
75 Объявляет — IDetailPropertyRow* CaptureNeutralFrameRow = InDetailBuilder.EditDefaultProperty(CaptureNeutralFrameProperty);
76 Вызывает check(CaptureNeutralFrameRow)
78 Операция — CaptureNeutralFrameRow->CustomWidget() .NameContent() [ SNew(STextBlock) ] .ValueContent() [ SNew(SButton) .TextStyle(&ButtonTextStyle) .ToolTipText(LOCTEXT("CaptureNeutralTooltip", "Capture a frame with a neutral facial expression")) .Text_Lambda([Settings]() { if (Settings->CaptureNeutralFrameCountdown == -1) { return LOCTEXT("CaptureNeutral", "Capture Neutral"); } else { return FText::FromString(FString::Printf(TEXT("Hold neutral pose %i"), Settings->CaptureNeutralFrameCountdown)); } }) .OnClicked_Lambda([Settings]() { Settings->CaptureNeutralFrame(); return FReply::Handled(); }) ]
106 Объявляет — TSharedRef<IPropertyHandle> CaptureNeutralHeadPoseProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanLiveLinkSubjectSettings, CaptureNeutralHeadPoseCountdown));
107 Объявляет — IDetailPropertyRow* CaptureNeutralHeadPoseRow = InDetailBuilder.EditDefaultProperty(CaptureNeutralHeadPoseProperty);
108 Вызывает check(CaptureNeutralHeadPoseRow)
110 Операция — CaptureNeutralHeadPoseRow->CustomWidget() .NameContent() [ SNew(STextBlock) ] .ValueContent() [ SNew(SButton) .TextStyle(&ButtonTextStyle) .ToolTipText(LOCTEXT("CaptureNeutralHeadPoseTooltip", "Capture a frame where the head is positioned in a neutral pose")) .Text_Lambda([Settings]() { if (Settings->CaptureNeutralHeadPoseCountdown == -1 && Settings->CaptureNeutralHeadTranslationCountdown == -1) { return LOCTEXT("CaptureNeutralHeadPose", "Capture Neutral"); } else { return FText::FromString(FString::Printf(TEXT("Hold neutral pose %i"), FMath::Max(Settings->CaptureNeutralHeadPoseCountdown, Settings->CaptureNeutralHeadTranslationCountdown))); } }) .OnClicked_Lambda([Settings]() { Settings->CaptureNeutralHeadPose(); return FReply::Handled(); }) ]
138 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-505154"></a>

## FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails::__anon31f933ca0102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanLiveLinkSubjectSettingsCustomization.cpp, строка 55 · function

```
FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails::__anon31f933ca0102()
```

Лямбда AST · строки 55–66

```
54 Захват лямбды — [Settings]
56 Объявляет — int32 MaxFrameCountdown = FMath::Max(Settings->CaptureNeutralFrameCountdown, FMath::Max(Settings->CaptureNeutralHeadPoseCountdown, Settings->CaptureNeutralHeadTranslationCountdown));
58 Если (MaxFrameCountdown == -1)
60   Возвращает LOCTEXT("CaptureNeutrals", "Capture Neutrals")
62 Иначе
64   Возвращает FText::FromString(FString::Printf(TEXT("Hold neutral pose %i"), MaxFrameCountdown))
```

<a id="sym-505155"></a>

## FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails::__anon31f933ca0202

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanLiveLinkSubjectSettingsCustomization.cpp, строка 68 · function

```
FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails::__anon31f933ca0202()
```

Лямбда AST · строки 68–71

```
67 Захват лямбды — [Settings]
69 Вызывает Settings->CaptureNeutrals()
70 Возвращает FReply::Handled()
```

<a id="sym-505156"></a>

## FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails::__anon31f933ca0302

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanLiveLinkSubjectSettingsCustomization.cpp, строка 89 · function

```
FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails::__anon31f933ca0302()
```

Лямбда AST · строки 89–98

```
88 Захват лямбды — [Settings]
90 Если (Settings->CaptureNeutralFrameCountdown == -1)
92   Возвращает LOCTEXT("CaptureNeutral", "Capture Neutral")
94 Иначе
96   Возвращает FText::FromString(FString::Printf(TEXT("Hold neutral pose %i"), Settings->CaptureNeutralFrameCountdown))
```

<a id="sym-505157"></a>

## FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails::__anon31f933ca0402

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanLiveLinkSubjectSettingsCustomization.cpp, строка 100 · function

```
FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails::__anon31f933ca0402()
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — [Settings]
101 Вызывает Settings->CaptureNeutralFrame()
102 Возвращает FReply::Handled()
```

<a id="sym-505158"></a>

## FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails::__anon31f933ca0502

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanLiveLinkSubjectSettingsCustomization.cpp, строка 121 · function

```
FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails::__anon31f933ca0502()
```

Лямбда AST · строки 121–130

```
120 Захват лямбды — [Settings]
122 Если (Settings->CaptureNeutralHeadPoseCountdown == -1 && Settings->CaptureNeutralHeadTranslationCountdown == -1)
124   Возвращает LOCTEXT("CaptureNeutralHeadPose", "Capture Neutral")
126 Иначе
128   Возвращает FText::FromString(FString::Printf(TEXT("Hold neutral pose %i"), FMath::Max(Settings->CaptureNeutralHeadPoseCountdown, Settings->CaptureNeutralHeadTranslationCountdown)))
```

<a id="sym-505159"></a>

## FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails::__anon31f933ca0602

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanLiveLinkSubjectSettingsCustomization.cpp, строка 132 · function

```
FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails::__anon31f933ca0602()
```

Лямбда AST · строки 132–135

```
131 Захват лямбды — [Settings]
133 Вызывает Settings->CaptureNeutralHeadPose()
134 Возвращает FReply::Handled()
```

<a id="sym-505160"></a>

## FMetaHumanSmoothingPreProcessorCustomization::CustomizeHeader

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanSmoothingPreProcessorCustomization.cpp, строка 15 · function

```
void FMetaHumanSmoothingPreProcessorCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 15–22

```
17 Операция — InHeaderRow.NameContent()[ SNew(STextBlock) .Text(LOCTEXT("SmoothingLabel", "MetaHuman Smoothing")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-505161"></a>

## FMetaHumanSmoothingPreProcessorCustomization::CustomizeChildren

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanSmoothingPreProcessorCustomization.cpp, строка 24 · function

```
void FMetaHumanSmoothingPreProcessorCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 24–33

```
26 Если (!InPropertyHandle->IsValidHandle())
28   Завершает вызов без значения
31 Объявляет — const TSharedRef<IPropertyHandle> ParametersProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanSmoothingPreProcessor, Parameters)).ToSharedRef();
32 Вызывает InChildBuilder.AddProperty(ParametersProperty)
```

<a id="sym-505162"></a>

## FMetaHumanSmoothingPreProcessorCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanSmoothingPreProcessorCustomization.cpp, строка 35 · function

```
TSharedRef<IPropertyTypeCustomization> FMetaHumanSmoothingPreProcessorCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMetaHumanSmoothingPreProcessorCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает MakeShareable(new FMetaHumanSmoothingPreProcessorCustomization)
```

<a id="sym-505163"></a>

## FMetaHumanSmoothingPreProcessorCustomization::CustomizeHeader

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanSmoothingPreProcessorCustomization.h, строка 10 · prototype

```
void FMetaHumanSmoothingPreProcessorCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0506.md#sym-505160)

<a id="sym-505164"></a>

## FMetaHumanSmoothingPreProcessorCustomization::CustomizeChildren

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanSmoothingPreProcessorCustomization.h, строка 11 · prototype

```
void FMetaHumanSmoothingPreProcessorCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0506.md#sym-505161)

<a id="sym-505165"></a>

## FMetaHumanSmoothingPreProcessorCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Private/MetaHumanSmoothingPreProcessorCustomization.h, строка 13 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMetaHumanSmoothingPreProcessorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0506.md#sym-505162)

<a id="sym-505166"></a>

## FMetaHumanLiveLinkSubjectSettingsCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Public/MetaHumanLiveLinkSubjectSettingsCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanLiveLinkSubjectSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0506.md#sym-505152)

<a id="sym-505167"></a>

## FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLiveLinkSourceEditor/Public/MetaHumanLiveLinkSubjectSettingsCustomization.h, строка 17 · prototype

```
void FMetaHumanLiveLinkSubjectSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0506.md#sym-505153)

<a id="sym-505168"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubject.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMetaHumanAudioBaseLiveLinkSourceProcessing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-505169"></a>

## FMetaHumanAudioBaseLiveLinkSubject::FMetaHumanAudioBaseLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubject.cpp, строка 13 · function

```
FMetaHumanAudioBaseLiveLinkSubject::FMetaHumanAudioBaseLiveLinkSubject(ILiveLinkClient * InLiveLinkClient,const FGuid & InSourceGuid,const FName & InSubjectName,UMetaHumanAudioBaseLiveLinkSubjectSettings * InSettings)
```

AST · строки 13–40

```
13 Инициализирует — : FMetaHumanMediaSamplerLiveLinkSubject(InLiveLinkClient, InSourceGuid, InSubjectName, InSettings)
15 Вызывает AnalyticsItems.Add(TEXT("DeviceType"), TEXT("Audio"))
19 Записывает в AudioSource значение MakeShared<UE::MetaHuman::Pipeline::FAudioSourceNode>("MediaPlayer")
21 Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FAudioConvertNode> Convert = MakeShared<UE::MetaHuman::Pipeline::FAudioConvertNode>("Convert");
22 Записывает в Convert->NumChannels значение 1
23 Записывает в Convert->SampleRate значение 16000
25 Записывает в RealtimeAudioSolver значение MakeShared<UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode>("RealtimeAudioSolver")
26 Если (!RealtimeAudioSolver->LoadModels())
28   Вызывает UE_LOGF(LogMetaHumanAudioBaseLiveLinkSourceProcessing, Warning, "Failed to load realtime model")
31 Вызывает Pipeline.AddNode(AudioSource)
32 Вызывает Pipeline.AddNode(Convert)
33 Вызывает Pipeline.AddNode(RealtimeAudioSolver)
35 Вызывает Pipeline.MakeConnection(AudioSource, Convert)
36 Вызывает Pipeline.MakeConnection(Convert, RealtimeAudioSolver)
38 Вызывает SetMood(InSettings->Mood, InSettings->MoodIntensity)
39 Вызывает SetLookahead(InSettings->Lookahead)
```

<a id="sym-505170"></a>

## FMetaHumanAudioBaseLiveLinkSubject::ExtractPipelineData

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubject.cpp, строка 42 · function

```
void FMetaHumanAudioBaseLiveLinkSubject::ExtractPipelineData(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 42–53

```
44 Записывает в Animation значение InPipelineData->MoveData<FFrameAnimationData>(RealtimeAudioSolver->Name + TEXT(".Animation Out"))
46 Записывает в SceneTime значение InPipelineData->GetData<FQualifiedFrameTime>(AudioSource->Name + TEXT(".Audio Sample Time Out"))
49 Вызывает Timestamps.Reset()
50 Вызывает Timestamps.Add(TEXT("Sample Timestamp"), SceneTime.AsSeconds())
51 Вызывает Timestamps.Add(TEXT("Processing Start"), InPipelineData->GetMarkerEndTime(AudioSource->Name))
52 Вызывает Timestamps.Add(TEXT("Processing End"), FDateTime::Now().GetTimeOfDay().GetTotalSeconds())
```

<a id="sym-505171"></a>

## FMetaHumanAudioBaseLiveLinkSubject::AddAudioSample

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubject.cpp, строка 55 · function

```
void FMetaHumanAudioBaseLiveLinkSubject::AddAudioSample(FAudioSample && InAudioSample)
```

AST · строки 55–68

```
57 Объявляет — UE::MetaHuman::Pipeline::FAudioSourceNode::FAudioSample PipelineAudioSample;
59 Записывает в PipelineAudioSample.Audio.NumChannels значение InAudioSample.NumChannels
60 Записывает в PipelineAudioSample.Audio.SampleRate значение InAudioSample.SampleRate
61 Записывает в PipelineAudioSample.Audio.NumSamples значение InAudioSample.NumSamples
62 Записывает в PipelineAudioSample.Audio.Data значение MoveTemp(InAudioSample.Data)
63 Записывает в PipelineAudioSample.Time значение InAudioSample.Time
64 Записывает в PipelineAudioSample.TimeSource значение InAudioSample.TimeSource
65 Записывает в PipelineAudioSample.NumDropped значение InAudioSample.NumDropped
67 Вызывает AudioSource->AddAudioSample(MoveTemp(PipelineAudioSample))
```

<a id="sym-505172"></a>

## FMetaHumanAudioBaseLiveLinkSubject::SetError

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubject.cpp, строка 70 · function

```
void FMetaHumanAudioBaseLiveLinkSubject::SetError(const FString & InErrorMessage)
```

Передаёт управление AudioSource->SetError с аргументами InErrorMessage. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает AudioSource->SetError(InErrorMessage)
```

<a id="sym-505173"></a>

## FMetaHumanAudioBaseLiveLinkSubject::SetMood

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubject.cpp, строка 75 · function

```
void FMetaHumanAudioBaseLiveLinkSubject::SetMood(const EAudioDrivenAnimationMood & InMood,float InMoodIntensity)
```

AST · строки 75–82

```
77 Вызывает RealtimeAudioSolver->SetMood(InMood)
78 Вызывает RealtimeAudioSolver->SetMoodIntensity(InMoodIntensity)
80 Вызывает AnalyticsItems.Add(TEXT("Mood"), UEnum::GetDisplayValueAsText(InMood).ToString())
81 Вызывает AnalyticsItems.Add(TEXT("MoodIntensity"), LexToString(InMoodIntensity))
```

<a id="sym-505174"></a>

## FMetaHumanAudioBaseLiveLinkSubject::SetLookahead

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubject.cpp, строка 84 · function

```
void FMetaHumanAudioBaseLiveLinkSubject::SetLookahead(int32 InLookahead)
```

AST · строки 84–89

```
86 Вызывает RealtimeAudioSolver->SetLookahead(InLookahead)
88 Вызывает AnalyticsItems.Add(TEXT("Lookahead"), LexToString(InLookahead))
```

<a id="sym-505175"></a>

## SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::~SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectMonitorWidget.cpp, строка 13 · function

```
SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::~SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget()
```

AST · строки 13–20

```
15 Если (Settings)
17   Вызывает Settings->SetMonitoring(EMetaHumanLocalLiveLinkSubjectMonitoring::Basic, false)
18   Вызывает Settings->SetMonitoring(EMetaHumanLocalLiveLinkSubjectMonitoring::Advanced, false)
```

<a id="sym-505176"></a>

## SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::Construct

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectMonitorWidget.cpp, строка 22 · function

```
void SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::Construct(const FArguments & InArgs,UMetaHumanAudioBaseLiveLinkSubjectSettings * InSettings)
```

AST · строки 22–40

```
24 Записывает в Settings значение InSettings
26 Если (Settings)
28   Вызывает Settings->SetMonitoring(EMetaHumanLocalLiveLinkSubjectMonitoring::Basic, true)
29   Вызывает Settings->SetMonitoring(EMetaHumanLocalLiveLinkSubjectMonitoring::Advanced, true)
32 Операция — ChildSlot [ SNew(SProgressBar) .Percent_Lambda([this]() { return Settings ? Settings->Level : 0; }) ]
```

<a id="sym-505177"></a>

## SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::Construct::__anon68b8235d0102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectMonitorWidget.cpp, строка 36 · function

```
SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::Construct::__anon68b8235d0102()
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [this]
37 Возвращает Settings ? Settings->Level : 0
```

<a id="sym-505178"></a>

## SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::AddReferencedObjects

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectMonitorWidget.cpp, строка 42 · function

```
void SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление InCollector.AddReferencedObject с аргументами Settings. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает InCollector.AddReferencedObject(Settings)
```

<a id="sym-505179"></a>

## SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::GetReferencerName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectMonitorWidget.cpp, строка 47 · function

```
FString SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает TEXT("SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget")
```

<a id="sym-505180"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectSettings.cpp, строка 10 · function

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 10–33

```
12 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
14 Если (FProperty* Property = InPropertyChangedEvent.Property)
16   Объявляет — const FName PropertyName = *Property->GetName();
18   Объявляет — const bool bMoodChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Mood);
19   Объявляет — const bool bMoodIntensityChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, MoodIntensity);
20   Объявляет — const bool bLookaheadChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Lookahead);
22   Объявляет — FMetaHumanAudioBaseLiveLinkSubject* AudioSubject = (FMetaHumanAudioBaseLiveLinkSubject*) Subject;
24   Если (bMoodChanged || bMoodIntensityChanged)
26     Вызывает AudioSubject->SetMood(Mood, MoodIntensity)
28   Иначе
28     Если (bLookaheadChanged)
30       Вызывает AudioSubject->SetLookahead(Lookahead)
```

<a id="sym-505181"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::Setup

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectSettings.cpp, строка 36 · function

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::Setup()
```

AST · строки 36–44

```
38 Вызывает Super::Setup()
43 Записывает в Parameters значение nullptr
```

<a id="sym-505182"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::SetMoodIntensity

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectSettings.cpp, строка 46 · function

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::SetMoodIntensity(float InMoodIntensity)
```

AST · строки 46–52

```
48 Записывает в MoodIntensity значение FMath::Clamp(InMoodIntensity, 0.0, 1.0)
50 Объявляет — FMetaHumanAudioBaseLiveLinkSubject* AudioSubject = (FMetaHumanAudioBaseLiveLinkSubject*) Subject;
51 Вызывает AudioSubject->SetMood(Mood, MoodIntensity)
```

<a id="sym-505183"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::GetMoodIntensity

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectSettings.cpp, строка 54 · function

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::GetMoodIntensity(float & OutMoodIntensity) const
```

Выполняет присваивание OutMoodIntensity из MoodIntensity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в OutMoodIntensity значение MoodIntensity
```

<a id="sym-505184"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::SetMood

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectSettings.cpp, строка 59 · function

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::SetMood(EAudioDrivenAnimationMood InMood)
```

AST · строки 59–65

```
61 Записывает в Mood значение InMood
63 Объявляет — FMetaHumanAudioBaseLiveLinkSubject* AudioSubject = (FMetaHumanAudioBaseLiveLinkSubject*) Subject;
64 Вызывает AudioSubject->SetMood(Mood, MoodIntensity)
```

<a id="sym-505185"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::GetMood

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectSettings.cpp, строка 67 · function

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::GetMood(EAudioDrivenAnimationMood & OutMood) const
```

Выполняет присваивание OutMood из Mood. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в OutMood значение Mood
```

<a id="sym-505186"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::SetLookahead

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectSettings.cpp, строка 72 · function

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::SetLookahead(int32 InLookahead)
```

AST · строки 72–78

```
74 Записывает в Lookahead значение FMath::Clamp((InLookahead/20) * 20, 80, 240)
76 Объявляет — FMetaHumanAudioBaseLiveLinkSubject* AudioSubject = (FMetaHumanAudioBaseLiveLinkSubject*) Subject;
77 Вызывает AudioSubject->SetLookahead(Lookahead)
```

<a id="sym-505187"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::GetLookahead

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectSettings.cpp, строка 80 · function

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::GetLookahead(int32 & OutLookahead) const
```

Выполняет присваивание OutLookahead из Lookahead. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в OutLookahead значение Lookahead
```

<a id="sym-505188"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::OnUpdate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioBaseLiveLinkSubjectSettings.cpp, строка 85 · function

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::OnUpdate(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 85–130

```
87 Вызывает check(IsInGameThread())
89 Вызывает Super::OnUpdate(InPipelineData)
91 Если (Monitoring[EMetaHumanLocalLiveLinkSubjectMonitoring::Basic] > 0)
93   Объявляет — const UE::MetaHuman::Pipeline::EPipelineExitStatus ExitStatus = InPipelineData->GetExitStatus();
94   Если (ExitStatus == UE::MetaHuman::Pipeline::EPipelineExitStatus::Unknown)
96     Записывает в StateEnum значение EMetaHumanLocalLiveLinkSubjectState::OK
97     Записывает в State значение "OK"
98     Записывает в StateLED значение FColor::Green
100     Объявляет — const FString AudioSampleTimePin = TEXT("MediaPlayer.Audio Sample Time Out");
102     Объявляет — FTimecode PipelineTimecode = InPipelineData->GetData<FQualifiedFrameTime>(AudioSampleTimePin).ToTimecode();
103     Записывает в PipelineTimecode.Subframe значение 0
104     Записывает в Timecode значение PipelineTimecode.ToString()
108 Если (Monitoring[EMetaHumanLocalLiveLinkSubjectMonitoring::Advanced] > 0)
110   Объявляет — const UE::MetaHuman::Pipeline::EPipelineExitStatus ExitStatus = InPipelineData->GetExitStatus();
111   Если (ExitStatus != UE::MetaHuman::Pipeline::EPipelineExitStatus::Unknown)
113     Записывает в Level значение 0
115   Иначе
117     Объявляет — const FString AudioPin = TEXT("MediaPlayer.Audio Out");
118     Объявляет — const UE::MetaHuman::Pipeline::FAudioDataType& Audio = InPipelineData->GetData<UE::MetaHuman::Pipeline::FAudioDataType>(AudioPin);
120     Объявляет — const int32 NumDataItems = Audio.Data.Num();
121     Объявляет — const float* Data = Audio.Data.GetData();
123     Записывает в Level значение 0
124     Цикл — for (int32 Index = 0; Index < NumDataItems; Index++)
126       Записывает в Level значение FMath::Max(Level, fabs(Data[Index]))
```

<a id="sym-505189"></a>

## FMetaHumanAudioLiveLinkSource::GetSourceType

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSource.cpp, строка 14 · function

```
FText FMetaHumanAudioLiveLinkSource::GetSourceType() const
```

AST · строки 14–17

```
16 Возвращает FMetaHumanAudioLiveLinkSource::SourceType
```

<a id="sym-505190"></a>

## FMetaHumanAudioLiveLinkSource::GetSettingsClass

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSource.cpp, строка 19 · function

```
TSubclassOf<ULiveLinkSourceSettings> FMetaHumanAudioLiveLinkSource::GetSettingsClass() const
```

Возвращает результат UMetaHumanAudioLiveLinkSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает UMetaHumanAudioLiveLinkSourceSettings::StaticClass()
```

<a id="sym-505191"></a>

## FMetaHumanAudioLiveLinkSource::CreateSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSource.cpp, строка 24 · function

```
TSharedPtr<FMetaHumanLocalLiveLinkSubject> FMetaHumanAudioLiveLinkSource::CreateSubject(const FName & InSubjectName,UMetaHumanLocalLiveLinkSubjectSettings * InSettings)
```

AST · строки 24–27

```
26 Возвращает MakeShared<FMetaHumanAudioLiveLinkSubject>(LiveLinkClient, SourceGuid, InSubjectName, Cast<UMetaHumanAudioLiveLinkSubjectSettings>(InSettings))
```

<a id="sym-505192"></a>

## FMetaHumanAudioLiveLinkSource::GetSourceType

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSource.h, строка 15 · prototype

```
FText FMetaHumanAudioLiveLinkSource::GetSourceType() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505189)

<a id="sym-505193"></a>

## FMetaHumanAudioLiveLinkSource::GetSettingsClass

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSource.h, строка 16 · prototype

```
TSubclassOf<ULiveLinkSourceSettings> FMetaHumanAudioLiveLinkSource::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505190)

<a id="sym-505194"></a>

## FMetaHumanAudioLiveLinkSource::CreateSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSource.h, строка 20 · prototype

```
TSharedPtr<FMetaHumanLocalLiveLinkSubject> FMetaHumanAudioLiveLinkSource::CreateSubject(const FName & InSubjectName,UMetaHumanLocalLiveLinkSubjectSettings * InSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505191)

<a id="sym-505195"></a>

## UMetaHumanAudioLiveLinkSourceFactory::GetSourceDisplayName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSourceFactory.cpp, строка 10 · function

```
FText UMetaHumanAudioLiveLinkSourceFactory::GetSourceDisplayName() const
```

AST · строки 10–13

```
12 Возвращает LOCTEXT("SourceDisplayName", "MetaHuman (Audio)")
```

<a id="sym-505196"></a>

## UMetaHumanAudioLiveLinkSourceFactory::GetSourceTooltip

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSourceFactory.cpp, строка 15 · function

```
FText UMetaHumanAudioLiveLinkSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "SourceTooltip", "MetaHuman facial animation from a local microphone.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("SourceTooltip", "MetaHuman facial animation from a local microphone.")
```

<a id="sym-505197"></a>

## UMetaHumanAudioLiveLinkSourceFactory::CreateSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSourceFactory.cpp, строка 20 · function

```
TSharedPtr<ILiveLinkSource> UMetaHumanAudioLiveLinkSourceFactory::CreateSource(const FString & InConnectionString) const
```

AST · строки 20–23

```
22 Возвращает MakeShared<FMetaHumanAudioLiveLinkSource>()
```

<a id="sym-505198"></a>

## UMetaHumanAudioLiveLinkSourceFactory::GetSourceDisplayName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSourceFactory.h, строка 19 · prototype

```
FText UMetaHumanAudioLiveLinkSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505195)

<a id="sym-505199"></a>

## UMetaHumanAudioLiveLinkSourceFactory::GetSourceTooltip

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSourceFactory.h, строка 20 · prototype

```
FText UMetaHumanAudioLiveLinkSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505196)

<a id="sym-505200"></a>

## UMetaHumanAudioLiveLinkSourceFactory::GetMenuType

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSourceFactory.h, строка 21 · function

```
EMenuType UMetaHumanAudioLiveLinkSourceFactory::GetMenuType() const
```

AST · строки 21–21

```
21 Возвращает EMenuType::MenuEntry
```

<a id="sym-505201"></a>

## UMetaHumanAudioLiveLinkSourceFactory::CreateSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSourceFactory.h, строка 22 · prototype

```
TSharedPtr<ILiveLinkSource> UMetaHumanAudioLiveLinkSourceFactory::CreateSource(const FString & InConnectionString) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505197)

<a id="sym-505202"></a>

## FMetaHumanAudioLiveLinkSubject::FMetaHumanAudioLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSubject.cpp, строка 11 · function

```
FMetaHumanAudioLiveLinkSubject::FMetaHumanAudioLiveLinkSubject(ILiveLinkClient * InLiveLinkClient,const FGuid & InSourceGuid,const FName & InSubjectName,UMetaHumanAudioLiveLinkSubjectSettings * InSettings)
```

AST · строки 11–42

```
11 Инициализирует — : FMetaHumanAudioBaseLiveLinkSubject(InLiveLinkClient, InSourceGuid, InSubjectName, InSettings)
13 Вызывает AnalyticsItems.Add(TEXT("DeviceFormat"), InSettings->MediaSourceCreateParams.AudioTrackFormatName)
15 Если (InSettings->MediaSourceCreateParams.AudioURL.StartsWith(UE::MetaHuman::Pipeline::FMediaPlayerNode::BundleURL))
17   Вызывает AnalyticsItems.Add(TEXT("DeviceModel"), TEXT("MediaBundle"))
19 Иначе
19   Если (InSettings->MediaSourceCreateParams.AudioURL.StartsWith(UE::MetaHuman::Pipeline::FMediaPlayerNode::MediaSourceURL))
21     Вызывает AnalyticsItems.Add(TEXT("DeviceModel"), TEXT("MediaSource"))
23   Иначе
23     Если (InSettings->MediaSourceCreateParams.AudioURL.StartsWith(UE::MetaHuman::Pipeline::FMediaPlayerNode::MediaProfileURL))
25       Вызывает AnalyticsItems.Add(TEXT("DeviceModel"), TEXT("MediaProfile"))
27     Иначе
29       Вызывает AnalyticsItems.Add(TEXT("DeviceModel"), InSettings->MediaSourceCreateParams.AudioName)
32 Записывает в MediaPlayer значение MakeShared<UE::MetaHuman::Pipeline::FMediaPlayerUENode>("MediaPlayer")
33 Записывает в MediaPlayer->StartTimeout значение InSettings->MediaSourceCreateParams.StartTimeout
34 Записывает в MediaPlayer->FormatWaitTime значение InSettings->MediaSourceCreateParams.FormatWaitTime
35 Записывает в MediaPlayer->SampleTimeout значение InSettings->MediaSourceCreateParams.SampleTimeout
36 Вызывает MediaPlayer->Play("", -1, -1, InSettings->MediaSourceCreateParams.AudioURL, InSettings->MediaSourceCreateParams.AudioTrack, InSettings->MediaSourceCreateParams.AudioTrackFormat)
38 Перебор — for (UE::MetaHuman::Pipeline::FPin& Pin : MediaPlayer->Pins)
40   Записывает в Pin.Address значение MediaPlayer->Name + "." + Pin.Name
```

<a id="sym-505203"></a>

## FMetaHumanAudioLiveLinkSubject::~FMetaHumanAudioLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSubject.cpp, строка 44 · function

```
FMetaHumanAudioLiveLinkSubject::~FMetaHumanAudioLiveLinkSubject()
```

AST · строки 44–55

```
46 Вызывает AsyncTask(ENamedThreads::GameThread, [MediaPlayer = this->MediaPlayer]() { if (!MediaPlayer->Close()) { UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "Failed to close media player"); } })
54 Вызывает MediaPlayer.Reset()
```

<a id="sym-505204"></a>

## FMetaHumanAudioLiveLinkSubject::~FMetaHumanAudioLiveLinkSubject::__anon20c15a760102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSubject.cpp, строка 47 · function

```
FMetaHumanAudioLiveLinkSubject::~FMetaHumanAudioLiveLinkSubject::__anon20c15a760102()
```

Лямбда AST · строки 47–52

```
46 Захват лямбды — [MediaPlayer = this->MediaPlayer]
48 Если (!MediaPlayer->Close())
50   Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "Failed to close media player")
```

<a id="sym-505205"></a>

## FMetaHumanAudioLiveLinkSubject::MediaSamplerMain

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSubject.cpp, строка 57 · function

```
void FMetaHumanAudioLiveLinkSubject::MediaSamplerMain()
```

AST · строки 57–102

```
59 Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> PipelineData;
61 Записывает в MediaPlayer->bAbort значение GetIsRunningPtr()
63 Записывает в PipelineData значение MakeShared<UE::MetaHuman::Pipeline::FPipelineData>()
64 Если (!MediaPlayer->Start(PipelineData))
66   Вызывает SetError(PipelineData->GetErrorNodeMessage())
67   Завершает вызов без значения
70 Объявляет — int32 Frame = 0;
72 Цикл с условием — while (IsRunning())
74   Записывает в PipelineData значение MakeShared<UE::MetaHuman::Pipeline::FPipelineData>()
75   Вызывает PipelineData->SetFrameNumber(Frame++)
76   Если (!MediaPlayer->Process(PipelineData))
78     Вызывает SetError(PipelineData->GetErrorNodeMessage())
79     Выходит из ближайшего цикла или switch — break;
82   Объявляет — UE::MetaHuman::Pipeline::FAudioDataType Audio = PipelineData->MoveData<UE::MetaHuman::Pipeline::FAudioDataType>(MediaPlayer->Name + ".Audio Out");
84   Объявляет — FAudioSample AudioSample;
85   Записывает в AudioSample.NumChannels значение Audio.NumChannels
86   Записывает в AudioSample.SampleRate значение Audio.SampleRate
87   Записывает в AudioSample.NumSamples значение Audio.NumSamples
88   Записывает в AudioSample.Data значение MoveTemp(Audio.Data)
89   Записывает в AudioSample.Time значение PipelineData->GetData<FQualifiedFrameTime>(MediaPlayer->Name + TEXT(".Audio Sample Time Out"))
90   Записывает в AudioSample.TimeSource значение static_cast<ETimeSource>(PipelineData->GetData<int32>(MediaPlayer->Name + TEXT(".Audio Sample Time Source Out")))
91   Записывает в AudioSample.NumDropped значение PipelineData->GetData<int32>(MediaPlayer->Name + ".Dropped Frame Count Out")
93   Вызывает AddAudioSample(MoveTemp(AudioSample))
96 Записывает в PipelineData значение MakeShared<UE::MetaHuman::Pipeline::FPipelineData>()
97 Если (!MediaPlayer->End(PipelineData))
99   Вызывает SetError(PipelineData->GetErrorNodeMessage())
100   Завершает вызов без значения
```

<a id="sym-505206"></a>

## FMetaHumanAudioLiveLinkSubject::FMetaHumanAudioLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSubject.h, строка 15 · prototype

```
FMetaHumanAudioLiveLinkSubject::FMetaHumanAudioLiveLinkSubject(ILiveLinkClient * InLiveLinkClient,const FGuid & InSourceGuid,const FName & InSubjectName,UMetaHumanAudioLiveLinkSubjectSettings * InSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505202)

<a id="sym-505207"></a>

## FMetaHumanAudioLiveLinkSubject::~FMetaHumanAudioLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSubject.h, строка 16 · prototype

```
FMetaHumanAudioLiveLinkSubject::~FMetaHumanAudioLiveLinkSubject()
```

[Разбор связанной реализации](symbols-0506.md#sym-505203)

<a id="sym-505208"></a>

## FMetaHumanAudioLiveLinkSubject::MediaSamplerMain

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanAudioLiveLinkSubject.h, строка 20 · prototype

```
void FMetaHumanAudioLiveLinkSubject::MediaSamplerMain()
```

[Разбор связанной реализации](symbols-0506.md#sym-505205)

<a id="sym-505209"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanLocalLiveLinkSource)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-505210"></a>

## FMetaHumanLocalLiveLinkSource::~FMetaHumanLocalLiveLinkSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 13 · function

```
FMetaHumanLocalLiveLinkSource::~FMetaHumanLocalLiveLinkSource()
```

Передаёт управление UE_LOGF с аргументами LogMetaHumanLocalLiveLinkSource, Verbose, "Destroying Source". Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSource, Verbose, "Destroying Source")
```

<a id="sym-505211"></a>

## FMetaHumanLocalLiveLinkSource::ReceiveClient

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 18 · function

```
void FMetaHumanLocalLiveLinkSource::ReceiveClient(ILiveLinkClient * InLiveLinkClient,FGuid InSourceGuid)
```

AST · строки 18–29

```
20 Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSource, Verbose, "Creating Source")
22 Записывает в LiveLinkClient значение InLiveLinkClient
23 Записывает в SourceGuid значение InSourceGuid
25 Вызывает LiveLinkClient->OnLiveLinkSubjectAdded().AddSP(this, &FMetaHumanLocalLiveLinkSource::SubjectAdded)
26 Вызывает LiveLinkClient->OnLiveLinkSubjectRemoved().AddSP(this, &FMetaHumanLocalLiveLinkSource::SubjectRemoved)
28 Записывает в bIsActive значение true
```

<a id="sym-505212"></a>

## FMetaHumanLocalLiveLinkSource::IsSourceStillValid

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 31 · function

```
bool FMetaHumanLocalLiveLinkSource::IsSourceStillValid() const
```

AST · строки 31–34

```
33 Возвращает bIsActive
```

<a id="sym-505213"></a>

## FMetaHumanLocalLiveLinkSource::RequestSourceShutdown

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 36 · function

```
bool FMetaHumanLocalLiveLinkSource::RequestSourceShutdown()
```

AST · строки 36–46

```
38 Записывает в bIsActive значение false
40 Перебор — for (const TPair<FLiveLinkSubjectKey, TSharedPtr<FMetaHumanLocalLiveLinkSubject>>& SubjectPair : Subjects)
42   Вызывает SubjectPair.Value->Stop()
45 Возвращает true
```

<a id="sym-505214"></a>

## FMetaHumanLocalLiveLinkSource::GetSourceMachineName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 48 · function

```
FText FMetaHumanLocalLiveLinkSource::GetSourceMachineName() const
```

AST · строки 48–51

```
50 Возвращает FText::FromString(FPlatformProcess::ComputerName())
```

<a id="sym-505215"></a>

## FMetaHumanLocalLiveLinkSource::GetSourceStatus

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 53 · function

```
FText FMetaHumanLocalLiveLinkSource::GetSourceStatus() const
```

AST · строки 53–56

```
55 Возвращает bIsActive ? LOCTEXT("ActiveSourceStatus", "Active") : LOCTEXT("InactiveSourceStatus", "Inactive")
```

<a id="sym-505216"></a>

## FMetaHumanLocalLiveLinkSource::GetSettingsClass

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 58 · function

```
TSubclassOf<ULiveLinkSourceSettings> FMetaHumanLocalLiveLinkSource::GetSettingsClass() const
```

Возвращает результат UMetaHumanLocalLiveLinkSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает UMetaHumanLocalLiveLinkSourceSettings::StaticClass()
```

<a id="sym-505217"></a>

## FMetaHumanLocalLiveLinkSource::InitializeSettings

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 63 · function

```
void FMetaHumanLocalLiveLinkSource::InitializeSettings(ULiveLinkSourceSettings * InSettings)
```

AST · строки 63–71

```
65 Записывает в Settings значение Cast<UMetaHumanLocalLiveLinkSourceSettings>(InSettings)
66 Вызывает Settings->SetSource(this)
68 Вызывает OnSourceCreated(Settings->bIsPreset)
70 Записывает в Settings->bIsPreset значение true
```

<a id="sym-505218"></a>

## FMetaHumanLocalLiveLinkSource::RequestSubjectCreation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 73 · function

```
FLiveLinkSubjectKey FMetaHumanLocalLiveLinkSource::RequestSubjectCreation(const FString & InSubjectName,UMetaHumanLocalLiveLinkSubjectSettings * InMetaHumanLocalLiveLinkSubjectSettings)
```

AST · строки 73–90

```
75 Объявляет — FLiveLinkSubjectKey SubjectKey(SourceGuid, FName(InSubjectName));
77 Объявляет — FLiveLinkSubjectPreset Preset;
78 Записывает в Preset.Key значение SubjectKey
79 Записывает в Preset.Role значение InMetaHumanLocalLiveLinkSubjectSettings->Role
80 Записывает в Preset.Settings значение InMetaHumanLocalLiveLinkSubjectSettings
81 Записывает в Preset.bEnabled значение true
83 Если (!LiveLinkClient->CreateSubject(Preset))
85   Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSource, Warning, "Failed to create subject")
86   Возвращает FLiveLinkSubjectKey()
89 Возвращает SubjectKey
```

<a id="sym-505219"></a>

## FMetaHumanLocalLiveLinkSource::GetSourceGuid

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 92 · function

```
const FGuid & FMetaHumanLocalLiveLinkSource::GetSourceGuid() const
```

Границы Ctags · строки 92–95

```
94 Возвращает SourceGuid
```

<a id="sym-505220"></a>

## FMetaHumanLocalLiveLinkSource::SubjectAdded

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 97 · function

```
void FMetaHumanLocalLiveLinkSource::SubjectAdded(FLiveLinkSubjectKey InSubject)
```

AST · строки 97–113

```
99 Если (InSubject.Source == SourceGuid)
101   Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSource, Display, "Created subject \"%ls\"", *InSubject.SubjectName.ToString())
103   Объявляет — UMetaHumanLocalLiveLinkSubjectSettings* SubjectSettings = Cast<UMetaHumanLocalLiveLinkSubjectSettings>(LiveLinkClient->GetSubjectSettings(InSubject));
105   Объявляет — TSharedPtr<FMetaHumanLocalLiveLinkSubject> Subject = CreateSubject(InSubject.SubjectName, SubjectSettings);
107   Вызывает SubjectSettings->SetSubject(Subject.Get())
109   Вызывает Subject->Start()
111   Вызывает Subjects.Add(InSubject, Subject)
```

<a id="sym-505221"></a>

## FMetaHumanLocalLiveLinkSource::SubjectRemoved

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSource.cpp, строка 115 · function

```
void FMetaHumanLocalLiveLinkSource::SubjectRemoved(FLiveLinkSubjectKey InSubject)
```

AST · строки 115–136

```
127 Если (InSubject.Source == SourceGuid && !LiveLinkClient->GetSubjects(true, true).Contains(InSubject))
129   Вызывает check(Subjects.Contains(InSubject))
131   Вызывает Subjects[InSubject]->Stop()
132   Вызывает Subjects.Remove(InSubject)
134   Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSource, Display, "Removed subject \"%ls\"", *InSubject.SubjectName.ToString())
```

<a id="sym-505222"></a>

## IsSupportedVideoFormatType

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 33 · function

```
bool IsSupportedVideoFormatType(const FString & InType)
```

AST · строки 33–40

```
35 Возвращает InType == TEXT("NV12") || InType == TEXT("420v") || InType == TEXT("420f") // NV12 family || InType == TEXT("YUY2") || InType == TEXT("yuvs") // YUY2 family || InType == TEXT("UYVY") || InType == TEXT("2vuy") // UYVY family || InType == TEXT("BGRA") // BGRA (both platforms) || InType == TEXT("v210")
```

<a id="sym-505223"></a>

## FMediaPlayerQuery::FMediaPlayerQuery

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 50 · function

```
FMediaPlayerQuery::FMediaPlayerQuery(const FMetaHumanLiveLinkVideoDevice & InVideoDevice,const FMetaHumanLiveLinkVideoTrack & InVideoTrack)
```

AST · строки 50–55

```
52 Записывает в VideoDevice значение InVideoDevice
53 Записывает в VideoTrack значение InVideoTrack
54 Записывает в bIsVideo значение true
```

<a id="sym-505224"></a>

## FMediaPlayerQuery::FMediaPlayerQuery

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 57 · function

```
FMediaPlayerQuery::FMediaPlayerQuery(const FMetaHumanLiveLinkAudioDevice & InAudioDevice,const FMetaHumanLiveLinkAudioTrack & InAudioTrack)
```

AST · строки 57–62

```
59 Записывает в AudioDevice значение InAudioDevice
60 Записывает в AudioTrack значение InAudioTrack
61 Записывает в bIsVideo значение false
```

<a id="sym-505225"></a>

## FMediaPlayerQuery::~FMediaPlayerQuery

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 64 · function

```
FMediaPlayerQuery::~FMediaPlayerQuery()
```

AST · строки 64–70

```
66 Если (MediaPlayer)
68   Вызывает MediaPlayer->Close()
```

<a id="sym-505226"></a>

## FMediaPlayerQuery::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 72 · function

```
void FMediaPlayerQuery::Start(bool bInFormatsFiltered,float InTimeout)
```

AST · строки 72–136

```
74 Записывает в bFormatsFiltered значение bInFormatsFiltered
75 Записывает в Timeout значение InTimeout
77 Записывает в bTimedOut значение false
78 Записывает в bOpened значение false
80 Объявляет — const FString Url = bIsVideo ? VideoDevice.Url : AudioDevice.Url;
82 Если (Url.IsEmpty())
84   Завершает вызов без значения
86 Иначе
86   Если (Url.StartsWith(UE::MetaHuman::Pipeline::FMediaPlayerNode::BundleURL) || Url.StartsWith(UE::MetaHuman::Pipeline::FMediaPlayerNode::MediaSourceURL) || Url.StartsWith(UE::MetaHuman::Pipeline::FMediaPlayerNode::MediaProfileURL))
96     Если (bIsVideo)
98       Объявляет — FMetaHumanLiveLinkVideoTrack Track;
99       Записывает в Track.VideoDevice значение VideoDevice
100       Записывает в Track.Name значение "Unknown"
101       Вызывает VideoTracks.Add(Track)
103       Объявляет — FMetaHumanLiveLinkVideoFormat Format;
104       Записывает в Format.VideoTrack значение Track
105       Записывает в Format.Name значение "Unknown"
106       Вызывает VideoFormats.Add(Format)
108     Иначе
110       Объявляет — FMetaHumanLiveLinkAudioTrack Track;
111       Записывает в Track.AudioDevice значение AudioDevice
112       Записывает в Track.Name значение "Unknown"
113       Вызывает AudioTracks.Add(Track)
115       Объявляет — FMetaHumanLiveLinkAudioFormat Format;
116       Записывает в Format.AudioTrack значение Track
117       Записывает в Format.Name значение "Unknown"
118       Вызывает AudioFormats.Add(Format)
121   Иначе
123     Записывает в MediaPlayer значение NewObject<UMediaPlayer>(GetTransientPackage())
124     Вызывает check(MediaPlayer)
126     Записывает в MediaPlayer->PlayOnOpen значение false
128     Вызывает MediaPlayer->OpenUrl(Url)
130     Объявляет — TUniquePtr<FRunnableThread> Thread;
132     Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("FMediaPlayerQuery"), 0, TPri_BelowNormal))
134     Вызывает Thread->WaitForCompletion()
```

<a id="sym-505227"></a>

## FMediaPlayerQuery::Run

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 138 · function

```
uint32 FMediaPlayerQuery::Run()
```

AST · строки 138–169

```
140 Объявляет — const double Start = FPlatformTime::Seconds();
142 Цикл с условием — while (FPlatformTime::Seconds() < Start + Timeout)
150   Вызывает MediaPlayer->GetPlayerFacade()->TickInput(FTimespan(100), FTimespan(100))
157   Если (MediaPlayer->GetPlayerFacade()->IsReady() || MediaPlayer->GetPlayerFacade()->HasError())
159     Вызывает EnumerateTracksAndFormats()
160     Выходит из ближайшего цикла или switch — break;
163   Вызывает FPlatformProcess::Sleep(0.01f)
166 Записывает в bTimedOut значение !bOpened
168 Возвращает 0
```

<a id="sym-505228"></a>

## FMediaPlayerQuery::EnumerateTracksAndFormats

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 171 · function

```
void FMediaPlayerQuery::EnumerateTracksAndFormats()
```

AST · строки 171–275

```
173 Объявляет — const int32 NumTracks = MediaPlayer->GetNumTracks(bIsVideo ? EMediaPlayerTrack::Video : EMediaPlayerTrack::Audio);
175 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
177   Если (bIsVideo)
179     Объявляет — FMetaHumanLiveLinkVideoTrack Track;
181     Записывает в Track.Index значение TrackIndex
182     Записывает в Track.Name значение FString::FromInt(TrackIndex)
183     Записывает в Track.VideoDevice значение VideoDevice
185     Вызывает VideoTracks.Add(Track)
187   Иначе
189     Объявляет — FMetaHumanLiveLinkAudioTrack Track;
191     Записывает в Track.Index значение TrackIndex
192     Записывает в Track.Name значение FString::FromInt(TrackIndex)
193     Записывает в Track.AudioDevice значение AudioDevice
195     Вызывает AudioTracks.Add(Track)
199 Если (bIsVideo && !VideoTrack.Name.IsEmpty())
201   Объявляет — const int32 Track = VideoTrack.Index;
202   Объявляет — const int32 NumTrackFormats = MediaPlayer->GetNumTrackFormats(EMediaPlayerTrack::Video, Track);
204   Цикл — for (int32 TrackFormat = 0; TrackFormat < NumTrackFormats; ++TrackFormat)
206     Объявляет — FMetaHumanLiveLinkVideoFormat Format;
208     Записывает в Format.Index значение TrackFormat
209     Записывает в Format.Resolution значение MediaPlayer->GetVideoTrackDimensions(Track, TrackFormat)
210     Записывает в Format.FrameRate значение MediaPlayer->GetVideoTrackFrameRate(Track, TrackFormat)
211     Записывает в Format.Type значение MediaPlayer->GetVideoTrackType(Track, TrackFormat)
213     Если (!bFormatsFiltered || (IsSupportedVideoFormatType(Format.Type) && Format.Resolution.X > 500 && Format.Resolution.Y > 500 && Format.FrameRate >= 24))
216       Записывает в Format.Name значение FString::Printf(TEXT("%d: %s %ix%i"), TrackFormat, *Format.Type, Format.Resolution.X, Format.Resolution.Y)
218       Объявляет — const int32 IntFrameRate = FMath::RoundToInt(Format.FrameRate);
219       Если (FMath::Abs(Format.FrameRate - IntFrameRate) > 0.0001)
221         Обновляет Format.Name операцией += с FString::Printf(TEXT(" %.2f fps"), Format.FrameRate)
223       Иначе
225         Обновляет Format.Name операцией += с FString::Printf(TEXT(" %i fps"), IntFrameRate)
228       Записывает в Format.VideoTrack значение VideoTrack
230       Вызывает VideoFormats.Add(Format)
234   Вызывает VideoFormats.Sort([](const FMetaHumanLiveLinkVideoFormat& InItem1, const FMetaHumanLiveLinkVideoFormat& InItem2) { // Sort first by fps, then res, then type if (InItem1.FrameRate == InItem2.FrameRate) { if (InItem1.Resolution == InItem2.Resolution) { return InItem1.Type > InItem2.Type; } else { return InItem1.Resolution.Size() > InItem2.Resolution.Size(); } } else { return InItem1.FrameRate > InItem2.FrameRate; } })
254 Иначе
254   Если (!bIsVideo && !AudioTrack.Name.IsEmpty())
256     Объявляет — const int32 Track = AudioTrack.Index;
257     Объявляет — const int32 NumTrackFormats = MediaPlayer->GetNumTrackFormats(EMediaPlayerTrack::Audio, Track);
259     Цикл — for (int32 TrackFormat = 0; TrackFormat < NumTrackFormats; ++TrackFormat)
261       Объявляет — FMetaHumanLiveLinkAudioFormat Format;
263       Записывает в Format.Index значение TrackFormat
264       Записывает в Format.NumChannels значение MediaPlayer->GetAudioTrackChannels(Track, TrackFormat)
265       Записывает в Format.SampleRate значение MediaPlayer->GetAudioTrackSampleRate(Track, TrackFormat)
266       Записывает в Format.Type значение MediaPlayer->GetAudioTrackType(Track, TrackFormat)
267       Записывает в Format.Name значение FString::Printf(TEXT("%d: %s %i channels @ %i Hz"), TrackFormat, *Format.Type, Format.NumChannels, Format.SampleRate)
268       Записывает в Format.AudioTrack значение AudioTrack
270       Вызывает AudioFormats.Add(Format)
274 Записывает в bOpened значение true
```

<a id="sym-505229"></a>

## FMediaPlayerQuery::EnumerateTracksAndFormats::__anonc18cabc50102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 235 · function

```
FMediaPlayerQuery::EnumerateTracksAndFormats::__anonc18cabc50102(const FMetaHumanLiveLinkVideoFormat& InItem1, const FMetaHumanLiveLinkVideoFormat& InItem2)
```

Лямбда AST · строки 235–252

```
234 Захват лямбды — []
237 Если (InItem1.FrameRate == InItem2.FrameRate)
239   Если (InItem1.Resolution == InItem2.Resolution)
241     Возвращает InItem1.Type > InItem2.Type
243   Иначе
245     Возвращает InItem1.Resolution.Size() > InItem2.Resolution.Size()
248 Иначе
250   Возвращает InItem1.FrameRate > InItem2.FrameRate
```

<a id="sym-505230"></a>

## FMediaPlayerQuery::AddReferencedObjects

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 277 · function

```
void FMediaPlayerQuery::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление InCollector.AddReferencedObject с аргументами MediaPlayer. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает InCollector.AddReferencedObject(MediaPlayer)
```

<a id="sym-505231"></a>

## FMediaPlayerQuery::GetReferencerName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 282 · function

```
FString FMediaPlayerQuery::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMediaPlayerQuery". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает TEXT("FMediaPlayerQuery")
```

<a id="sym-505232"></a>

## AddDevice

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 310 · function

```
void AddDevice(TArray<FMediaCaptureDeviceInfo> InDeviceInfo,bool bInIncludeMediaBundle,TFunction<void (const FString &,const FString &,bool)> InAddFunction)
```

AST · строки 310–332

```
312 Перебор — for (const FMediaCaptureDeviceInfo& DeviceInfo : InDeviceInfo)
314   Вызывает InAddFunction(DeviceInfo.DisplayName.ToString(), DeviceInfo.Url, false /* IsMediaBundle */)
317 Если (bInIncludeMediaBundle)
319   Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
320   Объявляет — TArray<FAssetData> MediaBundles;
321   Вызывает AssetRegistry.GetAssetsByClass(UMediaBundle::StaticClass()->GetClassPathName(), MediaBundles)
323   Перебор — for (const FAssetData& MediaBundle : MediaBundles)
325     Объявляет — UObject* Bundle = MediaBundle.GetAsset();
326     Если (Bundle)
328       Вызывает InAddFunction(Bundle->GetName(), UE::MetaHuman::Pipeline::FMediaPlayerNode::BundleURL + Bundle->GetPathName(), true /* IsMediaBundle */)
```

<a id="sym-505233"></a>

## AddDeviceOfType

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 334 · function

```
void AddDeviceOfType(TArray<FMediaCaptureDeviceInfo> InDeviceInfo,EMetaHumanLocalLiveLinkSourceDeviceType InDeviceType,TFunction<void (const FString &,const FString &,bool)> InAddFunction)
```

AST · строки 334–396

```
336 Если (InDeviceType == EMetaHumanLocalLiveLinkSourceDeviceType::CaptureDevice)
338   Перебор — for (const FMediaCaptureDeviceInfo& DeviceInfo : InDeviceInfo)
340     Вызывает InAddFunction(DeviceInfo.DisplayName.ToString(), DeviceInfo.Url, false /* IsMediaBundle */)
343 Иначе
343   Если (InDeviceType == EMetaHumanLocalLiveLinkSourceDeviceType::MediaBundle)
345     Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
347     Объявляет — TArray<FAssetData> MediaBundles;
348     Вызывает AssetRegistry.GetAssetsByClass(UMediaBundle::StaticClass()->GetClassPathName(), MediaBundles)
350     Перебор — for (const FAssetData& MediaBundle : MediaBundles)
352       Объявляет — UObject* Bundle = MediaBundle.GetAsset();
353       Если (Bundle)
355         Вызывает InAddFunction(Bundle->GetName(), UE::MetaHuman::Pipeline::FMediaPlayerNode::BundleURL + Bundle->GetPathName(), true /* IsMediaBundle */)
359   Иначе
359     Если (InDeviceType == EMetaHumanLocalLiveLinkSourceDeviceType::MediaSource)
361       Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
363       Объявляет — TArray<FAssetData> MediaSources;
364       Вызывает AssetRegistry.GetAssetsByClass(UMediaSource::StaticClass()->GetClassPathName(), MediaSources, true)
365       Перебор — for (const FAssetData& MediaSource : MediaSources)
367         Объявляет — UObject* Source = MediaSource.GetAsset();
368         Если (Source)
370           Вызывает InAddFunction(Source->GetName(), UE::MetaHuman::Pipeline::FMediaPlayerNode::MediaSourceURL + Source->GetPathName(), true /* IsMediaBundle */)
374     Иначе
376       Объявляет — IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get();
377       Объявляет — UMediaProfile* MediaProfile = MediaProfileManager.GetCurrentMediaProfile();
378       Если (MediaProfile)
380         Цикл — for (int32 Index = 0; Index < MediaProfile->NumMediaSources(); ++Index)
382           Объявляет — UMediaSource* Source = MediaProfile->GetMediaSource(Index);
383           Если (Source)
385             Объявляет — FString MediaSourceLabel;
386             Ветка препроцессора — #if WITH_EDITOR
387               Записывает в MediaSourceLabel значение MediaProfile->GetLabelForMediaSource(Index)
389             Объявляет — FString Name = MediaSourceLabel.IsEmpty() ? Source->GetName() : MoveTemp(MediaSourceLabel);
391             Вызывает InAddFunction(Name, UE::MetaHuman::Pipeline::FMediaPlayerNode::MediaProfileURL + Source->GetPathName(), true /* IsMediaBundle */)
```

<a id="sym-505234"></a>

## MetaHuman::TComparator::operator ()

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 407 · function

```
bool MetaHuman::TComparator::operator ()(const T & InLeft,const T & InRight) const
```

Результат определяет оператор < для левого операнда InLeft.Name и правого операнда InRight.Name.

AST · строки 407–410

```
409 Возвращает InLeft.Name < InRight.Name
```

<a id="sym-505235"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevicesOfType

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 415 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevicesOfType(TArray<FMetaHumanLiveLinkVideoDevice> & OutVideoDevices,EMetaHumanLocalLiveLinkSourceDeviceType InDeviceType)
```

AST · строки 415–432

```
417 Объявляет — TArray<FMediaCaptureDeviceInfo> VideoDeviceInfos;
418 Вызывает MediaCaptureSupport::EnumerateVideoCaptureDevices(VideoDeviceInfos)
420 Вызывает AddDeviceOfType(VideoDeviceInfos, InDeviceType, [&OutVideoDevices](const FString& InName, const FString& InUrl, bool bInIsMediaBundle) { FMetaHumanLiveLinkVideoDevice VideoDevice; VideoDevice.Name = InName; VideoDevice.Url = InUrl; VideoDevice.IsMediaBundle = bInIsMediaBundle; OutVideoDevices.Add(VideoDevice); })
431 Вызывает OutVideoDevices.Sort(MetaHuman::TComparator<FMetaHumanLiveLinkVideoDevice>())
```

<a id="sym-505236"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevicesOfType::__anonc18cabc50202

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 421 · function

```
UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevicesOfType::__anonc18cabc50202(const FString& InName, const FString& InUrl, bool bInIsMediaBundle)
```

Лямбда AST · строки 421–429

```
420 Захват лямбды — [&OutVideoDevices]
422 Объявляет — FMetaHumanLiveLinkVideoDevice VideoDevice;
424 Записывает в VideoDevice.Name значение InName
425 Записывает в VideoDevice.Url значение InUrl
426 Записывает в VideoDevice.IsMediaBundle значение bInIsMediaBundle
428 Вызывает OutVideoDevices.Add(VideoDevice)
```

<a id="sym-505237"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevices

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 434 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevices(TArray<FMetaHumanLiveLinkVideoDevice> & OutVideoDevices,bool bInIncludeMediaBundles)
```

AST · строки 434–451

```
436 Объявляет — TArray<FMediaCaptureDeviceInfo> VideoDeviceInfos;
437 Вызывает MediaCaptureSupport::EnumerateVideoCaptureDevices(VideoDeviceInfos)
439 Вызывает AddDevice(VideoDeviceInfos, bInIncludeMediaBundles, [&OutVideoDevices](const FString& InName, const FString& InUrl, bool bInIsMediaBundle) { FMetaHumanLiveLinkVideoDevice VideoDevice; VideoDevice.Name = InName; VideoDevice.Url = InUrl; VideoDevice.IsMediaBundle = bInIsMediaBundle; OutVideoDevices.Add(VideoDevice); })
450 Вызывает OutVideoDevices.Sort(MetaHuman::TComparator<FMetaHumanLiveLinkVideoDevice>())
```

<a id="sym-505238"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevices::__anonc18cabc50302

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 440 · function

```
UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevices::__anonc18cabc50302(const FString& InName, const FString& InUrl, bool bInIsMediaBundle)
```

Лямбда AST · строки 440–448

```
439 Захват лямбды — [&OutVideoDevices]
441 Объявляет — FMetaHumanLiveLinkVideoDevice VideoDevice;
443 Записывает в VideoDevice.Name значение InName
444 Записывает в VideoDevice.Url значение InUrl
445 Записывает в VideoDevice.IsMediaBundle значение bInIsMediaBundle
447 Вызывает OutVideoDevices.Add(VideoDevice)
```

<a id="sym-505239"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoTracks

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 453 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoTracks(const FMetaHumanLiveLinkVideoDevice & InVideoDevice,TArray<FMetaHumanLiveLinkVideoTrack> & OutVideoTracks,bool & bOutTimedOut,float InTimeout)
```

AST · строки 453–460

```
455 Объявляет — TSharedPtr<FMediaPlayerQuery> MediaPlayerQuery = MakeShared<FMediaPlayerQuery>(InVideoDevice, FMetaHumanLiveLinkVideoTrack());
456 Вызывает MediaPlayerQuery->Start(true /* bInFormatsFiltered, N/A here */, InTimeout)
458 Записывает в OutVideoTracks значение MediaPlayerQuery->VideoTracks
459 Записывает в bOutTimedOut значение MediaPlayerQuery->bTimedOut
```

<a id="sym-505240"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoFormats

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 462 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoFormats(const FMetaHumanLiveLinkVideoTrack & InVideoTrack,TArray<FMetaHumanLiveLinkVideoFormat> & OutVideoFormats,bool & bOutTimedOut,bool bInFilterFormats,float InTimeout)
```

AST · строки 462–469

```
464 Объявляет — TSharedPtr<FMediaPlayerQuery> MediaPlayerQuery = MakeShared<FMediaPlayerQuery>(InVideoTrack.VideoDevice, InVideoTrack);
465 Вызывает MediaPlayerQuery->Start(bInFilterFormats, InTimeout)
467 Записывает в OutVideoFormats значение MediaPlayerQuery->VideoFormats
468 Записывает в bOutTimedOut значение MediaPlayerQuery->bTimedOut
```

<a id="sym-505241"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::CreateVideoSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 471 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::CreateVideoSource(FLiveLinkSourceHandle & OutVideoSource,bool & bOutSucceeded)
```

AST · строки 471–487

```
473 Если (!IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
475   Записывает в bOutSucceeded значение false
476   Завершает вызов без значения
479 Объявляет — TSharedPtr<FMetaHumanLocalLiveLinkSource> VideoSource = MakeShared<FMetaHumanVideoLiveLinkSource>();
481 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
482 Объявляет — const FGuid GUID = LiveLinkClient.AddSource(VideoSource);
484 Вызывает OutVideoSource.SetSourcePointer(VideoSource)
486 Записывает в bOutSucceeded значение GUID.IsValid()
```

<a id="sym-505242"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::CreateVideoSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 489 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::CreateVideoSubject(const FLiveLinkSourceHandle & InVideoSource,const FMetaHumanLiveLinkVideoFormat & InVideoFormat,const FString & InSubjectName,FLiveLinkSubjectKey & OutVideoSubject,bool & bOutSucceeded,float InStartTimeout,float InFormatWaitTime,float InSampleTimeout,const FMonocularAnimationPipelineModels & InMonocularAnimationPipelineModels)
```

AST · строки 489–526

```
491 Если (!IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
493   Записывает в bOutSucceeded значение false
494   Завершает вызов без значения
497 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
499 Если (InVideoSource.SourcePointer && InVideoSource.SourcePointer->GetSourceType().ToString() == FMetaHumanVideoLiveLinkSource::SourceType.ToString())
501   Объявляет — FMetaHumanVideoLiveLinkSource* VideoSource = (FMetaHumanVideoLiveLinkSource*) InVideoSource.SourcePointer.Get();
503   Объявляет — UMetaHumanVideoLiveLinkSourceSettings* VideoSourceSettings = Cast<UMetaHumanVideoLiveLinkSourceSettings>(LiveLinkClient.GetSourceSettings(VideoSource->GetSourceGuid()));
505   Если (VideoSourceSettings)
507     Объявляет — UMetaHumanVideoLiveLinkSubjectSettings* VideoSubjectSettings = NewObject<UMetaHumanVideoLiveLinkSubjectSettings>(GetTransientPackage());
509     Записывает в VideoSubjectSettings->MediaSourceCreateParams.VideoName значение InVideoFormat.VideoTrack.VideoDevice.Name
510     Записывает в VideoSubjectSettings->MediaSourceCreateParams.VideoURL значение InVideoFormat.VideoTrack.VideoDevice.Url
511     Записывает в VideoSubjectSettings->MediaSourceCreateParams.VideoTrack значение InVideoFormat.VideoTrack.Index
512     Записывает в VideoSubjectSettings->MediaSourceCreateParams.VideoTrackFormat значение InVideoFormat.Index
513     Записывает в VideoSubjectSettings->MediaSourceCreateParams.VideoTrackFormatName значение InVideoFormat.Name
514     Записывает в VideoSubjectSettings->MediaSourceCreateParams.StartTimeout значение InStartTimeout
515     Записывает в VideoSubjectSettings->MediaSourceCreateParams.FormatWaitTime значение InFormatWaitTime
516     Записывает в VideoSubjectSettings->MediaSourceCreateParams.SampleTimeout значение InSampleTimeout
517     Записывает в VideoSubjectSettings->MonocularAnimationPipelineModels значение InMonocularAnimationPipelineModels
519     Вызывает VideoSubjectSettings->Setup()
521     Записывает в OutVideoSubject значение VideoSourceSettings->RequestSubjectCreation(InSubjectName, VideoSubjectSettings)
525 Записывает в bOutSucceeded значение OutVideoSubject.Source.IsValid()
```

<a id="sym-505243"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevicesOfType

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 528 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevicesOfType(TArray<FMetaHumanLiveLinkAudioDevice> & OutAudioDevices,EMetaHumanLocalLiveLinkSourceDeviceType InDeviceType)
```

AST · строки 528–545

```
530 Объявляет — TArray<FMediaCaptureDeviceInfo> AudioDeviceInfos;
531 Вызывает MediaCaptureSupport::EnumerateAudioCaptureDevices(AudioDeviceInfos)
533 Вызывает AddDeviceOfType(AudioDeviceInfos, InDeviceType, [&OutAudioDevices](const FString& InName, const FString& InUrl, bool bInIsMediaBundle) { FMetaHumanLiveLinkAudioDevice AudioDevice; AudioDevice.Name = InName; AudioDevice.Url = InUrl; AudioDevice.IsMediaBundle = bInIsMediaBundle; OutAudioDevices.Add(AudioDevice); })
544 Вызывает OutAudioDevices.Sort(MetaHuman::TComparator<FMetaHumanLiveLinkAudioDevice>())
```

<a id="sym-505244"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevicesOfType::__anonc18cabc50402

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 534 · function

```
UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevicesOfType::__anonc18cabc50402(const FString& InName, const FString& InUrl, bool bInIsMediaBundle)
```

Лямбда AST · строки 534–542

```
533 Захват лямбды — [&OutAudioDevices]
535 Объявляет — FMetaHumanLiveLinkAudioDevice AudioDevice;
537 Записывает в AudioDevice.Name значение InName
538 Записывает в AudioDevice.Url значение InUrl
539 Записывает в AudioDevice.IsMediaBundle значение bInIsMediaBundle
541 Вызывает OutAudioDevices.Add(AudioDevice)
```

<a id="sym-505245"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevices

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 547 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevices(TArray<FMetaHumanLiveLinkAudioDevice> & OutAudioDevices,bool bInIncludeMediaBundles)
```

AST · строки 547–564

```
549 Объявляет — TArray<FMediaCaptureDeviceInfo> AudioDeviceInfos;
550 Вызывает MediaCaptureSupport::EnumerateAudioCaptureDevices(AudioDeviceInfos)
552 Вызывает AddDevice(AudioDeviceInfos, bInIncludeMediaBundles, [&OutAudioDevices](const FString& InName, const FString& InUrl, bool bInIsMediaBundle) { FMetaHumanLiveLinkAudioDevice AudioDevice; AudioDevice.Name = InName; AudioDevice.Url = InUrl; AudioDevice.IsMediaBundle = bInIsMediaBundle; OutAudioDevices.Add(AudioDevice); })
563 Вызывает OutAudioDevices.Sort(MetaHuman::TComparator<FMetaHumanLiveLinkAudioDevice>())
```

<a id="sym-505246"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevices::__anonc18cabc50502

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 553 · function

```
UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevices::__anonc18cabc50502(const FString& InName, const FString& InUrl, bool bInIsMediaBundle)
```

Лямбда AST · строки 553–561

```
552 Захват лямбды — [&OutAudioDevices]
554 Объявляет — FMetaHumanLiveLinkAudioDevice AudioDevice;
556 Записывает в AudioDevice.Name значение InName
557 Записывает в AudioDevice.Url значение InUrl
558 Записывает в AudioDevice.IsMediaBundle значение bInIsMediaBundle
560 Вызывает OutAudioDevices.Add(AudioDevice)
```

<a id="sym-505247"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioTracks

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 566 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioTracks(const FMetaHumanLiveLinkAudioDevice & InAudioDevice,TArray<FMetaHumanLiveLinkAudioTrack> & OutAudioTracks,bool & bOutTimedOut,float InTimeout)
```

AST · строки 566–573

```
568 Объявляет — TSharedPtr<FMediaPlayerQuery> MediaPlayerQuery = MakeShared<FMediaPlayerQuery>(InAudioDevice, FMetaHumanLiveLinkAudioTrack());
569 Вызывает MediaPlayerQuery->Start(true /* bInFormatsFiltered, N/A here */, InTimeout)
571 Записывает в OutAudioTracks значение MediaPlayerQuery->AudioTracks
572 Записывает в bOutTimedOut значение MediaPlayerQuery->bTimedOut
```

<a id="sym-505248"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioFormats

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 575 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioFormats(const FMetaHumanLiveLinkAudioTrack & InAudioTrack,TArray<FMetaHumanLiveLinkAudioFormat> & OutAudioFormats,bool & bOutTimedOut,float InTimeout)
```

AST · строки 575–582

```
577 Объявляет — TSharedPtr<FMediaPlayerQuery> MediaPlayerQuery = MakeShared<FMediaPlayerQuery>(InAudioTrack.AudioDevice, InAudioTrack);
578 Вызывает MediaPlayerQuery->Start(true /* bInFormatsFiltered, N/A here */, InTimeout)
580 Записывает в OutAudioFormats значение MediaPlayerQuery->AudioFormats
581 Записывает в bOutTimedOut значение MediaPlayerQuery->bTimedOut
```

<a id="sym-505249"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::CreateAudioSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 584 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::CreateAudioSource(FLiveLinkSourceHandle & OutAudioSource,bool & bOutSucceeded)
```

AST · строки 584–600

```
586 Если (!IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
588   Записывает в bOutSucceeded значение false
589   Завершает вызов без значения
592 Объявляет — TSharedPtr<FMetaHumanLocalLiveLinkSource> AudioSource = MakeShared<FMetaHumanAudioLiveLinkSource>();
594 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
595 Объявляет — const FGuid GUID = LiveLinkClient.AddSource(AudioSource);
597 Вызывает OutAudioSource.SetSourcePointer(AudioSource)
599 Записывает в bOutSucceeded значение GUID.IsValid()
```

<a id="sym-505250"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::CreateAudioSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 602 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::CreateAudioSubject(const FLiveLinkSourceHandle & InAudioSource,const FMetaHumanLiveLinkAudioFormat & InAudioFormat,const FString & InSubjectName,FLiveLinkSubjectKey & OutAudioSubject,bool & bOutSucceeded,float InStartTimeout,float InFormatWaitTime,float InSampleTimeout)
```

AST · строки 602–638

```
604 Если (!IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
606   Записывает в bOutSucceeded значение false
607   Завершает вызов без значения
610 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
612 Если (InAudioSource.SourcePointer && InAudioSource.SourcePointer->GetSourceType().ToString() == FMetaHumanAudioLiveLinkSource::SourceType.ToString())
614   Объявляет — FMetaHumanAudioLiveLinkSource* AudioSource = (FMetaHumanAudioLiveLinkSource*) InAudioSource.SourcePointer.Get();
616   Объявляет — UMetaHumanAudioLiveLinkSourceSettings* AudioSourceSettings = Cast<UMetaHumanAudioLiveLinkSourceSettings>(LiveLinkClient.GetSourceSettings(AudioSource->GetSourceGuid()));
618   Если (AudioSourceSettings)
620     Объявляет — UMetaHumanAudioLiveLinkSubjectSettings* AudioSubjectSettings = NewObject<UMetaHumanAudioLiveLinkSubjectSettings>(GetTransientPackage());
622     Записывает в AudioSubjectSettings->MediaSourceCreateParams.AudioName значение InAudioFormat.AudioTrack.AudioDevice.Name
623     Записывает в AudioSubjectSettings->MediaSourceCreateParams.AudioURL значение InAudioFormat.AudioTrack.AudioDevice.Url
624     Записывает в AudioSubjectSettings->MediaSourceCreateParams.AudioTrack значение InAudioFormat.AudioTrack.Index
625     Записывает в AudioSubjectSettings->MediaSourceCreateParams.AudioTrackFormat значение InAudioFormat.Index
626     Записывает в AudioSubjectSettings->MediaSourceCreateParams.AudioTrackFormatName значение InAudioFormat.Name
627     Записывает в AudioSubjectSettings->MediaSourceCreateParams.StartTimeout значение InStartTimeout
628     Записывает в AudioSubjectSettings->MediaSourceCreateParams.FormatWaitTime значение InFormatWaitTime
629     Записывает в AudioSubjectSettings->MediaSourceCreateParams.SampleTimeout значение InSampleTimeout
631     Вызывает AudioSubjectSettings->Setup()
633     Записывает в OutAudioSubject значение AudioSourceSettings->RequestSubjectCreation(InSubjectName, AudioSubjectSettings)
637 Записывает в bOutSucceeded значение OutAudioSubject.Source.IsValid()
```

<a id="sym-505251"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetSubjectSettings

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceBlueprint.cpp, строка 640 · function

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetSubjectSettings(const FLiveLinkSubjectKey & InSubject,UObject * & OutSettings)
```

AST · строки 640–651

```
642 Если (!IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
644   Записывает в OutSettings значение nullptr
645   Завершает вызов без значения
648 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
650 Записывает в OutSettings значение LiveLinkClient.GetSubjectSettings(InSubject)
```

<a id="sym-505252"></a>

## UMetaHumanLocalLiveLinkSourceSettings::SetSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceSettings.cpp, строка 8 · function

```
void UMetaHumanLocalLiveLinkSourceSettings::SetSource(FMetaHumanLocalLiveLinkSource * InSource)
```

Выполняет присваивание Source из InSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в Source значение InSource
```

<a id="sym-505253"></a>

## UMetaHumanLocalLiveLinkSourceSettings::RequestSubjectCreation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSourceSettings.cpp, строка 13 · function

```
FLiveLinkSubjectKey UMetaHumanLocalLiveLinkSourceSettings::RequestSubjectCreation(const FString & InSubjectName,UMetaHumanLocalLiveLinkSubjectSettings * InMetaHumanLocalLiveLinkSubjectSettings)
```

Возвращает результат Source->RequestSubjectCreation с аргументами InSubjectName, InMetaHumanLocalLiveLinkSubjectSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает Source->RequestSubjectCreation(InSubjectName, InMetaHumanLocalLiveLinkSubjectSettings)
```

<a id="sym-505254"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanLocalLiveLinkSubject)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-505255"></a>

## FMetaHumanLocalLiveLinkSubject::FMetaHumanLocalLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 18 · function

```
FMetaHumanLocalLiveLinkSubject::FMetaHumanLocalLiveLinkSubject(ILiveLinkClient * InLiveLinkClient,const FGuid & InSourceGuid,const FName & InSubjectName,UMetaHumanLocalLiveLinkSubjectSettings * InSettings)
```

AST · строки 18–24

```
20 Записывает в LiveLinkClient значение InLiveLinkClient
21 Записывает в SourceGuid значение InSourceGuid
22 Записывает в SubjectName значение InSubjectName
23 Записывает в Settings значение InSettings
```

<a id="sym-505256"></a>

## FMetaHumanLocalLiveLinkSubject::~FMetaHumanLocalLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 26 · function

```
FMetaHumanLocalLiveLinkSubject::~FMetaHumanLocalLiveLinkSubject()
```

AST · строки 26–34

```
28 Вызывает Stop()
30 Если (Thread.IsValid())
32   Вызывает Thread->WaitForCompletion()
```

<a id="sym-505257"></a>

## FMetaHumanLocalLiveLinkSubject::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 36 · function

```
void FMetaHumanLocalLiveLinkSubject::Start()
```

AST · строки 36–39

```
38 Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("FMetaHumanLocalLiveLinkSourceProcessing"), 0, TPri_BelowNormal))
```

<a id="sym-505258"></a>

## FMetaHumanLocalLiveLinkSubject::Run

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 41 · function

```
uint32 FMetaHumanLocalLiveLinkSubject::Run()
```

AST · строки 41–79

```
43 Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Display, "Started")
45 Объявляет — UE::MetaHuman::Pipeline::FFrameComplete OnFrameComplete;
46 Вызывает OnFrameComplete.AddRaw(this, &FMetaHumanLocalLiveLinkSubject::FrameComplete)
48 Объявляет — UE::MetaHuman::Pipeline::FProcessComplete OnProcessComplete;
49 Вызывает OnProcessComplete.AddRaw(this, &FMetaHumanLocalLiveLinkSubject::ProcessComplete)
51 Объявляет — UE::MetaHuman::Pipeline::FPipelineRunParameters PipelineRunParameters;
52 Вызывает PipelineRunParameters.SetMode(UE::MetaHuman::Pipeline::EPipelineMode::PushSyncNodes)
53 Вызывает PipelineRunParameters.SetOnFrameComplete(OnFrameComplete)
54 Вызывает PipelineRunParameters.SetOnProcessComplete(OnProcessComplete)
55 Вызывает PipelineRunParameters.SetRestrictStartingToGameThread(false)
58 Записывает в bIsFirstFrame значение true
59 Записывает в bPipelineCompleted значение false
60 Записывает в ProcessingStarted значение FPlatformTime::Seconds()
64 Ветка препроцессора — #if WITH_EDITOR
65   Объявляет — FDelegateHandle AnalyticsShutdownHandler = FEngineAnalytics::OnShutdownEngineAnalytics.AddRaw(this, &FMetaHumanLocalLiveLinkSubject::SendAnalytics);
68 Вызывает Pipeline.Run(PipelineRunParameters)
70 Вызывает SendAnalytics()
72 Ветка препроцессора — #if WITH_EDITOR
73   Вызывает FEngineAnalytics::OnShutdownEngineAnalytics.Remove(AnalyticsShutdownHandler)
76 Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Display, "Finished")
78 Возвращает 0
```

<a id="sym-505259"></a>

## FMetaHumanLocalLiveLinkSubject::Stop

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 81 · function

```
void FMetaHumanLocalLiveLinkSubject::Stop()
```

AST · строки 81–87

```
83 Записывает в bStopTask значение true
84 Записывает в bPipelineCompleted значение true
86 Вызывает Pipeline.Cancel()
```

<a id="sym-505260"></a>

## FMetaHumanLocalLiveLinkSubject::SendLatestUpdate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 89 · function

```
void FMetaHumanLocalLiveLinkSubject::SendLatestUpdate()
```

AST · строки 89–100

```
91 Если (ProcessCompletePipelineData.IsValid())
93   Вызывает AsyncTask(ENamedThreads::GameThread, [SettingsCopy = Settings, ProcessCompletePipelineDataCopy = ProcessCompletePipelineData]() { if (SettingsCopy.IsValid()) { SettingsCopy->UpdateDelegate.Broadcast(ProcessCompletePipelineDataCopy); } })
```

<a id="sym-505261"></a>

## FMetaHumanLocalLiveLinkSubject::SendLatestUpdate::__anonf3fe13cf0102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 93 · function

```
FMetaHumanLocalLiveLinkSubject::SendLatestUpdate::__anonf3fe13cf0102()
```

Лямбда AST · строки 93–98

```
93 Захват лямбды — [SettingsCopy = Settings, ProcessCompletePipelineDataCopy = ProcessCompletePipelineData]
94 Если (SettingsCopy.IsValid())
96   Вызывает SettingsCopy->UpdateDelegate.Broadcast(ProcessCompletePipelineDataCopy)
```

<a id="sym-505262"></a>

## FMetaHumanLocalLiveLinkSubject::RemoveSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 102 · function

```
void FMetaHumanLocalLiveLinkSubject::RemoveSubject()
```

AST · строки 102–112

```
104 Вызывает AsyncTask(ENamedThreads::GameThread, [this]() { if (!bStopTask) { Stop(); LiveLinkClient->RemoveSubject_AnyThread({ SourceGuid, SubjectName }); } })
```

<a id="sym-505263"></a>

## FMetaHumanLocalLiveLinkSubject::RemoveSubject::__anonf3fe13cf0202

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 104 · function

```
FMetaHumanLocalLiveLinkSubject::RemoveSubject::__anonf3fe13cf0202()
```

Лямбда AST · строки 104–111

```
104 Захват лямбды — [this]
105 Если (!bStopTask)
107   Вызывает Stop()
109   Вызывает LiveLinkClient->RemoveSubject_AnyThread({ SourceGuid, SubjectName })
```

<a id="sym-505264"></a>

## FMetaHumanLocalLiveLinkSubject::ReloadSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 114 · function

```
void FMetaHumanLocalLiveLinkSubject::ReloadSubject()
```

AST · строки 114–128

```
116 Вызывает AsyncTask(ENamedThreads::GameThread, [this]() { if (!bStopTask) { Stop(); FLiveLinkSubjectPreset Preset = LiveLinkClient->GetSubjectPreset({ SourceGuid, SubjectName }, nullptr); LiveLinkClient->RemoveSubject_AnyThread({ SourceGuid, SubjectName }); LiveLinkClient->CreateSubject(Preset); } })
```

<a id="sym-505265"></a>

## FMetaHumanLocalLiveLinkSubject::ReloadSubject::__anonf3fe13cf0302

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 116 · function

```
FMetaHumanLocalLiveLinkSubject::ReloadSubject::__anonf3fe13cf0302()
```

Лямбда AST · строки 116–127

```
116 Захват лямбды — [this]
117 Если (!bStopTask)
119   Вызывает Stop()
121   Объявляет — FLiveLinkSubjectPreset Preset = LiveLinkClient->GetSubjectPreset({ SourceGuid, SubjectName }, nullptr);
123   Вызывает LiveLinkClient->RemoveSubject_AnyThread({ SourceGuid, SubjectName })
125   Вызывает LiveLinkClient->CreateSubject(Preset)
```

<a id="sym-505266"></a>

## FMetaHumanLocalLiveLinkSubject::FrameComplete

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 130 · function

```
void FMetaHumanLocalLiveLinkSubject::FrameComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 130–175

```
132 Если (bStopTask)
137   Завершает вызов без значения
140 Операция — NumProcessedFrames++
142 Вызывает AsyncTask(ENamedThreads::GameThread, [SettingsCopy = Settings, InPipelineData]() { if (SettingsCopy.IsValid()) { SettingsCopy->UpdateDelegate.Broadcast(InPipelineData); } })
149 Вызывает ExtractPipelineData(InPipelineData)
151 Если (Timestamps.Num() > 1)
153   Вызывает Timestamps.ValueSort(TLess<double>())
155   Объявляет — TArray<double> SortedValues;
156   Вызывает Timestamps.GenerateValueArray(SortedValues)
158   Обновляет LatencyTotal операцией += с SortedValues[SortedValues.Num() - 1] - SortedValues[0]
161 Если (bIsFirstFrame)
163   Записывает в bIsFirstFrame значение false
164   Вызывает PushStaticData()
167 Если (Animation.AnimationData.IsEmpty())
169   Завершает вызов без значения
172 Операция — NumAnimationFrames++
174 Вызывает PushFrameData()
```

<a id="sym-505267"></a>

## FMetaHumanLocalLiveLinkSubject::FrameComplete::__anonf3fe13cf0402

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 142 · function

```
FMetaHumanLocalLiveLinkSubject::FrameComplete::__anonf3fe13cf0402()
```

Лямбда AST · строки 142–147

```
142 Захват лямбды — [SettingsCopy = Settings, InPipelineData]
143 Если (SettingsCopy.IsValid())
145   Вызывает SettingsCopy->UpdateDelegate.Broadcast(InPipelineData)
```

<a id="sym-505268"></a>

## FMetaHumanLocalLiveLinkSubject::ProcessComplete

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 177 · function

```
void FMetaHumanLocalLiveLinkSubject::ProcessComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 177–189

```
179 Записывает в bPipelineCompleted значение true
181 Записывает в ProcessCompletePipelineData значение InPipelineData
183 Вызывает AsyncTask(ENamedThreads::GameThread, [SettingsCopy = Settings, InPipelineData]() { if (SettingsCopy.IsValid()) { SettingsCopy->UpdateDelegate.Broadcast(InPipelineData); } })
```

<a id="sym-505269"></a>

## FMetaHumanLocalLiveLinkSubject::ProcessComplete::__anonf3fe13cf0502

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 183 · function

```
FMetaHumanLocalLiveLinkSubject::ProcessComplete::__anonf3fe13cf0502()
```

Лямбда AST · строки 183–188

```
183 Захват лямбды — [SettingsCopy = Settings, InPipelineData]
184 Если (SettingsCopy.IsValid())
186   Вызывает SettingsCopy->UpdateDelegate.Broadcast(InPipelineData)
```

<a id="sym-505270"></a>

## FMetaHumanLocalLiveLinkSubject::PushStaticData

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 191 · function

```
bool FMetaHumanLocalLiveLinkSubject::PushStaticData()
```

AST · строки 191–223

```
193 Записывает в StaticData значение FLiveLinkBaseStaticData()
195 Объявляет — const TMap<FString, float> RawControls = GuiToRawControlsUtils::ConvertGuiToRawControls(TMap<FString, float> {});
196 Перебор — for (const TPair<FString, float>& RawControl : RawControls)
198   Вызывает StaticData.PropertyNames.Add(FName(RawControl.Key))
201 Вызывает StaticData.PropertyNames.Add("HeadControlSwitch")
202 Вызывает StaticData.PropertyNames.Add("HeadRoll")
203 Вызывает StaticData.PropertyNames.Add("HeadPitch")
204 Вызывает StaticData.PropertyNames.Add("HeadYaw")
205 Вызывает StaticData.PropertyNames.Add("HeadTranslationX")
206 Вызывает StaticData.PropertyNames.Add("HeadTranslationY")
207 Вызывает StaticData.PropertyNames.Add("HeadTranslationZ")
209 Вызывает StaticData.PropertyNames.Add("MHFDSVersion")
210 Вызывает StaticData.PropertyNames.Add("DisableFaceOverride")
212 Объявляет — FLiveLinkStaticDataStruct StaticDataStruct = FLiveLinkStaticDataStruct(FLiveLinkBaseStaticData::StaticStruct());
213 Записывает в *StaticDataStruct.Cast<FLiveLinkBaseStaticData>() значение StaticData
215 Если (!bStopTask)
217   Вызывает LiveLinkClient->PushSubjectStaticData_AnyThread({ SourceGuid, SubjectName }, ULiveLinkBasicRole::StaticClass(), MoveTemp(StaticDataStruct))
220 Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Display, "New static data for subject \"%ls\"", *SubjectName.ToString())
222 Возвращает true
```

<a id="sym-505271"></a>

## FMetaHumanLocalLiveLinkSubject::PushFrameData

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 225 · function

```
bool FMetaHumanLocalLiveLinkSubject::PushFrameData()
```

AST · строки 225–271

```
227 Объявляет — FLiveLinkFrameDataStruct FrameDataStruct = FLiveLinkFrameDataStruct(FLiveLinkBaseFrameData::StaticStruct());
228 Объявляет — FLiveLinkBaseFrameData& FrameData = *FrameDataStruct.Cast<FLiveLinkBaseFrameData>();
230 Перебор — for (const TPair<FString, float>& AnimationData : Animation.AnimationData)
232   Вызывает FrameData.PropertyValues.Add(AnimationData.Value)
236 Объявляет — const FTransform HeadPose = FMetaHumanHeadTransform::MeshToBone(Animation.Pose);
238 Объявляет — const FRotator HeadRotator = HeadPose.Rotator();
239 Объявляет — const FVector HeadTranslation = Animation.Pose.GetTranslation();
241 Вызывает FrameData.PropertyValues.Add(HeadControlSwitch)
242 Вызывает FrameData.PropertyValues.Add(HeadRotator.Roll)
243 Вызывает FrameData.PropertyValues.Add(HeadRotator.Pitch)
244 Вызывает FrameData.PropertyValues.Add(HeadRotator.Yaw)
245 Вызывает FrameData.PropertyValues.Add(HeadTranslation.X)
246 Вызывает FrameData.PropertyValues.Add(HeadTranslation.Y)
247 Вызывает FrameData.PropertyValues.Add(HeadTranslation.Z)
249 Вызывает FrameData.PropertyValues.Add(1)
250 Вызывает FrameData.PropertyValues.Add(1)
252 Ветка препроцессора — #if WITH_EDITOR
253   Записывает в FrameData.Timestamps значение Timestamps
256 Записывает в FrameData.MetaData.SceneTime значение SceneTime
258 Вызывает FrameData.MetaData.StringMetaData.Add("IsNeutralFrame", bIsNeutralFrame ? "true" : "false")
259 Вызывает FrameData.MetaData.StringMetaData.Add("HeadPoseMode", FString::Printf(TEXT("%i"), EnumToUnderlyingType(HeadPoseMode)))
261 Вызывает Settings->PreProcess(StaticData, FrameData)
263 Если (!bStopTask)
265   Вызывает LiveLinkClient->PushSubjectFrameData_AnyThread({ SourceGuid, SubjectName }, MoveTemp(FrameDataStruct))
268 Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Verbose, "New frame")
270 Возвращает true
```

<a id="sym-505272"></a>

## FMetaHumanLocalLiveLinkSubject::IsRunning

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 273 · function

```
bool FMetaHumanLocalLiveLinkSubject::IsRunning() const
```

Возвращает результат применения оператора ! к bPipelineCompleted.

AST · строки 273–276

```
275 Возвращает !bPipelineCompleted
```

<a id="sym-505273"></a>

## FMetaHumanLocalLiveLinkSubject::GetIsRunningPtr

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 278 · function

```
const bool * FMetaHumanLocalLiveLinkSubject::GetIsRunningPtr() const
```

Применяет унарный оператор & к bPipelineCompleted и возвращает результат.

AST · строки 278–281

```
280 Возвращает &bPipelineCompleted
```

<a id="sym-505274"></a>

## FMetaHumanLocalLiveLinkSubject::GetSampleTime

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 283 · function

```
void FMetaHumanLocalLiveLinkSubject::GetSampleTime(const FFrameRate & InFrameRate,FQualifiedFrameTime & OutSampleTime,ETimeSource & OutSampleTimeSource)
```

AST · строки 283–288

```
285 Объявляет — const FTimecode Timecode = FTimecode::FromTimespan(FDateTime::Now().GetTimeOfDay(), InFrameRate, false);
286 Записывает в OutSampleTime значение FQualifiedFrameTime(Timecode, InFrameRate)
287 Записывает в OutSampleTimeSource значение ETimeSource::System
```

<a id="sym-505275"></a>

## FMetaHumanLocalLiveLinkSubject::GetSampleTime

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 290 · function

```
void FMetaHumanLocalLiveLinkSubject::GetSampleTime(const TOptional<FTimecode> & InOptionalTimecode,const FFrameRate & InFrameRate,FQualifiedFrameTime & OutSampleTime,ETimeSource & OutSampleTimeSource)
```

AST · строки 290–301

```
292 Если (InOptionalTimecode.IsSet())
294   Записывает в OutSampleTime значение FQualifiedFrameTime(InOptionalTimecode.GetValue(), InFrameRate)
295   Записывает в OutSampleTimeSource значение ETimeSource::Media
297 Иначе
299   Вызывает FMetaHumanLocalLiveLinkSubject::GetSampleTime(InFrameRate, OutSampleTime, OutSampleTimeSource)
```

<a id="sym-505276"></a>

## FMetaHumanLocalLiveLinkSubject::SendAnalytics

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubject.cpp, строка 303 · function

```
void FMetaHumanLocalLiveLinkSubject::SendAnalytics()
```

AST · строки 303–333

```
305 Если (GEngine->AreEditorAnalyticsEnabled() && FEngineAnalytics::IsAvailable())
307   Вызывает FinalizeAnalyticsItems()
309   Вызывает AnalyticsItems.Add(TEXT("NumProcessedFrames"), LexToString(NumProcessedFrames))
310   Вызывает AnalyticsItems.Add(TEXT("NumAnimationFrames"), LexToString(NumAnimationFrames))
311   Вызывает AnalyticsItems.Add(TEXT("Duration"), LexToString(FPlatformTime::Seconds() - ProcessingStarted))
312   Если (LatencyTotal > 0 && NumProcessedFrames > 0)
314     Вызывает AnalyticsItems.Add(TEXT("Latency"), LexToString((LatencyTotal / NumProcessedFrames) * 1000))
317   Объявляет — TArray<FAnalyticsEventAttribute> AnalyticsEvents;
319   Перебор — for (const TPair<FString, FString>& AnalyticsItem : AnalyticsItems)
321     Вызывает AnalyticsEvents.Add(FAnalyticsEventAttribute(AnalyticsItem.Key, AnalyticsItem.Value))
324   Ветка препроцессора — #if 0
325     Перебор — for (const FAnalyticsEventAttribute& Attr : AnalyticsEvents)
327       Вызывает UE_LOGF(LogTemp, Warning, "[%ls] [%ls]", *Attr.GetName(), *Attr.GetValue())
329     Ветка препроцессора — #else
330       Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.MetaHumanLiveLinkPlugin.ProcessInfo"), AnalyticsEvents)
```

<a id="sym-505277"></a>

## SMetaHumanLocalLiveLinkSubjectMonitorWidget::~SMetaHumanLocalLiveLinkSubjectMonitorWidget

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubjectMonitorWidget.cpp, строка 9 · function

```
SMetaHumanLocalLiveLinkSubjectMonitorWidget::~SMetaHumanLocalLiveLinkSubjectMonitorWidget()
```

AST · строки 9–15

```
11 Если (Settings)
13   Вызывает Settings->SetMonitoring(EMetaHumanLocalLiveLinkSubjectMonitoring::Basic, false)
```

<a id="sym-505278"></a>

## SMetaHumanLocalLiveLinkSubjectMonitorWidget::Construct

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubjectMonitorWidget.cpp, строка 17 · function

```
void SMetaHumanLocalLiveLinkSubjectMonitorWidget::Construct(const FArguments & InArgs,UMetaHumanLocalLiveLinkSubjectSettings * InSettings)
```

AST · строки 17–25

```
19 Записывает в Settings значение InSettings
21 Если (Settings)
23   Вызывает Settings->SetMonitoring(EMetaHumanLocalLiveLinkSubjectMonitoring::Basic, true)
```

<a id="sym-505279"></a>

## SMetaHumanLocalLiveLinkSubjectMonitorWidget::AddReferencedObjects

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubjectMonitorWidget.cpp, строка 27 · function

```
void SMetaHumanLocalLiveLinkSubjectMonitorWidget::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление InCollector.AddReferencedObject с аргументами Settings. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает InCollector.AddReferencedObject(Settings)
```

<a id="sym-505280"></a>

## SMetaHumanLocalLiveLinkSubjectMonitorWidget::GetReferencerName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubjectMonitorWidget.cpp, строка 32 · function

```
FString SMetaHumanLocalLiveLinkSubjectMonitorWidget::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SMetaHumanLocalLiveLinkSubjectMonitorWidget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TEXT("SMetaHumanLocalLiveLinkSubjectMonitorWidget")
```

<a id="sym-505281"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::Setup

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubjectSettings.cpp, строка 11 · function

```
void UMetaHumanLocalLiveLinkSubjectSettings::Setup()
```

AST · строки 11–15

```
13 Записывает в Role значение ULiveLinkBasicRole::StaticClass()
14 Записывает в InterpolationProcessor значение NewObject<ULiveLinkBasicFrameInterpolationProcessor>(this)
```

<a id="sym-505282"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::SetSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubjectSettings.cpp, строка 17 · function

```
void UMetaHumanLocalLiveLinkSubjectSettings::SetSubject(FMetaHumanLocalLiveLinkSubject * InSubject)
```

AST · строки 17–26

```
19 Записывает в Subject значение InSubject
20 Записывает в bIsLiveProcessing значение true
22 Вызывает Monitoring.Add(EMetaHumanLocalLiveLinkSubjectMonitoring::Basic, 0)
23 Вызывает Monitoring.Add(EMetaHumanLocalLiveLinkSubjectMonitoring::Advanced, 0)
25 Вызывает UpdateDelegate.AddUObject(this, &UMetaHumanLocalLiveLinkSubjectSettings::OnUpdate)
```

<a id="sym-505283"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::ReloadSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubjectSettings.cpp, строка 28 · function

```
void UMetaHumanLocalLiveLinkSubjectSettings::ReloadSubject()
```

AST · строки 28–34

```
30 Если (Subject)
32   Вызывает Subject->ReloadSubject()
```

<a id="sym-505284"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::RemoveSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubjectSettings.cpp, строка 36 · function

```
void UMetaHumanLocalLiveLinkSubjectSettings::RemoveSubject()
```

AST · строки 36–42

```
38 Если (Subject)
40   Вызывает Subject->RemoveSubject()
```

<a id="sym-505285"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::SetMonitoring

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubjectSettings.cpp, строка 44 · function

```
void UMetaHumanLocalLiveLinkSubjectSettings::SetMonitoring(EMetaHumanLocalLiveLinkSubjectMonitoring InMonitoringLevel,bool bInIsMonitoring)
```

AST · строки 44–64

```
46 Если (!Monitoring.Contains(InMonitoringLevel))
48   Вызывает Monitoring.Add(InMonitoringLevel, 0)
51 Если (bInIsMonitoring)
53   Операция — Monitoring[InMonitoringLevel]++
55 Иначе
55   Если (Monitoring[InMonitoringLevel] > 0)
57     Операция — Monitoring[InMonitoringLevel]--
60 Если (bInIsMonitoring && Subject)
62   Вызывает Subject->SendLatestUpdate()
```

<a id="sym-505286"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::OnUpdate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanLocalLiveLinkSubjectSettings.cpp, строка 66 · function

```
void UMetaHumanLocalLiveLinkSubjectSettings::OnUpdate(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 66–129

```
68 Если (Monitoring[EMetaHumanLocalLiveLinkSubjectMonitoring::Basic] > 0)
73   Вызывает check(IsInGameThread())
75   Объявляет — const UE::MetaHuman::Pipeline::EPipelineExitStatus ExitStatus = InPipelineData->GetExitStatus();
76   Если (ExitStatus != UE::MetaHuman::Pipeline::EPipelineExitStatus::Unknown)
78     Если (ExitStatus == UE::MetaHuman::Pipeline::EPipelineExitStatus::Ok || ExitStatus == UE::MetaHuman::Pipeline::EPipelineExitStatus::Aborted)
80       Записывает в StateEnum значение EMetaHumanLocalLiveLinkSubjectState::Completed
81       Записывает в State значение "Completed"
82       Записывает в StateLED значение FColor::Green
84     Иначе
86       Записывает в StateEnum значение EMetaHumanLocalLiveLinkSubjectState::Error
87       Записывает в StateError значение InPipelineData->GetErrorNodeMessage()
88       Записывает в State значение FString::Printf(TEXT("Error (%s)"), *StateError)
89       Записывает в StateLED значение FColor::Red
92   Иначе
94     Записывает в FrameNumber значение InPipelineData->GetFrameNumber()
95     Записывает в Frame значение FString::Printf(TEXT("%05d"), FrameNumber)
97     Объявляет — double Now = FPlatformTime::Seconds();
99     Если (FPSCount == 0)
101       Записывает в FPSStart значение Now
104     Операция — FPSCount++
106     Если (Now - FPSStart > 2)
108       Записывает в ProcessingRate значение (FPSCount - 1) / (Now - FPSStart)
109       Записывает в FPSCount значение 0
112     Если (ProcessingRate > 0)
114       Записывает в FPS значение FString::Printf(TEXT("%0.2f"), ProcessingRate)
116       Записывает в CaptureRate значение InPipelineData->GetData<float>("MediaPlayer.Capture FPS")
118       Если (CaptureRate > 0 && FMath::Abs(ProcessingRate - CaptureRate) > 2)
120         Обновляет FPS операцией += с FString::Printf(TEXT(" (Capture FPS %0.2f)"), CaptureRate)
123     Иначе
125       Записывает в FPS значение TEXT("Calculating...")
```

<a id="sym-505287"></a>

## FMetaHumanMediaSamplerLiveLinkSubject::FMetaHumanMediaSamplerLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSamplerLiveLinkSubject.cpp, строка 7 · function

```
FMetaHumanMediaSamplerLiveLinkSubject::FMetaHumanMediaSamplerLiveLinkSubject(ILiveLinkClient * InLiveLinkClient,const FGuid & InSourceGuid,const FName & InSubjectName,UMetaHumanLocalLiveLinkSubjectSettings * InSettings)
```

AST · строки 7–9

```
7 Инициализирует — : FMetaHumanLocalLiveLinkSubject(InLiveLinkClient, InSourceGuid, InSubjectName, InSettings)
8 Пустое тело функции.
```

<a id="sym-505288"></a>

## FMetaHumanMediaSamplerLiveLinkSubject::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSamplerLiveLinkSubject.cpp, строка 11 · function

```
void FMetaHumanMediaSamplerLiveLinkSubject::Start()
```

AST · строки 11–16

```
13 Вызывает FMetaHumanLocalLiveLinkSubject::Start()
15 Вызывает MediaSamplerRunnable.Start([this]() { MediaSamplerMain(); })
```

<a id="sym-505289"></a>

## FMetaHumanMediaSamplerLiveLinkSubject::Start::__anon49e909580102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSamplerLiveLinkSubject.cpp, строка 15 · function

```
FMetaHumanMediaSamplerLiveLinkSubject::Start::__anon49e909580102()
```

Лямбда AST · строки 15–15

```
15 Захват лямбды — [this]
15 Вызывает MediaSamplerMain()
```

<a id="sym-505290"></a>

## FMetaHumanMediaSamplerLiveLinkSubject::Stop

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSamplerLiveLinkSubject.cpp, строка 18 · function

```
void FMetaHumanMediaSamplerLiveLinkSubject::Stop()
```

AST · строки 18–26

```
20 Вызывает FMetaHumanLocalLiveLinkSubject::Stop()
22 Если (MediaSamplerRunnable.Thread.IsValid())
24   Вызывает MediaSamplerRunnable.Thread->WaitForCompletion()
```

<a id="sym-505291"></a>

## FMetaHumanMediaSamplerLiveLinkSubject::FMediaSamplerRunnable::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSamplerLiveLinkSubject.cpp, строка 28 · function

```
void FMetaHumanMediaSamplerLiveLinkSubject::FMediaSamplerRunnable::Start(TFunction<void ()> InMainFunction)
```

Границы Ctags · строки 28–33

```
30 Записывает в MainFunction значение InMainFunction
32 Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("FMediaSamplerRunnable"), 0, TPri_Normal))
```

<a id="sym-505292"></a>

## FMetaHumanMediaSamplerLiveLinkSubject::FMediaSamplerRunnable::Run

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSamplerLiveLinkSubject.cpp, строка 35 · function

```
uint32 FMetaHumanMediaSamplerLiveLinkSubject::FMediaSamplerRunnable::Run()
```

Границы Ctags · строки 35–40

```
37 Вызывает MainFunction()
39 Возвращает 0
```

<a id="sym-505293"></a>

## SMetaHumanMediaSourceWidgetImpl::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 32 · function

```
SMetaHumanMediaSourceWidgetImpl::SLATE_BEGIN_ARGS(SMetaHumanMediaSourceWidgetImpl)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-505294"></a>

## SMetaHumanMediaSourceWidgetImpl::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 33 · prototype

```
SMetaHumanMediaSourceWidgetImpl::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-505295"></a>

## SMetaHumanMediaSourceWidgetImpl::OnAssetsAddedOrDeleted

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 37 · prototype

```
void SMetaHumanMediaSourceWidgetImpl::OnAssetsAddedOrDeleted(TConstArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0506.md#sym-505335)

<a id="sym-505296"></a>

## SMetaHumanMediaSourceWidgetImpl::OnAssetRenamed

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 38 · prototype

```
void SMetaHumanMediaSourceWidgetImpl::OnAssetRenamed(const FAssetData & InAsset,const FString & InOldObjectPath)
```

[Разбор связанной реализации](symbols-0506.md#sym-505336)

<a id="sym-505297"></a>

## SMetaHumanMediaSourceWidgetImpl::PopulateDevices

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 39 · prototype

```
void SMetaHumanMediaSourceWidgetImpl::PopulateDevices()
```

[Разбор связанной реализации](symbols-0506.md#sym-505337)

<a id="sym-505298"></a>

## SMetaHumanMediaSourceWidgetImpl::OnVideoDeviceSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 69 · prototype

```
void SMetaHumanMediaSourceWidgetImpl::OnVideoDeviceSelected(SMetaHumanStringCombo::FComboItemType InItem)
```

[Разбор связанной реализации](symbols-0506.md#sym-505338)

<a id="sym-505299"></a>

## SMetaHumanMediaSourceWidgetImpl::OnVideoTrackSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 70 · prototype

```
void SMetaHumanMediaSourceWidgetImpl::OnVideoTrackSelected(SMetaHumanStringCombo::FComboItemType InItem)
```

[Разбор связанной реализации](symbols-0506.md#sym-505339)

<a id="sym-505300"></a>

## SMetaHumanMediaSourceWidgetImpl::OnVideoTrackFormatSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 71 · prototype

```
void SMetaHumanMediaSourceWidgetImpl::OnVideoTrackFormatSelected(SMetaHumanStringCombo::FComboItemType InItem)
```

[Разбор связанной реализации](symbols-0506.md#sym-505340)

<a id="sym-505301"></a>

## SMetaHumanMediaSourceWidgetImpl::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 73 · prototype

```
SMetaHumanMediaSourceWidgetImpl::DECLARE_DELEGATE_OneParam(FOnDeviceSelectedDelegate,SMetaHumanStringCombo::FComboItemType)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeviceSelectedDelegate,SMetaHumanStringCombo::FComboItemType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-505302"></a>

## SMetaHumanMediaSourceWidgetImpl::OnMediaAssetSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 75 · prototype

```
void SMetaHumanMediaSourceWidgetImpl::OnMediaAssetSelected(const FAssetData & InAssetData,TRetainedRef<const FString> InPrefixUrl,FOnDeviceSelectedDelegate OnDeviceSelected)
```

[Разбор связанной реализации](symbols-0506.md#sym-505344)

<a id="sym-505303"></a>

## SMetaHumanMediaSourceWidgetImpl::GetDeviceSwitcherIndex

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 78 · prototype

```
int32 SMetaHumanMediaSourceWidgetImpl::GetDeviceSwitcherIndex() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505345)

<a id="sym-505304"></a>

## SMetaHumanMediaSourceWidgetImpl::OnAudioDeviceSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 101 · prototype

```
void SMetaHumanMediaSourceWidgetImpl::OnAudioDeviceSelected(SMetaHumanStringCombo::FComboItemType InItem)
```

[Разбор связанной реализации](symbols-0506.md#sym-505341)

<a id="sym-505305"></a>

## SMetaHumanMediaSourceWidgetImpl::OnAudioTrackSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 102 · prototype

```
void SMetaHumanMediaSourceWidgetImpl::OnAudioTrackSelected(SMetaHumanStringCombo::FComboItemType InItem)
```

[Разбор связанной реализации](symbols-0506.md#sym-505342)

<a id="sym-505306"></a>

## SMetaHumanMediaSourceWidgetImpl::OnAudioTrackFormatSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 103 · prototype

```
void SMetaHumanMediaSourceWidgetImpl::OnAudioTrackFormatSelected(SMetaHumanStringCombo::FComboItemType InItem)
```

[Разбор связанной реализации](symbols-0506.md#sym-505343)

<a id="sym-505307"></a>

## SMetaHumanMediaSourceWidgetImpl::GetVideoCurrentDeviceTypeValue

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 105 · prototype

```
int32 SMetaHumanMediaSourceWidgetImpl::GetVideoCurrentDeviceTypeValue() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505346)

<a id="sym-505308"></a>

## SMetaHumanMediaSourceWidgetImpl::OnVideoDeviceTypeValueChanged

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 106 · prototype

```
void SMetaHumanMediaSourceWidgetImpl::OnVideoDeviceTypeValueChanged(int32 InNewValue,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0506.md#sym-505347)

<a id="sym-505309"></a>

## SMetaHumanMediaSourceWidgetImpl::GetAudioCurrentDeviceTypeValue

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 108 · prototype

```
int32 SMetaHumanMediaSourceWidgetImpl::GetAudioCurrentDeviceTypeValue() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505348)

<a id="sym-505310"></a>

## SMetaHumanMediaSourceWidgetImpl::OnAudioDeviceTypeValueChanged

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 109 · prototype

```
void SMetaHumanMediaSourceWidgetImpl::OnAudioDeviceTypeValueChanged(int32 InNewValue,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0506.md#sym-505349)

<a id="sym-505311"></a>

## SMetaHumanMediaSourceWidgetImpl::CanCreate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 118 · prototype

```
bool SMetaHumanMediaSourceWidgetImpl::CanCreate() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505350)

<a id="sym-505312"></a>

## SMetaHumanMediaSourceWidgetImpl::IsBundle

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 127 · prototype

```
bool SMetaHumanMediaSourceWidgetImpl::IsBundle() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505351)

<a id="sym-505313"></a>

## SMetaHumanMediaSourceWidgetImpl::IsMediaSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 128 · prototype

```
bool SMetaHumanMediaSourceWidgetImpl::IsMediaSource() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505352)

<a id="sym-505314"></a>

## SMetaHumanMediaSourceWidgetImpl::IsMediaProfile

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 129 · prototype

```
bool SMetaHumanMediaSourceWidgetImpl::IsMediaProfile() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505353)

<a id="sym-505315"></a>

## SMetaHumanMediaSourceWidgetImpl::GetTrackVisibility

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 130 · prototype

```
EVisibility SMetaHumanMediaSourceWidgetImpl::GetTrackVisibility() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505354)

<a id="sym-505316"></a>

## SMetaHumanMediaSourceWidgetImpl::IsTrackEnabled

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 131 · prototype

```
bool SMetaHumanMediaSourceWidgetImpl::IsTrackEnabled() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505356)

<a id="sym-505317"></a>

## SMetaHumanMediaSourceWidgetImpl::GetTrackTooltip

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 132 · prototype

```
FText SMetaHumanMediaSourceWidgetImpl::GetTrackTooltip() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505357)

<a id="sym-505318"></a>

## SMetaHumanMediaSourceWidgetImpl::GetAdvancedVisibility

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 133 · prototype

```
EVisibility SMetaHumanMediaSourceWidgetImpl::GetAdvancedVisibility() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505355)

<a id="sym-505319"></a>

## SMetaHumanMediaSourceWidgetImpl::GetCreateParams

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 135 · prototype

```
FMetaHumanMediaSourceCreateParams SMetaHumanMediaSourceWidgetImpl::GetCreateParams() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505358)

<a id="sym-505320"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 144 · function

```
void SMetaHumanMediaSourceWidgetImpl::Construct(const FArguments & InArgs,SMetaHumanMediaSourceWidget::EMediaType InMediaType)
```

AST с фрагментами · строки 144–601

```
146 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
148 Вызывает AssetRegistryModule.Get().OnAssetsAdded().AddSP(this, &SMetaHumanMediaSourceWidgetImpl::OnAssetsAddedOrDeleted)
149 Вызывает AssetRegistryModule.Get().OnAssetsRemoved().AddSP(this, &SMetaHumanMediaSourceWidgetImpl::OnAssetsAddedOrDeleted)
150 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddSP(this, &SMetaHumanMediaSourceWidgetImpl::OnAssetRenamed)
152 Записывает в MediaType значение InMediaType
154 Ветка препроцессора — #if WITH_EDITOR
155   Записывает в VideoDeviceType значение SNew(SEnumComboBox, StaticEnum<EMetaHumanLocalLiveLinkSourceDeviceType>()) .Font(IDetailLayoutBuilder::GetDetailFont()) .CurrentValue(this, &SMetaHumanMediaSourceWidgetImpl::GetVideoCurrentDeviceTypeValue) .OnEnumSelectionChanged(this, &SMetaHumanMediaSourceWidgetImpl::OnVideoDeviceTypeValueChanged) .EnumValueSubset(GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bCreateLiveLinkHubInstance"), false, GEngineIni) ? TArray<int32>({ (int32)EMetaHumanLocalLiveLinkSourceDeviceType::CaptureDevice, (int32)EMetaHumanLocalLiveLinkSourceDeviceType::MediaProfile }) : TArray<int32>())
165 Записывает в VideoDeviceCombo значение SNew(SMetaHumanStringCombo, &VideoDeviceItems) .OnItemSelected(this, &SMetaHumanMediaSourceWidgetImpl::OnVideoDeviceSelected)
168 Ветка препроцессора — #if WITH_EDITOR
169   Записывает в VideoDeviceMediaSourcePicker значение SNew(SObjectPropertyEntryBox) .AllowedClass(UMediaSource::StaticClass()) .ObjectPath_Lambda([this]() { return DeviceAssetPath; }) .OnObjectChanged(this, &SMetaHumanMediaSourceWidgetImpl::OnMediaAssetSelected, TRetainedRef<const FString>(UE::MetaHuman::Pipeline::FMediaPlayerNode::MediaSourceURL), FOnDeviceSelectedDelegate::CreateSP(this, &SMetaHumanMediaSourceWidgetImpl::OnVideoDeviceSelected)) .AllowClear(true) .DisplayThumbnail(true)
179   Записывает в VideoDeviceMediaBundlePicker значение SNew(SObjectPropertyEntryBox) .AllowedClass(UMediaBundle::StaticClass()) .ObjectPath_Lambda([this]() { return DeviceAssetPath; }) .OnObjectChanged(this, &SMetaHumanMediaSourceWidgetImpl::OnMediaAssetSelected, TRetainedRef<const FString>(UE::MetaHuman::Pipeline::FMediaPlayerNode::BundleURL), FOnDeviceSelectedDelegate::CreateSP(this, &SMetaHumanMediaSourceWidgetImpl::OnVideoDeviceSelected)) .AllowClear(true) .DisplayThumbnail(true)
189   Записывает в VideoDeviceSwitcher значение SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return GetDeviceSwitcherIndex(); }) + SWidgetSwitcher::Slot() [ VideoDeviceCombo.ToSharedRef() ] + SWidgetSwitcher::Slot() [ VideoDeviceMediaSourcePicker.ToSharedRef() ] + SWidgetSwitcher::Slot() [ VideoDeviceMediaBundlePicker.ToSharedRef() ]
205 Записывает в VideoTrackCombo значение SNew(SMetaHumanStringCombo, &VideoTrackItems) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetTrackVisibility) .IsEnabled(this, &SMetaHumanMediaSourceWidgetImpl::IsTrackEnabled) .ToolTipText(this, &SMetaHumanMediaSourceWidgetImpl::GetTrackTooltip) .OnItemSelected(this, &SMetaHumanMediaSourceWidgetImpl::OnVideoTrackSelected)
211 Записывает в VideoTrackFormatCombo значение SNew(SMetaHumanStringCombo, &VideoTrackFormatItems) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetTrackVisibility) .IsEnabled(this, &SMetaHumanMediaSourceWidgetImpl::IsTrackEnabled) .ToolTipText(this, &SMetaHumanMediaSourceWidgetImpl::GetTrackTooltip) .OnItemSelected(this, &SMetaHumanMediaSourceWidgetImpl::OnVideoTrackFormatSelected)
217 Ветка препроцессора — #if WITH_EDITOR
218   Записывает в AudioDeviceType значение SNew(SEnumComboBox, StaticEnum<EMetaHumanLocalLiveLinkSourceDeviceType>()) .Font(IDetailLayoutBuilder::GetDetailFont()) .CurrentValue(this, &SMetaHumanMediaSourceWidgetImpl::GetAudioCurrentDeviceTypeValue) .OnEnumSelectionChanged(this, &SMetaHumanMediaSourceWidgetImpl::OnAudioDeviceTypeValueChanged) .EnumValueSubset(GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bCreateLiveLinkHubInstance"), false, GEngineIni) ? TArray<int32>({ (int32)EMetaHumanLocalLiveLinkSourceDeviceType::CaptureDevice, (int32)EMetaHumanLocalLiveLinkSourceDeviceType::MediaProfile }) : TArray<int32>())
228 Записывает в AudioDeviceCombo значение SNew(SMetaHumanStringCombo, &AudioDeviceItems) .OnItemSelected(this, &SMetaHumanMediaSourceWidgetImpl::OnAudioDeviceSelected)
231 Ветка препроцессора — #if WITH_EDITOR
232   Записывает в AudioDeviceMediaSourcePicker значение SNew(SObjectPropertyEntryBox) .AllowedClass(UMediaSource::StaticClass()) .ObjectPath_Lambda([this]() { return DeviceAssetPath; }) .OnObjectChanged(this, &SMetaHumanMediaSourceWidgetImpl::OnMediaAssetSelected, TRetainedRef<const FString>(UE::MetaHuman::Pipeline::FMediaPlayerNode::MediaSourceURL), FOnDeviceSelectedDelegate::CreateSP(this, &SMetaHumanMediaSourceWidgetImpl::OnAudioDeviceSelected)) .AllowClear(true) .DisplayThumbnail(true)
242   Записывает в AudioDeviceMediaBundlePicker значение SNew(SObjectPropertyEntryBox) .AllowedClass(UMediaBundle::StaticClass()) .ObjectPath_Lambda([this]() { return DeviceAssetPath; }) .OnObjectChanged(this, &SMetaHumanMediaSourceWidgetImpl::OnMediaAssetSelected, TRetainedRef<const FString>(UE::MetaHuman::Pipeline::FMediaPlayerNode::BundleURL), FOnDeviceSelectedDelegate::CreateSP(this, &SMetaHumanMediaSourceWidgetImpl::OnAudioDeviceSelected)) .AllowClear(true) .DisplayThumbnail(true)
252   Записывает в AudioDeviceSwitcher значение SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return GetDeviceSwitcherIndex(); }) + SWidgetSwitcher::Slot() [ AudioDeviceCombo.ToSharedRef() ] + SWidgetSwitcher::Slot() [ AudioDeviceMediaSourcePicker.ToSharedRef() ] + SWidgetSwitcher::Slot() [ AudioDeviceMediaBundlePicker.ToSharedRef() ]
268 Записывает в AudioTrackCombo значение SNew(SMetaHumanStringCombo, &AudioTrackItems) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetTrackVisibility) .IsEnabled(this, &SMetaHumanMediaSourceWidgetImpl::IsTrackEnabled) .ToolTipText(this, &SMetaHumanMediaSourceWidgetImpl::GetTrackTooltip) .OnItemSelected(this, &SMetaHumanMediaSourceWidgetImpl::OnAudioTrackSelected)
274 Записывает в AudioTrackFormatCombo значение SNew(SMetaHumanStringCombo, &AudioTrackFormatItems) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetTrackVisibility) .IsEnabled(this, &SMetaHumanMediaSourceWidgetImpl::IsTrackEnabled) .ToolTipText(this, &SMetaHumanMediaSourceWidgetImpl::GetTrackTooltip) .OnItemSelected(this, &SMetaHumanMediaSourceWidgetImpl::OnAudioTrackFormatSelected)
280 Записывает в AdvancedCheckBox значение SNew(SCheckBox)
282 Записывает в FilteredWidget значение SNew(SCheckBox) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetAdvancedVisibility) .ToolTipText(LOCTEXT("FilteredTooltip", "Filter the formats to show only the most relevant ones")) .IsChecked_Lambda([this]() { return bVideoTrackFormatItemsFiltered ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InState) { bVideoTrackFormatItemsFiltered = (InState == ECheckBoxState::Checked); OnVideoTrackSelected(VideoTrackCombo->CurrentItem); })
296 Записывает в StartTimeoutWidget значение SNew(SNumericEntryBox<float>) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetAdvancedVisibility)
298 Фрагмент с неоднозначным синтаксисом — #if WITH_EDITOR .Font(IDetailLayoutBuilder::GetDetailFont()) #endif .ToolTipText(LOCTEXT("StartTimeoutTooltip", "Timeout for waiting for media to open")) .Value_Lambda([this]() { return StartTimeout; }) .OnValueCommitted_Lambda([this](float InValue, ETextCommit::Type) { StartTimeout = InValue; }); FormatWaitTimeWidget = SNew(SNumericEntryBox<float>) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetAdvancedVisibility) #if WITH_EDITOR .Font(IDetailLayoutBuilder::GetDetailFont()) #endif .ToolTipText(LOCTEXT("FormatWaitTimeTooltip", "Time to wait for format changes to take effect")) .Value_Lambda([this]() { return FormatWaitTime; }) .OnValueCommitted_Lambda([this](float InValue, ETextCommit::Type) { FormatWaitTime = InValue; }); SampleTimeoutWidget = SNew(SNumericEntryBox<float>) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetAdvancedVisibility) #if WITH_EDITOR .Font(IDetailLayoutBuilder::GetDetailFont()) #endif .ToolTipText(LOCTEXT("SampleTimeoutTooltip", "Timeout for waiting on first media sample to arrive")) .Value_Lambda([this]() { return SampleTimeout; }) .OnValueCommitted_Lambda([this](float InValue, ETextCommit::Type) { SampleTimeout = InValue; }); PopulateDevices(); const float Padding = 5; const float FirstColWidth = 140; TSharedPtr<SVerticalBox> Layout = SNew(SVerticalBox); if (MediaType == SMetaHumanMediaSourceWidget::EMediaType::Video || MediaType == SMetaHumanMediaSourceWidget::EMediaType::VideoAndAudio) { Layout->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(Padding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("VideoDevice", "Video Device")) .MinDesiredWidth(FirstColWidth) ] + SHorizontalBox::Slot() .AutoWidth() [ #if WITH_EDITOR VideoDeviceSwitcher.ToSharedRef() #else VideoDeviceCombo.ToSharedRef() #endif ] ] + SVerticalBox::Slot() .Padding(Padding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("VideoTrack", "Video Track")) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetTrackVisibility) .MinDesiredWidth(FirstColWidth) ] + SHorizontalBox::Slot() .AutoWidth() [ VideoTrackCombo.ToSharedRef() ] ] + SVerticalBox::Slot() .Padding(Padding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("VideoTrackFormat", "Video Track Format")) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetTrackVisibility) .MinDesiredWidth(FirstColWidth) ] + SHorizontalBox::Slot() .AutoWidth() [ VideoTrackFormatCombo.ToSharedRef() ] ] ]; } if (MediaType == SMetaHumanMediaSourceWidget::EMediaType::Audio || MediaType == SMetaHumanMediaSourceWidget::EMediaType::VideoAndAudio) { Layout->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(Padding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AudioDevice", "Audio Device")) .MinDesiredWidth(FirstColWidth) ] + SHorizontalBox::Slot() .AutoWidth() [ #if WITH_EDITOR AudioDeviceSwitcher.ToSharedRef() #else AudioDeviceCombo.ToSharedRef() #endif ] ] + SVerticalBox::Slot() .Padding(Padding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AudioTrack", "Audio Track")) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetTrackVisibility) .MinDesiredWidth(FirstColWidth) ] + SHorizontalBox::Slot() .AutoWidth() [ AudioTrackCombo.ToSharedRef() ] ] + SVerticalBox::Slot() .Padding(Padding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AudioTrackFormat", "Audio Track Format")) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetTrackVisibility) .MinDesiredWidth(FirstColWidth) ] + SHorizontalBox::Slot() .AutoWidth() [ AudioTrackFormatCombo.ToSharedRef() ] ] ]; } Layout->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(Padding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Advanced", "Advanced")) .MinDesiredWidth(FirstColWidth) ] + SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() [ AdvancedCheckBox.ToSharedRef() ] + SHorizontalBox::Slot() .Padding(Padding * 6, 0) .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(Padding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Filtered", "Filter Format List")) .ToolTipText(LOCTEXT("FilteredTooltip", "Filter the formats to show only the most relevant ones")) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetAdvancedVisibility) .MinDesiredWidth(FirstColWidth) ] + SHorizontalBox::Slot() .AutoWidth() [ FilteredWidget.ToSharedRef() ] ] + SVerticalBox::Slot() .Padding(Padding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("StartTimeout", "Start Timeout")) .ToolTipText(LOCTEXT("StartTimeoutTooltip", "Timeout for waiting for media to open")) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetAdvancedVisibility) .MinDesiredWidth(FirstColWidth) ] + SHorizontalBox::Slot() .AutoWidth() [ StartTimeoutWidget.ToSharedRef() ] ] + SVerticalBox::Slot() .Padding(Padding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("FormatWaitTime", "Format Wait Time")) .ToolTipText(LOCTEXT("FormatWaitTimeTooltip", "Time to wait for format changes to take effect")) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetAdvancedVisibility) .MinDesiredWidth(FirstColWidth) ] + SHorizontalBox::Slot() .AutoWidth() [ FormatWaitTimeWidget.ToSharedRef() ] ] + SVerticalBox::Slot() .Padding(Padding) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("SampleTimeout", "Sample Timeout")) .ToolTipText(LOCTEXT("SampleTimeoutTooltip", "Timeout for waiting on first media sample to arrive")) .Visibility(this, &SMetaHumanMediaSourceWidgetImpl::GetAdvancedVisibility) .MinDesiredWidth(FirstColWidth) ] + SHorizontalBox::Slot() .AutoWidth() [ SampleTimeoutWidget.ToSharedRef() ] ] ] ] ]; ChildSlot [ Layout.ToSharedRef() ];
```

<a id="sym-505321"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 171 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0102()
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [this]
171 Возвращает DeviceAssetPath
```

<a id="sym-505322"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0202

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 181 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0202()
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [this]
181 Возвращает DeviceAssetPath
```

<a id="sym-505323"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0302

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 190 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0302()
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [this]
190 Возвращает GetDeviceSwitcherIndex()
```

<a id="sym-505324"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0402

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 234 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0402()
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [this]
234 Возвращает DeviceAssetPath
```

<a id="sym-505325"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0502

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 244 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0502()
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [this]
244 Возвращает DeviceAssetPath
```

<a id="sym-505326"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0602

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 253 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0602()
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — [this]
253 Возвращает GetDeviceSwitcherIndex()
```

<a id="sym-505327"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0702

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 286 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0702()
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [this]
287 Возвращает bVideoTrackFormatItemsFiltered ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-505328"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0802

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 290 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0802(ECheckBoxState InState)
```

Лямбда AST · строки 290–294

```
289 Захват лямбды — [this]
291 Записывает в bVideoTrackFormatItemsFiltered значение (InState == ECheckBoxState::Checked)
293 Вызывает OnVideoTrackSelected(VideoTrackCombo->CurrentItem)
```

<a id="sym-505329"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0902

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 303 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0902()
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — [this]
304 Возвращает StartTimeout
```

<a id="sym-505330"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0a02

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 307 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0a02(float InValue, ETextCommit::Type)
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [this]
308 Записывает в StartTimeout значение InValue
```

<a id="sym-505331"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0b02

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 318 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0b02()
```

Лямбда AST · строки 318–320

```
317 Захват лямбды — [this]
319 Возвращает FormatWaitTime
```

<a id="sym-505332"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0c02

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 322 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0c02(float InValue, ETextCommit::Type)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [this]
323 Записывает в FormatWaitTime значение InValue
```

<a id="sym-505333"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0d02

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 333 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0d02()
```

Лямбда AST · строки 333–335

```
332 Захват лямбды — [this]
334 Возвращает SampleTimeout
```

<a id="sym-505334"></a>

## SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0e02

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 337 · function

```
SMetaHumanMediaSourceWidgetImpl::Construct::__anon42c415cb0e02(float InValue, ETextCommit::Type)
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — [this]
338 Записывает в SampleTimeout значение InValue
```

<a id="sym-505335"></a>

## SMetaHumanMediaSourceWidgetImpl::OnAssetsAddedOrDeleted

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 603 · function

```
void SMetaHumanMediaSourceWidgetImpl::OnAssetsAddedOrDeleted(TConstArrayView<FAssetData> InAssets)
```

Передаёт управление PopulateDevices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 603–606

```
605 Вызывает PopulateDevices()
```

<a id="sym-505336"></a>

## SMetaHumanMediaSourceWidgetImpl::OnAssetRenamed

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 608 · function

```
void SMetaHumanMediaSourceWidgetImpl::OnAssetRenamed(const FAssetData & InAsset,const FString & InOldObjectPath)
```

Передаёт управление PopulateDevices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 608–611

```
610 Вызывает PopulateDevices()
```

<a id="sym-505337"></a>

## SMetaHumanMediaSourceWidgetImpl::PopulateDevices

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 613 · function

```
void SMetaHumanMediaSourceWidgetImpl::PopulateDevices()
```

AST · строки 613–652

```
615 Ветка препроцессора — #if WITH_EDITOR
616   Вызывает DeviceAssetPath.Empty()
618 Записывает в bVideoTracksCached значение false
620 Вызывает VideoDevices.Reset()
621 Вызывает VideoDeviceItems.Reset()
623 Объявляет — TArray<FMetaHumanLiveLinkVideoDevice> VideoDevicesArray;
624 Вызывает UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevicesOfType(VideoDevicesArray, CurrentVideoDeviceTypeValue)
626 Перебор — for (const FMetaHumanLiveLinkVideoDevice& VideoDevice : VideoDevicesArray)
628   Вызывает VideoDevices.Add(VideoDevice.Url, VideoDevice)
629   Вызывает VideoDeviceItems.Add(MakeShared<TPair<FString, FString>>(VideoDevice.Name, VideoDevice.Url))
632 Вызывает VideoDeviceCombo->RefreshOptions()
634 Вызывает OnVideoDeviceSelected(VideoDeviceItems.IsEmpty() ? nullptr : VideoDeviceItems[0])
637 Вызывает AudioDevices.Reset()
638 Вызывает AudioDeviceItems.Reset()
640 Объявляет — TArray<FMetaHumanLiveLinkAudioDevice> AudioDevicesArray;
641 Вызывает UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevicesOfType(AudioDevicesArray, CurrentAudioDeviceTypeValue)
643 Перебор — for (const FMetaHumanLiveLinkAudioDevice& AudioDevice : AudioDevicesArray)
645   Вызывает AudioDevices.Add(AudioDevice.Url, AudioDevice)
646   Вызывает AudioDeviceItems.Add(MakeShared<TPair<FString, FString>>(AudioDevice.Name, AudioDevice.Url))
649 Вызывает AudioDeviceCombo->RefreshOptions()
651 Вызывает OnAudioDeviceSelected(AudioDeviceItems.IsEmpty() ? nullptr : AudioDeviceItems[0])
```

<a id="sym-505338"></a>

## SMetaHumanMediaSourceWidgetImpl::OnVideoDeviceSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 654 · function

```
void SMetaHumanMediaSourceWidgetImpl::OnVideoDeviceSelected(SMetaHumanStringCombo::FComboItemType InItem)
```

AST · строки 654–704

```
656 Записывает в VideoDeviceCombo->CurrentItem значение InItem
658 Вызывает VideoTracks.Reset()
659 Вызывает VideoTrackItems.Reset()
661 Если (InItem)
663   Объявляет — TArray<FMetaHumanLiveLinkVideoTrack> VideoTracksArray;
664   Объявляет — bool bTimedOut = false;
667   Если (bVideoTracksCached && CachedVideoDeviceUrl == InItem->Value)
669     Записывает в VideoTracksArray значение CachedVideoTracks
671   Иначе
673     Вызывает UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoTracks(VideoDevices[InItem->Value], VideoTracksArray, bTimedOut)
674     Записывает в CachedVideoDeviceUrl значение InItem->Value
675     Записывает в CachedVideoTracks значение VideoTracksArray
676     Записывает в bVideoTracksCached значение true
679   Перебор — for (const FMetaHumanLiveLinkVideoTrack& VideoTrack : VideoTracksArray)
681     Вызывает VideoTracks.Add(FString::FromInt(VideoTrack.Index), VideoTrack)
682     Вызывает VideoTrackItems.Add(MakeShared<TPair<FString, FString>>(VideoTrack.Name, FString::FromInt(VideoTrack.Index)))
686 Вызывает VideoTrackCombo->RefreshOptions()
688 Если (VideoTrackItems.IsEmpty())
690   Вызывает OnVideoTrackSelected(nullptr)
692 Иначе
694   Цикл — for (int32 VideoTrack = 0; VideoTrack < VideoTrackItems.Num(); ++VideoTrack)
696     Вызывает OnVideoTrackSelected(VideoTrackItems[VideoTrack])
698     Если (!VideoTrackFormatItems.IsEmpty())
700       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-505339"></a>

## SMetaHumanMediaSourceWidgetImpl::OnVideoTrackSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 706 · function

```
void SMetaHumanMediaSourceWidgetImpl::OnVideoTrackSelected(SMetaHumanStringCombo::FComboItemType InItem)
```

AST · строки 706–729

```
708 Записывает в VideoTrackCombo->CurrentItem значение InItem
710 Вызывает VideoTrackFormats.Reset()
711 Вызывает VideoTrackFormatItems.Reset()
713 Если (InItem)
715   Объявляет — TArray<FMetaHumanLiveLinkVideoFormat> VideoFormatsArray;
716   Объявляет — bool bTimedOut = false;
717   Вызывает UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoFormats(VideoTracks[InItem->Value], VideoFormatsArray, bTimedOut, bVideoTrackFormatItemsFiltered)
719   Перебор — for (const FMetaHumanLiveLinkVideoFormat& VideoFormat : VideoFormatsArray)
721     Вызывает VideoTrackFormats.Add(FString::FromInt(VideoFormat.Index), VideoFormat)
722     Вызывает VideoTrackFormatItems.Add(MakeShared<TPair<FString, FString>>(VideoFormat.Name, FString::FromInt(VideoFormat.Index)))
726 Вызывает VideoTrackFormatCombo->RefreshOptions()
728 Вызывает OnVideoTrackFormatSelected(VideoTrackFormatItems.IsEmpty() ? nullptr : VideoTrackFormatItems[0])
```

<a id="sym-505340"></a>

## SMetaHumanMediaSourceWidgetImpl::OnVideoTrackFormatSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 731 · function

```
void SMetaHumanMediaSourceWidgetImpl::OnVideoTrackFormatSelected(SMetaHumanStringCombo::FComboItemType InItem)
```

Выполняет присваивание VideoTrackFormatCombo->CurrentItem из InItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 731–734

```
733 Записывает в VideoTrackFormatCombo->CurrentItem значение InItem
```

<a id="sym-505341"></a>

## SMetaHumanMediaSourceWidgetImpl::OnAudioDeviceSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 736 · function

```
void SMetaHumanMediaSourceWidgetImpl::OnAudioDeviceSelected(SMetaHumanStringCombo::FComboItemType InItem)
```

AST · строки 736–759

```
738 Записывает в AudioDeviceCombo->CurrentItem значение InItem
740 Вызывает AudioTracks.Reset()
741 Вызывает AudioTrackItems.Reset()
743 Если (InItem)
745   Объявляет — TArray<FMetaHumanLiveLinkAudioTrack> AudioTracksArray;
746   Объявляет — bool bTimedOut = false;
747   Вызывает UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioTracks(AudioDevices[InItem->Value], AudioTracksArray, bTimedOut)
749   Перебор — for (const FMetaHumanLiveLinkAudioTrack& AudioTrack : AudioTracksArray)
751     Вызывает AudioTracks.Add(FString::FromInt(AudioTrack.Index), AudioTrack)
752     Вызывает AudioTrackItems.Add(MakeShared<TPair<FString, FString>>(AudioTrack.Name, FString::FromInt(AudioTrack.Index)))
756 Вызывает AudioTrackCombo->RefreshOptions()
758 Вызывает OnAudioTrackSelected(AudioTrackItems.IsEmpty() ? nullptr : AudioTrackItems[0])
```

<a id="sym-505342"></a>

## SMetaHumanMediaSourceWidgetImpl::OnAudioTrackSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 761 · function

```
void SMetaHumanMediaSourceWidgetImpl::OnAudioTrackSelected(SMetaHumanStringCombo::FComboItemType InItem)
```

AST · строки 761–784

```
763 Записывает в AudioTrackCombo->CurrentItem значение InItem
765 Вызывает AudioTrackFormats.Reset()
766 Вызывает AudioTrackFormatItems.Reset()
768 Если (InItem)
770   Объявляет — TArray<FMetaHumanLiveLinkAudioFormat> AudioFormatsArray;
771   Объявляет — bool bTimedOut = false;
772   Вызывает UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioFormats(AudioTracks[InItem->Value], AudioFormatsArray, bTimedOut)
774   Перебор — for (const FMetaHumanLiveLinkAudioFormat& AudioFormat : AudioFormatsArray)
776     Вызывает AudioTrackFormats.Add(FString::FromInt(AudioFormat.Index), AudioFormat)
777     Вызывает AudioTrackFormatItems.Add(MakeShared<TPair<FString, FString>>(AudioFormat.Name, FString::FromInt(AudioFormat.Index)))
781 Вызывает AudioTrackFormatCombo->RefreshOptions()
783 Вызывает OnAudioTrackFormatSelected(AudioTrackFormatItems.IsEmpty() ? nullptr : AudioTrackFormatItems[0])
```

<a id="sym-505343"></a>

## SMetaHumanMediaSourceWidgetImpl::OnAudioTrackFormatSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 786 · function

```
void SMetaHumanMediaSourceWidgetImpl::OnAudioTrackFormatSelected(SMetaHumanStringCombo::FComboItemType InItem)
```

Выполняет присваивание AudioTrackFormatCombo->CurrentItem из InItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 786–789

```
788 Записывает в AudioTrackFormatCombo->CurrentItem значение InItem
```

<a id="sym-505344"></a>

## SMetaHumanMediaSourceWidgetImpl::OnMediaAssetSelected

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 792 · function

```
void SMetaHumanMediaSourceWidgetImpl::OnMediaAssetSelected(const FAssetData & InAssetData,TRetainedRef<const FString> InPrefixUrl,FOnDeviceSelectedDelegate InOnDeviceSelected)
```

AST · строки 792–812

```
796 Если (InAssetData.IsValid())
798   Объявляет — UObject* Asset = InAssetData.GetAsset();
799   Если (Asset)
801     Объявляет — FString Name = Asset->GetName();
802     Объявляет — FString Url = InPrefixUrl.Get() + Asset->GetPathName();
803     Записывает в DeviceAssetPath значение Asset->GetPathName()
805     Объявляет — TSharedPtr<TPair<FString, FString>> Item = MakeShared<TPair<FString, FString>>(MoveTemp(Name), MoveTemp(Url));
806     Вызывает InOnDeviceSelected.Execute(Item)
807     Завершает вызов без значения
810 Вызывает DeviceAssetPath.Empty()
811 Вызывает InOnDeviceSelected.Execute(nullptr)
```

<a id="sym-505345"></a>

## SMetaHumanMediaSourceWidgetImpl::GetDeviceSwitcherIndex

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 814 · function

```
int32 SMetaHumanMediaSourceWidgetImpl::GetDeviceSwitcherIndex() const
```

AST · строки 814–819

```
816 Если (IsMediaSource())
816   Возвращает 1
817 Если (IsBundle())
817   Возвращает 2
818 Возвращает 0
```

<a id="sym-505346"></a>

## SMetaHumanMediaSourceWidgetImpl::GetVideoCurrentDeviceTypeValue

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 823 · function

```
int32 SMetaHumanMediaSourceWidgetImpl::GetVideoCurrentDeviceTypeValue() const
```

AST · строки 823–826

```
825 Возвращает static_cast<int32>(CurrentVideoDeviceTypeValue)
```

<a id="sym-505347"></a>

## SMetaHumanMediaSourceWidgetImpl::OnVideoDeviceTypeValueChanged

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 828 · function

```
void SMetaHumanMediaSourceWidgetImpl::OnVideoDeviceTypeValueChanged(int32 InNewValue,ESelectInfo::Type)
```

AST · строки 828–834

```
830 Записывает в CurrentVideoDeviceTypeValue значение static_cast<EMetaHumanLocalLiveLinkSourceDeviceType>(InNewValue)
831 Записывает в bVideoTracksCached значение false
833 Вызывает PopulateDevices()
```

<a id="sym-505348"></a>

## SMetaHumanMediaSourceWidgetImpl::GetAudioCurrentDeviceTypeValue

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 836 · function

```
int32 SMetaHumanMediaSourceWidgetImpl::GetAudioCurrentDeviceTypeValue() const
```

AST · строки 836–839

```
838 Возвращает static_cast<int32>(CurrentAudioDeviceTypeValue)
```

<a id="sym-505349"></a>

## SMetaHumanMediaSourceWidgetImpl::OnAudioDeviceTypeValueChanged

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 841 · function

```
void SMetaHumanMediaSourceWidgetImpl::OnAudioDeviceTypeValueChanged(int32 InNewValue,ESelectInfo::Type)
```

AST · строки 841–846

```
843 Записывает в CurrentAudioDeviceTypeValue значение static_cast<EMetaHumanLocalLiveLinkSourceDeviceType>(InNewValue)
845 Вызывает PopulateDevices()
```

<a id="sym-505350"></a>

## SMetaHumanMediaSourceWidgetImpl::CanCreate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 848 · function

```
bool SMetaHumanMediaSourceWidgetImpl::CanCreate() const
```

AST · строки 848–858

```
850 Если (MediaType == SMetaHumanMediaSourceWidget::EMediaType::Video || MediaType == SMetaHumanMediaSourceWidget::EMediaType::VideoAndAudio)
852   Возвращает VideoDeviceCombo->CurrentItem.IsValid() && (IsBundle() || IsMediaSource() || IsMediaProfile() || (VideoTrackCombo->CurrentItem.IsValid() && VideoTrackFormatCombo->CurrentItem.IsValid()))
854 Иначе
856   Возвращает AudioDeviceCombo->CurrentItem.IsValid() && (IsBundle() || IsMediaSource() || IsMediaProfile() || (AudioTrackCombo->CurrentItem.IsValid() && AudioTrackFormatCombo->CurrentItem.IsValid()))
```

<a id="sym-505351"></a>

## SMetaHumanMediaSourceWidgetImpl::IsBundle

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 860 · function

```
bool SMetaHumanMediaSourceWidgetImpl::IsBundle() const
```

AST · строки 860–868

```
862 Если (MediaType == SMetaHumanMediaSourceWidget::EMediaType::Video || MediaType == SMetaHumanMediaSourceWidget::EMediaType::VideoAndAudio)
864   Возвращает CurrentVideoDeviceTypeValue == EMetaHumanLocalLiveLinkSourceDeviceType::MediaBundle
867 Возвращает CurrentAudioDeviceTypeValue == EMetaHumanLocalLiveLinkSourceDeviceType::MediaBundle
```

<a id="sym-505352"></a>

## SMetaHumanMediaSourceWidgetImpl::IsMediaSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 870 · function

```
bool SMetaHumanMediaSourceWidgetImpl::IsMediaSource() const
```

AST · строки 870–878

```
872 Если (MediaType == SMetaHumanMediaSourceWidget::EMediaType::Video || MediaType == SMetaHumanMediaSourceWidget::EMediaType::VideoAndAudio)
874   Возвращает CurrentVideoDeviceTypeValue == EMetaHumanLocalLiveLinkSourceDeviceType::MediaSource
877 Возвращает CurrentAudioDeviceTypeValue == EMetaHumanLocalLiveLinkSourceDeviceType::MediaSource
```

<a id="sym-505353"></a>

## SMetaHumanMediaSourceWidgetImpl::IsMediaProfile

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 880 · function

```
bool SMetaHumanMediaSourceWidgetImpl::IsMediaProfile() const
```

AST · строки 880–888

```
882 Если (MediaType == SMetaHumanMediaSourceWidget::EMediaType::Video || MediaType == SMetaHumanMediaSourceWidget::EMediaType::VideoAndAudio)
884   Возвращает CurrentVideoDeviceTypeValue == EMetaHumanLocalLiveLinkSourceDeviceType::MediaProfile
887 Возвращает CurrentAudioDeviceTypeValue == EMetaHumanLocalLiveLinkSourceDeviceType::MediaProfile
```

<a id="sym-505354"></a>

## SMetaHumanMediaSourceWidgetImpl::GetTrackVisibility

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 890 · function

```
EVisibility SMetaHumanMediaSourceWidgetImpl::GetTrackVisibility() const
```

AST · строки 890–893

```
892 Возвращает EVisibility::Visible
```

<a id="sym-505355"></a>

## SMetaHumanMediaSourceWidgetImpl::GetAdvancedVisibility

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 895 · function

```
EVisibility SMetaHumanMediaSourceWidgetImpl::GetAdvancedVisibility() const
```

AST · строки 895–898

```
897 Возвращает EVisibility::Visible
```

<a id="sym-505356"></a>

## SMetaHumanMediaSourceWidgetImpl::IsTrackEnabled

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 900 · function

```
bool SMetaHumanMediaSourceWidgetImpl::IsTrackEnabled() const
```

AST · строки 900–903

```
902 Возвращает !IsBundle() && !IsMediaSource() && !IsMediaProfile()
```

<a id="sym-505357"></a>

## SMetaHumanMediaSourceWidgetImpl::GetTrackTooltip

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 905 · function

```
FText SMetaHumanMediaSourceWidgetImpl::GetTrackTooltip() const
```

AST · строки 905–921

```
907 Если (IsBundle())
909   Возвращает LOCTEXT("DisabledBundle", "Disabled for Media Bundles")
911 Иначе
911   Если (IsMediaSource())
913     Возвращает LOCTEXT("DisabledMediaSource", "Disabled for Media Sources")
915   Иначе
915     Если (IsMediaProfile())
917       Возвращает LOCTEXT("DisabledMediaProfile", "Disabled for Media Profiles")
920 Возвращает FText()
```

<a id="sym-505358"></a>

## SMetaHumanMediaSourceWidgetImpl::GetCreateParams

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 923 · function

```
FMetaHumanMediaSourceCreateParams SMetaHumanMediaSourceWidgetImpl::GetCreateParams() const
```

AST · строки 923–944

```
925 Объявляет — FMetaHumanMediaSourceCreateParams CreateParams;
927 Записывает в CreateParams.VideoName значение VideoDeviceCombo->CurrentItem.IsValid() ? VideoDeviceCombo->CurrentItem->Key : TEXT("")
928 Записывает в CreateParams.VideoURL значение VideoDeviceCombo->CurrentItem.IsValid() ? VideoDeviceCombo->CurrentItem->Value : TEXT("")
929 Записывает в CreateParams.VideoTrack значение VideoTrackCombo->CurrentItem.IsValid() ? FCString::Atoi(*VideoTrackCombo->CurrentItem->Value) : -1
930 Записывает в CreateParams.VideoTrackFormat значение VideoTrackFormatCombo->CurrentItem.IsValid() ? FCString::Atoi(*VideoTrackFormatCombo->CurrentItem->Value) : -1
931 Записывает в CreateParams.VideoTrackFormatName значение VideoTrackFormatCombo->CurrentItem.IsValid() ? VideoTrackFormatCombo->CurrentItem->Key : TEXT("")
933 Записывает в CreateParams.AudioName значение AudioDeviceCombo->CurrentItem.IsValid() ? AudioDeviceCombo->CurrentItem->Key : TEXT("")
934 Записывает в CreateParams.AudioURL значение AudioDeviceCombo->CurrentItem.IsValid() ? AudioDeviceCombo->CurrentItem->Value : TEXT("")
935 Записывает в CreateParams.AudioTrack значение AudioTrackCombo->CurrentItem.IsValid() ? FCString::Atoi(*AudioTrackCombo->CurrentItem->Value) : -1
936 Записывает в CreateParams.AudioTrackFormat значение AudioTrackFormatCombo->CurrentItem.IsValid() ? FCString::Atoi(*AudioTrackFormatCombo->CurrentItem->Value) : -1
937 Записывает в CreateParams.AudioTrackFormatName значение AudioTrackFormatCombo->CurrentItem.IsValid() ? AudioTrackFormatCombo->CurrentItem->Key : TEXT("")
939 Записывает в CreateParams.StartTimeout значение StartTimeout
940 Записывает в CreateParams.FormatWaitTime значение FormatWaitTime
941 Записывает в CreateParams.SampleTimeout значение SampleTimeout
943 Возвращает CreateParams
```

<a id="sym-505359"></a>

## SMetaHumanMediaSourceWidget::Construct

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 948 · function

```
void SMetaHumanMediaSourceWidget::Construct(const FArguments & InArgs,EMediaType InMediaType)
```

AST · строки 948–956

```
950 Записывает в Impl значение SNew(SMetaHumanMediaSourceWidgetImpl, InMediaType)
952 Операция — ChildSlot [ Impl.ToSharedRef() ]
```

<a id="sym-505360"></a>

## SMetaHumanMediaSourceWidget::CanCreate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 958 · function

```
bool SMetaHumanMediaSourceWidget::CanCreate() const
```

Возвращает результат Impl->CanCreate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 958–961

```
960 Возвращает Impl->CanCreate()
```

<a id="sym-505361"></a>

## SMetaHumanMediaSourceWidget::GetCreateParams

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 963 · function

```
FMetaHumanMediaSourceCreateParams SMetaHumanMediaSourceWidget::GetCreateParams() const
```

Возвращает результат Impl->GetCreateParams без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–966

```
965 Возвращает Impl->GetCreateParams()
```

<a id="sym-505362"></a>

## SMetaHumanMediaSourceWidget::GetWidget

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 968 · function

```
TSharedPtr<SWidget> SMetaHumanMediaSourceWidget::GetWidget(EWidgetType InWidgetType) const
```

AST · строки 968–1036

```
970 Объявляет — TSharedPtr<SWidget> Widget;
972 Выбор ветви — switch (InWidgetType)
974   Ветка EWidgetType::VideoDevice
975   Ветка препроцессора — #if WITH_EDITOR
976     Записывает в Widget значение Impl->VideoDeviceSwitcher
977     Ветка препроцессора — #else
978       Записывает в Widget значение Impl->VideoDeviceCombo
980   Выходит из ближайшего цикла или switch — break;
982   Ветка EWidgetType::VideoTrack
983     Записывает в Widget значение Impl->VideoTrackCombo
984     Выходит из ближайшего цикла или switch — break;
986   Ветка EWidgetType::VideoTrackFormat
987     Записывает в Widget значение Impl->VideoTrackFormatCombo
988     Выходит из ближайшего цикла или switch — break;
990   Ветка EWidgetType::AudioDevice
991   Ветка препроцессора — #if WITH_EDITOR
992     Записывает в Widget значение Impl->AudioDeviceSwitcher
993     Ветка препроцессора — #else
994       Записывает в Widget значение Impl->AudioDeviceCombo
996   Выходит из ближайшего цикла или switch — break;
998   Ветка EWidgetType::AudioTrack
999     Записывает в Widget значение Impl->AudioTrackCombo
1000     Выходит из ближайшего цикла или switch — break;
1002   Ветка EWidgetType::AudioTrackFormat
1003     Записывает в Widget значение Impl->AudioTrackFormatCombo
1004     Выходит из ближайшего цикла или switch — break;
1006   Ветка EWidgetType::Filtered
1007     Записывает в Widget значение Impl->FilteredWidget
1008     Выходит из ближайшего цикла или switch — break;
1010   Ветка EWidgetType::StartTimeout
1011     Записывает в Widget значение Impl->StartTimeoutWidget
1012     Выходит из ближайшего цикла или switch — break;
1014   Ветка EWidgetType::FormatWaitTime
1015     Записывает в Widget значение Impl->FormatWaitTimeWidget
1016     Выходит из ближайшего цикла или switch — break;
1018   Ветка EWidgetType::SampleTimeout
1019     Записывает в Widget значение Impl->SampleTimeoutWidget
1020     Выходит из ближайшего цикла или switch — break;
1021   Ветка препроцессора — #if WITH_EDITOR
1022     Ветка EWidgetType::VideoDeviceType
1023       Записывает в Widget значение Impl->VideoDeviceType
1024       Выходит из ближайшего цикла или switch — break;
1026     Ветка EWidgetType::AudioDeviceType
1027       Записывает в Widget значение Impl->AudioDeviceType
1028       Выходит из ближайшего цикла или switch — break;
1030   Ветка default
1031     Вызывает check(false)
1032     Выходит из ближайшего цикла или switch — break;
1035 Возвращает Widget
```

<a id="sym-505363"></a>

## SMetaHumanMediaSourceWidget::Repopulate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanMediaSourceWidget.cpp, строка 1038 · function

```
void SMetaHumanMediaSourceWidget::Repopulate()
```

Передаёт управление Impl->PopulateDevices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1038–1041

```
1040 Вызывает Impl->PopulateDevices()
```

<a id="sym-505364"></a>

## UE::MetaHuman::Pipeline::FAudioSourceNode::FAudioSourceNode

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineAudioSourceNode.cpp, строка 10 · function

```
UE::MetaHuman::Pipeline::FAudioSourceNode::FAudioSourceNode(const FString & InName)
```

AST · строки 10–17

```
10 Инициализирует — : FNode("AudioSource", InName)
12 Вызывает Pins.Add(FPin("Audio Out", EPinDirection::Output, EPinType::Audio))
13 Вызывает Pins.Add(FPin("Audio Sample Time Out", EPinDirection::Output, EPinType::QualifiedFrameTime))
14 Вызывает Pins.Add(FPin("Dropped Frame Count Out", EPinDirection::Output, EPinType::Int))
15 Вызывает Pins.Add(FPin("Audio Sample Time Source Out", EPinDirection::Output, EPinType::Int))
16 Вызывает Pins.Add(FPin("Capture FPS", EPinDirection::Output, EPinType::Float))
```

<a id="sym-505365"></a>

## UE::MetaHuman::Pipeline::FAudioSourceNode::Process

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineAudioSourceNode.cpp, строка 19 · function

```
bool UE::MetaHuman::Pipeline::FAudioSourceNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 19–86

```
21 Объявляет — FAudioDataType Audio;
22 Объявляет — FQualifiedFrameTime AudioSampleTime;
23 Объявляет — FMetaHumanLocalLiveLinkSubject::ETimeSource AudioSampleTimeSource = FMetaHumanLocalLiveLinkSubject::ETimeSource::NotSet;
24 Объявляет — int32 NumDroppedFrames = 0;
25 Объявляет — float FPSCopy = -1;
27 Объявляет — int32 NumSamples = 0;
29 Цикл с условием — while (NumSamples == 0)
31   Если (*bAbort)
33     Возвращает false
37   Объявляет — FScopeLock Lock(&Mutex);
39   Записывает в NumSamples значение AudioSamples.Num()
40   Записывает в FPSCopy значение FPS
42   Если (!ErrorMessage.IsEmpty())
44     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::GeneralError)
45     Вызывает InPipelineData->SetErrorNodeMessage(ErrorMessage)
47     Возвращает false
51   Если (NumSamples == 0)
53     Вызывает FPlatformProcess::Sleep(0.001f)
57 Если (NumSamples == 0)
59   Возвращает false
61 Иначе
63   Объявляет — FScopeLock Lock(&Mutex);
65   Цикл — for (int32 Index = 0; Index < NumSamples; ++Index)
67     Обновляет NumDroppedFrames операцией += с AudioSamples[Index].NumDropped
69   Обновляет NumDroppedFrames операцией += с NumSamples - 1
71   Записывает в Audio значение MoveTemp(AudioSamples[NumSamples - 1].Audio)
72   Записывает в Audio.bContiguous значение NumDroppedFrames == 0
73   Записывает в AudioSampleTime значение AudioSamples[NumSamples - 1].Time
74   Записывает в AudioSampleTimeSource значение AudioSamples[NumSamples - 1].TimeSource
76   Вызывает AudioSamples.Reset()
79 Вызывает InPipelineData->SetData<FAudioDataType>(Pins[0], MoveTemp(Audio))
80 Вызывает InPipelineData->SetData<FQualifiedFrameTime>(Pins[1], AudioSampleTime)
81 Вызывает InPipelineData->SetData<int32>(Pins[2], NumDroppedFrames)
82 Вызывает InPipelineData->SetData<int32>(Pins[3], static_cast<uint8>(AudioSampleTimeSource))
83 Вызывает InPipelineData->SetData<float>(Pins[4], FPSCopy)
85 Возвращает true
```

<a id="sym-505366"></a>

## UE::MetaHuman::Pipeline::FAudioSourceNode::End

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineAudioSourceNode.cpp, строка 88 · function

```
bool UE::MetaHuman::Pipeline::FAudioSourceNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 88–96

```
90 Объявляет — FScopeLock Lock(&Mutex);
92 Вызывает AudioSamples.Reset()
93 Записывает в ErrorMessage значение ""
95 Возвращает true
```

<a id="sym-505367"></a>

## UE::MetaHuman::Pipeline::FAudioSourceNode::AddAudioSample

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineAudioSourceNode.cpp, строка 98 · function

```
void UE::MetaHuman::Pipeline::FAudioSourceNode::AddAudioSample(FAudioSample && InAudioSample)
```

AST · строки 98–118

```
100 Объявляет — double Now = FPlatformTime::Seconds();
102 Если (FPSCount == 0)
104   Записывает в FPSStart значение Now
107 Обновляет FPSCount операцией += с InAudioSample.NumDropped + 1
109 Объявляет — FScopeLock Lock(&Mutex);
111 Если (Now - FPSStart > 2)
113   Записывает в FPS значение (FPSCount - 1) / (Now - FPSStart)
114   Записывает в FPSCount значение 0
117 Вызывает AudioSamples.Add(MoveTemp(InAudioSample))
```

<a id="sym-505368"></a>

## UE::MetaHuman::Pipeline::FAudioSourceNode::SetError

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineAudioSourceNode.cpp, строка 120 · function

```
void UE::MetaHuman::Pipeline::FAudioSourceNode::SetError(const FString & InErrorMessage)
```

AST · строки 120–125

```
122 Объявляет — FScopeLock Lock(&Mutex);
124 Записывает в ErrorMessage значение InErrorMessage
```

<a id="sym-505369"></a>

## UE::MetaHuman::Pipeline::FAudioSourceNode::FAudioSourceNode

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineAudioSourceNode.h, строка 18 · prototype

```
UE::MetaHuman::Pipeline::FAudioSourceNode::FAudioSourceNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0506.md#sym-505364)

<a id="sym-505370"></a>

## UE::MetaHuman::Pipeline::FAudioSourceNode::Process

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineAudioSourceNode.h, строка 20 · prototype

```
bool UE::MetaHuman::Pipeline::FAudioSourceNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505365)

<a id="sym-505371"></a>

## UE::MetaHuman::Pipeline::FAudioSourceNode::End

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineAudioSourceNode.h, строка 21 · prototype

```
bool UE::MetaHuman::Pipeline::FAudioSourceNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505366)

<a id="sym-505372"></a>

## UE::MetaHuman::Pipeline::FAudioSourceNode::AddAudioSample

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineAudioSourceNode.h, строка 37 · prototype

```
void UE::MetaHuman::Pipeline::FAudioSourceNode::AddAudioSample(FAudioSample && InAudioSample)
```

[Разбор связанной реализации](symbols-0506.md#sym-505367)

<a id="sym-505373"></a>

## UE::MetaHuman::Pipeline::FAudioSourceNode::SetError

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineAudioSourceNode.h, строка 38 · prototype

```
void UE::MetaHuman::Pipeline::FAudioSourceNode::SetError(const FString & InErrorMessage)
```

[Разбор связанной реализации](symbols-0506.md#sym-505368)

<a id="sym-505374"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerNode::FMediaPlayerNode

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.cpp, строка 14 · function

```
UE::MetaHuman::Pipeline::FMediaPlayerNode::FMediaPlayerNode(const FString & InTypeName,const FString & InName)
```

AST · строки 14–23

```
14 Инициализирует — : FNode(InTypeName, InName)
16 Вызывает Pins.Add(FPin("UE Image Out", EPinDirection::Output, EPinType::UE_Image))
17 Вызывает Pins.Add(FPin("Audio Out", EPinDirection::Output, EPinType::Audio))
18 Вызывает Pins.Add(FPin("UE Image Sample Time Out", EPinDirection::Output, EPinType::QualifiedFrameTime, 0))
19 Вызывает Pins.Add(FPin("Audio Sample Time Out", EPinDirection::Output, EPinType::QualifiedFrameTime, 1))
20 Вызывает Pins.Add(FPin("Dropped Frame Count Out", EPinDirection::Output, EPinType::Int))
21 Вызывает Pins.Add(FPin("UE Image Sample Time Source Out", EPinDirection::Output, EPinType::Int, 0))
22 Вызывает Pins.Add(FPin("Audio Sample Time Source Out", EPinDirection::Output, EPinType::Int, 1))
```

<a id="sym-505375"></a>

## UE::MetaHuman::Pipeline::RGBfromYUV

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.cpp, строка 25 · function

```
void UE::MetaHuman::Pipeline::RGBfromYUV(double & R,double & G,double & B,double Y,double U,double V)
```

AST · строки 25–40

```
27 Обновляет Y операцией -= с 16
28 Обновляет U операцией -= с 128
29 Обновляет V операцией -= с 128
30 Записывает в R значение 1.164 * Y + 1.596 * V
31 Записывает в G значение 1.164 * Y - 0.392 * U - 0.813 * V
32 Записывает в B значение 1.164 * Y + 2.017 * U
34 Если (R < 0)
34   Записывает в R значение 0
35 Если (G < 0)
35   Записывает в G значение 0
36 Если (B < 0)
36   Записывает в B значение 0
37 Если (R > 255)
37   Записывает в R значение 255
38 Если (G > 255)
38   Записывает в G значение 255
39 Если (B > 255)
39   Записывает в B значение 255
```

<a id="sym-505376"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.cpp, строка 42 · function

```
void UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample(const FIntPoint & InRes,const int32 InStride,const EMediaTextureSampleFormat InFormat,const uint8 * InVideoSampleData,FUEImageDataType & OutImage) const
```

AST · строки 42–260

```
44 Записывает в OutImage.Width значение InRes.X
45 Записывает в OutImage.Height значение InRes.Y
46 Вызывает OutImage.Data.SetNumUninitialized(OutImage.Width * OutImage.Height * 4)
48 Если (InFormat == EMediaTextureSampleFormat::CharNV12)
50   Вызывает ParallelFor(InRes.Y, [&](int32 Y) { const uint8* SampleLumData = InVideoSampleData; SampleLumData += Y * InStride; const uint8* SampleUVData = InVideoSampleData; SampleUVData += (InRes.Y * InStride) + (Y / 2 * InStride / 2 * 2); uint8* RGBData = OutImage.Data.GetData(); RGBData += Y * InRes.X * 4; for (int32 X = 0; X < InRes.X; ++X) { double R, G, B; RGBfromYUV(R, G, B, SampleLumData[0], SampleUVData[0], SampleUVData[1]); RGBData[0] = B; RGBData[1] = G; RGBData[2] = R; RGBData[3] = 255; RGBData += 4; ++SampleLumData; if (X % 2 == 1) SampleUVData += 2; } })
78 Иначе
78   Если (InFormat == EMediaTextureSampleFormat::CharYUY2)
80     Вызывает ParallelFor(InRes.Y, [&](int32 Y) { const uint8* SampleData = InVideoSampleData; SampleData += Y * InStride; uint8* RGBData = OutImage.Data.GetData(); RGBData += Y * InRes.X * 4; for (int32 X = 0; X < InRes.X; X += 2) { double R, G, B; RGBfromYUV(R, G, B, SampleData[0], SampleData[1], SampleData[3]); RGBData[0] = B; RGBData[1] = G; RGBData[2] = R; RGBData[3] = 255; RGBData += 4; RGBfromYUV(R, G, B, SampleData[2], SampleData[1], SampleData[3]); RGBData[0] = B; RGBData[1] = G; RGBData[2] = R; RGBData[3] = 255; RGBData += 4; SampleData += 4; } })
112   Иначе
112     Если (InFormat == EMediaTextureSampleFormat::CharUYVY)
114       Вызывает ParallelFor(InRes.Y, [&](int32 Y) { const uint8* SampleData = InVideoSampleData; SampleData += Y * InStride; uint8* RGBData = OutImage.Data.GetData(); RGBData += Y * InRes.X * 4; for (int32 X = 0; X < InRes.X; X += 2) { double R, G, B; RGBfromYUV(R, G, B, SampleData[1], SampleData[0], SampleData[2]); RGBData[0] = B; RGBData[1] = G; RGBData[2] = R; RGBData[3] = 255; RGBData += 4; RGBfromYUV(R, G, B, SampleData[3], SampleData[0], SampleData[2]); RGBData[0] = B; RGBData[1] = G; RGBData[2] = R; RGBData[3] = 255; RGBData += 4; SampleData += 4; } })
146     Иначе
146       Если (InFormat == EMediaTextureSampleFormat::CharBGRA)
148         Если (InStride == InRes.X * 4)
150           Вызывает FMemory::Memcpy(OutImage.Data.GetData(), InVideoSampleData, OutImage.Data.Num())
152         Иначе
154           Вызывает ParallelFor(InRes.Y, [&](int32 Y) { const uint8* SampleData = InVideoSampleData; SampleData += Y * InStride; uint8* RGBData = OutImage.Data.GetData(); RGBData += Y * InRes.X * 4; FMemory::Memcpy(RGBData, SampleData, InRes.X * 4); })
166       Иначе
166         Если (InFormat == EMediaTextureSampleFormat::YUVv210)
168           Вызывает ParallelFor(InRes.Y, [&](int32 Y) { const uint8* SampleData = InVideoSampleData; SampleData += Y * InStride; uint8* RGBData = OutImage.Data.GetData(); RGBData += Y * InRes.X * 4; for (int32 X = 0; X < InRes.X; X += 6) { // Sample is 128 bits. Thats 12 values where each is 10 bits. Those 12 // values (UYVY x 3) make 6 pixels. // 10 bit values are downsized to 8 bit. // See https://wiki.multimedia.cx/index.php/V210 double R, G, B; uint32* SampleData32 = (uint32*) SampleData; uint8 U8 = (SampleData32[0] >> 2); uint8 Y8 = (SampleData32[0] >> 12); uint8 V8 = (SampleData32[0] >> 22); RGBfromYUV(R, G, B, Y8, U8, V8); RGBData[0] = B; RGBData[1] = G; RGBData[2] = R; RGBData[3] = 255; RGBData += 4; Y8 = (SampleData32[1] >> 2); RGBfromYUV(R, G, B, Y8, U8, V8); RGBData[0] = B; RGBData[1] = G; RGBData[2] = R; RGBData[3] = 255; RGBData += 4; U8 = (SampleData32[1] >> 12); Y8 = (SampleData32[1] >> 22); V8 = (SampleData32[2] >> 2); RGBfromYUV(R, G, B, Y8, U8, V8); RGBData[0] = B; RGBData[1] = G; RGBData[2] = R; RGBData[3] = 255; RGBData += 4; Y8 = (SampleData32[2] >> 12); RGBfromYUV(R, G, B, Y8, U8, V8); RGBData[0] = B; RGBData[1] = G; RGBData[2] = R; RGBData[3] = 255; RGBData += 4; U8 = (SampleData32[2] >> 22); Y8 = (SampleData32[3] >> 2); V8 = (SampleData32[3] >> 12); RGBfromYUV(R, G, B, Y8, U8, V8); RGBData[0] = B; RGBData[1] = G; RGBData[2] = R; RGBData[3] = 255; RGBData += 4; Y8 = (SampleData32[3] >> 22); RGBfromYUV(R, G, B, Y8, U8, V8); RGBData[0] = B; RGBData[1] = G; RGBData[2] = R; RGBData[3] = 255; RGBData += 4; SampleData += 16; // 128 bits } })
256         Иначе
258           Вызывает check(false)
```

<a id="sym-505377"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample::__anon37b3d47f0102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.cpp, строка 51 · function

```
UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample::__anon37b3d47f0102(int32 Y)
```

Лямбда AST · строки 51–76

```
50 Захват лямбды — [&]
52 Объявляет — const uint8* SampleLumData = InVideoSampleData;
53 Обновляет SampleLumData операцией += с Y * InStride
55 Объявляет — const uint8* SampleUVData = InVideoSampleData;
56 Обновляет SampleUVData операцией += с (InRes.Y * InStride) + (Y / 2 * InStride / 2 * 2)
58 Объявляет — uint8* RGBData = OutImage.Data.GetData();
59 Обновляет RGBData операцией += с Y * InRes.X * 4
61 Цикл — for (int32 X = 0; X < InRes.X; ++X)
63   Объявляет — double R, G, B;
65   Вызывает RGBfromYUV(R, G, B, SampleLumData[0], SampleUVData[0], SampleUVData[1])
67   Записывает в RGBData[0] значение B
68   Записывает в RGBData[1] значение G
69   Записывает в RGBData[2] значение R
70   Записывает в RGBData[3] значение 255
71   Обновляет RGBData операцией += с 4
73   Операция — ++SampleLumData
74   Если (X % 2 == 1)
74     Обновляет SampleUVData операцией += с 2
```

<a id="sym-505378"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample::__anon37b3d47f0202

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.cpp, строка 81 · function

```
UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample::__anon37b3d47f0202(int32 Y)
```

Лямбда AST · строки 81–110

```
80 Захват лямбды — [&]
82 Объявляет — const uint8* SampleData = InVideoSampleData;
83 Обновляет SampleData операцией += с Y * InStride
85 Объявляет — uint8* RGBData = OutImage.Data.GetData();
86 Обновляет RGBData операцией += с Y * InRes.X * 4
88 Цикл — for (int32 X = 0; X < InRes.X; X += 2)
90   Объявляет — double R, G, B;
92   Вызывает RGBfromYUV(R, G, B, SampleData[0], SampleData[1], SampleData[3])
94   Записывает в RGBData[0] значение B
95   Записывает в RGBData[1] значение G
96   Записывает в RGBData[2] значение R
97   Записывает в RGBData[3] значение 255
98   Обновляет RGBData операцией += с 4
100   Вызывает RGBfromYUV(R, G, B, SampleData[2], SampleData[1], SampleData[3])
102   Записывает в RGBData[0] значение B
103   Записывает в RGBData[1] значение G
104   Записывает в RGBData[2] значение R
105   Записывает в RGBData[3] значение 255
106   Обновляет RGBData операцией += с 4
108   Обновляет SampleData операцией += с 4
```

<a id="sym-505379"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample::__anon37b3d47f0302

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.cpp, строка 115 · function

```
UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample::__anon37b3d47f0302(int32 Y)
```

Лямбда AST · строки 115–144

```
114 Захват лямбды — [&]
116 Объявляет — const uint8* SampleData = InVideoSampleData;
117 Обновляет SampleData операцией += с Y * InStride
119 Объявляет — uint8* RGBData = OutImage.Data.GetData();
120 Обновляет RGBData операцией += с Y * InRes.X * 4
122 Цикл — for (int32 X = 0; X < InRes.X; X += 2)
124   Объявляет — double R, G, B;
126   Вызывает RGBfromYUV(R, G, B, SampleData[1], SampleData[0], SampleData[2])
128   Записывает в RGBData[0] значение B
129   Записывает в RGBData[1] значение G
130   Записывает в RGBData[2] значение R
131   Записывает в RGBData[3] значение 255
132   Обновляет RGBData операцией += с 4
134   Вызывает RGBfromYUV(R, G, B, SampleData[3], SampleData[0], SampleData[2])
136   Записывает в RGBData[0] значение B
137   Записывает в RGBData[1] значение G
138   Записывает в RGBData[2] значение R
139   Записывает в RGBData[3] значение 255
140   Обновляет RGBData операцией += с 4
142   Обновляет SampleData операцией += с 4
```

<a id="sym-505380"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample::__anon37b3d47f0402

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.cpp, строка 155 · function

```
UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample::__anon37b3d47f0402(int32 Y)
```

Лямбда AST · строки 155–163

```
154 Захват лямбды — [&]
156 Объявляет — const uint8* SampleData = InVideoSampleData;
157 Обновляет SampleData операцией += с Y * InStride
159 Объявляет — uint8* RGBData = OutImage.Data.GetData();
160 Обновляет RGBData операцией += с Y * InRes.X * 4
162 Вызывает FMemory::Memcpy(RGBData, SampleData, InRes.X * 4)
```

<a id="sym-505381"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample::__anon37b3d47f0502

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.cpp, строка 169 · function

```
UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample::__anon37b3d47f0502(int32 Y)
```

Лямбда AST · строки 169–254

```
168 Захват лямбды — [&]
170 Объявляет — const uint8* SampleData = InVideoSampleData;
171 Обновляет SampleData операцией += с Y * InStride
173 Объявляет — uint8* RGBData = OutImage.Data.GetData();
174 Обновляет RGBData операцией += с Y * InRes.X * 4
176 Цикл — for (int32 X = 0; X < InRes.X; X += 6)
183   Объявляет — double R, G, B;
184   Объявляет — uint32* SampleData32 = (uint32*) SampleData;
186   Объявляет — uint8 U8 = (SampleData32[0] >> 2);
187   Объявляет — uint8 Y8 = (SampleData32[0] >> 12);
188   Объявляет — uint8 V8 = (SampleData32[0] >> 22);
190   Вызывает RGBfromYUV(R, G, B, Y8, U8, V8)
192   Записывает в RGBData[0] значение B
193   Записывает в RGBData[1] значение G
194   Записывает в RGBData[2] значение R
195   Записывает в RGBData[3] значение 255
196   Обновляет RGBData операцией += с 4
198   Записывает в Y8 значение (SampleData32[1] >> 2)
200   Вызывает RGBfromYUV(R, G, B, Y8, U8, V8)
202   Записывает в RGBData[0] значение B
203   Записывает в RGBData[1] значение G
204   Записывает в RGBData[2] значение R
205   Записывает в RGBData[3] значение 255
206   Обновляет RGBData операцией += с 4
208   Записывает в U8 значение (SampleData32[1] >> 12)
209   Записывает в Y8 значение (SampleData32[1] >> 22)
210   Записывает в V8 значение (SampleData32[2] >> 2)
212   Вызывает RGBfromYUV(R, G, B, Y8, U8, V8)
214   Записывает в RGBData[0] значение B
215   Записывает в RGBData[1] значение G
216   Записывает в RGBData[2] значение R
217   Записывает в RGBData[3] значение 255
218   Обновляет RGBData операцией += с 4
220   Записывает в Y8 значение (SampleData32[2] >> 12)
222   Вызывает RGBfromYUV(R, G, B, Y8, U8, V8)
224   Записывает в RGBData[0] значение B
225   Записывает в RGBData[1] значение G
226   Записывает в RGBData[2] значение R
227   Записывает в RGBData[3] значение 255
228   Обновляет RGBData операцией += с 4
230   Записывает в U8 значение (SampleData32[2] >> 22)
231   Записывает в Y8 значение (SampleData32[3] >> 2)
232   Записывает в V8 значение (SampleData32[3] >> 12)
234   Вызывает RGBfromYUV(R, G, B, Y8, U8, V8)
236   Записывает в RGBData[0] значение B
237   Записывает в RGBData[1] значение G
238   Записывает в RGBData[2] значение R
239   Записывает в RGBData[3] значение 255
240   Обновляет RGBData операцией += с 4
242   Записывает в Y8 значение (SampleData32[3] >> 22)
244   Вызывает RGBfromYUV(R, G, B, Y8, U8, V8)
246   Записывает в RGBData[0] значение B
247   Записывает в RGBData[1] значение G
248   Записывает в RGBData[2] значение R
249   Записывает в RGBData[3] значение 255
250   Обновляет RGBData операцией += с 4
252   Обновляет SampleData операцией += с 16
```

<a id="sym-505382"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerNode::FMediaPlayerNode

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.h, строка 26 · prototype

```
UE::MetaHuman::Pipeline::FMediaPlayerNode::FMediaPlayerNode(const FString & InTypeName,const FString & InName)
```

[Разбор связанной реализации](symbols-0506.md#sym-505374)

<a id="sym-505383"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerNode::Play

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.h, строка 28 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerNode::Play(const FString & InVideoURL,int32 InVideoTrack=-1,int32 InVideoTrackFormat=-1,const FString & InAudioURL="",int32 InAudioTrack=-1,int32 InAudioTrackFormat=-1)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-505384"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerNode::Close

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.h, строка 30 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerNode::Close()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-505385"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.h, строка 42 · prototype

```
void UE::MetaHuman::Pipeline::FMediaPlayerNode::ConvertSample(const FIntPoint & InRes,const int32 InStride,const EMediaTextureSampleFormat InFormat,const uint8 * InVideoSampleData,FUEImageDataType & OutImage) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505376)

<a id="sym-505386"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerNode::SafeRelease

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerNode.h, строка 53 · function

```
void UE::MetaHuman::Pipeline::FMediaPlayerNode::SafeRelease(T ** InPointer)
```

AST · строки 53–60

```
55 Если (*InPointer)
57   Вызывает (*InPointer)->Release()
58   Записывает в *InPointer значение nullptr
```

<a id="sym-505387"></a>

## UE::MetaHuman::Pipeline::ConvertAudioSamples

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.cpp, строка 25 · function

```
void UE::MetaHuman::Pipeline::ConvertAudioSamples(const void * InRawBuffer,int32 InNumDataItems,TArray<float> & OutBuffer)
```

AST · строки 25–41

```
27 Объявляет — const T* Data = static_cast<const T*>(InRawBuffer);
33 Объявляет — constexpr float MaxMagnitude = TIsSigned<T>::Value ? -static_cast<float>(TNumericLimits<T>::Min()) : static_cast<float>(TNumericLimits<T>::Max());
37 Цикл — for (int32 i = 0; i < InNumDataItems; ++i)
39   Вызывает OutBuffer.Add(Data[i] / MaxMagnitude)
```

<a id="sym-505388"></a>

## UE::MetaHuman::Pipeline::ConvertAudioSamples

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.cpp, строка 44 · function

```
void UE::MetaHuman::Pipeline::ConvertAudioSamples(const void * InRawBuffer,int32 InNumDataItems,TArray<float> & OutBuffer)
```

AST · строки 44–48

```
46 Объявляет — const float* Data = static_cast<const float*>(InRawBuffer);
47 Вызывает OutBuffer.Append(Data, InNumDataItems)
```

<a id="sym-505389"></a>

## UE::MetaHuman::Pipeline::ConvertAudioSamples

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.cpp, строка 51 · function

```
void UE::MetaHuman::Pipeline::ConvertAudioSamples(const void * InRawBuffer,int32 InNumDataItems,TArray<float> & OutBuffer)
```

AST · строки 51–58

```
53 Объявляет — const double* Data = static_cast<const double*>(InRawBuffer);
54 Цикл — for (int32 i = 0; i < InNumDataItems; ++i)
56   Вызывает OutBuffer.Add(static_cast<float>(Data[i]))
```

<a id="sym-505390"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::FMediaPlayerUENode

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.cpp, строка 60 · function

```
UE::MetaHuman::Pipeline::FMediaPlayerUENode::FMediaPlayerUENode(const FString & InName)
```

AST · строки 60–62

```
60 Инициализирует — : FMediaPlayerNode("MediaPlayerUE", InName)
61 Пустое тело функции.
```

<a id="sym-505391"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.cpp, строка 64 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerUENode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 64–197

```
66 Объявляет — double Start = FPlatformTime::Seconds();
68 Если (!VideoURL.IsEmpty() && !VideoPlayer)
70   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::NoVideoPlayer)
71   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to setup video player"))
73   Возвращает false
76 Если (!AudioURL.IsEmpty() && !AudioPlayer)
78   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::NoAudioPlayer)
79   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to setup audio player"))
81   Возвращает false
84 Ветка препроцессора — #if WITH_EDITORONLY_DATA
85   Если (VideoPlayer)
87     Записывает в VideoPlayer->AffectedByPIEHandling значение false
90   Если (AudioPlayer)
92     Записывает в AudioPlayer->AffectedByPIEHandling значение false
96 Вызывает AudioBuffer.Reset()
97 Записывает в AudioBufferSampleRate значение -1
98 Записывает в AudioBufferNumChannels значение -1
99 Записывает в AudioBufferDataSizePerFrame значение -1
100 Записывает в AudioFrameNumber значение -1
101 Записывает в AudioFrameStartTime значение -1
103 Объявляет — bool bVideoReady = !VideoPlayer;
104 Объявляет — bool bAudioReady = !AudioPlayer;
106 Цикл с условием — while (FPlatformTime::Seconds() - Start < StartTimeout)
108   Если (!bVideoReady && VideoPlayer->GetPlayerFacade()->IsReady())
110     Если (VideoTrack >= 0)
112       Если (!VideoPlayer->SelectTrack(EMediaPlayerTrack::Video, VideoTrack))
114         Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::BadVideoTrack)
115         Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to set video track"))
117         Возвращает false
120       Если (VideoTrackFormat >= 0 && !VideoPlayer->SetTrackFormat(EMediaPlayerTrack::Video, VideoTrack, VideoTrackFormat))
122         Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::BadVideoTrackFormat)
123         Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to set video track format"))
125         Возвращает false
129     Записывает в bVideoReady значение true
131   Иначе
131     Если (!bAudioReady && AudioPlayer->GetPlayerFacade()->IsReady())
133       Если (AudioTrack >= 0)
135         Если (!AudioPlayer->SelectTrack(EMediaPlayerTrack::Audio, AudioTrack))
137           Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::BadAudioTrack)
138           Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to set audio track"))
140           Возвращает false
143         Если (AudioTrackFormat >= 0 && !AudioPlayer->SetTrackFormat(EMediaPlayerTrack::Audio, AudioTrack, AudioTrackFormat))
145           Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::BadAudioTrackFormat)
146           Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to set audio track format"))
148           Возвращает false
152       Записывает в bAudioReady значение true
154     Иначе
154       Если (bVideoReady && bAudioReady)
156         Вызывает FPlatformProcess::Sleep(FormatWaitTime)
158         Если (VideoPlayer && !VideoPlayer->Play())
160           Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToPlayVideo)
161           Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to play video"))
163           Возвращает false
166         Если (AudioPlayer && !AudioPlayer->Play())
168           Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToPlayAudio)
169           Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to play audio"))
171           Возвращает false
174         Записывает в bIsFirstVideoFrame значение true
175         Записывает в bIsFirstAudioFrame значение true
177         Возвращает true
179       Иначе
181         Вызывает FPlatformProcess::Sleep(StartWaitTime)
185 Если (!bVideoReady)
187   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::VideoTimeout)
188   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Timeout opening video"))
190 Иначе
192   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::AudioTimeout)
193   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Timeout opening audio"))
196 Возвращает false
```

<a id="sym-505392"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::Process

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.cpp, строка 199 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerUENode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 199–423

```
201 Объявляет — double Start = FPlatformTime::Seconds();
203 Объявляет — TSharedPtr<IMediaTextureSample> VideoSample;
204 Объявляет — TSharedPtr<IMediaAudioSample> AudioSample;
205 Объявляет — int32 NumDroppedFrames = 0;
208 Вызывает MHA_CPUPROFILER_EVENT_SCOPE_STR("Get Frame")
210 Цикл с условием — while (true)
212   Если (*bAbort)
214     Возвращает false
217   Если (bIsFirstVideoFrame && bIsFirstAudioFrame && FPlatformTime::Seconds() > Start + SampleTimeout)
219     Если (VideoPlayer && !VideoSample)
221       Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::VideoTimeout)
222       Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Timeout sampling video"))
224     Иначе
226       Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::AudioTimeout)
227       Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Timeout sampling audio"))
230     Возвращает false
233   Если (VideoPlayer && VideoFrames->Dequeue(VideoSample) && VideoSample.IsValid())
235     Если (bIsFirstVideoFrame)
237       Объявляет — const float Rate = VideoPlayer->GetVideoTrackFrameRate(VideoTrack, VideoTrackFormat);
239       Объявляет — int32 Numerator = 0;
240       Объявляет — int32 Denominator = 0;
242       Если (Rate - static_cast<int32>(Rate) > 1.0e-5)
244         Записывает в Numerator значение FMath::CeilToInt(Rate) * 1000
245         Записывает в Denominator значение 1001
247       Иначе
249         Записывает в Numerator значение Rate
250         Записывает в Denominator значение 1
253       Записывает в FrameRate значение FFrameRate(Numerator, Denominator)
255       Записывает в bIsFirstVideoFrame значение false
258     Если (bAllowFrameDropping)
260       Объявляет — TSharedPtr<IMediaTextureSample> LatestVideoSample;
261       Цикл с условием — while (VideoFrames->Dequeue(LatestVideoSample) && LatestVideoSample.IsValid())
263         Записывает в VideoSample значение LatestVideoSample
264         Операция — NumDroppedFrames++
269   Если (AudioPlayer && AudioFrames->Dequeue(AudioSample) && AudioSample.IsValid())
281     Если (bIsFirstAudioFrame)
283       Записывает в FrameRate значение FFrameRate(50, 1)
285       Записывает в AudioFrameNumber значение 0
286       Записывает в AudioFrameStartTime значение FPlatformTime::Seconds()
288       Записывает в bIsFirstAudioFrame значение false
291     Если (bAllowFrameDropping)
293       Объявляет — TSharedPtr<IMediaAudioSample> LatestAudioSample;
294       Цикл с условием — while (AudioFrames->Dequeue(LatestAudioSample) && LatestAudioSample.IsValid())
296         Записывает в AudioSample значение LatestAudioSample
297         Операция — NumDroppedFrames++
298         Вызывает AudioBuffer.Reset()
302     Если (AudioBufferDataSizePerFrame < 0)
304       Записывает в AudioBufferSampleRate значение AudioSample->GetSampleRate()
305       Записывает в AudioBufferNumChannels значение AudioSample->GetChannels()
306       Записывает в AudioBufferDataSizePerFrame значение AudioBufferSampleRate / 50.0 * AudioBufferNumChannels
309     Объявляет — const int32 NumDataItems = AudioSample->GetFrames() * AudioSample->GetChannels();
310     Объявляет — const void* RawBuffer = AudioSample->GetBuffer();
312     Выбор ветви — switch (AudioSample->GetFormat())
314       Ветка EMediaAudioSampleFormat::Float
315         Вызывает ConvertAudioSamples<float>(RawBuffer, NumDataItems, AudioBuffer)
316         Выходит из ближайшего цикла или switch — break;
317       Ветка EMediaAudioSampleFormat::Double
318         Вызывает ConvertAudioSamples<double>(RawBuffer, NumDataItems, AudioBuffer)
319         Выходит из ближайшего цикла или switch — break;
320       Ветка EMediaAudioSampleFormat::Int16
321         Вызывает ConvertAudioSamples<int16>(RawBuffer, NumDataItems, AudioBuffer)
322         Выходит из ближайшего цикла или switch — break;
323       Ветка EMediaAudioSampleFormat::Int32
324         Вызывает ConvertAudioSamples<int32>(RawBuffer, NumDataItems, AudioBuffer)
325         Выходит из ближайшего цикла или switch — break;
326       Ветка EMediaAudioSampleFormat::Int8
327         Вызывает ConvertAudioSamples<int8>(RawBuffer, NumDataItems, AudioBuffer)
328         Выходит из ближайшего цикла или switch — break;
329       Ветка default
330         Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Error, "Unsupported audio sample format: %d", static_cast<int32>(AudioSample->GetFormat()))
331         Выходит из ближайшего цикла или switch — break;
334     Если (AudioSample->GetTimecode().IsSet())
336       Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "Ignoring audio sample timecode")
340   Если (VideoSample)
342     Выходит из ближайшего цикла или switch — break;
345   Если (AudioBufferDataSizePerFrame > 0 && AudioBuffer.Num() >= AudioBufferDataSizePerFrame)
353     Если (FPlatformTime::Seconds() > AudioFrameStartTime + ((AudioFrameNumber + 1.5) / 50.0))
355       Операция — AudioFrameNumber++
357       Выходит из ближайшего цикла или switch — break;
361   Вызывает FPlatformProcess::Sleep(SampleWaitTime)
365 Объявляет — FUEImageDataType Image;
366 Объявляет — FAudioDataType Audio;
367 Объявляет — FQualifiedFrameTime ImageSampleTime;
368 Объявляет — FQualifiedFrameTime AudioSampleTime;
369 Объявляет — FMetaHumanLocalLiveLinkSubject::ETimeSource ImageSampleTimeSource = FMetaHumanLocalLiveLinkSubject::ETimeSource::NotSet;
370 Объявляет — FMetaHumanLocalLiveLinkSubject::ETimeSource AudioSampleTimeSource = FMetaHumanLocalLiveLinkSubject::ETimeSource::NotSet;
372 Если (VideoSample)
374   Вызывает FMetaHumanLocalLiveLinkSubject::GetSampleTime(VideoSample->GetTimecode(), FrameRate, ImageSampleTime, ImageSampleTimeSource)
376   Вызывает MHA_CPUPROFILER_EVENT_SCOPE_STR("Video Conversion")
378   Если (VideoSample->GetFormat() != EMediaTextureSampleFormat::CharNV12 && VideoSample->GetFormat() != EMediaTextureSampleFormat::CharYUY2 && VideoSample->GetFormat() != EMediaTextureSampleFormat::CharUYVY && VideoSample->GetFormat() != EMediaTextureSampleFormat::CharBGRA && !(VideoSample->GetFormat() == EMediaTextureSampleFormat::YUVv210 && VideoSample->GetOutputDim().X % 6 == 0))
384     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::UnsupportedVideoFormat)
385     Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Unsupported video format %i"), (int32)VideoSample->GetFormat()))
387     Возвращает false
390   Если (!VideoSample->GetBuffer())
392     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::NoVideoSampleData)
393     Вызывает InPipelineData->SetErrorNodeMessage(TEXT("No video sample data"))
395     Возвращает false
398   Вызывает ConvertSample(VideoSample->GetOutputDim(), VideoSample->GetStride(), VideoSample->GetFormat(), (const uint8*) VideoSample->GetBuffer(), Image)
401 Если (AudioBufferDataSizePerFrame > 0 && AudioBuffer.Num() >= AudioBufferDataSizePerFrame)
403   Вызывает FMetaHumanLocalLiveLinkSubject::GetSampleTime(FrameRate, AudioSampleTime, AudioSampleTimeSource)
405   Записывает в Audio.NumChannels значение AudioBufferNumChannels
406   Записывает в Audio.SampleRate значение AudioBufferSampleRate
408   Записывает в Audio.Data значение TArray<float>(AudioBuffer.GetData(), AudioBufferDataSizePerFrame)
409   Записывает в AudioBuffer значение TArray<float>(AudioBuffer.GetData() + AudioBufferDataSizePerFrame, AudioBuffer.Num() - AudioBufferDataSizePerFrame)
411   Записывает в Audio.NumSamples значение Audio.Data.Num() / Audio.NumChannels
414 Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[0], MoveTemp(Image))
415 Вызывает InPipelineData->SetData<FAudioDataType>(Pins[1], MoveTemp(Audio))
416 Вызывает InPipelineData->SetData<FQualifiedFrameTime>(Pins[2], ImageSampleTime)
417 Вызывает InPipelineData->SetData<FQualifiedFrameTime>(Pins[3], AudioSampleTime)
418 Вызывает InPipelineData->SetData<int32>(Pins[4], NumDroppedFrames)
419 Вызывает InPipelineData->SetData<int32>(Pins[5], static_cast<uint8>(ImageSampleTimeSource))
420 Вызывает InPipelineData->SetData<int32>(Pins[6], static_cast<uint8>(AudioSampleTimeSource))
422 Возвращает true
```

<a id="sym-505393"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::End

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.cpp, строка 425 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerUENode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 425–436

```
427 Вызывает AudioBuffer.Reset()
429 Если (VideoFrames)
431   Вызывает VideoFrames->RequestFlush()
432   Вызывает VideoFrames.Reset()
435 Возвращает true
```

<a id="sym-505394"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::Play

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.cpp, строка 438 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerUENode::Play(const FString & InVideoURL,int32 InVideoTrack,int32 InVideoTrackFormat,const FString & InAudioURL,int32 InAudioTrack,int32 InAudioTrackFormat)
```

AST · строки 438–700

```
442 Вызывает check(IsInGameThread())
444 Записывает в VideoURL значение InVideoURL
445 Записывает в VideoTrack значение InVideoTrack
446 Записывает в VideoTrackFormat значение InVideoTrackFormat
448 Записывает в AudioURL значение InAudioURL
449 Записывает в AudioTrack значение InAudioTrack
450 Записывает в AudioTrackFormat значение InAudioTrackFormat
452 Объявляет — bool bOpenedOk = (VideoPlayer || AudioPlayer);
454 Если (!VideoURL.IsEmpty())
456   Записывает в bIsBundle значение VideoURL.StartsWith(BundleURL)
457   Записывает в bIsMediaSource значение VideoURL.StartsWith(MediaSourceURL)
458   Записывает в bIsMediaProfile значение VideoURL.StartsWith(MediaProfileURL)
460   Если (bIsBundle)
462     Записывает в Bundle значение LoadObject<UMediaBundle>(GetTransientPackage(), *VideoURL.Mid(BundleURL.Len()))
463     Если (!Bundle)
465       Возвращает false
468     Записывает в VideoPlayer значение Bundle->GetMediaPlayer()
469     Если (!VideoPlayer)
471       Возвращает false
474     Если (Bundle->MediaSource && Bundle->MediaSource.IsA(UFileMediaSource::StaticClass()))
477       Ветка препроцессора — #if PLATFORM_WINDOWS
478         Объявляет — const TCHAR* RequiredPlayerName = TEXT("WmfMedia");
479         Ветка препроцессора — #elif PLATFORM_APPLE
480           Объявляет — const TCHAR* RequiredPlayerName = TEXT("AvfMedia");
481           Ветка препроцессора — #else
482             Объявляет — const TCHAR* RequiredPlayerName = nullptr;
485       Если (!RequiredPlayerName)
487         Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Error, "No supported media player backend on this platform")
488         Возвращает false
491       Объявляет — IMediaPlayerFactory* MediaFactory = FModuleManager::LoadModuleChecked<IMediaModule>("Media").GetPlayerFactory(RequiredPlayerName);
493       Если (MediaFactory)
495         Записывает в VideoPlayer->GetPlayerFacade()->DesiredPlayerName значение MediaFactory->GetPlayerName()
497       Иначе
499         Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "%ls not found", RequiredPlayerName)
500         Возвращает false
504     Записывает в Bundle->bLoopMediaSource значение true
506   Иначе
506     Если (bIsMediaProfile)
508       Объявляет — IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get();
509       Объявляет — UMediaProfile* CurrentMediaProfile = MediaProfileManager.GetCurrentMediaProfile();
511       Если (!CurrentMediaProfile)
513         Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "No media profile found")
514         Возвращает false
517       Объявляет — FString MediaSourcePath = *VideoURL.Mid(MediaProfileURL.Len());
518       Объявляет — bool bFound = false;
519       Цикл — for (int32 Index = 0; Index < CurrentMediaProfile->NumMediaSources(); ++Index)
521         Объявляет — UMediaSource* TempMediaSource = CurrentMediaProfile->GetMediaSource(Index);
522         Если (TempMediaSource && TempMediaSource->GetPathName() == MediaSourcePath)
524           Записывает в VideoMediaSource значение TempMediaSource
525           Записывает в bFound значение true
526           Выходит из ближайшего цикла или switch — break;
530       Если (bFound)
532         Объявляет — UMediaTexture* MediaTexture = CurrentMediaProfile->GetPlaybackManager()->OpenSource(VideoMediaSource, this);
533         Если (MediaTexture)
535           Записывает в VideoPlayer значение MediaTexture->GetMediaPlayer()
536           Записывает в MediaProfile значение CurrentMediaProfile
537           Вызывает check(VideoPlayer)
539         Иначе
541           Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "Failed to open media source '%ls'", *VideoMediaSource->GetPathName())
542           Возвращает false
545       Иначе
547         Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "No matching media source found in media profile")
548         Возвращает false
551     Иначе
553       Записывает в VideoPlayer значение NewObject<UMediaPlayer>(GetTransientPackage())
554       Вызывает check(VideoPlayer)
556       Вызывает VideoPlayer->SetLooping(true)
559   Записывает в VideoPlayer->PlayOnOpen значение false
561   Записывает в VideoFrames значение MakeShared<FMediaTextureSampleQueue>()
562   Вызывает check(VideoFrames)
564   Вызывает VideoPlayer->GetPlayerFacade()->AddVideoSampleSink(VideoFrames.ToSharedRef())
566   Если (bIsBundle)
568     Обновляет bOpenedOk операцией &= с Bundle->OpenMediaSource()
570   Иначе
570     Если (bIsMediaSource)
572       Записывает в VideoMediaSource значение LoadObject<UMediaSource>(GetTransientPackage(), *VideoURL.Mid(MediaSourceURL.Len()))
573       Если (!VideoMediaSource)
575         Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "No matching media source found in media profile")
576         Возвращает false
579       Обновляет bOpenedOk операцией &= с VideoPlayer->OpenSource(VideoMediaSource)
581     Иначе
581       Если (bIsMediaProfile)
583         Объявляет — TSharedRef<FMediaPlayerFacade> PlayerFacade = VideoPlayer->GetPlayerFacade();
584         Обновляет bOpenedOk операцией &= с PlayerFacade->IsReady() || PlayerFacade->IsPlaying() ? true : false
586       Иначе
588         Обновляет bOpenedOk операцией &= с VideoPlayer->OpenUrl(VideoURL)
592 Если (!AudioURL.IsEmpty())
594   Записывает в bIsBundle значение AudioURL.StartsWith(BundleURL)
595   Записывает в bIsMediaSource значение AudioURL.StartsWith(MediaSourceURL)
596   Записывает в bIsMediaProfile значение AudioURL.StartsWith(MediaProfileURL)
598   Если (bIsBundle)
600     Записывает в Bundle значение LoadObject<UMediaBundle>(GetTransientPackage(), *AudioURL.Mid(BundleURL.Len()))
601     Если (!Bundle)
603       Возвращает false
606     Записывает в AudioPlayer значение Bundle->GetMediaPlayer()
607     Если (!AudioPlayer)
609       Возвращает false
612     Записывает в Bundle->bLoopMediaSource значение true
614   Иначе
614     Если (bIsMediaProfile)
616       Объявляет — IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get();
617       Объявляет — UMediaProfile* CurrentMediaProfile = MediaProfileManager.GetCurrentMediaProfile();
618       Если (!CurrentMediaProfile)
620         Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "No media profile found")
621         Возвращает false
624       Объявляет — FString MediaSourcePath = *AudioURL.Mid(MediaProfileURL.Len());
625       Объявляет — bool bFound = false;
626       Цикл — for (int32 Index = 0; Index < CurrentMediaProfile->NumMediaSources(); ++Index)
628         Объявляет — UMediaSource* TempMediaSource = CurrentMediaProfile->GetMediaSource(Index);
629         Если (TempMediaSource && TempMediaSource->GetPathName() == MediaSourcePath)
631           Записывает в AudioMediaSource значение TempMediaSource
632           Записывает в bFound значение true
633           Выходит из ближайшего цикла или switch — break;
637       Если (bFound)
639         Объявляет — UMediaTexture* MediaTexture = CurrentMediaProfile->GetPlaybackManager()->OpenSource(AudioMediaSource, this);
640         Если (MediaTexture)
642           Записывает в AudioPlayer значение MediaTexture->GetMediaPlayer()
643           Записывает в MediaProfile значение CurrentMediaProfile
644           Вызывает check(AudioPlayer)
646         Иначе
648           Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "Failed to open media source '%ls'", *AudioMediaSource->GetPathName())
649           Возвращает false
652       Иначе
654         Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "No matching media source found in media profile")
655         Возвращает false
658     Иначе
660       Записывает в AudioPlayer значение NewObject<UMediaPlayer>(GetTransientPackage())
661       Вызывает check(AudioPlayer)
663       Вызывает AudioPlayer->SetLooping(true)
666   Записывает в AudioPlayer->PlayOnOpen значение false
668   Записывает в AudioFrames значение MakeShared<FMediaAudioSampleQueue>()
669   Вызывает check(AudioFrames)
671   Вызывает AudioPlayer->GetPlayerFacade()->AddAudioSampleSink(AudioFrames.ToSharedRef())
673   Если (bIsBundle)
675     Обновляет bOpenedOk операцией &= с Bundle->OpenMediaSource()
677   Иначе
677     Если (bIsMediaSource)
679       Записывает в AudioMediaSource значение LoadObject<UMediaSource>(GetTransientPackage(), *AudioURL.Mid(MediaSourceURL.Len()))
680       Если (!AudioMediaSource)
682         Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "No matching media source found in media profile")
683         Возвращает false
686       Обновляет bOpenedOk операцией &= с AudioPlayer->OpenSource(AudioMediaSource)
688     Иначе
688       Если (bIsMediaProfile)
690         Объявляет — TSharedRef<FMediaPlayerFacade> PlayerFacade = AudioPlayer->GetPlayerFacade();
691         Обновляет bOpenedOk операцией &= с PlayerFacade->IsReady() || PlayerFacade->IsPlaying() ? true : false
693       Иначе
695         Обновляет bOpenedOk операцией &= с AudioPlayer->OpenUrl(AudioURL)
699 Возвращает bOpenedOk
```

<a id="sym-505395"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::Close

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.cpp, строка 702 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerUENode::Close()
```

AST · строки 702–745

```
705 Вызывает check(IsInGameThread())
707 Если (VideoFrames)
709   Вызывает VideoFrames->RequestFlush()
710   Вызывает VideoFrames.Reset()
714 Если (VideoPlayer && !bIsMediaProfile)
716   Вызывает VideoPlayer->Close()
720 Если (AudioPlayer && !bIsMediaProfile)
722   Вызывает AudioPlayer->Close()
725 Если (bIsMediaProfile)
727   Если (TStrongObjectPtr<UMediaProfile> StrongMediaProfile = MediaProfile.Pin())
729     Объявляет — UMediaProfilePlaybackManager::FCloseSourceArgs Args;
730     Записывает в Args.Consumer значение this
732     Если (VideoMediaSource)
734       Вызывает StrongMediaProfile->GetPlaybackManager()->CloseSource(VideoMediaSource, Args)
737     Если (AudioMediaSource)
739       Вызывает StrongMediaProfile->GetPlaybackManager()->CloseSource(AudioMediaSource, Args)
744 Возвращает true
```

<a id="sym-505396"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::AddReferencedObjects

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.cpp, строка 747 · function

```
void UE::MetaHuman::Pipeline::FMediaPlayerUENode::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 747–754

```
749 Вызывает InCollector.AddReferencedObject(VideoPlayer)
750 Вызывает InCollector.AddReferencedObject(AudioPlayer)
751 Вызывает InCollector.AddReferencedObject(Bundle)
752 Вызывает InCollector.AddReferencedObject(VideoMediaSource)
753 Вызывает InCollector.AddReferencedObject(AudioMediaSource)
```

<a id="sym-505397"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::GetReferencerName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.cpp, строка 756 · function

```
FString UE::MetaHuman::Pipeline::FMediaPlayerUENode::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMediaPlayerNodeUE". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает TEXT("FMediaPlayerNodeUE")
```

<a id="sym-505398"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::FMediaPlayerUENode

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.h, строка 21 · prototype

```
UE::MetaHuman::Pipeline::FMediaPlayerUENode::FMediaPlayerUENode(const FString & InName)
```

[Разбор связанной реализации](symbols-0506.md#sym-505390)

<a id="sym-505399"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.h, строка 23 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerUENode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505391)

<a id="sym-505400"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::Process

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.h, строка 24 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerUENode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505392)

<a id="sym-505401"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::End

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.h, строка 25 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerUENode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505393)

<a id="sym-505402"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::Play

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.h, строка 27 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerUENode::Play(const FString & InVideoURL,int32 InVideoTrack=-1,int32 InVideoTrackFormat=-1,const FString & InAudioURL="",int32 InAudioTrack=-1,int32 InAudioTrackFormat=-1)
```

[Разбор связанной реализации](symbols-0506.md#sym-505394)

<a id="sym-505403"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::Close

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.h, строка 29 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerUENode::Close()
```

[Разбор связанной реализации](symbols-0506.md#sym-505395)

<a id="sym-505404"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::AddReferencedObjects

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.h, строка 49 · prototype

```
void UE::MetaHuman::Pipeline::FMediaPlayerUENode::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0506.md#sym-505396)

<a id="sym-505405"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerUENode::GetReferencerName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerUENode.h, строка 50 · prototype

```
FString UE::MetaHuman::Pipeline::FMediaPlayerUENode::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505397)

<a id="sym-505406"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::~SampleGrabberCallback

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 54 · prototype

```
UE::MetaHuman::Pipeline::SampleGrabberCallback::~SampleGrabberCallback()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-505407"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::QueryInterface

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 57 · prototype

```
HRESULT UE::MetaHuman::Pipeline::SampleGrabberCallback::QueryInterface(REFIID InRRID,void ** InPpv)
```

[Разбор связанной реализации](symbols-0506.md#sym-505418)

Комментарий исходника

```
IUnknown methods
```

<a id="sym-505408"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::AddRef

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 58 · prototype

```
ULONG UE::MetaHuman::Pipeline::SampleGrabberCallback::AddRef()
```

[Разбор связанной реализации](symbols-0506.md#sym-505419)

<a id="sym-505409"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::Release

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 59 · prototype

```
ULONG UE::MetaHuman::Pipeline::SampleGrabberCallback::Release()
```

[Разбор связанной реализации](symbols-0506.md#sym-505420)

<a id="sym-505410"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::OnClockStart

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 62 · function

```
HRESULT UE::MetaHuman::Pipeline::SampleGrabberCallback::OnClockStart(MFTIME,LONGLONG)
```

AST · строки 62–62

```
62 Возвращает S_OK
```

<a id="sym-505411"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::OnClockStop

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 63 · function

```
HRESULT UE::MetaHuman::Pipeline::SampleGrabberCallback::OnClockStop(MFTIME)
```

AST · строки 63–63

```
63 Возвращает S_OK
```

<a id="sym-505412"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::OnClockPause

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 64 · function

```
HRESULT UE::MetaHuman::Pipeline::SampleGrabberCallback::OnClockPause(MFTIME)
```

AST · строки 64–64

```
64 Возвращает S_OK
```

<a id="sym-505413"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::OnClockRestart

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 65 · function

```
HRESULT UE::MetaHuman::Pipeline::SampleGrabberCallback::OnClockRestart(MFTIME)
```

AST · строки 65–65

```
65 Возвращает S_OK
```

<a id="sym-505414"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::OnClockSetRate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 66 · function

```
HRESULT UE::MetaHuman::Pipeline::SampleGrabberCallback::OnClockSetRate(MFTIME,float)
```

AST · строки 66–66

```
66 Возвращает S_OK
```

<a id="sym-505415"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::OnSetPresentationClock

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 69 · function

```
HRESULT UE::MetaHuman::Pipeline::SampleGrabberCallback::OnSetPresentationClock(IMFPresentationClock * InPresentationClock)
```

AST · строки 69–84

```
71 Если (PresentationClock)
73   Вызывает PresentationClock->Release()
76 Записывает в PresentationClock значение InPresentationClock
78 Если (PresentationClock)
80   Вызывает PresentationClock->AddRef()
83 Возвращает S_OK
```

<a id="sym-505416"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::OnProcessSample

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 85 · prototype

```
HRESULT UE::MetaHuman::Pipeline::SampleGrabberCallback::OnProcessSample(REFGUID,DWORD,LONGLONG InSampleTime,LONGLONG,const BYTE * InSampleBuffer,DWORD InSampleSize)
```

[Разбор связанной реализации](symbols-0506.md#sym-505421)

<a id="sym-505417"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::OnShutdown

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 86 · function

```
HRESULT UE::MetaHuman::Pipeline::SampleGrabberCallback::OnShutdown()
```

Возвращает результат OnSetPresentationClock с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает OnSetPresentationClock(nullptr)
```

<a id="sym-505418"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::QueryInterface

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 99 · function

```
HRESULT UE::MetaHuman::Pipeline::SampleGrabberCallback::QueryInterface(REFIID InRRID,void ** InPpv)
```

AST · строки 99–109

```
101 Объявляет — static const QITAB qit[] = { QITABENT(SampleGrabberCallback, IMFSampleGrabberSinkCallback), QITABENT(SampleGrabberCallback, IMFClockStateSink), { 0 } };
108 Возвращает QISearch(this, qit, InRRID, InPpv)
```

<a id="sym-505419"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::AddRef

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 111 · function

```
ULONG UE::MetaHuman::Pipeline::SampleGrabberCallback::AddRef()
```

Возвращает результат _InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает _InterlockedIncrement(&RefCount)
```

<a id="sym-505420"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::Release

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 116 · function

```
ULONG UE::MetaHuman::Pipeline::SampleGrabberCallback::Release()
```

AST · строки 116–126

```
118 Объявляет — ULONG NewRefCount = _InterlockedDecrement(&RefCount);
120 Если (NewRefCount == 0)
122   Операция — delete this
125 Возвращает NewRefCount
```

<a id="sym-505421"></a>

## UE::MetaHuman::Pipeline::SampleGrabberCallback::OnProcessSample

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 128 · function

```
HRESULT UE::MetaHuman::Pipeline::SampleGrabberCallback::OnProcessSample(REFGUID,DWORD,LONGLONG InSampleTime,LONGLONG,const BYTE * InSampleData,DWORD InSampleSize)
```

AST · строки 128–150

```
130 Если (PresentationClock)
132   Объявляет — MFTIME CurrentTime;
133   Объявляет — HRESULT Result = PresentationClock->GetTime(&CurrentTime);
135   Если (SUCCEEDED(Result))
137     Объявляет — FVideoSample VideoSample;
138     Вызывает VideoSample.Data.SetNumUninitialized(InSampleSize)
139     Вызывает FMemory::Memcpy(VideoSample.Data.GetData(), InSampleData, InSampleSize)
141     Вызывает FMetaHumanLocalLiveLinkSubject::GetSampleTime(FrameRate, VideoSample.SampleTime, VideoSample.SampleTimeSource)
142     Обновляет VideoSample.SampleTime.Time операцией -= с ((CurrentTime - InSampleTime) / 10000000.0) * FrameRate
144     Объявляет — FScopeLock Lock(&VideoSampleMutex);
145     Вызывает VideoSamples.Add(MoveTemp(VideoSample))
149 Возвращает S_OK
```

<a id="sym-505422"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::FMediaPlayerWMFNode

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 154 · function

```
UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::FMediaPlayerWMFNode(const FString & InName)
```

AST · строки 154–157

```
154 Инициализирует — : FMediaPlayerNode("MediaPlayerWMF", InName)
156 Записывает в Impl значение MakeShared<FMediaPlayerWMFNodeImpl>()
```

<a id="sym-505423"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 159 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 159–173

```
161 Если (!Impl->Session)
163   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::NoVideoPlayer)
164   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to setup video player"))
166   Возвращает false
169 Записывает в NodeStart значение FPlatformTime::Seconds()
170 Записывает в FixedFPS значение CVarFixedWebcamRate.GetValueOnAnyThread()
172 Возвращает true
```

<a id="sym-505424"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Process

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 175 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 175–255

```
177 Объявляет — double Start = FPlatformTime::Seconds();
179 Объявляет — FUEImageDataType Image;
180 Объявляет — FAudioDataType Audio;
181 Объявляет — FQualifiedFrameTime ImageSampleTime;
182 Объявляет — FQualifiedFrameTime AudioSampleTime;
183 Объявляет — FMetaHumanLocalLiveLinkSubject::ETimeSource ImageSampleTimeSource = FMetaHumanLocalLiveLinkSubject::ETimeSource::NotSet;
184 Объявляет — FMetaHumanLocalLiveLinkSubject::ETimeSource AudioSampleTimeSource = FMetaHumanLocalLiveLinkSubject::ETimeSource::NotSet;
186 Объявляет — int32 NumDropped = 0;
188 Объявляет — int32 Frame = InPipelineData->GetFrameNumber();
190 Цикл с условием — while (true)
192   Если (*bAbort)
194     Возвращает false
197   Если (bIsFirstVideoFrame && FPlatformTime::Seconds() > Start + SampleTimeout)
199     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::VideoTimeout)
200     Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Timeout sampling video"))
201     Возвращает false
205   Объявляет — FScopeLock Lock(&SampleGrabber->VideoSampleMutex);
207   Объявляет — int32 NumVideoSamples = SampleGrabber->VideoSamples.Num();
208   Если (NumVideoSamples > 0)
210     Записывает в VideoSample значение MoveTemp(SampleGrabber->VideoSamples[NumVideoSamples - 1])
211     Вызывает SampleGrabber->VideoSamples.Reset()
213     Записывает в ImageSampleTime значение VideoSample.SampleTime
214     Записывает в ImageSampleTimeSource значение VideoSample.SampleTimeSource
216     Записывает в NumDropped значение NumVideoSamples - 1
218     Если (FixedFPS == 0)
220       Выходит из ближайшего цикла или switch — break;
225   Если (FixedFPS > 0 && FPlatformTime::Seconds() > NodeStart + Frame / FixedFPS && !VideoSample.Data.IsEmpty())
227     Выходит из ближайшего цикла или switch — break;
230   Вызывает FPlatformProcess::Sleep(SampleWaitTime)
233 Записывает в bIsFirstVideoFrame значение false
235 Вызывает ConvertSample(FIntPoint(Width, Height), Stride, Format, VideoSample.Data.GetData(), Image)
237 Если (FixedFPS > 0 && Width > 50 && Height > 50)
239   Объявляет — uint8* SampleData = VideoSample.Data.GetData();
240   Цикл — for (int32 Y = 0; Y < 50; ++Y, SampleData += Stride)
242     Вызывает FMemory::Memset(SampleData, 0, 50)
246 Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[0], MoveTemp(Image))
247 Вызывает InPipelineData->SetData<FAudioDataType>(Pins[1], MoveTemp(Audio))
248 Вызывает InPipelineData->SetData<FQualifiedFrameTime>(Pins[2], ImageSampleTime)
249 Вызывает InPipelineData->SetData<FQualifiedFrameTime>(Pins[3], AudioSampleTime)
250 Вызывает InPipelineData->SetData<int32>(Pins[4], NumDropped)
251 Вызывает InPipelineData->SetData<int32>(Pins[5], static_cast<uint8>(ImageSampleTimeSource))
252 Вызывает InPipelineData->SetData<int32>(Pins[6], static_cast<uint8>(AudioSampleTimeSource))
254 Возвращает true
```

<a id="sym-505425"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Play

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 257 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Play(const FString & InVideoURL,int32 InVideoTrack,int32 InVideoTrackFormat,const FString & InAudioURL,int32 InAudioTrack,int32 InAudioTrackFormat)
```

AST · строки 257–547

```
260 Объявляет — IMFAttributes* Config = nullptr;
261 Объявляет — IMFActivate** Devices = nullptr;
262 Объявляет — uint32 NumDevices = 0;
263 Объявляет — IMFMediaSource* Source = nullptr;
264 Объявляет — IMFPresentationDescriptor* PresentationDescriptor = nullptr;
265 Объявляет — IMFStreamDescriptor* StreamDescriptor = nullptr;
266 Объявляет — IMFMediaTypeHandler* MediaTypeHandler = nullptr;
267 Объявляет — IMFMediaType* MediaType = nullptr;
268 Объявляет — IMFTopology* Topology = nullptr;
269 Объявляет — IMFTopologyNode* SourceNode = nullptr;
270 Объявляет — IMFActivate* SinkActivate = nullptr;
271 Объявляет — IMFTopologyNode* SinkNode = nullptr;
272 Объявляет — HRESULT Result;
274 Записывает в Impl->Session значение nullptr
275 Записывает в SampleGrabber значение nullptr
276 Записывает в Width значение 0
277 Записывает в Height значение 0
278 Записывает в Stride значение 0
279 Записывает в Format значение EMediaTextureSampleFormat::Undefined
281 Записывает в Result значение MFStartup(MF_VERSION)
282 Если (FAILED(Result))
284   Переходит к метке — goto done;
287 Записывает в Result значение MFCreateAttributes(&Config, 1)
288 Если (FAILED(Result))
290   Переходит к метке — goto done;
296 Записывает в Result значение Config->SetGUID(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID)
297 Если (FAILED(Result))
299   Переходит к метке — goto done;
302 Записывает в Result значение MFEnumDeviceSources(Config, &Devices, &NumDevices)
303 Если (FAILED(Result))
305   Переходит к метке — goto done;
308 Цикл — for (uint32 Index = 0; Index < NumDevices; ++Index)
310   Объявляет — WCHAR* DeviceLink = nullptr;
311   Объявляет — uint32 DeviceLinkSize;
313   Записывает в Result значение Devices[Index]->GetAllocatedString(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK, &DeviceLink, &DeviceLinkSize)
314   Если (FAILED(Result))
316     Переходит к метке — goto done;
319   Объявляет — const FString DeviceUrl = FString("vidcap://") + DeviceLink;
320   Вызывает CoTaskMemFree(DeviceLink)
322   Если (InVideoURL == DeviceUrl)
324     Записывает в Result значение Devices[Index]->ActivateObject(IID_PPV_ARGS(&Source))
325     Если (FAILED(Result))
327       Переходит к метке — goto done;
330     Записывает в Result значение Source->CreatePresentationDescriptor(&PresentationDescriptor)
331     Если (FAILED(Result))
333       Переходит к метке — goto done;
336     Объявляет — DWORD StreamCount;
337     Записывает в Result значение PresentationDescriptor->GetStreamDescriptorCount(&StreamCount)
338     Если (FAILED(Result))
340       Переходит к метке — goto done;
344     Объявляет — BOOL bSelected;
345     Записывает в Result значение PresentationDescriptor->GetStreamDescriptorByIndex(StreamCount - 1 - InVideoTrack, &bSelected, &StreamDescriptor)
346     Если (FAILED(Result))
348       Переходит к метке — goto done;
351     Записывает в Result значение StreamDescriptor->GetMediaTypeHandler(&MediaTypeHandler)
352     Если (FAILED(Result))
354       Переходит к метке — goto done;
357     Записывает в Result значение MediaTypeHandler->GetMediaTypeByIndex(InVideoTrackFormat, &MediaType)
358     Если (FAILED(Result))
360       Переходит к метке — goto done;
363     Записывает в Result значение MFGetAttributeSize(MediaType, MF_MT_FRAME_SIZE, &Width, &Height)
364     Если (FAILED(Result))
366       Переходит к метке — goto done;
369     Объявляет — GUID Subtype = GUID_NULL;
370     Записывает в Result значение MediaType->GetGUID(MF_MT_SUBTYPE, &Subtype)
371     Если (FAILED(Result))
373       Переходит к метке — goto done;
376     Если (Subtype == MFVideoFormat_NV12)
378       Записывает в Format значение EMediaTextureSampleFormat::CharNV12
379       Записывает в Stride значение Width
381     Иначе
381       Если (Subtype == MFVideoFormat_YUY2)
383         Записывает в Format значение EMediaTextureSampleFormat::CharYUY2
384         Записывает в Stride значение Width * 2
386       Иначе
386         Если (Subtype == MFVideoFormat_UYVY)
388           Записывает в Format значение EMediaTextureSampleFormat::CharUYVY
389           Записывает в Stride значение Width * 2
391         Иначе
393           Переходит к метке — goto done;
396     Объявляет — uint32 Numerator = 0;
397     Объявляет — uint32 Denominator = 0;
398     Записывает в Result значение MFGetAttributeRatio(MediaType, MF_MT_FRAME_RATE, &Numerator, &Denominator)
399     Если (FAILED(Result))
401       Переходит к метке — goto done;
404     Записывает в FrameRate значение FFrameRate(Numerator, Denominator)
406     Записывает в Result значение MediaTypeHandler->SetCurrentMediaType(MediaType)
407     Если (FAILED(Result))
409       Переходит к метке — goto done;
412     Записывает в Result значение MFCreateTopology(&Topology)
413     Если (FAILED(Result))
415       Переходит к метке — goto done;
418     Записывает в Result значение MFCreateTopologyNode(MF_TOPOLOGY_SOURCESTREAM_NODE, &SourceNode)
419     Если (FAILED(Result))
421       Переходит к метке — goto done;
424     Записывает в Result значение SourceNode->SetUnknown(MF_TOPONODE_SOURCE, Source)
425     Если (FAILED(Result))
427       Переходит к метке — goto done;
430     Записывает в Result значение SourceNode->SetUnknown(MF_TOPONODE_PRESENTATION_DESCRIPTOR, PresentationDescriptor)
431     Если (FAILED(Result))
433       Переходит к метке — goto done;
436     Записывает в Result значение SourceNode->SetUnknown(MF_TOPONODE_STREAM_DESCRIPTOR, StreamDescriptor)
437     Если (FAILED(Result))
439       Переходит к метке — goto done;
442     Записывает в Result значение Topology->AddNode(SourceNode)
443     Если (FAILED(Result))
445       Переходит к метке — goto done;
448     Записывает в Result значение MFCreateTopologyNode(MF_TOPOLOGY_OUTPUT_NODE, &SinkNode)
449     Если (FAILED(Result))
451       Переходит к метке — goto done;
454     Записывает в SampleGrabber значение new SampleGrabberCallback()
455     Записывает в SampleGrabber->FrameRate значение FrameRate
457     Записывает в Result значение MFCreateSampleGrabberSinkActivate(MediaType, SampleGrabber, &SinkActivate)
458     Если (FAILED(Result))
460       Переходит к метке — goto done;
463     Записывает в Result значение SinkNode->SetObject(SinkActivate)
464     Если (FAILED(Result))
466       Переходит к метке — goto done;
469     Записывает в Result значение SinkNode->SetUINT32(MF_TOPONODE_STREAMID, 0)
470     Если (FAILED(Result))
472       Переходит к метке — goto done;
475     Записывает в Result значение SinkNode->SetUINT32(MF_TOPONODE_NOSHUTDOWN_ON_REMOVE, 0)
476     Если (FAILED(Result))
478       Переходит к метке — goto done;
481     Записывает в Result значение Topology->AddNode(SinkNode)
482     Если (FAILED(Result))
484       Переходит к метке — goto done;
487     Записывает в Result значение SourceNode->ConnectOutput(0, SinkNode, 0)
488     Если (FAILED(Result))
490       Переходит к метке — goto done;
493     Записывает в Result значение MFCreateMediaSession(NULL, &Impl->Session)
494     Если (FAILED(Result))
496       Переходит к метке — goto done;
499     Записывает в Result значение Impl->Session->SetTopology(0, Topology)
500     Если (FAILED(Result))
502       Вызывает SafeRelease(&Impl->Session)
503       Переходит к метке — goto done;
506     Объявляет — PROPVARIANT var;
507     Вызывает PropVariantInit(&var)
508     Записывает в Result значение Impl->Session->Start(&GUID_NULL, &var)
509     Если (FAILED(Result))
511       Вызывает SafeRelease(&Impl->Session)
512       Переходит к метке — goto done;
515     Записывает в bIsFirstVideoFrame значение true
517     Выходит из ближайшего цикла или switch — break;
521 Операция — done: SafeRelease(&Config);
525 Цикл — for (uint32 Index = 0; Index < NumDevices; ++Index)
527   Вызывает Devices[Index]->Release()
530 Вызывает CoTaskMemFree(Devices)
532 Вызывает SafeRelease(&Source)
533 Вызывает SafeRelease(&PresentationDescriptor)
534 Вызывает SafeRelease(&StreamDescriptor)
535 Вызывает SafeRelease(&MediaTypeHandler)
536 Вызывает SafeRelease(&MediaType)
537 Вызывает SafeRelease(&Topology)
538 Вызывает SafeRelease(&SourceNode)
539 Вызывает SafeRelease(&SinkActivate)
540 Вызывает SafeRelease(&SinkNode)
541 Если (!Impl->Session)
543   Вызывает SafeRelease(&SampleGrabber)
546 Возвращает Impl->Session != nullptr
```

<a id="sym-505426"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Close

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.cpp, строка 549 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Close()
```

AST · строки 549–605

```
551 Если (Impl->Session)
553   Объявляет — double Start = FPlatformTime::Seconds();
554   Объявляет — HRESULT Result;
556   Записывает в Result значение Impl->Session->Close()
557   Если (FAILED(Result))
559     Возвращает false
562   Объявляет — bool bClosed = false;
563   Цикл с условием — while (!bClosed)
565     Если (FPlatformTime::Seconds() > Start + StartTimeout)
567       Возвращает false
570     Объявляет — IMFMediaEvent* Event = nullptr;
571     Записывает в Result значение Impl->Session->GetEvent(0, &Event)
572     Если (FAILED(Result))
574       Возвращает false
577     Объявляет — MediaEventType EventType;
578     Записывает в Result значение Event->GetType(&EventType)
579     Если (FAILED(Result))
581       Возвращает false
584     Если (EventType == MESessionClosed)
586       Записывает в bClosed значение true
589     Вызывает SafeRelease(&Event)
592   Записывает в Result значение Impl->Session->Shutdown()
593   Если (FAILED(Result))
595     Возвращает false
599 Вызывает SafeRelease(&SampleGrabber)
600 Вызывает SafeRelease(&Impl->Session)
602 Вызывает MFShutdown()
604 Возвращает true
```

<a id="sym-505427"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::FMediaPlayerWMFNode

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.h, строка 18 · prototype

```
UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::FMediaPlayerWMFNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0506.md#sym-505422)

<a id="sym-505428"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.h, строка 20 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505423)

<a id="sym-505429"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Process

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.h, строка 21 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505424)

<a id="sym-505430"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Play

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.h, строка 23 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Play(const FString & InVideoURL,int32 InVideoTrack=-1,int32 InVideoTrackFormat=-1,const FString & InAudioURL="",int32 InAudioTrack=-1,int32 InAudioTrackFormat=-1)
```

[Разбор связанной реализации](symbols-0506.md#sym-505425)

<a id="sym-505431"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Close

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFNode.h, строка 25 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFNode::Close()
```

[Разбор связанной реализации](symbols-0506.md#sym-505426)

<a id="sym-505432"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::FMediaPlayerWMFReaderNode

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFReaderNode.cpp, строка 35 · function

```
UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::FMediaPlayerWMFReaderNode(const FString & InName)
```

AST · строки 35–38

```
35 Инициализирует — : FMediaPlayerNode("MediaPlayerWMFReader", InName)
37 Записывает в Impl значение MakeShared<FMediaPlayerWMFReaderNodeImpl>()
```

<a id="sym-505433"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFReaderNode.cpp, строка 40 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 40–51

```
42 Если (!Impl->Reader)
44   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::NoVideoPlayer)
45   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to setup video player"))
47   Возвращает false
50 Возвращает true
```

<a id="sym-505434"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Process

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFReaderNode.cpp, строка 53 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 53–180

```
55 Объявляет — double Start = FPlatformTime::Seconds();
56 Объявляет — bool bOk = false;
58 Объявляет — IMFSample* VideoSample = nullptr;
59 Объявляет — IMFMediaBuffer* Buffer = nullptr;
60 Объявляет — uint8* Data = nullptr;
61 Объявляет — DWORD Length;
62 Объявляет — int32 Stride = 0;
64 Объявляет — HRESULT Result;
66 Объявляет — FUEImageDataType Image;
67 Объявляет — FAudioDataType Audio;
68 Объявляет — FQualifiedFrameTime ImageSampleTime;
69 Объявляет — FQualifiedFrameTime AudioSampleTime;
70 Объявляет — FMetaHumanLocalLiveLinkSubject::ETimeSource ImageSampleTimeSource = FMetaHumanLocalLiveLinkSubject::ETimeSource::NotSet;
71 Объявляет — FMetaHumanLocalLiveLinkSubject::ETimeSource AudioSampleTimeSource = FMetaHumanLocalLiveLinkSubject::ETimeSource::NotSet;
73 Объявляет — int32 NumDropped = 0;
75 Цикл с условием — while (true)
77   Если (*bAbort)
79     Переходит к метке — goto done;
82   Если (bIsFirstVideoFrame && FPlatformTime::Seconds() > Start + SampleTimeout)
84     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::VideoTimeout)
85     Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Timeout sampling video"))
86     Переходит к метке — goto done;
89   Объявляет — DWORD StreamIndex, Flags;
90   Объявляет — LONGLONG TimeStamp;
92   Записывает в Result значение Impl->Reader->ReadSample(MF_SOURCE_READER_FIRST_VIDEO_STREAM, 0, &StreamIndex, &Flags, &TimeStamp, &VideoSample)
93   Если (FAILED(Result))
95     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToGetVideoSample)
96     Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to get video sample"))
97     Переходит к метке — goto done;
100   Если (VideoSample)
102     Вызывает FMetaHumanLocalLiveLinkSubject::GetSampleTime(FrameRate, ImageSampleTime, ImageSampleTimeSource)
104     Выходит из ближайшего цикла или switch — break;
107   Вызывает FPlatformProcess::Sleep(SampleWaitTime)
110 Записывает в bIsFirstVideoFrame значение false
112 Записывает в Result значение VideoSample->ConvertToContiguousBuffer(&Buffer)
113 Если (FAILED(Result))
115   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToGetVideoSampleBuffer)
116   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to get video sample buffer"))
117   Переходит к метке — goto done;
120 Записывает в Result значение Buffer->GetCurrentLength(&Length)
121 Если (FAILED(Result))
123   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToGetVideoSampleLength)
124   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to get video sample length"))
125   Переходит к метке — goto done;
128 Записывает в Result значение Buffer->Lock(&Data, nullptr, &Length)
129 Если (FAILED(Result))
131   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToGetVideoSampleData)
132   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to get video sample buffer data"))
133   Переходит к метке — goto done;
137 Если (Format == EMediaTextureSampleFormat::CharNV12)
139   Записывает в Stride значение Width
141 Иначе
141   Если (Format == EMediaTextureSampleFormat::CharYUY2 || Format == EMediaTextureSampleFormat::CharUYVY)
143     Записывает в Stride значение Width * 2
145   Иначе
145     Если (Format == EMediaTextureSampleFormat::CharBGRA)
147       Записывает в Stride значение Width * 4
149     Иначе
151       Вызывает check(false)
154 Вызывает ConvertSample(FIntPoint(Width, Height), Stride, Format, Data, Image)
156 Записывает в Result значение Buffer->Unlock()
157 Если (FAILED(Result))
159   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToReleaseVideoSampleData)
160   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to release video sample buffer data"))
161   Переходит к метке — goto done;
164 Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[0], MoveTemp(Image))
165 Вызывает InPipelineData->SetData<FAudioDataType>(Pins[1], MoveTemp(Audio))
166 Вызывает InPipelineData->SetData<FQualifiedFrameTime>(Pins[2], ImageSampleTime)
167 Вызывает InPipelineData->SetData<FQualifiedFrameTime>(Pins[3], AudioSampleTime)
168 Вызывает InPipelineData->SetData<int32>(Pins[4], NumDropped)
169 Вызывает InPipelineData->SetData<int32>(Pins[5], static_cast<uint8>(ImageSampleTimeSource))
170 Вызывает InPipelineData->SetData<int32>(Pins[6], static_cast<uint8>(AudioSampleTimeSource))
172 Записывает в bOk значение true
174 Операция — done: SafeRelease(&Buffer);
177 Вызывает SafeRelease(&VideoSample)
179 Возвращает bOk
```

<a id="sym-505435"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Play

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFReaderNode.cpp, строка 182 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Play(const FString & InVideoURL,int32 InVideoTrack,int32 InVideoTrackFormat,const FString & InAudioURL,int32 InAudioTrack,int32 InAudioTrackFormat)
```

AST · строки 182–360

```
185 Объявляет — IMFAttributes* Config = nullptr;
186 Объявляет — IMFActivate** Devices = nullptr;
187 Объявляет — uint32 NumDevices = 0;
188 Объявляет — IMFMediaSource* Source = nullptr;
189 Объявляет — IMFPresentationDescriptor* PresentationDescriptor = nullptr;
190 Объявляет — IMFStreamDescriptor* StreamDescriptor = nullptr;
191 Объявляет — IMFMediaTypeHandler* MediaTypeHandler = nullptr;
192 Объявляет — IMFMediaType* MediaType = nullptr;
194 Объявляет — HRESULT Result;
196 Записывает в Impl->Reader значение nullptr
197 Записывает в Width значение 0
198 Записывает в Height значение 0
199 Записывает в Format значение EMediaTextureSampleFormat::Undefined
201 Записывает в Result значение MFStartup(MF_VERSION)
202 Если (FAILED(Result))
204   Переходит к метке — goto done;
207 Записывает в Result значение MFCreateAttributes(&Config, 1)
208 Если (FAILED(Result))
210   Переходит к метке — goto done;
216 Записывает в Result значение Config->SetGUID(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID)
217 Если (FAILED(Result))
219   Переходит к метке — goto done;
222 Записывает в Result значение MFEnumDeviceSources(Config, &Devices, &NumDevices)
223 Если (FAILED(Result))
225   Переходит к метке — goto done;
228 Цикл — for (uint32 Index = 0; Index < NumDevices; ++Index)
230   Объявляет — WCHAR* DeviceLink = nullptr;
231   Объявляет — uint32 DeviceLinkSize;
233   Записывает в Result значение Devices[Index]->GetAllocatedString(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK, &DeviceLink, &DeviceLinkSize)
234   Если (FAILED(Result))
236     Переходит к метке — goto done;
239   Объявляет — const FString DeviceUrl = FString("vidcap://") + DeviceLink;
240   Вызывает CoTaskMemFree(DeviceLink)
242   Если (InVideoURL == DeviceUrl)
244     Записывает в Result значение Devices[Index]->ActivateObject(IID_PPV_ARGS(&Source))
245     Если (FAILED(Result))
247       Переходит к метке — goto done;
250     Записывает в Result значение Source->CreatePresentationDescriptor(&PresentationDescriptor)
251     Если (FAILED(Result))
253       Переходит к метке — goto done;
256     Объявляет — DWORD StreamCount;
257     Записывает в Result значение PresentationDescriptor->GetStreamDescriptorCount(&StreamCount)
258     Если (FAILED(Result))
260       Переходит к метке — goto done;
264     Объявляет — BOOL bSelected;
265     Записывает в Result значение PresentationDescriptor->GetStreamDescriptorByIndex(StreamCount - 1 - InVideoTrack, &bSelected, &StreamDescriptor)
266     Если (FAILED(Result))
268       Переходит к метке — goto done;
271     Записывает в Result значение StreamDescriptor->GetMediaTypeHandler(&MediaTypeHandler)
272     Если (FAILED(Result))
274       Переходит к метке — goto done;
277     Записывает в Result значение MediaTypeHandler->GetMediaTypeByIndex(InVideoTrackFormat, &MediaType)
278     Если (FAILED(Result))
280       Переходит к метке — goto done;
283     Записывает в Result значение MFGetAttributeSize(MediaType, MF_MT_FRAME_SIZE, &Width, &Height)
284     Если (FAILED(Result))
286       Переходит к метке — goto done;
289     Объявляет — GUID Subtype = GUID_NULL;
290     Записывает в Result значение MediaType->GetGUID(MF_MT_SUBTYPE, &Subtype)
291     Если (FAILED(Result))
293       Переходит к метке — goto done;
296     Если (Subtype == MFVideoFormat_NV12)
298       Записывает в Format значение EMediaTextureSampleFormat::CharNV12
300     Иначе
300       Если (Subtype == MFVideoFormat_YUY2)
302         Записывает в Format значение EMediaTextureSampleFormat::CharYUY2
304       Иначе
304         Если (Subtype == MFVideoFormat_UYVY)
306           Записывает в Format значение EMediaTextureSampleFormat::CharUYVY
308         Иначе
310           Переходит к метке — goto done;
313     Объявляет — uint32 Numerator = 0;
314     Объявляет — uint32 Denominator = 0;
315     Записывает в Result значение MFGetAttributeRatio(MediaType, MF_MT_FRAME_RATE, &Numerator, &Denominator)
316     Если (FAILED(Result))
318       Переходит к метке — goto done;
321     Записывает в FrameRate значение FFrameRate(Numerator, Denominator)
323     Записывает в Result значение MFCreateSourceReaderFromMediaSource(Source, Config, &Impl->Reader)
324     Если (FAILED(Result))
326       Переходит к метке — goto done;
329     Записывает в Result значение Impl->Reader->SetCurrentMediaType(StreamCount - 1 - InVideoTrack, nullptr, MediaType)
330     Если (FAILED(Result))
332       Вызывает SafeRelease(&Impl->Reader)
333       Переходит к метке — goto done;
336     Записывает в bIsFirstVideoFrame значение true
338     Выходит из ближайшего цикла или switch — break;
342 Операция — done: SafeRelease(&Config);
346 Цикл — for (uint32 Index = 0; Index < NumDevices; ++Index)
348   Вызывает Devices[Index]->Release()
351 Вызывает CoTaskMemFree(Devices)
353 Вызывает SafeRelease(&Source)
354 Вызывает SafeRelease(&PresentationDescriptor)
355 Вызывает SafeRelease(&StreamDescriptor)
356 Вызывает SafeRelease(&MediaTypeHandler)
357 Вызывает SafeRelease(&MediaType)
359 Возвращает Impl->Reader != nullptr
```

<a id="sym-505436"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Close

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFReaderNode.cpp, строка 362 · function

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Close()
```

AST · строки 362–369

```
364 Вызывает SafeRelease(&Impl->Reader)
366 Вызывает MFShutdown()
368 Возвращает true
```

<a id="sym-505437"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::FMediaPlayerWMFReaderNode

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFReaderNode.h, строка 18 · prototype

```
UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::FMediaPlayerWMFReaderNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0506.md#sym-505432)

<a id="sym-505438"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFReaderNode.h, строка 20 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505433)

<a id="sym-505439"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Process

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFReaderNode.h, строка 21 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505434)

<a id="sym-505440"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Play

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFReaderNode.h, строка 23 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Play(const FString & InVideoURL,int32 InVideoTrack=-1,int32 InVideoTrackFormat=-1,const FString & InAudioURL="",int32 InAudioTrack=-1,int32 InAudioTrackFormat=-1)
```

[Разбор связанной реализации](symbols-0506.md#sym-505435)

<a id="sym-505441"></a>

## UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Close

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineMediaPlayerWMFReaderNode.h, строка 25 · prototype

```
bool UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode::Close()
```

[Разбор связанной реализации](symbols-0506.md#sym-505436)

<a id="sym-505442"></a>

## UE::MetaHuman::Pipeline::FVideoSourceNode::FVideoSourceNode

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineVideoSourceNode.cpp, строка 10 · function

```
UE::MetaHuman::Pipeline::FVideoSourceNode::FVideoSourceNode(const FString & InName)
```

AST · строки 10–17

```
10 Инициализирует — : FNode("VideoSource", InName)
12 Вызывает Pins.Add(FPin("UE Image Out", EPinDirection::Output, EPinType::UE_Image))
13 Вызывает Pins.Add(FPin("UE Image Sample Time Out", EPinDirection::Output, EPinType::QualifiedFrameTime))
14 Вызывает Pins.Add(FPin("Dropped Frame Count Out", EPinDirection::Output, EPinType::Int))
15 Вызывает Pins.Add(FPin("UE Image Sample Time Source Out", EPinDirection::Output, EPinType::Int))
16 Вызывает Pins.Add(FPin("Capture FPS", EPinDirection::Output, EPinType::Float))
```

<a id="sym-505443"></a>

## UE::MetaHuman::Pipeline::FVideoSourceNode::Process

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineVideoSourceNode.cpp, строка 19 · function

```
bool UE::MetaHuman::Pipeline::FVideoSourceNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 19–85

```
21 Объявляет — FUEImageDataType Image;
22 Объявляет — FQualifiedFrameTime ImageSampleTime;
23 Объявляет — FMetaHumanLocalLiveLinkSubject::ETimeSource ImageSampleTimeSource = FMetaHumanLocalLiveLinkSubject::ETimeSource::NotSet;
24 Объявляет — int32 NumDroppedFrames = 0;
25 Объявляет — float FPSCopy = -1;
27 Объявляет — int32 NumSamples = 0;
29 Цикл с условием — while (NumSamples == 0)
31   Если (*bAbort)
33     Возвращает false
37   Объявляет — FScopeLock Lock(&Mutex);
39   Записывает в NumSamples значение VideoSamples.Num()
40   Записывает в FPSCopy значение FPS
42   Если (!ErrorMessage.IsEmpty())
44     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::GeneralError)
45     Вызывает InPipelineData->SetErrorNodeMessage(ErrorMessage)
47     Возвращает false
51   Если (NumSamples == 0)
53     Вызывает FPlatformProcess::Sleep(0.001f)
57 Если (NumSamples == 0)
59   Возвращает false
61 Иначе
63   Объявляет — FScopeLock Lock(&Mutex);
65   Цикл — for (int32 Index = 0; Index < NumSamples; ++Index)
67     Обновляет NumDroppedFrames операцией += с VideoSamples[Index].NumDropped
69   Обновляет NumDroppedFrames операцией += с NumSamples - 1
71   Записывает в Image значение MoveTemp(VideoSamples[NumSamples - 1].Image)
72   Записывает в ImageSampleTime значение VideoSamples[NumSamples - 1].Time
73   Записывает в ImageSampleTimeSource значение VideoSamples[NumSamples - 1].TimeSource
75   Вызывает VideoSamples.Reset()
78 Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[0], MoveTemp(Image))
79 Вызывает InPipelineData->SetData<FQualifiedFrameTime>(Pins[1], ImageSampleTime)
80 Вызывает InPipelineData->SetData<int32>(Pins[2], NumDroppedFrames)
81 Вызывает InPipelineData->SetData<int32>(Pins[3], static_cast<uint8>(ImageSampleTimeSource))
82 Вызывает InPipelineData->SetData<float>(Pins[4], FPSCopy)
84 Возвращает true
```

<a id="sym-505444"></a>

## UE::MetaHuman::Pipeline::FVideoSourceNode::End

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineVideoSourceNode.cpp, строка 87 · function

```
bool UE::MetaHuman::Pipeline::FVideoSourceNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 87–95

```
89 Объявляет — FScopeLock Lock(&Mutex);
91 Вызывает VideoSamples.Reset()
92 Записывает в ErrorMessage значение ""
94 Возвращает true
```

<a id="sym-505445"></a>

## UE::MetaHuman::Pipeline::FVideoSourceNode::AddVideoSample

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineVideoSourceNode.cpp, строка 97 · function

```
void UE::MetaHuman::Pipeline::FVideoSourceNode::AddVideoSample(FVideoSample && InVideoSample)
```

AST · строки 97–117

```
99 Объявляет — double Now = FPlatformTime::Seconds();
101 Если (FPSCount == 0)
103   Записывает в FPSStart значение Now
106 Обновляет FPSCount операцией += с InVideoSample.NumDropped + 1
108 Объявляет — FScopeLock Lock(&Mutex);
110 Если (Now - FPSStart > 2)
112   Записывает в FPS значение (FPSCount - 1) / (Now - FPSStart)
113   Записывает в FPSCount значение 0
116 Вызывает VideoSamples.Add(MoveTemp(InVideoSample))
```

<a id="sym-505446"></a>

## UE::MetaHuman::Pipeline::FVideoSourceNode::SetError

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineVideoSourceNode.cpp, строка 119 · function

```
void UE::MetaHuman::Pipeline::FVideoSourceNode::SetError(const FString & InErrorMessage)
```

AST · строки 119–124

```
121 Объявляет — FScopeLock Lock(&Mutex);
123 Записывает в ErrorMessage значение InErrorMessage
```

<a id="sym-505447"></a>

## UE::MetaHuman::Pipeline::FVideoSourceNode::FVideoSourceNode

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineVideoSourceNode.h, строка 18 · prototype

```
UE::MetaHuman::Pipeline::FVideoSourceNode::FVideoSourceNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0506.md#sym-505442)

<a id="sym-505448"></a>

## UE::MetaHuman::Pipeline::FVideoSourceNode::Process

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineVideoSourceNode.h, строка 20 · prototype

```
bool UE::MetaHuman::Pipeline::FVideoSourceNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505443)

<a id="sym-505449"></a>

## UE::MetaHuman::Pipeline::FVideoSourceNode::End

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineVideoSourceNode.h, строка 21 · prototype

```
bool UE::MetaHuman::Pipeline::FVideoSourceNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505444)

<a id="sym-505450"></a>

## UE::MetaHuman::Pipeline::FVideoSourceNode::AddVideoSample

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineVideoSourceNode.h, строка 37 · prototype

```
void UE::MetaHuman::Pipeline::FVideoSourceNode::AddVideoSample(FVideoSample && InVideoSample)
```

[Разбор связанной реализации](symbols-0506.md#sym-505445)

<a id="sym-505451"></a>

## UE::MetaHuman::Pipeline::FVideoSourceNode::SetError

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanPipelineVideoSourceNode.h, строка 38 · prototype

```
void UE::MetaHuman::Pipeline::FVideoSourceNode::SetError(const FString & InErrorMessage)
```

[Разбор связанной реализации](symbols-0506.md#sym-505446)

<a id="sym-505452"></a>

## SMetaHumanStringCombo::Construct

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanStringCombo.cpp, строка 13 · function

```
void SMetaHumanStringCombo::Construct(const FArguments & InArgs,const TArray<FComboItemType> * InItemSource)
```

AST с фрагментами · строки 13–33

```
15 Записывает в OnItemSelected значение InArgs._OnItemSelected
17 Записывает в Combo значение SNew(SComboBox<FComboItemType>) .OptionsSource(InItemSource) .OnGenerateWidget(this, &SMetaHumanStringCombo::MakeWidgetForItem) .OnSelectionChanged(this, &SMetaHumanStringCombo::OnSelectionChanged) [ SNew(STextBlock) #if WITH_EDITOR .Font(IDetailLayoutBuilder::GetDetailFont()) #endif .Text(this, &SMetaHumanStringCombo::GetCurrentItemLabel) ]
29 Операция — ChildSlot [ Combo.ToSharedRef() ]
```

<a id="sym-505453"></a>

## SMetaHumanStringCombo::RefreshOptions

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanStringCombo.cpp, строка 35 · function

```
void SMetaHumanStringCombo::RefreshOptions()
```

AST · строки 35–39

```
37 Вызывает Combo->ClearSelection()
38 Вызывает Combo->RefreshOptions()
```

<a id="sym-505454"></a>

## SMetaHumanStringCombo::MakeWidgetForItem

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanStringCombo.cpp, строка 41 · function

```
TSharedRef<SWidget> SMetaHumanStringCombo::MakeWidgetForItem(FComboItemType InItem) const
```

AST · строки 41–44

```
43 Возвращает SNew(STextBlock).Text(FText::FromString(InItem->Key))
```

<a id="sym-505455"></a>

## SMetaHumanStringCombo::OnSelectionChanged

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanStringCombo.cpp, строка 46 · function

```
void SMetaHumanStringCombo::OnSelectionChanged(FComboItemType InItem,ESelectInfo::Type InSelectType)
```

AST · строки 46–51

```
48 Записывает в CurrentItem значение InItem
50 Вызывает OnItemSelected.ExecuteIfBound(InItem)
```

<a id="sym-505456"></a>

## SMetaHumanStringCombo::GetCurrentItemLabel

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanStringCombo.cpp, строка 53 · function

```
FText SMetaHumanStringCombo::GetCurrentItemLabel() const
```

AST · строки 53–56

```
55 Возвращает FText::FromString(CurrentItem.IsValid() ? CurrentItem->Key : TEXT(""))
```

<a id="sym-505457"></a>

## SMetaHumanStringCombo::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanStringCombo.h, строка 16 · prototype

```
SMetaHumanStringCombo::DECLARE_DELEGATE_OneParam(FOnItemSelected,FComboItemType InSelectedItem)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemSelected,FComboItemType InSelectedItem). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-505458"></a>

## SMetaHumanStringCombo::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanStringCombo.h, строка 18 · function

```
SMetaHumanStringCombo::SLATE_BEGIN_ARGS(SMetaHumanStringCombo)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-505459"></a>

## SMetaHumanStringCombo::SLATE_EVENT

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanStringCombo.h, строка 19 · prototype

```
SMetaHumanStringCombo::SLATE_EVENT(FOnItemSelected,OnItemSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-505460"></a>

## SMetaHumanStringCombo::RefreshOptions

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanStringCombo.h, строка 24 · prototype

```
void SMetaHumanStringCombo::RefreshOptions()
```

[Разбор связанной реализации](symbols-0506.md#sym-505453)

<a id="sym-505461"></a>

## SMetaHumanStringCombo::MakeWidgetForItem

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanStringCombo.h, строка 32 · prototype

```
TSharedRef<SWidget> SMetaHumanStringCombo::MakeWidgetForItem(FComboItemType InItem) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505454)

<a id="sym-505462"></a>

## SMetaHumanStringCombo::OnSelectionChanged

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanStringCombo.h, строка 34 · prototype

```
void SMetaHumanStringCombo::OnSelectionChanged(FComboItemType InItem,ESelectInfo::Type InSelectType)
```

[Разбор связанной реализации](symbols-0506.md#sym-505455)

<a id="sym-505463"></a>

## SMetaHumanStringCombo::GetCurrentItemLabel

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanStringCombo.h, строка 36 · prototype

```
FText SMetaHumanStringCombo::GetCurrentItemLabel() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505456)

<a id="sym-505464"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMetaHumanVideoBaseLiveLinkSourceProcessing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-505465"></a>

## FMetaHumanVideoBaseLiveLinkSubject::FMetaHumanVideoBaseLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 13 · function

```
FMetaHumanVideoBaseLiveLinkSubject::FMetaHumanVideoBaseLiveLinkSubject(ILiveLinkClient * InLiveLinkClient,const FGuid & InSourceGuid,const FName & InSubjectName,UMetaHumanVideoBaseLiveLinkSubjectSettings * InSettings)
```

AST · строки 13–52

```
13 Инициализирует — : FMetaHumanMediaSamplerLiveLinkSubject(InLiveLinkClient, InSourceGuid, InSubjectName, InSettings)
15 Записывает в VideoBaseLiveLinkSubjectSettings значение InSettings
17 Вызывает AnalyticsItems.Add(TEXT("DeviceType"), TEXT("Video"))
21 Записывает в VideoSource значение MakeShared<UE::MetaHuman::Pipeline::FVideoSourceNode>("MediaPlayer")
23 Записывает в Rotation значение MakeShared<UE::MetaHuman::Pipeline::FUEImageRotateNode>("Rotate")
25 Записывает в NeutralFrame значение MakeShared<UE::MetaHuman::Pipeline::FNeutralFrameNode>("NeutralFrame")
27 Записывает в RealtimeMonoSolver значение MakeShared<UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode>("RealtimeMonoSolver")
29 Вызывает RealtimeMonoSolver->SetModels(InSettings->MonocularAnimationPipelineModels)
30 Если (!RealtimeMonoSolver->LoadModels())
32   Вызывает UE_LOGF(LogMetaHumanVideoBaseLiveLinkSourceProcessing, Warning, "Failed to load realtime model")
35 Вызывает Pipeline.AddNode(VideoSource)
36 Вызывает Pipeline.AddNode(Rotation)
37 Вызывает Pipeline.AddNode(NeutralFrame)
38 Вызывает Pipeline.AddNode(RealtimeMonoSolver)
40 Вызывает Pipeline.MakeConnection(VideoSource, Rotation)
41 Вызывает Pipeline.MakeConnection(Rotation, NeutralFrame)
42 Вызывает Pipeline.MakeConnection(NeutralFrame, RealtimeMonoSolver)
44 Вызывает SetHeadOrientation(InSettings->bHeadOrientation)
45 Вызывает SetHeadTranslation(InSettings->bHeadTranslation)
46 Вызывает SetHeadStabilization(InSettings->bHeadStabilization)
47 Вызывает SetMonitorImage(InSettings->MonitorImage)
48 Вызывает SetRotation(InSettings->Rotation)
49 Вызывает SetFocalLength(InSettings->FocalLength)
51 Вызывает SolverStates.SetNumZeroed(StaticEnum<EHyprsenseRealtimeNodeState>()->NumEnums() - 1)
```

<a id="sym-505466"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 54 · function

```
void FMetaHumanVideoBaseLiveLinkSubject::SetHeadOrientation(bool bInHeadOrientation)
```

AST · строки 54–59

```
56 Записывает в bHeadOrientation значение bInHeadOrientation
58 Вызывает AnalyticsItems.Add(TEXT("HeadOrientation"), LexToString(bHeadOrientation))
```

<a id="sym-505467"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 61 · function

```
void FMetaHumanVideoBaseLiveLinkSubject::SetHeadTranslation(bool bInHeadTranslation)
```

AST · строки 61–66

```
63 Записывает в bHeadTranslation значение bInHeadTranslation
65 Вызывает AnalyticsItems.Add(TEXT("HeadTranslation"), LexToString(bHeadTranslation))
```

<a id="sym-505468"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetHeadStabilization

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 68 · function

```
void FMetaHumanVideoBaseLiveLinkSubject::SetHeadStabilization(bool bInHeadStabilization)
```

AST · строки 68–73

```
70 Вызывает RealtimeMonoSolver->SetHeadStabilization(bInHeadStabilization)
72 Вызывает AnalyticsItems.Add(TEXT("HeadStabilization"), LexToString(bInHeadStabilization))
```

<a id="sym-505469"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetMonitorImage

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 75 · function

```
void FMetaHumanVideoBaseLiveLinkSubject::SetMonitorImage(EHyprsenseRealtimeNodeDebugImage InMonitorImage)
```

AST · строки 75–86

```
77 Если (!MonitorImageHistory.IsEmpty())
79   Обновляет MonitorImageHistory операцией += с ", "
81 Обновляет MonitorImageHistory операцией += с UEnum::GetDisplayValueAsText(InMonitorImage).ToString()
83 Вызывает AnalyticsItems.Add(TEXT("MonitorImage"), MonitorImageHistory)
85 Вызывает RealtimeMonoSolver->SetDebugImage(InMonitorImage)
```

<a id="sym-505470"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetRotation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 88 · function

```
void FMetaHumanVideoBaseLiveLinkSubject::SetRotation(EMetaHumanVideoRotation InRotation)
```

AST · строки 88–118

```
90 Вызывает AnalyticsItems.Add(TEXT("Rotation"), UEnum::GetDisplayValueAsText(InRotation).ToString())
92 Объявляет — float Angle = 0;
94 Выбор ветви — switch (InRotation)
96   Ветка EMetaHumanVideoRotation::Zero
97     Записывает в Angle значение 0
98     Выходит из ближайшего цикла или switch — break;
100   Ветка EMetaHumanVideoRotation::Ninety
101     Записывает в Angle значение 90
102     Выходит из ближайшего цикла или switch — break;
104   Ветка EMetaHumanVideoRotation::OneEighty
105     Записывает в Angle значение 180
106     Выходит из ближайшего цикла или switch — break;
108   Ветка EMetaHumanVideoRotation::TwoSeventy
109     Записывает в Angle значение 270
110     Выходит из ближайшего цикла или switch — break;
112   Ветка default
113     Вызывает UE_LOGF(LogMetaHumanVideoBaseLiveLinkSourceProcessing, Warning, "Unsupported rotation")
114     Выходит из ближайшего цикла или switch — break;
115 Операция — ;
117 Вызывает Rotation->SetAngle(Angle)
```

<a id="sym-505471"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetFocalLength

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 120 · function

```
void FMetaHumanVideoBaseLiveLinkSubject::SetFocalLength(float InFocalLength)
```

Передаёт управление RealtimeMonoSolver->SetFocalLength с аргументами InFocalLength. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает RealtimeMonoSolver->SetFocalLength(InFocalLength)
```

<a id="sym-505472"></a>

## FMetaHumanVideoBaseLiveLinkSubject::MarkNeutralFrame

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 125 · function

```
void FMetaHumanVideoBaseLiveLinkSubject::MarkNeutralFrame()
```

Выполняет присваивание NeutralFrame->bIsNeutralFrame из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в NeutralFrame->bIsNeutralFrame значение true
```

<a id="sym-505473"></a>

## FMetaHumanVideoBaseLiveLinkSubject::ExtractPipelineData

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 130 · function

```
void FMetaHumanVideoBaseLiveLinkSubject::ExtractPipelineData(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 130–171

```
132 Объявляет — int32 SolverState = InPipelineData->GetData<int32>(RealtimeMonoSolver->Name + TEXT(".State Out"));
133 Операция — SolverStates[SolverState]++
135 Записывает в Animation значение InPipelineData->MoveData<FFrameAnimationData>(RealtimeMonoSolver->Name + TEXT(".Animation Out"))
137 Записывает в bIsNeutralFrame значение InPipelineData->GetData<bool>(NeutralFrame->Name + TEXT(".Neutral Frame Out"))
138 Если (bIsNeutralFrame)
140   Если (InPipelineData->GetData<float>(RealtimeMonoSolver->Name + TEXT(".Confidence Out")) > 0.5)
142     Записывает в VideoBaseLiveLinkSubjectSettings->FocalLength значение InPipelineData->GetData<float>(RealtimeMonoSolver->Name + TEXT(".Focal Length Out"))
144   Иначе
146     Записывает в NeutralFrame->bIsNeutralFrame значение true
150 Записывает в HeadPoseMode значение EMetaHumanLiveLinkHeadPoseMode::None
152 Если (bHeadTranslation)
154   Обновляет HeadPoseMode операцией |= с EMetaHumanLiveLinkHeadPoseMode::CameraRelativeTranslation
157 Если (bHeadOrientation)
159   Обновляет HeadPoseMode операцией |= с EMetaHumanLiveLinkHeadPoseMode::Orientation
162 Записывает в HeadControlSwitch значение (bHeadOrientation || bHeadTranslation) ? 1 : 0
164 Записывает в SceneTime значение InPipelineData->GetData<FQualifiedFrameTime>(VideoSource->Name + TEXT(".UE Image Sample Time Out"))
167 Вызывает Timestamps.Reset()
168 Вызывает Timestamps.Add(TEXT("Sample Timestamp"), SceneTime.AsSeconds())
169 Вызывает Timestamps.Add(TEXT("Processing Start"), InPipelineData->GetMarkerEndTime(VideoSource->Name))
170 Вызывает Timestamps.Add(TEXT("Processing End"), FDateTime::Now().GetTimeOfDay().GetTotalSeconds())
```

<a id="sym-505474"></a>

## FMetaHumanVideoBaseLiveLinkSubject::FinalizeAnalyticsItems

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 173 · function

```
void FMetaHumanVideoBaseLiveLinkSubject::FinalizeAnalyticsItems()
```

AST · строки 173–194

```
175 Объявляет — FString SolverStateString;
177 Цикл — for (int32 Index = 0; Index < SolverStates.Num(); ++Index)
179   Если (Index != 0)
181     Обновляет SolverStateString операцией += с TEXT(", ")
184   Объявляет — EHyprsenseRealtimeNodeState SolverState = static_cast<EHyprsenseRealtimeNodeState>(Index);
185   Обновляет SolverStateString операцией += с FString::Printf(TEXT("%s = %i"), *UEnum::GetDisplayValueAsText(SolverState).ToString(), SolverStates[Index])
188 Вызывает AnalyticsItems.Add(TEXT("SolverStates"), SolverStateString)
190 Вызывает AnalyticsItems.Add(TEXT("FocalLength"), LexToString(VideoBaseLiveLinkSubjectSettings->FocalLength))
191 Вызывает AnalyticsItems.Add(TEXT("HasCalibrationNeutral"), LexToString(!VideoBaseLiveLinkSubjectSettings->NeutralFrame.IsEmpty()))
192 Вызывает AnalyticsItems.Add(TEXT("HasHeadTranslationNeutral"), LexToString(VideoBaseLiveLinkSubjectSettings->NeutralHeadTranslation.Length() > 0))
```

<a id="sym-505475"></a>

## FMetaHumanVideoBaseLiveLinkSubject::AddVideoSample

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 196 · function

```
void FMetaHumanVideoBaseLiveLinkSubject::AddVideoSample(FVideoSample && InVideoSample)
```

AST · строки 196–208

```
198 Объявляет — UE::MetaHuman::Pipeline::FVideoSourceNode::FVideoSample PipelineVideoSample;
200 Записывает в PipelineVideoSample.Image.Width значение InVideoSample.Width
201 Записывает в PipelineVideoSample.Image.Height значение InVideoSample.Height
202 Записывает в PipelineVideoSample.Image.Data значение MoveTemp(InVideoSample.Data)
203 Записывает в PipelineVideoSample.Time значение InVideoSample.Time
204 Записывает в PipelineVideoSample.TimeSource значение InVideoSample.TimeSource
205 Записывает в PipelineVideoSample.NumDropped значение InVideoSample.NumDropped
207 Вызывает VideoSource->AddVideoSample(MoveTemp(PipelineVideoSample))
```

<a id="sym-505476"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetError

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubject.cpp, строка 210 · function

```
void FMetaHumanVideoBaseLiveLinkSubject::SetError(const FString & InErrorMessage)
```

Передаёт управление VideoSource->SetError с аргументами InErrorMessage. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает VideoSource->SetError(InErrorMessage)
```

<a id="sym-505477"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::~SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 25 · function

```
SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::~SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget()
```

AST · строки 25–41

```
27 Если (EditorTimerHandle.IsValid())
29   Ветка препроцессора — #if WITH_EDITOR
30     Если (GEditor)
32       Вызывает GEditor->GetTimerManager()->ClearTimer(EditorTimerHandle)
37 Если (Settings)
39   Вызывает Settings->SetMonitoring(EMetaHumanLocalLiveLinkSubjectMonitoring::Advanced, false)
```

<a id="sym-505478"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 43 · function

```
void SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct(const FArguments & InArgs,UMetaHumanVideoBaseLiveLinkSubjectSettings * InSettings,bool bInAllowResize)
```

AST · строки 43–192

```
45 Записывает в Settings значение InSettings
47 Записывает в ImageViewer значение SNew(SMetaHumanImageViewer)
48 Вызывает ImageViewer->SetImage(&ImageViewerBrush)
49 Вызывает ImageViewer->SetNonConstBrush(&ImageViewerBrush)
50 Вызывает ImageViewerBrush.SetUVRegion(FBox2f{ FVector2f{ 0.0f, 0.0f }, FVector2f{ 1.0f, 1.0f } })
51 Вызывает ImageViewer->OnViewChanged.AddLambda([this](FBox2f InUV) // Lambda that reacts to inputs in the image viewer, used for zooming and panning { ImageViewerBrush.SetUVRegion(InUV); })
56 Вызывает ClearTexture()
58 Объявляет — TSharedPtr<SHorizontalBox> Box = SNew(SHorizontalBox);
60 Операция — Box->AddSlot() .FillWidth(1.0f) [ ImageViewer.ToSharedRef() ]
66 Если (bInAllowResize)
68   Объявляет — const FMargin ContentPadding = FMargin(0.0, 2.0);
69   Объявляет — const UMetaHumanVideoLiveLinkSettings* DefaultSettings = GetDefault<UMetaHumanVideoLiveLinkSettings>();
70   Объявляет — const FSlateColor ImageColour = FLinearColor(0.5, 0.5, 0.5);
72   Операция — Box->AddSlot() .AutoWidth() .Padding(5, 0, 5, 0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .ContentPadding(ContentPadding) .ToolTipText(LOCTEXT("IncreaseHeightTooltip", "Increase height of video monitor widget")) .OnClicked_Lambda([this]() { if (Settings) { Settings->MonitorImageSize.Y += 50; } return FReply::Handled(); }) .Content() [ SNew(SImage) .ColorAndOpacity(ImageColour) .Image(FMetaHumanLiveLinkSourceStyle::Get().GetBrush("IncreaseSize")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 5, 0, 0) [ SNew(SButton) .ContentPadding(ContentPadding) .ToolTipText(LOCTEXT("ResetHeightTooltip", "Reset height of video monitor widget")) .OnClicked_Lambda([this, DefaultSettings]() { if (Settings) { Settings->MonitorImageSize.Y = DefaultSettings->MonitorImageHeight; } return FReply::Handled(); }) .IsEnabled_Lambda([this, DefaultSettings]() { return Settings && Settings->MonitorImageSize.Y != DefaultSettings->MonitorImageHeight; }) .Content() [ SNew(SImage) .ColorAndOpacity(ImageColour) .Image(FMetaHumanLiveLinkSourceStyle::Get().GetBrush("RestoreSize")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 5, 0, 0) [ SNew(SButton) .ContentPadding(ContentPadding) .ToolTipText(LOCTEXT("DecreaseHeightTooltip", "Decrease height of video monitor widget")) .OnClicked_Lambda([this]() { if (Settings && Settings->MonitorImageSize.Y >= 200) { Settings->MonitorImageSize.Y -= 50; } return FReply::Handled(); }) .Content() [ SNew(SImage) .ColorAndOpacity(ImageColour) .Image(FMetaHumanLiveLinkSourceStyle::Get().GetBrush("DecreaseSize")) ] ] + SVerticalBox::Slot() .FillHeight(1) [ SNew(SSpacer) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .ContentPadding(ContentPadding) .ToolTipText(LOCTEXT("ResetViewTooltip", "Reset video monitor view")) .OnClicked_Lambda([this]() { ImageViewer->ResetView(); return FReply::Handled(); }) .Content() [ SNew(SImage) .ColorAndOpacity(ImageColour) .Image(FMetaHumanLiveLinkSourceStyle::Get().GetBrush("RestoreView")) ] ] ]
176 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0, 0, 0, 0) .FillHeight(1.0f) [ Box.ToSharedRef() ] ]
187 Если (Settings)
189   Вызывает Settings->UpdateDelegate.AddSP(this, &SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::OnUpdate)
190   Вызывает Settings->SetMonitoring(EMetaHumanLocalLiveLinkSubjectMonitoring::Advanced, true)
```

<a id="sym-505479"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct::__anon71399f620102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 52 · function

```
SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct::__anon71399f620102(FBox2f InUV)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [this]
53 Вызывает ImageViewerBrush.SetUVRegion(InUV)
```

<a id="sym-505480"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct::__anon71399f620202

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 84 · function

```
SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct::__anon71399f620202()
```

Лямбда AST · строки 84–91

```
83 Захват лямбды — [this]
85 Если (Settings)
87   Обновляет Settings->MonitorImageSize.Y операцией += с 50
90 Возвращает FReply::Handled()
```

<a id="sym-505481"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct::__anon71399f620302

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 107 · function

```
SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct::__anon71399f620302()
```

Лямбда AST · строки 107–114

```
106 Захват лямбды — [this, DefaultSettings]
108 Если (Settings)
110   Записывает в Settings->MonitorImageSize.Y значение DefaultSettings->MonitorImageHeight
113 Возвращает FReply::Handled()
```

<a id="sym-505482"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct::__anon71399f620402

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 116 · function

```
SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct::__anon71399f620402()
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [this, DefaultSettings]
117 Возвращает Settings && Settings->MonitorImageSize.Y != DefaultSettings->MonitorImageHeight
```

<a id="sym-505483"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct::__anon71399f620502

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 134 · function

```
SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct::__anon71399f620502()
```

Лямбда AST · строки 134–141

```
133 Захват лямбды — [this]
135 Если (Settings && Settings->MonitorImageSize.Y >= 200)
137   Обновляет Settings->MonitorImageSize.Y операцией -= с 50
140 Возвращает FReply::Handled()
```

<a id="sym-505484"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct::__anon71399f620602

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 162 · function

```
SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct::__anon71399f620602()
```

Лямбда AST · строки 162–165

```
161 Захват лямбды — [this]
163 Вызывает ImageViewer->ResetView()
164 Возвращает FReply::Handled()
```

<a id="sym-505485"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::ComputeDesiredSize

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 194 · function

```
FVector2D SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::ComputeDesiredSize(float InLayoutScaleMultiplier) const
```

AST · строки 194–197

```
196 Возвращает Settings ? Settings->MonitorImageSize : FVector2D(256, 256)
```

<a id="sym-505486"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::AddReferencedObjects

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 199 · function

```
void SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 199–203

```
201 Вызывает InCollector.AddReferencedObject(ImageTexture)
202 Вызывает InCollector.AddReferencedObject(Settings)
```

<a id="sym-505487"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::GetReferencerName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 205 · function

```
FString SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SMetaHumanVideoLiveLinkSubjectMonitorWidget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает TEXT("SMetaHumanVideoLiveLinkSubjectMonitorWidget")
```

<a id="sym-505488"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::OnUpdate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 210 · function

```
void SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::OnUpdate(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 210–226

```
212 Вызывает check(IsInGameThread())
214 Объявляет — const UE::MetaHuman::Pipeline::EPipelineExitStatus ExitStatus = InPipelineData->GetExitStatus();
215 Если (ExitStatus != UE::MetaHuman::Pipeline::EPipelineExitStatus::Unknown)
217   Вызывает ClearTexture()
219 Иначе
221   Объявляет — const FString ImagePin = TEXT("RealtimeMonoSolver.Debug UE Image Out");
223   Объявляет — const UE::MetaHuman::Pipeline::FUEImageDataType& Image = InPipelineData->GetData<UE::MetaHuman::Pipeline::FUEImageDataType>(ImagePin);
224   Вызывает FillTexture(Image)
```

<a id="sym-505489"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::FillTexture

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 228 · function

```
void SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::FillTexture(const UE::MetaHuman::Pipeline::FUEImageDataType & InImage)
```

AST с фрагментами · строки 228–267

```
230 Если (InImage.Width > 0 && InImage.Height > 0)
232   Если (!EditorTimerHandle.IsValid())
234     Ветка препроцессора — #if WITH_EDITOR
235       Записывает в EditorTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick([this, InImage]() { #endif check(IsInGameThread()); if (!ImageTexture || ImageTexture->GetSizeX() != InImage.Width || ImageTexture->GetSizeY() != InImage.Height) { ImageTexture = UTexture2D::CreateTransient(InImage.Width, InImage.Height); ImageViewerBrush.SetResourceObject(ImageTexture); ImageViewerBrush.SetImageSize(FVector2f(ImageTexture->GetSizeX(), ImageTexture->GetSizeY())); ImageViewer->ResetView(); } FTexture2DMipMap& Mip0 = ImageTexture->GetPlatformData()->Mips[0]; if (FColor* TextureData = (FColor*)Mip0.BulkData.Lock(LOCK_READ_WRITE)) { FMemory::Memcpy(TextureData, InImage.Data.GetData(), InImage.Width * InImage.Height * 4); } Mip0.BulkData.Unlock(); ImageTexture->UpdateResource(); EditorTimerHandle.Invalidate(); #if WITH_EDITOR })
263 Иначе
265   Вызывает ClearTexture()
```

<a id="sym-505490"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::FillTexture::__anon71399f620702

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 236 · function

```
SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::FillTexture::__anon71399f620702()
```

Лямбда AST с фрагментами · строки 236–259

```
235 Захват лямбды — [this, InImage]
237 Операция — #endif
238 Вызывает check(IsInGameThread())
240 Если (!ImageTexture || ImageTexture->GetSizeX() != InImage.Width || ImageTexture->GetSizeY() != InImage.Height)
242   Записывает в ImageTexture значение UTexture2D::CreateTransient(InImage.Width, InImage.Height)
243   Вызывает ImageViewerBrush.SetResourceObject(ImageTexture)
244   Вызывает ImageViewerBrush.SetImageSize(FVector2f(ImageTexture->GetSizeX(), ImageTexture->GetSizeY()))
245   Вызывает ImageViewer->ResetView()
248 Объявляет — FTexture2DMipMap& Mip0 = ImageTexture->GetPlatformData()->Mips[0];
249 Если (FColor* TextureData = (FColor*)Mip0.BulkData.Lock(LOCK_READ_WRITE))
251   Вызывает FMemory::Memcpy(TextureData, InImage.Data.GetData(), InImage.Width * InImage.Height * 4)
254 Вызывает Mip0.BulkData.Unlock()
255 Вызывает ImageTexture->UpdateResource()
257 Вызывает EditorTimerHandle.Invalidate()
258 Ветка препроцессора — #if WITH_EDITOR
```

<a id="sym-505491"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::ClearTexture

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 269 · function

```
void SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::ClearTexture()
```

AST · строки 269–278

```
271 Объявляет — UE::MetaHuman::Pipeline::FUEImageDataType Image;
273 Записывает в Image.Width значение 256
274 Записывает в Image.Height значение 256
275 Вызывает Image.Data.SetNumZeroed(Image.Width * Image.Height * 4)
277 Вызывает FillTexture(Image)
```

<a id="sym-505492"></a>

## UMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::SetSubjectSettings

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 282 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::SetSubjectSettings(UMetaHumanVideoBaseLiveLinkSubjectSettings * InSettings)
```

Выполняет присваивание Settings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–285

```
284 Записывает в Settings значение InSettings
```

<a id="sym-505493"></a>

## UMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::RebuildWidget

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 287 · function

```
TSharedRef<SWidget> UMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::RebuildWidget()
```

AST · строки 287–292

```
289 Записывает в Widget значение SNew(SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget, Settings, false /* bAllowResize, doesnt really work in UMG */)
291 Возвращает Widget.ToSharedRef()
```

<a id="sym-505494"></a>

## UMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::ReleaseSlateResources

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.cpp, строка 294 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::ReleaseSlateResources(bool)
```

Передаёт управление Widget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает Widget.Reset()
```

<a id="sym-505495"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::UMetaHumanVideoBaseLiveLinkSubjectSettings

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 10 · function

```
UMetaHumanVideoBaseLiveLinkSubjectSettings::UMetaHumanVideoBaseLiveLinkSubjectSettings()
```

AST · строки 10–24

```
12 Объявляет — const UMetaHumanVideoLiveLinkSettings* DefaultSettings = GetDefault<UMetaHumanVideoLiveLinkSettings>();
14 Записывает в bHeadOrientation значение DefaultSettings->bHeadOrientation
15 Записывает в bHeadTranslation значение DefaultSettings->bHeadTranslation
16 Записывает в MonitorImage значение DefaultSettings->MonitorImage
23 Записывает в MonitorImageSize значение FVector2D(1, DefaultSettings->MonitorImageHeight)
```

<a id="sym-505496"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 27 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 27–64

```
29 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
31 Если (FProperty* Property = InPropertyChangedEvent.Property)
33   Объявляет — const FName PropertyName = *Property->GetName();
35   Объявляет — const bool bHeadOrientationChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bHeadOrientation);
36   Объявляет — const bool bHeadTranslationChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bHeadTranslation);
37   Объявляет — const bool bHeadStabilizationChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bHeadStabilization);
38   Объявляет — const bool bMonitorImageChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, MonitorImage);
39   Объявляет — const bool bRotationChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Rotation);
41   Объявляет — FMetaHumanVideoBaseLiveLinkSubject* VideoSubject = (FMetaHumanVideoBaseLiveLinkSubject*) Subject;
43   Если (bHeadOrientationChanged)
45     Вызывает VideoSubject->SetHeadOrientation(bHeadOrientation)
47   Иначе
47     Если (bHeadTranslationChanged)
49       Вызывает VideoSubject->SetHeadTranslation(bHeadTranslation)
51     Иначе
51       Если (bHeadStabilizationChanged)
53         Вызывает VideoSubject->SetHeadStabilization(bHeadStabilization)
55       Иначе
55         Если (bMonitorImageChanged)
57           Вызывает VideoSubject->SetMonitorImage(MonitorImage)
59         Иначе
59           Если (bRotationChanged)
61             Вызывает VideoSubject->SetRotation(Rotation)
```

<a id="sym-505497"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::CaptureNeutralHeadPose

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 67 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::CaptureNeutralHeadPose()
```

AST · строки 67–73

```
69 Объявляет — FMetaHumanVideoBaseLiveLinkSubject* VideoSubject = (FMetaHumanVideoBaseLiveLinkSubject*) Subject;
70 Вызывает VideoSubject->MarkNeutralFrame()
72 Вызывает Super::CaptureNeutralHeadPose()
```

<a id="sym-505498"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::SetHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 75 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::SetHeadOrientation(bool bInHeadOrientation)
```

AST · строки 75–81

```
77 Записывает в bHeadOrientation значение bInHeadOrientation
79 Объявляет — FMetaHumanVideoBaseLiveLinkSubject* VideoSubject = (FMetaHumanVideoBaseLiveLinkSubject*) Subject;
80 Вызывает VideoSubject->SetHeadOrientation(bHeadOrientation)
```

<a id="sym-505499"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::GetHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 83 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::GetHeadOrientation(bool & bOutHeadOrientation) const
```

Выполняет присваивание bOutHeadOrientation из bHeadOrientation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в bOutHeadOrientation значение bHeadOrientation
```

<a id="sym-505500"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::SetHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 88 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::SetHeadTranslation(bool bInHeadTranslation)
```

AST · строки 88–94

```
90 Записывает в bHeadTranslation значение bInHeadTranslation
92 Объявляет — FMetaHumanVideoBaseLiveLinkSubject* VideoSubject = (FMetaHumanVideoBaseLiveLinkSubject*) Subject;
93 Вызывает VideoSubject->SetHeadTranslation(bHeadTranslation)
```

<a id="sym-505501"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::GetHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 96 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::GetHeadTranslation(bool & bOutHeadTranslation) const
```

Выполняет присваивание bOutHeadTranslation из bHeadTranslation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в bOutHeadTranslation значение bHeadTranslation
```

<a id="sym-505502"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::SetHeadStabilization

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 101 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::SetHeadStabilization(bool bInHeadStabilization)
```

AST · строки 101–107

```
103 Записывает в bHeadStabilization значение bInHeadStabilization
105 Объявляет — FMetaHumanVideoBaseLiveLinkSubject* VideoSubject = (FMetaHumanVideoBaseLiveLinkSubject*) Subject;
106 Вызывает VideoSubject->SetHeadStabilization(bHeadStabilization)
```

<a id="sym-505503"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::GetHeadStabilization

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 109 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::GetHeadStabilization(bool & bOutHeadStabilization) const
```

Выполняет присваивание bOutHeadStabilization из bHeadStabilization. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в bOutHeadStabilization значение bHeadStabilization
```

<a id="sym-505504"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::SetMonitorImage

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 114 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::SetMonitorImage(EHyprsenseRealtimeNodeDebugImage InMonitorImage)
```

AST · строки 114–120

```
116 Записывает в MonitorImage значение InMonitorImage
118 Объявляет — FMetaHumanVideoBaseLiveLinkSubject* VideoSubject = (FMetaHumanVideoBaseLiveLinkSubject*) Subject;
119 Вызывает VideoSubject->SetMonitorImage(MonitorImage)
```

<a id="sym-505505"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::GetMonitorImage

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 122 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::GetMonitorImage(EHyprsenseRealtimeNodeDebugImage & OutMonitorImage) const
```

Выполняет присваивание OutMonitorImage из MonitorImage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–125

```
124 Записывает в OutMonitorImage значение MonitorImage
```

<a id="sym-505506"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::SetRotation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 127 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::SetRotation(EMetaHumanVideoRotation InRotation)
```

AST · строки 127–133

```
129 Записывает в Rotation значение InRotation
131 Объявляет — FMetaHumanVideoBaseLiveLinkSubject* VideoSubject = (FMetaHumanVideoBaseLiveLinkSubject*) Subject;
132 Вызывает VideoSubject->SetRotation(Rotation)
```

<a id="sym-505507"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::GetRotation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 135 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::GetRotation(EMetaHumanVideoRotation & OutRotation) const
```

Выполняет присваивание OutRotation из Rotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в OutRotation значение Rotation
```

<a id="sym-505508"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::OnUpdate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoBaseLiveLinkSubjectSettings.cpp, строка 140 · function

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::OnUpdate(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 140–236

```
142 Вызывает check(IsInGameThread())
144 Вызывает Super::OnUpdate(InPipelineData)
146 Если (Monitoring[EMetaHumanLocalLiveLinkSubjectMonitoring::Basic] > 0)
148   Объявляет — const UE::MetaHuman::Pipeline::EPipelineExitStatus ExitStatus = InPipelineData->GetExitStatus();
149   Если (ExitStatus == UE::MetaHuman::Pipeline::EPipelineExitStatus::Unknown)
151     Объявляет — const FString ConfidencePin = TEXT("RealtimeMonoSolver.Confidence Out");
152     Объявляет — const FString StatePin = TEXT("RealtimeMonoSolver.State Out");
153     Объявляет — const FString DroppedFramePin = TEXT("MediaPlayer.Dropped Frame Count Out");
154     Объявляет — const FString ResPin = TEXT("Rotate.UE Image Out");
155     Объявляет — const FString ImageSampleTimePin = TEXT("MediaPlayer.UE Image Sample Time Out");
157     Объявляет — EHyprsenseRealtimeNodeState PipelineState = static_cast<EHyprsenseRealtimeNodeState>(InPipelineData->GetData<int32>(StatePin));
158     Выбор ветви — switch (PipelineState)
160       Ветка EHyprsenseRealtimeNodeState::OK
161         Записывает в StateEnum значение EMetaHumanLocalLiveLinkSubjectState::OK
162         Записывает в State значение "OK"
163         Записывает в StateLED значение FColor::Green
164         Выходит из ближайшего цикла или switch — break;
166       Ветка EHyprsenseRealtimeNodeState::NoFace
167         Записывает в StateEnum значение EMetaHumanLocalLiveLinkSubjectState::DeviceSpecific
168         Записывает в VideoStateEnum значение EMetaHumanVideoBaseLiveLinkSubjectState::NoFaceDetected
169         Записывает в State значение "No face detected"
170         Записывает в StateLED значение FColor::Orange
171         Выходит из ближайшего цикла или switch — break;
173       Ветка EHyprsenseRealtimeNodeState::SubjectTooFar
174         Записывает в StateEnum значение EMetaHumanLocalLiveLinkSubjectState::DeviceSpecific
175         Записывает в VideoStateEnum значение EMetaHumanVideoBaseLiveLinkSubjectState::SubjectTooFar
176         Записывает в State значение "Subject too far from camera"
177         Записывает в StateLED значение FColor::Yellow
178         Выходит из ближайшего цикла или switch — break;
180       Ветка default
181         Записывает в StateEnum значение EMetaHumanLocalLiveLinkSubjectState::Unknown
182         Записывает в State значение "Unknown"
183         Записывает в StateLED значение FColor::Red
184         Выходит из ближайшего цикла или switch — break;
187     Записывает в ConfidenceValue значение InPipelineData->GetData<float>(ConfidencePin)
188     Записывает в Confidence значение FString::Printf(TEXT("%.1f"), ConfidenceValue)
190     Объявляет — const UE::MetaHuman::Pipeline::FUEImageDataType& Res = InPipelineData->GetData<UE::MetaHuman::Pipeline::FUEImageDataType>(ResPin);
191     Если (Res.Width > 0 && Res.Height > 0)
193       Записывает в Resolution значение FString::Printf(TEXT("%i x %i"), Res.Width, Res.Height)
194       Записывает в ImageResolution значение FIntPoint(Res.Width, Res.Height)
196     Иначе
198       Записывает в Resolution значение TEXT("Unknown")
199       Записывает в ImageResolution значение FIntPoint(-1, -1)
202     Объявляет — double Now = FPlatformTime::Seconds();
204     Если (DroppedCount == -1)
206       Записывает в DroppedStart значение Now
207       Записывает в DroppedCount значение 0
210     Обновляет DroppedCount операцией += с InPipelineData->GetData<int32>(DroppedFramePin)
212     Если (Now - DroppedStart > 2)
214       Записывает в Dropped значение DroppedCount
215       Записывает в DroppedCount значение -1
218     Если (Dropped == -1)
220       Записывает в Dropping значение TEXT("Calculating...")
222     Иначе
222       Если (Dropped == 0)
224         Записывает в Dropping значение TEXT("No")
226       Иначе
228         Записывает в Dropping значение FString::Printf(TEXT("Yes (%i frame%s)"), Dropped, Dropped == 1 ? TEXT("") : TEXT("s"))
231     Объявляет — FTimecode PipelineTimecode = InPipelineData->GetData<FQualifiedFrameTime>(ImageSampleTimePin).ToTimecode();
232     Записывает в PipelineTimecode.Subframe значение 0
233     Записывает в Timecode значение PipelineTimecode.ToString()
```

<a id="sym-505509"></a>

## FMetaHumanVideoLiveLinkSource::GetSourceType

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSource.cpp, строка 14 · function

```
FText FMetaHumanVideoLiveLinkSource::GetSourceType() const
```

AST · строки 14–17

```
16 Возвращает FMetaHumanVideoLiveLinkSource::SourceType
```

<a id="sym-505510"></a>

## FMetaHumanVideoLiveLinkSource::GetSettingsClass

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSource.cpp, строка 19 · function

```
TSubclassOf<ULiveLinkSourceSettings> FMetaHumanVideoLiveLinkSource::GetSettingsClass() const
```

Возвращает результат UMetaHumanVideoLiveLinkSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает UMetaHumanVideoLiveLinkSourceSettings::StaticClass()
```

<a id="sym-505511"></a>

## FMetaHumanVideoLiveLinkSource::CreateSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSource.cpp, строка 24 · function

```
TSharedPtr<FMetaHumanLocalLiveLinkSubject> FMetaHumanVideoLiveLinkSource::CreateSubject(const FName & InSubjectName,UMetaHumanLocalLiveLinkSubjectSettings * InSettings)
```

AST · строки 24–27

```
26 Возвращает MakeShared<FMetaHumanVideoLiveLinkSubject>(LiveLinkClient, SourceGuid, InSubjectName, Cast<UMetaHumanVideoLiveLinkSubjectSettings>(InSettings))
```

<a id="sym-505512"></a>

## FMetaHumanVideoLiveLinkSource::GetSourceType

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSource.h, строка 15 · prototype

```
FText FMetaHumanVideoLiveLinkSource::GetSourceType() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505509)

<a id="sym-505513"></a>

## FMetaHumanVideoLiveLinkSource::GetSettingsClass

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSource.h, строка 16 · prototype

```
TSubclassOf<ULiveLinkSourceSettings> FMetaHumanVideoLiveLinkSource::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505510)

<a id="sym-505514"></a>

## FMetaHumanVideoLiveLinkSource::CreateSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSource.h, строка 20 · prototype

```
TSharedPtr<FMetaHumanLocalLiveLinkSubject> FMetaHumanVideoLiveLinkSource::CreateSubject(const FName & InSubjectName,UMetaHumanLocalLiveLinkSubjectSettings * InSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505511)

<a id="sym-505515"></a>

## UMetaHumanVideoLiveLinkSourceFactory::GetSourceDisplayName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSourceFactory.cpp, строка 10 · function

```
FText UMetaHumanVideoLiveLinkSourceFactory::GetSourceDisplayName() const
```

AST · строки 10–13

```
12 Возвращает LOCTEXT("SourceDisplayName", "MetaHuman (Video)")
```

<a id="sym-505516"></a>

## UMetaHumanVideoLiveLinkSourceFactory::GetSourceTooltip

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSourceFactory.cpp, строка 15 · function

```
FText UMetaHumanVideoLiveLinkSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "SourceTooltip", "MetaHuman facial animation from a local video source, eg webcam, movie file.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("SourceTooltip", "MetaHuman facial animation from a local video source, eg webcam, movie file.")
```

<a id="sym-505517"></a>

## UMetaHumanVideoLiveLinkSourceFactory::CreateSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSourceFactory.cpp, строка 20 · function

```
TSharedPtr<ILiveLinkSource> UMetaHumanVideoLiveLinkSourceFactory::CreateSource(const FString & InConnectionString) const
```

AST · строки 20–23

```
22 Возвращает MakeShared<FMetaHumanVideoLiveLinkSource>()
```

<a id="sym-505518"></a>

## UMetaHumanVideoLiveLinkSourceFactory::GetSourceDisplayName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSourceFactory.h, строка 19 · prototype

```
FText UMetaHumanVideoLiveLinkSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505515)

<a id="sym-505519"></a>

## UMetaHumanVideoLiveLinkSourceFactory::GetSourceTooltip

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSourceFactory.h, строка 20 · prototype

```
FText UMetaHumanVideoLiveLinkSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505516)

<a id="sym-505520"></a>

## UMetaHumanVideoLiveLinkSourceFactory::GetMenuType

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSourceFactory.h, строка 21 · function

```
EMenuType UMetaHumanVideoLiveLinkSourceFactory::GetMenuType() const
```

AST · строки 21–21

```
21 Возвращает EMenuType::MenuEntry
```

<a id="sym-505521"></a>

## UMetaHumanVideoLiveLinkSourceFactory::CreateSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSourceFactory.h, строка 22 · prototype

```
TSharedPtr<ILiveLinkSource> UMetaHumanVideoLiveLinkSourceFactory::CreateSource(const FString & InConnectionString) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505517)

<a id="sym-505522"></a>

## FMetaHumanVideoLiveLinkSubject::FMetaHumanVideoLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSubject.cpp, строка 26 · function

```
FMetaHumanVideoLiveLinkSubject::FMetaHumanVideoLiveLinkSubject(ILiveLinkClient * InLiveLinkClient,const FGuid & InSourceGuid,const FName & InSubjectName,UMetaHumanVideoLiveLinkSubjectSettings * InSettings)
```

AST с фрагментами · строки 26–91

```
26 Инициализирует — : FMetaHumanVideoBaseLiveLinkSubject(InLiveLinkClient, InSourceGuid, InSubjectName, InSettings)
28 Вызывает AnalyticsItems.Add(TEXT("DeviceFormat"), InSettings->MediaSourceCreateParams.VideoTrackFormatName)
30 Если (InSettings->MediaSourceCreateParams.VideoURL.StartsWith(UE::MetaHuman::Pipeline::FMediaPlayerNode::BundleURL))
32   Вызывает AnalyticsItems.Add(TEXT("DeviceModel"), TEXT("MediaBundle"))
34   Записывает в MediaPlayer значение MakeShared<UE::MetaHuman::Pipeline::FMediaPlayerUENode>("MediaPlayerUE")
36 Иначе
36   Если (InSettings->MediaSourceCreateParams.VideoURL.StartsWith(UE::MetaHuman::Pipeline::FMediaPlayerNode::MediaSourceURL))
38     Вызывает AnalyticsItems.Add(TEXT("DeviceModel"), TEXT("MediaSource"))
40     Записывает в MediaPlayer значение MakeShared<UE::MetaHuman::Pipeline::FMediaPlayerUENode>("MediaPlayerUE")
42   Иначе
42     Если (InSettings->MediaSourceCreateParams.VideoURL.StartsWith(UE::MetaHuman::Pipeline::FMediaPlayerNode::MediaProfileURL))
44       Вызывает AnalyticsItems.Add(TEXT("DeviceModel"), TEXT("MediaProfile"))
46       Записывает в MediaPlayer значение MakeShared<UE::MetaHuman::Pipeline::FMediaPlayerUENode>("MediaPlayerUE")
48     Иначе
50       Вызывает AnalyticsItems.Add(TEXT("DeviceModel"), InSettings->MediaSourceCreateParams.VideoName)
52       Объявляет — const FString MediaPlayerType = CVarMetaHumanLiveLinkMediaPlayer.GetValueOnAnyThread();
54       Если (MediaPlayerType == "UE")
56         Записывает в MediaPlayer значение MakeShared<UE::MetaHuman::Pipeline::FMediaPlayerUENode>("MediaPlayerUE")
58       Ветка препроцессора — #if PLATFORM_WINDOWS
59         Объявляет — else if (MediaPlayerType == "WMF")
61         Записывает в MediaPlayer значение MakeShared<UE::MetaHuman::Pipeline::FMediaPlayerWMFNode>("MediaPlayerWMF")
63         Объявляет — else if (MediaPlayerType == "WMFReader")
65         Записывает в MediaPlayer значение MakeShared<UE::MetaHuman::Pipeline::FMediaPlayerWMFReaderNode>("MediaPlayerWMFReader")
68       Операция — else { UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "Unknown media player option: %ls", *MediaPlayerType)
72       Ветка препроцессора — #if PLATFORM_WINDOWS
73         Записывает в MediaPlayer значение MakeShared<UE::MetaHuman::Pipeline::FMediaPlayerWMFNode>("MediaPlayerWMF")
74         Ветка препроцессора — #else
75           Записывает в MediaPlayer значение MakeShared<UE::MetaHuman::Pipeline::FMediaPlayerUENode>("MediaPlayerUE")
```

<a id="sym-505523"></a>

## FMetaHumanVideoLiveLinkSubject::~FMetaHumanVideoLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSubject.cpp, строка 93 · function

```
FMetaHumanVideoLiveLinkSubject::~FMetaHumanVideoLiveLinkSubject()
```

AST · строки 93–123

```
104 Если (IsInGameThread())
106   Если (!MediaPlayer->Close())
108     Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "Failed to close media player")
111 Иначе
113   Вызывает AsyncTask(ENamedThreads::GameThread, [MediaPlayer = this->MediaPlayer]() { if (!MediaPlayer->Close()) { UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "Failed to close media player"); } })
122 Вызывает MediaPlayer.Reset()
```

<a id="sym-505524"></a>

## FMetaHumanVideoLiveLinkSubject::~FMetaHumanVideoLiveLinkSubject::__anon7330bfdb0102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSubject.cpp, строка 114 · function

```
FMetaHumanVideoLiveLinkSubject::~FMetaHumanVideoLiveLinkSubject::__anon7330bfdb0102()
```

Лямбда AST · строки 114–119

```
113 Захват лямбды — [MediaPlayer = this->MediaPlayer]
115 Если (!MediaPlayer->Close())
117   Вызывает UE_LOGF(LogMetaHumanLocalLiveLinkSubject, Warning, "Failed to close media player")
```

<a id="sym-505525"></a>

## FMetaHumanVideoLiveLinkSubject::MediaSamplerMain

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSubject.cpp, строка 125 · function

```
void FMetaHumanVideoLiveLinkSubject::MediaSamplerMain()
```

AST · строки 125–169

```
127 Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> PipelineData;
129 Записывает в MediaPlayer->bAbort значение GetIsRunningPtr()
131 Записывает в PipelineData значение MakeShared<UE::MetaHuman::Pipeline::FPipelineData>()
132 Если (!MediaPlayer->Start(PipelineData))
134   Вызывает SetError(PipelineData->GetErrorNodeMessage())
135   Завершает вызов без значения
138 Объявляет — int32 Frame = 0;
140 Цикл с условием — while (IsRunning())
142   Записывает в PipelineData значение MakeShared<UE::MetaHuman::Pipeline::FPipelineData>()
143   Вызывает PipelineData->SetFrameNumber(Frame++)
144   Если (!MediaPlayer->Process(PipelineData))
146     Вызывает SetError(PipelineData->GetErrorNodeMessage())
147     Выходит из ближайшего цикла или switch — break;
150   Объявляет — UE::MetaHuman::Pipeline::FUEImageDataType Image = PipelineData->MoveData<UE::MetaHuman::Pipeline::FUEImageDataType>(MediaPlayer->Name + ".UE Image Out");
152   Объявляет — FVideoSample VideoSample;
153   Записывает в VideoSample.Width значение Image.Width
154   Записывает в VideoSample.Height значение Image.Height
155   Записывает в VideoSample.Data значение MoveTemp(Image.Data)
156   Записывает в VideoSample.Time значение PipelineData->GetData<FQualifiedFrameTime>(MediaPlayer->Name + TEXT(".UE Image Sample Time Out"))
157   Записывает в VideoSample.TimeSource значение static_cast<ETimeSource>(PipelineData->GetData<int32>(MediaPlayer->Name + TEXT(".UE Image Sample Time Source Out")))
158   Записывает в VideoSample.NumDropped значение PipelineData->GetData<int32>(MediaPlayer->Name + ".Dropped Frame Count Out")
160   Вызывает AddVideoSample(MoveTemp(VideoSample))
163 Записывает в PipelineData значение MakeShared<UE::MetaHuman::Pipeline::FPipelineData>()
164 Если (!MediaPlayer->End(PipelineData))
166   Вызывает SetError(PipelineData->GetErrorNodeMessage())
167   Завершает вызов без значения
```

<a id="sym-505526"></a>

## FMetaHumanVideoLiveLinkSubject::FMetaHumanVideoLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSubject.h, строка 15 · prototype

```
FMetaHumanVideoLiveLinkSubject::FMetaHumanVideoLiveLinkSubject(ILiveLinkClient * InLiveLinkClient,const FGuid & InSourceGuid,const FName & InSubjectName,UMetaHumanVideoLiveLinkSubjectSettings * InSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505522)

<a id="sym-505527"></a>

## FMetaHumanVideoLiveLinkSubject::~FMetaHumanVideoLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSubject.h, строка 16 · prototype

```
FMetaHumanVideoLiveLinkSubject::~FMetaHumanVideoLiveLinkSubject()
```

[Разбор связанной реализации](symbols-0506.md#sym-505523)

<a id="sym-505528"></a>

## FMetaHumanVideoLiveLinkSubject::MediaSamplerMain

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Private/MetaHumanVideoLiveLinkSubject.h, строка 20 · prototype

```
void FMetaHumanVideoLiveLinkSubject::MediaSamplerMain()
```

[Разбор связанной реализации](symbols-0506.md#sym-505525)

<a id="sym-505529"></a>

## FMetaHumanAudioBaseLiveLinkSubject::FMetaHumanAudioBaseLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubject.h, строка 20 · prototype

```
FMetaHumanAudioBaseLiveLinkSubject::FMetaHumanAudioBaseLiveLinkSubject(ILiveLinkClient * InLiveLinkClient,const FGuid & InSourceGuid,const FName & InSubjectName,UMetaHumanAudioBaseLiveLinkSubjectSettings * InSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505169)

<a id="sym-505530"></a>

## FMetaHumanAudioBaseLiveLinkSubject::SetMood

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubject.h, строка 22 · prototype

```
void FMetaHumanAudioBaseLiveLinkSubject::SetMood(const EAudioDrivenAnimationMood & InMood,float InMoodIntensity)
```

[Разбор связанной реализации](symbols-0506.md#sym-505173)

<a id="sym-505531"></a>

## FMetaHumanAudioBaseLiveLinkSubject::SetLookahead

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubject.h, строка 23 · prototype

```
void FMetaHumanAudioBaseLiveLinkSubject::SetLookahead(int32 InLookahead)
```

[Разбор связанной реализации](symbols-0506.md#sym-505174)

<a id="sym-505532"></a>

## FMetaHumanAudioBaseLiveLinkSubject::AddAudioSample

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubject.h, строка 39 · prototype

```
void FMetaHumanAudioBaseLiveLinkSubject::AddAudioSample(FAudioSample && InAudioSample)
```

[Разбор связанной реализации](symbols-0506.md#sym-505171)

<a id="sym-505533"></a>

## FMetaHumanAudioBaseLiveLinkSubject::SetError

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubject.h, строка 40 · prototype

```
void FMetaHumanAudioBaseLiveLinkSubject::SetError(const FString & InErrorMessage)
```

[Разбор связанной реализации](symbols-0506.md#sym-505172)

<a id="sym-505534"></a>

## FMetaHumanAudioBaseLiveLinkSubject::ExtractPipelineData

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubject.h, строка 42 · prototype

```
void FMetaHumanAudioBaseLiveLinkSubject::ExtractPipelineData(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505170)

<a id="sym-505535"></a>

## SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectMonitorWidget.h, строка 17 · function

```
SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::SLATE_BEGIN_ARGS(SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-505536"></a>

## SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectMonitorWidget.h, строка 18 · prototype

```
SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-505537"></a>

## SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::AddReferencedObjects

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectMonitorWidget.h, строка 23 · prototype

```
void SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0506.md#sym-505178)

Комментарий исходника

```
~Begin FGCObject interface
```

<a id="sym-505538"></a>

## SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::GetReferencerName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectMonitorWidget.h, строка 24 · prototype

```
FString SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505179)

<a id="sym-505539"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectSettings.h, строка 21 · prototype

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0506.md#sym-505180)

<a id="sym-505540"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::Setup

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectSettings.h, строка 25 · prototype

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::Setup()
```

[Разбор связанной реализации](symbols-0506.md#sym-505181)

<a id="sym-505541"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::SetMood

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectSettings.h, строка 35 · prototype

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::SetMood(EAudioDrivenAnimationMood InMood)
```

[Разбор связанной реализации](symbols-0506.md#sym-505184)

<a id="sym-505542"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::GetMood

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectSettings.h, строка 38 · prototype

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::GetMood(EAudioDrivenAnimationMood & OutMood) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505185)

<a id="sym-505543"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::SetMoodIntensity

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectSettings.h, строка 44 · prototype

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::SetMoodIntensity(float InMoodIntensity)
```

[Разбор связанной реализации](symbols-0506.md#sym-505182)

<a id="sym-505544"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::GetMoodIntensity

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectSettings.h, строка 47 · prototype

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::GetMoodIntensity(float & OutMoodIntensity) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505183)

<a id="sym-505545"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::SetLookahead

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectSettings.h, строка 54 · prototype

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::SetLookahead(int32 InLookahead)
```

[Разбор связанной реализации](symbols-0506.md#sym-505186)

<a id="sym-505546"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::GetLookahead

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectSettings.h, строка 57 · prototype

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::GetLookahead(int32 & OutLookahead) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505187)

<a id="sym-505547"></a>

## UMetaHumanAudioBaseLiveLinkSubjectSettings::OnUpdate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanAudioBaseLiveLinkSubjectSettings.h, строка 61 · prototype

```
void UMetaHumanAudioBaseLiveLinkSubjectSettings::OnUpdate(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505188)

<a id="sym-505548"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanLocalLiveLinkSource,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-505549"></a>

## FMetaHumanLocalLiveLinkSource::ReceiveClient

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 22 · prototype

```
void FMetaHumanLocalLiveLinkSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0506.md#sym-505211)

<a id="sym-505550"></a>

## FMetaHumanLocalLiveLinkSource::IsSourceStillValid

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 23 · prototype

```
bool FMetaHumanLocalLiveLinkSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505212)

<a id="sym-505551"></a>

## FMetaHumanLocalLiveLinkSource::RequestSourceShutdown

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 24 · prototype

```
bool FMetaHumanLocalLiveLinkSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0506.md#sym-505213)

<a id="sym-505552"></a>

## FMetaHumanLocalLiveLinkSource::GetSourceMachineName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 25 · prototype

```
FText FMetaHumanLocalLiveLinkSource::GetSourceMachineName() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505214)

<a id="sym-505553"></a>

## FMetaHumanLocalLiveLinkSource::GetSourceStatus

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 26 · prototype

```
FText FMetaHumanLocalLiveLinkSource::GetSourceStatus() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505215)

<a id="sym-505554"></a>

## FMetaHumanLocalLiveLinkSource::GetSettingsClass

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 27 · prototype

```
TSubclassOf<ULiveLinkSourceSettings> FMetaHumanLocalLiveLinkSource::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505216)

<a id="sym-505555"></a>

## FMetaHumanLocalLiveLinkSource::InitializeSettings

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 28 · prototype

```
void FMetaHumanLocalLiveLinkSource::InitializeSettings(ULiveLinkSourceSettings * InSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505217)

<a id="sym-505556"></a>

## FMetaHumanLocalLiveLinkSource::CreateSubjectSettings

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 33 · function

```
T * FMetaHumanLocalLiveLinkSource::CreateSubjectSettings()
```

AST · строки 33–39

```
35 Объявляет — T* SubjectSettings = NewObject<T>(GetTransientPackage());
36 Вызывает SubjectSettings->Setup()
38 Возвращает SubjectSettings
```

<a id="sym-505557"></a>

## FMetaHumanLocalLiveLinkSource::RequestSubjectCreation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 41 · prototype

```
FLiveLinkSubjectKey FMetaHumanLocalLiveLinkSource::RequestSubjectCreation(const FString & InSubjectName,UMetaHumanLocalLiveLinkSubjectSettings * InMetaHumanLocalLiveLinkSubjectSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505218)

<a id="sym-505558"></a>

## FMetaHumanLocalLiveLinkSource::GetSourceGuid

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 43 · prototype

```
const FGuid & FMetaHumanLocalLiveLinkSource::GetSourceGuid() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505219)

<a id="sym-505559"></a>

## FMetaHumanLocalLiveLinkSource::OnSourceCreated

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 53 · function

```
void FMetaHumanLocalLiveLinkSource::OnSourceCreated(bool bIsPreset)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-505560"></a>

## FMetaHumanLocalLiveLinkSource::CreateSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 55 · prototype

```
TSharedPtr<FMetaHumanLocalLiveLinkSubject> FMetaHumanLocalLiveLinkSource::CreateSubject(const FName & InSubjectName,UMetaHumanLocalLiveLinkSubjectSettings * InSettings)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-505561"></a>

## FMetaHumanLocalLiveLinkSource::SubjectAdded

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 59 · prototype

```
void FMetaHumanLocalLiveLinkSource::SubjectAdded(FLiveLinkSubjectKey InSubject)
```

[Разбор связанной реализации](symbols-0506.md#sym-505220)

<a id="sym-505562"></a>

## FMetaHumanLocalLiveLinkSource::SubjectRemoved

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSource.h, строка 60 · prototype

```
void FMetaHumanLocalLiveLinkSource::SubjectRemoved(FLiveLinkSubjectKey InSubject)
```

[Разбор связанной реализации](symbols-0506.md#sym-505221)

<a id="sym-505563"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevicesOfType

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 138 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevicesOfType(TArray<FMetaHumanLiveLinkVideoDevice> & VideoDevices,EMetaHumanLocalLiveLinkSourceDeviceType DeviceType)
```

[Разбор связанной реализации](symbols-0506.md#sym-505235)

<a id="sym-505564"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevices

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 141 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoDevices(TArray<FMetaHumanLiveLinkVideoDevice> & VideoDevices,bool IncludeMediaBundles=true)
```

[Разбор связанной реализации](symbols-0506.md#sym-505237)

<a id="sym-505565"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoTracks

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 144 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoTracks(const FMetaHumanLiveLinkVideoDevice & VideoDevice,TArray<FMetaHumanLiveLinkVideoTrack> & VideoTracks,bool & TimedOut,float Timeout=5)
```

[Разбор связанной реализации](symbols-0506.md#sym-505239)

<a id="sym-505566"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoFormats

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 147 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetVideoFormats(const FMetaHumanLiveLinkVideoTrack & VideoTrack,TArray<FMetaHumanLiveLinkVideoFormat> & VideoFormats,bool & TimedOut,bool FilterFormats=true,float Timeout=5)
```

[Разбор связанной реализации](symbols-0506.md#sym-505240)

<a id="sym-505567"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::CreateVideoSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 150 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::CreateVideoSource(FLiveLinkSourceHandle & VideoSource,bool & Succeeded)
```

[Разбор связанной реализации](symbols-0506.md#sym-505241)

<a id="sym-505568"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::CreateVideoSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 153 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::CreateVideoSubject(const FLiveLinkSourceHandle & VideoSource,const FMetaHumanLiveLinkVideoFormat & VideoFormat,const FString & SubjectName,FLiveLinkSubjectKey & VideoSubject,bool & Succeeded,float StartTimeout=5,float FormatWaitTime=0.1,float SampleTimeout=5,const FMonocularAnimationPipelineModels & MonocularAnimationPipelineModels=FMonocularAnimationPipelineModels ())
```

[Разбор связанной реализации](symbols-0506.md#sym-505242)

<a id="sym-505569"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevicesOfType

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 156 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevicesOfType(TArray<FMetaHumanLiveLinkAudioDevice> & AudioDevices,EMetaHumanLocalLiveLinkSourceDeviceType DeviceType)
```

[Разбор связанной реализации](symbols-0506.md#sym-505243)

<a id="sym-505570"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevices

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 159 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioDevices(TArray<FMetaHumanLiveLinkAudioDevice> & AudioDevices,bool IncludeMediaBundles=true)
```

[Разбор связанной реализации](symbols-0506.md#sym-505245)

<a id="sym-505571"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioTracks

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 162 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioTracks(const FMetaHumanLiveLinkAudioDevice & AudioDevice,TArray<FMetaHumanLiveLinkAudioTrack> & AudioTracks,bool & TimedOut,float Timeout=5)
```

[Разбор связанной реализации](symbols-0506.md#sym-505247)

<a id="sym-505572"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioFormats

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 165 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetAudioFormats(const FMetaHumanLiveLinkAudioTrack & AudioTrack,TArray<FMetaHumanLiveLinkAudioFormat> & AudioFormats,bool & TimedOut,float Timeout=5)
```

[Разбор связанной реализации](symbols-0506.md#sym-505248)

<a id="sym-505573"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::CreateAudioSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 168 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::CreateAudioSource(FLiveLinkSourceHandle & AudioSource,bool & Succeeded)
```

[Разбор связанной реализации](symbols-0506.md#sym-505249)

<a id="sym-505574"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::CreateAudioSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 171 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::CreateAudioSubject(const FLiveLinkSourceHandle & AudioSource,const FMetaHumanLiveLinkAudioFormat & AudioFormat,const FString & SubjectName,FLiveLinkSubjectKey & AudioSubject,bool & Succeeded,float StartTimeout=5,float FormatWaitTime=0.1,float SampleTimeout=5)
```

[Разбор связанной реализации](symbols-0506.md#sym-505250)

<a id="sym-505575"></a>

## UMetaHumanLocalLiveLinkSourceBlueprint::GetSubjectSettings

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceBlueprint.h, строка 174 · prototype

```
void UMetaHumanLocalLiveLinkSourceBlueprint::GetSubjectSettings(const FLiveLinkSubjectKey & Subject,UObject * & Settings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505251)

<a id="sym-505576"></a>

## UMetaHumanLocalLiveLinkSourceSettings::SetSource

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceSettings.h, строка 29 · prototype

```
void UMetaHumanLocalLiveLinkSourceSettings::SetSource(class FMetaHumanLocalLiveLinkSource * InSource)
```

[Разбор связанной реализации](symbols-0506.md#sym-505252)

<a id="sym-505577"></a>

## UMetaHumanLocalLiveLinkSourceSettings::RequestSubjectCreation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSourceSettings.h, строка 30 · prototype

```
FLiveLinkSubjectKey UMetaHumanLocalLiveLinkSourceSettings::RequestSubjectCreation(const FString & InSubjectName,class UMetaHumanLocalLiveLinkSubjectSettings * InMetaHumanLocalLiveLinkSubjectSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505253)

<a id="sym-505578"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanLocalLiveLinkSubject,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-505579"></a>

## FMetaHumanLocalLiveLinkSubject::FMetaHumanLocalLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 19 · prototype

```
FMetaHumanLocalLiveLinkSubject::FMetaHumanLocalLiveLinkSubject(ILiveLinkClient * InLiveLinkClient,const FGuid & InSourceGuid,const FName & InSubjectName,UMetaHumanLocalLiveLinkSubjectSettings * InSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505255)

<a id="sym-505580"></a>

## FMetaHumanLocalLiveLinkSubject::Run

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 23 · prototype

```
uint32 FMetaHumanLocalLiveLinkSubject::Run()
```

[Разбор связанной реализации](symbols-0506.md#sym-505258)

Комментарий исходника

```
~ Begin FRunnable interface
```

<a id="sym-505581"></a>

## FMetaHumanLocalLiveLinkSubject::Stop

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 24 · prototype

```
void FMetaHumanLocalLiveLinkSubject::Stop()
```

[Разбор связанной реализации](symbols-0506.md#sym-505259)

<a id="sym-505582"></a>

## FMetaHumanLocalLiveLinkSubject::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 27 · prototype

```
void FMetaHumanLocalLiveLinkSubject::Start()
```

[Разбор связанной реализации](symbols-0506.md#sym-505257)

<a id="sym-505583"></a>

## FMetaHumanLocalLiveLinkSubject::SendLatestUpdate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 28 · prototype

```
void FMetaHumanLocalLiveLinkSubject::SendLatestUpdate()
```

[Разбор связанной реализации](symbols-0506.md#sym-505260)

<a id="sym-505584"></a>

## FMetaHumanLocalLiveLinkSubject::RemoveSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 30 · prototype

```
void FMetaHumanLocalLiveLinkSubject::RemoveSubject()
```

[Разбор связанной реализации](symbols-0506.md#sym-505262)

<a id="sym-505585"></a>

## FMetaHumanLocalLiveLinkSubject::ReloadSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 31 · prototype

```
void FMetaHumanLocalLiveLinkSubject::ReloadSubject()
```

[Разбор связанной реализации](symbols-0506.md#sym-505264)

<a id="sym-505586"></a>

## FMetaHumanLocalLiveLinkSubject::GetSampleTime

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 40 · prototype

```
void FMetaHumanLocalLiveLinkSubject::GetSampleTime(const FFrameRate & InFrameRate,FQualifiedFrameTime & OutSampleTime,ETimeSource & OutSampleTimeSource)
```

[Разбор связанной реализации](symbols-0506.md#sym-505274)

<a id="sym-505587"></a>

## FMetaHumanLocalLiveLinkSubject::GetSampleTime

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 41 · prototype

```
void FMetaHumanLocalLiveLinkSubject::GetSampleTime(const TOptional<FTimecode> & InOptionalTimecode,const FFrameRate & InFrameRate,FQualifiedFrameTime & OutSampleTime,ETimeSource & OutSampleTimeSource)
```

[Разбор связанной реализации](symbols-0506.md#sym-505275)

<a id="sym-505588"></a>

## FMetaHumanLocalLiveLinkSubject::ExtractPipelineData

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 48 · prototype

```
void FMetaHumanLocalLiveLinkSubject::ExtractPipelineData(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-505589"></a>

## FMetaHumanLocalLiveLinkSubject::FinalizeAnalyticsItems

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 50 · function

```
void FMetaHumanLocalLiveLinkSubject::FinalizeAnalyticsItems()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-505590"></a>

## FMetaHumanLocalLiveLinkSubject::IsRunning

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 62 · prototype

```
bool FMetaHumanLocalLiveLinkSubject::IsRunning() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505272)

<a id="sym-505591"></a>

## FMetaHumanLocalLiveLinkSubject::GetIsRunningPtr

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 63 · prototype

```
const bool * FMetaHumanLocalLiveLinkSubject::GetIsRunningPtr() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505273)

<a id="sym-505592"></a>

## FMetaHumanLocalLiveLinkSubject::FrameComplete

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 90 · prototype

```
void FMetaHumanLocalLiveLinkSubject::FrameComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505266)

<a id="sym-505593"></a>

## FMetaHumanLocalLiveLinkSubject::ProcessComplete

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 91 · prototype

```
void FMetaHumanLocalLiveLinkSubject::ProcessComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505268)

<a id="sym-505594"></a>

## FMetaHumanLocalLiveLinkSubject::PushStaticData

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 96 · prototype

```
bool FMetaHumanLocalLiveLinkSubject::PushStaticData()
```

[Разбор связанной реализации](symbols-0506.md#sym-505270)

<a id="sym-505595"></a>

## FMetaHumanLocalLiveLinkSubject::PushFrameData

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 99 · prototype

```
bool FMetaHumanLocalLiveLinkSubject::PushFrameData()
```

[Разбор связанной реализации](symbols-0506.md#sym-505271)

Комментарий исходника

```
Push a new frame through Live Link
```

<a id="sym-505596"></a>

## FMetaHumanLocalLiveLinkSubject::SendAnalytics

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubject.h, строка 101 · prototype

```
void FMetaHumanLocalLiveLinkSubject::SendAnalytics()
```

[Разбор связанной реализации](symbols-0506.md#sym-505276)

<a id="sym-505597"></a>

## SMetaHumanLocalLiveLinkSubjectMonitorWidget::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubjectMonitorWidget.h, строка 17 · function

```
SMetaHumanLocalLiveLinkSubjectMonitorWidget::SLATE_BEGIN_ARGS(SMetaHumanLocalLiveLinkSubjectMonitorWidget)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-505598"></a>

## SMetaHumanLocalLiveLinkSubjectMonitorWidget::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubjectMonitorWidget.h, строка 18 · prototype

```
SMetaHumanLocalLiveLinkSubjectMonitorWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-505599"></a>

## SMetaHumanLocalLiveLinkSubjectMonitorWidget::AddReferencedObjects

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubjectMonitorWidget.h, строка 23 · prototype

```
void SMetaHumanLocalLiveLinkSubjectMonitorWidget::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0506.md#sym-505279)

Комментарий исходника

```
~Begin FGCObject interface
```

<a id="sym-505600"></a>

## SMetaHumanLocalLiveLinkSubjectMonitorWidget::GetReferencerName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubjectMonitorWidget.h, строка 24 · prototype

```
FString SMetaHumanLocalLiveLinkSubjectMonitorWidget::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505280)

<a id="sym-505601"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::Setup

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubjectSettings.h, строка 40 · prototype

```
void UMetaHumanLocalLiveLinkSubjectSettings::Setup()
```

[Разбор связанной реализации](symbols-0506.md#sym-505281)

<a id="sym-505602"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::SetSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubjectSettings.h, строка 41 · prototype

```
void UMetaHumanLocalLiveLinkSubjectSettings::SetSubject(class FMetaHumanLocalLiveLinkSubject * InSubject)
```

[Разбор связанной реализации](symbols-0506.md#sym-505282)

<a id="sym-505603"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubjectSettings.h, строка 43 · prototype

```
UMetaHumanLocalLiveLinkSubjectSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUpdate,TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdate,TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-505604"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::ReloadSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubjectSettings.h, строка 85 · prototype

```
void UMetaHumanLocalLiveLinkSubjectSettings::ReloadSubject()
```

[Разбор связанной реализации](symbols-0506.md#sym-505283)

<a id="sym-505605"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::RemoveSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubjectSettings.h, строка 88 · prototype

```
void UMetaHumanLocalLiveLinkSubjectSettings::RemoveSubject()
```

[Разбор связанной реализации](symbols-0506.md#sym-505284)

<a id="sym-505606"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::SetMonitoring

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubjectSettings.h, строка 91 · prototype

```
void UMetaHumanLocalLiveLinkSubjectSettings::SetMonitoring(EMetaHumanLocalLiveLinkSubjectMonitoring InMonitoringLevel,bool bInIsMonitoring)
```

[Разбор связанной реализации](symbols-0506.md#sym-505285)

<a id="sym-505607"></a>

## UMetaHumanLocalLiveLinkSubjectSettings::OnUpdate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanLocalLiveLinkSubjectSettings.h, строка 97 · prototype

```
void UMetaHumanLocalLiveLinkSubjectSettings::OnUpdate(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505286)

<a id="sym-505608"></a>

## FMetaHumanMediaSamplerLiveLinkSubject::FMetaHumanMediaSamplerLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanMediaSamplerLiveLinkSubject.h, строка 15 · prototype

```
FMetaHumanMediaSamplerLiveLinkSubject::FMetaHumanMediaSamplerLiveLinkSubject(ILiveLinkClient * InLiveLinkClient,const FGuid & InSourceGuid,const FName & InSubjectName,UMetaHumanLocalLiveLinkSubjectSettings * InSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505287)

<a id="sym-505609"></a>

## FMetaHumanMediaSamplerLiveLinkSubject::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanMediaSamplerLiveLinkSubject.h, строка 17 · prototype

```
void FMetaHumanMediaSamplerLiveLinkSubject::Start()
```

[Разбор связанной реализации](symbols-0506.md#sym-505288)

<a id="sym-505610"></a>

## FMetaHumanMediaSamplerLiveLinkSubject::Stop

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanMediaSamplerLiveLinkSubject.h, строка 18 · prototype

```
void FMetaHumanMediaSamplerLiveLinkSubject::Stop()
```

[Разбор связанной реализации](symbols-0506.md#sym-505290)

<a id="sym-505611"></a>

## FMetaHumanMediaSamplerLiveLinkSubject::MediaSamplerMain

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanMediaSamplerLiveLinkSubject.h, строка 22 · prototype

```
void FMetaHumanMediaSamplerLiveLinkSubject::MediaSamplerMain()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-505612"></a>

## FMetaHumanMediaSamplerLiveLinkSubject::FMediaSamplerRunnable::Run

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanMediaSamplerLiveLinkSubject.h, строка 30 · prototype

```
uint32 FMetaHumanMediaSamplerLiveLinkSubject::FMediaSamplerRunnable::Run()
```

[Разбор связанной реализации](symbols-0506.md#sym-505292)

<a id="sym-505613"></a>

## FMetaHumanMediaSamplerLiveLinkSubject::FMediaSamplerRunnable::Start

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanMediaSamplerLiveLinkSubject.h, строка 32 · prototype

```
void FMetaHumanMediaSamplerLiveLinkSubject::FMediaSamplerRunnable::Start(TFunction<void ()> InMainFunction)
```

[Разбор связанной реализации](symbols-0506.md#sym-505291)

<a id="sym-505614"></a>

## SMetaHumanMediaSourceWidget::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanMediaSourceWidget.h, строка 15 · function

```
SMetaHumanMediaSourceWidget::SLATE_BEGIN_ARGS(SMetaHumanMediaSourceWidget)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-505615"></a>

## SMetaHumanMediaSourceWidget::Construct

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanMediaSourceWidget.h, строка 25 · prototype

```
void SMetaHumanMediaSourceWidget::Construct(const FArguments & InArgs,EMediaType InMediaType=EMediaType::VideoAndAudio)
```

[Разбор связанной реализации](symbols-0506.md#sym-505359)

<a id="sym-505616"></a>

## SMetaHumanMediaSourceWidget::GetCreateParams

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanMediaSourceWidget.h, строка 27 · prototype

```
FMetaHumanMediaSourceCreateParams SMetaHumanMediaSourceWidget::GetCreateParams() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505361)

<a id="sym-505617"></a>

## SMetaHumanMediaSourceWidget::CanCreate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanMediaSourceWidget.h, строка 28 · prototype

```
bool SMetaHumanMediaSourceWidget::CanCreate() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505360)

<a id="sym-505618"></a>

## SMetaHumanMediaSourceWidget::GetWidget

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanMediaSourceWidget.h, строка 48 · prototype

```
TSharedPtr<SWidget> SMetaHumanMediaSourceWidget::GetWidget(EWidgetType InWidgetType) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505362)

<a id="sym-505619"></a>

## SMetaHumanMediaSourceWidget::Repopulate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanMediaSourceWidget.h, строка 50 · prototype

```
void SMetaHumanMediaSourceWidget::Repopulate()
```

[Разбор связанной реализации](symbols-0506.md#sym-505363)

<a id="sym-505620"></a>

## FMetaHumanVideoBaseLiveLinkSubject::FMetaHumanVideoBaseLiveLinkSubject

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubject.h, строка 22 · prototype

```
FMetaHumanVideoBaseLiveLinkSubject::FMetaHumanVideoBaseLiveLinkSubject(ILiveLinkClient * InLiveLinkClient,const FGuid & InSourceGuid,const FName & InSubjectName,UMetaHumanVideoBaseLiveLinkSubjectSettings * InSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505465)

<a id="sym-505621"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubject.h, строка 24 · prototype

```
void FMetaHumanVideoBaseLiveLinkSubject::SetHeadOrientation(bool bInHeadOrientation)
```

[Разбор связанной реализации](symbols-0506.md#sym-505466)

<a id="sym-505622"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubject.h, строка 25 · prototype

```
void FMetaHumanVideoBaseLiveLinkSubject::SetHeadTranslation(bool bInHeadTranslation)
```

[Разбор связанной реализации](symbols-0506.md#sym-505467)

<a id="sym-505623"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetHeadStabilization

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubject.h, строка 26 · prototype

```
void FMetaHumanVideoBaseLiveLinkSubject::SetHeadStabilization(bool bInHeadStabilization)
```

[Разбор связанной реализации](symbols-0506.md#sym-505468)

<a id="sym-505624"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetMonitorImage

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubject.h, строка 27 · prototype

```
void FMetaHumanVideoBaseLiveLinkSubject::SetMonitorImage(EHyprsenseRealtimeNodeDebugImage InMonitorImage)
```

[Разбор связанной реализации](symbols-0506.md#sym-505469)

<a id="sym-505625"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetRotation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubject.h, строка 28 · prototype

```
void FMetaHumanVideoBaseLiveLinkSubject::SetRotation(EMetaHumanVideoRotation InRotation)
```

[Разбор связанной реализации](symbols-0506.md#sym-505470)

<a id="sym-505626"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetFocalLength

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubject.h, строка 29 · prototype

```
void FMetaHumanVideoBaseLiveLinkSubject::SetFocalLength(float bInFocalLength)
```

[Разбор связанной реализации](symbols-0506.md#sym-505471)

<a id="sym-505627"></a>

## FMetaHumanVideoBaseLiveLinkSubject::MarkNeutralFrame

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubject.h, строка 31 · prototype

```
void FMetaHumanVideoBaseLiveLinkSubject::MarkNeutralFrame()
```

[Разбор связанной реализации](symbols-0506.md#sym-505472)

<a id="sym-505628"></a>

## FMetaHumanVideoBaseLiveLinkSubject::AddVideoSample

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubject.h, строка 46 · prototype

```
void FMetaHumanVideoBaseLiveLinkSubject::AddVideoSample(FVideoSample && InVideoSample)
```

[Разбор связанной реализации](symbols-0506.md#sym-505475)

<a id="sym-505629"></a>

## FMetaHumanVideoBaseLiveLinkSubject::SetError

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubject.h, строка 47 · prototype

```
void FMetaHumanVideoBaseLiveLinkSubject::SetError(const FString & InErrorMessage)
```

[Разбор связанной реализации](symbols-0506.md#sym-505476)

<a id="sym-505630"></a>

## FMetaHumanVideoBaseLiveLinkSubject::ExtractPipelineData

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubject.h, строка 49 · prototype

```
void FMetaHumanVideoBaseLiveLinkSubject::ExtractPipelineData(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505473)

<a id="sym-505631"></a>

## FMetaHumanVideoBaseLiveLinkSubject::FinalizeAnalyticsItems

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubject.h, строка 51 · prototype

```
void FMetaHumanVideoBaseLiveLinkSubject::FinalizeAnalyticsItems()
```

[Разбор связанной реализации](symbols-0506.md#sym-505474)

<a id="sym-505632"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.h, строка 23 · function

```
SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::SLATE_BEGIN_ARGS(SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-505633"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::~SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.h, строка 26 · prototype

```
SLATE_END_ARGS () SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::~SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-505634"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.h, строка 28 · prototype

```
void SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::Construct(const FArguments & InArgs,UMetaHumanVideoBaseLiveLinkSubjectSettings * InSettings,bool bInAllowResize)
```

[Разбор связанной реализации](symbols-0506.md#sym-505478)

<a id="sym-505635"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::ComputeDesiredSize

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.h, строка 31 · prototype

```
FVector2D SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::ComputeDesiredSize(float InLayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505485)

Комментарий исходника

```
~Begin SWidget interface
```

<a id="sym-505636"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::AddReferencedObjects

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.h, строка 35 · prototype

```
void SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0506.md#sym-505486)

Комментарий исходника

```
~Begin FGCObject interface
```

<a id="sym-505637"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::GetReferencerName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.h, строка 36 · prototype

```
FString SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505487)

<a id="sym-505638"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::OnUpdate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.h, строка 43 · prototype

```
void SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::OnUpdate(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505488)

<a id="sym-505639"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::FillTexture

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.h, строка 50 · prototype

```
void SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::FillTexture(const UE::MetaHuman::Pipeline::FUEImageDataType & InImage)
```

[Разбор связанной реализации](symbols-0506.md#sym-505489)

<a id="sym-505640"></a>

## SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::ClearTexture

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.h, строка 51 · prototype

```
void SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::ClearTexture()
```

[Разбор связанной реализации](symbols-0506.md#sym-505491)

<a id="sym-505641"></a>

## UMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::SetSubjectSettings

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.h, строка 66 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::SetSubjectSettings(UMetaHumanVideoBaseLiveLinkSubjectSettings * InSettings)
```

[Разбор связанной реализации](symbols-0506.md#sym-505492)

<a id="sym-505642"></a>

## UMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::RebuildWidget

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.h, строка 71 · prototype

```
TSharedRef<SWidget> UMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::RebuildWidget()
```

[Разбор связанной реализации](symbols-0506.md#sym-505493)

Комментарий исходника

```
UWidget interface
```

<a id="sym-505643"></a>

## UMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::ReleaseSlateResources

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectMonitorWidget.h, строка 72 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectMonitorWidget::ReleaseSlateResources(bool)
```

[Разбор связанной реализации](symbols-0506.md#sym-505494)

<a id="sym-505644"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::UMetaHumanVideoBaseLiveLinkSubjectSettings

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 38 · prototype

```
UMetaHumanVideoBaseLiveLinkSubjectSettings::UMetaHumanVideoBaseLiveLinkSubjectSettings()
```

[Разбор связанной реализации](symbols-0506.md#sym-505495)

<a id="sym-505645"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 42 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0506.md#sym-505496)

<a id="sym-505646"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::SetHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 58 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::SetHeadOrientation(bool HeadOrientation)
```

[Разбор связанной реализации](symbols-0506.md#sym-505498)

<a id="sym-505647"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::GetHeadOrientation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 61 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::GetHeadOrientation(bool & HeadOrientation) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505499)

<a id="sym-505648"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::SetHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 68 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::SetHeadTranslation(bool HeadTranslation)
```

[Разбор связанной реализации](symbols-0506.md#sym-505500)

<a id="sym-505649"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::GetHeadTranslation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 71 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::GetHeadTranslation(bool & HeadTranslation) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505501)

<a id="sym-505650"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::SetHeadStabilization

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 78 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::SetHeadStabilization(bool HeadStabilization)
```

[Разбор связанной реализации](symbols-0506.md#sym-505502)

<a id="sym-505651"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::GetHeadStabilization

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 81 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::GetHeadStabilization(bool & HeadStabilization) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505503)

<a id="sym-505652"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::SetMonitorImage

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 92 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::SetMonitorImage(EHyprsenseRealtimeNodeDebugImage InMonitorImage)
```

[Разбор связанной реализации](symbols-0506.md#sym-505504)

<a id="sym-505653"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::GetMonitorImage

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 95 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::GetMonitorImage(EHyprsenseRealtimeNodeDebugImage & OutMonitorImage) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505505)

<a id="sym-505654"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::SetRotation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 106 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::SetRotation(EMetaHumanVideoRotation InRotation)
```

[Разбор связанной реализации](symbols-0506.md#sym-505506)

<a id="sym-505655"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::GetRotation

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 109 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::GetRotation(EMetaHumanVideoRotation & OutRotation) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505507)

<a id="sym-505656"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::CaptureNeutralHeadPose

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 115 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::CaptureNeutralHeadPose()
```

[Разбор связанной реализации](symbols-0506.md#sym-505497)

<a id="sym-505657"></a>

## UMetaHumanVideoBaseLiveLinkSubjectSettings::OnUpdate

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSource/Public/MetaHumanVideoBaseLiveLinkSubjectSettings.h, строка 140 · prototype

```
void UMetaHumanVideoBaseLiveLinkSubjectSettings::OnUpdate(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505508)

<a id="sym-505658"></a>

## FMetaHumanAudioBaseLiveLinkSubjectCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanAudioBaseLiveLinkSubjectCustomization.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FMetaHumanAudioBaseLiveLinkSubjectCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FMetaHumanAudioBaseLiveLinkSubjectCustomization>()
```

<a id="sym-505659"></a>

## FMetaHumanAudioBaseLiveLinkSubjectCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanAudioBaseLiveLinkSubjectCustomization.cpp, строка 21 · function

```
void FMetaHumanAudioBaseLiveLinkSubjectCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 21–90

```
23 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
24 Вызывает InDetailBuilder.GetObjectsBeingCustomized(Objects)
26 Вызывает check(Objects.Num() == 1)
27 Объявляет — UMetaHumanAudioBaseLiveLinkSubjectSettings* Settings = Cast<UMetaHumanAudioBaseLiveLinkSubjectSettings>(Objects[0]);
29 Если (!Settings->bIsLiveProcessing)
31   Завершает вызов без значения
34 Объявляет — IDetailCategoryBuilder& MonitorCategory = InDetailBuilder.EditCategory("Audio", LOCTEXT("Audio", "Audio"), ECategoryPriority::Important);
36 Объявляет — TSharedPtr<SMetaHumanLocalLiveLinkSubjectMonitorWidget> LocalLiveLinkSubjectMonitorWidget = SNew(SMetaHumanLocalLiveLinkSubjectMonitorWidget, Settings);
38 Объявляет — TSharedRef<IPropertyHandle> LevelProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanAudioBaseLiveLinkSubjectSettings, Level));
39 Объявляет — IDetailPropertyRow* LevelRow = InDetailBuilder.EditDefaultProperty(LevelProperty);
40 Вызывает check(LevelRow)
42 Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
43 Вызывает LevelRow->GetDefaultWidgets(NameWidget, ValueWidget, false)
45 Операция — LevelRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SMetaHumanAudioBaseLiveLinkSubjectMonitorWidget, Settings) ] + SVerticalBox::Slot() .AutoHeight() [ LocalLiveLinkSubjectMonitorWidget.ToSharedRef() ] ]
65 Объявляет — TSharedRef<IPropertyHandle> RealtimeAudioMoodProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanAudioBaseLiveLinkSubjectSettings, Mood));
66 Объявляет — IDetailPropertyRow* RealtimeAudioMoodRow = InDetailBuilder.EditDefaultProperty(RealtimeAudioMoodProperty);
67 Вызывает check(RealtimeAudioMoodRow)
69 Вызывает RealtimeAudioMoodRow->GetDefaultWidgets(NameWidget, ValueWidget)
71 Операция — RealtimeAudioMoodRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SAudioDrivenAnimationMood, false, RealtimeAudioMoodProperty) ]
82 Объявляет — IDetailCategoryBuilder& ControlsCategory = InDetailBuilder.EditCategory("Controls", LOCTEXT("Controls", "Controls"));
83 Вызывает ControlsCategory.SetCategoryVisibility(false)
89 Вызывает InDetailBuilder.EditCategory("AudioControls", LOCTEXT("Controls", "Controls"))
```

<a id="sym-505660"></a>

## FMetaHumanAudioBaseLiveLinkSubjectCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanAudioBaseLiveLinkSubjectCustomization.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanAudioBaseLiveLinkSubjectCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0506.md#sym-505658)

<a id="sym-505661"></a>

## FMetaHumanAudioBaseLiveLinkSubjectCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanAudioBaseLiveLinkSubjectCustomization.h, строка 15 · prototype

```
void FMetaHumanAudioBaseLiveLinkSubjectCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0506.md#sym-505659)

<a id="sym-505662"></a>

## FMetaHumanAudioLiveLinkSourceCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanAudioLiveLinkSourceCustomization.cpp, строка 7 · function

```
TSharedRef<IDetailCustomization> FMetaHumanAudioLiveLinkSourceCustomization::MakeInstance()
```

AST · строки 7–10

```
9 Возвращает MakeShared<FMetaHumanAudioLiveLinkSourceCustomization>()
```

<a id="sym-505663"></a>

## FMetaHumanAudioLiveLinkSourceCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanAudioLiveLinkSourceCustomization.cpp, строка 12 · function

```
void FMetaHumanAudioLiveLinkSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 12–17

```
14 Объявляет — constexpr bool bIsVideo = false;
16 Вызывает Setup(InDetailBuilder, bIsVideo)
```

<a id="sym-505664"></a>

## FMetaHumanAudioLiveLinkSourceCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanAudioLiveLinkSourceCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanAudioLiveLinkSourceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0506.md#sym-505662)

<a id="sym-505665"></a>

## FMetaHumanAudioLiveLinkSourceCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanAudioLiveLinkSourceCustomization.h, строка 17 · prototype

```
void FMetaHumanAudioLiveLinkSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0506.md#sym-505663)

<a id="sym-505666"></a>

## FMetaHumanLocalLiveLinkSourceEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSourceEditorModule.cpp, строка 26 · prototype

```
void FMetaHumanLocalLiveLinkSourceEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0506.md#sym-505670)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-505667"></a>

## FMetaHumanLocalLiveLinkSourceEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSourceEditorModule.cpp, строка 27 · prototype

```
void FMetaHumanLocalLiveLinkSourceEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0506.md#sym-505671)

<a id="sym-505668"></a>

## FMetaHumanLocalLiveLinkSourceEditorModule::PostEngineInit

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSourceEditorModule.cpp, строка 32 · prototype

```
void FMetaHumanLocalLiveLinkSourceEditorModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0506.md#sym-505672)

<a id="sym-505669"></a>

## FMetaHumanLocalLiveLinkSourceEditorModule::EnginePreExit

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSourceEditorModule.cpp, строка 33 · prototype

```
void FMetaHumanLocalLiveLinkSourceEditorModule::EnginePreExit()
```

[Разбор связанной реализации](symbols-0506.md#sym-505673)

<a id="sym-505670"></a>

## FMetaHumanLocalLiveLinkSourceEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSourceEditorModule.cpp, строка 36 · function

```
void FMetaHumanLocalLiveLinkSourceEditorModule::StartupModule()
```

AST · строки 36–59

```
38 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FMetaHumanLocalLiveLinkSourceEditorModule::PostEngineInit)
39 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FMetaHumanLocalLiveLinkSourceEditorModule::EnginePreExit)
41 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
45 Вызывает PropertyEditorModule.RegisterCustomClassLayout(UMetaHumanVideoLiveLinkSourceSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanVideoLiveLinkSourceCustomization::MakeInstance))
46 Вызывает ClassesToUnregisterOnShutdown.Add(UMetaHumanVideoLiveLinkSourceSettings::StaticClass()->GetFName())
48 Вызывает PropertyEditorModule.RegisterCustomClassLayout(UMetaHumanVideoBaseLiveLinkSubjectSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanVideoBaseLiveLinkSubjectCustomization::MakeInstance))
49 Вызывает ClassesToUnregisterOnShutdown.Add(UMetaHumanVideoBaseLiveLinkSubjectSettings::StaticClass()->GetFName())
51 Вызывает PropertyEditorModule.RegisterCustomClassLayout(UMetaHumanAudioLiveLinkSourceSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanAudioLiveLinkSourceCustomization::MakeInstance))
52 Вызывает ClassesToUnregisterOnShutdown.Add(UMetaHumanAudioLiveLinkSourceSettings::StaticClass()->GetFName())
54 Вызывает PropertyEditorModule.RegisterCustomClassLayout(UMetaHumanAudioBaseLiveLinkSubjectSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanAudioBaseLiveLinkSubjectCustomization::MakeInstance))
55 Вызывает ClassesToUnregisterOnShutdown.Add(UMetaHumanAudioBaseLiveLinkSubjectSettings::StaticClass()->GetFName())
57 Вызывает PropertyEditorModule.RegisterCustomClassLayout(UMetaHumanLocalLiveLinkSubjectSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanLocalLiveLinkSubjectCustomization::MakeInstance))
58 Вызывает ClassesToUnregisterOnShutdown.Add(UMetaHumanLocalLiveLinkSubjectSettings::StaticClass()->GetFName())
```

<a id="sym-505671"></a>

## FMetaHumanLocalLiveLinkSourceEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSourceEditorModule.cpp, строка 61 · function

```
void FMetaHumanLocalLiveLinkSourceEditorModule::ShutdownModule()
```

AST · строки 61–69

```
63 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
65 Перебор — for (const FName& ClassToUnregisterOnShutdown : ClassesToUnregisterOnShutdown)
67   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(ClassToUnregisterOnShutdown)
```

<a id="sym-505672"></a>

## FMetaHumanLocalLiveLinkSourceEditorModule::PostEngineInit

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSourceEditorModule.cpp, строка 71 · function

```
void FMetaHumanLocalLiveLinkSourceEditorModule::PostEngineInit()
```

AST · строки 71–84

```
73 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
75   Объявляет — UMetaHumanVideoLiveLinkSettings* Settings = GetMutableDefault<UMetaHumanVideoLiveLinkSettings>();
76   Вызывает check(Settings)
78   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "MetaHuman Live Link Video", LOCTEXT("MetaHumanSettingsName", "MetaHuman Live Link (Video)"), LOCTEXT("MetaHumanDescription", "Configure MetaHuman Video Live Link."), Settings )
```

<a id="sym-505673"></a>

## FMetaHumanLocalLiveLinkSourceEditorModule::EnginePreExit

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSourceEditorModule.cpp, строка 86 · function

```
void FMetaHumanLocalLiveLinkSourceEditorModule::EnginePreExit()
```

AST · строки 86–92

```
88 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
90   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "MetaHuman Live Link Video")
```

<a id="sym-505674"></a>

## FMetaHumanLocalLiveLinkSubjectCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSubjectCustomization.cpp, строка 19 · function

```
TSharedRef<IDetailCustomization> FMetaHumanLocalLiveLinkSubjectCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FMetaHumanLocalLiveLinkSubjectCustomization>()
```

<a id="sym-505675"></a>

## FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSubjectCustomization.cpp, строка 24 · function

```
void FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 24–208

```
26 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
27 Вызывает InDetailBuilder.GetObjectsBeingCustomized(Objects)
29 Вызывает check(Objects.Num() == 1)
30 Объявляет — UMetaHumanLocalLiveLinkSubjectSettings* Settings = Cast<UMetaHumanLocalLiveLinkSubjectSettings>(Objects[0]);
32 Если (!Settings->bIsLiveProcessing)
34   Завершает вызов без значения
37 Записывает в ButtonTextStyle значение FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("ButtonText")
38 Вызывает ButtonTextStyle.SetFont(IDetailLayoutBuilder::GetDetailFont())
41 Объявляет — TArray<FName> CategoryNames;
42 Вызывает InDetailBuilder.GetCategoryNames(CategoryNames)
43 Если (!CategoryNames.Contains("Monitor") && !CategoryNames.Contains("Image") && !CategoryNames.Contains("Audio"))
45   Объявляет — IDetailCategoryBuilder& MonitorCategory = InDetailBuilder.EditCategory("Monitor", LOCTEXT("Monitor", "Monitor"), ECategoryPriority::Important);
47   Операция — MonitorCategory.AddCustomRow(LOCTEXT("Monitor", "Monitor")) .WholeRowContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SMetaHumanLocalLiveLinkSubjectMonitorWidget, Settings) ] ]
59 Объявляет — TSharedRef<IPropertyHandle> RemoveProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanLocalLiveLinkSubjectSettings, Remove));
60 Объявляет — IDetailPropertyRow* RemoveRow = InDetailBuilder.EditDefaultProperty(RemoveProperty);
61 Вызывает check(RemoveRow)
63 Операция — RemoveRow->CustomWidget() .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 4) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ReloadSubject", "Reload Subject")) .TextStyle(&ButtonTextStyle) .OnClicked_Lambda([Settings]() { Settings->ReloadSubject(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .FillWidth(100) + SHorizontalBox::Slot() .Padding(0, 4) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("RemoveSubject", "Remove Subject")) .TextStyle(&ButtonTextStyle) .OnClicked_Lambda([Settings]() { Settings->RemoveSubject(); return FReply::Handled(); }) ] ]
99 Объявляет — IDetailCategoryBuilder& InfoCategory = InDetailBuilder.EditCategory("Information", LOCTEXT("Information", "Information"), ECategoryPriority::Important);
101 Объявляет — TSharedRef<IPropertyHandle> StateProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanLocalLiveLinkSubjectSettings, State));
102 Объявляет — IDetailPropertyRow* StateRow = InDetailBuilder.EditDefaultProperty(StateProperty);
103 Вызывает check(StateRow)
105 Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
106 Вызывает StateRow->GetDefaultWidgets(NameWidget, ValueWidget)
108 Операция — StateRow->CustomWidget() .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0, 4, 0 ,0) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.8")) .Text(FEditorFontGlyphs::Circle) .ColorAndOpacity_Lambda([Settings]() { return Settings->StateLED; }) ] +SHorizontalBox::Slot() .Padding(5, 0, 0 ,0) .AutoWidth() [ NameWidget.ToSharedRef() ] ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([Settings]() { return FText::FromString(Settings->State); }) ]
140 Объявляет — TSharedRef<IPropertyHandle> StateLEDProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanLocalLiveLinkSubjectSettings, StateLED));
141 Объявляет — IDetailPropertyRow* StateLEDRow = InDetailBuilder.EditDefaultProperty(StateLEDProperty);
142 Вызывает check(StateLEDRow)
144 Вызывает StateLEDRow->Visibility(EVisibility::Hidden)
146 Объявляет — TSharedRef<IPropertyHandle> FrameProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanLocalLiveLinkSubjectSettings, Frame));
147 Объявляет — IDetailPropertyRow* FrameRow = InDetailBuilder.EditDefaultProperty(FrameProperty);
148 Вызывает check(FrameRow)
150 Вызывает FrameRow->GetDefaultWidgets(NameWidget, ValueWidget)
152 Операция — FrameRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([Settings]() { return FText::FromString(Settings->Frame); }) ]
167 Объявляет — TSharedRef<IPropertyHandle> FPSProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanLocalLiveLinkSubjectSettings, FPS));
168 Объявляет — IDetailPropertyRow* FPSRow = InDetailBuilder.EditDefaultProperty(FPSProperty);
169 Вызывает check(FPSRow)
171 Вызывает FPSRow->GetDefaultWidgets(NameWidget, ValueWidget)
173 Операция — FPSRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([Settings]() { return FText::FromString(Settings->FPS); }) ]
188 Объявляет — TSharedRef<IPropertyHandle> TimecodeProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanLocalLiveLinkSubjectSettings, Timecode));
189 Объявляет — IDetailPropertyRow* TimecodeRow = InDetailBuilder.EditDefaultProperty(TimecodeProperty);
190 Вызывает check(TimecodeRow)
192 Вызывает TimecodeRow->GetDefaultWidgets(NameWidget, ValueWidget)
194 Операция — TimecodeRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([Settings]() { return FText::FromString(Settings->Timecode); }) ]
```

<a id="sym-505676"></a>

## FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSubjectCustomization.cpp, строка 75 · function

```
FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0102()
```

Лямбда AST · строки 75–79

```
74 Захват лямбды — [Settings]
76 Вызывает Settings->ReloadSubject()
78 Возвращает FReply::Handled()
```

<a id="sym-505677"></a>

## FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0202

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSubjectCustomization.cpp, строка 91 · function

```
FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0202()
```

Лямбда AST · строки 91–95

```
90 Захват лямбды — [Settings]
92 Вызывает Settings->RemoveSubject()
94 Возвращает FReply::Handled()
```

<a id="sym-505678"></a>

## FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0302

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSubjectCustomization.cpp, строка 119 · function

```
FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0302()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [Settings]
120 Возвращает Settings->StateLED
```

<a id="sym-505679"></a>

## FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0402

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSubjectCustomization.cpp, строка 135 · function

```
FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0402()
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [Settings]
136 Возвращает FText::FromString(Settings->State)
```

<a id="sym-505680"></a>

## FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0502

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSubjectCustomization.cpp, строка 162 · function

```
FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0502()
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [Settings]
163 Возвращает FText::FromString(Settings->Frame)
```

<a id="sym-505681"></a>

## FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0602

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSubjectCustomization.cpp, строка 183 · function

```
FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0602()
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [Settings]
184 Возвращает FText::FromString(Settings->FPS)
```

<a id="sym-505682"></a>

## FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0702

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSubjectCustomization.cpp, строка 204 · function

```
FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails::__anonae8c028f0702()
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [Settings]
205 Возвращает FText::FromString(Settings->Timecode)
```

<a id="sym-505683"></a>

## FMetaHumanLocalLiveLinkSubjectCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSubjectCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanLocalLiveLinkSubjectCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0506.md#sym-505674)

<a id="sym-505684"></a>

## FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanLocalLiveLinkSubjectCustomization.h, строка 17 · prototype

```
void FMetaHumanLocalLiveLinkSubjectCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0506.md#sym-505675)

<a id="sym-505685"></a>

## FMetaHumanMediaSourceCustomization::Setup

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanMediaSourceCustomization.cpp, строка 26 · function

```
void FMetaHumanMediaSourceCustomization::Setup(IDetailLayoutBuilder & InDetailBuilder,bool bInIsVideo)
```

AST · строки 26–149

```
28 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
29 Вызывает InDetailBuilder.GetObjectsBeingCustomized(Objects)
31 Вызывает check(Objects.Num() == 1)
32 Объявляет — UMetaHumanLocalLiveLinkSourceSettings* Settings = Cast<UMetaHumanLocalLiveLinkSourceSettings>(Objects[0]);
34 Записывает в MediaSource значение SNew(SMetaHumanMediaSourceWidget, bInIsVideo ? SMetaHumanMediaSourceWidget::EMediaType::Video : SMetaHumanMediaSourceWidget::EMediaType::Audio)
36 Записывает в SubjectName значение SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnTextChanged_Lambda([this](const FText& InSubjectName) { this->SubjectName->SetError(ValidateSubjectName()); })
43 Записывает в ButtonTextStyle значение FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("ButtonText")
44 Вызывает ButtonTextStyle.SetFont(IDetailLayoutBuilder::GetDetailFont())
46 Объявляет — constexpr bool bIsAdvanced = true;
48 Объявляет — IDetailCategoryBuilder& CreateCategory = InDetailBuilder.EditCategory("Create", LOCTEXT("Create", "Create"), ECategoryPriority::Important);
50 Объявляет — TSharedPtr<SHorizontalBox> DeviceWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ MediaSource->GetWidget(bInIsVideo ? SMetaHumanMediaSourceWidget::EWidgetType::VideoDevice : SMetaHumanMediaSourceWidget::EWidgetType::AudioDevice).ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ToolTipText(LOCTEXT("RefreshTooltip", "Refresh the list of devices")) .OnClicked_Lambda([this]() { MediaSource->Repopulate(); return FReply::Handled(); }) [ SNew(SImage) .Image(FMetaHumanLiveLinkSourceStyle::Get().GetBrush("Refresh")) ] ];
73 Если (bInIsVideo)
75   Ветка препроцессора — #if WITH_EDITOR
76     Вызывает AddRow(CreateCategory, LOCTEXT("VideoDeviceType", "Video Device Type"), MediaSource->GetWidget(SMetaHumanMediaSourceWidget::EWidgetType::VideoDeviceType))
78   Вызывает AddRow(CreateCategory, LOCTEXT("VideoDevice", "Video Device"), DeviceWidget)
79   Вызывает AddRow(CreateCategory, LOCTEXT("VideoTrack", "Video Track"), MediaSource->GetWidget(SMetaHumanMediaSourceWidget::EWidgetType::VideoTrack), bIsAdvanced)
80   Вызывает AddRow(CreateCategory, LOCTEXT("VideoTrackFormat", "Video Format"), MediaSource->GetWidget(SMetaHumanMediaSourceWidget::EWidgetType::VideoTrackFormat))
82 Иначе
84   Ветка препроцессора — #if WITH_EDITOR
85     Вызывает AddRow(CreateCategory, LOCTEXT("AudioDeviceType", "Audio Device Type"), MediaSource->GetWidget(SMetaHumanMediaSourceWidget::EWidgetType::AudioDeviceType))
87   Вызывает AddRow(CreateCategory, LOCTEXT("AudioDevice", "Audio Device"), DeviceWidget)
88   Вызывает AddRow(CreateCategory, LOCTEXT("AudioTrack", "Audio Track"), MediaSource->GetWidget(SMetaHumanMediaSourceWidget::EWidgetType::AudioTrack), bIsAdvanced)
89   Вызывает AddRow(CreateCategory, LOCTEXT("AudioTrackFormat", "Audio Format"), MediaSource->GetWidget(SMetaHumanMediaSourceWidget::EWidgetType::AudioTrackFormat))
92 Вызывает AddRow(CreateCategory, LOCTEXT("Filtered", "Filter Format List"), MediaSource->GetWidget(SMetaHumanMediaSourceWidget::EWidgetType::Filtered), bIsAdvanced, LOCTEXT("FilteredTooltip", "Filter the formats to show only the most relevant ones"))
94 Вызывает AddRow(CreateCategory, LOCTEXT("StartTimeout", "Start Timeout"), MediaSource->GetWidget(SMetaHumanMediaSourceWidget::EWidgetType::StartTimeout), bIsAdvanced, LOCTEXT("StartTimeoutTooltip", "Timeout for waiting for media to open"))
96 Вызывает AddRow(CreateCategory, LOCTEXT("FormatWaitTime", "Format Wait Time"), MediaSource->GetWidget(SMetaHumanMediaSourceWidget::EWidgetType::FormatWaitTime), bIsAdvanced, LOCTEXT("FormatWaitTimeTooltip", "Time to wait for format changes to take effect"))
98 Вызывает AddRow(CreateCategory, LOCTEXT("SampleTimeout", "Sample Timeout"), MediaSource->GetWidget(SMetaHumanMediaSourceWidget::EWidgetType::SampleTimeout), bIsAdvanced, LOCTEXT("SampleTimeoutTooltip", "Timeout for waiting on first media sample to arrive"))
101 Объявляет — IDetailCategoryBuilder& NoCategory = InDetailBuilder.EditCategory("nocategory", LOCTEXT("nocategory", "nocategory"), ECategoryPriority::Important);
103 Вызывает AddRow(NoCategory, LOCTEXT("SubjectName", "Subject Name"), SubjectName)
105 Операция — NoCategory.AddCustomRow(LOCTEXT("Connect", "Connect")) .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("Connect", "Connect")) .TextStyle(&ButtonTextStyle) .HAlign(HAlign_Center) .IsEnabled_Lambda([this, Settings, bInIsVideo]() { return ValidateSubjectName().IsEmpty() && MediaSource->CanCreate() && (!bInIsVideo || Cast<UMetaHumanVideoLiveLinkSourceSettings>(Settings)->MonocularAnimationPipelineModels.IsValid()); }) .OnClicked_Lambda([this, Settings, bInIsVideo]() { UMetaHumanLocalLiveLinkSubjectSettings* SubjectSettings = nullptr; FString DeviceName; if (bInIsVideo) { UMetaHumanVideoLiveLinkSubjectSettings* VideoSubjectSettings = NewObject<UMetaHumanVideoLiveLinkSubjectSettings>(GetTransientPackage()); VideoSubjectSettings->MediaSourceCreateParams = MediaSource->GetCreateParams(); UMetaHumanVideoLiveLinkSourceSettings* VideoSourceSettings = Cast<UMetaHumanVideoLiveLinkSourceSettings>(Settings); VideoSubjectSettings->MonocularAnimationPipelineModels = VideoSourceSettings->MonocularAnimationPipelineModels; SubjectSettings = VideoSubjectSettings; DeviceName = VideoSubjectSettings->MediaSourceCreateParams.VideoName; } else { UMetaHumanAudioLiveLinkSubjectSettings* AudioSubjectSettings = NewObject<UMetaHumanAudioLiveLinkSubjectSettings>(GetTransientPackage()); AudioSubjectSettings->MediaSourceCreateParams = MediaSource->GetCreateParams(); SubjectSettings = AudioSubjectSettings; DeviceName = AudioSubjectSettings->MediaSourceCreateParams.AudioName; } SubjectSettings->Setup(); Settings->RequestSubjectCreation(SubjectName->GetText().IsEmpty() ? DeviceName : SubjectName->GetText().ToString(), SubjectSettings); return FReply::Handled(); }) ] ]
```

<a id="sym-505686"></a>

## FMetaHumanMediaSourceCustomization::Setup::__anon476c24070102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanMediaSourceCustomization.cpp, строка 39 · function

```
FMetaHumanMediaSourceCustomization::Setup::__anon476c24070102(const FText& InSubjectName)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [this]
40 Вызывает this->SubjectName->SetError(ValidateSubjectName())
```

<a id="sym-505687"></a>

## FMetaHumanMediaSourceCustomization::Setup::__anon476c24070202

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanMediaSourceCustomization.cpp, строка 62 · function

```
FMetaHumanMediaSourceCustomization::Setup::__anon476c24070202()
```

Лямбда AST · строки 62–66

```
61 Захват лямбды — [this]
63 Вызывает MediaSource->Repopulate()
65 Возвращает FReply::Handled()
```

<a id="sym-505688"></a>

## FMetaHumanMediaSourceCustomization::Setup::__anon476c24070302

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanMediaSourceCustomization.cpp, строка 116 · function

```
FMetaHumanMediaSourceCustomization::Setup::__anon476c24070302()
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [this, Settings, bInIsVideo]
117 Возвращает ValidateSubjectName().IsEmpty() && MediaSource->CanCreate() && (!bInIsVideo || Cast<UMetaHumanVideoLiveLinkSourceSettings>(Settings)->MonocularAnimationPipelineModels.IsValid())
```

<a id="sym-505689"></a>

## FMetaHumanMediaSourceCustomization::Setup::__anon476c24070402

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanMediaSourceCustomization.cpp, строка 120 · function

```
FMetaHumanMediaSourceCustomization::Setup::__anon476c24070402()
```

Лямбда AST · строки 120–146

```
119 Захват лямбды — [this, Settings, bInIsVideo]
121 Объявляет — UMetaHumanLocalLiveLinkSubjectSettings* SubjectSettings = nullptr;
122 Объявляет — FString DeviceName;
124 Если (bInIsVideo)
126   Объявляет — UMetaHumanVideoLiveLinkSubjectSettings* VideoSubjectSettings = NewObject<UMetaHumanVideoLiveLinkSubjectSettings>(GetTransientPackage());
127   Записывает в VideoSubjectSettings->MediaSourceCreateParams значение MediaSource->GetCreateParams()
128   Объявляет — UMetaHumanVideoLiveLinkSourceSettings* VideoSourceSettings = Cast<UMetaHumanVideoLiveLinkSourceSettings>(Settings);
129   Записывает в VideoSubjectSettings->MonocularAnimationPipelineModels значение VideoSourceSettings->MonocularAnimationPipelineModels
130   Записывает в SubjectSettings значение VideoSubjectSettings
131   Записывает в DeviceName значение VideoSubjectSettings->MediaSourceCreateParams.VideoName
133 Иначе
135   Объявляет — UMetaHumanAudioLiveLinkSubjectSettings* AudioSubjectSettings = NewObject<UMetaHumanAudioLiveLinkSubjectSettings>(GetTransientPackage());
136   Записывает в AudioSubjectSettings->MediaSourceCreateParams значение MediaSource->GetCreateParams()
137   Записывает в SubjectSettings значение AudioSubjectSettings
138   Записывает в DeviceName значение AudioSubjectSettings->MediaSourceCreateParams.AudioName
141 Вызывает SubjectSettings->Setup()
143 Вызывает Settings->RequestSubjectCreation(SubjectName->GetText().IsEmpty() ? DeviceName : SubjectName->GetText().ToString(), SubjectSettings)
145 Возвращает FReply::Handled()
```

<a id="sym-505690"></a>

## FMetaHumanMediaSourceCustomization::AddRow

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanMediaSourceCustomization.cpp, строка 151 · function

```
void FMetaHumanMediaSourceCustomization::AddRow(IDetailCategoryBuilder & InCategoryBuilder,FText InText,TSharedPtr<SWidget> InWidget,bool bInIsAdvanced,FText InToolTip)
```

AST · строки 151–165

```
153 Операция — InCategoryBuilder.AddCustomRow(InText, bInIsAdvanced) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(InToolTip) .Text(InText) ] .ValueContent() [ InWidget.ToSharedRef() ]
```

<a id="sym-505691"></a>

## FMetaHumanMediaSourceCustomization::ValidateSubjectName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanMediaSourceCustomization.cpp, строка 167 · function

```
FText FMetaHumanMediaSourceCustomization::ValidateSubjectName() const
```

AST · строки 167–173

```
169 Объявляет — FText InvalidReason;
170 Объявляет — const FName TestSubjectName(SubjectName->GetText().ToString());
171 Вызывает TestSubjectName.IsValidObjectName(InvalidReason)
172 Возвращает InvalidReason
```

<a id="sym-505692"></a>

## FMetaHumanMediaSourceCustomization::Setup

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanMediaSourceCustomization.h, строка 14 · prototype

```
void FMetaHumanMediaSourceCustomization::Setup(IDetailLayoutBuilder & InDetailBuilder,bool bInIsVideo)
```

[Разбор связанной реализации](symbols-0506.md#sym-505685)

<a id="sym-505693"></a>

## FMetaHumanMediaSourceCustomization::AddRow

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanMediaSourceCustomization.h, строка 21 · prototype

```
void FMetaHumanMediaSourceCustomization::AddRow(IDetailCategoryBuilder & InCategoryBuilder,FText InText,TSharedPtr<SWidget> InWidget,bool bInIsAdvanced=false,FText InToolTip=FText ())
```

[Разбор связанной реализации](symbols-0506.md#sym-505690)

<a id="sym-505694"></a>

## FMetaHumanMediaSourceCustomization::ValidateSubjectName

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanMediaSourceCustomization.h, строка 22 · prototype

```
FText FMetaHumanMediaSourceCustomization::ValidateSubjectName() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505691)

<a id="sym-505695"></a>

## FMetaHumanVideoBaseLiveLinkSubjectCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanVideoBaseLiveLinkSubjectCustomization.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FMetaHumanVideoBaseLiveLinkSubjectCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FMetaHumanVideoBaseLiveLinkSubjectCustomization>()
```

<a id="sym-505696"></a>

## FMetaHumanVideoBaseLiveLinkSubjectCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanVideoBaseLiveLinkSubjectCustomization.cpp, строка 23 · function

```
void FMetaHumanVideoBaseLiveLinkSubjectCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 23–143

```
25 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
26 Вызывает InDetailBuilder.GetObjectsBeingCustomized(Objects)
28 Вызывает check(Objects.Num() == 1)
29 Объявляет — UMetaHumanVideoBaseLiveLinkSubjectSettings* Settings = Cast<UMetaHumanVideoBaseLiveLinkSubjectSettings>(Objects[0]);
31 Если (!Settings->bIsLiveProcessing)
33   Завершает вызов без значения
36 Объявляет — IDetailCategoryBuilder& MonitorCategory = InDetailBuilder.EditCategory("Image", LOCTEXT("Image", "Image"), ECategoryPriority::Important);
38 Объявляет — TSharedPtr<SMetaHumanLocalLiveLinkSubjectMonitorWidget> LocalLiveLinkSubjectMonitorWidget = SNew(SMetaHumanLocalLiveLinkSubjectMonitorWidget, Settings);
40 Операция — MonitorCategory.AddCustomRow(LOCTEXT("Image", "Image")) .WholeRowContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0, 10, 0, 10) .FillHeight(1.0f) [ SNew(SMetaHumanVideoBaseLiveLinkSubjectMonitorWidget, Settings, true /* bAllowResize */) ] ] + SVerticalBox::Slot() .AutoHeight() [ LocalLiveLinkSubjectMonitorWidget.ToSharedRef() ] ]
62 Объявляет — TSharedRef<IPropertyHandle> FocalLengthProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanVideoBaseLiveLinkSubjectSettings, FocalLength));
63 Объявляет — IDetailPropertyRow* FocalLengthRow = InDetailBuilder.EditDefaultProperty(FocalLengthProperty);
64 Вызывает check(FocalLengthRow)
66 Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
67 Вызывает FocalLengthRow->GetDefaultWidgets(NameWidget, ValueWidget)
69 Операция — FocalLengthRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText_Lambda([Settings]() { if (Settings->FocalLength < 0) { return LOCTEXT("FocalNotSetTooltip", "Focal length is set when a Head Translation Neutral is captured"); } else { return FText::FromString(FString::Printf(TEXT("%.2f pixels"), Settings->FocalLength)); } }) .Text_Lambda([Settings]() { if (Settings->FocalLength < 0) { return LOCTEXT("FocalNotSet", "Not Set"); } else { return FText::FromString(FString::Printf(TEXT("%.2f px"), Settings->FocalLength)); } }) ]
102 Объявляет — TSharedRef<IPropertyHandle> ResProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanVideoBaseLiveLinkSubjectSettings, Resolution));
103 Объявляет — IDetailPropertyRow* ResRow = InDetailBuilder.EditDefaultProperty(ResProperty);
104 Вызывает check(ResRow)
106 Вызывает ResRow->GetDefaultWidgets(NameWidget, ValueWidget)
108 Операция — ResRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([Settings]() { return FText::FromString(Settings->Resolution); }) ]
123 Объявляет — TSharedRef<IPropertyHandle> DroppingProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanVideoBaseLiveLinkSubjectSettings, Dropping));
124 Объявляет — IDetailPropertyRow* DroppingRow = InDetailBuilder.EditDefaultProperty(DroppingProperty);
125 Вызывает check(DroppingRow)
127 Вызывает DroppingRow->GetDefaultWidgets(NameWidget, ValueWidget)
129 Операция — DroppingRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([Settings]() { return FText::FromString(Settings->Dropping); }) ]
```

<a id="sym-505697"></a>

## FMetaHumanVideoBaseLiveLinkSubjectCustomization::CustomizeDetails::__anon7c6ea4760102

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanVideoBaseLiveLinkSubjectCustomization.cpp, строка 79 · function

```
FMetaHumanVideoBaseLiveLinkSubjectCustomization::CustomizeDetails::__anon7c6ea4760102()
```

Лямбда AST · строки 79–88

```
78 Захват лямбды — [Settings]
80 Если (Settings->FocalLength < 0)
82   Возвращает LOCTEXT("FocalNotSetTooltip", "Focal length is set when a Head Translation Neutral is captured")
84 Иначе
86   Возвращает FText::FromString(FString::Printf(TEXT("%.2f pixels"), Settings->FocalLength))
```

<a id="sym-505698"></a>

## FMetaHumanVideoBaseLiveLinkSubjectCustomization::CustomizeDetails::__anon7c6ea4760202

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanVideoBaseLiveLinkSubjectCustomization.cpp, строка 90 · function

```
FMetaHumanVideoBaseLiveLinkSubjectCustomization::CustomizeDetails::__anon7c6ea4760202()
```

Лямбда AST · строки 90–99

```
89 Захват лямбды — [Settings]
91 Если (Settings->FocalLength < 0)
93   Возвращает LOCTEXT("FocalNotSet", "Not Set")
95 Иначе
97   Возвращает FText::FromString(FString::Printf(TEXT("%.2f px"), Settings->FocalLength))
```

<a id="sym-505699"></a>

## FMetaHumanVideoBaseLiveLinkSubjectCustomization::CustomizeDetails::__anon7c6ea4760302

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanVideoBaseLiveLinkSubjectCustomization.cpp, строка 118 · function

```
FMetaHumanVideoBaseLiveLinkSubjectCustomization::CustomizeDetails::__anon7c6ea4760302()
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [Settings]
119 Возвращает FText::FromString(Settings->Resolution)
```

<a id="sym-505700"></a>

## FMetaHumanVideoBaseLiveLinkSubjectCustomization::CustomizeDetails::__anon7c6ea4760402

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanVideoBaseLiveLinkSubjectCustomization.cpp, строка 139 · function

```
FMetaHumanVideoBaseLiveLinkSubjectCustomization::CustomizeDetails::__anon7c6ea4760402()
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [Settings]
140 Возвращает FText::FromString(Settings->Dropping)
```

<a id="sym-505701"></a>

## FMetaHumanVideoBaseLiveLinkSubjectCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanVideoBaseLiveLinkSubjectCustomization.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanVideoBaseLiveLinkSubjectCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0506.md#sym-505695)

<a id="sym-505702"></a>

## FMetaHumanVideoBaseLiveLinkSubjectCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanVideoBaseLiveLinkSubjectCustomization.h, строка 15 · prototype

```
void FMetaHumanVideoBaseLiveLinkSubjectCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0506.md#sym-505696)

<a id="sym-505703"></a>

## FMetaHumanVideoLiveLinkSourceCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanVideoLiveLinkSourceCustomization.cpp, строка 7 · function

```
TSharedRef<IDetailCustomization> FMetaHumanVideoLiveLinkSourceCustomization::MakeInstance()
```

AST · строки 7–10

```
9 Возвращает MakeShared<FMetaHumanVideoLiveLinkSourceCustomization>()
```

<a id="sym-505704"></a>

## FMetaHumanVideoLiveLinkSourceCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanVideoLiveLinkSourceCustomization.cpp, строка 12 · function

```
void FMetaHumanVideoLiveLinkSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 12–17

```
14 Объявляет — constexpr bool bIsVideo = true;
16 Вызывает Setup(InDetailBuilder, bIsVideo)
```

<a id="sym-505705"></a>

## FMetaHumanVideoLiveLinkSourceCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanVideoLiveLinkSourceCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanVideoLiveLinkSourceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0506.md#sym-505703)

<a id="sym-505706"></a>

## FMetaHumanVideoLiveLinkSourceCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanLiveLink/Source/MetaHumanLocalLiveLinkSourceEditor/Private/MetaHumanVideoLiveLinkSourceCustomization.h, строка 17 · prototype

```
void FMetaHumanVideoLiveLinkSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0506.md#sym-505704)

<a id="sym-505707"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 40 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInterchangeDNA,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-505708"></a>

## UE::InterchangeDNA::Private::IsCompanionSharedByAnotherMesh

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 48 · function

```
bool UE::InterchangeDNA::Private::IsCompanionSharedByAnotherMesh(USkeletalMesh * InSkelMesh,const FName InTagName,const UObject * InCompanion,FString & OutOtherMeshPath)
```

AST · строки 48–70

```
50 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
51 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
53 Объявляет — FARFilter Filter;
54 Вызывает Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
55 Вызывает Filter.TagsAndValues.Add(InTagName, FAssetData(InCompanion).GetExportTextName())
57 Объявляет — TArray<FAssetData> SkeletalMeshAssetData;
58 Вызывает AssetRegistry.GetAssets(Filter, SkeletalMeshAssetData)
60 Объявляет — const FSoftObjectPath ThisMeshPath(InSkelMesh);
61 Перебор — for (const FAssetData& AssetData : SkeletalMeshAssetData)
63   Если (AssetData.GetSoftObjectPath() != ThisMeshPath)
65     Записывает в OutOtherMeshPath значение AssetData.GetSoftObjectPath().ToString()
66     Возвращает true
69 Возвращает false
```

<a id="sym-505709"></a>

## RegenerateSkeletonFromScratch

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 76 · function

```
void RegenerateSkeletonFromScratch(USkeletalMesh * InSkelMesh)
```

AST · строки 76–129

```
78 Если (!InSkelMesh)
80   Завершает вызов без значения
83 Объявляет — USkeleton* Skeleton = InSkelMesh->GetSkeleton();
84 Если (!Skeleton)
86   Завершает вызов без значения
89 Объявляет — FString OtherMeshPath;
90 Если (UE::InterchangeDNA::Private::IsCompanionSharedByAnotherMesh(InSkelMesh, TEXT("Skeleton"), Skeleton, OtherMeshPath))
92   Вызывает UE_LOGFMT(LogInterchangeDNA, Warning, "DNA Generate: skeleton '{0}' is shared by another skeletal mesh ('{1}'); skipping from-scratch " "regeneration to avoid invalidating its bindings. Stale joints/curves may persist.", *Skeleton->GetName(), *OtherMeshPath)
96   Завершает вызов без значения
100 Вызывает Skeleton->RecreateBoneTree(InSkelMesh)
104 Объявляет — TSet<FName> ValidMorphCurveNames;
105 Перебор — for (const TObjectPtr<UMorphTarget>& MorphTarget : InSkelMesh->GetMorphTargets())
107   Если (MorphTarget)
109     Вызывает ValidMorphCurveNames.Add(MorphTarget->GetFName())
113 Объявляет — TArray<FName> AllCurveNames;
114 Вызывает Skeleton->GetCurveMetaDataNames(AllCurveNames)
116 Объявляет — TArray<FName> StaleMorphCurveNames;
117 Перебор — for (const FName& CurveName : AllCurveNames)
119   Если (Skeleton->GetCurveMetaDataMorphTarget(CurveName) && !ValidMorphCurveNames.Contains(CurveName))
121     Вызывает StaleMorphCurveNames.Add(CurveName)
125 Если (StaleMorphCurveNames.Num() > 0)
127   Вызывает Skeleton->RemoveCurveMetaData(TArrayView<FName>(StaleMorphCurveNames))
```

<a id="sym-505710"></a>

## RegeneratePhysicsAssetFromScratch

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 135 · function

```
void RegeneratePhysicsAssetFromScratch(USkeletalMesh * InSkelMesh)
```

AST · строки 135–183

```
137 Если (!InSkelMesh)
139   Завершает вызов без значения
142 Объявляет — UPhysicsAsset* PhysicsAsset = InSkelMesh->GetPhysicsAsset();
143 Если (!PhysicsAsset)
145   Завершает вызов без значения
148 Объявляет — FString OtherMeshPath;
149 Если (UE::InterchangeDNA::Private::IsCompanionSharedByAnotherMesh(InSkelMesh, TEXT("PhysicsAsset"), PhysicsAsset, OtherMeshPath))
151   Вызывает UE_LOGFMT(LogInterchangeDNA, Warning, "DNA Generate: PhysicsAsset '{0}' is shared by another skeletal mesh ('{1}'); skipping from-scratch " "regeneration to avoid invalidating its bodies/constraints. Stale bodies may persist.", *PhysicsAsset->GetName(), *OtherMeshPath)
155   Завершает вызов без значения
161 Вызывает PhysicsAsset->SkeletalBodySetups.Empty()
162 Вызывает PhysicsAsset->ConstraintSetup.Empty()
163 Вызывает PhysicsAsset->UpdateBodySetupIndexMap()
165 Объявляет — FPhysAssetCreateParams Params;
166 Объявляет — FText ErrorMessage;
167 Объявляет — const bool bSuccess = FPhysicsAssetUtils::CreateFromSkeletalMesh( PhysicsAsset, InSkelMesh, Params, ErrorMessage, /*bSetToMesh=*/false, /*bShowProgress=*/false);
171 Если (!bSuccess)
173   Вызывает UE_LOGFMT(LogInterchangeDNA, Error, "DNA Generate: failed to regenerate PhysicsAsset '{0}' from mesh '{1}': {2}", *PhysicsAsset->GetName(), *InSkelMesh->GetName(), *ErrorMessage.ToString())
176   Завершает вызов без значения
181 Вызывает PhysicsAsset->MarkPackageDirty()
182 Вызывает PhysicsAsset->RefreshPhysicsAssetChange()
```

<a id="sym-505711"></a>

## MenuExtention_DNAAsset::ExecuteGenerateSkelMesh

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 188 · function

```
void MenuExtention_DNAAsset::ExecuteGenerateSkelMesh(const UContentBrowserAssetContextMenuContext * InCBContext)
```

AST · строки 188–322

```
190 Объявляет — UDNA* DNAAsset = Cast<UDNA>(InCBContext->SelectedAssets[0].GetAsset());
192 Если (!DNAAsset)
194   Завершает вызов без значения
198 Объявляет — TSharedPtr<IPlugin> MetaHumanSDKPlugin = IPluginManager::Get().FindPlugin(TEXT("MetaHumanSDK"));
199 Если (!MetaHumanSDKPlugin.IsValid() || !MetaHumanSDKPlugin->IsEnabled())
201   Объявляет — const FText Message = LOCTEXT("DNAGenerateSkelMeshRequiresMetaHumanSDK", "Generate Skeletal Mesh requires MetaHumanSDK plugin to be enabled.");
202   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
203   Завершает вызов без значения
206 Объявляет — FScopedSlowTask SlowTask(100.0f, LOCTEXT("GeneratingSkeletalMesh", "Generating Skeletal Mesh from DNA..."));
207 Вызывает SlowTask.MakeDialog()
209 Вызывает SlowTask.EnterProgressFrame(10.0f)
211 Объявляет — TSharedPtr<IDNAReader> DNAReader = DNAAsset->GetDNAReader();
212 Если (!DNAReader)
214   Вызывает UE_LOGFMT(LogInterchangeDNA, Error, "Failed to get DNA reader from DNA asset")
215   Завершает вызов без значения
218 Вызывает SlowTask.EnterProgressFrame(20.0f)
220 Объявляет — FString TempDnaPath = FPaths::CreateTempFilename( FPlatformProcess::UserTempDir(), TEXT("DNA_"), TEXT(".mhdna"));
224 Вызывает WriteDNAToFile(DNAReader.Get(), EDNADataLayer::All, TempDnaPath)
226 Вызывает SlowTask.EnterProgressFrame(20.0f)
228 Объявляет — UInterchangeSourceData* SourceData = NewObject<UInterchangeSourceData>();
229 Вызывает SourceData->SetFilename(TempDnaPath)
231 Объявляет — UDNAConfigHolder* DNAConfigHolder = NewObject<UDNAConfigHolder>(SourceData);
232 Записывает в DNAConfigHolder->Config значение DNAAsset->DNAConfig
233 Вызывает SourceData->SetContextObjectByTag(TEXT("DNAConfig"), DNAConfigHolder)
235 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
237 Объявляет — FImportAssetParameters ImportAssetParameters;
238 Записывает в ImportAssetParameters.bIsAutomated значение true
239 Записывает в ImportAssetParameters.bFollowRedirectors значение false
240 Записывает в ImportAssetParameters.ReimportAsset значение nullptr
241 Записывает в ImportAssetParameters.bReplaceExisting значение true
243 Объявляет — FString AssetName = DNAAsset->GetName() + TEXT("_SKM");
244 Объявляет — FString AssetPath = FPackageName::GetLongPackagePath(DNAAsset->GetPathName());
245 Записывает в ImportAssetParameters.DestinationName значение AssetName
247 Объявляет — const UMetaHumanSDKSettings* Settings = GetDefault<UMetaHumanSDKSettings>();
248 Объявляет — FSoftObjectPath PipelinePath = Settings->DefaultDNAPipelinePath;
250 Объявляет — UInterchangeGenericAssetsPipeline* PipeAsset = Cast<UInterchangeGenericAssetsPipeline>(PipelinePath.TryLoad());
252 Если (PipeAsset)
254   Записывает в PipeAsset->CommonSkeletalMeshesAndAnimationsProperties->Skeleton значение nullptr
255   Записывает в PipeAsset->CommonSkeletalMeshesAndAnimationsProperties->bAddCurveMetadataToSkeleton значение true
257   Объявляет — FSoftObjectPath AssetPipeline = FSoftObjectPath(PipeAsset);
258   Вызывает ImportAssetParameters.OverridePipelines.Add(AssetPipeline)
261 Вызывает SlowTask.EnterProgressFrame(50.0f)
263 Объявляет — UE::Interchange::FAssetImportResultRef ImportResult = InterchangeManager.ImportAssetWithResult(AssetPath, SourceData, ImportAssetParameters);
266 Объявляет — TWeakObjectPtr<UDNA> WeakDNAAsset = DNAAsset;
268 Вызывает ImportResult->OnDone([TempDnaPath, WeakDNAAsset](UE::Interchange::FImportResult& Result) { IFileManager::Get().Delete(*TempDnaPath); if (Result.GetImportedObjects().Num() > 0) { for (UObject* ImportedObject : Result.GetImportedObjects()) { if (USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(ImportedObject)) { // Rebuild the reused // skeleton (bones + curve metadata) and PhysicsAsset in place to purge stale data. RegenerateSkeletonFromScratch(SkelMesh); RegeneratePhysicsAssetFromScratch(SkelMesh); UDNAAssetUserData* DNAUserData = NewObject<UDNAAssetUserData>(SkelMesh); if(UDNA* DNAAsset = WeakDNAAsset.Get()) { DNAUserData->DNAAsset = DNAAsset; } else { const FText Message = LOCTEXT("DNA_FailedToAttach", "Failed to attach DNA to generated Skeletal Mesh"); UE_LOGFMT(LogInterchangeDNA, Warning, "{}", *Message.ToString()); } SkelMesh->AddAssetUserData(DNAUserData); SkelMesh->GetPackage()->MarkPackageDirty(); FNotificationInfo Info(FText::Format(LOCTEXT("DNA_SkelMeshGenSuccess", "Skeletal Mesh '{0}' generated successfully!"), FText::FromString(SkelMesh->GetName()))); Info.ExpireDuration = 5.0f; Info.bFireAndForget = true; TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info); if (Notification.IsValid()) { Notification->SetCompletionState(SNotificationItem::CS_Success); } break; } } } else { FNotificationInfo Info(LOCTEXT("DNA_SkelMeshGenFailed", "Failed to generate Skeletal Mesh")); Info.ExpireDuration = 5.0f; Info.bFireAndForget = true; TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info); if (Notification.IsValid()) { Notification->SetCompletionState(SNotificationItem::CS_Fail); } } })
```

<a id="sym-505712"></a>

## MenuExtention_DNAAsset::ExecuteGenerateSkelMesh::__anond4f5059c0102

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 269 · function

```
MenuExtention_DNAAsset::ExecuteGenerateSkelMesh::__anond4f5059c0102(UE::Interchange::FImportResult& Result)
```

Лямбда AST · строки 269–321

```
268 Захват лямбды — [TempDnaPath, WeakDNAAsset]
270 Вызывает IFileManager::Get().Delete(*TempDnaPath)
272 Если (Result.GetImportedObjects().Num() > 0)
274   Перебор — for (UObject* ImportedObject : Result.GetImportedObjects())
276     Если (USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(ImportedObject))
280       Вызывает RegenerateSkeletonFromScratch(SkelMesh)
281       Вызывает RegeneratePhysicsAssetFromScratch(SkelMesh)
283       Объявляет — UDNAAssetUserData* DNAUserData = NewObject<UDNAAssetUserData>(SkelMesh);
285       Если (UDNA* DNAAsset = WeakDNAAsset.Get())
287         Записывает в DNAUserData->DNAAsset значение DNAAsset
289       Иначе
291         Объявляет — const FText Message = LOCTEXT("DNA_FailedToAttach", "Failed to attach DNA to generated Skeletal Mesh");
292         Вызывает UE_LOGFMT(LogInterchangeDNA, Warning, "{}", *Message.ToString())
295       Вызывает SkelMesh->AddAssetUserData(DNAUserData)
296       Вызывает SkelMesh->GetPackage()->MarkPackageDirty()
298       Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("DNA_SkelMeshGenSuccess", "Skeletal Mesh '{0}' generated successfully!"), FText::FromString(SkelMesh->GetName())));
299       Записывает в Info.ExpireDuration значение 5.0f
300       Записывает в Info.bFireAndForget значение true
301       Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
302       Если (Notification.IsValid())
304         Вызывает Notification->SetCompletionState(SNotificationItem::CS_Success)
306       Выходит из ближайшего цикла или switch — break;
310 Иначе
312   Объявляет — FNotificationInfo Info(LOCTEXT("DNA_SkelMeshGenFailed", "Failed to generate Skeletal Mesh"));
313   Записывает в Info.ExpireDuration значение 5.0f
314   Записывает в Info.bFireAndForget значение true
315   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
316   Если (Notification.IsValid())
318     Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-505713"></a>

## MenuExtention_DNAAsset::ExtendDNAAssetActions

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 324 · function

```
void MenuExtention_DNAAsset::ExtendDNAAssetActions()
```

AST · строки 324–354

```
326 Объявляет — FToolMenuOwnerScoped OwnderScoped(UE_MODULE_NAME);
328 Вызывает UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UDNA::StaticClass()) ->AddDynamicSection( NAME_None, FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->SelectedAssets.Num() > 0) { FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("GetAssetActions")); { { const FText Label = LOCTEXT("DNAAssetGenerateSKM", "Generate Skeletal Mesh"); const FText Tooltip = LOCTEXT("DNAAssetGenerateSKMTooltip", "Generate Skeletal Mesh from this DNA."); const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "Icons.SkeletalMesh" }; const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteGenerateSkelMesh, Context) ); Section.AddMenuEntry(TEXT("DNAAssetGenerateSKM"), Label, Tooltip, Icon, UIAction); } } } } ) )
```

<a id="sym-505714"></a>

## MenuExtention_DNAAsset::ExtendDNAAssetActions::__anond4f5059c0202

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 333 · function

```
MenuExtention_DNAAsset::ExtendDNAAssetActions::__anond4f5059c0202(UToolMenu* InMenu)
```

Лямбда AST · строки 333–350

```
332 Захват лямбды — []
334 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>();
335 Если (Context && Context->SelectedAssets.Num() > 0)
337   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("GetAssetActions"));
340   Объявляет — const FText Label = LOCTEXT("DNAAssetGenerateSKM", "Generate Skeletal Mesh");
341   Объявляет — const FText Tooltip = LOCTEXT("DNAAssetGenerateSKMTooltip", "Generate Skeletal Mesh from this DNA.");
342   Объявляет — const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "Icons.SkeletalMesh" };
343   Объявляет — const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteGenerateSkelMesh, Context) );
346   Вызывает Section.AddMenuEntry(TEXT("DNAAssetGenerateSKM"), Label, Tooltip, Icon, UIAction)
```

<a id="sym-505715"></a>

## MenuExtention_DNAAsset::__anond4f5059c0302

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 360 · function

```
MenuExtention_DNAAsset::__anond4f5059c0302
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — []
361 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateStatic(&ExtendDNAAssetActions))
```

<a id="sym-505716"></a>

## FInterchangeDnaModule::StartupModule

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 366 · function

```
void FInterchangeDnaModule::StartupModule()
```

AST · строки 366–387

```
368 Объявляет — auto RegisterItems = []() { UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager(); // Register DNA translator here. In this way we don't have to change Project Settings. // Interchange manager will recognize DNA file extension and run the translator overriding existing DNA Factory. InterchangeManager.RegisterTranslator(UMetaHumanInterchangeDnaTranslator::StaticClass()); };
377 Если (GEngine)
379   Вызывает RegisterItems()
381 Иначе
383   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterItems)
386 Вызывает UInterchangeManager::SetInterchangeImportEnabled(true)
```

<a id="sym-505717"></a>

## FInterchangeDnaModule::StartupModule::__anond4f5059c0402

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 369 · function

```
FInterchangeDnaModule::StartupModule::__anond4f5059c0402()
```

Лямбда AST · строки 369–375

```
368 Захват лямбды — []
370 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
374 Вызывает InterchangeManager.RegisterTranslator(UMetaHumanInterchangeDnaTranslator::StaticClass())
```

<a id="sym-505718"></a>

## FInterchangeDnaModule::ShutdownModule

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 389 · function

```
void FInterchangeDnaModule::ShutdownModule()
```

Передаёт управление UInterchangeManager::SetInterchangeImportEnabled с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает UInterchangeManager::SetInterchangeImportEnabled(false)
```

<a id="sym-505719"></a>

## FInterchangeDnaModule::GetModule

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 394 · function

```
FInterchangeDnaModule & FInterchangeDnaModule::GetModule()
```

Границы Ctags · строки 394–398

```
396 Объявляет — static const FName ModuleName = UE_MODULE_NAME;
397 Возвращает FModuleManager::LoadModuleChecked<FInterchangeDnaModule>(ModuleName)
```

<a id="sym-505720"></a>

## FInterchangeDnaModule::SetSkelMeshDNAData

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 400 · function

```
void FInterchangeDnaModule::SetSkelMeshDNAData(TNotNull<USkeletalMesh * > InSkelMesh,TSharedPtr<IDNAReader> InDNAReader)
```

AST · строки 400–412

```
402 Объявляет — TObjectPtr<UDNAAsset> DNAAsset = NewObject<UDNAAsset>(InSkelMesh);
403 Вызывает DNAAsset->SetDNAReader(InDNAReader, EDNACopyPolicy::Alias, ERigLogicInitPolicy::Defer)
404 Вызывает DNAAsset->RestoreLegacyUEMHCCompatibility()
405 Если (DNAAsset)
407   Вызывает InSkelMesh->AddAssetUserData(DNAAsset)
410 Объявляет — const TSharedRef<FDNAToSkelMeshMap> FaceDnaToSkelMeshMap = MakeShareable(USkelMeshDNAUtils::CreateMapForUpdatingNeutralMesh(InSkelMesh));
411 Вызывает FaceDnaToSkelMeshMap->MapJoints(InDNAReader.Get())
```

<a id="sym-505721"></a>

## FInterchangeDnaModule::CreateAndAttachDNAToSkeletalMesh

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 414 · function

```
void FInterchangeDnaModule::CreateAndAttachDNAToSkeletalMesh(TNotNull<class USkeletalMesh * > InSkelMesh,TSharedPtr<IDNAReader> InDNAReader)
```

AST · строки 414–467

```
416 Если (!InDNAReader)
418   Завершает вызов без значения
421 Объявляет — FString DNAAssetName = InSkelMesh->GetName() + TEXT("_DNA");
423 Объявляет — UPackage* DNAPackage = nullptr;
424 Объявляет — UDNA* DNAAsset = nullptr;
427 Если (InSkelMesh->GetPackage()->HasAnyFlags(RF_Transient))
429   Записывает в DNAPackage значение GetTransientPackage()
430   Записывает в DNAAsset значение NewObject<UDNA>(DNAPackage, *DNAAssetName, RF_Transient)
432 Иначе
434   Объявляет — FString PackagePath = FPackageName::GetLongPackagePath(InSkelMesh->GetPathName());
435   Объявляет — FString DNAPackageName = PackagePath + TEXT("/") + DNAAssetName;
436   Объявляет — FString DNAFullObjectPath = DNAPackageName + TEXT(".") + DNAAssetName;
438   Записывает в DNAAsset значение LoadObject<UDNA>(nullptr, *DNAFullObjectPath, nullptr, LOAD_NoWarn | LOAD_Quiet)
440   Если (!DNAAsset)
442     Записывает в DNAPackage значение CreatePackage(*DNAPackageName)
443     Записывает в DNAAsset значение NewObject<UDNA>(DNAPackage, *DNAAssetName, RF_Public | RF_Standalone)
447 Если (!DNAAsset)
449   Завершает вызов без значения
452 Вызывает DNAAsset->SetDNAReader(InDNAReader, EDNACopyPolicy::Alias, ERigLogicInitPolicy::Defer)
453 Вызывает DNAAsset->RestoreLegacyUEMHCCompatibility()
455 Объявляет — UDNAAssetUserData* DNAUserData = NewObject<UDNAAssetUserData>(InSkelMesh);
456 Записывает в DNAUserData->DNAAsset значение DNAAsset
458 Вызывает InSkelMesh->AddAssetUserData(DNAUserData)
460 Если (DNAPackage && !DNAPackage->HasAnyFlags(RF_Transient))
462   Вызывает DNAPackage->MarkPackageDirty()
463   Вызывает FAssetRegistryModule::AssetCreated(DNAAsset)
466 Вызывает InSkelMesh->GetPackage()->MarkPackageDirty()
```

<a id="sym-505722"></a>

## FInterchangeDnaModule::ImportSync

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/InterchangeDnaModule.cpp, строка 469 · function

```
USkeletalMesh * FInterchangeDnaModule::ImportSync(const FString & InNewRigAssetName,const FString & InNewRigPath,TSharedPtr<IDNAReader> InDNAReader,TSoftObjectPtr<USkeleton> InSkeleton,const FDNAConfig & DNAConfig)
```

AST · строки 469–539

```
471 Объявляет — USkeletalMesh* ImportedMesh = nullptr;
473 Если (InDNAReader)
476   Объявляет — FString DnaTempPath = FPaths::CreateTempFilename( FPlatformProcess::UserTempDir(), *InDNAReader->GetName(), TEXT(".mhdna"));
480   Вызывает WriteDNAToFile(InDNAReader.Get(), EDNADataLayer::All, DnaTempPath)
482   Если (FPaths::FileExists(DnaTempPath))
484     Объявляет — UE::Interchange::FScopedSourceData ScopedSourceData(DnaTempPath);
485     Объявляет — UInterchangeSourceData* SourceData = ScopedSourceData.GetSourceData();
486     Объявляет — UDNAConfigHolder* DNAConfigHolder = NewObject<UDNAConfigHolder>(SourceData);
487     Записывает в DNAConfigHolder->Config значение DNAConfig
488     Вызывает SourceData->SetContextObjectByTag(TEXT("DNAConfig"), DNAConfigHolder)
490     Объявляет — FImportAssetParameters ImportAssetParameters;
491     Записывает в ImportAssetParameters.bIsAutomated значение true
492     Записывает в ImportAssetParameters.bFollowRedirectors значение false
493     Записывает в ImportAssetParameters.ReimportAsset значение nullptr
494     Записывает в ImportAssetParameters.bReplaceExisting значение true
495     Записывает в ImportAssetParameters.DestinationName значение InNewRigAssetName
497     Объявляет — const UMetaHumanSDKSettings* Settings = GetDefault<UMetaHumanSDKSettings>();
498     Объявляет — FSoftObjectPath PipelinePath = Settings->DefaultDNAPipelinePath;
500     Объявляет — UInterchangeGenericAssetsPipeline* PipeAsset = Cast<UInterchangeGenericAssetsPipeline>(PipelinePath.TryLoad());
502     Если (!PipeAsset)
504       Объявляет — const FText Message = LOCTEXT("InterchangeDNAImportPipeAssetMissing", "Failed to get Interchange Asset Pipeline for DNA to SKM conversion.");
505       Вызывает UE_LOGFMT(LogInterchangeDNA, Error, "{}", *Message.ToString())
506       Возвращает nullptr
509     Записывает в PipeAsset->MeshPipeline->bCreatePhysicsAsset значение false
511     Если (!InSkeleton.IsNull() && InSkeleton.LoadSynchronous() != nullptr)
513       Записывает в PipeAsset->CommonSkeletalMeshesAndAnimationsProperties->Skeleton значение InSkeleton
514       Записывает в PipeAsset->CommonSkeletalMeshesAndAnimationsProperties->bAddCurveMetadataToSkeleton значение false
517     Объявляет — FSoftObjectPath AssetPipeline = FSoftObjectPath(PipeAsset);
518     Вызывает ImportAssetParameters.OverridePipelines.Add(AssetPipeline)
519     Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
521     Объявляет — UE::Interchange::FAssetImportResultRef ImportRes = InterchangeManager.ImportAssetWithResult( InNewRigPath, ScopedSourceData.GetSourceData(), ImportAssetParameters);
524     Перебор — for (UObject* Object : ImportRes->GetImportedObjects())
526       Если (USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(Object))
528         Записывает в ImportedMesh значение SkelMesh
529         Выходит из ближайшего цикла или switch — break;
534     Вызывает IFileManager::Get().Delete(*DnaTempPath)
538 Возвращает ImportedMesh
```

<a id="sym-505723"></a>

## UDNAMeshVertexColorDataAsset::GetColorByMeshAndIndex

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanDNAImportColorMap.h, строка 32 · function

```
FLinearColor UDNAMeshVertexColorDataAsset::GetColorByMeshAndIndex(const FString & InMeshName,int32 InVertexId) const
```

AST · строки 32–43

```
34 Перебор — for (const FMeshVertexColorData& Entry : MeshColorEntries)
36   Если (Entry.MeshName == InMeshName && Entry.Colors.IsValidIndex(InVertexId))
38     Возвращает Entry.Colors[InVertexId]
42 Возвращает FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-505724"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(InterchangeDNATranslator)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-505725"></a>

## NeutralJointTransformer::~NeutralJointTransformer

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 108 · prototype

```
NeutralJointTransformer::~NeutralJointTransformer()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-505726"></a>

## NeutralJointTransformer::Transform

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 110 · prototype

```
FTransform NeutralJointTransformer::Transform(TSharedPtr<IDNAReader> DNAReader,uint16 JointIndex,const FTransform & InverseHierarchyTransform)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-505727"></a>

## LegacyJointTransformer::Transform

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 115 · function

```
FTransform LegacyJointTransformer::Transform(TSharedPtr<IDNAReader> DNAReader,uint16 JointIndex,const FTransform & InverseHierarchyTransform)
```

AST · строки 115–149

```
117 Объявляет — const int32 ParentIndex = DNAReader->GetJointParentIndex(JointIndex);
118 Объявляет — const bool bIsRootNode = JointIndex == ParentIndex;
120 Объявляет — FTransform LocalTransform = FTransform::Identity;
121 Объявляет — FVector JointTranslation = DNAReader->GetNeutralJointTranslation(JointIndex);
122 Объявляет — FVector JointRotation = DNAReader->GetNeutralJointRotation(JointIndex);
123 Объявляет — FRotator Rotation(JointRotation.X, JointRotation.Y, JointRotation.Z);
124 Вызывает LocalTransform.SetTranslation(JointTranslation)
125 Вызывает LocalTransform.SetRotation(Rotation.Quaternion())
127 Если (bIsRootNode)
129   Объявляет — const FCoordinateSystem Coordinates = DNAReader->GetCoordinateSystem();
130   Объявляет — FTransform RootTransform;
131   Если (Coordinates.YAxis == EDirection::Up)
134     Записывает в RootTransform значение FTransform(FRotator(0.0f, 0.0f, 90.0f))
136   Иначе
136     Если (Coordinates.ZAxis == EDirection::Up)
139       Записывает в RootTransform значение FTransform::Identity
141     Иначе
143       Вызывает UE_LOGFMT(InterchangeDNATranslator, Error, "Trying to import a DNA file with an unsupported Up orientation")
145   Записывает в LocalTransform значение LocalTransform * RootTransform * InverseHierarchyTransform
148 Возвращает LocalTransform
```

<a id="sym-505728"></a>

## AdaptiveJointTransformer::Transform

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 155 · function

```
FTransform AdaptiveJointTransformer::Transform(TSharedPtr<IDNAReader> DNAReader,uint16 JointIndex,const FTransform & InverseHierarchyTransform)
```

AST · строки 155–176

```
157 Объявляет — const int32 ParentIndex = DNAReader->GetJointParentIndex(JointIndex);
158 Объявляет — const bool bIsRootNode = JointIndex == ParentIndex;
160 Объявляет — FTransform LocalTransform = FTransform::Identity;
161 Объявляет — const FVector JointTranslation = DNAReader->GetNeutralJointTranslation(JointIndex);
162 Объявляет — const FVector JointRotation = DNAReader->GetNeutralJointRotation(JointIndex);
163 Объявляет — const dna::Reader* LLDNAReader = DNAReader->Unwrap();
164 Объявляет — const dna::RotationUnit RotationUnit = LLDNAReader->getRotationUnit();
165 Объявляет — const dna::RotationSequence RotationSequence = LLDNAReader->getRotationSequence();
166 Объявляет — const dna::RotationSign RotationSign = LLDNAReader->getRotationSign();
167 Объявляет — const auto Angle2Rad = [RotationUnit](float Value) { return (RotationUnit == dna::RotationUnit::degrees) ? tdm::frad(tdm::fdeg(Value)) : tdm::frad(Value); };
168 Объявляет — const tdm::fquat Rotation(tdm::frad3(Angle2Rad(JointRotation.X), Angle2Rad(JointRotation.Y), Angle2Rad(JointRotation.Z)), RotationSequence, RotationSign);
169 Вызывает LocalTransform.SetRotation(FQuat(Rotation.x, Rotation.y, Rotation.z, Rotation.w))
170 Вызывает LocalTransform.SetTranslation(JointTranslation)
171 Если (bIsRootNode)
173   Записывает в LocalTransform значение LocalTransform * InverseHierarchyTransform
175 Возвращает LocalTransform
```

<a id="sym-505729"></a>

## AdaptiveJointTransformer::Transform::__anon81a174000102

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 167 · function

```
AdaptiveJointTransformer::Transform::__anon81a174000102(float Value)
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — [RotationUnit]
167 Возвращает (RotationUnit == dna::RotationUnit::degrees) ? tdm::frad(tdm::fdeg(Value)) : tdm::frad(Value)
```

<a id="sym-505730"></a>

## UMetaHumanInterchangeDnaTranslator::UMetaHumanInterchangeDnaTranslator

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 180 · function

```
UMetaHumanInterchangeDnaTranslator::UMetaHumanInterchangeDnaTranslator()
```

AST · строки 180–182

```
181 Пустое тело функции.
```

<a id="sym-505731"></a>

## UMetaHumanInterchangeDnaTranslator::ReleaseSource

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 184 · function

```
void UMetaHumanInterchangeDnaTranslator::ReleaseSource()
```

AST · строки 184–186

```
185 Пустое тело функции.
```

<a id="sym-505732"></a>

## UMetaHumanInterchangeDnaTranslator::ImportFinish

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 188 · function

```
void UMetaHumanInterchangeDnaTranslator::ImportFinish()
```

AST · строки 188–190

```
189 Пустое тело функции.
```

<a id="sym-505733"></a>

## UMetaHumanInterchangeDnaTranslator::IsThreadSafe

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 192 · function

```
bool UMetaHumanInterchangeDnaTranslator::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–196

```
195 Возвращает false
```

<a id="sym-505734"></a>

## UMetaHumanInterchangeDnaTranslator::GetTranslatorType

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 198 · function

```
EInterchangeTranslatorType UMetaHumanInterchangeDnaTranslator::GetTranslatorType() const
```

AST · строки 198–201

```
200 Возвращает EInterchangeTranslatorType::Assets
```

<a id="sym-505735"></a>

## UMetaHumanInterchangeDnaTranslator::GetSupportedAssetTypes

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 203 · function

```
EInterchangeTranslatorAssetType UMetaHumanInterchangeDnaTranslator::GetSupportedAssetTypes() const
```

AST · строки 203–207

```
206 Возвращает EInterchangeTranslatorAssetType::Meshes
```

<a id="sym-505736"></a>

## UMetaHumanInterchangeDnaTranslator::GetSupportedFormats

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 209 · function

```
TArray<FString> UMetaHumanInterchangeDnaTranslator::GetSupportedFormats() const
```

AST · строки 209–212

```
211 Возвращает TArray<FString>()
```

<a id="sym-505737"></a>

## UMetaHumanInterchangeDnaTranslator::CanImportSourceData

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 214 · function

```
bool UMetaHumanInterchangeDnaTranslator::CanImportSourceData(const UInterchangeSourceData * InSourceData) const
```

AST · строки 214–218

```
216 Объявляет — const FString Extension = FPaths::GetExtension(InSourceData->GetFilename());
217 Возвращает Extension.Equals(TEXT("mhdna"), ESearchCase::IgnoreCase)
```

<a id="sym-505738"></a>

## UMetaHumanInterchangeDnaTranslator::Translate

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 220 · function

```
bool UMetaHumanInterchangeDnaTranslator::Translate(UInterchangeBaseNodeContainer & NodeContainer) const
```

AST · строки 220–481

```
223 Объявляет — FString FilePath = GetSourceData()->GetFilename();
224 Если (!FPaths::FileExists(FilePath))
226   Вызывает UE_LOGFMT(InterchangeDNATranslator, Error, "Temporary DNA file {FilePath} does not exist.", *FilePath)
227   Возвращает false
230 Объявляет — TUniquePtr<NeutralJointTransformer> JointTransformer;
231 Объявляет — UDNAConfigHolder* DNAConfigHolder = Cast<UDNAConfigHolder>(GetSourceData()->GetContextObjectByTag(TEXT("DNAConfig")));
232 Если (DNAConfigHolder == nullptr)
234   Вызывает UE_LOGFMT(InterchangeDNATranslator, Error, "DNAConfigHolder was not set on SourceData before invoking MetaHuman DNA translator.")
235   Возвращает false
238 Объявляет — FDNAConfig DstDNAConfig = DNAConfigHolder->Config;
239 Объявляет — TArray<uint8> DNADataAsBuffer;
240 Если (FFileHelper::LoadFileToArray(DNADataAsBuffer, *FilePath))
242   Объявляет — const FDNAConfig LegacyDNAConfig = FDNAConfig::Legacy();
243   Если (DstDNAConfig.CoordinateSystem == LegacyDNAConfig.CoordinateSystem && DstDNAConfig.RotationSequence == LegacyDNAConfig.RotationSequence && DstDNAConfig.RotationSign == LegacyDNAConfig.RotationSign && DstDNAConfig.FaceWindingOrder == LegacyDNAConfig.FaceWindingOrder)
248     Записывает в DNAReader значение ReadDNAFromBuffer(&DNADataAsBuffer)
249     Записывает в JointTransformer значение MakeUnique<LegacyJointTransformer>()
251   Иначе
253     Записывает в DNAReader значение LoadDNAFromBuffer(&DNADataAsBuffer, DstDNAConfig)
254     Записывает в JointTransformer значение MakeUnique<AdaptiveJointTransformer>()
258 Если (DNAReader == nullptr)
260   Вызывает UE_LOGFMT(InterchangeDNATranslator, Error, "Failed to load temporary DNA file at {FilePath}.", *FilePath)
261   Возвращает false
264 Объявляет — uint16 MeshCount = DNAReader->GetMeshCount();
267 Объявляет — TArray<TPair<FString, FString>> MaterialSlots;
268 Вызывает MaterialSlots.Reserve(MeshCount)
269 Объявляет — FString MaterialName;
270 Цикл — for (int16 MaterialIndex = 0; MaterialIndex < MeshCount; MaterialIndex++)
273   Объявляет — const FString MeshName = DNAReader->GetMeshName(MaterialIndex);
274   Если (UE::MetaHuman::MaterialSlotsMapping.Contains(MeshName))
276     Записывает в MaterialName значение UE::MetaHuman::MaterialSlotsMapping[MeshName]
278   Иначе
280     Записывает в MaterialName значение DNAReader->GetMeshName(MaterialIndex) + TEXT("_shader")
282   Объявляет — FString NodeUid = TEXT("\\Material\\") + MaterialName;
283   Вызывает MaterialSlots.Add({ MaterialName, NodeUid })
286 Объявляет — int32 LODCount = DNAReader->GetLODCount();
287 Цикл — for (int32 LODIndex = 0; LODIndex < LODCount; LODIndex++)
289   Объявляет — TArrayView<const uint16> LODMeshIndices = DNAReader->GetMeshIndicesForLOD(LODIndex);
290   Цикл — for (int16 LODMeshIndex = 0; LODMeshIndex < LODMeshIndices.Num(); LODMeshIndex++)
292     Объявляет — int32 MeshIndex = LODMeshIndices[LODMeshIndex];
294     Объявляет — const FString MeshName = DNAReader->GetMeshName(MeshIndex);
295     Объявляет — const FString MeshUniqueId = TEXT("\\Mesh\\") + MeshName;
297     Объявляет — const UInterchangeMeshNode* ExistingMeshNode = Cast<UInterchangeMeshNode>(NodeContainer.GetNode(MeshUniqueId));
298     Объявляет — UInterchangeMeshNode* MeshNode = nullptr;
299     Если (ExistingMeshNode)
302       Переходит к следующей итерации — continue;
305     Записывает в MeshNode значение NewObject<UInterchangeMeshNode>(&NodeContainer, NAME_None)
306     Если (!ensure(MeshNode))
308       Вызывает UE_LOGFMT(InterchangeDNATranslator, Error, "Mesh node allocation failed when importing DNA.")
309       Возвращает false
312     Вызывает NodeContainer.SetupNode(MeshNode, MeshUniqueId, MeshName, EInterchangeNodeContainerType::TranslatedAsset)
313     Вызывает MeshNode->SetSkinnedMesh(true)
316     Объявляет — const int32 MeshVertexCount = DNAReader->GetVertexPositionCount(MeshIndex);
317     Если (MeshVertexCount > 0)
319       Объявляет — TArray<FString> JointNodeUniqueIDs;
320       Цикл — for (int32 VertexIndex = 0; VertexIndex < MeshVertexCount; VertexIndex++)
322         Объявляет — TArrayView<const uint16> SkinJointIndices = DNAReader->GetSkinWeightsJointIndices(MeshIndex, VertexIndex);
324         Вызывает JointNodeUniqueIDs.Reserve(JointNodeUniqueIDs.Num() + SkinJointIndices.Num())
325         Перебор — for (int32 JointIndex : SkinJointIndices)
327           Объявляет — FString JointUid = GetJointHierarchyName(DNAReader, JointIndex);
328           Если (!JointNodeUniqueIDs.Contains(JointUid))
330             Вызывает JointNodeUniqueIDs.Add(JointUid)
331             Вызывает MeshNode->SetSkeletonDependencyUid(JointUid)
338     Если (MaterialSlots.IsValidIndex(MeshIndex))
340       Вызывает MeshNode->SetSlotMaterialDependencyUid(MaterialSlots[MeshIndex].Key, MaterialSlots[MeshIndex].Value)
343     Объявляет — FString PayLoadKey = MeshUniqueId;
344     Если (ensure(!PayloadContexts.Contains(PayLoadKey)))
346       Объявляет — TSharedPtr<FDnaMeshPayloadContext> DnaMeshPayload = MakeShared<FDnaMeshPayloadContext>();
347       Записывает в DnaMeshPayload->bIsSkinnedMesh значение MeshNode->IsSkinnedMesh()
348       Записывает в DnaMeshPayload->DnaLodIndex значение LODIndex
349       Записывает в DnaMeshPayload->DnaMeshIndex значение MeshIndex
350       Вызывает PayloadContexts.Add(PayLoadKey, DnaMeshPayload)
352     Вызывает MeshNode->SetPayLoadKey(PayLoadKey, EInterchangeMeshPayLoadType::SKELETAL)
355     Объявляет — const int32 MorphTargetCount = DNAReader->GetBlendShapeTargetCount(MeshIndex);
356     Цикл — for (int32 MorphTargetIndex = 0; MorphTargetIndex < MorphTargetCount; ++MorphTargetIndex)
359       Объявляет — const uint16 ChannelIndex = DNAReader->GetBlendShapeChannelIndex(MeshIndex, MorphTargetIndex);
360       Объявляет — const FString BlendShapeStr = DNAReader->GetBlendShapeChannelName(ChannelIndex);
361       Объявляет — const FString ShapeName = MeshName + TEXT("__") + BlendShapeStr;
363       Объявляет — FString MorphTargetAttributeName = ShapeName;
364       Объявляет — FString MorphTargetUniqueID = TEXT("\\Shape\\") + ShapeName;
365       Объявляет — const UInterchangeMeshNode* ExistingMorphTargetNode = Cast<const UInterchangeMeshNode>(NodeContainer.GetNode(MorphTargetUniqueID));
366       Если (!ExistingMorphTargetNode)
368         Объявляет — UInterchangeMeshNode* MorphTargetNode = NewObject<UInterchangeMeshNode>(&NodeContainer, NAME_None);
369         Вызывает NodeContainer.SetupNode(MorphTargetNode, MorphTargetUniqueID, MorphTargetAttributeName, EInterchangeNodeContainerType::TranslatedAsset)
370         Объявляет — const bool bIsMorphTarget = true;
371         Вызывает MorphTargetNode->SetMorphTarget(bIsMorphTarget)
372         Вызывает MorphTargetNode->SetMorphTargetName(ShapeName)
374         Объявляет — FString MorphTargetPayLoadKey = MorphTargetUniqueID;
375         Если (ensure(!PayloadContexts.Contains(MorphTargetPayLoadKey)))
377           Объявляет — TSharedPtr<FDnaMorphTargetPayloadContext> DnaMorphTargetPayload = MakeShared<FDnaMorphTargetPayloadContext>();
378           Записывает в DnaMorphTargetPayload->DnaMeshIndex значение MeshIndex
379           Записывает в DnaMorphTargetPayload->DnaMorphTargetIndex значение MorphTargetIndex
380           Записывает в DnaMorphTargetPayload->DnaChannelIndex значение ChannelIndex
381           Вызывает PayloadContexts.Add(MorphTargetPayLoadKey, DnaMorphTargetPayload)
383         Вызывает MorphTargetNode->SetPayLoadKey(MorphTargetPayLoadKey, EInterchangeMeshPayLoadType::MORPHTARGET)
386       Вызывает MeshNode->SetMorphTargetDependencyUid(MorphTargetUniqueID)
393 Объявляет — UInterchangeSceneNode* RootNode = NewObject<UInterchangeSceneNode>(&NodeContainer, NAME_None);
394 Объявляет — const FString RootNodeUid = TEXT("RootNode");
395 Объявляет — const FString RootNodeName = RootNodeUid;
396 Вызывает NodeContainer.SetupNode(RootNode, RootNodeUid, RootNodeName, EInterchangeNodeContainerType::TranslatedScene)
398 Объявляет — UInterchangeSceneNode* CurrentMeshNode = NewObject<UInterchangeSceneNode>(&NodeContainer, NAME_None);
399 Объявляет — const FString MeshNodeName = DNAReader->GetName();
400 Объявляет — const FString MeshNodeUid = RootNodeUid + "." + MeshNodeName;
401 Вызывает NodeContainer.SetupNode(CurrentMeshNode, MeshNodeUid, MeshNodeName, EInterchangeNodeContainerType::TranslatedScene, RootNode->GetUniqueID())
403 Объявляет — UInterchangeMeshLODContainerNode* LODContainerNode = NewObject<UInterchangeMeshLODContainerNode>(&NodeContainer, NAME_None);
404 Объявляет — const FString LODGroupUid = MeshNodeUid + TEXT("_LODGroup");
405 Объявляет — const FString LODGroupName = MeshNodeName + TEXT("_LODGroup");
406 Вызывает NodeContainer.SetupNode(LODContainerNode, LODGroupUid, LODGroupName, EInterchangeNodeContainerType::TranslatedAsset)
407 Вызывает CurrentMeshNode->SetCustomAssetInstanceUid(LODGroupUid)
409 Объявляет — TSet<FString> UniqueLODMeshEntryTracker;
410 Цикл — for (int32 LODIndex = 0; LODIndex < LODCount; LODIndex++)
413   Объявляет — TArrayView<const uint16> LODMeshIndices = DNAReader->GetMeshIndicesForLOD(LODIndex);
414   Цикл — for (int16 LODMeshIndex = 0; LODMeshIndex < LODMeshIndices.Num(); LODMeshIndex++)
416     Объявляет — int32 MeshIndex = LODMeshIndices[LODMeshIndex];
417     Объявляет — const FString NodeName = DNAReader->GetMeshName(MeshIndex);
418     Объявляет — const FString UniqueEntryTrackerUid = LODGroupUid + "." + NodeName;
420     Если (UniqueLODMeshEntryTracker.Contains(UniqueEntryTrackerUid))
423       Переходит к следующей итерации — continue;
426     Вызывает UniqueLODMeshEntryTracker.Add(UniqueEntryTrackerUid)
429     Объявляет — const FString MeshUniqueID = TEXT("\\Mesh\\") + NodeName;
430     Объявляет — const UInterchangeBaseNode* MeshNode = NodeContainer.GetNode(MeshUniqueID);
431     Если (MeshNode)
433       Вызывает LODContainerNode->AddMeshForLODIndex(LODIndex, MeshUniqueID, FTransform::Identity)
437     Если (MaterialSlots.IsValidIndex(MeshIndex))
439       Вызывает CurrentMeshNode->SetSlotMaterialDependencyUid(MaterialSlots[MeshIndex].Key, MaterialSlots[MeshIndex].Value)
447 Объявляет — FTransform CombinedMissingJointTransform = FTransform::Identity;
448 Объявляет — int32 JointCount = DNAReader->GetJointCount();
449 Объявляет — FString JointRoot = MeshNodeUid;
450 Если (JointCount > 0 && UE::MetaHuman::DNAMissingJoints.Num() > 0 && DNAReader->GetJointName(0) != UE::MetaHuman::DNAMissingJoints[0])
452   Записывает в JointRoot значение AddDNAMissingJoints(NodeContainer, MeshNodeUid, CombinedMissingJointTransform, DstDNAConfig)
454 Объявляет — const FTransform AbsoluteSpine3Inverse = CombinedMissingJointTransform.Inverse();
456 Цикл — for (int32 JointIndex = 0; JointIndex < JointCount; JointIndex++)
458   Объявляет — FString NodeName = DNAReader->GetJointName(JointIndex);
459   Объявляет — FString NodeUniqueID = GetJointHierarchyName(DNAReader, JointIndex);
460   Объявляет — int32 ParentIndex = DNAReader->GetJointParentIndex(JointIndex);
461   Объявляет — const bool bIsRootNode = JointIndex == ParentIndex;
463   Объявляет — UInterchangeJointNode* JointNode = NewObject<UInterchangeJointNode>(&NodeContainer, NAME_None);
464   Если (!ensure(JointNode))
466     Вызывает UE_LOGFMT(InterchangeDNATranslator, Error, "Scene (joint) node allocation failed when importing DNA.")
467     Возвращает false
471   Вызывает NodeContainer.SetupNode(JointNode, NodeUniqueID, NodeName, EInterchangeNodeContainerType::TranslatedScene, !bIsRootNode ? GetJointHierarchyName(DNAReader, ParentIndex) : JointRoot)
473   Объявляет — FTransform LocalTransform = JointTransformer->Transform(DNAReader, JointIndex, AbsoluteSpine3Inverse);
474   Вызывает JointNode->SetCustomLocalTransform(&NodeContainer, LocalTransform)
475   Вызывает JointNode->SetTimeZeroLocalTransform(&NodeContainer, LocalTransform)
476   Вызывает JointNode->SetBindPoseLocalTransform(&NodeContainer, LocalTransform)
477   Вызывает JointNode->SetDisplayLabel(NodeName)
480 Возвращает true
```

<a id="sym-505739"></a>

## UMetaHumanInterchangeDnaTranslator::GetJointHierarchyName

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 483 · function

```
FString UMetaHumanInterchangeDnaTranslator::GetJointHierarchyName(TSharedPtr<IDNAReader> InDNAReader,int32 JointIndex) const
```

AST · строки 483–511

```
485 Объявляет — TArray<FString> UniqueIDTokens;
486 Объявляет — int32 ParentIndex = JointIndex;
487 Тело цикла — do
489   Вызывает UniqueIDTokens.Add(InDNAReader->GetJointName(ParentIndex))
490   Записывает в JointIndex значение ParentIndex
491   Записывает в ParentIndex значение InDNAReader->GetJointParentIndex(ParentIndex)
487 Условие продолжения — (ParentIndex != JointIndex)
496 Цикл — for (auto it = UE::MetaHuman::DNAMissingJoints.rbegin(); it != UE::MetaHuman::DNAMissingJoints.rend(); ++it)
498   Вызывает UniqueIDTokens.Add(*it)
501 Объявляет — FString UniqueID;
502 Цикл — for (int32 TokenIndex = UniqueIDTokens.Num() - 1; TokenIndex >= 0; TokenIndex--)
504   Обновляет UniqueID операцией += с UniqueIDTokens[TokenIndex]
505   Если (TokenIndex > 0)
507     Обновляет UniqueID операцией += с TEXT(".")
510 Возвращает UniqueID
```

<a id="sym-505740"></a>

## UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 513 · function

```
FString UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints(UInterchangeBaseNodeContainer & NodeContainer,const FString & InLastNodeId,FTransform & OutCombinedTransform,const FDNAConfig & DNAConfig) const
```

AST · строки 513–639

```
515 Объявляет — FString Hierarchy = "";
516 Объявляет — FString LastNodeId = InLastNodeId;
517 Объявляет — TMap<FString, FTransform> MissingTransforms;
525 Объявляет — FTransform Pelvis;
526 Объявляет — FRotator Rotation(87.947094, 90.0, 90.0);
527 Вызывает Pelvis.SetRotation(Rotation.Quaternion())
528 Вызывает Pelvis.SetTranslation(FVector(0.0, 2.094849, 87.070755))
530 Объявляет — FTransform Spine01;
531 Записывает в Rotation значение FRotator(-0.000213, 10.950073, 0.0)
532 Вызывает Spine01.SetRotation(Rotation.Quaternion())
533 Вызывает Spine01.SetTranslation(FVector(2.031172, -0.104403, 0.0))
535 Объявляет — FTransform Spine02;
536 Записывает в Rotation значение FRotator(0.0, -7.320824, 0.0)
537 Вызывает Spine02.SetRotation(Rotation.Quaternion())
538 Вызывает Spine02.SetTranslation(FVector(4.267596, 0.0, 0.0))
540 Объявляет — FTransform Spine03;
541 Записывает в Rotation значение FRotator(-0.000361, -9.506168, 0.0)
542 Вызывает Spine03.SetRotation(Rotation.Quaternion())
543 Вызывает Spine03.SetTranslation(FVector(6.75445, 0.0, 0.0))
546 Объявляет — const FDNAConfig UEDNAConfig;
547 Объявляет — const FDNAConfig LegacyDNAConfig = FDNAConfig::Legacy();
548 Объявляет — const bool IsUEConfig = (DNAConfig.CoordinateSystem == UEDNAConfig.CoordinateSystem && DNAConfig.RotationSequence == UEDNAConfig.RotationSequence && DNAConfig.RotationSign == UEDNAConfig.RotationSign && DNAConfig.FaceWindingOrder == UEDNAConfig.FaceWindingOrder);
552 Объявляет — const bool IsLegacyConfig = (DNAConfig.CoordinateSystem == LegacyDNAConfig.CoordinateSystem && DNAConfig.RotationSequence == LegacyDNAConfig.RotationSequence && DNAConfig.RotationSign == LegacyDNAConfig.RotationSign && DNAConfig.FaceWindingOrder == LegacyDNAConfig.FaceWindingOrder);
557 Если (!IsUEConfig && !IsLegacyConfig)
559   Объявляет — const FDNAConfig SrcDNAConfig = UEDNAConfig;
560   Объявляет — const auto AxisDir = [](EDirection Axis) { return static_cast<tdm::axis_dir>(Axis); };
564   Объявляет — const auto CoordSys = [AxisDir](FCoordinateSystem InSys) { tdm::coord_sys OutSys = {AxisDir(InSys.XAxis), AxisDir(InSys.YAxis), AxisDir(InSys.ZAxis)}; return OutSys; };
569   Объявляет — const auto RotSeq = [](ERotationSequence Seq) { return static_cast<tdm::rot_seq>(Seq); };
573   Объявляет — const auto RotDir = [](ERotationDirection Dir) { return Dir == ERotationDirection::Negative ? tdm::rot_dir::negative : tdm::rot_dir::positive; };
577   Объявляет — const auto RotSign = [RotDir](FRotationSign Sign) { return tdm::rot_sign{ RotDir(Sign.XAxis), RotDir(Sign.YAxis), RotDir(Sign.ZAxis) }; };
582   Объявляет — const auto ConvertBone = [CoordSys, RotSeq, RotSign, SrcDNAConfig, DNAConfig](FTransform& BoneTransform) { const tdm::coord_sys SrcSys = CoordSys(SrcDNAConfig.CoordinateSystem); const tdm::coord_sys DstSys = CoordSys(DNAConfig.CoordinateSystem); // Convert translation const FVector BoneSrcTranslation = BoneTransform.GetTranslation(); const tdm::fvec3 DstTranslation = tdm::convert_position(tdm::fvec3{static_cast<float>(BoneSrcTranslation[0]), static_cast<float>(BoneSrcTranslation[1]), static_cast<float>(BoneSrcTranslation[2])}, SrcSys, DstSys); const FVector BoneDstTranslation = {DstTranslation[0], DstTranslation[1], DstTranslation[2]}; BoneTransform.SetTranslation(BoneDstTranslation); // Convert rotation const tdm::rot_seq SrcRotSeq = RotSeq(SrcDNAConfig.RotationSequence); const tdm::rot_sign SrcRotSigns = RotSign(SrcDNAConfig.RotationSign); const FQuat BoneSrcRotation = BoneTransform.GetRotation(); const tdm::frad3 SrcRotation = tdm::fquat(BoneSrcRotation.X, BoneSrcRotation.Y, BoneSrcRotation.Z, BoneSrcRotation.W).euler(SrcRotSeq, SrcRotSigns); const tdm::rot_seq DstRotSeq = RotSeq(DNAConfig.RotationSequence); const tdm::rot_sign DstRotSigns = RotSign(DNAConfig.RotationSign); const tdm::frad3 DstRotation = tdm::convert_rotation(SrcRotation, SrcSys, SrcRotSeq, SrcRotSigns, DstSys, DstRotSeq, DstRotSigns); const tdm::fquat DstRotationQuat(DstRotation, DstRotSeq, DstRotSigns); BoneTransform.SetRotation(FQuat(DstRotationQuat.x, DstRotationQuat.y, DstRotationQuat.z, DstRotationQuat.w)); };
603   Вызывает ConvertBone(Pelvis)
604   Вызывает ConvertBone(Spine01)
605   Вызывает ConvertBone(Spine02)
606   Вызывает ConvertBone(Spine03)
609 Вызывает MissingTransforms.Add("pelvis", Pelvis)
610 Вызывает MissingTransforms.Add("spine_01", Spine01)
611 Вызывает MissingTransforms.Add("spine_02", Spine02)
612 Вызывает MissingTransforms.Add("spine_03", Spine03)
614 Записывает в OutCombinedTransform значение Spine03 * Spine02 * Spine01 * Pelvis
616 Перебор — for (const FString& MissingJoint : UE::MetaHuman::DNAMissingJoints)
618   Записывает в Hierarchy значение Hierarchy.IsEmpty() ? MissingJoint : Hierarchy + "." + MissingJoint
619   Объявляет — UInterchangeJointNode* JointNode = NewObject<UInterchangeJointNode>(&NodeContainer, NAME_None);
620   Вызывает NodeContainer.SetupNode(JointNode, Hierarchy, MissingJoint, EInterchangeNodeContainerType::TranslatedScene, LastNodeId)
622   Вызывает JointNode->SetDisplayLabel(MissingJoint)
623   Вызывает JointNode->SetCustomLocalTransform(&NodeContainer, FTransform::Identity)
625   Записывает в LastNodeId значение Hierarchy
626   Объявляет — FTransform DNATransform = FTransform::Identity;
628   Если (MissingTransforms.Contains(MissingJoint))
630     Записывает в DNATransform значение *MissingTransforms.Find(MissingJoint)
633   Вызывает JointNode->SetCustomLocalTransform(&NodeContainer, DNATransform)
634   Вызывает JointNode->SetTimeZeroLocalTransform(&NodeContainer, DNATransform)
635   Вызывает JointNode->SetBindPoseLocalTransform(&NodeContainer, DNATransform)
638 Возвращает LastNodeId
```

<a id="sym-505741"></a>

## UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints::__anon81a174000202

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 561 · function

```
UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints::__anon81a174000202(EDirection Axis)
```

Лямбда AST · строки 561–563

```
560 Захват лямбды — []
562 Возвращает static_cast<tdm::axis_dir>(Axis)
```

<a id="sym-505742"></a>

## UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints::__anon81a174000302

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 565 · function

```
UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints::__anon81a174000302(FCoordinateSystem InSys)
```

Лямбда AST · строки 565–568

```
564 Захват лямбды — [AxisDir]
566 Объявляет — tdm::coord_sys OutSys = {AxisDir(InSys.XAxis), AxisDir(InSys.YAxis), AxisDir(InSys.ZAxis)};
567 Возвращает OutSys
```

<a id="sym-505743"></a>

## UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints::__anon81a174000402

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 570 · function

```
UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints::__anon81a174000402(ERotationSequence Seq)
```

Лямбда AST · строки 570–572

```
569 Захват лямбды — []
571 Возвращает static_cast<tdm::rot_seq>(Seq)
```

<a id="sym-505744"></a>

## UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints::__anon81a174000502

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 574 · function

```
UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints::__anon81a174000502(ERotationDirection Dir)
```

Лямбда AST · строки 574–576

```
573 Захват лямбды — []
575 Возвращает Dir == ERotationDirection::Negative ? tdm::rot_dir::negative : tdm::rot_dir::positive
```

<a id="sym-505745"></a>

## UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints::__anon81a174000602

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 578 · function

```
UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints::__anon81a174000602(FRotationSign Sign)
```

Лямбда AST · строки 578–580

```
577 Захват лямбды — [RotDir]
579 Возвращает tdm::rot_sign{ RotDir(Sign.XAxis), RotDir(Sign.YAxis), RotDir(Sign.ZAxis) }
```

<a id="sym-505746"></a>

## UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints::__anon81a174000702

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 583 · function

```
UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints::__anon81a174000702(FTransform& BoneTransform)
```

Лямбда AST · строки 583–602

```
582 Захват лямбды — [CoordSys, RotSeq, RotSign, SrcDNAConfig, DNAConfig]
584 Объявляет — const tdm::coord_sys SrcSys = CoordSys(SrcDNAConfig.CoordinateSystem);
585 Объявляет — const tdm::coord_sys DstSys = CoordSys(DNAConfig.CoordinateSystem);
587 Объявляет — const FVector BoneSrcTranslation = BoneTransform.GetTranslation();
588 Объявляет — const tdm::fvec3 DstTranslation = tdm::convert_position(tdm::fvec3{static_cast<float>(BoneSrcTranslation[0]), static_cast<float>(BoneSrcTranslation[1]), static_cast<float>(BoneSrcTranslation[2])}, SrcSys, DstSys);
589 Объявляет — const FVector BoneDstTranslation = {DstTranslation[0], DstTranslation[1], DstTranslation[2]};
590 Вызывает BoneTransform.SetTranslation(BoneDstTranslation)
592 Объявляет — const tdm::rot_seq SrcRotSeq = RotSeq(SrcDNAConfig.RotationSequence);
593 Объявляет — const tdm::rot_sign SrcRotSigns = RotSign(SrcDNAConfig.RotationSign);
594 Объявляет — const FQuat BoneSrcRotation = BoneTransform.GetRotation();
595 Объявляет — const tdm::frad3 SrcRotation = tdm::fquat(BoneSrcRotation.X, BoneSrcRotation.Y, BoneSrcRotation.Z, BoneSrcRotation.W).euler(SrcRotSeq, SrcRotSigns);
597 Объявляет — const tdm::rot_seq DstRotSeq = RotSeq(DNAConfig.RotationSequence);
598 Объявляет — const tdm::rot_sign DstRotSigns = RotSign(DNAConfig.RotationSign);
599 Объявляет — const tdm::frad3 DstRotation = tdm::convert_rotation(SrcRotation, SrcSys, SrcRotSeq, SrcRotSigns, DstSys, DstRotSeq, DstRotSigns);
600 Объявляет — const tdm::fquat DstRotationQuat(DstRotation, DstRotSeq, DstRotSigns);
601 Вызывает BoneTransform.SetRotation(FQuat(DstRotationQuat.x, DstRotationQuat.y, DstRotationQuat.z, DstRotationQuat.w))
```

<a id="sym-505747"></a>

## UMetaHumanInterchangeDnaTranslator::GetMeshPayloadData

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 641 · function

```
TOptional<UE::Interchange::FMeshPayloadData> UMetaHumanInterchangeDnaTranslator::GetMeshPayloadData(const FInterchangeMeshPayLoadKey & PayLoadKey,const UE::Interchange::FAttributeStorage & PayloadAttributes) const
```

AST · строки 641–662

```
643 Объявляет — using namespace UE::Interchange;
644 Объявляет — FTransform MeshGlobalTransform;
645 Вызывает PayloadAttributes.GetAttribute(UE::Interchange::FAttributeKey{ MeshPayload::Attributes::MeshGlobalTransform }, MeshGlobalTransform)
647 Объявляет — TOptional<UE::Interchange::FMeshPayloadData> Result;
648 Объявляет — UE::Interchange::FMeshPayloadData MeshPayLoadData;
650 Если (FetchMeshPayloadData(PayLoadKey.UniqueId, MeshGlobalTransform, MeshPayLoadData))
652   Если (!FStaticMeshOperations::ValidateAndFixData(MeshPayLoadData.MeshDescription, PayLoadKey.UniqueId))
654     Объявляет — UInterchangeResultError_Generic* ErrorResult = AddMessage<UInterchangeResultError_Generic>();
655     Записывает в ErrorResult->SourceAssetName значение SourceData ? SourceData->GetFilename() : FString()
656     Записывает в ErrorResult->Text значение LOCTEXT("GetMeshPayloadData_ValidateMeshDescriptionFail", "Invalid mesh data (NAN) was found and fix to zero. Mesh render can be bad.")
659   Вызывает Result.Emplace(MeshPayLoadData)
661 Возвращает Result
```

<a id="sym-505748"></a>

## UMetaHumanInterchangeDnaTranslator::FetchMeshPayloadData

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 664 · function

```
bool UMetaHumanInterchangeDnaTranslator::FetchMeshPayloadData(const FString & PayloadKey,const FTransform & MeshGlobalTransform,UE::Interchange::FMeshPayloadData & OutMeshPayloadData) const
```

AST · строки 664–682

```
666 Если (!DNAReader)
668   Объявляет — UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>();
669   Записывает в Message->Text значение LOCTEXT("FetchMeshPayloadInternal_DNAReader_isNULL", "Cannot fetch mesh payload because the DNA reader is null.")
670   Возвращает false
673 Если (!PayloadContexts.Contains(PayloadKey))
675   Объявляет — UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>();
676   Записывает в Message->Text значение LOCTEXT("CannotRetrievePayloadContext", "Cannot retrieve payload; payload key doesn't have any context.")
677   Возвращает false
680 Объявляет — TSharedPtr<FDnaPayloadContextBase>& PayloadContext = PayloadContexts.FindChecked(PayloadKey);
681 Возвращает PayloadContext->FetchMeshPayload(DNAReader, MeshGlobalTransform, OutMeshPayloadData)
```

<a id="sym-505749"></a>

## FDnaMeshPayloadContext::FetchMeshPayload

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 684 · function

```
bool FDnaMeshPayloadContext::FetchMeshPayload(TSharedPtr<IDNAReader> InDNAReader,const FTransform & MeshGlobalTransform,UE::Interchange::FMeshPayloadData & OutMeshPayloadData)
```

AST · строки 684–691

```
686 Если (FetchMeshPayloadInternal(InDNAReader, MeshGlobalTransform, OutMeshPayloadData.MeshDescription, OutMeshPayloadData.JointNames))
688   Возвращает true
690 Возвращает false
```

<a id="sym-505750"></a>

## FDnaMeshPayloadContext::FetchMeshPayloadInternal

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 693 · function

```
bool FDnaMeshPayloadContext::FetchMeshPayloadInternal(TSharedPtr<IDNAReader> InDNAReader,const FTransform & MeshGlobalTransform,FMeshDescription & OutMeshDescription,TArray<FString> & OutJointNames) const
```

AST · строки 693–745

```
695 Если (DnaMeshIndex != INDEX_NONE)
697   Вызывает PopulateStaticMeshDescription(OutMeshDescription, *InDNAReader.Get(), DnaMeshIndex)
700   Объявляет — FSkeletalMeshAttributes SkeletalMeshAttributes(OutMeshDescription);
701   Вызывает SkeletalMeshAttributes.Register(true)
704   Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = SkeletalMeshAttributes.GetVertexSkinWeights();
706   Объявляет — using namespace UE::AnimationCore;
707   Объявляет — TMap<FVertexID, TArray<FBoneWeight>> RawBoneWeights;
709   Объявляет — int32 NumSkinVerts = InDNAReader->GetVertexPositionCount(DnaMeshIndex);
710   Цикл — for (int32 SkinVert = 0; SkinVert < NumSkinVerts; ++SkinVert)
712     Объявляет — TArrayView<const uint16> JointIndices = InDNAReader->GetSkinWeightsJointIndices(DnaMeshIndex, SkinVert);
713     Объявляет — TArrayView<const float> VertexWeights = InDNAReader->GetSkinWeightsValues(DnaMeshIndex, SkinVert);
715     Объявляет — TArray<FBoneWeight> VertexBoneWeights;
716     Цикл — for (int32 JointIndexCtr = 0; JointIndexCtr < JointIndices.Num(); ++JointIndexCtr)
718       Объявляет — float SkinWeightValue = VertexWeights[JointIndexCtr];
719       Объявляет — int32 CurrentBoneIndex = JointIndices[JointIndexCtr];
721       Вызывает VertexBoneWeights.Add(FBoneWeight(CurrentBoneIndex, SkinWeightValue))
724     Вызывает RawBoneWeights.Add(SkinVert, VertexBoneWeights)
728   Перебор — for (const TTuple<FVertexID, TArray<FBoneWeight>>& Item : RawBoneWeights)
730     Вызывает VertexSkinWeights.Set(Item.Key, Item.Value)
733   Объявляет — int32 JointCount = InDNAReader->GetJointCount();
735   Цикл — for (int32 JointIndex = 0; JointIndex < JointCount; JointIndex++)
737     Объявляет — FString JointName = InDNAReader->GetJointName(JointIndex);
738     Вызывает OutJointNames.Add(JointName)
741   Возвращает true
744 Возвращает false
```

<a id="sym-505751"></a>

## FDnaMeshPayloadContext::PopulateStaticMeshDescription

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 747 · function

```
void FDnaMeshPayloadContext::PopulateStaticMeshDescription(FMeshDescription & OutMeshDescription,const IDNAReader & InDNAReader,const int32 InMeshIndex)
```

AST · строки 747–854

```
749 Объявляет — FStaticMeshAttributes Attributes(OutMeshDescription);
750 Вызывает Attributes.Register()
752 Вызывает OutMeshDescription.SuspendVertexInstanceIndexing()
753 Вызывает OutMeshDescription.SuspendEdgeIndexing()
754 Вызывает OutMeshDescription.SuspendPolygonIndexing()
755 Вызывает OutMeshDescription.SuspendPolygonGroupIndexing()
756 Вызывает OutMeshDescription.SuspendUVIndexing()
761 Объявляет — TArray<int32> VertexIndexMapping;
762 Объявляет — const int32 VertexIndexMappingNum = InDNAReader.GetVertexPositionCount(InMeshIndex);
763 Вызывает VertexIndexMapping.Init(0, VertexIndexMappingNum)
764 Цикл — for (int32 i = 0; i < VertexIndexMappingNum; i++)
764   Записывает в VertexIndexMapping[i] значение i
768 Объявляет — TVertexAttributesRef<FVector3f> MeshPositions = Attributes.GetVertexPositions();
769 Вызывает OutMeshDescription.ReserveNewVertices(VertexIndexMapping.Num())
770 Перебор — for (int32 ObjVertexIndex : VertexIndexMapping)
772   Объявляет — FVertexID VertexIndex = OutMeshDescription.CreateVertex();
773   Если (MeshPositions.GetRawArray().IsValidIndex(VertexIndex))
775     Объявляет — FVector3f& Position = Attributes.GetVertexPositions()[VertexIndex];
776     Записывает в Position значение FVector3f(InDNAReader.GetVertexPosition(InMeshIndex, ObjVertexIndex))
780 Вызывает OutMeshDescription.SetNumUVChannels(1)
781 Объявляет — TArray<int32> UVIndexMapping;
782 Объявляет — const int32 UVIndexMappingNum = InDNAReader.GetVertexTextureCoordinateCount(InMeshIndex);
783 Вызывает UVIndexMapping.Init(0, UVIndexMappingNum)
784 Цикл — for (int32 i = 0; i < UVIndexMappingNum; i++)
784   Записывает в UVIndexMapping[i] значение i
788 Объявляет — const int32 UVChannel = 0;
789 Вызывает OutMeshDescription.ReserveNewUVs(UVIndexMapping.Num())
790 Перебор — for (int32 ObjUVIndex : UVIndexMapping)
792   Объявляет — FUVID UVIndex = OutMeshDescription.CreateUV(UVChannel);
793   Объявляет — FTextureCoordinate ObjUV = InDNAReader.GetVertexTextureCoordinate(InMeshIndex, ObjUVIndex);
794   Записывает в Attributes.GetUVCoordinates(UVChannel)[UVIndex] значение FVector2f(ObjUV.U, ObjUV.V)
797 Объявляет — FPolygonGroupID PolygonGroupIndex = OutMeshDescription.CreatePolygonGroup();
798 Объявляет — const FString MeshName = InDNAReader.GetMeshName(InMeshIndex);
799 Объявляет — const FString MaterialName = UE::MetaHuman::MaterialSlotsMapping.Contains(MeshName) ? UE::MetaHuman::MaterialSlotsMapping[MeshName] : MeshName + TEXT("_shader");
800 Записывает в Attributes.GetPolygonGroupMaterialSlotNames()[PolygonGroupIndex] значение FName(MaterialName)
802 Объявляет — const int32 NumOfFaces = InDNAReader.GetFaceCount(InMeshIndex);
803 Вызывает OutMeshDescription.ReserveNewTriangles(NumOfFaces)
804 Вызывает OutMeshDescription.ReserveNewPolygons(NumOfFaces)
805 Объявляет — TArray<FVertexInstanceID, TInlineAllocator<8>> VertexInstanceIDs;
807 Объявляет — auto UVToUEBasis = [](const FVector2f& InVector) { return FVector2f(InVector.X, 1.0f - InVector.Y); };
812 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexColor = Attributes.GetVertexInstanceColors();
813 Объявляет — UDNAMeshVertexColorDataAsset* ColorAsset = LoadObject<UDNAMeshVertexColorDataAsset>(nullptr, FaceColorMaskAssetPath);
815 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumOfFaces; ++FaceIndex)
817   Вызывает VertexInstanceIDs.Reset()
818   Объявляет — TArray<FVertexInstanceID> VertexInstanceIds;
820   Объявляет — TArrayView<const uint32> FaceLayout = InDNAReader.GetFaceVertexLayoutIndices(InMeshIndex, FaceIndex);
821   Вызывает OutMeshDescription.ReserveNewVertexInstances(FaceLayout.Num())
823   Перебор — for (uint32 FaceLayoutIndex : FaceLayout)
825     Объявляет — FVertexLayout VertexData = InDNAReader.GetVertexLayout(InMeshIndex, FaceLayoutIndex);
827     Объявляет — FVertexID VertexID = Algo::BinarySearch(VertexIndexMapping, VertexData.Position);
828     Объявляет — FVertexInstanceID VertexInstanceID = OutMeshDescription.CreateVertexInstance(VertexID);
829     Вызывает VertexInstanceIDs.Add(VertexInstanceID)
831     Если (VertexData.Normal != INDEX_NONE)
833       Объявляет — FVector3f& Normal = Attributes.GetVertexInstanceNormals()[VertexInstanceID];
834       Записывает в Normal значение FVector3f(InDNAReader.GetVertexNormal(InMeshIndex, VertexData.Normal))
837     Если (VertexData.TextureCoordinate != INDEX_NONE)
839       Объявляет — auto ObjUVVal = InDNAReader.GetVertexTextureCoordinate(InMeshIndex, VertexData.TextureCoordinate);
840       Записывает в Attributes.GetVertexInstanceUVs()[VertexInstanceID] значение UVToUEBasis(FVector2f(ObjUVVal.U, ObjUVVal.V))
843     Записывает в VertexColor[VertexInstanceID] значение ColorAsset->GetColorByMeshAndIndex(MeshName, VertexID)
846   Вызывает OutMeshDescription.CreatePolygon(PolygonGroupIndex, VertexInstanceIDs)
849 Вызывает OutMeshDescription.ResumeVertexInstanceIndexing()
850 Вызывает OutMeshDescription.ResumeEdgeIndexing()
851 Вызывает OutMeshDescription.ResumePolygonIndexing()
852 Вызывает OutMeshDescription.ResumePolygonGroupIndexing()
853 Вызывает OutMeshDescription.ResumeUVIndexing()
```

<a id="sym-505752"></a>

## FDnaMeshPayloadContext::PopulateStaticMeshDescription::__anon81a174000802

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 808 · function

```
FDnaMeshPayloadContext::PopulateStaticMeshDescription::__anon81a174000802(const FVector2f& InVector)
```

Лямбда AST · строки 808–810

```
807 Захват лямбды — []
809 Возвращает FVector2f(InVector.X, 1.0f - InVector.Y)
```

<a id="sym-505753"></a>

## FDnaMorphTargetPayloadContext::FetchMeshPayload

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 856 · function

```
bool FDnaMorphTargetPayloadContext::FetchMeshPayload(TSharedPtr<IDNAReader> InDNAReader,const FTransform & MeshGlobalTransform,UE::Interchange::FMeshPayloadData & OutMeshPayloadData)
```

Возвращает результат FetchMeshPayloadInternal с аргументами InDNAReader, MeshGlobalTransform, OutMeshPayloadData.MeshDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–859

```
858 Возвращает FetchMeshPayloadInternal(InDNAReader, MeshGlobalTransform, OutMeshPayloadData.MeshDescription)
```

<a id="sym-505754"></a>

## FDnaMorphTargetPayloadContext::FetchMeshPayloadInternal

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Private/MetaHumanInterchangeDnaTranslator.cpp, строка 861 · function

```
bool FDnaMorphTargetPayloadContext::FetchMeshPayloadInternal(TSharedPtr<IDNAReader> InDNAReader,const FTransform & MeshGlobalTransform,FMeshDescription & OutMorphTargetMeshDescription) const
```

AST · строки 861–924

```
863 Если (DnaMeshIndex == INDEX_NONE)
865   Вызывает UE_LOGFMT(InterchangeDNATranslator, Error, "Unknown mesh index for morph target import.")
866   Возвращает false
869 Вызывает OutMorphTargetMeshDescription.Empty()
870 Объявляет — const FString MorphTargetName = InDNAReader->GetBlendShapeChannelName(DnaChannelIndex);
873 Объявляет — FSkeletalMeshAttributes MeshAttributes(OutMorphTargetMeshDescription);
874 Вызывает MeshAttributes.Register()
878 Вызывает OutMorphTargetMeshDescription.SuspendVertexIndexing()
881 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = MeshAttributes.GetVertexPositions();
883 Объявляет — int32 NumOfVerts = InDNAReader->GetVertexPositionCount(DnaMeshIndex);
884 Объявляет — const int32 VertexOffset = OutMorphTargetMeshDescription.Vertices().Num();
886 Вызывает check(VertexOffset == OutMorphTargetMeshDescription.Vertices().GetArraySize())
888 Вызывает OutMorphTargetMeshDescription.ReserveNewVertices(NumOfVerts)
889 Объявляет — TArray<FVertexID> VertexIDs;
890 Вызывает VertexIDs.Reserve(NumOfVerts)
891 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumOfVerts; ++VertexIndex)
893   Объявляет — const int32 RealVertexIndex = VertexOffset + VertexIndex;
895   Объявляет — FVertexID AddedVertexId = OutMorphTargetMeshDescription.CreateVertex();
896   Если (AddedVertexId.GetValue() != RealVertexIndex)
898     Вызывает UE_LOGFMT(InterchangeDNATranslator, Error, "Cannot create valid vertex for the morph target '{MorphTargetName}'.")
899     Возвращает false
902   Записывает в VertexPositions[AddedVertexId] значение FVector3f(InDNAReader->GetVertexPosition(DnaMeshIndex, VertexIndex))
903   Вызывает OutMorphTargetMeshDescription.CreateVertexInstance(AddedVertexId)
904   Вызывает VertexIDs.Add(AddedVertexId)
907 Объявляет — TArrayView<const uint32> BlendShapeVertexIndices = InDNAReader->GetBlendShapeTargetVertexIndices(DnaMeshIndex, DnaMorphTargetIndex);
908 Объявляет — const int32 DeltaCount = BlendShapeVertexIndices.Num();
910 Цикл — for (int32 DeltaIndex = 0; DeltaIndex < DeltaCount; ++DeltaIndex)
912   Объявляет — const int32 RealVertexIndex = VertexOffset + DeltaIndex;
913   Объявляет — const FVector3f DeltaPosition = FVector3f(InDNAReader->GetBlendShapeTargetDelta(DnaMeshIndex, DnaMorphTargetIndex, DeltaIndex));
915   Если (VertexIDs.IsValidIndex(BlendShapeVertexIndices[DeltaIndex]))
917     Объявляет — const FVertexID MorphTargetVertexID = VertexIDs[BlendShapeVertexIndices[DeltaIndex]];
918     Обновляет VertexPositions[MorphTargetVertexID] операцией += с DeltaPosition
921 Вызывает OutMorphTargetMeshDescription.ResumeVertexIndexing()
923 Возвращает true
```

<a id="sym-505755"></a>

## FInterchangeDnaModule::StartupModule

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/InterchangeDnaModule.h, строка 21 · prototype

```
UE_API void FInterchangeDnaModule::StartupModule()
```

[Разбор связанной реализации](symbols-0506.md#sym-505716)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-505756"></a>

## FInterchangeDnaModule::ShutdownModule

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/InterchangeDnaModule.h, строка 22 · prototype

```
UE_API void FInterchangeDnaModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0506.md#sym-505718)

<a id="sym-505757"></a>

## FInterchangeDnaModule::GetModule

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/InterchangeDnaModule.h, строка 24 · prototype

```
UE_API FInterchangeDnaModule & FInterchangeDnaModule::GetModule()
```

[Разбор связанной реализации](symbols-0506.md#sym-505719)

<a id="sym-505758"></a>

## FInterchangeDnaModule::SetSkelMeshDNAData

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/InterchangeDnaModule.h, строка 28 · prototype

```
UE_API void FInterchangeDnaModule::SetSkelMeshDNAData(TNotNull<class USkeletalMesh * > InSkelMesh,TSharedPtr<IDNAReader> InDNAReader)
```

[Разбор связанной реализации](symbols-0506.md#sym-505720)

Комментарий исходника

```
Set DNA asset user data and map joints for skeletal mesh
```

<a id="sym-505759"></a>

## FInterchangeDnaModule::CreateAndAttachDNAToSkeletalMesh

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/InterchangeDnaModule.h, строка 31 · prototype

```
UE_API void FInterchangeDnaModule::CreateAndAttachDNAToSkeletalMesh(TNotNull<class USkeletalMesh * > InSkelMesh,TSharedPtr<IDNAReader> InDNAReader)
```

[Разбор связанной реализации](symbols-0506.md#sym-505721)

Комментарий исходника

```
Create DNA Asset and attach it to skeletal mesh via DNAAssetUserData
```

<a id="sym-505760"></a>

## FInterchangeDnaModule::ImportSync

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/InterchangeDnaModule.h, строка 34 · prototype

```
UE_API class USkeletalMesh * FInterchangeDnaModule::ImportSync(const FString & InNewRigAssetName,const FString & InNewRigPath,TSharedPtr<IDNAReader> InDNAReader,TSoftObjectPtr<class USkeleton> InSkeleton,const FDNAConfig & DNAConfig=FDNAConfig ())
```

[Разбор связанной реализации](symbols-0506.md#sym-505722)

Комментарий исходника

```
DNAInterchangeModule implementation
```

<a id="sym-505761"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(InterchangeDNATranslator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-505762"></a>

## FDnaPayloadContextBase::~FDnaPayloadContextBase

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 24 · prototype

```
FDnaPayloadContextBase::~FDnaPayloadContextBase()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-505763"></a>

## FDnaPayloadContextBase::GetPayloadType

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 25 · prototype

```
FString FDnaPayloadContextBase::GetPayloadType() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-505764"></a>

## FDnaPayloadContextBase::FetchMeshPayload

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 27 · function

```
bool FDnaPayloadContextBase::FetchMeshPayload(TSharedPtr<IDNAReader> InDNAReader,const FTransform & MeshGlobalTransform,UE::Interchange::FMeshPayloadData & OutMeshPayloadData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-505765"></a>

## FDnaMeshPayloadContext::~FDnaMeshPayloadContext

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 34 · prototype

```
FDnaMeshPayloadContext::~FDnaMeshPayloadContext()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-505766"></a>

## FDnaMeshPayloadContext::GetPayloadType

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 35 · function

```
FString FDnaMeshPayloadContext::GetPayloadType() const
```

Возвращает результат TEXT с аргументами "Mesh-PayloadContext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает TEXT("Mesh-PayloadContext")
```

<a id="sym-505767"></a>

## FDnaMeshPayloadContext::PopulateStaticMeshDescription

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 38 · prototype

```
void FDnaMeshPayloadContext::PopulateStaticMeshDescription(FMeshDescription & OutMeshDescription,const IDNAReader & InDNAReader,const int32 InMeshIndex)
```

[Разбор связанной реализации](symbols-0506.md#sym-505751)

Комментарий исходника

```
Populates mesh description attributes with  static mesh data from the DNA reader for specified mesh
```

<a id="sym-505768"></a>

## FDnaMeshPayloadContext::FetchMeshPayload

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 41 · prototype

```
bool FDnaMeshPayloadContext::FetchMeshPayload(TSharedPtr<IDNAReader> InDNAReader,const FTransform & MeshGlobalTransform,UE::Interchange::FMeshPayloadData & OutMeshPayloadData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505749)

<a id="sym-505769"></a>

## FDnaMeshPayloadContext::FetchMeshPayloadInternal

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 47 · prototype

```
bool FDnaMeshPayloadContext::FetchMeshPayloadInternal(TSharedPtr<IDNAReader> InDNAReader,const FTransform & MeshGlobalTransform,FMeshDescription & OutMeshDescription,TArray<FString> & OutJointNames) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505750)

<a id="sym-505770"></a>

## FDnaMorphTargetPayloadContext::~FDnaMorphTargetPayloadContext

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 56 · prototype

```
FDnaMorphTargetPayloadContext::~FDnaMorphTargetPayloadContext()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-505771"></a>

## FDnaMorphTargetPayloadContext::GetPayloadType

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 57 · function

```
FString FDnaMorphTargetPayloadContext::GetPayloadType() const
```

Возвращает результат TEXT с аргументами "MorphTarget-PayloadContext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает TEXT("MorphTarget-PayloadContext")
```

<a id="sym-505772"></a>

## FDnaMorphTargetPayloadContext::FetchMeshPayload

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 59 · prototype

```
bool FDnaMorphTargetPayloadContext::FetchMeshPayload(TSharedPtr<IDNAReader> InDNAReader,const FTransform & MeshGlobalTransform,UE::Interchange::FMeshPayloadData & OutMeshPayloadData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505753)

<a id="sym-505773"></a>

## FDnaMorphTargetPayloadContext::FetchMeshPayloadInternal

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 65 · prototype

```
bool FDnaMorphTargetPayloadContext::FetchMeshPayloadInternal(TSharedPtr<IDNAReader> InDNAReader,const FTransform & MeshGlobalTransform,FMeshDescription & OutMorphTargetMeshDescription) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505754)

<a id="sym-505774"></a>

## UMetaHumanInterchangeDnaTranslator::UMetaHumanInterchangeDnaTranslator

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 76 · prototype

```
UE_API UMetaHumanInterchangeDnaTranslator::UMetaHumanInterchangeDnaTranslator()
```

[Разбор связанной реализации](symbols-0506.md#sym-505730)

<a id="sym-505775"></a>

## UMetaHumanInterchangeDnaTranslator::IsThreadSafe

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 79 · prototype

```
UE_API bool UMetaHumanInterchangeDnaTranslator::IsThreadSafe() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505733)

Комментарий исходника

```
Begin UInterchangeTranslatorBase API
```

<a id="sym-505776"></a>

## UMetaHumanInterchangeDnaTranslator::GetTranslatorType

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 80 · prototype

```
UE_API EInterchangeTranslatorType UMetaHumanInterchangeDnaTranslator::GetTranslatorType() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505734)

<a id="sym-505777"></a>

## UMetaHumanInterchangeDnaTranslator::GetSupportedAssetTypes

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 81 · prototype

```
UE_API EInterchangeTranslatorAssetType UMetaHumanInterchangeDnaTranslator::GetSupportedAssetTypes() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505735)

<a id="sym-505778"></a>

## UMetaHumanInterchangeDnaTranslator::GetSupportedFormats

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 82 · prototype

```
UE_API TArray<FString> UMetaHumanInterchangeDnaTranslator::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505736)

<a id="sym-505779"></a>

## UMetaHumanInterchangeDnaTranslator::CanImportSourceData

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 83 · prototype

```
UE_API bool UMetaHumanInterchangeDnaTranslator::CanImportSourceData(const UInterchangeSourceData * InSourceData) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505737)

<a id="sym-505780"></a>

## UMetaHumanInterchangeDnaTranslator::Translate

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 84 · prototype

```
UE_API bool UMetaHumanInterchangeDnaTranslator::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505738)

<a id="sym-505781"></a>

## UMetaHumanInterchangeDnaTranslator::ReleaseSource

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 85 · prototype

```
UE_API void UMetaHumanInterchangeDnaTranslator::ReleaseSource()
```

[Разбор связанной реализации](symbols-0506.md#sym-505731)

<a id="sym-505782"></a>

## UMetaHumanInterchangeDnaTranslator::ImportFinish

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 86 · prototype

```
UE_API void UMetaHumanInterchangeDnaTranslator::ImportFinish()
```

[Разбор связанной реализации](symbols-0506.md#sym-505732)

<a id="sym-505783"></a>

## UMetaHumanInterchangeDnaTranslator::GetMeshPayloadData

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 101 · function

```
TOptional<UE::Interchange::FMeshPayloadData> UMetaHumanInterchangeDnaTranslator::GetMeshPayloadData(const FInterchangeMeshPayLoadKey & PayLoadKey,const FTransform & MeshGlobalTransform) const
```

AST · строки 101–107

```
103 Объявляет — using namespace UE::Interchange;
104 Объявляет — FAttributeStorage Attributes;
105 Вызывает Attributes.RegisterAttribute(UE::Interchange::FAttributeKey{ MeshPayload::Attributes::MeshGlobalTransform }, MeshGlobalTransform)
106 Возвращает GetMeshPayloadData(PayLoadKey, Attributes)
```

<a id="sym-505784"></a>

## UMetaHumanInterchangeDnaTranslator::GetMeshPayloadData

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 108 · prototype

```
UE_API TOptional<UE::Interchange::FMeshPayloadData> UMetaHumanInterchangeDnaTranslator::GetMeshPayloadData(const FInterchangeMeshPayLoadKey & PayLoadKey,const UE::Interchange::FAttributeStorage & PayloadAttributes) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505747)

<a id="sym-505785"></a>

## UMetaHumanInterchangeDnaTranslator::GetJointHierarchyName

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 117 · prototype

```
UE_API FString UMetaHumanInterchangeDnaTranslator::GetJointHierarchyName(TSharedPtr<IDNAReader> InDNAReader,int32 JointIndex) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505739)

Комментарий исходника

```
Returns a string containing joint heirarchy as expected by the Interchange system
```

<a id="sym-505786"></a>

## UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 120 · prototype

```
UE_API FString UMetaHumanInterchangeDnaTranslator::AddDNAMissingJoints(UInterchangeBaseNodeContainer & NodeContainer,const FString & InLastNodeId,FTransform & OutCombinedTransform,const FDNAConfig & DNAConfig) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505740)

Комментарий исходника

```
Add the hard-coded joints that are missing in the DNA file but is expected by the import
```

<a id="sym-505787"></a>

## UMetaHumanInterchangeDnaTranslator::FetchMeshPayloadData

Plugins/MetaHuman/MetaHumanSDK/Source/InterchangeDNA/Public/MetaHumanInterchangeDnaTranslator.h, строка 123 · prototype

```
UE_API bool UMetaHumanInterchangeDnaTranslator::FetchMeshPayloadData(const FString & PayloadKey,const FTransform & MeshGlobalTransform,UE::Interchange::FMeshPayloadData & OutMeshPayloadData) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505748)

Комментарий исходника

```
A helper function to do sanity checks and further call Fetch payload data on PayloadContexts
```

<a id="sym-505788"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanARServiceRequest.cpp, строка 27 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogAutorigServiceRequest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-505789"></a>

## UE::MetaHuman::FAutorigRequestContext::FAutorigRequestContext

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanARServiceRequest.cpp, строка 52 · function

```
UE::MetaHuman::FAutorigRequestContext::FAutorigRequestContext(TSharedRef<FMetaHumanServiceRequestBase> Owner)
```

AST · строки 52–55

```
53 Инициализирует — : FRequestContextBase(Owner)
54 Пустое тело функции.
```

<a id="sym-505790"></a>

## UE::MetaHuman::FAutoRigServiceRequest::RequestSolveAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanARServiceRequest.cpp, строка 60 · function

```
void UE::MetaHuman::FAutoRigServiceRequest::RequestSolveAsync()
```

AST · строки 60–220

```
62 Объявляет — TSharedPtr<FAutorigRequestContext> RequestContext = MakeShared<FAutorigRequestContext>(AsShared());
64 Объявляет — const auto FillProtoMesh = [](metahuman_service_api::Mesh* Mesh, const TArray<FVector>& SourceArray) -> bool { for (const FVector& Vector : SourceArray) { if (FMath::IsFinite(Vector.X) && FMath::IsFinite(Vector.Y) && FMath::IsFinite(Vector.Z)) { metahuman_service_api::Vertex* vertex = Mesh->add_vertices(); vertex->set_x(Vector.X); vertex->set_y(Vector.Y); vertex->set_z(Vector.Z); } else { UE_LOGFMT(LogAutorigServiceRequest, Warning, "Invalid FVector input to autorigger"); return false; } } return true; };
86 Операция — #define MH_ARS_ALLOCATE_MESSAGE(Type, Name)\ metahuman_service_api::Type * Name = new metahuman_service_api::Type
89 Вызывает MH_ARS_ALLOCATE_MESSAGE(Head, Head)
90 Вызывает MH_ARS_ALLOCATE_MESSAGE(Mesh, Face)
91 Вызывает FillProtoMesh(Face, SolveParameters.ConformedFaceVertices)
92 Вызывает Head->set_allocated_face(Face)
94 Вызывает MH_ARS_ALLOCATE_MESSAGE(Eyes, Eyes)
95 Вызывает MH_ARS_ALLOCATE_MESSAGE(Mesh, LeftEye)
96 Вызывает FillProtoMesh(LeftEye, SolveParameters.ConformedLeftEyeVertices)
97 Вызывает MH_ARS_ALLOCATE_MESSAGE(Mesh, RightEye)
98 Вызывает FillProtoMesh(RightEye, SolveParameters.ConformedRightEyeVertices)
99 Вызывает MH_ARS_ALLOCATE_MESSAGE(Mesh, Shell)
100 Вызывает FillProtoMesh(Shell, SolveParameters.ConformedEyeShellVertices)
101 Вызывает MH_ARS_ALLOCATE_MESSAGE(Mesh, Lashes)
102 Вызывает FillProtoMesh(Lashes, SolveParameters.ConformedEyeLashesVertices)
103 Вызывает MH_ARS_ALLOCATE_MESSAGE(Mesh, Edge)
104 Вызывает FillProtoMesh(Edge, SolveParameters.ConformedEyeEdgeVertices)
105 Вызывает Eyes->set_allocated_edge(Edge)
106 Вызывает Eyes->set_allocated_left(LeftEye)
107 Вызывает Eyes->set_allocated_right(RightEye)
108 Вызывает Eyes->set_allocated_lashes(Lashes)
109 Вызывает Eyes->set_allocated_shell(Shell)
110 Вызывает Head->set_allocated_eyes(Eyes)
112 Вызывает MH_ARS_ALLOCATE_MESSAGE(Mesh, Teeth)
113 Вызывает FillProtoMesh(Teeth, SolveParameters.ConformedTeethVertices)
114 Вызывает Head->set_allocated_teeth(Teeth)
116 Вызывает MH_ARS_ALLOCATE_MESSAGE(Mesh, Cartilage)
117 Вызывает FillProtoMesh(Cartilage, SolveParameters.ConformedCartilageVertices)
118 Вызывает Head->set_allocated_cartilage(Cartilage)
120 Вызывает MH_ARS_ALLOCATE_MESSAGE(Mesh, Saliva)
121 Вызывает FillProtoMesh(Saliva, SolveParameters.ConformedSalivaVertices)
122 Вызывает Head->set_allocated_saliva(Saliva)
124 Объявляет — metahuman_service_api::AutorigRequest ProtoRequest;
125 Вызывает ProtoRequest.set_allocated_head(Head)
126 Вызывает ProtoRequest.set_high_frequency_index(SolveParameters.HighFrequency)
127 Вызывает ProtoRequest.set_to_target_scale(SolveParameters.Scale)
129 Если (SolveParameters.BindPose.Num() && SolveParameters.Coefficients.Num())
131   Вызывает MH_ARS_ALLOCATE_MESSAGE(Parameters, Parameters)
132   Записывает в *Parameters->mutable_bind_pose() значение { SolveParameters.BindPose.GetData(), SolveParameters.BindPose.GetData() + SolveParameters.BindPose.Num() }
133   Записывает в *Parameters->mutable_solver_coefficients() значение { SolveParameters.Coefficients.GetData(), SolveParameters.Coefficients.GetData() + SolveParameters.Coefficients.Num() }
134   Вызывает Parameters->set_model_id(TCHAR_TO_UTF8(*SolveParameters.ModelIdentifier))
135   Вызывает ProtoRequest.set_allocated_parameters(Parameters)
138 Вызывает MH_ARS_ALLOCATE_MESSAGE(Quality, Quality)
139 Выбор ветви — switch (SolveParameters.RigType)
141   Ветка ERigType::JointsAndBlendshapes
142     Вызывает Quality->set_rig_type(metahuman_service_api::RIG_TYPE_JOINTS_AND_BLENDSHAPES)
143     Выходит из ближайшего цикла или switch — break;
144   Ветка ERigType::JointsOnly
145   Ветка default
146     Вызывает Quality->set_rig_type(metahuman_service_api::RIG_TYPE_JOINTS_ONLY)
147     Выходит из ближайшего цикла или switch — break;
149 Выбор ветви — switch (SolveParameters.RigRefinementLevel)
151   Ветка ERigRefinementLevel::Medium
152     Вызывает Quality->set_refinement_level(metahuman_service_api::REFINEMENT_LEVEL_MEDIUM)
153     Выходит из ближайшего цикла или switch — break;
154   Ветка ERigRefinementLevel::None
155   Ветка default
156     Вызывает Quality->set_refinement_level(metahuman_service_api::REFINEMENT_LEVEL_NONE)
157     Выходит из ближайшего цикла или switch — break;
159 Выбор ветви — switch (SolveParameters.ExportLayers)
161   Ветка EExportLayers::Rbf
162     Вызывает Quality->set_export_layers(metahuman_service_api::ExportLayers::EXPORT_LAYERS_RBF)
163     Выходит из ближайшего цикла или switch — break;
164   Ветка EExportLayers::None
165     Вызывает Quality->set_export_layers(metahuman_service_api::ExportLayers::EXPORT_LAYERS_NONE)
166     Выходит из ближайшего цикла или switch — break;
167   Ветка EExportLayers::Default
168   Ветка default
169     Вызывает Quality->set_export_layers(metahuman_service_api::ExportLayers::EXPORT_LAYERS_UNKNOWN)
170     Выходит из ближайшего цикла или switch — break;
173 Вызывает ProtoRequest.set_allocated_quality(Quality)
175 Вызывает MH_ARS_ALLOCATE_MESSAGE(UEVersion, UEVersion)
176 Вызывает UEVersion->set_minor(FEngineVersion::Current().GetMinor())
177 Вызывает UEVersion->set_major(FEngineVersion::Current().GetMajor())
178 Вызывает ProtoRequest.set_allocated_ue_version(UEVersion)
180 Объявляет — const size_t SizeOfProtoRequest = ProtoRequest.ByteSizeLong();
181 Вызывает RequestContext->ProtobufPayload.SetNumUninitialized(SizeOfProtoRequest)
182 Вызывает ProtoRequest.SerializeToArray(RequestContext->ProtobufPayload.GetData(), SizeOfProtoRequest)
186 Объявляет — FSHA1 Sha1;
187 Вызывает Sha1.Update(RequestContext->ProtobufPayload.GetData(), RequestContext->ProtobufPayload.NumBytes())
188 Объявляет — const FSHAHash HashedPayload = Sha1.Finalize();
189 Объявляет — const FString HashedPayloadStr = HashedPayload.ToString();
191 Если ( CVarSaveAutorigProtobuffers.GetValueOnAnyThread() )
194   Объявляет — const FString PayloadSaveName = FPaths::ProjectDir() / (HashedPayloadStr + TEXT(".pb.bin"));
195   Вызывает FFileHelper::SaveArrayToFile(RequestContext->ProtobufPayload, *PayloadSaveName)
197 Операция — #define AUTORIGSERVICE_DERIVEDDATA_VER TEXT("UEMHCAR_41a2767b4ae049ecb5a4bea25afdb736_")
198 Объявляет — FString CacheKey = AUTORIGSERVICE_DERIVEDDATA_VER + HashedPayloadStr;
199 Объявляет — bool bFetchFromService = true;
200 Если (CVarAutorigUseDdc.GetValueOnAnyThread())
202   Объявляет — FSharedBuffer DNABuffer = TryCacheFetch(CacheKey);
203   Если (!DNABuffer.IsNull())
205     Объявляет — TArray<uint8> TempBuffer;
206     Вызывает TempBuffer.SetNumUninitialized(DNABuffer.GetSize())
207     Вызывает FMemory::Memcpy(TempBuffer.GetData(), DNABuffer.GetData(), DNABuffer.GetSize())
208     Вызывает MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(1.0f)
209     Вызывает OnRequestCompleted(TempBuffer, RequestContext)
210     Записывает в bFetchFromService значение false
214 Если (bFetchFromService)
217   Записывает в RequestContext->CacheKey значение MoveTemp(CacheKey)
218   Вызывает ExecuteRequestAsync(RequestContext)
```

<a id="sym-505791"></a>

## UE::MetaHuman::FAutoRigServiceRequest::RequestSolveAsync::__anonbd3df61c0102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanARServiceRequest.cpp, строка 65 · function

```
bool UE::MetaHuman::FAutoRigServiceRequest::RequestSolveAsync::__anonbd3df61c0102(metahuman_service_api::Mesh* Mesh, const TArray<FVector>& SourceArray)
```

Лямбда AST · строки 65–82

```
64 Захват лямбды — []
66 Перебор — for (const FVector& Vector : SourceArray)
68   Если (FMath::IsFinite(Vector.X) && FMath::IsFinite(Vector.Y) && FMath::IsFinite(Vector.Z))
70     Объявляет — metahuman_service_api::Vertex* vertex = Mesh->add_vertices();
71     Вызывает vertex->set_x(Vector.X)
72     Вызывает vertex->set_y(Vector.Y)
73     Вызывает vertex->set_z(Vector.Z)
75   Иначе
77     Вызывает UE_LOGFMT(LogAutorigServiceRequest, Warning, "Invalid FVector input to autorigger")
78     Возвращает false
81 Возвращает true
```

<a id="sym-505792"></a>

## UE::MetaHuman::FAutoRigServiceRequest::CreateRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanARServiceRequest.cpp, строка 222 · function

```
TSharedRef<FAutoRigServiceRequest> UE::MetaHuman::FAutoRigServiceRequest::CreateRequest(const FTargetSolveParameters & InSolveParams)
```

AST · строки 222–227

```
224 Объявляет — TSharedRef<FAutoRigServiceRequest> Request = MakeShared<FAutoRigServiceRequest>();
225 Записывает в Request->SolveParameters значение InSolveParams
226 Возвращает Request
```

<a id="sym-505793"></a>

## UE::MetaHuman::FAutoRigServiceRequest::DoBuildRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanARServiceRequest.cpp, строка 229 · function

```
bool UE::MetaHuman::FAutoRigServiceRequest::DoBuildRequest(TSharedRef<IHttpRequest> HttpRequest,FRequestContextBasePtr Context)
```

AST · строки 229–239

```
231 Объявляет — FAutorigRequestContext* RequestContext = reinterpret_cast<FAutorigRequestContext*>(Context.Get());
232 Объявляет — const UMetaHumanCloudServicesSettings* Settings = GetDefault<UMetaHumanCloudServicesSettings>();
233 Вызывает HttpRequest->SetVerb("POST")
234 Вызывает HttpRequest->SetURL(Settings->AutorigServiceUrl)
235 Вызывает HttpRequest->SetHeader("Content-Type", TEXT("application/octet-stream"))
236 Вызывает HttpRequest->SetContent(MoveTemp(RequestContext->ProtobufPayload))
238 Возвращает true
```

<a id="sym-505794"></a>

## UE::MetaHuman::FAutoRigServiceRequest::OnRequestCompleted

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanARServiceRequest.cpp, строка 241 · function

```
void UE::MetaHuman::FAutoRigServiceRequest::OnRequestCompleted(const TArray<uint8> & Content,FRequestContextBasePtr Context)
```

AST · строки 241–262

```
243 Объявляет — FAutorigRequestContext* RequestContext = reinterpret_cast<FAutorigRequestContext*>(Context.Get());
244 Объявляет — FAutorigResponse Response(Content);
245 Если (Response.IsValid())
247   Если (CVarAutorigUseDdc.GetValueOnAnyThread())
249     Если (!RequestContext->CacheKey.IsEmpty())
251       Объявляет — const FSharedBuffer SharedBuffer = FSharedBuffer::Clone(Content.GetData(), Content.Num());
252       Вызывает UpdateCacheAsync(RequestContext->CacheKey, FSharedString(TEXT("MetaHumanAutorigService")), SharedBuffer)
255   Вызывает AutorigRequestCompleteDelegate.ExecuteIfBound(Response)
257 Иначе
259   Вызывает UE_LOGFMT(LogAutorigServiceRequest, Error, "Service returned invalid DNA")
260   Вызывает OnRequestFailed(EMetaHumanServiceRequestResult::ServerError, Context)
```

<a id="sym-505795"></a>

## UE::MetaHuman::FAutorigResponse::ReadDna

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanARServiceRequest.cpp, строка 266 · function

```
bool UE::MetaHuman::FAutorigResponse::ReadDna()
```

AST · строки 266–273

```
268 Объявляет — TArray<uint8> PayloadCopy;
269 Вызывает PayloadCopy.SetNumUninitialized(Payload.Num())
270 Вызывает FMemory::Memcpy(PayloadCopy.GetData(), Payload.GetData(), Payload.Num())
271 Записывает в Dna значение ReadDNAFromBuffer(&PayloadCopy, EDNADataLayer::All)
272 Возвращает Dna != nullptr
```

<a id="sym-505796"></a>

## UE::MetaHuman::Authentication::FClientState::Init

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 36 · prototype

```
void UE::MetaHuman::Authentication::FClientState::Init(TSharedRef<FClient> Outer,EEosEnvironmentType EosEnvironmentType,void * InReserved)
```

[Разбор связанной реализации](symbols-0506.md#sym-505819)

<a id="sym-505797"></a>

## UE::MetaHuman::Authentication::FClientState::LoginUsingPersist

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 37 · prototype

```
void UE::MetaHuman::Authentication::FClientState::LoginUsingPersist(FCallbackContext * CallbackContext)
```

[Разбор связанной реализации](symbols-0506.md#sym-505817)

<a id="sym-505798"></a>

## UE::MetaHuman::Authentication::FClientState::LoginUsingAccountPortal

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 38 · prototype

```
void UE::MetaHuman::Authentication::FClientState::LoginUsingAccountPortal(FCallbackContext * CallbackContext)
```

[Разбор связанной реализации](symbols-0506.md#sym-505818)

<a id="sym-505799"></a>

## UE::MetaHuman::Authentication::FClientState::Login

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 39 · prototype

```
void UE::MetaHuman::Authentication::FClientState::Login(FOnLoginCompleteDelegate && OnLoginCompleteDelegate,FOnLoginFailedDelegate && OnLoginFailedDelegate)
```

[Разбор связанной реализации](symbols-0506.md#sym-505820)

<a id="sym-505800"></a>

## UE::MetaHuman::Authentication::FClientState::Logout

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 40 · prototype

```
void UE::MetaHuman::Authentication::FClientState::Logout(FOnLogoutCompleteDelegate && OnLogoutCompleteDelegate)
```

[Разбор связанной реализации](symbols-0506.md#sym-505821)

<a id="sym-505801"></a>

## UE::MetaHuman::Authentication::FClientState::TrySetAuthHeaderForUser

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 41 · prototype

```
bool UE::MetaHuman::Authentication::FClientState::TrySetAuthHeaderForUser(TSharedRef<IHttpRequest> Request)
```

[Разбор связанной реализации](symbols-0506.md#sym-505822)

<a id="sym-505802"></a>

## UE::MetaHuman::Authentication::FClientState::CheckIfLoggedInAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 42 · prototype

```
void UE::MetaHuman::Authentication::FClientState::CheckIfLoggedInAsync(FOnCheckLoggedInCompletedDelegate && OnCheckLoggedInCompletedDelegate)
```

[Разбор связанной реализации](symbols-0506.md#sym-505823)

<a id="sym-505803"></a>

## UE::MetaHuman::Authentication::FClientState::GetLoggedInAccountId

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 43 · function

```
FString UE::MetaHuman::Authentication::FClientState::GetLoggedInAccountId() const
```

AST · строки 43–50

```
45 Объявляет — char AccountIdBuffer[EOS_EPICACCOUNTID_MAX_LENGTH + 1] = {};
46 Объявляет — int32 AccountIdBufferLength = sizeof(AccountIdBuffer);
47 Вызывает EOS_EpicAccountId_ToString(EpicAccountId, AccountIdBuffer, &AccountIdBufferLength)
48 Записывает в AccountIdBuffer[AccountIdBufferLength - 1] значение 0
49 Возвращает ANSI_TO_TCHAR(AccountIdBuffer)
```

<a id="sym-505804"></a>

## UE::MetaHuman::Authentication::FClientState::GetLoggedInUserName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 51 · function

```
FString UE::MetaHuman::Authentication::FClientState::GetLoggedInUserName()
```

AST · строки 51–77

```
53 Если (AuthHandle == nullptr)
55   Возвращает {}
57 Если (UserInfoHandle == nullptr)
59   Записывает в UserInfoHandle значение EOS_Platform_GetUserInfoInterface(*PlatformHandle)
60   Вызывает check(UserInfoHandle != nullptr)
63 Объявляет — EOS_UserInfo_CopyBestDisplayNameWithPlatformOptions Options = {};
64 Записывает в Options.ApiVersion значение EOS_USERINFO_COPYBESTDISPLAYNAMEWITHPLATFORM_API_LATEST
65 Записывает в Options.LocalUserId значение EpicAccountId
66 Записывает в Options.TargetUserId значение EpicAccountId
67 Записывает в Options.TargetPlatformType значение EOS_OPT_Epic
68 Объявляет — EOS_UserInfo_BestDisplayName* BestDisplayName;
69 Объявляет — EOS_EResult Result = EOS_UserInfo_CopyBestDisplayNameWithPlatform(UserInfoHandle, &Options, &BestDisplayName);
70 Объявляет — FString DisplayNameString;
71 Если (Result == EOS_EResult::EOS_Success)
73   Записывает в DisplayNameString значение BestDisplayName->DisplayName
74   Вызывает EOS_UserInfo_BestDisplayName_Release(BestDisplayName)
76 Возвращает DisplayNameString
```

<a id="sym-505805"></a>

## UE::MetaHuman::Authentication::FClientState::CheckedGetAuthHandle

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 78 · function

```
bool UE::MetaHuman::Authentication::FClientState::CheckedGetAuthHandle()
```

AST · строки 78–86

```
80 Если (!PlatformHandle.IsValid())
82   Возвращает false
84 Записывает в AuthHandle значение EOS_Platform_GetAuthInterface(*PlatformHandle)
85 Возвращает true
```

<a id="sym-505806"></a>

## UE::MetaHuman::Authentication::FCallbackContext::Create

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 96 · function

```
FCallbackContext * UE::MetaHuman::Authentication::FCallbackContext::Create()
```

AST · строки 96–99

```
98 Возвращает new FCallbackContext
```

<a id="sym-505807"></a>

## UE::MetaHuman::Authentication::FCallbackContext::Get

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 102 · function

```
FCallbackContext * UE::MetaHuman::Authentication::FCallbackContext::Get(const TEOSCallbackInfo * Data)
```

AST · строки 102–105

```
104 Возвращает reinterpret_cast<FCallbackContext*>(Data->ClientData)
```

<a id="sym-505808"></a>

## UE::MetaHuman::Authentication::FScopedCallbackContext::FScopedCallbackContext

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 112 · function

```
UE::MetaHuman::Authentication::FScopedCallbackContext::FScopedCallbackContext(const T * Info)
```

AST · строки 112–115

```
114 Вызывает Context.Reset(FCallbackContext::Get(Info))
```

<a id="sym-505809"></a>

## UE::MetaHuman::Authentication::FScopedCallbackContext::Release

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 116 · function

```
FCallbackContext * UE::MetaHuman::Authentication::FScopedCallbackContext::Release()
```

Возвращает результат Context.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает Context.Release()
```

<a id="sym-505810"></a>

## UE::MetaHuman::Authentication::FScopedCallbackContext::operator ->

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 121 · function

```
FCallbackContext * UE::MetaHuman::Authentication::FScopedCallbackContext::operator ->()
```

AST с фрагментами · строки 121–124

```
123 Возвращает Context.operator->()
```

<a id="sym-505811"></a>

## UE::MetaHuman::Authentication::CreateUserCallbackInfo

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 129 · function

```
void EOS_CALL UE::MetaHuman::Authentication::CreateUserCallbackInfo(const EOS_Connect_CreateUserCallbackInfo * Info)
```

AST · строки 129–145

```
131 Объявляет — FScopedCallbackContext ScopedCallbackContext(Info);
132 Объявляет — FClientState* ClientState = ScopedCallbackContext->ClientState;
133 Вызывает check(ClientState)
134 Если (ClientState && ClientState->OuterClient.IsValid())
136   Если (Info->ResultCode == EOS_EResult::EOS_Success)
138     Вызывает ScopedCallbackContext->OnLoginCompleteDelegate.ExecuteIfBound(ClientState->OuterClient.ToSharedRef())
140   Иначе
142     Вызывает ScopedCallbackContext->OnLoginFailedDelegate.ExecuteIfBound()
```

<a id="sym-505812"></a>

## UE::MetaHuman::Authentication::ConnectLoginCallbackFn

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 147 · function

```
void EOS_CALL UE::MetaHuman::Authentication::ConnectLoginCallbackFn(const EOS_Connect_LoginCallbackInfo * Info)
```

AST · строки 147–172

```
149 Объявляет — FScopedCallbackContext ScopedCallbackContext(Info);
150 Объявляет — FClientState* ClientState = ScopedCallbackContext->ClientState;
151 Вызывает check(ClientState)
152 Если (ClientState && ClientState->OuterClient.IsValid())
154   Если (Info->ResultCode == EOS_EResult::EOS_Success)
156     Вызывает ScopedCallbackContext->OnLoginCompleteDelegate.ExecuteIfBound(ClientState->OuterClient.ToSharedRef())
158   Иначе
158     Если (Info->ResultCode == EOS_EResult::EOS_InvalidUser)
160       Объявляет — EOS_Connect_CreateUserOptions Options = { };
161       Записывает в Options.ApiVersion значение EOS_CONNECT_CREATEDEVICEID_API_LATEST
162       Записывает в Options.ContinuanceToken значение Info->ContinuanceToken
164       Объявляет — EOS_HConnect ConnectHandle = EOS_Platform_GetConnectInterface(*ClientState->PlatformHandle);
165       Вызывает EOS_Connect_CreateUser(ConnectHandle, &Options, ScopedCallbackContext.Release(), CreateUserCallbackInfo)
167     Иначе
169       Вызывает ScopedCallbackContext->OnLoginFailedDelegate.ExecuteIfBound()
```

<a id="sym-505813"></a>

## UE::MetaHuman::Authentication::LoginCompleteCallbackFn

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 174 · function

```
void EOS_CALL UE::MetaHuman::Authentication::LoginCompleteCallbackFn(const EOS_Auth_LoginCallbackInfo * Info)
```

AST · строки 174–256

```
176 Объявляет — FScopedCallbackContext ScopedCallbackContext(Info);
177 Объявляет — FClientState* ClientState = ScopedCallbackContext->ClientState;
178 Вызывает check(ClientState)
179 Если (ClientState && ClientState->OuterClient.IsValid())
181   Объявляет — const EOS_EResult ResultCode = Info->ResultCode;
182   Выбор ветви — switch (ResultCode)
184     Ветка EOS_EResult::EOS_Success
187       Объявляет — FScopeLock Lock(&ClientState->StateLock);
188       Объявляет — const int32_t AccountsCount = EOS_Auth_GetLoggedInAccountsCount(ClientState->AuthHandle);
189       Цикл — for (int32_t AccountIdx = 0; AccountIdx < AccountsCount; ++AccountIdx)
191         Объявляет — const EOS_EpicAccountId AccountId = EOS_Auth_GetLoggedInAccountByIndex(ClientState->AuthHandle, AccountIdx);
192         Объявляет — EOS_ELoginStatus LoginStatus = EOS_Auth_GetLoginStatus(ClientState->AuthHandle, Info->LocalUserId);
193         Записывает в ClientState->EpicAccountId значение AccountId
197       Вызывает UE_LOGFMT(LogMetaHumanAuth, Display, "User name is {BestUserName}", ClientState->GetLoggedInUserName())
200       Объявляет — EOS_Auth_Token* UserAuthTokenPtr = nullptr;
201       Объявляет — EOS_Auth_CopyUserAuthTokenOptions CopyTokenOptions = { 0 };
202       Записывает в CopyTokenOptions.ApiVersion значение EOS_AUTH_COPYUSERAUTHTOKEN_API_LATEST
203       Если (EOS_Auth_CopyUserAuthToken(ClientState->AuthHandle, &CopyTokenOptions, ClientState->EpicAccountId, &UserAuthTokenPtr) == EOS_EResult::EOS_Success)
205         Объявляет — FString UserAuthToken = UserAuthTokenPtr->AccessToken;
206         Объявляет — const auto Utf8UserAuthToken = StringCast<UTF8CHAR>(*UserAuthToken);
207         Вызывает EOS_Auth_Token_Release(UserAuthTokenPtr)
209         Объявляет — EOS_Connect_Credentials Credentials = {};
210         Записывает в Credentials.ApiVersion значение EOS_CONNECT_CREDENTIALS_API_LATEST
211         Записывает в Credentials.Token значение reinterpret_cast<const char*>(Utf8UserAuthToken.Get())
212         Записывает в Credentials.Type значение EOS_EExternalCredentialType::EOS_ECT_EPIC
213         Объявляет — EOS_Connect_LoginOptions LoginOptions = {};
214         Записывает в LoginOptions.ApiVersion значение EOS_CONNECT_LOGIN_API_LATEST
215         Записывает в LoginOptions.Credentials значение &Credentials
216         Записывает в LoginOptions.UserLoginInfo значение nullptr
218         Объявляет — EOS_HConnect ConnectHandle = EOS_Platform_GetConnectInterface(*ClientState->PlatformHandle);
219         Вызывает EOS_Connect_Login(ConnectHandle, &LoginOptions, ScopedCallbackContext.Release(), ConnectLoginCallbackFn)
222       Выходит из ближайшего цикла или switch — break;
223     Ветка EOS_EResult::EOS_Auth_PinGrantCode
225       Вызывает UE_LOGFMT(LogMetaHumanAuth, Warning, "Login pin grant code")
227       Выходит из ближайшего цикла или switch — break;
228     Ветка EOS_EResult::EOS_Auth_MFARequired
230       Вызывает UE_LOGFMT(LogMetaHumanAuth, Display, "Login MFA required")
232       Выходит из ближайшего цикла или switch — break;
233     Ветка EOS_EResult::EOS_InvalidUser
235       Вызывает UE_LOGFMT(LogMetaHumanAuth, Display, "Invalid user")
237       Выходит из ближайшего цикла или switch — break;
238     Ветка EOS_EResult::EOS_Auth_AccountFeatureRestricted
240       Вызывает UE_LOGFMT(LogMetaHumanAuth, Display, "Login failed, account is restricted")
242       Выходит из ближайшего цикла или switch — break;
243     Ветка default
245       Объявляет — const FString Code = EOS_EResult_ToString(Info->ResultCode);
246       Вызывает UE_LOGFMT(LogMetaHumanAuth, Display, "Login failed - error code: {ResultCode}", *Code)
248       Выходит из ближайшего цикла или switch — break;
251   Если (Info->ResultCode != EOS_EResult::EOS_Success)
253     Вызывает ScopedCallbackContext->OnLoginFailedDelegate.ExecuteIfBound()
```

<a id="sym-505814"></a>

## UE::MetaHuman::Authentication::LoginPersistCompleteCallbackFn

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 258 · function

```
void EOS_CALL UE::MetaHuman::Authentication::LoginPersistCompleteCallbackFn(const EOS_Auth_LoginCallbackInfo * Data)
```

AST · строки 258–272

```
260 Объявляет — FCallbackContext* CallbackContext = FCallbackContext::Get(Data);
262 Объявляет — static bool bCanUsePortalAccountFallback = !FParse::Param(FCommandLine::Get(), TEXT("NoMetaHumanAccountPortalLoginFallback"));
264 Если (Data->ResultCode != EOS_EResult::EOS_Success && ((CallbackContext->ClientState->LoginFlags & EOS_LF_NO_USER_INTERFACE) != EOS_LF_NO_USER_INTERFACE) && bCanUsePortalAccountFallback)
266   Вызывает CallbackContext->ClientState->LoginUsingAccountPortal(CallbackContext)
268 Иначе
270   Вызывает LoginCompleteCallbackFn(Data)
```

<a id="sym-505815"></a>

## UE::MetaHuman::Authentication::LogoutCompletedCallbackFn

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 274 · function

```
void EOS_CALL UE::MetaHuman::Authentication::LogoutCompletedCallbackFn(const EOS_Auth_LogoutCallbackInfo * Data)
```

AST · строки 274–294

```
277 Объявляет — TUniquePtr<FCallbackContext> CallbackContext;
278 Вызывает CallbackContext.Reset(FCallbackContext::Get(Data))
280 Объявляет — FClientState* ClientState = CallbackContext->ClientState;
281 Вызывает check(ClientState)
282 Если (ClientState && ClientState->OuterClient.IsValid())
284   Если (Data->ResultCode == EOS_EResult::EOS_Success)
287     Объявляет — FScopeLock Lock(&ClientState->StateLock);
289     Записывает в ClientState->EpicAccountId значение nullptr
291     Вызывает CallbackContext->OnLogoutCompleteDelegate.ExecuteIfBound(ClientState->OuterClient.ToSharedRef())
```

<a id="sym-505816"></a>

## UE::MetaHuman::Authentication::DeletePersistentAuthCompletedCallbackFn

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 296 · function

```
void EOS_CALL UE::MetaHuman::Authentication::DeletePersistentAuthCompletedCallbackFn(const EOS_Auth_DeletePersistentAuthCallbackInfo *)
```

AST · строки 296–299

```
297 Пустое тело функции.
```

<a id="sym-505817"></a>

## UE::MetaHuman::Authentication::FClientState::LoginUsingPersist

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 322 · function

```
void UE::MetaHuman::Authentication::FClientState::LoginUsingPersist(FCallbackContext * CallbackContext)
```

AST · строки 322–367

```
324 Если (!CheckedGetAuthHandle())
326   Вызывает CallbackContext->OnLoginFailedDelegate.ExecuteIfBound()
327   Завершает вызов без значения
330 Объявляет — EOS_Auth_Credentials Credentials = { 0 };
331 Записывает в Credentials.ApiVersion значение EOS_AUTH_CREDENTIALS_API_LATEST
333 Объявляет — const FString UserEmail = CVarMhCloudUserEmail.GetValueOnAnyThread();
334 Объявляет — const FString Password = CVarMhCloudPassword.GetValueOnAnyThread();
335 Объявляет — const FString ExchangeCode = CVarMhCloudExchangeCode.GetValueOnAnyThread();
337 Объявляет — const auto Utf8UserEmail = StringCast<UTF8CHAR>(*UserEmail);
338 Объявляет — const auto Utf8Password = StringCast<UTF8CHAR>(*Password);
339 Объявляет — const auto Utf8ExchangeCode = StringCast<UTF8CHAR>(*ExchangeCode);
341 Если (!UserEmail.IsEmpty() && !Password.IsEmpty())
343   Вызывает UE_LOGFMT(LogMetaHumanAuth, Display, "Logging in user from set CVars")
344   Записывает в Credentials.Type значение EOS_ELoginCredentialType::EOS_LCT_Password
345   Записывает в Credentials.Id значение reinterpret_cast<const char*>(Utf8UserEmail.Get())
346   Записывает в Credentials.Token значение reinterpret_cast<const char*>(Utf8Password.Get())
348 Иначе
348   Если (!ExchangeCode.IsEmpty())
350     Вызывает UE_LOGFMT(LogMetaHumanAuth, Display, "Logging in user from exchange code")
351     Записывает в Credentials.Type значение EOS_ELoginCredentialType::EOS_LCT_ExchangeCode
352     Записывает в Credentials.Id значение nullptr
353     Записывает в Credentials.Token значение reinterpret_cast<const char*>(Utf8ExchangeCode.Get())
355   Иначе
357     Записывает в Credentials.Type значение EOS_ELoginCredentialType::EOS_LCT_PersistentAuth
360 Объявляет — EOS_Auth_LoginOptions LoginOptions = { 0 };
361 Записывает в LoginOptions.ApiVersion значение EOS_AUTH_LOGIN_API_LATEST
362 Записывает в LoginOptions.ScopeFlags значение EOS_EAuthScopeFlags::EOS_AS_BasicProfile
363 Записывает в LoginOptions.Credentials значение &Credentials
364 Записывает в LoginFlags значение 0
366 Вызывает EOS_Auth_Login(AuthHandle, &LoginOptions, CallbackContext, LoginPersistCompleteCallbackFn)
```

<a id="sym-505818"></a>

## UE::MetaHuman::Authentication::FClientState::LoginUsingAccountPortal

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 369 · function

```
void UE::MetaHuman::Authentication::FClientState::LoginUsingAccountPortal(FCallbackContext * CallbackContext)
```

AST · строки 369–389

```
371 Если (!CheckedGetAuthHandle())
373   Вызывает CallbackContext->OnLoginFailedDelegate.ExecuteIfBound()
374   Завершает вызов без значения
377 Объявляет — EOS_Auth_Credentials Credentials = { 0 };
378 Записывает в Credentials.ApiVersion значение EOS_AUTH_CREDENTIALS_API_LATEST
380 Записывает в Credentials.Type значение EOS_ELoginCredentialType::EOS_LCT_AccountPortal
382 Объявляет — EOS_Auth_LoginOptions LoginOptions = { 0 };
383 Записывает в LoginOptions.ApiVersion значение EOS_AUTH_LOGIN_API_LATEST
384 Записывает в LoginOptions.ScopeFlags значение EOS_EAuthScopeFlags::EOS_AS_BasicProfile
385 Записывает в LoginOptions.Credentials значение &Credentials
386 Записывает в LoginFlags значение 0
388 Вызывает EOS_Auth_Login(AuthHandle, &LoginOptions, CallbackContext, LoginCompleteCallbackFn)
```

<a id="sym-505819"></a>

## UE::MetaHuman::Authentication::FClientState::Init

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 401 · function

```
void UE::MetaHuman::Authentication::FClientState::Init(TSharedRef<FClient> Outer,EEosEnvironmentType EosEnvironmentType,void * InReservedData)
```

AST · строки 401–461

```
403 Записывает в EnvironmentType значение EosEnvironmentType
404 Записывает в OuterClient значение Outer
406 Объявляет — IEOSSDKManager* SDKManager = IEOSSDKManager::Get();
407 Если (SDKManager && SDKManager->IsInitialized())
409   Объявляет — EOS_Platform_Options PlatformOptions = {};
410   Записывает в PlatformOptions.ApiVersion значение EOS_PLATFORM_OPTIONS_API_LATEST
412   Объявляет — const UMetaHumanCloudServicesSettings* Settings = GetDefault<UMetaHumanCloudServicesSettings>();
413   Объявляет — FString ProductId;
414   Объявляет — FString SandboxId;
415   Объявляет — FString ClientId;
416   Объявляет — FString ClientSecret;
417   Объявляет — FString DeploymentId;
418   Выбор ветви — switch (EnvironmentType)
420     Ветка EEosEnvironmentType::Prod
422       Записывает в ProductId значение Settings->ProdEosConstants.ProductId
423       Записывает в SandboxId значение Settings->ProdEosConstants.SandboxId
424       Записывает в ClientId значение Settings->ProdEosConstants.ClientCredentialsId
425       Записывает в ClientSecret значение Settings->ProdEosConstants.ClientCredentialsSecret
426       Записывает в DeploymentId значение Settings->ProdEosConstants.DeploymentId
427       Записывает в PlatformOptions.Reserved значение nullptr
429       Выходит из ближайшего цикла или switch — break;
430     Ветка EEosEnvironmentType::GameDev
432       Записывает в ProductId значение Settings->GameDevEosConstants.ProductId
433       Записывает в SandboxId значение Settings->GameDevEosConstants.SandboxId
434       Записывает в ClientId значение Settings->GameDevEosConstants.ClientCredentialsId
435       Записывает в ClientSecret значение Settings->GameDevEosConstants.ClientCredentialsSecret
436       Записывает в DeploymentId значение Settings->GameDevEosConstants.DeploymentId
437       Записывает в PlatformOptions.Reserved значение InReservedData
439       Выходит из ближайшего цикла или switch — break;
440     Ветка default
440       Операция — ;
443   Объявляет — const auto Utf8ProductId = StringCast<UTF8CHAR>(*ProductId);
444   Объявляет — const auto Utf8SandboxId = StringCast<UTF8CHAR>(*SandboxId);
445   Объявляет — const auto Utf8ClientId = StringCast<UTF8CHAR>(*ClientId);
446   Объявляет — const auto Utf8ClientSecret = StringCast<UTF8CHAR>(*ClientSecret);
447   Объявляет — const auto Utf8DeploymentId = StringCast<UTF8CHAR>(*DeploymentId);
449   Записывает в PlatformOptions.ClientCredentials.ClientId значение reinterpret_cast<const char*>(Utf8ClientId.Get())
450   Записывает в PlatformOptions.ClientCredentials.ClientSecret значение reinterpret_cast<const char*>(Utf8ClientSecret.Get())
451   Записывает в PlatformOptions.ProductId значение reinterpret_cast<const char*>(Utf8ProductId.Get())
452   Записывает в PlatformOptions.SandboxId значение reinterpret_cast<const char*>(Utf8SandboxId.Get())
453   Записывает в PlatformOptions.DeploymentId значение reinterpret_cast<const char*>(Utf8DeploymentId.Get())
454   Записывает в PlatformOptions.bIsServer значение EOS_FALSE
455   Записывает в PlatformOptions.Flags значение EOS_PF_DISABLE_OVERLAY
456   Записывает в PlatformOptions.TickBudgetInMilliseconds значение 0
457   Записывает в PlatformOptions.IntegratedPlatformOptionsContainerHandle значение nullptr
459   Записывает в PlatformHandle значение SDKManager->CreatePlatform(PlatformOptions)
```

<a id="sym-505820"></a>

## UE::MetaHuman::Authentication::FClientState::Login

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 463 · function

```
void UE::MetaHuman::Authentication::FClientState::Login(FOnLoginCompleteDelegate && InOnLoginCompleteDelegate,FOnLoginFailedDelegate && InOnLoginFailedDelegate)
```

AST · строки 463–474

```
465 Если (PlatformHandle.IsValid())
467   Объявляет — FCallbackContext* CallbackContext = FCallbackContext::Create();
468   Записывает в CallbackContext->ClientState значение this
469   Записывает в CallbackContext->OnLoginCompleteDelegate значение MoveTemp(InOnLoginCompleteDelegate)
470   Записывает в CallbackContext->OnLoginFailedDelegate значение MoveTemp(InOnLoginFailedDelegate)
472   Вызывает LoginUsingPersist(CallbackContext)
```

<a id="sym-505821"></a>

## UE::MetaHuman::Authentication::FClientState::Logout

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 476 · function

```
void UE::MetaHuman::Authentication::FClientState::Logout(FOnLogoutCompleteDelegate && InOnLogoutCompleteDelegate)
```

AST · строки 476–495

```
478 Если (PlatformHandle.IsValid() && EpicAccountId != nullptr)
481   Объявляет — EOS_Auth_LogoutOptions LogoutOptions = {};
482   Записывает в LogoutOptions.ApiVersion значение EOS_AUTH_LOGOUT_API_LATEST
483   Записывает в LogoutOptions.LocalUserId значение EpicAccountId
485   Объявляет — FCallbackContext* CallbackContext = FCallbackContext::Create();
486   Записывает в CallbackContext->ClientState значение this
487   Записывает в CallbackContext->OnLogoutCompleteDelegate значение MoveTemp(InOnLogoutCompleteDelegate)
488   Вызывает EOS_Auth_Logout(AuthHandle, &LogoutOptions, CallbackContext, LogoutCompletedCallbackFn)
491   Объявляет — EOS_Auth_DeletePersistentAuthOptions LogoutPersistentOptions = {};
492   Записывает в LogoutPersistentOptions.ApiVersion значение EOS_AUTH_DELETEPERSISTENTAUTH_API_LATEST
493   Вызывает EOS_Auth_DeletePersistentAuth(AuthHandle, &LogoutPersistentOptions, this, DeletePersistentAuthCompletedCallbackFn)
```

<a id="sym-505822"></a>

## UE::MetaHuman::Authentication::FClientState::TrySetAuthHeaderForUser

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 497 · function

```
bool UE::MetaHuman::Authentication::FClientState::TrySetAuthHeaderForUser(TSharedRef<IHttpRequest> Request)
```

AST · строки 497–522

```
499 Объявляет — bool bWasSet = false;
501 Объявляет — FScopeLock Lock(&StateLock);
502 Если (EpicAccountId != nullptr)
504   Объявляет — EOS_Auth_Token* UserAuthTokenPtr = nullptr;
505   Объявляет — EOS_Auth_CopyUserAuthTokenOptions CopyTokenOptions = { 0 };
506   Записывает в CopyTokenOptions.ApiVersion значение EOS_AUTH_COPYUSERAUTHTOKEN_API_LATEST
508   Объявляет — FString UserAuthToken;
509   Если (EOS_Auth_CopyUserAuthToken(AuthHandle, &CopyTokenOptions, EpicAccountId, &UserAuthTokenPtr) == EOS_EResult::EOS_Success)
511     Записывает в UserAuthToken значение UserAuthTokenPtr->AccessToken
512     Вызывает EOS_Auth_Token_Release(UserAuthTokenPtr)
515   Если (!UserAuthToken.IsEmpty())
517     Вызывает Request->SetHeader(TEXT("Authorization"), TEXT("Bearer ") + UserAuthToken)
518     Записывает в bWasSet значение true
521 Возвращает bWasSet
```

<a id="sym-505823"></a>

## UE::MetaHuman::Authentication::FClientState::CheckIfLoggedInAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 524 · function

```
void UE::MetaHuman::Authentication::FClientState::CheckIfLoggedInAsync(FOnCheckLoggedInCompletedDelegate && OnCheckLoggedInCompletedDelegate)
```

AST · строки 524–560

```
526 Ветка препроцессора — #if USE_EOS_LOGGED_IN_CHECK
527   Если (CheckedGetAuthHandle() && EOS_Auth_GetLoggedInAccountsCount(AuthHandle) == 0)
529     Объявляет — EOS_Auth_Credentials Credentials = { 0 };
530     Записывает в Credentials.ApiVersion значение EOS_AUTH_CREDENTIALS_API_LATEST
531     Записывает в Credentials.Type значение EOS_ELoginCredentialType::EOS_LCT_PersistentAuth
533     Объявляет — EOS_Auth_LoginOptions LoginOptions = { 0 };
534     Записывает в LoginOptions.ApiVersion значение EOS_AUTH_LOGIN_API_LATEST
535     Записывает в LoginOptions.ScopeFlags значение EOS_EAuthScopeFlags::EOS_AS_BasicProfile
537     Записывает в LoginOptions.LoginFlags значение LoginFlags = EOS_LF_NO_USER_INTERFACE
538     Записывает в LoginOptions.Credentials значение &Credentials
540     Объявляет — FCallbackContext* CallbackContext = new FCallbackContext;
541     Записывает в CallbackContext->ClientState значение this
542     Записывает в CallbackContext->OnLoginCompleteDelegate значение FOnLoginCompleteDelegate::CreateLambda([OnCheckLoggedInCompletedDelegate](TSharedRef<FClient> Client) { OnCheckLoggedInCompletedDelegate.ExecuteIfBound(true, Client->GetLoggedInAccountId(), Client->GetLoggedInAccountUserName()); })
546     Записывает в CallbackContext->OnLoginFailedDelegate значение FOnLoginFailedDelegate::CreateLambda([OnCheckLoggedInCompletedDelegate]() { OnCheckLoggedInCompletedDelegate.ExecuteIfBound(false, {}, {}); })
550     Вызывает EOS_Auth_Login(AuthHandle, &LoginOptions, CallbackContext, LoginPersistCompleteCallbackFn)
552   Иначе
555     Вызывает OnCheckLoggedInCompletedDelegate.ExecuteIfBound(AuthHandle != nullptr, GetLoggedInAccountId(), GetLoggedInUserName())
557   Ветка препроцессора — #else
558     Вызывает OnCheckLoggedInCompletedDelegate.ExecuteIfBound(CheckedGetAuthHandle() && EOS_Auth_GetLoggedInAccountsCount(AuthHandle) > 0)
```

<a id="sym-505824"></a>

## UE::MetaHuman::Authentication::FClientState::CheckIfLoggedInAsync::__anon3513c6c60102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 543 · function

```
UE::MetaHuman::Authentication::FClientState::CheckIfLoggedInAsync::__anon3513c6c60102(TSharedRef<FClient> Client)
```

Лямбда AST · строки 543–545

```
542 Захват лямбды — [OnCheckLoggedInCompletedDelegate]
544 Вызывает OnCheckLoggedInCompletedDelegate.ExecuteIfBound(true, Client->GetLoggedInAccountId(), Client->GetLoggedInAccountUserName())
```

<a id="sym-505825"></a>

## UE::MetaHuman::Authentication::FClientState::CheckIfLoggedInAsync::__anon3513c6c60202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 547 · function

```
UE::MetaHuman::Authentication::FClientState::CheckIfLoggedInAsync::__anon3513c6c60202()
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — [OnCheckLoggedInCompletedDelegate]
548 Вызывает OnCheckLoggedInCompletedDelegate.ExecuteIfBound(false, {}, {})
```

<a id="sym-505826"></a>

## UE::MetaHuman::Authentication::FClient::FClient

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 562 · function

```
UE::MetaHuman::Authentication::FClient::FClient(FPrivateToken)
```

AST · строки 562–565

```
564 Записывает в ClientState значение MakePimpl<FClientState>()
```

<a id="sym-505827"></a>

## UE::MetaHuman::Authentication::FClient::CreateClient

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 567 · function

```
TSharedRef<FClient> UE::MetaHuman::Authentication::FClient::CreateClient(EEosEnvironmentType EnvironmentType,void * InReserved)
```

AST · строки 567–572

```
569 Объявляет — TSharedRef<FClient> Client = MakeShared<FClient>(FClient::FPrivateToken());
570 Вызывает Client->ClientState->Init(Client, EnvironmentType, InReserved)
571 Возвращает Client
```

<a id="sym-505828"></a>

## UE::MetaHuman::Authentication::FClient::HasLoggedInUser

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 574 · function

```
void UE::MetaHuman::Authentication::FClient::HasLoggedInUser(FOnCheckLoggedInCompletedDelegate && OnCheckLoggedInCompletedDelegate)
```

AST · строки 574–577

```
576 Возвращает ClientState->CheckIfLoggedInAsync(Forward<FOnCheckLoggedInCompletedDelegate>(OnCheckLoggedInCompletedDelegate))
```

<a id="sym-505829"></a>

## UE::MetaHuman::Authentication::FClient::LoginAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 579 · function

```
void UE::MetaHuman::Authentication::FClient::LoginAsync(FOnLoginCompleteDelegate && OnLoginCompleteDelegate,FOnLoginFailedDelegate && OnLoginFailedDelegate)
```

AST · строки 579–582

```
581 Вызывает ClientState->Login(Forward<FOnLoginCompleteDelegate>(OnLoginCompleteDelegate), Forward<FOnLoginFailedDelegate>(OnLoginFailedDelegate))
```

<a id="sym-505830"></a>

## UE::MetaHuman::Authentication::FClient::LogoutAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 584 · function

```
void UE::MetaHuman::Authentication::FClient::LogoutAsync(FOnLogoutCompleteDelegate && OnLogoutCompleteDelegate)
```

AST · строки 584–587

```
586 Вызывает ClientState->Logout(Forward<FOnLogoutCompleteDelegate>(OnLogoutCompleteDelegate))
```

<a id="sym-505831"></a>

## UE::MetaHuman::Authentication::FClient::SetAuthHeaderForUserBlocking

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 589 · function

```
bool UE::MetaHuman::Authentication::FClient::SetAuthHeaderForUserBlocking(TSharedRef<IHttpRequest> Request)
```

Возвращает результат ClientState->TrySetAuthHeaderForUser с аргументами Request. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–592

```
591 Возвращает ClientState->TrySetAuthHeaderForUser(Request)
```

<a id="sym-505832"></a>

## UE::MetaHuman::Authentication::FClient::GetLoggedInAccountId

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 594 · function

```
FString UE::MetaHuman::Authentication::FClient::GetLoggedInAccountId() const
```

Возвращает результат ClientState->GetLoggedInAccountId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–597

```
596 Возвращает ClientState->GetLoggedInAccountId()
```

<a id="sym-505833"></a>

## UE::MetaHuman::Authentication::FClient::GetLoggedInAccountUserName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 599 · function

```
FString UE::MetaHuman::Authentication::FClient::GetLoggedInAccountUserName() const
```

Возвращает результат ClientState->GetLoggedInUserName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает ClientState->GetLoggedInUserName()
```

<a id="sym-505834"></a>

## UE::MetaHuman::Authentication::FClient::Tick

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthentication.cpp, строка 604 · function

```
void UE::MetaHuman::Authentication::FClient::Tick()
```

AST · строки 604–608

```
606 Вызывает check(ClientState->PlatformHandle)
607 Вызывает ClientState->PlatformHandle->Tick()
```

<a id="sym-505835"></a>

## UE::MetaHuman::Authentication::DECLARE_DELEGATE_ThreeParams

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 14 · prototype

```
UE::MetaHuman::Authentication::DECLARE_DELEGATE_ThreeParams(FOnCheckLoggedInCompletedDelegate,bool,FString,FString)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCheckLoggedInCompletedDelegate,bool,FString,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-505836"></a>

## UE::MetaHuman::Authentication::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 15 · prototype

```
UE::MetaHuman::Authentication::DECLARE_DELEGATE_OneParam(FOnLoginCompleteDelegate,TSharedRef<class FClient>)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLoginCompleteDelegate,TSharedRef<class FClient>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-505837"></a>

## UE::MetaHuman::Authentication::DECLARE_DELEGATE

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 16 · prototype

```
UE::MetaHuman::Authentication::DECLARE_DELEGATE(FOnLoginFailedDelegate)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLoginFailedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-505838"></a>

## UE::MetaHuman::Authentication::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 17 · prototype

```
UE::MetaHuman::Authentication::DECLARE_DELEGATE_OneParam(FOnLogoutCompleteDelegate,TSharedRef<class FClient>)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLogoutCompleteDelegate,TSharedRef<class FClient>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-505839"></a>

## UE::MetaHuman::Authentication::FClient::FPrivateToken::FPrivateToken

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 24 · prototype

```
UE::MetaHuman::Authentication::FClient::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-505840"></a>

## UE::MetaHuman::Authentication::FClient::FClient

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 27 · prototype

```
UE_API UE::MetaHuman::Authentication::FClient::FClient(FPrivateToken PrivateToken)
```

[Разбор связанной реализации](symbols-0506.md#sym-505826)

<a id="sym-505841"></a>

## UE::MetaHuman::Authentication::FClient::CreateClient

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 30 · prototype

```
UE_API TSharedRef<FClient> UE::MetaHuman::Authentication::FClient::CreateClient(EEosEnvironmentType EnvironmentType,void * InReserved=nullptr)
```

[Разбор связанной реализации](symbols-0506.md#sym-505827)

Комментарий исходника

```
create an instance of a MetaHuman cloud client for the given environment
NOTE: if GameDev the correct reserved data needs to be passed in
```

<a id="sym-505842"></a>

## UE::MetaHuman::Authentication::FClient::HasLoggedInUser

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 32 · prototype

```
UE_API void UE::MetaHuman::Authentication::FClient::HasLoggedInUser(FOnCheckLoggedInCompletedDelegate && OnCheckLoggedInCompletedDelegate)
```

[Разбор связанной реализации](symbols-0506.md#sym-505828)

Комментарий исходника

```
returns true if there's at least one logged in user for this client (will check auth token status)
```

<a id="sym-505843"></a>

## UE::MetaHuman::Authentication::FClient::LoginAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 34 · prototype

```
UE_API void UE::MetaHuman::Authentication::FClient::LoginAsync(FOnLoginCompleteDelegate && OnLoginCompleteDelegate,FOnLoginFailedDelegate && OnLoginFailedDelegate)
```

[Разбор связанной реализации](symbols-0506.md#sym-505829)

Комментарий исходника

```
Log in asynchronously and invoke delegate when done
```

<a id="sym-505844"></a>

## UE::MetaHuman::Authentication::FClient::LogoutAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 36 · prototype

```
UE_API void UE::MetaHuman::Authentication::FClient::LogoutAsync(FOnLogoutCompleteDelegate && OnLogoutCompleteDelegate)
```

[Разбор связанной реализации](symbols-0506.md#sym-505830)

Комментарий исходника

```
Log out asynchronously and invoke delegate when done
```

<a id="sym-505845"></a>

## UE::MetaHuman::Authentication::FClient::SetAuthHeaderForUserBlocking

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 39 · prototype

```
UE_API bool UE::MetaHuman::Authentication::FClient::SetAuthHeaderForUserBlocking(TSharedRef<IHttpRequest> Request)
```

[Разбор связанной реализации](symbols-0506.md#sym-505831)

Комментарий исходника

```
Set the authorization header for this user in the given request
NOTE: this might block waiting for an in-progress authentication process
```

<a id="sym-505846"></a>

## UE::MetaHuman::Authentication::FClient::GetLoggedInAccountId

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 41 · prototype

```
UE_API FString UE::MetaHuman::Authentication::FClient::GetLoggedInAccountId() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505832)

Комментарий исходника

```
return the currently logged in user's account id, or ""
```

<a id="sym-505847"></a>

## UE::MetaHuman::Authentication::FClient::GetLoggedInAccountUserName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 43 · prototype

```
UE_API FString UE::MetaHuman::Authentication::FClient::GetLoggedInAccountUserName() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505833)

Комментарий исходника

```
returns the currently logged in user's user name, or ""
```

<a id="sym-505848"></a>

## UE::MetaHuman::Authentication::FClient::Tick

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanCloudAuthenticationInternal.h, строка 45 · prototype

```
UE_API void UE::MetaHuman::Authentication::FClient::Tick()
```

[Разбор связанной реализации](symbols-0506.md#sym-505834)

Комментарий исходника

```
Tick client state to allow any background tasks to be completed. Useful for blocking calls that need to wait on the authentication flow
```

<a id="sym-505849"></a>

## UE::MetaHuman::CacheAvailable

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.cpp, строка 19 · function

```
bool UE::MetaHuman::CacheAvailable()
```

AST · строки 19–23

```
21 Объявляет — using namespace UE::DerivedData;
22 Возвращает (TryGetCache() != nullptr)
```

<a id="sym-505850"></a>

## UE::MetaHuman::TryCacheFetchAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.cpp, строка 25 · function

```
void UE::MetaHuman::TryCacheFetchAsync(const FString & CacheKeyString,FOnFetchedCacheDataDelegate && OnFetchedCacheDataDelegate)
```

AST · строки 25–75

```
27 Вызывает check(OnFetchedCacheDataDelegate.IsBound())
29 Объявляет — bool bCheckedCache = false;
30 Если (CacheAvailable())
33   Объявляет — using namespace UE::DerivedData;
34   Если (ICache* Cache = TryGetCache())
36     Записывает в bCheckedCache значение true
37     Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [CacheKeyString, Cache, OnFetchedCacheDataDelegate = MoveTemp(OnFetchedCacheDataDelegate)]() mutable { const FValueId CacheKeyValueId = FValueId::FromName(CacheKeyString); FCacheKey CacheKey; static const TCHAR* MetaHumanCacheBucketName = TEXT("MetaHumanCloudServices"); CacheKey.Bucket = FCacheBucket(MetaHumanCacheBucketName); CacheKey.Hash = FIoHash::HashBuffer(MakeMemoryView(FTCHARToUTF8(CacheKeyString))); // query either local or remote, we don't distinguish ECachePolicy QueryPolicy = ECachePolicy::Query; FCacheRecordPolicyBuilder PolicyBuilder(QueryPolicy); FCacheGetRequest Request; Request.Name = TEXT("MetaHumanServiceRequest"); Request.Key = CacheKey; Request.Policy = PolicyBuilder.Build(); FRequestOwner GetRequestOwner(EPriority::Blocking); Cache->Get(MakeArrayView(&Request, 1), GetRequestOwner, [&CacheKeyValueId, OnFetchedCacheDataDelegate=MoveTemp(OnFetchedCacheDataDelegate)](FCacheGetResponse&& Response) { if (Response.Status == EStatus::Ok) { const FCompressedBuffer& CompressedBuffer = Response.Record.GetValue(CacheKeyValueId).GetData(); OnFetchedCacheDataDelegate.ExecuteIfBound(CompressedBuffer.Decompress()); } else { OnFetchedCacheDataDelegate.ExecuteIfBound({}); } }); GetRequestOwner.Wait(); })
71 Если (!bCheckedCache)
73   Вызывает OnFetchedCacheDataDelegate.ExecuteIfBound({})
```

<a id="sym-505851"></a>

## UE::MetaHuman::TryCacheFetchAsync::__anon9d11b06b0102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.cpp, строка 38 · function

```
UE::MetaHuman::TryCacheFetchAsync::__anon9d11b06b0102()
```

Лямбда AST · строки 38–67

```
37 Захват лямбды — [CacheKeyString, Cache, OnFetchedCacheDataDelegate = MoveTemp(OnFetchedCacheDataDelegate)]
39 Объявляет — const FValueId CacheKeyValueId = FValueId::FromName(CacheKeyString);
40 Объявляет — FCacheKey CacheKey;
41 Объявляет — static const TCHAR* MetaHumanCacheBucketName = TEXT("MetaHumanCloudServices");
42 Записывает в CacheKey.Bucket значение FCacheBucket(MetaHumanCacheBucketName)
43 Записывает в CacheKey.Hash значение FIoHash::HashBuffer(MakeMemoryView(FTCHARToUTF8(CacheKeyString)))
45 Объявляет — ECachePolicy QueryPolicy = ECachePolicy::Query;
46 Объявляет — FCacheRecordPolicyBuilder PolicyBuilder(QueryPolicy);
47 Объявляет — FCacheGetRequest Request;
48 Записывает в Request.Name значение TEXT("MetaHumanServiceRequest")
49 Записывает в Request.Key значение CacheKey
50 Записывает в Request.Policy значение PolicyBuilder.Build()
52 Объявляет — FRequestOwner GetRequestOwner(EPriority::Blocking);
53 Вызывает Cache->Get(MakeArrayView(&Request, 1), GetRequestOwner, [&CacheKeyValueId, OnFetchedCacheDataDelegate=MoveTemp(OnFetchedCacheDataDelegate)](FCacheGetResponse&& Response) { if (Response.Status == EStatus::Ok) { const FCompressedBuffer& CompressedBuffer = Response.Record.GetValue(CacheKeyValueId).GetData(); OnFetchedCacheDataDelegate.ExecuteIfBound(CompressedBuffer.Decompress()); } else { OnFetchedCacheDataDelegate.ExecuteIfBound({}); } })
66 Вызывает GetRequestOwner.Wait()
```

<a id="sym-505852"></a>

## UE::MetaHuman::TryCacheFetchAsync::__anon9d11b06b0102::__anon9d11b06b0202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.cpp, строка 55 · function

```
UE::MetaHuman::TryCacheFetchAsync::__anon9d11b06b0102::__anon9d11b06b0202(FCacheGetResponse&& Response)
```

Лямбда AST · строки 55–65

```
54 Захват лямбды — [&CacheKeyValueId, OnFetchedCacheDataDelegate=MoveTemp(OnFetchedCacheDataDelegate)]
56 Если (Response.Status == EStatus::Ok)
58   Объявляет — const FCompressedBuffer& CompressedBuffer = Response.Record.GetValue(CacheKeyValueId).GetData();
59   Вызывает OnFetchedCacheDataDelegate.ExecuteIfBound(CompressedBuffer.Decompress())
61 Иначе
63   Вызывает OnFetchedCacheDataDelegate.ExecuteIfBound({})
```

<a id="sym-505853"></a>

## UE::MetaHuman::TryCacheFetch

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.cpp, строка 77 · function

```
FSharedBuffer UE::MetaHuman::TryCacheFetch(const FString & CacheKeyString)
```

AST · строки 77–115

```
79 Объявляет — FSharedBuffer HighFrequencyDataBuffer;
80 Если (CacheAvailable())
83   Объявляет — using namespace UE::DerivedData;
84   Если (ICache* Cache = TryGetCache())
86     Объявляет — const FValueId CacheKeyValueId = FValueId::FromName(CacheKeyString);
88     Объявляет — FCacheKey CacheKey;
89     Объявляет — static const TCHAR* MetaHumanCacheBucketName = TEXT("MetaHumanCloudServices");
90     Записывает в CacheKey.Bucket значение FCacheBucket(MetaHumanCacheBucketName)
91     Записывает в CacheKey.Hash значение FIoHash::HashBuffer(MakeMemoryView(FTCHARToUTF8(CacheKeyString)))
94     Объявляет — ECachePolicy QueryPolicy = ECachePolicy::Query;
95     Объявляет — FCacheRecordPolicyBuilder PolicyBuilder(QueryPolicy);
96     Объявляет — FCacheGetRequest Request;
97     Записывает в Request.Name значение TEXT("MetaHumanServiceRequest")
98     Записывает в Request.Key значение CacheKey
99     Записывает в Request.Policy значение PolicyBuilder.Build()
101     Объявляет — FRequestOwner GetRequestOwner(EPriority::Blocking);
102     Вызывает Cache->Get(MakeArrayView(&Request, 1), GetRequestOwner, [&HighFrequencyDataBuffer, &CacheKeyValueId](FCacheGetResponse&& Response) { if (Response.Status == EStatus::Ok) { const FCompressedBuffer& CompressedBuffer = Response.Record.GetValue(CacheKeyValueId).GetData(); HighFrequencyDataBuffer = CompressedBuffer.Decompress(); } })
111     Вызывает GetRequestOwner.Wait()
114 Возвращает HighFrequencyDataBuffer
```

<a id="sym-505854"></a>

## UE::MetaHuman::TryCacheFetch::__anon9d11b06b0302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.cpp, строка 104 · function

```
UE::MetaHuman::TryCacheFetch::__anon9d11b06b0302(FCacheGetResponse&& Response)
```

Лямбда AST · строки 104–110

```
103 Захват лямбды — [&HighFrequencyDataBuffer, &CacheKeyValueId]
105 Если (Response.Status == EStatus::Ok)
107   Объявляет — const FCompressedBuffer& CompressedBuffer = Response.Record.GetValue(CacheKeyValueId).GetData();
108   Записывает в HighFrequencyDataBuffer значение CompressedBuffer.Decompress()
```

<a id="sym-505855"></a>

## UE::MetaHuman::UpdateCacheAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.cpp, строка 117 · function

```
void UE::MetaHuman::UpdateCacheAsync(const FString & CacheKeyString,FSharedString InRequestName,FSharedBuffer InOutSharedBuffer)
```

AST · строки 117–144

```
119 Объявляет — const UMetaHumanCloudServicesSettings* Settings = GetDefault<UMetaHumanCloudServicesSettings>();
120 Объявляет — using namespace UE::DerivedData;
121 Если (ICache* Cache = TryGetCache())
123   Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [Cache, InOutSharedBuffer, CacheKeyString, InRequestName]() { const FValueId CacheKeyValueId = FValueId::FromName(CacheKeyString); FCacheKey CacheKey; CacheKey.Bucket = FCacheBucket(TEXT("MetaHumanCloudServices")); CacheKey.Hash = FIoHash::HashBuffer(MakeMemoryView(FTCHARToUTF8(CacheKeyString))); FCacheRecordBuilder RecordBuilder(CacheKey); FValue Value = FValue::Compress(InOutSharedBuffer); RecordBuilder.AddValue(CacheKeyValueId, Value); ECachePolicy StorePolicy = ECachePolicy::Default; FRequestOwner PutRequestOwner = FRequestOwner(EPriority::Normal); FCachePutRequest PutRequest = { InRequestName, RecordBuilder.Build(), StorePolicy }; Cache->Put(MakeArrayView(&PutRequest, 1), PutRequestOwner, [](FCachePutResponse&& Response) {}); PutRequestOwner.Wait(); })
```

<a id="sym-505856"></a>

## UE::MetaHuman::UpdateCacheAsync::__anon9d11b06b0402

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.cpp, строка 124 · function

```
UE::MetaHuman::UpdateCacheAsync::__anon9d11b06b0402()
```

Лямбда AST · строки 124–142

```
123 Захват лямбды — [Cache, InOutSharedBuffer, CacheKeyString, InRequestName]
125 Объявляет — const FValueId CacheKeyValueId = FValueId::FromName(CacheKeyString);
126 Объявляет — FCacheKey CacheKey;
127 Записывает в CacheKey.Bucket значение FCacheBucket(TEXT("MetaHumanCloudServices"))
128 Записывает в CacheKey.Hash значение FIoHash::HashBuffer(MakeMemoryView(FTCHARToUTF8(CacheKeyString)))
129 Объявляет — FCacheRecordBuilder RecordBuilder(CacheKey);
130 Объявляет — FValue Value = FValue::Compress(InOutSharedBuffer);
131 Вызывает RecordBuilder.AddValue(CacheKeyValueId, Value)
133 Объявляет — ECachePolicy StorePolicy = ECachePolicy::Default;
134 Объявляет — FRequestOwner PutRequestOwner = FRequestOwner(EPriority::Normal);
135 Объявляет — FCachePutRequest PutRequest = { InRequestName, RecordBuilder.Build(), StorePolicy };
140 Вызывает Cache->Put(MakeArrayView(&PutRequest, 1), PutRequestOwner, [](FCachePutResponse&& Response) {})
141 Вызывает PutRequestOwner.Wait()
```

<a id="sym-505857"></a>

## UE::MetaHuman::UpdateCacheAsync::__anon9d11b06b0402::__anon9d11b06b0502

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.cpp, строка 140 · function

```
UE::MetaHuman::UpdateCacheAsync::__anon9d11b06b0402::__anon9d11b06b0502(FCachePutResponse&& Response)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — []
140 Пустое тело функции.
```

<a id="sym-505858"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.h, строка 8 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFetchedCacheDataDelegate,FSharedBuffer)
```

Явное объявление · строки 8–8

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFetchedCacheDataDelegate,FSharedBuffer). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-505859"></a>

## UE::MetaHuman::CacheAvailable

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.h, строка 13 · prototype

```
bool UE::MetaHuman::CacheAvailable()
```

[Разбор связанной реализации](symbols-0506.md#sym-505849)

Комментарий исходника

```
returns true if at least a DDC is available
```

<a id="sym-505860"></a>

## UE::MetaHuman::TryCacheFetch

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.h, строка 15 · prototype

```
FSharedBuffer UE::MetaHuman::TryCacheFetch(const FString & KeyString)
```

[Разбор связанной реализации](symbols-0506.md#sym-505853)

Комментарий исходника

```
tries to find the given key in the cache and returns its contents if found (blocking)
```

<a id="sym-505861"></a>

## UE::MetaHuman::TryCacheFetchAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.h, строка 17 · prototype

```
void UE::MetaHuman::TryCacheFetchAsync(const FString & KeyString,FOnFetchedCacheDataDelegate && OnFetchedCacheDataDelegate)
```

[Разбор связанной реализации](symbols-0506.md#sym-505850)

Комментарий исходника

```
tries to find the given key in the cache asynchronously. The delegate is invoked with a valid, or empty, FSharedBuffer instance
```

<a id="sym-505862"></a>

## UE::MetaHuman::UpdateCacheAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanDdcUtils.h, строка 19 · prototype

```
void UE::MetaHuman::UpdateCacheAsync(const FString & KeyString,FSharedString InRequestName,FSharedBuffer InOutSharedBuffer)
```

[Разбор связанной реализации](symbols-0506.md#sym-505855)

Комментарий исходника

```
tries to update the cache entry for the given key with the given content (can silently fail)
```

<a id="sym-505863"></a>

## UE::MetaHuman::FRequestContextBase::FImpl::FImpl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 41 · prototype

```
UE::MetaHuman::FRequestContextBase::FImpl::FImpl()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-505864"></a>

## UE::MetaHuman::FRequestContextBase::FImpl::~FImpl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 42 · prototype

```
UE::MetaHuman::FRequestContextBase::FImpl::~FImpl()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-505865"></a>

## UE::MetaHuman::FRequestContextBase::FImpl::CheckRequestStatus

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 43 · prototype

```
void UE::MetaHuman::FRequestContextBase::FImpl::CheckRequestStatus()
```

[Разбор связанной реализации](symbols-0506.md#sym-505885)

<a id="sym-505866"></a>

## UE::MetaHuman::FRequestContextBase::FRequestContextBase

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 46 · function

```
UE::MetaHuman::FRequestContextBase::FRequestContextBase()
```

AST · строки 46–49

```
48 Записывает в BaseImpl значение MakePimpl<FImpl>()
```

<a id="sym-505867"></a>

## UE::MetaHuman::FRequestContextBase::FRequestContextBase

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 51 · function

```
UE::MetaHuman::FRequestContextBase::FRequestContextBase(TSharedRef<FMetaHumanServiceRequestBase> Owner)
```

AST · строки 51–55

```
53 Записывает в BaseImpl значение MakePimpl<FImpl>()
54 Записывает в BaseImpl->RequestOwner значение Owner
```

<a id="sym-505868"></a>

## UE::MetaHuman::ServiceAuthentication::CompleteLogin

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 74 · function

```
void UE::MetaHuman::ServiceAuthentication::CompleteLogin(bool bLoginStatus)
```

AST · строки 74–79

```
76 Записывает в bLoginStatusChecked значение true
77 Записывает в bLoggedIn значение bLoginStatus
78 Записывает в bAuthBusy значение false
```

<a id="sym-505869"></a>

## UE::MetaHuman::ServiceAuthentication::CheckCreateClient

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 81 · function

```
void UE::MetaHuman::ServiceAuthentication::CheckCreateClient()
```

AST · строки 81–90

```
83 Вызывает check(bInitialised)
84 Если (!AuthClient.IsValid())
86   Объявляет — const UMetaHumanCloudServicesSettings* Settings = GetDefault<UMetaHumanCloudServicesSettings>();
87   Объявляет — const Authentication::EEosEnvironmentType EosEnvironmentType = (Settings->ServiceEnvironment == EMetaHumanCloudServiceEnvironment::GameDev ? Authentication::EEosEnvironmentType::GameDev : Authentication::EEosEnvironmentType::Prod);
88   Записывает в AuthClient значение Authentication::FClient::CreateClient(EosEnvironmentType, InternalNonProdData ? InternalNonProdData->GetData() : nullptr)
```

<a id="sym-505870"></a>

## UE::MetaHuman::ServiceAuthentication::InitialiseAuthEnvironment

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 92 · function

```
void UE::MetaHuman::ServiceAuthentication::InitialiseAuthEnvironment(TSharedPtr<TArray<uint8>> NonProdData)
```

AST · строки 92–106

```
94 Вызывает check(!bShuttingDown)
95 Если (bInitialised)
98   Завершает вызов без значения
101 Записывает в InternalNonProdData значение NonProdData
102 Записывает в bLoginStatusChecked значение false
103 Записывает в bLoggedIn значение false
104 Записывает в bShuttingDown значение false
105 Записывает в bInitialised значение true
```

<a id="sym-505871"></a>

## UE::MetaHuman::ServiceAuthentication::ShutdownAuthEnvironment

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 108 · function

```
void UE::MetaHuman::ServiceAuthentication::ShutdownAuthEnvironment()
```

AST · строки 108–126

```
110 Если (!bInitialised)
112   Завершает вызов без значения
114 Объявляет — bool bNotShuttingDown = false;
115 Если (bShuttingDown.compare_exchange_weak(bNotShuttingDown, true))
117   Объявляет — const bool bAuthWasBusy = bAuthBusy.exchange(true);
118   Если (bAuthWasBusy)
120     Вызывает UE_LOGFMT(LogMetaHumanServiceClient, Warning, "Shutting down auth environment while authentication operation is in progress")
122   Вызывает AuthClient.Reset()
123   Записывает в bInitialised значение false
124   Записывает в bShuttingDown значение false
```

<a id="sym-505872"></a>

## UE::MetaHuman::ServiceAuthentication::CheckHasLoggedInUserAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 128 · function

```
void UE::MetaHuman::ServiceAuthentication::CheckHasLoggedInUserAsync(FOnCheckHasLoggedInUserCompleteDelegate && OnCheckHasLoggedInUserCompleteDelegate)
```

AST · строки 128–159

```
130 Вызывает CheckCreateClient()
132 Объявляет — bool bNotBusy = false;
133 Если (bAuthBusy.compare_exchange_strong(bNotBusy, true))
135   Вызывает AuthClient->HasLoggedInUser(FOnCheckHasLoggedInUserCompleteDelegate::CreateLambda([OnCheckHasLoggedInUserCompleteDelegate = MoveTemp(OnCheckHasLoggedInUserCompleteDelegate)](bool bUserLoggedIn, FString InUserId, FString InUserName) { CompleteLogin(bUserLoggedIn); OnCheckHasLoggedInUserCompleteDelegate.ExecuteIfBound(bLoggedIn, InUserId, InUserName); bAuthBusy = false; }))
142 Иначе
144   Вызывает AsyncTask(ENamedThreads::Type::AnyBackgroundThreadNormalTask, [OnCheckHasLoggedInUserCompleteDelegate = Forward<FOnCheckHasLoggedInUserCompleteDelegate>(OnCheckHasLoggedInUserCompleteDelegate)] () mutable { while (!bShuttingDown && bAuthBusy) { FPlatformProcess::Sleep(0.75f); } if (!bShuttingDown) { // move to the game task since most of the delegates for this deal with UI or Rendering in some form AsyncTask(ENamedThreads::Type::GameThread, [OnCheckHasLoggedInUserCompleteDelegate = MoveTemp(OnCheckHasLoggedInUserCompleteDelegate)]() { OnCheckHasLoggedInUserCompleteDelegate.ExecuteIfBound(bLoggedIn, AuthClient->GetLoggedInAccountId(), AuthClient->GetLoggedInAccountUserName()); }); } })
```

<a id="sym-505873"></a>

## UE::MetaHuman::ServiceAuthentication::CheckHasLoggedInUserAsync::__anon9638e7290202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 136 · function

```
UE::MetaHuman::ServiceAuthentication::CheckHasLoggedInUserAsync::__anon9638e7290202(bool bUserLoggedIn, FString InUserId, FString InUserName)
```

Лямбда AST · строки 136–140

```
135 Захват лямбды — [OnCheckHasLoggedInUserCompleteDelegate = MoveTemp(OnCheckHasLoggedInUserCompleteDelegate)]
137 Вызывает CompleteLogin(bUserLoggedIn)
138 Вызывает OnCheckHasLoggedInUserCompleteDelegate.ExecuteIfBound(bLoggedIn, InUserId, InUserName)
139 Записывает в bAuthBusy значение false
```

<a id="sym-505874"></a>

## UE::MetaHuman::ServiceAuthentication::CheckHasLoggedInUserAsync::__anon9638e7290302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 145 · function

```
UE::MetaHuman::ServiceAuthentication::CheckHasLoggedInUserAsync::__anon9638e7290302()
```

Лямбда AST · строки 145–157

```
144 Захват лямбды — [OnCheckHasLoggedInUserCompleteDelegate = Forward<FOnCheckHasLoggedInUserCompleteDelegate>(OnCheckHasLoggedInUserCompleteDelegate)]
146 Цикл с условием — while (!bShuttingDown && bAuthBusy)
148   Вызывает FPlatformProcess::Sleep(0.75f)
150 Если (!bShuttingDown)
153   Вызывает AsyncTask(ENamedThreads::Type::GameThread, [OnCheckHasLoggedInUserCompleteDelegate = MoveTemp(OnCheckHasLoggedInUserCompleteDelegate)]() { OnCheckHasLoggedInUserCompleteDelegate.ExecuteIfBound(bLoggedIn, AuthClient->GetLoggedInAccountId(), AuthClient->GetLoggedInAccountUserName()); })
```

<a id="sym-505875"></a>

## UE::MetaHuman::ServiceAuthentication::CheckHasLoggedInUserAsync::__anon9638e7290302::__anon9638e7290402

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 153 · function

```
UE::MetaHuman::ServiceAuthentication::CheckHasLoggedInUserAsync::__anon9638e7290302::__anon9638e7290402()
```

Лямбда AST · строки 153–155

```
153 Захват лямбды — [OnCheckHasLoggedInUserCompleteDelegate = MoveTemp(OnCheckHasLoggedInUserCompleteDelegate)]
154 Вызывает OnCheckHasLoggedInUserCompleteDelegate.ExecuteIfBound(bLoggedIn, AuthClient->GetLoggedInAccountId(), AuthClient->GetLoggedInAccountUserName())
```

<a id="sym-505876"></a>

## UE::MetaHuman::ServiceAuthentication::LogoutFromAuthEnvironment

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 161 · function

```
void UE::MetaHuman::ServiceAuthentication::LogoutFromAuthEnvironment(FOnLogoutCompleteDelegate && OnLogoutCompleteDelegate)
```

AST · строки 161–174

```
163 Вызывает CheckCreateClient()
165 Объявляет — bool bNotBusy = false;
166 Если (bAuthBusy.compare_exchange_strong(bNotBusy, true))
168   Вызывает AuthClient->LogoutAsync(Authentication::FOnLogoutCompleteDelegate::CreateLambda([LogoutCompleteDelegate = MoveTemp(OnLogoutCompleteDelegate)](TSharedRef<Authentication::FClient>) { CompleteLogin(false); LogoutCompleteDelegate.ExecuteIfBound(); }))
```

<a id="sym-505877"></a>

## UE::MetaHuman::ServiceAuthentication::LogoutFromAuthEnvironment::__anon9638e7290502

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 169 · function

```
UE::MetaHuman::ServiceAuthentication::LogoutFromAuthEnvironment::__anon9638e7290502(TSharedRef<Authentication::FClient>)
```

Лямбда AST · строки 169–172

```
168 Захват лямбды — [LogoutCompleteDelegate = MoveTemp(OnLogoutCompleteDelegate)]
170 Вызывает CompleteLogin(false)
171 Вызывает LogoutCompleteDelegate.ExecuteIfBound()
```

<a id="sym-505878"></a>

## UE::MetaHuman::ServiceAuthentication::LoginToAuthEnvironment

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 176 · function

```
void UE::MetaHuman::ServiceAuthentication::LoginToAuthEnvironment(FOnLoginCompleteDelegate && OnLoginCompleteDelegate,FOnLoginFailedDelegate && OnLoginFailedDelegate)
```

AST · строки 176–195

```
178 Вызывает CheckCreateClient()
180 Объявляет — bool bNotBusy = false;
181 Если (!bLoggedIn && bAuthBusy.compare_exchange_strong(bNotBusy, true))
184   Вызывает AuthClient->LoginAsync(Authentication::FOnLoginCompleteDelegate::CreateLambda([LoginCompleteDelegate = MoveTemp(OnLoginCompleteDelegate)](TSharedRef<Authentication::FClient> EosAuthClient) { CompleteLogin(true); LoginCompleteDelegate.ExecuteIfBound(EosAuthClient->GetLoggedInAccountId()); }), Authentication::FOnLoginFailedDelegate::CreateLambda([LoginFailedDelegate = MoveTemp(OnLoginFailedDelegate)]() { CompleteLogin(false); LoginFailedDelegate.ExecuteIfBound(); }))
```

<a id="sym-505879"></a>

## UE::MetaHuman::ServiceAuthentication::LoginToAuthEnvironment::__anon9638e7290602

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 185 · function

```
UE::MetaHuman::ServiceAuthentication::LoginToAuthEnvironment::__anon9638e7290602(TSharedRef<Authentication::FClient> EosAuthClient)
```

Лямбда AST · строки 185–188

```
184 Захват лямбды — [LoginCompleteDelegate = MoveTemp(OnLoginCompleteDelegate)]
186 Вызывает CompleteLogin(true)
187 Вызывает LoginCompleteDelegate.ExecuteIfBound(EosAuthClient->GetLoggedInAccountId())
```

<a id="sym-505880"></a>

## UE::MetaHuman::ServiceAuthentication::LoginToAuthEnvironment::__anon9638e7290702

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 190 · function

```
UE::MetaHuman::ServiceAuthentication::LoginToAuthEnvironment::__anon9638e7290702()
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — [LoginFailedDelegate = MoveTemp(OnLoginFailedDelegate)]
191 Вызывает CompleteLogin(false)
192 Вызывает LoginFailedDelegate.ExecuteIfBound()
```

<a id="sym-505881"></a>

## UE::MetaHuman::ServiceAuthentication::SetAuthHeader

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 197 · function

```
void UE::MetaHuman::ServiceAuthentication::SetAuthHeader(FHttpRequestPtr Request)
```

AST · строки 197–209

```
199 Объявляет — bool bWasSet = false;
200 Если (AuthClient.IsValid())
202   Записывает в bWasSet значение AuthClient->SetAuthHeaderForUserBlocking(Request.ToSharedRef())
204 Если (!bWasSet)
207   Вызывает Request->SetHeader(TEXT("Authorization"), TEXT("Bearer TOKEN"))
```

<a id="sym-505882"></a>

## UE::MetaHuman::ServiceAuthentication::TickAuthClient

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 211 · function

```
void UE::MetaHuman::ServiceAuthentication::TickAuthClient()
```

AST · строки 211–216

```
213 Вызывает CheckCreateClient()
215 Вызывает AuthClient->Tick()
```

<a id="sym-505883"></a>

## UE::MetaHuman::CreateHttpRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 220 · function

```
TSharedRef<IHttpRequest> UE::MetaHuman::CreateHttpRequest()
```

AST · строки 220–234

```
222 Объявляет — const UMetaHumanCloudServicesSettings* Settings = GetDefault<UMetaHumanCloudServicesSettings>();
223 Если (!RetryManager.IsValid())
225   Записывает в RetryManager значение MakeShared<FHttpRetrySystem::FManager>(Settings->RetryCount, Settings->Timeout)
226   Вызывает RetryCodes.Add(500)
227   Вызывает RetryCodes.Add(502)
228   Вызывает RetryCodes.Add(503)
229   Вызывает RetryCodes.Add(504)
231 Объявляет — const TSharedRef<IHttpRequest> HttpRequest = RetryManager->CreateRequest(Settings->RetryCount, Settings->Timeout, RetryCodes);
232 Вызывает HttpRequest->SetHeader(TEXT("User-Agent"), "X-UnrealEngine-Agent")
233 Возвращает HttpRequest
```

<a id="sym-505884"></a>

## UE::MetaHuman::HttpErrorReporterHelper

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 236 · function

```
EMetaHumanServiceRequestResult UE::MetaHuman::HttpErrorReporterHelper(const int32 HttpErrorCode)
```

AST · строки 236–281

```
238 Объявляет — EMetaHumanServiceRequestResult Result = EMetaHumanServiceRequestResult::ServerError;
239 Выбор ветви — switch (const int32 ErrorClass = HttpErrorCode / 100)
241   Ветка 4
242     Выбор ветви — switch (HttpErrorCode)
244       Ветка EHttpResponseCodes::Denied
245         Записывает в Result значение EMetaHumanServiceRequestResult::Unauthorized
246         Выходит из ближайшего цикла или switch — break;
247       Ветка EHttpResponseCodes::Forbidden
248         Записывает в Result значение EMetaHumanServiceRequestResult::EulaNotAccepted
249         Выходит из ближайшего цикла или switch — break;
250       Ветка EHttpResponseCodes::TooManyRequests
251         Записывает в Result значение EMetaHumanServiceRequestResult::Busy
252         Выходит из ближайшего цикла или switch — break;
253       Ветка default
254         Записывает в Result значение EMetaHumanServiceRequestResult::InvalidArguments
255         Выходит из ближайшего цикла или switch — break;
257     Выходит из ближайшего цикла или switch — break;
258   Ветка 5
260     Выбор ветви — switch (HttpErrorCode)
262       Ветка 502
263       Ветка 504
264         Записывает в Result значение EMetaHumanServiceRequestResult::GatewayError
265         Выходит из ближайшего цикла или switch — break;
266       Ветка 503
267         Записывает в Result значение EMetaHumanServiceRequestResult::Busy
268         Выходит из ближайшего цикла или switch — break;
269       Ветка default
270         Выходит из ближайшего цикла или switch — break;
273     Выходит из ближайшего цикла или switch — break;
274   Ветка 2
275     Записывает в Result значение EMetaHumanServiceRequestResult::Ok
276     Выходит из ближайшего цикла или switch — break;
277   Ветка default
278     Выходит из ближайшего цикла или switch — break;
280 Возвращает Result
```

<a id="sym-505885"></a>

## UE::MetaHuman::FRequestContextBase::FImpl::CheckRequestStatus

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 283 · function

```
void UE::MetaHuman::FRequestContextBase::FImpl::CheckRequestStatus()
```

Границы Ctags · строки 283–345

```
285 Объявляет — const UMetaHumanCloudServicesSettings* Settings = GetDefault<UMetaHumanCloudServicesSettings>();
286 Объявляет — const TSharedRef<IHttpRequest> ProgressRequest = CreateHttpRequest();
287 Вызывает ProgressRequest->SetURL(PollUri + TEXT("?waitSeconds=") + FString::FromInt(Settings->LongPollTimeout))
288 Вызывает ProgressRequest->SetVerb("GET")
289 Вызывает ProgressRequest->SetHeader("Content-Type", TEXT("application/json"))
290 Вызывает SetAuthHeader(ProgressRequest)
292 Вызывает ProgressRequest->OnProcessRequestComplete().BindLambda([this, Settings](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bCompletedOk) { int32 ResponseCode = bCompletedOk && Response ? Response->GetResponseCode() : -1; // while the service is processing the request it will keep returning OK (or fail) if (EHttpResponseCodes::IsOk(ResponseCode)) { const FString ContentType = Response->GetHeader(TEXT("Content-Type")); if (ContentType.Equals(TEXT("application/octet-stream"))) { // the work is complete RequestOwner->MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(1.0f); RequestOwner->OnRequestCompleted(Response->GetContent(), Outer); } else { TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(Response->GetContentAsString()); TSharedPtr<FJsonObject> ResponseJson; if (FJsonSerializer::Deserialize(JsonReader, ResponseJson)) { const FString Status = ResponseJson->GetStringField(TEXT("status")); if (Status.Equals(TEXT("QUEUED"))) { RequestOwner->MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(0.5f); } else if (Status.Equals(TEXT("RUNNING"))) { RequestOwner->MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(0.75f); } else if (Status.Equals(TEXT("FAILED"))) { ResponseCode = 500; } if (EHttpResponseCodes::IsOk(ResponseCode)) { // keep checking CheckRequestStatus(); } } else { ResponseCode = 500; } } } if (EHttpResponseCodes::IsOk(ResponseCode) == false) { RequestOwner->OnRequestFailed(HttpErrorReporterHelper(ResponseCode), Outer); } })
344 Вызывает ProgressRequest->ProcessRequest()
```

<a id="sym-505886"></a>

## UE::MetaHuman::FRequestContextBase::FImpl::CheckRequestStatus::__anon9638e7290802

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 293 · function

```
UE::MetaHuman::FRequestContextBase::FImpl::CheckRequestStatus::__anon9638e7290802(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bCompletedOk)
```

Лямбда AST · строки 293–343

```
292 Захват лямбды — [this, Settings]
294 Объявляет — int32 ResponseCode = bCompletedOk && Response ? Response->GetResponseCode() : -1;
297 Если (EHttpResponseCodes::IsOk(ResponseCode))
299   Объявляет — const FString ContentType = Response->GetHeader(TEXT("Content-Type"));
300   Если (ContentType.Equals(TEXT("application/octet-stream")))
303     Вызывает RequestOwner->MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(1.0f)
304     Вызывает RequestOwner->OnRequestCompleted(Response->GetContent(), Outer)
306   Иначе
308     Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(Response->GetContentAsString());
309     Объявляет — TSharedPtr<FJsonObject> ResponseJson;
310     Если (FJsonSerializer::Deserialize(JsonReader, ResponseJson))
312       Объявляет — const FString Status = ResponseJson->GetStringField(TEXT("status"));
313       Если (Status.Equals(TEXT("QUEUED")))
315         Вызывает RequestOwner->MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(0.5f)
317       Иначе
317         Если (Status.Equals(TEXT("RUNNING")))
319           Вызывает RequestOwner->MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(0.75f)
321         Иначе
321           Если (Status.Equals(TEXT("FAILED")))
323             Записывает в ResponseCode значение 500
326       Если (EHttpResponseCodes::IsOk(ResponseCode))
329         Вызывает CheckRequestStatus()
332     Иначе
334       Записывает в ResponseCode значение 500
339 Если (EHttpResponseCodes::IsOk(ResponseCode) == false)
341   Вызывает RequestOwner->OnRequestFailed(HttpErrorReporterHelper(ResponseCode), Outer)
```

<a id="sym-505887"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::ExecuteRequestAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 348 · function

```
void UE::MetaHuman::FMetaHumanServiceRequestBase::ExecuteRequestAsync(FRequestContextBasePtr Context)
```

AST · строки 348–361

```
351 Если (!DoesSharedInstanceExist())
353   Завершает вызов без значения
355 Если (TSharedPtr<IHttpRequest> HttpRequest = CreateRequest(Context))
357   Вызывает OnMetaHumanServiceRequestBeginDelegate.ExecuteIfBound()
358   Вызывает SetAuthHeader(HttpRequest)
359   Вызывает HttpRequest->ProcessRequest()
```

<a id="sym-505888"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 363 · function

```
TSharedPtr<IHttpRequest> UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest(FRequestContextBasePtr Context)
```

AST · строки 363–489

```
365 Объявляет — const UMetaHumanCloudServicesSettings* Settings = GetDefault<UMetaHumanCloudServicesSettings>();
366 Объявляет — const TSharedRef<IHttpRequest> HttpRequest = CreateHttpRequest();
370 Если (!Context.IsValid())
373   Записывает в Context значение MakeShared<FRequestContextBase>()
375 Записывает в Context->BaseImpl->Outer значение Context
376 Записывает в Context->BaseImpl->RequestOwner значение AsShared()
380 Если (!DoBuildRequest(HttpRequest, Context))
382   Возвращает {}
386 Объявляет — TSharedPtr<FMetaHumanServiceRequestBase> Owner = AsShared();
387 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([Owner, Settings, Context](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bCompletedOk) { int32 ResponseCode = bCompletedOk && Response ? Response->GetResponseCode() : -1; if (ResponseCode == EHttpResponseCodes::Ok) { // subclass handles unpacking payload and forwarding to user delegates Owner->OnRequestCompleted(Response->GetContent(), Context); } else if (ResponseCode == EHttpResponseCodes::Accepted) { // the service request has been accepted but is still in progress, response can be polled for progress until it returns 302 and download link Context->BaseImpl->PollUri = Response->GetHeader(TEXT("Location")); if (!Context->BaseImpl->PollUri.IsEmpty()) { float Timeout = FCString::Atof(*Response->GetHeader(TEXT("Retry-After"))); if (Timeout == 0.0f) { UE_LOGFMT(LogMetaHumanServiceClient, Warning, "Service returned invalid timeout, using default"); Timeout = Settings->Timeout; } Context->BaseImpl->RequestOwner = Owner; Owner->MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(0.25f); Context->BaseImpl->CheckRequestStatus(); } else { Owner->OnRequestFailed(EMetaHumanServiceRequestResult::ServerError, Context); } } else if (ResponseCode == EHttpResponseCodes::Denied) { ///////////////////////////////////////////////////////////////////////////////////////////// // authenticate or wait for another task to do it CheckCreateClient(); bool bNotBusy = false; if (bAuthBusy.compare_exchange_strong(bNotBusy, true)) { // user is not logged in, we need to get a token before we can issue a request to whatever service we're dealing with
						
						AuthClient->LoginAsync(Authentication::FOnLoginCompleteDelegate::CreateLambda([Owner, Request](TSharedRef<Authentication::FClient> EosAuthClient)
							{
								CompleteLogin(true);
								// re-issue the request with the auth token
								SetAuthHeader(Request);
								Request->ProcessRequest();
							}),
							Authentication::FOnLoginFailedDelegate::CreateLambda([Owner, Context]() {
								AsyncTask(ENamedThreads::GameThread, [Owner, Context]()
									{
										CompleteLogin(false);
										Owner->OnRequestFailed(EMetaHumanServiceRequestResult::LoginFailed, Context);
									});
							}));
					}
					else
					{
						// some other task is handling authentication so in the meantime we'll just hang around waiting until it's done
						const auto StartWaitTime = FPlatformTime::Seconds();
						AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [Owner, Request, Context, EndWaitTime = StartWaitTime + Settings->AuthTimeout, AuthPollInterval = Settings->AuthPollInterval]()
							{
								while (!bShuttingDown && bAuthBusy && FPlatformTime::Seconds() < EndWaitTime)
								{
									// authentication is measured in seconds, so 1/2 second is a reasonable interval to wait between checks
									FPlatformProcess::Sleep(AuthPollInterval);
								}
								if (!bShuttingDown)
								{
									if (!bAuthBusy)
									{
										// if we've not timed out we can try again and re-issue the request (the token is probably valid) SetAuthHeader(Request); Request->ProcessRequest(); } else { // timed out AsyncTask(ENamedThreads::GameThread, [Owner, Context]() { // make sure the caller can take some action Owner->OnRequestFailed(EMetaHumanServiceRequestResult::Timeout, Context); }); } } // else shutting down }); } } else { EMetaHumanServiceRequestResult Result = HttpErrorReporterHelper(ResponseCode); if (Result == EMetaHumanServiceRequestResult::GatewayError || Result == EMetaHumanServiceRequestResult::Busy) { UE_LOGFMT(LogMetaHumanServiceClient, Warning, "Got retriable error; Retry manager failed to intercept"); } Owner->OnRequestFailed(Result, Context); } } )
488 Возвращает HttpRequest
```

<a id="sym-505889"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest::__anon9638e7290902

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 388 · function

```
UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest::__anon9638e7290902(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bCompletedOk)
```

Лямбда AST · строки 388–485

```
387 Захват лямбды — [Owner, Settings, Context]
389 Объявляет — int32 ResponseCode = bCompletedOk && Response ? Response->GetResponseCode() : -1;
390 Если (ResponseCode == EHttpResponseCodes::Ok)
393   Вызывает Owner->OnRequestCompleted(Response->GetContent(), Context)
395 Иначе
395   Если (ResponseCode == EHttpResponseCodes::Accepted)
398     Записывает в Context->BaseImpl->PollUri значение Response->GetHeader(TEXT("Location"))
399     Если (!Context->BaseImpl->PollUri.IsEmpty())
401       Объявляет — float Timeout = FCString::Atof(*Response->GetHeader(TEXT("Retry-After")));
402       Если (Timeout == 0.0f)
404         Вызывает UE_LOGFMT(LogMetaHumanServiceClient, Warning, "Service returned invalid timeout, using default")
405         Записывает в Timeout значение Settings->Timeout
407       Записывает в Context->BaseImpl->RequestOwner значение Owner
408       Вызывает Owner->MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(0.25f)
409       Вызывает Context->BaseImpl->CheckRequestStatus()
411     Иначе
413       Вызывает Owner->OnRequestFailed(EMetaHumanServiceRequestResult::ServerError, Context)
416   Иначе
416     Если (ResponseCode == EHttpResponseCodes::Denied)
421       Вызывает CheckCreateClient()
423       Объявляет — bool bNotBusy = false;
424       Если (bAuthBusy.compare_exchange_strong(bNotBusy, true))
428         Вызывает AuthClient->LoginAsync(Authentication::FOnLoginCompleteDelegate::CreateLambda([Owner, Request](TSharedRef<Authentication::FClient> EosAuthClient) { CompleteLogin(true); // re-issue the request with the auth token SetAuthHeader(Request); Request->ProcessRequest(); }), Authentication::FOnLoginFailedDelegate::CreateLambda([Owner, Context]() { AsyncTask(ENamedThreads::GameThread, [Owner, Context]() { CompleteLogin(false); Owner->OnRequestFailed(EMetaHumanServiceRequestResult::LoginFailed, Context); }); }))
443       Иначе
446         Объявляет — const auto StartWaitTime = FPlatformTime::Seconds();
447         Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [Owner, Request, Context, EndWaitTime = StartWaitTime + Settings->AuthTimeout, AuthPollInterval = Settings->AuthPollInterval]() { while (!bShuttingDown && bAuthBusy && FPlatformTime::Seconds() < EndWaitTime) { // authentication is measured in seconds, so 1/2 second is a reasonable interval to wait between checks FPlatformProcess::Sleep(AuthPollInterval); } if (!bShuttingDown) { if (!bAuthBusy) { // if we've not timed out we can try again and re-issue the request (the token is probably valid) SetAuthHeader(Request); Request->ProcessRequest(); } else { // timed out AsyncTask(ENamedThreads::GameThread, [Owner, Context]() { // make sure the caller can take some action Owner->OnRequestFailed(EMetaHumanServiceRequestResult::Timeout, Context); }); } } // else shutting down })
476     Иначе
478       Объявляет — EMetaHumanServiceRequestResult Result = HttpErrorReporterHelper(ResponseCode);
479       Если (Result == EMetaHumanServiceRequestResult::GatewayError || Result == EMetaHumanServiceRequestResult::Busy)
481         Вызывает UE_LOGFMT(LogMetaHumanServiceClient, Warning, "Got retriable error; Retry manager failed to intercept")
483       Вызывает Owner->OnRequestFailed(Result, Context)
```

<a id="sym-505890"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest::__anon9638e7290902::__anon9638e7290a02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 429 · function

```
UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest::__anon9638e7290902::__anon9638e7290a02(TSharedRef<Authentication::FClient> EosAuthClient)
```

Лямбда AST · строки 429–434

```
428 Захват лямбды — [Owner, Request]
430 Вызывает CompleteLogin(true)
432 Вызывает SetAuthHeader(Request)
433 Вызывает Request->ProcessRequest()
```

<a id="sym-505891"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest::__anon9638e7290902::__anon9638e7290b02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 435 · function

```
UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest::__anon9638e7290902::__anon9638e7290b02()
```

Лямбда AST · строки 435–441

```
435 Захват лямбды — [Owner, Context]
436 Вызывает AsyncTask(ENamedThreads::GameThread, [Owner, Context]() { CompleteLogin(false); Owner->OnRequestFailed(EMetaHumanServiceRequestResult::LoginFailed, Context); })
```

<a id="sym-505892"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest::__anon9638e7290902::__anon9638e7290b02::__anon9638e7290c02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 437 · function

```
UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest::__anon9638e7290902::__anon9638e7290b02::__anon9638e7290c02()
```

Лямбда AST · строки 437–440

```
436 Захват лямбды — [Owner, Context]
438 Вызывает CompleteLogin(false)
439 Вызывает Owner->OnRequestFailed(EMetaHumanServiceRequestResult::LoginFailed, Context)
```

<a id="sym-505893"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest::__anon9638e7290902::__anon9638e7290d02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 448 · function

```
UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest::__anon9638e7290902::__anon9638e7290d02()
```

Лямбда AST · строки 448–473

```
447 Захват лямбды — [Owner, Request, Context, EndWaitTime = StartWaitTime + Settings->AuthTimeout, AuthPollInterval = Settings->AuthPollInterval]
449 Цикл с условием — while (!bShuttingDown && bAuthBusy && FPlatformTime::Seconds() < EndWaitTime)
452   Вызывает FPlatformProcess::Sleep(AuthPollInterval)
454 Если (!bShuttingDown)
456   Если (!bAuthBusy)
459     Вызывает SetAuthHeader(Request)
460     Вызывает Request->ProcessRequest()
462   Иначе
465     Вызывает AsyncTask(ENamedThreads::GameThread, [Owner, Context]() { // make sure the caller can take some action Owner->OnRequestFailed(EMetaHumanServiceRequestResult::Timeout, Context); })
```

<a id="sym-505894"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest::__anon9638e7290902::__anon9638e7290d02::__anon9638e7290e02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanServiceRequest.cpp, строка 466 · function

```
UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest::__anon9638e7290902::__anon9638e7290d02::__anon9638e7290e02()
```

Лямбда AST · строки 466–469

```
465 Захват лямбды — [Owner, Context]
468 Вызывает Owner->OnRequestFailed(EMetaHumanServiceRequestResult::Timeout, Context)
```

<a id="sym-505895"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanTDSUtils)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-505896"></a>

## UE::MetaHuman::TDSUtils::FScopedExchangeCodeHandler::FScopedExchangeCodeHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 22 · function

```
UE::MetaHuman::TDSUtils::FScopedExchangeCodeHandler::FScopedExchangeCodeHandler(const FString & InTemplateHost,const FString & InTemplateName,const FString & InClientId)
```

AST · строки 22–26

```
23 Инициализирует — : FExchangeCodeHandler(InTemplateHost, InTemplateName, InClientId)
25 Вызывает Acquire()
```

<a id="sym-505897"></a>

## UE::MetaHuman::TDSUtils::FScopedExchangeCodeHandler::~FScopedExchangeCodeHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 28 · function

```
UE::MetaHuman::TDSUtils::FScopedExchangeCodeHandler::~FScopedExchangeCodeHandler()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Release()
```

<a id="sym-505898"></a>

## UE::MetaHuman::TDSUtils::Private::CreateGetRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 35 · function

```
const TSharedRef<IHttpRequest> UE::MetaHuman::TDSUtils::Private::CreateGetRequest(const FString & InUrl)
```

AST · строки 35–44

```
37 Объявляет — const TSharedRef<IHttpRequest> Request = FHttpModule::Get().CreateRequest();
38 Вызывает Request->SetTimeout(30.f)
39 Вызывает Request->SetVerb(TEXT("GET"))
40 Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
41 Вызывает Request->SetURL(InUrl)
43 Возвращает Request
```

<a id="sym-505899"></a>

## UE::MetaHuman::TDSUtils::Private::PutInFlight

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 50 · function

```
void UE::MetaHuman::TDSUtils::Private::PutInFlight(const FString & InMethodName,TFuture<TFutureType> && InFuture,TFunc InCallback)
```

AST · строки 50–73

```
52 Вызывает UE_LOGFMT(LogMetaHumanTDSUtils, Display, "Calling {TDSMethod}", InMethodName)
54 Если (!InFuture.IsValid())
56   Вызывает UE_LOGFMT(LogMetaHumanTDSUtils, Error, "Unable to execute call {TDSMethod}, invalid arguments", InMethodName)
57   Завершает вызов без значения
60 Объявляет — bool bInFlight = true;
62 Вызывает InFuture.Next([&bInFlight, InCallback](const auto&... Args) mutable { bInFlight = false; InCallback(Forward<decltype(Args)>(Args)...); })
68 Цикл с условием — while (bInFlight)
70   Вызывает FHttpModule::Get().GetHttpManager().Tick(0.1f)
71   Вызывает FPlatformProcess::Sleep(0.05f)
```

<a id="sym-505900"></a>

## UE::MetaHuman::TDSUtils::Private::PutInFlight::__anonc007cc4b0102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 63 · function

```
UE::MetaHuman::TDSUtils::Private::PutInFlight::__anonc007cc4b0102(const auto&... Args)
```

Лямбда AST · строки 63–66

```
62 Захват лямбды — [&bInFlight, InCallback]
64 Записывает в bInFlight значение false
65 Вызывает InCallback(Forward<decltype(Args)>(Args)...)
```

<a id="sym-505901"></a>

## UE::MetaHuman::TDSUtils::Private::AcquireAccount_Sync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 75 · function

```
bool UE::MetaHuman::TDSUtils::Private::AcquireAccount_Sync(const FString & InTemplateHost,const FString & InTemplateName,const FString & InClientId,FString & OutAccountId)
```

AST · строки 75–92

```
77 Вызывает PutInFlight(TEXT("AcquireAccount"), AcquireAccount(InTemplateHost, InTemplateName), [&OutAccountId](const FTdsAcquireAccountResult& Result) { if (Result.HasError()) { UE_LOGFMT(LogMetaHumanTDSUtils, Error, "TDS acquire account error: {ErrorMessage}", Result.GetError()); return; } const FMetaHumanTDSAcquiredAccountInfo& AccountInfo = Result.GetValue(); UE_LOGFMT(LogMetaHumanTDSUtils, Display, "Using TDS account ID: {AccountId}, email: {Email}", AccountInfo.EpicAccountId, AccountInfo.Email); OutAccountId = AccountInfo.EpicAccountId; })
91 Возвращает !OutAccountId.IsEmpty()
```

<a id="sym-505902"></a>

## UE::MetaHuman::TDSUtils::Private::AcquireAccount_Sync::__anonc007cc4b0202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 78 · function

```
UE::MetaHuman::TDSUtils::Private::AcquireAccount_Sync::__anonc007cc4b0202(const FTdsAcquireAccountResult& Result)
```

Лямбда AST · строки 78–89

```
77 Захват лямбды — [&OutAccountId]
79 Если (Result.HasError())
81   Вызывает UE_LOGFMT(LogMetaHumanTDSUtils, Error, "TDS acquire account error: {ErrorMessage}", Result.GetError())
82   Завершает вызов без значения
85 Объявляет — const FMetaHumanTDSAcquiredAccountInfo& AccountInfo = Result.GetValue();
87 Вызывает UE_LOGFMT(LogMetaHumanTDSUtils, Display, "Using TDS account ID: {AccountId}, email: {Email}", AccountInfo.EpicAccountId, AccountInfo.Email)
88 Записывает в OutAccountId значение AccountInfo.EpicAccountId
```

<a id="sym-505903"></a>

## UE::MetaHuman::TDSUtils::Private::GetExchangeCode_Sync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 94 · function

```
bool UE::MetaHuman::TDSUtils::Private::GetExchangeCode_Sync(const FString & InTemplateHost,const FString & InAccoundId,const FString & InClientId,FString & OutExchangeCode)
```

AST · строки 94–109

```
96 Вызывает PutInFlight(TEXT("GetExchangeCode"), GetExchangeCode(InTemplateHost, InAccoundId, InClientId), [&OutExchangeCode](const FTdsGetExchangeCodeResult& Result) { if (Result.HasError()) { UE_LOGFMT(LogMetaHumanTDSUtils, Error, "TDS get exchange code error: {ErrorMessage}", Result.GetError()); return; } UE_LOGFMT(LogMetaHumanTDSUtils, Display, "Exchange code successfully obtained"); OutExchangeCode = Result.GetValue(); })
108 Возвращает !OutExchangeCode.IsEmpty()
```

<a id="sym-505904"></a>

## UE::MetaHuman::TDSUtils::Private::GetExchangeCode_Sync::__anonc007cc4b0302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 97 · function

```
UE::MetaHuman::TDSUtils::Private::GetExchangeCode_Sync::__anonc007cc4b0302(const FTdsGetExchangeCodeResult& Result)
```

Лямбда AST · строки 97–106

```
96 Захват лямбды — [&OutExchangeCode]
98 Если (Result.HasError())
100   Вызывает UE_LOGFMT(LogMetaHumanTDSUtils, Error, "TDS get exchange code error: {ErrorMessage}", Result.GetError())
101   Завершает вызов без значения
104 Вызывает UE_LOGFMT(LogMetaHumanTDSUtils, Display, "Exchange code successfully obtained")
105 Записывает в OutExchangeCode значение Result.GetValue()
```

<a id="sym-505905"></a>

## UE::MetaHuman::TDSUtils::Private::ReleaseAccount_Sync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 111 · function

```
bool UE::MetaHuman::TDSUtils::Private::ReleaseAccount_Sync(const FString & InTemplateHost,const FString & InAccountId)
```

AST · строки 111–129

```
113 Объявляет — bool bReleaseOk = false;
115 Вызывает PutInFlight(TEXT("ReleaseAccount"), ReleaseAccount(InTemplateHost, InAccountId), [&bReleaseOk](const FTdsReleaseAccountResult& Result) { if (Result.HasError()) { UE_LOGFMT(LogMetaHumanTDSUtils, Error, "TDS release account error: {ErrorMessage}", Result.GetError()); } else { UE_LOGFMT(LogMetaHumanTDSUtils, Display, "TDS account successfully released"); bReleaseOk = true; } })
128 Возвращает bReleaseOk
```

<a id="sym-505906"></a>

## UE::MetaHuman::TDSUtils::Private::ReleaseAccount_Sync::__anonc007cc4b0402

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 116 · function

```
UE::MetaHuman::TDSUtils::Private::ReleaseAccount_Sync::__anonc007cc4b0402(const FTdsReleaseAccountResult& Result)
```

Лямбда AST · строки 116–126

```
115 Захват лямбды — [&bReleaseOk]
117 Если (Result.HasError())
119   Вызывает UE_LOGFMT(LogMetaHumanTDSUtils, Error, "TDS release account error: {ErrorMessage}", Result.GetError())
121 Иначе
123   Вызывает UE_LOGFMT(LogMetaHumanTDSUtils, Display, "TDS account successfully released")
124   Записывает в bReleaseOk значение true
```

<a id="sym-505907"></a>

## UE::MetaHuman::TDSUtils::Private::UpdateExchangeCodeCvar

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 131 · function

```
void UE::MetaHuman::TDSUtils::Private::UpdateExchangeCodeCvar(const FString & InExchangeCode)
```

AST · строки 131–137

```
133 Если (IConsoleVariable* const ExchangeCodeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("MetaHuman.Cloud.Config.ExchangeCode")))
135   Вызывает ExchangeCodeCVar->Set(*InExchangeCode)
```

<a id="sym-505908"></a>

## UE::MetaHuman::TDSUtils::AcquireAccount

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 140 · function

```
TFuture<FTdsAcquireAccountResult> UE::MetaHuman::TDSUtils::AcquireAccount(const FString & InTemplateHost,const FString & InTemplateName)
```

AST с фрагментами · строки 140–239

```
142 Если (InTemplateHost.IsEmpty() || InTemplateName.IsEmpty())
144   Возвращает {}
147 Объявляет — TSharedPtr<TPromise<FTdsAcquireAccountResult>> Promise = MakeShared<TPromise<FTdsAcquireAccountResult>>();
149 Объявляет — const TSharedRef<IHttpRequest> HttpRequest = Private::CreateGetRequest ( InTemplateHost / FString::Format(TEXT("/v1/pool/setAccountInUse?templateName={0}"), { FPlatformHttp::UrlEncode(InTemplateName) }) );
157 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([Promise](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bSuccess) { if (!bSuccess || !Response.IsValid()) { Promise->SetValue(MakeError(TEXT("Invalid response"))); return; } if (!EHttpResponseCodes::IsOk(Response->GetResponseCode())) { Promise->SetValue(MakeError(FString::Format(TEXT("Invalid response code, got {0}"), { Response->GetResponseCode() }))); return; } TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(Response->GetContentAsString()); TSharedPtr<FJsonObject> ResponseJson; if (!FJsonSerializer::Deserialize(JsonReader, ResponseJson)) { Promise->SetValue(MakeError(TEXT("Unable to parse response"))); return; } FMetaHumanTDSAcquiredAccountInfo AccountInfo; // Retrieve Epic Account ID from the response const TArray<TSharedPtr<FJsonValue>>* ResultsJsonArray; if (!ResponseJson->TryGetArrayField(TEXT("results"), ResultsJsonArray)) { Promise->SetValue(MakeError(TEXT("Missing 'results'"))); return; } if (ResultsJsonArray->Num() != 1) { Promise->SetValue(MakeError(TEXT("Expected exactly one object in the 'results' response"))); return; } const TSharedPtr<FJsonObject>& ResultObject = ResultsJsonArray->operator[](0)->AsObject(); FString AccessToken; // Only verify that access token actually exists, no need to record it if (!ResultObject->TryGetStringField(TEXT("accessToken"), AccessToken)) { Promise->SetValue(MakeError(TEXT("Missing `accessToken`"))); return; } const TSharedPtr<FJsonObject>* EpicAccountInfoObject; if (!ResultObject->TryGetObjectField(TEXT("epicAccountInfo"), EpicAccountInfoObject)) { Promise->SetValue(MakeError(TEXT("Missing `epicAccountInfo`"))); return; } if (!(*EpicAccountInfoObject)->TryGetStringField(TEXT("epicAccountId"), AccountInfo.EpicAccountId)) { Promise->SetValue(MakeError(TEXT("Missing `epicAccountId`"))); return; } if (!(*EpicAccountInfoObject)->TryGetStringField(TEXT("email"), AccountInfo.Email)) { Promise->SetValue(MakeError(TEXT("Missing `email`"))); return; } if (!(*EpicAccountInfoObject)->TryGetStringField(TEXT("password"), AccountInfo.Password)) { Promise->SetValue(MakeError(TEXT("Missing `password`"))); return; } Promise->SetValue(MakeValue(AccountInfo)); })
236 Вызывает HttpRequest->ProcessRequest()
238 Возвращает Promise->GetFuture()
```

<a id="sym-505909"></a>

## UE::MetaHuman::TDSUtils::AcquireAccount::__anonc007cc4b0502

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 158 · function

```
UE::MetaHuman::TDSUtils::AcquireAccount::__anonc007cc4b0502(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bSuccess)
```

Лямбда AST с фрагментами · строки 158–235

```
157 Захват лямбды — [Promise]
159 Если (!bSuccess || !Response.IsValid())
161   Вызывает Promise->SetValue(MakeError(TEXT("Invalid response")))
162   Завершает вызов без значения
165 Если (!EHttpResponseCodes::IsOk(Response->GetResponseCode()))
167   Вызывает Promise->SetValue(MakeError(FString::Format(TEXT("Invalid response code, got {0}"), { Response->GetResponseCode() })))
168   Завершает вызов без значения
171 Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(Response->GetContentAsString());
172 Объявляет — TSharedPtr<FJsonObject> ResponseJson;
174 Если (!FJsonSerializer::Deserialize(JsonReader, ResponseJson))
176   Вызывает Promise->SetValue(MakeError(TEXT("Unable to parse response")))
177   Завершает вызов без значения
180 Объявляет — FMetaHumanTDSAcquiredAccountInfo AccountInfo;
183 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ResultsJsonArray;
185 Если (!ResponseJson->TryGetArrayField(TEXT("results"), ResultsJsonArray))
187   Вызывает Promise->SetValue(MakeError(TEXT("Missing 'results'")))
188   Завершает вызов без значения
191 Если (ResultsJsonArray->Num() != 1)
193   Вызывает Promise->SetValue(MakeError(TEXT("Expected exactly one object in the 'results' response")))
194   Завершает вызов без значения
197 Объявляет — const TSharedPtr<FJsonObject>& ResultObject = ResultsJsonArray->operator[](0)->AsObject();
199 Объявляет — FString AccessToken;
202 Если (!ResultObject->TryGetStringField(TEXT("accessToken"), AccessToken))
204   Вызывает Promise->SetValue(MakeError(TEXT("Missing `accessToken`")))
205   Завершает вызов без значения
208 Объявляет — const TSharedPtr<FJsonObject>* EpicAccountInfoObject;
210 Если (!ResultObject->TryGetObjectField(TEXT("epicAccountInfo"), EpicAccountInfoObject))
212   Вызывает Promise->SetValue(MakeError(TEXT("Missing `epicAccountInfo`")))
213   Завершает вызов без значения
216 Если (!(*EpicAccountInfoObject)->TryGetStringField(TEXT("epicAccountId"), AccountInfo.EpicAccountId))
218   Вызывает Promise->SetValue(MakeError(TEXT("Missing `epicAccountId`")))
219   Завершает вызов без значения
222 Если (!(*EpicAccountInfoObject)->TryGetStringField(TEXT("email"), AccountInfo.Email))
224   Вызывает Promise->SetValue(MakeError(TEXT("Missing `email`")))
225   Завершает вызов без значения
228 Если (!(*EpicAccountInfoObject)->TryGetStringField(TEXT("password"), AccountInfo.Password))
230   Вызывает Promise->SetValue(MakeError(TEXT("Missing `password`")))
231   Завершает вызов без значения
234 Вызывает Promise->SetValue(MakeValue(AccountInfo))
```

<a id="sym-505910"></a>

## UE::MetaHuman::TDSUtils::GetExchangeCode

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 241 · function

```
TFuture<FTdsGetExchangeCodeResult> UE::MetaHuman::TDSUtils::GetExchangeCode(const FString & InTemplateHost,const FString & InAccountId,const FString & InClientId)
```

AST · строки 241–295

```
243 Если (InTemplateHost.IsEmpty() || InAccountId.IsEmpty() || InClientId.IsEmpty())
245   Возвращает {}
248 Объявляет — TSharedPtr<TPromise<FTdsGetExchangeCodeResult>> Promise = MakeShared<TPromise<FTdsGetExchangeCodeResult>>();
250 Объявляет — const TSharedRef<IHttpRequest> HttpRequest = Private::CreateGetRequest ( InTemplateHost / FString::Format(TEXT("/v1/account/{0}/exchange_code?consumingClientId={1}"), { FPlatformHttp::UrlEncode(InAccountId), FPlatformHttp::UrlEncode(InClientId) }) );
259 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([Promise](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bSuccess) { if (!bSuccess || !Response.IsValid()) { Promise->SetValue(MakeError(TEXT("Invalid response"))); return; } if (!EHttpResponseCodes::IsOk(Response->GetResponseCode())) { Promise->SetValue(MakeError(FString::Format(TEXT("Invalid response code, got {0}"), { Response->GetResponseCode() }))); return; } TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(Response->GetContentAsString()); TSharedPtr<FJsonObject> ResponseJson; if (!FJsonSerializer::Deserialize(JsonReader, ResponseJson)) { Promise->SetValue(MakeError(TEXT("Unable to parse response"))); return; } FString ExchangeCode; if (!ResponseJson->TryGetStringField(TEXT("exchange_code"), ExchangeCode)) { Promise->SetValue(MakeError(TEXT("Missing `exchange_code`"))); return; } Promise->SetValue(MakeValue(ExchangeCode)); })
292 Вызывает HttpRequest->ProcessRequest()
294 Возвращает Promise->GetFuture()
```

<a id="sym-505911"></a>

## UE::MetaHuman::TDSUtils::GetExchangeCode::__anonc007cc4b0602

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 260 · function

```
UE::MetaHuman::TDSUtils::GetExchangeCode::__anonc007cc4b0602(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bSuccess)
```

Лямбда AST · строки 260–291

```
259 Захват лямбды — [Promise]
261 Если (!bSuccess || !Response.IsValid())
263   Вызывает Promise->SetValue(MakeError(TEXT("Invalid response")))
264   Завершает вызов без значения
267 Если (!EHttpResponseCodes::IsOk(Response->GetResponseCode()))
269   Вызывает Promise->SetValue(MakeError(FString::Format(TEXT("Invalid response code, got {0}"), { Response->GetResponseCode() })))
270   Завершает вызов без значения
273 Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(Response->GetContentAsString());
274 Объявляет — TSharedPtr<FJsonObject> ResponseJson;
276 Если (!FJsonSerializer::Deserialize(JsonReader, ResponseJson))
278   Вызывает Promise->SetValue(MakeError(TEXT("Unable to parse response")))
279   Завершает вызов без значения
282 Объявляет — FString ExchangeCode;
284 Если (!ResponseJson->TryGetStringField(TEXT("exchange_code"), ExchangeCode))
286   Вызывает Promise->SetValue(MakeError(TEXT("Missing `exchange_code`")))
287   Завершает вызов без значения
290 Вызывает Promise->SetValue(MakeValue(ExchangeCode))
```

<a id="sym-505912"></a>

## UE::MetaHuman::TDSUtils::ReleaseAccount

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 297 · function

```
TFuture<FTdsReleaseAccountResult> UE::MetaHuman::TDSUtils::ReleaseAccount(const FString & InTemplateHost,const FString & InAccountId)
```

AST · строки 297–333

```
299 Если (InTemplateHost.IsEmpty() || InAccountId.IsEmpty())
301   Возвращает {}
304 Объявляет — TSharedPtr<TPromise<FTdsReleaseAccountResult>> Promise = MakeShared<TPromise<FTdsReleaseAccountResult>>();
306 Объявляет — const TSharedRef<IHttpRequest> HttpRequest = Private::CreateGetRequest ( InTemplateHost / FString::Format(TEXT("/v1/pool/setPoolInformation?epicAccountId={0}"), { FPlatformHttp::UrlEncode(InAccountId) }) );
314 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([Promise](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bSuccess) { if (!bSuccess || !Response.IsValid()) { Promise->SetValue(MakeError(TEXT("Invalid response"))); return; } if (!EHttpResponseCodes::IsOk(Response->GetResponseCode())) { Promise->SetValue(MakeError(FString::Format(TEXT("Invalid response code, got {0}"), { Response->GetResponseCode() }))); return; } Promise->SetValue(MakeValue()); })
330 Вызывает HttpRequest->ProcessRequest()
332 Возвращает Promise->GetFuture()
```

<a id="sym-505913"></a>

## UE::MetaHuman::TDSUtils::ReleaseAccount::__anonc007cc4b0702

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 315 · function

```
UE::MetaHuman::TDSUtils::ReleaseAccount::__anonc007cc4b0702(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bSuccess)
```

Лямбда AST · строки 315–329

```
314 Захват лямбды — [Promise]
316 Если (!bSuccess || !Response.IsValid())
318   Вызывает Promise->SetValue(MakeError(TEXT("Invalid response")))
319   Завершает вызов без значения
322 Если (!EHttpResponseCodes::IsOk(Response->GetResponseCode()))
324   Вызывает Promise->SetValue(MakeError(FString::Format(TEXT("Invalid response code, got {0}"), { Response->GetResponseCode() })))
325   Завершает вызов без значения
328 Вызывает Promise->SetValue(MakeValue())
```

<a id="sym-505914"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FImpl::FImpl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 342 · function

```
UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FImpl::FImpl(const FString & InTemplateHost,const FString & InTemplateName,const FString & InClientId)
```

AST · строки 342–347

```
343 Инициализирует — : TemplateHost(InTemplateHost) , TemplateName(InTemplateName) , ClientId(InClientId)
346 Пустое тело функции.
```

<a id="sym-505915"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FImpl::Acquire

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 349 · function

```
void UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FImpl::Acquire()
```

AST · строки 349–361

```
351 Вызывает SetExchangeCode(TEXT(""))
352 Вызывает EpicAccountId.Empty()
354 Если (Private::AcquireAccount_Sync(TemplateHost, TemplateName, ClientId, EpicAccountId))
356   Если (Private::GetExchangeCode_Sync(TemplateHost, EpicAccountId, ClientId, ExchangeCode))
358     Вызывает SetExchangeCode(ExchangeCode)
```

<a id="sym-505916"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FImpl::HasExchangeCode

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 363 · function

```
bool UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FImpl::HasExchangeCode() const
```

AST · строки 363–366

```
365 Возвращает !ExchangeCode.IsEmpty()
```

<a id="sym-505917"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FImpl::Release

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 368 · function

```
void UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FImpl::Release()
```

AST · строки 368–380

```
371 Вызывает SetExchangeCode(TEXT(""))
374 Если (EpicAccountId.IsEmpty())
376   Завершает вызов без значения
379 Вызывает Private::ReleaseAccount_Sync(TemplateHost, EpicAccountId)
```

<a id="sym-505918"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FImpl::SetExchangeCode

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 396 · function

```
void UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FImpl::SetExchangeCode(const FString & InExchangeCode)
```

AST · строки 396–400

```
398 Записывает в ExchangeCode значение InExchangeCode
399 Вызывает Private::UpdateExchangeCodeCvar(ExchangeCode)
```

<a id="sym-505919"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FExchangeCodeHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 403 · function

```
UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FExchangeCodeHandler(const FString & InTemplateHost,const FString & InTemplateName,const FString & InClientId)
```

AST · строки 403–406

```
404 Инициализирует — : Impl(MakeUnique<FExchangeCodeHandler::FImpl>(InTemplateHost, InTemplateName, InClientId))
405 Пустое тело функции.
```

<a id="sym-505920"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::~FExchangeCodeHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 408 · prototype

```
UE::MetaHuman::TDSUtils::FExchangeCodeHandler::~FExchangeCodeHandler()
```

Явное объявление · строки 408–408

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-505921"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::Acquire

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 410 · function

```
void UE::MetaHuman::TDSUtils::FExchangeCodeHandler::Acquire()
```

Передаёт управление Impl->Acquire без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 410–413

```
412 Вызывает Impl->Acquire()
```

<a id="sym-505922"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::Release

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 415 · function

```
void UE::MetaHuman::TDSUtils::FExchangeCodeHandler::Release()
```

Передаёт управление Impl->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает Impl->Release()
```

<a id="sym-505923"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::HasExchangeCode

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 420 · function

```
bool UE::MetaHuman::TDSUtils::FExchangeCodeHandler::HasExchangeCode() const
```

Возвращает результат Impl->HasExchangeCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает Impl->HasExchangeCode()
```

<a id="sym-505924"></a>

## UMetaHumanTDSUtils::AcquireTdsAccount

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 427 · function

```
FString UMetaHumanTDSUtils::AcquireTdsAccount(const FString & InTemplateHost,const FString & InTemplateName,const FString & InClientId)
```

AST · строки 427–456

```
429 Объявляет — using namespace UE::MetaHuman::TDSUtils::Private;
431 Объявляет — FString ClientId = InClientId;
433 Если (ClientId.IsEmpty())
435   Объявляет — const UMetaHumanCloudServicesSettings* Settings = GetDefault<UMetaHumanCloudServicesSettings>();
437   Записывает в ClientId значение Settings->ProdEosConstants.ClientCredentialsId
440 Вызывает UpdateExchangeCodeCvar(TEXT(""))
441 Объявляет — FString AccountId;
443 Если (AcquireAccount_Sync(InTemplateHost, InTemplateName, ClientId, AccountId))
445   Объявляет — FString ExchangeCode;
447   Если (GetExchangeCode_Sync(InTemplateHost, AccountId, ClientId, ExchangeCode))
449     Вызывает UpdateExchangeCodeCvar(ExchangeCode)
451     Возвращает AccountId
455 Возвращает {}
```

<a id="sym-505925"></a>

## UMetaHumanTDSUtils::ReleaseTdsAccount

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTDSUtils.cpp, строка 458 · function

```
bool UMetaHumanTDSUtils::ReleaseTdsAccount(const FString & InTemplateHost,const FString & InAccountId)
```

AST · строки 458–465

```
460 Объявляет — using namespace UE::MetaHuman::TDSUtils::Private;
462 Вызывает UpdateExchangeCodeCvar(TEXT(""))
464 Возвращает ReleaseAccount_Sync(InTemplateHost, InAccountId)
```

<a id="sym-505926"></a>

## UE::MetaHuman::detail::FTextureRequestContextBase::FTextureRequestContextBase

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 39 · prototype

```
UE::MetaHuman::detail::FTextureRequestContextBase::FTextureRequestContextBase()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-505927"></a>

## UE::MetaHuman::detail::FTextureRequestContextBase::FTextureRequestContextBase

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 40 · function

```
UE::MetaHuman::detail::FTextureRequestContextBase::FTextureRequestContextBase(const FTextureRequestContextBase & Rhs)
```

AST · строки 40–45

```
41 Инициализирует — : Index(Rhs.Index), RequestedResolution(Rhs.RequestedResolution), TotalTextureCount(Rhs.TotalTextureCount)
44 Пустое тело функции.
```

<a id="sym-505928"></a>

## UE::MetaHuman::detail::TRequestContext::TRequestContext

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 55 · prototype

```
UE::MetaHuman::detail::TRequestContext::TRequestContext()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-505929"></a>

## UE::MetaHuman::detail::TRequestContext::TRequestContext

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 56 · function

```
UE::MetaHuman::detail::TRequestContext::TRequestContext(const TRequestContext & Rhs)
```

AST · строки 56–61

```
57 Инициализирует — : FTextureRequestContextBase(Rhs), HighFrequencyData(Rhs.HighFrequencyData), Type(Rhs.Type)
60 Пустое тело функции.
```

<a id="sym-505930"></a>

## UE::MetaHuman::detail::GetCacheKey

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 75 · function

```
FString UE::MetaHuman::detail::GetCacheKey(ERequestCategory RequestCategory,int32 HighFrequency,int32 TypeIndex,int32 Resolution)
```

AST · строки 75–84

```
79 Возвращает FString::Format(TEXT("UEMHCTS_{0}_{1}{2}{3}{4}"), { TEXTURE_SYNTHESIS_DERIVEDDATA_VER, static_cast<int32>(RequestCategory), HighFrequency, TypeIndex, Resolution >> 10u })
```

<a id="sym-505931"></a>

## UE::MetaHuman::detail::TryGetCachedData

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 86 · function

```
bool UE::MetaHuman::detail::TryGetCachedData(TArray<uint8> & OutData,ERequestCategory RequestCategory,int32 Index,int32 TypeIndex,int32 Resolution)
```

AST · строки 86–97

```
88 Объявляет — const FString CacheKeyString = GetCacheKey(RequestCategory, Index, TypeIndex, Resolution);
89 Объявляет — FSharedBuffer HighFrequencyDataBuffer = TryCacheFetch(CacheKeyString);
90 Если (!HighFrequencyDataBuffer.IsNull())
93   Вызывает OutData.SetNumUninitialized(HighFrequencyDataBuffer.GetSize())
94   Вызывает FMemory::Memcpy(OutData.GetData(), HighFrequencyDataBuffer.GetData(), HighFrequencyDataBuffer.GetSize())
96 Возвращает !HighFrequencyDataBuffer.IsNull()
```

<a id="sym-505932"></a>

## UE::MetaHuman::detail::FAsyncTextureRequestorBase::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 101 · prototype

```
UE::MetaHuman::detail::FAsyncTextureRequestorBase::DECLARE_DELEGATE_OneParam(FExecuteRequestDelegate,FRequestContextBasePtr)
```

Явное объявление · строки 101–101

```
Объявляет одноадресный делегат. Аргументы объявления — (FExecuteRequestDelegate,FRequestContextBasePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-505933"></a>

## UE::MetaHuman::detail::FAsyncTextureRequestorBase::DECLARE_DELEGATE

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 102 · prototype

```
UE::MetaHuman::detail::FAsyncTextureRequestorBase::DECLARE_DELEGATE(FOnUnauthorizedDelegate)
```

Явное объявление · строки 102–102

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUnauthorizedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-505934"></a>

## UE::MetaHuman::detail::TAsyncTextureRequestor::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 119 · prototype

```
UE::MetaHuman::detail::TAsyncTextureRequestor::DECLARE_DELEGATE_OneParam(FCachedRequestCompleteDelegate,TSharedRef<THighFrequencyData>)
```

Явное объявление · строки 119–119

```
Объявляет одноадресный делегат. Аргументы объявления — (FCachedRequestCompleteDelegate,TSharedRef<THighFrequencyData>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-505935"></a>

## UE::MetaHuman::detail::TAsyncTextureRequestor::TAsyncTextureRequestor

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 122 · prototype

```
UE::MetaHuman::detail::TAsyncTextureRequestor::TAsyncTextureRequestor()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-505936"></a>

## UE::MetaHuman::detail::TAsyncTextureRequestor::RequestAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 124 · function

```
void UE::MetaHuman::detail::TAsyncTextureRequestor::RequestAsync(TSharedPtr<int32> RequestCounter,TConstArrayView<int> TextureRequestIndices,TConstArrayView<TRequestParams> TextureTypesToRequest) const
```

AST · строки 124–226

```
128 Вызывает check(TextureTypesToRequest.Num())
129 Вызывает check(TextureTypesToRequest.Num() == TextureRequestIndices.Num())
131 Объявляет — TSharedPtr<THighFrequencyData> HighFrequencyData = MakeShared<THighFrequencyData>();
133 Объявляет — int32 RequestIndex = 0;
134 Перебор — for (const TRequestParams& RequestParams : TextureTypesToRequest)
139   Объявляет — const FString CacheKey = GetCacheKey(static_cast<ERequestCategory>(CategoryId), TextureRequestIndices[RequestIndex], static_cast<int32>(RequestParams.Type), RequestParams.Resolution);
140   Вызывает TryCacheFetchAsync(CacheKey, FOnFetchedCacheDataDelegate::CreateLambda( [ HighFrequencyData, RequestParams, RequestCounter, TextureRequestIndex = TextureRequestIndices[RequestIndex], TextureCount = TextureTypesToRequest.Num(), SharedFromThis = this->AsShared() ] (FSharedBuffer Data) { if (Data) { // in cache, use data directly HighFrequencyData->GetMutable(RequestParams.Type).SetNumUninitialized(Data.GetSize()); FMemory::Memcpy(HighFrequencyData->GetMutable(RequestParams.Type).GetData(), Data.GetData(), Data.GetSize()); // Callback to be executed on the game thread. Registered on the backgroundable ticker // (a separate FTSTicker from the core ticker) so the synchronous WaitForCloudRequests // loop can pump it without re-entering the core ticker. // TODO: Ideally, this should be on a custom MetaHuman Service Ticker, but this ticker // should be good enough. FTSBackgroundableTicker::GetCoreTicker().AddTicker(TEXT("MHTextureCompletion"), 0.0f, [ SharedFromThis, RequestCounter, TextureCount, HighFrequencyDataSharedRef = HighFrequencyData.ToSharedRef() ] (float) -> bool { const bool bInvokeDelegate = ++(*RequestCounter) == TextureCount; SharedFromThis->MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(*RequestCounter / static_cast<float>(TextureCount)); if (bInvokeDelegate) { TSharedRef<THighFrequencyData> Response(HighFrequencyDataSharedRef); SharedFromThis->CachedRequestCompleteDelegate.Execute(Response); } return false; // one-shot }); } else { // not in cache, trigger a request to the service using TRequestContext = TRequestContext<TTextureType>; TSharedPtr<TRequestContext> Request = MakeShared<TRequestContext>(); Request->HighFrequencyData = HighFrequencyData; Request->Type = RequestParams.Type; Request->Index = TextureRequestIndex; Request->RequestedResolution = RequestParams.Resolution; Request->TotalTextureCount = TextureCount; AsyncTask(ENamedThreads::Type::GameThread, [ SharedFromThis, Request = MoveTemp(Request) ] () mutable { ServiceAuthentication::CheckHasLoggedInUserAsync(ServiceAuthentication::FOnCheckHasLoggedInUserCompleteDelegate::CreateLambda( [ SharedFromThis, Request = MoveTemp(Request) ] (bool bIsLoggedIn, FString, FString) { if (bIsLoggedIn) { SharedFromThis->ExecuteRequestDelegate.Execute(Request); } else { AsyncTask(ENamedThreads::Type::GameThread, [SharedFromThis]() { SharedFromThis->OnUnauthorizedDelegate.ExecuteIfBound(); }); } })); }); } }))
224   Операция — RequestIndex++
```

<a id="sym-505937"></a>

## UE::MetaHuman::detail::TAsyncTextureRequestor::RequestAsync::__anone4510fba0102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 150 · function

```
UE::MetaHuman::detail::TAsyncTextureRequestor::RequestAsync::__anone4510fba0102(FSharedBuffer Data)
```

Лямбда AST · строки 150–222

```
141 Захват лямбды — [ HighFrequencyData, RequestParams, RequestCounter, TextureRequestIndex = TextureRequestIndices[RequestIndex], TextureCount = TextureTypesToRequest.Num(), SharedFromThis = this->AsShared() ]
151 Если (Data)
154   Вызывает HighFrequencyData->GetMutable(RequestParams.Type).SetNumUninitialized(Data.GetSize())
155   Вызывает FMemory::Memcpy(HighFrequencyData->GetMutable(RequestParams.Type).GetData(), Data.GetData(), Data.GetSize())
162   Вызывает FTSBackgroundableTicker::GetCoreTicker().AddTicker(TEXT("MHTextureCompletion"), 0.0f, [ SharedFromThis, RequestCounter, TextureCount, HighFrequencyDataSharedRef = HighFrequencyData.ToSharedRef() ] (float) -> bool { const bool bInvokeDelegate = ++(*RequestCounter) == TextureCount; SharedFromThis->MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(*RequestCounter / static_cast<float>(TextureCount)); if (bInvokeDelegate) { TSharedRef<THighFrequencyData> Response(HighFrequencyDataSharedRef); SharedFromThis->CachedRequestCompleteDelegate.Execute(Response); } return false; // one-shot })
181 Иначе
185   Операция — using TRequestContext = TRequestContext<TTextureType>;
186   Объявляет — TSharedPtr<TRequestContext> Request = MakeShared<TRequestContext>();
188   Записывает в Request->HighFrequencyData значение HighFrequencyData
189   Записывает в Request->Type значение RequestParams.Type
190   Записывает в Request->Index значение TextureRequestIndex
191   Записывает в Request->RequestedResolution значение RequestParams.Resolution
192   Записывает в Request->TotalTextureCount значение TextureCount
194   Вызывает AsyncTask(ENamedThreads::Type::GameThread, [ SharedFromThis, Request = MoveTemp(Request) ] () mutable { ServiceAuthentication::CheckHasLoggedInUserAsync(ServiceAuthentication::FOnCheckHasLoggedInUserCompleteDelegate::CreateLambda( [ SharedFromThis, Request = MoveTemp(Request) ] (bool bIsLoggedIn, FString, FString) { if (bIsLoggedIn) { SharedFromThis->ExecuteRequestDelegate.Execute(Request); } else { AsyncTask(ENamedThreads::Type::GameThread, [SharedFromThis]() { SharedFromThis->OnUnauthorizedDelegate.ExecuteIfBound(); }); } })); })
```

<a id="sym-505938"></a>

## UE::MetaHuman::detail::TAsyncTextureRequestor::RequestAsync::__anone4510fba0102::__anone4510fba0202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 170 · function

```
bool UE::MetaHuman::detail::TAsyncTextureRequestor::RequestAsync::__anone4510fba0102::__anone4510fba0202(float)
```

Лямбда AST · строки 170–179

```
163 Захват лямбды — [ SharedFromThis, RequestCounter, TextureCount, HighFrequencyDataSharedRef = HighFrequencyData.ToSharedRef() ]
171 Объявляет — const bool bInvokeDelegate = ++(*RequestCounter) == TextureCount;
172 Вызывает SharedFromThis->MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(*RequestCounter / static_cast<float>(TextureCount))
173 Если (bInvokeDelegate)
175   Объявляет — TSharedRef<THighFrequencyData> Response(HighFrequencyDataSharedRef);
176   Вызывает SharedFromThis->CachedRequestCompleteDelegate.Execute(Response)
178 Возвращает false
```

<a id="sym-505939"></a>

## UE::MetaHuman::detail::TAsyncTextureRequestor::RequestAsync::__anone4510fba0102::__anone4510fba0302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 200 · function

```
UE::MetaHuman::detail::TAsyncTextureRequestor::RequestAsync::__anone4510fba0102::__anone4510fba0302()
```

Лямбда AST · строки 200–220

```
195 Захват лямбды — [ SharedFromThis, Request = MoveTemp(Request) ]
201 Вызывает ServiceAuthentication::CheckHasLoggedInUserAsync(ServiceAuthentication::FOnCheckHasLoggedInUserCompleteDelegate::CreateLambda( [ SharedFromThis, Request = MoveTemp(Request) ] (bool bIsLoggedIn, FString, FString) { if (bIsLoggedIn) { SharedFromThis->ExecuteRequestDelegate.Execute(Request); } else { AsyncTask(ENamedThreads::Type::GameThread, [SharedFromThis]() { SharedFromThis->OnUnauthorizedDelegate.ExecuteIfBound(); }); } }))
```

<a id="sym-505940"></a>

## UE::MetaHuman::detail::TAsyncTextureRequestor::RequestAsync::__anone4510fba0102::__anone4510fba0302::__anone4510fba0402

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 207 · function

```
UE::MetaHuman::detail::TAsyncTextureRequestor::RequestAsync::__anone4510fba0102::__anone4510fba0302::__anone4510fba0402(bool bIsLoggedIn, FString, FString)
```

Лямбда AST · строки 207–219

```
202 Захват лямбды — [ SharedFromThis, Request = MoveTemp(Request) ]
208 Если (bIsLoggedIn)
210   Вызывает SharedFromThis->ExecuteRequestDelegate.Execute(Request)
212 Иначе
214   Вызывает AsyncTask(ENamedThreads::Type::GameThread, [SharedFromThis]() { SharedFromThis->OnUnauthorizedDelegate.ExecuteIfBound(); })
```

<a id="sym-505941"></a>

## UE::MetaHuman::detail::TAsyncTextureRequestor::RequestAsync::__anone4510fba0102::__anone4510fba0302::__anone4510fba0402::__anone4510fba0502

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 215 · function

```
UE::MetaHuman::detail::TAsyncTextureRequestor::RequestAsync::__anone4510fba0102::__anone4510fba0302::__anone4510fba0402::__anone4510fba0502()
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [SharedFromThis]
216 Вызывает SharedFromThis->OnUnauthorizedDelegate.ExecuteIfBound()
```

<a id="sym-505942"></a>

## UE::MetaHuman::FTextureSynthesisServiceRequestBase::FImpl::FImpl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 242 · function

```
UE::MetaHuman::FTextureSynthesisServiceRequestBase::FImpl::FImpl()
```

AST · строки 242–245

```
244 Записывает в CompletedRequestCount значение MakeShared<int32>(0)
```

<a id="sym-505943"></a>

## UE::MetaHuman::FTextureSynthesisServiceRequestBase::CreateRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 252 · function

```
TSharedRef<FFaceTextureSynthesisServiceRequest> UE::MetaHuman::FTextureSynthesisServiceRequestBase::CreateRequest(const FFaceTextureRequestCreateParams & Params)
```

AST · строки 252–259

```
254 Объявляет — TSharedRef<FFaceTextureSynthesisServiceRequest> Client = MakeShared<FFaceTextureSynthesisServiceRequest>();
255 Записывает в Client->Impl значение MakePimpl<FImpl>()
256 Записывает в Client->Impl->RequestCategory значение ERequestCategory::Face
257 Записывает в Client->Impl->CreateParams.Face значение Params
258 Возвращает Client
```

<a id="sym-505944"></a>

## UE::MetaHuman::FTextureSynthesisServiceRequestBase::CreateRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 261 · function

```
TSharedRef<FBodyTextureSynthesisServiceRequest> UE::MetaHuman::FTextureSynthesisServiceRequestBase::CreateRequest(const FBodyTextureRequestCreateParams & Params)
```

AST · строки 261–268

```
263 Объявляет — TSharedRef<FBodyTextureSynthesisServiceRequest> Client = MakeShared<FBodyTextureSynthesisServiceRequest>();
264 Записывает в Client->Impl значение MakePimpl<FImpl>()
265 Записывает в Client->Impl->RequestCategory значение ERequestCategory::Body
266 Записывает в Client->Impl->CreateParams.Body значение Params
267 Возвращает Client
```

<a id="sym-505945"></a>

## UE::MetaHuman::FTextureSynthesisServiceRequestBase::DoBuildRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 270 · function

```
bool UE::MetaHuman::FTextureSynthesisServiceRequestBase::DoBuildRequest(TSharedRef<IHttpRequest> HttpRequest,FRequestContextBasePtr Context)
```

AST · строки 270–286

```
272 Вызывает check(Context.IsValid())
273 Объявляет — const UMetaHumanCloudServicesSettings* Settings = GetDefault<UMetaHumanCloudServicesSettings>();
274 Объявляет — FString RequestUrl = Settings->TextureSynthesisServiceUrl + "/" + MH_CLOUD_TEXTURE_SERVICE_API_VERSION + "/versions/" + FString::FromInt(FEngineVersion::Current().GetMajor()) + "." + FString::FromInt(FEngineVersion::Current().GetMinor()) + "/areas";
275 Если (!DoBuildRequestImpl(RequestUrl, HttpRequest, Context))
277   Возвращает false
280 Вызывает HttpRequest->SetURL(RequestUrl)
281 Вызывает HttpRequest->SetVerb("GET")
282 Вызывает HttpRequest->SetHeader("Content-Type", TEXT("application/json"))
283 Вызывает HttpRequest->SetHeader("Accept-Encoding", TEXT("gzip"))
285 Возвращает true
```

<a id="sym-505946"></a>

## UE::MetaHuman::FTextureSynthesisServiceRequestBase::OnRequestFailed

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 288 · function

```
void UE::MetaHuman::FTextureSynthesisServiceRequestBase::OnRequestFailed(EMetaHumanServiceRequestResult Result,FRequestContextBasePtr Context)
```

AST · строки 288–298

```
290 Объявляет — FTextureRequestContextBase* RequestDetails = reinterpret_cast<FTextureRequestContextBase*>(Context.Get());
291 Операция — ++(*Impl->CompletedRequestCount)
292 Объявляет — bool bHasFailure = false;
293 Если (Impl->bHasFailure.compare_exchange_weak(bHasFailure, true))
296   Вызывает FMetaHumanServiceRequestBase::OnRequestFailed(Result, Context)
```

<a id="sym-505947"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::UpdateHighFrequencyFaceTextureCacheAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 302 · function

```
void UE::MetaHuman::FFaceTextureSynthesisServiceRequest::UpdateHighFrequencyFaceTextureCacheAsync(FRequestContextBasePtr Context)
```

AST · строки 302–310

```
304 Объявляет — FFaceRequestContext* RequestDetails = reinterpret_cast<FFaceRequestContext*>(Context.Get());
305 Объявляет — const FString CacheKeyString = GetCacheKey(ERequestCategory::Face, Impl->CreateParams.Face.HighFrequency, static_cast<int32>(RequestDetails->Type), RequestDetails->RequestedResolution);
306 Объявляет — TConstArrayView<uint8> Data = (*RequestDetails->HighFrequencyData)[RequestDetails->Type];
307 Вызывает check(Data.Num())
308 Объявляет — const FSharedBuffer SharedBuffer = FSharedBuffer::Clone(Data.GetData(), Data.Num());
309 Вызывает UpdateCacheAsync(CacheKeyString, FSharedString(TEXT("MetaHumanTextureSynthesis")), SharedBuffer)
```

<a id="sym-505948"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::RequestTexturesAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 312 · function

```
void UE::MetaHuman::FFaceTextureSynthesisServiceRequest::RequestTexturesAsync(TConstArrayView<FFaceTextureRequestParams> TexturesToRequestParams)
```

AST · строки 312–334

```
314 Вызывает check(IsInGameThread())
315 Объявляет — TArray<int32> HighFrequencyIndices;
316 Вызывает HighFrequencyIndices.Init(Impl->CreateParams.Face.HighFrequency, TexturesToRequestParams.Num())
318 Объявляет — TSharedPtr<FFaceAsyncTextureRequestor> FaceAsyncTextureRequestor = MakeShared<FFaceAsyncTextureRequestor>();
319 Записывает в FaceAsyncTextureRequestor->MetaHumanServiceRequestProgressDelegate значение MetaHumanServiceRequestProgressDelegate
320 Записывает в FaceAsyncTextureRequestor->OnUnauthorizedDelegate значение FFaceAsyncTextureRequestor::FOnUnauthorizedDelegate::CreateSPLambda(this, [this]() { FTextureSynthesisServiceRequestBase::OnRequestFailed(EMetaHumanServiceRequestResult::Unauthorized, nullptr); })
324 Записывает в FaceAsyncTextureRequestor->CachedRequestCompleteDelegate значение FFaceAsyncTextureRequestor::FCachedRequestCompleteDelegate::CreateSPLambda(this, [this](TSharedRef<FFaceHighFrequencyData> HighFrequencyData) { FaceTextureSynthesisRequestCompleteDelegate.ExecuteIfBound(HighFrequencyData); })
328 Записывает в FaceAsyncTextureRequestor->ExecuteRequestDelegate значение FFaceAsyncTextureRequestor::FExecuteRequestDelegate::CreateSPLambda(this, [this](FRequestContextBasePtr Context) { FFaceTextureSynthesisServiceRequest::ExecuteRequestAsync(Context); })
333 Вызывает FaceAsyncTextureRequestor->RequestAsync(Impl->CompletedRequestCount, HighFrequencyIndices, TexturesToRequestParams)
```

<a id="sym-505949"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::RequestTexturesAsync::__anone4510fba0702

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 321 · function

```
UE::MetaHuman::FFaceTextureSynthesisServiceRequest::RequestTexturesAsync::__anone4510fba0702()
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — [this]
322 Вызывает FTextureSynthesisServiceRequestBase::OnRequestFailed(EMetaHumanServiceRequestResult::Unauthorized, nullptr)
```

<a id="sym-505950"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::RequestTexturesAsync::__anone4510fba0802

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 325 · function

```
UE::MetaHuman::FFaceTextureSynthesisServiceRequest::RequestTexturesAsync::__anone4510fba0802(TSharedRef<FFaceHighFrequencyData> HighFrequencyData)
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — [this]
326 Вызывает FaceTextureSynthesisRequestCompleteDelegate.ExecuteIfBound(HighFrequencyData)
```

<a id="sym-505951"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::RequestTexturesAsync::__anone4510fba0902

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 329 · function

```
UE::MetaHuman::FFaceTextureSynthesisServiceRequest::RequestTexturesAsync::__anone4510fba0902(FRequestContextBasePtr Context)
```

Лямбда AST · строки 329–331

```
328 Захват лямбды — [this]
330 Вызывает FFaceTextureSynthesisServiceRequest::ExecuteRequestAsync(Context)
```

<a id="sym-505952"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::DoBuildRequestImpl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 336 · function

```
bool UE::MetaHuman::FFaceTextureSynthesisServiceRequest::DoBuildRequestImpl(FString & InOutRequestUrl,TSharedRef<IHttpRequest> HttpRequest,FRequestContextBasePtr Context)
```

AST · строки 336–375

```
338 Вызывает check(Context.IsValid())
339 Объявляет — FFaceRequestContext* RequestDetails = reinterpret_cast<FFaceRequestContext*>(Context.Get());
341 Обновляет InOutRequestUrl операцией += с "/face/textureTypes"
342 Объявляет — int32 AnimatedMapIndex = 0;
343 Объявляет — bool bSupportedTextureType = true;
344 Выбор ветви — switch (RequestDetails->Type)
346   Ветка EFaceTextureType::Cavity
347     Обновляет InOutRequestUrl операцией += с "/cavity"
348     Выходит из ближайшего цикла или switch — break;
349   Ветка EFaceTextureType::Normal
350   Ветка EFaceTextureType::Normal_Animated_WM1
351   Ветка EFaceTextureType::Normal_Animated_WM2
352   Ветка EFaceTextureType::Normal_Animated_WM3
353     Обновляет InOutRequestUrl операцией += с "/normal"
354     Записывает в AnimatedMapIndex значение static_cast<int32>(RequestDetails->Type) - static_cast<int32>(EFaceTextureType::Normal)
355     Выходит из ближайшего цикла или switch — break;
356   Ветка EFaceTextureType::Basecolor
357   Ветка EFaceTextureType::Basecolor_Animated_CM1
358   Ветка EFaceTextureType::Basecolor_Animated_CM2
359   Ветка EFaceTextureType::Basecolor_Animated_CM3
360     Обновляет InOutRequestUrl операцией += с "/albedo"
361     Записывает в AnimatedMapIndex значение static_cast<int32>(RequestDetails->Type) - static_cast<int32>(EFaceTextureType::Basecolor)
362     Выходит из ближайшего цикла или switch — break;
363   Ветка default
364     Записывает в bSupportedTextureType значение false
365     Выходит из ближайшего цикла или switch — break;
367 Вызывает check(bSupportedTextureType)
369 Объявляет — int32 HighFrequencyIndex = RequestDetails->Index;
370 Обновляет InOutRequestUrl операцией += с "/highFrequencyIds/" + FString::FromInt(HighFrequencyIndex)
371 Обновляет InOutRequestUrl операцией += с "/animatedMaps/" + FString::FromInt(AnimatedMapIndex)
372 Обновляет InOutRequestUrl операцией += с "/resolutions/" + FString::FromInt(RequestDetails->RequestedResolution >> 10u) + "k"
374 Возвращает true
```

<a id="sym-505953"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::OnRequestCompleted

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 377 · function

```
void UE::MetaHuman::FFaceTextureSynthesisServiceRequest::OnRequestCompleted(const TArray<uint8> & Content,FRequestContextBasePtr Context)
```

AST · строки 377–404

```
379 Объявляет — FFaceRequestContext* RequestDetails = reinterpret_cast<FFaceRequestContext*>(Context.Get());
381 Объявляет — TArray<uint8>& Data = RequestDetails->HighFrequencyData->GetMutable(RequestDetails->Type);
382 Записывает в Data значение Content
383 Если ( Data.Num() )
385   Если (!Impl->bHasFailure)
387     Объявляет — const bool bInvokeDelegate = ++(*Impl->CompletedRequestCount) == RequestDetails->TotalTextureCount;
388     Вызывает MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(*Impl->CompletedRequestCount / static_cast<float>(RequestDetails->TotalTextureCount))
389     Если (bInvokeDelegate)
391       Объявляет — TSharedRef<FFaceHighFrequencyData> Response(RequestDetails->HighFrequencyData.ToSharedRef());
392       Вызывает FaceTextureSynthesisRequestCompleteDelegate.ExecuteIfBound(Response)
396   Вызывает UpdateHighFrequencyFaceTextureCacheAsync(Context)
398 Иначе
401   Вызывает OnRequestFailed(EMetaHumanServiceRequestResult::ServerError, Context)
```

<a id="sym-505954"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::RequestTexturesAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 408 · function

```
void UE::MetaHuman::FBodyTextureSynthesisServiceRequest::RequestTexturesAsync(TConstArrayView<FBodyTextureRequestParams> TexturesToRequestParams)
```

AST · строки 408–449

```
410 Вызывает check(IsInGameThread())
412 Объявляет — TArray<int> TextureRequestIndices;
413 Перебор — for (const FBodyTextureRequestParams& RequestParams : TexturesToRequestParams)
415   Выбор ветви — switch (RequestParams.Type)
417     Ветка EBodyTextureType::Body_Basecolor
418     Ветка EBodyTextureType::Chest_Basecolor
419       Вызывает TextureRequestIndices.Add(Impl->CreateParams.Body.Tone)
420       Выходит из ближайшего цикла или switch — break;
421     Ветка EBodyTextureType::Body_Normal
422     Ветка EBodyTextureType::Body_Cavity
423     Ветка EBodyTextureType::Chest_Normal
424     Ветка EBodyTextureType::Chest_Cavity
425       Вызывает TextureRequestIndices.Add(Impl->CreateParams.Body.SurfaceMap)
426       Выходит из ближайшего цикла или switch — break;
427     Ветка default
428       Вызывает TextureRequestIndices.Add(0)
429       Выходит из ближайшего цикла или switch — break;
433 Объявляет — TSharedPtr<FBodyAsyncTextureRequestor> BodyAsyncTextureRequestor = MakeShared<FBodyAsyncTextureRequestor>();
434 Записывает в BodyAsyncTextureRequestor->MetaHumanServiceRequestProgressDelegate значение MetaHumanServiceRequestProgressDelegate
435 Записывает в BodyAsyncTextureRequestor->OnUnauthorizedDelegate значение FBodyAsyncTextureRequestor::FOnUnauthorizedDelegate::CreateSPLambda(this, [this]() { FTextureSynthesisServiceRequestBase::OnRequestFailed(EMetaHumanServiceRequestResult::Unauthorized, nullptr); })
439 Записывает в BodyAsyncTextureRequestor->CachedRequestCompleteDelegate значение FBodyAsyncTextureRequestor::FCachedRequestCompleteDelegate::CreateSPLambda(this, [this](TSharedRef<FBodyHighFrequencyData> HighFrequencyData) { BodyTextureSynthesisRequestCompleteDelegate.ExecuteIfBound(HighFrequencyData); })
443 Записывает в BodyAsyncTextureRequestor->ExecuteRequestDelegate значение FBodyAsyncTextureRequestor::FExecuteRequestDelegate::CreateSPLambda(this, [this](FRequestContextBasePtr Context) { FBodyTextureSynthesisServiceRequest::ExecuteRequestAsync(Context); })
448 Вызывает BodyAsyncTextureRequestor->RequestAsync(Impl->CompletedRequestCount, TextureRequestIndices, TexturesToRequestParams)
```

<a id="sym-505955"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::RequestTexturesAsync::__anone4510fba0a02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 436 · function

```
UE::MetaHuman::FBodyTextureSynthesisServiceRequest::RequestTexturesAsync::__anone4510fba0a02()
```

Лямбда AST · строки 436–438

```
435 Захват лямбды — [this]
437 Вызывает FTextureSynthesisServiceRequestBase::OnRequestFailed(EMetaHumanServiceRequestResult::Unauthorized, nullptr)
```

<a id="sym-505956"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::RequestTexturesAsync::__anone4510fba0b02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 440 · function

```
UE::MetaHuman::FBodyTextureSynthesisServiceRequest::RequestTexturesAsync::__anone4510fba0b02(TSharedRef<FBodyHighFrequencyData> HighFrequencyData)
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — [this]
441 Вызывает BodyTextureSynthesisRequestCompleteDelegate.ExecuteIfBound(HighFrequencyData)
```

<a id="sym-505957"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::RequestTexturesAsync::__anone4510fba0c02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 444 · function

```
UE::MetaHuman::FBodyTextureSynthesisServiceRequest::RequestTexturesAsync::__anone4510fba0c02(FRequestContextBasePtr Context)
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — [this]
445 Вызывает FBodyTextureSynthesisServiceRequest::ExecuteRequestAsync(Context)
```

<a id="sym-505958"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::DoBuildRequestImpl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 451 · function

```
bool UE::MetaHuman::FBodyTextureSynthesisServiceRequest::DoBuildRequestImpl(FString & InOutRequestUrl,TSharedRef<IHttpRequest> HttpRequest,FRequestContextBasePtr Context)
```

AST · строки 451–541

```
453 Вызывает check(Context.IsValid())
454 Объявляет — FBodyRequestContext* RequestDetails = reinterpret_cast<FBodyRequestContext*>(Context.Get());
456 Объявляет — bool bSupportedTextureType = true;
457 Выбор ветви — switch (RequestDetails->Type)
459   Ветка EBodyTextureType::Body_Basecolor
460   Ветка EBodyTextureType::Body_Normal
461   Ветка EBodyTextureType::Body_Cavity
462   Ветка EBodyTextureType::Body_Underwear_Basecolor
463   Ветка EBodyTextureType::Body_Underwear_Normal
464   Ветка EBodyTextureType::Body_Underwear_Mask
465     Обновляет InOutRequestUrl операцией += с "/body/textureTypes"
466     Выходит из ближайшего цикла или switch — break;
467   Ветка EBodyTextureType::Chest_Basecolor
468   Ветка EBodyTextureType::Chest_Normal
469   Ветка EBodyTextureType::Chest_Cavity
470   Ветка EBodyTextureType::Chest_Underwear_Basecolor
471   Ветка EBodyTextureType::Chest_Underwear_Normal
472     Обновляет InOutRequestUrl операцией += с "/chest/textureTypes"
473     Выходит из ближайшего цикла или switch — break;
474   Ветка default
475     Записывает в bSupportedTextureType значение false
476     Выходит из ближайшего цикла или switch — break;
479 Выбор ветви — switch (RequestDetails->Type)
481   Ветка EBodyTextureType::Body_Basecolor
482   Ветка EBodyTextureType::Chest_Basecolor
483     Обновляет InOutRequestUrl операцией += с "/albedo/tones"
484     Выходит из ближайшего цикла или switch — break;
485   Ветка EBodyTextureType::Body_Normal
486   Ветка EBodyTextureType::Chest_Normal
487     Обновляет InOutRequestUrl операцией += с "/normal/surfaceMaps"
488     Выходит из ближайшего цикла или switch — break;
489   Ветка EBodyTextureType::Body_Cavity
490   Ветка EBodyTextureType::Chest_Cavity
491     Обновляет InOutRequestUrl операцией += с "/cavity/surfaceMaps"
492     Выходит из ближайшего цикла или switch — break;
493   Ветка EBodyTextureType::Body_Underwear_Basecolor
494   Ветка EBodyTextureType::Body_Underwear_Normal
495   Ветка EBodyTextureType::Body_Underwear_Mask
496   Ветка EBodyTextureType::Chest_Underwear_Basecolor
497   Ветка EBodyTextureType::Chest_Underwear_Normal
498     Обновляет InOutRequestUrl операцией += с "/underwear/subTypes"
499     Выходит из ближайшего цикла или switch — break;
500   Ветка default
501     Записывает в bSupportedTextureType значение false
502     Выходит из ближайшего цикла или switch — break;
505 Вызывает check(bSupportedTextureType)
507 Выбор ветви — switch (RequestDetails->Type)
509   Ветка EBodyTextureType::Body_Underwear_Basecolor
510   Ветка EBodyTextureType::Chest_Underwear_Basecolor
511     Обновляет InOutRequestUrl операцией += с "/albedo"
512     Выходит из ближайшего цикла или switch — break;
513   Ветка EBodyTextureType::Body_Underwear_Normal
514   Ветка EBodyTextureType::Chest_Underwear_Normal
515     Обновляет InOutRequestUrl операцией += с "/normal"
516     Выходит из ближайшего цикла или switch — break;
517   Ветка EBodyTextureType::Body_Underwear_Mask
518     Обновляет InOutRequestUrl операцией += с "/mask"
519     Выходит из ближайшего цикла или switch — break;
520   Ветка default
521     Выходит из ближайшего цикла или switch — break;
524 Выбор ветви — switch (RequestDetails->Type)
526   Ветка EBodyTextureType::Body_Basecolor
527   Ветка EBodyTextureType::Body_Normal
528   Ветка EBodyTextureType::Body_Cavity
529   Ветка EBodyTextureType::Chest_Basecolor
530   Ветка EBodyTextureType::Chest_Normal
531   Ветка EBodyTextureType::Chest_Cavity
532     Обновляет InOutRequestUrl операцией += с "/" + FString::FromInt(RequestDetails->Index)
533     Выходит из ближайшего цикла или switch — break;
534   Ветка default
535     Выходит из ближайшего цикла или switch — break;
538 Обновляет InOutRequestUrl операцией += с "/resolutions/" + FString::FromInt(RequestDetails->RequestedResolution >> 10u) + "k"
540 Возвращает true
```

<a id="sym-505959"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::UpdateHighFrequencyBodyTextureCacheAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 543 · function

```
void UE::MetaHuman::FBodyTextureSynthesisServiceRequest::UpdateHighFrequencyBodyTextureCacheAsync(FRequestContextBasePtr Context)
```

AST · строки 543–551

```
545 Объявляет — FBodyRequestContext* RequestDetails = reinterpret_cast<FBodyRequestContext*>(Context.Get());
546 Объявляет — const FString CacheKeyString = GetCacheKey(ERequestCategory::Body, RequestDetails->Index, static_cast<int32>(RequestDetails->Type), RequestDetails->RequestedResolution);
547 Объявляет — TConstArrayView<uint8> Data = (*RequestDetails->HighFrequencyData)[RequestDetails->Type];
548 Вызывает check(Data.Num())
549 Объявляет — const FSharedBuffer SharedBuffer = FSharedBuffer::Clone(Data.GetData(), Data.Num());
550 Вызывает UpdateCacheAsync(CacheKeyString, FSharedString(TEXT("MetaHumanTextureSynthesis")), SharedBuffer)
```

<a id="sym-505960"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::OnRequestCompleted

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanTextureServiceRequest.cpp, строка 553 · function

```
void UE::MetaHuman::FBodyTextureSynthesisServiceRequest::OnRequestCompleted(const TArray<uint8> & Content,FRequestContextBasePtr Context)
```

AST · строки 553–580

```
555 Объявляет — FBodyRequestContext* RequestDetails = reinterpret_cast<FBodyRequestContext*>(Context.Get());
557 Объявляет — TArray<uint8>& Data = RequestDetails->HighFrequencyData->GetMutable(RequestDetails->Type);
558 Записывает в Data значение Content
559 Если (Data.Num())
561   Если (!Impl->bHasFailure)
563     Объявляет — const bool bInvokeDelegate = ++(*Impl->CompletedRequestCount) == RequestDetails->TotalTextureCount;
564     Вызывает MetaHumanServiceRequestProgressDelegate.ExecuteIfBound(*Impl->CompletedRequestCount / static_cast<float>(RequestDetails->TotalTextureCount))
565     Если (bInvokeDelegate)
567       Объявляет — TSharedRef<FBodyHighFrequencyData> Response(RequestDetails->HighFrequencyData.ToSharedRef());
568       Вызывает BodyTextureSynthesisRequestCompleteDelegate.ExecuteIfBound(Response)
572   Вызывает UpdateHighFrequencyBodyTextureCacheAsync(Context)
574 Иначе
577   Вызывает OnRequestFailed(EMetaHumanServiceRequestResult::ServerError, Context)
```

<a id="sym-505961"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanZlib.cpp, строка 10 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanZlib,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-505962"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanZlib.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanZlib)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-505963"></a>

## UE::MetaHuman::FZlib::Deflate

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanZlib.cpp, строка 18 · function

```
bool UE::MetaHuman::FZlib::Deflate(TArray<uint8> & OutDeflated,TConstArrayView<uint8> InRaw,Format DeflatedFormat)
```

AST · строки 18–88

```
20 Объявляет — TArray<uint8> TempBuffer;
21 Объявляет — const int32 TempBufferSize = FMath::Min(TempBufferMaxSize, InRaw.Num());
22 Вызывает TempBuffer.SetNumUninitialized(TempBufferSize)
23 Вызывает OutDeflated.Empty(TempBufferSize)
25 Объявляет — z_stream ZStream;
26 Вызывает FMemory::Memset(&ZStream, 0, sizeof(z_stream))
27 Записывает в ZStream.next_in значение const_cast<uint8*>(InRaw.GetData())
28 Записывает в ZStream.avail_in значение InRaw.Num()
29 Записывает в ZStream.next_out значение TempBuffer.GetData()
30 Записывает в ZStream.avail_out значение TempBufferSize
32 Выбор ветви — switch (DeflatedFormat)
34   Ветка Format::WithZlibHeader
37     Вызывает deflateInit(&ZStream, Z_DEFAULT_COMPRESSION)
39     Выходит из ближайшего цикла или switch — break;
40   Ветка Format::Raw
43     Объявляет — constexpr int Level = 8;
44     Объявляет — constexpr int WindowBits = -15;
45     Объявляет — constexpr int MemLevel = 8;
46     Вызывает deflateInit2(&ZStream, Level, Z_DEFLATED, WindowBits, MemLevel, Z_DEFAULT_STRATEGY)
48     Выходит из ближайшего цикла или switch — break;
49   Ветка default
49     Операция — ;
52 Объявляет — const auto Flush = [&ZStream, &OutDeflated, &TempBuffer, TempBufferSize]() { if (ZStream.avail_out == 0) { // flush OutDeflated.Append(TempBuffer.GetData(), TempBufferSize); ZStream.next_out = TempBuffer.GetData(); ZStream.avail_out = TempBufferSize; } };
63 Цикл с условием — while (ZStream.avail_in != 0)
65   Объявляет — int32 Result = deflate(&ZStream, Z_NO_FLUSH);
66   Если (Result != Z_OK)
68     Вызывает UE_LOGF(LogMetaHumanZlib, Warning, "Deflate failed")
69     Возвращает false
71   Вызывает Flush()
74 Объявляет — int32 Result = Z_OK;
75 Тело цикла — do
77   Вызывает Flush()
75 Условие продолжения — ((Result = deflate(&ZStream, Z_FINISH)) == Z_OK)
80 Если (Result == Z_STREAM_END)
83   Вызывает OutDeflated.Append(TempBuffer.GetData(), TempBufferSize - ZStream.avail_out)
84   Записывает в Result значение deflateEnd(&ZStream)
87 Возвращает Result == Z_OK
```

<a id="sym-505964"></a>

## UE::MetaHuman::FZlib::Deflate::__anonf9663e200102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanZlib.cpp, строка 53 · function

```
UE::MetaHuman::FZlib::Deflate::__anonf9663e200102()
```

Лямбда AST · строки 53–61

```
52 Захват лямбды — [&ZStream, &OutDeflated, &TempBuffer, TempBufferSize]
54 Если (ZStream.avail_out == 0)
57   Вызывает OutDeflated.Append(TempBuffer.GetData(), TempBufferSize)
58   Записывает в ZStream.next_out значение TempBuffer.GetData()
59   Записывает в ZStream.avail_out значение TempBufferSize
```

<a id="sym-505965"></a>

## UE::MetaHuman::FZlib::Inflate

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanZlib.cpp, строка 90 · function

```
bool UE::MetaHuman::FZlib::Inflate(TArray<uint8> & OutInflated,TConstArrayView<uint8> InDeflated,Format DeflatedFormat)
```

AST · строки 90–147

```
92 Объявляет — TArray<uint8> TempBuffer;
93 Объявляет — int32 TempBufferSize = FMath::Min(TempBufferMaxSize, InDeflated.Num());
94 Вызывает TempBuffer.SetNumUninitialized(TempBufferSize)
96 Объявляет — z_stream ZStream;
97 Вызывает FMemory::Memset(&ZStream, 0, sizeof(z_stream))
98 Выбор ветви — switch (DeflatedFormat)
100   Ветка Format::Raw
103     Объявляет — constexpr int WindowBits = -15;
104     Вызывает inflateInit2(&ZStream, WindowBits)
106     Выходит из ближайшего цикла или switch — break;
107   Ветка Format::WithZlibHeader
110     Вызывает inflateInit(&ZStream)
112     Выходит из ближайшего цикла или switch — break;
113   Ветка default
113     Операция — ;
116 Объявляет — int32 DeflatedOffset = 0;
118 Объявляет — int32 Result;
119 Тело цикла — do
120   Объявляет — const int32 AvailIn = FMath::Min(TempBufferSize, InDeflated.Num() - DeflatedOffset);
121   Записывает в ZStream.avail_in значение AvailIn
122   Записывает в ZStream.next_in значение const_cast<uint8*>(InDeflated.GetData()) + DeflatedOffset
124   Тело цикла — do
125     Записывает в ZStream.next_out значение TempBuffer.GetData()
126     Записывает в ZStream.avail_out значение TempBufferSize
127     Записывает в Result значение inflate(&ZStream, Z_NO_FLUSH)
128     Выбор ветви — switch (Result)
130       Ветка Z_NEED_DICT
131         Записывает в Result значение Z_DATA_ERROR
132       Ветка Z_DATA_ERROR
133       Ветка Z_MEM_ERROR
134         Операция — (void)inflateEnd(&ZStream)
135         Вызывает UE_LOGF(LogMetaHumanZlib, Error, "Failed to inflate stream")
136         Возвращает false
138     Вызывает OutInflated.Append(TempBuffer.GetData(), TempBufferSize - ZStream.avail_out)
124   Условие продолжения — (ZStream.avail_out == 0)
141   Обновляет DeflatedOffset операцией += с AvailIn
119 Условие продолжения — (Result != Z_STREAM_END)
145 Операция — (void)inflateEnd(&ZStream)
146 Возвращает true
```

<a id="sym-505966"></a>

## UE::MetaHuman::FZlib::Deflate

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanZlib.h, строка 21 · prototype

```
bool UE::MetaHuman::FZlib::Deflate(TArray<uint8> & OutDeflated,TConstArrayView<uint8> InRaw,Format DeflatedFormat)
```

[Разбор связанной реализации](symbols-0506.md#sym-505963)

Комментарий исходника

```
Deflate the InRaw array using ZLib according to the given option
```

<a id="sym-505967"></a>

## UE::MetaHuman::FZlib::Inflate

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/MetaHumanZlib.h, строка 24 · prototype

```
bool UE::MetaHuman::FZlib::Inflate(TArray<uint8> & OutInflated,TConstArrayView<uint8> InDeflated,Format DeflatedFormat)
```

[Разбор связанной реализации](symbols-0506.md#sym-505965)

Комментарий исходника

```
Inflate deflated data
NOTE: The option must match the option used to deflate the data originally
```

<a id="sym-505968"></a>

## FMetaHumanZlibCompressionTest::RunTest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Cloud/Tests/MetaHumanCloudTests.cpp, строка 9 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetaHumanZlibCompressionTest,"MetaHuman.ZlibCompressionTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMetaHumanZlibCompressionTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 9–151

```
11 Объявляет — const char* JsonDataToCompress= "{\
		\"head\":\
		{\
			\"\face\": [\
				[ 9.2541446685791016, 1.9964790344238281, -2.1923840045928955 ],\
					[9.1102170944213867, 2.1644020080566406, -2.3764770030975342],\
					[8.9397716522216797, 2.342426061630249, -2.5278348922729492],\
					[9.1625375747680664, 2.3172640800476074, -2.2975161075592041],\
					[8.9834995269775391, 2.4666171073913574, -2.4412910938262939],\
					[9.3198080062866211, 2.166187047958374, -2.1268579959869385],\
					[8.7576980590820312, 2.5112650394439697, -2.6531839370727539],\
					[8.7955160140991211, 2.6091649532318115, -2.5646059513092041],\
					[9.3841457366943359, 1.8227880001068115, -1.9686880111694336],\
					[9.6100063323974609, 1.5144540071487427, -1.4623939990997314],\
					[9.701970100402832, 1.6873819828033447, -1.4466660022735596],\
					[9.6032018661499023, 1.8281899690628052, -1.6921249628067017],\
					[9.5139579772949219, 1.6574289798736572, -1.7185369729995728],\
					[9.4693927764892578, 1.9982949495315552, -1.9247269630432129],\
					[9.5411109924316406, 4.0210738182067871, -1.3200880289077759],\
					[9.6731691360473633, 4.1064767837524414, -0.98511898517608643],\
					[9.5171804428100586, 4.2438530921936035, -0.99014300107955933],\
					[9.4018573760986328, 4.164431095123291, -1.3275140523910522],\
					[9.0719575881958008, 3.7409989833831787, -1.9513759613037109],\
					[9.2276144027709961, 3.8357560634613037, -1.790302038192749],\
					[9.1275453567504883, 3.9843618869781494, -1.8155839443206787],\
					[8.987213134765625, 3.8887650966644287, -1.9870510101318359],\
					[8.8556022644042969, 3.7843959331512451, -2.1348030567169189],\
					[8.7126884460449219, 3.6704740524291992, -2.2722399234771729],\
					[8.4407415390014648, 3.3106410503387451, -2.4514200687408447],\
					[8.4088754653930664, 3.3823270797729492, -2.527695894241333],\
					[8.2930727005004883, 3.235598087310791, -2.6342699527740479],\
					[8.3144435882568359, 3.1812009811401367, -2.5495591163635254],\
					[8.5974769592285156, 3.4336121082305908, -2.3367249965667725],\
					[8.5547676086425781, 3.531466007232666, -2.4058890342712402],\
					[8.9258384704589844, 3.6447319984436035, -2.0883960723876953],\
					[8.7681713104248047, 3.5472290515899658, -2.2128820419311523],\
					[9.6042213439941406, 4.2982039451599121, -0.57688099145889282],\
					[9.6304845809936523, 4.3093280792236328, -0.13321800529956818],\
					[9.7760190963745117, 4.1691608428955078, -0.58343601226806641],\
					[9.823948860168457, 4.2026991844177246, -0.14041599631309509],\
					[8.2292118072509766, 3.0925629138946533, -2.7189369201660156],\
					[8.2228488922119141, 2.9847440719604492, -2.7684879302978516],\
					[8.3068752288818359, 2.885059118270874, -2.7905890941619873],\
					[8.2701005935668945, 2.9115939140319824, -2.6752219200134277],\
					[8.1921195983886719, 2.9776949882507324, -2.6569368839263916],\
					[8.4349822998046875, 2.7768430709838867, -2.7881889343261719],\
					[8.5815706253051758, 2.6580080986022949, -2.7413389682769775],\
					[8.6041364669799805, 2.7316620349884033, -2.6422660350799561],\
					[8.4281234741210938, 2.8309509754180908, -2.6781370639801025],\
					[8.227259635925293, 3.0526149272918701, -2.6211709976196289],\
					[9.7110137939453125, 1.4001200199127197, -1.2114379405975342],\
					[9.7893953323364258, 1.5670360326766968, -1.2028789520263672],\
					[9.8030099868774414, 1.3094680309295654, -0.93015801906585693],\
					[9.8977508544921875, 1.4813729524612427, -0.9259909987449646],\
					[9.3856601715087891, 3.9306659698486328, -1.5828969478607178],\
					[9.2689380645751953, 4.0767688751220703, -1.5977760553359985],\
					[9.9052915573120117, 1.3465160131454468, -0.49364599585533142],\
					[10.025935173034668, 1.5351760387420654, -0.46288800239562988],\
					[7.7777361869812012, 4.1640338897705078, -1.5907829999923706],\
					[7.8714132308959961, 3.7169370651245117, -1.5618749856948853],\
					[7.7462611198425293, 3.6952080726623535, -1.6464929580688477],\
					[7.64385986328125, 4.135591983795166, -1.6912020444869995],\
					[8.2401800155639648, 4.2449522018432617, -1.0495719909667969],\
					[8.3285112380981445, 3.7822139263153076, -1.0605800151824951],\
					[8.220916748046875, 3.7671680450439453, -1.2094830274581909],\
					[8.1416759490966797, 4.2227802276611328, -1.225180983543396],\
					[8.4880180358886719, 4.277040958404541, -0.32135599851608276],\
					[8.611170768737793, 3.7983109951019287, -0.31502801179885864],\
					[8.5657863616943359, 3.794680118560791, -0.51084798574447632],\
					[8.4497365951538086, 4.2748432159423828, -0.50934302806854248],\
					[7.1795320510864258, 3.9619779586791992, -2.0216009616851807],\
					[7.3475198745727539, 3.6387360095977783, -1.9308270215988159],\
					[7.2324938774108887, 3.6039299964904785, -2.0062398910522461],\
					[7.0611729621887207, 3.867311954498291, -2.0937850475311279],\
					[2.0133368968963623, 3.5377840995788574, -2.3185420036315918],\
					[2.7141640186309814, 5.154879093170166, -2.0358209609985352],\
					[6.4593372344970703, 4.5787220001220703, -2.3278820514678955],\
					[6.8142890930175781, 4.0902280807495117, -2.1982779502868652],\
					[6.5822200775146484, 3.7816340923309326, -2.330496072769165],\
					[6.0256271362304688, 3.9839959144592285, -2.5056788921356201],\
					[7.0633292198181152, 4.326693058013916, -2.0824129581451416],\
					[6.947688102722168, 3.7747828960418701, -2.152379035949707],\
					[6.8531851768493652, 3.6457240581512451, -2.2154290676116943],\
					[8.3531560897827148, 4.5832839012145996, -0.62883299589157104],\
					[8.443272590637207, 4.5804619789123535, -0.24249699711799622],\
					[4.9039039611816406, 5.184053897857666, -1.5321290493011475],\
					[4.6104860305786133, 4.9360837936401367, -2.6134140491485596],\
					[4.0906472206115723, 3.4216649532318115, -2.9246890544891357],\
					[6.9931368827819824, 4.7343010902404785, -1.5221580266952515],\
					[7.2734508514404297, 4.7828850746154785, -0.71267002820968628],\
					[9.1802377700805664, 2.482227087020874, -2.1994979381561279],\
					[8.9940013885498047, 2.6032140254974365, -2.3365271091461182],\
					[9.3501987457275391, 2.3540070056915283, -2.0335099697113037],\
					[9.771204948425293, 1.9369850158691406, -1.3709679841995239],\
					[9.6528692245483398, 2.064655065536499, -1.6080880165100098],\
					[9.5118007659912109, 2.215533971786499, -1.8335080146789551],\
					[9.6735057830810547, 3.7455921173095703, -1.2897839546203613],\
					[9.8231592178344727, 3.8228631019592285, -0.95989400148391724],\
					[9.1305418014526367, 3.5334489345550537, -1.8939510583877563],\
					[9.3059425354003906, 3.6021449565887451, -1.7341749668121338],\
					[9.9088411331176758, 3.8837449550628662, -0.56735199689865112],\
					[9.9517335891723633, 3.9137589931488037, -0.1596820056438446],\
					[8.1273565292358398, 2.9977450370788574, -2.5417599678039551],\
					[8.1825752258300781, 3.0373411178588867, -2.506274938583374],\
					[8.3175649642944336, 3.1225309371948242, -2.44923996925354],\
					[8.456364631652832, 3.2204160690307617, -2.3553800582885742],\
					[8.6191701889038086, 3.3125491142272949, -2.253715991973877],\
					[8.9607028961181641, 3.463655948638916, -2.022852897644043],\
					[8.8015003204345703, 3.3946409225463867, -2.1423881053924561],\
					[8.3969268798828125, 2.8960599899291992, -2.5540709495544434],\
					[8.1828994750976562, 2.9657320976257324, -2.5373470783233643],\
					[8.6000118255615234, 2.8195369243621826, -2.5227069854736328],\
					[8.7980566024780273, 2.7154579162597656, -2.4481420516967773],\
					[9.9732456207275391, 1.7883189916610718, -0.81848698854446411],\
					[10.091152191162109, 1.8116339445114136, -0.40242499113082886],\
					[8.0181589126586914, 3.0263400077819824, -2.3868439197540283],\
					[8.0018863677978516, 3.0249819755554199, -2.4077990055084229]\
				}\
		}"; TArray<uint8> Data;
133 Вызывает Data.Append(reinterpret_cast<const uint8*>(JsonDataToCompress), strlen(JsonDataToCompress))
134 Объявляет — int32 Len = Data.Num();
135 Объявляет — TArray<uint8> Deflated;
136 Вызывает UE::MetaHuman::FZlib::Deflate(Deflated, Data, UE::MetaHuman::FZlib::Format::WithZlibHeader)
137 Объявляет — TArray<uint8> Inflated;
138 Вызывает UE::MetaHuman::FZlib::Inflate(Inflated, Deflated, UE::MetaHuman::FZlib::Format::WithZlibHeader)
140 Объявляет — bool Result = Deflated.Num() < Inflated.Num() && Inflated == Data;
141 Если (Result)
143   Вызывает Deflated.Empty()
144   Вызывает Inflated.Empty()
145   Вызывает UE::MetaHuman::FZlib::Deflate(Deflated, Data, UE::MetaHuman::FZlib::Format::Raw)
146   Вызывает UE::MetaHuman::FZlib::Inflate(Inflated, Deflated, UE::MetaHuman::FZlib::Format::Raw)
147   Записывает в Result значение Deflated.Num() < Inflated.Num() && Inflated == Data
150 Возвращает Result
```

<a id="sym-505969"></a>

## UE::MetaHuman::FMetaHumanAssetUpdateHandlerImpl::GetStatId

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanAssetUpdateHandler.cpp, строка 21 · function

```
TStatId UE::MetaHuman::FMetaHumanAssetUpdateHandlerImpl::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMetaHumanAssetInjectionHandlerImpl, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMetaHumanAssetInjectionHandlerImpl, STATGROUP_Tickables)
```

<a id="sym-505970"></a>

## UE::MetaHuman::FMetaHumanAssetUpdateHandlerImpl::GetTickableTickType

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanAssetUpdateHandler.cpp, строка 26 · function

```
ETickableTickType UE::MetaHuman::FMetaHumanAssetUpdateHandlerImpl::GetTickableTickType() const
```

AST · строки 26–29

```
28 Возвращает ETickableTickType::Conditional
```

<a id="sym-505971"></a>

## UE::MetaHuman::FMetaHumanAssetUpdateHandlerImpl::IsTickable

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanAssetUpdateHandler.cpp, строка 31 · function

```
bool UE::MetaHuman::FMetaHumanAssetUpdateHandlerImpl::IsTickable() const
```

AST · строки 31–34

```
33 Возвращает !(IsGarbageCollecting() || UE::IsSavingPackage() || ImportQueue.IsEmpty())
```

<a id="sym-505972"></a>

## UE::MetaHuman::FMetaHumanAssetUpdateHandlerImpl::Tick

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanAssetUpdateHandler.cpp, строка 36 · function

```
void UE::MetaHuman::FMetaHumanAssetUpdateHandlerImpl::Tick(float DeltaTime)
```

AST · строки 36–41

```
38 Объявляет — TPair<FMetaHumanImportDescription, TSharedPtr<TPromise<bool>>> Item;
39 Вызывает ImportQueue.Dequeue(Item)
40 Вызывает Item.Value->SetValue(FMetaHumanImport::Get()->ImportMetaHuman(Item.Key).IsSet())
```

<a id="sym-505973"></a>

## UE::MetaHuman::FMetaHumanAssetUpdateHandlerImpl::~FMetaHumanAssetUpdateHandlerImpl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanAssetUpdateHandler.cpp, строка 43 · function

```
UE::MetaHuman::FMetaHumanAssetUpdateHandlerImpl::~FMetaHumanAssetUpdateHandlerImpl()
```

AST · строки 43–52

```
45 Цикл с условием — while (!ImportQueue.IsEmpty())
48   Объявляет — TPair<FMetaHumanImportDescription, TSharedPtr<TPromise<bool>>> Item;
49   Вызывает ImportQueue.Dequeue(Item)
50   Вызывает Item.Value->SetValue(false)
```

<a id="sym-505974"></a>

## UE::MetaHuman::FMetaHumanAssetUpdateHandler::Enqueue

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanAssetUpdateHandler.cpp, строка 60 · function

```
TFuture<bool> UE::MetaHuman::FMetaHumanAssetUpdateHandler::Enqueue(const FMetaHumanImportDescription & ImportDescription)
```

AST · строки 60–73

```
62 Если (!Instance.IsValid())
64   Вызывает UE_LOGFMT(LogMetaHumanSDK, Verbose, "FMetaHumanAssetUpdateHandler: Initialising Instance")
65   Записывает в Instance значение MakeUnique<FMetaHumanAssetUpdateHandlerImpl>()
68 Вызывает UE_LOGFMT(LogMetaHumanSDK, Verbose, "FMetaHumanAssetUpdateHandler: Enqueuing import of {0}", ImportDescription.CharacterName)
69 Объявляет — TSharedPtr<TPromise<bool>> Promise = MakeShared<TPromise<bool>>();
70 Объявляет — TFuture<bool> Future = Promise->GetFuture();
71 Вызывает Instance->ImportQueue.Enqueue({ImportDescription, Promise})
72 Возвращает Future
```

<a id="sym-505975"></a>

## UE::MetaHuman::FMetaHumanAssetUpdateHandler::Shutdown

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanAssetUpdateHandler.cpp, строка 75 · function

```
void UE::MetaHuman::FMetaHumanAssetUpdateHandler::Shutdown()
```

AST · строки 75–79

```
77 Вызывает UE_LOGFMT(LogMetaHumanSDK, Verbose, "FMetaHumanAssetUpdateHandler: Shutting down")
78 Вызывает Instance.Reset()
```

<a id="sym-505976"></a>

## UE::MetaHuman::FFileSource::FFileSource

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 49 · function

```
UE::MetaHuman::FFileSource::FFileSource(const FString & FilePath)
```

AST · строки 49–52

```
49 Инициализирует — : Root(TInPlaceType<FString>(), FilePath)
51 Пустое тело функции.
```

<a id="sym-505977"></a>

## UE::MetaHuman::FFileSource::FFileSource

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 54 · function

```
UE::MetaHuman::FFileSource::FFileSource(const TSharedPtr<FZipArchiveReader> & Archive,const FString & InSubFolder)
```

AST · строки 54–58

```
54 Инициализирует — : Root(TInPlaceType<TSharedPtr<FZipArchiveReader>>(), Archive), SubFolder(InSubFolder)
57 Пустое тело функции.
```

<a id="sym-505978"></a>

## UE::MetaHuman::FFileSource::CopySingleFile

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 60 · function

```
FFileSource::ECopyResult UE::MetaHuman::FFileSource::CopySingleFile(const FString & SourceFilePath,const FString & DestinationFilePath) const
```

AST · строки 60–92

```
62 Объявляет — TArray<uint8> FileContents;
63 Объявляет — bool bFound = false;
64 Если (Root.IsType<TSharedPtr<FZipArchiveReader>>())
66   Записывает в bFound значение Root.Get<TSharedPtr<FZipArchiveReader>>()->TryReadFile(SubFolder / *SourceFilePath, FileContents)
68 Иначе
70   Записывает в bFound значение IFileManager::Get().FileExists(*(Root.Get<FString>() / SourceFilePath))
72 Если (!bFound)
74   Возвращает ECopyResult::MissingSource
77 Объявляет — bool bSuccess = false;
78 Если (Root.IsType<TSharedPtr<FZipArchiveReader>>())
80   Записывает в bSuccess значение FFileHelper::SaveArrayToFile(FileContents, *DestinationFilePath, &IFileManager::Get(), FILEWRITE_EvenIfReadOnly)
82 Иначе
84   Записывает в bSuccess значение IFileManager::Get().Copy(*DestinationFilePath, *(Root.Get<FString>() / SourceFilePath), true, true) == COPY_OK
86 Если (!bSuccess)
88   Возвращает ECopyResult::Failure
91 Возвращает ECopyResult::Success
```

<a id="sym-505979"></a>

## UE::MetaHuman::FFileSource::ReadJson

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 95 · function

```
TSharedPtr<FJsonObject> UE::MetaHuman::FFileSource::ReadJson(const FString & SourceFilePath) const
```

AST · строки 95–129

```
97 Объявляет — FString FileContents;
98 Если (Root.IsType<TSharedPtr<FZipArchiveReader>>())
100   Объявляет — TArray<uint8> FileBytes;
101   Если (!Root.Get<TSharedPtr<FZipArchiveReader>>()->TryReadFile(SubFolder / SourceFilePath, FileBytes))
103     Возвращает {}
105   Вызывает FFileHelper::BufferToString(FileContents, FileBytes.GetData(), FileBytes.Num())
107 Иначе
109   Объявляет — const FString FullFilePath = Root.Get<FString>() / SourceFilePath;
110   Если (!IFileManager::Get().FileExists(*FullFilePath))
112     Возвращает {}
114   Вызывает FFileHelper::LoadFileToString(FileContents, *FullFilePath)
117 Если (FileContents.IsEmpty())
119   Возвращает {}
122 Объявляет — TSharedPtr<FJsonObject> JsonObject;
123 Если (FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(FileContents), JsonObject))
125   Возвращает JsonObject
128 Возвращает {}
```

<a id="sym-505980"></a>

## UE::MetaHuman::FImportContext::FImportContext

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 138 · function

```
UE::MetaHuman::FImportContext::FImportContext(UMetaHumanAssetReport * InReport,const FFileSource & InFileSource)
```

AST · строки 138–142

```
138 Инициализирует — : Report(InReport), FileSource(InFileSource)
141 Пустое тело функции.
```

<a id="sym-505981"></a>

## UE::MetaHuman::FImportContext::AddMessageWithMessageBox

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 144 · function

```
void UE::MetaHuman::FImportContext::AddMessageWithMessageBox(const ELogVerbosity::Type & VerbosityLevel,const FText & Message) const
```

AST · строки 144–150

```
146 Вызывает check(VerbosityLevel == ELogVerbosity::Error || VerbosityLevel == ELogVerbosity::Warning)
147 Объявляет — const EAppMsgCategory Category = VerbosityLevel == ELogVerbosity::Error ? EAppMsgCategory::Error : EAppMsgCategory::Warning;
148 Вызывает FMessageDialog::Open(Category, EAppMsgType::Ok, Message)
149 Вызывает AddMessage(VerbosityLevel, Message)
```

<a id="sym-505982"></a>

## UE::MetaHuman::FImportContext::AddMessage

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 152 · function

```
void UE::MetaHuman::FImportContext::AddMessage(const ELogVerbosity::Type & VerbosityLevel,const FText & Message) const
```

AST · строки 152–198

```
155 Выбор ветви — switch (VerbosityLevel)
157   Ветка ELogVerbosity::Type::Error
158     Если (Report)
160       Вызывает Report->AddError({Message})
162     Иначе
164       Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "{Message}", Message.ToString())
166     Выходит из ближайшего цикла или switch — break;
167   Ветка ELogVerbosity::Type::Warning
168     Если (Report)
170       Вызывает Report->AddWarning({Message})
172     Иначе
174       Вызывает UE_LOGFMT(LogMetaHumanSDK, Warning, "{Message}", Message.ToString())
176     Выходит из ближайшего цикла или switch — break;
177   Ветка ELogVerbosity::Type::Display
178     Если (Report)
180       Вызывает Report->AddInfo({Message})
182     Иначе
184       Вызывает UE_LOGFMT(LogMetaHumanSDK, Display, "{Message}", Message.ToString())
186     Выходит из ближайшего цикла или switch — break;
187   Ветка default
188     Если (Report)
190       Вызывает Report->AddVerbose({Message})
192     Иначе
194       Вызывает UE_LOGFMT(LogMetaHumanSDK, Verbose, "{Message}", Message.ToString())
196     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-505983"></a>

## UE::MetaHuman::FImportContext::CopySingleFile

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 200 · function

```
bool UE::MetaHuman::FImportContext::CopySingleFile(const FString & SourceFilePath,const FString & DestinationFilePath,bool bIsOptional=false) const
```

AST · строки 200–217

```
202 Выбор ветви — switch (FileSource.CopySingleFile(SourceFilePath, DestinationFilePath))
204   Ветка FFileSource::ECopyResult::Success
205     Возвращает true
206   Ветка FFileSource::ECopyResult::MissingSource
207     Если (!bIsOptional)
209       Вызывает AddMessage(ELogVerbosity::Type::Warning, FText::Format(LOCTEXT("FileCopyNotFoundWarning", "Failed to find expected file {0}."), FText::FromString(SourceFilePath)))
211     Возвращает false
212   Ветка FFileSource::ECopyResult::Failure
213     Вызывает AddMessage(ELogVerbosity::Type::Error, FText::Format(LOCTEXT("FileCopyFailureError", "Failed to copy file {0} to {1}."), FText::FromString(SourceFilePath), FText::FromString(DestinationFilePath)))
214     Возвращает false
216 Возвращает false
```

<a id="sym-505984"></a>

## UE::MetaHuman::FImportContext::CopyFiles

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 220 · function

```
void UE::MetaHuman::FImportContext::CopyFiles(const FAssetOperations & AssetOperations,TArray<FString> DestinationAssetRoots,const FText & ProgressBarMessage) const
```

AST · строки 220–366

```
224 Объявляет — FGlobalComponentReregisterContext ComponentRegisterContext;
226 Объявляет — TArray<FAssetOperationPath> TouchedAssets;
227 Вызывает TouchedAssets.Reserve(AssetOperations.Update.Num() + AssetOperations.Replace.Num() + AssetOperations.Add.Num())
228 Вызывает TouchedAssets.Append(AssetOperations.Update)
229 Вызывает TouchedAssets.Append(AssetOperations.Replace)
230 Вызывает TouchedAssets.Append(AssetOperations.Add)
233 Объявляет — TArray<FAssetOperationPath> IncludedAssets(TouchedAssets);
234 Вызывает IncludedAssets.Append(AssetOperations.Skip)
237 Объявляет — TArray<FCoreRedirect> Redirects;
238 Объявляет — const FString& AssetExtension = FPackageName::GetAssetPackageExtension();
239 Перебор — for (const FAssetOperationPath& AssetFilePath : IncludedAssets)
241   Если (AssetFilePath.SourceFile.EndsWith(AssetExtension))
243     Если (AssetFilePath.SourcePackage != AssetFilePath.DestinationPackage)
245       Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Package, AssetFilePath.SourcePackage, AssetFilePath.DestinationPackage)
250 Объявляет — int WorkRequired = 2;
251 Если (Redirects.Num())
253   Вызывает AddMessage(ELogVerbosity::Verbose, LOCTEXT("ReferenceFixupMessage", "The MetaHuman import project path differs from the imported assets' original location and so references were updated to the new asset paths."))
254   Вызывает FCoreRedirects::AddRedirectList(Redirects, TEXT("MetaHumanImportTool"))
255   Обновляет WorkRequired операцией += с 1
258 Объявляет — FScopedSlowTask ImportProgress(WorkRequired, ProgressBarMessage, true);
259 Вызывает ImportProgress.MakeDialog()
262 Вызывает ImportProgress.EnterProgressFrame()
264 Объявляет — TArray<UPackage*> PackagesToReload;
265 Объявляет — TArray<UPackage*> BPsToReload;
268 Объявляет — int32 CommonFilesCount = AssetOperations.Add.Num() + AssetOperations.Replace.Num() + AssetOperations.Update.Num();
269 Объявляет — FScopedSlowTask AssetLoadProgress(CommonFilesCount, FText::FromString(TEXT("Updating assets.")), true);
270 Вызывает AssetLoadProgress.MakeDialog()
272 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
274 Перебор — for (const FAssetOperationPath& AssetToAdd : AssetOperations.Add)
276   Вызывает AssetLoadProgress.EnterProgressFrame()
277   Вызывает CopySingleFile(AssetToAdd.SourceFile, AssetToAdd.DestinationFile)
278   Вызывает PackagesToReload.Add(FindPackage(nullptr, *AssetToAdd.DestinationPackage))
281 Объявляет — TArray<FAssetOperationPath> UpdateOperations = AssetOperations.Update;
282 Вызывает UpdateOperations.Append(AssetOperations.Replace)
283 Перебор — for (const FAssetOperationPath& AssetToUpdate : UpdateOperations)
285   Вызывает AssetLoadProgress.EnterProgressFrame()
286   Если (AssetToUpdate.SourceFile.EndsWith(FPackageName::GetAssetPackageExtension()))
288     Объявляет — TArray<FAssetData> AssetData;
289     Вызывает AssetRegistry.GetAssetsByPackageName(FName(AssetToUpdate.DestinationPackage), AssetData)
292     Если (AssetData.Num() && AssetData[0].IsAssetLoaded())
295       Объявляет — UObject* ItemObject = AssetData[0].GetAsset();
296       Если (!ItemObject->GetPackage()->IsFullyLoaded())
298         Вызывает FlushAsyncLoading()
299         Вызывает ItemObject->GetPackage()->FullyLoad()
303       Вызывает ItemObject->GetPackage()->ClearDirtyFlag()
304       Вызывает ResetLoaders(ItemObject->GetPackage())
307       Если (Cast<UBlueprint>(ItemObject) != nullptr)
309         Вызывает BPsToReload.Add(ItemObject->GetPackage())
313   Вызывает CopySingleFile(AssetToUpdate.SourceFile, AssetToUpdate.DestinationFile)
314   Вызывает PackagesToReload.Add(FindPackage(nullptr, *AssetToUpdate.DestinationPackage))
319 Объявляет — FScopedSlowTask PackageReloadProgress(PackagesToReload.Num() + BPsToReload.Num(), LOCTEXT("ReloadingPackagesProgress", "Reloading packages."), true);
320 Вызывает PackageReloadProgress.MakeDialog()
322 Вызывает PackageReloadProgress.EnterProgressFrame(PackagesToReload.Num())
323 Вызывает UPackageTools::ReloadPackages(PackagesToReload)
325 Перебор — for (const UPackage* Package : BPsToReload)
327   Вызывает PackageReloadProgress.EnterProgressFrame()
328   Объявляет — UObject* Obj = Package->FindAssetInPackage();
329   Если (UBlueprint* BPObject = Cast<UBlueprint>(Obj))
331     Вызывает FKismetEditorUtilities::CompileBlueprint(BPObject, EBlueprintCompileOptions::SkipGarbageCollection)
332     Вызывает BPObject->PreEditChange(nullptr)
333     Вызывает BPObject->PostEditChange()
338 Вызывает ImportProgress.EnterProgressFrame()
339 Вызывает IAssetRegistry::Get()->ScanPathsSynchronous(DestinationAssetRoots, true)
342 Если (Redirects.Num())
344   Вызывает ImportProgress.EnterProgressFrame()
345   Объявляет — FScopedSlowTask MetaDataWriteProgress(TouchedAssets.Num(), LOCTEXT("ImportFinalizingProgress", "Finalizing imported assets"));
346   Вызывает MetaDataWriteProgress.MakeDialog()
347   Перебор — for (const FAssetOperationPath& AssetToUpdate : TouchedAssets)
349     Вызывает MetaDataWriteProgress.EnterProgressFrame()
350     Если (!IFileManager::Get().FileExists(*AssetToUpdate.DestinationFile))
352       Переходит к следующей итерации — continue;
355     Если (UPackage* Package = UPackageTools::LoadPackage(AssetToUpdate.DestinationFile))
357       Объявляет — FSavePackageArgs SaveArgs;
358       Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
359       Вызывает UPackage::Save(Package, nullptr, *AssetToUpdate.DestinationFile, SaveArgs)
364   Вызывает FCoreRedirects::RemoveRedirectList(Redirects, TEXT("MetaHumanImportTool"))
```

<a id="sym-505985"></a>

## UE::MetaHuman::FImportContext::AddSourceFileEntry

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 368 · function

```
bool UE::MetaHuman::FImportContext::AddSourceFileEntry(const FString & Path,const FMetaHumanAssetVersion & Version,TMap<FString,FMetaHumanAssetVersion> & VersionInfo) const
```

AST · строки 368–390

```
370 Объявляет — FString SanitizedPath = Path;
372 Вызывает FPaths::NormalizeFilename(SanitizedPath)
374 Если (FPaths::CollapseRelativeDirectories(SanitizedPath))
379   Если (FPaths::IsRelative(SanitizedPath) && !SanitizedPath.IsEmpty() && !SanitizedPath.Contains(TEXT(":")))
383     Вызывает VersionInfo.Add(SanitizedPath, FMetaHumanAssetVersion(Version))
384     Возвращает true
388 Вызывает AddMessage(ELogVerbosity::Error, FText::Format(LOCTEXT("InvalidPathInPackage", "The archive contains a file path that would import to an invalid location: '{0}'"), FText::FromString(Path)))
389 Возвращает false
```

<a id="sym-505986"></a>

## UE::MetaHuman::FImportContext::GetSourceFiles

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 392 · function

```
TMap<FString,FMetaHumanAssetVersion> UE::MetaHuman::FImportContext::GetSourceFiles() const
```

AST · строки 392–439

```
394 Объявляет — TMap<FString, FMetaHumanAssetVersion> VersionInfo;
396 Если (TSharedPtr<FJsonObject> SourceData = FileSource.ReadJson(TEXT("FileList.json")))
398   Объявляет — FMetaHumanArchiveContents FilesList;
399   Вызывает FJsonObjectConverter::JsonObjectToUStruct(SourceData.ToSharedRef(), &FilesList)
401   Перебор — for (const FMetaHumanArchiveEntry& Entry : FilesList.Files)
403     Если (!AddSourceFileEntry(Entry.Path, FMetaHumanAssetVersion(Entry.Version), VersionInfo))
405       Возвращает {}
410 Иначе
410   Если ((SourceData = FileSource.ReadJson(TEXT("MHAssetVersions.txt"))))
412     Объявляет — TArray<TSharedPtr<FJsonValue>> AssetsVersionInfoArray = SourceData->GetArrayField(TEXT("assets"));
414     Перебор — for (const TSharedPtr<FJsonValue>& AssetVersionInfoObject : AssetsVersionInfoArray)
416       Если (const TSharedPtr<FJsonObject>& AssetVersionInfo = AssetVersionInfoObject->AsObject())
418         Объявляет — FString AssetPath = AssetVersionInfo->GetStringField(TEXT("path"));
420         Если (const FString DefaultRoot = FImportPaths::MetaHumansFolderName + TEXT("/"); AssetPath.StartsWith(DefaultRoot))
422           Записывает в AssetPath значение AssetPath.RightChop(DefaultRoot.Len())
424         Объявляет — FMetaHumanAssetVersion AssetVersion(AssetVersionInfo->GetStringField(TEXT("version")));
425         Если (!AddSourceFileEntry(AssetPath, AssetVersion, VersionInfo))
427           Возвращает {}
433 Если (VersionInfo.IsEmpty())
435   Вызывает AddMessage(ELogVerbosity::Error, LOCTEXT("NoArchiveVersionInfo", "The archive does not have a valid contents listing and can not be imported"))
438 Возвращает VersionInfo
```

<a id="sym-505987"></a>

## UE::MetaHuman::FAssetGroupImportContext::FAssetGroupImportContext

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 449 · function

```
UE::MetaHuman::FAssetGroupImportContext::FAssetGroupImportContext(const FAssetGroupImportDescription & InImportDescription)
```

AST · строки 449–453

```
449 Инициализирует — : Context(InImportDescription.Report, InImportDescription.FileSource), ImportDescription(InImportDescription)
452 Пустое тело функции.
```

<a id="sym-505988"></a>

## UE::MetaHuman::FAssetGroupImportContext::Import

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 455 · function

```
bool UE::MetaHuman::FAssetGroupImportContext::Import()
```

AST · строки 455–502

```
458 Объявляет — TMap<FString, FMetaHumanAssetVersion> SourceFiles = Context.GetSourceFiles();
459 Если (SourceFiles.IsEmpty())
461   Возвращает false
465 Объявляет — FScopedSlowTask AssetScanProgress(SourceFiles.Num(), FText::FromString(TEXT("Scanning existing assets")), true);
466 Вызывает AssetScanProgress.MakeDialog()
467 Объявляет — FAssetOperations AssetOperations;
468 Перебор — for (const TTuple<FString, FMetaHumanAssetVersion>& SourceAssetInfo : SourceFiles)
470   Вызывает AssetScanProgress.EnterProgressFrame()
471   Объявляет — FAssetOperationPath Paths = { SourceAssetInfo.Key, FPackageName::LongPackageNameToFilename(ImportDescription.TargetRootAssetPath) / SourceAssetInfo.Key, ImportDescription.SourceRootAssetPath / FPaths::GetBaseFilename(SourceAssetInfo.Key, false), ImportDescription.TargetRootAssetPath / FPaths::GetBaseFilename(SourceAssetInfo.Key, false) };
480   Объявляет — const FString PackageRelativePath = FPaths::GetBaseFilename(SourceAssetInfo.Key, false);
481   Если (const FString* OriginalPath = ImportDescription.PackageRedirects.Find(PackageRelativePath))
483     Записывает в Paths.SourcePackage значение *OriginalPath
487   Если (IFileManager::Get().FileExists(*Paths.DestinationFile))
489     Вызывает AssetOperations.Replace.Add(Paths)
491   Иначе
493     Вызывает AssetOperations.Add.Add(Paths)
497 Объявляет — TArray<FString> AssetDestinationPaths;
498 Вызывает AssetDestinationPaths.Add(ImportDescription.TargetRootAssetPath)
499 Вызывает Context.CopyFiles(AssetOperations, AssetDestinationPaths, LOCTEXT("AssetGroupImportProgressMessage", "Importing MetaHuman Assets ..."))
501 Возвращает true
```

<a id="sym-505989"></a>

## UE::MetaHuman::FMetaHumanImportContext::CopySingleFile

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 511 · function

```
bool UE::MetaHuman::FMetaHumanImportContext::CopySingleFile(const FString & SourceFilePath,const FString & DestinationFilePath,bool bIsOptional=false) const
```

AST · строки 511–520

```
513 Если (OnShouldImportAssetOrFileDelegate.IsBound() && !OnShouldImportAssetOrFileDelegate.Execute(SourceMetaHuman, SourceFilePath, true))
516   Возвращает true
519 Возвращает Context.CopySingleFile(SourceFilePath, DestinationFilePath, bIsOptional)
```

<a id="sym-505990"></a>

## UE::MetaHuman::FMetaHumanImportContext::DetermineAssetOperations

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 523 · function

```
FAssetOperations UE::MetaHuman::FMetaHumanImportContext::DetermineAssetOperations(const TMap<FString,FMetaHumanAssetVersion> & SourceVersionInfo,const FImportPaths & ImportPaths) const
```

AST · строки 523–589

```
525 Объявляет — FScopedSlowTask AssetScanProgress(SourceVersionInfo.Num(), FText::FromString(TEXT("Scanning existing assets")), true);
526 Вызывает AssetScanProgress.MakeDialog()
527 Объявляет — static const FName MetaHumanAssetVersionKey = TEXT("MHAssetVersion");
528 Объявляет — FAssetOperations AssetOperations;
530 Перебор — for (const TTuple<FString, FMetaHumanAssetVersion>& SourceAssetInfo : SourceVersionInfo)
532   Вызывает AssetScanProgress.EnterProgressFrame()
533   Объявляет — FAssetOperationPath Paths = { SourceAssetInfo.Key, ImportPaths.GetDestinationFile(SourceAssetInfo.Key), ImportPaths.GetSourcePackage(SourceAssetInfo.Key), ImportPaths.GetDestinationPackage(SourceAssetInfo.Key) };
542   Объявляет — const FString PackageRelativePath = FPaths::GetBaseFilename(SourceAssetInfo.Key, false);
543   Если (const FString* OriginalPath = ImportDescription.PackageRedirects.Find(PackageRelativePath))
545     Записывает в Paths.SourcePackage значение *OriginalPath
548   Если (!IFileManager::Get().FileExists(*Paths.DestinationFile))
550     Вызывает AssetOperations.Add.Add(Paths)
551     Переходит к следующей итерации — continue;
555   Если (ImportDescription.bForceUpdate || !SourceAssetInfo.Key.StartsWith(FImportPaths::CommonFolderName + TEXT("/")))
557     Вызывает AssetOperations.Replace.Add(Paths)
558     Переходит к следующей итерации — continue;
563   Объявляет — FString TargetVersion = TEXT("0.0");
564   Если (const UObject* Asset = LoadObject<UObject>(nullptr, *(FPaths::GetPath(Paths.DestinationPackage) / FImportPaths::FilenameToAssetName(SourceAssetInfo.Key))))
566     Если (const TMap<FName, FString>* Metadata = FMetaData::GetMapForObject(Asset))
568       Если (const FString* VersionMetaData = Metadata->Find(MetaHumanAssetVersionKey))
570         Записывает в TargetVersion значение *VersionMetaData
575   Объявляет — const FMetaHumanAssetVersion OldVersion(TargetVersion);
576   Объявляет — const FMetaHumanAssetVersion NewVersion = SourceAssetInfo.Value;
577   Если (NewVersion > OldVersion)
579     Вызывает AssetOperations.Update.Add(Paths)
580     Вызывает AssetOperations.UpdateReasons.Add({OldVersion, NewVersion})
582   Иначе
584     Вызывает AssetOperations.Skip.Add(Paths)
588 Возвращает AssetOperations
```

<a id="sym-505991"></a>

## UE::MetaHuman::FMetaHumanImportContext::CheckVersionCompatibility

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 593 · function

```
TSet<FString> UE::MetaHuman::FMetaHumanImportContext::CheckVersionCompatibility(const TArray<FInstalledMetaHuman> & InstalledMetaHumans)
```

AST · строки 593–605

```
595 Объявляет — TSet<FString> IncompatibleCharacters;
596 Объявляет — const FMetaHumanVersion& SourceVersion = SourceMetaHuman.GetVersion();
597 Перебор — for (const FInstalledMetaHuman& InstalledMetaHuman : InstalledMetaHumans)
599   Если (!SourceVersion.IsCompatible(InstalledMetaHuman.GetVersion()))
601     Вызывает IncompatibleCharacters.Emplace(InstalledMetaHuman.GetName())
604 Возвращает IncompatibleCharacters
```

<a id="sym-505992"></a>

## UE::MetaHuman::FMetaHumanImportContext::MHInLevel

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 607 · function

```
bool UE::MetaHuman::FMetaHumanImportContext::MHInLevel(const FString & CharacterBPPath)
```

AST · строки 607–624

```
609 Объявляет — const FString CharacterPathInLevel = CharacterBPPath + TEXT("_C");
610 Объявляет — TArray<AActor*> FoundActors;
611 Вызывает check(GEngine->GetWorldContexts().Num() != 0)
612 Вызывает UGameplayStatics::GetAllActorsOfClass(GEngine->GetWorldContexts()[0].World(), AActor::StaticClass(), FoundActors)
614 Перебор — for (const AActor* FoundActor : FoundActors)
616   Объявляет — FString ActorPath = FoundActor->GetClass()->GetPathName();
617   Если (ActorPath.Equals(CharacterPathInLevel))
619     Возвращает true
623 Возвращает false
```

<a id="sym-505993"></a>

## UE::MetaHuman::FMetaHumanImportContext::FMetaHumanImportContext

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 627 · function

```
UE::MetaHuman::FMetaHumanImportContext::FMetaHumanImportContext(const FMetaHumanImportDescription & ImportDescription,const FSourceMetaHuman & SourceMetaHuman)
```

AST · строки 627–636

```
627 Инициализирует — : Context(ImportDescription.Report, FPaths::GetPath(ImportDescription.CharacterPath)), ImportDescription(ImportDescription), SourceMetaHuman(SourceMetaHuman)
632 Если (ImportDescription.Archive.IsValid())
634   Записывает в Context значение FImportContext(ImportDescription.Report, ImportDescription.Archive)
```

<a id="sym-505994"></a>

## UE::MetaHuman::FMetaHumanImportContext::Import

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 638 · function

```
TOptional<UObject * > UE::MetaHuman::FMetaHumanImportContext::Import()
```

AST · строки 638–857

```
640 Объявляет — FFormatNamedArguments Args;
641 Вызывает Args.Add(TEXT("MetaHumanName"), FText::FromString(ImportDescription.CharacterName))
647 Объявляет — FString DestinationCommonAssetPath = ImportDescription.DestinationPath / FImportPaths::CommonFolderName;
648 Объявляет — FString CharactersRootImportPath = ImportDescription.DestinationPath;
651 Если (ImportDescription.DestinationPath == FMetaHumanImportDescription::DefaultDestinationPath)
654   Объявляет — const UMetaHumanSDKSettings* ProjectSettings = GetDefault<UMetaHumanSDKSettings>();
655   Если (SourceMetaHuman.GetQualityLevel() == EMetaHumanQualityLevel::Cinematic)
657     Если (!ProjectSettings->CinematicImportPath.Path.IsEmpty())
660       Записывает в CharactersRootImportPath значение ProjectSettings->CinematicImportPath.Path
663   Иначе
663     Если (!ProjectSettings->OptimizedImportPath.Path.IsEmpty())
666       Записывает в CharactersRootImportPath значение ProjectSettings->OptimizedImportPath.Path
671 Если (OnImportStartedDelegate.IsBound() && !OnImportStartedDelegate.Execute(SourceMetaHuman))
673   Вызывает Context.AddMessage(ELogVerbosity::Error, LOCTEXT("OperationCancelledOverride", "The import operation was cancelled"))
674   Возвращает {}
677 Вызывает Args.Add(TEXT("DestinationCommonAssetPath"), FText::FromString(DestinationCommonAssetPath))
678 Вызывает Args.Add(TEXT("CharactersRootImportPath"), FText::FromString(CharactersRootImportPath))
680 Если (!(FPackageName::IsValidPath(DestinationCommonAssetPath) && FPackageName::IsValidPath(CharactersRootImportPath)))
682   Объявляет — FText ErrorMessage = FText::Format(LOCTEXT("InvalidImportRootError", "Attempting to import to an invalid root location. Please check your Import Paths in the MetaHuman SDK Project Settings.\n Common files import root: \"{DestinationCommonAssetPath}\", character files import root: \"{CharactersRootImportPath}\""), Args);
683   Вызывает Context.AddMessageWithMessageBox(ELogVerbosity::Error, ErrorMessage)
684   Возвращает {}
688 Объявляет — FString DestinationCharacterAssetPath{CharactersRootImportPath / ImportDescription.CharacterName};
689 Вызывает Args.Add(TEXT("ImportCharacterPath"), FText::FromString(ImportDescription.CharacterPath))
690 Если (ImportDescription.Archive)
692   Вызывает Args.Add(TEXT("ImportCharacterPath"), LOCTEXT("ArchiveFile", "Archive File"))
694 Вызывает Context.AddMessage(ELogVerbosity::Verbose, FText::Format(LOCTEXT("ImportOperationSummary", "Importing {MetaHumanName} from {ImportCharacterPath} to \"{DestinationCommonAssetPath}\", and \"{CharactersRootImportPath}\""), Args))
697 Объявляет — const FImportPaths ImportPaths(ImportDescription.CharacterPath, ImportDescription.SourcePath, DestinationCommonAssetPath, DestinationCharacterAssetPath);
700 Объявляет — const int MaxImportPathLength = FPlatformMisc::GetMaxPathLength() - 100;
701 Вызывает Args.Add(TEXT("DestinationCharacterFilePath"), FText::FromString(ImportPaths.DestinationCharacterFilePath))
702 Вызывает Args.Add(TEXT("MaxImportPathLength"), MaxImportPathLength)
703 Если (ImportPaths.DestinationCharacterFilePath.Len() > MaxImportPathLength)
705   Объявляет — FText ErrorMessage = FText::Format(LOCTEXT("ImportPathLengthError", "The requested import path {DestinationCharacterFilePath} is longer than {MaxImportPathLength} characters. Please set the Import Path in the MetaHuman SDK Project Settings to a shorter path, or move your project to a file location with a shorter path."), Args);
706   Вызывает Context.AddMessageWithMessageBox(ELogVerbosity::Error, ErrorMessage)
707   Возвращает {}
711 Объявляет — const TArray<FInstalledMetaHuman> InstalledMetaHumans = FInstalledMetaHuman::GetInstalledMetaHumans(ImportPaths.DestinationCharacterRootFilePath, ImportPaths.DestinationCommonFilePath);
712 Объявляет — const TSet<FString> IncompatibleCharacters = CheckVersionCompatibility(InstalledMetaHumans);
715 Объявляет — TSet<FString> InstalledMetaHumanNames;
716 Вызывает Algo::Transform(InstalledMetaHumans, InstalledMetaHumanNames, &FInstalledMetaHuman::GetName)
717 Объявляет — bool bIsNewCharacter = !InstalledMetaHumanNames.Contains(ImportDescription.CharacterName);
721 Объявляет — const TMap<FString, FMetaHumanAssetVersion> SourceFiles = Context.GetSourceFiles();
722 Если (SourceFiles.IsEmpty())
724   Возвращает {}
727 Объявляет — const FAssetOperations AssetOperations = DetermineAssetOperations(SourceFiles, ImportPaths);
729 Вызывает Args.Add(TEXT("NumAddOperations"), AssetOperations.Add.Num())
730 Вызывает Args.Add(TEXT("NumUpdateOperations"), AssetOperations.Replace.Num() + AssetOperations.Update.Num())
731 Вызывает Args.Add(TEXT("NumSkipOperations"), AssetOperations.Skip.Num())
732 Вызывает Context.AddMessage(ELogVerbosity::Verbose, FText::Format(LOCTEXT("AssetOperationsSummary", "Importing {MetaHumanName} with {NumAddOperations} new files added, {NumUpdateOperations} existing files updated, and {NumSkipOperations} files skipped based on the version of the assets present in the project."), Args))
735 Если (IncompatibleCharacters.Num() > 0 && !ImportDescription.bIsBatchImport && !AssetOperations.Update.IsEmpty())
737   Если (AutomationHandler)
739     Объявляет — TArray<FString> ToUpdate;
740     Перебор — for (const FAssetOperationPath& OperationPath : AssetOperations.Update)
742       Вызывает ToUpdate.Add(OperationPath.DestinationFile)
744     Если (!AutomationHandler->ShouldContinueWithBreakingMetaHumans(IncompatibleCharacters.Array(), ToUpdate))
746       Возвращает {}
749   Иначе
751     Объявляет — TSet<FString> AvailableMetaHumans;
752     Перебор — for (const FQuixelAccountMetaHumanEntry& Entry : ImportDescription.AccountMetaHumans)
754       Если (!Entry.bIsLegacy)
756         Вызывает AvailableMetaHumans.Add(Entry.Name)
759     Объявляет — EImportOperationUserResponse Response = DisplayUpgradeWarning(SourceMetaHuman, IncompatibleCharacters, InstalledMetaHumans, AvailableMetaHumans, AssetOperations);
761     Вызывает AnalyticsEvent(TEXT("ImportConflictResolved"), {{TEXT("Result"), Response == EImportOperationUserResponse::Cancel ? TEXT("Cancel") : (Response == EImportOperationUserResponse::BulkImport ? TEXT("BulkImport") : TEXT("OK"))}})
763     Если (Response == EImportOperationUserResponse::Cancel)
765       Вызывает Context.AddMessage(ELogVerbosity::Error, LOCTEXT("OperationCancelled", "The import operation was cancelled by the user"))
766       Возвращает {}
769     Если (Response == EImportOperationUserResponse::BulkImport && BulkImportHandler)
771       Объявляет — TArray<FString> ImportIds{ImportDescription.QuixelId};
772       Перебор — for (const FString& Name : IncompatibleCharacters)
774         Перебор — for (const FQuixelAccountMetaHumanEntry& Entry : ImportDescription.AccountMetaHumans)
777           Если (!Entry.bIsLegacy && Entry.Name == Name)
779             Вызывает ImportIds.Add(Entry.Id)
780             Выходит из ближайшего цикла или switch — break;
784       Вызывает BulkImportHandler->DoBulkImport(ImportIds)
785       Вызывает Context.AddMessage(ELogVerbosity::Warning, LOCTEXT("OperationReplacedWithBulkImport", "The import operation was replaced with a bulk import to update all MetaHumans in the scene"))
786       Возвращает {}
791 Объявляет — const FInstalledMetaHuman TargetMetaHuman(ImportDescription.CharacterName, ImportPaths.DestinationCharacterFilePath, ImportPaths.DestinationCommonFilePath);
794 Если (!bIsNewCharacter && ImportDescription.bWarnOnQualityChange)
796   Объявляет — const EMetaHumanQualityLevel SourceQualityLevel = SourceMetaHuman.GetQualityLevel();
797   Объявляет — const EMetaHumanQualityLevel TargetQualityLevel = TargetMetaHuman.GetQualityLevel();
798   Если (SourceQualityLevel != TargetQualityLevel)
800     Объявляет — const bool bContinue = DisplayQualityLevelChangeWarning(SourceQualityLevel, TargetQualityLevel);
801     Если (!bContinue)
803       Вызывает Context.AddMessage(ELogVerbosity::Error, LOCTEXT("OperationCancelled", "The import operation was cancelled by the user"))
804       Возвращает {}
810 Объявляет — FText ProgressBarMessage = FText::FromString((bIsNewCharacter ? TEXT("Importing : ") : TEXT("Re-Importing : ")) + ImportDescription.CharacterName);
811 Объявляет — TArray<FString> AssetDestinationPaths;
812 Вызывает AssetDestinationPaths.Add(ImportPaths.DestinationCommonAssetPath)
813 Вызывает AssetDestinationPaths.Add(ImportPaths.DestinationCharacterAssetPath)
814 Вызывает Context.CopyFiles(AssetOperations, AssetDestinationPaths, ProgressBarMessage)
817 Объявляет — const FString VersionFile = TEXT("VersionInfo.txt");
818 Объявляет — constexpr bool bIsOptional = true;
819 Вызывает CopySingleFile(ImportDescription.CharacterName / VersionFile, ImportPaths.DestinationCharacterFilePath / VersionFile, bIsOptional)
820 Вызывает CopySingleFile(TEXT("Common") / VersionFile, ImportPaths.DestinationCommonFilePath / VersionFile, bIsOptional)
823 Объявляет — const FString DnaFile = ImportDescription.CharacterName + TEXT(".dna");
824 Объявляет — const FString SourceAssetsFolder = TEXT("SourceAssets");
825 Вызывает CopySingleFile(ImportDescription.CharacterName / SourceAssetsFolder / DnaFile, ImportPaths.DestinationCharacterFilePath / SourceAssetsFolder / DnaFile, bIsOptional)
827 Если (SourceMetaHuman.IsUEFN())
830   Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
832   Если (UBlueprint* Blueprint = Cast<UBlueprint>(EditorAssetSubsystem->LoadAsset(TargetMetaHuman.GetRootAsset())))
834     Объявляет — TArray<UEdGraph*> Graphs;
835     Вызывает Blueprint->GetAllGraphs(Graphs)
837     Вызывает FBlueprintEditorUtils::RemoveGraphs(Blueprint, Graphs)
839     Если (!Blueprint->bBeingCompiled)
841       Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint, EBlueprintCompileOptions::SkipGarbageCollection)
844     Вызывает EditorAssetSubsystem->SaveLoadedAsset(Blueprint)
848 Если (OnImportEndedDelegate.IsBound() && !OnImportEndedDelegate.Execute(SourceMetaHuman, TargetMetaHuman))
850   Вызывает Context.AddMessage(ELogVerbosity::Error, FText::Format(LOCTEXT("ImportEndedError", "{MetaHumanName} has not been imported successfully."), Args))
851   Возвращает {}
854 Вызывает Context.AddMessage(ELogVerbosity::Display, FText::Format(LOCTEXT("ImportEndedSuccess", "{MetaHumanName} has been imported successfully."), Args))
856 Возвращает LoadObject<UObject>(nullptr, *TargetMetaHuman.GetRootAsset())
```

<a id="sym-505995"></a>

## UE::MetaHuman::FMetaHumanImport::Get

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 874 · function

```
TSharedPtr<FMetaHumanImport> UE::MetaHuman::FMetaHumanImport::Get()
```

AST · строки 874–881

```
876 Если (!MetaHumanImportInst.IsValid())
878   Записывает в MetaHumanImportInst значение MakeShareable(new FMetaHumanImport)
880 Возвращает MetaHumanImportInst
```

<a id="sym-505996"></a>

## UE::MetaHuman::FMetaHumanImport::SetAutomationHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 883 · function

```
void UE::MetaHuman::FMetaHumanImport::SetAutomationHandler(IMetaHumanImportAutomationHandler * Handler)
```

Выполняет присваивание AutomationHandler из Handler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 883–886

```
885 Записывает в AutomationHandler значение Handler
```

<a id="sym-505997"></a>

## UE::MetaHuman::FMetaHumanImport::SetBulkImportHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 888 · function

```
void UE::MetaHuman::FMetaHumanImport::SetBulkImportHandler(IMetaHumanBulkImportHandler * Handler)
```

Выполняет присваивание BulkImportHandler из Handler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 888–891

```
890 Записывает в BulkImportHandler значение Handler
```

<a id="sym-505998"></a>

## UE::MetaHuman::FMetaHumanImport::ImportMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 893 · function

```
TOptional<UObject * > UE::MetaHuman::FMetaHumanImport::ImportMetaHuman(const FMetaHumanImportDescription & ImportDescription) const
```

AST · строки 893–905

```
895 Вызывает AnalyticsEvent(TEXT("AssemblyImport"), {{TEXT("bIsQuixel"), ImportDescription.QuixelId.IsEmpty() ? TEXT("false") : TEXT("true")}})
897 Объявляет — const FSourceMetaHuman SourceMetaHuman = ImportDescription.Archive ? FSourceMetaHuman(ImportDescription.Archive.Get()) : FSourceMetaHuman(ImportDescription.CharacterPath, ImportDescription.CommonPath, ImportDescription.CharacterName);
898 Объявляет — FMetaHumanImportContext Context(ImportDescription, SourceMetaHuman);
899 Записывает в Context.AutomationHandler значение AutomationHandler
900 Записывает в Context.BulkImportHandler значение BulkImportHandler
901 Записывает в Context.OnImportEndedDelegate значение OnImportEndedDelegate
902 Записывает в Context.OnImportStartedDelegate значение OnImportStartedDelegate
903 Записывает в Context.OnShouldImportAssetOrFileDelegate значение OnShouldImportAssetOrFileDelegate
904 Возвращает Context.Import()
```

<a id="sym-505999"></a>

## UE::MetaHuman::FMetaHumanImport::ImportAssetGroup

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImport.cpp, строка 907 · function

```
TOptional<UObject * > UE::MetaHuman::FMetaHumanImport::ImportAssetGroup(const FAssetGroupImportDescription ImportDescription) const
```

AST · строки 907–918

```
909 Вызывает AnalyticsEvent(TEXT("AssetGroupImport"))
911 Объявляет — FAssetGroupImportContext Context(ImportDescription);
912 Если (!Context.Import())
914   Возвращает {}
916 Объявляет — FString RootAsset = ImportDescription.TargetRootAssetPath / FImportPaths::FilenameToAssetName(ImportDescription.Name);
917 Возвращает LoadObject<UObject>(nullptr, *RootAsset)
```

<a id="sym-506000"></a>

## UE::MetaHuman::Private::FromMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 63 · function

```
FMetaHumanData UE::MetaHuman::Private::FromMetaHuman(const FInstalledMetaHuman & MetaHuman)
```

AST · строки 63–66

```
65 Возвращает {FText::FromString(MetaHuman.GetName()), FText::FromString(UEVersionFromMhVersion(MetaHuman.GetVersion()))}
```

