# Записи 150001–151000

[По модулям](README.md) · [Предыдущий том](symbols-0150.md) · [Следующий том](symbols-0152.md)

<a id="sym-150001"></a>

## SSessionHistory::OnColumnVisibilitySettingsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistory.cpp, строка 200 · function

```
void SSessionHistory::OnColumnVisibilitySettingsChanged(const FColumnVisibilitySnapshot & ColumnSnapshot)
```

Передаёт управление ActivityListView->OnColumnVisibilitySettingsChanged с аргументами ColumnSnapshot. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает ActivityListView->OnColumnVisibilitySettingsChanged(ColumnSnapshot)
```

<a id="sym-150002"></a>

## SSessionHistory::GetSelectedActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistory.cpp, строка 205 · function

```
TSet<TSharedRef<FConcertSessionActivity>> SSessionHistory::GetSelectedActivities() const
```

AST · строки 205–213

```
207 Объявляет — TSet<TSharedRef<FConcertSessionActivity>> Activities;
208 Вызывает Algo::Transform(ActivityListView->GetSelectedActivities(), Activities, [&](TSharedPtr<FConcertSessionActivity> Activity) { return Activity.ToSharedRef(); })
212 Возвращает Activities
```

<a id="sym-150003"></a>

## SSessionHistory::GetSelectedActivities::__anon656fc0750202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistory.cpp, строка 209 · function

```
SSessionHistory::GetSelectedActivities::__anon656fc0750202(TSharedPtr<FConcertSessionActivity> Activity)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [&]
210 Возвращает Activity.ToSharedRef()
```

<a id="sym-150004"></a>

## SSessionHistory::OnSearchTextChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistory.cpp, строка 215 · function

```
void SSessionHistory::OnSearchTextChanged(const FText & InSearchText)
```

AST · строки 215–219

```
217 Записывает в SearchedText значение InSearchText
218 Вызывает SearchBox->SetError(ActivityListView->UpdateTextFilter(InSearchText))
```

<a id="sym-150005"></a>

## SSessionHistory::OnSearchTextCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistory.cpp, строка 221 · function

```
void SSessionHistory::OnSearchTextCommitted(const FText & InSearchText,ETextCommit::Type CommitType)
```

AST · строки 221–227

```
223 Если (!InSearchText.EqualTo(SearchedText))
225   Вызывает OnSearchTextChanged(InSearchText)
```

<a id="sym-150006"></a>

## SSessionHistory::HighlightSearchedText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistory.cpp, строка 229 · function

```
FText SSessionHistory::HighlightSearchedText() const
```

AST · строки 229–232

```
231 Возвращает SearchedText
```

<a id="sym-150007"></a>

## SSessionHistory::GetClientInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistory.cpp, строка 234 · function

```
TOptional<FConcertClientInfo> SSessionHistory::GetClientInfo(FGuid Guid) const
```

AST · строки 234–241

```
236 Если (const FConcertClientInfo* ClientInfo = EndpointClientInfoMap.Find(Guid))
238   Возвращает *ClientInfo
240 Возвращает {}
```

<a id="sym-150008"></a>

## SSessionHistoryWrapper::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Session/History/SSessionHistoryWrapper.cpp, строка 7 · function

```
void SSessionHistoryWrapper::Construct(const FArguments & InArgs,TSharedRef<FAbstractSessionHistoryController> InController)
```

AST · строки 7–14

```
9 Записывает в Controller значение InController
10 Операция — ChildSlot [ Controller->GetSessionHistory() ]
```

<a id="sym-150009"></a>

## UE::ConcertSharedSlate::SClientName::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SClientName.cpp, строка 21 · function

```
void UE::ConcertSharedSlate::SClientName::Construct(const FArguments & InArgs)
```

AST · строки 21–58

```
23 Записывает в ClientInfoAttribute значение InArgs._ClientInfo
24 Записывает в ParenthesisContentAttribute значение InArgs._ParenthesisContent
25 Вызывает check(ClientInfoAttribute.IsSet() || ClientInfoAttribute.IsBound())
27 Операция — ChildSlot [ SNew(SHorizontalBox) // The user "Avatar color" displayed as a small square colored by the user avatar color. +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(this, &SClientName::GetAvatarColor) .Image(FAppStyle::GetBrush("Icons.FilledCircle")) ] // The user "Display Name". +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(1, 0, 0, 0) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .ColorAndOpacity(FLinearColor(0.75f, 0.75f, 0.75f)) [ SNew(STextBlock) .Font(InArgs._Font) .Text(TAttribute<FText>::CreateSP(this, &SClientName::GetClientDisplayName)) .HighlightText(InArgs._HighlightText) ] ] ]
```

<a id="sym-150010"></a>

## UE::ConcertSharedSlate::SClientName::GetDisplayText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SClientName.cpp, строка 60 · function

```
FText UE::ConcertSharedSlate::SClientName::GetDisplayText(const FConcertClientInfo & Info,bool bDisplayAsLocalClient)
```

AST · строки 60–65

```
62 Возвращает bDisplayAsLocalClient ? GetDisplayText(Info, ParenthesesClientNameContent::LocalClient) : GetDisplayText(Info)
```

<a id="sym-150011"></a>

## UE::ConcertSharedSlate::SClientName::GetDisplayText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SClientName.cpp, строка 67 · function

```
FText UE::ConcertSharedSlate::SClientName::GetDisplayText(const FConcertClientInfo & Info,const FText & ParenthesesContent)
```

AST · строки 67–79

```
69 Если (!ParenthesesContent.IsEmpty())
71   Возвращает FText::Format( LOCTEXT("ClientDisplayNameFmt", "{0} ({1})"), FText::FromString(Info.DisplayName), ParenthesesContent )
78 Возвращает FText::FromString(Info.DisplayName)
```

<a id="sym-150012"></a>

## UE::ConcertSharedSlate::SClientName::GetClientDisplayName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SClientName.cpp, строка 81 · function

```
FText UE::ConcertSharedSlate::SClientName::GetClientDisplayName() const
```

AST · строки 81–90

```
83 Объявляет — const TOptional<FConcertClientInfo> ClientInfo = ClientInfoAttribute.Get();
84 Объявляет — const FText ParenthesesContent = ParenthesisContentAttribute.IsSet() || ParenthesisContentAttribute.IsBound() ? ParenthesisContentAttribute.Get() : FText::GetEmpty();
87 Возвращает ClientInfo ? GetDisplayText(*ClientInfo, ParenthesesContent) : LOCTEXT("Unavailable", "Unavailable")
```

<a id="sym-150013"></a>

## UE::ConcertSharedSlate::SClientName::GetAvatarColor

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SClientName.cpp, строка 92 · function

```
FSlateColor UE::ConcertSharedSlate::SClientName::GetAvatarColor() const
```

AST · строки 92–96

```
94 Объявляет — const TOptional<FConcertClientInfo> ClientInfo = ClientInfoAttribute.Get();
95 Возвращает ClientInfo ? ClientInfo->AvatarColor : FSlateColor(FLinearColor::Gray)
```

<a id="sym-150014"></a>

## UE::ConcertSharedSlate::HorizontalClientList::GetSortedClients

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SHorizontalClientList.cpp, строка 17 · function

```
TArray<FConcertSessionClientInfo> UE::ConcertSharedSlate::HorizontalClientList::GetSortedClients(const TConstArrayView<FGuid> & Clients,const ConcertSharedSlate::FGetOptionalClientInfo & GetClientInfoDelegate,const FClientSortPredicate & SortPredicate)
```

AST · строки 17–39

```
24 Объявляет — TArray<FConcertSessionClientInfo> ClientsToDisplay;
25 Перебор — for (const FGuid& Client : Clients)
27   Объявляет — const TOptional<FConcertClientInfo> ClientInfo = GetClientInfoDelegate.Execute(Client);
28   Объявляет — FConcertSessionClientInfo Info;
29   Записывает в Info.ClientEndpointId значение Client
30   Записывает в Info.ClientInfo значение ClientInfo ? *ClientInfo : FConcertClientInfo{ .DisplayName = TEXT("Unavailable") }
31   Вызывает ClientsToDisplay.Add(Info)
34 Вызывает ClientsToDisplay.Sort([&SortPredicate](const FConcertSessionClientInfo& Left, const FConcertSessionClientInfo& Right) { return SortPredicate.Execute(Left, Right); })
38 Возвращает ClientsToDisplay
```

<a id="sym-150015"></a>

## UE::ConcertSharedSlate::HorizontalClientList::GetSortedClients::__anonacb432040102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SHorizontalClientList.cpp, строка 35 · function

```
UE::ConcertSharedSlate::HorizontalClientList::GetSortedClients::__anonacb432040102(const FConcertSessionClientInfo& Left, const FConcertSessionClientInfo& Right)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [&SortPredicate]
36 Возвращает SortPredicate.Execute(Left, Right)
```

<a id="sym-150016"></a>

## UE::ConcertSharedSlate::SHorizontalClientList::GetDisplayString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SHorizontalClientList.cpp, строка 44 · function

```
TOptional<FString> UE::ConcertSharedSlate::SHorizontalClientList::GetDisplayString(const TConstArrayView<FGuid> & Clients,const FGetOptionalClientInfo & GetClientInfoDelegate,const FClientSortPredicate & SortPredicate,const FGetClientParenthesesContent & GetClientParenthesesContent)
```

AST · строки 44–63

```
51 Объявляет — const TArray<FConcertSessionClientInfo> ClientsToDisplay = HorizontalClientList::GetSortedClients(Clients, GetClientInfoDelegate, SortPredicate);
52 Если (!ClientsToDisplay.IsEmpty())
54   Возвращает {}
57 Возвращает FString::JoinBy(ClientsToDisplay, TEXT(", "), [&GetClientParenthesesContent](const FConcertSessionClientInfo& ClientInfo) { // GetSortedClients should return empty if GetSortedClients is invalid const FText ParenthesesContent = EvaluateGetClientParenthesesContent(GetClientParenthesesContent, ClientInfo.ClientEndpointId); return SClientName::GetDisplayText(ClientInfo.ClientInfo, ParenthesesContent).ToString(); })
```

<a id="sym-150017"></a>

## UE::ConcertSharedSlate::SHorizontalClientList::GetDisplayString::__anonacb432040202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SHorizontalClientList.cpp, строка 58 · function

```
UE::ConcertSharedSlate::SHorizontalClientList::GetDisplayString::__anonacb432040202(const FConcertSessionClientInfo& ClientInfo)
```

Лямбда AST · строки 58–62

```
57 Захват лямбды — [&GetClientParenthesesContent]
60 Объявляет — const FText ParenthesesContent = EvaluateGetClientParenthesesContent(GetClientParenthesesContent, ClientInfo.ClientEndpointId);
61 Возвращает SClientName::GetDisplayText(ClientInfo.ClientInfo, ParenthesesContent).ToString()
```

<a id="sym-150018"></a>

## UE::ConcertSharedSlate::SHorizontalClientList::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SHorizontalClientList.cpp, строка 65 · function

```
void UE::ConcertSharedSlate::SHorizontalClientList::Construct(const FArguments & InArgs)
```

AST · строки 65–100

```
67 Записывает в GetClientParenthesesContentDelegate значение InArgs._GetClientParenthesesContent
68 Записывает в GetClientInfoDelegate значение InArgs._GetClientInfo
69 Записывает в SortPredicateDelegate значение InArgs._SortPredicate.IsBound() ? InArgs._SortPredicate : FClientSortPredicate::CreateLambda([this](const FConcertSessionClientInfo& Left, const FConcertSessionClientInfo& Right) { return SortSpecifiedParenthesesFirstThenThenAlphabetical( Left, Right, GetClientParenthesesContentDelegate, ParenthesesClientNameContent::LocalClient ); })
78 Записывает в ShouldDisplayAvatarColorAttribute значение InArgs._DisplayAvatarColor
79 Записывает в HighlightTextAttribute значение InArgs._HighlightText
81 Записывает в NameFont значение InArgs._Font
83 Вызывает check(GetClientInfoDelegate.IsBound())
85 Операция — ChildSlot [ SAssignNew(WidgetSwitcher, SWidgetSwitcher) .WidgetIndex(0) +SWidgetSwitcher::Slot() [ InArgs._EmptyListSlot.Widget ] +SWidgetSwitcher::Slot() [ SAssignNew(ScrollBox, SScrollBox) .Orientation(Orient_Horizontal) .ToolTipText(InArgs._ListToolTipText) ] ]
```

<a id="sym-150019"></a>

## UE::ConcertSharedSlate::SHorizontalClientList::Construct::__anonacb432040302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SHorizontalClientList.cpp, строка 72 · function

```
UE::ConcertSharedSlate::SHorizontalClientList::Construct::__anonacb432040302(const FConcertSessionClientInfo& Left, const FConcertSessionClientInfo& Right)
```

Лямбда AST · строки 72–76

```
71 Захват лямбды — [this]
73 Возвращает SortSpecifiedParenthesesFirstThenThenAlphabetical( Left, Right, GetClientParenthesesContentDelegate, ParenthesesClientNameContent::LocalClient )
```

<a id="sym-150020"></a>

## UE::ConcertSharedSlate::SHorizontalClientList::RefreshList

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SHorizontalClientList.cpp, строка 102 · function

```
void UE::ConcertSharedSlate::SHorizontalClientList::RefreshList(const TConstArrayView<FGuid> & Clients) const
```

AST · строки 102–146

```
104 Вызывает ScrollBox->ClearChildren()
106 Если (Clients.IsEmpty())
108   Вызывает WidgetSwitcher->SetActiveWidgetIndex(0)
109   Завершает вызов без значения
111 Вызывает WidgetSwitcher->SetActiveWidgetIndex(1)
113 Объявляет — const TArray<FConcertSessionClientInfo> ClientsToDisplay = HorizontalClientList::GetSortedClients(Clients, GetClientInfoDelegate, SortPredicateDelegate);
114 Объявляет — bool bIsFirst = true;
115 Перебор — for (const FConcertSessionClientInfo& Info : ClientsToDisplay)
117   Если (!bIsFirst)
119     Операция — ScrollBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(-1, 1, 0, 0) [ SNew(STextBlock) .Text(LOCTEXT("Comma", ", ")) .Font(NameFont) ]
130   Объявляет — const FGuid& EndpointId = Info.ClientEndpointId;
131   Объявляет — const auto GetParenthesesContent = [this, EndpointId]() { return EvaluateGetClientParenthesesContent(GetClientParenthesesContentDelegate, EndpointId); };
135   Операция — ScrollBox->AddSlot() [ SNew(SClientName) .ClientInfo_Lambda([this, EndpointId](){ return GetClientInfoDelegate.Execute(EndpointId); }) .ParenthesisContent_Lambda(GetParenthesesContent) .DisplayAvatarColor(ShouldDisplayAvatarColorAttribute) .HighlightText(HighlightTextAttribute) .Font(NameFont) ]
144   Записывает в bIsFirst значение false
```

<a id="sym-150021"></a>

## UE::ConcertSharedSlate::SHorizontalClientList::RefreshList::__anonacb432040402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SHorizontalClientList.cpp, строка 132 · function

```
UE::ConcertSharedSlate::SHorizontalClientList::RefreshList::__anonacb432040402()
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [this, EndpointId]
133 Возвращает EvaluateGetClientParenthesesContent(GetClientParenthesesContentDelegate, EndpointId)
```

<a id="sym-150022"></a>

## UE::ConcertSharedSlate::SHorizontalClientList::RefreshList::__anonacb432040502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SHorizontalClientList.cpp, строка 138 · function

```
UE::ConcertSharedSlate::SHorizontalClientList::RefreshList::__anonacb432040502()
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [this, EndpointId]
138 Возвращает GetClientInfoDelegate.Execute(EndpointId)
```

<a id="sym-150023"></a>

## UE::ConcertSharedSlate::SLocalClientName::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SLocalClientName.cpp, строка 12 · function

```
void UE::ConcertSharedSlate::SLocalClientName::Construct(const FArguments & InArgs)
```

AST · строки 12–23

```
14 Операция — ChildSlot [ SNew(SClientName) .ClientInfo(InArgs._DisplayInfo) .ParenthesisContent(ParenthesesClientNameContent::LocalClient) .DisplayAvatarColor(InArgs._DisplayAvatarColor) .HighlightText(InArgs._HighlightText) .Font(InArgs._Font) ]
```

<a id="sym-150024"></a>

## UE::ConcertSharedSlate::SRemoteClientName::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SRemoteClientName.cpp, строка 12 · function

```
void UE::ConcertSharedSlate::SRemoteClientName::Construct(const FArguments & InArgs)
```

AST · строки 12–24

```
14 Записывает в ClientDisplayInfo значение InArgs._DisplayInfo
16 Операция — ChildSlot [ SNew(SClientName) .ClientInfo(this, &SRemoteClientName::GetClientInfo) .DisplayAvatarColor(InArgs._DisplayAvatarColor) .HighlightText(InArgs._HighlightText) .Font(InArgs._Font) ]
```

<a id="sym-150025"></a>

## UE::ConcertSharedSlate::SRemoteClientName::GetClientInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Private/Widgets/Client/SRemoteClientName.cpp, строка 26 · function

```
TOptional<FConcertClientInfo> UE::ConcertSharedSlate::SRemoteClientName::GetClientInfo() const
```

AST · строки 26–37

```
28 Объявляет — const TOptional<FConcertClientInfo> NewInfo = ClientDisplayInfo.IsBound() ? ClientDisplayInfo.Get() : TOptional<FConcertClientInfo>{};
32 Если (NewInfo)
34   Записывает в LastKnownClientInfo значение NewInfo
36 Возвращает LastKnownClientInfo
```

<a id="sym-150026"></a>

## FConcertFrontendStyle::Initialize

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertFrontendStyle.h, строка 15 · prototype

```
UE_API void FConcertFrontendStyle::Initialize()
```

[Разбор связанной реализации](symbols-0150.md#sym-149044)

<a id="sym-150027"></a>

## FConcertFrontendStyle::Shutdown

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertFrontendStyle.h, строка 16 · prototype

```
UE_API void FConcertFrontendStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0150.md#sym-149045)

<a id="sym-150028"></a>

## FConcertFrontendStyle::Get

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertFrontendStyle.h, строка 18 · prototype

```
UE_API TSharedPtr<class ISlateStyle> FConcertFrontendStyle::Get()
```

[Разбор связанной реализации](symbols-0150.md#sym-149046)

<a id="sym-150029"></a>

## FConcertFrontendStyle::GetStyleSetName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertFrontendStyle.h, строка 20 · prototype

```
UE_API FName FConcertFrontendStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0150.md#sym-149043)

<a id="sym-150030"></a>

## FConcertFrontendStyle::InContent

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertFrontendStyle.h, строка 24 · prototype

```
UE_API FString FConcertFrontendStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0150.md#sym-149042)

<a id="sym-150031"></a>

## ConcertFrontendUtils::SyncArraysByPredicate

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertFrontendUtils.h, строка 28 · function

```
void ConcertFrontendUtils::SyncArraysByPredicate(TArray<TSharedPtr<ItemType>> & InOutArray,TArray<TSharedPtr<ItemType>> && InNewArray,const PredFactoryType & InPredFactory)
```

AST · строки 28–61

```
30 Если (InOutArray.Num() == 0)
33   Записывает в InOutArray значение MoveTempIfPossible(InNewArray)
35 Иначе
38   Перебор — for (TSharedPtr<ItemType>& NewItem : InNewArray)
40     Объявляет — TSharedPtr<ItemType>* ExistingItemPtr = InOutArray.FindByPredicate(InPredFactory(NewItem));
41     Если (ExistingItemPtr)
43       Записывает в **ExistingItemPtr значение *NewItem
45     Иначе
47       Вызывает InOutArray.Add(NewItem)
51   Цикл — for (auto ExistingItemIt = InOutArray.CreateIterator(); ExistingItemIt; ++ExistingItemIt)
53     Объявляет — TSharedPtr<ItemType>* NewItemPtr = InNewArray.FindByPredicate(InPredFactory(*ExistingItemIt));
54     Если (!NewItemPtr)
56       Вызывает ExistingItemIt.RemoveCurrent()
57       Переходит к следующей итерации — continue;
```

<a id="sym-150032"></a>

## ConcertFrontendUtils::DeepCopyArray

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertFrontendUtils.h, строка 64 · function

```
TArray<TSharedPtr<ItemType>> ConcertFrontendUtils::DeepCopyArray(const TArray<TSharedPtr<ItemType>> & InArray)
```

AST · строки 64–75

```
66 Объявляет — TArray<TSharedPtr<ItemType>> ArrayCopy;
68 Вызывает ArrayCopy.Reserve(InArray.Num())
69 Перебор — for (const TSharedPtr<ItemType>& Item : InArray)
71   Вызывает ArrayCopy.Add(MakeShared<ItemType>(*Item))
74 Возвращает ArrayCopy
```

<a id="sym-150033"></a>

## ConcertFrontendUtils::DeepCopyArrayAndClearSource

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertFrontendUtils.h, строка 78 · function

```
TArray<TSharedPtr<ItemType>> ConcertFrontendUtils::DeepCopyArrayAndClearSource(TArray<TSharedPtr<ItemType>> & InOutArray)
```

AST · строки 78–83

```
80 Объявляет — TArray<TSharedPtr<ItemType>> ArrayCopy = DeepCopyArray(InOutArray);
81 Вызывает InOutArray.Reset()
82 Возвращает ArrayCopy
```

<a id="sym-150034"></a>

## ConcertFrontendUtils::GetExpandableAreaBorderImage

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertFrontendUtils.h, строка 86 · function

```
const FSlateBrush * ConcertFrontendUtils::GetExpandableAreaBorderImage(const SExpandableArea & Area)
```

AST · строки 86–93

```
88 Если (Area.IsTitleHovered())
90   Возвращает Area.IsExpanded() ? FConcertFrontendStyle::Get()->GetBrush("DetailsView.CategoryTop_Hovered") : FConcertFrontendStyle::Get()->GetBrush("DetailsView.CollapsedCategory_Hovered")
92 Возвращает Area.IsExpanded() ? FConcertFrontendStyle::Get()->GetBrush("DetailsView.CategoryTop") : FConcertFrontendStyle::Get()->GetBrush("DetailsView.CollapsedCategory")
```

<a id="sym-150035"></a>

## ConcertFrontendUtils::FormatRelativeTime

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertFrontendUtils.h, строка 95 · function

```
FText ConcertFrontendUtils::FormatRelativeTime(const FDateTime & EventTime,const FDateTime * CurrTime=nullptr)
```

AST · строки 95–129

```
97 Объявляет — FTimespan TimeSpan = (CurrTime ? *CurrTime : FDateTime::UtcNow()) - EventTime;
98 Объявляет — int32 Days = TimeSpan.GetDays();
99 Объявляет — int32 Hours = TimeSpan.GetHours();
101 Если (Days >= 1)
103   Возвращает Hours > 0 ? FText::Format(LOCTEXT("DaysHours", "{0} {0}|plural(one=Day,other=Days), {1} {1}|plural(one=Hour,other=Hours) Ago"), Days, Hours) : FText::Format(LOCTEXT("Days", "{0} {0}|plural(one=Day,other=Days) Ago"), Days)
108 Объявляет — int32 Minutes = TimeSpan.GetMinutes();
109 Если (Hours >= 1)
111   Возвращает Minutes > 0 ? FText::Format(LOCTEXT("HoursMins", "{0} {0}|plural(one=Hour,other=Hours), {1} {1}|plural(one=Minute,other=Minutes) Ago"), Hours, Minutes) : FText::Format(LOCTEXT("Hours", "{0} {0}|plural(one=Hour,other=Hours) Ago"), Hours)
116 Объявляет — int32 Seconds = TimeSpan.GetSeconds();
117 Если (Minutes >= 1)
119   Возвращает Seconds > 0 ? FText::Format(LOCTEXT("MinsSecs", "{0} {0}|plural(one=Minute,other=Minutes), {1} {1}|plural(one=Second,other=Seconds) Ago"), Minutes, Seconds) : FText::Format(LOCTEXT("Mins", "{0} {0}|plural(one=Minute,other=Minutes) Ago"), Minutes, Seconds)
124 Если (Seconds >= 1)
126   Возвращает FText::Format(LOCTEXT("Secs", "{0} {0}|plural(one=Second,other=Seconds) Ago"), Seconds)
128 Возвращает LOCTEXT("Now", "Now")
```

<a id="sym-150036"></a>

## ConcertFrontendUtils::FormatTime

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertFrontendUtils.h, строка 131 · function

```
FText ConcertFrontendUtils::FormatTime(const FDateTime & Time,ETimeFormat TimeFormat,const FDateTime * CurrTime=nullptr)
```

AST · строки 131–136

```
133 Возвращает TimeFormat == ETimeFormat::Relative ? FormatRelativeTime(Time, CurrTime) : FText::AsDateTime(Time)
```

<a id="sym-150037"></a>

## ConcertFrontendUtils::CreateViewOptionsComboButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertFrontendUtils.h, строка 138 · function

```
TSharedRef<SComboButton> ConcertFrontendUtils::CreateViewOptionsComboButton(FOnGetContent GetMenuContentDelegate)
```

AST · строки 138–150

```
140 Возвращает SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") .OnGetMenuContent(MoveTemp(GetMenuContentDelegate)) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ]
```

<a id="sym-150038"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertHeaderRowUtils.h, строка 23 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_OneParam(FSaveColumnVisibilitySnapshot,const FColumnVisibilitySnapshot &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FSaveColumnVisibilitySnapshot,const FColumnVisibilitySnapshot &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-150039"></a>

## UE::ConcertSharedSlate::MakeTableContextMenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertHeaderRowUtils.h, строка 26 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::MakeTableContextMenu(const TSharedRef<SHeaderRow> & HeaderRow,TMap<FName,bool> ColumnsVisibleByDefault={},bool bDefaultVisibility=true)
```

[Разбор связанной реализации](symbols-0150.md#sym-149047)

Комментарий исходника

```
Util function that can be directly fed into SListView::OnContextMenuOpening
```

<a id="sym-150040"></a>

## UE::ConcertSharedSlate::AddDefaultControlEntries

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertHeaderRowUtils.h, строка 31 · prototype

```
void UE::ConcertSharedSlate::AddDefaultControlEntries(const TSharedRef<SHeaderRow> & HeaderRow,FMenuBuilder & MenuBuilder,TMap<FName,bool> ColumnsVisibleByDefault,bool bDefaultVisibility=true)
```

[Разбор связанной реализации](symbols-0150.md#sym-149048)

Комментарий исходника

```
Adds an entry for "Show all", "Hide all", and "Restore column visibility".
```

<a id="sym-150041"></a>

## UE::ConcertSharedSlate::AddEntriesForShowingHiddenRows

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertHeaderRowUtils.h, строка 38 · prototype

```
void UE::ConcertSharedSlate::AddEntriesForShowingHiddenRows(const TSharedRef<SHeaderRow> & HeaderRow,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0150.md#sym-149055)

Комментарий исходника

```
Inspects the hidden rows on the header row and an entry for showing each hidden column.
@param HeaderRow To retrieve column information
@param MenuBuilder Where to add the menu entries
```

<a id="sym-150042"></a>

## UE::ConcertSharedSlate::SnapshotColumnVisibilityState

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertHeaderRowUtils.h, строка 41 · prototype

```
FColumnVisibilitySnapshot UE::ConcertSharedSlate::SnapshotColumnVisibilityState(const TSharedRef<SHeaderRow> & HeaderRow)
```

[Разбор связанной реализации](symbols-0150.md#sym-149059)

Комментарий исходника

```
Exports the visibility state of each column so it can be restore later
```

<a id="sym-150043"></a>

## UE::ConcertSharedSlate::RestoreColumnVisibilityState

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertHeaderRowUtils.h, строка 43 · prototype

```
void UE::ConcertSharedSlate::RestoreColumnVisibilityState(const TSharedRef<SHeaderRow> & HeaderRow,const FColumnVisibilitySnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-0150.md#sym-149060)

Комментарий исходника

```
Restores the column visibilities from an exported state
```

<a id="sym-150044"></a>

## UE::ConcertSharedSlate::FColumnVisibilityTransaction::FColumnVisibilityTransaction

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertHeaderRowUtils.h, строка 53 · prototype

```
UE::ConcertSharedSlate::FColumnVisibilityTransaction::FColumnVisibilityTransaction(TWeakPtr<SHeaderRow> HeaderRow=nullptr)
```

[Разбор связанной реализации](symbols-0150.md#sym-149061)

<a id="sym-150045"></a>

## UE::ConcertSharedSlate::FColumnVisibilityTransaction::SetHeaderRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertHeaderRowUtils.h, строка 54 · prototype

```
FColumnVisibilityTransaction & UE::ConcertSharedSlate::FColumnVisibilityTransaction::SetHeaderRow(TWeakPtr<SHeaderRow> InHeaderRow)
```

[Разбор связанной реализации](symbols-0150.md#sym-149062)

<a id="sym-150046"></a>

## UE::ConcertSharedSlate::FColumnVisibilityTransaction::SaveVisibilityAndSet

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertHeaderRowUtils.h, строка 56 · prototype

```
FColumnVisibilityTransaction & UE::ConcertSharedSlate::FColumnVisibilityTransaction::SaveVisibilityAndSet(FName ColumnId,bool bShouldBeVisible)
```

[Разбор связанной реализации](symbols-0150.md#sym-149063)

<a id="sym-150047"></a>

## UE::ConcertSharedSlate::FColumnVisibilityTransaction::ResetToSavedVisibilities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/ConcertHeaderRowUtils.h, строка 58 · prototype

```
void UE::ConcertSharedSlate::FColumnVisibilityTransaction::ResetToSavedVisibilities(bool bOnlyResetIfNotOverriden=true)
```

[Разбор связанной реализации](symbols-0150.md#sym-149064)

Комментарий исходника

```
@param bOnlyResetIfNotOverriden Only reset to the old visibilities if none has changed from the saved state (i.e. user changed it during the operation)
```

<a id="sym-150048"></a>

## IConcertSharedSlateModule::Get

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/IConcertSharedSlateModule.h, строка 16 · function

```
IConcertSharedSlateModule & IConcertSharedSlateModule::Get()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static const FName ModuleName = TEXT("ConcertSharedSlate");
19 Возвращает FModuleManager::Get().GetModuleChecked<IConcertSharedSlateModule>(ModuleName)
```

<a id="sym-150049"></a>

## UE::ConcertSharedSlate::IItemSourceModel::GetDisplayInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/IItemSourceModel.h, строка 76 · prototype

```
FSourceDisplayInfo UE::ConcertSharedSlate::IItemSourceModel::GetDisplayInfo() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150050"></a>

## UE::ConcertSharedSlate::IItemSourceModel::GetNumSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/IItemSourceModel.h, строка 80 · function

```
uint32 UE::ConcertSharedSlate::IItemSourceModel::GetNumSelectableItems() const
```

AST · строки 80–80

```
80 Возвращает 0
```

<a id="sym-150051"></a>

## UE::ConcertSharedSlate::IItemSourceModel::EnumerateSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/IItemSourceModel.h, строка 83 · prototype

```
void UE::ConcertSharedSlate::IItemSourceModel::EnumerateSelectableItems(TFunctionRef<EBreakBehavior (const TItemType & SelectableOption)> Delegate) const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150052"></a>

## UE::ConcertSharedSlate::IItemSourceModel::HasOptions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/IItemSourceModel.h, строка 86 · function

```
bool UE::ConcertSharedSlate::IItemSourceModel::HasOptions() const
```

AST · строки 86–91

```
88 Объявляет — bool bHasAnItem = false;
89 Вызывает EnumerateSelectableItems([&bHasAnItem](const auto&){ bHasAnItem = true; return EBreakBehavior::Break; })
90 Возвращает bHasAnItem
```

<a id="sym-150053"></a>

## UE::ConcertSharedSlate::IItemSourceModel::HasOptions::__anon2a65cf190102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/IItemSourceModel.h, строка 89 · function

```
UE::ConcertSharedSlate::IItemSourceModel::HasOptions::__anon2a65cf190102(const auto&)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [&bHasAnItem]
89 Записывает в bHasAnItem значение true
89 Возвращает EBreakBehavior::Break
```

<a id="sym-150054"></a>

## UE::ConcertSharedSlate::IItemSourceModel::GetSelectableItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/IItemSourceModel.h, строка 95 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<TItemType> UE::ConcertSharedSlate::IItemSourceModel::GetSelectableItems()
```

AST · строки 95–104

```
97 Объявляет — TArray<TItemType> Result;
98 Вызывает EnumerateSelectableItems([&Result](const TItemType& SelectableOption) { Result.Add(SelectableOption); return EBreakBehavior::Continue; })
103 Возвращает Result
```

<a id="sym-150055"></a>

## UE::ConcertSharedSlate::IItemSourceModel::GetSelectableItems::__anon2a65cf190202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/IItemSourceModel.h, строка 99 · function

```
UE::ConcertSharedSlate::IItemSourceModel::GetSelectableItems::__anon2a65cf190202(const TItemType& SelectableOption)
```

Лямбда AST · строки 99–102

```
98 Захват лямбды — [&Result]
100 Вызывает Result.Add(SelectableOption)
101 Возвращает EBreakBehavior::Continue
```

<a id="sym-150056"></a>

## UE::ConcertSharedSlate::IItemSourceModel::~IItemSourceModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/IItemSourceModel.h, строка 107 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE::ConcertSharedSlate::IItemSourceModel::~IItemSourceModel()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150057"></a>

## UE::ConcertSharedSlate::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 33 · prototype

```
UE::ConcertSharedSlate::ENUM_CLASS_FLAGS(EItemPickerFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-150058"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 41 · prototype

```
UE::ConcertSharedSlate::FSourceModelBuilders::DECLARE_DELEGATE_OneParam(FOnItemsSelected,TArray<TItemType>)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemsSelected,TArray<TItemType>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-150059"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 42 · prototype

```
UE::ConcertSharedSlate::FSourceModelBuilders::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsItemSelected,const TItemType & Item)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsItemSelected,const TItemType & Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150060"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 43 · prototype

```
UE::ConcertSharedSlate::FSourceModelBuilders::DECLARE_DELEGATE_RetVal_OneParam(FString,FGetItemDisplayString,const TItemType & Item)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FGetItemDisplayString,const TItemType & Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150061"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 44 · prototype

```
UE::ConcertSharedSlate::FSourceModelBuilders::DECLARE_DELEGATE_RetVal_OneParam(FSlateIcon,FGetItemIcon,const TItemType & Item)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FSlateIcon,FGetItemIcon,const TItemType & Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150062"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::FItemPickerArgs::FItemPickerArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 68 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::FItemPickerArgs::FItemPickerArgs(FOnItemsSelected OnObjectsSelected,FGetItemDisplayString GetItemDisplayString,FGetItemIcon GetItemIcon={},FIsItemSelected IsItemSelected={},TAttribute<bool> IsEnabledAttribute={},TAttribute<FText> DisabledToolTipAttribute={},EItemPickerFlags Flags=EItemPickerFlags::None)
```

AST · строки 68–86

```
77 Инициализирует — : OnItemsSelected(MoveTemp(OnObjectsSelected)) , GetItemDisplayString(MoveTemp(GetItemDisplayString)) , GetItemIcon(MoveTemp(GetItemIcon)) , IsItemSelected(MoveTemp(IsItemSelected)) , IsEnabledAttribute(MoveTemp(IsEnabledAttribute)) , DisabledToolTipAttribute(MoveTemp(DisabledToolTipAttribute)) , Flags(Flags)
85 Вызывает check(this->OnItemsSelected.IsBound() && this->GetItemDisplayString.IsBound())
```

<a id="sym-150063"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::BuildCategory

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 90 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::FSourceModelBuilders::BuildCategory(const TSourceSelectionCategory<TItemType> & Category,const FItemPickerArgs & Args)
```

[Разбор связанной реализации](symbols-0151.md#sym-150070)

Комментарий исходника

```
Builds a combo button where each entry corresponds to one IItemSourceModel. If there is only one option, the option is inlined by calling MakeStandaloneWidget.
```

<a id="sym-150064"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 98 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget(TSharedRef<IItemSourceModel<TItemType>> Source,FItemPickerArgs Args,FSlateIcon Icon)
```

[Разбор связанной реализации](symbols-0151.md#sym-150074)

Комментарий исходника

```
Creates a combo button inlining the source model. 

This is the inlined case of when a category only contains one item source.
Used by BuildCategory.
```

<a id="sym-150065"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::AddOptionToMenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 101 · prototype

```
void UE::ConcertSharedSlate::FSourceModelBuilders::AddOptionToMenu(TSharedRef<IItemSourceModel<TItemType>> Option,FItemPickerArgs Args,FBaseMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0151.md#sym-150080)

Комментарий исходника

```
Adds the option to a context-menu
```

<a id="sym-150066"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 105 · prototype

```
void UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu(const TSharedRef<IItemSourceModel<TItemType>> & Source,const FItemPickerArgs & Args,FBaseMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0151.md#sym-150085)

<a id="sym-150067"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::BuildMenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 107 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::FSourceModelBuilders::BuildMenu(const TArray<TAttribute<TSharedPtr<IItemSourceModel<TItemType>>>> & Options,TArray<TSourceSelectionCategory<TItemType>> SubCategories,const FItemPickerArgs & Args)
```

[Разбор связанной реализации](symbols-0151.md#sym-150092)

<a id="sym-150068"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::NeedsSeparationFromOtherItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 108 · prototype

```
bool UE::ConcertSharedSlate::FSourceModelBuilders::NeedsSeparationFromOtherItems(const TSharedRef<IItemSourceModel<TItemType>> & Option,const FItemPickerArgs & Args)
```

[Разбор связанной реализации](symbols-0151.md#sym-150094)

<a id="sym-150069"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::AddSubCategoryToMenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 110 · prototype

```
void UE::ConcertSharedSlate::FSourceModelBuilders::AddSubCategoryToMenu(const TSourceSelectionCategory<TItemType> & Category,const FItemPickerArgs & Args,FBaseMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0151.md#sym-150095)

<a id="sym-150070"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::BuildCategory

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 120 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::FSourceModelBuilders::BuildCategory(const TSourceSelectionCategory<TItemType> & Category,const FItemPickerArgs & Args)
```

AST · строки 120–149

```
122 Если (!ensure(!Category.Options.IsEmpty()) || !ensure(Args.OnItemsSelected.IsBound()))
124   Возвращает SNullWidget::NullWidget
127 Если (Category.Options.Num() == 1 && Category.SubCategories.Num() == 0)
129   Объявляет — const TSharedPtr<IItemSourceModel<TItemType>> Model = Category.Options[0].Get();
130   Возвращает ensure(Model) ? MakeStandaloneWidget(Model.ToSharedRef(), Args, Category.DisplayInfo.Icon) : SNullWidget::NullWidget
133 Возвращает SNew(SPositiveActionButton) .Text(Category.DisplayInfo.Label) .ToolTipText_Lambda([ToolTipText = Category.DisplayInfo.ToolTip, DisabledToolTipAttribute = Args.DisabledToolTipAttribute, IsEnabled = Args.IsEnabledAttribute]() { const bool bIsEnabled = !(IsEnabled.IsBound() || IsEnabled.IsSet()) || IsEnabled.Get(); const bool bHasDisabledText = DisabledToolTipAttribute.IsBound() || DisabledToolTipAttribute.IsSet(); return bIsEnabled ? ToolTipText : bHasDisabledText ? DisabledToolTipAttribute.Get() : FText::GetEmpty(); }) .Icon(Category.DisplayInfo.Icon.IsSet() ? Category.DisplayInfo.Icon.GetOptionalIcon() : FAppStyle::Get().GetBrush("Icons.Plus")) .IsEnabled_Lambda([IsEnabled = Args.IsEnabledAttribute](){ return !(IsEnabled.IsBound() || IsEnabled.IsSet()) || IsEnabled.Get(); }) .OnGetMenuContent_Lambda([Options = Category.Options, SubCategories = Category.SubCategories, Args]() { return BuildMenu(Options, SubCategories, Args); })
```

<a id="sym-150071"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::BuildCategory::__anonf273a9fb0102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 136 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::BuildCategory::__anonf273a9fb0102()
```

Лямбда AST · строки 136–142

```
135 Захват лямбды — [ToolTipText = Category.DisplayInfo.ToolTip, DisabledToolTipAttribute = Args.DisabledToolTipAttribute, IsEnabled = Args.IsEnabledAttribute]
137 Объявляет — const bool bIsEnabled = !(IsEnabled.IsBound() || IsEnabled.IsSet()) || IsEnabled.Get();
138 Объявляет — const bool bHasDisabledText = DisabledToolTipAttribute.IsBound() || DisabledToolTipAttribute.IsSet();
139 Возвращает bIsEnabled ? ToolTipText : bHasDisabledText ? DisabledToolTipAttribute.Get() : FText::GetEmpty()
```

<a id="sym-150072"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::BuildCategory::__anonf273a9fb0202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 144 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::BuildCategory::__anonf273a9fb0202()
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [IsEnabled = Args.IsEnabledAttribute]
144 Возвращает !(IsEnabled.IsBound() || IsEnabled.IsSet()) || IsEnabled.Get()
```

<a id="sym-150073"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::BuildCategory::__anonf273a9fb0302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 146 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::BuildCategory::__anonf273a9fb0302()
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [Options = Category.Options, SubCategories = Category.SubCategories, Args]
147 Возвращает BuildMenu(Options, SubCategories, Args)
```

<a id="sym-150074"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 153 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget(TSharedRef<IItemSourceModel<TItemType>> Source,FItemPickerArgs Args,FSlateIcon Icon)
```

AST · строки 153–197

```
155 Объявляет — const FSourceDisplayInfo DisplayInfo = Source->GetDisplayInfo();
156 Объявляет — const FSlateBrush* IconBrush = DisplayInfo.Icon.IsSet() ? DisplayInfo.Icon.GetOptionalIcon() : FAppStyle::Get().GetBrush("Icons.Plus");
158 Объявляет — const auto GetToolTipText = [ToolTipText = DisplayInfo.ToolTip, DisabledToolTipAttribute = Args.DisabledToolTipAttribute, IsEnabled = Args.IsEnabledAttribute]() { const bool bIsEnabled = !(IsEnabled.IsBound() || IsEnabled.IsSet()) || IsEnabled.Get(); const bool bHasDisabledText = DisabledToolTipAttribute.IsBound() || DisabledToolTipAttribute.IsSet(); return bIsEnabled ? ToolTipText : bHasDisabledText ? DisabledToolTipAttribute.Get() : FText::GetEmpty(); };
167 Выбор ветви — switch (DisplayInfo.SourceType)
169   Ветка ESourceType::ShowAsToggleButtonList
169     Операция — [[fallthrough]];
170   Ветка ESourceType::ShowAsList
171     Возвращает SNew(SPositiveActionButton) .Text(DisplayInfo.Label) .ToolTipText_Lambda(GetToolTipText) .Icon(IconBrush) .IsEnabled_Lambda([IsEnabled = Args.IsEnabledAttribute](){ return !(IsEnabled.IsBound() || IsEnabled.IsSet()) || IsEnabled.Get(); }) .OnGetMenuContent_Lambda([Source = MoveTemp(Source), Args = MoveTemp(Args)]() { FMenuBuilder MenuBuilder(true, nullptr); FillSearchableSubmenu(Source, Args, MenuBuilder); return MenuBuilder.MakeWidget(); })
182   Ветка ESourceType::AddOnClick
183     Возвращает SNew(SPositiveActionButton) .Text(DisplayInfo.Label) .ToolTipText_Lambda(GetToolTipText) .Icon(IconBrush) .IsEnabled_Lambda([IsEnabled = Args.IsEnabledAttribute](){ return !(IsEnabled.IsBound() || IsEnabled.IsSet()) || IsEnabled.Get(); }) .OnClicked_Lambda([Source = MoveTemp(Source), AddObjectsDelegate = Args.OnItemsSelected]() { AddObjectsDelegate.Execute(Source->GetSelectableItems()); return FReply::Handled(); })
193   Ветка default
194     Вызывает checkNoEntry()
195     Возвращает SNullWidget::NullWidget
```

<a id="sym-150075"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget::__anonf273a9fb0402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 159 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget::__anonf273a9fb0402()
```

Лямбда AST · строки 159–165

```
158 Захват лямбды — [ToolTipText = DisplayInfo.ToolTip, DisabledToolTipAttribute = Args.DisabledToolTipAttribute, IsEnabled = Args.IsEnabledAttribute]
160 Объявляет — const bool bIsEnabled = !(IsEnabled.IsBound() || IsEnabled.IsSet()) || IsEnabled.Get();
161 Объявляет — const bool bHasDisabledText = DisabledToolTipAttribute.IsBound() || DisabledToolTipAttribute.IsSet();
162 Возвращает bIsEnabled ? ToolTipText : bHasDisabledText ? DisabledToolTipAttribute.Get() : FText::GetEmpty()
```

<a id="sym-150076"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget::__anonf273a9fb0502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 175 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget::__anonf273a9fb0502()
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [IsEnabled = Args.IsEnabledAttribute]
175 Возвращает !(IsEnabled.IsBound() || IsEnabled.IsSet()) || IsEnabled.Get()
```

<a id="sym-150077"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget::__anonf273a9fb0602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 177 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget::__anonf273a9fb0602()
```

Лямбда AST · строки 177–181

```
176 Захват лямбды — [Source = MoveTemp(Source), Args = MoveTemp(Args)]
178 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
179 Вызывает FillSearchableSubmenu(Source, Args, MenuBuilder)
180 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-150078"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget::__anonf273a9fb0702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 187 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget::__anonf273a9fb0702()
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — [IsEnabled = Args.IsEnabledAttribute]
187 Возвращает !(IsEnabled.IsBound() || IsEnabled.IsSet()) || IsEnabled.Get()
```

<a id="sym-150079"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget::__anonf273a9fb0802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 189 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::MakeStandaloneWidget::__anonf273a9fb0802()
```

Лямбда AST · строки 189–192

```
188 Захват лямбды — [Source = MoveTemp(Source), AddObjectsDelegate = Args.OnItemsSelected]
190 Вызывает AddObjectsDelegate.Execute(Source->GetSelectableItems())
191 Возвращает FReply::Handled()
```

<a id="sym-150080"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::AddOptionToMenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 201 · function

```
void UE::ConcertSharedSlate::FSourceModelBuilders::AddOptionToMenu(TSharedRef<IItemSourceModel<TItemType>> Option,FItemPickerArgs Args,FBaseMenuBuilder & MenuBuilder)
```

AST · строки 201–255

```
203 Объявляет — const FSourceDisplayInfo DisplayInfo = Option->GetDisplayInfo();
204 Выбор ветви — switch (DisplayInfo.SourceType)
206   Ветка ESourceType::ShowAsList
206     Операция — [[fallthrough]];
207   Ветка ESourceType::ShowAsToggleButtonList
209     Если (EnumHasAnyFlags(Args.Flags, EItemPickerFlags::DisplayOptionListInline))
211       Вызывает FillSearchableSubmenu(Option, Args, MenuBuilder)
213     Иначе
215       Объявляет — FMenuEntryParams ShowAsListParams;
216       Записывает в ShowAsListParams.LabelOverride значение DisplayInfo.Label
217       Записывает в ShowAsListParams.ToolTipOverride значение DisplayInfo.ToolTip
218       Записывает в ShowAsListParams.IconOverride значение DisplayInfo.Icon
219       Записывает в ShowAsListParams.bIsSubMenu значение true
221       Записывает в ShowAsListParams.DirectActions значение { FExecuteAction::CreateLambda([](){}) }
224       Вызывает ShowAsListParams.MenuBuilder.BindLambda([Source = MoveTemp(Option), Args = MoveTemp(Args)]() { FMenuBuilder MenuBuilder(true, nullptr); FillSearchableSubmenu(Source, Args, MenuBuilder); return MenuBuilder.MakeWidget(); })
231       Вызывает MenuBuilder.AddMenuEntry(ShowAsListParams)
233     Выходит из ближайшего цикла или switch — break;
236   Ветка ESourceType::AddOnClick
238     Объявляет — FMenuEntryParams AddOnClickParams;
239     Записывает в AddOnClickParams.LabelOverride значение DisplayInfo.Label
240     Записывает в AddOnClickParams.ToolTipOverride значение DisplayInfo.ToolTip
241     Записывает в AddOnClickParams.IconOverride значение DisplayInfo.Icon
242     Записывает в AddOnClickParams.UserInterfaceActionType значение EUserInterfaceActionType::Button
243     Записывает в AddOnClickParams.DirectActions значение { FExecuteAction::CreateLambda([Option, Args = MoveTemp(Args)](){ Args.OnItemsSelected.Execute(Option->GetSelectableItems()); }), FCanExecuteAction::CreateLambda([Option](){ return Option->HasOptions(); }) }
248     Вызывает MenuBuilder.AddMenuEntry(AddOnClickParams)
249     Выходит из ближайшего цикла или switch — break;
252   Ветка default
253     Вызывает checkNoEntry()
```

<a id="sym-150081"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::AddOptionToMenu::__anonf273a9fb0902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 222 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::AddOptionToMenu::__anonf273a9fb0902()
```

Лямбда AST · строки 222–222

```
222 Захват лямбды — []
222 Пустое тело функции.
```

<a id="sym-150082"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::AddOptionToMenu::__anonf273a9fb0a02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 225 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::AddOptionToMenu::__anonf273a9fb0a02()
```

Лямбда AST · строки 225–229

```
224 Захват лямбды — [Source = MoveTemp(Option), Args = MoveTemp(Args)]
226 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
227 Вызывает FillSearchableSubmenu(Source, Args, MenuBuilder)
228 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-150083"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::AddOptionToMenu::__anonf273a9fb0b02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 244 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::AddOptionToMenu::__anonf273a9fb0b02()
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [Option, Args = MoveTemp(Args)]
244 Вызывает Args.OnItemsSelected.Execute(Option->GetSelectableItems())
```

<a id="sym-150084"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::AddOptionToMenu::__anonf273a9fb0c02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 245 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::AddOptionToMenu::__anonf273a9fb0c02()
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — [Option]
245 Возвращает Option->HasOptions()
```

<a id="sym-150085"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 258 · function

```
void UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu(const TSharedRef<IItemSourceModel<TItemType>> & Source,const FItemPickerArgs & Args,FBaseMenuBuilder & MenuBuilder)
```

AST · строки 258–295

```
260 Объявляет — TArray<TItemType> SortedItems = Source->GetSelectableItems();
261 Вызывает Algo::Sort(SortedItems, [&Args](const TItemType& Left, const TItemType& Right) { return Args.GetItemDisplayString.Execute(Left) < Args.GetItemDisplayString.Execute(Right); })
267 Объявляет — const ESourceType SourceType = Source->GetDisplayInfo().SourceType;
268 Объявляет — const bool bUseButton = SourceType == ESourceType::ShowAsList;
270 Перебор — for (const TItemType& Item : SortedItems)
273   Объявляет — const FCanExecuteAction CanExecuteAction = bUseButton ? FCanExecuteAction::CreateLambda([Item, IsItemSelected = Args.IsItemSelected](){ return !IsItemSelected.IsBound() || !IsItemSelected.Execute(Item); }) : FCanExecuteAction::CreateLambda([](){ return true; });
276   Объявляет — const FIsActionChecked IsActionChecked = bUseButton ? FIsActionChecked() : FIsActionChecked::CreateLambda([Item, IsItemSelected = Args.IsItemSelected](){ return IsItemSelected.IsBound() && IsItemSelected.Execute(Item); });
279   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Args.GetItemDisplayString.Execute(Item)), TAttribute<FText>(TAttribute<FText>::CreateLambda([CanExecuteAction](){ return CanExecuteAction.Execute() ? LOCTEXT("ItemSelected", "Item is already selected") : FText::GetEmpty(); })), Args.GetItemIcon.IsBound() ? Args.GetItemIcon.Execute(Item) : FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Item, SelectItemDelegate = Args.OnItemsSelected]() { SelectItemDelegate.Execute({ Item }); }), CanExecuteAction, IsActionChecked ), NAME_None, bUseButton ? EUserInterfaceActionType::Button : EUserInterfaceActionType::ToggleButton )
```

<a id="sym-150086"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu::__anonf273a9fb0d02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 262 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu::__anonf273a9fb0d02(const TItemType& Left, const TItemType& Right)
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [&Args]
263 Возвращает Args.GetItemDisplayString.Execute(Left) < Args.GetItemDisplayString.Execute(Right)
```

<a id="sym-150087"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu::__anonf273a9fb0e02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 274 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu::__anonf273a9fb0e02()
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [Item, IsItemSelected = Args.IsItemSelected]
274 Возвращает !IsItemSelected.IsBound() || !IsItemSelected.Execute(Item)
```

<a id="sym-150088"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu::__anonf273a9fb0f02

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 275 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu::__anonf273a9fb0f02()
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — []
275 Возвращает true
```

<a id="sym-150089"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu::__anonf273a9fb1002

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 278 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu::__anonf273a9fb1002()
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [Item, IsItemSelected = Args.IsItemSelected]
278 Возвращает IsItemSelected.IsBound() && IsItemSelected.Execute(Item)
```

<a id="sym-150090"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu::__anonf273a9fb1102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 281 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu::__anonf273a9fb1102()
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — [CanExecuteAction]
281 Возвращает CanExecuteAction.Execute() ? LOCTEXT("ItemSelected", "Item is already selected") : FText::GetEmpty()
```

<a id="sym-150091"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu::__anonf273a9fb1202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 285 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::FillSearchableSubmenu::__anonf273a9fb1202()
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [Item, SelectItemDelegate = Args.OnItemsSelected]
286 Вызывает SelectItemDelegate.Execute({ Item })
```

<a id="sym-150092"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::BuildMenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 298 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::FSourceModelBuilders::BuildMenu(const TArray<TAttribute<TSharedPtr<IItemSourceModel<TItemType>>>> & Options,TArray<TSourceSelectionCategory<TItemType>> SubCategories,const FItemPickerArgs & Args)
```

AST · строки 298–346

```
300 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
303 Объявляет — bool bPreviousSourceNeededSeparator = false;
304 Цикл — for (int32 i = 0; i < Options.Num(); ++i)
306   Объявляет — const TAttribute<TSharedPtr<IItemSourceModel<TItemType>>>& Source = Options[i];
307   Объявляет — const TSharedPtr<IItemSourceModel<TItemType>> Model = Source.Get();
308   Если (ensure(Model))
310     Объявляет — const TSharedRef<IItemSourceModel<TItemType>> ModelRef = Model.ToSharedRef();
313     Записывает в bPreviousSourceNeededSeparator значение NeedsSeparationFromOtherItems(ModelRef, Args)
314     Объявляет — const bool bIsNotFirstItem = i > 0;
315     Если (bPreviousSourceNeededSeparator && bIsNotFirstItem)
317       Вызывает MenuBuilder.AddSeparator()
320     Вызывает AddOptionToMenu(ModelRef, Args, MenuBuilder)
322     Объявляет — const bool bIsNotLastItem = i < Options.Num() - 1;
323     Если (bPreviousSourceNeededSeparator && bIsNotLastItem)
325       Вызывает MenuBuilder.AddSeparator()
331 Вызывает SubCategories.Sort([](const TSourceSelectionCategory<TItemType>& Left, const TSourceSelectionCategory<TItemType>& Right) { // Is this slow? May want to cache ToString(). The number of items is so low it will hopefully have no noticeable effect. return Left.DisplayInfo.Label.ToString() < Right.DisplayInfo.Label.ToString(); })
336 Если (!SubCategories.IsEmpty() && bPreviousSourceNeededSeparator)
338   Вызывает MenuBuilder.AddSeparator()
340 Перебор — for (const TSourceSelectionCategory<TItemType>& SubCategory : SubCategories)
342   Вызывает AddSubCategoryToMenu(SubCategory, Args, MenuBuilder)
345 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-150093"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::BuildMenu::__anonf273a9fb1302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 332 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::BuildMenu::__anonf273a9fb1302(const TSourceSelectionCategory<TItemType>& Left, const TSourceSelectionCategory<TItemType>& Right)
```

Лямбда AST · строки 332–335

```
331 Захват лямбды — []
334 Возвращает Left.DisplayInfo.Label.ToString() < Right.DisplayInfo.Label.ToString()
```

<a id="sym-150094"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::NeedsSeparationFromOtherItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 349 · function

```
bool UE::ConcertSharedSlate::FSourceModelBuilders::NeedsSeparationFromOtherItems(const TSharedRef<IItemSourceModel<TItemType>> & Option,const FItemPickerArgs & Args)
```

AST · строки 349–354

```
351 Объявляет — const bool bIsInlinedItemList = Option->GetDisplayInfo().SourceType == ESourceType::ShowAsList && EnumHasAnyFlags(Args.Flags, EItemPickerFlags::DisplayOptionListInline);
353 Возвращает bIsInlinedItemList
```

<a id="sym-150095"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::AddSubCategoryToMenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 357 · function

```
void UE::ConcertSharedSlate::FSourceModelBuilders::AddSubCategoryToMenu(const TSourceSelectionCategory<TItemType> & Category,const FItemPickerArgs & Args,FBaseMenuBuilder & MenuBuilder)
```

AST · строки 357–374

```
359 Объявляет — FMenuEntryParams MenuEntry;
360 Записывает в MenuEntry.LabelOverride значение Category.DisplayInfo.Label
361 Записывает в MenuEntry.ToolTipOverride значение Category.DisplayInfo.ToolTip
362 Записывает в MenuEntry.bIsSubMenu значение true
364 Записывает в MenuEntry.DirectActions значение { FExecuteAction::CreateLambda([](){}) }
367 Записывает в MenuEntry.IconOverride значение Category.DisplayInfo.Icon
368 Вызывает MenuEntry.MenuBuilder.BindLambda([Options = Category.Options, SubCategories = Category.SubCategories, Args]() mutable { return BuildMenu(Options, MoveTemp(SubCategories), Args); })
373 Вызывает MenuBuilder.AddMenuEntry(MenuEntry)
```

<a id="sym-150096"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::AddSubCategoryToMenu::__anonf273a9fb1402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 365 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::AddSubCategoryToMenu::__anonf273a9fb1402()
```

Лямбда AST · строки 365–365

```
365 Захват лямбды — []
365 Пустое тело функции.
```

<a id="sym-150097"></a>

## UE::ConcertSharedSlate::FSourceModelBuilders::AddSubCategoryToMenu::__anonf273a9fb1502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Model/Item/SourceModelBuilders.h, строка 369 · function

```
UE::ConcertSharedSlate::FSourceModelBuilders::AddSubCategoryToMenu::__anonf273a9fb1502()
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — [Options = Category.Options, SubCategories = Category.SubCategories, Args]
370 Возвращает BuildMenu(Options, MoveTemp(SubCategories), Args)
```

<a id="sym-150098"></a>

## UE::ConcertSharedSlate::FPropertyData::FPropertyData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Data/PropertyData.h, строка 17 · function

```
UE::ConcertSharedSlate::FPropertyData::FPropertyData(TArray<TSoftObjectPtr<>> ContextObjects,FSoftClassPath OwningClass,FConcertPropertyChain Object)
```

AST · строки 17–21

```
18 Инициализирует — : ContextObjects(MoveTemp(ContextObjects)) , OwningClassPtr(MoveTemp(OwningClass)) , Property(MoveTemp(Object))
21 Пустое тело функции.
```

<a id="sym-150099"></a>

## UE::ConcertSharedSlate::FPropertyData::GetContextObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Data/PropertyData.h, строка 23 · function

```
const TArray<TSoftObjectPtr<>> & UE::ConcertSharedSlate::FPropertyData::GetContextObjects() const
```

Границы Ctags · строки 23–23

```
23 Возвращает ContextObjects
```

<a id="sym-150100"></a>

## UE::ConcertSharedSlate::FPropertyData::GetProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Data/PropertyData.h, строка 24 · function

```
const FConcertPropertyChain & UE::ConcertSharedSlate::FPropertyData::GetProperty() const
```

Границы Ctags · строки 24–24

```
24 Возвращает Property
```

<a id="sym-150101"></a>

## UE::ConcertSharedSlate::FPropertyData::GetOwningClassPtr

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Data/PropertyData.h, строка 25 · function

```
const TSoftClassPtr<> & UE::ConcertSharedSlate::FPropertyData::GetOwningClassPtr() const
```

Границы Ctags · строки 25–25

```
25 Возвращает OwningClassPtr
```

<a id="sym-150102"></a>

## UE::ConcertSharedSlate::FReplicatedObjectData::FReplicatedObjectData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Data/ReplicatedObjectData.h, строка 15 · function

```
UE::ConcertSharedSlate::FReplicatedObjectData::FReplicatedObjectData(FSoftObjectPath ObjectPath)
```

AST · строки 15–17

```
16 Инициализирует — : ObjectPtr(MoveTemp(ObjectPath))
17 Пустое тело функции.
```

<a id="sym-150103"></a>

## UE::ConcertSharedSlate::FReplicatedObjectData::FReplicatedObjectData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Data/ReplicatedObjectData.h, строка 18 · function

```
UE::ConcertSharedSlate::FReplicatedObjectData::FReplicatedObjectData(TSoftObjectPtr<> Object)
```

AST · строки 18–20

```
19 Инициализирует — : ObjectPtr(MoveTemp(Object))
20 Пустое тело функции.
```

<a id="sym-150104"></a>

## UE::ConcertSharedSlate::FReplicatedObjectData::GetObjectPath

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Data/ReplicatedObjectData.h, строка 22 · function

```
const FSoftObjectPath & UE::ConcertSharedSlate::FReplicatedObjectData::GetObjectPath() const
```

Возвращает результат ObjectPtr.GetUniqueID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–22

```
22 Возвращает ObjectPtr.GetUniqueID()
```

<a id="sym-150105"></a>

## UE::ConcertSharedSlate::FReplicatedObjectData::GetObjectPtr

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Data/ReplicatedObjectData.h, строка 23 · function

```
const TSoftObjectPtr<> & UE::ConcertSharedSlate::FReplicatedObjectData::GetObjectPtr() const
```

Границы Ctags · строки 23–23

```
23 Возвращает ObjectPtr
```

<a id="sym-150106"></a>

## UE::ConcertSharedSlate::IStreamExtender::ExtendStream

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Extension/IStreamExtender.h, строка 26 · prototype

```
void UE::ConcertSharedSlate::IStreamExtender::ExtendStream(UObject & ExtendedObject,IStreamExtensionContext & Context)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150107"></a>

## UE::ConcertSharedSlate::IStreamExtender::~IStreamExtender

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Extension/IStreamExtender.h, строка 28 · prototype

```
UE::ConcertSharedSlate::IStreamExtender::~IStreamExtender()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150108"></a>

## UE::ConcertSharedSlate::IStreamExtensionContext::AddPropertyTo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Extension/IStreamExtensionContext.h, строка 24 · prototype

```
void UE::ConcertSharedSlate::IStreamExtensionContext::AddPropertyTo(UObject & Object,FConcertPropertyChain PropertyChain)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150109"></a>

## UE::ConcertSharedSlate::IStreamExtensionContext::AddAdditionalObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Extension/IStreamExtensionContext.h, строка 33 · prototype

```
void UE::ConcertSharedSlate::IStreamExtensionContext::AddAdditionalObject(UObject & Object)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150110"></a>

## UE::ConcertSharedSlate::IStreamExtensionContext::~IStreamExtensionContext

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Extension/IStreamExtensionContext.h, строка 35 · prototype

```
UE::ConcertSharedSlate::IStreamExtensionContext::~IStreamExtensionContext()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150111"></a>

## UE::ConcertSharedSlate::IEditableMultiReplicationStreamModel::GetEditableStreams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IEditableMultiReplicationStreamModel.h, строка 33 · prototype

```
TSet<TSharedRef<IEditableReplicationStreamModel>> UE::ConcertSharedSlate::IEditableMultiReplicationStreamModel::GetEditableStreams() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150112"></a>

## UE::ConcertSharedSlate::IEditableMultiReplicationStreamModel::ForEachStream

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IEditableMultiReplicationStreamModel.h, строка 36 · function

```
void UE::ConcertSharedSlate::IEditableMultiReplicationStreamModel::ForEachStream(TFunctionRef<EBreakBehavior (const TSharedRef<IReplicationStreamModel> & Model)> Callback) const
```

AST · строки 36–56

```
38 Объявляет — const TSet<TSharedRef<IReplicationStreamModel>> ReadableModels = GetReadOnlyStreams();
39 Перебор — for (const TSharedRef<IReplicationStreamModel>& Model : GetReadOnlyStreams())
41   Если (Callback(Model) == EBreakBehavior::Break)
43     Завершает вызов без значения
47 Перебор — for (const TSharedRef<IEditableReplicationStreamModel>& Model : GetEditableStreams())
49   Объявляет — const TSharedRef<IReplicationStreamModel> CastModel = StaticCastSharedRef<IReplicationStreamModel, IEditableReplicationStreamModel>(Model);
50   Если (!ReadableModels.Contains(CastModel) // Already iterated it if it is contained && Callback(CastModel) == EBreakBehavior::Break)
53     Завершает вызов без значения
```

<a id="sym-150113"></a>

## UE::ConcertSharedSlate::IEditableReplicationStreamModel::AddObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IEditableReplicationStreamModel.h, строка 40 · prototype

```
void UE::ConcertSharedSlate::IEditableReplicationStreamModel::AddObjects(TConstArrayView<UObject * > Objects)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150114"></a>

## UE::ConcertSharedSlate::IEditableReplicationStreamModel::RemoveObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IEditableReplicationStreamModel.h, строка 42 · prototype

```
void UE::ConcertSharedSlate::IEditableReplicationStreamModel::RemoveObjects(TConstArrayView<FSoftObjectPath> Objects)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150115"></a>

## UE::ConcertSharedSlate::IEditableReplicationStreamModel::AddProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IEditableReplicationStreamModel.h, строка 45 · prototype

```
void UE::ConcertSharedSlate::IEditableReplicationStreamModel::AddProperties(const FSoftObjectPath & Object,TConstArrayView<FConcertPropertyChain> Properties)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150116"></a>

## UE::ConcertSharedSlate::IEditableReplicationStreamModel::RemoveProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IEditableReplicationStreamModel.h, строка 47 · prototype

```
void UE::ConcertSharedSlate::IEditableReplicationStreamModel::RemoveProperties(const FSoftObjectPath & Object,TConstArrayView<FConcertPropertyChain> Properties)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150117"></a>

## UE::ConcertSharedSlate::IEditableReplicationStreamModel::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IEditableReplicationStreamModel.h, строка 50 · prototype

```
UE::ConcertSharedSlate::IEditableReplicationStreamModel::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnObjectsChanged,TConstArrayView<UObject * > AddedObjects,TConstArrayView<FSoftObjectPath> RemovedObjects,EReplicatedObjectChangeReason ChangeReason)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnObjectsChanged,TConstArrayView<UObject * > AddedObjects,TConstArrayView<FSoftObjectPath> RemovedObjects,EReplicatedObjectChangeReason ChangeReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-150118"></a>

## UE::ConcertSharedSlate::IEditableReplicationStreamModel::OnObjectsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IEditableReplicationStreamModel.h, строка 51 · prototype

```
FOnObjectsChanged & UE::ConcertSharedSlate::IEditableReplicationStreamModel::OnObjectsChanged()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150119"></a>

## UE::ConcertSharedSlate::IEditableReplicationStreamModel::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IEditableReplicationStreamModel.h, строка 54 · prototype

```
UE::ConcertSharedSlate::IEditableReplicationStreamModel::DECLARE_MULTICAST_DELEGATE(FOnPropertiesChanged)
```

Явное объявление · строки 54–54

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertiesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-150120"></a>

## UE::ConcertSharedSlate::IEditableReplicationStreamModel::OnPropertiesChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IEditableReplicationStreamModel.h, строка 55 · prototype

```
FOnPropertiesChanged & UE::ConcertSharedSlate::IEditableReplicationStreamModel::OnPropertiesChanged()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150121"></a>

## UE::ConcertSharedSlate::IEditableReplicationStreamModel::Clear

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IEditableReplicationStreamModel.h, строка 58 · function

```
void UE::ConcertSharedSlate::IEditableReplicationStreamModel::Clear()
```

AST · строки 58–58

```
58 Вызывает RemoveObjects(GetReplicatedObjects().Array())
```

<a id="sym-150122"></a>

## UE::ConcertSharedSlate::IMultiReplicationStreamModel::GetReadOnlyStreams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IMultiReplicationStreamModel.h, строка 18 · prototype

```
TSet<TSharedRef<IReplicationStreamModel>> UE::ConcertSharedSlate::IMultiReplicationStreamModel::GetReadOnlyStreams() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150123"></a>

## UE::ConcertSharedSlate::IMultiReplicationStreamModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IMultiReplicationStreamModel.h, строка 20 · prototype

```
UE::ConcertSharedSlate::IMultiReplicationStreamModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnStreamExternallyChanged,TSharedRef<IReplicationStreamModel>)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStreamExternallyChanged,TSharedRef<IReplicationStreamModel>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-150124"></a>

## UE::ConcertSharedSlate::IMultiReplicationStreamModel::OnStreamExternallyChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IMultiReplicationStreamModel.h, строка 22 · prototype

```
FOnStreamExternallyChanged & UE::ConcertSharedSlate::IMultiReplicationStreamModel::OnStreamExternallyChanged()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150125"></a>

## UE::ConcertSharedSlate::IMultiReplicationStreamModel::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IMultiReplicationStreamModel.h, строка 24 · prototype

```
UE::ConcertSharedSlate::IMultiReplicationStreamModel::DECLARE_MULTICAST_DELEGATE(FOnStreamSetChanged)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStreamSetChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-150126"></a>

## UE::ConcertSharedSlate::IMultiReplicationStreamModel::OnStreamSetChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IMultiReplicationStreamModel.h, строка 26 · prototype

```
FOnStreamSetChanged & UE::ConcertSharedSlate::IMultiReplicationStreamModel::OnStreamSetChanged()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150127"></a>

## UE::ConcertSharedSlate::IMultiReplicationStreamModel::~IMultiReplicationStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IMultiReplicationStreamModel.h, строка 28 · prototype

```
UE::ConcertSharedSlate::IMultiReplicationStreamModel::~IMultiReplicationStreamModel()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150128"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 25 · prototype

```
FSoftClassPath UE::ConcertSharedSlate::IReplicationStreamModel::GetObjectClass(const FSoftObjectPath & Object) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150129"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::ContainsObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 28 · prototype

```
bool UE::ConcertSharedSlate::IReplicationStreamModel::ContainsObjects(const TSet<FSoftObjectPath> & Objects) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150130"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::ContainsProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 30 · prototype

```
bool UE::ConcertSharedSlate::IReplicationStreamModel::ContainsProperties(const FSoftObjectPath & Object,const TSet<FConcertPropertyChain> & Properties) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150131"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::ForEachReplicatedObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 36 · prototype

```
bool UE::ConcertSharedSlate::IReplicationStreamModel::ForEachReplicatedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object)> Delegate) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150132"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::ForEachProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 43 · prototype

```
bool UE::ConcertSharedSlate::IReplicationStreamModel::ForEachProperty(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FConcertPropertyChain & Property)> Delegate) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150133"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::GetNumProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 46 · prototype

```
uint32 UE::ConcertSharedSlate::IReplicationStreamModel::GetNumProperties(const FSoftObjectPath & Object) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150134"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::GetReplicatedObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 49 · function

```
TSet<FSoftObjectPath> UE::ConcertSharedSlate::IReplicationStreamModel::GetReplicatedObjects() const
```

AST · строки 49–58

```
51 Объявляет — TSet<FSoftObjectPath> Result;
52 Вызывает ForEachReplicatedObject([&Result](const FSoftObjectPath& ObjectPath) { Result.Add(ObjectPath); return EBreakBehavior::Continue; })
57 Возвращает Result
```

<a id="sym-150135"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::GetReplicatedObjects::__anonfb1706800102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 53 · function

```
UE::ConcertSharedSlate::IReplicationStreamModel::GetReplicatedObjects::__anonfb1706800102(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — [&Result]
54 Вызывает Result.Add(ObjectPath)
55 Возвращает EBreakBehavior::Continue
```

<a id="sym-150136"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::ForEachDirectChildProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 69 · function

```
bool UE::ConcertSharedSlate::IReplicationStreamModel::ForEachDirectChildProperty(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FConcertPropertyChain & Property)> Delegate,const FConcertPropertyChain & OptionalParent={}) const
```

AST · строки 69–81

```
71 Объявляет — bool bFoundAtLeastOne = false;
72 Вызывает ForEachProperty(Object, [&Delegate, &OptionalParent, &bFoundAtLeastOne](const FConcertPropertyChain& Property) mutable { const bool bCanCall = Property == OptionalParent; bFoundAtLeastOne |= bCanCall; return bCanCall ? Delegate(Property) : EBreakBehavior::Continue; })
80 Возвращает bFoundAtLeastOne
```

<a id="sym-150137"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::ForEachDirectChildProperty::__anonfb1706800202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 73 · function

```
UE::ConcertSharedSlate::IReplicationStreamModel::ForEachDirectChildProperty::__anonfb1706800202(const FConcertPropertyChain& Property)
```

Лямбда AST · строки 73–79

```
72 Захват лямбды — [&Delegate, &OptionalParent, &bFoundAtLeastOne]
74 Объявляет — const bool bCanCall = Property == OptionalParent;
75 Обновляет bFoundAtLeastOne операцией |= с bCanCall
76 Возвращает bCanCall ? Delegate(Property) : EBreakBehavior::Continue
```

<a id="sym-150138"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::HasProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 84 · function

```
bool UE::ConcertSharedSlate::IReplicationStreamModel::HasProperty(const FSoftObjectPath & ObjectPath,const FConcertPropertyChain & SearchedProperty) const
```

AST · строки 84–93

```
86 Объявляет — bool bFound = false;
87 Вызывает ForEachProperty(ObjectPath, [&SearchedProperty, &bFound](const FConcertPropertyChain& Property) { bFound = SearchedProperty == Property; return bFound ? EBreakBehavior::Break : EBreakBehavior::Continue; })
92 Возвращает bFound
```

<a id="sym-150139"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::HasProperty::__anonfb1706800302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 88 · function

```
UE::ConcertSharedSlate::IReplicationStreamModel::HasProperty::__anonfb1706800302(const FConcertPropertyChain& Property)
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [&SearchedProperty, &bFound]
89 Записывает в bFound значение SearchedProperty == Property
90 Возвращает bFound ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-150140"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::HasAnyPropertyAssigned

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 96 · function

```
bool UE::ConcertSharedSlate::IReplicationStreamModel::HasAnyPropertyAssigned(const FSoftObjectPath & ObjectPath) const
```

AST · строки 96–105

```
98 Объявляет — bool bFound = false;
99 Вызывает ForEachProperty(ObjectPath, [&bFound](const FConcertPropertyChain& Property) { bFound = true; return EBreakBehavior::Break; })
104 Возвращает bFound
```

<a id="sym-150141"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::HasAnyPropertyAssigned::__anonfb1706800402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 100 · function

```
UE::ConcertSharedSlate::IReplicationStreamModel::HasAnyPropertyAssigned::__anonfb1706800402(const FConcertPropertyChain& Property)
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — [&bFound]
101 Записывает в bFound значение true
102 Возвращает EBreakBehavior::Break
```

<a id="sym-150142"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::GetAllProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 108 · function

```
TSet<FConcertPropertyChain> UE::ConcertSharedSlate::IReplicationStreamModel::GetAllProperties(const FSoftObjectPath & Object) const
```

AST · строки 108–124

```
110 Объявляет — TSet<FConcertPropertyChain> Result;
111 Объявляет — const uint32 NumProperties = GetNumProperties(Object);
112 Если (NumProperties == 0)
114   Возвращает Result
117 Вызывает Result.Reserve(NumProperties)
118 Вызывает ForEachProperty(Object, [&Result](const FConcertPropertyChain& Property) { Result.Add(Property); return EBreakBehavior::Continue; })
123 Возвращает Result
```

<a id="sym-150143"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::GetAllProperties::__anonfb1706800502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 119 · function

```
UE::ConcertSharedSlate::IReplicationStreamModel::GetAllProperties::__anonfb1706800502(const FConcertPropertyChain& Property)
```

Лямбда AST · строки 119–122

```
118 Захват лямбды — [&Result]
120 Вызывает Result.Add(Property)
121 Возвращает EBreakBehavior::Continue
```

<a id="sym-150144"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::GetChildProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 127 · function

```
TSet<FName> UE::ConcertSharedSlate::IReplicationStreamModel::GetChildProperties(const FSoftObjectPath & Object,const FConcertPropertyChain & OptionalParent={}) const
```

AST · строки 127–136

```
129 Объявляет — TSet<FName> Result;
130 Вызывает ForEachDirectChildProperty(Object, [&Result](const FConcertPropertyChain& Property) { Result.Add(Property.GetLeafProperty()); return EBreakBehavior::Continue; }, OptionalParent)
135 Возвращает Result
```

<a id="sym-150145"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::GetChildProperties::__anonfb1706800602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 131 · function

```
UE::ConcertSharedSlate::IReplicationStreamModel::GetChildProperties::__anonfb1706800602(const FConcertPropertyChain& Property)
```

Лямбда AST · строки 131–134

```
130 Захват лямбды — [&Result]
132 Вызывает Result.Add(Property.GetLeafProperty())
133 Возвращает EBreakBehavior::Continue
```

<a id="sym-150146"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::ForEachSubobject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 139 · function

```
void UE::ConcertSharedSlate::IReplicationStreamModel::ForEachSubobject(const FSoftObjectPath & Parent,TFunctionRef<EBreakBehavior (const FSoftObjectPath & Child)> Callback) const
```

AST · строки 139–148

```
141 Объявляет — const FString ParentPathString = Parent.ToString();
142 Вызывает ForEachReplicatedObject([&Parent, &ParentPathString, &Callback](const FSoftObjectPath& Object) { return Object != Parent && Object.ToString().Contains(ParentPathString) ? Callback(Object) : EBreakBehavior::Continue; })
```

<a id="sym-150147"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::ForEachSubobject::__anonfb1706800702

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 143 · function

```
UE::ConcertSharedSlate::IReplicationStreamModel::ForEachSubobject::__anonfb1706800702(const FSoftObjectPath& Object)
```

Лямбда AST · строки 143–147

```
142 Захват лямбды — [&Parent, &ParentPathString, &Callback]
144 Возвращает Object != Parent && Object.ToString().Contains(ParentPathString) ? Callback(Object) : EBreakBehavior::Continue
```

<a id="sym-150148"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::GetSubobjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 152 · function

```
TArray<FSoftObjectPath,TAllocator> UE::ConcertSharedSlate::IReplicationStreamModel::GetSubobjects(const FSoftObjectPath & Parent) const
```

AST · строки 152–161

```
154 Объявляет — TArray<FSoftObjectPath, TAllocator> Subobjects;
155 Вызывает ForEachSubobject(Parent, [&Subobjects](const FSoftObjectPath& Child) { Subobjects.Add(Child); return EBreakBehavior::Continue; })
160 Возвращает Subobjects
```

<a id="sym-150149"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::GetSubobjects::__anonfb1706800802

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 156 · function

```
UE::ConcertSharedSlate::IReplicationStreamModel::GetSubobjects::__anonfb1706800802(const FSoftObjectPath& Child)
```

Лямбда AST · строки 156–159

```
155 Захват лямбды — [&Subobjects]
157 Вызывает Subobjects.Add(Child)
158 Возвращает EBreakBehavior::Continue
```

<a id="sym-150150"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::AnyOfSubobjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 165 · function

```
requires std::is_invocable_r_v<bool,TLambda,const FSoftObjectPath &> bool UE::ConcertSharedSlate::IReplicationStreamModel::AnyOfSubobjects(const FSoftObjectPath & Root,TLambda && Lambda)
```

AST · строки 165–176

```
167 Объявляет — bool bResult = false;
168 Вызывает ForEachSubobject( Root, [&Lambda, &bResult](const FSoftObjectPath& Child) { bResult = Lambda(Child); return bResult ? EBreakBehavior::Break : EBreakBehavior::Continue; })
175 Возвращает bResult
```

<a id="sym-150151"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::AnyOfSubobjects::__anonfb1706800902

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 171 · function

```
UE::ConcertSharedSlate::IReplicationStreamModel::AnyOfSubobjects::__anonfb1706800902(const FSoftObjectPath& Child)
```

Лямбда AST · строки 171–174

```
170 Захват лямбды — [&Lambda, &bResult]
172 Записывает в bResult значение Lambda(Child)
173 Возвращает bResult ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-150152"></a>

## UE::ConcertSharedSlate::IReplicationStreamModel::~IReplicationStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/IReplicationStreamModel.h, строка 178 · prototype

```
UE::ConcertSharedSlate::IReplicationStreamModel::~IReplicationStreamModel()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150153"></a>

## UE::ConcertSharedSlate::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Object/IObjectHierarchyModel.h, строка 47 · prototype

```
UE::ConcertSharedSlate::ENUM_CLASS_FLAGS(EChildRelationshipFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-150154"></a>

## UE::ConcertSharedSlate::IObjectHierarchyModel::ForEachDirectChild

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Object/IObjectHierarchyModel.h, строка 73 · prototype

```
void UE::ConcertSharedSlate::IObjectHierarchyModel::ForEachDirectChild(const TSoftObjectPtr<> & Root,TFunctionRef<EBreakBehavior (const TSoftObjectPtr<> & Object,EChildRelationship Relationship)> Callback,EChildRelationshipFlags InclusionFlags=EChildRelationshipFlags::All) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150155"></a>

## UE::ConcertSharedSlate::IObjectHierarchyModel::GetParentInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Object/IObjectHierarchyModel.h, строка 87 · prototype

```
TOptional<FParentInfo> UE::ConcertSharedSlate::IObjectHierarchyModel::GetParentInfo(const TSoftObjectPtr<const UObject> & ChildObject) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150156"></a>

## UE::ConcertSharedSlate::IObjectHierarchyModel::ForEachChildRecursive

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Object/IObjectHierarchyModel.h, строка 90 · prototype

```
UE_API void UE::ConcertSharedSlate::IObjectHierarchyModel::ForEachChildRecursive(const TSoftObjectPtr<> & Root,TFunctionRef<EBreakBehavior (const TSoftObjectPtr<> & Parent,const TSoftObjectPtr<> & ChildObject,EChildRelationship Relationship)> Callback,EChildRelationshipFlags InclusionFlags=EChildRelationshipFlags::All) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149114)

Комментарий исходника

```
Util for iterating all subobjects.
```

<a id="sym-150157"></a>

## UE::ConcertSharedSlate::IObjectHierarchyModel::GetChildrenRecursive

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Object/IObjectHierarchyModel.h, строка 98 · function

```
TArray<TSoftObjectPtr<>,TAllocator> UE::ConcertSharedSlate::IObjectHierarchyModel::GetChildrenRecursive(const TSoftObjectPtr<> & Root,EChildRelationshipFlags InclusionFlags=EChildRelationshipFlags::All) const
```

AST · строки 98–108

```
100 Объявляет — TArray<TSoftObjectPtr<>, TAllocator> AllObjects;
101 Вызывает ForEachChildRecursive(Root, [&AllObjects](const TSoftObjectPtr<>&, const TSoftObjectPtr<>& ChildObject, EChildRelationship) { AllObjects.Add(ChildObject); return EBreakBehavior::Continue; }, InclusionFlags)
107 Возвращает AllObjects
```

<a id="sym-150158"></a>

## UE::ConcertSharedSlate::IObjectHierarchyModel::GetChildrenRecursive::__anon5c46fe960102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Object/IObjectHierarchyModel.h, строка 103 · function

```
UE::ConcertSharedSlate::IObjectHierarchyModel::GetChildrenRecursive::__anon5c46fe960102(const TSoftObjectPtr<>&, const TSoftObjectPtr<>& ChildObject, EChildRelationship)
```

Лямбда AST · строки 103–106

```
102 Захват лямбды — [&AllObjects]
104 Вызывает AllObjects.Add(ChildObject)
105 Возвращает EBreakBehavior::Continue
```

<a id="sym-150159"></a>

## UE::ConcertSharedSlate::IObjectHierarchyModel::~IObjectHierarchyModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Object/IObjectHierarchyModel.h, строка 110 · prototype

```
UE::ConcertSharedSlate::IObjectHierarchyModel::~IObjectHierarchyModel()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150160"></a>

## UE::ConcertSharedSlate::IObjectNameModel::GetObjectDisplayName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Object/IObjectNameModel.h, строка 24 · prototype

```
FText UE::ConcertSharedSlate::IObjectNameModel::GetObjectDisplayName(const TSoftObjectPtr<> & ObjectPath) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150161"></a>

## UE::ConcertSharedSlate::IObjectNameModel::~IObjectNameModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Object/IObjectNameModel.h, строка 28 · prototype

```
UE::ConcertSharedSlate::IObjectNameModel::~IObjectNameModel()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150162"></a>

## UE::ConcertSharedSlate::IObjectSelectionSourceModel::GetRootSources

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/ObjectSource/IObjectSelectionSourceModel.h, строка 30 · prototype

```
TArray<FObjectSourceCategory> UE::ConcertSharedSlate::IObjectSelectionSourceModel::GetRootSources() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150163"></a>

## UE::ConcertSharedSlate::IObjectSelectionSourceModel::GetContextMenuOptions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/ObjectSource/IObjectSelectionSourceModel.h, строка 33 · prototype

```
TArray<TSharedRef<IObjectSourceModel>> UE::ConcertSharedSlate::IObjectSelectionSourceModel::GetContextMenuOptions(const FSoftObjectPath & Items)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150164"></a>

## UE::ConcertSharedSlate::IObjectSelectionSourceModel::~IObjectSelectionSourceModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/ObjectSource/IObjectSelectionSourceModel.h, строка 35 · prototype

```
UE::ConcertSharedSlate::IObjectSelectionSourceModel::~IObjectSelectionSourceModel()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150165"></a>

## UE::ConcertSharedSlate::FSelectableObjectInfo::FSelectableObjectInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/ObjectSource/IObjectSourceModel.h, строка 16 · function

```
UE::ConcertSharedSlate::FSelectableObjectInfo::FSelectableObjectInfo(UObject & Object)
```

AST · строки 16–16

```
16 Инициализирует — : Object(&Object)
16 Пустое тело функции.
```

<a id="sym-150166"></a>

## UE::ConcertSharedSlate::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetPropertySource

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Property/IPropertySelectionSourceModel.h, строка 30 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedRef<IPropertySourceModel> UE::ConcertSharedSlate::PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetPropertySource(const FSoftClassPath & Class) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150167"></a>

## UE::ConcertSharedSlate::PRAGMA_DISABLE_DEPRECATION_WARNINGS::~IPropertySelectionSourceModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Property/IPropertySelectionSourceModel.h, строка 33 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE::ConcertSharedSlate::PRAGMA_DISABLE_DEPRECATION_WARNINGS::~IPropertySelectionSourceModel()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150168"></a>

## UE::ConcertSharedSlate::FPropertyInfo::FPropertyInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Property/IPropertySource.h, строка 19 · function

```
UE::ConcertSharedSlate::FPropertyInfo::FPropertyInfo(const FConcertPropertyChain & Property)
```

AST · строки 19–19

```
19 Инициализирует — : Property(Property)
19 Пустое тело функции.
```

<a id="sym-150169"></a>

## UE::ConcertSharedSlate::IPropertySource::EnumerateProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Property/IPropertySource.h, строка 28 · prototype

```
void UE::ConcertSharedSlate::IPropertySource::EnumerateProperties(TFunctionRef<EBreakBehavior (const FPropertyInfo & Property)> Delegate) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150170"></a>

## UE::ConcertSharedSlate::IPropertySource::~IPropertySource

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Property/IPropertySource.h, строка 30 · prototype

```
UE::ConcertSharedSlate::IPropertySource::~IPropertySource()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150171"></a>

## UE::ConcertSharedSlate::FPropertySourceContext::FPropertySourceContext

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Property/IPropertySourceProcessor.h, строка 21 · function

```
UE::ConcertSharedSlate::FPropertySourceContext::FPropertySourceContext(const TSoftObjectPtr<> & Object,const FSoftClassPath & Class)
```

AST · строки 21–24

```
22 Инициализирует — : Object(Object) , Class(Class)
24 Пустое тело функции.
```

<a id="sym-150172"></a>

## UE::ConcertSharedSlate::IPropertySourceProcessor::ProcessPropertySource

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Property/IPropertySourceProcessor.h, строка 38 · prototype

```
void UE::ConcertSharedSlate::IPropertySourceProcessor::ProcessPropertySource(const FPropertySourceContext & Context,TFunctionRef<void (const IPropertySource & Model)> Processor) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150173"></a>

## UE::ConcertSharedSlate::IPropertySourceProcessor::~IPropertySourceProcessor

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Property/IPropertySourceProcessor.h, строка 40 · prototype

```
UE::ConcertSharedSlate::IPropertySourceProcessor::~IPropertySourceProcessor()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150174"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::FEditableStreamModelProxy

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 17 · function

```
UE::ConcertSharedSlate::FEditableStreamModelProxy::FEditableStreamModelProxy(const TSharedRef<IEditableReplicationStreamModel> & InModel)
```

AST · строки 17–19

```
18 Инициализирует — : WrappedModel(InModel)
19 Пустое тело функции.
```

<a id="sym-150175"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::GetObjectClass

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 22 · function

```
FSoftClassPath UE::ConcertSharedSlate::FEditableStreamModelProxy::GetObjectClass(const FSoftObjectPath & Object) const
```

Возвращает результат WrappedModel->GetObjectClass с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает WrappedModel->GetObjectClass(Object)
```

<a id="sym-150176"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::ContainsObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 23 · function

```
bool UE::ConcertSharedSlate::FEditableStreamModelProxy::ContainsObjects(const TSet<FSoftObjectPath> & Objects) const
```

Возвращает результат WrappedModel->ContainsObjects с аргументами Objects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает WrappedModel->ContainsObjects(Objects)
```

<a id="sym-150177"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::ContainsProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 24 · function

```
bool UE::ConcertSharedSlate::FEditableStreamModelProxy::ContainsProperties(const FSoftObjectPath & Object,const TSet<FConcertPropertyChain> & Properties) const
```

Возвращает результат WrappedModel->ContainsProperties с аргументами Object, Properties. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает WrappedModel->ContainsProperties(Object, Properties)
```

<a id="sym-150178"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::ForEachReplicatedObject

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 25 · function

```
bool UE::ConcertSharedSlate::FEditableStreamModelProxy::ForEachReplicatedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object)> Delegate) const
```

Возвращает результат WrappedModel->ForEachReplicatedObject с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает WrappedModel->ForEachReplicatedObject(Delegate)
```

<a id="sym-150179"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::ForEachProperty

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 26 · function

```
bool UE::ConcertSharedSlate::FEditableStreamModelProxy::ForEachProperty(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FConcertPropertyChain & Property)> Delegate) const
```

Возвращает результат WrappedModel->ForEachProperty с аргументами Object, Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает WrappedModel->ForEachProperty(Object, Delegate)
```

<a id="sym-150180"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::GetNumProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 27 · function

```
uint32 UE::ConcertSharedSlate::FEditableStreamModelProxy::GetNumProperties(const FSoftObjectPath & Object) const
```

Возвращает результат WrappedModel->GetNumProperties с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает WrappedModel->GetNumProperties(Object)
```

<a id="sym-150181"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::OnObjectsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 28 · function

```
FOnObjectsChanged & UE::ConcertSharedSlate::FEditableStreamModelProxy::OnObjectsChanged()
```

Возвращает результат WrappedModel->OnObjectsChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–28

```
28 Возвращает WrappedModel->OnObjectsChanged()
```

<a id="sym-150182"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::OnPropertiesChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 29 · function

```
FOnPropertiesChanged & UE::ConcertSharedSlate::FEditableStreamModelProxy::OnPropertiesChanged()
```

Возвращает результат WrappedModel->OnPropertiesChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–29

```
29 Возвращает WrappedModel->OnPropertiesChanged()
```

<a id="sym-150183"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::AddObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 33 · function

```
void UE::ConcertSharedSlate::FEditableStreamModelProxy::AddObjects(TConstArrayView<UObject * > Objects)
```

Передаёт управление WrappedModel->AddObjects с аргументами Objects. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает WrappedModel->AddObjects(Objects)
```

<a id="sym-150184"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::RemoveObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 34 · function

```
void UE::ConcertSharedSlate::FEditableStreamModelProxy::RemoveObjects(TConstArrayView<FSoftObjectPath> Objects)
```

Передаёт управление WrappedModel->RemoveObjects с аргументами Objects. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает WrappedModel->RemoveObjects(Objects)
```

<a id="sym-150185"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::AddProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 35 · function

```
void UE::ConcertSharedSlate::FEditableStreamModelProxy::AddProperties(const FSoftObjectPath & Object,TConstArrayView<FConcertPropertyChain> Properties)
```

Передаёт управление WrappedModel->AddProperties с аргументами Object, Properties. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает WrappedModel->AddProperties(Object, Properties)
```

<a id="sym-150186"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::RemoveProperties

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 36 · function

```
void UE::ConcertSharedSlate::FEditableStreamModelProxy::RemoveProperties(const FSoftObjectPath & Object,TConstArrayView<FConcertPropertyChain> Properties)
```

Передаёт управление WrappedModel->RemoveProperties с аргументами Object, Properties. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает WrappedModel->RemoveProperties(Object, Properties)
```

<a id="sym-150187"></a>

## UE::ConcertSharedSlate::FEditableStreamModelProxy::GetWrappedModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/Model/Util/EditableStreamModelProxy.h, строка 41 · function

```
const TSharedRef<IEditableReplicationStreamModel> & UE::ConcertSharedSlate::FEditableStreamModelProxy::GetWrappedModel() const
```

Границы Ctags · строки 41–41

```
41 Возвращает WrappedModel
```

<a id="sym-150188"></a>

## UE::ConcertSharedSlate::IReplicationTreeColumn::CreateHeaderRowArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/IReplicationTreeColumn.h, строка 25 · prototype

```
SHeaderRow::FColumn::FArguments UE::ConcertSharedSlate::IReplicationTreeColumn::CreateHeaderRowArgs() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150189"></a>

## UE::ConcertSharedSlate::IReplicationTreeColumn::GenerateColumnWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/IReplicationTreeColumn.h, строка 27 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::IReplicationTreeColumn::GenerateColumnWidget(const FBuildArgs & InArgs)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150190"></a>

## UE::ConcertSharedSlate::IReplicationTreeColumn::PopulateSearchString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/IReplicationTreeColumn.h, строка 28 · function

```
void UE::ConcertSharedSlate::IReplicationTreeColumn::PopulateSearchString(const TTreeItemType & InItem,TArray<FString> & InOutSearchStrings) const
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-150191"></a>

## UE::ConcertSharedSlate::IReplicationTreeColumn::CanBeSorted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/IReplicationTreeColumn.h, строка 30 · function

```
bool UE::ConcertSharedSlate::IReplicationTreeColumn::CanBeSorted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-150192"></a>

## UE::ConcertSharedSlate::IReplicationTreeColumn::IsLessThan

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/IReplicationTreeColumn.h, строка 31 · function

```
bool UE::ConcertSharedSlate::IReplicationTreeColumn::IsLessThan(const TTreeItemType & Left,const TTreeItemType & Right) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-150193"></a>

## UE::ConcertSharedSlate::IReplicationTreeColumn::~IReplicationTreeColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/IReplicationTreeColumn.h, строка 33 · prototype

```
UE::ConcertSharedSlate::IReplicationTreeColumn::~IReplicationTreeColumn()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150194"></a>

## UE::ConcertSharedSlate::TReplicationColumnDelegates::DECLARE_DELEGATE_RetVal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnDelegates.h, строка 12 · prototype

```
UE::ConcertSharedSlate::TReplicationColumnDelegates::DECLARE_DELEGATE_RetVal(TSharedRef<IReplicationTreeColumn<TTreeItemType>>,FCreateColumn)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IReplicationTreeColumn<TTreeItemType>>,FCreateColumn). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-150195"></a>

## UE::ConcertSharedSlate::FColumnSortInfo::IsValid

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 28 · function

```
bool UE::ConcertSharedSlate::FColumnSortInfo::IsValid() const
```

AST · строки 28–28

```
28 Возвращает SortedColumnId != NAME_None && SortMode != EColumnSortMode::None
```

<a id="sym-150196"></a>

## UE::ConcertSharedSlate::TCheckboxColumnDelegates::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 34 · prototype

```
UE::ConcertSharedSlate::TCheckboxColumnDelegates::DECLARE_DELEGATE_RetVal_OneParam(ECheckBoxState,FGetColumnCheckboxState,const TListItemType &)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (ECheckBoxState,FGetColumnCheckboxState,const TListItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150197"></a>

## UE::ConcertSharedSlate::TCheckboxColumnDelegates::DECLARE_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 35 · prototype

```
UE::ConcertSharedSlate::TCheckboxColumnDelegates::DECLARE_DELEGATE_TwoParams(FOnColumnCheckboxChanged,bool,const TListItemType &)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColumnCheckboxChanged,bool,const TListItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-150198"></a>

## UE::ConcertSharedSlate::TCheckboxColumnDelegates::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 36 · prototype

```
UE::ConcertSharedSlate::TCheckboxColumnDelegates::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsEnabled,const TListItemType &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsEnabled,const TListItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150199"></a>

## UE::ConcertSharedSlate::TCheckboxColumnDelegates::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 37 · prototype

```
UE::ConcertSharedSlate::TCheckboxColumnDelegates::DECLARE_DELEGATE_RetVal_OneParam(FText,FGetToolTipText,const TListItemType &)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetToolTipText,const TListItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150200"></a>

## UE::ConcertSharedSlate::TCheckboxColumnDelegates::TCheckboxColumnDelegates

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 39 · function

```
UE::ConcertSharedSlate::TCheckboxColumnDelegates::TCheckboxColumnDelegates(FGetColumnCheckboxState InGetCheckboxStateDelegate,FOnColumnCheckboxChanged InOnCheckboxChangedDelegate,FGetToolTipText InGetToolTipTextDelegate={},FIsEnabled InIsEnabledDelegate={} )
```

AST · строки 39–49

```
45 Инициализирует — : GetCheckboxStateDelegate(MoveTemp(InGetCheckboxStateDelegate)) , OnCheckboxChangedDelegate(MoveTemp(InOnCheckboxChangedDelegate)) , GetToolTipTextDelegate(MoveTemp(InGetToolTipTextDelegate)) , IsEnabledDelegate(MoveTemp(InIsEnabledDelegate))
49 Пустое тело функции.
```

<a id="sym-150201"></a>

## UE::ConcertSharedSlate::TCheckboxColumnDelegates::__anon3cbaf3730102

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 59 · function

```
UE::ConcertSharedSlate::TCheckboxColumnDelegates::__anon3cbaf3730102(const TListItemType&)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [GetToolTipText = MoveTemp(InToolTipTextAttribute)]
59 Возвращает GetToolTipText.Get()
```

<a id="sym-150202"></a>

## UE::ConcertSharedSlate::TCheckboxColumnDelegates::TCheckboxColumnDelegates

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 51 · function

```
UE::ConcertSharedSlate::TCheckboxColumnDelegates::TCheckboxColumnDelegates(FGetColumnCheckboxState InGetCheckboxStateDelegate,FOnColumnCheckboxChanged InOnCheckboxChangedDelegate,TAttribute<FText> InToolTipTextAttribute,FIsEnabled InIsEnabledDelegate={} )
```

AST · строки 51–61

```
57 Инициализирует — : GetCheckboxStateDelegate(MoveTemp(InGetCheckboxStateDelegate)) , OnCheckboxChangedDelegate(MoveTemp(InOnCheckboxChangedDelegate)) , GetToolTipTextDelegate(FGetToolTipText::CreateLambda([GetToolTipText = MoveTemp(InToolTipTextAttribute)](const TListItemType&){ return GetToolTipText.Get(); })) , IsEnabledDelegate(MoveTemp(InIsEnabledDelegate))
61 Пустое тело функции.
```

<a id="sym-150203"></a>

## UE::ConcertSharedSlate::MakeCheckboxColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 74 · function

```
UE::ConcertSharedSlate::TReplicationColumnEntry UE::ConcertSharedSlate::MakeCheckboxColumn(FName ColumnId,TCheckboxColumnDelegates<TListItemType> Delegates,FText DefaultLabel,const int32 Priority,const float ColumnWidth=20.f)
```

AST · строки 74–155

```
82 Операция — class TCheckboxColumn : public UE::ConcertSharedSlate::template IReplicationTreeColumn<TListItemType> { public: TCheckboxColumn( FName ColumnId, FText DefaultLabel, const float ColumnWidth, TCheckboxColumnDelegates<TListItemType> Delegates ) : ColumnId(ColumnId) , DefaultLabel(MoveTemp(DefaultLabel)) , ColumnWidth(ColumnWidth) , Delegates(MoveTemp(Delegates)) {} virtual SHeaderRow::FColumn::FArguments CreateHeaderRowArgs() const override { return SHeaderRow::Column(ColumnId) .DefaultLabel(DefaultLabel) .FixedWidth(ColumnWidth); } virtual TSharedRef<SWidget> GenerateColumnWidget(const typename IReplicationTreeColumn<TListItemType>::FBuildArgs& InArgs) override { return SNew(SCheckBox) .ToolTipText_Lambda([GetToolTipDelegate = Delegates.GetToolTipTextDelegate, RowData = InArgs.RowItem]() { return GetToolTipDelegate.IsBound() ? GetToolTipDelegate.Execute(RowData) : FText::GetEmpty(); }) .IsEnabled_Lambda([IsEnabledDelegate = Delegates.IsEnabledDelegate, RowData = InArgs.RowItem]() { return !IsEnabledDelegate.IsBound() || IsEnabledDelegate.Execute(RowData); }) .IsChecked_Lambda([IsCheckedDelegate = Delegates.GetCheckboxStateDelegate, RowData = InArgs.RowItem]() { return IsCheckedDelegate.Execute(RowData); }) .OnCheckStateChanged_Lambda([OnChangedDelegate = Delegates.OnCheckboxChangedDelegate, RowData = InArgs.RowItem](ECheckBoxState NewState) { const bool bIsChecked = NewState == ECheckBoxState::Checked; OnChangedDelegate.Execute(bIsChecked, RowData); }); } virtual void PopulateSearchString(const TListItemType& InItem, TArray<FString>& InOutSearchStrings) const override {} virtual bool CanBeSorted() const override { return true; } virtual bool IsLessThan(const TListItemType& Left, const TListItemType& Right) const override { const bool bIsLeftChecked = Delegates.GetCheckboxStateDelegate.IsBound() && Delegates.GetCheckboxStateDelegate.Execute(Left) == ECheckBoxState::Checked; const bool bIsRightChecked = Delegates.GetCheckboxStateDelegate.IsBound() && Delegates.GetCheckboxStateDelegate.Execute(Right) == ECheckBoxState::Checked; // Less for checkbox means: checked < unchecked. !bIsRightChecked because checked == checked so it cannot be less. return bIsLeftChecked && !bIsRightChecked; } private: const FName ColumnId; const FText DefaultLabel; const float ColumnWidth; const TCheckboxColumnDelegates<TListItemType> Delegates; }
145 Вызывает check(Delegates.GetCheckboxStateDelegate.IsBound() && Delegates.OnCheckboxChangedDelegate.IsBound())
146 Возвращает { UE::ConcertSharedSlate::template TReplicationColumnDelegates<TListItemType>::FCreateColumn::CreateLambda([ColumnId, DefaultLabel, ColumnWidth, Delegates = MoveTemp(Delegates)]() { return MakeShared<TCheckboxColumn>(ColumnId, DefaultLabel, ColumnWidth, Delegates); }), ColumnId, { Priority } }
```

<a id="sym-150204"></a>

## UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::TCheckboxColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 86 · function

```
UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::TCheckboxColumn(FName ColumnId,FText DefaultLabel,const float ColumnWidth,TCheckboxColumnDelegates<TListItemType> Delegates)
```

AST · строки 86–96

```
92 Инициализирует — : ColumnId(ColumnId) , DefaultLabel(MoveTemp(DefaultLabel)) , ColumnWidth(ColumnWidth) , Delegates(MoveTemp(Delegates))
96 Пустое тело функции.
```

<a id="sym-150205"></a>

## UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::CreateHeaderRowArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 98 · function

```
SHeaderRow::FColumn::FArguments UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::CreateHeaderRowArgs() const
```

AST · строки 98–103

```
100 Возвращает SHeaderRow::Column(ColumnId) .DefaultLabel(DefaultLabel) .FixedWidth(ColumnWidth)
```

<a id="sym-150206"></a>

## UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::GenerateColumnWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 104 · function

```
TSharedRef<SWidget> UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::GenerateColumnWidget(const typename IReplicationTreeColumn<TListItemType>::FBuildArgs & InArgs)
```

AST · строки 104–124

```
106 Возвращает SNew(SCheckBox) .ToolTipText_Lambda([GetToolTipDelegate = Delegates.GetToolTipTextDelegate, RowData = InArgs.RowItem]() { return GetToolTipDelegate.IsBound() ? GetToolTipDelegate.Execute(RowData) : FText::GetEmpty(); }) .IsEnabled_Lambda([IsEnabledDelegate = Delegates.IsEnabledDelegate, RowData = InArgs.RowItem]() { return !IsEnabledDelegate.IsBound() || IsEnabledDelegate.Execute(RowData); }) .IsChecked_Lambda([IsCheckedDelegate = Delegates.GetCheckboxStateDelegate, RowData = InArgs.RowItem]() { return IsCheckedDelegate.Execute(RowData); }) .OnCheckStateChanged_Lambda([OnChangedDelegate = Delegates.OnCheckboxChangedDelegate, RowData = InArgs.RowItem](ECheckBoxState NewState) { const bool bIsChecked = NewState == ECheckBoxState::Checked; OnChangedDelegate.Execute(bIsChecked, RowData); })
```

<a id="sym-150207"></a>

## UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::GenerateColumnWidget::__anon3cbaf3730202

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 108 · function

```
UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::GenerateColumnWidget::__anon3cbaf3730202()
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [GetToolTipDelegate = Delegates.GetToolTipTextDelegate, RowData = InArgs.RowItem]
109 Возвращает GetToolTipDelegate.IsBound() ? GetToolTipDelegate.Execute(RowData) : FText::GetEmpty()
```

<a id="sym-150208"></a>

## UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::GenerateColumnWidget::__anon3cbaf3730302

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 112 · function

```
UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::GenerateColumnWidget::__anon3cbaf3730302()
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [IsEnabledDelegate = Delegates.IsEnabledDelegate, RowData = InArgs.RowItem]
113 Возвращает !IsEnabledDelegate.IsBound() || IsEnabledDelegate.Execute(RowData)
```

<a id="sym-150209"></a>

## UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::GenerateColumnWidget::__anon3cbaf3730402

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 116 · function

```
UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::GenerateColumnWidget::__anon3cbaf3730402()
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [IsCheckedDelegate = Delegates.GetCheckboxStateDelegate, RowData = InArgs.RowItem]
117 Возвращает IsCheckedDelegate.Execute(RowData)
```

<a id="sym-150210"></a>

## UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::GenerateColumnWidget::__anon3cbaf3730502

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 120 · function

```
UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::GenerateColumnWidget::__anon3cbaf3730502(ECheckBoxState NewState)
```

Лямбда AST · строки 120–123

```
119 Захват лямбды — [OnChangedDelegate = Delegates.OnCheckboxChangedDelegate, RowData = InArgs.RowItem]
121 Объявляет — const bool bIsChecked = NewState == ECheckBoxState::Checked;
122 Вызывает OnChangedDelegate.Execute(bIsChecked, RowData)
```

<a id="sym-150211"></a>

## UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::PopulateSearchString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 126 · function

```
void UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::PopulateSearchString(const TListItemType & InItem,TArray<FString> & InOutSearchStrings) const
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-150212"></a>

## UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::CanBeSorted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 128 · function

```
bool UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::CanBeSorted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–128

```
128 Возвращает true
```

<a id="sym-150213"></a>

## UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::IsLessThan

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 129 · function

```
bool UE::ConcertSharedSlate::MakeCheckboxColumn::TCheckboxColumn::IsLessThan(const TListItemType & Left,const TListItemType & Right) const
```

AST · строки 129–135

```
131 Объявляет — const bool bIsLeftChecked = Delegates.GetCheckboxStateDelegate.IsBound() && Delegates.GetCheckboxStateDelegate.Execute(Left) == ECheckBoxState::Checked;
132 Объявляет — const bool bIsRightChecked = Delegates.GetCheckboxStateDelegate.IsBound() && Delegates.GetCheckboxStateDelegate.Execute(Right) == ECheckBoxState::Checked;
134 Возвращает bIsLeftChecked && !bIsRightChecked
```

<a id="sym-150214"></a>

## UE::ConcertSharedSlate::MakeCheckboxColumn::__anon3cbaf3730602

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/ReplicationColumnsUtils.h, строка 149 · function

```
UE::ConcertSharedSlate::MakeCheckboxColumn::__anon3cbaf3730602()
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [ColumnId, DefaultLabel, ColumnWidth, Delegates = MoveTemp(Delegates)]
150 Возвращает MakeShared<TCheckboxColumn>(ColumnId, DefaultLabel, ColumnWidth, Delegates)
```

<a id="sym-150215"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/SelectionViewerColumns.h, строка 46 · prototype

```
UE::ConcertSharedSlate::ReplicationColumns::TopLevel::ENUM_CLASS_FLAGS(ENumPropertiesFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-150216"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/SelectionViewerColumns.h, строка 52 · prototype

```
FObjectColumnEntry UE::ConcertSharedSlate::ReplicationColumns::TopLevel::LabelColumn(IObjectNameModel * OptionalNameModel=nullptr,FGetObjectClass GetObjectClassDelegate={})
```

[Разбор связанной реализации](symbols-0150.md#sym-149484)

Комментарий исходника

```
@param OptionalNameModel Used to look object name. Defaults to name displayed in object path if unset.
@param GetObjectClassDelegate Used to display class icon. No icon is displayed if unset.
```

<a id="sym-150217"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/SelectionViewerColumns.h, строка 54 · prototype

```
FObjectColumnEntry UE::ConcertSharedSlate::ReplicationColumns::TopLevel::TypeColumn(FGetObjectClass GetObjectClassDelegate)
```

[Разбор связанной реализации](symbols-0150.md#sym-149495)

Комментарий исходника

```
Shows the object's type.
```

<a id="sym-150218"></a>

## UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/SelectionViewerColumns.h, строка 56 · prototype

```
FObjectColumnEntry UE::ConcertSharedSlate::ReplicationColumns::TopLevel::NumPropertiesColumn(const IReplicationStreamModel & Model UE_LIFETIMEBOUND,ENumPropertiesFlags Flags=ENumPropertiesFlags::IncludeSubobjectCounts)
```

Комментарий исходника

```
Shows the number of widgets assigned to the object.
```

<a id="sym-150219"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/SelectionViewerColumns.h, строка 72 · prototype

```
FPropertyColumnEntry UE::ConcertSharedSlate::ReplicationColumns::Property::LabelColumn()
```

[Разбор связанной реализации](symbols-0150.md#sym-149517)

<a id="sym-150220"></a>

## UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Column/SelectionViewerColumns.h, строка 73 · prototype

```
FPropertyColumnEntry UE::ConcertSharedSlate::ReplicationColumns::Property::TypeColumn()
```

[Разбор связанной реализации](symbols-0150.md#sym-149526)

<a id="sym-150221"></a>

## UE::ConcertSharedSlate::FCategoryRowGenerationArgs::FCategoryRowGenerationArgs

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Extension/CategoryRowGeneration.h, строка 26 · function

```
UE::ConcertSharedSlate::FCategoryRowGenerationArgs::FCategoryRowGenerationArgs(TArray<TSoftObjectPtr<>> ContextObjects,TAttribute<FText> HighlightText)
```

AST · строки 26–29

```
27 Инициализирует — : ContextObjects(MoveTemp(ContextObjects)) , HighlightText(MoveTemp(HighlightText))
29 Пустое тело функции.
```

<a id="sym-150222"></a>

## UE::ConcertSharedSlate::ICategoryRow::GenerateSearchTerms

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Extension/CategoryRowGeneration.h, строка 38 · prototype

```
void UE::ConcertSharedSlate::ICategoryRow::GenerateSearchTerms(const TArray<TSoftObjectPtr<>> & ContextObjects,TArray<FString> & InOutSearchTerms) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150223"></a>

## UE::ConcertSharedSlate::ICategoryRow::GetWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Extension/CategoryRowGeneration.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::ICategoryRow::GetWidget()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150224"></a>

## UE::ConcertSharedSlate::ICategoryRow::~ICategoryRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Extension/CategoryRowGeneration.h, строка 43 · prototype

```
UE::ConcertSharedSlate::ICategoryRow::~ICategoryRow()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150225"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Extension/CategoryRowGeneration.h, строка 46 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<ICategoryRow>,FCreateCategoryRow,const FCategoryRowGenerationArgs & Args)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<ICategoryRow>,FCreateCategoryRow,const FCategoryRowGenerationArgs & Args). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150226"></a>

## UE::ConcertSharedSlate::CreateDefaultCategoryGenerator

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/Extension/CategoryRowGeneration.h, строка 49 · prototype

```
FCreateCategoryRow UE::ConcertSharedSlate::CreateDefaultCategoryGenerator(TSharedRef<IObjectNameModel> NameModel)
```

[Разбор связанной реализации](symbols-0150.md#sym-149198)

Комментарий исходника

```
Creates a delegate that generates a row displaying the name of the first context object.
```

<a id="sym-150227"></a>

## UE::ConcertSharedSlate::IMultiObjectPropertyAssignmentView::SetShouldShowSubobjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IMultiObjectPropertyAssignmentView.h, строка 15 · prototype

```
void UE::ConcertSharedSlate::IMultiObjectPropertyAssignmentView::SetShouldShowSubobjects(bool bShowSubobjects)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150228"></a>

## UE::ConcertSharedSlate::IMultiObjectPropertyAssignmentView::GetShouldShowSubobjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IMultiObjectPropertyAssignmentView.h, строка 17 · prototype

```
bool UE::ConcertSharedSlate::IMultiObjectPropertyAssignmentView::GetShouldShowSubobjects() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150229"></a>

## UE::ConcertSharedSlate::IMultiReplicationStreamEditor::GetEditorBase

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IMultiReplicationStreamEditor.h, строка 23 · prototype

```
IReplicationStreamEditor & UE::ConcertSharedSlate::IMultiReplicationStreamEditor::GetEditorBase() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150230"></a>

## UE::ConcertSharedSlate::IMultiReplicationStreamEditor::GetMultiStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IMultiReplicationStreamEditor.h, строка 26 · prototype

```
IEditableMultiReplicationStreamModel & UE::ConcertSharedSlate::IMultiReplicationStreamEditor::GetMultiStreamModel() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150231"></a>

## UE::ConcertSharedSlate::IMultiReplicationStreamEditor::GetConsolidatedModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IMultiReplicationStreamEditor.h, строка 29 · prototype

```
IEditableReplicationStreamModel & UE::ConcertSharedSlate::IMultiReplicationStreamEditor::GetConsolidatedModel() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150232"></a>

## UE::ConcertSharedSlate::IPropertyAssignmentView::RefreshData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyAssignmentView.h, строка 53 · prototype

```
void UE::ConcertSharedSlate::IPropertyAssignmentView::RefreshData(const TArray<TSoftObjectPtr<>> & Objects,const IReplicationStreamModel & Model)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150233"></a>

## UE::ConcertSharedSlate::IPropertyAssignmentView::RequestRefilter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyAssignmentView.h, строка 56 · prototype

```
void UE::ConcertSharedSlate::IPropertyAssignmentView::RequestRefilter() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150234"></a>

## UE::ConcertSharedSlate::IPropertyAssignmentView::RequestResortForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyAssignmentView.h, строка 62 · prototype

```
void UE::ConcertSharedSlate::IPropertyAssignmentView::RequestResortForColumn(const FName & ColumnId)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150235"></a>

## UE::ConcertSharedSlate::IPropertyAssignmentView::GetWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyAssignmentView.h, строка 65 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::IPropertyAssignmentView::GetWidget()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150236"></a>

## UE::ConcertSharedSlate::IPropertyAssignmentView::GetDisplayedGroups

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyAssignmentView.h, строка 68 · prototype

```
TArray<FObjectGroup> UE::ConcertSharedSlate::IPropertyAssignmentView::GetDisplayedGroups() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150237"></a>

## UE::ConcertSharedSlate::IPropertyAssignmentView::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyAssignmentView.h, строка 70 · prototype

```
UE::ConcertSharedSlate::IPropertyAssignmentView::DECLARE_MULTICAST_DELEGATE(FOnSelectionChanged)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-150238"></a>

## UE::ConcertSharedSlate::IPropertyAssignmentView::OnObjectGroupsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyAssignmentView.h, строка 72 · prototype

```
FOnSelectionChanged & UE::ConcertSharedSlate::IPropertyAssignmentView::OnObjectGroupsChanged()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150239"></a>

## UE::ConcertSharedSlate::IPropertyAssignmentView::~IPropertyAssignmentView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyAssignmentView.h, строка 74 · prototype

```
UE::ConcertSharedSlate::IPropertyAssignmentView::~IPropertyAssignmentView()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150240"></a>

## UE::ConcertSharedSlate::IPropertyTreeView::RefreshPropertyData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyTreeView.h, строка 48 · function

```
void UE::ConcertSharedSlate::IPropertyTreeView::RefreshPropertyData(const TSet<FConcertPropertyChain> & PropertiesToDisplay,const FSoftClassPath & Class,bool bCanReuseExistingRowItems=true)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-150241"></a>

## UE::ConcertSharedSlate::IPropertyTreeView::RefreshPropertyData

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyTreeView.h, строка 58 · prototype

```
void UE::ConcertSharedSlate::IPropertyTreeView::RefreshPropertyData(const TArray<FPropertyAssignmentEntry> & Entries,bool bCanReuseExistingRowItems=true)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150242"></a>

## UE::ConcertSharedSlate::IPropertyTreeView::RequestRefilter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyTreeView.h, строка 61 · prototype

```
void UE::ConcertSharedSlate::IPropertyTreeView::RequestRefilter() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150243"></a>

## UE::ConcertSharedSlate::IPropertyTreeView::RequestResortForColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyTreeView.h, строка 67 · prototype

```
void UE::ConcertSharedSlate::IPropertyTreeView::RequestResortForColumn(const FName & ColumnId)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150244"></a>

## UE::ConcertSharedSlate::IPropertyTreeView::RequestScrollIntoView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyTreeView.h, строка 70 · prototype

```
void UE::ConcertSharedSlate::IPropertyTreeView::RequestScrollIntoView(const FConcertPropertyChain & PropertyChain)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150245"></a>

## UE::ConcertSharedSlate::IPropertyTreeView::GetWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyTreeView.h, строка 73 · prototype

```
TSharedRef<SWidget> UE::ConcertSharedSlate::IPropertyTreeView::GetWidget()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150246"></a>

## UE::ConcertSharedSlate::IPropertyTreeView::~IPropertyTreeView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IPropertyTreeView.h, строка 75 · prototype

```
UE::ConcertSharedSlate::IPropertyTreeView::~IPropertyTreeView()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150247"></a>

## UE::ConcertSharedSlate::IReplicationStreamViewer::Refresh

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IReplicationStreamViewer.h, строка 21 · prototype

```
void UE::ConcertSharedSlate::IReplicationStreamViewer::Refresh()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150248"></a>

## UE::ConcertSharedSlate::IReplicationStreamViewer::RequestObjectColumnResort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IReplicationStreamViewer.h, строка 27 · prototype

```
void UE::ConcertSharedSlate::IReplicationStreamViewer::RequestObjectColumnResort(const FName & ColumnId)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150249"></a>

## UE::ConcertSharedSlate::IReplicationStreamViewer::RequestPropertyColumnResort

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IReplicationStreamViewer.h, строка 32 · prototype

```
void UE::ConcertSharedSlate::IReplicationStreamViewer::RequestPropertyColumnResort(const FName & ColumnId)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150250"></a>

## UE::ConcertSharedSlate::IReplicationStreamViewer::GetObjectsBeingPropertyEdited

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IReplicationStreamViewer.h, строка 36 · prototype

```
UE_API TArray<FSoftObjectPath> UE::ConcertSharedSlate::IReplicationStreamViewer::GetObjectsBeingPropertyEdited() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149200)

Комментарий исходника

```
@return The objects for which the properties are being edited / displayed.
```

<a id="sym-150251"></a>

## UE::ConcertSharedSlate::IReplicationStreamViewer::SetSelectedObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IReplicationStreamViewer.h, строка 39 · prototype

```
void UE::ConcertSharedSlate::IReplicationStreamViewer::SetSelectedObjects(TConstArrayView<TSoftObjectPtr<>> Objects)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150252"></a>

## UE::ConcertSharedSlate::IReplicationStreamViewer::GetSelectedObjects

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IReplicationStreamViewer.h, строка 41 · prototype

```
TArray<TSoftObjectPtr<>> UE::ConcertSharedSlate::IReplicationStreamViewer::GetSelectedObjects() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150253"></a>

## UE::ConcertSharedSlate::IReplicationStreamViewer::~IReplicationStreamViewer

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Editor/View/IReplicationStreamViewer.h, строка 43 · prototype

```
UE::ConcertSharedSlate::IReplicationStreamViewer::~IReplicationStreamViewer()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150254"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/PropertyAssignmentViewFactory.h, строка 22 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam(EFilterResult,FFilterPropertyData,const FPropertyData &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (EFilterResult,FFilterPropertyData,const FPropertyData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150255"></a>

## UE::ConcertSharedSlate::CreatePerObjectAssignmentView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/PropertyAssignmentViewFactory.h, строка 43 · prototype

```
TSharedRef<IPropertyAssignmentView> UE::ConcertSharedSlate::CreatePerObjectAssignmentView(FCreatePerObjectAssignmentViewParams Params={})
```

[Разбор связанной реализации](symbols-0150.md#sym-149627)

Комментарий исходника

```
Creates a view that shows the properties of the object the user clicks.

This basically just wraps IPropertyTreeView.
You can customize the tree view by injecting columns (@see CreateSearchablePropertyTreeView).
```

<a id="sym-150256"></a>

## UE::ConcertSharedSlate::CreateMultiObjectAssignmentView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/PropertyAssignmentViewFactory.h, строка 69 · prototype

```
TSharedRef<IMultiObjectPropertyAssignmentView> UE::ConcertSharedSlate::CreateMultiObjectAssignmentView(FCreateMultiObjectAssignmentViewParams Params={})
```

[Разбор связанной реализации](symbols-0150.md#sym-149628)

Комментарий исходника

```
Creates a view that shows the properties of the object the user clicks and its subobjects.
You can customize the tree view by injecting columns (@see CreateSearchablePropertyTreeView).
```

<a id="sym-150257"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/PropertyTreeFactory.h, строка 25 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam(EFilterResult,FFilterPropertyData,const FPropertyData &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (EFilterResult,FFilterPropertyData,const FPropertyData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150258"></a>

## UE::ConcertSharedSlate::CreateSearchablePropertyTreeView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/PropertyTreeFactory.h, строка 66 · prototype

```
TSharedRef<IPropertyTreeView> UE::ConcertSharedSlate::CreateSearchablePropertyTreeView(FCreatePropertyTreeViewParams Params={})
```

[Разбор связанной реализации](symbols-0150.md#sym-149624)

Комментарий исходника

```
Creates a tree view that uses a search box for filtering items.
You can customize this tree view by adding custom widgets and columns into the property view.
```

<a id="sym-150259"></a>

## UE::ConcertSharedSlate::CreateReadOnlyStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/ReplicationWidgetFactories.h, строка 39 · prototype

```
TSharedRef<IReplicationStreamModel> UE::ConcertSharedSlate::CreateReadOnlyStreamModel(TAttribute<const FConcertObjectReplicationMap * > ReplicationMapAttribute)
```

[Разбор связанной реализации](symbols-0150.md#sym-149621)

Комментарий исходника

```
Creates a stream model that will only read from ReplicationMapAttribute.
```

<a id="sym-150260"></a>

## UE::ConcertSharedSlate::CreateBaseStreamModel

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/ReplicationWidgetFactories.h, строка 51 · prototype

```
TSharedRef<IEditableReplicationStreamModel> UE::ConcertSharedSlate::CreateBaseStreamModel(TAttribute<FConcertObjectReplicationMap * > ReplicationMapAttribute,TSharedPtr<IStreamExtender> Extender=nullptr)
```

[Разбор связанной реализации](symbols-0150.md#sym-149622)

Комментарий исходника

```
Creates a model that can be passed to CreateEditor.

@param ReplicationMapAttribute Getter for extracting the FConcertObjectReplicationMap to edit
@param Extender Optional callbacks for adding additional properties and objects when an object is added to the model

@return A model that will edit the FConcertObjectReplicationMap.
```

<a id="sym-150261"></a>

## UE::ConcertSharedSlate::CreateBaseStreamEditor

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/ReplicationWidgetFactories.h, строка 152 · prototype

```
TSharedRef<IReplicationStreamEditor> UE::ConcertSharedSlate::CreateBaseStreamEditor(FCreateEditorParams EditorParams,FCreateViewerParams ViewerParams)
```

[Разбор связанной реализации](symbols-0150.md#sym-149623)

Комментарий исходника

```
Creates a base replication stream editor.

This editor implements base functionality for adding objects but has NO logic for editing properties.
You are expected to inject widgets or columns, which implement editing properties.
@see ConcertClientSharedSlate::CreateDefaultStreamEditor, which adds a checkbox to the start of every property row.

The editor consists of two or three areas (depending whether on whether SubobjectView was specified), which share similar workflows the level editor:
1. Root objects, similar to world outliner:
	- Similar to World Outliner: Displays top-level objects, i.e. actors, are added here.
	- FCreateEditorParams::ObjectSource is used to build a combo button through which new objects can be added.
2. Properties: Shows properties of the selected root object and / or subobjects.
```

<a id="sym-150262"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/ReplicationWidgetFactories.h, строка 154 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<IEditableReplicationStreamModel>,FGetAutoAssignTarget,TConstArrayView<UObject * >)
```

Явное объявление · строки 154–154

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IEditableReplicationStreamModel>,FGetAutoAssignTarget,TConstArrayView<UObject * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150263"></a>

## UE::ConcertSharedSlate::CreateBaseMultiStreamEditor

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/ReplicationWidgetFactories.h, строка 209 · prototype

```
TSharedRef<IMultiReplicationStreamEditor> UE::ConcertSharedSlate::CreateBaseMultiStreamEditor(FCreateMultiStreamEditorParams EditorParams,FCreateViewerParams ViewerParams)
```

[Разбор связанной реализации](symbols-0150.md#sym-149629)

Комментарий исходника

```
Creates an editor that displays multiple streams in a single widget.

This editor consolidates all replicated objects into a single UI and display all properties in the class.
You are supposed to inject custom columns into the property section for assigning specific properties
to the streams in the IEditableReplicationStreamModel.

@note This editor does NOT create any UI for changing the assigned properties. You are supposed to inject column widgets to the property rows for this.
```

<a id="sym-150264"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Utils/ReplicationWidgetDelegates.h, строка 28 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_TwoParams(bool,FSortPropertyPredicate,const FPropertyData & Left,const FPropertyData & Right)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FSortPropertyPredicate,const FPropertyData & Left,const FPropertyData & Right). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-150265"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Utils/ReplicationWidgetDelegates.h, строка 31 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_TwoParams(FExtendObjectMenu,FMenuBuilder &,TConstArrayView<TSoftObjectPtr<>> ContextObjects)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FExtendObjectMenu,FMenuBuilder &,TConstArrayView<TSoftObjectPtr<>> ContextObjects). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-150266"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Utils/ReplicationWidgetDelegates.h, строка 34 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam(FSoftClassPath,FGetObjectClass,const TSoftObjectPtr<> &)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FSoftClassPath,FGetObjectClass,const TSoftObjectPtr<> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150267"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Utils/ReplicationWidgetDelegates.h, строка 37 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam(bool,FShouldDisplayObject,const FSoftObjectPath & ObjectPath)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldDisplayObject,const FSoftObjectPath & ObjectPath). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150268"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Utils/ReplicationWidgetDelegates.h, строка 40 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_OneParam(FSelectObjectsFromComboButton,TConstArrayView<FSelectableObjectInfo>)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FSelectObjectsFromComboButton,TConstArrayView<FSelectableObjectInfo>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-150269"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Utils/ReplicationWidgetDelegates.h, строка 43 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FMakeObjectRowOverlayWidget,const FReplicatedObjectData & ObjectData)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FMakeObjectRowOverlayWidget,const FReplicatedObjectData & ObjectData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150270"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Replication/Utils/ReplicationWidgetDelegates.h, строка 49 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FWrapOutlinerWidget,const TSharedRef<SWidget> & OutlinerWidget)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FWrapOutlinerWidget,const TSharedRef<SWidget> & OutlinerWidget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150271"></a>

## SConcertScrollBox::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertScrollBox.h, строка 30 · function

```
SConcertScrollBox::SLATE_BEGIN_ARGS(SConcertScrollBox)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-150272"></a>

## SConcertScrollBox::SLATE_SLOT_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertScrollBox.h, строка 31 · prototype

```
SConcertScrollBox::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-150273"></a>

## SConcertScrollBox::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertScrollBox.h, строка 40 · prototype

```
UE_API void SConcertScrollBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149630)

Комментарий исходника

```
Construct a custom ScrollBox that automatically scrolls to the bottom if the user is not currently scrolling.

@param InArgs The Slate argument list.
@param ConstructUnderMajorTab The major tab which will contain the Session History widget.
```

<a id="sym-150274"></a>

## SConcertScrollBox::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertScrollBox.h, строка 43 · prototype

```
UE_API void SConcertScrollBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0150.md#sym-149631)

Комментарий исходника

```
SWidget interface.
```

<a id="sym-150275"></a>

## SConcertScrollBox::Slot

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertScrollBox.h, строка 49 · prototype

```
UE_API FSlot::FSlotArguments SConcertScrollBox::Slot()
```

[Разбор связанной реализации](symbols-0150.md#sym-149632)

Комментарий исходника

```
@return a new slot. Slots contain children for SScrollBox
```

<a id="sym-150276"></a>

## SConcertScrollBox::HandleUserScrolled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertScrollBox.h, строка 54 · prototype

```
UE_API void SConcertScrollBox::HandleUserScrolled(float)
```

[Разбор связанной реализации](symbols-0150.md#sym-149633)

Комментарий исходника

```
Delegate called to handle a user scrolling.
```

<a id="sym-150277"></a>

## SConcertScrollBox::IsAtBottom

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertScrollBox.h, строка 57 · prototype

```
UE_API bool SConcertScrollBox::IsAtBottom()
```

[Разбор связанной реализации](symbols-0150.md#sym-149634)

Комментарий исходника

```
Checks if the scrollbar is currently at the bottom of its track.
```

<a id="sym-150278"></a>

## SConcertScrollBox::HandleScrollToStart

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertScrollBox.h, строка 60 · prototype

```
UE_API FReply SConcertScrollBox::HandleScrollToStart()
```

[Разбор связанной реализации](symbols-0150.md#sym-149635)

Комментарий исходника

```
Callback for scrolling to the start of the list.
```

<a id="sym-150279"></a>

## SConcertScrollBox::HandleScrollToEnd

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertScrollBox.h, строка 63 · prototype

```
UE_API FReply SConcertScrollBox::HandleScrollToEnd()
```

[Разбор связанной реализации](symbols-0150.md#sym-149636)

Комментарий исходника

```
Callback for scrolling to the end of the list.
```

<a id="sym-150280"></a>

## SConcertScrollBox::HandleScrollButtonsVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertScrollBox.h, строка 66 · prototype

```
UE_API EVisibility SConcertScrollBox::HandleScrollButtonsVisibility() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149638)

Комментарий исходника

```
Callback for getting the ScrollBar buttons visibility.
```

<a id="sym-150281"></a>

## SConcertScrollBox::CreateScrollBarButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertScrollBox.h, строка 69 · prototype

```
UE_API TSharedRef<SButton> SConcertScrollBox::CreateScrollBarButton(const FText & InToolTip,const FString & InIcon,FOnClicked OnClickedDelegate) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149637)

Комментарий исходника

```
Creates a button with the FontAwesome font.
```

<a id="sym-150282"></a>

## SConcertSessionRecovery::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 23 · function

```
SConcertSessionRecovery::SLATE_BEGIN_ARGS(SConcertSessionRecovery)
```

AST · строки 23–36

```
24 Инициализирует — : _WithClientAvatarColorColumn(false) , _WithClientNameColumn(false) , _WithOperationColumn(true) , _WithPackageColumn(false) , _DetailsAreaVisibility(EVisibility::Collapsed) , _IsConnectionActivityFilteringEnabled(false) , _IsLockActivityFilteringEnabled(false) , _IsPackageActivityFilteringEnabled(true) , _IsTransactionActivityFilteringEnabled(true) , _IsReplicationActivityFilteringEnabled(true) , _IsIgnoredActivityFilteringEnabled(false) , _AreRecoverAllAndCancelButtonsVisible(true) , _IsRecoverThroughButtonsVisible(true)
36 Пустое тело функции.
```

<a id="sym-150283"></a>

## SConcertSessionRecovery::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 39 · prototype

```
SConcertSessionRecovery::SLATE_ARGUMENT(FText,IntroductionText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
An introduction text to put the user in context.
```

<a id="sym-150284"></a>

## SConcertSessionRecovery::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 103 · prototype

```
UE_API void SConcertSessionRecovery::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149639)

Комментарий исходника

```
Construct the recovery widget.
@param InArgs The widgets arguments and attributes.
```

<a id="sym-150285"></a>

## SConcertSessionRecovery::GetRecoverThroughItem

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 106 · function

```
TSharedPtr<FConcertSessionActivity> SConcertSessionRecovery::GetRecoverThroughItem()
```

AST · строки 106–106

```
106 Возвращает RecoveryThroughItem
```

<a id="sym-150286"></a>

## SConcertSessionRecovery::Reset

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 109 · prototype

```
UE_API void SConcertSessionRecovery::Reset()
```

[Разбор связанной реализации](symbols-0150.md#sym-149645)

Комментарий исходника

```
Removes all activities from the view and reset the activity stream.
```

<a id="sym-150287"></a>

## SConcertSessionRecovery::GetTotalActivityNum

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 112 · prototype

```
UE_API int32 SConcertSessionRecovery::GetTotalActivityNum() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149646)

Комментарий исходника

```
Returns the total number of activities currently stored (no filter applied).
```

<a id="sym-150288"></a>

## SConcertSessionRecovery::GetRecoverAllButtonTooltip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 115 · prototype

```
UE_API FText SConcertSessionRecovery::GetRecoverAllButtonTooltip() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149650)

Комментарий исходника

```
Returns the tooltip shown for the 'Recovery All' button.
```

<a id="sym-150289"></a>

## SConcertSessionRecovery::GetMostRecentActivity

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 118 · prototype

```
UE_API TSharedPtr<FConcertSessionActivity> SConcertSessionRecovery::GetMostRecentActivity() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149647)

Комментарий исходника

```
Returns the most recent activity available, ignoring the current filter.
```

<a id="sym-150290"></a>

## SConcertSessionRecovery::MakeColumns

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 122 · prototype

```
UE_API TArray<FActivityColumn> SConcertSessionRecovery::MakeColumns(const FArguments & InArgs) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149641)

<a id="sym-150291"></a>

## SConcertSessionRecovery::OnSearchTextChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 124 · prototype

```
UE_API void SConcertSessionRecovery::OnSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0150.md#sym-149651)

<a id="sym-150292"></a>

## SConcertSessionRecovery::OnSearchTextCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 125 · prototype

```
UE_API void SConcertSessionRecovery::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0150.md#sym-149652)

<a id="sym-150293"></a>

## SConcertSessionRecovery::HighlightSearchText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 126 · prototype

```
UE_API FText SConcertSessionRecovery::HighlightSearchText() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149653)

<a id="sym-150294"></a>

## SConcertSessionRecovery::OnCancelRecoveryClicked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 128 · prototype

```
UE_API FReply SConcertSessionRecovery::OnCancelRecoveryClicked()
```

[Разбор связанной реализации](symbols-0150.md#sym-149654)

<a id="sym-150295"></a>

## SConcertSessionRecovery::OnRecoverAllClicked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 129 · prototype

```
UE_API FReply SConcertSessionRecovery::OnRecoverAllClicked()
```

[Разбор связанной реализации](symbols-0150.md#sym-149655)

<a id="sym-150296"></a>

## SConcertSessionRecovery::GetRecoverThroughButtonVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 131 · prototype

```
UE_API EVisibility SConcertSessionRecovery::GetRecoverThroughButtonVisibility(TSharedPtr<FConcertSessionActivity> Activity)
```

[Разбор связанной реализации](symbols-0150.md#sym-149648)

<a id="sym-150297"></a>

## SConcertSessionRecovery::GetRecoverThroughButtonTooltip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 132 · prototype

```
UE_API FText SConcertSessionRecovery::GetRecoverThroughButtonTooltip() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149649)

<a id="sym-150298"></a>

## SConcertSessionRecovery::MakeRecoverThroughWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 133 · prototype

```
UE_API TSharedPtr<SWidget> SConcertSessionRecovery::MakeRecoverThroughWidget(TWeakPtr<FConcertSessionActivity>,const FName &)
```

[Разбор связанной реализации](symbols-0150.md#sym-149642)

<a id="sym-150299"></a>

## SConcertSessionRecovery::RecoverThrough

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 134 · prototype

```
UE_API void SConcertSessionRecovery::RecoverThrough(TSharedPtr<FConcertSessionActivity> Item)
```

[Разбор связанной реализации](symbols-0150.md#sym-149656)

<a id="sym-150300"></a>

## SConcertSessionRecovery::DismissWindow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SConcertSessionRecovery.h, строка 137 · prototype

```
UE_API void SConcertSessionRecovery::DismissWindow()
```

[Разбор связанной реализации](symbols-0150.md#sym-149657)

Комментарий исходника

```
Close the windows hosting this recovery widget.
```

<a id="sym-150301"></a>

## SPackageDetails::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SPackageDetails.h, строка 17 · function

```
SPackageDetails::SLATE_BEGIN_ARGS(SPackageDetails)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-150302"></a>

## SPackageDetails::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SPackageDetails.h, строка 19 · prototype

```
SPackageDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-150303"></a>

## SPackageDetails::SetPackageInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SPackageDetails.h, строка 34 · prototype

```
UE_API void SPackageDetails::SetPackageInfo(const FConcertPackageInfo & InPackageInfo,const int64 InRevision,const FString & InModifiedBy)
```

[Разбор связанной реализации](symbols-0150.md#sym-149662)

Комментарий исходника

```
Set the current package to have its details displayed.
@param InPackageInfo The current package to have its info displayed.
@param InRevision The target package's revision.
@param InModifiedBy The username of the user who modified the package.
```

<a id="sym-150304"></a>

## SPackageDetails::HandleGenerateRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/SPackageDetails.h, строка 50 · prototype

```
UE_API TSharedRef<ITableRow> SPackageDetails::HandleGenerateRow(FListItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149663)

Комментарий исходника

```
Callback for generating package info rows.
```

<a id="sym-150305"></a>

## FActivityColumn::DECLARE_DELEGATE_ThreeParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/ActivityColumn.h, строка 20 · function

```
FActivityColumn::DECLARE_DELEGATE_ThreeParams(FGenerateColumnWidget,const TSharedRef<SConcertSessionActivities> & Owner,const TSharedRef<FConcertSessionActivity> &,SOverlay::FScopedWidgetSlotArguments & Slot)
```

Границы Ctags · строки 20–35

```
35 Пустое тело функции.
```

<a id="sym-150306"></a>

## FActivityColumn::GenerateColumnWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/ActivityColumn.h, строка 38 · function

```
FActivityColumn & FActivityColumn::GenerateColumnWidget(FGenerateColumnWidget Callback)
```

Границы Ctags · строки 38–38

```
38 Записывает в GenerateColumnWidgetCallback значение MoveTemp(Callback)
38 Возвращает *this
```

<a id="sym-150307"></a>

## FActivityColumn::PopulateSearchString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/ActivityColumn.h, строка 40 · function

```
FActivityColumn & FActivityColumn::PopulateSearchString(FPopulateSearchString Callback)
```

Границы Ctags · строки 40–40

```
40 Записывает в PopulateSearchStringCallback значение MoveTemp(Callback)
40 Возвращает *this
```

<a id="sym-150308"></a>

## FActivityColumn::ColumnSortOrder

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/ActivityColumn.h, строка 43 · function

```
FActivityColumn & FActivityColumn::ColumnSortOrder(int32 NewValue)
```

Границы Ctags · строки 43–43

```
43 Записывает в ColumnSortOrderValue значение NewValue
43 Возвращает *this
```

<a id="sym-150309"></a>

## FActivityColumn::BuildColumnWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/ActivityColumn.h, строка 45 · prototype

```
UE_API void FActivityColumn::BuildColumnWidget(const TSharedRef<SConcertSessionActivities> & Owner,const TSharedRef<FConcertSessionActivity> & Activity,SOverlay::FScopedWidgetSlotArguments & Slot) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149664)

<a id="sym-150310"></a>

## FActivityColumn::ExecutePopulateSearchString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/ActivityColumn.h, строка 46 · prototype

```
UE_API void FActivityColumn::ExecutePopulateSearchString(const TSharedRef<SConcertSessionActivities> & Owner,const FConcertSessionActivity & Activity,TArray<FString> & ExistingSearchStrings) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149665)

<a id="sym-150311"></a>

## FActivityColumn::GetColumnSortOrderValue

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/ActivityColumn.h, строка 47 · function

```
int32 FActivityColumn::GetColumnSortOrderValue() const
```

AST · строки 47–47

```
47 Возвращает ColumnSortOrderValue
```

<a id="sym-150312"></a>

## UE::ConcertSharedSlate::IConcertReflectionDataProvider::SetTransactionContext

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/IConcertReflectionDataProvider.h, строка 18 · prototype

```
void UE::ConcertSharedSlate::IConcertReflectionDataProvider::SetTransactionContext(const FConcertTransactionEventBase & InTransaction)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150313"></a>

## UE::ConcertSharedSlate::ActivityColumn::DateTime

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/PredefinedActivityColumns.h, строка 31 · prototype

```
FActivityColumn UE::ConcertSharedSlate::ActivityColumn::DateTime()
```

[Разбор связанной реализации](symbols-0150.md#sym-149667)

Комментарий исходника

```
Required
```

<a id="sym-150314"></a>

## UE::ConcertSharedSlate::ActivityColumn::Summary

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/PredefinedActivityColumns.h, строка 32 · prototype

```
FActivityColumn UE::ConcertSharedSlate::ActivityColumn::Summary()
```

[Разбор связанной реализации](symbols-0150.md#sym-149671)

<a id="sym-150315"></a>

## UE::ConcertSharedSlate::ActivityColumn::AvatarColor

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/PredefinedActivityColumns.h, строка 35 · prototype

```
FActivityColumn UE::ConcertSharedSlate::ActivityColumn::AvatarColor()
```

[Разбор связанной реализации](symbols-0150.md#sym-149674)

Комментарий исходника

```
Optional
```

<a id="sym-150316"></a>

## UE::ConcertSharedSlate::ActivityColumn::ClientName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/PredefinedActivityColumns.h, строка 36 · prototype

```
FActivityColumn UE::ConcertSharedSlate::ActivityColumn::ClientName()
```

[Разбор связанной реализации](symbols-0150.md#sym-149676)

<a id="sym-150317"></a>

## UE::ConcertSharedSlate::ActivityColumn::Operation

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/PredefinedActivityColumns.h, строка 37 · prototype

```
FActivityColumn UE::ConcertSharedSlate::ActivityColumn::Operation()
```

[Разбор связанной реализации](symbols-0150.md#sym-149679)

<a id="sym-150318"></a>

## UE::ConcertSharedSlate::ActivityColumn::Package

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/PredefinedActivityColumns.h, строка 38 · prototype

```
FActivityColumn UE::ConcertSharedSlate::ActivityColumn::Package()
```

[Разбор связанной реализации](symbols-0150.md#sym-149682)

<a id="sym-150319"></a>

## ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 47 · prototype

```
ENUM_CLASS_FLAGS(EConcertActivityFilterFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-150320"></a>

## SConcertSessionActivities::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 85 · function

```
SConcertSessionActivities::SLATE_BEGIN_ARGS(SConcertSessionActivities)
```

AST · строки 85–99

```
86 Инициализирует — : _OnFetchActivities() , _OnMapActivityToClient() , _OnMakeColumnOverlayWidget() , _TimeFormat(ETimeFormat::Relative) , _ConnectionActivitiesVisibility(EVisibility::Hidden) , _LockActivitiesVisibility(EVisibility::Hidden) , _PackageActivitiesVisibility(EVisibility::Visible) , _TransactionActivitiesVisibility(EVisibility::Visible) , _ReplicationActivitiesVisibility(EVisibility::Hidden) , _IgnoredActivitiesVisibility(EVisibility::Hidden) , _DetailsAreaVisibility(EVisibility::Hidden) , _IsAutoScrollEnabled(false) , _DarkenMutedActivities(true)
99 Пустое тело функции.
```

<a id="sym-150321"></a>

## SConcertSessionActivities::SLATE_EVENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 102 · prototype

```
SConcertSessionActivities::SLATE_EVENT(FFetchActivitiesFunc,OnFetchActivities)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
If bound, invoked to populate the view.
```

<a id="sym-150322"></a>

## SConcertSessionActivities::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 175 · prototype

```
UE_API void SConcertSessionActivities::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149697)

Комментарий исходника

```
Construct the recovery widget.
@param InArgs The widgets arguments and attributes.
```

<a id="sym-150323"></a>

## SConcertSessionActivities::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 178 · prototype

```
UE_API void SConcertSessionActivities::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0150.md#sym-149708)

Комментарий исходника

```
Requests and consumes more activities if needed and/or possible.
```

<a id="sym-150324"></a>

## SConcertSessionActivities::GetSelectedActivity

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 181 · prototype

```
UE_API TSharedPtr<FConcertSessionActivity> SConcertSessionActivities::GetSelectedActivity() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149728)

Комментарий исходника

```
Returns the activity selected or null if none is selected.
```

<a id="sym-150325"></a>

## SConcertSessionActivities::GetSelectedActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 183 · prototype

```
UE_API TArray<TSharedPtr<FConcertSessionActivity>> SConcertSessionActivities::GetSelectedActivities() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149729)

Комментарий исходника

```
Returns all selected activities
```

<a id="sym-150326"></a>

## SConcertSessionActivities::GetTotalActivityNum

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 186 · function

```
int32 SConcertSessionActivities::GetTotalActivityNum() const
```

Возвращает результат AllActivities.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает AllActivities.Num()
```

<a id="sym-150327"></a>

## SConcertSessionActivities::GetDisplayedActivityNum

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 189 · function

```
int32 SConcertSessionActivities::GetDisplayedActivityNum() const
```

Возвращает результат Activities.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает Activities.Num()
```

<a id="sym-150328"></a>

## SConcertSessionActivities::GetIgnoredActivityNum

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 192 · function

```
int32 SConcertSessionActivities::GetIgnoredActivityNum() const
```

AST · строки 192–192

```
192 Возвращает IgnoredActivityNum
```

<a id="sym-150329"></a>

## SConcertSessionActivities::GetMostRecentActivity

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 195 · prototype

```
UE_API TSharedPtr<FConcertSessionActivity> SConcertSessionActivities::GetMostRecentActivity() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149730)

Комментарий исходника

```
Returns the most recent activity available, ignoring the current filter.
```

<a id="sym-150330"></a>

## SConcertSessionActivities::IsLastColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 198 · prototype

```
UE_API bool SConcertSessionActivities::IsLastColumn(const FName & ColumnId) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149731)

Комментарий исходника

```
Returns true if the column names is the last one (most right one).
```

<a id="sym-150331"></a>

## SConcertSessionActivities::ResetActivityList

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 201 · prototype

```
UE_API void SConcertSessionActivities::ResetActivityList()
```

[Разбор связанной реализации](symbols-0150.md#sym-149723)

Комментарий исходника

```
Clears all activities displayed.
```

<a id="sym-150332"></a>

## SConcertSessionActivities::Append

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 204 · prototype

```
UE_API void SConcertSessionActivities::Append(TSharedPtr<FConcertSessionActivity> Activity)
```

[Разбор связанной реализации](symbols-0150.md#sym-149721)

Комментарий исходника

```
Append an activity to the view. Used to populate the view from a live session.
```

<a id="sym-150333"></a>

## SConcertSessionActivities::RequestRefresh

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 207 · prototype

```
UE_API void SConcertSessionActivities::RequestRefresh()
```

[Разбор связанной реализации](symbols-0150.md#sym-149722)

Комментарий исходника

```
Request the view to refresh.
```

<a id="sym-150334"></a>

## SConcertSessionActivities::UpdateTextFilter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 210 · prototype

```
UE_API FText SConcertSessionActivities::UpdateTextFilter(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0150.md#sym-149725)

Комментарий исходника

```
Asks the view to update the text search filter.
```

<a id="sym-150335"></a>

## SConcertSessionActivities::OnColumnVisibilitySettingsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 212 · prototype

```
UE_API void SConcertSessionActivities::OnColumnVisibilitySettingsChanged(const FColumnVisibilitySnapshot & ColumnSnapshot)
```

[Разбор связанной реализации](symbols-0150.md#sym-149726)

<a id="sym-150336"></a>

## SConcertSessionActivities::GetHighlightText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 214 · function

```
const TAttribute<FText> & SConcertSessionActivities::GetHighlightText() const
```

Границы Ctags · строки 214–214

```
214 Возвращает HighlightText
```

<a id="sym-150337"></a>

## SConcertSessionActivities::GetTimeFormat

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 215 · function

```
const TAttribute<ETimeFormat> & SConcertSessionActivities::GetTimeFormat() const
```

Границы Ctags · строки 215–215

```
215 Возвращает TimeFormat
```

<a id="sym-150338"></a>

## SConcertSessionActivities::GetClientInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 216 · function

```
TOptional<FConcertClientInfo> SConcertSessionActivities::GetClientInfo(const FGuid & Guid) const
```

AST · строки 216–216

```
216 Возвращает GetActivityUserFn.IsBound() ? GetActivityUserFn.Execute(Guid) : TOptional<FConcertClientInfo>{}
```

<a id="sym-150339"></a>

## SConcertSessionActivities::GetHeaderRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 217 · function

```
TSharedPtr<SHeaderRow> SConcertSessionActivities::GetHeaderRow() const
```

AST · строки 217–217

```
217 Возвращает HeaderRow
```

<a id="sym-150340"></a>

## SConcertSessionActivities::GetActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 219 · function

```
const TArray<TSharedPtr<FConcertSessionActivity>> & SConcertSessionActivities::GetActivities() const
```

Границы Ctags · строки 219–219

```
219 Возвращает Activities
```

<a id="sym-150341"></a>

## SConcertSessionActivities::SetSelectedActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 220 · function

```
void SConcertSessionActivities::SetSelectedActivities(const TArray<TSharedPtr<FConcertSessionActivity>> & ActivitiesToSelect)
```

AST · строки 220–224

```
222 Вызывает ActivityView->ClearSelection()
223 Вызывает ActivityView->SetItemSelection(ActivitiesToSelect, true)
```

<a id="sym-150342"></a>

## SConcertSessionActivities::CreateHeaderRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 229 · prototype

```
UE_API TSharedRef<SHeaderRow> SConcertSessionActivities::CreateHeaderRow(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149701)

Комментарий исходника

```
Widget creation
```

<a id="sym-150343"></a>

## SConcertSessionActivities::OnGenerateActivityRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 230 · prototype

```
UE_API TSharedRef<ITableRow> SConcertSessionActivities::OnGenerateActivityRowWidget(TSharedPtr<FConcertSessionActivity> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0150.md#sym-149706)

<a id="sym-150344"></a>

## SConcertSessionActivities::FetchActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 231 · prototype

```
UE_API void SConcertSessionActivities::FetchActivities()
```

[Разбор связанной реализации](symbols-0150.md#sym-149720)

<a id="sym-150345"></a>

## SConcertSessionActivities::QueryActiveActivityFilters

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 234 · prototype

```
UE_API EConcertActivityFilterFlags SConcertSessionActivities::QueryActiveActivityFilters() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149718)

Комментарий исходника

```
Filtering
```

<a id="sym-150346"></a>

## SConcertSessionActivities::OnActivityFilterUpdated

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 235 · prototype

```
UE_API void SConcertSessionActivities::OnActivityFilterUpdated()
```

[Разбор связанной реализации](symbols-0150.md#sym-149719)

<a id="sym-150347"></a>

## SConcertSessionActivities::PassesFilters

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 236 · prototype

```
UE_API bool SConcertSessionActivities::PassesFilters(const FConcertSessionActivity & Activity)
```

[Разбор связанной реализации](symbols-0150.md#sym-149724)

<a id="sym-150348"></a>

## SConcertSessionActivities::OnListViewScrolled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 239 · prototype

```
UE_API void SConcertSessionActivities::OnListViewScrolled(double InScrollOffset)
```

[Разбор связанной реализации](symbols-0150.md#sym-149711)

Комментарий исходника

```
List view
```

<a id="sym-150349"></a>

## SConcertSessionActivities::OnListViewSelectionChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 240 · prototype

```
UE_API void SConcertSessionActivities::OnListViewSelectionChanged(TSharedPtr<FConcertSessionActivity> InActivity,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0150.md#sym-149712)

<a id="sym-150350"></a>

## SConcertSessionActivities::PopulateSearchStrings

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 243 · prototype

```
UE_API void SConcertSessionActivities::PopulateSearchStrings(const FConcertSessionActivity & Item,TArray<FString> & OutSearchStrings)
```

[Разбор связанной реализации](symbols-0150.md#sym-149727)

Комментарий исходника

```
Search
```

<a id="sym-150351"></a>

## SConcertSessionActivities::OnDetailsAreaExpansionChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 246 · prototype

```
UE_API void SConcertSessionActivities::OnDetailsAreaExpansionChanged(bool bExpanded)
```

[Разбор связанной реализации](symbols-0150.md#sym-149713)

Комментарий исходника

```
Details
```

<a id="sym-150352"></a>

## SConcertSessionActivities::UpdateDetailArea

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 247 · prototype

```
UE_API void SConcertSessionActivities::UpdateDetailArea(TSharedPtr<FConcertSessionActivity> InSelectedActivity)
```

[Разбор связанной реализации](symbols-0150.md#sym-149714)

<a id="sym-150353"></a>

## SConcertSessionActivities::UpdateDetailsByEventPayload

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 248 · prototype

```
UE_API void SConcertSessionActivities::UpdateDetailsByEventPayload(TSharedPtr<FConcertSessionActivity> InSelectedActivity)
```

[Разбор связанной реализации](symbols-0150.md#sym-149715)

<a id="sym-150354"></a>

## SConcertSessionActivities::UpdateDetailsByRequest

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 249 · prototype

```
UE_API void SConcertSessionActivities::UpdateDetailsByRequest(TSharedPtr<FConcertSessionActivity> InSelectedActivity)
```

[Разбор связанной реализации](symbols-0150.md#sym-149716)

<a id="sym-150355"></a>

## SConcertSessionActivities::SetDetailsPanelVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 251 · prototype

```
UE_API void SConcertSessionActivities::SetDetailsPanelVisibility(const SWidget * VisiblePanel)
```

[Разбор связанной реализации](symbols-0150.md#sym-149735)

<a id="sym-150356"></a>

## SConcertSessionActivities::DisplayTransactionDetails

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 252 · prototype

```
UE_API void SConcertSessionActivities::DisplayTransactionDetails(const FConcertSessionActivity & Activity,const FConcertTransactionEventBase & InTransaction)
```

[Разбор связанной реализации](symbols-0150.md#sym-149732)

<a id="sym-150357"></a>

## SConcertSessionActivities::DisplayPackageDetails

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 253 · prototype

```
UE_API void SConcertSessionActivities::DisplayPackageDetails(const FConcertSessionActivity & Activity,int64 PackageRevision,const FConcertPackageInfo & PackageInfo)
```

[Разбор связанной реализации](symbols-0150.md#sym-149734)

<a id="sym-150358"></a>

## SConcertSessionActivities::GetNoDetailsText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 255 · prototype

```
UE_API FText SConcertSessionActivities::GetNoDetailsText() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149709)

<a id="sym-150359"></a>

## SConcertSessionActivities::GetDetailAreaVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 256 · function

```
EVisibility SConcertSessionActivities::GetDetailAreaVisibility() const
```

AST · строки 256–256

```
256 Возвращает DetailsAreaVisibility
```

<a id="sym-150360"></a>

## SConcertSessionActivities::GetDetailsAreaSizeRule

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 257 · function

```
SSplitter::ESizeRule SConcertSessionActivities::GetDetailsAreaSizeRule() const
```

Выбирает возвращаемое выражение по условию bDetailsAreaExpanded. При истинном условии вычисляется SSplitter::ESizeRule::FractionOfParent, при ложном — SSplitter::ESizeRule::SizeToContent.

AST · строки 257–257

```
257 Возвращает bDetailsAreaExpanded ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-150361"></a>

## SConcertSessionActivities::OnPostTick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 260 · prototype

```
UE_API void SConcertSessionActivities::OnPostTick(float)
```

[Разбор связанной реализации](symbols-0150.md#sym-149710)

Комментарий исходника

```
Invoked after all widget ticks get processed. Used to check if the user scrolled or not.
```

<a id="sym-150362"></a>

## FConcertSessionActivitiesOptions::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 380 · prototype

```
FConcertSessionActivitiesOptions::DECLARE_DELEGATE_OneParam(FExtendContextMenu,FMenuBuilder &)
```

Явное объявление · строки 380–380

```
Объявляет одноадресный делегат. Аргументы объявления — (FExtendContextMenu,FMenuBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-150363"></a>

## FConcertSessionActivitiesOptions::MakeViewOptionsComboButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 386 · prototype

```
UE_API TSharedRef<SWidget> FConcertSessionActivitiesOptions::MakeViewOptionsComboButton(TOptional<FExtendContextMenu> ExtendMenu={})
```

[Разбор связанной реализации](symbols-0150.md#sym-149738)

Комментарий исходника

```
Makes a standard View Options widget, displaying the eye ball icon and showing the possible options.
```

<a id="sym-150364"></a>

## FConcertSessionActivitiesOptions::MakeMenuWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 388 · prototype

```
UE_API TSharedRef<SWidget> FConcertSessionActivitiesOptions::MakeMenuWidget(TOptional<FExtendContextMenu> ExtendMenu={})
```

[Разбор связанной реализации](symbols-0150.md#sym-149739)

Комментарий исходника

```
Returns a Menu widgets containing the available options.
```

<a id="sym-150365"></a>

## FConcertSessionActivitiesOptions::GetTimeFormat

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 391 · function

```
ETimeFormat FConcertSessionActivitiesOptions::GetTimeFormat() const
```

Выбирает возвращаемое выражение по условию bDisplayRelativeTime. При истинном условии вычисляется ETimeFormat::Relative, при ложном — ETimeFormat::Absolute.

AST · строки 391–391

```
391 Возвращает bDisplayRelativeTime ? ETimeFormat::Relative : ETimeFormat::Absolute
```

<a id="sym-150366"></a>

## FConcertSessionActivitiesOptions::GetConnectionActivitiesVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 393 · function

```
EVisibility FConcertSessionActivitiesOptions::GetConnectionActivitiesVisibility() const
```

Выбирает возвращаемое выражение по условию bDisplayConnectionActivities. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Hidden.

AST · строки 393–393

```
393 Возвращает bDisplayConnectionActivities ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-150367"></a>

## FConcertSessionActivitiesOptions::GetLockActivitiesVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 395 · function

```
EVisibility FConcertSessionActivitiesOptions::GetLockActivitiesVisibility() const
```

Выбирает возвращаемое выражение по условию bDisplayLockActivities. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Hidden.

AST · строки 395–395

```
395 Возвращает bDisplayLockActivities ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-150368"></a>

## FConcertSessionActivitiesOptions::GetPackageActivitiesVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 397 · function

```
EVisibility FConcertSessionActivitiesOptions::GetPackageActivitiesVisibility() const
```

Выбирает возвращаемое выражение по условию bDisplayPackageActivities. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Hidden.

AST · строки 397–397

```
397 Возвращает bDisplayPackageActivities ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-150369"></a>

## FConcertSessionActivitiesOptions::GetTransactionActivitiesVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 399 · function

```
EVisibility FConcertSessionActivitiesOptions::GetTransactionActivitiesVisibility() const
```

Выбирает возвращаемое выражение по условию bDisplayTransactionActivities. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Hidden.

AST · строки 399–399

```
399 Возвращает bDisplayTransactionActivities ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-150370"></a>

## FConcertSessionActivitiesOptions::GetReplicationActivitiesVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 401 · function

```
EVisibility FConcertSessionActivitiesOptions::GetReplicationActivitiesVisibility() const
```

Выбирает возвращаемое выражение по условию bDisplayReplicationActivities. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Hidden.

AST · строки 401–401

```
401 Возвращает bDisplayReplicationActivities ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-150371"></a>

## FConcertSessionActivitiesOptions::GetIgnoredActivitiesVisibility

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 403 · function

```
EVisibility FConcertSessionActivitiesOptions::GetIgnoredActivitiesVisibility() const
```

Выбирает возвращаемое выражение по условию bDisplayIgnoredActivities. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Hidden.

AST · строки 403–403

```
403 Возвращает bDisplayIgnoredActivities ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-150372"></a>

## FConcertSessionActivitiesOptions::OnOptionToggled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Activity/SConcertSessionActivities.h, строка 406 · prototype

```
UE_API void FConcertSessionActivitiesOptions::OnOptionToggled(const FName CheckBoxId)
```

[Разбор связанной реализации](symbols-0150.md#sym-149754)

Комментарий исходника

```
Invoked when an options is togged from the displayed menu widget.
```

<a id="sym-150373"></a>

## ConcertBrowserUtils::MakeIconButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/ConcertBrowserUtils.h, строка 42 · function

```
TSharedRef<SWidget> ConcertBrowserUtils::MakeIconButton(const TAttribute<const FSlateBrush * > & Icon,const TAttribute<FText> & Tooltip,const TAttribute<bool> & EnabledAttribute,const FOnClicked & OnClicked,const TAttribute<EVisibility> & Visibility=EVisibility::Visible)
```

AST · строки 42–57

```
44 Возвращает SNew(SButton) .OnClicked(OnClicked) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ToolTipText(Tooltip) .Visibility(Visibility) .IsEnabled(EnabledAttribute) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(Icon) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-150374"></a>

## ConcertBrowserUtils::MakePositiveActionButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/ConcertBrowserUtils.h, строка 60 · function

```
TSharedRef<SWidget> ConcertBrowserUtils::MakePositiveActionButton(const TAttribute<const FSlateBrush * > & Icon,const TAttribute<FText> & Tooltip,const TAttribute<bool> & EnabledAttribute,const FOnClicked & OnClicked,const TAttribute<EVisibility> & Visibility=EVisibility::Visible)
```

AST · строки 60–68

```
62 Возвращает SNew(SPositiveActionButton) .OnClicked(OnClicked) .ToolTipText(Tooltip) .Visibility(Visibility) .IsEnabled(EnabledAttribute) .Icon(Icon)
```

<a id="sym-150375"></a>

## ConcertBrowserUtils::MakeNegativeActionButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/ConcertBrowserUtils.h, строка 71 · function

```
TSharedRef<SWidget> ConcertBrowserUtils::MakeNegativeActionButton(const TAttribute<const FSlateBrush * > & Icon,const TAttribute<FText> & Tooltip,const TAttribute<bool> & EnabledAttribute,const FOnClicked & OnClicked,const TAttribute<EVisibility> & Visibility=EVisibility::Visible)
```

AST · строки 71–79

```
73 Возвращает SNew(SNegativeActionButton) .OnClicked(OnClicked) .ToolTipText(Tooltip) .Visibility(Visibility) .IsEnabled(EnabledAttribute) .Icon(Icon)
```

<a id="sym-150376"></a>

## ConcertBrowserUtils::GetServerVersionIgnoredTooltip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/ConcertBrowserUtils.h, строка 82 · function

```
FText ConcertBrowserUtils::GetServerVersionIgnoredTooltip()
```

AST · строки 82–87

```
84 Операция — #define LOCTEXT_NAMESPACE "SConcertBrowser"
85 Возвращает LOCTEXT("ServerIgnoreSessionRequirementsTooltip", "Careful this server won't verify that you have the right requirements before you join a session")
86 Операция — #undef LOCTEXT_NAMESPACE
```

<a id="sym-150377"></a>

## ConcertBrowserUtils::MakeServerVersionIgnoredWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/ConcertBrowserUtils.h, строка 90 · function

```
TSharedRef<SWidget> ConcertBrowserUtils::MakeServerVersionIgnoredWidget(EConcertServerFlags InServerFlags)
```

AST · строки 90–101

```
92 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .ColorAndOpacity(FAppStyle::Get().GetWidgetStyle<FButtonStyle>("FlatButton.Warning").Normal.TintColor.GetSpecifiedColor()) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Warning")) .ToolTipText(GetServerVersionIgnoredTooltip()) .Visibility((InServerFlags & EConcertServerFlags::IgnoreSessionRequirement) != EConcertServerFlags::None ? EVisibility::Visible : EVisibility::Collapsed) ]
```

<a id="sym-150378"></a>

## ConcertBrowserUtils::RequestItemDeletion

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/ConcertBrowserUtils.h, строка 104 · function

```
void ConcertBrowserUtils::RequestItemDeletion(IConcertSessionBrowserController & Controller,const TArray<TSharedPtr<FConcertSessionTreeItem>> & SessionItems)
```

AST · строки 104–118

```
106 Операция — using FServerAdminEndpointId = FGuid;
107 Операция — using FSessionId = FGuid;
109 Объявляет — TMap<FServerAdminEndpointId, TArray<FSessionId>> Requests;
110 Перебор — for (const TSharedPtr<FConcertSessionTreeItem>& Item : SessionItems)
112   Вызывает Requests.FindOrAdd(Item->ServerAdminEndpointId).Add(Item->SessionId)
114 Цикл — for (auto RequestIt = Requests.CreateConstIterator(); RequestIt; ++RequestIt)
116   Вызывает Controller.DeleteSessions(RequestIt->Key, RequestIt->Value)
```

<a id="sym-150379"></a>

## UConcertSessionBrowserSettings::UConcertSessionBrowserSettings

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/ConcertSessionBrowserSettings.h, строка 17 · function

```
UConcertSessionBrowserSettings::UConcertSessionBrowserSettings()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-150380"></a>

## IConcertSessionBrowserController::FActiveSessionInfo::FActiveSessionInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 23 · function

```
IConcertSessionBrowserController::FActiveSessionInfo::FActiveSessionInfo(FConcertServerInfo ServerInfo,FConcertSessionInfo SessionInfo,TArray<FConcertSessionClientInfo> Clients={})
```

AST · строки 23–27

```
24 Инициализирует — : ServerInfo(MoveTemp(ServerInfo)) , SessionInfo(MoveTemp(SessionInfo)) , Clients(MoveTemp(Clients))
27 Пустое тело функции.
```

<a id="sym-150381"></a>

## IConcertSessionBrowserController::FArchivedSessionInfo::FArchivedSessionInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 35 · function

```
IConcertSessionBrowserController::FArchivedSessionInfo::FArchivedSessionInfo(FConcertServerInfo ServerInfo,FConcertSessionInfo SessionInfo)
```

AST · строки 35–38

```
36 Инициализирует — : ServerInfo(MoveTemp(ServerInfo)) , SessionInfo(MoveTemp(SessionInfo))
38 Пустое тело функции.
```

<a id="sym-150382"></a>

## IConcertSessionBrowserController::GetServers

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 43 · prototype

```
TArray<FConcertServerInfo> IConcertSessionBrowserController::GetServers() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150383"></a>

## IConcertSessionBrowserController::GetActiveSessions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 46 · prototype

```
TArray<FActiveSessionInfo> IConcertSessionBrowserController::GetActiveSessions() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150384"></a>

## IConcertSessionBrowserController::GetArchivedSessions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 49 · prototype

```
TArray<FArchivedSessionInfo> IConcertSessionBrowserController::GetArchivedSessions() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150385"></a>

## IConcertSessionBrowserController::GetActiveSessionInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 52 · prototype

```
TOptional<FConcertSessionInfo> IConcertSessionBrowserController::GetActiveSessionInfo(const FGuid & AdminEndpoint,const FGuid & SessionId) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150386"></a>

## IConcertSessionBrowserController::GetArchivedSessionInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 55 · prototype

```
TOptional<FConcertSessionInfo> IConcertSessionBrowserController::GetArchivedSessionInfo(const FGuid & AdminEndpoint,const FGuid & SessionId) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150387"></a>

## IConcertSessionBrowserController::CreateSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 57 · prototype

```
void IConcertSessionBrowserController::CreateSession(const FGuid & ServerAdminEndpointId,const FString & SessionName,const FString & ProjectName)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150388"></a>

## IConcertSessionBrowserController::ArchiveSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 58 · prototype

```
void IConcertSessionBrowserController::ArchiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & ArchiveName,const FConcertSessionFilter & SessionFilter)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150389"></a>

## IConcertSessionBrowserController::RestoreSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 59 · prototype

```
void IConcertSessionBrowserController::RestoreSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & RestoredName,const FConcertSessionFilter & SessionFilter)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150390"></a>

## IConcertSessionBrowserController::RenameActiveSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 60 · prototype

```
void IConcertSessionBrowserController::RenameActiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150391"></a>

## IConcertSessionBrowserController::RenameArchivedSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 61 · prototype

```
void IConcertSessionBrowserController::RenameArchivedSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150392"></a>

## IConcertSessionBrowserController::CanRenameActiveSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 62 · prototype

```
bool IConcertSessionBrowserController::CanRenameActiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150393"></a>

## IConcertSessionBrowserController::CanRenameArchivedSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 63 · prototype

```
bool IConcertSessionBrowserController::CanRenameArchivedSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150394"></a>

## IConcertSessionBrowserController::DeleteSessions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 64 · prototype

```
void IConcertSessionBrowserController::DeleteSessions(const FGuid & ServerAdminEndpointId,const TArray<FGuid> & SessionIds)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150395"></a>

## IConcertSessionBrowserController::CanDeleteActiveSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 65 · prototype

```
bool IConcertSessionBrowserController::CanDeleteActiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150396"></a>

## IConcertSessionBrowserController::CanDeleteArchivedSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 66 · prototype

```
bool IConcertSessionBrowserController::CanDeleteArchivedSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150397"></a>

## IConcertSessionBrowserController::CanEverCreateSessions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 67 · prototype

```
bool IConcertSessionBrowserController::CanEverCreateSessions() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150398"></a>

## IConcertSessionBrowserController::~IConcertSessionBrowserController

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/IConcertSessionBrowserController.h, строка 69 · prototype

```
IConcertSessionBrowserController::~IConcertSessionBrowserController()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150399"></a>

## FConcertActiveGroupTreeItem::FConcertActiveGroupTreeItem

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/Items/ConcertActiveGroupTreeItem.h, строка 15 · function

```
FConcertActiveGroupTreeItem::FConcertActiveGroupTreeItem(FGetSessions GetSessionsFunc)
```

AST · строки 15–17

```
16 Инициализирует — : Super(MoveTemp(GetSessionsFunc), { FConcertSessionTreeItem::EType::ActiveSession, FConcertSessionTreeItem::EType::NewSession, FConcertSessionTreeItem::EType::SaveSession })
17 Пустое тело функции.
```

<a id="sym-150400"></a>

## FConcertArchivedGroupTreeItem::FConcertArchivedGroupTreeItem

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/Items/ConcertArchivedGroupTreeItem.h, строка 14 · function

```
FConcertArchivedGroupTreeItem::FConcertArchivedGroupTreeItem(FGetSessions GetSessionsFunc)
```

AST · строки 14–16

```
15 Инициализирует — : Super(MoveTemp(GetSessionsFunc), { FConcertSessionTreeItem::EType::ArchivedSession, FConcertSessionTreeItem::EType::RestoreSession })
16 Пустое тело функции.
```

<a id="sym-150401"></a>

## FConcertGroupTreeItem::FConcertGroupTreeItem

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/Items/ConcertGroupTreeItem.h, строка 16 · function

```
FConcertGroupTreeItem::FConcertGroupTreeItem(FGetSessions GetSessionsFunc,TSet<FConcertSessionTreeItem::EType> AllowedTypes)
```

AST · строки 16–19

```
17 Инициализирует — : GetSessionsFunc(MoveTemp(GetSessionsFunc)) , AllowedTypes(MoveTemp(AllowedTypes))
19 Пустое тело функции.
```

<a id="sym-150402"></a>

## FConcertGroupTreeItem::GetChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/Items/ConcertGroupTreeItem.h, строка 21 · function

```
void FConcertGroupTreeItem::GetChildren(TArray<TSharedPtr<FConcertTreeItem>> & OutChildren) const
```

AST · строки 21–31

```
23 Объявляет — const TArray<TSharedPtr<FConcertSessionTreeItem>>& Items = GetSessionsFunc();
24 Перебор — for (const TSharedPtr<FConcertSessionTreeItem>& Item : Items)
26   Если (AllowedTypes.Contains(Item->Type))
28     Вызывает OutChildren.Add(Item)
```

<a id="sym-150403"></a>

## FConcertSessionTreeItem::FConcertSessionTreeItem

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/Items/ConcertSessionTreeItem.h, строка 26 · function

```
FConcertSessionTreeItem::FConcertSessionTreeItem(EType Type=EType::None,const FGuid & ServerAdminEndpointId={},const FGuid & SessionId={},const FString & SessionName={},const FString & ServerName={},const FString & ProjectName={},const FString & ProjectVersion={},EConcertServerFlags ServerFlags={},const FDateTime & LastModified={},const FOnBeginEditConcertSessionNameRequest & OnBeginEditSessionNameRequest={} )
```

AST · строки 26–47

```
37 Инициализирует — : Type(Type) , ServerAdminEndpointId(ServerAdminEndpointId) , SessionId(SessionId) , SessionName(SessionName) , ServerName(ServerName) , ProjectName(ProjectName) , ProjectVersion(ProjectVersion) , ServerFlags(ServerFlags) , LastModified(LastModified) , OnBeginEditSessionNameRequest(OnBeginEditSessionNameRequest)
47 Пустое тело функции.
```

<a id="sym-150404"></a>

## FConcertSessionTreeItem::operator ==

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/Items/ConcertSessionTreeItem.h, строка 49 · function

```
bool FConcertSessionTreeItem::operator ==(const FConcertSessionTreeItem & Other) const
```

AST · строки 49–52

```
51 Возвращает Type == Other.Type && ServerAdminEndpointId == Other.ServerAdminEndpointId && SessionId == Other.SessionId
```

<a id="sym-150405"></a>

## FConcertSessionTreeItem::MakeCopyAsType

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/Items/ConcertSessionTreeItem.h, строка 54 · function

```
FConcertSessionTreeItem FConcertSessionTreeItem::MakeCopyAsType(EType NewType) const
```

AST · строки 54–59

```
56 Объявляет — FConcertSessionTreeItem NewItem = *this;
57 Записывает в NewItem.Type значение NewType
58 Возвращает NewItem
```

<a id="sym-150406"></a>

## FConcertSessionTreeItem::GetChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/Items/ConcertSessionTreeItem.h, строка 61 · function

```
void FConcertSessionTreeItem::GetChildren(TArray<TSharedPtr<FConcertTreeItem>> & OutChildren) const
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-150407"></a>

## FConcertTreeItem::GetChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/Items/ConcertTreeItem.h, строка 12 · prototype

```
void FConcertTreeItem::GetChildren(TArray<TSharedPtr<FConcertTreeItem>> & OutChildren) const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150408"></a>

## FConcertTreeItem::~FConcertTreeItem

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/Items/ConcertTreeItem.h, строка 14 · prototype

```
FConcertTreeItem::~FConcertTreeItem()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150409"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 31 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FExtendSessionTable,const TSharedRef<SWidget> &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FExtendSessionTable,const TSharedRef<SWidget> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150410"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 32 · prototype

```
DECLARE_DELEGATE_OneParam(FExtenderDelegate,FExtender &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FExtenderDelegate,FExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-150411"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 33 · prototype

```
DECLARE_DELEGATE_TwoParams(FExtendSessionContextMenu,const TSharedPtr<FConcertSessionTreeItem> &,FExtender &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FExtendSessionContextMenu,const TSharedPtr<FConcertSessionTreeItem> &,FExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-150412"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 35 · prototype

```
DECLARE_DELEGATE_OneParam(FSessionListDelegate,const TArray<TSharedPtr<FConcertSessionTreeItem>> &)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FSessionListDelegate,const TArray<TSharedPtr<FConcertSessionTreeItem>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-150413"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 36 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FCanRemoveSessions,const TArray<TSharedPtr<FConcertSessionTreeItem>> &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanRemoveSessions,const TArray<TSharedPtr<FConcertSessionTreeItem>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150414"></a>

## SConcertSessionBrowser::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 62 · function

```
SConcertSessionBrowser::SLATE_BEGIN_ARGS(SConcertSessionBrowser)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-150415"></a>

## SConcertSessionBrowser::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 65 · prototype

```
SConcertSessionBrowser::SLATE_ATTRIBUTE(FString,DefaultSessionName)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Optional name of the default session - relevant for highlighting
```

<a id="sym-150416"></a>

## SConcertSessionBrowser::Construct

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 103 · prototype

```
UE_API void SConcertSessionBrowser::Construct(const FArguments & InArgs,TSharedRef<IConcertSessionBrowserController> InController,TSharedPtr<FText> InSearchText)
```

[Разбор связанной реализации](symbols-0150.md#sym-149760)

Комментарий исходника

```
Constructs the Browser.
@param InArgs The Slate argument list.
@param InController The controller used to send queries from the UI - represents controller in mode-view-controller pattern.
@param[in,out] InSearchText The text to set in the search box and to remember (as output). Cannot be null.
```

<a id="sym-150417"></a>

## SConcertSessionBrowser::Tick

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 106 · prototype

```
UE_API void SConcertSessionBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0150.md#sym-149861)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-150418"></a>

## SConcertSessionBrowser::OnKeyDown

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 107 · prototype

```
UE_API FReply SConcertSessionBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0150.md#sym-149862)

<a id="sym-150419"></a>

## SConcertSessionBrowser::RefreshSessionList

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 110 · prototype

```
UE_API void SConcertSessionBrowser::RefreshSessionList()
```

[Разбор связанной реализации](symbols-0150.md#sym-149766)

<a id="sym-150420"></a>

## SConcertSessionBrowser::HasAnySessions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 111 · function

```
bool SConcertSessionBrowser::HasAnySessions() const
```

AST · строки 111–111

```
111 Возвращает Sessions.Num() > 0
```

<a id="sym-150421"></a>

## SConcertSessionBrowser::GetSelectedItems

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 112 · prototype

```
UE_API TArray<TSharedPtr<FConcertSessionTreeItem>> SConcertSessionBrowser::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149863)

<a id="sym-150422"></a>

## SConcertSessionBrowser::IsNewButtonEnabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 114 · function

```
bool SConcertSessionBrowser::IsNewButtonEnabled() const
```

Возвращает результат IsNewButtonEnabledInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает IsNewButtonEnabledInternal()
```

<a id="sym-150423"></a>

## SConcertSessionBrowser::IsRestoreButtonEnabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 115 · function

```
bool SConcertSessionBrowser::IsRestoreButtonEnabled() const
```

Возвращает результат IsRestoreButtonEnabledInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает IsRestoreButtonEnabledInternal()
```

<a id="sym-150424"></a>

## SConcertSessionBrowser::IsArchiveButtonEnabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 116 · function

```
bool SConcertSessionBrowser::IsArchiveButtonEnabled() const
```

Возвращает результат IsArchiveButtonEnabledInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает IsArchiveButtonEnabledInternal()
```

<a id="sym-150425"></a>

## SConcertSessionBrowser::IsRenameButtonEnabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 117 · function

```
bool SConcertSessionBrowser::IsRenameButtonEnabled() const
```

Возвращает результат IsRenameButtonEnabledInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает IsRenameButtonEnabledInternal()
```

<a id="sym-150426"></a>

## SConcertSessionBrowser::IsDeleteButtonEnabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 118 · function

```
bool SConcertSessionBrowser::IsDeleteButtonEnabled() const
```

Возвращает результат IsDeleteButtonEnabledInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает IsDeleteButtonEnabledInternal()
```

<a id="sym-150427"></a>

## SConcertSessionBrowser::InsertNewSessionEditableRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 121 · function

```
void SConcertSessionBrowser::InsertNewSessionEditableRow()
```

Передаёт управление InsertNewSessionEditableRowInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает InsertNewSessionEditableRowInternal()
```

<a id="sym-150428"></a>

## SConcertSessionBrowser::InsertRestoreSessionAsEditableRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 123 · function

```
void SConcertSessionBrowser::InsertRestoreSessionAsEditableRow(const TSharedPtr<FConcertSessionTreeItem> & ArchivedItem)
```

Передаёт управление InsertRestoreSessionAsEditableRowInternal с аргументами ArchivedItem. Сам вызов записан как отдельная инструкция.

AST · строки 123–123

```
123 Вызывает InsertRestoreSessionAsEditableRowInternal(ArchivedItem)
```

<a id="sym-150429"></a>

## SConcertSessionBrowser::MakeBrowserContent

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 134 · prototype

```
UE_API TSharedRef<SWidget> SConcertSessionBrowser::MakeBrowserContent(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149762)

Комментарий исходника

```
Layout the 'session|details' split view.
```

<a id="sym-150430"></a>

## SConcertSessionBrowser::OnGetChildren

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 136 · prototype

```
UE_API void SConcertSessionBrowser::OnGetChildren(TSharedPtr<FConcertTreeItem> InItem,TArray<TSharedPtr<FConcertTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0150.md#sym-149763)

<a id="sym-150431"></a>

## SConcertSessionBrowser::MakeControlBar

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 139 · prototype

```
UE_API TSharedRef<SWidget> SConcertSessionBrowser::MakeControlBar(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149787)

Комментарий исходника

```
Layout the sessions view and controls.
```

<a id="sym-150432"></a>

## SConcertSessionBrowser::MakeButtonBar

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 140 · prototype

```
UE_API TSharedRef<SWidget> SConcertSessionBrowser::MakeButtonBar(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149788)

<a id="sym-150433"></a>

## SConcertSessionBrowser::MakeSessionTableView

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 141 · prototype

```
UE_API TSharedRef<SWidget> SConcertSessionBrowser::MakeSessionTableView(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0150.md#sym-149789)

<a id="sym-150434"></a>

## SConcertSessionBrowser::MakeSessionTableFooter

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 142 · prototype

```
UE_API TSharedRef<SWidget> SConcertSessionBrowser::MakeSessionTableFooter()
```

[Разбор связанной реализации](symbols-0150.md#sym-149823)

<a id="sym-150435"></a>

## SConcertSessionBrowser::OnGenerateSessionRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 143 · prototype

```
UE_API TSharedRef<ITableRow> SConcertSessionBrowser::OnGenerateSessionRowWidget(TSharedPtr<FConcertTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0150.md#sym-149795)

<a id="sym-150436"></a>

## SConcertSessionBrowser::MakeActiveSessionRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 146 · prototype

```
UE_API TSharedRef<ITableRow> SConcertSessionBrowser::MakeActiveSessionRowWidget(const TSharedPtr<FConcertSessionTreeItem> & ActiveItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0150.md#sym-149796)

Комментарий исходника

```
Creates row widgets for session list view, validates user inputs and forward user requests for processing to a delegate function implemented by this class.
```

<a id="sym-150437"></a>

## SConcertSessionBrowser::MakeArchivedSessionRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 147 · prototype

```
UE_API TSharedRef<ITableRow> SConcertSessionBrowser::MakeArchivedSessionRowWidget(const TSharedPtr<FConcertSessionTreeItem> & ArchivedItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0150.md#sym-149801)

<a id="sym-150438"></a>

## SConcertSessionBrowser::MakeNewSessionRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 148 · prototype

```
UE_API TSharedRef<ITableRow> SConcertSessionBrowser::MakeNewSessionRowWidget(const TSharedPtr<FConcertSessionTreeItem> & NewItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0150.md#sym-149806)

<a id="sym-150439"></a>

## SConcertSessionBrowser::MakeRestoreSessionRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 149 · prototype

```
UE_API TSharedRef<ITableRow> SConcertSessionBrowser::MakeRestoreSessionRowWidget(const TSharedPtr<FConcertSessionTreeItem> & RestoreItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0150.md#sym-149815)

<a id="sym-150440"></a>

## SConcertSessionBrowser::MakeSaveSessionRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 150 · prototype

```
UE_API TSharedRef<ITableRow> SConcertSessionBrowser::MakeSaveSessionRowWidget(const TSharedPtr<FConcertSessionTreeItem> & ArchivedItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0150.md#sym-149811)

<a id="sym-150441"></a>

## SConcertSessionBrowser::MakeGroupRowWidget

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 151 · prototype

```
UE_API TSharedRef<ITableRow> SConcertSessionBrowser::MakeGroupRowWidget(const TSharedPtr<FConcertTreeItem> & GroupItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0150.md#sym-149814)

<a id="sym-150442"></a>

## SConcertSessionBrowser::MakeTableContextualMenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 154 · prototype

```
UE_API TSharedPtr<SWidget> SConcertSessionBrowser::MakeTableContextualMenu()
```

[Разбор связанной реализации](symbols-0150.md#sym-149826)

Комментарий исходника

```
Creates the contextual menu when right clicking a session list view row.
```

<a id="sym-150443"></a>

## SConcertSessionBrowser::MakeViewOptionsComboButtonMenu

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 155 · prototype

```
UE_API TSharedRef<SWidget> SConcertSessionBrowser::MakeViewOptionsComboButtonMenu()
```

[Разбор связанной реализации](symbols-0150.md#sym-149839)

<a id="sym-150444"></a>

## SConcertSessionBrowser::IsNewButtonEnabledInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 158 · prototype

```
UE_API bool SConcertSessionBrowser::IsNewButtonEnabledInternal() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149851)

Комментарий исходника

```
The buttons above the session view.
```

<a id="sym-150445"></a>

## SConcertSessionBrowser::IsRestoreButtonEnabledInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 159 · prototype

```
UE_API bool SConcertSessionBrowser::IsRestoreButtonEnabledInternal() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149852)

<a id="sym-150446"></a>

## SConcertSessionBrowser::IsArchiveButtonEnabledInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 160 · prototype

```
UE_API bool SConcertSessionBrowser::IsArchiveButtonEnabledInternal() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149853)

<a id="sym-150447"></a>

## SConcertSessionBrowser::IsRenameButtonEnabledInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 161 · prototype

```
UE_API bool SConcertSessionBrowser::IsRenameButtonEnabledInternal() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149854)

<a id="sym-150448"></a>

## SConcertSessionBrowser::IsDeleteButtonEnabledInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 162 · prototype

```
UE_API bool SConcertSessionBrowser::IsDeleteButtonEnabledInternal() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149855)

<a id="sym-150449"></a>

## SConcertSessionBrowser::OnNewButtonClicked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 163 · prototype

```
UE_API FReply SConcertSessionBrowser::OnNewButtonClicked()
```

[Разбор связанной реализации](symbols-0150.md#sym-149856)

<a id="sym-150450"></a>

## SConcertSessionBrowser::OnRestoreButtonClicked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 164 · prototype

```
UE_API FReply SConcertSessionBrowser::OnRestoreButtonClicked()
```

[Разбор связанной реализации](symbols-0150.md#sym-149857)

<a id="sym-150451"></a>

## SConcertSessionBrowser::OnArchiveButtonClicked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 165 · prototype

```
UE_API FReply SConcertSessionBrowser::OnArchiveButtonClicked()
```

[Разбор связанной реализации](symbols-0150.md#sym-149858)

<a id="sym-150452"></a>

## SConcertSessionBrowser::OnDeleteButtonClicked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 166 · prototype

```
UE_API FReply SConcertSessionBrowser::OnDeleteButtonClicked()
```

[Разбор связанной реализации](symbols-0150.md#sym-149859)

<a id="sym-150453"></a>

## SConcertSessionBrowser::OnBeginEditingSessionName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 167 · prototype

```
UE_API void SConcertSessionBrowser::OnBeginEditingSessionName(TSharedPtr<FConcertSessionTreeItem> Item)
```

[Разбор связанной реализации](symbols-0150.md#sym-149860)

<a id="sym-150454"></a>

## SConcertSessionBrowser::OnSessionSelectionChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 170 · prototype

```
UE_API void SConcertSessionBrowser::OnSessionSelectionChanged(TSharedPtr<FConcertTreeItem> SelectedSession,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0150.md#sym-149849)

Комментарий исходника

```
Manipulates the sessions view (the array and the UI).
```

<a id="sym-150455"></a>

## SConcertSessionBrowser::OnSessionSelectionChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 171 · prototype

```
UE_API void SConcertSessionBrowser::OnSessionSelectionChanged(TSharedPtr<FConcertSessionTreeItem> SelectedSession,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0150.md#sym-149850)

<a id="sym-150456"></a>

## SConcertSessionBrowser::InsertNewSessionEditableRowInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 172 · prototype

```
UE_API void SConcertSessionBrowser::InsertNewSessionEditableRowInternal()
```

[Разбор связанной реализации](symbols-0150.md#sym-149818)

<a id="sym-150457"></a>

## SConcertSessionBrowser::InsertRestoreSessionAsEditableRowInternal

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 173 · prototype

```
UE_API void SConcertSessionBrowser::InsertRestoreSessionAsEditableRowInternal(const TSharedPtr<FConcertSessionTreeItem> & ArchivedItem)
```

[Разбор связанной реализации](symbols-0150.md#sym-149819)

<a id="sym-150458"></a>

## SConcertSessionBrowser::InsertArchiveSessionAsEditableRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 174 · prototype

```
UE_API void SConcertSessionBrowser::InsertArchiveSessionAsEditableRow(const TSharedPtr<FConcertSessionTreeItem> & ActiveItem)
```

[Разбор связанной реализации](symbols-0150.md#sym-149820)

<a id="sym-150459"></a>

## SConcertSessionBrowser::InsertEditableSessionRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 175 · prototype

```
UE_API void SConcertSessionBrowser::InsertEditableSessionRow(TSharedPtr<FConcertSessionTreeItem> EditableItem,TSharedPtr<FConcertSessionTreeItem> ParentItem)
```

[Разбор связанной реализации](symbols-0150.md#sym-149821)

<a id="sym-150460"></a>

## SConcertSessionBrowser::RemoveSessionRow

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 176 · prototype

```
UE_API void SConcertSessionBrowser::RemoveSessionRow(const TSharedPtr<FConcertSessionTreeItem> & Item)
```

[Разбор связанной реализации](symbols-0150.md#sym-149822)

<a id="sym-150461"></a>

## SConcertSessionBrowser::GetColumnSortMode

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 179 · prototype

```
UE_API EColumnSortMode::Type SConcertSessionBrowser::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149791)

Комментарий исходника

```
Sessions sorting. (Sorts the session view)
```

<a id="sym-150462"></a>

## SConcertSessionBrowser::GetColumnSortPriority

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 180 · prototype

```
UE_API EColumnSortPriority::Type SConcertSessionBrowser::GetColumnSortPriority(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149792)

<a id="sym-150463"></a>

## SConcertSessionBrowser::OnColumnSortModeChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 181 · prototype

```
UE_API void SConcertSessionBrowser::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0150.md#sym-149793)

<a id="sym-150464"></a>

## SConcertSessionBrowser::EnsureEditableParentChildOrder

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 182 · prototype

```
UE_API void SConcertSessionBrowser::EnsureEditableParentChildOrder()
```

[Разбор связанной реализации](symbols-0150.md#sym-149794)

<a id="sym-150465"></a>

## SConcertSessionBrowser::OnSearchTextChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 185 · prototype

```
UE_API void SConcertSessionBrowser::OnSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0150.md#sym-149782)

Комментарий исходника

```
Sessions filtering. (Filters the session view)
```

<a id="sym-150466"></a>

## SConcertSessionBrowser::OnSearchTextCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 186 · prototype

```
UE_API void SConcertSessionBrowser::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0150.md#sym-149783)

<a id="sym-150467"></a>

## SConcertSessionBrowser::OnFilterMenuChecked

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 187 · prototype

```
UE_API void SConcertSessionBrowser::OnFilterMenuChecked(const FName MenuName)
```

[Разбор связанной реализации](symbols-0150.md#sym-149825)

<a id="sym-150468"></a>

## SConcertSessionBrowser::PopulateSearchStrings

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 188 · prototype

```
UE_API void SConcertSessionBrowser::PopulateSearchStrings(const FConcertSessionTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149784)

<a id="sym-150469"></a>

## SConcertSessionBrowser::IsFilteredOut

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 189 · prototype

```
UE_API bool SConcertSessionBrowser::IsFilteredOut(const FConcertSessionTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149785)

<a id="sym-150470"></a>

## SConcertSessionBrowser::HighlightSearchText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 190 · prototype

```
UE_API FText SConcertSessionBrowser::HighlightSearchText() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149786)

<a id="sym-150471"></a>

## SConcertSessionBrowser::RequestCreateSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 193 · prototype

```
UE_API void SConcertSessionBrowser::RequestCreateSession(const TSharedPtr<FConcertSessionTreeItem> & NewItem)
```

[Разбор связанной реализации](symbols-0150.md#sym-149866)

Комментарий исходника

```
Passes the user requests to FConcertBrowserController.
```

<a id="sym-150472"></a>

## SConcertSessionBrowser::RequestArchiveSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 194 · prototype

```
UE_API void SConcertSessionBrowser::RequestArchiveSession(const TSharedPtr<FConcertSessionTreeItem> & ActiveItem,const FString & ArchiveName)
```

[Разбор связанной реализации](symbols-0150.md#sym-149867)

<a id="sym-150473"></a>

## SConcertSessionBrowser::RequestRestoreSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 195 · prototype

```
UE_API void SConcertSessionBrowser::RequestRestoreSession(const TSharedPtr<FConcertSessionTreeItem> & RestoreItem,const FString & SessionName)
```

[Разбор связанной реализации](symbols-0150.md#sym-149868)

<a id="sym-150474"></a>

## SConcertSessionBrowser::RequestRenameSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 196 · prototype

```
UE_API void SConcertSessionBrowser::RequestRenameSession(const TSharedPtr<FConcertSessionTreeItem> & RenamedItem,const FString & NewName)
```

[Разбор связанной реализации](symbols-0150.md#sym-149869)

<a id="sym-150475"></a>

## SConcertSessionBrowser::RequestDeleteSessions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 197 · prototype

```
UE_API void SConcertSessionBrowser::RequestDeleteSessions(const TArray<TSharedPtr<FConcertSessionTreeItem>> & ItemsToDelete)
```

[Разбор связанной реализации](symbols-0150.md#sym-149870)

<a id="sym-150476"></a>

## SConcertSessionBrowser::GetController

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 199 · prototype

```
UE_API TSharedPtr<IConcertSessionBrowserController> SConcertSessionBrowser::GetController() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149771)

<a id="sym-150477"></a>

## SConcertSessionBrowser::IsGroupItem

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 201 · prototype

```
UE_API bool SConcertSessionBrowser::IsGroupItem(const TSharedPtr<FConcertTreeItem> & TreeItem) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149772)

<a id="sym-150478"></a>

## SConcertSessionBrowser::ResetSessions

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 204 · prototype

```
UE_API void SConcertSessionBrowser::ResetSessions()
```

[Разбор связанной реализации](symbols-0150.md#sym-149773)

Комментарий исходника

```
Modifying sessions arrays
```

<a id="sym-150479"></a>

## SConcertSessionBrowser::AddSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 205 · prototype

```
UE_API void SConcertSessionBrowser::AddSession(TSharedPtr<FConcertSessionTreeItem> Session)
```

[Разбор связанной реализации](symbols-0150.md#sym-149774)

<a id="sym-150480"></a>

## SConcertSessionBrowser::InsertSessionAtBeginning

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 206 · prototype

```
UE_API void SConcertSessionBrowser::InsertSessionAtBeginning(TSharedPtr<FConcertSessionTreeItem> NewSession)
```

[Разбор связанной реализации](symbols-0150.md#sym-149775)

<a id="sym-150481"></a>

## SConcertSessionBrowser::InsertSessionAfterParent

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 207 · prototype

```
UE_API void SConcertSessionBrowser::InsertSessionAfterParent(TSharedPtr<FConcertSessionTreeItem> NewSession,TSharedPtr<FConcertSessionTreeItem> Parent)
```

[Разбор связанной реализации](symbols-0150.md#sym-149776)

<a id="sym-150482"></a>

## SConcertSessionBrowser::InsertSessionAfterParentIfAvailableOrAtBeginning

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 208 · prototype

```
UE_API EInsertPosition SConcertSessionBrowser::InsertSessionAfterParentIfAvailableOrAtBeginning(TSharedPtr<FConcertSessionTreeItem> NewSession,TSharedPtr<FConcertSessionTreeItem> Parent)
```

[Разбор связанной реализации](symbols-0150.md#sym-149777)

<a id="sym-150483"></a>

## SConcertSessionBrowser::RemoveSession

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 209 · prototype

```
UE_API void SConcertSessionBrowser::RemoveSession(TSharedPtr<FConcertSessionTreeItem> Session)
```

[Разбор связанной реализации](symbols-0150.md#sym-149778)

<a id="sym-150484"></a>

## SConcertSessionBrowser::SortSessionList

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/Browser/SConcertSessionBrowser.h, строка 210 · prototype

```
UE_API void SConcertSessionBrowser::SortSessionList()
```

[Разбор связанной реализации](symbols-0150.md#sym-149779)

<a id="sym-150485"></a>

## FAbstractSessionHistoryController::FAbstractSessionHistoryController

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/AbstractSessionHistoryController.h, строка 23 · prototype

```
UE_API FAbstractSessionHistoryController::FAbstractSessionHistoryController(SSessionHistory::FArguments Arguments=SSessionHistory::FArguments ())
```

[Разбор связанной реализации](symbols-0150.md#sym-149971)

<a id="sym-150486"></a>

## FAbstractSessionHistoryController::~FAbstractSessionHistoryController

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/AbstractSessionHistoryController.h, строка 24 · prototype

```
FAbstractSessionHistoryController::~FAbstractSessionHistoryController()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150487"></a>

## FAbstractSessionHistoryController::ReloadActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/AbstractSessionHistoryController.h, строка 27 · prototype

```
UE_API void FAbstractSessionHistoryController::ReloadActivities()
```

[Разбор связанной реализации](symbols-0150.md#sym-149972)

Комментарий исходника

```
Fetches activities from the server and updates the list view.
```

<a id="sym-150488"></a>

## FAbstractSessionHistoryController::GetSessionHistory

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/AbstractSessionHistoryController.h, строка 29 · function

```
const TSharedRef<SSessionHistory> & FAbstractSessionHistoryController::GetSessionHistory() const
```

Границы Ctags · строки 29–29

```
29 Возвращает SessionHistory
```

<a id="sym-150489"></a>

## FAbstractSessionHistoryController::GetActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/AbstractSessionHistoryController.h, строка 34 · prototype

```
void FAbstractSessionHistoryController::GetActivities(int64 MaximumNumberOfActivities,TMap<FGuid,FConcertClientInfo> & EndpointClientInfoMap,TArray<FConcertSessionActivity> & FetchedActivities) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150490"></a>

## FAbstractSessionHistoryController::GetPackageEvent

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/AbstractSessionHistoryController.h, строка 37 · prototype

```
bool FAbstractSessionHistoryController::GetPackageEvent(const FConcertSessionActivity & Activity,FConcertSyncPackageEventMetaData & OutPackageEvent) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150491"></a>

## FAbstractSessionHistoryController::GetTransactionEvent

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/AbstractSessionHistoryController.h, строка 40 · prototype

```
TFuture<TOptional<FConcertSyncTransactionEvent>> FAbstractSessionHistoryController::GetTransactionEvent(const FConcertSessionActivity & Activity) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-150492"></a>

## FAbstractSessionHistoryController::MakeSessionHistory

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/AbstractSessionHistoryController.h, строка 47 · prototype

```
UE_API TSharedRef<SSessionHistory> FAbstractSessionHistoryController::MakeSessionHistory(SSessionHistory::FArguments Arguments) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149973)

<a id="sym-150493"></a>

## FCanPerformActionResult::Yes

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 19 · function

```
FCanPerformActionResult FCanPerformActionResult::Yes()
```

Возвращает результат FCanPerformActionResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FCanPerformActionResult()
```

<a id="sym-150494"></a>

## FCanPerformActionResult::No

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 20 · function

```
FCanPerformActionResult FCanPerformActionResult::No(FText Reason)
```

AST · строки 20–20

```
20 Возвращает FCanPerformActionResult(MoveTemp(Reason))
```

<a id="sym-150495"></a>

## FCanPerformActionResult::CanPerformAction

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 22 · function

```
bool FCanPerformActionResult::CanPerformAction() const
```

AST · строки 22–22

```
22 Возвращает !DeletionReason.IsSet()
```

<a id="sym-150496"></a>

## FCanPerformActionResult::FCanPerformActionResult

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 24 · function

```
FCanPerformActionResult::FCanPerformActionResult(TOptional<FText> DeletionReason={})
```

AST · строки 24–26

```
25 Инициализирует — : DeletionReason(DeletionReason)
26 Пустое тело функции.
```

<a id="sym-150497"></a>

## SEditableSessionHistory::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 34 · function

```
SEditableSessionHistory::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SSessionHistory>,FMakeSessionHistory,SSessionHistory::FArguments)
```

Границы Ctags · строки 34–39

```
39 Пустое тело функции.
```

<a id="sym-150498"></a>

## SEditableSessionHistory::SLATE_EVENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 40 · prototype

```
SEditableSessionHistory::SLATE_EVENT(FMakeSessionHistory,MakeSessionHistory)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-150499"></a>

## SEditableSessionHistory::OnKeyDown

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 61 · prototype

```
UE_API FReply SEditableSessionHistory::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0150.md#sym-149975)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-150500"></a>

## SEditableSessionHistory::OnContextMenuOpening

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 75 · prototype

```
UE_API TSharedPtr<SWidget> SEditableSessionHistory::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0150.md#sym-149976)

<a id="sym-150501"></a>

## SEditableSessionHistory::OnClickDeleteActivitiesButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 77 · prototype

```
UE_API FReply SEditableSessionHistory::OnClickDeleteActivitiesButton() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149984)

<a id="sym-150502"></a>

## SEditableSessionHistory::GetDeleteActivitiesToolTip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 78 · prototype

```
UE_API FText SEditableSessionHistory::GetDeleteActivitiesToolTip() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149985)

<a id="sym-150503"></a>

## SEditableSessionHistory::IsDeleteButtonEnabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 79 · prototype

```
UE_API bool SEditableSessionHistory::IsDeleteButtonEnabled() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149986)

<a id="sym-150504"></a>

## SEditableSessionHistory::OnClickMuteActivitesButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 81 · prototype

```
UE_API FReply SEditableSessionHistory::OnClickMuteActivitesButton() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149987)

<a id="sym-150505"></a>

## SEditableSessionHistory::GetMuteActivitiesToolTip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 82 · prototype

```
UE_API FText SEditableSessionHistory::GetMuteActivitiesToolTip() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149988)

<a id="sym-150506"></a>

## SEditableSessionHistory::IsMuteButtonEnabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 83 · prototype

```
UE_API bool SEditableSessionHistory::IsMuteButtonEnabled() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149989)

<a id="sym-150507"></a>

## SEditableSessionHistory::OnClickUnmuteActivitesButton

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 85 · prototype

```
UE_API FReply SEditableSessionHistory::OnClickUnmuteActivitesButton() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149990)

<a id="sym-150508"></a>

## SEditableSessionHistory::GetUnmuteActivitiesToolTip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 86 · prototype

```
UE_API FText SEditableSessionHistory::GetUnmuteActivitiesToolTip() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149991)

<a id="sym-150509"></a>

## SEditableSessionHistory::IsUnmuteButtonEnabled

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 87 · prototype

```
UE_API bool SEditableSessionHistory::IsUnmuteButtonEnabled() const
```

[Разбор связанной реализации](symbols-0150.md#sym-149992)

<a id="sym-150510"></a>

## SEditableSessionHistory::GenerateTooltip

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SEditableSessionHistory.h, строка 89 · prototype

```
UE_API FText SEditableSessionHistory::GenerateTooltip(const FCanPerformActionOnActivities & CanPerformAction,FText SelectActivityToolTip,FText PerformActionToolTipFmt,FText CannotPerformActionToolTipFmt) const
```

[Разбор связанной реализации](symbols-0150.md#sym-149993)

<a id="sym-150511"></a>

## SSessionHistory::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 26 · prototype

```
SSessionHistory::DECLARE_DELEGATE_RetVal_TwoParams(bool,FAllowActivity,const FConcertSyncActivity &,const TStructOnScope<FConcertSyncActivitySummary> &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAllowActivity,const FConcertSyncActivity &,const TStructOnScope<FConcertSyncActivitySummary> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-150512"></a>

## SSessionHistory::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 31 · function

```
SSessionHistory::SLATE_BEGIN_ARGS(SSessionHistory)
```

AST · строки 31–40

```
32 Инициализирует — : _Columns({ UE::ConcertSharedSlate::ActivityColumn::AvatarColor(), UE::ConcertSharedSlate::ActivityColumn::ClientName(), UE::ConcertSharedSlate::ActivityColumn::Operation() }) , _DetailsAreaVisibility(EVisibility::Visible) , _SelectionMode(ESelectionMode::Single) , _DarkenMutedActivities(true)
40 Пустое тело функции.
```

<a id="sym-150513"></a>

## SSessionHistory::SLATE_EVENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 42 · prototype

```
SSessionHistory::SLATE_EVENT(SConcertSessionActivities::FGetPackageEvent,GetPackageEvent)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-150514"></a>

## SSessionHistory::ReloadActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 90 · prototype

```
UE_API void SSessionHistory::ReloadActivities(TMap<FGuid,FConcertClientInfo> EndpointClientInfoMap,TArray<FConcertSessionActivity> FetchedActivities)
```

[Разбор связанной реализации](symbols-0150.md#sym-149999)

Комментарий исходника

```
Fetches activities from the server and updates the list view.
```

<a id="sym-150515"></a>

## SSessionHistory::HandleActivityAddedOrUpdated

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 93 · prototype

```
UE_API void SSessionHistory::HandleActivityAddedOrUpdated(const FConcertClientInfo & InClientInfo,const FConcertSyncActivity & InActivity,const FStructOnScope & InActivitySummary)
```

[Разбор связанной реализации](symbols-0150.md#sym-150000)

Комментарий исходника

```
Callback for handling the a new or updated activity item.
```

<a id="sym-150516"></a>

## SSessionHistory::IsLastColumn

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 95 · function

```
bool SSessionHistory::IsLastColumn(FName ColumnId) const
```

Возвращает результат ActivityListView->IsLastColumn с аргументами ColumnId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает ActivityListView->IsLastColumn(ColumnId)
```

<a id="sym-150517"></a>

## SSessionHistory::GetSelectedActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 97 · prototype

```
UE_API TSet<TSharedRef<FConcertSessionActivity>> SSessionHistory::GetSelectedActivities() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150002)

<a id="sym-150518"></a>

## SSessionHistory::GetActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 98 · function

```
const TArray<TSharedPtr<FConcertSessionActivity>> & SSessionHistory::GetActivities() const
```

Возвращает результат ActivityListView->GetActivities без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–98

```
98 Возвращает ActivityListView->GetActivities()
```

<a id="sym-150519"></a>

## SSessionHistory::SetSelectedActivities

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 99 · function

```
void SSessionHistory::SetSelectedActivities(const TArray<TSharedPtr<FConcertSessionActivity>> & ActivitiesToSelect)
```

Передаёт управление ActivityListView->SetSelectedActivities с аргументами ActivitiesToSelect. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает ActivityListView->SetSelectedActivities(ActivitiesToSelect)
```

<a id="sym-150520"></a>

## SSessionHistory::OnColumnVisibilitySettingsChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 101 · prototype

```
UE_API void SSessionHistory::OnColumnVisibilitySettingsChanged(const FColumnVisibilitySnapshot & ColumnSnapshot)
```

[Разбор связанной реализации](symbols-0151.md#sym-150001)

<a id="sym-150521"></a>

## SSessionHistory::OnSearchTextChanged

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 106 · prototype

```
UE_API void SSessionHistory::OnSearchTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0151.md#sym-150004)

Комментарий исходника

```
Invoked when the text in the search box widget changes.
```

<a id="sym-150522"></a>

## SSessionHistory::OnSearchTextCommitted

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 109 · prototype

```
UE_API void SSessionHistory::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0151.md#sym-150005)

Комментарий исходника

```
Invoked when the text in the search box widget is committed.
```

<a id="sym-150523"></a>

## SSessionHistory::HighlightSearchedText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 112 · prototype

```
UE_API FText SSessionHistory::HighlightSearchedText() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150006)

Комментарий исходника

```
Returns the text to highlight when the search bar has a text set.
```

<a id="sym-150524"></a>

## SSessionHistory::GetClientInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistory.h, строка 137 · prototype

```
UE_API TOptional<FConcertClientInfo> SSessionHistory::GetClientInfo(FGuid Guid) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150007)

<a id="sym-150525"></a>

## SSessionHistoryWrapper::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistoryWrapper.h, строка 18 · function

```
SSessionHistoryWrapper::SLATE_BEGIN_ARGS(SSessionHistoryWrapper)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-150526"></a>

## SSessionHistoryWrapper::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Session/History/SSessionHistoryWrapper.h, строка 19 · prototype

```
SSessionHistoryWrapper::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-150527"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/ClientInfoDelegate.h, строка 13 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsLocalClient,const FGuid & ClientId)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsLocalClient,const FGuid & ClientId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150528"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/ClientInfoDelegate.h, строка 14 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam(TOptional<FConcertClientInfo>,FGetOptionalClientInfo,const FGuid & ClientEndpointId)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<FConcertClientInfo>,FGetOptionalClientInfo,const FGuid & ClientEndpointId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150529"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/ClientInfoDelegate.h, строка 19 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_OneParam(FText,FGetClientParenthesesContent,const FGuid & ClientId)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetClientParenthesesContent,const FGuid & ClientId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-150530"></a>

## UE::ConcertSharedSlate::EvaluateGetClientParenthesesContent

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/ClientInfoDelegate.h, строка 21 · function

```
FText UE::ConcertSharedSlate::EvaluateGetClientParenthesesContent(const FGetClientParenthesesContent & Getter,const FGuid & ClientId)
```

AST · строки 21–24

```
23 Возвращает Getter.IsBound() ? Getter.Execute(ClientId) : FText::GetEmpty()
```

<a id="sym-150531"></a>

## UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/ClientSorting.h, строка 20 · prototype

```
UE::ConcertSharedSlate::DECLARE_DELEGATE_RetVal_TwoParams(bool,FClientSortPredicate,const FConcertSessionClientInfo & Left,const FConcertSessionClientInfo & Right)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FClientSortPredicate,const FConcertSessionClientInfo & Left,const FConcertSessionClientInfo & Right). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-150532"></a>

## UE::ConcertSharedSlate::SortSpecifiedParenthesesFirstThenThenAlphabetical

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/ClientSorting.h, строка 36 · function

```
bool UE::ConcertSharedSlate::SortSpecifiedParenthesesFirstThenThenAlphabetical(const FConcertSessionClientInfo & Left,const FConcertSessionClientInfo & Right,const FGetClientParenthesesContent & GetClientParenthesesContent,const FText & ParenthesesContentToPlaceFirst)
```

AST · строки 36–49

```
43 Объявляет — const bool bLeftHasParenthesesContent = GetClientParenthesesContent.IsBound() && GetClientParenthesesContent.Execute(Left.ClientEndpointId).EqualTo(ParenthesesContentToPlaceFirst);
45 Объявляет — const bool bRightHasParenthesesContent = GetClientParenthesesContent.IsBound() && GetClientParenthesesContent.Execute(Right.ClientEndpointId).EqualTo(ParenthesesContentToPlaceFirst);
47 Возвращает bLeftHasParenthesesContent || (!bRightHasParenthesesContent && Left.ClientInfo.DisplayName < Right.ClientInfo.DisplayName)
```

<a id="sym-150533"></a>

## UE::ConcertSharedSlate::SortLocalClientParenthesesFirstThenThenAlphabetical

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/ClientSorting.h, строка 52 · function

```
bool UE::ConcertSharedSlate::SortLocalClientParenthesesFirstThenThenAlphabetical(const FConcertSessionClientInfo & Left,const FConcertSessionClientInfo & Right,const FGetClientParenthesesContent & GetClientParenthesesContent)
```

Возвращает результат SortSpecifiedParenthesesFirstThenThenAlphabetical с аргументами  Left, Right, GetClientParenthesesContent, ParenthesesClientNameContent::LocalClient . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–61

```
58 Возвращает SortSpecifiedParenthesesFirstThenThenAlphabetical( Left, Right, GetClientParenthesesContent, ParenthesesClientNameContent::LocalClient )
```

<a id="sym-150534"></a>

## UE::ConcertSharedSlate::SClientName::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SClientName.h, строка 37 · function

```
UE::ConcertSharedSlate::SClientName::SLATE_BEGIN_ARGS(SClientName)
```

AST · строки 37–40

```
38 Инициализирует — : _DisplayAvatarColor(true) , _Font(FAppStyle::Get().GetFontStyle("BoldFont"))
40 Пустое тело функции.
```

<a id="sym-150535"></a>

## UE::ConcertSharedSlate::SClientName::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SClientName.h, строка 42 · prototype

```
UE::ConcertSharedSlate::SClientName::SLATE_ATTRIBUTE(TOptional<FConcertClientInfo>,ClientInfo)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The client info to display.
```

<a id="sym-150536"></a>

## UE::ConcertSharedSlate::SClientName::GetDisplayText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SClientName.h, строка 58 · prototype

```
UE_API FText UE::ConcertSharedSlate::SClientName::GetDisplayText(const FConcertClientInfo & Info,bool bDisplayAsLocalClient)
```

[Разбор связанной реализации](symbols-0151.md#sym-150010)

Комментарий исходника

```
@return The display that would be used given the settings.
```

<a id="sym-150537"></a>

## UE::ConcertSharedSlate::SClientName::GetDisplayText

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SClientName.h, строка 60 · prototype

```
UE_API FText UE::ConcertSharedSlate::SClientName::GetDisplayText(const FConcertClientInfo & Info,const FText & ParenthesesContent=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0151.md#sym-150011)

Комментарий исходника

```
@return The display that would be used given the settings.
```

<a id="sym-150538"></a>

## UE::ConcertSharedSlate::SClientName::GetClientDisplayName

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SClientName.h, строка 70 · prototype

```
UE_API FText UE::ConcertSharedSlate::SClientName::GetClientDisplayName() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150012)

Комментарий исходника

```
Gets the display name.
```

<a id="sym-150539"></a>

## UE::ConcertSharedSlate::SClientName::GetAvatarColor

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SClientName.h, строка 72 · prototype

```
UE_API FSlateColor UE::ConcertSharedSlate::SClientName::GetAvatarColor() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150013)

Комментарий исходника

```
Gets the avatar color
```

<a id="sym-150540"></a>

## UE::ConcertSharedSlate::SHorizontalClientList::GetDisplayString

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SHorizontalClientList.h, строка 28 · prototype

```
UE_API TOptional<FString> UE::ConcertSharedSlate::SHorizontalClientList::GetDisplayString(const TConstArrayView<FGuid> & Clients,const FGetOptionalClientInfo & GetClientInfoDelegate,const FClientSortPredicate & SortPredicate,const FGetClientParenthesesContent & GetClientParenthesesContent={} )
```

[Разбор связанной реализации](symbols-0151.md#sym-150016)

Комментарий исходника

```
@return The display string a SHorizontalClientList would display with the given state. Returns unset optional if EmptyListSlot would be shown.
```

<a id="sym-150541"></a>

## UE::ConcertSharedSlate::SHorizontalClientList::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SHorizontalClientList.h, строка 35 · function

```
UE::ConcertSharedSlate::SHorizontalClientList::SLATE_BEGIN_ARGS(SHorizontalClientList)
```

AST · строки 35–37

```
36 Инициализирует — : _Font(FAppStyle::Get().GetFontStyle("NormalFont"))
37 Пустое тело функции.
```

<a id="sym-150542"></a>

## UE::ConcertSharedSlate::SHorizontalClientList::SLATE_EVENT

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SHorizontalClientList.h, строка 39 · prototype

```
UE::ConcertSharedSlate::SHorizontalClientList::SLATE_EVENT(ConcertSharedSlate::FGetClientParenthesesContent,GetClientParenthesesContent)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Gets the content to place in parentheses behind the given client.
```

<a id="sym-150543"></a>

## UE::ConcertSharedSlate::SHorizontalClientList::RefreshList

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SHorizontalClientList.h, строка 65 · prototype

```
UE_API void UE::ConcertSharedSlate::SHorizontalClientList::RefreshList(const TConstArrayView<FGuid> & Clients) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150020)

Комментарий исходника

```
Refreshes the list.
```

<a id="sym-150544"></a>

## UE::ConcertSharedSlate::SLocalClientName::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SLocalClientName.h, строка 27 · function

```
UE::ConcertSharedSlate::SLocalClientName::SLATE_BEGIN_ARGS(SLocalClientName)
```

AST · строки 27–29

```
28 Инициализирует — : _Font(FAppStyle::Get().GetFontStyle("BoldFont"))
29 Пустое тело функции.
```

<a id="sym-150545"></a>

## UE::ConcertSharedSlate::SLocalClientName::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SLocalClientName.h, строка 31 · prototype

```
UE::ConcertSharedSlate::SLocalClientName::SLATE_ATTRIBUTE(TOptional<FConcertClientInfo>,DisplayInfo)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The client info to display.
```

<a id="sym-150546"></a>

## UE::ConcertSharedSlate::SRemoteClientName::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SRemoteClientName.h, строка 30 · function

```
UE::ConcertSharedSlate::SRemoteClientName::SLATE_BEGIN_ARGS(SRemoteClientName)
```

AST · строки 30–32

```
31 Инициализирует — : _Font(FAppStyle::Get().GetFontStyle("BoldFont"))
32 Пустое тело функции.
```

<a id="sym-150547"></a>

## UE::ConcertSharedSlate::SRemoteClientName::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SRemoteClientName.h, строка 34 · prototype

```
UE::ConcertSharedSlate::SRemoteClientName::SLATE_ATTRIBUTE(TOptional<FConcertClientInfo>,DisplayInfo)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The client info to display.
```

<a id="sym-150548"></a>

## UE::ConcertSharedSlate::SRemoteClientName::GetClientInfo

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/Public/Widgets/Client/SRemoteClientName.h, строка 58 · prototype

```
UE_API TOptional<FConcertClientInfo> UE::ConcertSharedSlate::SRemoteClientName::GetClientInfo() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150025)

<a id="sym-150549"></a>

## UAssetDefinition_DirectoryPlaceholder::GetAssetDisplayName

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/AssetDefinition_DirectoryPlaceholder.cpp, строка 8 · function

```
FText UAssetDefinition_DirectoryPlaceholder::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_DirectoryPlaceholder", "Directory Placeholder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает LOCTEXT("AssetTypeActions_DirectoryPlaceholder", "Directory Placeholder")
```

<a id="sym-150550"></a>

## UAssetDefinition_DirectoryPlaceholder::GetAssetColor

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/AssetDefinition_DirectoryPlaceholder.cpp, строка 13 · function

```
FLinearColor UAssetDefinition_DirectoryPlaceholder::GetAssetColor() const
```

AST · строки 13–16

```
15 Возвращает FLinearColor::Gray
```

<a id="sym-150551"></a>

## UAssetDefinition_DirectoryPlaceholder::GetAssetClass

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/AssetDefinition_DirectoryPlaceholder.cpp, строка 18 · function

```
TSoftClassPtr<> UAssetDefinition_DirectoryPlaceholder::GetAssetClass() const
```

Возвращает результат UDirectoryPlaceholder::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UDirectoryPlaceholder::StaticClass()
```

<a id="sym-150552"></a>

## UAssetDefinition_DirectoryPlaceholder::GetAssetCategories

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/AssetDefinition_DirectoryPlaceholder.cpp, строка 23 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DirectoryPlaceholder::GetAssetCategories() const
```

AST · строки 23–27

```
25 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Misc, LOCTEXT("DirectoryPlaceholder_CategorySection", "Other"), ECategoryMenuType::Section) };
26 Возвращает Categories
```

<a id="sym-150553"></a>

## UAssetDefinition_DirectoryPlaceholder::OpenAssets

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/AssetDefinition_DirectoryPlaceholder.cpp, строка 29 · function

```
EAssetCommandResult UAssetDefinition_DirectoryPlaceholder::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 29–32

```
31 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-150554"></a>

## UAssetDefinition_DirectoryPlaceholder::GetAssetDisplayName

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/AssetDefinition_DirectoryPlaceholder.h, строка 17 · prototype

```
FText UAssetDefinition_DirectoryPlaceholder::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150549)

Комментарий исходника

```
Begin UAssetDefinition Interface
```

<a id="sym-150555"></a>

## UAssetDefinition_DirectoryPlaceholder::GetAssetColor

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/AssetDefinition_DirectoryPlaceholder.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_DirectoryPlaceholder::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150550)

<a id="sym-150556"></a>

## UAssetDefinition_DirectoryPlaceholder::GetAssetClass

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/AssetDefinition_DirectoryPlaceholder.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DirectoryPlaceholder::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-150557"></a>

## UAssetDefinition_DirectoryPlaceholder::GetAssetCategories

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/AssetDefinition_DirectoryPlaceholder.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DirectoryPlaceholder::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150552)

<a id="sym-150558"></a>

## UAssetDefinition_DirectoryPlaceholder::OpenAssets

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/AssetDefinition_DirectoryPlaceholder.h, строка 21 · prototype

```
EAssetCommandResult UAssetDefinition_DirectoryPlaceholder::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150553)

<a id="sym-150559"></a>

## FFrontendFilter_DirectoryPlaceholder::FFrontendFilter_DirectoryPlaceholder

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholder.cpp, строка 11 · function

```
FFrontendFilter_DirectoryPlaceholder::FFrontendFilter_DirectoryPlaceholder(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 11–14

```
12 Инициализирует — : FFrontendFilter(InCategory)
13 Пустое тело функции.
```

<a id="sym-150560"></a>

## FFrontendFilter_DirectoryPlaceholder::GetName

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholder.cpp, строка 17 · function

```
FString FFrontendFilter_DirectoryPlaceholder::GetName() const
```

Возвращает результат TEXT с аргументами "DirectoryPlaceholderFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает TEXT("DirectoryPlaceholderFilter")
```

<a id="sym-150561"></a>

## FFrontendFilter_DirectoryPlaceholder::GetDisplayName

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholder.cpp, строка 18 · function

```
FText FFrontendFilter_DirectoryPlaceholder::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DirectoryPlaceholderFilterName", "Show Directory Placeholders". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает LOCTEXT("DirectoryPlaceholderFilterName", "Show Directory Placeholders")
```

<a id="sym-150562"></a>

## FFrontendFilter_DirectoryPlaceholder::GetToolTipText

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholder.cpp, строка 19 · function

```
FText FFrontendFilter_DirectoryPlaceholder::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "DirectoryPlaceholderFilterTooltip", "Show Directory Placeholders". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает LOCTEXT("DirectoryPlaceholderFilterTooltip", "Show Directory Placeholders")
```

<a id="sym-150563"></a>

## FFrontendFilter_DirectoryPlaceholder::IsInverseFilter

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholder.cpp, строка 22 · function

```
bool FFrontendFilter_DirectoryPlaceholder::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-150564"></a>

## FFrontendFilter_DirectoryPlaceholder::PassesFilter

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholder.cpp, строка 26 · prototype

```
bool FFrontendFilter_DirectoryPlaceholder::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150565)

Комментарий исходника

```
Begin IFilter interface
```

<a id="sym-150565"></a>

## FFrontendFilter_DirectoryPlaceholder::PassesFilter

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholder.cpp, строка 30 · function

```
bool FFrontendFilter_DirectoryPlaceholder::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 30–34

```
32 Объявляет — const FContentBrowserItemDataAttributeValue ClassValue = InItem.GetItemAttribute(NAME_Class);
33 Возвращает !ClassValue.IsValid() || ClassValue.GetValue<FString>() != UDirectoryPlaceholder::StaticClass()->GetPathName()
```

<a id="sym-150566"></a>

## UDirectoryPlaceholderSearchFilter::AddFrontEndFilterExtensions

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholder.cpp, строка 36 · function

```
void UDirectoryPlaceholderSearchFilter::AddFrontEndFilterExtensions(TSharedPtr<FFrontendFilterCategory> DefaultCategory,TArray<TSharedRef<class FFrontendFilter>> & InOutFilterList) const
```

AST · строки 36–39

```
38 Вызывает InOutFilterList.Add(MakeShareable(new FFrontendFilter_DirectoryPlaceholder(DefaultCategory)))
```

<a id="sym-150567"></a>

## UDirectoryPlaceholderFactory::UDirectoryPlaceholderFactory

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderFactory.cpp, строка 8 · function

```
UDirectoryPlaceholderFactory::UDirectoryPlaceholderFactory()
```

AST · строки 8–13

```
10 Записывает в SupportedClass значение UDirectoryPlaceholder::StaticClass()
11 Записывает в bCreateNew значение true
12 Записывает в bEditAfterNew значение true
```

<a id="sym-150568"></a>

## UDirectoryPlaceholderFactory::CanCreateNew

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderFactory.cpp, строка 15 · function

```
bool UDirectoryPlaceholderFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-150569"></a>

## UDirectoryPlaceholderFactory::FactoryCreateNew

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderFactory.cpp, строка 20 · function

```
UObject * UDirectoryPlaceholderFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 20–24

```
22 Вызывает check(Class->IsChildOf(UDirectoryPlaceholder::StaticClass()))
23 Возвращает NewObject<UDirectoryPlaceholder>(InParent, Class, Name, Flags)
```

<a id="sym-150570"></a>

## UDirectoryPlaceholderFactory::UDirectoryPlaceholderFactory

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderFactory.h, строка 16 · prototype

```
UDirectoryPlaceholderFactory::UDirectoryPlaceholderFactory()
```

[Разбор связанной реализации](symbols-0151.md#sym-150567)

<a id="sym-150571"></a>

## UDirectoryPlaceholderFactory::FactoryCreateNew

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderFactory.h, строка 19 · prototype

```
UObject * UDirectoryPlaceholderFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0151.md#sym-150569)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-150572"></a>

## UDirectoryPlaceholderFactory::CanCreateNew

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderFactory.h, строка 20 · prototype

```
bool UDirectoryPlaceholderFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150568)

<a id="sym-150573"></a>

## FDirectoryPlaceholderModule::StartupModule

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 35 · prototype

```
void FDirectoryPlaceholderModule::StartupModule()
```

[Разбор связанной реализации](symbols-0151.md#sym-150584)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-150574"></a>

## FDirectoryPlaceholderModule::ShutdownModule

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 36 · prototype

```
void FDirectoryPlaceholderModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0151.md#sym-150587)

<a id="sym-150575"></a>

## FDirectoryPlaceholderModule::RegisterDirectoryWatchers

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 41 · prototype

```
void FDirectoryPlaceholderModule::RegisterDirectoryWatchers()
```

[Разбор связанной реализации](symbols-0151.md#sym-150590)

Комментарий исходника

```
Register/Unregister all enabled Directory Watchers
```

<a id="sym-150576"></a>

## FDirectoryPlaceholderModule::UnregisterDirectoryWatchers

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 42 · prototype

```
void FDirectoryPlaceholderModule::UnregisterDirectoryWatchers()
```

[Разбор связанной реализации](symbols-0151.md#sym-150591)

<a id="sym-150577"></a>

## FDirectoryPlaceholderModule::RegisterDirectoryWatcher

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 45 · prototype

```
void FDirectoryPlaceholderModule::RegisterDirectoryWatcher(const FString & Path,FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-0151.md#sym-150588)

Комментарий исходника

```
Register/Unregister a Directory Watcher for the input path
```

<a id="sym-150578"></a>

## FDirectoryPlaceholderModule::UnregisterDirectoryWatcher

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 46 · prototype

```
void FDirectoryPlaceholderModule::UnregisterDirectoryWatcher(const FString & Path,FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-0151.md#sym-150589)

<a id="sym-150579"></a>

## FDirectoryPlaceholderModule::RegisterDirectoryWatcher_AdditionalPlugins

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 49 · prototype

```
void FDirectoryPlaceholderModule::RegisterDirectoryWatcher_AdditionalPlugins()
```

[Разбор связанной реализации](symbols-0151.md#sym-150592)

Комментарий исходника

```
Register/Unregister a Directory Watcher for each additional (external) plugin path
```

<a id="sym-150580"></a>

## FDirectoryPlaceholderModule::UnregisterDirectoryWatcher_AdditionalPlugins

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 50 · prototype

```
void FDirectoryPlaceholderModule::UnregisterDirectoryWatcher_AdditionalPlugins()
```

[Разбор связанной реализации](symbols-0151.md#sym-150593)

<a id="sym-150581"></a>

## FDirectoryPlaceholderModule::OnDirectoryChanged

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 53 · prototype

```
void FDirectoryPlaceholderModule::OnDirectoryChanged(const TArray<FFileChangeData> & InFileChanges)
```

[Разбор связанной реализации](symbols-0151.md#sym-150595)

Комментарий исходника

```
Callback when the directory watcher detects a file/folder change
```

<a id="sym-150582"></a>

## FDirectoryPlaceholderModule::OnDeleteFolders

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 56 · prototype

```
void FDirectoryPlaceholderModule::OnDeleteFolders(const TArray<FContentBrowserItemPath> & PathsToDelete)
```

[Разбор связанной реализации](symbols-0151.md#sym-150597)

Комментарий исходника

```
Executes when one or more folders are being deleted in the content browser
```

<a id="sym-150583"></a>

## FDirectoryPlaceholderModule::OnDirectoryPlaceholderSettingsChanged

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 60 · prototype

```
void FDirectoryPlaceholderModule::OnDirectoryPlaceholderSettingsChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0151.md#sym-150594)

Комментарий исходника

```
Callback when one of the directory placeholder settings has changed
```

<a id="sym-150584"></a>

## FDirectoryPlaceholderModule::StartupModule

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 73 · function

```
void FDirectoryPlaceholderModule::StartupModule()
```

AST · строки 73–117

```
76 Если (GIsEditor && !IsRunningCommandlet())
79   Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
80   Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddRaw(this, &FDirectoryPlaceholderModule::RegisterDirectoryWatchers)
83   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
84   Записывает в OnDeleteFoldersHandle значение ContentBrowserModule.GetOnDeleteFolders().AddRaw(this, &FDirectoryPlaceholderModule::OnDeleteFolders)
87   Ветка препроцессора — #if WITH_EDITOR
88     Объявляет — UDirectoryPlaceholderSettings* Settings = GetMutableDefault<UDirectoryPlaceholderSettings>();
89     Записывает в OnSettingsChangedHandle значение Settings->OnSettingChanged().AddRaw(this, &FDirectoryPlaceholderModule::OnDirectoryPlaceholderSettingsChanged)
93   Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.FolderContextMenu"))
95     Объявляет — FToolMenuSection& BulkOpsSection = Menu->FindOrAddSection("PathContextBulkOperations");
97     Объявляет — FToolMenuEntry& Entry = BulkOpsSection.AddDynamicEntry("CleanupDirectoryPlaceholders", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { UContentBrowserFolderContext* Context = InSection.FindContext<UContentBrowserFolderContext>(); if (Context && Context->NumAssetPaths > 0) { const TArray<FString>& Paths = Context->GetSelectedPackagePaths(); FToolMenuEntry& Entry = InSection.AddMenuEntry( "CleanupDirectoryPlaceholders", LOCTEXT("CleanupDirectoryPlaceholdersLabel", "Cleanup Directory Placeholders"), LOCTEXT("CleanupDirectoryPlaceholdersToolTip", "Delete all unnecessary placeholder assets in this folder (and sub-folders)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderClosed"), FUIAction(FExecuteAction::CreateLambda([Paths]() { UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPaths(Paths); })) ); Entry.InsertPosition = FToolMenuInsert("Delete", EToolMenuInsertType::After); } }));
```

<a id="sym-150585"></a>

## FDirectoryPlaceholderModule::StartupModule::__anon09d85f720102

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 98 · function

```
FDirectoryPlaceholderModule::StartupModule::__anon09d85f720102(FToolMenuSection& InSection)
```

Лямбда AST · строки 98–114

```
97 Захват лямбды — [this]
99 Объявляет — UContentBrowserFolderContext* Context = InSection.FindContext<UContentBrowserFolderContext>();
100 Если (Context && Context->NumAssetPaths > 0)
102   Объявляет — const TArray<FString>& Paths = Context->GetSelectedPackagePaths();
104   Объявляет — FToolMenuEntry& Entry = InSection.AddMenuEntry( "CleanupDirectoryPlaceholders", LOCTEXT("CleanupDirectoryPlaceholdersLabel", "Cleanup Directory Placeholders"), LOCTEXT("CleanupDirectoryPlaceholdersToolTip", "Delete all unnecessary placeholder assets in this folder (and sub-folders)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderClosed"), FUIAction(FExecuteAction::CreateLambda([Paths]() { UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPaths(Paths); })) );
112   Записывает в Entry.InsertPosition значение FToolMenuInsert("Delete", EToolMenuInsertType::After)
```

<a id="sym-150586"></a>

## FDirectoryPlaceholderModule::StartupModule::__anon09d85f720102::__anon09d85f720202

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 109 · function

```
FDirectoryPlaceholderModule::StartupModule::__anon09d85f720102::__anon09d85f720202()
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [Paths]
109 Вызывает UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPaths(Paths)
```

<a id="sym-150587"></a>

## FDirectoryPlaceholderModule::ShutdownModule

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 119 · function

```
void FDirectoryPlaceholderModule::ShutdownModule()
```

AST · строки 119–135

```
121 Если (GIsEditor && !IsRunningCommandlet())
123   Вызывает UnregisterDirectoryWatchers()
125   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
126   Вызывает ContentBrowserModule.GetOnDeleteFolders().Remove(OnDeleteFoldersHandle)
128   Ветка препроцессора — #if WITH_EDITOR
129     Если (UObjectInitialized())
131       Вызывает GetMutableDefault<UDirectoryPlaceholderSettings>()->OnSettingChanged().RemoveAll(this)
```

<a id="sym-150588"></a>

## FDirectoryPlaceholderModule::RegisterDirectoryWatcher

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 137 · function

```
void FDirectoryPlaceholderModule::RegisterDirectoryWatcher(const FString & Path,FDelegateHandle & Handle)
```

AST · строки 137–153

```
140 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::GetModuleChecked<FDirectoryWatcherModule>("DirectoryWatcher");
141 Если (IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get())
143   Если (FPaths::DirectoryExists(Path) && !Handle.IsValid())
145     Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( Path, IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FDirectoryPlaceholderModule::OnDirectoryChanged), Handle, IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges )
```

<a id="sym-150589"></a>

## FDirectoryPlaceholderModule::UnregisterDirectoryWatcher

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 155 · function

```
void FDirectoryPlaceholderModule::UnregisterDirectoryWatcher(const FString & Path,FDelegateHandle & Handle)
```

AST · строки 155–166

```
157 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::GetModuleChecked<FDirectoryWatcherModule>("DirectoryWatcher");
158 Если (IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get())
160   Если (Handle.IsValid())
162     Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(Path, Handle)
163     Вызывает Handle.Reset()
```

<a id="sym-150590"></a>

## FDirectoryPlaceholderModule::RegisterDirectoryWatchers

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 168 · function

```
void FDirectoryPlaceholderModule::RegisterDirectoryWatchers()
```

AST · строки 168–186

```
170 Объявляет — const UDirectoryPlaceholderSettings* Settings = GetDefault<UDirectoryPlaceholderSettings>();
171 Если (Settings->bAutomaticallyCreatePlaceholders)
173   Если (Settings->bAutomaticallyCreatePlaceholdersInProjectContent)
175     Вызывает RegisterDirectoryWatcher(FPaths::ProjectContentDir(), ProjectContentHandle)
177   Если (Settings->bAutomaticallyCreatePlaceholdersInProjectPlugins)
179     Вызывает RegisterDirectoryWatcher(FPaths::ProjectPluginsDir(), ProjectPluginsHandle)
181   Если (Settings->bAutomaticallyCreatePlaceholdersInAdditionalPlugins)
183     Вызывает RegisterDirectoryWatcher_AdditionalPlugins()
```

<a id="sym-150591"></a>

## FDirectoryPlaceholderModule::UnregisterDirectoryWatchers

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 188 · function

```
void FDirectoryPlaceholderModule::UnregisterDirectoryWatchers()
```

AST · строки 188–193

```
190 Вызывает UnregisterDirectoryWatcher(FPaths::ProjectContentDir(), ProjectContentHandle)
191 Вызывает UnregisterDirectoryWatcher(FPaths::ProjectPluginsDir(), ProjectPluginsHandle)
192 Вызывает UnregisterDirectoryWatcher_AdditionalPlugins()
```

<a id="sym-150592"></a>

## FDirectoryPlaceholderModule::RegisterDirectoryWatcher_AdditionalPlugins

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 195 · function

```
void FDirectoryPlaceholderModule::RegisterDirectoryWatcher_AdditionalPlugins()
```

AST · строки 195–202

```
197 Перебор — for (const FString& AdditionalPluginDirectory : IProjectManager::Get().GetAdditionalPluginDirectories())
199   Объявляет — FDelegateHandle& AdditionalPluginHandle = AdditionalPluginHandles.Add(AdditionalPluginDirectory);
200   Вызывает RegisterDirectoryWatcher(AdditionalPluginDirectory, AdditionalPluginHandle)
```

<a id="sym-150593"></a>

## FDirectoryPlaceholderModule::UnregisterDirectoryWatcher_AdditionalPlugins

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 204 · function

```
void FDirectoryPlaceholderModule::UnregisterDirectoryWatcher_AdditionalPlugins()
```

AST · строки 204–211

```
206 Перебор — for (TPair<FString, FDelegateHandle>& AdditionalPluginHandle : AdditionalPluginHandles)
208   Вызывает UnregisterDirectoryWatcher(AdditionalPluginHandle.Key, AdditionalPluginHandle.Value)
210 Вызывает AdditionalPluginHandles.Empty()
```

<a id="sym-150594"></a>

## FDirectoryPlaceholderModule::OnDirectoryPlaceholderSettingsChanged

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 214 · function

```
void FDirectoryPlaceholderModule::OnDirectoryPlaceholderSettingsChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 214–236

```
216 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
218 Объявляет — const UDirectoryPlaceholderSettings* Settings = GetDefault<UDirectoryPlaceholderSettings>();
220 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDirectoryPlaceholderSettings, bAutomaticallyCreatePlaceholders))
222   Операция — Settings->bAutomaticallyCreatePlaceholders ? RegisterDirectoryWatchers() : UnregisterDirectoryWatchers()
224 Иначе
224   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDirectoryPlaceholderSettings, bAutomaticallyCreatePlaceholdersInProjectContent))
226     Операция — Settings->bAutomaticallyCreatePlaceholdersInProjectContent ? RegisterDirectoryWatcher(FPaths::ProjectContentDir(), ProjectContentHandle) : UnregisterDirectoryWatcher(FPaths::ProjectContentDir(), ProjectContentHandle)
228   Иначе
228     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDirectoryPlaceholderSettings, bAutomaticallyCreatePlaceholdersInProjectPlugins))
230       Операция — Settings->bAutomaticallyCreatePlaceholdersInProjectPlugins ? RegisterDirectoryWatcher(FPaths::ProjectPluginsDir(), ProjectPluginsHandle) : UnregisterDirectoryWatcher(FPaths::ProjectPluginsDir(), ProjectPluginsHandle)
232     Иначе
232       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDirectoryPlaceholderSettings, bAutomaticallyCreatePlaceholdersInAdditionalPlugins))
234         Операция — Settings->bAutomaticallyCreatePlaceholdersInAdditionalPlugins ? RegisterDirectoryWatcher_AdditionalPlugins() : UnregisterDirectoryWatcher_AdditionalPlugins()
```

<a id="sym-150595"></a>

## FDirectoryPlaceholderModule::OnDirectoryChanged

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 239 · function

```
void FDirectoryPlaceholderModule::OnDirectoryChanged(const TArray<FFileChangeData> & InFileChanges)
```

AST · строки 239–305

```
241 Объявляет — TArray<UPackage*> PackagesToSave;
243 Перебор — for (const FFileChangeData& FileChange : InFileChanges)
246   Если (FPaths::DirectoryExists(FileChange.Filename) && (FileChange.Action == FFileChangeData::FCA_Added))
248     Объявляет — FString PackagePath;
249     Если (!FPackageName::TryConvertFilenameToLongPackageName(FileChange.Filename, PackagePath))
251       Переходит к следующей итерации — continue;
255     Если (PackagePath.Contains(FPackagePath::GetExternalActorsFolderName()) || PackagePath.Contains(FPackagePath::GetExternalObjectsFolderName()))
257       Переходит к следующей итерации — continue;
261     Объявляет — const UDirectoryPlaceholderSettings* const Settings = GetDefault<UDirectoryPlaceholderSettings>();
262     Объявляет — const bool bExclude = Algo::AnyOf(Settings->ExcludePaths, [&PackagePath](const FString& ExcludePath) { return FPaths::IsUnderDirectory(PackagePath, ExcludePath); });
267     Если (bExclude)
269       Переходит к следующей итерации — continue;
274     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
276     Объявляет — TArray<FAssetData> AssetDataList;
277     Объявляет — constexpr bool bRecursive = true;
278     Если (AssetRegistryModule.Get().HasAssets(*PackagePath, bRecursive))
280       Переходит к следующей итерации — continue;
284     Объявляет — const FString AssetName = FString(TEXT("UE_Placeholder"));
286     Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
287     Объявляет — const UObject* const PlaceholderAsset = AssetTools.CreateAsset(AssetName, PackagePath, UDirectoryPlaceholder::StaticClass(), NewObject<UDirectoryPlaceholderFactory>());
291     Если (PlaceholderAsset)
293       Вызывает PackagesToSave.Add(PlaceholderAsset->GetPackage())
294       Вызывает UE_LOGF(LogDirectoryPlaceholder, Verbose, "New Directory Placeholder was created in %ls", *PackagePath)
296     Иначе
298       Вызывает UE_LOGF(LogDirectoryPlaceholder, Warning, "Failed to create new Directory Plcaeholder in %ls", *PackagePath)
303 Объявляет — const bool bOnlyDirty = false;
304 Вызывает UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, bOnlyDirty)
```

<a id="sym-150596"></a>

## FDirectoryPlaceholderModule::OnDirectoryChanged::__anon09d85f720302

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 263 · function

```
FDirectoryPlaceholderModule::OnDirectoryChanged::__anon09d85f720302(const FString& ExcludePath)
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [&PackagePath]
264 Возвращает FPaths::IsUnderDirectory(PackagePath, ExcludePath)
```

<a id="sym-150597"></a>

## FDirectoryPlaceholderModule::OnDeleteFolders

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 307 · function

```
void FDirectoryPlaceholderModule::OnDeleteFolders(const TArray<FContentBrowserItemPath> & PathsToDelete)
```

AST · строки 307–337

```
309 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
312 Объявляет — FARFilter Filter;
313 Записывает в Filter.bRecursivePaths значение true
314 Перебор — for (const FContentBrowserItemPath& Path : PathsToDelete)
316   Вызывает Filter.PackagePaths.Add(Path.GetInternalPathName())
320 Объявляет — TArray<FAssetData> AssetDataList;
321 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetDataList)
324 Перебор — for (const FAssetData& AssetData : AssetDataList)
326   Если (AssetData.GetClass() != UDirectoryPlaceholder::StaticClass())
328     Завершает вызов без значения
333 Объявляет — const bool bShowConfirmation = false;
334 Объявляет — const int32 NumAssetsDeleted = ObjectTools::DeleteAssets(AssetDataList, bShowConfirmation);
336 Вызывает UE_LOGF(LogDirectoryPlaceholder, Verbose, "Deleted %d Directory Placeholders", NumAssetsDeleted)
```

<a id="sym-150598"></a>

## IMPLEMENT_MODULE

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderModule.cpp, строка 339 · prototype

```
IMPLEMENT_MODULE(FDirectoryPlaceholderModule,DirectoryPlaceholder)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-150599"></a>

## UDirectoryPlaceholderSettings::UDirectoryPlaceholderSettings

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderSettings.h, строка 18 · prototype

```
UDirectoryPlaceholderSettings::UDirectoryPlaceholderSettings()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150600"></a>

## UE::DirectoryPlaceholder::Private::CleanupPlaceholdersInternal

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderUtils.cpp, строка 16 · function

```
bool UE::DirectoryPlaceholder::Private::CleanupPlaceholdersInternal(FName Path)
```

AST · строки 16–54

```
18 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
21 Объявляет — TArray<FName> SubPaths;
22 Объявляет — constexpr bool bRecursive = false;
23 Вызывает AssetRegistryModule.Get().GetSubPaths(Path, SubPaths, bRecursive)
26 Объявляет — bool bSubPathsHaveAssets = false;
27 Объявляет — FScopedSlowTask Progress(SubPaths.Num(), LOCTEXT("SlowTaskStartText", "Removing unnecessary placeholders..."));
28 Перебор — for (FName SubPath : SubPaths)
30   Вызывает Progress.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("SlowTaskSubText", "{0}"), FText::FromName(SubPath)))
31   Обновляет bSubPathsHaveAssets операцией |= с CleanupPlaceholdersInternal(SubPath)
35 Объявляет — TArray<FAssetData> AssetDataList;
36 Вызывает AssetRegistryModule.Get().GetAssetsByPath(Path, AssetDataList, bRecursive)
39 Объявляет — const bool bHasAssets = AssetDataList.ContainsByPredicate([](const FAssetData& AssetData) { return AssetData.GetClass() != UDirectoryPlaceholder::StaticClass(); });
42 Если (bHasAssets || bSubPathsHaveAssets)
44   Объявляет — TArray<FAssetData> PlacesholdersToDelete = AssetDataList.FilterByPredicate([](const FAssetData& AssetData) {return AssetData.GetClass() == UDirectoryPlaceholder::StaticClass(); });
46   Если (PlacesholdersToDelete.Num() > 0)
48     Объявляет — const bool bShowConfirmation = false;
49     Объявляет — const int32 NumAssetsDeleted = ObjectTools::DeleteAssets(PlacesholdersToDelete, bShowConfirmation);
53 Возвращает bHasAssets || bSubPathsHaveAssets
```

<a id="sym-150601"></a>

## UE::DirectoryPlaceholder::Private::CleanupPlaceholdersInternal::__anon1a5a5f1d0102

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderUtils.cpp, строка 39 · function

```
UE::DirectoryPlaceholder::Private::CleanupPlaceholdersInternal::__anon1a5a5f1d0102(const FAssetData& AssetData)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает AssetData.GetClass() != UDirectoryPlaceholder::StaticClass()
```

<a id="sym-150602"></a>

## UE::DirectoryPlaceholder::Private::CleanupPlaceholdersInternal::__anon1a5a5f1d0202

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderUtils.cpp, строка 44 · function

```
UE::DirectoryPlaceholder::Private::CleanupPlaceholdersInternal::__anon1a5a5f1d0202(const FAssetData& AssetData)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Возвращает AssetData.GetClass() == UDirectoryPlaceholder::StaticClass()
```

<a id="sym-150603"></a>

## UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPath

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderUtils.cpp, строка 57 · function

```
void UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPath(const FString & Path)
```

AST · строки 57–61

```
59 Объявляет — TArray<FString> Paths = { Path };
60 Вызывает CleanupPlaceholdersInPaths(Paths)
```

<a id="sym-150604"></a>

## UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPaths

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderUtils.cpp, строка 63 · function

```
void UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPaths(const TArray<FString> & Paths)
```

AST · строки 63–89

```
65 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
68 Объявляет — TArray<FString> ValidPaths;
69 Вызывает Algo::Transform(Paths, ValidPaths, [](FString Path) { Path.RemoveFromStart(TEXT("/All")); return Path; })
77 Записывает в ValidPaths значение ValidPaths.FilterByPredicate([&AssetRegistryModule](FString Path) { return AssetRegistryModule.Get().PathExists(Path) && (Path.Equals(TEXT("/Game")) || Path.StartsWith(TEXT("/Game/"))); })
82 Объявляет — FScopedSlowTask Progress(ValidPaths.Num(), LOCTEXT("SlowTaskStartText", "Removing unnecessary placeholders..."));
83 Вызывает Progress.MakeDialog()
84 Перебор — for (const FString& Path : ValidPaths)
86   Вызывает Progress.EnterProgressFrame()
87   Вызывает UE::DirectoryPlaceholder::Private::CleanupPlaceholdersInternal(*Path)
```

<a id="sym-150605"></a>

## UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPaths::__anon1a5a5f1d0302

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderUtils.cpp, строка 70 · function

```
UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPaths::__anon1a5a5f1d0302(FString Path)
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — []
71 Вызывает Path.RemoveFromStart(TEXT("/All"))
72 Возвращает Path
```

<a id="sym-150606"></a>

## UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPaths::__anon1a5a5f1d0402

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderUtils.cpp, строка 78 · function

```
UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPaths::__anon1a5a5f1d0402(FString Path)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [&AssetRegistryModule]
79 Возвращает AssetRegistryModule.Get().PathExists(Path) && (Path.Equals(TEXT("/Game")) || Path.StartsWith(TEXT("/Game/")))
```

<a id="sym-150607"></a>

## UDirectoryPlaceholderLibrary::DeletePlaceholdersInPath

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderUtils.cpp, строка 91 · function

```
void UDirectoryPlaceholderLibrary::DeletePlaceholdersInPath(const FString & Path)
```

AST · строки 91–107

```
93 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
96 Объявляет — TArray<FAssetData> AssetDataList;
97 Объявляет — constexpr bool bRecursive = true;
98 Вызывает AssetRegistryModule.Get().GetAssetsByPath(*Path, AssetDataList, bRecursive)
100 Объявляет — TArray<FAssetData> PlacesholdersToDelete = AssetDataList.FilterByPredicate([](const FAssetData& AssetData) {return AssetData.GetClass() == UDirectoryPlaceholder::StaticClass(); });
102 Если (PlacesholdersToDelete.Num() > 0)
104   Объявляет — const bool bShowConfirmation = false;
105   Объявляет — const int32 NumAssetsDeleted = ObjectTools::DeleteAssets(PlacesholdersToDelete, bShowConfirmation);
```

<a id="sym-150608"></a>

## UDirectoryPlaceholderLibrary::DeletePlaceholdersInPath::__anon1a5a5f1d0502

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Private/DirectoryPlaceholderUtils.cpp, строка 100 · function

```
UDirectoryPlaceholderLibrary::DeletePlaceholdersInPath::__anon1a5a5f1d0502(const FAssetData& AssetData)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — []
100 Возвращает AssetData.GetClass() == UDirectoryPlaceholder::StaticClass()
```

<a id="sym-150609"></a>

## UDirectoryPlaceholder::UDirectoryPlaceholder

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Public/DirectoryPlaceholder.h, строка 22 · prototype

```
UDirectoryPlaceholder::UDirectoryPlaceholder()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150610"></a>

## UDirectoryPlaceholderSearchFilter::AddFrontEndFilterExtensions

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Public/DirectoryPlaceholder.h, строка 33 · prototype

```
void UDirectoryPlaceholderSearchFilter::AddFrontEndFilterExtensions(TSharedPtr<FFrontendFilterCategory> DefaultCategory,TArray<TSharedRef<FFrontendFilter>> & InOutFilterList) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150566)

Комментарий исходника

```
Begin UContentBrowserFrontEndFilterExtension Interface
```

<a id="sym-150611"></a>

## UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPath

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Public/DirectoryPlaceholderUtils.h, строка 20 · prototype

```
void UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPath(const FString & Path)
```

[Разбор связанной реализации](symbols-0151.md#sym-150603)

Комментарий исходника

```
Delete all unnecessary placeholder assets in this folder (and sub-folders)
```

<a id="sym-150612"></a>

## UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPaths

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Public/DirectoryPlaceholderUtils.h, строка 24 · prototype

```
void UDirectoryPlaceholderLibrary::CleanupPlaceholdersInPaths(const TArray<FString> & Paths)
```

[Разбор связанной реализации](symbols-0151.md#sym-150604)

Комментарий исходника

```
Delete all unnecessary placeholder assets in these folders (and sub-folders)
```

<a id="sym-150613"></a>

## UDirectoryPlaceholderLibrary::DeletePlaceholdersInPath

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/Public/DirectoryPlaceholderUtils.h, строка 28 · prototype

```
void UDirectoryPlaceholderLibrary::DeletePlaceholdersInPath(const FString & Path)
```

[Разбор связанной реализации](symbols-0151.md#sym-150607)

Комментарий исходника

```
Delete all placeholder assets in this folder (and sub-folders)
```

<a id="sym-150614"></a>

## LoadJsonFile

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 23 · function

```
TSharedPtr<FJsonObject> LoadJsonFile(const FString & JsonPath)
```

AST · строки 23–36

```
25 Объявляет — TSharedPtr<FJsonObject> JsonObject;
27 Объявляет — FString JsonContent;
28 Если (!FFileHelper::LoadFileToString(JsonContent, *JsonPath))
30   Возвращает JsonObject
33 Объявляет — auto JsonReader = TJsonReaderFactory<>::Create(JsonContent);
34 Вызывает FJsonSerializer::Deserialize(JsonReader, JsonObject)
35 Возвращает JsonObject
```

<a id="sym-150615"></a>

## FDumpGPUHTTPUploadProvider::FDumpGPUHTTPUploadProvider

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 41 · function

```
FDumpGPUHTTPUploadProvider::FDumpGPUHTTPUploadProvider(const FString & InUploadURLPattern)
```

AST · строки 41–43

```
42 Инициализирует — : UploadURLPattern(InUploadURLPattern)
43 Пустое тело функции.
```

<a id="sym-150616"></a>

## FDumpGPUHTTPUploadProvider::UploadDump

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 45 · prototype

```
void FDumpGPUHTTPUploadProvider::UploadDump(const FDumpParameters & Parameters)
```

[Разбор связанной реализации](symbols-0151.md#sym-150630)

<a id="sym-150617"></a>

## FDumpGPUHTTPUploadProvider::~FDumpGPUHTTPUploadProvider

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 47 · prototype

```
FDumpGPUHTTPUploadProvider::~FDumpGPUHTTPUploadProvider()
```

[Разбор связанной реализации](symbols-0151.md#sym-150631)

<a id="sym-150618"></a>

## CreateHTTPUploadProvider

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 56 · function

```
IDumpGPUUploadServiceProvider * CreateHTTPUploadProvider(const FString & UploadURLPattern)
```

AST · строки 56–59

```
58 Возвращает new FDumpGPUHTTPUploadProvider(UploadURLPattern)
```

<a id="sym-150619"></a>

## FDumpGPUHTTPUpload::FDumpGPUHTTPUpload

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 66 · function

```
FDumpGPUHTTPUpload::FDumpGPUHTTPUpload(FDumpGPUHTTPUploadProvider * InProvider,const IDumpGPUUploadServiceProvider::FDumpParameters & InDumpParamters,const FString & InDumpUploadURL)
```

AST · строки 66–70

```
67 Инициализирует — : DumpParamters(InDumpParamters) , DumpUploadURL(InDumpUploadURL) , Provider(InProvider)
70 Пустое тело функции.
```

<a id="sym-150620"></a>

## FDumpGPUHTTPUpload::Start

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 72 · function

```
void FDumpGPUHTTPUpload::Start()
```

AST · строки 72–86

```
74 Вызывает check(IsInGameThread())
76 Вызывает IPlatformFile::GetPlatformPhysical().FindFilesRecursively(Files, *DumpParamters.LocalPath, nullptr)
78 Ветка препроцессора — #if WITH_EDITOR
79   Записывает в ProgressHandle значение FSlateNotificationManager::Get().StartProgressNotification(NSLOCTEXT("DumpGPUSerices", "UploadingGPUDump", "Uploading GPU dump"), Files.Num())
82 Цикл — for (int32 FileId = 0; FileId < kOverlappedRequests; FileId++)
84   Вызывает StartNextFileUpload()
```

<a id="sym-150621"></a>

## FDumpGPUHTTPUpload::AbortDueToError

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 88 · function

```
void FDumpGPUHTTPUpload::AbortDueToError()
```

AST · строки 88–107

```
90 Вызывает check(IsInGameThread())
92 Если (!bAbort)
94   Ветка препроцессора — #if WITH_EDITOR
95     Если (ProgressHandle.IsValid())
97       Вызывает FSlateNotificationManager::Get().CancelProgressNotification(ProgressHandle)
100   Записывает в bAbort значение true
103 Если (PendingHttpRequests.Num() == 0)
105   Возвращает Finish()
```

<a id="sym-150622"></a>

## FDumpGPUHTTPUpload::StartUploadFile

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 110 · function

```
void FDumpGPUHTTPUpload::StartUploadFile(int32 FileId)
```

AST · строки 110–205

```
112 Вызывает check(IsInGameThread())
113 Вызывает check(FileId < Files.Num())
115 Объявляет — FString RelativeFilePath = Files[FileId];
116 Вызывает FPaths::MakePathRelativeTo(RelativeFilePath, *DumpParamters.LocalPath)
118 Объявляет — FString FilePath = DumpParamters.LocalPath / RelativeFilePath;
120 Объявляет — TSharedPtr<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
121 Вызывает PendingHttpRequests.Add(HttpRequest)
123 Вызывает HttpRequest->SetURL(DumpUploadURL / RelativeFilePath)
124 Вызывает HttpRequest->SetVerb(TEXT("PUT"))
125 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/octet-stream"))
128 Если (RelativeFilePath == IDumpGPUUploadServiceProvider::FDumpParameters::kServiceFileName)
130   Объявляет — FString ServiceParameters = DumpParamters.DumpServiceParametersFileContent();
131   Вызывает HttpRequest->SetContentAsString(ServiceParameters)
132   Возвращает ProcessHttpRequest(HttpRequest, RelativeFilePath)
136 Если (DumpParamters.CompressionName.IsNone() || !DumpParamters.CompressionFiles.IsMatch(RelativeFilePath))
138   Если (!HttpRequest->SetContentAsStreamedFile(FilePath))
140     Возвращает AbortDueToError()
143   Возвращает ProcessHttpRequest(HttpRequest, RelativeFilePath)
147 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([this, RelativeFilePath, HttpRequest]() { FString FilePath = this->DumpParamters.LocalPath / RelativeFilePath; bool bSuccess = false; TArray<uint8> CompressedArray; TArray<uint8> UncompressedData; if (FFileHelper::LoadFileToArray(UncompressedData, *FilePath)) { const int32 UncompressedSize = UncompressedData.Num(); const int32 MaxCompressedSize = FCompression::CompressMemoryBound(DumpParamters.CompressionName, UncompressedSize, COMPRESS_BiasSize); CompressedArray.SetNumUninitialized(MaxCompressedSize); int32 CompressedSize = MaxCompressedSize; bSuccess = FCompression::CompressMemory( DumpParamters.CompressionName, /* out */ CompressedArray.GetData(), /* out */ CompressedSize, UncompressedData.GetData(), UncompressedSize, COMPRESS_BiasSize); UncompressedData.Empty(); if (bSuccess) { check(CompressedSize <= MaxCompressedSize); CompressedArray.SetNum(CompressedSize, EAllowShrinking::No); UE_LOGF(LogDumpGPUServices, Verbose, "Compress %ls completed", *RelativeFilePath); } else { UE_LOGF(LogDumpGPUServices, Warning, "Failed to compress %ls", *RelativeFilePath); } } else { UE_LOGF(LogDumpGPUServices, Warning, "Failed to load %ls", *RelativeFilePath); } if (bSuccess) { HttpRequest->SetContent(MoveTemp(CompressedArray)); // Queue game thread task to issue HTTP request FFunctionGraphTask::CreateAndDispatchWhenReady([this, RelativeFilePath, HttpRequest]() { this->ProcessHttpRequest(HttpRequest, RelativeFilePath); }, TStatId(), nullptr, ENamedThreads::GameThread); } else { // Queue game thread task to issue error FFunctionGraphTask::CreateAndDispatchWhenReady([this]() { this->AbortDueToError(); }, TStatId(), nullptr, ENamedThreads::GameThread); } }, TStatId(), nullptr, ENamedThreads::AnyBackgroundThreadNormalTask)
```

<a id="sym-150623"></a>

## FDumpGPUHTTPUpload::StartUploadFile::__anon207d663b0102

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 148 · function

```
FDumpGPUHTTPUpload::StartUploadFile::__anon207d663b0102()
```

Лямбда AST · строки 148–204

```
147 Захват лямбды — [this, RelativeFilePath, HttpRequest]
149 Объявляет — FString FilePath = this->DumpParamters.LocalPath / RelativeFilePath;
151 Объявляет — bool bSuccess = false;
152 Объявляет — TArray<uint8> CompressedArray;
154 Объявляет — TArray<uint8> UncompressedData;
155 Если (FFileHelper::LoadFileToArray(UncompressedData, *FilePath))
157   Объявляет — const int32 UncompressedSize = UncompressedData.Num();
158   Объявляет — const int32 MaxCompressedSize = FCompression::CompressMemoryBound(DumpParamters.CompressionName, UncompressedSize, COMPRESS_BiasSize);
160   Вызывает CompressedArray.SetNumUninitialized(MaxCompressedSize)
161   Объявляет — int32 CompressedSize = MaxCompressedSize;
162   Записывает в bSuccess значение FCompression::CompressMemory( DumpParamters.CompressionName, /* out */ CompressedArray.GetData(), /* out */ CompressedSize, UncompressedData.GetData(), UncompressedSize, COMPRESS_BiasSize)
168   Вызывает UncompressedData.Empty()
170   Если (bSuccess)
172     Вызывает check(CompressedSize <= MaxCompressedSize)
173     Вызывает CompressedArray.SetNum(CompressedSize, EAllowShrinking::No)
174     Вызывает UE_LOGF(LogDumpGPUServices, Verbose, "Compress %ls completed", *RelativeFilePath)
176   Иначе
178     Вызывает UE_LOGF(LogDumpGPUServices, Warning, "Failed to compress %ls", *RelativeFilePath)
181 Иначе
183   Вызывает UE_LOGF(LogDumpGPUServices, Warning, "Failed to load %ls", *RelativeFilePath)
186 Если (bSuccess)
188   Вызывает HttpRequest->SetContent(MoveTemp(CompressedArray))
191   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([this, RelativeFilePath, HttpRequest]() { this->ProcessHttpRequest(HttpRequest, RelativeFilePath); }, TStatId(), nullptr, ENamedThreads::GameThread)
196 Иначе
199   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([this]() { this->AbortDueToError(); }, TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-150624"></a>

## FDumpGPUHTTPUpload::StartUploadFile::__anon207d663b0102::__anon207d663b0202

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 192 · function

```
FDumpGPUHTTPUpload::StartUploadFile::__anon207d663b0102::__anon207d663b0202()
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [this, RelativeFilePath, HttpRequest]
193 Вызывает this->ProcessHttpRequest(HttpRequest, RelativeFilePath)
```

<a id="sym-150625"></a>

## FDumpGPUHTTPUpload::StartUploadFile::__anon207d663b0102::__anon207d663b0302

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 200 · function

```
FDumpGPUHTTPUpload::StartUploadFile::__anon207d663b0102::__anon207d663b0302()
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [this]
201 Вызывает this->AbortDueToError()
```

<a id="sym-150626"></a>

## FDumpGPUHTTPUpload::ProcessHttpRequest

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 207 · function

```
void FDumpGPUHTTPUpload::ProcessHttpRequest(TSharedPtr<IHttpRequest,ESPMode::ThreadSafe> HttpRequest,const FString & RelativeFilePath)
```

AST · строки 207–249

```
209 Вызывает check(IsInGameThread())
211 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([this, RelativeFilePath](FHttpRequestPtr HttpRequestPtr, FHttpResponsePtr HttpResponse, bool bSuccess) { check(IsInGameThread()); EHttpRequestStatus::Type RequestStatus = HttpRequestPtr->GetStatus(); int32 ResponseCode = HttpResponse ? HttpResponse->GetResponseCode() : 0; // Remove the request from in-flight requests PendingHttpRequests.Remove(HttpRequestPtr); if (RequestStatus == EHttpRequestStatus::Succeeded && ResponseCode == 201) { UE_LOGF(LogDumpGPUServices, Verbose, "Upload %ls completed", *RelativeFilePath); FilesCompleted++; #if WITH_EDITOR if (!bAbort && ProgressHandle.IsValid()) { FSlateNotificationManager::Get().UpdateProgressNotification(ProgressHandle, FilesCompleted); } #endif if ((FilesCompleted % 20) == 0) { UE_LOGF(LogDumpGPUServices, Display, "Uploaded %d out of %d files", FilesCompleted, Files.Num()); } StartNextFileUpload(); } else { UE_LOGF(LogDumpGPUServices, Warning, "Upload %ls failed", *RelativeFilePath); AbortDueToError(); } })
248 Вызывает HttpRequest->ProcessRequest()
```

<a id="sym-150627"></a>

## FDumpGPUHTTPUpload::ProcessHttpRequest::__anon207d663b0402

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 212 · function

```
FDumpGPUHTTPUpload::ProcessHttpRequest::__anon207d663b0402(FHttpRequestPtr HttpRequestPtr, FHttpResponsePtr HttpResponse, bool bSuccess)
```

Лямбда AST · строки 212–246

```
211 Захват лямбды — [this, RelativeFilePath]
213 Вызывает check(IsInGameThread())
215 Объявляет — EHttpRequestStatus::Type RequestStatus = HttpRequestPtr->GetStatus();
216 Объявляет — int32 ResponseCode = HttpResponse ? HttpResponse->GetResponseCode() : 0;
219 Вызывает PendingHttpRequests.Remove(HttpRequestPtr)
221 Если (RequestStatus == EHttpRequestStatus::Succeeded && ResponseCode == 201)
223   Вызывает UE_LOGF(LogDumpGPUServices, Verbose, "Upload %ls completed", *RelativeFilePath)
225   Операция — FilesCompleted++
227   Ветка препроцессора — #if WITH_EDITOR
228     Если (!bAbort && ProgressHandle.IsValid())
230       Вызывает FSlateNotificationManager::Get().UpdateProgressNotification(ProgressHandle, FilesCompleted)
234   Если ((FilesCompleted % 20) == 0)
236     Вызывает UE_LOGF(LogDumpGPUServices, Display, "Uploaded %d out of %d files", FilesCompleted, Files.Num())
239   Вызывает StartNextFileUpload()
241 Иначе
243   Вызывает UE_LOGF(LogDumpGPUServices, Warning, "Upload %ls failed", *RelativeFilePath)
244   Вызывает AbortDueToError()
```

<a id="sym-150628"></a>

## FDumpGPUHTTPUpload::StartNextFileUpload

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 251 · function

```
void FDumpGPUHTTPUpload::StartNextFileUpload()
```

AST · строки 251–270

```
253 Вызывает check(IsInGameThread())
255 Если (bAbort)
257   Возвращает AbortDueToError()
260 Если (NextFileToUpload < Files.Num())
262   Вызывает StartUploadFile(NextFileToUpload)
263   Операция — NextFileToUpload++
266 Если (PendingHttpRequests.Num() == 0)
268   Возвращает Finish()
```

<a id="sym-150629"></a>

## FDumpGPUHTTPUpload::Finish

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 272 · function

```
void FDumpGPUHTTPUpload::Finish()
```

AST · строки 272–304

```
274 Вызывает check(IsInGameThread())
275 Вызывает check(PendingHttpRequests.Num() == 0)
277 Объявляет — FString AbsDumpingDirectoryPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*DumpParamters.LocalPath);
278 Если (bAbort == false)
280   Вызывает IPlatformFile::GetPlatformPhysical().DeleteDirectoryRecursively(*DumpParamters.LocalPath)
281   Вызывает UE_LOGF(LogDumpGPUServices, Display, "DumpGPU HTTP Upload to %ls completed", *DumpUploadURL)
282   Вызывает UE_LOGF(LogDumpGPUServices, Display, "%ls has been deleted", *AbsDumpingDirectoryPath)
284   Ветка препроцессора — #if WITH_EDITOR && PLATFORM_DESKTOP
285     Вызывает FPlatformProcess::LaunchURL(*DumpUploadURL, nullptr, nullptr)
288 Иначе
290   Вызывает UE_LOGF(LogDumpGPUServices, Warning, "DumpGPU HTTP Upload to %ls failed", *DumpUploadURL)
291   Вызывает UE_LOGF(LogDumpGPUServices, Display, "%ls is still available on disk", *AbsDumpingDirectoryPath)
294 Если (Provider->PendingUploads.Contains(this))
296   Вызывает Provider->PendingUploads.Remove(this)
297   Если (Provider->PendingUploads.Num() > 0)
299     Вызывает Provider->PendingUploads[0]->Start()
303 Операция — delete this
```

<a id="sym-150630"></a>

## FDumpGPUHTTPUploadProvider::UploadDump

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 323 · function

```
void FDumpGPUHTTPUploadProvider::UploadDump(const FDumpParameters & DumpParameters)
```

AST · строки 323–345

```
325 Вызывает check(IsInGameThread())
327 Объявляет — FString UploadURL;
329 Объявляет — FString Project = FApp::GetProjectName();
330 Объявляет — FString Platform = FPlatformProperties::IniPlatformName();
332 Записывает в UploadURL значение UploadURLPattern
333 Вызывает UploadURL.ReplaceInline(TEXT("[Project]"), *Project)
334 Вызывает UploadURL.ReplaceInline(TEXT("[Platform]"), *Platform)
335 Вызывает UploadURL.ReplaceInline(TEXT("[DumpTime]"), *DumpParameters.Time)
336 Вызывает UploadURL.ReplaceInline(TEXT("[DumpType]"), *DumpParameters.Type)
339 Объявляет — FDumpGPUHTTPUpload* PendingUpload = new FDumpGPUHTTPUpload(this, DumpParameters, UploadURL);
340 Вызывает PendingUploads.Add(PendingUpload)
341 Если (PendingUploads.Num() == 1)
343   Вызывает PendingUploads[0]->Start()
```

<a id="sym-150631"></a>

## FDumpGPUHTTPUploadProvider::~FDumpGPUHTTPUploadProvider

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUHTTPUploadServices.cpp, строка 347 · function

```
FDumpGPUHTTPUploadProvider::~FDumpGPUHTTPUploadProvider()
```

AST · строки 347–362

```
349 Вызывает check(IsInGameThread())
351 Если (PendingUploads.Num() > 0)
353   Цикл — for (int32 i = 1; i < PendingUploads.Num(); i++)
355     Операция — delete PendingUploads[i]
357   Вызывает PendingUploads.SetNum(1)
359   Вызывает PendingUploads[0]->AbortDueToError()
360   Вызывает ensure(PendingUploads.Num() == 0)
```

<a id="sym-150632"></a>

## FDumpGPUServices::StartupModule

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUServices.cpp, строка 12 · prototype

```
void FDumpGPUServices::StartupModule()
```

[Разбор связанной реализации](symbols-0151.md#sym-150636)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-150633"></a>

## FDumpGPUServices::ShutdownModule

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUServices.cpp, строка 13 · prototype

```
void FDumpGPUServices::ShutdownModule()
```

[Разбор связанной реализации](symbols-0151.md#sym-150637)

<a id="sym-150634"></a>

## IMPLEMENT_MODULE

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUServices.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FDumpGPUServices,DumpGPUServices)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-150635"></a>

## CreateHTTPUploadProvider

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUServices.cpp, строка 22 · prototype

```
IDumpGPUUploadServiceProvider * CreateHTTPUploadProvider(const FString & UploadURLPattern)
```

Реализация для этой записи пока не установлена.

<a id="sym-150636"></a>

## FDumpGPUServices::StartupModule

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUServices.cpp, строка 25 · function

```
void FDumpGPUServices::StartupModule()
```

AST · строки 25–53

```
27 Если (IDumpGPUUploadServiceProvider::GProvider)
29   Завершает вызов без значения
32 Объявляет — FString UploadURLPattern;
33 Вызывает GConfig->GetString(TEXT("Rendering.DumpGPUServices"), TEXT("UploadURLPattern"), UploadURLPattern, GEngineIni)
36 Ветка препроцессора — #if defined(DUMPGPU_SERVICES_DEFAULT_URL_PATTERN)
37   Если (UploadURLPattern.IsEmpty())
39     Записывает в UploadURLPattern значение TEXT(DUMPGPU_SERVICES_DEFAULT_URL_PATTERN)
43 Если (UploadURLPattern.StartsWith(TEXT("http://")))
45   Записывает в UploadProvider значение CreateHTTPUploadProvider(UploadURLPattern)
48 Если (UploadProvider)
50   Записывает в IDumpGPUUploadServiceProvider::GProvider значение UploadProvider
51   Вызывает UE_LOGF(LogDumpGPUServices, Display, "DumpGPU upload service set up with %ls", *UploadURLPattern)
```

<a id="sym-150637"></a>

## FDumpGPUServices::ShutdownModule

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUServices.cpp, строка 55 · function

```
void FDumpGPUServices::ShutdownModule()
```

AST · строки 55–68

```
57 Если (!UploadProvider)
59   Завершает вызов без значения
62 Если (IDumpGPUUploadServiceProvider::GProvider == UploadProvider)
64   Записывает в IDumpGPUUploadServiceProvider::GProvider значение nullptr
67 Операция — delete UploadProvider
```

<a id="sym-150638"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Private/DumpGPUServices.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDumpGPUServices,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-150639"></a>

## IDumpGPUServices::Get

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Public/IDumpGPUServices.h, строка 23 · function

```
IDumpGPUServices & IDumpGPUServices::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked< IDumpGPUServices >( "DumpGPUServices" )
```

<a id="sym-150640"></a>

## IDumpGPUServices::IsAvailable

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/Public/IDumpGPUServices.h, строка 33 · function

```
bool IDumpGPUServices::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded( "DumpGPUServices" )
```

<a id="sym-150641"></a>

## IMPLEMENT_MODULE

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/FieldNotificationTraceModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(UE::FieldNotification::FTraceModule,FieldNotificationTrace)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-150642"></a>

## UE::FieldNotification::FTraceModule::FTraceModule

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/FieldNotificationTraceModule.h, строка 16 · prototype

```
UE::FieldNotification::FTraceModule::FTraceModule()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150643"></a>

## UE_TRACE_CHANNEL

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/Trace/FieldNotificationTrace.cpp, строка 17 · prototype

```
UE_TRACE_CHANNEL(FieldNotificationChannel)
```

[Одноимённые определения макроса](macros.md#macro-1987)

<a id="sym-150644"></a>

## UE::FieldNotification::Private::__anon1f852af00102

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/Trace/FieldNotificationTrace.cpp, строка 26 · function

```
UE::FieldNotification::Private::__anon1f852af00102(const TArray<FString>& Args)
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — []
26 Вызывает FTrace::StartTracing()
```

<a id="sym-150645"></a>

## UE::FieldNotification::Private::__anon1f852af00202

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/Trace/FieldNotificationTrace.cpp, строка 32 · function

```
UE::FieldNotification::Private::__anon1f852af00202(const TArray<FString>& Args)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — []
32 Вызывает FTrace::StopTracing()
```

<a id="sym-150646"></a>

## UE::FieldNotification::Private::TraceFNameId

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/Trace/FieldNotificationTrace.cpp, строка 35 · prototype

```
uint32 UE::FieldNotification::Private::TraceFNameId(FName Name)
```

[Разбор связанной реализации](symbols-0151.md#sym-150653)

<a id="sym-150647"></a>

## UE::FieldNotification::Private::TraceStringId

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/Trace/FieldNotificationTrace.cpp, строка 36 · prototype

```
uint32 UE::FieldNotification::Private::TraceStringId(const FString & Value)
```

[Разбор связанной реализации](symbols-0151.md#sym-150654)

<a id="sym-150648"></a>

## UE::FieldNotification::UE_TRACE_EVENT_BEGIN

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/Trace/FieldNotificationTrace.cpp, строка 43 · function

```
UE::FieldNotification::UE_TRACE_EVENT_BEGIN(FieldNotification,ObjectBegin)
```

Границы Ctags · строки 43–83

```
63 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(FieldNotificationChannel);
64 Если (!bChannelEnabled || Interface.GetObject() == nullptr)
66   Завершает вызов без значения
69 Если (Interface.GetObject()->HasAnyFlags(RF_ClassDefaultObject))
71   Завершает вызов без значения
74 Вызывает TRACE_OBJECT_LIFETIME_BEGIN(Interface.GetObject())
76 Операция — UE_TRACE_LOG(FieldNotification, ObjectBegin, FieldNotificationChannel) << ObjectBegin.Cycle(FPlatformTime::Cycles64()) << ObjectBegin.ObjectId(FObjectTrace::GetObjectId(Interface.GetObject()))
```

<a id="sym-150649"></a>

## UE::FieldNotification::FTrace::OutputObjectEnd

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/Trace/FieldNotificationTrace.cpp, строка 85 · function

```
void UE::FieldNotification::FTrace::OutputObjectEnd(TScriptInterface<INotifyFieldValueChanged> Interface)
```

AST с фрагментами · строки 85–103

```
87 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(FieldNotificationChannel);
88 Если (!bChannelEnabled || Interface.GetObject() == nullptr)
90   Завершает вызов без значения
93 Если (Interface.GetObject()->HasAnyFlags(RF_ClassDefaultObject))
95   Завершает вызов без значения
98 Вызывает TRACE_OBJECT_LIFETIME_END(Interface.GetObject())
100 Операция — UE_TRACE_LOG(FieldNotification, ObjectEnd, FieldNotificationChannel) << ObjectEnd.Cycle(FPlatformTime::Cycles64()) << ObjectEnd.ObjectId(FObjectTrace::GetObjectId(Interface.GetObject()))
```

<a id="sym-150650"></a>

## UE::FieldNotification::FTrace::OutputUpdateField

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/Trace/FieldNotificationTrace.cpp, строка 105 · function

```
void UE::FieldNotification::FTrace::OutputUpdateField(UObject * Instance,UE::FieldNotification::FFieldId Id)
```

AST с фрагментами · строки 105–143

```
107 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(FieldNotificationChannel);
108 Если (!bChannelEnabled || Instance == nullptr || !Id.IsValid())
110   Завершает вызов без значения
113 Если (Instance->HasAnyFlags(RF_ClassDefaultObject))
115   Завершает вызов без значения
118 Фрагмент с неоднозначным синтаксисом — TRACE_OBJECT(Instance) const
120 Объявляет — uint64 StartCycle = FPlatformTime::Cycles64();
121 Объявляет — const uint64 ObjectId = FObjectTrace::GetObjectId(Instance);
122 Объявляет — const uint32 NameId = Private::TraceFNameId(Id.GetName());
124 Ветка препроцессора — #if UE_FIELDNOTIFICATION_TRACE_FIELDVALUE
125   Если (const FProperty* Property = Instance->GetClass()->FindPropertyByName(Id.GetName()))
127     Объявляет — IGameplayInsightsModule& GameplayInsightsModule = FModuleManager::GetModuleChecked<IGameplayInsightsModule>("GameplayInsights");
128     Вызывает GameplayInsightsModule.TraceObjectProperty(Instance, Property)
130   Иначе
133     Объявляет — IGameplayInsightsModule& GameplayInsightsModule = FModuleManager::GetModuleChecked<IGameplayInsightsModule>("GameplayInsights");
134     Вызывает GameplayInsightsModule.TraceObjectProperties(Instance)
138 Операция — UE_TRACE_LOG(FieldNotification, FieldValueChanged, FieldNotificationChannel) << FieldValueChanged.Cycle(StartCycle) << FieldValueChanged.RecordingTime(FObjectTrace::GetWorldElapsedTime(Instance->GetWorld())) << FieldValueChanged.ObjectId(ObjectId) << FieldValueChanged.FieldNotifyId(NameId)
```

<a id="sym-150651"></a>

## UE::FieldNotification::FTrace::StartTracing

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/Trace/FieldNotificationTrace.cpp, строка 145 · function

```
void UE::FieldNotification::FTrace::StartTracing()
```

AST · строки 145–158

```
147 Если (Private::bTraceIsRecording)
149   Завершает вызов без значения
151 Записывает в Private::bTraceIsRecording значение false
153 Вызывает UE::Trace::ToggleChannel(TEXT("FieldNotificationChannel"), true)
154 Вызывает UE::Trace::ToggleChannel(TEXT("Object"), true)
155 Ветка препроцессора — #if UE_FIELDNOTIFICATION_TRACE_FIELDVALUE
156   Вызывает UE::Trace::ToggleChannel(TEXT("ObjectProperties"), true)
```

<a id="sym-150652"></a>

## UE::FieldNotification::FTrace::StopTracing

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/Trace/FieldNotificationTrace.cpp, строка 160 · function

```
void UE::FieldNotification::FTrace::StopTracing()
```

AST · строки 160–163

```
162 Вызывает UE::Trace::ToggleChannel(TEXT("FieldNotificationChannel"), false)
```

<a id="sym-150653"></a>

## UE::FieldNotification::Private::TraceFNameId

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/Trace/FieldNotificationTrace.cpp, строка 183 · function

```
uint32 UE::FieldNotification::Private::TraceFNameId(FName Name)
```

AST · строки 183–214

```
185 Если (Name.IsNone())
187   Возвращает 0
192 Объявляет — FRWScopeLock ScopeLock(StringIdInstance.SetLock, SLT_ReadOnly);
193 Если (uint32* FoundId = StringIdInstance.NameToId.Find(Name))
195   Возвращает *FoundId
200 Объявляет — uint32 NewId = 0;
202 Объявляет — FRWScopeLock ScopeLock(StringIdInstance.SetLock, SLT_Write);
203 Операция — ++StringIdInstance.CurrentId
204 Записывает в NewId значение StringIdInstance.CurrentId
205 Вызывает StringIdInstance.NameToId.Add(Name, NewId)
208 Объявляет — FString Value = Name.ToString();
209 Операция — UE_TRACE_LOG(FieldNotification, StringId, FieldNotificationChannel, Value.Len() * sizeof(TCHAR)) << StringId.Id(NewId) << StringId.Value(*Value, Value.Len())
213 Возвращает NewId
```

<a id="sym-150654"></a>

## UE::FieldNotification::Private::TraceStringId

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Private/Trace/FieldNotificationTrace.cpp, строка 216 · function

```
uint32 UE::FieldNotification::Private::TraceStringId(const FString & Value)
```

AST · строки 216–246

```
218 Если (Value.IsEmpty())
220   Возвращает 0
225 Объявляет — FRWScopeLock ScopeLock(StringIdInstance.SetLock, SLT_ReadOnly);
226 Если (uint32* FoundId = StringIdInstance.StringToId.Find(Value))
228   Возвращает *FoundId
233 Объявляет — uint32 NewId = 0;
235 Объявляет — FRWScopeLock ScopeLock(StringIdInstance.SetLock, SLT_Write);
236 Операция — ++StringIdInstance.CurrentId
237 Записывает в NewId значение StringIdInstance.CurrentId
238 Вызывает StringIdInstance.StringToId.Add(Value, NewId)
241 Операция — UE_TRACE_LOG(FieldNotification, StringId, FieldNotificationChannel, Value.Len() * sizeof(TCHAR)) << StringId.Id(NewId) << StringId.Value(*Value, Value.Len())
245 Возвращает NewId
```

<a id="sym-150655"></a>

## UE::FieldNotification::FTrace::OutputObjectBegin

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Public/Trace/FieldNotificationTrace.h, строка 24 · prototype

```
void UE::FieldNotification::FTrace::OutputObjectBegin(TScriptInterface<INotifyFieldValueChanged> Interface)
```

Реализация для этой записи пока не установлена.

<a id="sym-150656"></a>

## UE::FieldNotification::FTrace::OutputObjectEnd

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Public/Trace/FieldNotificationTrace.h, строка 25 · prototype

```
void UE::FieldNotification::FTrace::OutputObjectEnd(TScriptInterface<INotifyFieldValueChanged> Interface)
```

[Разбор связанной реализации](symbols-0151.md#sym-150649)

<a id="sym-150657"></a>

## UE::FieldNotification::FTrace::OutputUpdateField

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Public/Trace/FieldNotificationTrace.h, строка 26 · prototype

```
void UE::FieldNotification::FTrace::OutputUpdateField(UObject * Instance,FFieldId Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-150658"></a>

## UE::FieldNotification::FTrace::StartTracing

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Public/Trace/FieldNotificationTrace.h, строка 28 · prototype

```
void UE::FieldNotification::FTrace::StartTracing()
```

[Разбор связанной реализации](symbols-0151.md#sym-150651)

<a id="sym-150659"></a>

## UE::FieldNotification::FTrace::StopTracing

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/Public/Trace/FieldNotificationTrace.h, строка 29 · prototype

```
void UE::FieldNotification::FTrace::StopTracing()
```

[Разбор связанной реализации](symbols-0151.md#sym-150652)

<a id="sym-150660"></a>

## UE::FieldNotification::FRewindDebuggerExtension::Update

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationRewindDebugger.cpp, строка 11 · function

```
void UE::FieldNotification::FRewindDebuggerExtension::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

AST · строки 11–27

```
13 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
15 Объявляет — bool bFrameFound;
16 Объявляет — TraceServices::FFrame Frame;
18 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
19 Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
20 Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, RewindDebugger->CurrentTraceTime(), Frame)
23 Если (bFrameFound)
```

<a id="sym-150661"></a>

## UE::FieldNotification::FRewindDebuggerRuntimeExtension::RecordingStarted

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationRewindDebugger.cpp, строка 29 · function

```
void UE::FieldNotification::FRewindDebuggerRuntimeExtension::RecordingStarted()
```

AST · строки 29–32

```
31 Вызывает Trace::ToggleChannel(TEXT("FieldNotificationChannel"), true)
```

<a id="sym-150662"></a>

## UE::FieldNotification::FRewindDebuggerRuntimeExtension::RecordingStopped

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationRewindDebugger.cpp, строка 34 · function

```
void UE::FieldNotification::FRewindDebuggerRuntimeExtension::RecordingStopped()
```

AST · строки 34–37

```
36 Вызывает Trace::ToggleChannel(TEXT("FieldNotificationChannel"), false)
```

<a id="sym-150663"></a>

## UE::FieldNotification::FRewindDebuggerExtension::Update

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationRewindDebugger.h, строка 15 · prototype

```
void UE::FieldNotification::FRewindDebuggerExtension::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0151.md#sym-150660)

<a id="sym-150664"></a>

## UE::FieldNotification::FRewindDebuggerRuntimeExtension::RecordingStarted

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationRewindDebugger.h, строка 22 · prototype

```
void UE::FieldNotification::FRewindDebuggerRuntimeExtension::RecordingStarted()
```

[Разбор связанной реализации](symbols-0151.md#sym-150661)

<a id="sym-150665"></a>

## UE::FieldNotification::FRewindDebuggerRuntimeExtension::RecordingStopped

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationRewindDebugger.h, строка 23 · prototype

```
void UE::FieldNotification::FRewindDebuggerRuntimeExtension::RecordingStopped()
```

[Разбор связанной реализации](symbols-0151.md#sym-150662)

<a id="sym-150666"></a>

## UE::FieldNotification::FTraceAnalyzer::FTraceAnalyzer

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceAnalyzer.cpp, строка 14 · function

```
UE::FieldNotification::FTraceAnalyzer::FTraceAnalyzer(TraceServices::IAnalysisSession & InSession,FTraceProvider & InProvider)
```

AST · строки 14–18

```
15 Инициализирует — : Session(InSession) , Provider(InProvider)
17 Пустое тело функции.
```

<a id="sym-150667"></a>

## UE::FieldNotification::FTraceAnalyzer::OnAnalysisBegin

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceAnalyzer.cpp, строка 20 · function

```
void UE::FieldNotification::FTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 20–28

```
22 Объявляет — auto& Builder = Context.InterfaceBuilder;
24 Вызывает Builder.RouteEvent(RouteId_ObjectBegin, "FieldNotification", "ObjectBegin")
25 Вызывает Builder.RouteEvent(RouteId_ObjectEnd, "FieldNotification", "ObjectEnd")
26 Вызывает Builder.RouteEvent(RouteId_FieldValueChanged, "FieldNotification", "FieldValueChanged")
27 Вызывает Builder.RouteEvent(RouteId_StringId, "FieldNotification", "StringId")
```

<a id="sym-150668"></a>

## UE::FieldNotification::FTraceAnalyzer::OnEvent

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceAnalyzer.cpp, строка 30 · function

```
bool UE::FieldNotification::FTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 30–73

```
32 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FTraceAnalyzer"))
34 Объявляет — TraceServices::FAnalysisSessionEditScope _(Session);
36 Объявляет — const auto& EventData = Context.EventData;
37 Выбор ветви — switch (RouteId)
39   Ветка RouteId_ObjectBegin
41     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
42     Объявляет — uint64 ObjectId = EventData.GetValue<uint64>("ObjectId");
43     Вызывает Provider.AppendObjectBegin(ObjectId, Context.EventTime.AsSeconds(Cycle))
44     Выходит из ближайшего цикла или switch — break;
46   Ветка RouteId_ObjectEnd
48     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
49     Объявляет — uint64 ObjectId = EventData.GetValue<uint64>("ObjectId");
50     Вызывает Provider.AppendObjectEnd(ObjectId, Context.EventTime.AsSeconds(Cycle))
51     Выходит из ближайшего цикла или switch — break;
53   Ветка RouteId_FieldValueChanged
55     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
56     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
57     Объявляет — uint64 Id = EventData.GetValue<uint64>("ObjectId");
58     Объявляет — uint32 FieldNotifyId = EventData.GetValue<uint64>("FieldNotifyId");
59     Вызывает Provider.AppendFieldValueChanged(Id, Context.EventTime.AsSeconds(Cycle), RecordingTime, FieldNotifyId)
60     Выходит из ближайшего цикла или switch — break;
62   Ветка RouteId_StringId
64     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
65     Объявляет — FStringView Value;
66     Вызывает EventData.GetString("Value", Value)
67     Вызывает Provider.AppendFieldNotify(Id, FName(Value))
68     Выходит из ближайшего цикла или switch — break;
72 Возвращает true
```

<a id="sym-150669"></a>

## UE::FieldNotification::FTraceAnalyzer::FTraceAnalyzer

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceAnalyzer.h, строка 16 · prototype

```
UE::FieldNotification::FTraceAnalyzer::FTraceAnalyzer(TraceServices::IAnalysisSession & InSession,FTraceProvider & InProvider)
```

[Разбор связанной реализации](symbols-0151.md#sym-150666)

<a id="sym-150670"></a>

## UE::FieldNotification::FTraceAnalyzer::OnAnalysisBegin

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceAnalyzer.h, строка 18 · prototype

```
void UE::FieldNotification::FTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0151.md#sym-150667)

<a id="sym-150671"></a>

## UE::FieldNotification::FTraceAnalyzer::OnAnalysisEnd

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceAnalyzer.h, строка 19 · function

```
void UE::FieldNotification::FTraceAnalyzer::OnAnalysisEnd()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-150672"></a>

## UE::FieldNotification::FTraceAnalyzer::OnEvent

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceAnalyzer.h, строка 20 · prototype

```
bool UE::FieldNotification::FTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0151.md#sym-150668)

<a id="sym-150673"></a>

## UE::FieldNotification::FTraceEditorModule::StartupModule

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceEditorModule.cpp, строка 14 · function

```
void UE::FieldNotification::FTraceEditorModule::StartupModule()
```

AST · строки 14–22

```
16 Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, &RewindDebuggerExtension)
19 Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, &RewindDebuggerRuntimeExtension)
20 Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &TrackCreator)
21 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
```

<a id="sym-150674"></a>

## UE::FieldNotification::FTraceEditorModule::ShutdownModule

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceEditorModule.cpp, строка 25 · function

```
void UE::FieldNotification::FTraceEditorModule::ShutdownModule()
```

AST · строки 25–31

```
27 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
28 Вызывает IModularFeatures::Get().UnregisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &TrackCreator)
29 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, &RewindDebuggerRuntimeExtension)
30 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, &RewindDebuggerExtension)
```

<a id="sym-150675"></a>

## IMPLEMENT_MODULE

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceEditorModule.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(UE::FieldNotification::FTraceEditorModule,FieldNotificationTraceEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-150676"></a>

## UE::FieldNotification::FTraceEditorModule::FTraceEditorModule

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceEditorModule.h, строка 20 · prototype

```
UE::FieldNotification::FTraceEditorModule::FTraceEditorModule()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-150677"></a>

## UE::FieldNotification::FTraceEditorModule::StartupModule

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceEditorModule.h, строка 23 · prototype

```
void UE::FieldNotification::FTraceEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0151.md#sym-150673)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-150678"></a>

## UE::FieldNotification::FTraceEditorModule::ShutdownModule

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceEditorModule.h, строка 24 · prototype

```
void UE::FieldNotification::FTraceEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0151.md#sym-150674)

<a id="sym-150679"></a>

## UE::FieldNotification::FTraceProvider::FObject::FObject

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 15 · function

```
UE::FieldNotification::FTraceProvider::FObject::FObject(TraceServices::IAnalysisSession & InSession)
```

Границы Ctags · строки 15–19

```
18 Пустое тело функции.
```

<a id="sym-150680"></a>

## UE::FieldNotification::FTraceProvider::FTraceProvider

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 21 · function

```
UE::FieldNotification::FTraceProvider::FTraceProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 21–25

```
22 Инициализирует — : Session(InSession) , ObjectLifetimes(InSession.GetLinearAllocator())
24 Пустое тело функции.
```

<a id="sym-150681"></a>

## UE::FieldNotification::FTraceProvider::EnumerateObjects

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 27 · function

```
void UE::FieldNotification::FTraceProvider::EnumerateObjects(double StartTime,double EndTime,TFunctionRef<void (double InStartTime,double InEndTime,uint32 InDepth,const FObject &)> Callback) const
```

AST · строки 27–35

```
29 Вызывает ObjectLifetimes.EnumerateEvents(StartTime, EndTime, [this, &Callback](double InStartTime, double InEndTime, uint32 InDepth, const TSharedRef<FObject>& ExistsMessage) { Callback(InStartTime, InEndTime, InDepth, ExistsMessage.Get()); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-150682"></a>

## UE::FieldNotification::FTraceProvider::EnumerateObjects::__anoncafbcf640102

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 31 · function

```
UE::FieldNotification::FTraceProvider::EnumerateObjects::__anoncafbcf640102(double InStartTime, double InEndTime, uint32 InDepth, const TSharedRef<FObject>& ExistsMessage)
```

Лямбда AST · строки 31–34

```
30 Захват лямбды — [this, &Callback]
32 Вызывает Callback(InStartTime, InEndTime, InDepth, ExistsMessage.Get())
33 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-150683"></a>

## UE::FieldNotification::FTraceProvider::EnumerateFieldNotifies

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 37 · function

```
void UE::FieldNotification::FTraceProvider::EnumerateFieldNotifies(uint64 InObjectId,double InStartTime,double InEndTime,TFunctionRef<void (double InStartTime,double InEndTime,uint32 InDepth,const FFieldNotifyEvent &)> Callback) const
```

AST · строки 37–51

```
39 Вызывает Session.ReadAccessCheck()
41 Объявляет — const TSharedRef<FObject>* Found = ObjectIdToObject.Find(InObjectId);
42 Если (Found != nullptr)
44   Вызывает (*Found)->FieldNotifies.EnumerateEvents(InStartTime, InEndTime, [&Callback](double InNewStartTime, double InNewEndTime, uint32 InDepth, const FFieldNotifyEvent& ExistsMessage) { Callback(InNewStartTime, InNewEndTime, InDepth, ExistsMessage); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-150684"></a>

## UE::FieldNotification::FTraceProvider::EnumerateFieldNotifies::__anoncafbcf640202

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 46 · function

```
UE::FieldNotification::FTraceProvider::EnumerateFieldNotifies::__anoncafbcf640202(double InNewStartTime, double InNewEndTime, uint32 InDepth, const FFieldNotifyEvent& ExistsMessage)
```

Лямбда AST · строки 46–49

```
45 Захват лямбды — [&Callback]
47 Вызывает Callback(InNewStartTime, InNewEndTime, InDepth, ExistsMessage)
48 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-150685"></a>

## UE::FieldNotification::FTraceProvider::EnumerateRecordingFieldNotifies

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 53 · function

```
void UE::FieldNotification::FTraceProvider::EnumerateRecordingFieldNotifies(uint64 InObjectId,double InStartTime,double InEndTime,TFunctionRef<void (double InStartTime,double InEndTime,uint32 InDepth,const FFieldNotifyEvent &)> Callback) const
```

AST · строки 53–67

```
55 Вызывает Session.ReadAccessCheck()
57 Объявляет — const TSharedRef<FObject>* Found = ObjectIdToObject.Find(InObjectId);
58 Если (Found != nullptr)
60   Вызывает (*Found)->FieldNotifiesRecording.EnumerateEvents(InStartTime, InEndTime, [&Callback](double InNewStartTime, double InNewEndTime, uint32 InDepth, const FFieldNotifyEvent& ExistsMessage) { Callback(InNewStartTime, InNewEndTime, InDepth, ExistsMessage); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-150686"></a>

## UE::FieldNotification::FTraceProvider::EnumerateRecordingFieldNotifies::__anoncafbcf640302

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 62 · function

```
UE::FieldNotification::FTraceProvider::EnumerateRecordingFieldNotifies::__anoncafbcf640302(double InNewStartTime, double InNewEndTime, uint32 InDepth, const FFieldNotifyEvent& ExistsMessage)
```

Лямбда AST · строки 62–65

```
61 Захват лямбды — [&Callback]
63 Вызывает Callback(InNewStartTime, InNewEndTime, InDepth, ExistsMessage)
64 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-150687"></a>

## UE::FieldNotification::FTraceProvider::GetFieldNotificationId

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 69 · function

```
FFieldNotificationId UE::FieldNotification::FTraceProvider::GetFieldNotificationId(uint32 InFieldNotifyId) const
```

AST · строки 69–73

```
71 Вызывает Session.ReadAccessCheck()
72 Возвращает FFieldNotificationId(FieldNotifyIdToFieldNotifyName.FindRef(InFieldNotifyId))
```

<a id="sym-150688"></a>

## UE::FieldNotification::FTraceProvider::AppendObjectBegin

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 75 · function

```
void UE::FieldNotification::FTraceProvider::AppendObjectBegin(uint64 InObjectId,double InProfileTime)
```

AST · строки 75–87

```
77 Вызывает Session.WriteAccessCheck()
79 Если (!ObjectIdToObject.Contains(InObjectId))
81   Объявляет — TSharedRef<FObject> NewObject = MakeShared<FObject>(Session);
82   Записывает в NewObject->SelfObjectId значение InObjectId
84   Вызывает ObjectIdToObject.Add(InObjectId, NewObject)
85   Записывает в NewObject->TimelineId значение ObjectLifetimes.AppendBeginEvent(InProfileTime, NewObject)
```

<a id="sym-150689"></a>

## UE::FieldNotification::FTraceProvider::AppendObjectEnd

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 89 · function

```
void UE::FieldNotification::FTraceProvider::AppendObjectEnd(uint64 InObjectId,double InProfileTime)
```

AST · строки 89–97

```
91 Вызывает Session.WriteAccessCheck()
93 Если (TSharedRef<FObject>* Found = ObjectIdToObject.Find(InObjectId))
95   Вызывает ObjectLifetimes.EndEvent((*Found)->TimelineId, InProfileTime)
```

<a id="sym-150690"></a>

## UE::FieldNotification::FTraceProvider::AppendFieldValueChanged

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 99 · function

```
void UE::FieldNotification::FTraceProvider::AppendFieldValueChanged(uint64 InObjectId,double InProfileTime,double InRecordingTime,uint32 InFieldNotifyId)
```

AST · строки 99–127

```
101 Вызывает Session.WriteAccessCheck()
103 Объявляет — FObject* CurrentObject = nullptr;
104 Если (TSharedRef<FObject>* Found = ObjectIdToObject.Find(InObjectId))
106   Записывает в CurrentObject значение &(Found->Get())
108 Иначе
111   Объявляет — TSharedRef<FObject> NewObject = MakeShared<FObject>(Session);
112   Записывает в NewObject->SelfObjectId значение InObjectId
114   Вызывает ObjectIdToObject.Add(InObjectId, NewObject)
115   Записывает в NewObject->TimelineId значение ObjectLifetimes.AppendBeginEvent(InProfileTime, NewObject)
117   Записывает в CurrentObject значение &(NewObject.Get())
120 Если (CurrentObject)
122   Объявляет — FFieldNotifyEvent Value;
123   Записывает в Value.FieldNotifyId значение InFieldNotifyId
124   Вызывает CurrentObject->FieldNotifies.AppendEvent(InProfileTime, Value)
125   Вызывает CurrentObject->FieldNotifiesRecording.AppendEvent(InRecordingTime, Value)
```

<a id="sym-150691"></a>

## UE::FieldNotification::FTraceProvider::AppendFieldNotify

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.cpp, строка 129 · function

```
void UE::FieldNotification::FTraceProvider::AppendFieldNotify(uint32 InFieldNotifyId,FName InValue)
```

AST · строки 129–134

```
131 Вызывает Session.WriteAccessCheck()
133 Записывает в FieldNotifyIdToFieldNotifyName.FindOrAdd(InFieldNotifyId) значение InValue
```

<a id="sym-150692"></a>

## UE::FieldNotification::FTraceProvider::FObject::FObject

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.h, строка 28 · prototype

```
UE::FieldNotification::FTraceProvider::FObject::FObject(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0151.md#sym-150679)

<a id="sym-150693"></a>

## UE::FieldNotification::FTraceProvider::FTraceProvider

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.h, строка 37 · prototype

```
UE::FieldNotification::FTraceProvider::FTraceProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0151.md#sym-150680)

<a id="sym-150694"></a>

## UE::FieldNotification::FTraceProvider::EnumerateObjects

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.h, строка 39 · prototype

```
void UE::FieldNotification::FTraceProvider::EnumerateObjects(double InStartTime,double InEndTime,TFunctionRef<void (double InStartTime,double InEndTime,uint32 InDepth,const FObject &)> Callback) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150681)

<a id="sym-150695"></a>

## UE::FieldNotification::FTraceProvider::EnumerateFieldNotifies

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.h, строка 40 · prototype

```
void UE::FieldNotification::FTraceProvider::EnumerateFieldNotifies(uint64 InObjectId,double InStartTime,double InEndTime,TFunctionRef<void (double InStartTime,double InEndTime,uint32 InDepth,const FFieldNotifyEvent &)> Callback) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150683)

<a id="sym-150696"></a>

## UE::FieldNotification::FTraceProvider::EnumerateRecordingFieldNotifies

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.h, строка 41 · prototype

```
void UE::FieldNotification::FTraceProvider::EnumerateRecordingFieldNotifies(uint64 InObjectId,double InStartTime,double InEndTime,TFunctionRef<void (double InStartTime,double InEndTime,uint32 InDepth,const FFieldNotifyEvent &)> Callback) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150685)

<a id="sym-150697"></a>

## UE::FieldNotification::FTraceProvider::GetFieldNotificationId

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.h, строка 42 · prototype

```
FFieldNotificationId UE::FieldNotification::FTraceProvider::GetFieldNotificationId(uint32 InFieldNotifyId) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150687)

<a id="sym-150698"></a>

## UE::FieldNotification::FTraceProvider::HasData

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.h, строка 44 · function

```
bool UE::FieldNotification::FTraceProvider::HasData() const
```

AST · строки 44–47

```
46 Возвращает ObjectIdToObject.Num() > 0
```

<a id="sym-150699"></a>

## UE::FieldNotification::FTraceProvider::HasData

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.h, строка 49 · function

```
bool UE::FieldNotification::FTraceProvider::HasData(uint64 InObjectId) const
```

Возвращает результат ObjectIdToObject.Contains с аргументами InObjectId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ObjectIdToObject.Contains(InObjectId)
```

<a id="sym-150700"></a>

## UE::FieldNotification::FTraceProvider::AppendObjectBegin

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.h, строка 54 · prototype

```
void UE::FieldNotification::FTraceProvider::AppendObjectBegin(uint64 InObjectId,double InProfileTime)
```

[Разбор связанной реализации](symbols-0151.md#sym-150688)

<a id="sym-150701"></a>

## UE::FieldNotification::FTraceProvider::AppendObjectEnd

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.h, строка 55 · prototype

```
void UE::FieldNotification::FTraceProvider::AppendObjectEnd(uint64 InObjectId,double InProfileTime)
```

[Разбор связанной реализации](symbols-0151.md#sym-150689)

<a id="sym-150702"></a>

## UE::FieldNotification::FTraceProvider::AppendFieldValueChanged

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.h, строка 56 · prototype

```
void UE::FieldNotification::FTraceProvider::AppendFieldValueChanged(uint64 InObjectId,double InProfileTime,double InRecordingTime,uint32 InFieldNotifyId)
```

[Разбор связанной реализации](symbols-0151.md#sym-150690)

<a id="sym-150703"></a>

## UE::FieldNotification::FTraceProvider::AppendFieldNotify

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceProvider.h, строка 57 · prototype

```
void UE::FieldNotification::FTraceProvider::AppendFieldNotify(uint32 InFieldNotifyId,FName InValue)
```

[Разбор связанной реализации](symbols-0151.md#sym-150691)

<a id="sym-150704"></a>

## UE::FieldNotification::FTraceServiceModule::GetModuleInfo

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceServices.cpp, строка 13 · function

```
void UE::FieldNotification::FTraceServiceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 13–17

```
15 Записывает в OutModuleInfo.Name значение ModuleName
16 Записывает в OutModuleInfo.DisplayName значение TEXT("FieldNotification")
```

<a id="sym-150705"></a>

## UE::FieldNotification::FTraceServiceModule::OnAnalysisBegin

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceServices.cpp, строка 19 · function

```
void UE::FieldNotification::FTraceServiceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 19–25

```
21 Объявляет — TSharedPtr<FTraceProvider> TraceProvider = MakeShared<FTraceProvider>(InSession);
22 Вызывает InSession.AddProvider(FTraceProvider::ProviderName, TraceProvider)
24 Вызывает InSession.AddAnalyzer(new FTraceAnalyzer(InSession, *TraceProvider))
```

<a id="sym-150706"></a>

## UE::FieldNotification::FTraceServiceModule::GetLoggers

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceServices.cpp, строка 27 · function

```
void UE::FieldNotification::FTraceServiceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 27–30

```
29 Вызывает OutLoggers.Add(TEXT("FieldNotification"))
```

<a id="sym-150707"></a>

## UE::FieldNotification::FTraceServiceModule::GenerateReports

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceServices.cpp, строка 32 · function

```
void UE::FieldNotification::FTraceServiceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 32–35

```
33 Пустое тело функции.
```

<a id="sym-150708"></a>

## UE::FieldNotification::FTraceServiceModule::GetModuleInfo

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceServices.h, строка 17 · prototype

```
void UE::FieldNotification::FTraceServiceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0151.md#sym-150704)

Комментарий исходника

```
~ TraceServices::IModule interface
```

<a id="sym-150709"></a>

## UE::FieldNotification::FTraceServiceModule::OnAnalysisBegin

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceServices.h, строка 18 · prototype

```
void UE::FieldNotification::FTraceServiceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0151.md#sym-150705)

<a id="sym-150710"></a>

## UE::FieldNotification::FTraceServiceModule::GetLoggers

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceServices.h, строка 19 · prototype

```
void UE::FieldNotification::FTraceServiceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0151.md#sym-150706)

<a id="sym-150711"></a>

## UE::FieldNotification::FTraceServiceModule::GenerateReports

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceServices.h, строка 20 · prototype

```
void UE::FieldNotification::FTraceServiceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0151.md#sym-150707)

<a id="sym-150712"></a>

## UE::FieldNotification::FTraceServiceModule::GetCommandLineArgument

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTraceServices.h, строка 21 · function

```
const TCHAR * UE::FieldNotification::FTraceServiceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "fieldnotification". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TEXT("fieldnotification")
```

<a id="sym-150713"></a>

## UE::FieldNotification::MakeNotifyColor

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 18 · function

```
FLinearColor UE::FieldNotification::MakeNotifyColor(uint32 InSeed,bool bInLine=false)
```

AST · строки 18–24

```
20 Объявляет — FRandomStream Stream(InSeed);
21 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.0f);
22 Объявляет — const uint8 SatVal = bInLine ? 196 : 128;
23 Возвращает FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal)
```

<a id="sym-150714"></a>

## UE::FieldNotification::FFieldNotifyTrack::FFieldNotifyTrack

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 26 · function

```
UE::FieldNotification::FFieldNotifyTrack::FFieldNotifyTrack(uint64 InObjectId,uint32 InFieldNotifyId,FFieldNotificationId InFieldNotify)
```

AST · строки 26–33

```
27 Инициализирует — : ObjectId(InObjectId) , FieldNotifyId(InFieldNotifyId) , FieldNotify(InFieldNotify)
31 Записывает в EventData значение MakeShared<SEventTimelineView::FTimelineEventData>()
32 Записывает в Icon значение FSlateIcon("EditorStyle", "Sequencer.Tracks.Event", "Sequencer.Tracks.Event")
```

<a id="sym-150715"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetEventData

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 35 · function

```
TSharedPtr<SEventTimelineView::FTimelineEventData> UE::FieldNotification::FFieldNotifyTrack::GetEventData() const
```

AST · строки 35–45

```
37 Если (!EventData.IsValid())
39   Записывает в EventData значение MakeShared<SEventTimelineView::FTimelineEventData>()
42 Операция — EventUpdateRequested++
44 Возвращает EventData
```

<a id="sym-150716"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetDetailsViewInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 47 · function

```
TSharedPtr<SWidget> UE::FieldNotification::FFieldNotifyTrack::GetDetailsViewInternal()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–50

```
49 Возвращает nullptr
```

<a id="sym-150717"></a>

## UE::FieldNotification::FFieldNotifyTrack::UpdateInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 52 · function

```
bool UE::FieldNotification::FFieldNotifyTrack::UpdateInternal()
```

AST · строки 52–87

```
54 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
56 Объявляет — TRange<double> RecordingTimeRange = RewindDebugger->GetCurrentViewRange();
57 Объявляет — double StartTime = RecordingTimeRange.GetLowerBoundValue();
58 Объявляет — double EndTime = RecordingTimeRange.GetUpperBoundValue();
60 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
61 Объявляет — const FTraceProvider* Provider = AnalysisSession->ReadProvider<FTraceProvider>(FTraceProvider::ProviderName);
63 Если (Provider)
65   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFieldNotifyTrack::UpdateEventPointsInternal)
66   Записывает в EventUpdateRequested значение 0
68   Вызывает EventData->EventPoints.SetNum(0,EAllowShrinking::No)
69   Вызывает EventData->EventWindows.SetNum(0)
71   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
73   Вызывает Provider->EnumerateRecordingFieldNotifies(ObjectId, StartTime, EndTime, [Self=this](double InStartTime, double InEndTime, uint32 InDepth, const FTraceProvider::FFieldNotifyEvent& EvaluationData) { if (EvaluationData.FieldNotifyId == Self->FieldNotifyId) { Self->EventData->EventPoints.Add({ InStartTime, FText(), FText(), FLinearColor::White }); } })
82 Операция — EventUpdateRequested++
84 Объявляет — bool bChanged = false;
85 Возвращает bChanged
```

<a id="sym-150718"></a>

## UE::FieldNotification::FFieldNotifyTrack::UpdateInternal::__anon55c5b4bf0102

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 74 · function

```
UE::FieldNotification::FFieldNotifyTrack::UpdateInternal::__anon55c5b4bf0102(double InStartTime, double InEndTime, uint32 InDepth, const FTraceProvider::FFieldNotifyEvent& EvaluationData)
```

Лямбда AST · строки 74–79

```
73 Захват лямбды — [Self=this]
75 Если (EvaluationData.FieldNotifyId == Self->FieldNotifyId)
77   Вызывает Self->EventData->EventPoints.Add({ InStartTime, FText(), FText(), FLinearColor::White })
```

<a id="sym-150719"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetIconInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 89 · function

```
FSlateIcon UE::FieldNotification::FFieldNotifyTrack::GetIconInternal()
```

AST · строки 89–92

```
91 Возвращает Icon
```

<a id="sym-150720"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetNameInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 94 · function

```
FName UE::FieldNotification::FFieldNotifyTrack::GetNameInternal() const
```

Возвращает результат FieldNotify.GetFieldName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает FieldNotify.GetFieldName()
```

<a id="sym-150721"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetDisplayNameInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 99 · function

```
FText UE::FieldNotification::FFieldNotifyTrack::GetDisplayNameInternal() const
```

AST · строки 99–102

```
101 Возвращает FText::FromName(FieldNotify.GetFieldName())
```

<a id="sym-150722"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetObjectIdInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 104 · function

```
uint64 UE::FieldNotification::FFieldNotifyTrack::GetObjectIdInternal() const
```

AST · строки 104–107

```
106 Возвращает ObjectId
```

<a id="sym-150723"></a>

## UE::FieldNotification::FFieldNotifyTrack::HandleDoubleClickInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 109 · function

```
bool UE::FieldNotification::FFieldNotifyTrack::HandleDoubleClickInternal()
```

AST · строки 109–132

```
111 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
112 Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
114   Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
115   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
129   Возвращает true
131 Возвращает false
```

<a id="sym-150724"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetTimelineViewInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 134 · function

```
TSharedPtr<SWidget> UE::FieldNotification::FFieldNotifyTrack::GetTimelineViewInternal()
```

AST · строки 134–139

```
136 Возвращает SNew(SEventTimelineView) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .EventData_Raw(this, &FFieldNotifyTrack::GetEventData)
```

<a id="sym-150725"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetTimelineViewInternal::__anon55c5b4bf0202

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 137 · function

```
UE::FieldNotification::FFieldNotifyTrack::GetTimelineViewInternal::__anon55c5b4bf0202()
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — []
137 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-150726"></a>

## UE::FieldNotification::FObjectTrack::FObjectTrack

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 142 · function

```
UE::FieldNotification::FObjectTrack::FObjectTrack(uint64 InObjectId)
```

AST · строки 142–146

```
143 Инициализирует — : ObjectId(InObjectId)
145 Записывает в Icon значение FSlateIcon("EditorStyle", "Sequencer.Tracks.Event", "Sequencer.Tracks.Event")
```

<a id="sym-150727"></a>

## UE::FieldNotification::FObjectTrack::GetDetailsViewInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 148 · function

```
TSharedPtr<SWidget> UE::FieldNotification::FObjectTrack::GetDetailsViewInternal()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 148–151

```
150 Возвращает nullptr
```

<a id="sym-150728"></a>

## UE::FieldNotification::FObjectTrack::UpdateInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 153 · function

```
bool UE::FieldNotification::FObjectTrack::UpdateInternal()
```

AST · строки 153–203

```
155 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTracks::UpdateInternal)
156 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
158 Объявляет — TRange<double> RecordingTimeRange = RewindDebugger->GetCurrentViewRange();
159 Объявляет — double StartTime = RecordingTimeRange.GetLowerBoundValue();
160 Объявляет — double EndTime = RecordingTimeRange.GetUpperBoundValue();
162 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
163 Объявляет — const FTraceProvider* Provider = AnalysisSession->ReadProvider<FTraceProvider>(FTraceProvider::ProviderName);
165 Объявляет — bool bChanged = false;
167 Если (Provider)
169   Объявляет — TArray<uint32> UniqueTrackIds;
171   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
173   Вызывает Provider->EnumerateRecordingFieldNotifies(ObjectId, StartTime, EndTime, [&UniqueTrackIds](double InStartTime, double InEndTime, uint32 InDepth, const FTraceProvider::FFieldNotifyEvent& FieldNotify) { UniqueTrackIds.AddUnique(FieldNotify.FieldNotifyId); })
178   Вызывает UniqueTrackIds.StableSort()
179   Объявляет — const int32 TrackCount = UniqueTrackIds.Num();
181   Если (Children.Num() != TrackCount)
183     Записывает в bChanged значение true
186   Вызывает Children.SetNum(UniqueTrackIds.Num())
187   Цикл — for(int32 Index = 0; Index < TrackCount; ++Index)
189     Если (!Children[Index].IsValid() || !(Children[Index].Get()->GetFieldNotifyId() == UniqueTrackIds[Index]))
191       Записывает в Children[Index] значение MakeShared<FFieldNotifyTrack>(ObjectId, UniqueTrackIds[Index], Provider->GetFieldNotificationId(UniqueTrackIds[Index]))
192       Записывает в bChanged значение true
195     Если (Children[Index]->Update())
197       Записывает в bChanged значение true
202 Возвращает bChanged
```

<a id="sym-150729"></a>

## UE::FieldNotification::FObjectTrack::UpdateInternal::__anon55c5b4bf0302

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 174 · function

```
UE::FieldNotification::FObjectTrack::UpdateInternal::__anon55c5b4bf0302(double InStartTime, double InEndTime, uint32 InDepth, const FTraceProvider::FFieldNotifyEvent& FieldNotify)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [&UniqueTrackIds]
175 Вызывает UniqueTrackIds.AddUnique(FieldNotify.FieldNotifyId)
```

<a id="sym-150730"></a>

## UE::FieldNotification::FObjectTrack::GetIconInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 205 · function

```
FSlateIcon UE::FieldNotification::FObjectTrack::GetIconInternal()
```

AST · строки 205–208

```
207 Возвращает Icon
```

<a id="sym-150731"></a>

## UE::FieldNotification::FObjectTrack::GetNameInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 210 · function

```
FName UE::FieldNotification::FObjectTrack::GetNameInternal() const
```

AST · строки 210–213

```
212 Возвращает "FieldNotifications"
```

<a id="sym-150732"></a>

## UE::FieldNotification::FObjectTrack::GetDisplayNameInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 215 · function

```
FText UE::FieldNotification::FObjectTrack::GetDisplayNameInternal() const
```

Возвращает результат LOCTEXT с аргументами "ObjectTrackName", "Field Notify". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает LOCTEXT("ObjectTrackName", "Field Notify")
```

<a id="sym-150733"></a>

## UE::FieldNotification::FObjectTrack::GetObjectIdInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 220 · function

```
uint64 UE::FieldNotification::FObjectTrack::GetObjectIdInternal() const
```

AST · строки 220–223

```
222 Возвращает ObjectId
```

<a id="sym-150734"></a>

## UE::FieldNotification::FObjectTrack::GetChildrenInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 225 · function

```
TConstArrayView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> UE::FieldNotification::FObjectTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 225–228

```
227 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-150735"></a>

## UE::FieldNotification::FTracksCreator::GetTargetTypeNameInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 230 · function

```
FName UE::FieldNotification::FTracksCreator::GetTargetTypeNameInternal() const
```

AST · строки 230–233

```
232 Возвращает UObject::StaticClass()->GetFName()
```

<a id="sym-150736"></a>

## UE::FieldNotification::FTracksCreator::GetNameInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 235 · function

```
FName UE::FieldNotification::FTracksCreator::GetNameInternal() const
```

AST · строки 235–239

```
237 Объявляет — static const FName FieldNotificationName("FieldNotification");
238 Возвращает FieldNotificationName
```

<a id="sym-150737"></a>

## UE::FieldNotification::FTracksCreator::GetTrackTypesInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 241 · function

```
void UE::FieldNotification::FTracksCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 241–245

```
243 Объявляет — static const FName FieldNotificationName("FieldNotification");
244 Вызывает Types.Add({ FieldNotificationName, LOCTEXT("FieldNotification", "Field Notification") })
```

<a id="sym-150738"></a>

## UE::FieldNotification::FTracksCreator::CreateTrackInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 247 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::FieldNotification::FTracksCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 247–250

```
249 Возвращает MakeShared<FObjectTrack>(InObjectId.GetMainId())
```

<a id="sym-150739"></a>

## UE::FieldNotification::FTracksCreator::HasDebugInfoInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.cpp, строка 252 · function

```
bool UE::FieldNotification::FTracksCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 252–264

```
254 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTracks::HasDebugInfoInternal)
255 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession();
257 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
258 Объявляет — bool bHasData = false;
259 Если (const FTraceProvider* Provider = AnalysisSession->ReadProvider<FTraceProvider>(FTraceProvider::ProviderName))
261   Записывает в bHasData значение Provider->HasData(InObjectId.GetMainId())
263 Возвращает bHasData
```

<a id="sym-150740"></a>

## UE::FieldNotification::FFieldNotifyTrack::FFieldNotifyTrack

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 18 · prototype

```
UE::FieldNotification::FFieldNotifyTrack::FFieldNotifyTrack(uint64 InObjectId,uint32 InFieldNotifyId,FFieldNotificationId InFieldNotify)
```

[Разбор связанной реализации](symbols-0151.md#sym-150714)

<a id="sym-150741"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetFieldNotifyId

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 20 · function

```
uint32 UE::FieldNotification::FFieldNotifyTrack::GetFieldNotifyId() const
```

AST · строки 20–23

```
22 Возвращает FieldNotifyId
```

<a id="sym-150742"></a>

## UE::FieldNotification::FFieldNotifyTrack::UpdateInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 26 · prototype

```
bool UE::FieldNotification::FFieldNotifyTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0151.md#sym-150717)

<a id="sym-150743"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetDetailsViewInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 27 · prototype

```
TSharedPtr<SWidget> UE::FieldNotification::FFieldNotifyTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0151.md#sym-150716)

<a id="sym-150744"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetTimelineViewInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 28 · prototype

```
TSharedPtr<SWidget> UE::FieldNotification::FFieldNotifyTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0151.md#sym-150724)

<a id="sym-150745"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetIconInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 29 · prototype

```
FSlateIcon UE::FieldNotification::FFieldNotifyTrack::GetIconInternal()
```

[Разбор связанной реализации](symbols-0151.md#sym-150719)

<a id="sym-150746"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetNameInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 30 · prototype

```
FName UE::FieldNotification::FFieldNotifyTrack::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150720)

<a id="sym-150747"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetDisplayNameInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 31 · prototype

```
FText UE::FieldNotification::FFieldNotifyTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150721)

<a id="sym-150748"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetObjectIdInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 32 · prototype

```
uint64 UE::FieldNotification::FFieldNotifyTrack::GetObjectIdInternal() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150722)

<a id="sym-150749"></a>

## UE::FieldNotification::FFieldNotifyTrack::HandleDoubleClickInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 33 · prototype

```
bool UE::FieldNotification::FFieldNotifyTrack::HandleDoubleClickInternal()
```

[Разбор связанной реализации](symbols-0151.md#sym-150723)

<a id="sym-150750"></a>

## UE::FieldNotification::FFieldNotifyTrack::GetEventData

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 35 · prototype

```
TSharedPtr<SEventTimelineView::FTimelineEventData> UE::FieldNotification::FFieldNotifyTrack::GetEventData() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150715)

<a id="sym-150751"></a>

## UE::FieldNotification::FObjectTrack::FObjectTrack

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 51 · prototype

```
UE::FieldNotification::FObjectTrack::FObjectTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0151.md#sym-150726)

<a id="sym-150752"></a>

## UE::FieldNotification::FObjectTrack::UpdateInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 53 · prototype

```
bool UE::FieldNotification::FObjectTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0151.md#sym-150728)

<a id="sym-150753"></a>

## UE::FieldNotification::FObjectTrack::GetDetailsViewInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 54 · prototype

```
TSharedPtr<SWidget> UE::FieldNotification::FObjectTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0151.md#sym-150727)

<a id="sym-150754"></a>

## UE::FieldNotification::FObjectTrack::GetIconInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 56 · prototype

```
FSlateIcon UE::FieldNotification::FObjectTrack::GetIconInternal()
```

[Разбор связанной реализации](symbols-0151.md#sym-150730)

<a id="sym-150755"></a>

## UE::FieldNotification::FObjectTrack::GetNameInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 57 · prototype

```
FName UE::FieldNotification::FObjectTrack::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150731)

<a id="sym-150756"></a>

## UE::FieldNotification::FObjectTrack::GetDisplayNameInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 58 · prototype

```
FText UE::FieldNotification::FObjectTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150732)

<a id="sym-150757"></a>

## UE::FieldNotification::FObjectTrack::GetObjectIdInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 59 · prototype

```
uint64 UE::FieldNotification::FObjectTrack::GetObjectIdInternal() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150733)

<a id="sym-150758"></a>

## UE::FieldNotification::FObjectTrack::GetChildrenInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 60 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> UE::FieldNotification::FObjectTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

Реализация для этой записи пока не установлена.

<a id="sym-150759"></a>

## UE::FieldNotification::FTracksCreator::GetTargetTypeNameInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 73 · prototype

```
FName UE::FieldNotification::FTracksCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150735)

<a id="sym-150760"></a>

## UE::FieldNotification::FTracksCreator::GetNameInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 74 · prototype

```
FName UE::FieldNotification::FTracksCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150736)

<a id="sym-150761"></a>

## UE::FieldNotification::FTracksCreator::GetTrackTypesInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 75 · prototype

```
void UE::FieldNotification::FTracksCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150737)

<a id="sym-150762"></a>

## UE::FieldNotification::FTracksCreator::CreateTrackInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 76 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::FieldNotification::FTracksCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150738)

<a id="sym-150763"></a>

## UE::FieldNotification::FTracksCreator::HasDebugInfoInternal

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/Private/FieldNotificationTrack.h, строка 77 · prototype

```
bool UE::FieldNotification::FTracksCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150739)

<a id="sym-150764"></a>

## FGPUReshapeCommands::RegisterCommands

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeCommands.cpp, строка 9 · function

```
void FGPUReshapeCommands::RegisterCommands()
```

AST · строки 9–12

```
11 Вызывает UI_COMMAND(OpenApp, "Open GPU-Reshape", "Open the GPU-Reshape application for debugging/instrumentation (Alt+F12)", EUserInterfaceActionType::Button, FInputChord(EKeys::F12, EModifierKey::Alt))
```

<a id="sym-150765"></a>

## FGPUReshapeCommands::FGPUReshapeCommands

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeCommands.h, строка 15 · function

```
FGPUReshapeCommands::FGPUReshapeCommands()
```

AST · строки 15–18

```
15 Инициализирует — : TCommands(TEXT("GPUReshape"), NSLOCTEXT("Contexts", "GPUReshape", "GPUReshape Plugin"), NAME_None, FGPUReshapeStyle::Get()->GetStyleSetName())
16 Пустое тело функции.
```

<a id="sym-150766"></a>

## FGPUReshapeCommands::RegisterCommands

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeCommands.h, строка 21 · prototype

```
void FGPUReshapeCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0151.md#sym-150764)

Комментарий исходника

```
TCommands overrides
```

<a id="sym-150767"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogGPUReshape)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-150768"></a>

## FGPUReshapeModule::StartupModule

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.cpp, строка 43 · function

```
void FGPUReshapeModule::StartupModule()
```

AST · строки 43–73

```
45 Объявляет — const bool bCommandLineRequested = FParse::Param(FCommandLine::Get(), TEXT("AttachGRS")) || FParse::Param(FCommandLine::Get(), TEXT("AttachReshape")) || FParse::Param(FCommandLine::Get(), TEXT("AttachGPUReshape"));
51 Если (!GAutoAttachGPUReshape && !bCommandLineRequested)
53   Завершает вызов без значения
57 Если (!FindAndInstallLoader())
59   Завершает вызов без значения
63 Записывает в OpenAppCommand значение MakeUnique<FAutoConsoleCommand>( TEXT("GRS"), TEXT("Opens GPU Reshape"), FConsoleCommandDelegate::CreateRaw(this, &FGPUReshapeModule::OpenOrSwitchToApp) )
69 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FGPUReshapeModule::OnPostEngineInit)
71 Записывает в bBackendInitialized значение true
72 Вызывает UE_LOGF(LogGPUReshape, Log, "Initialized")
```

<a id="sym-150769"></a>

## FGPUReshapeModule::InstallLoader

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.cpp, строка 75 · function

```
bool FGPUReshapeModule::InstallLoader(void * Handle)
```

AST · строки 75–96

```
77 Объявляет — PFN_GRS_LOADER_INSTALL PFNInstall = reinterpret_cast<PFN_GRS_LOADER_INSTALL>(FPlatformProcess::GetDllExport(Handle, kPFNGRSLoaderInstallW));
78 Если (!PFNInstall)
80   Вызывает UE_LOGF(LogGPUReshape, Error, "Failed to GPA '%ls'", kPFNGRSLoaderInstallW)
81   Возвращает false
85 Объявляет — FAnsiString ProjectSymbolDir = FAnsiString(FPaths::ProjectSavedDir() / TEXT("ShaderSymbols"));
86 Объявляет — const char* ProjectSymbolDirPtr = *ProjectSymbolDir;
89 Объявляет — GRSLoaderInstallInfo info{};
90 Записывает в info.symbol.includeSubDirectories значение true
91 Записывает в info.symbol.pathCount значение 1
92 Записывает в info.symbol.paths значение &ProjectSymbolDirPtr
95 Возвращает PFNInstall(&info)
```

<a id="sym-150770"></a>

## FGPUReshapeModule::CacheLoaderReservedToken

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.cpp, строка 98 · function

```
void FGPUReshapeModule::CacheLoaderReservedToken(void * Handle)
```

AST · строки 98–117

```
100 Объявляет — PFN_GRS_LOADER_GET_RESERVED_TOKEN PFNGetReservedToken = reinterpret_cast<PFN_GRS_LOADER_GET_RESERVED_TOKEN>(FPlatformProcess::GetDllExport(Handle, kPFNGRSLoaderGetReservedTokenW));
101 Если (!PFNGetReservedToken)
103   Вызывает UE_LOGF(LogGPUReshape, Error, "Failed to GPA '%ls'", kPFNGRSLoaderGetReservedTokenW)
104   Завершает вызов без значения
108 Объявляет — uint32 tokenLength;
109 Вызывает PFNGetReservedToken(nullptr, &tokenLength)
112 Объявляет — char token[256]{};
113 Вызывает PFNGetReservedToken(token, &tokenLength)
115 Вызывает ReservedToken.Empty()
116 Вызывает ReservedToken.Append(token, tokenLength)
```

<a id="sym-150771"></a>

## FGPUReshapeModule::ShutdownModule

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.cpp, строка 119 · function

```
void FGPUReshapeModule::ShutdownModule()
```

AST · строки 119–127

```
121 Вызывает OpenAppCommand.Reset()
123 Ветка препроцессора — #if WITH_EDITOR
124   Вызывает FGPUReshapeStyle::Shutdown()
125   Вызывает FGPUReshapeCommands::Unregister()
```

<a id="sym-150772"></a>

## FGPUReshapeModule::FindAndInstallLoader

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.cpp, строка 129 · function

```
bool FGPUReshapeModule::FindAndInstallLoader()
```

AST · строки 129–180

```
131 Если (GUsingNullRHI)
133   Вызывает UE_LOGF(LogGPUReshape, Error, "Null-RHI not supported")
134   Возвращает false
138 Если (!FParse::Value(FCommandLine::Get(), TEXT("GRSPath"), GPUReshapePath))
141   Объявляет — FString Branch = "Raytracing";
142   Вызывает FParse::Value(FCommandLine::Get(), TEXT("GRSBranch"), Branch)
145   Записывает в GPUReshapePath значение FPaths::EngineDir() / TEXT("Binaries/ThirdParty/GPUReshape/Win64") / Branch
149 Объявляет — const FString GRSLoaderName = TEXT("GRS.Services.Loader.dll");
152 Объявляет — const FString GRSLoaderPath = FPaths::Combine(*GPUReshapePath, *GRSLoaderName);
153 Если (!FPaths::FileExists(GRSLoaderPath))
155   Вызывает UE_LOGF(LogGPUReshape, Error, "Loader not found: '%ls'", *GRSLoaderPath)
156   Возвращает false
160 Объявляет — void* Handle = FPlatformProcess::GetDllHandle(*GRSLoaderPath);
161 Если (!Handle)
163   Вызывает UE_LOGF(LogGPUReshape, Error, "Failed to load library")
164   Возвращает false
168 Если (!InstallLoader(Handle))
170   Вызывает UE_LOGF(LogGPUReshape, Error, "Failed to install loader")
171   Возвращает false
175 Вызывает UE_LOGF(LogGPUReshape, Display, "Installed loader: '%ls'", *GRSLoaderPath)
178 Вызывает CacheLoaderReservedToken(Handle)
179 Возвращает true
```

<a id="sym-150773"></a>

## FGPUReshapeModule::SwitchToApp

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.cpp, строка 182 · function

```
void FGPUReshapeModule::SwitchToApp()
```

AST · строки 182–203

```
185 Вызывает EnumWindows([](HWND Window, LPARAM Param) -> BOOL { FGPUReshapeModule* This = reinterpret_cast<FGPUReshapeModule*>(Param); // Is child window? DWORD RemoteProcessID = 0; DWORD RemoteThreadID = GetWindowThreadProcessId(Window, &RemoteProcessID); if (!RemoteThreadID || RemoteProcessID != This->GetAppGetProcessID()) { return true; } // Attach to avoid anti-focus stealing AttachThreadInput(GetCurrentThreadId(), RemoteThreadID, true); SetForegroundWindow(Window); AttachThreadInput(GetCurrentThreadId(), RemoteThreadID, false); return true; }, reinterpret_cast<LPARAM>(this))
```

<a id="sym-150774"></a>

## FGPUReshapeModule::SwitchToApp::__anon2fa9e0860102

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.cpp, строка 186 · function

```
BOOL FGPUReshapeModule::SwitchToApp::__anon2fa9e0860102(HWND Window, LPARAM Param)
```

Лямбда AST · строки 186–202

```
185 Захват лямбды — []
187 Объявляет — FGPUReshapeModule* This = reinterpret_cast<FGPUReshapeModule*>(Param);
190 Объявляет — DWORD RemoteProcessID = 0;
191 Объявляет — DWORD RemoteThreadID = GetWindowThreadProcessId(Window, &RemoteProcessID);
192 Если (!RemoteThreadID || RemoteProcessID != This->GetAppGetProcessID())
194   Возвращает true
198 Вызывает AttachThreadInput(GetCurrentThreadId(), RemoteThreadID, true)
199 Вызывает SetForegroundWindow(Window)
200 Вызывает AttachThreadInput(GetCurrentThreadId(), RemoteThreadID, false)
201 Возвращает true
```

<a id="sym-150775"></a>

## CreateProjectSettingJson

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.cpp, строка 205 · function

```
bool CreateProjectSettingJson(FString & OutPath)
```

AST · строки 205–243

```
207 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
210 Вызывает Object->SetStringField(TEXT("ApplicationName"), TEXT("UnrealEditor.exe"))
213 Объявляет — TSharedPtr<FJsonObject> SymbolObject = MakeShared<FJsonObject>();
215 Вызывает SymbolObject->SetArrayField(TEXT("Paths"), { MakeShared<FJsonValueString>(FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / TEXT("ShaderSymbols"))) })
220 Вызывает SymbolObject->SetBoolField(TEXT("IncludeSubDirectories"), true)
222 Вызывает Object->SetObjectField(TEXT("Symbol"), SymbolObject)
225 Объявляет — TSharedPtr<FJsonObject> SourceObject = MakeShared<FJsonObject>();
227 Вызывает SourceObject->SetArrayField(TEXT("Paths"), { MakeShared<FJsonValueString>(FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Shaders"))) })
232 Вызывает SourceObject->SetBoolField(TEXT("IncludeSubDirectories"), true)
234 Вызывает Object->SetObjectField(TEXT("Source"), SourceObject)
237 Объявляет — FString Contents;
238 Вызывает FJsonSerializer::Serialize(Object.ToSharedRef(), TJsonWriterFactory<>::Create(&Contents))
241 Записывает в OutPath значение FPaths::CreateTempFilename(FPlatformProcess::UserTempDir(), TEXT("GPUReshapeSettings-"), TEXT(".json"))
242 Возвращает FFileHelper::SaveStringToFile(Contents, *OutPath)
```

<a id="sym-150776"></a>

## FGPUReshapeModule::OpenOrSwitchToApp

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.cpp, строка 245 · function

```
void FGPUReshapeModule::OpenOrSwitchToApp()
```

AST · строки 245–312

```
247 Объявляет — FString CommandLine;
250 Если (AppProcHandle.IsValid() && FPlatformProcess::IsProcRunning(AppProcHandle))
252   Вызывает SwitchToApp()
253   Завершает вызов без значения
257 Объявляет — const FString AppPath = FPaths::Combine(*GPUReshapePath, TEXT("GPUReshape.exe"));
258 Если (!FPaths::FileExists(AppPath))
260   Вызывает UE_LOGF(LogGPUReshape, Error, "App not found: '%ls'", *AppPath)
261   Завершает вызов без значения
265 Если (FString SettingPath; CreateProjectSettingJson(SettingPath))
267   Обновляет CommandLine операцией += с "apply-setting "
268   Обновляет CommandLine операцией += с FString::Printf(TEXT("-json \"%s\" "), *SettingPath)
269   Обновляет CommandLine операцией += с " && "
273 Обновляет CommandLine операцией += с "attach "
274 Обновляет CommandLine операцией += с FString::Printf(TEXT("-pid %u "), FPlatformProcess::GetCurrentProcessId())
275 Обновляет CommandLine операцией += с FString::Printf(TEXT("-token %s "), *ReservedToken)
276 Обновляет CommandLine операцией += с FString::Printf(TEXT("-process %s "), FPlatformProcess::ExecutableName(false))
279 Объявляет — HANDLE Job = CreateJobObject(nullptr, nullptr);
280 Если (Job)
282   Объявляет — JOBOBJECT_EXTENDED_LIMIT_INFORMATION Info{};
283   Записывает в Info.BasicLimitInformation.LimitFlags значение JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
284   Если (!SetInformationJobObject(Job, JobObjectExtendedLimitInformation, &Info, sizeof(Info)))
286     Вызывает UE_LOGF(LogGPUReshape, Error, "Failed to initialize job")
289 Иначе
291   Вызывает UE_LOGF(LogGPUReshape, Error, "Failed to create job")
294 Записывает в AppProcHandle значение FPlatformProcess::CreateProc( *AppPath, *CommandLine, false, false, false, &AppProcessID, 0, nullptr, nullptr, nullptr )
308 Если (Job && !AssignProcessToJobObject(Job, AppProcHandle.Get()))
310   Вызывает UE_LOGF(LogGPUReshape, Error, "Failed to assign job")
```

<a id="sym-150777"></a>

## FGPUReshapeModule::OnPostEngineInit

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.cpp, строка 314 · function

```
void FGPUReshapeModule::OnPostEngineInit()
```

AST · строки 314–354

```
316 Ветка препроцессора — #if WITH_EDITOR
317   Если (!FSlateApplication::IsInitialized() || IsRunningCommandlet())
319     Завершает вызов без значения
323   Вызывает FGPUReshapeStyle::Initialize()
324   Вызывает FGPUReshapeCommands::Register()
326   Если (!IsRunningGame())
329     Если (FToolMenuOwnerScoped Scope(this); UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.ViewportToolbar"))
331       Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Right");
334       Объявляет — FToolMenuEntry& Entry = Section.AddMenuEntry(FGPUReshapeCommands::Get().OpenApp);
335       Записывает в Entry.ToolBarData.LabelOverride значение FText::GetEmpty()
336       Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::First
340   Если (GEditor)
342     Вызывает check(FPlayWorldCommands::GlobalPlayWorldActions.IsValid())
344     Вызывает FPlayWorldCommands::GlobalPlayWorldActions->MapAction( FGPUReshapeCommands::Get().OpenApp, FExecuteAction::CreateLambda([this] { OpenOrSwitchToApp(); }), FCanExecuteAction() )
```

<a id="sym-150778"></a>

## FGPUReshapeModule::OnPostEngineInit::__anon2fa9e0860202

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.cpp, строка 347 · function

```
FGPUReshapeModule::OnPostEngineInit::__anon2fa9e0860202
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [this]
348 Вызывает OpenOrSwitchToApp()
```

<a id="sym-150779"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGPUReshape,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-150780"></a>

## FGPUReshapeModule::OpenOrSwitchToApp

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.h, строка 15 · prototype

```
void FGPUReshapeModule::OpenOrSwitchToApp()
```

[Разбор связанной реализации](symbols-0151.md#sym-150776)

Комментарий исходника

```
Open, or switch to if present, the app
```

<a id="sym-150781"></a>

## FGPUReshapeModule::SwitchToApp

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.h, строка 18 · prototype

```
void FGPUReshapeModule::SwitchToApp()
```

[Разбор связанной реализации](symbols-0151.md#sym-150773)

Комментарий исходника

```
Switch to the already open app
```

<a id="sym-150782"></a>

## FGPUReshapeModule::GetAppGetProcessID

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.h, строка 21 · function

```
uint32 FGPUReshapeModule::GetAppGetProcessID() const
```

AST · строки 21–24

```
23 Возвращает AppProcessID
```

<a id="sym-150783"></a>

## FGPUReshapeModule::IsInitialized

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.h, строка 27 · function

```
bool FGPUReshapeModule::IsInitialized() const
```

AST · строки 27–30

```
29 Возвращает bBackendInitialized
```

<a id="sym-150784"></a>

## FGPUReshapeModule::StartupModule

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.h, строка 33 · prototype

```
void FGPUReshapeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0151.md#sym-150768)

<a id="sym-150785"></a>

## FGPUReshapeModule::ShutdownModule

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.h, строка 34 · prototype

```
void FGPUReshapeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0151.md#sym-150771)

<a id="sym-150786"></a>

## FGPUReshapeModule::FindAndInstallLoader

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.h, строка 38 · prototype

```
bool FGPUReshapeModule::FindAndInstallLoader()
```

[Разбор связанной реализации](symbols-0151.md#sym-150772)

Комментарий исходника

```
Find the appropriate loader and install it
```

<a id="sym-150787"></a>

## FGPUReshapeModule::InstallLoader

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.h, строка 41 · prototype

```
bool FGPUReshapeModule::InstallLoader(void * Handle)
```

[Разбор связанной реализации](symbols-0151.md#sym-150769)

Комментарий исходника

```
Install the loader onto the current process
```

<a id="sym-150788"></a>

## FGPUReshapeModule::CacheLoaderReservedToken

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.h, строка 44 · prototype

```
void FGPUReshapeModule::CacheLoaderReservedToken(void * Handle)
```

[Разбор связанной реализации](symbols-0151.md#sym-150770)

Комментарий исходника

```
Cache the reserved token for attaching
```

<a id="sym-150789"></a>

## FGPUReshapeModule::OnPostEngineInit

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeModule.h, строка 47 · prototype

```
void FGPUReshapeModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0151.md#sym-150777)

Комментарий исходника

```
Invoked for editor extensions
```

<a id="sym-150790"></a>

## GetAssetResourcePath

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeStyle.cpp, строка 15 · function

```
FString GetAssetResourcePath()
```

AST · строки 15–25

```
17 Объявляет — TSharedPtr<IPlugin> ThisPlugin = IPluginManager::Get().FindPlugin(TEXT("GPUReshape"));
18 Если (!ThisPlugin)
20   Вызывает UE_LOGF(LogGPUReshape, Error, "Failed to find plugin")
21   Возвращает ""
24 Возвращает ThisPlugin->GetBaseDir() / TEXT("Resources")
```

<a id="sym-150791"></a>

## GetAssetPath

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeStyle.cpp, строка 27 · function

```
FString GetAssetPath(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 27–30

```
29 Возвращает GetAssetResourcePath() / RelativePath + Extension
```

<a id="sym-150792"></a>

## FGPUReshapeStyle::Initialize

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeStyle.cpp, строка 32 · function

```
void FGPUReshapeStyle::Initialize()
```

AST · строки 32–53

```
35 Если (GPUReshapeStyleSet.IsValid())
37   Завершает вызов без значения
40 Записывает в GPUReshapeStyleSet значение MakeShareable(new FSlateStyleSet("GPUReshapeStyle"))
43 Объявляет — FString EngineResourceDir = FPaths::EnginePluginsDir() / TEXT("GPUReshape") / TEXT("Resources");
44 Вызывает GPUReshapeStyleSet->SetContentRoot(EngineResourceDir)
45 Вызывает GPUReshapeStyleSet->SetCoreContentRoot(EngineResourceDir)
48 Вызывает GPUReshapeStyleSet->Set("GPUReshape.Icon", new FSlateImageBrush(GetAssetPath("IconNoFrame", ".png"), FVector2D(40.0f, 40.0f)))
49 Вызывает GPUReshapeStyleSet->Set("GPUReshape.OpenApp", new FSlateImageBrush(GetAssetPath("IconNoFrame16", ".png"), FVector2D(16.0f, 16.0f)))
52 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*GPUReshapeStyleSet.Get())
```

<a id="sym-150793"></a>

## FGPUReshapeStyle::Shutdown

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeStyle.cpp, строка 55 · function

```
void FGPUReshapeStyle::Shutdown()
```

AST · строки 55–62

```
57 Если (GPUReshapeStyleSet.IsValid())
59   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*GPUReshapeStyleSet.Get())
60   Вызывает GPUReshapeStyleSet.Reset()
```

<a id="sym-150794"></a>

## FGPUReshapeStyle::Get

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeStyle.cpp, строка 64 · function

```
TSharedPtr<ISlateStyle> FGPUReshapeStyle::Get()
```

AST · строки 64–67

```
66 Возвращает GPUReshapeStyleSet
```

<a id="sym-150795"></a>

## FGPUReshapeStyle::Initialize

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeStyle.h, строка 13 · prototype

```
void FGPUReshapeStyle::Initialize()
```

[Разбор связанной реализации](symbols-0151.md#sym-150792)

Комментарий исходника

```
Setup
```

<a id="sym-150796"></a>

## FGPUReshapeStyle::Shutdown

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeStyle.h, строка 14 · prototype

```
void FGPUReshapeStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0151.md#sym-150793)

<a id="sym-150797"></a>

## FGPUReshapeStyle::Get

Plugins/Developer/GPUReshape/Source/GPUReshape/Private/GPUReshapeStyle.h, строка 17 · prototype

```
TSharedPtr<ISlateStyle> FGPUReshapeStyle::Get()
```

[Разбор связанной реализации](symbols-0151.md#sym-150794)

Комментарий исходника

```
Get the shared style
```

<a id="sym-150798"></a>

## FGitSourceControlCommand::FGitSourceControlCommand

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlCommand.cpp, строка 7 · function

```
FGitSourceControlCommand::FGitSourceControlCommand(const TSharedRef<class ISourceControlOperation,ESPMode::ThreadSafe> & InOperation,const TSharedRef<class IGitSourceControlWorker,ESPMode::ThreadSafe> & InWorker,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 7–21

```
8 Инициализирует — : Operation(InOperation) , Worker(InWorker) , OperationCompleteDelegate(InOperationCompleteDelegate) , bExecuteProcessed(0) , bCommandSuccessful(false) , bAutoDelete(true) , Concurrency(EConcurrency::Synchronous)
17 Вызывает check(IsInGameThread())
18 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>( "GitSourceControl" );
19 Записывает в PathToGitBinary значение GitSourceControl.AccessSettings().GetBinaryPath()
20 Записывает в PathToRepositoryRoot значение GitSourceControl.GetProvider().GetPathToRepositoryRoot()
```

<a id="sym-150799"></a>

## FGitSourceControlCommand::DoWork

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlCommand.cpp, строка 23 · function

```
bool FGitSourceControlCommand::DoWork()
```

AST · строки 23–29

```
25 Записывает в bCommandSuccessful значение Worker->Execute(*this)
26 Вызывает FPlatformAtomics::InterlockedExchange(&bExecuteProcessed, 1)
28 Возвращает bCommandSuccessful
```

<a id="sym-150800"></a>

## FGitSourceControlCommand::Abandon

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlCommand.cpp, строка 31 · function

```
void FGitSourceControlCommand::Abandon()
```

Передаёт управление FPlatformAtomics::InterlockedExchange с аргументами &bExecuteProcessed, 1. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FPlatformAtomics::InterlockedExchange(&bExecuteProcessed, 1)
```

<a id="sym-150801"></a>

## FGitSourceControlCommand::DoThreadedWork

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlCommand.cpp, строка 36 · function

```
void FGitSourceControlCommand::DoThreadedWork()
```

AST · строки 36–40

```
38 Записывает в Concurrency значение EConcurrency::Asynchronous
39 Вызывает DoWork()
```

<a id="sym-150802"></a>

## FGitSourceControlCommand::ReturnResults

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlCommand.cpp, строка 42 · function

```
ECommandResult::Type FGitSourceControlCommand::ReturnResults()
```

AST · строки 42–59

```
45 Перебор — for (FString& String : InfoMessages)
47   Вызывает Operation->AddInfoMessge(FText::FromString(String))
49 Перебор — for (FString& String : ErrorMessages)
51   Вызывает Operation->AddErrorMessge(FText::FromString(String))
55 Объявляет — ECommandResult::Type Result = bCommandSuccessful ? ECommandResult::Succeeded : ECommandResult::Failed;
56 Вызывает OperationCompleteDelegate.ExecuteIfBound(Operation, Result)
58 Возвращает Result
```

<a id="sym-150803"></a>

## FGitSourceControlCommand::FGitSourceControlCommand

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlCommand.h, строка 15 · prototype

```
FGitSourceControlCommand::FGitSourceControlCommand(const TSharedRef<class ISourceControlOperation,ESPMode::ThreadSafe> & InOperation,const TSharedRef<class IGitSourceControlWorker,ESPMode::ThreadSafe> & InWorker,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0151.md#sym-150798)

<a id="sym-150804"></a>

## FGitSourceControlCommand::DoWork

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlCommand.h, строка 21 · prototype

```
bool FGitSourceControlCommand::DoWork()
```

[Разбор связанной реализации](symbols-0151.md#sym-150799)

Комментарий исходника

```
This is where the real thread work is done. All work that is done for
this queued object should be done from within the call to this function.
```

<a id="sym-150805"></a>

## FGitSourceControlCommand::Abandon

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlCommand.h, строка 29 · prototype

```
void FGitSourceControlCommand::Abandon()
```

[Разбор связанной реализации](symbols-0151.md#sym-150800)

Комментарий исходника

```
Tells the queued work that it is being abandoned so that it can do
per object clean up as needed. This will only be called if it is being
abandoned before completion. NOTE: This requires the object to delete
itself using whatever heap it was allocated in.
```

<a id="sym-150806"></a>

## FGitSourceControlCommand::DoThreadedWork

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlCommand.h, строка 35 · prototype

```
void FGitSourceControlCommand::DoThreadedWork()
```

[Разбор связанной реализации](symbols-0151.md#sym-150801)

Комментарий исходника

```
This method is also used to tell the object to cleanup but not before
the object has finished it's work.
```

<a id="sym-150807"></a>

## FGitSourceControlCommand::ReturnResults

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlCommand.h, строка 38 · prototype

```
ECommandResult::Type FGitSourceControlCommand::ReturnResults()
```

[Разбор связанной реализации](symbols-0151.md#sym-150802)

Комментарий исходника

```
Save any results and call any registered callbacks.
```

<a id="sym-150808"></a>

## CreateWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlModule.cpp, строка 12 · function

```
TSharedRef<IGitSourceControlWorker,ESPMode::ThreadSafe> CreateWorker()
```

AST · строки 12–15

```
14 Возвращает MakeShareable( new Type() )
```

<a id="sym-150809"></a>

## FGitSourceControlModule::StartupModule

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlModule.cpp, строка 17 · function

```
void FGitSourceControlModule::StartupModule()
```

AST · строки 17–36

```
20 Вызывает GitSourceControlProvider.RegisterWorker( "Connect", FGetGitSourceControlWorker::CreateStatic( &CreateWorker<FGitConnectWorker> ) )
22 Вызывает GitSourceControlProvider.RegisterWorker( "UpdateStatus", FGetGitSourceControlWorker::CreateStatic( &CreateWorker<FGitUpdateStatusWorker> ) )
23 Вызывает GitSourceControlProvider.RegisterWorker( "MarkForAdd", FGetGitSourceControlWorker::CreateStatic( &CreateWorker<FGitMarkForAddWorker> ) )
24 Вызывает GitSourceControlProvider.RegisterWorker( "Delete", FGetGitSourceControlWorker::CreateStatic( &CreateWorker<FGitDeleteWorker> ) )
25 Вызывает GitSourceControlProvider.RegisterWorker( "Revert", FGetGitSourceControlWorker::CreateStatic( &CreateWorker<FGitRevertWorker> ) )
26 Вызывает GitSourceControlProvider.RegisterWorker( "Sync", FGetGitSourceControlWorker::CreateStatic( &CreateWorker<FGitSyncWorker> ) )
27 Вызывает GitSourceControlProvider.RegisterWorker( "CheckIn", FGetGitSourceControlWorker::CreateStatic( &CreateWorker<FGitCheckInWorker> ) )
28 Вызывает GitSourceControlProvider.RegisterWorker( "Copy", FGetGitSourceControlWorker::CreateStatic( &CreateWorker<FGitCopyWorker> ) )
29 Вызывает GitSourceControlProvider.RegisterWorker( "Resolve", FGetGitSourceControlWorker::CreateStatic( &CreateWorker<FGitResolveWorker> ) )
32 Вызывает GitSourceControlSettings.LoadSettings()
35 Вызывает IModularFeatures::Get().RegisterModularFeature( "SourceControl", &GitSourceControlProvider )
```

<a id="sym-150810"></a>

## FGitSourceControlModule::ShutdownModule

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlModule.cpp, строка 38 · function

```
void FGitSourceControlModule::ShutdownModule()
```

AST · строки 38–45

```
41 Вызывает GitSourceControlProvider.Close()
44 Вызывает IModularFeatures::Get().UnregisterModularFeature("SourceControl", &GitSourceControlProvider)
```

<a id="sym-150811"></a>

## FGitSourceControlModule::SaveSettings

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlModule.cpp, строка 47 · function

```
void FGitSourceControlModule::SaveSettings()
```

AST · строки 47–55

```
49 Если (FApp::IsUnattended() || IsRunningCommandlet())
51   Завершает вызов без значения
54 Вызывает GitSourceControlSettings.SaveSettings()
```

<a id="sym-150812"></a>

## IMPLEMENT_MODULE

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlModule.cpp, строка 57 · prototype

```
IMPLEMENT_MODULE(FGitSourceControlModule,GitSourceControl)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-150813"></a>

## FGitSourceControlModule::StartupModule

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlModule.h, строка 56 · prototype

```
void FGitSourceControlModule::StartupModule()
```

[Разбор связанной реализации](symbols-0151.md#sym-150809)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-150814"></a>

## FGitSourceControlModule::ShutdownModule

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlModule.h, строка 57 · prototype

```
void FGitSourceControlModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0151.md#sym-150810)

<a id="sym-150815"></a>

## FGitSourceControlModule::AccessSettings

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlModule.h, строка 60 · function

```
FGitSourceControlSettings & FGitSourceControlModule::AccessSettings()
```

Границы Ctags · строки 60–63

```
62 Возвращает GitSourceControlSettings
```

<a id="sym-150816"></a>

## FGitSourceControlModule::SaveSettings

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlModule.h, строка 66 · prototype

```
void FGitSourceControlModule::SaveSettings()
```

[Разбор связанной реализации](symbols-0151.md#sym-150811)

Комментарий исходника

```
Save the Git source control settings
```

<a id="sym-150817"></a>

## FGitSourceControlModule::GetProvider

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlModule.h, строка 69 · function

```
FGitSourceControlProvider & FGitSourceControlModule::GetProvider()
```

Границы Ctags · строки 69–72

```
71 Возвращает GitSourceControlProvider
```

<a id="sym-150818"></a>

## FGitConnectWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 13 · function

```
FName FGitConnectWorker::GetName() const
```

AST · строки 13–16

```
15 Возвращает "Connect"
```

<a id="sym-150819"></a>

## FGitConnectWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 18 · function

```
bool FGitConnectWorker::Execute(FGitSourceControlCommand & InCommand)
```

AST · строки 18–43

```
20 Вызывает check(InCommand.Operation->GetName() == GetName())
23 Если (0 < InCommand.PathToGitBinary.Len() && GitSourceControlUtils::CheckGitAvailability(InCommand.PathToGitBinary))
26   Объявляет — TArray<FString> ProjectDirs;
27   Вызывает ProjectDirs.Add(FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir()))
28   Вызывает ProjectDirs.Add(FPaths::ConvertRelativePathToFull(FPaths::ProjectConfigDir()))
29   Записывает в InCommand.bCommandSuccessful значение GitSourceControlUtils::RunUpdateStatus(InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, ProjectDirs, InCommand.ErrorMessages, States)
30   Если (!InCommand.bCommandSuccessful || InCommand.ErrorMessages.Num() > 0)
32     Вызывает StaticCastSharedRef<FConnect>(InCommand.Operation)->SetErrorText(LOCTEXT("NotAGitRepository", "Failed to enable Git revision control. You need to initialize the project as a Git repository first."))
33     Записывает в InCommand.bCommandSuccessful значение false
36 Иначе
38   Вызывает StaticCastSharedRef<FConnect>(InCommand.Operation)->SetErrorText(LOCTEXT("GitNotFound", "Failed to enable Git revision control. You need to install Git and specify a valid path to git executable."))
39   Записывает в InCommand.bCommandSuccessful значение false
42 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-150820"></a>

## FGitConnectWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 45 · function

```
bool FGitConnectWorker::UpdateStates() const
```

Возвращает результат GitSourceControlUtils::UpdateCachedStates с аргументами States. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает GitSourceControlUtils::UpdateCachedStates(States)
```

<a id="sym-150821"></a>

## ParseCommitResults

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 50 · function

```
FText ParseCommitResults(const TArray<FString> & InResults)
```

AST · строки 50–58

```
52 Если (InResults.Num() >= 1)
54   Объявляет — const FString& FirstLine = InResults[0];
55   Возвращает FText::Format(LOCTEXT("CommitMessage", "Commited {0}."), FText::FromString(FirstLine))
57 Возвращает LOCTEXT("CommitMessageUnknown", "Submitted revision.")
```

<a id="sym-150822"></a>

## FGitCheckInWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 60 · function

```
FName FGitCheckInWorker::GetName() const
```

AST · строки 60–63

```
62 Возвращает "CheckIn"
```

<a id="sym-150823"></a>

## FGitCheckInWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 65 · function

```
bool FGitCheckInWorker::Execute(FGitSourceControlCommand & InCommand)
```

AST · строки 65–108

```
67 Вызывает check(InCommand.Operation->GetName() == GetName())
69 Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FCheckIn>(InCommand.Operation);
72 Объявляет — FGitScopedTempFile CommitMsgFile(Operation->GetDescription());
73 Если (CommitMsgFile.GetFilename().Len() > 0)
75   Объявляет — TArray<FString> Parameters;
76   Объявляет — FString ParamCommitMsgFilename = TEXT("--file=\"");
77   Обновляет ParamCommitMsgFilename операцией += с FPaths::ConvertRelativePathToFull(CommitMsgFile.GetFilename())
78   Обновляет ParamCommitMsgFilename операцией += с TEXT("\"")
79   Вызывает Parameters.Add(ParamCommitMsgFilename)
81   Записывает в InCommand.bCommandSuccessful значение GitSourceControlUtils::RunCommit(InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, Parameters, InCommand.Files, InCommand.InfoMessages, InCommand.ErrorMessages)
82   Если (InCommand.bCommandSuccessful)
85     Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::GetModuleChecked<FGitSourceControlModule>("GitSourceControl");
86     Объявляет — FGitSourceControlProvider& Provider = GitSourceControl.GetProvider();
88     Объявляет — TArray<TSharedRef<ISourceControlState, ESPMode::ThreadSafe>> LocalStates;
89     Вызывает Provider.GetState(InCommand.Files, LocalStates, EStateCacheUsage::Use)
90     Перебор — for (const auto& State : LocalStates)
92       Если (State->IsDeleted())
94         Вызывает Provider.RemoveFileFromCache(State->GetFilename())
98     Вызывает Operation->SetSuccessMessage(ParseCommitResults(InCommand.InfoMessages))
99     Объявляет — const FString Message = (InCommand.InfoMessages.Num() > 0) ? InCommand.InfoMessages[0] : TEXT("");
100     Вызывает UE_LOGF(LogSourceControl, Log, "commit successful: %ls", *Message)
105 Вызывает GitSourceControlUtils::RunUpdateStatus(InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, InCommand.Files, InCommand.ErrorMessages, States)
107 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-150824"></a>

## FGitCheckInWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 110 · function

```
bool FGitCheckInWorker::UpdateStates() const
```

Возвращает результат GitSourceControlUtils::UpdateCachedStates с аргументами States. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает GitSourceControlUtils::UpdateCachedStates(States)
```

<a id="sym-150825"></a>

## FGitMarkForAddWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 115 · function

```
FName FGitMarkForAddWorker::GetName() const
```

AST · строки 115–118

```
117 Возвращает "MarkForAdd"
```

<a id="sym-150826"></a>

## FGitMarkForAddWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 120 · function

```
bool FGitMarkForAddWorker::Execute(FGitSourceControlCommand & InCommand)
```

AST · строки 120–130

```
122 Вызывает check(InCommand.Operation->GetName() == GetName())
124 Записывает в InCommand.bCommandSuccessful значение GitSourceControlUtils::RunCommand(TEXT("add"), InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, TArray<FString>(), InCommand.Files, InCommand.InfoMessages, InCommand.ErrorMessages)
127 Вызывает GitSourceControlUtils::RunUpdateStatus(InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, InCommand.Files, InCommand.ErrorMessages, States)
129 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-150827"></a>

## FGitMarkForAddWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 132 · function

```
bool FGitMarkForAddWorker::UpdateStates() const
```

Возвращает результат GitSourceControlUtils::UpdateCachedStates с аргументами States. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает GitSourceControlUtils::UpdateCachedStates(States)
```

<a id="sym-150828"></a>

## FGitDeleteWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 137 · function

```
FName FGitDeleteWorker::GetName() const
```

AST · строки 137–140

```
139 Возвращает "Delete"
```

<a id="sym-150829"></a>

## FGitDeleteWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 142 · function

```
bool FGitDeleteWorker::Execute(FGitSourceControlCommand & InCommand)
```

AST · строки 142–152

```
144 Вызывает check(InCommand.Operation->GetName() == GetName())
146 Записывает в InCommand.bCommandSuccessful значение GitSourceControlUtils::RunCommand(TEXT("rm"), InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, TArray<FString>(), InCommand.Files, InCommand.InfoMessages, InCommand.ErrorMessages)
149 Вызывает GitSourceControlUtils::RunUpdateStatus(InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, InCommand.Files, InCommand.ErrorMessages, States)
151 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-150830"></a>

## FGitDeleteWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 154 · function

```
bool FGitDeleteWorker::UpdateStates() const
```

Возвращает результат GitSourceControlUtils::UpdateCachedStates с аргументами States. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает GitSourceControlUtils::UpdateCachedStates(States)
```

<a id="sym-150831"></a>

## GetMissingVsExistingFiles

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 161 · function

```
void GetMissingVsExistingFiles(const TArray<FString> & InFiles,TArray<FString> & OutMissingFiles,TArray<FString> & OutAllExistingFiles,TArray<FString> & OutOtherThanAddedExistingFiles)
```

AST · строки 161–187

```
163 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::GetModuleChecked<FGitSourceControlModule>("GitSourceControl");
164 Объявляет — FGitSourceControlProvider& Provider = GitSourceControl.GetProvider();
166 Объявляет — TArray<TSharedRef<ISourceControlState, ESPMode::ThreadSafe>> LocalStates;
167 Вызывает Provider.GetState(InFiles, LocalStates, EStateCacheUsage::Use)
168 Перебор — for(const auto& State : LocalStates)
170   Если (FPaths::FileExists(State->GetFilename()))
172     Если (State->IsAdded())
174       Вызывает OutAllExistingFiles.Add(State->GetFilename())
176     Иначе
178       Вызывает OutOtherThanAddedExistingFiles.Add(State->GetFilename())
179       Вызывает OutAllExistingFiles.Add(State->GetFilename())
182   Иначе
184     Вызывает OutMissingFiles.Add(State->GetFilename())
```

<a id="sym-150832"></a>

## FGitRevertWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 189 · function

```
FName FGitRevertWorker::GetName() const
```

AST · строки 189–192

```
191 Возвращает "Revert"
```

<a id="sym-150833"></a>

## FGitRevertWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 194 · function

```
bool FGitRevertWorker::Execute(FGitSourceControlCommand & InCommand)
```

AST · строки 194–222

```
197 Объявляет — TArray<FString> MissingFiles;
198 Объявляет — TArray<FString> AllExistingFiles;
199 Объявляет — TArray<FString> OtherThanAddedExistingFiles;
200 Вызывает GetMissingVsExistingFiles(InCommand.Files, MissingFiles, AllExistingFiles, OtherThanAddedExistingFiles)
202 Если (MissingFiles.Num() > 0)
205   Записывает в InCommand.bCommandSuccessful значение GitSourceControlUtils::RunCommand(TEXT("rm"), InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, TArray<FString>(), MissingFiles, InCommand.InfoMessages, InCommand.ErrorMessages)
207 Если (AllExistingFiles.Num() > 0)
210   Записывает в InCommand.bCommandSuccessful значение GitSourceControlUtils::RunCommand(TEXT("reset"), InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, TArray<FString>(), AllExistingFiles, InCommand.InfoMessages, InCommand.ErrorMessages)
212 Если (OtherThanAddedExistingFiles.Num() > 0)
215   Записывает в InCommand.bCommandSuccessful значение GitSourceControlUtils::RunCommand(TEXT("checkout"), InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, TArray<FString>(), OtherThanAddedExistingFiles, InCommand.InfoMessages, InCommand.ErrorMessages)
219 Вызывает GitSourceControlUtils::RunUpdateStatus(InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, InCommand.Files, InCommand.ErrorMessages, States)
221 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-150834"></a>

## FGitRevertWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 224 · function

```
bool FGitRevertWorker::UpdateStates() const
```

Возвращает результат GitSourceControlUtils::UpdateCachedStates с аргументами States. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает GitSourceControlUtils::UpdateCachedStates(States)
```

<a id="sym-150835"></a>

## FGitSyncWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 229 · function

```
FName FGitSyncWorker::GetName() const
```

AST · строки 229–232

```
231 Возвращает "Sync"
```

<a id="sym-150836"></a>

## FGitSyncWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 234 · function

```
bool FGitSyncWorker::Execute(FGitSourceControlCommand & InCommand)
```

AST · строки 234–248

```
239 Объявляет — TArray<FString> Parameters;
240 Вызывает Parameters.Add(TEXT("--rebase origin HEAD"))
241 Записывает в InCommand.bCommandSuccessful значение GitSourceControlUtils::RunCommand(TEXT("pull"), InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, Parameters, TArray<FString>(), InCommand.InfoMessages, InCommand.ErrorMessages)
245 Вызывает GitSourceControlUtils::RunUpdateStatus(InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, InCommand.Files, InCommand.ErrorMessages, States)
247 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-150837"></a>

## FGitSyncWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 250 · function

```
bool FGitSyncWorker::UpdateStates() const
```

Возвращает результат GitSourceControlUtils::UpdateCachedStates с аргументами States. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает GitSourceControlUtils::UpdateCachedStates(States)
```

<a id="sym-150838"></a>

## FGitUpdateStatusWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 255 · function

```
FName FGitUpdateStatusWorker::GetName() const
```

AST · строки 255–258

```
257 Возвращает "UpdateStatus"
```

<a id="sym-150839"></a>

## FGitUpdateStatusWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 260 · function

```
bool FGitUpdateStatusWorker::Execute(FGitSourceControlCommand & InCommand)
```

AST · строки 260–303

```
262 Вызывает check(InCommand.Operation->GetName() == GetName())
264 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FUpdateStatus>(InCommand.Operation);
266 Если (InCommand.Files.Num() > 0)
268   Записывает в InCommand.bCommandSuccessful значение GitSourceControlUtils::RunUpdateStatus(InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, InCommand.Files, InCommand.ErrorMessages, States)
269   Вызывает GitSourceControlUtils::RemoveRedundantErrors(InCommand, TEXT("' is outside repository"))
271   Если (Operation->ShouldUpdateHistory())
273     Цикл — for(int32 Index = 0; Index < States.Num(); Index++)
275       Объявляет — FString& File = InCommand.Files[Index];
276       Объявляет — TGitSourceControlHistory History;
278       Если (States[Index].IsConflicted())
281         Вызывает GitSourceControlUtils::RunGetHistory(InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, File, true, InCommand.ErrorMessages, History)
284       Обновляет InCommand.bCommandSuccessful операцией &= с GitSourceControlUtils::RunGetHistory(InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, File, false, InCommand.ErrorMessages, History)
285       Вызывает Histories.Add(*File, History)
289 Иначе
292   Если (Operation->ShouldGetOpenedOnly())
294     Объявляет — TArray<FString> Files;
295     Вызывает Files.Add(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()))
296     Записывает в InCommand.bCommandSuccessful значение GitSourceControlUtils::RunUpdateStatus(InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, Files, InCommand.ErrorMessages, States)
302 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-150840"></a>

## FGitUpdateStatusWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 305 · function

```
bool FGitUpdateStatusWorker::UpdateStates() const
```

AST · строки 305–322

```
307 Объявляет — bool bUpdated = GitSourceControlUtils::UpdateCachedStates(States);
309 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>( "GitSourceControl" );
310 Объявляет — FGitSourceControlProvider& Provider = GitSourceControl.GetProvider();
313 Перебор — for(const auto& History : Histories)
315   Объявляет — TSharedRef<FGitSourceControlState, ESPMode::ThreadSafe> State = Provider.GetStateInternal(History.Key);
316   Записывает в State->History значение History.Value
317   Записывает в State->TimeStamp значение FDateTime::Now()
318   Записывает в bUpdated значение true
321 Возвращает bUpdated
```

<a id="sym-150841"></a>

## FGitCopyWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 324 · function

```
FName FGitCopyWorker::GetName() const
```

AST · строки 324–327

```
326 Возвращает "Copy"
```

<a id="sym-150842"></a>

## FGitCopyWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 329 · function

```
bool FGitCopyWorker::Execute(FGitSourceControlCommand & InCommand)
```

AST · строки 329–340

```
331 Вызывает check(InCommand.Operation->GetName() == GetName())
337 Записывает в InCommand.bCommandSuccessful значение GitSourceControlUtils::RunCommand(TEXT("add"), InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, TArray<FString>(), InCommand.Files, InCommand.InfoMessages, InCommand.ErrorMessages)
339 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-150843"></a>

## FGitCopyWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 342 · function

```
bool FGitCopyWorker::UpdateStates() const
```

Возвращает результат GitSourceControlUtils::UpdateCachedStates с аргументами OutStates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает GitSourceControlUtils::UpdateCachedStates(OutStates)
```

<a id="sym-150844"></a>

## FGitResolveWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 347 · function

```
FName FGitResolveWorker::GetName() const
```

AST · строки 347–350

```
349 Возвращает "Resolve"
```

<a id="sym-150845"></a>

## FGitResolveWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 352 · function

```
bool FGitResolveWorker::Execute(class FGitSourceControlCommand & InCommand)
```

AST · строки 352–366

```
354 Вызывает check(InCommand.Operation->GetName() == GetName())
358 Объявляет — TArray<FString> Results;
359 Записывает в InCommand.bCommandSuccessful значение GitSourceControlUtils::RunCommand(TEXT("add"), InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, TArray<FString>(), InCommand.Files, Results, InCommand.ErrorMessages)
363 Вызывает GitSourceControlUtils::RunUpdateStatus(InCommand.PathToGitBinary, InCommand.PathToRepositoryRoot, InCommand.Files, InCommand.ErrorMessages, States)
365 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-150846"></a>

## FGitResolveWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.cpp, строка 368 · function

```
bool FGitResolveWorker::UpdateStates() const
```

Возвращает результат GitSourceControlUtils::UpdateCachedStates с аргументами States. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает GitSourceControlUtils::UpdateCachedStates(States)
```

<a id="sym-150847"></a>

## FGitConnectWorker::~FGitConnectWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 13 · function

```
FGitConnectWorker::~FGitConnectWorker()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-150848"></a>

## FGitConnectWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 15 · prototype

```
FName FGitConnectWorker::GetName() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150818)

Комментарий исходника

```
IGitSourceControlWorker interface
```

<a id="sym-150849"></a>

## FGitConnectWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 16 · prototype

```
bool FGitConnectWorker::Execute(class FGitSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0151.md#sym-150819)

<a id="sym-150850"></a>

## FGitConnectWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 17 · prototype

```
bool FGitConnectWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150820)

<a id="sym-150851"></a>

## FGitCheckInWorker::~FGitCheckInWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 28 · function

```
FGitCheckInWorker::~FGitCheckInWorker()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-150852"></a>

## FGitCheckInWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 30 · prototype

```
FName FGitCheckInWorker::GetName() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150822)

Комментарий исходника

```
IGitSourceControlWorker interface
```

<a id="sym-150853"></a>

## FGitCheckInWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 31 · prototype

```
bool FGitCheckInWorker::Execute(class FGitSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0151.md#sym-150823)

<a id="sym-150854"></a>

## FGitCheckInWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 32 · prototype

```
bool FGitCheckInWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150824)

<a id="sym-150855"></a>

## FGitMarkForAddWorker::~FGitMarkForAddWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 43 · function

```
FGitMarkForAddWorker::~FGitMarkForAddWorker()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-150856"></a>

## FGitMarkForAddWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 45 · prototype

```
FName FGitMarkForAddWorker::GetName() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150825)

Комментарий исходника

```
IGitSourceControlWorker interface
```

<a id="sym-150857"></a>

## FGitMarkForAddWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 46 · prototype

```
bool FGitMarkForAddWorker::Execute(class FGitSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0151.md#sym-150826)

<a id="sym-150858"></a>

## FGitMarkForAddWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 47 · prototype

```
bool FGitMarkForAddWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150827)

<a id="sym-150859"></a>

## FGitDeleteWorker::~FGitDeleteWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 58 · function

```
FGitDeleteWorker::~FGitDeleteWorker()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-150860"></a>

## FGitDeleteWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 60 · prototype

```
FName FGitDeleteWorker::GetName() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150828)

Комментарий исходника

```
IGitSourceControlWorker interface
```

<a id="sym-150861"></a>

## FGitDeleteWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 61 · prototype

```
bool FGitDeleteWorker::Execute(class FGitSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0151.md#sym-150829)

<a id="sym-150862"></a>

## FGitDeleteWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 62 · prototype

```
bool FGitDeleteWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150830)

<a id="sym-150863"></a>

## FGitRevertWorker::~FGitRevertWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 73 · function

```
FGitRevertWorker::~FGitRevertWorker()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-150864"></a>

## FGitRevertWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 75 · prototype

```
FName FGitRevertWorker::GetName() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150832)

Комментарий исходника

```
IGitSourceControlWorker interface
```

<a id="sym-150865"></a>

## FGitRevertWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 76 · prototype

```
bool FGitRevertWorker::Execute(class FGitSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0151.md#sym-150833)

<a id="sym-150866"></a>

## FGitRevertWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 77 · prototype

```
bool FGitRevertWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150834)

<a id="sym-150867"></a>

## FGitSyncWorker::~FGitSyncWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 88 · function

```
FGitSyncWorker::~FGitSyncWorker()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-150868"></a>

## FGitSyncWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 90 · prototype

```
FName FGitSyncWorker::GetName() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150835)

Комментарий исходника

```
IGitSourceControlWorker interface
```

<a id="sym-150869"></a>

## FGitSyncWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 91 · prototype

```
bool FGitSyncWorker::Execute(class FGitSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0151.md#sym-150836)

<a id="sym-150870"></a>

## FGitSyncWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 92 · prototype

```
bool FGitSyncWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150837)

<a id="sym-150871"></a>

## FGitUpdateStatusWorker::~FGitUpdateStatusWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 103 · function

```
FGitUpdateStatusWorker::~FGitUpdateStatusWorker()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-150872"></a>

## FGitUpdateStatusWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 105 · prototype

```
FName FGitUpdateStatusWorker::GetName() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150838)

Комментарий исходника

```
IGitSourceControlWorker interface
```

<a id="sym-150873"></a>

## FGitUpdateStatusWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 106 · prototype

```
bool FGitUpdateStatusWorker::Execute(class FGitSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0151.md#sym-150839)

<a id="sym-150874"></a>

## FGitUpdateStatusWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 107 · prototype

```
bool FGitUpdateStatusWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150840)

<a id="sym-150875"></a>

## FGitCopyWorker::~FGitCopyWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 121 · function

```
FGitCopyWorker::~FGitCopyWorker()
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-150876"></a>

## FGitCopyWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 123 · prototype

```
FName FGitCopyWorker::GetName() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150841)

Комментарий исходника

```
IGitSourceControlWorker interface
```

<a id="sym-150877"></a>

## FGitCopyWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 124 · prototype

```
bool FGitCopyWorker::Execute(class FGitSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0151.md#sym-150842)

<a id="sym-150878"></a>

## FGitCopyWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 125 · prototype

```
bool FGitCopyWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150843)

<a id="sym-150879"></a>

## FGitResolveWorker::~FGitResolveWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 136 · function

```
FGitResolveWorker::~FGitResolveWorker()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-150880"></a>

## FGitResolveWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 137 · prototype

```
FName FGitResolveWorker::GetName() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150844)

<a id="sym-150881"></a>

## FGitResolveWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 138 · prototype

```
bool FGitResolveWorker::Execute(class FGitSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0151.md#sym-150845)

<a id="sym-150882"></a>

## FGitResolveWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlOperations.h, строка 139 · prototype

```
bool FGitResolveWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150846)

<a id="sym-150883"></a>

## FGitSourceControlProvider::Init

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 21 · function

```
void FGitSourceControlProvider::Init(bool bForceConnection)
```

AST · строки 21–30

```
24 Если (!bGitAvailable)
26   Вызывает CheckGitAvailability()
```

<a id="sym-150884"></a>

## FGitSourceControlProvider::CheckGitAvailability

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 32 · function

```
void FGitSourceControlProvider::CheckGitAvailability()
```

AST · строки 32–58

```
34 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
35 Объявляет — FString PathToGitBinary = GitSourceControl.AccessSettings().GetBinaryPath();
36 Если (PathToGitBinary.IsEmpty())
39   Записывает в PathToGitBinary значение GitSourceControlUtils::FindGitBinaryPath()
40   Если (!PathToGitBinary.IsEmpty())
42     Вызывает GitSourceControl.AccessSettings().SetBinaryPath(PathToGitBinary)
46 Если (!PathToGitBinary.IsEmpty())
48   Записывает в bGitAvailable значение GitSourceControlUtils::CheckGitAvailability(PathToGitBinary, &GitVersion)
49   Если (bGitAvailable)
51     Вызывает CheckRepositoryStatus(PathToGitBinary)
54 Иначе
56   Записывает в bGitAvailable значение false
```

<a id="sym-150885"></a>

## FGitSourceControlProvider::CheckRepositoryStatus

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 60 · function

```
void FGitSourceControlProvider::CheckRepositoryStatus(const FString & InPathToGitBinary)
```

AST · строки 60–85

```
63 Объявляет — const FString PathToProjectDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
64 Записывает в bGitRepositoryFound значение GitSourceControlUtils::FindRootDirectory(PathToProjectDir, PathToRepositoryRoot)
65 Если (bGitRepositoryFound)
68   Записывает в bGitRepositoryFound значение GitSourceControlUtils::GetBranchName(InPathToGitBinary, PathToRepositoryRoot, BranchName)
69   Если (bGitRepositoryFound)
71     Вызывает GitSourceControlUtils::GetRemoteUrl(InPathToGitBinary, PathToRepositoryRoot, RemoteUrl)
73   Иначе
75     Вызывает UE_LOGF(LogSourceControl, Error, "'%ls' is not a valid Git repository", *PathToRepositoryRoot)
78 Иначе
80   Вызывает UE_LOGF(LogSourceControl, Warning, "'%ls' is not part of a Git repository", *FPaths::ProjectDir())
84 Вызывает GitSourceControlUtils::GetUserConfig(InPathToGitBinary, PathToRepositoryRoot, UserName, UserEmail)
```

<a id="sym-150886"></a>

## FGitSourceControlProvider::Close

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 87 · function

```
void FGitSourceControlProvider::Close()
```

AST · строки 87–96

```
90 Вызывает StateCache.Empty()
92 Записывает в bGitAvailable значение false
93 Записывает в bGitRepositoryFound значение false
94 Вызывает UserName.Empty()
95 Вызывает UserEmail.Empty()
```

<a id="sym-150887"></a>

## FGitSourceControlProvider::GetStateInternal

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 98 · function

```
TSharedRef<FGitSourceControlState,ESPMode::ThreadSafe> FGitSourceControlProvider::GetStateInternal(const FString & Filename)
```

AST · строки 98–113

```
100 Объявляет — TSharedRef<FGitSourceControlState, ESPMode::ThreadSafe>* State = StateCache.Find(Filename);
101 Если (State != NULL)
104   Возвращает (*State)
106 Иначе
109   Объявляет — TSharedRef<FGitSourceControlState, ESPMode::ThreadSafe> NewState = MakeShareable( new FGitSourceControlState(Filename) );
110   Вызывает StateCache.Add(Filename, NewState)
111   Возвращает NewState
```

<a id="sym-150888"></a>

## FGitSourceControlProvider::GetStatusText

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 115 · function

```
FText FGitSourceControlProvider::GetStatusText() const
```

AST · строки 115–125

```
117 Объявляет — FFormatNamedArguments Args;
118 Вызывает Args.Add( TEXT("RepositoryName"), FText::FromString(PathToRepositoryRoot) )
119 Вызывает Args.Add( TEXT("RemoteUrl"), FText::FromString(RemoteUrl) )
120 Вызывает Args.Add( TEXT("BranchName"), FText::FromString(BranchName) )
121 Вызывает Args.Add( TEXT("UserName"), FText::FromString(UserName) )
122 Вызывает Args.Add( TEXT("UserEmail"), FText::FromString(UserEmail) )
124 Возвращает FText::Format( NSLOCTEXT("Status", "Provider: Git\nEnabledLabel", "Local repository: {RepositoryName}\nRemote origin: {RemoteUrl}\nBranch: {BranchName}\nUser: {UserName}\nE-mail: {UserEmail}"), Args )
```

<a id="sym-150889"></a>

## FGitSourceControlProvider::GetStatus

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 127 · function

```
TMap<ISourceControlProvider::EStatus,FString> FGitSourceControlProvider::GetStatus() const
```

AST · строки 127–138

```
129 Объявляет — TMap<EStatus, FString> Result;
130 Вызывает Result.Add(EStatus::Enabled, IsEnabled() ? TEXT("Yes") : TEXT("No") )
131 Вызывает Result.Add(EStatus::Connected, (IsEnabled() && IsAvailable()) ? TEXT("Yes") : TEXT("No") )
132 Вызывает Result.Add(EStatus::User, UserName)
133 Вызывает Result.Add(EStatus::Repository, PathToRepositoryRoot)
134 Вызывает Result.Add(EStatus::Remote, RemoteUrl)
135 Вызывает Result.Add(EStatus::Branch, BranchName)
136 Вызывает Result.Add(EStatus::Email, UserEmail)
137 Возвращает Result
```

<a id="sym-150890"></a>

## FGitSourceControlProvider::IsEnabled

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 141 · function

```
bool FGitSourceControlProvider::IsEnabled() const
```

AST · строки 141–144

```
143 Возвращает bGitRepositoryFound
```

<a id="sym-150891"></a>

## FGitSourceControlProvider::IsAvailable

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 147 · function

```
bool FGitSourceControlProvider::IsAvailable() const
```

AST · строки 147–150

```
149 Возвращает bGitRepositoryFound
```

<a id="sym-150892"></a>

## FGitSourceControlProvider::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 152 · function

```
const FName & FGitSourceControlProvider::GetName(void) const
```

Границы Ctags · строки 152–155

```
154 Возвращает ProviderName
```

<a id="sym-150893"></a>

## FGitSourceControlProvider::GetState

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 157 · function

```
ECommandResult::Type FGitSourceControlProvider::GetState(const TArray<FString> & InFiles,TArray<TSharedRef<ISourceControlState,ESPMode::ThreadSafe>> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 157–177

```
159 Если (!IsEnabled())
161   Возвращает ECommandResult::Failed
164 Объявляет — TArray<FString> AbsoluteFiles = SourceControlHelpers::AbsoluteFilenames(InFiles);
166 Если (InStateCacheUsage == EStateCacheUsage::ForceUpdate)
168   Вызывает Execute(ISourceControlOperation::Create<FUpdateStatus>(), AbsoluteFiles)
171 Перебор — for(const auto& AbsoluteFile : AbsoluteFiles)
173   Вызывает OutState.Add(GetStateInternal(*AbsoluteFile))
176 Возвращает ECommandResult::Succeeded
```

<a id="sym-150894"></a>

## FGitSourceControlProvider::GetState

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 179 · function

```
ECommandResult::Type FGitSourceControlProvider::GetState(const TArray<FSourceControlChangelistRef> & InChangelists,TArray<FSourceControlChangelistStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 179–182

```
181 Возвращает ECommandResult::Failed
```

<a id="sym-150895"></a>

## FGitSourceControlProvider::GetCachedStateByPredicate

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 184 · function

```
TArray<FSourceControlStateRef> FGitSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlStateRef &)> Predicate) const
```

AST · строки 184–196

```
186 Объявляет — TArray<FSourceControlStateRef> Result;
187 Перебор — for(const auto& CacheItem : StateCache)
189   Объявляет — FSourceControlStateRef State = CacheItem.Value;
190   Если (Predicate(State))
192     Вызывает Result.Add(State)
195 Возвращает Result
```

<a id="sym-150896"></a>

## FGitSourceControlProvider::RemoveFileFromCache

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 198 · function

```
bool FGitSourceControlProvider::RemoveFileFromCache(const FString & Filename)
```

AST · строки 198–201

```
200 Возвращает StateCache.Remove(Filename) > 0
```

<a id="sym-150897"></a>

## FGitSourceControlProvider::RegisterSourceControlStateChanged_Handle

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 203 · function

```
FDelegateHandle FGitSourceControlProvider::RegisterSourceControlStateChanged_Handle(const FSourceControlStateChanged::FDelegate & SourceControlStateChanged)
```

Возвращает результат OnSourceControlStateChanged.Add с аргументами  SourceControlStateChanged . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает OnSourceControlStateChanged.Add( SourceControlStateChanged )
```

<a id="sym-150898"></a>

## FGitSourceControlProvider::UnregisterSourceControlStateChanged_Handle

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 208 · function

```
void FGitSourceControlProvider::UnregisterSourceControlStateChanged_Handle(FDelegateHandle Handle)
```

Передаёт управление OnSourceControlStateChanged.Remove с аргументами  Handle . Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает OnSourceControlStateChanged.Remove( Handle )
```

<a id="sym-150899"></a>

## FGitSourceControlProvider::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 213 · function

```
ECommandResult::Type FGitSourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 213–255

```
215 Если (!IsEnabled() && !(InOperation->GetName() == "Connect"))
218   Вызывает InOperationCompleteDelegate.ExecuteIfBound(InOperation, ECommandResult::Failed)
219   Возвращает ECommandResult::Failed
222 Объявляет — TArray<FString> AbsoluteFiles = SourceControlHelpers::AbsoluteFilenames(InFiles);
225 Объявляет — TSharedPtr<IGitSourceControlWorker, ESPMode::ThreadSafe> Worker = CreateWorker(InOperation->GetName());
226 Если (!Worker.IsValid())
229   Объявляет — FFormatNamedArguments Arguments;
230   Вызывает Arguments.Add( TEXT("OperationName"), FText::FromName(InOperation->GetName()) )
231   Вызывает Arguments.Add( TEXT("ProviderName"), FText::FromName(GetName()) )
232   Объявляет — FText Message(FText::Format(LOCTEXT("UnsupportedOperation", "Operation '{OperationName}' not supported by revision control provider '{ProviderName}'"), Arguments));
233   Вызывает FMessageLog("SourceControl").Error(Message)
234   Вызывает InOperation->AddErrorMessge(Message)
236   Вызывает InOperationCompleteDelegate.ExecuteIfBound(InOperation, ECommandResult::Failed)
237   Возвращает ECommandResult::Failed
240 Объявляет — FGitSourceControlCommand* Command = new FGitSourceControlCommand(InOperation, Worker.ToSharedRef());
241 Записывает в Command->Files значение AbsoluteFiles
242 Записывает в Command->OperationCompleteDelegate значение InOperationCompleteDelegate
245 Если (InConcurrency == EConcurrency::Synchronous)
247   Записывает в Command->bAutoDelete значение false
248   Возвращает ExecuteSynchronousCommand(*Command, InOperation->GetInProgressString())
250 Иначе
252   Записывает в Command->bAutoDelete значение true
253   Возвращает IssueCommand(*Command)
```

<a id="sym-150900"></a>

## FGitSourceControlProvider::CanExecuteOperation

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 257 · function

```
bool FGitSourceControlProvider::CanExecuteOperation(const FSourceControlOperationRef & InOperation) const
```

AST · строки 257–260

```
259 Возвращает WorkersMap.Find(InOperation->GetName()) != nullptr
```

<a id="sym-150901"></a>

## FGitSourceControlProvider::CanCancelOperation

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 262 · function

```
bool FGitSourceControlProvider::CanCancelOperation(const FSourceControlOperationRef & InOperation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 262–265

```
264 Возвращает false
```

<a id="sym-150902"></a>

## FGitSourceControlProvider::CancelOperation

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 267 · function

```
void FGitSourceControlProvider::CancelOperation(const FSourceControlOperationRef & InOperation)
```

AST · строки 267–269

```
268 Пустое тело функции.
```

<a id="sym-150903"></a>

## FGitSourceControlProvider::UsesLocalReadOnlyState

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 271 · function

```
bool FGitSourceControlProvider::UsesLocalReadOnlyState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 271–274

```
273 Возвращает false
```

<a id="sym-150904"></a>

## FGitSourceControlProvider::UsesChangelists

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 276 · function

```
bool FGitSourceControlProvider::UsesChangelists() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 276–279

```
278 Возвращает false
```

<a id="sym-150905"></a>

## FGitSourceControlProvider::UsesUncontrolledChangelists

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 281 · function

```
bool FGitSourceControlProvider::UsesUncontrolledChangelists() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 281–284

```
283 Возвращает true
```

<a id="sym-150906"></a>

## FGitSourceControlProvider::UsesCheckout

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 286 · function

```
bool FGitSourceControlProvider::UsesCheckout() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 286–289

```
288 Возвращает false
```

<a id="sym-150907"></a>

## FGitSourceControlProvider::UsesFileRevisions

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 291 · function

```
bool FGitSourceControlProvider::UsesFileRevisions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 291–294

```
293 Возвращает false
```

<a id="sym-150908"></a>

## FGitSourceControlProvider::UsesSnapshots

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 296 · function

```
bool FGitSourceControlProvider::UsesSnapshots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 296–299

```
298 Возвращает false
```

<a id="sym-150909"></a>

## FGitSourceControlProvider::UsesSoftRevertOnDelete

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 301 · function

```
bool FGitSourceControlProvider::UsesSoftRevertOnDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 301–304

```
303 Возвращает false
```

<a id="sym-150910"></a>

## FGitSourceControlProvider::AllowsDiffAgainstDepot

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 306 · function

```
bool FGitSourceControlProvider::AllowsDiffAgainstDepot() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 306–309

```
308 Возвращает true
```

<a id="sym-150911"></a>

## FGitSourceControlProvider::HasChangesToSync

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 311 · function

```
TOptional<bool> FGitSourceControlProvider::HasChangesToSync() const
```

AST · строки 311–314

```
313 Возвращает TOptional<bool>()
```

<a id="sym-150912"></a>

## FGitSourceControlProvider::HasChangesToCheckIn

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 316 · function

```
TOptional<bool> FGitSourceControlProvider::HasChangesToCheckIn() const
```

AST · строки 316–319

```
318 Возвращает TOptional<bool>()
```

<a id="sym-150913"></a>

## FGitSourceControlProvider::CreateWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 321 · function

```
TSharedPtr<IGitSourceControlWorker,ESPMode::ThreadSafe> FGitSourceControlProvider::CreateWorker(const FName & InOperationName) const
```

AST · строки 321–330

```
323 Объявляет — const FGetGitSourceControlWorker* Operation = WorkersMap.Find(InOperationName);
324 Если (Operation != nullptr)
326   Возвращает Operation->Execute()
329 Возвращает nullptr
```

<a id="sym-150914"></a>

## FGitSourceControlProvider::RegisterWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 332 · function

```
void FGitSourceControlProvider::RegisterWorker(const FName & InName,const FGetGitSourceControlWorker & InDelegate)
```

Передаёт управление WorkersMap.Add с аргументами  InName, InDelegate . Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает WorkersMap.Add( InName, InDelegate )
```

<a id="sym-150915"></a>

## FGitSourceControlProvider::OutputCommandMessages

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 337 · function

```
void FGitSourceControlProvider::OutputCommandMessages(const FGitSourceControlCommand & InCommand) const
```

AST · строки 337–350

```
339 Объявляет — FMessageLog SourceControlLog("SourceControl");
341 Цикл — for(int32 ErrorIndex = 0; ErrorIndex < InCommand.ErrorMessages.Num(); ++ErrorIndex)
343   Вызывает SourceControlLog.Error(FText::FromString(InCommand.ErrorMessages[ErrorIndex]))
346 Цикл — for(int32 InfoIndex = 0; InfoIndex < InCommand.InfoMessages.Num(); ++InfoIndex)
348   Вызывает SourceControlLog.Info(FText::FromString(InCommand.InfoMessages[InfoIndex]))
```

<a id="sym-150916"></a>

## FGitSourceControlProvider::Tick

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 352 · function

```
void FGitSourceControlProvider::Tick()
```

AST · строки 352–388

```
354 Объявляет — bool bStatesUpdated = false;
355 Цикл — for(int32 CommandIndex = 0; CommandIndex < CommandQueue.Num(); ++CommandIndex)
357   Объявляет — FGitSourceControlCommand& Command = *CommandQueue[CommandIndex];
358   Если (Command.bExecuteProcessed)
361     Вызывает CommandQueue.RemoveAt(CommandIndex)
364     Обновляет bStatesUpdated операцией |= с Command.Worker->UpdateStates()
367     Вызывает OutputCommandMessages(Command)
369     Вызывает Command.ReturnResults()
372     Если (Command.bAutoDelete)
375       Операция — delete &Command
380     Выходит из ближайшего цикла или switch — break;
384 Если (bStatesUpdated)
386   Вызывает OnSourceControlStateChanged.Broadcast()
```

<a id="sym-150917"></a>

## FGitSourceControlProvider::GetLabels

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 390 · function

```
TArray<TSharedRef<ISourceControlLabel>> FGitSourceControlProvider::GetLabels(const FString & InMatchingSpec) const
```

AST · строки 390–395

```
392 Объявляет — TArray< TSharedRef<ISourceControlLabel> > Tags;
394 Возвращает Tags
```

<a id="sym-150918"></a>

## FGitSourceControlProvider::GetChangelists

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 397 · function

```
TArray<FSourceControlChangelistRef> FGitSourceControlProvider::GetChangelists(EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 397–400

```
399 Возвращает TArray<FSourceControlChangelistRef>()
```

<a id="sym-150919"></a>

## FGitSourceControlProvider::MakeSettingsWidget

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 403 · function

```
TSharedRef<class SWidget> FGitSourceControlProvider::MakeSettingsWidget() const
```

Возвращает результат SNew с аргументами SGitSourceControlSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает SNew(SGitSourceControlSettings)
```

<a id="sym-150920"></a>

## FGitSourceControlProvider::ExecuteSynchronousCommand

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 409 · function

```
ECommandResult::Type FGitSourceControlProvider::ExecuteSynchronousCommand(FGitSourceControlCommand & InCommand,const FText & Task)
```

AST · строки 409–452

```
411 Объявляет — ECommandResult::Type Result = ECommandResult::Failed;
415 Объявляет — FScopedSourceControlProgress Progress(Task);
418 Вызывает IssueCommand( InCommand )
421 Цикл с условием — while(!InCommand.bExecuteProcessed)
424   Вызывает Tick()
426   Вызывает Progress.Tick()
429   Вызывает FPlatformProcess::Sleep(0.01f)
433 Вызывает Tick()
435 Если (InCommand.bCommandSuccessful)
437   Записывает в Result значение ECommandResult::Succeeded
442 Вызывает check(!InCommand.bAutoDelete)
445 Если ( CommandQueue.Contains( &InCommand ) )
447   Вызывает CommandQueue.Remove( &InCommand )
449 Операция — delete &InCommand
451 Возвращает Result
```

<a id="sym-150921"></a>

## FGitSourceControlProvider::IssueCommand

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.cpp, строка 454 · function

```
ECommandResult::Type FGitSourceControlProvider::IssueCommand(FGitSourceControlCommand & InCommand)
```

AST · строки 454–473

```
456 Если (GThreadPool != nullptr)
459   Вызывает GThreadPool->AddQueuedWork(&InCommand)
460   Вызывает CommandQueue.Add(&InCommand)
461   Возвращает ECommandResult::Succeeded
463 Иначе
465   Объявляет — FText Message(LOCTEXT("NoSCCThreads", "There are no threads available to process the revision control command."));
467   Вызывает FMessageLog("SourceControl").Error(Message)
468   Записывает в InCommand.bCommandSuccessful значение false
469   Вызывает InCommand.Operation->AddErrorMessge(Message)
471   Возвращает InCommand.ReturnResults()
```

<a id="sym-150922"></a>

## FGitVersion::FGitVersion

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 23 · function

```
FGitVersion::FGitVersion()
```

AST · строки 23–30

```
24 Инициализирует — : Major(0) , Minor(0) , bHasCatFileWithFilters(false) , bHasGitLfs(false) , bHasGitLfsLocking(false)
29 Пустое тело функции.
```

<a id="sym-150923"></a>

## FGitVersion::IsGreaterOrEqualThan

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 32 · function

```
bool FGitVersion::IsGreaterOrEqualThan(int InMajor,int InMinor) const
```

AST · строки 32–35

```
34 Возвращает (Major > InMajor) || (Major == InMajor && (Minor >= InMinor))
```

<a id="sym-150924"></a>

## FGitSourceControlProvider::FGitSourceControlProvider

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 42 · function

```
FGitSourceControlProvider::FGitSourceControlProvider()
```

AST · строки 42–46

```
43 Инициализирует — : bGitAvailable(false) , bGitRepositoryFound(false)
45 Пустое тело функции.
```

<a id="sym-150925"></a>

## FGitSourceControlProvider::Init

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 49 · prototype

```
void FGitSourceControlProvider::Init(bool bForceConnection=true)
```

[Разбор связанной реализации](symbols-0151.md#sym-150883)

Комментарий исходника

```
ISourceControlProvider implementation
```

<a id="sym-150926"></a>

## FGitSourceControlProvider::Close

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 50 · prototype

```
void FGitSourceControlProvider::Close()
```

[Разбор связанной реализации](symbols-0151.md#sym-150886)

<a id="sym-150927"></a>

## FGitSourceControlProvider::GetStatusText

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 51 · prototype

```
FText FGitSourceControlProvider::GetStatusText() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150888)

<a id="sym-150928"></a>

## FGitSourceControlProvider::GetStatus

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 52 · prototype

```
TMap<EStatus,FString> FGitSourceControlProvider::GetStatus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-150929"></a>

## FGitSourceControlProvider::IsEnabled

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 53 · prototype

```
bool FGitSourceControlProvider::IsEnabled() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150890)

<a id="sym-150930"></a>

## FGitSourceControlProvider::IsAvailable

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 54 · prototype

```
bool FGitSourceControlProvider::IsAvailable() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150891)

<a id="sym-150931"></a>

## FGitSourceControlProvider::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 55 · prototype

```
const FName & FGitSourceControlProvider::GetName(void) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150892)

<a id="sym-150932"></a>

## FGitSourceControlProvider::QueryStateBranchConfig

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 56 · function

```
bool FGitSourceControlProvider::QueryStateBranchConfig(const FString & ConfigSrc,const FString & ConfigDest)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-150933"></a>

## FGitSourceControlProvider::RegisterStateBranches

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 57 · function

```
void FGitSourceControlProvider::RegisterStateBranches(const TArray<FString> & BranchNames,const FString & ContentRoot)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-150934"></a>

## FGitSourceControlProvider::GetStateBranchIndex

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 58 · function

```
int32 FGitSourceControlProvider::GetStateBranchIndex(const FString & InBranchName) const
```

AST · строки 58–58

```
58 Возвращает INDEX_NONE
```

<a id="sym-150935"></a>

## FGitSourceControlProvider::GetStateBranchAtIndex

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 59 · function

```
bool FGitSourceControlProvider::GetStateBranchAtIndex(int32 BranchIndex,FString & OutBranchName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-150936"></a>

## FGitSourceControlProvider::GetState

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 60 · prototype

```
ECommandResult::Type FGitSourceControlProvider::GetState(const TArray<FString> & InFiles,TArray<FSourceControlStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

Реализация для этой записи пока не установлена.

<a id="sym-150937"></a>

## FGitSourceControlProvider::GetState

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 61 · prototype

```
ECommandResult::Type FGitSourceControlProvider::GetState(const TArray<FSourceControlChangelistRef> & InChangelists,TArray<FSourceControlChangelistStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0151.md#sym-150894)

<a id="sym-150938"></a>

## FGitSourceControlProvider::GetCachedStateByPredicate

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 62 · prototype

```
TArray<FSourceControlStateRef> FGitSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlStateRef &)> Predicate) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150895)

<a id="sym-150939"></a>

## FGitSourceControlProvider::RegisterSourceControlStateChanged_Handle

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 63 · prototype

```
FDelegateHandle FGitSourceControlProvider::RegisterSourceControlStateChanged_Handle(const FSourceControlStateChanged::FDelegate & SourceControlStateChanged)
```

[Разбор связанной реализации](symbols-0151.md#sym-150897)

<a id="sym-150940"></a>

## FGitSourceControlProvider::UnregisterSourceControlStateChanged_Handle

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 64 · prototype

```
void FGitSourceControlProvider::UnregisterSourceControlStateChanged_Handle(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0151.md#sym-150898)

<a id="sym-150941"></a>

## FGitSourceControlProvider::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 65 · prototype

```
ECommandResult::Type FGitSourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0151.md#sym-150899)

<a id="sym-150942"></a>

## FGitSourceControlProvider::CanExecuteOperation

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 66 · prototype

```
bool FGitSourceControlProvider::CanExecuteOperation(const FSourceControlOperationRef & InOperation) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150900)

<a id="sym-150943"></a>

## FGitSourceControlProvider::CanCancelOperation

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 67 · prototype

```
bool FGitSourceControlProvider::CanCancelOperation(const FSourceControlOperationRef & InOperation) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150901)

<a id="sym-150944"></a>

## FGitSourceControlProvider::CancelOperation

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 68 · prototype

```
void FGitSourceControlProvider::CancelOperation(const FSourceControlOperationRef & InOperation)
```

[Разбор связанной реализации](symbols-0151.md#sym-150902)

<a id="sym-150945"></a>

## FGitSourceControlProvider::UsesLocalReadOnlyState

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 69 · prototype

```
bool FGitSourceControlProvider::UsesLocalReadOnlyState() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150903)

<a id="sym-150946"></a>

## FGitSourceControlProvider::UsesChangelists

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 70 · prototype

```
bool FGitSourceControlProvider::UsesChangelists() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150904)

<a id="sym-150947"></a>

## FGitSourceControlProvider::UsesUncontrolledChangelists

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 71 · prototype

```
bool FGitSourceControlProvider::UsesUncontrolledChangelists() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150905)

<a id="sym-150948"></a>

## FGitSourceControlProvider::UsesCheckout

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 72 · prototype

```
bool FGitSourceControlProvider::UsesCheckout() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150906)

<a id="sym-150949"></a>

## FGitSourceControlProvider::UsesFileRevisions

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 73 · prototype

```
bool FGitSourceControlProvider::UsesFileRevisions() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150907)

<a id="sym-150950"></a>

## FGitSourceControlProvider::UsesSnapshots

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 74 · prototype

```
bool FGitSourceControlProvider::UsesSnapshots() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150908)

<a id="sym-150951"></a>

## FGitSourceControlProvider::UsesSoftRevertOnDelete

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 75 · prototype

```
bool FGitSourceControlProvider::UsesSoftRevertOnDelete() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150909)

<a id="sym-150952"></a>

## FGitSourceControlProvider::AllowsDiffAgainstDepot

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 76 · prototype

```
bool FGitSourceControlProvider::AllowsDiffAgainstDepot() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150910)

<a id="sym-150953"></a>

## FGitSourceControlProvider::HasChangesToSync

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 77 · prototype

```
TOptional<bool> FGitSourceControlProvider::HasChangesToSync() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150911)

<a id="sym-150954"></a>

## FGitSourceControlProvider::HasChangesToCheckIn

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 78 · prototype

```
TOptional<bool> FGitSourceControlProvider::HasChangesToCheckIn() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150912)

<a id="sym-150955"></a>

## FGitSourceControlProvider::Tick

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 79 · prototype

```
void FGitSourceControlProvider::Tick()
```

[Разбор связанной реализации](symbols-0151.md#sym-150916)

<a id="sym-150956"></a>

## FGitSourceControlProvider::GetLabels

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 80 · prototype

```
TArray<TSharedRef<class ISourceControlLabel>> FGitSourceControlProvider::GetLabels(const FString & InMatchingSpec) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150917)

<a id="sym-150957"></a>

## FGitSourceControlProvider::GetChangelists

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 81 · prototype

```
TArray<FSourceControlChangelistRef> FGitSourceControlProvider::GetChangelists(EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0151.md#sym-150918)

<a id="sym-150958"></a>

## FGitSourceControlProvider::MakeSettingsWidget

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 83 · prototype

```
TSharedRef<class SWidget> FGitSourceControlProvider::MakeSettingsWidget() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150919)

<a id="sym-150959"></a>

## FGitSourceControlProvider::CheckGitAvailability

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 91 · prototype

```
void FGitSourceControlProvider::CheckGitAvailability()
```

[Разбор связанной реализации](symbols-0151.md#sym-150884)

Комментарий исходника

```
Check configuration, else standard paths, and run a Git "version" command to check the availability of the binary.
```

<a id="sym-150960"></a>

## FGitSourceControlProvider::CheckRepositoryStatus

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 96 · prototype

```
void FGitSourceControlProvider::CheckRepositoryStatus(const FString & InPathToGitBinary)
```

[Разбор связанной реализации](symbols-0151.md#sym-150885)

Комментарий исходника

```
Find the .git/ repository and check it's status.
```

<a id="sym-150961"></a>

## FGitSourceControlProvider::IsGitAvailable

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 99 · function

```
bool FGitSourceControlProvider::IsGitAvailable() const
```

AST · строки 99–102

```
101 Возвращает bGitAvailable
```

<a id="sym-150962"></a>

## FGitSourceControlProvider::GetGitVersion

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 105 · function

```
const FGitVersion & FGitSourceControlProvider::GetGitVersion()
```

Границы Ctags · строки 105–108

```
107 Возвращает GitVersion
```

<a id="sym-150963"></a>

## FGitSourceControlProvider::GetPathToRepositoryRoot

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 111 · function

```
const FString & FGitSourceControlProvider::GetPathToRepositoryRoot() const
```

Границы Ctags · строки 111–114

```
113 Возвращает PathToRepositoryRoot
```

<a id="sym-150964"></a>

## FGitSourceControlProvider::GetUserName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 117 · function

```
const FString & FGitSourceControlProvider::GetUserName() const
```

Границы Ctags · строки 117–120

```
119 Возвращает UserName
```

<a id="sym-150965"></a>

## FGitSourceControlProvider::GetUserEmail

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 123 · function

```
const FString & FGitSourceControlProvider::GetUserEmail() const
```

Границы Ctags · строки 123–126

```
125 Возвращает UserEmail
```

<a id="sym-150966"></a>

## FGitSourceControlProvider::GetRemoteUrl

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 129 · function

```
const FString & FGitSourceControlProvider::GetRemoteUrl() const
```

Границы Ctags · строки 129–132

```
131 Возвращает RemoteUrl
```

<a id="sym-150967"></a>

## FGitSourceControlProvider::GetStateInternal

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 135 · prototype

```
TSharedRef<FGitSourceControlState,ESPMode::ThreadSafe> FGitSourceControlProvider::GetStateInternal(const FString & Filename)
```

[Разбор связанной реализации](symbols-0151.md#sym-150887)

Комментарий исходника

```
Helper function used to update state cache
```

<a id="sym-150968"></a>

## FGitSourceControlProvider::RegisterWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 141 · prototype

```
void FGitSourceControlProvider::RegisterWorker(const FName & InName,const FGetGitSourceControlWorker & InDelegate)
```

[Разбор связанной реализации](symbols-0151.md#sym-150914)

Комментарий исходника

```
Register a worker with the provider.
This is used internally so the provider can maintain a map of all available operations.
```

<a id="sym-150969"></a>

## FGitSourceControlProvider::RemoveFileFromCache

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 144 · prototype

```
bool FGitSourceControlProvider::RemoveFileFromCache(const FString & Filename)
```

[Разбор связанной реализации](symbols-0151.md#sym-150896)

Комментарий исходника

```
Remove a named file from the state cache
```

<a id="sym-150970"></a>

## FGitSourceControlProvider::CreateWorker

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 155 · prototype

```
TSharedPtr<class IGitSourceControlWorker,ESPMode::ThreadSafe> FGitSourceControlProvider::CreateWorker(const FName & InOperationName) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150913)

Комментарий исходника

```
Helper function for Execute()
```

<a id="sym-150971"></a>

## FGitSourceControlProvider::ExecuteSynchronousCommand

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 158 · prototype

```
ECommandResult::Type FGitSourceControlProvider::ExecuteSynchronousCommand(class FGitSourceControlCommand & InCommand,const FText & Task)
```

[Разбор связанной реализации](symbols-0151.md#sym-150920)

Комментарий исходника

```
Helper function for running command synchronously.
```

<a id="sym-150972"></a>

## FGitSourceControlProvider::IssueCommand

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 160 · prototype

```
ECommandResult::Type FGitSourceControlProvider::IssueCommand(class FGitSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0151.md#sym-150921)

Комментарий исходника

```
Issue a command asynchronously if possible.
```

<a id="sym-150973"></a>

## FGitSourceControlProvider::OutputCommandMessages

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlProvider.h, строка 163 · prototype

```
void FGitSourceControlProvider::OutputCommandMessages(const class FGitSourceControlCommand & InCommand) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150915)

Комментарий исходника

```
Output any messages this command holds
```

<a id="sym-150974"></a>

## FGitSourceControlRevision::Get

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 13 · function

```
bool FGitSourceControlRevision::Get(FString & InOutFilename,EConcurrency::Type InConcurrency) const
```

AST · строки 13–47

```
15 Если (InConcurrency != EConcurrency::Synchronous)
17   Вызывает UE_LOGF(LogSourceControl, Warning, "Only EConcurrency::Synchronous is tested/supported for this operation.")
20 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
21 Объявляет — const FString PathToGitBinary = GitSourceControl.AccessSettings().GetBinaryPath();
22 Объявляет — const FString PathToRepositoryRoot = GitSourceControl.GetProvider().GetPathToRepositoryRoot();
25 Если (InOutFilename.Len() == 0)
28   Вызывает IFileManager::Get().MakeDirectory(*FPaths::DiffDir(), true)
30   Объявляет — const FString TempFileName = FString::Printf(TEXT("%stemp-%s-%s"), *FPaths::DiffDir(), *CommitId, *FPaths::GetCleanFilename(Filename));
31   Записывает в InOutFilename значение FPaths::ConvertRelativePathToFull(TempFileName)
35 Объявляет — const FString Parameter = FString::Printf(TEXT("%s:%s"), *CommitId, *Filename);
37 Объявляет — bool bCommandSuccessful;
38 Если (FPaths::FileExists(InOutFilename))
40   Записывает в bCommandSuccessful значение true
42 Иначе
44   Записывает в bCommandSuccessful значение GitSourceControlUtils::RunDumpToFile(PathToGitBinary, PathToRepositoryRoot, Parameter, InOutFilename)
46 Возвращает bCommandSuccessful
```

<a id="sym-150975"></a>

## FGitSourceControlRevision::GetAnnotated

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 49 · function

```
bool FGitSourceControlRevision::GetAnnotated(TArray<FAnnotationLine> & OutLines) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–52

```
51 Возвращает false
```

<a id="sym-150976"></a>

## FGitSourceControlRevision::GetAnnotated

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 54 · function

```
bool FGitSourceControlRevision::GetAnnotated(FString & InOutFilename) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-150977"></a>

## FGitSourceControlRevision::GetFilename

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 59 · function

```
const FString & FGitSourceControlRevision::GetFilename() const
```

Границы Ctags · строки 59–62

```
61 Возвращает Filename
```

<a id="sym-150978"></a>

## FGitSourceControlRevision::GetRevisionNumber

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 64 · function

```
int32 FGitSourceControlRevision::GetRevisionNumber() const
```

AST · строки 64–67

```
66 Возвращает RevisionNumber
```

<a id="sym-150979"></a>

## FGitSourceControlRevision::GetRevision

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 69 · function

```
const FString & FGitSourceControlRevision::GetRevision() const
```

Границы Ctags · строки 69–72

```
71 Возвращает ShortCommitId
```

<a id="sym-150980"></a>

## FGitSourceControlRevision::GetDescription

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 74 · function

```
const FString & FGitSourceControlRevision::GetDescription() const
```

Границы Ctags · строки 74–77

```
76 Возвращает Description
```

<a id="sym-150981"></a>

## FGitSourceControlRevision::GetUserName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 79 · function

```
const FString & FGitSourceControlRevision::GetUserName() const
```

Границы Ctags · строки 79–82

```
81 Возвращает UserName
```

<a id="sym-150982"></a>

## FGitSourceControlRevision::GetClientSpec

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 84 · function

```
const FString & FGitSourceControlRevision::GetClientSpec() const
```

Границы Ctags · строки 84–88

```
86 Объявляет — static FString EmptyString(TEXT(""));
87 Возвращает EmptyString
```

<a id="sym-150983"></a>

## FGitSourceControlRevision::GetAction

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 90 · function

```
const FString & FGitSourceControlRevision::GetAction() const
```

Границы Ctags · строки 90–93

```
92 Возвращает Action
```

<a id="sym-150984"></a>

## FGitSourceControlRevision::GetBranchSource

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 95 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FGitSourceControlRevision::GetBranchSource() const
```

AST · строки 95–99

```
98 Возвращает BranchSource
```

<a id="sym-150985"></a>

## FGitSourceControlRevision::GetDate

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 101 · function

```
const FDateTime & FGitSourceControlRevision::GetDate() const
```

Границы Ctags · строки 101–104

```
103 Возвращает Date
```

<a id="sym-150986"></a>

## FGitSourceControlRevision::GetCheckInIdentifier

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 106 · function

```
int32 FGitSourceControlRevision::GetCheckInIdentifier() const
```

AST · строки 106–109

```
108 Возвращает CommitIdNumber
```

<a id="sym-150987"></a>

## FGitSourceControlRevision::GetFileSize

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.cpp, строка 111 · function

```
int32 FGitSourceControlRevision::GetFileSize() const
```

AST · строки 111–114

```
113 Возвращает FileSize
```

<a id="sym-150988"></a>

## FGitSourceControlRevision::FGitSourceControlRevision

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 12 · function

```
FGitSourceControlRevision::FGitSourceControlRevision()
```

AST · строки 12–15

```
13 Инициализирует — : RevisionNumber(0)
14 Пустое тело функции.
```

<a id="sym-150989"></a>

## FGitSourceControlRevision::Get

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 18 · prototype

```
bool FGitSourceControlRevision::Get(FString & InOutFilename,EConcurrency::Type InConcurrency=EConcurrency::Synchronous) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150974)

Комментарий исходника

```
ISourceControlRevision interface
```

<a id="sym-150990"></a>

## FGitSourceControlRevision::GetAnnotated

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 19 · prototype

```
bool FGitSourceControlRevision::GetAnnotated(TArray<FAnnotationLine> & OutLines) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150975)

<a id="sym-150991"></a>

## FGitSourceControlRevision::GetAnnotated

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 20 · prototype

```
bool FGitSourceControlRevision::GetAnnotated(FString & InOutFilename) const
```

[Разбор связанной реализации](symbols-0151.md#sym-150976)

<a id="sym-150992"></a>

## FGitSourceControlRevision::GetFilename

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 21 · prototype

```
const FString & FGitSourceControlRevision::GetFilename() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150977)

<a id="sym-150993"></a>

## FGitSourceControlRevision::GetRevisionNumber

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 22 · prototype

```
int32 FGitSourceControlRevision::GetRevisionNumber() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150978)

<a id="sym-150994"></a>

## FGitSourceControlRevision::GetRevision

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 23 · prototype

```
const FString & FGitSourceControlRevision::GetRevision() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150979)

<a id="sym-150995"></a>

## FGitSourceControlRevision::GetDescription

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 24 · prototype

```
const FString & FGitSourceControlRevision::GetDescription() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150980)

<a id="sym-150996"></a>

## FGitSourceControlRevision::GetUserName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 25 · prototype

```
const FString & FGitSourceControlRevision::GetUserName() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150981)

<a id="sym-150997"></a>

## FGitSourceControlRevision::GetClientSpec

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 26 · prototype

```
const FString & FGitSourceControlRevision::GetClientSpec() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150982)

<a id="sym-150998"></a>

## FGitSourceControlRevision::GetAction

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 27 · prototype

```
const FString & FGitSourceControlRevision::GetAction() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150983)

<a id="sym-150999"></a>

## FGitSourceControlRevision::GetBranchSource

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 28 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FGitSourceControlRevision::GetBranchSource() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150984)

<a id="sym-151000"></a>

## FGitSourceControlRevision::GetDate

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 29 · prototype

```
const FDateTime & FGitSourceControlRevision::GetDate() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150985)

