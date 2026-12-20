# Записи 721001–722000

[По модулям](README.md) · [Предыдущий том](symbols-0721.md) · [Следующий том](symbols-0723.md)

<a id="sym-721001"></a>

## FPropertyBindingExtension::UpdateContextStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1499 · function

```
void FPropertyBindingExtension::UpdateContextStruct(TConstStructView<FPropertyBindingBindableStructDescriptor> InStructDesc,FBindingContextStruct & InOutContextStruct,TMap<FString,FText> & InOutSectionNames) const
```

AST · строки 1499–1503

```
1501 Пустое тело функции.
```

<a id="sym-721002"></a>

## FPropertyBindingExtension::CustomizeDetailWidgetRow

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1505 · function

```
void FPropertyBindingExtension::CustomizeDetailWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,IPropertyBindingBindingCollectionOwner * InBindingsOwner,TSharedPtr<IPropertyHandle> InPropertyHandle,const FPropertyBindingPath & InTargetPath,TSharedPtr<UE::PropertyBinding::FCachedBindingData> InCachedBindingData) const
```

AST · строки 1505–1509

```
1507 Вызывает WrapValueWidget(InWidgetRow, InCachedBindingData)
1508 Вызывает CustomizeResetToDefault(InWidgetRow, InDetailBuilder, InPropertyHandle, InCachedBindingData)
```

<a id="sym-721003"></a>

## FPropertyBindingExtension::WrapValueWidget

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1511 · function

```
void FPropertyBindingExtension::WrapValueWidget(FDetailWidgetRow & InWidgetRow,const TSharedPtr<UE::PropertyBinding::FCachedBindingData> & InCachedBindingData) const
```

AST · строки 1511–1528

```
1514 Объявляет — auto IsValueVisible = TAttribute<EVisibility>::Create([InCachedBindingData]() -> EVisibility { return InCachedBindingData->HasBinding(FPropertyBindingBindingCollection::ESearchMode::Exact) ? EVisibility::Collapsed : EVisibility::Visible; });
1519 Объявляет — TSharedPtr<SWidget> ValueWidget = InWidgetRow.ValueContent().Widget;
1520 Операция — InWidgetRow.ValueContent() [ SNew(SBox) .Visibility(IsValueVisible) [ ValueWidget.ToSharedRef() ] ]
```

<a id="sym-721004"></a>

## FPropertyBindingExtension::WrapValueWidget::__anon651460c81a02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1515 · function

```
EVisibility FPropertyBindingExtension::WrapValueWidget::__anon651460c81a02()
```

Лямбда AST · строки 1515–1517

```
1514 Захват лямбды — [InCachedBindingData]
1516 Возвращает InCachedBindingData->HasBinding(FPropertyBindingBindingCollection::ESearchMode::Exact) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-721005"></a>

## FPropertyBindingExtension::CustomizeResetToDefault

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1530 · function

```
void FPropertyBindingExtension::CustomizeResetToDefault(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const TSharedPtr<IPropertyHandle> & InPropertyHandle,const TSharedPtr<UE::PropertyBinding::FCachedBindingData> & InCachedBindingData) const
```

AST · строки 1530–1552

```
1534 Записывает в InWidgetRow.CustomResetToDefault значение FResetToDefaultOverride::Create( MakeAttributeLambda([InCachedBindingData, InPropertyHandle]() { return InPropertyHandle->CanResetToDefault() || InCachedBindingData->HasBinding(FPropertyBindingBindingCollection::ESearchMode::Includes); }), FSimpleDelegate::CreateLambda([InCachedBindingData, &InDetailBuilder, InPropertyHandle]() { if (InCachedBindingData->HasBinding(FPropertyBindingBindingCollection::ESearchMode::Includes)) { InCachedBindingData->RemoveBinding(FPropertyBindingBindingCollection::ESearchMode::Includes); InDetailBuilder.GetPropertyUtilities()->RequestForceRefresh(); } if (InPropertyHandle->CanResetToDefault()) { InPropertyHandle->ResetToDefault(); } }), false)
```

<a id="sym-721006"></a>

## FPropertyBindingExtension::CustomizeResetToDefault::__anon651460c81b02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1536 · function

```
FPropertyBindingExtension::CustomizeResetToDefault::__anon651460c81b02()
```

Лямбда AST · строки 1536–1538

```
1535 Захват лямбды — [InCachedBindingData, InPropertyHandle]
1537 Возвращает InPropertyHandle->CanResetToDefault() || InCachedBindingData->HasBinding(FPropertyBindingBindingCollection::ESearchMode::Includes)
```

<a id="sym-721007"></a>

## FPropertyBindingExtension::CustomizeResetToDefault::__anon651460c81c02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1540 · function

```
FPropertyBindingExtension::CustomizeResetToDefault::__anon651460c81c02()
```

Лямбда AST · строки 1540–1550

```
1539 Захват лямбды — [InCachedBindingData, &InDetailBuilder, InPropertyHandle]
1541 Если (InCachedBindingData->HasBinding(FPropertyBindingBindingCollection::ESearchMode::Includes))
1543   Вызывает InCachedBindingData->RemoveBinding(FPropertyBindingBindingCollection::ESearchMode::Includes)
1544   Вызывает InDetailBuilder.GetPropertyUtilities()->RequestForceRefresh()
1546 Если (InPropertyHandle->CanResetToDefault())
1548   Вызывает InPropertyHandle->ResetToDefault()
```

<a id="sym-721008"></a>

## FPropertyBindingExtension::CustomizePropertyBindingWidgetArgs

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1554 · function

```
void FPropertyBindingExtension::CustomizePropertyBindingWidgetArgs(FPropertyBindingWidgetArgs & Args,IPropertyBindingBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath,TSharedPtr<UE::PropertyBinding::FCachedBindingData> InCachedBindingData)
```

AST · строки 1554–1559

```
1557 Пустое тело функции.
```

<a id="sym-721009"></a>

## FPropertyBindingExtension::CanBindToProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1561 · function

```
bool FPropertyBindingExtension::CanBindToProperty(const FPropertyBindingPath & InTargetPath,const IPropertyHandle & InPropertyHandle) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1561–1564

```
1563 Возвращает true
```

<a id="sym-721010"></a>

## FPropertyBindingExtension::GetDisallowedPropertyFlags

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1566 · function

```
uint64 FPropertyBindingExtension::GetDisallowedPropertyFlags() const
```

AST · строки 1566–1569

```
1568 Возвращает CPF_PersistentInstance | CPF_EditorOnly | CPF_Config | CPF_Deprecated
```

<a id="sym-721011"></a>

## FPropertyBindingExtension::CanPromoteToParameter

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1571 · function

```
bool FPropertyBindingExtension::CanPromoteToParameter(const TSharedPtr<IPropertyHandle> & InPropertyHandle) const
```

AST · строки 1571–1631

```
1573 Объявляет — const FProperty* Property = InPropertyHandle->GetProperty();
1574 Если (Property == nullptr)
1576   Возвращает false
1579 Если (bool bCanPromoteOverride = false; GetPromotionToParameterOverrideInternal(*Property, bCanPromoteOverride))
1581   Возвращает bCanPromoteOverride
1589 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
1591   Если (!UEdGraphSchema_K2::IsAllowableBlueprintVariableType(EnumProperty->GetEnum()))
1593     Возвращает false
1596 Иначе
1596   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
1598     Если (!UEdGraphSchema_K2::IsAllowableBlueprintVariableType(StructProperty->Struct, /*bForInternalUse*/true))
1600       Возвращает false
1603   Иначе
1603     Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
1605       Если (!UEdGraphSchema_K2::IsAllowableBlueprintVariableType(ObjectProperty->PropertyClass))
1607         Возвращает false
1610     Иначе
1610       Если (const FInterfaceProperty* InterfaceProperty = CastField<FInterfaceProperty>(Property))
1612         Если (!UEdGraphSchema_K2::IsAllowableBlueprintVariableType(InterfaceProperty->InterfaceClass))
1614           Возвращает false
1619 Объявляет — const FPropertyBagPropertyDesc Desc = FPropertyBagPropertyDesc(Property->GetFName(), Property);
1620 Если (Desc.ValueType == EPropertyBagPropertyType::None)
1622   Возвращает false
1625 Если (UE::PropertyBinding::HasMetaData(UE::PropertyBinding::MetaDataNoPromoteToParameter, InPropertyHandle.ToSharedRef()))
1627   Возвращает false
1630 Возвращает true
```

<a id="sym-721012"></a>

## FPropertyBindingExtension::CanBindToArrayElements

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1633 · function

```
bool FPropertyBindingExtension::CanBindToArrayElements() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1633–1636

```
1635 Возвращает false
```

<a id="sym-721013"></a>

## FPropertyBindingExtension::GetEdGraphSchema

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1638 · function

```
TNotNull<const UEdGraphSchema_K2 * > FPropertyBindingExtension::GetEdGraphSchema() const
```

AST · строки 1638–1641

```
1640 Возвращает GetDefault<UEdGraphSchema_K2>()
```

<a id="sym-721014"></a>

## FPropertyBindingExtension::MakeContextStructWidget

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1644 · function

```
TSharedRef<SWidget> FPropertyBindingExtension::MakeContextStructWidget(const FPropertyBindingBindableStructDescriptor & InContextStruct)
```

AST · строки 1644–1647

```
1646 Возвращает MakeContextStructWidget(GetDefault<UEdGraphSchema_K2>(), InContextStruct)
```

<a id="sym-721015"></a>

## FPropertyBindingExtension::MakeContextStructWidget

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1649 · function

```
TSharedRef<SWidget> FPropertyBindingExtension::MakeContextStructWidget(TNotNull<const UEdGraphSchema_K2 * > Schema,const FPropertyBindingBindableStructDescriptor & InContextStruct)
```

AST · строки 1649–1695

```
1651 Объявляет — FEdGraphPinType PinType;
1653 Объявляет — UStruct* Struct = const_cast<UStruct*>(InContextStruct.Struct.Get());
1655 Если (UClass* Class = Cast<UClass>(Struct))
1657   Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
1658   Записывает в PinType.PinSubCategory значение NAME_None
1659   Записывает в PinType.PinSubCategoryObject значение Class
1661 Иначе
1661   Если (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Struct))
1663     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
1664     Записывает в PinType.PinSubCategory значение NAME_None
1665     Записывает в PinType.PinSubCategoryObject значение ScriptStruct
1668 Объявляет — const FSlateBrush* Icon = FBlueprintEditorUtils::GetIconFromPin(PinType, true);
1669 Объявляет — const FLinearColor IconColor = Schema->GetPinTypeColor(PinType);
1671 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(18.0f, 0.0f)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SImage) .Image(Icon) .ColorAndOpacity(IconColor) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromName(InContextStruct.Name)) ]
```

<a id="sym-721016"></a>

## UE::PropertyBinding::Private::SBindingViewRow::SLATE_BEGIN_ARGS

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 25 · function

```
UE::PropertyBinding::Private::SBindingViewRow::SLATE_BEGIN_ARGS(SBindingViewRow)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-721017"></a>

## UE::PropertyBinding::Private::SBindingViewRow::SLATE_END_ARGS

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 26 · function

```
UE::PropertyBinding::Private::SBindingViewRow::SLATE_END_ARGS()
```

Границы Ctags · строки 26–38

```
30 Записывает в Item значение InItem
31 Записывает в CollectionOwner значение InCollectionOwner
32 Записывает в WeakOwnerBindingView значение InOwnerBindingView
33 Вызывает SMultiColumnTableRow<TSharedPtr<SBindingView::FItem>>::Construct( FSuperRowType::FArguments() .Padding(1.0f), InOwnerTableView )
```

<a id="sym-721018"></a>

## UE::PropertyBinding::Private::SBindingViewRow::GetMalformedBindingImage

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 40 · function

```
const FSlateBrush * UE::PropertyBinding::Private::SBindingViewRow::GetMalformedBindingImage() const
```

AST · строки 40–43

```
42 Возвращает FCoreStyle::Get().GetBrush("Icons.ErrorWithColor")
```

<a id="sym-721019"></a>

## UE::PropertyBinding::Private::SBindingViewRow::GetMalformedBindingSectionTooltip

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 45 · function

```
FText UE::PropertyBinding::Private::SBindingViewRow::GetMalformedBindingSectionTooltip(bool bIsStruct) const
```

AST · строки 45–48

```
47 Возвращает bIsStruct ? LOCTEXT("MissingStructTooltip", "Struct is missing!") : LOCTEXT("MalformedBindingPathTooltip", "Could not find a valid property from the binding path.")
```

<a id="sym-721020"></a>

## UE::PropertyBinding::Private::SBindingViewRow::GetMalformedBindingImageVisibility

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 50 · function

```
EVisibility UE::PropertyBinding::Private::SBindingViewRow::GetMalformedBindingImageVisibility(bool bIsStruct,bool bIsSource) const
```

AST · строки 50–53

```
52 Возвращает IsBindingSectionValid(bIsStruct, bIsSource) ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-721021"></a>

## UE::PropertyBinding::Private::SBindingViewRow::GetBindingSectionName

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 55 · function

```
FText UE::PropertyBinding::Private::SBindingViewRow::GetBindingSectionName(bool bIsStruct,bool bIsSource) const
```

AST · строки 55–58

```
57 Возвращает HandleGetBindingSectionName(bIsStruct, bIsSource).Key
```

<a id="sym-721022"></a>

## UE::PropertyBinding::Private::SBindingViewRow::IsBindingSectionValid

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 60 · function

```
bool UE::PropertyBinding::Private::SBindingViewRow::IsBindingSectionValid(bool bIsStruct,bool bIsSource) const
```

AST · строки 60–63

```
62 Возвращает HandleGetBindingSectionName(bIsStruct, bIsSource).Value
```

<a id="sym-721023"></a>

## UE::PropertyBinding::Private::SBindingViewRow::GenerateWidgetForColumn

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 65 · function

```
TSharedRef<SWidget> UE::PropertyBinding::Private::SBindingViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 65–120

```
67 Объявляет — const bool bIsStruct = ColumnName == ColumnId_SourceStruct || ColumnName == ColumnId_TargetStruct;
68 Объявляет — const bool bIsSource = ColumnName == ColumnId_SourceStruct || ColumnName == ColumnId_SourcePath;
69 Объявляет — const FPropertyBindingPath& BindingPath = bIsSource ? Item->SourcePath : Item->TargetPath;
70 Объявляет — const FGuid StructID = bIsSource ? Item->SourcePath.GetStructID() : Item->TargetPath.GetStructID();
72 Объявляет — TSharedRef<SWidget> InnerWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SImage) .Image(this, &SBindingViewRow::GetMalformedBindingImage) .ColorAndOpacity(FLinearColor::White) .Visibility(this, &SBindingViewRow::GetMalformedBindingImageVisibility, bIsStruct, bIsSource) .ToolTipText(this, &SBindingViewRow::GetMalformedBindingSectionTooltip, bIsStruct) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SBindingViewRow::GetBindingSectionName, bIsStruct, bIsSource) ];
95 Если (TSharedPtr<const SBindingView> OwnerBindingView = WeakOwnerBindingView.Pin())
97   Если (OwnerBindingView->OnBindingClicked.IsBound())
99     Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(0, 0)) .OnClicked_Lambda([&BindingPath, bIsStruct, WeakBindingView = WeakOwnerBindingView]() { if (TSharedPtr<const SBindingView> BindingView = WeakBindingView.Pin()) { BindingView->OnBindingClicked.Execute(bIsStruct, BindingPath); } return FReply::Handled(); }) [ InnerWidget ]
116   Возвращает InnerWidget
119 Возвращает SNullWidget::NullWidget
```

<a id="sym-721024"></a>

## UE::PropertyBinding::Private::SBindingViewRow::GenerateWidgetForColumn::__anonf8cbed7f0102

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 103 · function

```
UE::PropertyBinding::Private::SBindingViewRow::GenerateWidgetForColumn::__anonf8cbed7f0102()
```

Лямбда AST · строки 103–110

```
102 Захват лямбды — [&BindingPath, bIsStruct, WeakBindingView = WeakOwnerBindingView]
104 Если (TSharedPtr<const SBindingView> BindingView = WeakBindingView.Pin())
106   Вызывает BindingView->OnBindingClicked.Execute(bIsStruct, BindingPath)
109 Возвращает FReply::Handled()
```

<a id="sym-721025"></a>

## UE::PropertyBinding::Private::SBindingViewRow::HandleGetBindingSectionName

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 123 · function

```
TPair<FText,bool> UE::PropertyBinding::Private::SBindingViewRow::HandleGetBindingSectionName(bool bIsStruct,bool bIsSource) const
```

AST · строки 123–160

```
125 Если (const IPropertyBindingBindingCollectionOwner* CollectionOwnerPtr = CollectionOwner.Get())
127   Объявляет — FPropertyBindingPath& BindingPath = bIsSource ? Item->SourcePath : Item->TargetPath;
129   Если (bIsStruct)
131     Объявляет — TInstancedStruct<FPropertyBindingBindableStructDescriptor> StructDesc;
132     Если (CollectionOwnerPtr->GetBindableStructByID(BindingPath.GetStructID(), StructDesc))
134       Вызывает check(StructDesc.IsValid())
136       Возвращает { FText::FromString(StructDesc.Get().ToString()), true }
139     Возвращает { LOCTEXT("MissingStruct", "???"), false }
142   Объявляет — bool bIsBindingPathValid = false;
143   Объявляет — FPropertyBindingDataView InstanceView;
144   Если (CollectionOwnerPtr->GetBindingDataViewByID(BindingPath.GetStructID(), InstanceView))
146     Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
147     Объявляет — constexpr FString* Error = nullptr;
148     Объявляет — constexpr bool bHandleRedirects = true;
150     Если (BindingPath.ResolveIndirectionsWithValue(InstanceView, Indirections, Error, bHandleRedirects))
152       Записывает в bIsBindingPathValid значение true
156   Возвращает { FText::FromString(BindingPath.ToString()), bIsBindingPathValid }
159 Возвращает { FText::GetEmpty(), false }
```

<a id="sym-721026"></a>

## UE::PropertyBinding::SBindingView::Construct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 169 · function

```
void UE::PropertyBinding::SBindingView::Construct(const FArguments & InArgs)
```

AST · строки 169–198

```
171 Записывает в CollectionOwner значение InArgs._CollectionOwner
172 Записывает в OnBindingClicked значение InArgs._OnBindingClicked
174 Записывает в ListView значение SNew(SListView<TSharedPtr<FItem>>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&Values) .OnGenerateRow(this, &SBindingView::HandleGenerateRow) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(Private::ColumnId_SourceStruct) .DefaultLabel(LOCTEXT("SourceStructColumnLabel", "Source")) + SHeaderRow::Column(Private::ColumnId_SourcePath) .DefaultLabel(LOCTEXT("SourcePathColumnLabel", "Path")) + SHeaderRow::Column(Private::ColumnId_TargetStruct) .DefaultLabel(LOCTEXT("TargetStructColumnLabel", "Target")) + SHeaderRow::Column(Private::ColumnId_TargetPath) .DefaultLabel(LOCTEXT("TargetPathColumnLabel", "Path")) )
194 Операция — ChildSlot [ ListView.ToSharedRef() ]
```

<a id="sym-721027"></a>

## UE::PropertyBinding::SBindingView::RequestRefresh

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 200 · function

```
void UE::PropertyBinding::SBindingView::RequestRefresh()
```

Передаёт управление ListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает ListView->RequestListRefresh()
```

<a id="sym-721028"></a>

## UE::PropertyBinding::SBindingView::Tick

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 205 · function

```
void UE::PropertyBinding::SBindingView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 205–259

```
207 Вызывает SWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
209 Если (const IPropertyBindingBindingCollectionOwner* CollectionOwnerPtr = CollectionOwner.Get())
211   Если (const FPropertyBindingBindingCollection* BindingCollection = CollectionOwnerPtr->GetEditorPropertyBindings())
213     Объявляет — int32 Index = 0;
214     Объявляет — bool bRequestRefresh = false;
215     Вызывает BindingCollection->ForEachBinding( [&Index, &bRequestRefresh, Self = this](const FPropertyBindingBinding& Binding) { if (Self->Values.Num() <= Index) { Self->Values.Add(MakeShared<FItem>(Binding.GetSourcePath(), Binding.GetTargetPath(), Binding.GetPropertyFunctionNode().GetScriptStruct())); bRequestRefresh = true; } else { const TSharedPtr<FItem>& Item = Self->Values[Index]; const bool bChanged = Item->FunctionNodeStruct.Get() != Binding.GetPropertyFunctionNode().GetScriptStruct() || Item->SourcePath != Binding.GetSourcePath() || Item->TargetPath != Binding.GetTargetPath(); if (bChanged) { Self->Values.SetNum(Index); Self->Values.Add(MakeShared<FItem>(Binding.GetSourcePath(), Binding.GetTargetPath(), Binding.GetPropertyFunctionNode().GetScriptStruct())); bRequestRefresh = true; } } ++Index; })
239     Если (Values.Num() != Index)
241       Вызывает Values.SetNum(Index)
242       Записывает в bRequestRefresh значение true
245     Если (bRequestRefresh)
247       Вызывает RequestRefresh()
250     Завершает вызов без значения
254 Если (!Values.IsEmpty())
256   Вызывает Values.Empty()
257   Вызывает RequestRefresh()
```

<a id="sym-721029"></a>

## UE::PropertyBinding::SBindingView::Tick::__anonf8cbed7f0202

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 217 · function

```
UE::PropertyBinding::SBindingView::Tick::__anonf8cbed7f0202(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 217–237

```
216 Захват лямбды — [&Index, &bRequestRefresh, Self = this]
218 Если (Self->Values.Num() <= Index)
220   Вызывает Self->Values.Add(MakeShared<FItem>(Binding.GetSourcePath(), Binding.GetTargetPath(), Binding.GetPropertyFunctionNode().GetScriptStruct()))
221   Записывает в bRequestRefresh значение true
223 Иначе
225   Объявляет — const TSharedPtr<FItem>& Item = Self->Values[Index];
226   Объявляет — const bool bChanged = Item->FunctionNodeStruct.Get() != Binding.GetPropertyFunctionNode().GetScriptStruct() || Item->SourcePath != Binding.GetSourcePath() || Item->TargetPath != Binding.GetTargetPath();
229   Если (bChanged)
231     Вызывает Self->Values.SetNum(Index)
232     Вызывает Self->Values.Add(MakeShared<FItem>(Binding.GetSourcePath(), Binding.GetTargetPath(), Binding.GetPropertyFunctionNode().GetScriptStruct()))
233     Записывает в bRequestRefresh значение true
236 Операция — ++Index
```

<a id="sym-721030"></a>

## UE::PropertyBinding::SBindingView::HandleGenerateRow

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/Widgets/SPropertyBindingView.cpp, строка 261 · function

```
TSharedRef<ITableRow> UE::PropertyBinding::SBindingView::HandleGenerateRow(TSharedPtr<FItem> Value,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 261–264

```
263 Возвращает SNew(Private::SBindingViewRow, Value, CollectionOwner, OwnerTable, SharedThis(this))
```

<a id="sym-721031"></a>

## UE::PropertyBinding::GetPropertyTypeText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 61 · prototype

```
FText UE::PropertyBinding::GetPropertyTypeText(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0721.md#sym-720931)

<a id="sym-721032"></a>

## UE::PropertyBinding::GetPropertyTypeText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 62 · prototype

```
FText UE::PropertyBinding::GetPropertyTypeText(TNotNull<const UEdGraphSchema_K2 * > Schema,const FProperty * Property)
```

[Разбор связанной реализации](symbols-0721.md#sym-720932)

<a id="sym-721033"></a>

## UE::PropertyBinding::MakeStructPropertyPathFromPropertyHandle

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 73 · prototype

```
TSharedPtr<const IPropertyHandle> UE::PropertyBinding::MakeStructPropertyPathFromPropertyHandle(const TSharedPtr<const IPropertyHandle> & InPropertyHandle,FPropertyBindingPath & OutPath,FGuid InFallbackStructID={} )
```

[Разбор связанной реализации](symbols-0721.md#sym-720925)

Комментарий исходника

```
Returns property path for a specific property.
Walks towards root up until a property with metadata "MetaDataName" is found.
The property's metadata "MetaDataName" is expected to specify the containing struct ID.
@param InPropertyHandle Handle to the property to find path for.
@param OutPath Resulting property path.
@param InFallbackStructID If no bindable struct are found this ID will be used to build the property path.
@return property handle of the property found with the required metadata.
```

<a id="sym-721034"></a>

## UE::PropertyBinding::IsPropertyBindable

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 82 · prototype

```
bool UE::PropertyBinding::IsPropertyBindable(const FProperty & Property)
```

[Разбор связанной реализации](symbols-0721.md#sym-720976)

Комментарий исходника

```
Returns true if provided Property is bindable.
```

<a id="sym-721035"></a>

## UE::PropertyBinding::FCachedBindingData::FCachedBindingData

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 86 · prototype

```
UE::PropertyBinding::FCachedBindingData::FCachedBindingData(IPropertyBindingBindingCollectionOwner * InPropertyBindingsOwner,const FPropertyBindingPath & InTargetPath,const TSharedPtr<const IPropertyHandle> & InPropertyHandle,const TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> InAccessibleStructs)
```

[Разбор связанной реализации](symbols-0721.md#sym-720934)

<a id="sym-721036"></a>

## UE::PropertyBinding::FCachedBindingData::~FCachedBindingData

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 92 · prototype

```
UE::PropertyBinding::FCachedBindingData::~FCachedBindingData()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-721037"></a>

## UE::PropertyBinding::FCachedBindingData::HasBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 94 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::HasBinding(FPropertyBindingBindingCollection::ESearchMode SearchMode) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720936)

<a id="sym-721038"></a>

## UE::PropertyBinding::FCachedBindingData::FindBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 95 · prototype

```
const FPropertyBindingBinding * UE::PropertyBinding::FCachedBindingData::FindBinding(FPropertyBindingBindingCollection::ESearchMode SearchMode) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720937)

<a id="sym-721039"></a>

## UE::PropertyBinding::FCachedBindingData::AddBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 96 · prototype

```
void UE::PropertyBinding::FCachedBindingData::AddBinding(TConstArrayView<FBindingChainElement> InBindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720935)

<a id="sym-721040"></a>

## UE::PropertyBinding::FCachedBindingData::RemoveBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 97 · prototype

```
void UE::PropertyBinding::FCachedBindingData::RemoveBinding(FPropertyBindingBindingCollection::ESearchMode RemoveMode)
```

[Разбор связанной реализации](symbols-0721.md#sym-720938)

<a id="sym-721041"></a>

## UE::PropertyBinding::FCachedBindingData::ResolveIndirection

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 99 · prototype

```
UStruct * UE::PropertyBinding::FCachedBindingData::ResolveIndirection(TConstArrayView<FBindingChainElement> InBindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720958)

<a id="sym-721042"></a>

## UE::PropertyBinding::FCachedBindingData::CanAcceptPropertyOrChildren

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 101 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::CanAcceptPropertyOrChildren(const FProperty * SourceProperty,TConstArrayView<FBindingChainElement> InBindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720951)

<a id="sym-721043"></a>

## UE::PropertyBinding::FCachedBindingData::CanBindToProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 103 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::CanBindToProperty(const FProperty * SourceProperty,TConstArrayView<FBindingChainElement> InBindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720948)

<a id="sym-721044"></a>

## UE::PropertyBinding::FCachedBindingData::CanBindToContextStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 104 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::CanBindToContextStruct(const UStruct * InStruct,int32 InStructIndex)
```

[Разбор связанной реализации](symbols-0721.md#sym-720946)

<a id="sym-721045"></a>

## UE::PropertyBinding::FCachedBindingData::CanCreateParameter

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 106 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::CanCreateParameter(const FPropertyBindingBindableStructDescriptor & InStructDesc,TArray<TSharedPtr<const UE::PropertyBinding::FPropertyInfoOverride>> & OutPropertyInfoOverrides) const
```

Реализация для этой записи пока не установлена.

<a id="sym-721046"></a>

## UE::PropertyBinding::FCachedBindingData::PromoteToParameter

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 107 · prototype

```
void UE::PropertyBinding::FCachedBindingData::PromoteToParameter(FName InPropertyName,TConstStructView<FPropertyBindingBindableStructDescriptor> InStructDesc,TSharedPtr<const FPropertyInfoOverride> InPropertyInfoOverride)
```

[Разбор связанной реализации](symbols-0721.md#sym-720952)

<a id="sym-721047"></a>

## UE::PropertyBinding::FCachedBindingData::GetText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 109 · prototype

```
FText UE::PropertyBinding::FCachedBindingData::GetText()
```

[Разбор связанной реализации](symbols-0721.md#sym-720966)

<a id="sym-721048"></a>

## UE::PropertyBinding::FCachedBindingData::GetTooltipText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 110 · prototype

```
FText UE::PropertyBinding::FCachedBindingData::GetTooltipText()
```

[Разбор связанной реализации](symbols-0721.md#sym-720968)

<a id="sym-721049"></a>

## UE::PropertyBinding::FCachedBindingData::GetColor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 111 · prototype

```
FLinearColor UE::PropertyBinding::FCachedBindingData::GetColor()
```

[Разбор связанной реализации](symbols-0721.md#sym-720970)

<a id="sym-721050"></a>

## UE::PropertyBinding::FCachedBindingData::GetImage

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 112 · prototype

```
const FSlateBrush * UE::PropertyBinding::FCachedBindingData::GetImage()
```

[Разбор связанной реализации](symbols-0721.md#sym-720972)

<a id="sym-721051"></a>

## UE::PropertyBinding::FCachedBindingData::GetBindableStructDescriptor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 114 · prototype

```
TConstStructView<FPropertyBindingBindableStructDescriptor> UE::PropertyBinding::FCachedBindingData::GetBindableStructDescriptor(int32 InStructIndex) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721083)

<a id="sym-721052"></a>

## UE::PropertyBinding::FCachedBindingData::GetMutableBindableStructDescriptor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 115 · prototype

```
TStructView<FPropertyBindingBindableStructDescriptor> UE::PropertyBinding::FCachedBindingData::GetMutableBindableStructDescriptor(int32 InStructIndex)
```

[Разбор связанной реализации](symbols-0722.md#sym-721084)

<a id="sym-721053"></a>

## UE::PropertyBinding::FCachedBindingData::GetWeakOwner

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 116 · prototype

```
TWeakObjectPtr<> UE::PropertyBinding::FCachedBindingData::GetWeakOwner() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721085)

<a id="sym-721054"></a>

## UE::PropertyBinding::FCachedBindingData::GetOwner

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 117 · prototype

```
UObject * UE::PropertyBinding::FCachedBindingData::GetOwner() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721086)

<a id="sym-721055"></a>

## UE::PropertyBinding::FCachedBindingData::GetPropertyHandle

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 118 · prototype

```
const IPropertyHandle * UE::PropertyBinding::FCachedBindingData::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721087)

<a id="sym-721056"></a>

## UE::PropertyBinding::FCachedBindingData::GetSourcePath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 119 · prototype

```
const FPropertyBindingPath & UE::PropertyBinding::FCachedBindingData::GetSourcePath() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721088)

<a id="sym-721057"></a>

## UE::PropertyBinding::FCachedBindingData::GetTargetPath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 120 · prototype

```
const FPropertyBindingPath & UE::PropertyBinding::FCachedBindingData::GetTargetPath() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721089)

<a id="sym-721058"></a>

## UE::PropertyBinding::FCachedBindingData::GetAccessibleStructs

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 121 · prototype

```
TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> UE::PropertyBinding::FCachedBindingData::GetAccessibleStructs() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721090)

<a id="sym-721059"></a>

## UE::PropertyBinding::FCachedBindingData::GetEdGraphSchema

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 122 · prototype

```
TNotNull<const UEdGraphSchema_K2 * > UE::PropertyBinding::FCachedBindingData::GetEdGraphSchema() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720974)

<a id="sym-721060"></a>

## UE::PropertyBinding::FCachedBindingData::GetFormatableText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 124 · prototype

```
FText UE::PropertyBinding::FCachedBindingData::GetFormatableText() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721091)

<a id="sym-721061"></a>

## UE::PropertyBinding::FCachedBindingData::GetFormatableTooltipText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 125 · prototype

```
FText UE::PropertyBinding::FCachedBindingData::GetFormatableTooltipText() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721092)

<a id="sym-721062"></a>

## UE::PropertyBinding::FCachedBindingData::IsPropertyReference

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 127 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::IsPropertyReference(const FProperty & InProperty)
```

[Разбор связанной реализации](symbols-0721.md#sym-720942)

<a id="sym-721063"></a>

## UE::PropertyBinding::FCachedBindingData::UpdateSourcePropertyPath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 128 · prototype

```
void UE::PropertyBinding::FCachedBindingData::UpdateSourcePropertyPath(TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,const FPropertyBindingPath & InSourcePath,FString & OutString)
```

[Разбор связанной реализации](symbols-0721.md#sym-720943)

<a id="sym-721064"></a>

## UE::PropertyBinding::FCachedBindingData::UpdatePropertyReferenceTooltip

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 129 · prototype

```
void UE::PropertyBinding::FCachedBindingData::UpdatePropertyReferenceTooltip(const FProperty & InProperty,FTextBuilder & InOutTextBuilder) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720944)

<a id="sym-721065"></a>

## UE::PropertyBinding::FCachedBindingData::CanBindToContextStructInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 130 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::CanBindToContextStructInternal(const UStruct * InStruct,int32 InStructIndex)
```

[Разбор связанной реализации](symbols-0721.md#sym-720959)

<a id="sym-721066"></a>

## UE::PropertyBinding::FCachedBindingData::CanAcceptPropertyOrChildrenInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 131 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::CanAcceptPropertyOrChildrenInternal(const FProperty & InProperty,TConstArrayView<FBindingChainElement> InBindingChain)
```

Реализация для этой записи пока не установлена.

<a id="sym-721067"></a>

## UE::PropertyBinding::FCachedBindingData::AddBindingInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 132 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::AddBindingInternal(TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,FPropertyBindingPath & InOutSourcePath,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0721.md#sym-720950)

<a id="sym-721068"></a>

## UE::PropertyBinding::FCachedBindingData::AddPropertyInfoOverride

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 134 · prototype

```
void UE::PropertyBinding::FCachedBindingData::AddPropertyInfoOverride(const FProperty & InProperty,TArray<TSharedPtr<const UE::PropertyBinding::FPropertyInfoOverride>> & OutPropertyInfoOverrides) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720953)

<a id="sym-721069"></a>

## UE::PropertyBinding::FCachedBindingData::GetSourceDataViewForNewBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 135 · prototype

```
void UE::PropertyBinding::FCachedBindingData::GetSourceDataViewForNewBinding(TNotNull<IPropertyBindingBindingCollectionOwner * > InBindingsOwner,TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,FPropertyBindingDataView & OutSourceDataView)
```

[Разбор связанной реализации](symbols-0721.md#sym-720947)

<a id="sym-721070"></a>

## UE::PropertyBinding::FCachedBindingData::GetPinTypeAndIconForProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 146 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::GetPinTypeAndIconForProperty(const FProperty & InProperty,FPropertyBindingDataView InTargetDataView,FEdGraphPinType & OutPinType,FName & OutIconName) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720939)

<a id="sym-721071"></a>

## UE::PropertyBinding::FCachedBindingData::GetPinTypeAndIconForProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 148 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::GetPinTypeAndIconForProperty(const FProperty & InProperty,FPropertyBindingDataView InTargetDataView,FEdGraphPinType & OutPinType,const FSlateBrush * & OutIconBrush) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720940)

<a id="sym-721072"></a>

## UE::PropertyBinding::FCachedBindingData::GetPinInfoForProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 149 · prototype

```
FPinInfo UE::PropertyBinding::FCachedBindingData::GetPinInfoForProperty(TNotNull<const FProperty * > InProperty,FPropertyBindingDataView InTargetDataView) const
```

Реализация для этой записи пока не установлена.

<a id="sym-721073"></a>

## UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 150 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionText(FConstStructView InPropertyFunctionStructView,FText & OutText) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720960)

<a id="sym-721074"></a>

## UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionTooltipText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 151 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionTooltipText(FConstStructView InPropertyFunctionStructView,FText & OutText) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720961)

<a id="sym-721075"></a>

## UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionIconColor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 152 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionIconColor(FConstStructView InPropertyFunctionStructView,FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720962)

<a id="sym-721076"></a>

## UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionImage

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 153 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionImage(FConstStructView InPropertyFunctionStructView,const FSlateBrush * & OutImage) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720963)

<a id="sym-721077"></a>

## UE::PropertyBinding::FCachedBindingData::DeterminePropertiesCompatibilityInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 156 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::DeterminePropertiesCompatibilityInternal(const FProperty * InSourceProperty,const FProperty * InTargetProperty,const void * InSourcePropertyValue,const void * InTargetPropertyValue,bool & bOutAreCompatible) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720964)

Комментарий исходника

```
@return whether the compatibility has been evaluated.
```

<a id="sym-721078"></a>

## UE::PropertyBinding::FCachedBindingData::DeterminePropertyAndContextStructCompatibleInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 162 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::DeterminePropertyAndContextStructCompatibleInternal(const UStruct * SourceStruct,const FProperty * TargetProperty) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720956)

<a id="sym-721079"></a>

## UE::PropertyBinding::FCachedBindingData::UpdateData

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 164 · prototype

```
void UE::PropertyBinding::FCachedBindingData::UpdateData()
```

[Разбор связанной реализации](symbols-0721.md#sym-720945)

<a id="sym-721080"></a>

## UE::PropertyBinding::FCachedBindingData::ConditionallyUpdateData

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 167 · prototype

```
void UE::PropertyBinding::FCachedBindingData::ConditionallyUpdateData()
```

[Разбор связанной реализации](symbols-0721.md#sym-720975)

<a id="sym-721081"></a>

## UE::PropertyBinding::FCachedBindingData::ArePropertyAndContextStructCompatible

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 168 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::ArePropertyAndContextStructCompatible(const UStruct * SourceStruct,const FProperty * TargetProperty) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720955)

<a id="sym-721082"></a>

## UE::PropertyBinding::FCachedBindingData::ArePropertiesCompatible

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 169 · prototype

```
bool UE::PropertyBinding::FCachedBindingData::ArePropertiesCompatible(const FProperty * SourceProperty,const FProperty * TargetProperty,const void * SourcePropertyValue,const void * TargetPropertyValue) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720957)

<a id="sym-721083"></a>

## UE::PropertyBinding::FCachedBindingData::GetBindableStructDescriptor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 195 · function

```
TConstStructView<FPropertyBindingBindableStructDescriptor> UE::PropertyBinding::FCachedBindingData::GetBindableStructDescriptor(const int32 InStructIndex) const
```

AST · строки 195–199

```
197 Вызывает check(InStructIndex >= 0 && InStructIndex < AccessibleStructs.Num())
198 Возвращает AccessibleStructs[InStructIndex]
```

<a id="sym-721084"></a>

## UE::PropertyBinding::FCachedBindingData::GetMutableBindableStructDescriptor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 201 · function

```
TStructView<FPropertyBindingBindableStructDescriptor> UE::PropertyBinding::FCachedBindingData::GetMutableBindableStructDescriptor(const int32 InStructIndex)
```

AST · строки 201–205

```
203 Вызывает check(InStructIndex >= 0 && InStructIndex < AccessibleStructs.Num())
204 Возвращает AccessibleStructs[InStructIndex]
```

<a id="sym-721085"></a>

## UE::PropertyBinding::FCachedBindingData::GetWeakOwner

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 207 · function

```
TWeakObjectPtr<> UE::PropertyBinding::FCachedBindingData::GetWeakOwner() const
```

Возвращает результат WeakBindingsOwner.GetWeakObjectPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает WeakBindingsOwner.GetWeakObjectPtr()
```

<a id="sym-721086"></a>

## UE::PropertyBinding::FCachedBindingData::GetOwner

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 212 · function

```
UObject * UE::PropertyBinding::FCachedBindingData::GetOwner() const
```

Возвращает результат WeakBindingsOwner.GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает WeakBindingsOwner.GetObject()
```

<a id="sym-721087"></a>

## UE::PropertyBinding::FCachedBindingData::GetPropertyHandle

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 217 · function

```
const IPropertyHandle * UE::PropertyBinding::FCachedBindingData::GetPropertyHandle() const
```

Возвращает результат PropertyHandle.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает PropertyHandle.Get()
```

<a id="sym-721088"></a>

## UE::PropertyBinding::FCachedBindingData::GetSourcePath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 222 · function

```
const FPropertyBindingPath & UE::PropertyBinding::FCachedBindingData::GetSourcePath() const
```

Границы Ctags · строки 222–225

```
224 Возвращает CachedSourcePath
```

<a id="sym-721089"></a>

## UE::PropertyBinding::FCachedBindingData::GetTargetPath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 227 · function

```
const FPropertyBindingPath & UE::PropertyBinding::FCachedBindingData::GetTargetPath() const
```

Границы Ctags · строки 227–230

```
229 Возвращает TargetPath
```

<a id="sym-721090"></a>

## UE::PropertyBinding::FCachedBindingData::GetAccessibleStructs

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 232 · function

```
TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> UE::PropertyBinding::FCachedBindingData::GetAccessibleStructs() const
```

AST · строки 232–235

```
234 Возвращает AccessibleStructs
```

<a id="sym-721091"></a>

## UE::PropertyBinding::FCachedBindingData::GetFormatableText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 237 · function

```
FText UE::PropertyBinding::FCachedBindingData::GetFormatableText() const
```

AST · строки 237–240

```
239 Возвращает FormatableText
```

<a id="sym-721092"></a>

## UE::PropertyBinding::FCachedBindingData::GetFormatableTooltipText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 242 · function

```
FText UE::PropertyBinding::FCachedBindingData::GetFormatableTooltipText() const
```

AST · строки 242–245

```
244 Возвращает FormatableTooltipText
```

<a id="sym-721093"></a>

## FPropertyBindingExtension::IsPropertyExtendable

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 254 · prototype

```
bool FPropertyBindingExtension::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720977)

Комментарий исходника

```
~ Begin IDetailPropertyExtensionHandler
```

<a id="sym-721094"></a>

## FPropertyBindingExtension::ExtendWidgetRow

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 255 · prototype

```
void FPropertyBindingExtension::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0721.md#sym-720978)

<a id="sym-721095"></a>

## FPropertyBindingExtension::CreateCachedBindingData

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 259 · prototype

```
TSharedPtr<UE::PropertyBinding::FCachedBindingData> FPropertyBindingExtension::CreateCachedBindingData(IPropertyBindingBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath,const TSharedPtr<IPropertyHandle> & InPropertyHandle,TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> InAccessibleStructs) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720999)

<a id="sym-721096"></a>

## FPropertyBindingExtension::CanBindToProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 260 · prototype

```
bool FPropertyBindingExtension::CanBindToProperty(const FPropertyBindingPath & InTargetPath,const IPropertyHandle & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721009)

<a id="sym-721097"></a>

## FPropertyBindingExtension::GetDisallowedPropertyFlags

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 261 · prototype

```
uint64 FPropertyBindingExtension::GetDisallowedPropertyFlags() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721010)

<a id="sym-721098"></a>

## FPropertyBindingExtension::GetPromotionToParameterOverrideInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 269 · prototype

```
bool FPropertyBindingExtension::GetPromotionToParameterOverrideInternal(const FProperty & InProperty,bool & bOutOverride) const
```

[Разбор связанной реализации](symbols-0721.md#sym-721000)

Комментарий исходника

```
The optional override criteria of whether the property can be promoted to parameter 
@param InProperty the property to be tested upon
@param bOutOverride Whether the property should be promoted to parameter, if the return value is true
@return Whether the promotion criteria is overridden for this property
```

<a id="sym-721099"></a>

## FPropertyBindingExtension::UpdateContextStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 270 · prototype

```
void FPropertyBindingExtension::UpdateContextStruct(TConstStructView<FPropertyBindingBindableStructDescriptor> InStructDesc,FBindingContextStruct & InOutContextStruct,TMap<FString,FText> & InOutSectionNames) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721001)

<a id="sym-721100"></a>

## FPropertyBindingExtension::CustomizeDetailWidgetRow

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 271 · prototype

```
void FPropertyBindingExtension::CustomizeDetailWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,IPropertyBindingBindingCollectionOwner * InBindingsOwner,TSharedPtr<IPropertyHandle> InPropertyHandle,const FPropertyBindingPath & InTargetPath,TSharedPtr<UE::PropertyBinding::FCachedBindingData> InCachedBindingData) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721002)

<a id="sym-721101"></a>

## FPropertyBindingExtension::CustomizePropertyBindingWidgetArgs

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 273 · prototype

```
void FPropertyBindingExtension::CustomizePropertyBindingWidgetArgs(FPropertyBindingWidgetArgs & Args,IPropertyBindingBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath,TSharedPtr<UE::PropertyBinding::FCachedBindingData> InCachedBindingData)
```

[Разбор связанной реализации](symbols-0722.md#sym-721008)

<a id="sym-721102"></a>

## FPropertyBindingExtension::CustomizeWidgetArgs

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 276 · function

```
void FPropertyBindingExtension::CustomizeWidgetArgs(FPropertyBindingWidgetArgs & Args,IPropertyBindingBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath,TSharedPtr<UE::PropertyBinding::FCachedBindingData> InCachedBindingData)
```

Передаёт управление CustomizePropertyBindingWidgetArgs с аргументами Args, InBindingsOwner, InTargetPath, InCachedBindingData. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает CustomizePropertyBindingWidgetArgs(Args, InBindingsOwner, InTargetPath, InCachedBindingData)
```

<a id="sym-721103"></a>

## FPropertyBindingExtension::CanBindToArrayElements

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 281 · prototype

```
bool FPropertyBindingExtension::CanBindToArrayElements() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721012)

<a id="sym-721104"></a>

## FPropertyBindingExtension::GetEdGraphSchema

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 282 · prototype

```
TNotNull<const UEdGraphSchema_K2 * > FPropertyBindingExtension::GetEdGraphSchema() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721013)

<a id="sym-721105"></a>

## FPropertyBindingExtension::WrapValueWidget

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 284 · prototype

```
void FPropertyBindingExtension::WrapValueWidget(FDetailWidgetRow & InWidgetRow,const TSharedPtr<UE::PropertyBinding::FCachedBindingData> & InCachedBindingData) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721003)

<a id="sym-721106"></a>

## FPropertyBindingExtension::CustomizeResetToDefault

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 285 · prototype

```
void FPropertyBindingExtension::CustomizeResetToDefault(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const TSharedPtr<IPropertyHandle> & InPropertyHandle,const TSharedPtr<UE::PropertyBinding::FCachedBindingData> & InCachedBindingData) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721005)

<a id="sym-721107"></a>

## FPropertyBindingExtension::MakeContextStructWidget

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 288 · prototype

```
TSharedRef<SWidget> FPropertyBindingExtension::MakeContextStructWidget(const FPropertyBindingBindableStructDescriptor & InContextStruct)
```

[Разбор связанной реализации](symbols-0722.md#sym-721014)

<a id="sym-721108"></a>

## FPropertyBindingExtension::MakeContextStructWidget

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 289 · prototype

```
TSharedRef<SWidget> FPropertyBindingExtension::MakeContextStructWidget(TNotNull<const UEdGraphSchema_K2 * > Schema,const FPropertyBindingBindableStructDescriptor & InContextStruct)
```

[Разбор связанной реализации](symbols-0722.md#sym-721015)

<a id="sym-721109"></a>

## FPropertyBindingExtension::CanPromoteToParameter

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingExtension.h, строка 292 · prototype

```
bool FPropertyBindingExtension::CanPromoteToParameter(const TSharedPtr<IPropertyHandle> & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721011)

<a id="sym-721110"></a>

## IPropertyBindingUtilsEditorModule::Get

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingUtilsEditorModule.h, строка 21 · function

```
IPropertyBindingUtilsEditorModule & IPropertyBindingUtilsEditorModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IPropertyBindingUtilsEditorModule>("PropertyBindingUtilsEditorModule")
```

<a id="sym-721111"></a>

## IPropertyBindingUtilsEditorModule::IsAvailable

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/PropertyBindingUtilsEditorModule.h, строка 31 · function

```
bool IPropertyBindingUtilsEditorModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("PropertyBindingUtilsEditorModule")
```

<a id="sym-721112"></a>

## UE::PropertyBinding::SBindingView::DECLARE_DELEGATE_RetVal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/Widgets/SPropertyBindingView.h, строка 33 · prototype

```
UE::PropertyBinding::SBindingView::DECLARE_DELEGATE_RetVal(const FPropertyBindingBindingCollection *,FOnGetBindingCollection)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (const FPropertyBindingBindingCollection *,FOnGetBindingCollection). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-721113"></a>

## UE::PropertyBinding::SBindingView::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/Widgets/SPropertyBindingView.h, строка 34 · prototype

```
UE::PropertyBinding::SBindingView::DECLARE_DELEGATE_TwoParams(FOnBindingClicked,bool bInIsStruct,const FPropertyBindingPath & InBindingPath)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBindingClicked,bool bInIsStruct,const FPropertyBindingPath & InBindingPath). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-721114"></a>

## UE::PropertyBinding::SBindingView::SLATE_BEGIN_ARGS

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/Widgets/SPropertyBindingView.h, строка 36 · function

```
UE::PropertyBinding::SBindingView::SLATE_BEGIN_ARGS(SBindingView)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-721115"></a>

## UE::PropertyBinding::SBindingView::SLATE_EVENT

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/Widgets/SPropertyBindingView.h, строка 38 · prototype

```
UE::PropertyBinding::SBindingView::SLATE_EVENT(FOnGetBindingCollection,GetBindingCollection)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-721116"></a>

## UE::PropertyBinding::SBindingView::Tick

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/Widgets/SPropertyBindingView.h, строка 45 · prototype

```
void UE::PropertyBinding::SBindingView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0722.md#sym-721028)

<a id="sym-721117"></a>

## UE::PropertyBinding::SBindingView::RequestRefresh

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/Widgets/SPropertyBindingView.h, строка 48 · prototype

```
void UE::PropertyBinding::SBindingView::RequestRefresh()
```

[Разбор связанной реализации](symbols-0722.md#sym-721027)

<a id="sym-721118"></a>

## UE::PropertyBinding::SBindingView::HandleGenerateRow

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Public/Widgets/SPropertyBindingView.h, строка 50 · prototype

```
TSharedRef<ITableRow> UE::PropertyBinding::SBindingView::HandleGenerateRow(TSharedPtr<FItem> Value,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0722.md#sym-721030)

<a id="sym-721119"></a>

## FPropertyBindingUtilsTest_PropertyPathOffset::InstantTest

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsTestSuite/Private/PropertyBindingUtilsTest.cpp, строка 18 · function

```
bool FPropertyBindingUtilsTest_PropertyPathOffset::InstantTest()
```

AST · строки 18–38

```
20 Объявляет — FPropertyBindingPath Path;
21 Объявляет — const bool bParseResult = Path.FromString(TEXT("StructB.B"));
23 Вызывает AITEST_TRUE("Parsing path should succeeed", bParseResult)
24 Вызывает AITEST_EQUAL("Should have 2 path segments", Path.NumSegments(), 2)
26 Объявляет — FString ResolveErrors;
27 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
28 Объявляет — const bool bResolveResult = Path.ResolveIndirections(FPropertyBindingUtilsTest_PropertyStruct::StaticStruct(), Indirections, &ResolveErrors);
30 Вызывает AITEST_TRUE("Resolve path should succeeed", bResolveResult)
31 Вызывает AITEST_EQUAL("Should have no resolve errors", ResolveErrors.Len(), 0)
33 Вызывает AITEST_EQUAL("Should have 2 indirections", Indirections.Num(), 2)
34 Вызывает AITEST_EQUAL("Indirection 0 should be Offset type", Indirections[0].GetAccessType(), EPropertyBindingPropertyAccessType::Offset)
35 Вызывает AITEST_EQUAL("Indirection 1 should be Offset type", Indirections[1].GetAccessType(), EPropertyBindingPropertyAccessType::Offset)
37 Возвращает true
```

<a id="sym-721120"></a>

## FPropertyBindingUtilsTest_PropertyPathParseFail::InstantTest

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsTestSuite/Private/PropertyBindingUtilsTest.cpp, строка 44 · function

```
bool FPropertyBindingUtilsTest_PropertyPathParseFail::InstantTest()
```

AST · строки 44–77

```
47 Объявляет — FPropertyBindingPath Path;
48 Объявляет — const bool bParseResult = Path.FromString(TEXT(""));
49 Вызывает AITEST_TRUE("Parsing path should succeed", bParseResult)
53 Объявляет — FPropertyBindingPath Path;
54 Объявляет — const bool bParseResult = Path.FromString(TEXT("StructB.[0]B"));
55 Вызывает AITEST_FALSE("Parsing path should fail", bParseResult)
59 Объявляет — FPropertyBindingPath Path;
60 Объявляет — const bool bParseResult = Path.FromString(TEXT("StructB..NoThere"));
61 Вызывает AITEST_FALSE("Parsing path should fail", bParseResult)
65 Объявляет — FPropertyBindingPath Path;
66 Объявляет — const bool bParseResult = Path.FromString(TEXT("."));
67 Вызывает AITEST_FALSE("Parsing path should fail", bParseResult)
71 Объявляет — FPropertyBindingPath Path;
72 Объявляет — const bool bParseResult = Path.FromString(TEXT("StructB..B"));
73 Вызывает AITEST_FALSE("Parsing path should fail", bParseResult)
76 Возвращает true
```

<a id="sym-721121"></a>

## FPropertyBindingUtilsTest_PropertyPathOffsetFail::InstantTest

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsTestSuite/Private/PropertyBindingUtilsTest.cpp, строка 83 · function

```
bool FPropertyBindingUtilsTest_PropertyPathOffsetFail::InstantTest()
```

AST · строки 83–101

```
85 Объявляет — FPropertyBindingPath Path;
86 Объявляет — const bool bParseResult = Path.FromString(TEXT("StructB.Q"));
88 Вызывает AITEST_TRUE("Parsing path should succeeed", bParseResult)
89 Вызывает AITEST_EQUAL("Should have 2 path segments", Path.NumSegments(), 2)
91 Объявляет — FString ResolveErrors;
92 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
93 Объявляет — const bool bResolveResult = Path.ResolveIndirections(FPropertyBindingUtilsTest_PropertyStruct::StaticStruct(), Indirections, &ResolveErrors);
95 Вызывает AITEST_FALSE("Resolve path should not succeeed", bResolveResult)
96 Вызывает AITEST_NOT_EQUAL("Should have errors", ResolveErrors.Len(), 0)
98 Вызывает AITEST_EQUAL("Should have 0 indirections", Indirections.Num(), 0)
100 Возвращает true
```

<a id="sym-721122"></a>

## FPropertyBindingUtilsTest_PropertyPathObject::InstantTest

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsTestSuite/Private/PropertyBindingUtilsTest.cpp, строка 107 · function

```
bool FPropertyBindingUtilsTest_PropertyPathObject::InstantTest()
```

AST · строки 107–125

```
109 Объявляет — FPropertyBindingPath Path;
110 Объявляет — const bool bParseResult = Path.FromString(TEXT("InstancedObject.A"));
112 Вызывает AITEST_TRUE("Parsing path should succeeed", bParseResult)
113 Вызывает AITEST_EQUAL("Should have 2 path segments", Path.NumSegments(), 2)
115 Объявляет — UPropertyBindingUtilsTest_PropertyObject* Object = NewObject<UPropertyBindingUtilsTest_PropertyObject>();
116 Записывает в Object->InstancedObject значение NewObject<UPropertyBindingUtilsTest_PropertyObjectInstanced>()
118 Объявляет — const bool bUpdateResult = Path.UpdateSegmentsFromValue(FPropertyBindingDataView(Object));
120 Вызывает AITEST_TRUE("Update instance types should succeeed", bUpdateResult)
121 Вызывает AITEST_TRUE("Path segment 0 instance type should be UPropertyBindingUtilsTest_PropertyObjectInstanced", Path.GetSegment(0).GetInstanceStruct() == UPropertyBindingUtilsTest_PropertyObjectInstanced::StaticClass())
122 Вызывает AITEST_TRUE("Path segment 1 instance type should be nullptr", Path.GetSegment(1).GetInstanceStruct() == nullptr)
124 Возвращает true
```

<a id="sym-721123"></a>

## FPropertyBindingUtilsTest_PropertyPathWrongObject::InstantTest

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsTestSuite/Private/PropertyBindingUtilsTest.cpp, строка 131 · function

```
bool FPropertyBindingUtilsTest_PropertyPathWrongObject::InstantTest()
```

AST · строки 131–167

```
133 Объявляет — FPropertyBindingPath Path;
134 Объявляет — const bool bParseResult = Path.FromString(TEXT("InstancedObject.B"));
136 Вызывает AITEST_TRUE("Parsing path should succeeed", bParseResult)
137 Вызывает AITEST_EQUAL("Should have 2 path segments", Path.NumSegments(), 2)
139 Объявляет — UPropertyBindingUtilsTest_PropertyObject* Object = NewObject<UPropertyBindingUtilsTest_PropertyObject>();
141 Записывает в Object->InstancedObject значение NewObject<UPropertyBindingUtilsTest_PropertyObjectInstancedWithB>()
143 Объявляет — FString ResolveErrors;
144 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
145 Объявляет — const bool bResolveResult = Path.ResolveIndirectionsWithValue(FPropertyBindingDataView(Object), Indirections, &ResolveErrors);
147 Вызывает AITEST_TRUE("Resolve path should succeeed", bResolveResult)
148 Вызывает AITEST_EQUAL("Should have 2 indirections", Indirections.Num(), 2)
149 Вызывает AITEST_TRUE("Object ", Indirections[0].GetAccessType() == EPropertyBindingPropertyAccessType::ObjectInstance)
150 Вызывает AITEST_TRUE("Object ", Indirections[0].GetContainerStruct() == Object->GetClass())
151 Вызывает AITEST_TRUE("Object ", Indirections[0].GetInstanceStruct() == UPropertyBindingUtilsTest_PropertyObjectInstancedWithB::StaticClass())
152 Вызывает AITEST_EQUAL("Should not have error", ResolveErrors.Len(), 0)
155 Записывает в Object->InstancedObject значение NewObject<UPropertyBindingUtilsTest_PropertyObjectInstanced>()
157 Объявляет — FString ResolveErrors;
158 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
159 Объявляет — const bool bResolveResult = Path.ResolveIndirectionsWithValue(FPropertyBindingDataView(Object), Indirections, &ResolveErrors);
161 Вызывает AITEST_FALSE("Resolve path should fail", bResolveResult)
162 Вызывает AITEST_EQUAL("Should have 0 indirections", Indirections.Num(), 0)
163 Вызывает AITEST_NOT_EQUAL("Should have error", ResolveErrors.Len(), 0)
166 Возвращает true
```

<a id="sym-721124"></a>

## FPropertyBindingUtilsTest_PropertyPathArray::InstantTest

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsTestSuite/Private/PropertyBindingUtilsTest.cpp, строка 173 · function

```
bool FPropertyBindingUtilsTest_PropertyPathArray::InstantTest()
```

AST · строки 173–199

```
175 Объявляет — FPropertyBindingPath Path;
176 Объявляет — const bool bParseResult = Path.FromString(TEXT("ArrayOfInts[1]"));
178 Вызывает AITEST_TRUE("Parsing path should succeeed", bParseResult)
179 Вызывает AITEST_EQUAL("Should have 1 path segments", Path.NumSegments(), 1)
181 Объявляет — UPropertyBindingUtilsTest_PropertyObject* Object = NewObject<UPropertyBindingUtilsTest_PropertyObject>();
182 Вызывает Object->ArrayOfInts.Add(42)
183 Вызывает Object->ArrayOfInts.Add(123)
185 Объявляет — FString ResolveErrors;
186 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
187 Объявляет — const bool bResolveResult = Path.ResolveIndirectionsWithValue(FPropertyBindingDataView(Object), Indirections, &ResolveErrors);
189 Вызывает AITEST_TRUE("Resolve path should succeeed", bResolveResult)
190 Вызывает AITEST_EQUAL("Should have no resolve errors", ResolveErrors.Len(), 0)
191 Вызывает AITEST_EQUAL("Should have 2 indirections", Indirections.Num(), 2)
192 Вызывает AITEST_EQUAL("Indirection 0 should be IndexArray type", Indirections[0].GetAccessType(), EPropertyBindingPropertyAccessType::IndexArray)
193 Вызывает AITEST_EQUAL("Indirection 1 should be Offset type", Indirections[1].GetAccessType(), EPropertyBindingPropertyAccessType::Offset)
195 Объявляет — const int32 Value = *reinterpret_cast<const int32*>(Indirections[1].GetPropertyAddress());
196 Вызывает AITEST_EQUAL("Value should be 123", Value, 123)
198 Возвращает true
```

<a id="sym-721125"></a>

## FPropertyBindingUtilsTest_PropertyPathArrayInvalidIndex::InstantTest

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsTestSuite/Private/PropertyBindingUtilsTest.cpp, строка 205 · function

```
bool FPropertyBindingUtilsTest_PropertyPathArrayInvalidIndex::InstantTest()
```

AST · строки 205–224

```
207 Объявляет — FPropertyBindingPath Path;
208 Объявляет — const bool bParseResult = Path.FromString(TEXT("ArrayOfInts[123]"));
210 Вызывает AITEST_TRUE("Parsing path should succeeed", bParseResult)
211 Вызывает AITEST_EQUAL("Should have 1 path segments", Path.NumSegments(), 1)
213 Объявляет — UPropertyBindingUtilsTest_PropertyObject* Object = NewObject<UPropertyBindingUtilsTest_PropertyObject>();
214 Вызывает Object->ArrayOfInts.Add(42)
215 Вызывает Object->ArrayOfInts.Add(123)
217 Объявляет — FString ResolveErrors;
218 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
219 Объявляет — const bool bResolveResult = Path.ResolveIndirectionsWithValue(FPropertyBindingDataView(Object), Indirections, &ResolveErrors);
221 Вызывает AITEST_FALSE("Resolve path should fail", bResolveResult)
223 Возвращает true
```

<a id="sym-721126"></a>

## FPropertyBindingUtilsTest_PropertyPathArrayOfStructs::InstantTest

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsTestSuite/Private/PropertyBindingUtilsTest.cpp, строка 230 · function

```
bool FPropertyBindingUtilsTest_PropertyPathArrayOfStructs::InstantTest()
```

AST · строки 230–276

```
232 Объявляет — FPropertyBindingPath Path1;
233 Вызывает Path1.FromString(TEXT("ArrayOfStruct[0].B"))
235 Объявляет — FPropertyBindingPath Path2;
236 Вызывает Path2.FromString(TEXT("ArrayOfStruct[2].StructB.B"))
238 Объявляет — UPropertyBindingUtilsTest_PropertyObject* Object = NewObject<UPropertyBindingUtilsTest_PropertyObject>();
239 Записывает в Object->ArrayOfStruct.AddDefaulted_GetRef().B значение 3
240 Вызывает Object->ArrayOfStruct.AddDefaulted()
241 Записывает в Object->ArrayOfStruct.AddDefaulted_GetRef().StructB.B значение 42
244 Объявляет — FString ResolveErrors;
245 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
246 Объявляет — const bool bResolveResult = Path1.ResolveIndirectionsWithValue(FPropertyBindingDataView(Object), Indirections, &ResolveErrors);
248 Вызывает AITEST_TRUE("Resolve path1 should succeeed", bResolveResult)
249 Вызывает AITEST_EQUAL("Should have no resolve errors", ResolveErrors.Len(), 0)
250 Вызывает AITEST_EQUAL("Should have 3 indirections", Indirections.Num(), 3)
251 Вызывает AITEST_EQUAL("Indirection 0 should be ArrayIndex type", Indirections[0].GetAccessType(), EPropertyBindingPropertyAccessType::IndexArray)
252 Вызывает AITEST_EQUAL("Indirection 1 should be Offset type", Indirections[1].GetAccessType(), EPropertyBindingPropertyAccessType::Offset)
253 Вызывает AITEST_EQUAL("Indirection 2 should be Offset type", Indirections[2].GetAccessType(), EPropertyBindingPropertyAccessType::Offset)
255 Объявляет — const int32 Value = *reinterpret_cast<const int32*>(Indirections[2].GetPropertyAddress());
256 Вызывает AITEST_EQUAL("Value should be 3", Value, 3)
260 Объявляет — FString ResolveErrors;
261 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
262 Объявляет — const bool bResolveResult = Path2.ResolveIndirectionsWithValue(FPropertyBindingDataView(Object), Indirections, &ResolveErrors);
264 Вызывает AITEST_TRUE("Resolve path2 should succeeed", bResolveResult)
265 Вызывает AITEST_EQUAL("Should have no resolve errors", ResolveErrors.Len(), 0)
266 Вызывает AITEST_EQUAL("Should have 4 indirections", Indirections.Num(), 4)
267 Вызывает AITEST_EQUAL("Indirection 0 should be ArrayIndex type", Indirections[0].GetAccessType(), EPropertyBindingPropertyAccessType::IndexArray)
268 Вызывает AITEST_EQUAL("Indirection 1 should be Offset type", Indirections[1].GetAccessType(), EPropertyBindingPropertyAccessType::Offset)
269 Вызывает AITEST_EQUAL("Indirection 2 should be Offset type", Indirections[2].GetAccessType(), EPropertyBindingPropertyAccessType::Offset)
270 Вызывает AITEST_EQUAL("Indirection 3 should be Offset type", Indirections[3].GetAccessType(), EPropertyBindingPropertyAccessType::Offset)
272 Объявляет — const int32 Value = *reinterpret_cast<const int32*>(Indirections[3].GetPropertyAddress());
273 Вызывает AITEST_EQUAL("Value should be 42", Value, 42)
275 Возвращает true
```

<a id="sym-721127"></a>

## FPropertyBindingUtilsTest_PropertyPathArrayOfInstancedObjects::InstantTest

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsTestSuite/Private/PropertyBindingUtilsTest.cpp, строка 282 · function

```
bool FPropertyBindingUtilsTest_PropertyPathArrayOfInstancedObjects::InstantTest()
```

AST · строки 282–329

```
284 Объявляет — FPropertyBindingPath Path;
285 Вызывает Path.FromString(TEXT("ArrayOfInstancedStructs[0].B"))
287 Объявляет — FPropertyBindingUtilsTest_PropertyStruct Struct;
288 Записывает в Struct.B значение 123
290 Объявляет — UPropertyBindingUtilsTest_PropertyObject* Object = NewObject<UPropertyBindingUtilsTest_PropertyObject>();
291 Вызывает Object->ArrayOfInstancedStructs.Emplace(FConstStructView::Make(Struct))
293 Объявляет — const bool bUpdateResult = Path.UpdateSegmentsFromValue(FPropertyBindingDataView(Object));
294 Вызывает AITEST_TRUE("Update instance types should succeeed", bUpdateResult)
295 Вызывает AITEST_EQUAL("Should have 2 path segments", Path.NumSegments(), 2)
296 Вызывает AITEST_TRUE("Path segment 0 instance type should be FPropertyBindingUtilsTest_PropertyStruct", Path.GetSegment(0).GetInstanceStruct() == FPropertyBindingUtilsTest_PropertyStruct::StaticStruct())
297 Вызывает AITEST_TRUE("Path segment 1 instance type should be nullptr", Path.GetSegment(1).GetInstanceStruct() == nullptr)
300 Объявляет — FString ResolveErrors;
301 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
302 Объявляет — const bool bResolveResult = Path.ResolveIndirections(UPropertyBindingUtilsTest_PropertyObject::StaticClass(), Indirections, &ResolveErrors);
304 Вызывает AITEST_TRUE("Resolve path should succeeed", bResolveResult)
305 Вызывает AITEST_EQUAL("Should have no resolve errors", ResolveErrors.Len(), 0)
306 Вызывает AITEST_EQUAL("Should have 3 indirections", Indirections.Num(), 3)
307 Вызывает AITEST_EQUAL("Indirection 0 should be ArrayIndex type", Indirections[0].GetAccessType(), EPropertyBindingPropertyAccessType::IndexArray)
308 Вызывает AITEST_EQUAL("Indirection 1 should be StructInstance type", Indirections[1].GetAccessType(), EPropertyBindingPropertyAccessType::StructInstance)
309 Вызывает AITEST_EQUAL("Indirection 2 should be Offset type", Indirections[2].GetAccessType(), EPropertyBindingPropertyAccessType::Offset)
313 Объявляет — FString ResolveErrors;
314 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
315 Объявляет — const bool bResolveResult = Path.ResolveIndirectionsWithValue(FPropertyBindingDataView(Object), Indirections, &ResolveErrors);
317 Вызывает AITEST_TRUE("Resolve path should succeeed", bResolveResult)
318 Вызывает AITEST_EQUAL("Should have no resolve errors", ResolveErrors.Len(), 0)
319 Вызывает AITEST_EQUAL("Should have 3 indirections", Indirections.Num(), 3)
320 Вызывает AITEST_EQUAL("Indirection 0 should be ArrayIndex type", Indirections[0].GetAccessType(), EPropertyBindingPropertyAccessType::IndexArray)
321 Вызывает AITEST_EQUAL("Indirection 1 should be StructInstance type", Indirections[1].GetAccessType(), EPropertyBindingPropertyAccessType::StructInstance)
322 Вызывает AITEST_EQUAL("Indirection 2 should be Offset type", Indirections[2].GetAccessType(), EPropertyBindingPropertyAccessType::Offset)
324 Объявляет — const int32 Value = *reinterpret_cast<const int32*>(Indirections[2].GetPropertyAddress());
325 Вызывает AITEST_EQUAL("Value should be 123", Value, 123)
328 Возвращает true
```

<a id="sym-721128"></a>

## IPropertyBindingUtilsTestSuiteModule::Get

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsTestSuite/Public/PropertyBindingUtilsTestSuiteModule.h, строка 21 · function

```
IPropertyBindingUtilsTestSuiteModule & IPropertyBindingUtilsTestSuiteModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IPropertyBindingUtilsTestSuiteModule>("PropertyBindingUtilsTestSuiteModule")
```

<a id="sym-721129"></a>

## IPropertyBindingUtilsTestSuiteModule::IsAvailable

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsTestSuite/Public/PropertyBindingUtilsTestSuiteModule.h, строка 31 · function

```
bool IPropertyBindingUtilsTestSuiteModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("PropertyBindingUtilsTestSuiteModule")
```

<a id="sym-721130"></a>

## VSMain

Plugins/Runtime/RenderTrace/Shaders/Private/PhysicalMaterialSampler.usf, строка 20 · function

```
void VSMain(FVertexFactoryInput Input,out FPhysicalMaterialSamplerInterpolantsVSToPS Output)
```

AST · строки 20–37

```
25 Записывает в ResolvedView значение ResolveView()
26 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
27 Объявляет — float4 WorldPosition = VertexFactoryGetWorldPosition(Input, VFIntermediates);
29 Объявляет — half3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
30 Объявляет — FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, WorldPosition.xyz, TangentToLocal);
31 Записывает в Output.FactoryInterpolants значение VertexFactoryGetInterpolantsVSToPS(Input, VFIntermediates, VertexParameters)
33 Обновляет WorldPosition.xyz операцией += с GetMaterialWorldPositionOffset(VertexParameters)
34 Вызывает ApplyMaterialFirstPersonTransform(VertexParameters, WorldPosition.xyz)
35 Объявляет — float4 RasterizedWorldPosition = VertexFactoryGetRasterizedWorldPosition(Input, VFIntermediates, WorldPosition);
36 Записывает в Output.Position значение mul(RasterizedWorldPosition, ResolvedView.TranslatedWorldToClip)
```

<a id="sym-721131"></a>

## UpdateDominantMaterial

Plugins/Runtime/RenderTrace/Shaders/Private/PhysicalMaterialSampler.usf, строка 43 · function

```
float2 UpdateDominantMaterial(in float Index,in float Contribution,in float2 DominantMaterial)
```

AST · строки 43–51

```
45 Если (Contribution > DominantMaterial.y)
47   Записывает в DominantMaterial.x значение Index + 1
48   Записывает в DominantMaterial.y значение Contribution
50 Возвращает DominantMaterial
```

<a id="sym-721132"></a>

## CalcMaterialParameters

Plugins/Runtime/RenderTrace/Shaders/Private/PhysicalMaterialSampler.usf, строка 66 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,bIsFrontFace)
```

Вхождение вызова · строки 66–66

```
66 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, bIsFrontFace). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-721133"></a>

## GetMaterialCoverageAndClipping

Plugins/Runtime/RenderTrace/Shaders/Private/PhysicalMaterialSampler.usf, строка 67 · prototype

```
GetMaterialCoverageAndClipping(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 67–67

```
67 В теле другой функции вызывается GetMaterialCoverageAndClipping(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-721134"></a>

## UMaterialExpressionPhysicalMaterialOutput::UMaterialExpressionPhysicalMaterialOutput

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.cpp, строка 14 · function

```
UMaterialExpressionPhysicalMaterialOutput::UMaterialExpressionPhysicalMaterialOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–33

```
15 Инициализирует — : Super(ObjectInitializer)
17 Операция — struct FConstructorStatics { FText NAME_RenderTrace; FConstructorStatics() : NAME_RenderTrace(LOCTEXT("RenderTrace", "Render Trace")) { } }
25 Объявляет — static FConstructorStatics ConstructorStatics;
27 Ветка препроцессора — #if WITH_EDITORONLY_DATA
28   Вызывает MenuCategories.Add(ConstructorStatics.NAME_RenderTrace)
31   Вызывает Outputs.Reset()
```

<a id="sym-721135"></a>

## UMaterialExpressionPhysicalMaterialOutput::UMaterialExpressionPhysicalMaterialOutput::FConstructorStatics::FConstructorStatics

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.cpp, строка 20 · function

```
UMaterialExpressionPhysicalMaterialOutput::UMaterialExpressionPhysicalMaterialOutput::FConstructorStatics::FConstructorStatics()
```

AST · строки 20–23

```
21 Инициализирует — : NAME_RenderTrace(LOCTEXT("RenderTrace", "Render Trace"))
22 Пустое тело функции.
```

<a id="sym-721136"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetInputMaterialFromMap

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.cpp, строка 37 · function

```
const UPhysicalMaterial * UMaterialExpressionPhysicalMaterialOutput::GetInputMaterialFromMap(int32 Index) const
```

AST · строки 37–44

```
39 Если (Material != nullptr)
41   Возвращает Material->GetPhysicalMaterialFromMap(Index)
43 Возвращает nullptr
```

<a id="sym-721137"></a>

## UMaterialExpressionPhysicalMaterialOutput::FillMaterialNames

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.cpp, строка 46 · function

```
void UMaterialExpressionPhysicalMaterialOutput::FillMaterialNames()
```

AST · строки 46–58

```
48 Если (Material)
50   Объявляет — TArray<TObjectPtr<class UPhysicalMaterial>> MaterialArray;
51   Вызывает MaterialArray.Empty(Inputs.Num())
52   Перебор — for (auto& Input : Inputs)
54     Вызывает MaterialArray.Add(Input.PhysicalMaterial)
56   Вызывает Material->SetRenderTracePhysicalMaterialOutputs(MaterialArray)
```

<a id="sym-721138"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetCaption

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.cpp, строка 60 · function

```
void UMaterialExpressionPhysicalMaterialOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 60–63

```
62 Вызывает OutCaptions.Add(FString(TEXT("Physical Material Output")))
```

<a id="sym-721139"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetInputsView

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.cpp, строка 65 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionPhysicalMaterialOutput::GetInputsView()
```

AST · строки 65–74

```
67 Вызывает CachedInputs.Empty()
68 Вызывает CachedInputs.Reserve(Inputs.Num())
69 Перебор — for (auto& Input : Inputs)
71   Вызывает CachedInputs.Add(&Input.Input)
73 Возвращает CachedInputs
```

<a id="sym-721140"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetInput

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.cpp, строка 76 · function

```
FExpressionInput * UMaterialExpressionPhysicalMaterialOutput::GetInput(int32 InputIndex)
```

AST · строки 76–79

```
78 Возвращает Inputs.IsValidIndex(InputIndex) ? &Inputs[InputIndex].Input : nullptr
```

<a id="sym-721141"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetInputName

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.cpp, строка 81 · function

```
FName UMaterialExpressionPhysicalMaterialOutput::GetInputName(int32 InputIndex) const
```

AST · строки 81–89

```
83 Объявляет — UPhysicalMaterial* PhysicalMaterial = Inputs[InputIndex].PhysicalMaterial;
84 Если (PhysicalMaterial != nullptr)
86   Возвращает PhysicalMaterial->GetFName()
88 Возвращает NAME_None
```

<a id="sym-721142"></a>

## UMaterialExpressionPhysicalMaterialOutput::Compile

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.cpp, строка 91 · function

```
int32 UMaterialExpressionPhysicalMaterialOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 91–115

```
94 Если (OutputIndex > 16)
96   Возвращает CompilerError(Compiler, TEXT("PhysicalMaterialSampler.usf only supports 16 inputs."))
99 Если (Inputs.IsValidIndex(OutputIndex))
101   Если (Inputs[OutputIndex].PhysicalMaterial == nullptr)
103     Возвращает CompilerError(Compiler, TEXT("Physical material not set."))
106   Если (Inputs[OutputIndex].Input.Expression == nullptr)
108     Возвращает CompilerError(Compiler, TEXT("Input missing."))
111   Возвращает Compiler->CustomOutput(this, OutputIndex, Inputs[OutputIndex].Input.Compile(Compiler))
114 Возвращает INDEX_NONE
```

<a id="sym-721143"></a>

## UMaterialExpressionPhysicalMaterialOutput::PostLoad

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.cpp, строка 117 · function

```
void UMaterialExpressionPhysicalMaterialOutput::PostLoad()
```

AST · строки 117–121

```
119 Вызывает Super::PostLoad()
120 Вызывает FillMaterialNames()
```

<a id="sym-721144"></a>

## UMaterialExpressionPhysicalMaterialOutput::PostEditChangeProperty

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.cpp, строка 123 · function

```
void UMaterialExpressionPhysicalMaterialOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 123–140

```
125 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
127 Если (PropertyChangedEvent.MemberProperty)
129   Объявляет — const FName PropertyName = PropertyChangedEvent.MemberProperty->GetFName();
130   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionPhysicalMaterialOutput, Inputs))
132     Вызывает FillMaterialNames()
134     Если (GraphNode)
136       Вызывает GraphNode->ReconstructNode()
```

<a id="sym-721145"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetNumOutputs

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.cpp, строка 144 · function

```
int32 UMaterialExpressionPhysicalMaterialOutput::GetNumOutputs() const
```

Возвращает результат Inputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает Inputs.Num()
```

<a id="sym-721146"></a>

## FPhysicalMaterialTraceInput::GENERATED_USTRUCT_BODY

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 19 · prototype

```
FPhysicalMaterialTraceInput::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-721147"></a>

## FPhysicalMaterialTraceInput::FPhysicalMaterialTraceInput

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 27 · function

```
FPhysicalMaterialTraceInput::FPhysicalMaterialTraceInput()
```

AST · строки 27–29

```
28 Инициализирует — : PhysicalMaterial(nullptr)
29 Пустое тело функции.
```

<a id="sym-721148"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetInputMaterialFromMap

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 45 · prototype

```
UE_API const UPhysicalMaterial * UMaterialExpressionPhysicalMaterialOutput::GetInputMaterialFromMap(int32 Index) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721136)

<a id="sym-721149"></a>

## UMaterialExpressionPhysicalMaterialOutput::FillMaterialNames

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 46 · prototype

```
UE_API void UMaterialExpressionPhysicalMaterialOutput::FillMaterialNames()
```

[Разбор связанной реализации](symbols-0722.md#sym-721137)

<a id="sym-721150"></a>

## UMaterialExpressionPhysicalMaterialOutput::PostEditChangeProperty

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 49 · prototype

```
UE_API void UMaterialExpressionPhysicalMaterialOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0722.md#sym-721144)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-721151"></a>

## UMaterialExpressionPhysicalMaterialOutput::PostLoad

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 50 · prototype

```
UE_API void UMaterialExpressionPhysicalMaterialOutput::PostLoad()
```

[Разбор связанной реализации](symbols-0722.md#sym-721143)

<a id="sym-721152"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetCaption

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 54 · prototype

```
UE_API void UMaterialExpressionPhysicalMaterialOutput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721138)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-721153"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetInputsView

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 55 · prototype

```
UE_API TArrayView<FExpressionInput * > UMaterialExpressionPhysicalMaterialOutput::GetInputsView()
```

[Разбор связанной реализации](symbols-0722.md#sym-721139)

<a id="sym-721154"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetInput

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 56 · prototype

```
UE_API FExpressionInput * UMaterialExpressionPhysicalMaterialOutput::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-0722.md#sym-721140)

<a id="sym-721155"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetInputName

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 57 · prototype

```
UE_API FName UMaterialExpressionPhysicalMaterialOutput::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721141)

<a id="sym-721156"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetInputValueType

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 58 · function

```
EMaterialValueType UMaterialExpressionPhysicalMaterialOutput::GetInputValueType(int32 InputIndex)
```

AST · строки 58–58

```
58 Возвращает MCT_Float
```

<a id="sym-721157"></a>

## UMaterialExpressionPhysicalMaterialOutput::Compile

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 59 · prototype

```
UE_API int32 UMaterialExpressionPhysicalMaterialOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0722.md#sym-721142)

<a id="sym-721158"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetNumOutputs

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 64 · prototype

```
UE_API int32 UMaterialExpressionPhysicalMaterialOutput::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721145)

Комментарий исходника

```
~ Begin UMaterialExpressionCustomOutput Interface
```

<a id="sym-721159"></a>

## UMaterialExpressionPhysicalMaterialOutput::GetFunctionName

Plugins/Runtime/RenderTrace/Source/Private/Materials/MaterialExpressionPhysicalMaterialOutput.h, строка 65 · function

```
FString UMaterialExpressionPhysicalMaterialOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetRenderTracePhysicalMaterial". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает TEXT("GetRenderTracePhysicalMaterial")
```

<a id="sym-721160"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogRenderTrace)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-721161"></a>

## GetPhysicalMaterials

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 97 · function

```
bool GetPhysicalMaterials(UPrimitiveComponent const * InPrimitiveComponent,TArray<FPhysicalMaterialMapping> & OutMapping)
```

AST · строки 97–129

```
99 Объявляет — bool bReturnValue = false;
101 Объявляет — int32 NumMaterials = InPrimitiveComponent->GetNumMaterials();
102 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
104   Объявляет — UMaterialInterface* PrimitiveMaterial = InPrimitiveComponent->GetMaterial(MaterialIndex);
105   Если (PrimitiveMaterial == nullptr)
107     Переходит к следующей итерации — continue;
110   Объявляет — UMaterial* Material = PrimitiveMaterial->GetMaterial();
111   Если (Material == nullptr)
113     Переходит к следующей итерации — continue;
116   Объявляет — TArrayView<const TObjectPtr<UPhysicalMaterial>> PhysicalMaterials = Material->GetRenderTracePhysicalMaterialOutputs();
117   Если (!PhysicalMaterials.IsEmpty())
119     Объявляет — FPhysicalMaterialMapping NewMapping;
120     Записывает в NewMapping.PrimitiveComponent значение InPrimitiveComponent
121     Записывает в NewMapping.PhysicalMaterials значение PhysicalMaterials
122     Вызывает OutMapping.Add(MoveTemp(NewMapping))
124     Записывает в bReturnValue значение true
128 Возвращает bReturnValue
```

<a id="sym-721162"></a>

## FPhysicalMaterialSamplerShader::FPhysicalMaterialSamplerShader

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 136 · function

```
FPhysicalMaterialSamplerShader::FPhysicalMaterialSamplerShader()
```

AST · строки 136–137

```
137 Пустое тело функции.
```

<a id="sym-721163"></a>

## FPhysicalMaterialSamplerShader::FPhysicalMaterialSamplerShader

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 139 · function

```
FPhysicalMaterialSamplerShader::FPhysicalMaterialSamplerShader(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 139–143

```
140 Инициализирует — : FMeshMaterialShader(Initializer)
142 Вызывает PassUniformBuffer.Bind(Initializer.ParameterMap, FSceneTextureUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName())
```

<a id="sym-721164"></a>

## FPhysicalMaterialSamplerShader::ShouldCompilePermutation

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 145 · function

```
bool FPhysicalMaterialSamplerShader::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 145–148

```
147 Возвращает Parameters.MaterialParameters.bHasRenderTracePhysicalMaterialOutput && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-721165"></a>

## FPhysicalMaterialSamplerShaderVS::DECLARE_SHADER_TYPE

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 153 · prototype

```
FPhysicalMaterialSamplerShaderVS::DECLARE_SHADER_TYPE(FPhysicalMaterialSamplerShaderVS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-721166"></a>

## FPhysicalMaterialSamplerShaderVS::FPhysicalMaterialSamplerShaderVS

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 156 · function

```
FPhysicalMaterialSamplerShaderVS::FPhysicalMaterialSamplerShaderVS()
```

AST · строки 156–157

```
157 Пустое тело функции.
```

<a id="sym-721167"></a>

## FPhysicalMaterialSamplerShaderVS::FPhysicalMaterialSamplerShaderVS

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 159 · function

```
FPhysicalMaterialSamplerShaderVS::FPhysicalMaterialSamplerShaderVS(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 159–162

```
160 Инициализирует — : FPhysicalMaterialSamplerShader(Initializer)
161 Пустое тело функции.
```

<a id="sym-721168"></a>

## FPhysicalMaterialSamplerShaderElementData::FPhysicalMaterialSamplerShaderElementData

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 170 · function

```
FPhysicalMaterialSamplerShaderElementData::FPhysicalMaterialSamplerShaderElementData()
```

AST · строки 170–170

```
170 Инициализирует — : MaterialMapIndex(uint32(-1))
170 Пустое тело функции.
```

<a id="sym-721169"></a>

## FPhysicalMaterialSamplerShaderPS::DECLARE_SHADER_TYPE

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 177 · prototype

```
FPhysicalMaterialSamplerShaderPS::DECLARE_SHADER_TYPE(FPhysicalMaterialSamplerShaderPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-721170"></a>

## FPhysicalMaterialSamplerShaderPS::FPhysicalMaterialSamplerShaderPS

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 180 · function

```
FPhysicalMaterialSamplerShaderPS::FPhysicalMaterialSamplerShaderPS()
```

AST · строки 180–181

```
181 Пустое тело функции.
```

<a id="sym-721171"></a>

## FPhysicalMaterialSamplerShaderPS::FPhysicalMaterialSamplerShaderPS

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 183 · function

```
FPhysicalMaterialSamplerShaderPS::FPhysicalMaterialSamplerShaderPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 183–187

```
184 Инициализирует — : FPhysicalMaterialSamplerShader(Initializer)
186 Вызывает SerialNumberParameter.Bind(Initializer.ParameterMap, TEXT("DrawSerialNumber"), SPF_Mandatory)
```

<a id="sym-721172"></a>

## FPhysicalMaterialSamplerShaderPS::GetShaderBindings

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 189 · function

```
void FPhysicalMaterialSamplerShaderPS::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const FPhysicalMaterialSamplerShaderElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST · строки 189–202

```
198 Вызывает check(ShaderElementData.MaterialMapIndex != -1)
199 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
201 Вызывает ShaderBindings.Add(SerialNumberParameter, ShaderElementData.MaterialMapIndex)
```

<a id="sym-721173"></a>

## FPhysicalMaterialSamplerShaderPS::GetElementShaderBindings

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 204 · function

```
void FPhysicalMaterialSamplerShaderPS::GetElementShaderBindings(const FShaderMapPointerTable & PointerTable,const FScene * Scene,const FSceneView * ViewIfDynamicMeshCommand,const FVertexFactory * VertexFactory,const EVertexInputStreamType InputStreamType,const FStaticFeatureLevel FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMeshBatch & MeshBatch,const FMeshBatchElement & BatchElement,const FPhysicalMaterialSamplerShaderElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

Передаёт управление FMeshMaterialShader::GetElementShaderBindings с аргументами PointerTable, Scene, ViewIfDynamicMeshCommand, VertexFactory, InputStreamType, FeatureLevel, PrimitiveSceneProxy, MeshBatch, BatchElement, ShaderElementData, ShaderBindings, VertexStreams. Сам вызов записан как отдельная инструкция.

AST · строки 204–219

```
218 Вызывает FMeshMaterialShader::GetElementShaderBindings(PointerTable, Scene, ViewIfDynamicMeshCommand, VertexFactory, InputStreamType, FeatureLevel, PrimitiveSceneProxy, MeshBatch, BatchElement, ShaderElementData, ShaderBindings, VertexStreams)
```

<a id="sym-721174"></a>

## FPhysicalMaterialSamplerShaderPS::LAYOUT_FIELD

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 221 · prototype

```
FPhysicalMaterialSamplerShaderPS::LAYOUT_FIELD(FShaderParameter,SerialNumberParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-721175"></a>

## FRenderTraceMeshProcessor::FRenderTraceMeshProcessor

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 231 · prototype

```
FRenderTraceMeshProcessor::FRenderTraceMeshProcessor(const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-0722.md#sym-721177)

<a id="sym-721176"></a>

## FRenderTraceMeshProcessor::AddMeshBatch

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 236 · prototype

```
void FRenderTraceMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-0722.md#sym-721178)

<a id="sym-721177"></a>

## FRenderTraceMeshProcessor::FRenderTraceMeshProcessor

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 246 · function

```
FRenderTraceMeshProcessor::FRenderTraceMeshProcessor(const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 246–254

```
250 Инициализирует — : FMeshPassProcessor(EMeshPass::Num, Scene, InViewIfDynamicMeshCommand->GetFeatureLevel(), InViewIfDynamicMeshCommand, InDrawListContext)
252 Вызывает PassDrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI())
253 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<>::GetRHI())
```

<a id="sym-721178"></a>

## FRenderTraceMeshProcessor::AddMeshBatch

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 256 · function

```
void FRenderTraceMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 256–316

```
262 Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
263 Цикл с условием — while (MaterialRenderProxy)
265   Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
266   Если (Material)
268     Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
270     Объявляет — TMeshProcessorShaders< FPhysicalMaterialSamplerShaderVS, FPhysicalMaterialSamplerShaderPS> PassShaders;
274     Объявляет — FMaterialShaderTypes ShaderTypes;
275     Вызывает ShaderTypes.AddShaderType<FPhysicalMaterialSamplerShaderVS>()
276     Вызывает ShaderTypes.AddShaderType<FPhysicalMaterialSamplerShaderPS>()
278     Объявляет — FMaterialShaders Shaders;
279     Если (!Material->TryGetShaders(ShaderTypes, VertexFactory->GetType(), Shaders))
281       Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
282       Переходит к следующей итерации — continue;
284     Вызывает Shaders.TryGetVertexShader(PassShaders.VertexShader)
285     Вызывает Shaders.TryGetPixelShader(PassShaders.PixelShader)
287     Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
288     Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(*Material, OverrideSettings);
289     Объявляет — const ERasterizerCullMode MeshCullMode = CM_None;
291     Объявляет — FPhysicalMaterialSamplerShaderElementData ShaderElementData;
292     Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, -1, true)
293     Записывает в ShaderElementData.MaterialMapIndex значение MaterialMapIndex++
295     Объявляет — const FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(PassShaders.VertexShader, PassShaders.PixelShader);
297     Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, *MaterialRenderProxy, *Material, PassDrawRenderState, PassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
311     Выходит из ближайшего цикла или switch — break;
314   Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-721179"></a>

## __anon9373f8b10211::AddMeshInfos_RenderThread

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 334 · function

```
void __anon9373f8b10211::AddMeshInfos_RenderThread(const FPrimitiveSceneProxy * InSceneProxy,FMeshInfoArray & OutMeshInfos,int64 MaterialMappingIndex)
```

AST · строки 334–352

```
336 Объявляет — int32 LODIndex = 0;
337 Объявляет — TArray<FMeshBatch> OutMeshElements;
338 Вызывает InSceneProxy->GetMeshDescription(LODIndex, OutMeshElements)
340 Если (OutMeshElements.Num() > 0)
342   Объявляет — FMeshInfo& NewMeshInfo = OutMeshInfos.AddDefaulted_GetRef();
343   Записывает в NewMeshInfo.Proxy значение InSceneProxy
344   Записывает в NewMeshInfo.MeshBatch значение OutMeshElements[0]
345   Записывает в NewMeshInfo.MeshBatchElementMask значение 1 << 0
346   Записывает в NewMeshInfo.MaterialMapIndex значение MaterialMappingIndex
347   Если (OutMeshElements.Num() > 1)
349     Вызывает UE_LOGF(LogRenderTrace, Warning, "Found a mesh with %d elements, only handling the first one", (int32)OutMeshElements.Num())
```

<a id="sym-721180"></a>

## __anon9373f8b10211::SHADER_PARAMETER_STRUCT_REF

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 355 · function

```
FPhysicalMaterialSamplerPassParameters, __anon9373f8b10211::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Границы Ctags · строки 355–437

```
372 Объявляет — FMemMark Mark(FMemStack::Get());
373 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
376 Объявляет — FSceneViewFamily::ConstructionValues ViewFamilyInit(nullptr, SceneInterface, FEngineShowFlags(ESFIM_Game));
377 Объявляет — FGameTime Time;
378 Вызывает ViewFamilyInit.SetTime(Time)
379 Объявляет — FSceneViewFamilyContext ViewFamily(ViewFamilyInit);
381 Объявляет — FScenePrimitiveRenderingContextScopeHelper ScenePrimitiveRenderingContextScopeHelper(GetRendererModule().BeginScenePrimitiveRendering(GraphBuilder, &ViewFamily));
383 Объявляет — FSceneViewInitOptions ViewInitOptions;
384 Вызывает ViewInitOptions.SetViewRectangle(FIntRect(0, 0, TargetSize.X, TargetSize.Y))
385 Записывает в ViewInitOptions.ViewOrigin значение ViewOrigin
386 Записывает в ViewInitOptions.ViewRotationMatrix значение ViewRotationMatrix
387 Записывает в ViewInitOptions.ProjectionMatrix значение ProjectionMatrix
388 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
391 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D(TargetSize, PF_G16R16, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource), TEXT("RenderTraceTarget"));
395 Объявляет — FRDGTextureRef DepthTexture = GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D(TargetSize, PF_DepthStencil, FClearValueBinding::DepthFar, TexCreate_DepthStencilTargetable), TEXT("RenderTraceDepthTarget"));
399 Вызывает GetRendererModule().CreateAndInitSingleView(RHICmdList, &ViewFamily, &ViewInitOptions)
400 Объявляет — const FSceneView* View = ViewFamily.Views[0];
402 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View->GPUMask)
403 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, RenderTraceDraw, "RenderTraceRender")
405 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FPhysicalMaterialSamplerPassParameters>();
406 Записывает в PassParameters->View значение View->ViewUniformBuffer
407 Записывает в PassParameters->Scene значение GetSceneUniformBufferRef(GraphBuilder, *View)
408 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::EClear)
409 Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(DepthTexture, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilNop)
411 Вызывает AddSimpleMeshPass(GraphBuilder, PassParameters, SceneInterface->GetRenderScene(), *View, nullptr, RDG_EVENT_NAME("RenderTrace"), View->UnscaledViewRect, [View, &MeshInfos](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FRenderTraceMeshProcessor PassMeshProcessor(nullptr, View, DynamicMeshPassContext); for (auto& MeshInfo : MeshInfos) { const FMeshBatch& Mesh = MeshInfo.MeshBatch; if (Mesh.MaterialRenderProxy != nullptr) { Mesh.MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel()); PassMeshProcessor.MaterialMapIndex = MeshInfo.MaterialMapIndex; PassMeshProcessor.AddMeshBatch(Mesh, MeshInfo.MeshBatchElementMask, MeshInfo.Proxy); } } })
430 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View->GPUMask)
431 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, RenderTraceReadback, "RenderTraceCopy")
433 Вызывает AddEnqueueCopyPass(GraphBuilder, Readback, OutputTexture)
436 Вызывает GraphBuilder.Execute()
```

<a id="sym-721181"></a>

## __anon9373f8b10211::SHADER_PARAMETER_STRUCT_REF::__anon9373f8b10302

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 413 · function

```
__anon9373f8b10211::SHADER_PARAMETER_STRUCT_REF::__anon9373f8b10302(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 413–426

```
412 Захват лямбды — [View, &MeshInfos]
414 Объявляет — FRenderTraceMeshProcessor PassMeshProcessor(nullptr, View, DynamicMeshPassContext);
416 Перебор — for (auto& MeshInfo : MeshInfos)
418   Объявляет — const FMeshBatch& Mesh = MeshInfo.MeshBatch;
419   Если (Mesh.MaterialRenderProxy != nullptr)
421     Вызывает Mesh.MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel())
422     Записывает в PassMeshProcessor.MaterialMapIndex значение MeshInfo.MaterialMapIndex
423     Вызывает PassMeshProcessor.AddMeshBatch(Mesh, MeshInfo.MeshBatchElementMask, MeshInfo.Proxy)
```

<a id="sym-721182"></a>

## __anon9373f8b10211::FetchResults_RenderThread

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 440 · function

```
void __anon9373f8b10211::FetchResults_RenderThread(FRHICommandListImmediate & RHICmdList,FIntPoint TargetSize,FRHIGPUTextureReadback * Readback,FRenderTraceReadbackData & OutSampleResult)
```

AST · строки 440–454

```
446 Объявляет — int32 Pitch;
447 Объявляет — void* Data = Readback->Lock(Pitch);
448 Вызывает check(Data && TargetSize.X <= Pitch)
449 Если (Data)
451   Вызывает FMemory::Memcpy(&OutSampleResult, Data, sizeof(OutSampleResult))
453 Вызывает Readback->Unlock()
```

<a id="sym-721183"></a>

## __anon9373f8b10211::UpdateTask_RenderThread

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 457 · function

```
void __anon9373f8b10211::UpdateTask_RenderThread(FRHICommandListImmediate & RHICmdList,FRenderTraceTask & Task,bool bFlush)
```

AST · строки 457–537

```
463 Объявляет — ECompletionState CompletionState = Task.CompletionState.load();
464 Если (CompletionState == ECompletionState::Pending)
466   Объявляет — bool bIsReady = Task.Readback->IsReady();
467   Если (bFlush || bIsReady)
469     Если (!bIsReady)
471       Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
474     Объявляет — FRenderTraceReadbackData Result = {};
475     Вызывает FetchResults_RenderThread(RHICmdList, Task.TargetSize, Task.Readback.Get(), Result)
477     Если (Task.MaterialMap.IsValidIndex(Result.MaterialMapIndex))
479       Объявляет — int32 MaterialIndex = (int32)Result.PhysicalMaterialIndex - 1;
480       Объявляет — const TArray<const UPhysicalMaterial*>& PhysicalMaterials = Task.MaterialMap[Result.MaterialMapIndex].PhysicalMaterials;
481       Если (PhysicalMaterials.IsValidIndex(MaterialIndex))
483         Записывает в Task.ResultMaterial значение PhysicalMaterials[MaterialIndex]
485       Иначе
487         Вызывает UE_LOGF(LogRenderTrace, Warning, "Completed a task but had an invalid material index (%d:%d)", Result.MaterialMapIndex, Result.PhysicalMaterialIndex)
490     Иначе
492       Вызывает UE_LOGF(LogRenderTrace, Warning, "Completed a task but had an invalid material map index (%d:%d)", Result.MaterialMapIndex, Result.PhysicalMaterialIndex)
495     Вызывает Task.CompletionState.store(ECompletionState::Complete)
498 Иначе
498   Если (CompletionState == ECompletionState::NotStarted)
500     Если (!Task.Readback.IsValid())
502       Записывает в Task.Readback значение MakeUnique<FRHIGPUTextureReadback>(TEXT("PhysicalMaterialSamplerReadback"))
506     Объявляет — FMeshInfoArray MeshInfos;
507     Объявляет — FSceneInterface* SceneInterface = nullptr;
509     Объявляет — int32 MappingCount = Task.MaterialMap.Num();
510     Цикл — for (int32 MappingIndex = 0; MappingIndex < MappingCount; ++MappingIndex)
512       Объявляет — const FPhysicalMaterialMapping& Mapping = Task.MaterialMap[MappingIndex];
513       Объявляет — const UPrimitiveComponent* PrimitiveComponent = Mapping.PrimitiveComponent;
514       Объявляет — const FPrimitiveSceneProxy* SceneProxy = PrimitiveComponent->SceneProxy;
515       Если (SceneProxy)
517         Вызывает AddMeshInfos_RenderThread(SceneProxy, MeshInfos, MappingIndex)
518         Вызывает check(SceneInterface == nullptr || SceneInterface == &SceneProxy->GetScene())
519         Записывает в SceneInterface значение &SceneProxy->GetScene()
523     Вызывает check(Task.Readback.IsValid())
524     Вызывает Render_RenderThread( RHICmdList, SceneInterface, MeshInfos, Task.TargetSize, Task.ViewOrigin, Task.ViewRotationMatrix, Task.ProjectionMatrix, Task.Readback.Get())
534     Вызывает Task.CompletionState.store(ECompletionState::Pending)
```

<a id="sym-721184"></a>

## __anon9373f8b10211::UpdateTasks_RenderThread

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 539 · function

```
void __anon9373f8b10211::UpdateTasks_RenderThread(FRHICommandListImmediate & RHICmdList,const TArray<TSharedPtr<FRenderTraceTask>> & TaskList,bool bFlush)
```

AST · строки 539–546

```
541 Перебор — for (const TSharedPtr<FRenderTraceTask>& Task : TaskList)
543   Вызывает check(Task->MaterialMap.Num() > 0)
544   Вызывает UpdateTask_RenderThread(RHICmdList, *Task, bFlush)
```

<a id="sym-721185"></a>

## FRenderTraceQueue::AsyncRenderTraceComponents

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 550 · function

```
uint32 FRenderTraceQueue::AsyncRenderTraceComponents(TArrayView<const class UPrimitiveComponent * > PrimitiveComponents,FVector RayOrigin,FVector RayDirection,FRenderTraceDelegate OnComplete,int64 UserData)
```

AST · строки 550–620

```
552 Если (!ensure(bEnableRenderTracing))
554   Возвращает 0
557 Вызывает SCOPE_CYCLE_COUNTER(STAT_RenderTrace_Submit)
558 Вызывает SCOPED_NAMED_EVENT_TEXT("FRenderTraceQueue::AsyncRenderTraceComponents", FColor::Orange)
560 Вызывает INC_DWORD_STAT(STAT_RenderTrace_Requests)
561 Если (!RayDirection.Normalize())
563   Вызывает UE_LOGF(LogRenderTrace, Warning, "AsyncSampleComponents given invalid RayDirection")
564   Вызывает INC_DWORD_STAT(STAT_RenderTrace_Skipped)
565   Возвращает 0
568 Объявляет — TArray<FPhysicalMaterialMapping> MaterialMapping;
569 Перебор — for (const UPrimitiveComponent* InPrimitiveComponent : PrimitiveComponents)
571   Если (ensure(InPrimitiveComponent))
573     Вызывает GetPhysicalMaterials(InPrimitiveComponent, MaterialMapping)
577 Если (MaterialMapping.IsEmpty())
579   Вызывает INC_DWORD_STAT(STAT_RenderTrace_Skipped)
580   Возвращает 0
583 Объявляет — uint32 TaskRequestID = ++LastRequestID;
585 Объявляет — TSharedPtr<FRenderTraceTask> NewTask = MakeShared<FRenderTraceTask>();
586 Записывает в NewTask->MaterialMap значение MoveTemp(MaterialMapping)
587 Вызывает NewTask->CompletionState.store(ECompletionState::NotStarted)
588 Записывает в NewTask->RequestID значение TaskRequestID
589 Записывает в NewTask->ResultDelegate значение MoveTemp(OnComplete)
590 Записывает в NewTask->UserData значение UserData
592 Ветка препроцессора — #if STATS
593   Записывает в NewTask->StartSeconds значение FPlatformTime::Seconds()
594   Записывает в NewTask->StartFrame значение GFrameCounter
597 Объявляет — const FIntPoint TargetSize(1, 1);
598 Объявляет — const FVector TargetCenter = RayOrigin + RayDirection.Normalize();
599 Объявляет — const FVector TargetExtent = FVector(TargetSize, 0.0f);
601 Объявляет — FVector UpVector = FVector::UpVector;
602 Если (FMath::IsNearlyEqual(FMath::Abs(FVector::DotProduct(UpVector, RayDirection.GetSafeNormal(SMALL_NUMBER, UpVector))), 1.0f))
605   Записывает в UpVector значение FVector::RightVector
607 Объявляет — FMatrix ViewMatrix = FLookFromMatrix(FVector::ZeroVector, RayDirection, UpVector);
609 Объявляет — const float ZOffset = WORLD_MAX;
610 Объявляет — const FMatrix ProjectionMatrix = FReversedZOrthoMatrix(TargetExtent.X, TargetExtent.Y, 0.5f / ZOffset, ZOffset);
612 Записывает в NewTask->TargetSize значение TargetSize
613 Записывает в NewTask->ViewOrigin значение TargetCenter
614 Записывает в NewTask->ViewRotationMatrix значение ViewMatrix
615 Записывает в NewTask->ProjectionMatrix значение ProjectionMatrix
617 Вызывает UE_LOGF(LogRenderTrace, Verbose, "AsyncSampleComponents: Queueing new task %u(%p) with %d primitives", TaskRequestID, NewTask.Get(), PrimitiveComponents.Num())
618 Вызывает RequestsInFlight.Add(MoveTemp(NewTask))
619 Возвращает TaskRequestID
```

<a id="sym-721186"></a>

## FRenderTraceQueue::CancelAsyncSample

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 622 · function

```
void FRenderTraceQueue::CancelAsyncSample(uint32 RequestID)
```

AST · строки 622–629

```
624 Вызывает RequestsInFlight.RemoveAll( [RequestID](const TSharedPtr<FRenderTraceTask>& Task) { return Task->RequestID == RequestID; })
```

<a id="sym-721187"></a>

## FRenderTraceQueue::CancelAsyncSample::__anon9373f8b10402

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 626 · function

```
FRenderTraceQueue::CancelAsyncSample::__anon9373f8b10402(const TSharedPtr<FRenderTraceTask>& Task)
```

Лямбда AST · строки 626–628

```
625 Захват лямбды — [RequestID]
627 Возвращает Task->RequestID == RequestID
```

<a id="sym-721188"></a>

## FRenderTraceQueue::Tick

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 631 · function

```
void FRenderTraceQueue::Tick(float DeltaTime)
```

AST · строки 631–683

```
633 Вызывает SCOPE_CYCLE_COUNTER(STAT_RenderTrace_Tick)
634 Вызывает SCOPED_NAMED_EVENT_TEXT("FRenderTraceQueue::Tick", FColor::Orange)
636 Вызывает check(IsInGameThread())
637 Объявляет — TArray<TSharedPtr<FRenderTraceTask>> RequestsToUpdate;
638 Перебор — for (TSharedPtr<FRenderTraceTask>& Task : RequestsInFlight)
640   Если (Task->CompletionState.load() != ECompletionState::Complete)
642     Вызывает RequestsToUpdate.Add(Task)
646 Если (RequestsToUpdate.Num() > 0)
648   Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
650   Вызывает ENQUEUE_RENDER_COMMAND(FRenderTraceUpdaterTick)( [InRequestsToUpdate=MoveTemp(RequestsToUpdate)](FRHICommandListImmediate& RHICmdList) { UpdateTasks_RenderThread(RHICmdList, InRequestsToUpdate, false); })
657 Объявляет — auto CheckCompletionAndRemove = [this](const TSharedPtr<FRenderTraceTask>& Task) { if (Task->CompletionState.load() == ECompletionState::Complete) { #if RENDER_TRACE_LOG_TIMING double TaskDurationSeconds = FPlatformTime::Seconds() - Task->StartSeconds; int32 TaskDurationFrames = int32(GFrameCounter - Task->StartFrame); UE_LOGF(LogTemp, Log, "RenderTrace completed in %f seconds (%d frames)", TaskDurationSeconds, TaskDurationFrames); #endif INC_DWORD_STAT(STAT_RenderTrace_Completed); if (Task->ResultDelegate.IsBound()) { Task->ResultDelegate.Execute(Task->RequestID, Task->ResultMaterial, Task->UserData); } else { UE_LOGF(LogTemp, Warning, "RenderTrace completed with an unbound delegate"); } return true; } return false; };
682 Вызывает RequestsInFlight.RemoveAll(CheckCompletionAndRemove)
```

<a id="sym-721189"></a>

## FRenderTraceQueue::Tick::__anon9373f8b10502

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 652 · function

```
FRenderTraceQueue::Tick::__anon9373f8b10502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 652–654

```
651 Захват лямбды — [InRequestsToUpdate=MoveTemp(RequestsToUpdate)]
653 Вызывает UpdateTasks_RenderThread(RHICmdList, InRequestsToUpdate, false)
```

<a id="sym-721190"></a>

## FRenderTraceQueue::Tick::__anon9373f8b10602

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 658 · function

```
FRenderTraceQueue::Tick::__anon9373f8b10602(const TSharedPtr<FRenderTraceTask>& Task)
```

Лямбда AST · строки 658–680

```
657 Захват лямбды — [this]
659 Если (Task->CompletionState.load() == ECompletionState::Complete)
661   Ветка препроцессора — #if RENDER_TRACE_LOG_TIMING
662     Объявляет — double TaskDurationSeconds = FPlatformTime::Seconds() - Task->StartSeconds;
663     Объявляет — int32 TaskDurationFrames = int32(GFrameCounter - Task->StartFrame);
664     Вызывает UE_LOGF(LogTemp, Log, "RenderTrace completed in %f seconds (%d frames)", TaskDurationSeconds, TaskDurationFrames)
667   Вызывает INC_DWORD_STAT(STAT_RenderTrace_Completed)
668   Если (Task->ResultDelegate.IsBound())
670     Вызывает Task->ResultDelegate.Execute(Task->RequestID, Task->ResultMaterial, Task->UserData)
672   Иначе
674     Вызывает UE_LOGF(LogTemp, Warning, "RenderTrace completed with an unbound delegate")
676   Возвращает true
679 Возвращает false
```

<a id="sym-721191"></a>

## FRenderTraceQueue::IsEnabled

Plugins/Runtime/RenderTrace/Source/Private/RenderTrace.cpp, строка 685 · function

```
bool FRenderTraceQueue::IsEnabled()
```

AST · строки 685–688

```
687 Возвращает bEnableRenderTracing
```

<a id="sym-721192"></a>

## FRenderTraceModule::StartupModule

Plugins/Runtime/RenderTrace/Source/Private/RenderTraceModule.cpp, строка 13 · prototype

```
void FRenderTraceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0722.md#sym-721194)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-721193"></a>

## FRenderTraceModule::ShutdownModule

Plugins/Runtime/RenderTrace/Source/Private/RenderTraceModule.cpp, строка 14 · prototype

```
void FRenderTraceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0722.md#sym-721195)

<a id="sym-721194"></a>

## FRenderTraceModule::StartupModule

Plugins/Runtime/RenderTrace/Source/Private/RenderTraceModule.cpp, строка 18 · function

```
void FRenderTraceModule::StartupModule()
```

AST · строки 18–22

```
20 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("RenderTrace"))->GetBaseDir(), TEXT("Shaders"));
21 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/Runtime/RenderTrace"), PluginShaderDir)
```

<a id="sym-721195"></a>

## FRenderTraceModule::ShutdownModule

Plugins/Runtime/RenderTrace/Source/Private/RenderTraceModule.cpp, строка 24 · function

```
void FRenderTraceModule::ShutdownModule()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-721196"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/RenderTrace/Source/Private/RenderTraceModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FRenderTraceModule,RenderTrace)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-721197"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/RenderTrace/Source/Public/RenderTrace.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRenderTrace,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-721198"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Runtime/RenderTrace/Source/Public/RenderTrace.h, строка 16 · prototype

```
DECLARE_DELEGATE_ThreeParams(FRenderTraceDelegate,uint32 TaskID,class UPhysicalMaterial const *,int64 UserData)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FRenderTraceDelegate,uint32 TaskID,class UPhysicalMaterial const *,int64 UserData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-721199"></a>

## FRenderTraceQueue::FRenderTraceQueue

Plugins/Runtime/RenderTrace/Source/Public/RenderTrace.h, строка 25 · prototype

```
FRenderTraceQueue::FRenderTraceQueue()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-721200"></a>

## FRenderTraceQueue::~FRenderTraceQueue

Plugins/Runtime/RenderTrace/Source/Public/RenderTrace.h, строка 26 · prototype

```
FRenderTraceQueue::~FRenderTraceQueue()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-721201"></a>

## FRenderTraceQueue::UE_NONCOPYABLE

Plugins/Runtime/RenderTrace/Source/Public/RenderTrace.h, строка 27 · prototype

```
FRenderTraceQueue::UE_NONCOPYABLE(FRenderTraceQueue)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-721202"></a>

## FRenderTraceQueue::AsyncRenderTraceComponents

Plugins/Runtime/RenderTrace/Source/Public/RenderTrace.h, строка 34 · prototype

```
UE_API uint32 FRenderTraceQueue::AsyncRenderTraceComponents(TArrayView<const class UPrimitiveComponent * > PrimitiveComponents,FVector RayOrigin,FVector RayDirection,FRenderTraceDelegate OnComplete,int64 UserData=0)
```

[Разбор связанной реализации](symbols-0722.md#sym-721185)

Комментарий исходника

```
Initialize the task for a list of components. Previously queued tasks will continue to process. 
Returns the unique ID of the task that will be sent with the OnCompletion callback, or 0 if the 
 request was invalid or there were no valid primitives to check.
```

<a id="sym-721203"></a>

## FRenderTraceQueue::CancelAsyncSample

Plugins/Runtime/RenderTrace/Source/Public/RenderTrace.h, строка 35 · prototype

```
UE_API void FRenderTraceQueue::CancelAsyncSample(uint32 RequestID)
```

[Разбор связанной реализации](symbols-0722.md#sym-721186)

<a id="sym-721204"></a>

## FRenderTraceQueue::Tick

Plugins/Runtime/RenderTrace/Source/Public/RenderTrace.h, строка 38 · prototype

```
UE_API void FRenderTraceQueue::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0722.md#sym-721188)

Комментарий исходника

```
FTickableGameObject begin
```

<a id="sym-721205"></a>

## FRenderTraceQueue::GetStatId

Plugins/Runtime/RenderTrace/Source/Public/RenderTrace.h, строка 39 · function

```
TStatId FRenderTraceQueue::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRenderTraceStat, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRenderTraceStat, STATGROUP_Tickables)
```

<a id="sym-721206"></a>

## FRenderTraceQueue::IsTickable

Plugins/Runtime/RenderTrace/Source/Public/RenderTrace.h, строка 40 · function

```
bool FRenderTraceQueue::IsTickable() const
```

AST · строки 40–40

```
40 Возвращает !RequestsInFlight.IsEmpty()
```

<a id="sym-721207"></a>

## FRenderTraceQueue::IsTickableInEditor

Plugins/Runtime/RenderTrace/Source/Public/RenderTrace.h, строка 41 · function

```
bool FRenderTraceQueue::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-721208"></a>

## FRenderTraceQueue::IsEnabled

Plugins/Runtime/RenderTrace/Source/Public/RenderTrace.h, строка 44 · prototype

```
UE_API bool FRenderTraceQueue::IsEnabled()
```

[Разбор связанной реализации](symbols-0722.md#sym-721191)

<a id="sym-721209"></a>

## UBasicReplicationGraph::UBasicReplicationGraph

Plugins/Runtime/ReplicationGraph/Source/Private/BasicReplicationGraph.cpp, строка 14 · function

```
UBasicReplicationGraph::UBasicReplicationGraph()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-721210"></a>

## UBasicReplicationGraph::InitGlobalActorClassSettings

Plugins/Runtime/ReplicationGraph/Source/Private/BasicReplicationGraph.cpp, строка 19 · function

```
void UBasicReplicationGraph::InitGlobalActorClassSettings()
```

AST · строки 19–60

```
21 Вызывает Super::InitGlobalActorClassSettings()
25 Цикл — for (TObjectIterator<UClass> It; It; ++It)
27   Объявляет — UClass* Class = *It;
28   Объявляет — AActor* ActorCDO = Cast<AActor>(Class->GetDefaultObject());
29   Если (!ActorCDO || !ActorCDO->GetIsReplicated())
31     Переходит к следующей итерации — continue;
35   Если (Class->GetName().StartsWith(TEXT("SKEL_")) || Class->GetName().StartsWith(TEXT("REINST_")))
37     Переходит к следующей итерации — continue;
40   Объявляет — FClassReplicationInfo ClassInfo;
43   Записывает в ClassInfo.ReplicationPeriodFrame значение GetReplicationPeriodFrameForFrequency(ActorCDO->GetNetUpdateFrequency())
45   Если (ActorCDO->bAlwaysRelevant || ActorCDO->bOnlyRelevantToOwner)
47     Вызывает ClassInfo.SetCullDistanceSquared(0.f)
49   Иначе
51     Вызывает ClassInfo.SetCullDistanceSquared(ActorCDO->GetNetCullDistanceSquared())
54   Вызывает GlobalActorReplicationInfoMap.SetClassInfo( Class, ClassInfo )
57 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
58   Вызывает AGameplayDebuggerCategoryReplicator::NotifyDebuggerOwnerChange.AddUObject(this, &ThisClass::OnGameplayDebuggerOwnerChange)
```

<a id="sym-721211"></a>

## UBasicReplicationGraph::InitGlobalGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Private/BasicReplicationGraph.cpp, строка 62 · function

```
void UBasicReplicationGraph::InitGlobalGraphNodes()
```

AST · строки 62–79

```
68 Записывает в GridNode значение CreateNewNode<UReplicationGraphNode_GridSpatialization2D>()
69 Записывает в GridNode->CellSize значение 10000.f
70 Записывает в GridNode->SpatialBias значение FVector2D(-UE_OLD_WORLD_MAX, -UE_OLD_WORLD_MAX)
72 Вызывает AddGlobalGraphNode(GridNode)
77 Записывает в AlwaysRelevantNode значение CreateNewNode<UReplicationGraphNode_ActorList>()
78 Вызывает AddGlobalGraphNode(AlwaysRelevantNode)
```

<a id="sym-721212"></a>

## UBasicReplicationGraph::InitConnectionGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Private/BasicReplicationGraph.cpp, строка 81 · function

```
void UBasicReplicationGraph::InitConnectionGraphNodes(UNetReplicationGraphConnection * RepGraphConnection)
```

AST · строки 81–89

```
83 Вызывает Super::InitConnectionGraphNodes(RepGraphConnection)
85 Объявляет — UReplicationGraphNode_AlwaysRelevant_ForConnection* AlwaysRelevantNodeForConnection = CreateNewNode<UReplicationGraphNode_AlwaysRelevant_ForConnection>();
86 Вызывает AddConnectionGraphNode(AlwaysRelevantNodeForConnection, RepGraphConnection)
88 Вызывает AlwaysRelevantForConnectionList.Emplace(RepGraphConnection->NetConnection, AlwaysRelevantNodeForConnection)
```

<a id="sym-721213"></a>

## UBasicReplicationGraph::RouteAddNetworkActorToNodes

Plugins/Runtime/ReplicationGraph/Source/Private/BasicReplicationGraph.cpp, строка 91 · function

```
void UBasicReplicationGraph::RouteAddNetworkActorToNodes(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & GlobalInfo)
```

AST · строки 91–116

```
93 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
95   Если (ActorInfo.Actor->IsA(AGameplayDebuggerCategoryReplicator::StaticClass()))
97     Завершает вызов без значения
101 Вызывает ensureMsgf((ActorInfo.Actor->bAlwaysRelevant && ActorInfo.Actor->bOnlyRelevantToOwner) == false, TEXT("Replicated actor %s is both bAlwaysRelevant and bOnlyRelevantToOwner. Only one can be supported."), *ActorInfo.Actor->GetName())
102 Если (ActorInfo.Actor->bAlwaysRelevant)
104   Вызывает AlwaysRelevantNode->NotifyAddNetworkActor(ActorInfo)
106 Иначе
106   Если (ActorInfo.Actor->bOnlyRelevantToOwner)
108     Вызывает ActorsWithoutNetConnection.Add(ActorInfo.Actor)
110   Иначе
114     Вызывает GridNode->AddActor_Dormancy(ActorInfo, GlobalInfo)
```

<a id="sym-721214"></a>

## UBasicReplicationGraph::RouteRemoveNetworkActorToNodes

Plugins/Runtime/ReplicationGraph/Source/Private/BasicReplicationGraph.cpp, строка 118 · function

```
void UBasicReplicationGraph::RouteRemoveNetworkActorToNodes(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 118–144

```
120 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
122   Если (ActorInfo.Actor->IsA(AGameplayDebuggerCategoryReplicator::StaticClass()))
124     Завершает вызов без значения
128 Если (ActorInfo.Actor->bAlwaysRelevant)
130   Вызывает AlwaysRelevantNode->NotifyRemoveNetworkActor(ActorInfo)
131   Вызывает SetActorDestructionInfoToIgnoreDistanceCulling(ActorInfo.GetActor())
133 Иначе
133   Если (ActorInfo.Actor->bOnlyRelevantToOwner)
135     Если (UReplicationGraphNode* Node = ActorInfo.Actor->GetNetConnection() ? GetAlwaysRelevantNodeForConnection(ActorInfo.Actor->GetNetConnection()) : nullptr)
137       Вызывает Node->NotifyRemoveNetworkActor(ActorInfo)
140   Иначе
142     Вызывает GridNode->RemoveActor_Dormancy(ActorInfo)
```

<a id="sym-721215"></a>

## UBasicReplicationGraph::RouteRenameNetworkActorToNodes

Plugins/Runtime/ReplicationGraph/Source/Private/BasicReplicationGraph.cpp, строка 146 · function

```
void UBasicReplicationGraph::RouteRenameNetworkActorToNodes(const FRenamedReplicatedActorInfo & ActorInfo)
```

AST · строки 146–170

```
148 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
149   Если (ActorInfo.NewActorInfo.Actor->IsA(AGameplayDebuggerCategoryReplicator::StaticClass()))
151     Завершает вызов без значения
155 Если (ActorInfo.NewActorInfo.Actor->bAlwaysRelevant)
157   Вызывает AlwaysRelevantNode->NotifyActorRenamed(ActorInfo)
159 Иначе
159   Если (ActorInfo.NewActorInfo.Actor->bOnlyRelevantToOwner)
161     Если (UReplicationGraphNode* Node = ActorInfo.NewActorInfo.Actor->GetNetConnection() ? GetAlwaysRelevantNodeForConnection(ActorInfo.NewActorInfo.Actor->GetNetConnection()) : nullptr)
163       Вызывает Node->NotifyActorRenamed(ActorInfo)
166   Иначе
168     Вызывает GridNode->RenameActor_Dormancy(ActorInfo)
```

<a id="sym-721216"></a>

## UBasicReplicationGraph::GetAlwaysRelevantNodeForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/BasicReplicationGraph.cpp, строка 172 · function

```
UReplicationGraphNode_AlwaysRelevant_ForConnection * UBasicReplicationGraph::GetAlwaysRelevantNodeForConnection(UNetConnection * Connection)
```

AST · строки 172–200

```
174 Объявляет — UReplicationGraphNode_AlwaysRelevant_ForConnection* Node = nullptr;
175 Если (Connection)
177   Если (FConnectionAlwaysRelevantNodePair* Pair = AlwaysRelevantForConnectionList.FindByKey(Connection))
179     Если (Pair->Node)
181       Записывает в Node значение Pair->Node
183     Иначе
185       Вызывает UE_LOGF(LogNet, Warning, "AlwaysRelevantNode for connection %ls is null.", *GetNameSafe(Connection))
188   Иначе
190     Вызывает UE_LOGF(LogNet, Warning, "Could not find AlwaysRelevantNode for connection %ls. This should have been created in UBasicReplicationGraph::InitConnectionGraphNodes.", *GetNameSafe(Connection))
193 Иначе
196   Вызывает UE_LOGF(LogNet, Warning, "Actor: bOnlyRelevantToOwner is set but does not have an owning Netconnection. It will not be replicated")
199 Возвращает Node
```

<a id="sym-721217"></a>

## UBasicReplicationGraph::ServerReplicateActors

Plugins/Runtime/ReplicationGraph/Source/Private/BasicReplicationGraph.cpp, строка 202 · function

```
int32 UBasicReplicationGraph::ServerReplicateActors(float DeltaSeconds)
```

AST · строки 202–232

```
205 Цикл — for (int32 idx=ActorsWithoutNetConnection.Num()-1; idx>=0; --idx)
207   Объявляет — bool bRemove = false;
208   Если (AActor* Actor = ActorsWithoutNetConnection[idx])
210     Если (UNetConnection* Connection = Actor->GetNetConnection())
212       Записывает в bRemove значение true
213       Если (UReplicationGraphNode_AlwaysRelevant_ForConnection* Node = GetAlwaysRelevantNodeForConnection(Actor->GetNetConnection()))
215         Вызывает Node->NotifyAddNetworkActor(FNewReplicatedActorInfo(Actor))
219   Иначе
221     Записывает в bRemove значение true
224   Если (bRemove)
226     Вызывает ActorsWithoutNetConnection.RemoveAtSwap(idx, EAllowShrinking::No)
231 Возвращает Super::ServerReplicateActors(DeltaSeconds)
```

<a id="sym-721218"></a>

## UBasicReplicationGraph::OnGameplayDebuggerOwnerChange

Plugins/Runtime/ReplicationGraph/Source/Private/BasicReplicationGraph.cpp, строка 235 · function

```
void UBasicReplicationGraph::OnGameplayDebuggerOwnerChange(AGameplayDebuggerCategoryReplicator * Debugger,APlayerController * OldOwner)
```

AST · строки 235–259

```
237 Если (!Debugger || (Debugger->GetWorld() != GetWorld()))
239   Завершает вызов без значения
242 Объявляет — FNewReplicatedActorInfo ActorInfo(Debugger);
244 Если (OldOwner)
246   Если (UReplicationGraphNode* Node = OldOwner->GetNetConnection() ? GetAlwaysRelevantNodeForConnection(OldOwner->GetNetConnection()) : nullptr)
248     Вызывает Node->NotifyRemoveNetworkActor(ActorInfo)
252 Если (APlayerController* NewOwner = Debugger->GetReplicationOwner())
254   Если (UReplicationGraphNode* Node = NewOwner->GetNetConnection() ? GetAlwaysRelevantNodeForConnection(NewOwner->GetNetConnection()) : nullptr)
256     Вызывает Node->NotifyAddNetworkActor(ActorInfo)
```

<a id="sym-721219"></a>

## FConnectionAlwaysRelevantNodePair::operator ==

Plugins/Runtime/ReplicationGraph/Source/Private/BasicReplicationGraph.cpp, строка 262 · function

```
bool FConnectionAlwaysRelevantNodePair::operator ==(UNetConnection * InConnection) const
```

AST · строки 262–271

```
265 Если (InConnection->GetUChildConnection() != nullptr)
267   Записывает в InConnection значение ((UChildConnection*)InConnection)->Parent
270 Возвращает InConnection == NetConnection
```

<a id="sym-721220"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 176 · prototype

```
CSV_DEFINE_CATEGORY(ReplicationGraphMS,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-721221"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 177 · prototype

```
CSV_DEFINE_CATEGORY(ReplicationGraphKBytes,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-721222"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 178 · prototype

```
CSV_DEFINE_CATEGORY(ReplicationGraphChannelsOpened,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-721223"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 179 · prototype

```
CSV_DEFINE_CATEGORY(ReplicationGraphNumReps,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-721224"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 180 · prototype

```
CSV_DEFINE_CATEGORY(ReplicationGraphVisibleLevels,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-721225"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 181 · prototype

```
CSV_DEFINE_CATEGORY(ReplicationGraphForcedUpdates,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-721226"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 182 · prototype

```
CSV_DEFINE_CATEGORY(ReplicationGraphCleanMS,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-721227"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 183 · prototype

```
CSV_DEFINE_CATEGORY(ReplicationGraphCleanNumReps,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-721228"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 184 · prototype

```
CSV_DEFINE_CATEGORY(ReplicationGraphRedundantMS,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-721229"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 186 · prototype

```
CSV_DEFINE_CATEGORY(ReplicationGraph,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-721230"></a>

## DescribeSafe

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 196 · function

```
FString DescribeSafe(T * Describable)
```

AST · строки 196–199

```
198 Возвращает Describable ? Describable->Describe() : FString(TEXT("None"))
```

<a id="sym-721231"></a>

## RepGraphConditionalActorBreakpoint

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 201 · function

```
bool RepGraphConditionalActorBreakpoint(AActor * Actor,UNetConnection * NetConnection)
```

AST · строки 201–216

```
203 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
204   Если (CVarRepGraphConditionalBreakpointActorName.GetValueOnGameThread().Len() > 0 && GetNameSafe(Actor).Contains(CVarRepGraphConditionalBreakpointActorName.GetValueOnGameThread()))
206     Возвращает true
210   Если (DebugActorConnectionPair.Actor.Get() == Actor && (DebugActorConnectionPair.Connection == nullptr || DebugActorConnectionPair.Connection == NetConnection ))
212     Возвращает true
215 Возвращает false
```

<a id="sym-721232"></a>

## UpdateActorConnectionCounter

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 225 · function

```
void UpdateActorConnectionCounter(AActor * InActor,UNetConnection * InConnection,TMap<FActorConnectionPair,int32> & Counter)
```

AST · строки 225–249

```
227 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
228   Если (CVar_RepGraph_WarnThreshold <= 0)
230     Завершает вызов без значения
233   Если (CVarRepGraphConditionalPairActorName.GetValueOnGameThread().Len() > 0 && !GetNameSafe(InActor).Contains(CVarRepGraphConditionalPairActorName.GetValueOnGameThread()))
235     Завершает вызов без значения
238   Если (DebugActorConnectionPair.Actor.IsValid() == false)
240     Объявляет — int32& Count = Counter.FindOrAdd( FActorConnectionPair(InActor, InConnection) );
241     Операция — Count++
242     Если (Count > CVar_RepGraph_WarnThreshold)
244       Вызывает UE_LOGF(LogReplicationGraph, Warning, "Setting WARN Pair: %ls - %ls", *GetPathNameSafe(InActor), *InConnection->Describe())
245       Записывает в DebugActorConnectionPair значение FActorConnectionPair(InActor, InConnection)
```

<a id="sym-721233"></a>

## LogMoreInfoOnIsActorValidFailure

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 253 · function

```
void LogMoreInfoOnIsActorValidFailure(const FActorRepListType & In)
```

AST · строки 253–295

```
255 Ветка препроцессора — #if WITH_SERVER_CODE
256   Объявляет — using namespace UE::Net::Private;
258   Объявляет — double CurrentTime = FPlatformTime::Seconds();
259   Если (CVar_RepGraph_LogDebugInfoPeriod > 0 && ((CurrentTime - LastTimeLoggedMoreInfo) > double(CVar_RepGraph_LogDebugInfoPeriod)))
261     Записывает в LastTimeLoggedMoreInfo значение CurrentTime
263     Объявляет — AActor* Actor = In;
264     Если (Actor)
267       Вызывает UE_LOGF(LogReplicationGraph, Error, "Actor not valid for replication (BeingDestroyed:%d) (IsValid:%d) (Unreachable:%d) (TearOff:%d)! Actor = %ls", Actor->IsActorBeingDestroyed(), IsValid(Actor), Actor->IsUnreachable(), Actor->GetTearOff(), *Actor->GetFullName())
270       Ветка препроцессора — #if UE_ACTOR_REPLIST_TYPE_EXTRA_SAFETY
271         Вызывает UE_LOGF(LogReplicationGraph, Error, "More info about invalid actor '%ls': Owner='%ls', OuterPackage='%ls'", *In.ActorName.ToString(), *In.OwnerName.ToString(), *In.OuterPackageName.ToString())
275       Вызывает GEngine->Exec(Actor->GetWorld(), TEXT("Net.RepGraph.PrintAll"))
277     Иначе
279       Ветка препроцессора — #if UE_ACTOR_REPLIST_TYPE_EXTRA_SAFETY
280         Вызывает UE_LOGF(LogReplicationGraph, Error, "Invalid actor pointer detected during replication: Name='%ls', Owner='%ls', OuterPackage='%ls'", *In.ActorName.ToString(), *In.OwnerName.ToString(), *In.OuterPackageName.ToString() )
283         Ветка препроцессора — #else
284           Вызывает UE_LOGF(LogReplicationGraph, Error, "Invalid actor pointer detected during replication")
288     Вызывает UE_LOGF(LogReplicationGraph, Log, "Invalid actor found at the last moment, printing (game-specific) current routing:")
289     Цикл — for (TObjectIterator<UReplicationGraph> It; It; ++It)
291       Вызывает It->PrintGraphDebugInfo_OnInvalidActor()
```

<a id="sym-721234"></a>

## UReplicationGraph::UReplicationGraph

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 303 · function

```
UReplicationGraph::UReplicationGraph()
```

AST · строки 303–360

```
305 Записывает в ReplicationConnectionManagerClass значение UNetReplicationGraphConnection::StaticClass()
306 Записывает в GlobalActorChannelFrameNumTimeout значение 2
307 Записывает в ActorDiscoveryMaxBitsPerFrame значение 0
309 Если (!HasAnyFlags(RF_ClassDefaultObject))
311   Записывает в GraphGlobals значение MakeShared<FReplicationGraphGlobalData>()
312   Записывает в GraphGlobals->GlobalActorReplicationInfoMap значение &GlobalActorReplicationInfoMap
313   Записывает в GraphGlobals->ReplicationGraph значение this
317 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
318   Если (!OnListRequestExceedsPooledSize)
320     Записывает в OnListRequestExceedsPooledSize значение [](int32 NewExpectedSize) { if (CVar_RepGraph_EnableDynamicAllocationWarnings) { FReplicationGraphDebugInfo DebugInfo(*GLog); DebugInfo.Flags = FReplicationGraphDebugInfo::ShowNativeClasses; for (TObjectIterator<UReplicationGraph> It; It; ++It) { It->LogGraph(DebugInfo); } ensureAlwaysMsgf(false, TEXT("Very large replication list size requested. NewExpectedSize: %d"), NewExpectedSize); } }
339 Записывает в WorldCleanupDelegateHandle значение FWorldDelegates::OnWorldCleanup.AddWeakLambda( this, [this](UWorld* World, bool, bool) { // Build a list then iterate it to avoid removing while iterating TArray<AActor*> ActorsInWorld; ActorsInWorld.Reserve(ActiveNetworkActors.Num()); for (AActor* Actor : ActiveNetworkActors) { if (Actor->GetWorld() == World) { ActorsInWorld.Emplace(Actor); } } for (AActor* Actor : ActorsInWorld) { RemoveNetworkActor(Actor); } })
```

<a id="sym-721235"></a>

## UReplicationGraph::UReplicationGraph::__anon6ee3c26b0102

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 321 · function

```
UReplicationGraph::UReplicationGraph::__anon6ee3c26b0102(int32 NewExpectedSize)
```

Лямбда AST · строки 321–334

```
320 Захват лямбды — []
322 Если (CVar_RepGraph_EnableDynamicAllocationWarnings)
324   Объявляет — FReplicationGraphDebugInfo DebugInfo(*GLog);
325   Записывает в DebugInfo.Flags значение FReplicationGraphDebugInfo::ShowNativeClasses
327   Цикл — for (TObjectIterator<UReplicationGraph> It; It; ++It)
329     Вызывает It->LogGraph(DebugInfo)
332   Вызывает ensureAlwaysMsgf(false, TEXT("Very large replication list size requested. NewExpectedSize: %d"), NewExpectedSize)
```

<a id="sym-721236"></a>

## UReplicationGraph::UReplicationGraph::__anon6ee3c26b0202

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 342 · function

```
UReplicationGraph::UReplicationGraph::__anon6ee3c26b0202(UWorld* World, bool, bool)
```

Лямбда AST · строки 342–359

```
341 Захват лямбды — [this]
344 Объявляет — TArray<AActor*> ActorsInWorld;
345 Вызывает ActorsInWorld.Reserve(ActiveNetworkActors.Num())
347 Перебор — for (AActor* Actor : ActiveNetworkActors)
349   Если (Actor->GetWorld() == World)
351     Вызывает ActorsInWorld.Emplace(Actor)
355 Перебор — for (AActor* Actor : ActorsInWorld)
357   Вызывает RemoveNetworkActor(Actor)
```

<a id="sym-721237"></a>

## UReplicationGraph::BeginDestroy

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 362 · function

```
void UReplicationGraph::BeginDestroy()
```

AST · строки 362–380

```
364 Вызывает FWorldDelegates::OnWorldCleanup.Remove(WorldCleanupDelegateHandle)
365 Вызывает WorldCleanupDelegateHandle.Reset()
369 Если (!ActiveNetworkActors.IsEmpty())
371   Вызывает UE_LOGF(LogReplicationGraph, Warning, "%d actors were not removed from ReplicationGraph", ActiveNetworkActors.Num())
373   Перебор — for (AActor* Actor : ActiveNetworkActors)
375     Вызывает UE_LOGF(LogReplicationGraph, Log, "  Leaked actor: %ls", *GetFullNameSafe(Actor))
379 Вызывает Super::BeginDestroy()
```

<a id="sym-721238"></a>

## CountReplicationGraphSharedBytes_Private

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 382 · prototype

```
void CountReplicationGraphSharedBytes_Private(FArchive & Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-721239"></a>

## UReplicationGraph::Serialize

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 384 · function

```
void UReplicationGraph::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 384–419

```
386 Вызывает Super::Serialize(Ar)
388 Если (Ar.IsCountingMemory())
390   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UReplicationGraph::Serialize")
396   Объявляет — static uint64 LastSharedCountFrame = 0;
397   Если (GFrameCounter != LastSharedCountFrame)
399     Записывает в LastSharedCountFrame значение GFrameCounter
401     Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("RepGraphSharedBytes", CountReplicationGraphSharedBytes_Private(Ar))
404   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PrioritizedReplicationList", PrioritizedReplicationList.CountBytes(Ar))
405   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("GlobalActorReplicationInfoMap", GlobalActorReplicationInfoMap.CountBytes(Ar))
406   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ActiveNetworkActors", ActiveNetworkActors.CountBytes(Ar))
407   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("RPCSendPolicyMap", RPCSendPolicyMap.CountBytes(Ar))
408   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("RPC_Multicast_OpenChannelForClass", RPC_Multicast_OpenChannelForClass.CountBytes(Ar))
409   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("CSVTracker", CSVTracker.CountBytes(Ar))
411   Если (FastSharedReplicationBunch)
413     Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("FastSharedReplicationBunch", Ar.CountBytes(sizeof(FOutBunch), sizeof(FOutBunch))
415     Вызывает FastSharedReplicationBunch->CountMemory(Ar)
416     Фрагмент с неоднозначным синтаксисом — )
416     Операция — ;
```

<a id="sym-721240"></a>

## UReplicationGraph::InitForNetDriver

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 421 · function

```
void UReplicationGraph::InitForNetDriver(UNetDriver * InNetDriver)
```

AST · строки 421–438

```
423 Ветка препроцессора — #if WITH_SERVER_CODE
424   Вызывает LLM_SCOPE_BYTAG(NetRepGraph)
426   Записывает в NetDriver значение InNetDriver
428   Вызывает InitGlobalActorClassSettings()
429   Вызывает InitGlobalGraphNodes()
431   Записывает в UE::Net::Private::LastTimeLoggedMoreInfo значение 0
433   Перебор — for (UNetConnection* ClientConnection : NetDriver->ClientConnections)
435     Вызывает AddClientConnection(ClientConnection)
```

<a id="sym-721241"></a>

## UReplicationGraph::TearDown

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 440 · function

```
void UReplicationGraph::TearDown()
```

AST · строки 440–445

```
442 Вызывает CSVTracker.TearDown()
444 Вызывает Super::TearDown()
```

<a id="sym-721242"></a>

## UReplicationGraph::InitNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 447 · function

```
void UReplicationGraph::InitNode(UReplicationGraphNode * Node)
```

AST · строки 447–455

```
449 Вызывает Node->Initialize(GraphGlobals)
451 Если (Node->GetRequiresPrepareForReplication())
453   Вызывает PrepareForReplicationNodes.Add(Node)
```

<a id="sym-721243"></a>

## UReplicationGraph::InitGlobalActorClassSettings

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 457 · function

```
void UReplicationGraph::InitGlobalActorClassSettings()
```

AST · строки 457–470

```
460 Объявляет — FClassReplicationInfo NonSpatialClassInfo;
461 Записывает в NonSpatialClassInfo.DistancePriorityScale значение 0.f
463 Вызывает GlobalActorReplicationInfoMap.SetClassInfo( AInfo::StaticClass(), NonSpatialClassInfo )
464 Вызывает GlobalActorReplicationInfoMap.SetClassInfo( APlayerController::StaticClass(), NonSpatialClassInfo )
466 Вызывает RPC_Multicast_OpenChannelForClass.Reset()
467 Вызывает RPC_Multicast_OpenChannelForClass.Set(AActor::StaticClass(), true)
468 Вызывает RPC_Multicast_OpenChannelForClass.Set(AController::StaticClass(), false)
469 Вызывает RPC_Multicast_OpenChannelForClass.Set(AServerStatReplicator::StaticClass(), false)
```

<a id="sym-721244"></a>

## UReplicationGraph::InitGlobalGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 472 · function

```
void UReplicationGraph::InitGlobalGraphNodes()
```

AST · строки 472–475

```
473 Пустое тело функции.
```

<a id="sym-721245"></a>

## UReplicationGraph::InitConnectionGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 477 · function

```
void UReplicationGraph::InitConnectionGraphNodes(UNetReplicationGraphConnection * ConnectionManager)
```

AST · строки 477–482

```
480 Записывает в ConnectionManager->TearOffNode значение CreateNewNode<UReplicationGraphNode_TearOff_ForConnection>()
481 Вызывает ConnectionManager->AddConnectionGraphNode(ConnectionManager->TearOffNode)
```

<a id="sym-721246"></a>

## UReplicationGraph::AddGlobalGraphNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 484 · function

```
void UReplicationGraph::AddGlobalGraphNode(UReplicationGraphNode * GraphNode)
```

Передаёт управление GlobalGraphNodes.Add с аргументами GraphNode. Сам вызов записан как отдельная инструкция.

AST · строки 484–487

```
486 Вызывает GlobalGraphNodes.Add(GraphNode)
```

<a id="sym-721247"></a>

## UReplicationGraph::RemoveGlobalGraphNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 489 · function

```
void UReplicationGraph::RemoveGlobalGraphNode(UReplicationGraphNode * GraphNode)
```

AST · строки 489–496

```
491 Если (GraphNode)
493   Вызывает GlobalGraphNodes.RemoveSwap(GraphNode)
494   Вызывает PrepareForReplicationNodes.RemoveSwap(GraphNode)
```

<a id="sym-721248"></a>

## UReplicationGraph::AddConnectionGraphNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 498 · function

```
void UReplicationGraph::AddConnectionGraphNode(UReplicationGraphNode * GraphNode,UNetReplicationGraphConnection * ConnectionManager)
```

Передаёт управление ConnectionManager->AddConnectionGraphNode с аргументами GraphNode. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает ConnectionManager->AddConnectionGraphNode(GraphNode)
```

<a id="sym-721249"></a>

## UReplicationGraph::RemoveConnectionGraphNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 503 · function

```
void UReplicationGraph::RemoveConnectionGraphNode(UReplicationGraphNode * GraphNode,UNetReplicationGraphConnection * ConnectionManager)
```

Передаёт управление ConnectionManager->RemoveConnectionGraphNode с аргументами GraphNode. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает ConnectionManager->RemoveConnectionGraphNode(GraphNode)
```

<a id="sym-721250"></a>

## UReplicationGraph::FindConnectionManager

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 508 · function

```
UNetReplicationGraphConnection * UReplicationGraph::FindConnectionManager(UNetConnection * NetConnection) const
```

AST · строки 508–542

```
510 Ветка препроцессора — #if WITH_SERVER_CODE
511   Вызывает check(NetConnection)
515   Если (NetConnection->GetUChildConnection() != nullptr)
517     Записывает в NetConnection значение ((UChildConnection*)NetConnection)->Parent
518     Вызывает UE_LOGF(LogReplicationGraph, Verbose, "UReplicationGraph::FindOrAddConnectionManager was called with a child connection, redirecting to parent")
519     Вызывает check(NetConnection != nullptr)
522   Вызывает check(NetConnection->GetDriver() == NetDriver)
524   Перебор — for (UNetReplicationGraphConnection* ConnManager : Connections)
526     Если (ConnManager->NetConnection == NetConnection)
528       Возвращает ConnManager
532   Перебор — for (UNetReplicationGraphConnection* ConnManager : PendingConnections)
534     Если (ConnManager->NetConnection == NetConnection)
536       Возвращает ConnManager
541 Возвращает nullptr
```

<a id="sym-721251"></a>

## UReplicationGraph::FindOrAddConnectionManager

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 544 · function

```
UNetReplicationGraphConnection * UReplicationGraph::FindOrAddConnectionManager(UNetConnection * NetConnection)
```

AST с фрагментами · строки 544–585

```
546 Ветка препроцессора — #if WITH_SERVER_CODE
547   Вызывает check(NetConnection)
551   Если (NetConnection->GetUChildConnection() != nullptr)
553     Записывает в NetConnection значение ((UChildConnection*)NetConnection)->Parent
554     Вызывает UE_LOGF(LogReplicationGraph, Verbose, "UReplicationGraph::FindOrAddConnectionManager was called with a child connection, redirecting to parent")
555     Вызывает check(NetConnection != nullptr)
558   Вызывает check(NetConnection->GetDriver() == NetDriver)
561   Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraph_FindConnectionManager)
562   Перебор — for (UNetReplicationGraphConnection* ConnManager : Connections)
564     Если (ConnManager->NetConnection == NetConnection)
566       Возвращает ConnManager
570   Перебор — for (UNetReplicationGraphConnection* ConnManager : PendingConnections)
572     Если (ConnManager->NetConnection == NetConnection)
574       Возвращает ConnManager
579   Объявляет — UNetReplicationGraphConnection* NewManager = CreateClientConnectionManagerInternal(NetConnection);
580   Вызывает PendingConnections.Add(NewManager)
581   Возвращает NewManager
582   Ветка препроцессора — #else
583     Возвращает nullptr
```

<a id="sym-721252"></a>

## UReplicationGraph::AddClientConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 587 · function

```
void UReplicationGraph::AddClientConnection(UNetConnection * NetConnection)
```

AST · строки 587–615

```
589 Ветка препроцессора — #if WITH_SERVER_CODE
592   Если (NetConnection->GetUChildConnection() != nullptr)
594     Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraph::AddClientConnection was called with a child connection, dropping.")
595     Завершает вызов без значения
599   Цикл — for (int32 i=PendingConnections.Num()-1; i >= 0; --i)
601     Если (UNetReplicationGraphConnection* ConnManager = PendingConnections[i])
603       Если (ConnManager->NetConnection == NetConnection)
605         Вызывает PendingConnections.RemoveAtSwap(i, EAllowShrinking::No)
606         Вызывает Connections.Add(ConnManager)
607         Завершает вызов без значения
613   Вызывает Connections.Add(CreateClientConnectionManagerInternal(NetConnection))
```

<a id="sym-721253"></a>

## UReplicationGraph::CreateClientConnectionManagerInternal

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 617 · function

```
UNetReplicationGraphConnection * UReplicationGraph::CreateClientConnectionManagerInternal(UNetConnection * Connection)
```

AST · строки 617–638

```
619 Вызывает repCheckf(Connection->GetReplicationConnectionDriver() == nullptr, TEXT("Connection %s on NetDriver %s already has a ReplicationConnectionDriver %s"), *GetNameSafe(Connection), *GetNameSafe(Connection->Driver), *Connection->GetReplicationConnectionDriver()->GetName() )
622 Объявляет — UNetReplicationGraphConnection* NewConnectionManager = NewObject<UNetReplicationGraphConnection>(this, ReplicationConnectionManagerClass.Get());
625 Объявляет — const int32 NewConnectionNum = Connections.Num() + PendingConnections.Num();
626 Записывает в NewConnectionManager->ConnectionOrderNum значение NewConnectionNum
629 Вызывает NewConnectionManager->InitForGraph(this)
632 Вызывает NewConnectionManager->InitForConnection(Connection)
635 Вызывает InitConnectionGraphNodes(NewConnectionManager)
637 Возвращает NewConnectionManager
```

<a id="sym-721254"></a>

## UReplicationGraph::FixGraphConnectionList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 640 · function

```
UNetReplicationGraphConnection * UReplicationGraph::FixGraphConnectionList(TArray<UNetReplicationGraphConnection * > & OutList,int32 & ConnectionNum,UNetConnection * RemovedNetConnection)
```

AST · строки 640–667

```
642 Объявляет — UNetReplicationGraphConnection* RemovedGraphConnection(nullptr);
644 Цикл — for (int32 Index = 0; Index < OutList.Num(); ++Index)
646   Объявляет — UNetReplicationGraphConnection* CurrentGraphConnection = OutList[Index];
647   Если (CurrentGraphConnection->NetConnection != RemovedNetConnection)
650     Объявляет — const int32 NewConnectionNum = ConnectionNum++;
651     Записывает в CurrentGraphConnection->ConnectionOrderNum значение NewConnectionNum
653   Иначе
656     Вызывает ensureMsgf(RemovedGraphConnection==nullptr, TEXT("Found multiple GraphConnections for the same NetConnection: %s.  PreviousGraphConnection(%i): %s | CurrentGraphConnection(%i): %s"), *RemovedNetConnection->Describe(), RemovedGraphConnection->ConnectionOrderNum, *RemovedGraphConnection->GetName(), CurrentGraphConnection->ConnectionOrderNum, *CurrentGraphConnection->GetName())
660     Записывает в RemovedGraphConnection значение CurrentGraphConnection
662     Вызывает OutList.RemoveAtSwap(Index--, EAllowShrinking::No)
666 Возвращает RemovedGraphConnection
```

<a id="sym-721255"></a>

## UReplicationGraph::RemoveClientConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 669 · function

```
void UReplicationGraph::RemoveClientConnection(UNetConnection * NetConnection)
```

AST · строки 669–701

```
673 Если (NetConnection->GetUChildConnection() != nullptr)
675   Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraph::RemoveClientConnection was called with a child connection!")
676   Завершает вызов без значения
679 Объявляет — int32 ConnectionNum = 0;
681 Объявляет — UNetReplicationGraphConnection* ActiveGraphConnectionRemoved = FixGraphConnectionList(MutableView(Connections), ConnectionNum, NetConnection);
682 Объявляет — UNetReplicationGraphConnection* PendingGraphConnectionRemoved = FixGraphConnectionList(MutableView(PendingConnections), ConnectionNum, NetConnection);
684 Если (ActiveGraphConnectionRemoved)
686   Вызывает ActiveGraphConnectionRemoved->TearDown()
687   Вызывает ensure(PendingGraphConnectionRemoved == nullptr)
690 Если (PendingGraphConnectionRemoved)
692   Вызывает PendingGraphConnectionRemoved->TearDown()
693   Вызывает ensure(ActiveGraphConnectionRemoved == nullptr)
696 Если (!ActiveGraphConnectionRemoved && !PendingGraphConnectionRemoved)
699   Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraph::RemoveClientConnection could not find connection %ls in Connections (%d) or PendingConnections (%d) lists", *GetNameSafe(NetConnection), Connections.Num(), PendingConnections.Num())
```

<a id="sym-721256"></a>

## UReplicationGraph::SetRepDriverWorld

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 703 · function

```
void UReplicationGraph::SetRepDriverWorld(UWorld * InWorld)
```

AST · строки 703–709

```
705 Если (GraphGlobals.IsValid())
707   Записывает в GraphGlobals->World значение InWorld
```

<a id="sym-721257"></a>

## UReplicationGraph::InitializeActorsInWorld

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 711 · function

```
void UReplicationGraph::InitializeActorsInWorld(UWorld * InWorld)
```

AST · строки 711–733

```
713 Ветка препроцессора — #if WITH_SERVER_CODE
714   Вызывает check(GraphGlobals.IsValid())
715   Вызывает checkf(GraphGlobals->World == InWorld, TEXT("UReplicationGraph::InitializeActorsInWorld world mismatch. %s vs %s"), *GetPathNameSafe(GraphGlobals->World), *GetPathNameSafe(InWorld))
717   Если (InWorld)
719     Если (InWorld->AreActorsInitialized())
721       Вызывает InitializeForWorld(InWorld)
723     Иначе
726       Вызывает InWorld->OnActorsInitialized.AddLambda([&](const UWorld::FActorsInitializedParams& P) { this->InitializeForWorld(P.World); })
```

<a id="sym-721258"></a>

## UReplicationGraph::InitializeActorsInWorld::__anon6ee3c26b0302

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 727 · function

```
UReplicationGraph::InitializeActorsInWorld::__anon6ee3c26b0302(const UWorld::FActorsInitializedParams& P)
```

Лямбда AST · строки 727–729

```
726 Захват лямбды — [&]
728 Вызывает this->InitializeForWorld(P.World)
```

<a id="sym-721259"></a>

## UReplicationGraph::InitializeForWorld

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 735 · function

```
void UReplicationGraph::InitializeForWorld(UWorld * World)
```

AST · строки 735–765

```
737 Ветка препроцессора — #if WITH_SERVER_CODE
738   Вызывает LLM_SCOPE_BYTAG(NetRepGraph)
740   Вызывает ActiveNetworkActors.Reset()
741   Вызывает GlobalActorReplicationInfoMap.ResetActorMap()
743   Перебор — for (UReplicationGraphNode* Manager : GlobalGraphNodes)
745     Вызывает Manager->NotifyResetAllNetworkActors()
748   Перебор — for (UNetReplicationGraphConnection* RepGraphConnection : Connections)
750     Вызывает RepGraphConnection->NotifyResetAllNetworkActors()
753   Если (World)
755     Цикл — for (FActorIterator Iter(World); Iter; ++Iter)
757       Объявляет — AActor* Actor = *Iter;
758       Если (IsValid(Actor) && ULevel::IsNetActor(Actor))
760         Вызывает AddNetworkActor(Actor)
```

<a id="sym-721260"></a>

## UReplicationGraph::AddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 767 · function

```
void UReplicationGraph::AddNetworkActor(AActor * Actor)
```

AST · строки 767–797

```
769 Вызывает LLM_SCOPE_BYTAG(NetRepGraph)
770 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraph_AddNetworkActor)
772 Если (IsActorValidForReplicationGather(Actor) == false)
774   Завершает вызов без значения
777 Если (NetDriver && !NetDriver->ShouldReplicateActor(Actor))
779   Завершает вызов без значения
782 Объявляет — bool bWasAlreadyThere = false;
783 Вызывает ActiveNetworkActors.Add(Actor, &bWasAlreadyThere)
784 Если (bWasAlreadyThere)
787   Завершает вызов без значения
790 Вызывает ensureMsgf(!Actor->bNetTemporary, TEXT("ReplicationGraph does not support bNetTemporary. Actor: %s has bNetTemporary set."), *Actor->GetPathName())
793 Объявляет — FGlobalActorReplicationInfo& GlobalInfo = GlobalActorReplicationInfoMap.Get(Actor);
794 Записывает в GlobalInfo.bWantsToBeDormant значение Actor->NetDormancy > DORM_Awake
796 Вызывает RouteAddNetworkActorToNodes(FNewReplicatedActorInfo(Actor), GlobalInfo)
```

<a id="sym-721261"></a>

## UReplicationGraph::SetRoleSwapOnReplicate

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 799 · function

```
void UReplicationGraph::SetRoleSwapOnReplicate(AActor * Actor,bool bSwapRoles)
```

AST · строки 799–805

```
801 Если (FGlobalActorReplicationInfo* GlobalInfo = GlobalActorReplicationInfoMap.Find(Actor))
803   Записывает в GlobalInfo->bSwapRolesOnReplicate значение bSwapRoles
```

<a id="sym-721262"></a>

## UReplicationGraph::RouteAddNetworkActorToNodes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 807 · function

```
void UReplicationGraph::RouteAddNetworkActorToNodes(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & GlobalInfo)
```

AST · строки 807–814

```
810 Перебор — for (UReplicationGraphNode* Node : GlobalGraphNodes)
812   Вызывает Node->NotifyAddNetworkActor(ActorInfo)
```

<a id="sym-721263"></a>

## UReplicationGraph::RemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 816 · function

```
void UReplicationGraph::RemoveNetworkActor(AActor * Actor)
```

AST · строки 816–880

```
818 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraph_RemoveNetworkActor)
820 Если (UNLIKELY(!IsValid(Actor)))
822   Вызывает UE_LOGF( LogReplicationGraph, Warning, "Actor should still be valid during removal from networking: %ls", *GetFullNameSafe(Actor))
828   Если (!Actor)
830     Завершает вызов без значения
834 Объявляет — const bool bWasInActiveSet = ActiveNetworkActors.Remove(Actor) > 0;
835 Если (UNLIKELY(!bWasInActiveSet))
837   Вызывает UE_LOGF( LogReplicationGraph, Verbose, "Removing Actor that was not in the active set: %ls", *GetFullNameSafe(Actor))
843 Иначе
846   Если (Actor->GetTearOff() == false)
848     Вызывает UE_CLOGF( CVar_RepGraph_LogActorRemove > 0, LogReplicationGraph, Display, "UReplicationGraph::RemoveNetworkActor %ls", *GetFullNameSafe(Actor))
854     Вызывает RouteRemoveNetworkActorToNodes(FNewReplicatedActorInfo(Actor))
858   Вызывает QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraph_RemoveNetworkActor_FromConnectionsMap)
860   Перебор — for (UNetReplicationGraphConnection* ConnectionManager : Connections)
862     Вызывает ConnectionManager->ActorInfoMap.RemoveActor(Actor)
863     Вызывает ConnectionManager->RemoveActorFromAllPrevDormantActorLists(Actor)
868 Объявляет — const bool bWasInReplicationInfoMap = GlobalActorReplicationInfoMap.Remove(Actor) > 0;
870 Если (UNLIKELY(!bWasInActiveSet && bWasInReplicationInfoMap))
874   Вызывает UE_LOGF( LogReplicationGraph, Warning, "Actor replication info found for actor that was not in the active set: %ls", *GetFullNameSafe(Actor))
```

<a id="sym-721264"></a>

## UReplicationGraph::RouteRemoveNetworkActorToNodes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 882 · function

```
void UReplicationGraph::RouteRemoveNetworkActorToNodes(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 882–890

```
884 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraph_RouteRemoveNetworkActorToNodes)
886 Перебор — for (UReplicationGraphNode* Node : GlobalGraphNodes)
888   Вызывает Node->NotifyRemoveNetworkActor(ActorInfo)
```

<a id="sym-721265"></a>

## UReplicationGraph::RouteRenameNetworkActorToNodes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 892 · function

```
void UReplicationGraph::RouteRenameNetworkActorToNodes(const FRenamedReplicatedActorInfo & ActorInfo)
```

AST · строки 892–901

```
894 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraph_RouteRenameNetworkActorToNodes)
897 Перебор — for (UReplicationGraphNode* Node : GlobalGraphNodes)
899   Вызывает Node->NotifyActorRenamed(ActorInfo)
```

<a id="sym-721266"></a>

## UReplicationGraph::ForceNetUpdate

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 903 · function

```
void UReplicationGraph::ForceNetUpdate(AActor * Actor)
```

AST · строки 903–914

```
905 Если (FGlobalActorReplicationInfo* RepInfo = GlobalActorReplicationInfoMap.Find(Actor))
907   Записывает в RepInfo->ForceNetUpdateFrame значение ReplicationGraphFrame
908   Ветка препроцессора — #if REPGRAPH_ENABLE_FORCENETUPDATE_DELEGATE
909     Вызывает RepInfo->Events.ForceNetUpdate.Broadcast(Actor, *RepInfo)
912   Вызывает CSVTracker.PostActorForceUpdated(Actor->GetClass())
```

<a id="sym-721267"></a>

## UReplicationGraph::FlushNetDormancy

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 916 · function

```
void UReplicationGraph::FlushNetDormancy(AActor * Actor,bool bWasDormInitial)
```

AST · строки 916–971

```
918 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraph_FlushNetDormancy)
920 Если (Actor->IsActorInitialized() == false)
922   Вызывает UE_CLOGF(CVar_RepGraph_LogActorAdd > 0, LogReplicationGraph, Display, "UReplicationGraph::FlushNetDormancy called on %ls but not fully initiailized yet. Discarding.", *Actor->GetPathName())
923   Завершает вызов без значения
926 Если (IsActorValidForReplication(Actor) == false)
928   Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails > 0, LogReplicationGraph, Display, "UReplicationGraph::FlushNetDormancy called on %ls. Ignored since actor is destroyed or about to be", *Actor->GetPathName())
929   Завершает вызов без значения
932 Объявляет — FGlobalActorReplicationInfo& GlobalInfo = GlobalActorReplicationInfoMap.Get(Actor);
933 Объявляет — const bool bNewWantsToBeDormant = (Actor->NetDormancy > DORM_Awake);
935 Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails > 0, LogReplicationGraph, Display, "UReplicationGraph::FlushNetDormancy %ls. Old WantsToBeDormant: %d. New WantsToBeDormant: %d", *Actor->GetPathName(), GlobalInfo.bWantsToBeDormant, bNewWantsToBeDormant)
937 Если (GlobalInfo.bWantsToBeDormant != bNewWantsToBeDormant)
939   Вызывает UE_LOGF(LogReplicationGraph, Verbose, "UReplicationGraph::FlushNetDormancy %ls. WantsToBeDormant is changing (%d -> %d) from a Flush! We expect NotifyActorDormancyChange to be called first.", *Actor->GetPathName(), (bool)GlobalInfo.bWantsToBeDormant, bNewWantsToBeDormant)
940   Записывает в GlobalInfo.bWantsToBeDormant значение Actor->NetDormancy > DORM_Awake
943 Если (GlobalInfo.bWantsToBeDormant == false)
946   Завершает вызов без значения
949 Если (ReplicationGraphFrame == GlobalInfo.LastFlushNetDormancyFrame)
952   Завершает вызов без значения
955 Записывает в GlobalInfo.LastFlushNetDormancyFrame значение ReplicationGraphFrame
957 Если (bWasDormInitial)
959   Вызывает AddNetworkActor(Actor)
962 Объявляет — FNotifyActorFlushDormancy DormancyFlushEvent = GlobalInfo.Events.DormancyFlush;
963 Вызывает DormancyFlushEvent.Broadcast(Actor, GlobalInfo)
967 Перебор — for (UNetReplicationGraphConnection* ConnectionManager: Connections)
969   Вызывает ConnectionManager->SetActorNotDormantOnConnection(Actor)
```

<a id="sym-721268"></a>

## UReplicationGraph::NotifyActorTearOff

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 973 · function

```
void UReplicationGraph::NotifyActorTearOff(AActor * Actor)
```

AST · строки 973–991

```
976 Перебор — for (UNetReplicationGraphConnection* ConnectionManager: Connections)
978   Если (FConnectionReplicationActorInfo* Info = ConnectionManager->ActorInfoMap.Find(Actor))
980     Объявляет — UActorChannel* Channel = Info->Channel;
981     Если (Channel && Channel->Actor)
983       Записывает в Info->bTearOff значение true
984       Вызывает ConnectionManager->TearOffNode->NotifyTearOffActor(Actor, Info->LastRepFrameNum)
990 Вызывает RouteRemoveNetworkActorToNodes(FNewReplicatedActorInfo(Actor))
```

<a id="sym-721269"></a>

## UReplicationGraph::NotifyActorFullyDormantForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 993 · function

```
void UReplicationGraph::NotifyActorFullyDormantForConnection(AActor * Actor,UNetConnection * Connection)
```

AST · строки 993–1018

```
995 Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraph_NotifyActorFullyDormantForConnection)
999 Если (Connection->GetUChildConnection() != nullptr)
1001   Записывает в Connection значение ((UChildConnection*)Connection)->Parent
1002   Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraph::NotifyActorFullyDormantForConnection was called for a child connection %ls on actor %ls", *Connection->GetName(), *Actor->GetName())
1003   Вызывает check(Connection != nullptr)
1007 Перебор — for (UNetReplicationGraphConnection* ConnectionManager: Connections)
1009   Если (ConnectionManager->NetConnection == Connection)
1011     Если (FConnectionReplicationActorInfo* Info = ConnectionManager->ActorInfoMap.Find(Actor))
1013       Записывает в Info->bDormantOnConnection значение true
1015     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-721270"></a>

## UReplicationGraph::NotifyActorDormancyChange

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1020 · function

```
void UReplicationGraph::NotifyActorDormancyChange(AActor * Actor,ENetDormancy OldDormancyState)
```

AST · строки 1020–1057

```
1022 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraph_NotifyActorDormancyChange)
1024 Объявляет — FGlobalActorReplicationInfo* ActorRepInfo = GlobalActorReplicationInfoMap.Find(Actor);
1025 Если (!ActorRepInfo)
1027   Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails > 0, LogReplicationGraph, Display, "UReplicationGraph::NotifyActorDormancyChange %ls. Ignoring change since actor is not registered yet.", *Actor->GetPathName())
1028   Завершает вызов без значения
1031 Если (IsActorValidForReplication(Actor) == false)
1033   Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails > 0, LogReplicationGraph, Display, "UReplicationGraph::NotifyActorDormancyChange %ls. Ignoring change since actor is destroyed or about to be.", *Actor->GetPathName())
1034   Завершает вызов без значения
1037 Объявляет — ENetDormancy CurrentDormancy = Actor->NetDormancy;
1039 Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails > 0, LogReplicationGraph, Display, "UReplicationGraph::NotifyActorDormancyChange %ls. Old WantsToBeDormant: %d. New WantsToBeDormant: %d", *Actor->GetPathName(), ActorRepInfo->bWantsToBeDormant, CurrentDormancy > DORM_Awake ? 1 : 0)
1041 Объявляет — const bool bOldWantsToBeDormant = OldDormancyState > DORM_Awake;
1042 Объявляет — const bool bNewWantsToBeDormant = CurrentDormancy > DORM_Awake;
1044 Записывает в ActorRepInfo->bWantsToBeDormant значение bNewWantsToBeDormant
1045 Вызывает ActorRepInfo->Events.DormancyChange.Broadcast(Actor, *ActorRepInfo, CurrentDormancy, OldDormancyState)
1048 Если (!bNewWantsToBeDormant && bOldWantsToBeDormant)
1052   Перебор — for (UNetReplicationGraphConnection* ConnectionManager: Connections)
1054     Вызывает ConnectionManager->SetActorNotDormantOnConnection(Actor)
```

<a id="sym-721271"></a>

## UReplicationGraph::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1059 · function

```
void UReplicationGraph::NotifyActorRenamed(AActor * Actor,UObject * PreviousOuter,FName PreviousName)
```

AST · строки 1059–1083

```
1061 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraph_NotifyActorRenamed)
1062 Вызывает CSV_CUSTOM_STAT(ReplicationGraph, NumActorRenames, 1, ECsvCustomStatOp::Accumulate)
1064 Если (!IsActorValidForReplication(Actor))
1066   Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraph::NotifyActorRenamed %ls. Actor invalid for replication.", *GetFullNameSafe(Actor))
1067   Завершает вызов без значения
1070 Объявляет — const bool bIsActorDynamic = !Actor->IsFullNameStableForNetworking();
1072 Если (UE::Net::Private::CVar_RepGraph_HandleDynamicActorRename && bIsActorDynamic)
1074   Объявляет — ULevel* PreviousLevel = Cast<ULevel>(PreviousOuter);
1075   Объявляет — FName PreviousStreamingLevelName = (PreviousLevel && PreviousLevel->IsPersistentLevel() == false) ? PreviousLevel->GetOutermost()->GetFName() : NAME_None;
1078   Вызывает GlobalActorReplicationInfoMap.NotifyActorRenamed(Actor, PreviousStreamingLevelName)
1080   Объявляет — FRenamedReplicatedActorInfo RenameInfo(Actor, PreviousStreamingLevelName);
1081   Вызывает RouteRenameNetworkActorToNodes(RenameInfo)
```

<a id="sym-721272"></a>

## ReadyForNextReplication

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1085 · function

```
bool ReadyForNextReplication(FConnectionReplicationActorInfo & ConnectionData,FGlobalActorReplicationInfo & GlobalData,const uint32 FrameNum)
```

AST · строки 1085–1088

```
1087 Возвращает (ConnectionData.NextReplicationFrameNum <= FrameNum || GlobalData.ForceNetUpdateFrame > ConnectionData.LastRepFrameNum)
```

<a id="sym-721273"></a>

## ReadyForNextReplication_FastPath

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1090 · function

```
bool ReadyForNextReplication_FastPath(FConnectionReplicationActorInfo & ConnectionData,FGlobalActorReplicationInfo & GlobalData,const uint32 FrameNum)
```

AST · строки 1090–1093

```
1092 Возвращает (ConnectionData.FastPath_NextReplicationFrameNum <= FrameNum || GlobalData.ForceNetUpdateFrame > ConnectionData.FastPath_LastRepFrameNum)
```

<a id="sym-721274"></a>

## UReplicationGraph::ServerReplicateActors

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1112 · function

```
int32 UReplicationGraph::ServerReplicateActors(float DeltaSeconds)
```

AST с фрагментами · строки 1112–1447

```
1114 Вызывает LLM_SCOPE_BYTAG(NetRepGraph)
1116 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1117   Если (CVar_RepGraph_Pause)
1119     Возвращает 0
1123   Объявляет — int32 TargetUpdatesPerSecond = CVar_RepGraph_Frequency;
1124   Ветка препроцессора — #if WITH_EDITOR
1125     Если ( CVar_RepGraph_Frequency <= 0 && CVar_RepGraph_Frequency_MatchTargetInPIE > 0)
1127       Если (GIsEditor && GIsPlayInEditorWorld)
1130         Записывает в TargetUpdatesPerSecond значение NetDriver->GetNetServerMaxTickRate()
1134   Объявляет — const float TimeBetweenUpdates = TargetUpdatesPerSecond > 0 ? (1.f / (float)TargetUpdatesPerSecond) : 0.f;
1136   Обновляет TimeLeftUntilUpdate операцией -= с DeltaSeconds
1137   Если (TimeLeftUntilUpdate > 0.f)
1139     Возвращает 0
1141   Записывает в TimeLeftUntilUpdate значение TimeBetweenUpdates
1144 Вызывает SCOPED_NAMED_EVENT(UReplicationGraph_ServerReplicateActors, FColor::Green)
1146 Операция — ++NetDriver->ReplicationFrame
1147 Объявляет — const uint32 FrameNum = ReplicationGraphFrame;
1148 Вызывает FrameReplicationStats.Reset()
1150 Записывает в bWasConnectionSaturated значение false
1151 Записывает в bWasConnectionFastPathSaturated значение false
1153 Объявляет — TSet<UNetConnection*> ConnectionsToClose;
1155 Операция — ON_SCOPE_EXIT { // We increment this after our replication has happened. If we increment at the beginning of this function, then we rep with FrameNum X, then start the next game frame with the same FrameNum X. If at the top of that frame, // when processing packets, ticking, etc, we get calls to TearOff, ForceNetUpdate etc which make use of ReplicationGraphFrame, they will be using a stale frame num. So we could replicate, get a server move next frame, ForceNetUpdate, but think we // already replicated this frame. ReplicationGraphFrame++
1162 Перебор — for (UNetConnection* ConnectionToClose : ConnectionsToClose)
1164   Вызывает ConnectionToClose->Close()
```

<a id="sym-721275"></a>

## UReplicationGraph::ReplicateActorListsForConnections_Default

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1449 · function

```
void UReplicationGraph::ReplicateActorListsForConnections_Default(UNetReplicationGraphConnection * ConnectionManager,FGatheredReplicationActorLists & GatheredReplicationListsForConnection,FNetViewerArray & Viewers)
```

AST · строки 1449–1704

```
1451 Ветка препроцессора — #if WITH_SERVER_CODE
1452   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1453     Объявляет — const bool bEnableFullActorPrioritizationDetails = DO_REPGRAPH_DETAILS(bEnableFullActorPrioritizationDetailsAllConnections || ConnectionManager->bEnableFullActorPrioritizationDetails);
1454     Объявляет — const bool bDoDistanceCull = (CVar_RepGraph_SkipDistanceCull == 0);
1455     Объявляет — const bool bDoCulledOnConnectionCount = (CVar_RepGraph_PrintCulledOnConnectionClasses == 1);
1456     Записывает в bTrackClassReplication значение (CVar_RepGraph_TrackClassReplication > 0 || CVar_RepGraph_PrintTrackClassReplication > 0)
1457     Если (!bTrackClassReplication)
1459       Вызывает ChangeClassAccumulator.Reset()
1460       Вызывает NoChangeClassAccumulator.Reset()
1463     Ветка препроцессора — #else
1464       Объявляет — const bool bEnableFullActorPrioritizationDetails = false;
1465       Объявляет — const bool bDoDistanceCull = true;
1466       Объявляет — const bool bDoCulledOnConnectionCount = false;
1470   Объявляет — FNativeClassAccumulator DormancyClassAccumulator;
1471   Объявляет — FNativeClassAccumulator DistanceClassAccumulator;
1473   Объявляет — int32 NumGatheredActorsOnConnection = 0;
1474   Объявляет — int32 NumPrioritizedActorsOnConnection = 0;
1476   Объявляет — UNetConnection* const NetConnection = ConnectionManager->NetConnection;
1477   Объявляет — FPerConnectionActorInfoMap& ConnectionActorInfoMap = ConnectionManager->ActorInfoMap;
1478   Объявляет — const uint32 FrameNum = ReplicationGraphFrame;
1484   Вызывает QUICK_SCOPE_CYCLE_COUNTER(NET_ReplicateActors_PrioritizeForConnection)
1489   Вызывает PrioritizedReplicationList.Reset()
1490   Объявляет — TArray<FPrioritizedRepList::FItem>* SortingArray = &PrioritizedReplicationList.Items;
1492   Объявляет — const float MaxDistanceScaling = PrioritizationConstants.MaxDistanceScaling;
1493   Объявляет — const uint32 MaxFramesSinceLastRep = PrioritizationConstants.MaxFramesSinceLastRep;
1496   Объявляет — const TArrayView<const FActorRepListType> Actors = GatheredReplicationListsForConnection.ViewActors(EActorRepListTypeFlags::Default);
1497   Обновляет NumGatheredActorsOnConnection операцией += с Actors.Num()
1499   Перебор — for (const FActorRepListType& Actor : Actors)
1501     Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(Prioritize_InnerLoop)
1503     Если (!ensureMsgf(IsActorValidForReplication_LogMoreInfo(Actor), TEXT("Actor not valid for replication")))
1505       Переходит к следующей итерации — continue;
1513     Если (RepGraphConditionalActorBreakpoint(Actor, NetConnection))
1515       Вызывает UE_LOGF(LogReplicationGraph, Display, "UReplicationGraph PrioritizeActor: %ls", *Actor->GetName())
1518     Объявляет — FConnectionReplicationActorInfo& ConnectionData = ConnectionActorInfoMap.FindOrAdd(Actor);
1520     Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(Prioritize_InnerLoop_ConnGlobalLookUp)
1523     Если (ConnectionData.bDormantOnConnection)
1525       Вызывает DO_REPGRAPH_DETAILS(PrioritizedReplicationList.GetNextSkippedDebugDetails(Actor)->bWasDormant = true)
1526       Если (bDoCulledOnConnectionCount)
1528         Вызывает DormancyClassAccumulator.Increment(Actor->GetClass())
1530       Переходит к следующей итерации — continue;
1533     Объявляет — FGlobalActorReplicationInfo& GlobalData = GlobalActorReplicationInfoMap.Get(Actor);
1535     Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(Prioritize_InnerLoop_PostGlobalLookUp)
1539     Если (!ReadyForNextReplication(ConnectionData, GlobalData, FrameNum))
1541       Вызывает DO_REPGRAPH_DETAILS(PrioritizedReplicationList.GetNextSkippedDebugDetails(Actor)->FramesTillNextReplication = (FrameNum - ConnectionData.LastRepFrameNum))
1542       Переходит к следующей итерации — continue;
1545     Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(Prioritize_InnerLoop_PostReady)
1548     Объявляет — FPrioritizedActorFullDebugDetails* DebugDetails = nullptr;
1549     Если (DO_REPGRAPH_DETAILS(UNLIKELY(bEnableFullActorPrioritizationDetails)))
1551       Вызывает DO_REPGRAPH_DETAILS(DebugDetails = PrioritizedReplicationList.GetNextFullDebugDetails(Actor))
1554     Объявляет — float AccumulatedPriority = GlobalData.Settings.AccumulatedNetPriorityBias;
1559     Если (GlobalData.Settings.DistancePriorityScale > 0.f)
1562       Объявляет — FVector::FReal SmallestDistanceSq = std::numeric_limits<FVector::FReal>::max();
1563       Объявляет — int32 ViewersThatSkipActor = 0;
1565       Перебор — for (const FNetViewer& CurViewer : Viewers)
1567         Объявляет — const FVector::FReal DistSq = (GlobalData.WorldLocation - CurViewer.ViewLocation).SizeSquared();
1568         Записывает в SmallestDistanceSq значение FMath::Min(DistSq, SmallestDistanceSq)
1571         Если (bDoDistanceCull && ConnectionData.GetCullDistanceSquared() > 0.f && DistSq > ConnectionData.GetCullDistanceSquared())
1573           Операция — ++ViewersThatSkipActor
1574           Переходит к следующей итерации — continue;
1579       Если (ViewersThatSkipActor >= Viewers.Num())
1581         Вызывает DO_REPGRAPH_DETAILS(PrioritizedReplicationList.GetNextSkippedDebugDetails(Actor)->DistanceCulled = static_cast<float>(FMath::Sqrt(SmallestDistanceSq)))
1584         Если (bDoCulledOnConnectionCount)
1586           Вызывает DistanceClassAccumulator.Increment(Actor->GetClass())
1588         Переходит к следующей итерации — continue;
1591       Объявляет — const float DistanceFactor = FMath::Clamp(static_cast<float>(SmallestDistanceSq / MaxDistanceScaling), 0.f, 1.f) * GlobalData.Settings.DistancePriorityScale;
1592       Если (DO_REPGRAPH_DETAILS(UNLIKELY(DebugDetails)))
1594         Записывает в DebugDetails->DistanceSq значение SmallestDistanceSq
1595         Записывает в DebugDetails->DistanceFactor значение DistanceFactor
1598       Обновляет AccumulatedPriority операцией += с DistanceFactor
1601     Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(Prioritize_InnerLoop_PostCull)
1604     Вызывает UpdateActorChannelCloseFrameNum(Actor, ConnectionData, GlobalData, FrameNum, NetConnection)
1611     Если (GlobalData.Settings.StarvationPriorityScale > 0.f)
1614       Объявляет — const float FramesSinceLastRep = ((float)(FrameNum - ConnectionData.LastRepFrameNum)) * GlobalData.Settings.StarvationPriorityScale;
1615       Объявляет — const float StarvationFactor = 1.f - FMath::Clamp<float>(FramesSinceLastRep / (float)MaxFramesSinceLastRep, 0.f, 1.f);
1617       Обновляет AccumulatedPriority операцией += с StarvationFactor
1619       Если (DO_REPGRAPH_DETAILS(UNLIKELY(DebugDetails)))
1621         Записывает в DebugDetails->FramesSinceLastRap значение static_cast<uint32>(FMath::TruncToInt32(FramesSinceLastRep))
1622         Записывает в DebugDetails->StarvationFactor значение StarvationFactor
1633     Если (GlobalData.bWantsToBeDormant && ConnectionData.LastRepFrameNum > 0)
1635       Обновляет AccumulatedPriority операцией -= с 1.5f
1642     Если (GlobalData.ForceNetUpdateFrame > ConnectionData.LastRepFrameNum)
1645       Обновляет AccumulatedPriority операцией -= с 1.f
1647       Если (DO_REPGRAPH_DETAILS(UNLIKELY(DebugDetails)))
1649         Записывает в DebugDetails->GameCodeScaling значение -1.f
1656     Перебор — for (const FNetViewer& CurViewer : Viewers)
1659       Если (Actor == CurViewer.ViewTarget || Actor == CurViewer.InViewer)
1661         Если (UE::Net::CVar_ForceConnectionViewerPriority > 0)
1663           Записывает в AccumulatedPriority значение -MAX_FLT
1665         Иначе
1667           Обновляет AccumulatedPriority операцией -= с 10.0f
1669         Выходит из ближайшего цикла или switch — break;
1673     Вызывает SortingArray->Emplace(FPrioritizedRepList::FItem(AccumulatedPriority, Actor, &GlobalData, &ConnectionData))
1678   Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(NET_ReplicateActors_PrioritizeForConnection_Sort)
1679   Обновляет NumPrioritizedActorsOnConnection операцией += с SortingArray->Num()
1680   Вызывает SortingArray->Sort()
1685   Вызывает QUICK_SCOPE_CYCLE_COUNTER(NET_ReplicateActors_ReplicateActorsForConnection)
1686   Вызывает ReplicateActorsForConnection(NetConnection, ConnectionActorInfoMap, ConnectionManager, FrameNum)
1691   Вызывает ConnectionManager->OnPostReplicatePrioritizeLists.Broadcast(ConnectionManager, &PrioritizedReplicationList)
1693   Если (bDoCulledOnConnectionCount)
1695     Вызывает UE_LOGF(LogReplicationGraph, Display, "Dormant Culled classes: %ls", *DormancyClassAccumulator.BuildString())
1696     Вызывает UE_LOGF(LogReplicationGraph, Display, "Dist Culled classes: %ls", *DistanceClassAccumulator.BuildString())
1697     Вызывает UE_LOGF(LogReplicationGraph, Display, "Saturated Connections: %d", GNumSaturatedConnections)
1698     Вызывает UE_LOGF(LogReplicationGraph, Display, "")
1700     Вызывает UE_LOGF(LogReplicationGraph, Display, "Gathered Actors: %d, PrioritizedActors: %d", NumGatheredActorsOnConnection, NumPrioritizedActorsOnConnection)
1701     Вызывает UE_LOGF(LogReplicationGraph, Display, "Connection Loaded Streaming Levels: %d", NetConnection->ClientVisibleLevelNames.Num())
```

<a id="sym-721276"></a>

## UReplicationGraph::ReplicateActorsForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1706 · function

```
void UReplicationGraph::ReplicateActorsForConnection(UNetConnection * NetConnection,FPerConnectionActorInfoMap & ConnectionActorInfoMap,UNetReplicationGraphConnection * ConnectionManager,const uint32 FrameNum)
```

AST · строки 1706–1743

```
1708 Ветка препроцессора — #if WITH_SERVER_CODE
1709   Вызывает QUICK_SCOPE_CYCLE_COUNTER(NET_ReplicateActors_ReplicateActorsForConnection)
1711   Цикл — for (int32 ActorIdx = 0; ActorIdx < PrioritizedReplicationList.Items.Num(); ++ActorIdx)
1713     Объявляет — const FPrioritizedRepList::FItem& RepItem = PrioritizedReplicationList.Items[ActorIdx];
1715     Объявляет — AActor* Actor = RepItem.Actor;
1716     Объявляет — FConnectionReplicationActorInfo& ActorInfo = *RepItem.ConnectionData;
1719     Если (ActorInfo.LastRepFrameNum == FrameNum)
1721       Вызывает INC_DWORD_STAT_BY(STAT_NetRepActorListDupes, 1)
1722       Переходит к следующей итерации — continue;
1725     Объявляет — FGlobalActorReplicationInfo& GlobalActorInfo = *RepItem.GlobalData;
1727     Объявляет — int64 BitsWritten = ReplicateSingleActor(Actor, ActorInfo, GlobalActorInfo, ConnectionActorInfoMap, *ConnectionManager, FrameNum);
1733     Если (IsConnectionReady(NetConnection) == false)
1736       Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(NET_ReplicateActors_PartialStarvedActorList)
1737       Вызывает HandleStarvedActorList(*ConnectionManager, PrioritizedReplicationList, ActorIdx + 1, ConnectionActorInfoMap, FrameNum)
1738       Вызывает NotifyConnectionSaturated(*ConnectionManager)
1739       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-721277"></a>

## FScopedQueuedBits::FScopedQueuedBits

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1747 · function

```
FScopedQueuedBits::FScopedQueuedBits(int32 & InQueuedBits,int32 & InTotalBits)
```

AST · строки 1747–1747

```
1747 Инициализирует — : QueuedBits(InQueuedBits), TotalBits(InTotalBits)
1747 Пустое тело функции.
```

<a id="sym-721278"></a>

## FScopedQueuedBits::~FScopedQueuedBits

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1748 · function

```
FScopedQueuedBits::~FScopedQueuedBits()
```

AST · строки 1748–1748

```
1748 Обновляет QueuedBits операцией -= с TotalBits
```

<a id="sym-721279"></a>

## FScopedFastPathTracker::FScopedFastPathTracker

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1757 · function

```
FScopedFastPathTracker::FScopedFastPathTracker(UClass * InActorClass,FReplicationGraphCSVTracker & InTracker,int32 & InBitsWritten)
```

Границы Ctags · строки 1757–1774

```
1763 Ветка препроцессора — #if CSV_PROFILER_STATS
1764   Ветка препроцессора — #if STATS
1765     Записывает в bEnabled значение true
1766     Ветка препроцессора — #else
1767       Записывает в bEnabled значение FCsvProfiler::Get()->IsCapturing()
1769   Если (bEnabled)
1771     Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-721280"></a>

## FScopedFastPathTracker::~FScopedFastPathTracker

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1777 · function

```
FScopedFastPathTracker::~FScopedFastPathTracker()
```

AST · строки 1777–1784

```
1779 Если (bEnabled)
1781   Объявляет — const double FinalTime = FPlatformTime::Seconds() - StartTime;
1782   Вызывает Tracker.PostFastPathReplication(ActorClass, FinalTime, BitsWritten)
```

<a id="sym-721281"></a>

## UReplicationGraph::ReplicateActorListsForConnections_FastShared

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1794 · function

```
void UReplicationGraph::ReplicateActorListsForConnections_FastShared(UNetReplicationGraphConnection * ConnectionManager,FGatheredReplicationActorLists & GatheredReplicationListsForConnection,FNetViewerArray & Viewers)
```

AST · строки 1794–1908

```
1796 Ветка препроцессора — #if WITH_SERVER_CODE
1797   Если (CVar_RepGraph_EnableFastSharedPath == false)
1799     Завершает вызов без значения
1802   Если (GatheredReplicationListsForConnection.ContainsLists(EActorRepListTypeFlags::FastShared) == false)
1804     Завершает вызов без значения
1807   Объявляет — FPerConnectionActorInfoMap& ConnectionActorInfoMap = ConnectionManager->ActorInfoMap;
1808   Объявляет — UNetConnection* const NetConnection = ConnectionManager->NetConnection;
1809   Объявляет — const uint32 FrameNum = ReplicationGraphFrame;
1810   Объявляет — const float FastSharedDistanceRequirementPct = FastSharedPathConstants.DistanceRequirementPct;
1811   Объявляет — const int64 MaxBits = FastSharedPathConstants.MaxBitsPerFrame;
1812   Объявляет — const int32 StartIdx = FrameNum * FastSharedPathConstants.ListSkipPerFrame;
1814   Объявляет — int32 TotalBitsWritten = 0;
1818   Объявляет — FScopedQueuedBits ScopedQueuedBits(NetConnection->QueuedBits, TotalBitsWritten);
1820   Объявляет — const TArrayView<const FActorRepListType> Actors = GatheredReplicationListsForConnection.ViewActors(EActorRepListTypeFlags::FastShared);
1821   Цикл — for (int32 i = 0; i < Actors.Num(); ++i)
1824     Объявляет — AActor* Actor = Actors[(StartIdx + i) % Actors.Num()];
1826     Объявляет — int32 BitsWritten = 0;
1828     Если (RepGraphConditionalActorBreakpoint(Actor, NetConnection))
1830       Вызывает UE_LOGF(LogReplicationGraph, Display, "UReplicationGraph FastShared Path Replication: %ls", *Actor->GetName())
1833     Объявляет — FConnectionReplicationActorInfo& ConnectionData = ConnectionActorInfoMap.FindOrAdd(Actor);
1836     Если (UNLIKELY(ConnectionData.LastRepFrameNum == FrameNum))
1838       Переходит к следующей итерации — continue;
1841     Если (UNLIKELY(ConnectionData.bTearOff))
1843       Переходит к следующей итерации — continue;
1847     Объявляет — UActorChannel* ActorChannel = ConnectionData.Channel;
1848     Если (ActorChannel == nullptr || ActorChannel->Closing)
1850       Переходит к следующей итерации — continue;
1853     Объявляет — FGlobalActorReplicationInfo& GlobalActorInfo = GlobalActorReplicationInfoMap.Get(Actor);
1854     Если (GlobalActorInfo.Settings.FastSharedReplicationFunc == nullptr)
1858       Переходит к следующей итерации — continue;
1862     Объявляет — bool bNoViewRelevency = true;
1863     Перебор — for (const FNetViewer& CurView : Viewers)
1865       Объявляет — const FVector& ConnectionViewLocation = CurView.ViewLocation;
1866       Объявляет — const FVector& ConnectionViewDir = CurView.ViewDir;
1869       Объявляет — const FVector DirToActor = GlobalActorInfo.WorldLocation - ConnectionViewLocation;
1870       Если (!(FVector::DotProduct(DirToActor, ConnectionViewDir) < 0.f))
1872         Записывает в bNoViewRelevency значение false
1873         Выходит из ближайшего цикла или switch — break;
1877       Объявляет — const FVector::FReal DistSq = DirToActor.SizeSquared();
1878       Если (!(DistSq > (ConnectionData.GetCullDistanceSquared() * FastSharedDistanceRequirementPct)))
1880         Записывает в bNoViewRelevency значение false
1881         Выходит из ближайшего цикла или switch — break;
1886     Если (bNoViewRelevency)
1888       Переходит к следующей итерации — continue;
1891     Записывает в BitsWritten значение (int32)ReplicateSingleActor_FastShared(Actor, ConnectionData, GlobalActorInfo, *ConnectionManager, FrameNum)
1892     Обновляет TotalBitsWritten операцией += с BitsWritten
1894     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1895       Объявляет — static bool SkipCheck = false;
1896       Если (SkipCheck)
1898         Переходит к следующей итерации — continue;
1901     Если (TotalBitsWritten > MaxBits)
1903       Вызывает NotifyConnectionFastPathSaturated()
1904       Завершает вызов без значения
```

<a id="sym-721282"></a>

## UReplicationGraph::ReplicateSingleActor_FastShared

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 1912 · function

```
int64 UReplicationGraph::ReplicateSingleActor_FastShared(AActor * Actor,FConnectionReplicationActorInfo & ConnectionData,FGlobalActorReplicationInfo & GlobalActorInfo,UNetReplicationGraphConnection & ConnectionManager,const uint32 FrameNum)
```

AST с фрагментами · строки 1912–2042

```
1914 Ветка препроцессора — #if WITH_SERVER_CODE
1915   Объявляет — UNetConnection* NetConnection = ConnectionManager.NetConnection;
1920   Операция — ON_SCOPE_EXIT { ConnectionData.FastPath_LastRepFrameNum = FrameNum
1923   Записывает в ConnectionData.FastPath_NextReplicationFrameNum значение FrameNum + ConnectionData.FastPath_ReplicationPeriodFrame
1924   Фрагмент с неоднозначным синтаксисом — }
1924   Операция — ;
1926   Объявляет — TOptional<FScopedActorRoleSwap> SwapGuard;
1927   Если (GlobalActorInfo.bSwapRolesOnReplicate)
1929     Записывает в SwapGuard значение FScopedActorRoleSwap(Actor)
1933   Если (NetConnection->IsReplay() || CVar_RepGraph_FastShared_ForceFull > 0)
1935     Возвращает ReplicateSingleActor(Actor, ConnectionData, GlobalActorInfo, ConnectionManager.ActorInfoMap, ConnectionManager, FrameNum)
1938   Объявляет — int32 BitsWritten = 0;
1939   Объявляет — FScopedFastPathTracker ScopedTracker(Actor->GetClass(), CSVTracker, BitsWritten);
1941   Объявляет — UActorChannel* ActorChannel = ConnectionData.Channel;
1944   Если (ActorChannel == nullptr || ActorChannel->Closing)
1946     Возвращает 0
1949   Операция — FrameReplicationStats.NumReplicatedFastPathActors++
1952   Если (GlobalActorInfo.FastSharedReplicationInfo.IsValid() == false)
1954     Записывает в GlobalActorInfo.FastSharedReplicationInfo значение MakeUnique<FFastSharedReplicationInfo>()
1956   Объявляет — FOutBunch& OutBunch = GlobalActorInfo.FastSharedReplicationInfo->Bunch;
1959   Если (GlobalActorInfo.FastSharedReplicationInfo->LastAttemptBuildFrameNum < FrameNum)
1961     Записывает в GlobalActorInfo.FastSharedReplicationInfo->LastAttemptBuildFrameNum значение FrameNum
1963     Если (GlobalActorInfo.Settings.FastSharedReplicationFunc == nullptr)
1965       Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
1966         Объявляет — static TSet<FObjectKey> WarnedClasses;
1967         Если (WarnedClasses.Contains(FObjectKey(Actor->GetClass())) == false)
1969           Вызывает WarnedClasses.Add(FObjectKey(Actor->GetClass()))
1970           Вызывает UE_LOGF(LogReplicationGraph, Warning, "::ReplicateSingleActor_FastShared called on %ls (%ls) when it doesn't have a FastSharedReplicationFunc defined, skipping actor. This is ineffecient.", *GetPathNameSafe(Actor), *Actor->GetClass()->GetName())
1973       Возвращает 0
1977     Записывает в FastSharedReplicationBunch значение &OutBunch
1978     Записывает в FastSharedReplicationChannel значение ActorChannel
1979     Записывает в FastSharedReplicationFuncName значение GlobalActorInfo.Settings.FastSharedReplicationFuncName
1982     Если (GlobalActorInfo.Settings.FastSharedReplicationFunc(Actor) == false)
1985       Записывает в FastSharedReplicationBunch значение nullptr
1986       Записывает в FastSharedReplicationChannel значение nullptr
1987       Записывает в FastSharedReplicationFuncName значение NAME_None
1988       Возвращает 0
1992     Если (FastSharedReplicationBunch == nullptr)
1995       Записывает в GlobalActorInfo.FastSharedReplicationInfo->LastBunchBuildFrameNum значение FrameNum
1997     Иначе
2000       Записывает в FastSharedReplicationBunch значение nullptr
2001       Записывает в FastSharedReplicationChannel значение nullptr
2002       Записывает в FastSharedReplicationFuncName значение NAME_None
2006   Если (ConnectionData.FastPath_LastRepFrameNum >= GlobalActorInfo.FastSharedReplicationInfo->LastBunchBuildFrameNum)
2009     Возвращает 0
2012   Если (OutBunch.GetNumBits() <= 0)
2015     Возвращает 0
2019   Записывает в OutBunch.ChName значение ActorChannel->ChName
2020   Записывает в OutBunch.ChIndex значение ActorChannel->ChIndex
2021   Записывает в OutBunch.Channel значение ActorChannel
2022   Записывает в OutBunch.Next значение nullptr
2026   Вызывает FGuardValue_Bitfield(ActorChannel->bHoldQueuedExportBunchesAndGUIDs, true)
2028   Вызывает ActorChannel->SendBunch(&OutBunch, false)
2031   Вызывает ensureAlwaysMsgf(OutBunch.bHasMustBeMappedGUIDs == 0, TEXT("FastShared bHasMustBeMappedGUIDs! %s"), *Actor->GetPathName())
2034   Записывает в OutBunch.bPartial значение 0
2035   Записывает в OutBunch.bPartialInitial значение 0
2036   Записывает в OutBunch.bPartialFinal значение 0
2038   Возвращает OutBunch.GetNumBits()
2039   Ветка препроцессора — #else
2040     Возвращает 0
```

<a id="sym-721283"></a>

## UReplicationGraph::ReplicateSingleActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2044 · function

```
int64 UReplicationGraph::ReplicateSingleActor(const FActorRepListType & Actor,FConnectionReplicationActorInfo & ActorInfo,FGlobalActorReplicationInfo & GlobalActorInfo,FPerConnectionActorInfoMap & ConnectionActorInfoMap,UNetReplicationGraphConnection & ConnectionManager,const uint32 FrameNum)
```

AST · строки 2044–2252

```
2046 Ветка препроцессора — #if WITH_SERVER_CODE
2047   Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(NET_ReplicateActors_ReplicateSingleActor)
2052   Если (!ensureMsgf(Actor, TEXT("Null Actor! Channel = %s"), *DescribeSafe(ActorInfo.Channel)))
2054     Возвращает 0
2057   Объявляет — UNetConnection* NetConnection = ConnectionManager.NetConnection;
2059   Если (RepGraphConditionalActorBreakpoint(Actor, NetConnection))
2061     Вызывает UE_LOGF(LogReplicationGraph, Display, "UReplicationGraph::ReplicateSingleActor: %ls. NetConnection: %ls", *Actor->GetName(), *NetConnection->Describe())
2064   Если (!ensureMsgf(IsActorValidForReplication_LogMoreInfo(Actor), TEXT("Actor not valid for replication")))
2066     Возвращает 0
2069   Объявляет — FReplicationGraphCSVTracker::EActorFlags CSVFlags = FReplicationGraphCSVTracker::EActorFlags::None;
2071   Если (LIKELY(ActorInfo.Channel))
2073     Если (UNLIKELY(ActorInfo.Channel->Closing))
2076       Возвращает 0
2078     Иначе
2078       Если (!ensureMsgf(ActorInfo.Channel->Actor == Actor, TEXT("Mismatched channel actors! Channel = %s, Replicating Actor = %s"), *ActorInfo.Channel->Describe(), *Actor->GetFullName()))
2080         Возвращает 0
2087     Ветка препроцессора — #if REPGRAPH_CSV_TRACKER
2088       Если (ActorInfo.Channel->LastUpdateTime == NetDriver->GetElapsedTime())
2090         Обновляет CSVFlags операцией |= с FReplicationGraphCSVTracker::EActorFlags::AlreadyReplicatedThisFrame
2095   Операция — FrameReplicationStats.NumReplicatedActors++
2097   Записывает в ActorInfo.LastRepFrameNum значение FrameNum
2098   Записывает в ActorInfo.NextReplicationFrameNum значение FrameNum + ActorInfo.ReplicationPeriodFrame
2100   Объявляет — UClass* const ActorClass = Actor->GetClass();
2103   Если (GlobalActorInfo.LastPreReplicationFrame != FrameNum)
2105     Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(NET_ReplicateActors_CallPreReplication)
2106     Записывает в GlobalActorInfo.LastPreReplicationFrame значение FrameNum
2108     Вызывает Actor->CallPreReplication(NetDriver)
2111   Объявляет — TOptional<FScopedActorRoleSwap> SwapGuard;
2112   Если (GlobalActorInfo.bSwapRolesOnReplicate)
2114     Записывает в SwapGuard значение FScopedActorRoleSwap(Actor)
2117   Объявляет — const bool bWantsToGoDormant = GlobalActorInfo.bWantsToBeDormant;
2119   Объявляет — bool bOpenActorChannel = (ActorInfo.Channel == nullptr);
2121   Если (bOpenActorChannel)
2124     Вызывает INC_DWORD_STAT_BY( STAT_NetActorChannelsOpened, 1 )
2125     Записывает в ActorInfo.Channel значение (UActorChannel*)NetConnection->CreateChannelByName( NAME_Actor, EChannelCreateFlags::OpenedLocally )
2126     Если ( !ActorInfo.Channel )
2128       Возвращает 0
2131     Вызывает CSVTracker.PostActorChannelCreated(ActorClass)
2137     Вызывает ActorInfo.Channel->SetChannelActor(Actor, ESetChannelActorFlags::None)
2140   Если (UNLIKELY(bWantsToGoDormant))
2142     Вызывает ActorInfo.Channel->StartBecomingDormant()
2145   Объявляет — int64 BitsWritten = 0;
2146   Объявляет — const double StartingReplicateActorTimeSeconds = GReplicateActorTimeSeconds;
2148   Если (UNLIKELY(ActorInfo.bTearOff))
2151     Записывает в BitsWritten значение ActorInfo.Channel->ReplicateActor()
2152     Обновляет BitsWritten операцией += с ActorInfo.Channel->Close(EChannelCloseReason::TearOff)
2154   Иначе
2157     Записывает в BitsWritten значение ActorInfo.Channel->ReplicateActor()
2160   Объявляет — const double DeltaReplicateActorTimeSeconds = GReplicateActorTimeSeconds - StartingReplicateActorTimeSeconds;
2161   Объявляет — const bool bWasDataSent = BitsWritten > 0;
2163   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2164     Если (bTrackClassReplication)
2166       Если (bWasDataSent)
2168         Вызывает ChangeClassAccumulator.Increment(ActorClass)
2170       Иначе
2172         Вызывает NoChangeClassAccumulator.Increment(ActorClass)
2177   Если (bWasDataSent == false)
2179     Операция — FrameReplicationStats.NumReplicatedCleanActors++
2182   Объявляет — const bool bIsTrafficActorDiscovery = ActorDiscoveryMaxBitsPerFrame > 0 && (ActorInfo.Channel && ActorInfo.Channel->SpawnAcked == false);
2183   Объявляет — const bool bIsActorDiscoveryBudgetFull = bIsTrafficActorDiscovery && (ConnectionManager.QueuedBitsForActorDiscovery >= ActorDiscoveryMaxBitsPerFrame);
2185   Если (bIsTrafficActorDiscovery && !bIsActorDiscoveryBudgetFull)
2187     Обновляет CSVFlags операцией |= с FReplicationGraphCSVTracker::EActorFlags::IsInDiscovery
2190   Вызывает CSVTracker.PostReplicateActor(ActorClass, DeltaReplicateActorTimeSeconds, BitsWritten, CSVFlags)
2195   Объявляет — FGatheredReplicationActorLists ListGatherer;
2196   Вызывает GlobalActorInfo.GatherDependentActorLists(ConnectionManager, ListGatherer)
2198   Если (ListGatherer.NumLists() > 0)
2200     Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(NET_ReplicateActors_DependentActors)
2202     Объявляет — const int32 CloseFrameNum = ActorInfo.ActorChannelCloseFrameNum;
2204     Объявляет — const TArrayView<const FActorRepListType> DependentActors = ListGatherer.ViewActors(EActorRepListTypeFlags::Default);
2206     Перебор — for (AActor* DependentActor : DependentActors)
2208       Вызывает repCheck(DependentActor)
2210       Объявляет — FConnectionReplicationActorInfo& DependentActorConnectionInfo = ConnectionActorInfoMap.FindOrAdd(DependentActor);
2211       Объявляет — FGlobalActorReplicationInfo& DependentActorGlobalData = GlobalActorReplicationInfoMap.Get(DependentActor);
2213       Вызывает UpdateActorChannelCloseFrameNum(DependentActor, DependentActorConnectionInfo, DependentActorGlobalData, FrameNum, NetConnection)
2216       Записывает в DependentActorConnectionInfo.ActorChannelCloseFrameNum значение FMath::Max<uint32>(CloseFrameNum, DependentActorConnectionInfo.ActorChannelCloseFrameNum)
2218       Если (!ReadyForNextReplication(DependentActorConnectionInfo, DependentActorGlobalData, FrameNum))
2220         Переходит к следующей итерации — continue;
2223       Если (!ensureMsgf(IsActorValidForReplication(DependentActor), TEXT("DependentActor %s (Owner: %s) not valid for replication (BeingDestroyed:%d) (IsValid:%d) (Unreachable:%d) (TearOff:%d)! Channel = %s"), *DependentActor->GetFullName(), *Actor->GetFullName(), DependentActor->IsActorBeingDestroyed(), IsValid(DependentActor), DependentActor->IsUnreachable(), DependentActor->GetTearOff(), *DescribeSafe(DependentActorConnectionInfo.Channel)))
2228         Переходит к следующей итерации — continue;
2232       Обновляет BitsWritten операцией += с ReplicateSingleActor(DependentActor, DependentActorConnectionInfo, DependentActorGlobalData, ConnectionActorInfoMap, ConnectionManager, FrameNum)
2237   Если (bIsTrafficActorDiscovery && !bIsActorDiscoveryBudgetFull)
2239     Объявляет — const int32 DiscoveryBits = IntCastChecked<int32>(BitsWritten);
2241     Обновляет ConnectionManager.QueuedBitsForActorDiscovery операцией += с DiscoveryBits
2244     Обновляет NetConnection->QueuedBits операцией -= с DiscoveryBits
2245     Записывает в BitsWritten значение 0
2248   Возвращает BitsWritten
2249   Ветка препроцессора — #else
2250     Возвращает 0
```

<a id="sym-721284"></a>

## UReplicationGraph::HandleStarvedActorList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2254 · function

```
void UReplicationGraph::HandleStarvedActorList(const UNetReplicationGraphConnection & RepGraphConnection,const FPrioritizedRepList & List,int32 StartIdx,FPerConnectionActorInfoMap & ConnectionActorInfoMap,uint32 FrameNum)
```

AST · строки 2254–2276

```
2256 Объявляет — FGatheredReplicationActorLists DependentListContainer;
2258 Цикл — for (int32 ActorIdx=StartIdx; ActorIdx < List.Items.Num(); ++ActorIdx)
2260   Объявляет — const FPrioritizedRepList::FItem& RepItem = List.Items[ActorIdx];
2261   Объявляет — const uint32 CloseFrameNum = RepItem.ConnectionData->ActorChannelCloseFrameNum;
2264   Объявляет — FGlobalActorReplicationInfo& GlobalActorInfo = GlobalActorReplicationInfoMap.Get(RepItem.Actor);
2267   Вызывает GlobalActorInfo.GatherDependentActorLists(RepGraphConnection, DependentListContainer)
2268   Объявляет — const TArrayView<const FActorRepListType> DependentActors = DependentListContainer.ViewActors(EActorRepListTypeFlags::Default);
2269   Перебор — for (AActor* DependentActor : DependentActors)
2271     Объявляет — FConnectionReplicationActorInfo& DependentActorConnectionInfo = ConnectionActorInfoMap.FindOrAdd(DependentActor);
2272     Записывает в DependentActorConnectionInfo.ActorChannelCloseFrameNum значение FMath::Max<uint32>(CloseFrameNum, DependentActorConnectionInfo.ActorChannelCloseFrameNum)
2274   Вызывает DependentListContainer.Reset()
```

<a id="sym-721285"></a>

## UReplicationGraph::UpdateActorChannelCloseFrameNum

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2278 · function

```
void UReplicationGraph::UpdateActorChannelCloseFrameNum(AActor * Actor,FConnectionReplicationActorInfo & ConnectionData,const FGlobalActorReplicationInfo & GlobalData,const uint32 FrameNum,UNetConnection * NetConnection) const
```

AST · строки 2278–2291

```
2280 Если (RepGraphConditionalActorBreakpoint(Actor, NetConnection))
2282   Вызывает UE_LOGF(LogReplicationGraph, Display, "UReplicationGraph::UpdateActorChannelCloseFrameNum: %ls. Channel: %ls FrameNum: %d ActorChannelFrameTimeout: %d.", *Actor->GetName(), *(ConnectionData.Channel ? ConnectionData.Channel->Describe() : FString(TEXT("None"))), FrameNum, GlobalData.Settings.ActorChannelFrameTimeout)
2286 Если (GlobalData.Settings.ActorChannelFrameTimeout > 0)
2288   Объявляет — const uint32 NewCloseFrameNum = FrameNum + ConnectionData.ReplicationPeriodFrame + GlobalData.Settings.ActorChannelFrameTimeout + GlobalActorChannelFrameNumTimeout;
2289   Записывает в ConnectionData.ActorChannelCloseFrameNum значение FMath::Max<uint32>(ConnectionData.ActorChannelCloseFrameNum, NewCloseFrameNum)
```

<a id="sym-721286"></a>

## UReplicationGraph::ProcessRemoteFunction

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2293 · function

```
bool UReplicationGraph::ProcessRemoteFunction(class AActor * Actor,UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack,class UObject * SubObject)
```

AST · строки 2293–2629

```
2295 Ветка препроцессора — #if WITH_SERVER_CODE
2300   Если (RepGraphConditionalActorBreakpoint(Actor, nullptr))
2302     Вызывает UE_LOGF(LogReplicationGraph, Display, "UReplicationGraph::ProcessRemoteFunction: %ls. Function: %ls.", *GetNameSafe(Actor), *GetNameSafe(Function))
2305   Если (IsActorValidForReplication(Actor) == false || Actor->IsActorBeingDestroyed())
2307     Вызывает UE_LOGF(LogReplicationGraph, Display, "UReplicationGraph::ProcessRemoteFunction: Actor %ls destroyed or not ready! Function: %ls.", *GetNameSafe(Actor), *GetNameSafe(Function))
2308     Возвращает true
2312   Цикл с условием — while( Function->GetSuperFunction() )
2314     Записывает в Function значение Function->GetSuperFunction()
2318   Объявляет — UObject* TargetObj = SubObject ? SubObject : Actor;
2321   Объявляет — const FClassNetCache* ClassCache = NetDriver->NetCache->GetClassNetCache( TargetObj->GetClass() );
2322   Если (!ClassCache)
2324     Вызывает UE_LOGF(LogReplicationGraph, Warning, "ClassNetCache empty, not calling %ls::%ls", *Actor->GetName(), *Function->GetName())
2325     Возвращает true
2328   Объявляет — const FFieldNetCache* FieldCache = ClassCache->GetFromField( Function );
2329   Если ( !FieldCache )
2331     Вызывает UE_LOGF(LogReplicationGraph, Warning, "FieldCache empty, not calling %ls::%ls", *Actor->GetName(), *Function->GetName())
2332     Возвращает true
2339   Если (FastSharedReplicationBunch && (FastSharedReplicationFuncName == Function->GetFName()))
2343     Если (ensureMsgf(FastSharedReplicationChannel, TEXT("FastSharedReplicationPath set but FastSharedReplicationChannel is not! %s"), *Actor->GetPathName()))
2346       Вызывает FastSharedReplicationBunch->Reset()
2347       Вызывает FastSharedReplicationBunch->NetTokensPendingExport.Reset()
2350       Объявляет — FNetBitWriter TempWriter(nullptr, 0);
2352       Ветка препроцессора — #if UE_NET_TRACE_ENABLED
2354         Объявляет — FNetTraceCollector* Collector = GetTraceCollector(*FastSharedReplicationBunch);
2355         Если (Collector)
2357           Вызывает Collector->Reset()
2359         Иначе
2361           Записывает в Collector значение UE_NET_TRACE_CREATE_COLLECTOR(ENetTraceVerbosity::Trace)
2362           Вызывает SetTraceCollector(*FastSharedReplicationBunch, Collector)
2366         Вызывает SetTraceCollector(TempWriter, Collector)
2370       Объявляет — UE::Net::FNetTokenExportScope NetTokenExportScope(TempWriter, NetDriver->GetNetTokenStore(), FastSharedReplicationBunch->NetTokensPendingExport, "SendPropertiesForRPC");
2372       Объявляет — TSharedPtr<FRepLayout> RepLayout = NetDriver->GetFunctionRepLayout( Function );
2373       Вызывает RepLayout->SendPropertiesForRPC(Function, FastSharedReplicationChannel, TempWriter, Parameters)
2375       Объявляет — FNetBitWriter TempBlockWriter(nullptr, 0);
2377       Ветка препроцессора — #if UE_NET_TRACE_ENABLED
2380         Вызывает SetTraceCollector(TempBlockWriter, Collector ? UE_NET_TRACE_CREATE_COLLECTOR(ENetTraceVerbosity::Trace) : nullptr)
2383       Вызывает FastSharedReplicationChannel->WriteFieldHeaderAndPayload( TempBlockWriter, ClassCache, FieldCache, nullptr, TempWriter, true )
2385       Ветка препроцессора — #if UE_NET_TRACE_ENABLED
2387         Если (Collector)
2389           Вызывает Collector->Reset()
2391         Вызывает UE_NET_TRACE_OBJECT_SCOPE(FastSharedReplicationChannel->ActorNetGUID, *FastSharedReplicationBunch, Collector, ENetTraceVerbosity::Trace)
2393       Вызывает FastSharedReplicationChannel->WriteContentBlockPayload( TargetObj, *FastSharedReplicationBunch, false, TempBlockWriter )
2396       Вызывает UE_NET_TRACE_DESTROY_COLLECTOR(GetTraceCollector(TempBlockWriter))
2398       Записывает в FastSharedReplicationBunch значение nullptr
2399       Записывает в FastSharedReplicationChannel значение nullptr
2400       Записывает в FastSharedReplicationFuncName значение NAME_None
2402     Возвращает true
2410   Если ((Function->FunctionFlags & FUNC_NetMulticast))
2412     Объявляет — TSharedPtr<FRepLayout> RepLayout = NetDriver->GetFunctionRepLayout( Function );
2414     Объявляет — TOptional<FVector> ActorLocation;
2416     Объявляет — UNetDriver::ERemoteFunctionSendPolicy SendPolicy = UNetDriver::ERemoteFunctionSendPolicy::Default;
2417     Если (CVar_RepGraph_EnableRPCSendPolicy > 0)
2419       Если (FRPCSendPolicyInfo* FuncSendPolicy = RPCSendPolicyMap.Find(FObjectKey(Function)))
2421         Если (FuncSendPolicy->bSendImmediately)
2423           Записывает в SendPolicy значение UNetDriver::ERemoteFunctionSendPolicy::ForceSend
2428     Вызывает RepLayout->BuildSharedSerializationForRPC(Parameters, NetDriver->GetNetTokenStore())
2429     Объявляет — FGlobalActorReplicationInfo& GlobalInfo = GlobalActorReplicationInfoMap.Get(Actor);
2431     Объявляет — bool ForceFlushNetDormancy = false;
2434     Объявляет — FNewReplicatedActorInfo NewActorInfo(Actor);
2435     Объявляет — const FName ActorStreamingLevelName = NewActorInfo.StreamingLevelName;
2436     Объявляет — EProcessRemoteFunctionFlags RemoteFunctionFlags = EProcessRemoteFunctionFlags::None;
2438     Перебор — for (UNetReplicationGraphConnection* Manager : Connections)
2440       Объявляет — FConnectionReplicationActorInfo& ConnectionActorInfo = Manager->ActorInfoMap.FindOrAdd(Actor);
2441       Объявляет — UNetConnection* NetConnection = Manager->NetConnection;
2443       Если (NetConnection->IsClosingOrClosed())
2445         Возвращает true
2449       Если (NetConnection->ViewTarget == nullptr)
2451         Переходит к следующей итерации — continue;
2455       Если (ActorStreamingLevelName != NAME_None && NetConnection->ClientVisibleLevelNames.Contains(ActorStreamingLevelName) == false)
2457         Переходит к следующей итерации — continue;
2461       Если (ConnectionActorInfo.Channel && ConnectionActorInfo.Channel->Closing)
2463         Переходит к следующей итерации — continue;
2467       Если (ConnectionActorInfo.Channel == nullptr && (RPC_Multicast_OpenChannelForClass.GetChecked(Actor->GetClass()) == true))
2476         Объявляет — bool bShouldOpenChannel = true;
2477         Если (ConnectionActorInfo.GetCullDistanceSquared() > 0.f)
2479           Записывает в bShouldOpenChannel значение false
2480           Если (ActorLocation.IsSet() == false)
2482             Записывает в ActorLocation значение Actor->GetActorLocation()
2485           Объявляет — FNetViewerArray ViewsToConsider;
2486           Вызывает ViewsToConsider.Emplace(NetConnection, 0.f)
2488           Цикл — for (int32 ChildIdx = 0; ChildIdx < NetConnection->Children.Num(); ++ChildIdx)
2490             Если (NetConnection->Children[ChildIdx]->ViewTarget != nullptr)
2492               Вызывает ViewsToConsider.Emplace(NetConnection->Children[ChildIdx], 0.f)
2498           Перебор — for (const FNetViewer& Viewer : ViewsToConsider)
2500             Объявляет — const FVector::FReal DistSq = (ActorLocation.GetValue() - Viewer.ViewLocation).SizeSquared();
2501             Если (DistSq <= ConnectionActorInfo.GetCullDistanceSquared())
2503               Записывает в bShouldOpenChannel значение true
2504               Выходит из ближайшего цикла или switch — break;
2509         Если (bShouldOpenChannel)
2511           Ветка препроцессора — #if !UE_BUILD_SHIPPING
2512             Если (Actor->bOnlyRelevantToOwner && (!Actor->GetNetOwner() || (Actor->GetNetOwner() != NetConnection->PlayerController)))
2514               Вызывает UE_LOGF(LogReplicationGraph, Warning, "Multicast RPC opening channel for bOnlyRelevantToOwner actor, check RPC_Multicast_OpenChannelForClass: Actor: %ls Target: %ls Function: %ls", *GetNameSafe(Actor), *GetNameSafe(TargetObj), *GetNameSafe(Function))
2515               Вызывает ensureMsgf(Cast<APlayerController>(Actor) == nullptr, TEXT("MulticastRPC %s will open a channel for %s to a non-owner. This will break the PlayerController replication."), *Function->GetName(), *GetNameSafe(Actor))
2520           Записывает в ConnectionActorInfo.Channel значение (UActorChannel*)NetConnection->CreateChannelByName(NAME_Actor, EChannelCreateFlags::OpenedLocally)
2522           Если (ConnectionActorInfo.Channel)
2524             Вызывает ConnectionActorInfo.Channel->SetChannelActor(Actor, ESetChannelActorFlags::None)
2527             Вызывает UpdateActorChannelCloseFrameNum(Actor, ConnectionActorInfo, GlobalInfo, ReplicationGraphFrame+1 /** Plus one to error on safe side. RepFrame num will be incremented in the next tick */, NetConnection )
2530             Обновляет ForceFlushNetDormancy операцией |= с ConnectionActorInfo.bDormantOnConnection
2536       Если (ConnectionActorInfo.Channel)
2538         Вызывает NetDriver->ProcessRemoteFunctionForChannel(ConnectionActorInfo.Channel, ClassCache, FieldCache, TargetObj, NetConnection, Function, Parameters, OutParms, Stack, true, SendPolicy, RemoteFunctionFlags)
2540         Если (SendPolicy == UNetDriver::ERemoteFunctionSendPolicy::ForceSend)
2543           Вызывает ConnectionsNeedingsPostTickDispatchFlush.AddUnique(NetConnection)
2549     Вызывает RepLayout->ClearSharedSerializationForRPC()
2551     Если (ForceFlushNetDormancy)
2553       Вызывает Actor->FlushNetDormancy()
2555     Возвращает true
2562   Объявляет — UNetConnection* Connection = Actor->GetNetConnection();
2563   Если (Connection)
2565     Объявляет — const bool bIsReliable = EnumHasAnyFlags(Function->FunctionFlags, FUNC_NetReliable);
2568     Если (!(bIsReliable || IsConnectionReady(Connection)))
2570       Возвращает true
2574     Если (Connection->GetUChildConnection())
2576       Записывает в Connection значение ((UChildConnection*)Connection)->Parent
2579     Если (Connection->IsClosingOrClosed())
2581       Возвращает true
2584     Объявляет — UActorChannel* Ch = Connection->FindActorChannelRef(Actor);
2585     Если (Ch == nullptr)
2587       Если (Actor->IsPendingKillPending() || !NetDriver->IsLevelInitializedForActor(Actor, Connection))
2590         Возвращает true
2593       Записывает в Ch значение (UActorChannel *)Connection->CreateChannelByName( NAME_Actor, EChannelCreateFlags::OpenedLocally )
2594       Если (!Ch)
2596         Если (!(Function->FunctionFlags & FUNC_NetReliable))
2599           Возвращает true
2601         Иначе
2604           Вызывает Connection->Close(ENetCloseResult::ReplicationChannelCountMaxedOut)
2605           Возвращает true
2609       Вызывает Ch->SetChannelActor(Actor, ESetChannelActorFlags::None)
2611       Если (UNetReplicationGraphConnection* ConnectionManager = Cast<UNetReplicationGraphConnection>(Connection->GetReplicationConnectionDriver()))
2613         Объявляет — FConnectionReplicationActorInfo& ConnectionActorInfo = ConnectionManager->ActorInfoMap.FindOrAdd(Actor);
2614         Объявляет — FGlobalActorReplicationInfo& GlobalInfo = GlobalActorReplicationInfoMap.Get(Actor);
2615         Вызывает UpdateActorChannelCloseFrameNum(Actor, ConnectionActorInfo, GlobalInfo, ReplicationGraphFrame+1 /** Plus one to error on safe side. RepFrame num will be incremented in the next tick */, Connection )
2619     Вызывает NetDriver->ProcessRemoteFunctionForChannel(Ch, ClassCache, FieldCache, TargetObj, Connection, Function, Parameters, OutParms, Stack, true)
2621   Иначе
2623     Вызывает UE_LOGF(LogNet, Warning, "UReplicationGraph::ProcessRemoteFunction: No owning connection for actor %ls. Function %ls will not be processed.", *Actor->GetName(), *Function->GetName())
2628 Возвращает true
```

<a id="sym-721287"></a>

## UReplicationGraph::PostTickDispatch

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2631 · function

```
void UReplicationGraph::PostTickDispatch()
```

AST · строки 2631–2643

```
2633 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraph_PostTickDispatch)
2635 Перебор — for (UNetConnection* NetConnection : ConnectionsNeedingsPostTickDispatchFlush)
2637   Если (NetConnection->GetDriver() != nullptr)
2639     Вызывает NetConnection->FlushNet()
2642 Вызывает ConnectionsNeedingsPostTickDispatchFlush.Reset()
```

<a id="sym-721288"></a>

## UReplicationGraph::IsConnectionReady

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2645 · function

```
bool UReplicationGraph::IsConnectionReady(UNetConnection * Connection)
```

AST · строки 2645–2653

```
2647 Если (CVar_RepGraph_DisableBandwithLimit)
2649   Возвращает true
2652 Возвращает Connection->QueuedBits + Connection->SendBuffer.GetNumBits() <= 0
```

<a id="sym-721289"></a>

## UReplicationGraph::SetActorDiscoveryBudget

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2655 · function

```
void UReplicationGraph::SetActorDiscoveryBudget(int32 ActorDiscoveryBudgetInKBytesPerSec)
```

AST · строки 2655–2675

```
2658 Если (ActorDiscoveryBudgetInKBytesPerSec <= 0)
2660   Записывает в ActorDiscoveryMaxBitsPerFrame значение 0
2661   Вызывает UE_LOGF(LogReplicationGraph, Display, "SetActorDiscoveryBudget disabled the ActorDiscovery budget.")
2662   Завершает вызов без значения
2665 Если (NetDriver == nullptr)
2667   Вызывает UE_LOGF(LogReplicationGraph, Warning, "SetActorDiscoveryBudget ignored since NetDriver was not initialized.")
2668   Завершает вызов без значения
2671 Объявляет — int32 MaxNetworkFPS = NetDriver->GetNetServerMaxTickRate();
2673 Записывает в ActorDiscoveryMaxBitsPerFrame значение (ActorDiscoveryBudgetInKBytesPerSec * 1000 * 8) / MaxNetworkFPS
2674 Вызывает UE_LOGF(LogReplicationGraph, Display, "SetActorDiscoveryBudget set to %d kBps (%d bits per network tick).", ActorDiscoveryBudgetInKBytesPerSec, ActorDiscoveryMaxBitsPerFrame)
```

<a id="sym-721290"></a>

## UReplicationGraph::SetAllCullDistanceSettingsForActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2677 · function

```
void UReplicationGraph::SetAllCullDistanceSettingsForActor(const FActorRepListType & Actor,float CullDistanceSquared)
```

AST · строки 2677–2689

```
2679 Объявляет — FGlobalActorReplicationInfo& GlobalInfo = GlobalActorReplicationInfoMap.Get(Actor);
2680 Вызывает GlobalInfo.Settings.SetCullDistanceSquared(CullDistanceSquared)
2682 Перебор — for (UNetReplicationGraphConnection* RepGraphConnection : Connections)
2684   Если (FConnectionReplicationActorInfo* ConnectionActorInfo = RepGraphConnection->ActorInfoMap.Find(Actor))
2686     Вызывает ConnectionActorInfo->SetCullDistanceSquared(CullDistanceSquared)
```

<a id="sym-721291"></a>

## UReplicationGraph::NotifyConnectionSaturated

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2691 · function

```
void UReplicationGraph::NotifyConnectionSaturated(UNetReplicationGraphConnection & Connection)
```

AST · строки 2691–2695

```
2693 Записывает в bWasConnectionSaturated значение true
2694 Операция — ++GNumSaturatedConnections
```

<a id="sym-721292"></a>

## UReplicationGraph::NotifyConnectionFastPathSaturated

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2697 · function

```
void UReplicationGraph::NotifyConnectionFastPathSaturated()
```

Выполняет присваивание bWasConnectionFastPathSaturated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2697–2700

```
2699 Записывает в bWasConnectionFastPathSaturated значение true
```

<a id="sym-721293"></a>

## UReplicationGraph::SetActorDestructionInfoToIgnoreDistanceCulling

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2702 · function

```
void UReplicationGraph::SetActorDestructionInfoToIgnoreDistanceCulling(AActor * DestroyedActor)
```

AST · строки 2702–2723

```
2704 Если (!DestroyedActor)
2706   Завершает вызов без значения
2709 Вызывает check(NetDriver)
2710 Объявляет — FNetworkGUID NetGUID = NetDriver->GetNetGuidCache()->GetNetGUID(DestroyedActor);
2712 Если (NetGUID.IsDefault())
2714   Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails > 0, LogReplicationGraph, Warning, "SetActorDestructionInfoToIgnoreDistanceCulling ignored for %ls. No NetGUID assigned to the actor", *GetNameSafe(DestroyedActor))
2715   Завершает вызов без значения
2719 Если (const TUniquePtr<FActorDestructionInfo>* DestructionInfoPtr = NetDriver->DestroyedStartupOrDormantActors.Find(NetGUID))
2721   Записывает в (*DestructionInfoPtr)->bIgnoreDistanceCulling значение true
```

<a id="sym-721294"></a>

## UReplicationGraph::PostServerReplicateStats

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2725 · function

```
void UReplicationGraph::PostServerReplicateStats(const FFrameReplicationStats & Stats)
```

AST · строки 2725–2738

```
2727 Ветка препроцессора — #if CSV_PROFILER_STATS
2728   Если (FCsvProfiler* Profiler = FCsvProfiler::Get())
2730     Если (Profiler->IsCapturing())
2732       Вызывает Profiler->RecordCustomStat("ReplicatedActors", CSV_CATEGORY_INDEX(ReplicationGraph), Stats.NumReplicatedActors, ECsvCustomStatOp::Set)
2733       Вызывает Profiler->RecordCustomStat("CleanActors", CSV_CATEGORY_INDEX(ReplicationGraph), Stats.NumReplicatedCleanActors, ECsvCustomStatOp::Set)
2734       Вызывает Profiler->RecordCustomStat("FastPathActors", CSV_CATEGORY_INDEX(ReplicationGraph), Stats.NumReplicatedFastPathActors, ECsvCustomStatOp::Set)
```

<a id="sym-721295"></a>

## UNetReplicationGraphConnection::UNetReplicationGraphConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2745 · function

```
UNetReplicationGraphConnection::UNetReplicationGraphConnection()
```

AST · строки 2745–2748

```
2746 Пустое тело функции.
```

<a id="sym-721296"></a>

## UNetReplicationGraphConnection::Serialize

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2750 · function

```
void UNetReplicationGraphConnection::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 2750–2773

```
2752 Вызывает Super::Serialize(Ar)
2754 Если (Ar.IsCountingMemory())
2756   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UNetReplicationGraphConnection::Serialize")
2758   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ActorInfoMap", ActorInfoMap.CountBytes(Ar))
2759   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("OnClientVisibleLevelNameAddMap", OnClientVisibleLevelNameAddMap.CountBytes(Ar))
2761   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PendingDestructionInfoList", PendingDestructInfoList.CountBytes(Ar)
2763   Перебор — for (const FCachedDestructInfo& Info : PendingDestructInfoList)
2765     Вызывает Info.CountBytes(Ar)
2767   Фрагмент с неоднозначным синтаксисом — )
2767   Операция — ;
2769   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("TrackedDestructionInfoPtrs", TrackedDestructionInfoPtrs.CountBytes(Ar))
2770   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PendingDormantDestructList", PendingDormantDestructList.CountBytes(Ar))
2771   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("TrackedDormantDestructionInfos", TrackedDormantDestructionInfos.CountBytes(Ar))
```

<a id="sym-721297"></a>

## UNetReplicationGraphConnection::TearDown

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2775 · function

```
void UNetReplicationGraphConnection::TearDown()
```

AST · строки 2775–2787

```
2777 Ветка препроцессора — #if DO_ENABLE_REPGRAPH_DEBUG_ACTOR
2778   Если (DebugActor.IsValid())
2780     Вызывает DebugActor->Destroy()
2782   Записывает в DebugActor значение nullptr
2785 Вызывает Super::TearDown()
```

<a id="sym-721298"></a>

## UNetReplicationGraphConnection::NotifyActorChannelAdded

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2788 · function

```
void UNetReplicationGraphConnection::NotifyActorChannelAdded(AActor * Actor,class UActorChannel * Channel)
```

AST · строки 2788–2815

```
2790 Ветка препроцессора — #if WITH_SERVER_CODE
2791   Вызывает UpdateActorConnectionCounter(Actor, Channel->Connection, ActorChannelCreateCounter)
2793   Если (RepGraphConditionalActorBreakpoint(Actor, Channel->Connection))
2795     Вызывает UE_LOGF(LogReplicationGraph, Display, "::NotifyActorChannelAdded. %ls. Channel: %ls. Connection: %ls", *GetPathNameSafe(Actor), *Channel->Describe(), *Channel->Connection->Describe())
2798   Объявляет — FConnectionReplicationActorInfo& ActorInfo = ActorInfoMap.FindOrAdd(Actor);
2803   Если (ActorInfo.Channel && Channel != ActorInfo.Channel)
2805     Вызывает UE_LOGF(LogReplicationGraph, Log, "::NotifyActorChannelAdded. Fixing up stale channel reference Old: %ls New: %ls", *ActorInfo.Channel->Describe(), *Channel->Describe())
2806     Вызывает ensureMsgf(ActorInfo.Channel->Closing, TEXT("Attempted to add an Actor Channel when a valid channel already exists for the actor. Actor=%s, OldChannel=%s, NewChannel=%s"), *GetPathNameSafe(Actor), *ActorInfo.Channel->Describe(), *Channel->Describe())
2809     Вызывает ActorInfoMap.RemoveChannel(ActorInfo.Channel)
2812   Записывает в ActorInfo.Channel значение Channel
2813   Вызывает ActorInfoMap.AddChannel(Actor, Channel)
```

<a id="sym-721299"></a>

## UNetReplicationGraphConnection::NotifyActorChannelRemoved

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2817 · function

```
void UNetReplicationGraphConnection::NotifyActorChannelRemoved(AActor * Actor)
```

AST · строки 2817–2822

```
2818 Пустое тело функции.
```

<a id="sym-721300"></a>

## UNetReplicationGraphConnection::NotifyActorChannelCleanedUp

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2824 · function

```
void UNetReplicationGraphConnection::NotifyActorChannelCleanedUp(UActorChannel * Channel)
```

AST · строки 2824–2852

```
2826 Если (Channel)
2828   Вызывает QUICK_SCOPE_CYCLE_COUNTER(UNetReplicationGraphConnection_NotifyActorChannelCleanedUp)
2830   Объявляет — FConnectionReplicationActorInfo* ActorInfo = ActorInfoMap.FindByChannel(Channel);
2831   Если (ActorInfo)
2836     Если (Channel == ActorInfo->Channel)
2840       Вызывает ActorInfo->ResetFrameCounters()
2842     Иначе
2844       Вызывает UE_LOGF(LogReplicationGraph, Log, "::NotifyActorChannelCleanedUp. CleanUp for stale channel reference Old: %ls New: %ls", *Channel->Describe(), *DescribeSafe(ActorInfo->Channel))
2849     Вызывает ActorInfoMap.RemoveChannel(Channel)
```

<a id="sym-721301"></a>

## UNetReplicationGraphConnection::InitForGraph

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2854 · function

```
void UNetReplicationGraphConnection::InitForGraph(UReplicationGraph * Graph)
```

AST · строки 2854–2862

```
2857 Объявляет — TSharedPtr<FReplicationGraphGlobalData> Globals = Graph ? Graph->GetGraphGlobals() : nullptr;
2858 Если (Globals.IsValid())
2860   Вызывает ActorInfoMap.SetGlobalMap(Globals->GlobalActorReplicationInfoMap)
```

<a id="sym-721302"></a>

## UNetReplicationGraphConnection::InitForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2864 · function

```
void UNetReplicationGraphConnection::InitForConnection(UNetConnection * InConnection)
```

AST · строки 2864–2885

```
2866 Записывает в NetConnection значение InConnection
2867 Вызывает InConnection->SetReplicationConnectionDriver(this)
2869 Ветка препроцессора — #if DO_ENABLE_REPGRAPH_DEBUG_ACTOR
2870   Объявляет — UReplicationGraph* Graph = Cast<UReplicationGraph>(GetOuter());
2871   Записывает в DebugActor значение Graph->CreateDebugActor()
2872   Если (DebugActor.IsValid())
2874     Записывает в DebugActor->ConnectionManager значение this
2875     Записывает в DebugActor->ReplicationGraph значение Graph
2879 Ветка препроцессора — #if 0
2881   Объявляет — FString TestStr(TEXT("Replication Graph is Enabled!"));
2882   Вызывает FNetControlMessage<NMT_DebugText>::Send(InConnection,TestStr)
2883   Вызывает InConnection->FlushNet()
```

<a id="sym-721303"></a>

## UNetReplicationGraphConnection::AddConnectionGraphNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2887 · function

```
void UNetReplicationGraphConnection::AddConnectionGraphNode(UReplicationGraphNode * Node)
```

Передаёт управление ConnectionGraphNodes.Add с аргументами Node. Сам вызов записан как отдельная инструкция.

AST · строки 2887–2890

```
2889 Вызывает ConnectionGraphNodes.Add(Node)
```

<a id="sym-721304"></a>

## UNetReplicationGraphConnection::RemoveConnectionGraphNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2892 · function

```
void UNetReplicationGraphConnection::RemoveConnectionGraphNode(UReplicationGraphNode * Node)
```

AST · строки 2892–2896

```
2894 Вызывает ConnectionGraphNodes.RemoveSingleSwap(Node)
2895 Вызывает CleanupNodeCaches(Node)
```

<a id="sym-721305"></a>

## UNetReplicationGraphConnection::PrepareForReplication

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2898 · function

```
bool UNetReplicationGraphConnection::PrepareForReplication()
```

AST · строки 2898–2941

```
2900 Записывает в NetConnection->ViewTarget значение NetConnection->PlayerController ? NetConnection->PlayerController->GetViewTarget() : ToRawPtr(NetConnection->OwningActor)
2902 Объявляет — UWorld* CurrentWorld = GetWorld();
2903 Объявляет — UPackage* CurrentWorldPackage = CurrentWorld ? CurrentWorld->GetPackage() : nullptr;
2904 Объявляет — const bool bConnectionHasCorrectWorld = CurrentWorldPackage ? NetConnection->GetClientWorldPackageName() == CurrentWorldPackage->GetFName() : true;
2907 Цикл — for (int32 i = 0; i < NetConnection->Children.Num(); ++i)
2909   Объявляет — UNetConnection* CurChild = NetConnection->Children[i];
2910   Записывает в CurChild->ViewTarget значение CurChild->PlayerController ? CurChild->PlayerController->GetViewTarget() : ToRawPtr(CurChild->OwningActor)
2913 Вызывает BuildVisibleLevels()
2918 Если (!NodesVisibleCells.IsEmpty())
2921   Перебор — for (TTuple<TObjectKey<UReplicationGraphNode>, TArray<FVisibleCellInfo>>& NodeCellInfoPair : NodesVisibleCells)
2923     Перебор — for (FVisibleCellInfo& CellInfo : NodeCellInfoPair.Value)
2925       Обновляет CellInfo.Lifetime операцией -= с (CellInfo.Lifetime > 0)
2930   Цикл — for (auto Iterator = NodesVisibleCells.CreateIterator(); Iterator; ++Iterator)
2932     Объявляет — TArray<FVisibleCellInfo>& CellInfos = Iterator.Value();
2933     Если (CellInfos.IsEmpty())
2935       Вызывает Iterator.RemoveCurrent()
2940 Возвращает !NetConnection->IsClosingOrClosed() && (NetConnection->ViewTarget != nullptr) && bConnectionHasCorrectWorld
```

<a id="sym-721306"></a>

## UNetReplicationGraphConnection::BuildVisibleLevels

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2943 · function

```
void UNetReplicationGraphConnection::BuildVisibleLevels()
```

AST · строки 2943–2956

```
2945 Вызывает CachedVisibleLevels.Reset()
2947 Вызывает CachedVisibleLevels.Append(NetConnection->ClientVisibleLevelNames)
2948 Перебор — for (const UNetConnection* Child : NetConnection->Children)
2950   Если (Child)
2953     Вызывает CachedVisibleLevels.Append(Child->ClientVisibleLevelNames)
```

<a id="sym-721307"></a>

## UNetReplicationGraphConnection::NotifyAddDestructionInfo

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2958 · function

```
void UNetReplicationGraphConnection::NotifyAddDestructionInfo(FActorDestructionInfo * DestructInfo)
```

AST с фрагментами · строки 2958–2990

```
2960 Ветка препроцессора — #if WITH_SERVER_CODE
2961   Если (DestructInfo->StreamingLevelName != NAME_None)
2963     Если (NetConnection->ClientVisibleLevelNames.Contains(DestructInfo->StreamingLevelName) == false)
2967       Завершает вызов без значения
2971   Объявляет — bool bWasAlreadyTracked = false;
2972   Вызывает TrackedDestructionInfoPtrs.Add(DestructInfo, &bWasAlreadyTracked)
2973   Если (bWasAlreadyTracked)
2975     Завершает вызов без значения
2978   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2980     Объявляет — int32 ExistingIdx = PendingDestructInfoList.IndexOfByKey(DestructInfo);
2981     Если (!ensureMsgf(ExistingIdx == INDEX_NONE, TEXT("::NotifyAddDestructionInfo already contains DestructInfo: 0x%" INT64_X_FMT " (%s)"), (int64)DestructInfo, *DestructInfo->PathName))
2983       Завершает вызов без значения
2987   Вызывает PendingDestructInfoList.Emplace( FCachedDestructInfo(DestructInfo) )
```

<a id="sym-721308"></a>

## UNetReplicationGraphConnection::NotifyAddDormantDestructionInfo

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 2992 · function

```
void UNetReplicationGraphConnection::NotifyAddDormantDestructionInfo(AActor * Actor)
```

AST · строки 2992–3039

```
2994 Ветка препроцессора — #if WITH_SERVER_CODE
2995   Если (Actor && NetConnection && NetConnection->Driver && NetConnection->Driver->GetNetGuidCache())
2997     Объявляет — ULevel* Level = Actor->GetLevel();
2999     Если (Level && !Level->IsPersistentLevel())
3001       Объявляет — FName StreamingLevelName = Level->GetOutermost()->GetFName();
3003       Если (NetConnection->ClientVisibleLevelNames.Contains(StreamingLevelName) == false)
3005         Вызывает UE_LOGF(LogReplicationGraph, Verbose, "NotifyAddDormantDestructionInfo skipping actor [%ls] because streaming level [%ls] is no longer visible.", *GetNameSafe(Actor), *StreamingLevelName.ToString())
3006         Завершает вызов без значения
3010     Объявляет — FNetworkGUID NetGUID = NetConnection->Driver->GetNetGuidCache()->GetNetGUID(Actor);
3011     Если (NetGUID.IsValid() && !NetGUID.IsDefault())
3013       Объявляет — bool bWasAlreadyTracked = false;
3014       Вызывает TrackedDormantDestructionInfos.Add(NetGUID, &bWasAlreadyTracked)
3015       Если (bWasAlreadyTracked)
3017         Завершает вызов без значения
3020       Объявляет — FCachedDormantDestructInfo& Info = PendingDormantDestructList.AddDefaulted_GetRef();
3022       Записывает в Info.NetGUID значение NetGUID
3023       Записывает в Info.Level значение Level
3024       Записывает в Info.ObjOuter значение Actor->GetOuter()
3025       Записывает в Info.PathName значение Actor->GetName()
3027       Если (CVar_RepGraph_MarkDormantDestroyedActorsActive)
3034         Вызывает NetConnection->Driver->GetNetworkObjectList().MarkActive(Actor, NetConnection, NetConnection->Driver)
```

<a id="sym-721309"></a>

## UNetReplicationGraphConnection::NotifyRemoveDestructionInfo

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3041 · function

```
void UNetReplicationGraphConnection::NotifyRemoveDestructionInfo(FActorDestructionInfo * DestructInfo)
```

AST · строки 3041–3069

```
3043 Объявляет — const FCachedDestructInfo CachedDestructInfo(DestructInfo);
3045 Объявляет — bool bRemoved = PendingDestructInfoList.RemoveSingleSwap(DestructInfo, EAllowShrinking::No) > 0;
3048 Если ( !bRemoved )
3050   Вызывает OutOfRangeDestroyedActors.RemoveSingleSwap(DestructInfo, EAllowShrinking::No)
3053 Вызывает TrackedDestructionInfoPtrs.Remove(DestructInfo)
3055 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3057   Объявляет — int32 DuplicateIdx = INDEX_NONE;
3058   Цикл с условием — while(true)
3060     Записывает в DuplicateIdx значение PendingDestructInfoList.IndexOfByKey(DestructInfo)
3061     Если (!ensureMsgf(DuplicateIdx == INDEX_NONE, TEXT("::NotifyRemoveDestructionInfo list STILL contains DestructInfo: 0x%llX (%s)"), (int64)DestructInfo, *DestructInfo->PathName))
3063       Вызывает PendingDestructInfoList.RemoveAtSwap(DuplicateIdx, EAllowShrinking::No)
3064       Переходит к следующей итерации — continue;
3066     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-721310"></a>

## UNetReplicationGraphConnection::NotifyResetDestructionInfo

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3071 · function

```
void UNetReplicationGraphConnection::NotifyResetDestructionInfo()
```

AST · строки 3071–3076

```
3073 Вызывает TrackedDestructionInfoPtrs.Reset()
3074 Вызывает PendingDestructInfoList.Reset()
3075 Вызывает OutOfRangeDestroyedActors.Reset()
```

<a id="sym-721311"></a>

## UNetReplicationGraphConnection::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3078 · function

```
void UNetReplicationGraphConnection::NotifyResetAllNetworkActors()
```

AST · строки 3078–3087

```
3080 Перебор — for (UReplicationGraphNode* Node : ConnectionGraphNodes)
3082   Вызывает Node->NotifyResetAllNetworkActors()
```

<a id="sym-721312"></a>

## UNetReplicationGraphConnection::GetPrevDormantActorListForNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3089 · function

```
FActorRepListRefView & UNetReplicationGraphConnection::GetPrevDormantActorListForNode(const UReplicationGraphNode * GridNode)
```

Возвращает результат PrevDormantActorListPerNode.FindOrAdd с аргументами GridNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3089–3092

```
3091 Возвращает PrevDormantActorListPerNode.FindOrAdd(GridNode)
```

<a id="sym-721313"></a>

## UNetReplicationGraphConnection::RemoveActorFromAllPrevDormantActorLists

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3094 · function

```
void UNetReplicationGraphConnection::RemoveActorFromAllPrevDormantActorLists(AActor * InActor)
```

AST · строки 3094–3100

```
3096 Перебор — for (TPair<TObjectKey<UReplicationGraphNode>, FActorRepListRefView>& PrevDormantActorListPerGridPair : PrevDormantActorListPerNode)
3098   Вызывает PrevDormantActorListPerGridPair.Value.RemoveFast(InActor)
```

<a id="sym-721314"></a>

## UNetReplicationGraphConnection::GetVisibleCellsForNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3102 · function

```
TArray<UNetReplicationGraphConnection::FVisibleCellInfo> & UNetReplicationGraphConnection::GetVisibleCellsForNode(const UReplicationGraphNode * GridNode)
```

Возвращает результат NodesVisibleCells.FindOrAdd с аргументами GridNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3102–3105

```
3104 Возвращает NodesVisibleCells.FindOrAdd(GridNode)
```

<a id="sym-721315"></a>

## UNetReplicationGraphConnection::CleanupNodeCaches

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3107 · function

```
void UNetReplicationGraphConnection::CleanupNodeCaches(const UReplicationGraphNode * Node)
```

AST · строки 3107–3111

```
3109 Вызывает NodesVisibleCells.Remove(Node)
3110 Вызывает PrevDormantActorListPerNode.Remove(Node)
```

<a id="sym-721316"></a>

## UNetReplicationGraphConnection::TrackReplicationForAnalytics

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3113 · function

```
void UNetReplicationGraphConnection::TrackReplicationForAnalytics(bool bFastPathSaturated)
```

Передаёт управление FastPathSaturationAnalytics.TrackReplication с аргументами bFastPathSaturated. Сам вызов записан как отдельная инструкция.

AST · строки 3113–3116

```
3115 Вызывает FastPathSaturationAnalytics.TrackReplication(bFastPathSaturated)
```

<a id="sym-721317"></a>

## UNetReplicationGraphConnection::ResetSaturationAnalytics

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3118 · function

```
void UNetReplicationGraphConnection::ResetSaturationAnalytics()
```

AST · строки 3118–3121

```
3120 Записывает в FastPathSaturationAnalytics значение FRepGraphConnectionSaturationAnalytics()
```

<a id="sym-721318"></a>

## UNetReplicationGraphConnection::GetClientVisibleLevelNames

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3123 · function

```
void UNetReplicationGraphConnection::GetClientVisibleLevelNames(TSet<FName> & OutLevelNames) const
```

AST · строки 3123–3139

```
3125 Если (NetConnection == nullptr)
3127   Завершает вызов без значения
3130 Вызывает OutLevelNames.Append(NetConnection->ClientVisibleLevelNames)
3131 Перебор — for (const UNetConnection* Child : NetConnection->Children)
3133   Если (Child != nullptr)
3136     Вызывает OutLevelNames.Append(Child->ClientVisibleLevelNames)
```

<a id="sym-721319"></a>

## UNetReplicationGraphConnection::NotifyClientVisibleLevelNamesAdd

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3141 · function

```
void UNetReplicationGraphConnection::NotifyClientVisibleLevelNamesAdd(FName LevelName,UWorld * StreamingWorld)
```

AST · строки 3141–3162

```
3143 Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(UNetReplicationGraphConnection_NotifyClientVisibleLevelNamesAdd)
3145 Если (StreamingWorld && StreamingWorld->PersistentLevel)
3147   Объявляет — auto& Actors = StreamingWorld->PersistentLevel->Actors;
3148   Перебор — for (AActor* Actor : Actors)
3150     Если (Actor && (Actor->NetDormancy == DORM_DormantAll || (Actor->NetDormancy == DORM_Initial && Actor->IsNetStartupActor() == false)))
3152       Вызывает SetActorNotDormantOnConnection(Actor)
3157 Вызывает OnClientVisibleLevelNameAdd.Broadcast(LevelName, StreamingWorld)
3158 Если (FOnClientVisibleLevelNamesAdd* MapDelegate = OnClientVisibleLevelNameAddMap.Find(LevelName))
3160   Вызывает MapDelegate->Broadcast(LevelName, StreamingWorld)
```

<a id="sym-721320"></a>

## UNetReplicationGraphConnection::ReplicateDestructionInfos

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3164 · function

```
int64 UNetReplicationGraphConnection::ReplicateDestructionInfos(const FRepGraphDestructionViewerInfoArray & DestructionViewersInfo,const FReplicationGraphDestructionSettings & DestructionSettings)
```

AST · строки 3164–3218

```
3166 Объявляет — int64 NumBits = 0;
3167 Ветка препроцессора — #if WITH_SERVER_CODE
3169   Цикл — for (int32 idx=PendingDestructInfoList.Num()-1; idx >=0; --idx)
3171     Объявляет — FCachedDestructInfo& Info = PendingDestructInfoList[idx];
3172     Объявляет — FActorDestructionInfo* DestructInfo = Info.DestructionInfo;
3173     Объявляет — bool bSendDestructionInfo = false;
3174     Объявляет — bool bAddToOutOfRangeList = true;
3176     Если (!DestructInfo->bIgnoreDistanceCulling)
3179       Перебор — for (const FRepGraphDestructionViewerInfo& Viewer : DestructionViewersInfo)
3181         Объявляет — const FVector::FReal DistSquared = FVector::DistSquared2D(Info.CachedPosition, Viewer.ViewerLocation);
3183         Если (DistSquared < DestructionSettings.DestructInfoMaxDistanceSquared)
3185           Записывает в bSendDestructionInfo значение true
3186           Выходит из ближайшего цикла или switch — break;
3189         Объявляет — const FVector::FReal OutOfRangeDistSquared = FVector::DistSquared2D(Info.CachedPosition, Viewer.LastOutOfRangeLocationCheck);
3192         Если (OutOfRangeDistSquared <= DestructionSettings.MaxPendingListDistanceSquared)
3194           Записывает в bAddToOutOfRangeList значение false
3199     Если (bSendDestructionInfo || DestructInfo->bIgnoreDistanceCulling)
3201       Если (NetConnection && NetConnection->Driver)
3203         Обновляет NumBits операцией += с NetConnection->Driver->SendDestructionInfo(NetConnection, DestructInfo)
3205         Вызывает PendingDestructInfoList.RemoveAtSwap(idx, EAllowShrinking::No)
3206         Вызывает TrackedDestructionInfoPtrs.Remove(DestructInfo)
3209     Иначе
3209       Если (bAddToOutOfRangeList)
3212         Вызывает OutOfRangeDestroyedActors.Emplace(MoveTemp(Info))
3213         Вызывает PendingDestructInfoList.RemoveAtSwap(idx, EAllowShrinking::No)
3217 Возвращает NumBits
```

<a id="sym-721321"></a>

## UNetReplicationGraphConnection::ReplicateDormantDestructionInfos

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3220 · function

```
int64 UNetReplicationGraphConnection::ReplicateDormantDestructionInfos()
```

AST · строки 3220–3250

```
3222 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ReplicateDormantDestructionInfos)
3224 Объявляет — int64 NumBits = 0;
3226 Ветка препроцессора — #if WITH_SERVER_CODE
3228   Если (NetConnection && NetConnection->Driver)
3230     Перебор — for (const FCachedDormantDestructInfo& Info : PendingDormantDestructList)
3232       Объявляет — FActorDestructionInfo DestructInfo;
3233       Записывает в DestructInfo.DestroyedPosition значение FVector::ZeroVector
3234       Записывает в DestructInfo.NetGUID значение Info.NetGUID
3235       Записывает в DestructInfo.Level значение Info.Level
3236       Записывает в DestructInfo.ObjOuter значение Info.ObjOuter
3237       Записывает в DestructInfo.PathName значение Info.PathName
3238       Записывает в DestructInfo.StreamingLevelName значение NAME_None
3239       Записывает в DestructInfo.Reason значение EChannelCloseReason::Relevancy
3241       Обновляет NumBits операцией += с NetConnection->Driver->SendDestructionInfo(NetConnection, &DestructInfo)
3244     Вызывает PendingDormantDestructList.Reset()
3245     Вызывает TrackedDormantDestructionInfos.Reset()
3249 Возвращает NumBits
```

<a id="sym-721322"></a>

## UNetReplicationGraphConnection::UpdateGatherLocationsForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3252 · function

```
void UNetReplicationGraphConnection::UpdateGatherLocationsForConnection(const FNetViewerArray & ConnectionViewers,const FReplicationGraphDestructionSettings & DestructionSettings)
```

AST · строки 3252–3275

```
3254 Перебор — for (const FNetViewer& CurViewer : ConnectionViewers)
3256   Если (CurViewer.Connection != nullptr)
3258     Объявляет — FLastLocationGatherInfo* LastInfoForViewer = LastGatherLocations.FindByKey<UNetConnection*>(CurViewer.Connection);
3259     Если (LastInfoForViewer != nullptr)
3261       Вызывает OnUpdateViewerLocation(LastInfoForViewer, CurViewer, DestructionSettings)
3263     Иначе
3266       Вызывает LastGatherLocations.Emplace(CurViewer.Connection, CurViewer.ViewLocation)
3272 Вызывает LastGatherLocations.RemoveAll([&](FLastLocationGatherInfo& CurGatherInfo) { return CurGatherInfo.Connection == nullptr; })
```

<a id="sym-721323"></a>

## UNetReplicationGraphConnection::UpdateGatherLocationsForConnection::__anon6ee3c26b0402

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3272 · function

```
UNetReplicationGraphConnection::UpdateGatherLocationsForConnection::__anon6ee3c26b0402(FLastLocationGatherInfo& CurGatherInfo)
```

Лямбда AST · строки 3272–3274

```
3272 Захват лямбды — [&]
3273 Возвращает CurGatherInfo.Connection == nullptr
```

<a id="sym-721324"></a>

## UNetReplicationGraphConnection::OnUpdateViewerLocation

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3277 · function

```
void UNetReplicationGraphConnection::OnUpdateViewerLocation(FLastLocationGatherInfo * LocationInfo,const FNetViewer & Viewer,const FReplicationGraphDestructionSettings & DestructionSettings)
```

AST · строки 3277–3306

```
3279 Объявляет — const bool bIgnoreDistanceCheck = DestructionSettings.OutOfRangeDistanceCheckThresholdSquared == 0.0f;
3281 Объявляет — const FVector::FReal OutOfRangeDistanceSquared = FVector::DistSquared2D(Viewer.ViewLocation, LocationInfo->LastOutOfRangeLocationCheck);
3284 Если ( bIgnoreDistanceCheck || (OutOfRangeDistanceSquared > DestructionSettings.OutOfRangeDistanceCheckThresholdSquared) )
3286   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(OnUpdateViewerLocation_TestDestroyedActors)
3288   Записывает в LocationInfo->LastOutOfRangeLocationCheck значение Viewer.ViewLocation
3290   Цикл — for (int32 Index=OutOfRangeDestroyedActors.Num()-1; Index >=0; --Index)
3292     Объявляет — FCachedDestructInfo& CachedInfo = OutOfRangeDestroyedActors[Index];
3294     Объявляет — const FVector::FReal ActorDistSquared = FVector::DistSquared2D(CachedInfo.CachedPosition, Viewer.ViewLocation);
3296     Если (ActorDistSquared <= DestructionSettings.MaxPendingListDistanceSquared)
3299       Вызывает PendingDestructInfoList.Emplace(MoveTemp(CachedInfo))
3300       Вызывает OutOfRangeDestroyedActors.RemoveAtSwap(Index, EAllowShrinking::No)
3305 Записывает в LocationInfo->LastLocation значение Viewer.ViewLocation
```

<a id="sym-721325"></a>

## UNetReplicationGraphConnection::SetActorNotDormantOnConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3308 · function

```
void UNetReplicationGraphConnection::SetActorNotDormantOnConnection(AActor * InActor)
```

AST · строки 3308–3317

```
3310 Если (FConnectionReplicationActorInfo* Info = ActorInfoMap.Find(InActor))
3312   Записывает в Info->bDormantOnConnection значение false
3313   Записывает в Info->bGridSpatilization_AlreadyDormant значение false
3314   Записывает в Info->bForceCullDistanceToZero значение false
3315   Вызывает RemoveActorFromAllPrevDormantActorLists(InActor)
```

<a id="sym-721326"></a>

## UReplicationGraphNode::UReplicationGraphNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3323 · function

```
UReplicationGraphNode::UReplicationGraphNode()
```

AST · строки 3323–3326

```
3324 Пустое тело функции.
```

<a id="sym-721327"></a>

## UReplicationGraphNode::Serialize

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3328 · function

```
void UReplicationGraphNode::Serialize(FArchive & Ar)
```

AST · строки 3328–3338

```
3330 Вызывает Super::Serialize(Ar)
3332 Если (Ar.IsCountingMemory())
3334   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UReplicationGraphNode::Serialize")
3336   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("AllChildNodes", AllChildNodes.CountBytes(Ar))
```

<a id="sym-721328"></a>

## UReplicationGraphNode::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3340 · function

```
void UReplicationGraphNode::NotifyResetAllNetworkActors()
```

AST · строки 3340–3346

```
3342 Перебор — for (UReplicationGraphNode* ChildNode : AllChildNodes)
3344   Вызывает ChildNode->NotifyResetAllNetworkActors()
```

<a id="sym-721329"></a>

## UReplicationGraphNode::RemoveChildNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3348 · function

```
bool UReplicationGraphNode::RemoveChildNode(UReplicationGraphNode * ChildNode,UReplicationGraphNode::NodeOrdering NodeOrder)
```

AST · строки 3348–3369

```
3350 Вызывает ensure(ChildNode != nullptr)
3352 Объявляет — int32 Removed(0);
3354 Если (NodeOrder == NodeOrdering::IgnoreOrdering)
3356   Записывает в Removed значение AllChildNodes.RemoveSingleSwap(ChildNode, EAllowShrinking::No)
3358 Иначе
3360   Записывает в Removed значение AllChildNodes.RemoveSingle(ChildNode)
3363 Если (Removed > 0)
3365   Вызывает ChildNode->TearDown()
3368 Возвращает Removed > 0
```

<a id="sym-721330"></a>

## UReplicationGraphNode::CleanChildNodes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3371 · function

```
void UReplicationGraphNode::CleanChildNodes(UReplicationGraphNode::NodeOrdering NodeOrder)
```

AST · строки 3371–3387

```
3373 Объявляет — auto RemoveFunc = [](UReplicationGraphNode* GridChildNode) { return !IsValid(GridChildNode); };
3378 Если (NodeOrder == NodeOrdering::IgnoreOrdering)
3380   Вызывает AllChildNodes.RemoveAllSwap(RemoveFunc, EAllowShrinking::No)
3382 Иначе
3384   Вызывает AllChildNodes.RemoveAll(RemoveFunc)
```

<a id="sym-721331"></a>

## UReplicationGraphNode::CleanChildNodes::__anon6ee3c26b0502

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3374 · function

```
UReplicationGraphNode::CleanChildNodes::__anon6ee3c26b0502(UReplicationGraphNode* GridChildNode)
```

Лямбда AST · строки 3374–3376

```
3373 Захват лямбды — []
3375 Возвращает !IsValid(GridChildNode)
```

<a id="sym-721332"></a>

## UReplicationGraphNode::TearDown

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3389 · function

```
void UReplicationGraphNode::TearDown()
```

AST · строки 3389–3399

```
3391 Перебор — for (UReplicationGraphNode* Node : AllChildNodes)
3393   Вызывает Node->TearDown()
3396 Вызывает AllChildNodes.Reset()
3398 Вызывает MarkAsGarbage()
```

<a id="sym-721333"></a>

## UReplicationGraphNode::DoCollectActorRepListStats

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3401 · function

```
void UReplicationGraphNode::DoCollectActorRepListStats(FActorRepListStatCollector & StatsCollector) const
```

AST · строки 3401–3414

```
3404 Вызывает OnCollectActorRepListStats(StatsCollector)
3407 Вызывает StatsCollector.FlagNodeVisited(this)
3410 Перебор — for (const UReplicationGraphNode* Node : AllChildNodes)
3412   Вызывает Node->DoCollectActorRepListStats(StatsCollector)
```

<a id="sym-721334"></a>

## FStreamingLevelActorListCollection::AddActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3417 · function

```
void FStreamingLevelActorListCollection::AddActor(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 3417–3431

```
3419 Объявляет — FStreamingLevelActors* Item = StreamingLevelLists.FindByKey(ActorInfo.StreamingLevelName);
3420 Если (!Item)
3422   Записывает в Item значение &StreamingLevelLists.Emplace_GetRef(ActorInfo.StreamingLevelName)
3425 Если (CVar_RepGraph_Verify)
3427   Вызывает ensureMsgf(Item->ReplicationActorList.Contains(ActorInfo.Actor) == false, TEXT("%s being added to a list twice! Streaming level: %s"), *GetActorRepListTypeDebugString(ActorInfo.Actor), *ActorInfo.StreamingLevelName.ToString() )
3430 Вызывает Item->ReplicationActorList.Add(ActorInfo.Actor)
```

<a id="sym-721335"></a>

## FStreamingLevelActorListCollection::RemoveActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3433 · function

```
bool FStreamingLevelActorListCollection::RemoveActor(const FNewReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound,UObject * Outer)
```

AST · строки 3433–3454

```
3435 Объявляет — bool bRemovedSomething = false;
3436 Перебор — for (FStreamingLevelActors& StreamingList : StreamingLevelLists)
3438   Если (StreamingList.StreamingLevelName == ActorInfo.StreamingLevelName)
3440     Записывает в bRemovedSomething значение StreamingList.ReplicationActorList.RemoveSlow(ActorInfo.Actor)
3441     Если (!bRemovedSomething && bWarnIfNotFound)
3443       Вызывает UE_LOGF(LogReplicationGraph, Warning, "Attempted to remove %ls from list %ls but it was not found. (StreamingLevelName == %ls)", *GetActorRepListTypeDebugString(ActorInfo.Actor), *GetPathNameSafe(Outer), *ActorInfo.StreamingLevelName.ToString() )
3446     Если (CVar_RepGraph_Verify)
3448       Вызывает ensureMsgf(StreamingList.ReplicationActorList.Contains(ActorInfo.Actor) == false, TEXT("Actor %s is still in list after removal. Streaming Level: %s"), *GetActorRepListTypeDebugString(ActorInfo.Actor), *GetPathNameSafe(Outer))
3450     Выходит из ближайшего цикла или switch — break;
3453 Возвращает bRemovedSomething
```

<a id="sym-721336"></a>

## FStreamingLevelActorListCollection::RemoveActorFast

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3456 · function

```
bool FStreamingLevelActorListCollection::RemoveActorFast(const FNewReplicatedActorInfo & ActorInfo,UObject * Outer)
```

AST · строки 3456–3468

```
3458 Объявляет — bool bRemovedSomething = false;
3459 Перебор — for (FStreamingLevelActors& StreamingList : StreamingLevelLists)
3461   Если (StreamingList.StreamingLevelName == ActorInfo.StreamingLevelName)
3463     Записывает в bRemovedSomething значение StreamingList.ReplicationActorList.RemoveFast(ActorInfo.Actor)
3464     Выходит из ближайшего цикла или switch — break;
3467 Возвращает bRemovedSomething
```

<a id="sym-721337"></a>

## FStreamingLevelActorListCollection::RemoveActorFromLevelFast

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3470 · function

```
bool FStreamingLevelActorListCollection::RemoveActorFromLevelFast(AActor * Actor,FName LevelName)
```

AST · строки 3470–3482

```
3472 Объявляет — bool bRemovedSomething = false;
3473 Перебор — for (FStreamingLevelActors& StreamingList : StreamingLevelLists)
3475   Если (StreamingList.StreamingLevelName == LevelName)
3477     Записывает в bRemovedSomething значение StreamingList.ReplicationActorList.RemoveFast(Actor)
3478     Выходит из ближайшего цикла или switch — break;
3481 Возвращает bRemovedSomething
```

<a id="sym-721338"></a>

## FStreamingLevelActorListCollection::Reset

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3484 · function

```
void FStreamingLevelActorListCollection::Reset()
```

AST · строки 3484–3490

```
3486 Перебор — for (FStreamingLevelActors& StreamingList : StreamingLevelLists)
3488   Вызывает StreamingList.ReplicationActorList.Reset()
```

<a id="sym-721339"></a>

## FStreamingLevelActorListCollection::Gather

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3492 · function

```
void FStreamingLevelActorListCollection::Gather(const FConnectionGatherActorListParameters & Params) const
```

AST · строки 3492–3505

```
3494 Перебор — for (const FStreamingLevelActors& StreamingList : StreamingLevelLists)
3496   Если (Params.CheckClientVisibilityForLevel(StreamingList.StreamingLevelName))
3498     Вызывает Params.OutGatheredReplicationLists.AddReplicationActorList(StreamingList.ReplicationActorList)
3500   Иначе
3502     Вызывает UE_LOGF(LogReplicationGraph, Verbose, "Level Not Loaded %ls. (Client has %d levels loaded)", *StreamingList.StreamingLevelName.ToString(), Params.ClientVisibleLevelNamesRef.Num())
```

<a id="sym-721340"></a>

## FStreamingLevelActorListCollection::Gather

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3507 · function

```
void FStreamingLevelActorListCollection::Gather(const UNetReplicationGraphConnection & ConnectionManager,FGatheredReplicationActorLists & OutGatheredList) const
```

AST · строки 3507–3518

```
3509 Объявляет — const TSet<FName>& ClientLevelNames = ConnectionManager.GetCachedClientVisibleLevelNames();
3511 Перебор — for (const FStreamingLevelActors& StreamingList : StreamingLevelLists)
3513   Если (ClientLevelNames.Contains(StreamingList.StreamingLevelName))
3515     Вызывает OutGatheredList.AddReplicationActorList(StreamingList.ReplicationActorList)
```

<a id="sym-721341"></a>

## FStreamingLevelActorListCollection::AppendAllLists

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3520 · function

```
void FStreamingLevelActorListCollection::AppendAllLists(FGatheredReplicationActorLists & OutGatheredList) const
```

AST · строки 3520–3526

```
3522 Перебор — for (const FStreamingLevelActors& StreamingList : StreamingLevelLists)
3524   Вызывает OutGatheredList.AddReplicationActorList(StreamingList.ReplicationActorList)
```

<a id="sym-721342"></a>

## FStreamingLevelActorListCollection::Contains

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3528 · function

```
bool FStreamingLevelActorListCollection::Contains(const FNewReplicatedActorInfo & ActorInfo) const
```

AST · строки 3528–3539

```
3530 Перебор — for (const FStreamingLevelActors& StreamingList : StreamingLevelLists)
3532   Если (StreamingList.StreamingLevelName == ActorInfo.StreamingLevelName)
3534     Возвращает StreamingList.ReplicationActorList.Contains(ActorInfo.Actor)
3538 Возвращает false
```

<a id="sym-721343"></a>

## FStreamingLevelActorListCollection::DeepCopyFrom

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3541 · function

```
void FStreamingLevelActorListCollection::DeepCopyFrom(const FStreamingLevelActorListCollection & Source)
```

AST · строки 3541–3553

```
3543 Вызывает StreamingLevelLists.Reset()
3544 Перебор — for (const FStreamingLevelActors& StreamingLevel : Source.StreamingLevelLists)
3546   Если (StreamingLevel.ReplicationActorList.Num() > 0)
3548     Объявляет — FStreamingLevelActors& NewStreamingLevel = StreamingLevelLists.Emplace_GetRef(StreamingLevel.StreamingLevelName);
3549     Вызывает NewStreamingLevel.ReplicationActorList.CopyContentsFrom(StreamingLevel.ReplicationActorList)
3550     Вызывает ensure(NewStreamingLevel.ReplicationActorList.Num() == StreamingLevel.ReplicationActorList.Num())
```

<a id="sym-721344"></a>

## FStreamingLevelActorListCollection::GetAll_Debug

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3555 · function

```
void FStreamingLevelActorListCollection::GetAll_Debug(TArray<FActorRepListType> & OutArray) const
```

AST · строки 3555–3561

```
3557 Перебор — for (const FStreamingLevelActors& StreamingLevel : StreamingLevelLists)
3559   Вызывает StreamingLevel.ReplicationActorList.AppendToTArray(OutArray)
```

<a id="sym-721345"></a>

## FStreamingLevelActorListCollection::Log

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3563 · function

```
void FStreamingLevelActorListCollection::Log(FReplicationGraphDebugInfo & DebugInfo) const
```

AST · строки 3563–3569

```
3565 Перебор — for (const FStreamingLevelActors& StreamingLevelList : StreamingLevelLists)
3567   Вызывает LogActorRepList(DebugInfo, StreamingLevelList.StreamingLevelName.ToString(), StreamingLevelList.ReplicationActorList)
```

<a id="sym-721346"></a>

## FStreamingLevelActorListCollection::TearDown

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3571 · function

```
void FStreamingLevelActorListCollection::TearDown()
```

AST · строки 3571–3579

```
3573 Перебор — for (FStreamingLevelActors& StreamingLevelList : StreamingLevelLists)
3575   Вызывает StreamingLevelList.ReplicationActorList.TearDown()
3578 Вызывает StreamingLevelLists.Empty()
```

<a id="sym-721347"></a>

## UReplicationGraphNode_ActorList::Serialize

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3583 · function

```
void UReplicationGraphNode_ActorList::Serialize(FArchive & Ar)
```

AST · строки 3583–3594

```
3585 Вызывает Super::Serialize(Ar)
3587 Если (Ar.IsCountingMemory())
3589   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UReplicationGraphNode_ActorList::Serialize")
3591   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ReplicationActorList", ReplicationActorList.CountBytes(Ar))
3592   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("StreamingLevelCollection", StreamingLevelCollection.CountBytes(Ar))
```

<a id="sym-721348"></a>

## UReplicationGraphNode_ActorList::NotifyAddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3596 · function

```
void UReplicationGraphNode_ActorList::NotifyAddNetworkActor(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 3596–3613

```
3598 Вызывает UE_CLOGF(CVar_RepGraph_LogActorAdd>0, LogReplicationGraph, Display, "UReplicationGraphNode_ActorList::NotifyAddNetworkActor %ls on %ls.", *ActorInfo.Actor->GetFullName(), *GetPathName())
3600 Если (ActorInfo.StreamingLevelName == NAME_None)
3602   Если (CVar_RepGraph_Verify)
3604     Вызывает ensureMsgf(ReplicationActorList.Contains(ActorInfo.Actor) == false, TEXT("%s being added to %s twice!"), *GetActorRepListTypeDebugString(ActorInfo.Actor), *GetPathName())
3607   Вызывает ReplicationActorList.Add(ActorInfo.Actor)
3609 Иначе
3611   Вызывает StreamingLevelCollection.AddActor(ActorInfo)
```

<a id="sym-721349"></a>

## UReplicationGraphNode_ActorList::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3615 · function

```
bool UReplicationGraphNode_ActorList::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound)
```

AST · строки 3615–3638

```
3617 Вызывает UE_CLOGF(CVar_RepGraph_LogActorRemove>0, LogReplicationGraph, Display, "UReplicationGraphNode_ActorList::NotifyRemoveNetworkActor %ls on %ls.", *ActorInfo.Actor->GetFullName(), *GetPathName())
3619 Объявляет — bool bRemovedSomething = false;
3621 Если (ActorInfo.StreamingLevelName == NAME_None)
3623   Записывает в bRemovedSomething значение ReplicationActorList.RemoveSlow(ActorInfo.Actor)
3625   Вызывает UE_CLOGF(!bRemovedSomething && bWarnIfNotFound, LogReplicationGraph, Warning, "Attempted to remove %ls from list %ls but it was not found. (StreamingLevelName == NAME_None)", *GetActorRepListTypeDebugString(ActorInfo.Actor), *GetFullName())
3627   Если (CVar_RepGraph_Verify)
3629     Вызывает ensureMsgf(ReplicationActorList.Contains(ActorInfo.Actor) == false, TEXT("Actor %s is still in %s after removal"), *GetActorRepListTypeDebugString(ActorInfo.Actor), *GetPathName())
3632 Иначе
3634   Записывает в bRemovedSomething значение StreamingLevelCollection.RemoveActor(ActorInfo, bWarnIfNotFound, this)
3637 Возвращает bRemovedSomething
```

<a id="sym-721350"></a>

## UReplicationGraphNode_ActorList::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3640 · function

```
bool UReplicationGraphNode_ActorList::NotifyActorRenamed(const FRenamedReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound)
```

AST · строки 3640–3649

```
3642 Объявляет — const bool bRemovedSomething = NotifyRemoveNetworkActor(ActorInfo.OldActorInfo, bWarnIfNotFound);
3643 Если (bRemovedSomething)
3645   Вызывает NotifyAddNetworkActor(ActorInfo.NewActorInfo)
3648 Возвращает bRemovedSomething
```

<a id="sym-721351"></a>

## UReplicationGraphNode_ActorList::RemoveNetworkActorFast

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3652 · function

```
bool UReplicationGraphNode_ActorList::RemoveNetworkActorFast(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 3652–3662

```
3654 Если (ActorInfo.StreamingLevelName == NAME_None)
3656   Возвращает ReplicationActorList.RemoveFast(ActorInfo.Actor)
3658 Иначе
3660   Возвращает StreamingLevelCollection.RemoveActorFast(ActorInfo, this)
```

<a id="sym-721352"></a>

## UReplicationGraphNode_ActorList::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3664 · function

```
void UReplicationGraphNode_ActorList::NotifyResetAllNetworkActors()
```

AST · строки 3664–3672

```
3666 Вызывает ReplicationActorList.Reset()
3667 Вызывает StreamingLevelCollection.Reset()
3668 Перебор — for (UReplicationGraphNode* ChildNode : AllChildNodes)
3670   Вызывает ChildNode->NotifyResetAllNetworkActors()
```

<a id="sym-721353"></a>

## UReplicationGraphNode_ActorList::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3674 · function

```
void UReplicationGraphNode_ActorList::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

AST · строки 3674–3682

```
3676 Вызывает Params.OutGatheredReplicationLists.AddReplicationActorList(ReplicationActorList)
3677 Вызывает StreamingLevelCollection.Gather(Params)
3678 Перебор — for (UReplicationGraphNode* ChildNode : AllChildNodes)
3680   Вызывает ChildNode->GatherActorListsForConnection(Params)
```

<a id="sym-721354"></a>

## UReplicationGraphNode_ActorList::DeepCopyActorListsFrom

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3684 · function

```
void UReplicationGraphNode_ActorList::DeepCopyActorListsFrom(const UReplicationGraphNode_ActorList * Source)
```

AST · строки 3684–3692

```
3686 Если (Source->ReplicationActorList.Num() > 0)
3688   Вызывает ReplicationActorList.CopyContentsFrom(Source->ReplicationActorList)
3691 Вызывает StreamingLevelCollection.DeepCopyFrom(Source->StreamingLevelCollection)
```

<a id="sym-721355"></a>

## UReplicationGraphNode_ActorList::GetAllActorsInNode_Debugging

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3694 · function

```
void UReplicationGraphNode_ActorList::GetAllActorsInNode_Debugging(TArray<FActorRepListType> & OutArray) const
```

AST · строки 3694–3702

```
3696 Вызывает ReplicationActorList.AppendToTArray(OutArray)
3697 Вызывает StreamingLevelCollection.GetAll_Debug(OutArray)
3698 Перебор — for (UReplicationGraphNode* ChildNode : AllChildNodes)
3700   Вызывает ChildNode->GetAllActorsInNode_Debugging(OutArray)
```

<a id="sym-721356"></a>

## UReplicationGraphNode_ActorList::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3704 · function

```
void UReplicationGraphNode_ActorList::VerifyActorReferencesInternal()
```

AST · строки 3704–3720

```
3706 Вызывает Super::VerifyActorReferencesInternal()
3708 Перебор — for (const FActorRepListType& Actor : ReplicationActorList)
3710   Вызывает VerifyActorReference(Actor)
3713 Перебор — for (const FStreamingLevelActorListCollection::FStreamingLevelActors& Item : StreamingLevelCollection.StreamingLevelLists)
3715   Перебор — for (const FActorRepListType& Actor : Item.ReplicationActorList)
3717     Вызывает VerifyActorReference(Actor)
```

<a id="sym-721357"></a>

## UReplicationGraphNode_ActorList::TearDown

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3722 · function

```
void UReplicationGraphNode_ActorList::TearDown()
```

AST · строки 3722–3728

```
3724 Вызывает Super::TearDown()
3726 Вызывает ReplicationActorList.TearDown()
3727 Вызывает StreamingLevelCollection.TearDown()
```

<a id="sym-721358"></a>

## UReplicationGraphNode_ActorList::OnCollectActorRepListStats

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3730 · function

```
void UReplicationGraphNode_ActorList::OnCollectActorRepListStats(FActorRepListStatCollector & StatsCollector) const
```

AST · строки 3730–3736

```
3732 Вызывает StatsCollector.VisitRepList(this, ReplicationActorList)
3733 Вызывает StatsCollector.VisitStreamingLevelCollection(this, StreamingLevelCollection)
3735 Вызывает Super::OnCollectActorRepListStats(StatsCollector)
```

<a id="sym-721359"></a>

## UReplicationGraphNode_ActorList::LogNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3738 · function

```
void UReplicationGraphNode_ActorList::LogNode(FReplicationGraphDebugInfo & DebugInfo,const FString & NodeName) const
```

AST · строки 3738–3752

```
3740 Вызывает DebugInfo.Log(NodeName)
3741 Вызывает DebugInfo.PushIndent()
3743 Вызывает LogActorList(DebugInfo)
3745 Перебор — for (UReplicationGraphNode* ChildNode : AllChildNodes)
3747   Вызывает DebugInfo.PushIndent()
3748   Вызывает ChildNode->LogNode(DebugInfo, FString::Printf(TEXT("Child: %s"), *ChildNode->GetName()))
3749   Вызывает DebugInfo.PopIndent()
3751 Вызывает DebugInfo.PopIndent()
```

<a id="sym-721360"></a>

## UReplicationGraphNode_ActorList::LogActorList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3754 · function

```
void UReplicationGraphNode_ActorList::LogActorList(FReplicationGraphDebugInfo & DebugInfo) const
```

AST · строки 3754–3758

```
3756 Вызывает LogActorRepList(DebugInfo, TEXT("World"), ReplicationActorList)
3757 Вызывает StreamingLevelCollection.Log(DebugInfo)
```

<a id="sym-721361"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::Serialize

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3765 · function

```
void UReplicationGraphNode_ActorListFrequencyBuckets::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 3765–3786

```
3767 Вызывает Super::Serialize(Ar)
3769 Если (Ar.IsCountingMemory())
3771   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UReplicationGraphNode_ActorListFrequencyBuckets::Serialize")
3772   Если (Settings.IsValid())
3774     Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("Settings", Settings->CountBytes(Ar))
3777   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("NonStreamingCollection", NonStreamingCollection.CountBytes(Ar)
3779   Перебор — for (const FActorRepListRefView& RepList : NonStreamingCollection)
3781     Вызывает RepList.CountBytes(Ar)
3783   Фрагмент с неоднозначным синтаксисом — )
3783   Операция — ;
3784   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("StreamingLevelCollection", StreamingLevelCollection.CountBytes(Ar))
```

<a id="sym-721362"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::NotifyAddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3788 · function

```
void UReplicationGraphNode_ActorListFrequencyBuckets::NotifyAddNetworkActor(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 3788–3820

```
3790 Вызывает UE_CLOGF(CVar_RepGraph_LogActorAdd>0, LogReplicationGraph, Display, "UReplicationGraphNode_ActorListFrequencyBuckets::NotifyAddNetworkActor %ls on %ls.", *ActorInfo.Actor->GetFullName(), *GetPathName())
3792 Если (ActorInfo.StreamingLevelName == NAME_None)
3795   Объявляет — FActorRepListRefView* BestList = nullptr;
3796   Объявляет — int32 LeastNum = INT_MAX;
3797   Перебор — for (FActorRepListRefView& List : NonStreamingCollection)
3799     Если (List.Num() < LeastNum)
3801       Записывает в BestList значение &List
3802       Записывает в LeastNum значение List.Num()
3805     Если (CVar_RepGraph_Verify)
3807       Вызывает ensureMsgf(List.Contains(ActorInfo.Actor) == false, TEXT("%s being added to %s twice!"), *GetActorRepListTypeDebugString(ActorInfo.Actor), *GetPathName())
3811   Вызывает repCheck(BestList != nullptr)
3812   Вызывает BestList->Add(ActorInfo.Actor)
3813   Операция — TotalNumNonStreamingActors++
3814   Вызывает CheckRebalance()
3816 Иначе
3818   Вызывает StreamingLevelCollection.AddActor(ActorInfo)
```

<a id="sym-721363"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3822 · function

```
bool UReplicationGraphNode_ActorListFrequencyBuckets::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound)
```

AST · строки 3822–3866

```
3824 Вызывает UE_CLOGF(CVar_RepGraph_LogActorRemove>0, LogReplicationGraph, Display, "UReplicationGraphNode_ActorListFrequencyBuckets::NotifyRemoveNetworkActor %ls on %ls.", *ActorInfo.Actor->GetFullName(), *GetPathName())
3826 Объявляет — bool bRemovedSomething = false;
3827 Если (ActorInfo.StreamingLevelName == NAME_None)
3829   Объявляет — bool bFound = false;
3830   Перебор — for (FActorRepListRefView& List : NonStreamingCollection)
3832     Если (List.RemoveSlow(ActorInfo.Actor))
3834       Записывает в bRemovedSomething значение true
3835       Операция — TotalNumNonStreamingActors--
3836       Вызывает CheckRebalance()
3838       Если (!CVar_RepGraph_Verify)
3841         Возвращает bRemovedSomething
3844       Если (bFound)
3847         Вызывает repCheck(CVar_RepGraph_Verify)
3848         Вызывает ensureMsgf(false, TEXT("Actor %s is still in %s after removal"), *GetActorRepListTypeDebugString(ActorInfo.Actor), *GetPathName())
3851       Записывает в bFound значение true
3855   Если (!bFound && bWarnIfNotFound)
3857     Вызывает UE_LOGF(LogReplicationGraph, Warning, "Attempted to remove %ls from list %ls but it was not found. (StreamingLevelName == NAME_None)", *GetActorRepListTypeDebugString(ActorInfo.Actor), *GetFullName())
3860 Иначе
3862   Записывает в bRemovedSomething значение StreamingLevelCollection.RemoveActor(ActorInfo, bWarnIfNotFound, this)
3865 Возвращает bRemovedSomething
```

<a id="sym-721364"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3868 · function

```
bool UReplicationGraphNode_ActorListFrequencyBuckets::NotifyActorRenamed(const FRenamedReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound)
```

AST · строки 3868–3877

```
3870 Объявляет — const bool bRemovedSomething = NotifyRemoveNetworkActor(ActorInfo.OldActorInfo, bWarnIfNotFound);
3871 Если (bRemovedSomething)
3873   Вызывает NotifyAddNetworkActor(ActorInfo.NewActorInfo)
3876 Возвращает bRemovedSomething
```

<a id="sym-721365"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3879 · function

```
void UReplicationGraphNode_ActorListFrequencyBuckets::NotifyResetAllNetworkActors()
```

AST · строки 3879–3887

```
3881 Перебор — for (FActorRepListRefView& List : NonStreamingCollection)
3883   Вызывает List.Reset()
3885 Вызывает StreamingLevelCollection.Reset()
3886 Записывает в TotalNumNonStreamingActors значение 0
```

<a id="sym-721366"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3889 · function

```
void UReplicationGraphNode_ActorListFrequencyBuckets::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

AST · строки 3889–3924

```
3891 Ветка препроцессора — #if WITH_SERVER_CODE
3892   Объявляет — const FSettings& MySettings = GetSettings();
3893   Объявляет — const uint32 ReplicationFrameNum = Params.ReplicationFrameNum;
3894   Если (MySettings.EnableFastPath)
3897     Объявляет — const int32 DefaultReplicationIdx = (ReplicationFrameNum % NonStreamingCollection.Num());
3898     Цикл — for (int32 idx = 0; idx < NonStreamingCollection.Num(); ++idx)
3900       Если (DefaultReplicationIdx == idx)
3903         Вызывает Params.OutGatheredReplicationLists.AddReplicationActorList(NonStreamingCollection[idx], EActorRepListTypeFlags::Default)
3905       Иначе
3908         Если (ReplicationFrameNum % MySettings.FastPathFrameModulo == 0)
3910           Вызывает Params.OutGatheredReplicationLists.AddReplicationActorList(NonStreamingCollection[idx], EActorRepListTypeFlags::FastShared)
3915   Иначе
3918     Объявляет — const int32 idx = Params.ReplicationFrameNum % NonStreamingCollection.Num();
3919     Вызывает Params.OutGatheredReplicationLists.AddReplicationActorList(NonStreamingCollection[idx])
3922   Вызывает StreamingLevelCollection.Gather(Params)
```

<a id="sym-721367"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::SetNonStreamingCollectionSize

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3926 · function

```
void UReplicationGraphNode_ActorListFrequencyBuckets::SetNonStreamingCollectionSize(const int32 NewSize)
```

AST · строки 3926–3949

```
3929 Объявляет — static TArray<FActorRepListType> FullList;
3930 Вызывает FullList.Reset()
3932 Перебор — for (FActorRepListRefView& List : NonStreamingCollection)
3934   Вызывает List.AppendToTArray(FullList)
3938 Вызывает NonStreamingCollection.SetNum(NewSize)
3939 Перебор — for (FActorRepListRefView& List : NonStreamingCollection)
3941   Вызывает List.Reset(GetSettings().ListSize)
3945 Цикл — for (int32 idx=0; idx < FullList.Num(); ++idx)
3947   Вызывает NonStreamingCollection[idx % NewSize].Add( FullList[idx] )
```

<a id="sym-721368"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::CheckRebalance

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3951 · function

```
void UReplicationGraphNode_ActorListFrequencyBuckets::CheckRebalance()
```

AST · строки 3951–3971

```
3953 Объявляет — const int32 CurrentNumBuckets = NonStreamingCollection.Num();
3954 Объявляет — int32 DesiredNumBuckets = CurrentNumBuckets;
3956 Перебор — for (const FSettings::FBucketThresholds& Threshold : GetSettings().BucketThresholds)
3958   Если (TotalNumNonStreamingActors <= Threshold.MaxActors)
3960     Записывает в DesiredNumBuckets значение Threshold.NumBuckets
3961     Выходит из ближайшего цикла или switch — break;
3965 Если (DesiredNumBuckets != CurrentNumBuckets)
3968   Вызывает SetNonStreamingCollectionSize(DesiredNumBuckets)
```

<a id="sym-721369"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::GetAllActorsInNode_Debugging

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3973 · function

```
void UReplicationGraphNode_ActorListFrequencyBuckets::GetAllActorsInNode_Debugging(TArray<FActorRepListType> & OutArray) const
```

AST · строки 3973–3984

```
3975 Перебор — for (const FActorRepListRefView& List : NonStreamingCollection)
3977   Вызывает List.AppendToTArray(OutArray)
3979 Вызывает StreamingLevelCollection.GetAll_Debug(OutArray)
3980 Перебор — for (UReplicationGraphNode* ChildNode : AllChildNodes)
3982   Вызывает ChildNode->GetAllActorsInNode_Debugging(OutArray)
```

<a id="sym-721370"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 3986 · function

```
void UReplicationGraphNode_ActorListFrequencyBuckets::VerifyActorReferencesInternal()
```

AST · строки 3986–4005

```
3988 Вызывает Super::VerifyActorReferencesInternal()
3990 Перебор — for (const FActorRepListRefView& List : NonStreamingCollection)
3992   Перебор — for (const FActorRepListType& Actor : List)
3994     Вызывает VerifyActorReference(Actor)
3998 Перебор — for (const auto& List : StreamingLevelCollection.StreamingLevelLists)
4000   Перебор — for (const auto& Actor : List.ReplicationActorList)
4002     Вызывает VerifyActorReference(Actor)
```

<a id="sym-721371"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::OnCollectActorRepListStats

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4007 · function

```
void UReplicationGraphNode_ActorListFrequencyBuckets::OnCollectActorRepListStats(FActorRepListStatCollector & StatsCollector) const
```

AST · строки 4007–4016

```
4009 Перебор — for (const FActorRepListRefView& List : NonStreamingCollection)
4011   Вызывает StatsCollector.VisitRepList(this, List)
4013 Вызывает StatsCollector.VisitStreamingLevelCollection(this, StreamingLevelCollection)
4015 Вызывает Super::OnCollectActorRepListStats(StatsCollector)
```

<a id="sym-721372"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::LogNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4018 · function

```
void UReplicationGraphNode_ActorListFrequencyBuckets::LogNode(FReplicationGraphDebugInfo & DebugInfo,const FString & NodeName) const
```

AST · строки 4018–4030

```
4020 Вызывает DebugInfo.Log(NodeName)
4021 Вызывает DebugInfo.PushIndent()
4022 Объявляет — int32 i=0;
4024 Перебор — for (const FActorRepListRefView& List : NonStreamingCollection)
4026   Вызывает LogActorRepList(DebugInfo, FString::Printf(TEXT("World Bucket %d"), ++i), List)
4028 Вызывает StreamingLevelCollection.Log(DebugInfo)
4029 Вызывает DebugInfo.PopIndent()
```

<a id="sym-721373"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::TearDown

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4032 · function

```
void UReplicationGraphNode_ActorListFrequencyBuckets::TearDown()
```

AST · строки 4032–4041

```
4034 Вызывает Super::TearDown()
4036 Перебор — for (FActorRepListRefView& List : NonStreamingCollection)
4038   Вызывает List.TearDown()
4040 Вызывает StreamingLevelCollection.TearDown()
```

<a id="sym-721374"></a>

## DefaultSpatializationZones

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4068 · function

```
TArray<UReplicationGraphNode_DynamicSpatialFrequency::FSpatializationZone> & DefaultSpatializationZones()
```

Границы Ctags · строки 4068–4080

```
4070 Объявляет — static TArray<UReplicationGraphNode_DynamicSpatialFrequency::FSpatializationZone> Zones;
4071 Вызывает Zones.Reset()
4075 Вызывает Zones.Emplace( 0.00f, 0.05f, 0.10f, 1.f, 1.f, 0.f, 0.f, RepGraphDynamicSpatialFrequency::AssumedTickRate)
4076 Вызывает Zones.Emplace( 0.71f, 0.05f, 0.10f, 1.f, 1.f, 0.f, 0.f, RepGraphDynamicSpatialFrequency::AssumedTickRate)
4077 Вызывает Zones.Emplace( 1.00f, 0.10f, 0.50f, 5.f, 1.f, 20.f, 10.f, RepGraphDynamicSpatialFrequency::AssumedTickRate)
4079 Возвращает Zones
```

<a id="sym-721375"></a>

## DefaultSpatializationZones_NoFastShared

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4082 · function

```
TArray<UReplicationGraphNode_DynamicSpatialFrequency::FSpatializationZone> & DefaultSpatializationZones_NoFastShared()
```

Границы Ctags · строки 4082–4094

```
4084 Объявляет — static TArray<UReplicationGraphNode_DynamicSpatialFrequency::FSpatializationZone> Zones;
4085 Вызывает Zones.Reset()
4089 Вызывает Zones.Emplace( 0.00f, 0.05f, 0.10f, 5.f, 1.f, 0.f, 0.f, RepGraphDynamicSpatialFrequency::AssumedTickRate)
4090 Вызывает Zones.Emplace( 0.71f, 0.05f, 0.10f, 10.f, 5.f, 0.f, 0.f, RepGraphDynamicSpatialFrequency::AssumedTickRate)
4091 Вызывает Zones.Emplace( 1.00f, 0.10f, 0.50f, 20.f, 5.f, 0.f, 0.f, RepGraphDynamicSpatialFrequency::AssumedTickRate)
4093 Возвращает Zones
```

<a id="sym-721376"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::DefaultSettings

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4096 · prototype

```
UReplicationGraphNode_DynamicSpatialFrequency::FSettings UReplicationGraphNode_DynamicSpatialFrequency::DefaultSettings(DefaultSpatializationZones (),DefaultSpatializationZones_NoFastShared (),RepGraphDynamicSpatialFrequency::BitsPerFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-721377"></a>

## __anon6ee3c26b0602

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4099 · function

```
__anon6ee3c26b0602()
```

Лямбда AST · строки 4099–4101

```
4098 Захват лямбды — []
4100 Операция — new (&UReplicationGraphNode_DynamicSpatialFrequency::DefaultSettings) UReplicationGraphNode_DynamicSpatialFrequency::FSettings(DefaultSpatializationZones(), DefaultSpatializationZones_NoFastShared(), RepGraphDynamicSpatialFrequency::BitsPerFrame )
```

<a id="sym-721378"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::UReplicationGraphNode_DynamicSpatialFrequency

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4103 · function

```
UReplicationGraphNode_DynamicSpatialFrequency::UReplicationGraphNode_DynamicSpatialFrequency()
```

AST · строки 4103–4106

```
4105 Записывает в CSVStatName значение "DynamicSpatialFrequencyGatherPrioritize"
```

<a id="sym-721379"></a>

## ReplicatesEveryFrame

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4114 · function

```
bool ReplicatesEveryFrame(const FConnectionReplicationActorInfo & ConnectionInfo,const bool CheckFastPath)
```

AST · строки 4114–4117

```
4116 Возвращает !(ConnectionInfo.ReplicationPeriodFrame > 1 && (!CheckFastPath || ConnectionInfo.FastPath_ReplicationPeriodFrame > 1))
```

<a id="sym-721380"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4119 · function

```
void UReplicationGraphNode_DynamicSpatialFrequency::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

AST · строки 4119–4305

```
4121 Ветка препроцессора — #if WITH_SERVER_CODE
4122   Вызывает repCheck(GraphGlobals.IsValid())
4124   Объявляет — UReplicationGraph* RepGraph = GraphGlobals->ReplicationGraph;
4125   Вызывает repCheck(RepGraph)
4126   Вызывает repCheck(GraphGlobals->GlobalActorReplicationInfoMap)
4128   Объявляет — FGlobalActorReplicationInfoMap& GlobalMap = *GraphGlobals->GlobalActorReplicationInfoMap;
4129   Объявляет — UNetConnection* NetConnection = Params.ConnectionManager.NetConnection;
4130   Объявляет — FPerConnectionActorInfoMap& ConnectionActorInfoMap = Params.ConnectionManager.ActorInfoMap;
4131   Объявляет — const int32 FrameNum = Params.ReplicationFrameNum;
4132   Объявляет — int32 TotalNumActorsExpectedNextFrame = 0;
4133   Объявляет — int32& QueuedBits = NetConnection->QueuedBits;
4135   Объявляет — FSettings& MySettings = GetSettings();
4137   Объявляет — const int32 MaxNearestActors = MySettings.MaxNearestActors;
4140   Вызывает SortedReplicationList.Reset()
4141   Записывает в NumExpectedReplicationsThisFrame значение 0
4142   Записывает в NumExpectedReplicationsNextFrame значение 0
4144   Объявляет — bool DoFullGather = true;
4147   Ветка препроцессора — #if CSV_PROFILER_STATS
4148     Объявляет — FScopedCsvStatExclusive ScopedStat(CSVStatName);
4154   Если (MaxNearestActors >= 0 && !NetConnection->IsReplay())
4156     Объявляет — int32 PossibleNumActors = ReplicationActorList.Num();
4156     Операция — ;
4159     Перебор — for (const FStreamingLevelActorListCollection::FStreamingLevelActors& StreamingList : StreamingLevelCollection.StreamingLevelLists)
4161       Если (Params.CheckClientVisibilityForLevel(StreamingList.StreamingLevelName))
4163         Обновляет PossibleNumActors операцией += с StreamingList.ReplicationActorList.Num()
4167     Если (PossibleNumActors > MaxNearestActors)
4171       Вызывает QUICK_SCOPE_CYCLE_COUNTER(REPGRAPH_DynamicSpatialFrequency_Gather_WithCap)
4173       Записывает в DoFullGather значение false
4176       Вызывает GatherActors_DistanceOnly(ReplicationActorList, GlobalMap, ConnectionActorInfoMap, Params)
4178       Перебор — for (const FStreamingLevelActorListCollection::FStreamingLevelActors& StreamingList : StreamingLevelCollection.StreamingLevelLists)
4180         Если (Params.CheckClientVisibilityForLevel(StreamingList.StreamingLevelName))
4182           Вызывает GatherActors_DistanceOnly(StreamingList.ReplicationActorList, GlobalMap, ConnectionActorInfoMap, Params)
4186       Вызывает ensure(PossibleNumActors == SortedReplicationList.Num())
4189       Вызывает SortedReplicationList.Sort()
4190       Вызывает SortedReplicationList.SetNum(MaxNearestActors, EAllowShrinking::No)
4193       Цикл — for (int32 idx = SortedReplicationList.Num()-1; idx >= 0; --idx)
4195         Объявляет — FDynamicSpatialFrequency_SortedItem& Item = SortedReplicationList[idx];
4196         Объявляет — AActor* Actor = Item.Actor;
4197         Объявляет — FGlobalActorReplicationInfo& GlobalInfo = *Item.GlobalInfo;
4199         Вызывает CalcFrequencyForActor(Actor, RepGraph, Params.ConnectionManager, GlobalInfo, ConnectionActorInfoMap, MySettings, Params.Viewers, FrameNum, idx)
4202       Вызывает SortedReplicationList.Sort()
4209   Если (DoFullGather)
4212     Вызывает QUICK_SCOPE_CYCLE_COUNTER(REPGRAPH_DynamicSpatialFrequency_Gather)
4214     Вызывает GatherActors(ReplicationActorList, GlobalMap, ConnectionActorInfoMap, Params, NetConnection)
4216     Перебор — for (const FStreamingLevelActorListCollection::FStreamingLevelActors& StreamingList : StreamingLevelCollection.StreamingLevelLists)
4218       Если (Params.CheckClientVisibilityForLevel(StreamingList.StreamingLevelName))
4220         Вызывает GatherActors(StreamingList.ReplicationActorList, GlobalMap, ConnectionActorInfoMap, Params, NetConnection)
4224     Вызывает SortedReplicationList.Sort()
4231   Вызывает QUICK_SCOPE_CYCLE_COUNTER(REPGRAPH_DynamicSpatialFrequency_Replicate)
4233   Объявляет — const int64 MaxBits = MySettings.MaxBitsPerFrame;
4234   Объявляет — int64 BitsWritten = 0;
4239   Объявляет — int32 OpportunisticLoadBalanceQuota = (NumExpectedReplicationsThisFrame - NumExpectedReplicationsNextFrame) >> 1;
4241   Перебор — for (const FDynamicSpatialFrequency_SortedItem& Item : SortedReplicationList)
4243     Объявляет — AActor* Actor = Item.Actor;
4244     Объявляет — FGlobalActorReplicationInfo& GlobalInfo = *Item.GlobalInfo;
4245     Объявляет — FConnectionReplicationActorInfo& ConnectionInfo = *Item.ConnectionInfo;
4247     Если (!Actor || IsActorValidForReplication(Actor) == false)
4249       Переходит к следующей итерации — continue;
4253     Если (RepGraphConditionalActorBreakpoint(Actor, NetConnection))
4255       Вызывает UE_LOGF(LogReplicationGraph, Display, "UReplicationGraphNode_DynamicSpatialFrequency_Connection Replication: %ls", *Actor->GetName())
4258     Если (UNLIKELY(ConnectionInfo.bTearOff))
4260       Переходит к следующей итерации — continue;
4263     Если (CVar_RepGraph_DynamicSpatialFrequency_OpportunisticLoadBalance && OpportunisticLoadBalanceQuota > 0 && Item.FramesTillReplicate == 0 && !ReplicatesEveryFrame(ConnectionInfo, Item.EnableFastPath))
4266       Операция — OpportunisticLoadBalanceQuota--
4267       Переходит к следующей итерации — continue;
4274     Если (ReadyForNextReplication(ConnectionInfo, GlobalInfo, FrameNum))
4276       Обновляет BitsWritten операцией += с RepGraph->ReplicateSingleActor(Actor, ConnectionInfo, GlobalInfo, ConnectionActorInfoMap, Params.ConnectionManager, FrameNum)
4277       Записывает в ConnectionInfo.FastPath_LastRepFrameNum значение FrameNum
4284     Иначе
4284       Если (Item.EnableFastPath && ReadyForNextReplication_FastPath(ConnectionInfo, GlobalInfo, FrameNum))
4286         Объявляет — const int32 FastSharedBits = IntCastChecked<int32>(RepGraph->ReplicateSingleActor_FastShared(Actor, ConnectionInfo, GlobalInfo, Params.ConnectionManager, FrameNum));
4287         Обновляет QueuedBits операцией -= с FastSharedBits
4288         Обновляет BitsWritten операцией += с FastSharedBits
4292     Если (BitsWritten > MaxBits && CVar_RepGraph_DynamicSpatialFrequency_UncapBandwidth == 0)
4294       Вызывает Params.ConnectionManager.NotifyDSFNodeSaturated(this)
4295       Выходит из ближайшего цикла или switch — break;
4299   Если (CVar_RepGraph_DynamicSpatialFrequency_UncapBandwidth > 0)
4301     Вызывает UE_LOGF(LogReplicationGraph, Warning, "Uncapped bandwidth usage of UReplicationGraphNode_DynamicSpatialFrequency = %lld bits -> %lld bytes -> %.2f KBytes/sec", BitsWritten, (BitsWritten+7) >> 3, ((float)((BitsWritten+7)>>3)/1024.f) * ((float)GraphGlobals->ReplicationGraph->NetDriver->GetNetServerMaxTickRate()))
```

<a id="sym-721381"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4307 · function

```
void UReplicationGraphNode_DynamicSpatialFrequency::VerifyActorReferencesInternal()
```

AST · строки 4307–4315

```
4309 Вызывает Super::VerifyActorReferencesInternal()
4311 Перебор — for (const FDynamicSpatialFrequency_SortedItem& Item : SortedReplicationList)
4313   Вызывает VerifyActorReference(Item.Actor)
```

<a id="sym-721382"></a>

## CalcDynamicReplicationPeriod

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4322 · function

```
uint32 CalcDynamicReplicationPeriod(const float FinalPCT,const uint32 MinRepPeriod,const uint32 MaxRepPeriod,uint16 & OutReplicationPeriodFrame,uint32 & OutNextReplicationFrame,const uint32 LastRepFrameNum,const uint32 FrameNum,bool ForFastPath)
```

AST · строки 4322–4351

```
4324 Объявляет — const float PeriodRange = (float)(MaxRepPeriod - MinRepPeriod);
4325 Объявляет — const uint32 ExtraPeriod = (uint32)FMath::CeilToInt(PeriodRange * FinalPCT);
4327 Объявляет — const uint32 FinalPeriod = MinRepPeriod + ExtraPeriod;
4328 Записывает в OutReplicationPeriodFrame значение (uint16)FMath::Clamp<uint32>(FinalPeriod, 1, MAX_uint16)
4330 Объявляет — const uint32 NextRepFrameNum = LastRepFrameNum + OutReplicationPeriodFrame;
4331 Записывает в OutNextReplicationFrame значение NextRepFrameNum
4334 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
4335   Вызывает ensureMsgf(OutReplicationPeriodFrame == FinalPeriod, TEXT("Overflow error when FinalPeriod(%u) was assigned to OutReplicationPeriodFrame(%u). RepPeriod values are probably too big"), FinalPeriod, OutReplicationPeriodFrame)
4337   Если (CVar_RepGraph_DynamicSpatialFrequency_ForceMaxFreq > 0)
4339     Если ((CVar_RepGraph_DynamicSpatialFrequency_ForceMaxFreq == 1 && ForFastPath == 0) || (CVar_RepGraph_DynamicSpatialFrequency_ForceMaxFreq == 2 && ForFastPath == 1) || CVar_RepGraph_DynamicSpatialFrequency_ForceMaxFreq == 3 )
4344       Записывает в OutReplicationPeriodFrame значение 1
4345       Записывает в OutNextReplicationFrame значение FrameNum
4350 Возвращает ExtraPeriod
```

<a id="sym-721383"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4355 · function

```
void UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor(AActor * Actor,UReplicationGraph * RepGraph,UNetConnection * NetConnection,FGlobalActorReplicationInfo & GlobalInfo,FPerConnectionActorInfoMap & ConnectionMap,FSettings & MySettings,const FNetViewerArray & Viewers,const uint32 FrameNum,int32 ExistingItemIndex)
```

AST · строки 4355–4361

```
4357 Ветка препроцессора — #if WITH_SERVER_CODE
4358   Объявляет — UNetReplicationGraphConnection* RepGraphConnection = RepGraph->FindConnectionManager(NetConnection);
4359   Вызывает CalcFrequencyForActor(Actor, RepGraph, *RepGraphConnection, GlobalInfo, ConnectionMap, MySettings, Viewers, FrameNum, ExistingItemIndex)
```

<a id="sym-721384"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4363 · function

```
void UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor(AActor * Actor,UReplicationGraph * RepGraph,const UNetReplicationGraphConnection & RepGraphConnection,FGlobalActorReplicationInfo & GlobalInfo,FPerConnectionActorInfoMap & ConnectionMap,FSettings & MySettings,const FNetViewerArray & Viewers,const uint32 FrameNum,int32 ExistingItemIndex)
```

AST · строки 4363–4563

```
4365 Ветка препроцессора — #if WITH_SERVER_CODE
4366   Объявляет — FConnectionReplicationActorInfo& ConnectionInfo = ConnectionMap.FindOrAdd(Actor);
4368   Объявляет — UNetConnection* NetConnection = RepGraphConnection.NetConnection;
4371   Объявляет — auto RemoveExistingItem = [&ExistingItemIndex, this]() { if (ExistingItemIndex != INDEX_NONE) { SortedReplicationList.RemoveAtSwap(ExistingItemIndex, EAllowShrinking::No); } };
4380   Объявляет — auto AddOrUpdateItem = [&ExistingItemIndex, &RepGraph, &FrameNum, &NetConnection, this](AActor* InActor, int32 InFramesTillReplicate, bool InEnableFastPath, FGlobalActorReplicationInfo* InGlobal, FConnectionReplicationActorInfo* InConnection) { // Update actor close frame number here in case the actor gets skipped in the replication loop RepGraph->UpdateActorChannelCloseFrameNum(InActor, *InConnection, *InGlobal, FrameNum, NetConnection); FDynamicSpatialFrequency_SortedItem* Item = ExistingItemIndex == INDEX_NONE ? &SortedReplicationList[SortedReplicationList.AddUninitialized()] : &SortedReplicationList[ExistingItemIndex]; new (Item) FDynamicSpatialFrequency_SortedItem(InActor, InFramesTillReplicate, InEnableFastPath, InGlobal, InConnection); };
4391   Если (RepGraphConditionalActorBreakpoint(Actor, NetConnection))
4393     Вызывает UE_LOGF(LogReplicationGraph, Display, "UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor: %ls", *Actor->GetName())
4396   Если (ConnectionInfo.bDormantOnConnection)
4398     Вызывает RemoveExistingItem()
4399     Завершает вызов без значения
4402   Объявляет — FVector::FReal SmallestDistanceToActorSq = std::numeric_limits<FVector::FReal>::max();
4403   Объявляет — const FNetViewer* LowestDistanceViewer = nullptr;
4406   Перебор — for (const FNetViewer& CurViewer : Viewers)
4408     Объявляет — FVector::FReal CurDistance = (GlobalInfo.WorldLocation - CurViewer.ViewLocation).SizeSquared();
4409     Если (LowestDistanceViewer == nullptr || CurDistance < SmallestDistanceToActorSq)
4411       Записывает в LowestDistanceViewer значение &CurViewer
4412       Записывает в SmallestDistanceToActorSq значение CurDistance
4416   Вызывает check(LowestDistanceViewer != nullptr)
4417   Вызывает UE_LOGF(LogReplicationGraph, VeryVerbose, "UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor: Using viewer %ls for spatical determination for actor %ls", ((LowestDistanceViewer->Connection != nullptr) ? *LowestDistanceViewer->Connection->GetName() : TEXT("INVALID")), *Actor->GetName())
4420   Если (!IgnoreCullDistance && ConnectionInfo.GetCullDistanceSquared() > 0.f && SmallestDistanceToActorSq > ConnectionInfo.GetCullDistanceSquared())
4422     Вызывает RemoveExistingItem()
4423     Завершает вызов без значения
4429   Объявляет — const FVector& ConnectionViewDir = LowestDistanceViewer->ViewDir;
4430   Объявляет — const FVector DirToActor = (GlobalInfo.WorldLocation - LowestDistanceViewer->ViewLocation);
4431   Объявляет — const float DistanceToActor = static_cast<float>(FMath::Sqrt(SmallestDistanceToActorSq));
4432   Объявляет — const FVector NormDirToActor = DistanceToActor > SMALL_NUMBER ? (DirToActor / DistanceToActor) : DirToActor;
4433   Объявляет — const float DotP = FMath::Clamp(static_cast<float>(FVector::DotProduct(NormDirToActor, ConnectionViewDir)), -1.0f, 1.0f);
4435   Объявляет — const bool ActorSupportsFastShared = (GlobalInfo.Settings.FastSharedReplicationFunc != nullptr);
4436   Объявляет — TArrayView<FSpatializationZone>& ZoneList = ActorSupportsFastShared ? MySettings.ZoneSettings : MySettings.ZoneSettings_NonFastSharedActors;
4438   Объявляет — FGatheredReplicationActorLists DependentListContainer;
4440   Цикл — for (int32 ZoneIdx=0; ZoneIdx < ZoneList.Num(); ++ZoneIdx)
4442     Объявляет — FSpatializationZone& ZoneInfo = ZoneList[ZoneIdx];
4443     Если (DotP <= ZoneInfo.MinDotProduct)
4445       Объявляет — int32 FramesTillReplicate;
4446       Объявляет — bool EnableFastPath = false;
4453       Объявляет — const float CullDistSq = ConnectionInfo.GetCullDistanceSquared() > 0.f ? ConnectionInfo.GetCullDistanceSquared() : GlobalInfo.Settings.GetCullDistanceSquared();
4455       Если (CullDistSq <= 0.f)
4458         Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraphNode_DynamicSpatialFrequency::GatherActors: %ls has cull distance of 0 (connection %f | global %f). Removing from node", *GetPathNameSafe(Actor), ConnectionInfo.GetCullDistanceSquared(), GlobalInfo.Settings.GetCullDistanceSquared())
4460         Вызывает RemoveExistingItem()
4461         Завершает вызов без значения
4464       Объявляет — const float CullDist = ConnectionInfo.GetCullDistance();
4465       Объявляет — const float DistPct = DistanceToActor / CullDist;
4467       Объявляет — const float BiasDistPct = DistPct - ZoneInfo.MinDistPct;
4468       Объявляет — const float FinalPCT = FMath::Clamp<float>( BiasDistPct / (ZoneInfo.MaxDistPct - ZoneInfo.MinDistPct), 0.f, 1.f);
4471       Вызывает CalcDynamicReplicationPeriod(FinalPCT, ZoneInfo.MinRepPeriod, ZoneInfo.MaxRepPeriod, ConnectionInfo.ReplicationPeriodFrame, ConnectionInfo.NextReplicationFrameNum, ConnectionInfo.LastRepFrameNum, FrameNum, false)
4472       Записывает в FramesTillReplicate значение (int32)ConnectionInfo.NextReplicationFrameNum - (int32)FrameNum
4475       Записывает в ConnectionInfo.ActorChannelCloseFrameNum значение FMath::Max<uint32>(ConnectionInfo.ActorChannelCloseFrameNum, ConnectionInfo.NextReplicationFrameNum + 1)
4478       Вызывает GlobalInfo.GatherDependentActorLists(RepGraphConnection, DependentListContainer)
4479       Объявляет — const TArrayView<const FActorRepListType> DependentActors = DependentListContainer.ViewActors(EActorRepListTypeFlags::Default);
4480       Перебор — for (AActor* DependentActor : DependentActors)
4482         Объявляет — FConnectionReplicationActorInfo& DependentActorConnectionInfo = ConnectionMap.FindOrAdd(DependentActor);
4483         Записывает в DependentActorConnectionInfo.ActorChannelCloseFrameNum значение FMath::Max<uint32>(ConnectionInfo.ActorChannelCloseFrameNum, ConnectionInfo.NextReplicationFrameNum + 1)
4485       Вызывает DependentListContainer.Reset()
4488       Если (ActorSupportsFastShared && ZoneInfo.FastPath_MinRepPeriod > 0)
4490         Вызывает CalcDynamicReplicationPeriod(FinalPCT, ZoneInfo.FastPath_MinRepPeriod, ZoneInfo.FastPath_MaxRepPeriod, ConnectionInfo.FastPath_ReplicationPeriodFrame, ConnectionInfo.FastPath_NextReplicationFrameNum, ConnectionInfo.FastPath_LastRepFrameNum, FrameNum, true)
4491         Записывает в FramesTillReplicate значение FMath::Min<int32>(FramesTillReplicate, (int32)ConnectionInfo.FastPath_NextReplicationFrameNum - (int32)FrameNum)
4492         Записывает в EnableFastPath значение true
4495       Ветка препроцессора — #if ENABLE_DRAW_DEBUG
4496         Если (CVar_RepGraph_DynamicSpatialFrequency_Draw > 0 )
4500           Объявляет — static float DebugTextDuration = -1.f;
4502           Вызывает ForEachClientPIEWorld([&](UWorld *ClientWorld) { FlushPersistentDebugLines(ClientWorld); FlushDebugStrings(ClientWorld); //FString DebugStringFull = FString::Printf(TEXT("DistanceToActor: %.2f. DistPct: %.2f. FinalPCT: %.2f. ExtraPeriod: %d. FramesTillNextReplicate: %d"), DistanceToActor, DistPct, FinalPCT, ExtraPeriod, FramesTillNextReplicate); FString DebugString = FString::Printf(TEXT("%.2f %.2f %d %d"), DistPct, FinalPCT, ConnectionInfo.ReplicationPeriodFrame, ConnectionInfo.FastPath_ReplicationPeriodFrame); DrawDebugString(ClientWorld, GlobalInfo.WorldLocation + FVector(0.f, 0.f, 50.f), DebugString, nullptr, DynamicSpatialFrequencyDebugColorArray[ZoneIdx % DynamicSpatialFrequencyDebugColorArray.Num()], DebugTextDuration, true); })
4520       Если (FramesTillReplicate < 0)
4523         Вызывает AddOrUpdateItem(Actor, FramesTillReplicate, EnableFastPath, &GlobalInfo, &ConnectionInfo)
4526       Иначе
4526         Если (FramesTillReplicate == 0)
4529           Если (ReplicatesEveryFrame(ConnectionInfo, EnableFastPath) == false)
4532             Операция — NumExpectedReplicationsThisFrame++
4535           Вызывает AddOrUpdateItem(Actor, FramesTillReplicate, EnableFastPath, &GlobalInfo, &ConnectionInfo)
4537         Иначе
4537           Если (FramesTillReplicate == 1)
4540             Если (ReplicatesEveryFrame(ConnectionInfo, EnableFastPath) == false)
4542               Операция — NumExpectedReplicationsNextFrame++
4546             Вызывает RemoveExistingItem()
4548           Иначе
4551             Вызывает RemoveExistingItem()
4555       Завершает вызов без значения
4560   Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor: %ls was not placed in any valid zone. Viewer: %ls DotP: %.2f ", *Actor->GetName(), ((LowestDistanceViewer->Connection != nullptr) ? *LowestDistanceViewer->Connection->GetName() : TEXT("INVALID")), DotP)
4561   Вызывает RemoveExistingItem()
```

<a id="sym-721385"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor::__anon6ee3c26b0702

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4372 · function

```
UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor::__anon6ee3c26b0702()
```

Лямбда AST · строки 4372–4377

```
4371 Захват лямбды — [&ExistingItemIndex, this]
4373 Если (ExistingItemIndex != INDEX_NONE)
4375   Вызывает SortedReplicationList.RemoveAtSwap(ExistingItemIndex, EAllowShrinking::No)
```

<a id="sym-721386"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor::__anon6ee3c26b0802

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4381 · function

```
UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor::__anon6ee3c26b0802(AActor* InActor, int32 InFramesTillReplicate, bool InEnableFastPath, FGlobalActorReplicationInfo* InGlobal, FConnectionReplicationActorInfo* InConnection)
```

Лямбда AST · строки 4381–4387

```
4380 Захват лямбды — [&ExistingItemIndex, &RepGraph, &FrameNum, &NetConnection, this]
4383 Вызывает RepGraph->UpdateActorChannelCloseFrameNum(InActor, *InConnection, *InGlobal, FrameNum, NetConnection)
4385 Объявляет — FDynamicSpatialFrequency_SortedItem* Item = ExistingItemIndex == INDEX_NONE ? &SortedReplicationList[SortedReplicationList.AddUninitialized()] : &SortedReplicationList[ExistingItemIndex];
4386 Операция — new (Item) FDynamicSpatialFrequency_SortedItem(InActor, InFramesTillReplicate, InEnableFastPath, InGlobal, InConnection)
```

<a id="sym-721387"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor::__anon6ee3c26b0902

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4503 · function

```
UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor::__anon6ee3c26b0902(UWorld *ClientWorld)
```

Лямбда AST · строки 4503–4510

```
4502 Захват лямбды — [&]
4504 Вызывает FlushPersistentDebugLines(ClientWorld)
4505 Вызывает FlushDebugStrings(ClientWorld)
4508 Объявляет — FString DebugString = FString::Printf(TEXT("%.2f %.2f %d %d"), DistPct, FinalPCT, ConnectionInfo.ReplicationPeriodFrame, ConnectionInfo.FastPath_ReplicationPeriodFrame);
4509 Вызывает DrawDebugString(ClientWorld, GlobalInfo.WorldLocation + FVector(0.f, 0.f, 50.f), DebugString, nullptr, DynamicSpatialFrequencyDebugColorArray[ZoneIdx % DynamicSpatialFrequencyDebugColorArray.Num()], DebugTextDuration, true)
```

<a id="sym-721388"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::GatherActors

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4565 · function

```
void UReplicationGraphNode_DynamicSpatialFrequency::GatherActors(const FActorRepListRefView & RepList,FGlobalActorReplicationInfoMap & GlobalMap,FPerConnectionActorInfoMap & ConnectionMap,const FConnectionGatherActorListParameters & Params,UNetConnection * NetConnection)
```

AST · строки 4565–4598

```
4567 Объявляет — UReplicationGraph* RepGraph = GraphGlobals->ReplicationGraph;
4568 Объявляет — FSettings& MySettings = GetSettings();
4569 Объявляет — const uint32 FrameNum = Params.ReplicationFrameNum;
4571 Объявляет — const bool bReplay = NetConnection->IsReplay();
4573 Перебор — for (AActor* Actor : RepList)
4575   Если (!bReplay)
4577     Объявляет — bool bShouldSkipActor = false;
4579     Перебор — for (const FNetViewer& CurViewer : Params.Viewers)
4581       Если (UNLIKELY(Actor == CurViewer.ViewTarget))
4583         Записывает в bShouldSkipActor значение true
4584         Выходит из ближайшего цикла или switch — break;
4588     Если (bShouldSkipActor)
4590       Переходит к следующей итерации — continue;
4594   Объявляет — FGlobalActorReplicationInfo& GlobalInfo = GlobalMap.Get(Actor);
4596   Вызывает CalcFrequencyForActor(Actor, RepGraph, Params.ConnectionManager, GlobalInfo, ConnectionMap, MySettings, Params.Viewers, FrameNum, INDEX_NONE)
```

<a id="sym-721389"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::GatherActors_DistanceOnly

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4600 · function

```
void UReplicationGraphNode_DynamicSpatialFrequency::GatherActors_DistanceOnly(const FActorRepListRefView & RepList,FGlobalActorReplicationInfoMap & GlobalMap,FPerConnectionActorInfoMap & ConnectionMap,const FConnectionGatherActorListParameters & Params)
```

AST · строки 4600–4628

```
4602 Объявляет — FGlobalActorReplicationInfoMap* GlobalActorReplicationInfoMap = GraphGlobals->GlobalActorReplicationInfoMap;
4603 Перебор — for (AActor* Actor : RepList)
4605   Объявляет — FGlobalActorReplicationInfo& GlobalInfo = GlobalMap.Get(Actor);
4606   Объявляет — FVector::FReal ShortestDistanceToActorSq = std::numeric_limits<FVector::FReal>::max();
4607   Объявляет — bool bShouldSkipActor = false;
4610   Перебор — for (const FNetViewer& CurViewer : Params.Viewers)
4612     Если (UNLIKELY(Actor == CurViewer.ViewTarget))
4614       Записывает в bShouldSkipActor значение true
4615       Выходит из ближайшего цикла или switch — break;
4618     Записывает в ShortestDistanceToActorSq значение FMath::Min((GlobalInfo.WorldLocation - CurViewer.ViewLocation).SizeSquared(), ShortestDistanceToActorSq)
4621   Если (bShouldSkipActor)
4623     Переходит к следующей итерации — continue;
4626   Вызывает SortedReplicationList.Emplace(Actor, FMath::TruncToInt32(ShortestDistanceToActorSq), &GlobalInfo)
```

<a id="sym-721390"></a>

## UReplicationGraphNode_ConnectionDormancyNode::SetNumFramesUntilObsolete

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4635 · function

```
void UReplicationGraphNode_ConnectionDormancyNode::SetNumFramesUntilObsolete(uint32 InNumFrames)
```

AST · строки 4635–4639

```
4637 Вызывает UE_LOGF(LogReplicationGraph, Log, "SetNumFramesUntilObsolete setting is now %u", InNumFrames)
4638 Записывает в NumFramesUntilObsolete значение InNumFrames
```

<a id="sym-721391"></a>

## UReplicationGraphNode_ConnectionDormancyNode::TearDown

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4641 · function

```
void UReplicationGraphNode_ConnectionDormancyNode::TearDown()
```

AST · строки 4641–4646

```
4643 Вызывает Super::TearDown()
4645 Вызывает RemovedStreamingLevelActorListCollection.TearDown()
```

<a id="sym-721392"></a>

## UReplicationGraphNode_ConnectionDormancyNode::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4648 · function

```
void UReplicationGraphNode_ConnectionDormancyNode::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

AST · строки 4648–4683

```
4650 Ветка препроцессора — #if WITH_SERVER_CODE
4651   Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(RepGraphNode_ConnectionDormancy_Gather)
4653   Записывает в LastGatheredFrame значение Params.ReplicationFrameNum
4655   Вызывает ConditionalGatherDormantActorsForConnection(ReplicationActorList, Params, nullptr)
4657   Цикл — for (int32 idx=StreamingLevelCollection.StreamingLevelLists.Num()-1; idx>=0; --idx)
4659     Объявляет — FStreamingLevelActorListCollection::FStreamingLevelActors& StreamingList = StreamingLevelCollection.StreamingLevelLists[idx];
4660     Если (StreamingList.ReplicationActorList.Num() <= 0)
4662       Вызывает StreamingLevelCollection.StreamingLevelLists.RemoveAtSwap(idx, EAllowShrinking::No)
4663       Переходит к следующей итерации — continue;
4666     Если (Params.CheckClientVisibilityForLevel(StreamingList.StreamingLevelName))
4668       Объявляет — FStreamingLevelActorListCollection::FStreamingLevelActors* RemoveList = RemovedStreamingLevelActorListCollection.StreamingLevelLists.FindByKey(StreamingList.StreamingLevelName);
4669       Если (!RemoveList)
4671         Записывает в RemoveList значение &RemovedStreamingLevelActorListCollection.StreamingLevelLists.Emplace_GetRef(StreamingList.StreamingLevelName)
4672         Вызывает Params.ConnectionManager.OnClientVisibleLevelNameAddMap.FindOrAdd(StreamingList.StreamingLevelName).AddUObject(this, &UReplicationGraphNode_ConnectionDormancyNode::OnClientVisibleLevelNameAdd)
4675       Вызывает ConditionalGatherDormantActorsForConnection(StreamingList.ReplicationActorList, Params, &RemoveList->ReplicationActorList)
4677     Иначе
4679       Вызывает UE_LOGF(LogReplicationGraph, Verbose, "Level Not Loaded %ls. (Client has %d levels loaded)", *StreamingList.StreamingLevelName.ToString(), Params.ClientVisibleLevelNamesRef.Num())
```

<a id="sym-721393"></a>

## UReplicationGraphNode_ConnectionDormancyNode::ConditionalGatherDormantActorsForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4685 · function

```
void UReplicationGraphNode_ConnectionDormancyNode::ConditionalGatherDormantActorsForConnection(FActorRepListRefView & ConnectionList,const FConnectionGatherActorListParameters & Params,FActorRepListRefView * RemovedList)
```

AST · строки 4685–4734

```
4687 Ветка препроцессора — #if WITH_SERVER_CODE
4688   Объявляет — FPerConnectionActorInfoMap& ConnectionActorInfoMap = Params.ConnectionManager.ActorInfoMap;
4689   Объявляет — FGlobalActorReplicationInfoMap* GlobalActorReplicationInfoMap = GraphGlobals->GlobalActorReplicationInfoMap;
4692   Объявляет — bool bShouldTrickle = TrickleStartCounter == 0;
4694   Цикл — for (int32 idx = ConnectionList.Num()-1; idx >= 0; --idx)
4696     Объявляет — FActorRepListType Actor = ConnectionList[idx];
4697     Если (!ensureMsgf(IsActorValidForReplication_LogMoreInfo(Actor), TEXT("Actor not valid for replication")))
4699       Переходит к следующей итерации — continue;
4701     Объявляет — FConnectionReplicationActorInfo& ConnectionActorInfo = ConnectionActorInfoMap.FindOrAdd(Actor);
4702     Если (ConnectionActorInfo.bDormantOnConnection)
4705       Записывает в ConnectionActorInfo.bForceCullDistanceToZero значение false
4708       Вызывает ConnectionList.RemoveAtSwap(idx)
4709       Если (RemovedList)
4711         Вызывает RemovedList->Add(Actor)
4714       Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails > 0, LogReplicationGraph, Display, "GRAPH_DORMANCY: Actor %ls is Dormant on %ls. Removing from list. (%d elements left)", *Actor->GetPathName(), *GetName(), ConnectionList.Num())
4715       Записывает в bShouldTrickle значение false
4717     Иначе
4717       Если (CVar_RepGraph_TrickleDistCullOnDormancyNodes > 0 && bShouldTrickle && ConnectionActorInfo.GetCullDistanceSquared() > 0.0f)
4719         Записывает в ConnectionActorInfo.bForceCullDistanceToZero значение true
4720         Записывает в bShouldTrickle значение false
4724   Если (ConnectionList.Num() > 0)
4726     Вызывает Params.OutGatheredReplicationLists.AddReplicationActorList(ConnectionList)
4728     Если (TrickleStartCounter > 0)
4730       Операция — TrickleStartCounter--
```

<a id="sym-721394"></a>

## ContainsReverse

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4736 · function

```
bool ContainsReverse(const FActorRepListRefView & List,FActorRepListType Actor)
```

AST · строки 4736–4747

```
4738 Цикл — for (int32 idx=List.Num()-1; idx >= 0; --idx)
4740   Если (List[idx] == Actor)
4742     Возвращает true
4746 Возвращает false
```

<a id="sym-721395"></a>

## UReplicationGraphNode_ConnectionDormancyNode::NotifyActorDormancyFlush

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4749 · function

```
void UReplicationGraphNode_ConnectionDormancyNode::NotifyActorDormancyFlush(FActorRepListType Actor)
```

AST · строки 4749–4787

```
4751 Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(ConnectionDormancyNode_NotifyActorDormancyFlush)
4753 Объявляет — FNewReplicatedActorInfo ActorInfo(Actor);
4759 Если (ActorInfo.StreamingLevelName == NAME_None)
4761   Если (!ContainsReverse(ReplicationActorList, Actor))
4763     Вызывает ReplicationActorList.Add(ActorInfo.Actor)
4766 Иначе
4768   Объявляет — FStreamingLevelActorListCollection::FStreamingLevelActors* Item = StreamingLevelCollection.StreamingLevelLists.FindByKey(ActorInfo.StreamingLevelName);
4769   Если (!Item)
4771     Записывает в Item значение &StreamingLevelCollection.StreamingLevelLists.Emplace_GetRef(ActorInfo.StreamingLevelName)
4772     Вызывает Item->ReplicationActorList.Add(ActorInfo.Actor)
4775   Иначе
4775     Если (!ContainsReverse(Item->ReplicationActorList, Actor))
4777       Вызывает Item->ReplicationActorList.Add(ActorInfo.Actor)
4781   Объявляет — FStreamingLevelActorListCollection::FStreamingLevelActors* RemoveList = RemovedStreamingLevelActorListCollection.StreamingLevelLists.FindByKey(ActorInfo.StreamingLevelName);
4782   Если (RemoveList)
4784     Вызывает RemoveList->ReplicationActorList.RemoveFast(Actor)
```

<a id="sym-721396"></a>

## UReplicationGraphNode_ConnectionDormancyNode::OnClientVisibleLevelNameAdd

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4789 · function

```
void UReplicationGraphNode_ConnectionDormancyNode::OnClientVisibleLevelNameAdd(FName LevelName,UWorld * World)
```

AST · строки 4789–4811

```
4791 Объявляет — FStreamingLevelActorListCollection::FStreamingLevelActors* RemoveList = RemovedStreamingLevelActorListCollection.StreamingLevelLists.FindByKey(LevelName);
4792 Если (!RemoveList)
4794   Вызывает UE_LOGF(LogReplicationGraph, Warning, ":OnClientVisibleLevelNameAdd called on %ls but there is no RemoveList. How did this get bound in the first place?. Level: %ls", *GetPathName(), *LevelName.ToString())
4795   Завершает вызов без значения
4798 Объявляет — FStreamingLevelActorListCollection::FStreamingLevelActors* AddList = StreamingLevelCollection.StreamingLevelLists.FindByKey(LevelName);
4799 Если (!AddList)
4801   Записывает в AddList значение &StreamingLevelCollection.StreamingLevelLists.Emplace_GetRef(LevelName)
4804 Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails, LogReplicationGraph, Display, "::OnClientVisibleLevelNameadd %ls. LevelName: %ls.", *GetPathName(), *LevelName.ToString())
4805 Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails, LogReplicationGraph, Display, "    CurrentAddList: %ls", *AddList->ReplicationActorList.BuildDebugString())
4806 Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails, LogReplicationGraph, Display, "    RemoveList: %ls", *RemoveList->ReplicationActorList.BuildDebugString())
4808 Вызывает AddList->ReplicationActorList.AppendContentsFrom(RemoveList->ReplicationActorList)
4810 Вызывает RemoveList->ReplicationActorList.Reset()
```

<a id="sym-721397"></a>

## UReplicationGraphNode_ConnectionDormancyNode::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4813 · function

```
bool UReplicationGraphNode_ConnectionDormancyNode::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo,bool WarnIfNotFound)
```

AST · строки 4813–4825

```
4815 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ConnectionDormancyNode_NotifyRemoveNetworkActor)
4818 Если (Super::RemoveNetworkActorFast(ActorInfo))
4820   Возвращает true
4824 Возвращает RemovedStreamingLevelActorListCollection.RemoveActorFast(ActorInfo, this)
```

<a id="sym-721398"></a>

## UReplicationGraphNode_ConnectionDormancyNode::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4827 · function

```
bool UReplicationGraphNode_ConnectionDormancyNode::NotifyActorRenamed(const FRenamedReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound)
```

AST · строки 4827–4838

```
4829 Объявляет — bool bMovedSomething = Super::NotifyActorRenamed(ActorInfo, bWarnIfNotFound);
4831 Объявляет — const bool bRemovedSomething = RemovedStreamingLevelActorListCollection.RemoveActorFromLevelFast(ActorInfo.NewActorInfo.Actor, ActorInfo.OldActorInfo.StreamingLevelName);
4832 Если (bRemovedSomething)
4834   Вызывает RemovedStreamingLevelActorListCollection.AddActor(ActorInfo.NewActorInfo)
4837 Возвращает bMovedSomething || bRemovedSomething
```

<a id="sym-721399"></a>

## UReplicationGraphNode_ConnectionDormancyNode::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4840 · function

```
void UReplicationGraphNode_ConnectionDormancyNode::NotifyResetAllNetworkActors()
```

AST · строки 4840–4844

```
4842 Вызывает Super::NotifyResetAllNetworkActors()
4843 Вызывает RemovedStreamingLevelActorListCollection.Reset()
```

<a id="sym-721400"></a>

## UReplicationGraphNode_ConnectionDormancyNode::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4846 · function

```
void UReplicationGraphNode_ConnectionDormancyNode::VerifyActorReferencesInternal()
```

AST · строки 4846–4857

```
4848 Вызывает Super::VerifyActorReferencesInternal()
4850 Перебор — for (const FStreamingLevelActorListCollection::FStreamingLevelActors& List : RemovedStreamingLevelActorListCollection.StreamingLevelLists)
4852   Перебор — for (const FActorRepListType& Actor : List.ReplicationActorList)
4854     Вызывает VerifyActorReference(Actor)
```

<a id="sym-721401"></a>

## UReplicationGraphNode_ConnectionDormancyNode::IsNodeObsolete

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4859 · function

```
bool UReplicationGraphNode_ConnectionDormancyNode::IsNodeObsolete(uint32 CurrentFrame) const
```

AST · строки 4859–4869

```
4862 Объявляет — const bool bIsConnectionDestroyed = ConnectionOwner.ResolveObjectPtr() == nullptr;
4866 Объявляет — const bool bHasBeenGatheredRecently = (NumFramesUntilObsolete == 0) || (CurrentFrame - LastGatheredFrame) <= NumFramesUntilObsolete;
4868 Возвращает bIsConnectionDestroyed || !bHasBeenGatheredRecently
```

<a id="sym-721402"></a>

## UReplicationGraphNode_DormancyNode::CallFunctionOnValidConnectionNodes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4875 · function

```
void UReplicationGraphNode_DormancyNode::CallFunctionOnValidConnectionNodes(FConnectionDormancyNodeFunction Function)
```

AST · строки 4875–4906

```
4877 Операция — enum class ObsoleteNodeBehavior { AlwaysValid = 0, // Keep calling functions on obsolete nodes (default behavior) Destroy = 1, // Destroy the nodes immediately (one time cpu hit) }
4882 Объявляет — const ObsoleteNodeBehavior CurrentObsoleteNodeBehavior = (ObsoleteNodeBehavior)CVar_RepGraph_DormancyNode_ObsoleteBehavior;
4884 Объявляет — const uint32 CurrentFrame = GraphGlobals->ReplicationGraph->GetReplicationGraphFrame();
4886 Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraphNode_DormancyNode_ConnectionLoop)
4887 Цикл — for (FConnectionDormancyNodeMap::TIterator It = ConnectionNodes.CreateIterator(); It; ++It)
4889   Объявляет — UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode = It.Value();
4890   Объявляет — const bool bIsNodeObsolete = (CurrentObsoleteNodeBehavior != ObsoleteNodeBehavior::AlwaysValid) && ConnectionNode->IsNodeObsolete(CurrentFrame);
4892   Если (!bIsNodeObsolete)
4894     Вызывает Function(ConnectionNode)
4896   Иначе
4896     Если (bIsNodeObsolete && CurrentObsoleteNodeBehavior == ObsoleteNodeBehavior::Destroy)
4898       Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(RepGraphNode_Dormancy_DestroyObsoleteConnectionNode)
4900       Объявляет — bool bWasRemoved = RemoveChildNode(ConnectionNode, UReplicationGraphNode::NodeOrdering::IgnoreOrdering);
4901       Вызывает ensureMsgf(bWasRemoved, TEXT("DormancyNode did not find %s in it's child node."), *ConnectionNode->GetName())
4903       Вызывает It.RemoveCurrent()
```

<a id="sym-721403"></a>

## UReplicationGraphNode_DormancyNode::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4908 · function

```
void UReplicationGraphNode_DormancyNode::NotifyResetAllNetworkActors()
```

AST · строки 4908–4928

```
4910 Если (GraphGlobals.IsValid())
4913   Перебор — for (FActorRepListType& Actor : ReplicationActorList)
4915     Объявляет — FGlobalActorReplicationInfo& GlobalInfo = GraphGlobals->GlobalActorReplicationInfoMap->Get(Actor);
4916     Вызывает GlobalInfo.Events.DormancyFlush.RemoveAll(this)
4921 Вызывает Super::NotifyResetAllNetworkActors()
4923 Объявляет — auto ResetAllActorsFunction = [](UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode) { ConnectionNode->NotifyResetAllNetworkActors(); };
4927 Вызывает CallFunctionOnValidConnectionNodes(ResetAllActorsFunction)
```

<a id="sym-721404"></a>

## UReplicationGraphNode_DormancyNode::NotifyResetAllNetworkActors::__anon6ee3c26b0a02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4924 · function

```
UReplicationGraphNode_DormancyNode::NotifyResetAllNetworkActors::__anon6ee3c26b0a02(UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode)
```

Лямбда AST · строки 4924–4926

```
4923 Захват лямбды — []
4925 Вызывает ConnectionNode->NotifyResetAllNetworkActors()
```

<a id="sym-721405"></a>

## UReplicationGraphNode_DormancyNode::AddDormantActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4930 · function

```
void UReplicationGraphNode_DormancyNode::AddDormantActor(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & GlobalInfo)
```

AST · строки 4930–4954

```
4932 Вызывает QUICK_SCOPE_CYCLE_COUNTER(DormancyNode_AddDormantActor)
4934 Вызывает Super::NotifyAddNetworkActor(ActorInfo)
4936 Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails > 0 && ConnectionNodes.Num() > 0, LogReplicationGraph, Display, "GRAPH_DORMANCY: AddDormantActor %ls on %ls. Adding to %d connection nodes.", *ActorInfo.Actor->GetPathName(), *GetName(), ConnectionNodes.Num())
4938 Объявляет — auto AddActorFunction = [ActorInfo](UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode) { QUICK_SCOPE_CYCLE_COUNTER(ConnectionDormancyNode_NotifyAddNetworkActor); ConnectionNode->NotifyAddNetworkActor(ActorInfo); };
4943 Вызывает CallFunctionOnValidConnectionNodes(AddActorFunction)
4946 Если (!GlobalInfo.Events.DormancyFlush.IsBoundToObject(this))
4948   Вызывает GlobalInfo.Events.DormancyFlush.AddUObject(this, &UReplicationGraphNode_DormancyNode::OnActorDormancyFlush)
4950 Иначе
4952   Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraphNode_DormancyNode already bound to dormancyflush for Actor %ls", *GetPathNameSafe(ActorInfo.GetActor()))
```

<a id="sym-721406"></a>

## UReplicationGraphNode_DormancyNode::AddDormantActor::__anon6ee3c26b0b02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4939 · function

```
UReplicationGraphNode_DormancyNode::AddDormantActor::__anon6ee3c26b0b02(UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode)
```

Лямбда AST · строки 4939–4942

```
4938 Захват лямбды — [ActorInfo]
4940 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ConnectionDormancyNode_NotifyAddNetworkActor)
4941 Вызывает ConnectionNode->NotifyAddNetworkActor(ActorInfo)
```

<a id="sym-721407"></a>

## UReplicationGraphNode_DormancyNode::RemoveDormantActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4956 · function

```
void UReplicationGraphNode_DormancyNode::RemoveDormantActor(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo)
```

AST · строки 4956–4972

```
4958 Вызывает QUICK_SCOPE_CYCLE_COUNTER(DormancyNode_RemoveDormantActor)
4960 Вызывает UE_CLOGF(CVar_RepGraph_LogActorRemove>0, LogReplicationGraph, Display, "UReplicationGraphNode_DormancyNode::RemoveDormantActor %ls on %ls. (%d connection nodes). ChildNodes: %d", *GetNameSafe(ActorInfo.Actor), *GetPathName(), ConnectionNodes.Num(), AllChildNodes.Num())
4962 Вызывает Super::RemoveNetworkActorFast(ActorInfo)
4964 Вызывает ActorRepInfo.Events.DormancyFlush.RemoveAll(this)
4966 Объявляет — auto RemoveActorFunction = [ActorInfo](UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode) { // Don't warn if not found, the node may have removed the actor itself. Not worth the extra bookkeeping to skip the call. ConnectionNode->NotifyRemoveNetworkActor(ActorInfo, false); };
4971 Вызывает CallFunctionOnValidConnectionNodes(RemoveActorFunction)
```

<a id="sym-721408"></a>

## UReplicationGraphNode_DormancyNode::RemoveDormantActor::__anon6ee3c26b0c02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4967 · function

```
UReplicationGraphNode_DormancyNode::RemoveDormantActor::__anon6ee3c26b0c02(UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode)
```

Лямбда AST · строки 4967–4970

```
4966 Захват лямбды — [ActorInfo]
4969 Вызывает ConnectionNode->NotifyRemoveNetworkActor(ActorInfo, false)
```

<a id="sym-721409"></a>

## UReplicationGraphNode_DormancyNode::RenameDormantActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4974 · function

```
void UReplicationGraphNode_DormancyNode::RenameDormantActor(const FRenamedReplicatedActorInfo & ActorInfo)
```

AST · строки 4974–4996

```
4977 Вызывает Super::RemoveNetworkActorFast(ActorInfo.OldActorInfo)
4979 Объявляет — auto RemoveActorFunction = [ActorInfo](UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode) { // Don't warn if not found, the node may have removed the actor itself. Not worth the extra bookkeeping to skip the call. ConnectionNode->NotifyRemoveNetworkActor(ActorInfo.OldActorInfo, false); };
4984 Вызывает CallFunctionOnValidConnectionNodes(RemoveActorFunction)
4988 Вызывает Super::NotifyAddNetworkActor(ActorInfo.NewActorInfo)
4990 Объявляет — auto AddActorFunction = [&ActorInfo](UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode) { QUICK_SCOPE_CYCLE_COUNTER(ConnectionDormancyNode_NotifyAddNetworkActor); ConnectionNode->NotifyAddNetworkActor(ActorInfo.NewActorInfo); };
4995 Вызывает CallFunctionOnValidConnectionNodes(AddActorFunction)
```

<a id="sym-721410"></a>

## UReplicationGraphNode_DormancyNode::RenameDormantActor::__anon6ee3c26b0d02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4980 · function

```
UReplicationGraphNode_DormancyNode::RenameDormantActor::__anon6ee3c26b0d02(UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode)
```

Лямбда AST · строки 4980–4983

```
4979 Захват лямбды — [ActorInfo]
4982 Вызывает ConnectionNode->NotifyRemoveNetworkActor(ActorInfo.OldActorInfo, false)
```

<a id="sym-721411"></a>

## UReplicationGraphNode_DormancyNode::RenameDormantActor::__anon6ee3c26b0e02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4991 · function

```
UReplicationGraphNode_DormancyNode::RenameDormantActor::__anon6ee3c26b0e02(UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode)
```

Лямбда AST · строки 4991–4994

```
4990 Захват лямбды — [&ActorInfo]
4992 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ConnectionDormancyNode_NotifyAddNetworkActor)
4993 Вызывает ConnectionNode->NotifyAddNetworkActor(ActorInfo.NewActorInfo)
```

<a id="sym-721412"></a>

## UReplicationGraphNode_DormancyNode::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 4998 · function

```
void UReplicationGraphNode_DormancyNode::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

AST · строки 4998–5029

```
5000 Ветка препроцессора — #if WITH_SERVER_CODE
5001   Объявляет — int32 NumViewersAboveMaxZ = 0;
5002   Перебор — for (const FNetViewer& CurViewer : Params.Viewers)
5004     Если (CurViewer.ViewLocation.Z > MaxZForConnection)
5006       Операция — ++NumViewersAboveMaxZ
5011   Если (Params.Viewers.Num() <= NumViewersAboveMaxZ)
5013     Завершает вызов без значения
5016   Объявляет — UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode = GetExistingConnectionNode(Params);
5018   Если ( ConnectionNode )
5020     Вызывает ConnectionNode->GatherActorListsForConnection(Params)
5022   Иначе
5024     Вызывает QUICK_SCOPE_CYCLE_COUNTER(RepGraphNode_ConnectionDormancy_NewNodeFirstGather)
5025     Записывает в ConnectionNode значение CreateConnectionNode(Params)
5026     Вызывает ConnectionNode->GatherActorListsForConnection(Params)
```

<a id="sym-721413"></a>

## UReplicationGraphNode_DormancyNode::GetExistingConnectionNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5031 · function

```
UReplicationGraphNode_ConnectionDormancyNode * UReplicationGraphNode_DormancyNode::GetExistingConnectionNode(const FConnectionGatherActorListParameters & Params)
```

AST · строки 5031–5035

```
5033 Объявляет — UReplicationGraphNode_ConnectionDormancyNode** ConnectionNodeItem = ConnectionNodes.Find(FRepGraphConnectionKey(&Params.ConnectionManager));
5034 Возвращает ConnectionNodeItem == nullptr ? nullptr : *ConnectionNodeItem
```

<a id="sym-721414"></a>

## UReplicationGraphNode_DormancyNode::GetConnectionNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5037 · function

```
UReplicationGraphNode_ConnectionDormancyNode * UReplicationGraphNode_DormancyNode::GetConnectionNode(const FConnectionGatherActorListParameters & Params)
```

AST · строки 5037–5047

```
5039 Объявляет — UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode = GetExistingConnectionNode(Params);
5041 Если (ConnectionNode == nullptr)
5043   Записывает в ConnectionNode значение CreateConnectionNode(Params)
5046 Возвращает ConnectionNode
```

<a id="sym-721415"></a>

## UReplicationGraphNode_DormancyNode::CreateConnectionNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5049 · function

```
UReplicationGraphNode_ConnectionDormancyNode * UReplicationGraphNode_DormancyNode::CreateConnectionNode(const FConnectionGatherActorListParameters & Params)
```

AST · строки 5049–5067

```
5051 Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(RepGraphNode_Dormancy_Create_ConnectionNode)
5053 Объявляет — FRepGraphConnectionKey RepGraphConnection(&Params.ConnectionManager);
5056 Объявляет — UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode = CreateChildNode<UReplicationGraphNode_ConnectionDormancyNode>();
5057 Записывает в ConnectionNodes.Add(RepGraphConnection) значение ConnectionNode
5060 Вызывает ConnectionNode->DeepCopyActorListsFrom(this)
5062 Вызывает ConnectionNode->InitConnectionNode(RepGraphConnection, Params.ReplicationFrameNum)
5064 Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails > 0, LogReplicationGraph, Display, "GRAPH_DORMANCY: First time seeing connection %ls in node %ls. Created ConnectionDormancyNode %ls.", *Params.ConnectionManager.GetName(), *GetName(), *ConnectionNode->GetName())
5066 Возвращает ConnectionNode
```

<a id="sym-721416"></a>

## UReplicationGraphNode_DormancyNode::OnActorDormancyFlush

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5069 · function

```
void UReplicationGraphNode_DormancyNode::OnActorDormancyFlush(FActorRepListType Actor,FGlobalActorReplicationInfo & GlobalInfo)
```

AST · строки 5069–5098

```
5071 Вызывает QUICK_SCOPE_CYCLE_COUNTER(DormancyNode_OnActorDormancyFlush)
5073 Если (CVar_RepGraph_Verify)
5075   Объявляет — FNewReplicatedActorInfo ActorInfo(Actor);
5076   Если (ActorInfo.StreamingLevelName == NAME_None)
5078     Вызывает ensureMsgf(ReplicationActorList.Contains(Actor), TEXT("UReplicationGraphNode_DormancyNode::OnActorDormancyFlush %s not present in %s actor lists!"), *Actor->GetPathName(), *GetPathName())
5080   Иначе
5082     Если (FStreamingLevelActorListCollection::FStreamingLevelActors* Item = StreamingLevelCollection.StreamingLevelLists.FindByKey(ActorInfo.StreamingLevelName))
5084       Вызывает ensureMsgf(Item->ReplicationActorList.Contains(Actor), TEXT("UReplicationGraphNode_DormancyNode::OnActorDormancyFlush %s not present in %s actor lists! Streaming Level: %s"), *GetActorRepListTypeDebugString(Actor), *GetPathName(), *ActorInfo.StreamingLevelName.ToString())
5091 Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails > 0 && ConnectionNodes.Num() > 0, LogReplicationGraph, Display, "GRAPH_DORMANCY: Actor %ls Flushed Dormancy. %ls. Refreshing all %d connection nodes.", *Actor->GetPathName(), *GetName(), ConnectionNodes.Num())
5093 Объявляет — auto DormancyFlushFunction = [Actor](UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode) { ConnectionNode->NotifyActorDormancyFlush(Actor); };
5097 Вызывает CallFunctionOnValidConnectionNodes(DormancyFlushFunction)
```

<a id="sym-721417"></a>

## UReplicationGraphNode_DormancyNode::OnActorDormancyFlush::__anon6ee3c26b0f02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5094 · function

```
UReplicationGraphNode_DormancyNode::OnActorDormancyFlush::__anon6ee3c26b0f02(UReplicationGraphNode_ConnectionDormancyNode* ConnectionNode)
```

Лямбда AST · строки 5094–5096

```
5093 Захват лямбды — [Actor]
5095 Вызывает ConnectionNode->NotifyActorDormancyFlush(Actor)
```

<a id="sym-721418"></a>

## UReplicationGraphNode_DormancyNode::ConditionalGatherDormantDynamicActors

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5100 · function

```
void UReplicationGraphNode_DormancyNode::ConditionalGatherDormantDynamicActors(FActorRepListRefView & RepList,const FConnectionGatherActorListParameters & Params,FActorRepListRefView * RemovedList,bool bEnforceReplistUniqueness,FActorRepListRefView * RemoveFromList)
```

AST · строки 5100–5154

```
5102 Объявляет — auto GatherDormantDynamicActorsForList = [&](const FActorRepListRefView& InReplicationActorList) { RG_QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraphNode_DormancyNode_ConditionalGatherDormantDynamicActors); for (const FActorRepListType& Actor : InReplicationActorList) { if (Actor && !Actor->IsNetStartupActor()) { if (FConnectionReplicationActorInfo* Info = Params.ConnectionManager.ActorInfoMap.Find(Actor)) { // Need to grab the actors with valid channels here as they will be going dormant soon, but might not be quite yet if (Info->bDormantOnConnection || Info->Channel != nullptr) { if (RemovedList && RemovedList->Contains(Actor)) { continue; } // Keeping the allocation when removing items let's us safe time on multiple items removed from that list. if (RemoveFromList && RemoveFromList->RemoveFast(Actor, EAllowShrinking::No)) { Info->bGridSpatilization_AlreadyDormant = false; } // Prevent adding actors if we already have added them, this saves on grow operations. if (bEnforceReplistUniqueness) { if (Info->bGridSpatilization_AlreadyDormant) { continue; } else { Info->bGridSpatilization_AlreadyDormant = true; } } RepList.ConditionalAdd(Actor); } } } } };
5145 Вызывает GatherDormantDynamicActorsForList(ReplicationActorList)
5147 Перебор — for (const FStreamingLevelActorListCollection::FStreamingLevelActors& StreamingList : StreamingLevelCollection.StreamingLevelLists)
5149   Если (Params.CheckClientVisibilityForLevel(StreamingList.StreamingLevelName))
5151     Вызывает GatherDormantDynamicActorsForList(StreamingList.ReplicationActorList)
```

<a id="sym-721419"></a>

## UReplicationGraphNode_DormancyNode::ConditionalGatherDormantDynamicActors::__anon6ee3c26b1002

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5103 · function

```
UReplicationGraphNode_DormancyNode::ConditionalGatherDormantDynamicActors::__anon6ee3c26b1002(const FActorRepListRefView& InReplicationActorList)
```

Лямбда AST · строки 5103–5143

```
5102 Захват лямбды — [&]
5104 Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraphNode_DormancyNode_ConditionalGatherDormantDynamicActors)
5105 Перебор — for (const FActorRepListType& Actor : InReplicationActorList)
5107   Если (Actor && !Actor->IsNetStartupActor())
5109     Если (FConnectionReplicationActorInfo* Info = Params.ConnectionManager.ActorInfoMap.Find(Actor))
5112       Если (Info->bDormantOnConnection || Info->Channel != nullptr)
5114         Если (RemovedList && RemovedList->Contains(Actor))
5116           Переходит к следующей итерации — continue;
5120         Если (RemoveFromList && RemoveFromList->RemoveFast(Actor, EAllowShrinking::No))
5122           Записывает в Info->bGridSpatilization_AlreadyDormant значение false
5126         Если (bEnforceReplistUniqueness)
5128           Если (Info->bGridSpatilization_AlreadyDormant)
5130             Переходит к следующей итерации — continue;
5132           Иначе
5134             Записывает в Info->bGridSpatilization_AlreadyDormant значение true
5138         Вызывает RepList.ConditionalAdd(Actor)
```

<a id="sym-721420"></a>

## UReplicationGraphNode_GridCell::AddStaticActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5159 · function

```
void UReplicationGraphNode_GridCell::AddStaticActor(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo,bool bParentNodeHandlesDormancyChange)
```

AST · строки 5159–5177

```
5161 Если (ActorRepInfo.bWantsToBeDormant)
5164   Вызывает GetDormancyNode()->AddDormantActor(ActorInfo, ActorRepInfo)
5166 Иначе
5169   Вызывает Super::NotifyAddNetworkActor(ActorInfo)
5173 Если (!bParentNodeHandlesDormancyChange)
5175   Вызывает ActorRepInfo.Events.DormancyChange.AddUObject(this, &UReplicationGraphNode_GridCell::OnStaticActorNetDormancyChange)
```

<a id="sym-721421"></a>

## UReplicationGraphNode_GridCell::AddDynamicActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5179 · function

```
void UReplicationGraphNode_GridCell::AddDynamicActor(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 5179–5182

```
5181 Вызывает GetDynamicNode()->NotifyAddNetworkActor(ActorInfo)
```

<a id="sym-721422"></a>

## UReplicationGraphNode_GridCell::RemoveStaticActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5184 · function

```
void UReplicationGraphNode_GridCell::RemoveStaticActor(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo,bool bWasAddedAsDormantActor)
```

AST · строки 5184–5198

```
5186 Вызывает UE_CLOGF(CVar_RepGraph_LogActorRemove>0, LogReplicationGraph, Display, "UReplicationGraphNode_Simple2DSpatializationLeaf::RemoveStaticActor %ls on %ls", *ActorInfo.Actor->GetPathName(), *GetPathName())
5188 Если (bWasAddedAsDormantActor)
5190   Вызывает GetDormancyNode()->RemoveDormantActor(ActorInfo, ActorRepInfo)
5192 Иначе
5194   Вызывает Super::NotifyRemoveNetworkActor(ActorInfo)
5197 Вызывает ActorRepInfo.Events.DormancyChange.RemoveAll(this)
```

<a id="sym-721423"></a>

## UReplicationGraphNode_GridCell::RemoveDynamicActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5200 · function

```
void UReplicationGraphNode_GridCell::RemoveDynamicActor(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 5200–5205

```
5202 Вызывает UE_CLOGF(CVar_RepGraph_LogActorRemove>0, LogReplicationGraph, Display, "UReplicationGraphNode_Simple2DSpatializationLeaf::RemoveDynamicActor %ls on %ls", *ActorInfo.Actor->GetPathName(), *GetPathName())
5204 Вызывает GetDynamicNode()->NotifyRemoveNetworkActor(ActorInfo)
```

<a id="sym-721424"></a>

## UReplicationGraphNode_GridCell::RenameStaticActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5207 · function

```
void UReplicationGraphNode_GridCell::RenameStaticActor(const FRenamedReplicatedActorInfo & ActorInfo,bool bWasAddedAsDormantActor)
```

AST · строки 5207–5221

```
5209 Если (bWasAddedAsDormantActor)
5211   Вызывает GetDormancyNode()->RenameDormantActor(ActorInfo)
5213 Иначе
5215   Объявляет — const bool bRemovedSomething = Super::NotifyRemoveNetworkActor(ActorInfo.OldActorInfo, true);
5216   Если (ensureMsgf(bRemovedSomething, TEXT("Renamed static actor %s not found in non-dormant grid cell list."), *GetFullNameSafe(ActorInfo.OldActorInfo.GetActor())))
5218     Вызывает Super::NotifyAddNetworkActor(ActorInfo.NewActorInfo)
```

<a id="sym-721425"></a>

## UReplicationGraphNode_GridCell::RenameDynamicActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5223 · function

```
void UReplicationGraphNode_GridCell::RenameDynamicActor(const FRenamedReplicatedActorInfo & ActorInfo)
```

AST · строки 5223–5226

```
5225 Вызывает GetDynamicNode()->NotifyActorRenamed(ActorInfo)
```

<a id="sym-721426"></a>

## UReplicationGraphNode_GridCell::ConditionalCopyDormantActors

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5228 · function

```
void UReplicationGraphNode_GridCell::ConditionalCopyDormantActors(FActorRepListRefView & FromList,UReplicationGraphNode_DormancyNode * ToNode)
```

AST · строки 5228–5243

```
5230 Если (GraphGlobals.IsValid())
5232   Цикл — for (int32 idx = FromList.Num()-1; idx >= 0; --idx)
5234     Объявляет — FActorRepListType Actor = FromList[idx];
5235     Объявляет — FGlobalActorReplicationInfo& GlobalInfo = GraphGlobals->GlobalActorReplicationInfoMap->Get(Actor);
5236     Если (GlobalInfo.bWantsToBeDormant)
5238       Вызывает ToNode->NotifyAddNetworkActor(FNewReplicatedActorInfo(Actor))
5239       Вызывает FromList.RemoveAtSwap(idx)
```

<a id="sym-721427"></a>

## UReplicationGraphNode_GridCell::OnStaticActorNetDormancyChange

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5245 · function

```
void UReplicationGraphNode_GridCell::OnStaticActorNetDormancyChange(FActorRepListType Actor,FGlobalActorReplicationInfo & GlobalInfo,ENetDormancy NewValue,ENetDormancy OldValue)
```

AST · строки 5245–5266

```
5247 Вызывает UE_CLOGF(CVar_RepGraph_LogNetDormancyDetails>0, LogReplicationGraph, Display, "UReplicationGraphNode_GridCell::OnNetDormancyChange. %ls on %ls. Old: %d, New: %d", *Actor->GetPathName(), *GetPathName(), NewValue, OldValue)
5249 Объявляет — const bool bCurrentDormant = NewValue > DORM_Awake;
5250 Объявляет — const bool bPreviousDormant = OldValue > DORM_Awake;
5252 Если (!bCurrentDormant && bPreviousDormant)
5255   Объявляет — FNewReplicatedActorInfo ActorInfo(Actor);
5256   Вызывает GetDormancyNode()->RemoveDormantActor(ActorInfo, GlobalInfo)
5257   Вызывает Super::NotifyAddNetworkActor(ActorInfo)
5259 Иначе
5259   Если (bCurrentDormant && !bPreviousDormant)
5262     Объявляет — FNewReplicatedActorInfo ActorInfo(Actor);
5263     Вызывает Super::NotifyRemoveNetworkActor(ActorInfo)
5264     Вызывает GetDormancyNode()->AddDormantActor(ActorInfo, GlobalInfo)
```

<a id="sym-721428"></a>

## UReplicationGraphNode_GridCell::GetDynamicNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5269 · function

```
UReplicationGraphNode * UReplicationGraphNode_GridCell::GetDynamicNode()
```

AST · строки 5269–5284

```
5271 Если (DynamicNode == nullptr)
5273   Если (CreateDynamicNodeOverride)
5275     Записывает в DynamicNode значение CreateDynamicNodeOverride(this)
5277   Иначе
5279     Записывает в DynamicNode значение CreateChildNode<UReplicationGraphNode_ActorListFrequencyBuckets>()
5283 Возвращает DynamicNode
```

<a id="sym-721429"></a>

## UReplicationGraphNode_GridCell::GetDormancyNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5286 · function

```
UReplicationGraphNode_DormancyNode * UReplicationGraphNode_GridCell::GetDormancyNode(bool bInCreateIfMissing)
```

AST · строки 5286–5294

```
5288 Если (DormancyNode == nullptr && bInCreateIfMissing)
5290   Записывает в DormancyNode значение CreateChildNode<UReplicationGraphNode_DormancyNode>()
5293 Возвращает DormancyNode
```

<a id="sym-721430"></a>

## UReplicationGraphNode_GridCell::GetAllActorsInNode_Debugging

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5296 · function

```
void UReplicationGraphNode_GridCell::GetAllActorsInNode_Debugging(TArray<FActorRepListType> & OutArray) const
```

Передаёт управление Super::GetAllActorsInNode_Debugging с аргументами OutArray. Сам вызов записан как отдельная инструкция.

AST · строки 5296–5299

```
5298 Вызывает Super::GetAllActorsInNode_Debugging(OutArray)
```

<a id="sym-721431"></a>

## UReplicationGraphNode_GridSpatialization2D::UReplicationGraphNode_GridSpatialization2D

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5306 · function

```
UReplicationGraphNode_GridSpatialization2D::UReplicationGraphNode_GridSpatialization2D()
```

AST · строки 5306–5316

```
5307 Инициализирует — : CellSize(0.f) , SpatialBias(ForceInitToZero) , ConnectionMaxZ(UE::Net::Private::RepGraphWorldMax) , GridBounds(ForceInitToZero)
5312 Записывает в bRequiresPrepareForReplicationCall значение true
5313 Записывает в bDestroyDormantDynamicActors значение CVar_RepGraph_GridSpatialization2D_DestroyDormantDynamicActorsDefault != 0
5314 Записывает в DestroyDormantDynamicActorsCellTTL значение CVar_RepGraph_DormantCellsTTLDefault
5315 Записывает в ReplicatedDormantDestructionInfosPerFrame значение CVar_RepGraph_ReplicatedDormantDestructionInfosPerFrame
```

<a id="sym-721432"></a>

## UReplicationGraphNode_GridSpatialization2D::Serialize

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5318 · function

```
void UReplicationGraphNode_GridSpatialization2D::Serialize(FArchive & Ar)
```

AST · строки 5318–5333

```
5320 Вызывает Super::Serialize(Ar)
5322 Если (Ar.IsCountingMemory())
5324   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UReplicationGraphNode_GridSpatialization2D::Serialize")
5326   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ClassRebuildDenyList", ClassRebuildDenyList.CountBytes(Ar))
5327   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("DynamicSpatializedActors", DynamicSpatializedActors.CountBytes(Ar))
5328   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("StaticSpatializedActors", StaticSpatializedActors.CountBytes(Ar))
5329   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PendingStaticSpatializedActors", PendingStaticSpatializedActors.CountBytes(Ar))
5330   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("Grid", Grid.CountBytes(Ar))
5331   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("GatheredNodes", GatheredNodes.CountBytes(Ar))
```

<a id="sym-721433"></a>

## UReplicationGraphNode_GridSpatialization2D::NotifyAddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5335 · function

```
void UReplicationGraphNode_GridSpatialization2D::NotifyAddNetworkActor(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 5335–5338

```
5337 Вызывает ensureAlwaysMsgf(false, TEXT("UReplicationGraphNode_GridSpatialization2D::NotifyAddNetworkActor should not be called directly"))
```

<a id="sym-721434"></a>

## UReplicationGraphNode_GridSpatialization2D::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5340 · function

```
bool UReplicationGraphNode_GridSpatialization2D::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound)
```

AST · строки 5340–5344

```
5342 Вызывает ensureAlwaysMsgf(false, TEXT("UReplicationGraphNode_GridSpatialization2D::NotifyRemoveNetworkActor should not be called directly"))
5343 Возвращает false
```

<a id="sym-721435"></a>

## UReplicationGraphNode_GridSpatialization2D::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5346 · function

```
bool UReplicationGraphNode_GridSpatialization2D::NotifyActorRenamed(const FRenamedReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound)
```

AST · строки 5346–5350

```
5348 Вызывает ensureAlwaysMsgf(false, TEXT("UReplicationGraphNode_GridSpatialization2D::NotifyActorRenamed should not be called directly"))
5349 Возвращает false
```

<a id="sym-721436"></a>

## UReplicationGraphNode_GridSpatialization2D::AddActor_Dormancy

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5352 · function

```
void UReplicationGraphNode_GridSpatialization2D::AddActor_Dormancy(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo)
```

AST · строки 5352–5367

```
5354 Вызывает UE_CLOGF(CVar_RepGraph_LogActorRemove>0, LogReplicationGraph, Display, "UReplicationGraphNode_GridSpatialization2D::AddActor_Dormancy %ls on %ls", *ActorInfo.Actor->GetFullName(), *GetPathName())
5356 Если (ActorRepInfo.bWantsToBeDormant)
5358   Вызывает AddActorInternal_Static(ActorInfo, ActorRepInfo, true)
5360 Иначе
5362   Вызывает AddActorInternal_Dynamic(ActorInfo)
5366 Вызывает ActorRepInfo.Events.DormancyChange.AddUObject(this, &UReplicationGraphNode_GridSpatialization2D::OnNetDormancyChange)
```

<a id="sym-721437"></a>

## UReplicationGraphNode_GridSpatialization2D::RemoveActor_Static

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5369 · function

```
void UReplicationGraphNode_GridSpatialization2D::RemoveActor_Static(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 5369–5383

```
5371 Вызывает UE_CLOGF(CVar_RepGraph_LogActorRemove>0, LogReplicationGraph, Display, "UReplicationGraphNode_GridSpatialization2D::RemoveActor_Static %ls on %ls", *ActorInfo.Actor->GetFullName(), *GetPathName())
5373 Если (GraphGlobals.IsValid())
5375   Объявляет — FGlobalActorReplicationInfo* GlobalInfo = GraphGlobals->GlobalActorReplicationInfoMap->Find(ActorInfo.Actor);
5376   Если (!GlobalInfo)
5378     Завершает вызов без значения
5381   Вызывает RemoveActorInternal_Static(ActorInfo, *GlobalInfo, GlobalInfo->bWantsToBeDormant)
```

<a id="sym-721438"></a>

## UReplicationGraphNode_GridSpatialization2D::RemoveActor_Dormancy

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5385 · function

```
void UReplicationGraphNode_GridSpatialization2D::RemoveActor_Dormancy(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 5385–5412

```
5387 Вызывает UE_CLOGF(CVar_RepGraph_LogActorRemove>0, LogReplicationGraph, Display, "UReplicationGraphNode_GridSpatialization2D::RemoveActor_Dormancy %ls on %ls", *ActorInfo.Actor->GetFullName(), *GetPathName())
5389 Если (GraphGlobals.IsValid())
5391   Объявляет — FGlobalActorReplicationInfo* ActorRepInfo = GraphGlobals->GlobalActorReplicationInfoMap->Find(ActorInfo.Actor);
5392   Если (!ActorRepInfo)
5394     Завершает вызов без значения
5397   Если (ActorRepInfo->bWantsToBeDormant)
5399     Вызывает RemoveActorInternal_Static(ActorInfo, *ActorRepInfo, true)
5401   Иначе
5403     Вызывает RemoveActorInternal_Dynamic(ActorInfo)
5410   Вызывает ActorRepInfo->Events.DormancyChange.RemoveAll(this)
```

<a id="sym-721439"></a>

## UReplicationGraphNode_GridSpatialization2D::RenameActor_Dormancy

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5414 · function

```
void UReplicationGraphNode_GridSpatialization2D::RenameActor_Dormancy(const FRenamedReplicatedActorInfo & ActorInfo)
```

AST · строки 5414–5428

```
5416 Если (GraphGlobals.IsValid())
5418   Объявляет — FGlobalActorReplicationInfo& ActorRepInfo = GraphGlobals->GlobalActorReplicationInfoMap->Get(ActorInfo.NewActorInfo.Actor);
5419   Если (ActorRepInfo.bWantsToBeDormant)
5421     Вызывает RenameActor_Static(ActorInfo)
5423   Иначе
5425     Вызывает RenameActor_Dynamic(ActorInfo)
```

<a id="sym-721440"></a>

## UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Dynamic

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5430 · function

```
void UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Dynamic(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 5430–5443

```
5432 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5433   Если (ActorInfo.Actor->bAlwaysRelevant)
5435     Вызывает UE_LOGF(LogReplicationGraph, Warning, "Always relevant actor being added to spatialized graph node. %ls", *GetNameSafe(ActorInfo.Actor))
5436     Завершает вызов без значения
5440 Вызывает UE_CLOGF(CVar_RepGraph_LogActorRemove>0, LogReplicationGraph, Display, "UReplicationGraph::AddActorInternal_Dynamic %ls", *ActorInfo.Actor->GetFullName())
5442 Вызывает DynamicSpatializedActors.Emplace(ActorInfo.Actor, ActorInfo)
```

<a id="sym-721441"></a>

## UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Static

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5445 · function

```
void UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Static(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo,bool bDormancyDriven)
```

AST · строки 5445–5470

```
5447 Объявляет — AActor* Actor = ActorInfo.Actor;
5448 Если (Actor->IsActorInitialized() == false)
5451   Цикл — for (int32 idx=PendingStaticSpatializedActors.Num()-1; idx >= 0; --idx)
5453     Если (PendingStaticSpatializedActors[idx].Actor == ActorInfo.Actor)
5455       Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Static was called on %ls when it was already in the PendingStaticSpatializedActors list!", *Actor->GetPathName())
5456       Завершает вызов без значения
5460   Вызывает PendingStaticSpatializedActors.Emplace(ActorInfo.Actor, bDormancyDriven)
5461   Завершает вызов без значения
5464 Если (CVar_RepGraph_Verify)
5466   Вызывает ensureMsgf(PendingStaticSpatializedActors.Contains(ActorInfo.Actor) == false, TEXT("UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Static was called on %s when it was already in the PendingStaticSpatializedActors list!"), *Actor->GetPathName())
5469 Вызывает AddActorInternal_Static_Implementation(ActorInfo, ActorRepInfo, bDormancyDriven)
```

<a id="sym-721442"></a>

## UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Static_Implementation

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5472 · function

```
void UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Static_Implementation(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo,bool bDormancyDriven)
```

AST · строки 5472–5495

```
5474 Объявляет — AActor* Actor = ActorInfo.Actor;
5475 Объявляет — const FVector Location3D = Actor->GetActorLocation();
5476 Записывает в ActorRepInfo.WorldLocation значение Location3D
5478 Если (CVar_RepGraph_LogActorAdd)
5480   Вызывает UE_LOGF(LogReplicationGraph, Display, "UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Static placing %ls into static grid at %ls", *Actor->GetPathName(), *ActorRepInfo.WorldLocation.ToString())
5483 Если (WillActorLocationGrowSpatialBounds(Location3D))
5485   Вызывает HandleActorOutOfSpatialBounds(Actor, Location3D, true)
5488 Вызывает StaticSpatializedActors.Emplace(Actor, FCachedStaticActorInfo(ActorInfo, bDormancyDriven))
5491 Если (!bNeedsRebuild)
5493   Вызывает PutStaticActorIntoCell(ActorInfo, ActorRepInfo, bDormancyDriven)
```

<a id="sym-721443"></a>

## UReplicationGraphNode_GridSpatialization2D::RemoveActorInternal_Dynamic

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5497 · function

```
void UReplicationGraphNode_GridSpatialization2D::RemoveActorInternal_Dynamic(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 5497–5519

```
5499 Если (FCachedDynamicActorInfo* DynamicActorInfo = DynamicSpatializedActors.Find(ActorInfo.Actor))
5501   Если (DynamicActorInfo->CellInfo.IsValid())
5503     Вызывает GetGridNodesForActor(ActorInfo.Actor, DynamicActorInfo->CellInfo, GatheredNodes)
5504     Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
5506       Вызывает Node->RemoveDynamicActor(ActorInfo)
5509   Вызывает DynamicSpatializedActors.Remove(ActorInfo.Actor)
5511 Иначе
5513   Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraphNode_Simple2DSpatialization::RemoveActorInternal_Dynamic attempted remove %ls from streaming dynamic list but it was not there.", *GetActorRepListTypeDebugString(ActorInfo.Actor))
5514   Если (StaticSpatializedActors.Remove(ActorInfo.Actor) > 0)
5516     Вызывает UE_LOGF(LogReplicationGraph, Warning, "   It was in StaticSpatializedActors!")
```

<a id="sym-721444"></a>

## UReplicationGraphNode_GridSpatialization2D::RemoveActorInternal_Static

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5521 · function

```
void UReplicationGraphNode_GridSpatialization2D::RemoveActorInternal_Static(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo,bool bWasAddedAsDormantActor)
```

AST · строки 5521–5567

```
5523 Если (StaticSpatializedActors.Remove(ActorInfo.Actor) <= 0)
5526   Цикл — for (int32 idx=PendingStaticSpatializedActors.Num()-1; idx >= 0; --idx)
5528     Если (PendingStaticSpatializedActors[idx].Actor == ActorInfo.Actor)
5530       Вызывает PendingStaticSpatializedActors.RemoveAtSwap(idx, EAllowShrinking::No)
5531       Завершает вызов без значения
5535   Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraphNode_Simple2DSpatialization::RemoveActorInternal_Static attempted remove %ls from static list but it was not there.", *GetActorRepListTypeDebugString(ActorInfo.Actor))
5536   Если (DynamicSpatializedActors.Remove(ActorInfo.Actor) > 0)
5538     Вызывает UE_LOGF(LogReplicationGraph, Warning, "   It was in DynamicStreamingSpatializedActors!")
5543 Вызывает GetGridNodesForActor(ActorInfo.Actor, ActorRepInfo, GatheredNodes)
5544 Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
5546   Вызывает Node->RemoveStaticActor(ActorInfo, ActorRepInfo, bWasAddedAsDormantActor)
5549 Если (CVar_RepGraph_Verify)
5552   Объявляет — TArray<FActorRepListType> AllActors;
5553   Перебор — for (auto& InnerArray : Grid)
5555     Перебор — for (UReplicationGraphNode_GridCell* N : InnerArray)
5557       Если (N)
5559         Вызывает AllActors.Reset()
5560         Вызывает N->GetAllActorsInNode_Debugging(AllActors)
5562         Вызывает ensureMsgf(AllActors.Contains(ActorInfo.Actor) == false, TEXT("Actor still in a node after removal!. %s. Removal Location: %s"), *N->GetPathName(), *ActorRepInfo.WorldLocation.ToString())
```

<a id="sym-721445"></a>

## UReplicationGraphNode_GridSpatialization2D::RenameActor_Static

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5569 · function

```
void UReplicationGraphNode_GridSpatialization2D::RenameActor_Static(const FRenamedReplicatedActorInfo & ActorInfo)
```

AST · строки 5569–5604

```
5571 Объявляет — FCachedStaticActorInfo* StaticFoundInfo = StaticSpatializedActors.Find(ActorInfo.NewActorInfo.Actor);
5572 Если (StaticFoundInfo)
5574   Записывает в StaticFoundInfo->ActorInfo.StreamingLevelName значение ActorInfo.NewActorInfo.StreamingLevelName
5576 Иначе
5579   Перебор — for (const FPendingStaticActors& Pending : PendingStaticSpatializedActors)
5581     Если (Pending.Actor == ActorInfo.OldActorInfo.Actor)
5584       Завершает вызов без значения
5588   Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraphNode_GridSpatialization2D::RenameActor_Static attempted rename %ls from static list but it was not there.", *GetActorRepListTypeDebugString(ActorInfo.NewActorInfo.Actor))
5589   Объявляет — FCachedDynamicActorInfo* DynamicFoundInfo = DynamicSpatializedActors.Find(ActorInfo.NewActorInfo.Actor);
5590   Если (DynamicFoundInfo)
5592     Записывает в DynamicFoundInfo->ActorInfo.StreamingLevelName значение ActorInfo.NewActorInfo.StreamingLevelName
5593     Вызывает UE_LOGF(LogReplicationGraph, Warning, "   It was in DynamicSpatializedActors!")
5598 Объявляет — FGlobalActorReplicationInfo& GlobalInfo = GraphGlobals->GlobalActorReplicationInfoMap->Get(ActorInfo.NewActorInfo.Actor);
5599 Вызывает GetGridNodesForActor(ActorInfo.NewActorInfo.Actor, GlobalInfo, GatheredNodes)
5600 Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
5602   Вызывает Node->RenameStaticActor(ActorInfo, GlobalInfo.bWantsToBeDormant)
```

<a id="sym-721446"></a>

## UReplicationGraphNode_GridSpatialization2D::RenameActor_Dynamic

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5606 · function

```
void UReplicationGraphNode_GridSpatialization2D::RenameActor_Dynamic(const FRenamedReplicatedActorInfo & ActorInfo)
```

AST · строки 5606–5632

```
5608 Объявляет — FCachedDynamicActorInfo* DynamicFoundInfo = DynamicSpatializedActors.Find(ActorInfo.NewActorInfo.Actor);
5609 Если (DynamicFoundInfo)
5611   Если (DynamicFoundInfo->CellInfo.IsValid())
5613     Вызывает GetGridNodesForActor(ActorInfo.NewActorInfo.Actor, DynamicFoundInfo->CellInfo, GatheredNodes)
5614     Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
5616       Вызывает Node->RenameDynamicActor(ActorInfo)
5619   Записывает в DynamicFoundInfo->ActorInfo.StreamingLevelName значение ActorInfo.NewActorInfo.StreamingLevelName
5621 Иначе
5623   Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraphNode_GridSpatialization2D::RenameActor_Dynamic attempted rename %ls from streaming dynamic list but it was not there.", *GetActorRepListTypeDebugString(ActorInfo.NewActorInfo.Actor))
5625   Объявляет — FCachedStaticActorInfo* StaticFoundInfo = StaticSpatializedActors.Find(ActorInfo.NewActorInfo.Actor);
5626   Если (StaticFoundInfo)
5628     Записывает в StaticFoundInfo->ActorInfo.StreamingLevelName значение ActorInfo.NewActorInfo.StreamingLevelName
5629     Вызывает UE_LOGF(LogReplicationGraph, Warning, "   It was in StaticSpatializedActors!")
```

<a id="sym-721447"></a>

## UReplicationGraphNode_GridSpatialization2D::OnNetDormancyChange

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5634 · function

```
void UReplicationGraphNode_GridSpatialization2D::OnNetDormancyChange(FActorRepListType Actor,FGlobalActorReplicationInfo & GlobalInfo,ENetDormancy NewValue,ENetDormancy OldValue)
```

AST · строки 5634–5652

```
5636 Объявляет — const bool bCurrentShouldBeStatic = NewValue > DORM_Awake;
5637 Объявляет — const bool bPreviousShouldBeStatic = OldValue > DORM_Awake;
5639 Если (bCurrentShouldBeStatic && !bPreviousShouldBeStatic)
5642   Объявляет — FNewReplicatedActorInfo ActorInfo(Actor);
5643   Вызывает RemoveActorInternal_Dynamic(ActorInfo)
5644   Вызывает AddActorInternal_Static(ActorInfo, GlobalInfo, true)
5646 Иначе
5646   Если (!bCurrentShouldBeStatic && bPreviousShouldBeStatic)
5648     Объявляет — FNewReplicatedActorInfo ActorInfo(Actor);
5649     Вызывает RemoveActorInternal_Static(ActorInfo, GlobalInfo, true)
5650     Вызывает AddActorInternal_Dynamic(ActorInfo)
```

<a id="sym-721448"></a>

## UReplicationGraphNode_GridSpatialization2D::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5654 · function

```
void UReplicationGraphNode_GridSpatialization2D::NotifyResetAllNetworkActors()
```

AST · строки 5654–5660

```
5656 Вызывает StaticSpatializedActors.Reset()
5657 Вызывает DynamicSpatializedActors.Reset()
5658 Вызывает PendingStaticSpatializedActors.Reset()
5659 Вызывает Super::NotifyResetAllNetworkActors()
```

<a id="sym-721449"></a>

## UReplicationGraphNode_GridSpatialization2D::PutStaticActorIntoCell

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5662 · function

```
void UReplicationGraphNode_GridSpatialization2D::PutStaticActorIntoCell(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo,bool bDormancyDriven)
```

AST · строки 5662–5669

```
5664 Вызывает GetGridNodesForActor(ActorInfo.Actor, ActorRepInfo, GatheredNodes)
5665 Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
5667   Вызывает Node->AddStaticActor(ActorInfo, ActorRepInfo, bDormancyDriven)
```

<a id="sym-721450"></a>

## UReplicationGraphNode_GridSpatialization2D::GetGridNodesForActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5671 · function

```
void UReplicationGraphNode_GridSpatialization2D::GetGridNodesForActor(FActorRepListType Actor,const FGlobalActorReplicationInfo & ActorRepInfo,TArray<UReplicationGraphNode_GridCell * > & OutNodes)
```

AST · строки 5671–5675

```
5673 Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraphNode_GridSpatialization2D_GetGridNodesForActor)
5674 Вызывает GetGridNodesForActor(Actor, GetCellInfoForActor(Actor, ActorRepInfo.WorldLocation, ActorRepInfo.Settings.GetCullDistance()), OutNodes)
```

<a id="sym-721451"></a>

## UReplicationGraphNode_GridSpatialization2D::SetBiasAndGridBounds

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5677 · function

```
void UReplicationGraphNode_GridSpatialization2D::SetBiasAndGridBounds(const FBox & GridBox)
```

AST · строки 5677–5686

```
5679 Объявляет — using namespace UE::Net::Private;
5681 Объявляет — const FVector2D BoxMin2D = FVector2D(GridBox.Min);
5682 Объявляет — const FVector2D BoxMax2D = FVector2D(GridBox.Max);
5684 Записывает в SpatialBias значение BoxMin2D
5685 Записывает в GridBounds значение FBox( FVector(BoxMin2D, -RepGraphHalfWorldMax), FVector(BoxMax2D, RepGraphHalfWorldMax) )
```

<a id="sym-721452"></a>

## UReplicationGraphNode_GridSpatialization2D::GetCellInfoForActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5688 · function

```
UReplicationGraphNode_GridSpatialization2D::FActorCellInfo UReplicationGraphNode_GridSpatialization2D::GetCellInfoForActor(FActorRepListType Actor,const FVector & Location3D,float CullDistance)
```

AST · строки 5688–5743

```
5690 Объявляет — using namespace UE::Net::Private;
5692 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5693   Если (CullDistance <= 0.f)
5695     Вызывает UE_LOGF(LogReplicationGraph, Warning, "::GetGridNodesForActor called on %ls when its CullDistance = %.2f. (Must be > 0)", *GetActorRepListTypeDebugString(Actor), CullDistance)
5699 Объявляет — FVector ClampedLocation = Location3D;
5702 Если (Location3D.X < -RepGraphHalfWorldMax || Location3D.X > RepGraphHalfWorldMax || Location3D.Y < -RepGraphHalfWorldMax || Location3D.Y > RepGraphHalfWorldMax || Location3D.Z < -RepGraphHalfWorldMax || Location3D.Z > RepGraphHalfWorldMax)
5706   Объявляет — FGlobalActorReplicationInfo& ActorRepInfo = GraphGlobals->GlobalActorReplicationInfoMap->Get(Actor);
5707   Если (!ActorRepInfo.bWasWorldLocClamped)
5709     Вызывает UE_LOGF(LogReplicationGraph, Warning, "GetCellInfoForActor: Actor %ls is outside world bounds with a location of %ls. Clamping grid location to world bounds.", *GetFullNameSafe(Actor), *Location3D.ToString())
5710     Записывает в ActorRepInfo.bWasWorldLocClamped значение true
5712   Записывает в ClampedLocation значение Location3D.BoundToCube(RepGraphHalfWorldMax)
5715 Если (!ensureMsgf(!ClampedLocation.ContainsNaN(), TEXT("GetCellInfoForActor: Actor %s has an invalid location of %s, defaulting to the origin."), *GetFullNameSafe(Actor), *ClampedLocation.ToString()))
5717   Записывает в ClampedLocation значение FVector::ZeroVector
5720 Объявляет — FActorCellInfo CellInfo;
5721 Объявляет — const FVector::FReal LocationBiasX = (ClampedLocation.X - SpatialBias.X);
5722 Объявляет — const FVector::FReal LocationBiasY = (ClampedLocation.Y - SpatialBias.Y);
5724 Объявляет — const FVector::FReal Dist = CullDistance;
5725 Объявляет — const FVector::FReal MinX = FMath::Max(0, LocationBiasX - Dist);
5726 Объявляет — const FVector::FReal MinY = FMath::Max(0, LocationBiasY - Dist);
5727 Объявляет — FVector::FReal MaxX = LocationBiasX + Dist;
5728 Объявляет — FVector::FReal MaxY = LocationBiasY + Dist;
5730 Если (GridBounds.IsValid)
5732   Объявляет — const FVector BoundSize = GridBounds.GetSize();
5733   Записывает в MaxX значение FMath::Min(MaxX, BoundSize.X)
5734   Записывает в MaxY значение FMath::Min(MaxY, BoundSize.Y)
5737 Записывает в CellInfo.StartX значение FMath::Max<int32>(0, UE::LWC::FloatToIntCastChecked<int32>(MinX / CellSize))
5738 Записывает в CellInfo.StartY значение FMath::Max<int32>(0, UE::LWC::FloatToIntCastChecked<int32>(MinY / CellSize))
5740 Записывает в CellInfo.EndX значение FMath::Max<int32>(0, UE::LWC::FloatToIntCastChecked<int32>(MaxX / CellSize))
5741 Записывает в CellInfo.EndY значение FMath::Max<int32>(0, UE::LWC::FloatToIntCastChecked<int32>(MaxY / CellSize))
5742 Возвращает CellInfo
```

<a id="sym-721453"></a>

## UReplicationGraphNode_GridSpatialization2D::GetGridNodesForActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5745 · function

```
void UReplicationGraphNode_GridSpatialization2D::GetGridNodesForActor(FActorRepListType Actor,const UReplicationGraphNode_GridSpatialization2D::FActorCellInfo & CellInfo,TArray<UReplicationGraphNode_GridCell * > & OutNodes)
```

AST · строки 5745–5790

```
5747 Если (!ensure(CellInfo.IsValid()))
5749   Завершает вызов без значения
5752 Вызывает OutNodes.Reset()
5754 Объявляет — const int32 StartX = CellInfo.StartX;
5755 Объявляет — const int32 StartY = CellInfo.StartY;
5756 Объявляет — const int32 EndX = CellInfo.EndX;
5757 Объявляет — const int32 EndY = CellInfo.EndY;
5759 Если (Grid.Num() <= EndX)
5761   Вызывает Grid.SetNum(EndX+1)
5764 Цикл — for (int32 X = StartX; X <= EndX; X++)
5766   Объявляет — TArray<UReplicationGraphNode_GridCell*>& GridY = Grid[X];
5767   Если (GridY.Num() <= EndY)
5769     Вызывает GridY.SetNum(EndY+1)
5772   Цикл — for (int32 Y = StartY; Y <= EndY; Y++)
5774     Объявляет — UReplicationGraphNode_GridCell* NodePtr = GetCellNode(GridY[Y]);
5775     Вызывает OutNodes.Add(NodePtr)
```

<a id="sym-721454"></a>

## UReplicationGraphNode_GridSpatialization2D::WillActorLocationGrowSpatialBounds

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5792 · function

```
bool UReplicationGraphNode_GridSpatialization2D::WillActorLocationGrowSpatialBounds(const FVector & Location) const
```

AST · строки 5792–5796

```
5795 Возвращает GridBounds.IsValid ? false : (SpatialBias.X > Location.X || SpatialBias.Y > Location.Y)
```

<a id="sym-721455"></a>

## UReplicationGraphNode_GridSpatialization2D::HandleActorOutOfSpatialBounds

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5798 · function

```
void UReplicationGraphNode_GridSpatialization2D::HandleActorOutOfSpatialBounds(AActor * Actor,const FVector & Location3D,const bool bStaticActor)
```

AST · строки 5798–5822

```
5801 Если (ClassRebuildDenyList.Get(Actor->GetClass()) != nullptr)
5803   Завершает вызов без значения
5806 Объявляет — const bool bOldNeedRebuild = bNeedsRebuild;
5807 Если (SpatialBias.X > Location3D.X)
5809   Записывает в bNeedsRebuild значение true
5810   Записывает в SpatialBias.X значение Location3D.X - (CellSize / 2.f)
5812 Если (SpatialBias.Y > Location3D.Y)
5814   Записывает в bNeedsRebuild значение true
5815   Записывает в SpatialBias.Y значение Location3D.Y - (CellSize / 2.f)
5818 Если (bNeedsRebuild && !bOldNeedRebuild)
5820   Вызывает UE_LOGF(LogReplicationGraph, Warning, "Spatialization Rebuild caused by: %ls at %ls. New Bias: %ls. IsStatic: %d", *Actor->GetPathName(), *Location3D.ToString(), *SpatialBias.ToString(), (int32)bStaticActor)
```

<a id="sym-721456"></a>

## UReplicationGraphNode_GridSpatialization2D::PrepareForReplication

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 5833 · function

```
void UReplicationGraphNode_GridSpatialization2D::PrepareForReplication()
```

AST с фрагментами · строки 5833–6236

```
5835 Ветка препроцессора — #if WITH_SERVER_CODE
5836   Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraphNode_GridSpatialization2D_PrepareForReplication)
5838   Объявляет — FGlobalActorReplicationInfoMap* GlobalRepMap = GraphGlobals.IsValid() ? GraphGlobals->GlobalActorReplicationInfoMap : nullptr;
5839   Вызывает check(GlobalRepMap)
5841   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5842     Если (CVar_RepGraph_Spatial_BiasCreep != 0.f)
5844       Обновляет SpatialBias.X операцией += с CVar_RepGraph_Spatial_BiasCreep
5845       Обновляет SpatialBias.Y операцией += с CVar_RepGraph_Spatial_BiasCreep
5846       Записывает в bNeedsRebuild значение true
5852     Если (CVar_RepGraph_Spatial_PauseDynamic == 0)
5855       Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraphNode_GridSpatialization2D_BuildDynamic)
5857       Перебор — for (auto& MapIt : DynamicSpatializedActors)
5859         Объявляет — FActorRepListType& DynamicActor = MapIt.Key;
5860         Объявляет — FCachedDynamicActorInfo& DynamicActorInfo = MapIt.Value;
5861         Объявляет — FActorCellInfo& PreviousCellInfo = DynamicActorInfo.CellInfo;
5862         Объявляет — FNewReplicatedActorInfo& ActorInfo = DynamicActorInfo.ActorInfo;
5864         Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5865           Если (!IsActorValidForReplicationGather(DynamicActor))
5867             Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraphNode_GridSpatialization2D::PrepareForReplication: Dynamic Actor no longer ready for replication")
5868             Вызывает UE_LOGF(LogReplicationGraph, Warning, "%ls", *GetNameSafe(DynamicActor))
5869             Переходит к следующей итерации — continue;
5874         Объявляет — FGlobalActorReplicationInfo& ActorRepInfo = GlobalRepMap->Get(DynamicActor);
5877         Объявляет — const FVector Location3D = DynamicActor->GetActorLocation();
5878         Записывает в ActorRepInfo.WorldLocation значение Location3D
5880         Если (WillActorLocationGrowSpatialBounds(Location3D))
5882           Вызывает HandleActorOutOfSpatialBounds(DynamicActor, Location3D, false)
5885         Если (!bNeedsRebuild)
5888           Объявляет — const FActorCellInfo NewCellInfo = GetCellInfoForActor(DynamicActor, Location3D, ActorRepInfo.Settings.GetCullDistance());
5890           Если (PreviousCellInfo.IsValid())
5892             Объявляет — bool bDirty = false;
5894             Если (UNLIKELY(NewCellInfo.StartX > PreviousCellInfo.EndX || NewCellInfo.EndX < PreviousCellInfo.StartX || NewCellInfo.StartY > PreviousCellInfo.EndY || NewCellInfo.EndY < PreviousCellInfo.StartY))
5899               Записывает в bDirty значение true
5901               Вызывает GetGridNodesForActor(DynamicActor, PreviousCellInfo, GatheredNodes)
5902               Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
5904                 Вызывает Node->RemoveDynamicActor(ActorInfo)
5907               Вызывает GetGridNodesForActor(DynamicActor, NewCellInfo, GatheredNodes)
5908               Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
5910                 Вызывает Node->AddDynamicActor(ActorInfo)
5913             Иначе
5917               Если (PreviousCellInfo.StartX < NewCellInfo.StartX)
5920                 Записывает в bDirty значение true
5922                 Цикл — for (int32 X = PreviousCellInfo.StartX; X < NewCellInfo.StartX; ++X)
5924                   Объявляет — auto& GridX = GetGridX(X);
5925                   Цикл — for (int32 Y = PreviousCellInfo.StartY; Y <= PreviousCellInfo.EndY; ++Y)
5927                     Если (auto& Node = GetCell(GridX, Y))
5929                       Вызывает Node->RemoveDynamicActor(ActorInfo)
5934               Иначе
5934                 Если (PreviousCellInfo.StartX > NewCellInfo.StartX)
5937                   Записывает в bDirty значение true
5939                   Цикл — for (int32 X = NewCellInfo.StartX; X < PreviousCellInfo.StartX; ++X)
5941                     Объявляет — auto& GridX = GetGridX(X);
5942                     Цикл — for (int32 Y = NewCellInfo.StartY; Y <= NewCellInfo.EndY; ++Y)
5944                       Вызывает GetCellNode(GetCell(GridX,Y))->AddDynamicActor(ActorInfo)
5950               Если (PreviousCellInfo.EndX < NewCellInfo.EndX)
5953                 Записывает в bDirty значение true
5955                 Цикл — for (int32 X = PreviousCellInfo.EndX+1; X <= NewCellInfo.EndX; ++X)
5957                   Объявляет — auto& GridX = GetGridX(X);
5958                   Цикл — for (int32 Y = NewCellInfo.StartY; Y <= NewCellInfo.EndY; ++Y)
5960                     Вызывает GetCellNode(GetCell(GridX,Y))->AddDynamicActor(ActorInfo)
5965               Иначе
5965                 Если (PreviousCellInfo.EndX > NewCellInfo.EndX)
5968                   Записывает в bDirty значение true
5970                   Цикл — for (int32 X = NewCellInfo.EndX+1; X <= PreviousCellInfo.EndX; ++X)
5972                     Объявляет — auto& GridX = GetGridX(X);
5973                     Цикл — for (int32 Y = PreviousCellInfo.StartY; Y <= PreviousCellInfo.EndY; ++Y)
5975                       Если (auto& Node = GetCell(GridX, Y))
5977                         Вызывает Node->RemoveDynamicActor(ActorInfo)
5986               Объявляет — const int32 StartX = FMath::Max<int32>(NewCellInfo.StartX, PreviousCellInfo.StartX);
5987               Объявляет — const int32 EndX = FMath::Min<int32>(NewCellInfo.EndX, PreviousCellInfo.EndX);
5989               Если (PreviousCellInfo.StartY < NewCellInfo.StartY)
5992                 Записывает в bDirty значение true
5994                 Цикл — for (int32 X = StartX; X <= EndX; ++X)
5996                   Объявляет — auto& GridX = GetGridX(X);
5997                   Цикл — for (int32 Y = PreviousCellInfo.StartY; Y < NewCellInfo.StartY; ++Y)
5999                     Если (auto& Node = GetCell(GridX, Y))
6001                       Вызывает Node->RemoveDynamicActor(ActorInfo)
6006               Иначе
6006                 Если (PreviousCellInfo.StartY > NewCellInfo.StartY)
6009                   Записывает в bDirty значение true
6011                   Цикл — for (int32 X = StartX; X <= EndX; ++X)
6013                     Объявляет — auto& GridX = GetGridX(X);
6014                     Цикл — for (int32 Y = NewCellInfo.StartY; Y < PreviousCellInfo.StartY; ++Y)
6016                       Вызывает GetCellNode(GetCell(GridX,Y))->AddDynamicActor(ActorInfo)
6021               Если (PreviousCellInfo.EndY < NewCellInfo.EndY)
6024                 Записывает в bDirty значение true
6026                 Цикл — for (int32 X = StartX; X <= EndX; ++X)
6028                   Объявляет — auto& GridX = GetGridX(X);
6029                   Цикл — for (int32 Y = PreviousCellInfo.EndY+1; Y <= NewCellInfo.EndY; ++Y)
6031                     Вызывает GetCellNode(GetCell(GridX,Y))->AddDynamicActor(ActorInfo)
6035               Иначе
6035                 Если (PreviousCellInfo.EndY > NewCellInfo.EndY)
6038                   Записывает в bDirty значение true
6040                   Цикл — for (int32 X = StartX; X <= EndX; ++X)
6042                     Объявляет — auto& GridX = GetGridX(X);
6043                     Цикл — for (int32 Y = NewCellInfo.EndY+1; Y <= PreviousCellInfo.EndY; ++Y)
6045                       Если (auto& Node = GetCell(GridX, Y))
6047                         Вызывает Node->RemoveDynamicActor(ActorInfo)
6054             Если (bDirty)
6056               Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
6057                 Если (CVar_RepGraph_Spatial_DebugDynamic)
6059                   Объявляет — auto CellInfoStr = [](const FActorCellInfo& CellInfo) { return FString::Printf(TEXT("[%d,%d]-[%d,%d]"), CellInfo.StartX, CellInfo.StartY, CellInfo.EndX, CellInfo.EndY); };
6060                   Вызывает UE_LOGF(LogReplicationGraph, Display, "%ls moved cells. From %ls to %ls", *GetActorRepListTypeDebugString(DynamicActor), *CellInfoStr(PreviousCellInfo), *CellInfoStr(NewCellInfo))
6062                   Объявляет — const int32 MinX = FMath::Min<int32>(PreviousCellInfo.StartX, NewCellInfo.StartX);
6063                   Объявляет — const int32 MinY = FMath::Min<int32>(PreviousCellInfo.StartY, NewCellInfo.StartY);
6064                   Объявляет — const int32 MaxX = FMath::Max<int32>(PreviousCellInfo.EndX, NewCellInfo.EndX);
6065                   Объявляет — const int32 MaxY = FMath::Max<int32>(PreviousCellInfo.EndY, NewCellInfo.EndY);
6068                   Цикл — for (int32 Y = MinY; Y <= MaxY; ++Y)
6070                     Объявляет — FString Str = FString::Printf(TEXT("[%d]   "), Y);
6071                     Цикл — for (int32 X = MinX; X <= MaxX; ++X)
6073                       Объявляет — const bool bShouldBeInOld = (X >= PreviousCellInfo.StartX && X <= PreviousCellInfo.EndX) && (Y >= PreviousCellInfo.StartY && Y <= PreviousCellInfo.EndY);
6074                       Объявляет — const bool bShouldBeInNew = (X >= NewCellInfo.StartX && X <= NewCellInfo.EndX) && (Y >= NewCellInfo.StartY && Y <= NewCellInfo.EndY);
6076                       Объявляет — bool bInCell = false;
6077                       Если (auto& Node = GetCell(GetGridX(X),Y))
6079                         Объявляет — TArray<FActorRepListType> ActorsInCell;
6080                         Вызывает Node->GetAllActorsInNode_Debugging(ActorsInCell)
6081                         Перебор — for (auto ActorInCell : ActorsInCell)
6083                           Если (ActorInCell == DynamicActor)
6085                             Если (bInCell)
6087                               Вызывает UE_LOGF(LogReplicationGraph, Warning, "  Actor is in cell multiple times! [%d, %d]", X, Y)
6089                             Записывает в bInCell значение true
6094                       Если (bShouldBeInOld && bShouldBeInNew && bInCell)
6097                         Обновляет Str операцией += с "* "
6099                       Иначе
6099                         Если (!bShouldBeInOld && bShouldBeInNew && bInCell)
6102                           Обновляет Str операцией += с "+ "
6104                         Иначе
6104                           Если (bShouldBeInOld && !bShouldBeInNew && !bInCell)
6107                             Обновляет Str операцией += с "- "
6109                           Иначе
6109                             Если (!bShouldBeInOld && !bShouldBeInNew && !bInCell)
6112                               Обновляет Str операцией += с "  "
6114                             Иначе
6116                               Вызывает UE_LOGF(LogReplicationGraph, Warning, "  Bad update! Cell [%d,%d]. ShouldBeInOld: %d. ShouldBeInNew: %d. IsInCell: %d", X, Y, bShouldBeInOld, bShouldBeInNew, bInCell)
6117                               Обновляет Str операцией += с "! "
6121                     Вызывает UE_LOGF(LogReplicationGraph, Display, "%ls", *Str)
6126               Записывает в PreviousCellInfo значение NewCellInfo
6129           Иначе
6132             Вызывает GetGridNodesForActor(DynamicActor, NewCellInfo, GatheredNodes)
6133             Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
6135               Вызывает Node->AddDynamicActor(ActorInfo)
6138             Записывает в PreviousCellInfo значение NewCellInfo
6147     Цикл — for (int32 idx=PendingStaticSpatializedActors.Num()-1; idx>=0; --idx)
6149       Объявляет — FPendingStaticActors& PendingStaticActor = PendingStaticSpatializedActors[idx];
6150       Если (PendingStaticActor.Actor->IsActorInitialized() == false)
6152         Переходит к следующей итерации — continue;
6155       Объявляет — FNewReplicatedActorInfo NewActorInfo(PendingStaticActor.Actor);
6156       Объявляет — FGlobalActorReplicationInfo& GlobalInfo = GraphGlobals->GlobalActorReplicationInfoMap->Get(PendingStaticActor.Actor);
6158       Вызывает AddActorInternal_Static_Implementation(NewActorInfo, GlobalInfo, PendingStaticActor.DormancyDriven)
6160       Вызывает PendingStaticSpatializedActors.RemoveAtSwap(idx, EAllowShrinking::No)
6166     Если (bNeedsRebuild)
6168       Вызывает QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraphNode_GridSpatialization2D_RebuildAll)
6170       Вызывает UE_LOGF(LogReplicationGraph, Warning, "Rebuilding spatialization graph for bias %ls", *SpatialBias.ToString())
6173       Объявляет — int32 GridsDestroyed(0);
6174       Перебор — for (auto& InnerArray : Grid)
6176         Перебор — for (UReplicationGraphNode_GridCell*& N : InnerArray)
6178           Если (N)
6180             Вызывает N->TearDown()
6181             Записывает в N значение nullptr
6182             Операция — ++GridsDestroyed
6189       Если (GridsDestroyed >= CVar_RepGraph_NbDestroyedGridsToTriggerGC)
6191         Вызывает GEngine->ForceGarbageCollection(true)
6194       Вызывает CleanChildNodes(NodeOrdering::IgnoreOrdering)
6196       Перебор — for (auto& MapIt : DynamicSpatializedActors)
6198         Объявляет — FActorRepListType& DynamicActor = MapIt.Key;
6199         Если (ensureMsgf(IsActorValidForReplicationGather(DynamicActor), TEXT("%s not ready for replication."), *GetNameSafe(DynamicActor)))
6201           Объявляет — FCachedDynamicActorInfo& DynamicActorInfo = MapIt.Value;
6202           Объявляет — FActorCellInfo& PreviousCellInfo = DynamicActorInfo.CellInfo;
6203           Объявляет — FNewReplicatedActorInfo& ActorInfo = DynamicActorInfo.ActorInfo;
6205           Объявляет — const FVector Location3D = DynamicActor->GetActorLocation();
6207           Объявляет — FGlobalActorReplicationInfo& ActorRepInfo = GlobalRepMap->Get(DynamicActor);
6208           Записывает в ActorRepInfo.WorldLocation значение Location3D
6210           Объявляет — const FActorCellInfo NewCellInfo = GetCellInfoForActor(DynamicActor, Location3D, ActorRepInfo.Settings.GetCullDistance());
6212           Вызывает GetGridNodesForActor(DynamicActor, NewCellInfo, GatheredNodes)
6213           Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
6215             Вызывает Node->AddDynamicActor(ActorInfo)
6218           Записывает в PreviousCellInfo значение NewCellInfo
6222       Перебор — for (auto& MapIt : StaticSpatializedActors)
6224         Объявляет — FActorRepListType& StaticActor = MapIt.Key;
6225         Объявляет — FCachedStaticActorInfo& StaticActorInfo = MapIt.Value;
6227         Если (ensureMsgf(IsActorValidForReplicationGather(StaticActor), TEXT("%s not ready for replication."), *GetNameSafe(StaticActor)))
6229           Вызывает PutStaticActorIntoCell(StaticActorInfo.ActorInfo, GlobalRepMap->Get(StaticActor), StaticActorInfo.bDormancyDriven)
6233       Записывает в bNeedsRebuild значение false
```

<a id="sym-721457"></a>

## UReplicationGraphNode_GridSpatialization2D::PrepareForReplication::__anon6ee3c26b1102

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6059 · function

```
UReplicationGraphNode_GridSpatialization2D::PrepareForReplication::__anon6ee3c26b1102(const FActorCellInfo& CellInfo)
```

Лямбда AST · строки 6059–6059

```
6059 Захват лямбды — []
6059 Возвращает FString::Printf(TEXT("[%d,%d]-[%d,%d]"), CellInfo.StartX, CellInfo.StartY, CellInfo.EndX, CellInfo.EndY)
```

<a id="sym-721458"></a>

## UReplicationGraphNode_GridSpatialization2D::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6238 · function

```
void UReplicationGraphNode_GridSpatialization2D::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

AST · строки 6238–6455

```
6240 Объявляет — using namespace UE::Net::Private;
6242 Ветка препроцессора — #if WITH_SERVER_CODE
6243   Объявляет — TArray<FIntPoint, FReplicationGraphConnectionsAllocator> UniqueCurrentGridCells;
6248   Перебор — for (const FNetViewer& CurViewer : Params.Viewers)
6250     Если (CurViewer.ViewLocation.Z > ConnectionMaxZ)
6252       Переходит к следующей итерации — continue;
6256     Объявляет — FVector ClampedViewLoc = CurViewer.ViewLocation;
6257     Если (GridBounds.IsValid)
6259       Записывает в ClampedViewLoc значение GridBounds.GetClosestPointTo(ClampedViewLoc)
6261     Иначе
6264       Записывает в ClampedViewLoc значение ClampedViewLoc.BoundToCube(RepGraphHalfWorldMax)
6268     Объявляет — int32 CellX = UE::LWC::FloatToIntCastChecked<int32>((ClampedViewLoc.X - SpatialBias.X) / CellSize);
6269     Если (CellX < 0)
6271       Вызывает UE_LOGF(LogReplicationGraph, Verbose, "Net view location.X %ls is less than the spatial bias %ls for %ls", *ClampedViewLoc.ToString(), *SpatialBias.ToString(), CurViewer.Connection ? *CurViewer.Connection->Describe() : TEXT("NONE"))
6272       Записывает в CellX значение 0
6275     Объявляет — int32 CellY = UE::LWC::FloatToIntCastChecked<int32>((ClampedViewLoc.Y - SpatialBias.Y) / CellSize);
6276     Если (CellY < 0)
6278       Вызывает UE_LOGF(LogReplicationGraph, Verbose, "Net view location.Y %ls is less than the spatial bias %ls for %ls", *ClampedViewLoc.ToString(), *SpatialBias.ToString(), CurViewer.Connection ? *CurViewer.Connection->Describe() : TEXT("NONE"))
6279       Записывает в CellY значение 0
6282     Объявляет — FIntPoint CurGridCell {CellX, CellY};
6285     Если (!UniqueCurrentGridCells.Contains(CurGridCell))
6287       Если (UReplicationGraphNode_GridCell* CellNode = GetCell(GetGridX(CellX), CellY))
6289         Вызывает CellNode->GatherActorListsForConnection(Params)
6292       Вызывает UniqueCurrentGridCells.Add(CurGridCell)
6295       Если (bDestroyDormantDynamicActors && DestroyDormantDynamicActorsCellTTL > 0)
6297         Объявляет — TArray<UNetReplicationGraphConnection::FVisibleCellInfo>& VisibleCells = Params.ConnectionManager.GetVisibleCellsForNode(this);
6298         Если (UNetReplicationGraphConnection::FVisibleCellInfo* CellInfo = VisibleCells.FindByKey(CurGridCell))
6300           Записывает в CellInfo->Lifetime значение DestroyDormantDynamicActorsCellTTL
6302         Иначе
6304           Вызывает VisibleCells.Add(UNetReplicationGraphConnection::FVisibleCellInfo{CurGridCell, DestroyDormantDynamicActorsCellTTL})
6310   Если (bDestroyDormantDynamicActors && CVar_RepGraph_DormantDynamicActorsDestruction > 0 && Params.bIsSelectedForHeavyComputation)
6312     Вызывает QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraphNode_GridSpatialization2D_DestroyDormantDynamicActors)
6314     Объявляет — FActorRepListRefView& PrevDormantActorList = Params.ConnectionManager.GetPrevDormantActorListForNode(this);
6315     Объявляет — TArray<UNetReplicationGraphConnection::FVisibleCellInfo>& VisibleCells = Params.ConnectionManager.GetVisibleCellsForNode(this);
6317     Если (!VisibleCells.IsEmpty())
6319       Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraphNode_GridSpatialization2D_CollectDestroyedDormantDynamicActors)
6321       Объявляет — TArray<UReplicationGraphNode_DormancyNode*, TInlineAllocator<RepGraphDormancyNodesInlineBufferSize>> DormancyNodesCache;
6322       Вызывает DormancyNodesCache.SetNum(VisibleCells.Num())
6325       Цикл — for (int32 Index = 0; Index < VisibleCells.Num(); Index++)
6327         Объявляет — const FIntPoint GridCell = VisibleCells[Index].Location;
6329         Ветка препроцессора — #if DO_ENSURE
6330           Объявляет — bool bPassesValidation = true;
6332           Обновляет bPassesValidation операцией &= с ensureMsgf( (Grid.Num() > GridCell.X && Grid[GridCell.X].Num() > GridCell.Y), TEXT("UReplicationGraphNode_GridSpatialization2D::GatherActorListsForConnection: Previously visible cell (%dx%d) is out of bounds due to grid resize, skipping."), GridCell.X, GridCell.Y)
6336           Обновляет bPassesValidation операцией &= с ensureMsgf( VisibleCells[Index].Lifetime >= 0, TEXT("UReplicationGraphNode_GridSpatialization2D::GatherActorListsForConnection: Cell (%dx%d) lifetime was negative, that shouldn't happen."), GridCell.X, GridCell.Y)
6341           Если (!bPassesValidation)
6343             Вызывает DormancyNodesCache.RemoveAtSwap(Index, EAllowShrinking::No)
6344             Вызывает VisibleCells.RemoveAtSwap(Index--, EAllowShrinking::No)
6345             Переходит к следующей итерации — continue;
6349         Если (UReplicationGraphNode_GridCell* PrevCell = GetCell(GetGridX(GridCell.X), GridCell.Y))
6352           Объявляет — constexpr bool bDontCreateDormancyNode = false;
6353           Записывает в DormancyNodesCache[Index] значение PrevCell->GetDormancyNode(bDontCreateDormancyNode)
6363       Вызывает GatheredActors.Reset(RepGraphDormantActorsListReservedBuffer)
6364       Цикл — for (int32 Index = 0; Index < VisibleCells.Num(); Index++)
6366         Если (VisibleCells[Index].Lifetime == 0)
6368           Если (UReplicationGraphNode_DormancyNode* DormancyNode = DormancyNodesCache[Index])
6372             Вызывает DormancyNode->ConditionalGatherDormantDynamicActors(PrevDormantActorList, Params, &GatheredActors, true)
6375           Вызывает DormancyNodesCache.RemoveAtSwap(Index, EAllowShrinking::No)
6376           Вызывает VisibleCells.RemoveAtSwap(Index--, EAllowShrinking::No)
6378         Иначе
6380           Если (UReplicationGraphNode_DormancyNode* DormancyNode = DormancyNodesCache[Index])
6383             Вызывает DormancyNode->ConditionalGatherDormantDynamicActors(GatheredActors, Params, nullptr, false, &PrevDormantActorList)
6389     Если (PrevDormantActorList.Num() > 0)
6391       Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraphNode_GridSpatialization2D_FlushDestroyedDormantDynamicActors)
6393       Объявляет — int32 NumActorsToRemove = ReplicatedDormantDestructionInfosPerFrame;
6395       Вызывает UE_LOGF(LogReplicationGraph, Verbose, "UReplicationGraphNode_GridSpatialization2D::GatherActorListsForConnection: Removing %d Actors (List size: %d)", FMath::Min(NumActorsToRemove, PrevDormantActorList.Num()), PrevDormantActorList.Num())
6397       Объявляет — FGlobalActorReplicationInfoMap* GlobalRepMap = GraphGlobals.IsValid() ? GraphGlobals->GlobalActorReplicationInfoMap : nullptr;
6400       Цикл — for (int32 i = 0; i < PrevDormantActorList.Num() && NumActorsToRemove > 0; i++)
6402         Объявляет — FActorRepListType& Actor = PrevDormantActorList[i];
6404         Объявляет — const FGlobalActorReplicationInfo* GlobalActorInfo = GlobalRepMap != nullptr ? GlobalRepMap->Find(Actor) : nullptr;
6406         Если (FConnectionReplicationActorInfo* ActorInfo = Params.ConnectionManager.ActorInfoMap.Find(Actor))
6408           Если (ActorInfo->bDormantOnConnection)
6411             Если (ActorInfo->GetCullDistanceSquared() > 0.0f)
6413               Вызывает Params.ConnectionManager.NotifyAddDormantDestructionInfo(Actor)
6416             Записывает в ActorInfo->bDormantOnConnection значение false
6419             Записывает в ActorInfo->bGridSpatilization_AlreadyDormant значение false
6424             Объявляет — const FVector& ActorLocation = GlobalActorInfo != nullptr ? GlobalActorInfo->WorldLocation : Actor->GetActorLocation();
6425             Объявляет — const FActorCellInfo CellInfo = GetCellInfoForActor(Actor, ActorLocation, ActorInfo->GetCullDistance());
6426             Вызывает GetGridNodesForActor(Actor, CellInfo, GatheredNodes)
6428             Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
6430               Если (UReplicationGraphNode_DormancyNode* DormancyNode = Node->GetDormancyNode())
6433                 Если (UReplicationGraphNode_ConnectionDormancyNode* ConnectionDormancyNode = DormancyNode->GetExistingConnectionNode(Params))
6435                   Вызывает ConnectionDormancyNode->NotifyActorDormancyFlush(Actor)
6440             Операция — NumActorsToRemove--
6441             Вызывает PrevDormantActorList.RemoveAtSwap(i--)
6443           Иначе
6443             Если (ActorInfo->Channel == nullptr)
6446               Вызывает UE_CLOGF(CVar_RepGraph_Verify, LogReplicationGraph, Warning, "UReplicationGraphNode_GridSpatialization2D::GatherActorListsForConnection: Actor with null channel pointer in Connection's PrevDormantActorList, it is preferred that we remove actors from the PrevDormantActorList when we clear their channel.")
6447               Записывает в ActorInfo->bGridSpatilization_AlreadyDormant значение false
6448               Вызывает PrevDormantActorList.RemoveAtSwap(i--)
```

<a id="sym-721459"></a>

## UReplicationGraphNode_GridSpatialization2D::NotifyActorCullDistChange

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6457 · function

```
void UReplicationGraphNode_GridSpatialization2D::NotifyActorCullDistChange(AActor * Actor,FGlobalActorReplicationInfo & GlobalInfo,float OldDist)
```

AST · строки 6457–6530

```
6459 Вызывает RG_QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraphNode_GridSpatialization2D_NotifyActorCullDistChange)
6462 Если (FCachedStaticActorInfo* StaticActorInfo = StaticSpatializedActors.Find(Actor))
6465   Вызывает GetGridNodesForActor(Actor, GetCellInfoForActor(Actor, GlobalInfo.WorldLocation, OldDist), GatheredNodes)
6466   Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
6468     Вызывает Node->RemoveStaticActor(StaticActorInfo->ActorInfo, GlobalInfo, GlobalInfo.bWantsToBeDormant)
6472   Вызывает GetGridNodesForActor(Actor, GetCellInfoForActor(Actor, GlobalInfo.WorldLocation, GlobalInfo.Settings.GetCullDistance()), GatheredNodes)
6473   Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
6475     Вызывает Node->AddStaticActor(StaticActorInfo->ActorInfo, GlobalInfo, StaticActorInfo->bDormancyDriven)
6478 Иначе
6478   Если (FCachedDynamicActorInfo* DynamicActorInfo = DynamicSpatializedActors.Find(Actor))
6482     Объявляет — FActorCellInfo& PreviousCellInfo = DynamicActorInfo->CellInfo;
6483     Если (PreviousCellInfo.IsValid())
6485       Вызывает GetGridNodesForActor(Actor, PreviousCellInfo, GatheredNodes)
6486       Перебор — for (UReplicationGraphNode_GridCell* Node : GatheredNodes)
6488         Вызывает Node->RemoveDynamicActor(DynamicActorInfo->ActorInfo)
6490       Вызывает PreviousCellInfo.Reset()
6493   Иначе
6496     Ветка препроцессора — #if !UE_BUILD_SHIPPING
6498       Если (PendingStaticSpatializedActors.FindByKey(Actor) == nullptr)
6500         Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraphNode_GridSpatialization2D::NotifyActorCullDistChange. %ls Changed Cull Distance (%.2f -> %.2f) but is not in static or dynamic actor lists. %ls", *Actor->GetPathName(), OldDist, GlobalInfo.Settings.GetCullDistance(), *GetPathName() )
6503         Если (CVar_RepGraph_Verify)
6505           Объявляет — bool bFound = false;
6506           Перебор — for (auto& InnerArray : Grid)
6508             Перебор — for (UReplicationGraphNode_GridCell* CellNode : InnerArray)
6510               Если (CellNode)
6512                 Объявляет — TArray<FActorRepListType> AllActors;
6513                 Вызывает CellNode->GetAllActorsInNode_Debugging(AllActors)
6514                 Если (AllActors.Contains(Actor))
6516                   Вызывает UE_LOGF(LogReplicationGraph, Warning, "  Its in node %ls", *CellNode->GetPathName())
6517                   Записывает в bFound значение true
6522           Если (!bFound)
6524             Вызывает UE_LOGF(LogReplicationGraph, Warning, "  Not in the grid at all!")
```

<a id="sym-721460"></a>

## UReplicationGraphNode_AlwaysRelevant::UReplicationGraphNode_AlwaysRelevant

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6534 · function

```
UReplicationGraphNode_AlwaysRelevant::UReplicationGraphNode_AlwaysRelevant()
```

Выполняет присваивание bRequiresPrepareForReplicationCall из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6534–6537

```
6536 Записывает в bRequiresPrepareForReplicationCall значение true
```

<a id="sym-721461"></a>

## UReplicationGraphNode_AlwaysRelevant::PrepareForReplication

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6539 · function

```
void UReplicationGraphNode_AlwaysRelevant::PrepareForReplication()
```

AST · строки 6539–6560

```
6541 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UReplicationGraphNode_AlwaysRelevant_PrepareForReplication)
6543 Если (ChildNode == nullptr)
6545   Записывает в ChildNode значение CreateChildNode<UReplicationGraphNode_ActorList>()
6548 Вызывает ChildNode->NotifyResetAllNetworkActors()
6549 Перебор — for (UClass* ActorClass : AlwaysRelevantClasses)
6551   Цикл — for (TActorIterator<AActor> It(GetWorld(), ActorClass); It; ++It)
6553     Объявляет — AActor* Actor = *It;
6554     Если (IsActorValidForReplicationGather(Actor))
6556       Вызывает ChildNode->NotifyAddNetworkActor( FNewReplicatedActorInfo(*It) )
```

<a id="sym-721462"></a>

## UReplicationGraphNode_AlwaysRelevant::AddAlwaysRelevantClass

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6562 · function

```
void UReplicationGraphNode_AlwaysRelevant::AddAlwaysRelevantClass(UClass * Class)
```

AST · строки 6562–6575

```
6565 Перебор — for (UClass* ExistingClass : AlwaysRelevantClasses)
6567   Если (ExistingClass->IsChildOf(Class) || Class->IsChildOf(ExistingClass))
6569     Вызывает UE_LOGF(LogReplicationGraph, Warning, "UReplicationGraphNode_AlwaysRelevant::AddAlwaysRelevantClass Adding class %ls when %ls is already in the list.", *Class->GetName(), *ExistingClass->GetName())
6574 Вызывает AlwaysRelevantClasses.AddUnique(Class)
```

<a id="sym-721463"></a>

## UReplicationGraphNode_AlwaysRelevant::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6577 · function

```
void UReplicationGraphNode_AlwaysRelevant::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

Передаёт управление ChildNode->GatherActorListsForConnection с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 6577–6580

```
6579 Вызывает ChildNode->GatherActorListsForConnection(Params)
```

<a id="sym-721464"></a>

## UReplicationGraphNode_TearOff_ForConnection::Serialize

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6584 · function

```
void UReplicationGraphNode_TearOff_ForConnection::Serialize(FArchive & Ar)
```

AST · строки 6584–6595

```
6586 Вызывает Super::Serialize(Ar)
6588 Если (Ar.IsCountingMemory())
6590   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UReplicationGraphNode_TearOff_ForConnection::Serialize")
6592   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("TearOffActors", TearOffActors.CountBytes(Ar))
6593   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ReplicationActorList", ReplicationActorList.CountBytes(Ar))
```

<a id="sym-721465"></a>

## UReplicationGraphNode_TearOff_ForConnection::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6597 · function

```
void UReplicationGraphNode_TearOff_ForConnection::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

AST · строки 6597–6647

```
6599 Ветка препроцессора — #if WITH_SERVER_CODE
6601   Если (TearOffActors.Num() > 0)
6603     Вызывает ReplicationActorList.Reset()
6604     Объявляет — FPerConnectionActorInfoMap& ActorInfoMap = Params.ConnectionManager.ActorInfoMap;
6606     Цикл — for (int32 idx=TearOffActors.Num()-1; idx >=0; --idx)
6608       Объявляет — FTearOffActorInfo& TearOffInfo = TearOffActors[idx];
6610       Объявляет — AActor* Actor = TearOffInfo.Actor;
6611       Объявляет — const uint32 TearOffFrameNum = TearOffInfo.TearOffFrameNum;
6616       Если (Actor && IsActorValidForReplication(Actor))
6619         Если (FConnectionReplicationActorInfo* ActorInfo = ActorInfoMap.Find(Actor))
6625           Если (ActorInfo->LastRepFrameNum <= TearOffFrameNum && !(ActorInfo->LastRepFrameNum <= 0 && TearOffInfo.bHasReppedOnce))
6628             Вызывает ReplicationActorList.Add(Actor)
6629             Записывает в TearOffInfo.bHasReppedOnce значение true
6630             Переходит к следующей итерации — continue;
6638       Вызывает TearOffActors.RemoveAtSwap(idx, EAllowShrinking::No)
6641     Если (ReplicationActorList.Num() > 0)
6643       Вызывает Params.OutGatheredReplicationLists.AddReplicationActorList(ReplicationActorList)
```

<a id="sym-721466"></a>

## UReplicationGraphNode_TearOff_ForConnection::NotifyTearOffActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6649 · function

```
void UReplicationGraphNode_TearOff_ForConnection::NotifyTearOffActor(AActor * Actor,uint32 FrameNum)
```

Передаёт управление TearOffActors.Emplace с аргументами  Actor, FrameNum. Сам вызов записан как отдельная инструкция.

AST · строки 6649–6652

```
6651 Вызывает TearOffActors.Emplace( Actor, FrameNum)
```

<a id="sym-721467"></a>

## UReplicationGraphNode_AlwaysRelevant_ForConnection::AddCachedRelevantActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6656 · function

```
void UReplicationGraphNode_AlwaysRelevant_ForConnection::AddCachedRelevantActor(const FConnectionGatherActorListParameters & Params,AActor * NewActor,TWeakObjectPtr<AActor> & LastActor)
```

AST · строки 6656–6664

```
6658 Вызывает UpdateCachedRelevantActor(Params, NewActor, LastActor)
6660 Если (NewActor && !ReplicationActorList.Contains(NewActor))
6662   Вызывает ReplicationActorList.Add(NewActor)
```

<a id="sym-721468"></a>

## UReplicationGraphNode_AlwaysRelevant_ForConnection::UpdateCachedRelevantActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6666 · function

```
void UReplicationGraphNode_AlwaysRelevant_ForConnection::UpdateCachedRelevantActor(const FConnectionGatherActorListParameters & Params,AActor * NewActor,TWeakObjectPtr<AActor> & LastActor)
```

AST · строки 6666–6685

```
6668 Если (NewActor != LastActor)
6670   Если (NewActor)
6673     Вызывает Params.ConnectionManager.ActorInfoMap.FindOrAdd(NewActor).SetCullDistanceSquared(0.f)
6676   Если (AActor* PrevActor = LastActor.Get())
6679     Объявляет — FConnectionReplicationActorInfo& ActorInfo = Params.ConnectionManager.ActorInfoMap.FindOrAdd(PrevActor);
6680     Вызывает ActorInfo.SetCullDistanceSquared(GraphGlobals->GlobalActorReplicationInfoMap->Get(PrevActor).Settings.GetCullDistanceSquared())
6683   Записывает в LastActor значение NewActor
```

<a id="sym-721469"></a>

## UReplicationGraphNode_AlwaysRelevant_ForConnection::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6687 · function

```
void UReplicationGraphNode_AlwaysRelevant_ForConnection::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

AST · строки 6687–6722

```
6690 Вызывает Super::GatherActorListsForConnection(Params)
6692 Ветка препроцессора — #if WITH_SERVER_CODE
6694   Вызывает ReplicationActorList.Reset()
6696   Перебор — for (const FNetViewer& CurViewer : Params.Viewers)
6698     Если (CurViewer.Connection == nullptr)
6700       Переходит к следующей итерации — continue;
6704     Если (Params.ConnectionManager.NetConnection->IsReplay() && (CurViewer.Connection != Params.ConnectionManager.NetConnection))
6706       Переходит к следующей итерации — continue;
6709     Объявляет — FCachedAlwaysRelevantActorInfo& LastData = PastRelevantActorMap.FindOrAdd(CurViewer.Connection);
6711     Вызывает AddCachedRelevantActor(Params, CurViewer.InViewer, LastData.LastViewer)
6712     Вызывает AddCachedRelevantActor(Params, CurViewer.ViewTarget, LastData.LastViewTarget)
6715   Вызывает CleanupCachedRelevantActors(PastRelevantActorMap)
6717   Если (ReplicationActorList.Num() > 0)
6719     Вызывает Params.OutGatheredReplicationLists.AddReplicationActorList(ReplicationActorList)
```

<a id="sym-721470"></a>

## UReplicationGraphNode_AlwaysRelevant_ForConnection::TearDown

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6724 · function

```
void UReplicationGraphNode_AlwaysRelevant_ForConnection::TearDown()
```

AST · строки 6724–6729

```
6726 Вызывает Super::TearDown()
6728 Вызывает ReplicationActorList.TearDown()
```

<a id="sym-721471"></a>

## UReplicationGraphNode_AlwaysRelevant_ForConnection::OnCollectActorRepListStats

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6731 · function

```
void UReplicationGraphNode_AlwaysRelevant_ForConnection::OnCollectActorRepListStats(FActorRepListStatCollector & StatsCollector) const
```

AST · строки 6731–6736

```
6733 Вызывает StatsCollector.VisitRepList(this, ReplicationActorList)
6735 Вызывает Super::OnCollectActorRepListStats(StatsCollector)
```

<a id="sym-721472"></a>

## __anon6ee3c26b1202

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6743 · function

```
__anon6ee3c26b1202(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 6743–6750

```
6742 Захват лямбды — []
6744 Перебор — for (auto& MapIt: ActorChannelCreateCounter)
6746   Объявляет — FActorConnectionPair& Pair = MapIt.Key;
6747   Объявляет — int32 Count = MapIt.Value;
6748   Вызывает UE_LOGF(LogReplicationGraph, Display, "%ls : %ls ----> %d", *GetNameSafe(Pair.Actor.Get()), *GetNameSafe(Pair.Connection.Get()), Count )
```

<a id="sym-721473"></a>

## __anon6ee3c26b1302

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraph.cpp, строка 6756 · function

```
__anon6ee3c26b1302(const TArray< FString >& Args, UWorld* World)
```

Лямбда AST · строки 6756–6767

```
6755 Захват лямбды — []
6757 Объявляет — int32 BudgetInKBPS = 0;
6758 Если (Args.Num() > 0)
6760   Вызывает LexTryParseString<int32>(BudgetInKBPS, *Args[0])
6763 Цикл — for (TObjectIterator<UReplicationGraph> It; It; ++It)
6765   Вызывает It->SetActorDiscoveryBudget(BudgetInKBPS)
```

<a id="sym-721474"></a>

## RepGraphDebugging::FindReplicationGraphHelper

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 43 · function

```
UReplicationGraph * RepGraphDebugging::FindReplicationGraphHelper(const TArray<FString> & Args)
```

AST · строки 43–63

```
45 Объявляет — FName NetDriverName = NAME_GameNetDriver;
47 Объявляет — const FString* DriverStr = Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("driver=")); });
48 Если (DriverStr)
50   Вызывает FParse::Value(**DriverStr, TEXT("driver="), NetDriverName)
53 Объявляет — UReplicationGraph* Graph = nullptr;
54 Цикл — for (TObjectIterator<UReplicationGraph> It; It; ++It)
56   Если (It->NetDriver && (NetDriverName == NAME_None || It->NetDriver->NetDriverName == NetDriverName) && It->NetDriver->GetNetMode() != NM_Client)
58     Записывает в Graph значение *It
59     Выходит из ближайшего цикла или switch — break;
62 Возвращает Graph
```

<a id="sym-721475"></a>

## RepGraphDebugging::FindReplicationGraphHelper::__anon15086a570102

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 47 · function

```
RepGraphDebugging::FindReplicationGraphHelper::__anon15086a570102(const FString& Str)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Возвращает Str.Contains(TEXT("driver="))
```

<a id="sym-721476"></a>

## AReplicationGraphDebugActor::GetNetConnection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 70 · function

```
UNetConnection * AReplicationGraphDebugActor::GetNetConnection() const
```

AST · строки 70–83

```
72 Если (ConnectionManager)
74   Возвращает ConnectionManager->NetConnection
77 Если (UNetDriver* Driver = GetNetDriver())
79   Возвращает Driver->ServerConnection
82 Возвращает nullptr
```

<a id="sym-721477"></a>

## AReplicationGraphDebugActor::ServerStartDebugging_Implementation

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 87 · function

```
void AReplicationGraphDebugActor::ServerStartDebugging_Implementation()
```

AST · строки 87–150

```
89 Вызывает UE_LOGF(LogReplicationGraph, Display, "ServerStartDebugging")
90 Записывает в ConnectionManager->bEnableDebugging значение true
92 Объявляет — UReplicationGraphNode_GridSpatialization2D* GridNode = nullptr;
93 Перебор — for (UReplicationGraphNode* Node : ReplicationGraph->GlobalGraphNodes)
95   Записывает в GridNode значение Cast<UReplicationGraphNode_GridSpatialization2D>(Node)
96   Если (GridNode)
98     Выходит из ближайшего цикла или switch — break;
102 Если (GridNode == nullptr)
104   Завершает вызов без значения
107 Объявляет — int32 TotalNumCells = 0;
108 Объявляет — int32 TotalLeafNodes = 0;
110 Объявляет — TSet<FActorRepListType> UniqueActors;
111 Объявляет — int32 TotalElementsInLists = 0;
113 Объявляет — TMap<int32, int32> NumStreamLevelsMap;
115 Объявляет — int32 MaxY = 0;
116 Перебор — for (TArray<UReplicationGraphNode_GridCell*>& GridY : GridNode->Grid)
118   Перебор — for (UReplicationGraphNode_GridCell* LeafNode : GridY)
120     Операция — TotalNumCells++
121     Если (LeafNode)
123       Операция — TotalLeafNodes++
125       Объявляет — TArray<FActorRepListType> NodeActors;
126       Вызывает LeafNode->GetAllActorsInNode_Debugging(NodeActors)
128       Обновляет TotalElementsInLists операцией += с NodeActors.Num()
129       Вызывает UniqueActors.Append(NodeActors)
131       Операция — NumStreamLevelsMap.FindOrAdd(LeafNode->StreamingLevelCollection.NumLevels())++
135   Записывает в MaxY значение FMath::Max<int32>(MaxY, GridY.Num())
138 Вызывает UE_LOGF(LogReplicationGraph, Display, "Grid Dimensions: %d x %d (%d)", GridNode->Grid.Num(), MaxY, GridNode->Grid.Num() * MaxY)
139 Вызывает UE_LOGF(LogReplicationGraph, Display, "Total Num Cells: %d", TotalNumCells)
140 Вызывает UE_LOGF(LogReplicationGraph, Display, "Total Num Leaf Nodes: %d", TotalLeafNodes)
141 Вызывает UE_LOGF(LogReplicationGraph, Display, "Total List Elements: %d", TotalElementsInLists)
142 Вызывает UE_LOGF(LogReplicationGraph, Display, "Total Unique Spatial Actors: %d", UniqueActors.Num())
144 Вызывает UE_LOGF(LogReplicationGraph, Display, "Stream Levels per grid Frequency Report:")
145 Вызывает NumStreamLevelsMap.ValueSort(TGreater<int32>())
146 Перебор — for (auto It : NumStreamLevelsMap)
148   Вызывает UE_LOGF(LogReplicationGraph, Display, "%d Levels --> %d", It.Key, It.Value)
```

<a id="sym-721478"></a>

## __anon15086a570202

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 154 · function

```
__anon15086a570202(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 154–159

```
153 Захват лямбды — []
155 Цикл — for (TActorIterator<AReplicationGraphDebugActor> It(World); It; ++It)
157   Вызывает It->ServerStartDebugging()
```

<a id="sym-721479"></a>

## AReplicationGraphDebugActor::ServerStopDebugging_Implementation

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 164 · function

```
void AReplicationGraphDebugActor::ServerStopDebugging_Implementation()
```

AST · строки 164–167

```
165 Пустое тело функции.
```

<a id="sym-721480"></a>

## UReplicationGraph::DebugPrintCullDistances

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 170 · function

```
void UReplicationGraph::DebugPrintCullDistances(UNetReplicationGraphConnection * SpecificConnection) const
```

AST · строки 170–250

```
172 Операция — struct FData { UClass* Class = nullptr; float Dist; float ConnectionDist; int32 Count; }
180 Объявляет — TArray<FData> DataList;
182 Цикл — for (auto It = GlobalActorReplicationInfoMap.CreateActorMapIterator(); It; ++It)
184   Объявляет — AActor* Actor = It.Key();
185   Объявляет — const TUniquePtr<FGlobalActorReplicationInfo>& InfoPtr = It.Value();
186   Если (!InfoPtr || InfoPtr.Get() == nullptr)
188     Переходит к следующей итерации — continue;
191   Объявляет — const FGlobalActorReplicationInfo& Info = *InfoPtr.Get();
193   Объявляет — float ConnectionCullDist = 0.0f;
196   Если (SpecificConnection)
198     Объявляет — FPerConnectionActorInfoMap& ConnectionInfo = SpecificConnection->ActorInfoMap;
199     Если (FConnectionReplicationActorInfo* ConnectionActorInfo = ConnectionInfo.Find(Actor))
201       Записывает в ConnectionCullDist значение ConnectionActorInfo->GetCullDistance()
205   Объявляет — bool bFound = false;
206   Перебор — for (FData& ExistingData : DataList)
208     Если (ExistingData.Class == Actor->GetClass() && FMath::IsNearlyEqual(ExistingData.Dist, Info.Settings.GetCullDistance()) && FMath::IsNearlyEqual(ExistingData.ConnectionDist, ConnectionCullDist))
212       Операция — ExistingData.Count++
213       Записывает в bFound значение true
214       Выходит из ближайшего цикла или switch — break;
218   Если (bFound)
220     Переходит к следующей итерации — continue;
223   Объявляет — FData NewData;
224   Записывает в NewData.Class значение Actor->GetClass()
225   Записывает в NewData.Dist значение Info.Settings.GetCullDistance()
226   Записывает в NewData.ConnectionDist значение ConnectionCullDist
227   Записывает в NewData.Count значение 1
228   Вызывает DataList.Add(NewData)
231 Вызывает DataList.Sort([](const FData& LHS, const FData& RHS) { return LHS.Dist < RHS.Dist; })
233 Перебор — for (FData& Data : DataList)
235   Объявляет — const UClass* NativeParent = Data.Class;
236   Цикл с условием — while (NativeParent && !NativeParent->IsNative())
238     Записывает в NativeParent значение NativeParent->GetSuperClass()
241   Если ( SpecificConnection == nullptr )
243     Вызывает UE_LOGF(LogReplicationGraph, Display, "%ls (%ls) [%d] GlobalCullDistance (%.2f)", *GetNameSafe(Data.Class), *GetNameSafe(NativeParent), Data.Count, Data.Dist)
245   Иначе
247     Вызывает UE_LOGF(LogReplicationGraph, Display, "%ls (%ls) [%d] GlobalCullDistance (%.2f) ConnectionCullDistance (%.2f)", *GetNameSafe(Data.Class), *GetNameSafe(NativeParent), Data.Count, Data.Dist, Data.ConnectionDist)
```

<a id="sym-721481"></a>

## UReplicationGraph::DebugPrintCullDistances::__anon15086a570302

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 231 · function

```
UReplicationGraph::DebugPrintCullDistances::__anon15086a570302(const FData& LHS, const FData& RHS)
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — []
231 Возвращает LHS.Dist < RHS.Dist
```

<a id="sym-721482"></a>

## AReplicationGraphDebugActor::ServerPrintCullDistances_Implementation

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 252 · function

```
void AReplicationGraphDebugActor::ServerPrintCullDistances_Implementation()
```

Передаёт управление PrintCullDistances без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает PrintCullDistances()
```

<a id="sym-721483"></a>

## AReplicationGraphDebugActor::PrintCullDistances

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 257 · function

```
void AReplicationGraphDebugActor::PrintCullDistances()
```

Передаёт управление ReplicationGraph->DebugPrintCullDistances с аргументами ConnectionManager. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает ReplicationGraph->DebugPrintCullDistances(ConnectionManager)
```

<a id="sym-721484"></a>

## __anon15086a570402

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 266 · function

```
__anon15086a570402(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 266–271

```
265 Захват лямбды — []
267 Цикл — for (TActorIterator<AReplicationGraphDebugActor> It(World); It; ++It)
269   Вызывает It->ServerPrintCullDistances()
```

<a id="sym-721485"></a>

## __anon15086a570502

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 276 · function

```
__anon15086a570502(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 276–285

```
275 Захват лямбды — []
277 Цикл — for (TObjectIterator<UReplicationGraph> It; It; ++It)
279   Если (It->NetDriver && It->NetDriver->GetNetMode() != NM_Client)
281     Вызывает It->DebugPrintCullDistances()
282     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-721486"></a>

## AReplicationGraphDebugActor::ServerPrintAllActorInfo_Implementation

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 291 · function

```
void AReplicationGraphDebugActor::ServerPrintAllActorInfo_Implementation(const FString & Str)
```

Передаёт управление PrintAllActorInfo с аргументами Str. Сам вызов записан как отдельная инструкция.

AST · строки 291–294

```
293 Вызывает PrintAllActorInfo(Str)
```

<a id="sym-721487"></a>

## AReplicationGraphDebugActor::PrintAllActorInfo

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 296 · function

```
void AReplicationGraphDebugActor::PrintAllActorInfo(FString MatchString)
```

AST · строки 296–364

```
298 Объявляет — auto Matches = [&MatchString](UObject* Obj) { return MatchString.IsEmpty() || Obj->GetPathName().Contains(MatchString); };
300 Вызывает GLog->Logf(TEXT("================================================================"))
301 Вызывает GLog->Logf(TEXT("Printing All Actor Info. Replication Frame: %d. MatchString: %s"), ReplicationGraph->GetReplicationGraphFrame(), *MatchString)
302 Вызывает GLog->Logf(TEXT("================================================================"))
305 Цикл — for (auto ClassRepInfoIt = ReplicationGraph->GlobalActorReplicationInfoMap.CreateClassMapIterator(); ClassRepInfoIt; ++ClassRepInfoIt)
307   Объявляет — UClass* Class = Cast<UClass>(ClassRepInfoIt.Key().ResolveObjectPtr());
308   Если (!Class)
310     Переходит к следующей итерации — continue;
313   Объявляет — const FClassReplicationInfo& ClassInfo = ClassRepInfoIt.Value();
315   Если (!Matches(Class))
317     Переходит к следующей итерации — continue;
320   Объявляет — UClass* ParentClass = Class;
321   Цикл с условием — while (ParentClass && !ParentClass->IsNative() && ParentClass->GetSuperClass() && ParentClass->GetSuperClass() != AActor::StaticClass())
323     Записывает в ParentClass значение ParentClass->GetSuperClass()
326   Вызывает GLog->Logf(TEXT(""))
327   Вызывает GLog->Logf(TEXT("ClassInfo for %s (Native: %s)"), *GetNameSafe(Class), *GetNameSafe(ParentClass))
328   Вызывает GLog->Logf(TEXT("  %s"), *ClassInfo.BuildDebugStringDelta())
331 Цикл — for (TActorIterator<AActor> ActorIt(GetWorld()); ActorIt; ++ActorIt)
333   Объявляет — AActor* Actor = *ActorIt;
334   Если ( IsActorValidForReplication(Actor) == false)
336     Переходит к следующей итерации — continue;
339   Если (!Matches(Actor))
341     Переходит к следующей итерации — continue;
344   Если (FGlobalActorReplicationInfo* Info = ReplicationGraph->GlobalActorReplicationInfoMap.Find(Actor))
346     Вызывает GLog->Logf(TEXT(""))
347     Вызывает GLog->Logf(TEXT("GlobalInfo for %s"), *Actor->GetPathName())
348     Вызывает Info->LogDebugString(*GLog)
351   Если (FConnectionReplicationActorInfo* Info = ConnectionManager->ActorInfoMap.Find(Actor))
353     Вызывает GLog->Logf(TEXT(""))
354     Вызывает GLog->Logf(TEXT("ConnectionInfo for %s"), *Actor->GetPathName())
355     Вызывает Info->LogDebugString(*GLog)
359 Вызывает GLog->Logf(TEXT(""))
360 Вызывает GLog->Logf(TEXT("sizeof(FGlobalActorReplicationInfo): %d"), sizeof(FGlobalActorReplicationInfo))
361 Вызывает GLog->Logf(TEXT("sizeof(FConnectionReplicationActorInfo): %d"), sizeof(FConnectionReplicationActorInfo))
362 Вызывает GLog->Logf(TEXT("Total GlobalActorReplicationInfoMap Num/Size (Unfiltered): %d elements / %d bytes"), ReplicationGraph->GlobalActorReplicationInfoMap.Num(), ReplicationGraph->GlobalActorReplicationInfoMap.Num() * sizeof(FGlobalActorReplicationInfo) )
363 Вызывает GLog->Logf(TEXT("Total PerConnectionActorInfoMap Num/Size (Unfiltered, for this connection only): %d elements / %d bytes"), ConnectionManager->ActorInfoMap.Num(), ConnectionManager->ActorInfoMap.Num() * sizeof(FConnectionReplicationActorInfo) )
```

<a id="sym-721488"></a>

## AReplicationGraphDebugActor::PrintAllActorInfo::__anon15086a570602

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 298 · function

```
AReplicationGraphDebugActor::PrintAllActorInfo::__anon15086a570602(UObject* Obj)
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — [&MatchString]
298 Возвращает MatchString.IsEmpty() || Obj->GetPathName().Contains(MatchString)
```

<a id="sym-721489"></a>

## __anon15086a570702

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 368 · function

```
__anon15086a570702(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 368–379

```
367 Захват лямбды — []
369 Объявляет — FString MatchString;
370 Если (Args.Num() > 0)
372   Записывает в MatchString значение Args[0]
375 Цикл — for (TActorIterator<AReplicationGraphDebugActor> It(World); It; ++It)
377   Вызывает It->ServerPrintAllActorInfo(MatchString)
```

<a id="sym-721490"></a>

## AReplicationGraphDebugActor::ServerCellInfo_Implementation

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 384 · function

```
void AReplicationGraphDebugActor::ServerCellInfo_Implementation()
```

AST · строки 384–454

```
386 Объявляет — TArray<FVector, FReplicationGraphConnectionsAllocator> LocationsSent;
387 Объявляет — TArray<UNetConnection*, FReplicationGraphConnectionsAllocator> ConnectionsToConsider;
389 Объявляет — UNetConnection* PrimaryNetConnection = GetNetConnection();
390 Вызывает ConnectionsToConsider.Add(PrimaryNetConnection)
391 Перебор — for (UChildConnection* Child : PrimaryNetConnection->Children)
393   Вызывает ConnectionsToConsider.Add((UNetConnection*)Child)
396 Перебор — for (UNetConnection* Connection : ConnectionsToConsider)
398   Объявляет — FNetViewer Viewer(Connection, 0.f);
400   Объявляет — UReplicationGraphNode_GridSpatialization2D* GridNode = nullptr;
401   Перебор — for (UReplicationGraphNode* Node : ReplicationGraph->GlobalGraphNodes)
403     Записывает в GridNode значение Cast<UReplicationGraphNode_GridSpatialization2D>(Node)
404     Если (GridNode)
406       Выходит из ближайшего цикла или switch — break;
410   Если (GridNode == nullptr)
412     Завершает вызов без значения
415   Объявляет — const int32 CellX = FMath::Max<int32>(0, UE::LWC::FloatToIntCastChecked<int32>((Viewer.ViewLocation.X - GridNode->SpatialBias.X) / GridNode->CellSize));
416   Объявляет — const int32 CellY = FMath::Max<int32>(0, UE::LWC::FloatToIntCastChecked<int32>((Viewer.ViewLocation.Y - GridNode->SpatialBias.Y) / GridNode->CellSize));
418   Объявляет — FVector CellLocation(GridNode->SpatialBias.X + (((float)(CellX)+0.5f) * GridNode->CellSize), GridNode->SpatialBias.Y + (((float)(CellY)+0.5f) * GridNode->CellSize), Viewer.ViewLocation.Z);
420   Если (LocationsSent.Contains(CellLocation))
422     Вызывает UE_LOGF(LogReplicationGraph, Verbose, "Skipping location %ls as we've already sent it", *(CellLocation.ToString()))
423     Переходит к следующей итерации — continue;
426   Вызывает LocationsSent.Add(CellLocation)
428   Объявляет — TArray<FActorRepListType> ActorsInCell;
429   Объявляет — FVector CellExtent(GridNode->CellSize, GridNode->CellSize, 10.f);
431   Если (GridNode->Grid.IsValidIndex(CellX))
433     Объявляет — TArray<UReplicationGraphNode_GridCell*>& GridY = GridNode->Grid[CellX];
434     Если (GridY.IsValidIndex(CellY))
436       Если (UReplicationGraphNode_GridCell* LeafNode = GridY[CellY])
438         Вызывает LeafNode->GetAllActorsInNode_Debugging(ActorsInCell)
443   Ветка препроцессора — #if !UE_ACTOR_REPLIST_TYPE_EXTRA_SAFETY
444     Вызывает ClientCellInfo(CellLocation, CellExtent, ActorsInCell)
445     Ветка препроцессора — #else
446       Объявляет — TArray<AActor*> RealActorsInCell;
447       Перебор — for (const FActorRepListType& RepListActor : ActorsInCell)
449         Вызывает RealActorsInCell.Add(RepListActor)
451       Вызывает ClientCellInfo(CellLocation, CellExtent, RealActorsInCell)
```

<a id="sym-721491"></a>

## AReplicationGraphDebugActor::ClientCellInfo_Implementation

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 456 · function

```
void AReplicationGraphDebugActor::ClientCellInfo_Implementation(FVector CellLocation,FVector CellExtent,const TArray<AActor * > & Actors)
```

AST · строки 456–474

```
458 Вызывает DrawDebugBox(GetWorld(), CellLocation, CellExtent, FColor::Blue, true, 10.f)
460 Объявляет — int32 NullActors=0;
461 Перебор — for (const AActor* Actor : Actors)
463   Если (Actor)
465     Вызывает DrawDebugLine(GetWorld(), CellLocation, Actor->GetActorLocation(), FColor::Blue, true, 10.f)
467   Иначе
469     Операция — NullActors++
473 Вызывает UE_LOGF(LogReplicationGraph, Display, "NullActors: %d", NullActors)
```

<a id="sym-721492"></a>

## __anon15086a570802

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 478 · function

```
__anon15086a570802(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 478–483

```
477 Захват лямбды — []
479 Цикл — for (TActorIterator<AReplicationGraphDebugActor> It(World); It; ++It)
481   Вызывает It->ServerCellInfo()
```

<a id="sym-721493"></a>

## AReplicationGraphDebugActor::ServerSetCullDistanceForClass_Implementation

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 488 · function

```
void AReplicationGraphDebugActor::ServerSetCullDistanceForClass_Implementation(UClass * Class,float CullDistance)
```

AST · строки 488–518

```
490 Если (!Class)
492   Вызывает UE_LOGF(LogReplicationGraph, Display, "Invalid Class")
493   Завершает вызов без значения
496 Объявляет — const float CullDistSq = CullDistance * CullDistance;
498 Объявляет — FClassReplicationInfo& ClassInfo = ReplicationGraph->GlobalActorReplicationInfoMap.GetClassInfo(Class);
499 Вызывает ClassInfo.SetCullDistanceSquared(CullDistSq)
500 Вызывает UE_LOGF(LogReplicationGraph, Display, "Setting cull distance for class %ls to %.2f", *Class->GetName(), CullDistance)
502 Цикл — for (TActorIterator<AActor> ActorIt(GetWorld(), Class); ActorIt; ++ActorIt)
504   Объявляет — AActor* Actor = *ActorIt;
505   Если (FGlobalActorReplicationInfo* ActorInfo = ReplicationGraph->GlobalActorReplicationInfoMap.Find(Actor))
507     Вызывает ActorInfo->Settings.SetCullDistanceSquared(CullDistSq)
508     Вызывает UE_LOGF(LogReplicationGraph, Display, "Setting GlobalActorInfo cull distance for %ls to %.2f", *Actor->GetName(), CullDistance)
512   Если (FConnectionReplicationActorInfo* ConnectionActorInfo = ConnectionManager->ActorInfoMap.Find(Actor))
514     Вызывает ConnectionActorInfo->SetCullDistanceSquared(CullDistSq)
515     Вызывает UE_LOGF(LogReplicationGraph, Display, "Setting Connection cull distance for %ls to %.2f", *Actor->GetName(), CullDistance)
```

<a id="sym-721494"></a>

## __anon15086a570902

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 522 · function

```
__anon15086a570902(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 522–546

```
521 Захват лямбды — []
523 Если (Args.Num() <= 1)
525   Вызывает UE_LOGF(LogReplicationGraph, Display, "Usage: Net.RepGraph.SetClassCullDistance <Class> <Distance>")
526   Завершает вызов без значения
529 Объявляет — UClass* Class = UClass::TryFindTypeSlow<UClass>(Args[0]);
530 Если (Class == nullptr)
532   Вызывает UE_LOGF(LogReplicationGraph, Display, "Could not find Class: %ls", *Args[0])
533   Завершает вызов без значения
536 Объявляет — float Distance = 0.f;
537 Если (!LexTryParseString<float>(Distance, *Args[1]))
539   Вызывает UE_LOGF(LogReplicationGraph, Display, "Could not parse %ls as float.", *Args[1])
542 Цикл — for (TActorIterator<AReplicationGraphDebugActor> It(World); It; ++It)
544   Вызывает It->ServerSetCullDistanceForClass(Class, Distance)
```

<a id="sym-721495"></a>

## AReplicationGraphDebugActor::ServerSetPeriodFrameForClass_Implementation

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 551 · function

```
void AReplicationGraphDebugActor::ServerSetPeriodFrameForClass_Implementation(UClass * Class,int32 PeriodFrame)
```

AST · строки 551–585

```
553 Если (!Class)
555   Вызывает UE_LOGF(LogReplicationGraph, Display, "Invalid Class")
556   Завершает вызов без значения
559 Если (PeriodFrame < 0 || PeriodFrame > MAX_uint16)
561   Вызывает UE_LOGF(LogReplicationGraph, Display, "Invalid PeriodFrame")
562   Завершает вызов без значения
565 Объявляет — FClassReplicationInfo& ClassInfo = ReplicationGraph->GlobalActorReplicationInfoMap.GetClassInfo(Class);
566 Записывает в ClassInfo.ReplicationPeriodFrame значение static_cast<uint16>(PeriodFrame)
567 Вызывает UE_LOGF(LogReplicationGraph, Display, "Setting ReplicationPeriodFrame for class %ls to %u", *Class->GetName(), ClassInfo.ReplicationPeriodFrame)
569 Цикл — for (TActorIterator<AActor> ActorIt(GetWorld(), Class); ActorIt; ++ActorIt)
571   Объявляет — AActor* Actor = *ActorIt;
572   Если (FGlobalActorReplicationInfo* ActorInfo = ReplicationGraph->GlobalActorReplicationInfoMap.Find(Actor))
574     Записывает в ActorInfo->Settings.ReplicationPeriodFrame значение static_cast<uint16>(PeriodFrame)
575     Вызывает UE_LOGF(LogReplicationGraph, Display, "Setting GlobalActorInfo ReplicationPeriodFrame for %ls to %u", *Actor->GetName(), ActorInfo->Settings.ReplicationPeriodFrame)
579   Если (FConnectionReplicationActorInfo* ConnectionActorInfo = ConnectionManager->ActorInfoMap.Find(Actor))
581     Записывает в ConnectionActorInfo->ReplicationPeriodFrame значение static_cast<uint16>(PeriodFrame)
582     Вызывает UE_LOGF(LogReplicationGraph, Display, "Setting Connection ReplicationPeriodFrame for %ls to %u", *Actor->GetName(), ConnectionActorInfo->ReplicationPeriodFrame)
```

<a id="sym-721496"></a>

## __anon15086a570a02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 589 · function

```
__anon15086a570a02(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 589–613

```
588 Захват лямбды — []
590 Если (Args.Num() <= 1)
592   Вызывает UE_LOGF(LogReplicationGraph, Display, "Usage: Net.RepGraph.SetPeriodFrame <Class> <PeriodFrameNum>")
593   Завершает вызов без значения
596 Объявляет — UClass* Class = UClass::TryFindTypeSlow<UClass>(Args[0]);
597 Если (Class == nullptr)
599   Вызывает UE_LOGF(LogReplicationGraph, Display, "Could not find Class: %ls", *Args[0])
600   Завершает вызов без значения
603 Объявляет — float Distance = 0.f;
604 Если (!LexTryParseString<float>(Distance, *Args[1]))
606   Вызывает UE_LOGF(LogReplicationGraph, Display, "Could not parse %ls as float.", *Args[1])
609 Цикл — for (TActorIterator<AReplicationGraphDebugActor> It(World); It; ++It)
611   Вызывает It->ServerSetPeriodFrameForClass(Class, UE::LWC::FloatToIntCastChecked<int32>(Distance))
```

<a id="sym-721497"></a>

## AReplicationGraphDebugActor::ServerSetConditionalActorBreakpoint_Implementation

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 618 · function

```
void AReplicationGraphDebugActor::ServerSetConditionalActorBreakpoint_Implementation(AActor * Actor)
```

AST · строки 618–624

```
620 Записывает в DebugActorConnectionPair.Actor значение Actor
621 Записывает в DebugActorConnectionPair.Connection значение Actor ? this->GetNetConnection() : nullptr
623 Вызывает UE_LOGF(LogReplicationGraph, Display, "AReplicationGraphDebugActor::ServerSetConditionalActorBreakpoint set to %ls/%ls", *GetPathNameSafe(Actor), DebugActorConnectionPair.Connection.IsValid() ? *DebugActorConnectionPair.Connection->Describe() : TEXT("Null") )
```

<a id="sym-721498"></a>

## __anon15086a570b02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 628 · function

```
__anon15086a570b02(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 628–697

```
627 Захват лямбды — []
629 Вызывает UE_LOGF(LogReplicationGraph, Display, "Usage: Net.RepGraph.SetDebugActor <Class>")
631 Объявляет — APlayerController* PC = GEngine->GetFirstLocalPlayerController(World);
632 Если (!PC)
634   Вызывает UE_LOGF(LogReplicationGraph, Display, "No PC found!")
635   Завершает вызов без значения
638 Объявляет — AActor* NewDebugActor = nullptr;
640 Если (Args.Num() <= 0)
642   Вызывает UE_LOGF(LogReplicationGraph, Display, "No class specified. Clearing debug actor!")
644 Иначе
646   Объявляет — FVector::FReal ClosestMatchDistSq = WORLD_MAX;
647   Объявляет — AActor* ClosestMatchActor = nullptr;
648   Объявляет — FVector CamLoc;
649   Объявляет — FRotator CamRot;
650   Вызывает PC->GetPlayerViewPoint(CamLoc, CamRot)
652   Цикл — for (TActorIterator<AActor> ActorIt(World); ActorIt; ++ActorIt)
654     Объявляет — AActor* Actor = *ActorIt;
655     Объявляет — UClass* Class = Actor->GetClass();
657     Если (Actor->GetIsReplicated() == false)
659       Переходит к следующей итерации — continue;
662     Цикл с условием — while(Class)
664       Если (Class->GetName().Contains(Args[0]))
666         Выходит из ближайшего цикла или switch — break;
668       Записывает в Class значение Class->GetSuperClass()
671     Если (Class)
673       Объявляет — FVector::FReal DistSq = (Actor->GetActorLocation() - CamLoc).SizeSquared2D();
674       Если (DistSq < ClosestMatchDistSq)
676         Записывает в ClosestMatchDistSq значение DistSq
677         Записывает в ClosestMatchActor значение Actor
682   Если (ClosestMatchActor)
684     Вызывает UE_LOGF(LogReplicationGraph, Display, "Best Match = %ls. (Class=%ls)", *ClosestMatchActor->GetPathName(), *ClosestMatchActor->GetClass()->GetName())
685     Записывает в NewDebugActor значение ClosestMatchActor
687   Иначе
689     Вызывает UE_LOGF(LogReplicationGraph, Display, "Unable to find actor that matched class %ls", *Args[0])
693 Цикл — for (TActorIterator<AReplicationGraphDebugActor> It(World); It; ++It)
695   Вызывает It->ServerSetConditionalActorBreakpoint(NewDebugActor)
```

<a id="sym-721499"></a>

## __anon15086a570c02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 708 · function

```
__anon15086a570c02(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 708–729

```
707 Захват лямбды — []
709 Объявляет — float NewGridSize = 0.f;
710 Если (Args.Num() > 0)
712   Вызывает LexFromString(NewGridSize, *Args[0])
715 Если (NewGridSize <= 0.f)
717   Завершает вызов без значения
720 Цикл — for (TObjectIterator<UReplicationGraphNode_GridSpatialization2D> It; It; ++It)
722   Объявляет — UReplicationGraphNode_GridSpatialization2D* Node = *It;
723   Если (Node && Node->HasAnyFlags(RF_ClassDefaultObject) == false)
725     Записывает в Node->CellSize значение NewGridSize
726     Вызывает Node->ForceRebuild()
```

<a id="sym-721500"></a>

## __anon15086a570d02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 735 · function

```
__anon15086a570d02(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 735–745

```
734 Захват лямбды — []
736 Цикл — for (TObjectIterator<UReplicationGraphNode_GridSpatialization2D> It; It; ++It)
738   Объявляет — UReplicationGraphNode_GridSpatialization2D* Node = *It;
739   Если (Node && Node->HasAnyFlags(RF_ClassDefaultObject) == false)
741     Вызывает Node->ForceRebuild()
742     Вызывает Node->DebugActorNames.Append(Args)
```

<a id="sym-721501"></a>

## __anon15086a570e02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 755 · function

```
__anon15086a570e02(const TArray< FString >& Args)
```

Лямбда AST · строки 755–768

```
754 Захват лямбды — []
756 Объявляет — static FActorRepListRefView List;
758 Объявляет — int32 Num = 1;
759 Если (Args.Num() > 0 )
761   Вызывает LexFromString(Num,*Args[0])
764 Цикл с условием — while(Num-- > 0)
766   Вызывает List.Add(nullptr)
```

<a id="sym-721502"></a>

## __anon15086a570f02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 772 · function

```
__anon15086a570f02(const TArray< FString >& Args)
```

Лямбда AST · строки 772–793

```
771 Захват лямбды — []
773 Объявляет — int32 PoolIdx = 0;
774 Объявляет — int32 BlockIdx = 0;
775 Объявляет — int32 ListIdx = -1;
777 Если (Args.Num() > 0 )
779   Вызывает LexFromString(PoolIdx,*Args[0])
782 Если (Args.Num() > 1 )
784   Вызывает LexFromString(BlockIdx,*Args[1])
787 Если (Args.Num() > 2 )
789   Вызывает LexFromString(ListIdx,*Args[2])
792 Вызывает PrintRepListDetails(PoolIdx, BlockIdx, ListIdx)
```

<a id="sym-721503"></a>

## __anon15086a571002

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 796 · function

```
__anon15086a571002(const TArray< FString >& Args)
```

Лямбда AST · строки 796–826

```
795 Захват лямбды — []
797 Объявляет — static FDelegateHandle Handle;
798 Объявляет — static int32 Mode = 0;
799 Если (Args.Num() > 0 )
801   Вызывает LexFromString(Mode,*Args[0])
804 Если (Handle.IsValid())
806   Вызывает FCoreDelegates::OnGetOnScreenMessages.Remove(Handle)
807   Вызывает Handle.Reset()
809 Иначе
811   Записывает в Handle значение FCoreDelegates::OnGetOnScreenMessages.AddLambda([](TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText >& OutMessages) { FStringOutputDevice Str; Str.SetAutoEmitLineTerminator(true); PrintRepListStatsAr(Mode, Str); TArray<FString> Lines; Str.ParseIntoArrayLines(Lines, true); for (int32 idx=Lines.Num()-1; idx>=0; --idx) { OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(Lines[idx])); } })
```

<a id="sym-721504"></a>

## __anon15086a571002::__anon15086a571102

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 812 · function

```
__anon15086a571002::__anon15086a571102(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText >& OutMessages)
```

Лямбда AST · строки 812–824

```
811 Захват лямбды — []
813 Объявляет — FStringOutputDevice Str;
814 Вызывает Str.SetAutoEmitLineTerminator(true)
815 Вызывает PrintRepListStatsAr(Mode, Str)
817 Объявляет — TArray<FString> Lines;
818 Вызывает Str.ParseIntoArrayLines(Lines, true)
820 Цикл — for (int32 idx=Lines.Num()-1; idx>=0; --idx)
822   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(Lines[idx]))
```

<a id="sym-721505"></a>

## __anon15086a571202

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 835 · function

```
__anon15086a571202(const TArray< FString >& Args)
```

Лямбда AST · строки 835–897

```
834 Захват лямбды — []
836 Объявляет — static FDelegateHandle Handle;
837 Объявляет — static int32 ConnectionIdx = 0;
838 Если (Args.Num() > 0 )
840   Вызывает LexFromString(ConnectionIdx, *Args[0])
842 Если (Handle.IsValid())
844   Вызывает FCoreDelegates::OnGetOnScreenMessages.Remove(Handle)
845   Вызывает Handle.Reset()
847 Иначе
849   Записывает в Handle значение FCoreDelegates::OnGetOnScreenMessages.AddLambda([](TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText >& OutMessages) { UNetDriver* BestNetDriver = nullptr; for (TObjectIterator<UNetDriver> It; It; ++It) { if (It->NetDriverName == NAME_GameNetDriver) { if (It->ClientConnections.Num() > 0) { if (UReplicationGraph* RepGraph = Cast<UReplicationGraph>(It->GetReplicationDriver())) { UNetConnection* Connection = It->ClientConnections[ FMath::Min(ConnectionIdx, It->ClientConnections.Num()-1) ]; for (TObjectIterator<UNetReplicationGraphConnection> ConIt; ConIt; ++ConIt) { if (ConIt->NetConnection == Connection) { struct FStarveStruct { FStarveStruct(AActor* InActor, uint32 InStarvedCount) : Actor(InActor), StarveCount(InStarvedCount) { } AActor* Actor = nullptr; uint32 StarveCount = 0; bool operator<(const FStarveStruct& Other) const { return StarveCount < Other.StarveCount; } }; TArray<FStarveStruct> TheList; for (auto MapIt = ConIt->ActorInfoMap.CreateIterator(); MapIt; ++MapIt) { TheList.Emplace(MapIt.Key(), RepGraph->GetReplicationGraphFrame() - MapIt.Value().Get()->LastRepFrameNum); } TheList.Sort(); for (int32 i=TheList.Num()-1; i >= 0 ; --i) { OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString( FString::Printf(TEXT("[%d] %s"), TheList[i].StarveCount, *GetNameSafe(TheList[i].Actor)) ) ); } } } } } } } // })
```

<a id="sym-721506"></a>

## __anon15086a571202::__anon15086a571302

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 850 · function

```
__anon15086a571202::__anon15086a571302(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText >& OutMessages)
```

Лямбда AST · строки 850–895

```
849 Захват лямбды — []
851 Объявляет — UNetDriver* BestNetDriver = nullptr;
852 Цикл — for (TObjectIterator<UNetDriver> It; It; ++It)
854   Если (It->NetDriverName == NAME_GameNetDriver)
856     Если (It->ClientConnections.Num() > 0)
858       Если (UReplicationGraph* RepGraph = Cast<UReplicationGraph>(It->GetReplicationDriver()))
860         Объявляет — UNetConnection* Connection = It->ClientConnections[ FMath::Min(ConnectionIdx, It->ClientConnections.Num()-1) ];
862         Цикл — for (TObjectIterator<UNetReplicationGraphConnection> ConIt; ConIt; ++ConIt)
864           Если (ConIt->NetConnection == Connection)
866             Операция — struct FStarveStruct { FStarveStruct(AActor* InActor, uint32 InStarvedCount) : Actor(InActor), StarveCount(InStarvedCount) { } AActor* Actor = nullptr; uint32 StarveCount = 0; bool operator<(const FStarveStruct& Other) const { return StarveCount < Other.StarveCount; } }
874             Объявляет — TArray<FStarveStruct> TheList;
876             Цикл — for (auto MapIt = ConIt->ActorInfoMap.CreateIterator(); MapIt; ++MapIt)
878               Вызывает TheList.Emplace(MapIt.Key(), RepGraph->GetReplicationGraphFrame() - MapIt.Value().Get()->LastRepFrameNum)
880             Вызывает TheList.Sort()
882             Цикл — for (int32 i=TheList.Num()-1; i >= 0 ; --i)
884               Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString( FString::Printf(TEXT("[%d] %s"), TheList[i].StarveCount, *GetNameSafe(TheList[i].Actor)) ) )
```

<a id="sym-721507"></a>

## __anon15086a571202::__anon15086a571302::FStarveStruct::FStarveStruct

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 868 · function

```
__anon15086a571202::__anon15086a571302::FStarveStruct::FStarveStruct(AActor * InActor,uint32 InStarvedCount)
```

AST · строки 868–868

```
868 Инициализирует — : Actor(InActor), StarveCount(InStarvedCount)
868 Пустое тело функции.
```

<a id="sym-721508"></a>

## __anon15086a571202::__anon15086a571302::FStarveStruct::operator <

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 871 · function

```
bool __anon15086a571202::__anon15086a571302::FStarveStruct::operator <(const FStarveStruct & Other) const
```

Результат определяет оператор < для левого операнда StarveCount и правого операнда Other.StarveCount.

AST · строки 871–871

```
871 Возвращает StarveCount < Other.StarveCount
```

<a id="sym-721509"></a>

## LogGraphHelper

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 903 · function

```
void LogGraphHelper(FOutputDevice & Ar,const TArray<FString> & Args)
```

AST · строки 903–935

```
905 Объявляет — UReplicationGraph* Graph = RepGraphDebugging::FindReplicationGraphHelper(Args);
906 Если (!Graph)
908   Завершает вызов без значения
911 Объявляет — FReplicationGraphDebugInfo DebugInfo(Ar);
912 Если (Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("nativeclass")) || Str.Contains(TEXT("nclass")) ; }) )
914   Записывает в DebugInfo.Flags значение FReplicationGraphDebugInfo::ShowNativeClasses
916 Иначе
916   Если (Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("class")); }) )
918     Записывает в DebugInfo.Flags значение FReplicationGraphDebugInfo::ShowClasses
920   Иначе
920     Если (Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("num")); }) )
922       Записывает в DebugInfo.Flags значение FReplicationGraphDebugInfo::ShowTotalCount
924     Иначе
926       Записывает в DebugInfo.Flags значение FReplicationGraphDebugInfo::ShowActors
929 Если (Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("empty")); }) )
931   Записывает в DebugInfo.bShowEmptyNodes значение true
934 Вызывает Graph->LogGraph(DebugInfo)
```

<a id="sym-721510"></a>

## LogGraphHelper::__anon15086a571402

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 912 · function

```
LogGraphHelper::__anon15086a571402(const FString& Str)
```

Лямбда AST · строки 912–912

```
912 Захват лямбды — []
912 Возвращает Str.Contains(TEXT("nativeclass")) || Str.Contains(TEXT("nclass"))
```

<a id="sym-721511"></a>

## LogGraphHelper::__anon15086a571502

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 916 · function

```
LogGraphHelper::__anon15086a571502(const FString& Str)
```

Лямбда AST · строки 916–916

```
916 Захват лямбды — []
916 Возвращает Str.Contains(TEXT("class"))
```

<a id="sym-721512"></a>

## LogGraphHelper::__anon15086a571602

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 920 · function

```
LogGraphHelper::__anon15086a571602(const FString& Str)
```

Лямбда AST · строки 920–920

```
920 Захват лямбды — []
920 Возвращает Str.Contains(TEXT("num"))
```

<a id="sym-721513"></a>

## LogGraphHelper::__anon15086a571702

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 929 · function

```
LogGraphHelper::__anon15086a571702(const FString& Str)
```

Лямбда AST · строки 929–929

```
929 Захват лямбды — []
929 Возвращает Str.Contains(TEXT("empty"))
```

<a id="sym-721514"></a>

## __anon15086a571802

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 938 · function

```
__anon15086a571802(const TArray< FString >& Args)
```

Лямбда AST · строки 938–941

```
937 Захват лямбды — []
939 Вызывает LogGraphHelper(*GLog, Args)
```

<a id="sym-721515"></a>

## __anon15086a571902

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 944 · function

```
__anon15086a571902(const TArray< FString >& InArgs)
```

Лямбда AST · строки 944–972

```
943 Захват лямбды — []
945 Объявляет — static FDelegateHandle Handle;
946 Объявляет — static TArray< FString > Args;
947 Записывает в Args значение InArgs
949 Если (Handle.IsValid())
951   Вызывает FCoreDelegates::OnGetOnScreenMessages.Remove(Handle)
952   Вызывает Handle.Reset()
954 Иначе
956   Записывает в Handle значение FCoreDelegates::OnGetOnScreenMessages.AddLambda([](TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText >& OutMessages) { FStringOutputDevice Str; Str.SetAutoEmitLineTerminator(true); LogGraphHelper(Str, Args); TArray<FString> Lines; Str.ParseIntoArrayLines(Lines, true); for (int32 idx=0; idx < Lines.Num(); ++idx) { OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(Lines[idx])); } })
```

<a id="sym-721516"></a>

## __anon15086a571902::__anon15086a571a02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 957 · function

```
__anon15086a571902::__anon15086a571a02(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText >& OutMessages)
```

Лямбда AST · строки 957–970

```
956 Захват лямбды — []
958 Объявляет — FStringOutputDevice Str;
959 Вызывает Str.SetAutoEmitLineTerminator(true)
961 Вызывает LogGraphHelper(Str, Args)
963 Объявляет — TArray<FString> Lines;
964 Вызывает Str.ParseIntoArrayLines(Lines, true)
966 Цикл — for (int32 idx=0; idx < Lines.Num(); ++idx)
968   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(Lines[idx]))
```

<a id="sym-721517"></a>

## FGlobalActorReplicationInfo::LogDebugString

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 977 · function

```
void FGlobalActorReplicationInfo::LogDebugString(FOutputDevice & Ar) const
```

AST · строки 977–1006

```
979 Вызывает Ar.Logf(TEXT("  LastPreReplicationFrame: %d. ForceNetUpdateFrame: %d. WorldLocation: %s. bWantsToBeDormant %d. LastFlushNetDormancyFrame: %d"), LastPreReplicationFrame, ForceNetUpdateFrame, *WorldLocation.ToString(), bWantsToBeDormant, LastFlushNetDormancyFrame)
980 Вызывает Ar.Logf(TEXT("  Settings: %s"), *Settings.BuildDebugStringDelta())
982 Объявляет — TArray<AActor*> DependentActors;
983 Вызывает DependentActorList.GetAllActors(DependentActors)
985 Если (DependentActors.Num() > 0)
987   Объявляет — FString DependentActorStr = TEXT("DependentActors: ");
988   Перебор — for (AActor* DependentActor : DependentActors)
990     Обновляет DependentActorStr операцией += с GetActorRepListTypeDebugString(DependentActor) + ' '
993   Вызывает Ar.Logf(TEXT("  %s"), *DependentActorStr)
996 Если (ParentActorList.Num() > 0)
998   Объявляет — FString DependentActorStr = TEXT("IsADependentOf: ");
999   Перебор — for (AActor* ParentDependentActor : ParentActorList)
1001     Обновляет DependentActorStr операцией += с GetActorRepListTypeDebugString(ParentDependentActor) + ' '
1004   Вызывает Ar.Logf(TEXT("  %s"), *DependentActorStr)
```

<a id="sym-721518"></a>

## FConnectionReplicationActorInfo::LogDebugString

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1008 · function

```
void FConnectionReplicationActorInfo::LogDebugString(FOutputDevice & Ar) const
```

AST · строки 1008–1013

```
1010 Вызывает Ar.Logf(TEXT("  Channel: %s"), *(Channel ? Channel->Describe() : TEXT("None")))
1011 Вызывает Ar.Logf(TEXT("  CullDistSq: %.2f (%.2f)"), CullDistanceSquared, FMath::Sqrt(CullDistanceSquared))
1012 Вызывает Ar.Logf(TEXT("  NextReplicationFrameNum: %d. ReplicationPeriodFrame: %d. LastRepFrameNum: %d. ActorChannelCloseFrameNum: %d. IsDormantOnConnection: %d. TearOff: %d"), NextReplicationFrameNum, ReplicationPeriodFrame, LastRepFrameNum, ActorChannelCloseFrameNum, bDormantOnConnection, bTearOff)
```

<a id="sym-721519"></a>

## UReplicationGraph::LogGraph

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1015 · function

```
void UReplicationGraph::LogGraph(FReplicationGraphDebugInfo & DebugInfo) const
```

AST · строки 1015–1019

```
1017 Вызывает LogGlobalGraphNodes(DebugInfo)
1018 Вызывает LogConnectionGraphNodes(DebugInfo)
```

<a id="sym-721520"></a>

## UReplicationGraph::LogGlobalGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1021 · function

```
void UReplicationGraph::LogGlobalGraphNodes(FReplicationGraphDebugInfo & DebugInfo) const
```

AST · строки 1021–1027

```
1023 Перебор — for (const UReplicationGraphNode* Node : GlobalGraphNodes)
1025   Вызывает Node->LogNode(DebugInfo, Node->GetDebugString())
```

<a id="sym-721521"></a>

## UReplicationGraph::LogConnectionGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1029 · function

```
void UReplicationGraph::LogConnectionGraphNodes(FReplicationGraphDebugInfo & DebugInfo) const
```

AST · строки 1029–1042

```
1031 Перебор — for (const UNetReplicationGraphConnection* ConnectionManager: Connections)
1033   Вызывает DebugInfo.Log(FString::Printf(TEXT("Connection: %s"), *ConnectionManager->NetConnection->GetPlayerOnlinePlatformName().ToString()))
1035   Вызывает DebugInfo.PushIndent()
1036   Перебор — for (UReplicationGraphNode* Node : ConnectionManager->ConnectionGraphNodes)
1038     Вызывает Node->LogNode(DebugInfo, Node->GetDebugString())
1040   Вызывает DebugInfo.PopIndent()
```

<a id="sym-721522"></a>

## UReplicationGraph::CollectRepListStats

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1044 · function

```
void UReplicationGraph::CollectRepListStats(FActorRepListStatCollector & StatCollector) const
```

AST · строки 1044–1058

```
1046 Перебор — for (const UReplicationGraphNode* Node : GlobalGraphNodes)
1048   Вызывает Node->DoCollectActorRepListStats(StatCollector)
1051 Перебор — for (const UNetReplicationGraphConnection* ConnectionManager : Connections)
1053   Перебор — for (UReplicationGraphNode* Node : ConnectionManager->ConnectionGraphNodes)
1055     Вызывает Node->DoCollectActorRepListStats(StatCollector)
```

<a id="sym-721523"></a>

## UReplicationGraph::VerifyActorReferences

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1060 · function

```
void UReplicationGraph::VerifyActorReferences()
```

AST · строки 1060–1071

```
1062 Вызывает UE_LOGF(LogReplicationGraph, Verbose, "UReplicationGraph::VerifyActorReferences - %ls", *GetName())
1065 Вызывает VerifyActorReferencesInternal()
1067 Перебор — for (const TObjectPtr<UReplicationGraphNode>& Node : GlobalGraphNodes)
1069   Вызывает Node->VerifyActorReferences()
```

<a id="sym-721524"></a>

## UReplicationGraph::CreateDebugActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1074 · function

```
AReplicationGraphDebugActor * UReplicationGraph::CreateDebugActor() const
```

AST · строки 1074–1077

```
1076 Возвращает GetWorld()->SpawnActor<AReplicationGraphDebugActor>()
```

<a id="sym-721525"></a>

## UReplicationGraphNode::GetAllActorsInNode_Debugging

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1080 · function

```
void UReplicationGraphNode::GetAllActorsInNode_Debugging(TArray<FActorRepListType> & OutArray) const
```

AST · строки 1080–1089

```
1082 Перебор — for (UReplicationGraphNode* ChildNode : AllChildNodes)
1084   Если (ChildNode)
1086     Вызывает ChildNode->GetAllActorsInNode_Debugging(OutArray)
```

<a id="sym-721526"></a>

## UReplicationGraphNode::VerifyActorReferences

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1091 · function

```
void UReplicationGraphNode::VerifyActorReferences()
```

AST · строки 1091–1099

```
1093 Вызывает VerifyActorReferencesInternal()
1095 Перебор — for (const TObjectPtr<UReplicationGraphNode>& Node : AllChildNodes)
1097   Вызывает Node->VerifyActorReferencesInternal()
```

<a id="sym-721527"></a>

## UReplicationGraphNode::VerifyActorReference

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1101 · function

```
bool UReplicationGraphNode::VerifyActorReference(const FActorRepListType & Actor) const
```

AST · строки 1101–1121

```
1105 Объявляет — const bool bIsValid = Actor && IsValid(Actor);
1107 Вызывает UE_CLOGF(!bIsValid, LogReplicationGraph, Error, "VerifyActorReference Invalid Actor in RepGraphNode: %ls", *GetName())
1110 Объявляет — const bool bIsValidLowLevel = Actor && Actor->IsValidLowLevel();
1112 Вызывает UE_CLOGF(!bIsValid || !bIsValidLowLevel, LogReplicationGraph, Error, "Invalid Actor %ls (%ls) is still referenced in %ls. Actor bIsValid: %d bIsValidLowLevel:%d", *GetPathNameSafe(Actor), *GetNameSafe(Actor ? Actor->GetClass() : nullptr), *GetName(), bIsValid, bIsValidLowLevel)
1120 Возвращает bIsValid
```

<a id="sym-721528"></a>

## UReplicationGraphNode::LogNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1123 · function

```
void UReplicationGraphNode::LogNode(FReplicationGraphDebugInfo & DebugInfo,const FString & NodeName) const
```

AST · строки 1123–1143

```
1125 Вызывает DebugInfo.Log(NodeName)
1127 Вызывает DebugInfo.PushIndent()
1128 Перебор — for (const UReplicationGraphNode* ChildNode : AllChildNodes)
1130   Если (DebugInfo.bShowEmptyNodes == false)
1132     Объявляет — TArray<FActorRepListType> TempArray;
1133     Вызывает ChildNode->GetAllActorsInNode_Debugging(TempArray)
1134     Если (TempArray.Num() == 0)
1136       Переходит к следующей итерации — continue;
1140   Вызывает ChildNode->LogNode(DebugInfo, ChildNode->GetDebugString())
1142 Вызывает DebugInfo.PopIndent()
```

<a id="sym-721529"></a>

## LogActorRepList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1145 · function

```
void LogActorRepList(FReplicationGraphDebugInfo & DebugInfo,FString Prefix,const FActorRepListRefView & List)
```

AST · строки 1145–1189

```
1147 Если (List.Num() <= 0)
1149   Завершает вызов без значения
1152 Объявляет — FString ActorListStr = FString::Printf(TEXT("%s [%d Actors] "), *Prefix, List.Num());
1154 Если (DebugInfo.Flags == FReplicationGraphDebugInfo::ShowActors)
1156   Перебор — for (FActorRepListType Actor : List)
1158     Обновляет ActorListStr операцией += с GetActorRepListTypeDebugString(Actor)
1159     Обновляет ActorListStr операцией += с TEXT(" ")
1162 Иначе
1162   Если (DebugInfo.Flags == FReplicationGraphDebugInfo::ShowClasses || DebugInfo.Flags == FReplicationGraphDebugInfo::ShowNativeClasses )
1164     Объявляет — TMap<UClass*, int32> ClassCount;
1165     Перебор — for (FActorRepListType Actor : List)
1167       Объявляет — UClass* ActorClass = GetActorRepListTypeClass(Actor);
1168       Если (DebugInfo.Flags == FReplicationGraphDebugInfo::ShowNativeClasses)
1170         Цикл с условием — while (ActorClass && !ActorClass->HasAllClassFlags(CLASS_Native))
1173           Если (ActorClass->GetSuperClass() == AActor::StaticClass())
1175             Выходит из ближайшего цикла или switch — break;
1177           Записывает в ActorClass значение ActorClass->GetSuperClass()
1181       Операция — ClassCount.FindOrAdd(ActorClass)++
1183     Перебор — for (auto& MapIt : ClassCount)
1185       Обновляет ActorListStr операцией += с FString::Printf(TEXT("%s:[%d] "), *GetNameSafe(MapIt.Key), MapIt.Value)
1188 Вызывает DebugInfo.Log(ActorListStr)
```

<a id="sym-721530"></a>

## UReplicationGraphNode_GridSpatialization2D::LogNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1191 · function

```
void UReplicationGraphNode_GridSpatialization2D::LogNode(FReplicationGraphDebugInfo & DebugInfo,const FString & NodeName) const
```

AST · строки 1191–1229

```
1193 Вызывает DebugInfo.Log(NodeName)
1195 Вызывает DebugInfo.PushIndent()
1197 Объявляет — FString DynamicActorsHeader = FString::Printf(TEXT("Tracking %d dynamic actors:"), DynamicSpatializedActors.Num());
1198 Вызывает DebugInfo.Log(DynamicActorsHeader)
1200 Если (DebugInfo.Flags == FReplicationGraphDebugInfo::ShowActors)
1202   Объявляет — FString ActorList;
1203   Перебор — for (auto& MapIt : DynamicSpatializedActors)
1205     Обновляет ActorList операцией += с GetActorRepListTypeDebugString(MapIt.Key)
1206     Обновляет ActorList операцией += с TEXT(" ")
1209   Вызывает DebugInfo.Log(ActorList)
1211 Вызывает DebugInfo.PopIndent()
1213 Вызывает DebugInfo.PushIndent()
1214 Перебор — for (const UReplicationGraphNode* ChildNode : AllChildNodes)
1216   Если (DebugInfo.bShowEmptyNodes == false)
1218     Объявляет — TArray<FActorRepListType> TempArray;
1219     Вызывает ChildNode->GetAllActorsInNode_Debugging(TempArray)
1220     Если (TempArray.Num() == 0)
1222       Переходит к следующей итерации — continue;
1226   Вызывает ChildNode->LogNode(DebugInfo, ChildNode->GetDebugString())
1228 Вызывает DebugInfo.PopIndent()
```

<a id="sym-721531"></a>

## UReplicationGraphNode_GridSpatialization2D::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1231 · function

```
void UReplicationGraphNode_GridSpatialization2D::VerifyActorReferencesInternal()
```

AST · строки 1231–1249

```
1233 Вызывает Super::VerifyActorReferencesInternal()
1235 Перебор — for (const auto& Pair : DynamicSpatializedActors)
1237   Вызывает VerifyActorReference(Pair.Key)
1240 Перебор — for (const auto& Pair : StaticSpatializedActors)
1242   Вызывает VerifyActorReference(Pair.Key)
1245 Перебор — for (const FPendingStaticActors& Item : PendingStaticSpatializedActors)
1247   Вызывает VerifyActorReference(Item.Actor)
```

<a id="sym-721532"></a>

## UReplicationGraphNode_GridCell::LogNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1251 · function

```
void UReplicationGraphNode_GridCell::LogNode(FReplicationGraphDebugInfo & DebugInfo,const FString & NodeName) const
```

AST · строки 1251–1271

```
1253 Вызывает DebugInfo.Log(NodeName)
1255 Вызывает DebugInfo.PushIndent()
1257 Вызывает DebugInfo.Log(TEXT("Static"))
1258 Вызывает DebugInfo.PushIndent()
1259 Вызывает LogActorList(DebugInfo)
1260 Вызывает DebugInfo.PopIndent()
1262 Если (DynamicNode)
1264   Вызывает DynamicNode->LogNode(DebugInfo, TEXT("Dynamic"))
1266 Если (DormancyNode)
1268   Вызывает DormancyNode->LogNode(DebugInfo, TEXT("Dormant"))
1270 Вызывает DebugInfo.PopIndent()
```

<a id="sym-721533"></a>

## UReplicationGraphNode_TearOff_ForConnection::LogNode

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1273 · function

```
void UReplicationGraphNode_TearOff_ForConnection::LogNode(FReplicationGraphDebugInfo & DebugInfo,const FString & NodeName) const
```

AST · строки 1273–1279

```
1275 Вызывает DebugInfo.Log(NodeName)
1276 Вызывает DebugInfo.PushIndent()
1277 Вызывает LogActorRepList(DebugInfo, TEXT("TearOff"), ReplicationActorList)
1278 Вызывает DebugInfo.PopIndent()
```

<a id="sym-721534"></a>

## UReplicationGraphNode_TearOff_ForConnection::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1281 · function

```
void UReplicationGraphNode_TearOff_ForConnection::VerifyActorReferencesInternal()
```

AST · строки 1281–1289

```
1283 Вызывает Super::VerifyActorReferencesInternal()
1285 Перебор — for (const FActorRepListType& Actor : ReplicationActorList)
1287   Вызывает VerifyActorReference(Actor)
```

<a id="sym-721535"></a>

## UReplicationGraphNode_TearOff_ForConnection::OnCollectActorRepListStats

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1291 · function

```
void UReplicationGraphNode_TearOff_ForConnection::OnCollectActorRepListStats(FActorRepListStatCollector & StatsCollector) const
```

AST · строки 1291–1295

```
1293 Вызывает StatsCollector.VisitRepList(this, ReplicationActorList)
1294 Вызывает Super::OnCollectActorRepListStats(StatsCollector)
```

<a id="sym-721536"></a>

## PrintPrioritizedList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1301 · function

```
void PrintPrioritizedList(FOutputDevice & Ar,UNetReplicationGraphConnection * ConnectionManager,FPrioritizedRepList * PrioritizedList)
```

AST · строки 1301–1378

```
1303 Объявляет — UReplicationGraph* RepGraph = ConnectionManager->NetConnection->Driver->GetReplicationDriver<UReplicationGraph>();
1304 Объявляет — uint32 RepFrameNum = RepGraph->GetReplicationGraphFrame();
1307 Ветка препроцессора — #if REPGRAPH_DETAILS
1309   Если (PrioritizedList->SkippedDebugDetails.IsValid())
1311     Вызывает Ar.Logf(TEXT("[%d Skipped Actors]"), PrioritizedList->SkippedDebugDetails->Num())
1313     Объявляет — FNativeClassAccumulator DormantClasses;
1314     Объявляет — FNativeClassAccumulator CulledClasses;
1316     Перебор — for (const FSkippedActorFullDebugDetails& SkippedDetails : *PrioritizedList->SkippedDebugDetails)
1318       Объявляет — FString SkippedStr;
1319       Если (SkippedDetails.bWasDormant)
1321         Записывает в SkippedStr значение TEXT("Dormant")
1322         Вызывает DormantClasses.Increment(SkippedDetails.Actor->GetClass())
1324       Иначе
1324         Если (SkippedDetails.DistanceCulled > 0.f)
1326           Записывает в SkippedStr значение FString::Printf(TEXT("Dist Culled %.2f"), SkippedDetails.DistanceCulled)
1327           Вызывает CulledClasses.Increment(SkippedDetails.Actor->GetClass())
1329         Иначе
1329           Если (SkippedDetails.FramesTillNextReplication > 0)
1331             Записывает в SkippedStr значение FString::Printf(TEXT("Not ready (%d frames left)"), SkippedDetails.FramesTillNextReplication)
1333           Иначе
1335             Записывает в SkippedStr значение TEXT("Unknown???")
1338       Вызывает Ar.Logf(TEXT("%-40s %s"), *GetActorRepListTypeDebugString(SkippedDetails.Actor), *SkippedStr)
1341     Вызывает Ar.Logf(TEXT(" Dormant Classes: %s"), *DormantClasses.BuildString())
1342     Вызывает Ar.Logf(TEXT(" Culled Classes: %s"), *CulledClasses.BuildString())
1348 Вызывает Ar.Logf(TEXT("[%d Passed Actors]"), PrioritizedList->Items.Num())
1349 Перебор — for (const FPrioritizedRepList::FItem& Item : PrioritizedList->Items)
1351   Объявляет — const FConnectionReplicationActorInfo& ActorInfo = ConnectionManager->ActorInfoMap.FindOrAdd(Item.Actor);
1352   Объявляет — const bool bWasStarved = (ActorInfo.LastRepFrameNum + ActorInfo.ReplicationPeriodFrame) < RepFrameNum;
1353   Объявляет — FString StarvedString = bWasStarved ? FString::Printf(TEXT(" (Starved %d) "), RepFrameNum - ActorInfo.LastRepFrameNum) : TEXT("");
1355   Ветка препроцессора — #if REPGRAPH_DETAILS
1357     Если (PrioritizedList->FullDebugDetails.Get())
1359       Если (FPrioritizedActorFullDebugDetails* FullDetails = PrioritizedList->FullDebugDetails.Get()->FindByKey(Item.Actor))
1361         Вызывает Ar.Logf(TEXT("%-40s %.4f %s %s"), *GetActorRepListTypeDebugString(Item.Actor), Item.Priority, *FullDetails->BuildString(), *StarvedString)
1362         Переходит к следующей итерации — continue;
1368   Объявляет — UClass* Class = Item.Actor->GetClass();
1369   Цикл с условием — while (Class && !Class->IsNative())
1371     Записывает в Class значение Class->GetSuperClass()
1374   Вызывает Ar.Logf(TEXT("%-40s %-20s %.4f %s"), *GetActorRepListTypeDebugString(Item.Actor), *GetNameSafe(Class), Item.Priority, *StarvedString)
1377 Вызывает Ar.Logf(TEXT(""))
```

<a id="sym-721537"></a>

## LogPrioritizedListHelper

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1380 · function

```
TFunction<void ()> LogPrioritizedListHelper(FOutputDevice & Ar,const TArray<FString> & Args,bool bAutoUnregister)
```

AST · строки 1380–1430

```
1382 Объявляет — static TWeakObjectPtr<UNetReplicationGraphConnection> WeakConnectionManager;
1383 Объявляет — static FDelegateHandle Handle;
1385 Объявляет — static TFunction<void()> ResetFunc = []() { if (Handle.IsValid() && WeakConnectionManager.IsValid()) { WeakConnectionManager->OnPostReplicatePrioritizeLists.Remove(Handle); } };
1393 Объявляет — UReplicationGraph* Graph = RepGraphDebugging::FindReplicationGraphHelper(Args);
1394 Если (!Graph)
1396   Вызывает UE_LOGF(LogReplicationGraph, Warning, "Could not find valid Replication Graph.")
1397   Возвращает ResetFunc
1400 Объявляет — static int32 ConnectionIdx = 0;
1401 Если (Args.Num() > 0 )
1403   Вызывает LexFromString(ConnectionIdx, *Args[0])
1406 Если (Graph->Connections.IsValidIndex(ConnectionIdx) == false)
1408   Вызывает UE_LOGF(LogReplicationGraph, Warning, "Invalid ConnectionIdx %d", ConnectionIdx)
1409   Возвращает ResetFunc
1413 Вызывает ResetFunc()
1415 Объявляет — UNetReplicationGraphConnection* ConnectionManager = Graph->Connections[ConnectionIdx];
1416 Записывает в WeakConnectionManager значение ConnectionManager
1418 Вызывает DO_REPGRAPH_DETAILS(ConnectionManager->bEnableFullActorPrioritizationDetails = true)
1419 Записывает в Handle значение ConnectionManager->OnPostReplicatePrioritizeLists.AddLambda([&Ar, bAutoUnregister](UNetReplicationGraphConnection* InConnectionManager, FPrioritizedRepList* List) { PrintPrioritizedList(Ar, InConnectionManager, List); if (bAutoUnregister) { DO_REPGRAPH_DETAILS(InConnectionManager->bEnableFullActorPrioritizationDetails = false); InConnectionManager->OnPostReplicatePrioritizeLists.Remove(Handle); } })
1429 Возвращает ResetFunc
```

<a id="sym-721538"></a>

## LogPrioritizedListHelper::__anon15086a571b02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1386 · function

```
LogPrioritizedListHelper::__anon15086a571b02()
```

Лямбда AST · строки 1386–1391

```
1385 Захват лямбды — []
1387 Если (Handle.IsValid() && WeakConnectionManager.IsValid())
1389   Вызывает WeakConnectionManager->OnPostReplicatePrioritizeLists.Remove(Handle)
```

<a id="sym-721539"></a>

## LogPrioritizedListHelper::__anon15086a571c02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1420 · function

```
LogPrioritizedListHelper::__anon15086a571c02(UNetReplicationGraphConnection* InConnectionManager, FPrioritizedRepList* List)
```

Лямбда AST · строки 1420–1427

```
1419 Захват лямбды — [&Ar, bAutoUnregister]
1421 Вызывает PrintPrioritizedList(Ar, InConnectionManager, List)
1422 Если (bAutoUnregister)
1424   Вызывает DO_REPGRAPH_DETAILS(InConnectionManager->bEnableFullActorPrioritizationDetails = false)
1425   Вызывает InConnectionManager->OnPostReplicatePrioritizeLists.Remove(Handle)
```

<a id="sym-721540"></a>

## __anon15086a571d02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1433 · function

```
__anon15086a571d02(const TArray< FString >& Args)
```

Лямбда AST · строки 1433–1436

```
1432 Захват лямбды — []
1434 Вызывает LogPrioritizedListHelper(*GLog, Args, true)
```

<a id="sym-721541"></a>

## __anon15086a571e02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1439 · function

```
__anon15086a571e02(const TArray< FString >& InArgs)
```

Лямбда AST · строки 1439–1472

```
1438 Захват лямбды — []
1440 Объявляет — static FDelegateHandle Handle;
1441 Объявляет — static TArray< FString > Args;
1442 Объявляет — static FStringOutputDevice Str;
1444 Записывает в Args значение InArgs
1445 Вызывает Str.SetAutoEmitLineTerminator(true)
1447 Объявляет — const bool bClear = InArgs.ContainsByPredicate([](const FString& InStr) { return InStr.Contains(TEXT("clear")); });
1449 Если (Handle.IsValid())
1451   Вызывает FCoreDelegates::OnGetOnScreenMessages.Remove(Handle)
1452   Вызывает Handle.Reset()
1453   Завершает вызов без значения
1456 Если (Handle.IsValid() == false)
1458   Вызывает Str.Reset()
1459   Вызывает LogPrioritizedListHelper(Str, Args, true)
1461   Записывает в Handle значение FCoreDelegates::OnGetOnScreenMessages.AddLambda([](TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText >& OutMessages) { TArray<FString> Lines; Str.ParseIntoArrayLines(Lines, true); for (int32 idx=0; idx < Lines.Num(); ++idx) { OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(Lines[idx])); } })
```

<a id="sym-721542"></a>

## __anon15086a571e02::__anon15086a571f02

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1447 · function

```
__anon15086a571e02::__anon15086a571f02(const FString& InStr)
```

Лямбда AST · строки 1447–1447

```
1447 Захват лямбды — []
1447 Возвращает InStr.Contains(TEXT("clear"))
```

<a id="sym-721543"></a>

## __anon15086a571e02::__anon15086a572002

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1462 · function

```
__anon15086a571e02::__anon15086a572002(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText >& OutMessages)
```

Лямбда AST · строки 1462–1470

```
1461 Захват лямбды — []
1463 Объявляет — TArray<FString> Lines;
1464 Вызывает Str.ParseIntoArrayLines(Lines, true)
1466 Цикл — for (int32 idx=0; idx < Lines.Num(); ++idx)
1468   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(Lines[idx]))
```

<a id="sym-721544"></a>

## __anon15086a572102

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1479 · function

```
__anon15086a572102(const TArray< FString >& InArgs)
```

Лямбда AST · строки 1479–1536

```
1478 Захват лямбды — []
1480 Объявляет — static TWeakObjectPtr<UNetReplicationGraphConnection> WeakConnectionManager;
1481 Объявляет — static TArray< FString > Args;
1483 Записывает в Args значение InArgs
1485 Объявляет — UReplicationGraph* Graph = RepGraphDebugging::FindReplicationGraphHelper(Args);
1486 Если (!Graph)
1488   Вызывает UE_LOGF(LogReplicationGraph, Warning, "Could not find valid Replication Graph.")
1489   Завершает вызов без значения
1492 Объявляет — int32 FrameCount = 1;
1493 Если (Args.Num() > 0 )
1495   Вызывает LexFromString(FrameCount, *Args[0])
1498 Объявляет — int32 ConnectionIdx = 0;
1499 Если (Args.Num() > 1 )
1501   Вызывает LexFromString(ConnectionIdx, *Args[1])
1504 Если (Graph->Connections.IsValidIndex(ConnectionIdx) == false)
1506   Вызывает UE_LOGF(LogReplicationGraph, Warning, "Invalid ConnectionIdx %d", ConnectionIdx)
1507   Завершает вызов без значения
1509 Объявляет — UNetReplicationGraphConnection* ConnectionManager = Graph->Connections[ConnectionIdx];
1511 Объявляет — TSharedPtr<FDelegateHandle> Handle = MakeShareable<FDelegateHandle>(new FDelegateHandle());
1512 Объявляет — TSharedPtr<int32> FrameCountPtr = MakeShareable<int32>(new int32);
1513 Записывает в *FrameCountPtr значение FrameCount
1515 Вызывает DO_REPGRAPH_DETAILS(ConnectionManager->bEnableFullActorPrioritizationDetails = true)
1516 Записывает в *Handle значение ConnectionManager->OnPostReplicatePrioritizeLists.AddLambda([Handle, FrameCountPtr, Graph](UNetReplicationGraphConnection* InConnectionManager, FPrioritizedRepList* List) { GLog->Logf(TEXT("")); GLog->Logf(TEXT("====================================================")); GLog->Logf(TEXT("Replication Frame %d"), Graph->GetReplicationGraphFrame()); GLog->Logf(TEXT("====================================================")); LogGraphHelper(*GLog, Args); PrintPrioritizedList(*GLog, InConnectionManager, List); if (*FrameCountPtr >= 0) { if (--*FrameCountPtr <= 0) { DO_REPGRAPH_DETAILS(InConnectionManager->bEnableFullActorPrioritizationDetails = false); InConnectionManager->OnPostReplicatePrioritizeLists.Remove(*Handle); } } })
```

<a id="sym-721545"></a>

## __anon15086a572102::__anon15086a572202

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1517 · function

```
__anon15086a572102::__anon15086a572202(UNetReplicationGraphConnection* InConnectionManager, FPrioritizedRepList* List)
```

Лямбда AST · строки 1517–1534

```
1516 Захват лямбды — [Handle, FrameCountPtr, Graph]
1518 Вызывает GLog->Logf(TEXT(""))
1519 Вызывает GLog->Logf(TEXT("===================================================="))
1520 Вызывает GLog->Logf(TEXT("Replication Frame %d"), Graph->GetReplicationGraphFrame())
1521 Вызывает GLog->Logf(TEXT("===================================================="))
1523 Вызывает LogGraphHelper(*GLog, Args)
1525 Вызывает PrintPrioritizedList(*GLog, InConnectionManager, List)
1526 Если (*FrameCountPtr >= 0)
1528   Если (--*FrameCountPtr <= 0)
1530     Вызывает DO_REPGRAPH_DETAILS(InConnectionManager->bEnableFullActorPrioritizationDetails = false)
1531     Вызывает InConnectionManager->OnPostReplicatePrioritizeLists.Remove(*Handle)
```

<a id="sym-721546"></a>

## __anon15086a572302

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1539 · function

```
__anon15086a572302(const TArray< FString >& Args)
```

Лямбда AST · строки 1539–1552

```
1538 Захват лямбды — []
1540 Объявляет — UReplicationGraph* Graph = RepGraphDebugging::FindReplicationGraphHelper(Args);
1541 Если (!Graph)
1543   Вызывает UE_LOGF(LogReplicationGraph, Warning, "Could not find valid Replication Graph.")
1544   Завершает вызов без значения
1547 Объявляет — FActorRepListStatCollector StatCollector;
1548 Вызывает Graph->CollectRepListStats(StatCollector)
1550 Вызывает UE_LOGF(LogReplicationGraph, Display, "Printing ActorRepList stats of %ls", *Graph->GetName())
1551 Вызывает StatCollector.PrintCollectedData(*GLog)
```

<a id="sym-721547"></a>

## FActorRepListStatCollector::PrintCollectedData

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1554 · function

```
void FActorRepListStatCollector::PrintCollectedData(FOutputDevice & Ar)
```

AST · строки 1554–1609

```
1556 Объявляет — auto SortByBiggestNumLists = [](const FRepListStats& lhs, const FRepListStats& rhs) -> bool { return lhs.NumLists >= rhs.NumLists; };
1563 Вызывает Ar.Logf(TEXT(""))
1564 Вызывает Ar.Logf(TEXT("======   Node Class stats ======"))
1565 Вызывает PerClassStats.ValueStableSort(SortByBiggestNumLists)
1567 Цикл — for (TMap<FName, FRepListStats>::TConstIterator It(PerClassStats); It; ++It)
1569   Объявляет — FName NodeName = It.Key();
1570   Объявляет — const FRepListStats& NodeStats = It.Value();
1572   Вызывает Ar.Logf(TEXT("%s Lists(%u) Avg Actors per list (%.2f) Biggest List (%d) Avg slack (%.2f) Total bytes (%.3f mb)"), *NodeName.ToString(), NodeStats.NumLists, (float)NodeStats.NumActors / (float)NodeStats.NumLists, NodeStats.MaxListSize, (float)NodeStats.NumSlack / (float)NodeStats.NumLists, (float)NodeStats.NumBytes / (1024.f * 1024.f) )
1582 Вызывает Ar.Logf(TEXT("====================================="))
1587 Вызывает Ar.Logf(TEXT(""))
1588 Вызывает Ar.Logf(TEXT("======   Streaming level stats ======"))
1589 Вызывает PerStreamingLevelStats.ValueStableSort(SortByBiggestNumLists)
1591 Цикл — for (TMap<FName, FRepListStats>::TConstIterator It(PerStreamingLevelStats); It; ++It)
1593   Объявляет — FName LevelName = It.Key();
1594   Объявляет — const FRepListStats& NodeStats = It.Value();
1596   Вызывает Ar.Logf(TEXT("%s Lists(%u) Avg Actors per list (%.2f) Biggest List (%d) Avg slack (%.2f) Total bytes (%.3f mb)"), *LevelName.ToString(), NodeStats.NumLists, (float)NodeStats.NumActors / (float)NodeStats.NumLists, NodeStats.MaxListSize, (float)NodeStats.NumSlack / (float)NodeStats.NumLists, (float)NodeStats.NumBytes / (1024.f * 1024.f) )
1606 Вызывает Ar.Logf(TEXT("====================================="))
```

<a id="sym-721548"></a>

## FActorRepListStatCollector::PrintCollectedData::__anon15086a572402

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphDebugging.cpp, строка 1557 · function

```
bool FActorRepListStatCollector::PrintCollectedData::__anon15086a572402(const FRepListStats& lhs, const FRepListStats& rhs)
```

Лямбда AST · строки 1557–1559

```
1556 Захват лямбды — []
1558 Возвращает lhs.NumLists >= rhs.NumLists
```

<a id="sym-721549"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FReplicationGraphModule,ReplicationGraph)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-721550"></a>

## RecompileReplicationGraph

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphModule.cpp, строка 12 · function

```
void RecompileReplicationGraph(const TArray<FString> & Args)
```

AST · строки 12–30

```
14 Вызывает GWarn->BeginSlowTask( FText::FromString(TEXT("Recompiling rep graph")), true)
16 Объявляет — IHotReloadInterface* HotReload = IHotReloadInterface::GetPtr();
17 Если (HotReload != nullptr)
19   Объявляет — TArray< UPackage* > PackagesToRebind;
20   Объявляет — UPackage* Package = FindPackage( NULL, TEXT("/Script/ReplicationGraph"));
21   Если ( Package != NULL )
23     Вызывает PackagesToRebind.Add( Package )
26   Вызывает HotReload->RebindPackages(PackagesToRebind, EHotReloadFlags::WaitForCompletion, *GLog)
29 Вызывает GWarn->EndSlowTask()
```

<a id="sym-721551"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogReplicationGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-721552"></a>

## TActorListAllocator::RequestList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 40 · function

```
FActorRepList & TActorListAllocator::RequestList(int32 ExpectedMaxSize)
```

Границы Ctags · строки 40–43

```
42 Возвращает GetOrCreatePoolForListSize(ExpectedMaxSize).RequestList()
```

<a id="sym-721553"></a>

## TActorListAllocator::ReleaseList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 45 · function

```
void TActorListAllocator::ReleaseList(FActorRepList & List)
```

AST · строки 45–51

```
48 Вызывает checkfSlow(List.RefCount == 0, TEXT("TActorListAllocator::ReleaseList called on list with RefCount %d"), List.RefCount)
49 Записывает в List.UsedBitRef значение false
50 Записывает в List.Num значение 0
```

<a id="sym-721554"></a>

## TActorListAllocator::PreAllocateLists

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 53 · function

```
void TActorListAllocator::PreAllocateLists(int32 ListSize,int32 NumLists)
```

AST · строки 53–56

```
55 Вызывает GetOrCreatePoolForListSize(ListSize, true).PreAllocateLists(NumLists)
```

<a id="sym-721555"></a>

## TActorListAllocator::LogStats

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 59 · prototype

```
void TActorListAllocator::LogStats(int32 Mode,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-0722.md#sym-721581)

Комментарий исходника

```
Logs stats about this entire allocator. mode = level of detail
```

<a id="sym-721556"></a>

## TActorListAllocator::LogDetails

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 61 · prototype

```
void TActorListAllocator::LogDetails(int32 PoolSize,int32 BlockIdx,int32 ListIdx,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-0722.md#sym-721582)

Комментарий исходника

```
Logs details about a specific list
```

<a id="sym-721557"></a>

## TActorListAllocator::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 63 · function

```
void TActorListAllocator::CountBytes(FArchive & Ar) const
```

AST · строки 63–70

```
65 Вызывает PoolTable.CountBytes(Ar)
66 Перебор — for (const FPool& Pool : PoolTable)
68   Вызывает Pool.CountBytes(Ar)
```

<a id="sym-721558"></a>

## TActorListAllocator::FPool::FPool

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 77 · function

```
TActorListAllocator::FPool::FPool(int32 InListSize)
```

AST · строки 77–77

```
77 Инициализирует — : ListSize(InListSize), Block(InListSize)
77 Пустое тело функции.
```

<a id="sym-721559"></a>

## TActorListAllocator::FPool::operator ==

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 80 · function

```
bool TActorListAllocator::FPool::operator ==(const int32 & InSize) const
```

Результат определяет оператор == для левого операнда InSize и правого операнда ListSize.

AST · строки 80–80

```
80 Возвращает InSize == ListSize
```

<a id="sym-721560"></a>

## TActorListAllocator::FPool::FBlock::FBlock

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 86 · function

```
TActorListAllocator::FPool::FBlock::FBlock(const int32 & InListSize)
```

AST · строки 86–98

```
88 Вызывает UsedListsBitArray.Init(false, NumListsPerBlock)
89 Цикл — for (int32 i=0; i < NumListsPerBlock; ++i)
91   Объявляет — FActorRepList* List = AllocList(InListSize);
92   Записывает в List->RefCount значение 0
93   Записывает в List->Max значение InListSize
94   Записывает в List->Num значение 0
95   Операция — new (&List->UsedBitRef) FBitReference(UsedListsBitArray[i])
96   Вызывает Lists.Add(List)
```

<a id="sym-721561"></a>

## TActorListAllocator::FPool::FBlock::RequestList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 101 · function

```
FActorRepList & TActorListAllocator::FPool::FBlock::RequestList(const int32 & ReqListSize)
```

Границы Ctags · строки 101–114

```
107 Объявляет — int32 FreeIdx = UsedListsBitArray.FindAndSetFirstZeroBit();
108 Если (FreeIdx == INDEX_NONE)
110   Возвращает GetNext(ReqListSize)->RequestList(ReqListSize)
113 Возвращает Lists[FreeIdx]
```

<a id="sym-721562"></a>

## TActorListAllocator::FPool::FBlock::GetNext

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 117 · function

```
FBlock * TActorListAllocator::FPool::FBlock::GetNext(const int32 & NextListSize)
```

AST · строки 117–124

```
119 Если (!Next.IsValid())
121   Записывает в Next значение MakeUnique<FBlock>(NextListSize)
123 Возвращает Next.Get()
```

<a id="sym-721563"></a>

## TActorListAllocator::FPool::FBlock::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 126 · function

```
void TActorListAllocator::FPool::FBlock::CountBytes(FArchive & Ar) const
```

AST · строки 126–144

```
130 Вызывает Lists.CountBytes(Ar)
131 Вызывает Ar.CountBytes(sizeof(FActorRepList) * NumListsPerBlock, sizeof(FActorRepList) * NumListsPerBlock)
132 Цикл — for (int32 i = 0; i < NumListsPerBlock; ++i)
134   Вызывает Lists[i].CountBytes(Ar)
137 Вызывает UsedListsBitArray.CountBytes(Ar)
139 Если (Next.IsValid())
141   Вызывает Ar.CountBytes(sizeof(FBlock), sizeof(FBlock))
142   Вызывает Next->CountBytes(Ar)
```

<a id="sym-721564"></a>

## TActorListAllocator::FPool::RequestList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 160 · function

```
FActorRepList & TActorListAllocator::FPool::RequestList()
```

Возвращает результат Block.RequestList с аргументами ListSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 160–160

```
160 Возвращает Block.RequestList(ListSize)
```

<a id="sym-721565"></a>

## TActorListAllocator::FPool::PreAllocateLists

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 163 · function

```
void TActorListAllocator::FPool::PreAllocateLists(int32 NumLists)
```

AST · строки 163–171

```
165 Объявляет — FBlock* CurrentBlock = &Block;
166 Цикл с условием — while(NumLists > NumListsPerBlock)
168   Записывает в CurrentBlock значение CurrentBlock->GetNext(ListSize)
169   Обновляет NumLists операцией -= с NumListsPerBlock
```

<a id="sym-721566"></a>

## TActorListAllocator::FPool::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 173 · function

```
void TActorListAllocator::FPool::CountBytes(FArchive & Ar) const
```

Передаёт управление Block.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает Block.CountBytes(Ar)
```

<a id="sym-721567"></a>

## TActorListAllocator::AllocList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 182 · function

```
FActorRepList * TActorListAllocator::AllocList(int32 DataNum)
```

AST · строки 182–190

```
184 Объявляет — uint32 NumBytes = sizeof(FActorRepList) + (DataNum * sizeof(FActorRepListType));
185 Объявляет — FActorRepList* NewList = (FActorRepList*)FMemory::Malloc(NumBytes);
186 Записывает в NewList->Max значение DataNum
187 Записывает в NewList->Num значение 0
188 Записывает в NewList->RefCount значение 0
189 Возвращает NewList
```

<a id="sym-721568"></a>

## TActorListAllocator::GetOrCreatePoolForListSize

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 192 · function

```
FPool & TActorListAllocator::GetOrCreatePoolForListSize(int32 ExpectedMaxSize,bool ForPreAllocation=false)
```

Границы Ctags · строки 192–212

```
194 Объявляет — FPool* Pool = PoolTable.FindByPredicate([&ExpectedMaxSize](const FPool& InPool) { return ExpectedMaxSize <= InPool.ListSize; });
195 Если (!Pool)
197   Вызывает QUICK_SCOPE_CYCLE_COUNTER(RepList_Pool_Allocation)
198   Если (!ForPreAllocation)
200     Вызывает UE_LOGF(LogReplicationGraph, Warning, "No pool big enough for requested list size %d. Creating a new pool. (You may want to preallocate a pool of this size or investigate why this size is needed)", ExpectedMaxSize)
201     Если (UReplicationGraph::OnListRequestExceedsPooledSize)
204       Вызывает UReplicationGraph::OnListRequestExceedsPooledSize(ExpectedMaxSize)
206     Записывает в ExpectedMaxSize значение FMath::RoundUpToPowerOfTwo(ExpectedMaxSize)
208   Вызывает checkf(PoolTable.Num() < MaxNumPools, TEXT("You cannot allocate anymore pools! Consider preallocating a pool of the max list size you will need."))
209   Записывает в Pool значение new (PoolTable) FPool( ExpectedMaxSize )
211 Возвращает *Pool
```

<a id="sym-721569"></a>

## TActorListAllocator::GetOrCreatePoolForListSize::__anon3dd93f400102

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 194 · function

```
TActorListAllocator::GetOrCreatePoolForListSize::__anon3dd93f400102(const FPool& InPool)
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — [&ExpectedMaxSize]
194 Возвращает ExpectedMaxSize <= InPool.ListSize
```

<a id="sym-721570"></a>

## FActorRepList::Release

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 223 · function

```
void FActorRepList::Release()
```

AST · строки 223–229

```
225 Если (RefCount-- == 1)
227   Вызывает GActorListAllocator.ReleaseList(*this)
```

<a id="sym-721571"></a>

## FActorRepListRefView::VerifyContents_Slow

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 231 · function

```
bool FActorRepListRefView::VerifyContents_Slow() const
```

AST · строки 231–251

```
233 Перебор — for (FActorRepListType Actor : *this)
235   Если (IsActorValidForReplication(Actor) == false)
237     Вызывает UE_LOGF(LogReplicationGraph, Warning, "Actor %ls not valid for replication", *GetActorRepListTypeDebugString(Actor))
238     Возвращает false
242   Объявляет — TWeakObjectPtr<AActor> WeakPtr(Actor);
243   Если (WeakPtr.Get() == nullptr)
245     Вызывает UE_LOGF(LogReplicationGraph, Warning, "Actor %ls failed WeakObjectPtr resolve", *GetActorRepListTypeDebugString(Actor))
246     Возвращает false
250 Возвращает true
```

<a id="sym-721572"></a>

## FActorRepListRefView::BuildDebugString

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 253 · function

```
FString FActorRepListRefView::BuildDebugString() const
```

AST · строки 253–265

```
255 Объявляет — FString Str;
256 Если (Num() > 0)
258   Обновляет Str операцией += с GetActorRepListTypeDebugString(RepList[0])
259   Цикл — for (int32 i = 1; i < Num(); ++i)
261     Обновляет Str операцией += с TEXT(", ") + GetActorRepListTypeDebugString(RepList[i])
264 Возвращает Str
```

<a id="sym-721573"></a>

## PrintRepListStats

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 268 · function

```
void PrintRepListStats(int32 mode)
```

Передаёт управление GActorListAllocator.LogStats с аргументами mode. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает GActorListAllocator.LogStats(mode)
```

<a id="sym-721574"></a>

## PrintRepListStatsAr

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 272 · function

```
void PrintRepListStatsAr(int32 mode,FOutputDevice & Ar)
```

Передаёт управление GActorListAllocator.LogStats с аргументами mode, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает GActorListAllocator.LogStats(mode, Ar)
```

<a id="sym-721575"></a>

## PrintRepListDetails

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 276 · function

```
void PrintRepListDetails(int32 PoolSize,int32 BlockIdx,int32 ListIdx)
```

Передаёт управление GActorListAllocator.LogDetails с аргументами PoolSize, BlockIdx, ListIdx. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает GActorListAllocator.LogDetails(PoolSize, BlockIdx, ListIdx)
```

<a id="sym-721576"></a>

## PreAllocateRepList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 282 · function

```
void PreAllocateRepList(int32 ListSize,int32 NumLists)
```

AST · строки 282–285

```
283 Пустое тело функции.
```

<a id="sym-721577"></a>

## CountReplicationGraphSharedBytes_Private

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 287 · function

```
void CountReplicationGraphSharedBytes_Private(FArchive & Ar)
```

Передаёт управление GActorListAllocator.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает GActorListAllocator.CountBytes(Ar)
```

<a id="sym-721578"></a>

## ForEachClientPIEWorld

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 300 · function

```
void ForEachClientPIEWorld(TFunction<void (UWorld *)> Func)
```

AST · строки 300–309

```
302 Цикл — for (TObjectIterator<UWorld> It; It; ++It)
304   Если (It->WorldType == EWorldType::PIE && It->GetNetMode() != NM_DedicatedServer)
306     Вызывает Func(*It)
```

<a id="sym-721579"></a>

## FReplicationGraphCSVTracker::FReplicationGraphCSVTracker

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 312 · function

```
FReplicationGraphCSVTracker::FReplicationGraphCSVTracker()
```

AST · строки 312–320

```
313 Инициализирует — : EverythingElse(TEXT("Other")) , EverythingElse_FastPath(TEXT("OtherFastPath")) , ActorDiscovery(TEXT("ActorDiscovery"))
317 Вызывает ResetTrackedClasses()
319 Вызывает GConfig->GetBool(TEXT("ReplicationGraphCSVTracker"), TEXT("bReportUntrackedClasses"), bReportUntrackedClasses, GEngineIni)
```

<a id="sym-721580"></a>

## LogListDetails

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 323 · function

```
void LogListDetails(FActorRepList & RepList,FOutputDevice & Ar)
```

AST · строки 323–333

```
325 Объявляет — FString ListContentString;
326 Цикл — for ( int32 i=0; i < RepList.Num; ++i)
328   Обновляет ListContentString операцией += с GetActorRepListTypeDebugString(RepList.Data[i])
329   Если (i < RepList.Num - 1)
329     Обновляет ListContentString операцией += с TEXT(" ")
331 Вызывает Ar.Logf(TEXT("Num: %d. Ref: %d [%s]"), RepList.Num, RepList.RefCount, *ListContentString)
332 Вызывает Ar.Logf(TEXT(""))
```

<a id="sym-721581"></a>

## TActorListAllocator::LogStats

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 336 · function

```
void TActorListAllocator::LogStats(int32 Mode,FOutputDevice & Ar)
```

AST · строки 336–404

```
338 Объявляет — uint32 NumPools = PoolTable.Num();
339 Объявляет — uint32 NumBlocks = 0;
340 Объявляет — uint32 NumUsedLists = 0;
341 Объявляет — uint32 NumElements = 0;
342 Объявляет — uint32 NumListBytes = 0;
343 Цикл — for (int32 PoolIdx=0; PoolIdx < PoolTable.Num(); ++PoolIdx)
345   Объявляет — FPool& Pool = PoolTable[PoolIdx];
347   Объявляет — typename FPool::FBlock* B = &Pool.Block;
348   Объявляет — uint32 NumBlocksThisPool = 0;
349   Объявляет — uint32 NumUsedThisPool = 0;
351   Объявляет — FString BlockBinaryStr;
353   Цикл с условием — while(B)
355     Операция — NumBlocksThisPool++
356     Обновляет NumElements операцией += с (NumListsPerBlock * Pool.ListSize)
357     Обновляет NumListBytes операцией += с NumListsPerBlock * (sizeof(FActorRepList) + (Pool.ListSize * sizeof(FActorRepListType)))
360     Если (Mode >= 2)
362       Цикл — for (int32 i=0; i < B->UsedListsBitArray.Num(); ++i)
364         Обновляет BlockBinaryStr операцией += с B->UsedListsBitArray[i] ? *LexToString(B->Lists[i].RefCount) : TEXT("0")
366       Обновляет BlockBinaryStr операцией += с TEXT(" ")
369     Объявляет — uint32 NumUsedThisBlock = 0;
370     Цикл — for (TConstSetBitIterator<TFixedAllocator<NumListsPerBlock>> It(B->UsedListsBitArray); It; ++It)
372       Операция — NumUsedThisBlock++
375       Если (Mode >= 3)
377         Вызывает LogListDetails(B->Lists[It.GetIndex()], Ar)
381     Обновляет NumUsedLists операцией += с NumUsedThisBlock
382     Обновляет NumUsedThisPool операцией += с NumUsedThisBlock
384     Записывает в B значение B->Next.Get()
387   Если (Mode > 1)
389     Вызывает Ar.Logf(TEXT("%s"), *BlockBinaryStr)
393   Если (Mode >= 1)
395     Вызывает Ar.Logf(TEXT("Pool[%d] ListSize: %d. NumBlocks: %d NumUsedLists: %d"), PoolIdx, Pool.ListSize, NumBlocksThisPool, NumUsedThisPool)
397   Обновляет NumUsedLists операцией += с NumUsedThisPool
398   Обновляет NumBlocks операцией += с NumBlocksThisPool
402 Вызывает Ar.Logf(TEXT(""))
403 Вызывает Ar.Logf(TEXT("[TOTAL] NumPools: %u. NumBlocks: %u. NumUsedLists: %u NumElements: %u ListBytes: %u"), NumPools, NumBlocks, NumUsedLists, NumElements, NumListBytes)
```

<a id="sym-721582"></a>

## TActorListAllocator::LogDetails

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 407 · function

```
void TActorListAllocator::LogDetails(int32 PoolSize,int32 BlockIdx,int32 ListIdx,FOutputDevice & Ar)
```

AST · строки 407–442

```
409 Объявляет — FPool* Pool = PoolTable.FindByPredicate([&PoolSize](const FPool& InPool) { return PoolSize <= InPool.ListSize; });
410 Если (!Pool)
412   Вызывает Ar.Logf(TEXT("Could not find suitable PoolSize %d"), PoolSize)
413   Завершает вызов без значения
416 Если (ListIdx > NumListsPerBlock)
418   Вызывает Ar.Logf(TEXT("ListIdx %d too big. Should be <= %d."), ListIdx, NumListsPerBlock)
419   Завершает вызов без значения
422 Объявляет — typename FPool::FBlock* B = &Pool->Block;
423 Цикл с условием — while(B && ListIdx-- > 0)
425   Записывает в B значение B->Next.Get()
428 Если (B)
430   Если (ListIdx < 0)
432     Цикл — for (TConstSetBitIterator<TFixedAllocator<NumListsPerBlock>> It(B->UsedListsBitArray); It; ++It)
434       Вызывает LogListDetails(B->Lists[It.GetIndex()], Ar)
437   Иначе
439     Вызывает LogListDetails(B->Lists[ListIdx], Ar)
```

<a id="sym-721583"></a>

## TActorListAllocator::LogDetails::__anon3dd93f400202

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 409 · function

```
TActorListAllocator::LogDetails::__anon3dd93f400202(const FPool& InPool)
```

Лямбда AST · строки 409–409

```
409 Захват лямбды — [&PoolSize]
409 Возвращает PoolSize <= InPool.ListSize
```

<a id="sym-721584"></a>

## FGlobalActorReplicationInfoMap::Remove

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 444 · function

```
int32 FGlobalActorReplicationInfoMap::Remove(const FActorRepListType & RemovedActor)
```

AST · строки 444–453

```
447 Если (FGlobalActorReplicationInfo* RemovedActorInfo = Find(RemovedActor))
449   Вызывает RemoveAllActorDependencies(RemovedActor, RemovedActorInfo)
452 Возвращает ActorMap.Remove(RemovedActor)
```

<a id="sym-721585"></a>

## FGlobalActorReplicationInfoMap::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 455 · function

```
void FGlobalActorReplicationInfoMap::NotifyActorRenamed(AActor * Actor,FName PreviousStreamingLevelName)
```

AST · строки 455–468

```
457 Если (FGlobalActorReplicationInfo* RenamedActorInfo = Find(Actor))
460   Перебор — for (AActor* ParentActor : RenamedActorInfo->ParentActorList)
462     Если (FGlobalActorReplicationInfo* ParentActorInfo = Find(ParentActor))
464       Вызывает ParentActorInfo->DependentActorList.UpdateActorLevel(Actor, PreviousStreamingLevelName)
```

<a id="sym-721586"></a>

## FGlobalActorReplicationInfoMap::AddDependentActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 470 · function

```
void FGlobalActorReplicationInfoMap::AddDependentActor(AActor * Parent,AActor * Child,FGlobalActorReplicationInfoMap::EWarnFlag WarnFlag)
```

AST · строки 470–524

```
478 Объявляет — const bool bIsParentValid = ensureMsgf(Parent && IsActorValidForReplication(Parent), TEXT("FGlobalActorReplicationInfoMap::AddDependentActor Invalid Parent! %s"), *GetPathNameSafe(Parent));
481 Объявляет — const bool bIsChildValid = ensureMsgf(Child && IsActorValidForReplication(Child), TEXT("FGlobalActorReplicationInfoMap::AddDependentActor Invalid Child! %s"), *GetPathNameSafe(Child));
484 Если (bIsParentValid && bIsChildValid)
486   Объявляет — const bool bDoAlreadyDependantWarning = EnumHasAnyFlags(WarnFlag, EWarnFlag::WarnAlreadyDependant);
487   Объявляет — const bool bDoNotRegisteredWarning = EnumHasAnyFlags(WarnFlag, EWarnFlag::WarnParentNotRegistered);
489   Объявляет — bool bChildIsAlreadyDependant(false);
490   Если (FGlobalActorReplicationInfo* ParentInfo = Find(Parent))
492     Записывает в bChildIsAlreadyDependant значение ParentInfo->DependentActorList.Contains(Child)
493     Если (bChildIsAlreadyDependant == false)
495       Если (IsActorValidForReplicationGather(Child))
497         Вызывает ParentInfo->DependentActorList.AddNetworkActor(Child)
501   Иначе
501     Если (bDoNotRegisteredWarning)
503       Вызывает UE_LOGF(LogReplicationGraph, Warning, "FGlobalActorReplicationInfoMap::AddDependentActor Parent %ls not registered yet, cannot add child %ls", *GetNameSafe(Parent), *GetNameSafe(Child))
506   Объявляет — bool bChildHadParentAlready(false);
507   Если (FGlobalActorReplicationInfo* ChildInfo = Find(Child))
509     Записывает в bChildHadParentAlready значение ChildInfo->ParentActorList.Find(Parent) != INDEX_NONE
510     Если (bChildHadParentAlready == false)
512       Если (IsActorValidForReplicationGather(Parent))
514         Вызывает ChildInfo->ParentActorList.Add(Parent)
519   Если (bDoAlreadyDependantWarning && (bChildIsAlreadyDependant || bChildHadParentAlready))
521     Вызывает UE_LOGF(LogReplicationGraph, Warning, "FGlobalActorReplicationInfoMap::AddDependentActor child %ls already dependant of parent %ls", *GetNameSafe(Child), *GetNameSafe(Parent))
```

<a id="sym-721587"></a>

## FNewReplicatedActorInfo::GetStreamingLevelNameOfActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 526 · function

```
FName FNewReplicatedActorInfo::GetStreamingLevelNameOfActor(const AActor * Actor)
```

AST · строки 526–530

```
528 Объявляет — ULevel* Level = Actor ? Cast<ULevel>(Actor->GetOuter()) : nullptr;
529 Возвращает (Level && Level->IsPersistentLevel() == false) ? Level->GetOutermost()->GetFName() : NAME_None
```

<a id="sym-721588"></a>

## FActorConnectionPair::FActorConnectionPair

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 532 · function

```
FActorConnectionPair::FActorConnectionPair(AActor * InActor,UNetConnection * InConnection)
```

AST · строки 532–536

```
533 Инициализирует — : Actor(InActor) , Connection(InConnection)
535 Пустое тело функции.
```

<a id="sym-721589"></a>

## FActorRepListStatCollector::WasNodeVisited

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 538 · function

```
bool FActorRepListStatCollector::WasNodeVisited(const UReplicationGraphNode * NodeToVisit)
```

AST · строки 538–542

```
540 Объявляет — const bool* Visited = VisitedNodes.Find(NodeToVisit);
541 Возвращает (Visited != nullptr)
```

<a id="sym-721590"></a>

## FActorRepListStatCollector::FlagNodeVisited

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 544 · function

```
void FActorRepListStatCollector::FlagNodeVisited(const UReplicationGraphNode * NodeToVisit)
```

Передаёт управление VisitedNodes.Add с аргументами NodeToVisit, true. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает VisitedNodes.Add(NodeToVisit, true)
```

<a id="sym-721591"></a>

## FActorRepListStatCollector::VisitRepList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 549 · function

```
void FActorRepListStatCollector::VisitRepList(const UReplicationGraphNode * NodeToVisit,const FActorRepListRefView & RepList)
```

AST · строки 549–564

```
551 Если (WasNodeVisited(NodeToVisit))
553   Завершает вызов без значения
556 Объявляет — FRepListStats& ClassStats = PerClassStats.FindOrAdd(NodeToVisit->GetClass()->GetFName());
558 Операция — ClassStats.NumLists++
559 Объявляет — const uint32 ListSize = (uint32)RepList.RepList.Num();
560 Обновляет ClassStats.NumActors операцией += с ListSize
561 Обновляет ClassStats.NumSlack операцией += с RepList.RepList.GetSlack()
562 Обновляет ClassStats.NumBytes операцией += с RepList.RepList.GetAllocatedSize()
563 Записывает в ClassStats.MaxListSize значение FMath::Max(ClassStats.MaxListSize, ListSize)
```

<a id="sym-721592"></a>

## FActorRepListStatCollector::VisitStreamingLevelCollection

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 566 · function

```
void FActorRepListStatCollector::VisitStreamingLevelCollection(const UReplicationGraphNode * NodeToVisit,const FStreamingLevelActorListCollection & StreamingLevelList)
```

AST · строки 566–600

```
568 Если (WasNodeVisited(NodeToVisit))
570   Завершает вызов без значения
573 Объявляет — FRepListStats& ClassStats = PerClassStats.FindOrAdd(NodeToVisit->GetClass()->GetFName());
576 Перебор — for (const FStreamingLevelActorListCollection::FStreamingLevelActors& LevelList : StreamingLevelList.StreamingLevelLists)
578   Объявляет — const uint32 ListSize = (uint32)LevelList.ReplicationActorList.RepList.Num();
579   Объявляет — const uint32 ListSlack = LevelList.ReplicationActorList.RepList.GetSlack();
580   Объявляет — const SIZE_T ListBytes = LevelList.ReplicationActorList.RepList.GetAllocatedSize();
583   Объявляет — FRepListStats& StreamingLevelStats = PerStreamingLevelStats.FindOrAdd(LevelList.StreamingLevelName);
585   Операция — StreamingLevelStats.NumLists++
586   Обновляет StreamingLevelStats.NumActors операцией += с ListSize
587   Обновляет StreamingLevelStats.NumSlack операцией += с ListSlack
588   Обновляет StreamingLevelStats.NumBytes операцией += с ListBytes
589   Записывает в StreamingLevelStats.MaxListSize значение FMath::Max(StreamingLevelStats.MaxListSize, ListSize)
593   Операция — ClassStats.NumLists++
594   Обновляет ClassStats.NumActors операцией += с ListSize
595   Обновляет ClassStats.NumSlack операцией += с ListSlack
596   Обновляет ClassStats.NumBytes операцией += с ListBytes
597   Записывает в ClassStats.MaxListSize значение FMath::Max(ClassStats.MaxListSize, ListSize)
```

<a id="sym-721593"></a>

## FActorRepListStatCollector::VisitExplicitStreamingLevelList

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 602 · function

```
void FActorRepListStatCollector::VisitExplicitStreamingLevelList(FName ListOwnerName,FName StreamingLevelName,const FActorRepListRefView & RepList)
```

AST · строки 602–621

```
604 Объявляет — const uint32 ListSize = (uint32)RepList.RepList.Num();
605 Объявляет — const uint32 ListSlack = RepList.RepList.GetSlack();
606 Объявляет — const SIZE_T ListBytes = RepList.RepList.GetAllocatedSize();
608 Объявляет — FRepListStats& ClassStats = PerClassStats.FindOrAdd(ListOwnerName);
609 Операция — ClassStats.NumLists++
610 Обновляет ClassStats.NumActors операцией += с ListSize
611 Обновляет ClassStats.NumSlack операцией += с ListSlack
612 Обновляет ClassStats.NumBytes операцией += с ListBytes
613 Записывает в ClassStats.MaxListSize значение FMath::Max(ClassStats.MaxListSize, ListSize)
615 Объявляет — FRepListStats& StreamingLevelStats = PerStreamingLevelStats.FindOrAdd(StreamingLevelName);
616 Операция — StreamingLevelStats.NumLists++
617 Обновляет StreamingLevelStats.NumActors операцией += с ListSize
618 Обновляет StreamingLevelStats.NumSlack операцией += с ListSlack
619 Обновляет StreamingLevelStats.NumBytes операцией += с ListBytes
620 Записывает в StreamingLevelStats.MaxListSize значение FMath::Max(StreamingLevelStats.MaxListSize, ListSize)
```

<a id="sym-721594"></a>

## FGatheredReplicationActorLists::GetLists

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 624 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FActorRepListConstView> & FGatheredReplicationActorLists::GetLists(EActorRepListTypeFlags ListFlags) const
```

Границы Ctags · строки 624–644

```
628 Объявляет — static FActorRepListRefView ActorListView;
629 Вызывает ActorListView.Reset()
631 Объявляет — const TArrayView<const FActorRepListType> Actors = ViewActors(ListFlags);
632 Вызывает ActorListView.Reserve(Actors.Num())
633 Перебор — for (const FActorRepListType& Actor : Actors)
635   Вызывает ActorListView.Add(Actor)
638 Объявляет — static TArray<FActorRepListConstView> ArrayOfViewsOfActors;
639 Вызывает ArrayOfViewsOfActors.Reset()
640 Вызывает ArrayOfViewsOfActors.Reserve(1)
641 Вызывает ArrayOfViewsOfActors.Add(FActorRepListConstView(ActorListView))
643 Возвращает ArrayOfViewsOfActors
```

<a id="sym-721595"></a>

## FLevelBasedActorList::AddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 647 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FLevelBasedActorList::AddNetworkActor(AActor * NetActor)
```

AST · строки 647–659

```
649 Объявляет — FNewReplicatedActorInfo ActorInfo(NetActor);
651 Если (ActorInfo.StreamingLevelName == NAME_None)
653   Вызывает PermanentLevelActors.Add(NetActor)
655 Иначе
657   Вызывает StreamingLevelActors.AddActor(ActorInfo)
```

<a id="sym-721596"></a>

## FLevelBasedActorList::RemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 661 · function

```
bool FLevelBasedActorList::RemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 661–671

```
663 Если (ActorInfo.StreamingLevelName == NAME_None)
665   Возвращает PermanentLevelActors.RemoveFast(ActorInfo.Actor)
667 Иначе
669   Возвращает StreamingLevelActors.RemoveActorFast(ActorInfo)
```

<a id="sym-721597"></a>

## FLevelBasedActorList::RemoveNetworkActorOrdered

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 673 · function

```
bool FLevelBasedActorList::RemoveNetworkActorOrdered(AActor * NetActor)
```

AST · строки 673–685

```
675 Объявляет — FNewReplicatedActorInfo ActorInfo(NetActor);
677 Если (ActorInfo.StreamingLevelName == NAME_None)
679   Возвращает PermanentLevelActors.RemoveSlow(NetActor)
681 Иначе
683   Возвращает StreamingLevelActors.RemoveActor(ActorInfo, false)
```

<a id="sym-721598"></a>

## FLevelBasedActorList::Contains

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 687 · function

```
bool FLevelBasedActorList::Contains(AActor * NetActor) const
```

AST · строки 687–699

```
689 Объявляет — FNewReplicatedActorInfo ActorInfo(NetActor);
691 Если (ActorInfo.StreamingLevelName == NAME_None)
693   Возвращает PermanentLevelActors.Contains(NetActor)
695 Иначе
697   Возвращает StreamingLevelActors.Contains(ActorInfo)
```

<a id="sym-721599"></a>

## FLevelBasedActorList::Reset

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 701 · function

```
void FLevelBasedActorList::Reset()
```

AST · строки 701–705

```
703 Вызывает PermanentLevelActors.Reset()
704 Вызывает StreamingLevelActors.Reset()
```

<a id="sym-721600"></a>

## FLevelBasedActorList::Gather

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 707 · function

```
void FLevelBasedActorList::Gather(const FConnectionGatherActorListParameters & Params) const
```

AST · строки 707–711

```
709 Вызывает Params.OutGatheredReplicationLists.AddReplicationActorList(PermanentLevelActors)
710 Вызывает StreamingLevelActors.Gather(Params)
```

<a id="sym-721601"></a>

## FLevelBasedActorList::Gather

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 713 · function

```
void FLevelBasedActorList::Gather(const UNetReplicationGraphConnection & ConnectionManager,FGatheredReplicationActorLists & OutGatheredList) const
```

AST · строки 713–717

```
715 Вызывает OutGatheredList.AddReplicationActorList(PermanentLevelActors)
716 Вызывает StreamingLevelActors.Gather(ConnectionManager, OutGatheredList)
```

<a id="sym-721602"></a>

## FLevelBasedActorList::AppendAllLists

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 719 · function

```
void FLevelBasedActorList::AppendAllLists(FGatheredReplicationActorLists & OutGatheredList) const
```

AST · строки 719–723

```
721 Вызывает OutGatheredList.AddReplicationActorList(PermanentLevelActors)
722 Вызывает StreamingLevelActors.AppendAllLists(OutGatheredList)
```

<a id="sym-721603"></a>

## FLevelBasedActorList::GetAllActors

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 725 · function

```
void FLevelBasedActorList::GetAllActors(TArray<AActor * > & OutAllActors) const
```

AST · строки 725–740

```
727 Ветка препроцессора — #if !UE_ACTOR_REPLIST_TYPE_EXTRA_SAFETY
728   Вызывает PermanentLevelActors.AppendToTArray(OutAllActors)
729   Вызывает StreamingLevelActors.GetAll_Debug(OutAllActors)
730   Ветка препроцессора — #else
731     Объявляет — TArray<FActorRepListType> AllActors;
732     Вызывает PermanentLevelActors.AppendToTArray(AllActors)
733     Вызывает StreamingLevelActors.GetAll_Debug(AllActors)
735     Перебор — for (const FActorRepListType& RepListActor : AllActors)
737       Вызывает OutAllActors.Add(RepListActor)
```

<a id="sym-721604"></a>

## FLevelBasedActorList::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 742 · function

```
void FLevelBasedActorList::CountBytes(FArchive & Ar) const
```

AST · строки 742–746

```
744 Вызывает PermanentLevelActors.CountBytes(Ar)
745 Вызывает StreamingLevelActors.CountBytes(Ar)
```

<a id="sym-721605"></a>

## FLevelBasedActorList::UpdateActorLevel

Plugins/Runtime/ReplicationGraph/Source/Private/ReplicationGraphTypes.cpp, строка 748 · function

```
void FLevelBasedActorList::UpdateActorLevel(AActor * NetActor,FName PreviousStreamingLevelName)
```

AST · строки 748–769

```
750 Объявляет — bool bRemovedActor = false;
752 Если (PreviousStreamingLevelName == NAME_None)
754   Записывает в bRemovedActor значение PermanentLevelActors.RemoveFast(NetActor)
756 Иначе
758   Записывает в bRemovedActor значение StreamingLevelActors.RemoveActorFromLevelFast(NetActor, PreviousStreamingLevelName)
761 Если (bRemovedActor)
763   Вызывает AddNetworkActor(NetActor)
765 Иначе
767   Вызывает UE_LOGF(LogReplicationGraph, Warning, "FLevelBasedActorList::UpdateActorLevel did not find existing actor %ls in level lists", *GetFullNameSafe(NetActor))
```

<a id="sym-721606"></a>

## FConnectionAlwaysRelevantNodePair::FConnectionAlwaysRelevantNodePair

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 17 · function

```
FConnectionAlwaysRelevantNodePair::FConnectionAlwaysRelevantNodePair()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-721607"></a>

## FConnectionAlwaysRelevantNodePair::FConnectionAlwaysRelevantNodePair

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 18 · function

```
FConnectionAlwaysRelevantNodePair::FConnectionAlwaysRelevantNodePair(UNetConnection * InConnection,UReplicationGraphNode_AlwaysRelevant_ForConnection * InNode)
```

AST · строки 18–18

```
18 Инициализирует — : NetConnection(InConnection), Node(InNode)
18 Пустое тело функции.
```

<a id="sym-721608"></a>

## FConnectionAlwaysRelevantNodePair::operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 19 · prototype

```
bool FConnectionAlwaysRelevantNodePair::operator ==(UNetConnection * InConnection) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721219)

<a id="sym-721609"></a>

## UBasicReplicationGraph::UBasicReplicationGraph

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 45 · prototype

```
UBasicReplicationGraph::UBasicReplicationGraph()
```

[Разбор связанной реализации](symbols-0722.md#sym-721209)

<a id="sym-721610"></a>

## UBasicReplicationGraph::InitGlobalActorClassSettings

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 47 · prototype

```
void UBasicReplicationGraph::InitGlobalActorClassSettings()
```

[Разбор связанной реализации](symbols-0722.md#sym-721210)

<a id="sym-721611"></a>

## UBasicReplicationGraph::InitGlobalGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 48 · prototype

```
void UBasicReplicationGraph::InitGlobalGraphNodes()
```

[Разбор связанной реализации](symbols-0722.md#sym-721211)

<a id="sym-721612"></a>

## UBasicReplicationGraph::InitConnectionGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 49 · prototype

```
void UBasicReplicationGraph::InitConnectionGraphNodes(UNetReplicationGraphConnection * RepGraphConnection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721212)

<a id="sym-721613"></a>

## UBasicReplicationGraph::RouteAddNetworkActorToNodes

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 50 · prototype

```
void UBasicReplicationGraph::RouteAddNetworkActorToNodes(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & GlobalInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721213)

<a id="sym-721614"></a>

## UBasicReplicationGraph::RouteRemoveNetworkActorToNodes

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 51 · prototype

```
void UBasicReplicationGraph::RouteRemoveNetworkActorToNodes(const FNewReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721214)

<a id="sym-721615"></a>

## UBasicReplicationGraph::RouteRenameNetworkActorToNodes

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 54 · prototype

```
void UBasicReplicationGraph::RouteRenameNetworkActorToNodes(const FRenamedReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721215)

<a id="sym-721616"></a>

## UBasicReplicationGraph::ServerReplicateActors

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 57 · prototype

```
int32 UBasicReplicationGraph::ServerReplicateActors(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0722.md#sym-721217)

<a id="sym-721617"></a>

## UBasicReplicationGraph::GetAlwaysRelevantNodeForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 72 · prototype

```
UReplicationGraphNode_AlwaysRelevant_ForConnection * UBasicReplicationGraph::GetAlwaysRelevantNodeForConnection(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721216)

<a id="sym-721618"></a>

## UBasicReplicationGraph::OnGameplayDebuggerOwnerChange

Plugins/Runtime/ReplicationGraph/Source/Public/BasicReplicationGraph.h, строка 75 · prototype

```
void UBasicReplicationGraph::OnGameplayDebuggerOwnerChange(AGameplayDebuggerCategoryReplicator * Debugger,APlayerController * OldOwner)
```

[Разбор связанной реализации](symbols-0722.md#sym-721218)

<a id="sym-721619"></a>

## UReplicationGraphNode::UReplicationGraphNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 75 · prototype

```
UE_API UReplicationGraphNode::UReplicationGraphNode()
```

[Разбор связанной реализации](symbols-0722.md#sym-721326)

<a id="sym-721620"></a>

## UReplicationGraphNode::Serialize

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 77 · prototype

```
UE_API void UReplicationGraphNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0722.md#sym-721327)

<a id="sym-721621"></a>

## UReplicationGraphNode::NotifyAddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 80 · prototype

```
void UReplicationGraphNode::NotifyAddNetworkActor(const FNewReplicatedActorInfo & Actor)
```

Явное объявление · строки 80–80

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-721622"></a>

## UReplicationGraphNode::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 83 · prototype

```
bool UReplicationGraphNode::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & Actor,bool bWarnIfNotFound=true)
```

Явное объявление · строки 83–83

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-721623"></a>

## UReplicationGraphNode::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 90 · prototype

```
bool UReplicationGraphNode::NotifyActorRenamed(const FRenamedReplicatedActorInfo & Actor,bool bWarnIfNotFound=true)
```

Явное объявление · строки 90–90

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-721624"></a>

## UReplicationGraphNode::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 93 · prototype

```
UE_API void UReplicationGraphNode::NotifyResetAllNetworkActors()
```

[Разбор связанной реализации](symbols-0722.md#sym-721328)

Комментарий исходника

```
Called when world changes or when all subclasses should dump any persistent data/lists about replicated actors here. (The new/next world will be set before this is called)
```

<a id="sym-721625"></a>

## UReplicationGraphNode::TearDown

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 96 · prototype

```
UE_API void UReplicationGraphNode::TearDown()
```

[Разбор связанной реализации](symbols-0722.md#sym-721332)

Комментарий исходника

```
Mark the node and all its children PendingKill
```

<a id="sym-721626"></a>

## UReplicationGraphNode::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 98 · prototype

```
void UReplicationGraphNode::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

Явное объявление · строки 98–98

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-721627"></a>

## UReplicationGraphNode::PrepareForReplication

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 101 · function

```
void UReplicationGraphNode::PrepareForReplication()
```

Границы Ctags · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-721628"></a>

## UReplicationGraphNode::GetAllActorsInNode_Debugging

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 104 · prototype

```
UE_API void UReplicationGraphNode::GetAllActorsInNode_Debugging(TArray<FActorRepListType> & OutArray) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721525)

Комментарий исходника

```
Debugging only function to return a normal TArray of actor rep list (for logging, debug UIs, etc)
```

<a id="sym-721629"></a>

## UReplicationGraphNode::VerifyActorReferences

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 107 · prototype

```
UE_API void UReplicationGraphNode::VerifyActorReferences()
```

[Разбор связанной реализации](symbols-0722.md#sym-721526)

Комментарий исходника

```
Debugging only function to verify referenced actors (if any) are still valid.
```

<a id="sym-721630"></a>

## UReplicationGraphNode::GetRequiresPrepareForReplication

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 111 · function

```
bool UReplicationGraphNode::GetRequiresPrepareForReplication() const
```

AST · строки 111–111

```
111 Возвращает bRequiresPrepareForReplicationCall
```

<a id="sym-721631"></a>

## UReplicationGraphNode::Initialize

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 113 · function

```
void UReplicationGraphNode::Initialize(const TSharedPtr<FReplicationGraphGlobalData> & InGraphGlobals)
```

Выполняет присваивание GraphGlobals из InGraphGlobals. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в GraphGlobals значение InGraphGlobals
```

<a id="sym-721632"></a>

## UReplicationGraphNode::GetWorld

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 115 · function

```
UWorld * UReplicationGraphNode::GetWorld() const
```

AST · строки 115–115

```
115 Возвращает GraphGlobals.IsValid() ? GraphGlobals->World : nullptr
```

<a id="sym-721633"></a>

## UReplicationGraphNode::LogNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 117 · prototype

```
UE_API void UReplicationGraphNode::LogNode(FReplicationGraphDebugInfo & DebugInfo,const FString & NodeName) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721528)

<a id="sym-721634"></a>

## UReplicationGraphNode::GetDebugString

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 119 · function

```
FString UReplicationGraphNode::GetDebugString() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает GetName()
```

<a id="sym-721635"></a>

## UReplicationGraphNode::DoCollectActorRepListStats

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 121 · prototype

```
UE_API void UReplicationGraphNode::DoCollectActorRepListStats(struct FActorRepListStatCollector & StatsCollector) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721333)

<a id="sym-721636"></a>

## UReplicationGraphNode::CreateChildNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 125 · function

```
T * UReplicationGraphNode::CreateChildNode()
```

AST · строки 125–131

```
127 Объявляет — T* NewNode = NewObject<T>(this);
128 Вызывает NewNode->Initialize(GraphGlobals)
129 Вызывает AllChildNodes.Add(NewNode)
130 Возвращает NewNode
```

<a id="sym-721637"></a>

## UReplicationGraphNode::CreateChildNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 135 · function

```
T * UReplicationGraphNode::CreateChildNode(FName NodeBaseName)
```

AST · строки 135–142

```
137 Объявляет — FName UniqueNodeName = MakeUniqueObjectName(this, T::StaticClass(), NodeBaseName);
138 Объявляет — T* NewNode = NewObject<T>(this, UniqueNodeName);
139 Вызывает NewNode->Initialize(GraphGlobals)
140 Вызывает AllChildNodes.Add(NewNode)
141 Возвращает NewNode
```

<a id="sym-721638"></a>

## UReplicationGraphNode::RemoveChildNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 153 · prototype

```
UE_API bool UReplicationGraphNode::RemoveChildNode(UReplicationGraphNode * OutChildNode,UReplicationGraphNode::NodeOrdering NodeOrder=UReplicationGraphNode::NodeOrdering::IgnoreOrdering)
```

[Разбор связанной реализации](symbols-0722.md#sym-721329)

Комментарий исходника

```
Remove a child node from our list and flag it for destruction. Returns if the node was found or not
```

<a id="sym-721639"></a>

## UReplicationGraphNode::CleanChildNodes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 156 · prototype

```
UE_API void UReplicationGraphNode::CleanChildNodes(UReplicationGraphNode::NodeOrdering NodeOrder)
```

[Разбор связанной реализации](symbols-0722.md#sym-721330)

Комментарий исходника

```
Remove all null and about to be destroyed nodes from our list
```

<a id="sym-721640"></a>

## UReplicationGraphNode::OnCollectActorRepListStats

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 163 · function

```
void UReplicationGraphNode::OnCollectActorRepListStats(struct FActorRepListStatCollector & StatsCollector) const
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-721641"></a>

## UReplicationGraphNode::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 169 · function

```
void UReplicationGraphNode::VerifyActorReferencesInternal()
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-721642"></a>

## UReplicationGraphNode::VerifyActorReference

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 171 · prototype

```
UE_API bool UReplicationGraphNode::VerifyActorReference(const FActorRepListType & Actor) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721527)

<a id="sym-721643"></a>

## UReplicationGraphNode_ActorList::Serialize

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 193 · prototype

```
UE_API void UReplicationGraphNode_ActorList::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0722.md#sym-721347)

<a id="sym-721644"></a>

## UReplicationGraphNode_ActorList::NotifyAddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 195 · prototype

```
UE_API void UReplicationGraphNode_ActorList::NotifyAddNetworkActor(const FNewReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721348)

<a id="sym-721645"></a>

## UReplicationGraphNode_ActorList::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 197 · prototype

```
UE_API bool UReplicationGraphNode_ActorList::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound=true)
```

[Разбор связанной реализации](symbols-0722.md#sym-721349)

<a id="sym-721646"></a>

## UReplicationGraphNode_ActorList::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 199 · prototype

```
UE_API bool UReplicationGraphNode_ActorList::NotifyActorRenamed(const FRenamedReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound=true)
```

[Разбор связанной реализации](symbols-0722.md#sym-721350)

<a id="sym-721647"></a>

## UReplicationGraphNode_ActorList::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 201 · prototype

```
UE_API void UReplicationGraphNode_ActorList::NotifyResetAllNetworkActors()
```

[Разбор связанной реализации](symbols-0722.md#sym-721352)

<a id="sym-721648"></a>

## UReplicationGraphNode_ActorList::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 203 · prototype

```
UE_API void UReplicationGraphNode_ActorList::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721353)

<a id="sym-721649"></a>

## UReplicationGraphNode_ActorList::LogNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 205 · prototype

```
UE_API void UReplicationGraphNode_ActorList::LogNode(FReplicationGraphDebugInfo & DebugInfo,const FString & NodeName) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721359)

<a id="sym-721650"></a>

## UReplicationGraphNode_ActorList::GetAllActorsInNode_Debugging

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 207 · prototype

```
UE_API void UReplicationGraphNode_ActorList::GetAllActorsInNode_Debugging(TArray<FActorRepListType> & OutArray) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721355)

<a id="sym-721651"></a>

## UReplicationGraphNode_ActorList::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 209 · prototype

```
UE_API void UReplicationGraphNode_ActorList::VerifyActorReferencesInternal()
```

[Разбор связанной реализации](symbols-0722.md#sym-721356)

<a id="sym-721652"></a>

## UReplicationGraphNode_ActorList::TearDown

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 211 · prototype

```
UE_API void UReplicationGraphNode_ActorList::TearDown()
```

[Разбор связанной реализации](symbols-0722.md#sym-721357)

<a id="sym-721653"></a>

## UReplicationGraphNode_ActorList::RemoveNetworkActorFast

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 214 · prototype

```
UE_API bool UReplicationGraphNode_ActorList::RemoveNetworkActorFast(const FNewReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721351)

Комментарий исходника

```
Removes the actor very quickly but breaks the list order
```

<a id="sym-721654"></a>

## UReplicationGraphNode_ActorList::DeepCopyActorListsFrom

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 217 · prototype

```
UE_API void UReplicationGraphNode_ActorList::DeepCopyActorListsFrom(const UReplicationGraphNode_ActorList * Source)
```

[Разбор связанной реализации](symbols-0722.md#sym-721354)

Комментарий исходника

```
Copies the contents of Source into this node. Note this does not copy child nodes, just the ReplicationActorList/StreamingLevelCollection lists on this node.
```

<a id="sym-721655"></a>

## UReplicationGraphNode_ActorList::LogActorList

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 222 · prototype

```
UE_API void UReplicationGraphNode_ActorList::LogActorList(FReplicationGraphDebugInfo & DebugInfo) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721360)

Комментарий исходника

```
Just logs our ReplicationActorList and StreamingLevelCollection (not our child nodes). Useful when subclasses override LogNode
```

<a id="sym-721656"></a>

## UReplicationGraphNode_ActorList::OnCollectActorRepListStats

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 224 · prototype

```
UE_API void UReplicationGraphNode_ActorList::OnCollectActorRepListStats(struct FActorRepListStatCollector & StatsCollector) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721358)

<a id="sym-721657"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::FSettings::FBucketThresholds::FBucketThresholds

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 255 · function

```
UReplicationGraphNode_ActorListFrequencyBuckets::FSettings::FBucketThresholds::FBucketThresholds(int32 InMaxActors,int32 InNumBuckets)
```

AST · строки 255–255

```
255 Инициализирует — : MaxActors(InMaxActors), NumBuckets(InNumBuckets)
255 Пустое тело функции.
```

<a id="sym-721658"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::FSettings::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 262 · function

```
void UReplicationGraphNode_ActorListFrequencyBuckets::FSettings::CountBytes(FArchive & Ar) const
```

Передаёт управление BucketThresholds.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает BucketThresholds.CountBytes(Ar)
```

<a id="sym-721659"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::GetSettings

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 274 · function

```
const FSettings & UReplicationGraphNode_ActorListFrequencyBuckets::GetSettings() const
```

Границы Ctags · строки 274–274

```
274 Возвращает Settings.IsValid() ? *Settings.Get() : DefaultSettings
```

<a id="sym-721660"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::UReplicationGraphNode_ActorListFrequencyBuckets

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 276 · function

```
UReplicationGraphNode_ActorListFrequencyBuckets::UReplicationGraphNode_ActorListFrequencyBuckets()
```

AST · строки 276–276

```
276 Если (!HasAnyFlags(RF_ClassDefaultObject))
276   Вызывает SetNonStreamingCollectionSize(GetSettings().NumBuckets)
```

<a id="sym-721661"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::Serialize

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 278 · prototype

```
UE_API void UReplicationGraphNode_ActorListFrequencyBuckets::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0722.md#sym-721361)

<a id="sym-721662"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::NotifyAddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 280 · prototype

```
UE_API void UReplicationGraphNode_ActorListFrequencyBuckets::NotifyAddNetworkActor(const FNewReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721362)

<a id="sym-721663"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 282 · prototype

```
UE_API bool UReplicationGraphNode_ActorListFrequencyBuckets::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound=true)
```

[Разбор связанной реализации](symbols-0722.md#sym-721363)

<a id="sym-721664"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 284 · prototype

```
UE_API bool UReplicationGraphNode_ActorListFrequencyBuckets::NotifyActorRenamed(const FRenamedReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound=true)
```

[Разбор связанной реализации](symbols-0722.md#sym-721364)

<a id="sym-721665"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 286 · prototype

```
UE_API void UReplicationGraphNode_ActorListFrequencyBuckets::NotifyResetAllNetworkActors()
```

[Разбор связанной реализации](symbols-0722.md#sym-721365)

<a id="sym-721666"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 288 · prototype

```
UE_API void UReplicationGraphNode_ActorListFrequencyBuckets::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721366)

<a id="sym-721667"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::LogNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 290 · prototype

```
UE_API void UReplicationGraphNode_ActorListFrequencyBuckets::LogNode(FReplicationGraphDebugInfo & DebugInfo,const FString & NodeName) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721372)

<a id="sym-721668"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::TearDown

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 292 · prototype

```
UE_API void UReplicationGraphNode_ActorListFrequencyBuckets::TearDown()
```

[Разбор связанной реализации](symbols-0722.md#sym-721373)

<a id="sym-721669"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::GetAllActorsInNode_Debugging

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 294 · prototype

```
UE_API void UReplicationGraphNode_ActorListFrequencyBuckets::GetAllActorsInNode_Debugging(TArray<FActorRepListType> & OutArray) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721369)

<a id="sym-721670"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 296 · prototype

```
UE_API void UReplicationGraphNode_ActorListFrequencyBuckets::VerifyActorReferencesInternal()
```

[Разбор связанной реализации](symbols-0722.md#sym-721370)

<a id="sym-721671"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::OnCollectActorRepListStats

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 298 · prototype

```
UE_API void UReplicationGraphNode_ActorListFrequencyBuckets::OnCollectActorRepListStats(struct FActorRepListStatCollector & StatsCollector) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721371)

<a id="sym-721672"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::SetNonStreamingCollectionSize

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 300 · prototype

```
UE_API void UReplicationGraphNode_ActorListFrequencyBuckets::SetNonStreamingCollectionSize(const int32 NewSize)
```

[Разбор связанной реализации](symbols-0722.md#sym-721367)

<a id="sym-721673"></a>

## UReplicationGraphNode_ActorListFrequencyBuckets::CheckRebalance

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 304 · prototype

```
UE_API void UReplicationGraphNode_ActorListFrequencyBuckets::CheckRebalance()
```

[Разбор связанной реализации](symbols-0722.md#sym-721368)

<a id="sym-721674"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::UReplicationGraphNode_DynamicSpatialFrequency

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 328 · prototype

```
UE_API UReplicationGraphNode_DynamicSpatialFrequency::UReplicationGraphNode_DynamicSpatialFrequency()
```

[Разбор связанной реализации](symbols-0722.md#sym-721378)

<a id="sym-721675"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 330 · prototype

```
UE_API void UReplicationGraphNode_DynamicSpatialFrequency::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721380)

<a id="sym-721676"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 332 · prototype

```
UE_API void UReplicationGraphNode_DynamicSpatialFrequency::VerifyActorReferencesInternal()
```

[Разбор связанной реализации](symbols-0722.md#sym-721381)

<a id="sym-721677"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::FSpatializationZone::FSpatializationZone

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 339 · function

```
UReplicationGraphNode_DynamicSpatialFrequency::FSpatializationZone::FSpatializationZone(float InMinDotProduct,float InMinDistPct,float InMaxDistPct,uint32 InMinRepPeriod,uint32 InMaxRepPeriod,uint32 InMinRepPeriod_FastPath,uint32 InMaxRepPeriod_FastPath)
```

AST · строки 339–340

```
339 Инициализирует — : MinDotProduct(InMinDotProduct), MinDistPct(InMinDistPct), MaxDistPct(InMaxDistPct), MinRepPeriod(InMinRepPeriod), MaxRepPeriod(InMaxRepPeriod), FastPath_MinRepPeriod(InMinRepPeriod_FastPath), FastPath_MaxRepPeriod(InMaxRepPeriod_FastPath)
340 Пустое тело функции.
```

<a id="sym-721678"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::FSpatializationZone::FSpatializationZone

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 343 · function

```
UReplicationGraphNode_DynamicSpatialFrequency::FSpatializationZone::FSpatializationZone(float InMinDotProduct,float InMinDistPct,float InMaxDistPct,float InMinRepHz,float InMaxRepHz,float InMinRepHz_FastPath,float InMaxRepHz_FastPath,float TickRate)
```

AST · строки 343–345

```
343 Инициализирует — : MinDotProduct(InMinDotProduct), MinDistPct(InMinDistPct), MaxDistPct(InMaxDistPct), MinRepPeriod(HzToFrm(InMinRepHz,TickRate)), MaxRepPeriod(HzToFrm(InMaxRepHz,TickRate)), FastPath_MinRepPeriod(HzToFrm(InMinRepHz_FastPath,TickRate)), FastPath_MaxRepPeriod(HzToFrm(InMaxRepHz_FastPath,TickRate))
345 Пустое тело функции.
```

<a id="sym-721679"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::FSpatializationZone::HzToFrm

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 357 · function

```
uint32 UReplicationGraphNode_DynamicSpatialFrequency::FSpatializationZone::HzToFrm(float Hz,float TargetFrameRate)
```

AST · строки 357–360

```
359 Возвращает Hz > 0.f ? (uint32)FMath::CeilToInt(TargetFrameRate / Hz) : 0
```

<a id="sym-721680"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::FSettings::FSettings

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 365 · function

```
UReplicationGraphNode_DynamicSpatialFrequency::FSettings::FSettings()
```

AST · строки 365–365

```
365 Инициализирует — :MaxBitsPerFrame(0), MaxNearestActors(-1)
365 Пустое тело функции.
```

<a id="sym-721681"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::FSettings::FSettings

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 367 · function

```
UReplicationGraphNode_DynamicSpatialFrequency::FSettings::FSettings(TArrayView<FSpatializationZone> InZoneSettings,TArrayView<FSpatializationZone> InZoneSettings_NonFastSharedActors,int64 InMaxBitsPerFrame,int32 InMaxNearestActors=-1)
```

AST · строки 367–368

```
368 Инициализирует — : ZoneSettings(InZoneSettings), ZoneSettings_NonFastSharedActors(InZoneSettings_NonFastSharedActors), MaxBitsPerFrame(InMaxBitsPerFrame), MaxNearestActors(InMaxNearestActors)
368 Пустое тело функции.
```

<a id="sym-721682"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::GetSettings

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 379 · function

```
FSettings & UReplicationGraphNode_DynamicSpatialFrequency::GetSettings()
```

Границы Ctags · строки 379–379

```
379 Возвращает Settings ? *Settings : DefaultSettings
```

<a id="sym-721683"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::FDynamicSpatialFrequency_SortedItem::FDynamicSpatialFrequency_SortedItem

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 387 · function

```
UReplicationGraphNode_DynamicSpatialFrequency::FDynamicSpatialFrequency_SortedItem::FDynamicSpatialFrequency_SortedItem()
```

AST · строки 387–387

```
387 Пустое тело функции.
```

<a id="sym-721684"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::FDynamicSpatialFrequency_SortedItem::FDynamicSpatialFrequency_SortedItem

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 388 · function

```
UReplicationGraphNode_DynamicSpatialFrequency::FDynamicSpatialFrequency_SortedItem::FDynamicSpatialFrequency_SortedItem(AActor * InActor,int32 InFramesTillReplicate,bool InEnableFastPath,FGlobalActorReplicationInfo * InGlobal,FConnectionReplicationActorInfo * InConnection)
```

AST · строки 388–389

```
389 Инициализирует — : Actor(InActor), FramesTillReplicate(InFramesTillReplicate), EnableFastPath(InEnableFastPath), GlobalInfo(InGlobal), ConnectionInfo(InConnection)
389 Пустое тело функции.
```

<a id="sym-721685"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::FDynamicSpatialFrequency_SortedItem::FDynamicSpatialFrequency_SortedItem

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 391 · function

```
UReplicationGraphNode_DynamicSpatialFrequency::FDynamicSpatialFrequency_SortedItem::FDynamicSpatialFrequency_SortedItem(AActor * InActor,int32 InDistance,FGlobalActorReplicationInfo * InGlobal)
```

AST · строки 391–392

```
392 Инициализирует — : Actor(InActor), FramesTillReplicate(InDistance), GlobalInfo(InGlobal)
392 Пустое тело функции.
```

<a id="sym-721686"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::FDynamicSpatialFrequency_SortedItem::operator <

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 394 · function

```
bool UReplicationGraphNode_DynamicSpatialFrequency::FDynamicSpatialFrequency_SortedItem::operator <(const FDynamicSpatialFrequency_SortedItem & Other) const
```

Результат определяет оператор < для левого операнда FramesTillReplicate и правого операнда Other.FramesTillReplicate.

AST · строки 394–394

```
394 Возвращает FramesTillReplicate < Other.FramesTillReplicate
```

<a id="sym-721687"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::GatherActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 414 · prototype

```
UE_API void UReplicationGraphNode_DynamicSpatialFrequency::GatherActors(const FActorRepListRefView & RepList,FGlobalActorReplicationInfoMap & GlobalMap,FPerConnectionActorInfoMap & ConnectionMap,const FConnectionGatherActorListParameters & Params,UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721388)

<a id="sym-721688"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::GatherActors_DistanceOnly

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 415 · prototype

```
UE_API void UReplicationGraphNode_DynamicSpatialFrequency::GatherActors_DistanceOnly(const FActorRepListRefView & RepList,FGlobalActorReplicationInfoMap & GlobalMap,FPerConnectionActorInfoMap & ConnectionMap,const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721389)

<a id="sym-721689"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 418 · prototype

```
UE_API void UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor(AActor * Actor,UReplicationGraph * RepGraph,UNetConnection * NetConnection,FGlobalActorReplicationInfo & GlobalInfo,FPerConnectionActorInfoMap & ConnectionMap,FSettings & MySettings,const FNetViewerArray & Viewers,const uint32 FrameNum,int32 ExistingItemIndex)
```

[Разбор связанной реализации](symbols-0722.md#sym-721383)

<a id="sym-721690"></a>

## UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 420 · prototype

```
UE_API void UReplicationGraphNode_DynamicSpatialFrequency::CalcFrequencyForActor(AActor * Actor,UReplicationGraph * RepGraph,const UNetReplicationGraphConnection & RepGraphConnection,FGlobalActorReplicationInfo & GlobalInfo,FPerConnectionActorInfoMap & ConnectionMap,FSettings & MySettings,const FNetViewerArray & Viewers,const uint32 FrameNum,int32 ExistingItemIndex)
```

[Разбор связанной реализации](symbols-0722.md#sym-721384)

<a id="sym-721691"></a>

## UReplicationGraphNode_ConnectionDormancyNode::SetNumFramesUntilObsolete

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 440 · prototype

```
UE_API void UReplicationGraphNode_ConnectionDormancyNode::SetNumFramesUntilObsolete(uint32 NumFrames)
```

[Разбор связанной реализации](symbols-0722.md#sym-721390)

Комментарий исходника

```
This setting determines the number of frames from the last Gather call when we consider a node obsolete.
The default value of 0 disables this condition.
Enable this to reduce the memory footprint of the RepGraph and optimize the exponential cost of dormancy events (the more each connection moves around the grid cell the more each dormancy events is listened to).
Inversely if clients go back and forth across the same cell multiple times the cost of the first Gather of newly created cell is very high (it rechecks all dormant actors in the cell before removing them).
This means this optimization is ideal only if you know the clients can't go back to previously visited cells, or that they do so very infrequently.
```

<a id="sym-721692"></a>

## UReplicationGraphNode_ConnectionDormancyNode::InitConnectionNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 444 · function

```
void UReplicationGraphNode_ConnectionDormancyNode::InitConnectionNode(const FRepGraphConnectionKey & InConnectionOwner,uint32 CurrentFrame)
```

AST · строки 444–448

```
446 Записывает в ConnectionOwner значение InConnectionOwner
447 Записывает в LastGatheredFrame значение CurrentFrame
```

<a id="sym-721693"></a>

## UReplicationGraphNode_ConnectionDormancyNode::TearDown

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 450 · prototype

```
UE_API void UReplicationGraphNode_ConnectionDormancyNode::TearDown()
```

[Разбор связанной реализации](symbols-0722.md#sym-721391)

<a id="sym-721694"></a>

## UReplicationGraphNode_ConnectionDormancyNode::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 452 · prototype

```
UE_API void UReplicationGraphNode_ConnectionDormancyNode::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721392)

<a id="sym-721695"></a>

## UReplicationGraphNode_ConnectionDormancyNode::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 453 · prototype

```
UE_API bool UReplicationGraphNode_ConnectionDormancyNode::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo,bool WarnIfNotFound)
```

[Разбор связанной реализации](symbols-0722.md#sym-721397)

<a id="sym-721696"></a>

## UReplicationGraphNode_ConnectionDormancyNode::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 454 · prototype

```
UE_API bool UReplicationGraphNode_ConnectionDormancyNode::NotifyActorRenamed(const FRenamedReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound=true)
```

[Разбор связанной реализации](symbols-0722.md#sym-721398)

<a id="sym-721697"></a>

## UReplicationGraphNode_ConnectionDormancyNode::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 455 · prototype

```
UE_API void UReplicationGraphNode_ConnectionDormancyNode::NotifyResetAllNetworkActors()
```

[Разбор связанной реализации](symbols-0722.md#sym-721399)

<a id="sym-721698"></a>

## UReplicationGraphNode_ConnectionDormancyNode::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 456 · prototype

```
UE_API void UReplicationGraphNode_ConnectionDormancyNode::VerifyActorReferencesInternal()
```

[Разбор связанной реализации](symbols-0722.md#sym-721400)

<a id="sym-721699"></a>

## UReplicationGraphNode_ConnectionDormancyNode::NotifyActorDormancyFlush

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 458 · prototype

```
UE_API void UReplicationGraphNode_ConnectionDormancyNode::NotifyActorDormancyFlush(FActorRepListType Actor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721395)

<a id="sym-721700"></a>

## UReplicationGraphNode_ConnectionDormancyNode::OnClientVisibleLevelNameAdd

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 460 · prototype

```
UE_API void UReplicationGraphNode_ConnectionDormancyNode::OnClientVisibleLevelNameAdd(FName LevelName,UWorld * World)
```

[Разбор связанной реализации](symbols-0722.md#sym-721396)

<a id="sym-721701"></a>

## UReplicationGraphNode_ConnectionDormancyNode::IsNodeObsolete

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 462 · prototype

```
UE_API bool UReplicationGraphNode_ConnectionDormancyNode::IsNodeObsolete(uint32 CurrentFrame) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721401)

<a id="sym-721702"></a>

## UReplicationGraphNode_ConnectionDormancyNode::ConditionalGatherDormantActorsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 474 · prototype

```
UE_API void UReplicationGraphNode_ConnectionDormancyNode::ConditionalGatherDormantActorsForConnection(FActorRepListRefView & ConnectionRepList,const FConnectionGatherActorListParameters & Params,FActorRepListRefView * RemovedList)
```

[Разбор связанной реализации](symbols-0722.md#sym-721393)

<a id="sym-721703"></a>

## UReplicationGraphNode_DormancyNode::NotifyAddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 496 · function

```
void UReplicationGraphNode_DormancyNode::NotifyAddNetworkActor(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 496–496

```
496 Вызывает ensureMsgf(false, TEXT("UReplicationGraphNode_DormancyNode::NotifyAddNetworkActor not functional."))
```

<a id="sym-721704"></a>

## UReplicationGraphNode_DormancyNode::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 497 · function

```
bool UReplicationGraphNode_DormancyNode::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound=true)
```

AST · строки 497–497

```
497 Вызывает ensureMsgf(false, TEXT("UReplicationGraphNode_DormancyNode::NotifyRemoveNetworkActor not functional."))
497 Возвращает false
```

<a id="sym-721705"></a>

## UReplicationGraphNode_DormancyNode::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 498 · function

```
bool UReplicationGraphNode_DormancyNode::NotifyActorRenamed(const FRenamedReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound=true)
```

AST · строки 498–498

```
498 Вызывает ensureMsgf(false, TEXT("UReplicationGraphNode_DormancyNode::NotifyActorRenamed not functional."))
498 Возвращает false
```

<a id="sym-721706"></a>

## UReplicationGraphNode_DormancyNode::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 499 · prototype

```
UE_API void UReplicationGraphNode_DormancyNode::NotifyResetAllNetworkActors()
```

[Разбор связанной реализации](symbols-0722.md#sym-721403)

<a id="sym-721707"></a>

## UReplicationGraphNode_DormancyNode::AddDormantActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 501 · prototype

```
UE_API void UReplicationGraphNode_DormancyNode::AddDormantActor(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & GlobalInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721405)

<a id="sym-721708"></a>

## UReplicationGraphNode_DormancyNode::RemoveDormantActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 502 · prototype

```
UE_API void UReplicationGraphNode_DormancyNode::RemoveDormantActor(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721407)

<a id="sym-721709"></a>

## UReplicationGraphNode_DormancyNode::RenameDormantActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 503 · prototype

```
UE_API void UReplicationGraphNode_DormancyNode::RenameDormantActor(const FRenamedReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721409)

<a id="sym-721710"></a>

## UReplicationGraphNode_DormancyNode::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 505 · prototype

```
UE_API void UReplicationGraphNode_DormancyNode::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721412)

<a id="sym-721711"></a>

## UReplicationGraphNode_DormancyNode::OnActorDormancyFlush

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 507 · prototype

```
UE_API void UReplicationGraphNode_DormancyNode::OnActorDormancyFlush(FActorRepListType Actor,FGlobalActorReplicationInfo & GlobalInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721416)

<a id="sym-721712"></a>

## UReplicationGraphNode_DormancyNode::ConditionalGatherDormantDynamicActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 509 · prototype

```
UE_API void UReplicationGraphNode_DormancyNode::ConditionalGatherDormantDynamicActors(FActorRepListRefView & RepList,const FConnectionGatherActorListParameters & Params,FActorRepListRefView * RemovedList,bool bEnforceReplistUniqueness=false,FActorRepListRefView * RemoveFromList=nullptr)
```

[Разбор связанной реализации](symbols-0722.md#sym-721418)

<a id="sym-721713"></a>

## UReplicationGraphNode_DormancyNode::GetExistingConnectionNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 511 · prototype

```
UE_API UReplicationGraphNode_ConnectionDormancyNode * UReplicationGraphNode_DormancyNode::GetExistingConnectionNode(const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721413)

<a id="sym-721714"></a>

## UReplicationGraphNode_DormancyNode::GetConnectionNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 513 · prototype

```
UE_API UReplicationGraphNode_ConnectionDormancyNode * UReplicationGraphNode_DormancyNode::GetConnectionNode(const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721414)

<a id="sym-721715"></a>

## UReplicationGraphNode_DormancyNode::CreateConnectionNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 517 · prototype

```
UE_API UReplicationGraphNode_ConnectionDormancyNode * UReplicationGraphNode_DormancyNode::CreateConnectionNode(const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721415)

<a id="sym-721716"></a>

## UReplicationGraphNode_DormancyNode::CallFunctionOnValidConnectionNodes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 526 · prototype

```
UE_API void UReplicationGraphNode_DormancyNode::CallFunctionOnValidConnectionNodes(FConnectionDormancyNodeFunction Function)
```

[Разбор связанной реализации](symbols-0722.md#sym-721402)

Комментарий исходника

```
Iterates over all ConnectionDormancyNodes and calls the function on those still valid.
If the node is considered obsolete, the function will destroy or skip over the ConnectionDormancyNode
```

<a id="sym-721717"></a>

## UReplicationGraphNode_GridCell::NotifyAddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 541 · function

```
void UReplicationGraphNode_GridCell::NotifyAddNetworkActor(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 541–541

```
541 Вызывает ensureMsgf(false, TEXT("UReplicationGraphNode_Simple2DSpatializationLeaf::NotifyAddNetworkActor not functional."))
```

<a id="sym-721718"></a>

## UReplicationGraphNode_GridCell::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 542 · function

```
bool UReplicationGraphNode_GridCell::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound=true)
```

AST · строки 542–542

```
542 Вызывает ensureMsgf(false, TEXT("UReplicationGraphNode_Simple2DSpatializationLeaf::NotifyRemoveNetworkActor not functional."))
542 Возвращает false
```

<a id="sym-721719"></a>

## UReplicationGraphNode_GridCell::LogNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 543 · prototype

```
UE_API void UReplicationGraphNode_GridCell::LogNode(FReplicationGraphDebugInfo & DebugInfo,const FString & NodeName) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721532)

<a id="sym-721720"></a>

## UReplicationGraphNode_GridCell::GetAllActorsInNode_Debugging

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 544 · prototype

```
UE_API void UReplicationGraphNode_GridCell::GetAllActorsInNode_Debugging(TArray<FActorRepListType> & OutArray) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721430)

<a id="sym-721721"></a>

## UReplicationGraphNode_GridCell::AddStaticActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 546 · prototype

```
UE_API void UReplicationGraphNode_GridCell::AddStaticActor(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & GlobalRepInfo,bool bParentNodeHandlesDormancyChange)
```

[Разбор связанной реализации](symbols-0722.md#sym-721420)

<a id="sym-721722"></a>

## UReplicationGraphNode_GridCell::AddDynamicActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 547 · prototype

```
UE_API void UReplicationGraphNode_GridCell::AddDynamicActor(const FNewReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721421)

<a id="sym-721723"></a>

## UReplicationGraphNode_GridCell::RemoveStaticActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 549 · prototype

```
UE_API void UReplicationGraphNode_GridCell::RemoveStaticActor(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo,bool bWasAddedAsDormantActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721422)

<a id="sym-721724"></a>

## UReplicationGraphNode_GridCell::RemoveDynamicActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 550 · prototype

```
UE_API void UReplicationGraphNode_GridCell::RemoveDynamicActor(const FNewReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721423)

<a id="sym-721725"></a>

## UReplicationGraphNode_GridCell::RenameStaticActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 552 · prototype

```
UE_API void UReplicationGraphNode_GridCell::RenameStaticActor(const FRenamedReplicatedActorInfo & ActorInfo,bool bWasAddedAsDormantActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721424)

<a id="sym-721726"></a>

## UReplicationGraphNode_GridCell::RenameDynamicActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 553 · prototype

```
UE_API void UReplicationGraphNode_GridCell::RenameDynamicActor(const FRenamedReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721425)

<a id="sym-721727"></a>

## UReplicationGraphNode_GridCell::GetDormancyNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 558 · prototype

```
UE_API UReplicationGraphNode_DormancyNode * UReplicationGraphNode_GridCell::GetDormancyNode(bool bInCreateIfMissing=true)
```

[Разбор связанной реализации](symbols-0722.md#sym-721429)

<a id="sym-721728"></a>

## UReplicationGraphNode_GridCell::GetDynamicNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 568 · prototype

```
UE_API UReplicationGraphNode * UReplicationGraphNode_GridCell::GetDynamicNode()
```

[Разбор связанной реализации](symbols-0722.md#sym-721428)

<a id="sym-721729"></a>

## UReplicationGraphNode_GridCell::OnActorDormancyFlush

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 570 · prototype

```
UE_API void UReplicationGraphNode_GridCell::OnActorDormancyFlush(FActorRepListType Actor,FGlobalActorReplicationInfo & GlobalInfo,UReplicationGraphNode_DormancyNode * DormancyNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-721730"></a>

## UReplicationGraphNode_GridCell::ConditionalCopyDormantActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 572 · prototype

```
UE_API void UReplicationGraphNode_GridCell::ConditionalCopyDormantActors(FActorRepListRefView & FromList,UReplicationGraphNode_DormancyNode * ToNode)
```

[Разбор связанной реализации](symbols-0722.md#sym-721426)

<a id="sym-721731"></a>

## UReplicationGraphNode_GridCell::OnStaticActorNetDormancyChange

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 573 · prototype

```
UE_API void UReplicationGraphNode_GridCell::OnStaticActorNetDormancyChange(FActorRepListType Actor,FGlobalActorReplicationInfo & GlobalInfo,ENetDormancy NewVlue,ENetDormancy OldValue)
```

[Разбор связанной реализации](symbols-0722.md#sym-721427)

<a id="sym-721732"></a>

## UReplicationGraphNode_GridSpatialization2D::UReplicationGraphNode_GridSpatialization2D

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 585 · prototype

```
UE_API UReplicationGraphNode_GridSpatialization2D::UReplicationGraphNode_GridSpatialization2D()
```

[Разбор связанной реализации](symbols-0722.md#sym-721431)

<a id="sym-721733"></a>

## UReplicationGraphNode_GridSpatialization2D::Serialize

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 587 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0722.md#sym-721432)

<a id="sym-721734"></a>

## UReplicationGraphNode_GridSpatialization2D::NotifyAddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 589 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::NotifyAddNetworkActor(const FNewReplicatedActorInfo & Actor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721433)

<a id="sym-721735"></a>

## UReplicationGraphNode_GridSpatialization2D::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 590 · prototype

```
UE_API bool UReplicationGraphNode_GridSpatialization2D::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound=true)
```

[Разбор связанной реализации](symbols-0722.md#sym-721434)

<a id="sym-721736"></a>

## UReplicationGraphNode_GridSpatialization2D::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 591 · prototype

```
UE_API bool UReplicationGraphNode_GridSpatialization2D::NotifyActorRenamed(const FRenamedReplicatedActorInfo & Actor,bool bWarnIfNotFound=true)
```

[Разбор связанной реализации](symbols-0722.md#sym-721435)

<a id="sym-721737"></a>

## UReplicationGraphNode_GridSpatialization2D::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 592 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::NotifyResetAllNetworkActors()
```

[Разбор связанной реализации](symbols-0722.md#sym-721448)

<a id="sym-721738"></a>

## UReplicationGraphNode_GridSpatialization2D::PrepareForReplication

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 593 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::PrepareForReplication()
```

[Разбор связанной реализации](symbols-0722.md#sym-721456)

<a id="sym-721739"></a>

## UReplicationGraphNode_GridSpatialization2D::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 594 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721458)

<a id="sym-721740"></a>

## UReplicationGraphNode_GridSpatialization2D::LogNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 595 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::LogNode(FReplicationGraphDebugInfo & DebugInfo,const FString & NodeName) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721530)

<a id="sym-721741"></a>

## UReplicationGraphNode_GridSpatialization2D::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 596 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::VerifyActorReferencesInternal()
```

[Разбор связанной реализации](symbols-0722.md#sym-721531)

<a id="sym-721742"></a>

## UReplicationGraphNode_GridSpatialization2D::AddActor_Static

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 598 · function

```
void UReplicationGraphNode_GridSpatialization2D::AddActor_Static(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo)
```

Передаёт управление AddActorInternal_Static с аргументами ActorInfo, ActorRepInfo, false. Сам вызов записан как отдельная инструкция.

AST · строки 598–598

```
598 Вызывает AddActorInternal_Static(ActorInfo, ActorRepInfo, false)
```

<a id="sym-721743"></a>

## UReplicationGraphNode_GridSpatialization2D::AddActor_Dynamic

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 599 · function

```
void UReplicationGraphNode_GridSpatialization2D::AddActor_Dynamic(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo)
```

Передаёт управление AddActorInternal_Dynamic с аргументами ActorInfo. Сам вызов записан как отдельная инструкция.

AST · строки 599–599

```
599 Вызывает AddActorInternal_Dynamic(ActorInfo)
```

<a id="sym-721744"></a>

## UReplicationGraphNode_GridSpatialization2D::AddActor_Dormancy

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 600 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::AddActor_Dormancy(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721436)

<a id="sym-721745"></a>

## UReplicationGraphNode_GridSpatialization2D::RemoveActor_Static

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 602 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::RemoveActor_Static(const FNewReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721437)

<a id="sym-721746"></a>

## UReplicationGraphNode_GridSpatialization2D::RemoveActor_Dynamic

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 603 · function

```
void UReplicationGraphNode_GridSpatialization2D::RemoveActor_Dynamic(const FNewReplicatedActorInfo & ActorInfo)
```

Передаёт управление RemoveActorInternal_Dynamic с аргументами ActorInfo. Сам вызов записан как отдельная инструкция.

AST · строки 603–603

```
603 Вызывает RemoveActorInternal_Dynamic(ActorInfo)
```

<a id="sym-721747"></a>

## UReplicationGraphNode_GridSpatialization2D::RemoveActor_Dormancy

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 604 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::RemoveActor_Dormancy(const FNewReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721438)

<a id="sym-721748"></a>

## UReplicationGraphNode_GridSpatialization2D::RenameActor_Static

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 606 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::RenameActor_Static(const FRenamedReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721445)

<a id="sym-721749"></a>

## UReplicationGraphNode_GridSpatialization2D::RenameActor_Dynamic

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 607 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::RenameActor_Dynamic(const FRenamedReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721446)

<a id="sym-721750"></a>

## UReplicationGraphNode_GridSpatialization2D::RenameActor_Dormancy

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 608 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::RenameActor_Dormancy(const FRenamedReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721439)

<a id="sym-721751"></a>

## UReplicationGraphNode_GridSpatialization2D::NotifyActorCullDistChange

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 611 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::NotifyActorCullDistChange(AActor * Actor,FGlobalActorReplicationInfo & GlobalInfo,float OldDist)
```

[Разбор связанной реализации](symbols-0722.md#sym-721459)

Комментарий исходника

```
Called if cull distance changes. Note the caller must update Global/Connection actor rep infos. This just changes cached state within this node
```

<a id="sym-721752"></a>

## UReplicationGraphNode_GridSpatialization2D::SetBiasAndGridBounds

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 621 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::SetBiasAndGridBounds(const FBox & GridBox)
```

[Разбор связанной реализации](symbols-0722.md#sym-721451)

Комментарий исходника

```
When the GridBounds is set we limit the creation of cells to be exclusively inside the passed region.
Viewers who gather nodes outside this region will be clamped to the closest cell inside the box.
Actors whose location is outside the box will be clamped to the closest cell inside the box.
```

<a id="sym-721753"></a>

## UReplicationGraphNode_GridSpatialization2D::ForceRebuild

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 626 · function

```
void UReplicationGraphNode_GridSpatialization2D::ForceRebuild()
```

Выполняет присваивание bNeedsRebuild из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 626–626

```
626 Записывает в bNeedsRebuild значение true
```

<a id="sym-721754"></a>

## UReplicationGraphNode_GridSpatialization2D::AddToClassRebuildDenyList

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 629 · function

```
void UReplicationGraphNode_GridSpatialization2D::AddToClassRebuildDenyList(UClass * Class)
```

Передаёт управление ClassRebuildDenyList.Set с аргументами Class, true. Сам вызов записан как отдельная инструкция.

AST · строки 629–629

```
629 Вызывает ClassRebuildDenyList.Set(Class, true)
```

<a id="sym-721755"></a>

## UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Dynamic

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 645 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Dynamic(const FNewReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721440)

Комментарий исходника

```
For adding new actor to the graph
```

<a id="sym-721756"></a>

## UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Static

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 646 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Static(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo,bool IsDormancyDriven)
```

[Разбор связанной реализации](symbols-0722.md#sym-721441)

<a id="sym-721757"></a>

## UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Static_Implementation

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 647 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::AddActorInternal_Static_Implementation(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo,bool IsDormancyDriven)
```

[Разбор связанной реализации](symbols-0722.md#sym-721442)

<a id="sym-721758"></a>

## UReplicationGraphNode_GridSpatialization2D::RemoveActorInternal_Dynamic

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 649 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::RemoveActorInternal_Dynamic(const FNewReplicatedActorInfo & Actor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721443)

<a id="sym-721759"></a>

## UReplicationGraphNode_GridSpatialization2D::RemoveActorInternal_Static

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 650 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::RemoveActorInternal_Static(const FNewReplicatedActorInfo & Actor,FGlobalActorReplicationInfo & ActorRepInfo,bool WasAddedAsDormantActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721444)

<a id="sym-721760"></a>

## UReplicationGraphNode_GridSpatialization2D::WillActorLocationGrowSpatialBounds

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 654 · prototype

```
UE_API bool UReplicationGraphNode_GridSpatialization2D::WillActorLocationGrowSpatialBounds(const FVector & Location) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721454)

<a id="sym-721761"></a>

## UReplicationGraphNode_GridSpatialization2D::HandleActorOutOfSpatialBounds

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 657 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::HandleActorOutOfSpatialBounds(AActor * Actor,const FVector & Location3D,const bool bStaticActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721455)

Комментарий исходника

```
Called when an actor is out of spatial bounds
```

<a id="sym-721762"></a>

## UReplicationGraphNode_GridSpatialization2D::FActorCellInfo::IsValid

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 667 · function

```
bool UReplicationGraphNode_GridSpatialization2D::FActorCellInfo::IsValid() const
```

Результат определяет оператор != для левого операнда StartX и правого операнда -1.

AST · строки 667–667

```
667 Возвращает StartX != -1
```

<a id="sym-721763"></a>

## UReplicationGraphNode_GridSpatialization2D::FActorCellInfo::Reset

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 668 · function

```
void UReplicationGraphNode_GridSpatialization2D::FActorCellInfo::Reset()
```

Выполняет присваивание StartX из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 668–668

```
668 Записывает в StartX значение -1
```

<a id="sym-721764"></a>

## UReplicationGraphNode_GridSpatialization2D::FCachedDynamicActorInfo::FCachedDynamicActorInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 677 · function

```
UReplicationGraphNode_GridSpatialization2D::FCachedDynamicActorInfo::FCachedDynamicActorInfo(const FNewReplicatedActorInfo & InInfo)
```

AST · строки 677–677

```
677 Инициализирует — : ActorInfo(InInfo)
677 Пустое тело функции.
```

<a id="sym-721765"></a>

## UReplicationGraphNode_GridSpatialization2D::FCachedStaticActorInfo::FCachedStaticActorInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 687 · function

```
UReplicationGraphNode_GridSpatialization2D::FCachedStaticActorInfo::FCachedStaticActorInfo(const FNewReplicatedActorInfo & InInfo,bool bInDormDriven)
```

AST · строки 687–687

```
687 Инициализирует — : ActorInfo(InInfo), bDormancyDriven(bInDormDriven)
687 Пустое тело функции.
```

<a id="sym-721766"></a>

## UReplicationGraphNode_GridSpatialization2D::FPendingStaticActors::FPendingStaticActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 697 · function

```
UReplicationGraphNode_GridSpatialization2D::FPendingStaticActors::FPendingStaticActors(const FActorRepListType & InActor,const bool InDormancyDriven)
```

AST · строки 697–697

```
697 Инициализирует — : Actor(InActor), DormancyDriven(InDormancyDriven)
697 Пустое тело функции.
```

<a id="sym-721767"></a>

## UReplicationGraphNode_GridSpatialization2D::FPendingStaticActors::operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 698 · function

```
bool UReplicationGraphNode_GridSpatialization2D::FPendingStaticActors::operator ==(const FActorRepListType & InActor) const
```

Результат определяет оператор == для левого операнда InActor и правого операнда Actor.

AST · строки 698–698

```
698 Возвращает InActor == Actor
```

<a id="sym-721768"></a>

## UReplicationGraphNode_GridSpatialization2D::OnNetDormancyChange

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 704 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::OnNetDormancyChange(FActorRepListType Actor,FGlobalActorReplicationInfo & GlobalInfo,ENetDormancy NewVlue,ENetDormancy OldValue)
```

[Разбор связанной реализации](symbols-0722.md#sym-721447)

<a id="sym-721769"></a>

## UReplicationGraphNode_GridSpatialization2D::PutStaticActorIntoCell

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 706 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::PutStaticActorIntoCell(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & ActorRepInfo,bool bDormancyDriven)
```

[Разбор связанной реализации](symbols-0722.md#sym-721449)

<a id="sym-721770"></a>

## UReplicationGraphNode_GridSpatialization2D::GetCellNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 708 · function

```
UReplicationGraphNode_GridCell * UReplicationGraphNode_GridSpatialization2D::GetCellNode(UReplicationGraphNode_GridCell * & NodePtr)
```

AST · строки 708–723

```
710 Если (NodePtr == nullptr)
712   Если (CreateCellNodeOverride)
714     Записывает в NodePtr значение CreateCellNodeOverride(this)
716   Иначе
718     Записывает в NodePtr значение CreateChildNode<UReplicationGraphNode_GridCell>()
722 Возвращает NodePtr
```

<a id="sym-721771"></a>

## UReplicationGraphNode_GridSpatialization2D::GetGridX

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 727 · function

```
TArray<UReplicationGraphNode_GridCell * > & UReplicationGraphNode_GridSpatialization2D::GetGridX(int32 X)
```

Границы Ctags · строки 727–734

```
729 Если (Grid.Num() <= X)
731   Вызывает Grid.SetNum(X+1)
733 Возвращает Grid[X]
```

<a id="sym-721772"></a>

## UReplicationGraphNode_GridSpatialization2D::GetCell

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 736 · function

```
UReplicationGraphNode_GridCell * & UReplicationGraphNode_GridSpatialization2D::GetCell(TArray<UReplicationGraphNode_GridCell * > & GridX,int32 Y)
```

Границы Ctags · строки 736–743

```
738 Если (GridX.Num() <= Y)
740   Вызывает GridX.SetNum(Y+1)
742 Возвращает GridX[Y]
```

<a id="sym-721773"></a>

## UReplicationGraphNode_GridSpatialization2D::GetCell

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 745 · function

```
UReplicationGraphNode_GridCell * & UReplicationGraphNode_GridSpatialization2D::GetCell(int32 X,int32 Y)
```

Границы Ctags · строки 745–749

```
747 Объявляет — TArray<UReplicationGraphNode_GridCell*>& GridX = GetGridX(X);
748 Возвращает GetCell(GridX, Y)
```

<a id="sym-721774"></a>

## UReplicationGraphNode_GridSpatialization2D::GetGridNodesForActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 753 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::GetGridNodesForActor(FActorRepListType Actor,const FGlobalActorReplicationInfo & ActorRepInfo,TArray<UReplicationGraphNode_GridCell * > & OutNodes)
```

[Разбор связанной реализации](symbols-0722.md#sym-721450)

<a id="sym-721775"></a>

## UReplicationGraphNode_GridSpatialization2D::GetGridNodesForActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 754 · prototype

```
UE_API void UReplicationGraphNode_GridSpatialization2D::GetGridNodesForActor(FActorRepListType Actor,const UReplicationGraphNode_GridSpatialization2D::FActorCellInfo & CellInfo,TArray<UReplicationGraphNode_GridCell * > & OutNodes)
```

[Разбор связанной реализации](symbols-0722.md#sym-721453)

<a id="sym-721776"></a>

## UReplicationGraphNode_GridSpatialization2D::GetCellInfoForActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 756 · prototype

```
UE_API FActorCellInfo UReplicationGraphNode_GridSpatialization2D::GetCellInfoForActor(FActorRepListType Actor,const FVector & Location3D,float CullDistance)
```

[Разбор связанной реализации](symbols-0722.md#sym-721452)

<a id="sym-721777"></a>

## UReplicationGraphNode_AlwaysRelevant::UReplicationGraphNode_AlwaysRelevant

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 777 · prototype

```
UE_API UReplicationGraphNode_AlwaysRelevant::UReplicationGraphNode_AlwaysRelevant()
```

[Разбор связанной реализации](symbols-0722.md#sym-721460)

<a id="sym-721778"></a>

## UReplicationGraphNode_AlwaysRelevant::NotifyAddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 779 · function

```
void UReplicationGraphNode_AlwaysRelevant::NotifyAddNetworkActor(const FNewReplicatedActorInfo & Actor)
```

AST · строки 779–779

```
779 Пустое тело функции.
```

<a id="sym-721779"></a>

## UReplicationGraphNode_AlwaysRelevant::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 780 · function

```
bool UReplicationGraphNode_AlwaysRelevant::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 780–780

```
780 Возвращает false
```

<a id="sym-721780"></a>

## UReplicationGraphNode_AlwaysRelevant::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 781 · function

```
bool UReplicationGraphNode_AlwaysRelevant::NotifyActorRenamed(const FRenamedReplicatedActorInfo & Actor,bool bWarnIfNotFound=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 781–781

```
781 Возвращает false
```

<a id="sym-721781"></a>

## UReplicationGraphNode_AlwaysRelevant::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 782 · function

```
void UReplicationGraphNode_AlwaysRelevant::NotifyResetAllNetworkActors()
```

AST · строки 782–782

```
782 Пустое тело функции.
```

<a id="sym-721782"></a>

## UReplicationGraphNode_AlwaysRelevant::PrepareForReplication

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 783 · prototype

```
UE_API void UReplicationGraphNode_AlwaysRelevant::PrepareForReplication()
```

[Разбор связанной реализации](symbols-0722.md#sym-721461)

<a id="sym-721783"></a>

## UReplicationGraphNode_AlwaysRelevant::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 784 · prototype

```
UE_API void UReplicationGraphNode_AlwaysRelevant::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721463)

<a id="sym-721784"></a>

## UReplicationGraphNode_AlwaysRelevant::AddAlwaysRelevantClass

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 786 · prototype

```
UE_API void UReplicationGraphNode_AlwaysRelevant::AddAlwaysRelevantClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0722.md#sym-721462)

<a id="sym-721785"></a>

## FAlwaysRelevantActorInfo::operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 813 · function

```
bool FAlwaysRelevantActorInfo::operator ==(UNetConnection * Other) const
```

Результат определяет оператор == для левого операнда Connection и правого операнда Other.

AST · строки 813–816

```
815 Возвращает Connection == Other
```

<a id="sym-721786"></a>

## UReplicationGraphNode_AlwaysRelevant_ForConnection::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 833 · prototype

```
UE_API void UReplicationGraphNode_AlwaysRelevant_ForConnection::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721469)

<a id="sym-721787"></a>

## UReplicationGraphNode_AlwaysRelevant_ForConnection::TearDown

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 835 · prototype

```
UE_API void UReplicationGraphNode_AlwaysRelevant_ForConnection::TearDown()
```

[Разбор связанной реализации](symbols-0722.md#sym-721470)

<a id="sym-721788"></a>

## UReplicationGraphNode_AlwaysRelevant_ForConnection::CleanupCachedRelevantActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 848 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UReplicationGraphNode_AlwaysRelevant_ForConnection::CleanupCachedRelevantActors(TMap<TObjectKey<KeyType>,ValueType> & ActorMap)
```

AST · строки 848–857

```
850 Цикл — for (auto MapIt = ActorMap.CreateIterator(); MapIt; ++MapIt)
852   Если (MapIt.Key().ResolveObjectPtr() == nullptr)
854     Вызывает MapIt.RemoveCurrent()
```

<a id="sym-721789"></a>

## UReplicationGraphNode_AlwaysRelevant_ForConnection::OnCollectActorRepListStats

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 860 · prototype

```
UE_API void UReplicationGraphNode_AlwaysRelevant_ForConnection::OnCollectActorRepListStats(struct FActorRepListStatCollector & StatsCollector) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721471)

<a id="sym-721790"></a>

## UReplicationGraphNode_AlwaysRelevant_ForConnection::AddCachedRelevantActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 862 · prototype

```
UE_API void UReplicationGraphNode_AlwaysRelevant_ForConnection::AddCachedRelevantActor(const FConnectionGatherActorListParameters & Params,AActor * NewActor,TWeakObjectPtr<AActor> & LastActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721467)

<a id="sym-721791"></a>

## UReplicationGraphNode_AlwaysRelevant_ForConnection::UpdateCachedRelevantActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 863 · prototype

```
UE_API void UReplicationGraphNode_AlwaysRelevant_ForConnection::UpdateCachedRelevantActor(const FConnectionGatherActorListParameters & Params,AActor * NewActor,TWeakObjectPtr<AActor> & LastActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721468)

<a id="sym-721792"></a>

## FTearOffActorInfo::FTearOffActorInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 875 · function

```
FTearOffActorInfo::FTearOffActorInfo()
```

AST · строки 875–875

```
875 Инициализирует — : TearOffFrameNum(0), Actor(nullptr), bHasReppedOnce(false)
875 Пустое тело функции.
```

<a id="sym-721793"></a>

## FTearOffActorInfo::FTearOffActorInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 876 · function

```
FTearOffActorInfo::FTearOffActorInfo(AActor * InActor,uint32 InTearOffFrameNum)
```

AST · строки 876–876

```
876 Инициализирует — : TearOffFrameNum(InTearOffFrameNum), Actor(InActor), bHasReppedOnce(false)
876 Пустое тело функции.
```

<a id="sym-721794"></a>

## UReplicationGraphNode_TearOff_ForConnection::Serialize

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 893 · prototype

```
UE_API void UReplicationGraphNode_TearOff_ForConnection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0722.md#sym-721464)

<a id="sym-721795"></a>

## UReplicationGraphNode_TearOff_ForConnection::NotifyAddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 895 · function

```
void UReplicationGraphNode_TearOff_ForConnection::NotifyAddNetworkActor(const FNewReplicatedActorInfo & ActorInfo)
```

AST · строки 895–895

```
895 Пустое тело функции.
```

<a id="sym-721796"></a>

## UReplicationGraphNode_TearOff_ForConnection::NotifyRemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 896 · function

```
bool UReplicationGraphNode_TearOff_ForConnection::NotifyRemoveNetworkActor(const FNewReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 896–896

```
896 Возвращает false
```

<a id="sym-721797"></a>

## UReplicationGraphNode_TearOff_ForConnection::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 897 · function

```
bool UReplicationGraphNode_TearOff_ForConnection::NotifyActorRenamed(const FRenamedReplicatedActorInfo & Actor,bool bWarnIfNotFound=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 897–897

```
897 Возвращает false
```

<a id="sym-721798"></a>

## UReplicationGraphNode_TearOff_ForConnection::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 898 · function

```
void UReplicationGraphNode_TearOff_ForConnection::NotifyResetAllNetworkActors()
```

Передаёт управление TearOffActors.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 898–898

```
898 Вызывает TearOffActors.Reset()
```

<a id="sym-721799"></a>

## UReplicationGraphNode_TearOff_ForConnection::GatherActorListsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 899 · prototype

```
UE_API void UReplicationGraphNode_TearOff_ForConnection::GatherActorListsForConnection(const FConnectionGatherActorListParameters & Params)
```

[Разбор связанной реализации](symbols-0722.md#sym-721465)

<a id="sym-721800"></a>

## UReplicationGraphNode_TearOff_ForConnection::LogNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 900 · prototype

```
UE_API void UReplicationGraphNode_TearOff_ForConnection::LogNode(FReplicationGraphDebugInfo & DebugInfo,const FString & NodeName) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721533)

<a id="sym-721801"></a>

## UReplicationGraphNode_TearOff_ForConnection::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 901 · prototype

```
UE_API void UReplicationGraphNode_TearOff_ForConnection::VerifyActorReferencesInternal()
```

[Разбор связанной реализации](symbols-0722.md#sym-721534)

<a id="sym-721802"></a>

## UReplicationGraphNode_TearOff_ForConnection::NotifyTearOffActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 903 · prototype

```
UE_API void UReplicationGraphNode_TearOff_ForConnection::NotifyTearOffActor(AActor * Actor,uint32 FrameNum)
```

[Разбор связанной реализации](symbols-0722.md#sym-721466)

<a id="sym-721803"></a>

## UReplicationGraphNode_TearOff_ForConnection::OnCollectActorRepListStats

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 913 · prototype

```
UE_API void UReplicationGraphNode_TearOff_ForConnection::OnCollectActorRepListStats(struct FActorRepListStatCollector & StatsCollector) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721535)

<a id="sym-721804"></a>

## UReplicationGraph::UReplicationGraph

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 926 · prototype

```
UE_API UReplicationGraph::UReplicationGraph()
```

[Разбор связанной реализации](symbols-0722.md#sym-721234)

<a id="sym-721805"></a>

## UReplicationGraph::BeginDestroy

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 928 · prototype

```
UE_API void UReplicationGraph::BeginDestroy()
```

[Разбор связанной реализации](symbols-0722.md#sym-721237)

<a id="sym-721806"></a>

## UReplicationGraph::Serialize

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 949 · prototype

```
UE_API void UReplicationGraph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0722.md#sym-721239)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-721807"></a>

## UReplicationGraph::SetRepDriverWorld

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 955 · prototype

```
UE_API void UReplicationGraph::SetRepDriverWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0722.md#sym-721256)

Комментарий исходника

```
~ Begin UReplicationDriver Interface
```

<a id="sym-721808"></a>

## UReplicationGraph::InitForNetDriver

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 956 · prototype

```
UE_API void UReplicationGraph::InitForNetDriver(UNetDriver * InNetDriver)
```

[Разбор связанной реализации](symbols-0722.md#sym-721240)

<a id="sym-721809"></a>

## UReplicationGraph::InitializeActorsInWorld

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 957 · prototype

```
UE_API void UReplicationGraph::InitializeActorsInWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0722.md#sym-721257)

<a id="sym-721810"></a>

## UReplicationGraph::ResetGameWorldState

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 958 · function

```
void UReplicationGraph::ResetGameWorldState()
```

AST · строки 958–958

```
958 Пустое тело функции.
```

<a id="sym-721811"></a>

## UReplicationGraph::TearDown

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 959 · prototype

```
UE_API void UReplicationGraph::TearDown()
```

[Разбор связанной реализации](symbols-0722.md#sym-721241)

<a id="sym-721812"></a>

## UReplicationGraph::AddClientConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 962 · prototype

```
UE_API void UReplicationGraph::AddClientConnection(UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721252)

Комментарий исходника

```
Called by the NetDriver when the client connection is ready/added to the NetDriver's client connection list
```

<a id="sym-721813"></a>

## UReplicationGraph::RemoveClientConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 963 · prototype

```
UE_API void UReplicationGraph::RemoveClientConnection(UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721255)

<a id="sym-721814"></a>

## UReplicationGraph::AddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 964 · prototype

```
UE_API void UReplicationGraph::AddNetworkActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721260)

<a id="sym-721815"></a>

## UReplicationGraph::RemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 965 · prototype

```
UE_API void UReplicationGraph::RemoveNetworkActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721263)

<a id="sym-721816"></a>

## UReplicationGraph::ForceNetUpdate

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 966 · prototype

```
UE_API void UReplicationGraph::ForceNetUpdate(AActor * Actor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721266)

<a id="sym-721817"></a>

## UReplicationGraph::FlushNetDormancy

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 967 · prototype

```
UE_API void UReplicationGraph::FlushNetDormancy(AActor * Actor,bool bWasDormInitial)
```

[Разбор связанной реализации](symbols-0722.md#sym-721267)

<a id="sym-721818"></a>

## UReplicationGraph::NotifyActorTearOff

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 968 · prototype

```
UE_API void UReplicationGraph::NotifyActorTearOff(AActor * Actor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721268)

<a id="sym-721819"></a>

## UReplicationGraph::NotifyActorFullyDormantForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 969 · prototype

```
UE_API void UReplicationGraph::NotifyActorFullyDormantForConnection(AActor * Actor,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721269)

<a id="sym-721820"></a>

## UReplicationGraph::NotifyActorDormancyChange

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 970 · prototype

```
UE_API void UReplicationGraph::NotifyActorDormancyChange(AActor * Actor,ENetDormancy OldDormancyState)
```

[Разбор связанной реализации](symbols-0722.md#sym-721270)

<a id="sym-721821"></a>

## UReplicationGraph::NotifyDestructionInfoCreated

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 971 · function

```
void UReplicationGraph::NotifyDestructionInfoCreated(AActor * Actor,FActorDestructionInfo & DestructionInfo)
```

AST · строки 971–971

```
971 Пустое тело функции.
```

<a id="sym-721822"></a>

## UReplicationGraph::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 972 · prototype

```
UE_API void UReplicationGraph::NotifyActorRenamed(AActor * Actor,UObject * PreviousOuter,FName PreviousName)
```

[Разбор связанной реализации](symbols-0722.md#sym-721271)

<a id="sym-721823"></a>

## UReplicationGraph::SetRoleSwapOnReplicate

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 973 · prototype

```
UE_API void UReplicationGraph::SetRoleSwapOnReplicate(AActor * Actor,bool bSwapRoles)
```

[Разбор связанной реализации](symbols-0722.md#sym-721261)

<a id="sym-721824"></a>

## UReplicationGraph::ProcessRemoteFunction

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 974 · prototype

```
UE_API bool UReplicationGraph::ProcessRemoteFunction(class AActor * Actor,UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack,class UObject * SubObject)
```

[Разбор связанной реализации](symbols-0722.md#sym-721286)

<a id="sym-721825"></a>

## UReplicationGraph::ServerReplicateActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 975 · prototype

```
UE_API int32 UReplicationGraph::ServerReplicateActors(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0722.md#sym-721274)

<a id="sym-721826"></a>

## UReplicationGraph::PostTickDispatch

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 976 · prototype

```
UE_API void UReplicationGraph::PostTickDispatch()
```

[Разбор связанной реализации](symbols-0722.md#sym-721287)

<a id="sym-721827"></a>

## UReplicationGraph::RouteAddNetworkActorToNodes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 979 · prototype

```
UE_API void UReplicationGraph::RouteAddNetworkActorToNodes(const FNewReplicatedActorInfo & ActorInfo,FGlobalActorReplicationInfo & GlobalInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721262)

<a id="sym-721828"></a>

## UReplicationGraph::RouteRemoveNetworkActorToNodes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 981 · prototype

```
UE_API void UReplicationGraph::RouteRemoveNetworkActorToNodes(const FNewReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721264)

<a id="sym-721829"></a>

## UReplicationGraph::IsConnectionReady

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 983 · prototype

```
UE_API bool UReplicationGraph::IsConnectionReady(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721288)

<a id="sym-721830"></a>

## UReplicationGraph::SetActorDiscoveryBudget

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 985 · prototype

```
UE_API void UReplicationGraph::SetActorDiscoveryBudget(int32 ActorDiscoveryBudgetInKBytesPerSec)
```

[Разбор связанной реализации](symbols-0722.md#sym-721289)

<a id="sym-721831"></a>

## UReplicationGraph::SetAllCullDistanceSettingsForActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 988 · prototype

```
UE_API void UReplicationGraph::SetAllCullDistanceSettingsForActor(const FActorRepListType & Actor,float CullDistanceSquared)
```

[Разбор связанной реализации](symbols-0722.md#sym-721290)

Комментарий исходника

```
Sets the global and connection-specific cull distance setting of this actor
```

<a id="sym-721832"></a>

## UReplicationGraph::PrintGraphDebugInfo_OnInvalidActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 991 · function

```
void UReplicationGraph::PrintGraphDebugInfo_OnInvalidActor()
```

AST · строки 991–991

```
991 Пустое тело функции.
```

<a id="sym-721833"></a>

## UReplicationGraph::CreateNewNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 997 · function

```
T * UReplicationGraph::CreateNewNode()
```

AST · строки 997–1002

```
999 Объявляет — T* NewNode = NewObject<T>(this);
1000 Вызывает InitNode(NewNode)
1001 Возвращает NewNode
```

<a id="sym-721834"></a>

## UReplicationGraph::CreateNewNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1006 · function

```
T * UReplicationGraph::CreateNewNode(FName NodeBaseName)
```

AST · строки 1006–1012

```
1008 Объявляет — FName UniqueNodeName = MakeUniqueObjectName(this, T::StaticClass(), NodeBaseName);
1009 Объявляет — T* NewNode = NewObject<T>(this, UniqueNodeName);
1010 Вызывает InitNode(NewNode)
1011 Возвращает NewNode
```

<a id="sym-721835"></a>

## UReplicationGraph::AddGlobalGraphNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1015 · prototype

```
UE_API void UReplicationGraph::AddGlobalGraphNode(UReplicationGraphNode * GraphNode)
```

[Разбор связанной реализации](symbols-0722.md#sym-721246)

Комментарий исходника

```
Add a global node to the root that will have a chance to emit actor rep lists for all connections
```

<a id="sym-721836"></a>

## UReplicationGraph::RemoveGlobalGraphNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1016 · prototype

```
UE_API void UReplicationGraph::RemoveGlobalGraphNode(UReplicationGraphNode * GraphNode)
```

[Разбор связанной реализации](symbols-0722.md#sym-721247)

<a id="sym-721837"></a>

## UReplicationGraph::AddConnectionGraphNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1019 · prototype

```
UE_API void UReplicationGraph::AddConnectionGraphNode(UReplicationGraphNode * GraphNode,UNetReplicationGraphConnection * ConnectionManager)
```

[Разбор связанной реализации](symbols-0722.md#sym-721248)

Комментарий исходника

```
Associate a node to a specific connection. When this connection replicates, this GraphNode will get a chance to add.
```

<a id="sym-721838"></a>

## UReplicationGraph::AddConnectionGraphNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1020 · function

```
void UReplicationGraph::AddConnectionGraphNode(UReplicationGraphNode * GraphNode,UNetConnection * NetConnection)
```

AST · строки 1020–1020

```
1020 Вызывает AddConnectionGraphNode(GraphNode, FindOrAddConnectionManager(NetConnection))
```

<a id="sym-721839"></a>

## UReplicationGraph::RemoveConnectionGraphNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1022 · prototype

```
UE_API void UReplicationGraph::RemoveConnectionGraphNode(UReplicationGraphNode * GraphNode,UNetReplicationGraphConnection * ConnectionManager)
```

[Разбор связанной реализации](symbols-0722.md#sym-721249)

<a id="sym-721840"></a>

## UReplicationGraph::RemoveConnectionGraphNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1023 · function

```
void UReplicationGraph::RemoveConnectionGraphNode(UReplicationGraphNode * GraphNode,UNetConnection * NetConnection)
```

AST · строки 1023–1023

```
1023 Вызывает RemoveConnectionGraphNode(GraphNode, FindOrAddConnectionManager(NetConnection))
```

<a id="sym-721841"></a>

## UReplicationGraph::GetWorld

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1027 · function

```
UWorld * UReplicationGraph::GetWorld() const
```

AST · строки 1027–1027

```
1027 Возвращает GraphGlobals.IsValid() ? GraphGlobals->World : nullptr
```

<a id="sym-721842"></a>

## UReplicationGraph::LogGraph

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1029 · prototype

```
UE_API void UReplicationGraph::LogGraph(FReplicationGraphDebugInfo & DebugInfo) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721519)

<a id="sym-721843"></a>

## UReplicationGraph::LogGlobalGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1030 · prototype

```
UE_API void UReplicationGraph::LogGlobalGraphNodes(FReplicationGraphDebugInfo & DebugInfo) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721520)

<a id="sym-721844"></a>

## UReplicationGraph::LogConnectionGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1031 · prototype

```
UE_API void UReplicationGraph::LogConnectionGraphNodes(FReplicationGraphDebugInfo & DebugInfo) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721521)

<a id="sym-721845"></a>

## UReplicationGraph::CollectRepListStats

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1033 · prototype

```
UE_API void UReplicationGraph::CollectRepListStats(struct FActorRepListStatCollector & StatCollector) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721522)

<a id="sym-721846"></a>

## UReplicationGraph::VerifyActorReferences

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1035 · prototype

```
UE_API void UReplicationGraph::VerifyActorReferences()
```

[Разбор связанной реализации](symbols-0722.md#sym-721523)

<a id="sym-721847"></a>

## UReplicationGraph::GetGraphGlobals

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1037 · function

```
const TSharedPtr<FReplicationGraphGlobalData> & UReplicationGraph::GetGraphGlobals() const
```

Границы Ctags · строки 1037–1037

```
1037 Возвращает GraphGlobals
```

<a id="sym-721848"></a>

## UReplicationGraph::GetReplicationGraphFrame

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1039 · function

```
uint32 UReplicationGraph::GetReplicationGraphFrame() const
```

AST · строки 1039–1039

```
1039 Возвращает ReplicationGraphFrame
```

<a id="sym-721849"></a>

## UReplicationGraph::CreateDebugActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1042 · prototype

```
UE_API class AReplicationGraphDebugActor * UReplicationGraph::CreateDebugActor() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721524)

<a id="sym-721850"></a>

## UReplicationGraph::DebugPrintCullDistances

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1046 · prototype

```
UE_API void UReplicationGraph::DebugPrintCullDistances(UNetReplicationGraphConnection * SpecificConnection=nullptr) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721480)

Комментарий исходника

```
Print the Net Culling Distance of all actors in the RepGraph. When a connection is specified will also output the cull distance in the connection info list
```

<a id="sym-721851"></a>

## UReplicationGraph::ReplicateActorsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1070 · prototype

```
UE_API void UReplicationGraph::ReplicateActorsForConnection(UNetConnection * NetConnection,FPerConnectionActorInfoMap & ConnectionActorInfoMap,UNetReplicationGraphConnection * ConnectionManager,const uint32 FrameNum)
```

[Разбор связанной реализации](symbols-0722.md#sym-721276)

<a id="sym-721852"></a>

## UReplicationGraph::ReplicateSingleActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1072 · prototype

```
UE_API int64 UReplicationGraph::ReplicateSingleActor(const FActorRepListType & Actor,FConnectionReplicationActorInfo & ActorInfo,FGlobalActorReplicationInfo & GlobalActorInfo,FPerConnectionActorInfoMap & ConnectionActorInfoMap,UNetReplicationGraphConnection & ConnectionManager,const uint32 FrameNum)
```

[Разбор связанной реализации](symbols-0722.md#sym-721283)

<a id="sym-721853"></a>

## UReplicationGraph::ReplicateSingleActor_FastShared

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1073 · prototype

```
UE_API int64 UReplicationGraph::ReplicateSingleActor_FastShared(AActor * Actor,FConnectionReplicationActorInfo & ConnectionData,FGlobalActorReplicationInfo & GlobalActorInfo,UNetReplicationGraphConnection & ConnectionManager,const uint32 FrameNum)
```

[Разбор связанной реализации](symbols-0722.md#sym-721282)

<a id="sym-721854"></a>

## UReplicationGraph::UpdateActorChannelCloseFrameNum

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1075 · prototype

```
UE_API void UReplicationGraph::UpdateActorChannelCloseFrameNum(AActor * Actor,FConnectionReplicationActorInfo & ConnectionData,const FGlobalActorReplicationInfo & GlobalData,const uint32 FrameNum,UNetConnection * NetConnection) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721285)

<a id="sym-721855"></a>

## UReplicationGraph::NotifyConnectionSaturated

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1077 · prototype

```
UE_API void UReplicationGraph::NotifyConnectionSaturated(class UNetReplicationGraphConnection & Connection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721291)

<a id="sym-721856"></a>

## UReplicationGraph::NotifyConnectionFastPathSaturated

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1079 · prototype

```
UE_API void UReplicationGraph::NotifyConnectionFastPathSaturated()
```

[Разбор связанной реализации](symbols-0722.md#sym-721292)

<a id="sym-721857"></a>

## UReplicationGraph::SetActorDestructionInfoToIgnoreDistanceCulling

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1081 · prototype

```
UE_API void UReplicationGraph::SetActorDestructionInfoToIgnoreDistanceCulling(AActor * DestroyedActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721293)

<a id="sym-721858"></a>

## UReplicationGraph::GetReplicationPeriodFrameForFrequency

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1083 · function

```
uint16 UReplicationGraph::GetReplicationPeriodFrameForFrequency(float NetUpdateFrequency) const
```

AST · строки 1083–1093

```
1085 Вызывает check(NetDriver)
1086 Вызывает check(NetUpdateFrequency != 0.0f)
1089 Объявляет — uint32 FramesBetweenUpdates = (uint32)FMath::RoundToInt(((float)NetDriver->GetNetServerMaxTickRate()) / NetUpdateFrequency);
1090 Записывает в FramesBetweenUpdates значение FMath::Clamp<uint32>(FramesBetweenUpdates, 1, MAX_uint16)
1092 Возвращает (uint16)FramesBetweenUpdates
```

<a id="sym-721859"></a>

## UReplicationGraph::FindConnectionManager

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1095 · prototype

```
UE_API UNetReplicationGraphConnection * UReplicationGraph::FindConnectionManager(UNetConnection * NetConnection) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721250)

<a id="sym-721860"></a>

## UReplicationGraph::VerifyActorReferencesInternal

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1097 · function

```
void UReplicationGraph::VerifyActorReferencesInternal()
```

AST · строки 1097–1097

```
1097 Пустое тело функции.
```

<a id="sym-721861"></a>

## UReplicationGraph::InitializeForWorld

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1101 · prototype

```
UE_API void UReplicationGraph::InitializeForWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0722.md#sym-721259)

<a id="sym-721862"></a>

## UReplicationGraph::InitNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1103 · prototype

```
UE_API void UReplicationGraph::InitNode(UReplicationGraphNode * Node)
```

[Разбор связанной реализации](symbols-0722.md#sym-721242)

<a id="sym-721863"></a>

## UReplicationGraph::InitGlobalActorClassSettings

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1106 · prototype

```
UE_API void UReplicationGraph::InitGlobalActorClassSettings()
```

[Разбор связанной реализации](symbols-0722.md#sym-721243)

Комментарий исходника

```
Override this function to initialize the per-class data for replication
```

<a id="sym-721864"></a>

## UReplicationGraph::InitGlobalGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1109 · prototype

```
UE_API void UReplicationGraph::InitGlobalGraphNodes()
```

[Разбор связанной реализации](symbols-0722.md#sym-721244)

Комментарий исходника

```
Override this function to init/configure your project's Global Graph
```

<a id="sym-721865"></a>

## UReplicationGraph::InitConnectionGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1112 · prototype

```
UE_API void UReplicationGraph::InitConnectionGraphNodes(UNetReplicationGraphConnection * ConnectionManager)
```

[Разбор связанной реализации](symbols-0722.md#sym-721245)

Комментарий исходника

```
Override this function to init/configure graph for a specific connection. Note they do not all have to be unique: connections can share nodes (e.g, 2 nodes for 2 teams)
```

<a id="sym-721866"></a>

## UReplicationGraph::FindOrAddConnectionManager

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1114 · prototype

```
UE_API UNetReplicationGraphConnection * UReplicationGraph::FindOrAddConnectionManager(UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721251)

<a id="sym-721867"></a>

## UReplicationGraph::HandleStarvedActorList

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1117 · function

```
void UReplicationGraph::HandleStarvedActorList(const FPrioritizedRepList & List,int32 StartIdx,FPerConnectionActorInfoMap & ConnectionActorInfoMap,uint32 FrameNum)
```

AST · строки 1117–1117

```
1117 Пустое тело функции.
```

<a id="sym-721868"></a>

## UReplicationGraph::HandleStarvedActorList

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1120 · prototype

```
UE_API void UReplicationGraph::HandleStarvedActorList(const UNetReplicationGraphConnection & RepGraphConnection,const FPrioritizedRepList & List,int32 StartIdx,FPerConnectionActorInfoMap & ConnectionActorInfoMap,uint32 FrameNum)
```

[Разбор связанной реализации](symbols-0722.md#sym-721284)

Комментарий исходника

```
Sets the next timeout frame for the actors in the list along with their dependent actors
```

<a id="sym-721869"></a>

## UReplicationGraph::RouteRenameNetworkActorToNodes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1123 · prototype

```
UE_API void UReplicationGraph::RouteRenameNetworkActorToNodes(const FRenamedReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721265)

Комментарий исходника

```
Routes a rename/outer change to every global node. Subclasses will want a more direct routing function where possible.
```

<a id="sym-721870"></a>

## UReplicationGraph::ReplicateActorListsForConnections_Default

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1170 · prototype

```
UE_API void UReplicationGraph::ReplicateActorListsForConnections_Default(UNetReplicationGraphConnection * ConnectionManager,FGatheredReplicationActorLists & GatheredReplicationListsForConnection,FNetViewerArray & Viewers)
```

[Разбор связанной реализации](symbols-0722.md#sym-721275)

Комментарий исходника

```
Default Replication Path
```

<a id="sym-721871"></a>

## UReplicationGraph::ReplicateActorListsForConnections_FastShared

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1173 · prototype

```
UE_API void UReplicationGraph::ReplicateActorListsForConnections_FastShared(UNetReplicationGraphConnection * ConnectionManager,FGatheredReplicationActorLists & GatheredReplicationListsForConnection,FNetViewerArray & Viewers)
```

[Разбор связанной реализации](symbols-0722.md#sym-721281)

Комментарий исходника

```
"FastShared" Replication Path
```

<a id="sym-721872"></a>

## UReplicationGraph::AddReplayViewers

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1178 · function

```
void UReplicationGraph::AddReplayViewers(UNetConnection * NetConnection,FNetViewerArray & Viewers)
```

AST · строки 1178–1178

```
1178 Пустое тело функции.
```

<a id="sym-721873"></a>

## UReplicationGraph::FFrameReplicationStats::Reset

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1195 · function

```
void UReplicationGraph::FFrameReplicationStats::Reset()
```

AST · строки 1195–1198

```
1197 Записывает в *this значение FFrameReplicationStats()
```

<a id="sym-721874"></a>

## UReplicationGraph::PostServerReplicateStats

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1202 · prototype

```
UE_API void UReplicationGraph::PostServerReplicateStats(const FFrameReplicationStats & Stats)
```

[Разбор связанной реализации](symbols-0722.md#sym-721294)

Комментарий исходника

```
Event called after ServerReplicateActors to dispatch the replication stats from this frame
```

<a id="sym-721875"></a>

## UReplicationGraph::FixGraphConnectionList

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1206 · prototype

```
UE_API UNetReplicationGraphConnection * UReplicationGraph::FixGraphConnectionList(TArray<UNetReplicationGraphConnection * > & OutList,int32 & ConnectionId,UNetConnection * RemovedNetConnection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721254)

<a id="sym-721876"></a>

## UReplicationGraph::CreateClientConnectionManagerInternal

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1225 · prototype

```
UE_API UNetReplicationGraphConnection * UReplicationGraph::CreateClientConnectionManagerInternal(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721253)

<a id="sym-721877"></a>

## FLastLocationGatherInfo::FLastLocationGatherInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1242 · function

```
FLastLocationGatherInfo::FLastLocationGatherInfo()
```

AST · строки 1242–1242

```
1242 Инициализирует — : Connection(nullptr), LastLocation(ForceInitToZero), LastOutOfRangeLocationCheck(ForceInitToZero)
1242 Пустое тело функции.
```

<a id="sym-721878"></a>

## FLastLocationGatherInfo::FLastLocationGatherInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1243 · function

```
FLastLocationGatherInfo::FLastLocationGatherInfo(const UNetConnection * InConnection,FVector InLastLocation)
```

AST · строки 1243–1243

```
1243 Инициализирует — : Connection(InConnection), LastLocation(InLastLocation), LastOutOfRangeLocationCheck(InLastLocation)
1243 Пустое тело функции.
```

<a id="sym-721879"></a>

## FLastLocationGatherInfo::operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1254 · function

```
bool FLastLocationGatherInfo::operator ==(UNetConnection * Other) const
```

Результат определяет оператор == для левого операнда Connection и правого операнда Other.

AST · строки 1254–1257

```
1256 Возвращает Connection == Other
```

<a id="sym-721880"></a>

## FRepGraphConnectionSaturationAnalytics::TrackReplication

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1265 · function

```
void FRepGraphConnectionSaturationAnalytics::TrackReplication(bool bIsSaturated)
```

AST · строки 1265–1279

```
1267 Если (bIsSaturated)
1269   Операция — ++CurrentRunOfSaturatedReplications
1270   Если (CurrentRunOfSaturatedReplications > LongestRunOfSaturatedReplications)
1272     Записывает в LongestRunOfSaturatedReplications значение CurrentRunOfSaturatedReplications
1275 Иначе
1277   Записывает в CurrentRunOfSaturatedReplications значение 0
```

<a id="sym-721881"></a>

## UNetReplicationGraphConnection::UNetReplicationGraphConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1290 · prototype

```
UE_API UNetReplicationGraphConnection::UNetReplicationGraphConnection()
```

[Разбор связанной реализации](symbols-0722.md#sym-721295)

<a id="sym-721882"></a>

## UNetReplicationGraphConnection::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1298 · prototype

```
UNetReplicationGraphConnection::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPostReplicatePrioritizedLists,UNetReplicationGraphConnection *,FPrioritizedRepList *)
```

Явное объявление · строки 1298–1298

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostReplicatePrioritizedLists,UNetReplicationGraphConnection *,FPrioritizedRepList *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-721883"></a>

## UNetReplicationGraphConnection::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1301 · prototype

```
UNetReplicationGraphConnection::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnClientVisibleLevelNamesAdd,FName,UWorld *)
```

Явное объявление · строки 1301–1301

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClientVisibleLevelNamesAdd,FName,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-721884"></a>

## UNetReplicationGraphConnection::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1305 · prototype

```
UNetReplicationGraphConnection::DECLARE_MULTICAST_DELEGATE_OneParam(FOnClientVisibleLevelNamesRemove,FName)
```

Явное объявление · строки 1305–1305

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClientVisibleLevelNamesRemove,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-721885"></a>

## UNetReplicationGraphConnection::GetConnectionGraphNodes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1332 · function

```
const TArray<UReplicationGraphNode * > & UNetReplicationGraphConnection::GetConnectionGraphNodes() const
```

Границы Ctags · строки 1332–1332

```
1332 Возвращает ConnectionGraphNodes
```

<a id="sym-721886"></a>

## UNetReplicationGraphConnection::Serialize

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1335 · prototype

```
UE_API void UNetReplicationGraphConnection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0722.md#sym-721296)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-721887"></a>

## UNetReplicationGraphConnection::TearDown

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1339 · prototype

```
UE_API void UNetReplicationGraphConnection::TearDown()
```

[Разбор связанной реализации](symbols-0722.md#sym-721297)

Комментарий исходника

```
~ Begin UReplicationConnectionDriver Interface
```

<a id="sym-721888"></a>

## UNetReplicationGraphConnection::NotifyClientVisibleLevelNamesAdd

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1341 · prototype

```
UE_API void UNetReplicationGraphConnection::NotifyClientVisibleLevelNamesAdd(FName LevelName,UWorld * StreamingWorld)
```

[Разбор связанной реализации](symbols-0722.md#sym-721319)

<a id="sym-721889"></a>

## UNetReplicationGraphConnection::NotifyClientVisibleLevelNamesRemove

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1343 · function

```
void UNetReplicationGraphConnection::NotifyClientVisibleLevelNamesRemove(FName LevelName)
```

Передаёт управление OnClientVisibleLevelNameRemove.Broadcast с аргументами LevelName. Сам вызов записан как отдельная инструкция.

AST · строки 1343–1343

```
1343 Вызывает OnClientVisibleLevelNameRemove.Broadcast(LevelName)
```

<a id="sym-721890"></a>

## UNetReplicationGraphConnection::NotifyActorChannelAdded

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1345 · prototype

```
UE_API void UNetReplicationGraphConnection::NotifyActorChannelAdded(AActor * Actor,class UActorChannel * Channel)
```

[Разбор связанной реализации](symbols-0722.md#sym-721298)

<a id="sym-721891"></a>

## UNetReplicationGraphConnection::NotifyActorChannelRemoved

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1347 · prototype

```
UE_API void UNetReplicationGraphConnection::NotifyActorChannelRemoved(AActor * Actor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721299)

<a id="sym-721892"></a>

## UNetReplicationGraphConnection::NotifyActorChannelCleanedUp

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1349 · prototype

```
UE_API void UNetReplicationGraphConnection::NotifyActorChannelCleanedUp(UActorChannel * Channel)
```

[Разбор связанной реализации](symbols-0722.md#sym-721300)

<a id="sym-721893"></a>

## UNetReplicationGraphConnection::NotifyAddDestructionInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1351 · prototype

```
UE_API void UNetReplicationGraphConnection::NotifyAddDestructionInfo(FActorDestructionInfo * DestructInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721307)

<a id="sym-721894"></a>

## UNetReplicationGraphConnection::NotifyRemoveDestructionInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1353 · prototype

```
UE_API void UNetReplicationGraphConnection::NotifyRemoveDestructionInfo(FActorDestructionInfo * DestructInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721309)

<a id="sym-721895"></a>

## UNetReplicationGraphConnection::NotifyAddDormantDestructionInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1355 · prototype

```
UE_API void UNetReplicationGraphConnection::NotifyAddDormantDestructionInfo(AActor * Actor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721308)

<a id="sym-721896"></a>

## UNetReplicationGraphConnection::NotifyResetDestructionInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1357 · prototype

```
UE_API void UNetReplicationGraphConnection::NotifyResetDestructionInfo()
```

[Разбор связанной реализации](symbols-0722.md#sym-721310)

<a id="sym-721897"></a>

## UNetReplicationGraphConnection::NotifyResetAllNetworkActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1360 · prototype

```
UE_API void UNetReplicationGraphConnection::NotifyResetAllNetworkActors()
```

[Разбор связанной реализации](symbols-0722.md#sym-721311)

<a id="sym-721898"></a>

## UNetReplicationGraphConnection::GetClientVisibleLevelNames

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1363 · prototype

```
UE_API void UNetReplicationGraphConnection::GetClientVisibleLevelNames(TSet<FName> & OutLevelNames) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721318)

Комментарий исходника

```
Generates a set of all the visible level names for this connection and its subconnections (if any)
```

<a id="sym-721899"></a>

## UNetReplicationGraphConnection::GetCachedClientVisibleLevelNames

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1366 · function

```
const TSet<FName> & UNetReplicationGraphConnection::GetCachedClientVisibleLevelNames() const
```

Границы Ctags · строки 1366–1366

```
1366 Возвращает CachedVisibleLevels
```

<a id="sym-721900"></a>

## UNetReplicationGraphConnection::GetPrevDormantActorListForNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1368 · prototype

```
UE_API FActorRepListRefView & UNetReplicationGraphConnection::GetPrevDormantActorListForNode(const UReplicationGraphNode * GridNode)
```

[Разбор связанной реализации](symbols-0722.md#sym-721312)

<a id="sym-721901"></a>

## UNetReplicationGraphConnection::RemoveActorFromAllPrevDormantActorLists

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1370 · prototype

```
UE_API void UNetReplicationGraphConnection::RemoveActorFromAllPrevDormantActorLists(AActor * InActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721313)

<a id="sym-721902"></a>

## UNetReplicationGraphConnection::operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1378 · function

```
bool UNetReplicationGraphConnection::operator ==(const FVisibleCellInfo & Cell,const FIntPoint & Point)
```

Результат определяет оператор == для левого операнда Cell.Location и правого операнда Point.

AST · строки 1378–1381

```
1380 Возвращает Cell.Location == Point
```

<a id="sym-721903"></a>

## UNetReplicationGraphConnection::GetVisibleCellsForNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1384 · prototype

```
UE_API TArray<FVisibleCellInfo> & UNetReplicationGraphConnection::GetVisibleCellsForNode(const UReplicationGraphNode * GridNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-721904"></a>

## UNetReplicationGraphConnection::CleanupNodeCaches

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1386 · prototype

```
UE_API void UNetReplicationGraphConnection::CleanupNodeCaches(const UReplicationGraphNode * Node)
```

[Разбор связанной реализации](symbols-0722.md#sym-721315)

<a id="sym-721905"></a>

## UNetReplicationGraphConnection::NotifyDSFNodeSaturated

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1388 · function

```
void UNetReplicationGraphConnection::NotifyDSFNodeSaturated(const UReplicationGraphNode_DynamicSpatialFrequency * Node)
```

AST · строки 1388–1388

```
1388 Пустое тело функции.
```

<a id="sym-721906"></a>

## UNetReplicationGraphConnection::TrackReplicationForAnalytics

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1390 · prototype

```
UE_API void UNetReplicationGraphConnection::TrackReplicationForAnalytics(bool bFastPathSaturated)
```

[Разбор связанной реализации](symbols-0722.md#sym-721316)

<a id="sym-721907"></a>

## UNetReplicationGraphConnection::ResetSaturationAnalytics

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1392 · prototype

```
UE_API void UNetReplicationGraphConnection::ResetSaturationAnalytics()
```

[Разбор связанной реализации](symbols-0722.md#sym-721317)

<a id="sym-721908"></a>

## UNetReplicationGraphConnection::FRepGraphDestructionViewerInfo::FRepGraphDestructionViewerInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1409 · prototype

```
UNetReplicationGraphConnection::FRepGraphDestructionViewerInfo::FRepGraphDestructionViewerInfo()
```

Явное объявление · строки 1409–1409

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-721909"></a>

## UNetReplicationGraphConnection::FRepGraphDestructionViewerInfo::FRepGraphDestructionViewerInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1410 · function

```
UNetReplicationGraphConnection::FRepGraphDestructionViewerInfo::FRepGraphDestructionViewerInfo(const FVector & InViewerLocation,const FVector & InOutOfRangeLocationCheck)
```

AST · строки 1410–1413

```
1411 Инициализирует — : ViewerLocation(InViewerLocation) , LastOutOfRangeLocationCheck(InOutOfRangeLocationCheck)
1413 Пустое тело функции.
```

<a id="sym-721910"></a>

## UNetReplicationGraphConnection::InitForGraph

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1424 · prototype

```
UE_API void UNetReplicationGraphConnection::InitForGraph(UReplicationGraph * Graph)
```

[Разбор связанной реализации](symbols-0722.md#sym-721301)

Комментарий исходника

```
Called right after this is created to associate with the owning Graph
```

<a id="sym-721911"></a>

## UNetReplicationGraphConnection::InitForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1427 · prototype

```
UE_API void UNetReplicationGraphConnection::InitForConnection(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721302)

Комментарий исходника

```
Called after InitForGraph is called to associate this connection manager with a net connection
```

<a id="sym-721912"></a>

## UNetReplicationGraphConnection::AddConnectionGraphNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1430 · prototype

```
UE_API void UNetReplicationGraphConnection::AddConnectionGraphNode(UReplicationGraphNode * Node)
```

[Разбор связанной реализации](symbols-0722.md#sym-721303)

Комментарий исходника

```
Adds a node to this connection manager
```

<a id="sym-721913"></a>

## UNetReplicationGraphConnection::RemoveConnectionGraphNode

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1433 · prototype

```
UE_API void UNetReplicationGraphConnection::RemoveConnectionGraphNode(UReplicationGraphNode * Node)
```

[Разбор связанной реализации](symbols-0722.md#sym-721304)

Комментарий исходника

```
Remove a node to this connection manager
```

<a id="sym-721914"></a>

## UNetReplicationGraphConnection::PrepareForReplication

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1435 · prototype

```
UE_API bool UNetReplicationGraphConnection::PrepareForReplication()
```

[Разбор связанной реализации](symbols-0722.md#sym-721305)

<a id="sym-721915"></a>

## UNetReplicationGraphConnection::ReplicateDestructionInfos

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1437 · prototype

```
UE_API int64 UNetReplicationGraphConnection::ReplicateDestructionInfos(const FRepGraphDestructionViewerInfoArray & DestructionViewersInfo,const FReplicationGraphDestructionSettings & DestructionSettings)
```

[Разбор связанной реализации](symbols-0722.md#sym-721320)

<a id="sym-721916"></a>

## UNetReplicationGraphConnection::ReplicateDormantDestructionInfos

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1439 · prototype

```
UE_API int64 UNetReplicationGraphConnection::ReplicateDormantDestructionInfos()
```

[Разбор связанной реализации](symbols-0722.md#sym-721321)

<a id="sym-721917"></a>

## UNetReplicationGraphConnection::UpdateGatherLocationsForConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1442 · prototype

```
UE_API void UNetReplicationGraphConnection::UpdateGatherLocationsForConnection(const FNetViewerArray & ConnectionViewers,const FReplicationGraphDestructionSettings & DestructionSettings)
```

[Разбор связанной реализации](symbols-0722.md#sym-721322)

Комментарий исходника

```
Update the last location for viewers on a connection
```

<a id="sym-721918"></a>

## UNetReplicationGraphConnection::OnUpdateViewerLocation

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1445 · prototype

```
UE_API void UNetReplicationGraphConnection::OnUpdateViewerLocation(FLastLocationGatherInfo * LocationInfo,const FNetViewer & Viewer,const FReplicationGraphDestructionSettings & DestructionSettings)
```

[Разбор связанной реализации](symbols-0722.md#sym-721324)

Комментарий исходника

```
Update the location info of a specific viewer
```

<a id="sym-721919"></a>

## UNetReplicationGraphConnection::SetActorNotDormantOnConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1447 · prototype

```
UE_API void UNetReplicationGraphConnection::SetActorNotDormantOnConnection(AActor * InActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721325)

<a id="sym-721920"></a>

## UNetReplicationGraphConnection::BuildVisibleLevels

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1449 · prototype

```
UE_API void UNetReplicationGraphConnection::BuildVisibleLevels()
```

[Разбор связанной реализации](symbols-0722.md#sym-721306)

<a id="sym-721921"></a>

## UNetReplicationGraphConnection::FCachedDestructInfo::FCachedDestructInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1460 · function

```
UNetReplicationGraphConnection::FCachedDestructInfo::FCachedDestructInfo(FActorDestructionInfo * InDestructInfo)
```

AST · строки 1460–1460

```
1460 Инициализирует — : DestructionInfo(InDestructInfo), CachedPosition(InDestructInfo->DestroyedPosition)
1460 Пустое тело функции.
```

<a id="sym-721922"></a>

## UNetReplicationGraphConnection::FCachedDestructInfo::operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1461 · function

```
bool UNetReplicationGraphConnection::FCachedDestructInfo::operator ==(const FCachedDestructInfo & rhs) const
```

Результат определяет оператор == для левого операнда DestructionInfo и правого операнда rhs.DestructionInfo.

AST · строки 1461–1461

```
1461 Возвращает DestructionInfo == rhs.DestructionInfo
```

<a id="sym-721923"></a>

## UNetReplicationGraphConnection::FCachedDestructInfo::operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1462 · function

```
bool UNetReplicationGraphConnection::FCachedDestructInfo::operator ==(const FActorDestructionInfo * InDestructInfo) const
```

Результат определяет оператор == для левого операнда InDestructInfo и правого операнда DestructionInfo.

AST · строки 1462–1462

```
1462 Возвращает InDestructInfo == DestructionInfo
```

<a id="sym-721924"></a>

## UNetReplicationGraphConnection::FCachedDestructInfo::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1467 · function

```
void UNetReplicationGraphConnection::FCachedDestructInfo::CountBytes(FArchive & Ar) const
```

AST · строки 1467–1474

```
1469 Если (DestructionInfo)
1471   Вызывает Ar.CountBytes(sizeof(FActorDestructionInfo), sizeof(FActorDestructionInfo))
1472   Вызывает DestructionInfo->CountBytes(Ar)
```

<a id="sym-721925"></a>

## AReplicationGraphDebugActor::AReplicationGraphDebugActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1520 · function

```
AReplicationGraphDebugActor::AReplicationGraphDebugActor()
```

AST · строки 1520–1524

```
1522 Записывает в bReplicates значение true
1523 Вызывает SetNetUpdateFrequency(10.0f)
```

<a id="sym-721926"></a>

## AReplicationGraphDebugActor::IsNetRelevantFor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1527 · function

```
bool AReplicationGraphDebugActor::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1527–1527

```
1527 Возвращает false
```

<a id="sym-721927"></a>

## AReplicationGraphDebugActor::IsReplayRelevantFor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1528 · function

```
bool AReplicationGraphDebugActor::IsReplayRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation,const float CullDistanceSquared) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1528–1528

```
1528 Возвращает false
```

<a id="sym-721928"></a>

## AReplicationGraphDebugActor::ServerStartDebugging

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1534 · prototype

```
UE_API void AReplicationGraphDebugActor::ServerStartDebugging()
```

Явное объявление · строки 1534–1534

```
1534 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerStartDebugging_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0722.md#sym-721477)

<a id="sym-721929"></a>

## AReplicationGraphDebugActor::ServerStopDebugging

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1537 · prototype

```
UE_API void AReplicationGraphDebugActor::ServerStopDebugging()
```

Явное объявление · строки 1537–1537

```
1537 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerStopDebugging_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0722.md#sym-721479)

<a id="sym-721930"></a>

## AReplicationGraphDebugActor::ServerCellInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1540 · prototype

```
UE_API void AReplicationGraphDebugActor::ServerCellInfo()
```

Явное объявление · строки 1540–1540

```
1540 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerCellInfo_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0722.md#sym-721490)

<a id="sym-721931"></a>

## AReplicationGraphDebugActor::ServerPrintAllActorInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1543 · prototype

```
UE_API void AReplicationGraphDebugActor::ServerPrintAllActorInfo(const FString & Str)
```

Явное объявление · строки 1543–1543

```
1543 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerPrintAllActorInfo_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0722.md#sym-721486)

<a id="sym-721932"></a>

## AReplicationGraphDebugActor::ServerSetCullDistanceForClass

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1546 · prototype

```
UE_API void AReplicationGraphDebugActor::ServerSetCullDistanceForClass(UClass * Class,float CullDistance)
```

Явное объявление · строки 1546–1546

```
1546 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSetCullDistanceForClass_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0722.md#sym-721493)

<a id="sym-721933"></a>

## AReplicationGraphDebugActor::ServerSetPeriodFrameForClass

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1549 · prototype

```
UE_API void AReplicationGraphDebugActor::ServerSetPeriodFrameForClass(UClass * Class,int32 PeriodFrame)
```

Явное объявление · строки 1549–1549

```
1549 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSetPeriodFrameForClass_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0722.md#sym-721495)

<a id="sym-721934"></a>

## AReplicationGraphDebugActor::ServerSetConditionalActorBreakpoint

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1552 · prototype

```
UE_API void AReplicationGraphDebugActor::ServerSetConditionalActorBreakpoint(AActor * Actor)
```

Явное объявление · строки 1552–1552

```
1552 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSetConditionalActorBreakpoint_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0722.md#sym-721497)

<a id="sym-721935"></a>

## AReplicationGraphDebugActor::ServerPrintCullDistances

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1555 · prototype

```
UE_API void AReplicationGraphDebugActor::ServerPrintCullDistances()
```

Явное объявление · строки 1555–1555

```
1555 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerPrintCullDistances_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0722.md#sym-721482)

<a id="sym-721936"></a>

## AReplicationGraphDebugActor::ClientCellInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1558 · prototype

```
UE_API void AReplicationGraphDebugActor::ClientCellInfo(FVector CellLocation,FVector CellExtent,const TArray<AActor * > & Actors)
```

Явное объявление · строки 1558–1558

```
1558 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientCellInfo_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0722.md#sym-721491)

<a id="sym-721937"></a>

## AReplicationGraphDebugActor::PrintCullDistances

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1560 · prototype

```
UE_API void AReplicationGraphDebugActor::PrintCullDistances()
```

[Разбор связанной реализации](symbols-0722.md#sym-721483)

<a id="sym-721938"></a>

## AReplicationGraphDebugActor::PrintAllActorInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1562 · prototype

```
UE_API void AReplicationGraphDebugActor::PrintAllActorInfo(FString MatchString)
```

[Разбор связанной реализации](symbols-0722.md#sym-721487)

<a id="sym-721939"></a>

## AReplicationGraphDebugActor::GetNetConnection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1568 · prototype

```
UE_API UNetConnection * AReplicationGraphDebugActor::GetNetConnection() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721476)

<a id="sym-721940"></a>

## FReplicationGraphDestructionSettings::FReplicationGraphDestructionSettings

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraph.h, строка 1576 · function

```
FReplicationGraphDestructionSettings::FReplicationGraphDestructionSettings(float InDestructInfoMaxDistanceSquared,float InOutOfRangeDistanceCheckThresholdSquared)
```

AST · строки 1576–1580

```
1577 Инициализирует — : DestructInfoMaxDistanceSquared(InDestructInfoMaxDistanceSquared) , OutOfRangeDistanceCheckThresholdSquared(InOutOfRangeDistanceCheckThresholdSquared) , MaxPendingListDistanceSquared(DestructInfoMaxDistanceSquared + OutOfRangeDistanceCheckThresholdSquared)
1580 Пустое тело функции.
```

<a id="sym-721941"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 32 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogReplicationGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-721942"></a>

## FActorRepListType::FActorRepListType

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 117 · function

```
FActorRepListType::FActorRepListType()
```

Передаёт управление SetActor с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает SetActor(nullptr)
```

<a id="sym-721943"></a>

## FActorRepListType::FActorRepListType

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 123 · function

```
FActorRepListType::FActorRepListType(AActor * InActor)
```

Передаёт управление SetActor с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает SetActor(InActor)
```

<a id="sym-721944"></a>

## FActorRepListType::FActorRepListType

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 129 · prototype

```
FActorRepListType::FActorRepListType(const FActorRepListType & InActor)
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-721945"></a>

## FActorRepListType::FActorRepListType

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 130 · prototype

```
FActorRepListType::FActorRepListType(FActorRepListType && InActor)
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-721946"></a>

## FActorRepListType::operator =

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 131 · prototype

```
FActorRepListType & FActorRepListType::operator =(const FActorRepListType & InActor)
```

Явное объявление · строки 131–131

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-721947"></a>

## FActorRepListType::operator =

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 132 · prototype

```
FActorRepListType & FActorRepListType::operator =(FActorRepListType && InActor)
```

Явное объявление · строки 132–132

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-721948"></a>

## FActorRepListType::FActorRepListType

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 139 · function

```
FActorRepListType::FActorRepListType(const T & InActor)
```

Передаёт управление SetActor с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает SetActor(InActor)
```

<a id="sym-721949"></a>

## FActorRepListType::operator AActor*

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 144 · function

```
FActorRepListType::operator AActor*() const
```

Возвращает результат GetActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144–144

```
144 Возвращает GetActor()
```

<a id="sym-721950"></a>

## FActorRepListType::operator ->

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 145 · function

```
AActor * FActorRepListType::operator ->() const
```

Возвращает результат GetActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает GetActor()
```

<a id="sym-721951"></a>

## FActorRepListType::operator uint64

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 146 · function

```
FActorRepListType::operator uint64() const
```

Возвращает результат GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 146–146

```
146 Возвращает GetTypeHash()
```

<a id="sym-721952"></a>

## FActorRepListType::operator =

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 147 · function

```
FActorRepListType & FActorRepListType::operator =(AActor * InActor)
```

Границы Ctags · строки 147–151

```
149 Вызывает SetActor(InActor)
150 Возвращает *this
```

<a id="sym-721953"></a>

## FActorRepListType::operator =

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 152 · function

```
FActorRepListType & FActorRepListType::operator =(TObjectPtr<AActor> InActor)
```

Границы Ctags · строки 152–156

```
154 Вызывает SetActor(InActor.Get())
155 Возвращает *this
```

<a id="sym-721954"></a>

## operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 158 · function

```
bool operator ==(const FActorRepListType & Left,const FActorRepListType & Right)
```

AST · строки 158–169

```
161 Если (const FWeakObjectPtr* LeftPtr = Left.ActorUnion.TryGet<FWeakObjectPtr>(), *RightPtr = Right.ActorUnion.TryGet<FWeakObjectPtr>(); LeftPtr && RightPtr)
164   Возвращает LeftPtr->HasSameIndexAndSerialNumber(*RightPtr)
168 Возвращает Left.GetActor() == Right.GetActor()
```

<a id="sym-721955"></a>

## operator !=

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 170 · function

```
bool operator !=(const FActorRepListType & Left,const FActorRepListType & Right)
```

AST · строки 170–173

```
172 Возвращает !(Left == Right)
```

<a id="sym-721956"></a>

## operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 175 · function

```
bool operator ==(const FActorRepListType & RepListActor,AActor * RawActor)
```

AST · строки 175–178

```
177 Возвращает RepListActor.GetActor() == RawActor
```

<a id="sym-721957"></a>

## operator !=

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 179 · function

```
bool operator !=(const FActorRepListType & RepListActor,AActor * RawActor)
```

AST · строки 179–182

```
181 Возвращает !(RepListActor == RawActor)
```

<a id="sym-721958"></a>

## operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 184 · function

```
bool operator ==(AActor * RawActor,const FActorRepListType & RepListActor)
```

AST · строки 184–187

```
186 Возвращает RawActor == RepListActor.GetActor()
```

<a id="sym-721959"></a>

## operator !=

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 188 · function

```
bool operator !=(AActor * RawActor,const FActorRepListType & RepListActor)
```

AST · строки 188–191

```
190 Возвращает !(RepListActor == RawActor)
```

<a id="sym-721960"></a>

## operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 194 · function

```
bool operator ==(const FActorRepListType & RepListActor,TYPE_OF_NULLPTR)
```

AST · строки 194–203

```
196 Если (const FWeakObjectPtr* WeakPtrPtr = RepListActor.ActorUnion.TryGet<FWeakObjectPtr>(); WeakPtrPtr)
198   Возвращает WeakPtrPtr->IsExplicitlyNull()
201 Объявляет — AActor* const* RawActorPtr = RepListActor.ActorUnion.TryGet<AActor*>();
202 Возвращает ensure(RawActorPtr) && *RawActorPtr == nullptr
```

<a id="sym-721961"></a>

## operator !=

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 204 · function

```
bool operator !=(const FActorRepListType & RepListActor,TYPE_OF_NULLPTR)
```

AST · строки 204–207

```
206 Возвращает !(RepListActor == nullptr)
```

<a id="sym-721962"></a>

## operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 208 · function

```
bool operator ==(TYPE_OF_NULLPTR,const FActorRepListType & RepListActor)
```

Результат определяет оператор == для левого операнда RepListActor и правого операнда nullptr.

AST · строки 208–211

```
210 Возвращает RepListActor == nullptr
```

<a id="sym-721963"></a>

## operator !=

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 212 · function

```
bool operator !=(TYPE_OF_NULLPTR,const FActorRepListType & RepListActor)
```

AST · строки 212–215

```
214 Возвращает !(RepListActor == nullptr)
```

<a id="sym-721964"></a>

## FActorRepListType::IsValid

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 217 · function

```
bool FActorRepListType::IsValid() const
```

AST · строки 217–225

```
219 Если (ActorUnion.IsType<AActor*>())
221   Возвращает ActorUnion.Get<AActor*>() != nullptr
224 Возвращает ActorUnion.Get<FWeakObjectPtr>().IsValid()
```

<a id="sym-721965"></a>

## FActorRepListType::GetActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 227 · function

```
AActor * FActorRepListType::GetActor() const
```

AST · строки 227–252

```
229 Если (ActorUnion.IsType<AActor*>())
231   Возвращает ActorUnion.Get<AActor*>()
234 Объявляет — const FWeakObjectPtr& WeakActor = ActorUnion.Get<FWeakObjectPtr>();
236 Если (WeakActor.IsExplicitlyNull())
238   Возвращает nullptr
242 Объявляет — constexpr bool bPermitGarbage = true;
243 Объявляет — AActor* Actor = Cast<AActor>(WeakActor.Get(bPermitGarbage));
244 Вызывает ensureMsgf( Actor, TEXT("RepGraph contains a destroyed actor (already gone): Name=%s Owner=%s Package=%s"), *ActorName.ToString(), *OwnerName.ToString(), *OuterPackageName.ToString())
251 Возвращает Actor
```

<a id="sym-721966"></a>

## FActorRepListType::GetTypeHash

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 255 · function

```
uint32 FActorRepListType::GetTypeHash() const
```

AST · строки 255–260

```
259 Возвращает ::GetTypeHash(GetActor())
```

<a id="sym-721967"></a>

## FActorRepListType::SetActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 263 · function

```
void FActorRepListType::SetActor(AActor * Actor)
```

AST · строки 263–275

```
265 Если (UE::Net::RepGraph::bUseWeakPointers)
267   Вызывает ActorUnion.Emplace<FWeakObjectPtr>(Actor)
269 Иначе
271   Вызывает ActorUnion.Emplace<AActor*>(Actor)
274 Вызывает SetDebugInfo()
```

<a id="sym-721968"></a>

## FActorRepListType::SetDebugInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 277 · function

```
void FActorRepListType::SetDebugInfo()
```

AST · строки 277–294

```
279 Записывает в ActorName значение OwnerName = OuterPackageName = NAME_None
280 Если (AActor* Actor = GetActor(); LIKELY(Actor))
282   Записывает в ActorName значение Actor->GetFName()
283   Записывает в OwnerName значение Actor->GetOwner() ? Actor->GetOwner()->GetFName() : NAME_None
284   Если (LIKELY(Actor->GetOuter()))
287     Объявляет — UPackage* Pkg = Actor->GetOuter()->GetPackage();
288     Если (LIKELY(Pkg))
290       Записывает в OuterPackageName значение Pkg->GetFName()
```

<a id="sym-721969"></a>

## Cast

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 297 · function

```
T * Cast(const FActorRepListType & Src)
```

AST · строки 297–297

```
297 Возвращает Cast<T>(Src.GetActor())
```

<a id="sym-721970"></a>

## ExactCast

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 298 · function

```
T * ExactCast(const FActorRepListType & Src)
```

AST · строки 298–298

```
298 Возвращает ExactCast<T>(Src.GetActor())
```

<a id="sym-721971"></a>

## CastChecked

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 299 · function

```
T * CastChecked(const FActorRepListType & Src,ECastCheckedType::Type CheckType=ECastCheckedType::NullChecked)
```

AST · строки 299–302

```
301 Возвращает CastChecked<T>(Src.GetActor(), CheckType)
```

<a id="sym-721972"></a>

## GetActorRepListTypeDebugString

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 305 · function

```
FString GetActorRepListTypeDebugString(const FActorRepListType & In)
```

Возвращает результат GetNameSafe с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает GetNameSafe(In)
```

<a id="sym-721973"></a>

## GetActorRepListTypeClass

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 306 · function

```
UClass * GetActorRepListTypeClass(const FActorRepListType & In)
```

Возвращает результат In->GetClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–306

```
306 Возвращает In->GetClass()
```

<a id="sym-721974"></a>

## IsActorValidForReplication

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 317 · function

```
bool IsActorValidForReplication(const AActor * Actor)
```

AST · строки 317–320

```
319 Возвращает Actor && !Actor->IsActorBeingDestroyed() && IsValidChecked(Actor) && !Actor->IsUnreachable()
```

<a id="sym-721975"></a>

## IsActorValidForReplication

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 321 · function

```
bool IsActorValidForReplication(const FActorRepListType & In)
```

AST · строки 321–324

```
323 Возвращает IsActorValidForReplication(static_cast<const AActor*>(In))
```

<a id="sym-721976"></a>

## LogMoreInfoOnIsActorValidFailure

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 326 · prototype

```
void LogMoreInfoOnIsActorValidFailure(const FActorRepListType & In)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 334](symbols-0722.md#sym-721977)

<a id="sym-721977"></a>

## IsActorValidForReplication_LogMoreInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 327 · function

```
bool IsActorValidForReplication_LogMoreInfo(const FActorRepListType & In)
```

AST · строки 327–336

```
329 Если (LIKELY(IsActorValidForReplication(In)))
331   Возвращает true
334 Вызывает LogMoreInfoOnIsActorValidFailure(In)
335 Возвращает false
```

<a id="sym-721978"></a>

## IsActorValidForReplicationGather

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 339 · function

```
bool IsActorValidForReplicationGather(const FActorRepListType & In)
```

AST · строки 339–373

```
341 Объявляет — const AActor* Actor = In;
343 Если (!Actor)
344   Возвращает false
346 Если (!IsActorValidForReplication(Actor))
347   Возвращает false
349 Если (Actor->GetIsReplicated() == false)
350   Возвращает false
352 Если (Actor->GetTearOff())
353   Возвращает false
355 Если (Actor->NetDormancy == DORM_Initial && Actor->IsNetStartupActor())
356   Возвращает false
372 Возвращает true
```

<a id="sym-721979"></a>

## FActorRepList::AddRef

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 390 · function

```
void FActorRepList::AddRef()
```

AST · строки 390–390

```
390 Операция — RefCount++
```

<a id="sym-721980"></a>

## FActorRepList::Release

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 391 · prototype

```
UE_API void FActorRepList::Release()
```

[Разбор связанной реализации](symbols-0722.md#sym-721570)

<a id="sym-721981"></a>

## FActorRepList::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 393 · function

```
void FActorRepList::CountBytes(FArchive & Ar) const
```

AST · строки 393–396

```
395 Вызывает Ar.CountBytes(Num * sizeof(FActorRepListType), Max * sizeof(FActorRepListType))
```

<a id="sym-721982"></a>

## TActorRepListViewBase::TActorRepListViewBase

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 403 · function

```
TActorRepListViewBase::TActorRepListViewBase()
```

AST · строки 403–403

```
403 Пустое тело функции.
```

<a id="sym-721983"></a>

## TActorRepListViewBase::TActorRepListViewBase

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 404 · function

```
TActorRepListViewBase::TActorRepListViewBase(const PointerType & In)
```

AST · строки 404–404

```
404 Инициализирует — : RepList(In)
404 Пустое тело функции.
```

<a id="sym-721984"></a>

## TActorRepListViewBase::Num

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 406 · function

```
int32 TActorRepListViewBase::Num() const
```

AST · строки 406–406

```
406 Возвращает RepList->Num
```

<a id="sym-721985"></a>

## TActorRepListViewBase::operator []

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 407 · function

```
const FActorRepListType & TActorRepListViewBase::operator [](int32 idx) const
```

Границы Ctags · строки 407–407

```
407 Вызывает repCheck(RepList)
407 Вызывает repCheck(RepList->Max > idx)
407 Возвращает RepList->Data[idx]
```

<a id="sym-721986"></a>

## TActorRepListViewBase::ResetToNull

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 410 · function

```
void TActorRepListViewBase::ResetToNull()
```

Выполняет присваивание RepList из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 410–410

```
410 Записывает в RepList значение nullptr
```

<a id="sym-721987"></a>

## TActorRepListViewBase::IsValid

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 411 · function

```
bool TActorRepListViewBase::IsValid() const
```

Результат определяет оператор != для левого операнда RepList и правого операнда nullptr.

AST · строки 411–411

```
411 Возвращает RepList != nullptr
```

<a id="sym-721988"></a>

## TActorRepListViewBase::IndexOf

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 413 · function

```
int32 TActorRepListViewBase::IndexOf(const FActorRepListType & Value) const
```

AST · строки 413–426

```
415 Вызывает repCheck(RepList)
416 Объявляет — FActorRepListType* Data = RepList->Data;
417 Объявляет — int32 Num = RepList->Num;
418 Цикл — for (int32 idx=0 ; idx < Num; ++idx)
420   Если (Data[idx] == Value)
422     Возвращает idx
425 Возвращает -1
```

<a id="sym-721989"></a>

## TActorRepListViewBase::Contains

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 428 · function

```
bool TActorRepListViewBase::Contains(const FActorRepListType & Value) const
```

AST · строки 428–428

```
428 Возвращает IndexOf(Value) != -1
```

<a id="sym-721990"></a>

## TActorRepListViewBase::AppendToTArray

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 431 · function

```
void TActorRepListViewBase::AppendToTArray(TArray<FActorRepListType> & OutArray) const
```

AST · строки 431–440

```
433 Если (IsValid())
435   Перебор — for (FActorRepListType Actor : *this)
437     Вызывает OutArray.Add(Actor)
```

<a id="sym-721991"></a>

## TActorRepListViewBase::AppendToTSet

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 442 · function

```
void TActorRepListViewBase::AppendToTSet(TSet<FActorRepListType> & OutSet) const
```

AST · строки 442–451

```
444 Если (IsValid())
446   Перебор — for (FActorRepListType Actor : *this)
448     Вызывает OutSet.Add(Actor)
```

<a id="sym-721992"></a>

## TActorRepListViewBase::BuildDebugString

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 455 · function

```
FString TActorRepListViewBase::BuildDebugString() const
```

AST · строки 455–467

```
457 Объявляет — FString Str;
458 Если (Num() > 0)
460   Обновляет Str операцией += с GetActorRepListTypeDebugString(RepList->Data[0])
461   Цикл — for (int32 i=1; i < Num(); ++i)
463     Обновляет Str операцией += с TEXT(", ") + GetActorRepListTypeDebugString(RepList->Data[i])
466 Возвращает Str
```

<a id="sym-721993"></a>

## TActorRepListViewBase::begin

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 469 · function

```
FActorRepListType * TActorRepListViewBase::begin() const
```

AST · строки 469–469

```
469 Возвращает RepList->Data
```

<a id="sym-721994"></a>

## TActorRepListViewBase::end

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 470 · function

```
FActorRepListType * TActorRepListViewBase::end() const
```

AST · строки 470–470

```
470 Возвращает RepList->Data + RepList->Num
```

<a id="sym-721995"></a>

## begin

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 474 · function

```
FActorRepListType * begin(const TActorRepListViewBase<PointerType> & View)
```

Границы Ctags · строки 474–474

```
474 Возвращает View.RepList->Data
```

<a id="sym-721996"></a>

## end

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 475 · function

```
FActorRepListType * end(const TActorRepListViewBase<PointerType> & View)
```

Границы Ctags · строки 475–475

```
475 Возвращает View.RepList->Data + View.RepList->Num
```

<a id="sym-721997"></a>

## FActorRepListRefView::FActorRepListRefView

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 483 · function

```
FActorRepListRefView::FActorRepListRefView()
```

AST · строки 483–485

```
484 Пустое тело функции.
```

<a id="sym-721998"></a>

## FActorRepListRefView::Reset

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 488 · function

```
void FActorRepListRefView::Reset(int32 ExpectedMaxSize=0)
```

Передаёт управление RepList.Reset с аргументами ExpectedMaxSize. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает RepList.Reset(ExpectedMaxSize)
```

<a id="sym-721999"></a>

## FActorRepListRefView::Reserve

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 494 · function

```
void FActorRepListRefView::Reserve(int32 Size)
```

Передаёт управление RepList.Reserve с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает RepList.Reserve(Size)
```

<a id="sym-722000"></a>

## FActorRepListRefView::ConditionalAdd

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 499 · function

```
bool FActorRepListRefView::ConditionalAdd(const FActorRepListType & NewElement)
```

AST · строки 499–507

```
501 Если (IsActorValidForReplicationGather(NewElement))
503   Вызывает Add(NewElement)
504   Возвращает true
506 Возвращает false
```

