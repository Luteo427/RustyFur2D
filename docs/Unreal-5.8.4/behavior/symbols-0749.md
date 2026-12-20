# Записи 748001–749000

[По модулям](README.md) · [Предыдущий том](symbols-0748.md) · [Следующий том](symbols-0750.md)

<a id="sym-748001"></a>

## FStateTreeStateOverrideProvider::FStateTreeStateOverrideProvider

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 20 · function

```
FStateTreeStateOverrideProvider::FStateTreeStateOverrideProvider(UStateTreeState & InState)
```

AST · строки 20–23

```
21 Инициализирует — : State(InState)
22 Пустое тело функции.
```

<a id="sym-748002"></a>

## FStateTreeStateOverrideProvider::IsPropertyOverridden

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 25 · function

```
bool FStateTreeStateOverrideProvider::IsPropertyOverridden(const FGuid PropertyID) const
```

Возвращает результат State.IsParametersPropertyOverridden с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает State.IsParametersPropertyOverridden(PropertyID)
```

<a id="sym-748003"></a>

## FStateTreeStateOverrideProvider::SetPropertyOverride

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 30 · function

```
void FStateTreeStateOverrideProvider::SetPropertyOverride(const FGuid PropertyID,const bool bIsOverridden) const
```

Передаёт управление State.SetParametersPropertyOverridden с аргументами PropertyID, bIsOverridden. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает State.SetParametersPropertyOverridden(PropertyID, bIsOverridden)
```

<a id="sym-748004"></a>

## FStateTreeStateParametersInstanceDataDetails::FStateTreeStateParametersInstanceDataDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 43 · function

```
FStateTreeStateParametersInstanceDataDetails::FStateTreeStateParametersInstanceDataDetails(const TSharedPtr<IPropertyHandle> & InStructProperty,const TSharedPtr<IPropertyHandle> & InParametersStructProperty,const TSharedPtr<IPropertyUtilities> & InPropUtils,const bool bInFixedLayout,FGuid InID,TWeakObjectPtr<UStateTreeEditorData> InEditorData,TWeakObjectPtr<UStateTreeState> InState)
```

AST · строки 43–57

```
51 Инициализирует — : FPropertyBagInstanceDataDetails(InParametersStructProperty, InPropUtils, bInFixedLayout) , StructProperty(InStructProperty) , WeakEditorData(InEditorData) , WeakState(InState) , ID(InID)
56 Пустое тело функции.
```

<a id="sym-748005"></a>

## FStateTreeStateParametersInstanceDataDetails::OnChildRowAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 59 · function

```
void FStateTreeStateParametersInstanceDataDetails::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

AST · строки 59–110

```
61 Вызывает FPropertyBagInstanceDataDetails::OnChildRowAdded(ChildRow)
63 Объявляет — EStateTreeStateType Type = EStateTreeStateType::State;
64 Если (const UStateTreeState* State = WeakState.Get())
66   Записывает в Type значение State->Type
70 Объявляет — const bool bAllowBinding = Type != EStateTreeStateType::Subtree && ID.IsValid();
72 Если (bAllowBinding)
74   Объявляет — const TSharedPtr<IPropertyHandle> ChildPropHandle = ChildRow.GetPropertyHandle();
75   Объявляет — const FProperty* Property = ChildPropHandle->GetProperty();
78   Объявляет — static const FName CategoryName(TEXT("Category"));
79   Вызывает ChildPropHandle->SetInstanceMetaData(CategoryName, TEXT("Parameter"))
84   Вызывает ChildPropHandle->SetInstanceMetaData(UE::PropertyBinding::MetaDataStructIDName, LexToString(ID))
86   Объявляет — FPropertyBindingPath Path(ID, *Property->GetFName().ToString());
88   Объявляет — const auto IsValueVisible = TAttribute<EVisibility>::Create([Path, WeakEditorData = WeakEditorData]() -> EVisibility { bool bHasBinding = false; if (UStateTreeEditorData* EditorData = WeakEditorData.Get()) { if (const FStateTreeEditorPropertyBindings* EditorPropBindings = EditorData->GetPropertyEditorBindings()) { bHasBinding = EditorPropBindings->HasBinding(Path); } } return bHasBinding ? EVisibility::Collapsed : EVisibility::Visible; });
102   Объявляет — FDetailWidgetDecl* ValueWidgetDecl = ChildRow.CustomValueWidget();
103   Объявляет — const TSharedRef<SBox> WrappedValueWidget = SNew(SBox) .Visibility(IsValueVisible) [ ValueWidgetDecl->Widget ];
108   Записывает в ValueWidgetDecl->Widget значение WrappedValueWidget
```

<a id="sym-748006"></a>

## FStateTreeStateParametersInstanceDataDetails::OnChildRowAdded::__anon7f9be8980102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 89 · function

```
EVisibility FStateTreeStateParametersInstanceDataDetails::OnChildRowAdded::__anon7f9be8980102()
```

Лямбда AST · строки 89–100

```
88 Захват лямбды — [Path, WeakEditorData = WeakEditorData]
90 Объявляет — bool bHasBinding = false;
91 Если (UStateTreeEditorData* EditorData = WeakEditorData.Get())
93   Если (const FStateTreeEditorPropertyBindings* EditorPropBindings = EditorData->GetPropertyEditorBindings())
95     Записывает в bHasBinding значение EditorPropBindings->HasBinding(Path)
99 Возвращает bHasBinding ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-748007"></a>

## FStateTreeStateParametersInstanceDataDetails::HasPropertyOverrides

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 112 · function

```
bool FStateTreeStateParametersInstanceDataDetails::HasPropertyOverrides() const
```

AST · строки 112–119

```
114 Если (const UStateTreeState* State = WeakState.Get())
116   Возвращает State->Type == EStateTreeStateType::Linked || State->Type == EStateTreeStateType::LinkedAsset
118 Возвращает false
```

<a id="sym-748008"></a>

## FStateTreeStateParametersInstanceDataDetails::PreChangeOverrides

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 121 · function

```
void FStateTreeStateParametersInstanceDataDetails::PreChangeOverrides()
```

AST · строки 121–125

```
123 Вызывает check(StructProperty)
124 Вызывает StructProperty->NotifyPreChange()
```

<a id="sym-748009"></a>

## FStateTreeStateParametersInstanceDataDetails::PostChangeOverrides

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 127 · function

```
void FStateTreeStateParametersInstanceDataDetails::PostChangeOverrides()
```

AST · строки 127–132

```
129 Вызывает check(StructProperty)
130 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
131 Вызывает StructProperty->NotifyFinishedChangingProperties()
```

<a id="sym-748010"></a>

## FStateTreeStateParametersInstanceDataDetails::EnumeratePropertyBags

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 134 · function

```
void FStateTreeStateParametersInstanceDataDetails::EnumeratePropertyBags(TSharedPtr<IPropertyHandle> PropertyBagHandle,const EnumeratePropertyBagFuncRef & Func) const
```

AST · строки 134–145

```
136 Если (UStateTreeState* State = WeakState.Get())
138   Если (const FInstancedPropertyBag* DefaultParameters = State->GetDefaultParameters())
140     Объявляет — FInstancedPropertyBag& Parameters = State->Parameters.Parameters;
141     Объявляет — FStateTreeStateOverrideProvider OverrideProvider(*State);
142     Вызывает Func(*DefaultParameters, Parameters, OverrideProvider)
```

<a id="sym-748011"></a>

## FStateTreeStateParametersDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 152 · function

```
TSharedRef<IPropertyTypeCustomization> FStateTreeStateParametersDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStateTreeStateParametersDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает MakeShareable(new FStateTreeStateParametersDetails)
```

<a id="sym-748012"></a>

## FStateTreeStateParametersDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 157 · function

```
void FStateTreeStateParametersDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 157–190

```
159 Записывает в StructProperty значение StructPropertyHandle
160 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities()
162 Записывает в ParametersProperty значение StructProperty->GetChildHandle(TEXT("Parameters"))
163 Записывает в FixedLayoutProperty значение StructProperty->GetChildHandle(TEXT("bFixedLayout"))
164 Записывает в IDProperty значение StructProperty->GetChildHandle(TEXT("ID"))
165 Вызывает check(ParametersProperty.IsValid())
166 Вызывает check(FixedLayoutProperty.IsValid())
167 Вызывает check(IDProperty.IsValid())
169 Вызывает FindOuterObjects()
171 Записывает в bFixedLayout значение false
172 Вызывает FixedLayoutProperty->GetValue(bFixedLayout)
174 Объявляет — TSharedPtr<SWidget> ValueWidget = SNullWidget::NullWidget;
175 Если (!bFixedLayout)
177   Записывает в ValueWidget значение FPropertyBagDetails::MakeAddPropertyWidget(ParametersProperty, PropUtils)
180 Вызывает HeaderRow .NameContent() [ ParametersProperty->CreatePropertyNameWidget() ] .ValueContent() [ ValueWidget.ToSharedRef() ] .ShouldAutoExpand(true)
```

<a id="sym-748013"></a>

## FStateTreeStateParametersDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 192 · function

```
void FStateTreeStateParametersDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 192–200

```
194 Объявляет — FGuid ID;
195 Вызывает UE::StateTree::PropertyHelpers::GetStructValue<FGuid>(IDProperty, ID)
198 Объявляет — TSharedRef<FStateTreeStateParametersInstanceDataDetails> InstanceDetails = MakeShareable(new FStateTreeStateParametersInstanceDataDetails(StructProperty, ParametersProperty, PropUtils, bFixedLayout, ID, WeakEditorData, WeakState));
199 Вызывает StructBuilder.AddCustomBuilder(InstanceDetails)
```

<a id="sym-748014"></a>

## FStateTreeStateParametersDetails::FindOuterObjects

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.cpp, строка 202 · function

```
void FStateTreeStateParametersDetails::FindOuterObjects()
```

AST · строки 202–225

```
204 Вызывает check(StructProperty)
206 Записывает в WeakEditorData значение nullptr
207 Записывает в WeakStateTree значение nullptr
208 Записывает в WeakState значение nullptr
210 Объявляет — TArray<UObject*> OuterObjects;
211 Вызывает StructProperty->GetOuterObjects(OuterObjects)
212 Перебор — for (UObject* Outer : OuterObjects)
214   Объявляет — UStateTreeState* OuterState = Cast<UStateTreeState>(Outer);
215   Объявляет — UStateTreeEditorData* OuterEditorData = Outer->GetTypedOuter<UStateTreeEditorData>();
216   Объявляет — UStateTree* OuterStateTree = OuterEditorData ? OuterEditorData->GetTypedOuter<UStateTree>() : nullptr;
217   Если (OuterEditorData && OuterStateTree && OuterState)
219     Записывает в WeakStateTree значение OuterStateTree
220     Записывает в WeakEditorData значение OuterEditorData
221     Записывает в WeakState значение OuterState
222     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-748015"></a>

## FStateTreeStateParametersDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.h, строка 23 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStateTreeStateParametersDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0749.md#sym-748011)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-748016"></a>

## FStateTreeStateParametersDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.h, строка 26 · prototype

```
void FStateTreeStateParametersDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0749.md#sym-748012)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-748017"></a>

## FStateTreeStateParametersDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.h, строка 27 · prototype

```
void FStateTreeStateParametersDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0749.md#sym-748013)

<a id="sym-748018"></a>

## FStateTreeStateParametersDetails::FindOuterObjects

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.h, строка 31 · prototype

```
void FStateTreeStateParametersDetails::FindOuterObjects()
```

[Разбор связанной реализации](symbols-0749.md#sym-748014)

<a id="sym-748019"></a>

## FStateTreeStateParametersInstanceDataDetails::FStateTreeStateParametersInstanceDataDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.h, строка 51 · prototype

```
FStateTreeStateParametersInstanceDataDetails::FStateTreeStateParametersInstanceDataDetails(const TSharedPtr<IPropertyHandle> & InStructProperty,const TSharedPtr<IPropertyHandle> & InParametersStructProperty,const TSharedPtr<IPropertyUtilities> & InPropUtils,const bool bInFixedLayout,FGuid InID,TWeakObjectPtr<UStateTreeEditorData> InEditorData,TWeakObjectPtr<UStateTreeState> InState)
```

[Разбор связанной реализации](symbols-0749.md#sym-748004)

<a id="sym-748020"></a>

## FStateTreeStateParametersInstanceDataDetails::OnChildRowAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.h, строка 60 · prototype

```
void FStateTreeStateParametersInstanceDataDetails::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

[Разбор связанной реализации](symbols-0749.md#sym-748005)

<a id="sym-748021"></a>

## FStateTreeStateParametersInstanceDataDetails::HasPropertyOverrides

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.h, строка 62 · prototype

```
bool FStateTreeStateParametersInstanceDataDetails::HasPropertyOverrides() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748007)

<a id="sym-748022"></a>

## FStateTreeStateParametersInstanceDataDetails::PreChangeOverrides

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.h, строка 63 · prototype

```
void FStateTreeStateParametersInstanceDataDetails::PreChangeOverrides()
```

[Разбор связанной реализации](symbols-0749.md#sym-748008)

<a id="sym-748023"></a>

## FStateTreeStateParametersInstanceDataDetails::PostChangeOverrides

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.h, строка 64 · prototype

```
void FStateTreeStateParametersInstanceDataDetails::PostChangeOverrides()
```

[Разбор связанной реализации](symbols-0749.md#sym-748009)

<a id="sym-748024"></a>

## FStateTreeStateParametersInstanceDataDetails::EnumeratePropertyBags

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeStateParametersDetails.h, строка 65 · prototype

```
void FStateTreeStateParametersInstanceDataDetails::EnumeratePropertyBags(TSharedPtr<IPropertyHandle> PropertyBagHandle,const EnumeratePropertyBagFuncRef & Func) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748010)

<a id="sym-748025"></a>

## FStateTreeTransitionDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 34 · function

```
TSharedRef<IPropertyTypeCustomization> FStateTreeTransitionDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStateTreeTransitionDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает MakeShareable(new FStateTreeTransitionDetails)
```

<a id="sym-748026"></a>

## FStateTreeTransitionDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 39 · function

```
void FStateTreeTransitionDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 39–147

```
41 Записывает в StructProperty значение StructPropertyHandle
42 Записывает в ParentProperty значение StructProperty->GetParentHandle()
43 Записывает в ParentArrayProperty значение ParentProperty->AsArray()
45 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities()
48 Объявляет — UStateTreeEditorData* EditorData = GetEditorData();
49 Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = EditorData != nullptr ? GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>() : nullptr)
51   Записывает в StateTreeViewModel значение StateTreeEditingSubsystem->FindOrAddViewModel(EditorData->GetOuterUStateTree())
54 Записывает в TriggerProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, Trigger))
55 Записывает в PriorityProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, Priority))
56 Записывает в RequiredEventProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, RequiredEvent))
57 Записывает в DelegateListener значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelegateListener))
58 Записывает в StateProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, State))
59 Записывает в DelayTransitionProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, bDelayTransition))
60 Записывает в TransitionReactivateProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, ReactivateTargetState))
61 Записывает в DelayDurationProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelayDuration))
62 Записывает в DelayRandomVarianceProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelayRandomVariance))
63 Записывает в ConditionsProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, Conditions))
64 Записывает в IDProperty значение StructProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, ID))
66 Вызывает HeaderRow .RowTag(StructProperty->GetProperty()->GetFName()) .WholeRowContent() .VAlign(VAlign_Center) [ // Border to capture mouse clicks on the row (used for right click menu). SAssignNew(RowBorder, SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) .Padding(0.f) .ForegroundColor(this, &FStateTreeTransitionDetails::GetContentRowColor) .OnMouseButtonDown(this, &FStateTreeTransitionDetails::OnRowMouseDown) .OnMouseButtonUp(this, &FStateTreeTransitionDetails::OnRowMouseUp) [ SNew(SHorizontalBox) // Icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Goto")) ] // Description + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 1.f, 0.f, 0.f)) [ SNew(SRichTextBlock) .Text(this, &FStateTreeTransitionDetails::GetDescription) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Details.Normal")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT(""), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Details.Normal"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("b"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Details.Bold"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("i"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Details.Italic"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("s"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Details.Subdued"))) ] // Debug and property widgets + SHorizontalBox::Slot() .FillContentWidth(1.0f, 0.0f) // grow, no shrinking .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(8.f, 0.f, 2.f, 0.f)) [ SNew(SHorizontalBox) // Debugger labels + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget(StructPropertyHandle, StateTreeViewModel) ] // Options + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnGetMenuContent(this, &FStateTreeTransitionDetails::GenerateOptionsMenu) .ToolTipText(LOCTEXT("ItemActions", "Item actions")) .HasDownArrow(false) .ContentPadding(FMargin(4.f, 2.f)) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.ChevronDown")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] ] .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FStateTreeTransitionDetails::OnCopyTransition))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FStateTreeTransitionDetails::OnPasteTransitions)))
```

<a id="sym-748027"></a>

## VisitNestedHierachyIncludingLinks_Internal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 149 · function

```
EStateTreeVisitor VisitNestedHierachyIncludingLinks_Internal(const TMap<UStateTreeState *,TArray<UStateTreeState * >> & LinkedByStateMap,TSet<UStateTreeState * > & VisitedStates,UStateTreeState & NestedStateLeaf,TFunctionRef<EStateTreeVisitor (UStateTreeState & State)> InFunc)
```

AST · строки 149–189

```
154 Объявляет — bool bContinue = InFunc(NestedStateLeaf) == EStateTreeVisitor::Continue;
155 Вызывает VisitedStates.Add(&NestedStateLeaf)
156 Если (bContinue)
158   Объявляет — const TArray<UStateTreeState*>* LinkedByStates = LinkedByStateMap.Find(&NestedStateLeaf);
159   Объявляет — UStateTreeState* ParentState = NestedStateLeaf.Parent;
161   Если (LinkedByStates)
163     Перебор — for (UStateTreeState* LinkedByState : *LinkedByStates)
165       Если (!VisitedStates.Contains(LinkedByState) && ensure(LinkedByState))
167         Записывает в bContinue значение VisitNestedHierachyIncludingLinks_Internal(LinkedByStateMap, VisitedStates, *LinkedByState, InFunc) == EStateTreeVisitor::Continue
168         Если (!bContinue)
170           Возвращает EStateTreeVisitor::Break
176   Если (!VisitedStates.Contains(ParentState) && ParentState)
178     Записывает в bContinue значение VisitNestedHierachyIncludingLinks_Internal(LinkedByStateMap, VisitedStates, *ParentState, InFunc) == EStateTreeVisitor::Continue
179     Если (!bContinue)
181       Возвращает EStateTreeVisitor::Break
185   Возвращает EStateTreeVisitor::Continue
188 Возвращает EStateTreeVisitor::Break
```

<a id="sym-748028"></a>

## VisitNestedHierachyIncludingLinks

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 191 · function

```
void VisitNestedHierachyIncludingLinks(UStateTreeEditorData * EditorData,UStateTreeState & NestedStateLeaf,TFunctionRef<EStateTreeVisitor (UStateTreeState & State)> InFunc)
```

AST · строки 191–240

```
224 Объявляет — TMap<UStateTreeState*, TArray<UStateTreeState*>> LinkedByStateMap;
225 Вызывает EditorData->VisitHierarchy([&LinkedByStateMap, EditorData](UStateTreeState& State, UStateTreeState* ParentState) { if (State.Type == EStateTreeStateType::Linked) { UStateTreeState* LinkedState = EditorData->GetMutableStateByID(State.LinkedSubtree.ID); if (ensure(LinkedState)) { LinkedByStateMap.FindOrAdd(LinkedState).Add(&State); } } return EStateTreeVisitor::Continue; })
238 Объявляет — TSet<UStateTreeState*> VisitedStates;
239 Вызывает VisitNestedHierachyIncludingLinks_Internal(LinkedByStateMap, VisitedStates, NestedStateLeaf, InFunc)
```

<a id="sym-748029"></a>

## VisitNestedHierachyIncludingLinks::__anone47cdf2e0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 226 · function

```
VisitNestedHierachyIncludingLinks::__anone47cdf2e0102(UStateTreeState& State, UStateTreeState* ParentState)
```

Лямбда AST · строки 226–236

```
225 Захват лямбды — [&LinkedByStateMap, EditorData]
227 Если (State.Type == EStateTreeStateType::Linked)
229   Объявляет — UStateTreeState* LinkedState = EditorData->GetMutableStateByID(State.LinkedSubtree.ID);
230   Если (ensure(LinkedState))
232     Вызывает LinkedByStateMap.FindOrAdd(LinkedState).Add(&State)
235 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-748030"></a>

## FStateTreeTransitionDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 242 · function

```
void FStateTreeTransitionDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 242–416

```
244 Вызывает check(TriggerProperty)
245 Вызывает check(RequiredEventProperty)
246 Вызывает check(DelegateListener)
247 Вызывает check(DelayTransitionProperty)
248 Вызывает check(TransitionReactivateProperty)
249 Вызывает check(DelayDurationProperty)
250 Вызывает check(DelayRandomVarianceProperty)
251 Вызывает check(StateProperty)
252 Вызывает check(ConditionsProperty)
253 Вызывает check(IDProperty)
255 Объявляет — UStateTreeState* OwningState = GetOwningStateTreeState();
256 Объявляет — TWeakObjectPtr<UStateTreeState> WeakOwningState = OwningState;
257 Объявляет — UStateTreeEditorData* EditorData = GetEditorData();
258 Объявляет — TWeakObjectPtr<UStateTreeEditorData> WeakEditorData = EditorData;
260 Объявляет — TWeakPtr<FStateTreeTransitionDetails> WeakSelf = SharedThis(this);
261 Объявляет — auto IsNotCompletionTransition = [WeakSelf]() { if (const TSharedPtr<FStateTreeTransitionDetails> Self = WeakSelf.Pin()) { return !EnumHasAnyFlags(Self->GetTrigger(), EStateTreeTransitionTrigger::OnStateCompleted) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; };
269 Объявляет — auto IsInNestedState = [WeakSelf, WeakOwningState, WeakEditorData]() { const TSharedPtr<FStateTreeTransitionDetails> Self = WeakSelf.Pin(); TStrongObjectPtr<UStateTreeState> OwningState = WeakOwningState.Pin(); TStrongObjectPtr<UStateTreeEditorData> EditorData = WeakEditorData.Pin(); if (!Self || !OwningState || !EditorData) { return false; } // Try to return cached value if it's correct FStateTreeStateLink TargetStateLink = Self->GetTargetState(); if (Self->CachedLastTargetState.ID == TargetStateLink.ID) { return Self->bCachedIsTargetStateInNestedState; } else { Self->CachedLastTargetState = TargetStateLink; } UStateTree* StateTree = EditorData->GetOuterUStateTree(); UStateTreeState* CurrentState = OwningState.Get(); FStateTreeStateLink CurrentStateLink = CurrentState->GetLinkToState(); bool bIsTargetStateInNestedState = false; auto IsTargetState = [TargetStateLink, &bIsTargetStateInNestedState](UStateTreeState& InCurrentState) { if (TargetStateLink.ID != InCurrentState.GetLinkToState().ID) { return EStateTreeVisitor::Continue; } else { bIsTargetStateInNestedState = true; return EStateTreeVisitor::Break; } }; VisitNestedHierachyIncludingLinks(EditorData.Get(), *CurrentState, IsTargetState); Self->bCachedIsTargetStateInNestedState = bIsTargetStateInNestedState; return bIsTargetStateInNestedState; };
314 Если (UE::StateTree::Editor::GbDisplayItemIds)
316   Вызывает StructBuilder.AddProperty(IDProperty.ToSharedRef())
320 Вызывает StructBuilder.AddProperty(TriggerProperty.ToSharedRef())
323 Вызывает StructBuilder.AddProperty(RequiredEventProperty.ToSharedRef()) .Visibility(MakeAttributeLambda([WeakSelf]() { if (const TSharedPtr<FStateTreeTransitionDetails> Self = WeakSelf.Pin()) { return (Self->GetTrigger() == EStateTreeTransitionTrigger::OnEvent) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }))
333 Объявляет — IDetailPropertyRow& DelegateDispatcherRow = StructBuilder.AddProperty(DelegateListener.ToSharedRef()) .Visibility(MakeAttributeLambda([WeakSelf]() { if (const TSharedPtr<FStateTreeTransitionDetails> Self = WeakSelf.Pin()) { return (Self->GetTrigger() == EStateTreeTransitionTrigger::OnDelegate) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }));
343 Объявляет — FGuid ID;
344 Вызывает UE::StateTree::PropertyHelpers::GetStructValue<FGuid>(IDProperty, ID)
345 Вызывает DelegateListener->SetInstanceMetaData(UE::PropertyBinding::MetaDataStructIDName, LexToString(ID))
348 Вызывает StructBuilder.AddProperty(StateProperty.ToSharedRef())
351 Вызывает StructBuilder.AddProperty(PriorityProperty.ToSharedRef()) .Visibility(MakeAttributeLambda(IsNotCompletionTransition))
355 Вызывает StructBuilder.AddProperty(DelayTransitionProperty.ToSharedRef()) .Visibility(MakeAttributeLambda(IsNotCompletionTransition))
357 Вызывает StructBuilder.AddProperty(DelayDurationProperty.ToSharedRef()) .Visibility(MakeAttributeLambda(IsNotCompletionTransition))
359 Вызывает StructBuilder.AddProperty(DelayRandomVarianceProperty.ToSharedRef()) .Visibility(MakeAttributeLambda(IsNotCompletionTransition))
363 Объявляет — auto IsTransitionReactiviationSchemaEditable = [WeakEditorData]() { bool bAllowed = false; if (TStrongObjectPtr<UStateTreeEditorData> EditorData = WeakEditorData.Pin()) { UStateTree* StateTree = EditorData->GetOuterUStateTree(); bAllowed = EnumHasAnyFlags(EditorData->EditorSchema->GetTransitionEditingRules(EditorData.Get()), EStateTreeTransitionEditingRules::AllowReactivation); } return bAllowed ? EVisibility::Visible : EVisibility::Collapsed; };
374 Вызывает StructBuilder.AddProperty(TransitionReactivateProperty.ToSharedRef()) .EditCondition(MakeAttributeLambda(IsInNestedState), FOnBooleanValueChanged()) .Visibility(MakeAttributeLambda(IsTransitionReactiviationSchemaEditable))
379 Объявляет — IDetailPropertyRow& ConditionsRow = StructBuilder.AddProperty(ConditionsProperty.ToSharedRef());
380 Вызывает ConditionsRow.ShouldAutoExpand(true)
382 Объявляет — constexpr bool bShowChildren = true;
383 Операция — ConditionsRow.CustomWidget(bShowChildren) .RowTag(ConditionsProperty->GetProperty()->GetFName()) .WholeRowContent() [ SNew(SHorizontalBox) // Condition text +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(ConditionsProperty->GetPropertyDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] // Conditions button +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SBox) .Padding(FMargin(0, 0, 3, 0)) [ UE::StateTreeEditor::EditorNodeUtils::CreateAddNodePickerComboButton( LOCTEXT("TransitionConditionAddTooltip", "Add new Transition Condition"), UE::StateTree::Colors::Grey, ConditionsProperty, PropUtils.ToSharedRef()) ] ] ]
```

<a id="sym-748031"></a>

## FStateTreeTransitionDetails::CustomizeChildren::__anone47cdf2e0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 262 · function

```
FStateTreeTransitionDetails::CustomizeChildren::__anone47cdf2e0202()
```

Лямбда AST · строки 262–268

```
261 Захват лямбды — [WeakSelf]
263 Если (const TSharedPtr<FStateTreeTransitionDetails> Self = WeakSelf.Pin())
265   Возвращает !EnumHasAnyFlags(Self->GetTrigger(), EStateTreeTransitionTrigger::OnStateCompleted) ? EVisibility::Visible : EVisibility::Collapsed
267 Возвращает EVisibility::Collapsed
```

<a id="sym-748032"></a>

## FStateTreeTransitionDetails::CustomizeChildren::__anone47cdf2e0302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 270 · function

```
FStateTreeTransitionDetails::CustomizeChildren::__anone47cdf2e0302()
```

Лямбда AST · строки 270–312

```
269 Захват лямбды — [WeakSelf, WeakOwningState, WeakEditorData]
271 Объявляет — const TSharedPtr<FStateTreeTransitionDetails> Self = WeakSelf.Pin();
272 Объявляет — TStrongObjectPtr<UStateTreeState> OwningState = WeakOwningState.Pin();
273 Объявляет — TStrongObjectPtr<UStateTreeEditorData> EditorData = WeakEditorData.Pin();
275 Если (!Self || !OwningState || !EditorData)
277   Возвращает false
281 Объявляет — FStateTreeStateLink TargetStateLink = Self->GetTargetState();
282 Если (Self->CachedLastTargetState.ID == TargetStateLink.ID)
284   Возвращает Self->bCachedIsTargetStateInNestedState
286 Иначе
288   Записывает в Self->CachedLastTargetState значение TargetStateLink
291 Объявляет — UStateTree* StateTree = EditorData->GetOuterUStateTree();
292 Объявляет — UStateTreeState* CurrentState = OwningState.Get();
293 Объявляет — FStateTreeStateLink CurrentStateLink = CurrentState->GetLinkToState();
295 Объявляет — bool bIsTargetStateInNestedState = false;
296 Объявляет — auto IsTargetState = [TargetStateLink, &bIsTargetStateInNestedState](UStateTreeState& InCurrentState) { if (TargetStateLink.ID != InCurrentState.GetLinkToState().ID) { return EStateTreeVisitor::Continue; } else { bIsTargetStateInNestedState = true; return EStateTreeVisitor::Break; } };
308 Вызывает VisitNestedHierachyIncludingLinks(EditorData.Get(), *CurrentState, IsTargetState)
310 Записывает в Self->bCachedIsTargetStateInNestedState значение bIsTargetStateInNestedState
311 Возвращает bIsTargetStateInNestedState
```

<a id="sym-748033"></a>

## FStateTreeTransitionDetails::CustomizeChildren::__anone47cdf2e0302::__anone47cdf2e0402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 297 · function

```
FStateTreeTransitionDetails::CustomizeChildren::__anone47cdf2e0302::__anone47cdf2e0402(UStateTreeState& InCurrentState)
```

Лямбда AST · строки 297–307

```
296 Захват лямбды — [TargetStateLink, &bIsTargetStateInNestedState]
298 Если (TargetStateLink.ID != InCurrentState.GetLinkToState().ID)
300   Возвращает EStateTreeVisitor::Continue
302 Иначе
304   Записывает в bIsTargetStateInNestedState значение true
305   Возвращает EStateTreeVisitor::Break
```

<a id="sym-748034"></a>

## FStateTreeTransitionDetails::CustomizeChildren::__anone47cdf2e0502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 325 · function

```
FStateTreeTransitionDetails::CustomizeChildren::__anone47cdf2e0502()
```

Лямбда AST · строки 325–331

```
324 Захват лямбды — [WeakSelf]
326 Если (const TSharedPtr<FStateTreeTransitionDetails> Self = WeakSelf.Pin())
328   Возвращает (Self->GetTrigger() == EStateTreeTransitionTrigger::OnEvent) ? EVisibility::Visible : EVisibility::Collapsed
330 Возвращает EVisibility::Collapsed
```

<a id="sym-748035"></a>

## FStateTreeTransitionDetails::CustomizeChildren::__anone47cdf2e0602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 335 · function

```
FStateTreeTransitionDetails::CustomizeChildren::__anone47cdf2e0602()
```

Лямбда AST · строки 335–341

```
334 Захват лямбды — [WeakSelf]
336 Если (const TSharedPtr<FStateTreeTransitionDetails> Self = WeakSelf.Pin())
338   Возвращает (Self->GetTrigger() == EStateTreeTransitionTrigger::OnDelegate) ? EVisibility::Visible : EVisibility::Collapsed
340 Возвращает EVisibility::Collapsed
```

<a id="sym-748036"></a>

## FStateTreeTransitionDetails::CustomizeChildren::__anone47cdf2e0702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 364 · function

```
FStateTreeTransitionDetails::CustomizeChildren::__anone47cdf2e0702()
```

Лямбда AST · строки 364–373

```
363 Захват лямбды — [WeakEditorData]
365 Объявляет — bool bAllowed = false;
366 Если (TStrongObjectPtr<UStateTreeEditorData> EditorData = WeakEditorData.Pin())
368   Объявляет — UStateTree* StateTree = EditorData->GetOuterUStateTree();
369   Записывает в bAllowed значение EnumHasAnyFlags(EditorData->EditorSchema->GetTransitionEditingRules(EditorData.Get()), EStateTreeTransitionEditingRules::AllowReactivation)
372 Возвращает bAllowed ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748037"></a>

## FStateTreeTransitionDetails::GetContentRowColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 418 · function

```
FSlateColor FStateTreeTransitionDetails::GetContentRowColor() const
```

AST · строки 418–423

```
420 Возвращает UE::StateTreeEditor::DebuggerExtensions::IsTransitionEnabled(StructProperty) ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()
```

<a id="sym-748038"></a>

## FStateTreeTransitionDetails::OnRowMouseDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 425 · function

```
FReply FStateTreeTransitionDetails::OnRowMouseDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 425–432

```
427 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
429   Возвращает FReply::Handled()
431 Возвращает FReply::Unhandled()
```

<a id="sym-748039"></a>

## FStateTreeTransitionDetails::OnRowMouseUp

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 434 · function

```
FReply FStateTreeTransitionDetails::OnRowMouseUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 434–450

```
436 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
438   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
439   Вызывает FSlateApplication::Get().PushMenu( RowBorder.ToSharedRef(), WidgetPath, GenerateOptionsMenu(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
446   Возвращает FReply::Handled()
449 Возвращает FReply::Unhandled()
```

<a id="sym-748040"></a>

## FStateTreeTransitionDetails::GenerateOptionsMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 452 · function

```
TSharedRef<SWidget> FStateTreeTransitionDetails::GenerateOptionsMenu()
```

AST · строки 452–524

```
454 Объявляет — FMenuBuilder MenuBuilder(/*ShouldCloseWindowAfterMenuSelection*/true, /*CommandList*/nullptr);
456 Вызывает MenuBuilder.BeginSection(FName("Edit"), LOCTEXT("Edit", "Edit"))
459 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyItem", "Copy"), LOCTEXT("CopyItemTooltip", "Copy this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeTransitionDetails::OnCopyTransition), FCanExecuteAction() ))
469 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyAllItems", "Copy all"), LOCTEXT("CopyAllItemsTooltip", "Copy all items"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeTransitionDetails::OnCopyAllTransitions), FCanExecuteAction() ))
479 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PasteItem", "Paste"), LOCTEXT("PasteItemTooltip", "Paste into this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeTransitionDetails::OnPasteTransitions), FCanExecuteAction() ))
489 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateItem", "Duplicate"), LOCTEXT("DuplicateItemTooltip", "Duplicate this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Duplicate"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeTransitionDetails::OnDuplicateTransition), FCanExecuteAction() ))
499 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteItem", "Delete"), LOCTEXT("DeleteItemTooltip", "Delete this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeTransitionDetails::OnDeleteTransition), FCanExecuteAction() ))
509 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteAllItems", "Delete all"), LOCTEXT("DeleteAllItemsTooltip", "Delete all items"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction( FExecuteAction::CreateSP(this, &FStateTreeTransitionDetails::OnDeleteAllTransitions), FCanExecuteAction() ))
518 Вызывает MenuBuilder.EndSection()
521 Вызывает UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems(MenuBuilder, StructProperty, StateTreeViewModel)
523 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-748041"></a>

## FStateTreeTransitionDetails::OnDeleteTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 526 · function

```
void FStateTreeTransitionDetails::OnDeleteTransition() const
```

AST · строки 526–544

```
528 Объявляет — const int32 Index = StructProperty->GetArrayIndex();
529 Если (const TSharedPtr<IPropertyHandle> ParentHandle = StructProperty->GetParentHandle())
531   Если (const TSharedPtr<IPropertyHandleArray> ArrayHandle = ParentHandle->AsArray())
533     Если (UStateTreeEditorData* EditorData = GetEditorData())
535       Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteTransition", "Delete Transition"));
536       Вызывает EditorData->Modify()
538       Вызывает ArrayHandle->DeleteItem(Index)
540       Вызывает EditorData->RemoveInvalidBindings()
```

<a id="sym-748042"></a>

## FStateTreeTransitionDetails::OnDeleteAllTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 546 · function

```
void FStateTreeTransitionDetails::OnDeleteAllTransitions() const
```

AST · строки 546–563

```
548 Если (const TSharedPtr<IPropertyHandle> ParentHandle = StructProperty->GetParentHandle())
550   Если (const TSharedPtr<IPropertyHandleArray> ArrayHandle = ParentHandle->AsArray())
552     Если (UStateTreeEditorData* EditorData = GetEditorData())
554       Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteAllTransitions", "Delete All Transitions"));
555       Вызывает EditorData->Modify()
557       Вызывает ArrayHandle->EmptyArray()
559       Вызывает EditorData->RemoveInvalidBindings()
```

<a id="sym-748043"></a>

## FStateTreeTransitionDetails::OnDuplicateTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 565 · function

```
void FStateTreeTransitionDetails::OnDuplicateTransition() const
```

AST · строки 565–629

```
567 Объявляет — TArray<UObject*> OuterObjects;
568 Вызывает StructProperty->GetOuterObjects(OuterObjects)
569 Если (OuterObjects.IsEmpty())
571   Завершает вызов без значения
574 Если (OuterObjects.Num() != 1)
577   Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
578   Записывает в NotificationInfo.Text значение LOCTEXT("NotSupportedByMultipleObjects", "Operation is not supported for multi-selected objects")
579   Записывает в NotificationInfo.ExpireDuration значение 5.0f
580   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
582   Завершает вызов без значения
585 Если (ParentArrayProperty)
587   Если (UStateTreeEditorData* EditorDataPtr = GetEditorData())
589     Объявляет — void* TransitionPtr = nullptr;
590     Если (StructProperty->GetValueData(TransitionPtr) == FPropertyAccess::Success)
592       Объявляет — UE::StateTreeEditor::FClipboardEditorData Clipboard;
593       Вызывает Clipboard.Append(EditorDataPtr, TConstArrayView<FStateTreeTransition>(static_cast<FStateTreeTransition*>(TransitionPtr), 1))
594       Вызывает Clipboard.ProcessBuffer(nullptr, EditorDataPtr, OuterObjects[0])
596       Если (!Clipboard.IsValid())
598         Завершает вызов без значения
601       Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateTransition", "Duplicate Transition"));
604       Вызывает EditorDataPtr->Modify()
606       Объявляет — const int32 Index = StructProperty->GetArrayIndex();
607       Вызывает ParentArrayProperty->Insert(Index)
609       Объявляет — TSharedPtr<IPropertyHandle> InsertedElementHandle = ParentArrayProperty->GetElement(Index);
610       Объявляет — void* InsertedTransitionPtr = nullptr;
611       Если (InsertedElementHandle->GetValueData(InsertedTransitionPtr) == FPropertyAccess::Success)
613         Записывает в *static_cast<FStateTreeTransition*>(InsertedTransitionPtr) значение MoveTemp(Clipboard.GetTransitionsInBuffer()[0])
615         Перебор — for (FStateTreePropertyPathBinding& Binding : Clipboard.GetBindingsInBuffer())
617           Вызывает EditorDataPtr->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Binding))
622       Если (PropUtils)
624         Вызывает PropUtils->ForceRefresh()
```

<a id="sym-748044"></a>

## FStateTreeTransitionDetails::GetTargetState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 631 · function

```
FStateTreeStateLink FStateTreeTransitionDetails::GetTargetState() const
```

AST · строки 631–644

```
633 Объявляет — FStateTreeStateLink StateValue;
634 Объявляет — FStateTreeStateLink* StateData;
635 Если (ensure(StateProperty.IsValid()))
638   Если (StateProperty->GetValueData((void*&)StateData) == FPropertyAccess::Success)
640     Записывает в StateValue значение *StateData
643 Возвращает StateValue
```

<a id="sym-748045"></a>

## FStateTreeTransitionDetails::GetTrigger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 646 · function

```
EStateTreeTransitionTrigger FStateTreeTransitionDetails::GetTrigger() const
```

AST · строки 646–654

```
648 Объявляет — EStateTreeTransitionTrigger TriggerValue = EStateTreeTransitionTrigger::None;
649 Если (ensure(TriggerProperty.IsValid()))
651   Вызывает TriggerProperty->GetValue((uint8&)TriggerValue)
653 Возвращает TriggerValue
```

<a id="sym-748046"></a>

## FStateTreeTransitionDetails::GetDelayTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 656 · function

```
bool FStateTreeTransitionDetails::GetDelayTransition() const
```

AST · строки 656–664

```
658 Объявляет — bool bDelayTransition = false;
659 Если (ensure(DelayTransitionProperty.IsValid()))
661   Вызывает DelayTransitionProperty->GetValue(bDelayTransition)
663 Возвращает bDelayTransition
```

<a id="sym-748047"></a>

## FStateTreeTransitionDetails::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 666 · function

```
FText FStateTreeTransitionDetails::GetDescription() const
```

AST · строки 666–677

```
668 Вызывает check(StateProperty)
670 Объявляет — const FStateTreeTransition* Transition = UE::StateTree::PropertyHelpers::GetStructPtr<FStateTreeTransition>(StructProperty);
671 Если (!Transition)
673   Возвращает LOCTEXT("MultipleSelected", "Multiple Selected")
676 Возвращает UE::StateTree::Editor::GetTransitionDesc(GetEditorData(), *Transition, EStateTreeNodeFormatting::RichText)
```

<a id="sym-748048"></a>

## FStateTreeTransitionDetails::OnCopyTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 679 · function

```
void FStateTreeTransitionDetails::OnCopyTransition() const
```

AST · строки 679–695

```
681 Объявляет — UStateTreeEditorData* EditorDataPtr = GetEditorData();
682 Если (!EditorDataPtr)
684   Завершает вызов без значения
687 Объявляет — void* TransitionAddress = nullptr;
688 Если (StructProperty->GetValueData(TransitionAddress) == FPropertyAccess::Success)
690   Объявляет — UE::StateTreeEditor::FClipboardEditorData Clipboard;
691   Вызывает Clipboard.Append(EditorDataPtr, TConstArrayView<FStateTreeTransition>(static_cast<FStateTreeTransition*>(TransitionAddress), 1))
693   Вызывает UE::StateTreeEditor::ExportTextAsClipboardEditorData(Clipboard)
```

<a id="sym-748049"></a>

## FStateTreeTransitionDetails::OnCopyAllTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 697 · function

```
void FStateTreeTransitionDetails::OnCopyAllTransitions() const
```

AST · строки 697–720

```
699 Объявляет — UStateTreeEditorData* EditorDataPtr = GetEditorData();
700 Если (!EditorDataPtr)
702   Завершает вызов без значения
705 Если (ParentArrayProperty)
707   Объявляет — void* TransitionArrayAddress = nullptr;
708   Если (ParentProperty->GetValueData(TransitionArrayAddress) == FPropertyAccess::Success)
710     Объявляет — UE::StateTreeEditor::FClipboardEditorData Clipboard;
711     Вызывает Clipboard.Append(EditorDataPtr, *static_cast<TArray<FStateTreeTransition>*>(TransitionArrayAddress))
713     Вызывает UE::StateTreeEditor::ExportTextAsClipboardEditorData(Clipboard)
716 Иначе
718   Вызывает OnCopyTransition()
```

<a id="sym-748050"></a>

## FStateTreeTransitionDetails::GetOwningStateTreeState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 722 · function

```
UStateTreeState * FStateTreeTransitionDetails::GetOwningStateTreeState() const
```

AST · строки 722–735

```
724 Объявляет — TArray<UObject*> OuterObjects;
725 Вызывает StructProperty->GetOuterObjects(OuterObjects)
726 Перебор — for (UObject* Outer : OuterObjects)
728   Если (UStateTreeState* OuterStateTreeState = Cast<UStateTreeState>(Outer))
730     Возвращает OuterStateTreeState
734 Возвращает nullptr
```

<a id="sym-748051"></a>

## FStateTreeTransitionDetails::GetEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 737 · function

```
UStateTreeEditorData * FStateTreeTransitionDetails::GetEditorData() const
```

AST · строки 737–754

```
739 Объявляет — TArray<UObject*> OuterObjects;
740 Вызывает StructProperty->GetOuterObjects(OuterObjects)
741 Перебор — for (UObject* Outer : OuterObjects)
743   Объявляет — UStateTreeEditorData* OuterEditorData = Cast<UStateTreeEditorData>(Outer);
744   Если (OuterEditorData == nullptr)
746     Записывает в OuterEditorData значение Outer->GetTypedOuter<UStateTreeEditorData>()
748   Если (OuterEditorData)
750     Возвращает OuterEditorData
753 Возвращает nullptr
```

<a id="sym-748052"></a>

## FStateTreeTransitionDetails::OnPasteTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.cpp, строка 756 · function

```
void FStateTreeTransitionDetails::OnPasteTransitions() const
```

AST · строки 756–919

```
758 Объявляет — using namespace UE::StateTreeEditor;
760 Объявляет — TArray<UObject*> OuterObjects;
761 Вызывает StructProperty->GetOuterObjects(OuterObjects)
762 Если (OuterObjects.IsEmpty())
764   Завершает вызов без значения
767 Объявляет — UStateTreeEditorData* EditorDataPtr = GetEditorData();
768 Если (!EditorDataPtr)
770   Завершает вызов без значения
774 Объявляет — TArray<FClipboardEditorData, TInlineAllocator<2>> ClipboardTransitions;
775 Вызывает ClipboardTransitions.AddDefaulted(OuterObjects.Num())
777 Цикл — for (int32 Idx = 0; Idx < OuterObjects.Num(); ++Idx)
779   Объявляет — const bool bSuccess = ImportTextAsClipboardEditorData (TBaseStructure<FStateTreeTransition>::Get(), EditorDataPtr, OuterObjects[Idx], ClipboardTransitions[Idx]);
785   Если (!bSuccess)
787     Завершает вызов без значения
792 Цикл — for (int32 Idx = 0; Idx < ClipboardTransitions.Num() - 1; ++Idx)
794   Вызывает check(ClipboardTransitions[Idx].GetTransitionsInBuffer().Num() == ClipboardTransitions[Idx + 1].GetTransitionsInBuffer().Num())
797 Объявляет — int32 NumTransitionsInBuffer = ClipboardTransitions[0].GetTransitionsInBuffer().Num();
799 Если (NumTransitionsInBuffer == 0)
801   Завершает вызов без значения
804 Если (!ParentArrayProperty.IsValid() && NumTransitionsInBuffer != 1)
807   Завершает вызов без значения
810 Если (OuterObjects.Num() != 1 && NumTransitionsInBuffer != 1)
814   Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
815   Записывает в NotificationInfo.Text значение LOCTEXT("NotSupportedByMultipleObjects", "Operation is not supported for multi-selected objects")
816   Записывает в NotificationInfo.ExpireDuration значение 5.0f
817   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
819   Завершает вызов без значения
823 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteTransition", "Paste Transition"));
825 Вызывает EditorDataPtr->Modify()
826 Вызывает StructProperty->NotifyPreChange()
828 Если (ParentArrayProperty)
831   Объявляет — const int32 StructIndex = StructProperty->GetIndexInArray();
832   Вызывает check(StructIndex != INDEX_NONE)
834   Объявляет — uint32 NumArrayElements = 0;
835   Вызывает ParentArrayProperty->GetNumElements(NumArrayElements)
836   Вызывает check(NumArrayElements > 0)
840   Объявляет — const int32 IndexToInsert = StructIndex + 1;
841   Объявляет — const int32 NumElementsToAddOrInsert = ClipboardTransitions[0].GetTransitionsInBuffer().Num() - 1;
843   Объявляет — int32 Cnt = 0;
844   Если (IndexToInsert == NumArrayElements)
846     Цикл с условием — while (Cnt++ < NumElementsToAddOrInsert)
848       Объявляет — FPropertyHandleItemAddResult Result = ParentArrayProperty->AddItem();
849       Если (Result.GetAccessResult() != FPropertyAccess::Success)
851         Завершает вызов без значения
855   Иначе
857     Цикл с условием — while (Cnt++ < NumElementsToAddOrInsert)
859       Объявляет — FPropertyAccess::Result Result = ParentArrayProperty->Insert(IndexToInsert);
860       Если (Result != FPropertyAccess::Success)
862         Завершает вызов без значения
867   Объявляет — TArray<void*> RawDatasArray;
868   Вызывает ParentProperty->AccessRawData(RawDatasArray)
869   Вызывает check(RawDatasArray.Num() == OuterObjects.Num())
871   Цикл — for (int32 ObjIdx = 0; ObjIdx < OuterObjects.Num(); ++ObjIdx)
873     Если (TArray<FStateTreeTransition>* TransitionsPtr = static_cast<TArray<FStateTreeTransition>*>(RawDatasArray[ObjIdx]))
875       Объявляет — TArrayView<FStateTreeTransition> TransitionsClipboardBuffer = ClipboardTransitions[ObjIdx].GetTransitionsInBuffer();
876       Объявляет — TArray<FStateTreeTransition>& TransitionsToPasteInto = *TransitionsPtr;
878       Цикл — for (int32 Idx = 0; Idx < TransitionsClipboardBuffer.Num(); ++Idx)
880         Записывает в TransitionsToPasteInto[Idx + StructIndex] значение MoveTemp(TransitionsClipboardBuffer[Idx])
883       Перебор — for (FStateTreePropertyPathBinding& Binding : ClipboardTransitions[ObjIdx].GetBindingsInBuffer())
885         Вызывает EditorDataPtr->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Binding))
890 Иначе
893   Объявляет — TArray<void*> RawDatas;
894   Вызывает StructProperty->AccessRawData(RawDatas)
895   Вызывает check(RawDatas.Num() == OuterObjects.Num())
897   Цикл — for (int32 Idx = 0; Idx < RawDatas.Num(); ++Idx)
899     Если (FStateTreeTransition* CurrentTransition = static_cast<FStateTreeTransition*>(RawDatas[Idx]))
901       Записывает в *CurrentTransition значение MoveTemp(ClipboardTransitions[Idx].GetTransitionsInBuffer()[0])
903       Перебор — for (FStateTreePropertyPathBinding& Binding : ClipboardTransitions[Idx].GetBindingsInBuffer())
905         Вызывает EditorDataPtr->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Binding))
911 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
912 Вызывает StructProperty->NotifyFinishedChangingProperties()
915 Если (PropUtils)
917   Вызывает PropUtils->ForceRefresh()
```

<a id="sym-748053"></a>

## FStateTreeTransitionDetails::MakeInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 29 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStateTreeTransitionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0749.md#sym-748025)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-748054"></a>

## FStateTreeTransitionDetails::CustomizeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 32 · prototype

```
void FStateTreeTransitionDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0749.md#sym-748026)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-748055"></a>

## FStateTreeTransitionDetails::CustomizeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 33 · prototype

```
void FStateTreeTransitionDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0749.md#sym-748030)

<a id="sym-748056"></a>

## FStateTreeTransitionDetails::GetOwningStateTreeState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 37 · prototype

```
UStateTreeState * FStateTreeTransitionDetails::GetOwningStateTreeState() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748050)

<a id="sym-748057"></a>

## FStateTreeTransitionDetails::GetEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 38 · prototype

```
UStateTreeEditorData * FStateTreeTransitionDetails::GetEditorData() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748051)

<a id="sym-748058"></a>

## FStateTreeTransitionDetails::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 40 · prototype

```
FText FStateTreeTransitionDetails::GetDescription() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748047)

<a id="sym-748059"></a>

## FStateTreeTransitionDetails::GetTargetState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 42 · prototype

```
FStateTreeStateLink FStateTreeTransitionDetails::GetTargetState() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748044)

<a id="sym-748060"></a>

## FStateTreeTransitionDetails::GetTrigger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 43 · prototype

```
EStateTreeTransitionTrigger FStateTreeTransitionDetails::GetTrigger() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748045)

<a id="sym-748061"></a>

## FStateTreeTransitionDetails::GetDelayTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 44 · prototype

```
bool FStateTreeTransitionDetails::GetDelayTransition() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748046)

<a id="sym-748062"></a>

## FStateTreeTransitionDetails::OnCopyTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 46 · prototype

```
void FStateTreeTransitionDetails::OnCopyTransition() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748048)

<a id="sym-748063"></a>

## FStateTreeTransitionDetails::OnCopyAllTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 47 · prototype

```
void FStateTreeTransitionDetails::OnCopyAllTransitions() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748049)

<a id="sym-748064"></a>

## FStateTreeTransitionDetails::OnPasteTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 49 · prototype

```
void FStateTreeTransitionDetails::OnPasteTransitions() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748052)

<a id="sym-748065"></a>

## FStateTreeTransitionDetails::GetContentRowColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 51 · prototype

```
FSlateColor FStateTreeTransitionDetails::GetContentRowColor() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748037)

<a id="sym-748066"></a>

## FStateTreeTransitionDetails::OnRowMouseDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 53 · prototype

```
FReply FStateTreeTransitionDetails::OnRowMouseDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0749.md#sym-748038)

<a id="sym-748067"></a>

## FStateTreeTransitionDetails::OnRowMouseUp

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 54 · prototype

```
FReply FStateTreeTransitionDetails::OnRowMouseUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0749.md#sym-748039)

<a id="sym-748068"></a>

## FStateTreeTransitionDetails::GenerateOptionsMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 55 · prototype

```
TSharedRef<SWidget> FStateTreeTransitionDetails::GenerateOptionsMenu()
```

[Разбор связанной реализации](symbols-0749.md#sym-748040)

<a id="sym-748069"></a>

## FStateTreeTransitionDetails::OnDeleteTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 56 · prototype

```
void FStateTreeTransitionDetails::OnDeleteTransition() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748041)

<a id="sym-748070"></a>

## FStateTreeTransitionDetails::OnDeleteAllTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 57 · prototype

```
void FStateTreeTransitionDetails::OnDeleteAllTransitions() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748042)

<a id="sym-748071"></a>

## FStateTreeTransitionDetails::OnDuplicateTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/StateTreeTransitionDetails.h, строка 58 · prototype

```
void FStateTreeTransitionDetails::OnDuplicateTransition() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748043)

<a id="sym-748072"></a>

## UE::StateTree::Editor::SAddTransitionMenu::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SAddTransitionMenu.cpp, строка 21 · function

```
void UE::StateTree::Editor::SAddTransitionMenu::Construct(const FArguments & InArgs)
```

AST · строки 21–36

```
23 Записывает в WeakOwnerState значение InArgs._OwnerState
24 Записывает в WeakViewModel значение InArgs._ViewModel
26 Если (TSharedPtr<FStateTreeViewModel> ViewModel = WeakViewModel.Pin())
28   Вызывает SCompactTreeEditorView::Construct( SCompactTreeEditorView::FArguments() .SelectionMode(ESelectionMode::Single) .StateTreeEditorData(ViewModel->GetStateTreeEditorData()) .SelectableStatesOnly(true) .OnSelectionChanged(SCompactTreeView::FOnSelectionChanged::CreateSP(this, &SAddTransitionMenu::CreateStateTransitionWithDefaultTrigger)) )
```

<a id="sym-748073"></a>

## UE::StateTree::Editor::SAddTransitionMenu::GenerateStateItemRowInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SAddTransitionMenu.cpp, строка 38 · function

```
TSharedRef<STableRow<TSharedPtr<SCompactTreeView::FStateItem>>> UE::StateTree::Editor::SAddTransitionMenu::GenerateStateItemRowInternal(TSharedPtr<FStateItem> Item,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<SHorizontalBox> Container)
```

AST · строки 38–59

```
43 Объявляет — TSharedRef<STableRow<TSharedPtr<FStateItem>>> Row = SCompactTreeEditorView::GenerateStateItemRowInternal(Item, OwnerTable, Container);
47 Операция — Container->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f, 2.f, 0.f)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.ChevronRight")) .ColorAndOpacity(FStyleColors::Foreground) ]
57 Вызывает Row->SetOnMouseEnter(FNoReplyPointerEventHandler::CreateSP(this, &SAddTransitionMenu::HandleOnMouseEnterStateRow, Item->StateID))
58 Возвращает Row
```

<a id="sym-748074"></a>

## UE::StateTree::Editor::SAddTransitionMenu::AddTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SAddTransitionMenu.cpp, строка 61 · function

```
void UE::StateTree::Editor::SAddTransitionMenu::AddTransition(TWeakPtr<FStateTreeViewModel> InViewModel,TWeakObjectPtr<UStateTreeState> InWeakOwnerState,TNotNull<UStateTreeState * > TargetState,EStateTreeTransitionTrigger Trigger)
```

AST · строки 61–75

```
66 Объявляет — TSharedPtr<FStateTreeViewModel> ViewModel = InViewModel.Pin();
67 Объявляет — UStateTreeState* OwnerState = InWeakOwnerState.Get();
68 Если (!ViewModel || !OwnerState)
70   Завершает вызов без значения
73 Вызывает ViewModel->AddTransition(OwnerState, Trigger, EStateTreeTransitionType::GotoState, TargetState)
74 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-748075"></a>

## UE::StateTree::Editor::SAddTransitionMenu::CreateStateTransitionWithDefaultTrigger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SAddTransitionMenu.cpp, строка 77 · function

```
void UE::StateTree::Editor::SAddTransitionMenu::CreateStateTransitionWithDefaultTrigger(TConstArrayView<FGuid> SelectedStateIDs) const
```

AST · строки 77–92

```
79 Если (SelectedStateIDs.IsEmpty())
81   Завершает вызов без значения
84 Если (TSharedPtr<FStateTreeViewModel> ViewModel = WeakViewModel.Pin())
86   Если (UStateTreeState* State = ViewModel->GetMutableStateByID(SelectedStateIDs[0]))
88     Объявляет — const FStateTreeTransition DefaultTransition;
89     Вызывает SAddTransitionMenu::AddTransition(ViewModel, WeakOwnerState, State, DefaultTransition.Trigger)
```

<a id="sym-748076"></a>

## UE::StateTree::Editor::SAddTransitionMenu::HandleOnMouseEnterStateRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SAddTransitionMenu.cpp, строка 94 · function

```
void UE::StateTree::Editor::SAddTransitionMenu::HandleOnMouseEnterStateRow(const FGeometry & MyGeometry,const FPointerEvent &,const FGuid InStateID)
```

AST · строки 94–149

```
96 Если (!ensure(InStateID.IsValid()))
98   Завершает вызов без значения
102 Объявляет — static const TArray<EStateTreeTransitionTrigger> Triggers = { EStateTreeTransitionTrigger::OnStateCompleted, EStateTreeTransitionTrigger::OnStateSucceeded, EStateTreeTransitionTrigger::OnStateFailed, EStateTreeTransitionTrigger::OnTick, EStateTreeTransitionTrigger::OnEvent, EStateTreeTransitionTrigger::OnDelegate, };
112 Объявляет — FMenuBuilder TransitionTriggerSubMenuBuilder(/*bCloseAfterSelection=*/ true, nullptr);
113 Перебор — for (const EStateTreeTransitionTrigger Trigger : Triggers)
115   Объявляет — auto CreateStateTransitionWithTrigger = [InStateID , WeakViewModel = WeakViewModel , WeakOwnerState = WeakOwnerState , Trigger]() { if (TSharedPtr<FStateTreeViewModel> ViewModel = WeakViewModel.Pin()) { if (UStateTreeState* State = ViewModel->GetMutableStateByID(InStateID)) { SAddTransitionMenu::AddTransition(ViewModel, WeakOwnerState, State, Trigger); } } };
129   Вызывает TransitionTriggerSubMenuBuilder.AddMenuEntry( UEnum::GetDisplayValueAsText(Trigger), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda(CreateStateTransitionWithTrigger)))
137 Объявляет — const FGeometry& PickerGeometry = GetCachedGeometry();
138 Объявляет — const FVector2D MenuPosition( PickerGeometry.GetAbsolutePosition().X + PickerGeometry.GetAbsoluteSize().X, MyGeometry.GetAbsolutePosition().Y);
142 Объявляет — TSharedPtr<IMenu> NewMenu = FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), TransitionTriggerSubMenuBuilder.MakeWidget(), MenuPosition, FPopupTransitionEffect(FPopupTransitionEffect::SubMenu), /*bFocusImmediately=*/ false);
```

<a id="sym-748077"></a>

## UE::StateTree::Editor::SAddTransitionMenu::HandleOnMouseEnterStateRow::__anon408b6dce0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SAddTransitionMenu.cpp, строка 119 · function

```
UE::StateTree::Editor::SAddTransitionMenu::HandleOnMouseEnterStateRow::__anon408b6dce0102()
```

Лямбда AST · строки 119–127

```
115 Захват лямбды — [InStateID , WeakViewModel = WeakViewModel , WeakOwnerState = WeakOwnerState , Trigger]
120 Если (TSharedPtr<FStateTreeViewModel> ViewModel = WeakViewModel.Pin())
122   Если (UStateTreeState* State = ViewModel->GetMutableStateByID(InStateID))
124     Вызывает SAddTransitionMenu::AddTransition(ViewModel, WeakOwnerState, State, Trigger)
```

<a id="sym-748078"></a>

## UE::StateTree::Editor::SAddTransitionMenu::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SAddTransitionMenu.h, строка 28 · function

```
UE::StateTree::Editor::SAddTransitionMenu::SLATE_BEGIN_ARGS(SAddTransitionMenu)
```

AST · строки 28–31

```
29 Инициализирует — : _OwnerState(nullptr) , _ViewModel(nullptr)
31 Пустое тело функции.
```

<a id="sym-748079"></a>

## UE::StateTree::Editor::SAddTransitionMenu::SLATE_ARGUMENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SAddTransitionMenu.h, строка 32 · prototype

```
UE::StateTree::Editor::SAddTransitionMenu::SLATE_ARGUMENT(UStateTreeState *,OwnerState)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-748080"></a>

## UE::StateTree::Editor::SAddTransitionMenu::GenerateStateItemRowInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SAddTransitionMenu.h, строка 41 · prototype

```
TSharedRef<STableRow<TSharedPtr<FStateItem>>> UE::StateTree::Editor::SAddTransitionMenu::GenerateStateItemRowInternal(TSharedPtr<FStateItem> Item,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<SHorizontalBox> Container)
```

Комментарий исходника

```
~ Begin SCompactTreeView Interface
```

<a id="sym-748081"></a>

## UE::StateTree::Editor::SAddTransitionMenu::AddTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SAddTransitionMenu.h, строка 50 · prototype

```
void UE::StateTree::Editor::SAddTransitionMenu::AddTransition(TWeakPtr<FStateTreeViewModel> InViewModel,TWeakObjectPtr<UStateTreeState> InWeakOwnerState,TNotNull<UStateTreeState * > TargetState,EStateTreeTransitionTrigger Trigger)
```

[Разбор связанной реализации](symbols-0749.md#sym-748074)

Комментарий исходника

```
Adds a GotoState transition from OwnerState to TargetState with the given trigger, then dismisses all menus.
```

<a id="sym-748082"></a>

## UE::StateTree::Editor::SAddTransitionMenu::CreateStateTransitionWithDefaultTrigger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SAddTransitionMenu.h, строка 56 · prototype

```
void UE::StateTree::Editor::SAddTransitionMenu::CreateStateTransitionWithDefaultTrigger(TConstArrayView<FGuid> SelectedStateIDs) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748075)

Комментарий исходника

```
When the user clicks a state row directly, add a transition with the default trigger.
```

<a id="sym-748083"></a>

## UE::StateTree::Editor::SAddTransitionMenu::HandleOnMouseEnterStateRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SAddTransitionMenu.h, строка 59 · prototype

```
void UE::StateTree::Editor::SAddTransitionMenu::HandleOnMouseEnterStateRow(const FGeometry & MyGeometry,const FPointerEvent &,const FGuid InStateID)
```

[Разбор связанной реализации](symbols-0749.md#sym-748076)

Комментарий исходника

```
Callback for when the main state selector row has mouse entry, Spawn submenu on hover.
```

<a id="sym-748084"></a>

## UE::StateTree::Editor::CompactTreeView::FStateItemLinkData::GetBorderColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 19 · function

```
FSlateColor UE::StateTree::Editor::CompactTreeView::FStateItemLinkData::GetBorderColor() const
```

Границы Ctags · строки 19–30

```
21 Если (LinkState == LinkState_None)
23   Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
26 Объявляет — static const FName NAME_LinkingIn = "Colors.StateLinkingIn";
27 Объявляет — static const FName NAME_StateLinkedOut = "Colors.StateLinkedOut";
28 Объявляет — const FName ColorName = (LinkState & LinkState_LinkingIn) != 0 ? NAME_LinkingIn : NAME_StateLinkedOut;
29 Возвращает FStateTreeEditorStyle::Get().GetColor(ColorName)
```

<a id="sym-748085"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 32 · function

```
void UE::StateTree::Editor::SCompactTreeEditorView::Construct(const FArguments & InArgs,const TSharedPtr<FStateTreeViewModel> & InViewModel)
```

AST · строки 32–56

```
34 Записывает в StateTreeViewModel значение InViewModel
35 Записывает в WeakStateTreeEditorData значение InArgs._StateTreeEditorData
36 Записывает в bSubtreesOnly значение InArgs._SubtreesOnly
37 Записывает в bSelectableStatesOnly значение InArgs._SelectableStatesOnly
38 Записывает в bShowLinkedStates значение InArgs._ShowLinkedStates
40 Объявляет — const UStateTree* StateTreeAsset = InViewModel ? InViewModel->GetStateTree() : InArgs._StateTreeEditorData ? InArgs._StateTreeEditorData->GetTypedOuter<UStateTree>() : nullptr;
46 Если (ensureMsgf(StateTreeAsset != nullptr , TEXT("Expecting either a valid StateTreeViewModel or StateTreeEditorData to construct the view")))
49   Вызывает SCompactTreeView::Construct( SCompactTreeView::FArguments() .SelectionMode(InArgs._SelectionMode) .OnSelectionChanged(InArgs._OnSelectionChanged) .OnContextMenuOpening(InArgs._OnContextMenuOpening) , StateTreeAsset)
```

<a id="sym-748086"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::CacheStatesInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 58 · function

```
void UE::StateTree::Editor::SCompactTreeEditorView::CacheStatesInternal()
```

AST · строки 58–67

```
60 Если (const UStateTreeEditorData* StateTreeEditorData = WeakStateTreeEditorData.Get())
62   Перебор — for (const UStateTreeState* SubTree : StateTreeEditorData->SubTrees)
64     Вызывает CacheState(RootItem, SubTree)
```

<a id="sym-748087"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::CacheState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 69 · function

```
void UE::StateTree::Editor::SCompactTreeEditorView::CacheState(TSharedPtr<FStateItem> ParentNode,const UStateTreeState * State)
```

AST · строки 69–132

```
71 Если (!State)
73   Завершает вызов без значения
75 Объявляет — const UStateTreeEditorData* StateTreeEditorData = WeakStateTreeEditorData.Get();
76 Если (!StateTreeEditorData)
78   Завершает вызов без значения
81 Объявляет — bool bShouldAdd = true;
82 Если (bSubtreesOnly && State->Type != EStateTreeStateType::Subtree)
85   Записывает в bShouldAdd значение false
88 Если (bSelectableStatesOnly && State->SelectionBehavior == EStateTreeStateSelectionBehavior::None)
91   Записывает в bShouldAdd значение false
94 Если (bShouldAdd)
96   Объявляет — const TSharedRef<FStateItem> StateItem = CreateStateItemInternal();
97   Объявляет — CompactTreeView::FStateItemLinkData& CustomData = StateItem->CustomData.GetMutable<CompactTreeView::FStateItemLinkData>();
98   Записывает в StateItem->Desc значение FText::FromName(State->Name)
99   Записывает в StateItem->TooltipText значение FText::FromString(State->Description)
100   Записывает в StateItem->StateID значение State->ID
101   Записывает в StateItem->bIsEnabled значение State->bEnabled
102   Записывает в CustomData.bIsSubTree значение State->Type == EStateTreeStateType::Subtree
103   Записывает в StateItem->Color значение FStateTreeStyle::Get().GetSlateColor("StateTree.CompactView.State")
104   Если (const FStateTreeEditorColor* FoundColor = StateTreeEditorData->FindColor(State->ColorRef))
106     Записывает в StateItem->Color значение FoundColor->Color
109   Записывает в StateItem->Icon значение FStateTreeEditorStyle::GetBrushForSelectionBehaviorType(State->SelectionBehavior, !State->Children.IsEmpty(), State->Type)
112   Если (State->Type == EStateTreeStateType::Linked)
114     Записывает в CustomData.bIsLinked значение true
115     Записывает в CustomData.LinkedDesc значение FText::FromName(State->LinkedSubtree.Name)
117   Иначе
117     Если (State->Type == EStateTreeStateType::LinkedAsset)
119       Записывает в CustomData.bIsLinked значение true
120       Записывает в CustomData.LinkedDesc значение FText::FromString(GetNameSafe(State->LinkedAsset.Get()))
123   Вызывает ParentNode->Children.Add(StateItem)
125   Записывает в ParentNode значение StateItem
128 Перебор — for (const UStateTreeState* ChildState : State->Children)
130   Вызывает CacheState(ParentNode, ChildState)
```

<a id="sym-748088"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::CreateStateItemInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 134 · function

```
TSharedRef<SCompactTreeView::FStateItem> UE::StateTree::Editor::SCompactTreeEditorView::CreateStateItemInternal() const
```

AST · строки 134–139

```
136 Объявляет — const TSharedRef<FStateItem> StateItem = MakeShared<FStateItem>();
137 Записывает в StateItem->CustomData значение TInstancedStruct<CompactTreeView::FStateItemLinkData>::Make({})
138 Возвращает StateItem
```

<a id="sym-748089"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::GenerateStateItemRowInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 141 · function

```
TSharedRef<STableRow<TSharedPtr<SCompactTreeView::FStateItem>>> UE::StateTree::Editor::SCompactTreeEditorView::GenerateStateItemRowInternal(TSharedPtr<FStateItem> Item,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<SHorizontalBox> Container)
```

AST · строки 141–196

```
146 Объявляет — using namespace CompactTreeView;
147 Объявляет — const FStateItemLinkData& LinkData = Item->CustomData.Get<FStateItemLinkData>();
150 Если (LinkData.bIsLinked)
153   Операция — Container->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f, 0.f) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.StateLinked")) ]
165   Операция — Container->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LinkData.LinkedDesc) ]
177 Возвращает SNew(STableRow<TSharedPtr<FStateItem>>, OwnerTable) .OnDragDetected(this, &SCompactTreeEditorView::HandleDragDetected) .OnDragLeave(this, &SCompactTreeEditorView::HandleDragLeave) .OnCanAcceptDrop(this, &SCompactTreeEditorView::HandleCanAcceptDrop) .OnAcceptDrop(this, &SCompactTreeEditorView::HandleAcceptDrop) [ SNew(SBorder) .BorderBackgroundColor_Lambda([Item] { if (const FStateItem* StateItem = Item.Get()) { return StateItem->CustomData.Get<FStateItemLinkData>().GetBorderColor(); } return FSlateColor(FLinearColor::Transparent); }) [ Container ] ]
```

<a id="sym-748090"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::GenerateStateItemRowInternal::__anon2cc6ef3e0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 185 · function

```
UE::StateTree::Editor::SCompactTreeEditorView::GenerateStateItemRowInternal::__anon2cc6ef3e0102
```

Лямбда AST · строки 185–191

```
184 Захват лямбды — [Item]
186 Если (const FStateItem* StateItem = Item.Get())
188   Возвращает StateItem->CustomData.Get<FStateItemLinkData>().GetBorderColor()
190 Возвращает FSlateColor(FLinearColor::Transparent)
```

<a id="sym-748091"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::OnSelectionChangedInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 198 · function

```
void UE::StateTree::Editor::SCompactTreeEditorView::OnSelectionChangedInternal(TConstArrayView<TSharedPtr<FStateItem>> SelectedStates)
```

AST · строки 198–238

```
200 Объявляет — using namespace CompactTreeView;
202 Если (bShowLinkedStates && StateTreeViewModel)
204   Вызывает ResetLinkedStates()
207   Объявляет — TArray<FGuid> LinkingIn;
208   Объявляет — TArray<FGuid> LinkedOut;
209   Перебор — for (const TSharedPtr<FStateItem>& StateItem : SelectedStates)
211     Вызывает StateTreeViewModel->GetLinkStates(StateItem->StateID, LinkingIn, LinkedOut)
216   Объявляет — TArray<TSharedPtr<FStateItem>> FoundStates;
217   Вызывает FoundStates.Reserve(LinkingIn.Num())
218   Вызывает FindStatesByIDRecursive(FilteredRootItem, LinkingIn, FoundStates)
220   Перебор — for (const TSharedPtr<FStateItem>& Item : FoundStates)
222     Вызывает PreviousLinkedStates.Add(Item)
223     Обновляет Item->CustomData.GetMutable<FStateItemLinkData>().LinkState операцией |= с FStateItemLinkData::LinkState_LinkingIn
227   Объявляет — TArray<TSharedPtr<FStateItem>> FoundStates;
228   Вызывает FoundStates.Reserve(LinkedOut.Num())
229   Вызывает FindStatesByIDRecursive(FilteredRootItem, LinkedOut, FoundStates)
231   Перебор — for (const TSharedPtr<FStateItem>& Item : FoundStates)
233     Вызывает PreviousLinkedStates.AddUnique(Item)
234     Обновляет Item->CustomData.GetMutable<FStateItemLinkData>().LinkState операцией |= с FStateItemLinkData::LinkState_LinkedOut
```

<a id="sym-748092"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::OnUpdatingFilteredRootInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 240 · function

```
void UE::StateTree::Editor::SCompactTreeEditorView::OnUpdatingFilteredRootInternal()
```

Передаёт управление ResetLinkedStates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает ResetLinkedStates()
```

<a id="sym-748093"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::Refresh

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 245 · function

```
void UE::StateTree::Editor::SCompactTreeEditorView::Refresh(const UStateTreeEditorData * NewStateTreeEditorData)
```

AST · строки 245–253

```
247 Если (NewStateTreeEditorData)
249   Записывает в WeakStateTreeEditorData значение NewStateTreeEditorData
252 Вызывает SCompactTreeView::Refresh()
```

<a id="sym-748094"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::ResetLinkedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 255 · function

```
void UE::StateTree::Editor::SCompactTreeEditorView::ResetLinkedStates()
```

AST · строки 255–267

```
257 Объявляет — using namespace CompactTreeView;
259 Перебор — for (TWeakPtr<FStateItem>& PreviousLinkedState : PreviousLinkedStates)
261   Если (const TSharedPtr<FStateItem> Pin = PreviousLinkedState.Pin())
263     Записывает в Pin->CustomData.GetMutable<FStateItemLinkData>().LinkState значение FStateItemLinkData::LinkState_None
266 Вызывает PreviousLinkedStates.Reset()
```

<a id="sym-748095"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::HandleDragDetected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 269 · function

```
FReply UE::StateTree::Editor::SCompactTreeEditorView::HandleDragDetected(const FGeometry &,const FPointerEvent &) const
```

AST · строки 269–272

```
271 Возвращает FReply::Handled().BeginDragDrop(FStateTreeSelectedDragDrop::New(StateTreeViewModel))
```

<a id="sym-748096"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::HandleDragLeave

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 274 · function

```
void UE::StateTree::Editor::SCompactTreeEditorView::HandleDragLeave(const FDragDropEvent & DragDropEvent) const
```

AST · строки 274–281

```
276 Объявляет — const TSharedPtr<FStateTreeSelectedDragDrop> DragDropOperation = DragDropEvent.GetOperationAs<FStateTreeSelectedDragDrop>();
277 Если (DragDropOperation.IsValid())
279   Вызывает DragDropOperation->SetCanDrop(false)
```

<a id="sym-748097"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::HandleCanAcceptDrop

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 283 · function

```
TOptional<EItemDropZone> UE::StateTree::Editor::SCompactTreeEditorView::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FStateItem> TargetState) const
```

AST · строки 283–304

```
285 Если (StateTreeViewModel)
287   Объявляет — const TSharedPtr<FStateTreeSelectedDragDrop> DragDropOperation = DragDropEvent.GetOperationAs<FStateTreeSelectedDragDrop>();
288   Если (DragDropOperation.IsValid())
290     Вызывает DragDropOperation->SetCanDrop(true)
293     Если (StateTreeViewModel && StateTreeViewModel->IsChildOfSelection(StateTreeViewModel->GetMutableStateByID(TargetState->StateID)))
295       Вызывает DragDropOperation->SetCanDrop(false)
296       Возвращает TOptional<EItemDropZone>()
299     Возвращает DropZone
303 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-748098"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::HandleAcceptDrop

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.cpp, строка 306 · function

```
FReply UE::StateTree::Editor::SCompactTreeEditorView::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FStateItem> TargetState) const
```

AST · строки 306–334

```
308 Если (StateTreeViewModel)
310   Объявляет — const TSharedPtr<FStateTreeSelectedDragDrop> DragDropOperation = DragDropEvent.GetOperationAs<FStateTreeSelectedDragDrop>();
311   Если (DragDropOperation.IsValid())
313     Если (StateTreeViewModel)
315       Если (DropZone == EItemDropZone::AboveItem)
317         Вызывает StateTreeViewModel->MoveSelectedStatesBefore(StateTreeViewModel->GetMutableStateByID(TargetState->StateID))
319       Иначе
319         Если (DropZone == EItemDropZone::BelowItem)
321           Вызывает StateTreeViewModel->MoveSelectedStatesAfter(StateTreeViewModel->GetMutableStateByID(TargetState->StateID))
323         Иначе
325           Вызывает StateTreeViewModel->MoveSelectedStatesInto(StateTreeViewModel->GetMutableStateByID(TargetState->StateID))
328       Возвращает FReply::Handled()
333 Возвращает FReply::Unhandled()
```

<a id="sym-748099"></a>

## UE::StateTree::Editor::CompactTreeView::FStateItemLinkData::GetBorderColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 38 · prototype

```
FSlateColor UE::StateTree::Editor::CompactTreeView::FStateItemLinkData::GetBorderColor() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748084)

<a id="sym-748100"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 55 · function

```
UE::StateTree::Editor::SCompactTreeEditorView::SLATE_BEGIN_ARGS(SCompactTreeEditorView)
```

AST · строки 55–61

```
56 Инициализирует — : _StateTreeEditorData(nullptr) , _SelectionMode(ESelectionMode::Single) , _SelectableStatesOnly(false) , _SubtreesOnly(false) , _ShowLinkedStates(false)
61 Пустое тело функции.
```

<a id="sym-748101"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::SLATE_ARGUMENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 62 · prototype

```
UE::StateTree::Editor::SCompactTreeEditorView::SLATE_ARGUMENT(const UStateTreeEditorData *,StateTreeEditorData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-748102"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::Refresh

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 73 · prototype

```
void UE::StateTree::Editor::SCompactTreeEditorView::Refresh(const UStateTreeEditorData * NewStateTreeEditorData=nullptr)
```

[Разбор связанной реализации](symbols-0749.md#sym-748093)

<a id="sym-748103"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::CreateStateItemInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 78 · prototype

```
TSharedRef<FStateItem> UE::StateTree::Editor::SCompactTreeEditorView::CreateStateItemInternal() const
```

Комментарий исходника

```
~ Begin SCompactStateTreeView interface
```

<a id="sym-748104"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::CacheStatesInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 79 · prototype

```
void UE::StateTree::Editor::SCompactTreeEditorView::CacheStatesInternal()
```

[Разбор связанной реализации](symbols-0749.md#sym-748086)

<a id="sym-748105"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::GenerateStateItemRowInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 80 · prototype

```
TSharedRef<STableRow<TSharedPtr<FStateItem>>> UE::StateTree::Editor::SCompactTreeEditorView::GenerateStateItemRowInternal(TSharedPtr<FStateItem> Item,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<SHorizontalBox> Container)
```

Реализация для этой записи пока не установлена.

<a id="sym-748106"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::OnSelectionChangedInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 82 · prototype

```
void UE::StateTree::Editor::SCompactTreeEditorView::OnSelectionChangedInternal(TConstArrayView<TSharedPtr<FStateItem>> SelectedStates)
```

[Разбор связанной реализации](symbols-0749.md#sym-748091)

<a id="sym-748107"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::OnUpdatingFilteredRootInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 83 · prototype

```
void UE::StateTree::Editor::SCompactTreeEditorView::OnUpdatingFilteredRootInternal()
```

[Разбор связанной реализации](symbols-0749.md#sym-748092)

<a id="sym-748108"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::CacheState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 88 · prototype

```
void UE::StateTree::Editor::SCompactTreeEditorView::CacheState(TSharedPtr<FStateItem> ParentNode,const UStateTreeState * State)
```

[Разбор связанной реализации](symbols-0749.md#sym-748087)

<a id="sym-748109"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::ResetLinkedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 89 · prototype

```
void UE::StateTree::Editor::SCompactTreeEditorView::ResetLinkedStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748094)

<a id="sym-748110"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::HandleDragDetected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 91 · prototype

```
FReply UE::StateTree::Editor::SCompactTreeEditorView::HandleDragDetected(const FGeometry &,const FPointerEvent &) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748095)

<a id="sym-748111"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::HandleDragLeave

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 92 · prototype

```
void UE::StateTree::Editor::SCompactTreeEditorView::HandleDragLeave(const FDragDropEvent & DragDropEvent) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748096)

<a id="sym-748112"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::HandleCanAcceptDrop

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 93 · prototype

```
TOptional<EItemDropZone> UE::StateTree::Editor::SCompactTreeEditorView::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FStateItem> TargetState) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748097)

<a id="sym-748113"></a>

## UE::StateTree::Editor::SCompactTreeEditorView::HandleAcceptDrop

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SCompactTreeEditorView.h, строка 94 · prototype

```
FReply UE::StateTree::Editor::SCompactTreeEditorView::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FStateItem> TargetState) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748098)

<a id="sym-748114"></a>

## SStateTreeContextMenuButton::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 14 · function

```
void SStateTreeContextMenuButton::Construct(const FArguments & InArgs,const TSharedRef<FStateTreeViewModel> & InStateTreeViewModel,TWeakObjectPtr<UStateTreeState> InOwnerState,const FGuid & InNodeID,bool InbIsTransition)
```

AST · строки 14–79

```
16 Записывает в StateTreeViewModel значение InStateTreeViewModel.ToSharedPtr()
17 Записывает в OwnerStateWeak значение InOwnerState
18 Записывает в NodeID значение InNodeID
20 Записывает в bIsStateTransition значение false
21 Записывает в bIsTransition значение InbIsTransition
22 Записывает в bSkipDefaultClickAction значение false
23 Если (bIsTransition)
25   Если (UStateTreeState* OwnerState = OwnerStateWeak.Get())
27     Записывает в bIsStateTransition значение OwnerState->GetTransitionByID(NodeID) != nullptr
31 Объявляет — TSharedRef<SStackBox> ButtonContent = SNew(SStackBox) .Orientation(EOrientation::Orient_Horizontal);
33 Если (InArgs._bAllowDragAndDrop)
35   Операция — ButtonContent->AddSlot() .Padding(0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .MaxSize(16.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) .Cursor(EMouseCursor::GrabHand) .Visibility_Lambda([Weak = AsWeak()]() { if (const TSharedPtr<SWidget> Button = Weak.Pin()) { return Button->IsHovered() ? EVisibility::Visible : EVisibility::Hidden; } return EVisibility::Hidden; }) ]
54 Операция — ButtonContent->AddSlot() .Padding(0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoSize() [ InArgs._Content.Widget ]
63 Объявляет — SButton::FArguments ButtonArgs;
64 Операция — ButtonArgs .AllowDragDrop(InArgs._bAllowDragAndDrop) .OnClicked(this, &SStateTreeContextMenuButton::HandleButtonClicked) .ButtonStyle(InArgs._ButtonStyle) .ContentPadding(InArgs._ContentPadding) [ SAssignNew(MenuAnchor, SMenuAnchor) .Placement(MenuPlacement_BelowAnchor) .OnGetMenuContent(FOnGetContent::CreateSP(this, &SStateTreeContextMenuButton::MakeContextMenu)) [ ButtonContent ] ]
78 Вызывает SButton::Construct(ButtonArgs)
```

<a id="sym-748115"></a>

## SStateTreeContextMenuButton::Construct::__anone5def0ac0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 45 · function

```
SStateTreeContextMenuButton::Construct::__anone5def0ac0102()
```

Лямбда AST · строки 45–51

```
44 Захват лямбды — [Weak = AsWeak()]
46 Если (const TSharedPtr<SWidget> Button = Weak.Pin())
48   Возвращает Button->IsHovered() ? EVisibility::Visible : EVisibility::Hidden
50 Возвращает EVisibility::Hidden
```

<a id="sym-748116"></a>

## SStateTreeContextMenuButton::OnMouseButtonUp

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 81 · function

```
FReply SStateTreeContextMenuButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 81–122

```
83 Объявляет — const bool bDoStateTransition = IsEnabled() && bIsStateTransition && MouseEvent.GetModifierKeys().IsAltDown() && (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton || MouseEvent.IsTouchEvent());
88 Записывает в bSkipDefaultClickAction значение bDoStateTransition
91 Объявляет — FReply Reply = SButton::OnMouseButtonUp(MyGeometry, MouseEvent);
93 Если (IsEnabled() && !Reply.IsEventHandled())
95   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
97     Если (MenuAnchor.IsValid())
99       Если (MenuAnchor->ShouldOpenDueToClick())
101         Вызывает MenuAnchor->SetIsOpen(true)
103       Иначе
105         Вызывает MenuAnchor->SetIsOpen(false)
107       Записывает в Reply значение FReply::Handled()
111 Иначе
111   Если (bDoStateTransition && Reply.IsEventHandled())
113     Объявляет — UStateTreeState* OwnerState = OwnerStateWeak.Get();
114     Объявляет — UStateTreeState* GotoState = OwnerState ? StateTreeViewModel->GetTransitionToState(OwnerState, NodeID) : nullptr;
115     Вызывает StateTreeViewModel->SetSelection(GotoState)
119 Записывает в bSkipDefaultClickAction значение false
121 Возвращает Reply
```

<a id="sym-748117"></a>

## SStateTreeContextMenuButton::OnDragDetected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 124 · function

```
FReply SStateTreeContextMenuButton::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 124–128

```
126 Объявляет — const bool bIsControlDown = MouseEvent.GetModifierKeys().IsControlDown();
127 Возвращает FReply::Handled().BeginDragDrop(FStateTreeSelectedDragDrop::New(StateTreeViewModel, NodeID, OwnerStateWeak, bIsControlDown))
```

<a id="sym-748118"></a>

## SStateTreeContextMenuButton::MakeContextMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 130 · function

```
TSharedRef<SWidget> SStateTreeContextMenuButton::MakeContextMenu() const
```

AST · строки 130–265

```
132 Объявляет — FMenuBuilder MenuBuilder(/*ShouldCloseWindowAfterMenuSelection*/true, /*CommandList*/nullptr);
134 Если (StateTreeViewModel.IsValid() && OwnerStateWeak.IsValid())
136   Вызывает MenuBuilder.BeginSection(FName("View"), LOCTEXT("View", "View"))
139   Если (bIsStateTransition)
141     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Navigate", "Navigate"), LOCTEXT("NavigateTooltip", "Navigate to transition target. (Alt-Click)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.BrowseContent"), FUIAction( FExecuteAction::CreateSPLambda(this, [this]() { UStateTreeState* OwnerState = OwnerStateWeak.Get(); UStateTreeState* GotoState = OwnerState ? StateTreeViewModel->GetTransitionToState(OwnerState, NodeID) : nullptr; StateTreeViewModel->SetSelection(GotoState); }), FCanExecuteAction::CreateSPLambda(this, [this]() { UStateTreeState* OwnerState = OwnerStateWeak.Get(); return OwnerState != nullptr && StateTreeViewModel->GetTransitionToState(OwnerState, NodeID) != nullptr; }) ))
161   Вызывает MenuBuilder.EndSection()
163   Вызывает MenuBuilder.BeginSection(FName("Edit"), LOCTEXT("Edit", "Edit"))
166   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyItem", "Copy"), LOCTEXT("CopyItemTooltip", "Copy this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSPLambda(this, [this]() { StateTreeViewModel->CopyNode(OwnerStateWeak, NodeID); }), FCanExecuteAction::CreateSPLambda(this, [this]() { return !bIsTransition || bIsStateTransition; }) ))
182   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyAllItems", "Copy all"), LOCTEXT("CopyAllItemsTooltip", "Copy all items"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSPLambda(this, [this]() { StateTreeViewModel->CopyAllNodes(OwnerStateWeak, NodeID); }), FCanExecuteAction::CreateSPLambda(this, [this]() { return !bIsTransition || bIsStateTransition; }) ))
198   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PasteItem", "Paste"), LOCTEXT("PasteItemTooltip", "Paste into this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"), FUIAction( FExecuteAction::CreateSPLambda(this, [this]() { StateTreeViewModel->PasteNode(OwnerStateWeak, NodeID); }), FCanExecuteAction::CreateSPLambda(this, [this]() { return !bIsTransition || bIsStateTransition; }) ))
214   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateItem", "Duplicate"), LOCTEXT("DuplicateItemTooltip", "Duplicate this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Duplicate"), FUIAction( FExecuteAction::CreateSPLambda(this, [&]() { StateTreeViewModel->DuplicateNode(OwnerStateWeak, NodeID); }), FCanExecuteAction::CreateSPLambda(this, [this]() { return !bIsTransition || bIsStateTransition; }) ))
230   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteItem", "Delete"), LOCTEXT("DeleteItemTooltip", "Delete this item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction( FExecuteAction::CreateSPLambda(this, [&]() { StateTreeViewModel->DeleteNode(OwnerStateWeak, NodeID); }), FCanExecuteAction::CreateSPLambda(this, [this]() { return !bIsTransition || bIsStateTransition; }) ))
246   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteAllItems", "Delete all"), LOCTEXT("DeleteAllItemsTooltip", "Delete all items"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction( FExecuteAction::CreateSPLambda(this, [&]() { StateTreeViewModel->DeleteAllNodes(OwnerStateWeak, NodeID); }), FCanExecuteAction::CreateSPLambda(this, [this]() { return !bIsTransition || bIsStateTransition; }) ))
261   Вызывает MenuBuilder.EndSection()
264 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-748119"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 147 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0202()
```

Лямбда AST · строки 147–151

```
146 Захват лямбды — [this]
148 Объявляет — UStateTreeState* OwnerState = OwnerStateWeak.Get();
149 Объявляет — UStateTreeState* GotoState = OwnerState ? StateTreeViewModel->GetTransitionToState(OwnerState, NodeID) : nullptr;
150 Вызывает StateTreeViewModel->SetSelection(GotoState)
```

<a id="sym-748120"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 153 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0302()
```

Лямбда AST · строки 153–156

```
152 Захват лямбды — [this]
154 Объявляет — UStateTreeState* OwnerState = OwnerStateWeak.Get();
155 Возвращает OwnerState != nullptr && StateTreeViewModel->GetTransitionToState(OwnerState, NodeID) != nullptr
```

<a id="sym-748121"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 172 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0402()
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [this]
173 Вызывает StateTreeViewModel->CopyNode(OwnerStateWeak, NodeID)
```

<a id="sym-748122"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 176 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0502()
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [this]
177 Возвращает !bIsTransition || bIsStateTransition
```

<a id="sym-748123"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 188 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0602()
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [this]
189 Вызывает StateTreeViewModel->CopyAllNodes(OwnerStateWeak, NodeID)
```

<a id="sym-748124"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 192 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0702()
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [this]
193 Возвращает !bIsTransition || bIsStateTransition
```

<a id="sym-748125"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 204 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0802()
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [this]
205 Вызывает StateTreeViewModel->PasteNode(OwnerStateWeak, NodeID)
```

<a id="sym-748126"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 208 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0902()
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [this]
209 Возвращает !bIsTransition || bIsStateTransition
```

<a id="sym-748127"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 220 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0a02()
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [&]
221 Вызывает StateTreeViewModel->DuplicateNode(OwnerStateWeak, NodeID)
```

<a id="sym-748128"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 224 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0b02()
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [this]
225 Возвращает !bIsTransition || bIsStateTransition
```

<a id="sym-748129"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 236 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0c02()
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [&]
237 Вызывает StateTreeViewModel->DeleteNode(OwnerStateWeak, NodeID)
```

<a id="sym-748130"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 240 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0d02()
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [this]
241 Возвращает !bIsTransition || bIsStateTransition
```

<a id="sym-748131"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0e02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 252 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0e02()
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [&]
253 Вызывает StateTreeViewModel->DeleteAllNodes(OwnerStateWeak, NodeID)
```

<a id="sym-748132"></a>

## SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0f02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 256 · function

```
SStateTreeContextMenuButton::MakeContextMenu::__anone5def0ac0f02()
```

Лямбда AST · строки 256–258

```
255 Захват лямбды — [this]
257 Возвращает !bIsTransition || bIsStateTransition
```

<a id="sym-748133"></a>

## SStateTreeContextMenuButton::HandleButtonClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.cpp, строка 267 · function

```
FReply SStateTreeContextMenuButton::HandleButtonClicked()
```

AST · строки 267–275

```
269 Если (!bSkipDefaultClickAction)
271   Вызывает StateTreeViewModel->BringNodeToFocus(OwnerStateWeak.Get(), NodeID)
272   Возвращает FReply::Handled()
274 Возвращает FReply::Unhandled()
```

<a id="sym-748134"></a>

## SStateTreeContextMenuButton::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.h, строка 17 · function

```
SStateTreeContextMenuButton::SLATE_BEGIN_ARGS(SStateTreeContextMenuButton)
```

AST · строки 17–23

```
18 Инициализирует — : _Content() , _ButtonStyle(&FCoreStyle::Get().GetWidgetStyle< FButtonStyle >("Button")) , _ContentPadding(FMargin(4.0f, 2.0f)) , _bAllowDragAndDrop(false)
22 Пустое тело функции.
```

<a id="sym-748135"></a>

## SStateTreeContextMenuButton::SLATE_DEFAULT_SLOT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.h, строка 26 · prototype

```
SStateTreeContextMenuButton::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this button's content (optional)
```

<a id="sym-748136"></a>

## SStateTreeContextMenuButton::OnMouseButtonUp

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.h, строка 42 · prototype

```
FReply SStateTreeContextMenuButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0749.md#sym-748116)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-748137"></a>

## SStateTreeContextMenuButton::OnDragDetected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.h, строка 43 · prototype

```
FReply SStateTreeContextMenuButton::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0749.md#sym-748117)

<a id="sym-748138"></a>

## SStateTreeContextMenuButton::MakeContextMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.h, строка 46 · prototype

```
TSharedRef<SWidget> SStateTreeContextMenuButton::MakeContextMenu() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748118)

<a id="sym-748139"></a>

## SStateTreeContextMenuButton::HandleButtonClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeContextMenuButton.h, строка 49 · prototype

```
FReply SStateTreeContextMenuButton::HandleButtonClicked()
```

[Разбор связанной реализации](symbols-0749.md#sym-748133)

<a id="sym-748140"></a>

## SStateTreeEditorColorComboBox::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.cpp, строка 14 · function

```
void SStateTreeEditorColorComboBox::Construct(const FArguments & InArgs,TSharedPtr<IPropertyHandle> InColorRefHandle,UStateTreeEditorData * InEditorData)
```

AST · строки 14–36

```
16 Записывает в WeakEditorData значение InEditorData
17 Записывает в ColorRefHandle значение InColorRefHandle
18 Записывает в ColorIDHandle значение InColorRefHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeEditorColorRef, ID))
20 Вызывает ColorRefHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SStateTreeEditorColorComboBox::UpdatedSelectedColorWidget))
22 Операция — ChildSlot [ SAssignNew(ColorComboBox, SComboBox<TSharedPtr<FStateTreeEditorColorRef>>) .OptionsSource(&ColorRefOptions) .OnComboBoxOpening(this, &SStateTreeEditorColorComboBox::RefreshColorOptions) .OnGenerateWidget(this, &SStateTreeEditorColorComboBox::GenerateColorOptionWidget) .OnSelectionChanged(this, &SStateTreeEditorColorComboBox::OnSelectionChanged) [ SAssignNew(SelectedColorBorder, SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) ] ]
35 Вызывает UpdatedSelectedColorWidget()
```

<a id="sym-748141"></a>

## SStateTreeEditorColorComboBox::FindColorEntry

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.cpp, строка 38 · function

```
const FStateTreeEditorColor * SStateTreeEditorColorComboBox::FindColorEntry(const FStateTreeEditorColorRef & ColorRef) const
```

AST · строки 38–45

```
40 Если (UStateTreeEditorData* EditorData = WeakEditorData.Get())
42   Возвращает EditorData->FindColor(FStateTreeEditorColorRef(ColorRef))
44 Возвращает nullptr
```

<a id="sym-748142"></a>

## SStateTreeEditorColorComboBox::GetDisplayName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.cpp, строка 47 · function

```
FText SStateTreeEditorColorComboBox::GetDisplayName(FStateTreeEditorColorRef ColorRef) const
```

AST · строки 47–54

```
49 Если (const FStateTreeEditorColor* ColorEntry = FindColorEntry(ColorRef))
51   Возвращает FText::FromString(ColorEntry->DisplayName)
53 Возвращает FText::GetEmpty()
```

<a id="sym-748143"></a>

## SStateTreeEditorColorComboBox::GetColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.cpp, строка 56 · function

```
FLinearColor SStateTreeEditorColorComboBox::GetColor(FStateTreeEditorColorRef ColorRef) const
```

AST · строки 56–63

```
58 Если (const FStateTreeEditorColor* ColorEntry = FindColorEntry(ColorRef))
60   Возвращает ColorEntry->Color
62 Возвращает FLinearColor(ForceInitToZero)
```

<a id="sym-748144"></a>

## SStateTreeEditorColorComboBox::GenerateColorOptionWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.cpp, строка 65 · function

```
TSharedRef<SWidget> SStateTreeEditorColorComboBox::GenerateColorOptionWidget(TSharedPtr<FStateTreeEditorColorRef> ColorRef)
```

AST · строки 65–73

```
67 Возвращает SNew(SBox) .WidthOverride(120.f) .Padding(5.f, 1.f) [ GenerateColorWidget(*ColorRef) ]
```

<a id="sym-748145"></a>

## SStateTreeEditorColorComboBox::GenerateColorWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.cpp, строка 75 · function

```
TSharedRef<SWidget> SStateTreeEditorColorComboBox::GenerateColorWidget(const FStateTreeEditorColorRef & ColorRef)
```

AST · строки 75–95

```
77 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(this, &SStateTreeEditorColorComboBox::GetColor, ColorRef) .Size(FVector2D(16.0)) ] + SHorizontalBox::Slot() .Padding(FMargin(5.f, 0.f, 0.f, 0.f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SStateTreeEditorColorComboBox::GetDisplayName, ColorRef) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-748146"></a>

## SStateTreeEditorColorComboBox::RefreshColorOptions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.cpp, строка 97 · function

```
void SStateTreeEditorColorComboBox::RefreshColorOptions()
```

AST · строки 97–116

```
99 Вызывает ColorRefOptions.Reset()
101 Объявляет — UStateTreeEditorData* EditorData = WeakEditorData.Get();
102 Если (!EditorData)
104   Завершает вызов без значения
107 Перебор — for (const FStateTreeEditorColor& Color : EditorData->Colors)
109   Объявляет — TSharedRef<FStateTreeEditorColorRef> ColorRefOption = MakeShared<FStateTreeEditorColorRef>(Color.ColorRef);
110   Вызывает ColorRefOptions.Add(ColorRefOption)
111   Если (SelectedColorRef == Color.ColorRef)
113     Вызывает ColorComboBox->SetSelectedItem(ColorRefOption)
```

<a id="sym-748147"></a>

## SStateTreeEditorColorComboBox::OnSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.cpp, строка 118 · function

```
void SStateTreeEditorColorComboBox::OnSelectionChanged(TSharedPtr<FStateTreeEditorColorRef> SelectedColorRefOption,ESelectInfo::Type SelectInfo)
```

AST · строки 118–125

```
120 Если (SelectedColorRefOption.IsValid())
122   Вызывает WriteGuidToProperty(ColorIDHandle, SelectedColorRefOption->ID)
123   Вызывает UpdatedSelectedColorWidget()
```

<a id="sym-748148"></a>

## SStateTreeEditorColorComboBox::UpdatedSelectedColorWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.cpp, строка 127 · function

```
void SStateTreeEditorColorComboBox::UpdatedSelectedColorWidget()
```

AST · строки 127–155

```
129 Вызывает check(SelectedColorBorder.IsValid())
131 Объявляет — TArray<const void*> RawData;
132 Вызывает ColorRefHandle->AccessRawData(RawData)
134 Если (RawData.IsEmpty())
136   Вызывает SelectedColorBorder->ClearContent()
137   Завершает вызов без значения
140 Записывает в SelectedColorRef значение *static_cast<const FStateTreeEditorColorRef*>(RawData.Pop(EAllowShrinking::No))
143 Перебор — for (const void* ColorRefRaw : RawData)
145   Если (SelectedColorRef != *static_cast<const FStateTreeEditorColorRef*>(ColorRefRaw))
147     Вызывает SelectedColorBorder->SetContent(SNew(STextBlock) .Text(LOCTEXT("MultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()))
150     Завершает вызов без значения
154 Вызывает SelectedColorBorder->SetContent(GenerateColorWidget(SelectedColorRef))
```

<a id="sym-748149"></a>

## SStateTreeEditorColorComboBox::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.h, строка 22 · function

```
SStateTreeEditorColorComboBox::SLATE_BEGIN_ARGS(SStateTreeEditorColorComboBox)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-748150"></a>

## SStateTreeEditorColorComboBox::SLATE_END_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.h, строка 23 · prototype

```
SStateTreeEditorColorComboBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-748151"></a>

## SStateTreeEditorColorComboBox::FindColorEntry

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.h, строка 28 · prototype

```
const FStateTreeEditorColor * SStateTreeEditorColorComboBox::FindColorEntry(const FStateTreeEditorColorRef & ColorRef) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748141)

<a id="sym-748152"></a>

## SStateTreeEditorColorComboBox::GetDisplayName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.h, строка 30 · prototype

```
FText SStateTreeEditorColorComboBox::GetDisplayName(FStateTreeEditorColorRef ColorRef) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748142)

<a id="sym-748153"></a>

## SStateTreeEditorColorComboBox::GetColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.h, строка 31 · prototype

```
FLinearColor SStateTreeEditorColorComboBox::GetColor(FStateTreeEditorColorRef ColorRef) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748143)

<a id="sym-748154"></a>

## SStateTreeEditorColorComboBox::GenerateColorOptionWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.h, строка 33 · prototype

```
TSharedRef<SWidget> SStateTreeEditorColorComboBox::GenerateColorOptionWidget(TSharedPtr<FStateTreeEditorColorRef> ColorRef)
```

[Разбор связанной реализации](symbols-0749.md#sym-748144)

<a id="sym-748155"></a>

## SStateTreeEditorColorComboBox::GenerateColorWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.h, строка 34 · prototype

```
TSharedRef<SWidget> SStateTreeEditorColorComboBox::GenerateColorWidget(const FStateTreeEditorColorRef & ColorRef)
```

[Разбор связанной реализации](symbols-0749.md#sym-748145)

<a id="sym-748156"></a>

## SStateTreeEditorColorComboBox::RefreshColorOptions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.h, строка 36 · prototype

```
void SStateTreeEditorColorComboBox::RefreshColorOptions()
```

[Разбор связанной реализации](symbols-0749.md#sym-748146)

<a id="sym-748157"></a>

## SStateTreeEditorColorComboBox::OnSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.h, строка 38 · prototype

```
void SStateTreeEditorColorComboBox::OnSelectionChanged(TSharedPtr<FStateTreeEditorColorRef> SelectedColorRefOption,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0749.md#sym-748147)

<a id="sym-748158"></a>

## SStateTreeEditorColorComboBox::UpdatedSelectedColorWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeEditorColorComboBox.h, строка 40 · prototype

```
void SStateTreeEditorColorComboBox::UpdatedSelectedColorWidget()
```

[Разбор связанной реализации](symbols-0749.md#sym-748148)

<a id="sym-748159"></a>

## SStateTreeNodeTypePicker::SStateTreeNodeTypePicker

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 19 · function

```
SStateTreeNodeTypePicker::SStateTreeNodeTypePicker()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-748160"></a>

## SStateTreeNodeTypePicker::~SStateTreeNodeTypePicker

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 23 · function

```
SStateTreeNodeTypePicker::~SStateTreeNodeTypePicker()
```

AST · строки 23–26

```
24 Пустое тело функции.
```

<a id="sym-748161"></a>

## SStateTreeNodeTypePicker::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 28 · function

```
void SStateTreeNodeTypePicker::Construct(const SStateTreeNodeTypePicker::FArguments & InArgs)
```

AST · строки 28–79

```
30 Записывает в OnNodeStructPicked значение InArgs._OnNodeTypePicked
31 Записывает в CategoryKey значение FObjectKey(InArgs._BaseScriptStruct)
33 Вызывает CacheNodeTypes(InArgs._Schema, InArgs._BaseScriptStruct, InArgs._BaseClass)
35 Записывает в NodeTypeTree значение SNew(STreeView<TSharedPtr<FStateTreeNodeTypeItem>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&FilteredRootNode->Children) .OnGenerateRow(this, &SStateTreeNodeTypePicker::GenerateNodeTypeRow) .OnGetChildren(this, &SStateTreeNodeTypePicker::GetNodeTypeChildren) .OnSelectionChanged(this, &SStateTreeNodeTypePicker::OnNodeTypeSelected) .OnExpansionChanged(this, &SStateTreeNodeTypePicker::OnNodeTypeExpansionChanged)
44 Вызывает RestoreExpansionState()
47 Объявляет — const TArray<TSharedPtr<FStateTreeNodeTypeItem>> Path = GetPathToItemStruct(InArgs._CurrentStruct);
48 Если (Path.Num() > 0)
51   Записывает в bIsRestoringExpansion значение true
52   Перебор — for (const TSharedPtr<FStateTreeNodeTypeItem>& Item : Path)
54     Вызывает NodeTypeTree->SetItemExpansion(Item, true)
56   Записывает в bIsRestoringExpansion значение false
58   Вызывает NodeTypeTree->SetItemSelection(Path.Last(), true)
59   Вызывает NodeTypeTree->RequestScrollIntoView(Path.Last())
62 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(4, 2, 4, 2) .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SStateTreeNodeTypePicker::OnSearchBoxTextChanged) ] + SVerticalBox::Slot() [ NodeTypeTree.ToSharedRef() ] ]
```

<a id="sym-748162"></a>

## SStateTreeNodeTypePicker::GetWidgetToFocusOnOpen

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 81 · function

```
TSharedPtr<SWidget> SStateTreeNodeTypePicker::GetWidgetToFocusOnOpen()
```

AST · строки 81–84

```
83 Возвращает SearchBox
```

<a id="sym-748163"></a>

## SStateTreeNodeTypePicker::SortNodeTypesFunctionItemsRecursive

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 86 · function

```
void SStateTreeNodeTypePicker::SortNodeTypesFunctionItemsRecursive(TArray<TSharedPtr<FStateTreeNodeTypeItem>> & Items)
```

AST · строки 86–113

```
88 Вызывает Items.Sort([](const TSharedPtr<FStateTreeNodeTypeItem>& A, const TSharedPtr<FStateTreeNodeTypeItem>& B) { if (!A->GetCategoryName().IsEmpty() && !B->GetCategoryName().IsEmpty()) { return A->GetCategoryName() < B->GetCategoryName(); } if (!A->GetCategoryName().IsEmpty() && B->GetCategoryName().IsEmpty()) { return true; } if (A->GetCategoryName().IsEmpty() && !B->GetCategoryName().IsEmpty()) { return false; } if (A->Struct != nullptr && B->Struct != nullptr) { return A->Struct->GetDisplayNameText().CompareTo(B->Struct->GetDisplayNameText()) <= 0; } return true; })
109 Перебор — for (const TSharedPtr<FStateTreeNodeTypeItem>& Item : Items)
111   Вызывает SortNodeTypesFunctionItemsRecursive(Item->Children)
```

<a id="sym-748164"></a>

## SStateTreeNodeTypePicker::SortNodeTypesFunctionItemsRecursive::__anona8f1f83c0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 89 · function

```
SStateTreeNodeTypePicker::SortNodeTypesFunctionItemsRecursive::__anona8f1f83c0102(const TSharedPtr<FStateTreeNodeTypeItem>& A, const TSharedPtr<FStateTreeNodeTypeItem>& B)
```

Лямбда AST · строки 89–107

```
88 Захват лямбды — []
90 Если (!A->GetCategoryName().IsEmpty() && !B->GetCategoryName().IsEmpty())
92   Возвращает A->GetCategoryName() < B->GetCategoryName()
94 Если (!A->GetCategoryName().IsEmpty() && B->GetCategoryName().IsEmpty())
96   Возвращает true
98 Если (A->GetCategoryName().IsEmpty() && !B->GetCategoryName().IsEmpty())
100   Возвращает false
102 Если (A->Struct != nullptr && B->Struct != nullptr)
104   Возвращает A->Struct->GetDisplayNameText().CompareTo(B->Struct->GetDisplayNameText()) <= 0
106 Возвращает true
```

<a id="sym-748165"></a>

## SStateTreeNodeTypePicker::FindOrCreateItemForCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 115 · function

```
TSharedPtr<SStateTreeNodeTypePicker::FStateTreeNodeTypeItem> SStateTreeNodeTypePicker::FindOrCreateItemForCategory(TArray<TSharedPtr<FStateTreeNodeTypeItem>> & Items,TArrayView<FString> CategoryPath)
```

AST · строки 115–140

```
117 Вызывает check(CategoryPath.Num() > 0)
119 Объявляет — const FString& CategoryName = CategoryPath.Last();
121 Объявляет — int32 Idx = 0;
122 Цикл — for (; Idx < Items.Num(); ++Idx)
125   Если (Items[Idx]->GetCategoryName() == CategoryName)
127     Возвращает Items[Idx]
131   Если (Items[Idx]->GetCategoryName() > CategoryName)
133     Выходит из ближайшего цикла или switch — break;
137 Объявляет — TSharedPtr<FStateTreeNodeTypeItem> NewItem = Items.Insert_GetRef(MakeShared<FStateTreeNodeTypeItem>(), Idx);
138 Записывает в NewItem->CategoryPath значение CategoryPath
139 Возвращает NewItem
```

<a id="sym-748166"></a>

## SStateTreeNodeTypePicker::AddNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 142 · function

```
void SStateTreeNodeTypePicker::AddNode(const UStruct * Struct)
```

AST · строки 142–209

```
144 Если (!Struct || !RootNode.IsValid())
146   Завершает вызов без значения
149 Объявляет — FName IconName;
150 Объявляет — FColor IconColor = UE::StateTree::Colors::Grey;
152 Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Struct))
154   Если (ScriptStruct->IsChildOf(TBaseStructure<FStateTreeNodeBase>::Get()))
156     Объявляет — FInstancedStruct Temp;
157     Вызывает Temp.InitializeAs(ScriptStruct)
158     Если (const FStateTreeNodeBase* NodeBase = Temp.GetPtr<FStateTreeNodeBase>())
160       Записывает в IconName значение NodeBase->GetIconName()
161       Записывает в IconColor значение NodeBase->GetIconColor()
165 Иначе
165   Если (const UClass* Class = Cast<UClass>(Struct))
167     Если (Class->IsChildOf(UStateTreeNodeBlueprintBase::StaticClass()))
169       Если (const UStateTreeNodeBlueprintBase* NodeBase = GetDefault<UStateTreeNodeBlueprintBase>(const_cast<UClass*>(Class)))
176 Объявляет — const FText CategoryName = Struct->GetMetaDataText("Category");
178 Объявляет — TSharedPtr<FStateTreeNodeTypeItem> ParentItem = RootNode;
180 Если (!CategoryName.IsEmpty())
183   Объявляет — TArray<FString> CategoryPath;
184   Вызывает CategoryName.ToString().ParseIntoArray(CategoryPath, TEXT("|"))
185   Перебор — for (FString& SubCategory : CategoryPath)
187     Вызывает SubCategory.TrimStartAndEndInline()
195   Цикл — for (int32 PathIndex = 0; PathIndex < CategoryPath.Num(); ++PathIndex)
197     Записывает в ParentItem значение FindOrCreateItemForCategory(ParentItem->Children, MakeArrayView(CategoryPath.GetData(), PathIndex + 1))
200 Вызывает check(ParentItem)
202 Объявляет — const TSharedPtr<FStateTreeNodeTypeItem>& Item = ParentItem->Children.Add_GetRef(MakeShared<FStateTreeNodeTypeItem>());
203 Записывает в Item->Struct значение Struct
204 Если (!IconName.IsNone())
206   Записывает в Item->Icon значение UE::StateTreeEditor::EditorNodeUtils::ParseIcon(IconName)
208 Записывает в Item->IconColor значение FLinearColor(IconColor)
```

<a id="sym-748167"></a>

## SStateTreeNodeTypePicker::CacheNodeTypes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 211 · function

```
void SStateTreeNodeTypePicker::CacheNodeTypes(const UStateTreeSchema * Schema,const UScriptStruct * BaseScriptStruct,const UClass * BaseClass)
```

AST · строки 211–277

```
214 Объявляет — FStateTreeEditorModule& EditorModule = FModuleManager::GetModuleChecked<FStateTreeEditorModule>(TEXT("StateTreeEditorModule"));
215 Объявляет — FStateTreeNodeClassCache* ClassCache = EditorModule.GetNodeClassCache().Get();
216 Вызывает check(ClassCache)
218 Объявляет — TArray<TSharedPtr<FStateTreeNodeClassData>> StructNodes;
219 Объявляет — TArray<TSharedPtr<FStateTreeNodeClassData>> ObjectNodes;
221 Вызывает ClassCache->GetScripStructs(BaseScriptStruct, StructNodes)
222 Вызывает ClassCache->GetClasses(BaseClass, ObjectNodes)
225 Записывает в RootNode значение MakeShared<FStateTreeNodeTypeItem>()
227 Объявляет — constexpr bool bSilent = true;
228 Перебор — for (const TSharedPtr<FStateTreeNodeClassData>& Data : StructNodes)
230   Если (const UScriptStruct* ScriptStruct = Data->GetScriptStruct(bSilent))
232     Если (ScriptStruct == BaseScriptStruct)
234       Переходит к следующей итерации — continue;
236     Если (ScriptStruct->HasMetaData(TEXT("Hidden")))
238       Переходит к следующей итерации — continue;
240     Если (Schema && !Schema->IsStructAllowed(ScriptStruct))
242       Переходит к следующей итерации — continue;
245     Вызывает AddNode(ScriptStruct)
249 Перебор — for (const TSharedPtr<FStateTreeNodeClassData>& Data : ObjectNodes)
251   Если (const UClass* Class = Data->GetClass(bSilent))
253     Если (Class == BaseClass)
255       Переходит к следующей итерации — continue;
257     Если (Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Hidden | CLASS_HideDropDown))
259       Переходит к следующей итерации — continue;
261     Если (Class->HasMetaData(TEXT("Hidden")))
263       Переходит к следующей итерации — continue;
265     Если (Schema && !Schema->IsClassAllowed(Class))
267       Переходит к следующей итерации — continue;
270     Вызывает AddNode(Class)
274 Вызывает SortNodeTypesFunctionItemsRecursive(RootNode->Children)
276 Записывает в FilteredRootNode значение RootNode
```

<a id="sym-748168"></a>

## SStateTreeNodeTypePicker::GenerateNodeTypeRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 279 · function

```
TSharedRef<ITableRow> SStateTreeNodeTypePicker::GenerateNodeTypeRow(TSharedPtr<FStateTreeNodeTypeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 279–361

```
281 Объявляет — FText DisplayName;
282 Если (Item->IsCategory())
284   Записывает в DisplayName значение FText::FromString(Item->GetCategoryName())
286 Иначе
288   Записывает в DisplayName значение Item->Struct ? Item->Struct->GetDisplayNameText() : LOCTEXT("None", "None")
291 Объявляет — FText Tooltip = Item->Struct ? Item->Struct->GetMetaDataText("Tooltip") : FText::GetEmpty();
292 Если (Tooltip.IsEmpty())
294   Записывает в Tooltip значение DisplayName
297 Объявляет — const FSlateBrush* Icon = nullptr;
298 Объявляет — FSlateColor IconColor;
299 Если (!Item->IsCategory())
301   Если (const UClass* ItemClass = Cast<UClass>(Item->Struct))
303     Если (Item->Icon.IsSet())
305       Записывает в Icon значение Item->Icon.GetIcon()
307     Иначе
309       Записывает в Icon значение FSlateIconFinder::FindIconBrushForClass(ItemClass)
311     Записывает в IconColor значение Item->IconColor
313   Иначе
313     Если (const UScriptStruct* ItemScriptStruct = Cast<UScriptStruct>(Item->Struct))
315       Если (Item->Icon.IsSet())
317         Записывает в Icon значение Item->Icon.GetIcon()
319       Иначе
321         Записывает в Icon значение FSlateIconFinder::FindIconBrushForClass(UScriptStruct::StaticClass())
323       Записывает в IconColor значение Item->IconColor
325     Иначе
328       Записывает в Icon значение FSlateIconFinder::FindIconBrushForClass(nullptr)
329       Записывает в IconColor значение FSlateColor::UseForeground()
333 Объявляет — TSharedRef<STableRow<TSharedPtr<FStateTreeNodeTypeItem>>> Row = SNew(STableRow<TSharedPtr<FStateTreeNodeTypeItem>>, OwnerTable);
334 Вызывает Row->SetContent( SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0, 2.0f, 4.0f, 2.0f) .AutoWidth() [ SNew(SImage) .Visibility(Icon ? EVisibility::Visible : EVisibility::Collapsed) .ColorAndOpacity(IconColor) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) .Image(Icon) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(Item->IsCategory() ? FAppStyle::Get().GetFontStyle("BoldFont") : FAppStyle::Get().GetFontStyle("NormalText")) .Text(DisplayName) .ToolTipText(Tooltip) .HighlightText_Lambda([this]() { return SearchBox.IsValid() ? SearchBox->GetText() : FText::GetEmpty(); }) ] )
360 Возвращает Row
```

<a id="sym-748169"></a>

## SStateTreeNodeTypePicker::GenerateNodeTypeRow::__anona8f1f83c0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 356 · function

```
SStateTreeNodeTypePicker::GenerateNodeTypeRow::__anona8f1f83c0202()
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — [this]
356 Возвращает SearchBox.IsValid() ? SearchBox->GetText() : FText::GetEmpty()
```

<a id="sym-748170"></a>

## SStateTreeNodeTypePicker::GetNodeTypeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 363 · function

```
void SStateTreeNodeTypePicker::GetNodeTypeChildren(TSharedPtr<FStateTreeNodeTypeItem> Item,TArray<TSharedPtr<FStateTreeNodeTypeItem>> & OutItems) const
```

AST · строки 363–369

```
365 Если (Item.IsValid())
367   Записывает в OutItems значение Item->Children
```

<a id="sym-748171"></a>

## SStateTreeNodeTypePicker::OnNodeTypeSelected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 371 · function

```
void SStateTreeNodeTypePicker::OnNodeTypeSelected(TSharedPtr<FStateTreeNodeTypeItem> SelectedItem,ESelectInfo::Type Type)
```

AST · строки 371–384

```
374 Если (Type == ESelectInfo::Direct || !SelectedItem.IsValid())
376   Завершает вызов без значения
379 Если (!SelectedItem->IsCategory() && OnNodeStructPicked.IsBound())
382   Вызывает OnNodeStructPicked.Execute(SelectedItem->Struct)
```

<a id="sym-748172"></a>

## SStateTreeNodeTypePicker::OnNodeTypeExpansionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 386 · function

```
void SStateTreeNodeTypePicker::OnNodeTypeExpansionChanged(TSharedPtr<FStateTreeNodeTypeItem> ExpandedItem,bool bInExpanded)
```

AST · строки 386–407

```
389 Если (bIsRestoringExpansion || FilteredRootNode != RootNode)
391   Завершает вызов без значения
394 Если (ExpandedItem.IsValid() && ExpandedItem->CategoryPath.Num() > 0)
396   Объявляет — FCategoryExpansionState& ExpansionState = CategoryExpansionStates.FindOrAdd(CategoryKey);
397   Объявляет — const FString Path = FString::Join(ExpandedItem->CategoryPath, TEXT("|"));
398   Если (bInExpanded)
400     Вызывает ExpansionState.CollapsedCategories.Remove(Path)
402   Иначе
404     Вызывает ExpansionState.CollapsedCategories.Add(Path)
```

<a id="sym-748173"></a>

## SStateTreeNodeTypePicker::OnSearchBoxTextChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 409 · function

```
void SStateTreeNodeTypePicker::OnSearchBoxTextChanged(const FText & NewText)
```

AST · строки 409–438

```
411 Если (!NodeTypeTree.IsValid())
413   Завершает вызов без значения
416 Вызывает FilteredRootNode.Reset()
418 Объявляет — TArray<FString> FilterStrings;
419 Вызывает NewText.ToString().ParseIntoArrayWS(FilterStrings)
420 Вызывает FilterStrings.RemoveAllSwap([](const FString& String) { return String.IsEmpty(); })
422 Если (FilterStrings.IsEmpty())
425   Записывает в FilteredRootNode значение RootNode
426   Вызывает NodeTypeTree->SetTreeItemsSource(&FilteredRootNode->Children)
427   Вызывает RestoreExpansionState()
428   Вызывает NodeTypeTree->RequestTreeRefresh()
429   Завершает вызов без значения
432 Записывает в FilteredRootNode значение MakeShared<FStateTreeNodeTypeItem>()
433 Вызывает FilterNodeTypesChildren(FilterStrings, /*bParentMatches*/false, RootNode->Children, FilteredRootNode->Children)
435 Вызывает NodeTypeTree->SetTreeItemsSource(&FilteredRootNode->Children)
436 Вызывает ExpandAll(FilteredRootNode->Children)
437 Вызывает NodeTypeTree->RequestTreeRefresh()
```

<a id="sym-748174"></a>

## SStateTreeNodeTypePicker::OnSearchBoxTextChanged::__anona8f1f83c0302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 420 · function

```
SStateTreeNodeTypePicker::OnSearchBoxTextChanged::__anona8f1f83c0302(const FString& String)
```

Лямбда AST · строки 420–420

```
420 Захват лямбды — []
420 Возвращает String.IsEmpty()
```

<a id="sym-748175"></a>

## SStateTreeNodeTypePicker::FilterNodeTypesChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 440 · function

```
int32 SStateTreeNodeTypePicker::FilterNodeTypesChildren(const TArray<FString> & FilterStrings,const bool bParentMatches,const TArray<TSharedPtr<FStateTreeNodeTypeItem>> & SourceArray,TArray<TSharedPtr<FStateTreeNodeTypeItem>> & OutDestArray)
```

AST · строки 440–486

```
442 Объявляет — int32 NumFound = 0;
444 Объявляет — auto MatchFilter = [&FilterStrings](const TSharedPtr<FStateTreeNodeTypeItem>& SourceItem) { const FString ItemName = SourceItem->Struct ? SourceItem->Struct->GetDisplayNameText().ToString() : SourceItem->GetCategoryName(); for (const FString& Filter : FilterStrings) { if (!ItemName.Contains(Filter)) { return false; } } return true; };
457 Перебор — for (const TSharedPtr<FStateTreeNodeTypeItem>& SourceItem : SourceArray)
461   Объявляет — const bool bMatchesFilters = bParentMatches || MatchFilter(SourceItem);
463   Объявляет — int32 NumChildren = 0;
464   Если (bMatchesFilters)
466     Операция — NumChildren++
470   Объявляет — TArray<TSharedPtr<FStateTreeNodeTypeItem>> FilteredChildren;
471   Обновляет NumChildren операцией += с FilterNodeTypesChildren(FilterStrings, bMatchesFilters, SourceItem->Children, FilteredChildren)
474   Если (NumChildren > 0)
476     Объявляет — TSharedPtr<FStateTreeNodeTypeItem>& NewItem = OutDestArray.Add_GetRef(MakeShared<FStateTreeNodeTypeItem>());
477     Записывает в NewItem->CategoryPath значение SourceItem->CategoryPath
478     Записывает в NewItem->Struct значение SourceItem->Struct
479     Записывает в NewItem->Children значение FilteredChildren
481     Обновляет NumFound операцией += с NumChildren
485 Возвращает NumFound
```

<a id="sym-748176"></a>

## SStateTreeNodeTypePicker::FilterNodeTypesChildren::__anona8f1f83c0402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 445 · function

```
SStateTreeNodeTypePicker::FilterNodeTypesChildren::__anona8f1f83c0402(const TSharedPtr<FStateTreeNodeTypeItem>& SourceItem)
```

Лямбда AST · строки 445–455

```
444 Захват лямбды — [&FilterStrings]
446 Объявляет — const FString ItemName = SourceItem->Struct ? SourceItem->Struct->GetDisplayNameText().ToString() : SourceItem->GetCategoryName();
447 Перебор — for (const FString& Filter : FilterStrings)
449   Если (!ItemName.Contains(Filter))
451     Возвращает false
454 Возвращает true
```

<a id="sym-748177"></a>

## SStateTreeNodeTypePicker::GetPathToItemStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 488 · function

```
TArray<TSharedPtr<SStateTreeNodeTypePicker::FStateTreeNodeTypeItem>> SStateTreeNodeTypePicker::GetPathToItemStruct(const UStruct * Struct) const
```

AST · строки 488–533

```
490 Объявляет — TArray<TSharedPtr<FStateTreeNodeTypeItem>> Path;
492 Объявляет — TSharedPtr<FStateTreeNodeTypeItem> CurrentParent = FilteredRootNode;
494 Если (Struct)
496   Объявляет — FText FullCategoryName = Struct->GetMetaDataText("Category");
497   Если (!FullCategoryName.IsEmpty())
499     Объявляет — TArray<FString> CategoryPath;
500     Вызывает FullCategoryName.ToString().ParseIntoArray(CategoryPath, TEXT("|"))
502     Перебор — for (const FString& SubCategory : CategoryPath)
504       Объявляет — const FString Trimmed = SubCategory.TrimStartAndEnd();
506       Объявляет — TSharedPtr<FStateTreeNodeTypeItem>* FoundItem = CurrentParent->Children.FindByPredicate([&Trimmed](const TSharedPtr<FStateTreeNodeTypeItem>& Item) { return Item->GetCategoryName() == Trimmed; });
512       Если (FoundItem != nullptr)
514         Вызывает Path.Add(*FoundItem)
515         Записывает в CurrentParent значение *FoundItem
521 Объявляет — const TSharedPtr<FStateTreeNodeTypeItem>* FoundItem = CurrentParent->Children.FindByPredicate([Struct](const TSharedPtr<FStateTreeNodeTypeItem>& Item) { return Item->Struct == Struct; });
527 Если (FoundItem != nullptr)
529   Вызывает Path.Add(*FoundItem)
532 Возвращает Path
```

<a id="sym-748178"></a>

## SStateTreeNodeTypePicker::GetPathToItemStruct::__anona8f1f83c0502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 508 · function

```
SStateTreeNodeTypePicker::GetPathToItemStruct::__anona8f1f83c0502(const TSharedPtr<FStateTreeNodeTypeItem>& Item)
```

Лямбда AST · строки 508–510

```
507 Захват лямбды — [&Trimmed]
509 Возвращает Item->GetCategoryName() == Trimmed
```

<a id="sym-748179"></a>

## SStateTreeNodeTypePicker::GetPathToItemStruct::__anona8f1f83c0602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 523 · function

```
SStateTreeNodeTypePicker::GetPathToItemStruct::__anona8f1f83c0602(const TSharedPtr<FStateTreeNodeTypeItem>& Item)
```

Лямбда AST · строки 523–525

```
522 Захват лямбды — [Struct]
524 Возвращает Item->Struct == Struct
```

<a id="sym-748180"></a>

## SStateTreeNodeTypePicker::ExpandAll

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 535 · function

```
void SStateTreeNodeTypePicker::ExpandAll(const TArray<TSharedPtr<FStateTreeNodeTypeItem>> & Items)
```

AST · строки 535–542

```
537 Перебор — for (const TSharedPtr<FStateTreeNodeTypeItem>& Item : Items)
539   Вызывает NodeTypeTree->SetItemExpansion(Item, true)
540   Вызывает ExpandAll(Item->Children)
```

<a id="sym-748181"></a>

## SStateTreeNodeTypePicker::RestoreExpansionState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 544 · function

```
void SStateTreeNodeTypePicker::RestoreExpansionState()
```

AST · строки 544–584

```
546 Объявляет — FCategoryExpansionState& ExpansionState = CategoryExpansionStates.FindOrAdd(CategoryKey);
548 Объявляет — TSet<TSharedPtr<FStateTreeNodeTypeItem>> CollapseNodes;
549 Перебор — for (const FString& Category : ExpansionState.CollapsedCategories)
551   Объявляет — TArray<FString> CategoryPath;
552   Вызывает Category.ParseIntoArray(CategoryPath, TEXT("|"))
554   Объявляет — TSharedPtr<FStateTreeNodeTypeItem> CurrentParent = RootNode;
556   Перебор — for (const FString& SubCategory : CategoryPath)
558     Объявляет — TSharedPtr<FStateTreeNodeTypeItem>* FoundItem = CurrentParent->Children.FindByPredicate([&SubCategory](const TSharedPtr<FStateTreeNodeTypeItem>& Item) { return Item->GetCategoryName() == SubCategory; });
564     Если (FoundItem != nullptr)
566       Вызывает CollapseNodes.Add(*FoundItem)
567       Записывает в CurrentParent значение *FoundItem
572 Если (NodeTypeTree.IsValid())
574   Записывает в bIsRestoringExpansion значение true
576   Вызывает ExpandAll(RootNode->Children)
577   Перебор — for (const TSharedPtr<FStateTreeNodeTypeItem>& Node : CollapseNodes)
579     Вызывает NodeTypeTree->SetItemExpansion(Node, false)
582   Записывает в bIsRestoringExpansion значение false
```

<a id="sym-748182"></a>

## SStateTreeNodeTypePicker::RestoreExpansionState::__anona8f1f83c0702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.cpp, строка 560 · function

```
SStateTreeNodeTypePicker::RestoreExpansionState::__anona8f1f83c0702(const TSharedPtr<FStateTreeNodeTypeItem>& Item)
```

Лямбда AST · строки 560–562

```
559 Захват лямбды — [&SubCategory]
561 Возвращает Item->GetCategoryName() == SubCategory
```

<a id="sym-748183"></a>

## SStateTreeNodeTypePicker::DECLARE_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 24 · prototype

```
SStateTreeNodeTypePicker::DECLARE_DELEGATE_OneParam(FOnNodeStructPicked,const UStruct *)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNodeStructPicked,const UStruct *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-748184"></a>

## SStateTreeNodeTypePicker::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 26 · function

```
SStateTreeNodeTypePicker::SLATE_BEGIN_ARGS(SStateTreeNodeTypePicker)
```

AST · строки 26–31

```
27 Инициализирует — : _CurrentStruct(nullptr) , _BaseScriptStruct(nullptr) , _BaseClass(nullptr) , _Schema(nullptr)
31 Пустое тело функции.
```

<a id="sym-748185"></a>

## SStateTreeNodeTypePicker::SLATE_ARGUMENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 33 · prototype

```
SStateTreeNodeTypePicker::SLATE_ARGUMENT(const UStruct *,CurrentStruct)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Currently selected struct, initially highlighted.
```

<a id="sym-748186"></a>

## SStateTreeNodeTypePicker::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 47 · prototype

```
void SStateTreeNodeTypePicker::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-748187"></a>

## SStateTreeNodeTypePicker::GetWidgetToFocusOnOpen

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 50 · prototype

```
TSharedPtr<SWidget> SStateTreeNodeTypePicker::GetWidgetToFocusOnOpen()
```

[Разбор связанной реализации](symbols-0749.md#sym-748162)

Комментарий исходника

```
@returns widget to focus (search box) when the picker is opened.
```

<a id="sym-748188"></a>

## SStateTreeNodeTypePicker::FStateTreeNodeTypeItem::IsCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 56 · function

```
bool SStateTreeNodeTypePicker::FStateTreeNodeTypeItem::IsCategory() const
```

AST · строки 56–56

```
56 Возвращает CategoryPath.Num() > 0
```

<a id="sym-748189"></a>

## SStateTreeNodeTypePicker::FStateTreeNodeTypeItem::GetCategoryName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 57 · function

```
FString SStateTreeNodeTypePicker::FStateTreeNodeTypeItem::GetCategoryName()
```

AST · строки 57–57

```
57 Возвращает CategoryPath.Num() > 0 ? CategoryPath.Last() : FString()
```

<a id="sym-748190"></a>

## SStateTreeNodeTypePicker::SortNodeTypesFunctionItemsRecursive

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 72 · prototype

```
void SStateTreeNodeTypePicker::SortNodeTypesFunctionItemsRecursive(TArray<TSharedPtr<FStateTreeNodeTypeItem>> & Items)
```

[Разбор связанной реализации](symbols-0749.md#sym-748163)

<a id="sym-748191"></a>

## SStateTreeNodeTypePicker::FindOrCreateItemForCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 73 · prototype

```
TSharedPtr<FStateTreeNodeTypeItem> SStateTreeNodeTypePicker::FindOrCreateItemForCategory(TArray<TSharedPtr<FStateTreeNodeTypeItem>> & Items,TArrayView<FString> CategoryPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-748192"></a>

## SStateTreeNodeTypePicker::AddNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 74 · prototype

```
void SStateTreeNodeTypePicker::AddNode(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-0749.md#sym-748166)

<a id="sym-748193"></a>

## SStateTreeNodeTypePicker::CacheNodeTypes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 75 · prototype

```
void SStateTreeNodeTypePicker::CacheNodeTypes(const UStateTreeSchema * Schema,const UScriptStruct * BaseScriptStruct,const UClass * BaseClass)
```

[Разбор связанной реализации](symbols-0749.md#sym-748167)

<a id="sym-748194"></a>

## SStateTreeNodeTypePicker::GenerateNodeTypeRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 77 · prototype

```
TSharedRef<ITableRow> SStateTreeNodeTypePicker::GenerateNodeTypeRow(TSharedPtr<FStateTreeNodeTypeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0749.md#sym-748168)

<a id="sym-748195"></a>

## SStateTreeNodeTypePicker::GetNodeTypeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 78 · prototype

```
void SStateTreeNodeTypePicker::GetNodeTypeChildren(TSharedPtr<FStateTreeNodeTypeItem> Item,TArray<TSharedPtr<FStateTreeNodeTypeItem>> & OutItems) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748170)

<a id="sym-748196"></a>

## SStateTreeNodeTypePicker::OnNodeTypeSelected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 79 · prototype

```
void SStateTreeNodeTypePicker::OnNodeTypeSelected(TSharedPtr<FStateTreeNodeTypeItem> SelectedItem,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0749.md#sym-748171)

<a id="sym-748197"></a>

## SStateTreeNodeTypePicker::OnNodeTypeExpansionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 80 · prototype

```
void SStateTreeNodeTypePicker::OnNodeTypeExpansionChanged(TSharedPtr<FStateTreeNodeTypeItem> ExpandedItem,bool bInExpanded)
```

[Разбор связанной реализации](symbols-0749.md#sym-748172)

<a id="sym-748198"></a>

## SStateTreeNodeTypePicker::OnSearchBoxTextChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 81 · prototype

```
void SStateTreeNodeTypePicker::OnSearchBoxTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0749.md#sym-748173)

<a id="sym-748199"></a>

## SStateTreeNodeTypePicker::FilterNodeTypesChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 82 · prototype

```
int32 SStateTreeNodeTypePicker::FilterNodeTypesChildren(const TArray<FString> & FilterStrings,const bool bParentMatches,const TArray<TSharedPtr<FStateTreeNodeTypeItem>> & SourceArray,TArray<TSharedPtr<FStateTreeNodeTypeItem>> & OutDestArray)
```

[Разбор связанной реализации](symbols-0749.md#sym-748175)

<a id="sym-748200"></a>

## SStateTreeNodeTypePicker::ExpandAll

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 83 · prototype

```
void SStateTreeNodeTypePicker::ExpandAll(const TArray<TSharedPtr<FStateTreeNodeTypeItem>> & Items)
```

[Разбор связанной реализации](symbols-0749.md#sym-748180)

<a id="sym-748201"></a>

## SStateTreeNodeTypePicker::GetPathToItemStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 84 · prototype

```
TArray<TSharedPtr<FStateTreeNodeTypeItem>> SStateTreeNodeTypePicker::GetPathToItemStruct(const UStruct * Struct) const
```

Реализация для этой записи пока не установлена.

<a id="sym-748202"></a>

## SStateTreeNodeTypePicker::RestoreExpansionState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Customizations/Widgets/SStateTreeNodeTypePicker.h, строка 86 · prototype

```
void SStateTreeNodeTypePicker::RestoreExpansionState()
```

[Разбор связанной реализации](symbols-0749.md#sym-748181)

<a id="sym-748203"></a>

## SStateTreeDebuggerEventTimelineView::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerEventTimelineView.cpp, строка 12 · function

```
void SStateTreeDebuggerEventTimelineView::Construct(const FArguments & InArgs)
```

AST · строки 12–20

```
14 Записывает в ViewRange значение InArgs._ViewRange
15 Записывает в DesiredSize значение InArgs._DesiredSize
16 Записывает в EventData значение InArgs._EventData
18 Записывает в EventBrush значение FAppStyle::GetBrush("Sequencer.KeyDiamond")
19 Записывает в EventBorderBrush значение FAppStyle::GetBrush("Sequencer.KeyDiamondBorder")
```

<a id="sym-748204"></a>

## SStateTreeDebuggerEventTimelineView::OnPaint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerEventTimelineView.cpp, строка 22 · function

```
int32 SStateTreeDebuggerEventTimelineView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,const int32 LayerId,const FWidgetStyle & InWidgetStyle,const bool bParentEnabled) const
```

AST · строки 22–27

```
24 Объявляет — const int32 NewLayer = PaintEvents(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
26 Возвращает FMath::Max(NewLayer, SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, NewLayer, InWidgetStyle, ShouldBeEnabled(bParentEnabled)))
```

<a id="sym-748205"></a>

## SStateTreeDebuggerEventTimelineView::ComputeDesiredSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerEventTimelineView.cpp, строка 29 · function

```
FVector2D SStateTreeDebuggerEventTimelineView::ComputeDesiredSize(float) const
```

Возвращает результат DesiredSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает DesiredSize.Get()
```

<a id="sym-748206"></a>

## SStateTreeDebuggerEventTimelineView::PaintEvents

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerEventTimelineView.cpp, строка 34 · function

```
int32 SStateTreeDebuggerEventTimelineView::PaintEvents(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 34–151

```
36 Объявляет — const TRange<double> DebugTimeRange = ViewRange.Get();
38 Объявляет — const SSimpleTimeSlider::FScrubRangeToScreen RangeToScreen(DebugTimeRange, AllottedGeometry.GetLocalSize());
40 Если (const TSharedPtr<FTimelineEventData> TimelineEventData = EventData.Get())
42   Объявляет — const FSlateBrush* Brush = FAppStyle::GetBrush("Sequencer.SectionArea.Background");
44   Объявляет — const int NumWindows = TimelineEventData->Windows.Num();
45   Если (NumWindows > 0)
47     Цикл — for (int i = 0; i < NumWindows; i++)
49       Объявляет — const FTimelineEventData::EventWindow& Window = TimelineEventData->Windows[i];
51       Объявляет — FVector2f EventSize = EventBrush->GetImageSize();
53       Объявляет — const float XStart = RangeToScreen.InputToLocalX(static_cast<float>(Window.TimeStart));
54       Объявляет — const float XEnd = RangeToScreen.InputToLocalX(static_cast<float>(Window.TimeEnd));
55       Объявляет — const float Y = (AllottedGeometry.Size.Y - EventSize.Y) / 2.f;
58       Объявляет — constexpr float HSizeReduction = 2.f;
59       Объявляет — constexpr float VSizeReduction = 2.f;
60       Объявляет — constexpr float VerticalOffset = 0.5f * VSizeReduction;
63       Объявляет — const float XDelta = (XEnd - XStart);
64       Объявляет — const float Width = XDelta - 1 > HSizeReduction ? XDelta - HSizeReduction : XDelta;
65       Вызывает FSlateDrawElement::MakeBox (OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(FVector2f(Width, EventSize.Y - VSizeReduction), FSlateLayoutTransform(FVector2f(XStart, Y + VerticalOffset))), Brush, ESlateDrawEffect::None, Window.Color)
73       Если (Window.Description.IsEmpty() == false)
75         Объявляет — FString Description = Window.Description.ToString();
76         Объявляет — FSlateFontInfo FontInfo = FCoreStyle::GetDefaultFontStyle("Regular", 8);
77         Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
78         Объявляет — constexpr int32 TextLeftOffset = 8;
79         Объявляет — const int32 HorizontalOffset = FMath::RoundToInt(XDelta - TextLeftOffset);
80         Объявляет — const int32 LastWholeCharacterIndex = FontMeasureService->FindLastWholeCharacterIndexBeforeOffset(Description, FontInfo, HorizontalOffset);
82         Если (LastWholeCharacterIndex >= 0)
84           Записывает в Description значение Description.Left(LastWholeCharacterIndex + 1)
86           Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(EventSize, FSlateLayoutTransform(FVector2D(XStart + TextLeftOffset, Y))), Description, FontInfo, ESlateDrawEffect::None, FLinearColor::Black)
99   Объявляет — const int NumPoints = TimelineEventData->Points.Num();
101   Объявляет — double PrevPointTime = 0;
102   Объявляет — int OverlappingPointCount = 0;
104   Если (NumPoints > 0)
106     Цикл — for (int i = 0; i < NumPoints; i++)
108       Объявляет — const FTimelineEventData::EventPoint& Point = TimelineEventData->Points[i];
110       Объявляет — FVector2D EventSize = EventBrush->GetImageSize();
112       Объявляет — float X = RangeToScreen.InputToLocalX(static_cast<float>(Point.Time));
113       Записывает в X значение X - static_cast<float>(EventSize.X) / 2.f
114       Объявляет — float Y = (AllottedGeometry.GetLocalSize().Y - static_cast<float>(EventSize.Y)) / 2.f;
115       Если (Point.Time == PrevPointTime)
117         Операция — OverlappingPointCount++
119         Объявляет — static constexpr float OverlapOffsetAmount = 2.0f;
120         Обновляет Y операцией += с OverlapOffsetAmount * static_cast<float>(OverlappingPointCount)
122       Иначе
124         Записывает в OverlappingPointCount значение 0
127       Записывает в PrevPointTime значение Point.Time
129       Вызывает FSlateDrawElement::MakeBox (OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(EventSize, FSlateLayoutTransform(FVector2f(X, Y))), EventBrush, ESlateDrawEffect::None, Point.Color)
137       Вызывает FSlateDrawElement::MakeBox (OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(EventSize, FSlateLayoutTransform(FVector2f(X, Y))), EventBorderBrush, ESlateDrawEffect::None, FLinearColor::Black)
147   Операция — LayerId++
150 Возвращает LayerId
```

<a id="sym-748207"></a>

## SStateTreeDebuggerEventTimelineView::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerEventTimelineView.h, строка 45 · function

```
SStateTreeDebuggerEventTimelineView::SLATE_BEGIN_ARGS(SStateTreeDebuggerEventTimelineView)
```

AST · строки 45–48

```
46 Инициализирует — : _ViewRange(TRange<double>(0,10)) , _DesiredSize(FVector2D(100.f,20.f))
48 Пустое тело функции.
```

<a id="sym-748208"></a>

## SStateTreeDebuggerEventTimelineView::SLATE_ATTRIBUTE

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerEventTimelineView.h, строка 50 · prototype

```
SStateTreeDebuggerEventTimelineView::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
View time range
```

<a id="sym-748209"></a>

## SStateTreeDebuggerEventTimelineView::SLATE_ATTRIBUTE

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerEventTimelineView.h, строка 53 · prototype

```
SStateTreeDebuggerEventTimelineView::SLATE_ATTRIBUTE(TSharedPtr<FTimelineEventData>,EventData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Data for events to render
```

<a id="sym-748210"></a>

## SStateTreeDebuggerEventTimelineView::SLATE_ATTRIBUTE

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerEventTimelineView.h, строка 56 · prototype

```
SStateTreeDebuggerEventTimelineView::SLATE_ATTRIBUTE(FVector2D,DesiredSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Desired widget size
```

<a id="sym-748211"></a>

## SStateTreeDebuggerEventTimelineView::SLATE_END_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerEventTimelineView.h, строка 58 · prototype

```
SStateTreeDebuggerEventTimelineView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-748212"></a>

## SStateTreeDebuggerEventTimelineView::ComputeDesiredSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerEventTimelineView.h, строка 70 · prototype

```
FVector2D SStateTreeDebuggerEventTimelineView::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748205)

Комментарий исходника

```
SWidget interface
```

<a id="sym-748213"></a>

## SStateTreeDebuggerEventTimelineView::OnPaint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerEventTimelineView.h, строка 71 · prototype

```
int32 SStateTreeDebuggerEventTimelineView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748204)

<a id="sym-748214"></a>

## SStateTreeDebuggerEventTimelineView::PaintEvents

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerEventTimelineView.h, строка 73 · prototype

```
int32 SStateTreeDebuggerEventTimelineView::PaintEvents(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748206)

<a id="sym-748215"></a>

## SStateTreeDebuggerInstanceTree::SStateTreeDebuggerInstanceTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 14 · function

```
SStateTreeDebuggerInstanceTree::SStateTreeDebuggerInstanceTree()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-748216"></a>

## SStateTreeDebuggerInstanceTree::~SStateTreeDebuggerInstanceTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 18 · function

```
SStateTreeDebuggerInstanceTree::~SStateTreeDebuggerInstanceTree()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-748217"></a>

## SStateTreeDebuggerInstanceTree::GenerateTreeRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 22 · function

```
TSharedRef<ITableRow> SStateTreeDebuggerInstanceTree::GenerateTreeRow(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 22–63

```
24 Объявляет — const FSlateIcon ObjectIcon = Item->GetIcon();
26 Объявляет — const TSharedRef<SLayeredImage> LayeredIcons = SNew(SLayeredImage) .DesiredSizeOverride(FVector2D(16, 16)) .Image(ObjectIcon.GetIcon());
30 Если (ObjectIcon.GetOverlayIcon())
32   Вызывает LayeredIcons->AddLayer(ObjectIcon.GetOverlayIcon())
35 Возвращает SNew(STableRow<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>, OwnerTable) [ SNew(SHorizontalBox) +SHorizontalBox::Slot().AutoWidth().Padding(2.f) [ LayeredIcons ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(1.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Item->GetDisplayName()) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .ColorAndOpacity_Lambda([Item]() { if (const FStateTreeDebuggerBaseTrack* DebuggerTrack = static_cast<FStateTreeDebuggerBaseTrack*>(Item.Get())) { if (DebuggerTrack != nullptr && DebuggerTrack->IsStale()) { return FSlateColor::UseSubduedForeground(); } } return FSlateColor::UseForeground(); }) ] ]
```

<a id="sym-748218"></a>

## SStateTreeDebuggerInstanceTree::GenerateTreeRow::__anon504b2ef30102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 51 · function

```
SStateTreeDebuggerInstanceTree::GenerateTreeRow::__anon504b2ef30102()
```

Лямбда AST · строки 51–60

```
50 Захват лямбды — [Item]
52 Если (const FStateTreeDebuggerBaseTrack* DebuggerTrack = static_cast<FStateTreeDebuggerBaseTrack*>(Item.Get()))
54   Если (DebuggerTrack != nullptr && DebuggerTrack->IsStale())
56     Возвращает FSlateColor::UseSubduedForeground()
59 Возвращает FSlateColor::UseForeground()
```

<a id="sym-748219"></a>

## SStateTreeDebuggerInstanceTree::TreeExpansionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 65 · function

```
void SStateTreeDebuggerInstanceTree::TreeExpansionChanged(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> Item,const bool bShouldBeExpanded) const
```

AST · строки 65–69

```
67 Вызывает Item->SetIsExpanded(bShouldBeExpanded)
68 Вызывает OnExpansionChanged.ExecuteIfBound()
```

<a id="sym-748220"></a>

## SStateTreeDebuggerInstanceTree::GetSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 71 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SStateTreeDebuggerInstanceTree::GetSelection() const
```

AST · строки 71–78

```
73 Объявляет — TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> SelectedItems;
74 Объявляет — const int32 NumSelected = TreeView->GetSelectedItems(SelectedItems);
77 Возвращает NumSelected > 0 ? SelectedItems.Top() : nullptr
```

<a id="sym-748221"></a>

## SStateTreeDebuggerInstanceTree::SetSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 80 · function

```
void SStateTreeDebuggerInstanceTree::SetSelection(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> & SelectedItem) const
```

Передаёт управление TreeView->SetSelection с аргументами SelectedItem. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает TreeView->SetSelection(SelectedItem)
```

<a id="sym-748222"></a>

## SStateTreeDebuggerInstanceTree::ScrollTo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 85 · function

```
void SStateTreeDebuggerInstanceTree::ScrollTo(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> & SelectedItem) const
```

Передаёт управление TreeView->RequestScrollIntoView с аргументами SelectedItem. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает TreeView->RequestScrollIntoView(SelectedItem)
```

<a id="sym-748223"></a>

## SStateTreeDebuggerInstanceTree::ScrollTo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 90 · function

```
void SStateTreeDebuggerInstanceTree::ScrollTo(const double ScrollOffset) const
```

AST · строки 90–93

```
92 Вызывает TreeView->SetScrollOffset(static_cast<float>(ScrollOffset))
```

<a id="sym-748224"></a>

## SStateTreeDebuggerInstanceTree::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 95 · function

```
void SStateTreeDebuggerInstanceTree::Construct(const FArguments & InArgs)
```

AST · строки 95–128

```
97 Записывает в InstanceTracks значение InArgs._InstanceTracks
99 Записывает в TreeView значение SNew(STreeView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>) .TreeItemsSource(InstanceTracks) .OnGenerateRow(this, &SStateTreeDebuggerInstanceTree::GenerateTreeRow) .OnGetChildren_Lambda([](const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& Item, TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>& OutChildren) { Item->IterateSubTracks([&OutChildren](const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& Track) { if (Track->IsVisible()) { OutChildren.Add(Track); } }); }) .OnExpansionChanged(this, &SStateTreeDebuggerInstanceTree::TreeExpansionChanged) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(InArgs._OnSelectionChanged) .OnMouseButtonDoubleClick(InArgs._OnMouseButtonDoubleClick) .ExternalScrollbar(InArgs._ExternalScrollBar) .AllowOverscroll(EAllowOverscroll::No) .OnTreeViewScrolled(InArgs._OnScrolled) .ScrollbarDragFocusCause(EFocusCause::SetDirectly) .OnContextMenuOpening(InArgs._OnContextMenuOpening)
122 Операция — ChildSlot [ TreeView.ToSharedRef() ]
127 Записывает в OnExpansionChanged значение InArgs._OnExpansionChanged
```

<a id="sym-748225"></a>

## SStateTreeDebuggerInstanceTree::Construct::__anon504b2ef30202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 103 · function

```
SStateTreeDebuggerInstanceTree::Construct::__anon504b2ef30202(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& Item, TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>& OutChildren)
```

Лямбда AST · строки 103–111

```
102 Захват лямбды — []
104 Вызывает Item->IterateSubTracks([&OutChildren](const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& Track) { if (Track->IsVisible()) { OutChildren.Add(Track); } })
```

<a id="sym-748226"></a>

## SStateTreeDebuggerInstanceTree::Construct::__anon504b2ef30202::__anon504b2ef30302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 105 · function

```
SStateTreeDebuggerInstanceTree::Construct::__anon504b2ef30202::__anon504b2ef30302(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& Track)
```

Лямбда AST · строки 105–110

```
104 Захват лямбды — [&OutChildren]
106 Если (Track->IsVisible())
108   Вызывает OutChildren.Add(Track)
```

<a id="sym-748227"></a>

## UE::StateTreeDebugger::RestoreExpansion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 132 · function

```
void UE::StateTreeDebugger::RestoreExpansion(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> Track,TSharedPtr<STreeView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>> & TreeView)
```

AST · строки 132–139

```
134 Вызывает TreeView->SetItemExpansion(Track, Track->GetIsExpanded())
135 Вызывает Track->IterateSubTracks([&TreeView](TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SubTrack) { RestoreExpansion(SubTrack, TreeView); })
```

<a id="sym-748228"></a>

## UE::StateTreeDebugger::RestoreExpansion::__anon504b2ef30402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 136 · function

```
UE::StateTreeDebugger::RestoreExpansion::__anon504b2ef30402(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SubTrack)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [&TreeView]
137 Вызывает RestoreExpansion(SubTrack, TreeView)
```

<a id="sym-748229"></a>

## SStateTreeDebuggerInstanceTree::RestoreExpansion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 142 · function

```
void SStateTreeDebuggerInstanceTree::RestoreExpansion()
```

AST · строки 142–148

```
144 Перебор — for (const auto& Track : *InstanceTracks)
146   Вызывает UE::StateTreeDebugger::RestoreExpansion(Track, TreeView)
```

<a id="sym-748230"></a>

## SStateTreeDebuggerInstanceTree::Refresh

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.cpp, строка 150 · function

```
void SStateTreeDebuggerInstanceTree::Refresh()
```

AST · строки 150–159

```
152 Вызывает TreeView->RebuildList()
154 Если (InstanceTracks)
157   Вызывает RestoreExpansion()
```

<a id="sym-748231"></a>

## SStateTreeDebuggerInstanceTree::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 22 · function

```
SStateTreeDebuggerInstanceTree::SLATE_BEGIN_ARGS(SStateTreeDebuggerInstanceTree)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-748232"></a>

## SStateTreeDebuggerInstanceTree::SLATE_ARGUMENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 23 · prototype

```
SStateTreeDebuggerInstanceTree::SLATE_ARGUMENT(TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> *,InstanceTracks)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-748233"></a>

## SStateTreeDebuggerInstanceTree::SLATE_ARGUMENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 24 · prototype

```
SStateTreeDebuggerInstanceTree::SLATE_ARGUMENT(TSharedPtr<SScrollBar>,ExternalScrollBar)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-748234"></a>

## SStateTreeDebuggerInstanceTree::SLATE_EVENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 25 · prototype

```
SStateTreeDebuggerInstanceTree::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-748235"></a>

## SStateTreeDebuggerInstanceTree::~SStateTreeDebuggerInstanceTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 33 · prototype

```
SStateTreeDebuggerInstanceTree::~SStateTreeDebuggerInstanceTree()
```

[Разбор связанной реализации](symbols-0749.md#sym-748216)

<a id="sym-748236"></a>

## SStateTreeDebuggerInstanceTree::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 35 · prototype

```
void SStateTreeDebuggerInstanceTree::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0749.md#sym-748224)

<a id="sym-748237"></a>

## SStateTreeDebuggerInstanceTree::Refresh

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 37 · prototype

```
void SStateTreeDebuggerInstanceTree::Refresh()
```

[Разбор связанной реализации](symbols-0749.md#sym-748230)

<a id="sym-748238"></a>

## SStateTreeDebuggerInstanceTree::RestoreExpansion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 38 · prototype

```
void SStateTreeDebuggerInstanceTree::RestoreExpansion()
```

[Разбор связанной реализации](symbols-0749.md#sym-748229)

<a id="sym-748239"></a>

## SStateTreeDebuggerInstanceTree::GetSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 40 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SStateTreeDebuggerInstanceTree::GetSelection() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748220)

<a id="sym-748240"></a>

## SStateTreeDebuggerInstanceTree::SetSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 41 · prototype

```
void SStateTreeDebuggerInstanceTree::SetSelection(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> & SelectedItem) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748221)

<a id="sym-748241"></a>

## SStateTreeDebuggerInstanceTree::ScrollTo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 42 · prototype

```
void SStateTreeDebuggerInstanceTree::ScrollTo(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> & SelectedItem) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748222)

<a id="sym-748242"></a>

## SStateTreeDebuggerInstanceTree::ScrollTo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 43 · prototype

```
void SStateTreeDebuggerInstanceTree::ScrollTo(double ScrollOffset) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748223)

<a id="sym-748243"></a>

## SStateTreeDebuggerInstanceTree::GenerateTreeRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 46 · prototype

```
TSharedRef<ITableRow> SStateTreeDebuggerInstanceTree::GenerateTreeRow(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748217)

<a id="sym-748244"></a>

## SStateTreeDebuggerInstanceTree::TreeExpansionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerInstanceTree.h, строка 47 · prototype

```
void SStateTreeDebuggerInstanceTree::TreeExpansionChanged(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> Item,bool bShouldBeExpanded) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748219)

<a id="sym-748245"></a>

## SRewindDebuggerTimelineTableRow::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 19 · function

```
SRewindDebuggerTimelineTableRow::SLATE_BEGIN_ARGS(SRewindDebuggerTimelineTableRow)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-748246"></a>

## SRewindDebuggerTimelineTableRow::SLATE_END_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 20 · function

```
SRewindDebuggerTimelineTableRow::SLATE_END_ARGS()
```

Границы Ctags · строки 20–28

```
25 Вызывает STableRow::Construct(STableRow::FArguments(), InOwnerTableView)
27 Вызывает SetExpanderArrowVisibility(EVisibility::Collapsed)
```

<a id="sym-748247"></a>

## SRewindDebuggerTimelineTableRow::GetIndentLevel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 30 · function

```
int32 SRewindDebuggerTimelineTableRow::GetIndentLevel() const
```

AST · строки 30–34

```
33 Возвращает 0
```

<a id="sym-748248"></a>

## SStateTreeDebuggerTimelines::SStateTreeDebuggerTimelines

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 41 · function

```
SStateTreeDebuggerTimelines::SStateTreeDebuggerTimelines()
```

AST · строки 41–44

```
42 Инициализирует — : SSimpleTimeSlider()
43 Пустое тело функции.
```

<a id="sym-748249"></a>

## SStateTreeDebuggerTimelines::~SStateTreeDebuggerTimelines

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 46 · function

```
SStateTreeDebuggerTimelines::~SStateTreeDebuggerTimelines()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-748250"></a>

## SStateTreeDebuggerTimelines::SetSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 50 · function

```
void SStateTreeDebuggerTimelines::SetSelection(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> & SelectedItem)
```

Передаёт управление InstanceTreeView->SetSelection с аргументами SelectedItem. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает InstanceTreeView->SetSelection(SelectedItem)
```

<a id="sym-748251"></a>

## SStateTreeDebuggerTimelines::ScrollTo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 55 · function

```
void SStateTreeDebuggerTimelines::ScrollTo(const double ScrollOffset)
```

AST · строки 55–58

```
57 Вызывает InstanceTreeView->SetScrollOffset(static_cast<float>(ScrollOffset))
```

<a id="sym-748252"></a>

## SStateTreeDebuggerTimelines::GenerateTreeRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 60 · function

```
TSharedRef<ITableRow> SStateTreeDebuggerTimelines::GenerateTreeRow(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 60–73

```
62 Объявляет — const TSharedPtr<SRewindDebuggerTimelineTableRow> Track = SNew(SRewindDebuggerTimelineTableRow, OwnerTable);
63 Объявляет — TSharedPtr<SWidget> TimelineView = InItem->GetTimelineView();
65 Если (!TimelineView.IsValid())
67   Записывает в TimelineView значение SNew(SSpacer).Size(FVector2D(100, 20))
70 Вызывает Track->SetContent(TimelineView.ToSharedRef())
72 Возвращает Track.ToSharedRef()
```

<a id="sym-748253"></a>

## UE::StateTreeDebugger::TimelineViewGetChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 77 · function

```
void UE::StateTreeDebugger::TimelineViewGetChildren(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> & OutChildren)
```

AST · строки 77–86

```
79 Вызывает InItem->IterateSubTracks([&OutChildren](TSharedPtr<RewindDebugger::FRewindDebuggerTrack> Track) { if (Track->IsVisible()) { OutChildren.Add(Track); } })
```

<a id="sym-748254"></a>

## UE::StateTreeDebugger::TimelineViewGetChildren::__anon5ef7ac180102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 80 · function

```
UE::StateTreeDebugger::TimelineViewGetChildren::__anon5ef7ac180102(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> Track)
```

Лямбда AST · строки 80–85

```
79 Захват лямбды — [&OutChildren]
81 Если (Track->IsVisible())
83   Вызывает OutChildren.Add(Track)
```

<a id="sym-748255"></a>

## SStateTreeDebuggerTimelines::TreeExpansionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 89 · function

```
void SStateTreeDebuggerTimelines::TreeExpansionChanged(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,bool bShouldBeExpanded)
```

AST · строки 89–93

```
91 Вызывает InItem->SetIsExpanded(bShouldBeExpanded)
92 Вызывает OnExpansionChanged.ExecuteIfBound()
```

<a id="sym-748256"></a>

## SStateTreeDebuggerTimelines::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 95 · function

```
void SStateTreeDebuggerTimelines::Construct(const FArguments & InArgs)
```

AST · строки 95–123

```
97 Вызывает SSimpleTimeSlider::Construct(SSimpleTimeSlider::FArguments() .ViewRange(InArgs._ViewRange) .OnViewRangeChanged(InArgs._OnViewRangeChanged) .ClampRange(InArgs._ClampRange) .ScrubPosition(InArgs._ScrubPosition) .OnScrubPositionChanged(InArgs._OnScrubPositionChanged))
104 Записывает в InstanceTracks значение InArgs._InstanceTracks
106 Записывает в OnExpansionChanged значение InArgs._OnExpansionChanged
108 Записывает в InstanceTreeView значение SNew(STreeView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>) .OnSelectionChanged(InArgs._OnSelectionChanged) .TreeItemsSource(InstanceTracks) .OnGenerateRow(this, &SStateTreeDebuggerTimelines::GenerateTreeRow) .OnGetChildren_Static(&UE::StateTreeDebugger::TimelineViewGetChildren) .OnExpansionChanged(this, &SStateTreeDebuggerTimelines::TreeExpansionChanged) .SelectionMode(ESelectionMode::Single) .AllowOverscroll(EAllowOverscroll::No) .ExternalScrollbar(InArgs._ExternalScrollbar) .OnTreeViewScrolled(InArgs._OnScrolled)
119 Операция — ChildSlot [ InstanceTreeView.ToSharedRef() ]
```

<a id="sym-748257"></a>

## SStateTreeDebuggerTimelines::OnPaint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 125 · function

```
int32 SStateTreeDebuggerTimelines::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 125–161

```
127 Объявляет — const TRange<double> LocalViewRange = ViewRange.Get();
128 Объявляет — const FScrubRangeToScreen RangeToScreen( LocalViewRange, AllottedGeometry.GetLocalSize() );
131 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled(bParentEnabled))
134 Объявляет — FDrawTickArgs TickArgs;
135 Записывает в TickArgs.AllottedGeometry значение AllottedGeometry
136 Записывает в TickArgs.bOnlyDrawMajorTicks значение true
137 Записывает в TickArgs.TickColor значение FLinearColor(0.2f,0.2f,0.2f,0.2f)
138 Записывает в TickArgs.ClippingRect значение MyCullingRect
139 Записывает в TickArgs.DrawEffects значение ESlateDrawEffect::None
140 Записывает в TickArgs.StartLayer значение ++LayerId
141 Записывает в TickArgs.TickOffset значение 0
142 Записывает в TickArgs.MajorTickHeight значение AllottedGeometry.Size.Y
143 Вызывает DrawTicks(OutDrawElements, RangeToScreen, TickArgs)
146 Объявляет — const float XPos = RangeToScreen.InputToLocalX(static_cast<float>(ScrubPosition.Get()));
148 Объявляет — const TArray<FVector2D> Points {{XPos, 0}, { XPos, AllottedGeometry.Size.Y}};
150 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::None, FLinearColor::White, false )
160 Возвращает LayerId
```

<a id="sym-748258"></a>

## SStateTreeDebuggerTimelines::ComputeDesiredSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 163 · function

```
FVector2D SStateTreeDebuggerTimelines::ComputeDesiredSize(float X) const
```

AST · строки 163–171

```
165 Объявляет — FVector2D DefaultSize = SSimpleTimeSlider::ComputeDesiredSize(X);
166 Если (InstanceTracks && InstanceTracks->Num() > 0)
168   Возвращает FVector2D(InstanceTracks->Num() * DefaultSize[0], InstanceTracks->Num() * DefaultSize[1])
170 Возвращает DefaultSize
```

<a id="sym-748259"></a>

## UE::StateTreeDebugger::RestoreTimelineExpansion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 175 · function

```
void UE::StateTreeDebugger::RestoreTimelineExpansion(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> & Track,TSharedPtr<STreeView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>> & TreeView)
```

AST · строки 175–182

```
177 Вызывает TreeView->SetItemExpansion(Track, Track->GetIsExpanded())
178 Вызывает Track->IterateSubTracks([&TreeView](const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& SubTrack) { RestoreTimelineExpansion(SubTrack, TreeView); })
```

<a id="sym-748260"></a>

## UE::StateTreeDebugger::RestoreTimelineExpansion::__anon5ef7ac180202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 179 · function

```
UE::StateTreeDebugger::RestoreTimelineExpansion::__anon5ef7ac180202(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& SubTrack)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [&TreeView]
180 Вызывает RestoreTimelineExpansion(SubTrack, TreeView)
```

<a id="sym-748261"></a>

## SStateTreeDebuggerTimelines::RestoreExpansion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 185 · function

```
void SStateTreeDebuggerTimelines::RestoreExpansion()
```

AST · строки 185–191

```
187 Перебор — for (const auto& Track : *InstanceTracks)
189   Вызывает UE::StateTreeDebugger::RestoreTimelineExpansion(Track, InstanceTreeView)
```

<a id="sym-748262"></a>

## SStateTreeDebuggerTimelines::Refresh

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.cpp, строка 193 · function

```
void SStateTreeDebuggerTimelines::Refresh()
```

AST · строки 193–202

```
195 Вызывает InstanceTreeView->RebuildList()
197 Если (InstanceTracks)
200   Вызывает RestoreExpansion()
```

<a id="sym-748263"></a>

## SStateTreeDebuggerTimelines::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 21 · function

```
SStateTreeDebuggerTimelines::SLATE_BEGIN_ARGS(SStateTreeDebuggerTimelines)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-748264"></a>

## SStateTreeDebuggerTimelines::SLATE_ARGUMENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 23 · prototype

```
SStateTreeDebuggerTimelines::SLATE_ARGUMENT(TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> *,InstanceTracks)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-748265"></a>

## SStateTreeDebuggerTimelines::SLATE_ARGUMENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 24 · prototype

```
SStateTreeDebuggerTimelines::SLATE_ARGUMENT(TSharedPtr<SScrollBar>,ExternalScrollbar)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-748266"></a>

## SStateTreeDebuggerTimelines::SLATE_ATTRIBUTE

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 34 · prototype

```
SStateTreeDebuggerTimelines::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
View time range
```

<a id="sym-748267"></a>

## SStateTreeDebuggerTimelines::SLATE_ATTRIBUTE

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 37 · prototype

```
SStateTreeDebuggerTimelines::SLATE_ATTRIBUTE(TRange<double>,ClampRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Clamp time range
```

<a id="sym-748268"></a>

## SStateTreeDebuggerTimelines::SLATE_EVENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 40 · prototype

```
SStateTreeDebuggerTimelines::SLATE_EVENT(FOnScrubPositionChanged,OnScrubPositionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the scrub position changes
```

<a id="sym-748269"></a>

## SStateTreeDebuggerTimelines::SLATE_EVENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 43 · prototype

```
SStateTreeDebuggerTimelines::SLATE_EVENT(FSimpleDelegate,OnBeginScrubberMovement)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called right before the scrubber begins to move
```

<a id="sym-748270"></a>

## SStateTreeDebuggerTimelines::SLATE_EVENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 46 · prototype

```
SStateTreeDebuggerTimelines::SLATE_EVENT(FSimpleDelegate,OnEndScrubberMovement)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called right after the scrubber handle is released by the user
```

<a id="sym-748271"></a>

## SStateTreeDebuggerTimelines::SLATE_EVENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 49 · prototype

```
SStateTreeDebuggerTimelines::SLATE_EVENT(FOnRangeChanged,OnViewRangeChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the view range changes
```

<a id="sym-748272"></a>

## SStateTreeDebuggerTimelines::SStateTreeDebuggerTimelines

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 56 · prototype

```
SLATE_END_ARGS () SStateTreeDebuggerTimelines::SStateTreeDebuggerTimelines()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-748273"></a>

## SStateTreeDebuggerTimelines::~SStateTreeDebuggerTimelines

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 57 · prototype

```
SStateTreeDebuggerTimelines::~SStateTreeDebuggerTimelines()
```

[Разбор связанной реализации](symbols-0749.md#sym-748249)

<a id="sym-748274"></a>

## SStateTreeDebuggerTimelines::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 64 · prototype

```
void SStateTreeDebuggerTimelines::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0749.md#sym-748256)

Комментарий исходника

```
Constructs the application.

@param InArgs The Slate argument list.
```

<a id="sym-748275"></a>

## SStateTreeDebuggerTimelines::Refresh

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 66 · prototype

```
void SStateTreeDebuggerTimelines::Refresh()
```

[Разбор связанной реализации](symbols-0749.md#sym-748262)

<a id="sym-748276"></a>

## SStateTreeDebuggerTimelines::RestoreExpansion

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 67 · prototype

```
void SStateTreeDebuggerTimelines::RestoreExpansion()
```

[Разбор связанной реализации](symbols-0749.md#sym-748261)

<a id="sym-748277"></a>

## SStateTreeDebuggerTimelines::SetSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 69 · prototype

```
void SStateTreeDebuggerTimelines::SetSelection(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> & SelectedItem)
```

[Разбор связанной реализации](symbols-0749.md#sym-748250)

<a id="sym-748278"></a>

## SStateTreeDebuggerTimelines::ScrollTo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 70 · prototype

```
void SStateTreeDebuggerTimelines::ScrollTo(double ScrollOffset)
```

[Разбор связанной реализации](symbols-0749.md#sym-748251)

<a id="sym-748279"></a>

## SStateTreeDebuggerTimelines::OnPaint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 72 · prototype

```
int32 SStateTreeDebuggerTimelines::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748257)

<a id="sym-748280"></a>

## SStateTreeDebuggerTimelines::ComputeDesiredSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 75 · prototype

```
FVector2D SStateTreeDebuggerTimelines::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748258)

<a id="sym-748281"></a>

## SStateTreeDebuggerTimelines::GenerateTreeRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 78 · prototype

```
TSharedRef<ITableRow> SStateTreeDebuggerTimelines::GenerateTreeRow(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0749.md#sym-748252)

<a id="sym-748282"></a>

## SStateTreeDebuggerTimelines::TreeExpansionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerTimelines.h, строка 79 · prototype

```
void SStateTreeDebuggerTimelines::TreeExpansionChanged(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0749.md#sym-748255)

<a id="sym-748283"></a>

## SStateTreeDebuggerView::~SStateTreeDebuggerView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 38 · function

```
SStateTreeDebuggerView::~SStateTreeDebuggerView()
```

AST · строки 38–60

```
40 Если (StateTreeViewModel)
42   Вызывает StateTreeViewModel->RemoveAllBreakpoints()
45 Вызывает UE::StateTree::Delegates::OnTracingStateChanged.RemoveAll(this)
47 Вызывает check(Debugger)
48 Вызывает Debugger->OnScrubStateChanged.Unbind()
49 Вызывает Debugger->OnBreakpointHit.Unbind()
50 Вызывает Debugger->OnNewSession.Unbind()
51 Вызывает Debugger->OnNewInstance.Unbind()
53 Вызывает Debugger->ClearSelection()
55 Вызывает FEditorDelegates::BeginPIE.Remove(BeginPIEHandle)
56 Вызывает FEditorDelegates::PausePIE.Remove(PausePIEHandle)
57 Вызывает FEditorDelegates::ResumePIE.Remove(ResumePIEHandle)
58 Вызывает FEditorDelegates::SingleStepPIE.Remove(SingleStepPIEHandle)
59 Вызывает FEditorDelegates::ShutdownPIE.Remove(ShutdownPIEHandle)
```

<a id="sym-748284"></a>

## SStateTreeDebuggerView::StartRecording

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 62 · function

```
void SStateTreeDebuggerView::StartRecording()
```

AST · строки 62–77

```
64 Если (CanStartRecording())
66   Вызывает check(Debugger)
67   Вызывает Debugger->ClearSelection()
71   Вызывает Debugger->StopSessionAnalysis()
75   Записывает в bRecording значение Debugger->RequestAnalysisOfEditorSession()
```

<a id="sym-748285"></a>

## SStateTreeDebuggerView::StopRecording

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 79 · function

```
void SStateTreeDebuggerView::StopRecording()
```

AST · строки 79–87

```
81 Если (CanStopRecording())
84   Объявляет — IStateTreeModule& StateTreeModule = FModuleManager::GetModuleChecked<IStateTreeModule>("StateTreeModule");
85   Вызывает StateTreeModule.StopTraces()
```

<a id="sym-748286"></a>

## SStateTreeDebuggerView::HandleTracesStateChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 89 · function

```
void SStateTreeDebuggerView::HandleTracesStateChanged(const EStateTreeTraceStatus TraceStatus)
```

AST · строки 89–99

```
91 Если (TraceStatus == EStateTreeTraceStatus::TracesStarted)
93   Записывает в bRecording значение true
95 Иначе
97   Вызывает HandleTracesStopped()
```

<a id="sym-748287"></a>

## SStateTreeDebuggerView::HandleTracesStopped

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 101 · function

```
void SStateTreeDebuggerView::HandleTracesStopped()
```

AST · строки 101–120

```
103 Записывает в bRecording значение false
106 Вызывает check(Debugger)
107 Записывает в MaxTrackRecordingDuration значение FMath::Max(MaxTrackRecordingDuration, ExtrapolatedRecordedWorldTime)
110 Перебор — for (const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& DebugTrack : InstanceOwnerTracks)
112   Если (FStateTreeDebuggerBaseTrack* StateTreeTrack = static_cast<FStateTreeDebuggerBaseTrack*>(DebugTrack.Get()))
114     Вызывает StateTreeTrack->MarkAsStale(ExtrapolatedRecordedWorldTime)
119 Записывает в ExtrapolatedRecordedWorldTime значение 0
```

<a id="sym-748288"></a>

## SStateTreeDebuggerView::CanResumeDebuggerAnalysis

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 122 · function

```
bool SStateTreeDebuggerView::CanResumeDebuggerAnalysis() const
```

AST · строки 122–126

```
124 Вызывает check(Debugger)
125 Возвращает Debugger->IsAnalysisSessionPaused() && Debugger->HasHitBreakpoint()
```

<a id="sym-748289"></a>

## SStateTreeDebuggerView::ResumeDebuggerAnalysis

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 128 · function

```
void SStateTreeDebuggerView::ResumeDebuggerAnalysis() const
```

AST · строки 128–144

```
130 Вызывает check(Debugger)
131 Если (Debugger->IsAnalysisSessionPaused())
133   Вызывает Debugger->ResumeSessionAnalysis()
137 Если (FPlayWorldCommands::Get().ResumePlaySession.IsValid())
139   Если (CommandList->CanExecuteAction(FPlayWorldCommands::Get().ResumePlaySession.ToSharedRef()))
141     Вызывает CommandList->ExecuteAction(FPlayWorldCommands::Get().ResumePlaySession.ToSharedRef())
```

<a id="sym-748290"></a>

## SStateTreeDebuggerView::CanResetTracks

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 146 · function

```
bool SStateTreeDebuggerView::CanResetTracks() const
```

AST · строки 146–149

```
148 Возвращает !InstanceOwnerTracks.IsEmpty()
```

<a id="sym-748291"></a>

## SStateTreeDebuggerView::ResetTracks

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 151 · function

```
void SStateTreeDebuggerView::ResetTracks()
```

AST · строки 151–170

```
153 Вызывает InstanceOwnerTracks.Reset()
155 Вызывает check(Debugger)
156 Вызывает Debugger->ResetEventCollections()
158 Записывает в MaxTrackRecordingDuration значение 0
161 Если (InstancesTreeView)
163   Вызывает InstancesTreeView->Refresh()
166 Если (InstanceTimelinesTreeView)
168   Вызывает InstanceTimelinesTreeView->Refresh()
```

<a id="sym-748292"></a>

## SStateTreeDebuggerView::OnPIEStarted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 172 · function

```
void SStateTreeDebuggerView::OnPIEStarted(const bool bIsSimulating)
```

AST · строки 172–179

```
174 Если (UStateTreeEditorSettings::Get().bEnableLegacyDebuggerWindow && UStateTreeEditorSettings::Get().bShouldDebuggerAutoRecordOnPIE)
177   Вызывает StartRecording()
```

<a id="sym-748293"></a>

## SStateTreeDebuggerView::OnPIEStopped

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 181 · function

```
void SStateTreeDebuggerView::OnPIEStopped(const bool bIsSimulating)
```

AST · строки 181–190

```
183 Если (UStateTreeEditorSettings::Get().bEnableLegacyDebuggerWindow)
185   Вызывает StopRecording()
188 Вызывает check(Debugger)
189 Вызывает Debugger->StopSessionAnalysis()
```

<a id="sym-748294"></a>

## SStateTreeDebuggerView::OnPIEPaused

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 192 · function

```
void SStateTreeDebuggerView::OnPIEPaused(const bool bIsSimulating) const
```

AST · строки 192–196

```
194 Вызывает check(Debugger)
195 Вызывает Debugger->PauseSessionAnalysis()
```

<a id="sym-748295"></a>

## SStateTreeDebuggerView::OnPIEResumed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 198 · function

```
void SStateTreeDebuggerView::OnPIEResumed(const bool bIsSimulating) const
```

AST · строки 198–202

```
200 Вызывает check(Debugger)
201 Вызывает Debugger->ResumeSessionAnalysis()
```

<a id="sym-748296"></a>

## SStateTreeDebuggerView::OnPIESingleStepped

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 204 · function

```
void SStateTreeDebuggerView::OnPIESingleStepped(bool bSimulating) const
```

AST · строки 204–208

```
206 Вызывает check(Debugger)
207 Вызывает Debugger->SyncToCurrentSessionDuration()
```

<a id="sym-748297"></a>

## SStateTreeDebuggerView::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 210 · function

```
void SStateTreeDebuggerView::Construct(const FArguments & InArgs,const TNotNull<const UStateTree * > InStateTree,const TSharedRef<FStateTreeViewModel> & InStateTreeViewModel,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 210–262

```
215 Записывает в CommandList значение InCommandList
217 Записывает в StateTreeViewModel значение InStateTreeViewModel
218 Записывает в StateTree значение InStateTree
219 Записывает в StateTreeEditorData значение Cast<UStateTreeEditorData>(InStateTree->EditorData.Get())
220 Записывает в Debugger значение InStateTreeViewModel->GetDebugger()
221 Вызывает check(Debugger)
223 Объявляет — const IStateTreeModule& StateTreeModule = FModuleManager::GetModuleChecked<IStateTreeModule>("StateTreeModule");
224 Записывает в bRecording значение StateTreeModule.IsTracing()
225 Вызывает UE::StateTree::Delegates::OnTracingStateChanged.AddSP(this, &SStateTreeDebuggerView::HandleTracesStateChanged)
227 Вызывает Debugger->OnBreakpointHit.BindSP(this, &SStateTreeDebuggerView::OnBreakpointHit, InCommandList)
230 Если (FPlayWorldCommandCallbacks::HasPlayWorldAndPaused())
232   Вызывает Debugger->PauseSessionAnalysis()
235 Записывает в BeginPIEHandle значение FEditorDelegates::BeginPIE.AddSP(this, &SStateTreeDebuggerView::OnPIEStarted)
236 Записывает в PausePIEHandle значение FEditorDelegates::PausePIE.AddSP(this, &SStateTreeDebuggerView::OnPIEPaused)
237 Записывает в ResumePIEHandle значение FEditorDelegates::ResumePIE.AddSP(this, &SStateTreeDebuggerView::OnPIEResumed)
238 Записывает в SingleStepPIEHandle значение FEditorDelegates::SingleStepPIE.AddSP(this, &SStateTreeDebuggerView::OnPIESingleStepped)
240 Записывает в ShutdownPIEHandle значение FEditorDelegates::ShutdownPIE.AddSP(this, &SStateTreeDebuggerView::OnPIEStopped)
242 Если (GetDefault<UStateTreeEditorSettings>()->bEnableLegacyDebuggerWindow)
244   Вызывает ConstructLegacyView(InCommandList)
246 Иначе
248   Вызывает ConstructView(InCommandList)
251 Если (bRecording && !Debugger->IsAnalysisSessionActive())
255   Объявляет — TArray<FStateTreeDebugger::FTraceDescriptor> TraceDescriptors;
256   Вызывает Debugger->GetLiveTraces(TraceDescriptors)
257   Если (TraceDescriptors.Num() == 1)
259     Вызывает Debugger->RequestSessionAnalysis(TraceDescriptors.Last())
```

<a id="sym-748298"></a>

## SStateTreeDebuggerView::ConstructLegacyView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 264 · function

```
void SStateTreeDebuggerView::ConstructLegacyView(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 264–535

```
268 Вызывает UE::StateTree::Delegates::OnPostCompile.AddSPLambda(this, [this](const UStateTree& RecompiledStateTree) { if (StateTree == &RecompiledStateTree) { ResetTracks(); } })
277 Вызывает Debugger->OnNewSession.BindSP(this, &SStateTreeDebuggerView::OnNewSession)
278 Вызывает Debugger->OnNewInstance.BindSP(this, &SStateTreeDebuggerView::OnNewInstance)
279 Вызывает Debugger->OnScrubStateChanged.BindSP(this, &SStateTreeDebuggerView::OnDebuggerScrubStateChanged)
282 Записывает в ScrubTimeAttribute значение TAttribute<double>(StateTreeViewModel->GetDebugger(), &FStateTreeDebugger::GetScrubTime)
285 Вызывает BindDebuggerToolbarCommands(InCommandList)
288 Вызывает InCommandList->Append(FPlayWorldCommands::GlobalPlayWorldActions.ToSharedRef())
291 Объявляет — FSlimHorizontalToolBarBuilder LeftToolbar(InCommandList, FMultiBoxCustomization::None, /*InExtender*/ nullptr, /*InForceSmallIcons*/ true);
292 Вызывает LeftToolbar.BeginSection(TEXT("Debugging"))
294 Вызывает LeftToolbar.BeginStyleOverride(FName("Toolbar.BackplateLeft"))
295 Объявляет — const FPlayWorldCommands& PlayWorldCommands = FPlayWorldCommands::Get();
296 Вызывает LeftToolbar.AddToolBarButton(PlayWorldCommands.RepeatLastPlay)
297 Вызывает LeftToolbar.AddToolBarButton(PlayWorldCommands.PausePlaySession, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlayWorld.PausePlaySession.Small"))
299 Вызывает LeftToolbar.AddToolBarButton(PlayWorldCommands.ResumePlaySession, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlayWorld.ResumePlaySession.Small"))
301 Вызывает LeftToolbar.BeginStyleOverride(FName("Toolbar.BackplateRight"))
302 Вызывает LeftToolbar.AddToolBarButton(PlayWorldCommands.StopPlaySession, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlayWorld.StopPlaySession.Small"))
304 Вызывает LeftToolbar.EndStyleOverride()
306 Вызывает LeftToolbar.AddSeparator()
308 Объявляет — const FStateTreeDebuggerCommands& DebuggerCommands = FStateTreeDebuggerCommands::Get();
309 Вызывает LeftToolbar.AddToolBarButton(DebuggerCommands.StartRecording)
310 Вызывает LeftToolbar.AddToolBarButton(DebuggerCommands.StopRecording)
312 Вызывает LeftToolbar.AddSeparator()
314 Вызывает LeftToolbar.AddToolBarButton(DebuggerCommands.ResumeDebuggerAnalysis)
316 Вызывает LeftToolbar.AddToolBarButton(DebuggerCommands.PreviousFrameWithStateChange)
317 Вызывает LeftToolbar.AddToolBarButton(DebuggerCommands.PreviousFrameWithEvents)
318 Вызывает LeftToolbar.AddToolBarButton(DebuggerCommands.NextFrameWithEvents)
319 Вызывает LeftToolbar.AddToolBarButton(DebuggerCommands.NextFrameWithStateChange)
321 Вызывает LeftToolbar.AddToolBarButton(DebuggerCommands.ResetTracks)
323 Вызывает LeftToolbar.EndSection()
325 Объявляет — FSlimHorizontalToolBarBuilder RightToolbar(nullptr, FMultiBoxCustomization::None);
326 Вызывает RightToolbar.BeginSection("Auto-Scroll")
328 Объявляет — FUIAction AutoScrollToggleButtonAction;
329 Вызывает AutoScrollToggleButtonAction.GetActionCheckState.BindSPLambda(this, [&bAutoScroll=bAutoScroll] { return bAutoScroll ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
333 Вызывает AutoScrollToggleButtonAction.ExecuteAction.BindSPLambda(this, [&bAutoScroll=bAutoScroll] { bAutoScroll = !bAutoScroll; })
338 Вызывает RightToolbar.AddToolBarButton ( AutoScrollToggleButtonAction, NAME_None, TAttribute<FText>(), LOCTEXT("AutoScrollToolTip", "Auto-Scroll"), FSlateIcon(FStateTreeEditorStyle::Get().GetStyleSetName(), "StateTreeEditor.AutoScroll"), EUserInterfaceActionType::ToggleButton)
347 Вызывает RightToolbar.EndSection()
350 Объявляет — FSlimHorizontalToolBarBuilder FrameDetailsToolbar(nullptr, FMultiBoxCustomization::None);
351 Вызывает FrameDetailsToolbar.BeginSection("FrameDetails")
353 Вызывает FrameDetailsToolbar.AddWidget(SNew(STextBlock).Text(FText::FromString(GetNameSafe(StateTree.Get()))))
355 Вызывает FrameDetailsToolbar.EndSection()
358 Объявляет — const TSharedRef<SWidget> TraceSelectionBox = SNew(SComboButton) .OnGetMenuContent(this, &SStateTreeDebuggerView::OnGetDebuggerTracesMenu) .ButtonContent() [ SNew(STextBlock) .ToolTipText(LOCTEXT("SelectTraceSession", "Pick trace session to debug")) .Text_Lambda([Debugger = Debugger]() { check(Debugger); return Debugger->GetSelectedTraceDescription(); }) ];
371 Объявляет — const TSharedPtr<SScrollBar> ScrollBar = SNew(SScrollBar);
374 Записывает в InstancesTreeView значение SNew(SStateTreeDebuggerInstanceTree) .ExternalScrollBar(ScrollBar) .OnExpansionChanged_Lambda([this]() { InstanceTimelinesTreeView->RestoreExpansion(); }) .OnScrolled_Lambda([this](double ScrollOffset) { InstanceTimelinesTreeView->ScrollTo(ScrollOffset); }) .InstanceTracks(&InstanceOwnerTracks) .OnSelectionChanged_Lambda([this](TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SelectedItem, ESelectInfo::Type SelectInfo) { InstanceTimelinesTreeView->SetSelection(SelectedItem); if (FStateTreeDebuggerBaseTrack* StateTreeTrack = static_cast<FStateTreeDebuggerBaseTrack*>(SelectedItem.Get())) { StateTreeTrack->OnSelected(); } })
393 Записывает в InstanceTimelinesTreeView значение SNew(SStateTreeDebuggerTimelines) .ExternalScrollbar(ScrollBar) .OnExpansionChanged_Lambda([this]() { InstancesTreeView->RestoreExpansion(); }) .OnScrolled_Lambda([this](double ScrollOffset) { InstancesTreeView->ScrollTo(ScrollOffset); }) .InstanceTracks(&InstanceOwnerTracks) .ViewRange_Lambda([this]() { return ViewRange; }) .ClampRange_Lambda([this]() { return TRange<double>(0, MaxTrackRecordingDuration); }) .OnViewRangeChanged_Lambda([this](TRange<double> NewRange) { ViewRange = NewRange; }) .ScrubPosition(ScrubTimeAttribute) .OnScrubPositionChanged_Lambda([this](double NewScrubTime, bool bIsScrubbing) { OnTimeLineScrubPositionChanged(NewScrubTime, bIsScrubbing); })
404 Операция — ChildSlot [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillContentWidth(1.f) [ LeftToolbar.MakeWidget() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillContentWidth(1.f) [ RightToolbar.MakeWidget() ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(HeaderSplitter, SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(0.2f) .Resizable(false) [ TraceSelectionBox ] + SSplitter::Slot() .Resizable(false) [ SNew(SSimpleTimeSlider) .DesiredSize({100, 24}) .ClampRangeHighlightSize(0.15f) .ClampRangeHighlightColor(FLinearColor::Red.CopyWithNewOpacity(0.5f)) .ScrubPosition(ScrubTimeAttribute) .ViewRange_Lambda([this]() { return ViewRange; }) .OnViewRangeChanged_Lambda([this](TRange<double> NewRange) { ViewRange = NewRange; }) .ClampRange_Lambda([this]() { return TRange<double>(0, MaxTrackRecordingDuration); }) .OnScrubPositionChanged_Lambda([this](double NewScrubTime, bool bIsScrubbing) { OnTimeLineScrubPositionChanged(NewScrubTime, bIsScrubbing); }) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(TreeViewsSplitter, SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(0.2f) .OnSlotResized_Lambda([this](float Size) { // Sync both header and content TreeViewsSplitter->SlotAt(0).SetSizeValue(Size); HeaderSplitter->SlotAt(0).SetSizeValue(Size); }) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) + SScrollBox::Slot() .FillSize(1.0f) [ InstancesTreeView.ToSharedRef() ] ] + SSplitter::Slot() .OnSlotResized_Lambda([this](float Size) { TreeViewsSplitter->SlotAt(1).SetSizeValue(Size); HeaderSplitter->SlotAt(1).SetSizeValue(Size); }) [ SNew(SOverlay) + SOverlay::Slot() [ InstanceTimelinesTreeView.ToSharedRef() ] + SOverlay::Slot().HAlign(HAlign_Right) [ ScrollBar.ToSharedRef() ] ] ] ] + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ FrameDetailsToolbar.MakeWidget() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(EventsView, UE::StateTreeDebugger::SFrameEventsView, StateTree.Get()) ] ] ] ] ]
521 Если (Debugger->IsAnalysisSessionActive())
526   Объявляет — TArray<const TSharedRef<const UE::StateTreeDebugger::FInstanceDescriptor>> InstanceDescriptors;
527   Вызывает Debugger->GetSessionInstanceDescriptors(InstanceDescriptors)
528   Перебор — for (const TSharedRef<const UE::StateTreeDebugger::FInstanceDescriptor>& InstanceDescriptor : InstanceDescriptors)
530     Вызывает OnNewInstance(InstanceDescriptor->Id)
533   Вызывает Debugger->SetScrubTime(Debugger->GetScrubTime())
```

<a id="sym-748299"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 269 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490102(const UStateTree& RecompiledStateTree)
```

Лямбда AST · строки 269–274

```
268 Захват лямбды — [this]
270 Если (StateTree == &RecompiledStateTree)
272   Вызывает ResetTracks()
```

<a id="sym-748300"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 330 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490202
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [&bAutoScroll=bAutoScroll]
331 Возвращает bAutoScroll ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-748301"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 334 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490302
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [&bAutoScroll=bAutoScroll]
335 Записывает в bAutoScroll значение !bAutoScroll
```

<a id="sym-748302"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 365 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490402()
```

Лямбда AST · строки 365–368

```
364 Захват лямбды — [Debugger = Debugger]
366 Вызывает check(Debugger)
367 Возвращает Debugger->GetSelectedTraceDescription()
```

<a id="sym-748303"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 376 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490502()
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — [this]
376 Вызывает InstanceTimelinesTreeView->RestoreExpansion()
```

<a id="sym-748304"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 378 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490602(double ScrollOffset)
```

Лямбда AST · строки 378–380

```
377 Захват лямбды — [this]
379 Вызывает InstanceTimelinesTreeView->ScrollTo(ScrollOffset)
```

<a id="sym-748305"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 383 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490702(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SelectedItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 383–390

```
382 Захват лямбды — [this]
384 Вызывает InstanceTimelinesTreeView->SetSelection(SelectedItem)
386 Если (FStateTreeDebuggerBaseTrack* StateTreeTrack = static_cast<FStateTreeDebuggerBaseTrack*>(SelectedItem.Get()))
388   Вызывает StateTreeTrack->OnSelected()
```

<a id="sym-748306"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 395 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490802()
```

Лямбда AST · строки 395–395

```
395 Захват лямбды — [this]
395 Вызывает InstancesTreeView->RestoreExpansion()
```

<a id="sym-748307"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 396 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490902(double ScrollOffset)
```

Лямбда AST · строки 396–396

```
396 Захват лямбды — [this]
396 Вызывает InstancesTreeView->ScrollTo(ScrollOffset)
```

<a id="sym-748308"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 398 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490a02()
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — [this]
398 Возвращает ViewRange
```

<a id="sym-748309"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 399 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490b02()
```

Лямбда AST · строки 399–399

```
399 Захват лямбды — [this]
399 Возвращает TRange<double>(0, MaxTrackRecordingDuration)
```

<a id="sym-748310"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 400 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490c02(TRange<double> NewRange)
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — [this]
400 Записывает в ViewRange значение NewRange
```

<a id="sym-748311"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 402 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490d02(double NewScrubTime, bool bIsScrubbing)
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — [this]
402 Вызывает OnTimeLineScrubPositionChanged(NewScrubTime, bIsScrubbing)
```

<a id="sym-748312"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490e02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 455 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490e02()
```

Лямбда AST · строки 455–455

```
455 Захват лямбды — [this]
455 Возвращает ViewRange
```

<a id="sym-748313"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490f02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 456 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001490f02(TRange<double> NewRange)
```

Лямбда AST · строки 456–456

```
456 Захват лямбды — [this]
456 Записывает в ViewRange значение NewRange
```

<a id="sym-748314"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001491002

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 457 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001491002()
```

Лямбда AST · строки 457–457

```
457 Захват лямбды — [this]
457 Возвращает TRange<double>(0, MaxTrackRecordingDuration)
```

<a id="sym-748315"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001491102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 458 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001491102(double NewScrubTime, bool bIsScrubbing)
```

Лямбда AST · строки 458–458

```
458 Захват лямбды — [this]
458 Вызывает OnTimeLineScrubPositionChanged(NewScrubTime, bIsScrubbing)
```

<a id="sym-748316"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001491202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 469 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001491202(float Size)
```

Лямбда AST · строки 469–473

```
468 Захват лямбды — [this]
471 Вызывает TreeViewsSplitter->SlotAt(0).SetSizeValue(Size)
472 Вызывает HeaderSplitter->SlotAt(0).SetSizeValue(Size)
```

<a id="sym-748317"></a>

## SStateTreeDebuggerView::ConstructLegacyView::__anone5d001491302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 485 · function

```
SStateTreeDebuggerView::ConstructLegacyView::__anone5d001491302(float Size)
```

Лямбда AST · строки 485–488

```
484 Захват лямбды — [this]
486 Вызывает TreeViewsSplitter->SlotAt(1).SetSizeValue(Size)
487 Вызывает HeaderSplitter->SlotAt(1).SetSizeValue(Size)
```

<a id="sym-748318"></a>

## SStateTreeDebuggerView::ConstructView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 537 · function

```
void SStateTreeDebuggerView::ConstructView(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 537–712

```
540 Вызывает BindDebuggingToolbarCommands(InCommandList)
543 Вызывает InCommandList->Append(FPlayWorldCommands::GlobalPlayWorldActions.ToSharedRef())
546 Объявляет — FSlimHorizontalToolBarBuilder LeftToolbar(InCommandList, FMultiBoxCustomization::None, /*InExtender*/ nullptr, /*InForceSmallIcons*/ true);
547 Вызывает LeftToolbar.BeginSection(TEXT("Debugging"))
549 Объявляет — const FStateTreeDebuggerCommands& DebuggerCommands = FStateTreeDebuggerCommands::Get();
551 Вызывает LeftToolbar.SetLabelVisibility(EVisibility::Visible)
552 Вызывает LeftToolbar.AddToolBarButton(DebuggerCommands.OpenRewindDebugger)
553 Вызывает LeftToolbar.SetLabelVisibility(EVisibility::Collapsed)
554 Вызывает LeftToolbar.AddToolBarButton(DebuggerCommands.ResumeDebuggerAnalysis)
556 Вызывает LeftToolbar.EndSection()
559 Объявляет — const TSharedRef<SWidget> InstanceSelectionBox = SNew(SComboButton) .OnGetMenuContent_Lambda([Debugger = Debugger] { TArray<const TSharedRef<const UE::StateTreeDebugger::FInstanceDescriptor>> InstanceDescriptors; Debugger->GetSessionInstanceDescriptors(InstanceDescriptors); FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/true, /*InCommandList*/nullptr); for (const TSharedRef<const UE::StateTreeDebugger::FInstanceDescriptor>& InstanceDescriptor : InstanceDescriptors) { // Add instance to the list if the asset associated to the view is the instance's main asset, or one of its linked assets.
					if (InstanceDescriptor.Get().StateTree != Debugger->GetAsset()
						&& !InstanceDescriptor.Get().LinkedStateTrees.Contains(Debugger->GetAsset()))
					{
						continue;
					}

					const FText Label = Debugger->DescribeInstance(InstanceDescriptor.Get());

					FUIAction ItemAction(FExecuteAction::CreateSPLambda(Debugger.ToSharedRef(), [Debugger, InstanceId = InstanceDescriptor.Get().Id]
						{
							Debugger->SelectInstance(InstanceId);

							// Make sure to open RewindDebugger to create the global instance
							// or to bring focus on the selected instance
							if (CanOpenRewindDebugger())
							{
								OpenRewindDebugger();
							}

							IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
							if (RewindDebugger == nullptr)
							{
								UE_LOGF(LogStateTree, Error, "Unable to access or create instance of RewindDebugger");
								return;
							}

							// By default, we set the debug object associated to the StateTree instance
							RewindDebugger::FObjectId ObjectToDebug{InstanceId.ToUint64()};

							// Then if possible we traverse its outer chain until the last outer before the level or world.
							if (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
							{
								const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
								TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
								const FClassInfo* LevelClass = GameplayProvider->FindClassInfo(TEXT("/Script/Engine.Level"));
								const FClassInfo* WorldClass = GameplayProvider->FindClassInfo(TEXT("/Script/Engine.World"));
								const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(RewindDebugger::FObjectId{InstanceId.ToUint64()});
								while (ObjectInfo != nullptr)
								{
									if ((LevelClass != nullptr && ObjectInfo->ClassId == LevelClass->Id)
										|| (WorldClass != nullptr && ObjectInfo->ClassId == WorldClass->Id))
									{
										break;
									}

									ObjectToDebug = ObjectInfo->GetId();
									ObjectInfo = GameplayProvider->FindObjectInfo(ObjectInfo->GetOuterId());
								}
							}
							RewindDebugger->SetObjectToDebug(ObjectToDebug);
							RewindDebugger->SelectTrack(RewindDebugger::FObjectId{InstanceId.ToUint64()});
						}));
					MenuBuilder.AddMenuEntry(Label, TAttribute<FText>(), FSlateIcon(), ItemAction);
				}

				// Failsafe when no match
				if (InstanceDescriptors.Num() == 0)
				{
					const FText Desc = LOCTEXT("NoActiveInstances", "Can't find active instances");
					MenuBuilder.AddMenuEntry(Desc, TAttribute<FText>(), FSlateIcon(), FUIAction());
				}

				return MenuBuilder.MakeWidget();
			})
		.ButtonContent()
		[
			SNew(STextBlock)
				.ToolTipText(LOCTEXT("SelectInstance", "Pick instance to debug")) .Text_Lambda([Debugger = Debugger] { check(Debugger); const TSharedPtr<const UE::StateTreeDebugger::FInstanceDescriptor> DebuggedInstance = Debugger->GetSelectedDescriptor(); return Debugger->DescribeInstance(DebuggedInstance ? *DebuggedInstance : UE::StateTreeDebugger::FInstanceDescriptor{}); }) ];
646 Объявляет — TSharedRef<SWidget> MigrationToRewindDebugger = SNullWidget::NullWidget;
647 Записывает в bDisplayMigrationToRewindDebuggerWarning значение GetDefault<UStateTreeEditorUserSettings>()->GetDisplayMigrationToRewindDebuggerWarning()
648 Если (bDisplayMigrationToRewindDebuggerWarning)
650   Объявляет — const FButtonStyle* const CloseButtonStyle = &FAppStyle::Get().GetWidgetStyle<FDockTabStyle>("Docking.Tab").CloseButtonStyle;
651   Записывает в MigrationToRewindDebugger значение SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("MigrationToRewindDebugger", "Note that recording and visualization of the recorded data has been migrated to RewindDebugger.\n" "It is still possible to use the previous visualization by using 'Enable Legacy Debugger Window'" " under the StateTree Editor plugin section of the Editor Preferences.")) .Visibility(MakeAttributeSPLambda(AsShared(), [Self = this]() -> EVisibility { return Self->bDisplayMigrationToRewindDebuggerWarning ? EVisibility::Visible : EVisibility::Collapsed; })) .ContentVAlign(EVerticalAlignment::VAlign_Top) [ SNew(SButton) .ButtonStyle(CloseButtonStyle) .ContentPadding(FMargin(0.0f, 1.5f, 0.0f, 0.0f)) .ToolTipText(LOCTEXT("MigrationToRewindDebuggerCloseTooltip", "Close the warning box.")) .OnClicked(FOnClicked::CreateSPLambda(AsShared(), [Self = this]() -> FReply { Self->bDisplayMigrationToRewindDebuggerWarning = false; GetMutableDefault<UStateTreeEditorUserSettings>()->SetDisplayMigrationToRewindDebuggerWarning(false); return FReply::Handled(); })) [ SNew(SSpacer) .Size(CloseButtonStyle->Normal.ImageSize) ] ]
680 Операция — ChildSlot [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MinHeight(48.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ LeftToolbar.MakeWidget() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ InstanceSelectionBox ] ] + SVerticalBox::Slot() .AutoHeight() [ MigrationToRewindDebugger ] ] ]
```

<a id="sym-748319"></a>

## SStateTreeDebuggerView::ConstructView::__anone5d001491402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 561 · function

```
SStateTreeDebuggerView::ConstructView::__anone5d001491402
```

Лямбда AST · строки 561–632

```
560 Захват лямбды — [Debugger = Debugger]
562 Объявляет — TArray<const TSharedRef<const UE::StateTreeDebugger::FInstanceDescriptor>> InstanceDescriptors;
563 Вызывает Debugger->GetSessionInstanceDescriptors(InstanceDescriptors)
565 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/true, /*InCommandList*/nullptr);
566 Перебор — for (const TSharedRef<const UE::StateTreeDebugger::FInstanceDescriptor>& InstanceDescriptor : InstanceDescriptors)
569   Если (InstanceDescriptor.Get().StateTree != Debugger->GetAsset() && !InstanceDescriptor.Get().LinkedStateTrees.Contains(Debugger->GetAsset()))
572     Переходит к следующей итерации — continue;
575   Объявляет — const FText Label = Debugger->DescribeInstance(InstanceDescriptor.Get());
577   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSPLambda(Debugger.ToSharedRef(), [Debugger, InstanceId = InstanceDescriptor.Get().Id] { Debugger->SelectInstance(InstanceId); // Make sure to open RewindDebugger to create the global instance // or to bring focus on the selected instance if (CanOpenRewindDebugger()) { OpenRewindDebugger(); } IRewindDebugger* RewindDebugger = IRewindDebugger::Instance(); if (RewindDebugger == nullptr) { UE_LOGF(LogStateTree, Error, "Unable to access or create instance of RewindDebugger"); return; } // By default, we set the debug object associated to the StateTree instance RewindDebugger::FObjectId ObjectToDebug{InstanceId.ToUint64()}; // Then if possible we traverse its outer chain until the last outer before the level or world. if (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession()) { const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider"); TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider); const FClassInfo* LevelClass = GameplayProvider->FindClassInfo(TEXT("/Script/Engine.Level")); const FClassInfo* WorldClass = GameplayProvider->FindClassInfo(TEXT("/Script/Engine.World")); const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(RewindDebugger::FObjectId{InstanceId.ToUint64()}); while (ObjectInfo != nullptr) { if ((LevelClass != nullptr && ObjectInfo->ClassId == LevelClass->Id) || (WorldClass != nullptr && ObjectInfo->ClassId == WorldClass->Id)) { break; } ObjectToDebug = ObjectInfo->GetId(); ObjectInfo = GameplayProvider->FindObjectInfo(ObjectInfo->GetOuterId()); } } RewindDebugger->SetObjectToDebug(ObjectToDebug); RewindDebugger->SelectTrack(RewindDebugger::FObjectId{InstanceId.ToUint64()}); }));
621   Вызывает MenuBuilder.AddMenuEntry(Label, TAttribute<FText>(), FSlateIcon(), ItemAction)
625 Если (InstanceDescriptors.Num() == 0)
627   Объявляет — const FText Desc = LOCTEXT("NoActiveInstances", "Can't find active instances");
628   Вызывает MenuBuilder.AddMenuEntry(Desc, TAttribute<FText>(), FSlateIcon(), FUIAction())
631 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-748320"></a>

## SStateTreeDebuggerView::ConstructView::__anone5d001491402::__anone5d001491502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 578 · function

```
SStateTreeDebuggerView::ConstructView::__anone5d001491402::__anone5d001491502
```

Лямбда AST · строки 578–620

```
577 Захват лямбды — [Debugger, InstanceId = InstanceDescriptor.Get().Id]
579 Вызывает Debugger->SelectInstance(InstanceId)
583 Если (CanOpenRewindDebugger())
585   Вызывает OpenRewindDebugger()
588 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
589 Если (RewindDebugger == nullptr)
591   Вызывает UE_LOGF(LogStateTree, Error, "Unable to access or create instance of RewindDebugger")
592   Завершает вызов без значения
596 Объявляет — RewindDebugger::FObjectId ObjectToDebug{InstanceId.ToUint64()};
599 Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
601   Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
602   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
603   Объявляет — const FClassInfo* LevelClass = GameplayProvider->FindClassInfo(TEXT("/Script/Engine.Level"));
604   Объявляет — const FClassInfo* WorldClass = GameplayProvider->FindClassInfo(TEXT("/Script/Engine.World"));
605   Объявляет — const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(RewindDebugger::FObjectId{InstanceId.ToUint64()});
606   Цикл с условием — while (ObjectInfo != nullptr)
608     Если ((LevelClass != nullptr && ObjectInfo->ClassId == LevelClass->Id) || (WorldClass != nullptr && ObjectInfo->ClassId == WorldClass->Id))
611       Выходит из ближайшего цикла или switch — break;
614     Записывает в ObjectToDebug значение ObjectInfo->GetId()
615     Записывает в ObjectInfo значение GameplayProvider->FindObjectInfo(ObjectInfo->GetOuterId())
618 Вызывает RewindDebugger->SetObjectToDebug(ObjectToDebug)
619 Вызывает RewindDebugger->SelectTrack(RewindDebugger::FObjectId{InstanceId.ToUint64()})
```

<a id="sym-748321"></a>

## SStateTreeDebuggerView::ConstructView::__anone5d001491602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 638 · function

```
SStateTreeDebuggerView::ConstructView::__anone5d001491602
```

Лямбда AST · строки 638–642

```
637 Захват лямбды — [Debugger = Debugger]
639 Вызывает check(Debugger)
640 Объявляет — const TSharedPtr<const UE::StateTreeDebugger::FInstanceDescriptor> DebuggedInstance = Debugger->GetSelectedDescriptor();
641 Возвращает Debugger->DescribeInstance(DebuggedInstance ? *DebuggedInstance : UE::StateTreeDebugger::FInstanceDescriptor{})
```

<a id="sym-748322"></a>

## SStateTreeDebuggerView::ConstructView::__anone5d001491702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 658 · function

```
EVisibility SStateTreeDebuggerView::ConstructView::__anone5d001491702()
```

Лямбда AST · строки 658–660

```
657 Захват лямбды — [Self = this]
659 Возвращает Self->bDisplayMigrationToRewindDebuggerWarning ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748323"></a>

## SStateTreeDebuggerView::ConstructView::__anone5d001491802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 668 · function

```
FReply SStateTreeDebuggerView::ConstructView::__anone5d001491802()
```

Лямбда AST · строки 668–672

```
667 Захват лямбды — [Self = this]
669 Записывает в Self->bDisplayMigrationToRewindDebuggerWarning значение false
670 Вызывает GetMutableDefault<UStateTreeEditorUserSettings>()->SetDisplayMigrationToRewindDebuggerWarning(false)
671 Возвращает FReply::Handled()
```

<a id="sym-748324"></a>

## SStateTreeDebuggerView::OnPreviewKeyDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 714 · function

```
FReply SStateTreeDebuggerView::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 714–734

```
720 Объявляет — const FInputChord InputChord( InKeyEvent.GetKey(), EModifierKey::FromBools(InKeyEvent.IsControlDown(), InKeyEvent.IsAltDown(), InKeyEvent.IsShiftDown(), InKeyEvent.IsCommandDown()));
724 Объявляет — const TSharedPtr<FUICommandInfo> CommandInfo = FInputBindingManager::Get().FindCommandInContext( FStateTreeDebuggerCommands::Get().GetContextName(), InputChord, /*bCheckDefault*/false);
727 Если (CommandInfo.IsValid())
729   Вызывает CommandList->TryExecuteAction(CommandInfo.ToSharedRef())
730   Возвращает FReply::Handled()
733 Возвращает SCompoundWidget::OnPreviewKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-748325"></a>

## SStateTreeDebuggerView::Tick

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 736 · function

```
void SStateTreeDebuggerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 736–781

```
738 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_StateTreeDebuggerView_TickView)
740 Вызывает check(Debugger)
742 Объявляет — const double LastProcessedRecordedWorldTime = Debugger->GetLastProcessedRecordedWorldTime();
743 Объявляет — const bool bHasMoreRecentData = LastUpdatedTrackRecordingDuration != LastProcessedRecordedWorldTime;
744 Записывает в LastUpdatedTrackRecordingDuration значение LastProcessedRecordedWorldTime
746 Если (bHasMoreRecentData)
749   Записывает в ExtrapolatedRecordedWorldTime значение FMath::Max(LastProcessedRecordedWorldTime, ExtrapolatedRecordedWorldTime)
752 Записывает в MaxTrackRecordingDuration значение FMath::Max(MaxTrackRecordingDuration, MaxTrackRecordingDuration)
754 Если ((Debugger->IsAnalysisSessionActive() && !Debugger->IsAnalysisSessionPaused()) || bHasMoreRecentData)
760   Если (!bHasMoreRecentData && bRecording)
762     Обновляет ExtrapolatedRecordedWorldTime операцией += с InDeltaTime
765   Если (bAutoScroll)
771     Вызывает Debugger->SetScrubTime(ExtrapolatedRecordedWorldTime)
773   Иначе
776     Вызывает Debugger->SetScrubTime(Debugger->GetScrubTime())
780 Вызывает RefreshTracks()
```

<a id="sym-748326"></a>

## SStateTreeDebuggerView::RefreshTracks

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 783 · function

```
void SStateTreeDebuggerView::RefreshTracks()
```

AST · строки 783–805

```
785 Объявляет — bool bChanged = false;
786 Перебор — for (const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& DebugTrack : InstanceOwnerTracks)
788   Записывает в bChanged значение DebugTrack->Update() || bChanged
791 Если (bChanged)
793   Если (InstancesTreeView)
795     Вызывает InstancesTreeView->Refresh()
798   Если (InstanceTimelinesTreeView)
800     Вызывает InstanceTimelinesTreeView->Refresh()
803   Вызывает TrackCursor()
```

<a id="sym-748327"></a>

## SStateTreeDebuggerView::BindDebuggerToolbarCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 807 · function

```
void SStateTreeDebuggerView::BindDebuggerToolbarCommands(const TSharedRef<FUICommandList> & ToolkitCommands)
```

AST · строки 807–854

```
809 Объявляет — const FStateTreeDebuggerCommands& Commands = FStateTreeDebuggerCommands::Get();
811 Вызывает ToolkitCommands->MapAction( Commands.StartRecording, FExecuteAction::CreateSP(this, &SStateTreeDebuggerView::StartRecording), FCanExecuteAction::CreateSP(this, &SStateTreeDebuggerView::CanStartRecording), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this]() { return !IsRecording();}))
818 Вызывает ToolkitCommands->MapAction( Commands.StopRecording, FExecuteAction::CreateSP(this, &SStateTreeDebuggerView::StopRecording), FCanExecuteAction::CreateSP(this, &SStateTreeDebuggerView::CanStopRecording), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &SStateTreeDebuggerView::CanStopRecording))
825 Вызывает ToolkitCommands->MapAction( Commands.PreviousFrameWithStateChange, FExecuteAction::CreateSP(this, &SStateTreeDebuggerView::StepBackToPreviousStateChange), FCanExecuteAction::CreateSP(this, &SStateTreeDebuggerView::CanStepBackToPreviousStateChange))
830 Вызывает ToolkitCommands->MapAction( Commands.PreviousFrameWithEvents, FExecuteAction::CreateSP(this, &SStateTreeDebuggerView::StepBackToPreviousStateWithEvents), FCanExecuteAction::CreateSP(this, &SStateTreeDebuggerView::CanStepBackToPreviousStateWithEvents))
835 Вызывает ToolkitCommands->MapAction( Commands.NextFrameWithEvents, FExecuteAction::CreateSP(this, &SStateTreeDebuggerView::StepForwardToNextStateWithEvents), FCanExecuteAction::CreateSP(this, &SStateTreeDebuggerView::CanStepForwardToNextStateWithEvents))
840 Вызывает ToolkitCommands->MapAction( Commands.NextFrameWithStateChange, FExecuteAction::CreateSP(this, &SStateTreeDebuggerView::StepForwardToNextStateChange), FCanExecuteAction::CreateSP(this, &SStateTreeDebuggerView::CanStepForwardToNextStateChange))
845 Вызывает ToolkitCommands->MapAction( Commands.ResumeDebuggerAnalysis, FExecuteAction::CreateSP(this, &SStateTreeDebuggerView::ResumeDebuggerAnalysis), FCanExecuteAction::CreateSP(this, &SStateTreeDebuggerView::CanResumeDebuggerAnalysis))
850 Вызывает ToolkitCommands->MapAction( Commands.ResetTracks, FExecuteAction::CreateSP(this, &SStateTreeDebuggerView::ResetTracks), FCanExecuteAction::CreateSP(this, &SStateTreeDebuggerView::CanResetTracks))
```

<a id="sym-748328"></a>

## SStateTreeDebuggerView::BindDebuggerToolbarCommands::__anone5d001491902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 816 · function

```
SStateTreeDebuggerView::BindDebuggerToolbarCommands::__anone5d001491902()
```

Лямбда AST · строки 816–816

```
816 Захват лямбды — [this]
816 Возвращает !IsRecording()
```

<a id="sym-748329"></a>

## SStateTreeDebuggerView::BindDebuggingToolbarCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 856 · function

```
void SStateTreeDebuggerView::BindDebuggingToolbarCommands(const TSharedRef<FUICommandList> ToolkitCommands)
```

AST · строки 856–869

```
858 Объявляет — const FStateTreeDebuggerCommands& Commands = FStateTreeDebuggerCommands::Get();
860 Вызывает ToolkitCommands->MapAction( Commands.OpenRewindDebugger, FExecuteAction::CreateStatic(&SStateTreeDebuggerView::OpenRewindDebugger), FCanExecuteAction::CreateStatic(&SStateTreeDebuggerView::CanOpenRewindDebugger))
865 Вызывает ToolkitCommands->MapAction( Commands.ResumeDebuggerAnalysis, FExecuteAction::CreateSP(this, &SStateTreeDebuggerView::ResumeDebuggerAnalysis), FCanExecuteAction::CreateSP(this, &SStateTreeDebuggerView::CanResumeDebuggerAnalysis))
```

<a id="sym-748330"></a>

## SStateTreeDebuggerView::CanOpenRewindDebugger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 871 · function

```
bool SStateTreeDebuggerView::CanOpenRewindDebugger()
```

AST · строки 871–884

```
873 Если (const FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
875   Если (const TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule->GetLevelEditorTabManager())
877     Если (const IRewindDebuggerModule* RewindDebuggerModule = FModuleManager::GetModulePtr<IRewindDebuggerModule>("RewindDebugger"))
879       Возвращает LevelEditorTabManager->FindTabSpawnerFor(RewindDebuggerModule->GetMainTabName()).IsValid()
883 Возвращает false
```

<a id="sym-748331"></a>

## SStateTreeDebuggerView::OpenRewindDebugger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 886 · function

```
void SStateTreeDebuggerView::OpenRewindDebugger()
```

AST · строки 886–911

```
888 Если (const FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
890   Если (const TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule->GetLevelEditorTabManager())
892     Если (const IRewindDebuggerModule* RewindDebuggerModule = FModuleManager::GetModulePtr<IRewindDebuggerModule>("RewindDebugger"))
894       Если (const TSharedPtr<SDockTab> Tab = LevelEditorTabManager->GetOwnerTab())
896         Вызывает Tab->ActivateInParent(SetDirectly)
899       Если (const TSharedPtr<SDockTab> Tab = LevelEditorTabManager->TryInvokeTab(RewindDebuggerModule->GetMainTabName()))
901         Вызывает LevelEditorTabManager->DrawAttention(Tab.ToSharedRef())
904       Если (const TSharedPtr<SDockTab> Tab = LevelEditorTabManager->TryInvokeTab(RewindDebuggerModule->GetDetailsTabName()))
906         Вызывает LevelEditorTabManager->DrawAttention(Tab.ToSharedRef())
```

<a id="sym-748332"></a>

## SStateTreeDebuggerView::CanUseScrubButtons

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 913 · function

```
bool SStateTreeDebuggerView::CanUseScrubButtons() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 913–917

```
916 Возвращает true
```

<a id="sym-748333"></a>

## SStateTreeDebuggerView::CanStepBackToPreviousStateWithEvents

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 919 · function

```
bool SStateTreeDebuggerView::CanStepBackToPreviousStateWithEvents() const
```

AST · строки 919–923

```
921 Вызывает check(Debugger)
922 Возвращает CanUseScrubButtons() && Debugger->CanStepBackToPreviousStateWithEvents()
```

<a id="sym-748334"></a>

## SStateTreeDebuggerView::StepBackToPreviousStateWithEvents

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 925 · function

```
void SStateTreeDebuggerView::StepBackToPreviousStateWithEvents()
```

AST · строки 925–930

```
927 Вызывает check(Debugger)
928 Вызывает Debugger->StepBackToPreviousStateWithEvents()
929 Записывает в bAutoScroll значение false
```

<a id="sym-748335"></a>

## SStateTreeDebuggerView::CanStepForwardToNextStateWithEvents

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 932 · function

```
bool SStateTreeDebuggerView::CanStepForwardToNextStateWithEvents() const
```

AST · строки 932–936

```
934 Вызывает check(Debugger)
935 Возвращает CanUseScrubButtons() && Debugger->CanStepForwardToNextStateWithEvents()
```

<a id="sym-748336"></a>

## SStateTreeDebuggerView::StepForwardToNextStateWithEvents

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 938 · function

```
void SStateTreeDebuggerView::StepForwardToNextStateWithEvents()
```

AST · строки 938–943

```
940 Вызывает check(Debugger)
941 Вызывает Debugger->StepForwardToNextStateWithEvents()
942 Записывает в bAutoScroll значение false
```

<a id="sym-748337"></a>

## SStateTreeDebuggerView::CanStepBackToPreviousStateChange

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 945 · function

```
bool SStateTreeDebuggerView::CanStepBackToPreviousStateChange() const
```

AST · строки 945–949

```
947 Вызывает check(Debugger)
948 Возвращает CanUseScrubButtons() && Debugger->CanStepBackToPreviousStateChange()
```

<a id="sym-748338"></a>

## SStateTreeDebuggerView::StepBackToPreviousStateChange

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 951 · function

```
void SStateTreeDebuggerView::StepBackToPreviousStateChange()
```

AST · строки 951–956

```
953 Вызывает check(Debugger)
954 Вызывает Debugger->StepBackToPreviousStateChange()
955 Записывает в bAutoScroll значение false
```

<a id="sym-748339"></a>

## SStateTreeDebuggerView::CanStepForwardToNextStateChange

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 958 · function

```
bool SStateTreeDebuggerView::CanStepForwardToNextStateChange() const
```

AST · строки 958–962

```
960 Вызывает check(Debugger)
961 Возвращает CanUseScrubButtons() && Debugger->CanStepForwardToNextStateChange()
```

<a id="sym-748340"></a>

## SStateTreeDebuggerView::StepForwardToNextStateChange

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 964 · function

```
void SStateTreeDebuggerView::StepForwardToNextStateChange()
```

AST · строки 964–969

```
966 Вызывает check(Debugger)
967 Вызывает Debugger->StepForwardToNextStateChange()
968 Записывает в bAutoScroll значение false
```

<a id="sym-748341"></a>

## SStateTreeDebuggerView::OnTimeLineScrubPositionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 971 · function

```
void SStateTreeDebuggerView::OnTimeLineScrubPositionChanged(double Time,bool bIsScrubbing)
```

AST · строки 971–983

```
973 Вызывает check(Debugger)
978 Если (Debugger->IsAnalysisSessionActive() && !Debugger->IsAnalysisSessionPaused())
980   Записывает в bAutoScroll значение false
982 Вызывает Debugger->SetScrubTime(Time)
```

<a id="sym-748342"></a>

## SStateTreeDebuggerView::OnDebuggerScrubStateChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 985 · function

```
void SStateTreeDebuggerView::OnDebuggerScrubStateChanged(const UE::StateTreeDebugger::FScrubState & ScrubState)
```

AST · строки 985–990

```
987 Вызывает TrackCursor()
989 Вызывает EventsView->RequestRefresh(ScrubState)
```

<a id="sym-748343"></a>

## SStateTreeDebuggerView::OnBreakpointHit

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 992 · function

```
void SStateTreeDebuggerView::OnBreakpointHit(const FStateTreeInstanceDebugId InstanceId,const FStateTreeDebuggerBreakpoint Breakpoint,const TSharedRef<FUICommandList> ActionList) const
```

AST · строки 992–1024

```
995 Если (FPlayWorldCommands::Get().PausePlaySession.IsValid())
997   Если (ActionList->CanExecuteAction(FPlayWorldCommands::Get().PausePlaySession.ToSharedRef()))
999     Вызывает ActionList->ExecuteAction(FPlayWorldCommands::Get().PausePlaySession.ToSharedRef())
1004 Вызывает check(StateTreeViewModel)
1005 Если (UStateTreeState* AssociatedState = StateTreeViewModel->FindStateAssociatedToBreakpoint(Breakpoint))
1007   Вызывает StateTreeViewModel->SetSelection(AssociatedState)
1011 Если (EventsView.IsValid())
1013   Вызывает EventsView->SelectByPredicate([Breakpoint](const FStateTreeTraceEventVariantType& Event) { return Breakpoint.IsMatchingEvent(Event); })
1020 Если (const TSharedPtr<IToolkit> FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(StateTree.Get()))
1022   Вызывает FoundAssetEditor->BringToolkitToFront()
```

<a id="sym-748344"></a>

## SStateTreeDebuggerView::OnBreakpointHit::__anone5d001491a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 1014 · function

```
SStateTreeDebuggerView::OnBreakpointHit::__anone5d001491a02(const FStateTreeTraceEventVariantType& Event)
```

Лямбда AST · строки 1014–1016

```
1013 Захват лямбды — [Breakpoint]
1015 Возвращает Breakpoint.IsMatchingEvent(Event)
```

<a id="sym-748345"></a>

## SStateTreeDebuggerView::OnNewSession

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 1026 · function

```
void SStateTreeDebuggerView::OnNewSession()
```

AST · строки 1026–1052

```
1032 Вызывает check(Debugger)
1033 Если (!Debugger->IsAnalyzingEditorSession() || (UStateTreeEditorSettings::Get().bEnableLegacyDebuggerWindow && UStateTreeEditorSettings::Get().bShouldDebuggerResetDataOnNewPIESession) || !Debugger->WasAnalyzingEditorSession())
1038   Вызывает ResetTracks()
1040 Иначе
1040   Если (Debugger->GetSelectedInstanceId().IsInvalid())
1044     Если (FStateTreeDebuggerBaseTrack* DebuggerBaseTrack = static_cast<FStateTreeDebuggerBaseTrack*>(InstancesTreeView->GetSelection().Get()))
1046       Вызывает DebuggerBaseTrack->OnSelected()
1051 Записывает в bAutoScroll значение true
```

<a id="sym-748346"></a>

## SStateTreeDebuggerView::OnNewInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 1054 · function

```
void SStateTreeDebuggerView::OnNewInstance(FStateTreeInstanceDebugId InstanceId)
```

AST · строки 1054–1098

```
1056 Вызывает check(Debugger)
1057 Объявляет — const TSharedPtr<const UE::StateTreeDebugger::FInstanceDescriptor> FoundDescriptor = Debugger->GetDescriptor(InstanceId);
1058 Если (!ensureMsgf(FoundDescriptor != nullptr, TEXT("This callback is from the Debugger so we expect to be able to find matching descriptor.")))
1060   Завершает вызов без значения
1063 Объявляет — const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>* ExistingOwnerTrack = InstanceOwnerTracks.FindByPredicate( [FoundDescriptor](const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& Track) { return Track.Get()->GetName() == FoundDescriptor->Name; });
1069 Если (ExistingOwnerTrack == nullptr)
1071   Записывает в ExistingOwnerTrack значение &InstanceOwnerTracks.Add_GetRef(MakeShared<FStateTreeDebuggerOwnerTrack>(FText::FromString(FoundDescriptor->Name)))
1074 Если (FStateTreeDebuggerOwnerTrack* OwnerTrack = static_cast<FStateTreeDebuggerOwnerTrack*>(ExistingOwnerTrack->Get()))
1076   Объявляет — const FString TrackName = FString::Printf(TEXT("Execution #%d"), OwnerTrack->NumSubTracks() + 1);
1077   Объявляет — const TSharedPtr<FStateTreeDebuggerInstanceTrack> SubTrack = MakeShared<FStateTreeDebuggerInstanceTrack>(SharedThis(this), Debugger.ToSharedRef(), InstanceId, FText::FromString(TrackName), ViewRange);
1078   Вызывает OwnerTrack->AddSubTrack(SubTrack)
1081   Объявляет — const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> Selection = InstancesTreeView->GetSelection();
1082   Если (const FStateTreeDebuggerBaseTrack* DebuggerBaseTrack = static_cast<FStateTreeDebuggerBaseTrack*>(Selection.Get()))
1084     Если (DebuggerBaseTrack->IsStale())
1086       Вызывает InstancesTreeView->SetSelection(SubTrack)
1087       Вызывает InstancesTreeView->ScrollTo(SubTrack)
1090   Иначе
1092     Вызывает InstancesTreeView->SetSelection(SubTrack)
1096 Вызывает InstancesTreeView->Refresh()
1097 Вызывает InstanceTimelinesTreeView->Refresh()
```

<a id="sym-748347"></a>

## SStateTreeDebuggerView::OnNewInstance::__anone5d001491b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 1065 · function

```
SStateTreeDebuggerView::OnNewInstance::__anone5d001491b02(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& Track)
```

Лямбда AST · строки 1065–1067

```
1064 Захват лямбды — [FoundDescriptor]
1066 Возвращает Track.Get()->GetName() == FoundDescriptor->Name
```

<a id="sym-748348"></a>

## SStateTreeDebuggerView::OnGetDebuggerTracesMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 1100 · function

```
TSharedRef<SWidget> SStateTreeDebuggerView::OnGetDebuggerTracesMenu() const
```

AST · строки 1100–1136

```
1102 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/true, /*InCommandList*/nullptr);
1104 Объявляет — TArray<FStateTreeDebugger::FTraceDescriptor> TraceDescriptors;
1106 Вызывает check(Debugger)
1107 Вызывает Debugger->GetLiveTraces(TraceDescriptors)
1109 Перебор — for (const FStateTreeDebugger::FTraceDescriptor& TraceDescriptor : TraceDescriptors)
1111   Объявляет — const FText Desc = Debugger->DescribeTrace(TraceDescriptor);
1113   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSPLambda(Debugger.ToSharedRef(), [Debugger = Debugger, TraceDescriptor]() { // Request new analysis only if user picked a different trace (we don't want to clear the tracks) if (Debugger->GetSelectedTraceDescriptor() != TraceDescriptor) { Debugger->RequestSessionAnalysis(TraceDescriptor); } }));
1121   Вызывает MenuBuilder.AddMenuEntry(Desc, TAttribute<FText>(), FSlateIcon(), ItemAction)
1125 Если (TraceDescriptors.Num() == 0)
1127   Объявляет — const FText Desc = LOCTEXT("NoLiveSessions", "Can't find live trace sessions");
1128   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSPLambda(Debugger.ToSharedRef(), [Debugger = Debugger]() { Debugger->RequestSessionAnalysis(FStateTreeDebugger::FTraceDescriptor()); }));
1132   Вызывает MenuBuilder.AddMenuEntry(Desc, TAttribute<FText>(), FSlateIcon(), ItemAction)
1135 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-748349"></a>

## SStateTreeDebuggerView::OnGetDebuggerTracesMenu::__anone5d001491c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 1114 · function

```
SStateTreeDebuggerView::OnGetDebuggerTracesMenu::__anone5d001491c02()
```

Лямбда AST · строки 1114–1120

```
1113 Захват лямбды — [Debugger = Debugger, TraceDescriptor]
1116 Если (Debugger->GetSelectedTraceDescriptor() != TraceDescriptor)
1118   Вызывает Debugger->RequestSessionAnalysis(TraceDescriptor)
```

<a id="sym-748350"></a>

## SStateTreeDebuggerView::OnGetDebuggerTracesMenu::__anone5d001491d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 1129 · function

```
SStateTreeDebuggerView::OnGetDebuggerTracesMenu::__anone5d001491d02()
```

Лямбда AST · строки 1129–1131

```
1128 Захват лямбды — [Debugger = Debugger]
1130 Вызывает Debugger->RequestSessionAnalysis(FStateTreeDebugger::FTraceDescriptor())
```

<a id="sym-748351"></a>

## SStateTreeDebuggerView::TrackCursor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.cpp, строка 1138 · function

```
void SStateTreeDebuggerView::TrackCursor()
```

AST · строки 1138–1160

```
1140 Объявляет — const double ScrubTime = ScrubTimeAttribute.Get();
1141 Объявляет — TRange<double> CurrentViewRange = ViewRange;
1142 Объявляет — const double ViewRangeDuration = CurrentViewRange.GetUpperBoundValue() - CurrentViewRange.GetLowerBoundValue();
1144 Объявляет — static constexpr double LeadingMarginFraction = 0.05;
1145 Объявляет — static constexpr double TrailingMarginFraction = 0.01;
1147 Если (ScrubTime > (CurrentViewRange.GetUpperBoundValue() - (ViewRangeDuration * LeadingMarginFraction)))
1149   Вызывает CurrentViewRange.SetUpperBound(ScrubTime + (ViewRangeDuration * LeadingMarginFraction))
1150   Вызывает CurrentViewRange.SetLowerBound(CurrentViewRange.GetUpperBoundValue() - ViewRangeDuration)
1153 Если (ScrubTime < (CurrentViewRange.GetLowerBoundValue() + (ViewRangeDuration * TrailingMarginFraction)))
1155   Вызывает CurrentViewRange.SetLowerBound(ScrubTime - (ViewRangeDuration * TrailingMarginFraction))
1156   Вызывает CurrentViewRange.SetUpperBound(CurrentViewRange.GetLowerBoundValue() + ViewRangeDuration)
1159 Записывает в ViewRange значение CurrentViewRange
```

<a id="sym-748352"></a>

## SStateTreeDebuggerView::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 43 · function

```
SStateTreeDebuggerView::SLATE_BEGIN_ARGS(SStateTreeDebuggerView)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-748353"></a>

## SStateTreeDebuggerView::~SStateTreeDebuggerView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 46 · prototype

```
SLATE_END_ARGS () SStateTreeDebuggerView::~SStateTreeDebuggerView()
```

Реализация для этой записи пока не установлена.

<a id="sym-748354"></a>

## SStateTreeDebuggerView::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 48 · prototype

```
void SStateTreeDebuggerView::Construct(const FArguments & InArgs,TNotNull<const UStateTree * > InStateTree,const TSharedRef<FStateTreeViewModel> & InStateTreeViewModel,const TSharedRef<FUICommandList> & InCommandList)
```

Реализация для этой записи пока не установлена.

<a id="sym-748355"></a>

## SStateTreeDebuggerView::GetDebugger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 50 · function

```
TSharedPtr<FStateTreeDebugger> SStateTreeDebuggerView::GetDebugger() const
```

AST · строки 50–53

```
52 Возвращает Debugger
```

<a id="sym-748356"></a>

## SStateTreeDebuggerView::GetExtrapolatedRecordedWorldTime

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 55 · function

```
double SStateTreeDebuggerView::GetExtrapolatedRecordedWorldTime() const
```

AST · строки 55–58

```
57 Возвращает ExtrapolatedRecordedWorldTime
```

<a id="sym-748357"></a>

## SStateTreeDebuggerView::ConstructLegacyView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 61 · prototype

```
void SStateTreeDebuggerView::ConstructLegacyView(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0749.md#sym-748298)

<a id="sym-748358"></a>

## SStateTreeDebuggerView::ConstructView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 62 · prototype

```
void SStateTreeDebuggerView::ConstructView(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0749.md#sym-748318)

<a id="sym-748359"></a>

## SStateTreeDebuggerView::OnPreviewKeyDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 64 · prototype

```
FReply SStateTreeDebuggerView::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0749.md#sym-748324)

<a id="sym-748360"></a>

## SStateTreeDebuggerView::Tick

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 65 · prototype

```
void SStateTreeDebuggerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0749.md#sym-748325)

<a id="sym-748361"></a>

## SStateTreeDebuggerView::RefreshTracks

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 67 · prototype

```
void SStateTreeDebuggerView::RefreshTracks()
```

[Разбор связанной реализации](symbols-0749.md#sym-748326)

<a id="sym-748362"></a>

## SStateTreeDebuggerView::TrackCursor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 69 · prototype

```
void SStateTreeDebuggerView::TrackCursor()
```

[Разбор связанной реализации](symbols-0749.md#sym-748351)

<a id="sym-748363"></a>

## SStateTreeDebuggerView::OnGetDebuggerTracesMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 71 · prototype

```
TSharedRef<SWidget> SStateTreeDebuggerView::OnGetDebuggerTracesMenu() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748348)

<a id="sym-748364"></a>

## SStateTreeDebuggerView::OnPIEStarted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 73 · prototype

```
void SStateTreeDebuggerView::OnPIEStarted(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0749.md#sym-748292)

<a id="sym-748365"></a>

## SStateTreeDebuggerView::OnPIEStopped

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 74 · prototype

```
void SStateTreeDebuggerView::OnPIEStopped(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0749.md#sym-748293)

<a id="sym-748366"></a>

## SStateTreeDebuggerView::OnPIEPaused

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 75 · prototype

```
void SStateTreeDebuggerView::OnPIEPaused(bool bIsSimulating) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748294)

<a id="sym-748367"></a>

## SStateTreeDebuggerView::OnPIEResumed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 76 · prototype

```
void SStateTreeDebuggerView::OnPIEResumed(bool bIsSimulating) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748295)

<a id="sym-748368"></a>

## SStateTreeDebuggerView::OnPIESingleStepped

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 77 · prototype

```
void SStateTreeDebuggerView::OnPIESingleStepped(bool bIsSimulating) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748296)

<a id="sym-748369"></a>

## SStateTreeDebuggerView::OnBreakpointHit

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 79 · prototype

```
void SStateTreeDebuggerView::OnBreakpointHit(const FStateTreeInstanceDebugId InstanceId,const FStateTreeDebuggerBreakpoint Breakpoint,const TSharedRef<FUICommandList> ActionList) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748343)

<a id="sym-748370"></a>

## SStateTreeDebuggerView::OnNewSession

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 80 · prototype

```
void SStateTreeDebuggerView::OnNewSession()
```

[Разбор связанной реализации](symbols-0749.md#sym-748345)

<a id="sym-748371"></a>

## SStateTreeDebuggerView::OnNewInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 81 · prototype

```
void SStateTreeDebuggerView::OnNewInstance(FStateTreeInstanceDebugId InstanceId)
```

[Разбор связанной реализации](symbols-0749.md#sym-748346)

<a id="sym-748372"></a>

## SStateTreeDebuggerView::BindDebuggerToolbarCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 84 · prototype

```
void SStateTreeDebuggerView::BindDebuggerToolbarCommands(const TSharedRef<FUICommandList> & ToolkitCommands)
```

[Разбор связанной реализации](symbols-0749.md#sym-748327)

Комментарий исходника

```
Legacy debugger commands
```

<a id="sym-748373"></a>

## SStateTreeDebuggerView::BindDebuggingToolbarCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 87 · prototype

```
void SStateTreeDebuggerView::BindDebuggingToolbarCommands(const TSharedRef<FUICommandList> ToolkitCommands)
```

[Разбор связанной реализации](symbols-0749.md#sym-748329)

Комментарий исходника

```
RewindDebugger sync commands
```

<a id="sym-748374"></a>

## SStateTreeDebuggerView::CanOpenRewindDebugger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 89 · prototype

```
bool SStateTreeDebuggerView::CanOpenRewindDebugger()
```

[Разбор связанной реализации](symbols-0749.md#sym-748330)

<a id="sym-748375"></a>

## SStateTreeDebuggerView::OpenRewindDebugger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 90 · prototype

```
void SStateTreeDebuggerView::OpenRewindDebugger()
```

[Разбор связанной реализации](symbols-0749.md#sym-748331)

<a id="sym-748376"></a>

## SStateTreeDebuggerView::CanUseScrubButtons

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 92 · prototype

```
bool SStateTreeDebuggerView::CanUseScrubButtons() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748332)

<a id="sym-748377"></a>

## SStateTreeDebuggerView::CanStartRecording

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 94 · function

```
bool SStateTreeDebuggerView::CanStartRecording() const
```

AST · строки 94–97

```
96 Возвращает !IsRecording()
```

<a id="sym-748378"></a>

## SStateTreeDebuggerView::StartRecording

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 99 · prototype

```
void SStateTreeDebuggerView::StartRecording()
```

[Разбор связанной реализации](symbols-0749.md#sym-748284)

<a id="sym-748379"></a>

## SStateTreeDebuggerView::IsRecording

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 101 · function

```
bool SStateTreeDebuggerView::IsRecording() const
```

AST · строки 101–104

```
103 Возвращает bRecording
```

<a id="sym-748380"></a>

## SStateTreeDebuggerView::CanStopRecording

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 106 · function

```
bool SStateTreeDebuggerView::CanStopRecording() const
```

Возвращает результат IsRecording без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает IsRecording()
```

<a id="sym-748381"></a>

## SStateTreeDebuggerView::StopRecording

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 111 · prototype

```
void SStateTreeDebuggerView::StopRecording()
```

[Разбор связанной реализации](symbols-0749.md#sym-748285)

<a id="sym-748382"></a>

## SStateTreeDebuggerView::HandleTracesStateChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 113 · prototype

```
void SStateTreeDebuggerView::HandleTracesStateChanged(EStateTreeTraceStatus TraceStatus)
```

[Разбор связанной реализации](symbols-0749.md#sym-748286)

<a id="sym-748383"></a>

## SStateTreeDebuggerView::HandleTracesStopped

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 114 · prototype

```
void SStateTreeDebuggerView::HandleTracesStopped()
```

[Разбор связанной реализации](symbols-0749.md#sym-748287)

<a id="sym-748384"></a>

## SStateTreeDebuggerView::CanResumeDebuggerAnalysis

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 116 · prototype

```
bool SStateTreeDebuggerView::CanResumeDebuggerAnalysis() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748288)

<a id="sym-748385"></a>

## SStateTreeDebuggerView::ResumeDebuggerAnalysis

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 117 · prototype

```
void SStateTreeDebuggerView::ResumeDebuggerAnalysis() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748289)

<a id="sym-748386"></a>

## SStateTreeDebuggerView::CanResetTracks

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 119 · prototype

```
bool SStateTreeDebuggerView::CanResetTracks() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748290)

<a id="sym-748387"></a>

## SStateTreeDebuggerView::ResetTracks

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 120 · prototype

```
void SStateTreeDebuggerView::ResetTracks()
```

[Разбор связанной реализации](symbols-0749.md#sym-748291)

<a id="sym-748388"></a>

## SStateTreeDebuggerView::CanStepBackToPreviousStateWithEvents

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 122 · prototype

```
bool SStateTreeDebuggerView::CanStepBackToPreviousStateWithEvents() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748333)

<a id="sym-748389"></a>

## SStateTreeDebuggerView::StepBackToPreviousStateWithEvents

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 123 · prototype

```
void SStateTreeDebuggerView::StepBackToPreviousStateWithEvents()
```

[Разбор связанной реализации](symbols-0749.md#sym-748334)

<a id="sym-748390"></a>

## SStateTreeDebuggerView::CanStepForwardToNextStateWithEvents

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 125 · prototype

```
bool SStateTreeDebuggerView::CanStepForwardToNextStateWithEvents() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748335)

<a id="sym-748391"></a>

## SStateTreeDebuggerView::StepForwardToNextStateWithEvents

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 126 · prototype

```
void SStateTreeDebuggerView::StepForwardToNextStateWithEvents()
```

[Разбор связанной реализации](symbols-0749.md#sym-748336)

<a id="sym-748392"></a>

## SStateTreeDebuggerView::CanStepBackToPreviousStateChange

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 128 · prototype

```
bool SStateTreeDebuggerView::CanStepBackToPreviousStateChange() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748337)

<a id="sym-748393"></a>

## SStateTreeDebuggerView::StepBackToPreviousStateChange

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 129 · prototype

```
void SStateTreeDebuggerView::StepBackToPreviousStateChange()
```

[Разбор связанной реализации](symbols-0749.md#sym-748338)

<a id="sym-748394"></a>

## SStateTreeDebuggerView::CanStepForwardToNextStateChange

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 131 · prototype

```
bool SStateTreeDebuggerView::CanStepForwardToNextStateChange() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748339)

<a id="sym-748395"></a>

## SStateTreeDebuggerView::StepForwardToNextStateChange

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 132 · prototype

```
void SStateTreeDebuggerView::StepForwardToNextStateChange()
```

[Разбор связанной реализации](symbols-0749.md#sym-748340)

<a id="sym-748396"></a>

## SStateTreeDebuggerView::OnTimeLineScrubPositionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 135 · prototype

```
void SStateTreeDebuggerView::OnTimeLineScrubPositionChanged(double Time,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0749.md#sym-748341)

Комментарий исходника

```
Callback from timeline widgets to update the debugger scrub state.
```

<a id="sym-748397"></a>

## SStateTreeDebuggerView::OnDebuggerScrubStateChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/SStateTreeDebuggerView.h, строка 138 · prototype

```
void SStateTreeDebuggerView::OnDebuggerScrubStateChanged(const UE::StateTreeDebugger::FScrubState & ScrubState)
```

[Разбор связанной реализации](symbols-0749.md#sym-748342)

Комментарий исходника

```
Callback used to reflect debugger scrub state in the UI.
```

<a id="sym-748398"></a>

## FStateTreeDebuggerCommands::FStateTreeDebuggerCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerCommands.cpp, строка 12 · function

```
FStateTreeDebuggerCommands::FStateTreeDebuggerCommands()
```

AST · строки 12–21

```
13 Инициализирует — : TCommands ( "StateTreeEditor.Debugger", // Context name for fast lookup LOCTEXT("StateTreeDebugger", "StateTree Debugger"), // Localized context name for displaying NAME_None, // Parent context name FStateTreeEditorStyle::Get().GetStyleSetName() )
20 Пустое тело функции.
```

<a id="sym-748399"></a>

## FStateTreeDebuggerCommands::RegisterCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerCommands.cpp, строка 23 · function

```
void FStateTreeDebuggerCommands::RegisterCommands()
```

AST · строки 23–35

```
25 Вызывает UI_COMMAND(StartRecording, "Start Recording", "Start a new trace session.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::R))
26 Вызывает UI_COMMAND(StopRecording, "Stop Recording", "Stop the current trace session.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::S))
28 Вызывает UI_COMMAND(PreviousFrameWithStateChange, "Previous State Change", "Jump to previous state changed frame", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Left))
29 Вызывает UI_COMMAND(PreviousFrameWithEvents, "Previous Frame", "Step one frame back", EUserInterfaceActionType::Button, FInputChord(EKeys::Left))
30 Вызывает UI_COMMAND(NextFrameWithEvents, "Next Frame", "Step one frame forward", EUserInterfaceActionType::Button, FInputChord(EKeys::Right))
31 Вызывает UI_COMMAND(NextFrameWithStateChange, "Next State Change", "Jump to next state changed frame", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Right))
32 Вызывает UI_COMMAND(ResumeDebuggerAnalysis, "Resume Analysis", "Resume trace analysis after hitting breakpoint", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(ResetTracks, "Reset Tracks", "Clear current tracks and associated events.", EUserInterfaceActionType::Button, FInputChord())
34 Вызывает UI_COMMAND(OpenRewindDebugger, "Open RewindDebugger", "Open RewindDebugger window and its details tab", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-748400"></a>

## FStateTreeDebuggerCommands::FStateTreeDebuggerCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerCommands.h, строка 15 · prototype

```
FStateTreeDebuggerCommands::FStateTreeDebuggerCommands()
```

[Разбор связанной реализации](symbols-0749.md#sym-748398)

<a id="sym-748401"></a>

## FStateTreeDebuggerCommands::RegisterCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerCommands.h, строка 18 · prototype

```
void FStateTreeDebuggerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0749.md#sym-748399)

Комментарий исходника

```
~ TCommands<> overrides
```

<a id="sym-748402"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::FInstanceTrackHelper

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 15 · function

```
UE::StateTreeDebugger::FInstanceTrackHelper::FInstanceTrackHelper(const FStateTreeInstanceDebugId InInstanceId,const TRange<double> & InViewRange)
```

AST · строки 15–20

```
16 Инициализирует — : InstanceId(InInstanceId) , ViewRange(InViewRange)
19 Записывает в TimelineData значение MakeShared<SStateTreeDebuggerEventTimelineView::FTimelineEventData>()
```

<a id="sym-748403"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::RebuildEventData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 22 · function

```
bool UE::StateTreeDebugger::FInstanceTrackHelper::RebuildEventData(const TNotNull<const UStateTree * > InStateTree,const FInstanceEventCollection & InEventCollection,const double InRecordingDuration,const double InScrubTime,FStateTreeTraceActiveStates * OutLastActiveStates,const bool bInIsStaleTrack) const
```

AST · строки 22–138

```
30 Если (InEventCollection.IsInvalid())
32   Возвращает false
35 Объявляет — const int32 PrevNumPoints = TimelineData->Points.Num();
36 Объявляет — const int32 PrevNumWindows = TimelineData->Windows.Num();
38 Вызывает TimelineData->Points.SetNum(0, EAllowShrinking::No)
39 Вызывает TimelineData->Windows.SetNum(0)
41 Объявляет — auto MakeRandomColor = [bActive = !bInIsStaleTrack](const uint32 InSeed)->FLinearColor { const FRandomStream Stream(InSeed); const uint8 Hue = static_cast<uint8>(Stream.FRand() * 255.0f); const uint8 SatVal = bActive ? 196 : 128; return FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal); };
49 Объявляет — const TConstArrayView<FFrameSpan> Spans = InEventCollection.FrameSpans;
50 Объявляет — const TConstArrayView<FStateTreeTraceEventVariantType> Events = InEventCollection.Events;
51 Объявляет — const uint32 NumStateChanges = InEventCollection.ActiveStatesChanges.Num();
53 Объявляет — TArray<FInstanceEventCollection::FContiguousTraceInfo> TracesInfo = InEventCollection.ContiguousTracesData;
55 Если (NumStateChanges > 0)
57   Вызывает TracesInfo.Emplace(InEventCollection.ActiveStatesChanges.Last().SpanIndex)
60 Объявляет — int32 StateChangeEndIndex = INDEX_NONE;
61 Цикл — for (int32 TraceIndex = 0; TraceIndex < TracesInfo.Num(); TraceIndex++)
63   Объявляет — FInstanceEventCollection::FContiguousTraceInfo TraceInfo = TracesInfo[TraceIndex];
65   Объявляет — const int32 StateChangeBeginIndex = (StateChangeEndIndex == INDEX_NONE) ? 0 : StateChangeEndIndex;
68   Записывает в StateChangeEndIndex значение InEventCollection.ActiveStatesChanges.IndexOfByPredicate( [LastSpanIndex = TraceInfo.LastSpanIndex](const FInstanceEventCollection::FActiveStatesChangePair& Pair) { return Pair.SpanIndex > LastSpanIndex; })
75   Если (StateChangeEndIndex == INDEX_NONE)
77     Записывает в StateChangeEndIndex значение NumStateChanges
80   Цикл — for (int32 StateChangeIndex = StateChangeBeginIndex; StateChangeIndex < StateChangeEndIndex; ++StateChangeIndex)
82     Объявляет — const uint32 SpanIndex = InEventCollection.ActiveStatesChanges[StateChangeIndex].SpanIndex;
83     Объявляет — const uint32 EventIndex = InEventCollection.ActiveStatesChanges[StateChangeIndex].EventIndex;
84     Объявляет — const FStateTreeTraceActiveStatesEvent& Event = Events[EventIndex].Get<FStateTreeTraceActiveStatesEvent>();
86     Объявляет — FString StatePath = Event.GetValueString(*InStateTree);
87     Объявляет — FFrameSpan Span = InEventCollection.FrameSpans[SpanIndex];
90     Если (OutLastActiveStates && Span.GetWorldTimeStart() <= InScrubTime)
93       Записывает в *OutLastActiveStates значение Event.ActiveStates
96     Объявляет — SStateTreeDebuggerEventTimelineView::FTimelineEventData::EventWindow& Window = TimelineData->Windows.AddDefaulted_GetRef();
97     Записывает в Window.Color значение MakeRandomColor(CityHash32(reinterpret_cast<const char*>(*StatePath), StatePath.Len() * sizeof(FString::ElementType)))
98     Записывает в Window.Description значение FText::FromString(StatePath)
99     Записывает в Window.TimeStart значение Span.GetWorldTimeStart()
102     Если (StateChangeIndex == (NumStateChanges - 1))
104       Записывает в Window.TimeEnd значение InRecordingDuration
106     Иначе
111       Объявляет — const int32 NextStateChangeSpanIndex = InEventCollection.ActiveStatesChanges[StateChangeIndex + 1].SpanIndex;
112       Записывает в Window.TimeEnd значение (StateChangeIndex < (StateChangeEndIndex - 1)) ? InEventCollection.FrameSpans[NextStateChangeSpanIndex].GetWorldTimeStart() : InEventCollection.FrameSpans[NextStateChangeSpanIndex - 1].GetWorldTimeEnd()
119 Цикл — for (int32 SpanIndex = 0; SpanIndex < Spans.Num(); SpanIndex++)
121   Объявляет — const FFrameSpan& Span = Spans[SpanIndex];
123   Объявляет — const int32 StartIndex = Span.EventIdx;
124   Объявляет — const int32 MaxIndex = (SpanIndex + 1 < Spans.Num()) ? Spans[SpanIndex + 1].EventIdx : Events.Num();
125   Цикл — for (int EventIndex = StartIndex; EventIndex < MaxIndex; ++EventIndex)
127     Если (Events[EventIndex].IsType<FStateTreeTraceLogEvent>())
129       Объявляет — SStateTreeDebuggerEventTimelineView::FTimelineEventData::EventPoint Point;
130       Записывает в Point.Time значение Span.GetWorldTimeStart()
131       Записывает в Point.Color значение FColorList::Salmon
132       Вызывает TimelineData->Points.Add(Point)
137 Возвращает (PrevNumPoints != TimelineData->Points.Num() || PrevNumWindows != TimelineData->Windows.Num())
```

<a id="sym-748404"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::RebuildEventData::__anon23bcbff00102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 42 · function

```
FLinearColor UE::StateTreeDebugger::FInstanceTrackHelper::RebuildEventData::__anon23bcbff00102(const uint32 InSeed)
```

Лямбда AST · строки 42–47

```
41 Захват лямбды — [bActive = !bInIsStaleTrack]
43 Объявляет — const FRandomStream Stream(InSeed);
44 Объявляет — const uint8 Hue = static_cast<uint8>(Stream.FRand() * 255.0f);
45 Объявляет — const uint8 SatVal = bActive ? 196 : 128;
46 Возвращает FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal)
```

<a id="sym-748405"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::RebuildEventData::__anon23bcbff00202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 70 · function

```
UE::StateTreeDebugger::FInstanceTrackHelper::RebuildEventData::__anon23bcbff00202(const FInstanceEventCollection::FActiveStatesChangePair& Pair)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [LastSpanIndex = TraceInfo.LastSpanIndex]
71 Возвращает Pair.SpanIndex > LastSpanIndex
```

<a id="sym-748406"></a>

## FStateTreeDebuggerInstanceTrack::FStateTreeDebuggerInstanceTrack

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 145 · function

```
FStateTreeDebuggerInstanceTrack::FStateTreeDebuggerInstanceTrack(const TSharedRef<SStateTreeDebuggerView> & InDebuggerView,const TSharedRef<FStateTreeDebugger> & InDebugger,const FStateTreeInstanceDebugId InInstanceId,const FText & InName,const TRange<double> & InViewRange)
```

AST · строки 145–158

```
152 Инициализирует — : FStateTreeDebuggerBaseTrack(FSlateIcon("StateTreeEditorStyle", "StateTreeEditor.Debugger.InstanceTrack", "StateTreeEditor.Debugger.InstanceTrack"), InName) , StateTreeDebuggerView(InDebuggerView) , StateTreeDebugger(InDebugger) , InstanceTrackHelper(new UE::StateTreeDebugger::FInstanceTrackHelper(InInstanceId, InViewRange)) , Descriptor(InDebugger.Get().GetDescriptor(InInstanceId))
157 Пустое тело функции.
```

<a id="sym-748407"></a>

## FStateTreeDebuggerInstanceTrack::OnSelected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 160 · function

```
void FStateTreeDebuggerInstanceTrack::OnSelected()
```

AST · строки 160–166

```
162 Если (const TSharedPtr<FStateTreeDebugger> Debugger = StateTreeDebugger.Pin())
164   Вызывает Debugger->SelectInstance(InstanceTrackHelper.Get().GetInstanceId())
```

<a id="sym-748408"></a>

## FStateTreeDebuggerInstanceTrack::UpdateInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 168 · function

```
bool FStateTreeDebuggerInstanceTrack::UpdateInternal()
```

AST · строки 168–206

```
170 Объявляет — const TSharedPtr<FStateTreeDebugger> Debugger = StateTreeDebugger.Pin();
171 Объявляет — const TSharedPtr<SStateTreeDebuggerView> DebuggerView = StateTreeDebuggerView.Pin();
172 Если (!Debugger.IsValid() || !DebuggerView.IsValid())
175   Возвращает false
178 Объявляет — double InstanceLastActiveTime = DebuggerView->GetExtrapolatedRecordedWorldTime();
179 Объявляет — const bool bIsStaleTrack = IsStale();
180 Если (bIsStaleTrack)
184   Записывает в InstanceLastActiveTime значение Descriptor->IsInstanceActive() ? StaleTime : Descriptor.Get()->Lifetime.GetUpperBoundValue()
186 Иначе
186   Если (!Descriptor->IsInstanceActive())
189     Записывает в InstanceLastActiveTime значение Descriptor.Get()->Lifetime.GetUpperBoundValue()
192 Объявляет — const bool bChanged = InstanceTrackHelper.Get().RebuildEventData(Debugger->GetAsset() , Debugger->GetEventCollection(InstanceTrackHelper.Get().GetInstanceId()) , InstanceLastActiveTime , Debugger->GetScrubTime() , /*OutLastActiveStates*/ nullptr , bIsStaleTrack);
200 Если (bChanged && IsStale())
202   Вызывает MarkAsActive()
205 Возвращает bChanged
```

<a id="sym-748409"></a>

## FStateTreeDebuggerInstanceTrack::GetTimelineViewInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 208 · function

```
TSharedPtr<SWidget> FStateTreeDebuggerInstanceTrack::GetTimelineViewInternal()
```

AST · строки 208–211

```
210 Возвращает InstanceTrackHelper.Get().CreateTimelineView()
```

<a id="sym-748410"></a>

## FStateTreeDebuggerOwnerTrack::FStateTreeDebuggerOwnerTrack

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 216 · function

```
FStateTreeDebuggerOwnerTrack::FStateTreeDebuggerOwnerTrack(const FText & InInstanceName)
```

AST · строки 216–219

```
217 Инициализирует — : FStateTreeDebuggerBaseTrack(FSlateIcon("StateTreeEditorStyle", "StateTreeEditor.Debugger.OwnerTrack", "StateTreeEditor.Debugger.OwnerTrack"), InInstanceName)
218 Пустое тело функции.
```

<a id="sym-748411"></a>

## FStateTreeDebuggerOwnerTrack::UpdateInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 221 · function

```
bool FStateTreeDebuggerOwnerTrack::UpdateInternal()
```

AST · строки 221–230

```
223 Объявляет — bool bChanged = false;
224 Перебор — for (const TSharedPtr<FStateTreeDebuggerInstanceTrack>& Track : SubTracks)
226   Записывает в bChanged значение Track->Update() || bChanged
229 Возвращает bChanged
```

<a id="sym-748412"></a>

## FStateTreeDebuggerOwnerTrack::GetChildrenInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 232 · function

```
TConstArrayView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> FStateTreeDebuggerOwnerTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 232–235

```
234 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(SubTracks.GetData()), SubTracks.Num())
```

<a id="sym-748413"></a>

## FStateTreeDebuggerOwnerTrack::MarkAsStale

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 237 · function

```
void FStateTreeDebuggerOwnerTrack::MarkAsStale(const double InStaleTime)
```

AST · строки 237–246

```
239 Перебор — for (TSharedPtr<FStateTreeDebuggerInstanceTrack>& Track : SubTracks)
241   Если (FStateTreeDebuggerInstanceTrack* InstanceTrack = Track.Get())
243     Вызывает InstanceTrack->MarkAsStale(InStaleTime)
```

<a id="sym-748414"></a>

## FStateTreeDebuggerOwnerTrack::IsStale

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.cpp, строка 248 · function

```
bool FStateTreeDebuggerOwnerTrack::IsStale() const
```

AST · строки 248–266

```
251 Если (SubTracks.IsEmpty())
253   Возвращает false
256 Перебор — for (const TSharedPtr<FStateTreeDebuggerInstanceTrack>& Track : SubTracks)
258   Объявляет — const FStateTreeDebuggerInstanceTrack* InstanceTrack = Track.Get();
259   Если (InstanceTrack && InstanceTrack->IsStale() == false)
261     Возвращает false
265 Возвращает true
```

<a id="sym-748415"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::FInstanceTrackHelper

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 22 · prototype

```
UE::StateTreeDebugger::FInstanceTrackHelper::FInstanceTrackHelper(const FStateTreeInstanceDebugId InInstanceId,const TRange<double> & InViewRange)
```

[Разбор связанной реализации](symbols-0749.md#sym-748402)

<a id="sym-748416"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::GetTimelineData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 24 · function

```
TSharedPtr<SStateTreeDebuggerEventTimelineView::FTimelineEventData> UE::StateTreeDebugger::FInstanceTrackHelper::GetTimelineData() const
```

AST · строки 24–27

```
26 Возвращает TimelineData
```

<a id="sym-748417"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::RebuildEventData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 34 · prototype

```
bool UE::StateTreeDebugger::FInstanceTrackHelper::RebuildEventData(TNotNull<const UStateTree * > InStateTree,const FInstanceEventCollection & InEventCollection,const double InRecordingDuration,const double InScrubTime,FStateTreeTraceActiveStates * OutLastActiveStates=nullptr,const bool bInIsStaleTrack=false) const
```

Комментарий исходника

```
Rebuild the timeline data from the provided Event collection
@return Whether the number of points, or windows, in the timeline data
changed since the last update.
```

<a id="sym-748418"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::GetInstanceId

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 42 · function

```
FStateTreeInstanceDebugId UE::StateTreeDebugger::FInstanceTrackHelper::GetInstanceId() const
```

AST · строки 42–45

```
44 Возвращает InstanceId
```

<a id="sym-748419"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::GetActiveStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 47 · function

```
const FStateTreeTraceActiveStates & UE::StateTreeDebugger::FInstanceTrackHelper::GetActiveStates() const
```

Границы Ctags · строки 47–50

```
49 Возвращает ActiveStates
```

<a id="sym-748420"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::SetActiveStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 52 · function

```
void UE::StateTreeDebugger::FInstanceTrackHelper::SetActiveStates(const FStateTreeTraceActiveStates & InActiveStates)
```

Выполняет присваивание ActiveStates из InActiveStates. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в ActiveStates значение InActiveStates
```

<a id="sym-748421"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::CreateTimelineView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 57 · function

```
TSharedPtr<SWidget> UE::StateTreeDebugger::FInstanceTrackHelper::CreateTimelineView()
```

AST · строки 57–76

```
59 Возвращает SNew(SStateTreeDebuggerEventTimelineView) .ViewRange_Lambda([WeakHelper = AsWeak()] { if (const TSharedPtr<FInstanceTrackHelper> Helper = WeakHelper.Pin()) { return Helper->ViewRange; } return TRange<double>{}; }) .EventData_Lambda([WeakHelper = AsWeak()]() { if (const TSharedPtr<FInstanceTrackHelper> Helper = WeakHelper.Pin()) { return Helper->TimelineData; } return TSharedPtr<SStateTreeDebuggerEventTimelineView::FTimelineEventData>{}; })
```

<a id="sym-748422"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::CreateTimelineView::__anon3fbd2d150102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 61 · function

```
UE::StateTreeDebugger::FInstanceTrackHelper::CreateTimelineView::__anon3fbd2d150102
```

Лямбда AST · строки 61–67

```
60 Захват лямбды — [WeakHelper = AsWeak()]
62 Если (const TSharedPtr<FInstanceTrackHelper> Helper = WeakHelper.Pin())
64   Возвращает Helper->ViewRange
66 Возвращает TRange<double>{}
```

<a id="sym-748423"></a>

## UE::StateTreeDebugger::FInstanceTrackHelper::CreateTimelineView::__anon3fbd2d150202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 69 · function

```
UE::StateTreeDebugger::FInstanceTrackHelper::CreateTimelineView::__anon3fbd2d150202()
```

Лямбда AST · строки 69–75

```
68 Захват лямбды — [WeakHelper = AsWeak()]
70 Если (const TSharedPtr<FInstanceTrackHelper> Helper = WeakHelper.Pin())
72   Возвращает Helper->TimelineData
74 Возвращает TSharedPtr<SStateTreeDebuggerEventTimelineView::FTimelineEventData>{}
```

<a id="sym-748424"></a>

## FStateTreeDebuggerBaseTrack::FStateTreeDebuggerBaseTrack

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 92 · function

```
FStateTreeDebuggerBaseTrack::FStateTreeDebuggerBaseTrack(const FSlateIcon & Icon,const FText & TrackName)
```

AST · строки 92–96

```
93 Инициализирует — : Icon(Icon) , TrackName(TrackName)
95 Пустое тело функции.
```

<a id="sym-748425"></a>

## FStateTreeDebuggerBaseTrack::IsStale

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 98 · function

```
bool FStateTreeDebuggerBaseTrack::IsStale() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–101

```
100 Возвращает false
```

<a id="sym-748426"></a>

## FStateTreeDebuggerBaseTrack::MarkAsStale

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 103 · function

```
void FStateTreeDebuggerBaseTrack::MarkAsStale(const double InStaleTime)
```

AST · строки 103–105

```
104 Пустое тело функции.
```

<a id="sym-748427"></a>

## FStateTreeDebuggerBaseTrack::OnSelected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 107 · function

```
void FStateTreeDebuggerBaseTrack::OnSelected()
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-748428"></a>

## FStateTreeDebuggerBaseTrack::GetIconInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 112 · function

```
FSlateIcon FStateTreeDebuggerBaseTrack::GetIconInternal()
```

AST · строки 112–115

```
114 Возвращает Icon
```

<a id="sym-748429"></a>

## FStateTreeDebuggerBaseTrack::GetNameInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 117 · function

```
FName FStateTreeDebuggerBaseTrack::GetNameInternal() const
```

AST · строки 117–120

```
119 Возвращает FName(TrackName.ToString())
```

<a id="sym-748430"></a>

## FStateTreeDebuggerBaseTrack::GetDisplayNameInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 122 · function

```
FText FStateTreeDebuggerBaseTrack::GetDisplayNameInternal() const
```

AST · строки 122–125

```
124 Возвращает TrackName
```

<a id="sym-748431"></a>

## FStateTreeDebuggerInstanceTrack::FStateTreeDebuggerInstanceTrack

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 134 · prototype

```
FStateTreeDebuggerInstanceTrack::FStateTreeDebuggerInstanceTrack(const TSharedRef<SStateTreeDebuggerView> & InDebuggerView,const TSharedRef<FStateTreeDebugger> & InDebugger,const FStateTreeInstanceDebugId InInstanceId,const FText & InName,const TRange<double> & InViewRange)
```

[Разбор связанной реализации](symbols-0749.md#sym-748406)

<a id="sym-748432"></a>

## FStateTreeDebuggerInstanceTrack::OnSelected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 141 · prototype

```
void FStateTreeDebuggerInstanceTrack::OnSelected()
```

[Разбор связанной реализации](symbols-0749.md#sym-748407)

<a id="sym-748433"></a>

## FStateTreeDebuggerInstanceTrack::MarkAsActive

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 143 · function

```
void FStateTreeDebuggerInstanceTrack::MarkAsActive()
```

Выполняет присваивание StaleTime из UE::StateTreeDebugger::FInstanceDescriptor::ActiveInstanceEndTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–146

```
145 Записывает в StaleTime значение UE::StateTreeDebugger::FInstanceDescriptor::ActiveInstanceEndTime
```

<a id="sym-748434"></a>

## FStateTreeDebuggerInstanceTrack::MarkAsStale

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 148 · function

```
void FStateTreeDebuggerInstanceTrack::MarkAsStale(const double InStaleTime)
```

AST · строки 148–155

```
151 Если (!IsStale())
153   Записывает в StaleTime значение InStaleTime
```

<a id="sym-748435"></a>

## FStateTreeDebuggerInstanceTrack::IsStale

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 157 · function

```
bool FStateTreeDebuggerInstanceTrack::IsStale() const
```

Результат определяет оператор != для левого операнда StaleTime и правого операнда UE::StateTreeDebugger::FInstanceDescriptor::ActiveInstanceEndTime.

AST · строки 157–160

```
159 Возвращает StaleTime != UE::StateTreeDebugger::FInstanceDescriptor::ActiveInstanceEndTime
```

<a id="sym-748436"></a>

## FStateTreeDebuggerInstanceTrack::UpdateInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 163 · prototype

```
bool FStateTreeDebuggerInstanceTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0749.md#sym-748408)

<a id="sym-748437"></a>

## FStateTreeDebuggerInstanceTrack::GetTimelineViewInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 164 · prototype

```
TSharedPtr<SWidget> FStateTreeDebuggerInstanceTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0749.md#sym-748409)

<a id="sym-748438"></a>

## FStateTreeDebuggerOwnerTrack::FStateTreeDebuggerOwnerTrack

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 179 · prototype

```
FStateTreeDebuggerOwnerTrack::FStateTreeDebuggerOwnerTrack(const FText & InInstanceName)
```

[Разбор связанной реализации](symbols-0749.md#sym-748410)

<a id="sym-748439"></a>

## FStateTreeDebuggerOwnerTrack::AddSubTrack

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 181 · function

```
void FStateTreeDebuggerOwnerTrack::AddSubTrack(const TSharedPtr<FStateTreeDebuggerInstanceTrack> & InSubTrack)
```

Передаёт управление SubTracks.Emplace с аргументами InSubTrack. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает SubTracks.Emplace(InSubTrack)
```

<a id="sym-748440"></a>

## FStateTreeDebuggerOwnerTrack::NumSubTracks

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 186 · function

```
int32 FStateTreeDebuggerOwnerTrack::NumSubTracks() const
```

Возвращает результат SubTracks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает SubTracks.Num()
```

<a id="sym-748441"></a>

## FStateTreeDebuggerOwnerTrack::MarkAsStale

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 191 · prototype

```
void FStateTreeDebuggerOwnerTrack::MarkAsStale(double InStaleTime)
```

[Разбор связанной реализации](symbols-0749.md#sym-748413)

<a id="sym-748442"></a>

## FStateTreeDebuggerOwnerTrack::IsStale

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 192 · prototype

```
bool FStateTreeDebuggerOwnerTrack::IsStale() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748414)

<a id="sym-748443"></a>

## FStateTreeDebuggerOwnerTrack::UpdateInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 195 · prototype

```
bool FStateTreeDebuggerOwnerTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0749.md#sym-748411)

<a id="sym-748444"></a>

## FStateTreeDebuggerOwnerTrack::GetChildrenInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerTrack.h, строка 196 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> FStateTreeDebuggerOwnerTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

Реализация для этой записи пока не установлена.

<a id="sym-748445"></a>

## UE::StateTreeEditor::DebuggerExtensions::OnConditionEvaluationModeChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 27 · function

```
void UE::StateTreeEditor::DebuggerExtensions::OnConditionEvaluationModeChanged(TSharedPtr<IPropertyHandle> StructProperty,const EStateTreeConditionEvaluationMode Mode)
```

AST · строки 27–41

```
29 Вызывает EditorNodeUtils::ModifyNodeInTransaction(LOCTEXT("OnEvaluationModeChanged", "Condition Evaluation Mode Changed"), StructProperty, [Mode](const TSharedPtr<IPropertyHandle>& StructProperty) { if (FStateTreeEditorNode* EditorNode = EditorNodeUtils::GetMutableCommonNode(StructProperty)) { if (FStateTreeConditionBase* ConditionBase = EditorNode->GetNode().GetPtr<FStateTreeConditionBase>()) { ConditionBase->EvaluationMode = Mode; } } })
```

<a id="sym-748446"></a>

## UE::StateTreeEditor::DebuggerExtensions::OnConditionEvaluationModeChanged::__anon7e3b30c90102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 32 · function

```
UE::StateTreeEditor::DebuggerExtensions::OnConditionEvaluationModeChanged::__anon7e3b30c90102(const TSharedPtr<IPropertyHandle>& StructProperty)
```

Лямбда AST · строки 32–40

```
31 Захват лямбды — [Mode]
33 Если (FStateTreeEditorNode* EditorNode = EditorNodeUtils::GetMutableCommonNode(StructProperty))
35   Если (FStateTreeConditionBase* ConditionBase = EditorNode->GetNode().GetPtr<FStateTreeConditionBase>())
37     Записывает в ConditionBase->EvaluationMode значение Mode
```

<a id="sym-748447"></a>

## UE::StateTreeEditor::DebuggerExtensions::OnTaskEnableToggled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 43 · function

```
void UE::StateTreeEditor::DebuggerExtensions::OnTaskEnableToggled(TSharedPtr<IPropertyHandle> StructProperty)
```

AST · строки 43–57

```
45 Вызывает EditorNodeUtils::ModifyNodeInTransaction(LOCTEXT("OnTaskEnableToggled", "Toggled Task Enabled"), StructProperty, [](const TSharedPtr<IPropertyHandle>& StructProperty) { if (FStateTreeEditorNode* EditorNode = EditorNodeUtils::GetMutableCommonNode(StructProperty)) { if (FStateTreeTaskBase* TaskBase = EditorNode->GetNode().GetPtr<FStateTreeTaskBase>()) { TaskBase->bTaskEnabled = !TaskBase->bTaskEnabled; } } })
```

<a id="sym-748448"></a>

## UE::StateTreeEditor::DebuggerExtensions::OnTaskEnableToggled::__anon7e3b30c90202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 48 · function

```
UE::StateTreeEditor::DebuggerExtensions::OnTaskEnableToggled::__anon7e3b30c90202(const TSharedPtr<IPropertyHandle>& StructProperty)
```

Лямбда AST · строки 48–56

```
47 Захват лямбды — []
49 Если (FStateTreeEditorNode* EditorNode = EditorNodeUtils::GetMutableCommonNode(StructProperty))
51   Если (FStateTreeTaskBase* TaskBase = EditorNode->GetNode().GetPtr<FStateTreeTaskBase>())
53     Записывает в TaskBase->bTaskEnabled значение !TaskBase->bTaskEnabled
```

<a id="sym-748449"></a>

## UE::StateTreeEditor::DebuggerExtensions::OnStateEnableToggled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 59 · function

```
void UE::StateTreeEditor::DebuggerExtensions::OnStateEnableToggled(TSharedPtr<IPropertyHandle> EnabledProperty)
```

AST · строки 59–74

```
61 Объявляет — FScopedTransaction Transaction(LOCTEXT("OnStateEnableToggled", "Toggled State Enabled"));
63 Объявляет — bool bEnabled = false;
64 Объявляет — const FPropertyAccess::Result Result = EnabledProperty->GetValue(bEnabled);
66 Если (Result == FPropertyAccess::MultipleValues || bEnabled == false)
68   Вызывает EnabledProperty->SetValue(true)
70 Иначе
72   Вызывает EnabledProperty->SetValue(false)
```

<a id="sym-748450"></a>

## UE::StateTreeEditor::DebuggerExtensions::HasStateBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 76 · function

```
bool UE::StateTreeEditor::DebuggerExtensions::HasStateBreakpoint(const TArray<TWeakObjectPtr<>> & StatesBeingCustomized,const UStateTreeEditorData * EditorData,const EStateTreeBreakpointType Type)
```

AST · строки 76–95

```
78 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
79   Если (EditorData == nullptr)
81     Возвращает false
83   Перебор — for (const TWeakObjectPtr<>& WeakStateObject : StatesBeingCustomized)
85     Если (const UStateTreeState* State = static_cast<const UStateTreeState*>(WeakStateObject.Get()))
87       Если (EditorData->HasBreakpoint(State->ID, Type))
89         Возвращает true
94 Возвращает false
```

<a id="sym-748451"></a>

## UE::StateTreeEditor::DebuggerExtensions::OnStateBreakpointToggled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 97 · function

```
void UE::StateTreeEditor::DebuggerExtensions::OnStateBreakpointToggled(const TArray<TWeakObjectPtr<>> & States,const TSharedPtr<FStateTreeViewModel> & StateTreeViewModel,const EStateTreeBreakpointType Type)
```

AST · строки 97–105

```
99 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
100   Если (StateTreeViewModel != nullptr)
102     Вызывает StateTreeViewModel->ToggleStateBreakpoints(States, Type)
```

<a id="sym-748452"></a>

## UE::StateTreeEditor::DebuggerExtensions::HasTaskBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 107 · function

```
bool UE::StateTreeEditor::DebuggerExtensions::HasTaskBreakpoint(TSharedPtr<IPropertyHandle> StructProperty,const TSharedPtr<FStateTreeViewModel> & StateTreeViewModel,const EStateTreeBreakpointType Type)
```

AST · строки 107–117

```
109 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
110   Объявляет — const FStateTreeEditorNode* Node = EditorNodeUtils::GetCommonNode(StructProperty);
111   Если (StateTreeViewModel != nullptr && Node != nullptr)
113     Возвращает StateTreeViewModel->HasBreakpoint(Node->ID, Type)
116 Возвращает false
```

<a id="sym-748453"></a>

## UE::StateTreeEditor::DebuggerExtensions::OnTaskBreakpointToggled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 119 · function

```
void UE::StateTreeEditor::DebuggerExtensions::OnTaskBreakpointToggled(TSharedPtr<IPropertyHandle> StructProperty,const TSharedPtr<FStateTreeViewModel> & StateTreeViewModel,const EStateTreeBreakpointType Type)
```

AST · строки 119–128

```
121 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
122   Объявляет — const FStateTreeEditorNode* Node = EditorNodeUtils::GetMutableCommonNode(StructProperty);
123   Если (StateTreeViewModel != nullptr && Node != nullptr)
125     Вызывает StateTreeViewModel->ToggleTaskBreakpoint(Node->ID, Type)
```

<a id="sym-748454"></a>

## UE::StateTreeEditor::DebuggerExtensions::GetBreakpointCheckState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 130 · function

```
ECheckBoxState UE::StateTreeEditor::DebuggerExtensions::GetBreakpointCheckState(const TSharedPtr<IPropertyHandle> & StructPropertyHandle,const UStateTreeEditorData * EditorData,TFunctionRef<ECheckBoxState (const UObject & OuterObject,const IPropertyHandle & PropertyHandle,const UStateTreeEditorData &)> Callback)
```

AST · строки 130–166

```
135 Объявляет — ECheckBoxState CommonState = ECheckBoxState::Unchecked;
136 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
137   Если (StructPropertyHandle.IsValid() == false || StructPropertyHandle->IsValidHandle() == false || EditorData == nullptr)
141     Возвращает CommonState
144   Объявляет — TArray<UObject*> OuterObjects;
145   Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
147   Записывает в CommonState значение ECheckBoxState::Undetermined
148   Перебор — for (const UObject* OuterObject : OuterObjects)
150     Если (OuterObject != nullptr)
152       Объявляет — const ECheckBoxState State = Callback(*OuterObject, *StructPropertyHandle.Get(), *EditorData);
153       Если (CommonState == ECheckBoxState::Undetermined)
155         Записывает в CommonState значение State
157       Иначе
157         Если (CommonState != State)
159           Записывает в CommonState значение ECheckBoxState::Undetermined
160           Выходит из ближайшего цикла или switch — break;
165 Возвращает CommonState
```

<a id="sym-748455"></a>

## UE::StateTreeEditor::DebuggerExtensions::GetTransitionBreakpointCheckState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 168 · function

```
ECheckBoxState UE::StateTreeEditor::DebuggerExtensions::GetTransitionBreakpointCheckState(const TSharedPtr<IPropertyHandle> & StructPropertyHandle,const UStateTreeEditorData * EditorData)
```

AST · строки 168–187

```
170 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
171   Возвращает GetBreakpointCheckState(StructPropertyHandle, EditorData, [](const UObject& OuterObject, const IPropertyHandle& PropertyHandle, const UStateTreeEditorData& EditorData) { const UStateTreeState* TreeState = Cast<UStateTreeState>(&OuterObject); const int32 IndexInArray = PropertyHandle.GetIndexInArray(); if (TreeState->Transitions.IsValidIndex(IndexInArray)) { return EditorData.HasBreakpoint(TreeState->Transitions[IndexInArray].ID, EStateTreeBreakpointType::OnTransition) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; })
184   Ветка препроцессора — #else
185     Возвращает ECheckBoxState::Unchecked
```

<a id="sym-748456"></a>

## UE::StateTreeEditor::DebuggerExtensions::GetTransitionBreakpointCheckState::__anon7e3b30c90302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 173 · function

```
UE::StateTreeEditor::DebuggerExtensions::GetTransitionBreakpointCheckState::__anon7e3b30c90302(const UObject& OuterObject, const IPropertyHandle& PropertyHandle, const UStateTreeEditorData& EditorData)
```

Лямбда AST · строки 173–183

```
172 Захват лямбды — []
174 Объявляет — const UStateTreeState* TreeState = Cast<UStateTreeState>(&OuterObject);
175 Объявляет — const int32 IndexInArray = PropertyHandle.GetIndexInArray();
176 Если (TreeState->Transitions.IsValidIndex(IndexInArray))
178   Возвращает EditorData.HasBreakpoint(TreeState->Transitions[IndexInArray].ID, EStateTreeBreakpointType::OnTransition) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
182 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-748457"></a>

## UE::StateTreeEditor::DebuggerExtensions::GetTransitionEnabledCheckState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 189 · function

```
ECheckBoxState UE::StateTreeEditor::DebuggerExtensions::GetTransitionEnabledCheckState(const TSharedPtr<IPropertyHandle> & StructPropertyHandle)
```

AST · строки 189–218

```
191 Объявляет — ECheckBoxState CommonState = ECheckBoxState::Checked;
193 Если (!StructPropertyHandle.IsValid() || !StructPropertyHandle->IsValidHandle())
195   Возвращает CommonState
198 Объявляет — const TSharedPtr<IPropertyHandle> EnabledProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, bTransitionEnabled));
199 Если (ensureMsgf(EnabledProperty.IsValid() && EnabledProperty->IsValidHandle(), TEXT("The property is missing keywords in its UPROPERTY macro to be exposed to the Editor, or doesn't have a UPROPERTY macro.")))
202   Объявляет — bool bEnabled = false;
204   Выбор ветви — switch (EnabledProperty->GetValue(bEnabled))
206     Ветка FPropertyAccess::MultipleValues
207       Записывает в CommonState значение ECheckBoxState::Undetermined
208       Выходит из ближайшего цикла или switch — break;
209     Ветка FPropertyAccess::Success
210       Записывает в CommonState значение bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
211       Выходит из ближайшего цикла или switch — break;
212     Ветка FPropertyAccess::Fail
213     Ветка default
214       Выходит из ближайшего цикла или switch — break;
217 Возвращает CommonState
```

<a id="sym-748458"></a>

## UE::StateTreeEditor::DebuggerExtensions::OnTransitionEnableToggled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 220 · function

```
void UE::StateTreeEditor::DebuggerExtensions::OnTransitionEnableToggled(const TSharedPtr<IPropertyHandle> & StructPropertyHandle)
```

AST · строки 220–245

```
222 Если (!StructPropertyHandle.IsValid() || !StructPropertyHandle->IsValidHandle())
224   Завершает вызов без значения
227 Объявляет — const TSharedPtr<IPropertyHandle> EnabledProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, bTransitionEnabled));
228 Если (ensureMsgf(EnabledProperty.IsValid() && EnabledProperty->IsValidHandle(), TEXT("The property is missing keywords in its UPROPERTY macro to be exposed to the Editor, or doesn't have a UPROPERTY macro.")))
231   Объявляет — FScopedTransaction Transaction(LOCTEXT("OnStateEnableToggled", "Toggled State Enabled"));
233   Объявляет — bool bEnabled = false;
234   Объявляет — const FPropertyAccess::Result Result = EnabledProperty->GetValue(bEnabled);
236   Если (Result == FPropertyAccess::MultipleValues || bEnabled == false)
238     Вызывает EnabledProperty->SetValue(true)
240   Иначе
242     Вызывает EnabledProperty->SetValue(false)
```

<a id="sym-748459"></a>

## UE::StateTreeEditor::DebuggerExtensions::OnTransitionBreakpointToggled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 247 · function

```
void UE::StateTreeEditor::DebuggerExtensions::OnTransitionBreakpointToggled(const TSharedPtr<IPropertyHandle> & StructPropertyHandle,const TSharedPtr<FStateTreeViewModel> & StateTreeViewModel)
```

AST · строки 247–285

```
249 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
250   Если (StructPropertyHandle.IsValid() == false || StructPropertyHandle->IsValidHandle() == false || StateTreeViewModel == nullptr)
254     Завершает вызов без значения
258   Объявляет — const ECheckBoxState CommonState = GetTransitionBreakpointCheckState(StructPropertyHandle, StateTreeViewModel->GetStateTreeEditorData());
259   Объявляет — const ECheckBoxState ToggledState = (CommonState == ECheckBoxState::Checked) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked;
260   Объявляет — const IPropertyHandle& PropertyHandle = *(StructPropertyHandle.Get());
262   Объявляет — TArray<UObject*> OuterObjects;
263   Объявляет — TArray<TNotNull<const FStateTreeTransition*>> Transitions;
264   Вызывает PropertyHandle.GetOuterObjects(OuterObjects)
266   Если (OuterObjects.Num() > 0)
268     Перебор — for (const UObject* OuterObject : OuterObjects)
270       Если (const UStateTreeState* TreeState = Cast<UStateTreeState>(OuterObject))
272         Объявляет — const int32 IndexInArray = PropertyHandle.GetIndexInArray();
274         Если (TreeState->Transitions.IsValidIndex(IndexInArray))
276           Вызывает Transitions.Push(&TreeState->Transitions[IndexInArray])
282   Вызывает StateTreeViewModel->ToggleTransitionBreakpoint(Transitions, ToggledState)
```

<a id="sym-748460"></a>

## UE::StateTreeEditor::DebuggerExtensions::GetWeakOuterObjects

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 287 · function

```
TArray<TWeakObjectPtr<UObject>> UE::StateTreeEditor::DebuggerExtensions::GetWeakOuterObjects(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 287–298

```
289 Объявляет — TArray<UObject*> OuterObjects;
290 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
292 Объявляет — TArray<TWeakObjectPtr<UObject>> WeakOuterObjects;
293 Перебор — for (UObject* Object : OuterObjects)
295   Вызывает WeakOuterObjects.Add(Object)
297 Возвращает WeakOuterObjects
```

<a id="sym-748461"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateStateWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 300 · function

```
TSharedRef<SWidget> UE::StateTreeEditor::DebuggerExtensions::CreateStateWidget(TSharedPtr<IPropertyHandle> StateEnabledProperty,const TSharedPtr<FStateTreeViewModel> & StateTreeViewModel)
```

AST · строки 300–379

```
302 Объявляет — TWeakObjectPtr<const UStateTreeEditorData> WeakTreeData = StateTreeViewModel != nullptr ? StateTreeViewModel->GetStateTreeEditorData() : nullptr;
303 Объявляет — TArray<TWeakObjectPtr<UObject>> StatesBeingCustomized = GetWeakOuterObjects(StateEnabledProperty);
305 Объявляет — const TSharedRef<SHorizontalBox> HeaderContentWidget = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) // Disabled Label + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(6, 1)) .BorderImage(FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label")) .Visibility_Lambda([Property = StateEnabledProperty] { bool bEnabled = false; Property->GetValue(bEnabled); return bEnabled ? EVisibility::Collapsed : EVisibility::Visible; }) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("LabelDisabled", "DISABLED")) .ToolTipText(LOCTEXT("DisabledStateTooltip", "This state has been disabled.")) ] ] // Break on enter Label + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(6, 2)) .BorderImage(FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label")) .Visibility_Lambda([StatesBeingCustomized, WeakTreeData] { return HasStateBreakpoint(StatesBeingCustomized, WeakTreeData.Get(), EStateTreeBreakpointType::OnEnter) ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("LabelOnEnterBreakpoint", "BREAK ON ENTER")) .ToolTipText(LOCTEXT("BreakOnEnterTaskTooltip", "Break when entering this task.")) ] ] // Break on exit Label + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(6, 2)) .BorderImage(FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label")) .Visibility_Lambda([StatesBeingCustomized, WeakTreeData] { return HasStateBreakpoint(StatesBeingCustomized, WeakTreeData.Get(), EStateTreeBreakpointType::OnExit) ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("LabelOnExitBreakpoint", "BREAK ON EXIT")) .ToolTipText(LOCTEXT("BreakOnExitTaskTooltip", "Break when exiting this task.")) ] ];
378 Возвращает HeaderContentWidget
```

<a id="sym-748462"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateStateWidget::__anon7e3b30c90402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 318 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateStateWidget::__anon7e3b30c90402
```

Лямбда AST · строки 318–322

```
317 Захват лямбды — [Property = StateEnabledProperty]
319 Объявляет — bool bEnabled = false;
320 Вызывает Property->GetValue(bEnabled)
321 Возвращает bEnabled ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-748463"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateStateWidget::__anon7e3b30c90502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 343 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateStateWidget::__anon7e3b30c90502
```

Лямбда AST · строки 343–345

```
342 Захват лямбды — [StatesBeingCustomized, WeakTreeData]
344 Возвращает HasStateBreakpoint(StatesBeingCustomized, WeakTreeData.Get(), EStateTreeBreakpointType::OnEnter) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748464"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateStateWidget::__anon7e3b30c90602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 366 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateStateWidget::__anon7e3b30c90602
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — [StatesBeingCustomized, WeakTreeData]
367 Возвращает HasStateBreakpoint(StatesBeingCustomized, WeakTreeData.Get(), EStateTreeBreakpointType::OnExit) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748465"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 381 · function

```
void UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems(FMenuBuilder & InMenuBuilder,TSharedPtr<IPropertyHandle> StateEnabledProperty,const TSharedPtr<FStateTreeViewModel> & StateTreeViewModel)
```

AST · строки 381–467

```
383 Объявляет — TWeakObjectPtr WeakTreeData = StateTreeViewModel != nullptr ? StateTreeViewModel->GetStateTreeEditorData() : nullptr;
384 Объявляет — TArray<TWeakObjectPtr<UObject>> StatesBeingCustomized = GetWeakOuterObjects(StateEnabledProperty);
386 Вызывает InMenuBuilder.BeginSection(FName("Options"), LOCTEXT("StateOptions", "State Debug Options"))
387 Вызывает InMenuBuilder.AddMenuEntry ( LOCTEXT("ToggleStateEnabled", "State Enabled"), LOCTEXT("ToggleStateEnabled_ToolTip", "Enables or disables selected state(s). StateTree must be recompiled to take effect."), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([StateEnabledProperty] { OnStateEnableToggled(StateEnabledProperty); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([StateEnabledProperty] { bool bEnabled = false; if (StateEnabledProperty && StateEnabledProperty->IsValidHandle()) { const FPropertyAccess::Result Result = StateEnabledProperty->GetValue(bEnabled); if (Result == FPropertyAccess::MultipleValues) { return ECheckBoxState::Undetermined; } } return bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check )
417 Вызывает InMenuBuilder.AddSeparator()
418 Вызывает InMenuBuilder.AddMenuEntry ( LOCTEXT("ToggleOnEnterStateBreakpoint", "Break on Enter"), LOCTEXT("ToggleOnEnterStateBreakpoint_ToolTip", "Enables or disables breakpoint when entering selected state(s). (Debugger Window required)"), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([StatesBeingCustomized, StateTreeViewModel] { OnStateBreakpointToggled(StatesBeingCustomized, StateTreeViewModel, EStateTreeBreakpointType::OnEnter); }), FCanExecuteAction::CreateLambda([StateTreeViewModel] { return StateTreeViewModel != nullptr && StateTreeViewModel->CanProcessBreakpoints(); }), FGetActionCheckState::CreateLambda([StatesBeingCustomized, WeakTreeData] { return HasStateBreakpoint(StatesBeingCustomized, WeakTreeData.Get(), EStateTreeBreakpointType::OnEnter) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check )
441 Вызывает InMenuBuilder.AddMenuEntry ( LOCTEXT("ToggleOnExitStateBreakpoint", "Break on Exit"), LOCTEXT("ToggleOnExitStateBreakpoint_ToolTip", "Enables or disables breakpoint when exiting selected state(s). (Debugger Window required)"), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([StatesBeingCustomized, StateTreeViewModel] { OnStateBreakpointToggled(StatesBeingCustomized, StateTreeViewModel, EStateTreeBreakpointType::OnExit); }), FCanExecuteAction::CreateLambda([StateTreeViewModel] { return StateTreeViewModel != nullptr && (StateTreeViewModel->CanAddStateBreakpoint(EStateTreeBreakpointType::OnExit) || StateTreeViewModel->CanRemoveStateBreakpoint(EStateTreeBreakpointType::OnExit)); }), FGetActionCheckState::CreateLambda([StatesBeingCustomized, WeakTreeData] { return HasStateBreakpoint(StatesBeingCustomized, WeakTreeData.Get(), EStateTreeBreakpointType::OnExit) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check )
465 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-748466"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 395 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90702
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — [StateEnabledProperty]
396 Вызывает OnStateEnableToggled(StateEnabledProperty)
```

<a id="sym-748467"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 400 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90802
```

Лямбда AST · строки 400–412

```
399 Захват лямбды — [StateEnabledProperty]
401 Объявляет — bool bEnabled = false;
402 Если (StateEnabledProperty && StateEnabledProperty->IsValidHandle())
404   Объявляет — const FPropertyAccess::Result Result = StateEnabledProperty->GetValue(bEnabled);
405   Если (Result == FPropertyAccess::MultipleValues)
407     Возвращает ECheckBoxState::Undetermined
411 Возвращает bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-748468"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 426 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90902
```

Лямбда AST · строки 426–428

```
425 Захват лямбды — [StatesBeingCustomized, StateTreeViewModel]
427 Вызывает OnStateBreakpointToggled(StatesBeingCustomized, StateTreeViewModel, EStateTreeBreakpointType::OnEnter)
```

<a id="sym-748469"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 430 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90a02
```

Лямбда AST · строки 430–432

```
429 Захват лямбды — [StateTreeViewModel]
431 Возвращает StateTreeViewModel != nullptr && StateTreeViewModel->CanProcessBreakpoints()
```

<a id="sym-748470"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 434 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90b02
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [StatesBeingCustomized, WeakTreeData]
435 Возвращает HasStateBreakpoint(StatesBeingCustomized, WeakTreeData.Get(), EStateTreeBreakpointType::OnEnter) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-748471"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 449 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90c02
```

Лямбда AST · строки 449–451

```
448 Захват лямбды — [StatesBeingCustomized, StateTreeViewModel]
450 Вызывает OnStateBreakpointToggled(StatesBeingCustomized, StateTreeViewModel, EStateTreeBreakpointType::OnExit)
```

<a id="sym-748472"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 453 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90d02
```

Лямбда AST · строки 453–456

```
452 Захват лямбды — [StateTreeViewModel]
454 Возвращает StateTreeViewModel != nullptr && (StateTreeViewModel->CanAddStateBreakpoint(EStateTreeBreakpointType::OnExit) || StateTreeViewModel->CanRemoveStateBreakpoint(EStateTreeBreakpointType::OnExit))
```

<a id="sym-748473"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90e02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 458 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems::__anon7e3b30c90e02
```

Лямбда AST · строки 458–460

```
457 Захват лямбды — [StatesBeingCustomized, WeakTreeData]
459 Возвращает HasStateBreakpoint(StatesBeingCustomized, WeakTreeData.Get(), EStateTreeBreakpointType::OnExit) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-748474"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 469 · function

```
TSharedRef<SWidget> UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget(const TSharedPtr<IPropertyHandle> & StructPropertyHandle,const TSharedPtr<FStateTreeViewModel> & StateTreeViewModel)
```

AST · строки 469–623

```
471 Объявляет — using namespace EditorNodeUtils;
473 Объявляет — bool bIsTask = false;
474 Объявляет — bool bIsCondition = false;
475 Если (const FStructProperty* TmpStructProperty = CastField<FStructProperty>(StructPropertyHandle->GetProperty()))
477   Если (TmpStructProperty->Struct->IsChildOf(TBaseStructure<FStateTreeEditorNode>::Get()))
479     Объявляет — const UScriptStruct* ScriptStruct = nullptr;
480     Если (const FStateTreeEditorNode* EditorNode = GetCommonNode(StructPropertyHandle))
482       Записывает в ScriptStruct значение EditorNode->GetNode().GetScriptStruct()
485     Если (ScriptStruct != nullptr)
487       Записывает в bIsTask значение ScriptStruct->IsChildOf(TBaseStructure<FStateTreeTaskBase>::Get())
488       Записывает в bIsCondition значение ScriptStruct->IsChildOf(TBaseStructure<FStateTreeConditionBase>::Get())
494 Если (bIsCondition == false && bIsTask == false)
496   Возвращает SNullWidget::NullWidget
499 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) // Disabled Label + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(6.0f, 2.0f)) .BorderImage(FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label")) .Visibility_Lambda([StructPropertyHandle] { return IsEditorNodeEnabled(StructPropertyHandle) ? EVisibility::Collapsed : EVisibility::Visible; }) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("LabelDisabled", "DISABLED")) .ToolTipText(LOCTEXT("DisabledTaskTooltip", "This task has been disabled.")) ] ] // Break on enter Label + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(6.0f, 2.0f)) .BorderImage(FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label")) .Visibility_Lambda([StructPropertyHandle, StateTreeViewModel] { return HasTaskBreakpoint(StructPropertyHandle, StateTreeViewModel, EStateTreeBreakpointType::OnEnter) ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("LabelOnEnterBreakpoint", "BREAK ON ENTER")) .ToolTipText(LOCTEXT("BreakOnEnterTaskTooltip", "Break when entering this task.")) ] ] // Break on exit Label + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(6.0f, 2.0f)) .BorderImage(FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label")) .Visibility_Lambda([StructPropertyHandle, StateTreeViewModel] { return HasTaskBreakpoint(StructPropertyHandle, StateTreeViewModel, EStateTreeBreakpointType::OnExit) ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("LabelOnExitBreakpoint", "BREAK ON EXIT")) .ToolTipText(LOCTEXT("BreakOnExitTaskTooltip", "Break when exiting this task.")) ] ] // Force True / Force False Label + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(6.0f, 2.0f)) .BorderImage(FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label")) .BorderBackgroundColor_Lambda([StructPropertyHandle] { return GetConditionEvaluationMode(StructPropertyHandle) == EStateTreeConditionEvaluationMode::ForcedTrue ? FStyleColors::AccentGreen.GetSpecifiedColor() : FStyleColors::AccentRed.GetSpecifiedColor(); }) .Visibility_Lambda([StructPropertyHandle] { return GetConditionEvaluationMode(StructPropertyHandle) != EStateTreeConditionEvaluationMode::Evaluated ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .Text(LOCTEXT("ConditionForcedTrue", "TRUE")) .ToolTipText(LOCTEXT("ForcedTrueConditionTooltip", "This condition is not evaluated and result forced to 'true'.")) .Visibility_Lambda([StructPropertyHandle] { return GetConditionEvaluationMode(StructPropertyHandle) == EStateTreeConditionEvaluationMode::ForcedTrue ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SOverlay::Slot() [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .Text(LOCTEXT("ConditionForcedFalse", "FALSE")) .ToolTipText(LOCTEXT("ForcedFalseConditionTooltip", "This condition is not evaluated and result forced to 'false'.")) .Visibility_Lambda([StructPropertyHandle] { return GetConditionEvaluationMode(StructPropertyHandle) == EStateTreeConditionEvaluationMode::ForcedFalse ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ] ]
```

<a id="sym-748475"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c90f02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 518 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c90f02
```

Лямбда AST · строки 518–520

```
517 Захват лямбды — [StructPropertyHandle]
519 Возвращает IsEditorNodeEnabled(StructPropertyHandle) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-748476"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c91002

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 541 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c91002
```

Лямбда AST · строки 541–543

```
540 Захват лямбды — [StructPropertyHandle, StateTreeViewModel]
542 Возвращает HasTaskBreakpoint(StructPropertyHandle, StateTreeViewModel, EStateTreeBreakpointType::OnEnter) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748477"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c91102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 564 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c91102
```

Лямбда AST · строки 564–566

```
563 Захват лямбды — [StructPropertyHandle, StateTreeViewModel]
565 Возвращает HasTaskBreakpoint(StructPropertyHandle, StateTreeViewModel, EStateTreeBreakpointType::OnExit) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748478"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c91202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 587 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c91202
```

Лямбда AST · строки 587–591

```
586 Захват лямбды — [StructPropertyHandle]
588 Возвращает GetConditionEvaluationMode(StructPropertyHandle) == EStateTreeConditionEvaluationMode::ForcedTrue ? FStyleColors::AccentGreen.GetSpecifiedColor() : FStyleColors::AccentRed.GetSpecifiedColor()
```

<a id="sym-748479"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c91302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 593 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c91302
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [StructPropertyHandle]
594 Возвращает GetConditionEvaluationMode(StructPropertyHandle) != EStateTreeConditionEvaluationMode::Evaluated ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748480"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c91402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 605 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c91402
```

Лямбда AST · строки 605–607

```
604 Захват лямбды — [StructPropertyHandle]
606 Возвращает GetConditionEvaluationMode(StructPropertyHandle) == EStateTreeConditionEvaluationMode::ForcedTrue ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748481"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c91502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 616 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget::__anon7e3b30c91502
```

Лямбда AST · строки 616–618

```
615 Захват лямбды — [StructPropertyHandle]
617 Возвращает GetConditionEvaluationMode(StructPropertyHandle) == EStateTreeConditionEvaluationMode::ForcedFalse ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748482"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 625 · function

```
void UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems(FMenuBuilder & InMenuBuilder,const TSharedPtr<IPropertyHandle> & StructPropertyHandle,const TSharedPtr<FStateTreeViewModel> & StateTreeViewModel)
```

AST · строки 625–791

```
627 Объявляет — using namespace EditorNodeUtils;
629 Объявляет — bool bIsTask = false;
630 Объявляет — bool bIsCondition = false;
631 Если (const FStructProperty* TmpStructProperty = CastField<FStructProperty>(StructPropertyHandle->GetProperty()))
633   Если (TmpStructProperty->Struct->IsChildOf(TBaseStructure<FStateTreeEditorNode>::Get()))
635     Объявляет — const UScriptStruct* ScriptStruct = nullptr;
636     Если (const FStateTreeEditorNode* EditorNode = GetCommonNode(StructPropertyHandle))
638       Записывает в ScriptStruct значение EditorNode->GetNode().GetScriptStruct()
641     Если (ScriptStruct != nullptr)
643       Записывает в bIsTask значение ScriptStruct->IsChildOf(TBaseStructure<FStateTreeTaskBase>::Get())
644       Записывает в bIsCondition значение ScriptStruct->IsChildOf(TBaseStructure<FStateTreeConditionBase>::Get())
650 Если (bIsCondition == false && bIsTask == false)
652   Завершает вызов без значения
655 Если (bIsTask)
657   Вызывает InMenuBuilder.BeginSection(FName("Options"), LOCTEXT("TaskOptions", "Task Debug Options"))
658   Вызывает InMenuBuilder.AddMenuEntry ( LOCTEXT("ToggleTaskEnabled", "Task Enabled"), LOCTEXT("ToggleTaskEnabled_ToolTip", "Enables or disables selected task(s). StateTree must be recompiled to take effect."), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([StructPropertyHandle] { OnTaskEnableToggled(StructPropertyHandle); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([StructPropertyHandle] { return IsTaskDisabled(StructPropertyHandle) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; }) ), NAME_None, EUserInterfaceActionType::Check )
675   Вызывает InMenuBuilder.AddSeparator()
676   Вызывает InMenuBuilder.AddMenuEntry ( LOCTEXT("ToggleOnEnterTaskBreakpoint", "Break on Enter"), LOCTEXT("ToggleOnEnterTaskBreakpoint_ToolTip", "Enables or disables breakpoint when entering selected task(s). (Debugger Window required)"), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([StructPropertyHandle, StateTreeViewModel] { OnTaskBreakpointToggled(StructPropertyHandle, StateTreeViewModel, EStateTreeBreakpointType::OnEnter); }), FCanExecuteAction::CreateLambda([StateTreeViewModel] { return StateTreeViewModel != nullptr && StateTreeViewModel->CanProcessBreakpoints(); }), FGetActionCheckState::CreateLambda([StructPropertyHandle, StateTreeViewModel] { return HasTaskBreakpoint(StructPropertyHandle, StateTreeViewModel, EStateTreeBreakpointType::OnEnter) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check )
699   Вызывает InMenuBuilder.AddMenuEntry ( LOCTEXT("ToggleOnExitTaskBreakpoint", "Break on Exit"), LOCTEXT("ToggleOnExitTaskBreakpoint_ToolTip", "Enables or disables breakpoint when exiting selected task(s). (Debugger Window required)"), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([StructPropertyHandle, StateTreeViewModel] { OnTaskBreakpointToggled(StructPropertyHandle, StateTreeViewModel, EStateTreeBreakpointType::OnExit); }), FCanExecuteAction::CreateLambda([StateTreeViewModel] { return StateTreeViewModel != nullptr && StateTreeViewModel->CanProcessBreakpoints(); }), FGetActionCheckState::CreateLambda([StructPropertyHandle, StateTreeViewModel] { return HasTaskBreakpoint(StructPropertyHandle, StateTreeViewModel, EStateTreeBreakpointType::OnExit) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check )
722   Вызывает InMenuBuilder.EndSection()
725 Если (bIsCondition)
727   Вызывает InMenuBuilder.BeginSection(FName("Options"), LOCTEXT("ConditionOptions", "Condition Debug Options"))
728   Вызывает InMenuBuilder.AddMenuEntry ( LOCTEXT("Evaluate", "Evaluate"), LOCTEXT("Evaluate_ToolTip", "Condition result is evaluated (normal behavior)"), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([StructPropertyHandle] { OnConditionEvaluationModeChanged(StructPropertyHandle, EStateTreeConditionEvaluationMode::Evaluated); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([StructPropertyHandle] { return GetConditionEvaluationMode(StructPropertyHandle) == EStateTreeConditionEvaluationMode::Evaluated; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
748   Вызывает InMenuBuilder.AddMenuEntry ( LOCTEXT("ForceTrue", "Force True"), LOCTEXT("ForceTrue_ToolTip", "Result is forced to 'true' (condition is not evaluated)"), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([StructPropertyHandle] { OnConditionEvaluationModeChanged(StructPropertyHandle, EStateTreeConditionEvaluationMode::ForcedTrue); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([StructPropertyHandle] { return GetConditionEvaluationMode(StructPropertyHandle) == EStateTreeConditionEvaluationMode::ForcedTrue; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
768   Вызывает InMenuBuilder.AddMenuEntry ( LOCTEXT("ForceFalse", "Force False"), LOCTEXT("ForceFalse_ToolTip", "Result is forced to 'false' (condition is not evaluated)"), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([StructPropertyHandle] { OnConditionEvaluationModeChanged(StructPropertyHandle, EStateTreeConditionEvaluationMode::ForcedFalse); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([StructPropertyHandle] { return GetConditionEvaluationMode(StructPropertyHandle) == EStateTreeConditionEvaluationMode::ForcedFalse; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
789   Вызывает InMenuBuilder.EndSection()
```

<a id="sym-748483"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 665 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91602
```

Лямбда AST · строки 665–665

```
665 Захват лямбды — [StructPropertyHandle]
665 Вызывает OnTaskEnableToggled(StructPropertyHandle)
```

<a id="sym-748484"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 668 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91702
```

Лямбда AST · строки 668–670

```
667 Захват лямбды — [StructPropertyHandle]
669 Возвращает IsTaskDisabled(StructPropertyHandle) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-748485"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 684 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91802
```

Лямбда AST · строки 684–686

```
683 Захват лямбды — [StructPropertyHandle, StateTreeViewModel]
685 Вызывает OnTaskBreakpointToggled(StructPropertyHandle, StateTreeViewModel, EStateTreeBreakpointType::OnEnter)
```

<a id="sym-748486"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 688 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91902
```

Лямбда AST · строки 688–690

```
687 Захват лямбды — [StateTreeViewModel]
689 Возвращает StateTreeViewModel != nullptr && StateTreeViewModel->CanProcessBreakpoints()
```

<a id="sym-748487"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 692 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91a02
```

Лямбда AST · строки 692–694

```
691 Захват лямбды — [StructPropertyHandle, StateTreeViewModel]
693 Возвращает HasTaskBreakpoint(StructPropertyHandle, StateTreeViewModel, EStateTreeBreakpointType::OnEnter) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-748488"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 707 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91b02
```

Лямбда AST · строки 707–709

```
706 Захват лямбды — [StructPropertyHandle, StateTreeViewModel]
708 Вызывает OnTaskBreakpointToggled(StructPropertyHandle, StateTreeViewModel, EStateTreeBreakpointType::OnExit)
```

<a id="sym-748489"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 711 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91c02
```

Лямбда AST · строки 711–713

```
710 Захват лямбды — [StateTreeViewModel]
712 Возвращает StateTreeViewModel != nullptr && StateTreeViewModel->CanProcessBreakpoints()
```

<a id="sym-748490"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 715 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91d02
```

Лямбда AST · строки 715–717

```
714 Захват лямбды — [StructPropertyHandle, StateTreeViewModel]
716 Возвращает HasTaskBreakpoint(StructPropertyHandle, StateTreeViewModel, EStateTreeBreakpointType::OnExit) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-748491"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91e02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 736 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91e02
```

Лямбда AST · строки 736–738

```
735 Захват лямбды — [StructPropertyHandle]
737 Вызывает OnConditionEvaluationModeChanged(StructPropertyHandle, EStateTreeConditionEvaluationMode::Evaluated)
```

<a id="sym-748492"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91f02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 741 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c91f02
```

Лямбда AST · строки 741–743

```
740 Захват лямбды — [StructPropertyHandle]
742 Возвращает GetConditionEvaluationMode(StructPropertyHandle) == EStateTreeConditionEvaluationMode::Evaluated
```

<a id="sym-748493"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c92002

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 756 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c92002
```

Лямбда AST · строки 756–758

```
755 Захват лямбды — [StructPropertyHandle]
757 Вызывает OnConditionEvaluationModeChanged(StructPropertyHandle, EStateTreeConditionEvaluationMode::ForcedTrue)
```

<a id="sym-748494"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c92102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 761 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c92102
```

Лямбда AST · строки 761–763

```
760 Захват лямбды — [StructPropertyHandle]
762 Возвращает GetConditionEvaluationMode(StructPropertyHandle) == EStateTreeConditionEvaluationMode::ForcedTrue
```

<a id="sym-748495"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c92202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 776 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c92202
```

Лямбда AST · строки 776–778

```
775 Захват лямбды — [StructPropertyHandle]
777 Вызывает OnConditionEvaluationModeChanged(StructPropertyHandle, EStateTreeConditionEvaluationMode::ForcedFalse)
```

<a id="sym-748496"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c92302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 781 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems::__anon7e3b30c92302
```

Лямбда AST · строки 781–783

```
780 Захват лямбды — [StructPropertyHandle]
782 Возвращает GetConditionEvaluationMode(StructPropertyHandle) == EStateTreeConditionEvaluationMode::ForcedFalse
```

<a id="sym-748497"></a>

## UE::StateTreeEditor::DebuggerExtensions::IsEditorNodeEnabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 793 · function

```
bool UE::StateTreeEditor::DebuggerExtensions::IsEditorNodeEnabled(const TSharedPtr<IPropertyHandle> & StructPropertyHandle)
```

AST · строки 793–806

```
795 Объявляет — using namespace EditorNodeUtils;
797 Если (const FStateTreeEditorNode* Node = GetCommonNode(StructPropertyHandle))
799   Если (const FStateTreeTaskBase* TaskBase = Node->GetNode().GetPtr<FStateTreeTaskBase>())
801     Возвращает TaskBase->bTaskEnabled
805 Возвращает true
```

<a id="sym-748498"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 808 · function

```
TSharedRef<SWidget> UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget(const TSharedPtr<IPropertyHandle> & StructPropertyHandle,const TSharedPtr<FStateTreeViewModel> & StateTreeViewModel)
```

AST · строки 808–878

```
810 Объявляет — using namespace EditorNodeUtils;
812 Объявляет — TWeakObjectPtr WeakTreeData = StateTreeViewModel != nullptr ? StateTreeViewModel->GetStateTreeEditorData() : nullptr;
814 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) // Disabled Label + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(6, 2)) .BorderImage_Lambda([StructPropertyHandle] { return GetTransitionEnabledCheckState(StructPropertyHandle) == ECheckBoxState::Unchecked ? FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label") : FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label.Mixed"); }) .Visibility_Lambda([StructPropertyHandle] { return IsTransitionEnabled(StructPropertyHandle) ? EVisibility::Collapsed : EVisibility::Visible; }) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("LabelDisabled", "DISABLED")) .ToolTipText(LOCTEXT("DisabledTransitionTooltip", "This transition has been disabled.")) ] ] // Break on transition Label + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(6, 2)) .BorderImage_Lambda([StructPropertyHandle, WeakTreeData] { return GetTransitionBreakpointCheckState(StructPropertyHandle, WeakTreeData.Get()) == ECheckBoxState::Checked ? FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label") : FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label.Mixed"); }) .Visibility_Lambda([StructPropertyHandle, WeakTreeData] { return GetTransitionBreakpointCheckState(StructPropertyHandle, WeakTreeData.Get()) == ECheckBoxState::Unchecked ? EVisibility::Collapsed : EVisibility::Visible; }) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Param.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("LabelTransitionBreakpoint", "BREAK ON TRANSITION")) .ToolTipText(LOCTEXT("BreakTransitionTooltip", "Break when executing this transition.")) ] ] ]
```

<a id="sym-748499"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget::__anon7e3b30c92402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 832 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget::__anon7e3b30c92402
```

Лямбда AST · строки 832–836

```
831 Захват лямбды — [StructPropertyHandle]
833 Возвращает GetTransitionEnabledCheckState(StructPropertyHandle) == ECheckBoxState::Unchecked ? FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label") : FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label.Mixed")
```

<a id="sym-748500"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget::__anon7e3b30c92502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 838 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget::__anon7e3b30c92502
```

Лямбда AST · строки 838–840

```
837 Захват лямбды — [StructPropertyHandle]
839 Возвращает IsTransitionEnabled(StructPropertyHandle) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-748501"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget::__anon7e3b30c92602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 860 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget::__anon7e3b30c92602
```

Лямбда AST · строки 860–864

```
859 Захват лямбды — [StructPropertyHandle, WeakTreeData]
861 Возвращает GetTransitionBreakpointCheckState(StructPropertyHandle, WeakTreeData.Get()) == ECheckBoxState::Checked ? FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label") : FStateTreeEditorStyle::Get().GetBrush("StateTree.Node.Label.Mixed")
```

<a id="sym-748502"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget::__anon7e3b30c92702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 866 · function

```
UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget::__anon7e3b30c92702
```

Лямбда AST · строки 866–868

```
865 Захват лямбды — [StructPropertyHandle, WeakTreeData]
867 Возвращает GetTransitionBreakpointCheckState(StructPropertyHandle, WeakTreeData.Get()) == ECheckBoxState::Unchecked ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-748503"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 880 · function

```
void UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems(FMenuBuilder & InMenuBuilder,const TSharedPtr<IPropertyHandle> & StructPropertyHandle,const TSharedPtr<FStateTreeViewModel> & StateTreeViewModel)
```

AST · строки 880–926

```
882 Объявляет — using namespace EditorNodeUtils;
884 Объявляет — TWeakObjectPtr WeakTreeData = StateTreeViewModel != nullptr ? StateTreeViewModel->GetStateTreeEditorData() : nullptr;
886 Вызывает InMenuBuilder.BeginSection(FName("Options"), LOCTEXT("TransitionOptions", "Transition Debug Options"))
887 Вызывает InMenuBuilder.AddMenuEntry ( LOCTEXT("ToggleTransitionEnabled", "Transition Enabled"), LOCTEXT("ToggleTransitionEnabled_ToolTip", "Enables or disables selected transition(s). StateTree must be recompiled to take effect."), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([StructPropertyHandle] { OnTransitionEnableToggled(StructPropertyHandle); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([StructPropertyHandle] { return GetTransitionEnabledCheckState(StructPropertyHandle); }) ), NAME_None, EUserInterfaceActionType::Check )
901 Вызывает InMenuBuilder.AddSeparator()
902 Вызывает InMenuBuilder.AddMenuEntry ( LOCTEXT("ToggleTransitionBreakpoint", "Break on transition"), LOCTEXT("ToggleTransitionBreakpoint_ToolTip", "Enables or disables breakpoint when executing the transition(s). (Debugger Window required)"), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([StructPropertyHandle, StateTreeViewModel] { OnTransitionBreakpointToggled(StructPropertyHandle, StateTreeViewModel); }), FCanExecuteAction::CreateLambda([StateTreeViewModel] { return StateTreeViewModel != nullptr && StateTreeViewModel->CanProcessBreakpoints(); }), FGetActionCheckState::CreateLambda([StructPropertyHandle, WeakTreeData] { return GetTransitionBreakpointCheckState(StructPropertyHandle, WeakTreeData.Get()); }) ), NAME_None, EUserInterfaceActionType::Check )
925 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-748504"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems::__anon7e3b30c92802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 894 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems::__anon7e3b30c92802
```

Лямбда AST · строки 894–894

```
894 Захват лямбды — [StructPropertyHandle]
894 Вызывает OnTransitionEnableToggled(StructPropertyHandle)
```

<a id="sym-748505"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems::__anon7e3b30c92902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 896 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems::__anon7e3b30c92902
```

Лямбда AST · строки 896–896

```
896 Захват лямбды — [StructPropertyHandle]
896 Возвращает GetTransitionEnabledCheckState(StructPropertyHandle)
```

<a id="sym-748506"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems::__anon7e3b30c92a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 910 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems::__anon7e3b30c92a02
```

Лямбда AST · строки 910–912

```
909 Захват лямбды — [StructPropertyHandle, StateTreeViewModel]
911 Вызывает OnTransitionBreakpointToggled(StructPropertyHandle, StateTreeViewModel)
```

<a id="sym-748507"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems::__anon7e3b30c92b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 914 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems::__anon7e3b30c92b02
```

Лямбда AST · строки 914–916

```
913 Захват лямбды — [StateTreeViewModel]
915 Возвращает StateTreeViewModel != nullptr && StateTreeViewModel->CanProcessBreakpoints()
```

<a id="sym-748508"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems::__anon7e3b30c92c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 918 · function

```
UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems::__anon7e3b30c92c02
```

Лямбда AST · строки 918–920

```
917 Захват лямбды — [StructPropertyHandle, WeakTreeData]
919 Возвращает GetTransitionBreakpointCheckState(StructPropertyHandle, WeakTreeData.Get())
```

<a id="sym-748509"></a>

## UE::StateTreeEditor::DebuggerExtensions::IsTransitionEnabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.cpp, строка 929 · function

```
bool UE::StateTreeEditor::DebuggerExtensions::IsTransitionEnabled(const TSharedPtr<IPropertyHandle> & StructPropertyHandle)
```

AST · строки 929–932

```
931 Возвращает GetTransitionEnabledCheckState(StructPropertyHandle) == ECheckBoxState::Checked
```

<a id="sym-748510"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateStateWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.h, строка 21 · prototype

```
TSharedRef<SWidget> UE::StateTreeEditor::DebuggerExtensions::CreateStateWidget(TSharedPtr<IPropertyHandle> StateEnabledProperty,const TSharedPtr<FStateTreeViewModel> & InStateTreeViewModel)
```

[Разбор связанной реализации](symbols-0749.md#sym-748461)

<a id="sym-748511"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.h, строка 22 · prototype

```
void UE::StateTreeEditor::DebuggerExtensions::AppendStateMenuItems(FMenuBuilder & InMenuBuilder,TSharedPtr<IPropertyHandle> StateEnabledProperty,const TSharedPtr<FStateTreeViewModel> & InStateTreeViewModel)
```

[Разбор связанной реализации](symbols-0749.md#sym-748465)

<a id="sym-748512"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.h, строка 24 · prototype

```
TSharedRef<SWidget> UE::StateTreeEditor::DebuggerExtensions::CreateEditorNodeWidget(const TSharedPtr<IPropertyHandle> & StructPropertyHandle,const TSharedPtr<FStateTreeViewModel> & InStateTreeViewModel)
```

[Разбор связанной реализации](symbols-0749.md#sym-748474)

<a id="sym-748513"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.h, строка 25 · prototype

```
void UE::StateTreeEditor::DebuggerExtensions::AppendEditorNodeMenuItems(FMenuBuilder & InMenuBuilder,const TSharedPtr<IPropertyHandle> & StructPropertyHandle,const TSharedPtr<FStateTreeViewModel> & InStateTreeViewModel)
```

[Разбор связанной реализации](symbols-0749.md#sym-748482)

<a id="sym-748514"></a>

## UE::StateTreeEditor::DebuggerExtensions::IsEditorNodeEnabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.h, строка 26 · prototype

```
bool UE::StateTreeEditor::DebuggerExtensions::IsEditorNodeEnabled(const TSharedPtr<IPropertyHandle> & StructPropertyHandle)
```

[Разбор связанной реализации](symbols-0749.md#sym-748497)

<a id="sym-748515"></a>

## UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::StateTreeEditor::DebuggerExtensions::CreateTransitionWidget(const TSharedPtr<IPropertyHandle> & StructPropertyHandle,const TSharedPtr<FStateTreeViewModel> & InStateTreeViewModel)
```

[Разбор связанной реализации](symbols-0749.md#sym-748498)

<a id="sym-748516"></a>

## UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.h, строка 29 · prototype

```
void UE::StateTreeEditor::DebuggerExtensions::AppendTransitionMenuItems(FMenuBuilder & InMenuBuilder,const TSharedPtr<IPropertyHandle> & StructPropertyHandle,const TSharedPtr<FStateTreeViewModel> & InStateTreeViewModel)
```

[Разбор связанной реализации](symbols-0749.md#sym-748503)

<a id="sym-748517"></a>

## UE::StateTreeEditor::DebuggerExtensions::IsTransitionEnabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeDebuggerUIExtensions.h, строка 30 · prototype

```
bool UE::StateTreeEditor::DebuggerExtensions::IsTransitionEnabled(const TSharedPtr<IPropertyHandle> & StructPropertyHandle)
```

[Разбор связанной реализации](symbols-0749.md#sym-748509)

<a id="sym-748518"></a>

## UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::Update

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerExtensions.cpp, строка 18 · function

```
void UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

AST · строки 18–49

```
20 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
22 Объявляет — bool bFrameFound;
23 Объявляет — TraceServices::FFrame Frame;
25 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
26 Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
27 Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, RewindDebugger->CurrentTraceTime(), Frame)
31 Если (bFrameFound)
33   Объявляет — auto SetScrubberTimeline = [&]() { if (RewindDebugger->IsPIESimulating()) { return; } const double CurrentScrubTime = RewindDebugger->GetScrubTime(); if (LastScrubTime != CurrentScrubTime) { StateTree::Delegates::OnTracingTimelineScrubbed.Broadcast(CurrentScrubTime); LastScrubTime = CurrentScrubTime; } };
47   Вызывает SetScrubberTimeline()
```

<a id="sym-748519"></a>

## UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::Update::__anon2620bfd40102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerExtensions.cpp, строка 34 · function

```
UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::Update::__anon2620bfd40102()
```

Лямбда AST · строки 34–46

```
33 Захват лямбды — [&]
35 Если (RewindDebugger->IsPIESimulating())
37   Завершает вызов без значения
40 Объявляет — const double CurrentScrubTime = RewindDebugger->GetScrubTime();
41 Если (LastScrubTime != CurrentScrubTime)
43   Вызывает StateTree::Delegates::OnTracingTimelineScrubbed.Broadcast(CurrentScrubTime)
44   Записывает в LastScrubTime значение CurrentScrubTime
```

<a id="sym-748520"></a>

## UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::AnalysisSessionOpened

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerExtensions.cpp, строка 51 · function

```
void UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::AnalysisSessionOpened(IRewindDebugger * RewindDebugger)
```

Передаёт управление StateTree::Delegates::OnTraceAnalysisStateChanged.Broadcast с аргументами EStateTreeTraceAnalysisStatus::Started. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает StateTree::Delegates::OnTraceAnalysisStateChanged.Broadcast(EStateTreeTraceAnalysisStatus::Started)
```

<a id="sym-748521"></a>

## UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::AnalysisSessionClosed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerExtensions.cpp, строка 56 · function

```
void UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::AnalysisSessionClosed(IRewindDebugger * RewindDebugger)
```

Передаёт управление StateTree::Delegates::OnTraceAnalysisStateChanged.Broadcast с аргументами EStateTreeTraceAnalysisStatus::Stopped. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает StateTree::Delegates::OnTraceAnalysisStateChanged.Broadcast(EStateTreeTraceAnalysisStatus::Stopped)
```

<a id="sym-748522"></a>

## UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::Clear

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerExtensions.cpp, строка 61 · function

```
void UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::Clear(IRewindDebugger * RewindDebugger)
```

Передаёт управление StateTree::Delegates::OnTraceAnalysisStateChanged.Broadcast с аргументами EStateTreeTraceAnalysisStatus::Cleared. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает StateTree::Delegates::OnTraceAnalysisStateChanged.Broadcast(EStateTreeTraceAnalysisStatus::Cleared)
```

<a id="sym-748523"></a>

## UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::Update

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerExtensions.h, строка 14 · prototype

```
void UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0749.md#sym-748518)

<a id="sym-748524"></a>

## UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::AnalysisSessionOpened

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerExtensions.h, строка 15 · prototype

```
void UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::AnalysisSessionOpened(IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0749.md#sym-748520)

<a id="sym-748525"></a>

## UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::AnalysisSessionClosed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerExtensions.h, строка 16 · prototype

```
void UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::AnalysisSessionClosed(IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0749.md#sym-748521)

<a id="sym-748526"></a>

## UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::Clear

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerExtensions.h, строка 17 · prototype

```
void UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension::Clear(IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0749.md#sym-748522)

<a id="sym-748527"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrackCreator::GetTrackTypesInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 25 · function

```
void UE::StateTreeDebugger::FRewindDebuggerTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 25–28

```
27 Вызывает Types.Add({StateTreeInstancesName, LOCTEXT("StateTree", "StateTreeInstance")})
```

<a id="sym-748528"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrackCreator::CreateTrackInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 30 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::StateTreeDebugger::FRewindDebuggerTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 30–33

```
32 Возвращает MakeShared<FRewindDebuggerTrack>(InObjectId)
```

<a id="sym-748529"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrackCreator::HasDebugInfoInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 35 · function

```
bool UE::StateTreeDebugger::FRewindDebuggerTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 35–52

```
37 Если (const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance())
39   Если (const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession())
41     Если (const IStateTreeTraceProvider* StateTreeTraceProvider = Session->ReadProvider<IStateTreeTraceProvider>(FStateTreeTraceProvider::ProviderName))
43       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*StateTreeTraceProvider);
44       Если (StateTreeTraceProvider->GetInstanceDescriptor(FStateTreeInstanceDebugId(InObjectId.GetMainId())).IsValid())
46         Возвращает true
51 Возвращает false
```

<a id="sym-748530"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrackCreator::IsCreatingPrimaryChildTrackInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 54 · function

```
bool UE::StateTreeDebugger::FRewindDebuggerTrackCreator::IsCreatingPrimaryChildTrackInternal() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-748531"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrackCreator::GetTargetTypeNameInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 59 · function

```
FName UE::StateTreeDebugger::FRewindDebuggerTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 59–62

```
61 Возвращает FStateTreeInstanceData::StaticStruct()->GetFName()
```

<a id="sym-748532"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::FRewindDebuggerTrack

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 67 · function

```
UE::StateTreeDebugger::FRewindDebuggerTrack::FRewindDebuggerTrack(const RewindDebugger::FObjectId & InObjectId)
```

AST · строки 67–101

```
68 Инициализирует — : EventCollection(FStateTreeInstanceDebugId(InObjectId.GetMainId())) , InstanceTrackHelper(new FInstanceTrackHelper(EventCollection.InstanceId, IRewindDebugger::Instance()->GetCurrentViewRange())) , Icon(FSlateIconFinder::FindIconForClass(UStateTree::StaticClass())) , ObjectId(InObjectId)
73 Если (const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance())
75   Если (const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession())
77     Если (const IStateTreeTraceProvider* StateTreeTraceProvider = Session->ReadProvider<IStateTreeTraceProvider>(FStateTreeTraceProvider::ProviderName))
79       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*StateTreeTraceProvider);
80       Записывает в Descriptor значение StateTreeTraceProvider->GetInstanceDescriptor(EventCollection.InstanceId)
85 Если (!ensureMsgf(Descriptor.IsValid(), TEXT("Track should not be created unless the instance is available in the StateTreeTraceProvider")))
87   Завершает вызов без значения
90 Вызывает SAssignNew(CompactTreeView, UE::StateTree::Editor::SCompactTreeDebuggerView, Descriptor->StateTree.Get()) .ActiveStates_Lambda([WeakTrackHelper = InstanceTrackHelper->AsWeak()] { if (const TSharedPtr<FInstanceTrackHelper> TrackHelper = WeakTrackHelper.Pin()) { return TrackHelper->GetActiveStates(); } return FStateTreeTraceActiveStates{}; })
100 Вызывает SAssignNew(EventsView, UE::StateTreeDebugger::SFrameEventsView, Descriptor->StateTree.Get())
```

<a id="sym-748533"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::FRewindDebuggerTrack::__anon083b5f990102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 92 · function

```
UE::StateTreeDebugger::FRewindDebuggerTrack::FRewindDebuggerTrack::__anon083b5f990102
```

Лямбда AST · строки 92–98

```
91 Захват лямбды — [WeakTrackHelper = InstanceTrackHelper->AsWeak()]
93 Если (const TSharedPtr<FInstanceTrackHelper> TrackHelper = WeakTrackHelper.Pin())
95   Возвращает TrackHelper->GetActiveStates()
97 Возвращает FStateTreeTraceActiveStates{}
```

<a id="sym-748534"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetDisplayNameInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 103 · function

```
FText UE::StateTreeDebugger::FRewindDebuggerTrack::GetDisplayNameInternal() const
```

AST · строки 103–117

```
105 Если (Descriptor.IsValid())
107   Если (UStateTreeEditorSettings::Get().DebuggerTrackNameVerbosity == EStateTreeDebuggerTrackNameVerbosity::Verbose)
109     Возвращает FText::FromString(FString::Printf(TEXT("%s StateTree (%s)") , *Descriptor->Name , *GetNameSafe(Descriptor->StateTree.Get())))
113   Возвращает FText::FromString(GetNameSafe(Descriptor->StateTree.Get()))
116 Возвращает LOCTEXT("StateTreeRewindDebuggerTrackName", "StateTreeInstance")
```

<a id="sym-748535"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetIconInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 119 · function

```
FSlateIcon UE::StateTreeDebugger::FRewindDebuggerTrack::GetIconInternal()
```

AST · строки 119–122

```
121 Возвращает Icon
```

<a id="sym-748536"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetNameInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 124 · function

```
FName UE::StateTreeDebugger::FRewindDebuggerTrack::GetNameInternal() const
```

AST · строки 124–132

```
126 Если (Descriptor.IsValid())
128   Возвращает *Descriptor->Name
131 Возвращает "StateTreeDebuggerTrack"
```

<a id="sym-748537"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetObjectIdInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 134 · function

```
uint64 UE::StateTreeDebugger::FRewindDebuggerTrack::GetObjectIdInternal() const
```

Возвращает результат ObjectId.GetMainId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает ObjectId.GetMainId()
```

<a id="sym-748538"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetOrCreateEventCollection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 139 · function

```
FInstanceEventCollection * UE::StateTreeDebugger::FRewindDebuggerTrack::GetOrCreateEventCollection(const FStateTreeInstanceDebugId InstanceId)
```

AST · строки 139–148

```
141 Вызывает ensureMsgf(EventCollection.IsValid(), TEXT("Event collection is expected to be initialized"))
142 Если (EventCollection.InstanceId == InstanceId)
144   Возвращает &EventCollection
147 Возвращает nullptr
```

<a id="sym-748539"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::UpdateInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 150 · function

```
bool UE::StateTreeDebugger::FRewindDebuggerTrack::UpdateInternal()
```

AST · строки 150–205

```
152 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStateTreeRewindDebuggerTrack::UpdateInternal)
154 Объявляет — constexpr bool bChildrenChanged = false;
155 Если (!Descriptor.IsValid())
157   Возвращает bChildrenChanged
160 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
161 Если (const TraceServices::IAnalysisSession* Session = RewindDebugger ? RewindDebugger->GetAnalysisSession() : nullptr)
163   Объявляет — const UStateTree* StateTree = Descriptor->StateTree.Get();
165   Вызывает ReadTrace(*Session , RewindDebugger->CurrentTraceTime() , /*ITraceReader*/this , FTraceFilter(InstanceTrackHelper.Get().GetInstanceId()) , LastTraceReadTime)
171   Если (!FMath::IsNearlyEqual(LastUpdateScrubTime, RewindDebugger->GetScrubTime()))
173     Объявляет — const double InstanceLastActiveTime = Descriptor->IsInstanceActive() ? RewindDebugger->GetRecordingDuration() : Descriptor->Lifetime.GetUpperBoundValue();
174     Объявляет — const double ScrubTime = RewindDebugger->GetScrubTime();
175     Записывает в LastUpdateScrubTime значение ScrubTime
177     Объявляет — FStateTreeTraceActiveStates ActiveStates;
178     Объявляет — const bool bTimelineDataChanged = InstanceTrackHelper.Get().RebuildEventData(StateTree , EventCollection , InstanceLastActiveTime , ScrubTime , &ActiveStates);
184     Объявляет — const bool bActivateStatesChanged = ActiveStates != InstanceTrackHelper.Get().GetActiveStates();
185     Если (bActivateStatesChanged)
187       Вызывает InstanceTrackHelper.Get().SetActiveStates(ActiveStates)
191     Объявляет — FScrubState ScrubState(&EventCollection);
192     Вызывает ScrubState.SetScrubTime(ScrubTime, /*ForceRefresh*/true)
193     Вызывает EventsView->RequestRefresh(ScrubState)
196     Если (bTimelineDataChanged || bActivateStatesChanged)
199       Вызывает CompactTreeView->Refresh()
204 Возвращает bChildrenChanged
```

<a id="sym-748540"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetTimelineViewInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 207 · function

```
TSharedPtr<SWidget> UE::StateTreeDebugger::FRewindDebuggerTrack::GetTimelineViewInternal()
```

AST · строки 207–210

```
209 Возвращает InstanceTrackHelper.Get().CreateTimelineView()
```

<a id="sym-748541"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetDetailsViewInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 212 · function

```
TSharedPtr<SWidget> UE::StateTreeDebugger::FRewindDebuggerTrack::GetDetailsViewInternal()
```

AST · строки 212–231

```
214 Если (!Descriptor.IsValid())
216   Возвращает SNullWidget::NullWidget
219 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ CompactTreeView.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ EventsView.ToSharedRef() ]
```

<a id="sym-748542"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::HandleDoubleClickInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 233 · function

```
bool UE::StateTreeDebugger::FRewindDebuggerTrack::HandleDoubleClickInternal()
```

AST · строки 233–245

```
235 Если (Descriptor.IsValid())
237   Если (const UStateTree* StateTreeAsset = Descriptor->StateTree.Get())
239     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(StateTreeAsset->GetPathName())
240     Возвращает true
244 Возвращает false
```

<a id="sym-748543"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetStepCommandTooltipInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 247 · function

```
FText UE::StateTreeDebugger::FRewindDebuggerTrack::GetStepCommandTooltipInternal(const RewindDebugger::EStepMode StepMode) const
```

AST · строки 247–258

```
249 Выбор ветви — switch (StepMode)
251   Ветка RewindDebugger::EStepMode::Forward
252     Возвращает LOCTEXT("StepForwardTooltip", "Step to next event in StateTree track")
253   Ветка RewindDebugger::EStepMode::Backward
254     Возвращает LOCTEXT("StepBackwardTooltip", "Step to previous event in StateTree track")
257 Возвращает {}
```

<a id="sym-748544"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetStepFrameTimeInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.cpp, строка 260 · function

```
TOptional<double> UE::StateTreeDebugger::FRewindDebuggerTrack::GetStepFrameTimeInternal(const RewindDebugger::EStepMode StepMode,const FScrubTimeInformation & ScrubTimeInformation) const
```

AST · строки 260–295

```
262 Объявляет — FScrubState ScrubState(&EventCollection);
263 Объявляет — const double CurrentScrubTime = ScrubTimeInformation.ElapsedTime;
264 Вызывает ScrubState.SetScrubTime(CurrentScrubTime, /*ForceRefresh*/true)
265 Если (ScrubState.IsInBounds())
267   Объявляет — const FFrameSpan& Span = EventCollection.FrameSpans[ScrubState.GetFrameSpanIndex()];
269   Если (StepMode == RewindDebugger::EStepMode::Backward && CurrentScrubTime > Span.GetWorldTimeStart())
272     Возвращает Span.GetWorldTimeStart()
275   Если (StepMode == RewindDebugger::EStepMode::Forward && CurrentScrubTime < Span.GetWorldTimeEnd())
278     Возвращает Span.GetWorldTimeEnd()
282 Если (StepMode == RewindDebugger::EStepMode::Backward && ScrubState.HasPreviousFrame())
285   Возвращает ScrubState.GotoPreviousFrame()
288 Если (StepMode == RewindDebugger::EStepMode::Forward && ScrubState.HasNextFrame())
291   Возвращает ScrubState.GotoNextFrame()
294 Возвращает {}
```

<a id="sym-748545"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrackCreator::GetTargetTypeNameInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 26 · prototype

```
FName UE::StateTreeDebugger::FRewindDebuggerTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748531)

<a id="sym-748546"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrackCreator::GetNameInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 27 · function

```
FName UE::StateTreeDebugger::FRewindDebuggerTrackCreator::GetNameInternal() const
```

AST · строки 27–30

```
29 Возвращает "StateTreeInstanceTrack"
```

<a id="sym-748547"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrackCreator::GetTrackTypesInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 31 · prototype

```
void UE::StateTreeDebugger::FRewindDebuggerTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748527)

<a id="sym-748548"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrackCreator::CreateTrackInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 32 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::StateTreeDebugger::FRewindDebuggerTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748528)

<a id="sym-748549"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrackCreator::HasDebugInfoInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 33 · prototype

```
bool UE::StateTreeDebugger::FRewindDebuggerTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748529)

<a id="sym-748550"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrackCreator::IsCreatingPrimaryChildTrackInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 34 · prototype

```
bool UE::StateTreeDebugger::FRewindDebuggerTrackCreator::IsCreatingPrimaryChildTrackInternal() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748530)

<a id="sym-748551"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::FRewindDebuggerTrack

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 43 · prototype

```
UE::StateTreeDebugger::FRewindDebuggerTrack::FRewindDebuggerTrack(const RewindDebugger::FObjectId & InObjectId)
```

[Разбор связанной реализации](symbols-0749.md#sym-748532)

<a id="sym-748552"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetOrCreateEventCollection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 47 · prototype

```
FInstanceEventCollection * UE::StateTreeDebugger::FRewindDebuggerTrack::GetOrCreateEventCollection(FStateTreeInstanceDebugId InstanceId)
```

[Разбор связанной реализации](symbols-0749.md#sym-748538)

Комментарий исходника

```
~ Begin UE::StateTreeDebugger::ITraceReader interface
```

<a id="sym-748553"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::UpdateInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 51 · prototype

```
bool UE::StateTreeDebugger::FRewindDebuggerTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0749.md#sym-748539)

Комментарий исходника

```
~ Begin RewindDebugger::FRewindDebuggerTrack interface
```

<a id="sym-748554"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetTimelineViewInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 52 · prototype

```
TSharedPtr<SWidget> UE::StateTreeDebugger::FRewindDebuggerTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0749.md#sym-748540)

<a id="sym-748555"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetDetailsViewInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 53 · prototype

```
TSharedPtr<SWidget> UE::StateTreeDebugger::FRewindDebuggerTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0749.md#sym-748541)

<a id="sym-748556"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetDisplayNameInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 54 · prototype

```
FText UE::StateTreeDebugger::FRewindDebuggerTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748534)

<a id="sym-748557"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetIconInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 55 · prototype

```
FSlateIcon UE::StateTreeDebugger::FRewindDebuggerTrack::GetIconInternal()
```

[Разбор связанной реализации](symbols-0749.md#sym-748535)

<a id="sym-748558"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetNameInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 56 · prototype

```
FName UE::StateTreeDebugger::FRewindDebuggerTrack::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748536)

<a id="sym-748559"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetObjectIdInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 57 · prototype

```
uint64 UE::StateTreeDebugger::FRewindDebuggerTrack::GetObjectIdInternal() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748537)

<a id="sym-748560"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::HandleDoubleClickInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 58 · prototype

```
bool UE::StateTreeDebugger::FRewindDebuggerTrack::HandleDoubleClickInternal()
```

[Разбор связанной реализации](symbols-0749.md#sym-748542)

<a id="sym-748561"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetStepCommandTooltipInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 59 · prototype

```
FText UE::StateTreeDebugger::FRewindDebuggerTrack::GetStepCommandTooltipInternal(RewindDebugger::EStepMode) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748543)

<a id="sym-748562"></a>

## UE::StateTreeDebugger::FRewindDebuggerTrack::GetStepFrameTimeInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/Debugger/StateTreeRewindDebuggerTrack.h, строка 60 · prototype

```
TOptional<double> UE::StateTreeDebugger::FRewindDebuggerTrack::GetStepFrameTimeInternal(RewindDebugger::EStepMode,const FScrubTimeInformation &) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748544)

<a id="sym-748563"></a>

## UE::StateTreeEditor::Private::IsPropertyIndexable

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 46 · function

```
bool UE::StateTreeEditor::Private::IsPropertyIndexable(const TPropertyValueIterator<FProperty> & It,const FProperty * Property)
```

AST · строки 46–67

```
49 Если (Property->HasAnyPropertyFlags(CPF_Transient))
51   Возвращает false
54 Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property))
56   Если (const UObject* Object = ObjectProperty->GetObjectPropertyValue(It.Value()))
58     Если (Object->HasAnyFlags(RF_Transient))
61       Возвращает false
66 Возвращает true
```

<a id="sym-748564"></a>

## UE::StateTreeEditor::Private::IterateProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 69 · function

```
void UE::StateTreeEditor::Private::IterateProperties(TArray<FFoundItemStack> & Stack,const UStruct * InStruct,const void * InStructValue,TFunctionRef<void (const TPropertyValueIterator<FProperty> &,const FString &)> Callback)
```

AST · строки 69–152

```
71 Вызывает Stack.Add(FFoundItemStack{ .Struct = InStruct, .Data = InStructValue })
73 Объявляет — FString ValueExported;
74 Цикл — for (TPropertyValueIterator<FProperty> It(InStruct, InStructValue, EPropertyValueIteratorFlags::FullRecursion, EFieldIteratorFlags::ExcludeDeprecated); It; ++It)
76   Вызывает ValueExported.Reset()
78   Объявляет — const FProperty* Property = It.Key();
81   Если (!IsPropertyIndexable(It, Property))
83     Вызывает It.SkipRecursiveProperty()
84     Переходит к следующей итерации — continue;
87   Объявляет — constexpr EClassCastFlags ContainerCastFlags = CASTCLASS_FArrayProperty | CASTCLASS_FMapProperty | CASTCLASS_FSetProperty | CASTCLASS_FOptionalProperty;
88   Если ((Property->GetClass()->GetCastFlags() & ContainerCastFlags) != 0)
91     Переходит к следующей итерации — continue;
94   Объявляет — bool bExport = true;
95   Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
97     Записывает в bExport значение false
98     Если (const UObject* Object = ObjectProperty->GetObjectPropertyValue(It.Value()))
100       Вызывает Object->GetName(ValueExported)
101       Если (Property->HasAllPropertyFlags(CPF_ExportObject) && Object->GetClass()->HasAllClassFlags(CLASS_EditInlineNew))
104         Вызывает IterateProperties(Stack, Object->GetClass(), Object, Callback)
106       Иначе
106         Если (Property->HasAllPropertyFlags(CPF_InstancedReference))
109           Вызывает IterateProperties(Stack, Object->GetClass(), Object, Callback)
113   Иначе
113     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
116       Вызывает IterateProperties(Stack, StructProperty->Struct, It.Value(), Callback)
118       Вызывает It.SkipRecursiveProperty()
119       Переходит к следующей итерации — continue;
121     Иначе
121       Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
123         Если (const UEnum* Enum = ByteProperty->Enum)
125           Записывает в bExport значение false
126           Объявляет — const int64 Value = ByteProperty->GetSignedIntPropertyValue(It.Value());
127           Записывает в ValueExported значение Enum->GetDisplayNameTextByValue(Value).ToString()
130       Иначе
130         Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
132           Записывает в bExport значение false
133           Объявляет — const int64 Value = EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(It.Value());
134           Записывает в ValueExported значение EnumProperty->GetEnum()->GetDisplayNameTextByValue(Value).ToString()
137   Если (bExport)
139     Объявляет — const void* PropertyValue = It.Value();
140     Объявляет — constexpr void* DefaultValut = nullptr;
141     Объявляет — constexpr UObject* Parent = nullptr;
142     Вызывает Property->ExportTextItem_Direct(ValueExported, PropertyValue, DefaultValut, Parent, (int32)PPF_DebugDump)
145   Если (!ValueExported.IsEmpty())
147     Вызывает Callback(It, ValueExported)
151 Вызывает Stack.Pop()
```

<a id="sym-748565"></a>

## UE::StateTreeEditor::SFindInAsset::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 155 · function

```
void UE::StateTreeEditor::SFindInAsset::Construct(const FArguments & InArgs,TSharedPtr<IStateTreeEditorHost> InEditorHost)
```

AST · строки 155–229

```
157 Записывает в EditorHost значение InEditorHost
159 Вызывает RegisterCommands()
161 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 5.f, 8.f, 5.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(SearchTextField, SSearchBox) .HintText(LOCTEXT("SearchHint", "Enter a task name or a property value to find references...")) .OnTextCommitted(this, &SFindInAsset::HandleSearchTextCommitted) .Visibility(InArgs._bShowSearchBar ? EVisibility::Visible : EVisibility::Collapsed) .DelayChangeNotificationsWhileTyping(false) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(8.f, 8.f, 4.f, 0.f)) [ SAssignNew(TreeView, STreeViewType) .TreeItemsSource(&ItemsFound) .OnGenerateRow(this, &SFindInAsset::HandleTreeGenerateRow) .OnGetChildren(this, &SFindInAsset::HandleGetTreeChildren) .OnMouseButtonDoubleClick(this, &SFindInAsset::HandleTreeSelectionDoubleClicked) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SFindInAsset::HandleTreeContextMenuOpening) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin( 16.f, 8.f ) ) [ SNew(SHorizontalBox) // Text +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font( FAppStyle::Get().GetFontStyle("Text.Large") ) .Text( LOCTEXT("SearchResults", "Searching...") ) .Visibility(this, &SFindInAsset::HandleGetSearchingWidgetVisiblity) ] // Throbber +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(12.f, 8.f, 16.f, 8.f)) .VAlign(VAlign_Center) [ SNew(SThrobber) .Visibility(this, &SFindInAsset::HandleGetSearchingWidgetVisiblity) ] ] ] ]
```

<a id="sym-748566"></a>

## UE::StateTreeEditor::SFindInAsset::RegisterCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 231 · function

```
void UE::StateTreeEditor::SFindInAsset::RegisterCommands()
```

AST · строки 231–240

```
233 Записывает в CommandList значение MakeShareable(new FUICommandList())
235 Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SFindInAsset::HandleCopyAction))
238 Вызывает CommandList->MapAction(FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP(this, &SFindInAsset::HandleSelectAllAction))
```

<a id="sym-748567"></a>

## UE::StateTreeEditor::SFindInAsset::HandleSelectAllAction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 242 · function

```
void UE::StateTreeEditor::SFindInAsset::HandleSelectAllAction()
```

AST · строки 242–248

```
244 Перебор — for (const TSharedPtr<FFindResult>& Item : ItemsFound)
246   Вызывает RecursiveSelectAllAction(Item)
```

<a id="sym-748568"></a>

## UE::StateTreeEditor::SFindInAsset::RecursiveSelectAllAction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 250 · function

```
void UE::StateTreeEditor::SFindInAsset::RecursiveSelectAllAction(const TSharedPtr<FFindResult> & Item)
```

AST · строки 250–259

```
253 Вызывает TreeView->SetItemSelection(Item, true)
255 Перебор — for (const TSharedPtr<FFindResult>& Child : Item->Children)
257   Вызывает RecursiveSelectAllAction(Child)
```

<a id="sym-748569"></a>

## UE::StateTreeEditor::SFindInAsset::HandleCopyAction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 261 · function

```
void UE::StateTreeEditor::SFindInAsset::HandleCopyAction()
```

AST · строки 261–303

```
263 Объявляет — TArray<TSharedPtr<FFindResult>> SelectedItems = TreeView->GetSelectedItems();
265 Объявляет — TStringBuilder<256> CopyText;
266 Перебор — for (const TSharedPtr<FFindResult>& SelectedItem : SelectedItems)
269   Цикл — for (auto ParentItem = SelectedItem->Parent; ParentItem.IsValid(); ParentItem = ParentItem.Pin()->Parent)
271     Операция — CopyText << TEXT("\t")
275   Выбор ветви — switch (SelectedItem->Type)
277     Ветка FFindResult::EResultType::StateTree
278       Если (const UStateTree* StateTree = SelectedItem->StateTree.Get())
280         Вызывает StateTree->GetPathName(nullptr, CopyText)
282       Выходит из ближайшего цикла или switch — break;
283     Ветка FFindResult::EResultType::State
284     Ветка FFindResult::EResultType::Node
285       Операция — CopyText << SelectedItem->Name
286       Выходит из ближайшего цикла или switch — break;
287     Ветка FFindResult::EResultType::Value
288       Операция — CopyText << SelectedItem->PropertyName.ToString()
289       Операция — CopyText << TEXT(" = ")
290       Операция — CopyText << SelectedItem->Value
291       Выходит из ближайшего цикла или switch — break;
292     Ветка default
293       Вызывает check(false)
294       Выходит из ближайшего цикла или switch — break;
298   Операция — CopyText << LINE_TERMINATOR
302 Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyText)
```

<a id="sym-748570"></a>

## UE::StateTreeEditor::SFindInAsset::MakeQueryDelayed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 305 · function

```
void UE::StateTreeEditor::SFindInAsset::MakeQueryDelayed()
```

AST · строки 305–432

```
307 Если (bSearching)
309   Если (UStateTree* StateTreePtr = Cast<UStateTree>(StateTreesToProcess.Pop().ResolveObjectPtr()))
311     Вызывает ProcessedStateTrees.Add(StateTreePtr)
313     Объявляет — TArray<Private::FFoundItemStack> StackItems;
314     Объявляет — auto ProcessProperty = [Self = this, &StackItems, StateTreePtr](const TPropertyValueIterator<FProperty>& Iterator, const FString& Value) { const FProperty* Property = Iterator.Key(); bool bMatches = Value.Contains(*Self->SearchString); if (!bMatches) { const FString& PropertyName = Property->GetDisplayNameText().ToString(); bMatches = PropertyName.Contains(*Self->SearchString); } if (bMatches) { // Find the State/Node item. If the item doesn't exist, then create it (with the parents). // Add a Value to the State/Node item TSharedPtr<FFindResult> NewResult = MakeShared<FFindResult>(); NewResult->Name = Property->GetFName(); NewResult->PropertyName = Property->GetDisplayNameText(); NewResult->Value = Value; NewResult->Type = FFindResult::EResultType::Value; // Find the root TSharedPtr<FFindResult>* CurrentParentNode = Self->ItemsFound.FindByPredicate([StateTreePtr](const TSharedPtr<FFindResult>& Item) { check(Item->Type == FFindResult::EResultType::StateTree); return Item->StateTree == StateTreePtr; }); if (!CurrentParentNode) { CurrentParentNode = &(Self->ItemsFound.Add_GetRef(MakeShared<FFindResult>())); (*CurrentParentNode)->Type = FFindResult::EResultType::StateTree; (*CurrentParentNode)->Name = StateTreePtr->GetFName(); (*CurrentParentNode)->StateTree = StateTreePtr; } // Start the index at one to skip the EditorData object for (int32 Index = 1; Index < StackItems.Num(); ++Index) { auto CreateNode = [&CurrentParentNode, StateTreePtr](FGuid ID, FName Name, const FSlateBrush* Brush, FSlateColor Color, FFindResult::EResultType ResultType) { // Find the owner TSharedPtr<FFindResult>* NewParentParentNode = (*CurrentParentNode)->Children.FindByPredicate([ID](const TSharedPtr<FFindResult>& Item) { return Item->ID == ID; }); if (!NewParentParentNode) { NewParentParentNode = &(*CurrentParentNode)->Children.Add_GetRef(MakeShared<FFindResult>()); (*NewParentParentNode)->Parent = *CurrentParentNode; (*NewParentParentNode)->Name = Name; (*NewParentParentNode)->ID = ID; (*NewParentParentNode)->IconBrush = Brush; (*NewParentParentNode)->IconColor = Color; (*NewParentParentNode)->Type = ResultType; } CurrentParentNode = NewParentParentNode; }; if (StackItems[Index].Struct == FStateTreeEditorNode::StaticStruct()) { const FStateTreeEditorNode* EditorNode = reinterpret_cast<const FStateTreeEditorNode*>(StackItems[Index].Data); check(EditorNode); const FSlateBrush* Brush = nullptr; FSlateColor BrushColor = FSlateColor::UseForeground(); if (const FStateTreeNodeBase* BaseNode = EditorNode->GetNode().GetPtr<const FStateTreeNodeBase>()) { Brush = UE::StateTreeEditor::EditorNodeUtils::ParseIcon(BaseNode->GetIconName()).GetIcon(); BrushColor = FLinearColor(BaseNode->GetIconColor()); } CreateNode(EditorNode->ID, EditorNode->GetName(), Brush, BrushColor, FFindResult::EResultType::Node); } else if (StackItems[Index].Struct == UStateTreeState::StaticClass()) { const UStateTreeState* State = reinterpret_cast<const UStateTreeState*>(StackItems[Index].Data); check(State); const FSlateBrush* Brush = FStateTreeEditorStyle::GetBrushForSelectionBehaviorType(State->SelectionBehavior, !State->Children.IsEmpty(), State->Type); const FSlateColor BrushColor = FSlateColor::UseForeground(); CreateNode(State->ID, State->Name, Brush, BrushColor, FFindResult::EResultType::State); } } NewResult->Parent = *CurrentParentNode; (*CurrentParentNode)->Children.Add(NewResult); } // Add linked StateTree if (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property)) { if (const UStateTreeState* State = Cast<const UStateTreeState>(ObjectProperty->GetObjectPropertyValue(Iterator.Value()))) { if (State->Type == EStateTreeStateType::LinkedAsset && State->LinkedAsset) { if (!Self->ProcessedStateTrees.Contains(State->LinkedAsset)) { Self->StateTreesToProcess.Add(State->LinkedAsset); } } } } };
415     Вызывает Private::IterateProperties(StackItems, StateTreePtr->EditorData->GetClass(), StateTreePtr->EditorData, ProcessProperty)
419 Если (StateTreesToProcess.IsEmpty())
421   Записывает в bSearching значение false
422   Вызывает TreeView->RequestTreeRefresh()
423   Перебор — for (const TSharedPtr<FFindResult>& Entry : ItemsFound)
425     Вызывает ExpandAll(Entry)
428 Иначе
430   Вызывает TriggerQueryDelayed()
```

<a id="sym-748571"></a>

## UE::StateTreeEditor::SFindInAsset::MakeQueryDelayed::__anon39bb6e370102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 315 · function

```
UE::StateTreeEditor::SFindInAsset::MakeQueryDelayed::__anon39bb6e370102(const TPropertyValueIterator<FProperty>& Iterator, const FString& Value)
```

Лямбда AST · строки 315–413

```
314 Захват лямбды — [Self = this, &StackItems, StateTreePtr]
316 Объявляет — const FProperty* Property = Iterator.Key();
317 Объявляет — bool bMatches = Value.Contains(*Self->SearchString);
319 Если (!bMatches)
321   Объявляет — const FString& PropertyName = Property->GetDisplayNameText().ToString();
322   Записывает в bMatches значение PropertyName.Contains(*Self->SearchString)
325 Если (bMatches)
329   Объявляет — TSharedPtr<FFindResult> NewResult = MakeShared<FFindResult>();
330   Записывает в NewResult->Name значение Property->GetFName()
331   Записывает в NewResult->PropertyName значение Property->GetDisplayNameText()
332   Записывает в NewResult->Value значение Value
333   Записывает в NewResult->Type значение FFindResult::EResultType::Value
336   Объявляет — TSharedPtr<FFindResult>* CurrentParentNode = Self->ItemsFound.FindByPredicate([StateTreePtr](const TSharedPtr<FFindResult>& Item) { check(Item->Type == FFindResult::EResultType::StateTree); return Item->StateTree == StateTreePtr; });
341   Если (!CurrentParentNode)
343     Записывает в CurrentParentNode значение &(Self->ItemsFound.Add_GetRef(MakeShared<FFindResult>()))
344     Записывает в (*CurrentParentNode)->Type значение FFindResult::EResultType::StateTree
345     Записывает в (*CurrentParentNode)->Name значение StateTreePtr->GetFName()
346     Записывает в (*CurrentParentNode)->StateTree значение StateTreePtr
350   Цикл — for (int32 Index = 1; Index < StackItems.Num(); ++Index)
352     Объявляет — auto CreateNode = [&CurrentParentNode, StateTreePtr](FGuid ID, FName Name, const FSlateBrush* Brush, FSlateColor Color, FFindResult::EResultType ResultType) { // Find the owner TSharedPtr<FFindResult>* NewParentParentNode = (*CurrentParentNode)->Children.FindByPredicate([ID](const TSharedPtr<FFindResult>& Item) { return Item->ID == ID; }); if (!NewParentParentNode) { NewParentParentNode = &(*CurrentParentNode)->Children.Add_GetRef(MakeShared<FFindResult>()); (*NewParentParentNode)->Parent = *CurrentParentNode; (*NewParentParentNode)->Name = Name; (*NewParentParentNode)->ID = ID; (*NewParentParentNode)->IconBrush = Brush; (*NewParentParentNode)->IconColor = Color; (*NewParentParentNode)->Type = ResultType; } CurrentParentNode = NewParentParentNode; };
372     Если (StackItems[Index].Struct == FStateTreeEditorNode::StaticStruct())
374       Объявляет — const FStateTreeEditorNode* EditorNode = reinterpret_cast<const FStateTreeEditorNode*>(StackItems[Index].Data);
375       Вызывает check(EditorNode)
376       Объявляет — const FSlateBrush* Brush = nullptr;
377       Объявляет — FSlateColor BrushColor = FSlateColor::UseForeground();
378       Если (const FStateTreeNodeBase* BaseNode = EditorNode->GetNode().GetPtr<const FStateTreeNodeBase>())
380         Записывает в Brush значение UE::StateTreeEditor::EditorNodeUtils::ParseIcon(BaseNode->GetIconName()).GetIcon()
381         Записывает в BrushColor значение FLinearColor(BaseNode->GetIconColor())
383       Вызывает CreateNode(EditorNode->ID, EditorNode->GetName(), Brush, BrushColor, FFindResult::EResultType::Node)
385     Иначе
385       Если (StackItems[Index].Struct == UStateTreeState::StaticClass())
387         Объявляет — const UStateTreeState* State = reinterpret_cast<const UStateTreeState*>(StackItems[Index].Data);
388         Вызывает check(State)
389         Объявляет — const FSlateBrush* Brush = FStateTreeEditorStyle::GetBrushForSelectionBehaviorType(State->SelectionBehavior, !State->Children.IsEmpty(), State->Type);
390         Объявляет — const FSlateColor BrushColor = FSlateColor::UseForeground();
391         Вызывает CreateNode(State->ID, State->Name, Brush, BrushColor, FFindResult::EResultType::State)
395   Записывает в NewResult->Parent значение *CurrentParentNode
396   Вызывает (*CurrentParentNode)->Children.Add(NewResult)
400 Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
402   Если (const UStateTreeState* State = Cast<const UStateTreeState>(ObjectProperty->GetObjectPropertyValue(Iterator.Value())))
404     Если (State->Type == EStateTreeStateType::LinkedAsset && State->LinkedAsset)
406       Если (!Self->ProcessedStateTrees.Contains(State->LinkedAsset))
408         Вызывает Self->StateTreesToProcess.Add(State->LinkedAsset)
```

<a id="sym-748572"></a>

## UE::StateTreeEditor::SFindInAsset::MakeQueryDelayed::__anon39bb6e370102::__anon39bb6e370202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 337 · function

```
UE::StateTreeEditor::SFindInAsset::MakeQueryDelayed::__anon39bb6e370102::__anon39bb6e370202(const TSharedPtr<FFindResult>& Item)
```

Лямбда AST · строки 337–340

```
336 Захват лямбды — [StateTreePtr]
338 Вызывает check(Item->Type == FFindResult::EResultType::StateTree)
339 Возвращает Item->StateTree == StateTreePtr
```

<a id="sym-748573"></a>

## UE::StateTreeEditor::SFindInAsset::MakeQueryDelayed::__anon39bb6e370102::__anon39bb6e370302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 353 · function

```
UE::StateTreeEditor::SFindInAsset::MakeQueryDelayed::__anon39bb6e370102::__anon39bb6e370302(FGuid ID, FName Name, const FSlateBrush* Brush, FSlateColor Color, FFindResult::EResultType ResultType)
```

Лямбда AST · строки 353–370

```
352 Захват лямбды — [&CurrentParentNode, StateTreePtr]
355 Объявляет — TSharedPtr<FFindResult>* NewParentParentNode = (*CurrentParentNode)->Children.FindByPredicate([ID](const TSharedPtr<FFindResult>& Item) { return Item->ID == ID; });
359 Если (!NewParentParentNode)
361   Записывает в NewParentParentNode значение &(*CurrentParentNode)->Children.Add_GetRef(MakeShared<FFindResult>())
362   Записывает в (*NewParentParentNode)->Parent значение *CurrentParentNode
363   Записывает в (*NewParentParentNode)->Name значение Name
364   Записывает в (*NewParentParentNode)->ID значение ID
365   Записывает в (*NewParentParentNode)->IconBrush значение Brush
366   Записывает в (*NewParentParentNode)->IconColor значение Color
367   Записывает в (*NewParentParentNode)->Type значение ResultType
369 Записывает в CurrentParentNode значение NewParentParentNode
```

<a id="sym-748574"></a>

## UE::StateTreeEditor::SFindInAsset::MakeQueryDelayed::__anon39bb6e370102::__anon39bb6e370302::__anon39bb6e370402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 356 · function

```
UE::StateTreeEditor::SFindInAsset::MakeQueryDelayed::__anon39bb6e370102::__anon39bb6e370302::__anon39bb6e370402(const TSharedPtr<FFindResult>& Item)
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — [ID]
357 Возвращает Item->ID == ID
```

<a id="sym-748575"></a>

## UE::StateTreeEditor::SFindInAsset::ExpandAll

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 434 · function

```
void UE::StateTreeEditor::SFindInAsset::ExpandAll(const TSharedPtr<FFindResult> & Entry)
```

AST · строки 434–442

```
436 Вызывает TreeView->SetItemExpansion(Entry, true)
438 Перебор — for (const TSharedPtr<FFindResult>& Child : Entry->Children)
440   Вызывает ExpandAll(Child)
```

<a id="sym-748576"></a>

## UE::StateTreeEditor::SFindInAsset::TriggerQueryDelayed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 444 · function

```
void UE::StateTreeEditor::SFindInAsset::TriggerQueryDelayed()
```

AST · строки 444–455

```
446 Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("SFindInAsset::MakeQuery"), 0.1f, [WeakThis = TWeakPtr<SFindInAsset>(SharedThis(this))](float) { if (TSharedPtr<SFindInAsset> This = WeakThis.Pin()) { This->MakeQueryDelayed(); } return false; })
```

<a id="sym-748577"></a>

## UE::StateTreeEditor::SFindInAsset::TriggerQueryDelayed::__anon39bb6e370502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 448 · function

```
UE::StateTreeEditor::SFindInAsset::TriggerQueryDelayed::__anon39bb6e370502(float)
```

Лямбда AST · строки 448–454

```
447 Захват лямбды — [WeakThis = TWeakPtr<SFindInAsset>(SharedThis(this))]
449 Если (TSharedPtr<SFindInAsset> This = WeakThis.Pin())
451   Вызывает This->MakeQueryDelayed()
453 Возвращает false
```

<a id="sym-748578"></a>

## UE::StateTreeEditor::SFindInAsset::MakeQuery

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 457 · function

```
void UE::StateTreeEditor::SFindInAsset::MakeQuery(FStringView InSearchString)
```

AST · строки 457–475

```
459 Записывает в SearchString значение InSearchString
462 Вызывает ClearResults()
465 Если (SearchString.Len() > 0)
467   Если (TSharedPtr<IStateTreeEditorHost> EditorHostPinned = EditorHost.Pin())
469     Объявляет — const UStateTree* StateTree = EditorHostPinned->GetStateTree();
470     Вызывает StateTreesToProcess.Add(StateTree)
471     Записывает в bSearching значение true
472     Вызывает TriggerQueryDelayed()
```

<a id="sym-748579"></a>

## UE::StateTreeEditor::SFindInAsset::ClearResults

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 477 · function

```
void UE::StateTreeEditor::SFindInAsset::ClearResults()
```

AST · строки 477–486

```
479 Записывает в bSearching значение false
480 Вызывает ProcessedStateTrees.Reset()
481 Вызывает StateTreesToProcess.Reset()
482 Вызывает ItemsFound.Empty()
483 Записывает в HighlightText значение FText::FromString(SearchString)
484 Вызывает SearchTextField->SetText(HighlightText)
485 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-748580"></a>

## UE::StateTreeEditor::SFindInAsset::HandleGetSearchingWidgetVisiblity

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 488 · function

```
EVisibility UE::StateTreeEditor::SFindInAsset::HandleGetSearchingWidgetVisiblity() const
```

Выбирает возвращаемое выражение по условию bSearching. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 488–491

```
490 Возвращает bSearching ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748581"></a>

## UE::StateTreeEditor::SFindInAsset::HandleSearchTextCommitted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 493 · function

```
void UE::StateTreeEditor::SFindInAsset::HandleSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 493–499

```
495 Если (CommitType == ETextCommit::OnEnter)
497   Вызывает MakeQuery(Text.ToString())
```

<a id="sym-748582"></a>

## UE::StateTreeEditor::SFindInAsset::HandleTreeGenerateRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 501 · function

```
TSharedRef<ITableRow> UE::StateTreeEditor::SFindInAsset::HandleTreeGenerateRow(TSharedPtr<FFindResult> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 501–563

```
503 Если (InItem->Type == FFindResult::EResultType::StateTree)
505   Возвращает SNew(STableRow< TSharedPtr<FFindResult>>, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ShowParentsTableView.Row")) .Padding(FMargin(2.f, 3.f, 2.f, 3.f)) [ SNew(STextBlock) .Text(FText::FromName(InItem->Name)) ]
513 Иначе
513   Если (InItem->Type == FFindResult::EResultType::Value)
515     Возвращает SNew(STableRow< TSharedPtr<FFindResult> >, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ShowParentsTableView.Row")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(InItem->PropertyName) .HighlightText(HighlightText) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT(" = %s"), *InItem->Value))) .HighlightText(HighlightText) ] ]
538   Иначе
540     Возвращает SNew(STableRow< TSharedPtr<FFindResult> >, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ShowParentsTableView.Row")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(InItem->IconBrush) .ColorAndOpacity(InItem->IconColor) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text(FText::FromName(InItem->Name)) .HighlightText(HighlightText) ] ]
```

<a id="sym-748583"></a>

## UE::StateTreeEditor::SFindInAsset::HandleGetTreeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 565 · function

```
void UE::StateTreeEditor::SFindInAsset::HandleGetTreeChildren(TSharedPtr<FFindResult> InItem,TArray<TSharedPtr<FFindResult>> & OutChildren)
```

AST · строки 565–568

```
567 Обновляет OutChildren операцией += с InItem->Children
```

<a id="sym-748584"></a>

## UE::StateTreeEditor::SFindInAsset::HandleTreeSelectionDoubleClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 570 · function

```
void UE::StateTreeEditor::SFindInAsset::HandleTreeSelectionDoubleClicked(TSharedPtr<FFindResult> Item)
```

AST · строки 570–599

```
572 Если (Item.IsValid())
574   Объявляет — TSharedPtr<FFindResult> StateTreeParent = Item;
575   Объявляет — FGuid NodeID;
576   Объявляет — FGuid StateID;
577   Цикл с условием — while (StateTreeParent && StateTreeParent->Type != FFindResult::EResultType::StateTree)
579     Если (StateTreeParent->Type == FFindResult::EResultType::Node && !NodeID.IsValid())
581       Записывает в NodeID значение StateTreeParent->ID
583     Если (StateTreeParent->Type == FFindResult::EResultType::State && !StateID.IsValid())
585       Записывает в StateID значение StateTreeParent->ID
587     Записывает в StateTreeParent значение StateTreeParent->Parent.Pin()
590   Если (UStateTree* StateTree = StateTreeParent ? StateTreeParent->StateTree.Get() : nullptr)
592     Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
594       Объявляет — TSharedRef<FStateTreeViewModel> ViewModel = StateTreeEditingSubsystem->FindOrAddViewModel(StateTree);
595       Вызывает ViewModel->BringNodeToFocus(ViewModel->GetMutableStateByID(StateID), NodeID)
```

<a id="sym-748585"></a>

## UE::StateTreeEditor::SFindInAsset::HandleTreeContextMenuOpening

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 601 · function

```
TSharedPtr<SWidget> UE::StateTreeEditor::SFindInAsset::HandleTreeContextMenuOpening()
```

AST · строки 601–613

```
603 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
604 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
606 Вызывает MenuBuilder.BeginSection("BasicOperations")
608 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().SelectAll)
609 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
612 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-748586"></a>

## UE::StateTreeEditor::SFindInAsset::OnKeyDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.cpp, строка 615 · function

```
FReply UE::StateTreeEditor::SFindInAsset::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 615–625

```
617 Если (CommandList.IsValid())
619   Если (CommandList->ProcessCommandBindings(InKeyEvent))
621     Возвращает FReply::Handled()
624 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-748587"></a>

## UE::StateTreeEditor::SFindInAsset::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 62 · function

```
UE::StateTreeEditor::SFindInAsset::SLATE_BEGIN_ARGS(SFindInAsset)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-748588"></a>

## UE::StateTreeEditor::SFindInAsset::SLATE_ARGUMENT_DEFAULT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 63 · prototype

```
UE::StateTreeEditor::SFindInAsset::SLATE_ARGUMENT_DEFAULT(bool,bShowSearchBar)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-748589"></a>

## UE::StateTreeEditor::SFindInAsset::SLATE_END_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 64 · prototype

```
UE::StateTreeEditor::SFindInAsset::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-748590"></a>

## UE::StateTreeEditor::SFindInAsset::OnKeyDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 68 · prototype

```
FReply UE::StateTreeEditor::SFindInAsset::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0749.md#sym-748586)

<a id="sym-748591"></a>

## UE::StateTreeEditor::SFindInAsset::MakeQuery

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 70 · prototype

```
void UE::StateTreeEditor::SFindInAsset::MakeQuery(FStringView SearchString)
```

[Разбор связанной реализации](symbols-0749.md#sym-748578)

<a id="sym-748592"></a>

## UE::StateTreeEditor::SFindInAsset::ClearResults

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 72 · prototype

```
void UE::StateTreeEditor::SFindInAsset::ClearResults()
```

[Разбор связанной реализации](symbols-0749.md#sym-748579)

<a id="sym-748593"></a>

## UE::StateTreeEditor::SFindInAsset::MakeQueryDelayed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 76 · prototype

```
void UE::StateTreeEditor::SFindInAsset::MakeQueryDelayed()
```

[Разбор связанной реализации](symbols-0749.md#sym-748570)

Комментарий исходника

```
Delay the query to allow for async or multiple assets search.
```

<a id="sym-748594"></a>

## UE::StateTreeEditor::SFindInAsset::TriggerQueryDelayed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 77 · prototype

```
void UE::StateTreeEditor::SFindInAsset::TriggerQueryDelayed()
```

[Разбор связанной реализации](symbols-0749.md#sym-748576)

<a id="sym-748595"></a>

## UE::StateTreeEditor::SFindInAsset::RegisterCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 80 · prototype

```
void UE::StateTreeEditor::SFindInAsset::RegisterCommands()
```

[Разбор связанной реализации](symbols-0749.md#sym-748566)

Комментарий исходника

```
Register commands used by the widget.
```

<a id="sym-748596"></a>

## UE::StateTreeEditor::SFindInAsset::HandleCopyAction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 81 · prototype

```
void UE::StateTreeEditor::SFindInAsset::HandleCopyAction()
```

[Разбор связанной реализации](symbols-0749.md#sym-748569)

<a id="sym-748597"></a>

## UE::StateTreeEditor::SFindInAsset::HandleSelectAllAction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 82 · prototype

```
void UE::StateTreeEditor::SFindInAsset::HandleSelectAllAction()
```

[Разбор связанной реализации](symbols-0749.md#sym-748567)

<a id="sym-748598"></a>

## UE::StateTreeEditor::SFindInAsset::RecursiveSelectAllAction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 83 · prototype

```
void UE::StateTreeEditor::SFindInAsset::RecursiveSelectAllAction(const TSharedPtr<FFindResult> &)
```

[Разбор связанной реализации](symbols-0749.md#sym-748568)

<a id="sym-748599"></a>

## UE::StateTreeEditor::SFindInAsset::HandleGetSearchingWidgetVisiblity

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 86 · prototype

```
EVisibility UE::StateTreeEditor::SFindInAsset::HandleGetSearchingWidgetVisiblity() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748580)

Комментарий исходника

```
Celled to check the visibility of the result.
```

<a id="sym-748600"></a>

## UE::StateTreeEditor::SFindInAsset::HandleSearchTextCommitted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 89 · prototype

```
void UE::StateTreeEditor::SFindInAsset::HandleSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0749.md#sym-748581)

Комментарий исходника

```
Called when user changes commits text to the search box
```

<a id="sym-748601"></a>

## UE::StateTreeEditor::SFindInAsset::HandleLockButtonClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 95 · prototype

```
FReply UE::StateTreeEditor::SFindInAsset::HandleLockButtonClicked()
```

Комментарий исходника

```
Called when the lock button is clicked in a global find results tab
```

<a id="sym-748602"></a>

## UE::StateTreeEditor::SFindInAsset::HandleGetLockButtonImage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 98 · prototype

```
const FSlateBrush * UE::StateTreeEditor::SFindInAsset::HandleGetLockButtonImage() const
```

Комментарий исходника

```
Returns the image used for the lock button in a global find results tab
```

<a id="sym-748603"></a>

## UE::StateTreeEditor::SFindInAsset::HandleGetTreeChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 101 · prototype

```
void UE::StateTreeEditor::SFindInAsset::HandleGetTreeChildren(TSharedPtr<FFindResult> InItem,TArray<TSharedPtr<FFindResult>> & OutChildren)
```

[Разбор связанной реализации](symbols-0749.md#sym-748583)

Комментарий исходника

```
Get the children of a row
```

<a id="sym-748604"></a>

## UE::StateTreeEditor::SFindInAsset::HandleTreeSelectionDoubleClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 104 · prototype

```
void UE::StateTreeEditor::SFindInAsset::HandleTreeSelectionDoubleClicked(TSharedPtr<FFindResult> Item)
```

[Разбор связанной реализации](symbols-0749.md#sym-748584)

Комментарий исходника

```
Called when user double clicks on a new result
```

<a id="sym-748605"></a>

## UE::StateTreeEditor::SFindInAsset::HandleTreeGenerateRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 107 · prototype

```
TSharedRef<ITableRow> UE::StateTreeEditor::SFindInAsset::HandleTreeGenerateRow(TSharedPtr<FFindResult> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0749.md#sym-748582)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-748606"></a>

## UE::StateTreeEditor::SFindInAsset::HandleTreeContextMenuOpening

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 110 · prototype

```
TSharedPtr<SWidget> UE::StateTreeEditor::SFindInAsset::HandleTreeContextMenuOpening()
```

[Разбор связанной реализации](symbols-0749.md#sym-748585)

Комментарий исходника

```
Callback to build the context menu when right clicking in the tree
```

<a id="sym-748607"></a>

## UE::StateTreeEditor::SFindInAsset::ExpandAll

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/FindTools/SStateTreeFind.h, строка 113 · prototype

```
void UE::StateTreeEditor::SFindInAsset::ExpandAll(const TSharedPtr<FFindResult> & Entry)
```

[Разбор связанной реализации](symbols-0749.md#sym-748575)

Комментарий исходника

```
Expand all item in the tree.
```

<a id="sym-748608"></a>

## UK2Node_StateTreeBlueprintPropertyRef::AllocateDefaultPins

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.cpp, строка 29 · function

```
void UK2Node_StateTreeBlueprintPropertyRef::AllocateDefaultPins()
```

AST · строки 29–40

```
31 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
32 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FStateTreeBlueprintPropertyRef::StaticStruct(), UE::StateTree::BlueprintPropertyRef::PropertyRefPinName)
34 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UE::StateTree::BlueprintPropertyRef::SucceededExecPinName)
35 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UE::StateTree::BlueprintPropertyRef::FailedExecPinName)
37 Объявляет — UEdGraphNode::FCreatePinParams OutPinParams;
38 Записывает в OutPinParams.bIsReference значение true
39 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Wildcard, UE::StateTree::BlueprintPropertyRef::OutReferencePinName, OutPinParams)
```

<a id="sym-748609"></a>

## UK2Node_StateTreeBlueprintPropertyRef::GetNodeTitle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.cpp, строка 42 · function

```
FText UK2Node_StateTreeBlueprintPropertyRef::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get Property Reference". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает LOCTEXT("NodeTitle", "Get Property Reference")
```

<a id="sym-748610"></a>

## UK2Node_StateTreeBlueprintPropertyRef::GetTooltipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.cpp, строка 47 · function

```
FText UK2Node_StateTreeBlueprintPropertyRef::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Returns bound property reference.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает LOCTEXT("NodeTooltip", "Returns bound property reference.")
```

<a id="sym-748611"></a>

## UK2Node_StateTreeBlueprintPropertyRef::GetMenuCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.cpp, строка 52 · function

```
FText UK2Node_StateTreeBlueprintPropertyRef::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "StateTree|PropertyRef". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает LOCTEXT("NodeCategory", "StateTree|PropertyRef")
```

<a id="sym-748612"></a>

## UK2Node_StateTreeBlueprintPropertyRef::GetMenuActions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.cpp, строка 57 · function

```
void UK2Node_StateTreeBlueprintPropertyRef::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 57–66

```
59 Вызывает Super::GetMenuActions(ActionRegistrar)
60 Объявляет — UClass* Action = GetClass();
61 Если (ActionRegistrar.IsOpenForRegistration(Action))
63   Объявляет — UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create(Action);
64   Вызывает ActionRegistrar.AddBlueprintAction(Action, Spawner)
```

<a id="sym-748613"></a>

## UK2Node_StateTreeBlueprintPropertyRef::ReconstructNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.cpp, строка 68 · function

```
void UK2Node_StateTreeBlueprintPropertyRef::ReconstructNode()
```

AST · строки 68–72

```
70 Вызывает Super::ReconstructNode()
71 Вызывает UpdateOutputPin()
```

<a id="sym-748614"></a>

## UK2Node_StateTreeBlueprintPropertyRef::ClearCachedBlueprintData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.cpp, строка 74 · function

```
void UK2Node_StateTreeBlueprintPropertyRef::ClearCachedBlueprintData(UBlueprint * Blueprint)
```

AST · строки 74–79

```
76 Вызывает Super::ClearCachedBlueprintData(Blueprint)
77 Вызывает Modify(true)
78 Вызывает UpdateOutputPin()
```

<a id="sym-748615"></a>

## UK2Node_StateTreeBlueprintPropertyRef::ValidateNodeDuringCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.cpp, строка 81 · function

```
void UK2Node_StateTreeBlueprintPropertyRef::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 81–91

```
83 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
85 Объявляет — const UClass* BlueprintClass = GetBlueprintClassFromNode();
86 Если (!BlueprintClass->IsChildOf<UStateTreeNodeBlueprintBase>())
88   Объявляет — const FText ErrorText = LOCTEXT("InvalidSelfType", "This blueprint (self) is not a 'State Tree Blueprint Node'.");
89   Вызывает MessageLog.Error(*ErrorText.ToString(), this)
```

<a id="sym-748616"></a>

## UK2Node_StateTreeBlueprintPropertyRef::UpdateOutputPin

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.cpp, строка 93 · function

```
void UK2Node_StateTreeBlueprintPropertyRef::UpdateOutputPin() const
```

AST · строки 93–123

```
95 Объявляет — UEdGraphPin& OutValuePin = *FindPinChecked(UE::StateTree::BlueprintPropertyRef::OutReferencePinName);
96 Объявляет — const UEdGraphPin& PropertyRefPin = *FindPinChecked(UE::StateTree::BlueprintPropertyRef::PropertyRefPinName);
98 Объявляет — const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(this);
99 Если (Blueprint && Blueprint->GeneratedClass && PropertyRefPin.LinkedTo.Num() == 1)
101   Объявляет — UK2Node_VariableGet* VariableGet = Cast<UK2Node_VariableGet>(PropertyRefPin.LinkedTo[0]->GetOwningNode());
102   Если (VariableGet)
104     Объявляет — UObject* CDO = Blueprint->GeneratedClass->GetDefaultObject<UObject>();
105     Объявляет — FProperty* Property = Blueprint->GeneratedClass->FindPropertyByName(VariableGet->VariableReference.GetMemberName());
106     Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
107     Если (StructProperty && StructProperty->Struct == FStateTreeBlueprintPropertyRef::StaticStruct())
109       Объявляет — FStateTreeBlueprintPropertyRef PropertyRef;
110       Вызывает Property->GetValue_InContainer(CDO, &PropertyRef)
111       Объявляет — FEdGraphPinType PinType = UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeAsPin(PropertyRef);
113       Записывает в PinType.bIsReference значение true
114       Записывает в OutValuePin.PinType значение PinType
115       Вызывает GetDefault<UE::StateTree::Editor::UEdGraphSchema_StateTree>()->SetPinAutogeneratedDefaultValueBasedOnType(&OutValuePin)
116       Завершает вызов без значения
121 Объявляет — FCreatePinParams PinParams{};
122 Записывает в OutValuePin.PinType значение FEdGraphPinType(UEdGraphSchema_K2::PC_Wildcard, NAME_None, nullptr, PinParams.ContainerType, PinParams.bIsReference, PinParams.ValueTerminalType)
```

<a id="sym-748617"></a>

## FKCHandler_StateTreeBlueprintPropertyRefGet::RegisterNets

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.cpp, строка 125 · function

```
void FKCHandler_StateTreeBlueprintPropertyRefGet::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 125–140

```
127 Объявляет — const UK2Node_StateTreeBlueprintPropertyRef* GetRefNode = CastChecked<UK2Node_StateTreeBlueprintPropertyRef>(Node);
129 Объявляет — UEdGraphPin* OutPin = GetRefNode->FindPinChecked(UE::StateTree::BlueprintPropertyRef::OutReferencePinName);
130 Объявляет — FBPTerminal* OutValueTerminal = new FBPTerminal();
131 Вызывает Context.InlineGeneratedValues.Add(OutValueTerminal)
132 Вызывает OutValueTerminal->CopyFromPin(OutPin, Context.NetNameMap->MakeValidName(OutPin))
133 Вызывает Context.NetMap.Add(OutPin, OutValueTerminal)
135 Объявляет — FBPTerminal* BoolTerm = Context.CreateLocalTerminal();
136 Записывает в BoolTerm->Type.PinCategory значение UEdGraphSchema_K2::PC_Boolean
137 Записывает в BoolTerm->Source значение Node
138 Записывает в BoolTerm->Name значение Context.NetNameMap->MakeValidName(Node, TEXT("ReferenceValid"))
139 Вызывает TemporaryBoolTerminals.Add(Node, BoolTerm)
```

<a id="sym-748618"></a>

## FKCHandler_StateTreeBlueprintPropertyRefGet::Compile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.cpp, строка 142 · function

```
void FKCHandler_StateTreeBlueprintPropertyRefGet::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 142–180

```
144 Объявляет — const UK2Node_StateTreeBlueprintPropertyRef* GetRefNode = CastChecked<UK2Node_StateTreeBlueprintPropertyRef>(Node);
146 Объявляет — UEdGraphPin* PropertyRefPin = GetRefNode->FindPinChecked(UE::StateTree::BlueprintPropertyRef::PropertyRefPinName);
147 Объявляет — FBPTerminal* PropertyRefTerminal = Context.NetMap.FindRef(FEdGraphUtilities::GetNetFromPin(PropertyRefPin));
148 Вызывает check(PropertyRefTerminal)
150 Объявляет — const UEdGraphPin* OutPin = GetRefNode->FindPinChecked(UE::StateTree::BlueprintPropertyRef::OutReferencePinName);
151 Объявляет — FBPTerminal* OutTerminal = Context.NetMap.FindRef(OutPin);
152 Вызывает check(OutTerminal)
154 Объявляет — FBlueprintCompiledStatement* GetRef = new FBlueprintCompiledStatement();
155 Записывает в GetRef->Type значение KCST_CallFunction
156 Записывает в GetRef->FunctionToCall значение UStateTreeNodeBlueprintBase::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UStateTreeNodeBlueprintBase, GetPropertyReference))
157 Записывает в GetRef->FunctionContext значение nullptr
158 Вызывает GetRef->RHS.Add(PropertyRefTerminal)
160 Записывает в OutTerminal->InlineGeneratedParameter значение GetRef
161 Записывает в OutTerminal->bPassedByReference значение true
163 Объявляет — FBPTerminal* IsValidTerminal = TemporaryBoolTerminals.FindChecked( Node);
164 Объявляет — FBlueprintCompiledStatement& HasPropertyFunction = Context.AppendStatementForNode(Node);
165 Записывает в HasPropertyFunction.Type значение KCST_CallFunction
166 Записывает в HasPropertyFunction.FunctionToCall значение UStateTreeNodeBlueprintBase::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UStateTreeNodeBlueprintBase, IsPropertyRefValid))
167 Записывает в HasPropertyFunction.FunctionContext значение nullptr
168 Записывает в HasPropertyFunction.LHS значение IsValidTerminal
169 Вызывает HasPropertyFunction.RHS.Add(PropertyRefTerminal)
171 Объявляет — FBlueprintCompiledStatement& OnInvalidRef = Context.AppendStatementForNode(Node);
172 Записывает в OnInvalidRef.Type значение KCST_GotoIfNot
173 Записывает в OnInvalidRef.LHS значение IsValidTerminal
174 Вызывает Context.GotoFixupRequestMap.Add(&OnInvalidRef, GetRefNode->FindPinChecked(UE::StateTree::BlueprintPropertyRef::FailedExecPinName))
176 Объявляет — FBlueprintCompiledStatement& OnValidRef = Context.AppendStatementForNode(Node);
177 Записывает в OnValidRef.Type значение KCST_UnconditionalGoto
178 Записывает в OnValidRef.LHS значение IsValidTerminal
179 Вызывает Context.GotoFixupRequestMap.Add(&OnValidRef, GetRefNode->FindPinChecked(UE::StateTree::BlueprintPropertyRef::SucceededExecPinName))
```

<a id="sym-748619"></a>

## FKCHandler_StateTreeBlueprintPropertyRefGet::RegisterNets

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.h, строка 12 · prototype

```
void FKCHandler_StateTreeBlueprintPropertyRefGet::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0749.md#sym-748617)

<a id="sym-748620"></a>

## FKCHandler_StateTreeBlueprintPropertyRefGet::Compile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.h, строка 13 · prototype

```
void FKCHandler_StateTreeBlueprintPropertyRefGet::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0749.md#sym-748618)

<a id="sym-748621"></a>

## UK2Node_StateTreeBlueprintPropertyRef::GetNodeTitle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.h, строка 25 · prototype

```
FText UK2Node_StateTreeBlueprintPropertyRef::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748609)

<a id="sym-748622"></a>

## UK2Node_StateTreeBlueprintPropertyRef::GetTooltipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.h, строка 26 · prototype

```
FText UK2Node_StateTreeBlueprintPropertyRef::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748610)

<a id="sym-748623"></a>

## UK2Node_StateTreeBlueprintPropertyRef::GetMenuCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.h, строка 27 · prototype

```
FText UK2Node_StateTreeBlueprintPropertyRef::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748611)

<a id="sym-748624"></a>

## UK2Node_StateTreeBlueprintPropertyRef::GetMenuActions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.h, строка 29 · prototype

```
void UK2Node_StateTreeBlueprintPropertyRef::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748612)

<a id="sym-748625"></a>

## UK2Node_StateTreeBlueprintPropertyRef::ReconstructNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.h, строка 30 · prototype

```
void UK2Node_StateTreeBlueprintPropertyRef::ReconstructNode()
```

[Разбор связанной реализации](symbols-0749.md#sym-748613)

<a id="sym-748626"></a>

## UK2Node_StateTreeBlueprintPropertyRef::ClearCachedBlueprintData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.h, строка 31 · prototype

```
void UK2Node_StateTreeBlueprintPropertyRef::ClearCachedBlueprintData(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0749.md#sym-748614)

<a id="sym-748627"></a>

## UK2Node_StateTreeBlueprintPropertyRef::ValidateNodeDuringCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.h, строка 33 · prototype

```
void UK2Node_StateTreeBlueprintPropertyRef::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748615)

<a id="sym-748628"></a>

## UK2Node_StateTreeBlueprintPropertyRef::CreateNodeHandler

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.h, строка 35 · function

```
FNodeHandlingFunctor * UK2Node_StateTreeBlueprintPropertyRef::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

AST · строки 35–38

```
37 Возвращает new FKCHandler_StateTreeBlueprintPropertyRefGet(CompilerContext)
```

<a id="sym-748629"></a>

## UK2Node_StateTreeBlueprintPropertyRef::UpdateOutputPin

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.h, строка 41 · prototype

```
void UK2Node_StateTreeBlueprintPropertyRef::UpdateOutputPin() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748616)

<a id="sym-748630"></a>

## UK2Node_StateTreeBlueprintPropertyRef::AllocateDefaultPins

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeBlueprintPropertyRef.h, строка 42 · prototype

```
void UK2Node_StateTreeBlueprintPropertyRef::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0749.md#sym-748608)

<a id="sym-748631"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::AllocateDefaultPins

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.cpp, строка 16 · function

```
void UK2Node_StateTreeNodeGetPropertyDescription::AllocateDefaultPins()
```

AST · строки 16–21

```
18 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Text, UEdGraphSchema_K2::PN_ReturnValue)
20 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-748632"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::GetNodeTitle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.cpp, строка 23 · function

```
FText UK2Node_StateTreeNodeGetPropertyDescription::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 23–30

```
25 Объявляет — UBlueprint* Blueprint = HasValidBlueprint() ? GetBlueprint() : nullptr;
26 Объявляет — const FProperty* Property = const_cast<FMemberReference&>(Variable).ResolveMember<FProperty>(Blueprint);
27 Объявляет — const FText SelectedPropertyName = Property ? Property->GetDisplayNameText() : LOCTEXT("None", "<None>");
29 Возвращает FText::Format(LOCTEXT("NodeTitle", "Get Description for {0}"), SelectedPropertyName)
```

<a id="sym-748633"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::GetTooltipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.cpp, строка 32 · function

```
FText UK2Node_StateTreeNodeGetPropertyDescription::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Returns text describing the specified member variable.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("NodeTooltip", "Returns text describing the specified member variable.")
```

<a id="sym-748634"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::GetMenuCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.cpp, строка 37 · function

```
FText UK2Node_StateTreeNodeGetPropertyDescription::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "StateTree". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("NodeCategory", "StateTree")
```

<a id="sym-748635"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::GetMenuActions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.cpp, строка 42 · function

```
void UK2Node_StateTreeNodeGetPropertyDescription::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 42–51

```
44 Вызывает Super::GetMenuActions(ActionRegistrar)
45 Объявляет — UClass* Action = GetClass();
46 Если (ActionRegistrar.IsOpenForRegistration(Action))
48   Объявляет — UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create(Action);
49   Вызывает ActionRegistrar.AddBlueprintAction(Action, Spawner)
```

<a id="sym-748636"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::ValidateNodeDuringCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.cpp, строка 53 · function

```
void UK2Node_StateTreeNodeGetPropertyDescription::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 53–71

```
55 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
57 Объявляет — const UClass* BlueprintClass = GetBlueprintClassFromNode();
58 Если (!BlueprintClass->IsChildOf<UStateTreeNodeBlueprintBase>())
60   Объявляет — const FText ErrorText = LOCTEXT("InvalidSelfType", "This blueprint (self) is not a 'State Tree Blueprint Node'.");
61   Вызывает MessageLog.Error(*ErrorText.ToString(), this)
64 Объявляет — UBlueprint* Blueprint = HasValidBlueprint() ? GetBlueprint() : nullptr;
65 Объявляет — const FProperty* Property = const_cast<FMemberReference&>(Variable).ResolveMember<FProperty>(Blueprint);
66 Если (!Property)
68   Объявляет — const FText ErrorText = FText::Format(LOCTEXT("InvalidProperty", "Cannot find property '{0}'."), FText::FromName(Variable.GetMemberName()));
69   Вызывает MessageLog.Error(*ErrorText.ToString(), this)
```

<a id="sym-748637"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::ExpandNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.cpp, строка 73 · function

```
void UK2Node_StateTreeNodeGetPropertyDescription::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 73–93

```
75 Объявляет — UBlueprint* Blueprint = HasValidBlueprint() ? GetBlueprint() : nullptr;
78 Объявляет — const FProperty* Property = Variable.ResolveMember<FProperty>(Blueprint);
79 Объявляет — FString SelectedPropertyName = Property ? Property->GetName() : TEXT("");
81 Объявляет — UK2Node_CallFunction* CallGetPropertyDescription = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
82 Вызывает CallGetPropertyDescription->SetFromFunction(UStateTreeNodeBlueprintBase::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UStateTreeNodeBlueprintBase, GetPropertyDescriptionByPropertyName)))
83 Вызывает CallGetPropertyDescription->AllocateDefaultPins()
85 Объявляет — UEdGraphPin* PropertyNamePin = CallGetPropertyDescription->FindPinChecked(TEXT("PropertyName"));
86 Вызывает check(PropertyNamePin)
87 Записывает в PropertyNamePin->DefaultValue значение SelectedPropertyName
89 Объявляет — UEdGraphPin* OrgReturnPin = FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
90 Объявляет — UEdGraphPin* NewReturnPin = CallGetPropertyDescription->GetReturnValuePin();
91 Вызывает check(NewReturnPin)
92 Вызывает CompilerContext.MovePinLinksToIntermediate(*OrgReturnPin, *NewReturnPin)
```

<a id="sym-748638"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::GetNodeTitle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.h, строка 21 · prototype

```
FText UK2Node_StateTreeNodeGetPropertyDescription::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748632)

<a id="sym-748639"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::GetTooltipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.h, строка 22 · prototype

```
FText UK2Node_StateTreeNodeGetPropertyDescription::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748633)

<a id="sym-748640"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::GetMenuCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.h, строка 23 · prototype

```
FText UK2Node_StateTreeNodeGetPropertyDescription::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748634)

<a id="sym-748641"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::GetMenuActions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.h, строка 25 · prototype

```
void UK2Node_StateTreeNodeGetPropertyDescription::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748635)

<a id="sym-748642"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::IsNodePure

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.h, строка 26 · function

```
bool UK2Node_StateTreeNodeGetPropertyDescription::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-748643"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::ShouldShowNodeProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.h, строка 27 · function

```
bool UK2Node_StateTreeNodeGetPropertyDescription::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-748644"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::ExpandNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.h, строка 28 · prototype

```
void UK2Node_StateTreeNodeGetPropertyDescription::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0749.md#sym-748637)

<a id="sym-748645"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::ValidateNodeDuringCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.h, строка 29 · prototype

```
void UK2Node_StateTreeNodeGetPropertyDescription::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748636)

<a id="sym-748646"></a>

## UK2Node_StateTreeNodeGetPropertyDescription::AllocateDefaultPins

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeNodeGetPropertyDescription.h, строка 32 · prototype

```
void UK2Node_StateTreeNodeGetPropertyDescription::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0749.md#sym-748631)

<a id="sym-748647"></a>

## UE::StateTreeEditor::Private::IsPropertyPin

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 32 · function

```
bool UE::StateTreeEditor::Private::IsPropertyPin(const UEdGraphPin * Pin)
```

AST · строки 32–42

```
34 Если (Pin->ParentPin)
36   Возвращает IsPropertyPin(Pin->ParentPin)
39 Возвращает Pin->Direction == EEdGraphPinDirection::EGPD_Input && Pin->PinType.PinCategory != UEdGraphSchema_K2::PC_Exec && Pin->PinName != StateTreePinName
```

<a id="sym-748648"></a>

## UE::StateTreeEditor::Private::CanUseProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 44 · function

```
bool UE::StateTreeEditor::Private::CanUseProperty(const UEdGraphPin * Pin)
```

AST · строки 44–51

```
48 Возвращает !Pin->bOrphanedPin && Pin->ParentPin == nullptr && Pin->LinkedTo.Num() > 0
```

<a id="sym-748649"></a>

## UE::StateTreeEditor::Private::DoRenamedPinsMatch

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 53 · function

```
bool UE::StateTreeEditor::Private::DoRenamedPinsMatch(UStateTree * StateTree,const UEdGraphPin * NewPin,const UEdGraphPin * OldPin)
```

AST · строки 53–79

```
55 Объявляет — using namespace UE::StateTree::Editor;
57 Если (StateTree == nullptr || NewPin == nullptr || OldPin == nullptr || OldPin->Direction != NewPin->Direction)
62   Возвращает false
65 Объявляет — const FInstancedPropertyBag& Parameters = StateTree->GetDefaultParameters();
66 Если (!Parameters.IsValid())
68   Возвращает false
71 Объявляет — const bool bCompatible = GetDefault<UEdGraphSchema_StateTree>()->ArePinTypesCompatible(NewPin->PinType, OldPin->PinType);
72 Если (!bCompatible)
74   Возвращает false
77 Объявляет — UScriptStruct* Struct = const_cast<UScriptStruct*>(Parameters.GetValue().GetScriptStruct());
78 Возвращает UK2Node_Variable::DoesRenamedVariableMatch(OldPin->PinName, NewPin->PinName, Struct)
```

<a id="sym-748650"></a>

## UK2Node_MakeStateTreeReference::UK2Node_MakeStateTreeReference

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 82 · function

```
UK2Node_MakeStateTreeReference::UK2Node_MakeStateTreeReference()
```

AST · строки 82–88

```
84 Если (!HasAnyFlags(RF_ClassDefaultObject))
86   Записывает в ParametersChangedHandle значение UE::StateTree::Delegates::OnPostCompile.AddUObject(this, &UK2Node_MakeStateTreeReference::HandleStateTreeCompiled)
```

<a id="sym-748651"></a>

## UK2Node_MakeStateTreeReference::BeginDestroy

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 90 · function

```
void UK2Node_MakeStateTreeReference::BeginDestroy()
```

AST · строки 90–94

```
92 Вызывает UE::StateTree::Delegates::OnPostCompile.Remove(ParametersChangedHandle)
93 Вызывает Super::BeginDestroy()
```

<a id="sym-748652"></a>

## UK2Node_MakeStateTreeReference::GetNodeTitle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 96 · function

```
FText UK2Node_MakeStateTreeReference::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 96–106

```
98 Объявляет — auto MakeNodeTitle = []() { FFormatNamedArguments Args; Args.Add(TEXT("StructName"), FStateTreeReference::StaticStruct()->GetDisplayNameText()); return FText::Format(LOCTEXT("MakeNodeTitle", "Make {StructName}"), Args); };
104 Объявляет — static FText LocalCachedNodeTitle = MakeNodeTitle();
105 Возвращает LocalCachedNodeTitle
```

<a id="sym-748653"></a>

## UK2Node_MakeStateTreeReference::GetNodeTitle::__anon7b5a55530102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 99 · function

```
UK2Node_MakeStateTreeReference::GetNodeTitle::__anon7b5a55530102()
```

Лямбда AST · строки 99–103

```
98 Захват лямбды — []
100 Объявляет — FFormatNamedArguments Args;
101 Вызывает Args.Add(TEXT("StructName"), FStateTreeReference::StaticStruct()->GetDisplayNameText())
102 Возвращает FText::Format(LOCTEXT("MakeNodeTitle", "Make {StructName}"), Args)
```

<a id="sym-748654"></a>

## UK2Node_MakeStateTreeReference::GetTooltipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 108 · function

```
FText UK2Node_MakeStateTreeReference::GetTooltipText() const
```

AST · строки 108–118

```
110 Объявляет — auto MakeNodeTooltip = []() { FFormatNamedArguments Args; Args.Add(TEXT("StructName"), FStateTreeReference::StaticStruct()->GetDisplayNameText()); return FText::Format(LOCTEXT("MakeNodeTooltip", "Adds a node that create a  {StructName} from its members"), Args); };
116 Объявляет — static FText LocalCachedTooltip = MakeNodeTooltip();
117 Возвращает LocalCachedTooltip
```

<a id="sym-748655"></a>

## UK2Node_MakeStateTreeReference::GetTooltipText::__anon7b5a55530202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 111 · function

```
UK2Node_MakeStateTreeReference::GetTooltipText::__anon7b5a55530202()
```

Лямбда AST · строки 111–115

```
110 Захват лямбды — []
112 Объявляет — FFormatNamedArguments Args;
113 Вызывает Args.Add(TEXT("StructName"), FStateTreeReference::StaticStruct()->GetDisplayNameText())
114 Возвращает FText::Format(LOCTEXT("MakeNodeTooltip", "Adds a node that create a  {StructName} from its members"), Args)
```

<a id="sym-748656"></a>

## UK2Node_MakeStateTreeReference::GetMenuCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 120 · function

```
FText UK2Node_MakeStateTreeReference::GetMenuCategory() const
```

AST · строки 120–124

```
122 Объявляет — static FText LocalCachedCategory = FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Struct);
123 Возвращает LocalCachedCategory
```

<a id="sym-748657"></a>

## UK2Node_MakeStateTreeReference::GetIconAndTint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 126 · function

```
FSlateIcon UK2Node_MakeStateTreeReference::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 126–130

```
128 Объявляет — static FSlateIcon LocalCachedIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.MakeStruct_16x");
129 Возвращает LocalCachedIcon
```

<a id="sym-748658"></a>

## UK2Node_MakeStateTreeReference::GetNodeTitleColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 132 · function

```
FLinearColor UK2Node_MakeStateTreeReference::GetNodeTitleColor() const
```

AST · строки 132–144

```
134 Объявляет — auto MakeTitleColor = []() -> FLinearColor { FEdGraphPinType PinType; PinType.PinCategory = UEdGraphSchema_K2::PC_Struct; PinType.PinSubCategoryObject = FStateTreeReference::StaticStruct(); return GetDefault<UE::StateTree::Editor::UEdGraphSchema_StateTree>()->GetPinTypeColor(PinType); };
142 Объявляет — static FLinearColor LocalCachedTitleColor = MakeTitleColor();
143 Возвращает LocalCachedTitleColor
```

<a id="sym-748659"></a>

## UK2Node_MakeStateTreeReference::GetNodeTitleColor::__anon7b5a55530302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 135 · function

```
FLinearColor UK2Node_MakeStateTreeReference::GetNodeTitleColor::__anon7b5a55530302()
```

Лямбда AST · строки 135–140

```
134 Захват лямбды — []
136 Объявляет — FEdGraphPinType PinType;
137 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
138 Записывает в PinType.PinSubCategoryObject значение FStateTreeReference::StaticStruct()
139 Возвращает GetDefault<UE::StateTree::Editor::UEdGraphSchema_StateTree>()->GetPinTypeColor(PinType)
```

<a id="sym-748660"></a>

## UK2Node_MakeStateTreeReference::AllocateDefaultPins

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 146 · function

```
void UK2Node_MakeStateTreeReference::AllocateDefaultPins()
```

AST · строки 146–160

```
148 Вызывает Super::AllocateDefaultPins()
150 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
151 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
152 Объявляет — UEdGraphPin* ReturnValuePin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, FStateTreeReference::StaticStruct(), UEdGraphSchema_K2::PN_ReturnValue);
153 Записывает в ReturnValuePin->PinFriendlyName значение FStateTreeReference::StaticStruct()->GetDisplayNameText()
155 Объявляет — UEdGraphPin* StateTreePin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, UStateTree::StaticClass(), UE::StateTreeEditor::Private::StateTreePinName);
156 Записывает в StateTreePin->bNotConnectable значение true
157 Записывает в StateTreePin->PinFriendlyName значение LOCTEXT("StateTreePinName", "State Tree")
159 Вызывает CreatePropertyPins()
```

<a id="sym-748661"></a>

## UK2Node_MakeStateTreeReference::CreatePropertyPins

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 162 · function

```
void UK2Node_MakeStateTreeReference::CreatePropertyPins()
```

AST · строки 162–184

```
164 Если (StateTree)
166   Объявляет — const FInstancedPropertyBag& Parameters = StateTree->GetDefaultParameters();
167   Если (Parameters.IsValid())
169     Объявляет — UScriptStruct* Struct = const_cast<UScriptStruct*>(Parameters.GetValue().GetScriptStruct());
170     Объявляет — FOptionalPinManager OptionalPinManager;
171     Вызывает OptionalPinManager.RebuildPropertyList(ShowPinForProperties, Struct)
172     Вызывает OptionalPinManager.CreateVisiblePins(ShowPinForProperties, Struct, EGPD_Input, this)
174     Перебор — for (UEdGraphPin* Pin : Pins)
176       Если (UE::StateTreeEditor::Private::IsPropertyPin(Pin))
179         Записывает в Pin->bDefaultValueIsIgnored значение true
```

<a id="sym-748662"></a>

## UK2Node_MakeStateTreeReference::DoPinsMatchForReconstruction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 186 · function

```
UK2Node::ERedirectType UK2Node_MakeStateTreeReference::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

AST · строки 186–196

```
188 Объявляет — ERedirectType Result = Super::DoPinsMatchForReconstruction(NewPin, NewPinIndex, OldPin, OldPinIndex);
190 Если (Result == ERedirectType_None && UE::StateTreeEditor::Private::DoRenamedPinsMatch(StateTree, NewPin, OldPin))
193   Записывает в Result значение ERedirectType_Name
195 Возвращает Result
```

<a id="sym-748663"></a>

## UK2Node_MakeStateTreeReference::PinDefaultValueChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 198 · function

```
void UK2Node_MakeStateTreeReference::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 198–206

```
200 Вызывает Super::PinDefaultValueChanged(Pin)
202 Если (Pin == FindPinChecked(UE::StateTreeEditor::Private::StateTreePinName))
204   Вызывает SetStateTree(GetStateTreeDefaultValue())
```

<a id="sym-748664"></a>

## UE::StateTreeEditor::Private::SMakeStateTreeRefeerenceNode::CreatePinWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 212 · function

```
TSharedPtr<SGraphPin> UE::StateTreeEditor::Private::SMakeStateTreeRefeerenceNode::CreatePinWidget(UEdGraphPin * Pin) const
```

AST · строки 212–220

```
214 Объявляет — TSharedPtr<SGraphPin> Result = SGraphNodeK2Default::CreatePinWidget(Pin);
215 Если (Pin->PinName == UE::StateTreeEditor::Private::StateTreePinName)
217   Вызывает Result->GetPinImageWidget()->SetVisibility(EVisibility::Hidden)
219 Возвращает Result
```

<a id="sym-748665"></a>

## UK2Node_MakeStateTreeReference::CreateVisualWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 224 · function

```
TSharedPtr<SGraphNode> UK2Node_MakeStateTreeReference::CreateVisualWidget()
```

Возвращает результат SNew с аргументами UE::StateTreeEditor::Private::SMakeStateTreeRefeerenceNode, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает SNew(UE::StateTreeEditor::Private::SMakeStateTreeRefeerenceNode, this)
```

<a id="sym-748666"></a>

## UK2Node_MakeStateTreeReference::PreloadRequiredAssets

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 229 · function

```
void UK2Node_MakeStateTreeReference::PreloadRequiredAssets()
```

AST · строки 229–238

```
231 Вызывает PreloadObject(FStateTreeReference::StaticStruct())
232 Если (StateTree)
234   Вызывает PreloadObject(StateTree)
237 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-748667"></a>

## UK2Node_MakeStateTreeReference::ValidateNodeDuringCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 240 · function

```
void UK2Node_MakeStateTreeReference::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 240–294

```
242 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
244 Объявляет — bool bTestExistingProperties = true;
245 Если (StateTree)
248   Объявляет — const FInstancedPropertyBag& Parameters = StateTree->GetDefaultParameters();
249   Если (Parameters.IsValid())
251     Записывает в bTestExistingProperties значение false
252     Объявляет — const UScriptStruct* Struct = Parameters.GetValue().GetScriptStruct();
253     Перебор — for (UEdGraphPin* Pin : Pins)
255       Если (UE::StateTreeEditor::Private::IsPropertyPin(Pin) && UE::StateTreeEditor::Private::CanUseProperty(Pin))
258         Объявляет — const FProperty* Property = Struct->FindPropertyByName(Pin->PinName);
259         Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = Parameters.FindPropertyDescByName(Pin->PinName);
260         Если (Property == nullptr || PropertyDesc == nullptr)
262           Объявляет — FFormatNamedArguments Args;
263           Вызывает Args.Add(TEXT("PropertyName"), FText::FromName(Pin->PinName))
264           Объявляет — const FText Error = FText::Format(LOCTEXT("CanNotFindProeprty_Error", "Can't find the property {PropertyName} in @@"), Args);
265           Вызывает MessageLog.Error(*Error.ToString(), this)
273   Объявляет — UEdGraphPin* ThisStateTreePin = FindPinChecked(UE::StateTreeEditor::Private::StateTreePinName);
274   Если (StateTree != ThisStateTreePin->DefaultObject)
276     Вызывает MessageLog.Error(*LOCTEXT("StateTreeMatchingError", "The State Tree asset does not match with the pin @@. Clear and set the State Tree pin.").ToString(), this)
282 Если (bTestExistingProperties)
284   Объявляет — const bool bHasProperty = Pins.ContainsByPredicate([](const UEdGraphPin* Pin) { return UE::StateTreeEditor::Private::IsPropertyPin(Pin) && UE::StateTreeEditor::Private::CanUseProperty(Pin); });
289   Если (bHasProperty)
291     Вызывает MessageLog.Error(*LOCTEXT("NoStateTree_Error", "No State Tree in @@").ToString(), this)
```

<a id="sym-748668"></a>

## UK2Node_MakeStateTreeReference::ValidateNodeDuringCompilation::__anon7b5a55530402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 285 · function

```
UK2Node_MakeStateTreeReference::ValidateNodeDuringCompilation::__anon7b5a55530402(const UEdGraphPin* Pin)
```

Лямбда AST · строки 285–288

```
284 Захват лямбды — []
286 Возвращает UE::StateTreeEditor::Private::IsPropertyPin(Pin) && UE::StateTreeEditor::Private::CanUseProperty(Pin)
```

<a id="sym-748669"></a>

## UK2Node_MakeStateTreeReference::GetMenuActions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 296 · function

```
void UK2Node_MakeStateTreeReference::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 296–305

```
298 Объявляет — UClass* Action = GetClass();
299 Если (ActionRegistrar.IsOpenForRegistration(Action))
301   Объявляет — UBlueprintNodeSpawner* MakeNodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
302   Вызывает check(MakeNodeSpawner != nullptr)
303   Вызывает ActionRegistrar.AddBlueprintAction(Action, MakeNodeSpawner)
```

<a id="sym-748670"></a>

## UK2Node_MakeStateTreeReference::SetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 307 · function

```
void UK2Node_MakeStateTreeReference::SetStateTree(UStateTree * InStateTree)
```

AST · строки 307–312

```
309 Записывает в StateTree значение InStateTree
310 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprint())
311 Вызывает ReconstructNode()
```

<a id="sym-748671"></a>

## UK2Node_MakeStateTreeReference::GetStateTreeDefaultValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 314 · function

```
UStateTree * UK2Node_MakeStateTreeReference::GetStateTreeDefaultValue() const
```

AST · строки 314–317

```
316 Возвращает Cast<UStateTree>(FindPinChecked(UE::StateTreeEditor::Private::StateTreePinName)->DefaultObject)
```

<a id="sym-748672"></a>

## UK2Node_MakeStateTreeReference::HandleStateTreeCompiled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 319 · function

```
void UK2Node_MakeStateTreeReference::HandleStateTreeCompiled(const UStateTree & InStateTree)
```

AST · строки 319–325

```
321 Если (&InStateTree == StateTree)
323   Вызывает SetStateTree(StateTree)
```

<a id="sym-748673"></a>

## UK2Node_MakeStateTreeReference::ExpandNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.cpp, строка 327 · function

```
void UK2Node_MakeStateTreeReference::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 327–418

```
329 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
331 Если (CompilerContext.bIsFullCompile)
333   Объявляет — const UEdGraphSchema_K2* K2Schema = CompilerContext.GetSchema();
339   Объявляет — UEdGraphPin* LastThen = nullptr;
340   Объявляет — UEdGraphPin* MakeStateTreeReferenceNodeResultPin = nullptr;
342   Объявляет — UK2Node_CallFunction* MakeStateTreeReferenceNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
343   Объявляет — UFunction* Function = UStateTreeFunctionLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UStateTreeFunctionLibrary, MakeStateTreeReference));
344   Вызывает MakeStateTreeReferenceNode->SetFromFunction(Function)
345   Вызывает MakeStateTreeReferenceNode->AllocateDefaultPins()
346   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(MakeStateTreeReferenceNode, SourceGraph)
348   Объявляет — UEdGraphPin* ThisStateTreePin = FindPinChecked(UE::StateTreeEditor::Private::StateTreePinName);
349   Объявляет — UEdGraphPin* NewStateTreePin = MakeStateTreeReferenceNode->FindPinChecked(FName("StateTree"));
350   Вызывает CompilerContext.MovePinLinksToIntermediate(*ThisStateTreePin, *NewStateTreePin)
353   Объявляет — UEdGraphPin* ThisResultPin = FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
354   Записывает в MakeStateTreeReferenceNodeResultPin значение MakeStateTreeReferenceNode->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue)
355   Вызывает CompilerContext.MovePinLinksToIntermediate(*ThisResultPin, *MakeStateTreeReferenceNodeResultPin)
358   Объявляет — UEdGraphPin* ThisExecPin = GetExecPin();
359   Объявляет — UEdGraphPin* NewExecPin = MakeStateTreeReferenceNode->GetExecPin();
360   Вызывает CompilerContext.MovePinLinksToIntermediate(*ThisExecPin, *NewExecPin)
363   Объявляет — UEdGraphPin* ThisThenPin = GetThenPin();
364   Объявляет — UEdGraphPin* NewThenPin = MakeStateTreeReferenceNode->GetThenPin();
365   Вызывает CompilerContext.MovePinLinksToIntermediate(*ThisThenPin, *NewThenPin)
366   Записывает в LastThen значение NewThenPin
370   Если (StateTree != nullptr)
373     Перебор — for (UEdGraphPin* Pin : Pins)
375       Если (UE::StateTreeEditor::Private::IsPropertyPin(Pin) && UE::StateTreeEditor::Private::CanUseProperty(Pin))
378         Объявляет — UK2Node_CallFunction* SetParametersPropertyNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
379         Объявляет — UFunction* Function = UStateTreeFunctionLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UStateTreeFunctionLibrary, K2_SetParametersProperty));
380         Вызывает SetParametersPropertyNode->SetFromFunction(Function)
381         Вызывает SetParametersPropertyNode->AllocateDefaultPins()
382         Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(SetParametersPropertyNode, SourceGraph)
385         Объявляет — UEdGraphPin* NewValuePin = SetParametersPropertyNode->FindPinChecked(FName("Reference"), EGPD_Input);
386         Вызывает ensure(K2Schema->TryCreateConnection(MakeStateTreeReferenceNodeResultPin, NewValuePin))
389         Объявляет — UEdGraphPin* NewValuePin = SetParametersPropertyNode->FindPinChecked(FName("PropertyID"), EGPD_Input);
391         Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = StateTree->GetDefaultParameters().FindPropertyDescByName(Pin->PinName);
392         Вызывает check(PropertyDesc)
394         Объявляет — FGuid Default;
395         Объявляет — FGuid TempValue = PropertyDesc->ID;
396         Вызывает TBaseStructure<FGuid>::Get()->ExportText(NewValuePin->DefaultValue, &TempValue, &Default, nullptr, PPF_None, nullptr)
399         Объявляет — UEdGraphPin* NewValuePin = SetParametersPropertyNode->FindPinChecked(FName("NewValue"), EGPD_Input);
400         Записывает в NewValuePin->PinType значение Pin->PinType
401         Вызывает CompilerContext.MovePinLinksToIntermediate(*Pin, *NewValuePin)
405         Объявляет — UEdGraphPin* NewThenPin = SetParametersPropertyNode->GetThenPin();
406         Вызывает CompilerContext.MovePinLinksToIntermediate(*LastThen, *NewThenPin)
409         Объявляет — UEdGraphPin* NewExecPin = SetParametersPropertyNode->GetExecPin();
410         Вызывает ensure(K2Schema->TryCreateConnection(LastThen, NewExecPin))
412         Записывает в LastThen значение SetParametersPropertyNode->GetThenPin()
417 Вызывает BreakAllNodeLinks()
```

<a id="sym-748674"></a>

## UK2Node_MakeStateTreeReference::UK2Node_MakeStateTreeReference

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 18 · prototype

```
UK2Node_MakeStateTreeReference::UK2Node_MakeStateTreeReference()
```

[Разбор связанной реализации](symbols-0749.md#sym-748650)

<a id="sym-748675"></a>

## UK2Node_MakeStateTreeReference::BeginDestroy

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 19 · prototype

```
void UK2Node_MakeStateTreeReference::BeginDestroy()
```

[Разбор связанной реализации](symbols-0749.md#sym-748651)

<a id="sym-748676"></a>

## UK2Node_MakeStateTreeReference::GetNodeTitle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 21 · prototype

```
FText UK2Node_MakeStateTreeReference::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748652)

<a id="sym-748677"></a>

## UK2Node_MakeStateTreeReference::GetTooltipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 22 · prototype

```
FText UK2Node_MakeStateTreeReference::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748654)

<a id="sym-748678"></a>

## UK2Node_MakeStateTreeReference::GetMenuCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 23 · prototype

```
FText UK2Node_MakeStateTreeReference::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748656)

<a id="sym-748679"></a>

## UK2Node_MakeStateTreeReference::GetIconAndTint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 24 · prototype

```
FSlateIcon UK2Node_MakeStateTreeReference::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748657)

<a id="sym-748680"></a>

## UK2Node_MakeStateTreeReference::GetNodeTitleColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 25 · prototype

```
FLinearColor UK2Node_MakeStateTreeReference::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748658)

<a id="sym-748681"></a>

## UK2Node_MakeStateTreeReference::AllocateDefaultPins

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 27 · prototype

```
void UK2Node_MakeStateTreeReference::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0749.md#sym-748660)

<a id="sym-748682"></a>

## UK2Node_MakeStateTreeReference::DoPinsMatchForReconstruction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 28 · prototype

```
ERedirectType UK2Node_MakeStateTreeReference::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748662)

<a id="sym-748683"></a>

## UK2Node_MakeStateTreeReference::PinDefaultValueChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 29 · prototype

```
void UK2Node_MakeStateTreeReference::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0749.md#sym-748663)

<a id="sym-748684"></a>

## UK2Node_MakeStateTreeReference::CreateVisualWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 30 · prototype

```
TSharedPtr<SGraphNode> UK2Node_MakeStateTreeReference::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0749.md#sym-748665)

<a id="sym-748685"></a>

## UK2Node_MakeStateTreeReference::PreloadRequiredAssets

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 32 · prototype

```
void UK2Node_MakeStateTreeReference::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0749.md#sym-748666)

<a id="sym-748686"></a>

## UK2Node_MakeStateTreeReference::ValidateNodeDuringCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 33 · prototype

```
void UK2Node_MakeStateTreeReference::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748667)

<a id="sym-748687"></a>

## UK2Node_MakeStateTreeReference::GetMenuActions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 34 · prototype

```
void UK2Node_MakeStateTreeReference::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748669)

<a id="sym-748688"></a>

## UK2Node_MakeStateTreeReference::ExpandNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 36 · prototype

```
void UK2Node_MakeStateTreeReference::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0749.md#sym-748673)

<a id="sym-748689"></a>

## UK2Node_MakeStateTreeReference::NodeCausesStructuralBlueprintChange

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 38 · function

```
bool UK2Node_MakeStateTreeReference::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-748690"></a>

## UK2Node_MakeStateTreeReference::IsNodePure

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 43 · function

```
bool UK2Node_MakeStateTreeReference::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-748691"></a>

## UK2Node_MakeStateTreeReference::DrawNodeAsVariable

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 48 · function

```
bool UK2Node_MakeStateTreeReference::DrawNodeAsVariable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-748692"></a>

## UK2Node_MakeStateTreeReference::CanSplitPin

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 53 · function

```
bool UK2Node_MakeStateTreeReference::CanSplitPin(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-748693"></a>

## UK2Node_MakeStateTreeReference::CreatePropertyPins

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 59 · prototype

```
void UK2Node_MakeStateTreeReference::CreatePropertyPins()
```

[Разбор связанной реализации](symbols-0749.md#sym-748661)

<a id="sym-748694"></a>

## UK2Node_MakeStateTreeReference::GetStateTreeDefaultValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 60 · prototype

```
UStateTree * UK2Node_MakeStateTreeReference::GetStateTreeDefaultValue() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748671)

<a id="sym-748695"></a>

## UK2Node_MakeStateTreeReference::SetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 61 · prototype

```
void UK2Node_MakeStateTreeReference::SetStateTree(UStateTree * InStateTree)
```

[Разбор связанной реализации](symbols-0749.md#sym-748670)

<a id="sym-748696"></a>

## UK2Node_MakeStateTreeReference::HandleStateTreeCompiled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/K2Node_StateTreeReference.h, строка 62 · prototype

```
void UK2Node_MakeStateTreeReference::HandleStateTreeCompiled(const UStateTree & StateTree)
```

[Разбор связанной реализации](symbols-0749.md#sym-748672)

<a id="sym-748697"></a>

## UE::StateTree::Diff::SDiffWidget::SDiffWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 26 · function

```
UE::StateTree::Diff::SDiffWidget::SDiffWidget()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-748698"></a>

## UE::StateTree::Diff::SDiffWidget::~SDiffWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 30 · function

```
UE::StateTree::Diff::SDiffWidget::~SDiffWidget()
```

AST · строки 30–36

```
32 Если (AssetEditorCloseHandle.IsValid())
34   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().Remove(AssetEditorCloseHandle)
```

<a id="sym-748699"></a>

## UE::StateTree::Diff::SDiffWidget::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 40 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::StateTree::Diff::SDiffWidget::Construct(const FArguments & InArgs)
```

AST · строки 40–178

```
42 Вызывает check(InArgs._OldAsset || InArgs._NewAsset)
43 Записывает в OldAssetPanel.StateTree значение TStrongObjectPtr(InArgs._OldAsset)
44 Записывает в NewAssetPanel.StateTree значение TStrongObjectPtr(InArgs._NewAsset)
45 Записывает в OldAssetPanel.RevisionInfo значение InArgs._OldRevision
46 Записывает в NewAssetPanel.RevisionInfo значение InArgs._NewRevision
50 Записывает в OldAssetPanel.bShowAssetName значение InArgs._ShowAssetNames
51 Записывает в NewAssetPanel.bShowAssetName значение InArgs._ShowAssetNames
53 Если (InArgs._ParentWindow.IsValid())
55   Записывает в WeakParentWindow значение InArgs._ParentWindow
57   Записывает в AssetEditorCloseHandle значение GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().AddSP(this, &SDiffWidget::HandleAssetEditorRequestClose)
60 Объявляет — FToolBarBuilder NavToolBarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
61 Вызывает NavToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SDiffWidget::PrevDiff), FCanExecuteAction::CreateSP(this, &SDiffWidget::HasPrevDiff)), NAME_None, LOCTEXT("PrevDiffLabel", "Prev"), LOCTEXT("PrevDiffTooltip", "Go to previous difference"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.PrevDiff"))
66 Вызывает NavToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SDiffWidget::NextDiff), FCanExecuteAction::CreateSP(this, &SDiffWidget::HasNextDiff)), NAME_None, LOCTEXT("NextDiffLabel", "Next"), LOCTEXT("NextDiffTooltip", "Go to next difference"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.NextDiff"))
72 Записывает в DifferencesTreeView значение DiffTreeView::CreateTreeView(&Differences)
74 Вызывает GenerateDifferencesList()
76 Объявляет — const auto TextBlock = [](const FText Text) -> TSharedRef<SWidget> { return SNew(SBox) .Padding(FMargin(4.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(Text) ]; };
90 Записывает в TopRevisionInfoWidget значение SNew(SSplitter) .Visibility(EVisibility::HitTestInvisible) + SSplitter::Slot() .Value(.2f) [ SNew(SBox) ] + SSplitter::Slot() .Value(.8f) [ SNew(SSplitter) .PhysicalSplitterHandleSize(10.0f) + SSplitter::Slot() .Value(.5f) [ TextBlock(DiffViewUtils::GetPanelLabel(OldAssetPanel.StateTree.Get(), OldAssetPanel.RevisionInfo, FText())) ] + SSplitter::Slot() .Value(.5f) [ TextBlock(DiffViewUtils::GetPanelLabel(NewAssetPanel.StateTree.Get(), NewAssetPanel.RevisionInfo, FText())) ] ]
115 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Docking.Tab", ".ContentAreaBrush")) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Top) [ TopRevisionInfoWidget.ToSharedRef() ] + SOverlay::Slot() [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) + SSplitter::Slot() .Value(.55f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() [ NavToolBarBuilder.MakeWidget() ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] ] + SVerticalBox::Slot() [ SNew(SSplitter) + SSplitter::Slot() .Value(.2f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ DifferencesTreeView.ToSharedRef() ] ] + SSplitter::Slot() .Value(.8f) [ StateTreePanel.Splitter.ToSharedRef() ] ] ] + SSplitter::Slot() .Value(.45f) [ SAssignNew(DetailsViewContents, SBox) ] ] ] ]
177 Вызывает SetDetailsDiff()
```

<a id="sym-748700"></a>

## UE::StateTree::Diff::SDiffWidget::Construct::__anon0ed6f86e0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 77 · function

```
TSharedRef<SWidget> UE::StateTree::Diff::SDiffWidget::Construct::__anon0ed6f86e0102(const FText Text)
```

Лямбда AST · строки 77–88

```
76 Захват лямбды — []
78 Возвращает SNew(SBox) .Padding(FMargin(4.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(Text) ]
```

<a id="sym-748701"></a>

## UE::StateTree::Diff::SDiffWidget::HandleAssetEditorRequestClose

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 182 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::StateTree::Diff::SDiffWidget::HandleAssetEditorRequestClose(UObject * Asset,const EAssetEditorCloseReason CloseReason)
```

AST · строки 182–199

```
184 Если (OldAssetPanel.StateTree.Get()== Asset || NewAssetPanel.StateTree.Get() == Asset || CloseReason == EAssetEditorCloseReason::CloseAllAssetEditors)
187   Вызывает SetVisibility(EVisibility::Collapsed)
189   Если (AssetEditorCloseHandle.IsValid())
191     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().Remove(AssetEditorCloseHandle)
194   Если (const TSharedPtr<SWindow> ParentWindow = WeakParentWindow.Pin())
196     Вызывает ParentWindow->RequestDestroyWindow()
```

<a id="sym-748702"></a>

## UE::StateTree::Diff::SDiffWidget::CreateDiffWindow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 201 · function

```
TSharedRef<SDiffWidget> UE::StateTree::Diff::SDiffWidget::CreateDiffWindow(const FText WindowTitle,TNotNull<const UStateTree * > OldStateTree,TNotNull<const UStateTree * > NewStateTree,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision)
```

AST · строки 201–233

```
205 Объявляет — const bool bIsSingleAsset = (NewStateTree->GetName() == OldStateTree->GetName());
207 Объявляет — const TSharedPtr<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2D(1000.f, 800.f));
211 Объявляет — TSharedRef<SDiffWidget> StateTreeDiff = SNew(SDiffWidget) .OldAsset(OldStateTree) .NewAsset(NewStateTree) .OldRevision(OldRevision) .NewRevision(NewRevision) .ShowAssetNames(!bIsSingleAsset) .ParentWindow(Window);
219 Вызывает Window->SetContent(StateTreeDiff)
222 Объявляет — const TSharedPtr<SWindow> ActiveModal = FSlateApplication::Get().GetActiveTopLevelWindow();
223 Если (ActiveModal.IsValid())
225   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), ActiveModal.ToSharedRef())
227 Иначе
229   Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef())
232 Возвращает StateTreeDiff
```

<a id="sym-748703"></a>

## UE::StateTree::Diff::SDiffWidget::CreateDiffWindow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 235 · function

```
TSharedRef<SDiffWidget> UE::StateTree::Diff::SDiffWidget::CreateDiffWindow(TNotNull<const UStateTree * > OldStateTree,TNotNull<const UStateTree * > NewStateTree,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision,const UClass * StateTreeClass)
```

AST · строки 235–253

```
241 Объявляет — const bool bIsSingleAsset = NewStateTree->GetFName() == OldStateTree->GetFName();
243 Объявляет — FText WindowTitle = FText::Format(LOCTEXT("NamelessStateTreeDiff", "{0} Diff (experimental)"), StateTreeClass->GetDisplayNameText());
245 Если (bIsSingleAsset)
248   Объявляет — const FString STName = NewStateTree->GetName();
249   Записывает в WindowTitle значение FText::Format(LOCTEXT("NamedStateTreeDiff", "{0} - {1} Diff (experimental)"), FText::FromString(STName), StateTreeClass->GetDisplayNameText())
252 Возвращает CreateDiffWindow(WindowTitle, OldStateTree, NewStateTree, OldRevision, NewRevision)
```

<a id="sym-748704"></a>

## UE::StateTree::Diff::SDiffWidget::NextDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 255 · function

```
void UE::StateTree::Diff::SDiffWidget::NextDiff() const
```

AST · строки 255–258

```
257 Вызывает DiffTreeView::HighlightNextDifference(DifferencesTreeView.ToSharedRef(), Differences, Differences)
```

<a id="sym-748705"></a>

## UE::StateTree::Diff::SDiffWidget::PrevDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 260 · function

```
void UE::StateTree::Diff::SDiffWidget::PrevDiff() const
```

AST · строки 260–263

```
262 Вызывает DiffTreeView::HighlightPrevDifference(DifferencesTreeView.ToSharedRef(), Differences, Differences)
```

<a id="sym-748706"></a>

## UE::StateTree::Diff::SDiffWidget::HasNextDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 265 · function

```
bool UE::StateTree::Diff::SDiffWidget::HasNextDiff() const
```

AST · строки 265–268

```
267 Возвращает DiffTreeView::HasNextDifference(DifferencesTreeView.ToSharedRef(), Differences)
```

<a id="sym-748707"></a>

## UE::StateTree::Diff::SDiffWidget::HasPrevDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 270 · function

```
bool UE::StateTree::Diff::SDiffWidget::HasPrevDiff() const
```

AST · строки 270–273

```
272 Возвращает DiffTreeView::HasPrevDifference(DifferencesTreeView.ToSharedRef(), Differences)
```

<a id="sym-748708"></a>

## UE::StateTree::Diff::SDiffWidget::GenerateDifferencesList

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 275 · function

```
void UE::StateTree::Diff::SDiffWidget::GenerateDifferencesList()
```

AST · строки 275–282

```
277 Вызывает Differences.Empty()
279 Вызывает GenerateDiffPanel()
281 Вызывает DifferencesTreeView->RebuildList()
```

<a id="sym-748709"></a>

## UE::StateTree::Diff::SDiffWidget::GenerateDiffPanel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 284 · function

```
void UE::StateTree::Diff::SDiffWidget::GenerateDiffPanel()
```

AST · строки 284–313

```
286 Объявляет — const UStateTree* OldStateTree = OldAssetPanel.StateTree.Get();
287 Объявляет — const UStateTree* NewStateTree = NewAssetPanel.StateTree.Get();
288 Записывает в StateTreePanel.DiffControl значение MakeShared<FDiffControl>( OldStateTree, NewStateTree, FOnDiffEntryFocused{})
292 Вызывает StateTreePanel.DiffControl->GenerateTreeEntries(Differences)
293 Вызывает StateTreePanel.DiffControl->GetOnStateDiffEntryFocused().AddSP(this, &SDiffWidget::HandleStateDiffEntryFocused)
295 Объявляет — TSharedPtr<SDiffSplitter> DiffSplitter = SNew(SDiffSplitter);
296 Если (OldAssetPanel.StateTree)
298   Вызывает DiffSplitter->AddSlot( SDiffSplitter::Slot() .Value(0.5f) .StateTreeView(StateTreePanel.DiffControl->GetDetailsWidget(OldStateTree)) .StateTree(OldStateTree))
304 Если (NewAssetPanel.StateTree)
306   Вызывает DiffSplitter->AddSlot( SDiffSplitter::Slot() .Value(0.5f) .StateTreeView(StateTreePanel.DiffControl->GetDetailsWidget(NewStateTree)) .StateTree(NewStateTree))
312 Записывает в StateTreePanel.Splitter значение DiffSplitter
```

<a id="sym-748710"></a>

## UE::StateTree::Diff::SDiffWidget::HandleStateDiffEntryFocused

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 315 · function

```
void UE::StateTree::Diff::SDiffWidget::HandleStateDiffEntryFocused(const FSingleDiffEntry & StateDiff)
```

AST · строки 315–396

```
317 Объявляет — const FStateSoftPath LeftStatePath = StateDiff.Identifier;
318 Объявляет — const FStateSoftPath RightStatePath = StateDiff.SecondaryIdentifier ? StateDiff.SecondaryIdentifier : StateDiff.Identifier;
319 Вызывает StateTreePanel.Splitter->HandleSelectionChanged(LeftStatePath, RightStatePath)
321 Объявляет — const UStateTree* OldStateTree = OldAssetPanel.StateTree.Get();
322 Объявляет — const UStateTree* NewStateTree = NewAssetPanel.StateTree.Get();
323 Объявляет — const UStateTreeState* OldState = OldStateTree != nullptr ? LeftStatePath.ResolvePath(OldStateTree) : nullptr;
324 Объявляет — const UStateTreeState* NewState = NewStateTree != nullptr ? RightStatePath.ResolvePath(NewStateTree) : nullptr;
327 Если (OldState && NewState)
329   Вызывает SetDetailsDiff(OldState, NewState)
333 Иначе
333   Если (!OldState && !NewState)
335     Вызывает SetDetailsDiff()
338   Иначе
341     Объявляет — const TSharedPtr<SBox> LeftWidget = SNew(SBox);
342     Объявляет — const TSharedPtr<SBox> RightWidget = SNew(SBox);
343     Если (OldState)
345       Объявляет — const FDetailsDiff DetailsDiff(OldState, true);
346       Вызывает LeftWidget->SetContent(DetailsDiff.DetailsWidget())
348     Если (NewState)
350       Объявляет — const FDetailsDiff DetailsDiff(NewState, false);
351       Вызывает RightWidget->SetContent(DetailsDiff.DetailsWidget())
354     Вызывает DetailsViewContents->SetContent( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Docking.Tab", ".ContentAreaBrush")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 2.0f) + SVerticalBox::Slot() [ SNew(SSplitter) + SSplitter::Slot() .Value(.2f) + SSplitter::Slot() .Value(.8f) [ SNew(SSplitter) .PhysicalSplitterHandleSize(5.f) + SSplitter::Slot() .Value(.5f) [ SNew(SBox) .Padding(15.f, 0.f, 15.f, 0.f) [ LeftWidget.ToSharedRef() ] ] + SSplitter::Slot() .Value(.5f) [ SNew(SBox) .Padding(15.f, 0.f, 15.f, 0.f) [ RightWidget.ToSharedRef() ] ] ] ] ] )
```

<a id="sym-748711"></a>

## UE::StateTree::Diff::SDiffWidget::SetDetailsDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 398 · function

```
void UE::StateTree::Diff::SDiffWidget::SetDetailsDiff(const UStateTreeState * OldState,const UStateTreeState * NewState)
```

AST · строки 398–439

```
400 Объявляет — const UObject* OldAsset = OldState ? OldState : OldAssetPanel.StateTree ? static_cast<const UObject*>(OldAssetPanel.StateTree->EditorData) : nullptr;
401 Объявляет — const UObject* NewAsset = NewState ? NewState : NewAssetPanel.StateTree ? static_cast<const UObject*>(NewAssetPanel.StateTree->EditorData) : nullptr;
403 Если (const bool bIsState = OldState || NewState)
405   Вызывает StateBindingDiffs.Reset(StateTreePanel.DiffControl->GetBindingDifferences().Num())
406   Перебор — for (const FSingleDiffEntry& BindingDiff : StateTreePanel.DiffControl->GetBindingDifferences())
408     Объявляет — const UStateTree* OldStateTree = OldAssetPanel.StateTree.Get();
409     Объявляет — const UStateTree* NewStateTree = NewAssetPanel.StateTree.Get();
410     Если (OldStateTree != nullptr && NewStateTree != nullptr && BindingDiff.Identifier.ResolvePath(OldStateTree) == OldState && BindingDiff.SecondaryIdentifier.ResolvePath(NewStateTree) == NewState)
415       Вызывает StateBindingDiffs.Push(BindingDiff)
419 Иначе
421   Вызывает StateBindingDiffs.Reset()
424 Объявляет — TArray<FSingleObjectDiffEntry> Entries;
425 Объявляет — const TSharedRef<SDetailsDiff> DetailsDiff = SNew(SDetailsDiff) .OldAsset(OldAsset) .NewAsset(NewAsset) .OldRevision(OldAssetPanel.RevisionInfo) .NewRevision(NewAssetPanel.RevisionInfo) .ShowAssetNames(false) .OnCustomizeDetailsWidget_Static(&SDiffWidget::AddStateTreeExtensionToDetailsView) .OnGenerateCustomDiffEntries(this, &SDiffWidget::AddBindingDiffToDiffEntries) .OnOrganizeDiffEntries_Static(&SDiffWidget::OrganizeDiffEntries, OldState, NewState) .OnGenerateCustomDiffEntryWidget_Static(&SDiffWidget::GenerateCustomDiffEntryWidget, OldState, NewState) .RowHighlightColor_Static(&SDiffWidget::GetRowHighlightColor) .ShouldHighlightRow(this, &SDiffWidget::ShouldHighlightRow);
438 Вызывает DetailsViewContents->SetContent(DetailsDiff)
```

<a id="sym-748712"></a>

## UE::StateTree::Diff::SDiffWidget::AddBindingDiffToDiffEntries

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 441 · function

```
void UE::StateTree::Diff::SDiffWidget::AddBindingDiffToDiffEntries(TArray<FSingleObjectDiffEntry> & OutEntries)
```

AST · строки 441–463

```
443 Вызывает OutEntries.Reserve(StateBindingDiffs.Num())
445 Перебор — for (const FSingleDiffEntry& BindingDiff : StateBindingDiffs)
447   Объявляет — EPropertyDiffType::Type DiffType = EPropertyDiffType::Invalid;
448   Выбор ветви — switch (BindingDiff.DiffType)
450     Ветка EStateDiffType::BindingAddedToA
451     Ветка EStateDiffType::BindingAddedToB
452     Ветка EStateDiffType::BindingChanged
453       Записывает в DiffType значение EPropertyDiffType::PropertyValueChanged
454       Выходит из ближайшего цикла или switch — break;
457   Если (DiffType != EPropertyDiffType::Invalid)
459     Объявляет — FSingleObjectDiffEntry Entry(BindingDiff.BindingPath, DiffType);
460     Вызывает OutEntries.Add(Entry)
```

<a id="sym-748713"></a>

## UE::StateTree::Diff::SDiffWidget::OrganizeDiffEntries

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 465 · function

```
void UE::StateTree::Diff::SDiffWidget::OrganizeDiffEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutDiffTreeEntries,const TArray<FSingleObjectDiffEntry> & DiffEntries,TFunctionRef<TSharedPtr<FBlueprintDifferenceTreeEntry> (const FSingleObjectDiffEntry &)> GenerateDiffTreeEntry,TFunctionRef<TSharedPtr<FBlueprintDifferenceTreeEntry> (FText &)> GenerateCategoryEntry,const UStateTreeState * OldState,const UStateTreeState * NewState)
```

AST · строки 465–584

```
471 Объявляет — static FText RightRevision = LOCTEXT("NewRevisionIdentifier", "Right Revision");
472 Объявляет — static FText StateText = LOCTEXT("StateText", "State");
473 Объявляет — static FText ParameterText = LOCTEXT("ParametersText", "Parameters");
474 Объявляет — static FText ConditionText = LOCTEXT("EnterConditionsText", "Enter Conditions");
475 Объявляет — static FText TaskText = LOCTEXT("TasksText", "Tasks");
476 Объявляет — static FText TransitionText = LOCTEXT("TransitionsText", "Transitions");
477 Объявляет — static FText ConsiderationText = LOCTEXT("ConsiderationText", "Utility");
479 Объявляет — TSet<int32> ConditionIndices;
480 Объявляет — TSet<int32> TaskIndices;
481 Объявляет — TSet<int32> TransitionIndices;
482 Объявляет — TSet<int32> ConsiderationIndices;
483 Объявляет — TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> ParametersEntries;
484 Объявляет — TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> ConditionEntries;
485 Объявляет — TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> TaskEntries;
486 Объявляет — TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> TransitionEntries;
487 Объявляет — TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> ConsiderationEntries;
488 Объявляет — TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> StateEntries;
490 Объявляет — TArray<FSingleObjectDiffEntry> SortedEntries = DiffEntries;
491 Вызывает SortedEntries.Sort([](const FSingleObjectDiffEntry& A, const FSingleObjectDiffEntry& B) { return A.Identifier.TryReadIndex(0) < B.Identifier.TryReadIndex(0); })
496 Перебор — for (const FSingleObjectDiffEntry& Difference : SortedEntries)
498   Объявляет — constexpr int32 PropertyCountFromRoot = 2;
499   Объявляет — FSingleObjectDiffEntry SimplifiedEntry(Difference.Identifier.GetRootProperty(PropertyCountFromRoot), Difference.DiffType);
500   Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Entry = GenerateDiffTreeEntry(SimplifiedEntry);
501   Если (Difference.Identifier.IsSubPropertyMatch(ConditionName))
503     Объявляет — const int32 Index = Difference.Identifier.TryReadIndex(0);
504     Если (!ConditionIndices.Contains(Index))
506       Вызывает ConditionIndices.Add(Index)
507       Вызывает ConditionEntries.Add(Entry)
510   Иначе
510     Если (Difference.Identifier.IsSubPropertyMatch(TaskName))
512       Объявляет — const int32 Index = Difference.Identifier.TryReadIndex(0);
513       Если (!TaskIndices.Contains(Index))
515         Вызывает TaskIndices.Add(Index)
516         Вызывает TaskEntries.Add(Entry)
519     Иначе
519       Если (Difference.Identifier.IsSubPropertyMatch(TransitionName))
521         Объявляет — const int32 Index = Difference.Identifier.TryReadIndex(0);
522         Если (!TransitionIndices.Contains(Index))
524           Вызывает TransitionIndices.Add(Index)
525           Вызывает TransitionEntries.Add(Entry)
528       Иначе
528         Если (Difference.Identifier.IsSubPropertyMatch(ConsiderationName))
530           Объявляет — const int32 Index = Difference.Identifier.TryReadIndex(0);
531           Если (!ConsiderationIndices.Contains(Index))
533             Вызывает ConsiderationIndices.Add(Index)
534             Вызывает ConsiderationEntries.Add(Entry)
537         Иначе
537           Если (Difference.Identifier.IsSubPropertyMatch(ParameterName))
540             Вызывает ParametersEntries.Add(GenerateDiffTreeEntry(Difference))
542           Иначе
544             Вызывает StateEntries.Add(Entry)
548 Вызывает OutDiffTreeEntries.Append(StateEntries)
550 Если (ParametersEntries.Num() > 0)
552   Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> ParametersEntry = GenerateCategoryEntry(ParameterText);
553   Записывает в ParametersEntry->Children значение ParametersEntries
554   Вызывает OutDiffTreeEntries.Push(ParametersEntry)
557 Если (ConditionEntries.Num() > 0)
559   Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> ConditionEntry = GenerateCategoryEntry(ConditionText);
560   Записывает в ConditionEntry->Children значение ConditionEntries
561   Вызывает OutDiffTreeEntries.Push(ConditionEntry)
564 Если (ConsiderationEntries.Num() > 0)
566   Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> ConsiderationEntry = GenerateCategoryEntry(ConsiderationText);
567   Записывает в ConsiderationEntry->Children значение ConsiderationEntries
568   Вызывает OutDiffTreeEntries.Push(ConsiderationEntry)
571 Если (TaskEntries.Num() > 0)
573   Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> TaskEntry = GenerateCategoryEntry(TaskText);
574   Записывает в TaskEntry->Children значение TaskEntries
575   Вызывает OutDiffTreeEntries.Push(TaskEntry)
578 Если (TransitionEntries.Num() > 0)
580   Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> TransitionEntry = GenerateCategoryEntry(TransitionText);
581   Записывает в TransitionEntry->Children значение TransitionEntries
582   Вызывает OutDiffTreeEntries.Push(TransitionEntry)
```

<a id="sym-748714"></a>

## UE::StateTree::Diff::SDiffWidget::OrganizeDiffEntries::__anon0ed6f86e0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 492 · function

```
UE::StateTree::Diff::SDiffWidget::OrganizeDiffEntries::__anon0ed6f86e0202(const FSingleObjectDiffEntry& A, const FSingleObjectDiffEntry& B)
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — []
493 Возвращает A.Identifier.TryReadIndex(0) < B.Identifier.TryReadIndex(0)
```

<a id="sym-748715"></a>

## UE::StateTree::Diff::SDiffWidget::GenerateCustomDiffEntryWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 586 · function

```
TSharedRef<SWidget> UE::StateTree::Diff::SDiffWidget::GenerateCustomDiffEntryWidget(const FSingleObjectDiffEntry & DiffEntry,FText &,const UStateTreeState * OldState,const UStateTreeState * NewState)
```

AST · строки 586–618

```
588 Объявляет — const UStateTreeState* SourceState = DiffEntry.DiffType == EPropertyDiffType::PropertyAddedToB ? NewState : OldState;
589 Объявляет — FText PropertyName = FText::FromString(DiffEntry.Identifier.ToDisplayName());
590 Если (DiffEntry.Identifier.IsSubPropertyMatch(ConditionName))
592   Объявляет — const int32 ConditionIndex = DiffEntry.Identifier.TryReadIndex(0);
593   Объявляет — const FStateTreeEditorNode& ConditionEntry = SourceState->EnterConditions[ConditionIndex];
594   Записывает в PropertyName значение FText::Format(FText::FromString(TEXT("[{0}]")), FText::FromName(ConditionEntry.GetName()))
596 Иначе
596   Если (DiffEntry.Identifier.IsSubPropertyMatch(TaskName))
598     Объявляет — const int32 TaskIndex = DiffEntry.Identifier.TryReadIndex(0);
599     Объявляет — const FStateTreeEditorNode& TaskEntry = SourceState->Tasks[TaskIndex];
600     Записывает в PropertyName значение FText::Format(FText::FromString(TEXT("[{0}]")), FText::FromName(TaskEntry.GetName()))
602   Иначе
602     Если (DiffEntry.Identifier.IsSubPropertyMatch(ConsiderationName))
604       Объявляет — const int32 ConsiderationIndex = DiffEntry.Identifier.TryReadIndex(0);
605       Объявляет — const FStateTreeEditorNode& ConsiderationEntry = SourceState->Considerations[ConsiderationIndex];
606       Записывает в PropertyName значение FText::Format(FText::FromString(TEXT("[{0}]")), FText::FromName(ConsiderationEntry.GetName()))
608     Иначе
608       Если (DiffEntry.Identifier.IsSubPropertyMatch(ParameterName))
610         Объявляет — constexpr int32 NumberOfPathElements = 1;
611         Записывает в PropertyName значение FText::Format(FText::FromString(TEXT("[{0}]")), FText::FromString(DiffEntry.Identifier.ToDisplayName(NumberOfPathElements)))
614 Возвращает SNew(STextBlock) .Text(GetStateDiffMessage(DiffEntry, PropertyName)) .ToolTipText(GetStateDiffMessage(DiffEntry, PropertyName)) .ColorAndOpacity(GetStateDiffMessageColor(DiffEntry))
```

<a id="sym-748716"></a>

## UE::StateTree::Diff::SDiffWidget::ShouldHighlightRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 620 · function

```
bool UE::StateTree::Diff::SDiffWidget::ShouldHighlightRow(const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType> & DiffNode)
```

AST · строки 620–642

```
622 Если (DiffNode->DiffResult != ETreeDiffResult::Identical)
624   Возвращает true
627 Объявляет — TSharedPtr<FDetailTreeNode> DetailNode = DiffNode->ValueA.Pin();
628 Записывает в DetailNode значение DetailNode ? DetailNode : DiffNode->ValueB.Pin()
629 Объявляет — const FPropertySoftPath PropertySoftPath(DetailNode->GetPropertyPath());
630 Если (PropertySoftPath.ToDisplayName().Len() == 0)
632   Возвращает false
635 Если (StateBindingDiffs.Num() > 0)
637   Объявляет — const FSingleDiffEntry& BindingDiff = StateBindingDiffs[0];
638   Возвращает BindingDiff.BindingPath.IsSubPropertyMatch(PropertySoftPath) || BindingDiff.BindingPath == PropertySoftPath
641 Возвращает false
```

<a id="sym-748717"></a>

## UE::StateTree::Diff::SDiffWidget::GetRowHighlightColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 644 · function

```
FLinearColor UE::StateTree::Diff::SDiffWidget::GetRowHighlightColor(const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType> & DiffNode)
```

AST · строки 644–655

```
646 Выбор ветви — switch (DiffNode->DiffResult)
648   Ветка ETreeDiffResult::MissingFromTree1
649     Возвращает FStateTreeEditorStyle::Get().GetSlateColor("Colors.Diff.MissingFromTree1").GetSpecifiedColor()
650   Ветка ETreeDiffResult::MissingFromTree2
651     Возвращает FStateTreeEditorStyle::Get().GetSlateColor("Colors.Diff.MissingFromTree2").GetSpecifiedColor()
652   Ветка default
653     Возвращает FStateTreeEditorStyle::Get().GetSlateColor("Colors.Diff.Changed").GetSpecifiedColor()
```

<a id="sym-748718"></a>

## UE::StateTree::Diff::SDiffWidget::AddStateTreeExtensionToDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.cpp, строка 657 · function

```
void UE::StateTree::Diff::SDiffWidget::AddStateTreeExtensionToDetailsView(const TSharedRef<IDetailsView> & DetailsView)
```

AST · строки 657–660

```
659 Вызывает DetailsView->SetExtensionHandler(MakeShared<FStateTreeBindingExtension>().ToSharedPtr())
```

<a id="sym-748719"></a>

## UE::StateTree::Diff::SDiffWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 49 · function

```
UE::StateTree::Diff::SDiffWidget::SLATE_BEGIN_ARGS(SDiffWidget)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-748720"></a>

## UE::StateTree::Diff::SDiffWidget::SLATE_ARGUMENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 50 · prototype

```
UE::StateTree::Diff::SDiffWidget::SLATE_ARGUMENT(const UStateTree *,OldAsset)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-748721"></a>

## UE::StateTree::Diff::SDiffWidget::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 59 · prototype

```
UE_API void UE::StateTree::Diff::SDiffWidget::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-748722"></a>

## UE::StateTree::Diff::SDiffWidget::~SDiffWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 60 · prototype

```
UE_API UE::StateTree::Diff::SDiffWidget::~SDiffWidget()
```

[Разбор связанной реализации](symbols-0749.md#sym-748698)

<a id="sym-748723"></a>

## UE::StateTree::Diff::SDiffWidget::CreateDiffWindow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 63 · prototype

```
UE_API TSharedRef<SDiffWidget> UE::StateTree::Diff::SDiffWidget::CreateDiffWindow(FText WindowTitle,TNotNull<const UStateTree * > OldStateTree,TNotNull<const UStateTree * > NewStateTree,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision)
```

[Разбор связанной реализации](symbols-0749.md#sym-748702)

Комментарий исходника

```
Helper function to create a window that holds a diff widget
```

<a id="sym-748724"></a>

## UE::StateTree::Diff::SDiffWidget::CreateDiffWindow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 66 · prototype

```
UE_API TSharedRef<SDiffWidget> UE::StateTree::Diff::SDiffWidget::CreateDiffWindow(TNotNull<const UStateTree * > OldStateTree,TNotNull<const UStateTree * > NewStateTree,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision,const UClass * StateTreeClass)
```

[Разбор связанной реализации](symbols-0749.md#sym-748703)

Комментарий исходника

```
Helper function to create a window that holds a diff widget (default window title)
```

<a id="sym-748725"></a>

## UE::StateTree::Diff::SDiffWidget::NextDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 70 · prototype

```
UE_API void UE::StateTree::Diff::SDiffWidget::NextDiff() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748704)

Комментарий исходника

```
Called when user clicks button to go to next difference
```

<a id="sym-748726"></a>

## UE::StateTree::Diff::SDiffWidget::PrevDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 73 · prototype

```
UE_API void UE::StateTree::Diff::SDiffWidget::PrevDiff() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748705)

Комментарий исходника

```
Called when user clicks button to go to prev difference
```

<a id="sym-748727"></a>

## UE::StateTree::Diff::SDiffWidget::HasNextDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 76 · prototype

```
UE_API bool UE::StateTree::Diff::SDiffWidget::HasNextDiff() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748706)

Комментарий исходника

```
Called to determine whether we have a list of differences to cycle through
```

<a id="sym-748728"></a>

## UE::StateTree::Diff::SDiffWidget::HasPrevDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 77 · prototype

```
UE_API bool UE::StateTree::Diff::SDiffWidget::HasPrevDiff() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748707)

<a id="sym-748729"></a>

## UE::StateTree::Diff::SDiffWidget::GenerateDifferencesList

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 80 · prototype

```
UE_API void UE::StateTree::Diff::SDiffWidget::GenerateDifferencesList()
```

[Разбор связанной реализации](symbols-0749.md#sym-748708)

Комментарий исходника

```
Function used to generate the list of differences and the widgets needed to calculate that list
```

<a id="sym-748730"></a>

## UE::StateTree::Diff::SDiffWidget::HandleAssetEditorRequestClose

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 83 · prototype

```
UE_API void UE::StateTree::Diff::SDiffWidget::HandleAssetEditorRequestClose(UObject * Asset,EAssetEditorCloseReason CloseReason)
```

Комментарий исходника

```
Called when editor may need to be closed
```

<a id="sym-748731"></a>

## UE::StateTree::Diff::SDiffWidget::GenerateDiffPanel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 91 · prototype

```
UE_API void UE::StateTree::Diff::SDiffWidget::GenerateDiffPanel()
```

[Разбор связанной реализации](symbols-0749.md#sym-748709)

<a id="sym-748732"></a>

## UE::StateTree::Diff::SDiffWidget::HandleStateDiffEntryFocused

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 93 · prototype

```
UE_API void UE::StateTree::Diff::SDiffWidget::HandleStateDiffEntryFocused(const FSingleDiffEntry & StateDiff)
```

[Разбор связанной реализации](symbols-0749.md#sym-748710)

<a id="sym-748733"></a>

## UE::StateTree::Diff::SDiffWidget::SetDetailsDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 95 · prototype

```
UE_API void UE::StateTree::Diff::SDiffWidget::SetDetailsDiff(const UStateTreeState * OldState=nullptr,const UStateTreeState * NewState=nullptr)
```

[Разбор связанной реализации](symbols-0749.md#sym-748711)

<a id="sym-748734"></a>

## UE::StateTree::Diff::SDiffWidget::AddStateTreeExtensionToDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 97 · prototype

```
UE_API void UE::StateTree::Diff::SDiffWidget::AddStateTreeExtensionToDetailsView(const TSharedRef<IDetailsView> & DetailsView)
```

[Разбор связанной реализации](symbols-0749.md#sym-748718)

<a id="sym-748735"></a>

## UE::StateTree::Diff::SDiffWidget::AddBindingDiffToDiffEntries

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 99 · prototype

```
UE_API void UE::StateTree::Diff::SDiffWidget::AddBindingDiffToDiffEntries(TArray<FSingleObjectDiffEntry> & OutEntries)
```

[Разбор связанной реализации](symbols-0749.md#sym-748712)

<a id="sym-748736"></a>

## UE::StateTree::Diff::SDiffWidget::GenerateCustomDiffEntryWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 101 · prototype

```
UE_API TSharedRef<SWidget> UE::StateTree::Diff::SDiffWidget::GenerateCustomDiffEntryWidget(const FSingleObjectDiffEntry & DiffEntry,FText & ObjectName,const UStateTreeState * OldState,const UStateTreeState * NewState)
```

[Разбор связанной реализации](symbols-0749.md#sym-748715)

<a id="sym-748737"></a>

## UE::StateTree::Diff::SDiffWidget::OrganizeDiffEntries

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 103 · prototype

```
UE_API void UE::StateTree::Diff::SDiffWidget::OrganizeDiffEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutDiffTreeEntries,const TArray<FSingleObjectDiffEntry> & DiffEntries,TFunctionRef<TSharedPtr<FBlueprintDifferenceTreeEntry> (const FSingleObjectDiffEntry &)> GenerateDiffTreeEntry,TFunctionRef<TSharedPtr<FBlueprintDifferenceTreeEntry> (FText &)> GenerateCategoryEntry,const UStateTreeState * OldState,const UStateTreeState * NewState)
```

[Разбор связанной реализации](symbols-0749.md#sym-748713)

<a id="sym-748738"></a>

## UE::StateTree::Diff::SDiffWidget::ShouldHighlightRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 108 · prototype

```
UE_API bool UE::StateTree::Diff::SDiffWidget::ShouldHighlightRow(const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType> & DiffNode)
```

[Разбор связанной реализации](symbols-0749.md#sym-748716)

<a id="sym-748739"></a>

## UE::StateTree::Diff::SDiffWidget::GetRowHighlightColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeDiff.h, строка 110 · prototype

```
UE_API FLinearColor UE::StateTree::Diff::SDiffWidget::GetRowHighlightColor(const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType> & DiffNode)
```

[Разбор связанной реализации](symbols-0749.md#sym-748717)

<a id="sym-748740"></a>

## SStateTreeExpanderArrow::SStateTreeExpanderArrow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.cpp, строка 9 · function

```
SStateTreeExpanderArrow::SStateTreeExpanderArrow()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-748741"></a>

## SStateTreeExpanderArrow::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.cpp, строка 13 · function

```
void SStateTreeExpanderArrow::Construct(const FArguments & InArgs,const TSharedPtr<class ITableRow> & TableRow)
```

AST · строки 13–43

```
15 Записывает в OwnerRowPtr значение TableRow
16 Записывает в IndentAmount значение InArgs._IndentAmount
17 Записывает в BaseIndentLevel значение InArgs._BaseIndentLevel
18 Записывает в StyleSet значение InArgs._StyleSet
20 Записывает в WireColor значение InArgs._WireColorAndOpacity
21 Записывает в ImageSize значение InArgs._ImageSize
22 Записывает в ImagePadding значение InArgs._ImagePadding
24 Операция — this->ChildSlot [ SAssignNew(ExpanderArrow, SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .Visibility(this, &SStateTreeExpanderArrow::GetExpanderVisibility) .ClickMethod(EButtonClickMethod::MouseDown ) .OnClicked(this, &SStateTreeExpanderArrow::OnArrowClicked) .ForegroundColor(FLinearColor(1,1,1,0.75f)) .IsFocusable(false) .ContentPadding(TAttribute<FMargin>( this, &SStateTreeExpanderArrow::GetExpanderPadding )) //FMargin(0)) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SImage) .DesiredSizeOverride(FVector2D(InArgs._ImageSize)) .Image(this, &SStateTreeExpanderArrow::GetExpanderImage) .ColorAndOpacity(FLinearColor(1,1,1,0.5f)) ] ]
```

<a id="sym-748742"></a>

## SStateTreeExpanderArrow::OnPaint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.cpp, строка 45 · function

```
int32 SStateTreeExpanderArrow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 45–147

```
47 Объявляет — static constexpr float WireThickness = 2.0f;
48 Объявляет — static constexpr float HalfWireThickness = WireThickness / 2.0f;
63 Объявляет — const float Indent = IndentAmount;
64 Объявляет — const FSlateBrush* VerticalBarBrush = FAppStyle::GetBrush("WhiteBrush");
64 Операция — ;
66 Объявляет — const float OffsetX = ImageSize.Y * 0.5f + ImagePadding.Left;
66 Операция — ;
67 Объявляет — const float VerticalWireLoc = ImageSize.Y * 0.5f + ImagePadding.Top;
69 Если (VerticalBarBrush != nullptr)
71   Объявляет — const TSharedPtr<ITableRow> OwnerRow = OwnerRowPtr.Pin();
72   Объявляет — const FLinearColor WireTint = WireColor.GetSpecifiedColor();
75   Объявляет — const TBitArray<>& NeedsWireByLevel = OwnerRow->GetWiresNeededByDepth();
76   Объявляет — const int32 NumLevels = NeedsWireByLevel.Num();
77   Цикл — for (int32 Level = 1; Level < NumLevels; Level++)
79     Объявляет — const float CurrentIndent = Indent * static_cast<float>(Level - 1);
81     Если (NeedsWireByLevel[Level])
83       Объявляет — const FVector2f Offset(CurrentIndent + OffsetX, 0);
84       Объявляет — const FVector2f Size(WireThickness, AllottedGeometry.Size.Y);
85       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(Size, FSlateLayoutTransform(Offset)), VerticalBarBrush, ESlateDrawEffect::None, WireTint )
97   Если (OwnerRow->IsLastChild())
99     Объявляет — const float CurrentIndent = Indent * static_cast<float>(NumLevels - 2);
100     Объявляет — const FVector2f Offset(CurrentIndent + OffsetX, 0);
101     Объявляет — const FVector2f Size(WireThickness, VerticalWireLoc + HalfWireThickness);
102     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(Size, FSlateLayoutTransform(Offset)), VerticalBarBrush, ESlateDrawEffect::None, WireTint )
113   Если (OwnerRow->IsItemExpanded() && OwnerRow->DoesItemHaveChildren())
115     Объявляет — const float CurrentIndent = Indent * static_cast<float>(NumLevels - 1);
116     Объявляет — const FVector2f Offset(CurrentIndent + OffsetX, ImageSize.Y + ImagePadding.Top);
117     Объявляет — const FVector2f Size(WireThickness, (AllottedGeometry.Size.Y - (ImageSize.Y + ImagePadding.Top)));
118     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(Size, FSlateLayoutTransform(Offset)), VerticalBarBrush, ESlateDrawEffect::None, WireTint )
129   Если (NumLevels > 1)
131     Объявляет — const float HorizontalWireStart = static_cast<float>(NumLevels - 2) * Indent + OffsetX;
132     Объявляет — const float HorizontalWireEnd = static_cast<float>(NumLevels - 1) * Indent + ImagePadding.Left - WireThickness + (OwnerRow->DoesItemHaveChildren() ? 0.0f : ImageSize.X);
133     Объявляет — const FVector2f Offset(HorizontalWireStart + WireThickness, VerticalWireLoc - WireThickness * 0.5f);
134     Объявляет — const FVector2f Size(HorizontalWireEnd - HorizontalWireStart, WireThickness);
135     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(Size, FSlateLayoutTransform(Offset)), VerticalBarBrush, ESlateDrawEffect::None, WireTint )
146 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId + 1, InWidgetStyle, bParentEnabled)
```

<a id="sym-748743"></a>

## SStateTreeExpanderArrow::OnArrowClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.cpp, строка 150 · function

```
FReply SStateTreeExpanderArrow::OnArrowClicked()
```

AST · строки 150–164

```
153 Объявляет — const FModifierKeysState ModKeyState = FSlateApplication::Get().GetModifierKeys();
154 Если (ModKeyState.IsShiftDown())
156   Вызывает OwnerRowPtr.Pin()->Private_OnExpanderArrowShiftClicked()
158 Иначе
160   Вызывает OwnerRowPtr.Pin()->ToggleExpansion()
163 Возвращает FReply::Handled()
```

<a id="sym-748744"></a>

## SStateTreeExpanderArrow::GetExpanderVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.cpp, строка 167 · function

```
EVisibility SStateTreeExpanderArrow::GetExpanderVisibility() const
```

AST · строки 167–170

```
169 Возвращает OwnerRowPtr.Pin()->DoesItemHaveChildren() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-748745"></a>

## SStateTreeExpanderArrow::GetExpanderImage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.cpp, строка 173 · function

```
const FSlateBrush * SStateTreeExpanderArrow::GetExpanderImage() const
```

AST · строки 173–206

```
175 Объявляет — const bool bIsItemExpanded = OwnerRowPtr.Pin()->IsItemExpanded();
177 Объявляет — FName ResourceName;
178 Если (bIsItemExpanded)
180   Если ( ExpanderArrow->IsHovered() )
182     Объявляет — static FName ExpandedHoveredName = "TreeArrow_Expanded_Hovered";
183     Записывает в ResourceName значение ExpandedHoveredName
185   Иначе
187     Объявляет — static FName ExpandedName = "TreeArrow_Expanded";
188     Записывает в ResourceName значение ExpandedName
191 Иначе
193   Если ( ExpanderArrow->IsHovered() )
195     Объявляет — static FName CollapsedHoveredName = "TreeArrow_Collapsed_Hovered";
196     Записывает в ResourceName значение CollapsedHoveredName
198   Иначе
200     Объявляет — static FName CollapsedName = "TreeArrow_Collapsed";
201     Записывает в ResourceName значение CollapsedName
205 Возвращает StyleSet->GetBrush(ResourceName)
```

<a id="sym-748746"></a>

## SStateTreeExpanderArrow::GetExpanderPadding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.cpp, строка 209 · function

```
FMargin SStateTreeExpanderArrow::GetExpanderPadding() const
```

AST · строки 209–215

```
211 Объявляет — const int32 NestingDepth = FMath::Max(0, OwnerRowPtr.Pin()->GetIndentLevel() - BaseIndentLevel);
212 Объявляет — FMargin Padding = ImagePadding;
213 Обновляет Padding.Left операцией += с static_cast<float>(NestingDepth) * IndentAmount
214 Возвращает Padding
```

<a id="sym-748747"></a>

## SStateTreeExpanderArrow::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.h, строка 24 · function

```
SStateTreeExpanderArrow::SLATE_BEGIN_ARGS(SStateTreeExpanderArrow)
```

AST · строки 24–31

```
25 Инициализирует — : _StyleSet(&FCoreStyle::Get()) , _IndentAmount(10) , _BaseIndentLevel(0) , _Image(nullptr) , _ImageSize(16.f, 16.f) , _ImagePadding(FMargin())
31 Пустое тело функции.
```

<a id="sym-748748"></a>

## SStateTreeExpanderArrow::SLATE_ARGUMENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.h, строка 32 · prototype

```
SStateTreeExpanderArrow::SLATE_ARGUMENT(const ISlateStyle *,StyleSet)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-748749"></a>

## SStateTreeExpanderArrow::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.h, строка 44 · prototype

```
void SStateTreeExpanderArrow::Construct(const FArguments & InArgs,const TSharedPtr<class ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0749.md#sym-748741)

<a id="sym-748750"></a>

## SStateTreeExpanderArrow::OnPaint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.h, строка 48 · prototype

```
int32 SStateTreeExpanderArrow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748742)

<a id="sym-748751"></a>

## SStateTreeExpanderArrow::OnArrowClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.h, строка 51 · prototype

```
FReply SStateTreeExpanderArrow::OnArrowClicked()
```

[Разбор связанной реализации](symbols-0749.md#sym-748743)

Комментарий исходника

```
Invoked when the expanded button is clicked (toggle item expansion)
```

<a id="sym-748752"></a>

## SStateTreeExpanderArrow::GetExpanderVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.h, строка 54 · prototype

```
EVisibility SStateTreeExpanderArrow::GetExpanderVisibility() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748744)

Комментарий исходника

```
@return Visible when has children; invisible otherwise
```

<a id="sym-748753"></a>

## SStateTreeExpanderArrow::GetExpanderImage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.h, строка 57 · prototype

```
const FSlateBrush * SStateTreeExpanderArrow::GetExpanderImage() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748745)

Комментарий исходника

```
@return the name of an image that should be shown as the expander arrow
```

<a id="sym-748754"></a>

## SStateTreeExpanderArrow::GetExpanderPadding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeExpanderArrow.h, строка 60 · prototype

```
FMargin SStateTreeExpanderArrow::GetExpanderPadding() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748746)

Комментарий исходника

```
@return the margin corresponding to how far this item is indented
```

<a id="sym-748755"></a>

## SStateTreeOutliner::SStateTreeOutliner

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 17 · function

```
SStateTreeOutliner::SStateTreeOutliner()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-748756"></a>

## SStateTreeOutliner::~SStateTreeOutliner

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 21 · function

```
SStateTreeOutliner::~SStateTreeOutliner()
```

AST · строки 21–33

```
23 Если (StateTreeViewModel)
25   Вызывает StateTreeViewModel->GetOnAssetChanged().RemoveAll(this)
26   Вызывает StateTreeViewModel->GetOnStatesRemoved().RemoveAll(this)
27   Вызывает StateTreeViewModel->GetOnStatesMoved().RemoveAll(this)
28   Вызывает StateTreeViewModel->GetOnStateAdded().RemoveAll(this)
29   Вызывает StateTreeViewModel->GetOnStatesChanged().RemoveAll(this)
30   Вызывает StateTreeViewModel->GetOnSelectionChanged().RemoveAll(this)
32 Вызывает UE::StateTree::Delegates::OnVisualThemeChanged.RemoveAll(this)
```

<a id="sym-748757"></a>

## SStateTreeOutliner::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 35 · function

```
void SStateTreeOutliner::Construct(const FArguments & InArgs,TSharedRef<FStateTreeViewModel> InStateTreeViewModel,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 35–62

```
37 Записывает в StateTreeViewModel значение InStateTreeViewModel
39 Вызывает StateTreeViewModel->GetOnAssetChanged().AddSP(this, &SStateTreeOutliner::HandleModelAssetChanged)
40 Вызывает StateTreeViewModel->GetOnStatesRemoved().AddSP(this, &SStateTreeOutliner::HandleModelStatesRemoved)
41 Вызывает StateTreeViewModel->GetOnStatesMoved().AddSP(this, &SStateTreeOutliner::HandleModelStatesMoved)
42 Вызывает StateTreeViewModel->GetOnStateAdded().AddSP(this, &SStateTreeOutliner::HandleModelStateAdded)
43 Вызывает StateTreeViewModel->GetOnStatesChanged().AddSP(this, &SStateTreeOutliner::HandleModelStatesChanged)
44 Вызывает StateTreeViewModel->GetOnSelectionChanged().AddSP(this, &SStateTreeOutliner::HandleModelSelectionChanged)
46 Вызывает UE::StateTree::Delegates::OnVisualThemeChanged.AddSP(this, &SStateTreeOutliner::HandleVisualThemeChanged)
48 Записывает в bUpdatingSelection значение false
50 Операция — ChildSlot [ SAssignNew(CompactTreeView, UE::StateTree::Editor::SCompactTreeEditorView, StateTreeViewModel) .SelectionMode(ESelectionMode::Multi) .StateTreeEditorData(StateTreeViewModel->GetStateTreeEditorData()) .OnSelectionChanged(this, &SStateTreeOutliner::HandleTreeViewSelectionChanged) .OnContextMenuOpening(this, &SStateTreeOutliner::HandleContextMenuOpening) .ShowLinkedStates(true) ]
60 Записывает в CommandList значение InCommandList
61 Вызывает BindCommands()
```

<a id="sym-748758"></a>

## SStateTreeOutliner::BindCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 64 · function

```
void SStateTreeOutliner::BindCommands()
```

AST · строки 64–182

```
66 Объявляет — const FStateTreeEditorCommands& Commands = FStateTreeEditorCommands::Get();
68 Вызывает CommandList->MapAction( Commands.AddSiblingState, FExecuteAction::CreateSP(this, &SStateTreeOutliner::HandleAddSiblingState), FCanExecuteAction())
73 Вызывает CommandList->MapAction( Commands.AddChildState, FExecuteAction::CreateSP(this, &SStateTreeOutliner::HandleAddChildState), FCanExecuteAction::CreateSP(this, &SStateTreeOutliner::HasSelection))
78 Вызывает CommandList->MapAction( Commands.CutStates, FExecuteAction::CreateSP(this, &SStateTreeOutliner::HandleCutSelectedStates), FCanExecuteAction::CreateSP(this, &SStateTreeOutliner::HasSelection))
83 Вызывает CommandList->MapAction( Commands.CopyStates, FExecuteAction::CreateSP(this, &SStateTreeOutliner::HandleCopySelectedStates), FCanExecuteAction::CreateSP(this, &SStateTreeOutliner::HasSelection))
88 Вызывает CommandList->MapAction( Commands.DeleteStates, FExecuteAction::CreateSP(this, &SStateTreeOutliner::HandleDeleteStates), FCanExecuteAction::CreateSP(this, &SStateTreeOutliner::HasSelection))
93 Вызывает CommandList->MapAction( Commands.PasteStatesAsSiblings, FExecuteAction::CreateSP(this, &SStateTreeOutliner::HandlePasteStatesAsSiblings), FCanExecuteAction::CreateSP(this, &SStateTreeOutliner::CanPaste))
98 Вызывает CommandList->MapAction( Commands.PasteStatesAsChildren, FExecuteAction::CreateSP(this, &SStateTreeOutliner::HandlePasteStatesAsChildren), FCanExecuteAction::CreateSP(this, &SStateTreeOutliner::CanPaste))
103 Вызывает CommandList->MapAction( Commands.DuplicateStates, FExecuteAction::CreateSP(this, &SStateTreeOutliner::HandleDuplicateSelectedStates), FCanExecuteAction::CreateSP(this, &SStateTreeOutliner::HasSelection))
108 Вызывает CommandList->MapAction( Commands.EnableStates, FExecuteAction::CreateSP(this, &SStateTreeOutliner::HandleEnableSelectedStates), FCanExecuteAction(), FGetActionCheckState::CreateSPLambda(this, [this] { const bool bCanEnable = CanEnableStates(); const bool bCanDisable = CanDisableStates(); if (bCanEnable && bCanDisable) { return ECheckBoxState::Undetermined; } if (bCanDisable) { return ECheckBoxState::Checked; } if (bCanEnable) { return ECheckBoxState::Unchecked; } // Should not happen since action is not visible in this case return ECheckBoxState::Undetermined; }), FIsActionButtonVisible::CreateSPLambda(this, [this] { return CanEnableStates() || CanDisableStates(); }))
139 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
140   Вызывает CommandList->MapAction( Commands.EnableOnEnterStateBreakpoint, FExecuteAction::CreateSPLambda(this, [this] { if (StateTreeViewModel) { StateTreeViewModel->HandleEnableStateBreakpoint(EStateTreeBreakpointType::OnEnter); } }), FCanExecuteAction(), FGetActionCheckState::CreateSPLambda(this, [this] { return StateTreeViewModel ? StateTreeViewModel->GetStateBreakpointCheckState(EStateTreeBreakpointType::OnEnter) : ECheckBoxState::Unchecked; }), FIsActionButtonVisible::CreateSPLambda(this, [this] { return (StateTreeViewModel) && (StateTreeViewModel->CanAddStateBreakpoint(EStateTreeBreakpointType::OnEnter) || StateTreeViewModel->CanRemoveStateBreakpoint(EStateTreeBreakpointType::OnEnter)); }))
161   Вызывает CommandList->MapAction( Commands.EnableOnExitStateBreakpoint, FExecuteAction::CreateSPLambda(this, [this] { if (StateTreeViewModel) { StateTreeViewModel->HandleEnableStateBreakpoint(EStateTreeBreakpointType::OnExit); } }), FCanExecuteAction(), FGetActionCheckState::CreateSPLambda(this, [this] { return StateTreeViewModel ? StateTreeViewModel->GetStateBreakpointCheckState(EStateTreeBreakpointType::OnExit) : ECheckBoxState::Unchecked; }), FIsActionButtonVisible::CreateSPLambda(this, [this] { return (StateTreeViewModel) && (StateTreeViewModel->CanAddStateBreakpoint(EStateTreeBreakpointType::OnExit) || StateTreeViewModel->CanRemoveStateBreakpoint(EStateTreeBreakpointType::OnExit)); }))
```

<a id="sym-748759"></a>

## SStateTreeOutliner::BindCommands::__anon1028a3270102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 113 · function

```
SStateTreeOutliner::BindCommands::__anon1028a3270102
```

Лямбда AST · строки 113–133

```
112 Захват лямбды — [this]
114 Объявляет — const bool bCanEnable = CanEnableStates();
115 Объявляет — const bool bCanDisable = CanDisableStates();
116 Если (bCanEnable && bCanDisable)
118   Возвращает ECheckBoxState::Undetermined
121 Если (bCanDisable)
123   Возвращает ECheckBoxState::Checked
126 Если (bCanEnable)
128   Возвращает ECheckBoxState::Unchecked
132 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-748760"></a>

## SStateTreeOutliner::BindCommands::__anon1028a3270202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 135 · function

```
SStateTreeOutliner::BindCommands::__anon1028a3270202
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [this]
136 Возвращает CanEnableStates() || CanDisableStates()
```

<a id="sym-748761"></a>

## SStateTreeOutliner::BindCommands::__anon1028a3270302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 143 · function

```
SStateTreeOutliner::BindCommands::__anon1028a3270302
```

Лямбда AST · строки 143–148

```
142 Захват лямбды — [this]
144 Если (StateTreeViewModel)
146   Вызывает StateTreeViewModel->HandleEnableStateBreakpoint(EStateTreeBreakpointType::OnEnter)
```

<a id="sym-748762"></a>

## SStateTreeOutliner::BindCommands::__anon1028a3270402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 151 · function

```
SStateTreeOutliner::BindCommands::__anon1028a3270402
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [this]
152 Возвращает StateTreeViewModel ? StateTreeViewModel->GetStateBreakpointCheckState(EStateTreeBreakpointType::OnEnter) : ECheckBoxState::Unchecked
```

<a id="sym-748763"></a>

## SStateTreeOutliner::BindCommands::__anon1028a3270502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 155 · function

```
SStateTreeOutliner::BindCommands::__anon1028a3270502
```

Лямбда AST · строки 155–159

```
154 Захват лямбды — [this]
156 Возвращает (StateTreeViewModel) && (StateTreeViewModel->CanAddStateBreakpoint(EStateTreeBreakpointType::OnEnter) || StateTreeViewModel->CanRemoveStateBreakpoint(EStateTreeBreakpointType::OnEnter))
```

<a id="sym-748764"></a>

## SStateTreeOutliner::BindCommands::__anon1028a3270602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 164 · function

```
SStateTreeOutliner::BindCommands::__anon1028a3270602
```

Лямбда AST · строки 164–169

```
163 Захват лямбды — [this]
165 Если (StateTreeViewModel)
167   Вызывает StateTreeViewModel->HandleEnableStateBreakpoint(EStateTreeBreakpointType::OnExit)
```

<a id="sym-748765"></a>

## SStateTreeOutliner::BindCommands::__anon1028a3270702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 172 · function

```
SStateTreeOutliner::BindCommands::__anon1028a3270702
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [this]
173 Возвращает StateTreeViewModel ? StateTreeViewModel->GetStateBreakpointCheckState(EStateTreeBreakpointType::OnExit) : ECheckBoxState::Unchecked
```

<a id="sym-748766"></a>

## SStateTreeOutliner::BindCommands::__anon1028a3270802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 176 · function

```
SStateTreeOutliner::BindCommands::__anon1028a3270802
```

Лямбда AST · строки 176–180

```
175 Захват лямбды — [this]
177 Возвращает (StateTreeViewModel) && (StateTreeViewModel->CanAddStateBreakpoint(EStateTreeBreakpointType::OnExit) || StateTreeViewModel->CanRemoveStateBreakpoint(EStateTreeBreakpointType::OnExit))
```

<a id="sym-748767"></a>

## SStateTreeOutliner::HandleModelAssetChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 185 · function

```
void SStateTreeOutliner::HandleModelAssetChanged()
```

AST · строки 185–193

```
187 Записывает в bItemsDirty значение true
189 Если (CompactTreeView && StateTreeViewModel)
191   Вызывает CompactTreeView->Refresh(StateTreeViewModel->GetStateTreeEditorData())
```

<a id="sym-748768"></a>

## SStateTreeOutliner::HandleModelStatesRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 195 · function

```
void SStateTreeOutliner::HandleModelStatesRemoved(const TSet<UStateTreeState * > & AffectedParents)
```

AST · строки 195–203

```
197 Записывает в bItemsDirty значение true
199 Если (CompactTreeView && StateTreeViewModel)
201   Вызывает CompactTreeView->Refresh(StateTreeViewModel->GetStateTreeEditorData())
```

<a id="sym-748769"></a>

## SStateTreeOutliner::HandleModelStatesMoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 205 · function

```
void SStateTreeOutliner::HandleModelStatesMoved(const TSet<UStateTreeState * > & AffectedParents,const TSet<UStateTreeState * > & MovedStates)
```

AST · строки 205–213

```
207 Записывает в bItemsDirty значение true
209 Если (CompactTreeView && StateTreeViewModel)
211   Вызывает CompactTreeView->Refresh(StateTreeViewModel->GetStateTreeEditorData())
```

<a id="sym-748770"></a>

## SStateTreeOutliner::HandleModelStateAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 215 · function

```
void SStateTreeOutliner::HandleModelStateAdded(UStateTreeState * ParentState,UStateTreeState * NewState)
```

AST · строки 215–223

```
217 Записывает в bItemsDirty значение true
219 Если (CompactTreeView && StateTreeViewModel)
221   Вызывает CompactTreeView->Refresh(StateTreeViewModel->GetStateTreeEditorData())
```

<a id="sym-748771"></a>

## SStateTreeOutliner::HandleModelStatesChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 225 · function

```
void SStateTreeOutliner::HandleModelStatesChanged(const TSet<UStateTreeState * > & AffectedStates,const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 225–244

```
227 Объявляет — bool bArraysChanged = false;
231 Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, Tasks))
233   Записывает в bArraysChanged значение true
236 Если (bArraysChanged)
240 Если (CompactTreeView && StateTreeViewModel)
242   Вызывает CompactTreeView->Refresh(StateTreeViewModel->GetStateTreeEditorData())
```

<a id="sym-748772"></a>

## SStateTreeOutliner::HandleModelSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 246 · function

```
void SStateTreeOutliner::HandleModelSelectionChanged(const TArray<TWeakObjectPtr<UStateTreeState>> & SelectedStates)
```

AST · строки 246–266

```
248 Если (bUpdatingSelection)
250   Завершает вызов без значения
253 Если (CompactTreeView && StateTreeViewModel)
255   Объявляет — TArray<FGuid> StateIDs;
256   Перебор — for (const TWeakObjectPtr<UStateTreeState>& WeakState : SelectedStates)
258     Если (const UStateTreeState* State = WeakState.Get())
260       Вызывает StateIDs.Add(State->ID)
264   Вызывает CompactTreeView->SetSelection(StateIDs)
```

<a id="sym-748773"></a>

## SStateTreeOutliner::HandleTreeViewSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 268 · function

```
void SStateTreeOutliner::HandleTreeViewSelectionChanged(TConstArrayView<FGuid> SelectedStateIDs)
```

AST · строки 268–287

```
270 Если (StateTreeViewModel)
272   Объявляет — TArray<TWeakObjectPtr<UStateTreeState>> Selection;
274   Если (const UStateTreeEditorData* StateTreeEditorData = StateTreeViewModel->GetStateTreeEditorData())
276     Перебор — for (const FGuid& StateID : SelectedStateIDs)
278       Если (const UStateTreeState* State = StateTreeEditorData->GetStateByID(StateID))
280         Вызывает Selection.Add(const_cast<UStateTreeState*>(State))
285   Вызывает StateTreeViewModel->SetSelection(Selection)
```

<a id="sym-748774"></a>

## SStateTreeOutliner::HandleVisualThemeChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 289 · function

```
void SStateTreeOutliner::HandleVisualThemeChanged(const UStateTree & StateTree)
```

AST · строки 289–296

```
291 Если (StateTreeViewModel && StateTreeViewModel->GetStateTree() == &StateTree)
294   Вызывает CompactTreeView->Refresh(StateTreeViewModel->GetStateTreeEditorData())
```

<a id="sym-748775"></a>

## SStateTreeOutliner::OnKeyDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 298 · function

```
FReply SStateTreeOutliner::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 298–308

```
300 Если (CommandList->ProcessCommandBindings(InKeyEvent))
302   Возвращает FReply::Handled()
304 Иначе
306   Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-748776"></a>

## SStateTreeOutliner::HandleContextMenuOpening

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 310 · function

```
TSharedPtr<SWidget> SStateTreeOutliner::HandleContextMenuOpening()
```

AST · строки 310–360

```
312 Если (!StateTreeViewModel)
314   Возвращает nullptr
317 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
319 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddState", "Add State"), FText(), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().AddSiblingState); MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().AddChildState); }), /*bInOpenSubMenuOnClick =*/false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus") )
331 Вызывает MenuBuilder.AddSeparator()
333 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().CutStates)
334 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().CopyStates)
336 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Paste", "Paste"), FText(), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().PasteStatesAsSiblings); MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().PasteStatesAsChildren); }), /*bInOpenSubMenuOnClick =*/false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste") )
348 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().DuplicateStates)
349 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().DeleteStates)
350 Вызывает MenuBuilder.AddSeparator()
351 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().EnableStates)
353 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
354   Вызывает MenuBuilder.AddSeparator()
355   Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().EnableOnEnterStateBreakpoint)
356   Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().EnableOnExitStateBreakpoint)
359 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-748777"></a>

## SStateTreeOutliner::HandleContextMenuOpening::__anon1028a3270902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 323 · function

```
SStateTreeOutliner::HandleContextMenuOpening::__anon1028a3270902(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 323–326

```
322 Захват лямбды — [this]
324 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().AddSiblingState)
325 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().AddChildState)
```

<a id="sym-748778"></a>

## SStateTreeOutliner::HandleContextMenuOpening::__anon1028a3270a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 340 · function

```
SStateTreeOutliner::HandleContextMenuOpening::__anon1028a3270a02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 340–343

```
339 Захват лямбды — [this]
341 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().PasteStatesAsSiblings)
342 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().PasteStatesAsChildren)
```

<a id="sym-748779"></a>

## SStateTreeOutliner::GetFirstSelectedState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 362 · function

```
UStateTreeState * SStateTreeOutliner::GetFirstSelectedState() const
```

AST · строки 362–370

```
364 Объявляет — TArray<UStateTreeState*> SelectedStates;
365 Если (StateTreeViewModel)
367   Вызывает StateTreeViewModel->GetSelectedStates(SelectedStates)
369 Возвращает SelectedStates.IsEmpty() ? nullptr : SelectedStates[0]
```

<a id="sym-748780"></a>

## SStateTreeOutliner::HandleAddSiblingState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 372 · function

```
void SStateTreeOutliner::HandleAddSiblingState()
```

AST · строки 372–378

```
374 Если (StateTreeViewModel)
376   Вызывает StateTreeViewModel->AddState(GetFirstSelectedState())
```

<a id="sym-748781"></a>

## SStateTreeOutliner::HandleAddChildState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 380 · function

```
void SStateTreeOutliner::HandleAddChildState()
```

AST · строки 380–390

```
382 Если (StateTreeViewModel)
384   Объявляет — UStateTreeState* ParentState = GetFirstSelectedState();
385   Если (ParentState)
387     Вызывает StateTreeViewModel->AddChildState(ParentState)
```

<a id="sym-748782"></a>

## SStateTreeOutliner::HandleCutSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 392 · function

```
void SStateTreeOutliner::HandleCutSelectedStates()
```

AST · строки 392–399

```
394 Если (StateTreeViewModel)
396   Вызывает StateTreeViewModel->CopySelectedStates()
397   Вызывает StateTreeViewModel->RemoveSelectedStates()
```

<a id="sym-748783"></a>

## SStateTreeOutliner::HandleCopySelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 401 · function

```
void SStateTreeOutliner::HandleCopySelectedStates()
```

AST · строки 401–407

```
403 Если (StateTreeViewModel)
405   Вызывает StateTreeViewModel->CopySelectedStates()
```

<a id="sym-748784"></a>

## SStateTreeOutliner::HandlePasteStatesAsSiblings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 409 · function

```
void SStateTreeOutliner::HandlePasteStatesAsSiblings()
```

AST · строки 409–415

```
411 Если (StateTreeViewModel)
413   Вызывает StateTreeViewModel->PasteStatesFromClipboard(GetFirstSelectedState())
```

<a id="sym-748785"></a>

## SStateTreeOutliner::HandlePasteStatesAsChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 417 · function

```
void SStateTreeOutliner::HandlePasteStatesAsChildren()
```

AST · строки 417–423

```
419 Если (StateTreeViewModel)
421   Вызывает StateTreeViewModel->PasteStatesAsChildrenFromClipboard(GetFirstSelectedState())
```

<a id="sym-748786"></a>

## SStateTreeOutliner::HandleDuplicateSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 425 · function

```
void SStateTreeOutliner::HandleDuplicateSelectedStates()
```

AST · строки 425–431

```
427 Если (StateTreeViewModel)
429   Вызывает StateTreeViewModel->DuplicateSelectedStates()
```

<a id="sym-748787"></a>

## SStateTreeOutliner::HandleDeleteStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 433 · function

```
void SStateTreeOutliner::HandleDeleteStates()
```

AST · строки 433–439

```
435 Если (StateTreeViewModel)
437   Вызывает StateTreeViewModel->RemoveSelectedStates()
```

<a id="sym-748788"></a>

## SStateTreeOutliner::HandleEnableSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 441 · function

```
void SStateTreeOutliner::HandleEnableSelectedStates()
```

AST · строки 441–455

```
443 Если (StateTreeViewModel)
446   Если (CanEnableStates())
448     Вызывает StateTreeViewModel->SetSelectedStatesEnabled(true)
450   Иначе
450     Если (CanDisableStates())
452       Вызывает StateTreeViewModel->SetSelectedStatesEnabled(false)
```

<a id="sym-748789"></a>

## SStateTreeOutliner::HandleDisableSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 457 · function

```
void SStateTreeOutliner::HandleDisableSelectedStates()
```

AST · строки 457–463

```
459 Если (StateTreeViewModel)
461   Вызывает StateTreeViewModel->SetSelectedStatesEnabled(false)
```

<a id="sym-748790"></a>

## SStateTreeOutliner::HasSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 465 · function

```
bool SStateTreeOutliner::HasSelection() const
```

AST · строки 465–468

```
467 Возвращает StateTreeViewModel && StateTreeViewModel->HasSelection()
```

<a id="sym-748791"></a>

## SStateTreeOutliner::CanPaste

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 470 · function

```
bool SStateTreeOutliner::CanPaste() const
```

AST · строки 470–475

```
472 Возвращает StateTreeViewModel && StateTreeViewModel->HasSelection() && StateTreeViewModel->CanPasteStatesFromClipboard()
```

<a id="sym-748792"></a>

## SStateTreeOutliner::CanEnableStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 477 · function

```
bool SStateTreeOutliner::CanEnableStates() const
```

AST · строки 477–482

```
479 Возвращает StateTreeViewModel && StateTreeViewModel->HasSelection() && StateTreeViewModel->CanEnableStates()
```

<a id="sym-748793"></a>

## SStateTreeOutliner::CanDisableStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.cpp, строка 484 · function

```
bool SStateTreeOutliner::CanDisableStates() const
```

AST · строки 484–489

```
486 Возвращает StateTreeViewModel && StateTreeViewModel->HasSelection() && StateTreeViewModel->CanDisableStates()
```

<a id="sym-748794"></a>

## SStateTreeOutliner::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 22 · function

```
SStateTreeOutliner::SLATE_BEGIN_ARGS(SStateTreeOutliner)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-748795"></a>

## SStateTreeOutliner::SStateTreeOutliner

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 25 · prototype

```
SLATE_END_ARGS () SStateTreeOutliner::SStateTreeOutliner()
```

Реализация для этой записи пока не установлена.

<a id="sym-748796"></a>

## SStateTreeOutliner::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 28 · prototype

```
void SStateTreeOutliner::Construct(const FArguments & InArgs,TSharedRef<FStateTreeViewModel> StateTreeViewModel,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0749.md#sym-748757)

<a id="sym-748797"></a>

## SStateTreeOutliner::HandleModelAssetChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 32 · prototype

```
void SStateTreeOutliner::HandleModelAssetChanged()
```

[Разбор связанной реализации](symbols-0749.md#sym-748767)

Комментарий исходника

```
ViewModel handlers
```

<a id="sym-748798"></a>

## SStateTreeOutliner::HandleModelStatesRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 33 · prototype

```
void SStateTreeOutliner::HandleModelStatesRemoved(const TSet<UStateTreeState * > & AffectedParents)
```

[Разбор связанной реализации](symbols-0749.md#sym-748768)

<a id="sym-748799"></a>

## SStateTreeOutliner::HandleModelStatesMoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 34 · prototype

```
void SStateTreeOutliner::HandleModelStatesMoved(const TSet<UStateTreeState * > & AffectedParents,const TSet<UStateTreeState * > & MovedStates)
```

[Разбор связанной реализации](symbols-0749.md#sym-748769)

<a id="sym-748800"></a>

## SStateTreeOutliner::HandleModelStateAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 35 · prototype

```
void SStateTreeOutliner::HandleModelStateAdded(UStateTreeState * ParentState,UStateTreeState * NewState)
```

[Разбор связанной реализации](symbols-0749.md#sym-748770)

<a id="sym-748801"></a>

## SStateTreeOutliner::HandleModelStatesChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 36 · prototype

```
void SStateTreeOutliner::HandleModelStatesChanged(const TSet<UStateTreeState * > & AffectedStates,const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0749.md#sym-748771)

<a id="sym-748802"></a>

## SStateTreeOutliner::HandleModelSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 37 · prototype

```
void SStateTreeOutliner::HandleModelSelectionChanged(const TArray<TWeakObjectPtr<UStateTreeState>> & SelectedStates)
```

[Разбор связанной реализации](symbols-0749.md#sym-748772)

<a id="sym-748803"></a>

## SStateTreeOutliner::HandleTreeViewSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 38 · prototype

```
void SStateTreeOutliner::HandleTreeViewSelectionChanged(TConstArrayView<FGuid> SelectedStateIDs)
```

[Разбор связанной реализации](symbols-0749.md#sym-748773)

<a id="sym-748804"></a>

## SStateTreeOutliner::HandleVisualThemeChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 39 · prototype

```
void SStateTreeOutliner::HandleVisualThemeChanged(const UStateTree & StateTree)
```

[Разбор связанной реализации](symbols-0749.md#sym-748774)

<a id="sym-748805"></a>

## SStateTreeOutliner::OnKeyDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 41 · prototype

```
FReply SStateTreeOutliner::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0749.md#sym-748775)

<a id="sym-748806"></a>

## SStateTreeOutliner::HandleContextMenuOpening

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 42 · prototype

```
TSharedPtr<SWidget> SStateTreeOutliner::HandleContextMenuOpening()
```

[Разбор связанной реализации](symbols-0749.md#sym-748776)

<a id="sym-748807"></a>

## SStateTreeOutliner::GetFirstSelectedState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 46 · prototype

```
UStateTreeState * SStateTreeOutliner::GetFirstSelectedState() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748779)

Комментарий исходника

```
Action handlers
@todo: these are also defined in the SStateTreeView, figure out how to share code.
```

<a id="sym-748808"></a>

## SStateTreeOutliner::HandleAddSiblingState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 47 · prototype

```
void SStateTreeOutliner::HandleAddSiblingState()
```

[Разбор связанной реализации](symbols-0749.md#sym-748780)

<a id="sym-748809"></a>

## SStateTreeOutliner::HandleAddChildState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 48 · prototype

```
void SStateTreeOutliner::HandleAddChildState()
```

[Разбор связанной реализации](symbols-0749.md#sym-748781)

<a id="sym-748810"></a>

## SStateTreeOutliner::HandleCutSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 49 · prototype

```
void SStateTreeOutliner::HandleCutSelectedStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748782)

<a id="sym-748811"></a>

## SStateTreeOutliner::HandleCopySelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 50 · prototype

```
void SStateTreeOutliner::HandleCopySelectedStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748783)

<a id="sym-748812"></a>

## SStateTreeOutliner::HandlePasteStatesAsSiblings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 51 · prototype

```
void SStateTreeOutliner::HandlePasteStatesAsSiblings()
```

[Разбор связанной реализации](symbols-0749.md#sym-748784)

<a id="sym-748813"></a>

## SStateTreeOutliner::HandlePasteStatesAsChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 52 · prototype

```
void SStateTreeOutliner::HandlePasteStatesAsChildren()
```

[Разбор связанной реализации](symbols-0749.md#sym-748785)

<a id="sym-748814"></a>

## SStateTreeOutliner::HandleDuplicateSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 53 · prototype

```
void SStateTreeOutliner::HandleDuplicateSelectedStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748786)

<a id="sym-748815"></a>

## SStateTreeOutliner::HandleDeleteStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 54 · prototype

```
void SStateTreeOutliner::HandleDeleteStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748787)

<a id="sym-748816"></a>

## SStateTreeOutliner::HandleEnableSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 55 · prototype

```
void SStateTreeOutliner::HandleEnableSelectedStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748788)

<a id="sym-748817"></a>

## SStateTreeOutliner::HandleDisableSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 56 · prototype

```
void SStateTreeOutliner::HandleDisableSelectedStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748789)

<a id="sym-748818"></a>

## SStateTreeOutliner::HasSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 58 · prototype

```
bool SStateTreeOutliner::HasSelection() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748790)

<a id="sym-748819"></a>

## SStateTreeOutliner::CanPaste

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 59 · prototype

```
bool SStateTreeOutliner::CanPaste() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748791)

<a id="sym-748820"></a>

## SStateTreeOutliner::CanEnableStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 60 · prototype

```
bool SStateTreeOutliner::CanEnableStates() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748792)

<a id="sym-748821"></a>

## SStateTreeOutliner::CanDisableStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 61 · prototype

```
bool SStateTreeOutliner::CanDisableStates() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748793)

<a id="sym-748822"></a>

## SStateTreeOutliner::BindCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeOutliner.h, строка 63 · prototype

```
void SStateTreeOutliner::BindCommands()
```

[Разбор связанной реализации](symbols-0749.md#sym-748758)

<a id="sym-748823"></a>

## UE::StateTree::Diff::SDiffSplitter::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.cpp, строка 11 · function

```
void UE::StateTree::Diff::SDiffSplitter::Construct(const FArguments & InArgs)
```

AST · строки 11–24

```
13 Записывает в Splitter значение SNew(SSplitter).PhysicalSplitterHandleSize(5.f).Orientation(EOrientation::Orient_Horizontal)
15 Перебор — for (const FSlot::FSlotArguments& SlotArgs : InArgs._Slots)
17   Вызывает AddSlot(SlotArgs)
20 Операция — ChildSlot [ Splitter.ToSharedRef() ]
```

<a id="sym-748824"></a>

## UE::StateTree::Diff::SDiffSplitter::AddSlot

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.cpp, строка 26 · function

```
void UE::StateTree::Diff::SDiffSplitter::AddSlot(const FSlot::FSlotArguments & SlotArgs,int32 Index)
```

AST · строки 26–54

```
28 Если (Index == INDEX_NONE)
30   Записывает в Index значение Panels.Num()
33 Операция — Splitter->AddSlot(Index) .Value(SlotArgs._Value) [ SNew(SBox).Padding(15.f, 0.f, 15.f, 0.f) [ SlotArgs._StateTreeView.ToSharedRef() ] ]
42 Вызывает Panels.Insert( { SlotArgs._StateTreeView, SlotArgs._StateTree, SlotArgs._IsReadonly, SlotArgs._DifferencesWithRightPanel, }, Index)
50 Если (SlotArgs._StateTreeView)
52   Вызывает SlotArgs._StateTreeView->GetViewModel()->GetOnSelectionChanged().AddSP(this, &SDiffSplitter::HandleSelectionChanged)
```

<a id="sym-748825"></a>

## UE::StateTree::Diff::SDiffSplitter::HandleSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.cpp, строка 56 · function

```
void UE::StateTree::Diff::SDiffSplitter::HandleSelectionChanged(const FStateSoftPath & StatePath,const FStateSoftPath & SecondaryStatePath)
```

AST · строки 56–83

```
58 Если (StatePath != SelectedState)
60   Записывает в SelectedState значение StatePath
62   Перебор — for (const FPanel& Panel : Panels)
64     Объявляет — const FStateTreeViewModel* ViewModel = Panel.StateTreeView->GetViewModel().Get();
65     Объявляет — const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(Panel.StateTree->EditorData);
66     Если (EditorData != nullptr && ViewModel != nullptr)
68       Объявляет — UStateTreeState* PanelState = SelectedState.ResolvePath(EditorData);
69       Если (!PanelState)
71         Записывает в PanelState значение SecondaryStatePath.ResolvePath(EditorData)
74       Объявляет — TArray<UStateTreeState*> CurSelectedStates;
75       Вызывает ViewModel->GetSelectedStates(CurSelectedStates)
76       Если (CurSelectedStates.Num() != 1 || CurSelectedStates[0] != PanelState)
78         Вызывает Panel.StateTreeView->SetSelection({PanelState})
```

<a id="sym-748826"></a>

## UE::StateTree::Diff::SDiffSplitter::HandleSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.cpp, строка 85 · function

```
void UE::StateTree::Diff::SDiffSplitter::HandleSelectionChanged(const TArray<TWeakObjectPtr<UStateTreeState>> & SelectedStates)
```

AST · строки 85–92

```
87 Если (const UStateTreeState* State = SelectedStates.Num() == 1 ? SelectedStates[0].Get() : nullptr)
89   Объявляет — const FStateSoftPath StatePath = FStateSoftPath(State);
90   Вызывает HandleSelectionChanged(StatePath, FStateSoftPath())
```

<a id="sym-748827"></a>

## UE::StateTree::Diff::SDiffSplitter::Slot

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.cpp, строка 94 · function

```
SDiffSplitter::FSlot::FSlotArguments UE::StateTree::Diff::SDiffSplitter::Slot()
```

AST · строки 94–97

```
96 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-748828"></a>

## UE::StateTree::Diff::SDiffSplitter::FSlot::FSlot

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.h, строка 22 · prototype

```
UE::StateTree::Diff::SDiffSplitter::FSlot::FSlot()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-748829"></a>

## UE::StateTree::Diff::SDiffSplitter::Slot

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.h, строка 33 · prototype

```
UE_API FSlot::FSlotArguments UE::StateTree::Diff::SDiffSplitter::Slot()
```

[Разбор связанной реализации](symbols-0749.md#sym-748827)

<a id="sym-748830"></a>

## UE::StateTree::Diff::SDiffSplitter::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.h, строка 35 · function

```
UE::StateTree::Diff::SDiffSplitter::SLATE_BEGIN_ARGS(SDiffSplitter)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-748831"></a>

## UE::StateTree::Diff::SDiffSplitter::SLATE_SLOT_ARGUMENT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.h, строка 38 · prototype

```
UE::StateTree::Diff::SDiffSplitter::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-748832"></a>

## UE::StateTree::Diff::SDiffSplitter::AddSlot

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.h, строка 43 · prototype

```
UE_API void UE::StateTree::Diff::SDiffSplitter::AddSlot(const FSlot::FSlotArguments & SlotArgs,int32 Index=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0749.md#sym-748824)

<a id="sym-748833"></a>

## UE::StateTree::Diff::SDiffSplitter::HandleSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.h, строка 45 · prototype

```
UE_API void UE::StateTree::Diff::SDiffSplitter::HandleSelectionChanged(const FStateSoftPath & StatePath,const FStateSoftPath & SecondaryStatePath)
```

[Разбор связанной реализации](symbols-0749.md#sym-748825)

<a id="sym-748834"></a>

## UE::StateTree::Diff::SDiffSplitter::HandleSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.h, строка 48 · prototype

```
UE_API void UE::StateTree::Diff::SDiffSplitter::HandleSelectionChanged(const TArray<TWeakObjectPtr<UStateTreeState>> & SelectedStates)
```

[Разбор связанной реализации](symbols-0749.md#sym-748826)

<a id="sym-748835"></a>

## UE::StateTree::Diff::SDiffSplitter::FPanel::FPanel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeSplitter.h, строка 53 · function

```
UE::StateTree::Diff::SDiffSplitter::FPanel::FPanel(const TSharedPtr<SStateTreeView> & StateTreeView,const UStateTree * StateTree,const TAttribute<bool> & bIsReadonly,const TAttribute<TSharedPtr<FAsyncDiff>> & DiffRight)
```

AST · строки 53–60

```
55 Инициализирует — : StateTreeView(StateTreeView) , StateTree(StateTree) , IsReadonly(bIsReadonly) , DiffRight(DiffRight)
59 Пустое тело функции.
```

<a id="sym-748836"></a>

## SStateTreeView::SStateTreeView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 33 · function

```
SStateTreeView::SStateTreeView()
```

AST · строки 33–38

```
34 Инициализирует — : RequestedRenameState(nullptr) , bItemsDirty(false) , bUpdatingSelection(false)
37 Пустое тело функции.
```

<a id="sym-748837"></a>

## SStateTreeView::~SStateTreeView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 40 · function

```
SStateTreeView::~SStateTreeView()
```

AST · строки 40–57

```
42 Если (UObjectInitialized())
44   Вызывает GetMutableDefault<UStateTreeEditorUserSettings>()->OnSettingsChanged.Remove(SettingsChangedHandle)
46   Если (StateTreeViewModel)
48     Вызывает StateTreeViewModel->GetOnAssetChanged().RemoveAll(this)
49     Вызывает StateTreeViewModel->GetOnStatesRemoved().RemoveAll(this)
50     Вызывает StateTreeViewModel->GetOnStatesMoved().RemoveAll(this)
51     Вызывает StateTreeViewModel->GetOnStateAdded().RemoveAll(this)
52     Вызывает StateTreeViewModel->GetOnStatesChanged().RemoveAll(this)
53     Вызывает StateTreeViewModel->GetOnSelectionChanged().RemoveAll(this)
54     Вызывает StateTreeViewModel->GetOnStateNodesChanged().RemoveAll(this)
```

<a id="sym-748838"></a>

## SStateTreeView::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 59 · function

```
void SStateTreeView::Construct(const FArguments & InArgs,TSharedRef<FStateTreeViewModel> InStateTreeViewModel,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 59–232

```
61 Записывает в StateTreeViewModel значение InStateTreeViewModel
63 Вызывает StateTreeViewModel->GetOnAssetChanged().AddSP(this, &SStateTreeView::HandleModelAssetChanged)
64 Вызывает StateTreeViewModel->GetOnStatesRemoved().AddSP(this, &SStateTreeView::HandleModelStatesRemoved)
65 Вызывает StateTreeViewModel->GetOnStatesMoved().AddSP(this, &SStateTreeView::HandleModelStatesMoved)
66 Вызывает StateTreeViewModel->GetOnStateAdded().AddSP(this, &SStateTreeView::HandleModelStateAdded)
67 Вызывает StateTreeViewModel->GetOnStatesChanged().AddSP(this, &SStateTreeView::HandleModelStatesChanged)
68 Вызывает StateTreeViewModel->GetOnSelectionChanged().AddSP(this, &SStateTreeView::HandleModelSelectionChanged)
69 Вызывает StateTreeViewModel->GetOnStateNodesChanged().AddSP(this, &SStateTreeView::HandleModelStateNodesChanged)
71 Записывает в SettingsChangedHandle значение GetMutableDefault<UStateTreeEditorUserSettings>()->OnSettingsChanged.AddSP(this, &SStateTreeView::HandleUserSettingsChanged)
73 Записывает в bUpdatingSelection значение false
75 Объявляет — TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal) .Thickness(FVector2D(12.0f, 12.0f));
79 Объявляет — TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(12.0f, 12.0f));
83 Вызывает StateTreeViewModel->GetSubTrees(Subtrees)
85 Записывает в TreeView значение SNew(STreeView<TWeakObjectPtr<UStateTreeState>>) .OnGenerateRow(this, &SStateTreeView::HandleGenerateRow) .OnGetChildren(this, &SStateTreeView::HandleGetChildren) .TreeItemsSource(&Subtrees) .OnSelectionChanged(this, &SStateTreeView::HandleTreeSelectionChanged) .OnExpansionChanged(this, &SStateTreeView::HandleTreeExpansionChanged) .OnContextMenuOpening(this, &SStateTreeView::HandleContextMenuOpening) .AllowOverscroll(EAllowOverscroll::Yes) .ExternalScrollbar(VerticalScrollBar)
95 Объявляет — TSharedRef<SWidget> StateTreeView = SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(2.0f) [ SNew(SHorizontalBox) // New State + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 2.0f) .AutoWidth() [ SNew(SPositiveActionButton) .ToolTipText(LOCTEXT("AddStateToolTip", "Add New State")) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddState", "Add State")) .OnClicked(this, &SStateTreeView::HandleAddStateButton) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SComboButton) .HasDownArrow(false) .ContentPadding(0.0f) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .MenuContent() [ HandleGenerateSettingsMenu() ] .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("DetailsView.ViewOptions")) ] ] ] ] +SVerticalBox::Slot() .Padding(0.0f, 6.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) [ SAssignNew(ViewBox, SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(HorizontalScrollBar) +SScrollBox::Slot() .FillSize(1.0f) [ TreeView.ToSharedRef() ] ] + SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] +SVerticalBox::Slot() .AutoHeight() [ HorizontalScrollBar ];
177 Если (!UStateCentricViewSettings::Get().IsStateCentricViewEnabled())
180   Операция — ChildSlot [ StateTreeView ]
185 Иначе
188   Объявляет — UStateTreeState* StateCentricViewState = StateTreeViewModel->GetViewState();
189   Вызывает ensure(StateCentricViewState)
190   Операция — ChildSlot [ SNew(SSplitter) + SSplitter::Slot() .Value(0.15f) [ StateTreeView ] +SSplitter::Slot() .Value(0.85f) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) + SSplitter::Slot() .SizeRule(SSplitter::ESizeRule::SizeToContent) [ SNew(UE::StateTree::Editor::StateCentricView::SStateCentricToolbar, InStateTreeViewModel) ] + SSplitter::Slot() .Value(1.0f) [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() .FillSize(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(2.0, 4.0)) [ SNew(UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode, InStateTreeViewModel, StateCentricViewState) ] ] ] ] ]
228 Вызывает UpdateTree(true)
230 Записывает в CommandList значение InCommandList
231 Вызывает BindCommands()
```

<a id="sym-748839"></a>

## SStateTreeView::BindCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 234 · function

```
void SStateTreeView::BindCommands()
```

AST · строки 234–368

```
236 Объявляет — const FStateTreeEditorCommands& Commands = FStateTreeEditorCommands::Get();
238 Вызывает CommandList->MapAction( Commands.AddSiblingState, FExecuteAction::CreateSP(this, &SStateTreeView::HandleAddSiblingState), FCanExecuteAction())
243 Вызывает CommandList->MapAction( Commands.AddChildState, FExecuteAction::CreateSP(this, &SStateTreeView::HandleAddChildState), FCanExecuteAction::CreateSP(this, &SStateTreeView::HasSelection))
248 Вызывает CommandList->MapAction( Commands.CutStates, FExecuteAction::CreateSP(this, &SStateTreeView::HandleCutSelectedStates), FCanExecuteAction::CreateSP(this, &SStateTreeView::HasSelection))
253 Вызывает CommandList->MapAction( Commands.CopyStates, FExecuteAction::CreateSP(this, &SStateTreeView::HandleCopySelectedStates), FCanExecuteAction::CreateSP(this, &SStateTreeView::HasSelection))
258 Вызывает CommandList->MapAction( Commands.DeleteStates, FExecuteAction::CreateSP(this, &SStateTreeView::HandleDeleteStates), FCanExecuteAction::CreateSP(this, &SStateTreeView::HasSelection))
263 Вызывает CommandList->MapAction( Commands.PasteStatesAsSiblings, FExecuteAction::CreateSP(this, &SStateTreeView::HandlePasteStatesAsSiblings), FCanExecuteAction::CreateSP(this, &SStateTreeView::CanPasteStates))
268 Вызывает CommandList->MapAction( Commands.PasteStatesAsChildren, FExecuteAction::CreateSP(this, &SStateTreeView::HandlePasteStatesAsChildren), FCanExecuteAction::CreateSP(this, &SStateTreeView::CanPasteStates))
273 Вызывает CommandList->MapAction( Commands.PasteNodesToSelectedStates, FExecuteAction::CreateSP(this, &SStateTreeView::HandlePasteNodesToState), FCanExecuteAction::CreateSP(this, &SStateTreeView::CanPasteNodesToSelectedStates))
278 Вызывает CommandList->MapAction( Commands.DuplicateStates, FExecuteAction::CreateSP(this, &SStateTreeView::HandleDuplicateSelectedStates), FCanExecuteAction::CreateSP(this, &SStateTreeView::HasSelection))
283 Вызывает CommandList->MapAction( Commands.RenameState, FExecuteAction::CreateSP(this, &SStateTreeView::HandleRenameState), FCanExecuteAction::CreateSP(this, &SStateTreeView::HasSelection))
288 Вызывает CommandList->MapAction( Commands.EnableStates, FExecuteAction::CreateSP(this, &SStateTreeView::HandleEnableSelectedStates), FCanExecuteAction(), FGetActionCheckState::CreateSPLambda(this, [this] { const bool bCanEnable = CanEnableStates(); const bool bCanDisable = CanDisableStates(); if (bCanEnable && bCanDisable) { return ECheckBoxState::Undetermined; } if (bCanDisable) { return ECheckBoxState::Checked; } if (bCanEnable) { return ECheckBoxState::Unchecked; } // Should not happen since action is not visible in this case return ECheckBoxState::Undetermined; }), FIsActionButtonVisible::CreateSPLambda(this, [this] { return CanEnableStates() || CanDisableStates(); }))
319 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
320   Вызывает CommandList->MapAction( Commands.EnableOnEnterStateBreakpoint, FExecuteAction::CreateSPLambda(this, [this] { if (StateTreeViewModel) { StateTreeViewModel->HandleEnableStateBreakpoint(EStateTreeBreakpointType::OnEnter); } }), FCanExecuteAction::CreateSPLambda(this, [this] { return (StateTreeViewModel) && (StateTreeViewModel->CanAddStateBreakpoint(EStateTreeBreakpointType::OnEnter) || StateTreeViewModel->CanRemoveStateBreakpoint(EStateTreeBreakpointType::OnEnter)); }), FGetActionCheckState::CreateSPLambda(this, [this] { return StateTreeViewModel ? StateTreeViewModel->GetStateBreakpointCheckState(EStateTreeBreakpointType::OnEnter) : ECheckBoxState::Unchecked; }), FIsActionButtonVisible::CreateSPLambda(this, [this] { return StateTreeViewModel.IsValid(); }))
344   Вызывает CommandList->MapAction( Commands.EnableOnExitStateBreakpoint, FExecuteAction::CreateSPLambda(this, [this] { if (StateTreeViewModel) { StateTreeViewModel->HandleEnableStateBreakpoint(EStateTreeBreakpointType::OnExit); } }), FCanExecuteAction::CreateSPLambda(this, [this] { return (StateTreeViewModel) && (StateTreeViewModel->CanAddStateBreakpoint(EStateTreeBreakpointType::OnExit) || StateTreeViewModel->CanRemoveStateBreakpoint(EStateTreeBreakpointType::OnExit)); }), FGetActionCheckState::CreateSPLambda(this, [this] { return StateTreeViewModel ? StateTreeViewModel->GetStateBreakpointCheckState(EStateTreeBreakpointType::OnExit) : ECheckBoxState::Unchecked; }), FIsActionButtonVisible::CreateSPLambda(this, [this] { return StateTreeViewModel.IsValid(); }))
```

<a id="sym-748840"></a>

## SStateTreeView::BindCommands::__anonaa5668300102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 293 · function

```
SStateTreeView::BindCommands::__anonaa5668300102
```

Лямбда AST · строки 293–313

```
292 Захват лямбды — [this]
294 Объявляет — const bool bCanEnable = CanEnableStates();
295 Объявляет — const bool bCanDisable = CanDisableStates();
296 Если (bCanEnable && bCanDisable)
298   Возвращает ECheckBoxState::Undetermined
301 Если (bCanDisable)
303   Возвращает ECheckBoxState::Checked
306 Если (bCanEnable)
308   Возвращает ECheckBoxState::Unchecked
312 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-748841"></a>

## SStateTreeView::BindCommands::__anonaa5668300202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 315 · function

```
SStateTreeView::BindCommands::__anonaa5668300202
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — [this]
316 Возвращает CanEnableStates() || CanDisableStates()
```

<a id="sym-748842"></a>

## SStateTreeView::BindCommands::__anonaa5668300302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 323 · function

```
SStateTreeView::BindCommands::__anonaa5668300302
```

Лямбда AST · строки 323–328

```
322 Захват лямбды — [this]
324 Если (StateTreeViewModel)
326   Вызывает StateTreeViewModel->HandleEnableStateBreakpoint(EStateTreeBreakpointType::OnEnter)
```

<a id="sym-748843"></a>

## SStateTreeView::BindCommands::__anonaa5668300402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 330 · function

```
SStateTreeView::BindCommands::__anonaa5668300402
```

Лямбда AST · строки 330–334

```
329 Захват лямбды — [this]
331 Возвращает (StateTreeViewModel) && (StateTreeViewModel->CanAddStateBreakpoint(EStateTreeBreakpointType::OnEnter) || StateTreeViewModel->CanRemoveStateBreakpoint(EStateTreeBreakpointType::OnEnter))
```

<a id="sym-748844"></a>

## SStateTreeView::BindCommands::__anonaa5668300502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 336 · function

```
SStateTreeView::BindCommands::__anonaa5668300502
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — [this]
337 Возвращает StateTreeViewModel ? StateTreeViewModel->GetStateBreakpointCheckState(EStateTreeBreakpointType::OnEnter) : ECheckBoxState::Unchecked
```

<a id="sym-748845"></a>

## SStateTreeView::BindCommands::__anonaa5668300602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 340 · function

```
SStateTreeView::BindCommands::__anonaa5668300602
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — [this]
341 Возвращает StateTreeViewModel.IsValid()
```

<a id="sym-748846"></a>

## SStateTreeView::BindCommands::__anonaa5668300702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 347 · function

```
SStateTreeView::BindCommands::__anonaa5668300702
```

Лямбда AST · строки 347–352

```
346 Захват лямбды — [this]
348 Если (StateTreeViewModel)
350   Вызывает StateTreeViewModel->HandleEnableStateBreakpoint(EStateTreeBreakpointType::OnExit)
```

<a id="sym-748847"></a>

## SStateTreeView::BindCommands::__anonaa5668300802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 354 · function

```
SStateTreeView::BindCommands::__anonaa5668300802
```

Лямбда AST · строки 354–358

```
353 Захват лямбды — [this]
355 Возвращает (StateTreeViewModel) && (StateTreeViewModel->CanAddStateBreakpoint(EStateTreeBreakpointType::OnExit) || StateTreeViewModel->CanRemoveStateBreakpoint(EStateTreeBreakpointType::OnExit))
```

<a id="sym-748848"></a>

## SStateTreeView::BindCommands::__anonaa5668300902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 360 · function

```
SStateTreeView::BindCommands::__anonaa5668300902
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — [this]
361 Возвращает StateTreeViewModel ? StateTreeViewModel->GetStateBreakpointCheckState(EStateTreeBreakpointType::OnExit) : ECheckBoxState::Unchecked
```

<a id="sym-748849"></a>

## SStateTreeView::BindCommands::__anonaa5668300a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 364 · function

```
SStateTreeView::BindCommands::__anonaa5668300a02
```

Лямбда AST · строки 364–366

```
363 Захват лямбды — [this]
365 Возвращает StateTreeViewModel.IsValid()
```

<a id="sym-748850"></a>

## SStateTreeView::HasSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 370 · function

```
bool SStateTreeView::HasSelection() const
```

AST · строки 370–373

```
372 Возвращает StateTreeViewModel && StateTreeViewModel->HasSelection()
```

<a id="sym-748851"></a>

## SStateTreeView::CanPasteStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 375 · function

```
bool SStateTreeView::CanPasteStates() const
```

AST · строки 375–380

```
377 Возвращает StateTreeViewModel && StateTreeViewModel->HasSelection() && StateTreeViewModel->CanPasteStatesFromClipboard()
```

<a id="sym-748852"></a>

## SStateTreeView::CanEnableStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 382 · function

```
bool SStateTreeView::CanEnableStates() const
```

AST · строки 382–387

```
384 Возвращает StateTreeViewModel && StateTreeViewModel->HasSelection() && StateTreeViewModel->CanEnableStates()
```

<a id="sym-748853"></a>

## SStateTreeView::CanDisableStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 389 · function

```
bool SStateTreeView::CanDisableStates() const
```

AST · строки 389–394

```
391 Возвращает StateTreeViewModel && StateTreeViewModel->HasSelection() && StateTreeViewModel->CanDisableStates()
```

<a id="sym-748854"></a>

## SStateTreeView::CanPasteNodesToSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 396 · function

```
bool SStateTreeView::CanPasteNodesToSelectedStates() const
```

AST · строки 396–399

```
398 Возвращает StateTreeViewModel && StateTreeViewModel->HasSelection() && StateTreeViewModel->CanPasteNodesToSelectedStates()
```

<a id="sym-748855"></a>

## SStateTreeView::OnKeyDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 401 · function

```
FReply SStateTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 401–411

```
403 Если (CommandList->ProcessCommandBindings(InKeyEvent))
405   Возвращает FReply::Handled()
407 Иначе
409   Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-748856"></a>

## SStateTreeView::SavePersistentExpandedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 413 · function

```
void SStateTreeView::SavePersistentExpandedStates()
```

AST · строки 413–423

```
415 Если (!StateTreeViewModel)
417   Завершает вызов без значения
420 Объявляет — TSet<TWeakObjectPtr<UStateTreeState>> ExpandedStates;
421 Вызывает TreeView->GetExpandedItems(ExpandedStates)
422 Вызывает StateTreeViewModel->SetPersistentExpandedStates(ExpandedStates)
```

<a id="sym-748857"></a>

## SStateTreeView::Tick

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 425 · function

```
void SStateTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 425–440

```
427 Если (bItemsDirty)
429   Вызывает UpdateTree(/*bExpandPersistent*/true)
432 Если (RequestedRenameState && !TreeView->IsPendingRefresh())
434   Если (TSharedPtr<SStateTreeViewRow> Row = StaticCastSharedPtr<SStateTreeViewRow>(TreeView->WidgetFromItem(RequestedRenameState)))
436     Вызывает Row->RequestRename()
438   Записывает в RequestedRenameState значение nullptr
```

<a id="sym-748858"></a>

## SStateTreeView::UpdateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 442 · function

```
void SStateTreeView::UpdateTree(bool bExpandPersistent)
```

AST · строки 442–482

```
444 Если (!StateTreeViewModel)
446   Завершает вызов без значения
449 Объявляет — TSet<TWeakObjectPtr<UStateTreeState>> ExpandedStates;
450 Если (bExpandPersistent)
453   Вызывает StateTreeViewModel->GetPersistentExpandedStates(ExpandedStates)
455 Иначе
458   Вызывает TreeView->GetExpandedItems(ExpandedStates)
462 Объявляет — TArray<TWeakObjectPtr<UStateTreeState>> SelectedStates;
463 Вызывает StateTreeViewModel->GetSelectedStates(SelectedStates)
466 Вызывает StateTreeViewModel->GetSubTrees(Subtrees)
467 Вызывает TreeView->SetTreeItemsSource(&Subtrees)
470 Перебор — for (const TWeakObjectPtr<UStateTreeState>& State : ExpandedStates)
472   Вызывает TreeView->SetItemExpansion(State, true)
476 Вызывает TreeView->ClearSelection()
477 Вызывает TreeView->SetItemSelection(SelectedStates, true)
479 Вызывает TreeView->RequestTreeRefresh()
481 Записывает в bItemsDirty значение false
```

<a id="sym-748859"></a>

## SStateTreeView::HandleUserSettingsChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 484 · function

```
void SStateTreeView::HandleUserSettingsChanged()
```

Передаёт управление TreeView->RebuildList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 484–487

```
486 Вызывает TreeView->RebuildList()
```

<a id="sym-748860"></a>

## SStateTreeView::HandleModelAssetChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 489 · function

```
void SStateTreeView::HandleModelAssetChanged()
```

AST · строки 489–496

```
492 Записывает в bItemsDirty значение true
495 Вызывает TreeView->RebuildList()
```

<a id="sym-748861"></a>

## SStateTreeView::HandleModelStatesRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 498 · function

```
void SStateTreeView::HandleModelStatesRemoved(const TSet<UStateTreeState * > & AffectedParents)
```

Выполняет присваивание bItemsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 498–501

```
500 Записывает в bItemsDirty значение true
```

<a id="sym-748862"></a>

## SStateTreeView::HandleModelStatesMoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 503 · function

```
void SStateTreeView::HandleModelStatesMoved(const TSet<UStateTreeState * > & AffectedParents,const TSet<UStateTreeState * > & MovedStates)
```

Выполняет присваивание bItemsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 503–506

```
505 Записывает в bItemsDirty значение true
```

<a id="sym-748863"></a>

## SStateTreeView::HandleModelStateAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 508 · function

```
void SStateTreeView::HandleModelStateAdded(UStateTreeState * ParentState,UStateTreeState * NewState)
```

AST · строки 508–519

```
510 Записывает в bItemsDirty значение true
513 Записывает в RequestedRenameState значение NewState
515 Если (StateTreeViewModel.IsValid())
517   Вызывает StateTreeViewModel->SetSelection(NewState)
```

<a id="sym-748864"></a>

## SStateTreeView::HandleModelStatesChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 521 · function

```
void SStateTreeView::HandleModelStatesChanged(const TSet<UStateTreeState * > & AffectedStates,const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 521–534

```
527 Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, Tasks) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, EnterConditions) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, bHasRequiredEventToEnter) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, RequiredEventToEnter))
532   Вызывает TreeView->RebuildList()
```

<a id="sym-748865"></a>

## SStateTreeView::HandleModelStateNodesChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 536 · function

```
void SStateTreeView::HandleModelStateNodesChanged(const UStateTreeState * AffectedState)
```

Передаёт управление TreeView->RebuildList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 536–539

```
538 Вызывает TreeView->RebuildList()
```

<a id="sym-748866"></a>

## SStateTreeView::HandleModelSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 541 · function

```
void SStateTreeView::HandleModelSelectionChanged(const TArray<TWeakObjectPtr<UStateTreeState>> & SelectedStates)
```

AST · строки 541–559

```
543 Если (bUpdatingSelection)
545   Завершает вызов без значения
548 Вызывает TreeView->ClearSelection()
550 Если (SelectedStates.Num() > 0)
552   Вызывает TreeView->SetItemSelection(SelectedStates, /*bSelected*/true)
554   Если (SelectedStates.Num() == 1)
556     Вызывает TreeView->RequestScrollIntoView(SelectedStates[0])
```

<a id="sym-748867"></a>

## SStateTreeView::HandleGenerateRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 562 · function

```
TSharedRef<ITableRow> SStateTreeView::HandleGenerateRow(TWeakObjectPtr<UStateTreeState> InState,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 562–565

```
564 Возвращает SNew(SStateTreeViewRow, InOwnerTableView, InState, ViewBox, StateTreeViewModel.ToSharedRef())
```

<a id="sym-748868"></a>

## SStateTreeView::HandleGetChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 567 · function

```
void SStateTreeView::HandleGetChildren(TWeakObjectPtr<UStateTreeState> InParent,TArray<TWeakObjectPtr<UStateTreeState>> & OutChildren)
```

AST · строки 567–573

```
569 Если (const UStateTreeState* Parent = InParent.Get())
571   Вызывает OutChildren.Append(Parent->Children)
```

<a id="sym-748869"></a>

## SStateTreeView::HandleTreeSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 575 · function

```
void SStateTreeView::HandleTreeSelectionChanged(TWeakObjectPtr<UStateTreeState> InSelectedItem,ESelectInfo::Type SelectionType)
```

AST · строки 575–593

```
577 Если (!StateTreeViewModel)
579   Завершает вызов без значения
583 Если (SelectionType == ESelectInfo::Direct)
585   Завершает вызов без значения
588 Объявляет — TArray<TWeakObjectPtr<UStateTreeState>> SelectedItems = TreeView->GetSelectedItems();
590 Записывает в bUpdatingSelection значение true
591 Вызывает StateTreeViewModel->SetSelection(SelectedItems)
592 Записывает в bUpdatingSelection значение false
```

<a id="sym-748870"></a>

## SStateTreeView::HandleTreeExpansionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 595 · function

```
void SStateTreeView::HandleTreeExpansionChanged(TWeakObjectPtr<UStateTreeState> InSelectedItem,bool bExpanded)
```

AST · строки 595–603

```
599 Если (UStateTreeState* State = InSelectedItem.Get())
601   Записывает в State->bExpanded значение bExpanded
```

<a id="sym-748871"></a>

## SStateTreeView::HandleGenerateSettingsMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 605 · function

```
TSharedRef<SWidget> SStateTreeView::HandleGenerateSettingsMenu()
```

AST · строки 605–695

```
607 Объявляет — FDetailsViewArgs DetailsViewArgs;
608 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
609 Записывает в DetailsViewArgs.bLockable значение false
610 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
611 Записывает в DetailsViewArgs.bAllowSearch значение false
612 Записывает в DetailsViewArgs.bShowOptions значение false
613 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
614 Записывает в DetailsViewArgs.ViewIdentifier значение NAME_None
616 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
617 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
619 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UStateTreeEditorUserSettings::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([]() { class FStateTreeEditorUserSettingsDetailsCustomication : public IDetailCustomization { public: virtual void CustomizeDetails(IDetailLayoutBuilder& DetailLayout) override { DetailLayout.HideCategory("OtherStuff"); { auto FindProperty = [](TArrayView<TSharedRef<IPropertyHandle>> AllProperties, FName PropertyToFind) { return AllProperties.FindByPredicate( [PropertyToFind](TSharedRef<IPropertyHandle>& Other) { return Other->GetProperty()->GetFName() == PropertyToFind; }); }; { IDetailCategoryBuilder& CategoryBuilder = DetailLayout.EditCategory("State View"); TArray<TSharedRef<IPropertyHandle>> AllProperties; CategoryBuilder.GetDefaultProperties(AllProperties); TSharedRef<IPropertyHandle>* FoundProperty = FindProperty(AllProperties, "StatesViewDisplayNodeType"); if (ensure(FoundProperty)) { CategoryBuilder.AddProperty(*FoundProperty).CustomWidget() .NameContent() [ (*FoundProperty)->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEnumComboBox, StaticEnum<EStateTreeEditorUserSettingsNodeType>()) .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateLambda([](int32 NewValue, ESelectInfo::Type) { GetMutableDefault<UStateTreeEditorUserSettings>()->SetStatesViewDisplayNodeType((EStateTreeEditorUserSettingsNodeType)NewValue); })) .CurrentValue(MakeAttributeLambda([]() { return (int32)GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewDisplayNodeType(); })) .Font(IDetailLayoutBuilder::GetDetailFont()) ]; } } { IDetailCategoryBuilder& CategoryBuilder = DetailLayout.EditCategory("Details View"); TArray<TSharedRef<IPropertyHandle>> AllProperties; CategoryBuilder.GetDefaultProperties(AllProperties); TSharedRef<IPropertyHandle>* FoundProperty = FindProperty(AllProperties, "DetailsViewDisplayCount"); if (ensure(FoundProperty)) { CategoryBuilder.AddProperty(*FoundProperty).CustomWidget() .NameContent() [ (*FoundProperty)->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEnumComboBox, StaticEnum<EStateTreeEditorUserSettingsNodeType>()) .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateLambda([](int32 NewValue, ESelectInfo::Type) { GetMutableDefault<UStateTreeEditorUserSettings>()->SetDetailsViewDisplayCount((EStateTreeEditorUserSettingsNodeType)NewValue); })) .CurrentValue(MakeAttributeLambda([]() { return (int32)GetDefault<UStateTreeEditorUserSettings>()->GetDetailsViewDisplayCount(); })) .Font(IDetailLayoutBuilder::GetDetailFont()) ]; } } } } }; return MakeShared<FStateTreeEditorUserSettingsDetailsCustomication>(); }))
693 Вызывает DetailsView->SetObject(GetMutableDefault<UStateTreeEditorUserSettings>())
694 Возвращает DetailsView
```

<a id="sym-748872"></a>

## SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 620 · function

```
SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02()
```

Лямбда AST · строки 620–691

```
619 Захват лямбды — []
621 Операция — class FStateTreeEditorUserSettingsDetailsCustomication : public IDetailCustomization { public: virtual void CustomizeDetails(IDetailLayoutBuilder& DetailLayout) override { DetailLayout.HideCategory("OtherStuff"); { auto FindProperty = [](TArrayView<TSharedRef<IPropertyHandle>> AllProperties, FName PropertyToFind) { return AllProperties.FindByPredicate( [PropertyToFind](TSharedRef<IPropertyHandle>& Other) { return Other->GetProperty()->GetFName() == PropertyToFind; }); }; { IDetailCategoryBuilder& CategoryBuilder = DetailLayout.EditCategory("State View"); TArray<TSharedRef<IPropertyHandle>> AllProperties; CategoryBuilder.GetDefaultProperties(AllProperties); TSharedRef<IPropertyHandle>* FoundProperty = FindProperty(AllProperties, "StatesViewDisplayNodeType"); if (ensure(FoundProperty)) { CategoryBuilder.AddProperty(*FoundProperty).CustomWidget() .NameContent() [ (*FoundProperty)->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEnumComboBox, StaticEnum<EStateTreeEditorUserSettingsNodeType>()) .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateLambda([](int32 NewValue, ESelectInfo::Type) { GetMutableDefault<UStateTreeEditorUserSettings>()->SetStatesViewDisplayNodeType((EStateTreeEditorUserSettingsNodeType)NewValue); })) .CurrentValue(MakeAttributeLambda([]() { return (int32)GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewDisplayNodeType(); })) .Font(IDetailLayoutBuilder::GetDetailFont()) ]; } } { IDetailCategoryBuilder& CategoryBuilder = DetailLayout.EditCategory("Details View"); TArray<TSharedRef<IPropertyHandle>> AllProperties; CategoryBuilder.GetDefaultProperties(AllProperties); TSharedRef<IPropertyHandle>* FoundProperty = FindProperty(AllProperties, "DetailsViewDisplayCount"); if (ensure(FoundProperty)) { CategoryBuilder.AddProperty(*FoundProperty).CustomWidget() .NameContent() [ (*FoundProperty)->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEnumComboBox, StaticEnum<EStateTreeEditorUserSettingsNodeType>()) .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateLambda([](int32 NewValue, ESelectInfo::Type) { GetMutableDefault<UStateTreeEditorUserSettings>()->SetDetailsViewDisplayCount((EStateTreeEditorUserSettingsNodeType)NewValue); })) .CurrentValue(MakeAttributeLambda([]() { return (int32)GetDefault<UStateTreeEditorUserSettings>()->GetDetailsViewDisplayCount(); })) .Font(IDetailLayoutBuilder::GetDetailFont()) ]; } } } } }
690 Возвращает MakeShared<FStateTreeEditorUserSettingsDetailsCustomication>()
```

<a id="sym-748873"></a>

## SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 624 · function

```
void SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 624–688

```
626 Вызывает DetailLayout.HideCategory("OtherStuff")
628 Объявляет — auto FindProperty = [](TArrayView<TSharedRef<IPropertyHandle>> AllProperties, FName PropertyToFind) { return AllProperties.FindByPredicate( [PropertyToFind](TSharedRef<IPropertyHandle>& Other) { return Other->GetProperty()->GetFName() == PropertyToFind; }); };
638 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailLayout.EditCategory("State View");
639 Объявляет — TArray<TSharedRef<IPropertyHandle>> AllProperties;
640 Вызывает CategoryBuilder.GetDefaultProperties(AllProperties)
642 Объявляет — TSharedRef<IPropertyHandle>* FoundProperty = FindProperty(AllProperties, "StatesViewDisplayNodeType");
643 Если (ensure(FoundProperty))
645   Операция — CategoryBuilder.AddProperty(*FoundProperty).CustomWidget() .NameContent() [ (*FoundProperty)->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEnumComboBox, StaticEnum<EStateTreeEditorUserSettingsNodeType>()) .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateLambda([](int32 NewValue, ESelectInfo::Type) { GetMutableDefault<UStateTreeEditorUserSettings>()->SetStatesViewDisplayNodeType((EStateTreeEditorUserSettingsNodeType)NewValue); })) .CurrentValue(MakeAttributeLambda([]() { return (int32)GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewDisplayNodeType(); })) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
663 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailLayout.EditCategory("Details View");
664 Объявляет — TArray<TSharedRef<IPropertyHandle>> AllProperties;
665 Вызывает CategoryBuilder.GetDefaultProperties(AllProperties)
667 Объявляет — TSharedRef<IPropertyHandle>* FoundProperty = FindProperty(AllProperties, "DetailsViewDisplayCount");
668 Если (ensure(FoundProperty))
670   Операция — CategoryBuilder.AddProperty(*FoundProperty).CustomWidget() .NameContent() [ (*FoundProperty)->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEnumComboBox, StaticEnum<EStateTreeEditorUserSettingsNodeType>()) .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateLambda([](int32 NewValue, ESelectInfo::Type) { GetMutableDefault<UStateTreeEditorUserSettings>()->SetDetailsViewDisplayCount((EStateTreeEditorUserSettingsNodeType)NewValue); })) .CurrentValue(MakeAttributeLambda([]() { return (int32)GetDefault<UStateTreeEditorUserSettings>()->GetDetailsViewDisplayCount(); })) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-748874"></a>

## SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails::__anonaa5668300c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 629 · function

```
SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails::__anonaa5668300c02(TArrayView<TSharedRef<IPropertyHandle>> AllProperties, FName PropertyToFind)
```

Лямбда AST · строки 629–635

```
628 Захват лямбды — []
630 Возвращает AllProperties.FindByPredicate( [PropertyToFind](TSharedRef<IPropertyHandle>& Other) { return Other->GetProperty()->GetFName() == PropertyToFind; })
```

<a id="sym-748875"></a>

## SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails::__anonaa5668300c02::__anonaa5668300d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 632 · function

```
SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails::__anonaa5668300c02::__anonaa5668300d02(TSharedRef<IPropertyHandle>& Other)
```

Лямбда AST · строки 632–634

```
631 Захват лямбды — [PropertyToFind]
633 Возвращает Other->GetProperty()->GetFName() == PropertyToFind
```

<a id="sym-748876"></a>

## SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails::__anonaa5668300e02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 654 · function

```
SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails::__anonaa5668300e02(int32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 654–656

```
653 Захват лямбды — []
655 Вызывает GetMutableDefault<UStateTreeEditorUserSettings>()->SetStatesViewDisplayNodeType((EStateTreeEditorUserSettingsNodeType)NewValue)
```

<a id="sym-748877"></a>

## SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails::__anonaa5668300f02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 657 · function

```
SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails::__anonaa5668300f02()
```

Лямбда AST · строки 657–657

```
657 Захват лямбды — []
657 Возвращает (int32)GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewDisplayNodeType()
```

<a id="sym-748878"></a>

## SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails::__anonaa5668301002

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 679 · function

```
SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails::__anonaa5668301002(int32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 679–681

```
678 Захват лямбды — []
680 Вызывает GetMutableDefault<UStateTreeEditorUserSettings>()->SetDetailsViewDisplayCount((EStateTreeEditorUserSettingsNodeType)NewValue)
```

<a id="sym-748879"></a>

## SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails::__anonaa5668301102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 682 · function

```
SStateTreeView::HandleGenerateSettingsMenu::__anonaa5668300b02::FStateTreeEditorUserSettingsDetailsCustomication::CustomizeDetails::__anonaa5668301102()
```

Лямбда AST · строки 682–682

```
682 Захват лямбды — []
682 Возвращает (int32)GetDefault<UStateTreeEditorUserSettings>()->GetDetailsViewDisplayCount()
```

<a id="sym-748880"></a>

## SStateTreeView::HandleContextMenuOpening

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 697 · function

```
TSharedPtr<SWidget> SStateTreeView::HandleContextMenuOpening()
```

AST · строки 697–749

```
699 Если (!StateTreeViewModel)
701   Возвращает nullptr
704 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
706 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddState", "Add State"), FText(), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().AddSiblingState); MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().AddChildState); }), /*bInOpenSubMenuOnClick =*/false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus") )
718 Вызывает MenuBuilder.AddSeparator()
720 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().CutStates)
721 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().CopyStates)
723 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Paste", "Paste"), FText(), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().PasteStatesAsSiblings); MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().PasteStatesAsChildren); MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().PasteNodesToSelectedStates); }), /*bInOpenSubMenuOnClick =*/false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste") )
736 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().DuplicateStates)
737 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().DeleteStates)
738 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().RenameState)
739 Вызывает MenuBuilder.AddSeparator()
740 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().EnableStates)
742 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
743   Вызывает MenuBuilder.AddSeparator()
744   Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().EnableOnEnterStateBreakpoint)
745   Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().EnableOnExitStateBreakpoint)
748 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-748881"></a>

## SStateTreeView::HandleContextMenuOpening::__anonaa5668301202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 710 · function

```
SStateTreeView::HandleContextMenuOpening::__anonaa5668301202(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 710–713

```
709 Захват лямбды — [this]
711 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().AddSiblingState)
712 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().AddChildState)
```

<a id="sym-748882"></a>

## SStateTreeView::HandleContextMenuOpening::__anonaa5668301302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 727 · function

```
SStateTreeView::HandleContextMenuOpening::__anonaa5668301302(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 727–731

```
726 Захват лямбды — [this]
728 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().PasteStatesAsSiblings)
729 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().PasteStatesAsChildren)
730 Вызывает MenuBuilder.AddMenuEntry(FStateTreeEditorCommands::Get().PasteNodesToSelectedStates)
```

<a id="sym-748883"></a>

## SStateTreeView::HandleAddStateButton

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 752 · function

```
FReply SStateTreeView::HandleAddStateButton()
```

AST · строки 752–783

```
754 Если (StateTreeViewModel == nullptr)
756   Возвращает FReply::Handled()
759 Объявляет — TArray<UStateTreeState*> SelectedStates;
760 Вызывает StateTreeViewModel->GetSelectedStates(SelectedStates)
761 Объявляет — UStateTreeState* FirstSelectedState = SelectedStates.Num() > 0 ? SelectedStates[0] : nullptr;
763 Если (FirstSelectedState != nullptr)
766   Если (FirstSelectedState->Parent == nullptr)
768     Вызывает StateTreeViewModel->AddChildState(FirstSelectedState)
769     Вызывает TreeView->SetItemExpansion(FirstSelectedState, true)
771   Иначе
773     Вызывает StateTreeViewModel->AddState(FirstSelectedState)
776 Иначе
779   Вызывает StateTreeViewModel->AddState(nullptr)
782 Возвращает FReply::Handled()
```

<a id="sym-748884"></a>

## SStateTreeView::GetFirstSelectedState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 785 · function

```
UStateTreeState * SStateTreeView::GetFirstSelectedState() const
```

AST · строки 785–793

```
787 Объявляет — TArray<UStateTreeState*> SelectedStates;
788 Если (StateTreeViewModel)
790   Вызывает StateTreeViewModel->GetSelectedStates(SelectedStates)
792 Возвращает SelectedStates.IsEmpty() ? nullptr : SelectedStates[0]
```

<a id="sym-748885"></a>

## SStateTreeView::HandleAddSiblingState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 795 · function

```
void SStateTreeView::HandleAddSiblingState()
```

AST · строки 795–801

```
797 Если (StateTreeViewModel)
799   Вызывает StateTreeViewModel->AddState(GetFirstSelectedState())
```

<a id="sym-748886"></a>

## SStateTreeView::HandleAddChildState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 803 · function

```
void SStateTreeView::HandleAddChildState()
```

AST · строки 803–814

```
805 Если (StateTreeViewModel)
807   Объявляет — UStateTreeState* ParentState = GetFirstSelectedState();
808   Если (ParentState)
810     Вызывает StateTreeViewModel->AddChildState(ParentState)
811     Вызывает TreeView->SetItemExpansion(ParentState, true)
```

<a id="sym-748887"></a>

## SStateTreeView::HandleCutSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 816 · function

```
void SStateTreeView::HandleCutSelectedStates()
```

AST · строки 816–823

```
818 Если (StateTreeViewModel)
820   Вызывает StateTreeViewModel->CopySelectedStates()
821   Вызывает StateTreeViewModel->RemoveSelectedStates()
```

<a id="sym-748888"></a>

## SStateTreeView::HandleCopySelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 825 · function

```
void SStateTreeView::HandleCopySelectedStates()
```

AST · строки 825–831

```
827 Если (StateTreeViewModel)
829   Вызывает StateTreeViewModel->CopySelectedStates()
```

<a id="sym-748889"></a>

## SStateTreeView::HandlePasteStatesAsSiblings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 833 · function

```
void SStateTreeView::HandlePasteStatesAsSiblings()
```

AST · строки 833–839

```
835 Если (StateTreeViewModel)
837   Вызывает StateTreeViewModel->PasteStatesFromClipboard(GetFirstSelectedState())
```

<a id="sym-748890"></a>

## SStateTreeView::HandlePasteStatesAsChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 841 · function

```
void SStateTreeView::HandlePasteStatesAsChildren()
```

AST · строки 841–847

```
843 Если (StateTreeViewModel)
845   Вызывает StateTreeViewModel->PasteStatesAsChildrenFromClipboard(GetFirstSelectedState())
```

<a id="sym-748891"></a>

## SStateTreeView::HandleDuplicateSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 849 · function

```
void SStateTreeView::HandleDuplicateSelectedStates()
```

AST · строки 849–855

```
851 Если (StateTreeViewModel)
853   Вызывает StateTreeViewModel->DuplicateSelectedStates()
```

<a id="sym-748892"></a>

## SStateTreeView::HandlePasteNodesToState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 857 · function

```
void SStateTreeView::HandlePasteNodesToState()
```

AST · строки 857–863

```
859 Если (StateTreeViewModel)
861   Вызывает StateTreeViewModel->PasteNodesToSelectedStates()
```

<a id="sym-748893"></a>

## SStateTreeView::HandleDeleteStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 865 · function

```
void SStateTreeView::HandleDeleteStates()
```

AST · строки 865–871

```
867 Если (StateTreeViewModel)
869   Вызывает StateTreeViewModel->RemoveSelectedStates()
```

<a id="sym-748894"></a>

## SStateTreeView::HandleRenameState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 873 · function

```
void SStateTreeView::HandleRenameState()
```

AST · строки 873–876

```
875 Записывает в RequestedRenameState значение GetFirstSelectedState()
```

<a id="sym-748895"></a>

## SStateTreeView::HandleEnableSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 878 · function

```
void SStateTreeView::HandleEnableSelectedStates()
```

AST · строки 878–892

```
880 Если (StateTreeViewModel)
883   Если (CanEnableStates())
885     Вызывает StateTreeViewModel->SetSelectedStatesEnabled(true)
887   Иначе
887     Если (CanDisableStates())
889       Вызывает StateTreeViewModel->SetSelectedStatesEnabled(false)
```

<a id="sym-748896"></a>

## SStateTreeView::HandleDisableSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 894 · function

```
void SStateTreeView::HandleDisableSelectedStates()
```

AST · строки 894–900

```
896 Если (StateTreeViewModel)
898   Вызывает StateTreeViewModel->SetSelectedStatesEnabled(false)
```

<a id="sym-748897"></a>

## SStateTreeView::GetViewModel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 902 · function

```
TSharedPtr<FStateTreeViewModel> SStateTreeView::GetViewModel() const
```

AST · строки 902–905

```
904 Возвращает StateTreeViewModel
```

<a id="sym-748898"></a>

## SStateTreeView::SetSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.cpp, строка 907 · function

```
void SStateTreeView::SetSelection(const TArray<TWeakObjectPtr<UStateTreeState>> & SelectedStates) const
```

AST · строки 907–923

```
909 Перебор — for (const TWeakObjectPtr<UStateTreeState>& WeakState : SelectedStates)
911   Если (const UStateTreeState* SelectedState = WeakState.Get())
913     Объявляет — UStateTreeState* ParentState = SelectedState->Parent;
914     Цикл с условием — while (ParentState)
916       Объявляет — constexpr bool bShouldExpandItem(true);
917       Вызывает TreeView->SetItemExpansion(ParentState, bShouldExpandItem)
918       Записывает в ParentState значение ParentState->Parent
922 Вызывает StateTreeViewModel->SetSelection(SelectedStates)
```

<a id="sym-748899"></a>

## SStateTreeView::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 21 · function

```
SStateTreeView::SLATE_BEGIN_ARGS(SStateTreeView)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-748900"></a>

## SStateTreeView::SStateTreeView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 24 · prototype

```
SLATE_END_ARGS () SStateTreeView::SStateTreeView()
```

Реализация для этой записи пока не установлена.

<a id="sym-748901"></a>

## SStateTreeView::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 27 · prototype

```
void SStateTreeView::Construct(const FArguments & InArgs,TSharedRef<FStateTreeViewModel> StateTreeViewModel,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0749.md#sym-748838)

<a id="sym-748902"></a>

## SStateTreeView::SavePersistentExpandedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 29 · prototype

```
void SStateTreeView::SavePersistentExpandedStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748856)

<a id="sym-748903"></a>

## SStateTreeView::GetViewModel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 31 · prototype

```
TSharedPtr<FStateTreeViewModel> SStateTreeView::GetViewModel() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748897)

<a id="sym-748904"></a>

## SStateTreeView::SetSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 33 · prototype

```
void SStateTreeView::SetSelection(const TArray<TWeakObjectPtr<UStateTreeState>> & SelectedStates) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748898)

<a id="sym-748905"></a>

## SStateTreeView::OnKeyDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 36 · prototype

```
FReply SStateTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0749.md#sym-748855)

<a id="sym-748906"></a>

## SStateTreeView::Tick

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 37 · prototype

```
void SStateTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0749.md#sym-748857)

<a id="sym-748907"></a>

## SStateTreeView::UpdateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 39 · prototype

```
void SStateTreeView::UpdateTree(bool bExpandPersistent=false)
```

[Разбор связанной реализации](symbols-0749.md#sym-748858)

<a id="sym-748908"></a>

## SStateTreeView::HandleUserSettingsChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 42 · prototype

```
void SStateTreeView::HandleUserSettingsChanged()
```

[Разбор связанной реализации](symbols-0749.md#sym-748859)

Комментарий исходника

```
~ Editor/User settings handlers
```

<a id="sym-748909"></a>

## SStateTreeView::HandleModelAssetChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 45 · prototype

```
void SStateTreeView::HandleModelAssetChanged()
```

[Разбор связанной реализации](symbols-0749.md#sym-748860)

Комментарий исходника

```
~ ViewModel handlers
```

<a id="sym-748910"></a>

## SStateTreeView::HandleModelStatesRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 46 · prototype

```
void SStateTreeView::HandleModelStatesRemoved(const TSet<UStateTreeState * > & AffectedParents)
```

[Разбор связанной реализации](symbols-0749.md#sym-748861)

<a id="sym-748911"></a>

## SStateTreeView::HandleModelStatesMoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 47 · prototype

```
void SStateTreeView::HandleModelStatesMoved(const TSet<UStateTreeState * > & AffectedParents,const TSet<UStateTreeState * > & MovedStates)
```

[Разбор связанной реализации](symbols-0749.md#sym-748862)

<a id="sym-748912"></a>

## SStateTreeView::HandleModelStateAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 48 · prototype

```
void SStateTreeView::HandleModelStateAdded(UStateTreeState * ParentState,UStateTreeState * NewState)
```

[Разбор связанной реализации](symbols-0749.md#sym-748863)

<a id="sym-748913"></a>

## SStateTreeView::HandleModelStatesChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 49 · prototype

```
void SStateTreeView::HandleModelStatesChanged(const TSet<UStateTreeState * > & AffectedStates,const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0749.md#sym-748864)

<a id="sym-748914"></a>

## SStateTreeView::HandleModelStateNodesChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 50 · prototype

```
void SStateTreeView::HandleModelStateNodesChanged(const UStateTreeState * AffectedState)
```

[Разбор связанной реализации](symbols-0749.md#sym-748865)

<a id="sym-748915"></a>

## SStateTreeView::HandleModelSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 51 · prototype

```
void SStateTreeView::HandleModelSelectionChanged(const TArray<TWeakObjectPtr<UStateTreeState>> & SelectedStates)
```

[Разбор связанной реализации](symbols-0749.md#sym-748866)

<a id="sym-748916"></a>

## SStateTreeView::HandleGenerateRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 54 · prototype

```
TSharedRef<ITableRow> SStateTreeView::HandleGenerateRow(TWeakObjectPtr<UStateTreeState> InState,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0749.md#sym-748867)

Комментарий исходника

```
~ Treeview handlers
```

<a id="sym-748917"></a>

## SStateTreeView::HandleGetChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 55 · prototype

```
void SStateTreeView::HandleGetChildren(TWeakObjectPtr<UStateTreeState> InParent,TArray<TWeakObjectPtr<UStateTreeState>> & OutChildren)
```

[Разбор связанной реализации](symbols-0749.md#sym-748868)

<a id="sym-748918"></a>

## SStateTreeView::HandleTreeSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 56 · prototype

```
void SStateTreeView::HandleTreeSelectionChanged(TWeakObjectPtr<UStateTreeState> InSelectedItem,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0749.md#sym-748869)

<a id="sym-748919"></a>

## SStateTreeView::HandleTreeExpansionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 57 · prototype

```
void SStateTreeView::HandleTreeExpansionChanged(TWeakObjectPtr<UStateTreeState> InSelectedItem,bool bExpanded)
```

[Разбор связанной реализации](symbols-0749.md#sym-748870)

<a id="sym-748920"></a>

## SStateTreeView::HandleContextMenuOpening

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 59 · prototype

```
TSharedPtr<SWidget> SStateTreeView::HandleContextMenuOpening()
```

[Разбор связанной реализации](symbols-0749.md#sym-748880)

<a id="sym-748921"></a>

## SStateTreeView::HandleGenerateSettingsMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 60 · prototype

```
TSharedRef<SWidget> SStateTreeView::HandleGenerateSettingsMenu()
```

[Разбор связанной реализации](symbols-0749.md#sym-748871)

<a id="sym-748922"></a>

## SStateTreeView::GetFirstSelectedState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 64 · prototype

```
UStateTreeState * SStateTreeView::GetFirstSelectedState() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748884)

Комментарий исходника

```
~ Action handlers
~ @todo: these are also defined in the outliner, figure out how to share code.
```

<a id="sym-748923"></a>

## SStateTreeView::HandleAddStateButton

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 65 · prototype

```
FReply SStateTreeView::HandleAddStateButton()
```

[Разбор связанной реализации](symbols-0749.md#sym-748883)

<a id="sym-748924"></a>

## SStateTreeView::HandleAddSiblingState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 66 · prototype

```
void SStateTreeView::HandleAddSiblingState()
```

[Разбор связанной реализации](symbols-0749.md#sym-748885)

<a id="sym-748925"></a>

## SStateTreeView::HandleAddChildState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 67 · prototype

```
void SStateTreeView::HandleAddChildState()
```

[Разбор связанной реализации](symbols-0749.md#sym-748886)

<a id="sym-748926"></a>

## SStateTreeView::HandleCutSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 68 · prototype

```
void SStateTreeView::HandleCutSelectedStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748887)

<a id="sym-748927"></a>

## SStateTreeView::HandleCopySelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 69 · prototype

```
void SStateTreeView::HandleCopySelectedStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748888)

<a id="sym-748928"></a>

## SStateTreeView::HandlePasteStatesAsSiblings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 70 · prototype

```
void SStateTreeView::HandlePasteStatesAsSiblings()
```

[Разбор связанной реализации](symbols-0749.md#sym-748889)

<a id="sym-748929"></a>

## SStateTreeView::HandlePasteStatesAsChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 71 · prototype

```
void SStateTreeView::HandlePasteStatesAsChildren()
```

[Разбор связанной реализации](symbols-0749.md#sym-748890)

<a id="sym-748930"></a>

## SStateTreeView::HandleDuplicateSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 72 · prototype

```
void SStateTreeView::HandleDuplicateSelectedStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748891)

<a id="sym-748931"></a>

## SStateTreeView::HandlePasteNodesToState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 73 · prototype

```
void SStateTreeView::HandlePasteNodesToState()
```

[Разбор связанной реализации](symbols-0749.md#sym-748892)

<a id="sym-748932"></a>

## SStateTreeView::HandleRenameState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 74 · prototype

```
void SStateTreeView::HandleRenameState()
```

[Разбор связанной реализации](symbols-0749.md#sym-748894)

<a id="sym-748933"></a>

## SStateTreeView::HandleDeleteStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 75 · prototype

```
void SStateTreeView::HandleDeleteStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748893)

<a id="sym-748934"></a>

## SStateTreeView::HandleEnableSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 76 · prototype

```
void SStateTreeView::HandleEnableSelectedStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748895)

<a id="sym-748935"></a>

## SStateTreeView::HandleDisableSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 77 · prototype

```
void SStateTreeView::HandleDisableSelectedStates()
```

[Разбор связанной реализации](symbols-0749.md#sym-748896)

<a id="sym-748936"></a>

## SStateTreeView::HasSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 79 · prototype

```
bool SStateTreeView::HasSelection() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748850)

<a id="sym-748937"></a>

## SStateTreeView::CanPasteStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 80 · prototype

```
bool SStateTreeView::CanPasteStates() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748851)

<a id="sym-748938"></a>

## SStateTreeView::CanEnableStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 81 · prototype

```
bool SStateTreeView::CanEnableStates() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748852)

<a id="sym-748939"></a>

## SStateTreeView::CanDisableStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 82 · prototype

```
bool SStateTreeView::CanDisableStates() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748853)

<a id="sym-748940"></a>

## SStateTreeView::CanPasteNodesToSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 83 · prototype

```
bool SStateTreeView::CanPasteNodesToSelectedStates() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748854)

<a id="sym-748941"></a>

## SStateTreeView::BindCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeView.h, строка 85 · prototype

```
void SStateTreeView::BindCommands()
```

[Разбор связанной реализации](symbols-0749.md#sym-748839)

<a id="sym-748942"></a>

## UE::StateTree::Editor::LerpColorSRGB

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 38 · function

```
FLinearColor UE::StateTree::Editor::LerpColorSRGB(const FLinearColor ColorA,FLinearColor ColorB,float T)
```

AST · строки 38–47

```
40 Объявляет — const FColor A = ColorA.ToFColorSRGB();
41 Объявляет — const FColor B = ColorB.ToFColorSRGB();
42 Возвращает FLinearColor(FColor( static_cast<uint8>(FMath::RoundToInt(static_cast<float>(A.R) * (1.f - T) + static_cast<float>(B.R) * T)), static_cast<uint8>(FMath::RoundToInt(static_cast<float>(A.G) * (1.f - T) + static_cast<float>(B.G) * T)), static_cast<uint8>(FMath::RoundToInt(static_cast<float>(A.B) * (1.f - T) + static_cast<float>(B.B) * T)), static_cast<uint8>(FMath::RoundToInt(static_cast<float>(A.A) * (1.f - T) + static_cast<float>(B.A) * T))))
```

<a id="sym-748943"></a>

## SStateTreeViewRow::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 52 · function

```
void SStateTreeViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TWeakObjectPtr<UStateTreeState> InState,const TSharedPtr<SScrollBox> & ViewBox,TSharedPtr<FStateTreeViewModel> InStateTreeViewModel)
```

AST · строки 52–373

```
54 Записывает в StateTreeViewModel значение InStateTreeViewModel
55 Записывает в WeakState значение InState
56 Объявляет — const UStateTreeState* State = InState.Get();
57 Записывает в WeakEditorData значение State != nullptr ? State->GetTypedOuter<UStateTreeEditorData>() : nullptr
59 Записывает в AssetChangedHandle значение StateTreeViewModel->GetOnAssetChanged().AddSP(this, &SStateTreeViewRow::HandleAssetChanged)
60 Записывает в StatesChangedHandle значение StateTreeViewModel->GetOnStatesChanged().AddSP(this, &SStateTreeViewRow::HandleStatesChanged)
62 Вызывает ConstructInternal(STableRow::FArguments() .OnDragDetected(this, &SStateTreeViewRow::HandleDragDetected) .OnDragLeave(this, &SStateTreeViewRow::HandleDragLeave) .OnCanAcceptDrop(this, &SStateTreeViewRow::HandleCanAcceptDrop) .OnAcceptDrop(this, &SStateTreeViewRow::HandleAcceptDrop) .Style(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTableRowStyle>("StateTree.Selection")) , InOwnerTableView)
70 Объявляет — TSharedPtr<SVerticalBox> StateAndTasksVerticalBox;
71 Объявляет — TSharedPtr<SHorizontalBox> StateHorizontalBox;
72 Объявляет — TSharedPtr<SBorder> FlagBorder;
74 Операция — this->ChildSlot .HAlign(HAlign_Fill) [ SNew(SBox) .MinDesiredWidth_Lambda([WeakOwnerViewBox = ViewBox.ToWeakPtr()]() { // Captured as weak ptr so we don't prevent our parent widget from being destroyed (circular pointer reference).
				if (const TSharedPtr<SScrollBox> OwnerViewBox = WeakOwnerViewBox.Pin())
				{
					// Make the row at least as wide as the view.
					// The -1 is needed or we'll see a scrollbar. return OwnerViewBox->GetTickSpaceGeometry().GetLocalSize().X - 1; } return 0.f; }) .Padding(FMargin(0, 0, 0, 0)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SStateTreeExpanderArrow, SharedThis(this)) .IndentAmount(24.f) .BaseIndentLevel(0) .ImageSize(FVector2f(16,16)) .ImagePadding(FMargin(9,14,0,0)) .Image(this, &SStateTreeViewRow::GetSelectorIcon) .ColorAndOpacity(FLinearColor(1, 1, 1, 0.2f)) .WireColorAndOpacity(FLinearColor(1, 1, 1, 0.2f)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(0, 6, 0, 6)) [ // State and tasks SAssignNew(StateAndTasksVerticalBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ // State SNew(SBox) .HeightOverride(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewStateRowHeight()) .HAlign(HAlign_Left) [ SAssignNew(StateHorizontalBox, SHorizontalBox) // State Box + SHorizontalBox::Slot() .VAlign(VAlign_Center) //.FillWidth(1.f) .AutoWidth() [ SNew(SBox) .HeightOverride(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewStateRowHeight()) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(FStateTreeEditorStyle::Get().GetBrush("StateTree.State.Border")) .BorderBackgroundColor(this, &SStateTreeViewRow::GetActiveStateColor) [ SNew(SBorder) .BorderImage(FStateTreeEditorStyle::Get().GetBrush("StateTree.State")) .BorderBackgroundColor(this, &SStateTreeViewRow::GetTitleColor, 1.0f, 0.0f) .Padding(FMargin(0.f, 0.f, 12.f, 0.f)) .IsEnabled_Lambda([InState] { const UStateTreeState* State = InState.Get(); return State != nullptr && State->bEnabled; }) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SHorizontalBox) // Sub tree marker + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0,0,0,0)) [ SNew(SBox) .WidthOverride(4.f) .HeightOverride(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewStateRowHeight()) .Visibility(this, &SStateTreeViewRow::GetSubTreeVisibility) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FLinearColor(1,1,1,0.25f)) ] ] // Conditions icon +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .Padding(FMargin(4.f, 0.f, -4.f, 0.f)) .Visibility(this, &SStateTreeViewRow::GetConditionVisibility) [ SNew(SImage) .ColorAndOpacity(UE::StateTree::Editor::IconTint) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.StateConditions")) .ToolTipText(LOCTEXT("StateHasEnterConditions", "State selection is guarded with enter conditions.")) ] ] // Selector icon + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(SImage) .Image(this, &SStateTreeViewRow::GetSelectorIcon) .ColorAndOpacity(UE::StateTree::Editor::IconTint) .ToolTipText(this, &SStateTreeViewRow::GetSelectorTooltip) ] ] // Warnings +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .Padding(FMargin(2.f, 0.f, 2.f, 1.f)) .Visibility(this, &SStateTreeViewRow::GetWarningsVisibility) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) .ToolTipText(this, &SStateTreeViewRow::GetWarningsTooltipText) ] ] // State Name + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(NameTextBlock, SInlineEditableTextBlock) .Style(FStateTreeEditorStyle::Get(), "StateTree.State.TitleInlineEditableText") .OnTextCommitted(this, &SStateTreeViewRow::HandleNodeLabelTextCommitted) .OnVerifyTextChanged(this, &SStateTreeViewRow::HandleVerifyNodeLabelTextChanged) .Text(this, &SStateTreeViewRow::GetStateDesc) .ToolTipText(this, &SStateTreeViewRow::GetStateTypeTooltip) .Clipping(EWidgetClipping::ClipToBounds) .IsSelected(this, &SStateTreeViewRow::IsStateSelected) ] // Description + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .Padding(FMargin(2.f, 0.f, 2.f, 1.f)) .Visibility(this, &SStateTreeViewRow::GetStateDescriptionVisibility) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(TEXT("Icons.Comment"))) .ColorAndOpacity(FStyleColors::Foreground) .ColorAndOpacity(UE::StateTree::Editor::IconTint) .ToolTipText(this, &SStateTreeViewRow::GetStateDescription) ] ] // Flags icons + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0.0f)) [ SAssignNew(FlagsContainer, SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) ] // Linked State + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .HeightOverride(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewStateRowHeight()) .VAlign(VAlign_Fill) .Visibility(this, &SStateTreeViewRow::GetLinkedStateVisibility) [ // Link icon SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4.f, 0.f, 4.f, 0.f)) [ SNew(SImage) .ColorAndOpacity(UE::StateTree::Editor::IconTint) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.StateLinked")) ] // Linked State + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SStateTreeViewRow::GetLinkedStateDesc) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Details") ] ] ] // State ID + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Visibility_Lambda([]() { return UE::StateTree::Editor::GbDisplayItemIds ? EVisibility::Visible : EVisibility::Collapsed; }) .Text(this, &SStateTreeViewRow::GetStateIDDesc) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Details") ] ] + SOverlay::Slot() [ SNew(SHorizontalBox) // State breakpoint box + SHorizontalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .Padding(FMargin(-12.f, -6.f, 0.f, 0.f)) [ SNew(SImage) .DesiredSizeOverride(FVector2D(12.f, 12.f)) .Image(FStateTreeEditorStyle::Get().GetBrush(TEXT("StateTreeEditor.Debugger.Breakpoint.EnabledAndValid"))) .Visibility(this, &SStateTreeViewRow::GetStateBreakpointVisibility) .ToolTipText(this, &SStateTreeViewRow::GetStateBreakpointTooltipText) ] ] ] ] ] ] ] ] ] ] ] ]
340 Если (EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewDisplayNodeType(), EStateTreeEditorUserSettingsNodeType::Transition))
342   Операция — StateHorizontalBox->AddSlot() .VAlign(VAlign_Fill) .HAlign(HAlign_Left) [ // Transitions SAssignNew(TransitionsContainer, SHorizontalBox) ]
351 Если (EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewDisplayNodeType(), EStateTreeEditorUserSettingsNodeType::Condition))
353   Операция — StateAndTasksVerticalBox->AddSlot() .AutoHeight() .Padding(FMargin(0, 2, 0, 0)) [ MakeConditionsWidget(ViewBox) ]
361 Если (EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewDisplayNodeType(), EStateTreeEditorUserSettingsNodeType::Task))
363   Операция — StateAndTasksVerticalBox->AddSlot() .AutoHeight() .Padding(FMargin(0, 2, 0, 0)) [ MakeTasksWidget(ViewBox) ]
371 Вызывает MakeTransitionsWidget()
372 Вызывает MakeFlagsWidget()
```

<a id="sym-748944"></a>

## SStateTreeViewRow::Construct::__anonbb425b680102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 79 · function

```
SStateTreeViewRow::Construct::__anonbb425b680102()
```

Лямбда AST · строки 79–88

```
78 Захват лямбды — [WeakOwnerViewBox = ViewBox.ToWeakPtr()]
81 Если (const TSharedPtr<SScrollBox> OwnerViewBox = WeakOwnerViewBox.Pin())
85   Возвращает OwnerViewBox->GetTickSpaceGeometry().GetLocalSize().X - 1
87 Возвращает 0.f
```

<a id="sym-748945"></a>

## SStateTreeViewRow::Construct::__anonbb425b680202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 144 · function

```
SStateTreeViewRow::Construct::__anonbb425b680202
```

Лямбда AST · строки 144–147

```
143 Захват лямбды — [InState]
145 Объявляет — const UStateTreeState* State = InState.Get();
146 Возвращает State != nullptr && State->bEnabled
```

<a id="sym-748946"></a>

## SStateTreeViewRow::Construct::__anonbb425b680302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 302 · function

```
SStateTreeViewRow::Construct::__anonbb425b680302()
```

Лямбда AST · строки 302–304

```
301 Захват лямбды — []
303 Возвращает UE::StateTree::Editor::GbDisplayItemIds ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748947"></a>

## SStateTreeViewRow::~SStateTreeViewRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 376 · function

```
SStateTreeViewRow::~SStateTreeViewRow()
```

AST · строки 376–383

```
378 Если (StateTreeViewModel)
380   Вызывает StateTreeViewModel->GetOnAssetChanged().Remove(AssetChangedHandle)
381   Вызывает StateTreeViewModel->GetOnStatesChanged().Remove(StatesChangedHandle)
```

<a id="sym-748948"></a>

## SStateTreeViewRow::MakeTasksWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 385 · function

```
TSharedRef<SWidget> SStateTreeViewRow::MakeTasksWidget(const TSharedPtr<SScrollBox> & ViewBox)
```

AST · строки 385–551

```
387 Объявляет — const UStateTreeEditorData* EditorData = WeakEditorData.Get();
388 Объявляет — const UStateTreeState* State = WeakState.Get();
389 Если (!EditorData || !State)
391   Возвращает SNullWidget::NullWidget
394 Объявляет — const TSharedRef<SWrapBox> TasksBox = SNew(SWrapBox) .PreferredSize_Lambda([WeakOwnerViewBox = ViewBox.ToWeakPtr()]() { // Captured as weak ptr so we don't prevent our parent widget from being destroyed (circular pointer reference). if (const TSharedPtr<SScrollBox> OwnerViewBox = WeakOwnerViewBox.Pin()) { return FMath::Max(300, OwnerViewBox->GetTickSpaceGeometry().GetLocalSize().X - 200); } return 0.f; });
405 Если (State->Tasks.IsEmpty())
407   Возвращает SNullWidget::NullWidget
410 Объявляет — const int32 NumTasks = State->Tasks.Num();
413 Цикл — for (int32 TaskIndex = 0; TaskIndex < NumTasks; TaskIndex++)
415   Объявляет — const FStateTreeEditorNode& TaskNode = State->Tasks[TaskIndex];
416   Если (const FStateTreeTaskBase* Task = TaskNode.GetNode().GetPtr<FStateTreeTaskBase>())
418     Объявляет — const FGuid TaskId = State->Tasks[TaskIndex].ID;
419     Объявляет — auto IsTaskEnabledFunc = [WeakState = WeakState, TaskIndex] { const UStateTreeState* State = WeakState.Get(); if (State != nullptr && State->Tasks.IsValidIndex(TaskIndex)) { if (const FStateTreeTaskBase* Task = State->Tasks[TaskIndex].GetNode().GetPtr<FStateTreeTaskBase>()) { return (State->bEnabled && Task->bTaskEnabled); } } return true; };
432     Объявляет — auto IsTaskBreakpointEnabledFunc = [WeakEditorData = WeakEditorData, TaskId] { #if WITH_STATETREE_TRACE_DEBUGGER const UStateTreeEditorData* EditorData = WeakEditorData.Get(); if (EditorData != nullptr && EditorData->HasAnyBreakpoint(TaskId)) { return EVisibility::Visible; } #endif // WITH_STATETREE_TRACE_DEBUGGER return EVisibility::Hidden; };
444     Объявляет — auto GetTaskBreakpointTooltipFunc = [WeakEditorData = WeakEditorData, TaskId] { #if WITH_STATETREE_TRACE_DEBUGGER if (const UStateTreeEditorData* EditorData = WeakEditorData.Get()) { const bool bHasBreakpointOnEnter = EditorData->HasBreakpoint(TaskId, EStateTreeBreakpointType::OnEnter); const bool bHasBreakpointOnExit = EditorData->HasBreakpoint(TaskId, EStateTreeBreakpointType::OnExit); if (bHasBreakpointOnEnter && bHasBreakpointOnExit) { return LOCTEXT("StateTreeTaskBreakpointOnEnterAndOnExitTooltip","Break when entering or exiting task"); } if (bHasBreakpointOnEnter) { return LOCTEXT("StateTreeTaskBreakpointOnEnterTooltip","Break when entering task"); } if (bHasBreakpointOnExit) { return LOCTEXT("StateTreeTaskBreakpointOnExitTooltip","Break when exiting task"); } } #endif // WITH_STATETREE_TRACE_DEBUGGER return FText::GetEmpty(); };
470     Операция — TasksBox->AddSlot() .Padding(FMargin(0.0f)) [ SNew(SStateTreeContextMenuButton, StateTreeViewModel.ToSharedRef(), WeakState, TaskId) .bAllowDragAndDrop(true) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(0, 0)) [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetNoBrush()) .Padding(0) .IsEnabled_Lambda(IsTaskEnabledFunc) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBox) .HeightOverride(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewNodeRowHeight()) .Padding(FMargin(0.f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillContentWidth(0.f, 0.f) [ SNew(SBox) .Padding(FMargin(0.f, 0.f, 2.f, 0.f)) .Visibility(this, &SStateTreeViewRow::GetTaskIconVisibility, TaskId) [ SNew(SImage) .Image(this, &SStateTreeViewRow::GetTaskIcon, TaskId) .ColorAndOpacity(this, &SStateTreeViewRow::GetTaskIconColor, TaskId) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillContentWidth(0.f, 1.f) [ SNew(SRichTextBlock) .Text(this, &SStateTreeViewRow::GetTaskDesc, TaskId, EStateTreeNodeFormatting::RichText) .ToolTipText(this, &SStateTreeViewRow::GetTaskDesc, TaskId, EStateTreeNodeFormatting::Text) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Clipping(EWidgetClipping::OnDemand) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT(""), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("b"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title.Bold"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("s"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title.Subdued"))) ] ] ] + SOverlay::Slot() [ // Task Breakpoint box SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .Padding(FMargin(-2.0f, -2.0f, 0.0f, 0.0f)) [ SNew(SImage) .DesiredSizeOverride(FVector2D(10.f, 10.f)) .Image(FStateTreeEditorStyle::Get().GetBrush(TEXT("StateTreeEditor.Debugger.Breakpoint.EnabledAndValid"))) .Visibility_Lambda(IsTaskBreakpointEnabledFunc) .ToolTipText_Lambda(GetTaskBreakpointTooltipFunc) ] ] ] ] ] ]
550 Возвращает TasksBox
```

<a id="sym-748949"></a>

## SStateTreeViewRow::MakeTasksWidget::__anonbb425b680402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 396 · function

```
SStateTreeViewRow::MakeTasksWidget::__anonbb425b680402()
```

Лямбда AST · строки 396–403

```
395 Захват лямбды — [WeakOwnerViewBox = ViewBox.ToWeakPtr()]
398 Если (const TSharedPtr<SScrollBox> OwnerViewBox = WeakOwnerViewBox.Pin())
400   Возвращает FMath::Max(300, OwnerViewBox->GetTickSpaceGeometry().GetLocalSize().X - 200)
402 Возвращает 0.f
```

<a id="sym-748950"></a>

## SStateTreeViewRow::MakeTasksWidget::__anonbb425b680502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 420 · function

```
SStateTreeViewRow::MakeTasksWidget::__anonbb425b680502
```

Лямбда AST · строки 420–430

```
419 Захват лямбды — [WeakState = WeakState, TaskIndex]
421 Объявляет — const UStateTreeState* State = WeakState.Get();
422 Если (State != nullptr && State->Tasks.IsValidIndex(TaskIndex))
424   Если (const FStateTreeTaskBase* Task = State->Tasks[TaskIndex].GetNode().GetPtr<FStateTreeTaskBase>())
426     Возвращает (State->bEnabled && Task->bTaskEnabled)
429 Возвращает true
```

<a id="sym-748951"></a>

## SStateTreeViewRow::MakeTasksWidget::__anonbb425b680602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 433 · function

```
SStateTreeViewRow::MakeTasksWidget::__anonbb425b680602
```

Лямбда AST · строки 433–442

```
432 Захват лямбды — [WeakEditorData = WeakEditorData, TaskId]
434 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
435   Объявляет — const UStateTreeEditorData* EditorData = WeakEditorData.Get();
436   Если (EditorData != nullptr && EditorData->HasAnyBreakpoint(TaskId))
438     Возвращает EVisibility::Visible
441 Возвращает EVisibility::Hidden
```

<a id="sym-748952"></a>

## SStateTreeViewRow::MakeTasksWidget::__anonbb425b680702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 445 · function

```
SStateTreeViewRow::MakeTasksWidget::__anonbb425b680702
```

Лямбда AST · строки 445–468

```
444 Захват лямбды — [WeakEditorData = WeakEditorData, TaskId]
446 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
447   Если (const UStateTreeEditorData* EditorData = WeakEditorData.Get())
449     Объявляет — const bool bHasBreakpointOnEnter = EditorData->HasBreakpoint(TaskId, EStateTreeBreakpointType::OnEnter);
450     Объявляет — const bool bHasBreakpointOnExit = EditorData->HasBreakpoint(TaskId, EStateTreeBreakpointType::OnExit);
451     Если (bHasBreakpointOnEnter && bHasBreakpointOnExit)
453       Возвращает LOCTEXT("StateTreeTaskBreakpointOnEnterAndOnExitTooltip","Break when entering or exiting task")
456     Если (bHasBreakpointOnEnter)
458       Возвращает LOCTEXT("StateTreeTaskBreakpointOnEnterTooltip","Break when entering task")
461     Если (bHasBreakpointOnExit)
463       Возвращает LOCTEXT("StateTreeTaskBreakpointOnExitTooltip","Break when exiting task")
467 Возвращает FText::GetEmpty()
```

<a id="sym-748953"></a>

## SStateTreeViewRow::MakeConditionsWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 553 · function

```
TSharedRef<SWidget> SStateTreeViewRow::MakeConditionsWidget(const TSharedPtr<SScrollBox> & ViewBox)
```

AST · строки 553–838

```
555 Объявляет — const UStateTreeEditorData* EditorData = WeakEditorData.Get();
556 Объявляет — const UStateTreeState* State = WeakState.Get();
557 Если (!EditorData || !State)
559   Возвращает SNullWidget::NullWidget
562 Если (!State->bHasRequiredEventToEnter && State->EnterConditions.IsEmpty())
564   Возвращает SNullWidget::NullWidget
567 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
568 Если (State->bHasRequiredEventToEnter)
570   Объявляет — auto IsConditionEnabledFunc = [WeakState = WeakState] { const UStateTreeState* State = WeakState.Get(); return State && State->bEnabled; };
576   Объявляет — const FName PayloadStructName = State->RequiredEventToEnter.PayloadStruct ? State->RequiredEventToEnter.PayloadStruct->GetFName() : FName();
577   Объявляет — const FText Description = FText::Format(LOCTEXT("Condition", "<b>Tag(</>{0}<b>) Payload(</>{1}<b>)</>"), FText::FromName(State->RequiredEventToEnter.Tag.GetTagName()), FText::FromName(PayloadStructName));
579   Операция — VerticalBox->AddSlot() [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetNoBrush()) .Padding(FMargin(4.0f, 2.0f, 4.0f, 0.0f)) .IsEnabled_Lambda(IsConditionEnabledFunc) .Padding(0) [ SNew(SBox) .HeightOverride(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewNodeRowHeight()) [ SNew(SHorizontalBox) // Icon + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) .AutoWidth() [ SNew(SImage) .Image(FStateTreeEditorStyle::Get().GetBrush(FName("StateTreeEditor.Conditions"))) ] // Desc + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SRichTextBlock) .Text(Description) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Clipping(EWidgetClipping::OnDemand) + SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT(""), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title"))) + SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("b"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title.Bold"))) ] ] ] ]
621 Если (!State->EnterConditions.IsEmpty())
623   Объявляет — TSharedRef<SWrapBox> ConditionsBox = SNew(SWrapBox) .PreferredSize_Lambda([WeakOwnerViewBox = ViewBox.ToWeakPtr()]() { // Captured as weak ptr so we don't prevent our parent widget from being destroyed (circular pointer reference). if (const TSharedPtr<SScrollBox> OwnerViewBox = WeakOwnerViewBox.Pin()) { return FMath::Max(300, OwnerViewBox->GetTickSpaceGeometry().GetLocalSize().X - 200); } return 0.f; });
634   Объявляет — const int32 NumConditions = State->EnterConditions.Num();
635   Цикл — for (int32 ConditionIndex = 0; ConditionIndex < NumConditions; ConditionIndex++)
637     Объявляет — const FStateTreeEditorNode& ConditionNode = State->EnterConditions[ConditionIndex];
638     Если (const FStateTreeConditionBase* Condition = ConditionNode.GetNode().GetPtr<FStateTreeConditionBase>())
640       Объявляет — const FGuid ConditionId = ConditionNode.ID;
642       Объявляет — auto IsConditionEnabledFunc = [WeakState = WeakState] { const UStateTreeState* State = WeakState.Get(); return State && State->bEnabled; };
648       Объявляет — auto IsForcedConditionVisibleFunc = [WeakState = WeakState, ConditionIndex]() { const UStateTreeState* State = WeakState.Get(); if (State != nullptr && State->EnterConditions.IsValidIndex(ConditionIndex)) { if (const FStateTreeConditionBase* Condition = State->EnterConditions[ConditionIndex].GetNode().GetPtr<FStateTreeConditionBase>()) { return Condition->EvaluationMode != EStateTreeConditionEvaluationMode::Evaluated ? EVisibility::Visible : EVisibility::Hidden; } } return EVisibility::Hidden; };
661       Объявляет — auto GetForcedConditionTooltipFunc = [WeakState = WeakState, ConditionIndex]() { const UStateTreeState* State = WeakState.Get(); if (State != nullptr && State->EnterConditions.IsValidIndex(ConditionIndex)) { if (const FStateTreeConditionBase* Condition = State->EnterConditions[ConditionIndex].GetNode().GetPtr<FStateTreeConditionBase>()) { if (Condition->EvaluationMode == EStateTreeConditionEvaluationMode::ForcedTrue) { return LOCTEXT("ForcedTrueConditionTooltip", "This condition is not evaluated and result forced to 'true'."); } if (Condition->EvaluationMode == EStateTreeConditionEvaluationMode::ForcedFalse) { return LOCTEXT("ForcedFalseConditionTooltip", "This condition is not evaluated and result forced to 'false'."); } } } return FText::GetEmpty(); };
681       Объявляет — auto GetForcedConditionImageFunc = [WeakState = WeakState, ConditionIndex]() -> const FSlateBrush* { const UStateTreeState* State = WeakState.Get(); if (State != nullptr && State->EnterConditions.IsValidIndex(ConditionIndex)) { if (const FStateTreeConditionBase* Condition = State->EnterConditions[ConditionIndex].GetNode().GetPtr<FStateTreeConditionBase>()) { if (Condition->EvaluationMode == EStateTreeConditionEvaluationMode::ForcedTrue) { return FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Debugger.Condition.Passed"); } if (Condition->EvaluationMode == EStateTreeConditionEvaluationMode::ForcedFalse) { return FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Debugger.Condition.Failed"); } } } return nullptr; };
701       Операция — ConditionsBox->AddSlot() [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetNoBrush()) .IsEnabled_Lambda(IsConditionEnabledFunc) .Padding(0) [ SNew(SBox) .HeightOverride(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewNodeRowHeight()) [ SNew(SHorizontalBox) // Operand + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Padding(FMargin(4, 2, 4, 0)) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Node.Operand") .Text(this, &SStateTreeViewRow::GetOperandText, ConditionIndex) ] ] // Open parens + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Padding(FMargin(FMargin(0.0f, 1.0f, 0.0f, 0.0f))) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Task.Title") .Text(this, &SStateTreeViewRow::GetOpenParens, ConditionIndex) ] ] // Open parens + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SStateTreeContextMenuButton, StateTreeViewModel.ToSharedRef(), WeakState, ConditionId) .bAllowDragAndDrop(true) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(0.0f)) [ SNew(SHorizontalBox) // Icon + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .Padding(FMargin(0.f, 0.f, 2.f, 0.f)) .Visibility(this, &SStateTreeViewRow::GetConditionIconVisibility, ConditionId) [ SNew(SImage) .Image(this, &SStateTreeViewRow::GetConditionIcon, ConditionId) .ColorAndOpacity(this, &SStateTreeViewRow::GetConditionIconColor, ConditionId) ] ] // Desc + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SRichTextBlock) .Text(this, &SStateTreeViewRow::GetConditionDesc, ConditionId, EStateTreeNodeFormatting::RichText) .ToolTipText(this, &SStateTreeViewRow::GetConditionDesc, ConditionId, EStateTreeNodeFormatting::Text) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Clipping(EWidgetClipping::OnDemand) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT(""), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("b"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title.Bold"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("s"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title.Subdued"))) ] ] ] + SOverlay::Slot() [ // Condition override box SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .Padding(FMargin(-2.0f, -2.0f, 0.0f, 0.0f)) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image_Lambda(GetForcedConditionImageFunc) .Visibility_Lambda(IsForcedConditionVisibleFunc) .ToolTipText_Lambda(GetForcedConditionTooltipFunc) ] ] ] ] // Close parens + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Padding(FMargin(0.0f, 1.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .TextStyle(FStateTreeEditorStyle::Get(), "StateTree.Task.Title") .Text(this, &SStateTreeViewRow::GetCloseParens, ConditionIndex) ] ] ] ] ]
831   Операция — VerticalBox->AddSlot() [ ConditionsBox ]
837 Возвращает VerticalBox
```

<a id="sym-748954"></a>

## SStateTreeViewRow::MakeConditionsWidget::__anonbb425b680802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 571 · function

```
SStateTreeViewRow::MakeConditionsWidget::__anonbb425b680802
```

Лямбда AST · строки 571–574

```
570 Захват лямбды — [WeakState = WeakState]
572 Объявляет — const UStateTreeState* State = WeakState.Get();
573 Возвращает State && State->bEnabled
```

<a id="sym-748955"></a>

## SStateTreeViewRow::MakeConditionsWidget::__anonbb425b680902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 625 · function

```
SStateTreeViewRow::MakeConditionsWidget::__anonbb425b680902()
```

Лямбда AST · строки 625–632

```
624 Захват лямбды — [WeakOwnerViewBox = ViewBox.ToWeakPtr()]
627 Если (const TSharedPtr<SScrollBox> OwnerViewBox = WeakOwnerViewBox.Pin())
629   Возвращает FMath::Max(300, OwnerViewBox->GetTickSpaceGeometry().GetLocalSize().X - 200)
631 Возвращает 0.f
```

<a id="sym-748956"></a>

## SStateTreeViewRow::MakeConditionsWidget::__anonbb425b680a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 643 · function

```
SStateTreeViewRow::MakeConditionsWidget::__anonbb425b680a02
```

Лямбда AST · строки 643–646

```
642 Захват лямбды — [WeakState = WeakState]
644 Объявляет — const UStateTreeState* State = WeakState.Get();
645 Возвращает State && State->bEnabled
```

<a id="sym-748957"></a>

## SStateTreeViewRow::MakeConditionsWidget::__anonbb425b680b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 649 · function

```
SStateTreeViewRow::MakeConditionsWidget::__anonbb425b680b02()
```

Лямбда AST · строки 649–659

```
648 Захват лямбды — [WeakState = WeakState, ConditionIndex]
650 Объявляет — const UStateTreeState* State = WeakState.Get();
651 Если (State != nullptr && State->EnterConditions.IsValidIndex(ConditionIndex))
653   Если (const FStateTreeConditionBase* Condition = State->EnterConditions[ConditionIndex].GetNode().GetPtr<FStateTreeConditionBase>())
655     Возвращает Condition->EvaluationMode != EStateTreeConditionEvaluationMode::Evaluated ? EVisibility::Visible : EVisibility::Hidden
658 Возвращает EVisibility::Hidden
```

<a id="sym-748958"></a>

## SStateTreeViewRow::MakeConditionsWidget::__anonbb425b680c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 662 · function

```
SStateTreeViewRow::MakeConditionsWidget::__anonbb425b680c02()
```

Лямбда AST · строки 662–679

```
661 Захват лямбды — [WeakState = WeakState, ConditionIndex]
663 Объявляет — const UStateTreeState* State = WeakState.Get();
664 Если (State != nullptr && State->EnterConditions.IsValidIndex(ConditionIndex))
666   Если (const FStateTreeConditionBase* Condition = State->EnterConditions[ConditionIndex].GetNode().GetPtr<FStateTreeConditionBase>())
668     Если (Condition->EvaluationMode == EStateTreeConditionEvaluationMode::ForcedTrue)
670       Возвращает LOCTEXT("ForcedTrueConditionTooltip", "This condition is not evaluated and result forced to 'true'.")
672     Если (Condition->EvaluationMode == EStateTreeConditionEvaluationMode::ForcedFalse)
674       Возвращает LOCTEXT("ForcedFalseConditionTooltip", "This condition is not evaluated and result forced to 'false'.")
678 Возвращает FText::GetEmpty()
```

<a id="sym-748959"></a>

## SStateTreeViewRow::MakeConditionsWidget::__anonbb425b680d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 682 · function

```
const FSlateBrush * SStateTreeViewRow::MakeConditionsWidget::__anonbb425b680d02()
```

Лямбда AST · строки 682–699

```
681 Захват лямбды — [WeakState = WeakState, ConditionIndex]
683 Объявляет — const UStateTreeState* State = WeakState.Get();
684 Если (State != nullptr && State->EnterConditions.IsValidIndex(ConditionIndex))
686   Если (const FStateTreeConditionBase* Condition = State->EnterConditions[ConditionIndex].GetNode().GetPtr<FStateTreeConditionBase>())
688     Если (Condition->EvaluationMode == EStateTreeConditionEvaluationMode::ForcedTrue)
690       Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Debugger.Condition.Passed")
692     Если (Condition->EvaluationMode == EStateTreeConditionEvaluationMode::ForcedFalse)
694       Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Debugger.Condition.Failed")
698 Возвращает nullptr
```

<a id="sym-748960"></a>

## SStateTreeViewRow::MakeTransitionsWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 840 · function

```
void SStateTreeViewRow::MakeTransitionsWidget()
```

AST · строки 840–898

```
842 Объявляет — SHorizontalBox* TransitionsContainerPtr = TransitionsContainer.Get();
843 Если (TransitionsContainerPtr == nullptr)
845   Завершает вызов без значения
848 Вызывает TransitionsContainerPtr->ClearChildren()
850 Операция — TransitionsContainerPtr->AddSlot() .VAlign(VAlign_Top) .AutoWidth() [ SNew(SBox) .HeightOverride(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewStateRowHeight()) .Visibility(this, &SStateTreeViewRow::GetTransitionDashVisibility) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Dash")) .ColorAndOpacity(UE::StateTree::Editor::IconTint) ] ]
867 Объявляет — constexpr FSlateBrush* OnCompletedSlateIcon = nullptr;
868 Операция — TransitionsContainerPtr->AddSlot() .VAlign(VAlign_Top) .AutoWidth() [ MakeTransitionWidget(EStateTreeTransitionTrigger::OnStateCompleted, OnCompletedSlateIcon) ]
876 Операция — TransitionsContainerPtr->AddSlot() .VAlign(VAlign_Top) .AutoWidth() [ MakeTransitionWidget(EStateTreeTransitionTrigger::OnStateSucceeded, FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Succeeded")) ]
884 Операция — TransitionsContainerPtr->AddSlot() .VAlign(VAlign_Top) .AutoWidth() [ MakeTransitionWidget(EStateTreeTransitionTrigger::OnStateFailed, FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Failed")) ]
892 Операция — TransitionsContainerPtr->AddSlot() .VAlign(VAlign_Top) .AutoWidth() [ MakeTransitionWidget(EStateTreeTransitionTrigger::OnTick | EStateTreeTransitionTrigger::OnEvent | EStateTreeTransitionTrigger::OnDelegate, FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Condition")) ]
```

<a id="sym-748961"></a>

## SStateTreeViewRow::MakeTransitionWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 900 · function

```
TSharedRef<SWidget> SStateTreeViewRow::MakeTransitionWidget(const EStateTreeTransitionTrigger Trigger,const FSlateBrush * Icon)
```

AST · строки 900–974

```
902 Объявляет — FTransitionDescFilterOptions FilterOptions;
903 Записывает в FilterOptions.bUseMask значение EnumHasAnyFlags(Trigger, EStateTreeTransitionTrigger::OnTick | EStateTreeTransitionTrigger::OnEvent | EStateTreeTransitionTrigger::OnDelegate)
905 Возвращает SNew(SBox) .HeightOverride(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewStateRowHeight()) .Visibility(this, &SStateTreeViewRow::GetTransitionsVisibility, Trigger) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0.f, 0.f, 0.f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(Icon) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(this, &SStateTreeViewRow::GetTransitionsIcon, Trigger) .ColorAndOpacity(UE::StateTree::Editor::IconTint) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4.f, 0.f, 12.f, 0.f)) [ SNew(SOverlay) + SOverlay::Slot() [ MakeTransitionWidgetInternal(Trigger, FilterOptions) ] + SOverlay::Slot() [ // Breakpoint box SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .Padding(FMargin(-4.f, -4.f, 0.f, 0.f)) [ SNew(SImage) .DesiredSizeOverride(FVector2D(10.f, 10.f)) .Image(FStateTreeEditorStyle::Get().GetBrush(TEXT("StateTreeEditor.Debugger.Breakpoint.EnabledAndValid"))) .Visibility(this, &SStateTreeViewRow::GetTransitionsBreakpointVisibility, Trigger) .ToolTipText_Lambda([this, Trigger, InFilterOptions = FilterOptions] { FTransitionDescFilterOptions FilterOptions = InFilterOptions; FilterOptions.WithBreakpoint = ETransitionDescRequirement::RequiredTrue; return FText::Format(LOCTEXT("TransitionBreakpointTooltip", "Break when executing transition: {0}"), GetTransitionsDesc(Trigger, FilterOptions)); }) ] ] ] ] ]
```

<a id="sym-748962"></a>

## SStateTreeViewRow::MakeTransitionWidget::__anonbb425b680e02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 962 · function

```
SStateTreeViewRow::MakeTransitionWidget::__anonbb425b680e02
```

Лямбда AST · строки 962–968

```
961 Захват лямбды — [this, Trigger, InFilterOptions = FilterOptions]
963 Объявляет — FTransitionDescFilterOptions FilterOptions = InFilterOptions;
964 Записывает в FilterOptions.WithBreakpoint значение ETransitionDescRequirement::RequiredTrue
966 Возвращает FText::Format(LOCTEXT("TransitionBreakpointTooltip", "Break when executing transition: {0}"), GetTransitionsDesc(Trigger, FilterOptions))
```

<a id="sym-748963"></a>

## SStateTreeViewRow::MakeTransitionWidgetInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 976 · function

```
TSharedRef<SWidget> SStateTreeViewRow::MakeTransitionWidgetInternal(const EStateTreeTransitionTrigger Trigger,const FTransitionDescFilterOptions FilterOptions)
```

AST · строки 976–1164

```
978 Объявляет — const UStateTreeEditorData* TreeEditorData = WeakEditorData.Get();
979 Объявляет — const UStateTreeState* State = WeakState.Get();
981 Если (!TreeEditorData || !State)
983   Возвращает SNullWidget::NullWidget
986 Операция — struct FItem { FItem() = default; FItem(const FStateTreeStateLink& InLink, const FGuid InNodeID) : Link(InLink) , NodeID(InNodeID) { } FItem(const FText& InDesc, const FText& InTooltip) : Desc(InDesc) , Tooltip(InTooltip) { } FText Desc; FText Tooltip; FStateTreeStateLink Link; FGuid NodeID; bool bSkipComma = false; }
1007 Объявляет — TArray<FItem> DescItems;
1009 Перебор — for (const FStateTreeTransition& Transition : State->Transitions)
1012   Если ((FilterOptions.Enabled == ETransitionDescRequirement::RequiredTrue && Transition.bTransitionEnabled == false) || (FilterOptions.Enabled == ETransitionDescRequirement::RequiredFalse && Transition.bTransitionEnabled))
1015     Переходит к следующей итерации — continue;
1018   Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
1020     Объявляет — const bool bHasBreakpoint = TreeEditorData != nullptr && TreeEditorData->HasBreakpoint(Transition.ID, EStateTreeBreakpointType::OnTransition);
1021     Если ((FilterOptions.WithBreakpoint == ETransitionDescRequirement::RequiredTrue && bHasBreakpoint == false) || (FilterOptions.WithBreakpoint == ETransitionDescRequirement::RequiredFalse && bHasBreakpoint))
1024       Переходит к следующей итерации — continue;
1028   Объявляет — const bool bMatch = FilterOptions.bUseMask ? EnumHasAnyFlags(Transition.Trigger, Trigger) : Transition.Trigger == Trigger;
1029   Если (bMatch)
1031     Вызывает DescItems.Emplace(Transition.State, Transition.ID)
1033     Если (Transition.ReactivateTargetState == EStateTreeTransitionChangeTypeRules::ForceChanged)
1035       Объявляет — FItem ReselectionNote;
1036       Записывает в ReselectionNote.Desc значение LOCTEXT("ReactivateDesc", "(Re-Activate)")
1037       Записывает в ReselectionNote.Tooltip значение LOCTEXT("ReactivateDescToolTip", "The target state and all the following states will be reactivated. Their instance data will be reinstantiated and will receive EnterState.")
1038       Записывает в ReselectionNote.bSkipComma значение true
1039       Вызывает DescItems.Emplace(ReselectionNote)
1045 Если (EnumHasAnyFlags(Trigger, EStateTreeTransitionTrigger::OnTick | EStateTreeTransitionTrigger::OnEvent | EStateTreeTransitionTrigger::OnDelegate))
1047   Объявляет — auto AddLinksFromStruct = [&DescItems, TreeEditorData](FStateTreeDataView Struct, const FGuid NodeID) { if (!Struct.IsValid()) { return; } for (TPropertyValueIterator<FStructProperty> It(Struct.GetStruct(), Struct.GetMemory()); It; ++It) { const UScriptStruct* StructType = It.Key()->Struct; if (StructType == TBaseStructure<FStateTreeStateLink>::Get()) { const FStateTreeStateLink& Link = *static_cast<const FStateTreeStateLink*>(It.Value()); if (Link.LinkType != EStateTreeTransitionType::None) { DescItems.Emplace(Link, NodeID); } } } };
1067   Перебор — for (const FStateTreeEditorNode& Task : State->Tasks)
1069     Вызывает AddLinksFromStruct(FStateTreeDataView(Task.GetNode().GetScriptStruct(), const_cast<uint8*>(Task.GetNode().GetMemory())), Task.ID)
1070     Вызывает AddLinksFromStruct(Task.GetInstance(), Task.ID)
1073   Вызывает AddLinksFromStruct(FStateTreeDataView(State->SingleTask.GetNode().GetScriptStruct(), const_cast<uint8*>(State->SingleTask.GetNode().GetMemory())), State->SingleTask.ID)
1074   Вызывает AddLinksFromStruct(State->SingleTask.GetInstance(), State->SingleTask.ID)
1077 Если (IsLeafState() && DescItems.Num() == 0 && EnumHasAnyFlags(Trigger, EStateTreeTransitionTrigger::OnStateCompleted))
1081   Если (HasParentTransitionForTrigger(*State, Trigger))
1083     Вызывает DescItems.Emplace( LOCTEXT("TransitionActionHandleInParentRich", "<i>Parent</>"), LOCTEXT("TransitionActionHandleInParent", "Handle transition in parent State") )
1088   Иначе
1090     Вызывает DescItems.Emplace( LOCTEXT("TransitionActionRootRich", "<i>Root</>"), LOCTEXT("TransitionActionRoot", "Transition to Root State.") )
1097 Объявляет — TSharedRef<SHorizontalBox> TransitionContainer = SNew(SHorizontalBox);
1099 Объявляет — auto IsTransitionEnabledFunc = [WeakState = WeakState] { const UStateTreeState* State = WeakState.Get(); return State && State->bEnabled; };
1105 Цикл — for (int32 Index = 0; Index < DescItems.Num(); Index++)
1107   Объявляет — const FItem& Item = DescItems[Index];
1109   Если (Index > 0 && !Item.bSkipComma)
1111     Операция — TransitionContainer->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(TEXT(", "))) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Transition.Subdued")) ]
1121   Объявляет — constexpr bool bIsTransition = true;
1122   Операция — TransitionContainer->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SStateTreeContextMenuButton, StateTreeViewModel.ToSharedRef(), WeakState, Item.NodeID, bIsTransition) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(0, 0)) [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetNoBrush()) .Padding(0) .IsEnabled_Lambda(IsTransitionEnabledFunc) [ SNew(SRichTextBlock) .Text_Lambda([WeakEditorData = WeakEditorData, Item]() { if (!Item.Desc.IsEmpty()) { return Item.Desc; } return UE::StateTree::Editor::GetStateLinkDesc(WeakEditorData.Get(), Item.Link, EStateTreeNodeFormatting::RichText); }) .ToolTipText_Lambda([this, Item]() { if (!Item.Tooltip.IsEmpty()) { return Item.Tooltip; } return GetLinkTooltip(Item.Link, Item.NodeID); }) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Transition.Normal")) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT(""), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Transition.Normal"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("b"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Transition.Bold"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("i"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Transition.Italic"))) +SRichTextBlock::Decorator(FTextStyleDecorator::Create(TEXT("s"), FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Transition.Subdued"))) ] ] ]
1163 Возвращает TransitionContainer
```

<a id="sym-748964"></a>

## SStateTreeViewRow::MakeTransitionWidgetInternal::FItem::FItem

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 988 · prototype

```
SStateTreeViewRow::MakeTransitionWidgetInternal::FItem::FItem()
```

Явное объявление · строки 988–988

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-748965"></a>

## SStateTreeViewRow::MakeTransitionWidgetInternal::FItem::FItem

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 989 · function

```
SStateTreeViewRow::MakeTransitionWidgetInternal::FItem::FItem(const FStateTreeStateLink & InLink,const FGuid InNodeID)
```

AST · строки 989–993

```
990 Инициализирует — : Link(InLink) , NodeID(InNodeID)
992 Пустое тело функции.
```

<a id="sym-748966"></a>

## SStateTreeViewRow::MakeTransitionWidgetInternal::FItem::FItem

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 994 · function

```
SStateTreeViewRow::MakeTransitionWidgetInternal::FItem::FItem(const FText & InDesc,const FText & InTooltip)
```

AST · строки 994–998

```
995 Инициализирует — : Desc(InDesc) , Tooltip(InTooltip)
997 Пустое тело функции.
```

<a id="sym-748967"></a>

## SStateTreeViewRow::MakeTransitionWidgetInternal::__anonbb425b680f02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1048 · function

```
SStateTreeViewRow::MakeTransitionWidgetInternal::__anonbb425b680f02(FStateTreeDataView Struct, const FGuid NodeID)
```

Лямбда AST · строки 1048–1065

```
1047 Захват лямбды — [&DescItems, TreeEditorData]
1049 Если (!Struct.IsValid())
1051   Завершает вызов без значения
1053 Цикл — for (TPropertyValueIterator<FStructProperty> It(Struct.GetStruct(), Struct.GetMemory()); It; ++It)
1055   Объявляет — const UScriptStruct* StructType = It.Key()->Struct;
1056   Если (StructType == TBaseStructure<FStateTreeStateLink>::Get())
1058     Объявляет — const FStateTreeStateLink& Link = *static_cast<const FStateTreeStateLink*>(It.Value());
1059     Если (Link.LinkType != EStateTreeTransitionType::None)
1061       Вызывает DescItems.Emplace(Link, NodeID)
```

<a id="sym-748968"></a>

## SStateTreeViewRow::MakeTransitionWidgetInternal::__anonbb425b681002

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1100 · function

```
SStateTreeViewRow::MakeTransitionWidgetInternal::__anonbb425b681002
```

Лямбда AST · строки 1100–1103

```
1099 Захват лямбды — [WeakState = WeakState]
1101 Объявляет — const UStateTreeState* State = WeakState.Get();
1102 Возвращает State && State->bEnabled
```

<a id="sym-748969"></a>

## SStateTreeViewRow::MakeTransitionWidgetInternal::__anonbb425b681102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1138 · function

```
SStateTreeViewRow::MakeTransitionWidgetInternal::__anonbb425b681102()
```

Лямбда AST · строки 1138–1144

```
1137 Захват лямбды — [WeakEditorData = WeakEditorData, Item]
1139 Если (!Item.Desc.IsEmpty())
1141   Возвращает Item.Desc
1143 Возвращает UE::StateTree::Editor::GetStateLinkDesc(WeakEditorData.Get(), Item.Link, EStateTreeNodeFormatting::RichText)
```

<a id="sym-748970"></a>

## SStateTreeViewRow::MakeTransitionWidgetInternal::__anonbb425b681202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1146 · function

```
SStateTreeViewRow::MakeTransitionWidgetInternal::__anonbb425b681202()
```

Лямбда AST · строки 1146–1152

```
1145 Захват лямбды — [this, Item]
1147 Если (!Item.Tooltip.IsEmpty())
1149   Возвращает Item.Tooltip
1151 Возвращает GetLinkTooltip(Item.Link, Item.NodeID)
```

<a id="sym-748971"></a>

## SStateTreeViewRow::MakeFlagsWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1166 · function

```
void SStateTreeViewRow::MakeFlagsWidget()
```

AST · строки 1166–1276

```
1168 Вызывает FlagsContainer->SetPadding(FMargin(0.0f))
1169 Вызывает FlagsContainer->SetContent(SNullWidget::NullWidget)
1171 Объявляет — const UStateTree* StateTree = StateTreeViewModel ? StateTreeViewModel->GetStateTree() : nullptr;
1172 Объявляет — const UStateTreeState* State = WeakState.Get();
1173 Объявляет — const bool bDisplayFlags = EnumHasAllFlags(GetDefault<UStateTreeEditorUserSettings>()->GetStatesViewDisplayNodeType(), EStateTreeEditorUserSettingsNodeType::Flag);
1174 Объявляет — static constexpr FLinearColor IconTint = FLinearColor(1.0f, 1.0f, 1.0f, 0.5f);
1176 Если (bDisplayFlags && State && StateTree)
1178   Если (const FCompactStateTreeState* RuntimeState = StateTree->GetStateFromHandle(StateTree->GetStateHandleFromId(State->ID)))
1180     Объявляет — const bool bHasEvents = true;
1181     Объявляет — const bool bHasBroadcastedDelegates = true;
1182     Если (RuntimeState->bHasCustomTickRate || RuntimeState->DoesRequestTickTasks(bHasEvents) || RuntimeState->ShouldTickTransitions(bHasEvents, bHasBroadcastedDelegates))
1186       Объявляет — bool bShow = true;
1187       Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox);
1188       Если (RuntimeState->bHasCustomTickRate)
1190         Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Flags.Tick")) .ColorAndOpacity(IconTint) .ToolTipText(LOCTEXT("StateCustomTick", "The state has a custom tick rate.")) ]
1200       Иначе
1200         Если (RuntimeState->bCachedRequestTick)
1202           Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Flags.Tick")) .ColorAndOpacity(IconTint) .ToolTipText(LOCTEXT("StateNodeTick", "The state contains at least one task that ticks at runtime.")) ]
1213         Иначе
1213           Если (RuntimeState->bCachedRequestTickOnlyOnEvents)
1215             Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Flags.TickOnEvent")) .ColorAndOpacity(IconTint) .ToolTipText(LOCTEXT("StateNodeTickEvent", "The state contains at least one task that ticks at runtime when there's an event.")) ]
1225           Иначе
1225             Если (RuntimeState->bHasTransitionTasks)
1227               Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Flags.Tick")) .ColorAndOpacity(IconTint) .ToolTipText(LOCTEXT("StateNodeTickTransitionTask", "The state contains at least one task that ticks at runtime when evaluating transitions.")) ]
1237             Иначе
1237               Если (RuntimeState->bHasTickTriggerTransitions)
1239                 Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Flags.Tick")) .ColorAndOpacity(IconTint) .ToolTipText(LOCTEXT("StateNodeTickTransition", "The state contains at least one transition that ticks at runtime.")) ]
1249               Иначе
1249                 Если (RuntimeState->bHasEventTriggerTransitions)
1251                   Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Flags.TickOnEvent")) .ColorAndOpacity(IconTint) .ToolTipText(LOCTEXT("StateNodeTickTransitionEvent", "The state contains at least one transition that ticks at runtime when there's an event.")) ]
1261                 Иначе
1265                   Записывает в bShow значение false
1268       Если (bShow)
1270         Вызывает FlagsContainer->SetPadding(FMargin(4.0f))
1271         Вызывает FlagsContainer->SetContent(Box)
```

<a id="sym-748972"></a>

## SStateTreeViewRow::RequestRename

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1278 · function

```
void SStateTreeViewRow::RequestRename() const
```

AST · строки 1278–1284

```
1280 Если (NameTextBlock)
1282   Вызывает NameTextBlock->EnterEditingMode()
```

<a id="sym-748973"></a>

## SStateTreeViewRow::GetTitleColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1286 · function

```
FSlateColor SStateTreeViewRow::GetTitleColor(const float Alpha,const float Lighten) const
```

AST · строки 1286–1316

```
1288 Объявляет — const UStateTreeState* State = WeakState.Get();
1289 Объявляет — const UStateTreeEditorData* EditorData = WeakEditorData.Get();
1291 Объявляет — FLinearColor Color(FColor(31, 151, 167));
1293 Если (State && StateTreeViewModel)
1295   Записывает в Color значение StateTreeViewModel->GetStateColor(State)
1299   Если (UStateCentricViewSettings::IsStateCentricViewEnabled() && UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(StateTreeViewModel.Get()).bEnableHierarchyDrivenColors)
1301     Записывает в Color значение StateTreeViewModel->GetHierarchyBasedBackgroundColor(State)
1304   Если (IsRootState() || State->Type == EStateTreeStateType::Subtree)
1306     Записывает в Color значение UE::StateTree::Editor::LerpColorSRGB(Color, FColor::Black, 0.25f)
1310 Если (Lighten > 0.0f)
1312   Записывает в Color значение UE::StateTree::Editor::LerpColorSRGB(Color, FColor::White, Lighten)
1315 Возвращает Color.CopyWithNewOpacity(Alpha)
```

<a id="sym-748974"></a>

## SStateTreeViewRow::GetActiveStateColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1318 · function

```
FSlateColor SStateTreeViewRow::GetActiveStateColor() const
```

AST · строки 1318–1333

```
1320 Если (const UStateTreeState* State = WeakState.Get())
1322   Если (StateTreeViewModel && StateTreeViewModel->IsStateActiveInDebugger(*State))
1324     Возвращает FLinearColor::Yellow
1326   Если (StateTreeViewModel && StateTreeViewModel->IsSelected(State))
1328     Возвращает FStateTreeEditorStyle::Get().GetSlateColor("Colors.StateSelection")
1332 Возвращает FLinearColor::Transparent
```

<a id="sym-748975"></a>

## SStateTreeViewRow::GetSubTreeMarkerColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1335 · function

```
FSlateColor SStateTreeViewRow::GetSubTreeMarkerColor() const
```

AST · строки 1335–1348

```
1338 Если (const UStateTreeState* State = WeakState.Get())
1340   Если (IsRootState() || State->Type == EStateTreeStateType::Subtree)
1342     Объявляет — const FSlateColor TitleColor = GetTitleColor();
1343     Возвращает UE::StateTree::Editor::LerpColorSRGB(TitleColor.GetSpecifiedColor(), FLinearColor::White, 0.2f)
1347 Возвращает GetTitleColor()
```

<a id="sym-748976"></a>

## SStateTreeViewRow::GetSubTreeVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1350 · function

```
EVisibility SStateTreeViewRow::GetSubTreeVisibility() const
```

AST · строки 1350–1360

```
1352 Если (const UStateTreeState* State = WeakState.Get())
1354   Если (IsRootState() || State->Type == EStateTreeStateType::Subtree)
1356     Возвращает EVisibility::Visible
1359 Возвращает EVisibility::Collapsed
```

<a id="sym-748977"></a>

## SStateTreeViewRow::GetStateDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1362 · function

```
FText SStateTreeViewRow::GetStateDesc() const
```

AST · строки 1362–1369

```
1364 Если (const UStateTreeState* State = WeakState.Get())
1366   Возвращает FText::FromName(State->Name)
1368 Возвращает FText::FromName(FName())
```

<a id="sym-748978"></a>

## SStateTreeViewRow::GetStateIDDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1371 · function

```
FText SStateTreeViewRow::GetStateIDDesc() const
```

AST · строки 1371–1378

```
1373 Если (const UStateTreeState* State = WeakState.Get())
1375   Возвращает FText::FromString(*LexToString(State->ID))
1377 Возвращает FText::FromName(FName())
```

<a id="sym-748979"></a>

## SStateTreeViewRow::GetConditionVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1380 · function

```
EVisibility SStateTreeViewRow::GetConditionVisibility() const
```

AST · строки 1380–1387

```
1382 Если (const UStateTreeState* State = WeakState.Get())
1384   Возвращает State->EnterConditions.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
1386 Возвращает EVisibility::Collapsed
```

<a id="sym-748980"></a>

## SStateTreeViewRow::GetStateBreakpointVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1389 · function

```
EVisibility SStateTreeViewRow::GetStateBreakpointVisibility() const
```

AST · строки 1389–1400

```
1391 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
1392   Объявляет — const UStateTreeState* State = WeakState.Get();
1393   Объявляет — const UStateTreeEditorData* EditorData = WeakEditorData.Get();
1394   Если (State != nullptr && EditorData != nullptr)
1396     Возвращает (EditorData != nullptr && EditorData->HasAnyBreakpoint(State->ID)) ? EVisibility::Visible : EVisibility::Hidden
1399 Возвращает EVisibility::Hidden
```

<a id="sym-748981"></a>

## SStateTreeViewRow::GetStateBreakpointTooltipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1402 · function

```
FText SStateTreeViewRow::GetStateBreakpointTooltipText() const
```

AST · строки 1402–1429

```
1404 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
1405   Объявляет — const UStateTreeState* State = WeakState.Get();
1406   Объявляет — const UStateTreeEditorData* EditorData = WeakEditorData.Get();
1407   Если (State != nullptr && EditorData != nullptr)
1409     Объявляет — const bool bHasBreakpointOnEnter = EditorData->HasBreakpoint(State->ID, EStateTreeBreakpointType::OnEnter);
1410     Объявляет — const bool bHasBreakpointOnExit = EditorData->HasBreakpoint(State->ID, EStateTreeBreakpointType::OnExit);
1412     Если (bHasBreakpointOnEnter && bHasBreakpointOnExit)
1414       Возвращает LOCTEXT("StateTreeStateBreakpointOnEnterAndOnExitTooltip","Break when entering or exiting state")
1417     Если (bHasBreakpointOnEnter)
1419       Возвращает LOCTEXT("StateTreeStateBreakpointOnEnterTooltip","Break when entering state")
1422     Если (bHasBreakpointOnExit)
1424       Возвращает LOCTEXT("StateTreeStateBreakpointOnExitTooltip","Break when exiting state")
1428 Возвращает FText::GetEmpty()
```

<a id="sym-748982"></a>

## SStateTreeViewRow::GetSelectorIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1431 · function

```
const FSlateBrush * SStateTreeViewRow::GetSelectorIcon() const
```

AST · строки 1431–1439

```
1433 Если (const UStateTreeState* State = WeakState.Get())
1435   Возвращает FStateTreeEditorStyle::GetBrushForSelectionBehaviorType(State->SelectionBehavior, !State->Children.IsEmpty(), State->Type)
1438 Возвращает nullptr
```

<a id="sym-748983"></a>

## SStateTreeViewRow::GetSelectorTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1441 · function

```
FText SStateTreeViewRow::GetSelectorTooltip() const
```

AST · строки 1441–1477

```
1443 Если (const UStateTreeState* State = WeakState.Get())
1445   Объявляет — const UEnum* Enum = StaticEnum<EStateTreeStateSelectionBehavior>();
1446   Вызывает check(Enum)
1447   Объявляет — const int32 Index = Enum->GetIndexByValue((int64)State->SelectionBehavior);
1449   Выбор ветви — switch (State->SelectionBehavior)
1451     Ветка EStateTreeStateSelectionBehavior::None
1452     Ветка EStateTreeStateSelectionBehavior::TryEnterState
1453     Ветка EStateTreeStateSelectionBehavior::TryFollowTransitions
1454       Возвращает Enum->GetToolTipTextByIndex(Index)
1455     Ветка EStateTreeStateSelectionBehavior::TrySelectChildrenInOrder
1456     Ветка EStateTreeStateSelectionBehavior::TrySelectChildrenAtRandom
1457     Ветка EStateTreeStateSelectionBehavior::TrySelectChildrenWithHighestUtility
1458     Ветка EStateTreeStateSelectionBehavior::TrySelectChildrenAtRandomWeightedByUtility
1459       Если (State->Children.IsEmpty() || State->Type == EStateTreeStateType::Linked || State->Type == EStateTreeStateType::LinkedAsset)
1463         Объявляет — const int32 EnterStateIndex = Enum->GetIndexByValue((int64)EStateTreeStateSelectionBehavior::TryEnterState);
1464         Возвращает FText::Format(LOCTEXT("ConvertedToEnterState", "{0}\nAutomatically converted from '{1}' because the State has no child States."), Enum->GetToolTipTextByIndex(EnterStateIndex), UEnum::GetDisplayValueAsText(State->SelectionBehavior))
1467       Иначе
1469         Возвращает Enum->GetToolTipTextByIndex(Index)
1471     Ветка default
1472       Вызывает check(false)
1476 Возвращает FText::GetEmpty()
```

<a id="sym-748984"></a>

## SStateTreeViewRow::GetStateTypeTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1479 · function

```
FText SStateTreeViewRow::GetStateTypeTooltip() const
```

AST · строки 1479–1490

```
1481 Если (const UStateTreeState* State = WeakState.Get())
1483   Объявляет — const UEnum* Enum = StaticEnum<EStateTreeStateType>();
1484   Вызывает check(Enum)
1485   Объявляет — const int32 Index = Enum->GetIndexByValue((int64)State->Type);
1486   Возвращает Enum->GetToolTipTextByIndex(Index)
1489 Возвращает FText::GetEmpty()
```

<a id="sym-748985"></a>

## SStateTreeViewRow::GetTaskNodeByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1492 · function

```
const FStateTreeEditorNode * SStateTreeViewRow::GetTaskNodeByID(FGuid TaskID) const
```

AST · строки 1492–1505

```
1494 Объявляет — const UStateTreeState* State = WeakState.Get();
1495 Объявляет — const UStateTreeEditorData* EditorData = WeakEditorData.Get();
1496 Если (EditorData != nullptr && State != nullptr)
1499   Возвращает State->Tasks.FindByPredicate([&TaskID](const FStateTreeEditorNode& Node) { return Node.ID == TaskID; })
1504 Возвращает nullptr
```

<a id="sym-748986"></a>

## SStateTreeViewRow::GetTaskNodeByID::__anonbb425b681302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1500 · function

```
SStateTreeViewRow::GetTaskNodeByID::__anonbb425b681302(const FStateTreeEditorNode& Node)
```

Лямбда AST · строки 1500–1502

```
1499 Захват лямбды — [&TaskID]
1501 Возвращает Node.ID == TaskID
```

<a id="sym-748987"></a>

## SStateTreeViewRow::GetTaskIconVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1507 · function

```
EVisibility SStateTreeViewRow::GetTaskIconVisibility(FGuid TaskID) const
```

AST · строки 1507–1518

```
1509 Объявляет — bool bHasIcon = false;
1510 Если (const FStateTreeEditorNode* TaskNode = GetTaskNodeByID(TaskID))
1512   Если (const FStateTreeNodeBase* BaseNode = TaskNode->GetNode().GetPtr<const FStateTreeNodeBase>())
1514     Записывает в bHasIcon значение !BaseNode->GetIconName().IsNone()
1517 Возвращает bHasIcon ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748988"></a>

## SStateTreeViewRow::GetTaskIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1520 · function

```
const FSlateBrush * SStateTreeViewRow::GetTaskIcon(FGuid TaskID) const
```

AST · строки 1520–1530

```
1522 Если (const FStateTreeEditorNode* TaskNode = GetTaskNodeByID(TaskID))
1524   Если (const FStateTreeNodeBase* BaseNode = TaskNode->GetNode().GetPtr<const FStateTreeNodeBase>())
1526     Возвращает UE::StateTreeEditor::EditorNodeUtils::ParseIcon(BaseNode->GetIconName()).GetIcon()
1529 Возвращает nullptr
```

<a id="sym-748989"></a>

## SStateTreeViewRow::GetTaskIconColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1532 · function

```
FSlateColor SStateTreeViewRow::GetTaskIconColor(FGuid TaskID) const
```

AST · строки 1532–1542

```
1534 Если (const FStateTreeEditorNode* TaskNode = GetTaskNodeByID(TaskID))
1536   Если (const FStateTreeNodeBase* BaseNode = TaskNode->GetNode().GetPtr<const FStateTreeNodeBase>())
1538     Возвращает FLinearColor(BaseNode->GetIconColor())
1541 Возвращает FSlateColor::UseForeground()
```

<a id="sym-748990"></a>

## SStateTreeViewRow::GetTaskDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1544 · function

```
FText SStateTreeViewRow::GetTaskDesc(FGuid TaskID,EStateTreeNodeFormatting Formatting) const
```

AST · строки 1544–1562

```
1546 Объявляет — FText TaskName;
1547 Если (const UStateTreeEditorData* EditorData = WeakEditorData.Get())
1549   Если (const FStateTreeEditorNode* TaskNode = GetTaskNodeByID(TaskID))
1551     Если (UE::StateTree::Editor::GbDisplayItemIds)
1553       Записывает в TaskName значение FText::Format(LOCTEXT("NodeNameWithID", "{0} ({1})"), EditorData->GetNodeDescription(*TaskNode, Formatting), FText::AsCultureInvariant(*LexToString(TaskID)))
1555     Иначе
1557       Записывает в TaskName значение EditorData->GetNodeDescription(*TaskNode, Formatting)
1561 Возвращает TaskName
```

<a id="sym-748991"></a>

## SStateTreeViewRow::GetConditionNodeByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1564 · function

```
const FStateTreeEditorNode * SStateTreeViewRow::GetConditionNodeByID(FGuid ConditionID) const
```

AST · строки 1564–1577

```
1566 Объявляет — const UStateTreeState* State = WeakState.Get();
1567 Объявляет — const UStateTreeEditorData* EditorData = WeakEditorData.Get();
1568 Если (EditorData != nullptr && State != nullptr)
1571   Возвращает State->EnterConditions.FindByPredicate([&ConditionID](const FStateTreeEditorNode& Node) { return Node.ID == ConditionID; })
1576 Возвращает nullptr
```

<a id="sym-748992"></a>

## SStateTreeViewRow::GetConditionNodeByID::__anonbb425b681402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1572 · function

```
SStateTreeViewRow::GetConditionNodeByID::__anonbb425b681402(const FStateTreeEditorNode& Node)
```

Лямбда AST · строки 1572–1574

```
1571 Захват лямбды — [&ConditionID]
1573 Возвращает Node.ID == ConditionID
```

<a id="sym-748993"></a>

## SStateTreeViewRow::GetConditionIconVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1579 · function

```
EVisibility SStateTreeViewRow::GetConditionIconVisibility(FGuid ConditionID) const
```

AST · строки 1579–1590

```
1581 Объявляет — bool bHasIcon = false;
1582 Если (const FStateTreeEditorNode* Node = GetConditionNodeByID(ConditionID))
1584   Если (const FStateTreeNodeBase* BaseNode = Node->GetNode().GetPtr<const FStateTreeNodeBase>())
1586     Записывает в bHasIcon значение !BaseNode->GetIconName().IsNone()
1589 Возвращает bHasIcon ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-748994"></a>

## SStateTreeViewRow::GetConditionIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1592 · function

```
const FSlateBrush * SStateTreeViewRow::GetConditionIcon(FGuid ConditionID) const
```

AST · строки 1592–1602

```
1594 Если (const FStateTreeEditorNode* Node = GetConditionNodeByID(ConditionID))
1596   Если (const FStateTreeNodeBase* BaseNode = Node->GetNode().GetPtr<const FStateTreeNodeBase>())
1598     Возвращает UE::StateTreeEditor::EditorNodeUtils::ParseIcon(BaseNode->GetIconName()).GetIcon()
1601 Возвращает nullptr
```

<a id="sym-748995"></a>

## SStateTreeViewRow::GetConditionIconColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1604 · function

```
FSlateColor SStateTreeViewRow::GetConditionIconColor(FGuid ConditionID) const
```

AST · строки 1604–1614

```
1606 Если (const FStateTreeEditorNode* Node = GetConditionNodeByID(ConditionID))
1608   Если (const FStateTreeNodeBase* BaseNode = Node->GetNode().GetPtr<const FStateTreeNodeBase>())
1610     Возвращает FLinearColor(BaseNode->GetIconColor())
1613 Возвращает FSlateColor::UseForeground()
```

<a id="sym-748996"></a>

## SStateTreeViewRow::GetConditionDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1616 · function

```
FText SStateTreeViewRow::GetConditionDesc(FGuid ConditionID,EStateTreeNodeFormatting Formatting) const
```

AST · строки 1616–1634

```
1618 Объявляет — FText Description;
1619 Если (const UStateTreeEditorData* EditorData = WeakEditorData.Get())
1621   Если (const FStateTreeEditorNode* Node = GetConditionNodeByID(ConditionID))
1623     Если (UE::StateTree::Editor::GbDisplayItemIds)
1625       Записывает в Description значение FText::Format(LOCTEXT("NodeNameWithID", "{0} ({1})"), EditorData->GetNodeDescription(*Node, Formatting), FText::AsCultureInvariant(*LexToString(ConditionID)))
1627     Иначе
1629       Записывает в Description значение EditorData->GetNodeDescription(*Node, Formatting)
1633 Возвращает Description
```

<a id="sym-748997"></a>

## SStateTreeViewRow::GetOperandText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1636 · function

```
FText SStateTreeViewRow::GetOperandText(const int32 ConditionIndex) const
```

AST · строки 1636–1668

```
1638 Объявляет — const UStateTreeState* State = WeakState.Get();
1639 Если (!State || !State->EnterConditions.IsValidIndex(ConditionIndex))
1642   Возвращает FText::GetEmpty()
1647 Если (ConditionIndex == 0)
1649   Возвращает LOCTEXT("IfOperand", "IF")
1652 Объявляет — const EStateTreeExpressionOperand Operand = State->EnterConditions[ConditionIndex].ExpressionOperand;
1654 Если (Operand == EStateTreeExpressionOperand::And)
1656   Возвращает LOCTEXT("AndOperand", "AND")
1658 Иначе
1658   Если (Operand == EStateTreeExpressionOperand::Or)
1660     Возвращает LOCTEXT("OrOperand", "OR")
1662   Иначе
1664     Вызывает ensureMsgf(false, TEXT("Unhandled operand %s"), *UEnum::GetValueAsString(Operand))
1667 Возвращает FText::GetEmpty()
```

<a id="sym-748998"></a>

## SStateTreeViewRow::GetOpenParens

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1670 · function

```
FText SStateTreeViewRow::GetOpenParens(const int32 ConditionIndex) const
```

AST · строки 1670–1695

```
1672 Объявляет — const UStateTreeState* State = WeakState.Get();
1673 Если (!State || !State->EnterConditions.IsValidIndex(ConditionIndex))
1676   Возвращает FText::GetEmpty()
1679 Объявляет — const int32 NumConditions = State->EnterConditions.Num();
1680 Объявляет — const int32 CurrIndent = ConditionIndex == 0 ? 0 : (State->EnterConditions[ConditionIndex].ExpressionIndent + 1);
1681 Объявляет — const int32 NextIndent = (ConditionIndex + 1) >= NumConditions ? 0 : (State->EnterConditions[ConditionIndex + 1].ExpressionIndent + 1);
1682 Объявляет — const int32 DeltaIndent = NextIndent - CurrIndent;
1683 Объявляет — const int32 OpenParens = FMath::Max(0, DeltaIndent);
1685 Операция — static_assert(UE::StateTree::MaxExpressionIndent == 4);
1686 Выбор ветви — switch (OpenParens)
1688   Ветка 1
1688     Возвращает FText::FromString(TEXT("("))
1689   Ветка 2
1689     Возвращает FText::FromString(TEXT("(("))
1690   Ветка 3
1690     Возвращает FText::FromString(TEXT("((("))
1691   Ветка 4
1691     Возвращает FText::FromString(TEXT("(((("))
1692   Ветка 5
1692     Возвращает FText::FromString(TEXT("((((("))
1694 Возвращает FText::GetEmpty()
```

<a id="sym-748999"></a>

## SStateTreeViewRow::GetCloseParens

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1697 · function

```
FText SStateTreeViewRow::GetCloseParens(const int32 ConditionIndex) const
```

AST · строки 1697–1722

```
1699 Объявляет — const UStateTreeState* State = WeakState.Get();
1700 Если (!State || !State->EnterConditions.IsValidIndex(ConditionIndex))
1703   Возвращает FText::GetEmpty()
1706 Объявляет — const int32 NumConditions = State->EnterConditions.Num();
1707 Объявляет — const int32 CurrIndent = ConditionIndex == 0 ? 0 : (State->EnterConditions[ConditionIndex].ExpressionIndent + 1);
1708 Объявляет — const int32 NextIndent = (ConditionIndex + 1) >= NumConditions ? 0 : (State->EnterConditions[ConditionIndex + 1].ExpressionIndent + 1);
1709 Объявляет — const int32 DeltaIndent = NextIndent - CurrIndent;
1710 Объявляет — const int32 CloseParens = FMath::Max(0, -DeltaIndent);
1712 Операция — static_assert(UE::StateTree::MaxExpressionIndent == 4);
1713 Выбор ветви — switch (CloseParens)
1715   Ветка 1
1715     Возвращает FText::FromString(TEXT(")"))
1716   Ветка 2
1716     Возвращает FText::FromString(TEXT("))"))
1717   Ветка 3
1717     Возвращает FText::FromString(TEXT(")))"))
1718   Ветка 4
1718     Возвращает FText::FromString(TEXT("))))"))
1719   Ветка 5
1719     Возвращает FText::FromString(TEXT(")))))"))
1721 Возвращает FText::GetEmpty()
```

<a id="sym-749000"></a>

## SStateTreeViewRow::GetLinkedStateVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1725 · function

```
EVisibility SStateTreeViewRow::GetLinkedStateVisibility() const
```

AST · строки 1725–1732

```
1727 Если (const UStateTreeState* State = WeakState.Get())
1729   Возвращает (State->Type == EStateTreeStateType::Linked || State->Type == EStateTreeStateType::LinkedAsset) ? EVisibility::Visible : EVisibility::Collapsed
1731 Возвращает EVisibility::Collapsed
```

