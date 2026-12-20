# Записи 139001–140000

[По модулям](README.md) · [Предыдущий том](symbols-0139.md) · [Следующий том](symbols-0141.md)

<a id="sym-139001"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::GenerateColumnWidget::__anone62ddbe90202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/MultiStreamColumns_AssignProperties.cpp, строка 94 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::GenerateColumnWidget::__anone62ddbe90202()
```

Лямбда AST · строки 94–99

```
93 Захват лямбды — [this]
95 Если (const TSharedPtr<IMultiReplicationStreamEditor> Editor = MultiStreamEditor.Get())
97   Вызывает Editor->GetEditorBase().RequestPropertyColumnResort(AssignPropertyColumnId)
```

<a id="sym-139002"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::PopulateSearchString

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/MultiStreamColumns_AssignProperties.cpp, строка 102 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::PopulateSearchString(const FPropertyTreeRowContext & InItem,TArray<FString> & InOutSearchStrings) const
```

AST · строки 102–113

```
104 Вызывает AssignPropertyColumnUtils::ForEachClientAssignedToProperty( InItem.RowData.GetContextObjects(), InItem.RowData.GetProperty(), ClientView, *MultiStreamEditor.Get(), [this, &InOutSearchStrings](const FGuid& ClientId) { InOutSearchStrings.Add(GetClientDisplayString(ClientView, ClientId)); })
```

<a id="sym-139003"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::PopulateSearchString::__anone62ddbe90302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/MultiStreamColumns_AssignProperties.cpp, строка 110 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::PopulateSearchString::__anone62ddbe90302(const FGuid& ClientId)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this, &InOutSearchStrings]
111 Вызывает InOutSearchStrings.Add(GetClientDisplayString(ClientView, ClientId))
```

<a id="sym-139004"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::CanBeSorted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/MultiStreamColumns_AssignProperties.cpp, строка 115 · function

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::CanBeSorted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-139005"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::IsLessThan

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/MultiStreamColumns_AssignProperties.cpp, строка 116 · function

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::FPropertyColumn_AssignPropertyColumn::IsLessThan(const FPropertyTreeRowContext & Left,const FPropertyTreeRowContext & Right) const
```

AST · строки 116–131

```
118 Объявляет — const TOptional<FString> LeftClientDisplayString = SAssignPropertyComboBox::GetDisplayString( Model, ClientView, Left.RowData.GetProperty(), Left.RowData.GetContextObjects() );
121 Объявляет — const TOptional<FString> RightClientDisplayString = SAssignPropertyComboBox::GetDisplayString( Model, ClientView, Right.RowData.GetProperty(), Right.RowData.GetContextObjects() );
125 Если (LeftClientDisplayString && RightClientDisplayString)
127   Возвращает *LeftClientDisplayString < *RightClientDisplayString
130 Возвращает LeftClientDisplayString.IsSet() && !RightClientDisplayString.IsSet()
```

<a id="sym-139006"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::__anone62ddbe90402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/MultiStreamColumns_AssignProperties.cpp, строка 148 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn::__anone62ddbe90402()
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [MultiStreamEditor = MoveTemp(InMultiStreamEditor), &InClientView, &InViewOptions]
149 Возвращает MakeShared<FPropertyColumn_AssignPropertyColumn>(MultiStreamEditor, InClientView, InViewOptions)
```

<a id="sym-139007"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyComboBox::GetDisplayedClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 28 · function

```
TArray<FGuid> UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyComboBox::GetDisplayedClients(const FAssignPropertyModel & Model,const FConcertPropertyChain & DisplayedProperty,const TArray<TSoftObjectPtr<>> & EditedObjects)
```

AST · строки 28–39

```
34 Объявляет — TArray<FGuid> Clients;
35 Вызывает Model.ForEachAssignedClient(DisplayedProperty, EditedObjects, [&Clients](const FGuid& ClientId){ Clients.AddUnique(ClientId); return EBreakBehavior::Continue; } )
38 Возвращает Clients
```

<a id="sym-139008"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyComboBox::GetDisplayedClients::__anona53527360102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 36 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyComboBox::GetDisplayedClients::__anona53527360102(const FGuid& ClientId)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [&Clients]
36 Вызывает Clients.AddUnique(ClientId)
36 Возвращает EBreakBehavior::Continue
```

<a id="sym-139009"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 42 · function

```
TOptional<FString> UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetDisplayString(const FAssignPropertyModel & Model,const FUnifiedClientView & ClientView,const FConcertPropertyChain & DisplayedProperty,const TArray<TSoftObjectPtr<>> & EditedObjects)
```

AST · строки 42–64

```
48 Операция — using SWidgetType = ConcertSharedSlate::SHorizontalClientList;
49 Объявляет — const TArray<FGuid> Clients = AssignPropertyComboBox::GetDisplayedClients(Model, DisplayedProperty, EditedObjects);
51 Объявляет — const ConcertSharedSlate::FGetClientParenthesesContent GetParenthesesContent = MakeLocalAndOfflineParenthesesContentGetter(ClientView);
53 Объявляет — const auto SortPredicate = [&GetParenthesesContent](const FConcertSessionClientInfo& Left, const FConcertSessionClientInfo& Right) { return ConcertSharedSlate::SortLocalClientParenthesesFirstThenThenAlphabetical(Left, Right, GetParenthesesContent); };
58 Возвращает SWidgetType::GetDisplayString( Clients, MakeOnlineThenOfflineClientInfoGetter(ClientView), ConcertSharedSlate::FClientSortPredicate::CreateLambda(SortPredicate), GetParenthesesContent )
```

<a id="sym-139010"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetDisplayString::__anona53527360202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 54 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetDisplayString::__anona53527360202(const FConcertSessionClientInfo& Left, const FConcertSessionClientInfo& Right)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [&GetParenthesesContent]
55 Возвращает ConcertSharedSlate::SortLocalClientParenthesesFirstThenThenAlphabetical(Left, Right, GetParenthesesContent)
```

<a id="sym-139011"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 66 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::Construct(const FArguments & InArgs,FAssignPropertyModel & InModel,FUnifiedClientView & InClientView)
```

AST · строки 66–101

```
72 Записывает в Model значение &InModel
73 Записывает в ClientView значение &InClientView
75 Записывает в Property значение InArgs._DisplayedProperty
76 Записывает в EditedObjects значение InArgs._EditedObjects
77 Записывает в HighlightText значение InArgs._HighlightText
78 Вызывает check(!EditedObjects.IsEmpty())
80 Записывает в OnOptionClickedDelegate значение InArgs._OnPropertyAssignmentChanged
82 Операция — ChildSlot [ SNew(SComboButton) .HasDownArrow(true) .ButtonContent() [ SAssignNew(ClientListWidget, ConcertSharedSlate::SHorizontalClientList) .GetClientParenthesesContent(MakeLocalAndOfflineParenthesesContentGetter(InClientView)) .GetClientInfo(MakeOnlineThenOfflineClientInfoGetter(InClientView)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .HighlightText_Lambda([this](){ return HighlightText ? *HighlightText : FText::GetEmpty(); }) .EmptyListSlot() [ SNew(SNoClients) ] ] .OnGetMenuContent(this, &SAssignPropertyComboBox::GetMenuContent) .ToolTipText_Raw(this, &SAssignPropertyComboBox::GetComboBoxToolTipText) ]
99 Вызывает Model->OnOwnershipChanged().AddSP(this, &SAssignPropertyComboBox::RefreshContentBoxContent)
100 Вызывает RefreshContentBoxContent()
```

<a id="sym-139012"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::Construct::__anona53527360302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 92 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::Construct::__anona53527360302()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Возвращает HighlightText ? *HighlightText : FText::GetEmpty()
```

<a id="sym-139013"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::RefreshContentBoxContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 103 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::RefreshContentBoxContent() const
```

AST · строки 103–108

```
105 Вызывает ClientListWidget->RefreshList( AssignPropertyComboBox::GetDisplayedClients(*Model, Property, EditedObjects) )
```

<a id="sym-139014"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 110 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent()
```

AST · строки 110–172

```
112 Объявляет — using namespace ConcertSharedSlate;
114 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
115 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Clear.Label", "Clear"), LOCTEXT("Clear.Tooltip", "Stop this property from being replicated"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAssignPropertyComboBox::OnClickClear), FCanExecuteAction::CreateSP(this, &SAssignPropertyComboBox::CanClickClear) ), NAME_None, EUserInterfaceActionType::Button )
127 Объявляет — const auto MakeWidget = [this](const FGuid& EndpointId) -> TSharedRef<SWidget> { return SNew(SClientName) .ClientInfo_Lambda([this, EndpointId]{ return ClientView->GetClientInfoByEndpoint(EndpointId); }) .ParenthesisContent_Lambda([this, EndpointId]{ return GetParenthesesContent(*ClientView, EndpointId); }) .HighlightText_Lambda([this](){ return HighlightText ? *HighlightText : FText::GetEmpty(); }) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")); };
136 Вызывает MenuBuilder.BeginSection(TEXT("AssignTo"), LOCTEXT("AssignTo", "Assign to online client"))
137 Перебор — for (const FGuid& EndpointId : GetSortedOnlineClients(*ClientView))
139   Объявляет — TAttribute<FText> Tooltip = TAttribute<FText>::CreateLambda([this, EndpointId]() { FText Reason; const bool bCanClick = CanClickOptionWithReason(EndpointId, &Reason); if (!bCanClick) { return Reason; } switch (GetOptionCheckState(EndpointId)) { case ECheckBoxState::Unchecked: return LOCTEXT("Action.Unchecked", "Assign property to client and remove it from all others."); case ECheckBoxState::Undetermined: return LOCTEXT("Action.Undetermined", "Assign property to client for all selected objects."); case ECheckBoxState::Checked: return LOCTEXT("Action.Checked", "Remove property from client and remove it from all others."); default: return FText::GetEmpty(); } });
157   Вызывает MenuBuilder.AddMenuEntry( FUIAction( FExecuteAction::CreateSP(this, &SAssignPropertyComboBox::OnClickOption, EndpointId), FCanExecuteAction::CreateSP(this, &SAssignPropertyComboBox::CanClickOption, EndpointId), FGetActionCheckState::CreateSP(this, &SAssignPropertyComboBox::GetOptionCheckState, EndpointId) ), MakeWidget(EndpointId), NAME_None, Tooltip, EUserInterfaceActionType::Check )
169 Вызывает MenuBuilder.EndSection()
171 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-139015"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent::__anona53527360402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 128 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent::__anona53527360402(const FGuid& EndpointId)
```

Лямбда AST · строки 128–134

```
127 Захват лямбды — [this]
129 Возвращает SNew(SClientName) .ClientInfo_Lambda([this, EndpointId]{ return ClientView->GetClientInfoByEndpoint(EndpointId); }) .ParenthesisContent_Lambda([this, EndpointId]{ return GetParenthesesContent(*ClientView, EndpointId); }) .HighlightText_Lambda([this](){ return HighlightText ? *HighlightText : FText::GetEmpty(); }) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
```

<a id="sym-139016"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent::__anona53527360402::__anona53527360502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 130 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent::__anona53527360402::__anona53527360502
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [this, EndpointId]
130 Возвращает ClientView->GetClientInfoByEndpoint(EndpointId)
```

<a id="sym-139017"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent::__anona53527360402::__anona53527360602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 131 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent::__anona53527360402::__anona53527360602
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [this, EndpointId]
131 Возвращает GetParenthesesContent(*ClientView, EndpointId)
```

<a id="sym-139018"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent::__anona53527360402::__anona53527360702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 132 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent::__anona53527360402::__anona53527360702()
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [this]
132 Возвращает HighlightText ? *HighlightText : FText::GetEmpty()
```

<a id="sym-139019"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent::__anona53527360802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 140 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent::__anona53527360802()
```

Лямбда AST · строки 140–155

```
139 Захват лямбды — [this, EndpointId]
141 Объявляет — FText Reason;
142 Объявляет — const bool bCanClick = CanClickOptionWithReason(EndpointId, &Reason);
143 Если (!bCanClick)
145   Возвращает Reason
148 Выбор ветви — switch (GetOptionCheckState(EndpointId))
150   Ветка ECheckBoxState::Unchecked
150     Возвращает LOCTEXT("Action.Unchecked", "Assign property to client and remove it from all others.")
151   Ветка ECheckBoxState::Undetermined
151     Возвращает LOCTEXT("Action.Undetermined", "Assign property to client for all selected objects.")
152   Ветка ECheckBoxState::Checked
152     Возвращает LOCTEXT("Action.Checked", "Remove property from client and remove it from all others.")
153   Ветка default
153     Возвращает FText::GetEmpty()
```

<a id="sym-139020"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::OnClickOption

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 174 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::OnClickOption(const FGuid EndpointId) const
```

AST · строки 174–178

```
176 Вызывает Model->TogglePropertyFor(EndpointId, EditedObjects, Property)
177 Вызывает OnOptionClickedDelegate.ExecuteIfBound()
```

<a id="sym-139021"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::CanClickOptionWithReason

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 180 · function

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::CanClickOptionWithReason(const FGuid & EndpointId,FText * Reason) const
```

Возвращает результат Model->CanChangePropertyFor с аргументами EndpointId, Reason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает Model->CanChangePropertyFor(EndpointId, Reason)
```

<a id="sym-139022"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetOptionCheckState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 185 · function

```
ECheckBoxState UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetOptionCheckState(const FGuid EndpointId) const
```

AST · строки 185–194

```
187 Выбор ветви — switch (Model->GetPropertyOwnershipState(EndpointId,EditedObjects, Property))
189   Ветка EPropertyOnObjectsOwnershipState::OwnedOnAllObjects
189     Возвращает ECheckBoxState::Checked
190   Ветка EPropertyOnObjectsOwnershipState::NotOwnedOnAllObjects
190     Возвращает ECheckBoxState::Unchecked
191   Ветка EPropertyOnObjectsOwnershipState::Mixed
191     Возвращает ECheckBoxState::Undetermined
192   Ветка default
192     Возвращает ECheckBoxState::Undetermined
```

<a id="sym-139023"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::OnClickClear

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 196 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::OnClickClear()
```

AST · строки 196–200

```
198 Вызывает Model->ClearProperty(EditedObjects, Property)
199 Вызывает OnOptionClickedDelegate.ExecuteIfBound()
```

<a id="sym-139024"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::CanClickClear

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 202 · function

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::CanClickClear() const
```

Возвращает результат Model->CanClear с аргументами EditedObjects, Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает Model->CanClear(EditedObjects, Property)
```

<a id="sym-139025"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetComboBoxToolTipText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 207 · function

```
FText UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetComboBoxToolTipText() const
```

AST · строки 207–232

```
209 Объявляет — bool bHasOfflineClients = false;
210 Объявляет — int32 NumClients = 0;
211 Вызывает Model->ForEachAssignedClient(Property, EditedObjects, [this, &bHasOfflineClients, &NumClients](const FGuid& ClientId) { ++NumClients; const TOptional<EClientType> ClientType = ClientView->GetClientType(ClientId); bHasOfflineClients |= ClientType && IsOfflineClient(*ClientType); return NumClients > 1 ? EBreakBehavior::Break : EBreakBehavior::Continue; })
220 Если (bHasOfflineClients)
222   Возвращает FText::Format( LOCTEXT("AssignProperty.ToolTip.HasOfflineClients", "The assigned offline {0}|plural(one=client,other=clients) will replicate this property upon rejoining."), NumClients )
228 Возвращает FText::Format( LOCTEXT("AssignProperty.ToolTip.Normal", "The {0}|plural(one=client,other=clients) that {0}|plural(one=is,other=are) registered to replicate this property."), NumClients )
```

<a id="sym-139026"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetComboBoxToolTipText::__anona53527360902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.cpp, строка 213 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetComboBoxToolTipText::__anona53527360902(const FGuid& ClientId)
```

Лямбда AST · строки 213–218

```
212 Захват лямбды — [this, &bHasOfflineClients, &NumClients]
214 Операция — ++NumClients
215 Объявляет — const TOptional<EClientType> ClientType = ClientView->GetClientType(ClientId);
216 Обновляет bHasOfflineClients операцией |= с ClientType && IsOfflineClient(*ClientType)
217 Возвращает NumClients > 1 ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-139027"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::DECLARE_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 33 · prototype

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::DECLARE_DELEGATE(FOnPropertyAssignmentChanged)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPropertyAssignmentChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-139028"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 36 · prototype

```
TOptional<FString> UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetDisplayString(const FAssignPropertyModel & Model,const FUnifiedClientView & ClientView,const FConcertPropertyChain & DisplayedProperty,const TArray<TSoftObjectPtr<>> & EditedObjects)
```

[Разбор связанной реализации](symbols-0140.md#sym-139009)

Комментарий исходника

```
@return The display string this widget would have with the given state. If unset, no clients are displayed in the combobox.
```

<a id="sym-139029"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 43 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::SLATE_BEGIN_ARGS(SAssignPropertyComboBox)
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-139030"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 45 · prototype

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::SLATE_ARGUMENT(FConcertPropertyChain,DisplayedProperty)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-139031"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::RefreshContentBoxContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 78 · prototype

```
void UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::RefreshContentBoxContent() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139013)

Комментарий исходника

```
Updates the content of the combo box
```

<a id="sym-139032"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 81 · prototype

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetMenuContent()
```

[Разбор связанной реализации](symbols-0140.md#sym-139014)

Комментарий исходника

```
Builds the drop-down menu
```

<a id="sym-139033"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::OnClickOption

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 84 · prototype

```
void UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::OnClickOption(const FGuid EndpointId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139020)

Комментарий исходника

```
Called when a client is clicked in the drop-down menu
```

<a id="sym-139034"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::CanClickOption

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 86 · function

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::CanClickOption(const FGuid EndpointId) const
```

Возвращает результат CanClickOptionWithReason с аргументами EndpointId, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает CanClickOptionWithReason(EndpointId, nullptr)
```

<a id="sym-139035"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::CanClickOptionWithReason

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 87 · prototype

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::CanClickOptionWithReason(const FGuid & EndpointId,FText * Reason=nullptr) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139021)

<a id="sym-139036"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetOptionCheckState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 89 · prototype

```
ECheckBoxState UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetOptionCheckState(const FGuid EndpointId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139022)

Комментарий исходника

```
@return Checkbox state for the item. Handles cases of multiple objects being property edited.
```

<a id="sym-139037"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::OnClickClear

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 92 · prototype

```
void UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::OnClickClear()
```

[Разбор связанной реализации](symbols-0140.md#sym-139023)

Комментарий исходника

```
Called when a client clicks the clear button
```

<a id="sym-139038"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::CanClickClear

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 94 · prototype

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::CanClickClear() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139024)

Комментарий исходника

```
Whether the property is assigned to any client
```

<a id="sym-139039"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetComboBoxToolTipText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignProperty/SAssignPropertyComboBox.h, строка 96 · prototype

```
FText UE::MultiUserClient::Replication::MultiStreamColumns::SAssignPropertyComboBox::GetComboBoxToolTipText() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139025)

<a id="sym-139040"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::FAssignedClientsModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.cpp, строка 17 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::FAssignedClientsModel(const ConcertSharedSlate::IObjectHierarchyModel & InObjectHierarchy,FUnifiedStreamCache & InStreamCache,FMultiViewOptions & InViewOptions)
```

AST · строки 17–28

```
22 Инициализирует — : ObjectHierarchy(InObjectHierarchy) , StreamCache(InStreamCache) , ViewOptions(InViewOptions)
26 Вызывает StreamCache.OnCacheChanged().AddRaw(this, &FAssignedClientsModel::BroadcastOwnershipChanged)
27 Вызывает ViewOptions.OnOptionsChanged().AddRaw(this, &FAssignedClientsModel::BroadcastOwnershipChanged)
```

<a id="sym-139041"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::~FAssignedClientsModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.cpp, строка 30 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::~FAssignedClientsModel()
```

AST · строки 30–34

```
32 Вызывает StreamCache.OnCacheChanged().RemoveAll(this)
33 Вызывает ViewOptions.OnOptionsChanged().RemoveAll(this)
```

<a id="sym-139042"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::GetAssignedClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.cpp, строка 36 · function

```
TArray<FGuid> UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::GetAssignedClients(const FSoftObjectPath & ObjectPath) const
```

AST · строки 36–62

```
38 Объявляет — TArray<FGuid> ClientsWithOwnership;
40 Объявляет — const auto ProcessObject = [this, &ClientsWithOwnership](const FSoftObjectPath& ObjectPath) { const EClientEnumerationMode Mode = ViewOptions.ShouldShowOfflineClients() ? EClientEnumerationMode::SkipOfflineClientsThatFullyOverlapWithOnlineClients : EClientEnumerationMode::SkipOfflineClients; StreamCache.EnumerateClientsWithObject(ObjectPath, [&ClientsWithOwnership](const FGuid& ClientId) { ClientsWithOwnership.AddUnique(ClientId); return EBreakBehavior::Continue; }, Mode); };
52 Вызывает ProcessObject(ObjectPath)
53 Вызывает ObjectHierarchy.ForEachChildRecursive( TSoftObjectPtr{ ObjectPath }, [&ProcessObject](const TSoftObjectPtr<>&, const TSoftObjectPtr<>& ChildObject, ConcertSharedSlate::EChildRelationship) { ProcessObject(ChildObject.GetUniqueID()); return EBreakBehavior::Continue; })
61 Возвращает ClientsWithOwnership
```

<a id="sym-139043"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::GetAssignedClients::__anond04ff9070102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.cpp, строка 41 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::GetAssignedClients::__anond04ff9070102(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 41–50

```
40 Захват лямбды — [this, &ClientsWithOwnership]
42 Объявляет — const EClientEnumerationMode Mode = ViewOptions.ShouldShowOfflineClients() ? EClientEnumerationMode::SkipOfflineClientsThatFullyOverlapWithOnlineClients : EClientEnumerationMode::SkipOfflineClients;
45 Вызывает StreamCache.EnumerateClientsWithObject(ObjectPath, [&ClientsWithOwnership](const FGuid& ClientId) { ClientsWithOwnership.AddUnique(ClientId); return EBreakBehavior::Continue; }, Mode)
```

<a id="sym-139044"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::GetAssignedClients::__anond04ff9070102::__anond04ff9070202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.cpp, строка 46 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::GetAssignedClients::__anond04ff9070102::__anond04ff9070202(const FGuid& ClientId)
```

Лямбда AST · строки 46–49

```
45 Захват лямбды — [&ClientsWithOwnership]
47 Вызывает ClientsWithOwnership.AddUnique(ClientId)
48 Возвращает EBreakBehavior::Continue
```

<a id="sym-139045"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::GetAssignedClients::__anond04ff9070302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.cpp, строка 56 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::GetAssignedClients::__anond04ff9070302(const TSoftObjectPtr<>&, const TSoftObjectPtr<>& ChildObject, ConcertSharedSlate::EChildRelationship)
```

Лямбда AST · строки 56–59

```
55 Захват лямбды — [&ProcessObject]
57 Вызывает ProcessObject(ChildObject.GetUniqueID())
58 Возвращает EBreakBehavior::Continue
```

<a id="sym-139046"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::OnClientChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.cpp, строка 64 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::OnClientChanged(const FGuid &) const
```

Передаёт управление BroadcastOwnershipChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает BroadcastOwnershipChanged()
```

<a id="sym-139047"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::BroadcastOwnershipChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.cpp, строка 69 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::BroadcastOwnershipChanged() const
```

Передаёт управление OnOwnershipChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает OnOwnershipChangedDelegate.Broadcast()
```

<a id="sym-139048"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::FAssignedClientsModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.h, строка 30 · prototype

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::FAssignedClientsModel(const ConcertSharedSlate::IObjectHierarchyModel & InObjectHierarchy UE_LIFETIMEBOUND,FUnifiedStreamCache & InStreamCache UE_LIFETIMEBOUND,FMultiViewOptions & InViewOptions UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-139049"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::~FAssignedClientsModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.h, строка 35 · prototype

```
UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::~FAssignedClientsModel()
```

[Разбор связанной реализации](symbols-0140.md#sym-139041)

<a id="sym-139050"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::GetAssignedClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.h, строка 38 · prototype

```
TArray<FGuid> UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::GetAssignedClients(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139042)

Комментарий исходника

```
@return The endpoint IDs of clients that have properties assigned to ObjecPath.
```

<a id="sym-139051"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::OnOwnershipChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.h, строка 41 · function

```
FSimpleMulticastDelegate & UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::OnOwnershipChanged()
```

Границы Ctags · строки 41–41

```
41 Возвращает OnOwnershipChangedDelegate
```

<a id="sym-139052"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::OnClientChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.h, строка 56 · prototype

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::OnClientChanged(const FGuid &) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139046)

<a id="sym-139053"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::BroadcastOwnershipChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/AssignedClientsModel.h, строка 57 · prototype

```
void UE::MultiUserClient::Replication::MultiStreamColumns::FAssignedClientsModel::BroadcastOwnershipChanged() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139047)

<a id="sym-139054"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/MultiStreamColumns_AssignedClients.cpp, строка 23 · function

```
ConcertSharedSlate::FObjectColumnEntry UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn(const TSharedRef<IConcertClient> & InConcertClient,TAttribute<TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor>> InMultiStreamModelAttribute,const ConcertSharedSlate::IObjectHierarchyModel & InObjectHierarchy,FUnifiedClientView & InClientView,FMultiViewOptions & InViewOptions,const int32 InColumnsSortPriority)
```

AST с фрагментами · строки 23–126

```
32 Операция — class FObjectColumn_AssignedClients : public ConcertSharedSlate::IObjectTreeColumn { public: FObjectColumn_AssignedClients( const TSharedRef<IConcertClient>& InConcertClient, TAttribute<TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor>> InMultiStreamModelAttribute, const ConcertSharedSlate::IObjectHierarchyModel& InObjectHierarchy UE_LIFETIMEBOUND, FUnifiedClientView& InClientView UE_LIFETIMEBOUND, FMultiViewOptions& InViewOptions UE_LIFETIMEBOUND ) : ConcertClient(InConcertClient) , MultiStreamModelAttribute(MoveTemp(InMultiStreamModelAttribute)) , Model(InObjectHierarchy, InClientView.GetStreamCache(), InViewOptions) , ClientView(InClientView) {} virtual SHeaderRow::FColumn::FArguments CreateHeaderRowArgs() const override { return SHeaderRow::Column(AssignedClientsColumnId) .DefaultLabel(LOCTEXT("Owner.Label", "Author")) .ToolTipText(LOCTEXT("Owner.ToolTip", "Clients that have registered properties for the object")) .FillSized(FMultiUserReplicationStyle::Get()->GetFloat(TEXT("AllClients.Object.OwnerSize"))); } virtual TSharedRef<SWidget> GenerateColumnWidget(const FBuildArgs& InArgs) override { return SNew(SAssignedClientsWidget, Model, ClientView) .ManagedObject(InArgs.RowItem.RowData.GetObjectPath()) .HighlightText_Lambda([HighlightText = InArgs.HighlightText](){ return HighlightText ? *HighlightText : FText::GetEmpty(); }); } virtual void PopulateSearchString(const ConcertSharedSlate::FObjectTreeRowContext& InItem, TArray<FString>& InOutSearchStrings) const override { for (const FGuid& ClientId : Model.GetAssignedClients(InItem.RowData.GetObjectPath())) { InOutSearchStrings.Add(ClientUtils::GetClientDisplayName(*ConcertClient->GetCurrentSession(), ClientId)); } } virtual bool CanBeSorted() const override { return true; } virtual bool IsLessThan(const ConcertSharedSlate::FObjectTreeRowContext& Left, const ConcertSharedSlate::FObjectTreeRowContext& Right) const override { const TOptional<FString> LeftClientDisplayString = GetDisplayString(Left.RowData.GetObjectPath()); const TOptional<FString> RightClientDisplayString = GetDisplayString(Right.RowData.GetObjectPath()); if (LeftClientDisplayString && RightClientDisplayString) { return *LeftClientDisplayString < *RightClientDisplayString; } // Our rule: set < unset. This way unassigned appears last. return LeftClientDisplayString.IsSet() && !RightClientDisplayString.IsSet(); } private: const TSharedRef<IConcertClient> ConcertClient; const TAttribute<TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor>> MultiStreamModelAttribute; /** The model that the view displays; the model of the MVC pattern. */ FAssignedClientsModel Model; /** Passed to the UI. */ FUnifiedClientView& ClientView; TOptional<FString> GetDisplayString(const FSoftObjectPath& ManagedObject) const { using SWidgetType = ConcertSharedSlate::SHorizontalClientList; const TArray<FGuid> Clients = Model.GetAssignedClients(ManagedObject); const ConcertSharedSlate::FGetClientParenthesesContent GetParenthesesContent = ConcertClientSharedSlate::MakeGetLocalClientParenthesesContent(ConcertClient); const auto SortPredicate = [&GetParenthesesContent](const FConcertSessionClientInfo& Left, const FConcertSessionClientInfo& Right) { return ConcertSharedSlate::SortLocalClientParenthesesFirstThenThenAlphabetical(Left, Right, GetParenthesesContent); }; return SWidgetType::GetDisplayString( Clients, ConcertClientSharedSlate::MakeClientInfoGetter(ConcertClient), ConcertSharedSlate::FClientSortPredicate::CreateLambda(SortPredicate), GetParenthesesContent ); } }
115 Возвращает { ConcertSharedSlate::TReplicationColumnDelegates<ConcertSharedSlate::FObjectTreeRowContext>::FCreateColumn::CreateLambda( [InConcertClient, MultiStreamModelAttribute = MoveTemp(InMultiStreamModelAttribute), &InObjectHierarchy, &InClientView, &InViewOptions] { return MakeShared<FObjectColumn_AssignedClients>( InConcertClient, MultiStreamModelAttribute, InObjectHierarchy, InClientView, InViewOptions ); }), AssignedClientsColumnId, { InColumnsSortPriority } }
```

<a id="sym-139055"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::FObjectColumn_AssignedClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/MultiStreamColumns_AssignedClients.cpp, строка 36 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::FObjectColumn_AssignedClients(const TSharedRef<IConcertClient> & InConcertClient,TAttribute<TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor>> InMultiStreamModelAttribute,const ConcertSharedSlate::IObjectHierarchyModel & InObjectHierarchy UE_LIFETIMEBOUND,FUnifiedClientView & InClientView UE_LIFETIMEBOUND,FMultiViewOptions & InViewOptions UE_LIFETIMEBOUND)
```

AST · строки 36–47

```
43 Инициализирует — : ConcertClient(InConcertClient) , MultiStreamModelAttribute(MoveTemp(InMultiStreamModelAttribute)) , Model(InObjectHierarchy, InClientView.GetStreamCache(), InViewOptions) , ClientView(InClientView)
47 Пустое тело функции.
```

<a id="sym-139056"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::CreateHeaderRowArgs

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/MultiStreamColumns_AssignedClients.cpp, строка 49 · function

```
SHeaderRow::FColumn::FArguments UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::CreateHeaderRowArgs() const
```

AST · строки 49–55

```
51 Возвращает SHeaderRow::Column(AssignedClientsColumnId) .DefaultLabel(LOCTEXT("Owner.Label", "Author")) .ToolTipText(LOCTEXT("Owner.ToolTip", "Clients that have registered properties for the object")) .FillSized(FMultiUserReplicationStyle::Get()->GetFloat(TEXT("AllClients.Object.OwnerSize")))
```

<a id="sym-139057"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::GenerateColumnWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/MultiStreamColumns_AssignedClients.cpp, строка 57 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::GenerateColumnWidget(const FBuildArgs & InArgs)
```

AST · строки 57–62

```
59 Возвращает SNew(SAssignedClientsWidget, Model, ClientView) .ManagedObject(InArgs.RowItem.RowData.GetObjectPath()) .HighlightText_Lambda([HighlightText = InArgs.HighlightText](){ return HighlightText ? *HighlightText : FText::GetEmpty(); })
```

<a id="sym-139058"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::GenerateColumnWidget::__anonad7c33ad0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/MultiStreamColumns_AssignedClients.cpp, строка 61 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::GenerateColumnWidget::__anonad7c33ad0102()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [HighlightText = InArgs.HighlightText]
61 Возвращает HighlightText ? *HighlightText : FText::GetEmpty()
```

<a id="sym-139059"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::PopulateSearchString

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/MultiStreamColumns_AssignedClients.cpp, строка 63 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::PopulateSearchString(const ConcertSharedSlate::FObjectTreeRowContext & InItem,TArray<FString> & InOutSearchStrings) const
```

AST · строки 63–69

```
65 Перебор — for (const FGuid& ClientId : Model.GetAssignedClients(InItem.RowData.GetObjectPath()))
67   Вызывает InOutSearchStrings.Add(ClientUtils::GetClientDisplayName(*ConcertClient->GetCurrentSession(), ClientId))
```

<a id="sym-139060"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::CanBeSorted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/MultiStreamColumns_AssignedClients.cpp, строка 71 · function

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::CanBeSorted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-139061"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::IsLessThan

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/MultiStreamColumns_AssignedClients.cpp, строка 72 · function

```
bool UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::IsLessThan(const ConcertSharedSlate::FObjectTreeRowContext & Left,const ConcertSharedSlate::FObjectTreeRowContext & Right) const
```

AST · строки 72–83

```
74 Объявляет — const TOptional<FString> LeftClientDisplayString = GetDisplayString(Left.RowData.GetObjectPath());
75 Объявляет — const TOptional<FString> RightClientDisplayString = GetDisplayString(Right.RowData.GetObjectPath());
77 Если (LeftClientDisplayString && RightClientDisplayString)
79   Возвращает *LeftClientDisplayString < *RightClientDisplayString
82 Возвращает LeftClientDisplayString.IsSet() && !RightClientDisplayString.IsSet()
```

<a id="sym-139062"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::GetDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/MultiStreamColumns_AssignedClients.cpp, строка 95 · function

```
TOptional<FString> UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::GetDisplayString(const FSoftObjectPath & ManagedObject) const
```

AST · строки 95–112

```
97 Операция — using SWidgetType = ConcertSharedSlate::SHorizontalClientList;
98 Объявляет — const TArray<FGuid> Clients = Model.GetAssignedClients(ManagedObject);
100 Объявляет — const ConcertSharedSlate::FGetClientParenthesesContent GetParenthesesContent = ConcertClientSharedSlate::MakeGetLocalClientParenthesesContent(ConcertClient);
102 Объявляет — const auto SortPredicate = [&GetParenthesesContent](const FConcertSessionClientInfo& Left, const FConcertSessionClientInfo& Right) { return ConcertSharedSlate::SortLocalClientParenthesesFirstThenThenAlphabetical(Left, Right, GetParenthesesContent); };
106 Возвращает SWidgetType::GetDisplayString( Clients, ConcertClientSharedSlate::MakeClientInfoGetter(ConcertClient), ConcertSharedSlate::FClientSortPredicate::CreateLambda(SortPredicate), GetParenthesesContent )
```

<a id="sym-139063"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::GetDisplayString::__anonad7c33ad0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/MultiStreamColumns_AssignedClients.cpp, строка 103 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::FObjectColumn_AssignedClients::GetDisplayString::__anonad7c33ad0202(const FConcertSessionClientInfo& Left, const FConcertSessionClientInfo& Right)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [&GetParenthesesContent]
104 Возвращает ConcertSharedSlate::SortLocalClientParenthesesFirstThenThenAlphabetical(Left, Right, GetParenthesesContent)
```

<a id="sym-139064"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::__anonad7c33ad0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/MultiStreamColumns_AssignedClients.cpp, строка 118 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn::__anonad7c33ad0302
```

Лямбда AST · строки 118–122

```
117 Захват лямбды — [InConcertClient, MultiStreamModelAttribute = MoveTemp(InMultiStreamModelAttribute), &InObjectHierarchy, &InClientView, &InViewOptions]
119 Возвращает MakeShared<FObjectColumn_AssignedClients>( InConcertClient, MultiStreamModelAttribute, InObjectHierarchy, InClientView, InViewOptions )
```

<a id="sym-139065"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignedClientsWidget::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/SAssignedClientsWidget.cpp, строка 16 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::SAssignedClientsWidget::Construct(const FArguments & InArgs,FAssignedClientsModel & InModel,const FUnifiedClientView & InClientView)
```

AST · строки 16–44

```
22 Записывает в Model значение &InModel
23 Записывает в ManagedObject значение InArgs._ManagedObject
25 Операция — ChildSlot [ SAssignNew(ClientList, ConcertSharedSlate::SHorizontalClientList) .GetClientParenthesesContent(MakeLocalAndOfflineParenthesesContentGetter(InClientView)) .GetClientInfo(MakeOnlineThenOfflineClientInfoGetter(InClientView)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .HighlightText(InArgs._HighlightText) .ListToolTipText(LOCTEXT("Clients.ToolTip", "These clients will replicate their assigned properties when replication is active.\nYou can pause & resume replication at the beginnig of this row.")) .EmptyListSlot() [ SNew(STextBlock) .Text(LOCTEXT("NoClients.Label", "No assigned properties")) .ToolTipText(LOCTEXT("NoClients.ToolTip", "Click this row and then assign the properties to the client that should replicate them.")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ]
42 Вызывает RefreshClientList()
43 Вызывает Model->OnOwnershipChanged().AddSP(this, &SAssignedClientsWidget::RefreshClientList)
```

<a id="sym-139066"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignedClientsWidget::~SAssignedClientsWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/SAssignedClientsWidget.cpp, строка 46 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignedClientsWidget::~SAssignedClientsWidget()
```

AST · строки 46–49

```
48 Вызывает Model->OnOwnershipChanged().RemoveAll(this)
```

<a id="sym-139067"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignedClientsWidget::RefreshClientList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/SAssignedClientsWidget.cpp, строка 51 · function

```
void UE::MultiUserClient::Replication::MultiStreamColumns::SAssignedClientsWidget::RefreshClientList() const
```

AST · строки 51–54

```
53 Вызывает ClientList->RefreshList(Model->GetAssignedClients(ManagedObject))
```

<a id="sym-139068"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignedClientsWidget::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/SAssignedClientsWidget.h, строка 32 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignedClientsWidget::SLATE_BEGIN_ARGS(SAssignedClientsWidget)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-139069"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignedClientsWidget::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/SAssignedClientsWidget.h, строка 33 · prototype

```
UE::MultiUserClient::Replication::MultiStreamColumns::SAssignedClientsWidget::SLATE_ARGUMENT(FSoftObjectPath,ManagedObject)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-139070"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::SAssignedClientsWidget::RefreshClientList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/AssignedClients/SAssignedClientsWidget.h, строка 45 · prototype

```
void UE::MultiUserClient::Replication::MultiStreamColumns::SAssignedClientsWidget::RefreshClientList() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139067)

<a id="sym-139071"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::MuteToggleColumn

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/MultiStreamColumns.h, строка 52 · prototype

```
ConcertSharedSlate::FObjectColumnEntry UE::MultiUserClient::Replication::MultiStreamColumns::MuteToggleColumn(FMuteChangeTracker & InMuteChangeTracker UE_LIFETIMEBOUND,int32 InColumnsSortPriority=static_cast<int32> (EColumnSortOrder::MuteToggle))
```

Комментарий исходника

```
Mutes and unmutes the object and its child objects.

@param InMuteChangeTracker Tells us the mute state and changes it.
@param InColumnsSortPriority The order relative to the other columns
@return A checkbox with pause and unpause icons.
```

<a id="sym-139072"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/MultiStreamColumns.h, строка 67 · prototype

```
ConcertSharedSlate::FObjectColumnEntry UE::MultiUserClient::Replication::MultiStreamColumns::AssignedClientsColumn(const TSharedRef<IConcertClient> & InConcertClient,TAttribute<TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor>> InMultiStreamModelAttribute,const ConcertSharedSlate::IObjectHierarchyModel & InObjectHierarchy UE_LIFETIMEBOUND,FUnifiedClientView & InClientView UE_LIFETIMEBOUND,FMultiViewOptions & InViewOptions UE_LIFETIMEBOUND,int32 InColumnsSortPriority=static_cast<int32> (EColumnSortOrder::ReassignOwnership))
```

Комментарий исходника

```
A combo box which displays all current owners for an object and allows bulk reassigning properties.

@param InConcertClient Used to look up client names
@param InMultiStreamModelAttribute Used for requesting resorting the column
@param InObjectHierarchy Used to display clients when a child object is replicated
@param InClientView Used to access all clients' stream content for display in the column
@param InViewOptions Controls whether offline clients are displayed
@param InColumnsSortPriority The order relative to the other columns
```

<a id="sym-139073"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/MultiStreamColumns.h, строка 86 · prototype

```
ConcertSharedSlate::FPropertyColumnEntry UE::MultiUserClient::Replication::MultiStreamColumns::AssignPropertyColumn(TAttribute<TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor>> InMultiStreamEditor,FUnifiedClientView & InClientView UE_LIFETIMEBOUND,FMultiViewOptions & InViewOptions UE_LIFETIMEBOUND,const int32 InColumnsSortPriority=static_cast<int32> (EColumnSortOrder::AssignPropertyColumn))
```

Комментарий исходника

```
Creates a property column which assigns the property to the stream selected in the combo box.

@param InMultiStreamEditor Used to determine the selected objects.
@param InClientView Used to obtain the clients that can be assigned to and display them
@param InViewOptions Controls whether offline clients are displayed
@param InColumnsSortPriority The order relative to the other columns

@return A column that spawns a combo box for assigning properties
```

<a id="sym-139074"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::MuteToggleColumn

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/MultiStreamColumns_MuteToggle.cpp, строка 19 · function

```
ConcertSharedSlate::FObjectColumnEntry UE::MultiUserClient::Replication::MultiStreamColumns::MuteToggleColumn(FMuteChangeTracker & MuteChangeTracker UE_LIFETIMEBOUND,int32 ColumnsSortPriority)
```

Границы Ctags с фрагментами · строки 19–77

```
24 Операция — class FObjectColumn_MuteToggle : public ConcertSharedSlate::IObjectTreeColumn { public: FObjectColumn_MuteToggle(FMuteChangeTracker& MuteChangeTracker UE_LIFETIMEBOUND) : MuteChangeTracker(MuteChangeTracker) {} virtual SHeaderRow::FColumn::FArguments CreateHeaderRowArgs() const override { return SHeaderRow::Column(MuteToggleColumnId) .DefaultLabel(FText::GetEmpty()) .FixedWidth(FMultiUserReplicationStyle::Get()->GetFloat(TEXT("AllClients.Object.MuteToggle"))) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("Mute.ToolTip", "Whether an object is supposed to replicate or not.")) [ SNew(SImage) .Image(FMultiUserReplicationStyle::Get()->GetBrush(TEXT("MultiUser.Icons.Play"))) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]; } virtual TSharedRef<SWidget> GenerateColumnWidget(const FBuildArgs& InArgs) override { return SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SMuteToggle, InArgs.RowItem.RowData.GetObjectPath(), MuteChangeTracker) ]; } private: FMuteChangeTracker& MuteChangeTracker; }
68 Возвращает { ConcertSharedSlate::TReplicationColumnDelegates<ConcertSharedSlate::FObjectTreeRowContext>::FCreateColumn::CreateLambda( [&MuteChangeTracker]() { return MakeShared<FObjectColumn_MuteToggle>(MuteChangeTracker); }), MuteToggleColumnId, { ColumnsSortPriority } }
```

<a id="sym-139075"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::MuteToggleColumn::FObjectColumn_MuteToggle::FObjectColumn_MuteToggle

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/MultiStreamColumns_MuteToggle.cpp, строка 28 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::MuteToggleColumn::FObjectColumn_MuteToggle::FObjectColumn_MuteToggle(FMuteChangeTracker & MuteChangeTracker UE_LIFETIMEBOUND)
```

Границы Ctags · строки 28–30

```
30 Пустое тело функции.
```

<a id="sym-139076"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::MuteToggleColumn::FObjectColumn_MuteToggle::CreateHeaderRowArgs

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/MultiStreamColumns_MuteToggle.cpp, строка 32 · function

```
SHeaderRow::FColumn::FArguments UE::MultiUserClient::Replication::MultiStreamColumns::MuteToggleColumn::FObjectColumn_MuteToggle::CreateHeaderRowArgs() const
```

AST · строки 32–50

```
34 Возвращает SHeaderRow::Column(MuteToggleColumnId) .DefaultLabel(FText::GetEmpty()) .FixedWidth(FMultiUserReplicationStyle::Get()->GetFloat(TEXT("AllClients.Object.MuteToggle"))) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("Mute.ToolTip", "Whether an object is supposed to replicate or not.")) [ SNew(SImage) .Image(FMultiUserReplicationStyle::Get()->GetBrush(TEXT("MultiUser.Icons.Play"))) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-139077"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::MuteToggleColumn::FObjectColumn_MuteToggle::GenerateColumnWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/MultiStreamColumns_MuteToggle.cpp, строка 52 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::MultiStreamColumns::MuteToggleColumn::FObjectColumn_MuteToggle::GenerateColumnWidget(const FBuildArgs & InArgs)
```

AST · строки 52–61

```
54 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SMuteToggle, InArgs.RowItem.RowData.GetObjectPath(), MuteChangeTracker) ]
```

<a id="sym-139078"></a>

## UE::MultiUserClient::Replication::MultiStreamColumns::MuteToggleColumn::__anon49f6741b0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/MultiStreamColumns_MuteToggle.cpp, строка 71 · function

```
UE::MultiUserClient::Replication::MultiStreamColumns::MuteToggleColumn::__anon49f6741b0102()
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [&MuteChangeTracker]
72 Возвращает MakeShared<FObjectColumn_MuteToggle>(MuteChangeTracker)
```

<a id="sym-139079"></a>

## UE::MultiUserClient::Replication::SMuteToggle::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/SMuteToggle.cpp, строка 15 · function

```
void UE::MultiUserClient::Replication::SMuteToggle::Construct(const FArguments & InArgs,FSoftObjectPath InObjectPath,FMuteChangeTracker & InMuteChangeTracker)
```

AST · строки 15–28

```
17 Записывает в ObjectPath значение InObjectPath
18 Записывает в MuteChangeTracker значение &InMuteChangeTracker
19 Операция — ChildSlot [ SNew(SCheckBox) .IsChecked(this, &SMuteToggle::IsMuted) .Visibility(this, &SMuteToggle::GetMuteVisibility) .ToolTipText(this, &SMuteToggle::GetToolTipText) .OnCheckStateChanged(this, &SMuteToggle::OnCheckboxStateChanged) .Style(FMultiUserReplicationStyle::Get(), TEXT("AllClients.MuteToggle.Style")) ]
```

<a id="sym-139080"></a>

## UE::MultiUserClient::Replication::SMuteToggle::IsMuted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/SMuteToggle.cpp, строка 30 · function

```
ECheckBoxState UE::MultiUserClient::Replication::SMuteToggle::IsMuted() const
```

AST · строки 30–35

```
32 Возвращает MuteChangeTracker->IsMuted(ObjectPath) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-139081"></a>

## UE::MultiUserClient::Replication::SMuteToggle::GetMuteVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/SMuteToggle.cpp, строка 37 · function

```
EVisibility UE::MultiUserClient::Replication::SMuteToggle::GetMuteVisibility() const
```

AST · строки 37–42

```
39 Возвращает MuteChangeTracker->CanChangeMuteState(ObjectPath) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-139082"></a>

## UE::MultiUserClient::Replication::SMuteToggle::GetToolTipText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/SMuteToggle.cpp, строка 44 · function

```
FText UE::MultiUserClient::Replication::SMuteToggle::GetToolTipText() const
```

AST · строки 44–54

```
46 Если (!MuteChangeTracker->CanChangeMuteState(ObjectPath))
48   Возвращает LOCTEXT("Mute.ToolTip.CannotMute", "Assign some properties to this object or a child object first.")
51 Возвращает MuteChangeTracker->IsMuted(ObjectPath) ? LOCTEXT("Mute.ToolTip.Muted", "Paused. Press to resume replication.") : LOCTEXT("Mute.ToolTip.Unmuted", "Replicating. Press to pause replication.")
```

<a id="sym-139083"></a>

## UE::MultiUserClient::Replication::SMuteToggle::OnCheckboxStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/SMuteToggle.cpp, строка 56 · function

```
void UE::MultiUserClient::Replication::SMuteToggle::OnCheckboxStateChanged(ECheckBoxState)
```

Передаёт управление MuteChangeTracker->ToggleMuteState с аргументами ObjectPath. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает MuteChangeTracker->ToggleMuteState(ObjectPath)
```

<a id="sym-139084"></a>

## UE::MultiUserClient::Replication::SMuteToggle::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/SMuteToggle.h, строка 23 · function

```
UE::MultiUserClient::Replication::SMuteToggle::SLATE_BEGIN_ARGS(SMuteToggle)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-139085"></a>

## UE::MultiUserClient::Replication::SMuteToggle::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/SMuteToggle.h, строка 24 · prototype

```
UE::MultiUserClient::Replication::SMuteToggle::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-139086"></a>

## UE::MultiUserClient::Replication::SMuteToggle::IsMuted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/SMuteToggle.h, строка 41 · prototype

```
ECheckBoxState UE::MultiUserClient::Replication::SMuteToggle::IsMuted() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139080)

<a id="sym-139087"></a>

## UE::MultiUserClient::Replication::SMuteToggle::GetMuteVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/SMuteToggle.h, строка 42 · prototype

```
EVisibility UE::MultiUserClient::Replication::SMuteToggle::GetMuteVisibility() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139081)

<a id="sym-139088"></a>

## UE::MultiUserClient::Replication::SMuteToggle::GetToolTipText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/SMuteToggle.h, строка 43 · prototype

```
FText UE::MultiUserClient::Replication::SMuteToggle::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139082)

<a id="sym-139089"></a>

## UE::MultiUserClient::Replication::SMuteToggle::OnCheckboxStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Columns/SMuteToggle.h, строка 44 · prototype

```
void UE::MultiUserClient::Replication::SMuteToggle::OnCheckboxStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0140.md#sym-139083)

<a id="sym-139090"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::FMultiStreamModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 14 · function

```
UE::MultiUserClient::Replication::FMultiStreamModel::FMultiStreamModel(IOnlineClientSelectionModel & InOnlineClientSelectionModel,IOfflineClientSelectionModel & InOfflineClientSelectionModel,FOnlineClientManager & InOnlineClientManager,FOfflineClientManager & InOfflineClientManager,FMultiViewOptions & InViewOptions)
```

AST · строки 14–32

```
21 Инициализирует — : OnlineClientSelectionModel(InOnlineClientSelectionModel) , OfflineClientSelectionModel(InOfflineClientSelectionModel) , OnlineClientManager(InOnlineClientManager) , OfflineClientManager(InOfflineClientManager) , ViewOptions(InViewOptions)
27 Вызывает OnlineClientSelectionModel.OnSelectionChanged().AddRaw(this, &FMultiStreamModel::RebuildOnlineClients)
28 Вызывает OfflineClientSelectionModel.OnSelectionChanged().AddRaw(this, &FMultiStreamModel::RebuildOfflineClients)
29 Вызывает ViewOptions.OnOptionsChanged().AddRaw(this, &FMultiStreamModel::RebuildClients)
31 Вызывает RebuildClients()
```

<a id="sym-139091"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::~FMultiStreamModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 34 · function

```
UE::MultiUserClient::Replication::FMultiStreamModel::~FMultiStreamModel()
```

AST · строки 34–39

```
36 Вызывает UnsubscribeFromOnlineClients()
37 Вызывает UnsubscribeFromOfflineClients()
38 Вызывает ViewOptions.OnOptionsChanged().RemoveAll(this)
```

<a id="sym-139092"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::ForEachDisplayedOnlineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 41 · function

```
void UE::MultiUserClient::Replication::FMultiStreamModel::ForEachDisplayedOnlineClient(TFunctionRef<EBreakBehavior (const FOnlineClient *)> ProcessClient) const
```

AST · строки 41–50

```
43 Перебор — for (const FOnlineClient* WritableClient : CachedOnlineClients)
45   Если (ProcessClient(WritableClient) == EBreakBehavior::Break)
47     Завершает вызов без значения
```

<a id="sym-139093"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::GetReadOnlyStreams

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 52 · function

```
TSet<TSharedRef<ConcertSharedSlate::IReplicationStreamModel>> UE::MultiUserClient::Replication::FMultiStreamModel::GetReadOnlyStreams() const
```

AST · строки 52–57

```
54 Объявляет — TSet<TSharedRef<ConcertSharedSlate::IReplicationStreamModel>> Result;
55 Вызывает Algo::Transform(CachedOfflineClients, Result, [](const FOfflineClient* Client){ return Client->GetStreamModel(); })
56 Возвращает Result
```

<a id="sym-139094"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::GetReadOnlyStreams::__anon1289885f0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 55 · function

```
UE::MultiUserClient::Replication::FMultiStreamModel::GetReadOnlyStreams::__anon1289885f0102(const FOfflineClient* Client)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Возвращает Client->GetStreamModel()
```

<a id="sym-139095"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::GetEditableStreams

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 59 · function

```
TSet<TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel>> UE::MultiUserClient::Replication::FMultiStreamModel::GetEditableStreams() const
```

AST · строки 59–64

```
61 Объявляет — TSet<TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel>> Result;
62 Вызывает Algo::Transform(CachedOnlineClients, Result, [](const FOnlineClient* Client){ return Client->GetClientEditModel(); })
63 Возвращает Result
```

<a id="sym-139096"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::GetEditableStreams::__anon1289885f0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 62 · function

```
UE::MultiUserClient::Replication::FMultiStreamModel::GetEditableStreams::__anon1289885f0202(const FOnlineClient* Client)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — []
62 Возвращает Client->GetClientEditModel()
```

<a id="sym-139097"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::RebuildOnlineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 66 · function

```
void UE::MultiUserClient::Replication::FMultiStreamModel::RebuildOnlineClients()
```

AST · строки 66–89

```
69 Вызывает UnsubscribeFromOnlineClients()
71 Объявляет — TSet<const FOnlineClient*> OnlineClients;
72 Вызывает OnlineClientSelectionModel.ForEachItem([this, &OnlineClients](FOnlineClient& Client) { const TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel> Stream = Client.GetClientEditModel(); Client.OnModelChanged().AddRaw( this, &FMultiStreamModel::HandleOnlineClientStreamExternallyChanged, Stream.ToWeakPtr() ); OnlineClients.Add(&Client); return EBreakBehavior::Continue; })
83 Объявляет — const bool bClientsStayedSame = CachedOnlineClients.Num() == OnlineClients.Num() && CachedOnlineClients.Includes(OnlineClients);
84 Если (!bClientsStayedSame)
86   Записывает в CachedOnlineClients значение MoveTemp(OnlineClients)
87   Вызывает OnStreamSetChangedDelegate.Broadcast()
```

<a id="sym-139098"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::RebuildOnlineClients::__anon1289885f0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 73 · function

```
UE::MultiUserClient::Replication::FMultiStreamModel::RebuildOnlineClients::__anon1289885f0302(FOnlineClient& Client)
```

Лямбда AST · строки 73–81

```
72 Захват лямбды — [this, &OnlineClients]
74 Объявляет — const TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel> Stream = Client.GetClientEditModel();
75 Вызывает Client.OnModelChanged().AddRaw( this, &FMultiStreamModel::HandleOnlineClientStreamExternallyChanged, Stream.ToWeakPtr() )
79 Вызывает OnlineClients.Add(&Client)
80 Возвращает EBreakBehavior::Continue
```

<a id="sym-139099"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::RebuildOfflineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 91 · function

```
void UE::MultiUserClient::Replication::FMultiStreamModel::RebuildOfflineClients()
```

AST · строки 91–118

```
94 Вызывает UnsubscribeFromOfflineClients()
95 Если (!ViewOptions.ShouldShowOfflineClients())
97   Вызывает CachedOfflineClients.Reset()
98   Вызывает OnStreamSetChangedDelegate.Broadcast()
99   Завершает вызов без значения
102 Объявляет — TSet<const FOfflineClient*> OfflineClients;
103 Вызывает OfflineClientSelectionModel.ForEachItem([this, &OfflineClients](FOfflineClient& Client) { Client.OnStreamPredictionChanged().AddRaw( this, &FMultiStreamModel::HandleOfflineClientStreamExternallyChanged, Client.GetStreamModel().ToWeakPtr() ); OfflineClients.Add(&Client); return EBreakBehavior::Continue; })
112 Объявляет — const bool bClientsStayedSame = CachedOfflineClients.Num() == OfflineClients.Num() && CachedOfflineClients.Includes(OfflineClients);
113 Если (!bClientsStayedSame)
115   Записывает в CachedOfflineClients значение MoveTemp(OfflineClients)
116   Вызывает OnStreamSetChangedDelegate.Broadcast()
```

<a id="sym-139100"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::RebuildOfflineClients::__anon1289885f0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 104 · function

```
UE::MultiUserClient::Replication::FMultiStreamModel::RebuildOfflineClients::__anon1289885f0402(FOfflineClient& Client)
```

Лямбда AST · строки 104–110

```
103 Захват лямбды — [this, &OfflineClients]
105 Вызывает Client.OnStreamPredictionChanged().AddRaw( this, &FMultiStreamModel::HandleOfflineClientStreamExternallyChanged, Client.GetStreamModel().ToWeakPtr() )
108 Вызывает OfflineClients.Add(&Client)
109 Возвращает EBreakBehavior::Continue
```

<a id="sym-139101"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::UnsubscribeFromOnlineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 120 · function

```
void UE::MultiUserClient::Replication::FMultiStreamModel::UnsubscribeFromOnlineClients() const
```

AST · строки 120–127

```
122 Вызывает OnlineClientManager.ForEachClient([this](FOnlineClient& Client) { Client.OnModelChanged().RemoveAll(this); return EBreakBehavior::Continue; })
```

<a id="sym-139102"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::UnsubscribeFromOnlineClients::__anon1289885f0502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 123 · function

```
UE::MultiUserClient::Replication::FMultiStreamModel::UnsubscribeFromOnlineClients::__anon1289885f0502(FOnlineClient& Client)
```

Лямбда AST · строки 123–126

```
122 Захват лямбды — [this]
124 Вызывает Client.OnModelChanged().RemoveAll(this)
125 Возвращает EBreakBehavior::Continue
```

<a id="sym-139103"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::UnsubscribeFromOfflineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 129 · function

```
void UE::MultiUserClient::Replication::FMultiStreamModel::UnsubscribeFromOfflineClients() const
```

AST · строки 129–136

```
131 Вызывает OfflineClientManager.ForEachClient([this](FOfflineClient& Client) { Client.OnStreamPredictionChanged().RemoveAll(this); return EBreakBehavior::Continue; })
```

<a id="sym-139104"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::UnsubscribeFromOfflineClients::__anon1289885f0602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 132 · function

```
UE::MultiUserClient::Replication::FMultiStreamModel::UnsubscribeFromOfflineClients::__anon1289885f0602(FOfflineClient& Client)
```

Лямбда AST · строки 132–135

```
131 Захват лямбды — [this]
133 Вызывает Client.OnStreamPredictionChanged().RemoveAll(this)
134 Возвращает EBreakBehavior::Continue
```

<a id="sym-139105"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::HandleOnlineClientStreamExternallyChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 138 · function

```
void UE::MultiUserClient::Replication::FMultiStreamModel::HandleOnlineClientStreamExternallyChanged(TWeakPtr<ConcertSharedSlate::IEditableReplicationStreamModel> ChangedStream)
```

AST · строки 138–144

```
140 Если (const TSharedPtr<ConcertSharedSlate::IEditableReplicationStreamModel> ChangedStreamPin = ChangedStream.Pin())
142   Вызывает OnStreamsExternallyChanged.Broadcast(ChangedStreamPin.ToSharedRef())
```

<a id="sym-139106"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::HandleOfflineClientStreamExternallyChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.cpp, строка 146 · function

```
void UE::MultiUserClient::Replication::FMultiStreamModel::HandleOfflineClientStreamExternallyChanged(TWeakPtr<ConcertSharedSlate::IReplicationStreamModel> ChangedStream)
```

AST · строки 146–152

```
148 Если (const TSharedPtr<ConcertSharedSlate::IReplicationStreamModel> ChangedStreamPin = ChangedStream.Pin())
150   Вызывает OnStreamsExternallyChanged.Broadcast(ChangedStreamPin.ToSharedRef())
```

<a id="sym-139107"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::FMultiStreamModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 32 · prototype

```
UE::MultiUserClient::Replication::FMultiStreamModel::FMultiStreamModel(IOnlineClientSelectionModel & InOnlineClientSelectionModel UE_LIFETIMEBOUND,IOfflineClientSelectionModel & InOfflineClientSelectionModel UE_LIFETIMEBOUND,FOnlineClientManager & InOnlineClientManager UE_LIFETIMEBOUND,FOfflineClientManager & InOfflineClientManager UE_LIFETIMEBOUND,FMultiViewOptions & InViewOptions UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-139108"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::~FMultiStreamModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 39 · prototype

```
UE::MultiUserClient::Replication::FMultiStreamModel::~FMultiStreamModel()
```

[Разбор связанной реализации](symbols-0140.md#sym-139091)

<a id="sym-139109"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::ForEachDisplayedOnlineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 42 · prototype

```
void UE::MultiUserClient::Replication::FMultiStreamModel::ForEachDisplayedOnlineClient(TFunctionRef<EBreakBehavior (const FOnlineClient *)> ProcessClient) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139092)

Комментарий исходника

```
Enumerates every displayed online client.
```

<a id="sym-139110"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::GetReadOnlyStreams

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 45 · prototype

```
TSet<TSharedRef<ConcertSharedSlate::IReplicationStreamModel>> UE::MultiUserClient::Replication::FMultiStreamModel::GetReadOnlyStreams() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139093)

Комментарий исходника

```
~ Begin IEditableMultiReplicationStreamModel Interface
```

<a id="sym-139111"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::GetEditableStreams

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 46 · prototype

```
TSet<TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel>> UE::MultiUserClient::Replication::FMultiStreamModel::GetEditableStreams() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139095)

<a id="sym-139112"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::OnStreamExternallyChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 47 · function

```
FOnStreamExternallyChanged & UE::MultiUserClient::Replication::FMultiStreamModel::OnStreamExternallyChanged()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnStreamsExternallyChanged
```

<a id="sym-139113"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::OnStreamSetChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 48 · function

```
FOnStreamSetChanged & UE::MultiUserClient::Replication::FMultiStreamModel::OnStreamSetChanged()
```

Границы Ctags · строки 48–48

```
48 Возвращает OnStreamSetChangedDelegate
```

<a id="sym-139114"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::RebuildOnlineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 72 · prototype

```
void UE::MultiUserClient::Replication::FMultiStreamModel::RebuildOnlineClients()
```

[Разбор связанной реализации](symbols-0140.md#sym-139097)

<a id="sym-139115"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::RebuildOfflineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 73 · prototype

```
void UE::MultiUserClient::Replication::FMultiStreamModel::RebuildOfflineClients()
```

[Разбор связанной реализации](symbols-0140.md#sym-139099)

<a id="sym-139116"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::RebuildClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 74 · function

```
void UE::MultiUserClient::Replication::FMultiStreamModel::RebuildClients()
```

AST · строки 74–78

```
76 Вызывает RebuildOnlineClients()
77 Вызывает RebuildOfflineClients()
```

<a id="sym-139117"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::UnsubscribeFromOnlineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 80 · prototype

```
void UE::MultiUserClient::Replication::FMultiStreamModel::UnsubscribeFromOnlineClients() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139101)

<a id="sym-139118"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::UnsubscribeFromOfflineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 81 · prototype

```
void UE::MultiUserClient::Replication::FMultiStreamModel::UnsubscribeFromOfflineClients() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139103)

<a id="sym-139119"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::HandleOnlineClientStreamExternallyChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 84 · prototype

```
void UE::MultiUserClient::Replication::FMultiStreamModel::HandleOnlineClientStreamExternallyChanged(TWeakPtr<ConcertSharedSlate::IEditableReplicationStreamModel> ChangedStream)
```

[Разбор связанной реализации](symbols-0140.md#sym-139105)

Комментарий исходника

```
Handle read-only streams changing
```

<a id="sym-139120"></a>

## UE::MultiUserClient::Replication::FMultiStreamModel::HandleOfflineClientStreamExternallyChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/MultiStreamModel.h, строка 85 · prototype

```
void UE::MultiUserClient::Replication::FMultiStreamModel::HandleOfflineClientStreamExternallyChanged(TWeakPtr<ConcertSharedSlate::IReplicationStreamModel> ChangedStream)
```

[Разбор связанной реализации](symbols-0140.md#sym-139106)

<a id="sym-139121"></a>

## UE::MultiUserClient::Replication::SAllClientsView::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SAllClientsView.cpp, строка 11 · function

```
void UE::MultiUserClient::Replication::SAllClientsView::Construct(const FArguments &,TSharedRef<IConcertClient> InConcertClient,FMultiUserReplicationManager & InMultiUserReplicationManager)
```

AST · строки 11–20

```
13 Записывает в AllOnlineClientsModel значение MakeUnique<FAllOnlineClientsSelectionModel>(*InMultiUserReplicationManager.GetOnlineClientManager())
14 Записывает в AllOfflineClientsModel значение MakeUnique<FAllOfflineClientsSelectionModel>(*InMultiUserReplicationManager.GetOfflineClientManager())
16 Операция — ChildSlot [ SAssignNew(ClientView, SMultiClientView, InConcertClient, InMultiUserReplicationManager, *AllOnlineClientsModel, *AllOfflineClientsModel) ]
```

<a id="sym-139122"></a>

## UE::MultiUserClient::Replication::SAllClientsView::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SAllClientsView.h, строка 24 · function

```
UE::MultiUserClient::Replication::SAllClientsView::SLATE_BEGIN_ARGS(SAllClientsView)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-139123"></a>

## UE::MultiUserClient::Replication::SAllClientsView::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SAllClientsView.h, строка 25 · prototype

```
UE::MultiUserClient::Replication::SAllClientsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-139124"></a>

## UE::MultiUserClient::Replication::SAllClientsView::GetClientView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SAllClientsView.h, строка 33 · function

```
const TSharedPtr<SMultiClientView> & UE::MultiUserClient::Replication::SAllClientsView::GetClientView() const
```

Границы Ctags · строки 33–33

```
33 Возвращает ClientView
```

<a id="sym-139125"></a>

## UE::MultiUserClient::Replication::SMultiClientView::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 36 · function

```
void UE::MultiUserClient::Replication::SMultiClientView::Construct(const FArguments &,const TSharedRef<IConcertClient> & InConcertClient,FMultiUserReplicationManager & InMultiUserReplicationManager,IOnlineClientSelectionModel & InOnlineClientSelectionModel,IOfflineClientSelectionModel & InOfflineClientSelectionModel)
```

AST · строки 36–81

```
44 Записывает в ConcertClient значение InConcertClient
45 Записывает в UserSelectedProperties значение InMultiUserReplicationManager.GetUserPropertySelector()
46 Записывает в OnlineClientManager значение InMultiUserReplicationManager.GetOnlineClientManager()
47 Записывает в OfflineClientManager значение InMultiUserReplicationManager.GetOfflineClientManager()
48 Записывает в OnlineClientSelectionModel значение &InOnlineClientSelectionModel
49 Записывает в OfflineClientSelectionModel значение &InOfflineClientSelectionModel
50 Записывает в StreamModel значение MakeShared<FMultiStreamModel>( InOnlineClientSelectionModel, InOfflineClientSelectionModel, *OnlineClientManager, *OfflineClientManager, ViewOptions )
54 Вызывает OnlineClientManager->OnRemoteClientsChanged().AddSP(this, &SMultiClientView::RebuildClientSubscriptions)
55 Вызывает OnlineClientSelectionModel->OnSelectionChanged().AddSP(this, &SMultiClientView::RebuildClientSubscriptions)
56 Вызывает UserSelectedProperties->OnPropertySelectionChanged().AddRaw(this, &SMultiClientView::RefreshUI)
58 Объявляет — TSharedPtr<SVerticalBox> Content;
59 Операция — ChildSlot [ SAssignNew(Content, SVerticalBox) // Editor +SVerticalBox::Slot() .FillHeight(1.f) [ CreateEditorContent(ConcertClient.ToSharedRef(), InMultiUserReplicationManager) ] ]
71 Вызывает SReplicationStatus::AppendReplicationStatus(*Content, OnlineClientManager->GetAuthorityCache(), SReplicationStatus::FArguments() .ReplicatableClients(this, &SMultiClientView::GetReplicatableClientIds) .ForEachObjectInStream(this, &SMultiClientView::EnumerateReplicatedObjectsInStreams) )
78 Вызывает HideObjectsNotInEditorWorld.OnRefreshObjects().AddRaw(this, &SMultiClientView::RefreshUI)
79 Вызывает ViewOptions.OnOptionsChanged().AddRaw(this, &SMultiClientView::RefreshUI)
80 Вызывает RebuildClientSubscriptions()
```

<a id="sym-139126"></a>

## UE::MultiUserClient::Replication::SMultiClientView::~SMultiClientView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 83 · function

```
UE::MultiUserClient::Replication::SMultiClientView::~SMultiClientView()
```

AST · строки 83–98

```
88 Вызывает ChildSlot.DetachWidget()
89 Вызывает StreamEditor.Reset()
92 Вызывает StreamModel.Reset()
93 Вызывает PropertyAssignmentView.Reset()
95 Вызывает OnlineClientManager->OnRemoteClientsChanged().RemoveAll(this)
96 Вызывает UserSelectedProperties->OnPropertySelectionChanged().RemoveAll(this)
97 Вызывает CleanClientSubscriptions()
```

<a id="sym-139127"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CreateEditorContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 100 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SMultiClientView::CreateEditorContent(const TSharedRef<IConcertClient> & InConcertClient,FMultiUserReplicationManager & InMultiUserReplicationManager)
```

AST · строки 100–184

```
105 Объявляет — using namespace UE::ConcertSharedSlate;
107 Объявляет — FMuteStateManager& MuteManager = *InMultiUserReplicationManager.GetMuteManager();
108 Объявляет — FUserPropertySelector& PropertySelector = *InMultiUserReplicationManager.GetUserPropertySelector();
110 Записывает в ObjectHierarchy значение ConcertClientSharedSlate::CreateObjectHierarchyForComponentHierarchy()
111 Объявляет — const TSharedRef<IObjectNameModel> NameModel = ConcertClientSharedSlate::CreateEditorObjectNameModel();
113 Объявляет — TAttribute<TSharedPtr<IMultiReplicationStreamEditor>> MultiStreamEditorAttribute = TAttribute<TSharedPtr<IMultiReplicationStreamEditor>>::CreateLambda([this]() { return StreamEditor; });
118 Объявляет — FGetAutoAssignTarget GetAutoAssignTargetDelegate = FGetAutoAssignTarget::CreateLambda([this](TConstArrayView<UObject*>) { const TSharedRef<IEditableReplicationStreamModel>& LocalStream = OnlineClientManager->GetLocalClient().GetClientEditModel(); return StreamModel->GetEditableStreams().Contains(LocalStream) ? LocalStream.ToSharedPtr() : nullptr; });
124 Объявляет — FCreatePropertyTreeViewParams TreeViewParams { .PropertyColumns = { ReplicationColumns::Property::LabelColumn(), MultiStreamColumns::AssignPropertyColumn( MultiStreamEditorAttribute, *InMultiUserReplicationManager.GetUnifiedClientView(), ViewOptions ) }, .CreateCategoryRow = CreateDefaultCategoryGenerator(NameModel), };
135 Записывает в TreeViewParams.LeftOfPropertySearchBar.Widget значение SAssignNew(PropertySelectionButton, SPropertySelectionComboButton, PropertySelector) .GetObjectDisplayString_Lambda([NameModel](const TSoftObjectPtr<>& Object){ return NameModel->GetObjectDisplayName(Object); })
137 Записывает в TreeViewParams.NoItemsContent.Widget значение CreateNoPropertiesWarning()
138 Объявляет — const TSharedRef<IPropertyTreeView> PropertyTreeView = CreateSearchablePropertyTreeView(MoveTemp(TreeViewParams));
140 Объявляет — const TSharedRef<IPropertySourceProcessor> PropertySourceModel = PropertySelector.GetPropertySourceProcessor();
141 Записывает в PropertyAssignmentView значение CreateMultiObjectAssignmentView( { .PropertyTreeView = PropertyTreeView, .ObjectHierarchy = ObjectHierarchy, .PropertySource = PropertySourceModel} )
144 Вызывает PropertyAssignmentView->OnObjectGroupsChanged().AddLambda([this]() { PropertySelectionButton->RefreshSelectableProperties(PropertyAssignmentView->GetDisplayedGroups()); })
150 Объявляет — FCreateMultiStreamEditorParams Params { .MultiStreamModel = StreamModel.ToSharedRef(), .ConsolidatedObjectModel = ConcertClientSharedSlate::CreateTransactionalStreamModel(), .ObjectSource = MakeShared<ConcertClientSharedSlate::FActorSelectionSourceModel>(), .PropertySource = PropertySourceModel, .GetAutoAssignToStreamDelegate = MoveTemp(GetAutoAssignTargetDelegate), .OnPreAddSelectedObjectsDelegate = FSelectObjectsFromComboButton::CreateSP(this, &SMultiClientView::OnPreAddObjectsFromComboButton), .OnPostAddSelectedObjectsDelegate = FSelectObjectsFromComboButton::CreateSP(this, &SMultiClientView::OnPostAddObjectsFromComboButton), };
160 Объявляет — FCreateViewerParams ViewerParams { .PropertyAssignmentView = PropertyAssignmentView.ToSharedRef(), // .ObjectHierarchy Do not assign so we only show the actors .NameModel = NameModel, // This makes actors use their labels, and components use the names given in the BP editor .OnExtendObjectsContextMenu = FExtendObjectMenu::CreateSP(this, &SMultiClientView::ExtendObjectContextMenu), .ObjectColumns = { MultiStreamColumns::MuteToggleColumn(MuteManager.GetChangeTracker()), MultiStreamColumns::AssignedClientsColumn( InConcertClient, MultiStreamEditorAttribute, *ObjectHierarchy, *InMultiUserReplicationManager.GetUnifiedClientView(), ViewOptions ) }, .ShouldDisplayObjectDelegate = FShouldDisplayObject::CreateSP(this, &SMultiClientView::ShouldDisplayObject), .MakeObjectRowOverlayWidgetDelegate = FMakeObjectRowOverlayWidget::CreateSP(this, &SMultiClientView::MakeObjectRowOverlayWidget), .WrapOutlinerWidgetDelegate = ConcertClientSharedSlate::CreateDropTargetOutlinerWrapper( { ConcertClientSharedSlate::FDragDropReplicatableObject::CreateSP(this, &SMultiClientView::HandleDroppedObjects) } ) };
179 Записывает в ViewerParams.RightOfObjectSearchBar.Widget значение CreateRightOfSearchBarContent(InConcertClient, InMultiUserReplicationManager)
180 Записывает в StreamEditor значение CreateBaseMultiStreamEditor(MoveTemp(Params), MoveTemp(ViewerParams))
181 Вызывает check(StreamEditor)
183 Возвращает StreamEditor.ToSharedRef()
```

<a id="sym-139128"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CreateEditorContent::__anon67b01c2f0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 115 · function

```
UE::MultiUserClient::Replication::SMultiClientView::CreateEditorContent::__anon67b01c2f0102()
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Возвращает StreamEditor
```

<a id="sym-139129"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CreateEditorContent::__anon67b01c2f0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 119 · function

```
UE::MultiUserClient::Replication::SMultiClientView::CreateEditorContent::__anon67b01c2f0202(TConstArrayView<UObject*>)
```

Лямбда AST · строки 119–122

```
118 Захват лямбды — [this]
120 Объявляет — const TSharedRef<IEditableReplicationStreamModel>& LocalStream = OnlineClientManager->GetLocalClient().GetClientEditModel();
121 Возвращает StreamModel->GetEditableStreams().Contains(LocalStream) ? LocalStream.ToSharedPtr() : nullptr
```

<a id="sym-139130"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CreateEditorContent::__anon67b01c2f0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 136 · function

```
UE::MultiUserClient::Replication::SMultiClientView::CreateEditorContent::__anon67b01c2f0302(const TSoftObjectPtr<>& Object)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [NameModel]
136 Возвращает NameModel->GetObjectDisplayName(Object)
```

<a id="sym-139131"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CreateEditorContent::__anon67b01c2f0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 145 · function

```
UE::MultiUserClient::Replication::SMultiClientView::CreateEditorContent::__anon67b01c2f0402()
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [this]
146 Вызывает PropertySelectionButton->RefreshSelectableProperties(PropertyAssignmentView->GetDisplayedGroups())
```

<a id="sym-139132"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CreateNoPropertiesWarning

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 186 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SMultiClientView::CreateNoPropertiesWarning() const
```

AST · строки 186–195

```
188 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoProperties", "Use Edit button to add replicated properties")) ]
```

<a id="sym-139133"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CreateRightOfSearchBarContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 197 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SMultiClientView::CreateRightOfSearchBarContent(const TSharedRef<IConcertClient> & InConcertClient,FMultiUserReplicationManager & InMultiUserReplicationManager)
```

AST · строки 197–215

```
202 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SPresetComboButton, *InConcertClient, *InMultiUserReplicationManager.GetPresetManager()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SMultiViewOptions, ViewOptions) ]
```

<a id="sym-139134"></a>

## UE::MultiUserClient::Replication::SMultiClientView::GetReplicatableClientIds

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 217 · function

```
TSet<FGuid> UE::MultiUserClient::Replication::SMultiClientView::GetReplicatableClientIds() const
```

AST · строки 217–226

```
219 Объявляет — TSet<FGuid> ClientIds;
220 Вызывает StreamModel->ForEachDisplayedOnlineClient([&ClientIds](const FOnlineClient* Client) { ClientIds.Add(Client->GetEndpointId()); return EBreakBehavior::Continue; })
225 Возвращает ClientIds
```

<a id="sym-139135"></a>

## UE::MultiUserClient::Replication::SMultiClientView::GetReplicatableClientIds::__anon67b01c2f0502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 221 · function

```
UE::MultiUserClient::Replication::SMultiClientView::GetReplicatableClientIds::__anon67b01c2f0502(const FOnlineClient* Client)
```

Лямбда AST · строки 221–224

```
220 Захват лямбды — [&ClientIds]
222 Вызывает ClientIds.Add(Client->GetEndpointId())
223 Возвращает EBreakBehavior::Continue
```

<a id="sym-139136"></a>

## UE::MultiUserClient::Replication::SMultiClientView::EnumerateReplicatedObjectsInStreams

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 228 · function

```
void UE::MultiUserClient::Replication::SMultiClientView::EnumerateReplicatedObjectsInStreams(TFunctionRef<void (const FSoftObjectPath &)> Consumer) const
```

AST · строки 228–239

```
230 Вызывает StreamModel->ForEachDisplayedOnlineClient([&Consumer](const FOnlineClient* Client) { Client->GetClientEditModel()->ForEachReplicatedObject([&Consumer](const FSoftObjectPath& Object) { Consumer(Object); return EBreakBehavior::Continue; }); return EBreakBehavior::Continue; })
```

<a id="sym-139137"></a>

## UE::MultiUserClient::Replication::SMultiClientView::EnumerateReplicatedObjectsInStreams::__anon67b01c2f0602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 231 · function

```
UE::MultiUserClient::Replication::SMultiClientView::EnumerateReplicatedObjectsInStreams::__anon67b01c2f0602(const FOnlineClient* Client)
```

Лямбда AST · строки 231–238

```
230 Захват лямбды — [&Consumer]
232 Вызывает Client->GetClientEditModel()->ForEachReplicatedObject([&Consumer](const FSoftObjectPath& Object) { Consumer(Object); return EBreakBehavior::Continue; })
237 Возвращает EBreakBehavior::Continue
```

<a id="sym-139138"></a>

## UE::MultiUserClient::Replication::SMultiClientView::EnumerateReplicatedObjectsInStreams::__anon67b01c2f0602::__anon67b01c2f0702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 233 · function

```
UE::MultiUserClient::Replication::SMultiClientView::EnumerateReplicatedObjectsInStreams::__anon67b01c2f0602::__anon67b01c2f0702(const FSoftObjectPath& Object)
```

Лямбда AST · строки 233–236

```
232 Захват лямбды — [&Consumer]
234 Вызывает Consumer(Object)
235 Возвращает EBreakBehavior::Continue
```

<a id="sym-139139"></a>

## UE::MultiUserClient::Replication::SMultiClientView::RebuildClientSubscriptions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 241 · function

```
void UE::MultiUserClient::Replication::SMultiClientView::RebuildClientSubscriptions()
```

AST · строки 241–253

```
243 Вызывает CleanClientSubscriptions()
245 Вызывает OnlineClientSelectionModel->ForEachItem([this](FOnlineClient& Client) { Client.OnModelChanged().AddSP(this, &SMultiClientView::RefreshUI); Client.OnHierarchyNeedsRefresh().AddRaw(this, &SMultiClientView::RefreshUI); return EBreakBehavior::Continue; })
252 Вызывает RefreshUI()
```

<a id="sym-139140"></a>

## UE::MultiUserClient::Replication::SMultiClientView::RebuildClientSubscriptions::__anon67b01c2f0802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 246 · function

```
UE::MultiUserClient::Replication::SMultiClientView::RebuildClientSubscriptions::__anon67b01c2f0802(FOnlineClient& Client)
```

Лямбда AST · строки 246–250

```
245 Захват лямбды — [this]
247 Вызывает Client.OnModelChanged().AddSP(this, &SMultiClientView::RefreshUI)
248 Вызывает Client.OnHierarchyNeedsRefresh().AddRaw(this, &SMultiClientView::RefreshUI)
249 Возвращает EBreakBehavior::Continue
```

<a id="sym-139141"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CleanClientSubscriptions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 255 · function

```
void UE::MultiUserClient::Replication::SMultiClientView::CleanClientSubscriptions() const
```

AST · строки 255–263

```
257 Вызывает OnlineClientManager->ForEachClient([this](FOnlineClient& Client) { Client.OnModelChanged().RemoveAll(this); Client.OnHierarchyNeedsRefresh().RemoveAll(this); return EBreakBehavior::Continue; })
```

<a id="sym-139142"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CleanClientSubscriptions::__anon67b01c2f0902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 258 · function

```
UE::MultiUserClient::Replication::SMultiClientView::CleanClientSubscriptions::__anon67b01c2f0902(FOnlineClient& Client)
```

Лямбда AST · строки 258–262

```
257 Захват лямбды — [this]
259 Вызывает Client.OnModelChanged().RemoveAll(this)
260 Вызывает Client.OnHierarchyNeedsRefresh().RemoveAll(this)
261 Возвращает EBreakBehavior::Continue
```

<a id="sym-139143"></a>

## UE::MultiUserClient::Replication::SMultiClientView::RefreshUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 265 · function

```
void UE::MultiUserClient::Replication::SMultiClientView::RefreshUI() const
```

AST · строки 265–268

```
267 Вызывает StreamEditor->GetEditorBase().Refresh()
```

<a id="sym-139144"></a>

## UE::MultiUserClient::Replication::SMultiClientView::ExtendObjectContextMenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 270 · function

```
void UE::MultiUserClient::Replication::SMultiClientView::ExtendObjectContextMenu(FMenuBuilder & MenuBuilder,TConstArrayView<TSoftObjectPtr<>> ContextObjects) const
```

AST · строки 270–286

```
272 Вызывает ContextMenuUtils::AddFrequencyOptionsIfOneContextObject_MultiClient(MenuBuilder, ContextObjects, *OnlineClientManager)
274 Если (ContextObjects.Num() == 1)
276   Вызывает ContextMenuUtils::AddReassignmentOptions( MenuBuilder, ContextObjects[0], *ConcertClient, *OnlineClientManager, *ObjectHierarchy, OnlineClientManager->GetReassignmentLogic(), *StreamEditor )
```

<a id="sym-139145"></a>

## UE::MultiUserClient::Replication::SMultiClientView::ShouldDisplayObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 288 · function

```
bool UE::MultiUserClient::Replication::SMultiClientView::ShouldDisplayObject(const FSoftObjectPath & Object) const
```

Возвращает результат HideObjectsNotInEditorWorld.ShouldShowObject с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает HideObjectsNotInEditorWorld.ShouldShowObject(Object)
```

<a id="sym-139146"></a>

## UE::MultiUserClient::Replication::SMultiClientView::MakeObjectRowOverlayWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 293 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SMultiClientView::MakeObjectRowOverlayWidget(const ConcertSharedSlate::FReplicatedObjectData & ReplicatedObjectData) const
```

AST · строки 293–298

```
295 Возвращает ConcertSyncCore::IsActor(ReplicatedObjectData.GetObjectPath()) ? SNew(SObjectOverlayRow, ReplicatedObjectData.GetObjectPath(), StreamEditor.ToSharedRef()) : SNullWidget::NullWidget
```

<a id="sym-139147"></a>

## UE::MultiUserClient::Replication::SMultiClientView::HandleDroppedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 300 · function

```
void UE::MultiUserClient::Replication::SMultiClientView::HandleDroppedObjects(TConstArrayView<UObject * > DroppedObjects) const
```

AST · строки 300–317

```
302 Вызывает EnableObjectExtensionOnAdd()
304 Объявляет — ConcertSharedSlate::IEditableReplicationStreamModel& Model = StreamEditor->GetConsolidatedModel();
305 Объявляет — TArray<UObject*> ObjectsToAdd;
306 Вызывает Algo::TransformIf(DroppedObjects, ObjectsToAdd, [&Model](const TWeakObjectPtr<>& WeakObject) { UObject* Object = WeakObject.Get(); return Object && !Model.ContainsObjects({ Object }); }, [](const TWeakObjectPtr<>& WeakObject){ return WeakObject.Get(); } )
314 Вызывает Model.AddObjects(ObjectsToAdd)
316 Вызывает DisableObjectExtensionOnAdd()
```

<a id="sym-139148"></a>

## UE::MultiUserClient::Replication::SMultiClientView::HandleDroppedObjects::__anon67b01c2f0a02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 308 · function

```
UE::MultiUserClient::Replication::SMultiClientView::HandleDroppedObjects::__anon67b01c2f0a02(const TWeakObjectPtr<>& WeakObject)
```

Лямбда AST · строки 308–311

```
307 Захват лямбды — [&Model]
309 Объявляет — UObject* Object = WeakObject.Get();
310 Возвращает Object && !Model.ContainsObjects({ Object })
```

<a id="sym-139149"></a>

## UE::MultiUserClient::Replication::SMultiClientView::HandleDroppedObjects::__anon67b01c2f0b02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 312 · function

```
UE::MultiUserClient::Replication::SMultiClientView::HandleDroppedObjects::__anon67b01c2f0b02(const TWeakObjectPtr<>& WeakObject)
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — []
312 Возвращает WeakObject.Get()
```

<a id="sym-139150"></a>

## UE::MultiUserClient::Replication::SMultiClientView::EnableObjectExtensionOnAdd

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 319 · function

```
void UE::MultiUserClient::Replication::SMultiClientView::EnableObjectExtensionOnAdd() const
```

AST · строки 319–323

```
321 Вызывает OnlineClientManager->GetLocalClient().GetStreamExtender() .SetShouldExtend(true)
```

<a id="sym-139151"></a>

## UE::MultiUserClient::Replication::SMultiClientView::DisableObjectExtensionOnAdd

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.cpp, строка 325 · function

```
void UE::MultiUserClient::Replication::SMultiClientView::DisableObjectExtensionOnAdd() const
```

AST · строки 325–329

```
327 Вызывает OnlineClientManager->GetLocalClient().GetStreamExtender() .SetShouldExtend(false)
```

<a id="sym-139152"></a>

## UE::MultiUserClient::Replication::SMultiClientView::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 40 · function

```
UE::MultiUserClient::Replication::SMultiClientView::SLATE_BEGIN_ARGS(SMultiClientView)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-139153"></a>

## UE::MultiUserClient::Replication::SMultiClientView::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 41 · prototype

```
UE::MultiUserClient::Replication::SMultiClientView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-139154"></a>

## UE::MultiUserClient::Replication::SMultiClientView::GetStreamEditor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 51 · function

```
const TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor> & UE::MultiUserClient::Replication::SMultiClientView::GetStreamEditor() const
```

Границы Ctags · строки 51–51

```
51 Возвращает StreamEditor
```

<a id="sym-139155"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CreateEditorContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 90 · prototype

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SMultiClientView::CreateEditorContent(const TSharedRef<IConcertClient> & InConcertClient,FMultiUserReplicationManager & InMultiUserReplicationManager)
```

[Разбор связанной реализации](symbols-0140.md#sym-139127)

Комментарий исходника

```
Creates this widget's editor content
```

<a id="sym-139156"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CreateNoPropertiesWarning

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 91 · prototype

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SMultiClientView::CreateNoPropertiesWarning() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139132)

<a id="sym-139157"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CreateRightOfSearchBarContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 92 · prototype

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SMultiClientView::CreateRightOfSearchBarContent(const TSharedRef<IConcertClient> & InConcertClient,FMultiUserReplicationManager & InMultiUserReplicationManager)
```

[Разбор связанной реализации](symbols-0140.md#sym-139133)

<a id="sym-139158"></a>

## UE::MultiUserClient::Replication::SMultiClientView::GetReplicatableClientIds

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 96 · prototype

```
TSet<FGuid> UE::MultiUserClient::Replication::SMultiClientView::GetReplicatableClientIds() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139134)

Комментарий исходника

```
@return Gets the clients that may be replicating
```

<a id="sym-139159"></a>

## UE::MultiUserClient::Replication::SMultiClientView::EnumerateReplicatedObjectsInStreams

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 98 · prototype

```
void UE::MultiUserClient::Replication::SMultiClientView::EnumerateReplicatedObjectsInStreams(TFunctionRef<void (const FSoftObjectPath &)> Consumer) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139136)

Комментарий исходника

```
Calls Consumer for each object path that is in a stream - independent of whether it is being replicated or not.
```

<a id="sym-139160"></a>

## UE::MultiUserClient::Replication::SMultiClientView::RebuildClientSubscriptions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 100 · prototype

```
void UE::MultiUserClient::Replication::SMultiClientView::RebuildClientSubscriptions()
```

[Разбор связанной реализации](symbols-0140.md#sym-139139)

<a id="sym-139161"></a>

## UE::MultiUserClient::Replication::SMultiClientView::CleanClientSubscriptions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 101 · prototype

```
void UE::MultiUserClient::Replication::SMultiClientView::CleanClientSubscriptions() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139141)

<a id="sym-139162"></a>

## UE::MultiUserClient::Replication::SMultiClientView::RefreshUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 102 · prototype

```
void UE::MultiUserClient::Replication::SMultiClientView::RefreshUI() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139143)

<a id="sym-139163"></a>

## UE::MultiUserClient::Replication::SMultiClientView::ExtendObjectContextMenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 105 · prototype

```
void UE::MultiUserClient::Replication::SMultiClientView::ExtendObjectContextMenu(FMenuBuilder & MenuBuilder,TConstArrayView<TSoftObjectPtr<>> ContextObjects) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139144)

Комментарий исходника

```
Adds additional entries to the context menu for the object tree view.
```

<a id="sym-139164"></a>

## UE::MultiUserClient::Replication::SMultiClientView::ShouldDisplayObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 107 · prototype

```
bool UE::MultiUserClient::Replication::SMultiClientView::ShouldDisplayObject(const FSoftObjectPath & Object) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139145)

Комментарий исходника

```
Decides whether the object should be displayed: do not show it if it's not in the editor world.
```

<a id="sym-139165"></a>

## UE::MultiUserClient::Replication::SMultiClientView::MakeObjectRowOverlayWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 110 · prototype

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SMultiClientView::MakeObjectRowOverlayWidget(const ConcertSharedSlate::FReplicatedObjectData & ReplicatedObjectData) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139146)

Комментарий исходника

```
Creates the widget that overlays actor rows.
```

<a id="sym-139166"></a>

## UE::MultiUserClient::Replication::SMultiClientView::OnPreAddObjectsFromComboButton

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 113 · function

```
void UE::MultiUserClient::Replication::SMultiClientView::OnPreAddObjectsFromComboButton(TArrayView<const ConcertSharedSlate::FSelectableObjectInfo>) const
```

Передаёт управление EnableObjectExtensionOnAdd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает EnableObjectExtensionOnAdd()
```

<a id="sym-139167"></a>

## UE::MultiUserClient::Replication::SMultiClientView::OnPostAddObjectsFromComboButton

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 114 · function

```
void UE::MultiUserClient::Replication::SMultiClientView::OnPostAddObjectsFromComboButton(TArrayView<const ConcertSharedSlate::FSelectableObjectInfo>) const
```

Передаёт управление DisableObjectExtensionOnAdd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает DisableObjectExtensionOnAdd()
```

<a id="sym-139168"></a>

## UE::MultiUserClient::Replication::SMultiClientView::HandleDroppedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 117 · prototype

```
void UE::MultiUserClient::Replication::SMultiClientView::HandleDroppedObjects(TConstArrayView<UObject * > DroppedObjects) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139147)

Комментарий исходника

```
Called when objects are dropped into the view.
```

<a id="sym-139169"></a>

## UE::MultiUserClient::Replication::SMultiClientView::EnableObjectExtensionOnAdd

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 120 · prototype

```
void UE::MultiUserClient::Replication::SMultiClientView::EnableObjectExtensionOnAdd() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139150)

Комментарий исходника

```
Enables adding common properties and subobjects when an object is added to replication.
```

<a id="sym-139170"></a>

## UE::MultiUserClient::Replication::SMultiClientView::DisableObjectExtensionOnAdd

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SMultiClientView.h, строка 122 · prototype

```
void UE::MultiUserClient::Replication::SMultiClientView::DisableObjectExtensionOnAdd() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139151)

Комментарий исходника

```
Stops adding common properties and subobjects when an object is added to replication.
```

<a id="sym-139171"></a>

## UE::MultiUserClient::Replication::SObjectOverlayRow::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SObjectOverlayRow.cpp, строка 18 · function

```
void UE::MultiUserClient::Replication::SObjectOverlayRow::Construct(const FArguments & InArgs,const FSoftObjectPath & InRootObject,const TSharedRef<ConcertSharedSlate::IMultiReplicationStreamEditor> & InStreamEditor)
```

AST · строки 18–38

```
24 Записывает в RootObject значение InRootObject
25 Записывает в StreamEditor значение InStreamEditor
26 Операция — ChildSlot [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton") .IsEnabled(this, &SObjectOverlayRow::IsBinIconEnabled) .ToolTipText(this, &SObjectOverlayRow::GetBinIconToolTipText) .OnClicked(this, &SObjectOverlayRow::OnPressBinIcon) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ]
```

<a id="sym-139172"></a>

## UE::MultiUserClient::Replication::SObjectOverlayRow::OnPressBinIcon

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SObjectOverlayRow.cpp, строка 40 · function

```
FReply UE::MultiUserClient::Replication::SObjectOverlayRow::OnPressBinIcon() const
```

AST · строки 40–59

```
42 Объявляет — ConcertSharedSlate::IEditableReplicationStreamModel& ConsolidatedModel = StreamEditor->GetConsolidatedModel();
45 Объявляет — TArray<FSoftObjectPath> ObjectAndChildren = { RootObject };
46 Вызывает ConsolidatedModel.ForEachReplicatedObject([this, &ObjectAndChildren](const FSoftObjectPath& ReplicatedObject) { // ReplicatedObject is a child of a deleted object if the path before it contains one of the deleted objects const bool bIsChildOfDeletedObject = ReplicatedObject.ToString().Contains(RootObject.ToString()); if (bIsChildOfDeletedObject) { ObjectAndChildren.Add(ReplicatedObject); } return EBreakBehavior::Continue; })
57 Вызывает ConsolidatedModel.RemoveObjects(ObjectAndChildren)
58 Возвращает FReply::Handled()
```

<a id="sym-139173"></a>

## UE::MultiUserClient::Replication::SObjectOverlayRow::OnPressBinIcon::__anon9e3a5c3b0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SObjectOverlayRow.cpp, строка 47 · function

```
UE::MultiUserClient::Replication::SObjectOverlayRow::OnPressBinIcon::__anon9e3a5c3b0102(const FSoftObjectPath& ReplicatedObject)
```

Лямбда AST · строки 47–55

```
46 Захват лямбды — [this, &ObjectAndChildren]
49 Объявляет — const bool bIsChildOfDeletedObject = ReplicatedObject.ToString().Contains(RootObject.ToString());
50 Если (bIsChildOfDeletedObject)
52   Вызывает ObjectAndChildren.Add(ReplicatedObject)
54 Возвращает EBreakBehavior::Continue
```

<a id="sym-139174"></a>

## UE::MultiUserClient::Replication::SObjectOverlayRow::GetBinIconToolTipText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SObjectOverlayRow.cpp, строка 61 · function

```
FText UE::MultiUserClient::Replication::SObjectOverlayRow::GetBinIconToolTipText() const
```

AST · строки 61–66

```
63 Возвращает IsBinIconEnabled() ? LOCTEXT("ToolTipText.Enabled", "Removes actor and its subobjects") : LOCTEXT("ToolTipText.Disabled", "The properties are not editable.\nContent assigned to offline clients can not be edited until the clients rejoin.")
```

<a id="sym-139175"></a>

## UE::MultiUserClient::Replication::SObjectOverlayRow::IsBinIconEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SObjectOverlayRow.cpp, строка 68 · function

```
bool UE::MultiUserClient::Replication::SObjectOverlayRow::IsBinIconEnabled() const
```

AST · строки 68–84

```
70 Объявляет — using namespace ConcertSharedSlate;
72 Объявляет — const TSet<TSharedRef<IEditableReplicationStreamModel>> Models = StreamEditor->GetMultiStreamModel().GetEditableStreams();
73 Возвращает Algo::AnyOf(Models, [this](const TSharedRef<IEditableReplicationStreamModel>& EditableModel) { bool bContainsObject = false; EditableModel->ForEachReplicatedObject([this, &bContainsObject](const FSoftObjectPath& ReplicatedObject) { // ReplicatedObject is a child of a deleted object if the path before it contains one of the deleted objects bContainsObject = ReplicatedObject.ToString().Contains(RootObject.ToString()); return bContainsObject ? EBreakBehavior::Break : EBreakBehavior::Continue; }); return bContainsObject; })
```

<a id="sym-139176"></a>

## UE::MultiUserClient::Replication::SObjectOverlayRow::IsBinIconEnabled::__anon9e3a5c3b0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SObjectOverlayRow.cpp, строка 74 · function

```
UE::MultiUserClient::Replication::SObjectOverlayRow::IsBinIconEnabled::__anon9e3a5c3b0202(const TSharedRef<IEditableReplicationStreamModel>& EditableModel)
```

Лямбда AST · строки 74–83

```
73 Захват лямбды — [this]
75 Объявляет — bool bContainsObject = false;
76 Вызывает EditableModel->ForEachReplicatedObject([this, &bContainsObject](const FSoftObjectPath& ReplicatedObject) { // ReplicatedObject is a child of a deleted object if the path before it contains one of the deleted objects bContainsObject = ReplicatedObject.ToString().Contains(RootObject.ToString()); return bContainsObject ? EBreakBehavior::Break : EBreakBehavior::Continue; })
82 Возвращает bContainsObject
```

<a id="sym-139177"></a>

## UE::MultiUserClient::Replication::SObjectOverlayRow::IsBinIconEnabled::__anon9e3a5c3b0202::__anon9e3a5c3b0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SObjectOverlayRow.cpp, строка 77 · function

```
UE::MultiUserClient::Replication::SObjectOverlayRow::IsBinIconEnabled::__anon9e3a5c3b0202::__anon9e3a5c3b0302(const FSoftObjectPath& ReplicatedObject)
```

Лямбда AST · строки 77–81

```
76 Захват лямбды — [this, &bContainsObject]
79 Записывает в bContainsObject значение ReplicatedObject.ToString().Contains(RootObject.ToString())
80 Возвращает bContainsObject ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-139178"></a>

## UE::MultiUserClient::Replication::SObjectOverlayRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SObjectOverlayRow.h, строка 20 · function

```
UE::MultiUserClient::Replication::SObjectOverlayRow::SLATE_BEGIN_ARGS(SObjectOverlayRow)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-139179"></a>

## UE::MultiUserClient::Replication::SObjectOverlayRow::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SObjectOverlayRow.h, строка 21 · prototype

```
UE::MultiUserClient::Replication::SObjectOverlayRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-139180"></a>

## UE::MultiUserClient::Replication::SObjectOverlayRow::OnPressBinIcon

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SObjectOverlayRow.h, строка 37 · prototype

```
FReply UE::MultiUserClient::Replication::SObjectOverlayRow::OnPressBinIcon() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139172)

Комментарий исходника

```
Called when the delete icon over an actor is pressed. Clears the entire hierarchy.
```

<a id="sym-139181"></a>

## UE::MultiUserClient::Replication::SObjectOverlayRow::GetBinIconToolTipText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SObjectOverlayRow.h, строка 39 · prototype

```
FText UE::MultiUserClient::Replication::SObjectOverlayRow::GetBinIconToolTipText() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139174)

<a id="sym-139182"></a>

## UE::MultiUserClient::Replication::SObjectOverlayRow::IsBinIconEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/SObjectOverlayRow.h, строка 40 · prototype

```
bool UE::MultiUserClient::Replication::SObjectOverlayRow::IsBinIconEnabled() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139175)

<a id="sym-139183"></a>

## UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::FAllOfflineClientsSelectionModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOfflineClientsSelectionModel.cpp, строка 9 · function

```
UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::FAllOfflineClientsSelectionModel(FOfflineClientManager & InClientManager)
```

AST · строки 9–13

```
10 Инициализирует — : ClientManager(InClientManager)
12 Вызывает ClientManager.OnClientsChanged().AddRaw(this, &FAllOfflineClientsSelectionModel::OnClientsChanged)
```

<a id="sym-139184"></a>

## UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::~FAllOfflineClientsSelectionModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOfflineClientsSelectionModel.cpp, строка 15 · function

```
UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::~FAllOfflineClientsSelectionModel()
```

AST · строки 15–18

```
17 Вызывает ClientManager.OnClientsChanged().RemoveAll(this)
```

<a id="sym-139185"></a>

## UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::ForEachItem

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOfflineClientsSelectionModel.cpp, строка 20 · function

```
void UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::ForEachItem(TFunctionRef<EBreakBehavior (FOfflineClient &)> ProcessClient) const
```

AST · строки 20–23

```
22 Вызывает ClientManager.ForEachClient([&ProcessClient](FOfflineClient& Client){ return ProcessClient(Client); })
```

<a id="sym-139186"></a>

## UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::ForEachItem::__anonf33699b10102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOfflineClientsSelectionModel.cpp, строка 22 · function

```
UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::ForEachItem::__anonf33699b10102(FOfflineClient& Client)
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — [&ProcessClient]
22 Возвращает ProcessClient(Client)
```

<a id="sym-139187"></a>

## UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::OnClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOfflineClientsSelectionModel.cpp, строка 25 · function

```
void UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::OnClientsChanged()
```

Передаёт управление OnSelectionChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает OnSelectionChangedDelegate.Broadcast()
```

<a id="sym-139188"></a>

## UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::FAllOfflineClientsSelectionModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOfflineClientsSelectionModel.h, строка 20 · prototype

```
UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::FAllOfflineClientsSelectionModel(FOfflineClientManager & InClientManager UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-139189"></a>

## UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::ForEachItem

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOfflineClientsSelectionModel.h, строка 24 · prototype

```
void UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::ForEachItem(TFunctionRef<EBreakBehavior (FOfflineClient &)> ProcessClient) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139185)

Комментарий исходника

```
~ Begin IOfflineClientSelectionModel Interface
```

<a id="sym-139190"></a>

## UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::OnSelectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOfflineClientsSelectionModel.h, строка 25 · function

```
FOnSelectionChanged & UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::OnSelectionChanged()
```

Границы Ctags · строки 25–25

```
25 Возвращает OnSelectionChangedDelegate
```

<a id="sym-139191"></a>

## UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::OnClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOfflineClientsSelectionModel.h, строка 36 · prototype

```
void UE::MultiUserClient::Replication::FAllOfflineClientsSelectionModel::OnClientsChanged()
```

[Разбор связанной реализации](symbols-0140.md#sym-139187)

<a id="sym-139192"></a>

## UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::FAllOnlineClientsSelectionModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOnlineClientsSelectionModel.cpp, строка 9 · function

```
UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::FAllOnlineClientsSelectionModel(FOnlineClientManager & InClientManager)
```

AST · строки 9–13

```
10 Инициализирует — : ClientManager(InClientManager)
12 Вызывает ClientManager.OnRemoteClientsChanged().AddRaw(this, &FAllOnlineClientsSelectionModel::OnRemoteClientsChanged)
```

<a id="sym-139193"></a>

## UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::~FAllOnlineClientsSelectionModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOnlineClientsSelectionModel.cpp, строка 15 · function

```
UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::~FAllOnlineClientsSelectionModel()
```

AST · строки 15–18

```
17 Вызывает ClientManager.OnRemoteClientsChanged().RemoveAll(this)
```

<a id="sym-139194"></a>

## UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::ForEachItem

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOnlineClientsSelectionModel.cpp, строка 20 · function

```
void UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::ForEachItem(TFunctionRef<EBreakBehavior (FOnlineClient &)> ProcessClient) const
```

Передаёт управление ClientManager.ForEachClient с аргументами ProcessClient. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает ClientManager.ForEachClient(ProcessClient)
```

<a id="sym-139195"></a>

## UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::OnRemoteClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOnlineClientsSelectionModel.cpp, строка 25 · function

```
void UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::OnRemoteClientsChanged()
```

Передаёт управление OnSelectionChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает OnSelectionChangedDelegate.Broadcast()
```

<a id="sym-139196"></a>

## UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::FAllOnlineClientsSelectionModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOnlineClientsSelectionModel.h, строка 19 · prototype

```
UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::FAllOnlineClientsSelectionModel(FOnlineClientManager & InClientManager UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-139197"></a>

## UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::ForEachItem

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOnlineClientsSelectionModel.h, строка 23 · prototype

```
void UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::ForEachItem(TFunctionRef<EBreakBehavior (FOnlineClient &)> ProcessClient) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139194)

Комментарий исходника

```
~ Begin IOnlineClientSelectionModel Interface
```

<a id="sym-139198"></a>

## UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::OnSelectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOnlineClientsSelectionModel.h, строка 24 · function

```
FOnSelectionChanged & UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::OnSelectionChanged()
```

Границы Ctags · строки 24–24

```
24 Возвращает OnSelectionChangedDelegate
```

<a id="sym-139199"></a>

## UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::OnRemoteClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/AllOnlineClientsSelectionModel.h, строка 35 · prototype

```
void UE::MultiUserClient::Replication::FAllOnlineClientsSelectionModel::OnRemoteClientsChanged()
```

[Разбор связанной реализации](symbols-0140.md#sym-139195)

<a id="sym-139200"></a>

## UE::MultiUserClient::Replication::ISelectionModel::ForEachItem

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/ISelectionModel.h, строка 21 · prototype

```
void UE::MultiUserClient::Replication::ISelectionModel::ForEachItem(TFunctionRef<EBreakBehavior (TItemType &)> ProcessItem) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139201"></a>

## UE::MultiUserClient::Replication::ISelectionModel::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/ISelectionModel.h, строка 23 · prototype

```
UE::MultiUserClient::Replication::ISelectionModel::DECLARE_MULTICAST_DELEGATE(FOnSelectionChanged)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-139202"></a>

## UE::MultiUserClient::Replication::ISelectionModel::OnSelectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/ISelectionModel.h, строка 25 · prototype

```
FOnSelectionChanged & UE::MultiUserClient::Replication::ISelectionModel::OnSelectionChanged()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139203"></a>

## UE::MultiUserClient::Replication::ISelectionModel::~ISelectionModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/Selection/ISelectionModel.h, строка 27 · prototype

```
UE::MultiUserClient::Replication::ISelectionModel::~ISelectionModel()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-139204"></a>

## UE::MultiUserClient::Replication::FMultiViewOptions::ShouldShowOfflineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/ViewOptions/MultiViewOptions.h, строка 14 · function

```
bool UE::MultiUserClient::Replication::FMultiViewOptions::ShouldShowOfflineClients() const
```

AST · строки 14–14

```
14 Возвращает bShowOfflineClients
```

<a id="sym-139205"></a>

## UE::MultiUserClient::Replication::FMultiViewOptions::SetShouldShowOfflineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/ViewOptions/MultiViewOptions.h, строка 15 · function

```
void UE::MultiUserClient::Replication::FMultiViewOptions::SetShouldShowOfflineClients(bool bValue)
```

AST · строки 15–22

```
17 Если (bShowOfflineClients != bValue)
19   Записывает в bShowOfflineClients значение bValue
20   Вызывает OnOptionsChangedDelegate.Broadcast()
```

<a id="sym-139206"></a>

## UE::MultiUserClient::Replication::FMultiViewOptions::ToggleShouldShowOfflineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/ViewOptions/MultiViewOptions.h, строка 23 · function

```
void UE::MultiUserClient::Replication::FMultiViewOptions::ToggleShouldShowOfflineClients()
```

AST · строки 23–23

```
23 Вызывает SetShouldShowOfflineClients(!ShouldShowOfflineClients())
```

<a id="sym-139207"></a>

## UE::MultiUserClient::Replication::FMultiViewOptions::OnOptionsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/ViewOptions/MultiViewOptions.h, строка 26 · function

```
FSimpleMulticastDelegate & UE::MultiUserClient::Replication::FMultiViewOptions::OnOptionsChanged()
```

Границы Ctags · строки 26–26

```
26 Возвращает OnOptionsChangedDelegate
```

<a id="sym-139208"></a>

## UE::MultiUserClient::Replication::SMultiViewOptions::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/ViewOptions/SMultiViewOptions.cpp, строка 16 · function

```
void UE::MultiUserClient::Replication::SMultiViewOptions::Construct(const FArguments & InArgs,FMultiViewOptions & InViewOptions)
```

AST · строки 16–32

```
18 Записывает в ViewOptions значение &InViewOptions
19 Операция — ChildSlot [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") // Use the tool bar item style for this button .OnGetMenuContent(this, &SMultiViewOptions::GetViewButtonContent) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ]
```

<a id="sym-139209"></a>

## UE::MultiUserClient::Replication::SMultiViewOptions::GetViewButtonContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/ViewOptions/SMultiViewOptions.cpp, строка 34 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SMultiViewOptions::GetViewButtonContent() const
```

AST · строки 34–52

```
36 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
38 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowOfflineClients.Label", "Show offline clients"), LOCTEXT("ShowOfflineClients.ToolTipText", "Controls whether properties for clients rejoining the session are displayed."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]{ ViewOptions->ToggleShouldShowOfflineClients(); }), FCanExecuteAction::CreateLambda([]{ return true; }), FIsActionChecked::CreateLambda([this]{ return ViewOptions->ShouldShowOfflineClients(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
51 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-139210"></a>

## UE::MultiUserClient::Replication::SMultiViewOptions::GetViewButtonContent::__anon5f1f6cf20102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/ViewOptions/SMultiViewOptions.cpp, строка 43 · function

```
UE::MultiUserClient::Replication::SMultiViewOptions::GetViewButtonContent::__anon5f1f6cf20102
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [this]
43 Вызывает ViewOptions->ToggleShouldShowOfflineClients()
```

<a id="sym-139211"></a>

## UE::MultiUserClient::Replication::SMultiViewOptions::GetViewButtonContent::__anon5f1f6cf20202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/ViewOptions/SMultiViewOptions.cpp, строка 44 · function

```
UE::MultiUserClient::Replication::SMultiViewOptions::GetViewButtonContent::__anon5f1f6cf20202
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Возвращает true
```

<a id="sym-139212"></a>

## UE::MultiUserClient::Replication::SMultiViewOptions::GetViewButtonContent::__anon5f1f6cf20302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/ViewOptions/SMultiViewOptions.cpp, строка 45 · function

```
UE::MultiUserClient::Replication::SMultiViewOptions::GetViewButtonContent::__anon5f1f6cf20302
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [this]
45 Возвращает ViewOptions->ShouldShowOfflineClients()
```

<a id="sym-139213"></a>

## UE::MultiUserClient::Replication::SMultiViewOptions::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/ViewOptions/SMultiViewOptions.h, строка 18 · function

```
UE::MultiUserClient::Replication::SMultiViewOptions::SLATE_BEGIN_ARGS(SMultiViewOptions)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-139214"></a>

## UE::MultiUserClient::Replication::SMultiViewOptions::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/ViewOptions/SMultiViewOptions.h, строка 19 · prototype

```
UE::MultiUserClient::Replication::SMultiViewOptions::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-139215"></a>

## UE::MultiUserClient::Replication::SMultiViewOptions::GetViewButtonContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/Multi/ViewOptions/SMultiViewOptions.h, строка 33 · prototype

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SMultiViewOptions::GetViewButtonContent() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139209)

Комментарий исходника

```
@return The menu content for the combo button
```

<a id="sym-139216"></a>

## UE::MultiUserClient::Replication::Private::PrebuildOptions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/AllRootPropertiesSource.cpp, строка 9 · function

```
TArray<FUserSelectableProperty> UE::MultiUserClient::Replication::Private::PrebuildOptions(const ConcertSharedSlate::FObjectGroup & ObjectGroup,UClass & SharedClass)
```

AST · строки 9–35

```
11 Объявляет — TMap<FConcertPropertyChain, TArray<FConcertPropertyChain>> RootToChildren;
13 Вызывает ConcertClientSharedSlate::FReplicatablePropertySource(&SharedClass) .EnumerateProperties([&RootToChildren](const ConcertSharedSlate::FPropertyInfo& Info) { const FConcertPropertyChain& Property = Info.Property; if (Info.Property.IsRootProperty()) { RootToChildren.Add(Info.Property); } else { RootToChildren[Info.Property.GetRootParent()].Add(Info.Property); } return EBreakBehavior::Continue; })
28 Объявляет — TArray<FUserSelectableProperty> Result;
29 Перебор — for (TPair<FConcertPropertyChain, TArray<FConcertPropertyChain>>& Pair : RootToChildren)
31   Вызывает Pair.Value.Add(Pair.Key)
32   Вызывает Result.Emplace(ObjectGroup, MoveTemp(Pair.Key), MoveTemp(Pair.Value))
34 Возвращает Result
```

<a id="sym-139217"></a>

## UE::MultiUserClient::Replication::Private::PrebuildOptions::__anon7e3695120102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/AllRootPropertiesSource.cpp, строка 15 · function

```
UE::MultiUserClient::Replication::Private::PrebuildOptions::__anon7e3695120102(const ConcertSharedSlate::FPropertyInfo& Info)
```

Лямбда AST · строки 15–26

```
14 Захват лямбды — [&RootToChildren]
16 Объявляет — const FConcertPropertyChain& Property = Info.Property;
17 Если (Info.Property.IsRootProperty())
19   Вызывает RootToChildren.Add(Info.Property)
21 Иначе
23   Вызывает RootToChildren[Info.Property.GetRootParent()].Add(Info.Property)
25 Возвращает EBreakBehavior::Continue
```

<a id="sym-139218"></a>

## UE::MultiUserClient::Replication::FAllRootPropertiesSource::FAllRootPropertiesSource

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/AllRootPropertiesSource.cpp, строка 38 · function

```
UE::MultiUserClient::Replication::FAllRootPropertiesSource::FAllRootPropertiesSource(ConcertSharedSlate::FBaseDisplayInfo BaseDisplayInfo,const ConcertSharedSlate::FObjectGroup & ObjectGroup,UClass & SharedClass)
```

AST · строки 38–41

```
39 Инициализирует — : BaseDisplayInfo(BaseDisplayInfo) , Options(Private::PrebuildOptions(ObjectGroup, SharedClass))
41 Пустое тело функции.
```

<a id="sym-139219"></a>

## UE::MultiUserClient::Replication::FAllRootPropertiesSource::GetDisplayInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/AllRootPropertiesSource.cpp, строка 43 · function

```
ConcertSharedSlate::FSourceDisplayInfo UE::MultiUserClient::Replication::FAllRootPropertiesSource::GetDisplayInfo() const
```

AST · строки 43–46

```
45 Возвращает { { BaseDisplayInfo }, ConcertSharedSlate::ESourceType::ShowAsToggleButtonList }
```

<a id="sym-139220"></a>

## UE::MultiUserClient::Replication::FAllRootPropertiesSource::EnumerateSelectableItems

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/AllRootPropertiesSource.cpp, строка 48 · function

```
void UE::MultiUserClient::Replication::FAllRootPropertiesSource::EnumerateSelectableItems(TFunctionRef<EBreakBehavior (const FUserSelectableProperty & SelectableOption)> Delegate) const
```

AST · строки 48–57

```
50 Перебор — for (const FUserSelectableProperty& Option : Options)
52   Если (Delegate(Option) == EBreakBehavior::Break)
54     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-139221"></a>

## UE::MultiUserClient::Replication::FAllRootPropertiesSource::FAllRootPropertiesSource

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/AllRootPropertiesSource.h, строка 23 · prototype

```
UE::MultiUserClient::Replication::FAllRootPropertiesSource::FAllRootPropertiesSource(ConcertSharedSlate::FBaseDisplayInfo BaseDisplayInfo,const ConcertSharedSlate::FObjectGroup & ObjectGroup,UClass & SharedClass)
```

[Разбор связанной реализации](symbols-0140.md#sym-139218)

<a id="sym-139222"></a>

## UE::MultiUserClient::Replication::FAllRootPropertiesSource::GetDisplayInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/AllRootPropertiesSource.h, строка 29 · prototype

```
ConcertSharedSlate::FSourceDisplayInfo UE::MultiUserClient::Replication::FAllRootPropertiesSource::GetDisplayInfo() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139219)

Комментарий исходника

```
~ Begin IPropertyItemSource Interface
```

<a id="sym-139223"></a>

## UE::MultiUserClient::Replication::FAllRootPropertiesSource::EnumerateSelectableItems

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/AllRootPropertiesSource.h, строка 30 · prototype

```
void UE::MultiUserClient::Replication::FAllRootPropertiesSource::EnumerateSelectableItems(TFunctionRef<EBreakBehavior (const FUserSelectableProperty & SelectableOption)> Delegate) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139220)

<a id="sym-139224"></a>

## UE::MultiUserClient::Replication::FUserSelectableProperty::FUserSelectableProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/IPropertyItemSource.h, строка 22 · function

```
UE::MultiUserClient::Replication::FUserSelectableProperty::FUserSelectableProperty(ConcertSharedSlate::FObjectGroup ObjectGroup,FConcertPropertyChain Property,TArray<FConcertPropertyChain> PropertiesToAdd)
```

AST · строки 22–26

```
23 Инициализирует — : ObjectGroup(MoveTemp(ObjectGroup)) , RootProperty(MoveTemp(Property)) , PropertiesToAdd(MoveTemp(PropertiesToAdd))
26 Пустое тело функции.
```

<a id="sym-139225"></a>

## UE::MultiUserClient::Replication::FRootPropertySourceModel::FRootPropertySourceModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/RootPropertySourceModel.cpp, строка 14 · function

```
UE::MultiUserClient::Replication::FRootPropertySourceModel::FRootPropertySourceModel(FGetObjectDisplayString InGetObjectDisplayStringDelegate)
```

AST · строки 14–18

```
15 Инициализирует — : GetObjectDisplayStringDelegate(MoveTemp(InGetObjectDisplayStringDelegate))
17 Вызывает check(GetObjectDisplayStringDelegate.IsBound())
```

<a id="sym-139226"></a>

## UE::MultiUserClient::Replication::FRootPropertySourceModel::RefreshSelectableProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/RootPropertySourceModel.cpp, строка 20 · function

```
void UE::MultiUserClient::Replication::FRootPropertySourceModel::RefreshSelectableProperties(TConstArrayView<ConcertSharedSlate::FObjectGroup> DisplayedObjectGroups)
```

AST · строки 20–43

```
22 Вызывает PerObjectGroup_AllPropertiesSources.Empty(DisplayedObjectGroups.Num())
24 Перебор — for (const ConcertSharedSlate::FObjectGroup& Group : DisplayedObjectGroups)
26   Объявляет — const UObject* Object = Group.Group.IsEmpty() ? nullptr : Group.Group[0].Get();
27   Если (!ensure(Object))
29     Переходит к следующей итерации — continue;
32   Объявляет — UClass* Class = Object->GetClass();
33   Объявляет — const FText Label = GetObjectDisplayStringDelegate.Execute(Group.Group[0]);
34   Объявляет — const ConcertSharedSlate::FBaseDisplayInfo DisplayInfo { Label, FText::Format(LOCTEXT("ToolTipFmt", "Edit properties for {0}"), Label), FSlateIconFinder::FindIconForClass(Class) };
41   Вызывает PerObjectGroup_AllPropertiesSources.Add(MakeShared<FAllRootPropertiesSource>(DisplayInfo, Group, *Class))
```

<a id="sym-139227"></a>

## UE::MultiUserClient::Replication::FRootPropertySourceModel::FRootPropertySourceModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/RootPropertySourceModel.h, строка 24 · prototype

```
UE::MultiUserClient::Replication::FRootPropertySourceModel::FRootPropertySourceModel(FGetObjectDisplayString InGetObjectDisplayStringDelegate)
```

[Разбор связанной реализации](symbols-0140.md#sym-139225)

<a id="sym-139228"></a>

## UE::MultiUserClient::Replication::FRootPropertySourceModel::RefreshSelectableProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/RootPropertySourceModel.h, строка 27 · prototype

```
void UE::MultiUserClient::Replication::FRootPropertySourceModel::RefreshSelectableProperties(TConstArrayView<ConcertSharedSlate::FObjectGroup> DisplayedObjectGroups)
```

[Разбор связанной реализации](symbols-0140.md#sym-139226)

Комментарий исходника

```
Refreshes the properties that the user can select given the objects currently displayed in the bottom view.
```

<a id="sym-139229"></a>

## UE::MultiUserClient::Replication::FRootPropertySourceModel::GetPerObjectGroup_AllPropertiesSources

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/RootPropertySourceModel.h, строка 30 · function

```
const TArray<TSharedRef<IPropertyItemSource>> & UE::MultiUserClient::Replication::FRootPropertySourceModel::GetPerObjectGroup_AllPropertiesSources() const
```

Границы Ctags · строки 30–30

```
30 Возвращает PerObjectGroup_AllPropertiesSources
```

<a id="sym-139230"></a>

## UE::MultiUserClient::Replication::Private::IsSelected

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.cpp, строка 19 · function

```
bool UE::MultiUserClient::Replication::Private::IsSelected(const FUserPropertySelector & UserSelection,const FUserSelectableProperty & Property)
```

AST · строки 19–25

```
21 Возвращает Algo::AllOf(Property.ObjectGroup.Group, [&UserSelection, &Property](const TSoftObjectPtr<>& Object) { return UserSelection.IsPropertySelected(Object.GetUniqueID(), Property.RootProperty); })
```

<a id="sym-139231"></a>

## UE::MultiUserClient::Replication::Private::IsSelected::__anon1ab6bfc10102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.cpp, строка 22 · function

```
UE::MultiUserClient::Replication::Private::IsSelected::__anon1ab6bfc10102(const TSoftObjectPtr<>& Object)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — [&UserSelection, &Property]
23 Возвращает UserSelection.IsPropertySelected(Object.GetUniqueID(), Property.RootProperty)
```

<a id="sym-139232"></a>

## UE::MultiUserClient::Replication::Private::ToggleSelection

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.cpp, строка 27 · function

```
void UE::MultiUserClient::Replication::Private::ToggleSelection(FUserPropertySelector & UserSelection,const FUserSelectableProperty & Property)
```

AST · строки 27–43

```
29 Объявляет — const bool bIsSelected = IsSelected(UserSelection, Property);
30 Перебор — for (const TSoftObjectPtr<>& SoftObjectPtr : Property.ObjectGroup.Group)
32   Объявляет — UObject* Object = SoftObjectPtr.Get();
33   Если (bIsSelected)
35     Вызывает UserSelection.RemoveUserSelectedProperties(Object, Property.PropertiesToAdd)
37   Иначе
39     Вызывает UserSelection.AddUserSelectedProperties(Object, Property.PropertiesToAdd)
```

<a id="sym-139233"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.cpp, строка 46 · function

```
void UE::MultiUserClient::Replication::SPropertySelectionComboButton::Construct(const FArguments & InArgs,FUserPropertySelector & InPropertySelector)
```

AST · строки 46–58

```
48 Записывает в PropertySelector значение &InPropertySelector
49 Записывает в PropertySourceModel значение MakeUnique<FRootPropertySourceModel>(InArgs._GetObjectDisplayString)
51 Операция — ChildSlot [ SNew(SPositiveActionButton) .Text(LOCTEXT("Edit.Label", "Edit")) .ToolTipText(LOCTEXT("Edit.ToolTip", "Select properties you want to work with")) .OnGetMenuContent(this, &SPropertySelectionComboButton::MakeMenu) ]
```

<a id="sym-139234"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::RefreshSelectableProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.cpp, строка 60 · function

```
void UE::MultiUserClient::Replication::SPropertySelectionComboButton::RefreshSelectableProperties(TConstArrayView<ConcertSharedSlate::FObjectGroup> DisplayedObjectGroups) const
```

Передаёт управление PropertySourceModel->RefreshSelectableProperties с аргументами DisplayedObjectGroups. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает PropertySourceModel->RefreshSelectableProperties(DisplayedObjectGroups)
```

<a id="sym-139235"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::MakeMenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.cpp, строка 65 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SPropertySelectionComboButton::MakeMenu() const
```

AST · строки 65–90

```
67 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
68 Объявляет — const FModelBuilder::FItemPickerArgs PickerArgs = MakePickerArguments();
70 Вызывает MenuBuilder.AddSeparator()
71 Вызывает MenuBuilder.AddWidget( SNew(SBox) .Padding(3.f) [ SNew(STextBlock) .Text(LOCTEXT("Instructions", "Add a property you want to replicate here.")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ], FText::GetEmpty() )
82 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("Section.AllProperties", "All Properties"))
83 Перебор — for (const TSharedRef<IPropertyItemSource>& ItemSource : PropertySourceModel->GetPerObjectGroup_AllPropertiesSources())
85   Вызывает FModelBuilder::AddOptionToMenu(ItemSource, PickerArgs, MenuBuilder)
87 Вызывает MenuBuilder.EndSection()
89 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-139236"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::MakePickerArguments

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.cpp, строка 92 · function

```
ConcertSharedSlate::FSourceModelBuilders<FUserSelectableProperty>::FItemPickerArgs UE::MultiUserClient::Replication::SPropertySelectionComboButton::MakePickerArguments() const
```

AST · строки 92–116

```
94 Возвращает FModelBuilder::FItemPickerArgs ( FModelBuilder::FOnItemsSelected::CreateSP(this, &SPropertySelectionComboButton::OnItemsSelected), FModelBuilder::FGetItemDisplayString::CreateLambda([](const FUserSelectableProperty& Item) -> FString { UObject* Object = Item.ObjectGroup.Group.IsEmpty() ? nullptr : Item.ObjectGroup.Group[0].Get(); if (!Object) { return TEXT("Unknown object"); } const FProperty* Property = Item.RootProperty.ResolveProperty(*Object->GetClass()); return Property ? Property->GetDisplayNameText().ToString() : TEXT("Unknown property"); }), FModelBuilder::FGetItemIcon{}, FModelBuilder::FIsItemSelected::CreateLambda([this](const FUserSelectableProperty& Item) { return Private::IsSelected(*PropertySelector, Item); }) )
```

<a id="sym-139237"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::MakePickerArguments::__anon1ab6bfc10202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.cpp, строка 98 · function

```
FString UE::MultiUserClient::Replication::SPropertySelectionComboButton::MakePickerArguments::__anon1ab6bfc10202(const FUserSelectableProperty& Item)
```

Лямбда AST · строки 98–109

```
97 Захват лямбды — []
99 Объявляет — UObject* Object = Item.ObjectGroup.Group.IsEmpty() ? nullptr : Item.ObjectGroup.Group[0].Get();
100 Если (!Object)
102   Возвращает TEXT("Unknown object")
105 Объявляет — const FProperty* Property = Item.RootProperty.ResolveProperty(*Object->GetClass());
106 Возвращает Property ? Property->GetDisplayNameText().ToString() : TEXT("Unknown property")
```

<a id="sym-139238"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::MakePickerArguments::__anon1ab6bfc10302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.cpp, строка 112 · function

```
UE::MultiUserClient::Replication::SPropertySelectionComboButton::MakePickerArguments::__anon1ab6bfc10302(const FUserSelectableProperty& Item)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [this]
113 Возвращает Private::IsSelected(*PropertySelector, Item)
```

<a id="sym-139239"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::OnItemsSelected

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.cpp, строка 118 · function

```
void UE::MultiUserClient::Replication::SPropertySelectionComboButton::OnItemsSelected(TArray<FUserSelectableProperty> Properties) const
```

AST · строки 118–133

```
121 Объявляет — const FText Message = Properties.Num() == 1 ? FText::Format( LOCTEXT("Transaction.SingleFmt", "Change property '{0}'"), FText::FromString(Properties[0].RootProperty.ToString(FConcertPropertyChain::EToStringMethod::LeafProperty)) ) : LOCTEXT("Transaction.Multi", "Change properties");
127 Объявляет — const FScopedTransaction Transaction(Message);
129 Перебор — for (const FUserSelectableProperty& Property : Properties)
131   Вызывает Private::ToggleSelection(*PropertySelector, Property)
```

<a id="sym-139240"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.h, строка 30 · function

```
UE::MultiUserClient::Replication::SPropertySelectionComboButton::SLATE_BEGIN_ARGS(SPropertySelectionComboButton)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-139241"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::SLATE_EVENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.h, строка 32 · prototype

```
UE::MultiUserClient::Replication::SPropertySelectionComboButton::SLATE_EVENT(FGetObjectDisplayString,GetObjectDisplayString)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Gets the display string of objects in the drop-down
```

<a id="sym-139242"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::RefreshSelectableProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.h, строка 42 · prototype

```
void UE::MultiUserClient::Replication::SPropertySelectionComboButton::RefreshSelectableProperties(TConstArrayView<ConcertSharedSlate::FObjectGroup> DisplayedObjectGroups) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139234)

Комментарий исходника

```
Refreshes the properties that the user can select given the objects currently displayed in the bottom view.
```

<a id="sym-139243"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::MakeMenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SPropertySelectionComboButton::MakeMenu() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139235)

Комментарий исходника

```
@return The menu to display when the combo button is clicked
```

<a id="sym-139244"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::MakePickerArguments

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.h, строка 54 · prototype

```
FModelBuilder::FItemPickerArgs UE::MultiUserClient::Replication::SPropertySelectionComboButton::MakePickerArguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-139245"></a>

## UE::MultiUserClient::Replication::SPropertySelectionComboButton::OnItemsSelected

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/PropertySelection/SPropertySelectionComboButton.h, строка 57 · prototype

```
void UE::MultiUserClient::Replication::SPropertySelectionComboButton::OnItemsSelected(TArray<FUserSelectableProperty> Properties) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139239)

Комментарий исходника

```
Handles the user selecting an option in the combo button.
```

<a id="sym-139246"></a>

## UE::MultiUserClient::Replication::Private::LogActorsInPreset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 30 · function

```
void UE::MultiUserClient::Replication::Private::LogActorsInPreset(const UMultiUserReplicationSessionPreset & Preset)
```

AST · строки 30–45

```
32 Объявляет — TStringBuilder<2048> StringBuilder;
33 Вызывает ForEachSavedActorLabel(Preset, [&StringBuilder](const FSoftObjectPath& ActorPath, const FString& Label) { StringBuilder << TEXT("\tLabel=\"") << *Label << TEXT("\", Path=\"") << *ActorPath.ToString() << TEXT("\"\n"); return EBreakBehavior::Continue; })
40 Вызывает UE_LOGF(LogConcert, Warning, "No actors could be mapped to world %ls for preset %ls. Saved actors:\n%ls", GWorld ? *GWorld->GetPathName() : TEXT("none"), *Preset.GetPathName(), *StringBuilder )
```

<a id="sym-139247"></a>

## UE::MultiUserClient::Replication::Private::LogActorsInPreset::__anon713dc6ef0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 35 · function

```
UE::MultiUserClient::Replication::Private::LogActorsInPreset::__anon713dc6ef0102(const FSoftObjectPath& ActorPath, const FString& Label)
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — [&StringBuilder]
36 Операция — StringBuilder << TEXT("\tLabel=\"") << *Label << TEXT("\", Path=\"") << *ActorPath.ToString() << TEXT("\"\n")
37 Возвращает EBreakBehavior::Continue
```

<a id="sym-139248"></a>

## UE::MultiUserClient::Replication::Private::LogPresetErrorsIfNeeded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 47 · function

```
void UE::MultiUserClient::Replication::Private::LogPresetErrorsIfNeeded(const TWeakObjectPtr<const UMultiUserReplicationSessionPreset> & WeakPreset,EReplaceSessionContentErrorCode ErrorCode)
```

AST · строки 47–65

```
52 Объявляет — const UMultiUserReplicationSessionPreset* Preset = WeakPreset.Get();
53 Если (!Preset)
55   Завершает вызов без значения
58 Выбор ветви — switch (ErrorCode)
60   Ветка EReplaceSessionContentErrorCode::NoObjectsFound
61     Вызывает LogActorsInPreset(*Preset)
62     Выходит из ближайшего цикла или switch — break;
63   Ветка default
63     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-139249"></a>

## UE::MultiUserClient::Replication::Private::MakeTitle

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 67 · function

```
FText UE::MultiUserClient::Replication::Private::MakeTitle(const FReplaceSessionContentResult & Result,const FText & PresetText)
```

AST · строки 67–80

```
69 Объявляет — const FText Format = [&Result]() { switch (Result.ErrorCode) { case EReplaceSessionContentErrorCode::Success: return LOCTEXT("ApplyPreset.Title.SuccessFmt", "Applied {0} preset"); case EReplaceSessionContentErrorCode::NoObjectsFound: return LOCTEXT("ApplyPreset.Title.NoObjectsFoundFmt", "No actors matched for {0} preset"); default: return LOCTEXT("ApplyPreset.Title.FailFmt", "Failed to apply {0} preset"); } }();
79 Возвращает FText::Format(Format, PresetText)
```

<a id="sym-139250"></a>

## UE::MultiUserClient::Replication::Private::MakeTitle::__anon713dc6ef0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 70 · function

```
UE::MultiUserClient::Replication::Private::MakeTitle::__anon713dc6ef0202()
```

Лямбда AST · строки 70–77

```
69 Захват лямбды — [&Result]
71 Выбор ветви — switch (Result.ErrorCode)
73   Ветка EReplaceSessionContentErrorCode::Success
73     Возвращает LOCTEXT("ApplyPreset.Title.SuccessFmt", "Applied {0} preset")
74   Ветка EReplaceSessionContentErrorCode::NoObjectsFound
74     Возвращает LOCTEXT("ApplyPreset.Title.NoObjectsFoundFmt", "No actors matched for {0} preset")
75   Ветка default
75     Возвращает LOCTEXT("ApplyPreset.Title.FailFmt", "Failed to apply {0} preset")
```

<a id="sym-139251"></a>

## UE::MultiUserClient::Replication::Private::MakeSubText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 82 · function

```
FText UE::MultiUserClient::Replication::Private::MakeSubText(const FReplaceSessionContentResult & Result)
```

AST · строки 82–96

```
84 Выбор ветви — switch (Result.ErrorCode)
86   Ветка EReplaceSessionContentErrorCode::Success
86     Возвращает FText::GetEmpty()
87   Ветка EReplaceSessionContentErrorCode::NoObjectsFound
87     Возвращает LOCTEXT("ApplyPreset.SubText.NoObjectsFound", "No actors from the preset were found in the world.\n\nCheck the output log to see the actors saved in the preset.")
88   Ветка EReplaceSessionContentErrorCode::NoWorld
88     Возвращает LOCTEXT("ApplyPreset.SubText.NoWorld", "No world instance to remap preset content to.")
89   Ветка EReplaceSessionContentErrorCode::Cancelled
89     Возвращает LOCTEXT("ApplyPreset.SubText.Success", "Disconnected from session.")
90   Ветка EReplaceSessionContentErrorCode::InProgress
90     Возвращает LOCTEXT("ApplyPreset.SubText.InProgress", "Another operation is already in progress.")
91   Ветка EReplaceSessionContentErrorCode::Timeout
91     Возвращает LOCTEXT("ApplyPreset.SubText.Timeout", "Request timed out.")
92   Ветка EReplaceSessionContentErrorCode::FeatureDisabled
92     Возвращает LOCTEXT("ApplyPreset.SubText.FeatureDisabled", "This session does not support presets.")
93   Ветка EReplaceSessionContentErrorCode::Rejected
93     Возвращает LOCTEXT("ApplyPreset.SubText.Rejected", "Rejected by server.")
94   Ветка default
94     Вызывает checkNoEntry()
94     Возвращает FText::GetEmpty()
```

<a id="sym-139252"></a>

## UE::MultiUserClient::Replication::Private::GetSavedClientsText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 98 · function

```
FText UE::MultiUserClient::Replication::Private::GetSavedClientsText()
```

Возвращает результат LOCTEXT с аргументами "Save.IncludedClients.Label", "Saved clients". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает LOCTEXT("Save.IncludedClients.Label", "Saved clients")
```

<a id="sym-139253"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 103 · function

```
void UE::MultiUserClient::Replication::SPresetComboButton::Construct(const FArguments & InArgs,const IConcertClient & InClient,FPresetManager & InPresetManager)
```

AST · строки 103–115

```
105 Записывает в Client значение &InClient
106 Записывает в PresetManager значение &InPresetManager
107 Операция — ChildSlot [ SNew(SSimpleComboButton) .Icon(FAppStyle::Get().GetBrush("AssetEditor.SaveAsset")) .Text(LOCTEXT("Presets", "Presets")) .OnGetMenuContent(this, &SPresetComboButton::CreateMenuContent) .HasDownArrow(true) ]
```

<a id="sym-139254"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::CreateMenuContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 117 · function

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SPresetComboButton::CreateMenuContent()
```

AST · строки 117–130

```
119 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
121 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("Section.Save", "Save preset"))
122 Вызывает BuildSaveMenuContent(MenuBuilder)
123 Вызывает MenuBuilder.EndSection()
125 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("Section.Import", "Import preset"))
126 Вызывает BuildLoadMenuContent(MenuBuilder)
127 Вызывает MenuBuilder.EndSection()
129 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-139255"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 132 · function

```
void UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent(FMenuBuilder & MenuBuilder)
```

AST · строки 132–180

```
134 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Save.SavePresetAs.Label", "Save Preset as..."), TAttribute<FText>::CreateLambda([this]() { const ECanSaveResult CanSaveResult = PresetManager->CanSavePreset(BuildSaveOptions()); switch (CanSaveResult) { case ECanSaveResult::Yes: return LOCTEXT("Save.SavePresetAs.ToolTip.Yes", "Saves what each client is replicating as a preset."); case ECanSaveResult::NoClients: return FText::Format(LOCTEXT("Save.SavePresetAs.ToolTip.NoClients", "Selec the clients you want to save first in '{0}'"), Private::GetSavedClientsText()); default: return FText::GetEmpty(); } }), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAssetAs"), FUIAction( FExecuteAction::CreateSP(this, &SPresetComboButton::SavePresetAs), FCanExecuteAction::CreateLambda([this]{ return PresetManager->CanSavePreset(BuildSaveOptions()) == ECanSaveResult::Yes; }) ) )
154 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Save.IncludeAllClients.Label", "Save all clients"), LOCTEXT("Save.IncludeAllClients.ToolTip", "Whether you want to include all clients in the session into the preset."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ Options.bIncludeAllClients = !Options.bIncludeAllClients; }), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([this]{ return Options.bIncludeAllClients; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
167 Вызывает MenuBuilder.AddSubMenu( Private::GetSavedClientsText(), LOCTEXT("Save.IncludedClients.ToolTip", "Select the clients you want to save into the preset"), FNewMenuDelegate::CreateRaw(this, &SPresetComboButton::BuildExcludedClientSubmenu), FUIAction( FExecuteAction::CreateLambda([]{}), FCanExecuteAction::CreateLambda([this]{ return !Options.bIncludeAllClients; }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this]{ return !Options.bIncludeAllClients; }) ), NAME_None, EUserInterfaceActionType::None )
```

<a id="sym-139256"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 137 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0302()
```

Лямбда AST · строки 137–146

```
136 Захват лямбды — [this]
138 Объявляет — const ECanSaveResult CanSaveResult = PresetManager->CanSavePreset(BuildSaveOptions());
139 Выбор ветви — switch (CanSaveResult)
141   Ветка ECanSaveResult::Yes
141     Возвращает LOCTEXT("Save.SavePresetAs.ToolTip.Yes", "Saves what each client is replicating as a preset.")
142   Ветка ECanSaveResult::NoClients
142     Возвращает FText::Format(LOCTEXT("Save.SavePresetAs.ToolTip.NoClients", "Selec the clients you want to save first in '{0}'"), Private::GetSavedClientsText())
143   Ветка default
143     Возвращает FText::GetEmpty()
```

<a id="sym-139257"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 150 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0402
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [this]
150 Возвращает PresetManager->CanSavePreset(BuildSaveOptions()) == ECanSaveResult::Yes
```

<a id="sym-139258"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 159 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0502()
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [this]
159 Записывает в Options.bIncludeAllClients значение !Options.bIncludeAllClients
```

<a id="sym-139259"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 160 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0602()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Возвращает true
```

<a id="sym-139260"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 161 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0702
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [this]
161 Возвращает Options.bIncludeAllClients
```

<a id="sym-139261"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 172 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0802
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — []
172 Пустое тело функции.
```

<a id="sym-139262"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 173 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0902
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — [this]
173 Возвращает !Options.bIncludeAllClients
```

<a id="sym-139263"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0a02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 175 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent::__anon713dc6ef0a02
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [this]
175 Возвращает !Options.bIncludeAllClients
```

<a id="sym-139264"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 182 · function

```
void UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu(FMenuBuilder & MenuBuilder)
```

AST · строки 182–232

```
184 Объявляет — const TSharedPtr<IConcertClientSession> Session = Client->GetCurrentSession();
185 Если (!ensure(Session))
187   Завершает вызов без значения
190 Объявляет — const auto GetDisplayText = [](const FConcertClientInfo& ClientInfo, bool bDisplayAsLocalClient = false) { return ConcertSharedSlate::SClientName::GetDisplayText(ClientInfo, bDisplayAsLocalClient); };
195 Объявляет — TArray<FConcertSessionClientInfo> RemoteClients = Session->GetSessionClients();
196 Вызывает RemoteClients.Sort([&GetDisplayText](const FConcertSessionClientInfo& Left, const FConcertSessionClientInfo& Right) { return GetDisplayText(Left.ClientInfo).ToString() < GetDisplayText(Right.ClientInfo).ToString(); })
201 Объявляет — const auto AddClient = [this, &MenuBuilder, &GetDisplayText](const FConcertClientInfo& ClientInfo, bool bDisplayHasLocalClient = false) { const FText DisplayText = GetDisplayText(ClientInfo, bDisplayHasLocalClient); MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("Save.Client.LabelFmt", "{0}"), DisplayText), FText::Format(LOCTEXT("Save.Client.ToolTipFmt", "Check if you want the {0} saved in the preset."), DisplayText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ClientInfo]() { if (Options.IncludedClients.Contains(ClientInfo)) { Options.IncludedClients.RemoveSingle(ClientInfo); } else { Options.IncludedClients.Add(ClientInfo); } }), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([this, ClientInfo]{ return Options.IncludedClients.Contains(ClientInfo); }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); };
227 Вызывает AddClient(Session->GetLocalClientInfo(), true)
228 Перебор — for (const FConcertSessionClientInfo& RemoteClient : RemoteClients)
230   Вызывает AddClient(RemoteClient.ClientInfo)
```

<a id="sym-139265"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu::__anon713dc6ef0b02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 191 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu::__anon713dc6ef0b02(const FConcertClientInfo& ClientInfo, bool bDisplayAsLocalClient = false)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — []
192 Возвращает ConcertSharedSlate::SClientName::GetDisplayText(ClientInfo, bDisplayAsLocalClient)
```

<a id="sym-139266"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu::__anon713dc6ef0c02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 197 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu::__anon713dc6ef0c02(const FConcertSessionClientInfo& Left, const FConcertSessionClientInfo& Right)
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [&GetDisplayText]
198 Возвращает GetDisplayText(Left.ClientInfo).ToString() < GetDisplayText(Right.ClientInfo).ToString()
```

<a id="sym-139267"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu::__anon713dc6ef0d02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 202 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu::__anon713dc6ef0d02(const FConcertClientInfo& ClientInfo, bool bDisplayHasLocalClient = false)
```

Лямбда AST · строки 202–226

```
201 Захват лямбды — [this, &MenuBuilder, &GetDisplayText]
203 Объявляет — const FText DisplayText = GetDisplayText(ClientInfo, bDisplayHasLocalClient);
204 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("Save.Client.LabelFmt", "{0}"), DisplayText), FText::Format(LOCTEXT("Save.Client.ToolTipFmt", "Check if you want the {0} saved in the preset."), DisplayText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ClientInfo]() { if (Options.IncludedClients.Contains(ClientInfo)) { Options.IncludedClients.RemoveSingle(ClientInfo); } else { Options.IncludedClients.Add(ClientInfo); } }), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([this, ClientInfo]{ return Options.IncludedClients.Contains(ClientInfo); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-139268"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu::__anon713dc6ef0d02::__anon713dc6ef0e02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 210 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu::__anon713dc6ef0d02::__anon713dc6ef0e02()
```

Лямбда AST · строки 210–219

```
209 Захват лямбды — [this, ClientInfo]
211 Если (Options.IncludedClients.Contains(ClientInfo))
213   Вызывает Options.IncludedClients.RemoveSingle(ClientInfo)
215 Иначе
217   Вызывает Options.IncludedClients.Add(ClientInfo)
```

<a id="sym-139269"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu::__anon713dc6ef0d02::__anon713dc6ef0f02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 220 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu::__anon713dc6ef0d02::__anon713dc6ef0f02()
```

Лямбда AST · строки 220–220

```
220 Захват лямбды — []
220 Возвращает true
```

<a id="sym-139270"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu::__anon713dc6ef0d02::__anon713dc6ef1002

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 221 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu::__anon713dc6ef0d02::__anon713dc6ef1002
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [this, ClientInfo]
221 Возвращает Options.IncludedClients.Contains(ClientInfo)
```

<a id="sym-139271"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 234 · function

```
void UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent(FMenuBuilder & MenuBuilder)
```

AST · строки 234–282

```
236 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ImportPreset.ClearOtherClients.Label", "Clear clients not in preset"), LOCTEXT("ImportPreset.ClearOtherClients.ToolTip", "Clients that were not in the session when the preset was created will get their content reset, too."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ Options.bResetAllOtherClients = true; }), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([this]{ return Options.bResetAllOtherClients; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
248 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ImportPreset.AdditivelyAdd.Label", "Only change clients in preset"), LOCTEXT("ImportPreset.AdditivelyAdd.ToolTip", "Clients that were not in the session when the preset was created will not be modified by this preset."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ Options.bResetAllOtherClients = false; }), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([this]{ return !Options.bResetAllOtherClients; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
261 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
263 Объявляет — FAssetPickerConfig AssetPickerConfig;
264 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMultiUserReplicationSessionPreset::StaticClass()->GetClassPathName())
265 Записывает в AssetPickerConfig.bAllowNullSelection значение false
266 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение false
267 Вызывает AssetPickerConfig.OnAssetSelected.BindSP(this, &SPresetComboButton::LoadPreset)
268 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
269 Записывает в AssetPickerConfig.bAllowDragging значение false
271 Объявляет — TSharedRef<SWidget> PresetPicker = SNew(SBox) .HeightOverride(450) .WidthOverride(320) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ];
281 Вызывает MenuBuilder.AddWidget(PresetPicker, FText(), true, false)
```

<a id="sym-139272"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent::__anon713dc6ef1102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 241 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent::__anon713dc6ef1102()
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [this]
241 Записывает в Options.bResetAllOtherClients значение true
```

<a id="sym-139273"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent::__anon713dc6ef1202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 242 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent::__anon713dc6ef1202()
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — []
242 Возвращает true
```

<a id="sym-139274"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent::__anon713dc6ef1302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 243 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent::__anon713dc6ef1302
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [this]
243 Возвращает Options.bResetAllOtherClients
```

<a id="sym-139275"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent::__anon713dc6ef1402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 253 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent::__anon713dc6ef1402()
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — [this]
253 Записывает в Options.bResetAllOtherClients значение false
```

<a id="sym-139276"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent::__anon713dc6ef1502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 254 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent::__anon713dc6ef1502()
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — []
254 Возвращает true
```

<a id="sym-139277"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent::__anon713dc6ef1602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 255 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent::__anon713dc6ef1602
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [this]
255 Возвращает !Options.bResetAllOtherClients
```

<a id="sym-139278"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::SavePresetAs

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 284 · function

```
void UE::MultiUserClient::Replication::SPresetComboButton::SavePresetAs() const
```

AST · строки 284–289

```
286 Вызывает PresetManager->ExportToPresetAndSaveAs( BuildSaveOptions() )
```

<a id="sym-139279"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::LoadPreset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 291 · function

```
void UE::MultiUserClient::Replication::SPresetComboButton::LoadPreset(const FAssetData & AssetData) const
```

AST · строки 291–326

```
293 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
294 Если (UMultiUserReplicationSessionPreset* Preset = Cast<UMultiUserReplicationSessionPreset>(AssetData.GetAsset()))
296   Объявляет — FText PresetText = FText::FromName(Preset->GetFName());
297   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("ApplyPreset.Title.InProgressFmt", "Applying preset {0}"), PresetText));
298   Записывает в Info.ExpireDuration значение 4.f
299   Объявляет — TSharedPtr<SNotificationItem> Notification = NotificationManager.AddNotification(Info);
300   Вызывает Notification->SetCompletionState(SNotificationItem::CS_Pending)
302   Вызывает PresetManager->ReplaceSessionContentWithPreset(*Preset, BuildFlags()) .Next([Preset, PresetText = MoveTemp(PresetText), Notification = MoveTemp(Notification)] (const FReplaceSessionContentResult& Result) mutable { ExecuteOnGameThread(TEXT("SPresetComboButton"), [Preset = TWeakObjectPtr<const UMultiUserReplicationSessionPreset>(Preset), PresetText = MoveTemp(PresetText), Notification = MoveTemp(Notification), Result] { Private::LogPresetErrorsIfNeeded(Preset, Result.ErrorCode); Notification->SetText(Private::MakeTitle(Result, PresetText)); Notification->SetSubText(Private::MakeSubText(Result)); Notification->SetCompletionState(Result.IsSuccess() ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail); }); })
319 Иначе
321   Объявляет — FNotificationInfo Info(LOCTEXT("FailedToLoad", "Failed to load preset"));
322   Записывает в Info.ExpireDuration значение 4.f
323   Вызывает NotificationManager.AddNotification(Info) ->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-139280"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::LoadPreset::__anon713dc6ef1702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 305 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::LoadPreset::__anon713dc6ef1702(const FReplaceSessionContentResult& Result)
```

Лямбда AST · строки 305–317

```
303 Захват лямбды — [Preset, PresetText = MoveTemp(PresetText), Notification = MoveTemp(Notification)]
306 Вызывает ExecuteOnGameThread(TEXT("SPresetComboButton"), [Preset = TWeakObjectPtr<const UMultiUserReplicationSessionPreset>(Preset), PresetText = MoveTemp(PresetText), Notification = MoveTemp(Notification), Result] { Private::LogPresetErrorsIfNeeded(Preset, Result.ErrorCode); Notification->SetText(Private::MakeTitle(Result, PresetText)); Notification->SetSubText(Private::MakeSubText(Result)); Notification->SetCompletionState(Result.IsSuccess() ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail); })
```

<a id="sym-139281"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::LoadPreset::__anon713dc6ef1702::__anon713dc6ef1802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 311 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::LoadPreset::__anon713dc6ef1702::__anon713dc6ef1802
```

Лямбда AST · строки 311–316

```
307 Захват лямбды — [Preset = TWeakObjectPtr<const UMultiUserReplicationSessionPreset>(Preset), PresetText = MoveTemp(PresetText), Notification = MoveTemp(Notification), Result]
312 Вызывает Private::LogPresetErrorsIfNeeded(Preset, Result.ErrorCode)
313 Вызывает Notification->SetText(Private::MakeTitle(Result, PresetText))
314 Вызывает Notification->SetSubText(Private::MakeSubText(Result))
315 Вызывает Notification->SetCompletionState(Result.IsSuccess() ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
```

<a id="sym-139282"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildFlags

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 328 · function

```
EApplyPresetFlags UE::MultiUserClient::Replication::SPresetComboButton::BuildFlags() const
```

AST · строки 328–338

```
330 Объявляет — EApplyPresetFlags Flags = EApplyPresetFlags::None;
332 Если (Options.bResetAllOtherClients)
334   Обновляет Flags операцией |= с EApplyPresetFlags::ClearUnreferencedClients
337 Возвращает Flags
```

<a id="sym-139283"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveOptions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 340 · function

```
FSavePresetOptions UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveOptions() const
```

AST · строки 340–354

```
342 Объявляет — FSavePresetOptions SavePresetOptions;
344 Если (!Options.bIncludeAllClients)
346   Объявляет — const auto Filter = [this](const FConcertClientInfo& Info) { return Options.IncludedClients.Contains(Info) ? EFilterResult::Include : EFilterResult::Exclude; };
350   Вызывает SavePresetOptions.ClientFilterDelegate.BindLambda(Filter)
353 Возвращает SavePresetOptions
```

<a id="sym-139284"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveOptions::__anon713dc6ef1902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.cpp, строка 347 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveOptions::__anon713dc6ef1902(const FConcertClientInfo& Info)
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [this]
348 Возвращает Options.IncludedClients.Contains(Info) ? EFilterResult::Include : EFilterResult::Exclude
```

<a id="sym-139285"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.h, строка 30 · function

```
UE::MultiUserClient::Replication::SPresetComboButton::SLATE_BEGIN_ARGS(SPresetComboButton)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-139286"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.h, строка 32 · prototype

```
UE::MultiUserClient::Replication::SPresetComboButton::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-139287"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::CreateMenuContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.h, строка 61 · prototype

```
TSharedRef<SWidget> UE::MultiUserClient::Replication::SPresetComboButton::CreateMenuContent()
```

[Разбор связанной реализации](symbols-0140.md#sym-139254)

Комментарий исходника

```
Creates the Save & Load options for the menu.
```

<a id="sym-139288"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.h, строка 62 · prototype

```
void UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveMenuContent(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0140.md#sym-139255)

<a id="sym-139289"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.h, строка 63 · prototype

```
void UE::MultiUserClient::Replication::SPresetComboButton::BuildExcludedClientSubmenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0140.md#sym-139264)

<a id="sym-139290"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.h, строка 64 · prototype

```
void UE::MultiUserClient::Replication::SPresetComboButton::BuildLoadMenuContent(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0140.md#sym-139271)

<a id="sym-139291"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::SavePresetAs

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.h, строка 67 · prototype

```
void UE::MultiUserClient::Replication::SPresetComboButton::SavePresetAs() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139278)

Комментарий исходника

```
Saves the current session content.
```

<a id="sym-139292"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::LoadPreset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.h, строка 69 · prototype

```
void UE::MultiUserClient::Replication::SPresetComboButton::LoadPreset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139279)

Комментарий исходника

```
Handles loading the preset.
```

<a id="sym-139293"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildFlags

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.h, строка 71 · prototype

```
EApplyPresetFlags UE::MultiUserClient::Replication::SPresetComboButton::BuildFlags() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139282)

<a id="sym-139294"></a>

## UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveOptions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SPresetComboButton.h, строка 72 · prototype

```
FSavePresetOptions UE::MultiUserClient::Replication::SPresetComboButton::BuildSaveOptions() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139283)

<a id="sym-139295"></a>

## UE::MultiUserClient::Replication::Private::GetOwningActorOf

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.cpp, строка 19 · function

```
TOptional<FSoftObjectPath> UE::MultiUserClient::Replication::Private::GetOwningActorOf(const FSoftObjectPath & SoftObjectPath)
```

AST · строки 19–46

```
23 Объявляет — const FString& SubPathString = SoftObjectPath.GetSubPathString();
25 Объявляет — constexpr int32 PersistentLevelStringLength = 16;
26 Объявляет — const bool bIsWorldObject = SubPathString.Contains(TEXT("PersistentLevel."), ESearchCase::CaseSensitive);
27 Если (!bIsWorldObject)
30   Возвращает {}
34 Объявляет — const int32 StartSearch = PersistentLevelStringLength + 1;
35 Объявляет — const int32 IndexOfDotAfterActorName = SubPathString.Find(TEXT("."), ESearchCase::CaseSensitive, ESearchDir::FromStart, StartSearch);
36 Если (IndexOfDotAfterActorName == INDEX_NONE)
39   Возвращает SoftObjectPath
42 Объявляет — const int32 NumToChopOffRight = SubPathString.Len() - IndexOfDotAfterActorName;
43 Объявляет — const FString NewSubstring = SubPathString.LeftChop(NumToChopOffRight);
44 Объявляет — const FSoftObjectPath PathToOwningActor(SoftObjectPath.GetAssetPath(), NewSubstring);
45 Возвращает PathToOwningActor
```

<a id="sym-139296"></a>

## UE::MultiUserClient::Replication::SReplicationStatus::AppendReplicationStatus

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.cpp, строка 49 · function

```
void UE::MultiUserClient::Replication::SReplicationStatus::AppendReplicationStatus(SVerticalBox & VerticalBox,FGlobalAuthorityCache & InAuthorityCache,const FArguments & InArgs)
```

AST · строки 49–66

```
51 Операция — VerticalBox.AddSlot() .AutoHeight() .Padding(4, 3) [ SNew(SSeparator) ]
58 Операция — VerticalBox.AddSlot() .AutoHeight() .Padding(4, 0, 4, 3) [ SNew(SReplicationStatus, InAuthorityCache) .ReplicatableClients(InArgs._ReplicatableClients) .ForEachObjectInStream(InArgs._ForEachObjectInStream) ]
```

<a id="sym-139297"></a>

## UE::MultiUserClient::Replication::SReplicationStatus::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.cpp, строка 68 · function

```
void UE::MultiUserClient::Replication::SReplicationStatus::Construct(const FArguments & InArgs,FGlobalAuthorityCache & InAuthorityCache)
```

AST · строки 68–108

```
70 Записывает в AuthorityCache значение &InAuthorityCache
72 Записывает в ReplicatableClientsAttribute значение InArgs._ReplicatableClients
73 Вызывает check(ReplicatableClientsAttribute.IsBound() || ReplicatableClientsAttribute.IsSet())
74 Записывает в ForEachObjectInStreamDelegate значение InArgs._ForEachObjectInStream
75 Вызывает check(ForEachObjectInStreamDelegate.IsBound())
77 Вызывает AuthorityCache->OnCacheChanged().AddSP(this, &SReplicationStatus::OnAuthorityCacheChanged)
78 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ActorsText, STextBlock) .Text(LOCTEXT("Replicating", "Replicating ")) ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ObjectsText, STextBlock) .Font(FAppStyle::Get().GetFontStyle("BoldFont")) ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ActorsText, STextBlock) .Text(LOCTEXT("For", " for ")) ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ActorsText, STextBlock) .Font(FAppStyle::Get().GetFontStyle("BoldFont")) ] ]
107 Вызывает RefreshStatusText()
```

<a id="sym-139298"></a>

## UE::MultiUserClient::Replication::SReplicationStatus::~SReplicationStatus

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.cpp, строка 110 · function

```
UE::MultiUserClient::Replication::SReplicationStatus::~SReplicationStatus()
```

AST · строки 110–113

```
112 Вызывает AuthorityCache->OnCacheChanged().RemoveAll(this)
```

<a id="sym-139299"></a>

## UE::MultiUserClient::Replication::SReplicationStatus::RefreshStatusText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.cpp, строка 115 · function

```
void UE::MultiUserClient::Replication::SReplicationStatus::RefreshStatusText()
```

AST · строки 115–146

```
117 Объявляет — const TSet<FGuid> ReplicatingClients = ReplicatableClientsAttribute.Get();
119 Объявляет — TSet<FSoftObjectPath> ReplicatedActors;
120 Объявляет — TSet<FSoftObjectPath> ReplicatedObjects;
121 Вызывает ForEachObjectInStreamDelegate.Execute([this, &ReplicatingClients, &ReplicatedActors, &ReplicatedObjects](const FSoftObjectPath& Path) { const bool bIsReplicated = Algo::AnyOf(AuthorityCache->GetClientsWithAuthorityOverObject(Path), [&ReplicatingClients](const FGuid& ClientId) { return ReplicatingClients.Contains(ClientId); }); if (bIsReplicated) { const TOptional<FSoftObjectPath> PathToOwningActor = Private::GetOwningActorOf(Path); if (PathToOwningActor) { ReplicatedActors.Add(*PathToOwningActor); } ReplicatedObjects.Add(Path); } return EBreakBehavior::Continue; })
140 Вызывает ObjectsText->SetText(FText::Format(LOCTEXT("ObjectsTextFmt", "{0} {0}|plural(one=Object,other=Objects)"), ReplicatedObjects.Num() ))
143 Вызывает ActorsText->SetText(FText::Format(LOCTEXT("ActorsTextFmt", "{0} {0}|plural(one=Actor,other=Actors)"), ReplicatedActors.Num() ))
```

<a id="sym-139300"></a>

## UE::MultiUserClient::Replication::SReplicationStatus::RefreshStatusText::__anona1d28e2e0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.cpp, строка 122 · function

```
UE::MultiUserClient::Replication::SReplicationStatus::RefreshStatusText::__anona1d28e2e0102(const FSoftObjectPath& Path)
```

Лямбда AST · строки 122–138

```
121 Захват лямбды — [this, &ReplicatingClients, &ReplicatedActors, &ReplicatedObjects]
123 Объявляет — const bool bIsReplicated = Algo::AnyOf(AuthorityCache->GetClientsWithAuthorityOverObject(Path), [&ReplicatingClients](const FGuid& ClientId) { return ReplicatingClients.Contains(ClientId); });
127 Если (bIsReplicated)
129   Объявляет — const TOptional<FSoftObjectPath> PathToOwningActor = Private::GetOwningActorOf(Path);
130   Если (PathToOwningActor)
132     Вызывает ReplicatedActors.Add(*PathToOwningActor)
135   Вызывает ReplicatedObjects.Add(Path)
137 Возвращает EBreakBehavior::Continue
```

<a id="sym-139301"></a>

## UE::MultiUserClient::Replication::SReplicationStatus::RefreshStatusText::__anona1d28e2e0102::__anona1d28e2e0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.cpp, строка 124 · function

```
UE::MultiUserClient::Replication::SReplicationStatus::RefreshStatusText::__anona1d28e2e0102::__anona1d28e2e0202(const FGuid& ClientId)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [&ReplicatingClients]
125 Возвращает ReplicatingClients.Contains(ClientId)
```

<a id="sym-139302"></a>

## UE::MultiUserClient::Replication::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.h, строка 17 · prototype

```
UE::MultiUserClient::Replication::DECLARE_DELEGATE_OneParam(FForEachObjectInStream,TFunctionRef<void (const FSoftObjectPath &)> Consumer)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FForEachObjectInStream,TFunctionRef<void (const FSoftObjectPath &)> Consumer). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-139303"></a>

## UE::MultiUserClient::Replication::SReplicationStatus::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.h, строка 30 · function

```
UE::MultiUserClient::Replication::SReplicationStatus::SLATE_BEGIN_ARGS(SReplicationStatus)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-139304"></a>

## UE::MultiUserClient::Replication::SReplicationStatus::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.h, строка 33 · prototype

```
UE::MultiUserClient::Replication::SReplicationStatus::SLATE_ATTRIBUTE(TSet<FGuid>,ReplicatableClients)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The clients that may be replicating, for which we show the stats.
```

<a id="sym-139305"></a>

## UE::MultiUserClient::Replication::SReplicationStatus::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.h, строка 42 · prototype

```
void UE::MultiUserClient::Replication::SReplicationStatus::Construct(const FArguments & InArgs,FGlobalAuthorityCache & InAuthorityCache)
```

[Разбор связанной реализации](symbols-0140.md#sym-139297)

<a id="sym-139306"></a>

## UE::MultiUserClient::Replication::SReplicationStatus::RefreshStatusText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.h, строка 46 · prototype

```
void UE::MultiUserClient::Replication::SReplicationStatus::RefreshStatusText()
```

[Разбор связанной реализации](symbols-0140.md#sym-139299)

Комментарий исходника

```
Updates the status text after an external update has occured.
```

<a id="sym-139307"></a>

## UE::MultiUserClient::Replication::SReplicationStatus::OnAuthorityCacheChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SReplicationStatus.h, строка 63 · function

```
void UE::MultiUserClient::Replication::SReplicationStatus::OnAuthorityCacheChanged(const FGuid &)
```

Передаёт управление RefreshStatusText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает RefreshStatusText()
```

<a id="sym-139308"></a>

## UE::MultiUserClient::Replication::SWarningIcon::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SWarningIcon.cpp, строка 11 · function

```
void UE::MultiUserClient::Replication::SWarningIcon::Construct(const FArguments & InArgs)
```

AST · строки 11–23

```
13 Операция — ChildSlot [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor")) .DesiredSizeOverride(FVector2D(16,16)) ] ]
```

<a id="sym-139309"></a>

## UE::MultiUserClient::Replication::SWarningIcon::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SWarningIcon.h, строка 15 · function

```
UE::MultiUserClient::Replication::SWarningIcon::SLATE_BEGIN_ARGS(SWarningIcon)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-139310"></a>

## UE::MultiUserClient::Replication::SWarningIcon::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Client/SWarningIcon.h, строка 17 · prototype

```
UE::MultiUserClient::Replication::SWarningIcon::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-139311"></a>

## UE::MultiUserClient::Replication::SReplicationJoinedView::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Joined/SReplicationJoinedView.cpp, строка 11 · function

```
void UE::MultiUserClient::Replication::SReplicationJoinedView::Construct(const FArguments & InArgs,const TSharedRef<FMultiUserReplicationManager> & InReplicationManager,const TSharedRef<IConcertSyncClient> & InClient)
```

AST · строки 11–21

```
17 Операция — ChildSlot [ SAssignNew(AllClientsView, SAllClientsView, InClient->GetConcertClient(), *InReplicationManager) ]
```

<a id="sym-139312"></a>

## UE::MultiUserClient::Replication::SReplicationJoinedView::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Joined/SReplicationJoinedView.h, строка 24 · function

```
UE::MultiUserClient::Replication::SReplicationJoinedView::SLATE_BEGIN_ARGS(SReplicationJoinedView)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-139313"></a>

## UE::MultiUserClient::Replication::SReplicationJoinedView::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Joined/SReplicationJoinedView.h, строка 26 · prototype

```
UE::MultiUserClient::Replication::SReplicationJoinedView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-139314"></a>

## UE::MultiUserClient::Replication::SReplicationJoinedView::GetAllClientsView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Joined/SReplicationJoinedView.h, строка 34 · function

```
const TSharedPtr<SAllClientsView> & UE::MultiUserClient::Replication::SReplicationJoinedView::GetAllClientsView() const
```

Границы Ctags · строки 34–34

```
34 Возвращает AllClientsView
```

<a id="sym-139315"></a>

## UE::MultiUserClient::Replication::SNoClients::GetDisplayText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Misc/SNoClients.h, строка 18 · function

```
FText UE::MultiUserClient::Replication::SNoClients::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "None", " - ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает LOCTEXT("None", " - ")
```

<a id="sym-139316"></a>

## UE::MultiUserClient::Replication::SNoClients::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Misc/SNoClients.h, строка 20 · function

```
UE::MultiUserClient::Replication::SNoClients::SLATE_BEGIN_ARGS(SNoClients)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-139317"></a>

## UE::MultiUserClient::Replication::SNoClients::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/Misc/SNoClients.h, строка 22 · function

```
UE::MultiUserClient::Replication::SNoClients::SLATE_END_ARGS()
```

Границы Ctags · строки 22–31

```
26 Операция — ChildSlot [ SNew(STextBlock) .Text(GetDisplayText()) ]
```

<a id="sym-139318"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.cpp, строка 23 · function

```
void UE::MultiUserClient::Replication::SReplicationRootWidget::Construct(const FArguments & InArgs,TSharedRef<FMultiUserReplicationManager> InReplicationManager,TSharedRef<IConcertSyncClient> InClient)
```

AST · строки 23–36

```
29 Записывает в Client значение MoveTemp(InClient)
30 Записывает в ReplicationManager значение MoveTemp(InReplicationManager)
34 Вызывает ReplicationManager->OnReplicationConnectionStateChanged().AddSP(this, &SReplicationRootWidget::OnReplicationConnectionStateChanged)
35 Вызывает OnReplicationConnectionStateChanged(ReplicationManager->GetConnectionState())
```

<a id="sym-139319"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::OnReplicationConnectionStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.cpp, строка 38 · function

```
void UE::MultiUserClient::Replication::SReplicationRootWidget::OnReplicationConnectionStateChanged(EMultiUserReplicationConnectionState NewState)
```

AST · строки 38–53

```
40 Выбор ветви — switch (NewState)
42   Ветка EMultiUserReplicationConnectionState::Connecting
43     Вызывает ShowWidget_Connecting()
44     Выходит из ближайшего цикла или switch — break;
45   Ветка EMultiUserReplicationConnectionState::Connected
46     Вызывает ShowWidget_Connected()
47     Выходит из ближайшего цикла или switch — break;
48   Ветка EMultiUserReplicationConnectionState::Disconnected
49     Вызывает ShowWidget_Disconnected()
50     Выходит из ближайшего цикла или switch — break;
51   Ветка default
51     Вызывает checkNoEntry()
```

<a id="sym-139320"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Connecting

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.cpp, строка 55 · function

```
void UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Connecting()
```

AST · строки 55–84

```
57 Вызывает ConnectedView.Reset()
59 Операция — ChildSlot [ SNew(SBox) .Padding(0.f, 0.f, 0.f, 10.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SThrobber) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SuccessfullyConnected", "Joining replication session")) .Justification(ETextJustify::Center) ] ] ]
```

<a id="sym-139321"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Connected

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.cpp, строка 86 · function

```
void UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Connected()
```

AST · строки 86–92

```
88 Операция — ChildSlot [ SAssignNew(ConnectedView, SReplicationJoinedView, ReplicationManager.ToSharedRef(), Client.ToSharedRef()) ]
```

<a id="sym-139322"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Disconnected

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.cpp, строка 94 · function

```
void UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Disconnected()
```

AST · строки 94–135

```
96 Вызывает ConnectedView.Reset()
98 Операция — ChildSlot [ SNew(SBox) .Padding(0.f, 0.f, 0.f, 10.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FailedToConnect", "Failed to join replication session.")) .Justification(ETextJustify::Center) ] +SVerticalBox::Slot() .Padding(0, 4, 0, 0) .AutoHeight() .HAlign(HAlign_Center) [ SNew(SButton) .OnClicked_Lambda([this]() { ReplicationManager->JoinReplicationSession(); return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("EnableLoggingVisibility.Button.Text", "Join replication session")) ] ] ] ]
```

<a id="sym-139323"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Disconnected::__anon33fbf2040102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.cpp, строка 124 · function

```
UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Disconnected::__anon33fbf2040102()
```

Лямбда AST · строки 124–127

```
123 Захват лямбды — [this]
125 Вызывает ReplicationManager->JoinReplicationSession()
126 Возвращает FReply::Handled()
```

<a id="sym-139324"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.h, строка 23 · function

```
UE::MultiUserClient::Replication::SReplicationRootWidget::SLATE_BEGIN_ARGS(SReplicationRootWidget)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-139325"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.h, строка 25 · prototype

```
UE::MultiUserClient::Replication::SReplicationRootWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-139326"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::GetConnectedView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.h, строка 29 · function

```
const TWeakPtr<SReplicationJoinedView> & UE::MultiUserClient::Replication::SReplicationRootWidget::GetConnectedView() const
```

Границы Ctags · строки 29–29

```
29 Возвращает ConnectedView
```

<a id="sym-139327"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::OnReplicationConnectionStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.h, строка 42 · prototype

```
void UE::MultiUserClient::Replication::SReplicationRootWidget::OnReplicationConnectionStateChanged(EMultiUserReplicationConnectionState)
```

[Разбор связанной реализации](symbols-0140.md#sym-139319)

Комментарий исходника

```
Called when joining replication session state changes.
```

<a id="sym-139328"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Connecting

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.h, строка 44 · prototype

```
void UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Connecting()
```

[Разбор связанной реализации](symbols-0140.md#sym-139320)

<a id="sym-139329"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Connected

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.h, строка 45 · prototype

```
void UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Connected()
```

[Разбор связанной реализации](symbols-0140.md#sym-139321)

<a id="sym-139330"></a>

## UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Disconnected

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/Replication/SReplicationRootWidget.h, строка 46 · prototype

```
void UE::MultiUserClient::Replication::SReplicationRootWidget::ShowWidget_Disconnected()
```

[Разбор связанной реализации](symbols-0140.md#sym-139322)

<a id="sym-139331"></a>

## UE::MultiUserClient::SActiveSessionRoot::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionRoot.cpp, строка 24 · function

```
void UE::MultiUserClient::SActiveSessionRoot::Construct(const FArguments & InArgs,TSharedPtr<IConcertSyncClient> InConcertSyncClient,TSharedRef<Replication::FMultiUserReplicationManager> InReplicationManager)
```

AST · строки 24–68

```
30 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SNew(SActiveSessionToolbar, InConcertSyncClient) .TabArea() [ CreateTabArea() ] ] ] // Tabs +SVerticalBox::Slot() .FillHeight(1.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(TabSwitcher, SWidgetSwitcher) +SWidgetSwitcher::Slot() [ SAssignNew(OverviewContent, SActiveSessionOverviewTab, InConcertSyncClient) ] +SWidgetSwitcher::Slot() [ SAssignNew(ReplicationContent, Replication::SReplicationRootWidget, InReplicationManager, InConcertSyncClient.ToSharedRef()) ] ] ]
```

<a id="sym-139332"></a>

## UE::MultiUserClient::SActiveSessionRoot::OpenTab

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionRoot.cpp, строка 70 · function

```
void UE::MultiUserClient::SActiveSessionRoot::OpenTab(EMultiUserTab Tab)
```

AST · строки 70–75

```
72 Объявляет — const int32 Index = static_cast<int32>(Tab);
73 Вызывает TabArea->SetButtonActivated(Index)
74 Вызывает TabSwitcher->SetActiveWidgetIndex(Index)
```

<a id="sym-139333"></a>

## UE::MultiUserClient::SActiveSessionRoot::CreateTabArea

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionRoot.cpp, строка 77 · function

```
TSharedRef<SWidget> UE::MultiUserClient::SActiveSessionRoot::CreateTabArea()
```

AST · строки 77–116

```
79 Объявляет — const auto CreateTabEntry = [this](int32 Index, const ANSICHAR* ImageBrush, FText Label, FText ToolTipText) { FTabEntry Entry; Entry.ButtonContent.Widget = SNew(SHorizontalBox) .ToolTipText(ToolTipText) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FConcertFrontendStyle::Get()->GetBrush(ImageBrush)) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2., 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(Label) ]; Entry.OnTabSelected.BindLambda([this, Index]() { TabSwitcher->SetActiveWidgetIndex(Index); }); return Entry; };
107 Объявляет — TArray<FTabEntry> Tabs { CreateTabEntry(0, "Concert.ActiveSession.Icon", LOCTEXT("OverviewTab.DisplayName", "Overview"), LOCTEXT("SessionOverviewTab.Tooltip", "Displays active session clients and activity.")), CreateTabEntry(1, "Concert.MultiUser", LOCTEXT("ReplicationTab.Label", "Replication"), LOCTEXT("ReplicationTab.Tooltip", "Manage real-time object replication")) };
113 Возвращает SAssignNew(TabArea, STabArea) .Tabs(Tabs) .ActiveTabIndex(0)
```

<a id="sym-139334"></a>

## UE::MultiUserClient::SActiveSessionRoot::CreateTabArea::__anon7149acfd0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionRoot.cpp, строка 80 · function

```
UE::MultiUserClient::SActiveSessionRoot::CreateTabArea::__anon7149acfd0102(int32 Index, const ANSICHAR* ImageBrush, FText Label, FText ToolTipText)
```

Лямбда AST · строки 80–105

```
79 Захват лямбды — [this]
81 Объявляет — FTabEntry Entry;
83 Записывает в Entry.ButtonContent.Widget значение SNew(SHorizontalBox) .ToolTipText(ToolTipText) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FConcertFrontendStyle::Get()->GetBrush(ImageBrush)) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2., 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(Label) ]
99 Вызывает Entry.OnTabSelected.BindLambda([this, Index]() { TabSwitcher->SetActiveWidgetIndex(Index); })
104 Возвращает Entry
```

<a id="sym-139335"></a>

## UE::MultiUserClient::SActiveSessionRoot::CreateTabArea::__anon7149acfd0102::__anon7149acfd0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionRoot.cpp, строка 100 · function

```
UE::MultiUserClient::SActiveSessionRoot::CreateTabArea::__anon7149acfd0102::__anon7149acfd0202()
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [this, Index]
101 Вызывает TabSwitcher->SetActiveWidgetIndex(Index)
```

<a id="sym-139336"></a>

## UE::MultiUserClient::SActiveSessionRoot::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionRoot.h, строка 43 · function

```
UE::MultiUserClient::SActiveSessionRoot::SLATE_BEGIN_ARGS(SActiveSessionRoot)
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-139337"></a>

## UE::MultiUserClient::SActiveSessionRoot::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionRoot.h, строка 45 · prototype

```
UE::MultiUserClient::SActiveSessionRoot::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-139338"></a>

## UE::MultiUserClient::SActiveSessionRoot::GetOverviewContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionRoot.h, строка 49 · function

```
const TSharedPtr<SActiveSessionOverviewTab> & UE::MultiUserClient::SActiveSessionRoot::GetOverviewContent() const
```

Границы Ctags · строки 49–49

```
49 Возвращает OverviewContent
```

<a id="sym-139339"></a>

## UE::MultiUserClient::SActiveSessionRoot::GetReplicationContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionRoot.h, строка 50 · function

```
const TSharedPtr<Replication::SReplicationRootWidget> & UE::MultiUserClient::SActiveSessionRoot::GetReplicationContent() const
```

Границы Ctags · строки 50–50

```
50 Возвращает ReplicationContent
```

<a id="sym-139340"></a>

## UE::MultiUserClient::SActiveSessionRoot::OpenTab

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionRoot.h, строка 53 · prototype

```
void UE::MultiUserClient::SActiveSessionRoot::OpenTab(EMultiUserTab Tab)
```

[Разбор связанной реализации](symbols-0140.md#sym-139332)

Комментарий исходника

```
Opens the specified inline tab.
```

<a id="sym-139341"></a>

## UE::MultiUserClient::SActiveSessionRoot::CreateTabArea

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionRoot.h, строка 67 · prototype

```
TSharedRef<SWidget> UE::MultiUserClient::SActiveSessionRoot::CreateTabArea()
```

[Разбор связанной реализации](symbols-0140.md#sym-139333)

<a id="sym-139342"></a>

## UE::MultiUserClient::Private::ConstructSendReceiveComboList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 30 · function

```
TArray<TSharedPtr<SActiveSessionToolbar::FSendReceiveComboItem>> UE::MultiUserClient::Private::ConstructSendReceiveComboList()
```

AST · строки 30–49

```
32 Объявляет — TArray<TSharedPtr<SActiveSessionToolbar::FSendReceiveComboItem>> ComboList;
33 Вызывает ComboList.Add(MakeShared<SActiveSessionToolbar::FSendReceiveComboItem>( LOCTEXT("DefaultSendReceiveState", "Default"), LOCTEXT("DefaultSendReceiveStateTooltip", "Full send/receive mode for multi-user events."), EConcertSendReceiveState::Default) )
38 Вызывает ComboList.Add(MakeShared<SActiveSessionToolbar::FSendReceiveComboItem>( LOCTEXT("SendState", "Send only"), LOCTEXT("SendStateTooltip", "Transactions received from clients will be suspended; however local transactions will be sent."), EConcertSendReceiveState::SendOnly) )
43 Вызывает ComboList.Add(MakeShared<SActiveSessionToolbar::FSendReceiveComboItem>( LOCTEXT("ReceiveState", "Receive only"), LOCTEXT("ReceiveStateTooltip", "Local changes will be queued for transmission but not sent. Updates from clients will be received."), EConcertSendReceiveState::ReceiveOnly) )
48 Возвращает ComboList
```

<a id="sym-139343"></a>

## UE::MultiUserClient::SActiveSessionToolbar::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 52 · function

```
void UE::MultiUserClient::SActiveSessionToolbar::Construct(const FArguments & InArgs,TSharedPtr<IConcertSyncClient> InConcertSyncClient)
```

AST · строки 52–174

```
54 Записывает в WeakSessionPtr значение InConcertSyncClient->GetConcertClient()->GetCurrentSession()
55 Записывает в SendReceiveComboList значение Private::ConstructSendReceiveComboList()
57 Объявляет — TSharedPtr<SHorizontalBox> Toolbar;
58 Операция — ChildSlot [ SAssignNew(Toolbar, SHorizontalBox) // Status Icon +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 1.0f, 0.0f, 1.0f)) [ SNew(STextBlock) .Font(this, &SActiveSessionToolbar::GetConnectionIconFontInfo) .ColorAndOpacity(this, &SActiveSessionToolbar::GetConnectionIconColor) .Text(FEditorFontGlyphs::Circle) ] // Status Message +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 1.0f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .ColorAndOpacity(FLinearColor(0.75f, 0.75f, 0.75f)) .Padding(FMargin(0.0f, 4.0f, 6.0f, 4.0f)) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("BoldFont")) .Text(this, &SActiveSessionToolbar::GetConnectionStatusText) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4, 3) [ SNew(SSeparator) .Orientation(Orient_Vertical) ] // Tab area +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ InArgs._TabArea.Widget ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4, 3) [ SNew(SSeparator) .Orientation(Orient_Vertical) ] // Move all the other content to the right if the panel is big +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(1.0f)) [ SNew(SBox) .MinDesiredWidth(130.0f) [ SAssignNew(SendReceiveComboBox, SComboBox<TSharedPtr<FSendReceiveComboItem> >) .OptionsSource(&SendReceiveComboList) .InitiallySelectedItem(SendReceiveComboList[GetInitialSendReceiveComboIndex()]) .ContentPadding(FMargin(4.0f,1.0f)) .OnGenerateWidget(this, &SActiveSessionToolbar::GenerateSendReceiveComboItem) .OnSelectionChanged(this, &SActiveSessionToolbar::HandleSendReceiveChanged) [ SNew(STextBlock) .Text(this, &SActiveSessionToolbar::GetRequestedSendReceiveComboText) ] ] ] // The "Settings" icons. +SHorizontalBox::Slot() .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked_Lambda([](){ FModuleManager::GetModulePtr<ISettingsModule>("Settings")->ShowViewer("Project", "Plugins", "Concert"); return FReply::Handled(); }) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Settings")) ] ] ]
161 Объявляет — TArray<FConcertActionDefinition> ButtonDefs;
164 Объявляет — FConcertActionDefinition& LeaveSessionDef = ButtonDefs.AddDefaulted_GetRef();
165 Записывает в LeaveSessionDef.Type значение EConcertActionType::Normal
166 Записывает в LeaveSessionDef.IsVisible значение MakeAttributeSP(this, &SActiveSessionToolbar::IsStatusBarLeaveSessionVisible)
167 Записывает в LeaveSessionDef.Text значение FEditorFontGlyphs::Sign_Out
168 Записывает в LeaveSessionDef.ToolTipText значение LOCTEXT("LeaveCurrentSessionToolTip", "Leave the current session")
169 Вызывает LeaveSessionDef.OnExecute.BindLambda([this]() { OnClickLeaveSession(); })
170 Записывает в LeaveSessionDef.IconStyle значение TEXT("Concert.LeaveSession")
172 Вызывает ConcertClientFrontendUtils::AppendButtons(Toolbar.ToSharedRef(), ButtonDefs)
```

<a id="sym-139344"></a>

## UE::MultiUserClient::SActiveSessionToolbar::Construct::__anon7e5b654c0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 149 · function

```
UE::MultiUserClient::SActiveSessionToolbar::Construct::__anon7e5b654c0102()
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — []
149 Вызывает FModuleManager::GetModulePtr<ISettingsModule>("Settings")->ShowViewer("Project", "Plugins", "Concert")
149 Возвращает FReply::Handled()
```

<a id="sym-139345"></a>

## UE::MultiUserClient::SActiveSessionToolbar::Construct::__anon7e5b654c0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 169 · function

```
UE::MultiUserClient::SActiveSessionToolbar::Construct::__anon7e5b654c0202()
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [this]
169 Вызывает OnClickLeaveSession()
```

<a id="sym-139346"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GetConnectionIconFontInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 176 · function

```
FSlateFontInfo UE::MultiUserClient::SActiveSessionToolbar::GetConnectionIconFontInfo() const
```

AST · строки 176–183

```
178 Объявляет — FSlateFontInfo ConnectionIconFontInfo = FAppStyle::Get().GetFontStyle(ConcertClientFrontendUtils::ButtonIconSyle);
179 Записывает в ConnectionIconFontInfo.OutlineSettings.OutlineSize значение 1
180 Записывает в ConnectionIconFontInfo.OutlineSettings.OutlineColor значение GetConnectionIconStyle().Pressed.TintColor.GetSpecifiedColor()
182 Возвращает ConnectionIconFontInfo
```

<a id="sym-139347"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GetConnectionIconColor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 185 · function

```
FSlateColor UE::MultiUserClient::SActiveSessionToolbar::GetConnectionIconColor() const
```

AST · строки 185–188

```
187 Возвращает GetConnectionIconStyle().Normal.TintColor
```

<a id="sym-139348"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GetConnectionIconStyle

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 190 · function

```
const FButtonStyle & UE::MultiUserClient::SActiveSessionToolbar::GetConnectionIconStyle() const
```

Границы Ctags · строки 190–212

```
192 Объявляет — EConcertActionType ButtonStyle = EConcertActionType::Danger;
194 Объявляет — TSharedPtr<IConcertClientSession> ClientSession = WeakSessionPtr.Pin();
195 Если (ClientSession.IsValid())
197   Если (ClientSession->GetConnectionStatus() == EConcertConnectionStatus::Connected)
199     Объявляет — const bool bIsDefault = ClientSession->GetSendReceiveState() == EConcertSendReceiveState::Default;
200     Если (bIsDefault)
202       Записывает в ButtonStyle значение EConcertActionType::Success
204     Иначе
206       Записывает в ButtonStyle значение EConcertActionType::Warning
211 Возвращает FAppStyle::Get().GetWidgetStyle<FButtonStyle>(ConcertClientFrontendUtils::ButtonStyleNames[static_cast<int32>(ButtonStyle)])
```

<a id="sym-139349"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GetConnectionStatusText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 214 · function

```
FText UE::MultiUserClient::SActiveSessionToolbar::GetConnectionStatusText() const
```

AST · строки 214–237

```
216 Объявляет — FText StatusText = LOCTEXT("StatusDisconnected", "Disconnected");
217 Объявляет — TSharedPtr<IConcertClientSession> ClientSessionPtr = WeakSessionPtr.Pin();
218 Если (ClientSessionPtr.IsValid() && ClientSessionPtr->GetConnectionStatus() == EConcertConnectionStatus::Connected)
220   Объявляет — const FText SessionDisplayName = FText::FromString(ClientSessionPtr->GetSessionInfo().SessionName);
222   Выбор ветви — switch (ClientSessionPtr->GetSendReceiveState())
224     Ветка EConcertSendReceiveState::SendOnly
225       Записывает в StatusText значение FText::Format(LOCTEXT("StatusSendOnlyFmt", "Send Only: {0}"), SessionDisplayName)
226       Выходит из ближайшего цикла или switch — break;
227     Ветка EConcertSendReceiveState::ReceiveOnly
228       Записывает в StatusText значение FText::Format(LOCTEXT("StatusReceiveOnlyFmt", "Receive Only: {0}"), SessionDisplayName)
229       Выходит из ближайшего цикла или switch — break;
230     Ветка EConcertSendReceiveState::Default
231       Записывает в StatusText значение FText::Format(LOCTEXT("StatusConnectedFmt", "Connected: {0}"), SessionDisplayName)
232       Выходит из ближайшего цикла или switch — break;
233   Операция — ;
236 Возвращает StatusText
```

<a id="sym-139350"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GetInitialSendReceiveComboIndex

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 239 · function

```
int32 UE::MultiUserClient::SActiveSessionToolbar::GetInitialSendReceiveComboIndex() const
```

AST · строки 239–258

```
241 Если (!WeakSessionPtr.IsValid())
243   Возвращает 0
246 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSessionPtr.Pin();
247 Выбор ветви — switch(Session->GetSendReceiveState())
249   Ветка EConcertSendReceiveState::Default
250     Возвращает 0
251   Ветка EConcertSendReceiveState::SendOnly
252     Возвращает 1
253   Ветка EConcertSendReceiveState::ReceiveOnly
254     Возвращает 2
257 Возвращает 0
```

<a id="sym-139351"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GenerateSendReceiveComboItem

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 260 · function

```
TSharedRef<SWidget> UE::MultiUserClient::SActiveSessionToolbar::GenerateSendReceiveComboItem(TSharedPtr<FSendReceiveComboItem> InItem) const
```

AST · строки 260–265

```
262 Возвращает SNew(STextBlock) .Text(InItem->Name) .ToolTipText(InItem->ToolTip)
```

<a id="sym-139352"></a>

## UE::MultiUserClient::SActiveSessionToolbar::HandleSendReceiveChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 267 · function

```
void UE::MultiUserClient::SActiveSessionToolbar::HandleSendReceiveChanged(TSharedPtr<FSendReceiveComboItem> Item,ESelectInfo::Type SelectInfo) const
```

AST · строки 267–274

```
269 Вызывает check(Item.IsValid())
270 Если (TSharedPtr<IConcertClientSession> Session = WeakSessionPtr.Pin())
272   Вызывает Session->SetSendReceiveState(Item->State)
```

<a id="sym-139353"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GetRequestedSendReceiveComboText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 276 · function

```
FText UE::MultiUserClient::SActiveSessionToolbar::GetRequestedSendReceiveComboText() const
```

AST · строки 276–281

```
278 Возвращает SendReceiveComboBox->GetSelectedItem().IsValid() ? SendReceiveComboBox->GetSelectedItem()->Name : LOCTEXT("ActiveSessionDefaultSendReceive", "Default")
```

<a id="sym-139354"></a>

## UE::MultiUserClient::SActiveSessionToolbar::IsStatusBarLeaveSessionVisible

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 283 · function

```
bool UE::MultiUserClient::SActiveSessionToolbar::IsStatusBarLeaveSessionVisible() const
```

AST · строки 283–287

```
285 Объявляет — const TSharedPtr<IConcertClientSession> ClientSession = WeakSessionPtr.Pin();
286 Возвращает ClientSession && ClientSession->GetConnectionStatus() == EConcertConnectionStatus::Connected
```

<a id="sym-139355"></a>

## UE::MultiUserClient::SActiveSessionToolbar::OnClickLeaveSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.cpp, строка 289 · function

```
FReply UE::MultiUserClient::SActiveSessionToolbar::OnClickLeaveSession() const
```

AST · строки 289–293

```
291 Вызывает IMultiUserClientModule::Get().DisconnectSession()
292 Возвращает FReply::Handled()
```

<a id="sym-139356"></a>

## UE::MultiUserClient::SActiveSessionToolbar::FSendReceiveComboItem::FSendReceiveComboItem

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 29 · function

```
UE::MultiUserClient::SActiveSessionToolbar::FSendReceiveComboItem::FSendReceiveComboItem(FText InName,FText InToolTip,EConcertSendReceiveState InState)
```

AST · строки 29–30

```
29 Инициализирует — : Name(MoveTemp(InName)), ToolTip(MoveTemp(InToolTip)), State(InState)
30 Пустое тело функции.
```

<a id="sym-139357"></a>

## UE::MultiUserClient::SActiveSessionToolbar::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 37 · function

```
UE::MultiUserClient::SActiveSessionToolbar::SLATE_BEGIN_ARGS(SActiveSessionToolbar)
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-139358"></a>

## UE::MultiUserClient::SActiveSessionToolbar::SLATE_NAMED_SLOT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 40 · prototype

```
UE::MultiUserClient::SActiveSessionToolbar::SLATE_NAMED_SLOT(FArguments,TabArea)
```

[Одноимённые определения макроса](macros.md#macro-1812)

Комментарий исходника

```
Contains the "tab" buttons.
```

<a id="sym-139359"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GetConnectionIconFontInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 57 · prototype

```
FSlateFontInfo UE::MultiUserClient::SActiveSessionToolbar::GetConnectionIconFontInfo() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139346)

Комментарий исходника

```
Status icon and text
```

<a id="sym-139360"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GetConnectionIconColor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 58 · prototype

```
FSlateColor UE::MultiUserClient::SActiveSessionToolbar::GetConnectionIconColor() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139347)

<a id="sym-139361"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GetConnectionIconStyle

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 59 · prototype

```
const FButtonStyle & UE::MultiUserClient::SActiveSessionToolbar::GetConnectionIconStyle() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139348)

<a id="sym-139362"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GetConnectionStatusText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 60 · prototype

```
FText UE::MultiUserClient::SActiveSessionToolbar::GetConnectionStatusText() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139349)

<a id="sym-139363"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GetInitialSendReceiveComboIndex

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 63 · prototype

```
int32 UE::MultiUserClient::SActiveSessionToolbar::GetInitialSendReceiveComboIndex() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139350)

Комментарий исходника

```
Default, Send Only & Receive Only combo box
```

<a id="sym-139364"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GenerateSendReceiveComboItem

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 64 · prototype

```
TSharedRef<SWidget> UE::MultiUserClient::SActiveSessionToolbar::GenerateSendReceiveComboItem(TSharedPtr<FSendReceiveComboItem> InItem) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139351)

<a id="sym-139365"></a>

## UE::MultiUserClient::SActiveSessionToolbar::HandleSendReceiveChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 65 · prototype

```
void UE::MultiUserClient::SActiveSessionToolbar::HandleSendReceiveChanged(TSharedPtr<FSendReceiveComboItem> Item,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139352)

<a id="sym-139366"></a>

## UE::MultiUserClient::SActiveSessionToolbar::GetRequestedSendReceiveComboText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 66 · prototype

```
FText UE::MultiUserClient::SActiveSessionToolbar::GetRequestedSendReceiveComboText() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139353)

<a id="sym-139367"></a>

## UE::MultiUserClient::SActiveSessionToolbar::IsStatusBarLeaveSessionVisible

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 69 · prototype

```
bool UE::MultiUserClient::SActiveSessionToolbar::IsStatusBarLeaveSessionVisible() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139354)

Комментарий исходника

```
Handling for leave session button
```

<a id="sym-139368"></a>

## UE::MultiUserClient::SActiveSessionToolbar::OnClickLeaveSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/SActiveSessionToolbar.h, строка 70 · prototype

```
FReply UE::MultiUserClient::SActiveSessionToolbar::OnClickLeaveSession() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139355)

<a id="sym-139369"></a>

## UE::MultiUserClient::STabArea::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabArea.cpp, строка 11 · function

```
void UE::MultiUserClient::STabArea::Construct(const FArguments & InArgs)
```

AST · строки 11–45

```
13 Объявляет — const TSharedRef<SHorizontalBox> Content = SNew(SHorizontalBox);
14 Перебор — for (const FTabEntry& Entry : InArgs._Tabs)
16   Объявляет — const int32 ButtonIndex = TabButtons.Num();
18   Объявляет — TSharedPtr<STabButton> Button;
19   Операция — Content->AddSlot() .Padding(InArgs._Padding) [ SAssignNew(Button, STabButton) .OnActivated_Lambda([this, OnTabSelected = Entry.OnTabSelected, ButtonIndex]() { OnButtonActivated(ButtonIndex); OnTabSelected.ExecuteIfBound(); }) [ Entry.ButtonContent.Widget ] ]
33   Вызывает TabButtons.Emplace(Button.ToSharedRef())
36 Если (ensure(TabButtons.IsValidIndex(InArgs._ActiveTabIndex)))
38   Вызывает TabButtons[InArgs._ActiveTabIndex]->Activate()
41 Операция — ChildSlot [ Content ]
```

<a id="sym-139370"></a>

## UE::MultiUserClient::STabArea::Construct::__anon9df7cd290102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabArea.cpp, строка 24 · function

```
UE::MultiUserClient::STabArea::Construct::__anon9df7cd290102()
```

Лямбда AST · строки 24–27

```
23 Захват лямбды — [this, OnTabSelected = Entry.OnTabSelected, ButtonIndex]
25 Вызывает OnButtonActivated(ButtonIndex)
26 Вызывает OnTabSelected.ExecuteIfBound()
```

<a id="sym-139371"></a>

## UE::MultiUserClient::STabArea::SetButtonActivated

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabArea.cpp, строка 47 · function

```
void UE::MultiUserClient::STabArea::SetButtonActivated(int32 ButtonIndex)
```

AST · строки 47–54

```
49 Если (ensure(TabButtons.IsValidIndex(ButtonIndex)))
51   Вызывает TabButtons[ButtonIndex]->Activate()
52   Вызывает OnButtonActivated(ButtonIndex)
```

<a id="sym-139372"></a>

## UE::MultiUserClient::STabArea::OnButtonActivated

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabArea.cpp, строка 56 · function

```
void UE::MultiUserClient::STabArea::OnButtonActivated(int32 ButtonIndex)
```

AST · строки 56–65

```
58 Цикл — for (int32 i = 0; i < TabButtons.Num(); ++i)
60   Если (ButtonIndex != i)
62     Вызывает TabButtons[i]->Deactivate()
```

<a id="sym-139373"></a>

## UE::MultiUserClient::STabArea::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabArea.h, строка 26 · function

```
UE::MultiUserClient::STabArea::SLATE_BEGIN_ARGS(STabArea)
```

AST · строки 26–28

```
27 Инициализирует — : _Padding(3.f)
28 Пустое тело функции.
```

<a id="sym-139374"></a>

## UE::MultiUserClient::STabArea::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabArea.h, строка 30 · prototype

```
UE::MultiUserClient::STabArea::SLATE_ARGUMENT(TArray<FTabEntry>,Tabs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The tabs to create
```

<a id="sym-139375"></a>

## UE::MultiUserClient::STabArea::SetButtonActivated

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabArea.h, строка 41 · prototype

```
void UE::MultiUserClient::STabArea::SetButtonActivated(int32 ButtonIndex)
```

[Разбор связанной реализации](symbols-0140.md#sym-139371)

Комментарий исходника

```
Informs the owning view has manually changed to the content displayed by ButtonIndex. Make the button appear selected.
```

<a id="sym-139376"></a>

## UE::MultiUserClient::STabArea::OnButtonActivated

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabArea.h, строка 49 · prototype

```
void UE::MultiUserClient::STabArea::OnButtonActivated(int32 ButtonIndex)
```

[Разбор связанной реализации](symbols-0140.md#sym-139372)

Комментарий исходника

```
Called when the button at TabButtons[ButtonIndex] is activated.
```

<a id="sym-139377"></a>

## UE::MultiUserClient::STabButton::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabButton.cpp, строка 11 · function

```
void UE::MultiUserClient::STabButton::Construct(const FArguments & InArgs)
```

AST · строки 11–25

```
13 Записывает в OnActivatedDelegate значение InArgs._OnActivated
15 Операция — ChildSlot [ SNew(SCheckBox) .Style(FConcertFrontendStyle::Get(), TEXT("Concert.TabButton")) .IsChecked(this, &STabButton::IsChecked) .OnCheckStateChanged(this, &STabButton::OnButtonClicked) [ InArgs._ButtonContent.Widget ] ]
```

<a id="sym-139378"></a>

## UE::MultiUserClient::STabButton::IsChecked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabButton.cpp, строка 27 · function

```
ECheckBoxState UE::MultiUserClient::STabButton::IsChecked() const
```

Выбирает возвращаемое выражение по условию bIsActive. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 27–30

```
29 Возвращает bIsActive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-139379"></a>

## UE::MultiUserClient::STabButton::OnButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabButton.cpp, строка 32 · function

```
void UE::MultiUserClient::STabButton::OnButtonClicked(ECheckBoxState NewState)
```

AST · строки 32–39

```
34 Если (!bIsActive)
36   Записывает в bIsActive значение true
37   Вызывает OnActivatedDelegate.ExecuteIfBound()
```

<a id="sym-139380"></a>

## UE::MultiUserClient::STabButton::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabButton.h, строка 18 · function

```
UE::MultiUserClient::STabButton::SLATE_BEGIN_ARGS(STabButton)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-139381"></a>

## UE::MultiUserClient::STabButton::SLATE_EVENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabButton.h, строка 20 · prototype

```
UE::MultiUserClient::STabButton::SLATE_EVENT(FSimpleDelegate,OnActivated)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when this button is clicked and becomes active. Not trigger if it was already active.
```

<a id="sym-139382"></a>

## UE::MultiUserClient::STabButton::Activate

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabButton.h, строка 28 · function

```
void UE::MultiUserClient::STabButton::Activate()
```

Выполняет присваивание bIsActive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в bIsActive значение true
```

<a id="sym-139383"></a>

## UE::MultiUserClient::STabButton::Deactivate

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabButton.h, строка 30 · function

```
void UE::MultiUserClient::STabButton::Deactivate()
```

Выполняет присваивание bIsActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в bIsActive значение false
```

<a id="sym-139384"></a>

## UE::MultiUserClient::STabButton::IsChecked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabButton.h, строка 40 · prototype

```
ECheckBoxState UE::MultiUserClient::STabButton::IsChecked() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139378)

<a id="sym-139385"></a>

## UE::MultiUserClient::STabButton::OnButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ActiveSession/STabButton.h, строка 41 · prototype

```
void UE::MultiUserClient::STabButton::OnButtonClicked(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0140.md#sym-139379)

<a id="sym-139386"></a>

## FClientSessionHistoryController::FClientSessionHistoryController

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.cpp, строка 11 · function

```
FClientSessionHistoryController::FClientSessionHistoryController(TSharedRef<IConcertSyncClient> Client,FName PackageFilter)
```

AST · строки 11–16

```
12 Инициализирует — : FAbstractSessionHistoryController(SSessionHistory::FArguments().PackageFilter(PackageFilter)) , Client(MoveTemp(Client))
15 Вызывает SubscribeToWorkspaceEvents()
```

<a id="sym-139387"></a>

## FClientSessionHistoryController::~FClientSessionHistoryController

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.cpp, строка 18 · function

```
FClientSessionHistoryController::~FClientSessionHistoryController()
```

AST · строки 18–31

```
20 Если (const TSharedPtr<IConcertSyncClient> ClientPtr = Client.Pin())
22   Вызывает ClientPtr->OnWorkspaceStartup().RemoveAll(this)
23   Вызывает ClientPtr->OnWorkspaceShutdown().RemoveAll(this)
26 Если (const TSharedPtr<IConcertClientWorkspace> WorkspacePtr = Workspace.Pin())
28   Вызывает WorkspacePtr->OnActivityAddedOrUpdated().RemoveAll(this)
29   Вызывает WorkspacePtr->OnWorkspaceSynchronized().RemoveAll(this)
```

<a id="sym-139388"></a>

## FClientSessionHistoryController::GetActivities

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.cpp, строка 33 · function

```
void FClientSessionHistoryController::GetActivities(int64 MaximumNumberOfActivities,TMap<FGuid,FConcertClientInfo> & EndpointClientInfoMap,TArray<FConcertSessionActivity> & FetchedActivities) const
```

AST · строки 33–41

```
35 Если (const TSharedPtr<IConcertClientWorkspace> WorkspacePtr = Workspace.Pin())
37   Объявляет — const int64 LastActivityId = WorkspacePtr->GetLastActivityId();
38   Объявляет — const int64 FirstActivityIdToFetch = FMath::Max<int64>(1, LastActivityId - MaximumNumberOfActivities);
39   Вызывает WorkspacePtr->GetActivities(FirstActivityIdToFetch, MaximumNumberOfActivities, EndpointClientInfoMap, FetchedActivities)
```

<a id="sym-139389"></a>

## FClientSessionHistoryController::GetPackageEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.cpp, строка 43 · function

```
bool FClientSessionHistoryController::GetPackageEvent(const FConcertSessionActivity & Activity,FConcertSyncPackageEventMetaData & OutPackageEvent) const
```

AST · строки 43–52

```
45 Если (TSharedPtr<IConcertClientWorkspace> WorkspacePtr = Workspace.Pin())
48   Возвращает WorkspacePtr->FindPackageEvent(Activity.Activity.EventId, OutPackageEvent)
51 Возвращает false
```

<a id="sym-139390"></a>

## FClientSessionHistoryController::GetTransactionEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.cpp, строка 54 · function

```
TFuture<TOptional<FConcertSyncTransactionEvent>> FClientSessionHistoryController::GetTransactionEvent(const FConcertSessionActivity & Activity) const
```

AST · строки 54–63

```
56 Если (TSharedPtr<IConcertClientWorkspace> WorkspacePtr = Workspace.Pin())
59   Возвращает WorkspacePtr->FindOrRequestTransactionEvent(Activity.Activity.EventId, /*bMetaDataOnly*/false)
62 Возвращает MakeFulfilledPromise<TOptional<FConcertSyncTransactionEvent>>().GetFuture()
```

<a id="sym-139391"></a>

## FClientSessionHistoryController::SubscribeToWorkspaceEvents

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.cpp, строка 65 · function

```
void FClientSessionHistoryController::SubscribeToWorkspaceEvents()
```

AST · строки 65–80

```
67 Объявляет — TSharedPtr<IConcertSyncClient> ClientPtr = Client.Pin();
68 Вызывает checkf(ClientPtr, TEXT("We're supposed to be in the constructor where the Client should still be valid!"))
71 Вызывает ClientPtr->OnWorkspaceStartup().AddRaw(this, &FClientSessionHistoryController::HandleWorkspaceStartup)
72 Вызывает ClientPtr->OnWorkspaceShutdown().AddRaw(this, &FClientSessionHistoryController::HandleWorkspaceShutdown)
74 Если (TSharedPtr<IConcertClientWorkspace> WorkspacePtr = ClientPtr->GetWorkspace())
76   Записывает в Workspace значение WorkspacePtr
77   Вызывает RegisterWorkspaceHandler()
78   Вызывает ReloadActivities()
```

<a id="sym-139392"></a>

## FClientSessionHistoryController::RegisterWorkspaceHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.cpp, строка 82 · function

```
void FClientSessionHistoryController::RegisterWorkspaceHandler()
```

AST · строки 82–91

```
84 Объявляет — TSharedPtr<IConcertClientWorkspace> WorkspacePtr = Workspace.Pin();
85 Если (WorkspacePtr.IsValid())
88   Вызывает WorkspacePtr->OnActivityAddedOrUpdated().AddRaw(this, &FClientSessionHistoryController::HandleActivityAddedOrUpdated)
89   Вызывает WorkspacePtr->OnWorkspaceSynchronized().AddRaw(this, &FClientSessionHistoryController::ReloadActivities)
```

<a id="sym-139393"></a>

## FClientSessionHistoryController::HandleWorkspaceStartup

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.cpp, строка 92 · function

```
void FClientSessionHistoryController::HandleWorkspaceStartup(const TSharedPtr<IConcertClientWorkspace> & NewWorkspace)
```

AST · строки 92–96

```
94 Записывает в Workspace значение NewWorkspace
95 Вызывает RegisterWorkspaceHandler()
```

<a id="sym-139394"></a>

## FClientSessionHistoryController::HandleWorkspaceShutdown

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.cpp, строка 98 · function

```
void FClientSessionHistoryController::HandleWorkspaceShutdown(const TSharedPtr<IConcertClientWorkspace> & WorkspaceShuttingDown)
```

AST · строки 98–105

```
100 Если (WorkspaceShuttingDown == Workspace)
102   Вызывает Workspace.Reset()
103   Вызывает ReloadActivities()
```

<a id="sym-139395"></a>

## FClientSessionHistoryController::HandleActivityAddedOrUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.cpp, строка 107 · function

```
void FClientSessionHistoryController::HandleActivityAddedOrUpdated(const FConcertClientInfo & InClientInfo,const FConcertSyncActivity & InActivity,const FStructOnScope & InActivitySummary)
```

AST · строки 107–110

```
109 Вызывает GetSessionHistory()->HandleActivityAddedOrUpdated(InClientInfo, InActivity, InActivitySummary)
```

<a id="sym-139396"></a>

## FClientSessionHistoryController::FClientSessionHistoryController

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.h, строка 19 · prototype

```
FClientSessionHistoryController::FClientSessionHistoryController(TSharedRef<IConcertSyncClient> Client,FName PackageFilter=EName::None)
```

[Разбор связанной реализации](symbols-0140.md#sym-139386)

<a id="sym-139397"></a>

## FClientSessionHistoryController::GetActivities

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.h, строка 25 · prototype

```
void FClientSessionHistoryController::GetActivities(int64 MaximumNumberOfActivities,TMap<FGuid,FConcertClientInfo> & EndpointClientInfoMap,TArray<FConcertSessionActivity> & FetchedActivities) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139388)

Комментарий исходника

```
~ Begin FAbstractSessionHistoryController Interface
```

<a id="sym-139398"></a>

## FClientSessionHistoryController::GetPackageEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.h, строка 26 · prototype

```
bool FClientSessionHistoryController::GetPackageEvent(const FConcertSessionActivity & Activity,FConcertSyncPackageEventMetaData & OutPackageEvent) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139389)

<a id="sym-139399"></a>

## FClientSessionHistoryController::GetTransactionEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.h, строка 27 · prototype

```
TFuture<TOptional<FConcertSyncTransactionEvent>> FClientSessionHistoryController::GetTransactionEvent(const FConcertSessionActivity & Activity) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139390)

<a id="sym-139400"></a>

## FClientSessionHistoryController::SubscribeToWorkspaceEvents

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.h, строка 38 · prototype

```
void FClientSessionHistoryController::SubscribeToWorkspaceEvents()
```

[Разбор связанной реализации](symbols-0140.md#sym-139391)

<a id="sym-139401"></a>

## FClientSessionHistoryController::RegisterWorkspaceHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.h, строка 41 · prototype

```
void FClientSessionHistoryController::RegisterWorkspaceHandler()
```

[Разбор связанной реализации](symbols-0140.md#sym-139392)

Комментарий исходника

```
Registers callbacks with the current workspace.
```

<a id="sym-139402"></a>

## FClientSessionHistoryController::HandleWorkspaceStartup

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.h, строка 44 · prototype

```
void FClientSessionHistoryController::HandleWorkspaceStartup(const TSharedPtr<IConcertClientWorkspace> & NewWorkspace)
```

[Разбор связанной реализации](symbols-0140.md#sym-139393)

Комментарий исходника

```
Workspace events
```

<a id="sym-139403"></a>

## FClientSessionHistoryController::HandleWorkspaceShutdown

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.h, строка 45 · prototype

```
void FClientSessionHistoryController::HandleWorkspaceShutdown(const TSharedPtr<IConcertClientWorkspace> & WorkspaceShuttingDown)
```

[Разбор связанной реализации](symbols-0140.md#sym-139394)

<a id="sym-139404"></a>

## FClientSessionHistoryController::HandleActivityAddedOrUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/ClientSessionHistoryController.h, строка 46 · prototype

```
void FClientSessionHistoryController::HandleActivityAddedOrUpdated(const FConcertClientInfo & InClientInfo,const FConcertSyncActivity & InActivity,const FStructOnScope & InActivitySummary)
```

[Разбор связанной реализации](symbols-0140.md#sym-139395)

<a id="sym-139405"></a>

## FConcertClientSessionBrowserController::FConcertClientSessionBrowserController

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 19 · function

```
FConcertClientSessionBrowserController::FConcertClientSessionBrowserController(IConcertClientPtr InConcertClient)
```

AST · строки 19–33

```
21 Вызывает check(InConcertClient.IsValid())
22 Вызывает check(InConcertClient->IsConfigured())
23 Записывает в ConcertClient значение InConcertClient
29 Вызывает ConcertClient->StartDiscovery()
32 Вызывает TickServersAndSessionsDiscovery()
```

<a id="sym-139406"></a>

## FConcertClientSessionBrowserController::~FConcertClientSessionBrowserController

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 35 · function

```
FConcertClientSessionBrowserController::~FConcertClientSessionBrowserController()
```

AST · строки 35–41

```
37 Если (ConcertClient.IsValid())
39   Вызывает ConcertClient->StopDiscovery()
```

<a id="sym-139407"></a>

## FConcertClientSessionBrowserController::GetClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 43 · function

```
const TArray<FConcertSessionClientInfo> & FConcertClientSessionBrowserController::GetClients(const FGuid & AdminEndpoint,const FGuid & SessionId) const
```

Границы Ctags · строки 43–54

```
46 Если (ClientMonitoredSession.IsSet() && ClientMonitoredSession->Session->ServerInfo.AdminEndpointId == AdminEndpoint && ClientMonitoredSession->Session->SessionInfo.SessionId == SessionId)
48   Возвращает ClientMonitoredSession->Session->Clients
52 Объявляет — static TArray<FConcertSessionClientInfo> EmptyClientList;
53 Возвращает EmptyClientList
```

<a id="sym-139408"></a>

## FConcertClientSessionBrowserController::JoinSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 56 · function

```
void FConcertClientSessionBrowserController::JoinSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId)
```

Передаёт управление ConcertClient->JoinSession с аргументами ServerAdminEndpointId, SessionId. Сам вызов записан как отдельная инструкция.

AST · строки 56–61

```
60 Вызывает ConcertClient->JoinSession(ServerAdminEndpointId, SessionId)
```

<a id="sym-139409"></a>

## FConcertClientSessionBrowserController::GetActiveSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 63 · function

```
TOptional<FConcertSessionInfo> FConcertClientSessionBrowserController::GetActiveSessionInfo(const FGuid & AdminEndpoint,const FGuid & SessionId) const
```

AST · строки 63–71

```
65 Объявляет — const TSharedPtr<FClientActiveSessionInfo>* SessionInfo = ActiveSessions.FindByPredicate([&AdminEndpoint, &SessionId](const TSharedPtr<FActiveSessionInfo>& MatchCandidate) { return MatchCandidate->ServerInfo.AdminEndpointId == AdminEndpoint && MatchCandidate->SessionInfo.SessionId == SessionId; });
70 Возвращает SessionInfo != nullptr ? (*SessionInfo)->SessionInfo : TOptional<FConcertSessionInfo>{}
```

<a id="sym-139410"></a>

## FConcertClientSessionBrowserController::GetActiveSessionInfo::__anon15731b320102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 66 · function

```
FConcertClientSessionBrowserController::GetActiveSessionInfo::__anon15731b320102(const TSharedPtr<FActiveSessionInfo>& MatchCandidate)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [&AdminEndpoint, &SessionId]
67 Возвращает MatchCandidate->ServerInfo.AdminEndpointId == AdminEndpoint && MatchCandidate->SessionInfo.SessionId == SessionId
```

<a id="sym-139411"></a>

## FConcertClientSessionBrowserController::GetArchivedSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 73 · function

```
TOptional<FConcertSessionInfo> FConcertClientSessionBrowserController::GetArchivedSessionInfo(const FGuid & AdminEndpoint,const FGuid & SessionId) const
```

AST · строки 73–81

```
75 Объявляет — const TSharedPtr<FClientArchivedSessionInfo>* SessionInfo = ArchivedSessions.FindByPredicate([&AdminEndpoint, &SessionId](const TSharedPtr<FArchivedSessionInfo>& MatchCandidate) { return MatchCandidate->ServerInfo.AdminEndpointId == AdminEndpoint && MatchCandidate->SessionInfo.SessionId == SessionId; });
80 Возвращает SessionInfo != nullptr ? (*SessionInfo)->SessionInfo : TOptional<FConcertSessionInfo>{}
```

<a id="sym-139412"></a>

## FConcertClientSessionBrowserController::GetArchivedSessionInfo::__anon15731b320202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 76 · function

```
FConcertClientSessionBrowserController::GetArchivedSessionInfo::__anon15731b320202(const TSharedPtr<FArchivedSessionInfo>& MatchCandidate)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [&AdminEndpoint, &SessionId]
77 Возвращает MatchCandidate->ServerInfo.AdminEndpointId == AdminEndpoint && MatchCandidate->SessionInfo.SessionId == SessionId
```

<a id="sym-139413"></a>

## FConcertClientSessionBrowserController::CreateSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 83 · function

```
void FConcertClientSessionBrowserController::CreateSession(const FGuid & ServerAdminEndpointId,const FString & SessionName,const FString & ProjectName)
```

AST · строки 83–107

```
85 Объявляет — FAsyncRequest& CreateRequest = CreateSessionRequests.AddDefaulted_GetRef();
86 Объявляет — TWeakPtr<uint8, ESPMode::ThreadSafe> CreateRequestExecutionToken = CreateRequest.ResetExecutionToken();
90 Объявляет — FConcertCreateSessionArgs CreateSessionArgs;
91 Записывает в CreateSessionArgs.SessionName значение SessionName
93 Вызывает ConcertClient->CreateSession(ServerAdminEndpointId, CreateSessionArgs).Next([this, CreateRequestExecutionToken, ServerAdminEndpointId, SessionName](EConcertResponseCode ResponseCode) { if (TSharedPtr<uint8, ESPMode::ThreadSafe> ExecutionToken = CreateRequestExecutionToken.Pin()) { if (ResponseCode == EConcertResponseCode::Success) { // Expect to find those session at some point in the future. ExpectedSessionsToDiscover.Add(FPendingSessionDiscovery{ FDateTime::UtcNow(), ServerAdminEndpointId, SessionName }); } // Stop tracking the request. CreateSessionRequests.RemoveAll([&ExecutionToken](const FAsyncRequest& DiscardCandidate) { return DiscardCandidate.FutureExecutionToken == ExecutionToken; }); } })
```

<a id="sym-139414"></a>

## FConcertClientSessionBrowserController::CreateSession::__anon15731b320302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 94 · function

```
FConcertClientSessionBrowserController::CreateSession::__anon15731b320302(EConcertResponseCode ResponseCode)
```

Лямбда AST · строки 94–106

```
93 Захват лямбды — [this, CreateRequestExecutionToken, ServerAdminEndpointId, SessionName]
95 Если (TSharedPtr<uint8, ESPMode::ThreadSafe> ExecutionToken = CreateRequestExecutionToken.Pin())
97   Если (ResponseCode == EConcertResponseCode::Success)
100     Вызывает ExpectedSessionsToDiscover.Add(FPendingSessionDiscovery{ FDateTime::UtcNow(), ServerAdminEndpointId, SessionName })
104   Вызывает CreateSessionRequests.RemoveAll([&ExecutionToken](const FAsyncRequest& DiscardCandidate) { return DiscardCandidate.FutureExecutionToken == ExecutionToken; })
```

<a id="sym-139415"></a>

## FConcertClientSessionBrowserController::CreateSession::__anon15731b320302::__anon15731b320402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 104 · function

```
FConcertClientSessionBrowserController::CreateSession::__anon15731b320302::__anon15731b320402(const FAsyncRequest& DiscardCandidate)
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — [&ExecutionToken]
104 Возвращает DiscardCandidate.FutureExecutionToken == ExecutionToken
```

<a id="sym-139416"></a>

## FConcertClientSessionBrowserController::ArchiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 109 · function

```
void FConcertClientSessionBrowserController::ArchiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & ArchiveName,const FConcertSessionFilter & SessionFilter)
```

AST · строки 109–118

```
113 Объявляет — FConcertArchiveSessionArgs ArchiveSessionArgs;
114 Записывает в ArchiveSessionArgs.SessionId значение SessionId
115 Записывает в ArchiveSessionArgs.ArchiveNameOverride значение ArchiveName
116 Записывает в ArchiveSessionArgs.SessionFilter значение SessionFilter
117 Вызывает ConcertClient->ArchiveSession(ServerAdminEndpointId, ArchiveSessionArgs)
```

<a id="sym-139417"></a>

## FConcertClientSessionBrowserController::RestoreSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 120 · function

```
void FConcertClientSessionBrowserController::RestoreSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & RestoredName,const FConcertSessionFilter & SessionFilter)
```

AST · строки 120–219

```
122 Объявляет — FString ArchivedSessionName;
123 Если (const TOptional<FConcertSessionInfo> SessionInfo = GetArchivedSessionInfo(ServerAdminEndpointId, SessionId))
125   Записывает в ArchivedSessionName значение SessionInfo->SessionName
128 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(FText::Format(LOCTEXT("RestoreSessionDialogTitle", "Restoring {0}"), FText::AsCultureInvariant(ArchivedSessionName))) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(1200, 800)) .IsTopmostWindow(false) // Consider making it always on top? .SupportsMaximize(true) .SupportsMinimize(false);
137 Объявляет — constexpr bool bRequestActivityDetails = true;
140 Объявляет — TSharedPtr<FConcertActivityStream> ActivityStream = MakeShared<FConcertActivityStream>(ConcertClient, ServerAdminEndpointId, SessionId, bRequestActivityDetails);
143 Объявляет — auto ReadActivitiesFn = [ActivityStream](TArray<TSharedPtr<FConcertSessionActivity>>& InOutActivities, int32& OutFetchCount, FText& OutErrorMsg) { return ActivityStream->Read(InOutActivities, OutFetchCount, OutErrorMsg); };
149 Объявляет — auto GetActivityClientInfoFn = [ActivityStream](FGuid EndpointID) { const FConcertClientInfo* Result = ActivityStream->GetActivityClientInfo(EndpointID); return Result ? TOptional<FConcertClientInfo>{ *Result } : TOptional<FConcertClientInfo>{}; };
156 Объявляет — TWeakPtr<IConcertClient, ESPMode::ThreadSafe> WeakClient = ConcertClient;
157 Объявляет — auto OnAcceptRestoreFn = [WeakClient, ServerAdminEndpointId, SessionId, RestoredName, SessionFilter](TSharedPtr<FConcertSessionActivity> SelectedRecoveryActivity) { FConcertCopySessionArgs RestoreSessionArgs; RestoreSessionArgs.bAutoConnect = true; RestoreSessionArgs.SessionId = SessionId; RestoreSessionArgs.SessionName = RestoredName; RestoreSessionArgs.SessionFilter = SessionFilter; RestoreSessionArgs.SessionFilter.bOnlyLiveData = false; // Set which item was selected to recover through. if (SelectedRecoveryActivity) { RestoreSessionArgs.SessionFilter.ActivityIdUpperBound = SelectedRecoveryActivity->Activity.ActivityId; } // else -> Restore the entire session as it. bool bDismissRecoveryWindow = true; // Dismiss the window showing the session activities if (TSharedPtr<IConcertClient, ESPMode::ThreadSafe> ConcertClientPin = WeakClient.Pin()) { // Prompt the user to persist and leave the session. bool bDisconnected = IMultiUserClientModule::Get().DisconnectSession(/*bAlwaysAskConfirmation*/true); if (bDisconnected) { // On success, a new session is created from the archive, the client automatically disconnects from the current session (if any), joins the restored one and SConcertBrowser::HandleSessionConnectionChanged() will transit the UI to the SActiveSession. // On failure: An async notification banner will be displayer to the user. ConcertClientPin->RestoreSession(ServerAdminEndpointId, RestoreSessionArgs); } else // The user declined disconnection. { bDismissRecoveryWindow = false; // Keep the window open, let the client handle it (close/cancel or just restore later). } } else { FAsyncTaskNotificationConfig NotificationConfig; NotificationConfig.bIsHeadless = false; NotificationConfig.bKeepOpenOnFailure = true; NotificationConfig.LogCategory = &LogConcert; FAsyncTaskNotification Notification(NotificationConfig); Notification.SetComplete(LOCTEXT("RecoveryError", "Failed to recover the session"), LOCTEXT("ClientUnavailable", "Concert client unavailable"), /*Success*/ false); } return bDismissRecoveryWindow; };
203 Объявляет — TSharedRef<SConcertSessionRecovery> RestoreWidget = SNew(SConcertSessionRecovery) .ParentWindow(NewWindow) .IntroductionText(LOCTEXT("RecoverSessionIntroductionText", "Select the point in time at which the session should be restored")) .OnFetchActivities_Lambda(ReadActivitiesFn) .OnMapActivityToClient_Lambda(GetActivityClientInfoFn) .OnRestore(OnAcceptRestoreFn) .WithClientAvatarColorColumn(true) .WithClientNameColumn(true) .WithOperationColumn(true) .WithPackageColumn(false) // Even tough the column is not present, the tooltips and summary contains the affected package. .DetailsAreaVisibility(bRequestActivityDetails ? EVisibility::Visible : EVisibility::Collapsed) // The activity stream was configured to pull the activity details. .IsConnectionActivityFilteringEnabled(true) .IsLockActivityFilteringEnabled(true);
217 Вызывает NewWindow->SetContent(RestoreWidget)
218 Вызывает FSlateApplication::Get().AddWindow(NewWindow, true)
```

<a id="sym-139418"></a>

## FConcertClientSessionBrowserController::RestoreSession::__anon15731b320502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 144 · function

```
FConcertClientSessionBrowserController::RestoreSession::__anon15731b320502(TArray<TSharedPtr<FConcertSessionActivity>>& InOutActivities, int32& OutFetchCount, FText& OutErrorMsg)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [ActivityStream]
145 Возвращает ActivityStream->Read(InOutActivities, OutFetchCount, OutErrorMsg)
```

<a id="sym-139419"></a>

## FConcertClientSessionBrowserController::RestoreSession::__anon15731b320602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 150 · function

```
FConcertClientSessionBrowserController::RestoreSession::__anon15731b320602(FGuid EndpointID)
```

Лямбда AST · строки 150–153

```
149 Захват лямбды — [ActivityStream]
151 Объявляет — const FConcertClientInfo* Result = ActivityStream->GetActivityClientInfo(EndpointID);
152 Возвращает Result ? TOptional<FConcertClientInfo>{ *Result } : TOptional<FConcertClientInfo>{}
```

<a id="sym-139420"></a>

## FConcertClientSessionBrowserController::RestoreSession::__anon15731b320702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 158 · function

```
FConcertClientSessionBrowserController::RestoreSession::__anon15731b320702(TSharedPtr<FConcertSessionActivity> SelectedRecoveryActivity)
```

Лямбда AST · строки 158–201

```
157 Захват лямбды — [WeakClient, ServerAdminEndpointId, SessionId, RestoredName, SessionFilter]
159 Объявляет — FConcertCopySessionArgs RestoreSessionArgs;
160 Записывает в RestoreSessionArgs.bAutoConnect значение true
161 Записывает в RestoreSessionArgs.SessionId значение SessionId
162 Записывает в RestoreSessionArgs.SessionName значение RestoredName
163 Записывает в RestoreSessionArgs.SessionFilter значение SessionFilter
164 Записывает в RestoreSessionArgs.SessionFilter.bOnlyLiveData значение false
167 Если (SelectedRecoveryActivity)
169   Записывает в RestoreSessionArgs.SessionFilter.ActivityIdUpperBound значение SelectedRecoveryActivity->Activity.ActivityId
173 Объявляет — bool bDismissRecoveryWindow = true;
175 Если (TSharedPtr<IConcertClient, ESPMode::ThreadSafe> ConcertClientPin = WeakClient.Pin())
178   Объявляет — bool bDisconnected = IMultiUserClientModule::Get().DisconnectSession(/*bAlwaysAskConfirmation*/true);
179   Если (bDisconnected)
183     Вызывает ConcertClientPin->RestoreSession(ServerAdminEndpointId, RestoreSessionArgs)
185   Иначе
187     Записывает в bDismissRecoveryWindow значение false
190 Иначе
192   Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
193   Записывает в NotificationConfig.bIsHeadless значение false
194   Записывает в NotificationConfig.bKeepOpenOnFailure значение true
195   Записывает в NotificationConfig.LogCategory значение &LogConcert
197   Объявляет — FAsyncTaskNotification Notification(NotificationConfig);
198   Вызывает Notification.SetComplete(LOCTEXT("RecoveryError", "Failed to recover the session"), LOCTEXT("ClientUnavailable", "Concert client unavailable"), /*Success*/ false)
200 Возвращает bDismissRecoveryWindow
```

<a id="sym-139421"></a>

## FConcertClientSessionBrowserController::RenameActiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 221 · function

```
void FConcertClientSessionBrowserController::RenameActiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

AST · строки 221–238

```
224 Объявляет — const TSharedPtr<FClientActiveSessionInfo>* SessionInfo = ActiveSessions.FindByPredicate([&ServerAdminEndpointId, &SessionId](const TSharedPtr<FActiveSessionInfo>& MatchCandidate) { return MatchCandidate->ServerInfo.AdminEndpointId == ServerAdminEndpointId && MatchCandidate->SessionInfo.SessionId == SessionId; });
229 Вызывает check(SessionInfo)
230 Вызывает ConcertClient->RenameSession(ServerAdminEndpointId, SessionId, NewName).Next([ActiveSessionInfo = *SessionInfo](EConcertResponseCode Response) { if (Response != EConcertResponseCode::Success) { ActiveSessionInfo->bSessionNameDirty = true; // Renamed failed, the UI may be displaying the wrong name. Force the UI to update against the latest cached values. } // else -> Succeeded -> TickServersAndSessionsDiscovery() will pick up the new name. })
```

<a id="sym-139422"></a>

## FConcertClientSessionBrowserController::RenameActiveSession::__anon15731b320802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 225 · function

```
FConcertClientSessionBrowserController::RenameActiveSession::__anon15731b320802(const TSharedPtr<FActiveSessionInfo>& MatchCandidate)
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [&ServerAdminEndpointId, &SessionId]
226 Возвращает MatchCandidate->ServerInfo.AdminEndpointId == ServerAdminEndpointId && MatchCandidate->SessionInfo.SessionId == SessionId
```

<a id="sym-139423"></a>

## FConcertClientSessionBrowserController::RenameActiveSession::__anon15731b320902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 231 · function

```
FConcertClientSessionBrowserController::RenameActiveSession::__anon15731b320902(EConcertResponseCode Response)
```

Лямбда AST · строки 231–237

```
230 Захват лямбды — [ActiveSessionInfo = *SessionInfo]
232 Если (Response != EConcertResponseCode::Success)
234   Записывает в ActiveSessionInfo->bSessionNameDirty значение true
```

<a id="sym-139424"></a>

## FConcertClientSessionBrowserController::RenameArchivedSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 240 · function

```
void FConcertClientSessionBrowserController::RenameArchivedSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

AST · строки 240–257

```
243 Объявляет — const TSharedPtr<FClientArchivedSessionInfo>* SessionInfo = ArchivedSessions.FindByPredicate([&ServerAdminEndpointId, &SessionId](const TSharedPtr<FArchivedSessionInfo>& MatchCandidate) { return MatchCandidate->ServerInfo.AdminEndpointId == ServerAdminEndpointId && MatchCandidate->SessionInfo.SessionId == SessionId; });
248 Вызывает check(SessionInfo)
249 Вызывает ConcertClient->RenameSession(ServerAdminEndpointId, SessionId, NewName).Next([SessionInfo = *SessionInfo](EConcertResponseCode Response) { if (Response != EConcertResponseCode::Success) { SessionInfo->bSessionNameDirty = true; // Renamed failed, the UI may be displaying the wrong name. Force the UI to update against the latest cached values. } // else -> Succeeded -> TickServersAndSessionsDiscovery() will pick up the new name. })
```

<a id="sym-139425"></a>

## FConcertClientSessionBrowserController::RenameArchivedSession::__anon15731b320a02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 244 · function

```
FConcertClientSessionBrowserController::RenameArchivedSession::__anon15731b320a02(const TSharedPtr<FArchivedSessionInfo>& MatchCandidate)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [&ServerAdminEndpointId, &SessionId]
245 Возвращает MatchCandidate->ServerInfo.AdminEndpointId == ServerAdminEndpointId && MatchCandidate->SessionInfo.SessionId == SessionId
```

<a id="sym-139426"></a>

## FConcertClientSessionBrowserController::RenameArchivedSession::__anon15731b320b02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 250 · function

```
FConcertClientSessionBrowserController::RenameArchivedSession::__anon15731b320b02(EConcertResponseCode Response)
```

Лямбда AST · строки 250–256

```
249 Захват лямбды — [SessionInfo = *SessionInfo]
251 Если (Response != EConcertResponseCode::Success)
253   Записывает в SessionInfo->bSessionNameDirty значение true
```

<a id="sym-139427"></a>

## FConcertClientSessionBrowserController::CanRenameActiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 259 · function

```
bool FConcertClientSessionBrowserController::CanRenameActiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

Возвращает результат CanDeleteActiveSession с аргументами ServerAdminEndpointId, SessionId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает CanDeleteActiveSession(ServerAdminEndpointId, SessionId)
```

<a id="sym-139428"></a>

## FConcertClientSessionBrowserController::CanRenameArchivedSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 264 · function

```
bool FConcertClientSessionBrowserController::CanRenameArchivedSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

Возвращает результат CanDeleteArchivedSession с аргументами ServerAdminEndpointId, SessionId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает CanDeleteArchivedSession(ServerAdminEndpointId, SessionId)
```

<a id="sym-139429"></a>

## FConcertClientSessionBrowserController::DeleteSessions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 269 · function

```
void FConcertClientSessionBrowserController::DeleteSessions(const FGuid & ServerAdminEndpointId,const TArray<FGuid> & SessionIds)
```

AST · строки 269–284

```
272 Если (SessionIds.Num() == 1)
275   Вызывает ConcertClient->DeleteSession(ServerAdminEndpointId, SessionIds[0])
277 Иначе
279   Объявляет — TSet<FGuid> SessionIdSet;
280   Вызывает Algo::Transform(SessionIds, SessionIdSet, [](const FGuid& SessionId) { return SessionId; })
282   Вызывает ConcertClient->BatchDeleteSessions(ServerAdminEndpointId, { SessionIdSet, EBatchSessionDeletionFlags::SkipForbiddenSessions })
```

<a id="sym-139430"></a>

## FConcertClientSessionBrowserController::DeleteSessions::__anon15731b320c02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 280 · function

```
FConcertClientSessionBrowserController::DeleteSessions::__anon15731b320c02(const FGuid& SessionId)
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — []
280 Возвращает SessionId
```

<a id="sym-139431"></a>

## FConcertClientSessionBrowserController::CanDeleteActiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 286 · function

```
bool FConcertClientSessionBrowserController::CanDeleteActiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

AST · строки 286–295

```
288 Объявляет — const TSharedPtr<FClientActiveSessionInfo>* SessionInfo = ActiveSessions.FindByPredicate([&ServerAdminEndpointId, &SessionId](const TSharedPtr<FActiveSessionInfo>& MatchCandidate) { return MatchCandidate->ServerInfo.AdminEndpointId == ServerAdminEndpointId && MatchCandidate->SessionInfo.SessionId == SessionId; });
294 Возвращает SessionInfo == nullptr ? false : ConcertClient->IsOwnerOf((*SessionInfo)->SessionInfo)
```

<a id="sym-139432"></a>

## FConcertClientSessionBrowserController::CanDeleteActiveSession::__anon15731b320d02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 289 · function

```
FConcertClientSessionBrowserController::CanDeleteActiveSession::__anon15731b320d02(const TSharedPtr<FActiveSessionInfo>& MatchCandidate)
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [&ServerAdminEndpointId, &SessionId]
290 Возвращает MatchCandidate->ServerInfo.AdminEndpointId == ServerAdminEndpointId && MatchCandidate->SessionInfo.SessionId == SessionId
```

<a id="sym-139433"></a>

## FConcertClientSessionBrowserController::CanDeleteArchivedSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 297 · function

```
bool FConcertClientSessionBrowserController::CanDeleteArchivedSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

AST · строки 297–306

```
299 Объявляет — const TSharedPtr<FClientArchivedSessionInfo>* SessionInfo = ArchivedSessions.FindByPredicate([&ServerAdminEndpointId, &SessionId](const TSharedPtr<FArchivedSessionInfo>& MatchCandidate) { return MatchCandidate->ServerInfo.AdminEndpointId == ServerAdminEndpointId && MatchCandidate->SessionInfo.SessionId == SessionId; });
305 Возвращает SessionInfo == nullptr ? false : ConcertClient->IsOwnerOf((*SessionInfo)->SessionInfo)
```

<a id="sym-139434"></a>

## FConcertClientSessionBrowserController::CanDeleteArchivedSession::__anon15731b320e02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 300 · function

```
FConcertClientSessionBrowserController::CanDeleteArchivedSession::__anon15731b320e02(const TSharedPtr<FArchivedSessionInfo>& MatchCandidate)
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [&ServerAdminEndpointId, &SessionId]
301 Возвращает MatchCandidate->ServerInfo.AdminEndpointId == ServerAdminEndpointId && MatchCandidate->SessionInfo.SessionId == SessionId
```

<a id="sym-139435"></a>

## FConcertClientSessionBrowserController::TickServersAndSessionsDiscovery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 308 · function

```
TPair<uint32,uint32> FConcertClientSessionBrowserController::TickServersAndSessionsDiscovery()
```

AST · строки 308–315

```
311 Вызывает UpdateSessionsAsync()
314 Возвращает MakeTuple(ServerListVersion, SessionListVersion)
```

<a id="sym-139436"></a>

## FConcertClientSessionBrowserController::TickClientsDiscovery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 317 · function

```
uint32 FConcertClientSessionBrowserController::TickClientsDiscovery(const FGuid & ServerAdminEndpointId,const FGuid & SessionId)
```

AST · строки 317–324

```
320 Вызывает UpdateClientsAsync(ServerAdminEndpointId, SessionId)
323 Возвращает ClientListVersion
```

<a id="sym-139437"></a>

## FConcertClientSessionBrowserController::GetAndClearDiscoveryUpdateFlag

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 326 · function

```
bool FConcertClientSessionBrowserController::GetAndClearDiscoveryUpdateFlag()
```

AST · строки 326–331

```
328 Объявляет — bool bOldCacheChanged = bCacheUpdated;
329 Записывает в bCacheUpdated значение false
330 Возвращает bOldCacheChanged
```

<a id="sym-139438"></a>

## FConcertClientSessionBrowserController::UpdateSessionsAsync

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 333 · function

```
void FConcertClientSessionBrowserController::UpdateSessionsAsync()
```

AST · строки 333–399

```
336 Объявляет — TArray<FConcertServerInfo> OnlineServers = ConcertClient->GetKnownServers();
337 Если (IgnoredServers.Num())
339   Вызывает OnlineServers.RemoveAll([this](const FConcertServerInfo& ServerInfo) { return IgnoredServers.Contains(ServerInfo.ServerName); })
342 Объявляет — bool bServerListVersionUpdated = false;
345 Перебор — for (const FConcertServerInfo& ServerInfo : Servers)
348   Если (!OnlineServers.ContainsByPredicate([this, &ServerInfo](const FConcertServerInfo& Visited) { return ServerInfo.InstanceInfo.InstanceId == Visited.InstanceInfo.InstanceId; }))
351     Вызывает ActiveSessions.RemoveAll([this, &ServerInfo](const TSharedPtr<FActiveSessionInfo>& ActiveSessionInfo) { if (ServerInfo.InstanceInfo.InstanceId == ActiveSessionInfo->ServerInfo.InstanceInfo.InstanceId) { OnActiveSessionDiscarded(*ActiveSessionInfo); return true; } return false; })
362     Вызывает ArchivedSessions.RemoveAll([this, &ServerInfo](const TSharedPtr<FArchivedSessionInfo>& ArchivedSessionInfo) { if (ServerInfo.InstanceInfo.InstanceId == ArchivedSessionInfo->ServerInfo.InstanceInfo.InstanceId) { OnArchivedSessionDiscarded(*ArchivedSessionInfo); return true; } return false; })
373     Вызывает ActiveSessionRequests.Remove(ServerInfo.InstanceInfo.InstanceId)
374     Вызывает ArchivedSessionRequests.Remove(ServerInfo.InstanceInfo.InstanceId)
377     Операция — ServerListVersion++
378     Записывает в bServerListVersionUpdated значение true
383 Перебор — for (const FConcertServerInfo& ServerInfo : OnlineServers)
386   Если (!bServerListVersionUpdated && !Servers.ContainsByPredicate([&ServerInfo](const FConcertServerInfo& Visited) { return ServerInfo.InstanceInfo.InstanceId == Visited.InstanceInfo.InstanceId; }))
388     Операция — ServerListVersion++
389     Записывает в bServerListVersionUpdated значение true
393   Вызывает UpdateActiveSessionsAsync(ServerInfo)
394   Вызывает UpdateArchivedSessionsAsync(ServerInfo)
398 Записывает в Servers значение MoveTemp(OnlineServers)
```

<a id="sym-139439"></a>

## FConcertClientSessionBrowserController::UpdateSessionsAsync::__anon15731b320f02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 339 · function

```
FConcertClientSessionBrowserController::UpdateSessionsAsync::__anon15731b320f02(const FConcertServerInfo& ServerInfo)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — [this]
339 Возвращает IgnoredServers.Contains(ServerInfo.ServerName)
```

<a id="sym-139440"></a>

## FConcertClientSessionBrowserController::UpdateSessionsAsync::__anon15731b321002

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 348 · function

```
FConcertClientSessionBrowserController::UpdateSessionsAsync::__anon15731b321002(const FConcertServerInfo& Visited)
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — [this, &ServerInfo]
348 Возвращает ServerInfo.InstanceInfo.InstanceId == Visited.InstanceInfo.InstanceId
```

<a id="sym-139441"></a>

## FConcertClientSessionBrowserController::UpdateSessionsAsync::__anon15731b321102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 352 · function

```
FConcertClientSessionBrowserController::UpdateSessionsAsync::__anon15731b321102(const TSharedPtr<FActiveSessionInfo>& ActiveSessionInfo)
```

Лямбда AST · строки 352–359

```
351 Захват лямбды — [this, &ServerInfo]
353 Если (ServerInfo.InstanceInfo.InstanceId == ActiveSessionInfo->ServerInfo.InstanceInfo.InstanceId)
355   Вызывает OnActiveSessionDiscarded(*ActiveSessionInfo)
356   Возвращает true
358 Возвращает false
```

<a id="sym-139442"></a>

## FConcertClientSessionBrowserController::UpdateSessionsAsync::__anon15731b321202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 363 · function

```
FConcertClientSessionBrowserController::UpdateSessionsAsync::__anon15731b321202(const TSharedPtr<FArchivedSessionInfo>& ArchivedSessionInfo)
```

Лямбда AST · строки 363–370

```
362 Захват лямбды — [this, &ServerInfo]
364 Если (ServerInfo.InstanceInfo.InstanceId == ArchivedSessionInfo->ServerInfo.InstanceInfo.InstanceId)
366   Вызывает OnArchivedSessionDiscarded(*ArchivedSessionInfo)
367   Возвращает true
369 Возвращает false
```

<a id="sym-139443"></a>

## FConcertClientSessionBrowserController::UpdateSessionsAsync::__anon15731b321302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 386 · function

```
FConcertClientSessionBrowserController::UpdateSessionsAsync::__anon15731b321302(const FConcertServerInfo& Visited)
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — [&ServerInfo]
386 Возвращает ServerInfo.InstanceInfo.InstanceId == Visited.InstanceInfo.InstanceId
```

<a id="sym-139444"></a>

## FConcertClientSessionBrowserController::UpdateActiveSessionsAsync

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 401 · function

```
void FConcertClientSessionBrowserController::UpdateActiveSessionsAsync(const FConcertServerInfo & ServerInfo)
```

AST · строки 401–486

```
404 Объявляет — FAsyncRequest& ListActiveSessionAsyncRequest = ActiveSessionRequests.FindOrAdd(ServerInfo.InstanceInfo.InstanceId);
405 Если (ListActiveSessionAsyncRequest.IsOngoing())
408   Завершает вызов без значения
412 Объявляет — TWeakPtr<uint8, ESPMode::ThreadSafe> ListActiveSessionExecutionToken = ListActiveSessionAsyncRequest.ResetExecutionToken();
415 Объявляет — FDateTime ListRequestTimestamp = FDateTime::UtcNow();
418 Записывает в ListActiveSessionAsyncRequest.Future значение ConcertClient->GetLiveSessions(ServerInfo.AdminEndpointId) .Next([this, ServerInfo, ListActiveSessionExecutionToken, ListRequestTimestamp](const FConcertAdmin_GetSessionsResponse& Response) { // If the future is disarmed. if (!ListActiveSessionExecutionToken.IsValid()) { // Don't go further, the future execution was canceled, maybe because this object was deleted, the server removed from the list or it wasn't safe to get this future executing. return; } // If the server responded. if (Response.ResponseCode == EConcertResponseCode::Success) { bInitialActiveSessionQueryResponded = true; // Remove from the cache any session that were deleted from 'Server' since the last update. Find which one were renamed. ActiveSessions.RemoveAll([this, &ServerInfo, &Response](const TSharedPtr<FClientActiveSessionInfo>& DiscardCandidate) { // If the candidate is owned by another server. if (DiscardCandidate->ServerInfo.InstanceInfo.InstanceId != ServerInfo.InstanceInfo.InstanceId) { return false; // Keep that session, it's owned by another server.
					}
					// If the candidate is still active.
					else if (const FConcertSessionInfo* SessionFromServer = Response.Sessions.FindByPredicate([DiscardCandidate](const FConcertSessionInfo& MatchCandidate) { return DiscardCandidate->SessionInfo.SessionId == MatchCandidate.SessionId; }))
					{
						// Don't discard the session, it is still active, but check if it was renamed. if (SessionFromServer->SessionName != DiscardCandidate->SessionInfo.SessionName) { DiscardCandidate->SessionInfo.SessionName = SessionFromServer->SessionName; // Update the session name. OnActiveSessionRenamed(*DiscardCandidate, SessionFromServer->SessionName); } else if (DiscardCandidate->bSessionNameDirty) // Renaming this particular session failed? { OnActiveSessionListDirty(); // UI optimistically updated a session name from a rename, but it failed on the server. The controller caches the latest official server list unmodified. Force the client to resync its list against the cache. DiscardCandidate->bSessionNameDirty = false; } return false; // Don't remove the session, it's still active. } // The session is not active anymore on the server, it was discarded. OnActiveSessionDiscarded(*DiscardCandidate); return true; }); // Add to the cache any session that was added to 'Server' since the last update. for (const FConcertSessionInfo& SessionInfo : Response.Sessions) { // Try to find the session in the list of active session. if (!ActiveSessions.ContainsByPredicate([&SessionInfo](const TSharedPtr<FClientActiveSessionInfo>& MatchCandidate) { return SessionInfo.ServerInstanceId == MatchCandidate->ServerInfo.InstanceInfo.InstanceId && SessionInfo.SessionId == MatchCandidate->SessionInfo.SessionId; })) { // This is a newly discovered session, add it to the list. ActiveSessions.Add(MakeShared<FClientActiveSessionInfo>(ServerInfo, SessionInfo)); OnActiveSessionDiscovered(*ActiveSessions.Last()); } // Remove sessions that were created and discovered or those that should have shown up by now, but have not. ExpectedSessionsToDiscover.RemoveAll([&SessionInfo, &ListRequestTimestamp](const FPendingSessionDiscovery& DiscardCandidate) { bool bDiscovered = DiscardCandidate.ServerEndpoint == SessionInfo.ServerEndpointId && DiscardCandidate.SessionName == SessionInfo.SessionName; // Session was discovered as expected. bool bDeleted = ListRequestTimestamp > DiscardCandidate.CreateTimestamp; // The session was created successfully, a list request posted, but the session did not turn up. The session was deleted before it could be listed. return bDiscovered || bDeleted; }); } } // else -> The concert request failed, possibly because the server went offline. Wait until next TickServersAndSessionsDiscovery() to sync the server again and discover if it went offline. })
```

<a id="sym-139445"></a>

## FConcertClientSessionBrowserController::UpdateActiveSessionsAsync::__anon15731b321402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 420 · function

```
FConcertClientSessionBrowserController::UpdateActiveSessionsAsync::__anon15731b321402(const FConcertAdmin_GetSessionsResponse& Response)
```

Лямбда AST · строки 420–485

```
419 Захват лямбды — [this, ServerInfo, ListActiveSessionExecutionToken, ListRequestTimestamp]
422 Если (!ListActiveSessionExecutionToken.IsValid())
425   Завершает вызов без значения
429 Если (Response.ResponseCode == EConcertResponseCode::Success)
431   Записывает в bInitialActiveSessionQueryResponded значение true
434   Вызывает ActiveSessions.RemoveAll([this, &ServerInfo, &Response](const TSharedPtr<FClientActiveSessionInfo>& DiscardCandidate) { // If the candidate is owned by another server. if (DiscardCandidate->ServerInfo.InstanceInfo.InstanceId != ServerInfo.InstanceInfo.InstanceId) { return false; // Keep that session, it's owned by another server.
					}
					// If the candidate is still active.
					else if (const FConcertSessionInfo* SessionFromServer = Response.Sessions.FindByPredicate([DiscardCandidate](const FConcertSessionInfo& MatchCandidate) { return DiscardCandidate->SessionInfo.SessionId == MatchCandidate.SessionId; }))
					{
						// Don't discard the session, it is still active, but check if it was renamed. if (SessionFromServer->SessionName != DiscardCandidate->SessionInfo.SessionName) { DiscardCandidate->SessionInfo.SessionName = SessionFromServer->SessionName; // Update the session name. OnActiveSessionRenamed(*DiscardCandidate, SessionFromServer->SessionName); } else if (DiscardCandidate->bSessionNameDirty) // Renaming this particular session failed? { OnActiveSessionListDirty(); // UI optimistically updated a session name from a rename, but it failed on the server. The controller caches the latest official server list unmodified. Force the client to resync its list against the cache. DiscardCandidate->bSessionNameDirty = false; } return false; // Don't remove the session, it's still active. } // The session is not active anymore on the server, it was discarded. OnActiveSessionDiscarded(*DiscardCandidate); return true; })
464   Перебор — for (const FConcertSessionInfo& SessionInfo : Response.Sessions)
467     Если (!ActiveSessions.ContainsByPredicate([&SessionInfo](const TSharedPtr<FClientActiveSessionInfo>& MatchCandidate) { return SessionInfo.ServerInstanceId == MatchCandidate->ServerInfo.InstanceInfo.InstanceId && SessionInfo.SessionId == MatchCandidate->SessionInfo.SessionId; }))
471       Вызывает ActiveSessions.Add(MakeShared<FClientActiveSessionInfo>(ServerInfo, SessionInfo))
472       Вызывает OnActiveSessionDiscovered(*ActiveSessions.Last())
476     Вызывает ExpectedSessionsToDiscover.RemoveAll([&SessionInfo, &ListRequestTimestamp](const FPendingSessionDiscovery& DiscardCandidate) { bool bDiscovered = DiscardCandidate.ServerEndpoint == SessionInfo.ServerEndpointId && DiscardCandidate.SessionName == SessionInfo.SessionName; // Session was discovered as expected. bool bDeleted = ListRequestTimestamp > DiscardCandidate.CreateTimestamp; // The session was created successfully, a list request posted, but the session did not turn up. The session was deleted before it could be listed. return bDiscovered || bDeleted; })
```

<a id="sym-139446"></a>

## FConcertClientSessionBrowserController::UpdateActiveSessionsAsync::__anon15731b321402::__anon15731b321502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 435 · function

```
FConcertClientSessionBrowserController::UpdateActiveSessionsAsync::__anon15731b321402::__anon15731b321502(const TSharedPtr<FClientActiveSessionInfo>& DiscardCandidate)
```

Лямбда AST · строки 435–461

```
434 Захват лямбды — [this, &ServerInfo, &Response]
437 Если (DiscardCandidate->ServerInfo.InstanceInfo.InstanceId != ServerInfo.InstanceInfo.InstanceId)
439   Возвращает false
442 Иначе
442   Если (const FConcertSessionInfo* SessionFromServer = Response.Sessions.FindByPredicate([DiscardCandidate](const FConcertSessionInfo& MatchCandidate) { return DiscardCandidate->SessionInfo.SessionId == MatchCandidate.SessionId; }))
445     Если (SessionFromServer->SessionName != DiscardCandidate->SessionInfo.SessionName)
447       Записывает в DiscardCandidate->SessionInfo.SessionName значение SessionFromServer->SessionName
448       Вызывает OnActiveSessionRenamed(*DiscardCandidate, SessionFromServer->SessionName)
450     Иначе
450       Если (DiscardCandidate->bSessionNameDirty)
452         Вызывает OnActiveSessionListDirty()
453         Записывает в DiscardCandidate->bSessionNameDirty значение false
455     Возвращает false
459 Вызывает OnActiveSessionDiscarded(*DiscardCandidate)
460 Возвращает true
```

<a id="sym-139447"></a>

## FConcertClientSessionBrowserController::UpdateActiveSessionsAsync::__anon15731b321402::__anon15731b321502::__anon15731b321602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 442 · function

```
FConcertClientSessionBrowserController::UpdateActiveSessionsAsync::__anon15731b321402::__anon15731b321502::__anon15731b321602(const FConcertSessionInfo& MatchCandidate)
```

Лямбда AST · строки 442–442

```
442 Захват лямбды — [DiscardCandidate]
442 Возвращает DiscardCandidate->SessionInfo.SessionId == MatchCandidate.SessionId
```

<a id="sym-139448"></a>

## FConcertClientSessionBrowserController::UpdateActiveSessionsAsync::__anon15731b321402::__anon15731b321702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 468 · function

```
FConcertClientSessionBrowserController::UpdateActiveSessionsAsync::__anon15731b321402::__anon15731b321702(const TSharedPtr<FClientActiveSessionInfo>& MatchCandidate)
```

Лямбда AST · строки 468–468

```
467 Захват лямбды — [&SessionInfo]
468 Возвращает SessionInfo.ServerInstanceId == MatchCandidate->ServerInfo.InstanceInfo.InstanceId && SessionInfo.SessionId == MatchCandidate->SessionInfo.SessionId
```

<a id="sym-139449"></a>

## FConcertClientSessionBrowserController::UpdateActiveSessionsAsync::__anon15731b321402::__anon15731b321802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 477 · function

```
FConcertClientSessionBrowserController::UpdateActiveSessionsAsync::__anon15731b321402::__anon15731b321802(const FPendingSessionDiscovery& DiscardCandidate)
```

Лямбда AST · строки 477–481

```
476 Захват лямбды — [&SessionInfo, &ListRequestTimestamp]
478 Объявляет — bool bDiscovered = DiscardCandidate.ServerEndpoint == SessionInfo.ServerEndpointId && DiscardCandidate.SessionName == SessionInfo.SessionName;
479 Объявляет — bool bDeleted = ListRequestTimestamp > DiscardCandidate.CreateTimestamp;
480 Возвращает bDiscovered || bDeleted
```

<a id="sym-139450"></a>

## FConcertClientSessionBrowserController::UpdateArchivedSessionsAsync

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 488 · function

```
void FConcertClientSessionBrowserController::UpdateArchivedSessionsAsync(const FConcertServerInfo & ServerInfo)
```

AST · строки 488–562

```
491 Объявляет — FAsyncRequest& ListArchivedSessionAsyncRequest = ArchivedSessionRequests.FindOrAdd(ServerInfo.InstanceInfo.InstanceId);
492 Если (ListArchivedSessionAsyncRequest.IsOngoing())
495   Завершает вызов без значения
499 Объявляет — TWeakPtr<uint8, ESPMode::ThreadSafe> ListArchivedSessionExecutionToken = ListArchivedSessionAsyncRequest.ResetExecutionToken();
502 Записывает в ListArchivedSessionAsyncRequest.Future значение ConcertClient->GetArchivedSessions(ServerInfo.AdminEndpointId) .Next([this, ServerInfo, ListArchivedSessionExecutionToken](const FConcertAdmin_GetSessionsResponse& Response) { // If the future is disarmed. if (!ListArchivedSessionExecutionToken.IsValid()) { // Don't go further, the future execution was canceled, maybe because this object was deleted, the server removed from the list or it wasn't safe to get this future executing. return; } // If the server responded. if (Response.ResponseCode == EConcertResponseCode::Success) { bInitialArchivedSessionQueryResponded = true; // Remove from the cache archives that were deleted from 'Server' since the last update. Find which one were renamed. ArchivedSessions.RemoveAll([this, &ServerInfo, &Response](const TSharedPtr<FClientArchivedSessionInfo>& DiscardCandidate) { // If the discard candidate is stored on another server. if (DiscardCandidate->ServerInfo.InstanceInfo.InstanceId != ServerInfo.InstanceInfo.InstanceId) { return false; // Keep that archive, it's stored on another server.
					}
					// If the archive is still stored on the server.
					else if (const FConcertSessionInfo* SessionFromServer = Response.Sessions.FindByPredicate([DiscardCandidate](const FConcertSessionInfo& MatchCandidate) { return DiscardCandidate->SessionInfo.SessionId == MatchCandidate.SessionId; }))
					{
						// Don't discard the session, it is still there. Check if it was renamed. if (SessionFromServer->SessionName != DiscardCandidate->SessionInfo.SessionName) { DiscardCandidate->SessionInfo.SessionName = SessionFromServer->SessionName; // Update the session name. OnArchivedSessionRenamed(*DiscardCandidate, SessionFromServer->SessionName); } else if (DiscardCandidate->bSessionNameDirty) // Renaming this particular session failed? { OnArchivedSessionListDirty(); // UI optimistically updated a session name from a rename, but it failed on the server. The controller caches the latest official server list unmodified. Force the client to resync its list against the cache. DiscardCandidate->bSessionNameDirty = false; } return false; // Don't remove the archive, it's still stored on the server. } OnArchivedSessionDiscarded(*DiscardCandidate); return true; // The session is not archived anymore on 'Server' anymore, remove it from the list. }); // Add to the cache archives that was stored on 'Server' since the last update. for (const FConcertSessionInfo& SessionInfo : Response.Sessions) { // Try to find the archived in the list. if (!ArchivedSessions.ContainsByPredicate([&SessionInfo, &ServerInfo](const TSharedPtr<FArchivedSessionInfo>& MatchCandidate) { return ServerInfo.InstanceInfo.InstanceId == MatchCandidate->ServerInfo.InstanceInfo.InstanceId && SessionInfo.SessionId == MatchCandidate->SessionInfo.SessionId; })) { // This is a newly discovered archive, add it to the list. ArchivedSessions.Add(MakeShared<FClientArchivedSessionInfo>(ServerInfo, SessionInfo)); OnArchivedSessionDiscovered(*ArchivedSessions.Last()); } } } // else -> Request failed, will discovered what happened on next TickServersAndSessionsDiscovery(). })
```

<a id="sym-139451"></a>

## FConcertClientSessionBrowserController::UpdateArchivedSessionsAsync::__anon15731b321902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 504 · function

```
FConcertClientSessionBrowserController::UpdateArchivedSessionsAsync::__anon15731b321902(const FConcertAdmin_GetSessionsResponse& Response)
```

Лямбда AST · строки 504–561

```
503 Захват лямбды — [this, ServerInfo, ListArchivedSessionExecutionToken]
506 Если (!ListArchivedSessionExecutionToken.IsValid())
509   Завершает вызов без значения
513 Если (Response.ResponseCode == EConcertResponseCode::Success)
515   Записывает в bInitialArchivedSessionQueryResponded значение true
518   Вызывает ArchivedSessions.RemoveAll([this, &ServerInfo, &Response](const TSharedPtr<FClientArchivedSessionInfo>& DiscardCandidate) { // If the discard candidate is stored on another server. if (DiscardCandidate->ServerInfo.InstanceInfo.InstanceId != ServerInfo.InstanceInfo.InstanceId) { return false; // Keep that archive, it's stored on another server.
					}
					// If the archive is still stored on the server.
					else if (const FConcertSessionInfo* SessionFromServer = Response.Sessions.FindByPredicate([DiscardCandidate](const FConcertSessionInfo& MatchCandidate) { return DiscardCandidate->SessionInfo.SessionId == MatchCandidate.SessionId; }))
					{
						// Don't discard the session, it is still there. Check if it was renamed. if (SessionFromServer->SessionName != DiscardCandidate->SessionInfo.SessionName) { DiscardCandidate->SessionInfo.SessionName = SessionFromServer->SessionName; // Update the session name. OnArchivedSessionRenamed(*DiscardCandidate, SessionFromServer->SessionName); } else if (DiscardCandidate->bSessionNameDirty) // Renaming this particular session failed? { OnArchivedSessionListDirty(); // UI optimistically updated a session name from a rename, but it failed on the server. The controller caches the latest official server list unmodified. Force the client to resync its list against the cache. DiscardCandidate->bSessionNameDirty = false; } return false; // Don't remove the archive, it's still stored on the server. } OnArchivedSessionDiscarded(*DiscardCandidate); return true; // The session is not archived anymore on 'Server' anymore, remove it from the list. })
548   Перебор — for (const FConcertSessionInfo& SessionInfo : Response.Sessions)
551     Если (!ArchivedSessions.ContainsByPredicate([&SessionInfo, &ServerInfo](const TSharedPtr<FArchivedSessionInfo>& MatchCandidate) { return ServerInfo.InstanceInfo.InstanceId == MatchCandidate->ServerInfo.InstanceInfo.InstanceId && SessionInfo.SessionId == MatchCandidate->SessionInfo.SessionId; }))
555       Вызывает ArchivedSessions.Add(MakeShared<FClientArchivedSessionInfo>(ServerInfo, SessionInfo))
556       Вызывает OnArchivedSessionDiscovered(*ArchivedSessions.Last())
```

<a id="sym-139452"></a>

## FConcertClientSessionBrowserController::UpdateArchivedSessionsAsync::__anon15731b321902::__anon15731b321a02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 519 · function

```
FConcertClientSessionBrowserController::UpdateArchivedSessionsAsync::__anon15731b321902::__anon15731b321a02(const TSharedPtr<FClientArchivedSessionInfo>& DiscardCandidate)
```

Лямбда AST · строки 519–545

```
518 Захват лямбды — [this, &ServerInfo, &Response]
521 Если (DiscardCandidate->ServerInfo.InstanceInfo.InstanceId != ServerInfo.InstanceInfo.InstanceId)
523   Возвращает false
526 Иначе
526   Если (const FConcertSessionInfo* SessionFromServer = Response.Sessions.FindByPredicate([DiscardCandidate](const FConcertSessionInfo& MatchCandidate) { return DiscardCandidate->SessionInfo.SessionId == MatchCandidate.SessionId; }))
529     Если (SessionFromServer->SessionName != DiscardCandidate->SessionInfo.SessionName)
531       Записывает в DiscardCandidate->SessionInfo.SessionName значение SessionFromServer->SessionName
532       Вызывает OnArchivedSessionRenamed(*DiscardCandidate, SessionFromServer->SessionName)
534     Иначе
534       Если (DiscardCandidate->bSessionNameDirty)
536         Вызывает OnArchivedSessionListDirty()
537         Записывает в DiscardCandidate->bSessionNameDirty значение false
540     Возвращает false
543 Вызывает OnArchivedSessionDiscarded(*DiscardCandidate)
544 Возвращает true
```

<a id="sym-139453"></a>

## FConcertClientSessionBrowserController::UpdateArchivedSessionsAsync::__anon15731b321902::__anon15731b321a02::__anon15731b321b02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 526 · function

```
FConcertClientSessionBrowserController::UpdateArchivedSessionsAsync::__anon15731b321902::__anon15731b321a02::__anon15731b321b02(const FConcertSessionInfo& MatchCandidate)
```

Лямбда AST · строки 526–526

```
526 Захват лямбды — [DiscardCandidate]
526 Возвращает DiscardCandidate->SessionInfo.SessionId == MatchCandidate.SessionId
```

<a id="sym-139454"></a>

## FConcertClientSessionBrowserController::UpdateArchivedSessionsAsync::__anon15731b321902::__anon15731b321c02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 552 · function

```
FConcertClientSessionBrowserController::UpdateArchivedSessionsAsync::__anon15731b321902::__anon15731b321c02(const TSharedPtr<FArchivedSessionInfo>& MatchCandidate)
```

Лямбда AST · строки 552–552

```
551 Захват лямбды — [&SessionInfo, &ServerInfo]
552 Возвращает ServerInfo.InstanceInfo.InstanceId == MatchCandidate->ServerInfo.InstanceInfo.InstanceId && SessionInfo.SessionId == MatchCandidate->SessionInfo.SessionId
```

<a id="sym-139455"></a>

## FConcertClientSessionBrowserController::UpdateClientsAsync

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 564 · function

```
void FConcertClientSessionBrowserController::UpdateClientsAsync(const FGuid & ServerAdminEndpointId,const FGuid & SessionId)
```

AST · строки 564–652

```
567 Если (ClientMonitoredSession.IsSet() && (ClientMonitoredSession->Session->ServerInfo.AdminEndpointId != ServerAdminEndpointId || ClientMonitoredSession->Session->SessionInfo.SessionId != SessionId))
570   Вызывает ClientMonitoredSession->Session->Clients.Reset()
571   Вызывает ClientMonitoredSession->ListClientRequest.Cancel()
572   Вызывает ClientMonitoredSession.Reset()
573   Записывает в ClientListVersion значение 0
577 Если (!ClientMonitoredSession.IsSet())
579   Объявляет — TSharedPtr<FClientActiveSessionInfo>* MatchEntry = ActiveSessions.FindByPredicate([&ServerAdminEndpointId, &SessionId](const TSharedPtr<FClientActiveSessionInfo>& MatchCandidate) { return MatchCandidate->ServerInfo.AdminEndpointId == ServerAdminEndpointId && MatchCandidate->SessionInfo.SessionId == SessionId; });
584   Если (MatchEntry != nullptr)
586     Записывает в ClientMonitoredSession значение FMonitoredSessionInfo { MatchEntry->ToSharedRef() }
588   Иначе
590     Вызывает ClientMonitoredSession.Reset()
594 Если (!ClientMonitoredSession.IsSet() || ClientMonitoredSession->ListClientRequest.IsOngoing())
597   Завершает вызов без значения
601 Объявляет — TWeakPtr<uint8, ESPMode::ThreadSafe> ListClientExecutionToken = ClientMonitoredSession->ListClientRequest.ResetExecutionToken();
604 Записывает в ClientMonitoredSession->ListClientRequest.Future значение ConcertClient->GetSessionClients(ServerAdminEndpointId, SessionId) .Next([this, ListClientExecutionToken](const FConcertAdmin_GetSessionClientsResponse& Response) { // If the future execution was canceled. if (!ListClientExecutionToken.IsValid()) { // Don't go further, the future execution was canceled.
				return;
			}

			auto SortClientPredicate = [](const FConcertSessionClientInfo& Lhs, const FConcertSessionClientInfo& Rhs) { return Lhs.ClientEndpointId < Rhs.ClientEndpointId; };

			// If the request succeeded.
			if (Response.ResponseCode == EConcertResponseCode::Success)
			{
				if (ClientMonitoredSession->Session->Clients.Num() != Response.SessionClients.Num())
				{
					ClientMonitoredSession->Session->Clients = Response.SessionClients;
					ClientMonitoredSession->Session->Clients.Sort(SortClientPredicate);
					OnActiveSessionClientsUpdated(*ClientMonitoredSession->Session);
					return;
				}
				else if (Response.SessionClients.Num() == 0) // All existing clients disconnected.
				{
					ClientMonitoredSession->Session->Clients.Reset();
					OnActiveSessionClientsUpdated(*ClientMonitoredSession->Session);
				}
				else // Compare the old and the new list, both sorted by client endpoint id.
				{
					TArray<FConcertSessionClientInfo> SortedClients = Response.SessionClients;
					SortedClients.Sort(SortClientPredicate);

					int Index = 0;
					for (const FConcertSessionClientInfo& Client : SortedClients)
					{
						if (ClientMonitoredSession->Session->Clients[Index].ClientEndpointId != Client.ClientEndpointId || // Not the same client?
						    ClientMonitoredSession->Session->Clients[Index].ClientInfo != Client.ClientInfo)               // Client info was updated?
						{
							// The two lists are not identical, don't bother finding the 'delta', refresh all clients. ClientMonitoredSession->Session->Clients = SortedClients; OnActiveSessionClientsUpdated(*ClientMonitoredSession->Session); break; } ++Index; } } } })
```

<a id="sym-139456"></a>

## FConcertClientSessionBrowserController::UpdateClientsAsync::__anon15731b321d02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 580 · function

```
FConcertClientSessionBrowserController::UpdateClientsAsync::__anon15731b321d02(const TSharedPtr<FClientActiveSessionInfo>& MatchCandidate)
```

Лямбда AST · строки 580–582

```
579 Захват лямбды — [&ServerAdminEndpointId, &SessionId]
581 Возвращает MatchCandidate->ServerInfo.AdminEndpointId == ServerAdminEndpointId && MatchCandidate->SessionInfo.SessionId == SessionId
```

<a id="sym-139457"></a>

## FConcertClientSessionBrowserController::UpdateClientsAsync::__anon15731b321e02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 606 · function

```
FConcertClientSessionBrowserController::UpdateClientsAsync::__anon15731b321e02(const FConcertAdmin_GetSessionClientsResponse& Response)
```

Лямбда AST · строки 606–651

```
605 Захват лямбды — [this, ListClientExecutionToken]
608 Если (!ListClientExecutionToken.IsValid())
611   Завершает вызов без значения
614 Объявляет — auto SortClientPredicate = [](const FConcertSessionClientInfo& Lhs, const FConcertSessionClientInfo& Rhs) { return Lhs.ClientEndpointId < Rhs.ClientEndpointId; };
617 Если (Response.ResponseCode == EConcertResponseCode::Success)
619   Если (ClientMonitoredSession->Session->Clients.Num() != Response.SessionClients.Num())
621     Записывает в ClientMonitoredSession->Session->Clients значение Response.SessionClients
622     Вызывает ClientMonitoredSession->Session->Clients.Sort(SortClientPredicate)
623     Вызывает OnActiveSessionClientsUpdated(*ClientMonitoredSession->Session)
624     Завершает вызов без значения
626   Иначе
626     Если (Response.SessionClients.Num() == 0)
628       Вызывает ClientMonitoredSession->Session->Clients.Reset()
629       Вызывает OnActiveSessionClientsUpdated(*ClientMonitoredSession->Session)
631     Иначе
633       Объявляет — TArray<FConcertSessionClientInfo> SortedClients = Response.SessionClients;
634       Вызывает SortedClients.Sort(SortClientPredicate)
636       Объявляет — int Index = 0;
637       Перебор — for (const FConcertSessionClientInfo& Client : SortedClients)
639         Если (ClientMonitoredSession->Session->Clients[Index].ClientEndpointId != Client.ClientEndpointId || // Not the same client? ClientMonitoredSession->Session->Clients[Index].ClientInfo != Client.ClientInfo)
643           Записывает в ClientMonitoredSession->Session->Clients значение SortedClients
644           Вызывает OnActiveSessionClientsUpdated(*ClientMonitoredSession->Session)
645           Выходит из ближайшего цикла или switch — break;
647         Операция — ++Index
```

<a id="sym-139458"></a>

## FConcertClientSessionBrowserController::UpdateClientsAsync::__anon15731b321e02::__anon15731b321f02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.cpp, строка 614 · function

```
FConcertClientSessionBrowserController::UpdateClientsAsync::__anon15731b321e02::__anon15731b321f02(const FConcertSessionClientInfo& Lhs, const FConcertSessionClientInfo& Rhs)
```

Лямбда AST · строки 614–614

```
614 Захват лямбды — []
614 Возвращает Lhs.ClientEndpointId < Rhs.ClientEndpointId
```

<a id="sym-139459"></a>

## FConcertClientSessionBrowserController::FAsyncRequest::IsOngoing

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 32 · function

```
bool FConcertClientSessionBrowserController::FAsyncRequest::IsOngoing() const
```

AST · строки 32–32

```
32 Возвращает Future.IsValid() && !Future.IsReady()
```

<a id="sym-139460"></a>

## FConcertClientSessionBrowserController::FAsyncRequest::ResetExecutionToken

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 35 · function

```
TWeakPtr<uint8,ESPMode::ThreadSafe> FConcertClientSessionBrowserController::FAsyncRequest::ResetExecutionToken()
```

AST · строки 35–35

```
35 Записывает в FutureExecutionToken значение MakeShared<uint8, ESPMode::ThreadSafe>()
35 Возвращает FutureExecutionToken
```

<a id="sym-139461"></a>

## FConcertClientSessionBrowserController::FAsyncRequest::Cancel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 38 · function

```
void FConcertClientSessionBrowserController::FAsyncRequest::Cancel()
```

Передаёт управление FutureExecutionToken.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает FutureExecutionToken.Reset()
```

<a id="sym-139462"></a>

## FConcertClientSessionBrowserController::FConcertClientSessionBrowserController

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 47 · prototype

```
FConcertClientSessionBrowserController::FConcertClientSessionBrowserController(IConcertClientPtr InConcertClient)
```

[Разбор связанной реализации](symbols-0140.md#sym-139405)

<a id="sym-139463"></a>

## FConcertClientSessionBrowserController::TickServersAndSessionsDiscovery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 57 · prototype

```
TPair<uint32,uint32> FConcertClientSessionBrowserController::TickServersAndSessionsDiscovery()
```

[Разбор связанной реализации](symbols-0140.md#sym-139435)

Комментарий исходника

```
Fires new requests to retrieve all known server and for each server, their active and archived sessions. The responses are
received asynchronously and may not be available right now. When a response is received, if the corresponding list cached
is updated, the list version is incremented.

@return A (serverListVersion, sessionsListVersion) pair, corresponding the the versions currently cached by this object.
```

<a id="sym-139464"></a>

## FConcertClientSessionBrowserController::TickClientsDiscovery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 66 · prototype

```
uint32 FConcertClientSessionBrowserController::TickClientsDiscovery(const FGuid & ServerAdminEndpointId,const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0140.md#sym-139436)

Комментарий исходника

```
Fires a new request to retrieve the clients for the selected session. The result is cached and can be retrived by GetClients().
The class caches clients for a single active session determined by this function. If the specified session changes, the cache
of the previous session is cleared.

@return The version of the client list currently cached by the object.
```

<a id="sym-139465"></a>

## FConcertClientSessionBrowserController::GetAndClearDiscoveryUpdateFlag

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 69 · prototype

```
bool FConcertClientSessionBrowserController::GetAndClearDiscoveryUpdateFlag()
```

[Разбор связанной реализации](symbols-0140.md#sym-139437)

Комментарий исходника

```
Returns true if the controller received async responses and updated its cache since the last time the function was called, then clear the flag.
```

<a id="sym-139466"></a>

## FConcertClientSessionBrowserController::GetClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 72 · prototype

```
const TArray<FConcertSessionClientInfo> & FConcertClientSessionBrowserController::GetClients(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139407)

Комментарий исходника

```
Returns the latest list of clients corresponding to the session known to this controller. Ensure to call TickClientsDiscovery() periodically.
```

<a id="sym-139467"></a>

## FConcertClientSessionBrowserController::JoinSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 74 · prototype

```
void FConcertClientSessionBrowserController::JoinSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0140.md#sym-139408)

<a id="sym-139468"></a>

## FConcertClientSessionBrowserController::HasReceivedInitialSessionList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 77 · function

```
bool FConcertClientSessionBrowserController::HasReceivedInitialSessionList() const
```

AST · строки 77–77

```
77 Возвращает bInitialActiveSessionQueryResponded && bInitialArchivedSessionQueryResponded
```

<a id="sym-139469"></a>

## FConcertClientSessionBrowserController::IsCreatingSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 78 · function

```
bool FConcertClientSessionBrowserController::IsCreatingSession() const
```

AST · строки 78–78

```
78 Возвращает CreateSessionRequests.Num() > 0 || ExpectedSessionsToDiscover.Num() > 0
```

<a id="sym-139470"></a>

## FConcertClientSessionBrowserController::GetConcertClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 80 · function

```
IConcertClientPtr FConcertClientSessionBrowserController::GetConcertClient() const
```

AST · строки 80–80

```
80 Возвращает ConcertClient
```

<a id="sym-139471"></a>

## FConcertClientSessionBrowserController::GetServers

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 83 · function

```
TArray<FConcertServerInfo> FConcertClientSessionBrowserController::GetServers() const
```

AST · строки 83–83

```
83 Возвращает Servers
```

<a id="sym-139472"></a>

## FConcertClientSessionBrowserController::GetActiveSessions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 85 · function

```
TArray<FActiveSessionInfo> FConcertClientSessionBrowserController::GetActiveSessions() const
```

AST · строки 85–90

```
87 Объявляет — TArray<FActiveSessionInfo> Result;
88 Вызывает Algo::Transform(ActiveSessions, Result, [](TSharedPtr<FClientActiveSessionInfo> Info) { return *Info; })
89 Возвращает Result
```

<a id="sym-139473"></a>

## FConcertClientSessionBrowserController::GetActiveSessions::__anon863fcfd70102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 88 · function

```
FConcertClientSessionBrowserController::GetActiveSessions::__anon863fcfd70102(TSharedPtr<FClientActiveSessionInfo> Info)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Возвращает *Info
```

<a id="sym-139474"></a>

## FConcertClientSessionBrowserController::GetArchivedSessions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 92 · function

```
TArray<FArchivedSessionInfo> FConcertClientSessionBrowserController::GetArchivedSessions() const
```

AST · строки 92–97

```
94 Объявляет — TArray<FArchivedSessionInfo> Result;
95 Вызывает Algo::Transform(ArchivedSessions, Result, [](TSharedPtr<FClientArchivedSessionInfo> Info) { return *Info; })
96 Возвращает Result
```

<a id="sym-139475"></a>

## FConcertClientSessionBrowserController::GetArchivedSessions::__anon863fcfd70202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 95 · function

```
FConcertClientSessionBrowserController::GetArchivedSessions::__anon863fcfd70202(TSharedPtr<FClientArchivedSessionInfo> Info)
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — []
95 Возвращает *Info
```

<a id="sym-139476"></a>

## FConcertClientSessionBrowserController::GetActiveSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 99 · prototype

```
TOptional<FConcertSessionInfo> FConcertClientSessionBrowserController::GetActiveSessionInfo(const FGuid & AdminEndpoint,const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139409)

<a id="sym-139477"></a>

## FConcertClientSessionBrowserController::GetArchivedSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 100 · prototype

```
TOptional<FConcertSessionInfo> FConcertClientSessionBrowserController::GetArchivedSessionInfo(const FGuid & AdminEndpoint,const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139411)

<a id="sym-139478"></a>

## FConcertClientSessionBrowserController::CreateSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 102 · prototype

```
void FConcertClientSessionBrowserController::CreateSession(const FGuid & ServerAdminEndpointId,const FString & SessionName,const FString & ProjectName)
```

[Разбор связанной реализации](symbols-0140.md#sym-139413)

<a id="sym-139479"></a>

## FConcertClientSessionBrowserController::ArchiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 103 · prototype

```
void FConcertClientSessionBrowserController::ArchiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & ArchiveName,const FConcertSessionFilter & SessionFilter)
```

[Разбор связанной реализации](symbols-0140.md#sym-139416)

<a id="sym-139480"></a>

## FConcertClientSessionBrowserController::RestoreSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 104 · prototype

```
void FConcertClientSessionBrowserController::RestoreSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & RestoredName,const FConcertSessionFilter & SessionFilter)
```

[Разбор связанной реализации](symbols-0140.md#sym-139417)

<a id="sym-139481"></a>

## FConcertClientSessionBrowserController::RenameActiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 105 · prototype

```
void FConcertClientSessionBrowserController::RenameActiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

[Разбор связанной реализации](symbols-0140.md#sym-139421)

<a id="sym-139482"></a>

## FConcertClientSessionBrowserController::RenameArchivedSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 106 · prototype

```
void FConcertClientSessionBrowserController::RenameArchivedSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

[Разбор связанной реализации](symbols-0140.md#sym-139424)

<a id="sym-139483"></a>

## FConcertClientSessionBrowserController::CanRenameActiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 107 · prototype

```
bool FConcertClientSessionBrowserController::CanRenameActiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139427)

<a id="sym-139484"></a>

## FConcertClientSessionBrowserController::CanRenameArchivedSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 108 · prototype

```
bool FConcertClientSessionBrowserController::CanRenameArchivedSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139428)

<a id="sym-139485"></a>

## FConcertClientSessionBrowserController::DeleteSessions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 109 · prototype

```
void FConcertClientSessionBrowserController::DeleteSessions(const FGuid & ServerAdminEndpointId,const TArray<FGuid> & SessionIds)
```

[Разбор связанной реализации](symbols-0140.md#sym-139429)

<a id="sym-139486"></a>

## FConcertClientSessionBrowserController::CanDeleteActiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 110 · prototype

```
bool FConcertClientSessionBrowserController::CanDeleteActiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139431)

<a id="sym-139487"></a>

## FConcertClientSessionBrowserController::CanDeleteArchivedSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 111 · prototype

```
bool FConcertClientSessionBrowserController::CanDeleteArchivedSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139433)

<a id="sym-139488"></a>

## FConcertClientSessionBrowserController::CanEverCreateSessions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 112 · function

```
bool FConcertClientSessionBrowserController::CanEverCreateSessions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 112–112

```
112 Возвращает true
```

<a id="sym-139489"></a>

## FConcertClientSessionBrowserController::FMonitoredSessionInfo::FMonitoredSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 130 · function

```
FConcertClientSessionBrowserController::FMonitoredSessionInfo::FMonitoredSessionInfo(TSharedRef<FActiveSessionInfo> Session)
```

AST · строки 130–132

```
131 Инициализирует — : Session(Session)
132 Пустое тело функции.
```

<a id="sym-139490"></a>

## FConcertClientSessionBrowserController::FClientActiveSessionInfo::FClientActiveSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 140 · function

```
FConcertClientSessionBrowserController::FClientActiveSessionInfo::FClientActiveSessionInfo(FConcertServerInfo ServerInfo,FConcertSessionInfo SessionInfo)
```

AST · строки 140–142

```
141 Инициализирует — : FActiveSessionInfo(MoveTemp(ServerInfo), MoveTemp(SessionInfo))
142 Пустое тело функции.
```

<a id="sym-139491"></a>

## FConcertClientSessionBrowserController::FClientArchivedSessionInfo::FClientArchivedSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 150 · function

```
FConcertClientSessionBrowserController::FClientArchivedSessionInfo::FClientArchivedSessionInfo(FConcertServerInfo ServerInfo,FConcertSessionInfo SessionInfo)
```

AST · строки 150–152

```
151 Инициализирует — : FArchivedSessionInfo(MoveTemp(ServerInfo), MoveTemp(SessionInfo))
152 Пустое тело функции.
```

<a id="sym-139492"></a>

## FConcertClientSessionBrowserController::UpdateSessionsAsync

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 155 · prototype

```
void FConcertClientSessionBrowserController::UpdateSessionsAsync()
```

[Разбор связанной реализации](symbols-0140.md#sym-139438)

<a id="sym-139493"></a>

## FConcertClientSessionBrowserController::UpdateActiveSessionsAsync

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 156 · prototype

```
void FConcertClientSessionBrowserController::UpdateActiveSessionsAsync(const FConcertServerInfo & ServerInfo)
```

[Разбор связанной реализации](symbols-0140.md#sym-139444)

<a id="sym-139494"></a>

## FConcertClientSessionBrowserController::UpdateArchivedSessionsAsync

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 157 · prototype

```
void FConcertClientSessionBrowserController::UpdateArchivedSessionsAsync(const FConcertServerInfo & ServerInfo)
```

[Разбор связанной реализации](symbols-0140.md#sym-139450)

<a id="sym-139495"></a>

## FConcertClientSessionBrowserController::UpdateClientsAsync

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 158 · prototype

```
void FConcertClientSessionBrowserController::UpdateClientsAsync(const FGuid & ServerAdminEndpointId,const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0140.md#sym-139455)

<a id="sym-139496"></a>

## FConcertClientSessionBrowserController::OnActiveSessionDiscovered

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 160 · function

```
void FConcertClientSessionBrowserController::OnActiveSessionDiscovered(const FActiveSessionInfo &)
```

AST · строки 160–160

```
160 Операция — ++SessionListVersion
160 Записывает в bCacheUpdated значение true
```

<a id="sym-139497"></a>

## FConcertClientSessionBrowserController::OnActiveSessionDiscarded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 161 · function

```
void FConcertClientSessionBrowserController::OnActiveSessionDiscarded(const FActiveSessionInfo &)
```

AST · строки 161–161

```
161 Операция — ++SessionListVersion
161 Записывает в bCacheUpdated значение true
```

<a id="sym-139498"></a>

## FConcertClientSessionBrowserController::OnArchivedSessionDiscovered

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 162 · function

```
void FConcertClientSessionBrowserController::OnArchivedSessionDiscovered(const FArchivedSessionInfo &)
```

AST · строки 162–162

```
162 Операция — ++SessionListVersion
162 Записывает в bCacheUpdated значение true
```

<a id="sym-139499"></a>

## FConcertClientSessionBrowserController::OnArchivedSessionDiscarded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 163 · function

```
void FConcertClientSessionBrowserController::OnArchivedSessionDiscarded(const FArchivedSessionInfo &)
```

AST · строки 163–163

```
163 Операция — ++SessionListVersion
163 Записывает в bCacheUpdated значение true
```

<a id="sym-139500"></a>

## FConcertClientSessionBrowserController::OnActiveSessionClientsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 164 · function

```
void FConcertClientSessionBrowserController::OnActiveSessionClientsUpdated(const FActiveSessionInfo &)
```

AST · строки 164–164

```
164 Операция — ++ClientListVersion
164 Записывает в bCacheUpdated значение true
```

<a id="sym-139501"></a>

## FConcertClientSessionBrowserController::OnActiveSessionRenamed

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 165 · function

```
void FConcertClientSessionBrowserController::OnActiveSessionRenamed(const FActiveSessionInfo &,const FString & NewName)
```

AST · строки 165–165

```
165 Операция — ++SessionListVersion
165 Записывает в bCacheUpdated значение true
```

<a id="sym-139502"></a>

## FConcertClientSessionBrowserController::OnArchivedSessionRenamed

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 166 · function

```
void FConcertClientSessionBrowserController::OnArchivedSessionRenamed(const FArchivedSessionInfo &,const FString & NewName)
```

AST · строки 166–166

```
166 Операция — ++SessionListVersion
166 Записывает в bCacheUpdated значение true
```

<a id="sym-139503"></a>

## FConcertClientSessionBrowserController::OnActiveSessionListDirty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 167 · function

```
void FConcertClientSessionBrowserController::OnActiveSessionListDirty()
```

AST · строки 167–167

```
167 Операция — ++SessionListVersion
167 Записывает в bCacheUpdated значение true
```

<a id="sym-139504"></a>

## FConcertClientSessionBrowserController::OnArchivedSessionListDirty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/ConcertClientSessionBrowserController.h, строка 168 · function

```
void FConcertClientSessionBrowserController::OnArchivedSessionListDirty()
```

AST · строки 168–168

```
168 Операция — ++SessionListVersion
168 Записывает в bCacheUpdated значение true
```

<a id="sym-139505"></a>

## SConcertClientSessionBrowser::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 48 · function

```
void SConcertClientSessionBrowser::Construct(const FArguments & InArgs,IConcertClientPtr InConcertClient,TSharedPtr<FText> InSearchText)
```

AST · строки 48–123

```
50 Если (!InConcertClient.IsValid() || IsEngineExitRequested())
52   Завершает вызов без значения
55 Записывает в Controller значение MakeShared<FConcertClientSessionBrowserController>(InConcertClient)
58 Записывает в ServerDiscoveryPanel значение SNew(SConcertDiscovery) .Text(LOCTEXT("LookingForServer", "Looking for Multi-User Servers...")) .Visibility_Lambda([this]() { return Controller->GetServers().Num() == 0 ? EVisibility::Visible : EVisibility::Hidden; }) .IsButtonEnabled(this, &SConcertClientSessionBrowser::IsLaunchServerButtonEnabled) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") .ButtonIcon(FConcertFrontendStyle::Get()->GetBrush("Concert.NewServer.Small")) .ButtonText(LOCTEXT("LaunchLocalServer", "Launch a Server")) .ButtonToolTip(LOCTEXT("LaunchServerTooltip", "Launch a Multi-User server on your computer unless one is already running.\nThe editor UDP messaging settings will be passed to the launching server.\nThe server will use the server port found in Multi-User client settings if non 0 or use the editor udp messaging port number + 1, if non 0.")) .OnButtonClicked(this, &SConcertClientSessionBrowser::OnLaunchServerButtonClicked)
69 Объявляет — auto GetNoSessionText = [this]() { if (!Controller->HasReceivedInitialSessionList()) { return LOCTEXT("LookingForSession", "Looking for Multi-User Sessions..."); } return Controller->GetActiveSessions().Num() == 0 && Controller->GetArchivedSessions().Num() == 0 ? LOCTEXT("NoSessionAvailable", "No Sessions Available") : LOCTEXT("AllSessionsFilteredOut", "No Sessions Match the Filters\nChange Your Filter to View Sessions"); };
82 Записывает в SessionDiscoveryPanel значение SNew(SConcertDiscovery) .Text_Lambda(GetNoSessionText) .Visibility_Lambda([this]() { return Controller->GetServers().Num() > 0 && !SessionBrowser->HasAnySessions() && !Controller->IsCreatingSession() ? EVisibility::Visible : EVisibility::Hidden; }) .ThrobberVisibility_Lambda([this]() { return !Controller->HasReceivedInitialSessionList() ? EVisibility::Visible : EVisibility::Collapsed; }) .ButtonVisibility_Lambda([this]() { return Controller->HasReceivedInitialSessionList() && Controller->GetActiveSessions().Num() == 0 && Controller->GetArchivedSessions().Num() == 0 ? EVisibility::Visible : EVisibility::Collapsed; }) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") .ButtonIcon(FConcertFrontendStyle::Get()->GetBrush("Concert.NewSession.Small")) .ButtonText(LOCTEXT("CreateSession", "Create Session")) .ButtonToolTip(LOCTEXT("CreateSessionTooltip", "Create a new session")) .OnButtonClicked(FOnClicked::CreateSP(this, &SConcertClientSessionBrowser::OnNewButtonClicked))
94 Записывает в NoClientPanel значение SNew(SConcertNoAvailability) .Text(LOCTEXT("NoClientAvailable", "No Connected Clients")) .Visibility_Lambda([this]() { return Clients.Num() == 0 ? EVisibility::Visible : EVisibility::Hidden; })
99 Записывает в NoSessionSelectedPanel значение SNew(SConcertNoAvailability) .Text(LOCTEXT("NoSessionSelected", "Select a Session to View Details"))
103 Записывает в NoSessionDetailsPanel значение SNew(SConcertNoAvailability) .Text(LOCTEXT("NoSessionDetails", "The Selected Session Has No Details"))
107 Записывает в ClientsView значение SNew(SListView<TSharedPtr<FConcertSessionClientInfo>>) .ListItemsSource(&Clients) .OnGenerateRow(this, &SConcertClientSessionBrowser::OnGenerateClientRowWidget) .SelectionMode(ESelectionMode::Single) .AllowOverscroll(EAllowOverscroll::No)
113 Операция — ChildSlot [ MakeBrowserContent(InSearchText, InConcertClient.ToSharedRef()) ]
119 Вызывает RegisterActiveTimer(1.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SConcertClientSessionBrowser::TickDiscovery))
121 Объявляет — const bool bForceTaskStart = true;
122 Вызывает ScheduleDiscoveryTaskIfPossible(bForceTaskStart)
```

<a id="sym-139506"></a>

## SConcertClientSessionBrowser::Construct::__anond5aa53410102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 60 · function

```
SConcertClientSessionBrowser::Construct::__anond5aa53410102()
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Возвращает Controller->GetServers().Num() == 0 ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-139507"></a>

## SConcertClientSessionBrowser::Construct::__anond5aa53410202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 70 · function

```
SConcertClientSessionBrowser::Construct::__anond5aa53410202()
```

Лямбда AST · строки 70–79

```
69 Захват лямбды — [this]
71 Если (!Controller->HasReceivedInitialSessionList())
73   Возвращает LOCTEXT("LookingForSession", "Looking for Multi-User Sessions...")
76 Возвращает Controller->GetActiveSessions().Num() == 0 && Controller->GetArchivedSessions().Num() == 0 ? LOCTEXT("NoSessionAvailable", "No Sessions Available") : LOCTEXT("AllSessionsFilteredOut", "No Sessions Match the Filters\nChange Your Filter to View Sessions")
```

<a id="sym-139508"></a>

## SConcertClientSessionBrowser::Construct::__anond5aa53410302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 84 · function

```
SConcertClientSessionBrowser::Construct::__anond5aa53410302()
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [this]
84 Возвращает Controller->GetServers().Num() > 0 && !SessionBrowser->HasAnySessions() && !Controller->IsCreatingSession() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-139509"></a>

## SConcertClientSessionBrowser::Construct::__anond5aa53410402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 85 · function

```
SConcertClientSessionBrowser::Construct::__anond5aa53410402()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this]
85 Возвращает !Controller->HasReceivedInitialSessionList() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-139510"></a>

## SConcertClientSessionBrowser::Construct::__anond5aa53410502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 86 · function

```
SConcertClientSessionBrowser::Construct::__anond5aa53410502()
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [this]
86 Возвращает Controller->HasReceivedInitialSessionList() && Controller->GetActiveSessions().Num() == 0 && Controller->GetArchivedSessions().Num() == 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-139511"></a>

## SConcertClientSessionBrowser::Construct::__anond5aa53410602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 96 · function

```
SConcertClientSessionBrowser::Construct::__anond5aa53410602()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [this]
96 Возвращает Clients.Num() == 0 ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-139512"></a>

## SConcertClientSessionBrowser::MakeBrowserContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 125 · function

```
TSharedRef<SWidget> SConcertClientSessionBrowser::MakeBrowserContent(TSharedPtr<FText> InSearchText,const TSharedRef<IConcertClient> & Client)
```

AST · строки 125–163

```
127 Возвращает SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ // Splitter upper part displaying the available sessions/(server). SNew(SSplitter) .Orientation(Orient_Vertical) .MinimumSlotHeight(80.0f) // Prevent widgets from overlapping. +SSplitter::Slot() .Value(0.6) [ SAssignNew(SessionBrowser, SConcertSessionBrowser, Controller.ToSharedRef(), InSearchText) .ExtendSessionTable(this, &SConcertClientSessionBrowser::MakeOverlayedTableView) .ExtendControllButtons(this, &SConcertClientSessionBrowser::ExtendControlButtons) .ExtendSessionContextMenu(this, &SConcertClientSessionBrowser::ExtendSessionContextMenu) .RightOfControlButtons() [ MakeUserAndSettings(InSearchText, Client) ] .OnSessionClicked(this, &SConcertClientSessionBrowser::OnSessionSelectionChanged) .OnLiveSessionDoubleClicked(this, &SConcertClientSessionBrowser::OnSessionDoubleClicked) .PostRequestedDeleteSession_Lambda([this](auto) { UpdateDiscovery(); /* Don't wait up to 1s, kick discovery right now */ }) .AskUserToDeleteSessions(this, &SConcertClientSessionBrowser::ConfirmDeleteSessionWithDialog) ] // Session details. +SSplitter::Slot() .Value(0.4) [ SAssignNew(SessionDetailsView, SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ NoSessionSelectedPanel.ToSharedRef() ] ] ]
```

<a id="sym-139513"></a>

## SConcertClientSessionBrowser::MakeBrowserContent::__anond5aa53410702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 148 · function

```
SConcertClientSessionBrowser::MakeBrowserContent::__anond5aa53410702(auto)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [this]
148 Вызывает UpdateDiscovery()
```

<a id="sym-139514"></a>

## SConcertClientSessionBrowser::ExtendControlButtons

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 165 · function

```
void SConcertClientSessionBrowser::ExtendControlButtons(FExtender & Extender)
```

AST · строки 165–263

```
168 Вызывает Extender.AddToolBarExtension( SConcertSessionBrowser::ControlButtonExtensionHooks::BeforeSeparator, EExtensionHook::First, nullptr, FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& Builder) { Builder.AddWidget( SNew(SOverlay) // Launch server. +SOverlay::Slot() [ ConcertBrowserUtils::MakeIconButton( FConcertFrontendStyle::Get()->GetBrush("Concert.NewServer"), LOCTEXT("LaunchServerTooltip", "Launch a Multi-User server on your computer unless one is already running.\nThe editor UDP messaging settings will be passed to the launching server.\nThe server will use the server port found in Multi-User client settings if non 0 or use the editor udp messaging port number + 1, if non 0."), TAttribute<bool>(this, &SConcertClientSessionBrowser::IsLaunchServerButtonEnabled), FOnClicked::CreateSP(this, &SConcertClientSessionBrowser::OnLaunchServerButtonClicked), TAttribute<EVisibility>::Create([this]() { return IsLaunchServerButtonEnabled() ? EVisibility::Visible : EVisibility::Collapsed; })) ] // Stop server. +SOverlay::Slot() [ ConcertBrowserUtils::MakeIconButton( FConcertFrontendStyle::Get()->GetBrush("Concert.CloseServer"), LOCTEXT("ShutdownServerTooltip", "Shutdown the Multi-User server running on this computer."), true, // Always enabled, but might be collapsed. FOnClicked::CreateSP(this, &SConcertClientSessionBrowser::OnShutdownServerButtonClicked), TAttribute<EVisibility>::Create([this]() { return IsLaunchServerButtonEnabled() ? EVisibility::Collapsed : EVisibility::Visible; })) ] ); }))
200 Вызывает Extender.AddToolBarExtension( SConcertSessionBrowser::ControlButtonExtensionHooks::AfterSeparator, EExtensionHook::First, nullptr, FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& Builder) { TAttribute<FText> AutoJoinTooltip = TAttribute<FText>::Create([this]() { if (Controller->GetConcertClient()->CanAutoConnect()) // Default session and server are configured? { return FText::Format(LOCTEXT("JoinDefaultSessionTooltip", "Join the default session '{0}' on '{1}'"), FText::FromString(Controller->GetConcertClient()->GetConfiguration()->DefaultSessionName), FText::FromString(Controller->GetConcertClient()->GetConfiguration()->DefaultServerURL)); } else { return LOCTEXT("JoinDefaultSessionConfiguredTooltip", "Join the default session configured in the Multi-Users settings"); } }); TAttribute<FText> CancelAutoJoinTooltip = TAttribute<FText>::Create([this]() { return FText::Format(LOCTEXT("CancelJoinDefaultSessionTooltip", "Cancel joining the default session '{0}' on '{1}'"), FText::FromString(Controller->GetConcertClient()->GetConfiguration()->DefaultSessionName), FText::FromString(Controller->GetConcertClient()->GetConfiguration()->DefaultServerURL)); }); Builder.AddWidget( SNew(SOverlay) // Auto-join +SOverlay::Slot() [ ConcertBrowserUtils::MakeIconButton( FConcertFrontendStyle::Get()->GetBrush("Concert.JoinDefaultSession"), AutoJoinTooltip, TAttribute<bool>(this, &SConcertClientSessionBrowser::IsAutoJoinButtonEnabled), FOnClicked::CreateSP(this, &SConcertClientSessionBrowser::OnAutoJoinButtonClicked), // Default button shown if both auto-join/cancel are disabled. TAttribute<EVisibility>::Create([this]() { return !IsCancelAutoJoinButtonEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }) ) ] // Cancel auto join. +SOverlay::Slot() [ ConcertBrowserUtils::MakeIconButton( FConcertFrontendStyle::Get()->GetBrush("Concert.CancelAutoJoin"), CancelAutoJoinTooltip, TAttribute<bool>(this, &SConcertClientSessionBrowser::IsCancelAutoJoinButtonEnabled), FOnClicked::CreateSP(this, &SConcertClientSessionBrowser::OnCancelAutoJoinButtonClicked), TAttribute<EVisibility>::Create([this]() { return IsCancelAutoJoinButtonEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }) ) ] ); // Join Builder.AddWidget( ConcertBrowserUtils::MakeIconButton(FConcertFrontendStyle::Get()->GetBrush("Concert.JoinSession"), LOCTEXT("JoinButtonTooltip", "Join the selected session"), TAttribute<bool>(this, &SConcertClientSessionBrowser::IsJoinButtonEnabled), FOnClicked::CreateSP(this, &SConcertClientSessionBrowser::OnJoinButtonClicked), TAttribute<EVisibility>::Create([this]() { return !SessionBrowser->IsRestoreButtonEnabled() ? EVisibility::Visible : EVisibility::Collapsed; })) // Default button shown if both join/restore are disabled. ); }))
```

<a id="sym-139515"></a>

## SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 173 · function

```
SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410802(FToolBarBuilder& Builder)
```

Лямбда AST · строки 173–197

```
172 Захват лямбды — [this]
174 Вызывает Builder.AddWidget( SNew(SOverlay) // Launch server. +SOverlay::Slot() [ ConcertBrowserUtils::MakeIconButton( FConcertFrontendStyle::Get()->GetBrush("Concert.NewServer"), LOCTEXT("LaunchServerTooltip", "Launch a Multi-User server on your computer unless one is already running.\nThe editor UDP messaging settings will be passed to the launching server.\nThe server will use the server port found in Multi-User client settings if non 0 or use the editor udp messaging port number + 1, if non 0."), TAttribute<bool>(this, &SConcertClientSessionBrowser::IsLaunchServerButtonEnabled), FOnClicked::CreateSP(this, &SConcertClientSessionBrowser::OnLaunchServerButtonClicked), TAttribute<EVisibility>::Create([this]() { return IsLaunchServerButtonEnabled() ? EVisibility::Visible : EVisibility::Collapsed; })) ] // Stop server. +SOverlay::Slot() [ ConcertBrowserUtils::MakeIconButton( FConcertFrontendStyle::Get()->GetBrush("Concert.CloseServer"), LOCTEXT("ShutdownServerTooltip", "Shutdown the Multi-User server running on this computer."), true, // Always enabled, but might be collapsed. FOnClicked::CreateSP(this, &SConcertClientSessionBrowser::OnShutdownServerButtonClicked), TAttribute<EVisibility>::Create([this]() { return IsLaunchServerButtonEnabled() ? EVisibility::Collapsed : EVisibility::Visible; })) ] )
```

<a id="sym-139516"></a>

## SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410802::__anond5aa53410902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 184 · function

```
SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410802::__anond5aa53410902()
```

Лямбда AST · строки 184–184

```
184 Захват лямбды — [this]
184 Возвращает IsLaunchServerButtonEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-139517"></a>

## SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410802::__anond5aa53410a02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 194 · function

```
SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410802::__anond5aa53410a02()
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — [this]
194 Возвращает IsLaunchServerButtonEnabled() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-139518"></a>

## SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410b02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 205 · function

```
SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410b02(FToolBarBuilder& Builder)
```

Лямбда AST · строки 205–262

```
204 Захват лямбды — [this]
206 Объявляет — TAttribute<FText> AutoJoinTooltip = TAttribute<FText>::Create([this]() { if (Controller->GetConcertClient()->CanAutoConnect()) // Default session and server are configured? { return FText::Format(LOCTEXT("JoinDefaultSessionTooltip", "Join the default session '{0}' on '{1}'"), FText::FromString(Controller->GetConcertClient()->GetConfiguration()->DefaultSessionName), FText::FromString(Controller->GetConcertClient()->GetConfiguration()->DefaultServerURL)); } else { return LOCTEXT("JoinDefaultSessionConfiguredTooltip", "Join the default session configured in the Multi-Users settings"); } });
220 Объявляет — TAttribute<FText> CancelAutoJoinTooltip = TAttribute<FText>::Create([this]() { return FText::Format(LOCTEXT("CancelJoinDefaultSessionTooltip", "Cancel joining the default session '{0}' on '{1}'"), FText::FromString(Controller->GetConcertClient()->GetConfiguration()->DefaultSessionName), FText::FromString(Controller->GetConcertClient()->GetConfiguration()->DefaultServerURL)); });
227 Вызывает Builder.AddWidget( SNew(SOverlay) // Auto-join +SOverlay::Slot() [ ConcertBrowserUtils::MakeIconButton( FConcertFrontendStyle::Get()->GetBrush("Concert.JoinDefaultSession"), AutoJoinTooltip, TAttribute<bool>(this, &SConcertClientSessionBrowser::IsAutoJoinButtonEnabled), FOnClicked::CreateSP(this, &SConcertClientSessionBrowser::OnAutoJoinButtonClicked), // Default button shown if both auto-join/cancel are disabled. TAttribute<EVisibility>::Create([this]() { return !IsCancelAutoJoinButtonEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }) ) ] // Cancel auto join. +SOverlay::Slot() [ ConcertBrowserUtils::MakeIconButton( FConcertFrontendStyle::Get()->GetBrush("Concert.CancelAutoJoin"), CancelAutoJoinTooltip, TAttribute<bool>(this, &SConcertClientSessionBrowser::IsCancelAutoJoinButtonEnabled), FOnClicked::CreateSP(this, &SConcertClientSessionBrowser::OnCancelAutoJoinButtonClicked), TAttribute<EVisibility>::Create([this]() { return IsCancelAutoJoinButtonEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }) ) ] )
256 Вызывает Builder.AddWidget( ConcertBrowserUtils::MakeIconButton(FConcertFrontendStyle::Get()->GetBrush("Concert.JoinSession"), LOCTEXT("JoinButtonTooltip", "Join the selected session"), TAttribute<bool>(this, &SConcertClientSessionBrowser::IsJoinButtonEnabled), FOnClicked::CreateSP(this, &SConcertClientSessionBrowser::OnJoinButtonClicked), TAttribute<EVisibility>::Create([this]() { return !SessionBrowser->IsRestoreButtonEnabled() ? EVisibility::Visible : EVisibility::Collapsed; })) // Default button shown if both join/restore are disabled. )
```

<a id="sym-139519"></a>

## SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410b02::__anond5aa53410c02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 207 · function

```
SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410b02::__anond5aa53410c02()
```

Лямбда AST · строки 207–218

```
206 Захват лямбды — [this]
208 Если (Controller->GetConcertClient()->CanAutoConnect())
210   Возвращает FText::Format(LOCTEXT("JoinDefaultSessionTooltip", "Join the default session '{0}' on '{1}'"), FText::FromString(Controller->GetConcertClient()->GetConfiguration()->DefaultSessionName), FText::FromString(Controller->GetConcertClient()->GetConfiguration()->DefaultServerURL))
214 Иначе
216   Возвращает LOCTEXT("JoinDefaultSessionConfiguredTooltip", "Join the default session configured in the Multi-Users settings")
```

<a id="sym-139520"></a>

## SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410b02::__anond5aa53410d02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 221 · function

```
SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410b02::__anond5aa53410d02()
```

Лямбда AST · строки 221–225

```
220 Захват лямбды — [this]
222 Возвращает FText::Format(LOCTEXT("CancelJoinDefaultSessionTooltip", "Cancel joining the default session '{0}' on '{1}'"), FText::FromString(Controller->GetConcertClient()->GetConfiguration()->DefaultSessionName), FText::FromString(Controller->GetConcertClient()->GetConfiguration()->DefaultServerURL))
```

<a id="sym-139521"></a>

## SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410b02::__anond5aa53410e02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 238 · function

```
SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410b02::__anond5aa53410e02()
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — [this]
238 Возвращает !IsCancelAutoJoinButtonEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-139522"></a>

## SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410b02::__anond5aa53410f02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 250 · function

```
SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410b02::__anond5aa53410f02()
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — [this]
250 Возвращает IsCancelAutoJoinButtonEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-139523"></a>

## SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410b02::__anond5aa53411002

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 260 · function

```
SConcertClientSessionBrowser::ExtendControlButtons::__anond5aa53410b02::__anond5aa53411002()
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — [this]
260 Возвращает !SessionBrowser->IsRestoreButtonEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-139524"></a>

## SConcertClientSessionBrowser::ExtendSessionContextMenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 265 · function

```
void SConcertClientSessionBrowser::ExtendSessionContextMenu(const TSharedPtr<FConcertSessionTreeItem> & Item,FExtender & Extender)
```

AST · строки 265–289

```
267 Если (Item->Type == FConcertSessionTreeItem::EType::ActiveSession)
269   Вызывает Extender.AddMenuExtension( SConcertSessionBrowser::SessionContextMenuExtensionHooks::ManageSession, EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& Builder) { Builder.AddMenuEntry( LOCTEXT("CtxMenuJoin", "Join"), LOCTEXT("CtxMenuJoin_Tooltip", "Join the Session"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ OnJoinButtonClicked(); }), FCanExecuteAction::CreateLambda([SelectedCount = SessionBrowser->GetSelectedItems().Num()] { return SelectedCount == 1; }), FIsActionChecked::CreateLambda([this] { return false; })), NAME_None, EUserInterfaceActionType::Button ); }))
```

<a id="sym-139525"></a>

## SConcertClientSessionBrowser::ExtendSessionContextMenu::__anond5aa53411102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 274 · function

```
SConcertClientSessionBrowser::ExtendSessionContextMenu::__anond5aa53411102(FMenuBuilder& Builder)
```

Лямбда AST · строки 274–286

```
273 Захват лямбды — [this]
275 Вызывает Builder.AddMenuEntry( LOCTEXT("CtxMenuJoin", "Join"), LOCTEXT("CtxMenuJoin_Tooltip", "Join the Session"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ OnJoinButtonClicked(); }), FCanExecuteAction::CreateLambda([SelectedCount = SessionBrowser->GetSelectedItems().Num()] { return SelectedCount == 1; }), FIsActionChecked::CreateLambda([this] { return false; })), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-139526"></a>

## SConcertClientSessionBrowser::ExtendSessionContextMenu::__anond5aa53411102::__anond5aa53411202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 280 · function

```
SConcertClientSessionBrowser::ExtendSessionContextMenu::__anond5aa53411102::__anond5aa53411202()
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — [this]
280 Вызывает OnJoinButtonClicked()
```

<a id="sym-139527"></a>

## SConcertClientSessionBrowser::ExtendSessionContextMenu::__anond5aa53411102::__anond5aa53411302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 281 · function

```
SConcertClientSessionBrowser::ExtendSessionContextMenu::__anond5aa53411102::__anond5aa53411302
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — [SelectedCount = SessionBrowser->GetSelectedItems().Num()]
281 Возвращает SelectedCount == 1
```

<a id="sym-139528"></a>

## SConcertClientSessionBrowser::ExtendSessionContextMenu::__anond5aa53411102::__anond5aa53411402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 282 · function

```
SConcertClientSessionBrowser::ExtendSessionContextMenu::__anond5aa53411102::__anond5aa53411402
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [this]
282 Возвращает false
```

<a id="sym-139529"></a>

## SConcertClientSessionBrowser::MakeUserAndSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 291 · function

```
TSharedRef<SWidget> SConcertClientSessionBrowser::MakeUserAndSettings(TSharedPtr<FText> InSearchText,const TSharedRef<IConcertClient> & Client)
```

AST · строки 291–318

```
293 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(UE::ConcertSharedSlate::SClientName) .ClientInfo(UE::ConcertClientSharedSlate::MakeLocalClientInfoAttribute(Client)) .HighlightText_Lambda([InSearchText](){ return *InSearchText.Get(); }) ] // The "Settings" icons. +SHorizontalBox::Slot() .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked_Lambda([](){FModuleManager::GetModulePtr<ISettingsModule>("Settings")->ShowViewer("Project", "Plugins", "Concert"); return FReply::Handled(); }) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Settings")) ] ]
```

<a id="sym-139530"></a>

## SConcertClientSessionBrowser::MakeUserAndSettings::__anond5aa53411502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 300 · function

```
SConcertClientSessionBrowser::MakeUserAndSettings::__anond5aa53411502()
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — [InSearchText]
300 Возвращает *InSearchText.Get()
```

<a id="sym-139531"></a>

## SConcertClientSessionBrowser::MakeUserAndSettings::__anond5aa53411602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 310 · function

```
SConcertClientSessionBrowser::MakeUserAndSettings::__anond5aa53411602()
```

Лямбда AST · строки 310–310

```
310 Захват лямбды — []
310 Вызывает FModuleManager::GetModulePtr<ISettingsModule>("Settings")->ShowViewer("Project", "Plugins", "Concert")
310 Возвращает FReply::Handled()
```

<a id="sym-139532"></a>

## SConcertClientSessionBrowser::MakeOverlayedTableView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 320 · function

```
TSharedRef<SWidget> SConcertClientSessionBrowser::MakeOverlayedTableView(const TSharedRef<SWidget> & SessionTable)
```

AST · строки 320–337

```
322 Возвращает SNew(SOverlay) +SOverlay::Slot() [ SessionTable ] +SOverlay::Slot() .Padding(0, 20, 0, 0) // To ensure the panel is below the row header. [ SessionDiscoveryPanel.ToSharedRef() ] +SOverlay::Slot() .Padding(0, 20, 0, 0) // To ensure the panel is below the row header. [ ServerDiscoveryPanel.ToSharedRef() ]
```

<a id="sym-139533"></a>

## SConcertClientSessionBrowser::ScheduleDiscoveryTaskIfPossible

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 339 · function

```
void SConcertClientSessionBrowser::ScheduleDiscoveryTaskIfPossible(bool bForceTaskStart)
```

AST · строки 339–349

```
341 Если (bForceTaskStart || DiscoveryTask.IsCompleted())
343   Записывает в bLocalServerRunning значение bForceTaskStart ? false : DiscoveryTask.GetResult()
344   Записывает в DiscoveryTask значение UE::Tasks::Launch( UE_SOURCE_LOCATION, [] { return IMultiUserClientModule::Get().IsConcertServerRunning(); })
```

<a id="sym-139534"></a>

## SConcertClientSessionBrowser::ScheduleDiscoveryTaskIfPossible::__anond5aa53411702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 345 · function

```
SConcertClientSessionBrowser::ScheduleDiscoveryTaskIfPossible::__anond5aa53411702
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — []
346 Возвращает IMultiUserClientModule::Get().IsConcertServerRunning()
```

<a id="sym-139535"></a>

## SConcertClientSessionBrowser::TickDiscovery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 351 · function

```
EActiveTimerReturnType SConcertClientSessionBrowser::TickDiscovery(double InCurrentTime,float InDeltaTime)
```

AST · строки 351–356

```
353 Вызывает ScheduleDiscoveryTaskIfPossible(false)
354 Вызывает UpdateDiscovery()
355 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-139536"></a>

## SConcertClientSessionBrowser::UpdateDiscovery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 358 · function

```
void SConcertClientSessionBrowser::UpdateDiscovery()
```

AST · строки 358–382

```
361 Объявляет — TPair<uint32, uint32> ServerSessionListVersions = Controller->TickServersAndSessionsDiscovery();
362 Записывает в ServerListVersion значение ServerSessionListVersions.Key
364 Если (ServerSessionListVersions.Value != DisplayedSessionListVersion)
366   Вызывает SessionBrowser->RefreshSessionList()
367   Записывает в DisplayedSessionListVersion значение ServerSessionListVersions.Value
371 Объявляет — TArray<TSharedPtr<FConcertSessionTreeItem>> SelectedSession = SessionBrowser->GetSelectedItems();
372 Если (SelectedSession.Num() && SelectedSession[0]->Type == FConcertSessionTreeItem::EType::ActiveSession)
375   Объявляет — uint32 CachedClientListVersion = Controller->TickClientsDiscovery(SelectedSession[0]->ServerAdminEndpointId, SelectedSession[0]->SessionId);
376   Если (CachedClientListVersion != DisplayedClientListVersion)
378     Вызывает RefreshClientList(Controller->GetClients(SelectedSession[0]->ServerAdminEndpointId, SelectedSession[0]->SessionId))
379     Записывает в DisplayedClientListVersion значение CachedClientListVersion
```

<a id="sym-139537"></a>

## SConcertClientSessionBrowser::RefreshClientList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 384 · function

```
void SConcertClientSessionBrowser::RefreshClientList(const TArray<FConcertSessionClientInfo> & LastestClientList)
```

AST · строки 384–414

```
387 Объявляет — TArray<TSharedPtr<FConcertSessionClientInfo>> SelectedItems = ClientsView->GetSelectedItems();
390 Объявляет — TArray<TSharedPtr<FConcertSessionClientInfo>> LatestClientPtrs;
391 Вызывает Algo::Transform(LastestClientList, LatestClientPtrs, [](const FConcertSessionClientInfo& Client) { return MakeShared<FConcertSessionClientInfo>(Client); })
394 Вызывает ConcertFrontendUtils::SyncArraysByPredicate(Clients, MoveTemp(LatestClientPtrs), [](const TSharedPtr<FConcertSessionClientInfo>& ClientToFind) { return [ClientToFind](const TSharedPtr<FConcertSessionClientInfo>& PotentialClientMatch) { return PotentialClientMatch->ClientEndpointId == ClientToFind->ClientEndpointId && PotentialClientMatch->ClientInfo == ClientToFind->ClientInfo; }; })
403 Вызывает Clients.StableSort([](const TSharedPtr<FConcertSessionClientInfo>& Lhs, const TSharedPtr<FConcertSessionClientInfo>& Rhs) { return Lhs->ClientInfo.DisplayName < Rhs->ClientInfo.DisplayName; })
409 Если (SelectedItems.Num())
411   Вызывает ClientsView->SetSelection(SelectedItems[0])
413 Вызывает ClientsView->RequestListRefresh()
```

<a id="sym-139538"></a>

## SConcertClientSessionBrowser::RefreshClientList::__anond5aa53411802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 391 · function

```
SConcertClientSessionBrowser::RefreshClientList::__anond5aa53411802(const FConcertSessionClientInfo& Client)
```

Лямбда AST · строки 391–391

```
391 Захват лямбды — []
391 Возвращает MakeShared<FConcertSessionClientInfo>(Client)
```

<a id="sym-139539"></a>

## SConcertClientSessionBrowser::RefreshClientList::__anond5aa53411902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 395 · function

```
SConcertClientSessionBrowser::RefreshClientList::__anond5aa53411902(const TSharedPtr<FConcertSessionClientInfo>& ClientToFind)
```

Лямбда AST · строки 395–400

```
394 Захват лямбды — []
396 Возвращает [ClientToFind](const TSharedPtr<FConcertSessionClientInfo>& PotentialClientMatch) { return PotentialClientMatch->ClientEndpointId == ClientToFind->ClientEndpointId && PotentialClientMatch->ClientInfo == ClientToFind->ClientInfo; }
```

<a id="sym-139540"></a>

## SConcertClientSessionBrowser::RefreshClientList::__anond5aa53411902::__anond5aa53411a02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 397 · function

```
SConcertClientSessionBrowser::RefreshClientList::__anond5aa53411902::__anond5aa53411a02(const TSharedPtr<FConcertSessionClientInfo>& PotentialClientMatch)
```

Лямбда AST · строки 397–399

```
396 Захват лямбды — [ClientToFind]
398 Возвращает PotentialClientMatch->ClientEndpointId == ClientToFind->ClientEndpointId && PotentialClientMatch->ClientInfo == ClientToFind->ClientInfo
```

<a id="sym-139541"></a>

## SConcertClientSessionBrowser::RefreshClientList::__anond5aa53411b02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 404 · function

```
SConcertClientSessionBrowser::RefreshClientList::__anond5aa53411b02(const TSharedPtr<FConcertSessionClientInfo>& Lhs, const TSharedPtr<FConcertSessionClientInfo>& Rhs)
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — []
405 Возвращает Lhs->ClientInfo.DisplayName < Rhs->ClientInfo.DisplayName
```

<a id="sym-139542"></a>

## SConcertClientSessionBrowser::MakeSessionDetails

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 416 · function

```
TSharedRef<SWidget> SConcertClientSessionBrowser::MakeSessionDetails(TSharedPtr<FConcertSessionTreeItem> Item)
```

AST · строки 416–433

```
418 Объявляет — const FConcertSessionInfo* SessionInfo = nullptr;
420 Если (Item.IsValid())
422   Если (Item->Type == FConcertSessionTreeItem::EType::ActiveSession || Item->Type == FConcertSessionTreeItem::EType::SaveSession)
424     Возвращает MakeActiveSessionDetails(Item)
426   Иначе
426     Если (Item->Type == FConcertSessionTreeItem::EType::ArchivedSession)
428       Возвращает MakeArchivedSessionDetails(Item)
432 Возвращает NoSessionSelectedPanel.ToSharedRef()
```

<a id="sym-139543"></a>

## SConcertClientSessionBrowser::MakeActiveSessionDetails

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 435 · function

```
TSharedRef<SWidget> SConcertClientSessionBrowser::MakeActiveSessionDetails(TSharedPtr<FConcertSessionTreeItem> Item)
```

AST · строки 435–546

```
437 Объявляет — const TOptional<FConcertSessionInfo> SessionInfo = Controller->GetActiveSessionInfo(Item->ServerAdminEndpointId, Item->SessionId);
438 Если (!SessionInfo)
440   Возвращает NoSessionSelectedPanel.ToSharedRef()
443 Объявляет — TSharedPtr<SGridPanel> Grid;
446 Объявляет — TSharedPtr<bool> bDetailsAreaExpanded = MakeShared<bool>(false);
447 Объявляет — TSharedPtr<bool> bClientsAreaExpanded = MakeShared<bool>(true);
449 Объявляет — auto DetailsAreaSizeRule = [this, bDetailsAreaExpanded]() { return *bDetailsAreaExpanded ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent; };
454 Объявляет — auto OnDetailsAreaExpansionChanged = [bDetailsAreaExpanded](bool bExpanded) { *bDetailsAreaExpanded = bExpanded; };
459 Объявляет — auto ClientsAreaSizeRule = [this, bClientsAreaExpanded]() { return *bClientsAreaExpanded ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent; };
464 Объявляет — auto OnClientsAreaExpansionChanged = [bClientsAreaExpanded](bool bExpanded) { *bClientsAreaExpanded = bExpanded; };
469 Объявляет — TSharedRef<SSplitter> Widget = SNew(SSplitter) .Orientation(Orient_Vertical) // Details. +SSplitter::Slot() .SizeRule(TAttribute<SSplitter::ESizeRule>::Create(DetailsAreaSizeRule)) .Value(0.6) [ SAssignNew(DetailsArea, SExpandableArea) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) .BorderImage_Lambda([this]() { return ConcertFrontendUtils::GetExpandableAreaBorderImage(*DetailsArea); }) .BodyBorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BodyBorderBackgroundColor(FLinearColor::White) .OnAreaExpansionChanged(FOnBooleanValueChanged::CreateLambda(OnDetailsAreaExpansionChanged)) .InitiallyCollapsed(!(*bDetailsAreaExpanded)) .HeaderContent() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("Details", "Details"), FText::FromString(Item->SessionName))) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] .BodyContent() [ SNew(SScrollBox) .Orientation(Orient_Vertical) +SScrollBox::Slot() [ SNew(SBox) .Padding(FMargin(0, 2, 0, 2)) [ SAssignNew(Grid, SGridPanel) ] ] ] ] // Clients +SSplitter::Slot() .SizeRule(TAttribute<SSplitter::ESizeRule>::Create(ClientsAreaSizeRule)) .Value(0.4) [ SAssignNew(ClientsArea, SExpandableArea) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) .BorderImage_Lambda([this]() { return ConcertFrontendUtils::GetExpandableAreaBorderImage(*ClientsArea); }) .BodyBorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BodyBorderBackgroundColor(FLinearColor::White) .OnAreaExpansionChanged(FOnBooleanValueChanged::CreateLambda(OnClientsAreaExpansionChanged)) .InitiallyCollapsed(!(*bClientsAreaExpanded)) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("Clients", "Clients")) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] .BodyContent() [ SNew(SOverlay) +SOverlay::Slot() [ ClientsView.ToSharedRef() ] +SOverlay::Slot() [ NoClientPanel.ToSharedRef() ] ] ];
540 Вызывает PopulateSessionInfoGrid(*Grid, *SessionInfo)
543 Вызывает RefreshClientList(Controller->GetClients(Item->ServerAdminEndpointId, Item->SessionId))
545 Возвращает Widget
```

<a id="sym-139544"></a>

## SConcertClientSessionBrowser::MakeActiveSessionDetails::__anond5aa53411c02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 450 · function

```
SConcertClientSessionBrowser::MakeActiveSessionDetails::__anond5aa53411c02()
```

Лямбда AST · строки 450–452

```
449 Захват лямбды — [this, bDetailsAreaExpanded]
451 Возвращает *bDetailsAreaExpanded ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-139545"></a>

## SConcertClientSessionBrowser::MakeActiveSessionDetails::__anond5aa53411d02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 455 · function

```
SConcertClientSessionBrowser::MakeActiveSessionDetails::__anond5aa53411d02(bool bExpanded)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — [bDetailsAreaExpanded]
456 Записывает в *bDetailsAreaExpanded значение bExpanded
```

<a id="sym-139546"></a>

## SConcertClientSessionBrowser::MakeActiveSessionDetails::__anond5aa53411e02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 460 · function

```
SConcertClientSessionBrowser::MakeActiveSessionDetails::__anond5aa53411e02()
```

Лямбда AST · строки 460–462

```
459 Захват лямбды — [this, bClientsAreaExpanded]
461 Возвращает *bClientsAreaExpanded ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-139547"></a>

## SConcertClientSessionBrowser::MakeActiveSessionDetails::__anond5aa53411f02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 465 · function

```
SConcertClientSessionBrowser::MakeActiveSessionDetails::__anond5aa53411f02(bool bExpanded)
```

Лямбда AST · строки 465–467

```
464 Захват лямбды — [bClientsAreaExpanded]
466 Записывает в *bClientsAreaExpanded значение bExpanded
```

<a id="sym-139548"></a>

## SConcertClientSessionBrowser::MakeActiveSessionDetails::__anond5aa53412002

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 479 · function

```
SConcertClientSessionBrowser::MakeActiveSessionDetails::__anond5aa53412002()
```

Лямбда AST · строки 479–479

```
479 Захват лямбды — [this]
479 Возвращает ConcertFrontendUtils::GetExpandableAreaBorderImage(*DetailsArea)
```

<a id="sym-139549"></a>

## SConcertClientSessionBrowser::MakeActiveSessionDetails::__anond5aa53412102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 513 · function

```
SConcertClientSessionBrowser::MakeActiveSessionDetails::__anond5aa53412102()
```

Лямбда AST · строки 513–513

```
513 Захват лямбды — [this]
513 Возвращает ConcertFrontendUtils::GetExpandableAreaBorderImage(*ClientsArea)
```

<a id="sym-139550"></a>

## SConcertClientSessionBrowser::MakeArchivedSessionDetails

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 548 · function

```
TSharedRef<SWidget> SConcertClientSessionBrowser::MakeArchivedSessionDetails(TSharedPtr<FConcertSessionTreeItem> Item)
```

AST · строки 548–589

```
550 Объявляет — const TOptional<FConcertSessionInfo> SessionInfo = Controller->GetArchivedSessionInfo(Item->ServerAdminEndpointId, Item->SessionId);
551 Если (!SessionInfo)
553   Возвращает NoSessionSelectedPanel.ToSharedRef()
556 Объявляет — TSharedPtr<SGridPanel> Grid;
558 Объявляет — TSharedRef<SExpandableArea> Widget = SAssignNew(DetailsArea, SExpandableArea) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) .BorderImage_Lambda([this]() { return ConcertFrontendUtils::GetExpandableAreaBorderImage(*DetailsArea); }) .BodyBorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BodyBorderBackgroundColor(FLinearColor::White) .InitiallyCollapsed(true) .HeaderContent() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("Details", "Details"), FText::FromString(Item->SessionName))) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] .BodyContent() [ SNew(SScrollBox) .Orientation(Orient_Vertical) +SScrollBox::Slot() [ SNew(SBox) .Padding(FMargin(0, 2, 0, 2)) [ SAssignNew(Grid, SGridPanel) ] ] ];
586 Вызывает PopulateSessionInfoGrid(*Grid, *SessionInfo)
588 Возвращает Widget
```

<a id="sym-139551"></a>

## SConcertClientSessionBrowser::MakeArchivedSessionDetails::__anond5aa53412202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 560 · function

```
SConcertClientSessionBrowser::MakeArchivedSessionDetails::__anond5aa53412202()
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — [this]
560 Возвращает ConcertFrontendUtils::GetExpandableAreaBorderImage(*DetailsArea)
```

<a id="sym-139552"></a>

## SConcertClientSessionBrowser::PopulateSessionInfoGrid

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 591 · function

```
void SConcertClientSessionBrowser::PopulateSessionInfoGrid(SGridPanel & Grid,const FConcertSessionInfo & SessionInfo)
```

AST · строки 591–623

```
594 Объявляет — auto AddDetailRow = [](SGridPanel& Grid, int32 Row, const FText& Label, const FText& Value) { const float RowPadding = (Row == 0) ? 0.0f : 4.0f; // Space between line. const float ColPadding = 4.0f; // Space between columns. (Minimum) Grid.AddSlot(0, Row) .Padding(0.0f, RowPadding, ColPadding, 0.0f) [ SNew(STextBlock).Text(Label) ]; Grid.AddSlot(1, Row) .Padding(0.0f, RowPadding, 0.0f, 0.0f) [ SNew(STextBlock).Text(Value) ]; };
612 Объявляет — int32 Row = 0;
613 Вызывает AddDetailRow(Grid, Row++, LOCTEXT("SessionId", "Session ID:"), FText::FromString(SessionInfo.SessionId.ToString()))
614 Вызывает AddDetailRow(Grid, Row++, LOCTEXT("SessionName", "Session Name:"), FText::FromString(SessionInfo.SessionName))
615 Вызывает AddDetailRow(Grid, Row++, LOCTEXT("Owner", "Owner:"), FText::FromString(SessionInfo.OwnerUserName))
616 Вызывает AddDetailRow(Grid, Row++, LOCTEXT("Project", "Project:"), FText::FromString(SessionInfo.Settings.ProjectName))
617 Если (SessionInfo.VersionInfos.Num() > 0)
619   Объявляет — const FConcertSessionVersionInfo& VersionInfo = SessionInfo.VersionInfos.Last();
620   Вызывает AddDetailRow(Grid, Row++, LOCTEXT("EngineVersion", "Engine Version:"), VersionInfo.AsText())
622 Вызывает AddDetailRow(Grid, Row++, LOCTEXT("ServerEndPointId", "Server Endpoint ID:"), FText::FromString(SessionInfo.ServerEndpointId.ToString()))
```

<a id="sym-139553"></a>

## SConcertClientSessionBrowser::PopulateSessionInfoGrid::__anond5aa53412302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 595 · function

```
SConcertClientSessionBrowser::PopulateSessionInfoGrid::__anond5aa53412302(SGridPanel& Grid, int32 Row, const FText& Label, const FText& Value)
```

Лямбда AST · строки 595–610

```
594 Захват лямбды — []
596 Объявляет — const float RowPadding = (Row == 0) ? 0.0f : 4.0f;
597 Объявляет — const float ColPadding = 4.0f;
599 Операция — Grid.AddSlot(0, Row) .Padding(0.0f, RowPadding, ColPadding, 0.0f) [ SNew(STextBlock).Text(Label) ]
605 Операция — Grid.AddSlot(1, Row) .Padding(0.0f, RowPadding, 0.0f, 0.0f) [ SNew(STextBlock).Text(Value) ]
```

<a id="sym-139554"></a>

## SConcertClientSessionBrowser::OnGenerateClientRowWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 625 · function

```
TSharedRef<ITableRow> SConcertClientSessionBrowser::OnGenerateClientRowWidget(TSharedPtr<FConcertSessionClientInfo> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 625–652

```
627 Возвращает SNew(STableRow<TSharedPtr<FConcertSessionClientInfo>>, OwnerTable) [ SNew(SHorizontalBox) .ToolTipText(Item->ToDisplayString()) // The user "Avatar color" displayed as a small square colored by the user avatar color. +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(Item->ClientInfo.AvatarColor) .Image(FAppStyle::GetBrush("Icons.FilledCircle")) ] // The user "Display Name". +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4.0, 2.0)) [ SNew(STextBlock) .Text(FText::FromString(Item->ClientInfo.DisplayName)) ] ]
```

<a id="sym-139555"></a>

## SConcertClientSessionBrowser::OnSessionSelectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 654 · function

```
void SConcertClientSessionBrowser::OnSessionSelectionChanged(const TSharedPtr<FConcertSessionTreeItem> & SelectedSession)
```

AST · строки 654–661

```
657 Вызывает Clients.Reset()
660 Вызывает SessionDetailsView->SetContent(MakeSessionDetails(SelectedSession))
```

<a id="sym-139556"></a>

## SConcertClientSessionBrowser::OnSessionDoubleClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 663 · function

```
void SConcertClientSessionBrowser::OnSessionDoubleClicked(const TSharedPtr<FConcertSessionTreeItem> & SelectedSession)
```

AST · строки 663–676

```
665 Выбор ветви — switch (SelectedSession->Type)
667   Ветка FConcertSessionTreeItem::EType::ActiveSession
668     Вызывает RequestJoinSession(SelectedSession)
669     Выходит из ближайшего цикла или switch — break;
670   Ветка FConcertSessionTreeItem::EType::ArchivedSession
671     Вызывает SessionBrowser->InsertRestoreSessionAsEditableRow(SelectedSession)
672     Выходит из ближайшего цикла или switch — break;
673   Ветка default
674     Вызывает checkNoEntry()
```

<a id="sym-139557"></a>

## SConcertClientSessionBrowser::ConfirmDeleteSessionWithDialog

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 678 · function

```
bool SConcertClientSessionBrowser::ConfirmDeleteSessionWithDialog(const TArray<TSharedPtr<FConcertSessionTreeItem>> & SessionItems) const
```

AST · строки 678–697

```
680 Объявляет — TSet<FString> SessionNames;
681 Объявляет — TSet<FString> UniqueServers;
683 Вызывает Algo::Transform(SessionItems, Algo::TieTupleAdd(SessionNames, UniqueServers), [](const TSharedPtr<FConcertSessionTreeItem>& Item) { return MakeTuple(Item->SessionName, Item->ServerName); })
688 Объявляет — const FText ConfirmationMessage = FText::Format( LOCTEXT("DeleteSessionConfirmationMessage", "Do you really want to delete {0} {0}|plural(one=session,other=sessions) from {1} {1}|plural(one=server,other=servers)?\n\nThe {0}|plural(one=session,other=sessions) {2} will be deleted from the {1}|plural(one=server,other=servers) {3}."), SessionItems.Num(), UniqueServers.Num(), FText::FromString(FString::JoinBy(SessionNames, TEXT(", "), [](const FString& Name) { return FString("\n\t- ") + Name; }) + FString("\n")), FText::FromString(FString::Join(UniqueServers, TEXT(", "))) );
695 Объявляет — const FText ConfirmationTitle = LOCTEXT("DeleteSessionConfirmationTitle", "Delete Session Confirmation");
696 Возвращает FMessageDialog::Open(EAppMsgType::YesNo, ConfirmationMessage, ConfirmationTitle) == EAppReturnType::Yes
```

<a id="sym-139558"></a>

## SConcertClientSessionBrowser::ConfirmDeleteSessionWithDialog::__anond5aa53412402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 684 · function

```
SConcertClientSessionBrowser::ConfirmDeleteSessionWithDialog::__anond5aa53412402(const TSharedPtr<FConcertSessionTreeItem>& Item)
```

Лямбда AST · строки 684–686

```
683 Захват лямбды — []
685 Возвращает MakeTuple(Item->SessionName, Item->ServerName)
```

<a id="sym-139559"></a>

## SConcertClientSessionBrowser::ConfirmDeleteSessionWithDialog::__anond5aa53412502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 692 · function

```
SConcertClientSessionBrowser::ConfirmDeleteSessionWithDialog::__anond5aa53412502(const FString& Name)
```

Лямбда AST · строки 692–692

```
692 Захват лямбды — []
692 Возвращает FString("\n\t- ") + Name
```

<a id="sym-139560"></a>

## SConcertClientSessionBrowser::IsLaunchServerButtonEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 699 · function

```
bool SConcertClientSessionBrowser::IsLaunchServerButtonEnabled() const
```

Возвращает результат применения оператора ! к bLocalServerRunning.

AST · строки 699–702

```
701 Возвращает !bLocalServerRunning
```

<a id="sym-139561"></a>

## SConcertClientSessionBrowser::IsJoinButtonEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 704 · function

```
bool SConcertClientSessionBrowser::IsJoinButtonEnabled() const
```

AST · строки 704–708

```
706 Объявляет — TArray<TSharedPtr<FConcertSessionTreeItem>> SelectedItems = SessionBrowser->GetSelectedItems();
707 Возвращает SelectedItems.Num() == 1 && SelectedItems[0]->Type == FConcertSessionTreeItem::EType::ActiveSession
```

<a id="sym-139562"></a>

## SConcertClientSessionBrowser::IsAutoJoinButtonEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 710 · function

```
bool SConcertClientSessionBrowser::IsAutoJoinButtonEnabled() const
```

AST · строки 710–713

```
712 Возвращает Controller->GetConcertClient()->CanAutoConnect() && !Controller->GetConcertClient()->IsAutoConnecting()
```

<a id="sym-139563"></a>

## SConcertClientSessionBrowser::IsCancelAutoJoinButtonEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 715 · function

```
bool SConcertClientSessionBrowser::IsCancelAutoJoinButtonEnabled() const
```

AST · строки 715–718

```
717 Возвращает Controller->GetConcertClient()->IsAutoConnecting()
```

<a id="sym-139564"></a>

## SConcertClientSessionBrowser::OnNewButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 720 · function

```
FReply SConcertClientSessionBrowser::OnNewButtonClicked()
```

AST · строки 720–724

```
722 Вызывает SessionBrowser->InsertNewSessionEditableRow()
723 Возвращает FReply::Handled()
```

<a id="sym-139565"></a>

## SConcertClientSessionBrowser::OnLaunchServerButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 726 · function

```
FReply SConcertClientSessionBrowser::OnLaunchServerButtonClicked()
```

AST · строки 726–731

```
728 Вызывает IMultiUserClientModule::Get().LaunchConcertServer()
729 Вызывает ScheduleDiscoveryTaskIfPossible(false)
730 Возвращает FReply::Handled()
```

<a id="sym-139566"></a>

## SConcertClientSessionBrowser::OnShutdownServerButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 733 · function

```
FReply SConcertClientSessionBrowser::OnShutdownServerButtonClicked()
```

AST · строки 733–740

```
735 Если (bLocalServerRunning)
737   Вызывает IMultiUserClientModule::Get().ShutdownConcertServer()
739 Возвращает FReply::Handled()
```

<a id="sym-139567"></a>

## SConcertClientSessionBrowser::OnAutoJoinButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 742 · function

```
FReply SConcertClientSessionBrowser::OnAutoJoinButtonClicked()
```

AST · строки 742–749

```
744 Объявляет — IConcertClientPtr ConcertClient = Controller->GetConcertClient();
747 Вызывает ConcertClient->StartAutoConnect()
748 Возвращает FReply::Handled()
```

<a id="sym-139568"></a>

## SConcertClientSessionBrowser::OnCancelAutoJoinButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 751 · function

```
FReply SConcertClientSessionBrowser::OnCancelAutoJoinButtonClicked()
```

AST · строки 751–755

```
753 Вызывает Controller->GetConcertClient()->StopAutoConnect()
754 Возвращает FReply::Handled()
```

<a id="sym-139569"></a>

## SConcertClientSessionBrowser::OnJoinButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 757 · function

```
FReply SConcertClientSessionBrowser::OnJoinButtonClicked()
```

AST · строки 757–765

```
759 Объявляет — TArray<TSharedPtr<FConcertSessionTreeItem>> SelectedItems = SessionBrowser->GetSelectedItems();
760 Если (SelectedItems.Num() == 1)
762   Вызывает RequestJoinSession(SelectedItems[0])
764 Возвращает FReply::Handled()
```

<a id="sym-139570"></a>

## SConcertClientSessionBrowser::RequestJoinSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 767 · function

```
void SConcertClientSessionBrowser::RequestJoinSession(const TSharedPtr<FConcertSessionTreeItem> & LiveItem)
```

Передаёт управление Controller->JoinSession с аргументами LiveItem->ServerAdminEndpointId, LiveItem->SessionId. Сам вызов записан как отдельная инструкция.

AST · строки 767–770

```
769 Вызывает Controller->JoinSession(LiveItem->ServerAdminEndpointId, LiveItem->SessionId)
```

<a id="sym-139571"></a>

## SConcertClientSessionBrowser::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.cpp, строка 772 · function

```
void SConcertClientSessionBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 772–794

```
775 Если (Controller->GetAndClearDiscoveryUpdateFlag())
778   Вызывает UpdateDiscovery()
782 Если (DefaultServerURL != Controller->GetConcertClient()->GetConfiguration()->DefaultServerURL)
784   Записывает в DefaultServerURL значение Controller->GetConcertClient()->GetConfiguration()->DefaultServerURL
785   Записывает в bRefreshSessionFilter значение true
789 Если (bRefreshSessionFilter)
791   Вызывает SessionBrowser->RefreshSessionList()
792   Записывает в bRefreshSessionFilter значение false
```

<a id="sym-139572"></a>

## SConcertClientSessionBrowser::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 30 · function

```
SConcertClientSessionBrowser::SLATE_BEGIN_ARGS(SConcertClientSessionBrowser)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-139573"></a>

## SConcertClientSessionBrowser::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 31 · prototype

```
SConcertClientSessionBrowser::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-139574"></a>

## SConcertClientSessionBrowser::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 39 · prototype

```
void SConcertClientSessionBrowser::Construct(const FArguments & InArgs,IConcertClientPtr InConcertClient,TSharedPtr<FText> InSearchText)
```

[Разбор связанной реализации](symbols-0140.md#sym-139505)

Комментарий исходника

```
Constructs the Browser.
@param InArgs The Slate argument list.
@param InConcertClient The concert client used to list, join, delete the sessions.
@param[in,out] InSearchText The text to set in the search box and to remember (as output). Cannot be null.
```

<a id="sym-139575"></a>

## SConcertClientSessionBrowser::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 41 · prototype

```
void SConcertClientSessionBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0140.md#sym-139571)

<a id="sym-139576"></a>

## SConcertClientSessionBrowser::MakeBrowserContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 74 · prototype

```
TSharedRef<SWidget> SConcertClientSessionBrowser::MakeBrowserContent(TSharedPtr<FText> InSearchText,const TSharedRef<IConcertClient> & Client)
```

[Разбор связанной реализации](symbols-0140.md#sym-139512)

Комментарий исходника

```
Layout the 'session|details' split view.
```

<a id="sym-139577"></a>

## SConcertClientSessionBrowser::ExtendControlButtons

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 75 · prototype

```
void SConcertClientSessionBrowser::ExtendControlButtons(FExtender & Extender)
```

[Разбор связанной реализации](symbols-0140.md#sym-139514)

<a id="sym-139578"></a>

## SConcertClientSessionBrowser::ExtendSessionContextMenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 76 · prototype

```
void SConcertClientSessionBrowser::ExtendSessionContextMenu(const TSharedPtr<FConcertSessionTreeItem> & Item,FExtender & Extender)
```

[Разбор связанной реализации](symbols-0140.md#sym-139524)

<a id="sym-139579"></a>

## SConcertClientSessionBrowser::MakeUserAndSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 77 · prototype

```
TSharedRef<SWidget> SConcertClientSessionBrowser::MakeUserAndSettings(TSharedPtr<FText> InSearchText,const TSharedRef<IConcertClient> & Client)
```

[Разбор связанной реализации](symbols-0140.md#sym-139529)

<a id="sym-139580"></a>

## SConcertClientSessionBrowser::MakeOverlayedTableView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 78 · prototype

```
TSharedRef<SWidget> SConcertClientSessionBrowser::MakeOverlayedTableView(const TSharedRef<SWidget> & TableView)
```

[Разбор связанной реализации](symbols-0140.md#sym-139532)

<a id="sym-139581"></a>

## SConcertClientSessionBrowser::MakeSessionDetails

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 81 · prototype

```
TSharedRef<SWidget> SConcertClientSessionBrowser::MakeSessionDetails(TSharedPtr<FConcertSessionTreeItem> Item)
```

[Разбор связанной реализации](symbols-0140.md#sym-139542)

Комментарий исходника

```
Layouts the session detail panel.
```

<a id="sym-139582"></a>

## SConcertClientSessionBrowser::MakeActiveSessionDetails

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 82 · prototype

```
TSharedRef<SWidget> SConcertClientSessionBrowser::MakeActiveSessionDetails(TSharedPtr<FConcertSessionTreeItem> Item)
```

[Разбор связанной реализации](symbols-0140.md#sym-139543)

<a id="sym-139583"></a>

## SConcertClientSessionBrowser::MakeArchivedSessionDetails

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 83 · prototype

```
TSharedRef<SWidget> SConcertClientSessionBrowser::MakeArchivedSessionDetails(TSharedPtr<FConcertSessionTreeItem> Item)
```

[Разбор связанной реализации](symbols-0140.md#sym-139550)

<a id="sym-139584"></a>

## SConcertClientSessionBrowser::OnGenerateClientRowWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 84 · prototype

```
TSharedRef<ITableRow> SConcertClientSessionBrowser::OnGenerateClientRowWidget(TSharedPtr<FConcertSessionClientInfo> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0140.md#sym-139554)

<a id="sym-139585"></a>

## SConcertClientSessionBrowser::PopulateSessionInfoGrid

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 85 · prototype

```
void SConcertClientSessionBrowser::PopulateSessionInfoGrid(SGridPanel & Grid,const FConcertSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0140.md#sym-139552)

<a id="sym-139586"></a>

## SConcertClientSessionBrowser::IsLaunchServerButtonEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 88 · prototype

```
bool SConcertClientSessionBrowser::IsLaunchServerButtonEnabled() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139560)

Комментарий исходника

```
The buttons in some overlays
```

<a id="sym-139587"></a>

## SConcertClientSessionBrowser::IsJoinButtonEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 89 · prototype

```
bool SConcertClientSessionBrowser::IsJoinButtonEnabled() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139561)

<a id="sym-139588"></a>

## SConcertClientSessionBrowser::IsAutoJoinButtonEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 90 · prototype

```
bool SConcertClientSessionBrowser::IsAutoJoinButtonEnabled() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139562)

<a id="sym-139589"></a>

## SConcertClientSessionBrowser::IsCancelAutoJoinButtonEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 91 · prototype

```
bool SConcertClientSessionBrowser::IsCancelAutoJoinButtonEnabled() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139563)

<a id="sym-139590"></a>

## SConcertClientSessionBrowser::OnNewButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 92 · prototype

```
FReply SConcertClientSessionBrowser::OnNewButtonClicked()
```

[Разбор связанной реализации](symbols-0140.md#sym-139564)

<a id="sym-139591"></a>

## SConcertClientSessionBrowser::OnLaunchServerButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 93 · prototype

```
FReply SConcertClientSessionBrowser::OnLaunchServerButtonClicked()
```

[Разбор связанной реализации](symbols-0140.md#sym-139565)

<a id="sym-139592"></a>

## SConcertClientSessionBrowser::OnShutdownServerButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 94 · prototype

```
FReply SConcertClientSessionBrowser::OnShutdownServerButtonClicked()
```

[Разбор связанной реализации](symbols-0140.md#sym-139566)

<a id="sym-139593"></a>

## SConcertClientSessionBrowser::OnAutoJoinButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 95 · prototype

```
FReply SConcertClientSessionBrowser::OnAutoJoinButtonClicked()
```

[Разбор связанной реализации](symbols-0140.md#sym-139567)

<a id="sym-139594"></a>

## SConcertClientSessionBrowser::OnCancelAutoJoinButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 96 · prototype

```
FReply SConcertClientSessionBrowser::OnCancelAutoJoinButtonClicked()
```

[Разбор связанной реализации](symbols-0140.md#sym-139568)

<a id="sym-139595"></a>

## SConcertClientSessionBrowser::OnJoinButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 99 · prototype

```
FReply SConcertClientSessionBrowser::OnJoinButtonClicked()
```

[Разбор связанной реализации](symbols-0140.md#sym-139569)

Комментарий исходника

```
SConcertSessionBrowser extensions
```

<a id="sym-139596"></a>

## SConcertClientSessionBrowser::RequestJoinSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 100 · prototype

```
void SConcertClientSessionBrowser::RequestJoinSession(const TSharedPtr<FConcertSessionTreeItem> & ActiveItem)
```

[Разбор связанной реализации](symbols-0140.md#sym-139570)

<a id="sym-139597"></a>

## SConcertClientSessionBrowser::OnSessionSelectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 103 · prototype

```
void SConcertClientSessionBrowser::OnSessionSelectionChanged(const TSharedPtr<FConcertSessionTreeItem> & SessionItem)
```

[Разбор связанной реализации](symbols-0140.md#sym-139555)

Комментарий исходника

```
Manipulates the sessions view (the array and the UI).
```

<a id="sym-139598"></a>

## SConcertClientSessionBrowser::OnSessionDoubleClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 104 · prototype

```
void SConcertClientSessionBrowser::OnSessionDoubleClicked(const TSharedPtr<FConcertSessionTreeItem> & SessionItem)
```

[Разбор связанной реализации](symbols-0140.md#sym-139556)

<a id="sym-139599"></a>

## SConcertClientSessionBrowser::ConfirmDeleteSessionWithDialog

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 105 · prototype

```
bool SConcertClientSessionBrowser::ConfirmDeleteSessionWithDialog(const TArray<TSharedPtr<FConcertSessionTreeItem>> & SessionItems) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139557)

<a id="sym-139600"></a>

## SConcertClientSessionBrowser::ScheduleDiscoveryTaskIfPossible

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 108 · prototype

```
void SConcertClientSessionBrowser::ScheduleDiscoveryTaskIfPossible(bool bForceTaskStart)
```

[Разбор связанной реализации](symbols-0140.md#sym-139533)

Комментарий исходника

```
Update server/session/clients lists.
```

<a id="sym-139601"></a>

## SConcertClientSessionBrowser::TickDiscovery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 109 · prototype

```
EActiveTimerReturnType SConcertClientSessionBrowser::TickDiscovery(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0140.md#sym-139535)

<a id="sym-139602"></a>

## SConcertClientSessionBrowser::UpdateDiscovery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 110 · prototype

```
void SConcertClientSessionBrowser::UpdateDiscovery()
```

[Разбор связанной реализации](symbols-0140.md#sym-139536)

<a id="sym-139603"></a>

## SConcertClientSessionBrowser::RefreshClientList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertClientSessionBrowser.h, строка 111 · prototype

```
void SConcertClientSessionBrowser::RefreshClientList(const TArray<FConcertSessionClientInfo> & LastestClientList)
```

[Разбор связанной реализации](symbols-0140.md#sym-139537)

<a id="sym-139604"></a>

## SConcertDiscovery::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertDiscovery.cpp, строка 13 · function

```
void SConcertDiscovery::Construct(const FArguments & InArgs)
```

AST · строки 13–72

```
15 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SCircularThrobber) .Visibility(InArgs._ThrobberVisibility) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock).Text(InArgs._Text).Justification(ETextJustify::Center) ] +SVerticalBox::Slot() .Padding(0, 4, 0, 0) .AutoHeight() .HAlign(HAlign_Center) [ SNew(SButton) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(InArgs._ButtonStyle) .Visibility(InArgs._ButtonVisibility) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled(InArgs._IsButtonEnabled) .OnClicked(InArgs._OnButtonClicked) .ToolTipText(InArgs._ButtonToolTip) .ContentPadding(FMargin(8, 4)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 3, 0) [ SNew(SImage).Image(InArgs._ButtonIcon) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(STextBlock).Text(InArgs._ButtonText) ] ] ] ] ]
```

<a id="sym-139605"></a>

## SConcertDiscovery::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertDiscovery.h, строка 17 · function

```
SConcertDiscovery::SLATE_BEGIN_ARGS(SConcertDiscovery)
```

AST · строки 17–27

```
18 Инициализирует — : _Text() , _ThrobberVisibility(EVisibility::Visible) , _ButtonVisibility(EVisibility::Visible) , _IsButtonEnabled(true) , _ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("FlatButton")) , _ButtonIcon() , _ButtonText() , _ButtonToolTip() , _OnButtonClicked()
27 Пустое тело функции.
```

<a id="sym-139606"></a>

## SConcertDiscovery::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertDiscovery.h, строка 28 · prototype

```
SConcertDiscovery::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-139607"></a>

## SConcertDiscovery::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertDiscovery.h, строка 39 · prototype

```
void SConcertDiscovery::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0140.md#sym-139604)

<a id="sym-139608"></a>

## SConcertNoAvailability::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertNoAvailability.cpp, строка 8 · function

```
void SConcertNoAvailability::Construct(const FArguments & InArgs)
```

AST · строки 8–18

```
10 Операция — ChildSlot [ // Reuse this panel, but only show the message. SNew(SConcertDiscovery) .Text(InArgs._Text) .ThrobberVisibility(EVisibility::Collapsed) .ButtonVisibility(EVisibility::Collapsed) ]
```

<a id="sym-139609"></a>

## SConcertNoAvailability::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertNoAvailability.h, строка 13 · function

```
SConcertNoAvailability::SLATE_BEGIN_ARGS(SConcertNoAvailability)
```

AST · строки 13–13

```
13 Инициализирует — : _Text()
13 Пустое тело функции.
```

<a id="sym-139610"></a>

## SConcertNoAvailability::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/Disconnected/SConcertNoAvailability.h, строка 14 · prototype

```
SConcertNoAvailability::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-139611"></a>

## SConcertBrowser::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.cpp, строка 21 · function

```
void SConcertBrowser::Construct(const FArguments & InArgs,TSharedRef<IConcertSyncClient> InSyncClient,TSharedRef<UE::MultiUserClient::Replication::FMultiUserReplicationManager> InReplicationManager,TSharedPtr<UE::FileSandboxUI::IExternalSandboxActiveViewModel> InExternalSandboxViewModel)
```

AST · строки 21–56

```
28 Если (!MultiUserClientUtils::HasServerCompatibleCommunicationPluginEnabled())
31   Вызывает MultiUserClientUtils::LogNoCompatibleCommunicationPluginEnabled()
34   Вызывает ChildSlot.AttachWidget(SNew(SConcertNoAvailability) .Text(MultiUserClientUtils::GetNoCompatibleCommunicationPluginEnabledText()))
37   Завершает вызов без значения
40 Записывает в WeakConcertSyncClient значение InSyncClient
41 Записывает в WeakReplicationManager значение InReplicationManager
42 Записывает в ExternalSandboxViewModel значение InExternalSandboxViewModel
44 Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = WeakConcertSyncClient.Pin())
46   Записывает в SearchedText значение MakeShared<FText>()
48   Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
49   Вызывает check(ConcertClient->IsConfigured())
51   Вызывает ConcertClient->OnSessionConnectionChanged().AddSP(this, &SConcertBrowser::HandleSessionConnectionChanged)
54   Вызывает AttachChildWidget(ConcertClient->GetSessionConnectionStatus())
```

<a id="sym-139612"></a>

## SConcertBrowser::HandleSessionConnectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.cpp, строка 58 · function

```
void SConcertBrowser::HandleSessionConnectionChanged(IConcertClientSession & InSession,EConcertConnectionStatus ConnectionStatus)
```

Передаёт управление AttachChildWidget с аргументами ConnectionStatus. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает AttachChildWidget(ConnectionStatus)
```

<a id="sym-139613"></a>

## SConcertBrowser::AttachChildWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.cpp, строка 63 · function

```
void SConcertBrowser::AttachChildWidget(EConcertConnectionStatus ConnectionStatus)
```

AST · строки 63–80

```
65 Если (const TSharedPtr<IConcertSyncClient> ConcertSyncClient = WeakConcertSyncClient.Pin() ; ensure(ConcertSyncClient))
68   Вызывает ActiveSessionWidget.Reset()
69   Вызывает SessionBrowser.Reset()
71   Если (ConnectionStatus == EConcertConnectionStatus::Connected)
73     Вызывает AttachActiveWidget(ConcertSyncClient.ToSharedRef())
75   Иначе
75     Если (ConnectionStatus == EConcertConnectionStatus::Disconnected)
77       Вызывает AttachBrowserWidget(ConcertSyncClient.ToSharedRef())
```

<a id="sym-139614"></a>

## SConcertBrowser::AttachActiveWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.cpp, строка 82 · function

```
void SConcertBrowser::AttachActiveWidget(const TSharedRef<IConcertSyncClient> & ConcertSyncClient)
```

AST · строки 82–94

```
84 Если (const TSharedPtr<UE::MultiUserClient::Replication::FMultiUserReplicationManager> ReplicationManager = WeakReplicationManager.Pin() ; ensure(ReplicationManager))
87   Вызывает ChildSlot.AttachWidget( SAssignNew(ActiveSessionWidget, UE::MultiUserClient::SActiveSessionRoot, ConcertSyncClient, ReplicationManager.ToSharedRef() ) )
```

<a id="sym-139615"></a>

## SConcertBrowser::AttachBrowserWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.cpp, строка 96 · function

```
void SConcertBrowser::AttachBrowserWidget(const TSharedRef<IConcertSyncClient> & InConcertSyncClient)
```

AST · строки 96–123

```
98 Объявляет — const TSharedRef<SConcertClientSessionBrowser> Browser = SAssignNew(SessionBrowser, SConcertClientSessionBrowser, InConcertSyncClient->GetConcertClient(), SearchedText );
103 Объявляет — const TSharedPtr<UE::FileSandboxUI::IExternalSandboxActiveViewModel> ViewModelPin = ExternalSandboxViewModel.Pin();
104 Если (!ViewModelPin)
106   Вызывает ChildSlot.AttachWidget(Browser)
107   Завершает вызов без значения
110 Объявляет — const TSharedRef<SWidget> Overlay = SNew(SOverlay) +SOverlay::Slot() .ZOrder(0) [ Browser ] +SOverlay::Slot() .ZOrder(0) [ UE::FileSandboxUI::MakeExternalSandboxActiveOverlay(ViewModelPin.ToSharedRef()) ];
122 Вызывает ChildSlot.AttachWidget(Overlay)
```

<a id="sym-139616"></a>

## SConcertBrowser::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.h, строка 28 · function

```
SConcertBrowser::SLATE_BEGIN_ARGS(SConcertBrowser)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-139617"></a>

## SConcertBrowser::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.h, строка 29 · prototype

```
SConcertBrowser::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-139618"></a>

## SConcertBrowser::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.h, строка 38 · prototype

```
void SConcertBrowser::Construct(const FArguments & InArgs,TSharedRef<IConcertSyncClient> InSyncClient,TSharedRef<UE::MultiUserClient::Replication::FMultiUserReplicationManager> InReplicationManager,TSharedPtr<UE::FileSandboxUI::IExternalSandboxActiveViewModel> InExternalSandboxViewModel)
```

[Разбор связанной реализации](symbols-0140.md#sym-139611)

Комментарий исходника

```
Constructs the Browser.

@param InArgs The Slate argument list.
@param InSyncClient The sync client.
@param InReplicationManager Used to create replication UI when in an active session
```

<a id="sym-139619"></a>

## SConcertBrowser::GetActiveSessionWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.h, строка 44 · function

```
const TWeakPtr<UE::MultiUserClient::SActiveSessionRoot> & SConcertBrowser::GetActiveSessionWidget() const
```

Границы Ctags · строки 44–44

```
44 Возвращает ActiveSessionWidget
```

<a id="sym-139620"></a>

## SConcertBrowser::GetSessionBrowser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.h, строка 45 · function

```
const TWeakPtr<SConcertClientSessionBrowser> & SConcertBrowser::GetSessionBrowser() const
```

Границы Ctags · строки 45–45

```
45 Возвращает SessionBrowser
```

<a id="sym-139621"></a>

## SConcertBrowser::HandleSessionConnectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.h, строка 65 · prototype

```
void SConcertBrowser::HandleSessionConnectionChanged(IConcertClientSession & InSession,EConcertConnectionStatus ConnectionStatus)
```

[Разбор связанной реализации](symbols-0140.md#sym-139612)

Комментарий исходника

```
Invoked when the session connection state is changed.
```

<a id="sym-139622"></a>

## SConcertBrowser::AttachChildWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.h, строка 68 · prototype

```
void SConcertBrowser::AttachChildWidget(EConcertConnectionStatus ConnectionStatus)
```

[Разбор связанной реализации](symbols-0140.md#sym-139613)

Комментарий исходника

```
Attaches the child widgets according to the connection status.
```

<a id="sym-139623"></a>

## SConcertBrowser::AttachActiveWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.h, строка 69 · prototype

```
void SConcertBrowser::AttachActiveWidget(const TSharedRef<IConcertSyncClient> & InConcertSyncClient)
```

[Разбор связанной реализации](symbols-0140.md#sym-139614)

<a id="sym-139624"></a>

## SConcertBrowser::AttachBrowserWidget

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertBrowser.h, строка 70 · prototype

```
void SConcertBrowser::AttachBrowserWidget(const TSharedRef<IConcertSyncClient> & InConcertSyncClient)
```

[Разбор связанной реализации](symbols-0140.md#sym-139615)

<a id="sym-139625"></a>

## SConcertSandboxPersistListRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 37 · function

```
SConcertSandboxPersistListRow::SLATE_BEGIN_ARGS(SConcertSandboxPersistListRow)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-139626"></a>

## SConcertSandboxPersistListRow::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 39 · function

```
SConcertSandboxPersistListRow::SLATE_ARGUMENT(TSharedPtr<FConcertPersistItem>,Item)
```

Границы Ctags · строки 39–47

```
45 Записывает в Item значение InArgs._Item
46 Вызывает SMultiColumnTableRow<TSharedPtr<FConcertPersistItem>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-139627"></a>

## SConcertSandboxPersistListRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 50 · function

```
TSharedRef<SWidget> SConcertSandboxPersistListRow::GenerateWidgetForColumn(const FName & ColumnID)
```

AST · строки 50–89

```
52 Объявляет — const FMargin RowPadding(3, 0, 0, 0);
53 Объявляет — TSharedPtr<SWidget> ItemContentWidget;
54 Если (ColumnID == SConcertSandboxPersistWidgetDefs::ColumnID_CheckBoxLabel)
56   Записывает в ItemContentWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(RowPadding) [ SNew(SCheckBox) .IsChecked(Item.Get(), &FConcertPersistItem::GetCheckBoxState) .OnCheckStateChanged(Item.Get(), &FConcertPersistItem::SetCheckBoxState) ]
65 Иначе
65   Если (ColumnID == SConcertSandboxPersistWidgetDefs::ColumnID_IconLabel)
67     Записывает в ItemContentWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Item->GetIcon().GetIcon()) .ToolTipText(Item->GetIconTooltip()) ]
77   Иначе
77     Если (ColumnID == SConcertSandboxPersistWidgetDefs::ColumnID_FileLabel)
79       Записывает в ItemContentWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(RowPadding) [ SNew(STextBlock) .Text(Item->GetDisplayName()) ]
88 Возвращает ItemContentWidget.ToSharedRef()
```

<a id="sym-139628"></a>

## SConcertSandboxPersistWidget::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 96 · function

```
void SConcertSandboxPersistWidget::Construct(const FArguments & InArgs)
```

AST · строки 96–255

```
98 Записывает в bDialogConfirmed значение false
99 Записывает в ParentWindow значение InArgs._ParentWindow
100 Записывает в ListViewItems значение InArgs._Items
102 Записывает в SortByColumn значение SConcertSandboxPersistWidgetDefs::ColumnID_FileLabel
103 Записывает в SortMode значение EColumnSortMode::Ascending
105 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(5) [ SAssignNew(SubmitDescriptionExpandable, SExpandableArea) .InitiallyCollapsed(true) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("ChangeListDesc", "Changelist Description")) ] .BodyContent() [ SNew(SBox) .MinDesiredHeight(120) .WidthOverride(520) [ SAssignNew(SubmitDescriptionTextCtrl, SMultiLineEditableTextBox ) .SelectAllTextWhenFocused(true) .AutoWrapText(true) .IsReadOnly(this, &SConcertSandboxPersistWidget::IsSubmitDescriptionReadOnly) ] ] ] +SVerticalBox::Slot() .Padding(FMargin(5, 0)) [ SNew(SBorder) [ SAssignNew(ListView, SListView<TSharedPtr<FConcertPersistItem>>) .ListItemsSource(&ListViewItems) .OnGenerateRow(this, &SConcertSandboxPersistWidget::OnGenerateRowForList) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SConcertSandboxPersistWidgetDefs::ColumnID_CheckBoxLabel) .FixedWidth(SConcertSandboxPersistWidgetDefs::CheckBoxColumnWidth) [ SNew(SCheckBox) .IsChecked(this, &SConcertSandboxPersistWidget::GetToggleSelectedState) .OnCheckStateChanged(this, &SConcertSandboxPersistWidget::OnToggleSelectedCheckBox) ] + SHeaderRow::Column(SConcertSandboxPersistWidgetDefs::ColumnID_IconLabel) .SortMode(this, &SConcertSandboxPersistWidget::GetColumnSortMode, SConcertSandboxPersistWidgetDefs::ColumnID_IconLabel) .OnSort(this, &SConcertSandboxPersistWidget::OnColumnSortModeChanged) .FixedWidth(SConcertSandboxPersistWidgetDefs::CheckBoxColumnWidth) [ SNew(SSpacer) ] + SHeaderRow::Column(SConcertSandboxPersistWidgetDefs::ColumnID_FileLabel) .DefaultLabel(LOCTEXT("FileColumnLabel", "File")) .SortMode(this, &SConcertSandboxPersistWidget::GetColumnSortMode, SConcertSandboxPersistWidgetDefs::ColumnID_FileLabel) .OnSort(this, &SConcertSandboxPersistWidget::OnColumnSortModeChanged) .FillWidth(7.0f) ) .SelectionMode(ESelectionMode::None) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(5, 5, 5, 0)) [ SNew( SBorder) .Visibility(this, &SConcertSandboxPersistWidget::IsWarningPanelVisible) .Padding(5) [ SNew( SErrorText ) .ErrorText(LOCTEXT("ChangeListDescWarning", "Changelist description is required to submit") ) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(5) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(0.0f, 0.0f, 16.0f, 0.0f) [ SNew(SCheckBox) .OnCheckStateChanged( this, &SConcertSandboxPersistWidget::OnCheckStateChanged_SubmitToSourceControl) .IsChecked( this, &SConcertSandboxPersistWidget::GetSubmitToSourceControl) .IsEnabled( this, &SConcertSandboxPersistWidget::CanSubmitToSourceControl) [ SNew(STextBlock) .Text(LOCTEXT("SubmitToSourceControl", "Submit to Revision Control")) ] ] + SWrapBox::Slot() .Padding(0.0f, 0.0f, 16.0f, 0.0f) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SConcertSandboxPersistWidget::OnCheckStateChanged_KeepCheckedOut) .IsChecked(this, &SConcertSandboxPersistWidget::GetKeepCheckedOut) .IsEnabled(this, &SConcertSandboxPersistWidget::CanCheckOut) [ SNew(STextBlock) .Text(LOCTEXT("KeepFilesCheckedOut", "Keep Files Checked Out")) ] ] + SWrapBox::Slot() .Padding(0.0f, 0.0f, 16.0f, 0.0f) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SConcertSandboxPersistWidget::OnCheckStateChanged_MakeWritable) .IsChecked(this, &SConcertSandboxPersistWidget::GetMakeWritable) .ToolTipText(LOCTEXT("WarningMakeWritable", "Warning this may prevent accurate check-ins with revision control.")) .IsEnabled_Lambda([this]() { return !CanCheckOut();} ) [ SNew(STextBlock) .Text(LOCTEXT("MakeFilesWritable", "Make Files Writable")) ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(0.0f,0.0f,0.0f,5.0f) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .IsEnabled(this, &SConcertSandboxPersistWidget::IsOKEnabled) .Text(this, &SConcertSandboxPersistWidget::GetOKButtonText ) .OnClicked(this, &SConcertSandboxPersistWidget::OKClicked) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text( LOCTEXT("CancelButton", "Cancel") ) .OnClicked(this, &SConcertSandboxPersistWidget::CancelClicked) ] ] ] ]
```

<a id="sym-139629"></a>

## SConcertSandboxPersistWidget::Construct::__anon625502350102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 218 · function

```
SConcertSandboxPersistWidget::Construct::__anon625502350102()
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — [this]
218 Возвращает !CanCheckOut()
```

<a id="sym-139630"></a>

## SConcertSandboxPersistWidget::OnKeyDown

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 257 · function

```
FReply SConcertSandboxPersistWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 257–266

```
260 Если (InKeyEvent.GetKey() == EKeys::Escape)
262   Возвращает CancelClicked()
265 Возвращает FReply::Unhandled()
```

<a id="sym-139631"></a>

## SConcertSandboxPersistWidget::GetPersistCommand

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 268 · function

```
FConcertPersistCommand SConcertSandboxPersistWidget::GetPersistCommand() const
```

AST · строки 268–286

```
270 Объявляет — FConcertPersistCommand Cmd;
271 Записывает в Cmd.bShouldMakeFilesWritable значение GetMakeWritable() == ECheckBoxState::Checked
272 Записывает в Cmd.bShouldSubmit значение !IsSubmitDescriptionReadOnly()
273 Записывает в Cmd.ChangelistDescription значение SubmitDescriptionTextCtrl->GetText()
274 Вызывает Cmd.PackagesToPersist.Reserve(ListViewItems.Num())
275 Вызывает Cmd.FilesToPersist.Reserve(ListViewItems.Num())
277 Перебор — for (const TSharedPtr<FConcertPersistItem>& Item : ListViewItems)
279   Если (Item->GetCheckBoxState() == ECheckBoxState::Checked)
281     Вызывает Cmd.PackagesToPersist.Add(Item->GetPackageName())
282     Вызывает Cmd.FilesToPersist.Add(Item->GetFilename())
285 Возвращает Cmd
```

<a id="sym-139632"></a>

## SConcertSandboxPersistWidget::OnGenerateRowForList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 288 · function

```
TSharedRef<ITableRow> SConcertSandboxPersistWidget::OnGenerateRowForList(TSharedPtr<FConcertPersistItem> PersistItemData,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 288–295

```
290 Объявляет — TSharedRef<ITableRow> Row = SNew(SConcertSandboxPersistListRow, OwnerTable) .Item(PersistItemData) .IsEnabled(PersistItemData->IsEnabled());
294 Возвращает Row
```

<a id="sym-139633"></a>

## SConcertSandboxPersistWidget::GetToggleSelectedState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 297 · function

```
ECheckBoxState SConcertSandboxPersistWidget::GetToggleSelectedState() const
```

AST · строки 297–315

```
300 Объявляет — ECheckBoxState PendingState = ECheckBoxState::Checked;
303 Перебор — for (const auto& Item : ListViewItems)
305   Если (Item->GetCheckBoxState() == ECheckBoxState::Unchecked)
309     Записывает в PendingState значение ECheckBoxState::Unchecked
310     Выходит из ближайшего цикла или switch — break;
314 Возвращает PendingState
```

<a id="sym-139634"></a>

## SConcertSandboxPersistWidget::OnToggleSelectedCheckBox

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 317 · function

```
void SConcertSandboxPersistWidget::OnToggleSelectedCheckBox(ECheckBoxState InNewState)
```

AST · строки 317–325

```
319 Перебор — for (const auto& Item : ListViewItems)
321   Вызывает Item->SetCheckBoxState(InNewState)
324 Вызывает ListView->RequestListRefresh()
```

<a id="sym-139635"></a>

## SConcertSandboxPersistWidget::OKClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 327 · function

```
FReply SConcertSandboxPersistWidget::OKClicked()
```

AST · строки 327–337

```
329 Записывает в bDialogConfirmed значение true
330 Объявляет — auto ParentWindowPin = ParentWindow.Pin();
331 Если (ParentWindowPin.IsValid())
333   Вызывает ParentWindowPin->RequestDestroyWindow()
336 Возвращает FReply::Handled()
```

<a id="sym-139636"></a>

## SConcertSandboxPersistWidget::CancelClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 339 · function

```
FReply SConcertSandboxPersistWidget::CancelClicked()
```

AST · строки 339–349

```
341 Записывает в bDialogConfirmed значение false
342 Объявляет — auto ParentWindowPin = ParentWindow.Pin();
343 Если (ParentWindowPin.IsValid())
345   Вызывает ParentWindowPin->RequestDestroyWindow()
348 Возвращает FReply::Handled()
```

<a id="sym-139637"></a>

## SConcertSandboxPersistWidget::IsOKEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 351 · function

```
bool SConcertSandboxPersistWidget::IsOKEnabled() const
```

AST · строки 351–354

```
353 Возвращает IsSubmitDescriptionReadOnly() || !SubmitDescriptionTextCtrl->GetText().IsEmpty()
```

<a id="sym-139638"></a>

## SConcertSandboxPersistWidget::GetOKButtonText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 356 · function

```
FText SConcertSandboxPersistWidget::GetOKButtonText() const
```

AST · строки 356–359

```
358 Возвращает IsSubmitDescriptionReadOnly() ? LOCTEXT("OKButtonPersist", "Persist") : LOCTEXT("OKButtonSubmit", "Submit")
```

<a id="sym-139639"></a>

## SConcertSandboxPersistWidget::IsWarningPanelVisible

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 361 · function

```
EVisibility SConcertSandboxPersistWidget::IsWarningPanelVisible() const
```

AST · строки 361–364

```
363 Возвращает IsOKEnabled() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-139640"></a>

## SConcertSandboxPersistWidget::IsSubmitDescriptionReadOnly

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 366 · function

```
bool SConcertSandboxPersistWidget::IsSubmitDescriptionReadOnly() const
```

AST · строки 366–369

```
368 Возвращает GetSubmitToSourceControl() != ECheckBoxState::Checked
```

<a id="sym-139641"></a>

## SConcertSandboxPersistWidget::OnCheckStateChanged_SubmitToSourceControl

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 371 · function

```
void SConcertSandboxPersistWidget::OnCheckStateChanged_SubmitToSourceControl(ECheckBoxState InState)
```

AST · строки 371–375

```
373 Записывает в SubmitToSourceControl значение InState
374 Вызывает SubmitDescriptionExpandable->SetExpanded_Animated(SubmitToSourceControl == ECheckBoxState::Checked)
```

<a id="sym-139642"></a>

## SConcertSandboxPersistWidget::GetSubmitToSourceControl

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 377 · function

```
ECheckBoxState SConcertSandboxPersistWidget::GetSubmitToSourceControl() const
```

AST · строки 377–380

```
379 Возвращает SubmitToSourceControl
```

<a id="sym-139643"></a>

## SConcertSandboxPersistWidget::CanSubmitToSourceControl

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 382 · function

```
bool SConcertSandboxPersistWidget::CanSubmitToSourceControl() const
```

AST · строки 382–385

```
384 Возвращает ISourceControlModule::Get().GetProvider().IsEnabled()
```

<a id="sym-139644"></a>

## SConcertSandboxPersistWidget::OnCheckStateChanged_MakeWritable

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 387 · function

```
void SConcertSandboxPersistWidget::OnCheckStateChanged_MakeWritable(ECheckBoxState InState)
```

Выполняет присваивание MakeWritable из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 387–390

```
389 Записывает в MakeWritable значение InState
```

<a id="sym-139645"></a>

## SConcertSandboxPersistWidget::GetMakeWritable

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 392 · function

```
ECheckBoxState SConcertSandboxPersistWidget::GetMakeWritable() const
```

AST · строки 392–395

```
394 Возвращает MakeWritable
```

<a id="sym-139646"></a>

## SConcertSandboxPersistWidget::OnCheckStateChanged_KeepCheckedOut

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 397 · function

```
void SConcertSandboxPersistWidget::OnCheckStateChanged_KeepCheckedOut(ECheckBoxState InState)
```

Выполняет присваивание KeepFilesCheckedOut из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 397–400

```
399 Записывает в KeepFilesCheckedOut значение InState
```

<a id="sym-139647"></a>

## SConcertSandboxPersistWidget::GetKeepCheckedOut

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 402 · function

```
ECheckBoxState SConcertSandboxPersistWidget::GetKeepCheckedOut() const
```

AST · строки 402–405

```
404 Возвращает KeepFilesCheckedOut
```

<a id="sym-139648"></a>

## SConcertSandboxPersistWidget::CanCheckOut

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 407 · function

```
bool SConcertSandboxPersistWidget::CanCheckOut() const
```

AST · строки 407–410

```
409 Возвращает GetSubmitToSourceControl() == ECheckBoxState::Checked && ISourceControlModule::Get().GetProvider().UsesCheckout()
```

<a id="sym-139649"></a>

## SConcertSandboxPersistWidget::GetColumnSortMode

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 412 · function

```
EColumnSortMode::Type SConcertSandboxPersistWidget::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 412–420

```
414 Если (SortByColumn != ColumnId)
416   Возвращает EColumnSortMode::None
419 Возвращает SortMode
```

<a id="sym-139650"></a>

## SConcertSandboxPersistWidget::OnColumnSortModeChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 422 · function

```
void SConcertSandboxPersistWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 422–427

```
424 Записывает в SortByColumn значение ColumnId
425 Записывает в SortMode значение InSortMode
426 Вызывает RequestSort()
```

<a id="sym-139651"></a>

## SConcertSandboxPersistWidget::RequestSort

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 429 · function

```
void SConcertSandboxPersistWidget::RequestSort()
```

AST · строки 429–434

```
432 Вызывает SortTree()
433 Вызывает ListView->RequestListRefresh()
```

<a id="sym-139652"></a>

## SConcertSandboxPersistWidget::SortTree

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 436 · function

```
void SConcertSandboxPersistWidget::SortTree()
```

AST · строки 436–464

```
438 Если (SortByColumn == SConcertSandboxPersistWidgetDefs::ColumnID_FileLabel)
440   Если (SortMode == EColumnSortMode::Ascending)
442     Вызывает ListViewItems.Sort([](const TSharedPtr<FConcertPersistItem>& A, const TSharedPtr<FConcertPersistItem>& B) { return A->GetDisplayName().ToString() < B->GetDisplayName().ToString(); })
445   Иначе
445     Если (SortMode == EColumnSortMode::Descending)
447       Вызывает ListViewItems.Sort([](const TSharedPtr<FConcertPersistItem>& A, const TSharedPtr<FConcertPersistItem>& B) { return A->GetDisplayName().ToString() >= B->GetDisplayName().ToString(); })
451 Иначе
451   Если (SortByColumn == SConcertSandboxPersistWidgetDefs::ColumnID_IconLabel)
453     Если (SortMode == EColumnSortMode::Ascending)
455       Вызывает ListViewItems.Sort([](const TSharedPtr<FConcertPersistItem>& A, const TSharedPtr<FConcertPersistItem>& B) { return A->GetIconName().ToString() < B->GetIconName().ToString(); })
458     Иначе
458       Если (SortMode == EColumnSortMode::Descending)
460         Вызывает ListViewItems.Sort([](const TSharedPtr<FConcertPersistItem>& A, const TSharedPtr<FConcertPersistItem>& B) { return A->GetIconName().ToString() >= B->GetIconName().ToString(); })
```

<a id="sym-139653"></a>

## SConcertSandboxPersistWidget::SortTree::__anon625502350202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 442 · function

```
SConcertSandboxPersistWidget::SortTree::__anon625502350202(const TSharedPtr<FConcertPersistItem>& A, const TSharedPtr<FConcertPersistItem>& B)
```

Лямбда AST · строки 442–443

```
442 Захват лямбды — []
443 Возвращает A->GetDisplayName().ToString() < B->GetDisplayName().ToString()
```

<a id="sym-139654"></a>

## SConcertSandboxPersistWidget::SortTree::__anon625502350302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 447 · function

```
SConcertSandboxPersistWidget::SortTree::__anon625502350302(const TSharedPtr<FConcertPersistItem>& A, const TSharedPtr<FConcertPersistItem>& B)
```

Лямбда AST · строки 447–448

```
447 Захват лямбды — []
448 Возвращает A->GetDisplayName().ToString() >= B->GetDisplayName().ToString()
```

<a id="sym-139655"></a>

## SConcertSandboxPersistWidget::SortTree::__anon625502350402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 455 · function

```
SConcertSandboxPersistWidget::SortTree::__anon625502350402(const TSharedPtr<FConcertPersistItem>& A, const TSharedPtr<FConcertPersistItem>& B)
```

Лямбда AST · строки 455–456

```
455 Захват лямбды — []
456 Возвращает A->GetIconName().ToString() < B->GetIconName().ToString()
```

<a id="sym-139656"></a>

## SConcertSandboxPersistWidget::SortTree::__anon625502350502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.cpp, строка 460 · function

```
SConcertSandboxPersistWidget::SortTree::__anon625502350502(const TSharedPtr<FConcertPersistItem>& A, const TSharedPtr<FConcertPersistItem>& B)
```

Лямбда AST · строки 460–461

```
460 Захват лямбды — []
461 Возвращает A->GetIconName().ToString() >= B->GetIconName().ToString()
```

<a id="sym-139657"></a>

## FConcertPersistItem::FConcertPersistItem

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 34 · function

```
FConcertPersistItem::FConcertPersistItem(FName InPackageName,const FSourceControlStateRef & InItem)
```

AST · строки 34–40

```
35 Инициализирует — : Item(InItem) , PackageName(MoveTemp(InPackageName))
38 Записывает в CheckBoxState значение ECheckBoxState::Checked
39 Записывает в DisplayName значение FText::FromString(Item->GetFilename())
```

<a id="sym-139658"></a>

## FConcertPersistItem::GetPackageName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 43 · function

```
FName FConcertPersistItem::GetPackageName() const
```

AST · строки 43–43

```
43 Возвращает PackageName
```

<a id="sym-139659"></a>

## FConcertPersistItem::GetFilename

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 46 · function

```
FString FConcertPersistItem::GetFilename() const
```

Возвращает результат Item->GetFilename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает Item->GetFilename()
```

<a id="sym-139660"></a>

## FConcertPersistItem::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 49 · function

```
FText FConcertPersistItem::GetDisplayName() const
```

AST · строки 49–49

```
49 Возвращает DisplayName
```

<a id="sym-139661"></a>

## FConcertPersistItem::GetIconName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 52 · function

```
FName FConcertPersistItem::GetIconName() const
```

AST · строки 52–52

```
52 Возвращает Item->GetIcon().GetStyleName()
```

<a id="sym-139662"></a>

## FConcertPersistItem::GetIcon

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 55 · function

```
FSlateIcon FConcertPersistItem::GetIcon() const
```

Возвращает результат Item->GetIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает Item->GetIcon()
```

<a id="sym-139663"></a>

## FConcertPersistItem::GetIconTooltip

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 58 · function

```
FText FConcertPersistItem::GetIconTooltip() const
```

Возвращает результат Item->GetDisplayTooltip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает Item->GetDisplayTooltip()
```

<a id="sym-139664"></a>

## FConcertPersistItem::GetCheckBoxState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 61 · function

```
ECheckBoxState FConcertPersistItem::GetCheckBoxState() const
```

AST · строки 61–61

```
61 Возвращает CheckBoxState
```

<a id="sym-139665"></a>

## FConcertPersistItem::SetCheckBoxState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 64 · function

```
void FConcertPersistItem::SetCheckBoxState(ECheckBoxState NewState)
```

Выполняет присваивание CheckBoxState из NewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в CheckBoxState значение NewState
```

<a id="sym-139666"></a>

## FConcertPersistItem::IsEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 67 · function

```
bool FConcertPersistItem::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-139667"></a>

## SConcertSandboxPersistWidget::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 88 · function

```
SConcertSandboxPersistWidget::SLATE_BEGIN_ARGS(SConcertSandboxPersistWidget)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-139668"></a>

## SConcertSandboxPersistWidget::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 90 · prototype

```
SConcertSandboxPersistWidget::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The parent window this widget is hosted in.
```

<a id="sym-139669"></a>

## SConcertSandboxPersistWidget::OnKeyDown

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 98 · prototype

```
FReply SConcertSandboxPersistWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0140.md#sym-139630)

Комментарий исходника

```
Used to intercept Escape key press, and interpret it as cancel
```

<a id="sym-139670"></a>

## SConcertSandboxPersistWidget::IsDialogConfirmed

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 101 · function

```
bool SConcertSandboxPersistWidget::IsDialogConfirmed() const
```

AST · строки 101–101

```
101 Возвращает bDialogConfirmed
```

<a id="sym-139671"></a>

## SConcertSandboxPersistWidget::GetPersistCommand

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 104 · prototype

```
FConcertPersistCommand SConcertSandboxPersistWidget::GetPersistCommand() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139631)

Комментарий исходника

```
Get the Persist command from the dialog result.
```

<a id="sym-139672"></a>

## SConcertSandboxPersistWidget::OnGenerateRowForList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 108 · prototype

```
TSharedRef<ITableRow> SConcertSandboxPersistWidget::OnGenerateRowForList(TSharedPtr<FConcertPersistItem> PersistItemData,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0140.md#sym-139632)

Комментарий исходника

```
Called by SListView to get a widget corresponding to the supplied item
```

<a id="sym-139673"></a>

## SConcertSandboxPersistWidget::GetToggleSelectedState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 114 · prototype

```
ECheckBoxState SConcertSandboxPersistWidget::GetToggleSelectedState() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139633)

Комментарий исходника

```
@return the desired toggle state for the ToggleSelectedCheckBox.
Returns Unchecked, unless all of the selected items are Checked.
```

<a id="sym-139674"></a>

## SConcertSandboxPersistWidget::OnToggleSelectedCheckBox

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 120 · prototype

```
void SConcertSandboxPersistWidget::OnToggleSelectedCheckBox(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0140.md#sym-139634)

Комментарий исходника

```
Toggles the highlighted items.
If no items are explicitly highlighted, toggles all items in the list.
```

<a id="sym-139675"></a>

## SConcertSandboxPersistWidget::OKClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 123 · prototype

```
FReply SConcertSandboxPersistWidget::OKClicked()
```

[Разбор связанной реализации](symbols-0140.md#sym-139635)

Комментарий исходника

```
Called when the settings of the dialog are to be accepted
```

<a id="sym-139676"></a>

## SConcertSandboxPersistWidget::CancelClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 126 · prototype

```
FReply SConcertSandboxPersistWidget::CancelClicked()
```

[Разбор связанной реализации](symbols-0140.md#sym-139636)

Комментарий исходника

```
Called when the settings of the dialog are to be ignored
```

<a id="sym-139677"></a>

## SConcertSandboxPersistWidget::IsOKEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 129 · prototype

```
bool SConcertSandboxPersistWidget::IsOKEnabled() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139637)

Комментарий исходника

```
Called to check if the OK button is enabled or not.
```

<a id="sym-139678"></a>

## SConcertSandboxPersistWidget::GetOKButtonText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 132 · prototype

```
FText SConcertSandboxPersistWidget::GetOKButtonText() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139638)

Комментарий исходника

```
Called to set the text of the OK button.
```

<a id="sym-139679"></a>

## SConcertSandboxPersistWidget::IsWarningPanelVisible

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 135 · prototype

```
EVisibility SConcertSandboxPersistWidget::IsWarningPanelVisible() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139639)

Комментарий исходника

```
Check if the submit warning panel should be visible.
```

<a id="sym-139680"></a>

## SConcertSandboxPersistWidget::IsSubmitDescriptionReadOnly

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 138 · prototype

```
bool SConcertSandboxPersistWidget::IsSubmitDescriptionReadOnly() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139640)

Комментарий исходника

```
Check if the submit description should be editable.
```

<a id="sym-139681"></a>

## SConcertSandboxPersistWidget::OnCheckStateChanged_SubmitToSourceControl

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 141 · prototype

```
void SConcertSandboxPersistWidget::OnCheckStateChanged_SubmitToSourceControl(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0140.md#sym-139641)

Комментарий исходника

```
Called when the SubmitToSourceControl Checkbox is changed
```

<a id="sym-139682"></a>

## SConcertSandboxPersistWidget::GetSubmitToSourceControl

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 144 · prototype

```
ECheckBoxState SConcertSandboxPersistWidget::GetSubmitToSourceControl() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139642)

Комментарий исходника

```
Get the current state of the SubmitToSourceControl checkbox
```

<a id="sym-139683"></a>

## SConcertSandboxPersistWidget::CanSubmitToSourceControl

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 147 · prototype

```
bool SConcertSandboxPersistWidget::CanSubmitToSourceControl() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139643)

Комментарий исходника

```
Check if we can actually submit to source control
```

<a id="sym-139684"></a>

## SConcertSandboxPersistWidget::OnCheckStateChanged_KeepCheckedOut

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 150 · prototype

```
void SConcertSandboxPersistWidget::OnCheckStateChanged_KeepCheckedOut(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0140.md#sym-139646)

Комментарий исходника

```
Called when the Keep checked out Checkbox is changed
```

<a id="sym-139685"></a>

## SConcertSandboxPersistWidget::GetKeepCheckedOut

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 153 · prototype

```
ECheckBoxState SConcertSandboxPersistWidget::GetKeepCheckedOut() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139647)

Комментарий исходника

```
Get the current state of the Keep Checked Out checkbox
```

<a id="sym-139686"></a>

## SConcertSandboxPersistWidget::OnCheckStateChanged_MakeWritable

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 156 · prototype

```
void SConcertSandboxPersistWidget::OnCheckStateChanged_MakeWritable(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0140.md#sym-139644)

Комментарий исходника

```
Called when the Make Writable checkbox is changed
```

<a id="sym-139687"></a>

## SConcertSandboxPersistWidget::GetMakeWritable

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 159 · prototype

```
ECheckBoxState SConcertSandboxPersistWidget::GetMakeWritable() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139645)

Комментарий исходника

```
Get the current state of the Make Writable checkbox
```

<a id="sym-139688"></a>

## SConcertSandboxPersistWidget::CanCheckOut

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 162 · prototype

```
bool SConcertSandboxPersistWidget::CanCheckOut() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139648)

Комментарий исходника

```
Check if Provider can checkout files
```

<a id="sym-139689"></a>

## SConcertSandboxPersistWidget::GetColumnSortMode

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 172 · prototype

```
EColumnSortMode::Type SConcertSandboxPersistWidget::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139649)

Комментарий исходника

```
Returns the current column sort mode (ascending or descending) if the ColumnId parameter matches the current
column to be sorted by, otherwise returns EColumnSortMode_None.

@param	ColumnId	Column ID to query sort mode for.

@return	The sort mode for the column, or EColumnSortMode_None if it is not known.
```

<a id="sym-139690"></a>

## SConcertSandboxPersistWidget::OnColumnSortModeChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 180 · prototype

```
void SConcertSandboxPersistWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0140.md#sym-139650)

Комментарий исходника

```
Callback for SHeaderRow::Column::OnSort, called when the column to sort by is changed.

@param	ColumnId	The new column to sort by
@param	InSortMode	The sort mode (ascending or descending)
```

<a id="sym-139691"></a>

## SConcertSandboxPersistWidget::RequestSort

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 186 · prototype

```
void SConcertSandboxPersistWidget::RequestSort()
```

[Разбор связанной реализации](symbols-0140.md#sym-139651)

Комментарий исходника

```
Requests that the source list data be sorted according to the current sort column and mode,
and refreshes the list view.
```

<a id="sym-139692"></a>

## SConcertSandboxPersistWidget::SortTree

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/SConcertSandboxPersistWidget.h, строка 191 · prototype

```
void SConcertSandboxPersistWidget::SortTree()
```

[Разбор связанной реализации](symbols-0140.md#sym-139652)

Комментарий исходника

```
Sorts the source list data according to the current sort column and mode.
```

<a id="sym-139693"></a>

## UE::MultiUserClient::GetActiveSessionWidgetFromBrowser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/WidgetGetters.cpp, строка 14 · function

```
TSharedPtr<SActiveSessionRoot> UE::MultiUserClient::GetActiveSessionWidgetFromBrowser(const SConcertBrowser & Browser)
```

AST · строки 14–17

```
16 Возвращает Browser.GetActiveSessionWidget().Pin()
```

<a id="sym-139694"></a>

## UE::MultiUserClient::GetReplicationStreamEditorWidgetFromBrowser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/WidgetGetters.cpp, строка 19 · function

```
TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor> UE::MultiUserClient::GetReplicationStreamEditorWidgetFromBrowser(const SConcertBrowser & Browser)
```

AST · строки 19–31

```
21 Объявляет — const TSharedPtr<SActiveSessionRoot> Root = GetActiveSessionWidgetFromBrowser(Browser);
22 Если (!Root)
24   Возвращает nullptr
27 Объявляет — const TSharedPtr<Replication::SReplicationJoinedView> ConnectedView = Root->GetReplicationContent()->GetConnectedView().Pin();
28 Возвращает ConnectedView ? ConnectedView->GetAllClientsView()->GetClientView()->GetStreamEditor() : nullptr
```

<a id="sym-139695"></a>

## UE::MultiUserClient::DECLARE_DELEGATE_RetVal

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/WidgetGetters.h, строка 15 · prototype

```
UE::MultiUserClient::DECLARE_DELEGATE_RetVal(TSharedPtr<SConcertBrowser>,FGetConcertBrowserWidget)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SConcertBrowser>,FGetConcertBrowserWidget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-139696"></a>

## UE::MultiUserClient::DECLARE_DELEGATE_RetVal

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/WidgetGetters.h, строка 16 · prototype

```
UE::MultiUserClient::DECLARE_DELEGATE_RetVal(TSharedPtr<SActiveSessionRoot>,FGetActiveSessionWidget)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SActiveSessionRoot>,FGetActiveSessionWidget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-139697"></a>

## UE::MultiUserClient::DECLARE_DELEGATE_RetVal

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/WidgetGetters.h, строка 17 · prototype

```
UE::MultiUserClient::DECLARE_DELEGATE_RetVal(TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor>,FGetReplicationStreamEditorWidget)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor>,FGetReplicationStreamEditorWidget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-139698"></a>

## UE::MultiUserClient::GetActiveSessionWidgetFromBrowser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/WidgetGetters.h, строка 20 · prototype

```
TSharedPtr<SActiveSessionRoot> UE::MultiUserClient::GetActiveSessionWidgetFromBrowser(const SConcertBrowser & Browser)
```

[Разбор связанной реализации](symbols-0140.md#sym-139693)

Комментарий исходника

```
Traverses the UI tree to get the SActiveSessionRoot.
```

<a id="sym-139699"></a>

## UE::MultiUserClient::GetReplicationStreamEditorWidgetFromBrowser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Widgets/WidgetGetters.h, строка 23 · prototype

```
TSharedPtr<ConcertSharedSlate::IMultiReplicationStreamEditor> UE::MultiUserClient::GetReplicationStreamEditorWidgetFromBrowser(const SConcertBrowser & Browser)
```

[Разбор связанной реализации](symbols-0140.md#sym-139694)

Комментарий исходника

```
Traverses the UI tree to get the SActiveSessionRoot.
```

<a id="sym-139700"></a>

## IMultiUserClientModule::Get

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/IMultiUserClientModule.h, строка 39 · function

```
IMultiUserClientModule & IMultiUserClientModule::Get()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static const FName ModuleName = "MultiUserClient";
42 Возвращает FModuleManager::LoadModuleChecked<IMultiUserClientModule>(ModuleName)
```

<a id="sym-139701"></a>

## IMultiUserClientModule::IsAvailable

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/IMultiUserClientModule.h, строка 50 · function

```
bool IMultiUserClientModule::IsAvailable()
```

AST · строки 50–54

```
52 Объявляет — static const FName ModuleName = "MultiUserClient";
53 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-139702"></a>

## IMultiUserClientModule::GetClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/IMultiUserClientModule.h, строка 61 · prototype

```
TSharedPtr<IConcertSyncClient> IMultiUserClientModule::GetClient() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139703"></a>

## IMultiUserClientModule::GetReplication

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/IMultiUserClientModule.h, строка 67 · prototype

```
UE::MultiUserClient::IMultiUserReplication * IMultiUserClientModule::GetReplication() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139704"></a>

## IMultiUserClientModule::OpenBrowser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/IMultiUserClientModule.h, строка 72 · prototype

```
void IMultiUserClientModule::OpenBrowser()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139705"></a>

## IMultiUserClientModule::OpenSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/IMultiUserClientModule.h, строка 77 · prototype

```
void IMultiUserClientModule::OpenSettings()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139706"></a>

## IMultiUserClientModule::DefaultConnect

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/IMultiUserClientModule.h, строка 83 · prototype

```
bool IMultiUserClientModule::DefaultConnect()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139707"></a>

## IMultiUserClientModule::DisconnectSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/IMultiUserClientModule.h, строка 90 · prototype

```
bool IMultiUserClientModule::DisconnectSession(bool bAlwaysAskConfirmation=false)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139708"></a>

## IMultiUserClientModule::LaunchConcertServer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/IMultiUserClientModule.h, строка 96 · prototype

```
TOptional<FProcHandle> IMultiUserClientModule::LaunchConcertServer(TOptional<FServerLaunchOverrides> LaunchOverrides={})
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139709"></a>

## IMultiUserClientModule::ShutdownConcertServer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/IMultiUserClientModule.h, строка 101 · prototype

```
void IMultiUserClientModule::ShutdownConcertServer()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139710"></a>

## IMultiUserClientModule::IsConcertServerRunning

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/IMultiUserClientModule.h, строка 106 · prototype

```
bool IMultiUserClientModule::IsConcertServerRunning()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139711"></a>

## UE::MultiUserClient::IClientChangeOperation::OnChangeStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IClientChangeOperation.h, строка 27 · prototype

```
TFuture<FChangeClientStreamResponse> UE::MultiUserClient::IClientChangeOperation::OnChangeStream()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139712"></a>

## UE::MultiUserClient::IClientChangeOperation::OnChangeAuthority

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IClientChangeOperation.h, строка 34 · prototype

```
TFuture<FChangeClientAuthorityResponse> UE::MultiUserClient::IClientChangeOperation::OnChangeAuthority()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139713"></a>

## UE::MultiUserClient::IClientChangeOperation::OnOperationCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IClientChangeOperation.h, строка 41 · prototype

```
TFuture<FChangeClientReplicationResult> UE::MultiUserClient::IClientChangeOperation::OnOperationCompleted()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139714"></a>

## UE::MultiUserClient::IClientChangeOperation::~IClientChangeOperation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IClientChangeOperation.h, строка 43 · prototype

```
UE::MultiUserClient::IClientChangeOperation::~IClientChangeOperation()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-139715"></a>

## UE::MultiUserClient::IMultiUserReplication::FindReplicationMapForClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 36 · prototype

```
const FConcertObjectReplicationMap * UE::MultiUserClient::IMultiUserReplication::FindReplicationMapForClient(const FGuid & ClientId) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139716"></a>

## UE::MultiUserClient::IMultiUserReplication::FindReplicationFrequenciesForClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 45 · prototype

```
const FConcertStreamFrequencySettings * UE::MultiUserClient::IMultiUserReplication::FindReplicationFrequenciesForClient(const FGuid & ClientId) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139717"></a>

## UE::MultiUserClient::IMultiUserReplication::IsReplicatingObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 51 · prototype

```
bool UE::MultiUserClient::IMultiUserReplication::IsReplicatingObject(const FGuid & ClientId,const FSoftObjectPath & ObjectPath) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139718"></a>

## UE::MultiUserClient::IMultiUserReplication::RegisterReplicationDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 62 · prototype

```
void UE::MultiUserClient::IMultiUserReplication::RegisterReplicationDiscoverer(TSharedRef<IReplicationDiscoverer> Discoverer)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139719"></a>

## UE::MultiUserClient::IMultiUserReplication::RemoveReplicationDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 67 · prototype

```
void UE::MultiUserClient::IMultiUserReplication::RemoveReplicationDiscoverer(const TSharedRef<IReplicationDiscoverer> & Discoverer)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139720"></a>

## UE::MultiUserClient::IMultiUserReplication::EnqueueChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 81 · prototype

```
TSharedRef<IClientChangeOperation> UE::MultiUserClient::IMultiUserReplication::EnqueueChanges(const FGuid & ClientId,TAttribute<FChangeClientReplicationRequest> SubmissionParams)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139721"></a>

## UE::MultiUserClient::IMultiUserReplication::ForEachOfflineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 96 · prototype

```
void UE::MultiUserClient::IMultiUserReplication::ForEachOfflineClient(TFunctionRef<EBreakBehavior (const IOfflineReplicationClient &)> Callback) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139722"></a>

## UE::MultiUserClient::IMultiUserReplication::FindOfflineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 106 · prototype

```
bool UE::MultiUserClient::IMultiUserReplication::FindOfflineClient(const FGuid & ClientId,TFunctionRef<void (const IOfflineReplicationClient &)> Callback) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139723"></a>

## UE::MultiUserClient::IMultiUserReplication::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 110 · prototype

```
UE::MultiUserClient::IMultiUserReplication::DECLARE_MULTICAST_DELEGATE_OneParam(FOnServerStateChanged,const FGuid &)
```

Явное объявление · строки 110–110

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnServerStateChanged,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-139724"></a>

## UE::MultiUserClient::IMultiUserReplication::OnStreamServerStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 112 · prototype

```
FOnServerStateChanged & UE::MultiUserClient::IMultiUserReplication::OnStreamServerStateChanged()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139725"></a>

## UE::MultiUserClient::IMultiUserReplication::OnAuthorityServerStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 114 · prototype

```
FOnServerStateChanged & UE::MultiUserClient::IMultiUserReplication::OnAuthorityServerStateChanged()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139726"></a>

## UE::MultiUserClient::IMultiUserReplication::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 116 · prototype

```
UE::MultiUserClient::IMultiUserReplication::DECLARE_MULTICAST_DELEGATE(FOnOfflineClientsChanged)
```

Явное объявление · строки 116–116

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOfflineClientsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-139727"></a>

## UE::MultiUserClient::IMultiUserReplication::OnOfflineClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 118 · prototype

```
FOnOfflineClientsChanged & UE::MultiUserClient::IMultiUserReplication::OnOfflineClientsChanged()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139728"></a>

## UE::MultiUserClient::IMultiUserReplication::OnOfflineClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 121 · prototype

```
FOnServerStateChanged & UE::MultiUserClient::IMultiUserReplication::OnOfflineClientContentChanged()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139729"></a>

## UE::MultiUserClient::IMultiUserReplication::~IMultiUserReplication

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IMultiUserReplication.h, строка 123 · prototype

```
UE::MultiUserClient::IMultiUserReplication::~IMultiUserReplication()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-139730"></a>

## UE::MultiUserClient::IOfflineReplicationClient::GetClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IOfflineReplicationClient.h, строка 17 · prototype

```
const FConcertClientInfo & UE::MultiUserClient::IOfflineReplicationClient::GetClientInfo() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139731"></a>

## UE::MultiUserClient::IOfflineReplicationClient::GetLastAssociatedEndpoint

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IOfflineReplicationClient.h, строка 19 · prototype

```
const FGuid & UE::MultiUserClient::IOfflineReplicationClient::GetLastAssociatedEndpoint() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139732"></a>

## UE::MultiUserClient::IOfflineReplicationClient::GetPredictedStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IOfflineReplicationClient.h, строка 21 · prototype

```
const FConcertBaseStreamInfo & UE::MultiUserClient::IOfflineReplicationClient::GetPredictedStream() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139733"></a>

## UE::MultiUserClient::IOfflineReplicationClient::~IOfflineReplicationClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IOfflineReplicationClient.h, строка 23 · prototype

```
UE::MultiUserClient::IOfflineReplicationClient::~IOfflineReplicationClient()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-139734"></a>

## UE::MultiUserClient::IReplicationDiscoverer::DiscoverReplicationSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IReplicationDiscoverer.h, строка 47 · prototype

```
void UE::MultiUserClient::IReplicationDiscoverer::DiscoverReplicationSettings(const FReplicationDiscoveryParams & Params)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139735"></a>

## UE::MultiUserClient::IReplicationDiscoverer::~IReplicationDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IReplicationDiscoverer.h, строка 49 · prototype

```
UE::MultiUserClient::IReplicationDiscoverer::~IReplicationDiscoverer()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-139736"></a>

## UE::MultiUserClient::IReplicationDiscoveryContext::AddPropertyTo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IReplicationDiscoveryContext.h, строка 31 · prototype

```
void UE::MultiUserClient::IReplicationDiscoveryContext::AddPropertyTo(UObject & Object,FConcertPropertyChain PropertyChain)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139737"></a>

## UE::MultiUserClient::IReplicationDiscoveryContext::AddAdditionalObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IReplicationDiscoveryContext.h, строка 40 · prototype

```
void UE::MultiUserClient::IReplicationDiscoveryContext::AddAdditionalObject(UObject & Object)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139738"></a>

## UE::MultiUserClient::IReplicationDiscoveryContext::~IReplicationDiscoveryContext

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Public/Replication/IReplicationDiscoveryContext.h, строка 42 · prototype

```
UE::MultiUserClient::IReplicationDiscoveryContext::~IReplicationDiscoveryContext()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-139739"></a>

## FMultiUserClientLibraryModule::StartupModule

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientLibraryModule.cpp, строка 11 · function

```
void FMultiUserClientLibraryModule::StartupModule()
```

AST · строки 11–28

```
13 Объявляет — TArray<FCoreRedirect> Redirects;
15 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Package, TEXT("/Script/ConcertSyncClientLibrary"), TEXT("/Script/MultiUserClientLibrary"))
16 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Struct, TEXT("ConcertSyncClientInfo"), TEXT("/Script/MultiUserClientLibrary.MultiUserClientInfo"))
17 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Class, TEXT("ConcertSyncClientStatics"), TEXT("/Script/MultiUserClientLibrary.MultiUserClientStatics"))
18 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Function, TEXT("MultiUserClientStatics.GetLocalConcertClientInfo"), TEXT("GetLocalMultiUserClientInfo"))
19 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Function, TEXT("MultiUserClientStatics.GetConcertClientInfoByName"), TEXT("GetMultiUserClientInfoByName"))
20 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Function, TEXT("MultiUserClientStatics.GetRemoteConcertClientInfos"), TEXT("GetRemoteMultiUserClientInfos"))
21 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Function, TEXT("MultiUserClientStatics.GetConcertConnectionStatus"), TEXT("GetMultiUserConnectionStatus"))
22 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Function, TEXT("MultiUserClientStatics.ConcertJumpToPresence"), TEXT("JumpToMultiUserPresence"))
23 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Function, TEXT("MultiUserClientStatics.SetPresenceEnabled"), TEXT("SetMultiUserPresenceEnabled"))
24 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Function, TEXT("MultiUserClientStatics.SetPresenceVisibility"), TEXT("SetMultiUserPresenceVisibility"))
25 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Function, TEXT("MultiUserClientStatics.PersistSessionChanges"), TEXT("PersistMultiUserSessionChanges"))
27 Вызывает FCoreRedirects::AddRedirectList(Redirects, TEXT("MultiUserClientLibrary"))
```

<a id="sym-139740"></a>

## FMultiUserClientLibraryModule::ShutdownModule

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientLibraryModule.cpp, строка 30 · function

```
void FMultiUserClientLibraryModule::ShutdownModule()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-139741"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientLibraryModule.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(FMultiUserClientLibraryModule,MultiUserClientLibrary)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-139742"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMultiUserClient,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-139743"></a>

## UE::MultiUserClientLibrary::ConvertClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 28 · function

```
FMultiUserClientInfo UE::MultiUserClientLibrary::ConvertClientInfo(const FGuid & ClientEndpointId,const FConcertClientInfo & ClientInfo)
```

Возвращает результат FMultiUserClientInfo с аргументами ClientEndpointId, ClientInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает FMultiUserClientInfo(ClientEndpointId, ClientInfo)
```

<a id="sym-139744"></a>

## UE::MultiUserClientLibrary::ConvertConnectionError

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 33 · function

```
FMultiUserConnectionError UE::MultiUserClientLibrary::ConvertConnectionError(FConcertConnectionError Error)
```

AST · строки 33–39

```
35 Объявляет — FMultiUserConnectionError MUError;
36 Записывает в MUError.ErrorCode значение static_cast<EMultiUserConnectionError>(Error.ErrorCode)
37 Записывает в MUError.ErrorMessage значение Error.ErrorText
38 Возвращает MUError
```

<a id="sym-139745"></a>

## UE::MultiUserClientLibrary::ModifyClientConfig

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 41 · function

```
UConcertClientConfig * UE::MultiUserClientLibrary::ModifyClientConfig(const FMultiUserClientConfig & InClientConfig)
```

AST · строки 41–49

```
43 Объявляет — UConcertClientConfig* ClientConfig = GetMutableDefault<UConcertClientConfig>();
44 Записывает в ClientConfig->DefaultServerURL значение InClientConfig.DefaultServerURL
45 Записывает в ClientConfig->DefaultSessionName значение InClientConfig.DefaultSessionName
46 Записывает в ClientConfig->DefaultSessionToRestore значение InClientConfig.DefaultSessionToRestore
47 Записывает в ClientConfig->SourceControlSettings.ValidationMode значение static_cast<EConcertSourceValidationMode>(InClientConfig.ValidationMode)
48 Возвращает ClientConfig
```

<a id="sym-139746"></a>

## UE::MultiUserClientLibrary::ConvertConnectionStatus

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 51 · function

```
EMultiUserConnectionStatus UE::MultiUserClientLibrary::ConvertConnectionStatus(EConcertConnectionStatus ConnectionStatus)
```

AST · строки 51–54

```
53 Возвращает static_cast<EMultiUserConnectionStatus>(ConnectionStatus)
```

<a id="sym-139747"></a>

## UE::MultiUserClientLibrary::ConvertSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 56 · function

```
FMultiUserSessionInfo UE::MultiUserClientLibrary::ConvertSessionInfo(const FConcertSessionInfo & InSessionInfo,const FConcertServerInfo & InServerInfo)
```

AST · строки 56–65

```
58 Объявляет — FMultiUserSessionInfo ReturnVal;
59 Записывает в ReturnVal.SessionName значение InSessionInfo.SessionName
60 Записывает в ReturnVal.ServerName значение InServerInfo.ServerName
61 Записывает в ReturnVal.EndpointName значение InServerInfo.InstanceInfo.InstanceName
62 Записывает в ReturnVal.ServerEndpointId значение InSessionInfo.ServerInstanceId
63 Записывает в ReturnVal.bValid значение true
64 Возвращает ReturnVal
```

<a id="sym-139748"></a>

## UE::MultiUserClientLibrary::ConvertClientStatus

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 67 · function

```
EMultiUserClientStatus UE::MultiUserClientLibrary::ConvertClientStatus(EConcertClientStatus Status)
```

AST · строки 67–74

```
69 Операция — static_assert(static_cast<int32>(EConcertClientStatus::Count) == 3, "Update this location when modifying EConcertClientStatus");
70 Операция — static_assert(static_cast<int32>(EConcertClientStatus::Connected) == static_cast<int32>(EMultiUserClientStatus::Connected));
71 Операция — static_assert(static_cast<int32>(EConcertClientStatus::Disconnected) == static_cast<int32>(EMultiUserClientStatus::Disconnected));
72 Операция — static_assert(static_cast<int32>(EConcertClientStatus::Updated) == static_cast<int32>(EMultiUserClientStatus::Updated));
73 Возвращает static_cast<EMultiUserClientStatus>(Status)
```

<a id="sym-139749"></a>

## FMultiUserClientInfo::FMultiUserClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 79 · function

```
FMultiUserClientInfo::FMultiUserClientInfo(const FConcertSessionClientInfo & ClientInfo)
```

AST · строки 79–81

```
80 Инициализирует — : FMultiUserClientInfo(ClientInfo.ClientEndpointId, ClientInfo.ClientInfo)
81 Пустое тело функции.
```

<a id="sym-139750"></a>

## FMultiUserClientInfo::FMultiUserClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 83 · function

```
FMultiUserClientInfo::FMultiUserClientInfo(const FGuid & ClientId,const FConcertClientInfo & ClientInfo)
```

AST · строки 83–88

```
84 Инициализирует — : ClientEndpointId(ClientId) , DisplayName(ClientInfo.DisplayName) , AvatarColor(ClientInfo.AvatarColor) , Tags(ClientInfo.Tags)
88 Пустое тело функции.
```

<a id="sym-139751"></a>

## UMultiUserClientStatics::UMultiUserClientStatics

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 91 · function

```
UMultiUserClientStatics::UMultiUserClientStatics(const FObjectInitializer & ObjectInitializer)
```

AST · строки 91–94

```
92 Инициализирует — : Super(ObjectInitializer)
93 Пустое тело функции.
```

<a id="sym-139752"></a>

## UMultiUserClientStatics::SetMultiUserPresenceEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 96 · function

```
void UMultiUserClientStatics::SetMultiUserPresenceEnabled(const bool IsEnabled)
```

AST · строки 96–108

```
98 Ветка препроцессора — #if WITH_CONCERT
99   Если (IMultiUserClientModule::IsAvailable())
101     Объявляет — TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient();
102     Если (ConcertSyncClient && ConcertSyncClient->GetPresenceManager())
104       Вызывает ConcertSyncClient->GetPresenceManager()->SetPresenceEnabled(IsEnabled)
```

<a id="sym-139753"></a>

## UMultiUserClientStatics::SetMultiUserPresenceVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 110 · function

```
void UMultiUserClientStatics::SetMultiUserPresenceVisibility(const FString & Name,bool Visibility,bool PropagateToAll)
```

AST · строки 110–122

```
112 Ветка препроцессора — #if WITH_CONCERT
113   Если (IMultiUserClientModule::IsAvailable())
115     Объявляет — TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient();
116     Если (ConcertSyncClient && ConcertSyncClient->GetPresenceManager())
118       Вызывает ConcertSyncClient->GetPresenceManager()->SetPresenceVisibility(Name, Visibility, PropagateToAll)
```

<a id="sym-139754"></a>

## UMultiUserClientStatics::SetMultiUserPresenceVisibilityById

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 124 · function

```
void UMultiUserClientStatics::SetMultiUserPresenceVisibilityById(const FGuid & ClientEndpointId,bool Visibility,bool PropagateToAll)
```

AST · строки 124–136

```
126 Ветка препроцессора — #if WITH_CONCERT
127   Если (IMultiUserClientModule::IsAvailable())
129     Объявляет — TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient();
130     Если (ConcertSyncClient && ConcertSyncClient->GetPresenceManager())
132       Вызывает ConcertSyncClient->GetPresenceManager()->SetPresenceVisibility(ClientEndpointId, Visibility, PropagateToAll)
```

<a id="sym-139755"></a>

## UMultiUserClientStatics::GetMultiUserPresenceTransform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 138 · function

```
FTransform UMultiUserClientStatics::GetMultiUserPresenceTransform(const FGuid & ClientEndpointId)
```

AST · строки 138–153

```
140 Объявляет — FTransform PresenceTransform;
141 Ветка препроцессора — #if WITH_CONCERT
142   Если (IMultiUserClientModule::IsAvailable())
144     Объявляет — TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient();
145     Объявляет — IConcertClientPresenceManager* PresenceManager = ConcertSyncClient ? ConcertSyncClient->GetPresenceManager() : nullptr;
146     Если (PresenceManager)
148       Записывает в PresenceTransform значение PresenceManager->GetPresenceTransform(ClientEndpointId)
152 Возвращает PresenceTransform
```

<a id="sym-139756"></a>

## UMultiUserClientStatics::JumpToMultiUserPresence

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 155 · function

```
void UMultiUserClientStatics::JumpToMultiUserPresence(const FString & OtherUserName,FTransform TransformOffset)
```

AST · строки 155–186

```
157 Ветка препроцессора — #if WITH_CONCERT
158   Если (IMultiUserClientModule::IsAvailable())
160     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
162       Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
164       Объявляет — const TSharedPtr<IConcertClientSession> ClientSession = ConcertClient->GetCurrentSession();
165       Объявляет — FGuid OtherClientId;
167       Если (ClientSession.IsValid())
169         Объявляет — const TArray<FConcertSessionClientInfo> SessionClients = ClientSession->GetSessionClients();
170         Перебор — for (const FConcertSessionClientInfo& SessionClient : SessionClients)
172           Если (SessionClient.ClientInfo.DisplayName == OtherUserName)
174             Записывает в OtherClientId значение SessionClient.ClientEndpointId
179       Если (OtherClientId.IsValid() && ConcertSyncClient->GetPresenceManager())
181         Вызывает ConcertSyncClient->GetPresenceManager()->InitiateJumpToPresence(OtherClientId, TransformOffset)
```

<a id="sym-139757"></a>

## UMultiUserClientStatics::UpdateWorkspaceModifiedPackages

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 188 · function

```
void UMultiUserClientStatics::UpdateWorkspaceModifiedPackages()
```

Передаёт управление PersistMultiUserSessionChanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает PersistMultiUserSessionChanges()
```

<a id="sym-139758"></a>

## UMultiUserClientStatics::PersistMultiUserSessionChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 193 · function

```
void UMultiUserClientStatics::PersistMultiUserSessionChanges()
```

AST · строки 193–204

```
195 Ветка препроцессора — #if WITH_CONCERT
196   Если (IMultiUserClientModule::IsAvailable())
198     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
200       Вызывает ConcertSyncClient->PersistAllSessionChanges()
```

<a id="sym-139759"></a>

## UMultiUserClientStatics::PersistSpecifiedPackages

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 206 · function

```
void UMultiUserClientStatics::PersistSpecifiedPackages(const TArray<FName> & PackagesToPersist)
```

AST · строки 206–220

```
208 Ветка препроцессора — #if WITH_CONCERT
209   Если (IMultiUserClientModule::IsAvailable())
211     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
213       Если (TSharedPtr<IConcertClientWorkspace> Workspace = ConcertSyncClient->GetWorkspace())
215         Вызывает ConcertSyncClient->PersistSpecificChanges({PackagesToPersist})
```

<a id="sym-139760"></a>

## UMultiUserClientStatics::GatherSessionChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 222 · function

```
TArray<FName> UMultiUserClientStatics::GatherSessionChanges(bool bIgnorePersisted)
```

AST · строки 222–237

```
224 Ветка препроцессора — #if WITH_CONCERT
225   Если (IMultiUserClientModule::IsAvailable())
227     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
229       Если (TSharedPtr<IConcertClientWorkspace> Workspace = ConcertSyncClient->GetWorkspace())
231         Возвращает Workspace->GatherSessionChanges()
236 Возвращает {}
```

<a id="sym-139761"></a>

## UMultiUserClientStatics::GetConcertSyncDatabase

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 239 · function

```
UMultiUserClientSyncDatabase * UMultiUserClientStatics::GetConcertSyncDatabase()
```

AST · строки 239–261

```
241 Ветка препроцессора — #if WITH_CONCERT
242   Объявляет — static bool bRunOnce = []() { UE::ConcertSyncCore::SyncDatabase::GetOnPackageSavedDelegate().AddLambda([](const FName& PackageName) { UMultiUserClientSyncDatabase* Database = GetMutableDefault<UMultiUserClientSyncDatabase>(); check(Database); // Re-broadcast message to blueprints. Database->OnPackageSaved.Broadcast(PackageName); }); return true; }();
254   Объявляет — UMultiUserClientSyncDatabase* SyncDatabase = GetMutableDefault<UMultiUserClientSyncDatabase>();
255   Если (bRunOnce && SyncDatabase)
257     Возвращает SyncDatabase
260 Возвращает nullptr
```

<a id="sym-139762"></a>

## UMultiUserClientStatics::GetConcertSyncDatabase::__anonf928b66a0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 243 · function

```
UMultiUserClientStatics::GetConcertSyncDatabase::__anonf928b66a0102()
```

Лямбда AST · строки 243–252

```
242 Захват лямбды — []
244 Вызывает UE::ConcertSyncCore::SyncDatabase::GetOnPackageSavedDelegate().AddLambda([](const FName& PackageName) { UMultiUserClientSyncDatabase* Database = GetMutableDefault<UMultiUserClientSyncDatabase>(); check(Database); // Re-broadcast message to blueprints. Database->OnPackageSaved.Broadcast(PackageName); })
251 Возвращает true
```

<a id="sym-139763"></a>

## UMultiUserClientStatics::GetConcertSyncDatabase::__anonf928b66a0102::__anonf928b66a0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 245 · function

```
UMultiUserClientStatics::GetConcertSyncDatabase::__anonf928b66a0102::__anonf928b66a0202(const FName& PackageName)
```

Лямбда AST · строки 245–250

```
244 Захват лямбды — []
246 Объявляет — UMultiUserClientSyncDatabase* Database = GetMutableDefault<UMultiUserClientSyncDatabase>();
247 Вызывает check(Database)
249 Вызывает Database->OnPackageSaved.Broadcast(PackageName)
```

<a id="sym-139764"></a>

## UMultiUserClientStatics::GetLocalMultiUserClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 263 · function

```
FMultiUserClientInfo UMultiUserClientStatics::GetLocalMultiUserClientInfo()
```

AST · строки 263–281

```
265 Объявляет — FMultiUserClientInfo ClientInfo;
266 Ветка препроцессора — #if WITH_CONCERT
267   Если (IMultiUserClientModule::IsAvailable())
269     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
271       Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
272       Объявляет — TSharedPtr<IConcertClientSession> ClientSession = ConcertClient->GetCurrentSession();
274       Объявляет — FGuid LocalClientEndpointId = ClientSession ? ClientSession->GetSessionClientEndpointId() : FGuid();
275       Объявляет — const FConcertClientInfo& LocalClientInfo = ClientSession ? ClientSession->GetLocalClientInfo() : ConcertClient->GetClientInfo();
276       Записывает в ClientInfo значение FMultiUserClientInfo(LocalClientEndpointId, LocalClientInfo)
280 Возвращает ClientInfo
```

<a id="sym-139765"></a>

## UMultiUserClientStatics::GetMultiUserSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 283 · function

```
FMultiUserSessionInfo UMultiUserClientStatics::GetMultiUserSessionInfo()
```

AST · строки 283–309

```
285 Ветка препроцессора — #if WITH_CONCERT
286   Если (IMultiUserClientModule::IsAvailable())
288     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
290       Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
291       Объявляет — TSharedPtr<IConcertClientSession> ClientSession = ConcertClient->GetCurrentSession();
292       Если (ClientSession)
294         Объявляет — const FConcertSessionInfo& SessionInfo = ClientSession->GetSessionInfo();
295         Объявляет — TArray<FConcertServerInfo> Servers = ConcertClient->GetKnownServers();
296         Объявляет — FConcertServerInfo* ServerInfo = Algo::FindByPredicate(Servers, [&SessionInfo](const FConcertServerInfo& InServerInfo) { return InServerInfo.InstanceInfo.InstanceId == SessionInfo.ServerInstanceId; });
300         Если (ServerInfo)
302           Возвращает UE::MultiUserClientLibrary::ConvertSessionInfo(SessionInfo, *ServerInfo)
308 Возвращает {}
```

<a id="sym-139766"></a>

## UMultiUserClientStatics::GetMultiUserSessionInfo::__anonf928b66a0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 297 · function

```
UMultiUserClientStatics::GetMultiUserSessionInfo::__anonf928b66a0302(const FConcertServerInfo& InServerInfo)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — [&SessionInfo]
298 Возвращает InServerInfo.InstanceInfo.InstanceId == SessionInfo.ServerInstanceId
```

<a id="sym-139767"></a>

## UMultiUserClientStatics::GetMultiUserClientInfoByName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 311 · function

```
bool UMultiUserClientStatics::GetMultiUserClientInfoByName(const FString & ClientName,FMultiUserClientInfo & ClientInfo)
```

AST · строки 311–346

```
313 Ветка препроцессора — #if WITH_CONCERT
314   Если (IMultiUserClientModule::IsAvailable())
316     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
318       Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
319       Объявляет — const TSharedPtr<IConcertClientSession> ClientSession = ConcertClient->GetCurrentSession();
323       Объявляет — const FConcertClientInfo& LocalClientInfo = ClientSession ? ClientSession->GetLocalClientInfo() : ConcertClient->GetClientInfo();
324       Если (ClientName == LocalClientInfo.DisplayName)
326         Записывает в ClientInfo значение FMultiUserClientInfo(ClientSession ? ClientSession->GetSessionClientEndpointId() : FGuid(), LocalClientInfo)
327         Возвращает true
330       Если (ClientSession.IsValid())
332         Объявляет — const TArray<FConcertSessionClientInfo> SessionClients = ClientSession->GetSessionClients();
333         Перебор — for (const FConcertSessionClientInfo& SessionClient : SessionClients)
335           Если (SessionClient.ClientInfo.DisplayName == ClientName)
337             Записывает в ClientInfo значение FMultiUserClientInfo(SessionClient.ClientEndpointId, SessionClient.ClientInfo)
338             Возвращает true
345 Возвращает false
```

<a id="sym-139768"></a>

## UMultiUserClientStatics::GetRemoteMultiUserClientInfos

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 348 · function

```
bool UMultiUserClientStatics::GetRemoteMultiUserClientInfos(TArray<FMultiUserClientInfo> & ClientInfos)
```

AST · строки 348–372

```
350 Ветка препроцессора — #if WITH_CONCERT
351   Если (IMultiUserClientModule::IsAvailable())
353     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
355       Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
357       Объявляет — const TSharedPtr<IConcertClientSession> ClientSession = ConcertClient->GetCurrentSession();
358       Если (ClientSession.IsValid())
360         Объявляет — const TArray<FConcertSessionClientInfo> SessionClients = ClientSession->GetSessionClients();
361         Перебор — for (const FConcertSessionClientInfo& SessionClient : SessionClients)
363           Вызывает ClientInfos.Add(FMultiUserClientInfo(SessionClient.ClientEndpointId, SessionClient.ClientInfo))
366         Возвращает ClientInfos.Num() > 0
371 Возвращает false
```

<a id="sym-139769"></a>

## UMultiUserClientStatics::ConfigureMultiUserClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 374 · function

```
bool UMultiUserClientStatics::ConfigureMultiUserClient(const FMultiUserClientConfig & ClientConfig)
```

AST · строки 374–387

```
376 Ветка препроцессора — #if WITH_CONCERT
377   Если (IMultiUserClientModule::IsAvailable())
379     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
381       Вызывает ConcertSyncClient->GetConcertClient()->Configure(UE::MultiUserClientLibrary::ModifyClientConfig(ClientConfig))
382       Возвращает true
386 Возвращает false
```

<a id="sym-139770"></a>

## UMultiUserClientStatics::StartMultiUserDefaultConnection

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 389 · function

```
bool UMultiUserClientStatics::StartMultiUserDefaultConnection()
```

AST · строки 389–398

```
391 Ветка препроцессора — #if WITH_CONCERT
392   Если (IMultiUserClientModule::IsAvailable())
394     Возвращает IMultiUserClientModule::Get().DefaultConnect()
397 Возвращает false
```

<a id="sym-139771"></a>

## UMultiUserClientStatics::GetLastMultiUserConnectionError

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 400 · function

```
FMultiUserConnectionError UMultiUserClientStatics::GetLastMultiUserConnectionError()
```

AST · строки 400–413

```
402 Объявляет — FMultiUserConnectionError LastError;
403 Ветка препроцессора — #if WITH_CONCERT
404   Если (IMultiUserClientModule::IsAvailable())
406     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
408       Записывает в LastError значение UE::MultiUserClientLibrary::ConvertConnectionError(ConcertSyncClient->GetConcertClient()->GetLastConnectionError())
412 Возвращает LastError
```

<a id="sym-139772"></a>

## UMultiUserClientStatics::GetMultiUserConnectionStatusDetail

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 415 · function

```
EMultiUserConnectionStatus UMultiUserClientStatics::GetMultiUserConnectionStatusDetail()
```

AST · строки 415–433

```
417 Ветка препроцессора — #if WITH_CONCERT
418   Если (IMultiUserClientModule::IsAvailable())
420     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
422       Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
424       Объявляет — const TSharedPtr<IConcertClientSession> ClientSession = ConcertClient->GetCurrentSession();
425       Если (ClientSession.IsValid())
427         Возвращает UE::MultiUserClientLibrary::ConvertConnectionStatus(ClientSession->GetConnectionStatus())
432 Возвращает EMultiUserConnectionStatus::Disconnected
432 Операция — ;
```

<a id="sym-139773"></a>

## UMultiUserClientStatics::GetMultiUserConnectionStatus

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserClientStatics.cpp, строка 435 · function

```
bool UMultiUserClientStatics::GetMultiUserConnectionStatus()
```

AST · строки 435–438

```
437 Возвращает GetMultiUserConnectionStatusDetail() == EMultiUserConnectionStatus::Connected
```

<a id="sym-139774"></a>

## UE::MultiUserSubsystem::Private::FConcertManager::FConcertManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 26 · function

```
UE::MultiUserSubsystem::Private::FConcertManager::FConcertManager()
```

AST · строки 26–41

```
28 Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
30   Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
31   Вызывает ConcertClient->OnSessionStartup().AddRaw(this, &FConcertManager::Register)
32   Вызывает ConcertClient->OnSessionShutdown().AddRaw(this, &FConcertManager::Unregister)
34   Если (TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession())
36     Вызывает Register(ConcertClientSession.ToSharedRef())
39   Вызывает ConcertClient->OnSessionConnectionChanged().AddRaw(this, &FConcertManager::OnSessionConnectionChanged)
```

<a id="sym-139775"></a>

## UE::MultiUserSubsystem::Private::FConcertManager::~FConcertManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 43 · function

```
UE::MultiUserSubsystem::Private::FConcertManager::~FConcertManager()
```

AST · строки 43–55

```
45 Если (IConcertSyncClientModule::IsAvailable())
47   Вызывает Unregister()
48   Если (const TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
50     Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
51     Вызывает ConcertClient->OnSessionStartup().RemoveAll(this)
52     Вызывает ConcertClient->OnSessionShutdown().RemoveAll(this)
```

<a id="sym-139776"></a>

## UE::MultiUserSubsystem::Private::FConcertManager::ConnectToSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 57 · function

```
void UE::MultiUserSubsystem::Private::FConcertManager::ConnectToSession()
```

AST · строки 57–67

```
59 Если (GEngine)
61   Объявляет — UMultiUserSubsystem* SubSystem = GEngine->GetEngineSubsystem<UMultiUserSubsystem>();
62   Если (SubSystem)
64     Вызывает SubSystem->OnSessionConnected.Broadcast()
```

<a id="sym-139777"></a>

## UE::MultiUserSubsystem::Private::FConcertManager::DisconnectFromSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 70 · function

```
void UE::MultiUserSubsystem::Private::FConcertManager::DisconnectFromSession()
```

AST · строки 70–80

```
72 Если (GEngine)
74   Объявляет — UMultiUserSubsystem* SubSystem = GEngine->GetEngineSubsystem<UMultiUserSubsystem>();
75   Если (SubSystem)
77     Вызывает SubSystem->OnSessionDisconnected.Broadcast()
```

<a id="sym-139778"></a>

## UE::MultiUserSubsystem::Private::FConcertManager::OnSessionConnectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 82 · function

```
void UE::MultiUserSubsystem::Private::FConcertManager::OnSessionConnectionChanged(IConcertClientSession & InSession,EConcertConnectionStatus ConnectionStatus)
```

AST · строки 82–93

```
84 Если (ConnectionStatus == EConcertConnectionStatus::Connected)
86   Вызывает DisconnectFromSession()
87   Вызывает ConnectToSession()
89 Иначе
89   Если (ConnectionStatus == EConcertConnectionStatus::Disconnecting)
91     Вызывает DisconnectFromSession()
```

<a id="sym-139779"></a>

## UE::MultiUserSubsystem::Private::FConcertManager::Register

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 98 · function

```
void UE::MultiUserSubsystem::Private::FConcertManager::Register(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 98–104

```
100 Записывает в WeakSession значение InSession
102 Вызывает InSession->RegisterCustomEventHandler<FConcertBlueprintEvent>(this, &FConcertManager::HandleBlueprintEvent)
103 Вызывает InSession->OnSessionClientChanged().AddRaw(this, &FConcertManager::OnSessionClientChanged)
```

<a id="sym-139780"></a>

## UE::MultiUserSubsystem::Private::FConcertManager::Unregister

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 109 · function

```
void UE::MultiUserSubsystem::Private::FConcertManager::Unregister()
```

AST · строки 109–118

```
111 Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
113   Вызывает Session->UnregisterCustomEventHandler<FConcertBlueprintEvent>(this)
114   Вызывает Session->OnSessionClientChanged().RemoveAll(this)
117 Вызывает WeakSession.Reset()
```

<a id="sym-139781"></a>

## UE::MultiUserSubsystem::Private::FConcertManager::Unregister

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 123 · function

```
void UE::MultiUserSubsystem::Private::FConcertManager::Unregister(TSharedRef<IConcertClientSession> InSession)
```

Передаёт управление Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Unregister()
```

<a id="sym-139782"></a>

## UE::MultiUserSubsystem::Private::FConcertManager::HandleBlueprintEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 128 · function

```
void UE::MultiUserSubsystem::Private::FConcertManager::HandleBlueprintEvent(const FConcertSessionContext & Context,const FConcertBlueprintEvent & InEvent)
```

AST · строки 128–139

```
130 Вызывает check(GEngine)
131 Объявляет — UMultiUserSubsystem* SubSystem = GEngine->GetEngineSubsystem<UMultiUserSubsystem>();
132 Вызывает check(SubSystem)
134 Объявляет — FStructOnScope StructOnScope;
135 Если (InEvent.Data.GetPayload(StructOnScope))
137   Вызывает SubSystem->DispatchEvent(InEvent)
```

<a id="sym-139783"></a>

## UE::MultiUserSubsystem::Private::FConcertManager::OnSessionClientChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 141 · function

```
void UE::MultiUserSubsystem::Private::FConcertManager::OnSessionClientChanged(IConcertClientSession & Session,EConcertClientStatus Status,const FConcertSessionClientInfo & ClientInfo)
```

AST · строки 141–151

```
143 Вызывает check(GEngine)
144 Объявляет — UMultiUserSubsystem* SubSystem = GEngine->GetEngineSubsystem<UMultiUserSubsystem>();
145 Вызывает check(SubSystem)
147 Вызывает SubSystem->OnSessionClientChanged.Broadcast( MultiUserClientLibrary::ConvertClientStatus(Status), FMultiUserClientInfo(ClientInfo.ClientEndpointId, ClientInfo.ClientInfo) )
```

<a id="sym-139784"></a>

## UE::MultiUserSubsystem::Private::MakeConcertManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 157 · function

```
TUniquePtr<FConcertManager> UE::MultiUserSubsystem::Private::MakeConcertManager()
```

AST · строки 157–160

```
159 Возвращает MakeUnique<FConcertManager>()
```

<a id="sym-139785"></a>

## UMultiUserSubsystem::Initialize

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 167 · function

```
void UMultiUserSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 167–173

```
169 Ветка препроцессора — #if WITH_CONCERT
170   Объявляет — using namespace UE::MultiUserSubsystem::Private;
171   Записывает в ConcertManager значение MakeConcertManager()
```

<a id="sym-139786"></a>

## UMultiUserSubsystem::Deinitialize

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 175 · function

```
void UMultiUserSubsystem::Deinitialize()
```

AST · строки 175–180

```
177 Ветка препроцессора — #if WITH_CONCERT
178   Вызывает UE::MultiUserSubsystem::Private::ConcertManager.Reset()
```

<a id="sym-139787"></a>

## UMultiUserSubsystem::K2_SendCustomEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 182 · function

```
void UMultiUserSubsystem::K2_SendCustomEvent(const int32 & Message)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 182–186

```
185 Вызывает check(0)
```

<a id="sym-139788"></a>

## DEFINE_FUNCTION

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 189 · function

```
DEFINE_FUNCTION(UMultiUserSubsystem::execK2_SendCustomEvent)
```

AST · строки 189–207

```
191 Ветка препроцессора — #if WITH_CONCERT
192   Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
193   Объявляет — void* MessagePtr = Stack.MostRecentPropertyAddress;
194   Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
196   Операция — P_FINISH
198   Если (ensure((StructProp != nullptr) && (StructProp->Struct != nullptr) && (MessagePtr != nullptr)))
200     Объявляет — TSharedPtr<IConcertClientSession> Session = UE::MultiUserSubsystem::Private::ConcertManager->WeakSession.Pin();
201     Объявляет — FConcertBlueprintEvent OutEvent;
202     Вызывает OutEvent.Data.SetPayload(StructProp->Struct, MessagePtr)
204     Вызывает P_THIS->SendCustomEvent(OutEvent)
```

<a id="sym-139789"></a>

## UMultiUserSubsystem::K2_ExtractEventData

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 209 · function

```
void UMultiUserSubsystem::K2_ExtractEventData(FMultiUserBlueprintEventData & EventData,int32 & StructOut)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 209–213

```
212 Вызывает check(0)
```

<a id="sym-139790"></a>

## DEFINE_FUNCTION

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 215 · function

```
DEFINE_FUNCTION(UMultiUserSubsystem::execK2_ExtractEventData)
```

AST · строки 215–236

```
217 Ветка препроцессора — #if WITH_CONCERT
218   Вызывает P_GET_STRUCT_REF(FMultiUserBlueprintEventData, EventData)
220   Записывает в Stack.MostRecentPropertyAddress значение nullptr
221   Записывает в Stack.MostRecentPropertyContainer значение nullptr
222   Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
223   Объявляет — void* StructOutPtr = Stack.MostRecentPropertyAddress;
224   Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
226   Операция — P_FINISH
228   Если (StructOutPtr && StructProp && StructProp->Struct)
230     Если (EventData.SharedEventDataPtr.IsValid())
232       Вызывает EventData.SharedEventDataPtr->Data.GetPayload(StructProp->Struct, StructOutPtr)
```

<a id="sym-139791"></a>

## UMultiUserSubsystem::IsConnectedToSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 238 · function

```
bool UMultiUserSubsystem::IsConnectedToSession() const
```

AST · строки 238–248

```
240 Ветка препроцессора — #if WITH_CONCERT
241   Объявляет — using namespace UE::MultiUserSubsystem::Private;
242   Если (ConcertManager.IsValid())
244     Возвращает ConcertManager->WeakSession.IsValid()
247 Возвращает false
```

<a id="sym-139792"></a>

## UMultiUserSubsystem::GetLocalClientId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 250 · function

```
bool UMultiUserSubsystem::GetLocalClientId(FGuid & OutClientId) const
```

AST · строки 250–262

```
252 Ветка препроцессора — #if WITH_CONCERT
253   Объявляет — using namespace UE::MultiUserSubsystem::Private;
254   Если (ConcertManager.IsValid() && ConcertManager->WeakSession.IsValid())
256     Объявляет — const TSharedPtr<IConcertClientSession> SessionPin = ConcertManager->WeakSession.Pin();
257     Записывает в OutClientId значение SessionPin->GetSessionClientEndpointId()
258     Возвращает true
261 Возвращает false
```

<a id="sym-139793"></a>

## UMultiUserSubsystem::GetRemoteClientIds

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 264 · function

```
bool UMultiUserSubsystem::GetRemoteClientIds(TArray<FGuid> & OutRemoteClientIds)
```

AST · строки 264–277

```
266 Ветка препроцессора — #if WITH_CONCERT
267   Объявляет — using namespace UE::MultiUserSubsystem::Private;
268   Если (ConcertManager.IsValid() && ConcertManager->WeakSession.IsValid())
270     Объявляет — const TSharedPtr<IConcertClientSession> SessionPin = ConcertManager->WeakSession.Pin();
271     Записывает в OutRemoteClientIds значение SessionPin->GetSessionClientEndpointIds()
272     Вызывает OutRemoteClientIds.RemoveSingle(SessionPin->GetSessionClientEndpointId())
273     Возвращает true
276 Возвращает false
```

<a id="sym-139794"></a>

## UMultiUserSubsystem::SendCustomEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 279 · function

```
void UMultiUserSubsystem::SendCustomEvent(const FConcertBlueprintEvent & EventData)
```

AST · строки 279–298

```
281 Ветка препроцессора — #if WITH_CONCERT
282   Объявляет — using namespace UE::MultiUserSubsystem::Private;
283   Если (!ConcertManager.IsValid())
285     Вызывает UE_LOGF(LogConcert, Error, "No concert manager initialized. Unable to send Blueprint RPC over Multi-user.")
286     Завершает вызов без значения
289   Если (!ConcertManager->WeakSession.IsValid())
291     Вызывает UE_LOGF(LogConcert, Warning, "Attempting to send a Multi-user custom event when not in a multi-user session. ")
292     Завершает вызов без значения
295   Объявляет — TSharedPtr<IConcertClientSession> Session = ConcertManager->WeakSession.Pin();
296   Вызывает Session->SendCustomEvent(EventData, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-139795"></a>

## UMultiUserSubsystem::RegisterCustomEventHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 300 · function

```
bool UMultiUserSubsystem::RegisterCustomEventHandler(const UStruct * EventType,FCustomEventHandler InEventHandler)
```

AST · строки 300–316

```
302 Ветка препроцессора — #if WITH_CONCERT
303   Объявляет — FName EventTypeName = *EventType->GetPathName();
304   Объявляет — FCustomEventHandler* Handler = CustomEventHandlerTable.Find(EventTypeName);
305   Если (Handler != nullptr)
307     Вызывает UE_LOGF(LogConcert, Error, "Multi-user Subsystem: A custom event handler for %ls already exists and a new handler cannot be registered.", *EventTypeName.ToString())
308     Возвращает false
310   Вызывает UE_LOGF(LogConcert, Display, "Multi-user Subsystem: Registered custom event handler for %ls messages.", *EventTypeName.ToString())
311   Вызывает CustomEventHandlerTable.Emplace(EventTypeName, MoveTemp(InEventHandler))
312   Возвращает true
313   Ветка препроцессора — #else
314     Возвращает false
```

<a id="sym-139796"></a>

## UMultiUserSubsystem::UnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 318 · function

```
bool UMultiUserSubsystem::UnregisterCustomEventHandler(const UStruct * EventType)
```

AST · строки 318–334

```
320 Ветка препроцессора — #if WITH_CONCERT
321   Объявляет — FName EventTypeName = *EventType->GetPathName();
322   Объявляет — FCustomEventHandler* Handler = CustomEventHandlerTable.Find(EventTypeName);
323   Если (Handler == nullptr)
325     Возвращает false
327   Вызывает UE_LOGF(LogConcert, Display, "Multi-user Subsystem: Unregistered custom event handler for %ls messages.", *EventTypeName.ToString())
328   Вызывает CustomEventHandlerTable.Remove(EventTypeName)
330   Возвращает true
331   Ветка препроцессора — #else
332     Возвращает false
```

<a id="sym-139797"></a>

## UMultiUserSubsystem::DispatchEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/MultiUserSubsystem.cpp, строка 336 · function

```
void UMultiUserSubsystem::DispatchEvent(const FConcertBlueprintEvent & InEvent)
```

AST · строки 336–347

```
338 Ветка препроцессора — #if WITH_CONCERT
339   Объявляет — FCustomEventHandler* Handler = CustomEventHandlerTable.Find(InEvent.Data.PayloadTypeName);
340   Если (Handler)
342     Объявляет — FMultiUserBlueprintEventData BPEvent;
343     Записывает в BPEvent.SharedEventDataPtr значение MakeShared<FConcertBlueprintEvent>(InEvent)
344     Вызывает Handler->ExecuteIfBound(BPEvent)
```

<a id="sym-139798"></a>

## UChangeClientAsyncAction::ChangeClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientAsyncAction.cpp, строка 14 · function

```
UChangeClientAsyncAction * UChangeClientAsyncAction::ChangeClient(const FGuid & ClientId,FMultiUserChangeClientReplicationRequest Request)
```

AST · строки 14–20

```
16 Объявляет — UChangeClientAsyncAction* AsyncAction = NewObject<UChangeClientAsyncAction>();
17 Записывает в AsyncAction->ClientId значение ClientId
18 Записывает в AsyncAction->ReplicationRequest значение MoveTemp(Request)
19 Возвращает AsyncAction
```

<a id="sym-139799"></a>

## UChangeClientAsyncAction::Activate

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientAsyncAction.cpp, строка 22 · function

```
void UChangeClientAsyncAction::Activate()
```

AST с фрагментами · строки 22–62

```
24 Вызывает Super::Activate()
26 Ветка препроцессора — #if WITH_CONCERT
27   Объявляет — UE::MultiUserClient::IMultiUserReplication* MultiUserModule = IMultiUserClientModule::IsAvailable() ? IMultiUserClientModule::Get().GetReplication() : nullptr;
30   Если (MultiUserModule)
32     Вызывает MultiUserModule->EnqueueChanges(ClientId, UE::MultiUserClientLibrary::Transform(MoveTemp(ReplicationRequest))) ->OnOperationCompleted().Next([WeakThis = TWeakObjectPtr<UChangeClientAsyncAction>(this)](UE::MultiUserClient::FChangeClientReplicationResult&& Result) { if (IsInGameThread()) { // As per documentation, IsValid is unsafe to call outside of the game thread if (WeakThis.IsValid()) { WeakThis->OnCompleted.Broadcast(UE::MultiUserClientLibrary::Transform(MoveTemp(Result))); } } else { // Result is on stack... do not reference in latent operation. UE::MultiUserClient::FChangeClientReplicationResult ResultCopy = MoveTemp(Result); AsyncTask(ENamedThreads::GameThread, [WeakThis, Result = MoveTemp(ResultCopy)]() mutable { if (WeakThis.IsValid()) { WeakThis->OnCompleted.Broadcast(UE::MultiUserClientLibrary::Transform(MoveTemp(Result))); } }); } })
57   Фрагмент с неоднозначным синтаксисом — else
60 Вызывает OnCompleted.Broadcast({ { EMultiUserChangeStreamOperationResult::NotAvailable }, { EMultiUserChangeAuthorityOperationResult::NotAvailable } })
```

<a id="sym-139800"></a>

## UChangeClientAsyncAction::Activate::__anon6887ef3d0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientAsyncAction.cpp, строка 34 · function

```
UChangeClientAsyncAction::Activate::__anon6887ef3d0102(UE::MultiUserClient::FChangeClientReplicationResult&& Result)
```

Лямбда AST · строки 34–55

```
33 Захват лямбды — [WeakThis = TWeakObjectPtr<UChangeClientAsyncAction>(this)]
35 Если (IsInGameThread())
38   Если (WeakThis.IsValid())
40     Вызывает WeakThis->OnCompleted.Broadcast(UE::MultiUserClientLibrary::Transform(MoveTemp(Result)))
43 Иначе
46   Объявляет — UE::MultiUserClient::FChangeClientReplicationResult ResultCopy = MoveTemp(Result);
47   Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis, Result = MoveTemp(ResultCopy)]() mutable { if (WeakThis.IsValid()) { WeakThis->OnCompleted.Broadcast(UE::MultiUserClientLibrary::Transform(MoveTemp(Result))); } })
```

<a id="sym-139801"></a>

## UChangeClientAsyncAction::Activate::__anon6887ef3d0102::__anon6887ef3d0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientAsyncAction.cpp, строка 48 · function

```
UChangeClientAsyncAction::Activate::__anon6887ef3d0102::__anon6887ef3d0202()
```

Лямбда AST · строки 48–53

```
47 Захват лямбды — [WeakThis, Result = MoveTemp(ResultCopy)]
49 Если (WeakThis.IsValid())
51   Вызывает WeakThis->OnCompleted.Broadcast(UE::MultiUserClientLibrary::Transform(MoveTemp(Result)))
```

<a id="sym-139802"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 8 · function

```
EMultiUserChangeStreamOperationResult UE::MultiUserClientLibrary::Transform(MultiUserClient::EChangeStreamOperationResult Data)
```

AST · строки 8–12

```
10 Операция — static_assert(static_cast<int32>(MultiUserClient::EChangeStreamOperationResult::Count) == 9, "Update EMultiUserChangeStreamOperationResult to have the equivalent enum entry you added to EChangeStreamOperationResult");
11 Возвращает static_cast<EMultiUserChangeStreamOperationResult>(Data)
```

<a id="sym-139803"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 13 · function

```
EMultiUserChangeAuthorityOperationResult UE::MultiUserClientLibrary::Transform(MultiUserClient::EChangeAuthorityOperationResult Data)
```

AST · строки 13–17

```
15 Операция — static_assert(static_cast<int32>(MultiUserClient::EChangeAuthorityOperationResult::Count) == 10, "Update EMultiUserChangeStreamOperationResult to have the equivalent enum entry you added to EChangeStreamOperationResult");
16 Возвращает static_cast<EMultiUserChangeAuthorityOperationResult>(Data)
```

<a id="sym-139804"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 19 · function

```
EMultiUserChangeFrequencyErrorCode UE::MultiUserClientLibrary::Transform(MultiUserClient::EChangeObjectFrequencyErrorCode Data)
```

AST · строки 19–25

```
21 Операция — static_assert(static_cast<int32>(EMultiUserChangeFrequencyErrorCode::UnregisteredStream) == static_cast<int32>(MultiUserClient::EChangeObjectFrequencyErrorCode::UnregisteredStream), "Update this code when making modification to the enums");
22 Операция — static_assert(static_cast<int32>(EMultiUserChangeFrequencyErrorCode::InvalidReplicationRate) == static_cast<int32>(MultiUserClient::EChangeObjectFrequencyErrorCode::InvalidReplicationRate), "Update this code when making modification to the enums");
23 Операция — static_assert(static_cast<int32>(EMultiUserChangeFrequencyErrorCode::Count) == static_cast<int32>(MultiUserClient::EChangeObjectFrequencyErrorCode::Count), "Update this code when making modification to the enums");
24 Возвращает static_cast<EMultiUserChangeFrequencyErrorCode>(Data)
```

<a id="sym-139805"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 27 · function

```
EMultiUserPutObjectErrorCode UE::MultiUserClientLibrary::Transform(MultiUserClient::EPutObjectErrorCode Data)
```

AST · строки 27–33

```
29 Операция — static_assert(static_cast<int32>(EMultiUserPutObjectErrorCode::UnresolvedStream) == static_cast<int32>(MultiUserClient::EPutObjectErrorCode::UnresolvedStream), "Update this code when making modification to the enums");
30 Операция — static_assert(static_cast<int32>(EMultiUserPutObjectErrorCode::MissingData) == static_cast<int32>(MultiUserClient::EPutObjectErrorCode::MissingData), "Update this code when making modification to the enums");
31 Операция — static_assert(static_cast<int32>(EMultiUserPutObjectErrorCode::Count) == static_cast<int32>(MultiUserClient::EPutObjectErrorCode::Count), "Update this code when making modification to the enums");
32 Возвращает static_cast<EMultiUserPutObjectErrorCode>(Data)
```

<a id="sym-139806"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 35 · function

```
FMultiUserChangeClientStreamResponse UE::MultiUserClientLibrary::Transform(MultiUserClient::FChangeClientStreamResponse Data)
```

AST · строки 35–56

```
37 Объявляет — FMultiUserChangeClientStreamResponse Response { Transform(Data.ErrorCode), MoveTemp(Data.AuthorityConflicts) };
39 Перебор — for (const TPair<FSoftObjectPath, MultiUserClient::EPutObjectErrorCode>& Pair : Data.SemanticErrors)
41   Вызывает Response.SemanticErrors.Add(Pair.Key, Transform(Pair.Value))
44 Перебор — for (const TPair<FSoftObjectPath, MultiUserClient::EChangeObjectFrequencyErrorCode>& Pair : Data.FrequencyErrors.ObjectErrors)
46   Вызывает Response.FrequencyErrors.ObjectErrors.Add(Pair.Key, Transform(Pair.Value))
49 Если (Data.FrequencyErrors.DefaultChangeErrorCode)
51   Записывает в Response.FrequencyErrors.DefaultChangeErrorCode значение Transform(*Data.FrequencyErrors.DefaultChangeErrorCode)
54 Записывает в Response.bFailedStreamCreation значение Data.bFailedStreamCreation
55 Возвращает Response
```

<a id="sym-139807"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 57 · function

```
FMultiUserChangeClientAuthorityResponse UE::MultiUserClientLibrary::Transform(MultiUserClient::FChangeClientAuthorityResponse Data)
```

AST · строки 57–60

```
59 Возвращает FMultiUserChangeClientAuthorityResponse{ Transform(Data.ErrorCode), MoveTemp(Data.RejectedObjects) }
```

<a id="sym-139808"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 61 · function

```
FMultiUserChangeClientReplicationResult UE::MultiUserClientLibrary::Transform(MultiUserClient::FChangeClientReplicationResult Data)
```

AST · строки 61–64

```
63 Возвращает { Transform(Data.StreamChangeResult), Transform(Data.AuthorityChangeResult) }
```

<a id="sym-139809"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 66 · function

```
MultiUserClient::EPropertyChangeType UE::MultiUserClientLibrary::Transform(EMultiUserPropertyChangeType Data)
```

AST · строки 66–70

```
68 Операция — static_assert(static_cast<int32>(MultiUserClient::EPropertyChangeType::Count) == 3, "Update this location if you changed the enum");
69 Возвращает static_cast<MultiUserClient::EPropertyChangeType>(Data)
```

<a id="sym-139810"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 71 · function

```
MultiUserClient::FPropertyChange UE::MultiUserClientLibrary::Transform(FMultiUserPropertyChange Data)
```

AST · строки 71–85

```
73 Объявляет — MultiUserClient::FPropertyChange Result { .ChangeType = Transform(MoveTemp(Data.ChangeType)) };
75 Если (!Data.Properties.IsEmpty())
77   Вызывает Result.Properties.Reserve(Data.Properties.Num())
78   Перебор — for (FConcertPropertyChainWrapper& Wrapper : Data.Properties)
80     Вызывает Result.Properties.Emplace(MoveTemp(Wrapper.PropertyChain))
84 Возвращает Result
```

<a id="sym-139811"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 87 · function

```
EConcertObjectReplicationMode UE::MultiUserClientLibrary::Transform(EMultiUserObjectReplicationMode Data)
```

AST · строки 87–93

```
89 Операция — static_assert(static_cast<int32>(EConcertObjectReplicationMode::Count) == 2, "Update this transform operation and its asserts.");
90 Операция — static_assert(static_cast<int32>(EConcertObjectReplicationMode::Realtime) == static_cast<int32>(EMultiUserObjectReplicationMode::Realtime));
91 Операция — static_assert(static_cast<int32>(EConcertObjectReplicationMode::SpecifiedRate) == static_cast<int32>(EMultiUserObjectReplicationMode::SpecifiedRate));
92 Возвращает static_cast<EConcertObjectReplicationMode>(Data)
```

<a id="sym-139812"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 95 · function

```
EMultiUserObjectReplicationMode UE::MultiUserClientLibrary::Transform(EConcertObjectReplicationMode Data)
```

AST · строки 95–101

```
97 Операция — static_assert(static_cast<int32>(EConcertObjectReplicationMode::Count) == 2, "Update this transform operation and its asserts.");
98 Операция — static_assert(static_cast<int32>(EConcertObjectReplicationMode::Realtime) == static_cast<int32>(EMultiUserObjectReplicationMode::Realtime));
99 Операция — static_assert(static_cast<int32>(EConcertObjectReplicationMode::SpecifiedRate) == static_cast<int32>(EMultiUserObjectReplicationMode::SpecifiedRate));
100 Возвращает static_cast<EMultiUserObjectReplicationMode>(Data)
```

<a id="sym-139813"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 103 · function

```
FConcertObjectReplicationSettings UE::MultiUserClientLibrary::Transform(const FMultiUserObjectReplicationSettings & Data)
```

AST · строки 103–106

```
105 Возвращает { Transform(Data.Mode), Data.ReplicationRate }
```

<a id="sym-139814"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 108 · function

```
FMultiUserObjectReplicationSettings UE::MultiUserClientLibrary::Transform(const FConcertObjectReplicationSettings & Data)
```

AST · строки 108–111

```
110 Возвращает { Transform(Data.ReplicationMode), Data.ReplicationRate }
```

<a id="sym-139815"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 113 · function

```
MultiUserClient::FChangeStreamRequest UE::MultiUserClientLibrary::Transform(FMultiUserChangeStreamRequest Data)
```

AST · строки 113–140

```
115 Объявляет — MultiUserClient::FChangeStreamRequest Result { .ObjectsToRemove = MoveTemp(Data.ObjectsToRemove) };
117 Если (!Data.PropertyChanges.IsEmpty())
119   Вызывает Result.PropertyChanges.Reserve(Data.PropertyChanges.Num())
120   Перебор — for (TPair<TObjectPtr<UObject>, FMultiUserPropertyChange>& Change : Data.PropertyChanges)
122     Вызывает Result.PropertyChanges.Emplace(Change.Key, Transform(MoveTemp(Change.Value)))
126 Объявляет — FMultiUserFrequencyChangeRequest& InFrequencyChanges = Data.FrequencyChanges;
127 Объявляет — FConcertReplication_ChangeStream_Frequency& OutFrequencyChanges = Result.FrequencyChanges;
128 Если (!InFrequencyChanges.IsEmpty())
130   Записывает в OutFrequencyChanges.Flags значение InFrequencyChanges.bChangeDefaults ? EConcertReplicationChangeFrequencyFlags::SetDefaults : EConcertReplicationChangeFrequencyFlags::None
131   Записывает в OutFrequencyChanges.NewDefaults значение Transform(InFrequencyChanges.NewDefaults)
132   Записывает в OutFrequencyChanges.OverridesToRemove значение MoveTemp(InFrequencyChanges.OverridesToRemove)
133   Вызывает Algo::Transform(InFrequencyChanges.OverridesToAdd, OutFrequencyChanges.OverridesToAdd, [](const TPair<FSoftObjectPath, FMultiUserObjectReplicationSettings>& Pair) { return TPair<FSoftObjectPath, FConcertObjectReplicationSettings>{ Pair.Key, Transform(Pair.Value) }; })
139 Возвращает Result
```

<a id="sym-139816"></a>

## UE::MultiUserClientLibrary::Transform::__anon7edecc9a0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 134 · function

```
UE::MultiUserClientLibrary::Transform::__anon7edecc9a0102(const TPair<FSoftObjectPath, FMultiUserObjectReplicationSettings>& Pair)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — []
135 Возвращает TPair<FSoftObjectPath, FConcertObjectReplicationSettings>{ Pair.Key, Transform(Pair.Value) }
```

<a id="sym-139817"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 141 · function

```
MultiUserClient::FChangeAuthorityRequest UE::MultiUserClientLibrary::Transform(FMultiUserChangeAuthorityRequest Data)
```

AST · строки 141–144

```
143 Возвращает { MoveTemp(Data.ObjectsToStartReplicating), MoveTemp(Data.ObjectToStopReplicating) }
```

<a id="sym-139818"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/Async/ChangeClientBlueprintParams.cpp, строка 145 · function

```
MultiUserClient::FChangeClientReplicationRequest UE::MultiUserClientLibrary::Transform(FMultiUserChangeClientReplicationRequest Data)
```

AST · строки 145–151

```
147 Возвращает { Data.StreamChangeRequest.IsEmpty() ? TOptional<MultiUserClient::FChangeStreamRequest>{} : Transform(MoveTemp(Data.StreamChangeRequest)), Data.AuthorityChangeRequest.IsEmpty() ? TOptional<MultiUserClient::FChangeAuthorityRequest>{} : Transform(MoveTemp(Data.AuthorityChangeRequest)), }
```

<a id="sym-139819"></a>

## UMultiUserReplicationRegistrationContextImpl::AddPropertiesToObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationRegistrationContextImpl.cpp, строка 11 · function

```
void UMultiUserReplicationRegistrationContextImpl::AddPropertiesToObject(UObject * Object,const TArray<FConcertPropertyChainWrapper> & PropertiesToAdd)
```

AST · строки 11–23

```
13 Ветка препроцессора — #if WITH_CONCERT
14   Если (Object && ensure(NativeContext))
16     Перебор — for (const FConcertPropertyChainWrapper& Wrapper : PropertiesToAdd)
18       Объявляет — FConcertPropertyChain Property = Wrapper.PropertyChain;
19       Вызывает NativeContext->AddPropertyTo(*Object, MoveTemp(Property))
```

<a id="sym-139820"></a>

## UMultiUserReplicationRegistrationContextImpl::AddAdditionalObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationRegistrationContextImpl.cpp, строка 25 · function

```
void UMultiUserReplicationRegistrationContextImpl::AddAdditionalObject(UObject * Object)
```

AST · строки 25–33

```
27 Ветка препроцессора — #if WITH_CONCERT
28   Если (Object && ensure(NativeContext))
30     Вызывает NativeContext->AddAdditionalObject(*Object)
```

<a id="sym-139821"></a>

## UMultiUserReplicationRegistrationContextImpl::AddPropertiesToObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationRegistrationContextImpl.h, строка 33 · prototype

```
void UMultiUserReplicationRegistrationContextImpl::AddPropertiesToObject(UObject * Object,const TArray<FConcertPropertyChainWrapper> & PropertiesToAdd)
```

[Разбор связанной реализации](symbols-0140.md#sym-139819)

Комментарий исходника

```
~ Begin IMultiUserReplicationRegistrationContext Interface
```

<a id="sym-139822"></a>

## UMultiUserReplicationRegistrationContextImpl::AddAdditionalObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationRegistrationContextImpl.h, строка 35 · prototype

```
void UMultiUserReplicationRegistrationContextImpl::AddAdditionalObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0140.md#sym-139820)

<a id="sym-139823"></a>

## UMultiUserReplicationSubsystem::IsReplicatingObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationSubsystem.cpp, строка 19 · function

```
bool UMultiUserReplicationSubsystem::IsReplicatingObject(const FGuid & ClientId,const FSoftObjectPath & ObjectPath) const
```

AST · строки 19–29

```
21 Ветка препроцессора — #if WITH_CONCERT
22   Объявляет — const UE::MultiUserClient::IMultiUserReplication* ReplicationInterface = IMultiUserClientModule::Get().GetReplication();
23   Если (ensureMsgf(ReplicationInterface, TEXT("We expected it to always be valid.")))
25     Возвращает ReplicationInterface->IsReplicatingObject(ClientId, ObjectPath)
28 Возвращает false
```

<a id="sym-139824"></a>

## UMultiUserReplicationSubsystem::GetObjectReplicationFrequency

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationSubsystem.cpp, строка 31 · function

```
bool UMultiUserReplicationSubsystem::GetObjectReplicationFrequency(const FGuid & ClientId,const FSoftObjectPath & ObjectPath,FMultiUserObjectReplicationSettings & OutFrequency)
```

AST · строки 31–52

```
33 Ветка препроцессора — #if WITH_CONCERT
34   Объявляет — const UE::MultiUserClient::IMultiUserReplication* ReplicationInterface = IMultiUserClientModule::Get().GetReplication();
35   Если (ensureMsgf(ReplicationInterface, TEXT("We expected it to always be valid.")))
37     Объявляет — const FConcertObjectReplicationMap* ObjectMap = ReplicationInterface->FindReplicationMapForClient(ClientId);
38     Если (!ObjectMap || !ObjectMap->HasProperties(ObjectPath))
40       Возвращает false
43     Объявляет — const FConcertStreamFrequencySettings* FrequencySettings = ReplicationInterface->FindReplicationFrequenciesForClient(ClientId);
44     Если (FrequencySettings)
46       Записывает в OutFrequency значение UE::MultiUserClientLibrary::Transform(FrequencySettings->GetSettingsFor(ObjectPath))
47       Возвращает true
51 Возвращает false
```

<a id="sym-139825"></a>

## UMultiUserReplicationSubsystem::GetPropertiesRegisteredToObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationSubsystem.cpp, строка 54 · function

```
TArray<FConcertPropertyChainWrapper> UMultiUserReplicationSubsystem::GetPropertiesRegisteredToObject(const FGuid & ClientId,const FSoftObjectPath & ObjectPath) const
```

AST · строки 54–81

```
56 Ветка препроцессора — #if WITH_CONCERT
57   Объявляет — const UE::MultiUserClient::IMultiUserReplication* ReplicationInterface = IMultiUserClientModule::Get().GetReplication();
58   Если (ensureMsgf(ReplicationInterface, TEXT("We expected it to always be valid.")))
60     Объявляет — const FConcertObjectReplicationMap* ObjectMap = ReplicationInterface->FindReplicationMapForClient(ClientId);
61     Если (!ObjectMap)
63       Возвращает {}
66     Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = ObjectMap->ReplicatedObjects.Find(ObjectPath);
67     Если (!ObjectInfo)
69       Возвращает {}
72     Объявляет — TArray<FConcertPropertyChainWrapper> Result;
73     Вызывает Algo::Transform(ObjectInfo->PropertySelection.ReplicatedProperties, Result, [](const FConcertPropertyChain& PropertyChain) { return FConcertPropertyChainWrapper{ PropertyChain }; })
77     Возвращает Result
80 Возвращает {}
```

<a id="sym-139826"></a>

## UMultiUserReplicationSubsystem::GetPropertiesRegisteredToObject::__anond341f1e20102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationSubsystem.cpp, строка 74 · function

```
UMultiUserReplicationSubsystem::GetPropertiesRegisteredToObject::__anond341f1e20102(const FConcertPropertyChain& PropertyChain)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — []
75 Возвращает FConcertPropertyChainWrapper{ PropertyChain }
```

<a id="sym-139827"></a>

## UMultiUserReplicationSubsystem::GetRegisteredObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationSubsystem.cpp, строка 83 · function

```
TArray<FSoftObjectPath> UMultiUserReplicationSubsystem::GetRegisteredObjects(const FGuid & ClientId) const
```

AST · строки 83–101

```
85 Ветка препроцессора — #if WITH_CONCERT
86   Объявляет — const UE::MultiUserClient::IMultiUserReplication* ReplicationInterface = IMultiUserClientModule::Get().GetReplication();
87   Если (ensureMsgf(ReplicationInterface, TEXT("We expected it to always be valid.")))
89     Объявляет — const FConcertObjectReplicationMap* ObjectMap = ReplicationInterface->FindReplicationMapForClient(ClientId);
90     Если (!ObjectMap)
92       Возвращает {}
95     Объявляет — TArray<FSoftObjectPath> Result;
96     Вызывает ObjectMap->ReplicatedObjects.GenerateKeyArray(Result)
97     Возвращает Result
100 Возвращает {}
```

<a id="sym-139828"></a>

## UMultiUserReplicationSubsystem::GetReplicatedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationSubsystem.cpp, строка 103 · function

```
TArray<FSoftObjectPath> UMultiUserReplicationSubsystem::GetReplicatedObjects(const FGuid & ClientId) const
```

AST · строки 103–127

```
105 Ветка препроцессора — #if WITH_CONCERT
106   Объявляет — const UE::MultiUserClient::IMultiUserReplication* ReplicationInterface = IMultiUserClientModule::Get().GetReplication();
107   Если (ensureMsgf(ReplicationInterface, TEXT("We expected it to always be valid.")))
109     Объявляет — const FConcertObjectReplicationMap* ObjectMap = ReplicationInterface->FindReplicationMapForClient(ClientId);
110     Если (!ObjectMap)
112       Возвращает {}
115     Объявляет — TArray<FSoftObjectPath> Result;
116     Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& Pair : ObjectMap->ReplicatedObjects)
118       Если (ReplicationInterface->IsReplicatingObject(ClientId, Pair.Key))
120         Вызывает Result.Add(Pair.Key)
123     Возвращает Result
126 Возвращает {}
```

<a id="sym-139829"></a>

## UMultiUserReplicationSubsystem::GetOwningOfflineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationSubsystem.cpp, строка 129 · function

```
TArray<FGuid> UMultiUserReplicationSubsystem::GetOwningOfflineClients(const FSoftObjectPath & ObjectPath) const
```

AST · строки 129–149

```
131 Объявляет — TArray<FGuid> Result;
133 Ветка препроцессора — #if WITH_CONCERT
134   Объявляет — UE::MultiUserClient::IMultiUserReplication* ReplicationInterface = IMultiUserClientModule::Get().GetReplication();
135   Если (ensureMsgf(ReplicationInterface, TEXT("We expected it to always be valid.")))
137     Вызывает ReplicationInterface->ForEachOfflineClient([&ObjectPath, &Result](const UE::MultiUserClient::IOfflineReplicationClient& Client) { if (Client.GetPredictedStream().ReplicationMap.HasProperties(ObjectPath)) { Result.Emplace(Client.GetLastAssociatedEndpoint()); } return EBreakBehavior::Continue; })
148 Возвращает Result
```

<a id="sym-139830"></a>

## UMultiUserReplicationSubsystem::GetOwningOfflineClients::__anond341f1e20202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationSubsystem.cpp, строка 138 · function

```
UMultiUserReplicationSubsystem::GetOwningOfflineClients::__anond341f1e20202(const UE::MultiUserClient::IOfflineReplicationClient& Client)
```

Лямбда AST · строки 138–144

```
137 Захват лямбды — [&ObjectPath, &Result]
139 Если (Client.GetPredictedStream().ReplicationMap.HasProperties(ObjectPath))
141   Вызывает Result.Emplace(Client.GetLastAssociatedEndpoint())
143 Возвращает EBreakBehavior::Continue
```

<a id="sym-139831"></a>

## UMultiUserReplicationSubsystem::GetOfflineClientIds

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationSubsystem.cpp, строка 151 · function

```
TArray<FGuid> UMultiUserReplicationSubsystem::GetOfflineClientIds() const
```

AST · строки 151–168

```
153 Объявляет — TArray<FGuid> Clients;
155 Ветка препроцессора — #if WITH_CONCERT
156   Объявляет — UE::MultiUserClient::IMultiUserReplication* ReplicationInterface = IMultiUserClientModule::Get().GetReplication();
157   Если (ensureMsgf(ReplicationInterface, TEXT("We expected it to always be valid.")))
159     Вызывает ReplicationInterface->ForEachOfflineClient([&Clients](const UE::MultiUserClient::IOfflineReplicationClient& Client) { Clients.Add(Client.GetLastAssociatedEndpoint()); return EBreakBehavior::Continue; })
167 Возвращает Clients
```

<a id="sym-139832"></a>

## UMultiUserReplicationSubsystem::GetOfflineClientIds::__anond341f1e20302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationSubsystem.cpp, строка 160 · function

```
UMultiUserReplicationSubsystem::GetOfflineClientIds::__anond341f1e20302(const UE::MultiUserClient::IOfflineReplicationClient& Client)
```

Лямбда AST · строки 160–163

```
159 Захват лямбды — [&Clients]
161 Вызывает Clients.Add(Client.GetLastAssociatedEndpoint())
162 Возвращает EBreakBehavior::Continue
```

<a id="sym-139833"></a>

## UMultiUserReplicationSubsystem::Initialize

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationSubsystem.cpp, строка 170 · function

```
void UMultiUserReplicationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 170–187

```
172 Вызывает Super::Initialize(Collection)
174 Ветка препроцессора — #if WITH_CONCERT
175   Объявляет — UE::MultiUserClient::IMultiUserReplication* ReplicationInterface = IMultiUserClientModule::Get().GetReplication();
176   Если (ensureMsgf(ReplicationInterface, TEXT("We expected it to always be valid.")))
178     Записывает в UObjectAdapter значение MakeShared<UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer>()
179     Вызывает ReplicationInterface->RegisterReplicationDiscoverer(UObjectAdapter.ToSharedRef())
181     Вызывает ReplicationInterface->OnStreamServerStateChanged().AddUObject(this, &UMultiUserReplicationSubsystem::BroadcastStreamsChanged)
182     Вызывает ReplicationInterface->OnAuthorityServerStateChanged().AddUObject(this, &UMultiUserReplicationSubsystem::BroadcastAuthorityChanged)
183     Вызывает ReplicationInterface->OnOfflineClientsChanged().AddUObject(this, &UMultiUserReplicationSubsystem::BroadcastOfflineClientsChanged)
184     Вызывает ReplicationInterface->OnOfflineClientContentChanged().AddUObject(this, &UMultiUserReplicationSubsystem::BroadcastOfflineClientContentChanged)
```

<a id="sym-139834"></a>

## UMultiUserReplicationSubsystem::Deinitialize

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/MultiUserReplicationSubsystem.cpp, строка 189 · function

```
void UMultiUserReplicationSubsystem::Deinitialize()
```

AST · строки 189–208

```
191 Вызывает Super::Deinitialize()
193 Ветка препроцессора — #if WITH_CONCERT
194   Если (IMultiUserClientModule::IsAvailable())
196     Объявляет — UE::MultiUserClient::IMultiUserReplication* ReplicationInterface = IMultiUserClientModule::Get().GetReplication();
197     Если (ensureMsgf(ReplicationInterface, TEXT("We expected it to always be valid.")))
199       Вызывает ReplicationInterface->RemoveReplicationDiscoverer(UObjectAdapter.ToSharedRef())
200       Вызывает UObjectAdapter.Reset()
202       Вызывает ReplicationInterface->OnStreamServerStateChanged().RemoveAll(this)
203       Вызывает ReplicationInterface->OnAuthorityServerStateChanged().RemoveAll(this)
204       Вызывает ReplicationInterface->OnOfflineClientsChanged().RemoveAll(this)
```

<a id="sym-139835"></a>

## UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::FUObjectAdapterReplicationDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/UObjectAdaperReplicationDiscoverer.cpp, строка 14 · function

```
UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::FUObjectAdapterReplicationDiscoverer()
```

AST · строки 14–17

```
16 Записывает в Context значение NewObject<UMultiUserReplicationRegistrationContextImpl>(GetTransientPackage(), NAME_None, RF_Transient)
```

<a id="sym-139836"></a>

## UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::DiscoverReplicationSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/UObjectAdaperReplicationDiscoverer.cpp, строка 19 · function

```
void UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::DiscoverReplicationSettings(const MultiUserClient::FReplicationDiscoveryParams & Params)
```

AST · строки 19–32

```
21 Если (Params.ExtendedObject.Implements<UMultiUserReplicationRegistration>() && ensureMsgf(Context, TEXT("Was it GC'ed even though it is not supposed to have been?")))
26   Объявляет — const TGuardValue ScriptExecutionGuard(GAllowActorScriptExecutionInEditor, true);
28   Объявляет — const TGuardValue NativeContextGuard(Context->NativeContext, &Params.Context);
30   Вызывает IMultiUserReplicationRegistration::Execute_DiscoverReplicationSettings(&Params.ExtendedObject, { Params.EndpointId, Context })
```

<a id="sym-139837"></a>

## UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::AddReferencedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/UObjectAdaperReplicationDiscoverer.cpp, строка 34 · function

```
void UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Collector.AddReferencedObject(Context)
```

<a id="sym-139838"></a>

## UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::GetReferencerName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/UObjectAdaperReplicationDiscoverer.cpp, строка 39 · function

```
FString UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FUObjectAdapterReplicationDiscoverer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает TEXT("FUObjectAdapterReplicationDiscoverer")
```

<a id="sym-139839"></a>

## UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::FUObjectAdapterReplicationDiscoverer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/UObjectAdapterReplicationDiscoverer.h, строка 23 · prototype

```
UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::FUObjectAdapterReplicationDiscoverer()
```

[Разбор связанной реализации](symbols-0140.md#sym-139835)

<a id="sym-139840"></a>

## UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::DiscoverReplicationSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/UObjectAdapterReplicationDiscoverer.h, строка 26 · prototype

```
void UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::DiscoverReplicationSettings(const MultiUserClient::FReplicationDiscoveryParams & Params)
```

[Разбор связанной реализации](symbols-0140.md#sym-139836)

Комментарий исходника

```
~ Begin IReplicationDiscovery Interface
```

<a id="sym-139841"></a>

## UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::AddReferencedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/UObjectAdapterReplicationDiscoverer.h, строка 30 · prototype

```
void UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0140.md#sym-139837)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-139842"></a>

## UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::GetReferencerName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Private/Replication/UObjectAdapterReplicationDiscoverer.h, строка 31 · prototype

```
FString UE::MultiUserClientLibrary::FUObjectAdapterReplicationDiscoverer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139838)

<a id="sym-139843"></a>

## FMultiUserClientDisplayInfo::FMultiUserClientDisplayInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Data/MultiUserClientDisplayInfo.h, строка 18 · prototype

```
FMultiUserClientDisplayInfo::FMultiUserClientDisplayInfo()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-139844"></a>

## FMultiUserClientDisplayInfo::FMultiUserClientDisplayInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Data/MultiUserClientDisplayInfo.h, строка 19 · function

```
FMultiUserClientDisplayInfo::FMultiUserClientDisplayInfo(const FConcertClientInfo & ClientInfo)
```

AST · строки 19–21

```
20 Инициализирует — : DisplayName(ClientInfo.DisplayName)
21 Пустое тело функции.
```

<a id="sym-139845"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPackageSavedSignature,FName,PackageName)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageSavedSignature,FName,PackageName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-139846"></a>

## FMultiUserClientInfo::FMultiUserClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 48 · prototype

```
FMultiUserClientInfo::FMultiUserClientInfo()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-139847"></a>

## FMultiUserClientInfo::FMultiUserClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 50 · prototype

```
FMultiUserClientInfo::FMultiUserClientInfo(const FConcertSessionClientInfo & ClientInfo)
```

[Разбор связанной реализации](symbols-0140.md#sym-139749)

<a id="sym-139848"></a>

## FMultiUserClientInfo::FMultiUserClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 51 · prototype

```
FMultiUserClientInfo::FMultiUserClientInfo(const FGuid & ClientId,const FConcertClientInfo & ClientInfo)
```

[Разбор связанной реализации](symbols-0140.md#sym-139750)

<a id="sym-139849"></a>

## UE::MultiUserClientLibrary::ConvertClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 189 · prototype

```
FMultiUserClientInfo UE::MultiUserClientLibrary::ConvertClientInfo(const FGuid & ClientEndpointId,const FConcertClientInfo & ClientInfo)
```

[Разбор связанной реализации](symbols-0140.md#sym-139743)

<a id="sym-139850"></a>

## UE::MultiUserClientLibrary::ConvertConnectionError

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 190 · prototype

```
FMultiUserConnectionError UE::MultiUserClientLibrary::ConvertConnectionError(FConcertConnectionError Error)
```

[Разбор связанной реализации](symbols-0140.md#sym-139744)

<a id="sym-139851"></a>

## UE::MultiUserClientLibrary::ModifyClientConfig

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 191 · prototype

```
UConcertClientConfig * UE::MultiUserClientLibrary::ModifyClientConfig(const FMultiUserClientConfig & InClientConfig)
```

[Разбор связанной реализации](symbols-0140.md#sym-139745)

<a id="sym-139852"></a>

## UE::MultiUserClientLibrary::ConvertConnectionStatus

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 192 · prototype

```
EMultiUserConnectionStatus UE::MultiUserClientLibrary::ConvertConnectionStatus(EConcertConnectionStatus ConnectionStatus)
```

[Разбор связанной реализации](symbols-0140.md#sym-139746)

<a id="sym-139853"></a>

## UE::MultiUserClientLibrary::ConvertSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 193 · prototype

```
FMultiUserSessionInfo UE::MultiUserClientLibrary::ConvertSessionInfo(const FConcertSessionInfo & InSessionInfo,const FConcertServerInfo & InServerInfo)
```

[Разбор связанной реализации](symbols-0140.md#sym-139747)

<a id="sym-139854"></a>

## UE::MultiUserClientLibrary::ConvertClientStatus

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 194 · prototype

```
EMultiUserClientStatus UE::MultiUserClientLibrary::ConvertClientStatus(EConcertClientStatus Status)
```

[Разбор связанной реализации](symbols-0140.md#sym-139748)

<a id="sym-139855"></a>

## UMultiUserClientStatics::SetMultiUserPresenceEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 207 · prototype

```
void UMultiUserClientStatics::SetMultiUserPresenceEnabled(const bool IsEnabled=true)
```

[Разбор связанной реализации](symbols-0140.md#sym-139752)

Комментарий исходника

```
Set whether presence is currently enabled and should be shown (unless hidden by other settings)
```

<a id="sym-139856"></a>

## UMultiUserClientStatics::SetMultiUserPresenceVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 211 · prototype

```
void UMultiUserClientStatics::SetMultiUserPresenceVisibility(const FString & Name,bool Visibility,bool PropagateToAll=false)
```

[Разбор связанной реализации](symbols-0140.md#sym-139753)

Комментарий исходника

```
Set Presence Actor Visibility by display name
```

<a id="sym-139857"></a>

## UMultiUserClientStatics::SetMultiUserPresenceVisibilityById

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 215 · prototype

```
void UMultiUserClientStatics::SetMultiUserPresenceVisibilityById(const FGuid & ClientEndpointId,bool Visibility,bool PropagateToAll=false)
```

[Разбор связанной реализации](symbols-0140.md#sym-139754)

Комментарий исходника

```
Set Presence Actor Visibility by client id
```

<a id="sym-139858"></a>

## UMultiUserClientStatics::GetMultiUserPresenceTransform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 219 · prototype

```
FTransform UMultiUserClientStatics::GetMultiUserPresenceTransform(const FGuid & ClientEndpointId)
```

[Разбор связанной реализации](symbols-0140.md#sym-139755)

Комментарий исходника

```
Get the Presence Actor transform for the specified client endpoint id or identity if the client isn't found
```

<a id="sym-139859"></a>

## UMultiUserClientStatics::JumpToMultiUserPresence

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 223 · prototype

```
void UMultiUserClientStatics::JumpToMultiUserPresence(const FString & OtherUserName,FTransform TransformOffset)
```

[Разбор связанной реализации](symbols-0140.md#sym-139756)

Комментарий исходника

```
Teleport to another Multi-User user's presence.
```

<a id="sym-139860"></a>

## UMultiUserClientStatics::UpdateWorkspaceModifiedPackages

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 227 · prototype

```
void UMultiUserClientStatics::UpdateWorkspaceModifiedPackages()
```

[Разбор связанной реализации](symbols-0140.md#sym-139757)

Комментарий исходника

```
Update Multi-User Workspace Modified Packages to be in sync for source control submission.
```

<a id="sym-139861"></a>

## UMultiUserClientStatics::PersistMultiUserSessionChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 231 · prototype

```
void UMultiUserClientStatics::PersistMultiUserSessionChanges()
```

[Разбор связанной реализации](symbols-0140.md#sym-139758)

Комментарий исходника

```
Persist the session changes and prepare the files for source control submission.
```

<a id="sym-139862"></a>

## UMultiUserClientStatics::PersistSpecifiedPackages

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 235 · prototype

```
void UMultiUserClientStatics::PersistSpecifiedPackages(const TArray<FName> & PackagesToPersist)
```

[Разбор связанной реализации](symbols-0140.md#sym-139759)

Комментарий исходника

```
Persist the specified sessions changes using source control.
```

<a id="sym-139863"></a>

## UMultiUserClientStatics::GatherSessionChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 239 · prototype

```
TArray<FName> UMultiUserClientStatics::GatherSessionChanges(bool IgnorePersisted=true)
```

[Разбор связанной реализации](symbols-0140.md#sym-139760)

Комментарий исходника

```
Get the list of packages that have changed since the last persist unless ignore persisted is false.
```

<a id="sym-139864"></a>

## UMultiUserClientStatics::GetConcertSyncDatabase

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 243 · prototype

```
UMultiUserClientSyncDatabase * UMultiUserClientStatics::GetConcertSyncDatabase()
```

[Разбор связанной реализации](symbols-0140.md#sym-139761)

Комментарий исходника

```
Get the proxy object for the sync database.
```

<a id="sym-139865"></a>

## UMultiUserClientStatics::GetLocalMultiUserClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 247 · prototype

```
FMultiUserClientInfo UMultiUserClientStatics::GetLocalMultiUserClientInfo()
```

[Разбор связанной реализации](symbols-0140.md#sym-139764)

Комментарий исходника

```
Get the local ClientInfo. Works when not connected to a session.
```

<a id="sym-139866"></a>

## UMultiUserClientStatics::GetMultiUserSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 251 · prototype

```
FMultiUserSessionInfo UMultiUserClientStatics::GetMultiUserSessionInfo()
```

[Разбор связанной реализации](symbols-0140.md#sym-139765)

Комментарий исходника

```
Get the current SessionInfo. Works when not connected to a session, but returns an empty session info.
```

<a id="sym-139867"></a>

## UMultiUserClientStatics::GetMultiUserClientInfoByName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 255 · prototype

```
bool UMultiUserClientStatics::GetMultiUserClientInfoByName(const FString & ClientName,FMultiUserClientInfo & ClientInfo)
```

[Разбор связанной реализации](symbols-0140.md#sym-139767)

Комментарий исходника

```
Get the ClientInfo for any Multi-User participant by name. The local user is found even when not connected to a session. Returns false is no client was found.
```

<a id="sym-139868"></a>

## UMultiUserClientStatics::GetRemoteMultiUserClientInfos

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 259 · prototype

```
bool UMultiUserClientStatics::GetRemoteMultiUserClientInfos(TArray<FMultiUserClientInfo> & ClientInfos)
```

[Разбор связанной реализации](symbols-0140.md#sym-139768)

Комментарий исходника

```
Get ClientInfos of current Multi-User participants except for the local user. Returns false is no remote clients were found.
```

<a id="sym-139869"></a>

## UMultiUserClientStatics::ConfigureMultiUserClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 263 · prototype

```
bool UMultiUserClientStatics::ConfigureMultiUserClient(const FMultiUserClientConfig & ClientConfig)
```

[Разбор связанной реализации](symbols-0140.md#sym-139769)

Комментарий исходника

```
Configure the Multi-User client.
```

<a id="sym-139870"></a>

## UMultiUserClientStatics::StartMultiUserDefaultConnection

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 267 · prototype

```
bool UMultiUserClientStatics::StartMultiUserDefaultConnection()
```

[Разбор связанной реализации](symbols-0140.md#sym-139770)

Комментарий исходника

```
Start the Multi-User default connection process.
```

<a id="sym-139871"></a>

## UMultiUserClientStatics::GetLastMultiUserConnectionError

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 271 · prototype

```
FMultiUserConnectionError UMultiUserClientStatics::GetLastMultiUserConnectionError()
```

[Разбор связанной реализации](symbols-0140.md#sym-139771)

Комментарий исходника

```
Get the last Multi-User connection error that happened, if any
```

<a id="sym-139872"></a>

## UMultiUserClientStatics::GetMultiUserConnectionStatusDetail

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 275 · prototype

```
EMultiUserConnectionStatus UMultiUserClientStatics::GetMultiUserConnectionStatusDetail()
```

[Разбор связанной реализации](symbols-0140.md#sym-139772)

Комментарий исходника

```
Get Multi-User connection status.
```

<a id="sym-139873"></a>

## UMultiUserClientStatics::GetMultiUserConnectionStatus

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserClientStatics.h, строка 279 · prototype

```
bool UMultiUserClientStatics::GetMultiUserConnectionStatus()
```

[Разбор связанной реализации](symbols-0140.md#sym-139773)

Комментарий исходника

```
Get Multi-User connection status.
```

<a id="sym-139874"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnSessionConnected)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionConnected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-139875"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnSessionDisconnected)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionDisconnected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-139876"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 19 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnSessionClientChanged,EMultiUserClientStatus,Status,const FMultiUserClientInfo &,ClientInfo)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionClientChanged,EMultiUserClientStatus,Status,const FMultiUserClientInfo &,ClientInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-139877"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 29 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FCustomEventHandler,FMultiUserBlueprintEventData,Data)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FCustomEventHandler,FMultiUserBlueprintEventData,Data). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-139878"></a>

## UMultiUserSubsystem::Initialize

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 36 · prototype

```
void UMultiUserSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0140.md#sym-139785)

<a id="sym-139879"></a>

## UMultiUserSubsystem::Deinitialize

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 37 · prototype

```
void UMultiUserSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0140.md#sym-139786)

<a id="sym-139880"></a>

## UMultiUserSubsystem::IsConnectedToSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 60 · prototype

```
bool UMultiUserSubsystem::IsConnectedToSession() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139791)

Комментарий исходника

```
Returns true if we are currently in a session.
```

<a id="sym-139881"></a>

## UMultiUserSubsystem::GetLocalClientId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 67 · prototype

```
bool UMultiUserSubsystem::GetLocalClientId(FGuid & OutClientId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139792)

Комментарий исходника

```
If connected to a session, gets the endpoint identifiers of client corresponding to the local editor instance.
@return Whether OutClientId contains a valid identifiers.
```

<a id="sym-139882"></a>

## UMultiUserSubsystem::GetRemoteClientIds

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 73 · prototype

```
bool UMultiUserSubsystem::GetRemoteClientIds(TArray<FGuid> & OutRemoteClientIds)
```

[Разбор связанной реализации](symbols-0140.md#sym-139793)

Комментарий исходника

```
If connected to a session, gets the endpoint identifiers of all remote clients.
@return Whether OutRemoteClientIds contains the remote client endpoint identifiers.
```

<a id="sym-139883"></a>

## UMultiUserSubsystem::K2_SendCustomEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 82 · prototype

```
void UMultiUserSubsystem::K2_SendCustomEvent(const int32 & EventData)
```

[Разбор связанной реализации](symbols-0140.md#sym-139787)

Комментарий исходника

```
Send a custom event message over multi-user.  If you a not in an active session, this function does nothing and only
reports and warning to the output log.

@param EventData			The event data to send. This must be the same type of UScriptStruct expected by the receivers on the registered handler.
```

<a id="sym-139884"></a>

## UMultiUserSubsystem::DECLARE_FUNCTION

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 84 · prototype

```
UMultiUserSubsystem::DECLARE_FUNCTION(execK2_SendCustomEvent)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-139885"></a>

## UMultiUserSubsystem::K2_ExtractEventData

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 93 · prototype

```
void UMultiUserSubsystem::K2_ExtractEventData(FMultiUserBlueprintEventData & EventData,int32 & StructOut)
```

[Разбор связанной реализации](symbols-0140.md#sym-139789)

Комментарий исходника

```
Extract event message data. Given a MultiUserBlueprintEventData extract the message contents and put it into the desired
struct.  The struct must match the target type.

@param StructOut	   The a reference to the structure that will receive the data.
```

<a id="sym-139886"></a>

## UMultiUserSubsystem::DECLARE_FUNCTION

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 95 · prototype

```
UMultiUserSubsystem::DECLARE_FUNCTION(execK2_ExtractEventData)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-139887"></a>

## UMultiUserSubsystem::RegisterCustomEventHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 106 · prototype

```
bool UMultiUserSubsystem::RegisterCustomEventHandler(const UStruct * EventType,FCustomEventHandler InEventHandler)
```

[Разбор связанной реализации](symbols-0140.md#sym-139795)

Комментарий исходника

```
Register an event handler for the given type. Only one handler per type is allowed. You should register your handler
on session connected and remove the handler when the session disconnects.

@param EventType   The struct type that we support handling.

@return true if the type handler was accepted.
```

<a id="sym-139888"></a>

## UMultiUserSubsystem::UnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 116 · prototype

```
bool UMultiUserSubsystem::UnregisterCustomEventHandler(const UStruct * EventType)
```

[Разбор связанной реализации](symbols-0140.md#sym-139796)

Комментарий исходника

```
Unregister an event handler for the given type.

@param EventType   The struct type that we support handling.

@return true if the type handler was successfully unregistered.
```

<a id="sym-139889"></a>

## UMultiUserSubsystem::DispatchEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 119 · prototype

```
void UMultiUserSubsystem::DispatchEvent(const FConcertBlueprintEvent & InEvent)
```

[Разбор связанной реализации](symbols-0140.md#sym-139797)

Комментарий исходника

```
Public interface to send the event to the registered blueprint handler.
```

<a id="sym-139890"></a>

## UMultiUserSubsystem::SendCustomEvent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/MultiUserSubsystem.h, строка 125 · prototype

```
void UMultiUserSubsystem::SendCustomEvent(const FConcertBlueprintEvent & EventData)
```

[Разбор связанной реализации](symbols-0140.md#sym-139794)

Комментарий исходника

```
Internal send custom event message.
```

<a id="sym-139891"></a>

## UChangeClientAsyncAction::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientAsyncAction.h, строка 19 · prototype

```
UChangeClientAsyncAction::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnChangeOperationCompleted,const FMultiUserChangeClientReplicationResult &,Response)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChangeOperationCompleted,const FMultiUserChangeClientReplicationResult &,Response). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-139892"></a>

## UChangeClientAsyncAction::ChangeClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientAsyncAction.h, строка 36 · prototype

```
UChangeClientAsyncAction * UChangeClientAsyncAction::ChangeClient(const FGuid & ClientId,FMultiUserChangeClientReplicationRequest Request)
```

[Разбор связанной реализации](symbols-0140.md#sym-139798)

Комментарий исходника

```
Allows changing of a client's stream and authority.

A stream is a mapping of objects to properties, i.e. registered objects. 
A client must request to take authority over objects they have registered previously.
If there is no conflict with other clients, the server approves the request and the client starts replicating automatically.

@param ClientId The client for which this request is to be sent; can be the local or a remote client.
@param Request The request specifying a change to stream, authority, or both.
```

<a id="sym-139893"></a>

## UChangeClientAsyncAction::Activate

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientAsyncAction.h, строка 39 · prototype

```
void UChangeClientAsyncAction::Activate()
```

[Разбор связанной реализации](symbols-0140.md#sym-139799)

Комментарий исходника

```
~ Begin UBlueprintAsyncActionBase Interface
```

<a id="sym-139894"></a>

## FMultiUserFrequencyChangeRequest::IsEmpty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 158 · function

```
bool FMultiUserFrequencyChangeRequest::IsEmpty() const
```

AST · строки 158–158

```
158 Возвращает OverridesToRemove.IsEmpty() && OverridesToAdd.IsEmpty() && !bChangeDefaults
```

<a id="sym-139895"></a>

## FMultiUserChangeStreamRequest::IsEmpty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 179 · function

```
bool FMultiUserChangeStreamRequest::IsEmpty() const
```

AST · строки 179–179

```
179 Возвращает PropertyChanges.IsEmpty() && ObjectsToRemove.IsEmpty() && FrequencyChanges.IsEmpty()
```

<a id="sym-139896"></a>

## FMultiUserChangeAuthorityRequest::IsEmpty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 196 · function

```
bool FMultiUserChangeAuthorityRequest::IsEmpty() const
```

AST · строки 196–196

```
196 Возвращает ObjectsToStartReplicating.IsEmpty() && ObjectToStopReplicating.IsEmpty()
```

<a id="sym-139897"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 336 · prototype

```
EMultiUserChangeStreamOperationResult UE::MultiUserClientLibrary::Transform(MultiUserClient::EChangeStreamOperationResult Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139802)

<a id="sym-139898"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 337 · prototype

```
EMultiUserChangeAuthorityOperationResult UE::MultiUserClientLibrary::Transform(MultiUserClient::EChangeAuthorityOperationResult Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139803)

<a id="sym-139899"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 338 · prototype

```
EMultiUserChangeFrequencyErrorCode UE::MultiUserClientLibrary::Transform(MultiUserClient::EChangeObjectFrequencyErrorCode Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139804)

<a id="sym-139900"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 339 · prototype

```
EMultiUserPutObjectErrorCode UE::MultiUserClientLibrary::Transform(MultiUserClient::EPutObjectErrorCode Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139805)

<a id="sym-139901"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 341 · prototype

```
FMultiUserChangeClientStreamResponse UE::MultiUserClientLibrary::Transform(MultiUserClient::FChangeClientStreamResponse Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139806)

<a id="sym-139902"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 342 · prototype

```
FMultiUserChangeClientAuthorityResponse UE::MultiUserClientLibrary::Transform(MultiUserClient::FChangeClientAuthorityResponse Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139807)

<a id="sym-139903"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 343 · prototype

```
FMultiUserChangeClientReplicationResult UE::MultiUserClientLibrary::Transform(MultiUserClient::FChangeClientReplicationResult Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139808)

<a id="sym-139904"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 345 · prototype

```
MultiUserClient::EPropertyChangeType UE::MultiUserClientLibrary::Transform(EMultiUserPropertyChangeType Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139809)

<a id="sym-139905"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 346 · prototype

```
MultiUserClient::FPropertyChange UE::MultiUserClientLibrary::Transform(FMultiUserPropertyChange Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139810)

<a id="sym-139906"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 348 · prototype

```
EConcertObjectReplicationMode UE::MultiUserClientLibrary::Transform(EMultiUserObjectReplicationMode Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139811)

<a id="sym-139907"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 349 · prototype

```
EMultiUserObjectReplicationMode UE::MultiUserClientLibrary::Transform(EConcertObjectReplicationMode Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139812)

<a id="sym-139908"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 350 · prototype

```
FConcertObjectReplicationSettings UE::MultiUserClientLibrary::Transform(const FMultiUserObjectReplicationSettings & Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139813)

<a id="sym-139909"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 351 · prototype

```
FMultiUserObjectReplicationSettings UE::MultiUserClientLibrary::Transform(const FConcertObjectReplicationSettings & Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139814)

<a id="sym-139910"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 353 · prototype

```
MultiUserClient::FChangeStreamRequest UE::MultiUserClientLibrary::Transform(FMultiUserChangeStreamRequest Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139815)

<a id="sym-139911"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 354 · prototype

```
MultiUserClient::FChangeAuthorityRequest UE::MultiUserClientLibrary::Transform(FMultiUserChangeAuthorityRequest Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139817)

<a id="sym-139912"></a>

## UE::MultiUserClientLibrary::Transform

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/Async/ChangeClientBlueprintParams.h, строка 355 · prototype

```
MultiUserClient::FChangeClientReplicationRequest UE::MultiUserClientLibrary::Transform(FMultiUserChangeClientReplicationRequest Data)
```

[Разбор связанной реализации](symbols-0140.md#sym-139818)

<a id="sym-139913"></a>

## IMultiUserReplicationRegistration::DiscoverReplicationSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/IMultiUserReplicationRegistration.h, строка 48 · prototype

```
void IMultiUserReplicationRegistration::DiscoverReplicationSettings(const FMultiUserReplicationRegistrationParams & Params)
```

Явное объявление · строки 48–48

```
48 Событие IMultiUserReplicationRegistration::DiscoverReplicationSettings допускает переопределение в Blueprint. Нативная точка реализации — DiscoverReplicationSettings_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-139914"></a>

## IMultiUserReplicationRegistrationContext::AddPropertiesToObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/IMultiUserReplicationRegistrationContext.h, строка 35 · prototype

```
void IMultiUserReplicationRegistrationContext::AddPropertiesToObject(UObject * Object,const TArray<FConcertPropertyChainWrapper> & PropertiesToAdd)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139915"></a>

## IMultiUserReplicationRegistrationContext::AddAdditionalObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/IMultiUserReplicationRegistrationContext.h, строка 46 · prototype

```
void IMultiUserReplicationRegistrationContext::AddAdditionalObject(UObject * Object)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-139916"></a>

## UMultiUserReplicationSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 25 · prototype

```
UMultiUserReplicationSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnServerStateChanged,const FGuid &,EndpointId)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnServerStateChanged,const FGuid &,EndpointId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-139917"></a>

## UMultiUserReplicationSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 26 · prototype

```
UMultiUserReplicationSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnOfflineClientsChanged)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOfflineClientsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-139918"></a>

## UMultiUserReplicationSubsystem::IsReplicatingObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 34 · prototype

```
bool UMultiUserReplicationSubsystem::IsReplicatingObject(const FGuid & ClientId,const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139823)

Комментарий исходника

```
@return Whether the client is replicating the object.
@note An object can be registered but not replicated.
@see UMultiUserSubsystem::GetLocalClientId and UMultiUserSubsystem::GetRemoteClientIds
```

<a id="sym-139919"></a>

## UMultiUserReplicationSubsystem::GetObjectReplicationFrequency

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 42 · prototype

```
bool UMultiUserReplicationSubsystem::GetObjectReplicationFrequency(const FGuid & ClientId,const FSoftObjectPath & ObjectPath,FMultiUserObjectReplicationSettings & OutFrequency)
```

[Разбор связанной реализации](symbols-0140.md#sym-139824)

Комментарий исходника

```
@return Whether OutFrequency was modified.
@note An object can be registered but not replicated.
@see UMultiUserSubsystem::GetLocalClientId and UMultiUserSubsystem::GetRemoteClientIds
```

<a id="sym-139920"></a>

## UMultiUserReplicationSubsystem::GetPropertiesRegisteredToObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 50 · prototype

```
TArray<FConcertPropertyChainWrapper> UMultiUserReplicationSubsystem::GetPropertiesRegisteredToObject(const FGuid & ClientId,const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139825)

Комментарий исходника

```
@return The properties the client has registered for replication for the object.
@note An object can be registered but not replicated. Use IsReplicatingObject to find out whether the client is replicating the returned properties.
@see UMultiUserSubsystem::GetLocalClientId and UMultiUserSubsystem::GetRemoteClientIds.
```

<a id="sym-139921"></a>

## UMultiUserReplicationSubsystem::GetRegisteredObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 67 · prototype

```
TArray<FSoftObjectPath> UMultiUserReplicationSubsystem::GetRegisteredObjects(const FGuid & ClientId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139827)

Комментарий исходника

```
Gets the objects the online or offline client has registered with the server.

Just because an object is returned here, it does not mean that the object is being replicated:
- If ClientId is an offline client, then the object is not being replicated by that client.
- If ClientId is an online client, then the object(s) may only be registered with the server.

To find out which objects are actually being replicated, use GetReplicatedObjects(), which will always contain GetRegisteredObjects().

@param ClientId The client of which to get the registered objects. 
@return The objects the client has

@see UMultiUserSubsystem::GetLocalClientId and UMultiUserSubsystem::GetRemoteClientIds
```

<a id="sym-139922"></a>

## UMultiUserReplicationSubsystem::GetReplicatedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 81 · prototype

```
TArray<FSoftObjectPath> UMultiUserReplicationSubsystem::GetReplicatedObjects(const FGuid & ClientId) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139828)

Комментарий исходника

```
Gets the objects that are currently being replicated by the client.

@note There is a difference between registered and replicated objects! Objects are registered with the server first and later the client
can attempt to start replicating them. GetReplicatedObjects() will always contain GetRegisteredObjects().

@param ClientId The client of which to get the replicated objects. 
@return The objects being replicated by the client

@see UMultiUserSubsystem::GetLocalClientId and UMultiUserSubsystem::GetRemoteClientIds
```

<a id="sym-139923"></a>

## UMultiUserReplicationSubsystem::GetOwningOfflineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 94 · prototype

```
TArray<FGuid> UMultiUserReplicationSubsystem::GetOwningOfflineClients(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139829)

Комментарий исходника

```
A list of offline clients that, upon rejoining a session, will attempt to reclaim properties 
they previously registered for an object, regardless of whether the client left gracefully or due to a crash.

By default, when a client disconnects (either gracefully or due to a crash) and later rejoins a session,
the client attempts to re-register the properties it had previously registered for the object.

@return A list of client descriptions representing offline clients that will attempt to reclaim properties 
associated with the object when they rejoin.
```

<a id="sym-139924"></a>

## UMultiUserReplicationSubsystem::IsOwnedByOfflineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 98 · function

```
bool UMultiUserReplicationSubsystem::IsOwnedByOfflineClient(const FSoftObjectPath & ObjectPath) const
```

AST · строки 98–98

```
98 Возвращает !GetOwningOfflineClients(ObjectPath).IsEmpty()
```

<a id="sym-139925"></a>

## UMultiUserReplicationSubsystem::GetOfflineClientIds

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 102 · prototype

```
TArray<FGuid> UMultiUserReplicationSubsystem::GetOfflineClientIds() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139831)

Комментарий исходника

```
@return The list of offline clients. Each entry is an endpoint ID that a user had in the past.
```

<a id="sym-139926"></a>

## UMultiUserReplicationSubsystem::Initialize

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 105 · prototype

```
void UMultiUserReplicationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0140.md#sym-139833)

Комментарий исходника

```
~ Begin USubsystem Interface
```

<a id="sym-139927"></a>

## UMultiUserReplicationSubsystem::Deinitialize

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 106 · prototype

```
void UMultiUserReplicationSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0140.md#sym-139834)

<a id="sym-139928"></a>

## UMultiUserReplicationSubsystem::BroadcastStreamsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 141 · function

```
void UMultiUserReplicationSubsystem::BroadcastStreamsChanged(const FGuid & EndpointId) const
```

Передаёт управление OnClientStreamServerStateChanged.Broadcast с аргументами EndpointId. Сам вызов записан как отдельная инструкция.

AST · строки 141–141

```
141 Вызывает OnClientStreamServerStateChanged.Broadcast(EndpointId)
```

<a id="sym-139929"></a>

## UMultiUserReplicationSubsystem::BroadcastAuthorityChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 142 · function

```
void UMultiUserReplicationSubsystem::BroadcastAuthorityChanged(const FGuid & EndpointId) const
```

Передаёт управление OnClientAuthorityServerStateChanged.Broadcast с аргументами EndpointId. Сам вызов записан как отдельная инструкция.

AST · строки 142–142

```
142 Вызывает OnClientAuthorityServerStateChanged.Broadcast(EndpointId)
```

<a id="sym-139930"></a>

## UMultiUserReplicationSubsystem::BroadcastOfflineClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 143 · function

```
void UMultiUserReplicationSubsystem::BroadcastOfflineClientsChanged() const
```

Передаёт управление OnOfflineClientsChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–143

```
143 Вызывает OnOfflineClientsChanged.Broadcast()
```

<a id="sym-139931"></a>

## UMultiUserReplicationSubsystem::BroadcastOfflineClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/Public/Replication/MultiUserReplicationSubsystem.h, строка 144 · function

```
void UMultiUserReplicationSubsystem::BroadcastOfflineClientContentChanged(const FGuid & EndpointId) const
```

Передаёт управление OnOfflineClientContentChanged.Broadcast с аргументами EndpointId. Сам вызов записан как отдельная инструкция.

AST · строки 144–144

```
144 Вызывает OnOfflineClientContentChanged.Broadcast(EndpointId)
```

<a id="sym-139932"></a>

## UMultiUserReplicationStreamAsset::UMultiUserReplicationStreamAsset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplication/Public/MultiUserReplicationStreamAsset.h, строка 25 · prototype

```
UMultiUserReplicationStreamAsset::UMultiUserReplicationStreamAsset()
```

Вхождение вызова · строки 25–25

```
25 В теле другой функции вызывается UMultiUserReplicationStreamAsset(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-139933"></a>

## UMultiUserReplicationStreamAsset::GenerateDescription

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplication/Public/MultiUserReplicationStreamAsset.h, строка 28 · prototype

```
FReplicationStreamDescription UMultiUserReplicationStreamAsset::GenerateDescription() const
```

Комментарий исходника

```
Generates a stream description based on this asset for sending to MU server.
```

<a id="sym-139934"></a>

## FMultiUserReplicationClientPreset::FMultiUserReplicationClientPreset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationClientPreset.h, строка 42 · prototype

```
FMultiUserReplicationClientPreset::FMultiUserReplicationClientPreset()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-139935"></a>

## FMultiUserReplicationClientPreset::FMultiUserReplicationClientPreset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationClientPreset.h, строка 44 · function

```
FMultiUserReplicationClientPreset::FMultiUserReplicationClientPreset(const FString & DisplayName,const FString & DeviceName)
```

AST · строки 44–47

```
45 Инициализирует — : DisplayName(DisplayName) , DeviceName(DeviceName)
47 Пустое тело функции.
```

<a id="sym-139936"></a>

## FMultiUserMuteSessionContent::FMultiUserMuteSessionContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationSessionPreset.h, строка 26 · prototype

```
FMultiUserMuteSessionContent::FMultiUserMuteSessionContent()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-139937"></a>

## FMultiUserMuteSessionContent::FMultiUserMuteSessionContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationSessionPreset.h, строка 27 · function

```
FMultiUserMuteSessionContent::FMultiUserMuteSessionContent(TMap<FSoftObjectPath,FConcertReplication_ObjectMuteSetting> MutedObjects,TMap<FSoftObjectPath,FConcertReplication_ObjectMuteSetting> UnmutedObjects)
```

AST · строки 27–33

```
31 Инициализирует — : MutedObjects(MoveTemp(MutedObjects)) , UnmutedObjects(MoveTemp(UnmutedObjects))
33 Пустое тело функции.
```

<a id="sym-139938"></a>

## UMultiUserReplicationSessionPreset::GetClientContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationSessionPreset.h, строка 46 · prototype

```
const FMultiUserReplicationClientPreset * UMultiUserReplicationSessionPreset::GetClientContent(const FConcertClientInfo & ClientInfo) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139963)

Комментарий исходника

```
@return The client preset that matches ClientInfo.DisplayName. If there are multiple, returns the one that matches ClientInfo.DeviceName, as well.
```

<a id="sym-139939"></a>

## UMultiUserReplicationSessionPreset::GetExactClientContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationSessionPreset.h, строка 48 · prototype

```
const FMultiUserReplicationClientPreset * UMultiUserReplicationSessionPreset::GetExactClientContent(const FConcertClientInfo & ClientInfo) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139966)

Комментарий исходника

```
@return The client preset that matches both the display and device name.
```

<a id="sym-139940"></a>

## UMultiUserReplicationSessionPreset::ContainsClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationSessionPreset.h, строка 51 · function

```
bool UMultiUserReplicationSessionPreset::ContainsClient(const FConcertClientInfo & ClientInfo) const
```

AST · строки 51–51

```
51 Возвращает GetClientContent(ClientInfo) != nullptr
```

<a id="sym-139941"></a>

## UMultiUserReplicationSessionPreset::ContainsExactClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationSessionPreset.h, строка 53 · function

```
bool UMultiUserReplicationSessionPreset::ContainsExactClient(const FConcertClientInfo & ClientInfo) const
```

AST · строки 53–53

```
53 Возвращает GetExactClientContent(ClientInfo) != nullptr
```

<a id="sym-139942"></a>

## UMultiUserReplicationSessionPreset::AddClientIfUnique

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationSessionPreset.h, строка 56 · prototype

```
FMultiUserReplicationClientPreset * UMultiUserReplicationSessionPreset::AddClientIfUnique(const FConcertClientInfo & ClientInfo,const FGuid & StreamId)
```

[Разбор связанной реализации](symbols-0140.md#sym-139968)

Комментарий исходника

```
Adds a client to the preset if it's not already present.
```

<a id="sym-139943"></a>

## UMultiUserReplicationSessionPreset::GetClientPresets

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationSessionPreset.h, строка 58 · function

```
const TArray<FMultiUserReplicationClientPreset> & UMultiUserReplicationSessionPreset::GetClientPresets() const
```

Границы Ctags · строки 58–58

```
58 Возвращает ClientPresets
```

<a id="sym-139944"></a>

## UMultiUserReplicationSessionPreset::GetMuteContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationSessionPreset.h, строка 62 · function

```
const FMultiUserMuteSessionContent & UMultiUserReplicationSessionPreset::GetMuteContent() const
```

Границы Ctags · строки 62–62

```
62 Возвращает MuteContent
```

<a id="sym-139945"></a>

## UMultiUserReplicationSessionPreset::SetMuteContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationSessionPreset.h, строка 63 · function

```
void UMultiUserReplicationSessionPreset::SetMuteContent(FMultiUserMuteSessionContent Content)
```

AST · строки 63–63

```
63 Записывает в MuteContent значение MoveTemp(Content)
```

<a id="sym-139946"></a>

## UMultiUserReplicationStream::UMultiUserReplicationStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationStream.h, строка 25 · prototype

```
UMultiUserReplicationStream::UMultiUserReplicationStream()
```

[Разбор связанной реализации](symbols-0140.md#sym-139969)

<a id="sym-139947"></a>

## UMultiUserReplicationStream::GenerateDescription

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationStream.h, строка 28 · prototype

```
FConcertReplicationStream UMultiUserReplicationStream::GenerateDescription() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139970)

Комментарий исходника

```
Util that generates the description of this stream for network requests.
```

<a id="sym-139948"></a>

## UMultiUserReplicationStream::MakeReplicationMapGetterAttribute

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationStream.h, строка 31 · function

```
TAttribute<FConcertObjectReplicationMap * > UMultiUserReplicationStream::MakeReplicationMapGetterAttribute()
```

AST · строки 31–37

```
33 Возвращает TAttribute<FConcertObjectReplicationMap*>::CreateLambda([WeakThis = TWeakObjectPtr<UMultiUserReplicationStream>(this)]() { return WeakThis.IsValid() ? &WeakThis->ReplicationMap : nullptr; })
```

<a id="sym-139949"></a>

## UMultiUserReplicationStream::MakeReplicationMapGetterAttribute::__anon837ac54c0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/Assets/MultiUserReplicationStream.h, строка 34 · function

```
UMultiUserReplicationStream::MakeReplicationMapGetterAttribute::__anon837ac54c0102()
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [WeakThis = TWeakObjectPtr<UMultiUserReplicationStream>(this)]
35 Возвращает WeakThis.IsValid() ? &WeakThis->ReplicationMap : nullptr
```

<a id="sym-139950"></a>

## UE::MultiUserReplicationEditor::IMultiUserReplicationEditorModule::Get

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/IMultiUserReplicationEditorModule.h, строка 24 · function

```
IMultiUserReplicationEditorModule & UE::MultiUserReplicationEditor::IMultiUserReplicationEditorModule::Get()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static const FName ModuleName = "MultiUserReplicationEditor";
27 Возвращает FModuleManager::LoadModuleChecked<IMultiUserReplicationEditorModule>(ModuleName)
```

<a id="sym-139951"></a>

## UE::MultiUserReplicationEditor::IMultiUserReplicationEditorModule::IsAvailable

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Internal/IMultiUserReplicationEditorModule.h, строка 35 · function

```
bool UE::MultiUserReplicationEditor::IMultiUserReplicationEditorModule::IsAvailable()
```

AST · строки 35–39

```
37 Объявляет — static const FName ModuleName = "MultiUserReplicationEditor";
38 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-139952"></a>

## UAssetDefinition_ReplicationSessionPreset::GetAssetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/AssetDefinition_ReplicationSessionPreset.cpp, строка 10 · function

```
FText UAssetDefinition_ReplicationSessionPreset::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetName", "Replication Session Preset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("AssetName", "Replication Session Preset")
```

<a id="sym-139953"></a>

## UAssetDefinition_ReplicationSessionPreset::GetAssetColor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/AssetDefinition_ReplicationSessionPreset.cpp, строка 15 · function

```
FLinearColor UAssetDefinition_ReplicationSessionPreset::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами 4.f, 0.4f, 0.65f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FLinearColor(4.f, 0.4f, 0.65f)
```

<a id="sym-139954"></a>

## UAssetDefinition_ReplicationSessionPreset::GetAssetClass

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/AssetDefinition_ReplicationSessionPreset.cpp, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ReplicationSessionPreset::GetAssetClass() const
```

Возвращает результат UMultiUserReplicationSessionPreset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UMultiUserReplicationSessionPreset::StaticClass()
```

<a id="sym-139955"></a>

## UAssetDefinition_ReplicationSessionPreset::GetAssetCategories

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/AssetDefinition_ReplicationSessionPreset.cpp, строка 25 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ReplicationSessionPreset::GetAssetCategories() const
```

AST · строки 25–29

```
27 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(LOCTEXT("SessionPreset", "Replication Session Preset")) };
28 Возвращает Categories
```

<a id="sym-139956"></a>

## UAssetDefinition_ReplicationSessionPreset::OpenAssets

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/AssetDefinition_ReplicationSessionPreset.cpp, строка 31 · function

```
EAssetCommandResult UAssetDefinition_ReplicationSessionPreset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 31–52

```
33 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
34 Если (!AssetEditorSubsystem)
36   Возвращает EAssetCommandResult::Handled
39 Перебор — for (UMultiUserReplicationSessionPreset* ClientProfile : OpenArgs.LoadObjects<UMultiUserReplicationSessionPreset>())
41   Объявляет — UReplicationSessionPresetEditor* AssetEditor = NewObject<UReplicationSessionPresetEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
42   Если (!AssetEditor)
44     Переходит к следующей итерации — continue;
47   Вызывает AssetEditor->SetObjectToEdit(ClientProfile)
48   Вызывает AssetEditor->Initialize()
51 Возвращает EAssetCommandResult::Handled
```

<a id="sym-139957"></a>

## UAssetDefinition_ReplicationSessionPreset::GetAssetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/AssetDefinition_ReplicationSessionPreset.h, строка 18 · prototype

```
FText UAssetDefinition_ReplicationSessionPreset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139952)

Комментарий исходника

```
~ Begin UAssetDefinition Interface
```

<a id="sym-139958"></a>

## UAssetDefinition_ReplicationSessionPreset::GetAssetColor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/AssetDefinition_ReplicationSessionPreset.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_ReplicationSessionPreset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139953)

<a id="sym-139959"></a>

## UAssetDefinition_ReplicationSessionPreset::GetAssetClass

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/AssetDefinition_ReplicationSessionPreset.h, строка 20 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_ReplicationSessionPreset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139954)

<a id="sym-139960"></a>

## UAssetDefinition_ReplicationSessionPreset::GetAssetCategories

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/AssetDefinition_ReplicationSessionPreset.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ReplicationSessionPreset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139955)

<a id="sym-139961"></a>

## UAssetDefinition_ReplicationSessionPreset::OpenAssets

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/AssetDefinition_ReplicationSessionPreset.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_ReplicationSessionPreset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0140.md#sym-139956)

<a id="sym-139962"></a>

## UAssetDefinition_ReplicationSessionPreset::CanRegisterStatically

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/AssetDefinition_ReplicationSessionPreset.h, строка 28 · function

```
bool UAssetDefinition_ReplicationSessionPreset::CanRegisterStatically() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–35

```
34 Возвращает false
```

<a id="sym-139963"></a>

## UMultiUserReplicationSessionPreset::GetClientContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/MultiUserReplicationSessionPreset.cpp, строка 9 · function

```
const FMultiUserReplicationClientPreset * UMultiUserReplicationSessionPreset::GetClientContent(const FConcertClientInfo & ClientInfo) const
```

AST · строки 9–37

```
11 Объявляет — const auto IsMatch = [&ClientInfo](const FMultiUserReplicationClientPreset& Content) { return Content.DisplayName == ClientInfo.DisplayName; };
15 Объявляет — const auto IsPerfectMatch = [&ClientInfo, &IsMatch](const FMultiUserReplicationClientPreset& Content) { return IsMatch(Content) && Content.DeviceName == ClientInfo.DeviceName; };
20 Объявляет — const FMultiUserReplicationClientPreset* BestMatch = nullptr;
21 Объявляет — bool bIsBestMatchPerfect = false;
22 Перебор — for (const FMultiUserReplicationClientPreset& Content : ClientPresets)
24   Если (IsPerfectMatch(Content))
26     Вызывает UE_CLOGF(bIsBestMatchPerfect, LogConcert, Warning, "Preset %ls contained client (name: %ls, device: %ls) multiple times", *GetPathName(), *ClientInfo.DisplayName, *ClientInfo.DeviceName)
27     Записывает в bIsBestMatchPerfect значение true
28     Записывает в BestMatch значение &Content
30   Иначе
30     Если (!bIsBestMatchPerfect && IsMatch(Content))
32       Записывает в BestMatch значение &Content
36 Возвращает BestMatch
```

<a id="sym-139964"></a>

## UMultiUserReplicationSessionPreset::GetClientContent::__anon198354d00102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/MultiUserReplicationSessionPreset.cpp, строка 12 · function

```
UMultiUserReplicationSessionPreset::GetClientContent::__anon198354d00102(const FMultiUserReplicationClientPreset& Content)
```

Лямбда AST · строки 12–14

```
11 Захват лямбды — [&ClientInfo]
13 Возвращает Content.DisplayName == ClientInfo.DisplayName
```

<a id="sym-139965"></a>

## UMultiUserReplicationSessionPreset::GetClientContent::__anon198354d00202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/MultiUserReplicationSessionPreset.cpp, строка 16 · function

```
UMultiUserReplicationSessionPreset::GetClientContent::__anon198354d00202(const FMultiUserReplicationClientPreset& Content)
```

Лямбда AST · строки 16–18

```
15 Захват лямбды — [&ClientInfo, &IsMatch]
17 Возвращает IsMatch(Content) && Content.DeviceName == ClientInfo.DeviceName
```

<a id="sym-139966"></a>

## UMultiUserReplicationSessionPreset::GetExactClientContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/MultiUserReplicationSessionPreset.cpp, строка 39 · function

```
const FMultiUserReplicationClientPreset * UMultiUserReplicationSessionPreset::GetExactClientContent(const FConcertClientInfo & ClientInfo) const
```

AST · строки 39–45

```
41 Возвращает ClientPresets.FindByPredicate([&ClientInfo](const FMultiUserReplicationClientPreset& Content) { return Content.DisplayName == ClientInfo.DisplayName && Content.DeviceName == ClientInfo.DeviceName; })
```

<a id="sym-139967"></a>

## UMultiUserReplicationSessionPreset::GetExactClientContent::__anon198354d00302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/MultiUserReplicationSessionPreset.cpp, строка 42 · function

```
UMultiUserReplicationSessionPreset::GetExactClientContent::__anon198354d00302(const FMultiUserReplicationClientPreset& Content)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [&ClientInfo]
43 Возвращает Content.DisplayName == ClientInfo.DisplayName && Content.DeviceName == ClientInfo.DeviceName
```

<a id="sym-139968"></a>

## UMultiUserReplicationSessionPreset::AddClientIfUnique

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/MultiUserReplicationSessionPreset.cpp, строка 47 · function

```
FMultiUserReplicationClientPreset * UMultiUserReplicationSessionPreset::AddClientIfUnique(const FConcertClientInfo & ClientInfo,const FGuid & StreamId)
```

AST · строки 47–56

```
49 Если (ContainsExactClient(ClientInfo))
51   Возвращает nullptr
54 Объявляет — const int32 Index = ClientPresets.Emplace(ClientInfo.DisplayName, ClientInfo.DeviceName);
55 Возвращает &ClientPresets[Index]
```

<a id="sym-139969"></a>

## UMultiUserReplicationStream::UMultiUserReplicationStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/MultiUserReplicationStream.cpp, строка 7 · function

```
UMultiUserReplicationStream::UMultiUserReplicationStream()
```

AST · строки 7–13

```
10 Записывает в StreamId значение HasAnyFlags(RF_ClassDefaultObject) ? FGuid{} : FGuid::NewGuid()
```

<a id="sym-139970"></a>

## UMultiUserReplicationStream::GenerateDescription

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/MultiUserReplicationStream.cpp, строка 15 · function

```
FConcertReplicationStream UMultiUserReplicationStream::GenerateDescription() const
```

AST · строки 15–18

```
17 Возвращает { StreamId, ReplicationMap }
```

<a id="sym-139971"></a>

## UReplicationSessionPresetFactory::UReplicationSessionPresetFactory

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/ReplicationSessionPresetFactory.cpp, строка 9 · function

```
UReplicationSessionPresetFactory::UReplicationSessionPresetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
14 Записывает в SupportedClass значение UMultiUserReplicationSessionPreset::StaticClass()
```

<a id="sym-139972"></a>

## UReplicationSessionPresetFactory::CanCreateNew

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/ReplicationSessionPresetFactory.cpp, строка 17 · function

```
bool UReplicationSessionPresetFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–23

```
22 Возвращает false
```

<a id="sym-139973"></a>

## UReplicationSessionPresetFactory::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/ReplicationSessionPresetFactory.cpp, строка 25 · function

```
FText UReplicationSessionPresetFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Replication Session Preset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("DisplayName", "Replication Session Preset")
```

<a id="sym-139974"></a>

## UReplicationSessionPresetFactory::ConfigureProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/ReplicationSessionPresetFactory.cpp, строка 30 · function

```
bool UReplicationSessionPresetFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-139975"></a>

## UReplicationSessionPresetFactory::FactoryCreateNew

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/ReplicationSessionPresetFactory.cpp, строка 35 · function

```
UObject * UReplicationSessionPresetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 35–41

```
37 Объявляет — UMultiUserReplicationSessionPreset* Asset = NewObject<UMultiUserReplicationSessionPreset>(InParent, Name, Flags);
39 Вызывает ensureMsgf(false, TEXT("Should not be called in MVP"))
40 Возвращает Asset
```

<a id="sym-139976"></a>

## UReplicationSessionPresetFactory::CanCreateNew

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/ReplicationSessionPresetFactory.h, строка 15 · prototype

```
bool UReplicationSessionPresetFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139972)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-139977"></a>

## UReplicationSessionPresetFactory::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/ReplicationSessionPresetFactory.h, строка 16 · prototype

```
FText UReplicationSessionPresetFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0140.md#sym-139973)

<a id="sym-139978"></a>

## UReplicationSessionPresetFactory::ConfigureProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/ReplicationSessionPresetFactory.h, строка 17 · prototype

```
bool UReplicationSessionPresetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0140.md#sym-139974)

<a id="sym-139979"></a>

## UReplicationSessionPresetFactory::FactoryCreateNew

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/Assets/ReplicationSessionPresetFactory.h, строка 18 · prototype

```
UObject * UReplicationSessionPresetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0140.md#sym-139975)

<a id="sym-139980"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/LogMultiUserReplicationEditor.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMultiUserReplicationEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-139981"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/LogMultiUserReplicationEditor.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMultiUserReplicationEditor,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-139982"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorModule::StartupModule

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorModule.cpp, строка 12 · function

```
void UE::MultiUserReplicationEditor::FMultiUserReplicationEditorModule::StartupModule()
```

Передаёт управление FMultiUserReplicationEditorStyle::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает FMultiUserReplicationEditorStyle::Initialize()
```

<a id="sym-139983"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorModule::ShutdownModule

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorModule.cpp, строка 17 · function

```
void UE::MultiUserReplicationEditor::FMultiUserReplicationEditorModule::ShutdownModule()
```

Передаёт управление FMultiUserReplicationEditorStyle::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает FMultiUserReplicationEditorStyle::Shutdown()
```

<a id="sym-139984"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(UE::MultiUserReplicationEditor::FMultiUserReplicationEditorModule,MultiUserReplicationEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-139985"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorModule::StartupModule

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorModule.h, строка 14 · prototype

```
void UE::MultiUserReplicationEditor::FMultiUserReplicationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0140.md#sym-139982)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-139986"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorModule::ShutdownModule

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorModule.h, строка 15 · prototype

```
void UE::MultiUserReplicationEditor::FMultiUserReplicationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0140.md#sym-139983)

<a id="sym-139987"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Initialize

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorStyle.cpp, строка 12 · function

```
void UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Initialize()
```

AST · строки 12–19

```
14 Если (!StyleInstance.IsValid())
16   Записывает в StyleInstance значение Create()
17   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-139988"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Shutdown

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorStyle.cpp, строка 21 · function

```
void UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Shutdown()
```

AST · строки 21–26

```
23 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
24 Вызывает ensure(StyleInstance.IsUnique())
25 Вызывает StyleInstance.Reset()
```

<a id="sym-139989"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Get

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorStyle.cpp, строка 28 · function

```
const ISlateStyle & UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Get()
```

Границы Ctags · строки 28–31

```
30 Возвращает *StyleInstance
```

<a id="sym-139990"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::GetStyleSetName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorStyle.cpp, строка 33 · function

```
FName UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::GetStyleSetName()
```

AST · строки 33–37

```
35 Объявляет — static FName StyleSetName(TEXT("MultiUserReplicationEditor"));
36 Возвращает StyleSetName
```

<a id="sym-139991"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Create

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorStyle.cpp, строка 39 · function

```
TSharedRef<FSlateStyleSet> UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Create()
```

AST · строки 39–50

```
41 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShared<FSlateStyleSet>("MultiUserReplicationEditor");
43 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("MultiUserClient"));
44 Если (ensure(Plugin.IsValid()))
46   Вызывает Style->SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources")))
49 Возвращает Style
```

<a id="sym-139992"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Initialize

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorStyle.h, строка 16 · prototype

```
void UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0140.md#sym-139987)

<a id="sym-139993"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Shutdown

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorStyle.h, строка 17 · prototype

```
void UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0140.md#sym-139988)

<a id="sym-139994"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Get

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorStyle.h, строка 20 · prototype

```
const ISlateStyle & UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0140.md#sym-139989)

<a id="sym-139995"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::GetStyleSetName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorStyle.h, строка 21 · prototype

```
FName UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0140.md#sym-139990)

<a id="sym-139996"></a>

## UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Create

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/MultiUserReplicationEditorStyle.h, строка 26 · prototype

```
TSharedRef<FSlateStyleSet> UE::MultiUserReplicationEditor::FMultiUserReplicationEditorStyle::Create()
```

[Разбор связанной реализации](symbols-0140.md#sym-139991)

<a id="sym-139997"></a>

## UReplicationSessionPresetEditor::SetObjectToEdit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditor.cpp, строка 7 · function

```
void UReplicationSessionPresetEditor::SetObjectToEdit(UObject * InObject)
```

Выполняет присваивание ObjectToEdit из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в ObjectToEdit значение InObject
```

<a id="sym-139998"></a>

## UReplicationSessionPresetEditor::GetObjectsToEdit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditor.cpp, строка 12 · function

```
void UReplicationSessionPresetEditor::GetObjectsToEdit(TArray<UObject * > & OutObjectsToEdit)
```

AST · строки 12–15

```
14 Записывает в OutObjectsToEdit значение { ObjectToEdit }
```

<a id="sym-139999"></a>

## UReplicationSessionPresetEditor::CreateToolkit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditor.cpp, строка 17 · function

```
TSharedPtr<FBaseAssetToolkit> UReplicationSessionPresetEditor::CreateToolkit()
```

AST · строки 17–20

```
19 Возвращает MakeShared<UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit>(this)
```

<a id="sym-140000"></a>

## UReplicationSessionPresetEditor::SetObjectToEdit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditor.h, строка 17 · prototype

```
void UReplicationSessionPresetEditor::SetObjectToEdit(UObject * InObject)
```

[Разбор связанной реализации](symbols-0140.md#sym-139997)

