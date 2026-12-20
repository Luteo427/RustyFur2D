# Записи 1078001–1079000

[По модулям](README.md) · [Предыдущий том](symbols-1078.md) · [Следующий том](symbols-1080.md)

<a id="sym-1078001"></a>

## FDetailGroup::IsResetVisible

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 306 · function

```
bool FDetailGroup::IsResetVisible() const
```

AST · строки 306–325

```
308 Если (bResetEnabled)
310   Объявляет — TArray<TSharedPtr<IPropertyHandle>> PropertyHandles;
312   Если (GetAllChildrenPropertyHandles(PropertyHandles))
314     Перебор — for (TSharedPtr<IPropertyHandle> PropertyHandle : PropertyHandles)
316       Если (PropertyHandle->DiffersFromDefault())
318         Возвращает true
324 Возвращает false
```

<a id="sym-1078002"></a>

## FDetailGroup::EnableReset

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 327 · function

```
void FDetailGroup::EnableReset(bool InValue)
```

Выполняет присваивание bResetEnabled из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 327–330

```
329 Записывает в bResetEnabled значение InValue
```

<a id="sym-1078003"></a>

## FDetailGroup::GetAllChildrenPropertyHandles

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 332 · function

```
bool FDetailGroup::GetAllChildrenPropertyHandles(TArray<TSharedPtr<IPropertyHandle>> & PropertyHandles) const
```

AST · строки 332–336

```
334 Вызывает PropertyHandles.Reserve(GroupChildren.Num())
335 Возвращает GetAllChildrenPropertyHandlesRecursive(this, PropertyHandles)
```

<a id="sym-1078004"></a>

## FDetailGroup::GetAllChildrenPropertyHandlesRecursive

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 338 · function

```
bool FDetailGroup::GetAllChildrenPropertyHandlesRecursive(const FDetailGroup * CurrentDetailGroup,TArray<TSharedPtr<IPropertyHandle>> & PropertyHandles) const
```

AST · строки 338–361

```
340 Объявляет — bool Result = false;
342 Перебор — for (const FDetailLayoutCustomization& Customization : CurrentDetailGroup->GroupChildren)
344   Если (Customization.HasPropertyNode())
346     Вызывает PropertyHandles.Add(Customization.PropertyRow->GetPropertyHandle())
347     Записывает в Result значение true
349   Иначе
349     Если (Customization.HasGroup())
351       Обновляет Result операцией &= с GetAllChildrenPropertyHandlesRecursive(Customization.DetailGroup.Get(), PropertyHandles)
353     Иначе
353       Если (Customization.HasCustomWidget())
355         Вызывает PropertyHandles.Append(Customization.WidgetDecl->GetPropertyHandles())
356         Записывает в Result значение true
360 Возвращает Result
```

<a id="sym-1078005"></a>

## FDetailGroup::FDetailGroup

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 21 · prototype

```
FDetailGroup::FDetailGroup(const FName InGroupName,TSharedRef<FDetailCategoryImpl> InParentCategory,const FText & InLocalizedDisplayName,const bool bInStartExpanded=false)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077975)

<a id="sym-1078006"></a>

## FDetailGroup::HeaderRow

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 24 · prototype

```
FDetailWidgetRow & FDetailGroup::HeaderRow()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077976)

Комментарий исходника

```
IDetailGroup interface
```

<a id="sym-1078007"></a>

## FDetailGroup::HeaderProperty

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 25 · prototype

```
IDetailPropertyRow & FDetailGroup::HeaderProperty(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077977)

<a id="sym-1078008"></a>

## FDetailGroup::AddWidgetRow

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 26 · prototype

```
FDetailWidgetRow & FDetailGroup::AddWidgetRow()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077978)

<a id="sym-1078009"></a>

## FDetailGroup::AddPropertyRow

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 27 · prototype

```
IDetailPropertyRow & FDetailGroup::AddPropertyRow(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077979)

<a id="sym-1078010"></a>

## FDetailGroup::AddExternalStructureProperty

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 28 · prototype

```
IDetailPropertyRow & FDetailGroup::AddExternalStructureProperty(TSharedPtr<IStructureDataProvider> StructDataProvider,FName PropertyName,EPropertyLocation::Type Location,const FAddPropertyParams & Params)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077980)

<a id="sym-1078011"></a>

## FDetailGroup::AddExternalObjectProperty

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 29 · prototype

```
IDetailPropertyRow & FDetailGroup::AddExternalObjectProperty(const TArray<UObject * > & Objects,FName PropertyName,EPropertyLocation::Type Location,const FAddPropertyParams & Params)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077981)

<a id="sym-1078012"></a>

## FDetailGroup::AddGroup

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 30 · prototype

```
IDetailGroup & FDetailGroup::AddGroup(FName NewGroupName,const FText & InLocalizedDisplayName,bool bInStartExpanded=false)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077983)

<a id="sym-1078013"></a>

## FDetailGroup::GetToolTip

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 31 · prototype

```
const TOptional<FText> & FDetailGroup::GetToolTip() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077984)

<a id="sym-1078014"></a>

## FDetailGroup::SetToolTip

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 32 · prototype

```
void FDetailGroup::SetToolTip(const FText & ToolTip)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077985)

<a id="sym-1078015"></a>

## FDetailGroup::ToggleExpansion

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 33 · prototype

```
void FDetailGroup::ToggleExpansion(bool bExpand)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077986)

<a id="sym-1078016"></a>

## FDetailGroup::GetExpansionState

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 34 · prototype

```
bool FDetailGroup::GetExpansionState() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077987)

<a id="sym-1078017"></a>

## FDetailGroup::SetDisplayMode

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 35 · prototype

```
void FDetailGroup::SetDisplayMode(EDetailGroupDisplayMode Mode)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077989)

<a id="sym-1078018"></a>

## FDetailGroup::GetRowName

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 38 · function

```
FName FDetailGroup::GetRowName() const
```

AST · строки 38–38

```
38 Возвращает GroupName
```

<a id="sym-1078019"></a>

## FDetailGroup::GetCustomResetToDefault

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 39 · prototype

```
TOptional<FResetToDefaultOverride> FDetailGroup::GetCustomResetToDefault() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077988)

<a id="sym-1078020"></a>

## FDetailGroup::GetHeaderPropertyRow

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 41 · prototype

```
TSharedPtr<FDetailPropertyRow> FDetailGroup::GetHeaderPropertyRow() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077990)

<a id="sym-1078021"></a>

## FDetailGroup::GetHeaderPropertyNode

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 42 · prototype

```
TSharedPtr<FPropertyNode> FDetailGroup::GetHeaderPropertyNode() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077991)

<a id="sym-1078022"></a>

## FDetailGroup::GetGroupName

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 45 · function

```
FName FDetailGroup::GetGroupName() const
```

Возвращает результат GetRowName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает GetRowName()
```

<a id="sym-1078023"></a>

## FDetailGroup::GetNumChildren

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 48 · function

```
int32 FDetailGroup::GetNumChildren() const
```

Возвращает результат GroupChildren.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает GroupChildren.Num()
```

<a id="sym-1078024"></a>

## FDetailGroup::GetGroupDisplayName

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 51 · function

```
const FText & FDetailGroup::GetGroupDisplayName() const
```

Границы Ctags · строки 51–51

```
51 Возвращает LocalizedDisplayName
```

<a id="sym-1078025"></a>

## FDetailGroup::HasColumns

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 54 · prototype

```
bool FDetailGroup::HasColumns() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077992)

Комментарий исходника

```
Whether or not the group has columns
```

<a id="sym-1078026"></a>

## FDetailGroup::RequiresTick

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 57 · prototype

```
bool FDetailGroup::RequiresTick() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077993)

Комментарий исходника

```
@return true if this row should be ticked
```

<a id="sym-1078027"></a>

## FDetailGroup::ShouldStartExpanded

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 60 · function

```
bool FDetailGroup::ShouldStartExpanded() const
```

AST · строки 60–60

```
60 Возвращает bStartExpanded
```

<a id="sym-1078028"></a>

## FDetailGroup::GetDisplayMode

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 63 · function

```
EDetailGroupDisplayMode FDetailGroup::GetDisplayMode() const
```

AST · строки 63–63

```
63 Возвращает DisplayMode
```

<a id="sym-1078029"></a>

## FDetailGroup::GetGroupVisibility

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 68 · prototype

```
EVisibility FDetailGroup::GetGroupVisibility() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077994)

Комментарий исходника

```
@return The visibility of this group
```

<a id="sym-1078030"></a>

## FDetailGroup::OnItemNodeInitialized

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 77 · prototype

```
void FDetailGroup::OnItemNodeInitialized(TSharedRef<class FDetailItemNode> InTreeNode,TSharedRef<FDetailCategoryImpl> InParentCategory,const TAttribute<bool> & InIsParentEnabled)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077996)

Комментарий исходника

```
Called by the owning item node when it has been initialized

@param InTreeNode		The node that owns this group
@param InParentCategory	The category this group is located in
@param InIsParentEnabled	Whether or not the parent node is enabled
```

<a id="sym-1078031"></a>

## FDetailGroup::GetWidgetRow

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 80 · prototype

```
FDetailWidgetRow FDetailGroup::GetWidgetRow()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077995)

Комментарий исходника

```
@return the row which should be displayed for this group
```

<a id="sym-1078032"></a>

## FDetailGroup::OnGenerateChildren

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 87 · prototype

```
void FDetailGroup::OnGenerateChildren(FDetailNodeList & OutChildren)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077997)

Комментарий исходника

```
Called to generate children of this group

@param OutChildren	The list of children to add to
```

<a id="sym-1078033"></a>

## FDetailGroup::EnableReset

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 93 · prototype

```
void FDetailGroup::EnableReset(bool InValue)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078002)

Комментарий исходника

```
Permit resetting all the properties in the group
```

<a id="sym-1078034"></a>

## FDetailGroup::FindPropertyRow

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 98 · prototype

```
TSharedPtr<IDetailPropertyRow> FDetailGroup::FindPropertyRow(TSharedRef<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077982)

Комментарий исходника

```
Return the property row associated with the specified property handle
```

<a id="sym-1078035"></a>

## FDetailGroup::GetOnDetailGroupReset

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 103 · function

```
FDetailGroupReset & FDetailGroup::GetOnDetailGroupReset()
```

Границы Ctags · строки 103–103

```
103 Возвращает OnDetailGroupReset
```

<a id="sym-1078036"></a>

## FDetailGroup::OnPasteFromText

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 108 · function

```
TSharedPtr<FOnPasteFromText> FDetailGroup::OnPasteFromText() const
```

AST · строки 108–108

```
108 Возвращает PasteFromTextDelegate
```

<a id="sym-1078037"></a>

## FDetailGroup::OnCopyToText

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 113 · function

```
TSharedPtr<FOnCopyToText> FDetailGroup::OnCopyToText() const
```

AST · строки 113–113

```
113 Возвращает CopyToTextDelegate
```

<a id="sym-1078038"></a>

## FDetailGroup::OnNameClicked

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 120 · prototype

```
FReply FDetailGroup::OnNameClicked()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077998)

Комментарий исходника

```
Called when the name of the group is clicked to expand the group
```

<a id="sym-1078039"></a>

## FDetailGroup::MakeNameWidget

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 125 · prototype

```
TSharedRef<SWidget> FDetailGroup::MakeNameWidget()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077999)

Комментарий исходника

```
Makes a name widget for this group
```

<a id="sym-1078040"></a>

## FDetailGroup::OnResetClicked

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 128 · prototype

```
void FDetailGroup::OnResetClicked()
```

[Разбор связанной реализации](symbols-1078.md#sym-1078000)

Комментарий исходника

```
Called when the "Reset to Default" button for the location has been clicked
```

<a id="sym-1078041"></a>

## FDetailGroup::IsResetVisible

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 129 · prototype

```
bool FDetailGroup::IsResetVisible() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078001)

<a id="sym-1078042"></a>

## FDetailGroup::GetAllChildrenPropertyHandles

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 130 · prototype

```
bool FDetailGroup::GetAllChildrenPropertyHandles(TArray<TSharedPtr<IPropertyHandle>> & PropertyHandles) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078003)

<a id="sym-1078043"></a>

## FDetailGroup::GetAllChildrenPropertyHandlesRecursive

Source/Editor/PropertyEditor/Private/DetailGroup.h, строка 131 · prototype

```
bool FDetailGroup::GetAllChildrenPropertyHandlesRecursive(const FDetailGroup * CurrentDetailGroup,TArray<TSharedPtr<IPropertyHandle>> & PropertyHandles) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078004)

<a id="sym-1078044"></a>

## FDetailItemNode::FDetailItemNode

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 22 · function

```
FDetailItemNode::FDetailItemNode(const FDetailLayoutCustomization & InCustomization,TSharedRef<FDetailCategoryImpl> InParentCategory,TAttribute<bool> InIsParentEnabled,TSharedPtr<IDetailGroup> InParentGroup)
```

AST · строки 22–36

```
23 Инициализирует — : Customization( InCustomization ) , ParentCategory( InParentCategory ) , ParentGroup(InParentGroup) , IsParentEnabled( InIsParentEnabled ) , CachedItemVisibility( EVisibility::Visible ) , bForceHidden( false ) , bShouldBeVisibleDueToFiltering( false ) , bShouldBeVisibleDueToChildFiltering( false ) , bTickable( false ) , bIsExpanded( InCustomization.HasCustomBuilder() ? !InCustomization.CustomBuilderRow->IsInitiallyCollapsed() : false ) , bIsHighlighted( false )
35 Вызывает SetParentNode(InParentCategory)
```

<a id="sym-1078045"></a>

## FDetailItemNode::Initialize

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 38 · function

```
void FDetailItemNode::Initialize()
```

AST · строки 38–82

```
40 Объявляет — bool bHasCustomPropertyRowWidget = Customization.PropertyRow && ( Customization.PropertyRow->CustomNameWidget() || Customization.PropertyRow->CustomValueWidget());
44 Если ( bHasCustomPropertyRowWidget || ( Customization.HasCustomWidget() && Customization.WidgetDecl->VisibilityAttr.IsBound() ) || ( Customization.HasCustomBuilder() && Customization.CustomBuilderRow->RequiresTick() ) || ( Customization.HasPropertyNode() && Customization.PropertyRow->RequiresTick() ) || ( Customization.HasGroup() && Customization.DetailGroup->RequiresTick() ) )
51   Записывает в bTickable значение true
52   Если (const TSharedPtr<FDetailCategoryImpl> ParentCategoryPtr = ParentCategory.Pin())
54     Вызывает ParentCategoryPtr->AddTickableNode(*this)
58 Если ( Customization.HasPropertyNode() )
60   Вызывает InitPropertyEditor()
62 Иначе
62   Если ( Customization.HasCustomBuilder() )
64     Вызывает InitCustomBuilder()
66   Иначе
66     Если ( Customization.HasGroup() )
68       Вызывает InitGroup()
71 Если (Customization.PropertyRow.IsValid() && Customization.PropertyRow->GetForceAutoExpansion())
73   Объявляет — const bool bShouldExpand = true;
74   Объявляет — const bool bSaveState = false;
75   Вызывает SetExpansionState(bShouldExpand, bSaveState)
78 Вызывает RefreshCachedVisibility()
80 Объявляет — const bool bUpdateFilteredNodes = false;
81 Вызывает GenerateChildren( bUpdateFilteredNodes )
```

<a id="sym-1078046"></a>

## FDetailItemNode::~FDetailItemNode

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 84 · function

```
FDetailItemNode::~FDetailItemNode()
```

AST · строки 84–90

```
86 Если ( bTickable && ParentCategory.IsValid() )
88   Вызывает ParentCategory.Pin()->RemoveTickableNode( *this )
```

<a id="sym-1078047"></a>

## FDetailItemNode::GetNodeType

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 92 · function

```
EDetailNodeType FDetailItemNode::GetNodeType() const
```

AST · строки 92–102

```
94 Если (Customization.HasPropertyNode() && Customization.GetPropertyNode()->AsCategoryNode())
96   Возвращает EDetailNodeType::Category
98 Иначе
100   Возвращает EDetailNodeType::Item
```

<a id="sym-1078048"></a>

## FDetailItemNode::CreatePropertyHandle

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 104 · function

```
TSharedPtr<IPropertyHandle> FDetailItemNode::CreatePropertyHandle() const
```

AST · строки 104–129

```
106 Объявляет — TSharedPtr<FDetailCategoryImpl> ParentCategoryPtr = ParentCategory.Pin();
107 Если (Customization.HasPropertyNode() && ParentCategoryPtr.IsValid())
109   Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = ParentCategoryPtr->GetParentLayoutImpl();
110   Если (ParentLayout.IsValid())
112     Возвращает ParentLayout->GetPropertyHandle(Customization.GetPropertyNode())
115 Иначе
115   Если (Customization.HasCustomWidget())
117     Объявляет — const TArray<TSharedPtr<IPropertyHandle>>& Handles = Customization.WidgetDecl->GetPropertyHandles();
118     Если (Handles.Num() > 0)
120       Возвращает Handles[0]
123   Иначе
123     Если (Customization.HasCustomBuilder())
125       Возвращает Customization.CustomBuilderRow->GetPropertyHandle()
128 Возвращает nullptr
```

<a id="sym-1078049"></a>

## FDetailItemNode::GetFilterStrings

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 131 · function

```
void FDetailItemNode::GetFilterStrings(TArray<FString> & OutFilterStrings) const
```

AST · строки 131–150

```
133 Если (!Customization.GetFilterTextString().IsEmpty())
135   Вызывает OutFilterStrings.Add(Customization.GetFilterTextString().ToString())
138 Если (Customization.HasPropertyNode())
140   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Customization.GetPropertyNode();
141   Если (PropertyNode.IsValid())
143     Вызывает OutFilterStrings.Add(GetPropertyNode()->GetDisplayName().ToString())
144     Если (PropertyNode->GetDisplayName().ToString() != PropertyNode->GetProperty()->GetName())
146       Вызывает OutFilterStrings.Add(PropertyNode->GetProperty()->GetName())
```

<a id="sym-1078050"></a>

## FDetailItemNode::GetInitiallyCollapsed

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 152 · function

```
bool FDetailItemNode::GetInitiallyCollapsed() const
```

AST · строки 152–159

```
154 Если (Customization.IsValidCustomization() && Customization.PropertyRow.IsValid())
156   Возвращает Customization.PropertyRow->GetForceAutoExpansion() == false
158 Возвращает true
```

<a id="sym-1078051"></a>

## FDetailItemNode::InitPropertyEditor

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 161 · function

```
void FDetailItemNode::InitPropertyEditor()
```

AST · строки 161–201

```
163 Объявляет — FProperty* NodeProperty = Customization.GetPropertyNode()->GetProperty();
165 Если ( NodeProperty && (NodeProperty->IsA<FArrayProperty>() || NodeProperty->IsA<FSetProperty>() || NodeProperty->IsA<FMapProperty>() || NodeProperty->IsA<FOptionalProperty>()))
167   Объявляет — const bool bUpdateFilteredNodes = false;
168   Объявляет — FSimpleDelegate OnRegenerateChildren = FSimpleDelegate::CreateSP( this, &FDetailItemNode::GenerateChildren, bUpdateFilteredNodes );
170   Вызывает Customization.GetPropertyNode()->SetOnRebuildChildren( OnRegenerateChildren )
173 Вызывает Customization.PropertyRow->OnItemNodeInitialized( ParentCategory.Pin().ToSharedRef(), IsParentEnabled, ParentGroup.IsValid() ? ParentGroup.Pin() : nullptr )
175 Если (Customization.HasExternalPropertyRow())
177   Объявляет — const bool bSaveState = false;
178   Вызывает SetExpansionState(ParentCategory.Pin()->GetSavedExpansionState(*this), bSaveState)
180 Иначе
180   Если (CastField<FStructProperty>(NodeProperty))
182     Объявляет — const bool bSaveState = false;
186     Объявляет — bool bExpanded = Customization.GetPropertyNode()->HasNodeFlags(EPropertyNodeFlags::Expanded);
194     Если (!bExpanded && Customization.GetPropertyNode()->GetArrayIndex() == INDEX_NONE)
196       Записывает в bExpanded значение ParentCategory.Pin()->GetSavedExpansionState(*this)
199     Вызывает SetExpansionState(bExpanded, bSaveState)
```

<a id="sym-1078052"></a>

## FDetailItemNode::InitCustomBuilder

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 203 · function

```
void FDetailItemNode::InitCustomBuilder()
```

AST · строки 203–214

```
205 Вызывает Customization.CustomBuilderRow->OnItemNodeInitialized( AsShared(), ParentCategory.Pin().ToSharedRef(), IsParentEnabled )
208 Объявляет — FName BuilderName = Customization.CustomBuilderRow->GetCustomBuilderName();
209 Если ( BuilderName != NAME_None )
211   Объявляет — const bool bSaveState = false;
212   Вызывает SetExpansionState(ParentCategory.Pin()->GetSavedExpansionState(*this), bSaveState)
```

<a id="sym-1078053"></a>

## FDetailItemNode::InitGroup

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 216 · function

```
void FDetailItemNode::InitGroup()
```

AST · строки 216–234

```
218 Вызывает Customization.DetailGroup->OnItemNodeInitialized( AsShared(), ParentCategory.Pin().ToSharedRef(), IsParentEnabled )
220 Если (Customization.DetailGroup->ShouldStartExpanded())
222   Записывает в bIsExpanded значение true
224 Иначе
227   Объявляет — FName GroupName = Customization.DetailGroup->GetGroupName();
228   Если (GroupName != NAME_None)
230     Объявляет — const bool bSaveState = false;
231     Вызывает SetExpansionState(ParentCategory.Pin()->GetSavedExpansionState(*this), bSaveState)
```

<a id="sym-1078054"></a>

## FDetailItemNode::HasMultiColumnWidget

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 236 · function

```
bool FDetailItemNode::HasMultiColumnWidget() const
```

AST · строки 236–242

```
238 Возвращает ( Customization.HasCustomWidget() && Customization.WidgetDecl->HasColumns() ) || ( Customization.HasCustomBuilder() && Customization.CustomBuilderRow->HasColumns() ) || ( Customization.HasGroup() && Customization.DetailGroup->HasColumns() ) || ( Customization.HasPropertyNode() && Customization.PropertyRow->HasColumns())
```

<a id="sym-1078055"></a>

## FDetailItemNode::ToggleExpansion

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 244 · function

```
void FDetailItemNode::ToggleExpansion()
```

AST · строки 244–248

```
246 Объявляет — const bool bSaveState = true;
247 Вызывает SetExpansionState( !bIsExpanded, bSaveState )
```

<a id="sym-1078056"></a>

## FDetailItemNode::SetExpansionState

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 250 · function

```
void FDetailItemNode::SetExpansionState(bool bWantsExpanded,bool bSaveState)
```

AST · строки 250–258

```
252 Записывает в bIsExpanded значение bWantsExpanded
255 Вызывает ParentCategory.Pin()->RequestItemExpanded(AsShared(), bIsExpanded)
257 Вызывает OnItemExpansionChanged(bIsExpanded, bSaveState)
```

<a id="sym-1078057"></a>

## FDetailItemNode::SetExpansionState

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 260 · function

```
void FDetailItemNode::SetExpansionState(bool bWantsExpanded)
```

AST · строки 260–264

```
262 Объявляет — const bool bSaveState = true;
263 Вызывает SetExpansionState(bWantsExpanded, bSaveState)
```

<a id="sym-1078058"></a>

## FDetailItemNode::GenerateWidgetForTableView

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 266 · function

```
TSharedRef<ITableRow> FDetailItemNode::GenerateWidgetForTableView(const TSharedRef<STableViewBase> & OwnerTable,bool bAllowFavoriteSystem)
```

AST · строки 266–304

```
268 Объявляет — FTagMetaData TagMeta(TEXT("DetailRowItem"));
269 Если (ParentCategory.IsValid())
271   Если (Customization.IsValidCustomization() && Customization.GetPropertyNode().IsValid())
273     Записывает в TagMeta.Tag значение *FString::Printf(TEXT("DetailRowItem.%s"), *Customization.GetPropertyNode()->GetDisplayName().ToString())
275   Иначе
275     Если (Customization.HasCustomWidget() )
277       Записывает в TagMeta.Tag значение Customization.GetWidgetRow().RowTagName
281 Если ( Customization.HasPropertyNode() && Customization.GetPropertyNode()->AsCategoryNode() )
283   Возвращает SNew(SDetailCategoryTableRow, AsShared(), OwnerTable) .DisplayName(Customization.GetPropertyNode()->GetDisplayName()) .AddMetaData<FTagMetaData>(TagMeta) .InnerCategory(true)
289 Иначе
289   Если (Customization.HasGroup() && Customization.DetailGroup->GetDisplayMode() == EDetailGroupDisplayMode::Category)
291     Возвращает SNew(SDetailCategoryTableRow, AsShared(), OwnerTable) .DisplayName(Customization.DetailGroup->GetGroupDisplayName()) .AddMetaData<FTagMetaData>(TagMeta) .InnerCategory(true)
297   Иначе
299     Возвращает SNew(SDetailSingleItemRow, &Customization, HasMultiColumnWidget(), AsShared(), OwnerTable ) .AddMetaData<FTagMetaData>(TagMeta) .AllowFavoriteSystem(bAllowFavoriteSystem)
```

<a id="sym-1078059"></a>

## FDetailItemNode::GenerateStandaloneWidget

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 306 · function

```
bool FDetailItemNode::GenerateStandaloneWidget(FDetailWidgetRow & OutRow) const
```

AST · строки 306–408

```
308 Объявляет — bool bResult = false;
310 Если (Customization.HasPropertyNode() && Customization.GetPropertyNode()->AsCategoryNode())
312   Объявляет — const bool bIsInnerCategory = true;
314   Операция — OutRow.NameContent() [ SNew(STextBlock) .Text(Customization.GetPropertyNode()->GetDisplayName()) .Font(FAppStyle::GetFontStyle(bIsInnerCategory ? "PropertyWindow.NormalFont" : "DetailsView.CategoryFontStyle")) .ShadowOffset(bIsInnerCategory ? FVector2D::ZeroVector : FVector2D(1.0f, 1.0f)) ]
322   Записывает в bResult значение true
324 Иначе
324   Если (Customization.IsValidCustomization())
326     Объявляет — FDetailWidgetRow Row = Customization.GetWidgetRow();
329     Если (HasMultiColumnWidget())
331       Объявляет — TSharedPtr<SWidget> NameWidget = Row.NameWidget.Widget;
332       Объявляет — TSharedPtr<SWidget> ValueWidget = SNew(SConstrainedBox) .MinWidth(Row.ValueWidget.MinWidth) .MaxWidth(Row.ValueWidget.MaxWidth) [ Row.ValueWidget.Widget ];
340       Если (Row.IsEnabledAttr.IsSet() || Row.IsValueEnabledAttr.IsSet() || Row.EditConditionValue.IsSet())
343         Объявляет — TAttribute<bool> PropertyEnabledAttribute = IsPropertyEditingEnabled();
344         Объявляет — TAttribute<bool> RowIsEnabledAttribute = Row.IsEnabledAttr;
345         Объявляет — TAttribute<bool> RowEditConditionAttribute = Row.EditConditionValue;
347         Объявляет — TAttribute<bool> IsEnabledAttribute = TAttribute<bool>::CreateLambda( [PropertyEnabledAttribute, RowIsEnabledAttribute, RowEditConditionAttribute]() { return PropertyEnabledAttribute.Get() && RowIsEnabledAttribute.Get(true) && RowEditConditionAttribute.Get(true); });
355         Вызывает NameWidget->SetEnabled(IsEnabledAttribute)
357         Если (Row.IsValueEnabledAttr.IsSet())
359           Объявляет — TAttribute<bool> RowIsValueEnabledAttribute = Row.IsValueEnabledAttr;
360           Объявляет — TAttribute<bool> IsValueWidgetEnabledAttribute = TAttribute<bool>::CreateLambda( [IsEnabledAttribute, RowIsValueEnabledAttribute]() { return IsEnabledAttribute.Get() && RowIsValueEnabledAttribute.Get(true); });
366           Вызывает ValueWidget->SetEnabled(IsValueWidgetEnabledAttribute)
368         Иначе
370           Вызывает ValueWidget->SetEnabled(IsEnabledAttribute)
374       Операция — OutRow.NameContent() [ NameWidget.ToSharedRef() ]
379       Операция — OutRow.ValueContent() [ ValueWidget.ToSharedRef() ]
384     Иначе
386       Операция — OutRow.WholeRowContent() [ Row.WholeRowWidget.Widget ]
392     Записывает в OutRow.CustomResetToDefault значение Row.CustomResetToDefault
393     Записывает в OutRow.IsEnabledAttr значение Row.IsEnabledAttr
394     Записывает в OutRow.VisibilityAttr значение Row.VisibilityAttr
395     Записывает в OutRow.EditConditionValue значение Row.EditConditionValue
396     Записывает в OutRow.OnEditConditionValueChanged значение Row.OnEditConditionValueChanged
398     Записывает в OutRow.CopyMenuAction значение Row.CopyMenuAction
399     Записывает в OutRow.PasteMenuAction значение Row.PasteMenuAction
400     Записывает в OutRow.CustomMenuItems значение Row.CustomMenuItems
402     Записывает в OutRow.FilterTextString значение Row.FilterTextString
404     Записывает в bResult значение true
407 Возвращает bResult
```

<a id="sym-1078060"></a>

## FDetailItemNode::GenerateStandaloneWidget::__anonb160ed590102

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 349 · function

```
FDetailItemNode::GenerateStandaloneWidget::__anonb160ed590102()
```

Лямбда AST · строки 349–351

```
348 Захват лямбды — [PropertyEnabledAttribute, RowIsEnabledAttribute, RowEditConditionAttribute]
350 Возвращает PropertyEnabledAttribute.Get() && RowIsEnabledAttribute.Get(true) && RowEditConditionAttribute.Get(true)
```

<a id="sym-1078061"></a>

## FDetailItemNode::GenerateStandaloneWidget::__anonb160ed590202

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 362 · function

```
FDetailItemNode::GenerateStandaloneWidget::__anonb160ed590202()
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — [IsEnabledAttribute, RowIsValueEnabledAttribute]
363 Возвращает IsEnabledAttribute.Get() && RowIsValueEnabledAttribute.Get(true)
```

<a id="sym-1078062"></a>

## FDetailItemNode::GetChildren

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 410 · function

```
void FDetailItemNode::GetChildren(FDetailNodeList & OutChildren,const bool & bInIgnoreVisibility)
```

AST · строки 410–436

```
412 Вызывает OutChildren.Reserve(Children.Num())
414 Перебор — for (const TSharedRef<FDetailTreeNode>& Child : Children)
416   Объявляет — ENodeVisibility ChildVisibility = Child->GetVisibility();
422   Если ( ChildVisibility == ENodeVisibility::Visible || bInIgnoreVisibility || ( !bShouldBeVisibleDueToChildFiltering && bShouldBeVisibleDueToFiltering && ChildVisibility != ENodeVisibility::ForcedHidden ) )
426     Если ( Child->ShouldShowOnlyChildren() )
428       Вызывает Child->GetChildren( OutChildren, bInIgnoreVisibility )
430     Иначе
432       Вызывает OutChildren.Add( Child )
```

<a id="sym-1078063"></a>

## FDetailItemNode::GenerateChildren

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 438 · function

```
void FDetailItemNode::GenerateChildren(bool bUpdateFilteredNodes)
```

AST · строки 438–507

```
440 Объявляет — FDetailNodeList OldChildren = Children;
441 Вызывает Children.Empty()
443 Объявляет — TSharedPtr<FDetailCategoryImpl> ParentCategoryPinned = ParentCategory.Pin();
444 Если (!ParentCategoryPinned.IsValid())
446   Завершает вызов без значения
449 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = ParentCategoryPinned->GetParentLayoutImpl();
450 Если (!ParentLayout.IsValid())
452   Завершает вызов без значения
456 Перебор — for (TSharedRef<FDetailTreeNode> OldChild : OldChildren)
458   Объявляет — TSharedPtr<FComplexPropertyNode> OldChildExternalRootPropertyNode = OldChild->GetExternalRootPropertyNode();
459   Если (OldChildExternalRootPropertyNode.IsValid())
461     Вызывает ParentLayout->RemoveExternalRootPropertyNode(OldChildExternalRootPropertyNode.ToSharedRef())
465 Если ( Customization.HasPropertyNode() )
467   Вызывает Customization.PropertyRow->OnGenerateChildren( Children )
469 Иначе
469   Если ( Customization.HasCustomBuilder() )
471     Вызывает Customization.CustomBuilderRow->OnGenerateChildren( Children )
474     Вызывает ParentCategory.Pin()->RefreshTree( bUpdateFilteredNodes )
476   Иначе
476     Если ( Customization.HasGroup() )
478       Вызывает Customization.DetailGroup->OnGenerateChildren( Children )
483 Цикл — for (int32 Index = Children.Num() - 1; Index >= 0; --Index)
485   Объявляет — const TSharedRef<FDetailTreeNode>& Child = Children[Index];
487   Вызывает Child->SetParentNode(AsShared())
488   Если (Child->GetNodeType() == EDetailNodeType::Object || Child->GetNodeType() == EDetailNodeType::Item)
490     Если (!FPropertyEditorPermissionList::Get().DoesDetailTreeNodePassFilter(Child->GetParentBaseStructure(), Child))
492       Вызывает Children.RemoveAt(Index)
495   Иначе
495     Если (Child->GetNodeType() == EDetailNodeType::Category)
498       Вызывает Child->FilterNode(FDetailFilter())
499       Объявляет — FDetailNodeList Subchildren;
500       Вызывает Child->GetChildren(Subchildren)
501       Если (Subchildren.Num() == 0)
503         Вызывает Children.RemoveAt(Index)
```

<a id="sym-1078064"></a>

## FDetailItemNode::OnItemExpansionChanged

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 510 · function

```
void FDetailItemNode::OnItemExpansionChanged(bool bInIsExpanded,bool bShouldSaveState)
```

AST · строки 510–526

```
512 Записывает в bIsExpanded значение bInIsExpanded
513 Если ( Customization.HasPropertyNode() )
515   Вызывает Customization.GetPropertyNode()->SetNodeFlags( EPropertyNodeFlags::Expanded, bInIsExpanded )
518 Если (ParentCategory.IsValid() && bShouldSaveState && ( (Customization.HasCustomBuilder() && Customization.CustomBuilderRow->GetCustomBuilderName() != NAME_None) || (Customization.HasGroup() && Customization.DetailGroup->GetGroupName() != NAME_None) || (Customization.HasExternalPropertyRow()) || (Customization.HasPropertyNode() && CastField<FStructProperty>(Customization.GetPropertyNode()->GetProperty()))))
524   Вызывает ParentCategory.Pin()->SaveExpansionState(*this)
```

<a id="sym-1078065"></a>

## FDetailItemNode::ShouldBeExpanded

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 528 · function

```
bool FDetailItemNode::ShouldBeExpanded() const
```

AST · строки 528–538

```
530 Объявляет — bool bShouldBeExpanded = bIsExpanded || bShouldBeVisibleDueToChildFiltering;
531 Если ( Customization.HasPropertyNode() )
533   Объявляет — FPropertyNode* PropertyNode = Customization.GetPropertyNode().Get();
534   Записывает в bShouldBeExpanded значение PropertyNode->HasNodeFlags( EPropertyNodeFlags::Expanded ) != 0
535   Обновляет bShouldBeExpanded операцией |= с PropertyNode->HasNodeFlags( EPropertyNodeFlags::IsSeenDueToChildFiltering ) != 0
537 Возвращает bShouldBeExpanded
```

<a id="sym-1078066"></a>

## FDetailItemNode::GetVisibility

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 540 · function

```
ENodeVisibility FDetailItemNode::GetVisibility() const
```

AST · строки 540–566

```
542 Объявляет — ENodeVisibility Visibility = CachedItemVisibility == EVisibility::Collapsed ? ENodeVisibility::ForcedHidden : ENodeVisibility::Visible;
543 Если (Customization.IsHidden() || bForceHidden)
545   Записывает в Visibility значение ENodeVisibility::ForcedHidden
547 Иначе
549   Записывает в Visibility значение (bShouldBeVisibleDueToFiltering || bShouldBeVisibleDueToChildFiltering) ? Visibility : ENodeVisibility::HiddenDueToFiltering
552 Если (Visibility == ENodeVisibility::Visible && GetNodeType() == EDetailNodeType::Category)
554   Записывает в Visibility значение ENodeVisibility::ForcedHidden
555   Перебор — for (const TSharedRef<FDetailTreeNode>& Child : Children)
557     Если (Child->GetVisibility() != ENodeVisibility::ForcedHidden)
559       Записывает в Visibility значение ENodeVisibility::Visible
560       Выходит из ближайшего цикла или switch — break;
565 Возвращает Visibility
```

<a id="sym-1078067"></a>

## PassesAllFilters

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 568 · function

```
bool PassesAllFilters(FDetailItemNode * ItemNode,const FDetailLayoutCustomization & InCustomization,const FDetailFilter & InFilter,const FString & InCategoryName)
```

AST · строки 568–797

```
570 Операция — struct Local { static bool StringPassesFilter(const FDetailFilter& InDetailFilter, const FString& InString) { // Make sure the passed string matches all filter strings if( InString.Len() > 0 ) { for (int32 TestNameIndex = 0; TestNameIndex < InDetailFilter.FilterStrings.Num(); ++TestNameIndex) { const FString& TestName = InDetailFilter.FilterStrings[TestNameIndex]; if ( !InString.Contains(TestName) ) { return false; } } return true; } return false; } static bool ItemIsKeyable( FDetailItemNode *InItemNode, UClass *ObjectClass, TSharedPtr<FPropertyNode> PropertyNode) { TSharedPtr<IDetailsViewPrivate> DetailsView = InItemNode->GetDetailsViewSharedPtr(); TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = DetailsView->GetKeyframeHandler(); if (KeyframeHandler.IsValid()) { TSharedPtr<IPropertyHandle> PropertyHandle = PropertyEditorHelpers::GetPropertyHandle(PropertyNode.ToSharedRef(), nullptr, nullptr); return KeyframeHandler->IsPropertyKeyingEnabled() && KeyframeHandler->IsPropertyKeyable(ObjectClass, *PropertyHandle); } return false; } static bool ItemIsAnimated(FDetailItemNode *InItemNode, TSharedPtr<FPropertyNode> PropertyNode) { TSharedPtr<IDetailsViewPrivate> DetailsView = InItemNode->GetDetailsViewSharedPtr(); TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = DetailsView->GetKeyframeHandler(); if (KeyframeHandler.IsValid()) { TSharedPtr<IPropertyHandle> PropertyHandle = PropertyEditorHelpers::GetPropertyHandle(PropertyNode.ToSharedRef(), nullptr, nullptr); FObjectPropertyNode *ParentPropertyNode = PropertyNode->FindObjectItemParent(); // Get an iterator for the enclosing objects. for (int32 ObjIndex = 0; ObjIndex < ParentPropertyNode->GetNumObjects(); ++ObjIndex) { UObject* ParentObject = ParentPropertyNode->GetUObject(ObjIndex); if (KeyframeHandler->IsPropertyAnimated(*PropertyHandle, ParentObject)) { return true; } } } return false; } static FString GetPropertyNodeValueFilterString(const FDetailLayoutCustomization& InCustomization, TSharedPtr<FPropertyNode> PropertyNode) { if (PropertyNode.IsValid()) { // Is it a container (array, map, set?) - if so, ignore it, we don't care about these, only their inner nodes.
				if (CastField<FArrayProperty>(PropertyNode->GetProperty()) || CastField<FMapProperty>(PropertyNode->GetProperty()) || CastField<FSetProperty>(PropertyNode->GetProperty()) || CastField<FOptionalProperty>(PropertyNode->GetProperty()))
				{
					return FString();
				}

				// Is it a struct?  If so, some structs are useful, like FGameplayTag, or FGameplayTags, but if it's a user struct for the game // like FMyGameplayStruct, with a bunch of other sub nodes, that will individually be matched and filtered, there's no reason
				// to filter on the struct as a whole, so essentially what we're doing here is only checking structs that are leaf nodes. if (CastField<FStructProperty>(PropertyNode->GetProperty())) { if (PropertyNode->GetNumChildNodes() > 0) { return FString(); } } // TODO Will have to do something special for EditInlineNew UObjects, rather than just a simple object path. if (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(PropertyNode->GetProperty())) { uint8* ValueAddress = nullptr; FPropertyAccess::Result Result = PropertyNode->GetSingleReadAddress(ValueAddress); if (ValueAddress != nullptr) { if (UObject* ObjectValue = ObjectProperty->GetObjectPropertyValue(ValueAddress)) { return ObjectValue->GetName(); } } } else { // PPF_SimpleObjectText, seems to get the most reasonable string for searching. FString OutString; PropertyNode->GetPropertyValueString(OutString, true, PPF_SimpleObjectText); return OutString; } } return FString(); } static FString GetPropertyNodeKeyFilterString(const FDetailLayoutCustomization& InCustomization, TSharedPtr<FPropertyNode> PropertyNode) { if (PropertyNode.IsValid()) { // Is it a container (array, map, set?) - if so, ignore it, we don't care about these, only their inner nodes. if (CastField<FArrayProperty>(PropertyNode->GetProperty()) || CastField<FMapProperty>(PropertyNode->GetProperty()) || CastField<FSetProperty>(PropertyNode->GetProperty()) || CastField<FOptionalProperty>(PropertyNode->GetProperty())) { return FString(); } // Need to know if parent is a Map though... const FProperty* Property = PropertyNode->GetProperty(); FPropertyNode* Parent = PropertyNode->GetParentNode(); if (Parent && Property) { const FMapProperty* OuterMapProp = Property->GetOwner<FMapProperty>(); if (OuterMapProp) { const FProperty* KeyProperty = OuterMapProp->GetKeyProperty(); uint8* MapValueAddress = nullptr; FPropertyAccess::Result Result = Parent->GetSingleReadAddress(MapValueAddress); if (Result != FPropertyAccess::Success) { return FString(); } FScriptMapHelper MapHelper(OuterMapProp, MapValueAddress); FScriptMapHelper::FIterator Iterator = MapHelper.CreateIterator(PropertyNode->GetArrayIndex()); const uint8* PairPtr = MapHelper.GetKeyPtr(Iterator); FString OutString; KeyProperty->ExportText_Direct(OutString, PairPtr, PairPtr, nullptr, PPF_SimpleObjectText); return OutString; } } } return FString(); } }
715 Объявляет — auto IsCustomResetToDefaultVisible = [ItemNode, &InCustomization]() { TOptional<FResetToDefaultOverride> CustomResetToDefault = InCustomization.GetCustomResetToDefault(); return CustomResetToDefault.IsSet() && CustomResetToDefault.GetValue().IsResetToDefaultVisible(ItemNode->CreatePropertyHandle()); };
721 Объявляет — bool bPassesAllFilters = true;
723 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = InCustomization.GetPropertyNode();
725 Если ( InFilter.FilterStrings.Num() > 0 || InFilter.bShowOnlyModified == true || InFilter.bShowOnlyAllowed == true || InFilter.bShowOnlyKeyable == true || InFilter.bShowOnlyAnimated == true)
731   Объявляет — const bool bSearchFilterIsEmpty = InFilter.FilterStrings.Num() == 0;
733   Объявляет — const bool bPassesCategoryFilter = !bSearchFilterIsEmpty && InFilter.bShowAllChildrenIfCategoryMatches ? Local::StringPassesFilter(InFilter, InCategoryName) : false;
734   Объявляет — const bool bPassesValueFilter = !bSearchFilterIsEmpty && Local::StringPassesFilter(InFilter, Local::GetPropertyNodeValueFilterString(InCustomization, PropertyNodePin));
736   Объявляет — const FString KeyValue = Local::GetPropertyNodeKeyFilterString(InCustomization, PropertyNodePin);
737   Объявляет — const bool bPassesKeyFilter = !bSearchFilterIsEmpty && Local::StringPassesFilter(InFilter, KeyValue);
739   Записывает в bPassesAllFilters значение false
740   Если ( PropertyNodePin.IsValid() && !PropertyNodePin->AsCategoryNode())
742     Объявляет — const bool bIsNotBeingFiltered = PropertyNodePin->HasNodeFlags(EPropertyNodeFlags::IsBeingFiltered) == 0;
743     Объявляет — const bool bIsSeenDueToFiltering = PropertyNodePin->HasNodeFlags(EPropertyNodeFlags::IsSeenDueToFiltering) != 0;
744     Объявляет — const bool bIsParentSeenDueToFiltering = PropertyNodePin->HasNodeFlags(EPropertyNodeFlags::IsParentSeenDueToFiltering) != 0;
746     Объявляет — const bool bPassesTextFilter = bPassesCategoryFilter || bPassesValueFilter || bPassesKeyFilter || Local::StringPassesFilter(InFilter, InCustomization.GetFilterTextString().ToString());
747     Объявляет — const bool bPassesSearchFilter = bPassesTextFilter || bSearchFilterIsEmpty || ( bIsNotBeingFiltered || bIsSeenDueToFiltering || bIsParentSeenDueToFiltering );
749     Объявляет — bool bPassesModifiedFilter = true;
750     Если (bPassesSearchFilter && InFilter.bShowOnlyModified)
752       Записывает в bPassesModifiedFilter значение PropertyNodePin->GetDiffersFromDefault() || IsCustomResetToDefaultVisible()
755     Объявляет — const bool bPassesAllowListFilter = InFilter.bShowOnlyAllowed ? InFilter.PropertyAllowList.Contains(*FPropertyNode::CreatePropertyPath(PropertyNodePin.ToSharedRef())) : true;
757     Объявляет — bool bPassesKeyableFilter = true;
758     Если (InFilter.bShowOnlyKeyable)
760       Объявляет — FObjectPropertyNode* ParentPropertyNode = PropertyNodePin->FindObjectItemParent();
761       Если (ParentPropertyNode != nullptr)
763         Объявляет — UClass* ObjectClass = ParentPropertyNode->GetObjectBaseClass();
764         Записывает в bPassesKeyableFilter значение Local::ItemIsKeyable(ItemNode, ObjectClass, PropertyNodePin)
766       Иначе
768         Записывает в bPassesKeyableFilter значение false
771     Объявляет — const bool bPassesAnimatedFilter = (InFilter.bShowOnlyAnimated == false || Local::ItemIsAnimated(ItemNode, PropertyNodePin));
774     Записывает в bPassesAllFilters значение bPassesSearchFilter && bPassesModifiedFilter && bPassesAllowListFilter && bPassesKeyableFilter && bPassesAnimatedFilter
776   Иначе
776     Если (InCustomization.HasCustomWidget())
778       Объявляет — const bool bPassesTextFilter = bPassesCategoryFilter || bPassesValueFilter || Local::StringPassesFilter(InFilter, InCustomization.WidgetDecl->FilterTextString.ToString());
780       Объявляет — const bool bPassesModifiedFilter = (InFilter.bShowOnlyModified == false || InCustomization.WidgetDecl->EditConditionValue.Get(false) || IsCustomResetToDefaultVisible());
781       Объявляет — const bool bPassesKeyableFilter = (InFilter.bShowOnlyKeyable == false);
782       Объявляет — const bool bPassesAnimatedFilter = (InFilter.bShowOnlyAnimated == false);
783       Записывает в bPassesAllFilters значение bPassesTextFilter && bPassesModifiedFilter && bPassesKeyableFilter && bPassesAnimatedFilter
785     Иначе
785       Если (InCustomization.HasCustomBuilder())
787         Объявляет — const bool bPassesTextFilter = bPassesCategoryFilter || bPassesValueFilter || Local::StringPassesFilter(InFilter, InCustomization.CustomBuilderRow->GetWidgetRow()->FilterTextString.ToString());
789         Объявляет — const bool bPassesModifiedFilter = (InFilter.bShowOnlyModified == false || IsCustomResetToDefaultVisible());
790         Объявляет — const bool bPassesKeyableFilter = (InFilter.bShowOnlyKeyable == false);
791         Объявляет — const bool bPassesAnimatedFilter = (InFilter.bShowOnlyAnimated == false);
792         Записывает в bPassesAllFilters значение bPassesTextFilter && bPassesModifiedFilter && bPassesKeyableFilter && bPassesAnimatedFilter
796 Возвращает bPassesAllFilters
```

<a id="sym-1078068"></a>

## PassesAllFilters::Local::StringPassesFilter

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 572 · function

```
bool PassesAllFilters::Local::StringPassesFilter(const FDetailFilter & InDetailFilter,const FString & InString)
```

AST · строки 572–588

```
575 Если ( InString.Len() > 0 )
577   Цикл — for (int32 TestNameIndex = 0; TestNameIndex < InDetailFilter.FilterStrings.Num(); ++TestNameIndex)
579     Объявляет — const FString& TestName = InDetailFilter.FilterStrings[TestNameIndex];
580     Если ( !InString.Contains(TestName) )
582       Возвращает false
585   Возвращает true
587 Возвращает false
```

<a id="sym-1078069"></a>

## PassesAllFilters::Local::ItemIsKeyable

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 589 · function

```
bool PassesAllFilters::Local::ItemIsKeyable(FDetailItemNode * InItemNode,UClass * ObjectClass,TSharedPtr<FPropertyNode> PropertyNode)
```

AST · строки 589–602

```
591 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = InItemNode->GetDetailsViewSharedPtr();
592 Объявляет — TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = DetailsView->GetKeyframeHandler();
593 Если (KeyframeHandler.IsValid())
595   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyEditorHelpers::GetPropertyHandle(PropertyNode.ToSharedRef(), nullptr, nullptr);
597   Возвращает KeyframeHandler->IsPropertyKeyingEnabled() && KeyframeHandler->IsPropertyKeyable(ObjectClass, *PropertyHandle)
601 Возвращает false
```

<a id="sym-1078070"></a>

## PassesAllFilters::Local::ItemIsAnimated

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 604 · function

```
bool PassesAllFilters::Local::ItemIsAnimated(FDetailItemNode * InItemNode,TSharedPtr<FPropertyNode> PropertyNode)
```

AST · строки 604–624

```
606 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = InItemNode->GetDetailsViewSharedPtr();
607 Объявляет — TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = DetailsView->GetKeyframeHandler();
608 Если (KeyframeHandler.IsValid())
610   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyEditorHelpers::GetPropertyHandle(PropertyNode.ToSharedRef(), nullptr, nullptr);
611   Объявляет — FObjectPropertyNode *ParentPropertyNode = PropertyNode->FindObjectItemParent();
613   Цикл — for (int32 ObjIndex = 0; ObjIndex < ParentPropertyNode->GetNumObjects(); ++ObjIndex)
615     Объявляет — UObject* ParentObject = ParentPropertyNode->GetUObject(ObjIndex);
617     Если (KeyframeHandler->IsPropertyAnimated(*PropertyHandle, ParentObject))
619       Возвращает true
623 Возвращает false
```

<a id="sym-1078071"></a>

## PassesAllFilters::Local::GetPropertyNodeValueFilterString

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 626 · function

```
FString PassesAllFilters::Local::GetPropertyNodeValueFilterString(const FDetailLayoutCustomization & InCustomization,TSharedPtr<FPropertyNode> PropertyNode)
```

AST · строки 626–671

```
628 Если (PropertyNode.IsValid())
631   Если (CastField<FArrayProperty>(PropertyNode->GetProperty()) || CastField<FMapProperty>(PropertyNode->GetProperty()) || CastField<FSetProperty>(PropertyNode->GetProperty()) || CastField<FOptionalProperty>(PropertyNode->GetProperty()))
633     Возвращает FString()
639   Если (CastField<FStructProperty>(PropertyNode->GetProperty()))
641     Если (PropertyNode->GetNumChildNodes() > 0)
643       Возвращает FString()
648   Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(PropertyNode->GetProperty()))
650     Объявляет — uint8* ValueAddress = nullptr;
651     Объявляет — FPropertyAccess::Result Result = PropertyNode->GetSingleReadAddress(ValueAddress);
652     Если (ValueAddress != nullptr)
654       Если (UObject* ObjectValue = ObjectProperty->GetObjectPropertyValue(ValueAddress))
656         Возвращает ObjectValue->GetName()
660   Иначе
663     Объявляет — FString OutString;
664     Вызывает PropertyNode->GetPropertyValueString(OutString, true, PPF_SimpleObjectText)
666     Возвращает OutString
670 Возвращает FString()
```

<a id="sym-1078072"></a>

## PassesAllFilters::Local::GetPropertyNodeKeyFilterString

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 673 · function

```
FString PassesAllFilters::Local::GetPropertyNodeKeyFilterString(const FDetailLayoutCustomization & InCustomization,TSharedPtr<FPropertyNode> PropertyNode)
```

AST · строки 673–711

```
675 Если (PropertyNode.IsValid())
678   Если (CastField<FArrayProperty>(PropertyNode->GetProperty()) || CastField<FMapProperty>(PropertyNode->GetProperty()) || CastField<FSetProperty>(PropertyNode->GetProperty()) || CastField<FOptionalProperty>(PropertyNode->GetProperty()))
680     Возвращает FString()
684   Объявляет — const FProperty* Property = PropertyNode->GetProperty();
685   Объявляет — FPropertyNode* Parent = PropertyNode->GetParentNode();
686   Если (Parent && Property)
688     Объявляет — const FMapProperty* OuterMapProp = Property->GetOwner<FMapProperty>();
689     Если (OuterMapProp)
691       Объявляет — const FProperty* KeyProperty = OuterMapProp->GetKeyProperty();
693       Объявляет — uint8* MapValueAddress = nullptr;
694       Объявляет — FPropertyAccess::Result Result = Parent->GetSingleReadAddress(MapValueAddress);
695       Если (Result != FPropertyAccess::Success)
697         Возвращает FString()
699       Объявляет — FScriptMapHelper MapHelper(OuterMapProp, MapValueAddress);
700       Объявляет — FScriptMapHelper::FIterator Iterator = MapHelper.CreateIterator(PropertyNode->GetArrayIndex());
701       Объявляет — const uint8* PairPtr = MapHelper.GetKeyPtr(Iterator);
703       Объявляет — FString OutString;
705       Вызывает KeyProperty->ExportText_Direct(OutString, PairPtr, PairPtr, nullptr, PPF_SimpleObjectText)
706       Возвращает OutString
710 Возвращает FString()
```

<a id="sym-1078073"></a>

## PassesAllFilters::__anonb160ed590302

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 716 · function

```
PassesAllFilters::__anonb160ed590302()
```

Лямбда AST · строки 716–719

```
715 Захват лямбды — [ItemNode, &InCustomization]
717 Объявляет — TOptional<FResetToDefaultOverride> CustomResetToDefault = InCustomization.GetCustomResetToDefault();
718 Возвращает CustomResetToDefault.IsSet() && CustomResetToDefault.GetValue().IsResetToDefaultVisible(ItemNode->CreatePropertyHandle())
```

<a id="sym-1078074"></a>

## FDetailItemNode::Tick

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 799 · function

```
void FDetailItemNode::Tick(float DeltaTime)
```

AST · строки 799–810

```
801 Если ( ensure( bTickable ) )
803   Если ( Customization.HasCustomBuilder() && Customization.CustomBuilderRow->RequiresTick() )
805     Вызывает Customization.CustomBuilderRow->Tick( DeltaTime )
808   Вызывает RefreshCachedVisibility(true)
```

<a id="sym-1078075"></a>

## FDetailItemNode::ComputeItemVisibility

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 812 · function

```
EVisibility FDetailItemNode::ComputeItemVisibility() const
```

AST · строки 812–873

```
814 Объявляет — EVisibility NewVisibility = EVisibility::Visible;
815 Если (Customization.HasPropertyNode())
817   Записывает в NewVisibility значение Customization.PropertyRow->GetPropertyVisibility()
819   Если (NewVisibility != EVisibility::Collapsed)
821     Объявляет — TSharedPtr<FDetailCategoryImpl> ParentCategoryPtr = GetParentCategory();
822     Если (ParentCategoryPtr.IsValid())
824       Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = ParentCategoryPtr->GetParentLayoutImpl();
825       Если (ParentLayout.IsValid())
827         Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = ParentLayout->GetPropertyHandle(Customization.GetPropertyNode());
828         Если (!ParentLayout->IsPropertyVisible(PropertyHandle.ToSharedRef()))
830           Записывает в NewVisibility значение EVisibility::Collapsed
836 Иначе
836   Если (Customization.HasCustomWidget())
838     Записывает в NewVisibility значение Customization.WidgetDecl->VisibilityAttr.Get()
840   Иначе
840     Если (Customization.HasGroup())
842       Записывает в NewVisibility значение Customization.DetailGroup->GetGroupVisibility()
844     Иначе
844       Если (Customization.HasCustomBuilder() && Children.Num() > 0)
846         Записывает в NewVisibility значение EVisibility::Collapsed
848         Перебор — for (TSharedRef<FDetailTreeNode> Child : Children)
850           Если (Child->GetVisibility() == ENodeVisibility::Visible)
852             Записывает в NewVisibility значение EVisibility::Visible
853             Выходит из ближайшего цикла или switch — break;
858 Объявляет — TSharedPtr<const IDetailsViewPrivate> DetailsView = GetDetailsViewSharedPtr();
859 Если (DetailsView != nullptr)
863   Если (NewVisibility != EVisibility::Collapsed && !Customization.HasPropertyNode())
865     Если (!DetailsView->IsCustomRowVisible(Customization.GetName(), GetParentCategory()->GetCategoryName()))
867       Записывает в NewVisibility значение EVisibility::Collapsed
872 Возвращает NewVisibility
```

<a id="sym-1078076"></a>

## FDetailItemNode::RefreshVisibility

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 875 · function

```
void FDetailItemNode::RefreshVisibility()
```

Передаёт управление RefreshCachedVisibility без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 875–878

```
877 Вызывает RefreshCachedVisibility()
```

<a id="sym-1078077"></a>

## FDetailItemNode::RefreshCachedVisibility

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 880 · function

```
void FDetailItemNode::RefreshCachedVisibility(bool bCallChangeDelegate)
```

AST · строки 880–895

```
883 Объявляет — EVisibility NewVisibility = ComputeItemVisibility();
885 Если ( CachedItemVisibility != NewVisibility )
888   Записывает в CachedItemVisibility значение NewVisibility
889   Если (bCallChangeDelegate)
891     Объявляет — const bool bRefilterCategory = true;
892     Вызывает ParentCategory.Pin()->RefreshTree( bRefilterCategory )
```

<a id="sym-1078078"></a>

## FDetailItemNode::ShouldShowOnlyChildren

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 897 · function

```
bool FDetailItemNode::ShouldShowOnlyChildren() const
```

AST · строки 897–902

```
900 Возвращает ( Customization.HasCustomBuilder() && Customization.CustomBuilderRow->ShowOnlyChildren() ) || (Customization.HasPropertyNode() && Customization.PropertyRow->ShowOnlyChildren() )
```

<a id="sym-1078079"></a>

## FDetailItemNode::GetPropertyPath

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 904 · function

```
FPropertyPath FDetailItemNode::GetPropertyPath() const
```

AST · строки 904–938

```
906 Объявляет — FPropertyPath Ret;
907 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Customization.GetPropertyNode();
908 Если ( PropertyNode.IsValid() )
910   Записывает в Ret значение *FPropertyNode::CreatePropertyPath( PropertyNode.ToSharedRef() )
914 Если (Customization.WidgetDecl)
916   Перебор — for (const TSharedPtr<IPropertyHandle> &ItemPropHandle : Customization.WidgetDecl->PropertyHandles)
918     Если (ItemPropHandle)
920       Если (ItemPropHandle->GetIndexInArray() != INDEX_NONE)
922         Вызывает Ret.AddProperty(FPropertyInfo(ItemPropHandle->GetParentHandle()->GetProperty(), INDEX_NONE))
923         Вызывает Ret.AddProperty(FPropertyInfo(ItemPropHandle->GetProperty(), ItemPropHandle->GetIndexInArray()))
925       Иначе
927         Вызывает Ret.AddProperty(FPropertyInfo(ItemPropHandle->GetProperty(), INDEX_NONE))
933 Если (const TSharedPtr<IPropertyHandle> PropertyHandle = CreatePropertyHandle())
935   Возвращает *PropertyHandle->CreateFPropertyPath()
937 Возвращает Ret
```

<a id="sym-1078080"></a>

## FDetailItemNode::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 940 · function

```
TAttribute<bool> FDetailItemNode::IsPropertyEditingEnabled() const
```

Возвращает результат MakeAttributeSP с аргументами this, &FDetailItemNode::IsPropertyEditingEnabledImpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 940–943

```
942 Возвращает MakeAttributeSP(this, &FDetailItemNode::IsPropertyEditingEnabledImpl)
```

<a id="sym-1078081"></a>

## FDetailItemNode::IsPropertyEditingEnabledImpl

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 945 · function

```
bool FDetailItemNode::IsPropertyEditingEnabledImpl() const
```

AST · строки 945–967

```
947 Объявляет — bool bIsEnabled = IsParentEnabled.Get(true);
949 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = GetDetailsViewSharedPtr();
950 Если (DetailsView)
952   Если (Customization.HasPropertyNode())
954     Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Customization.GetPropertyNode();
955     Если (PropertyNode->GetProperty() != nullptr)
957       Обновляет bIsEnabled операцией &= с !DetailsView->IsPropertyReadOnly(FPropertyAndParent(PropertyNode.ToSharedRef()))
960   Иначе
960     Если (Customization.HasCustomWidget())
962       Обновляет bIsEnabled операцией &= с !DetailsView->IsCustomRowReadOnly(Customization.GetName(), GetParentCategory()->GetCategoryName())
966 Возвращает bIsEnabled
```

<a id="sym-1078082"></a>

## FDetailItemNode::GetPropertyNode

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 969 · function

```
TSharedPtr<FPropertyNode> FDetailItemNode::GetPropertyNode() const
```

Возвращает результат Customization.GetPropertyNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–972

```
971 Возвращает Customization.GetPropertyNode()
```

<a id="sym-1078083"></a>

## FDetailItemNode::GetAllPropertyNodes

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 974 · function

```
void FDetailItemNode::GetAllPropertyNodes(TArray<TSharedRef<FPropertyNode>> & OutNodes) const
```

AST · строки 974–995

```
976 Объявляет — TSet<TSharedRef<FPropertyNode>> SeenNodes;
977 Если (const TSharedPtr<FPropertyNode> Node = GetPropertyNode())
979   Вызывает SeenNodes.Add(Node.ToSharedRef())
980   Вызывает OutNodes.Add(Node.ToSharedRef())
983 Перебор — for (const TSharedPtr<IPropertyHandle>& CurPropertyHandle : Customization.GetPropertyHandles())
985   Объявляет — const TSharedPtr<FPropertyHandleBase>& Handle = StaticCastSharedPtr<FPropertyHandleBase>(CurPropertyHandle);
986   Если (const TSharedPtr<FPropertyNode> Node = Handle->GetPropertyNode())
988     Если (!SeenNodes.Contains(Node.ToSharedRef()))
990       Вызывает SeenNodes.Add(Node.ToSharedRef())
991       Вызывает OutNodes.Add(Node.ToSharedRef())
```

<a id="sym-1078084"></a>

## FDetailItemNode::GetRow

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 997 · function

```
TSharedPtr<IDetailPropertyRow> FDetailItemNode::GetRow() const
```

AST · строки 997–1004

```
999 Если (Customization.IsValidCustomization() && Customization.PropertyRow.IsValid())
1001   Возвращает Customization.PropertyRow
1003 Возвращает nullptr
```

<a id="sym-1078085"></a>

## FDetailItemNode::GetExternalRootPropertyNode

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 1006 · function

```
TSharedPtr<FComplexPropertyNode> FDetailItemNode::GetExternalRootPropertyNode() const
```

AST · строки 1006–1013

```
1008 Если (Customization.IsValidCustomization() && Customization.PropertyRow.IsValid())
1010   Возвращает Customization.PropertyRow->GetExternalRootNode()
1012 Возвращает nullptr
```

<a id="sym-1078086"></a>

## FDetailItemNode::FilterNode

Source/Editor/PropertyEditor/Private/DetailItemNode.cpp, строка 1015 · function

```
void FDetailItemNode::FilterNode(const FDetailFilter & InFilter)
```

AST · строки 1015–1139

```
1017 Записывает в bShouldBeVisibleDueToFiltering значение PassesAllFilters(this, Customization, InFilter, ParentCategory.Pin()->GetDisplayName().ToString())
1018 Если (!bShouldBeVisibleDueToFiltering && ParentGroup.IsValid() && !ParentGroup.Pin()->GetGroupName().IsNone())
1020   Записывает в bShouldBeVisibleDueToFiltering значение PassesAllFilters(this, Customization, InFilter, ParentGroup.Pin()->GetGroupName().ToString())
1024 Если (TSharedPtr<FPropertyNode> PropertyNodePin = Customization.GetPropertyNode())
1026   Если (LIKELY(!InFilter.bShowLooseProperties))
1028     Если (FProperty* Property = PropertyNodePin->GetProperty())
1030       Если (Property->GetBoolMetaData(NAME_IsLooseMetadata))
1032         Записывает в bForceHidden значение true
1037   Если (!bForceHidden && InFilter.ShouldForceHideProperty.IsBound())
1039     Если (Customization.PropertyRow.IsValid())
1041       Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = Customization.PropertyRow->GetPropertyHandle();
1042       Если (PropertyHandle.IsValid() && InFilter.ShouldForceHideProperty.Execute(PropertyHandle.ToSharedRef()))
1044         Записывает в bForceHidden значение true
1050   Если (!bForceHidden)
1052     Если (FProperty* Property = PropertyNodePin->GetProperty())
1054       Если (UPropertyVisibilityOverrideSubsystem* PropertyVisibilityOverrideSubsystem = UPropertyVisibilityOverrideSubsystem::Get())
1056         Если (Customization.PropertyRow.IsValid())
1058           Если (TSharedPtr<IPropertyHandle> PropertyHandle = Customization.PropertyRow->GetPropertyHandle())
1060             Записывает в bForceHidden значение PropertyVisibilityOverrideSubsystem->ShouldHidePropertyForDetailsPanel(*PropertyHandle)
1064         Если (Property->GetBoolMetaData(PropertyNames::PropertyVisibilityOverrideName))
1067           Если (!bForceHidden)
1069             Записывает в bForceHidden значение PropertyVisibilityOverrideSubsystem->ShouldHideProperty(Property)
1077 Записывает в bShouldBeVisibleDueToChildFiltering значение false
1080 Цикл — for( int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex )
1082   Объявляет — TSharedRef<FDetailTreeNode>& Child = Children[ChildIndex];
1087   Если ( bShouldBeVisibleDueToFiltering )
1089     Объявляет — FDetailFilter ChildFilter;
1090     Записывает в ChildFilter.bShowLooseProperties значение InFilter.bShowLooseProperties
1091     Записывает в ChildFilter.ShouldForceHideProperty значение InFilter.ShouldForceHideProperty
1092     Вызывает Child->FilterNode(ChildFilter)
1096     Если ( Child->GetVisibility() == ENodeVisibility::Visible )
1099       Вызывает ParentCategory.Pin()->RequestItemExpanded(Child, Child->ShouldBeExpanded())
1102   Иначе
1104     Вызывает Child->FilterNode(InFilter)
1106     Если ( Child->GetVisibility() == ENodeVisibility::Visible )
1108       Если ( !InFilter.IsEmptyFilter() )
1111         Записывает в bShouldBeVisibleDueToChildFiltering значение true
1115       Вызывает ParentCategory.Pin()->RequestItemExpanded(Child, Child->ShouldBeExpanded())
1121 Если (Customization.HasPropertyNode() && Customization.GetPropertyNode()->AsCategoryNode() && bShouldBeVisibleDueToFiltering)
1125   Объявляет — bool bAnyChildVisible = false;
1126   Перебор — for (const TSharedRef<FDetailTreeNode>& Child : Children)
1128     Если (Child->GetVisibility() == ENodeVisibility::Visible)
1130       Записывает в bAnyChildVisible значение true
1131       Выходит из ближайшего цикла или switch — break;
1134   Если (!bAnyChildVisible)
1136     Записывает в bShouldBeVisibleDueToFiltering значение false
```

<a id="sym-1078087"></a>

## FDetailItemNode::FDetailItemNode

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 21 · prototype

```
FDetailItemNode::FDetailItemNode(const FDetailLayoutCustomization & InCustomization,TSharedRef<FDetailCategoryImpl> InParentCategory,TAttribute<bool> InIsParentEnabled,TSharedPtr<IDetailGroup> InParentGroup=nullptr)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078044)

<a id="sym-1078088"></a>

## FDetailItemNode::~FDetailItemNode

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 22 · prototype

```
FDetailItemNode::~FDetailItemNode()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078046)

<a id="sym-1078089"></a>

## FDetailItemNode::GetNodeType

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 25 · prototype

```
EDetailNodeType FDetailItemNode::GetNodeType() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078047)

Комментарий исходника

```
IDetailTreeNode interface
```

<a id="sym-1078090"></a>

## FDetailItemNode::CreatePropertyHandle

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 26 · prototype

```
TSharedPtr<IPropertyHandle> FDetailItemNode::CreatePropertyHandle() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078048)

<a id="sym-1078091"></a>

## FDetailItemNode::GetFilterStrings

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 27 · prototype

```
void FDetailItemNode::GetFilterStrings(TArray<FString> & OutFilterStrings) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078049)

<a id="sym-1078092"></a>

## FDetailItemNode::GetInitiallyCollapsed

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 28 · prototype

```
bool FDetailItemNode::GetInitiallyCollapsed() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078050)

<a id="sym-1078093"></a>

## FDetailItemNode::RefreshVisibility

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 29 · prototype

```
void FDetailItemNode::RefreshVisibility()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078076)

<a id="sym-1078094"></a>

## FDetailItemNode::Initialize

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 34 · prototype

```
void FDetailItemNode::Initialize()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078045)

Комментарий исходника

```
Initializes this node
```

<a id="sym-1078095"></a>

## FDetailItemNode::ToggleExpansion

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 36 · prototype

```
void FDetailItemNode::ToggleExpansion()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078055)

<a id="sym-1078096"></a>

## FDetailItemNode::SetExpansionState

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 38 · prototype

```
void FDetailItemNode::SetExpansionState(bool bWantsExpanded,bool bSaveState)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078056)

<a id="sym-1078097"></a>

## FDetailItemNode::SetExpansionState

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 39 · prototype

```
void FDetailItemNode::SetExpansionState(bool bWantsExpanded)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078057)

<a id="sym-1078098"></a>

## FDetailItemNode::GenerateChildren

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 45 · prototype

```
void FDetailItemNode::GenerateChildren(bool bUpdateFilteredNodes)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078063)

Комментарий исходника

```
Generates children for this node

@param bUpdateFilteredNodes If true, details panel will re-filter to account for new nodes being added
```

<a id="sym-1078099"></a>

## FDetailItemNode::HasMultiColumnWidget

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 50 · prototype

```
bool FDetailItemNode::HasMultiColumnWidget() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078054)

Комментарий исходника

```
@return TRUE if this node has a widget with multiple columns
```

<a id="sym-1078100"></a>

## FDetailItemNode::HasGeneratedChildren

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 55 · function

```
bool FDetailItemNode::HasGeneratedChildren() const
```

AST · строки 55–55

```
55 Возвращает Children.Num() > 0
```

<a id="sym-1078101"></a>

## FDetailItemNode::ComputeItemVisibility

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 60 · prototype

```
EVisibility FDetailItemNode::ComputeItemVisibility() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078075)

Комментарий исходника

```
@return The new, uncached visibility of this item.
```

<a id="sym-1078102"></a>

## FDetailItemNode::RefreshCachedVisibility

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 65 · prototype

```
void FDetailItemNode::RefreshCachedVisibility(bool bCallChangeDelegate=false)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078077)

Комментарий исходника

```
updates the cached node visibility and optionally calls a tree refresh if it changed
```

<a id="sym-1078103"></a>

## FDetailItemNode::GetNodeDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 68 · function

```
TSharedPtr<IDetailsView> FDetailItemNode::GetNodeDetailsViewSharedPtr() const
```

AST · строки 68–68

```
68 Объявляет — TSharedPtr<FDetailCategoryImpl> PC = GetParentCategory();
68 Возвращает PC.IsValid() ? PC->GetNodeDetailsViewSharedPtr() : nullptr
```

<a id="sym-1078104"></a>

## FDetailItemNode::GetDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 69 · function

```
TSharedPtr<IDetailsViewPrivate> FDetailItemNode::GetDetailsViewSharedPtr() const
```

AST · строки 69–69

```
69 Объявляет — TSharedPtr<FDetailCategoryImpl> PC = GetParentCategory();
69 Возвращает PC.IsValid() ? PC->GetDetailsViewSharedPtr() : nullptr
```

<a id="sym-1078105"></a>

## FDetailItemNode::GenerateWidgetForTableView

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 70 · prototype

```
TSharedRef<ITableRow> FDetailItemNode::GenerateWidgetForTableView(const TSharedRef<STableViewBase> & OwnerTable,bool bAllowFavoriteSystem)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078058)

<a id="sym-1078106"></a>

## FDetailItemNode::GenerateStandaloneWidget

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 71 · prototype

```
bool FDetailItemNode::GenerateStandaloneWidget(FDetailWidgetRow & OutRow) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078059)

<a id="sym-1078107"></a>

## FDetailItemNode::GetChildren

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 72 · prototype

```
void FDetailItemNode::GetChildren(FDetailNodeList & OutChildren,const bool & bInIgnoreVisibility=false)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078062)

<a id="sym-1078108"></a>

## FDetailItemNode::OnItemExpansionChanged

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 73 · prototype

```
void FDetailItemNode::OnItemExpansionChanged(bool bInIsExpanded,bool bShouldSaveState)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078064)

<a id="sym-1078109"></a>

## FDetailItemNode::ShouldBeExpanded

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 74 · prototype

```
bool FDetailItemNode::ShouldBeExpanded() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078065)

<a id="sym-1078110"></a>

## FDetailItemNode::GetVisibility

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 75 · prototype

```
ENodeVisibility FDetailItemNode::GetVisibility() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078066)

<a id="sym-1078111"></a>

## FDetailItemNode::FilterNode

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 76 · prototype

```
void FDetailItemNode::FilterNode(const FDetailFilter & InFilter)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078086)

<a id="sym-1078112"></a>

## FDetailItemNode::Tick

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 77 · prototype

```
void FDetailItemNode::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078074)

<a id="sym-1078113"></a>

## FDetailItemNode::ShouldShowOnlyChildren

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 78 · prototype

```
bool FDetailItemNode::ShouldShowOnlyChildren() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078078)

<a id="sym-1078114"></a>

## FDetailItemNode::GetNodeName

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 79 · function

```
FName FDetailItemNode::GetNodeName() const
```

Возвращает результат Customization.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает Customization.GetName()
```

<a id="sym-1078115"></a>

## FDetailItemNode::GetParentCategory

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 80 · function

```
TSharedPtr<FDetailCategoryImpl> FDetailItemNode::GetParentCategory() const
```

Возвращает результат ParentCategory.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает ParentCategory.Pin()
```

<a id="sym-1078116"></a>

## FDetailItemNode::GetPropertyPath

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 81 · prototype

```
FPropertyPath FDetailItemNode::GetPropertyPath() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078079)

<a id="sym-1078117"></a>

## FDetailItemNode::SetIsHighlighted

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 82 · function

```
void FDetailItemNode::SetIsHighlighted(bool bInIsHighlighted)
```

Выполняет присваивание bIsHighlighted из bInIsHighlighted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в bIsHighlighted значение bInIsHighlighted
```

<a id="sym-1078118"></a>

## FDetailItemNode::IsHighlighted

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 83 · function

```
bool FDetailItemNode::IsHighlighted() const
```

AST · строки 83–83

```
83 Возвращает bIsHighlighted
```

<a id="sym-1078119"></a>

## FDetailItemNode::IsLeaf

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 84 · function

```
bool FDetailItemNode::IsLeaf()
```

AST · строки 84–84

```
84 Возвращает Children.Num() == 0
```

<a id="sym-1078120"></a>

## FDetailItemNode::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 85 · prototype

```
TAttribute<bool> FDetailItemNode::IsPropertyEditingEnabled() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078080)

<a id="sym-1078121"></a>

## FDetailItemNode::GetPropertyNode

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 86 · prototype

```
TSharedPtr<FPropertyNode> FDetailItemNode::GetPropertyNode() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078082)

<a id="sym-1078122"></a>

## FDetailItemNode::GetAllPropertyNodes

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 87 · prototype

```
void FDetailItemNode::GetAllPropertyNodes(TArray<TSharedRef<FPropertyNode>> & OutNodes) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078083)

<a id="sym-1078123"></a>

## FDetailItemNode::GetExternalRootPropertyNode

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 88 · prototype

```
TSharedPtr<FComplexPropertyNode> FDetailItemNode::GetExternalRootPropertyNode() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078085)

<a id="sym-1078124"></a>

## FDetailItemNode::GetRow

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 89 · prototype

```
TSharedPtr<IDetailPropertyRow> FDetailItemNode::GetRow() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078084)

<a id="sym-1078125"></a>

## FDetailItemNode::InitPropertyEditor

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 96 · prototype

```
void FDetailItemNode::InitPropertyEditor()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078051)

Комментарий исходника

```
Initializes the property editor on this node
```

<a id="sym-1078126"></a>

## FDetailItemNode::InitCustomBuilder

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 101 · prototype

```
void FDetailItemNode::InitCustomBuilder()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078052)

Комментарий исходника

```
Initializes the custom builder on this node
```

<a id="sym-1078127"></a>

## FDetailItemNode::InitGroup

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 106 · prototype

```
void FDetailItemNode::InitGroup()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078053)

Комментарий исходника

```
Initializes the detail group on this node
```

<a id="sym-1078128"></a>

## FDetailItemNode::IsPropertyEditingEnabledImpl

Source/Editor/PropertyEditor/Private/DetailItemNode.h, строка 111 · prototype

```
bool FDetailItemNode::IsPropertyEditingEnabledImpl() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078081)

Комментарий исходника

```
Implementation of IsPropertyEditingEnabled
```

<a id="sym-1078129"></a>

## FDetailLayoutBuilderImpl::FDetailLayoutBuilderImpl

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 15 · function

```
FDetailLayoutBuilderImpl::FDetailLayoutBuilderImpl(TSharedPtr<FComplexPropertyNode> & InRootNode,FClassToPropertyMap & InPropertyMap,const TSharedRef<IPropertyUtilities> & InPropertyUtilities,const TSharedRef<IPropertyGenerationUtilities> & InPropertyGenerationUtilities,const TSharedPtr<IDetailsViewPrivate> & InDetailsView,bool bIsExternal)
```

AST · строки 15–24

```
16 Инициализирует — : RootNode( InRootNode ) , PropertyMap( InPropertyMap ) , PropertyDetailsUtilities( InPropertyUtilities ) , PropertyGenerationUtilities( InPropertyGenerationUtilities ) , DetailsView( InDetailsView ) , CurrentCustomizationClass( nullptr ) , bLayoutForExternalRoot(bIsExternal)
23 Пустое тело функции.
```

<a id="sym-1078130"></a>

## FDetailLayoutBuilderImpl::~FDetailLayoutBuilderImpl

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 27 · function

```
FDetailLayoutBuilderImpl::~FDetailLayoutBuilderImpl()
```

Передаёт управление ClearExternalRootPropertyNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает ClearExternalRootPropertyNodes()
```

<a id="sym-1078131"></a>

## FDetailLayoutBuilderImpl::EditCategory

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 32 · function

```
IDetailCategoryBuilder & FDetailLayoutBuilderImpl::EditCategory(FName CategoryName,const FText & NewLocalizedDisplayName,ECategoryPriority::Type CategoryType)
```

Границы Ctags · строки 32–47

```
34 Объявляет — FText LocalizedDisplayName = NewLocalizedDisplayName;
37 Если (CategoryName == NAME_None)
39   Объявляет — static const FText GeneralString = NSLOCTEXT("DetailLayoutBuilderImpl", "General", "General");
40   Объявляет — static const FName GeneralName = TEXT("General");
42   Записывает в CategoryName значение GeneralName
43   Записывает в LocalizedDisplayName значение GeneralString
46 Возвращает EditCategoryAllowNone(CategoryName, LocalizedDisplayName, CategoryType)
```

<a id="sym-1078132"></a>

## FDetailLayoutBuilderImpl::EditCategoryAllowNone

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 49 · function

```
IDetailCategoryBuilder & FDetailLayoutBuilderImpl::EditCategoryAllowNone(FName CategoryName,const FText & NewLocalizedDisplayName,ECategoryPriority::Type CategoryType)
```

Границы Ctags · строки 49–80

```
51 Объявляет — TSharedPtr<FDetailCategoryImpl> CategoryImpl;
53 Если (!DefaultCategoryMap.RemoveAndCopyValue(CategoryName, CategoryImpl))
56   Объявляет — TSharedPtr<FDetailCategoryImpl>& NewCategoryImpl = CustomCategoryMap.FindOrAdd(CategoryName);
58   Если (!NewCategoryImpl.IsValid())
60     Записывает в NewCategoryImpl значение MakeShareable(new FDetailCategoryImpl(CategoryName, SharedThis(this)))
62     Объявляет — const int32 SortOrder = CategoryType * 1000 + (CustomCategoryMap.Num() - 1);
63     Вызывает NewCategoryImpl->SetSortOrder( SortOrder )
65   Записывает в CategoryImpl значение NewCategoryImpl
67 Иначе
70   Вызывает checkSlow(!CustomCategoryMap.Contains(CategoryName) && CategoryImpl.IsValid())
71   Вызывает CustomCategoryMap.Add(CategoryName, CategoryImpl)
74   Объявляет — const int32 SortOrder = CategoryType * 1000 + (CustomCategoryMap.Num() - 1);
75   Вызывает CategoryImpl->SetSortOrder( SortOrder )
77 Вызывает CategoryImpl->SetDisplayName(CategoryName, NewLocalizedDisplayName)
79 Возвращает *CategoryImpl
```

<a id="sym-1078133"></a>

## FDetailLayoutBuilderImpl::GetCategoryNames

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 82 · function

```
void FDetailLayoutBuilderImpl::GetCategoryNames(TArray<FName> & OutCategoryNames) const
```

AST · строки 82–91

```
84 Вызывает OutCategoryNames.Reserve(OutCategoryNames.Num() + DefaultCategoryMap.Num() + CustomCategoryMap.Num())
86 Объявляет — TArray<FName> TempCategoryNames;
87 Вызывает DefaultCategoryMap.GenerateKeyArray(TempCategoryNames)
88 Вызывает OutCategoryNames.Append(TempCategoryNames)
89 Вызывает CustomCategoryMap.GenerateKeyArray(TempCategoryNames)
90 Вызывает OutCategoryNames.Append(TempCategoryNames)
```

<a id="sym-1078134"></a>

## FDetailLayoutBuilderImpl::AddPropertyToCategory

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 93 · function

```
IDetailPropertyRow & FDetailLayoutBuilderImpl::AddPropertyToCategory(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Границы Ctags · строки 93–106

```
96 Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
99 Объявляет — FName CategoryFName = FObjectEditorUtils::GetCategoryFName(Property);
102 Объявляет — IDetailCategoryBuilder& MyCategory = EditCategory(CategoryFName);
105 Возвращает MyCategory.AddProperty(InPropertyHandle)
```

<a id="sym-1078135"></a>

## FDetailLayoutBuilderImpl::AddCustomRowToCategory

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 108 · function

```
FDetailWidgetRow & FDetailLayoutBuilderImpl::AddCustomRowToCategory(TSharedPtr<IPropertyHandle> InPropertyHandle,const FText & CustomSearchString,bool bForAdvanced)
```

Границы Ctags · строки 108–121

```
111 Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
114 Объявляет — FName CategoryFName = FObjectEditorUtils::GetCategoryFName(Property);
117 Объявляет — IDetailCategoryBuilder& MyCategory = EditCategory(CategoryFName);
120 Возвращает MyCategory.AddCustomRow(CustomSearchString, bForAdvanced)
```

<a id="sym-1078136"></a>

## FDetailLayoutBuilderImpl::AddObjectPropertyData

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 123 · function

```
TSharedPtr<IPropertyHandle> FDetailLayoutBuilderImpl::AddObjectPropertyData(TConstArrayView<UObject * > Objects,FName PropertyName)
```

AST · строки 123–155

```
125 Объявляет — TSharedPtr<IPropertyHandle> Handle;
127 Если (PropertyName != NAME_None)
129   Объявляет — TSharedPtr<FObjectPropertyNode> RootPropertyNode = MakeShared<FObjectPropertyNode>();
131   Перебор — for (UObject* Obj : Objects)
133     Вызывает RootPropertyNode->AddObject(Obj)
135   Объявляет — FPropertyNodeInitParams Params;
136   Записывает в Params.bAllowChildren значение false
138   Вызывает RootPropertyNode->InitNode(Params)
140   Если (TSharedPtr<FPropertyNode> PropertyNode = RootPropertyNode->GenerateSingleChild(PropertyName))
143     Вызывает RootPropertyNode->AddChildNode(PropertyNode)
144     Вызывает PropertyNode->RebuildChildren()
145     Записывает в Handle значение GetPropertyHandle(PropertyNode)
146     Вызывает AddExternalRootPropertyNode(RootPropertyNode.ToSharedRef())
148     Объявляет — FClassInstanceToPropertyMap& ClassInstanceToPropertyMap = PropertyMap.FindOrAdd(PropertyNode->GetProperty()->GetOwnerStruct()->GetFName());
149     Объявляет — FPropertyNodeMap& PropertyNodeMap = ClassInstanceToPropertyMap.FindOrAdd(NAME_None);
150     Вызывает PropertyNodeMap.Add(PropertyName, PropertyNode)
154 Возвращает Handle
```

<a id="sym-1078137"></a>

## FDetailLayoutBuilderImpl::AddStructurePropertyData

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 157 · function

```
TSharedPtr<IPropertyHandle> FDetailLayoutBuilderImpl::AddStructurePropertyData(const TSharedPtr<FStructOnScope> & StructData,FName PropertyName)
```

AST · строки 157–190

```
159 Объявляет — TSharedPtr<IPropertyHandle> Handle;
161 Если (PropertyName != NAME_None && StructData && StructData->IsValid())
163   Объявляет — TSharedPtr<FStructurePropertyNode> RootPropertyNode = MakeShared<FStructurePropertyNode>();
165   Вызывает RootPropertyNode->SetStructure(StructData)
166   Вызывает RootPropertyNode->InitNode(FPropertyNodeInitParams())
168   Цикл — for (int32 ChildIdx = 0; ChildIdx < RootPropertyNode->GetNumChildNodes(); ++ChildIdx)
170     Объявляет — TSharedPtr< FPropertyNode > PropertyNode = RootPropertyNode->GetChildNode(ChildIdx);
171     Если (FProperty* Property = PropertyNode->GetProperty())
173       Если (Property->GetFName() == PropertyName)
175         Вызывает AddExternalRootPropertyNode(RootPropertyNode.ToSharedRef())
176         Объявляет — FClassInstanceToPropertyMap& ClassInstanceToPropertyMap = PropertyMap.FindOrAdd(PropertyNode->GetProperty()->GetOwnerStruct()->GetFName());
177         Объявляет — FPropertyNodeMap& PropertyNodeMap = ClassInstanceToPropertyMap.FindOrAdd(NAME_None);
178         Вызывает PropertyNodeMap.Add(PropertyName, PropertyNode)
180         Вызывает RootPropertyNode->AddChildNode(PropertyNode)
181         Вызывает PropertyNode->RebuildChildren()
182         Записывает в Handle значение GetPropertyHandle(PropertyNode)
183         Выходит из ближайшего цикла или switch — break;
189 Возвращает Handle
```

<a id="sym-1078138"></a>

## FDetailLayoutBuilderImpl::EditDefaultProperty

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 192 · function

```
IDetailPropertyRow * FDetailLayoutBuilderImpl::EditDefaultProperty(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 192–226

```
194 Если (InPropertyHandle.IsValid() && InPropertyHandle->IsValidHandle())
196   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode(InPropertyHandle);
197   Если (PropertyNode.IsValid())
199     Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
202     Объявляет — FName CategoryFName = FObjectEditorUtils::GetCategoryFName(Property);
205     Объявляет — TSharedPtr<FDetailCategoryImpl> Category = DefaultCategoryMap.FindRef(CategoryFName);
206     Если (!Category.IsValid())
208       Записывает в Category значение CustomCategoryMap.FindRef(CategoryFName)
210     Если (!Category.IsValid())
212       Записывает в Category значение SubCategoryMap.FindRef(CategoryFName)
215     Если (Category.IsValid())
217       Объявляет — FDetailLayoutCustomization* Customization = Category->GetDefaultCustomization(PropertyNode.ToSharedRef());
218       Если (Customization)
220         Возвращает Customization->PropertyRow.Get()
225 Возвращает nullptr
```

<a id="sym-1078139"></a>

## FDetailLayoutBuilderImpl::EditPropertyFromRoot

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 228 · function

```
IDetailPropertyRow * FDetailLayoutBuilderImpl::EditPropertyFromRoot(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 228–246

```
230 Перебор — for (const TSharedRef<FDetailTreeNode>& RootTreeNode : AllRootTreeNodes)
232   Объявляет — FDetailNodeList ChildNodes;
233   Вызывает RootTreeNode->GetChildren(ChildNodes, true/*bIgnoreVisibility*/)
234   Перебор — for (const TSharedRef<FDetailTreeNode>& ChildNode : ChildNodes)
236     Если (TSharedPtr<IDetailPropertyRow> PropertyRow = ChildNode->GetRow())
238       Если (PropertyRow->GetPropertyHandle() == InPropertyHandle)
240         Возвращает PropertyRow.Get()
245 Возвращает nullptr
```

<a id="sym-1078140"></a>

## FDetailLayoutBuilderImpl::DoesCategoryHaveGeneratedChildren

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 248 · function

```
bool FDetailLayoutBuilderImpl::DoesCategoryHaveGeneratedChildren(FName CategoryName)
```

AST · строки 248–268

```
250 Объявляет — FDetailNodeList Children;
252 Объявляет — FDetailCategoryImpl* Category = nullptr;
253 Перебор — for (const TSharedRef<FDetailTreeNode>& RootTreeNode : AllRootTreeNodes)
255   Если (RootTreeNode->GetNodeType() == EDetailNodeType::Category && CategoryName == RootTreeNode->GetNodeName())
258     Записывает в Category значение (FDetailCategoryImpl*)&RootTreeNode.Get()
262 Если (Category)
264   Вызывает Category->GetGeneratedChildren(Children, /*bIgnoreVisibility*/true, /*bIgnoreAdvancedDropdown*/false)
267 Возвращает Children.Num() > 0
```

<a id="sym-1078141"></a>

## FDetailLayoutBuilderImpl::GetProperty

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 271 · function

```
TSharedRef<IPropertyHandle> FDetailLayoutBuilderImpl::GetProperty(const FName PropertyPath,const UStruct * ClassOutermost,FName InInstanceName) const
```

AST · строки 271–279

```
273 Объявляет — TSharedPtr<FPropertyHandleBase> PropertyHandle;
275 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePtr = GetPropertyNode( PropertyPath, ClassOutermost, InInstanceName );
277 Возвращает GetPropertyHandle( PropertyNodePtr )
```

<a id="sym-1078142"></a>

## FDetailLayoutBuilderImpl::GetTopLevelProperty

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 281 · function

```
FName FDetailLayoutBuilderImpl::GetTopLevelProperty()
```

AST · строки 281–288

```
283 Если (!PropertyMap.IsEmpty())
285   Возвращает PropertyMap.CreateConstIterator().Key()
287 Возвращает NAME_None
```

<a id="sym-1078143"></a>

## FDetailLayoutBuilderImpl::HideProperty

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 290 · function

```
void FDetailLayoutBuilderImpl::HideProperty(const TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 290–301

```
292 Если ( PropertyHandle.IsValid() && PropertyHandle->IsValidHandle() )
295   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode( PropertyHandle );
296   Если ( PropertyNode.IsValid() )
298     Вызывает SetCustomProperty( PropertyNode )
```

<a id="sym-1078144"></a>

## FDetailLayoutBuilderImpl::HideProperty

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 303 · function

```
void FDetailLayoutBuilderImpl::HideProperty(FName PropertyPath,const UStruct * ClassOutermost,FName InstanceName)
```

AST · строки 303–310

```
305 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode( PropertyPath, ClassOutermost, InstanceName );
306 Если ( PropertyNode.IsValid() )
308   Вызывает SetCustomProperty( PropertyNode )
```

<a id="sym-1078145"></a>

## FDetailLayoutBuilderImpl::ForceRefreshDetails

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 312 · function

```
void FDetailLayoutBuilderImpl::ForceRefreshDetails()
```

AST · строки 312–315

```
314 Вызывает PropertyDetailsUtilities.Pin()->ForceRefresh()
```

<a id="sym-1078146"></a>

## FDetailLayoutBuilderImpl::DefaultCategory

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 317 · function

```
FDetailCategoryImpl & FDetailLayoutBuilderImpl::DefaultCategory(FName CategoryName)
```

Границы Ctags · строки 317–341

```
319 Перебор — for (const TSharedRef<FDetailTreeNode>& RootTreeNode : AllRootTreeNodes)
321   Если (RootTreeNode->GetNodeType() == EDetailNodeType::Category && CategoryName == RootTreeNode->GetNodeName())
324     Возвращает (FDetailCategoryImpl&) RootTreeNode.Get()
328 Объявляет — TSharedPtr<FDetailCategoryImpl>& CategoryImpl = DefaultCategoryMap.FindOrAdd(CategoryName);
329 Если (!CategoryImpl.IsValid())
331   Записывает в CategoryImpl значение MakeShareable(new FDetailCategoryImpl(CategoryName, SharedThis(this)))
334   Объявляет — uint32 SortOrder = (uint32) ECategoryPriority::Default * 1000 + (DefaultCategoryMap.Num() - 1);
335   Вызывает CategoryImpl->SetSortOrder(SortOrder)
337   Вызывает CategoryImpl->SetDisplayName(CategoryName, FText::GetEmpty())
340 Возвращает *CategoryImpl
```

<a id="sym-1078147"></a>

## FDetailLayoutBuilderImpl::GetSubCategoryImpl

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 343 · function

```
TSharedPtr<FDetailCategoryImpl> FDetailLayoutBuilderImpl::GetSubCategoryImpl(FName CategoryName) const
```

Возвращает результат SubCategoryMap.FindRef с аргументами CategoryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает SubCategoryMap.FindRef(CategoryName)
```

<a id="sym-1078148"></a>

## FDetailLayoutBuilderImpl::HasCategory

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 348 · function

```
bool FDetailLayoutBuilderImpl::HasCategory(FName CategoryName) const
```

Возвращает результат DefaultCategoryMap.Contains с аргументами CategoryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает DefaultCategoryMap.Contains(CategoryName)
```

<a id="sym-1078149"></a>

## FDetailLayoutBuilderImpl::BuildCategories

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 353 · function

```
void FDetailLayoutBuilderImpl::BuildCategories(const FCategoryMap & CategoryMap,TArray<TSharedRef<FDetailCategoryImpl>> & OutSimpleCategories,TArray<TSharedRef<FDetailCategoryImpl>> & OutAdvancedCategories)
```

AST · строки 353–377

```
355 Цикл — for( FCategoryMap::TConstIterator It(CategoryMap); It; ++It )
357   Объявляет — TSharedRef<FDetailCategoryImpl> DetailCategory = It.Value().ToSharedRef();
359   Объявляет — TSharedPtr<FComplexPropertyNode> RootPropertyNode = GetRootNode();
360   Объявляет — const bool bCategoryHidden = PropertyEditorHelpers::IsCategoryHiddenByClass(RootPropertyNode, DetailCategory->GetCategoryName()) || ForceHiddenCategories.Contains(DetailCategory->GetCategoryName());
363   Если ( !bCategoryHidden )
365     Вызывает DetailCategory->GenerateLayout()
367     Если ( DetailCategory->ContainsOnlyAdvanced() )
369       Вызывает OutAdvancedCategories.Add( DetailCategory )
371     Иначе
373       Вызывает OutSimpleCategories.Add( DetailCategory )
```

<a id="sym-1078150"></a>

## FDetailLayoutBuilderImpl::GenerateDetailLayout

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 379 · function

```
void FDetailLayoutBuilderImpl::GenerateDetailLayout()
```

AST с фрагментами · строки 379–603

```
381 Вызывает AllRootTreeNodes.Empty()
384 Операция — struct FCompareFDetailCategoryImpl { FORCEINLINE bool operator()( TSharedPtr<FDetailCategoryImpl> A, TSharedPtr<FDetailCategoryImpl> B ) const { return A->GetSortOrder() < B->GetSortOrder(); } }
392 Объявляет — TArray<TSharedRef<FDetailCategoryImpl>> SimpleCategories;
393 Объявляет — TArray<TSharedRef<FDetailCategoryImpl>> AdvancedOnlyCategories;
397 Объявляет — const TSharedRef<FDetailLayoutBuilderImpl> This = SharedThis(this);
401 Объявляет — FCategoryMap DefaultCategoryMapToAppend;
404 Объявляет — const int32 DefaultCategoryMapCount = DefaultCategoryMap.Num();
406 Объявляет — FName ParentStructPropertyName = NAME_None;
407 Объявляет — bool bSupportsSubCategory = false;
409 Если (TSharedPtr<FComplexPropertyNode> RootNodePtr = RootNode.Pin())
411   Если (FStructProperty* const ParentStructProperty = CastField<FStructProperty>(RootNodePtr->GetProperty()))
413     Записывает в ParentStructPropertyName значение ParentStructProperty->GetFName()
417   Записывает в bSupportsSubCategory значение RootNodePtr->AsObjectNode() && RootNodePtr->HasNodeFlags(EPropertyNodeFlags::ShowCategories)
420 Вызывает SubCategoryMap.Empty()
422 Цикл — for (FCategoryMap::TIterator It(DefaultCategoryMap); It; ++It)
424   Объявляет — TSharedPtr<FDetailCategoryImpl> DetailCategory = It.Value();
426   Объявляет — int32 Index = INDEX_NONE;
427   Объявляет — const FString CategoryNameStr = DetailCategory->GetCategoryName().ToString();
428   Если (!CategoryNameStr.FindChar(FPropertyNodeConstants::CategoryDelimiterChar, Index))
431     Переходит к следующей итерации — continue;
435   Если (bSupportsSubCategory)
437     Вызывает SubCategoryMap.Add(It.Key(), DetailCategory)
440   Иначе
442     Объявляет — const FName ParentCategoryName = *CategoryNameStr.Left(Index);
444     Объявляет — TSharedPtr<FDetailCategoryImpl>* const ExistingParentDetailCategory = DefaultCategoryMap.Find(ParentCategoryName);
446     Объявляет — TSharedPtr<FDetailCategoryImpl>& ParentDetailCategory = ExistingParentDetailCategory ? *ExistingParentDetailCategory : DefaultCategoryMapToAppend.FindOrAdd(ParentCategoryName);
450     Если (!ParentDetailCategory.IsValid())
452       Записывает в ParentDetailCategory значение MakeShared<FDetailCategoryImpl>(ParentCategoryName, This)
453       Вызывает ParentDetailCategory->SetSortOrder(DetailCategory->GetSortOrder())
454       Вызывает ParentDetailCategory->SetDisplayName(ParentCategoryName, FText::GetEmpty())
459     Объявляет — FDetailNodeList ChildNodes;
460     Вызывает DetailCategory->GenerateLayout()
461     Вызывает DetailCategory->GetGeneratedChildren(ChildNodes, /*bIgnoreVisibility*/true, /*bIgnoreAdvancedDropdown*/true)
462     Объявляет — TArray<TSharedPtr<FPropertyNode>> AddedNodes;
463     Перебор — for (const TSharedRef<FDetailTreeNode>& ChildNode : ChildNodes)
465       Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ChildNode->GetPropertyNode();
466       Если (!PropertyNode.IsValid())
471         Объявляет — TWeakPtr<FDetailTreeNode> ParentNode = ChildNode->GetParentNode();
472         Если (ParentNode.IsValid())
474           Записывает в PropertyNode значение ParentNode.Pin()->GetPropertyNode()
475           Если (AddedNodes.Contains(PropertyNode))
477             Переходит к следующей итерации — continue;
480         Если (!PropertyNode.IsValid())
482           Переходит к следующей итерации — continue;
485       Иначе
485         Если (ChildNode->GetExternalRootPropertyNode())
489           Переходит к следующей итерации — continue;
493       Объявляет — FName InstanceName = ParentStructPropertyName;
494       Объявляет — FPropertyNode* const ParentNode = PropertyNode->GetParentNode();
495       Если (ParentNode && ParentNode->GetProperty())
497         Записывает в InstanceName значение ParentNode->GetProperty()->GetFName()
499       Вызывает ParentDetailCategory->AddPropertyNode(PropertyNode.ToSharedRef(), InstanceName)
500       Вызывает AddedNodes.Add(PropertyNode)
504   Вызывает It.RemoveCurrent()
507 Вызывает DefaultCategoryMap.Append(MoveTemp(DefaultCategoryMapToAppend))
511 Цикл с условием — while (DefaultCategoryMap.Num() > 0)
513   Объявляет — FCategoryMap DefaultCategoryMapCopy = DefaultCategoryMap;
515   Вызывает DefaultCategoryMap.Empty()
517   Вызывает BuildCategories(DefaultCategoryMapCopy, SimpleCategories, AdvancedOnlyCategories)
521 Цикл с условием — while (CustomCategoryMap.Num() > 0)
523   Объявляет — FCategoryMap CustomCategoryMapCopy = CustomCategoryMap;
525   Вызывает CustomCategoryMap.Empty()
527   Вызывает BuildCategories(CustomCategoryMapCopy, SimpleCategories, AdvancedOnlyCategories)
530 Объявляет — FDetailNodeList CategoryNodes;
533 Вызывает SimpleCategories.Sort(FCompareFDetailCategoryImpl())
534 Вызывает AdvancedOnlyCategories.Sort(FCompareFDetailCategoryImpl())
536 Если (CategorySortOrderFunctions.Num() > 0)
538   Объявляет — TMap<FName, IDetailCategoryBuilder*> AllCategoryMap;
539   Объявляет — TArray<TSharedRef<FDetailCategoryImpl>> AllCategories;
541   Перебор — for (TSharedRef<FDetailCategoryImpl>& CategoryImpl : SimpleCategories)
543     Объявляет — const FName CategoryName = CategoryImpl->GetCategoryName();
544     Вызывает AllCategories.Add(CategoryImpl)
545     Объявляет — IDetailCategoryBuilder* Builder = static_cast<IDetailCategoryBuilder*>(&CategoryImpl.Get());
546     Вызывает AllCategoryMap.Add(CategoryName, Builder)
549   Перебор — for (TSharedRef<FDetailCategoryImpl>& CategoryImpl : AdvancedOnlyCategories)
551     Объявляет — const FName CategoryName = CategoryImpl->GetCategoryName();
552     Вызывает AllCategories.Add(CategoryImpl)
553     Объявляет — IDetailCategoryBuilder* Builder = static_cast<IDetailCategoryBuilder*>(&CategoryImpl.Get());
554     Вызывает AllCategoryMap.Add(CategoryName, Builder)
558   Перебор — for (FOnCategorySortOrderFunction& SortFunction : CategorySortOrderFunctions)
560     Вызывает SortFunction(AllCategoryMap)
562   Вызывает AllCategories.Sort(FCompareFDetailCategoryImpl())
565   Цикл — for (int32 CategoryIndex = 0; CategoryIndex < AllCategories.Num(); ++CategoryIndex)
567     Вызывает CategoryNodes.AddUnique(AllCategories[CategoryIndex])
570 Иначе
573   Цикл — for (int32 CategoryIndex = 0; CategoryIndex < SimpleCategories.Num(); ++CategoryIndex)
575     Вызывает CategoryNodes.AddUnique(SimpleCategories[CategoryIndex])
578   Цикл — for (int32 CategoryIndex = 0; CategoryIndex < AdvancedOnlyCategories.Num(); ++CategoryIndex)
580     Вызывает CategoryNodes.AddUnique(AdvancedOnlyCategories[CategoryIndex])
584 Объявляет — TSharedPtr<FComplexPropertyNode> RootNodePinned = RootNode.Pin();
585 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsViewPinned = DetailsView.Pin();
586 Если (DetailsViewPinned && DetailsViewPinned->GetRootObjectCustomization() && RootNodePinned->GetInstancesNum() && !bLayoutForExternalRoot)
588   Объявляет — FObjectPropertyNode* ObjectNode = RootNodePinned->AsObjectNode();
590   Объявляет — TSharedPtr<IDetailRootObjectCustomization> RootObjectCustomization = DetailsViewPinned->GetRootObjectCustomization();
593   Объявляет — TSharedRef<FDetailMultiTopLevelObjectRootNode> NewRootNode = MakeShared<FDetailMultiTopLevelObjectRootNode>(RootObjectCustomization, DetailsViewPinned, ObjectNode);
594   Вызывает NewRootNode->SetChildren(CategoryNodes)
596   Вызывает AllRootTreeNodes.Add(NewRootNode)
598 Иначе
601   Записывает в AllRootTreeNodes значение CategoryNodes
```

<a id="sym-1078151"></a>

## FDetailLayoutBuilderImpl::GenerateDetailLayout::FCompareFDetailCategoryImpl::operator ()

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 386 · function

```
bool FDetailLayoutBuilderImpl::GenerateDetailLayout::FCompareFDetailCategoryImpl::operator ()(TSharedPtr<FDetailCategoryImpl> A,TSharedPtr<FDetailCategoryImpl> B) const
```

AST · строки 386–389

```
388 Возвращает A->GetSortOrder() < B->GetSortOrder()
```

<a id="sym-1078152"></a>

## FDetailLayoutBuilderImpl::FilterDetailLayout

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 605 · function

```
void FDetailLayoutBuilderImpl::FilterDetailLayout(const FDetailFilter & InFilter)
```

AST · строки 605–628

```
607 Записывает в CurrentFilter значение InFilter
608 Вызывает FilteredRootTreeNodes.Reset()
610 Цикл — for(int32 RootNodeIndex = 0; RootNodeIndex < AllRootTreeNodes.Num(); ++RootNodeIndex)
612   Объявляет — TSharedRef<FDetailTreeNode>& RootTreeNode = AllRootTreeNodes[RootNodeIndex];
614   Вызывает RootTreeNode->FilterNode(InFilter)
616   Если (RootTreeNode->GetVisibility() == ENodeVisibility::Visible)
618     Если (InFilter.VisibleCategories.IsEmpty() || InFilter.VisibleCategories.Contains(RootTreeNode->GetNodeName()))
620       Вызывает FilteredRootTreeNodes.Add(RootTreeNode)
621       Если (TSharedPtr<IDetailsViewPrivate> DetailsViewPinned = DetailsView.Pin())
623         Вызывает DetailsViewPinned->RequestItemExpanded(RootTreeNode, RootTreeNode->ShouldBeExpanded())
```

<a id="sym-1078153"></a>

## FDetailLayoutBuilderImpl::SetCurrentCustomizationClass

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 630 · function

```
void FDetailLayoutBuilderImpl::SetCurrentCustomizationClass(UStruct * CurrentClass,FName VariableName)
```

AST · строки 630–634

```
632 Записывает в CurrentCustomizationClass значение CurrentClass
633 Записывает в CurrentCustomizationVariableName значение VariableName
```

<a id="sym-1078154"></a>

## FDetailLayoutBuilderImpl::GetPropertyNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 636 · function

```
TSharedPtr<FPropertyNode> FDetailLayoutBuilderImpl::GetPropertyNode(const FName PropertyName,const UStruct * ClassOutermost,FName InstanceName) const
```

AST · строки 636–640

```
638 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNodeInternal( PropertyName, ClassOutermost, InstanceName );
639 Возвращает PropertyNode
```

<a id="sym-1078155"></a>

## GetPropertyAndIndex

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 648 · function

```
void GetPropertyAndIndex(const FString & PathNode,FString & OutProperty,int32 & OutIndex)
```

AST · строки 648–663

```
650 Записывает в OutIndex значение INDEX_NONE
651 Объявляет — FString FoundIndexStr;
653 Если ( PathNode.Split( TEXT("["), &OutProperty, &FoundIndexStr, ESearchCase::IgnoreCase, ESearchDir::FromEnd ) )
656   Записывает в OutIndex значение FCString::Atoi( *FoundIndexStr )
658 Иначе
661   Записывает в OutProperty значение PathNode
```

<a id="sym-1078156"></a>

## FindChildPropertyNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 671 · function

```
TSharedPtr<FPropertyNode> FindChildPropertyNode(FPropertyNode & InParentNode,const FString & PropertyName,int32 Index)
```

AST · строки 671–695

```
673 Объявляет — TSharedPtr<FPropertyNode> FoundNode(nullptr);
676 Цикл — for( int32 ChildIndex = 0; ChildIndex < InParentNode.GetNumChildNodes(); ++ChildIndex )
678   Объявляет — TSharedPtr<FPropertyNode>& ChildNode = InParentNode.GetChildNode(ChildIndex);
679   Объявляет — FProperty* Property = ChildNode->GetProperty();
680   Если ( Property && Property->GetFName() == *PropertyName )
682     Записывает в FoundNode значение ChildNode
683     Выходит из ближайшего цикла или switch — break;
688 Если ( FoundNode.IsValid() && Index != INDEX_NONE )
691   Записывает в FoundNode значение FoundNode->GetChildNode( Index )
694 Возвращает FoundNode
```

<a id="sym-1078157"></a>

## FDetailLayoutBuilderImpl::GetPropertyNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 697 · function

```
TSharedPtr<FPropertyNode> FDetailLayoutBuilderImpl::GetPropertyNode(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 697–706

```
699 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = nullptr;
700 Если ( PropertyHandle->IsValidHandle() )
702   Записывает в PropertyNode значение StaticCastSharedPtr<FPropertyHandleBase>(PropertyHandle)->GetPropertyNode()
705 Возвращает PropertyNode
```

<a id="sym-1078158"></a>

## FDetailLayoutBuilderImpl::GetPropertyNodeInternal

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 717 · function

```
TSharedPtr<FPropertyNode> FDetailLayoutBuilderImpl::GetPropertyNodeInternal(const FName PropertyPath,const UStruct * ClassOutermost,FName InstanceName) const
```

AST · строки 717–812

```
719 Объявляет — FName PropertyName;
720 Объявляет — TArray<FString> PathList;
721 Вызывает PropertyPath.ToString().ParseIntoArray( PathList, TEXT("."), true )
723 Объявляет — int32 ArrayFoundIndex = 0;
724 Если ( PathList.Num() == 1 && !PathList[0].FindChar(TEXT('['), ArrayFoundIndex))
726   Записывает в PropertyName значение FName( *PathList[0] )
729 Объявляет — FName ClassName = CurrentCustomizationClass ? CurrentCustomizationClass->GetFName() : NAME_None;
730 Если ( ClassOutermost != nullptr)
733   Записывает в ClassName значение ClassOutermost->GetFName()
737 Объявляет — FName OuterVariableName = CurrentCustomizationVariableName;
738 Если ( InstanceName != NAME_None )
740   Записывает в OuterVariableName значение InstanceName
744 Объявляет — FClassInstanceToPropertyMap* ClassInstanceToPropertyMapPtr = PropertyMap.Find( ClassName );
746 Если ( ClassInstanceToPropertyMapPtr )
748   Объявляет — FClassInstanceToPropertyMap& ClassInstanceToPropertyMap = *ClassInstanceToPropertyMapPtr;
749   Если ( OuterVariableName == NAME_None && ClassInstanceToPropertyMap.Num() == 1 )
752     Объявляет — auto FirstKey = ClassInstanceToPropertyMap.CreateIterator();
753     Записывает в OuterVariableName значение FirstKey.Key()
756   Объявляет — FPropertyNodeMap* PropertyNodeMapPtr = ClassInstanceToPropertyMap.Find( OuterVariableName );
758   Если ( PropertyNodeMapPtr )
760     Объявляет — FPropertyNodeMap& PropertyNodeMap = *PropertyNodeMapPtr;
762     Если ( PropertyName != NAME_None )
766       Возвращает PropertyNodeMap.PropertyNameToNode.FindRef( PropertyName )
768     Иначе
771       Объявляет — TSharedPtr<FPropertyNode> PropertyNode;
774       Если ( PathList.Num() )
777         Объявляет — FString Property;
778         Объявляет — int32 Index;
779         Вызывает GetPropertyAndIndex( PathList[0], Property, Index )
782         Записывает в PropertyNode значение PropertyNodeMap.PropertyNameToNode.FindRef( FName( *Property ) )
783         Если ( PropertyNode.IsValid() )
785           Если ( Index != INDEX_NONE )
787             Если (Index >= PropertyNode->GetNumChildNodes())
789               Возвращает nullptr
793             Записывает в PropertyNode значение PropertyNode->GetChildNode( Index )
797           Цикл — for( int32 PathIndex = 1; PathIndex < PathList.Num(); ++PathIndex )
799             Вызывает GetPropertyAndIndex( PathList[PathIndex], Property, Index )
801             Записывает в PropertyNode значение FindChildPropertyNode( *PropertyNode, Property, Index )
806       Возвращает PropertyNode
811 Возвращает nullptr
```

<a id="sym-1078159"></a>

## FDetailLayoutBuilderImpl::GetPropertyHandle

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 815 · function

```
TSharedRef<IPropertyHandle> FDetailLayoutBuilderImpl::GetPropertyHandle(TSharedPtr<FPropertyNode> PropertyNodePtr) const
```

AST · строки 815–832

```
817 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
818 Если ( PropertyNodePtr.IsValid() )
820   Объявляет — TSharedRef<FPropertyNode> PropertyNode = PropertyNodePtr.ToSharedRef();
821   Объявляет — FNotifyHook* NotifyHook = GetPropertyUtilities()->GetNotifyHook();
823   Записывает в PropertyHandle значение PropertyEditorHelpers::GetPropertyHandle( PropertyNode, NotifyHook, PropertyDetailsUtilities.Pin() )
825 Иначе
828   Записывает в PropertyHandle значение MakeShareable( new FPropertyHandleBase(nullptr, nullptr, nullptr) )
831 Возвращает PropertyHandle.ToSharedRef()
```

<a id="sym-1078160"></a>

## FDetailLayoutBuilderImpl::AddExternalRootPropertyNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 834 · function

```
void FDetailLayoutBuilderImpl::AddExternalRootPropertyNode(TSharedRef<FComplexPropertyNode> InExternalRootNode)
```

AST · строки 834–841

```
836 Вызывает ExternalRootPropertyNodes.Add(InExternalRootNode)
837 Если (TSharedPtr<IDetailsViewPrivate> DetailsViewPinned = DetailsView.Pin())
839   Вызывает DetailsViewPinned->RestoreExpandedItems(InExternalRootNode)
```

<a id="sym-1078161"></a>

## FDetailLayoutBuilderImpl::RemoveExternalRootPropertyNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 843 · function

```
void FDetailLayoutBuilderImpl::RemoveExternalRootPropertyNode(TSharedRef<FComplexPropertyNode> InExternalRootNode)
```

AST · строки 843–857

```
845 Объявляет — int32 NumRemoved = ExternalRootPropertyNodes.RemoveAll([InExternalRootNode](TSharedPtr<FComplexPropertyNode> ExternalRootPropertyNode) { return ExternalRootPropertyNode == InExternalRootNode; });
850 Если (NumRemoved > 0)
852   Если (TSharedPtr<IDetailsViewPrivate> DetailsViewPinned = DetailsView.Pin())
854     Вызывает DetailsViewPinned->SaveExpandedItems(InExternalRootNode)
```

<a id="sym-1078162"></a>

## FDetailLayoutBuilderImpl::RemoveExternalRootPropertyNode::__anon30089fdb0102

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 846 · function

```
FDetailLayoutBuilderImpl::RemoveExternalRootPropertyNode::__anon30089fdb0102(TSharedPtr<FComplexPropertyNode> ExternalRootPropertyNode)
```

Лямбда AST · строки 846–848

```
845 Захват лямбды — [InExternalRootNode]
847 Возвращает ExternalRootPropertyNode == InExternalRootNode
```

<a id="sym-1078163"></a>

## FDetailLayoutBuilderImpl::ClearExternalRootPropertyNodes

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 859 · function

```
void FDetailLayoutBuilderImpl::ClearExternalRootPropertyNodes()
```

AST · строки 859–870

```
861 Если (TSharedPtr<IDetailsViewPrivate> DetailsViewPinned = DetailsView.Pin())
863   Перебор — for (const TSharedPtr<FComplexPropertyNode>& ExternalRootPropertyNode : ExternalRootPropertyNodes)
865     Вызывает DetailsViewPinned->SaveExpandedItems(ExternalRootPropertyNode.ToSharedRef())
869 Вызывает ExternalRootPropertyNodes.Empty()
```

<a id="sym-1078164"></a>

## FDetailLayoutBuilderImpl::AddNodeVisibilityChangedHandler

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 872 · function

```
FDelegateHandle FDetailLayoutBuilderImpl::AddNodeVisibilityChangedHandler(FSimpleMulticastDelegate::FDelegate InOnNodeVisibilityChanged)
```

Возвращает результат OnNodeVisibilityChanged.Add с аргументами InOnNodeVisibilityChanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 872–875

```
874 Возвращает OnNodeVisibilityChanged.Add(InOnNodeVisibilityChanged)
```

<a id="sym-1078165"></a>

## FDetailLayoutBuilderImpl::RemoveNodeVisibilityChangedHandler

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 877 · function

```
void FDetailLayoutBuilderImpl::RemoveNodeVisibilityChangedHandler(FDelegateHandle DelegateHandle)
```

Передаёт управление OnNodeVisibilityChanged.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 877–880

```
879 Вызывает OnNodeVisibilityChanged.Remove(DelegateHandle)
```

<a id="sym-1078166"></a>

## FDetailLayoutBuilderImpl::NotifyNodeVisibilityChanged

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 882 · function

```
void FDetailLayoutBuilderImpl::NotifyNodeVisibilityChanged()
```

Передаёт управление OnNodeVisibilityChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 882–885

```
884 Вызывает OnNodeVisibilityChanged.Broadcast()
```

<a id="sym-1078167"></a>

## FDetailLayoutBuilderImpl::GetPropertyGenerationUtilities

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 887 · function

```
IPropertyGenerationUtilities & FDetailLayoutBuilderImpl::GetPropertyGenerationUtilities() const
```

Границы Ctags · строки 887–892

```
889 Объявляет — TSharedPtr<IPropertyGenerationUtilities> PropertyGenerationUtilitiesPinned = PropertyGenerationUtilities.Pin();
890 Вызывает checkf(PropertyGenerationUtilitiesPinned.IsValid(), TEXT("Property generation utilities were destroyed while the layout builder was still in use."))
891 Возвращает *PropertyGenerationUtilitiesPinned.Get()
```

<a id="sym-1078168"></a>

## FDetailLayoutBuilderImpl::GetInstancedPropertyTypeLayoutMap

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 894 · function

```
FCustomPropertyTypeLayoutMap FDetailLayoutBuilderImpl::GetInstancedPropertyTypeLayoutMap() const
```

AST · строки 894–899

```
896 Объявляет — FCustomPropertyTypeLayoutMap TypeLayoutMap = GetPropertyGenerationUtilities().GetInstancedPropertyTypeLayoutMap();
897 Вызывает TypeLayoutMap.Append(InstancePropertyTypeExtensions)
898 Возвращает TypeLayoutMap
```

<a id="sym-1078169"></a>

## FDetailLayoutBuilderImpl::RefreshNodeVisbility

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 901 · function

```
void FDetailLayoutBuilderImpl::RefreshNodeVisbility()
```

AST · строки 901–910

```
903 Перебор — for(FDetailTreeNode* Node : TickableNodes)
905   Если (!TickableNodesToRemove.Contains(Node))
907     Вызывает Node->RefreshVisibility()
```

<a id="sym-1078170"></a>

## FDetailLayoutBuilderImpl::GetThumbnailPool

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 912 · function

```
TSharedPtr<FAssetThumbnailPool> FDetailLayoutBuilderImpl::GetThumbnailPool() const
```

AST · строки 912–915

```
914 Возвращает PropertyDetailsUtilities.Pin()->GetThumbnailPool()
```

<a id="sym-1078171"></a>

## FDetailLayoutBuilderImpl::IsPropertyVisible

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 917 · function

```
bool FDetailLayoutBuilderImpl::IsPropertyVisible(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 917–940

```
919 Если (PropertyHandle->IsValidHandle())
921   Если (TSharedPtr<IDetailsViewPrivate> DetailsViewPinned = DetailsView.Pin())
923     Объявляет — TSharedPtr<FPropertyNode> PropertyNode = StaticCastSharedRef<FPropertyHandleBase>(PropertyHandle)->GetPropertyNode();
924     Объявляет — const FCategoryPropertyNode* CategoryNode = PropertyNode.IsValid() ? PropertyNode->AsCategoryNode() : nullptr;
925     Если (CategoryNode != nullptr)
928       Объявляет — FName CategoryName = CategoryNode->GetCategoryName();
929       Возвращает DetailsViewPinned->IsCustomRowVisible(FName(), CategoryName)
931     Иначе
931       Если (PropertyHandle->GetProperty() != nullptr)
933         Объявляет — FPropertyAndParent PropertyAndParent(PropertyHandle);
934         Возвращает DetailsViewPinned->IsPropertyVisible(PropertyAndParent)
939 Возвращает true
```

<a id="sym-1078172"></a>

## FDetailLayoutBuilderImpl::IsPropertyVisible

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 942 · function

```
bool FDetailLayoutBuilderImpl::IsPropertyVisible(const struct FPropertyAndParent & PropertyAndParent) const
```

AST · строки 942–946

```
944 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsViewPinned = DetailsView.Pin();
945 Возвращает DetailsViewPinned ? DetailsViewPinned->IsPropertyVisible( PropertyAndParent ) : true
```

<a id="sym-1078173"></a>

## FDetailLayoutBuilderImpl::HideCategory

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 948 · function

```
void FDetailLayoutBuilderImpl::HideCategory(FName CategoryName)
```

Передаёт управление ForceHiddenCategories.Add с аргументами CategoryName. Сам вызов записан как отдельная инструкция.

AST · строки 948–951

```
950 Вызывает ForceHiddenCategories.Add(CategoryName)
```

<a id="sym-1078174"></a>

## FDetailLayoutBuilderImpl::GetDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 953 · function

```
TSharedPtr<const IDetailsView> FDetailLayoutBuilderImpl::GetDetailsViewSharedPtr() const
```

Возвращает результат DetailsView.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 953–956

```
955 Возвращает DetailsView.Pin()
```

<a id="sym-1078175"></a>

## FDetailLayoutBuilderImpl::GetObjectsBeingCustomized

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 958 · function

```
void FDetailLayoutBuilderImpl::GetObjectsBeingCustomized(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

AST · строки 958–999

```
960 Вызывает OutObjects.Empty()
962 Объявляет — FObjectPropertyNode* RootObjectNode = RootNode.IsValid() ? RootNode.Pin()->AsObjectNode() : nullptr;
965 Объявляет — FName ClassName = CurrentCustomizationClass ? CurrentCustomizationClass->GetFName() : NAME_None;
967 Если (ClassName != NAME_None && CurrentCustomizationVariableName != NAME_None)
970   Объявляет — FClassInstanceToPropertyMap* ClassInstanceToPropertyMapPtr = PropertyMap.Find(ClassName);
972   Если (ClassInstanceToPropertyMapPtr)
974     Объявляет — FClassInstanceToPropertyMap& ClassInstanceToPropertyMap = *ClassInstanceToPropertyMapPtr;
976     Объявляет — FPropertyNodeMap* PropertyNodeMapPtr = ClassInstanceToPropertyMap.Find(CurrentCustomizationVariableName);
978     Если (PropertyNodeMapPtr)
980       Объявляет — FPropertyNodeMap& PropertyNodeMap = *PropertyNodeMapPtr;
981       Объявляет — FObjectPropertyNode* ParentObjectProperty = PropertyNodeMap.ParentProperty ? PropertyNodeMap.ParentProperty->AsObjectNode() : NULL;
982       Если (ParentObjectProperty)
984         Цикл — for(int32 ObjectIndex = 0; ObjectIndex < ParentObjectProperty->GetNumObjects(); ++ObjectIndex)
986           Вызывает OutObjects.Add(ParentObjectProperty->GetUObject(ObjectIndex))
992 Иначе
992   Если (RootObjectNode)
994     Цикл — for (int32 ObjectIndex = 0; ObjectIndex < RootObjectNode->GetNumObjects(); ++ObjectIndex)
996       Вызывает OutObjects.Add(RootObjectNode->GetUObject(ObjectIndex))
```

<a id="sym-1078176"></a>

## FDetailLayoutBuilderImpl::GetStructsBeingCustomized

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1001 · function

```
void FDetailLayoutBuilderImpl::GetStructsBeingCustomized(TArray<TSharedPtr<FStructOnScope>> & OutStructs) const
```

AST · строки 1001–1038

```
1003 Вызывает OutStructs.Reset()
1005 Объявляет — FStructurePropertyNode* RootStructNode = RootNode.IsValid() ? RootNode.Pin()->AsStructureNode() : nullptr;
1008 Объявляет — FName ClassName = CurrentCustomizationClass ? CurrentCustomizationClass->GetFName() : NAME_None;
1010 Если (ClassName != NAME_None && CurrentCustomizationVariableName != NAME_None)
1013   Объявляет — FClassInstanceToPropertyMap* ClassInstanceToPropertyMapPtr = PropertyMap.Find(ClassName);
1015   Если (ClassInstanceToPropertyMapPtr)
1017     Объявляет — FClassInstanceToPropertyMap& ClassInstanceToPropertyMap = *ClassInstanceToPropertyMapPtr;
1019     Объявляет — FPropertyNodeMap* PropertyNodeMapPtr = ClassInstanceToPropertyMap.Find(CurrentCustomizationVariableName);
1021     Если (PropertyNodeMapPtr)
1023       Объявляет — FPropertyNodeMap& PropertyNodeMap = *PropertyNodeMapPtr;
1024       Объявляет — FComplexPropertyNode* ParentComplexProperty = PropertyNodeMap.ParentProperty ? PropertyNodeMap.ParentProperty->AsComplexNode() : nullptr;
1025       Объявляет — FStructurePropertyNode* StructureNode = ParentComplexProperty ? ParentComplexProperty->AsStructureNode() : nullptr;
1026       Если (StructureNode)
1028         Вызывает StructureNode->GetAllStructureData(OutStructs)
1034 Если (RootStructNode)
1036   Вызывает RootStructNode->GetAllStructureData(OutStructs)
```

<a id="sym-1078177"></a>

## FDetailLayoutBuilderImpl::GetPropertyUtilities

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1040 · function

```
TSharedRef<IPropertyUtilities> FDetailLayoutBuilderImpl::GetPropertyUtilities() const
```

AST · строки 1040–1043

```
1042 Возвращает PropertyDetailsUtilities.Pin().ToSharedRef()
```

<a id="sym-1078178"></a>

## FDetailLayoutBuilderImpl::GetBaseClass

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1045 · function

```
UClass * FDetailLayoutBuilderImpl::GetBaseClass() const
```

AST · строки 1045–1048

```
1047 Возвращает RootNode.IsValid() ? Cast<UClass>(RootNode.Pin()->GetBaseStructure()) : nullptr
```

<a id="sym-1078179"></a>

## FDetailLayoutBuilderImpl::GetSelectedObjects

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1050 · function

```
const TArray<TWeakObjectPtr<UObject>> & FDetailLayoutBuilderImpl::GetSelectedObjects() const
```

Границы Ctags · строки 1050–1053

```
1052 Возвращает PropertyDetailsUtilities.Pin()->GetSelectedObjects()
```

<a id="sym-1078180"></a>

## FDetailLayoutBuilderImpl::HasClassDefaultObject

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1056 · function

```
bool FDetailLayoutBuilderImpl::HasClassDefaultObject() const
```

AST · строки 1056–1059

```
1058 Возвращает PropertyDetailsUtilities.Pin()->HasClassDefaultObject()
```

<a id="sym-1078181"></a>

## FDetailLayoutBuilderImpl::SetCustomProperty

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1061 · function

```
void FDetailLayoutBuilderImpl::SetCustomProperty(const TSharedPtr<FPropertyNode> & PropertyNode)
```

Передаёт управление PropertyNode->SetNodeFlags с аргументами  EPropertyNodeFlags::IsCustomized, true . Сам вызов записан как отдельная инструкция.

AST · строки 1061–1064

```
1063 Вызывает PropertyNode->SetNodeFlags( EPropertyNodeFlags::IsCustomized, true )
```

<a id="sym-1078182"></a>

## FDetailLayoutBuilderImpl::Tick

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1066 · function

```
void FDetailLayoutBuilderImpl::Tick(float DeltaTime)
```

AST · строки 1066–1112

```
1068 Объявляет — TGuardValue Guard(bIsIteratingTickableNodes, true);
1070 Объявляет — auto TickNode = [this, DeltaTime](FDetailTreeNode* Node) { if (!TickableNodesToRemove.Contains(Node)) { // Skip ticking tree nodes which point to destroyed property nodes. // This can happen when because the update order is this: // - update property nodes, calling DestroyTree(), and creating new nodes // - update layout builders (but old ones might still be referenced by the tree view) // - tick layout builders, which includes the stale builders // - refresh tree view, which finally gets rid of the stale builders TSharedPtr<FPropertyNode> PropertyNode = Node->GetPropertyNode(); if (!(PropertyNode.IsValid() && PropertyNode->IsDestroyed())) { Node->Tick(DeltaTime); } } };
1088 Перебор — for( FDetailTreeNode* Node : TickableNodes)
1090   Вызывает TickNode(Node)
1093 Цикл с условием — while (!TickableNodesToAdd.IsEmpty())
1096   Объявляет — TSet<FDetailTreeNode*> NodesToAdd = MoveTemp(TickableNodesToAdd);
1097   Вызывает TickableNodesToAdd.Reset()
1099   Перебор — for( FDetailTreeNode* Node : NodesToAdd)
1101     Вызывает TickNode(Node)
1104   Вызывает TickableNodes.Append(MoveTemp(NodesToAdd))
1107 Перебор — for( FDetailTreeNode* Node : TickableNodesToRemove )
1109   Вызывает TickableNodes.Remove(Node)
1111 Вызывает TickableNodesToRemove.Reset()
```

<a id="sym-1078183"></a>

## FDetailLayoutBuilderImpl::Tick::__anon30089fdb0202

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1071 · function

```
FDetailLayoutBuilderImpl::Tick::__anon30089fdb0202(FDetailTreeNode* Node)
```

Лямбда AST · строки 1071–1086

```
1070 Захват лямбды — [this, DeltaTime]
1072 Если (!TickableNodesToRemove.Contains(Node))
1080   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Node->GetPropertyNode();
1081   Если (!(PropertyNode.IsValid() && PropertyNode->IsDestroyed()))
1083     Вызывает Node->Tick(DeltaTime)
```

<a id="sym-1078184"></a>

## FDetailLayoutBuilderImpl::AddTickableNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1114 · function

```
void FDetailLayoutBuilderImpl::AddTickableNode(FDetailTreeNode & TickableNode)
```

AST · строки 1114–1124

```
1116 Если (bIsIteratingTickableNodes)
1118   Вызывает TickableNodesToAdd.Add(&TickableNode)
1120 Иначе
1122   Вызывает TickableNodes.Add(&TickableNode)
```

<a id="sym-1078185"></a>

## FDetailLayoutBuilderImpl::RemoveTickableNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1126 · function

```
void FDetailLayoutBuilderImpl::RemoveTickableNode(FDetailTreeNode & TickableNode)
```

AST · строки 1126–1136

```
1128 Если (bIsIteratingTickableNodes)
1130   Вызывает TickableNodesToRemove.Add(&TickableNode)
1132 Иначе
1134   Вызывает TickableNodes.Remove(&TickableNode)
```

<a id="sym-1078186"></a>

## FDetailLayoutBuilderImpl::SaveExpansionState

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1138 · function

```
void FDetailLayoutBuilderImpl::SaveExpansionState(const FString & NodePath,bool bIsExpanded)
```

AST · строки 1138–1144

```
1140 Если (TSharedPtr<IDetailsViewPrivate> DetailsViewPinned = DetailsView.Pin())
1142   Вызывает DetailsViewPinned->SaveCustomExpansionState(NodePath, bIsExpanded)
```

<a id="sym-1078187"></a>

## FDetailLayoutBuilderImpl::GetSavedExpansionState

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1146 · function

```
bool FDetailLayoutBuilderImpl::GetSavedExpansionState(const FString & NodePath) const
```

AST · строки 1146–1150

```
1148 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsViewPinned = DetailsView.Pin();
1149 Возвращает DetailsViewPinned ? DetailsViewPinned->GetCustomSavedExpansionState(NodePath) : false
```

<a id="sym-1078188"></a>

## FDetailLayoutBuilderImpl::RegisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1152 · function

```
void FDetailLayoutBuilderImpl::RegisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate,TSharedPtr<IPropertyTypeIdentifier> Identifier)
```

AST · строки 1152–1169

```
1154 Объявляет — FPropertyTypeLayoutCallback Callback;
1155 Записывает в Callback.PropertyTypeLayoutDelegate значение PropertyTypeLayoutDelegate
1156 Записывает в Callback.PropertyTypeIdentifier значение Identifier
1158 Объявляет — FPropertyTypeLayoutCallbackList* LayoutCallbacks = InstancePropertyTypeExtensions.Find(PropertyTypeName);
1159 Если (LayoutCallbacks)
1161   Вызывает LayoutCallbacks->Add(Callback)
1163 Иначе
1165   Объявляет — FPropertyTypeLayoutCallbackList NewLayoutCallbacks;
1166   Вызывает NewLayoutCallbacks.Add(Callback)
1167   Вызывает InstancePropertyTypeExtensions.Add(PropertyTypeName, NewLayoutCallbacks)
```

<a id="sym-1078189"></a>

## FDetailLayoutBuilderImpl::SortCategories

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1171 · function

```
void FDetailLayoutBuilderImpl::SortCategories(const FOnCategorySortOrderFunction & InSortFunction)
```

Передаёт управление CategorySortOrderFunctions.Add с аргументами InSortFunction. Сам вызов записан как отдельная инструкция.

AST · строки 1171–1174

```
1173 Вызывает CategorySortOrderFunctions.Add(InSortFunction)
```

<a id="sym-1078190"></a>

## FDetailLayoutBuilderImpl::SetPropertyGenerationAllowListPaths

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1176 · function

```
void FDetailLayoutBuilderImpl::SetPropertyGenerationAllowListPaths(const TSet<FString> & InPropertyGenerationAllowListPaths)
```

Выполняет присваивание PropertyGenerationAllowListPaths из InPropertyGenerationAllowListPaths. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1176–1179

```
1178 Записывает в PropertyGenerationAllowListPaths значение InPropertyGenerationAllowListPaths
```

<a id="sym-1078191"></a>

## FDetailLayoutBuilderImpl::IsPropertyPathAllowed

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1181 · function

```
bool FDetailLayoutBuilderImpl::IsPropertyPathAllowed(const FString & InPath) const
```

AST · строки 1181–1197

```
1183 Если (PropertyGenerationAllowListPaths.IsEmpty())
1185   Возвращает true
1188 Перебор — for (const FString& PropertyName : PropertyGenerationAllowListPaths)
1190   Если (InPath.StartsWith(PropertyName) || PropertyName.StartsWith(InPath))
1192     Возвращает true
1196 Возвращает false
```

<a id="sym-1078192"></a>

## FDetailLayoutBuilderImpl::DisableInstancedReference

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1199 · function

```
void FDetailLayoutBuilderImpl::DisableInstancedReference(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 1199–1206

```
1201 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode(PropertyHandle);
1202 Если (PropertyNode.IsValid())
1204   Вызывает PropertyNode->SetIgnoreInstancedReference()
```

<a id="sym-1078193"></a>

## FDetailLayoutBuilderImpl::AddEmptyCategoryIfNeeded

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.cpp, строка 1208 · function

```
bool FDetailLayoutBuilderImpl::AddEmptyCategoryIfNeeded(TSharedPtr<FComplexPropertyNode> Node)
```

AST · строки 1208–1223

```
1210 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsViewPinned = DetailsView.Pin();
1212 Объявляет — const bool bHasNoValidCategories = DefaultCategoryMap.IsEmpty();
1213 Объявляет — const bool bHasValidDisplayManager = DetailsViewPinned && DetailsViewPinned->GetDisplayManager().IsValid();
1214 Объявляет — const bool bHasValidPropertyNode = Node.IsValid();
1216 Если ( bHasNoValidCategories && bHasValidDisplayManager && bHasValidPropertyNode )
1220   Возвращает DetailsViewPinned->GetDisplayManager()->AddEmptyCategoryToDetailLayoutIfNeeded(Node.ToSharedRef(), SharedThis(this))
1222 Возвращает false
```

<a id="sym-1078194"></a>

## FDetailLayoutBuilderImpl::FDetailLayoutBuilderImpl

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 20 · prototype

```
FDetailLayoutBuilderImpl::FDetailLayoutBuilderImpl(TSharedPtr<FComplexPropertyNode> & InRootNode,FClassToPropertyMap & InPropertyMap,const TSharedRef<IPropertyUtilities> & InPropertyUtilities,const TSharedRef<IPropertyGenerationUtilities> & InPropertyGenerationUtilities,const TSharedPtr<IDetailsViewPrivate> & InDetailsView,bool bIsExternal)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078129)

<a id="sym-1078195"></a>

## FDetailLayoutBuilderImpl::GetDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 31 · prototype

```
TSharedPtr<const IDetailsView> FDetailLayoutBuilderImpl::GetDetailsViewSharedPtr() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078174)

Комментарий исходника

```
IDetailLayoutBuilder Interface
```

<a id="sym-1078196"></a>

## FDetailLayoutBuilderImpl::GetObjectsBeingCustomized

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 32 · prototype

```
void FDetailLayoutBuilderImpl::GetObjectsBeingCustomized(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078175)

<a id="sym-1078197"></a>

## FDetailLayoutBuilderImpl::GetStructsBeingCustomized

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 33 · prototype

```
void FDetailLayoutBuilderImpl::GetStructsBeingCustomized(TArray<TSharedPtr<FStructOnScope>> & OutStructs) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078176)

<a id="sym-1078198"></a>

## FDetailLayoutBuilderImpl::EditCategory

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 34 · prototype

```
IDetailCategoryBuilder & FDetailLayoutBuilderImpl::EditCategory(FName CategoryName,const FText & NewLocalizedDisplayName=FText::GetEmpty (),ECategoryPriority::Type CategoryType=ECategoryPriority::Default)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078131)

<a id="sym-1078199"></a>

## FDetailLayoutBuilderImpl::EditCategoryAllowNone

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 35 · prototype

```
IDetailCategoryBuilder & FDetailLayoutBuilderImpl::EditCategoryAllowNone(FName CategoryName,const FText & NewLocalizedDisplayName=FText::GetEmpty (),ECategoryPriority::Type CategoryType=ECategoryPriority::Default)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078132)

<a id="sym-1078200"></a>

## FDetailLayoutBuilderImpl::GetCategoryNames

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 36 · prototype

```
void FDetailLayoutBuilderImpl::GetCategoryNames(TArray<FName> & OutCategoryNames) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078133)

<a id="sym-1078201"></a>

## FDetailLayoutBuilderImpl::AddPropertyToCategory

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 37 · prototype

```
IDetailPropertyRow & FDetailLayoutBuilderImpl::AddPropertyToCategory(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078134)

<a id="sym-1078202"></a>

## FDetailLayoutBuilderImpl::AddCustomRowToCategory

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 38 · prototype

```
FDetailWidgetRow & FDetailLayoutBuilderImpl::AddCustomRowToCategory(TSharedPtr<IPropertyHandle> InPropertyHandle,const FText & InCustomSearchString,bool bForAdvanced=false)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078135)

<a id="sym-1078203"></a>

## FDetailLayoutBuilderImpl::AddObjectPropertyData

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 39 · prototype

```
TSharedPtr<IPropertyHandle> FDetailLayoutBuilderImpl::AddObjectPropertyData(TConstArrayView<UObject * > Objects,FName PropertyName)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078136)

<a id="sym-1078204"></a>

## FDetailLayoutBuilderImpl::AddStructurePropertyData

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 40 · prototype

```
TSharedPtr<IPropertyHandle> FDetailLayoutBuilderImpl::AddStructurePropertyData(const TSharedPtr<FStructOnScope> & StructData,FName PropertyName)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078137)

<a id="sym-1078205"></a>

## FDetailLayoutBuilderImpl::EditDefaultProperty

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 41 · prototype

```
IDetailPropertyRow * FDetailLayoutBuilderImpl::EditDefaultProperty(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078138)

<a id="sym-1078206"></a>

## FDetailLayoutBuilderImpl::EditPropertyFromRoot

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 42 · prototype

```
IDetailPropertyRow * FDetailLayoutBuilderImpl::EditPropertyFromRoot(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078139)

<a id="sym-1078207"></a>

## FDetailLayoutBuilderImpl::DoesCategoryHaveGeneratedChildren

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 43 · prototype

```
bool FDetailLayoutBuilderImpl::DoesCategoryHaveGeneratedChildren(FName CategoryName)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078140)

<a id="sym-1078208"></a>

## FDetailLayoutBuilderImpl::GetProperty

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 44 · prototype

```
TSharedRef<IPropertyHandle> FDetailLayoutBuilderImpl::GetProperty(const FName PropertyPath,const UStruct * ClassOutermost,FName InInstanceName) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078141)

<a id="sym-1078209"></a>

## FDetailLayoutBuilderImpl::GetTopLevelProperty

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 45 · prototype

```
FName FDetailLayoutBuilderImpl::GetTopLevelProperty()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078142)

<a id="sym-1078210"></a>

## FDetailLayoutBuilderImpl::HideProperty

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 46 · prototype

```
void FDetailLayoutBuilderImpl::HideProperty(const TSharedPtr<IPropertyHandle> Property)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078143)

<a id="sym-1078211"></a>

## FDetailLayoutBuilderImpl::HideProperty

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 47 · prototype

```
void FDetailLayoutBuilderImpl::HideProperty(FName PropertyPath,const UStruct * ClassOutermost=NULL,FName InstanceName=NAME_None)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078144)

<a id="sym-1078212"></a>

## FDetailLayoutBuilderImpl::ForceRefreshDetails

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 48 · prototype

```
void FDetailLayoutBuilderImpl::ForceRefreshDetails()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078145)

<a id="sym-1078213"></a>

## FDetailLayoutBuilderImpl::GetThumbnailPool

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 49 · prototype

```
TSharedPtr<FAssetThumbnailPool> FDetailLayoutBuilderImpl::GetThumbnailPool() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078170)

<a id="sym-1078214"></a>

## FDetailLayoutBuilderImpl::IsPropertyVisible

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 50 · prototype

```
bool FDetailLayoutBuilderImpl::IsPropertyVisible(TSharedRef<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078171)

<a id="sym-1078215"></a>

## FDetailLayoutBuilderImpl::IsPropertyVisible

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 51 · prototype

```
bool FDetailLayoutBuilderImpl::IsPropertyVisible(const struct FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078172)

<a id="sym-1078216"></a>

## FDetailLayoutBuilderImpl::HideCategory

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 52 · prototype

```
void FDetailLayoutBuilderImpl::HideCategory(FName CategoryName)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078173)

<a id="sym-1078217"></a>

## FDetailLayoutBuilderImpl::GetPropertyUtilities

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 53 · prototype

```
TSharedRef<IPropertyUtilities> FDetailLayoutBuilderImpl::GetPropertyUtilities() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078177)

<a id="sym-1078218"></a>

## FDetailLayoutBuilderImpl::GetBaseClass

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 54 · prototype

```
UClass * FDetailLayoutBuilderImpl::GetBaseClass() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078178)

<a id="sym-1078219"></a>

## FDetailLayoutBuilderImpl::GetSelectedObjects

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 55 · prototype

```
const TArray<TWeakObjectPtr<UObject>> & FDetailLayoutBuilderImpl::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078179)

<a id="sym-1078220"></a>

## FDetailLayoutBuilderImpl::HasClassDefaultObject

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 56 · prototype

```
bool FDetailLayoutBuilderImpl::HasClassDefaultObject() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078180)

<a id="sym-1078221"></a>

## FDetailLayoutBuilderImpl::RegisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 57 · prototype

```
void FDetailLayoutBuilderImpl::RegisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate,TSharedPtr<IPropertyTypeIdentifier> Identifier=nullptr)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078188)

<a id="sym-1078222"></a>

## FDetailLayoutBuilderImpl::SortCategories

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 58 · prototype

```
void FDetailLayoutBuilderImpl::SortCategories(const FOnCategorySortOrderFunction & SortFunction)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078189)

<a id="sym-1078223"></a>

## FDetailLayoutBuilderImpl::SetPropertyGenerationAllowListPaths

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 59 · prototype

```
void FDetailLayoutBuilderImpl::SetPropertyGenerationAllowListPaths(const TSet<FString> & InPropertyGenerationAllowListPaths)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078190)

<a id="sym-1078224"></a>

## FDetailLayoutBuilderImpl::IsPropertyPathAllowed

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 60 · prototype

```
bool FDetailLayoutBuilderImpl::IsPropertyPathAllowed(const FString & InPath) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078191)

<a id="sym-1078225"></a>

## FDetailLayoutBuilderImpl::DisableInstancedReference

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 61 · prototype

```
void FDetailLayoutBuilderImpl::DisableInstancedReference(TSharedRef<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078192)

<a id="sym-1078226"></a>

## FDetailLayoutBuilderImpl::AddEmptyCategoryIfNeeded

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 71 · prototype

```
bool FDetailLayoutBuilderImpl::AddEmptyCategoryIfNeeded(TSharedPtr<FComplexPropertyNode> Node)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078193)

Комментарий исходника

```
Creates an empty category row if there currently are no categories and one is required for the
@code TSharedPtr<FComplexPropertyNode> @endcode Node

@param Node The @code TSharedPtr<FComplexPropertyNode> @endcode that we will add an empty category for, if needed

@return true if an empty/stub category was added, else it returns false
```

<a id="sym-1078227"></a>

## FDetailLayoutBuilderImpl::DefaultCategory

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 78 · prototype

```
FDetailCategoryImpl & FDetailLayoutBuilderImpl::DefaultCategory(FName CategoryName)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078146)

Комментарий исходника

```
Creates a default category. The SDetails view will generate widgets in default categories

@param CategoryName	The name of the category to create
```

<a id="sym-1078228"></a>

## FDetailLayoutBuilderImpl::GetSubCategoryImpl

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 83 · prototype

```
TSharedPtr<FDetailCategoryImpl> FDetailLayoutBuilderImpl::GetSubCategoryImpl(FName CategoryName) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078147)

Комментарий исходника

```
Find a subcategory with the given name, if it exists
```

<a id="sym-1078229"></a>

## FDetailLayoutBuilderImpl::HasCategory

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 88 · prototype

```
bool FDetailLayoutBuilderImpl::HasCategory(FName CategoryName) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078148)

Комментарий исходника

```
@returns true if a category with the given name exists
```

<a id="sym-1078230"></a>

## FDetailLayoutBuilderImpl::GenerateDetailLayout

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 93 · prototype

```
void FDetailLayoutBuilderImpl::GenerateDetailLayout()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078150)

Комментарий исходника

```
Generates the layout for this detail builder
```

<a id="sym-1078231"></a>

## FDetailLayoutBuilderImpl::FilterDetailLayout

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 98 · prototype

```
void FDetailLayoutBuilderImpl::FilterDetailLayout(const FDetailFilter & InFilter)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078152)

Комментарий исходника

```
Filters the layout based on the passed in filter
```

<a id="sym-1078232"></a>

## FDetailLayoutBuilderImpl::SetCurrentCustomizationClass

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 107 · prototype

```
void FDetailLayoutBuilderImpl::SetCurrentCustomizationClass(UStruct * CurrentClass,FName VariableName)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078153)

Комментарий исходника

```
Sets the current class being asked for customization
Used for looking up properties if a class is not provided

@param CurrentClass	The current class being customized
@param VariableName The variable name of the class being customized (used for inner classes/structs where there can be multiple instances of them)
```

<a id="sym-1078233"></a>

## FDetailLayoutBuilderImpl::GetCurrentCustomizationVariableName

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 110 · function

```
FName FDetailLayoutBuilderImpl::GetCurrentCustomizationVariableName() const
```

AST · строки 110–110

```
110 Возвращает CurrentCustomizationVariableName
```

<a id="sym-1078234"></a>

## FDetailLayoutBuilderImpl::GetPropertyNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 119 · prototype

```
TSharedPtr<FPropertyNode> FDetailLayoutBuilderImpl::GetPropertyNode(FName PropertyPath,const UStruct * ClassOutermost,FName InstanceName) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078154)

Комментарий исходника

```
Finds a property node for the current property

@param PropertyPath	The path to the property
@param ClassOutermost	The outer class of the property
@return The found property node
```

<a id="sym-1078235"></a>

## FDetailLayoutBuilderImpl::GetPropertyNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 126 · prototype

```
TSharedPtr<FPropertyNode> FDetailLayoutBuilderImpl::GetPropertyNode(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078157)

Комментарий исходника

```
Gets the property node from the provided handle

@param PropertyHandle	The property handle to get the node from
```

<a id="sym-1078236"></a>

## FDetailLayoutBuilderImpl::SetCustomProperty

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 133 · prototype

```
void FDetailLayoutBuilderImpl::SetCustomProperty(const TSharedPtr<FPropertyNode> & PropertyNode)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078181)

Комментарий исходника

```
Marks a property as customized

@param PropertyNode	The property node to mark as customized
```

<a id="sym-1078237"></a>

## FDetailLayoutBuilderImpl::GetFilteredRootTreeNodes

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 138 · function

```
FDetailNodeList & FDetailLayoutBuilderImpl::GetFilteredRootTreeNodes()
```

Границы Ctags · строки 138–138

```
138 Возвращает FilteredRootTreeNodes
```

<a id="sym-1078238"></a>

## FDetailLayoutBuilderImpl::GetAllRootTreeNodes

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 143 · function

```
FDetailNodeList & FDetailLayoutBuilderImpl::GetAllRootTreeNodes()
```

Границы Ctags · строки 143–143

```
143 Возвращает AllRootTreeNodes
```

<a id="sym-1078239"></a>

## FDetailLayoutBuilderImpl::HasDetails

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 148 · function

```
bool FDetailLayoutBuilderImpl::HasDetails() const
```

AST · строки 148–148

```
148 Возвращает AllRootTreeNodes.Num() > 0
```

<a id="sym-1078240"></a>

## FDetailLayoutBuilderImpl::Tick

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 153 · prototype

```
void FDetailLayoutBuilderImpl::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078182)

Комментарий исходника

```
Ticks tickable nodes (if any)
```

<a id="sym-1078241"></a>

## FDetailLayoutBuilderImpl::AddTickableNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 160 · prototype

```
void FDetailLayoutBuilderImpl::AddTickableNode(FDetailTreeNode & TickableNode)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078184)

Комментарий исходника

```
Adds a node that should be ticked each frame

@param TickableNode	The node to tick
```

<a id="sym-1078242"></a>

## FDetailLayoutBuilderImpl::RemoveTickableNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 167 · prototype

```
void FDetailLayoutBuilderImpl::RemoveTickableNode(FDetailTreeNode & TickableNode)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078185)

Комментарий исходника

```
Removes a node that should no longer be ticked each frame

@param TickableNode	The node to remove
```

<a id="sym-1078243"></a>

## FDetailLayoutBuilderImpl::GetCurrentFilter

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 172 · function

```
const FDetailFilter & FDetailLayoutBuilderImpl::GetCurrentFilter() const
```

Границы Ctags · строки 172–172

```
172 Возвращает CurrentFilter
```

<a id="sym-1078244"></a>

## FDetailLayoutBuilderImpl::SaveExpansionState

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 180 · prototype

```
void FDetailLayoutBuilderImpl::SaveExpansionState(const FString & NodePath,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078186)

Комментарий исходника

```
Saves the expansion state of a tree node

@param NodePath	The path to the detail node to save
@param bIsExpanded	true if the node is expanded, false otherwise
```

<a id="sym-1078245"></a>

## FDetailLayoutBuilderImpl::GetSavedExpansionState

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 188 · prototype

```
bool FDetailLayoutBuilderImpl::GetSavedExpansionState(const FString & NodePath) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078187)

Комментарий исходника

```
Gets the saved expansion state of a tree node in this category

@param NodePath	The path to the detail node to get
@return true if the node should be expanded, false otherwise
```

<a id="sym-1078246"></a>

## FDetailLayoutBuilderImpl::GetPropertyHandle

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 195 · prototype

```
TSharedRef<IPropertyHandle> FDetailLayoutBuilderImpl::GetPropertyHandle(TSharedPtr<FPropertyNode> PropertyNodePtr) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078159)

Комментарий исходника

```
Makes a property handle from a property node

@param PropertyNodePtr	The property node to make a handle for.
```

<a id="sym-1078247"></a>

## FDetailLayoutBuilderImpl::AddExternalRootPropertyNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 202 · prototype

```
void FDetailLayoutBuilderImpl::AddExternalRootPropertyNode(TSharedRef<FComplexPropertyNode> InExternalRootNode)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078160)

Комментарий исходника

```
Adds an external property root node to the list of root nodes that the details new needs to manage

@param InExternalRootNode		The node to add
```

<a id="sym-1078248"></a>

## FDetailLayoutBuilderImpl::RemoveExternalRootPropertyNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 209 · prototype

```
void FDetailLayoutBuilderImpl::RemoveExternalRootPropertyNode(TSharedRef<FComplexPropertyNode> InExternalRootNode)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078161)

Комментарий исходника

```
Removes an external property root node to the list of root nodes that the details new needs to manage

@param InExternalRootNode		The node to remove
```

<a id="sym-1078249"></a>

## FDetailLayoutBuilderImpl::ClearExternalRootPropertyNodes

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 211 · prototype

```
void FDetailLayoutBuilderImpl::ClearExternalRootPropertyNodes()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078163)

<a id="sym-1078250"></a>

## FDetailLayoutBuilderImpl::GetDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 214 · function

```
TSharedPtr<IDetailsView> FDetailLayoutBuilderImpl::GetDetailsViewSharedPtr()
```

Возвращает результат DetailsView.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает DetailsView.Pin()
```

<a id="sym-1078251"></a>

## FDetailLayoutBuilderImpl::GetRootNode

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 216 · function

```
TSharedPtr<FComplexPropertyNode> FDetailLayoutBuilderImpl::GetRootNode() const
```

Возвращает результат RootNode.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает RootNode.Pin()
```

<a id="sym-1078252"></a>

## FDetailLayoutBuilderImpl::GetExternalRootPropertyNodes

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 218 · function

```
FRootPropertyNodeList & FDetailLayoutBuilderImpl::GetExternalRootPropertyNodes()
```

Границы Ctags · строки 218–218

```
218 Возвращает ExternalRootPropertyNodes
```

<a id="sym-1078253"></a>

## FDetailLayoutBuilderImpl::IsLayoutForExternalRoot

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 221 · function

```
bool FDetailLayoutBuilderImpl::IsLayoutForExternalRoot() const
```

AST · строки 221–221

```
221 Возвращает bLayoutForExternalRoot
```

<a id="sym-1078254"></a>

## FDetailLayoutBuilderImpl::AddNodeVisibilityChangedHandler

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 224 · prototype

```
FDelegateHandle FDetailLayoutBuilderImpl::AddNodeVisibilityChangedHandler(FSimpleMulticastDelegate::FDelegate InOnNodeVisibilityChanged)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078164)

Комментарий исходника

```
Adds a handler for when a node this builder owns has had a forced visibility change.
```

<a id="sym-1078255"></a>

## FDetailLayoutBuilderImpl::RemoveNodeVisibilityChangedHandler

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 227 · prototype

```
void FDetailLayoutBuilderImpl::RemoveNodeVisibilityChangedHandler(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078165)

Комментарий исходника

```
Removes a handler for when a node this builder owns has had a forced visibility change.
```

<a id="sym-1078256"></a>

## FDetailLayoutBuilderImpl::NotifyNodeVisibilityChanged

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 230 · prototype

```
void FDetailLayoutBuilderImpl::NotifyNodeVisibilityChanged()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078166)

Комментарий исходника

```
Notifies this detail layout builder that a node it owns had it's visibility forcibly changed.
```

<a id="sym-1078257"></a>

## FDetailLayoutBuilderImpl::GetPropertyGenerationUtilities

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 233 · prototype

```
IPropertyGenerationUtilities & FDetailLayoutBuilderImpl::GetPropertyGenerationUtilities() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078167)

Комментарий исходника

```
Gets internal utilities for generating property layouts.
```

<a id="sym-1078258"></a>

## FDetailLayoutBuilderImpl::GetInstancedPropertyTypeLayoutMap

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 236 · prototype

```
FCustomPropertyTypeLayoutMap FDetailLayoutBuilderImpl::GetInstancedPropertyTypeLayoutMap() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078168)

Комментарий исходника

```
Combines the type layout map from our PropertyGenerationUtilities object, with the local InstancePropertyTypeExtensions map - which provides instance based customizations/overrides.
```

<a id="sym-1078259"></a>

## FDetailLayoutBuilderImpl::RefreshNodeVisbility

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 238 · prototype

```
void FDetailLayoutBuilderImpl::RefreshNodeVisbility()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078169)

<a id="sym-1078260"></a>

## FDetailLayoutBuilderImpl::GetPropertyNodeInternal

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 249 · prototype

```
TSharedPtr<FPropertyNode> FDetailLayoutBuilderImpl::GetPropertyNodeInternal(FName PropertyPath,const UStruct * ClassOutermost,FName InstanceName) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078158)

Комментарий исходника

```
Finds a property node for the current property by searching in a fast lookup map or a path search if required

@param PropertyPath	The path to the property
@param ClassOutermost	The outer class of the property
@param bMarkPropertyAsCustomized	Whether or not to mark the property as customized so it does not appear in the default layout
@return The found property node
```

<a id="sym-1078261"></a>

## FDetailLayoutBuilderImpl::BuildCategories

Source/Editor/PropertyEditor/Private/DetailLayoutBuilderImpl.h, строка 254 · prototype

```
void FDetailLayoutBuilderImpl::BuildCategories(const FCategoryMap & CategoryMap,TArray<TSharedRef<FDetailCategoryImpl>> & OutSimpleCategories,TArray<TSharedRef<FDetailCategoryImpl>> & OutAdvancedCategories)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078149)

Комментарий исходника

```
Builds a list of simple and advanced categories that should be displayed
```

<a id="sym-1078262"></a>

## DetailLayoutHelpers::UpdateSinglePropertyMapRecursive

Source/Editor/PropertyEditor/Private/DetailLayoutHelpers.cpp, строка 17 · function

```
void DetailLayoutHelpers::UpdateSinglePropertyMapRecursive(FPropertyNode & InNode,FName CurCategory,FComplexPropertyNode * CurObjectNode,FUpdatePropertyMapArgs & InUpdateArgs)
```

AST · строки 17–210

```
19 Объявляет — FDetailLayoutData& LayoutData = *InUpdateArgs.LayoutData;
20 Объявляет — FDetailLayoutBuilderImpl& DetailLayout = *LayoutData.DetailLayout;
22 Объявляет — const FStructProperty* ParentStructProp = CastField<FStructProperty>(InNode.GetProperty());
23 Цикл — for (int32 ChildIndex = 0; ChildIndex < InNode.GetNumChildNodes(); ++ChildIndex)
26   Объявляет — bool LocalUpdateFavoriteSystemOnly = InUpdateArgs.bUpdateFavoriteSystemOnly;
28   Объявляет — FUpdatePropertyMapArgs ChildArgs = InUpdateArgs;
29   Записывает в ChildArgs.bUpdateFavoriteSystemOnly значение LocalUpdateFavoriteSystemOnly
31   Объявляет — TSharedPtr<FPropertyNode> ChildNodePtr = InNode.GetChildNode(ChildIndex);
32   Объявляет — FPropertyNode& ChildNode = *ChildNodePtr;
33   Объявляет — FProperty* Property = ChildNode.GetProperty();
35   Если (FObjectPropertyNode* ObjNode = ChildNode.AsObjectNode())
39     Вызывает UpdateSinglePropertyMapRecursive(ChildNode, CurCategory, ObjNode, ChildArgs)
41   Иначе
41     Если (FCategoryPropertyNode* CategoryNode = ChildNode.AsCategoryNode())
43       Если (!LocalUpdateFavoriteSystemOnly)
45         Объявляет — FName InstanceName = NAME_None;
46         Объявляет — FName CategoryName = CurCategory;
47         Объявляет — FString CategoryDelimiterString;
48         Вызывает CategoryDelimiterString.AppendChar(FPropertyNodeConstants::CategoryDelimiterChar)
49         Если (CurCategory != NAME_None && CategoryNode->GetCategoryName().ToString().Contains(CategoryDelimiterString))
52           Объявляет — FDetailCategoryImpl& CategoryImpl = DetailLayout.DefaultCategory(CategoryName);
53           Вызывает CategoryImpl.AddPropertyNode(ChildNodePtr.ToSharedRef(), InstanceName)
58       Вызывает UpdateSinglePropertyMapRecursive(ChildNode, CategoryNode->GetCategoryName(), CurObjectNode, ChildArgs)
60     Иначе
63       Объявляет — bool bVisibleByDefault = PropertyEditorHelpers::IsVisibleStandaloneProperty(ChildNode, InNode);
66       Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
67       Объявляет — const bool bIsStruct = StructProperty != NULL;
69       Объявляет — static FName ShowOnlyInners("ShowOnlyInnerProperties");
71       Объявляет — bool bIsCustomizedStruct = false;
72       Объявляет — bool bIsChildOfCustomizedStruct = false;
74       Объявляет — const UStruct* Struct = StructProperty ? StructProperty->Struct.Get() : NULL;
75       Объявляет — const UStruct* ParentStruct = ParentStructProp ? ParentStructProp->Struct.Get() : NULL;
76       Если (Struct || ParentStruct)
78         Объявляет — FPropertyEditorModule& ParentPlugin = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
79         Если (Struct)
81           Записывает в bIsCustomizedStruct значение ParentPlugin.IsCustomizedStruct(Struct, *InUpdateArgs.InstancedPropertyTypeToDetailLayoutMap)
84         Если (ParentStruct)
86           Записывает в bIsChildOfCustomizedStruct значение ParentPlugin.IsCustomizedStruct(ParentStruct, *InUpdateArgs.InstancedPropertyTypeToDetailLayoutMap)
92       Объявляет — const bool bPushOutStructProps = bIsStruct && !bIsCustomizedStruct && Property->HasMetaData(ShowOnlyInners);
95       Объявляет — const bool bIsEditInlineNew = ChildNode.HasNodeFlags(EPropertyNodeFlags::ShowInnerObjectProperties) || SPropertyEditorEditInline::Supports(&ChildNode, ChildNode.GetArrayIndex());
98       Объявляет — const bool bIsChildOfContainer = PropertyEditorHelpers::IsChildOfArray(ChildNode) || PropertyEditorHelpers::IsChildOfSet(ChildNode) || PropertyEditorHelpers::IsChildOfMap(ChildNode) || PropertyEditorHelpers::IsChildOfOption(ChildNode);
101       Обновляет bVisibleByDefault операцией |= с bIsEditInlineNew
104       Обновляет bVisibleByDefault операцией &= с !bIsChildOfContainer
107       Если (!bIsChildOfCustomizedStruct && !LocalUpdateFavoriteSystemOnly)
110         Вызывает LayoutData.ClassesWithProperties.Add(Property->GetOwnerStruct())
114       Объявляет — FName InstanceName = NAME_None;
115       Если (CurObjectNode && CurObjectNode->GetParentNode())
117         Записывает в InstanceName значение CurObjectNode->GetParentNode()->GetProperty()->GetFName()
119       Иначе
119         Если (ParentStructProp)
121           Записывает в InstanceName значение ParentStructProp->GetFName()
125       Если (!bIsChildOfCustomizedStruct && !bIsChildOfContainer && !LocalUpdateFavoriteSystemOnly)
128         Объявляет — FClassInstanceToPropertyMap& ClassInstanceMap = LayoutData.ClassToPropertyMap.FindOrAdd(Property->GetOwnerStruct()->GetFName());
130         Объявляет — FPropertyNodeMap& PropertyNodeMap = ClassInstanceMap.FindOrAdd(InstanceName);
132         Если (!PropertyNodeMap.ParentProperty)
134           Записывает в PropertyNodeMap.ParentProperty значение CurObjectNode
136         Иначе
138           Вызывает ensure(PropertyNodeMap.ParentProperty == CurObjectNode)
141         Вызывает checkSlow(!PropertyNodeMap.Contains(Property->GetFName()))
143         Вызывает PropertyNodeMap.Add(Property->GetFName(), ChildNodePtr)
146       Если (bVisibleByDefault && !bPushOutStructProps)
148         Объявляет — FName CategoryName = CurCategory;
151         Объявляет — FName PropertyCategoryName = FObjectEditorUtils::GetCategoryFName(Property);
152         Если (!ParentStructProp || (PropertyCategoryName != ParentStructProp->Struct->GetFName()))
154           Записывает в CategoryName значение PropertyCategoryName
157         Если (!LocalUpdateFavoriteSystemOnly)
160           Объявляет — FDetailCategoryImpl& CategoryImpl = DetailLayout.DefaultCategory(CategoryName);
161           Вызывает CategoryImpl.AddPropertyNode(ChildNodePtr.ToSharedRef(), InstanceName)
164         Если (InUpdateArgs.bEnableFavoriteSystem)
166           Если (ChildNodePtr->IsFavorite())
169             Объявляет — static const FName FavoritesCategoryName(TEXT("Favorites"));
170             Объявляет — FDetailCategoryImpl& FavoritesCategory = DetailLayout.DefaultCategory(FavoritesCategoryName);
172             Если (LocalUpdateFavoriteSystemOnly)
175               Объявляет — FDetailLayoutCustomization ParentTmpCustomization;
176               Записывает в ParentTmpCustomization.PropertyRow значение MakeShared<FDetailPropertyRow>(InNode.AsShared(), FavoritesCategory.AsShared())
177               Если (ParentTmpCustomization.PropertyRow->GetPropertyEditor()->IsPropertyEditingEnabled() == false)
179                 Вызывает ChildNode.SetNodeFlags(EPropertyNodeFlags::IsReadOnly, true)
184             Вызывает FavoritesCategory.AddPropertyNode(ChildNodePtr.ToSharedRef(), CurCategory)
187           Если (bIsStruct)
189             Записывает в LocalUpdateFavoriteSystemOnly значение true
192           Записывает в ChildArgs.bUpdateFavoriteSystemOnly значение LocalUpdateFavoriteSystemOnly
196       Объявляет — bool bRecurseIntoChildren = !bIsChildOfCustomizedStruct // Don't recurse into built in struct children, we already know what they are and how to display them
					&& !bIsCustomizedStruct // Don't recurse into customized structs && !bIsChildOfContainer // Don't recurse into containers, the children are drawn by the container property parent && !bIsEditInlineNew // Edit inline new children are not supported for customization yet && (!bIsStruct || bPushOutStructProps);
203       Если (bRecurseIntoChildren || LocalUpdateFavoriteSystemOnly)
206         Вызывает UpdateSinglePropertyMapRecursive(ChildNode, CurCategory, CurObjectNode, ChildArgs)
```

<a id="sym-1078263"></a>

## DetailLayoutHelpers::QueryLayoutForClass

Source/Editor/PropertyEditor/Private/DetailLayoutHelpers.cpp, строка 212 · function

```
void DetailLayoutHelpers::QueryLayoutForClass(FDetailLayoutData & LayoutData,UStruct * Class,const FCustomDetailLayoutMap & InstancedDetailLayoutMap)
```

AST · строки 212–239

```
214 Вызывает LayoutData.DetailLayout->SetCurrentCustomizationClass(Class, NAME_None)
216 Объявляет — FPropertyEditorModule& ParentPlugin = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
217 Объявляет — const FCustomDetailLayoutNameMap& GlobalCustomLayoutNameMap = ParentPlugin.GetClassNameToDetailLayoutNameMap();
220 Объявляет — const FDetailLayoutCallback* Callback = InstancedDetailLayoutMap.Find(Class);
222 Если (!Callback)
225   Записывает в Callback значение GlobalCustomLayoutNameMap.Find(Class->GetFName())
228 Если (Callback && Callback->DetailLayoutDelegate.IsBound())
231   Объявляет — TSharedRef<IDetailCustomization> CustomizationInstance = Callback->DetailLayoutDelegate.Execute();
234   Вызывает CustomizationInstance->CustomizeDetails(LayoutData.DetailLayout)
237   Вызывает LayoutData.CustomizationClassInstances.Add(CustomizationInstance)
```

<a id="sym-1078264"></a>

## DetailLayoutHelpers::QueryCustomDetailLayout

Source/Editor/PropertyEditor/Private/DetailLayoutHelpers.cpp, строка 242 · function

```
void DetailLayoutHelpers::QueryCustomDetailLayout(FDetailLayoutData & LayoutData,const FCustomDetailLayoutMap & InstancedDetailLayoutMap,const FOnGetDetailCustomizationInstance & GenericLayoutDelegate)
```

AST с фрагментами · строки 242–394

```
244 Объявляет — FPropertyEditorModule& ParentPlugin = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
247 Объявляет — const FCustomDetailLayoutNameMap& GlobalCustomLayoutNameMap = ParentPlugin.GetClassNameToDetailLayoutNameMap();
249 Объявляет — UStruct* BaseStruct = LayoutData.DetailLayout->GetRootNode()->GetBaseStructure();
251 Вызывает LayoutData.CustomizationClassInstances.Empty()
254 Если (GenericLayoutDelegate.IsBound())
257   Объявляет — TSharedRef<IDetailCustomization> CustomizationInstance = GenericLayoutDelegate.Execute();
260   Вызывает CustomizationInstance->CustomizeDetails(LayoutData.DetailLayout)
263   Вызывает LayoutData.CustomizationClassInstances.Add(CustomizationInstance)
268 Операция — struct FCompareFDetailLayoutCallback { FORCEINLINE bool operator()(const FDetailLayoutCallback& A, const FDetailLayoutCallback& B) const { return A.Order < B.Order; } }
276 Объявляет — TMap< TWeakObjectPtr<UStruct>, const FDetailLayoutCallback*> FinalCallbackMap;
278 Цикл — for (auto ClassIt = LayoutData.ClassesWithProperties.CreateConstIterator(); ClassIt; ++ClassIt)
281   Объявляет — UClass* Class = Cast<UClass>(ClassIt->Get());
282   Если (!Class)
284     Переходит к следующей итерации — continue;
288   Объявляет — const FDetailLayoutCallback* Callback = InstancedDetailLayoutMap.Find(Class);
290   Если (!Callback)
293     Записывает в Callback значение GlobalCustomLayoutNameMap.Find(Class->GetFName())
296   Если (Callback)
298     Вызывает FinalCallbackMap.Add(Class, Callback)
302 Вызывает FinalCallbackMap.ValueSort(FCompareFDetailLayoutCallback())
304 Объявляет — TSet<UStruct*> QueriedClasses;
306 Если (FinalCallbackMap.Num() > 0)
309   Цикл — for (auto LayoutIt(FinalCallbackMap.CreateConstIterator()); LayoutIt; ++LayoutIt)
311     Объявляет — const TWeakObjectPtr<UStruct> WeakClass = LayoutIt.Key();
313     Если (WeakClass.IsValid())
315       Объявляет — UStruct* Class = WeakClass.Get();
317       Объявляет — TSet<FName> ProcessedClasses;
318       Объявляет — bool bHasItemsToProcess = true;
319       Цикл с условием — while (bHasItemsToProcess)
321         Записывает в bHasItemsToProcess значение false
324         Объявляет — FClassInstanceToPropertyMap InstancedPropertyMapCopy = LayoutData.ClassToPropertyMap.FindChecked(Class->GetFName());
327         Объявляет — const int32 InitialCount = InstancedPropertyMapCopy.Num();
328         Цикл — for (FClassInstanceToPropertyMap::TIterator InstanceIt(InstancedPropertyMapCopy); InstanceIt; ++InstanceIt)
331           Объявляет — const FName Key = InstanceIt.Key();
332           Если (ProcessedClasses.Contains(Key))
334             Переходит к следующей итерации — continue;
336           Вызывает ProcessedClasses.Add(Key)
338           Вызывает LayoutData.DetailLayout->SetCurrentCustomizationClass(Class, Key)
340           Объявляет — const FOnGetDetailCustomizationInstance& DetailDelegate = LayoutIt.Value()->DetailLayoutDelegate;
342           Если (DetailDelegate.IsBound())
344             Вызывает QueriedClasses.Add(Class)
347             Объявляет — TSharedRef<IDetailCustomization> CustomizationInstance = DetailDelegate.Execute();
350             Вызывает CustomizationInstance->CustomizeDetails(LayoutData.DetailLayout)
353             Вызывает LayoutData.CustomizationClassInstances.Add(CustomizationInstance)
358         Объявляет — const int32 NewCount = LayoutData.ClassToPropertyMap.FindChecked(Class->GetFName()).Num();
359         Если (NewCount > InitialCount)
361           Записывает в bHasItemsToProcess значение true
369 Объявляет — TSet<UStruct*> ParentClassesToQuery;
370 Если (BaseStruct && !QueriedClasses.Contains(BaseStruct))
372   Вызывает ParentClassesToQuery.Add(BaseStruct)
373   Вызывает LayoutData.ClassesWithProperties.Add(BaseStruct)
378 Цикл — for (auto QueriedClassIt = LayoutData.ClassesWithProperties.CreateConstIterator(); QueriedClassIt; ++QueriedClassIt)
380   Объявляет — UStruct* ParentStruct = (*QueriedClassIt)->GetSuperStruct();
382   Цикл с условием — while (ParentStruct && ParentStruct->IsA(UClass::StaticClass()) && !QueriedClasses.Contains(ParentStruct) && !LayoutData.ClassesWithProperties.Contains(ParentStruct))
384     Вызывает ParentClassesToQuery.Add(ParentStruct)
385     Записывает в ParentStruct значение ParentStruct->GetSuperStruct()
390 Цикл — for (auto ParentIt = ParentClassesToQuery.CreateConstIterator(); ParentIt; ++ParentIt)
392   Вызывает QueryLayoutForClass(LayoutData, *ParentIt, InstancedDetailLayoutMap)
```

<a id="sym-1078265"></a>

## DetailLayoutHelpers::QueryCustomDetailLayout::FCompareFDetailLayoutCallback::operator ()

Source/Editor/PropertyEditor/Private/DetailLayoutHelpers.cpp, строка 270 · function

```
bool DetailLayoutHelpers::QueryCustomDetailLayout::FCompareFDetailLayoutCallback::operator ()(const FDetailLayoutCallback & A,const FDetailLayoutCallback & B) const
```

Результат определяет оператор < для левого операнда A.Order и правого операнда B.Order.

AST · строки 270–273

```
272 Возвращает A.Order < B.Order
```

<a id="sym-1078266"></a>

## DetailLayoutHelpers::UpdateSinglePropertyMapRecursive

Source/Editor/PropertyEditor/Private/DetailLayoutHelpers.h, строка 28 · prototype

```
void DetailLayoutHelpers::UpdateSinglePropertyMapRecursive(FPropertyNode & InNode,FName CurCategory,FComplexPropertyNode * CurObjectNode,FUpdatePropertyMapArgs & InUpdateArgs)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078262)

Комментарий исходника

```
Recursively updates children of property nodes. Generates default layout for properties

@param InNode	The parent node to get children from
@param The detail layout builder that will be used for customization of this property map
@param CurCategory The current category name
```

<a id="sym-1078267"></a>

## DetailLayoutHelpers::QueryCustomDetailLayout

Source/Editor/PropertyEditor/Private/DetailLayoutHelpers.h, строка 33 · prototype

```
void DetailLayoutHelpers::QueryCustomDetailLayout(FDetailLayoutData & LayoutData,const FCustomDetailLayoutMap & InstancedDetailLayoutMap,const FOnGetDetailCustomizationInstance & GenericLayoutDelegate)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078264)

Комментарий исходника

```
Calls a delegate for each registered class that has properties visible to get any custom detail layouts
```

<a id="sym-1078268"></a>

## SDetailMultiTopLevelObjectTableRow::Construct

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 10 · function

```
void SDetailMultiTopLevelObjectTableRow::Construct(const FArguments & InArgs,TSharedRef<FDetailTreeNode> InOwnerTreeNode,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 10–22

```
12 Записывает в OwnerTreeNode значение InOwnerTreeNode
13 Записывает в ExpansionArrowUsage значение InArgs._ExpansionArrowUsage
14 Записывает в OwnerTableViewWeak значение InOwnerTableView
16 Вызывает STableRow< TSharedPtr< FDetailTreeNode > >::ConstructInternal( STableRow::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false), InOwnerTableView )
```

<a id="sym-1078269"></a>

## SDetailMultiTopLevelObjectTableRow::SetContent

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 24 · function

```
void SDetailMultiTopLevelObjectTableRow::SetContent(TSharedRef<SWidget> InContent)
```

AST · строки 24–54

```
26 Если (ExpansionArrowUsage == EExpansionArrowUsage::Default)
28   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 2.0f, 2.0f) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .Visibility(ExpansionArrowUsage == EExpansionArrowUsage::Default ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .Expose(ContentSlot) .Padding(FMargin(0.0f, 0.0f, 0.0f, 16.0f)) [ InContent ] ]
47 Иначе
49   Операция — ChildSlot [ InContent ]
```

<a id="sym-1078270"></a>

## SDetailMultiTopLevelObjectTableRow::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 56 · function

```
FReply SDetailMultiTopLevelObjectTableRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 56–67

```
58 Если (ExpansionArrowUsage != EExpansionArrowUsage::None && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
60   Вызывает ToggleExpansion()
61   Возвращает FReply::Handled()
63 Иначе
65   Возвращает FReply::Unhandled()
```

<a id="sym-1078271"></a>

## SDetailMultiTopLevelObjectTableRow::OnMouseButtonDoubleClick

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 69 · function

```
FReply SDetailMultiTopLevelObjectTableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат OnMouseButtonDown с аргументами InMyGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает OnMouseButtonDown(InMyGeometry, InMouseEvent)
```

<a id="sym-1078272"></a>

## FDetailMultiTopLevelObjectRootNode::FDetailMultiTopLevelObjectRootNode

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 75 · function

```
FDetailMultiTopLevelObjectRootNode::FDetailMultiTopLevelObjectRootNode(const TSharedPtr<IDetailRootObjectCustomization> & InRootObjectCustomization,const TSharedPtr<IDetailsViewPrivate> & InDetailsView,const FObjectPropertyNode * RootNode)
```

AST · строки 75–90

```
76 Инициализирует — : DetailsView(InDetailsView) , RootObjectCustomization(InRootObjectCustomization) , bShouldBeVisible(false) , bHasFilterStrings(false)
81 Вызывает RootObjectSet.RootObjects.Reserve(RootNode->GetNumObjects())
82 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < RootNode->GetNumObjects(); ++ObjectIndex)
84   Вызывает RootObjectSet.RootObjects.Add(RootNode->GetUObject(ObjectIndex))
87 Записывает в RootObjectSet.CommonBaseClass значение RootNode->GetObjectBaseClass()
89 Записывает в NodeName значение RootObjectSet.CommonBaseClass->GetFName()
```

<a id="sym-1078273"></a>

## FDetailMultiTopLevelObjectRootNode::SetChildren

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 92 · function

```
void FDetailMultiTopLevelObjectRootNode::SetChildren(const FDetailNodeList & InChildNodes)
```

AST · строки 92–100

```
94 Записывает в ChildNodes значение InChildNodes
96 Перебор — for (TSharedRef<FDetailTreeNode> Node : ChildNodes)
98   Вызывает Node->SetParentNode(AsShared())
```

<a id="sym-1078274"></a>

## FDetailMultiTopLevelObjectRootNode::OnItemExpansionChanged

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 102 · function

```
void FDetailMultiTopLevelObjectRootNode::OnItemExpansionChanged(bool bIsExpanded,bool bShouldSaveState)
```

AST · строки 102–108

```
104 Если (bShouldSaveState)
106   Вызывает GConfig->SetBool(TEXT("DetailMultiObjectNodeExpansion"), *NodeName.ToString(), bIsExpanded, GEditorPerProjectIni)
```

<a id="sym-1078275"></a>

## FDetailMultiTopLevelObjectRootNode::ShouldBeExpanded

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 110 · function

```
bool FDetailMultiTopLevelObjectRootNode::ShouldBeExpanded() const
```

AST · строки 110–122

```
112 Если (bHasFilterStrings)
114   Возвращает true
116 Иначе
118   Объявляет — bool bShouldBeExpanded = true;
119   Вызывает GConfig->GetBool(TEXT("DetailMultiObjectNodeExpansion"), *NodeName.ToString(), bShouldBeExpanded, GEditorPerProjectIni)
120   Возвращает bShouldBeExpanded
```

<a id="sym-1078276"></a>

## FDetailMultiTopLevelObjectRootNode::GetVisibility

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 124 · function

```
ENodeVisibility FDetailMultiTopLevelObjectRootNode::GetVisibility() const
```

AST · строки 124–137

```
126 Объявляет — ENodeVisibility FinalVisibility = ENodeVisibility::Visible;
127 Если (RootObjectCustomization.IsValid() && !RootObjectCustomization.Pin()->AreObjectsVisible(RootObjectSet))
129   Записывает в FinalVisibility значение ENodeVisibility::ForcedHidden
131 Иначе
133   Записывает в FinalVisibility значение bShouldBeVisible ? ENodeVisibility::Visible : ENodeVisibility::HiddenDueToFiltering
136 Возвращает FinalVisibility
```

<a id="sym-1078277"></a>

## FDetailMultiTopLevelObjectRootNode::GenerateWidgetForTableView

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 139 · function

```
TSharedRef<ITableRow> FDetailMultiTopLevelObjectRootNode::GenerateWidgetForTableView(const TSharedRef<STableViewBase> & OwnerTable,bool bAllowFavoriteSystem)
```

AST · строки 139–159

```
141 Объявляет — EExpansionArrowUsage ExpansionArrowUsage = EExpansionArrowUsage::None;
143 Объявляет — TSharedPtr<IDetailRootObjectCustomization> Customization = RootObjectCustomization.Pin();
144 Если (Customization)
146   Записывает в ExpansionArrowUsage значение Customization->GetExpansionArrowUsage()
149 Объявляет — TSharedRef<SDetailMultiTopLevelObjectTableRow> TableRowWidget = SNew(SDetailMultiTopLevelObjectTableRow, AsShared(), OwnerTable) .ExpansionArrowUsage(ExpansionArrowUsage);
153 Объявляет — FDetailWidgetRow Row;
154 Вызывает GenerateWidget_Internal(Row, TableRowWidget)
156 Вызывает TableRowWidget->SetContent(Row.NameWidget.Widget)
158 Возвращает TableRowWidget
```

<a id="sym-1078278"></a>

## FDetailMultiTopLevelObjectRootNode::GenerateStandaloneWidget

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 162 · function

```
bool FDetailMultiTopLevelObjectRootNode::GenerateStandaloneWidget(FDetailWidgetRow & OutRow) const
```

AST · строки 162–166

```
164 Вызывает GenerateWidget_Internal(OutRow, nullptr)
165 Возвращает true
```

<a id="sym-1078279"></a>

## FDetailMultiTopLevelObjectRootNode::GetChildren

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 168 · function

```
void FDetailMultiTopLevelObjectRootNode::GetChildren(FDetailNodeList & OutChildren,const bool & bInIgnoreVisibility)
```

AST · строки 168–185

```
170 Цикл — for( int32 ChildIndex = 0; ChildIndex < ChildNodes.Num(); ++ChildIndex )
172   Объявляет — TSharedRef<FDetailTreeNode>& Child = ChildNodes[ChildIndex];
173   Если ( Child->GetVisibility() == ENodeVisibility::Visible )
175     Если ( Child->ShouldShowOnlyChildren() )
177       Вызывает Child->GetChildren( OutChildren, bInIgnoreVisibility )
179     Иначе
181       Вызывает OutChildren.Add( Child )
```

<a id="sym-1078280"></a>

## FDetailMultiTopLevelObjectRootNode::FilterNode

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 187 · function

```
void FDetailMultiTopLevelObjectRootNode::FilterNode(const FDetailFilter & InFilter)
```

AST · строки 187–208

```
189 Записывает в bShouldBeVisible значение false
190 Записывает в bHasFilterStrings значение InFilter.FilterStrings.Num() > 0
192 Цикл — for( int32 ChildIndex = 0; ChildIndex < ChildNodes.Num(); ++ChildIndex )
194   Объявляет — TSharedRef<FDetailTreeNode>& Child = ChildNodes[ChildIndex];
196   Вызывает Child->FilterNode( InFilter )
198   Если ( Child->GetVisibility() == ENodeVisibility::Visible )
200     Записывает в bShouldBeVisible значение true
202     Если (TSharedPtr<IDetailsViewPrivate> DetailsViewPinned = DetailsView.Pin())
204       Вызывает DetailsViewPinned->RequestItemExpanded(Child, Child->ShouldBeExpanded())
```

<a id="sym-1078281"></a>

## FDetailMultiTopLevelObjectRootNode::ShouldShowOnlyChildren

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 210 · function

```
bool FDetailMultiTopLevelObjectRootNode::ShouldShowOnlyChildren() const
```

AST · строки 210–213

```
212 Возвращает RootObjectCustomization.IsValid() && RootObjectSet.RootObjects.Num() ? !RootObjectCustomization.Pin()->ShouldDisplayHeader(RootObjectSet) : false
```

<a id="sym-1078282"></a>

## FDetailMultiTopLevelObjectRootNode::GenerateWidget_Internal

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.cpp, строка 215 · function

```
void FDetailMultiTopLevelObjectRootNode::GenerateWidget_Internal(FDetailWidgetRow & OutRow,TSharedPtr<SDetailMultiTopLevelObjectTableRow> TableRowWidget) const
```

AST · строки 215–228

```
217 Объявляет — TSharedPtr<SWidget> HeaderWidget = SNullWidget::NullWidget;
218 Если (RootObjectCustomization.IsValid() && RootObjectSet.RootObjects.Num())
220   Записывает в HeaderWidget значение RootObjectCustomization.Pin()->CustomizeObjectHeader(RootObjectSet, TableRowWidget)
223 Операция — OutRow.NameContent() [ HeaderWidget.ToSharedRef() ]
```

<a id="sym-1078283"></a>

## SDetailMultiTopLevelObjectTableRow::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 23 · function

```
SDetailMultiTopLevelObjectTableRow::SLATE_BEGIN_ARGS(SDetailMultiTopLevelObjectTableRow)
```

AST · строки 23–26

```
24 Инициализирует — : _DisplayName() , _ExpansionArrowUsage(EExpansionArrowUsage::None)
26 Пустое тело функции.
```

<a id="sym-1078284"></a>

## SDetailMultiTopLevelObjectTableRow::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 27 · prototype

```
SDetailMultiTopLevelObjectTableRow::SLATE_ARGUMENT(FText,DisplayName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1078285"></a>

## SDetailMultiTopLevelObjectTableRow::SetContent

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 32 · prototype

```
void SDetailMultiTopLevelObjectTableRow::SetContent(TSharedRef<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078269)

<a id="sym-1078286"></a>

## SDetailMultiTopLevelObjectTableRow::GetBackgroundImage

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 35 · prototype

```
const FSlateBrush * SDetailMultiTopLevelObjectTableRow::GetBackgroundImage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1078287"></a>

## SDetailMultiTopLevelObjectTableRow::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 36 · prototype

```
FReply SDetailMultiTopLevelObjectTableRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078270)

<a id="sym-1078288"></a>

## SDetailMultiTopLevelObjectTableRow::OnMouseButtonDoubleClick

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 37 · prototype

```
FReply SDetailMultiTopLevelObjectTableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078271)

<a id="sym-1078289"></a>

## FDetailMultiTopLevelObjectRootNode::FDetailMultiTopLevelObjectRootNode

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 48 · prototype

```
FDetailMultiTopLevelObjectRootNode::FDetailMultiTopLevelObjectRootNode(const TSharedPtr<IDetailRootObjectCustomization> & RootObjectCustomization,const TSharedPtr<IDetailsViewPrivate> & InDetailsView,const FObjectPropertyNode * RootNode)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078272)

<a id="sym-1078290"></a>

## FDetailMultiTopLevelObjectRootNode::SetChildren

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 49 · prototype

```
void FDetailMultiTopLevelObjectRootNode::SetChildren(const FDetailNodeList & InChildNodes)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078273)

<a id="sym-1078291"></a>

## FDetailMultiTopLevelObjectRootNode::GetNodeDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 51 · function

```
TSharedPtr<IDetailsView> FDetailMultiTopLevelObjectRootNode::GetNodeDetailsViewSharedPtr() const
```

Возвращает результат DetailsView.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает DetailsView.Pin()
```

<a id="sym-1078292"></a>

## FDetailMultiTopLevelObjectRootNode::GetDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 52 · function

```
TSharedPtr<IDetailsViewPrivate> FDetailMultiTopLevelObjectRootNode::GetDetailsViewSharedPtr() const
```

Возвращает результат DetailsView.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает DetailsView.Pin()
```

<a id="sym-1078293"></a>

## FDetailMultiTopLevelObjectRootNode::OnItemExpansionChanged

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 53 · prototype

```
void FDetailMultiTopLevelObjectRootNode::OnItemExpansionChanged(bool bIsExpanded,bool bShouldSaveState)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078274)

<a id="sym-1078294"></a>

## FDetailMultiTopLevelObjectRootNode::ShouldBeExpanded

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 54 · prototype

```
bool FDetailMultiTopLevelObjectRootNode::ShouldBeExpanded() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078275)

<a id="sym-1078295"></a>

## FDetailMultiTopLevelObjectRootNode::GetVisibility

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 55 · prototype

```
ENodeVisibility FDetailMultiTopLevelObjectRootNode::GetVisibility() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078276)

<a id="sym-1078296"></a>

## FDetailMultiTopLevelObjectRootNode::GenerateWidgetForTableView

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 56 · prototype

```
TSharedRef<ITableRow> FDetailMultiTopLevelObjectRootNode::GenerateWidgetForTableView(const TSharedRef<STableViewBase> & OwnerTable,bool bAllowFavoriteSystem)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078277)

<a id="sym-1078297"></a>

## FDetailMultiTopLevelObjectRootNode::GenerateStandaloneWidget

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 57 · prototype

```
bool FDetailMultiTopLevelObjectRootNode::GenerateStandaloneWidget(FDetailWidgetRow & OutRow) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078278)

<a id="sym-1078298"></a>

## FDetailMultiTopLevelObjectRootNode::GetChildren

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 58 · prototype

```
void FDetailMultiTopLevelObjectRootNode::GetChildren(FDetailNodeList & OutChildren,const bool & bInIgnoreVisibility)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078279)

<a id="sym-1078299"></a>

## FDetailMultiTopLevelObjectRootNode::FilterNode

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 59 · prototype

```
void FDetailMultiTopLevelObjectRootNode::FilterNode(const FDetailFilter & InFilter)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078280)

<a id="sym-1078300"></a>

## FDetailMultiTopLevelObjectRootNode::Tick

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 60 · function

```
void FDetailMultiTopLevelObjectRootNode::Tick(float DeltaTime)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1078301"></a>

## FDetailMultiTopLevelObjectRootNode::ShouldShowOnlyChildren

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 61 · prototype

```
bool FDetailMultiTopLevelObjectRootNode::ShouldShowOnlyChildren() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078281)

<a id="sym-1078302"></a>

## FDetailMultiTopLevelObjectRootNode::GetNodeName

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 62 · function

```
FName FDetailMultiTopLevelObjectRootNode::GetNodeName() const
```

AST · строки 62–62

```
62 Возвращает NodeName
```

<a id="sym-1078303"></a>

## FDetailMultiTopLevelObjectRootNode::GetNodeType

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 63 · function

```
EDetailNodeType FDetailMultiTopLevelObjectRootNode::GetNodeType() const
```

AST · строки 63–63

```
63 Возвращает EDetailNodeType::Object
```

<a id="sym-1078304"></a>

## FDetailMultiTopLevelObjectRootNode::CreatePropertyHandle

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 64 · function

```
TSharedPtr<IPropertyHandle> FDetailMultiTopLevelObjectRootNode::CreatePropertyHandle() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 64–64

```
64 Возвращает nullptr
```

<a id="sym-1078305"></a>

## FDetailMultiTopLevelObjectRootNode::GenerateWidget_Internal

Source/Editor/PropertyEditor/Private/DetailMultiTopLevelObjectRootNode.h, строка 65 · prototype

```
void FDetailMultiTopLevelObjectRootNode::GenerateWidget_Internal(FDetailWidgetRow & Row,TSharedPtr<SDetailMultiTopLevelObjectTableRow> TableRow) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078282)

<a id="sym-1078306"></a>

## FDetailPropertyRow::FDetailPropertyRow

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 24 · function

```
FDetailPropertyRow::FDetailPropertyRow(TSharedPtr<FPropertyNode> InPropertyNode,TSharedRef<FDetailCategoryImpl> InParentCategory,TSharedPtr<FComplexPropertyNode> InExternalRootNode)
```

AST · строки 24–123

```
25 Инициализирует — : PropertyNode( InPropertyNode ) , ParentCategory( InParentCategory ) , ExternalRootNode( InExternalRootNode ) , bShowPropertyButtons( true ) , bShowCustomPropertyChildren( true ) , bForceAutoExpansion( false ) , bCachedCustomTypeInterface(false)
33 Если (PropertyNode.IsValid())
36   Если (PropertyEditorHelpers::IsOptionalProperty(*PropertyNode) && PropertyNode->GetNumChildNodes())
40     Объявляет — uint8 MixedValues = 0;
41     Объявляет — FProperty* MyProperty = PropertyNode->GetProperty();
42     Если (FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(MyProperty))
44       Объявляет — void* Optional = NULL;
45       Объявляет — FReadAddressList Addresses;
46       Если (PropertyNode->GetReadAddress(Addresses))
48         Цикл — for (int i = 0; i < Addresses.Num(); i++)
50           Записывает в Optional значение Addresses.GetAddress(i)
51           Обновляет MixedValues операцией |= с OptionalProperty->IsSet(Optional) ? 1 : 2
52           Если (MixedValues == 3)
54             Выходит из ближайшего цикла или switch — break;
60     Если (MixedValues != 3)
63       Записывает в bForceShowOnlyChildren значение true
67   Объявляет — TSharedRef<FPropertyNode> PropertyNodeRef = PropertyNode.ToSharedRef();
69   Объявляет — const TSharedRef<IPropertyUtilities> Utilities = InParentCategory->GetParentLayoutImpl()->GetPropertyUtilities();
71   Если (PropertyNode->AsCategoryNode() == nullptr)
73     Вызывает MakePropertyEditor(PropertyNodeRef, Utilities, PropertyEditor)
76   Объявляет — static FName InlineCustomizationKeyMeta("AllowEditInlineCustomization");
77   Если (PropertyNode->AsComplexNode() && ExternalRootNode.IsValid())
80     Если (TSharedPtr<IDetailsViewPrivate> DetailsView = InParentCategory->GetDetailsViewSharedPtr())
82       Записывает в ExternalObjectLayout значение MakeShared<FDetailLayoutData>()
83       Вызывает DetailsView->UpdateSinglePropertyMap(InExternalRootNode, *ExternalObjectLayout, true)
86   Иначе
86     Если ((PropertyNode->HasNodeFlags(EPropertyNodeFlags::EditInlineNew) || PropertyNode->HasNodeFlags(EPropertyNodeFlags::DynamicInstance)) && PropertyNode->GetProperty()->HasMetaData(InlineCustomizationKeyMeta))
90       Объявляет — TSharedPtr<FPropertyNode> ChildNode = PropertyNode->GetNumChildNodes() > 0 ? PropertyNode->GetChildNode(0) : nullptr;
91       Объявляет — TSharedPtr<FComplexPropertyNode> ComplexChildNode = StaticCastSharedPtr<FComplexPropertyNode>(ChildNode);
92       Если (ComplexChildNode.IsValid())
95         Если (TSharedPtr<IDetailsViewPrivate> DetailsView = InParentCategory->GetDetailsViewSharedPtr())
97           Записывает в ExternalObjectLayout значение MakeShared<FDetailLayoutData>()
98           Вызывает DetailsView->UpdateSinglePropertyMap(ComplexChildNode, *ExternalObjectLayout, true)
103   Если (PropertyNode->GetPropertyKeyNode().IsValid())
105     Объявляет — TSharedPtr<IPropertyTypeCustomization> FoundPropertyCustomisation = GetPropertyCustomization(PropertyNode->GetPropertyKeyNode().ToSharedRef(), ParentCategory.Pin().ToSharedRef());
107     Объявляет — bool bInlineRow = FoundPropertyCustomisation != nullptr ? FoundPropertyCustomisation->ShouldInlineKey() : false;
109     Объявляет — static FName InlineKeyMeta("ForceInlineRow");
110     Обновляет bInlineRow операцией |= с InPropertyNode->GetParentNode()->GetProperty()->HasMetaData(InlineKeyMeta)
113     Если (!NeedsKeyNode(PropertyNodeRef, InParentCategory) || (bInlineRow && FoundPropertyCustomisation != nullptr))
115       Записывает в CachedKeyCustomTypeInterface значение FoundPropertyCustomisation
117       Вызывает MakePropertyEditor(PropertyNode->GetPropertyKeyNode().ToSharedRef(), Utilities, PropertyKeyEditor)
122 Записывает в PropertyHandle значение InParentCategory->GetParentLayoutImpl()->GetPropertyHandle(PropertyNode)
```

<a id="sym-1078307"></a>

## FDetailPropertyRow::NeedsKeyNode

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 125 · function

```
bool FDetailPropertyRow::NeedsKeyNode(TSharedRef<FPropertyNode> InPropertyNode,TSharedRef<FDetailCategoryImpl> InParentCategory)
```

AST · строки 125–129

```
127 Объявляет — FStructProperty* KeyStructProp = CastField<FStructProperty>(InPropertyNode->GetPropertyKeyNode()->GetProperty());
128 Возвращает KeyStructProp != nullptr
```

<a id="sym-1078308"></a>

## FDetailPropertyRow::DisplayName

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 131 · function

```
IDetailPropertyRow & FDetailPropertyRow::DisplayName(const FText & InDisplayName)
```

Границы Ctags · строки 131–138

```
133 Если (PropertyNode.IsValid())
135   Вызывает PropertyNode->SetDisplayNameOverride( InDisplayName )
137 Возвращает *this
```

<a id="sym-1078309"></a>

## FDetailPropertyRow::ToolTip

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 140 · function

```
IDetailPropertyRow & FDetailPropertyRow::ToolTip(const FText & InToolTip)
```

Границы Ctags · строки 140–147

```
142 Если (PropertyNode.IsValid())
144   Вызывает PropertyNode->SetToolTipOverride( InToolTip )
146 Возвращает *this
```

<a id="sym-1078310"></a>

## FDetailPropertyRow::ShowPropertyButtons

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 149 · function

```
IDetailPropertyRow & FDetailPropertyRow::ShowPropertyButtons(bool bInShowPropertyButtons)
```

Границы Ctags · строки 149–153

```
151 Записывает в bShowPropertyButtons значение bInShowPropertyButtons
152 Возвращает *this
```

<a id="sym-1078311"></a>

## FDetailPropertyRow::EditCondition

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 155 · function

```
IDetailPropertyRow & FDetailPropertyRow::EditCondition(TAttribute<bool> EditConditionValue,FOnBooleanValueChanged OnEditConditionValueChanged,ECustomEditConditionMode EditConditionMode)
```

Границы Ctags · строки 155–161

```
157 Записывает в CustomEditConditionValue значение EditConditionValue
158 Записывает в CustomEditConditionValueChanged значение OnEditConditionValueChanged
159 Записывает в CustomEditConditionMode значение EditConditionMode
160 Возвращает *this
```

<a id="sym-1078312"></a>

## FDetailPropertyRow::EditConditionHides

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 163 · function

```
IDetailPropertyRow & FDetailPropertyRow::EditConditionHides(bool bEditConditionHidesValue)
```

Границы Ctags · строки 163–167

```
165 Записывает в bCustomEditConditionHides значение bEditConditionHidesValue
166 Возвращает *this
```

<a id="sym-1078313"></a>

## FDetailPropertyRow::IsEnabled

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 169 · function

```
IDetailPropertyRow & FDetailPropertyRow::IsEnabled(TAttribute<bool> InIsEnabled)
```

Границы Ctags · строки 169–173

```
171 Записывает в CustomIsEnabledAttrib значение InIsEnabled
172 Возвращает *this
```

<a id="sym-1078314"></a>

## FDetailPropertyRow::ShouldAutoExpand

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 175 · function

```
IDetailPropertyRow & FDetailPropertyRow::ShouldAutoExpand(bool bInForceExpansion)
```

Границы Ctags · строки 175–179

```
177 Записывает в bForceAutoExpansion значение bInForceExpansion
178 Возвращает *this
```

<a id="sym-1078315"></a>

## FDetailPropertyRow::Visibility

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 181 · function

```
IDetailPropertyRow & FDetailPropertyRow::Visibility(TAttribute<EVisibility> Visibility)
```

Границы Ctags · строки 181–185

```
183 Записывает в PropertyVisibility значение Visibility
184 Возвращает *this
```

<a id="sym-1078316"></a>

## FDetailPropertyRow::OverrideResetToDefault

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 187 · function

```
IDetailPropertyRow & FDetailPropertyRow::OverrideResetToDefault(const FResetToDefaultOverride & ResetToDefault)
```

Границы Ctags · строки 187–191

```
189 Записывает в CustomResetToDefault значение ResetToDefault
190 Возвращает *this
```

<a id="sym-1078317"></a>

## FDetailPropertyRow::DragDropHandler

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 193 · function

```
IDetailPropertyRow & FDetailPropertyRow::DragDropHandler(TSharedPtr<IDetailDragDropHandler> InDragDropHandler)
```

Границы Ctags · строки 193–197

```
195 Записывает в CustomDragDropHandler значение InDragDropHandler
196 Возвращает *this
```

<a id="sym-1078318"></a>

## FDetailPropertyRow::IsExpanded

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 199 · function

```
bool FDetailPropertyRow::IsExpanded() const
```

AST · строки 199–206

```
201 Если (GetPropertyNode())
203   Возвращает GetPropertyNode()->HasNodeFlags(EPropertyNodeFlags::Expanded)
205 Возвращает false
```

<a id="sym-1078319"></a>

## FDetailPropertyRow::GetDefaultWidgets

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 208 · function

```
void FDetailPropertyRow::GetDefaultWidgets(TSharedPtr<SWidget> & OutNameWidget,TSharedPtr<SWidget> & OutValueWidget,bool bAddWidgetDecoration)
```

AST · строки 208–212

```
210 Объявляет — FDetailWidgetRow Row;
211 Вызывает GetDefaultWidgets(OutNameWidget, OutValueWidget, Row, bAddWidgetDecoration)
```

<a id="sym-1078320"></a>

## FDetailPropertyRow::GetDefaultWidgets

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 214 · function

```
void FDetailPropertyRow::GetDefaultWidgets(TSharedPtr<SWidget> & OutNameWidget,TSharedPtr<SWidget> & OutValueWidget,FDetailWidgetRow & Row,bool bAddWidgetDecoration)
```

AST · строки 214–232

```
216 Объявляет — TSharedPtr<FDetailWidgetRow> CustomTypeRow;
218 Объявляет — TSharedPtr<IPropertyTypeCustomization>& CustomTypeInterface = GetTypeInterface();
219 Если ( CustomTypeInterface.IsValid() )
221   Записывает в CustomTypeRow значение MakeShared<FDetailWidgetRow>()
223   Вызывает CustomTypeInterface->CustomizeHeader(PropertyHandle.ToSharedRef(), *CustomTypeRow, *this)
226 Вызывает SetWidgetRowProperties(Row)
227 Вызывает MakeNameOrKeyWidget(Row, CustomTypeRow)
228 Вызывает MakeValueWidget(Row, CustomTypeRow, bAddWidgetDecoration)
230 Записывает в OutNameWidget значение Row.NameWidget.Widget
231 Записывает в OutValueWidget значение Row.ValueWidget.Widget
```

<a id="sym-1078321"></a>

## FDetailPropertyRow::HasColumns

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 234 · function

```
bool FDetailPropertyRow::HasColumns() const
```

AST · строки 234–238

```
237 Возвращает !CustomPropertyWidget.IsValid() || CustomPropertyWidget->HasColumns()
```

<a id="sym-1078322"></a>

## FDetailPropertyRow::ShowOnlyChildren

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 240 · function

```
bool FDetailPropertyRow::ShowOnlyChildren() const
```

AST · строки 240–243

```
242 Возвращает bForceShowOnlyChildren || (PropertyTypeLayoutBuilder.IsValid() && CustomPropertyWidget.IsValid() && !CustomPropertyWidget->HasAnyContent())
```

<a id="sym-1078323"></a>

## FDetailPropertyRow::RequiresTick

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 245 · function

```
bool FDetailPropertyRow::RequiresTick() const
```

AST · строки 245–248

```
247 Возвращает PropertyVisibility.IsBound() || IsOnlyVisibleWhenEditConditionMet()
```

<a id="sym-1078324"></a>

## FDetailPropertyRow::CustomWidget

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 250 · function

```
FDetailWidgetRow & FDetailPropertyRow::CustomWidget(bool bShowChildren)
```

Границы Ctags · строки 250–255

```
252 Записывает в bShowCustomPropertyChildren значение bShowChildren
253 Записывает в CustomPropertyWidget значение MakeShared<FDetailWidgetRow>()
254 Возвращает *CustomPropertyWidget
```

<a id="sym-1078325"></a>

## FDetailPropertyRow::CustomNameWidget

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 257 · function

```
FDetailWidgetDecl * FDetailPropertyRow::CustomNameWidget()
```

AST · строки 257–260

```
259 Возвращает CustomPropertyWidget.IsValid() ? &CustomPropertyWidget->NameContent() : nullptr
```

<a id="sym-1078326"></a>

## FDetailPropertyRow::CustomValueWidget

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 262 · function

```
FDetailWidgetDecl * FDetailPropertyRow::CustomValueWidget()
```

AST · строки 262–265

```
264 Возвращает CustomPropertyWidget.IsValid() ? &CustomPropertyWidget->ValueContent() : nullptr
```

<a id="sym-1078327"></a>

## FDetailPropertyRow::CustomResetToDefaultWidget

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 267 · function

```
FDetailWidgetDecl * FDetailPropertyRow::CustomResetToDefaultWidget()
```

AST · строки 267–270

```
269 Возвращает CustomPropertyWidget.IsValid() ? &CustomPropertyWidget->ResetToDefaultContent() : nullptr
```

<a id="sym-1078328"></a>

## FDetailPropertyRow::GetThumbnailPool

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 272 · function

```
TSharedPtr<FAssetThumbnailPool> FDetailPropertyRow::GetThumbnailPool() const
```

AST · строки 272–276

```
274 Объявляет — TSharedPtr<FDetailCategoryImpl> ParentCategoryPinned = ParentCategory.Pin();
275 Возвращает ParentCategoryPinned.IsValid() ? ParentCategoryPinned->GetParentLayout().GetThumbnailPool() : NULL
```

<a id="sym-1078329"></a>

## FDetailPropertyRow::GetPropertyUtilities

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 278 · function

```
TSharedPtr<IPropertyUtilities> FDetailPropertyRow::GetPropertyUtilities() const
```

AST · строки 278–287

```
280 Объявляет — TSharedPtr<FDetailCategoryImpl> ParentCategoryPinned = ParentCategory.Pin();
281 Если (ParentCategoryPinned.IsValid() && ParentCategoryPinned->IsParentLayoutValid())
283   Возвращает ParentCategoryPinned->GetParentLayout().GetPropertyUtilities()
286 Возвращает nullptr
```

<a id="sym-1078330"></a>

## FDetailPropertyRow::GetWidgetRow

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 289 · function

```
FDetailWidgetRow FDetailPropertyRow::GetWidgetRow()
```

AST · строки 289–305

```
291 Если ( HasColumns() )
293   Объявляет — FDetailWidgetRow Row;
295   Вызывает SetWidgetRowProperties(Row)
296   Вызывает MakeNameOrKeyWidget( Row, CustomPropertyWidget )
297   Вызывает MakeValueWidget( Row, CustomPropertyWidget )
299   Возвращает Row
301 Иначе
303   Возвращает *CustomPropertyWidget
```

<a id="sym-1078331"></a>

## FDetailPropertyRow::GetPropertyHandles

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 307 · function

```
TArrayView<TSharedPtr<IPropertyHandle>> FDetailPropertyRow::GetPropertyHandles() const
```

AST · строки 307–316

```
309 Если (CustomPropertyWidget)
311   Возвращает CustomPropertyWidget->PropertyHandles
315 Возвращает TArrayView<TSharedPtr<IPropertyHandle>>(const_cast<TSharedPtr<IPropertyHandle>*>(&PropertyHandle), 1)
```

<a id="sym-1078332"></a>

## FDetailPropertyRow::GetFilterTextString

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 318 · function

```
FText FDetailPropertyRow::GetFilterTextString() const
```

AST · строки 318–328

```
320 Если (CustomPropertyWidget)
322   Возвращает CustomPropertyWidget->FilterTextString
324 Иначе
326   Возвращает {}
```

<a id="sym-1078333"></a>

## IsHeaderRowRequired

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 330 · function

```
bool IsHeaderRowRequired(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 330–344

```
332 Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = PropertyHandle->GetParentHandle();
333 Цикл с условием — while (ParentHandle.IsValid())
335   Если (ParentHandle->AsMap().IsValid())
337     Возвращает true
340   Записывает в ParentHandle значение ParentHandle->GetParentHandle()
343 Возвращает false
```

<a id="sym-1078334"></a>

## FixEmptyHeaderRowInContainers

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 346 · function

```
void FixEmptyHeaderRowInContainers(const TSharedPtr<IPropertyHandle> & PropertyHandle,const TSharedPtr<FDetailWidgetRow> & HeaderRow)
```

AST · строки 346–369

```
348 Если (IsHeaderRowRequired(PropertyHandle))
350   Если (!HeaderRow->HasAnyContent())
352     Если (!HeaderRow->HasNameContent())
354       Операция — HeaderRow->NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
360     Если (!HeaderRow->HasValueContent())
362       Операция — HeaderRow->ValueContent() [ PropertyHandle->CreatePropertyValueWidget(false) ]
```

<a id="sym-1078335"></a>

## FDetailPropertyRow::OnItemNodeInitialized

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 371 · function

```
void FDetailPropertyRow::OnItemNodeInitialized(TSharedRef<FDetailCategoryImpl> InParentCategory,const TAttribute<bool> & InIsParentEnabled,TSharedPtr<IDetailGroup> InParentGroup)
```

AST · строки 371–412

```
373 Записывает в IsParentEnabled значение InIsParentEnabled
375 Объявляет — TSharedPtr<IPropertyTypeCustomization>& CustomTypeInterface = GetTypeInterface();
377 Если (!CustomPropertyWidget.IsValid() && CustomTypeInterface.IsValid())
379   Записывает в CustomPropertyWidget значение MakeShared<FDetailWidgetRow>()
381   Вызывает CustomTypeInterface->CustomizeHeader(PropertyHandle.ToSharedRef(), *CustomPropertyWidget, *this)
383   Вызывает FixEmptyHeaderRowInContainers(PropertyHandle, CustomPropertyWidget)
387   Если (CustomPropertyWidget->ForceAutoExpansion.IsSet())
389     Записывает в bForceAutoExpansion значение CustomPropertyWidget->ForceAutoExpansion.GetValue()
393 Объявляет — TSharedPtr<IDetailsView> DetailsView = InParentCategory->GetDetailsViewSharedPtr();
394 Объявляет — IDetailPropertyChildrenCustomizationHandler* CustomizationHandler = DetailsView ? DetailsView->GetChildrenCustomizationHandler().Get() : nullptr;
395 Если (CustomizationHandler && CustomizationHandler->ShouldCustomizeChildren(PropertyHandle.ToSharedRef()))
397   Записывает в PropertyTypeLayoutBuilder значение MakeShared<FCustomChildrenBuilder>(InParentCategory, InParentGroup)
398   Вызывает CustomizationHandler->CustomizeChildren(*PropertyTypeLayoutBuilder, PropertyHandle)
400 Иначе
400   Если ( bShowCustomPropertyChildren && CustomTypeInterface.IsValid() )
402     Записывает в PropertyTypeLayoutBuilder значение MakeShared<FCustomChildrenBuilder>(InParentCategory, InParentGroup)
405     Если (CustomResetToDefault.IsSet() && CustomResetToDefault->PropagatesToChildren())
407       Вызывает PropertyTypeLayoutBuilder->OverrideResetChildrenToDefault(CustomResetToDefault.GetValue())
410     Вызывает CustomTypeInterface->CustomizeChildren(PropertyHandle.ToSharedRef(), *PropertyTypeLayoutBuilder, *this)
```

<a id="sym-1078336"></a>

## FDetailPropertyRow::OnGenerateChildren

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 414 · function

```
void FDetailPropertyRow::OnGenerateChildren(FDetailNodeList & OutChildren)
```

AST · строки 414–442

```
416 Если (PropertyNode->AsCategoryNode() && PropertyNode->GetParentNode() && !PropertyNode->GetParentNode()->AsObjectNode())
419   Объявляет — TSharedRef<FDetailCategoryImpl> ParentCategoryRef = ParentCategory.Pin().ToSharedRef();
420   Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> LayoutBuilder = ParentCategoryRef->GetParentLayoutImpl();
421   Объявляет — TSharedPtr<FDetailCategoryImpl> MyCategory = LayoutBuilder->GetSubCategoryImpl(PropertyNode->AsCategoryNode()->GetCategoryName());
422   Если (MyCategory.IsValid())
424     Вызывает MyCategory->GenerateLayout()
428     Объявляет — const bool bIgnoreVisibility = true;
429     Объявляет — const bool bIgnoreAdvancedDropdown = true;
430     Вызывает MyCategory->GetGeneratedChildren(OutChildren, bIgnoreVisibility, bIgnoreAdvancedDropdown)
432   Иначе
435     Вызывает GenerateChildrenForPropertyNode(PropertyNode, OutChildren)
438 Иначе
438   Если (PropertyNode->AsCategoryNode() || PropertyNode->GetProperty() || ExternalObjectLayout.IsValid())
440     Вызывает GenerateChildrenForPropertyNode( PropertyNode, OutChildren )
```

<a id="sym-1078337"></a>

## FDetailPropertyRow::GenerateChildrenForPropertyNode

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 444 · function

```
void FDetailPropertyRow::GenerateChildrenForPropertyNode(TSharedPtr<FPropertyNode> & RootPropertyNode,FDetailNodeList & OutChildren)
```

AST · строки 444–565

```
447 Объявляет — TAttribute<bool> ParentEnabledState = TAttribute<bool>::CreateSP(this, &FDetailPropertyRow::GetEnabledState);
449 Если ( PropertyTypeLayoutBuilder.IsValid() && bShowCustomPropertyChildren )
451   Объявляет — const TArray< FDetailLayoutCustomization >& ChildRows = PropertyTypeLayoutBuilder->GetChildCustomizations();
453   Цикл — for( int32 ChildIndex = 0; ChildIndex < ChildRows.Num(); ++ChildIndex )
455     Объявляет — TSharedRef<FDetailItemNode> ChildNodeItem = MakeShared<FDetailItemNode>(ChildRows[ChildIndex], ParentCategory.Pin().ToSharedRef(), ParentEnabledState);
456     Вызывает ChildNodeItem->Initialize()
457     Вызывает OutChildren.Add( ChildNodeItem )
460 Иначе
460   Если (ExternalObjectLayout.IsValid() && ExternalObjectLayout->DetailLayout->HasDetails())
462     Вызывает OutChildren.Append(ExternalObjectLayout->DetailLayout->GetAllRootTreeNodes())
464   Иначе
464     Если ((bShowCustomPropertyChildren || !CustomPropertyWidget.IsValid()) && RootPropertyNode->GetNumChildNodes() > 0)
466       Объявляет — TSharedRef<FDetailCategoryImpl> ParentCategoryRef = ParentCategory.Pin().ToSharedRef();
467       Объявляет — IDetailLayoutBuilder& LayoutBuilder = ParentCategoryRef->GetParentLayout();
468       Объявляет — FProperty* ParentProperty = RootPropertyNode->GetProperty();
470       Объявляет — const bool bStructProperty = ParentProperty && ParentProperty->IsA<FStructProperty>();
471       Объявляет — const bool bMapProperty = ParentProperty && ParentProperty->IsA<FMapProperty>();
472       Объявляет — const bool bSetProperty = ParentProperty && ParentProperty->IsA<FSetProperty>();
474       Цикл — for( int32 ChildIndex = 0; ChildIndex < RootPropertyNode->GetNumChildNodes(); ++ChildIndex )
476         Объявляет — TSharedPtr<FPropertyNode> ChildNode = RootPropertyNode->GetChildNode(ChildIndex);
478         Если (!LayoutBuilder.IsPropertyPathAllowed(ChildNode->GetPropertyPath()))
480           Вызывает ChildNode->SetNodeFlags( EPropertyNodeFlags::RequiresValidation, false)
481           Вызывает ChildNode->SetNodeFlags( EPropertyNodeFlags::IsBeingFiltered | EPropertyNodeFlags::SkipChildValidation, true)
482           Переходит к следующей итерации — continue;
485         Если ( ChildNode.IsValid() && ChildNode->HasNodeFlags( EPropertyNodeFlags::IsCustomized ) == 0 )
487           Если ( ChildNode->AsObjectNode() )
490             Вызывает GenerateChildrenForPropertyNode( ChildNode, OutChildren )
493           Иначе
493             Если ( !bStructProperty || LayoutBuilder.IsPropertyVisible(FPropertyAndParent(ChildNode.ToSharedRef())) )
495               Объявляет — TArray<TSharedRef<FDetailTreeNode>> PropNodes;
496               Объявляет — bool bHasKeyNode = false;
498               Объявляет — FCategoryPropertyNode* CategoryNode = ChildNode->AsCategoryNode();
499               Если (CategoryNode && CategoryNode->GetCategoryName() == NAME_None)
502                 Вызывает GenerateChildrenForPropertyNode(ChildNode, OutChildren)
504               Иначе
507                 Объявляет — FDetailLayoutCustomization Customization;
508                 Записывает в Customization.PropertyRow значение MakeShared<FDetailPropertyRow>(ChildNode, ParentCategoryRef)
510                 Если (CustomResetToDefault.IsSet() && CustomResetToDefault->PropagatesToChildren())
512                   Вызывает Customization.PropertyRow->OverrideResetToDefault(CustomResetToDefault.GetValue())
515                 Объявляет — TSharedRef<FDetailItemNode> ChildNodeItem = MakeShared<FDetailItemNode>(Customization, ParentCategoryRef, ParentEnabledState);
516                 Вызывает ChildNodeItem->Initialize()
518                 Если ( ChildNode->GetPropertyKeyNode().IsValid() )
522                   Если ( !Customization.PropertyRow->PropertyKeyEditor.IsValid() )
524                     Объявляет — FDetailLayoutCustomization KeyCustom;
525                     Записывает в KeyCustom.PropertyRow значение MakeShared<FDetailPropertyRow>(ChildNode->GetPropertyKeyNode(), ParentCategoryRef)
526                     Объявляет — TSharedRef<FDetailItemNode> KeyNodeItem = MakeShared<FDetailItemNode>(KeyCustom, ParentCategoryRef, ParentEnabledState);
527                     Вызывает KeyNodeItem->Initialize()
529                     Вызывает PropNodes.Add(KeyNodeItem)
530                     Записывает в bHasKeyNode значение true
535                 Вызывает PropNodes.Add(ChildNodeItem)
538                 Если (bSetProperty)
540                   Вызывает ChildNode->SetDisplayNameOverride(FText::AsNumber(ChildIndex))
543                 Если (bMapProperty && bHasKeyNode)
546                   Объявляет — static FText KeyValueGroupNameFormat = LOCTEXT("KeyValueGroupName", "Element {0}");
547                   Объявляет — FText KeyValueGroupName = FText::Format(KeyValueGroupNameFormat, ChildIndex);
549                   Объявляет — TSharedRef<FDetailCategoryGroupNode> KeyValueGroupNode = MakeShared<FDetailCategoryGroupNode>(FName(*KeyValueGroupName.ToString()), ParentCategoryRef);
550                   Вызывает KeyValueGroupNode->SetChildren(PropNodes)
551                   Вызывает KeyValueGroupNode->SetShowBorder(false)
552                   Вызывает KeyValueGroupNode->SetHasSplitter(true)
554                   Вызывает OutChildren.Add(KeyValueGroupNode)
556                 Иначе
558                   Вызывает OutChildren.Append(PropNodes)
```

<a id="sym-1078338"></a>

## FDetailPropertyRow::GetRowName

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 567 · function

```
FName FDetailPropertyRow::GetRowName() const
```

AST · строки 567–588

```
569 Если (HasExternalProperty())
571   Если (GetCustomExpansionId() != NAME_None)
573     Возвращает GetCustomExpansionId()
575   Иначе
575     Если (FProperty* ExternalRootProperty = ExternalRootNode->GetProperty())
577       Возвращает ExternalRootProperty->GetFName()
580 Если (GetPropertyNode())
582   Если (FProperty* Property = GetPropertyNode()->GetProperty())
584     Возвращает Property->GetFName()
587 Возвращает NAME_None
```

<a id="sym-1078339"></a>

## FDetailPropertyRow::MakePropertyEditor

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 590 · function

```
TSharedRef<FPropertyEditor> FDetailPropertyRow::MakePropertyEditor(const TSharedRef<FPropertyNode> & InPropertyNode,const TSharedRef<IPropertyUtilities> & PropertyUtilities,TSharedPtr<FPropertyEditor> & InEditor)
```

AST · строки 590–598

```
592 Если ( !InEditor.IsValid() )
594   Записывает в InEditor значение FPropertyEditor::Create( InPropertyNode, PropertyUtilities )
597 Возвращает InEditor.ToSharedRef()
```

<a id="sym-1078340"></a>

## FDetailPropertyRow::GetPropertyCustomization

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 600 · function

```
TSharedPtr<IPropertyTypeCustomization> FDetailPropertyRow::GetPropertyCustomization(const TSharedRef<FPropertyNode> & InPropertyNode,const TSharedRef<FDetailCategoryImpl> & InParentCategory)
```

AST · строки 600–654

```
602 Объявляет — TSharedPtr<IPropertyTypeCustomization> CustomInterface;
604 Если (!PropertyEditorHelpers::IsStaticArray(*InPropertyNode))
606   Объявляет — FProperty* Property = InPropertyNode->GetProperty();
607   Объявляет — TSharedPtr<IPropertyHandle> PropHandle = InParentCategory->GetParentLayoutImpl()->GetPropertyHandle(InPropertyNode);
609   Объявляет — static FName NAME_PropertyEditor("PropertyEditor");
610   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(NAME_PropertyEditor);
612   Объявляет — FPropertyTypeLayoutCallback LayoutCallback;
613   Если (Property != nullptr)
615     Записывает в LayoutCallback значение PropertyEditorModule.GetPropertyTypeCustomization(Property, *PropHandle, InParentCategory->GetCustomPropertyTypeLayoutMap())
617   Иначе
620     Если (FComplexPropertyNode* ComplexNode = InPropertyNode->AsComplexNode())
622       Если (FObjectPropertyNode* ObjectNode = ComplexNode->AsObjectNode())
624         Объявляет — UClass* PropertyClass = ObjectNode->GetObjectBaseClass();
625         Цикл с условием — while (PropertyClass)
627           Записывает в LayoutCallback значение PropertyEditorModule.FindPropertyTypeLayoutCallback(PropertyClass->GetFName(), *PropHandle, InParentCategory->GetCustomPropertyTypeLayoutMap())
628           Если (LayoutCallback.IsValid())
630             Выходит из ближайшего цикла или switch — break;
633           Записывает в PropertyClass значение PropertyClass->GetSuperClass()
636       Иначе
636         Если (FStructurePropertyNode* StructureNode = ComplexNode->AsStructureNode())
638           Объявляет — const FName PropertyTypeName = StructureNode->GetBaseStructure()->GetFName();
639           Записывает в LayoutCallback значение PropertyEditorModule.FindPropertyTypeLayoutCallback(PropertyTypeName, *PropHandle, InParentCategory->GetCustomPropertyTypeLayoutMap())
644   Если (LayoutCallback.IsValid())
646     Если (PropHandle->IsValidHandle())
648       Записывает в CustomInterface значение LayoutCallback.GetCustomizationInstance()
653 Возвращает CustomInterface
```

<a id="sym-1078341"></a>

## MakeExternalStructPropertyRowCustomization

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 657 · function

```
void MakeExternalStructPropertyRowCustomization(const T & Struct,const UStruct * StructClass,FName PropertyName,TSharedRef<FDetailCategoryImpl> ParentCategory,FDetailLayoutCustomization & OutCustomization,const FAddPropertyParams & Parameters,bool bAllowChildren)
```

AST · строки 657–729

```
661 Объявляет — TSharedRef<FStructurePropertyNode> RootPropertyNode = MakeShared<FStructurePropertyNode>();
664 Вызывает RootPropertyNode->SetStructure(Struct)
666 Объявляет — FPropertyNodeInitParams InitParams;
667 Записывает в InitParams.ParentNode значение nullptr
668 Записывает в InitParams.Property значение nullptr
669 Записывает в InitParams.ArrayOffset значение 0
670 Записывает в InitParams.ArrayIndex значение INDEX_NONE
671 Записывает в InitParams.bForceHiddenPropertyVisibility значение Parameters.ShouldForcePropertyVisible() || FPropertySettings::Get().ShowHiddenProperties()
672 Записывает в InitParams.bCreateCategoryNodes значение PropertyName == NAME_None
673 Записывает в InitParams.bAllowChildren значение bAllowChildren
675 Вызывает Parameters.OverrideAllowChildren(InitParams.bAllowChildren)
676 Вызывает Parameters.OverrideCreateCategoryNodes(InitParams.bCreateCategoryNodes)
678 Вызывает RootPropertyNode->InitNode(InitParams)
680 Вызывает ParentCategory->GetParentLayoutImpl()->AddExternalRootPropertyNode(RootPropertyNode)
682 Если (PropertyName != NAME_None)
684   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = RootPropertyNode->GenerateSingleChild(PropertyName);
685   Если (PropertyNode.IsValid())
687     Вызывает PropertyNode->RebuildChildren()
689     Записывает в OutCustomization.PropertyRow значение MakeShared<FDetailPropertyRow>(PropertyNode, ParentCategory, RootPropertyNode)
690     Вызывает OutCustomization.PropertyRow->SetCustomExpansionId(Parameters.GetUniqueId())
693 Иначе
695   Если (bAllowChildren && InitParams.bCreateCategoryNodes)
698     Записывает в OutCustomization.PropertyRow значение MakeShared<FDetailPropertyRow>(RootPropertyNode, ParentCategory, RootPropertyNode)
699     Вызывает OutCustomization.PropertyRow->SetCustomExpansionId(Parameters.GetUniqueId())
701   Иначе
703     Объявляет — static const FName PropertyEditorModuleName("PropertyEditor");
704     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
707     Объявляет — FStructProperty* StructProperty = PropertyEditorModule.RegisterStructProperty(StructClass);
710     Объявляет — TSharedPtr<FItemPropertyNode> ItemNode = MakeShared<FItemPropertyNode>();
712     Объявляет — FPropertyNodeInitParams ItemNodeInitParams;
713     Записывает в ItemNodeInitParams.ParentNode значение RootPropertyNode
714     Записывает в ItemNodeInitParams.Property значение StructProperty
715     Записывает в ItemNodeInitParams.ArrayOffset значение 0
716     Записывает в ItemNodeInitParams.ArrayIndex значение INDEX_NONE
717     Записывает в ItemNodeInitParams.bAllowChildren значение true
718     Записывает в ItemNodeInitParams.bForceHiddenPropertyVisibility значение Parameters.ShouldForcePropertyVisible() || FPropertySettings::Get().ShowHiddenProperties()
719     Записывает в ItemNodeInitParams.bCreateCategoryNodes значение false
721     Вызывает ItemNode->InitNode(ItemNodeInitParams)
723     Вызывает RootPropertyNode->AddChildNode(ItemNode)
725     Записывает в OutCustomization.PropertyRow значение MakeShared<FDetailPropertyRow>(ItemNode, ParentCategory, RootPropertyNode)
726     Вызывает OutCustomization.PropertyRow->SetCustomExpansionId(Parameters.GetUniqueId())
```

<a id="sym-1078342"></a>

## FDetailPropertyRow::MakeExternalPropertyRowCustomization

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 731 · function

```
void FDetailPropertyRow::MakeExternalPropertyRowCustomization(TSharedPtr<FStructOnScope> StructData,FName PropertyName,TSharedRef<FDetailCategoryImpl> ParentCategory,FDetailLayoutCustomization & OutCustomization,const FAddPropertyParams & Parameters)
```

AST · строки 731–742

```
733 Вызывает MakeExternalStructPropertyRowCustomization<>( StructData, StructData->GetStruct(), PropertyName, ParentCategory, OutCustomization, Parameters, /* bAllowChildren= */ false )
```

<a id="sym-1078343"></a>

## FDetailPropertyRow::MakeExternalPropertyRowCustomization

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 744 · function

```
void FDetailPropertyRow::MakeExternalPropertyRowCustomization(TSharedPtr<IStructureDataProvider> StructDataProvider,FName PropertyName,TSharedRef<FDetailCategoryImpl> ParentCategory,struct FDetailLayoutCustomization & OutCustomization,const FAddPropertyParams & Parameters)
```

AST · строки 744–755

```
746 Вызывает MakeExternalStructPropertyRowCustomization<>( StructDataProvider, StructDataProvider->GetBaseStructure(), PropertyName, ParentCategory, OutCustomization, Parameters, /* bAllowChildren= */ true )
```

<a id="sym-1078344"></a>

## FDetailPropertyRow::MakeExternalPropertyRowCustomization

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 757 · function

```
void FDetailPropertyRow::MakeExternalPropertyRowCustomization(const TArray<UObject * > & InObjects,FName PropertyName,TSharedRef<FDetailCategoryImpl> ParentCategory,struct FDetailLayoutCustomization & OutCustomization,const FAddPropertyParams & Parameters)
```

AST · строки 757–811

```
759 Объявляет — TSharedRef<FObjectPropertyNode> RootPropertyNode = MakeShared<FObjectPropertyNode>();
761 Перебор — for (UObject* Object : InObjects)
763   Вызывает RootPropertyNode->AddObject(Object)
766 Объявляет — FPropertyNodeInitParams InitParams;
767 Записывает в InitParams.ParentNode значение nullptr
768 Записывает в InitParams.Property значение nullptr
769 Записывает в InitParams.ArrayOffset значение 0
770 Записывает в InitParams.ArrayIndex значение INDEX_NONE
771 Записывает в InitParams.bAllowChildren значение false
772 Записывает в InitParams.bForceHiddenPropertyVisibility значение Parameters.ShouldForcePropertyVisible() || FPropertySettings::Get().ShowHiddenProperties()
773 Записывает в InitParams.bCreateCategoryNodes значение PropertyName == NAME_None
775 Вызывает Parameters.OverrideAllowChildren(InitParams.bAllowChildren)
776 Вызывает Parameters.OverrideCreateCategoryNodes(InitParams.bCreateCategoryNodes)
778 Вызывает RootPropertyNode->InitNode(InitParams)
781 Если (PropertyName != NAME_None)
783   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = RootPropertyNode->GenerateSingleChild(PropertyName);
784   Если (PropertyNode.IsValid())
787     Вызывает RootPropertyNode->AddChildNode(PropertyNode)
789     Если (InitParams.bCreateCategoryNodes)
791       Вызывает PropertyNode->SetNodeFlags(EPropertyNodeFlags::ShowCategories, true)
793     Иначе
795       Вызывает PropertyNode->SetNodeFlags(EPropertyNodeFlags::ShowCategories, false)
798     Вызывает PropertyNode->RebuildChildren()
800     Записывает в OutCustomization.PropertyRow значение MakeShared<FDetailPropertyRow>(PropertyNode, ParentCategory, RootPropertyNode)
801     Вызывает OutCustomization.PropertyRow->SetCustomExpansionId(Parameters.GetUniqueId())
804 Иначе
806   Записывает в OutCustomization.PropertyRow значение MakeShared<FDetailPropertyRow>(RootPropertyNode, ParentCategory, RootPropertyNode)
807   Вызывает OutCustomization.PropertyRow->SetCustomExpansionId(Parameters.GetUniqueId())
810 Вызывает ParentCategory->GetParentLayoutImpl()->AddExternalRootPropertyNode(RootPropertyNode)
```

<a id="sym-1078345"></a>

## FDetailPropertyRow::MakeChildPropertyRowCustomization

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 813 · function

```
void FDetailPropertyRow::MakeChildPropertyRowCustomization(TSharedRef<IPropertyHandle> PropertyHandle,TSharedPtr<IStructureDataProvider> StructDataProvider,FName PropertyName,TSharedRef<FDetailCategoryImpl> ParentCategory,FDetailLayoutCustomization & OutCustomization,const FAddPropertyParams & Parameters,const FText & DisplayNameOverride)
```

AST · строки 813–858

```
817 Объявляет — TSharedRef<FPropertyHandleBase> PropertyHandleImpl = StaticCastSharedRef<FPropertyHandleBase>(PropertyHandle);
818 Объявляет — TSharedPtr<FStructurePropertyNode> RootPropertyNode = StaticCastSharedPtr<FStructurePropertyNode>(PropertyHandleImpl->GetPropertyNode());
820 Если (PropertyName != NAME_None)
822   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = RootPropertyNode->GenerateSingleChild(PropertyName);
823   Если (PropertyNode.IsValid())
825     Вызывает PropertyNode->RebuildChildren()
827     Записывает в OutCustomization.PropertyRow значение MakeShared<FDetailPropertyRow>(PropertyNode, ParentCategory)
828     Вызывает OutCustomization.PropertyRow->SetCustomExpansionId(Parameters.GetUniqueId())
831 Иначе
834   Объявляет — TSharedRef<FStructurePropertyNode> StructPropertyNode = MakeShared<FStructurePropertyNode>();
835   Вызывает StructPropertyNode->SetStructure(StructDataProvider)
836   Вызывает StructPropertyNode->SetDisplayNameOverride(DisplayNameOverride)
839   Объявляет — static const FName PropertyEditorModuleName("PropertyEditor");
840   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
841   Объявляет — FStructProperty* StructProperty = PropertyEditorModule.RegisterStructProperty(StructDataProvider->GetBaseStructure());
843   Объявляет — FPropertyNodeInitParams ItemNodeInitParams;
844   Записывает в ItemNodeInitParams.ParentNode значение RootPropertyNode
845   Записывает в ItemNodeInitParams.Property значение StructProperty
846   Записывает в ItemNodeInitParams.ArrayOffset значение 0
847   Записывает в ItemNodeInitParams.ArrayIndex значение INDEX_NONE
848   Записывает в ItemNodeInitParams.bAllowChildren значение true
849   Записывает в ItemNodeInitParams.bForceHiddenPropertyVisibility значение Parameters.ShouldForcePropertyVisible() || FPropertySettings::Get().ShowHiddenProperties()
850   Записывает в ItemNodeInitParams.bCreateCategoryNodes значение false
852   Вызывает StructPropertyNode->InitNode(ItemNodeInitParams)
853   Вызывает RootPropertyNode->AddChildNode(StructPropertyNode)
855   Записывает в OutCustomization.PropertyRow значение MakeShared<FDetailPropertyRow>(StructPropertyNode, ParentCategory)
856   Вызывает OutCustomization.PropertyRow->SetCustomExpansionId(Parameters.GetUniqueId())
```

<a id="sym-1078346"></a>

## FDetailPropertyRow::GetPropertyVisibility

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 860 · function

```
EVisibility FDetailPropertyRow::GetPropertyVisibility() const
```

AST · строки 860–872

```
862 Если (IsOnlyVisibleWhenEditConditionMet() && !IsEditConditionMet())
864   Возвращает EVisibility::Collapsed
866 Иначе
866   Если (CustomPropertyWidget.IsValid() && CustomPropertyWidget->VisibilityAttr.IsBound())
868     Возвращает CustomPropertyWidget->VisibilityAttr.Get()
871 Возвращает PropertyVisibility.Get()
```

<a id="sym-1078347"></a>

## FDetailPropertyRow::HasEditCondition

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 874 · function

```
bool FDetailPropertyRow::HasEditCondition() const
```

AST · строки 874–877

```
876 Возвращает (PropertyEditor.IsValid() && PropertyEditor->HasEditCondition()) || CustomEditConditionValue.IsSet()
```

<a id="sym-1078348"></a>

## FDetailPropertyRow::GetEnabledState

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 879 · function

```
bool FDetailPropertyRow::GetEnabledState() const
```

AST · строки 879–888

```
881 Объявляет — bool Result = IsParentEnabled.Get(true);
883 Записывает в Result значение Result && CustomIsEnabledAttrib.Get(true)
884 Записывает в Result значение Result && (CustomPropertyWidget == nullptr || CustomPropertyWidget->IsEnabledAttr.Get(true))
885 Записывает в Result значение Result && IsEditConditionMet()
887 Возвращает Result
```

<a id="sym-1078349"></a>

## FDetailPropertyRow::IsEditConditionMet

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 890 · function

```
bool FDetailPropertyRow::IsEditConditionMet() const
```

AST · строки 890–914

```
892 Объявляет — bool bIsEditConditionMet = true;
894 Если (HasEditCondition())
896   Если (CustomEditConditionValue.IsSet())
898     Записывает в bIsEditConditionMet значение bIsEditConditionMet && CustomEditConditionValue.Get()
901     Если (CustomEditConditionMode == ECustomEditConditionMode::Override)
903       Возвращает bIsEditConditionMet
907   Если (PropertyEditor.IsValid())
909     Записывает в bIsEditConditionMet значение bIsEditConditionMet && PropertyEditor->IsEditConditionMet()
913 Возвращает bIsEditConditionMet
```

<a id="sym-1078350"></a>

## FDetailPropertyRow::IsOnlyVisibleWhenEditConditionMet

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 916 · function

```
bool FDetailPropertyRow::IsOnlyVisibleWhenEditConditionMet() const
```

AST · строки 916–919

```
918 Возвращает (PropertyEditor.IsValid() && PropertyEditor->IsOnlyVisibleWhenEditConditionMet()) || (bCustomEditConditionHides && HasEditCondition())
```

<a id="sym-1078351"></a>

## FDetailPropertyRow::GetTypeInterface

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 921 · function

```
TSharedPtr<IPropertyTypeCustomization> & FDetailPropertyRow::GetTypeInterface()
```

Границы Ctags · строки 921–933

```
923 Если (!bCachedCustomTypeInterface)
925   Если (PropertyNode.IsValid() && ParentCategory.IsValid())
927     Записывает в CachedCustomTypeInterface значение GetPropertyCustomization(PropertyNode.ToSharedRef(), ParentCategory.Pin().ToSharedRef())
929   Записывает в bCachedCustomTypeInterface значение true
932 Возвращает CachedCustomTypeInterface
```

<a id="sym-1078352"></a>

## FDetailPropertyRow::GetForceAutoExpansion

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 935 · function

```
bool FDetailPropertyRow::GetForceAutoExpansion() const
```

AST · строки 935–938

```
937 Возвращает bForceAutoExpansion
```

<a id="sym-1078353"></a>

## TogglePropertyEditorEditCondition

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 940 · function

```
void TogglePropertyEditorEditCondition(bool bValue,TWeakPtr<FPropertyEditor> PropertyEditorWeak)
```

AST · строки 940–947

```
942 Объявляет — TSharedPtr<FPropertyEditor> PropertyEditorPtr = PropertyEditorWeak.Pin();
943 Если (PropertyEditorPtr.IsValid() && PropertyEditorPtr->IsEditConditionMet() != bValue)
945   Вызывает PropertyEditorPtr->ToggleEditConditionState()
```

<a id="sym-1078354"></a>

## ExecuteCustomEditConditionToggle

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 949 · function

```
void ExecuteCustomEditConditionToggle(bool bValue,FOnBooleanValueChanged CustomEditConditionToggle,TWeakPtr<FPropertyEditor> PropertyEditorWeak)
```

AST · строки 949–958

```
951 Вызывает CustomEditConditionToggle.ExecuteIfBound(bValue)
953 Объявляет — TSharedPtr<FPropertyEditor> PropertyEditorPtr = PropertyEditorWeak.Pin();
954 Если (PropertyEditorPtr.IsValid())
956   Вызывает PropertyEditorPtr->GetPropertyNode()->InvalidateCachedState()
```

<a id="sym-1078355"></a>

## FDetailPropertyRow::SetWidgetRowProperties

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 960 · function

```
void FDetailPropertyRow::SetWidgetRowProperties(FDetailWidgetRow & Row) const
```

AST · строки 960–1011

```
963 Объявляет — TAttribute<bool> EditConditionValue;
964 Если (HasEditCondition())
966   Записывает в EditConditionValue значение TAttribute<bool>::CreateSP(this, &FDetailPropertyRow::IsEditConditionMet)
969 Объявляет — FOnBooleanValueChanged OnEditConditionValueChanged;
970 Если (CustomEditConditionValueChanged.IsBound())
972   Объявляет — TWeakPtr<FPropertyEditor> PropertyEditorWeak = PropertyEditor;
973   Записывает в OnEditConditionValueChanged значение FOnBooleanValueChanged::CreateStatic(&ExecuteCustomEditConditionToggle, CustomEditConditionValueChanged, PropertyEditorWeak)
975 Иначе
975   Если (PropertyEditor.IsValid() && PropertyEditor->SupportsEditConditionToggle())
977     Объявляет — TWeakPtr<FPropertyEditor> PropertyEditorWeak = PropertyEditor;
978     Записывает в OnEditConditionValueChanged значение FOnBooleanValueChanged::CreateStatic(&TogglePropertyEditorEditCondition, PropertyEditorWeak)
981 Вызывает Row.EditCondition(EditConditionValue, OnEditConditionValueChanged)
982 Вызывает Row.IsEnabled(CustomIsEnabledAttrib)
983 Записывает в Row.CustomResetToDefault значение CustomResetToDefault
984 Записывает в Row.CustomDragDropHandler значение CustomDragDropHandler
985 Вызывает Row.PropertyHandles.Add(GetPropertyHandle())
988 Если (CustomPropertyWidget.IsValid())
990   Записывает в Row.CopyMenuAction значение CustomPropertyWidget->CopyMenuAction
991   Записывает в Row.PasteMenuAction значение CustomPropertyWidget->PasteMenuAction
992   Записывает в Row.CustomMenuItems значение CustomPropertyWidget->CustomMenuItems
993   Записывает в Row.OnCopyToTextDelegate значение CustomPropertyWidget->OnCopyToTextDelegate
994   Записывает в Row.OnPasteFromTextDelegate значение CustomPropertyWidget->OnPasteFromTextDelegate
995   Записывает в Row.FilterTextString значение CustomPropertyWidget->FilterTextString
997   Если (CustomPropertyWidget->CustomResetToDefault.IsSet())
999     Вызывает ensureMsgf(!CustomResetToDefault.IsSet(), TEXT("Duplicate reset to default handlers set on both FDetailPropertyRow and CustomWidget()!"))
1000     Записывает в Row.CustomResetToDefault значение CustomPropertyWidget->CustomResetToDefault
1003   Если (CustomPropertyWidget->HasResetToDefaultContent())
1005     Операция — Row.ResetToDefaultContent() [ CustomPropertyWidget->ResetToDefaultWidget.Widget ]
```

<a id="sym-1078356"></a>

## FDetailPropertyRow::MakeNameOrKeyWidget

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 1013 · function

```
void FDetailPropertyRow::MakeNameOrKeyWidget(FDetailWidgetRow & Row,const TSharedPtr<FDetailWidgetRow> InCustomRow) const
```

AST · строки 1013–1114

```
1015 Объявляет — EVerticalAlignment VerticalAlignment = VAlign_Center;
1016 Объявляет — EHorizontalAlignment HorizontalAlignment = HAlign_Fill;
1019 Объявляет — const bool bHasKeyNode = PropertyKeyEditor.IsValid();
1021 Если (!bHasKeyNode && InCustomRow.IsValid())
1023   Записывает в VerticalAlignment значение InCustomRow->NameWidget.VerticalAlignment
1024   Записывает в HorizontalAlignment значение InCustomRow->NameWidget.HorizontalAlignment
1027 Объявляет — TAttribute<bool> IsEnabledAttrib = TAttribute<bool>::CreateSP( this, &FDetailPropertyRow::GetEnabledState );
1029 Объявляет — TSharedRef<SHorizontalBox> NameHorizontalBox = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand);
1032 Объявляет — TSharedPtr<SWidget> NameWidget = SNullWidget::NullWidget;
1035 Если (bHasKeyNode)
1037   Если (PropertyHandle->HasMetaData(TEXT("ReadOnlyKeys")))
1039     Вызывает PropertyKeyEditor->GetPropertyNode()->SetNodeFlags(EPropertyNodeFlags::IsReadOnly, true)
1043   Если (CachedKeyCustomTypeInterface)
1046     Объявляет — const TSharedPtr<FDetailWidgetRow> CustomTypeWidget = MakeShared<FDetailWidgetRow>();
1047     Вызывает CachedKeyCustomTypeInterface->CustomizeHeader(PropertyKeyEditor->GetPropertyHandle(), *CustomTypeWidget, const_cast<FDetailPropertyRow&>(*this))
1049     Записывает в NameWidget значение CustomTypeWidget->ValueWidget.Widget
1051   Иначе
1053     Записывает в NameWidget значение SNew(SPropertyValueWidget, PropertyKeyEditor, ParentCategory.Pin()->GetParentLayoutImpl()->GetPropertyUtilities()) .IsEnabled(IsEnabledAttrib) .ShowPropertyButtons(false)
1060 Иначе
1060   Если (PropertyEditorHelpers::IsChildOfOption(*PropertyNode))
1062     Объявляет — TSharedRef<FPropertyEditor> ParentEditor = FPropertyEditor::Create( PropertyNode->GetParentNode()->AsShared(), ParentCategory.Pin()->GetParentLayoutImpl()->GetPropertyUtilities() );
1067     Записывает в NameWidget значение SNew( SPropertyNameWidget, ParentEditor ) .IsEnabled( IsEnabledAttrib )
1071   Иначе
1071     Если (InCustomRow.IsValid())
1073       Записывает в NameWidget значение SNew( SBox ) .IsEnabled( IsEnabledAttrib ) [ InCustomRow->NameWidget.Widget ]
1080     Иначе
1080       Если (PropertyEditor.IsValid())
1082         Записывает в NameWidget значение SNew( SPropertyNameWidget, PropertyEditor ) .IsEnabled( IsEnabledAttrib )
1087 Объявляет — SHorizontalBox::FSlot* SlotPointer = nullptr;
1088 Операция — NameHorizontalBox->AddSlot() .Expose(SlotPointer) [ NameWidget.ToSharedRef() ]
1094 Если (bHasKeyNode)
1096   Вызывает SlotPointer->SetPadding(FMargin(0.0f, 0.0f, 2.0f, 0.0f))
1098 Иначе
1098   Если (InCustomRow.IsValid())
1101     Вызывает SlotPointer->SetFillWidth(1.0f)
1103   Иначе
1105     Вызывает SlotPointer->SetAutoWidth()
1108 Операция — Row.NameContent() .HAlign( HorizontalAlignment ) .VAlign( VerticalAlignment ) [ NameHorizontalBox ]
```

<a id="sym-1078357"></a>

## FDetailPropertyRow::MakeValueWidget

Source/Editor/PropertyEditor/Private/DetailPropertyRow.cpp, строка 1116 · function

```
void FDetailPropertyRow::MakeValueWidget(FDetailWidgetRow & Row,const TSharedPtr<FDetailWidgetRow> InCustomRow,bool bAddWidgetDecoration) const
```

AST · строки 1116–1208

```
1118 Объявляет — EVerticalAlignment VerticalAlignment = VAlign_Center;
1119 Объявляет — EHorizontalAlignment HorizontalAlignment = HAlign_Left;
1121 Объявляет — TOptional<float> MinWidth;
1122 Объявляет — TOptional<float> MaxWidth;
1124 Объявляет — TAttribute<bool> IsEnabledAttrib = TAttribute<bool>::CreateSP( this, &FDetailPropertyRow::GetEnabledState );
1126 Объявляет — TSharedRef<SHorizontalBox> ValueWidget = SNew( SHorizontalBox ) .IsEnabled( IsEnabledAttrib );
1130 Если (InCustomRow.IsValid())
1132   Записывает в VerticalAlignment значение InCustomRow->ValueWidget.VerticalAlignment
1133   Записывает в HorizontalAlignment значение InCustomRow->ValueWidget.HorizontalAlignment
1134   Записывает в MinWidth значение InCustomRow->ValueWidget.MinWidth
1135   Записывает в MaxWidth значение InCustomRow->ValueWidget.MaxWidth
1137   Операция — ValueWidget->AddSlot() .VAlign(VerticalAlignment) [ InCustomRow->ValueWidget.Widget ]
1143   Операция — Row .ExtensionContent() [ InCustomRow->ExtensionWidget.Widget ]
1149 Иначе
1149   Если (PropertyEditor.IsValid())
1151     Объявляет — TSharedPtr<SPropertyValueWidget> PropertyValue;
1152     Операция — ValueWidget->AddSlot() [ SAssignNew( PropertyValue, SPropertyValueWidget, PropertyEditor, GetPropertyUtilities() ) .ShowPropertyButtons( false ) // We handle this ourselves .InWidgetRow(&Row) ]
1159     Записывает в MinWidth значение PropertyValue->GetMinDesiredWidth()
1160     Записывает в MaxWidth значение PropertyValue->GetMaxDesiredWidth()
1163 Если (bAddWidgetDecoration && PropertyEditor.IsValid())
1165   Если (bShowPropertyButtons)
1167     Объявляет — TArray< TSharedRef<SWidget> > RequiredButtons;
1168     Вызывает PropertyEditorHelpers::MakeRequiredPropertyButtons( PropertyEditor.ToSharedRef(), /*OUT*/RequiredButtons )
1170     Цикл — for( int32 ButtonIndex = 0; ButtonIndex < RequiredButtons.Num(); ++ButtonIndex )
1172       Операция — ValueWidget->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 0.0f, 1.0f) [ RequiredButtons[ButtonIndex] ]
1184   Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = PropertyHandle->GetParentHandle();
1185   Объявляет — bool bIsChildProperty = ParentHandle && (ParentHandle->AsArray() || ParentHandle->AsMap() || ParentHandle->AsSet());
1187   Если (!bIsChildProperty && PropertyHandle->HasMetaData(TEXT("ConfigHierarchyEditable")))
1189     Операция — ValueWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ PropertyCustomizationHelpers::MakeEditConfigHierarchyButton(FSimpleDelegate::CreateSP(PropertyEditor.ToSharedRef(), &FPropertyEditor::EditConfigHierarchy)) ]
1200 Операция — Row.ValueContent() .HAlign( HorizontalAlignment ) .VAlign( VerticalAlignment ) .MinDesiredWidth( MinWidth ) .MaxDesiredWidth( MaxWidth ) [ ValueWidget ]
```

<a id="sym-1078358"></a>

## FDetailPropertyRow::FDetailPropertyRow

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 26 · prototype

```
FDetailPropertyRow::FDetailPropertyRow(TSharedPtr<FPropertyNode> InPropertyNode,TSharedRef<FDetailCategoryImpl> InParentCategory,TSharedPtr<FComplexPropertyNode> InExternalRootNode=nullptr)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078306)

<a id="sym-1078359"></a>

## FDetailPropertyRow::GetPropertyHandle

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 29 · function

```
TSharedPtr<IPropertyHandle> FDetailPropertyRow::GetPropertyHandle() const
```

AST · строки 29–29

```
29 Возвращает PropertyHandle
```

<a id="sym-1078360"></a>

## FDetailPropertyRow::DisplayName

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 30 · prototype

```
IDetailPropertyRow & FDetailPropertyRow::DisplayName(const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078308)

<a id="sym-1078361"></a>

## FDetailPropertyRow::ToolTip

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 31 · prototype

```
IDetailPropertyRow & FDetailPropertyRow::ToolTip(const FText & InToolTip)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078309)

<a id="sym-1078362"></a>

## FDetailPropertyRow::ShowPropertyButtons

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 32 · prototype

```
IDetailPropertyRow & FDetailPropertyRow::ShowPropertyButtons(bool bInShowPropertyButtons)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078310)

<a id="sym-1078363"></a>

## FDetailPropertyRow::EditCondition

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 33 · prototype

```
IDetailPropertyRow & FDetailPropertyRow::EditCondition(TAttribute<bool> EditConditionValue,FOnBooleanValueChanged OnEditConditionValueChanged,ECustomEditConditionMode EditConditionMode=ECustomEditConditionMode::Override)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078311)

<a id="sym-1078364"></a>

## FDetailPropertyRow::EditConditionHides

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 34 · prototype

```
IDetailPropertyRow & FDetailPropertyRow::EditConditionHides(bool bEditConditionHideValue)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078312)

<a id="sym-1078365"></a>

## FDetailPropertyRow::IsEnabled

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 35 · prototype

```
IDetailPropertyRow & FDetailPropertyRow::IsEnabled(TAttribute<bool> InIsEnabled)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078313)

<a id="sym-1078366"></a>

## FDetailPropertyRow::ShouldAutoExpand

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 36 · prototype

```
IDetailPropertyRow & FDetailPropertyRow::ShouldAutoExpand(bool bForceExpansion)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078314)

<a id="sym-1078367"></a>

## FDetailPropertyRow::Visibility

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 37 · prototype

```
IDetailPropertyRow & FDetailPropertyRow::Visibility(TAttribute<EVisibility> Visibility)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078315)

<a id="sym-1078368"></a>

## FDetailPropertyRow::OverrideResetToDefault

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 38 · prototype

```
IDetailPropertyRow & FDetailPropertyRow::OverrideResetToDefault(const FResetToDefaultOverride & ResetToDefault)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078316)

<a id="sym-1078369"></a>

## FDetailPropertyRow::DragDropHandler

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 39 · prototype

```
IDetailPropertyRow & FDetailPropertyRow::DragDropHandler(TSharedPtr<IDetailDragDropHandler> InDragDropHandler)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078317)

<a id="sym-1078370"></a>

## FDetailPropertyRow::IsExpanded

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 40 · prototype

```
bool FDetailPropertyRow::IsExpanded() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078318)

<a id="sym-1078371"></a>

## FDetailPropertyRow::CustomWidget

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 41 · prototype

```
FDetailWidgetRow & FDetailPropertyRow::CustomWidget(bool bShowChildren=false)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078324)

<a id="sym-1078372"></a>

## FDetailPropertyRow::CustomNameWidget

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 42 · prototype

```
FDetailWidgetDecl * FDetailPropertyRow::CustomNameWidget()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078325)

<a id="sym-1078373"></a>

## FDetailPropertyRow::CustomValueWidget

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 43 · prototype

```
FDetailWidgetDecl * FDetailPropertyRow::CustomValueWidget()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078326)

<a id="sym-1078374"></a>

## FDetailPropertyRow::CustomResetToDefaultWidget

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 44 · prototype

```
FDetailWidgetDecl * FDetailPropertyRow::CustomResetToDefaultWidget()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078327)

<a id="sym-1078375"></a>

## FDetailPropertyRow::GetDefaultWidgets

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 45 · prototype

```
void FDetailPropertyRow::GetDefaultWidgets(TSharedPtr<SWidget> & OutNameWidget,TSharedPtr<SWidget> & OutValueWidget,bool bAddWidgetDecoration=false)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078319)

<a id="sym-1078376"></a>

## FDetailPropertyRow::GetDefaultWidgets

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 46 · prototype

```
void FDetailPropertyRow::GetDefaultWidgets(TSharedPtr<SWidget> & OutNameWidget,TSharedPtr<SWidget> & OutValueWidget,FDetailWidgetRow & Row,bool bAddWidgetDecoration=false)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078320)

<a id="sym-1078377"></a>

## FDetailPropertyRow::GetThumbnailPool

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 49 · prototype

```
TSharedPtr<class FAssetThumbnailPool> FDetailPropertyRow::GetThumbnailPool() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078328)

Комментарий исходника

```
IPropertyTypeCustomizationUtils interface
```

<a id="sym-1078378"></a>

## FDetailPropertyRow::GetPropertyUtilities

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 50 · prototype

```
TSharedPtr<class IPropertyUtilities> FDetailPropertyRow::GetPropertyUtilities() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078329)

<a id="sym-1078379"></a>

## FDetailPropertyRow::GetRowName

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 53 · prototype

```
FName FDetailPropertyRow::GetRowName() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078338)

Комментарий исходника

```
IDetailLayoutRow interface
```

<a id="sym-1078380"></a>

## FDetailPropertyRow::GetCustomResetToDefault

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 54 · function

```
TOptional<FResetToDefaultOverride> FDetailPropertyRow::GetCustomResetToDefault() const
```

AST · строки 54–54

```
54 Возвращает CustomResetToDefault
```

<a id="sym-1078381"></a>

## FDetailPropertyRow::HasColumns

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 58 · prototype

```
bool FDetailPropertyRow::HasColumns() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078321)

Комментарий исходника

```
@return true if this row has widgets with columns
```

<a id="sym-1078382"></a>

## FDetailPropertyRow::ShowOnlyChildren

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 61 · prototype

```
bool FDetailPropertyRow::ShowOnlyChildren() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078322)

Комментарий исходника

```
@return true if this row shows only children and is not visible itself
```

<a id="sym-1078383"></a>

## FDetailPropertyRow::RequiresTick

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 64 · prototype

```
bool FDetailPropertyRow::RequiresTick() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078323)

Комментарий исходника

```
@return true if this row should be ticked
```

<a id="sym-1078384"></a>

## FDetailPropertyRow::HasExternalProperty

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 67 · function

```
bool FDetailPropertyRow::HasExternalProperty() const
```

Возвращает результат ExternalRootNode.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает ExternalRootNode.IsValid()
```

<a id="sym-1078385"></a>

## FDetailPropertyRow::SetCustomExpansionId

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 70 · function

```
void FDetailPropertyRow::SetCustomExpansionId(const FName ExpansionIdName)
```

Выполняет присваивание CustomExpansionIdName из ExpansionIdName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в CustomExpansionIdName значение ExpansionIdName
```

<a id="sym-1078386"></a>

## FDetailPropertyRow::GetCustomExpansionId

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 73 · function

```
FName FDetailPropertyRow::GetCustomExpansionId() const
```

AST · строки 73–73

```
73 Возвращает CustomExpansionIdName
```

<a id="sym-1078387"></a>

## FDetailPropertyRow::SetForceShowOnlyChildren

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 79 · function

```
void FDetailPropertyRow::SetForceShowOnlyChildren(bool bInForceShowOnlyChildren)
```

Выполняет присваивание bForceShowOnlyChildren из bInForceShowOnlyChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в bForceShowOnlyChildren значение bInForceShowOnlyChildren
```

<a id="sym-1078388"></a>

## FDetailPropertyRow::OnItemNodeInitialized

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 87 · prototype

```
void FDetailPropertyRow::OnItemNodeInitialized(TSharedRef<FDetailCategoryImpl> InParentCategory,const TAttribute<bool> & InIsParentEnabled,TSharedPtr<IDetailGroup> InParentGroup)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078335)

Комментарий исходника

```
Called when the owner node is initialized

@param InParentCategory	The category that this property is in
@param InIsParentEnabled	Whether or not our parent is enabled
```

<a id="sym-1078389"></a>

## FDetailPropertyRow::GetWidgetRow

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 90 · prototype

```
FDetailWidgetRow FDetailPropertyRow::GetWidgetRow()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078330)

Комментарий исходника

```
@return The widget row that should be displayed for this property row
```

<a id="sym-1078390"></a>

## FDetailPropertyRow::GetPropertyHandles

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 93 · prototype

```
TArrayView<TSharedPtr<IPropertyHandle>> FDetailPropertyRow::GetPropertyHandles() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078331)

Комментарий исходника

```
@return properties being customized
```

<a id="sym-1078391"></a>

## FDetailPropertyRow::GetFilterTextString

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 96 · prototype

```
FText FDetailPropertyRow::GetFilterTextString() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078332)

Комментарий исходника

```
@return the filter text associated with this row, if any
```

<a id="sym-1078392"></a>

## FDetailPropertyRow::GetPropertyNode

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 101 · function

```
TSharedPtr<FPropertyNode> FDetailPropertyRow::GetPropertyNode() const
```

AST · строки 101–101

```
101 Возвращает PropertyNode
```

<a id="sym-1078393"></a>

## FDetailPropertyRow::GetExternalRootNode

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 106 · function

```
TSharedPtr<FComplexPropertyNode> FDetailPropertyRow::GetExternalRootNode() const
```

AST · строки 106–106

```
106 Возвращает ExternalRootNode
```

<a id="sym-1078394"></a>

## FDetailPropertyRow::GetPropertyEditor

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 111 · function

```
TSharedPtr<FPropertyEditor> FDetailPropertyRow::GetPropertyEditor()
```

AST · строки 111–111

```
111 Возвращает PropertyEditor
```

<a id="sym-1078395"></a>

## FDetailPropertyRow::OnGenerateChildren

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 118 · prototype

```
void FDetailPropertyRow::OnGenerateChildren(FDetailNodeList & OutChildren)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078336)

Комментарий исходника

```
Called when children of this row should be generated

@param OutChildren	The list of children created
```

<a id="sym-1078396"></a>

## FDetailPropertyRow::GetForceAutoExpansion

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 123 · prototype

```
bool FDetailPropertyRow::GetForceAutoExpansion() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078352)

Комментарий исходника

```
@return Whether or not this row wants to force expansion
```

<a id="sym-1078397"></a>

## FDetailPropertyRow::GetPropertyVisibility

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 128 · prototype

```
EVisibility FDetailPropertyRow::GetPropertyVisibility() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078346)

Комментарий исходника

```
@return The visibility of this property
```

<a id="sym-1078398"></a>

## FDetailPropertyRow::MakeExternalPropertyRowCustomization

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 130 · prototype

```
void FDetailPropertyRow::MakeExternalPropertyRowCustomization(TSharedPtr<FStructOnScope> StructData,FName PropertyName,TSharedRef<FDetailCategoryImpl> ParentCategory,struct FDetailLayoutCustomization & OutCustomization,const FAddPropertyParams & Parameters)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078342)

<a id="sym-1078399"></a>

## FDetailPropertyRow::MakeExternalPropertyRowCustomization

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 131 · prototype

```
void FDetailPropertyRow::MakeExternalPropertyRowCustomization(TSharedPtr<IStructureDataProvider> StructDataProvider,FName PropertyName,TSharedRef<FDetailCategoryImpl> ParentCategory,struct FDetailLayoutCustomization & OutCustomization,const FAddPropertyParams & Parameters)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078343)

<a id="sym-1078400"></a>

## FDetailPropertyRow::MakeExternalPropertyRowCustomization

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 132 · prototype

```
void FDetailPropertyRow::MakeExternalPropertyRowCustomization(const TArray<UObject * > & InObjects,FName PropertyName,TSharedRef<FDetailCategoryImpl> ParentCategory,struct FDetailLayoutCustomization & OutCustomization,const FAddPropertyParams & Parameters)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078344)

<a id="sym-1078401"></a>

## FDetailPropertyRow::MakeChildPropertyRowCustomization

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 133 · prototype

```
void FDetailPropertyRow::MakeChildPropertyRowCustomization(TSharedRef<IPropertyHandle> PropertyHandle,TSharedPtr<IStructureDataProvider> StructDataProvider,FName PropertyName,TSharedRef<FDetailCategoryImpl> ParentCategory,struct FDetailLayoutCustomization & OutCustomization,const FAddPropertyParams & Parameters,const FText & DisplayNameOverride=FText ())
```

[Разбор связанной реализации](symbols-1079.md#sym-1078345)

<a id="sym-1078402"></a>

## FDetailPropertyRow::MakeNameOrKeyWidget

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 139 · prototype

```
void FDetailPropertyRow::MakeNameOrKeyWidget(FDetailWidgetRow & Row,const TSharedPtr<FDetailWidgetRow> InCustomRow) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078356)

Комментарий исходника

```
Makes a name widget or key widget for the tree
```

<a id="sym-1078403"></a>

## FDetailPropertyRow::MakeValueWidget

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 144 · prototype

```
void FDetailPropertyRow::MakeValueWidget(FDetailWidgetRow & Row,const TSharedPtr<FDetailWidgetRow> InCustomRow,bool bAddWidgetDecoration=true) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078357)

Комментарий исходника

```
Makes the value widget for the tree
```

<a id="sym-1078404"></a>

## FDetailPropertyRow::SetWidgetRowProperties

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 149 · prototype

```
void FDetailPropertyRow::SetWidgetRowProperties(FDetailWidgetRow & Row) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078355)

Комментарий исходника

```
Set the given widget row's custom properties. Note: Should be called before MakeNameOrKeyWidget and MakeValueWidget.
```

<a id="sym-1078405"></a>

## FDetailPropertyRow::HasEditCondition

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 154 · prototype

```
bool FDetailPropertyRow::HasEditCondition() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078347)

Комментарий исходника

```
@return true if this row has an edit condition
```

<a id="sym-1078406"></a>

## FDetailPropertyRow::GetEnabledState

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 159 · prototype

```
bool FDetailPropertyRow::GetEnabledState() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078348)

Комментарий исходника

```
@return Whether or not this row is enabled
```

<a id="sym-1078407"></a>

## FDetailPropertyRow::IsEditConditionMet

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 164 · prototype

```
bool FDetailPropertyRow::IsEditConditionMet() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078349)

Комментарий исходника

```
@return true if this row's edit condition has been met
```

<a id="sym-1078408"></a>

## FDetailPropertyRow::IsOnlyVisibleWhenEditConditionMet

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 169 · prototype

```
bool FDetailPropertyRow::IsOnlyVisibleWhenEditConditionMet() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078350)

Комментарий исходника

```
@return true if this row should be shown/hidden based on the edit condition state
```

<a id="sym-1078409"></a>

## FDetailPropertyRow::GetTypeInterface

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 179 · prototype

```
TSharedPtr<IPropertyTypeCustomization> & FDetailPropertyRow::GetTypeInterface()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078351)

Комментарий исходника

```
Looks up and caches (if not already) the associated type interface, and then returns it.
Could be null/invalid if no customization was specified for this row.

Creating the CustomTypeInterface on demand, instead of at construction, allows for 
IDetailCustomization's to override custom property type layouts via a IDetailLayoutBuilder.
```

<a id="sym-1078410"></a>

## FDetailPropertyRow::GenerateChildrenForPropertyNode

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 187 · prototype

```
void FDetailPropertyRow::GenerateChildrenForPropertyNode(TSharedPtr<FPropertyNode> & RootPropertyNode,FDetailNodeList & OutChildren)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078337)

Комментарий исходника

```
Generates children for the property node

@param RootPropertyNode	The property node to generate children for (May be a child of the property node being stored)
@param OutChildren	The list of children created
```

<a id="sym-1078411"></a>

## FDetailPropertyRow::MakePropertyEditor

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 196 · prototype

```
TSharedRef<FPropertyEditor> FDetailPropertyRow::MakePropertyEditor(const TSharedRef<FPropertyNode> & InPropertyNode,const TSharedRef<IPropertyUtilities> & PropertyUtilities,TSharedPtr<FPropertyEditor> & InEditor)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078339)

Комментарий исходника

```
Makes a property editor from the property node on this row

@param InPropertyNode	The node to create the editor for
@param PropertyUtilities	Utilities for the property editor
@param InEditor			The editor we wish to create if it does not yet exist.
```

<a id="sym-1078412"></a>

## FDetailPropertyRow::GetPropertyCustomization

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 205 · prototype

```
TSharedPtr<IPropertyTypeCustomization> FDetailPropertyRow::GetPropertyCustomization(const TSharedRef<FPropertyNode> & InPropertyNode,const TSharedRef<FDetailCategoryImpl> & InParentCategory)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078340)

Комментарий исходника

```
Gets the property customization for the specified node

@param	InPropertyNode		The node to check for customizations
@param	InParentCategory	The node's parent category
@return	The property customization for the node, or null if one does not exist
```

<a id="sym-1078413"></a>

## FDetailPropertyRow::NeedsKeyNode

Source/Editor/PropertyEditor/Private/DetailPropertyRow.h, строка 208 · prototype

```
bool FDetailPropertyRow::NeedsKeyNode(TSharedRef<FPropertyNode> InPropertyNode,TSharedRef<FDetailCategoryImpl> InParentCategory)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078307)

Комментарий исходника

```
Does the given property node require a key node to be created, or is a key property editor sufficient?
```

<a id="sym-1078414"></a>

## UDetailRowMenuContextPrivate::GetRowWidget

Source/Editor/PropertyEditor/Private/DetailRowMenuContextPrivate.h, строка 19 · function

```
TSharedPtr<RowType> UDetailRowMenuContextPrivate::GetRowWidget() const
```

AST · строки 19–31

```
21 Если (const TWeakPtr<RowType> RowContextWeak = StaticCastWeakPtr<RowType>(Row); RowContextWeak.IsValid())
24   Если (TSharedPtr<RowType> RowContext = RowContextWeak.Pin())
26     Возвращает RowContext
30 Возвращает nullptr
```

<a id="sym-1078415"></a>

## FDetailTreeNode::CreateNodeWidgets

Source/Editor/PropertyEditor/Private/DetailTreeNode.cpp, строка 9 · function

```
FNodeWidgets FDetailTreeNode::CreateNodeWidgets() const
```

AST · строки 9–47

```
11 Объявляет — FDetailWidgetRow Row;
12 Вызывает GenerateStandaloneWidget(Row)
14 Объявляет — FNodeWidgets Widgets;
16 Если (Row.HasAnyContent())
18   Если (Row.HasColumns())
20     Записывает в Widgets.NameWidget значение Row.NameWidget.Widget
21     Записывает в Widgets.NameWidgetLayoutData значение FNodeWidgetLayoutData( Row.NameWidget.HorizontalAlignment, Row.NameWidget.VerticalAlignment, Row.NameWidget.MinWidth, Row.NameWidget.MaxWidth)
23     Записывает в Widgets.ValueWidget значение Row.ValueWidget.Widget
24     Записывает в Widgets.ValueWidgetLayoutData значение FNodeWidgetLayoutData( Row.ValueWidget.HorizontalAlignment, Row.ValueWidget.VerticalAlignment, Row.ValueWidget.MinWidth, Row.ValueWidget.MaxWidth)
27   Иначе
29     Записывает в Widgets.WholeRowWidget значение Row.WholeRowWidget.Widget
30     Записывает в Widgets.WholeRowWidgetLayoutData значение FNodeWidgetLayoutData( Row.WholeRowWidget.HorizontalAlignment, Row.WholeRowWidget.VerticalAlignment, Row.WholeRowWidget.MinWidth, Row.WholeRowWidget.MaxWidth)
34   Записывает в Widgets.EditConditionWidget значение SNew(SEditConditionWidget) .EditConditionValue(Row.EditConditionValue) .OnEditConditionValueChanged(Row.OnEditConditionValueChanged)
39 Записывает в Widgets.Actions.CopyMenuAction значение Row.CopyMenuAction
40 Записывает в Widgets.Actions.PasteMenuAction значение Row.PasteMenuAction
41 Перебор — for (const FDetailWidgetRow::FCustomMenuData& CustomMenuItem : Row.CustomMenuItems)
43   Вызывает Widgets.Actions.CustomMenuItems.Add(FNodeWidgetActionsCustomMenuData(CustomMenuItem.Action, CustomMenuItem.Name, CustomMenuItem.Tooltip, CustomMenuItem.SlateIcon))
46 Возвращает Widgets
```

<a id="sym-1078416"></a>

## FDetailTreeNode::GetChildren

Source/Editor/PropertyEditor/Private/DetailTreeNode.cpp, строка 49 · function

```
void FDetailTreeNode::GetChildren(TArray<TSharedRef<IDetailTreeNode>> & OutChildren,const bool & bInIgnoreVisibility)
```

AST · строки 49–57

```
51 Объявляет — FDetailNodeList Children;
52 Вызывает GetChildren(Children, bInIgnoreVisibility)
54 Вызывает OutChildren.Reset(Children.Num())
56 Вызывает OutChildren.Append(Children)
```

<a id="sym-1078417"></a>

## FDetailTreeNode::GetPropertyNodeBaseStructure

Source/Editor/PropertyEditor/Private/DetailTreeNode.cpp, строка 59 · function

```
const UStruct * FDetailTreeNode::GetPropertyNodeBaseStructure(const FPropertyNode * PropertyNode)
```

AST · строки 59–83

```
61 Цикл с условием — while (PropertyNode)
63   Если (const FComplexPropertyNode* ComplexNode = PropertyNode->AsComplexNode())
65     Возвращает ComplexNode->GetBaseStructure()
67   Иначе
67     Если (const FProperty* CurrentProperty = PropertyNode->GetProperty())
69       Объявляет — FFieldClass* PropertyClass = CurrentProperty->GetClass();
70       Если (PropertyClass == FStructProperty::StaticClass())
73         Возвращает static_cast<const FStructProperty*>(CurrentProperty)->Struct
80   Записывает в PropertyNode значение PropertyNode->GetParentNode()
82 Возвращает nullptr
```

<a id="sym-1078418"></a>

## FDetailTreeNode::GetParentBaseStructure

Source/Editor/PropertyEditor/Private/DetailTreeNode.cpp, строка 85 · function

```
const UStruct * FDetailTreeNode::GetParentBaseStructure() const
```

AST · строки 85–125

```
87 Если (TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode())
90   Если (const UStruct* BaseStructure = GetPropertyNodeBaseStructure(PropertyNode->GetParentNode()))
92     Возвращает BaseStructure
96 Объявляет — TWeakPtr<FDetailTreeNode> CurrentParentNode = GetParentNode();
97 Цикл с условием — while (TSharedPtr<FDetailTreeNode> PinnedParent = CurrentParentNode.Pin())
99   Если (TSharedPtr<FPropertyNode> PropertyNode = PinnedParent->GetPropertyNode())
102     Если (const UStruct* BaseStructure = GetPropertyNodeBaseStructure(PropertyNode.Get()))
104       Возвращает BaseStructure
107   Записывает в CurrentParentNode значение PinnedParent->GetParentNode()
111 Если (TSharedPtr<FDetailCategoryImpl> ParentCategory = GetParentCategory())
113   Возвращает ParentCategory->GetParentLayout().GetBaseClass()
117 Перебор — for (TWeakObjectPtr<UObject> Selected : GetDetailsViewSharedPtr()->GetSelectedObjects())
119   Если (UObject* Object = Selected.Get())
121     Возвращает Object->GetClass()
124 Возвращает nullptr
```

<a id="sym-1078419"></a>

## FDetailWidgetRow::FCustomMenuData::GetEntryName

Source/Editor/PropertyEditor/Private/DetailWidgetRow.cpp, строка 9 · function

```
const FName FDetailWidgetRow::FCustomMenuData::GetEntryName() const
```

Границы Ctags · строки 9–17

```
11 Если (!EntryName.IsNone())
13   Возвращает EntryName
16 Возвращает FName(Name.ToString().Replace(TEXT(" "), TEXT("")))
```

<a id="sym-1078420"></a>

## FConstructPropertyUpdatedWidgetBuilderArgs::~FConstructPropertyUpdatedWidgetBuilderArgs

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 19 · prototype

```
FConstructPropertyUpdatedWidgetBuilderArgs::~FConstructPropertyUpdatedWidgetBuilderArgs()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1078421"></a>

## FDetailsDisplayManager::FDetailsDisplayManager

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 21 · function

```
FDetailsDisplayManager::FDetailsDisplayManager()
```

AST · строки 21–24

```
21 Инициализирует — : bIsOuterCategory(false)
23 Записывает в PrimaryStyleKey значение SDetailsView::GetPrimaryDetailsViewStyleKey()
```

<a id="sym-1078422"></a>

## FDetailsDisplayManager::~FDetailsDisplayManager

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 26 · function

```
FDetailsDisplayManager::~FDetailsDisplayManager()
```

Передаёт управление OnDetailsNeedsUpdate.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает OnDetailsNeedsUpdate.Unbind()
```

<a id="sym-1078423"></a>

## FDetailsDisplayManager::OverrideCreateCategoryNodes

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 31 · function

```
TOptional<bool> FDetailsDisplayManager::OverrideCreateCategoryNodes() const
```

AST · строки 31–34

```
33 Возвращает TOptional<bool>()
```

<a id="sym-1078424"></a>

## FDetailsDisplayManager::ShouldHideComponentEditor

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 36 · function

```
bool FDetailsDisplayManager::ShouldHideComponentEditor()
```

AST · строки 36–39

```
38 Возвращает !GetForceShowSubObjectEditor()
```

<a id="sym-1078425"></a>

## FDetailsDisplayManager::ShouldShowCategoryMenu

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 41 · function

```
bool FDetailsDisplayManager::ShouldShowCategoryMenu()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-1078426"></a>

## FDetailsDisplayManager::GetCategoryMenu

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 46 · function

```
TSharedPtr<SWidget> FDetailsDisplayManager::GetCategoryMenu(FName InCategoryObjectName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 46–49

```
48 Возвращает nullptr
```

<a id="sym-1078427"></a>

## FDetailsDisplayManager::UpdateView

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 51 · function

```
void FDetailsDisplayManager::UpdateView() const
```

Передаёт управление OnDetailsNeedsUpdate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает OnDetailsNeedsUpdate.ExecuteIfBound()
```

<a id="sym-1078428"></a>

## FDetailsDisplayManager::GetDetailsViewStyleKey

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 56 · function

```
const FDetailsViewStyleKey & FDetailsDisplayManager::GetDetailsViewStyleKey() const
```

Границы Ctags · строки 56–59

```
58 Возвращает PrimaryStyleKey
```

<a id="sym-1078429"></a>

## FDetailsDisplayManager::SetIsOuterCategory

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 61 · function

```
void FDetailsDisplayManager::SetIsOuterCategory(bool bInIsOuterCategory)
```

Выполняет присваивание bIsOuterCategory из bInIsOuterCategory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в bIsOuterCategory значение bInIsOuterCategory
```

<a id="sym-1078430"></a>

## FDetailsDisplayManager::GetDetailsViewStyle

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 66 · function

```
const FDetailsViewStyle * FDetailsDisplayManager::GetDetailsViewStyle() const
```

AST · строки 66–70

```
68 Объявляет — const FDetailsViewStyle* ViewStyle = FDetailsViewStyle::GetStyle(GetDetailsViewStyleKey());
69 Возвращает ViewStyle
```

<a id="sym-1078431"></a>

## FDetailsDisplayManager::GetTablePadding

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 72 · function

```
FMargin FDetailsDisplayManager::GetTablePadding() const
```

AST · строки 72–76

```
74 Объявляет — const FDetailsViewStyle* Style = GetDetailsViewStyle();
75 Возвращает Style ? Style->GetTablePadding(bIsScrollBarNeeded) : 0
```

<a id="sym-1078432"></a>

## FDetailsDisplayManager::ConstructDetailTreeOverlay

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 78 · function

```
TSharedRef<SWidget> FDetailsDisplayManager::ConstructDetailTreeOverlay()
```

AST · строки 78–81

```
80 Возвращает SNullWidget::NullWidget
```

<a id="sym-1078433"></a>

## FDetailsDisplayManager::UpdatePropertyForCategory

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 83 · function

```
void FDetailsDisplayManager::UpdatePropertyForCategory(FName InCategoryObjectName,FProperty * Property,bool bAddProperty)
```

AST · строки 83–103

```
85 Объявляет — TSet<FProperty*> Set;
86 Объявляет — const TSet<FProperty*>* PropertySetPtr = CategoryNameToUpdatePropertySetMap.Find(InCategoryObjectName);
88 Если ( PropertySetPtr )
90   Записывает в Set значение *PropertySetPtr
93 Если ( bAddProperty )
95   Вызывает Set.Add(Property )
97 Иначе
99   Вызывает Set.Remove( Property )
102 Вызывает CategoryNameToUpdatePropertySetMap.Emplace(InCategoryObjectName, Set)
```

<a id="sym-1078434"></a>

## FDetailsDisplayManager::GetCategoryHasAnyUpdatedProperties

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 105 · function

```
bool FDetailsDisplayManager::GetCategoryHasAnyUpdatedProperties(FName InCategoryObjectName) const
```

AST · строки 105–113

```
107 Если ( const TSet<FProperty*>* PropertySetPtr = CategoryNameToUpdatePropertySetMap.Find(InCategoryObjectName) )
109   Объявляет — TSet<FProperty*> Set = *PropertySetPtr;
110   Возвращает Set.Num() > 0
112 Возвращает false
```

<a id="sym-1078435"></a>

## FDetailsDisplayManager::ShowEmptyCategoryIfRootUObjectHasNoPropertyData

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 115 · function

```
bool FDetailsDisplayManager::ShowEmptyCategoryIfRootUObjectHasNoPropertyData(UObject * InNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–118

```
117 Возвращает false
```

<a id="sym-1078436"></a>

## FDetailsDisplayManager::AddEmptyCategoryToDetailLayoutIfNeeded

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 121 · function

```
bool FDetailsDisplayManager::AddEmptyCategoryToDetailLayoutIfNeeded(TSharedRef<FComplexPropertyNode> Node,TSharedRef<FDetailLayoutBuilderImpl> DetailLayoutBuilder)
```

AST · строки 121–158

```
124 Если (FObjectPropertyNode* ObjectPropertyNode = Node->AsObjectNode())
127   Объявляет — UObject* UObjectForCategory = nullptr;
129   Объявляет — const bool bPropertyNodeHasOneUObject = ObjectPropertyNode && ObjectPropertyNode->GetNumObjects() == 1;
130   Если ( bPropertyNodeHasOneUObject )
132     Записывает в UObjectForCategory значение ObjectPropertyNode->GetUObject(0)
135   Если (UObjectForCategory && /* we're supposed to show an empty category for this particular object if it has no UProperties */ ShowEmptyCategoryIfRootUObjectHasNoPropertyData(UObjectForCategory) && UObjectForCategory->GetClass())
141     Объявляет — const FText UObjectClassNameDisplayText = UObjectForCategory->GetClass()->GetDisplayNameText();
144     Объявляет — const FName UObjectClassName = UObjectForCategory->GetClass()->GetFName();
146     Объявляет — FDetailCategoryImpl& EmptyCategory = DetailLayoutBuilder->DefaultCategory( UObjectClassName );
147     Вызывает EmptyCategory.SetDisplayName(UObjectClassName, UObjectClassNameDisplayText)
152     Вызывает EmptyCategory.AddPropertyNode(Node, UObjectClassName)
153     Вызывает EmptyCategory.SetIsEmpty(true)
154     Возвращает true
157 Возвращает false
```

<a id="sym-1078437"></a>

## FDetailsDisplayManager::GetPropertyUpdatedWidget

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 160 · function

```
TSharedPtr<FPropertyUpdatedWidgetBuilder> FDetailsDisplayManager::GetPropertyUpdatedWidget(FResetToDefault ResetToDefault,bool bIsCategoryUpdateWidget,FName InCategoryObjectName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 160–163

```
162 Возвращает nullptr
```

<a id="sym-1078438"></a>

## FDetailsDisplayManager::GetPropertyUpdatedWidget

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 165 · function

```
TSharedPtr<FPropertyUpdatedWidgetBuilder> FDetailsDisplayManager::GetPropertyUpdatedWidget(FResetToDefault ResetToDefault,TSharedRef<FEditPropertyChain> Chain,FName InCategoryObjectName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 165–168

```
167 Возвращает nullptr
```

<a id="sym-1078439"></a>

## FDetailsDisplayManager::CanConstructPropertyUpdatedWidgetBuilder

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 170 · function

```
bool FDetailsDisplayManager::CanConstructPropertyUpdatedWidgetBuilder() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–173

```
172 Возвращает false
```

<a id="sym-1078440"></a>

## FDetailsDisplayManager::ConstructPropertyUpdatedWidgetBuilder

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 175 · function

```
TSharedPtr<FPropertyUpdatedWidgetBuilder> FDetailsDisplayManager::ConstructPropertyUpdatedWidgetBuilder(const FConstructPropertyUpdatedWidgetBuilderArgs & Args)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 175–178

```
177 Возвращает nullptr
```

<a id="sym-1078441"></a>

## FDetailsDisplayManager::GetIsScrollBarNeeded

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 180 · function

```
bool FDetailsDisplayManager::GetIsScrollBarNeeded() const
```

AST · строки 180–183

```
182 Возвращает bIsScrollBarNeeded
```

<a id="sym-1078442"></a>

## FDetailsDisplayManager::SetIsScrollBarNeeded

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 185 · function

```
void FDetailsDisplayManager::SetIsScrollBarNeeded(bool bInIsScrollBarNeeded)
```

Выполняет присваивание bIsScrollBarNeeded из bInIsScrollBarNeeded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–188

```
187 Записывает в bIsScrollBarNeeded значение bInIsScrollBarNeeded
```

<a id="sym-1078443"></a>

## FDetailsDisplayManager::GetForceShowSubObjectEditor

Source/Editor/PropertyEditor/Private/DetailsDisplayManager.cpp, строка 190 · function

```
bool FDetailsDisplayManager::GetForceShowSubObjectEditor()
```

Возвращает результат CVarForceShowComponentEditor.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает CVarForceShowComponentEditor.GetValueOnAnyThread()
```

<a id="sym-1078444"></a>

## FDetailsNameWidgetOverrideCustomization::FDetailsNameWidgetOverrideCustomization

Source/Editor/PropertyEditor/Private/DetailsNameWidgetOverrideCustomization.cpp, строка 7 · function

```
FDetailsNameWidgetOverrideCustomization::FDetailsNameWidgetOverrideCustomization()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1078445"></a>

## FDetailsNameWidgetOverrideCustomization::CustomizeName

Source/Editor/PropertyEditor/Private/DetailsNameWidgetOverrideCustomization.cpp, строка 11 · function

```
TSharedRef<SWidget> FDetailsNameWidgetOverrideCustomization::CustomizeName(TSharedRef<SWidget> InnerNameContent,FPropertyPath & Path)
```

AST · строки 11–14

```
13 Возвращает InnerNameContent
```

<a id="sym-1078446"></a>

## UDetailsConfig::Initialize

Source/Editor/PropertyEditor/Private/DetailsViewConfig.cpp, строка 11 · function

```
void UDetailsConfig::Initialize()
```

AST · строки 11–18

```
13 Если (Instance == nullptr)
15   Записывает в Instance значение NewObject<UDetailsConfig>()
16   Вызывает Instance->AddToRoot()
```

<a id="sym-1078447"></a>

## UDetailsConfig::Get

Source/Editor/PropertyEditor/Private/DetailsViewConfig.cpp, строка 20 · function

```
UDetailsConfig * UDetailsConfig::Get()
```

AST · строки 20–23

```
22 Возвращает Instance
```

<a id="sym-1078448"></a>

## UDetailsConfig::Initialize

Source/Editor/PropertyEditor/Private/DetailsViewConfig.h, строка 89 · prototype

```
void UDetailsConfig::Initialize()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078446)

<a id="sym-1078449"></a>

## UDetailsConfig::Get

Source/Editor/PropertyEditor/Private/DetailsViewConfig.h, строка 90 · prototype

```
UDetailsConfig * UDetailsConfig::Get()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078447)

<a id="sym-1078450"></a>

## FDetailsViewDefaultObjectFilter::FDetailsViewDefaultObjectFilter

Source/Editor/PropertyEditor/Private/DetailsViewGenericObjectFilter.cpp, строка 10 · function

```
FDetailsViewDefaultObjectFilter::FDetailsViewDefaultObjectFilter(bool bInAllowMultipleRoots)
```

AST · строки 10–13

```
11 Инициализирует — : bAllowMultipleRoots(bInAllowMultipleRoots)
12 Пустое тело функции.
```

<a id="sym-1078451"></a>

## FDetailsViewDefaultObjectFilter::FilterObjects

Source/Editor/PropertyEditor/Private/DetailsViewGenericObjectFilter.cpp, строка 15 · function

```
TArray<FDetailsViewObjectRoot> FDetailsViewDefaultObjectFilter::FilterObjects(const TArray<UObject * > & SourceObjects)
```

AST · строки 15–32

```
17 Объявляет — TArray<FDetailsViewObjectRoot> Roots;
18 Если (bAllowMultipleRoots)
20   Вызывает Roots.Reserve(SourceObjects.Num())
21   Перебор — for (UObject* Object : SourceObjects)
23     Вызывает Roots.Emplace(Object)
26 Иначе
28   Вызывает Roots.Emplace(SourceObjects)
31 Возвращает Roots
```

<a id="sym-1078452"></a>

## FDetailsViewDefaultObjectFilter::FDetailsViewDefaultObjectFilter

Source/Editor/PropertyEditor/Private/DetailsViewGenericObjectFilter.h, строка 16 · prototype

```
FDetailsViewDefaultObjectFilter::FDetailsViewDefaultObjectFilter(bool bInAllowMultipleRoots)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078450)

<a id="sym-1078453"></a>

## FDetailsViewDefaultObjectFilter::FilterObjects

Source/Editor/PropertyEditor/Private/DetailsViewGenericObjectFilter.h, строка 21 · prototype

```
TArray<FDetailsViewObjectRoot> FDetailsViewDefaultObjectFilter::FilterObjects(const TArray<UObject * > & SourceObjects)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078451)

Комментарий исходника

```
FDetailsViewObjectFilter interface
```

<a id="sym-1078454"></a>

## FDetailsViewPropertyGenerationUtilities::FDetailsViewPropertyGenerationUtilities

Source/Editor/PropertyEditor/Private/DetailsViewPropertyGenerationUtilities.cpp, строка 5 · function

```
FDetailsViewPropertyGenerationUtilities::FDetailsViewPropertyGenerationUtilities(SDetailsViewBase & InDetailsView)
```

AST · строки 5–8

```
6 Инициализирует — : DetailsViewPtr(StaticCastWeakPtr<SDetailsViewBase>(InDetailsView.AsWeak()))
7 Пустое тело функции.
```

<a id="sym-1078455"></a>

## FDetailsViewPropertyGenerationUtilities::GetInstancedPropertyTypeLayoutMap

Source/Editor/PropertyEditor/Private/DetailsViewPropertyGenerationUtilities.cpp, строка 10 · function

```
const FCustomPropertyTypeLayoutMap & FDetailsViewPropertyGenerationUtilities::GetInstancedPropertyTypeLayoutMap() const
```

Границы Ctags · строки 10–19

```
12 Если (TSharedPtr<SDetailsViewBase> DetailsView = DetailsViewPtr.Pin())
14   Возвращает DetailsView->GetCustomPropertyTypeLayoutMap()
17 Объявляет — static FCustomPropertyTypeLayoutMap Empty;
18 Возвращает Empty
```

<a id="sym-1078456"></a>

## FDetailsViewPropertyGenerationUtilities::RebuildTreeNodes

Source/Editor/PropertyEditor/Private/DetailsViewPropertyGenerationUtilities.cpp, строка 21 · function

```
void FDetailsViewPropertyGenerationUtilities::RebuildTreeNodes()
```

AST · строки 21–27

```
23 Если (TSharedPtr<SDetailsViewBase> DetailsView = DetailsViewPtr.Pin())
25   Вызывает DetailsView->RerunCurrentFilter()
```

<a id="sym-1078457"></a>

## FDetailsViewPropertyGenerationUtilities::FDetailsViewPropertyGenerationUtilities

Source/Editor/PropertyEditor/Private/DetailsViewPropertyGenerationUtilities.h, строка 12 · prototype

```
FDetailsViewPropertyGenerationUtilities::FDetailsViewPropertyGenerationUtilities(SDetailsViewBase & InDetailsView)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078454)

<a id="sym-1078458"></a>

## FDetailsViewPropertyGenerationUtilities::GetInstancedPropertyTypeLayoutMap

Source/Editor/PropertyEditor/Private/DetailsViewPropertyGenerationUtilities.h, строка 14 · prototype

```
const FCustomPropertyTypeLayoutMap & FDetailsViewPropertyGenerationUtilities::GetInstancedPropertyTypeLayoutMap() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078455)

Комментарий исходника

```
IPropertyGenerationUtilities interface
```

<a id="sym-1078459"></a>

## FDetailsViewPropertyGenerationUtilities::RebuildTreeNodes

Source/Editor/PropertyEditor/Private/DetailsViewPropertyGenerationUtilities.h, строка 15 · prototype

```
void FDetailsViewPropertyGenerationUtilities::RebuildTreeNodes()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078456)

<a id="sym-1078460"></a>

## FOverridesWidgetStyleKey::GetConstStyleBrush

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 17 · function

```
const FSlateBrush & FOverridesWidgetStyleKey::GetConstStyleBrush() const
```

Границы Ctags · строки 17–22

```
19 Объявляет — const FSlateBrush* ImageBrush = FAppStyle::GetBrush( *(TEXT("DetailsView.") + Name.ToString()) );
20 Вызывает checkf(ImageBrush, TEXT("Expecting a valid brush"))
21 Возвращает *ImageBrush
```

<a id="sym-1078461"></a>

## FOverridesWidgetStyleKey::GetConstStyleBrushHovered

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 24 · function

```
const FSlateBrush & FOverridesWidgetStyleKey::GetConstStyleBrushHovered() const
```

Границы Ctags · строки 24–29

```
26 Объявляет — const FSlateBrush* ImageBrush = FAppStyle::GetBrush( *(TEXT("DetailsView.") + Name.ToString() + TEXT(".Hovered")) );
27 Вызывает checkf(ImageBrush, TEXT("Expecting a valid brush"))
28 Возвращает *ImageBrush
```

<a id="sym-1078462"></a>

## FOverridesWidgetStyleKey::GetToolTipText

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 31 · function

```
FText FOverridesWidgetStyleKey::GetToolTipText(bool bIsCategory) const
```

Выбирает возвращаемое выражение по условию bIsCategory. При истинном условии вычисляется CategoryTooltip, при ложном — PropertyTooltip.

AST · строки 31–34

```
33 Возвращает bIsCategory ? CategoryTooltip : PropertyTooltip
```

<a id="sym-1078463"></a>

## FOverridesWidgetStyleKeys::Initialize

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 36 · function

```
void FOverridesWidgetStyleKeys::Initialize()
```

AST · строки 36–45

```
38 Вызывает OverridesWidgetStyleKeys.Add( MakeShared<FOverridesWidgetStyleKey>(Here()))
39 Вызывает OverridesWidgetStyleKeys.Add( MakeShared<FOverridesWidgetStyleKey>(Inside()))
40 Вызывает OverridesWidgetStyleKeys.Add( MakeShared<FOverridesWidgetStyleKey>(HereInside()))
41 Вызывает OverridesWidgetStyleKeys.Add( MakeShared<FOverridesWidgetStyleKey>(Added()))
42 Вызывает OverridesWidgetStyleKeys.Add( MakeShared<FOverridesWidgetStyleKey>(Removed()))
43 Вызывает OverridesWidgetStyleKeys.Add( MakeShared<FOverridesWidgetStyleKey>(None()))
44 Вызывает OverridesWidgetStyleKeys.Add( MakeShared<FOverridesWidgetStyleKey>(Inherited()))
```

<a id="sym-1078464"></a>

## FOverridesWidgetStyleKeys::Here

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 47 · function

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::Here()
```

Границы Ctags · строки 47–56

```
49 Объявляет — static const FOverridesWidgetStyleKey Here{"OverrideHere", EOverriddenState::AllOverridden, false, LOCTEXT("HereCategoryTooltip", "This component has been overridden."), LOCTEXT("HerePropertyTooltip", "This property has been overridden.") };
55 Возвращает Here
```

<a id="sym-1078465"></a>

## FOverridesWidgetStyleKeys::Added

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 58 · function

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::Added()
```

Границы Ctags · строки 58–67

```
60 Объявляет — static const FOverridesWidgetStyleKey Added{"OverrideAdded", EOverriddenState::Added, TOptional<bool>(), LOCTEXT("AddedCategoryTooltip", "This component has been added."), LOCTEXT("AddedPropertyTooltip", "This property has been added.") };
66 Возвращает Added
```

<a id="sym-1078466"></a>

## FOverridesWidgetStyleKeys::None

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 69 · function

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::None()
```

Границы Ctags · строки 69–78

```
71 Объявляет — static const FOverridesWidgetStyleKey None{"OverrideNone", EOverriddenState::NoOverrides, TOptional<bool>(), LOCTEXT("NoneCategoryTooltip", "No override."), LOCTEXT("NonePropertyTooltip", "No override.") };
77 Возвращает None
```

<a id="sym-1078467"></a>

## FOverridesWidgetStyleKeys::Removed

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 80 · function

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::Removed()
```

Границы Ctags · строки 80–84

```
82 Объявляет — static const FOverridesWidgetStyleKey Removed{"OverrideRemoved"};
83 Возвращает Removed
```

<a id="sym-1078468"></a>

## FOverridesWidgetStyleKeys::Inside

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 86 · function

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::Inside()
```

Границы Ctags · строки 86–95

```
88 Объявляет — static const FOverridesWidgetStyleKey Inside{"OverrideInside", EOverriddenState::HasOverrides, TOptional<bool>(), LOCTEXT("InsideCategoryTooltip", "At least one of this component's properties has been overridden."), LOCTEXT("InsidePropertyTooltip", "At least one of this property's values has been overridden.") };
94 Возвращает Inside
```

<a id="sym-1078469"></a>

## FOverridesWidgetStyleKeys::HereInside

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 97 · function

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::HereInside()
```

Границы Ctags · строки 97–101

```
99 Объявляет — static const FOverridesWidgetStyleKey HereInside{"OverrideHereInside" };
100 Возвращает HereInside
```

<a id="sym-1078470"></a>

## FOverridesWidgetStyleKeys::Inherited

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 103 · function

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::Inherited()
```

Границы Ctags · строки 103–112

```
105 Объявляет — static const FOverridesWidgetStyleKey Inherited{"OverrideInherited", EOverriddenState::AllOverridden, true, LOCTEXT("InheritedCategoryTooltip", "This component's parent entity has been overridden."), LOCTEXT("InheritedPropertyTooltip", "This property's parent component has been overridden.") };
111 Возвращает Inherited
```

<a id="sym-1078471"></a>

## FOverridesWidgetStyleKeys::GetKeys

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 114 · function

```
TArray<TSharedRef<const FOverridesWidgetStyleKey>> FOverridesWidgetStyleKeys::GetKeys()
```

AST · строки 114–117

```
116 Возвращает OverridesWidgetStyleKeys
```

<a id="sym-1078472"></a>

## FOverridesWidgetStyleKey::GetVisibilityAttribute

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 119 · function

```
TAttribute<EVisibility> FOverridesWidgetStyleKey::GetVisibilityAttribute(const TSharedPtr<FEditPropertyChain> & PropertyChain,TWeakObjectPtr<UObject> & OverriddenObjectWeakPtr) const
```

AST · строки 119–149

```
121 Объявляет — static FOverridableManager& Manager = FOverridableManager::Get();
123 Возвращает TAttribute<EVisibility>::CreateLambda( [ this, PropertyChain, OverriddenObjectWeakPtr ] () { const bool bIsProperty = PropertyChain.IsValid(); if ( OverriddenObjectWeakPtr.IsValid() ) { UObject* OverriddenObject = OverriddenObjectWeakPtr.Get(); FPropertyVisitorPath Path; if (bIsProperty) { Path = FPropertyVisitorPath(FPropertyChangedEvent(nullptr), *PropertyChain.Get()); } bool bInherited = false; const bool bIsVisible = VisibleOverriddenState.GetValue() == Manager.GetOverriddenState(OverriddenObject, &UE::PropertyVisibility::ConsiderPropertyForOverriddenState, Path, &bInherited) && (!bStateInherited.IsSet() || bStateInherited.GetValue() == bInherited); if (bIsVisible) { return EVisibility::Visible; } } return EVisibility::Collapsed; })
```

<a id="sym-1078473"></a>

## FOverridesWidgetStyleKey::GetVisibilityAttribute::__anond1fe68430102

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 124 · function

```
FOverridesWidgetStyleKey::GetVisibilityAttribute::__anond1fe68430102()
```

Лямбда AST · строки 124–148

```
123 Захват лямбды — [ this, PropertyChain, OverriddenObjectWeakPtr ]
125 Объявляет — const bool bIsProperty = PropertyChain.IsValid();
127 Если ( OverriddenObjectWeakPtr.IsValid() )
129   Объявляет — UObject* OverriddenObject = OverriddenObjectWeakPtr.Get();
131   Объявляет — FPropertyVisitorPath Path;
132   Если (bIsProperty)
134     Записывает в Path значение FPropertyVisitorPath(FPropertyChangedEvent(nullptr), *PropertyChain.Get())
137   Объявляет — bool bInherited = false;
138   Объявляет — const bool bIsVisible = VisibleOverriddenState.GetValue() == Manager.GetOverriddenState(OverriddenObject, &UE::PropertyVisibility::ConsiderPropertyForOverriddenState, Path, &bInherited) && (!bStateInherited.IsSet() || bStateInherited.GetValue() == bInherited);
141   Если (bIsVisible)
143     Возвращает EVisibility::Visible
147 Возвращает EVisibility::Collapsed
```

<a id="sym-1078474"></a>

## FOverridesWidgetStyleKey::FOverridesWidgetStyleKey

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 151 · function

```
FOverridesWidgetStyleKey::FOverridesWidgetStyleKey(FName InName)
```

AST · строки 151–153

```
151 Инициализирует — : Name{InName}
152 Пустое тело функции.
```

<a id="sym-1078475"></a>

## FOverridesWidgetStyleKey::FOverridesWidgetStyleKey

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 155 · function

```
FOverridesWidgetStyleKey::FOverridesWidgetStyleKey(FName InName,const TOptional<EOverriddenState> & InOverriddenState,const TOptional<bool> & bInStateInherited,const FText & InCategoryTooltip,const FText & InPropertyTooltip)
```

AST · строки 155–167

```
159 Инициализирует — : Name(InName), VisibleOverriddenState(InOverriddenState), bStateInherited(bInStateInherited), bCanBeVisible(true), CategoryTooltip(InCategoryTooltip), PropertyTooltip(InPropertyTooltip)
166 Пустое тело функции.
```

<a id="sym-1078476"></a>

## FDetailsViewStyle::FDetailsViewStyle

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 169 · function

```
FDetailsViewStyle::FDetailsViewStyle()
```

AST · строки 169–171

```
170 Пустое тело функции.
```

<a id="sym-1078477"></a>

## FDetailsViewStyle::FDetailsViewStyle

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 173 · function

```
FDetailsViewStyle::FDetailsViewStyle(const FDetailsViewStyleKey & InKey,float InTopCategoryPadding)
```

AST · строки 173–181

```
175 Инициализирует — : FSlateWidgetStyle(), Key(InKey), TopCategoryPadding(InTopCategoryPadding)
180 Вызывает Initialize(Key)
```

<a id="sym-1078478"></a>

## FDetailsViewStyle::GetTablePadding

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 183 · function

```
FMargin FDetailsViewStyle::GetTablePadding(bool bIsScrollBarNeeded) const
```

AST · строки 183–190

```
185 Если (bIsScrollBarNeeded)
187   Возвращает TablePaddingWithScrollbar
189 Возвращает TablePaddingWithNoScrollbar
```

<a id="sym-1078479"></a>

## FDetailsViewStyle::Initialize

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 192 · function

```
void FDetailsViewStyle::Initialize(const FDetailsViewStyle * Style)
```

AST · строки 192–201

```
194 Если ( Style )
196   Записывает в Key значение Style->Key
197   Записывает в TopCategoryPadding значение Style->TopCategoryPadding
198   Записывает в TablePaddingWithScrollbar значение Style->TablePaddingWithScrollbar
199   Записывает в TablePaddingWithNoScrollbar значение Style->TablePaddingWithNoScrollbar
```

<a id="sym-1078480"></a>

## FDetailsViewStyle::FDetailsViewStyle

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 203 · function

```
FDetailsViewStyle::FDetailsViewStyle(FDetailsViewStyleKey & InKey)
```

AST · строки 203–208

```
203 Инициализирует — : FSlateWidgetStyle(), Key(InKey)
207 Вызывает Initialize(Key)
```

<a id="sym-1078481"></a>

## FDetailsViewStyle::Initialize

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 210 · function

```
void FDetailsViewStyle::Initialize(FDetailsViewStyleKey & InKey)
```

AST · строки 210–216

```
212 Если (const FDetailsViewStyle** Style = StyleKeyToStyleTemplateMap.Find(InKey.GetName()))
214   Вызывает Initialize( *Style )
```

<a id="sym-1078482"></a>

## FDetailsViewStyle::FDetailsViewStyle

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 218 · function

```
FDetailsViewStyle::FDetailsViewStyle(FDetailsViewStyle & InStyle)
```

AST · строки 218–221

```
218 Инициализирует — : FDetailsViewStyle(InStyle.Key, InStyle.TopCategoryPadding )
220 Пустое тело функции.
```

<a id="sym-1078483"></a>

## FDetailsViewStyle::FDetailsViewStyle

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 223 · function

```
FDetailsViewStyle::FDetailsViewStyle(const FDetailsViewStyle & InStyle)
```

AST · строки 223–226

```
223 Инициализирует — : FDetailsViewStyle(InStyle.Key, InStyle.TopCategoryPadding )
225 Пустое тело функции.
```

<a id="sym-1078484"></a>

## FDetailsViewStyle::GetOuterCategoryRowPadding

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 228 · function

```
FMargin FDetailsViewStyle::GetOuterCategoryRowPadding() const
```

Возвращает результат FMargin с аргументами 0, TopCategoryPadding, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает FMargin(0, TopCategoryPadding, 0, 1)
```

<a id="sym-1078485"></a>

## FDetailsViewStyle::GetRowPadding

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 233 · function

```
FMargin FDetailsViewStyle::GetRowPadding(bool bIsOuterCategory) const
```

AST · строки 233–238

```
235 Возвращает bIsOuterCategory ? FMargin(0, TopCategoryPadding, 0, 1) : FMargin(0, 0, 0, 1)
```

<a id="sym-1078486"></a>

## FDetailsViewStyle::operator ==

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 240 · function

```
bool FDetailsViewStyle::operator ==(FDetailsViewStyle & OtherLayoutType) const
```

Результат определяет оператор == для левого операнда Key и правого операнда OtherLayoutType.Key.

AST · строки 240–243

```
242 Возвращает Key == OtherLayoutType.Key
```

<a id="sym-1078487"></a>

## FDetailsViewStyle::operator =

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 245 · function

```
FDetailsViewStyle & FDetailsViewStyle::operator =(FDetailsViewStyleKey & OtherLayoutTypeKey)
```

Границы Ctags · строки 245–252

```
247 Если (const FDetailsViewStyle* Style = GetStyle(OtherLayoutTypeKey))
249   Вызывает Initialize(OtherLayoutTypeKey, Style->TopCategoryPadding)
251 Возвращает *this
```

<a id="sym-1078488"></a>

## FDetailsViewStyle::GetTypeName

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 254 · function

```
const FName FDetailsViewStyle::GetTypeName() const
```

Возвращает результат Key.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает Key.GetName()
```

<a id="sym-1078489"></a>

## FDetailsViewStyle::GetBackgroundImageForCategoryRow

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 259 · function

```
const FSlateBrush * FDetailsViewStyle::GetBackgroundImageForCategoryRow(const bool bShowBorder,const bool bIsInnerCategory,const bool bIsCategoryExpanded) const
```

AST · строки 259–290

```
264 Объявляет — static const FSlateBrush* InnerCategoryRowBrush = FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle");
265 Объявляет — static const FSlateBrush* ClassicStyleTopLevelCategoryRowBrush = FAppStyle::Get().GetBrush("DetailsView.CategoryTop");
266 Объявляет — static const FSlateBrush* CardStyleTopLevelCategoryCollapsedScrollBarNeededRowBrush = FAppStyle::Get().GetBrush("DetailsView.CardHeaderRounded");
267 Объявляет — static const FSlateBrush* CardStyleTopLevelCategoryExpandedScrollBarNeededRowBrush = FAppStyle::Get().GetBrush("DetailsView.CardHeaderTopRounded");
269 Если (bShowBorder)
271   Если (bIsInnerCategory)
273     Возвращает InnerCategoryRowBrush
276   Объявляет — const bool bIsCardStyle = Key == FDetailsViewStyleKeys::Card();
278   Если (!bIsCardStyle)
280     Возвращает ClassicStyleTopLevelCategoryRowBrush
282   Если (!bIsCategoryExpanded)
284     Возвращает CardStyleTopLevelCategoryCollapsedScrollBarNeededRowBrush
286   Возвращает CardStyleTopLevelCategoryExpandedScrollBarNeededRowBrush
289 Возвращает nullptr
```

<a id="sym-1078490"></a>

## FDetailsViewStyle::InitializeDetailsViewStyles

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 292 · function

```
void FDetailsViewStyle::InitializeDetailsViewStyles()
```

AST · строки 292–306

```
294 Объявляет — static FDetailsViewStyle CardStyle{FDetailsViewStyleKeys::Card(), 8.0f};
295 Записывает в CardStyle.TablePaddingWithScrollbar значение FMargin(8, 0, 20, 8)
296 Записывает в CardStyle.TablePaddingWithNoScrollbar значение FMargin(8, 0, 8, 8)
297 Вызывает StyleKeyToStyleTemplateMap.Add(FDetailsViewStyleKeys::Card().GetName(), &CardStyle)
299 Объявляет — static FDetailsViewStyle DefaultStyle{FDetailsViewStyleKeys::Default(), 0.0f };
300 Вызывает StyleKeyToStyleTemplateMap.Add(FDetailsViewStyleKeys::Default().GetName(), &DefaultStyle)
302 Объявляет — static FDetailsViewStyle ClassicStyle{FDetailsViewStyleKeys::Classic(), 0.0f };
303 Вызывает StyleKeyToStyleTemplateMap.Add(FDetailsViewStyleKeys::Classic().GetName(), &ClassicStyle)
305 Вызывает FOverridesWidgetStyleKeys::Initialize()
```

<a id="sym-1078491"></a>

## FDetailsViewStyle::GetBackgroundImageForScrollBarWell

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 308 · function

```
const FSlateBrush * FDetailsViewStyle::GetBackgroundImageForScrollBarWell(const bool bShowBorder,const bool bIsInnerCategory,const bool bIsCategoryExpanded,const bool bIsScrollBarNeeded) const
```

AST · строки 308–338

```
314 Объявляет — static const FSlateBrush* InnerCategoryWellBrush = FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle");
315 Объявляет — static const FSlateBrush* ClassicStyleTopLevelCategoryRowBrush = FAppStyle::Get().GetBrush("DetailsView.CategoryTop");
316 Объявляет — static const FSlateBrush* CardStyleCollapsedScrollBarNeededWellBrush = FAppStyle::Get().GetBrush("DetailsView.CardHeaderRightSideRounded");
317 Объявляет — static const FSlateBrush* CardStyleExpandedScrollBarNeededWellBrush = FAppStyle::Get().GetBrush("DetailsView.CardHeaderTopRightSideRounded");
319 Если (bShowBorder)
321   Если (bIsInnerCategory)
323     Возвращает InnerCategoryWellBrush
325   Объявляет — const bool bIsCardStyle = this->Key == FDetailsViewStyleKeys::Card();
327   Если (!bIsCardStyle)
329     Возвращает ClassicStyleTopLevelCategoryRowBrush
331   Если (!bIsCategoryExpanded)
332     Возвращает CardStyleCollapsedScrollBarNeededWellBrush
334   Возвращает CardStyleExpandedScrollBarNeededWellBrush
337 Возвращает nullptr
```

<a id="sym-1078492"></a>

## FDetailsViewStyle::Initialize

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 340 · function

```
void FDetailsViewStyle::Initialize(FDetailsViewStyleKey & InKey,const float InTopCategoryPadding)
```

AST · строки 340–346

```
344 Записывает в Key значение InKey
345 Записывает в TopCategoryPadding значение InTopCategoryPadding
```

<a id="sym-1078493"></a>

## FDetailsViewStyle::GetStyle

Source/Editor/PropertyEditor/Private/DetailsViewStyle.cpp, строка 348 · function

```
const FDetailsViewStyle * FDetailsViewStyle::GetStyle(const FDetailsViewStyleKey & Key)
```

AST · строки 348–356

```
350 Объявляет — const FDetailsViewStyle** StylePtr = StyleKeyToStyleTemplateMap.Find(Key.GetName());
351 Записывает в StylePtr значение StylePtr ? StylePtr : StyleKeyToStyleTemplateMap.Find(FDetailsViewStyleKeys::Default().GetName())
355 Возвращает StylePtr ? *StylePtr : nullptr
```

<a id="sym-1078494"></a>

## FOverridesWidgetStyleKey::FOverridesWidgetStyleKey

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 28 · prototype

```
FOverridesWidgetStyleKey::FOverridesWidgetStyleKey(FName InName)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078474)

Комментарий исходника

```
The default constructor for the style key.

@param InName the FName which is the name of the key
```

<a id="sym-1078495"></a>

## FOverridesWidgetStyleKey::FOverridesWidgetStyleKey

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 39 · prototype

```
FOverridesWidgetStyleKey::FOverridesWidgetStyleKey(FName InName,const TOptional<EOverriddenState> & InOverriddenState,const TOptional<bool> & bInStateInherited=TOptional<bool> (),const FText & InCategoryTooltip=FText::GetEmpty (),const FText & InPropertyTooltip=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-1079.md#sym-1078475)

Комментарий исходника

```
The constructor for the style key that initializes the Overridden state members

@param InName the FName which is the name of the key
@param InOverriddenState the overridden state for components for which this style is visible
@param bInStateInherited take into account if the state was inherited or not, not set means anything
@param InCategoryTooltip tooltip for this widget if it is a category
@param InPropertyTooltip tooltip for this widget if it is a property
```

<a id="sym-1078496"></a>

## FOverridesWidgetStyleKey::GetConstStyleBrush

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 48 · prototype

```
const FSlateBrush & FOverridesWidgetStyleKey::GetConstStyleBrush() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078460)

Комментарий исходника

```
returns the const FSlateBrush& that creates the icon for this widget style
```

<a id="sym-1078497"></a>

## FOverridesWidgetStyleKey::GetConstStyleBrushHovered

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 53 · prototype

```
const FSlateBrush & FOverridesWidgetStyleKey::GetConstStyleBrushHovered() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078461)

Комментарий исходника

```
returns the const FSlateBrush& that creates the hovered icon for this widget style
```

<a id="sym-1078498"></a>

## FOverridesWidgetStyleKey::GetToolTipText

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 58 · prototype

```
FText FOverridesWidgetStyleKey::GetToolTipText(bool bIsCategory=false) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078462)

Комментарий исходника

```
returns the tooltip for this widget style
```

<a id="sym-1078499"></a>

## FOverridesWidgetStyleKey::GetVisibilityAttribute

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 67 · prototype

```
TAttribute<EVisibility> FOverridesWidgetStyleKey::GetVisibilityAttribute(const TSharedPtr<FEditPropertyChain> & PropertyChain,TWeakObjectPtr<UObject> & OverriddenObjectWeakPtr) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078472)

Комментарий исходника

```
Creates a TAttribute<EVisibility> which indicates the EVisibility for this widget style

@param PropertyChain points to the FEditPropertyChain for the Property, if this style is for a Property, else it is nullptr
@param OverriddenObjectWeakPtr the UObject associated with this widget style
@return
```

<a id="sym-1078500"></a>

## FOverridesWidgetStyleKeys::Here

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 109 · prototype

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::Here()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078464)

Комментарий исходника

```
The style for an override widget when an item is completely overridden and has no
nested properties which are not.
```

<a id="sym-1078501"></a>

## FOverridesWidgetStyleKeys::Added

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 114 · prototype

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::Added()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078465)

Комментарий исходника

```
The style for the override widget when an item has been newly added
```

<a id="sym-1078502"></a>

## FOverridesWidgetStyleKeys::None

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 120 · prototype

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::None()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078466)

Комментарий исходника

```
The style for the override widget when the user hovers over it which shows that they have associated
action no overrides to choose from
```

<a id="sym-1078503"></a>

## FOverridesWidgetStyleKeys::Removed

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 125 · prototype

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::Removed()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078467)

Комментарий исходника

```
The style for the override widget when an item has been removed
```

<a id="sym-1078504"></a>

## FOverridesWidgetStyleKeys::Inside

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 131 · prototype

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::Inside()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078468)

Комментарий исходника

```
The style for the override widget when it has some nested items inside that have been overridden, but
not all of them
```

<a id="sym-1078505"></a>

## FOverridesWidgetStyleKeys::HereInside

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 133 · prototype

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::HereInside()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078469)

<a id="sym-1078506"></a>

## FOverridesWidgetStyleKeys::Inherited

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 138 · prototype

```
const FOverridesWidgetStyleKey & FOverridesWidgetStyleKeys::Inherited()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078470)

Комментарий исходника

```
The override state was inherited from a parent node
```

<a id="sym-1078507"></a>

## FOverridesWidgetStyleKeys::GetKeys

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 140 · prototype

```
TArray<TSharedRef<const FOverridesWidgetStyleKey>> FOverridesWidgetStyleKeys::GetKeys()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078471)

<a id="sym-1078508"></a>

## FOverridesWidgetStyleKeys::Initialize

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 142 · prototype

```
void FOverridesWidgetStyleKeys::Initialize()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078463)

<a id="sym-1078509"></a>

## FDetailsViewStyle::FDetailsViewStyle

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 158 · prototype

```
FDetailsViewStyle::FDetailsViewStyle()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078476)

Комментарий исходника

```
The default constructor of this @code FDetailsViewStyle @endcode.
```

<a id="sym-1078510"></a>

## FDetailsViewStyle::FDetailsViewStyle

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 165 · prototype

```
FDetailsViewStyle::FDetailsViewStyle(FDetailsViewStyleKey & InKey)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078480)

Комментарий исходника

```
Constructs this @code FDetailsViewStyle @endcode with the specified parameters

@param InKey the Key for  the @code FDetailsViewStyle @endcode
```

<a id="sym-1078511"></a>

## FDetailsViewStyle::FDetailsViewStyle

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 173 · prototype

```
FDetailsViewStyle::FDetailsViewStyle(FDetailsViewStyle & InStyle)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078482)

Комментарий исходника

```
Copy constructor for @code FDetailsViewStyle @endcode.

@param InStyle the @code FDetailsViewStyle @endcode instance from which to initialize
this @code FDetailsViewStyle @endcode.
```

<a id="sym-1078512"></a>

## FDetailsViewStyle::FDetailsViewStyle

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 181 · prototype

```
FDetailsViewStyle::FDetailsViewStyle(const FDetailsViewStyle & InStyle)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078483)

Комментарий исходника

```
Const copy constructor for @code FDetailsViewStyle @endcode.

@param InStyle the @code FDetailsViewStyle @endcode instance from which to initialize
this @code FDetailsViewStyle @endcode.
```

<a id="sym-1078513"></a>

## FDetailsViewStyle::GetOuterCategoryRowPadding

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 186 · prototype

```
FMargin FDetailsViewStyle::GetOuterCategoryRowPadding() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078484)

Комментарий исходника

```
Returns the padding for the outer Category row
```

<a id="sym-1078514"></a>

## FDetailsViewStyle::GetRowPadding

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 191 · prototype

```
FMargin FDetailsViewStyle::GetRowPadding(bool bIsOuterCategory) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078485)

Комментарий исходника

```
Returns the padding for details panel rows which are not outer Category rows
```

<a id="sym-1078515"></a>

## FDetailsViewStyle::operator ==

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 196 · prototype

```
bool FDetailsViewStyle::operator ==(FDetailsViewStyle & OtherLayoutType) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078486)

Комментарий исходника

```
The equality operator for @code FDetailsViewStyle @endcode
```

<a id="sym-1078516"></a>

## FDetailsViewStyle::operator =

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 201 · prototype

```
FDetailsViewStyle & FDetailsViewStyle::operator =(FDetailsViewStyleKey & OtherLayoutTypeKey)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078487)

Комментарий исходника

```
The assignment operator for @code FDetailsViewStyle @endcode
```

<a id="sym-1078517"></a>

## FDetailsViewStyle::GetTypeName

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 206 · prototype

```
const FName FDetailsViewStyle::GetTypeName() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078488)

Комментарий исходника

```
Gets the @code FName @endcode Name of this style.
```

<a id="sym-1078518"></a>

## FDetailsViewStyle::GetBackgroundImageForCategoryRow

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 214 · prototype

```
const FSlateBrush * FDetailsViewStyle::GetBackgroundImageForCategoryRow(const bool bShowBorder,const bool bIsInnerCategory,const bool bIsCategoryExpanded) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078489)

Комментарий исходника

```
Returns the background image for the Category row, minus the scrollbar well

@param bShowBorder a bool to indicate whether the border should be shown, at all
@param bIsCategoryExpanded a bool that indicates whether this Category is expanded
```

<a id="sym-1078519"></a>

## FDetailsViewStyle::GetBackgroundImageForScrollBarWell

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 227 · prototype

```
const FSlateBrush * FDetailsViewStyle::GetBackgroundImageForScrollBarWell(const bool bShowBorder,const bool bIsInnerCategory,const bool bIsCategoryExpanded,const bool bIsScrollBarVisible) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078491)

Комментарий исходника

```
Returns the background image for the scroll bar well

@param bShowBorder a bool to indicate whether the border should be shown, at all
@param bIsInnerCategory a bool that indicates whether this background is for an inner Category
@param bIsCategoryExpanded a bool that indicates whether this Category is expanded 
@param bIsScrollBarVisible a bool that indicates whether the scrollbar for the details view is visible
```

<a id="sym-1078520"></a>

## FDetailsViewStyle::InitializeDetailsViewStyles

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 236 · prototype

```
void FDetailsViewStyle::InitializeDetailsViewStyles()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078490)

Комментарий исходника

```
Initializes all Details View Styles
```

<a id="sym-1078521"></a>

## FDetailsViewStyle::FDetailsViewStyle

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 245 · prototype

```
FDetailsViewStyle::FDetailsViewStyle(const FDetailsViewStyleKey & InKey,float InTopCategoryPadding=0.f)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078477)

Комментарий исходника

```
Constructs this FDetailsViewStyle with the specified parameters

@param InKey the name of the FDetailsViewStyle
@param InTopCategoryPadding the top padding for the Category row
```

<a id="sym-1078522"></a>

## FDetailsViewStyle::GetTablePadding

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 254 · prototype

```
FMargin FDetailsViewStyle::GetTablePadding(bool bIsScrollBarVisible) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078478)

Комментарий исходника

```
Returns the FMargin which provides the padding around the whole details view table

@param bIsScrollBarVisible whether the scrollbar is visible
```

<a id="sym-1078523"></a>

## FDetailsViewStyle::GetCategoryButtonsMargin

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 259 · function

```
FMargin FDetailsViewStyle::GetCategoryButtonsMargin() const
```

AST · строки 259–262

```
261 Возвращает CategoryButtonsMargin
```

<a id="sym-1078524"></a>

## FDetailsViewStyle::GetStyle

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 269 · prototype

```
const FDetailsViewStyle * FDetailsViewStyle::GetStyle(const FDetailsViewStyleKey & InKey)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078493)

Комментарий исходника

```
Returns the @code FDetailsViewStyle @endcode for which this is the @code FDetailsViewStyleKey @endcode .

@param InKey the name of the FDetailsViewStyle
```

<a id="sym-1078525"></a>

## FDetailsViewStyle::Initialize

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 273 · prototype

```
void FDetailsViewStyle::Initialize(const FDetailsViewStyle * Style)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078479)

<a id="sym-1078526"></a>

## FDetailsViewStyle::Initialize

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 281 · prototype

```
void FDetailsViewStyle::Initialize(FDetailsViewStyleKey & InKey,const float InTopCategoryPadding)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078492)

Комментарий исходника

```
Initializes this FDetailsViewStyle with the specified parameters

@param InKey the name of the FDetailsViewStyle
@param InTopCategoryPadding the top padding for the Category row
```

<a id="sym-1078527"></a>

## FDetailsViewStyle::Initialize

Source/Editor/PropertyEditor/Private/DetailsViewStyle.h, строка 289 · prototype

```
void FDetailsViewStyle::Initialize(FDetailsViewStyleKey & InKey)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078481)

Комментарий исходника

```
Initializes this FDetailsViewStyle with the style specified by @code FDetailsViewStyleKey @endcode InKey

@param InKey the name of the FDetailsViewStyle
```

<a id="sym-1078528"></a>

## FDetailsViewStyleKey::FDetailsViewStyleKey

Source/Editor/PropertyEditor/Private/DetailsViewStyleKey.cpp, строка 5 · function

```
FDetailsViewStyleKey::FDetailsViewStyleKey()
```

AST · строки 5–7

```
5 Инициализирует — : Name("")
6 Пустое тело функции.
```

<a id="sym-1078529"></a>

## FDetailsViewStyleKey::FDetailsViewStyleKey

Source/Editor/PropertyEditor/Private/DetailsViewStyleKey.cpp, строка 9 · function

```
FDetailsViewStyleKey::FDetailsViewStyleKey(FDetailsViewStyleKey & Key)
```

AST · строки 9–11

```
9 Инициализирует — : FDetailsViewStyleKey(Key.GetName())
10 Пустое тело функции.
```

<a id="sym-1078530"></a>

## FDetailsViewStyleKey::FDetailsViewStyleKey

Source/Editor/PropertyEditor/Private/DetailsViewStyleKey.cpp, строка 13 · function

```
FDetailsViewStyleKey::FDetailsViewStyleKey(const FDetailsViewStyleKey & Key)
```

AST · строки 13–15

```
13 Инициализирует — : FDetailsViewStyleKey(Key.GetName())
14 Пустое тело функции.
```

<a id="sym-1078531"></a>

## FDetailsViewStyleKey::operator =

Source/Editor/PropertyEditor/Private/DetailsViewStyleKey.cpp, строка 17 · function

```
FDetailsViewStyleKey & FDetailsViewStyleKey::operator =(FDetailsViewStyleKey & OtherStyleKey)
```

Границы Ctags · строки 17–21

```
19 Записывает в this->Name значение OtherStyleKey.Name
20 Возвращает *this
```

<a id="sym-1078532"></a>

## FDetailsViewStyleKey::operator =

Source/Editor/PropertyEditor/Private/DetailsViewStyleKey.cpp, строка 23 · function

```
FDetailsViewStyleKey & FDetailsViewStyleKey::operator =(const FDetailsViewStyleKey & OtherStyleKey)
```

Границы Ctags · строки 23–27

```
25 Записывает в this->Name значение OtherStyleKey.Name
26 Возвращает *this
```

<a id="sym-1078533"></a>

## FDetailsViewStyleKey::operator ==

Source/Editor/PropertyEditor/Private/DetailsViewStyleKey.cpp, строка 29 · function

```
bool FDetailsViewStyleKey::operator ==(const FDetailsViewStyleKey & OtherStyleKey) const
```

Результат определяет оператор == для левого операнда this->Name и правого операнда OtherStyleKey.Name.

AST · строки 29–32

```
31 Возвращает this->Name == OtherStyleKey.Name
```

<a id="sym-1078534"></a>

## FDetailsViewStyleKey::GetName

Source/Editor/PropertyEditor/Private/DetailsViewStyleKey.cpp, строка 34 · function

```
FName FDetailsViewStyleKey::GetName() const
```

AST · строки 34–37

```
36 Возвращает Name
```

<a id="sym-1078535"></a>

## FDetailsViewStyleKeys::Classic

Source/Editor/PropertyEditor/Private/DetailsViewStyleKey.cpp, строка 39 · function

```
const FDetailsViewStyleKey & FDetailsViewStyleKeys::Classic()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static const FDetailsViewStyleKey Classic{"Classic"};
42 Возвращает Classic
```

<a id="sym-1078536"></a>

## FDetailsViewStyleKeys::Card

Source/Editor/PropertyEditor/Private/DetailsViewStyleKey.cpp, строка 45 · function

```
const FDetailsViewStyleKey & FDetailsViewStyleKeys::Card()
```

Границы Ctags · строки 45–49

```
47 Объявляет — static const FDetailsViewStyleKey Card{"Card"};
48 Возвращает Card
```

<a id="sym-1078537"></a>

## FDetailsViewStyleKeys::Default

Source/Editor/PropertyEditor/Private/DetailsViewStyleKey.cpp, строка 51 · function

```
const FDetailsViewStyleKey & FDetailsViewStyleKeys::Default()
```

Границы Ctags · строки 51–55

```
53 Объявляет — static const FDetailsViewStyleKey Default{"Default"};
54 Возвращает Default
```

<a id="sym-1078538"></a>

## FDetailsViewStyleKey::FDetailsViewStyleKey

Source/Editor/PropertyEditor/Private/DetailsViewStyleKey.cpp, строка 57 · function

```
FDetailsViewStyleKey::FDetailsViewStyleKey(FName InName)
```

AST · строки 57–59

```
57 Инициализирует — : Name(InName)
58 Пустое тело функции.
```

<a id="sym-1078539"></a>

## FDetailsViewStyleKeys::IsDefault

Source/Editor/PropertyEditor/Private/DetailsViewStyleKey.cpp, строка 61 · function

```
bool FDetailsViewStyleKeys::IsDefault(const FDetailsViewStyleKey & StyleKey)
```

AST · строки 61–64

```
63 Возвращает StyleKey.GetName() == Default().GetName()
```

<a id="sym-1078540"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogEditCondition)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1078541"></a>

## FEditConditionContext::FEditConditionContext

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 13 · function

```
FEditConditionContext::FEditConditionContext(FPropertyNode & InPropertyNode)
```

AST · строки 13–16

```
15 Записывает в PropertyNode значение InPropertyNode.AsShared()
```

<a id="sym-1078542"></a>

## FEditConditionContext::GetContextName

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 18 · function

```
FName FEditConditionContext::GetContextName() const
```

AST · строки 18–27

```
20 Объявляет — TSharedPtr<FPropertyNode> PinnedNode = PropertyNode.Pin();
21 Если (!PinnedNode.IsValid())
23   Возвращает FName()
26 Возвращает PinnedNode->GetProperty()->GetOwnerStruct()->GetFName()
```

<a id="sym-1078543"></a>

## FEditConditionContext::GetSingleBoolProperty

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 29 · function

```
const FBoolProperty * FEditConditionContext::GetSingleBoolProperty(const TSharedPtr<FEditConditionExpression> & Expression) const
```

AST · строки 29–64

```
31 Объявляет — TSharedPtr<FPropertyNode> PinnedNode = PropertyNode.Pin();
32 Если (!PinnedNode.IsValid())
34   Возвращает nullptr
37 Объявляет — const FProperty* Property = PinnedNode->GetProperty();
38 Если (Property == nullptr)
40   Возвращает nullptr
43 Объявляет — const FBoolProperty* BoolProperty = nullptr;
45 Перебор — for (const FCompiledToken& Token : Expression->Tokens)
47   Если (const EditConditionParserTokens::FPropertyToken* PropertyToken = Token.Node.Cast<EditConditionParserTokens::FPropertyToken>())
49     Если (BoolProperty != nullptr)
52       Возвращает nullptr
55     Записывает в BoolProperty значение FindFProperty<FBoolProperty>(Property->GetOwnerStruct(), *PropertyToken->PropertyName)
56     Если (BoolProperty == nullptr)
58       Возвращает nullptr
63 Возвращает BoolProperty
```

<a id="sym-1078544"></a>

## FEditConditionContext::GetFunction

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 66 · function

```
const TWeakObjectPtr<UFunction> FEditConditionContext::GetFunction(const FString & FieldName) const
```

AST · строки 66–94

```
68 Объявляет — TSharedPtr<FPropertyNode> PinnedNode = PropertyNode.Pin();
69 Если (!PinnedNode.IsValid())
71   Возвращает nullptr
74 Объявляет — const FProperty* Property = PinnedNode->GetProperty();
75 Если (Property == nullptr)
77   Возвращает nullptr
80 Объявляет — TWeakObjectPtr<UFunction> Function = FindUField<UFunction>(Property->GetOwnerStruct(), *FieldName);
82 Если (Function == nullptr && FieldName.Contains(TEXT(".")))
85   Записывает в Function значение FindObject<UFunction>(nullptr, *FieldName, EFindObjectFlags::ExactClass)
87   Если (Function.IsValid() && !Function->HasAnyFunctionFlags(EFunctionFlags::FUNC_Static))
89     Записывает в Function значение nullptr
93 Возвращает Function
```

<a id="sym-1078545"></a>

## FindTypedField

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 106 · function

```
const T * FindTypedField(const TSharedPtr<FPropertyNode> & PropertyNode,const FString & FieldName)
```

AST · строки 106–148

```
108 Если (!PropertyNode.IsValid())
110   Возвращает nullptr
113 Объявляет — const FProperty* Property = PropertyNode->GetProperty();
114 Если (Property == nullptr)
116   Возвращает nullptr
119 Объявляет — auto ShouldLog = [&]() -> bool { TPair<FName, FString> FieldKey(Property->GetOwnerStruct()->GetFName(), FieldName); if (!AlreadyLogged.Find(FieldKey)) { AlreadyLogged.Add(FieldKey); return true; } return false; };
130 Объявляет — const FProperty* Field = FindFProperty<FProperty>(Property->GetOwnerStruct(), *FieldName);
131 Если (Field == nullptr)
133   Если (ShouldLog())
135     Вызывает UE_LOGF(LogEditCondition, Error, "EditCondition parsing failed: Field name \"%ls\" was not found in class \"%ls\".", *FieldName, *Property->GetOwnerStruct()->GetName())
137   Возвращает nullptr
139 Иначе
139   Если (Field->HasAnyPropertyFlags(CPF_Deprecated))
141     Если (ShouldLog())
143       Вызывает UE_LOGF(LogEditCondition, Warning, "EditCondition parsing failed: Field name \"%ls\" was found in class \"%ls\" but marked deprecated.", *FieldName, *Property->GetOwnerStruct()->GetName())
147 Возвращает CastField<T>(Field)
```

<a id="sym-1078546"></a>

## FindTypedField::__anon697be3e30102

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 120 · function

```
bool FindTypedField::__anon697be3e30102()
```

Лямбда AST · строки 120–128

```
119 Захват лямбды — [&]
121 Объявляет — TPair<FName, FString> FieldKey(Property->GetOwnerStruct()->GetFName(), FieldName);
122 Если (!AlreadyLogged.Find(FieldKey))
124   Вызывает AlreadyLogged.Add(FieldKey)
125   Возвращает true
127 Возвращает false
```

<a id="sym-1078547"></a>

## GetEditConditionParentNode

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 157 · function

```
const FPropertyNode * GetEditConditionParentNode(const TSharedPtr<FPropertyNode> & PropertyNode)
```

AST · строки 157–182

```
159 Объявляет — const FPropertyNode* ParentNode = PropertyNode->GetParentNode();
160 Если (ParentNode == nullptr)
162   Возвращает nullptr
165 Объявляет — FFieldVariant PropertyOuter = PropertyNode->GetProperty()->GetOwnerVariant();
167 Если (PropertyOuter.Get<FArrayProperty>() != nullptr || PropertyOuter.Get<FSetProperty>() != nullptr || PropertyOuter.Get<FMapProperty>() != nullptr)
172   Возвращает ParentNode->GetParentNode()
175 Если (PropertyNode->GetProperty()->ArrayDim > 1 && PropertyNode->GetArrayIndex() != INDEX_NONE)
178   Возвращает ParentNode->GetParentNode()
181 Возвращает ParentNode
```

<a id="sym-1078548"></a>

## ComputeEditConditionValuePointer

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 184 · function

```
uint8 * ComputeEditConditionValuePointer(FPropertyNode & ConditionedProperty,FReadAddressList & ConditionPropertyAddresses,const FProperty & EditConditionProperty,int32 AddressIndex)
```

AST · строки 184–211

```
204 Объявляет — uint8* ConditionedPropertyValueAddress = ConditionPropertyAddresses.GetAddress(AddressIndex);
205 Объявляет — const int32 ConditionedPropertyOffset = ConditionedProperty.GetProperty()->GetOffset_ForInternal();
206 Объявляет — uint8* OwningStructStartAddress = ConditionedPropertyValueAddress - ConditionedPropertyOffset;
208 Объявляет — const int32 ArrayIndex = 0;
209 Объявляет — uint8* EditConditionValuePtr = EditConditionProperty.ContainerPtrToValuePtr<uint8>(OwningStructStartAddress, ArrayIndex);
210 Возвращает EditConditionValuePtr
```

<a id="sym-1078549"></a>

## FEditConditionContext::GetBoolValue

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 213 · function

```
TOptional<bool> FEditConditionContext::GetBoolValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction) const
```

AST · строки 213–349

```
215 Объявляет — TSharedPtr<FPropertyNode> PinnedNode = PropertyNode.Pin();
216 Если (!PinnedNode.IsValid())
218   Возвращает TOptional<bool>()
221 Если (const UFunction* Function = CachedFunction.Get())
223   Если (CastField<FBoolProperty>(Function->GetReturnProperty()) == nullptr)
226     Возвращает TOptional<bool>()
230   Если (Function->HasAnyFunctionFlags(EFunctionFlags::FUNC_Static))
232     Объявляет — FString StaticFunctionName = {};
233     Объявляет — UObject* EditConditionExpressionCDO = Function->GetOuterUClass()->GetDefaultObject();
234     Вызывает Function->GetName(StaticFunctionName)
237     Объявляет — FEditorScriptExecutionGuard ScriptExecutionGuard;
238     Объявляет — FCachedPropertyPath Path(StaticFunctionName);
239     Объявляет — bool bResult = true;
240     Если (PropertyPathHelpers::GetPropertyValue(EditConditionExpressionCDO, Path, bResult))
242       Возвращает bResult
244     Иначе
247       Возвращает TOptional<bool>()
253   Объявляет — TArray<UObject*> OutObjects;
254   Объявляет — FObjectPropertyNode* ObjectNode = PinnedNode->FindObjectItemParent();
255   Если (ObjectNode)
257     Объявляет — int32 NumObjects = ObjectNode->GetNumObjects();
258     Цикл — for (int32 ObjectIndex = 0; ObjectIndex < NumObjects; ++ObjectIndex)
260       Объявляет — FEditorScriptExecutionGuard ScriptExecutionGuard;
262       Объявляет — UObject* FunctionTarget = ObjectNode->GetUObject(ObjectIndex);
263       Объявляет — FCachedPropertyPath FunctionPath(PropertyName);
264       Объявляет — bool bResult = true;
265       Если (FunctionTarget && PropertyPathHelpers::GetPropertyValue(FunctionTarget, FunctionPath, bResult))
267         Если (!bResult)
269           Возвращает false
272       Иначе
275         Возвращает TOptional<bool>()
280     Если (NumObjects > 0)
282       Возвращает true
287 Объявляет — const FBoolProperty* OperandProperty = FindTypedField<FBoolProperty>(PinnedNode, PropertyName);
288 Если (OperandProperty == nullptr)
290   Возвращает TOptional<bool>()
293 Объявляет — FComplexPropertyNode* ComplexParentNode = PinnedNode->FindComplexParent();
294 Если (ComplexParentNode == nullptr)
296   Возвращает TOptional<bool>()
299 Объявляет — TOptional<bool> Result;
300 Если (!PinnedNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData))
302   Объявляет — const FPropertyNode* ParentNode = GetEditConditionParentNode(PinnedNode);
303   Если (ParentNode == nullptr)
305     Возвращает TOptional<bool>()
308   Цикл — for (int32 Index = 0; Index < ComplexParentNode->GetInstancesNum(); ++Index)
310     Объявляет — const uint8* ValuePtr = ComplexParentNode->GetValuePtrOfInstance(Index, OperandProperty, ParentNode);
311     Если (ValuePtr == nullptr)
313       Возвращает TOptional<bool>()
316     Объявляет — bool bValue = OperandProperty->GetPropertyValue(ValuePtr);
317     Если (!Result.IsSet())
319       Записывает в Result значение bValue
321     Иначе
321       Если (Result.GetValue() != bValue)
324         Возвращает TOptional<bool>()
328 Иначе
330   Объявляет — FReadAddressList ThisPropertyReadAddresses;
331   Вызывает PinnedNode->GetReadAddress(ThisPropertyReadAddresses)
333   Цикл — for (int32 Index = 0; Index < ThisPropertyReadAddresses.Num(); ++Index)
335     Объявляет — uint8* EditConditionValuePtr = ComputeEditConditionValuePointer(*PinnedNode, ThisPropertyReadAddresses, *OperandProperty, Index);
336     Объявляет — bool Value = OperandProperty->GetPropertyValue(EditConditionValuePtr);
338     Если (!Result.IsSet())
340       Записывает в Result значение Value
342     Иначе
342       Если (Result.GetValue() != Value)
344         Возвращает TOptional<bool>()
348 Возвращает Result
```

<a id="sym-1078550"></a>

## FEditConditionContext::GetIntegerValue

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 351 · function

```
TOptional<int64> FEditConditionContext::GetIntegerValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction) const
```

AST · строки 351–438

```
353 Объявляет — TSharedPtr<FPropertyNode> PinnedNode = PropertyNode.Pin();
354 Если (!PinnedNode.IsValid())
356   Возвращает TOptional<int64>()
359 Если (const UFunction* Function = CachedFunction.Get())
362   Возвращает TOptional<int64>()
365 Объявляет — const FProperty* Property = FindTypedField<FProperty>(PinnedNode, PropertyName);
366 Объявляет — const FNumericProperty* OperandProperty = CastField<FNumericProperty>(Property);
368 Если (OperandProperty == nullptr)
371   Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
373     Записывает в OperandProperty значение EnumProperty->GetUnderlyingProperty()
377 Если (OperandProperty == nullptr || !OperandProperty->IsInteger())
379   Возвращает TOptional<int64>()
382 Объявляет — FComplexPropertyNode* ComplexParentNode = PinnedNode->FindComplexParent();
383 Если (ComplexParentNode == nullptr)
385   Возвращает TOptional<int64>()
388 Объявляет — TOptional<int64> Result;
389 Если (!PinnedNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData))
391   Объявляет — const FPropertyNode* ParentNode = GetEditConditionParentNode(PinnedNode);
392   Если (ParentNode == nullptr)
394     Возвращает TOptional<int64>()
397   Цикл — for (int32 Index = 0; Index < ComplexParentNode->GetInstancesNum(); ++Index)
399     Объявляет — const uint8* ValuePtr = ComplexParentNode->GetValuePtrOfInstance(Index, Property, ParentNode);
400     Если (ValuePtr == nullptr)
402       Возвращает TOptional<int64>()
405     Объявляет — int64 Value = OperandProperty->GetSignedIntPropertyValue(ValuePtr);
406     Если (!Result.IsSet())
408       Записывает в Result значение Value
410     Иначе
410       Если (Result.GetValue() != Value)
413         Возвращает TOptional<int64>()
417 Иначе
419   Объявляет — FReadAddressList ThisPropertyReadAddresses;
420   Вызывает PinnedNode->GetReadAddress(ThisPropertyReadAddresses)
422   Цикл — for (int32 Index = 0; Index < ThisPropertyReadAddresses.Num(); ++Index)
424     Объявляет — uint8* EditConditionValuePtr = ComputeEditConditionValuePointer(*PinnedNode, ThisPropertyReadAddresses, *OperandProperty, Index);
425     Объявляет — int64 Value = OperandProperty->GetSignedIntPropertyValue(EditConditionValuePtr);
427     Если (!Result.IsSet())
429       Записывает в Result значение Value
431     Иначе
431       Если (Result.GetValue() != Value)
433         Возвращает TOptional<int64>()
437 Возвращает Result
```

<a id="sym-1078551"></a>

## FEditConditionContext::GetNumericValue

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 440 · function

```
TOptional<double> FEditConditionContext::GetNumericValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction) const
```

AST · строки 440–535

```
442 Объявляет — TSharedPtr<FPropertyNode> PinnedNode = PropertyNode.Pin();
443 Если (!PinnedNode.IsValid())
445   Возвращает TOptional<double>()
448 Если (const UFunction* Function = CachedFunction.Get())
451   Возвращает TOptional<double>()
454 Объявляет — const FNumericProperty* OperandProperty = FindTypedField<FNumericProperty>(PinnedNode, PropertyName);
455 Если (OperandProperty == nullptr)
457   Возвращает TOptional<double>()
460 Объявляет — FComplexPropertyNode* ComplexParentNode = PinnedNode->FindComplexParent();
461 Если (ComplexParentNode == nullptr)
463   Возвращает TOptional<double>()
466 Объявляет — TOptional<double> Result;
467 Если (!PinnedNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData))
469   Объявляет — const FPropertyNode* ParentNode = GetEditConditionParentNode(PinnedNode);
470   Если (ParentNode == nullptr)
472     Возвращает TOptional<double>()
475   Цикл — for (int32 Index = 0; Index < ComplexParentNode->GetInstancesNum(); ++Index)
477     Объявляет — const uint8* ValuePtr = ComplexParentNode->GetValuePtrOfInstance(Index, OperandProperty, ParentNode);
478     Если (ValuePtr == nullptr)
480       Возвращает TOptional<double>()
483     Объявляет — double Value = 0;
485     Если (OperandProperty->IsInteger())
487       Записывает в Value значение (double) OperandProperty->GetSignedIntPropertyValue(ValuePtr)
489     Иначе
489       Если (OperandProperty->IsFloatingPoint())
491         Записывает в Value значение OperandProperty->GetFloatingPointPropertyValue(ValuePtr)
494     Если (!Result.IsSet())
496       Записывает в Result значение Value
498     Иначе
498       Если (!FMath::IsNearlyEqual(Result.GetValue(), Value))
501         Возвращает TOptional<double>()
505 Иначе
507   Объявляет — FReadAddressList ThisPropertyReadAddresses;
508   Вызывает PinnedNode->GetReadAddress(ThisPropertyReadAddresses)
510   Цикл — for (int32 Index = 0; Index < ThisPropertyReadAddresses.Num(); ++Index)
512     Объявляет — uint8* EditConditionValuePtr = ComputeEditConditionValuePointer(*PinnedNode, ThisPropertyReadAddresses, *OperandProperty, Index);
514     Объявляет — double Value = 0;
515     Если (OperandProperty->IsInteger())
517       Записывает в Value значение (double) OperandProperty->GetSignedIntPropertyValue(EditConditionValuePtr)
519     Иначе
519       Если (OperandProperty->IsFloatingPoint())
521         Записывает в Value значение OperandProperty->GetFloatingPointPropertyValue(EditConditionValuePtr)
523     Если (!Result.IsSet())
525       Записывает в Result значение Value
527     Иначе
527       Если (Result.GetValue() != Value)
529         Возвращает TOptional<double>()
534 Возвращает Result
```

<a id="sym-1078552"></a>

## FEditConditionContext::GetEnumValue

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 537 · function

```
TOptional<FString> FEditConditionContext::GetEnumValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction) const
```

AST · строки 537–639

```
539 Объявляет — TSharedPtr<FPropertyNode> PinnedNode = PropertyNode.Pin();
540 Если (!PinnedNode.IsValid())
542   Возвращает TOptional<FString>()
545 Если (const UFunction* Function = CachedFunction.Get())
548   Возвращает TOptional<FString>()
551 Объявляет — const FProperty* Property = FindTypedField<FProperty>(PinnedNode, PropertyName);
552 Если (Property == nullptr)
554   Возвращает TOptional<FString>()
557 Объявляет — const UEnum* EnumType = nullptr;
558 Объявляет — const FNumericProperty* OperandProperty = nullptr;
559 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
561   Записывает в OperandProperty значение EnumProperty->GetUnderlyingProperty()
562   Записывает в EnumType значение EnumProperty->GetEnum()
564 Иначе
564   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
566     Записывает в OperandProperty значение ByteProperty
567     Записывает в EnumType значение ByteProperty->GetIntPropertyEnum()
570 Если (EnumType == nullptr || OperandProperty == nullptr || !OperandProperty->IsInteger())
572   Возвращает TOptional<FString>()
575 Объявляет — FComplexPropertyNode* ComplexParentNode = PinnedNode->FindComplexParent();
576 Если (ComplexParentNode == nullptr)
578   Возвращает TOptional<FString>()
581 Объявляет — TOptional<int64> Result;
582 Если (!PinnedNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData))
584   Объявляет — const FPropertyNode* ParentNode = GetEditConditionParentNode(PinnedNode);
585   Если (ParentNode == nullptr)
587     Возвращает TOptional<FString>()
590   Цикл — for (int32 Index = 0; Index < ComplexParentNode->GetInstancesNum(); ++Index)
594     Объявляет — const uint8* ValuePtr = ComplexParentNode->GetValuePtrOfInstance(Index, Property, ParentNode);
596     Если (ValuePtr == nullptr)
598       Возвращает TOptional<FString>()
601     Объявляет — const int64 Value = OperandProperty->GetSignedIntPropertyValue(ValuePtr);
602     Если (!Result.IsSet())
604       Записывает в Result значение Value
606     Иначе
606       Если (Result.GetValue() != Value)
609         Возвращает TOptional<FString>()
613 Иначе
615   Объявляет — FReadAddressList ThisPropertyReadAddresses;
616   Вызывает PinnedNode->GetReadAddress(ThisPropertyReadAddresses)
618   Цикл — for (int32 Index = 0; Index < ThisPropertyReadAddresses.Num(); ++Index)
620     Объявляет — uint8* EditConditionValuePtr = ComputeEditConditionValuePointer(*PinnedNode, ThisPropertyReadAddresses, *OperandProperty, Index);
621     Объявляет — const int64 Value = OperandProperty->GetSignedIntPropertyValue(EditConditionValuePtr);
622     Если (!Result.IsSet())
624       Записывает в Result значение Value
626     Иначе
626       Если (Result.GetValue() != Value)
628         Возвращает TOptional<FString>()
633 Если (!Result.IsSet())
635   Возвращает TOptional<FString>()
638 Возвращает EnumType->GetNameStringByValue(Result.GetValue())
```

<a id="sym-1078553"></a>

## FEditConditionContext::GetPointerValue

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 641 · function

```
TOptional<UObject * > FEditConditionContext::GetPointerValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction) const
```

AST · строки 641–720

```
643 Объявляет — TSharedPtr<FPropertyNode> PinnedNode = PropertyNode.Pin();
644 Если (!PinnedNode.IsValid())
646   Возвращает TOptional<UObject*>()
649 Если (const UFunction* Function = CachedFunction.Get())
652   Возвращает TOptional<UObject*>()
655 Объявляет — FComplexPropertyNode* ComplexParentNode = PinnedNode->FindComplexParent();
656 Если (ComplexParentNode == nullptr)
658   Возвращает TOptional<UObject*>()
663 Объявляет — const FObjectPropertyBase* OperandProperty = FindTypedField<FObjectPropertyBase>(PinnedNode, PropertyName);
664 Если (OperandProperty == nullptr)
666   Возвращает TOptional<UObject*>()
669 Если (!PinnedNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData))
671   Объявляет — const FPropertyNode* ParentNode = GetEditConditionParentNode(PinnedNode);
672   Если (ParentNode == nullptr)
674     Возвращает TOptional<UObject*>()
677   Объявляет — TOptional<UObject*> Result;
678   Цикл — for (int32 Index = 0; Index < ComplexParentNode->GetInstancesNum(); ++Index)
680     Объявляет — const uint8* ValuePtr = ComplexParentNode->GetValuePtrOfInstance(Index, OperandProperty, ParentNode);
681     Если (ValuePtr == nullptr)
683       Возвращает TOptional<UObject*>()
686     Объявляет — UObject* Value = OperandProperty->GetObjectPropertyValue(ValuePtr);
687     Если (!Result.IsSet())
689       Записывает в Result значение Value
691     Иначе
691       Если (Result.GetValue() != Value)
694         Возвращает TOptional<UObject*>()
697   Возвращает Result
699 Иначе
701   Объявляет — TOptional<UObject*> Result;
702   Объявляет — FReadAddressList ThisPropertyReadAddresses;
703   Вызывает PinnedNode->GetReadAddress(ThisPropertyReadAddresses)
705   Цикл — for (int32 Index = 0; Index < ThisPropertyReadAddresses.Num(); ++Index)
707     Объявляет — uint8* EditConditionValuePtr = ComputeEditConditionValuePointer(*PinnedNode, ThisPropertyReadAddresses, *OperandProperty, Index);
708     Объявляет — UObject* Value = OperandProperty->GetObjectPropertyValue(EditConditionValuePtr);
709     Если (!Result.IsSet())
711       Записывает в Result значение Value
713     Иначе
713       Если (Result.GetValue() != Value)
715         Возвращает TOptional<UObject*>()
718   Возвращает Result
```

<a id="sym-1078554"></a>

## FEditConditionContext::GetTypeName

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 722 · function

```
TOptional<FString> FEditConditionContext::GetTypeName(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction) const
```

AST · строки 722–761

```
724 Объявляет — TSharedPtr<FPropertyNode> PinnedNode = PropertyNode.Pin();
725 Если (!PinnedNode.IsValid())
727   Возвращает TOptional<FString>()
730 Объявляет — auto GetPropertyName = [](const FProperty* Property) -> TOptional<FString> { if (Property == nullptr) { return TOptional<FString>(); } if (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property)) { return EnumProperty->GetEnum()->GetName(); } else if (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property)) { const UEnum* EnumType = ByteProperty->GetIntPropertyEnum(); if (EnumType != nullptr) { return EnumType->GetName(); } } return Property->GetCPPType(); };
753 Если (const UFunction* Function = CachedFunction.Get())
755   Возвращает GetPropertyName(Function->GetReturnProperty())
758 Объявляет — const FProperty* Property = FindTypedField<FProperty>(PinnedNode, PropertyName);
760 Возвращает GetPropertyName(Property)
```

<a id="sym-1078555"></a>

## FEditConditionContext::GetTypeName::__anon697be3e30202

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 731 · function

```
TOptional<FString> FEditConditionContext::GetTypeName::__anon697be3e30202(const FProperty* Property)
```

Лямбда AST · строки 731–751

```
730 Захват лямбды — []
732 Если (Property == nullptr)
734   Возвращает TOptional<FString>()
737 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
739   Возвращает EnumProperty->GetEnum()->GetName()
741 Иначе
741   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
743     Объявляет — const UEnum* EnumType = ByteProperty->GetIntPropertyEnum();
744     Если (EnumType != nullptr)
746       Возвращает EnumType->GetName()
750 Возвращает Property->GetCPPType()
```

<a id="sym-1078556"></a>

## FEditConditionContext::GetIntegerValueOfEnum

Source/Editor/PropertyEditor/Private/EditConditionContext.cpp, строка 763 · function

```
TOptional<int64> FEditConditionContext::GetIntegerValueOfEnum(const FString & EnumTypeName,const FString & MemberName) const
```

AST · строки 763–778

```
765 Объявляет — const UEnum* EnumType = UClass::TryFindTypeSlow<UEnum>(EnumTypeName, EFindFirstObjectOptions::ExactClass);
766 Если (EnumType == nullptr)
768   Возвращает TOptional<int64>()
771 Объявляет — const int64 EnumValue = EnumType->GetValueByName(FName(*MemberName));
772 Если (EnumValue == INDEX_NONE)
774   Возвращает TOptional<int64>()
777 Возвращает EnumValue
```

<a id="sym-1078557"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEditCondition,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1078558"></a>

## IEditConditionContext::GetContextName

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 15 · prototype

```
FName IEditConditionContext::GetContextName() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078559"></a>

## IEditConditionContext::GetBoolValue

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 17 · prototype

```
TOptional<bool> IEditConditionContext::GetBoolValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078560"></a>

## IEditConditionContext::GetIntegerValue

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 18 · prototype

```
TOptional<int64> IEditConditionContext::GetIntegerValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078561"></a>

## IEditConditionContext::GetNumericValue

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 19 · prototype

```
TOptional<double> IEditConditionContext::GetNumericValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078562"></a>

## IEditConditionContext::GetEnumValue

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 20 · prototype

```
TOptional<FString> IEditConditionContext::GetEnumValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078563"></a>

## IEditConditionContext::GetPointerValue

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 21 · prototype

```
TOptional<UObject * > IEditConditionContext::GetPointerValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078564"></a>

## IEditConditionContext::GetTypeName

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 22 · prototype

```
TOptional<FString> IEditConditionContext::GetTypeName(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078565"></a>

## IEditConditionContext::GetIntegerValueOfEnum

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 23 · prototype

```
TOptional<int64> IEditConditionContext::GetIntegerValueOfEnum(const FString & EnumType,const FString & EnumValue) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078566"></a>

## IEditConditionContext::GetFunction

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 33 · prototype

```
const TWeakObjectPtr<UFunction> IEditConditionContext::GetFunction(const FString & FieldName) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078567"></a>

## FEditConditionContext::FEditConditionContext

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 44 · prototype

```
FEditConditionContext::FEditConditionContext(FPropertyNode & InPropertyNode)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078541)

<a id="sym-1078568"></a>

## FEditConditionContext::~FEditConditionContext

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 45 · prototype

```
FEditConditionContext::~FEditConditionContext()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1078569"></a>

## FEditConditionContext::GetContextName

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 47 · prototype

```
FName FEditConditionContext::GetContextName() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078542)

<a id="sym-1078570"></a>

## FEditConditionContext::GetBoolValue

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 49 · prototype

```
TOptional<bool> FEditConditionContext::GetBoolValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078549)

<a id="sym-1078571"></a>

## FEditConditionContext::GetIntegerValue

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 50 · prototype

```
TOptional<int64> FEditConditionContext::GetIntegerValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078550)

<a id="sym-1078572"></a>

## FEditConditionContext::GetNumericValue

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 51 · prototype

```
TOptional<double> FEditConditionContext::GetNumericValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078551)

<a id="sym-1078573"></a>

## FEditConditionContext::GetEnumValue

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 52 · prototype

```
TOptional<FString> FEditConditionContext::GetEnumValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078552)

<a id="sym-1078574"></a>

## FEditConditionContext::GetPointerValue

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 53 · prototype

```
TOptional<UObject * > FEditConditionContext::GetPointerValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078553)

<a id="sym-1078575"></a>

## FEditConditionContext::GetTypeName

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 54 · prototype

```
TOptional<FString> FEditConditionContext::GetTypeName(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078554)

<a id="sym-1078576"></a>

## FEditConditionContext::GetIntegerValueOfEnum

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 55 · prototype

```
TOptional<int64> FEditConditionContext::GetIntegerValueOfEnum(const FString & EnumType,const FString & EnumValue) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078556)

<a id="sym-1078577"></a>

## FEditConditionContext::GetFunction

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 57 · prototype

```
const TWeakObjectPtr<UFunction> FEditConditionContext::GetFunction(const FString & FieldName) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078544)

<a id="sym-1078578"></a>

## FEditConditionContext::GetSingleBoolProperty

Source/Editor/PropertyEditor/Private/EditConditionContext.h, строка 63 · prototype

```
const FBoolProperty * FEditConditionContext::GetSingleBoolProperty(const TSharedPtr<FEditConditionExpression> & Expression) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078543)

Комментарий исходника

```
Fetch the single boolean property referenced.
Returns nullptr if more than one property is referenced.
```

<a id="sym-1078579"></a>

## __anon6dc7a2d10111::FStructEditConditionContext::FStructEditConditionContext

Source/Editor/PropertyEditor/Private/EditConditionEvaluator.cpp, строка 25 · function

```
__anon6dc7a2d10111::FStructEditConditionContext::FStructEditConditionContext(const UScriptStruct * InStruct,const void * InMemory)
```

AST · строки 25–27

```
26 Инициализирует — : Struct(InStruct), Memory(InMemory)
27 Пустое тело функции.
```

<a id="sym-1078580"></a>

## __anon6dc7a2d10111::FStructEditConditionContext::GetContextName

Source/Editor/PropertyEditor/Private/EditConditionEvaluator.cpp, строка 29 · function

```
FName __anon6dc7a2d10111::FStructEditConditionContext::GetContextName() const
```

AST · строки 29–32

```
31 Возвращает Struct ? Struct->GetFName() : FName()
```

<a id="sym-1078581"></a>

## __anon6dc7a2d10111::FStructEditConditionContext::GetBoolValue

Source/Editor/PropertyEditor/Private/EditConditionEvaluator.cpp, строка 34 · function

```
TOptional<bool> __anon6dc7a2d10111::FStructEditConditionContext::GetBoolValue(const FString & PropertyName,TWeakObjectPtr<UFunction>=nullptr) const
```

AST · строки 34–41

```
36 Если (const FBoolProperty* Prop = CastField<FBoolProperty>(FindProperty(PropertyName)))
38   Возвращает Prop->GetPropertyValue_InContainer(Memory)
40 Возвращает {}
```

<a id="sym-1078582"></a>

## __anon6dc7a2d10111::FStructEditConditionContext::GetIntegerValue

Source/Editor/PropertyEditor/Private/EditConditionEvaluator.cpp, строка 43 · function

```
TOptional<int64> __anon6dc7a2d10111::FStructEditConditionContext::GetIntegerValue(const FString & PropertyName,TWeakObjectPtr<UFunction>=nullptr) const
```

AST · строки 43–62

```
45 Объявляет — const FProperty* Field = FindProperty(PropertyName);
46 Объявляет — const FNumericProperty* NumProp = CastField<FNumericProperty>(Field);
47 Если (!NumProp)
49   Если (const FEnumProperty* EnumProp = CastField<FEnumProperty>(Field))
51     Записывает в NumProp значение EnumProp->GetUnderlyingProperty()
54 Если (NumProp && NumProp->IsInteger())
58   Объявляет — const void* Addr = Field->ContainerPtrToValuePtr<void>(Memory);
59   Возвращает NumProp->GetSignedIntPropertyValue(Addr)
61 Возвращает {}
```

<a id="sym-1078583"></a>

## __anon6dc7a2d10111::FStructEditConditionContext::GetNumericValue

Source/Editor/PropertyEditor/Private/EditConditionEvaluator.cpp, строка 64 · function

```
TOptional<double> __anon6dc7a2d10111::FStructEditConditionContext::GetNumericValue(const FString & PropertyName,TWeakObjectPtr<UFunction>=nullptr) const
```

AST · строки 64–79

```
66 Если (const FNumericProperty* Prop = CastField<FNumericProperty>(FindProperty(PropertyName)))
68   Объявляет — const void* Addr = Prop->ContainerPtrToValuePtr<void>(Memory);
69   Если (Prop->IsInteger())
71     Возвращает (double)Prop->GetSignedIntPropertyValue(Addr)
73   Если (Prop->IsFloatingPoint())
75     Возвращает Prop->GetFloatingPointPropertyValue(Addr)
78 Возвращает {}
```

<a id="sym-1078584"></a>

## __anon6dc7a2d10111::FStructEditConditionContext::GetEnumValue

Source/Editor/PropertyEditor/Private/EditConditionEvaluator.cpp, строка 81 · function

```
TOptional<FString> __anon6dc7a2d10111::FStructEditConditionContext::GetEnumValue(const FString & PropertyName,TWeakObjectPtr<UFunction>=nullptr) const
```

AST · строки 81–106

```
83 Объявляет — const FProperty* Field = FindProperty(PropertyName);
84 Объявляет — const UEnum* Enum = nullptr;
85 Объявляет — const FNumericProperty* Underlying = nullptr;
87 Если (const FEnumProperty* EnumProp = CastField<FEnumProperty>(Field))
89   Записывает в Enum значение EnumProp->GetEnum()
90   Записывает в Underlying значение EnumProp->GetUnderlyingProperty()
92 Иначе
92   Если (const FByteProperty* ByteProp = CastField<FByteProperty>(Field))
94     Записывает в Enum значение ByteProp->GetIntPropertyEnum()
95     Записывает в Underlying значение ByteProp
98 Если (Enum && Underlying && Underlying->IsInteger())
101   Объявляет — const void* Addr = Field->ContainerPtrToValuePtr<void>(Memory);
102   Объявляет — const int64 Value = Underlying->GetSignedIntPropertyValue(Addr);
103   Возвращает Enum->GetNameStringByValue(Value)
105 Возвращает {}
```

<a id="sym-1078585"></a>

## __anon6dc7a2d10111::FStructEditConditionContext::GetPointerValue

Source/Editor/PropertyEditor/Private/EditConditionEvaluator.cpp, строка 108 · function

```
TOptional<UObject * > __anon6dc7a2d10111::FStructEditConditionContext::GetPointerValue(const FString &,TWeakObjectPtr<UFunction>=nullptr) const
```

AST · строки 108–112

```
111 Возвращает {}
```

<a id="sym-1078586"></a>

## __anon6dc7a2d10111::FStructEditConditionContext::GetTypeName

Source/Editor/PropertyEditor/Private/EditConditionEvaluator.cpp, строка 114 · function

```
TOptional<FString> __anon6dc7a2d10111::FStructEditConditionContext::GetTypeName(const FString & PropertyName,TWeakObjectPtr<UFunction>=nullptr) const
```

AST · строки 114–135

```
116 Если (const FProperty* Field = FindProperty(PropertyName))
118   Если (const FEnumProperty* EnumProp = CastField<FEnumProperty>(Field))
120     Если (const UEnum* Enum = EnumProp->GetEnum())
122       Возвращает Enum->GetName()
125   Если (const FByteProperty* ByteProp = CastField<FByteProperty>(Field))
127     Если (const UEnum* Enum = ByteProp->GetIntPropertyEnum())
129       Возвращает Enum->GetName()
132   Возвращает Field->GetCPPType()
134 Возвращает {}
```

<a id="sym-1078587"></a>

## __anon6dc7a2d10111::FStructEditConditionContext::GetIntegerValueOfEnum

Source/Editor/PropertyEditor/Private/EditConditionEvaluator.cpp, строка 137 · function

```
TOptional<int64> __anon6dc7a2d10111::FStructEditConditionContext::GetIntegerValueOfEnum(const FString & EnumTypeName,const FString & MemberName) const
```

AST · строки 137–145

```
139 Если (const UEnum* EnumType = UClass::TryFindTypeSlow<UEnum>(EnumTypeName, EFindFirstObjectOptions::ExactClass))
141   Объявляет — const int64 Value = EnumType->GetValueByName(FName(*MemberName));
142   Возвращает Value != INDEX_NONE ? TOptional<int64>(Value) : TOptional<int64>()
144 Возвращает {}
```

<a id="sym-1078588"></a>

## __anon6dc7a2d10111::FStructEditConditionContext::GetFunction

Source/Editor/PropertyEditor/Private/EditConditionEvaluator.cpp, строка 147 · function

```
const TWeakObjectPtr<UFunction> __anon6dc7a2d10111::FStructEditConditionContext::GetFunction(const FString &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 147–151

```
150 Возвращает nullptr
```

<a id="sym-1078589"></a>

## __anon6dc7a2d10111::FStructEditConditionContext::FindProperty

Source/Editor/PropertyEditor/Private/EditConditionEvaluator.cpp, строка 154 · function

```
const FProperty * __anon6dc7a2d10111::FStructEditConditionContext::FindProperty(const FString & Name) const
```

AST · строки 154–157

```
156 Возвращает Struct ? Struct->FindPropertyByName(FName(*Name)) : nullptr
```

<a id="sym-1078590"></a>

## EditConditionEvaluator::IsPropertyEditable

Source/Editor/PropertyEditor/Private/EditConditionEvaluator.cpp, строка 169 · function

```
bool EditConditionEvaluator::IsPropertyEditable(const FProperty * Property,const UScriptStruct * Struct,const void * Memory)
```

AST · строки 169–191

```
174 Объявляет — const FString EditCondition = Property->GetMetaData(TEXT("EditCondition"));
175 Если (EditCondition.IsEmpty())
177   Возвращает true
180 Объявляет — static const FEditConditionParser Parser;
181 Объявляет — const TSharedPtr<FEditConditionExpression> Expr = Parser.Parse(EditCondition);
182 Если (!Expr.IsValid())
185   Возвращает true
188 Объявляет — const FStructEditConditionContext Context(Struct, Memory);
189 Объявляет — const TValueOrError<bool, FText> Result = Parser.Evaluate(*Expr, Context);
190 Возвращает !Result.HasValue() || Result.GetValue()
```

<a id="sym-1078591"></a>

## ConsumeBool

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 46 · function

```
TOptional<FExpressionError> ConsumeBool(FExpressionTokenConsumer & Consumer)
```

AST · строки 46–61

```
48 Объявляет — TOptional<FStringToken> TrueToken = Consumer.GetStream().ParseTokenIgnoreCase(TEXT("true"));
49 Если (TrueToken.IsSet())
51   Вызывает Consumer.Add(TrueToken.GetValue(), true)
54 Объявляет — TOptional<FStringToken> FalseToken = Consumer.GetStream().ParseTokenIgnoreCase(TEXT("false"));
55 Если (FalseToken.IsSet())
57   Вызывает Consumer.Add(FalseToken.GetValue(), false)
60 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1078592"></a>

## ConsumeNullPtr

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 63 · function

```
TOptional<FExpressionError> ConsumeNullPtr(FExpressionTokenConsumer & Consumer)
```

AST · строки 63–72

```
65 Объявляет — TOptional<FStringToken> NullToken = Consumer.GetStream().ParseToken(TEXT("nullptr"));
66 Если (NullToken.IsSet())
68   Вызывает Consumer.Add(NullToken.GetValue(), EditConditionParserTokens::FNullPtrToken())
71 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1078593"></a>

## ConsumeIndexNone

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 74 · function

```
TOptional<FExpressionError> ConsumeIndexNone(FExpressionTokenConsumer & Consumer)
```

AST · строки 74–83

```
76 Объявляет — TOptional<FStringToken> IndexNoneToken = Consumer.GetStream().ParseToken(TEXT("INDEX_NONE"));
77 Если (IndexNoneToken.IsSet())
79   Вызывает Consumer.Add(IndexNoneToken.GetValue(), EditConditionParserTokens::FIndexNoneToken())
82 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1078594"></a>

## ConsumePropertyName

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 85 · function

```
TOptional<FExpressionError> ConsumePropertyName(FExpressionTokenConsumer & Consumer)
```

AST · строки 85–197

```
87 Операция — enum class EParsedStringType : uint8 { Unknown, Unquoted, Quoted, }
94 Объявляет — FString PropertyName;
95 Объявляет — bool bShouldBeEnum = false;
96 Объявляет — EParsedStringType ParsedStringType = EParsedStringType::Unknown;
98 Объявляет — TCHAR OpeningQuoteChar = TEXT('\0');
99 Объявляет — int32 NumConsecutiveSlashes = 0;
101 Объявляет — TOptional<FStringToken> StringToken = Consumer.GetStream().ParseToken([&PropertyName, &bShouldBeEnum, &ParsedStringType, &OpeningQuoteChar, &NumConsecutiveSlashes](TCHAR InC) { if (ParsedStringType == EParsedStringType::Unknown) { if (InC == '"' || InC == '\'') { ParsedStringType = EParsedStringType::Quoted; OpeningQuoteChar = InC; NumConsecutiveSlashes = 0; return EParseState::Continue; } ParsedStringType = EParsedStringType::Unquoted; } check(ParsedStringType != EParsedStringType::Unknown); if (InC == ':') { bShouldBeEnum = true; } if (ParsedStringType == EParsedStringType::Unquoted) { for (const TCHAR BreakingChar : PropertyBreakingChars) { if (InC == BreakingChar) { return EParseState::StopBefore; } } PropertyName.AppendChar(InC); } else { check(ParsedStringType == EParsedStringType::Quoted); if (InC == OpeningQuoteChar && NumConsecutiveSlashes % 2 == 0) { return EParseState::StopAfter; } PropertyName.AppendChar(InC); if (InC == '\\') { NumConsecutiveSlashes++; } else { NumConsecutiveSlashes = 0; } } return EParseState::Continue; });
160 Если (ParsedStringType == EParsedStringType::Quoted)
162   Вызывает PropertyName.ReplaceEscapedCharWithCharInline()
165 Если (StringToken.IsSet())
167   Если (bShouldBeEnum)
169     Объявляет — int32 DoubleColonIndex = PropertyName.Find("::");
170     Если (DoubleColonIndex == INDEX_NONE)
172       Возвращает FExpressionError(FText::Format(LOCTEXT("PropertyContainsSingleColon", "EditCondition contains single colon in property name \"{0}\", expected double colons."), FText::FromString(PropertyName)))
175     Если (DoubleColonIndex == 0)
177       Возвращает FExpressionError(FText::Format(LOCTEXT("PropertyDoubleColonAtStart", "EditCondition contained double colon at start of property name \"{0}\", expected enum type."), FText::FromString(PropertyName)))
180     Объявляет — FString EnumType = PropertyName.Left(DoubleColonIndex);
181     Объявляет — FString EnumValue = PropertyName.RightChop(DoubleColonIndex + 2);
183     Если (EnumValue.Len() == 0)
185       Возвращает FExpressionError(FText::Format(LOCTEXT("PropertyDoubleColonAtEnd", "EditCondition contained double colon at end of property name \"{0}\", expected enum value."), FText::FromString(PropertyName)))
188     Вызывает Consumer.Add(StringToken.GetValue(), EditConditionParserTokens::FEnumToken(MoveTemp(EnumType), MoveTemp(EnumValue)))
190   Иначе
192     Вызывает Consumer.Add(StringToken.GetValue(), EditConditionParserTokens::FPropertyToken(MoveTemp(PropertyName)))
196 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1078595"></a>

## ConsumePropertyName::__anon8239f60b0102

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 102 · function

```
ConsumePropertyName::__anon8239f60b0102(TCHAR InC)
```

Лямбда AST · строки 102–158

```
101 Захват лямбды — [&PropertyName, &bShouldBeEnum, &ParsedStringType, &OpeningQuoteChar, &NumConsecutiveSlashes]
103 Если (ParsedStringType == EParsedStringType::Unknown)
105   Если (InC == '"' || InC == '\'')
107     Записывает в ParsedStringType значение EParsedStringType::Quoted
109     Записывает в OpeningQuoteChar значение InC
110     Записывает в NumConsecutiveSlashes значение 0
111     Возвращает EParseState::Continue
114   Записывает в ParsedStringType значение EParsedStringType::Unquoted
117 Вызывает check(ParsedStringType != EParsedStringType::Unknown)
119 Если (InC == ':')
121   Записывает в bShouldBeEnum значение true
124 Если (ParsedStringType == EParsedStringType::Unquoted)
126   Перебор — for (const TCHAR BreakingChar : PropertyBreakingChars)
128     Если (InC == BreakingChar)
130       Возвращает EParseState::StopBefore
134   Вызывает PropertyName.AppendChar(InC)
136 Иначе
138   Вызывает check(ParsedStringType == EParsedStringType::Quoted)
140   Если (InC == OpeningQuoteChar && NumConsecutiveSlashes % 2 == 0)
142     Возвращает EParseState::StopAfter
145   Вызывает PropertyName.AppendChar(InC)
147   Если (InC == '\\')
149     Операция — NumConsecutiveSlashes++
151   Иначе
153     Записывает в NumConsecutiveSlashes значение 0
157 Возвращает EParseState::Continue
```

<a id="sym-1078596"></a>

## LogEditConditionError

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 200 · function

```
void LogEditConditionError(const TValueOrError<ValueType,FExpressionError> & Error,const IEditConditionContext * Context=nullptr)
```

AST · строки 200–220

```
202 Если (!Error.HasError())
204   Завершает вызов без значения
207 Объявляет — const FString Message = Error.GetError().Text.ToString();
208 Объявляет — FString Formatted = Message;
209 Если (Context != nullptr)
211   Записывает в Formatted значение FString::Printf(TEXT("%s - %s"), *Context->GetContextName().ToString(), *Message)
214 Объявляет — static TSet<FString> ErrorsAlreadyLogged;
215 Если (!ErrorsAlreadyLogged.Find(Formatted))
217   Вызывает ErrorsAlreadyLogged.Add(Formatted)
218   Вызывает UE_LOGF(LogEditCondition, Error, "%ls", *Formatted)
```

<a id="sym-1078597"></a>

## GetValueInternal

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 223 · function

```
TOptional<T> GetValueInternal(const IEditConditionContext & Context,const FString & PropertyName)
```

AST · строки 223–226

```
225 Возвращает TOptional<T>()
```

<a id="sym-1078598"></a>

## GetValueInternal

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 229 · function

```
TOptional<bool> GetValueInternal(const IEditConditionContext & Context,const FString & PropertyName)
```

AST · строки 229–232

```
231 Возвращает Context.GetBoolValue(PropertyName, Context.GetFunction(PropertyName))
```

<a id="sym-1078599"></a>

## GetValueInternal

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 235 · function

```
TOptional<double> GetValueInternal(const IEditConditionContext & Context,const FString & PropertyName)
```

AST · строки 235–238

```
237 Возвращает Context.GetNumericValue(PropertyName, Context.GetFunction(PropertyName))
```

<a id="sym-1078600"></a>

## TOperand::TOperand

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 243 · function

```
TOperand::TOperand(T InValue)
```

AST · строки 243–243

```
243 Инициализирует — : Value(InValue), Property(nullptr), Context(nullptr)
243 Пустое тело функции.
```

<a id="sym-1078601"></a>

## TOperand::TOperand

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 244 · function

```
TOperand::TOperand(const EditConditionParserTokens::FPropertyToken & InProperty,const IEditConditionContext & InContext)
```

AST · строки 244–245

```
244 Инициализирует — : Property(&InProperty), Context(&InContext)
245 Пустое тело функции.
```

<a id="sym-1078602"></a>

## TOperand::IsProperty

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 247 · function

```
bool TOperand::IsProperty() const
```

Результат определяет оператор != для левого операнда Property и правого операнда nullptr.

AST · строки 247–247

```
247 Возвращает Property != nullptr
```

<a id="sym-1078603"></a>

## TOperand::GetValue

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 248 · function

```
TOptional<T> TOperand::GetValue() const
```

AST · строки 248–256

```
250 Если (IsProperty())
252   Возвращает GetValueInternal<T>(*Context, Property->PropertyName)
255 Возвращает TOptional<T>(Value)
```

<a id="sym-1078604"></a>

## TOperand::GetName

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 258 · function

```
const FString & TOperand::GetName() const
```

Границы Ctags · строки 258–258

```
258 Вызывает check(IsProperty())
258 Возвращает Property->PropertyName
```

<a id="sym-1078605"></a>

## ApplyNot

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 266 · function

```
FExpressionResult ApplyNot(TOperand<bool> A)
```

AST · строки 266–274

```
268 Объявляет — TOptional<bool> Value = A.GetValue();
269 Если (Value.IsSet())
271   Возвращает MakeValue(!Value.GetValue())
273 Возвращает MakeError(FText::Format(LOCTEXT("InvalidOperand", "EditCondition attempted to use an invalid operand \"{0}\"."), FText::FromString(A.GetName())))
```

<a id="sym-1078606"></a>

## ApplyBinary

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 277 · function

```
FExpressionResult ApplyBinary(TOperand<T> A,TOperand<T> B,Function Apply)
```

AST · строки 277–292

```
279 Объявляет — TOptional<T> ValueA = A.GetValue();
280 Если (!ValueA.IsSet())
282   Возвращает MakeError(FText::Format(LOCTEXT("InvalidOperand", "EditCondition attempted to use an invalid operand \"{0}\"."), FText::FromString(A.GetName())))
285 Объявляет — TOptional<T> ValueB = B.GetValue();
286 Если (!ValueB.IsSet())
288   Возвращает MakeError(FText::Format(LOCTEXT("InvalidOperand", "EditCondition attempted to use an invalid operand \"{0}\"."), FText::FromString(B.GetName())))
291 Возвращает MakeValue(Apply(ValueA.GetValue(), ValueB.GetValue()))
```

<a id="sym-1078607"></a>

## ApplyBitwiseAnd

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 294 · function

```
FExpressionResult ApplyBitwiseAnd(const EditConditionParserTokens::FPropertyToken & Property,const EditConditionParserTokens::FEnumToken & Enum,const IEditConditionContext & Context)
```

AST · строки 294–309

```
296 Объявляет — TOptional<int64> EnumValue = Context.GetIntegerValueOfEnum(Enum.Type, Enum.Value);
297 Если (!EnumValue.IsSet())
299   Возвращает MakeError(FText::Format(LOCTEXT("InvalidEnumValue", "EditCondition attempted to use an invalid enum value \"{0}::{1}\"."), FText::FromString(Enum.Type), FText::FromString(Enum.Value)))
302 Объявляет — TOptional<int64> PropertyValue = Context.GetIntegerValue(Property.PropertyName, Context.GetFunction(Property.PropertyName));
303 Если (!PropertyValue.IsSet())
305   Возвращает MakeError(FText::Format(LOCTEXT("InvalidOperand", "EditCondition attempted to use an invalid operand \"{0}\"."), FText::FromString(Property.PropertyName)))
308 Возвращает MakeValue((PropertyValue.Get(0) & EnumValue.Get(0)) != 0)
```

<a id="sym-1078608"></a>

## ApplyPropertyIsNull

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 311 · function

```
FExpressionResult ApplyPropertyIsNull(const EditConditionParserTokens::FPropertyToken & Property,const IEditConditionContext & Context,bool bNegate)
```

AST · строки 311–334

```
313 Объявляет — TWeakObjectPtr<UFunction> CachedFunction = Context.GetFunction(Property.PropertyName);
315 Объявляет — TOptional<FString> TypeName = Context.GetTypeName(Property.PropertyName, CachedFunction);
316 Если (!TypeName.IsSet())
318   Возвращает MakeError(FText::Format(LOCTEXT("InvalidOperand", "EditCondition attempted to use an invalid operand \"{0}\"."), FText::FromString(Property.PropertyName)))
321 Объявляет — TOptional<UObject*> Ptr = Context.GetPointerValue(Property.PropertyName, CachedFunction);
322 Если (!Ptr.IsSet())
324   Возвращает MakeError(FText::Format(LOCTEXT("InvalidOperand", "EditCondition attempted to use an invalid operand \"{0}\"."), FText::FromString(Property.PropertyName)))
327 Объявляет — bool bIsNull = Ptr.GetValue() == nullptr;
328 Если (bNegate)
330   Записывает в bIsNull значение !bIsNull
333 Возвращает MakeValue(bIsNull)
```

<a id="sym-1078609"></a>

## ApplyPropertyIsIndexNone

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 336 · function

```
FExpressionResult ApplyPropertyIsIndexNone(const EditConditionParserTokens::FPropertyToken & Property,const IEditConditionContext & Context,bool bNegate)
```

AST · строки 336–359

```
338 Объявляет — TWeakObjectPtr<UFunction> CachedFunction = Context.GetFunction(Property.PropertyName);
340 Объявляет — TOptional<FString> TypeName = Context.GetTypeName(Property.PropertyName, CachedFunction);
341 Если (!TypeName.IsSet())
343   Возвращает MakeError(FText::Format(LOCTEXT("InvalidOperand", "EditCondition attempted to use an invalid operand \"{0}\"."), FText::FromString(Property.PropertyName)))
346 Объявляет — TOptional<int64> Value = Context.GetIntegerValue(Property.PropertyName, CachedFunction);
347 Если (!Value.IsSet())
349   Возвращает MakeError(FText::Format(LOCTEXT("InvalidOperand", "EditCondition attempted to use an invalid operand \"{0}\"."), FText::FromString(Property.PropertyName)))
352 Объявляет — bool bIsIndexNone = Value.GetValue() == (int64)INDEX_NONE;
353 Если (bNegate)
355   Записывает в bIsIndexNone значение !bIsIndexNone
358 Возвращает MakeValue(bIsIndexNone)
```

<a id="sym-1078610"></a>

## ApplyPropertiesEqual

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 361 · function

```
FExpressionResult ApplyPropertiesEqual(const EditConditionParserTokens::FPropertyToken & A,const EditConditionParserTokens::FPropertyToken & B,const IEditConditionContext & Context,bool bNegate)
```

AST · строки 361–416

```
363 Объявляет — TWeakObjectPtr<UFunction> CachedFunctionA = Context.GetFunction(A.PropertyName);
364 Объявляет — TWeakObjectPtr<UFunction> CachedFunctionB = Context.GetFunction(A.PropertyName);
366 Объявляет — TOptional<UObject*> PtrA = Context.GetPointerValue(A.PropertyName, CachedFunctionA);
367 Объявляет — TOptional<UObject*> PtrB = Context.GetPointerValue(B.PropertyName, CachedFunctionB);
368 Если (PtrA.IsSet() && PtrB.IsSet())
370   Объявляет — const bool bAreEqual = PtrA.GetValue() == PtrB.GetValue();
371   Возвращает MakeValue(bNegate ? !bAreEqual : bAreEqual)
374 Объявляет — TOptional<FString> TypeNameA = Context.GetTypeName(A.PropertyName, CachedFunctionA);
375 Объявляет — TOptional<FString> TypeNameB = Context.GetTypeName(B.PropertyName, CachedFunctionB);
376 Если (!TypeNameA.IsSet())
378   Возвращает MakeError(FText::Format(LOCTEXT("InvalidOperand", "EditCondition attempted to use an invalid operand \"{0}\"."), FText::FromString(A.PropertyName)))
381 Если (!TypeNameB.IsSet())
383   Возвращает MakeError(FText::Format(LOCTEXT("InvalidOperand", "EditCondition attempted to use an invalid operand \"{0}\"."), FText::FromString(B.PropertyName)))
386 Если (TypeNameA.GetValue() != TypeNameB.GetValue())
388   Возвращает MakeError(FText::Format(LOCTEXT("OperandTypeMismatch", "EditCondition attempted to compare operands of different types: \"{0}\" and \"{1}\"."), FText::FromString(A.PropertyName), FText::FromString(B.PropertyName)))
391 Объявляет — TOptional<bool> BoolA = Context.GetBoolValue(A.PropertyName, CachedFunctionA);
392 Объявляет — TOptional<bool> BoolB = Context.GetBoolValue(B.PropertyName, CachedFunctionB);
393 Если (BoolA.IsSet() && BoolB.IsSet())
395   Объявляет — const bool bAreEqual = BoolA.GetValue() == BoolB.GetValue();
396   Возвращает MakeValue(bNegate ? !bAreEqual : bAreEqual)
399 Объявляет — TOptional<double> DoubleA = Context.GetNumericValue(A.PropertyName, CachedFunctionA);
400 Объявляет — TOptional<double> DoubleB = Context.GetNumericValue(B.PropertyName, CachedFunctionB);
401 Если (DoubleA.IsSet() && DoubleB.IsSet())
403   Объявляет — const bool bAreEqual = DoubleA.GetValue() == DoubleB.GetValue();
404   Возвращает MakeValue(bNegate ? !bAreEqual : bAreEqual)
407 Объявляет — TOptional<FString> EnumA = Context.GetEnumValue(A.PropertyName, CachedFunctionA);
408 Объявляет — TOptional<FString> EnumB = Context.GetEnumValue(B.PropertyName, CachedFunctionB);
409 Если (EnumA.IsSet() && EnumB.IsSet())
411   Объявляет — const bool bAreEqual = EnumA.GetValue() == EnumB.GetValue();
412   Возвращает MakeValue(bNegate ? !bAreEqual : bAreEqual)
415 Возвращает MakeError(FText::Format(LOCTEXT("OperandTypeMismatch", "EditCondition attempted to compare operands of different types: \"{0}\" and \"{1}\"."), FText::FromString(A.PropertyName), FText::FromString(B.PropertyName)))
```

<a id="sym-1078611"></a>

## CreateBooleanOperators

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 418 · function

```
void CreateBooleanOperators(TOperatorJumpTable<IEditConditionContext> & OperatorJumpTable)
```

AST · строки 418–495

```
420 Объявляет — using namespace EditConditionParserTokens;
422 Вызывает OperatorJumpTable.MapPreUnary<FNot>([](bool A) { return !A; })
423 Вызывает OperatorJumpTable.MapPreUnary<FNot>([](const FPropertyToken& A, const IEditConditionContext* Context) { return ApplyNot(TOperand<bool>(A, *Context)); })
430 Объявляет — auto ApplyAnd = [](bool First, bool Second) { return First && Second; };
432 Вызывает OperatorJumpTable.MapBinary<FAnd>(ApplyAnd)
433 Вызывает OperatorJumpTable.MapBinary<FAnd>([ApplyAnd](const FPropertyToken& A, bool B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<bool>(A, *Context), TOperand<bool>(B), ApplyAnd); })
437 Вызывает OperatorJumpTable.MapBinary<FAnd>([ApplyAnd](bool A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<bool>(A), TOperand<bool>(B, *Context), ApplyAnd); })
441 Вызывает OperatorJumpTable.MapBinary<FAnd>([ApplyAnd](const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<bool>(A, *Context), TOperand<bool>(B, *Context), ApplyAnd); })
449 Объявляет — auto ApplyOr = [](bool First, bool Second) { return First || Second; };
451 Вызывает OperatorJumpTable.MapBinary<FOr>(ApplyOr)
452 Вызывает OperatorJumpTable.MapBinary<FOr>([ApplyOr](const FPropertyToken& A, bool B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<bool>(A, *Context), TOperand<bool>(B), ApplyOr); })
456 Вызывает OperatorJumpTable.MapBinary<FOr>([ApplyOr](bool A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<bool>(A), TOperand<bool>(B, *Context), ApplyOr); })
460 Вызывает OperatorJumpTable.MapBinary<FOr>([ApplyOr](const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<bool>(A, *Context), TOperand<bool>(B, *Context), ApplyOr); })
468 Объявляет — auto ApplyEqual = [](bool First, bool Second) { return First == Second; };
470 Вызывает OperatorJumpTable.MapBinary<FEqual>(ApplyEqual)
471 Вызывает OperatorJumpTable.MapBinary<FEqual>([ApplyEqual](const FPropertyToken& A, bool B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<bool>(A, *Context), TOperand<bool>(B), ApplyEqual); })
475 Вызывает OperatorJumpTable.MapBinary<FEqual>([ApplyEqual](bool A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<bool>(A), TOperand<bool>(B, *Context), ApplyEqual); })
483 Объявляет — auto ApplyNotEqual = [](bool First, bool Second) { return First != Second; };
485 Вызывает OperatorJumpTable.MapBinary<FNotEqual>(ApplyNotEqual)
486 Вызывает OperatorJumpTable.MapBinary<FNotEqual>([ApplyNotEqual](const FPropertyToken& A, bool B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<bool>(A, *Context), TOperand<bool>(B), ApplyNotEqual); })
490 Вызывает OperatorJumpTable.MapBinary<FNotEqual>([ApplyNotEqual](bool A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<bool>(A), TOperand<bool>(B, *Context), ApplyNotEqual); })
```

<a id="sym-1078612"></a>

## CreateBooleanOperators::__anon8239f60b0202

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 422 · function

```
CreateBooleanOperators::__anon8239f60b0202(bool A)
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — []
422 Возвращает !A
```

<a id="sym-1078613"></a>

## CreateBooleanOperators::__anon8239f60b0302

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 424 · function

```
CreateBooleanOperators::__anon8239f60b0302(const FPropertyToken& A, const IEditConditionContext* Context)
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — []
425 Возвращает ApplyNot(TOperand<bool>(A, *Context))
```

<a id="sym-1078614"></a>

## CreateBooleanOperators::__anon8239f60b0402

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 430 · function

```
CreateBooleanOperators::__anon8239f60b0402(bool First, bool Second)
```

Лямбда AST · строки 430–430

```
430 Захват лямбды — []
430 Возвращает First && Second
```

<a id="sym-1078615"></a>

## CreateBooleanOperators::__anon8239f60b0502

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 434 · function

```
CreateBooleanOperators::__anon8239f60b0502(const FPropertyToken& A, bool B, const IEditConditionContext* Context)
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [ApplyAnd]
435 Возвращает ApplyBinary(TOperand<bool>(A, *Context), TOperand<bool>(B), ApplyAnd)
```

<a id="sym-1078616"></a>

## CreateBooleanOperators::__anon8239f60b0602

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 438 · function

```
CreateBooleanOperators::__anon8239f60b0602(bool A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 438–440

```
437 Захват лямбды — [ApplyAnd]
439 Возвращает ApplyBinary(TOperand<bool>(A), TOperand<bool>(B, *Context), ApplyAnd)
```

<a id="sym-1078617"></a>

## CreateBooleanOperators::__anon8239f60b0702

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 442 · function

```
CreateBooleanOperators::__anon8239f60b0702(const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 442–444

```
441 Захват лямбды — [ApplyAnd]
443 Возвращает ApplyBinary(TOperand<bool>(A, *Context), TOperand<bool>(B, *Context), ApplyAnd)
```

<a id="sym-1078618"></a>

## CreateBooleanOperators::__anon8239f60b0802

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 449 · function

```
CreateBooleanOperators::__anon8239f60b0802(bool First, bool Second)
```

Лямбда AST · строки 449–449

```
449 Захват лямбды — []
449 Возвращает First || Second
```

<a id="sym-1078619"></a>

## CreateBooleanOperators::__anon8239f60b0902

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 453 · function

```
CreateBooleanOperators::__anon8239f60b0902(const FPropertyToken& A, bool B, const IEditConditionContext* Context)
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — [ApplyOr]
454 Возвращает ApplyBinary(TOperand<bool>(A, *Context), TOperand<bool>(B), ApplyOr)
```

<a id="sym-1078620"></a>

## CreateBooleanOperators::__anon8239f60b0a02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 457 · function

```
CreateBooleanOperators::__anon8239f60b0a02(bool A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — [ApplyOr]
458 Возвращает ApplyBinary(TOperand<bool>(A), TOperand<bool>(B, *Context), ApplyOr)
```

<a id="sym-1078621"></a>

## CreateBooleanOperators::__anon8239f60b0b02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 461 · function

```
CreateBooleanOperators::__anon8239f60b0b02(const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — [ApplyOr]
462 Возвращает ApplyBinary(TOperand<bool>(A, *Context), TOperand<bool>(B, *Context), ApplyOr)
```

<a id="sym-1078622"></a>

## CreateBooleanOperators::__anon8239f60b0c02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 468 · function

```
CreateBooleanOperators::__anon8239f60b0c02(bool First, bool Second)
```

Лямбда AST · строки 468–468

```
468 Захват лямбды — []
468 Возвращает First == Second
```

<a id="sym-1078623"></a>

## CreateBooleanOperators::__anon8239f60b0d02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 472 · function

```
CreateBooleanOperators::__anon8239f60b0d02(const FPropertyToken& A, bool B, const IEditConditionContext* Context)
```

Лямбда AST · строки 472–474

```
471 Захват лямбды — [ApplyEqual]
473 Возвращает ApplyBinary(TOperand<bool>(A, *Context), TOperand<bool>(B), ApplyEqual)
```

<a id="sym-1078624"></a>

## CreateBooleanOperators::__anon8239f60b0e02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 476 · function

```
CreateBooleanOperators::__anon8239f60b0e02(bool A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 476–478

```
475 Захват лямбды — [ApplyEqual]
477 Возвращает ApplyBinary(TOperand<bool>(A), TOperand<bool>(B, *Context), ApplyEqual)
```

<a id="sym-1078625"></a>

## CreateBooleanOperators::__anon8239f60b0f02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 483 · function

```
CreateBooleanOperators::__anon8239f60b0f02(bool First, bool Second)
```

Лямбда AST · строки 483–483

```
483 Захват лямбды — []
483 Возвращает First != Second
```

<a id="sym-1078626"></a>

## CreateBooleanOperators::__anon8239f60b1002

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 487 · function

```
CreateBooleanOperators::__anon8239f60b1002(const FPropertyToken& A, bool B, const IEditConditionContext* Context)
```

Лямбда AST · строки 487–489

```
486 Захват лямбды — [ApplyNotEqual]
488 Возвращает ApplyBinary(TOperand<bool>(A, *Context), TOperand<bool>(B), ApplyNotEqual)
```

<a id="sym-1078627"></a>

## CreateBooleanOperators::__anon8239f60b1102

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 491 · function

```
CreateBooleanOperators::__anon8239f60b1102(bool A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 491–493

```
490 Захват лямбды — [ApplyNotEqual]
492 Возвращает ApplyBinary(TOperand<bool>(A), TOperand<bool>(B, *Context), ApplyNotEqual)
```

<a id="sym-1078628"></a>

## CreateNumberOperators

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 498 · function

```
void CreateNumberOperators(TOperatorJumpTable<IEditConditionContext> & OperatorJumpTable)
```

AST · строки 498–683

```
500 Объявляет — using namespace EditConditionParserTokens;
504 Объявляет — auto ApplyEqual = [](T First, T Second) { return First == Second; };
506 Вызывает OperatorJumpTable.MapBinary<FEqual>(ApplyEqual)
507 Вызывает OperatorJumpTable.MapBinary<FEqual>([ApplyEqual](const FPropertyToken& A, T B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyEqual); })
511 Вызывает OperatorJumpTable.MapBinary<FEqual>([ApplyEqual](T A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyEqual); })
519 Объявляет — auto ApplyNotEqual = [](T First, T Second) { return First != Second; };
521 Вызывает OperatorJumpTable.MapBinary<FNotEqual>(ApplyNotEqual)
522 Вызывает OperatorJumpTable.MapBinary<FNotEqual>([ApplyNotEqual](const FPropertyToken& A, T B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyNotEqual); })
526 Вызывает OperatorJumpTable.MapBinary<FNotEqual>([ApplyNotEqual](T A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyNotEqual); })
534 Объявляет — auto ApplyGreater = [](T First, T Second) { return First > Second; };
536 Вызывает OperatorJumpTable.MapBinary<FGreater>(ApplyGreater)
537 Вызывает OperatorJumpTable.MapBinary<FGreater>([ApplyGreater](const FPropertyToken& A, T B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyGreater); })
541 Вызывает OperatorJumpTable.MapBinary<FGreater>([ApplyGreater](T A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyGreater); })
545 Вызывает OperatorJumpTable.MapBinary<FGreater>([ApplyGreater](const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyGreater); })
553 Объявляет — auto ApplyGreaterEqual = [](T First, T Second) { return First >= Second; };
555 Вызывает OperatorJumpTable.MapBinary<FGreaterEqual>(ApplyGreaterEqual)
556 Вызывает OperatorJumpTable.MapBinary<FGreaterEqual>([ApplyGreaterEqual](const FPropertyToken& A, T B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyGreaterEqual); })
560 Вызывает OperatorJumpTable.MapBinary<FGreaterEqual>([ApplyGreaterEqual](T A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyGreaterEqual); })
564 Вызывает OperatorJumpTable.MapBinary<FGreaterEqual>([ApplyGreaterEqual](const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyGreaterEqual); })
572 Объявляет — auto ApplyLess = [](T First, T Second) { return First < Second; };
574 Вызывает OperatorJumpTable.MapBinary<FLess>(ApplyLess)
575 Вызывает OperatorJumpTable.MapBinary<FLess>([ApplyLess](const FPropertyToken& A, T B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyLess); })
579 Вызывает OperatorJumpTable.MapBinary<FLess>([ApplyLess](T A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyLess); })
583 Вызывает OperatorJumpTable.MapBinary<FLess>([ApplyLess](const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyLess); })
591 Объявляет — auto ApplyLessEqual = [](T First, T Second) { return First <= Second; };
593 Вызывает OperatorJumpTable.MapBinary<FLessEqual>(ApplyLessEqual)
594 Вызывает OperatorJumpTable.MapBinary<FLessEqual>([ApplyLessEqual](const FPropertyToken& A, T B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyLessEqual); })
598 Вызывает OperatorJumpTable.MapBinary<FLessEqual>([ApplyLessEqual](T A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyLessEqual); })
602 Вызывает OperatorJumpTable.MapBinary<FLessEqual>([ApplyLessEqual](const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyLessEqual); })
610 Объявляет — auto ApplyAdd = [](T First, T Second) { return First + Second; };
612 Вызывает OperatorJumpTable.MapBinary<FAdd>(ApplyAdd)
613 Вызывает OperatorJumpTable.MapBinary<FAdd>([ApplyAdd](const FPropertyToken& A, T B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyAdd); })
617 Вызывает OperatorJumpTable.MapBinary<FAdd>([ApplyAdd](T A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyAdd); })
621 Вызывает OperatorJumpTable.MapBinary<FAdd>([ApplyAdd](const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyAdd); })
629 Объявляет — auto ApplySubtract = [](T First, T Second) { return First - Second; };
631 Вызывает OperatorJumpTable.MapBinary<FSubtract>(ApplySubtract)
632 Вызывает OperatorJumpTable.MapBinary<FSubtract>([ApplySubtract](const FPropertyToken& A, T B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplySubtract); })
636 Вызывает OperatorJumpTable.MapBinary<FSubtract>([ApplySubtract](T A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplySubtract); })
640 Вызывает OperatorJumpTable.MapBinary<FSubtract>([ApplySubtract](const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplySubtract); })
648 Объявляет — auto ApplyMultiply = [](T First, T Second) { return First * Second; };
650 Вызывает OperatorJumpTable.MapBinary<FMultiply>(ApplyMultiply)
651 Вызывает OperatorJumpTable.MapBinary<FMultiply>([ApplyMultiply](const FPropertyToken& A, T B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyMultiply); })
655 Вызывает OperatorJumpTable.MapBinary<FMultiply>([ApplyMultiply](T A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyMultiply); })
659 Вызывает OperatorJumpTable.MapBinary<FMultiply>([ApplyMultiply](const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyMultiply); })
667 Объявляет — auto ApplyDivide = [](T First, T Second) { return First / Second; };
669 Вызывает OperatorJumpTable.MapBinary<FDivide>(ApplyDivide)
670 Вызывает OperatorJumpTable.MapBinary<FDivide>([ApplyDivide](const FPropertyToken& A, T B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyDivide); })
674 Вызывает OperatorJumpTable.MapBinary<FDivide>([ApplyDivide](T A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyDivide); })
678 Вызывает OperatorJumpTable.MapBinary<FDivide>([ApplyDivide](const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context) { return ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyDivide); })
```

<a id="sym-1078629"></a>

## CreateNumberOperators::__anon8239f60b1202

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 504 · function

```
CreateNumberOperators::__anon8239f60b1202(T First, T Second)
```

Лямбда AST · строки 504–504

```
504 Захват лямбды — []
504 Возвращает First == Second
```

<a id="sym-1078630"></a>

## CreateNumberOperators::__anon8239f60b1302

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 508 · function

```
CreateNumberOperators::__anon8239f60b1302(const FPropertyToken& A, T B, const IEditConditionContext* Context)
```

Лямбда AST · строки 508–510

```
507 Захват лямбды — [ApplyEqual]
509 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyEqual)
```

<a id="sym-1078631"></a>

## CreateNumberOperators::__anon8239f60b1402

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 512 · function

```
CreateNumberOperators::__anon8239f60b1402(T A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 512–514

```
511 Захват лямбды — [ApplyEqual]
513 Возвращает ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyEqual)
```

<a id="sym-1078632"></a>

## CreateNumberOperators::__anon8239f60b1502

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 519 · function

```
CreateNumberOperators::__anon8239f60b1502(T First, T Second)
```

Лямбда AST · строки 519–519

```
519 Захват лямбды — []
519 Возвращает First != Second
```

<a id="sym-1078633"></a>

## CreateNumberOperators::__anon8239f60b1602

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 523 · function

```
CreateNumberOperators::__anon8239f60b1602(const FPropertyToken& A, T B, const IEditConditionContext* Context)
```

Лямбда AST · строки 523–525

```
522 Захват лямбды — [ApplyNotEqual]
524 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyNotEqual)
```

<a id="sym-1078634"></a>

## CreateNumberOperators::__anon8239f60b1702

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 527 · function

```
CreateNumberOperators::__anon8239f60b1702(T A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 527–529

```
526 Захват лямбды — [ApplyNotEqual]
528 Возвращает ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyNotEqual)
```

<a id="sym-1078635"></a>

## CreateNumberOperators::__anon8239f60b1802

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 534 · function

```
CreateNumberOperators::__anon8239f60b1802(T First, T Second)
```

Лямбда AST · строки 534–534

```
534 Захват лямбды — []
534 Возвращает First > Second
```

<a id="sym-1078636"></a>

## CreateNumberOperators::__anon8239f60b1902

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 538 · function

```
CreateNumberOperators::__anon8239f60b1902(const FPropertyToken& A, T B, const IEditConditionContext* Context)
```

Лямбда AST · строки 538–540

```
537 Захват лямбды — [ApplyGreater]
539 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyGreater)
```

<a id="sym-1078637"></a>

## CreateNumberOperators::__anon8239f60b1a02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 542 · function

```
CreateNumberOperators::__anon8239f60b1a02(T A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 542–544

```
541 Захват лямбды — [ApplyGreater]
543 Возвращает ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyGreater)
```

<a id="sym-1078638"></a>

## CreateNumberOperators::__anon8239f60b1b02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 546 · function

```
CreateNumberOperators::__anon8239f60b1b02(const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 546–548

```
545 Захват лямбды — [ApplyGreater]
547 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyGreater)
```

<a id="sym-1078639"></a>

## CreateNumberOperators::__anon8239f60b1c02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 553 · function

```
CreateNumberOperators::__anon8239f60b1c02(T First, T Second)
```

Лямбда AST · строки 553–553

```
553 Захват лямбды — []
553 Возвращает First >= Second
```

<a id="sym-1078640"></a>

## CreateNumberOperators::__anon8239f60b1d02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 557 · function

```
CreateNumberOperators::__anon8239f60b1d02(const FPropertyToken& A, T B, const IEditConditionContext* Context)
```

Лямбда AST · строки 557–559

```
556 Захват лямбды — [ApplyGreaterEqual]
558 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyGreaterEqual)
```

<a id="sym-1078641"></a>

## CreateNumberOperators::__anon8239f60b1e02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 561 · function

```
CreateNumberOperators::__anon8239f60b1e02(T A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 561–563

```
560 Захват лямбды — [ApplyGreaterEqual]
562 Возвращает ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyGreaterEqual)
```

<a id="sym-1078642"></a>

## CreateNumberOperators::__anon8239f60b1f02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 565 · function

```
CreateNumberOperators::__anon8239f60b1f02(const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — [ApplyGreaterEqual]
566 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyGreaterEqual)
```

<a id="sym-1078643"></a>

## CreateNumberOperators::__anon8239f60b2002

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 572 · function

```
CreateNumberOperators::__anon8239f60b2002(T First, T Second)
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — []
572 Возвращает First < Second
```

<a id="sym-1078644"></a>

## CreateNumberOperators::__anon8239f60b2102

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 576 · function

```
CreateNumberOperators::__anon8239f60b2102(const FPropertyToken& A, T B, const IEditConditionContext* Context)
```

Лямбда AST · строки 576–578

```
575 Захват лямбды — [ApplyLess]
577 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyLess)
```

<a id="sym-1078645"></a>

## CreateNumberOperators::__anon8239f60b2202

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 580 · function

```
CreateNumberOperators::__anon8239f60b2202(T A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 580–582

```
579 Захват лямбды — [ApplyLess]
581 Возвращает ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyLess)
```

<a id="sym-1078646"></a>

## CreateNumberOperators::__anon8239f60b2302

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 584 · function

```
CreateNumberOperators::__anon8239f60b2302(const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 584–586

```
583 Захват лямбды — [ApplyLess]
585 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyLess)
```

<a id="sym-1078647"></a>

## CreateNumberOperators::__anon8239f60b2402

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 591 · function

```
CreateNumberOperators::__anon8239f60b2402(T First, T Second)
```

Лямбда AST · строки 591–591

```
591 Захват лямбды — []
591 Возвращает First <= Second
```

<a id="sym-1078648"></a>

## CreateNumberOperators::__anon8239f60b2502

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 595 · function

```
CreateNumberOperators::__anon8239f60b2502(const FPropertyToken& A, T B, const IEditConditionContext* Context)
```

Лямбда AST · строки 595–597

```
594 Захват лямбды — [ApplyLessEqual]
596 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyLessEqual)
```

<a id="sym-1078649"></a>

## CreateNumberOperators::__anon8239f60b2602

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 599 · function

```
CreateNumberOperators::__anon8239f60b2602(T A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 599–601

```
598 Захват лямбды — [ApplyLessEqual]
600 Возвращает ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyLessEqual)
```

<a id="sym-1078650"></a>

## CreateNumberOperators::__anon8239f60b2702

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 603 · function

```
CreateNumberOperators::__anon8239f60b2702(const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 603–605

```
602 Захват лямбды — [ApplyLessEqual]
604 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyLessEqual)
```

<a id="sym-1078651"></a>

## CreateNumberOperators::__anon8239f60b2802

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 610 · function

```
CreateNumberOperators::__anon8239f60b2802(T First, T Second)
```

Лямбда AST · строки 610–610

```
610 Захват лямбды — []
610 Возвращает First + Second
```

<a id="sym-1078652"></a>

## CreateNumberOperators::__anon8239f60b2902

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 614 · function

```
CreateNumberOperators::__anon8239f60b2902(const FPropertyToken& A, T B, const IEditConditionContext* Context)
```

Лямбда AST · строки 614–616

```
613 Захват лямбды — [ApplyAdd]
615 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyAdd)
```

<a id="sym-1078653"></a>

## CreateNumberOperators::__anon8239f60b2a02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 618 · function

```
CreateNumberOperators::__anon8239f60b2a02(T A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — [ApplyAdd]
619 Возвращает ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyAdd)
```

<a id="sym-1078654"></a>

## CreateNumberOperators::__anon8239f60b2b02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 622 · function

```
CreateNumberOperators::__anon8239f60b2b02(const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 622–624

```
621 Захват лямбды — [ApplyAdd]
623 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyAdd)
```

<a id="sym-1078655"></a>

## CreateNumberOperators::__anon8239f60b2c02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 629 · function

```
CreateNumberOperators::__anon8239f60b2c02(T First, T Second)
```

Лямбда AST · строки 629–629

```
629 Захват лямбды — []
629 Возвращает First - Second
```

<a id="sym-1078656"></a>

## CreateNumberOperators::__anon8239f60b2d02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 633 · function

```
CreateNumberOperators::__anon8239f60b2d02(const FPropertyToken& A, T B, const IEditConditionContext* Context)
```

Лямбда AST · строки 633–635

```
632 Захват лямбды — [ApplySubtract]
634 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplySubtract)
```

<a id="sym-1078657"></a>

## CreateNumberOperators::__anon8239f60b2e02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 637 · function

```
CreateNumberOperators::__anon8239f60b2e02(T A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 637–639

```
636 Захват лямбды — [ApplySubtract]
638 Возвращает ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplySubtract)
```

<a id="sym-1078658"></a>

## CreateNumberOperators::__anon8239f60b2f02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 641 · function

```
CreateNumberOperators::__anon8239f60b2f02(const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 641–643

```
640 Захват лямбды — [ApplySubtract]
642 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplySubtract)
```

<a id="sym-1078659"></a>

## CreateNumberOperators::__anon8239f60b3002

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 648 · function

```
CreateNumberOperators::__anon8239f60b3002(T First, T Second)
```

Лямбда AST · строки 648–648

```
648 Захват лямбды — []
648 Возвращает First * Second
```

<a id="sym-1078660"></a>

## CreateNumberOperators::__anon8239f60b3102

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 652 · function

```
CreateNumberOperators::__anon8239f60b3102(const FPropertyToken& A, T B, const IEditConditionContext* Context)
```

Лямбда AST · строки 652–654

```
651 Захват лямбды — [ApplyMultiply]
653 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyMultiply)
```

<a id="sym-1078661"></a>

## CreateNumberOperators::__anon8239f60b3202

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 656 · function

```
CreateNumberOperators::__anon8239f60b3202(T A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 656–658

```
655 Захват лямбды — [ApplyMultiply]
657 Возвращает ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyMultiply)
```

<a id="sym-1078662"></a>

## CreateNumberOperators::__anon8239f60b3302

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 660 · function

```
CreateNumberOperators::__anon8239f60b3302(const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 660–662

```
659 Захват лямбды — [ApplyMultiply]
661 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyMultiply)
```

<a id="sym-1078663"></a>

## CreateNumberOperators::__anon8239f60b3402

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 667 · function

```
CreateNumberOperators::__anon8239f60b3402(T First, T Second)
```

Лямбда AST · строки 667–667

```
667 Захват лямбды — []
667 Возвращает First / Second
```

<a id="sym-1078664"></a>

## CreateNumberOperators::__anon8239f60b3502

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 671 · function

```
CreateNumberOperators::__anon8239f60b3502(const FPropertyToken& A, T B, const IEditConditionContext* Context)
```

Лямбда AST · строки 671–673

```
670 Захват лямбды — [ApplyDivide]
672 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B), ApplyDivide)
```

<a id="sym-1078665"></a>

## CreateNumberOperators::__anon8239f60b3602

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 675 · function

```
CreateNumberOperators::__anon8239f60b3602(T A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 675–677

```
674 Захват лямбды — [ApplyDivide]
676 Возвращает ApplyBinary(TOperand<T>(A), TOperand<T>(B, *Context), ApplyDivide)
```

<a id="sym-1078666"></a>

## CreateNumberOperators::__anon8239f60b3702

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 679 · function

```
CreateNumberOperators::__anon8239f60b3702(const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 679–681

```
678 Захват лямбды — [ApplyDivide]
680 Возвращает ApplyBinary(TOperand<T>(A, *Context), TOperand<T>(B, *Context), ApplyDivide)
```

<a id="sym-1078667"></a>

## EnumPropertyEquals

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 685 · function

```
FExpressionResult EnumPropertyEquals(const EditConditionParserTokens::FEnumToken & Enum,const EditConditionParserTokens::FPropertyToken & Property,const IEditConditionContext & Context,bool bNegate)
```

AST · строки 685–708

```
687 Объявляет — TWeakObjectPtr<UFunction> CachedFunction = Context.GetFunction(Property.PropertyName);
689 Объявляет — TOptional<FString> TypeName = Context.GetTypeName(Property.PropertyName, CachedFunction);
690 Если (!TypeName.IsSet())
692   Возвращает MakeError(FText::Format(LOCTEXT("InvalidOperand_Type", "EditCondition attempted to use an invalid operand \"{0}\" (type error)."), FText::FromString(Property.PropertyName)))
695 Если (TypeName.GetValue() != Enum.Type)
697   Возвращает MakeError(FText::Format(LOCTEXT("OperandTypeMismatch", "EditCondition attempted to compare operands of different types: \"{0}\" and \"{1}\"."), FText::FromString(Property.PropertyName), FText::FromString(Enum.Type + TEXT("::") + Enum.Value)))
700 Объявляет — TOptional<FString> ValueProp = Context.GetEnumValue(Property.PropertyName, CachedFunction);
701 Если (!ValueProp.IsSet())
703   Возвращает MakeError(FText::Format(LOCTEXT("InvalidOperand_Value", "EditCondition attempted to use an invalid operand \"{0}\" (value error)."), FText::FromString(Property.PropertyName)))
706 Объявляет — bool bEqual = ValueProp.GetValue() == Enum.Value;
707 Возвращает MakeValue(bNegate ? !bEqual : bEqual)
```

<a id="sym-1078668"></a>

## CreateEnumOperators

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 710 · function

```
void CreateEnumOperators(TOperatorJumpTable<IEditConditionContext> & OperatorJumpTable)
```

AST · строки 710–745

```
712 Объявляет — using namespace EditConditionParserTokens;
716 Вызывает OperatorJumpTable.MapBinary<FEqual>([](const FEnumToken& A, const FEnumToken& B, const IEditConditionContext* Context) { return A.Type == B.Type && A.Value == B.Value; })
720 Вызывает OperatorJumpTable.MapBinary<FEqual>([](const FPropertyToken& A, const FEnumToken& B, const IEditConditionContext* Context) { return EnumPropertyEquals(B, A, *Context, false); })
724 Вызывает OperatorJumpTable.MapBinary<FEqual>([](const FEnumToken& A, const FPropertyToken& B, const IEditConditionContext* Context) { return EnumPropertyEquals(A, B, *Context, false); })
732 Вызывает OperatorJumpTable.MapBinary<FNotEqual>([](const FEnumToken& A, const FEnumToken& B, const IEditConditionContext* Context) { return A.Type != B.Type || A.Value != B.Value; })
736 Вызывает OperatorJumpTable.MapBinary<FNotEqual>([](const FPropertyToken& A, const FEnumToken& B, const IEditConditionContext* Context) -> FExpressionResult { return EnumPropertyEquals(B, A, *Context, true); })
740 Вызывает OperatorJumpTable.MapBinary<FNotEqual>([](const FEnumToken& A, const FPropertyToken& B, const IEditConditionContext* Context) -> FExpressionResult { return EnumPropertyEquals(A, B, *Context, true); })
```

<a id="sym-1078669"></a>

## CreateEnumOperators::__anon8239f60b3802

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 717 · function

```
CreateEnumOperators::__anon8239f60b3802(const FEnumToken& A, const FEnumToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 717–719

```
716 Захват лямбды — []
718 Возвращает A.Type == B.Type && A.Value == B.Value
```

<a id="sym-1078670"></a>

## CreateEnumOperators::__anon8239f60b3902

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 721 · function

```
CreateEnumOperators::__anon8239f60b3902(const FPropertyToken& A, const FEnumToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 721–723

```
720 Захват лямбды — []
722 Возвращает EnumPropertyEquals(B, A, *Context, false)
```

<a id="sym-1078671"></a>

## CreateEnumOperators::__anon8239f60b3a02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 725 · function

```
CreateEnumOperators::__anon8239f60b3a02(const FEnumToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 725–727

```
724 Захват лямбды — []
726 Возвращает EnumPropertyEquals(A, B, *Context, false)
```

<a id="sym-1078672"></a>

## CreateEnumOperators::__anon8239f60b3b02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 733 · function

```
CreateEnumOperators::__anon8239f60b3b02(const FEnumToken& A, const FEnumToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 733–735

```
732 Захват лямбды — []
734 Возвращает A.Type != B.Type || A.Value != B.Value
```

<a id="sym-1078673"></a>

## CreateEnumOperators::__anon8239f60b3c02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 737 · function

```
FExpressionResult CreateEnumOperators::__anon8239f60b3c02(const FPropertyToken& A, const FEnumToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 737–739

```
736 Захват лямбды — []
738 Возвращает EnumPropertyEquals(B, A, *Context, true)
```

<a id="sym-1078674"></a>

## CreateEnumOperators::__anon8239f60b3d02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 741 · function

```
FExpressionResult CreateEnumOperators::__anon8239f60b3d02(const FEnumToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 741–743

```
740 Захват лямбды — []
742 Возвращает EnumPropertyEquals(A, B, *Context, true)
```

<a id="sym-1078675"></a>

## FEditConditionParser::FEditConditionParser

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 747 · function

```
FEditConditionParser::FEditConditionParser()
```

AST · строки 747–832

```
749 Объявляет — using namespace EditConditionParserTokens;
751 Вызывает TokenDefinitions.IgnoreWhitespace()
752 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FEqual>)
753 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FNotEqual>)
754 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FLessEqual>)
755 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FLess>)
756 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FGreaterEqual>)
757 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FGreater>)
758 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FNot>)
759 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FAnd>)
760 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FOr>)
761 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FAdd>)
762 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FSubtract>)
763 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FMultiply>)
764 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FDivide>)
765 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FBitwiseAnd>)
766 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FSubExpressionStart>)
767 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeSymbol<FSubExpressionEnd>)
768 Вызывает TokenDefinitions.DefineToken(&ExpressionParser::ConsumeNumber)
769 Вызывает TokenDefinitions.DefineToken(&ConsumeNullPtr)
770 Вызывает TokenDefinitions.DefineToken(&ConsumeIndexNone)
771 Вызывает TokenDefinitions.DefineToken(&ConsumeBool)
772 Вызывает TokenDefinitions.DefineToken(&ConsumePropertyName)
774 Вызывает ExpressionGrammar.DefineBinaryOperator<FAnd>(4)
775 Вызывает ExpressionGrammar.DefineBinaryOperator<FOr>(4)
776 Вызывает ExpressionGrammar.DefineBinaryOperator<FEqual>(3)
777 Вызывает ExpressionGrammar.DefineBinaryOperator<FNotEqual>(3)
778 Вызывает ExpressionGrammar.DefineBinaryOperator<FLess>(3)
779 Вызывает ExpressionGrammar.DefineBinaryOperator<FLessEqual>(3)
780 Вызывает ExpressionGrammar.DefineBinaryOperator<FGreater>(3)
781 Вызывает ExpressionGrammar.DefineBinaryOperator<FGreaterEqual>(3)
782 Вызывает ExpressionGrammar.DefineBinaryOperator<FBitwiseAnd>(2)
783 Вызывает ExpressionGrammar.DefineBinaryOperator<FAdd>(2)
784 Вызывает ExpressionGrammar.DefineBinaryOperator<FSubtract>(2)
785 Вызывает ExpressionGrammar.DefineBinaryOperator<FMultiply>(1)
786 Вызывает ExpressionGrammar.DefineBinaryOperator<FDivide>(1)
787 Вызывает ExpressionGrammar.DefinePreUnaryOperator<FNot>()
788 Вызывает ExpressionGrammar.DefineGrouping<FSubExpressionStart, FSubExpressionEnd>()
791 Вызывает OperatorJumpTable.MapBinary<FEqual>([](const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context) -> FExpressionResult { return ApplyPropertiesEqual(A, B, *Context, false); })
796 Вызывает OperatorJumpTable.MapBinary<FNotEqual>([](const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context) -> FExpressionResult { return ApplyPropertiesEqual(A, B, *Context, true); })
802 Вызывает OperatorJumpTable.MapBinary<FEqual>([](const FPropertyToken& A, const FNullPtrToken& B, const IEditConditionContext* Context) -> FExpressionResult { return ApplyPropertyIsNull(A, *Context, false); })
807 Вызывает OperatorJumpTable.MapBinary<FNotEqual>([](const FPropertyToken& A, const FNullPtrToken& B, const IEditConditionContext* Context) -> FExpressionResult { return ApplyPropertyIsNull(A, *Context, true); })
813 Вызывает OperatorJumpTable.MapBinary<FEqual>([](const FPropertyToken& A, const FIndexNoneToken& B, const IEditConditionContext* Context) -> FExpressionResult { return ApplyPropertyIsIndexNone(A, *Context, false); })
818 Вызывает OperatorJumpTable.MapBinary<FNotEqual>([](const FPropertyToken& A, const FIndexNoneToken& B, const IEditConditionContext* Context) -> FExpressionResult { return ApplyPropertyIsIndexNone(A, *Context, true); })
824 Вызывает OperatorJumpTable.MapBinary<FBitwiseAnd>([](const FPropertyToken& A, const FEnumToken& B, const IEditConditionContext* Context) -> FExpressionResult { return ApplyBitwiseAnd(A, B, *Context); })
829 Вызывает CreateBooleanOperators(OperatorJumpTable)
830 Вызывает CreateNumberOperators<double>(OperatorJumpTable)
831 Вызывает CreateEnumOperators(OperatorJumpTable)
```

<a id="sym-1078676"></a>

## FEditConditionParser::FEditConditionParser::__anon8239f60b3e02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 792 · function

```
FExpressionResult FEditConditionParser::FEditConditionParser::__anon8239f60b3e02(const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 792–794

```
791 Захват лямбды — []
793 Возвращает ApplyPropertiesEqual(A, B, *Context, false)
```

<a id="sym-1078677"></a>

## FEditConditionParser::FEditConditionParser::__anon8239f60b3f02

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 797 · function

```
FExpressionResult FEditConditionParser::FEditConditionParser::__anon8239f60b3f02(const FPropertyToken& A, const FPropertyToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 797–799

```
796 Захват лямбды — []
798 Возвращает ApplyPropertiesEqual(A, B, *Context, true)
```

<a id="sym-1078678"></a>

## FEditConditionParser::FEditConditionParser::__anon8239f60b4002

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 803 · function

```
FExpressionResult FEditConditionParser::FEditConditionParser::__anon8239f60b4002(const FPropertyToken& A, const FNullPtrToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 803–805

```
802 Захват лямбды — []
804 Возвращает ApplyPropertyIsNull(A, *Context, false)
```

<a id="sym-1078679"></a>

## FEditConditionParser::FEditConditionParser::__anon8239f60b4102

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 808 · function

```
FExpressionResult FEditConditionParser::FEditConditionParser::__anon8239f60b4102(const FPropertyToken& A, const FNullPtrToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 808–810

```
807 Захват лямбды — []
809 Возвращает ApplyPropertyIsNull(A, *Context, true)
```

<a id="sym-1078680"></a>

## FEditConditionParser::FEditConditionParser::__anon8239f60b4202

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 814 · function

```
FExpressionResult FEditConditionParser::FEditConditionParser::__anon8239f60b4202(const FPropertyToken& A, const FIndexNoneToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 814–816

```
813 Захват лямбды — []
815 Возвращает ApplyPropertyIsIndexNone(A, *Context, false)
```

<a id="sym-1078681"></a>

## FEditConditionParser::FEditConditionParser::__anon8239f60b4302

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 819 · function

```
FExpressionResult FEditConditionParser::FEditConditionParser::__anon8239f60b4302(const FPropertyToken& A, const FIndexNoneToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 819–821

```
818 Захват лямбды — []
820 Возвращает ApplyPropertyIsIndexNone(A, *Context, true)
```

<a id="sym-1078682"></a>

## FEditConditionParser::FEditConditionParser::__anon8239f60b4402

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 825 · function

```
FExpressionResult FEditConditionParser::FEditConditionParser::__anon8239f60b4402(const FPropertyToken& A, const FEnumToken& B, const IEditConditionContext* Context)
```

Лямбда AST · строки 825–827

```
824 Захват лямбды — []
826 Возвращает ApplyBitwiseAnd(A, B, *Context)
```

<a id="sym-1078683"></a>

## FEditConditionParser::Evaluate

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 834 · function

```
TValueOrError<bool,FText> FEditConditionParser::Evaluate(const FEditConditionExpression & Expression,const IEditConditionContext & Context) const
```

AST · строки 834–872

```
836 Объявляет — using namespace EditConditionParserTokens;
839 Объявляет — const bool bIsSafeToCall = !FUObjectThreadContext::Get().IsRoutingPostLoad;
841 Если (!ensure(bIsSafeToCall))
843   Возвращает MakeError(LOCTEXT("Evaluate.InternalError", "Internal Error: Invalid call timing."))
846 Объявляет — FExpressionResult Result = ExpressionParser::Evaluate(Expression.Tokens, OperatorJumpTable, &Context);
847 Если (Result.HasValue())
849   Объявляет — const bool* BoolResult = Result.GetValue().Cast<bool>();
850   Если (BoolResult != nullptr)
852     Возвращает MakeValue(*BoolResult)
855   Объявляет — const FPropertyToken* PropertyResult = Result.GetValue().Cast<FPropertyToken>();
856   Если (PropertyResult != nullptr)
858     Объявляет — TOptional<bool> PropertyValue = Context.GetBoolValue(PropertyResult->PropertyName, Context.GetFunction(PropertyResult->PropertyName));
859     Если (PropertyValue.IsSet())
861       Возвращает MakeValue(PropertyValue.GetValue())
865 Иначе
867   Вызывает LogEditConditionError(Result, &Context)
870 Объявляет — const FText ErrorText = Result.HasError() ? Result.StealError().Text : FText::GetEmpty();
871 Возвращает MakeError(ErrorText)
```

<a id="sym-1078684"></a>

## FEditConditionParser::Parse

Source/Editor/PropertyEditor/Private/EditConditionParser.cpp, строка 874 · function

```
TSharedPtr<FEditConditionExpression> FEditConditionParser::Parse(const FString & ExpressionString) const
```

AST · строки 874–897

```
876 Объявляет — using namespace ExpressionParser;
878 Объявляет — LexResultType LexResult = ExpressionParser::Lex(*ExpressionString, TokenDefinitions);
879 Если (LexResult.IsValid())
881   Объявляет — CompileResultType CompileResult = ExpressionParser::Compile(LexResult.StealValue(), ExpressionGrammar);
882   Если (CompileResult.IsValid())
884     Возвращает MakeShared<FEditConditionExpression>(CompileResult.StealValue())
886   Иначе
888     Вызывает LogEditConditionError(CompileResult)
891 Иначе
893   Вызывает LogEditConditionError(LexResult)
896 Возвращает TSharedPtr<FEditConditionExpression>()
```

<a id="sym-1078685"></a>

## EditConditionParserTokens::FPropertyToken::FPropertyToken

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 19 · function

```
EditConditionParserTokens::FPropertyToken::FPropertyToken(FString && InProperty)
```

AST · строки 19–20

```
19 Инициализирует — : PropertyName(InProperty)
20 Пустое тело функции.
```

<a id="sym-1078686"></a>

## EditConditionParserTokens::FPropertyToken::FPropertyToken

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 22 · function

```
EditConditionParserTokens::FPropertyToken::FPropertyToken(const FPropertyToken & Other)
```

AST · строки 22–23

```
22 Инициализирует — : PropertyName(Other.PropertyName)
23 Пустое тело функции.
```

<a id="sym-1078687"></a>

## EditConditionParserTokens::FPropertyToken::operator =

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 25 · function

```
FPropertyToken & EditConditionParserTokens::FPropertyToken::operator =(const FPropertyToken & Other)
```

Границы Ctags · строки 25–29

```
27 Записывает в PropertyName значение Other.PropertyName
28 Возвращает *this
```

<a id="sym-1078688"></a>

## EditConditionParserTokens::FEnumToken::FEnumToken

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 36 · function

```
EditConditionParserTokens::FEnumToken::FEnumToken(FString && InType,FString && InValue)
```

AST · строки 36–37

```
36 Инициализирует — : Type(InType), Value(InValue)
37 Пустое тело функции.
```

<a id="sym-1078689"></a>

## EditConditionParserTokens::FEnumToken::FEnumToken

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 39 · function

```
EditConditionParserTokens::FEnumToken::FEnumToken(const FEnumToken & Other)
```

AST · строки 39–40

```
39 Инициализирует — : Type(Other.Type), Value(Other.Value)
40 Пустое тело функции.
```

<a id="sym-1078690"></a>

## EditConditionParserTokens::FEnumToken::operator =

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 42 · function

```
FEnumToken & EditConditionParserTokens::FEnumToken::operator =(const FEnumToken & Other)
```

Границы Ctags · строки 42–47

```
44 Записывает в Type значение Other.Type
45 Записывает в Value значение Other.Value
46 Возвращает *this
```

<a id="sym-1078691"></a>

## EditConditionParserTokens::FNullPtrToken::FNullPtrToken

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 55 · prototype

```
EditConditionParserTokens::FNullPtrToken::FNullPtrToken()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1078692"></a>

## EditConditionParserTokens::FNullPtrToken::FNullPtrToken

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 56 · prototype

```
EditConditionParserTokens::FNullPtrToken::FNullPtrToken(const FNullPtrToken &)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1078693"></a>

## EditConditionParserTokens::FNullPtrToken::operator =

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 57 · prototype

```
FNullPtrToken & EditConditionParserTokens::FNullPtrToken::operator =(const FNullPtrToken &)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1078694"></a>

## EditConditionParserTokens::FIndexNoneToken::FIndexNoneToken

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 62 · prototype

```
EditConditionParserTokens::FIndexNoneToken::FIndexNoneToken()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1078695"></a>

## EditConditionParserTokens::FIndexNoneToken::FIndexNoneToken

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 63 · prototype

```
EditConditionParserTokens::FIndexNoneToken::FIndexNoneToken(const FIndexNoneToken &)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1078696"></a>

## EditConditionParserTokens::FIndexNoneToken::operator =

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 64 · prototype

```
FIndexNoneToken & EditConditionParserTokens::FIndexNoneToken::operator =(const FIndexNoneToken &)
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1078697"></a>

## FEditConditionExpression::FEditConditionExpression

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 101 · function

```
FEditConditionExpression::FEditConditionExpression(TArray<FCompiledToken> && InTokens)
```

AST · строки 101–103

```
101 Инициализирует — : Tokens(MoveTemp(InTokens))
103 Пустое тело функции.
```

<a id="sym-1078698"></a>

## FEditConditionParser::FEditConditionParser

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 111 · prototype

```
FEditConditionParser::FEditConditionParser()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078675)

<a id="sym-1078699"></a>

## FEditConditionParser::FEditConditionParser

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 113 · prototype

```
FEditConditionParser::FEditConditionParser(const FEditConditionParser &)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1078700"></a>

## FEditConditionParser::FEditConditionParser

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 114 · prototype

```
FEditConditionParser::FEditConditionParser(FEditConditionParser &&)
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1078701"></a>

## FEditConditionParser::operator =

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 115 · prototype

```
FEditConditionParser & FEditConditionParser::operator =(const FEditConditionParser &)
```

Явное объявление · строки 115–115

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1078702"></a>

## FEditConditionParser::operator =

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 116 · prototype

```
FEditConditionParser & FEditConditionParser::operator =(FEditConditionParser &&)
```

Явное объявление · строки 116–116

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1078703"></a>

## FEditConditionParser::Parse

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 122 · prototype

```
TSharedPtr<FEditConditionExpression> FEditConditionParser::Parse(const FString & ExpressionString) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078684)

Комментарий исходника

```
Parse the given string into an expression.
@returns The parsed expression if valid, invalid TSharedPtr if the string is not a valid expression string.
```

<a id="sym-1078704"></a>

## FEditConditionParser::Evaluate

Source/Editor/PropertyEditor/Private/EditConditionParser.h, строка 128 · prototype

```
TValueOrError<bool,FText> FEditConditionParser::Evaluate(const FEditConditionExpression & Expression,const IEditConditionContext & Context) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078683)

Комментарий исходника

```
Evaluate the given expression within the given context.
@returns The result of the evaluated expression if valid, invalid TOptional if the evaluation failed or produced a non-bool result.
```

<a id="sym-1078705"></a>

## UEditConditionTestObject::UEditConditionTestObject

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 11 · function

```
UEditConditionTestObject::UEditConditionTestObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1078706"></a>

## UEditConditionTestObject::VoidFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 16 · function

```
void UEditConditionTestObject::VoidFunction() const
```

AST · строки 16–19

```
18 Вызывает ensureAlwaysMsgf(false, TEXT("Error. Should not be executing a void function in edit conditions."))
```

<a id="sym-1078707"></a>

## UEditConditionTestObject::GetBoolFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 21 · function

```
bool UEditConditionTestObject::GetBoolFunction() const
```

AST · строки 21–24

```
23 Возвращает BoolProperty
```

<a id="sym-1078708"></a>

## UEditConditionTestObject::GetEnumFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 26 · function

```
EditConditionTestEnum UEditConditionTestObject::GetEnumFunction() const
```

AST · строки 26–29

```
28 Возвращает EnumProperty
```

<a id="sym-1078709"></a>

## UEditConditionTestObject::GetByteEnumFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 31 · function

```
TEnumAsByte<EditConditionByteEnum> UEditConditionTestObject::GetByteEnumFunction() const
```

AST · строки 31–34

```
33 Возвращает ByteEnumProperty
```

<a id="sym-1078710"></a>

## UEditConditionTestObject::GetDoubleFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 36 · function

```
double UEditConditionTestObject::GetDoubleFunction() const
```

AST · строки 36–39

```
38 Возвращает DoubleProperty
```

<a id="sym-1078711"></a>

## UEditConditionTestObject::GetIntegerFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 41 · function

```
int32 UEditConditionTestObject::GetIntegerFunction() const
```

AST · строки 41–44

```
43 Возвращает IntegerProperty
```

<a id="sym-1078712"></a>

## UEditConditionTestObject::GetUintBitfieldFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 46 · function

```
uint8 UEditConditionTestObject::GetUintBitfieldFunction() const
```

AST · строки 46–49

```
48 Возвращает UintBitfieldProperty
```

<a id="sym-1078713"></a>

## UEditConditionTestObject::GetUObjectPtrFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 51 · function

```
UObject * UEditConditionTestObject::GetUObjectPtrFunction() const
```

AST · строки 51–54

```
53 Возвращает UObjectPtr
```

<a id="sym-1078714"></a>

## UEditConditionTestObject::GetSoftClassPtrFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 56 · function

```
TSoftClassPtr<UObject> UEditConditionTestObject::GetSoftClassPtrFunction() const
```

AST · строки 56–59

```
58 Возвращает SoftClassPtr
```

<a id="sym-1078715"></a>

## UEditConditionTestObject::GetWeakObjectPtrFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 61 · function

```
TWeakObjectPtr<UObject> UEditConditionTestObject::GetWeakObjectPtrFunction() const
```

AST · строки 61–64

```
63 Возвращает WeakObjectPtr
```

<a id="sym-1078716"></a>

## UEditConditionTestObject::StaticVoidFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 66 · function

```
void UEditConditionTestObject::StaticVoidFunction()
```

AST · строки 66–69

```
68 Вызывает ensureAlwaysMsgf(false, TEXT("Error. Should not be executing a void function in edit conditions."))
```

<a id="sym-1078717"></a>

## UEditConditionTestObject::StaticGetBoolFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 71 · function

```
bool UEditConditionTestObject::StaticGetBoolFunction()
```

AST · строки 71–74

```
73 Возвращает UEditConditionTestObject::StaticClass()->GetDefaultObject<UEditConditionTestObject>()->BoolProperty
```

<a id="sym-1078718"></a>

## UEditConditionTestObject::StaticGetEnumFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 76 · function

```
EditConditionTestEnum UEditConditionTestObject::StaticGetEnumFunction()
```

AST · строки 76–79

```
78 Возвращает UEditConditionTestObject::StaticClass()->GetDefaultObject<UEditConditionTestObject>()->EnumProperty
```

<a id="sym-1078719"></a>

## UEditConditionTestObject::StaticGetByteEnumFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 81 · function

```
TEnumAsByte<EditConditionByteEnum> UEditConditionTestObject::StaticGetByteEnumFunction()
```

AST · строки 81–84

```
83 Возвращает UEditConditionTestObject::StaticClass()->GetDefaultObject<UEditConditionTestObject>()->ByteEnumProperty
```

<a id="sym-1078720"></a>

## UEditConditionTestObject::StaticGetDoubleFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 86 · function

```
double UEditConditionTestObject::StaticGetDoubleFunction()
```

AST · строки 86–89

```
88 Возвращает UEditConditionTestObject::StaticClass()->GetDefaultObject<UEditConditionTestObject>()->DoubleProperty
```

<a id="sym-1078721"></a>

## UEditConditionTestObject::StaticGetIntegerFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 91 · function

```
int32 UEditConditionTestObject::StaticGetIntegerFunction()
```

AST · строки 91–94

```
93 Возвращает UEditConditionTestObject::StaticClass()->GetDefaultObject<UEditConditionTestObject>()->IntegerProperty
```

<a id="sym-1078722"></a>

## UEditConditionTestObject::StaticGetUintBitfieldFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 96 · function

```
uint8 UEditConditionTestObject::StaticGetUintBitfieldFunction()
```

AST · строки 96–99

```
98 Возвращает UEditConditionTestObject::StaticClass()->GetDefaultObject<UEditConditionTestObject>()->UintBitfieldProperty
```

<a id="sym-1078723"></a>

## UEditConditionTestObject::StaticGetUObjectPtrFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 101 · function

```
UObject * UEditConditionTestObject::StaticGetUObjectPtrFunction()
```

AST · строки 101–104

```
103 Возвращает UEditConditionTestObject::StaticClass()->GetDefaultObject<UEditConditionTestObject>()->UObjectPtr
```

<a id="sym-1078724"></a>

## UEditConditionTestObject::StaticGetSoftClassPtrFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 106 · function

```
TSoftClassPtr<UObject> UEditConditionTestObject::StaticGetSoftClassPtrFunction()
```

AST · строки 106–109

```
108 Возвращает UEditConditionTestObject::StaticClass()->GetDefaultObject<UEditConditionTestObject>()->SoftClassPtr
```

<a id="sym-1078725"></a>

## UEditConditionTestObject::StaticGetWeakObjectPtrFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 111 · function

```
TWeakObjectPtr<UObject> UEditConditionTestObject::StaticGetWeakObjectPtrFunction()
```

AST · строки 111–114

```
113 Возвращает UEditConditionTestObject::StaticClass()->GetDefaultObject<UEditConditionTestObject>()->WeakObjectPtr
```

<a id="sym-1078726"></a>

## FTestEditConditionContext::FTestEditConditionContext

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 127 · function

```
FTestEditConditionContext::FTestEditConditionContext()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1078727"></a>

## FTestEditConditionContext::~FTestEditConditionContext

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 128 · function

```
FTestEditConditionContext::~FTestEditConditionContext()
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1078728"></a>

## FTestEditConditionContext::GetContextName

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 130 · function

```
FName FTestEditConditionContext::GetContextName() const
```

AST · строки 130–133

```
132 Возвращает "TestEditConditionContext"
```

<a id="sym-1078729"></a>

## FTestEditConditionContext::GetBoolValue

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 135 · function

```
TOptional<bool> FTestEditConditionContext::GetBoolValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

AST · строки 135–142

```
137 Если (const bool* Value = BoolValues.Find(PropertyName))
139   Возвращает *Value
141 Возвращает TOptional<bool>()
```

<a id="sym-1078730"></a>

## FTestEditConditionContext::GetIntegerValue

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 144 · function

```
TOptional<int64> FTestEditConditionContext::GetIntegerValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

AST · строки 144–151

```
146 Если (const int64* Value = IntegerValues.Find(PropertyName))
148   Возвращает *Value
150 Возвращает TOptional<int64>()
```

<a id="sym-1078731"></a>

## FTestEditConditionContext::GetNumericValue

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 153 · function

```
TOptional<double> FTestEditConditionContext::GetNumericValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

AST · строки 153–160

```
155 Если (const double* Value = DoubleValues.Find(PropertyName))
157   Возвращает *Value
159 Возвращает TOptional<double>()
```

<a id="sym-1078732"></a>

## FTestEditConditionContext::GetEnumValue

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 162 · function

```
TOptional<FString> FTestEditConditionContext::GetEnumValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

AST · строки 162–169

```
164 Если (const FString* Value = EnumValues.Find(PropertyName))
166   Возвращает *Value
168 Возвращает TOptional<FString>()
```

<a id="sym-1078733"></a>

## FTestEditConditionContext::GetIntegerValueOfEnum

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 171 · function

```
TOptional<int64> FTestEditConditionContext::GetIntegerValueOfEnum(const FString & TypeName,const FString & ValueName) const
```

AST · строки 171–180

```
173 Вызывает check(TypeName == EnumTypeName)
175 Если (const int64* Value = EnumTypeValues.Find(ValueName))
177   Возвращает *Value
179 Возвращает TOptional<int64>()
```

<a id="sym-1078734"></a>

## FTestEditConditionContext::GetFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 182 · function

```
const TWeakObjectPtr<UFunction> FTestEditConditionContext::GetFunction(const FString & FieldName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 182–185

```
184 Возвращает nullptr
```

<a id="sym-1078735"></a>

## FTestEditConditionContext::GetPointerValue

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 187 · function

```
TOptional<UObject * > FTestEditConditionContext::GetPointerValue(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

AST · строки 187–190

```
189 Возвращает TOptional<UObject*>()
```

<a id="sym-1078736"></a>

## FTestEditConditionContext::GetTypeName

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 192 · function

```
TOptional<FString> FTestEditConditionContext::GetTypeName(const FString & PropertyName,TWeakObjectPtr<UFunction> CachedFunction=nullptr) const
```

AST · строки 192–210

```
194 Объявляет — TOptional<FString> Result;
196 Если (BoolValues.Find(PropertyName) != nullptr)
198   Записывает в Result значение TEXT("bool")
200 Иначе
200   Если (DoubleValues.Find(PropertyName) != nullptr)
202     Записывает в Result значение TEXT("double")
204   Иначе
204     Если (EnumValues.Find(PropertyName) != nullptr)
206       Записывает в Result значение EnumTypeName
209 Возвращает Result
```

<a id="sym-1078737"></a>

## FTestEditConditionContext::SetupBool

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 212 · function

```
void FTestEditConditionContext::SetupBool(const FString & PropertyName,bool Value)
```

Передаёт управление BoolValues.Add с аргументами PropertyName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает BoolValues.Add(PropertyName, Value)
```

<a id="sym-1078738"></a>

## FTestEditConditionContext::SetupInteger

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 217 · function

```
void FTestEditConditionContext::SetupInteger(const FString & PropertyName,int64 Value)
```

Передаёт управление IntegerValues.Add с аргументами PropertyName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает IntegerValues.Add(PropertyName, Value)
```

<a id="sym-1078739"></a>

## FTestEditConditionContext::SetupDouble

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 222 · function

```
void FTestEditConditionContext::SetupDouble(const FString & PropertyName,double Value)
```

Передаёт управление DoubleValues.Add с аргументами PropertyName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает DoubleValues.Add(PropertyName, Value)
```

<a id="sym-1078740"></a>

## FTestEditConditionContext::SetupEnum

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 227 · function

```
void FTestEditConditionContext::SetupEnum(const FString & PropertyName,const FString & Value)
```

Передаёт управление EnumValues.Add с аргументами PropertyName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает EnumValues.Add(PropertyName, Value)
```

<a id="sym-1078741"></a>

## FTestEditConditionContext::SetupEnumType

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 232 · function

```
void FTestEditConditionContext::SetupEnumType(const FString & EnumType)
```

Выполняет присваивание EnumTypeName из EnumType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–235

```
234 Записывает в EnumTypeName значение EnumType
```

<a id="sym-1078742"></a>

## FTestEditConditionContext::SetupEnumTypeValue

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 237 · function

```
void FTestEditConditionContext::SetupEnumTypeValue(const FString & Name,int64 Value)
```

Передаёт управление EnumTypeValues.Add с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает EnumTypeValues.Add(Name, Value)
```

<a id="sym-1078743"></a>

## CanParse

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 243 · function

```
bool CanParse(const FEditConditionParser & Parser,const FString & Expression,int32 ExpectedTokens,int32 ExpectedProperties)
```

AST · строки 243–271

```
245 Объявляет — TSharedPtr<FEditConditionExpression> Parsed = Parser.Parse(Expression);
247 Если (!Parsed.IsValid())
249   Вызывает ensureMsgf(false, TEXT("Failed to parse expression: %s"), *Expression)
250   Возвращает false
253 Объявляет — int PropertyCount = 0;
255 Перебор — for (const auto& Token : Parsed->Tokens)
257   Объявляет — const EditConditionParserTokens::FPropertyToken* PropertyToken = Token.Node.Cast<EditConditionParserTokens::FPropertyToken>();
258   Если (PropertyToken != nullptr)
260     Операция — ++PropertyCount
264 Если (Parsed->Tokens.Num() != ExpectedTokens || PropertyCount != ExpectedProperties)
266   Вызывает ensureMsgf(false, TEXT("Parsing produced an invalid number of tokens or properties. Expression: %s"), *Expression)
267   Возвращает false
270 Возвращает true
```

<a id="sym-1078744"></a>

## FEditConditionParser_Parse::RunTest

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 274 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditConditionParser_Parse,"EditConditionParser.Parse",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditConditionParser_Parse::RunTest(const FString & Parameters)
```

AST · строки 274–327

```
276 Объявляет — FEditConditionParser Parser;
277 Объявляет — bool bResult = true;
279 Обновляет bResult операцией &= с CanParse(Parser, TEXT("false"), 1, 0)
280 Обновляет bResult операцией &= с CanParse(Parser, TEXT("TRUE"), 1, 0)
281 Обновляет bResult операцией &= с CanParse(Parser, TEXT("fAlsE"), 1, 0)
282 Обновляет bResult операцией &= с CanParse(Parser, TEXT("true == false"), 3, 0)
283 Обновляет bResult операцией &= с CanParse(Parser, TEXT("BoolProperty"), 1, 1)
284 Обновляет bResult операцией &= с CanParse(Parser, TEXT("!BoolProperty"), 2, 1)
285 Обновляет bResult операцией &= с CanParse(Parser, TEXT("BoolProperty == true"), 3, 1)
286 Обновляет bResult операцией &= с CanParse(Parser, TEXT("BoolProperty == false"), 3, 1)
287 Обновляет bResult операцией &= с CanParse(Parser, TEXT("GetBoolFunction"), 1, 1)
288 Обновляет bResult операцией &= с CanParse(Parser, TEXT("!GetBoolFunction"), 2, 1)
289 Обновляет bResult операцией &= с CanParse(Parser, TEXT("GetBoolFunction == true"), 3, 1)
290 Обновляет bResult операцией &= с CanParse(Parser, TEXT("GetBoolFunction == false"), 3, 1)
291 Обновляет bResult операцией &= с CanParse(Parser, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction"), 1, 1)
292 Обновляет bResult операцией &= с CanParse(Parser, TEXT("!PropertyEditor.EditConditionTestObject.StaticGetBoolFunction"), 2, 1)
293 Обновляет bResult операцией &= с CanParse(Parser, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction == true"), 3, 1)
294 Обновляет bResult операцией &= с CanParse(Parser, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction == false"), 3, 1)
295 Обновляет bResult операцией &= с CanParse(Parser, TEXT("IntProperty == 0"), 3, 1)
296 Обновляет bResult операцией &= с CanParse(Parser, TEXT("IntProperty != 0"), 3, 1)
297 Обновляет bResult операцией &= с CanParse(Parser, TEXT("IntProperty > 0"), 3, 1)
298 Обновляет bResult операцией &= с CanParse(Parser, TEXT("IntProperty < 0"), 3, 1)
299 Обновляет bResult операцией &= с CanParse(Parser, TEXT("IntProperty <= 0"), 3, 1)
300 Обновляет bResult операцией &= с CanParse(Parser, TEXT("IntProperty >= 0"), 3, 1)
301 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Foo > Bar"), 3, 2)
302 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Foo && Bar"), 3, 2)
303 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Foo || Bar"), 3, 2)
304 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Foo == Bar + 5"), 5, 2)
305 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Foo == Bar - 5"), 5, 2)
306 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Foo == Bar * 5"), 5, 2)
307 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Foo == Bar / 5"), 5, 2)
308 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum == EType::Value"), 3, 1)
309 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum != EType::Value"), 3, 1)
310 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum != EType::Value && BoolProperty"), 5, 2)
311 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum == EType::Value || BoolProperty == false"), 7, 2)
312 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum != EType::Value || BoolProperty == bFoo"), 7, 3)
313 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum != EType::Value && GetBoolFunction"), 5, 2)
314 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum == EType::Value || GetBoolFunction == false"), 7, 2)
315 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum != EType::Value || GetBoolFunction == bFoo"), 7, 3)
316 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum != EType::Value && PropertyEditor.EditConditionTestObject.StaticGetBoolFunction"), 5, 2)
317 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum == EType::Value || PropertyEditor.EditConditionTestObject.StaticGetBoolFunction == false"), 7, 2)
318 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum != EType::Value || PropertyEditor.EditConditionTestObject.StaticGetBoolFunction == bFoo"), 7, 3)
319 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum == EType::Value && Foo != 5"), 7, 2)
320 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Enum != EType::Value && Foo == Bar"), 7, 3)
321 Обновляет bResult операцией &= с CanParse(Parser, TEXT("PointerProperty == nullptr"), 3, 1)
322 Обновляет bResult операцией &= с CanParse(Parser, TEXT("PointerProperty != nullptr"), 3, 1)
323 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Flags & EType::Value"), 3, 1)
324 Обновляет bResult операцией &= с CanParse(Parser, TEXT("Flags & EType::Value == false"), 5, 1)
326 Возвращает bResult
```

<a id="sym-1078745"></a>

## CanEvaluate

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 329 · function

```
bool CanEvaluate(const FEditConditionParser & Parser,const IEditConditionContext & Context,const FString & Expression,bool Expected)
```

AST · строки 329–353

```
331 Объявляет — TSharedPtr<FEditConditionExpression> Parsed = Parser.Parse(Expression);
332 Если (!Parsed.IsValid())
334   Вызывает ensureMsgf(false, TEXT("Failed to parse expression: %s"), *Expression)
335   Возвращает false
338 Объявляет — TValueOrError<bool, FText> Result = Parser.Evaluate(*Parsed.Get(), Context);
339 Если (!Result.IsValid())
341   Вызывает ensureMsgf(false, TEXT("Expression failed to evaluate: %s, Error: %s"), *Expression, *Result.GetError().ToString())
342   Возвращает false
345 Если (Result.GetValue() != Expected)
347   Объявляет — auto BoolToString = [](bool Value) { return Value ? TEXT("true") : TEXT("false"); };
348   Вызывает ensureMsgf(false, TEXT("Expression evaluated to unexpected value: %s, Expected: %s, Actual: %s"), *Expression, BoolToString(Expected), BoolToString(Result.GetValue()))
349   Возвращает false
352 Возвращает true
```

<a id="sym-1078746"></a>

## CanEvaluate::__anond8082cfe0102

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 347 · function

```
CanEvaluate::__anond8082cfe0102(bool Value)
```

Лямбда AST · строки 347–347

```
347 Захват лямбды — []
347 Возвращает Value ? TEXT("true") : TEXT("false")
```

<a id="sym-1078747"></a>

## CanNotEvaluate

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 356 · function

```
bool CanNotEvaluate(const FEditConditionParser & Parser,const IEditConditionContext & Context,const FString & Expression)
```

AST · строки 356–373

```
358 Объявляет — TSharedPtr<FEditConditionExpression> Parsed = Parser.Parse(Expression);
359 Если (!Parsed.IsValid())
361   Вызывает ensureMsgf(false, TEXT("Failed to parse expression: %s"), *Expression)
362   Возвращает false
365 Объявляет — TValueOrError<bool, FText> Result = Parser.Evaluate(*Parsed.Get(), Context);
366 Если (Result.IsValid())
368   Вызывает ensureMsgf(false, TEXT("Error. Expected expression to fail evaluation: %s"), *Expression)
369   Возвращает false
372 Возвращает true
```

<a id="sym-1078748"></a>

## RunVoidTests

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 375 · function

```
bool RunVoidTests(const IEditConditionContext & Context)
```

AST · строки 375–405

```
377 Объявляет — FEditConditionParser Parser;
378 Объявляет — bool bResult = true;
380 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("VoidFunction"))
381 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("!VoidFunction"))
383 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("VoidFunction == true"))
384 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("VoidFunction == false"))
386 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("VoidFunction == VoidFunction"))
387 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("VoidFunction != VoidFunction"))
389 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("VoidFunction != true"))
390 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("VoidFunction != false"))
392 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticVoidFunction"))
393 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("!PropertyEditor.EditConditionTestObject.StaticVoidFunction"))
395 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticVoidFunction == true"))
396 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticVoidFunction == false"))
398 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticVoidFunction == PropertyEditor.EditConditionTestObject.StaticVoidFunction"))
399 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticVoidFunction != PropertyEditor.EditConditionTestObject.StaticVoidFunction"))
401 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticVoidFunction != true"))
402 Обновляет bResult операцией &= с CanNotEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticVoidFunction != false"))
404 Возвращает bResult
```

<a id="sym-1078749"></a>

## RunBoolTests

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 407 · function

```
bool RunBoolTests(const IEditConditionContext & Context)
```

AST · строки 407–495

```
409 Объявляет — FEditConditionParser Parser;
410 Объявляет — bool bResult = true;
412 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("true"), true)
413 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("TRUE"), true)
414 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("false"), false)
415 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("False"), false)
416 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("fAlSe"), false)
417 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("!true"), false)
418 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("!false"), true)
420 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("BoolProperty"), true)
421 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("!BoolProperty"), false)
423 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("BoolProperty == true"), true)
424 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("BoolProperty == false"), false)
426 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("BoolProperty == BoolProperty"), true)
427 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("BoolProperty != BoolProperty"), false)
429 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("BoolProperty != true"), false)
430 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("BoolProperty != false"), true)
432 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("GetBoolFunction"), true)
433 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("!GetBoolFunction"), false)
435 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("GetBoolFunction == true"), true)
436 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("GetBoolFunction == false"), false)
438 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("GetBoolFunction == GetBoolFunction"), true)
439 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("GetBoolFunction != GetBoolFunction"), false)
441 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("GetBoolFunction != true"), false)
442 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("GetBoolFunction != false"), true)
444 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction"), false)
445 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("!PropertyEditor.EditConditionTestObject.StaticGetBoolFunction"), true)
447 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction == true"), false)
448 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction == false"), true)
450 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction == PropertyEditor.EditConditionTestObject.StaticGetBoolFunction"), true)
451 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction != PropertyEditor.EditConditionTestObject.StaticGetBoolFunction"), false)
453 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction != true"), true)
454 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction != false"), false)
456 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("true && true"), true)
457 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("true && false"), false)
458 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("false && true"), false)
459 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("false && false"), false)
460 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("true && true && true"), true)
461 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("true && true && false"), false)
463 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("BoolProperty && BoolProperty"), true)
464 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("BoolProperty && false"), false)
465 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("false && BoolProperty"), false)
467 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("GetBoolFunction && GetBoolFunction"), true)
468 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("GetBoolFunction && false"), false)
469 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("false && GetBoolFunction"), false)
471 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction && PropertyEditor.EditConditionTestObject.StaticGetBoolFunction"), false)
472 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction && false"), false)
473 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("false && PropertyEditor.EditConditionTestObject.StaticGetBoolFunction"), false)
475 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("true || true"), true)
476 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("true || false"), true)
477 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("false || true"), true)
478 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("false || false"), false)
479 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("true || true || true"), true)
480 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("true || true || false"), true)
482 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("BoolProperty || BoolProperty"), true)
483 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("BoolProperty || false"), true)
484 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("false || BoolProperty"), true)
486 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("GetBoolFunction || GetBoolFunction"), true)
487 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("GetBoolFunction || false"), true)
488 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("false || GetBoolFunction"), true)
490 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction || PropertyEditor.EditConditionTestObject.StaticGetBoolFunction"), false)
491 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction || false"), false)
492 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("false || PropertyEditor.EditConditionTestObject.StaticGetBoolFunction"), false)
494 Возвращает bResult
```

<a id="sym-1078750"></a>

## FEditConditionParser_EvaluateVoidFails::RunTest

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 498 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditConditionParser_EvaluateVoidFails,"EditConditionParser.EvaluateVoidFails",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditConditionParser_EvaluateVoidFails::RunTest(const FString & Parameters)
```

AST · строки 498–512

```
501 Объявляет — static bool bExpectErrors = true;
503 Если (bExpectErrors)
505   Вызывает AddExpectedError(TEXT("EditCondition attempted to use an invalid operand"), EAutomationExpectedErrorFlags::Contains, 2)
506   Записывает в bExpectErrors значение false
509 Объявляет — FTestEditConditionContext TestContext;
511 Возвращает RunVoidTests(TestContext)
```

<a id="sym-1078751"></a>

## FEditConditionParser_EvaluateBool::RunTest

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 515 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditConditionParser_EvaluateBool,"EditConditionParser.EvaluateBool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditConditionParser_EvaluateBool::RunTest(const FString & Parameters)
```

AST · строки 515–523

```
517 Объявляет — FTestEditConditionContext TestContext;
518 Вызывает TestContext.SetupBool(TEXT("BoolProperty"), true)
519 Вызывает TestContext.SetupBool(TEXT("GetBoolFunction"), true)
520 Вызывает TestContext.SetupBool(TEXT("PropertyEditor.EditConditionTestObject.StaticGetBoolFunction"), false)
522 Возвращает RunBoolTests(TestContext)
```

<a id="sym-1078752"></a>

## RunNumericTests

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 525 · function

```
bool RunNumericTests(const IEditConditionContext & Context)
```

AST · строки 525–567

```
527 Объявляет — FEditConditionParser Parser;
528 Объявляет — bool bResult = true;
530 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("5 == 5"), true)
531 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("5.0 == 5.0"), true)
532 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty == 5.0"), true)
533 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty == 5"), true)
534 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty == DoubleProperty"), true)
536 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty != 5.0"), false)
537 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty != 6.0"), true)
538 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty != 6"), true)
539 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty != DoubleProperty"), false)
541 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty > 4.5"), true)
542 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty > 5"), false)
543 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty > 6"), false)
544 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty > DoubleProperty"), false)
546 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty < 4.5"), false)
547 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty < 5"), false)
548 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty < 6"), true)
549 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty < DoubleProperty"), false)
551 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty >= 4.5"), true)
552 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty >= 5"), true)
553 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty >= 6"), false)
554 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty >= DoubleProperty"), true)
556 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty <= 4.5"), false)
557 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty <= 5"), true)
558 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty <= 6"), true)
559 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty <= DoubleProperty"), true)
561 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty == 2 + 3"), true)
562 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty == 6 - 1"), true)
563 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty == 2.5 * 2"), true)
564 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, TEXT("DoubleProperty == 10 / 2"), true)
566 Возвращает bResult
```

<a id="sym-1078753"></a>

## FEditConditionParser_EvaluateDouble::RunTest

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 570 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditConditionParser_EvaluateDouble,"EditConditionParser.EvaluateDouble",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditConditionParser_EvaluateDouble::RunTest(const FString & Parameters)
```

AST · строки 570–576

```
572 Объявляет — FTestEditConditionContext TestContext;
573 Вызывает TestContext.SetupDouble(TEXT("DoubleProperty"), 5.0)
575 Возвращает RunNumericTests(TestContext)
```

<a id="sym-1078754"></a>

## RunEnumTests

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 578 · function

```
bool RunEnumTests(const IEditConditionContext & Context,const FString & EnumName,const FString & PropertyName)
```

AST · строки 578–601

```
580 Объявляет — FEditConditionParser Parser;
581 Объявляет — bool bResult = true;
583 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, EnumName + TEXT("::First == ") + EnumName + TEXT("::First"), true)
584 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, EnumName + TEXT("::First == ") + EnumName + TEXT("::Second"), false)
586 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, EnumName + TEXT("::First != ") + EnumName + TEXT("::First"), false)
587 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, EnumName + TEXT("::First != ") + EnumName + TEXT("::Second"), true)
589 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, PropertyName + TEXT(" == ") + PropertyName, true)
590 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, PropertyName + TEXT(" != ") + PropertyName, false)
592 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, PropertyName + TEXT(" == ") + EnumName + TEXT("::First"), true)
593 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, EnumName + TEXT("::First == ") + PropertyName, true)
594 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, PropertyName + TEXT(" == ") + EnumName + TEXT("::Second"), false)
596 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, PropertyName + TEXT(" != ") + EnumName + TEXT("::Second"), true)
597 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, PropertyName + TEXT(" != ") + EnumName + TEXT("::First"), false)
598 Обновляет bResult операцией &= с CanEvaluate(Parser, Context, EnumName + TEXT("::Second != ") + PropertyName, true)
600 Возвращает bResult
```

<a id="sym-1078755"></a>

## FEditConditionParser_EvaluateEnum::RunTest

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 604 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditConditionParser_EvaluateEnum,"EditConditionParser.EvaluateEnum",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditConditionParser_EvaluateEnum::RunTest(const FString & Parameters)
```

AST · строки 604–615

```
606 Объявляет — FTestEditConditionContext TestContext;
608 Объявляет — const FString EnumType = TEXT("EditConditionTestEnum");
609 Вызывает TestContext.SetupEnumType(EnumType)
611 Объявляет — const FString PropertyName = TEXT("EnumProperty");
612 Вызывает TestContext.SetupEnum(PropertyName, TEXT("First"))
614 Возвращает RunEnumTests(TestContext, EnumType, PropertyName)
```

<a id="sym-1078756"></a>

## FEditConditionParser_EvaluateBitFlags::RunTest

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 618 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditConditionParser_EvaluateBitFlags,"EditConditionParser.EvaluateBitFlags",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditConditionParser_EvaluateBitFlags::RunTest(const FString & Parameters)
```

AST · строки 618–681

```
620 Объявляет — FTestEditConditionContext TestContext;
622 Объявляет — const FString EnumType = TEXT("TestEnum");
623 Вызывает TestContext.SetupEnumType(EnumType)
624 Вызывает TestContext.SetupEnumTypeValue(TEXT("Nil"), 0)
625 Вызывает TestContext.SetupEnumTypeValue(TEXT("One"), 1 << 0)
626 Вызывает TestContext.SetupEnumTypeValue(TEXT("Two"), 1 << 1)
627 Вызывает TestContext.SetupEnumTypeValue(TEXT("Four"), 1 << 2)
629 Объявляет — const FString PropertyName = TEXT("FlagsProperty");
631 Объявляет — FEditConditionParser Parser;
632 Объявляет — bool bResult = true;
634 Вызывает TestContext.SetupInteger(PropertyName, 0)
635 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Nil"), false)
636 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::One"), false)
637 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Two"), false)
638 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Four"), false)
639 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::One == false"), true)
640 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Two == false"), true)
641 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Four == false"), true)
643 Вызывает TestContext.SetupInteger(PropertyName, 1)
644 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Nil"), false)
645 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::One"), true)
646 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Two"), false)
647 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Four"), false)
649 Вызывает TestContext.SetupInteger(PropertyName, 2)
650 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Nil"), false)
651 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::One"), false)
652 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Two"), true)
653 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Four"), false)
655 Вызывает TestContext.SetupInteger(PropertyName, 3)
656 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Nil"), false)
657 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::One"), true)
658 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Two"), true)
659 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Four"), false)
661 Вызывает TestContext.SetupInteger(PropertyName, 5)
662 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Nil"), false)
663 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::One"), true)
664 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Two"), false)
665 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Four"), true)
667 Вызывает TestContext.SetupInteger(PropertyName, 7)
668 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Nil"), false)
669 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::One"), true)
670 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Two"), true)
671 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Four"), true)
673 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::One == false"), false)
674 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Two == false"), false)
675 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Four == false"), false)
676 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::One == true"), true)
677 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Two == true"), true)
678 Обновляет bResult операцией &= с CanEvaluate(Parser, TestContext, TEXT("FlagsProperty & TestEnum::Four == true"), true)
680 Возвращает bResult
```

<a id="sym-1078757"></a>

## FEditConditionParser_EvaluateUObject::RunTest

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 684 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditConditionParser_EvaluateUObject,"EditConditionParser.EvaluateUObject",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditConditionParser_EvaluateUObject::RunTest(const FString & Parameters)
```

AST · строки 684–782

```
686 Объявляет — UEditConditionTestObject* TestObject = NewObject<UEditConditionTestObject>();
687 Вызывает TestObject->AddToRoot()
689 Объявляет — TSharedPtr<FObjectPropertyNode> ObjectNode(new FObjectPropertyNode);
690 Вызывает ObjectNode->AddObject(TestObject)
692 Объявляет — FPropertyNodeInitParams InitParams;
693 Вызывает ObjectNode->InitNode(InitParams)
695 Объявляет — TOptional<bool> bResult;
696 Объявляет — bool bAllResults = true;
700 Объявляет — static const FName EnumPropertyName = TEXT("EnumProperty");
701 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ObjectNode->FindChildPropertyNode(EnumPropertyName, true);
702 Объявляет — FEditConditionContext Context(*PropertyNode.Get());
704 Записывает в TestObject->EnumProperty значение EditConditionTestEnum::First
705 Записывает в TestObject->ByteEnumProperty значение EditConditionByteEnum::First
707 Объявляет — static const FString EnumType = TEXT("EditConditionTestEnum");
708 Обновляет bAllResults операцией &= с RunEnumTests(Context, EnumType, EnumPropertyName.ToString())
710 Объявляет — static const FString ByteEnumType = TEXT("EditConditionByteEnum");
711 Объявляет — static const FString ByteEnumPropertyName = TEXT("ByteEnumProperty");
712 Обновляет bAllResults операцией &= с RunEnumTests(Context, ByteEnumType, ByteEnumPropertyName)
718 Объявляет — static bool bExpectErrors = true;
720 Если (bExpectErrors)
722   Вызывает AddExpectedError(TEXT("EditCondition parsing failed"), EAutomationExpectedErrorFlags::Contains, 1)
723   Вызывает AddExpectedError(TEXT("EditCondition attempted to use an invalid operand"), EAutomationExpectedErrorFlags::Contains, 2)
724   Записывает в bExpectErrors значение false
728 Объявляет — static const FName BoolPropertyName(TEXT("BoolProperty"));
729 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ObjectNode->FindChildPropertyNode(BoolPropertyName, true);
730 Объявляет — FEditConditionContext Context(*PropertyNode.Get());
732 Обновляет bAllResults операцией &= с RunVoidTests(Context)
737 Объявляет — static const FName BoolPropertyName(TEXT("BoolProperty"));
738 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ObjectNode->FindChildPropertyNode(BoolPropertyName, true);
739 Объявляет — FEditConditionContext Context(*PropertyNode.Get());
741 Записывает в TestObject->BoolProperty значение true
743 Обновляет bAllResults операцией &= с RunBoolTests(Context)
748 Объявляет — static const FName DoublePropertyName(TEXT("DoubleProperty"));
749 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ObjectNode->FindChildPropertyNode(DoublePropertyName, true);
750 Объявляет — FEditConditionContext Context(*PropertyNode.Get());
752 Записывает в TestObject->DoubleProperty значение 5.0
754 Обновляет bAllResults операцией &= с RunNumericTests(Context)
759 Объявляет — static const FName IntegerPropertyName(TEXT("IntegerProperty"));
760 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ObjectNode->FindChildPropertyNode(IntegerPropertyName, true);
761 Объявляет — FEditConditionContext Context(*PropertyNode.Get());
763 Записывает в TestObject->IntegerProperty значение 5
765 Обновляет bAllResults операцией &= с RunNumericTests(Context)
769 Объявляет — static const FName DoublePropertyName(TEXT("DoubleProperty"));
770 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ObjectNode->FindChildPropertyNode(DoublePropertyName, true);
771 Объявляет — FEditConditionContext Context(*PropertyNode.Get());
773 Вызывает TestEqual(TEXT("Boolean Type Name"), Context.GetTypeName(TEXT("BoolProperty")).GetValue(), TEXT("bool"))
774 Вызывает TestEqual(TEXT("Enum Type Name"), Context.GetTypeName(TEXT("EnumProperty")).GetValue(), TEXT("EditConditionTestEnum"))
775 Вызывает TestEqual(TEXT("Byte Enum Type Name"), Context.GetTypeName(TEXT("ByteEnumProperty")).GetValue(), TEXT("EditConditionByteEnum"))
776 Вызывает TestEqual(TEXT("Double Type Name"), Context.GetTypeName(TEXT("DoubleProperty")).GetValue(), TEXT("double"))
779 Вызывает TestObject->RemoveFromRoot()
781 Возвращает bAllResults
```

<a id="sym-1078758"></a>

## FEditConditionParser_EvaluatePointers::RunTest

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 785 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditConditionParser_EvaluatePointers,"EditConditionParser.EvaluatePointers",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditConditionParser_EvaluatePointers::RunTest(const FString & Parameters)
```

AST · строки 785–861

```
787 Объявляет — UEditConditionTestObject* TestObject = NewObject<UEditConditionTestObject>();
788 Вызывает TestObject->AddToRoot()
790 Объявляет — TSharedPtr<FObjectPropertyNode> ObjectNode(new FObjectPropertyNode);
791 Вызывает ObjectNode->AddObject(TestObject)
793 Объявляет — FPropertyNodeInitParams InitParams;
794 Вызывает ObjectNode->InitNode(InitParams)
796 Объявляет — static const FName BoolPropertyName(TEXT("BoolProperty"));
797 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ObjectNode->FindChildPropertyNode(BoolPropertyName, true);
798 Объявляет — FEditConditionContext Context(*PropertyNode.Get());
800 Объявляет — bool bAllResults = true;
802 Объявляет — FEditConditionParser Parser;
805 Записывает в TestObject->UObjectPtr значение nullptr
807 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("UObjectPtr != nullptr"), false)
808 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("UObjectPtr == nullptr"), true)
810 Записывает в TestObject->UObjectPtr значение TestObject
812 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("UObjectPtr != nullptr"), true)
813 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("UObjectPtr == nullptr"), false)
817 Записывает в TestObject->SoftClassPtr значение nullptr
819 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("SoftClassPtr != nullptr"), false)
820 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("SoftClassPtr == nullptr"), true)
822 Записывает в TestObject->SoftClassPtr значение TestObject
824 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("SoftClassPtr != nullptr"), true)
825 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("SoftClassPtr == nullptr"), false)
829 Записывает в TestObject->WeakObjectPtr значение nullptr
831 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("WeakObjectPtr != nullptr"), false)
832 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("WeakObjectPtr == nullptr"), true)
834 Записывает в TestObject->WeakObjectPtr значение TestObject
836 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("WeakObjectPtr != nullptr"), true)
837 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("WeakObjectPtr == nullptr"), false)
842 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("UObjectPtr == SoftClassPtr"), true)
843 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("SoftClassPtr == UObjectPtr"), true)
845 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("WeakObjectPtr != UObjectPtr"), false)
846 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("UObjectPtr != WeakObjectPtr"), false)
848 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("SoftClassPtr == WeakObjectPtr"), true)
849 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("WeakObjectPtr == UObjectPtr"), true)
851 Записывает в TestObject->UObjectPtr значение nullptr
853 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("UObjectPtr != SoftClassPtr"), true)
854 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("WeakObjectPtr != UObjectPtr"), true)
855 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("WeakObjectPtr == UObjectPtr"), false)
858 Вызывает TestObject->RemoveFromRoot()
860 Возвращает bAllResults
```

<a id="sym-1078759"></a>

## FEditConditionParser_Grouping::RunTest

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 864 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditConditionParser_Grouping,"EditConditionParser.Grouping",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditConditionParser_Grouping::RunTest(const FString & Parameters)
```

AST · строки 864–922

```
866 Объявляет — UEditConditionTestObject* TestObject = NewObject<UEditConditionTestObject>();
867 Вызывает TestObject->AddToRoot()
869 Объявляет — TSharedPtr<FObjectPropertyNode> ObjectNode(new FObjectPropertyNode);
870 Вызывает ObjectNode->AddObject(TestObject)
872 Объявляет — FPropertyNodeInitParams InitParams;
873 Вызывает ObjectNode->InitNode(InitParams)
875 Объявляет — static const FName BoolPropertyName(TEXT("BoolProperty"));
876 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ObjectNode->FindChildPropertyNode(BoolPropertyName, true);
877 Объявляет — FEditConditionContext Context(*PropertyNode.Get());
879 Объявляет — bool bAllResults = true;
881 Объявляет — FEditConditionParser Parser;
883 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("(true)"), true)
884 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("(true) == true"), true)
885 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("(true) == false"), false)
886 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("(true) == (true)"), true)
887 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("((true == false) == false) == true"), true)
889 Записывает в TestObject->DoubleProperty значение 5.0
890 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("(DoubleProperty == 5.0)"), true)
891 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("(DoubleProperty == 5.0) == false"), false)
892 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("(DoubleProperty == 5.0) == (true == true)"), true)
894 Записывает в TestObject->EnumProperty значение EditConditionTestEnum::First
895 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("(EnumProperty == EditConditionTestEnum::First) == true"), true)
896 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("(EnumProperty == EditConditionTestEnum::First) && (DoubleProperty == 5.0)"), true)
897 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("(EnumProperty == EditConditionTestEnum::Second) && (DoubleProperty == 5.0)"), false)
898 Обновляет bAllResults операцией &= с CanEvaluate(Parser, Context, TEXT("(EnumProperty == EditConditionTestEnum::Second) || (DoubleProperty == 5.0)"), true)
901 Объявляет — FTestEditConditionContext TestContext;
903 Объявляет — const FString EnumType = TEXT("TestEnum");
904 Вызывает TestContext.SetupEnumType(EnumType)
905 Вызывает TestContext.SetupEnumTypeValue(TEXT("Nil"), 0)
906 Вызывает TestContext.SetupEnumTypeValue(TEXT("One"), 1 << 0)
908 Вызывает TestContext.SetupInteger("FlagsProperty", 1)
909 Вызывает TestContext.SetupDouble("DoubleProperty", 5.0)
911 Обновляет bAllResults операцией &= с CanEvaluate(Parser, TestContext, TEXT("(FlagsProperty & TestEnum::Nil)"), false)
912 Обновляет bAllResults операцией &= с CanEvaluate(Parser, TestContext, TEXT("(FlagsProperty & TestEnum::One)"), true)
913 Обновляет bAllResults операцией &= с CanEvaluate(Parser, TestContext, TEXT("(FlagsProperty & TestEnum::One) && (DoubleProperty == 5.0)"), true)
914 Обновляет bAllResults операцией &= с CanEvaluate(Parser, TestContext, TEXT("(FlagsProperty & TestEnum::One) == false"), false)
915 Обновляет bAllResults операцией &= с CanEvaluate(Parser, TestContext, TEXT("!(FlagsProperty & TestEnum::One)"), false)
916 Обновляет bAllResults операцией &= с CanEvaluate(Parser, TestContext, TEXT("!(FlagsProperty & TestEnum::Nil)"), true)
919 Вызывает TestObject->RemoveFromRoot()
921 Возвращает bAllResults
```

<a id="sym-1078760"></a>

## FEditConditionParser_SingleBool::RunTest

Source/Editor/PropertyEditor/Private/EditConditionParserTests.cpp, строка 925 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEditConditionParser_SingleBool,"EditConditionParser.SingleBool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEditConditionParser_SingleBool::RunTest(const FString & Parameters)
```

AST · строки 925–957

```
927 Объявляет — UEditConditionTestObject* TestObject = NewObject<UEditConditionTestObject>();
928 Вызывает TestObject->AddToRoot()
930 Объявляет — TSharedPtr<FObjectPropertyNode> ObjectNode(new FObjectPropertyNode);
931 Вызывает ObjectNode->AddObject(TestObject)
933 Объявляет — FPropertyNodeInitParams InitParams;
934 Вызывает ObjectNode->InitNode(InitParams)
936 Объявляет — static const FName BoolPropertyName(TEXT("BoolProperty"));
937 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ObjectNode->FindChildPropertyNode(BoolPropertyName, true);
938 Объявляет — FEditConditionContext Context(*PropertyNode.Get());
940 Объявляет — FEditConditionParser Parser;
943 Объявляет — TSharedPtr<FEditConditionExpression> Expression = Parser.Parse(FString(TEXT("BoolProperty")));
944 Объявляет — const FBoolProperty* Property = Context.GetSingleBoolProperty(Expression);
945 Вызывает TestNotNull(TEXT("Bool"), Property)
949 Объявляет — TSharedPtr<FEditConditionExpression> Expression = Parser.Parse(FString(TEXT("UintBitfieldProperty")));
950 Объявляет — const FBoolProperty* Property = Context.GetSingleBoolProperty(Expression);
951 Вызывает TestNotNull(TEXT("Uint Bitfield"), Property)
954 Вызывает TestObject->RemoveFromRoot()
956 Возвращает true
```

<a id="sym-1078761"></a>

## UEditConditionTestObject::VoidFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 71 · prototype

```
void UEditConditionTestObject::VoidFunction() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078706)

Комментарий исходника

```
Used in test cases that should fail, should not be able to execute a void function in edit condition
```

<a id="sym-1078762"></a>

## UEditConditionTestObject::GetBoolFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 74 · prototype

```
bool UEditConditionTestObject::GetBoolFunction() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078707)

<a id="sym-1078763"></a>

## UEditConditionTestObject::GetEnumFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 77 · prototype

```
EditConditionTestEnum UEditConditionTestObject::GetEnumFunction() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078708)

<a id="sym-1078764"></a>

## UEditConditionTestObject::GetByteEnumFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 80 · prototype

```
TEnumAsByte<EditConditionByteEnum> UEditConditionTestObject::GetByteEnumFunction() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078709)

<a id="sym-1078765"></a>

## UEditConditionTestObject::GetDoubleFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 83 · prototype

```
double UEditConditionTestObject::GetDoubleFunction() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078710)

<a id="sym-1078766"></a>

## UEditConditionTestObject::GetIntegerFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 86 · prototype

```
int32 UEditConditionTestObject::GetIntegerFunction() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078711)

<a id="sym-1078767"></a>

## UEditConditionTestObject::GetUintBitfieldFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 89 · prototype

```
uint8 UEditConditionTestObject::GetUintBitfieldFunction() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078712)

<a id="sym-1078768"></a>

## UEditConditionTestObject::GetUObjectPtrFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 92 · prototype

```
UObject * UEditConditionTestObject::GetUObjectPtrFunction() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078713)

<a id="sym-1078769"></a>

## UEditConditionTestObject::GetSoftClassPtrFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 95 · prototype

```
TSoftClassPtr<UObject> UEditConditionTestObject::GetSoftClassPtrFunction() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078714)

<a id="sym-1078770"></a>

## UEditConditionTestObject::GetWeakObjectPtrFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 98 · prototype

```
TWeakObjectPtr<UObject> UEditConditionTestObject::GetWeakObjectPtrFunction() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078715)

<a id="sym-1078771"></a>

## UEditConditionTestObject::StaticVoidFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 103 · prototype

```
void UEditConditionTestObject::StaticVoidFunction()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078716)

Комментарий исходника

```
Used in test cases that should fail, should not be able to execute a void function in edit condition
```

<a id="sym-1078772"></a>

## UEditConditionTestObject::StaticGetBoolFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 106 · prototype

```
bool UEditConditionTestObject::StaticGetBoolFunction()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078717)

<a id="sym-1078773"></a>

## UEditConditionTestObject::StaticGetEnumFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 109 · prototype

```
EditConditionTestEnum UEditConditionTestObject::StaticGetEnumFunction()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078718)

<a id="sym-1078774"></a>

## UEditConditionTestObject::StaticGetByteEnumFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 112 · prototype

```
TEnumAsByte<EditConditionByteEnum> UEditConditionTestObject::StaticGetByteEnumFunction()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078719)

<a id="sym-1078775"></a>

## UEditConditionTestObject::StaticGetDoubleFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 115 · prototype

```
double UEditConditionTestObject::StaticGetDoubleFunction()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078720)

<a id="sym-1078776"></a>

## UEditConditionTestObject::StaticGetIntegerFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 118 · prototype

```
int32 UEditConditionTestObject::StaticGetIntegerFunction()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078721)

<a id="sym-1078777"></a>

## UEditConditionTestObject::StaticGetUintBitfieldFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 121 · prototype

```
uint8 UEditConditionTestObject::StaticGetUintBitfieldFunction()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078722)

<a id="sym-1078778"></a>

## UEditConditionTestObject::StaticGetUObjectPtrFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 124 · prototype

```
UObject * UEditConditionTestObject::StaticGetUObjectPtrFunction()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078723)

<a id="sym-1078779"></a>

## UEditConditionTestObject::StaticGetSoftClassPtrFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 127 · prototype

```
TSoftClassPtr<UObject> UEditConditionTestObject::StaticGetSoftClassPtrFunction()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078724)

<a id="sym-1078780"></a>

## UEditConditionTestObject::StaticGetWeakObjectPtrFunction

Source/Editor/PropertyEditor/Private/EditConditionParserTests.h, строка 130 · prototype

```
TWeakObjectPtr<UObject> UEditConditionTestObject::StaticGetWeakObjectPtrFunction()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078725)

<a id="sym-1078781"></a>

## IDetailsViewPrivate::SetNodeExpansionState

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 29 · prototype

```
void IDetailsViewPrivate::SetNodeExpansionState(TSharedRef<FDetailTreeNode> InTreeNode,bool bIsItemExpanded,bool bRecursive)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078782"></a>

## IDetailsViewPrivate::RequestItemExpanded

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 37 · prototype

```
void IDetailsViewPrivate::RequestItemExpanded(TSharedRef<FDetailTreeNode> TreeNode,bool bExpand)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078783"></a>

## IDetailsViewPrivate::RefreshTree

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 42 · prototype

```
void IDetailsViewPrivate::RefreshTree()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078784"></a>

## IDetailsViewPrivate::GetNotifyHook

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 45 · prototype

```
FNotifyHook * IDetailsViewPrivate::GetNotifyHook() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078785"></a>

## IDetailsViewPrivate::GetPropertyUtilities

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 50 · prototype

```
TSharedPtr<IPropertyUtilities> IDetailsViewPrivate::GetPropertyUtilities()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078786"></a>

## IDetailsViewPrivate::MoveScrollOffset

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 55 · prototype

```
void IDetailsViewPrivate::MoveScrollOffset(int32 DeltaOffset)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078787"></a>

## IDetailsViewPrivate::SaveCustomExpansionState

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 63 · prototype

```
void IDetailsViewPrivate::SaveCustomExpansionState(const FString & NodePath,bool bIsExpanded)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078788"></a>

## IDetailsViewPrivate::GetCustomSavedExpansionState

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 71 · prototype

```
bool IDetailsViewPrivate::GetCustomSavedExpansionState(const FString & NodePath) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078789"></a>

## IDetailsViewPrivate::GetViewIdentifier

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 78 · prototype

```
FName IDetailsViewPrivate::GetViewIdentifier() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078790"></a>

## IDetailsViewPrivate::GetExpansionPersistenceMethod

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 85 · prototype

```
FDetailsViewArgs::EExpansionPersistenceMethod IDetailsViewPrivate::GetExpansionPersistenceMethod() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078791"></a>

## IDetailsViewPrivate::IsPropertyVisible

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 90 · prototype

```
bool IDetailsViewPrivate::IsPropertyVisible(const struct FPropertyAndParent & PropertyAndParent) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078792"></a>

## IDetailsViewPrivate::IsPropertyReadOnly

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 95 · prototype

```
bool IDetailsViewPrivate::IsPropertyReadOnly(const struct FPropertyAndParent & PropertyAndParent) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078793"></a>

## IDetailsViewPrivate::IsCustomRowVisible

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 100 · prototype

```
bool IDetailsViewPrivate::IsCustomRowVisible(FName InRowName,FName InParentName) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078794"></a>

## IDetailsViewPrivate::IsCustomRowReadOnly

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 105 · prototype

```
bool IDetailsViewPrivate::IsCustomRowReadOnly(FName InRowName,FName InParentName) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078795"></a>

## IDetailsViewPrivate::GetThumbnailPool

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 110 · prototype

```
TSharedPtr<class FAssetThumbnailPool> IDetailsViewPrivate::GetThumbnailPool() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078796"></a>

## IDetailsViewPrivate::GetClassViewerFilters

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 115 · prototype

```
const TArray<TSharedRef<class IClassViewerFilter>> & IDetailsViewPrivate::GetClassViewerFilters() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078797"></a>

## IDetailsViewPrivate::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 123 · prototype

```
void IDetailsViewPrivate::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078798"></a>

## IDetailsViewPrivate::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 128 · prototype

```
void IDetailsViewPrivate::EnqueueDeferredAction(FSimpleDelegate & DeferredAction)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078799"></a>

## IDetailsViewPrivate::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 133 · prototype

```
void IDetailsViewPrivate::NotifyFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078800"></a>

## IDetailsViewPrivate::RerunCurrentFilter

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 138 · prototype

```
void IDetailsViewPrivate::RerunCurrentFilter()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078801"></a>

## IDetailsViewPrivate::DontUpdateValueWhileEditing

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 141 · prototype

```
bool IDetailsViewPrivate::DontUpdateValueWhileEditing() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078802"></a>

## IDetailsViewPrivate::ContainsMultipleTopLevelObjects

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 144 · prototype

```
bool IDetailsViewPrivate::ContainsMultipleTopLevelObjects() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078803"></a>

## IDetailsViewPrivate::GetRootObjectCustomization

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 147 · prototype

```
TSharedPtr<class IDetailRootObjectCustomization> IDetailsViewPrivate::GetRootObjectCustomization() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078804"></a>

## IDetailsViewPrivate::UpdateSinglePropertyMap

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 150 · prototype

```
void IDetailsViewPrivate::UpdateSinglePropertyMap(TSharedPtr<FComplexPropertyNode> InRootPropertyNode,struct FDetailLayoutData & LayoutData,bool bIsExternal)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078805"></a>

## IDetailsViewPrivate::GetCustomPropertyTypeLayoutMap

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 152 · prototype

```
const FCustomPropertyTypeLayoutMap & IDetailsViewPrivate::GetCustomPropertyTypeLayoutMap() const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078806"></a>

## IDetailsViewPrivate::SaveExpandedItems

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 155 · prototype

```
void IDetailsViewPrivate::SaveExpandedItems(TSharedRef<FPropertyNode> StartNode)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078807"></a>

## IDetailsViewPrivate::RestoreExpandedItems

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 160 · prototype

```
void IDetailsViewPrivate::RestoreExpandedItems(TSharedRef<FPropertyNode> StartNode)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078808"></a>

## IDetailsViewPrivate::RestoreExpandedItems

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 165 · prototype

```
void IDetailsViewPrivate::RestoreExpandedItems(TSharedRef<FPropertyNode> StartNode,TMap<UStruct *,FStringPrefixTree> * OptionalExpansionStates)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078809"></a>

## IDetailsViewPrivate::MarkNodeAnimating

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 173 · prototype

```
void IDetailsViewPrivate::MarkNodeAnimating(TSharedPtr<FPropertyNode> InNode,float InAnimationDuration,TOptional<FGuid> InAnimationBatchId={})
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078810"></a>

## IDetailsViewPrivate::IsNodeAnimating

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 176 · prototype

```
bool IDetailsViewPrivate::IsNodeAnimating(TSharedPtr<FPropertyNode> InNode)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078811"></a>

## IDetailsViewPrivate::GetNodeAnimationTime

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 179 · prototype

```
float IDetailsViewPrivate::GetNodeAnimationTime(TSharedPtr<FPropertyNode> InNode)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078812"></a>

## IDetailsViewPrivate::GetColumnSizeData

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 182 · prototype

```
class:FDetailColumnSizeData & IDetailsViewPrivate::GetColumnSizeData()
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078813"></a>

## IDetailsViewPrivate::IsFavoritingEnabled

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 185 · prototype

```
bool IDetailsViewPrivate::IsFavoritingEnabled() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078814"></a>

## IDetailsViewPrivate::IsGroupFavorite

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 188 · prototype

```
bool IDetailsViewPrivate::IsGroupFavorite(FStringView GroupPath) const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078815"></a>

## IDetailsViewPrivate::SetGroupFavorite

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 191 · prototype

```
void IDetailsViewPrivate::SetGroupFavorite(FStringView GroupPath,bool IsFavorite)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078816"></a>

## IDetailsViewPrivate::IsCustomBuilderFavorite

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 194 · prototype

```
bool IDetailsViewPrivate::IsCustomBuilderFavorite(FStringView Path) const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078817"></a>

## IDetailsViewPrivate::SetCustomBuilderFavorite

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 197 · prototype

```
void IDetailsViewPrivate::SetCustomBuilderFavorite(FStringView GroupPath,bool IsFavorite)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078818"></a>

## IDetailsViewPrivate::GetHeadNodes

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 200 · function

```
void IDetailsViewPrivate::GetHeadNodes(TArray<TWeakPtr<FDetailTreeNode>> & OutNodes)
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1078819"></a>

## IDetailsViewPrivate::GetStyleKey

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 206 · function

```
const FDetailsViewStyleKey & IDetailsViewPrivate::GetStyleKey()
```

Возвращает результат FDetailsViewStyleKeys::Default без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 206–209

```
208 Возвращает FDetailsViewStyleKeys::Default()
```

<a id="sym-1078820"></a>

## IDetailsViewPrivate::UpdateStyleKey

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 214 · function

```
void IDetailsViewPrivate::UpdateStyleKey()
```

AST · строки 214–216

```
215 Пустое тело функции.
```

<a id="sym-1078821"></a>

## IDetailsViewPrivate::IsDefaultStyle

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 221 · function

```
bool IDetailsViewPrivate::IsDefaultStyle() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–224

```
223 Возвращает true
```

<a id="sym-1078822"></a>

## IDetailsViewPrivate::GetDisplayManager

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 230 · prototype

```
TSharedPtr<FDetailsDisplayManager> IDetailsViewPrivate::GetDisplayManager()
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078823"></a>

## IDetailsViewPrivate::GetDetailsNameWidgetOverrideCustomization

Source/Editor/PropertyEditor/Private/IDetailsViewPrivate.h, строка 232 · function

```
TSharedPtr<FDetailsNameWidgetOverrideCustomization> IDetailsViewPrivate::GetDetailsNameWidgetOverrideCustomization()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 232–235

```
234 Возвращает nullptr
```

<a id="sym-1078824"></a>

## IPropertyGenerationUtilities::~IPropertyGenerationUtilities

Source/Editor/PropertyEditor/Private/IPropertyGenerationUtilities.h, строка 11 · prototype

```
IPropertyGenerationUtilities::~IPropertyGenerationUtilities()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1078825"></a>

## IPropertyGenerationUtilities::GetInstancedPropertyTypeLayoutMap

Source/Editor/PropertyEditor/Private/IPropertyGenerationUtilities.h, строка 14 · prototype

```
const FCustomPropertyTypeLayoutMap & IPropertyGenerationUtilities::GetInstancedPropertyTypeLayoutMap() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078826"></a>

## IPropertyGenerationUtilities::RebuildTreeNodes

Source/Editor/PropertyEditor/Private/IPropertyGenerationUtilities.h, строка 17 · prototype

```
void IPropertyGenerationUtilities::RebuildTreeNodes()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1078827"></a>

## FItemPropertyNode::FItemPropertyNode

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 17 · function

```
FItemPropertyNode::FItemPropertyNode()
```

Выполняет присваивание bCanDisplayFavorite из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в bCanDisplayFavorite значение false
```

<a id="sym-1078828"></a>

## FItemPropertyNode::~FItemPropertyNode

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 22 · function

```
FItemPropertyNode::~FItemPropertyNode()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-1078829"></a>

## FItemPropertyNode::GetValueBaseAddress

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 27 · function

```
uint8 * FItemPropertyNode::GetValueBaseAddress(uint8 * StartAddress,bool bIsSparseData,bool bIsStruct) const
```

AST · строки 27–90

```
29 Объявляет — const FProperty* MyProperty = GetProperty();
30 Объявляет — const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
31 Если (MyProperty && ParentNode)
33   Объявляет — const FArrayProperty* OuterArrayProp = MyProperty->GetOwner<FArrayProperty>();
34   Объявляет — const FSetProperty* OuterSetProp = MyProperty->GetOwner<FSetProperty>();
35   Объявляет — const FMapProperty* OuterMapProp = MyProperty->GetOwner<FMapProperty>();
37   Объявляет — uint8* ValueBaseAddress = ParentNode->GetValueBaseAddress(StartAddress, bIsSparseData, bIsStruct);
39   Если (OuterArrayProp != nullptr)
41     Объявляет — FScriptArrayHelper ArrayHelper(OuterArrayProp, ValueBaseAddress);
42     Если (ValueBaseAddress != nullptr && ArrayHelper.IsValidIndex(ArrayIndex))
44       Возвращает ArrayHelper.GetRawPtr(ArrayIndex)
47   Иначе
47     Если (OuterSetProp != nullptr)
49       Объявляет — FScriptSetHelper SetHelper(OuterSetProp, ValueBaseAddress);
50       Если (ValueBaseAddress != nullptr)
52         Объявляет — int32 ActualIndex = SetHelper.FindInternalIndex(ArrayIndex);
53         Если (ActualIndex != INDEX_NONE)
55           Возвращает SetHelper.GetElementPtr(ActualIndex)
59     Иначе
59       Если (OuterMapProp != nullptr)
61         Объявляет — FScriptMapHelper MapHelper(OuterMapProp, ValueBaseAddress);
62         Если (ValueBaseAddress != nullptr)
64           Объявляет — int32 ActualIndex = MapHelper.FindInternalIndex(ArrayIndex);
65           Если (ActualIndex != INDEX_NONE)
67             Объявляет — uint8* PairPtr = MapHelper.GetPairPtr(ActualIndex);
68             Возвращает MyProperty->ContainerPtrToValuePtr<uint8>(PairPtr)
72       Иначе
74         Объявляет — uint8* ValueAddress = ValueBaseAddress;
75         Если (ValueAddress != nullptr && ParentNode->GetProperty() != MyProperty)
78           Записывает в ValueAddress значение MyProperty->ContainerPtrToValuePtr<uint8>(ValueAddress)
81         Если (ValueAddress != nullptr)
83           Обновляет ValueAddress операцией += с ArrayOffset
85         Возвращает ValueAddress
89 Возвращает nullptr
```

<a id="sym-1078830"></a>

## FItemPropertyNode::GetValueAddress

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 92 · function

```
uint8 * FItemPropertyNode::GetValueAddress(uint8 * StartAddress,bool bIsSparseData,bool bIsStruct) const
```

AST · строки 92–96

```
94 Объявляет — uint8* Result = GetValueBaseAddress(StartAddress, bIsSparseData, bIsStruct);
95 Возвращает Result
```

<a id="sym-1078831"></a>

## FItemPropertyNode::InitBeforeNodeFlags

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 101 · function

```
void FItemPropertyNode::InitBeforeNodeFlags()
```

AST · строки 101–128

```
103 Вызывает FPropertyNode::InitBeforeNodeFlags()
105 Объявляет — const FProperty* MyProperty = Property.Get();
106 Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(MyProperty);
108 Если (ObjectProperty)
110   Если (Verse::CVarUseDynamicSubobjectInstancing->GetBool())
112     Объявляет — const UClass* OwnerClass = ObjectProperty->GetOwnerClass();
113     Если (OwnerClass && OwnerClass->ShouldUseDynamicSubobjectInstancing())
115       Вызывает SetNodeFlags(EPropertyNodeFlags::SupportsDynamicInstancing, true)
118   Иначе
120     Объявляет — static const FName Name_SupportsDynamicInstance("SupportsDynamicInstance");
122     Если (ObjectProperty->HasMetaData(Name_SupportsDynamicInstance))
124       Вызывает SetNodeFlags(EPropertyNodeFlags::SupportsDynamicInstancing, true)
```

<a id="sym-1078832"></a>

## FItemPropertyNode::InitExpansionFlags

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 130 · function

```
void FItemPropertyNode::InitExpansionFlags(void)
```

AST · строки 130–213

```
132 Объявляет — FProperty* MyProperty = GetProperty();
134 Объявляет — bool bExpandableType = CastField<FStructProperty>(MyProperty) || CastField<FArrayProperty>(MyProperty) || CastField<FSetProperty>(MyProperty) || CastField<FMapProperty>(MyProperty) || CastField<FOptionalProperty>(MyProperty);
140 Объявляет — auto IsDynamicInstanced = [this, MyProperty]() { if (!HasNodeFlags(EPropertyNodeFlags::SupportsDynamicInstancing)) { return false; } // Handle dynamic instancing // The property will instance the object under it only if that object is within this object's outer
		// otherwise the object will be a reference
		// The Property tree needs to dead end the generation of PropertyNodes for references to objects otherwise initializing
		// the child nodes amounts to effectively enumerating all paths to a given property on the referenced object which can have considerable
		// performance and memory issues
		FObjectProperty* ObjectProperty = CastField<FObjectProperty>(MyProperty);
		if (!ObjectProperty)
		{
			return false;
		}
		
		// Walk up the PropertyNode tree to find the nearest ObjectNode, this will be the outer we check against
		const FObjectPropertyNode* ParentObjectNode = FindObjectItemParent();
		if (!ParentObjectNode)
		{
			return false;
		}
		
		FReadAddressList ObjectAddresses;
		if( !GetReadAddress(!!HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ObjectAddresses, false ) )
		{
			return false;
		}
		
		if (ParentObjectNode->GetNumObjects() != ObjectAddresses.Num())
		{
			// Cannot establish a one-to-one mapping of objects, so it is not possible to determine if the object is dynamic instanced
			return false;
		}
		
		// We've got some addresses, and we know they're all NULL or non-NULL. // Have a peek at them and check if they are instanced. They must all be instanced otherwise we dead-end the node expansion for (int32 i = 0; i < ObjectAddresses.Num(); i++) { const UObject* Outer = ParentObjectNode->GetUObject(i); UObject* Obj = ObjectProperty->GetObjectPropertyValue(ObjectAddresses.GetAddress(i)); if(Outer != nullptr && Obj != nullptr) { if (!Obj->IsInOuter(Outer)) { return false; } } else { return false; } } return true; };
199 Объявляет — const bool bIsDynamicInstanced = IsDynamicInstanced();
200 Если (bIsDynamicInstanced)
202   Вызывает SetNodeFlags(EPropertyNodeFlags::DynamicInstance, true)
203   Записывает в bExpandableType значение true
206 Если (bExpandableType || HasNodeFlags(EPropertyNodeFlags::EditInlineNew) || HasNodeFlags(EPropertyNodeFlags::ShowInnerObjectProperties) || (MyProperty->ArrayDim > 1 && ArrayIndex == -1))
211   Вызывает SetNodeFlags(EPropertyNodeFlags::CanBeExpanded, true)
```

<a id="sym-1078833"></a>

## FItemPropertyNode::InitExpansionFlags::__anonf9a669cb0102

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 141 · function

```
FItemPropertyNode::InitExpansionFlags::__anonf9a669cb0102()
```

Лямбда AST · строки 141–197

```
140 Захват лямбды — [this, MyProperty]
142 Если (!HasNodeFlags(EPropertyNodeFlags::SupportsDynamicInstancing))
144   Возвращает false
152 Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(MyProperty);
153 Если (!ObjectProperty)
155   Возвращает false
159 Объявляет — const FObjectPropertyNode* ParentObjectNode = FindObjectItemParent();
160 Если (!ParentObjectNode)
162   Возвращает false
165 Объявляет — FReadAddressList ObjectAddresses;
166 Если ( !GetReadAddress(!!HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ObjectAddresses, false ) )
168   Возвращает false
171 Если (ParentObjectNode->GetNumObjects() != ObjectAddresses.Num())
174   Возвращает false
179 Цикл — for (int32 i = 0; i < ObjectAddresses.Num(); i++)
181   Объявляет — const UObject* Outer = ParentObjectNode->GetUObject(i);
182   Объявляет — UObject* Obj = ObjectProperty->GetObjectPropertyValue(ObjectAddresses.GetAddress(i));
183   Если (Outer != nullptr && Obj != nullptr)
185     Если (!Obj->IsInOuter(Outer))
187       Возвращает false
190   Иначе
192     Возвращает false
196 Возвращает true
```

<a id="sym-1078834"></a>

## FItemPropertyNode::InitChildNodes

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 217 · function

```
void FItemPropertyNode::InitChildNodes()
```

AST · строки 217–499

```
220 Объявляет — FProperty* MyProperty = GetProperty();
221 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(MyProperty);
222 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(MyProperty);
223 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(MyProperty);
224 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(MyProperty);
225 Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(MyProperty);
226 Объявляет — FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(MyProperty);
228 Объявляет — const bool bShouldShowHiddenProperties = !!HasNodeFlags(EPropertyNodeFlags::ShouldShowHiddenProperties);
229 Объявляет — const bool bShouldShowDisableEditOnInstance = !!HasNodeFlags(EPropertyNodeFlags::ShouldShowDisableEditOnInstance);
231 Если ( MyProperty->ArrayDim > 1 && ArrayIndex == -1 )
235   Объявляет — static const FName NAME_ArraySizeEnum("ArraySizeEnum");
236   Объявляет — UEnum* ArraySizeEnum = NULL;
237   Если (MyProperty->HasMetaData(NAME_ArraySizeEnum))
239     Записывает в ArraySizeEnum значение FindObject<UEnum>(NULL, *MyProperty->GetMetaData(NAME_ArraySizeEnum))
243   Цикл — for( int32 Index = 0 ; Index < MyProperty->ArrayDim ; Index++ )
245     Объявляет — bool bShouldBeHidden = false;
246     Если ( ArraySizeEnum )
249       Записывает в bShouldBeHidden значение ArraySizeEnum->HasMetaData(TEXT("Hidden"), Index )
252     Если ( !bShouldBeHidden )
254       Объявляет — TSharedPtr<FItemPropertyNode> NewItemNode( new FItemPropertyNode);
255       Объявляет — FPropertyNodeInitParams InitParams;
256       Записывает в InitParams.ParentNode значение SharedThis(this)
257       Записывает в InitParams.Property значение MyProperty
258       Записывает в InitParams.ArrayOffset значение Index*MyProperty->GetElementSize()
259       Записывает в InitParams.ArrayIndex значение Index
260       Записывает в InitParams.bAllowChildren значение true
261       Записывает в InitParams.bForceHiddenPropertyVisibility значение bShouldShowHiddenProperties
262       Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение bShouldShowDisableEditOnInstance
264       Вызывает NewItemNode->InitNode( InitParams )
265       Вызывает AddChildNode(NewItemNode)
269 Иначе
269   Если ( ArrayProperty )
271     Объявляет — void* Array = NULL;
272     Объявляет — FReadAddressList Addresses;
273     Если ( GetReadAddress(HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), Addresses ) )
275       Записывает в Array значение Addresses.GetAddress(0)
278     Если ( Array )
280       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Array);
281       Цикл — for( int32 Index = 0 ; Index < ArrayHelper.Num(); Index++ )
283         Объявляет — TSharedPtr<FItemPropertyNode> NewItemNode( new FItemPropertyNode );
285         Объявляет — FPropertyNodeInitParams InitParams;
286         Записывает в InitParams.ParentNode значение SharedThis(this)
287         Записывает в InitParams.Property значение ArrayProperty->Inner
288         Записывает в InitParams.ArrayOffset значение Index * ArrayProperty->Inner->GetElementSize()
289         Записывает в InitParams.ArrayIndex значение Index
290         Записывает в InitParams.bAllowChildren значение true
291         Записывает в InitParams.bForceHiddenPropertyVisibility значение bShouldShowHiddenProperties
292         Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение bShouldShowDisableEditOnInstance
294         Вызывает NewItemNode->InitNode( InitParams )
295         Вызывает AddChildNode(NewItemNode)
299   Иначе
299     Если ( SetProperty )
301       Объявляет — void* Set = NULL;
302       Объявляет — FReadAddressList Addresses;
303       Если (GetReadAddress(!!HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), Addresses))
305         Записывает в Set значение Addresses.GetAddress(0)
308       Если (Set)
310         Объявляет — FScriptSetHelper SetHelper(SetProperty, Set);
312         Цикл — for (int32 Index = 0; Index < SetHelper.Num(); ++Index)
314           Объявляет — TSharedPtr<FItemPropertyNode> NewItemNode(new FItemPropertyNode);
316           Объявляет — FPropertyNodeInitParams InitParams;
317           Записывает в InitParams.ParentNode значение SharedThis(this)
318           Записывает в InitParams.Property значение SetProperty->ElementProp
319           Записывает в InitParams.ArrayIndex значение Index
320           Записывает в InitParams.bAllowChildren значение true
321           Записывает в InitParams.bForceHiddenPropertyVisibility значение bShouldShowHiddenProperties
322           Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение bShouldShowDisableEditOnInstance
324           Вызывает NewItemNode->InitNode(InitParams)
325           Вызывает AddChildNode(NewItemNode)
329     Иначе
329       Если ( MapProperty )
331         Объявляет — void* Map = NULL;
332         Объявляет — FReadAddressList Addresses;
333         Если (GetReadAddress(!!HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), Addresses))
335           Записывает в Map значение Addresses.GetAddress(0)
338         Если ( Map )
340           Объявляет — FScriptMapHelper MapHelper(MapProperty, Map);
342           Цикл — for (int32 Index = 0; Index < MapHelper.Num(); ++Index)
345             Объявляет — TSharedPtr<FPropertyNode> KeyNode(new FItemPropertyNode());
347             Объявляет — FPropertyNodeInitParams InitParams;
348             Записывает в InitParams.ParentNode значение SharedThis(this)
349             Записывает в InitParams.Property значение MapHelper.KeyProp
350             Записывает в InitParams.ArrayIndex значение Index
351             Записывает в InitParams.ArrayOffset значение 0
352             Записывает в InitParams.bAllowChildren значение true
353             Записывает в InitParams.bForceHiddenPropertyVisibility значение bShouldShowHiddenProperties
354             Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение bShouldShowDisableEditOnInstance
356             Вызывает KeyNode->InitNode(InitParams)
360             Объявляет — TSharedPtr<FPropertyNode> ValueNode(new FItemPropertyNode());
363             Записывает в InitParams.ParentNode значение SharedThis(this)
364             Записывает в InitParams.Property значение MapHelper.ValueProp
366             Вызывает ValueNode->InitNode(InitParams)
367             Вызывает AddChildNode(ValueNode)
369             Вызывает FPropertyNode::SetupKeyValueNodePair(KeyNode, ValueNode)
373       Иначе
373         Если ( StructProperty )
376           Объявляет — TArray<FProperty*> StructMembers;
377           Цикл — for (TFieldIterator<FProperty> It(StructProperty->Struct); It; ++It)
379             Объявляет — FProperty* StructMember = *It;
381             Если (PropertyEditorHelpers::ShouldBeVisible(*this, StructMember))
383               Вызывает StructMembers.Add(StructMember)
387           Вызывает PropertyEditorHelpers::OrderPropertiesFromMetadata(StructMembers)
389           Перебор — for (FProperty* StructMember : StructMembers)
391             Объявляет — TSharedPtr<FItemPropertyNode> NewItemNode( new FItemPropertyNode );
393             Объявляет — FPropertyNodeInitParams InitParams;
394             Записывает в InitParams.ParentNode значение SharedThis(this)
395             Записывает в InitParams.Property значение StructMember
396             Записывает в InitParams.ArrayOffset значение 0
397             Записывает в InitParams.ArrayIndex значение INDEX_NONE
398             Записывает в InitParams.bAllowChildren значение true
399             Записывает в InitParams.bForceHiddenPropertyVisibility значение bShouldShowHiddenProperties
400             Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение bShouldShowDisableEditOnInstance
402             Вызывает NewItemNode->InitNode( InitParams )
403             Вызывает AddChildNode(NewItemNode)
405             Если ( FPropertySettings::Get().ExpandDistributions() == false)
408               Если ( CastField<FObjectProperty>(StructMember) || CastField<FWeakObjectProperty>(StructMember) || CastField<FLazyObjectProperty>(StructMember) || CastField<FSoftObjectProperty>(StructMember) )
410                 Объявляет — const FName StructName = StructProperty->Struct->GetFName();
411                 Если (StructName == NAME_RawDistributionFloat || StructName == NAME_RawDistributionVector)
413                   Вызывает NewItemNode->SetNodeFlags(EPropertyNodeFlags::Expanded, true)
419         Иначе
419           Если ( ObjectProperty )
421             Объявляет — uint8* ReadValue = NULL;
423             Объявляет — FReadAddressList ReadAddresses;
424             Если ( GetReadAddress(!!HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, false ) )
428               Если ( UObject* Obj = (ReadAddresses.Num() > 0) ? ObjectProperty->GetObjectPropertyValue(ReadAddresses.GetAddress(0)) : nullptr )
431                 Объявляет — FObjectPropertyNode* ParentObjectNode = FindObjectItemParent();
432                 Цикл с условием — while (ParentObjectNode)
434                   Цикл — for ( TPropObjectIterator Itor( ParentObjectNode->ObjectIterator() ) ; Itor ; ++Itor )
436                     Если (*Itor == Obj)
438                       Вызывает SetNodeFlags(EPropertyNodeFlags::NoChildrenDueToCircularReference, true)
440                       Завершает вызов без значения
443                   Объявляет — FPropertyNode* UpwardTravesalNode = ParentObjectNode->GetParentNode();
444                   Записывает в ParentObjectNode значение (UpwardTravesalNode==NULL) ? NULL : UpwardTravesalNode->FindObjectItemParent()
448                 Объявляет — TSharedPtr<FObjectPropertyNode> NewObjectNode( new FObjectPropertyNode );
449                 Цикл — for ( int32 AddressIndex = 0 ; AddressIndex < ReadAddresses.Num() ; ++AddressIndex )
451                   Вызывает NewObjectNode->AddObject( ObjectProperty->GetObjectPropertyValue(ReadAddresses.GetAddress(AddressIndex) ) )
454                 Объявляет — FPropertyNodeInitParams InitParams;
455                 Записывает в InitParams.ParentNode значение SharedThis(this)
456                 Записывает в InitParams.Property значение MyProperty
457                 Записывает в InitParams.ArrayOffset значение 0
458                 Записывает в InitParams.ArrayIndex значение INDEX_NONE
459                 Записывает в InitParams.bAllowChildren значение true
460                 Записывает в InitParams.bForceHiddenPropertyVisibility значение bShouldShowHiddenProperties
461                 Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение bShouldShowDisableEditOnInstance
463                 Вызывает NewObjectNode->InitNode( InitParams )
464                 Вызывает AddChildNode(NewObjectNode)
468           Иначе
468             Если (OptionalProperty)
470               Объявляет — FReadAddressList Addresses;
471               Если (GetReadAddress(!!HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), Addresses, false))
473                 Объявляет — bool bAllOptionalsSet = true;
474                 Цикл — for (int i = 0; i < Addresses.Num(); i++)
476                   Обновляет bAllOptionalsSet операцией &= с OptionalProperty->IsSet(Addresses.GetAddress(i))
477                   Если (!bAllOptionalsSet)
479                     Выходит из ближайшего цикла или switch — break;
483                 Если (bAllOptionalsSet)
485                   Объявляет — TSharedPtr<FItemPropertyNode> ValueNode = MakeShared<FItemPropertyNode>();
487                   Объявляет — FPropertyNodeInitParams InitParams;
488                   Записывает в InitParams.ParentNode значение SharedThis(this)
489                   Записывает в InitParams.Property значение OptionalProperty->GetValueProperty()
490                   Записывает в InitParams.bAllowChildren значение true
491                   Записывает в InitParams.bForceHiddenPropertyVisibility значение bShouldShowHiddenProperties
492                   Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение bShouldShowDisableEditOnInstance
494                   Вызывает ValueNode->InitNode(InitParams)
495                   Вызывает AddChildNode(ValueNode)
```

<a id="sym-1078835"></a>

## FItemPropertyNode::SetFavorite

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 501 · function

```
void FItemPropertyNode::SetFavorite(bool IsFavorite)
```

AST · строки 501–547

```
503 Если (GEditor == nullptr)
505   Завершает вызов без значения
508 Объявляет — UEditorMetadataOverrides* MetadataOverrides = GEditor->GetEditorSubsystem<UEditorMetadataOverrides>();
509 Если (MetadataOverrides == nullptr)
511   Завершает вызов без значения
514 Объявляет — const FObjectPropertyNode* ObjectParent = FindObjectItemParent();
515 Если (ObjectParent == nullptr)
517   Завершает вызов без значения
520 Объявляет — FString Path;
521 Вызывает GetQualifiedName(Path, /*bWithArrayIndex=*/true, ObjectParent, /*bIgnoreCategories=*/true)
523 Объявляет — static const FName FavoritePropertiesName("FavoriteProperties");
525 Объявляет — TArray<FString> FavoritePropertiesList;
526 Если (MetadataOverrides->GetArrayMetadata(ObjectParent->GetObjectBaseClass(), FavoritePropertiesName, FavoritePropertiesList))
528   Если (IsFavorite)
530     Вызывает FavoritePropertiesList.AddUnique(Path)
532   Иначе
534     Вызывает FavoritePropertiesList.Remove(Path)
537   Вызывает MetadataOverrides->SetArrayMetadata(ObjectParent->GetObjectBaseClass(), FavoritePropertiesName, FavoritePropertiesList)
539 Иначе
541   Если (IsFavorite)
543     Вызывает FavoritePropertiesList.Add(Path)
544     Вызывает MetadataOverrides->SetArrayMetadata(ObjectParent->GetObjectBaseClass(), FavoritePropertiesName, FavoritePropertiesList)
```

<a id="sym-1078836"></a>

## FItemPropertyNode::IsFavorite

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 549 · function

```
bool FItemPropertyNode::IsFavorite() const
```

AST · строки 549–580

```
551 Если (GEditor == nullptr)
553   Возвращает false
556 Объявляет — UEditorMetadataOverrides* MetadataOverrides = GEditor->GetEditorSubsystem<UEditorMetadataOverrides>();
557 Если (MetadataOverrides == nullptr)
559   Возвращает false
562 Объявляет — const FObjectPropertyNode* ObjectParent = FindObjectItemParent();
563 Если (ObjectParent == nullptr)
565   Возвращает false
568 Объявляет — FString Path;
569 Вызывает GetQualifiedName(Path, /*bWithArrayIndex=*/true, ObjectParent, /*bIgnoreCategories=*/true)
571 Объявляет — static const FName FavoritePropertiesName("FavoriteProperties");
573 Объявляет — TArray<FString> FavoritePropertiesList;
574 Если (MetadataOverrides->GetArrayMetadata(ObjectParent->GetObjectBaseClass(), FavoritePropertiesName, FavoritePropertiesList))
576   Возвращает FavoritePropertiesList.Contains(Path)
579 Возвращает false
```

<a id="sym-1078837"></a>

## FItemPropertyNode::SetDisplayNameOverride

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 582 · function

```
void FItemPropertyNode::SetDisplayNameOverride(const FText & InDisplayNameOverride)
```

Выполняет присваивание DisplayNameOverride из InDisplayNameOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 582–585

```
584 Записывает в DisplayNameOverride значение InDisplayNameOverride
```

<a id="sym-1078838"></a>

## FItemPropertyNode::GetDisplayName

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 587 · function

```
FText FItemPropertyNode::GetDisplayName() const
```

AST · строки 587–783

```
589 Объявляет — FText FinalDisplayName;
591 Если ( !DisplayNameOverride.IsEmpty() )
593   Записывает в FinalDisplayName значение DisplayNameOverride
595 Иначе
597   Объявляет — const FProperty* PropertyPtr = GetProperty();
598   Если ( GetArrayIndex()==-1 && PropertyPtr != NULL )
601     Если ( FPropertySettings::Get().ShowFriendlyPropertyNames() )
604       Записывает в FinalDisplayName значение PropertyPtr->GetDisplayNameText()
605       Если ( FinalDisplayName.IsEmpty() )
607         Объявляет — FString PropertyDisplayName;
608         Объявляет — bool bIsBoolProperty = CastField<const FBoolProperty>(PropertyPtr) != NULL;
610         Объявляет — const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
611         Объявляет — const FStructProperty* ParentStructProperty = CastField<const FStructProperty>(ParentNode->GetProperty());
612         Если ( ParentStructProperty && ParentStructProperty->Struct->GetFName() == NAME_Rotator )
614           Если ( Property->GetFName() == "Roll" )
616             Записывает в PropertyDisplayName значение TEXT("X")
618           Иначе
618             Если ( Property->GetFName() == "Pitch" )
620               Записывает в PropertyDisplayName значение TEXT("Y")
622             Иначе
622               Если ( Property->GetFName() == "Yaw" )
624                 Записывает в PropertyDisplayName значение TEXT("Z")
626               Иначе
628                 Вызывает check(0)
631         Иначе
633           Записывает в PropertyDisplayName значение Property->GetName()
635         Если ( GetDefault<UEditorStyleSettings>()->bShowFriendlyNames )
637           Записывает в PropertyDisplayName значение FName::NameToDisplayString( PropertyDisplayName, bIsBoolProperty )
640         Записывает в FinalDisplayName значение FText::FromString( PropertyDisplayName )
643     Иначе
645       Записывает в FinalDisplayName значение FText::FromString( PropertyPtr->GetName() )
648   Иначе
648     Если (const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin())
651       Объявляет — FProperty* ParentProperty = ParentNode->GetProperty();
654       Объявляет — static const FName NAME_ArraySizeEnum("ArraySizeEnum");
655       Объявляет — UEnum* ArraySizeEnum = NULL;
656       Если (PropertyPtr && PropertyPtr->HasMetaData(NAME_ArraySizeEnum))
658         Записывает в ArraySizeEnum значение FindObject<UEnum>(NULL, *Property->GetMetaData(NAME_ArraySizeEnum))
662       Если (ArraySizeEnum == nullptr && CastField<FArrayProperty>(ParentProperty) != nullptr && ParentProperty->HasMetaData(NAME_ArraySizeEnum))
664         Записывает в ArraySizeEnum значение FindObject<UEnum>(NULL, *ParentProperty->GetMetaData(NAME_ArraySizeEnum))
667       Если (CastField<FSetProperty>(ParentProperty) == nullptr && CastField<FMapProperty>(ParentProperty) == nullptr)
669         Если (PropertyPtr != nullptr)
672           Объявляет — static const FName NAME_TitleProperty = FName(TEXT("TitleProperty"));
673           Объявляет — FString TitleProperty = PropertyPtr->GetMetaData(NAME_TitleProperty);
674           Если (!TitleProperty.IsEmpty())
676             Объявляет — FItemPropertyNode* NonConstThis = const_cast<FItemPropertyNode*>(this);
678             Объявляет — FReadAddressListData ReadAddress;
679             Вызывает GetReadAddressUncached(*NonConstThis, ReadAddress)
681             Объявляет — const UStruct* PropertyStruct = nullptr;
683             Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(PropertyPtr))
686               Объявляет — uint8* FoundAddress = ReadAddress.GetAddress(0);
687               Объявляет — UObject* ObjectValue = FoundAddress != nullptr ? ObjectProperty->GetObjectPropertyValue(FoundAddress) : nullptr;
689               Если (ObjectValue != nullptr)
691                 Записывает в PropertyStruct значение ObjectValue->GetClass()
696             Если (PropertyStruct != nullptr)
698               Объявляет — const TSharedPtr<IPropertyHandle> ThisAsHandle = PropertyEditorHelpers::GetPropertyHandle(NonConstThis->AsShared(), nullptr, nullptr);
699               Объявляет — TSharedPtr<FTitleMetadataFormatter> TitleFormatter = FTitleMetadataFormatter::TryParse(ThisAsHandle, TitleProperty);
700               Если (TitleFormatter)
702                 Вызывает TitleFormatter->GetDisplayText(FinalDisplayName)
708         Если (FinalDisplayName.IsEmpty())
711           Если (PropertyPtr == NULL || ArraySizeEnum == NULL)
713             Если (ArraySizeEnum == nullptr)
715               Записывает в FinalDisplayName значение FText::AsNumber(GetArrayIndex())
717             Иначе
719               Записывает в FinalDisplayName значение ArraySizeEnum->GetDisplayNameTextByIndex(GetArrayIndex())
722           Иначе
724             Записывает в FinalDisplayName значение ArraySizeEnum->GetDisplayNameTextByIndex(GetArrayIndex())
729       Иначе
729         Если (PropertyPtr != nullptr && CastField<FMapProperty>(ParentProperty) != nullptr)
731           Объявляет — FText FormatText = GetPropertyKeyNode().IsValid() ? LOCTEXT("MapValueDisplayFormat", "Value ({0})") : LOCTEXT("MapKeyDisplayFormat", "Key ({0})");
735           Объявляет — FString TypeName;
737           Если (const FStructProperty* StructProp = CastField<FStructProperty>(PropertyPtr))
740             Записывает в TypeName значение StructProp->Struct->GetName()
742           Иначе
742             Если (const FEnumProperty* EnumProp = CastField<FEnumProperty>(PropertyPtr))
745               Если (EnumProp->GetEnum() != nullptr)
747                 Записывает в TypeName значение EnumProp->GetEnum()->GetName()
749               Иначе
751                 Записывает в TypeName значение TEXT("Enum")
754             Иначе
754               Если (PropertyPtr->IsA<FStrProperty>())
757                 Записывает в TypeName значение TEXT("String")
759               Иначе
762                 Записывает в TypeName значение PropertyPtr->GetClass()->GetName()
764                 Объявляет — int32 EndIndex = TypeName.Find(TEXT("Property"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
766                 Если (EndIndex != -1)
768                   Вызывает TypeName.MidInline(0, EndIndex, EAllowShrinking::No)
772           Если (FPropertySettings::Get().ShowFriendlyPropertyNames())
774             Записывает в TypeName значение FName::NameToDisplayString(TypeName, false)
777           Записывает в FinalDisplayName значение FText::Format(FormatText, FText::FromString(TypeName))
782 Возвращает FinalDisplayName
```

<a id="sym-1078839"></a>

## FItemPropertyNode::SetToolTipOverride

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 785 · function

```
void FItemPropertyNode::SetToolTipOverride(const FText & InToolTipOverride)
```

Выполняет присваивание ToolTipOverride из InToolTipOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 785–788

```
787 Записывает в ToolTipOverride значение InToolTipOverride
```

<a id="sym-1078840"></a>

## FItemPropertyNode::GetToolTipText

Source/Editor/PropertyEditor/Private/ItemPropertyNode.cpp, строка 790 · function

```
FText FItemPropertyNode::GetToolTipText() const
```

AST · строки 790–798

```
792 Если (!ToolTipOverride.IsEmpty())
794   Возвращает ToolTipOverride
797 Возвращает PropertyEditorHelpers::GetToolTipText(GetProperty())
```

<a id="sym-1078841"></a>

## FItemPropertyNode::FItemPropertyNode

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 12 · prototype

```
FItemPropertyNode::FItemPropertyNode()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078827)

<a id="sym-1078842"></a>

## FItemPropertyNode::~FItemPropertyNode

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 13 · prototype

```
FItemPropertyNode::~FItemPropertyNode()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078828)

<a id="sym-1078843"></a>

## FItemPropertyNode::GetValueBaseAddress

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 15 · prototype

```
uint8 * FItemPropertyNode::GetValueBaseAddress(uint8 * StartAddress,bool bIsSparseData,bool bIsStruct) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078829)

<a id="sym-1078844"></a>

## FItemPropertyNode::GetValueAddress

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 16 · prototype

```
uint8 * FItemPropertyNode::GetValueAddress(uint8 * StartAddress,bool bIsSparseData,bool bIsStruct) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078830)

<a id="sym-1078845"></a>

## FItemPropertyNode::AsItemPropertyNode

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 21 · function

```
FItemPropertyNode * FItemPropertyNode::AsItemPropertyNode()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 21–21

```
21 Возвращает this
```

<a id="sym-1078846"></a>

## FItemPropertyNode::AsItemPropertyNode

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 22 · function

```
const FItemPropertyNode * FItemPropertyNode::AsItemPropertyNode() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 22–22

```
22 Возвращает this
```

<a id="sym-1078847"></a>

## FItemPropertyNode::SetDisplayNameOverride

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 25 · prototype

```
void FItemPropertyNode::SetDisplayNameOverride(const FText & InDisplayNameOverride)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078837)

Комментарий исходника

```
Display name override to use instead of the property name
```

<a id="sym-1078848"></a>

## FItemPropertyNode::SetFavorite

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 30 · prototype

```
void FItemPropertyNode::SetFavorite(bool FavoriteValue)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078835)

Комментарий исходника

```
@return true if the property is mark as a favorite
```

<a id="sym-1078849"></a>

## FItemPropertyNode::IsFavorite

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 35 · prototype

```
bool FItemPropertyNode::IsFavorite() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078836)

Комментарий исходника

```
@return true if the property is mark as a favorite
```

<a id="sym-1078850"></a>

## FItemPropertyNode::GetDisplayName

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 40 · prototype

```
FText FItemPropertyNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078838)

Комментарий исходника

```
@return The formatted display name for the property in this node
```

<a id="sym-1078851"></a>

## FItemPropertyNode::SetToolTipOverride

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 45 · prototype

```
void FItemPropertyNode::SetToolTipOverride(const FText & InToolTipOverride)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078839)

Комментарий исходника

```
Sets the tooltip override to use instead of the property tooltip
```

<a id="sym-1078852"></a>

## FItemPropertyNode::GetToolTipText

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 50 · prototype

```
FText FItemPropertyNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078840)

Комментарий исходника

```
@return The tooltip for the property in this node
```

<a id="sym-1078853"></a>

## FItemPropertyNode::InitBeforeNodeFlags

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 53 · prototype

```
void FItemPropertyNode::InitBeforeNodeFlags()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078831)

<a id="sym-1078854"></a>

## FItemPropertyNode::InitExpansionFlags

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 58 · prototype

```
void FItemPropertyNode::InitExpansionFlags()
```

Комментарий исходника

```
Overridden function for special setup
```

<a id="sym-1078855"></a>

## FItemPropertyNode::InitChildNodes

Source/Editor/PropertyEditor/Private/ItemPropertyNode.h, строка 63 · prototype

```
void FItemPropertyNode::InitChildNodes()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078834)

Комментарий исходника

```
Overridden function for Creating Child Nodes
```

<a id="sym-1078856"></a>

## FMaterialListBuilder::AddMaterial

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 42 · function

```
void FMaterialListBuilder::AddMaterial(uint32 SlotIndex,UMaterialInterface * Material,bool bCanBeReplaced,UActorComponent * InCurrentComponent,FName SlotName)
```

AST · строки 42–68

```
44 Объявляет — int32 NumMaterials = MaterialSlots.Num();
46 Объявляет — FMaterialListItem MaterialItem( Material, SlotIndex, bCanBeReplaced, InCurrentComponent, SlotName );
47 Если ( !UniqueMaterials.Contains( MaterialItem ) )
49   Вызывает MaterialSlots.Add( MaterialItem )
50   Вызывает UniqueMaterials.Add( MaterialItem )
54 Если ( MaterialSlots.Num() > NumMaterials )
57   Если ( !MaterialCount.IsValidIndex(SlotIndex) )
59     Объявляет — int32 NumToAdd = (SlotIndex - MaterialCount.Num()) + 1;
60     Если ( NumToAdd > 0 )
62       Вызывает MaterialCount.AddZeroed( NumToAdd )
66   Операция — ++MaterialCount[SlotIndex]
```

<a id="sym-1078857"></a>

## FMaterialListBuilder::Empty

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 71 · function

```
void FMaterialListBuilder::Empty()
```

AST · строки 71–76

```
73 Вызывает UniqueMaterials.Empty()
74 Вызывает MaterialSlots.Reset()
75 Вызывает MaterialCount.Reset()
```

<a id="sym-1078858"></a>

## FMaterialListBuilder::Sort

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 79 · function

```
void FMaterialListBuilder::Sort()
```

AST · строки 79–90

```
81 Операция — struct FSortByIndex { bool operator()( const FMaterialListItem& A, const FMaterialListItem& B ) const { return A.SlotIndex < B.SlotIndex; } }
89 Вызывает MaterialSlots.Sort( FSortByIndex() )
```

<a id="sym-1078859"></a>

## FMaterialListBuilder::Sort::FSortByIndex::operator ()

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 83 · function

```
bool FMaterialListBuilder::Sort::FSortByIndex::operator ()(const FMaterialListItem & A,const FMaterialListItem & B) const
```

Результат определяет оператор < для левого операнда A.SlotIndex и правого операнда B.SlotIndex.

AST · строки 83–86

```
85 Возвращает A.SlotIndex < B.SlotIndex
```

<a id="sym-1078860"></a>

## FMaterialListBuilder::GetNumMaterials

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 93 · function

```
uint32 FMaterialListBuilder::GetNumMaterials() const
```

Возвращает результат MaterialSlots.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает MaterialSlots.Num()
```

<a id="sym-1078861"></a>

## FMaterialListBuilder::GetNumMaterialsInSlot

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 96 · function

```
uint32 FMaterialListBuilder::GetNumMaterialsInSlot(uint32 Index) const
```

Возвращает результат индексирования MaterialCount значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MaterialCount.

AST · строки 96–96

```
96 Возвращает MaterialCount[Index]
```

<a id="sym-1078862"></a>

## FMaterialItemView::Create

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 107 · function

```
TSharedRef<FMaterialItemView> FMaterialItemView::Create(const FMaterialListItem & Material,FOnMaterialChanged InOnMaterialChanged,FOnGenerateWidgetsForMaterial InOnGenerateNameWidgetsForMaterial,FOnGenerateWidgetsForMaterial InOnGenerateWidgetsForMaterial,FOnResetMaterialToDefaultClicked InOnResetToDefaultClicked,FOnGenerateWidgetsForMaterial InOnGenerateExtraBottomWidget,int32 InMultipleMaterialCount,bool bShowUsedTextures)
```

AST · строки 107–119

```
118 Возвращает MakeShareable( new FMaterialItemView( Material, InOnMaterialChanged, InOnGenerateNameWidgetsForMaterial, InOnGenerateWidgetsForMaterial, InOnResetToDefaultClicked, InOnGenerateExtraBottomWidget, InMultipleMaterialCount, bShowUsedTextures) )
```

<a id="sym-1078863"></a>

## FMaterialItemView::CreateNameContent

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 121 · function

```
TSharedRef<SWidget> FMaterialItemView::CreateNameContent()
```

AST · строки 121–142

```
123 Объявляет — FFormatNamedArguments Arguments;
124 Вызывает Arguments.Add(TEXT("ElementIndex"), MaterialItem.SlotIndex)
126 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew( STextBlock ) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text( FText::Format(LOCTEXT("ElementIndex", "Element {ElementIndex}"), Arguments ) ) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] +SVerticalBox::Slot() .Padding(0.0f,4.0f) .AutoHeight() [ OnGenerateCustomNameWidgets.IsBound() ? OnGenerateCustomNameWidgets.Execute( MaterialItem.Material.Get(), MaterialItem.SlotIndex ) : StaticCastSharedRef<SWidget>( SNullWidget::NullWidget ) ]
```

<a id="sym-1078864"></a>

## FMaterialItemView::OnGetObjectPath

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 144 · function

```
FString FMaterialItemView::OnGetObjectPath() const
```

Возвращает результат MaterialItem.Material->GetPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает MaterialItem.Material->GetPathName()
```

<a id="sym-1078865"></a>

## ValueExtender::MakeWidget

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 152 · function

```
TSharedRef<SWidget> ValueExtender::MakeWidget(TDelegate & InDelegate,const TSharedRef<FMaterialItemView> & InMaterialItemView,IDetailLayoutBuilder & InDetailBuilder,UActorComponent * InCurrentComponent)
```

AST · строки 152–170

```
154 Объявляет — TSharedPtr<TContainer> WidgetContainer = SNew(TContainer);
155 Объявляет — TArray<TSharedPtr<SWidget>> Widgets;
158 Вызывает InDelegate.Broadcast(InMaterialItemView, InCurrentComponent, InDetailBuilder, Widgets)
160 Перебор — for (TSharedPtr<SWidget> Widget : Widgets)
162   Операция — WidgetContainer->AddSlot() .AutoHeight() [ Widget.ToSharedRef() ]
169 Возвращает WidgetContainer.ToSharedRef()
```

<a id="sym-1078866"></a>

## FMaterialItemView::CreateValueContent

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 173 · function

```
TSharedRef<SWidget> FMaterialItemView::CreateValueContent(IDetailLayoutBuilder & InDetailBuilder,const TArray<FAssetData> & OwnerAssetDataArray,UActorComponent * InActorComponent)
```

AST · строки 173–262

```
176 Объявляет — TArray<FAssetData> AssetDataArray = OwnerAssetDataArray;
177 Если (InActorComponent)
179   Вызывает AssetDataArray.Add((FAssetData)InActorComponent->GetOuter())
182 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding( 0.0f ) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SObjectPropertyEntryBox) .ObjectPath(this, &FMaterialItemView::OnGetObjectPath) .AllowClear(false) .AllowedClass(UMaterialInterface::StaticClass()) .OnObjectChanged(this, &FMaterialItemView::OnSetObject) .ThumbnailPool(InDetailBuilder.GetThumbnailPool()) .DisplayCompactSize(true) .OwnerAssetDataArray(AssetDataArray) .CustomContentSlot() [ SNew( SBox ) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 3.0f, 0.0f) .AutoWidth() [ // Add a button to browse to any nanite override material MakeBrowseNaniteOverrideMaterialButton() ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 3.0f, 0.0f) .AutoWidth() [ // Add a menu for displaying all textures SNew(SComboButton) .OnGetMenuContent(this, &FMaterialItemView::OnGetTexturesMenuForMaterial) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") .VAlign(VAlign_Center) .IsEnabled( this, &FMaterialItemView::IsTexturesMenuEnabled ) .Visibility(bShowUsedTextures ? EVisibility::Visible : EVisibility::Hidden) .ToolTipText(this, &FMaterialItemView::GetTexturesMenuToolTipText) .ButtonContent() [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(UTexture2D::StaticClass())) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .Padding(3.0f, 0.0f) .FillWidth(1.f) [ OnGenerateCustomMaterialWidgets.IsBound() ? OnGenerateCustomMaterialWidgets.Execute(MaterialItem.Material.Get(), MaterialItem.SlotIndex) : SNullWidget::NullWidget ] ] ] ] +SHorizontalBox::Slot() .AutoWidth() [ GetGlobalRowExtensionWidget(InDetailBuilder, InActorComponent).ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() [ OnGenerateExtraBottomWidget.IsBound() ? OnGenerateExtraBottomWidget.Execute(MaterialItem.Material.Get(), MaterialItem.SlotIndex) : SNullWidget::NullWidget ] +SVerticalBox::Slot() .AutoHeight() [ ValueExtender::MakeWidget<SVerticalBox>(FMaterialList::OnAddMaterialItemViewExtraBottomWidget, SharedThis(this), InDetailBuilder, InActorComponent) ]
```

<a id="sym-1078867"></a>

## FMaterialItemView::GetResetToBaseVisibility

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 264 · function

```
bool FMaterialItemView::GetResetToBaseVisibility() const
```

AST · строки 264–268

```
267 Возвращает OnMaterialChanged.IsBound() && MaterialItem.bCanBeReplaced
```

<a id="sym-1078868"></a>

## FMaterialItemView::OnResetToBaseClicked

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 271 · function

```
void FMaterialItemView::OnResetToBaseClicked()
```

AST · строки 271–280

```
274 Если ( MaterialItem.Material.IsValid() && MaterialItem.bCanBeReplaced )
276   Объявляет — bool bReplaceAll = false;
277   Вызывает ReplaceMaterial( nullptr, bReplaceAll )
278   Вызывает OnResetToDefaultClicked.ExecuteIfBound( MaterialItem.Material.Get(), MaterialItem.SlotIndex )
```

<a id="sym-1078869"></a>

## FMaterialItemView::FMaterialItemView

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 282 · function

```
FMaterialItemView::FMaterialItemView(const FMaterialListItem & InMaterial,FOnMaterialChanged & InOnMaterialChanged,FOnGenerateWidgetsForMaterial & InOnGenerateNameWidgets,FOnGenerateWidgetsForMaterial & InOnGenerateMaterialWidgets,FOnResetMaterialToDefaultClicked & InOnResetToDefaultClicked,FOnGenerateWidgetsForMaterial & InOnGenerateExtraBottomWidget,int32 InMultipleMaterialCount,bool bInShowUsedTextures)
```

AST · строки 282–301

```
291 Инициализирует — : MaterialItem( InMaterial ) , OnMaterialChanged( InOnMaterialChanged ) , OnGenerateCustomNameWidgets( InOnGenerateNameWidgets ) , OnGenerateCustomMaterialWidgets( InOnGenerateMaterialWidgets ) , OnResetToDefaultClicked( InOnResetToDefaultClicked ) , OnGenerateExtraBottomWidget (InOnGenerateExtraBottomWidget) , MultipleMaterialCount( InMultipleMaterialCount ) , bShowUsedTextures( bInShowUsedTextures )
299 Пустое тело функции.
```

<a id="sym-1078870"></a>

## FMaterialItemView::ReplaceMaterial

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 303 · function

```
void FMaterialItemView::ReplaceMaterial(UMaterialInterface * NewMaterial,bool bReplaceAll)
```

AST · строки 303–316

```
305 Объявляет — UMaterialInterface* PrevMaterial = NULL;
306 Если ( MaterialItem.Material.IsValid() )
308   Записывает в PrevMaterial значение MaterialItem.Material.Get()
311 Если ( NewMaterial != PrevMaterial )
314   Вызывает OnMaterialChanged.ExecuteIfBound( NewMaterial, PrevMaterial, MaterialItem.SlotIndex, bReplaceAll )
```

<a id="sym-1078871"></a>

## FMaterialItemView::OnSetObject

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 318 · function

```
void FMaterialItemView::OnSetObject(const FAssetData & AssetData)
```

AST · строки 318–324

```
320 Объявляет — const bool bReplaceAll = false;
322 Объявляет — UMaterialInterface* NewMaterial = Cast<UMaterialInterface>(AssetData.GetAsset());
323 Вызывает ReplaceMaterial( NewMaterial, bReplaceAll )
```

<a id="sym-1078872"></a>

## FMaterialItemView::MakeBrowseNaniteOverrideMaterialButton

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 326 · function

```
TSharedRef<SWidget> FMaterialItemView::MakeBrowseNaniteOverrideMaterialButton() const
```

AST · строки 326–366

```
328 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(LOCTEXT("BrowseToNaniteOverride_Tip", "Browse to the Nanite Override Material in Content Browser")) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(0.0f) .IsFocusable(false) .OnClicked(FOnClicked::CreateLambda([WeakMaterial = MaterialItem.Material]() { UMaterialInterface* Material = WeakMaterial.Get(); UMaterialInterface* NaniteOverrideMaterial = Material != nullptr ? Material->GetNaniteOverride() : nullptr; if (GEditor && NaniteOverrideMaterial != nullptr) { TArray<UObject*> Objects; Objects.Add(NaniteOverrideMaterial); GEditor->SyncBrowserToObjects(Objects); } return FReply::Handled(); })) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.NaniteBrowseContent")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ];
359 Вызывает Widget->SetVisibility(TAttribute<EVisibility>::CreateLambda([WeakMaterial = MaterialItem.Material]() { UMaterialInterface* Material = WeakMaterial.Get(); return Material != nullptr && Material->GetNaniteOverride() != nullptr ? EVisibility::Visible : EVisibility::Collapsed; }))
365 Возвращает Widget
```

<a id="sym-1078873"></a>

## FMaterialItemView::MakeBrowseNaniteOverrideMaterialButton::__anond478ec3c0102

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 341 · function

```
FMaterialItemView::MakeBrowseNaniteOverrideMaterialButton::__anond478ec3c0102()
```

Лямбда AST · строки 341–351

```
340 Захват лямбды — [WeakMaterial = MaterialItem.Material]
342 Объявляет — UMaterialInterface* Material = WeakMaterial.Get();
343 Объявляет — UMaterialInterface* NaniteOverrideMaterial = Material != nullptr ? Material->GetNaniteOverride() : nullptr;
344 Если (GEditor && NaniteOverrideMaterial != nullptr)
346   Объявляет — TArray<UObject*> Objects;
347   Вызывает Objects.Add(NaniteOverrideMaterial)
348   Вызывает GEditor->SyncBrowserToObjects(Objects)
350 Возвращает FReply::Handled()
```

<a id="sym-1078874"></a>

## FMaterialItemView::MakeBrowseNaniteOverrideMaterialButton::__anond478ec3c0202

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 360 · function

```
FMaterialItemView::MakeBrowseNaniteOverrideMaterialButton::__anond478ec3c0202()
```

Лямбда AST · строки 360–363

```
359 Захват лямбды — [WeakMaterial = MaterialItem.Material]
361 Объявляет — UMaterialInterface* Material = WeakMaterial.Get();
362 Возвращает Material != nullptr && Material->GetNaniteOverride() != nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1078875"></a>

## FMaterialItemView::IsTexturesMenuEnabled

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 369 · function

```
bool FMaterialItemView::IsTexturesMenuEnabled() const
```

AST · строки 369–379

```
371 Если (UMaterialInterface* Material = MaterialItem.Material.Get())
374   Объявляет — TArray<UTexture*> Textures;
375   Вызывает Material->GetUsedTextures(Textures, GetCurrentMaterialQualityLevelChecked())
376   Возвращает !Textures.IsEmpty()
378 Возвращает false
```

<a id="sym-1078876"></a>

## FMaterialItemView::GetTexturesMenuToolTipText

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 381 · function

```
FText FMaterialItemView::GetTexturesMenuToolTipText() const
```

AST · строки 381–402

```
383 Если (UMaterialInterface* Material = MaterialItem.Material.Get())
386   Объявляет — TArray<UTexture*> Textures;
387   Вызывает Material->GetUsedTextures(Textures, GetCurrentMaterialQualityLevelChecked())
389   Объявляет — FFormatNamedArguments Arguments;
390   Вызывает Arguments.Add(TEXT("MaterialName"), FText::AsCultureInvariant(Material->GetName()))
391   Если (Textures.IsEmpty())
393     Возвращает LOCTEXT("GetTexturesMenuToolTipText_NoTexture", "Find the material's textures in the content browser (no texture)")
395   Иначе
397     Возвращает FText::Format(LOCTEXT("GetTexturesMenuToolTipText_MaterialName", "Find {MaterialName}'s textures in the content browser"), Arguments)
401 Возвращает LOCTEXT("GetTexturesMenuToolTipText_Default", "Find the material's textures in the content browser")
```

<a id="sym-1078877"></a>

## FMaterialItemView::OnGetTexturesMenuForMaterial

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 404 · function

```
TSharedRef<SWidget> FMaterialItemView::OnGetTexturesMenuForMaterial()
```

AST · строки 404–426

```
406 Объявляет — FMenuBuilder MenuBuilder( true, NULL );
408 Если ( MaterialItem.Material.IsValid() )
410   Объявляет — UMaterialInterface* Material = MaterialItem.Material.Get();
412   Объявляет — TArray< UTexture* > Textures;
413   Вызывает Material->GetUsedTextures(Textures, GetCurrentMaterialQualityLevelChecked())
417   Перебор — for( UObject* Texture : Textures )
419     Объявляет — FUIAction Action( FExecuteAction::CreateSP( this, &FMaterialItemView::GoToAssetInContentBrowser, MakeWeakObjectPtr(Texture) ) );
421     Вызывает MenuBuilder.AddMenuEntry( FText::FromString( Texture->GetName() ), LOCTEXT( "BrowseTexture_ToolTip", "Find this texture in the content browser" ), FSlateIcon(), Action )
425 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1078878"></a>

## FMaterialItemView::GoToAssetInContentBrowser

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 429 · function

```
void FMaterialItemView::GoToAssetInContentBrowser(TWeakObjectPtr<UObject> Object)
```

AST · строки 429–437

```
431 Если ( Object.IsValid() )
433   Объявляет — TArray< UObject* > Objects;
434   Вызывает Objects.Add( Object.Get() )
435   Вызывает GEditor->SyncBrowserToObjects( Objects )
```

<a id="sym-1078879"></a>

## FMaterialItemView::GetGlobalRowExtensionArgs

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 440 · function

```
FOnGenerateGlobalRowExtensionArgs FMaterialItemView::GetGlobalRowExtensionArgs(IDetailLayoutBuilder & InDetailBuilder,UActorComponent * InCurrentComponent) const
```

AST · строки 440–462

```
442 Объявляет — FOnGenerateGlobalRowExtensionArgs OnGenerateGlobalRowExtensionArgs;
444 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(InCurrentComponent);
445 Если (!SceneComponent)
447   Возвращает OnGenerateGlobalRowExtensionArgs
450 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
451 Объявляет — UObject* OwnerObject = nullptr;
452 Объявляет — FString PropertyPath;
453 Объявляет — FProperty* MaterialProperty = nullptr;
454 Если (SceneComponent->GetMaterialPropertyPath(MaterialItem.SlotIndex, OwnerObject, PropertyPath, MaterialProperty))
456   Записывает в OnGenerateGlobalRowExtensionArgs.OwnerObject значение OwnerObject
457   Записывает в OnGenerateGlobalRowExtensionArgs.PropertyPath значение PropertyPath
458   Записывает в OnGenerateGlobalRowExtensionArgs.Property значение MaterialProperty
461 Возвращает OnGenerateGlobalRowExtensionArgs
```

<a id="sym-1078880"></a>

## FMaterialItemView::GetGlobalRowExtensionWidget

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 465 · function

```
TSharedPtr<SWidget> FMaterialItemView::GetGlobalRowExtensionWidget(IDetailLayoutBuilder & InDetailBuilder,UActorComponent * InCurrentComponent) const
```

AST · строки 465–486

```
467 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<FUICommandList>(), FMultiBoxCustomization::None);
468 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
471 Объявляет — TArray<FPropertyRowExtensionButton> ExtensionButtons;
474 Объявляет — FOnGenerateGlobalRowExtensionArgs RowExtensionArgs = GetGlobalRowExtensionArgs(InDetailBuilder, InCurrentComponent);
475 Вызывает PropertyEditorModule.GetGlobalRowExtensionDelegate().Broadcast(RowExtensionArgs, ExtensionButtons)
478 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
479 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "DetailsView.ExtensionToolBar")
480 Перебор — for (const FPropertyRowExtensionButton& Extension : ExtensionButtons)
482   Вызывает ToolbarBuilder.AddToolBarButton(Extension.UIAction, NAME_None, Extension.Label, Extension.ToolTip, Extension.Icon)
485 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-1078881"></a>

## FMaterialList::FMaterialList

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 488 · function

```
FMaterialList::FMaterialList(IDetailLayoutBuilder & InDetailLayoutBuilder,FMaterialListDelegates & InMaterialListDelegates,const TArray<FAssetData> & InOwnerAssetDataArray,bool bInAllowCollapse,bool bInShowUsedTextures)
```

AST · строки 488–496

```
489 Инициализирует — : MaterialListDelegates( InMaterialListDelegates ) , DetailLayoutBuilder( InDetailLayoutBuilder ) , MaterialListBuilder( new FMaterialListBuilder ) , bAllowCollpase(bInAllowCollapse) , bShowUsedTextures(bInShowUsedTextures) , OwnerAssetDataArray(InOwnerAssetDataArray)
495 Пустое тело функции.
```

<a id="sym-1078882"></a>

## FMaterialList::OnDisplayMaterialsForElement

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 498 · function

```
void FMaterialList::OnDisplayMaterialsForElement(int32 SlotIndex)
```

AST · строки 498–507

```
501 Вызывает ExpandedSlots.Add( SlotIndex )
503 Вызывает MaterialListBuilder->Empty()
504 Вызывает MaterialListDelegates.OnGetMaterials.ExecuteIfBound( *MaterialListBuilder )
506 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1078883"></a>

## FMaterialList::OnHideMaterialsForElement

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 509 · function

```
void FMaterialList::OnHideMaterialsForElement(int32 SlotIndex)
```

AST · строки 509–519

```
512 Вызывает ExpandedSlots.Remove( SlotIndex )
515 Вызывает MaterialListBuilder->Empty()
516 Вызывает MaterialListDelegates.OnGetMaterials.ExecuteIfBound( *MaterialListBuilder )
518 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1078884"></a>

## FMaterialList::Tick

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 522 · function

```
void FMaterialList::Tick(float DeltaTime)
```

AST · строки 522–565

```
525 Если ( MaterialListDelegates.OnGetMaterials.IsBound() )
528   Объявляет — bool bRefreshMaterialList = false;
531   Вызывает MaterialListBuilder->Empty()
532   Вызывает MaterialListDelegates.OnGetMaterials.ExecuteIfBound( *MaterialListBuilder )
534   Если ( MaterialListBuilder->GetNumMaterials() != DisplayedMaterials.Num() )
537     Записывает в bRefreshMaterialList значение true
539   Иначе
542     Цикл — for( int32 MaterialIndex = 0; MaterialIndex < MaterialListBuilder->MaterialSlots.Num(); ++MaterialIndex )
544       Объявляет — const FMaterialListItem& Item = MaterialListBuilder->MaterialSlots[MaterialIndex];
547       Если ( !DisplayedMaterials.IsValidIndex( MaterialIndex ) || DisplayedMaterials[ MaterialIndex ] != Item )
549         Записывает в bRefreshMaterialList значение true
550         Выходит из ближайшего цикла или switch — break;
555   Если (!bRefreshMaterialList && MaterialListDelegates.OnMaterialListDirty.IsBound())
557     Записывает в bRefreshMaterialList значение MaterialListDelegates.OnMaterialListDirty.Execute()
560   Если ( bRefreshMaterialList )
562     Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1078885"></a>

## FMaterialList::GenerateHeaderRowContent

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 567 · function

```
void FMaterialList::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 567–587

```
569 Вызывает NodeRow.CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FMaterialList::OnCopyMaterialList), FCanExecuteAction::CreateSP(this, &FMaterialList::OnCanCopyMaterialList)))
570 Вызывает NodeRow.PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FMaterialList::OnPasteMaterialList)))
572 Если (const TSharedPtr<FOnPasteFromText> OnPasteFromTextDelegate = NodeRow.OnPasteFromTextDelegate.Pin(); OnPasteFromTextDelegate.IsValid())
575   Вызывает OnPasteFromTextDelegate->AddSP(this, &FMaterialList::OnPasteMaterialListFromText)
578 Если (bAllowCollpase)
580   Операция — NodeRow.NameContent() [ SNew(STextBlock) .Text(LOCTEXT("MaterialHeaderTitle", "Materials")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-1078886"></a>

## FMaterialList::GenerateChildContent

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 589 · function

```
void FMaterialList::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 589–682

```
591 Вызывает ViewedMaterials.Empty()
592 Вызывает DisplayedMaterials.Empty()
593 Если ( MaterialListBuilder->GetNumMaterials() > 0 )
595   Объявляет — const FName RowTagName = "Material";
596   Записывает в DisplayedMaterials значение MaterialListBuilder->MaterialSlots
598   Вызывает MaterialListBuilder->Sort()
599   Объявляет — TArray<FMaterialListItem>& MaterialSlots = MaterialListBuilder->MaterialSlots;
601   Объявляет — int32 CurrentSlot = INDEX_NONE;
602   Объявляет — bool bDisplayAllMaterialsInSlot = true;
603   Цикл — for( auto It = MaterialSlots.CreateConstIterator(); It; ++It )
605     Объявляет — const FMaterialListItem& Material = *It;
607     Если ( CurrentSlot != Material.SlotIndex )
610       Записывает в CurrentSlot значение Material.SlotIndex
612       Объявляет — uint32 NumMaterials = MaterialListBuilder->GetNumMaterialsInSlot(CurrentSlot);
615       Объявляет — bool bWantToDisplayAllMaterials = NumMaterials > 1 && ExpandedSlots.Contains(CurrentSlot);
618       Если ( bWantToDisplayAllMaterials )
620         Объявляет — FDetailWidgetRow& ChildRow = ChildrenBuilder.AddCustomRow( LOCTEXT( "HideAllMaterialSearchString", "Hide All Materials") );
622         Объявляет — FFormatNamedArguments Arguments;
623         Вызывает Arguments.Add(TEXT("ElementSlot"), CurrentSlot)
624         Операция — ChildRow .RowTag(RowTagName) .ValueContent() .MaxDesiredWidth(0.0f)// No Max Width [ SNew( SBox ) .HAlign( HAlign_Center ) [ SNew( SHyperlink ) .TextStyle( FAppStyle::Get(), "MaterialList.HyperlinkStyle" ) .Text( FText::Format(LOCTEXT("HideAllMaterialLinkText", "Hide All Materials on Element {ElementSlot}"), Arguments ) ) .OnNavigate( this, &FMaterialList::OnHideMaterialsForElement, CurrentSlot ) ] ]
640       Если ( NumMaterials > 1 && !bWantToDisplayAllMaterials )
643         Записывает в bDisplayAllMaterialsInSlot значение false
645         Объявляет — FDetailWidgetRow& ChildRow = ChildrenBuilder.AddCustomRow( FText::GetEmpty() );
646         Вызывает ChildRow.RowTag(RowTagName)
648         Вызывает AddMaterialItem( ChildRow, CurrentSlot, FMaterialListItem( NULL, CurrentSlot, true ), !bDisplayAllMaterialsInSlot, Material.CurrentComponent.Get() )
650       Иначе
652         Записывает в bDisplayAllMaterialsInSlot значение true
658     Если ( bDisplayAllMaterialsInSlot )
660       Объявляет — FDetailWidgetRow& ChildRow = ChildrenBuilder.AddCustomRow( Material.Material.IsValid()? FText::FromString(Material.Material->GetName()) : FText::GetEmpty() );
661       Вызывает ChildRow.RowTag(RowTagName)
663       Вызывает AddMaterialItem( ChildRow, CurrentSlot, Material, !bDisplayAllMaterialsInSlot, Material.CurrentComponent.Get() )
667 Иначе
669   Объявляет — FDetailWidgetRow& ChildRow = ChildrenBuilder.AddCustomRow( LOCTEXT("NoMaterials", "No Materials") );
671   Операция — ChildRow [ SNew( SBox ) .HAlign( HAlign_Center ) [ SNew( STextBlock ) .Text( LOCTEXT("NoMaterials", "No Materials") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ]
```

<a id="sym-1078887"></a>

## FMaterialList::OnCanCopyMaterialList

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 684 · function

```
bool FMaterialList::OnCanCopyMaterialList() const
```

AST · строки 684–692

```
686 Если (MaterialListDelegates.OnCanCopyMaterialList.IsBound())
688   Возвращает MaterialListDelegates.OnCanCopyMaterialList.Execute()
691 Возвращает false
```

<a id="sym-1078888"></a>

## FMaterialList::OnCopyMaterialList

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 694 · function

```
void FMaterialList::OnCopyMaterialList()
```

AST · строки 694–700

```
696 Если (MaterialListDelegates.OnCopyMaterialList.IsBound())
698   Вызывает MaterialListDelegates.OnCopyMaterialList.Execute()
```

<a id="sym-1078889"></a>

## FMaterialList::OnPasteMaterialList

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 702 · function

```
void FMaterialList::OnPasteMaterialList()
```

AST · строки 702–708

```
704 Если (MaterialListDelegates.OnPasteMaterialList.IsBound())
706   Вызывает MaterialListDelegates.OnPasteMaterialList.Execute()
```

<a id="sym-1078890"></a>

## FMaterialList::OnPasteMaterialListFromText

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 710 · function

```
void FMaterialList::OnPasteMaterialListFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId)
```

AST · строки 710–723

```
715 Если (const TSharedPtr<FOnPasteFromText> OnPasteFromTextDelegate = MaterialListDelegates.OnPasteFromText.Pin(); OnPasteFromTextDelegate.IsValid())
718   Если (OnPasteFromTextDelegate->IsBound())
720     Вызывает OnPasteFromTextDelegate->Broadcast(InTag, InText, InOperationId)
```

<a id="sym-1078891"></a>

## FMaterialList::OnCanCopyMaterialItem

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 725 · function

```
bool FMaterialList::OnCanCopyMaterialItem(int32 CurrentSlot) const
```

AST · строки 725–733

```
727 Если (MaterialListDelegates.OnCanCopyMaterialItem.IsBound())
729   Возвращает MaterialListDelegates.OnCanCopyMaterialItem.Execute(CurrentSlot)
732 Возвращает false
```

<a id="sym-1078892"></a>

## FMaterialList::OnCopyMaterialItem

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 735 · function

```
void FMaterialList::OnCopyMaterialItem(int32 CurrentSlot)
```

AST · строки 735–741

```
737 Если (MaterialListDelegates.OnCopyMaterialItem.IsBound())
739   Вызывает MaterialListDelegates.OnCopyMaterialItem.Execute(CurrentSlot)
```

<a id="sym-1078893"></a>

## FMaterialList::OnPasteMaterialItem

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 743 · function

```
void FMaterialList::OnPasteMaterialItem(int32 CurrentSlot)
```

AST · строки 743–749

```
745 Если (MaterialListDelegates.OnPasteMaterialItem.IsBound())
747   Вызывает MaterialListDelegates.OnPasteMaterialItem.Execute(CurrentSlot)
```

<a id="sym-1078894"></a>

## FMaterialList::AddMaterialItem

Source/Editor/PropertyEditor/Private/MaterialList.cpp, строка 751 · function

```
void FMaterialList::AddMaterialItem(FDetailWidgetRow & Row,int32 CurrentSlot,const FMaterialListItem & Item,bool bDisplayLink,UActorComponent * InActorComponent)
```

AST · строки 751–819

```
753 Объявляет — uint32 NumMaterials = MaterialListBuilder->GetNumMaterialsInSlot(CurrentSlot);
755 Объявляет — TSharedRef<FMaterialItemView> NewView = FMaterialItemView::Create( Item , MaterialListDelegates.OnMaterialChanged , MaterialListDelegates.OnGenerateCustomNameWidgets , MaterialListDelegates.OnGenerateCustomMaterialWidgets , MaterialListDelegates.OnResetMaterialToDefaultClicked , MaterialListDelegates.OnGenerateExtraBottomWidget , NumMaterials , bShowUsedTextures);
764 Объявляет — TSharedPtr<SWidget> RightSideContent;
765 Если ( bDisplayLink )
767   Объявляет — FFormatNamedArguments Arguments;
768   Вызывает Arguments.Add(TEXT("NumMaterials"), NumMaterials)
770   Записывает в RightSideContent значение SNew( SBox ) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew( SHyperlink ) .TextStyle( FAppStyle::Get(), "MaterialList.HyperlinkStyle" ) .Text( FText::Format(LOCTEXT("DisplayAllMaterialLinkText", "Display {NumMaterials} materials"), Arguments) ) .ToolTipText( LOCTEXT("DisplayAllMaterialLink_ToolTip","Display all materials. Drag and drop a material here to replace all materials.") ) .OnNavigate( this, &FMaterialList::OnDisplayMaterialsForElement, CurrentSlot ) ]
782 Иначе
784   Записывает в RightSideContent значение NewView->CreateValueContent( DetailLayoutBuilder, OwnerAssetDataArray, InActorComponent )
785   Вызывает ViewedMaterials.Add( NewView )
788 Объявляет — FResetToDefaultOverride ResetToDefaultOverride = FResetToDefaultOverride::Create( TAttribute<bool>(NewView, &FMaterialItemView::GetResetToBaseVisibility), FSimpleDelegate::CreateSP(NewView, &FMaterialItemView::OnResetToBaseClicked) );
793 Вызывает Row.OverrideResetToDefault(ResetToDefaultOverride)
795 Вызывает Row.CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FMaterialList::OnCopyMaterialItem, Item.SlotIndex), FCanExecuteAction::CreateSP(this, &FMaterialList::OnCanCopyMaterialItem, Item.SlotIndex)))
796 Вызывает Row.PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FMaterialList::OnPasteMaterialItem, Item.SlotIndex)))
798 Операция — Row.NameContent() [ NewView->CreateNameContent() ] .ValueContent() .MinDesiredWidth(250.f) .MaxDesiredWidth(0.0f) // no maximum [ RightSideContent.ToSharedRef() ]
809 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(InActorComponent))
811   Объявляет — UObject* OwnerObject = nullptr;
812   Объявляет — FString PropertyPath;
813   Объявляет — FProperty* MaterialProperty = nullptr;
814   Если (SceneComponent->GetMaterialPropertyPath(Item.SlotIndex, OwnerObject, PropertyPath, MaterialProperty))
816     Вызывает Row.IsEnabled(!PropertyEditorPolicy::IsPropertyEditConst(MaterialProperty, SceneComponent) && SceneComponent->CanEditChange(MaterialProperty))
```

<a id="sym-1078895"></a>

## FObjectPropertyNode::FObjectPropertyNode

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 17 · function

```
FObjectPropertyNode::FObjectPropertyNode(void)
```

AST · строки 17–21

```
18 Инициализирует — : FComplexPropertyNode() , BaseClass(NULL)
20 Пустое тело функции.
```

<a id="sym-1078896"></a>

## FObjectPropertyNode::~FObjectPropertyNode

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 23 · function

```
FObjectPropertyNode::~FObjectPropertyNode(void)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1078897"></a>

## FObjectPropertyNode::GetUObject

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 27 · function

```
UObject * FObjectPropertyNode::GetUObject(int32 InIndex)
```

AST · строки 27–31

```
29 Вызывает check(Objects.IsValidIndex(InIndex))
30 Возвращает Objects[InIndex].Get()
```

<a id="sym-1078898"></a>

## FObjectPropertyNode::GetUObject

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 33 · function

```
const UObject * FObjectPropertyNode::GetUObject(int32 InIndex) const
```

AST · строки 33–37

```
35 Вызывает check(Objects.IsValidIndex(InIndex))
36 Возвращает Objects[InIndex].Get()
```

<a id="sym-1078899"></a>

## FObjectPropertyNode::GetUPackage

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 39 · function

```
UPackage * FObjectPropertyNode::GetUPackage(int32 InIndex)
```

AST · строки 39–48

```
41 Объявляет — UObject* Obj = GetUObject(InIndex);
42 Если (Obj)
44   Объявляет — TWeakObjectPtr<UPackage>* Package = ObjectToPackageMapping.Find(Obj);
45   Возвращает Package ? Package->Get() : Obj->GetOutermost()
47 Возвращает nullptr
```

<a id="sym-1078900"></a>

## FObjectPropertyNode::GetUPackage

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 50 · function

```
const UPackage * FObjectPropertyNode::GetUPackage(int32 InIndex) const
```

AST · строки 50–53

```
52 Возвращает const_cast<FObjectPropertyNode*>(this)->GetUPackage(InIndex)
```

<a id="sym-1078901"></a>

## FObjectPropertyNode::AddObject

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 56 · function

```
void FObjectPropertyNode::AddObject(UObject * InObject)
```

AST · строки 56–67

```
58 Если (HasNodeFlags(EPropertyNodeFlags::ResolveInstanceDataObjects))
60   Объявляет — UE::FPropertyBagRepository& Repository = UE::FPropertyBagRepository::Get();
61   Если (UObject* Found = Repository.FindInstanceDataObject(InObject))
63     Записывает в InObject значение Found
66 Вызывает Objects.Add( InObject )
```

<a id="sym-1078902"></a>

## FObjectPropertyNode::AddObjects

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 70 · function

```
void FObjectPropertyNode::AddObjects(const TArray<UObject * > & InObjects)
```

AST · строки 70–76

```
72 Перебор — for (UObject* Object : InObjects)
74   Вызывает AddObject(Object)
```

<a id="sym-1078903"></a>

## FObjectPropertyNode::RemoveObject

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 79 · function

```
void FObjectPropertyNode::RemoveObject(UObject * InObject)
```

AST · строки 79–98

```
81 Объявляет — const int32 idx = Objects.Find( InObject );
83 Если ( idx != INDEX_NONE )
85   Вызывает Objects.RemoveAt( idx, 1 )
87 Иначе
89   Если (HasNodeFlags(EPropertyNodeFlags::ResolveInstanceDataObjects))
91     Объявляет — UE::FPropertyBagRepository& Repository = UE::FPropertyBagRepository::Get();
92     Если (UObject* Found = Repository.FindInstanceDataObject(InObject))
94       Вызывает RemoveObject(Found)
```

<a id="sym-1078904"></a>

## FObjectPropertyNode::RemoveAllObjects

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 101 · function

```
void FObjectPropertyNode::RemoveAllObjects()
```

Передаёт управление Objects.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает Objects.Empty()
```

<a id="sym-1078905"></a>

## FObjectPropertyNode::SetObjectPackageOverrides

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 106 · function

```
void FObjectPropertyNode::SetObjectPackageOverrides(const TMap<TWeakObjectPtr<UObject>,TWeakObjectPtr<UPackage>> & InMapping)
```

Выполняет присваивание ObjectToPackageMapping из InMapping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в ObjectToPackageMapping значение InMapping
```

<a id="sym-1078906"></a>

## FObjectPropertyNode::ClearObjectPackageOverrides

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 111 · function

```
void FObjectPropertyNode::ClearObjectPackageOverrides()
```

Передаёт управление ObjectToPackageMapping.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает ObjectToPackageMapping.Empty()
```

<a id="sym-1078907"></a>

## FObjectPropertyNode::PurgeKilledObjects

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 117 · function

```
bool FObjectPropertyNode::PurgeKilledObjects()
```

AST · строки 117–133

```
119 Объявляет — bool bDidPurgeObjects = false;
122 Цикл — for (auto It = Objects.CreateIterator(); It; ++It)
124   Объявляет — const TWeakObjectPtr<UObject>& Object = *It;
125   Если (Object.IsStale())
127     Записывает в bDidPurgeObjects значение true
128     Вызывает It.RemoveCurrent()
132 Возвращает bDidPurgeObjects
```

<a id="sym-1078908"></a>

## FObjectPropertyNode::Finalize

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 136 · function

```
void FObjectPropertyNode::Finalize()
```

AST · строки 136–147

```
139 Объявляет — UClass* OldBase = GetObjectBaseClass();
142 Вызывает SetBestBaseClass()
143 Если (BaseClass.IsValid() && BaseClass->HasAnyClassFlags(CLASS_CollapseCategories) )
145   Вызывает SetNodeFlags(EPropertyNodeFlags::ShowCategories, false )
```

<a id="sym-1078909"></a>

## FObjectPropertyNode::GetAllStructures

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 149 · function

```
TArray<UStruct * > FObjectPropertyNode::GetAllStructures()
```

AST · строки 149–165

```
151 Объявляет — TArray<UStruct*> RetVal;
152 Вызывает RetVal.Reserve(SparseClassDataInstances.Num() + 1)
153 Если (UStruct* BaseStruct = GetBaseStructure())
155   Вызывает RetVal.Add(BaseStruct)
158 Перебор — for (const auto& ClassSparseDataPair : SparseClassDataInstances)
160   Объявляет — const TTuple<UScriptStruct*, void*>& SparseInstance = ClassSparseDataPair.Value;
161   Вызывает RetVal.AddUnique(SparseInstance.Key)
164 Возвращает RetVal
```

<a id="sym-1078910"></a>

## FObjectPropertyNode::GetAllStructures

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 167 · function

```
TArray<const UStruct * > FObjectPropertyNode::GetAllStructures() const
```

AST · строки 167–182

```
169 Объявляет — TArray<const UStruct*> RetVal;
170 Вызывает RetVal.Reserve(SparseClassDataInstances.Num() + 1)
171 Если (const UStruct* BaseStruct = GetBaseStructure())
173   Вызывает RetVal.Add(BaseStruct)
176 Перебор — for (const auto& ClassSparseDataPair : SparseClassDataInstances)
178   Объявляет — const TTuple<UScriptStruct*, void*>& SparseInstance = ClassSparseDataPair.Value;
179   Вызывает RetVal.AddUnique(SparseInstance.Key)
181 Возвращает RetVal
```

<a id="sym-1078911"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 185 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(int32,FGetNumDelegate,const void *)
```

Явное объявление · строки 185–185

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FGetNumDelegate,const void *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1078912"></a>

## FObjectPropertyNode::GetReadAddressUncached

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 187 · function

```
bool FObjectPropertyNode::GetReadAddressUncached(const FPropertyNode & InNode,bool InRequiresSingleSelection,FReadAddressListData * OutAddresses,bool bComparePropertyContents,bool bObjectForceCompare,bool bArrayPropertiesCanDifferInSize) const
```

AST · строки 187–417

```
195 Если ( !GetNumObjects())
197   Возвращает false
200 Объявляет — const FProperty* InItemProperty = InNode.GetProperty();
202 Если ( !InItemProperty )
204   Возвращает false
207 Объявляет — UStruct* OwnerStruct = InItemProperty->GetOwnerStruct();
208 Если (!OwnerStruct || OwnerStruct->IsStructTrashed())
211   Возвращает false
215 Если ( InRequiresSingleSelection && GetNumObjects() > 1)
218   Возвращает false
222 Объявляет — bool bAllTheSame = true;
229 Объявляет — FArrayProperty* ArrayOuter = InItemProperty->GetOwner<FArrayProperty>();
230 Объявляет — FSetProperty* SetOuter = InItemProperty->GetOwner<FSetProperty>();
231 Объявляет — FMapProperty* MapOuter = InItemProperty->GetOwner<FMapProperty>();
233 Если ( ArrayOuter || SetOuter || MapOuter)
235   Объявляет — const FPropertyNode* ParentPropertyNode = InNode.GetParentNode();
236   Вызывает check(ParentPropertyNode)
237   Объявляет — const UObject* TempObject = GetUObject(0);
238   Если ( TempObject )
240     Объявляет — uint8* BaseAddr = ParentPropertyNode->GetValueBaseAddressFromObject(TempObject);
241     Если ( BaseAddr )
243       Если ( ArrayOuter )
245         Объявляет — FScriptArrayHelper ArrayHelper(ArrayOuter, BaseAddr);
246         Объявляет — const int32 Num = ArrayHelper.Num();
247         Цикл — for (int32 ObjIndex = 1; ObjIndex < GetNumObjects(); ++ObjIndex)
249           Записывает в TempObject значение GetUObject(ObjIndex)
250           Записывает в BaseAddr значение ParentPropertyNode->GetValueBaseAddressFromObject(TempObject)
252           Записывает в ArrayHelper значение FScriptArrayHelper(ArrayOuter, BaseAddr)
253           Если (BaseAddr && Num != ArrayHelper.Num())
255             Записывает в bAllTheSame значение false
259       Иначе
259         Если ( SetOuter )
261           Объявляет — const int32 Num = FScriptSetHelper::Num(BaseAddr);
262           Цикл — for (int32 ObjIndex = 1; ObjIndex < GetNumObjects(); ++ObjIndex)
264             Записывает в TempObject значение GetUObject(ObjIndex)
265             Записывает в BaseAddr значение ParentPropertyNode->GetValueBaseAddressFromObject(TempObject)
267             Если (BaseAddr && Num != FScriptSetHelper::Num(BaseAddr))
269               Записывает в bAllTheSame значение false
273         Иначе
273           Если ( MapOuter )
275             Объявляет — FScriptMapHelper MapHelper(MapOuter, BaseAddr);
276             Объявляет — const int32 Num = MapHelper.Num();
277             Цикл — for (int32 ObjIndex = 1; ObjIndex < GetNumObjects(); ++ObjIndex)
279               Записывает в TempObject значение GetUObject(ObjIndex)
280               Записывает в BaseAddr значение ParentPropertyNode->GetValueBaseAddressFromObject(TempObject)
282               Если (BaseAddr)
284                 Записывает в MapHelper значение FScriptMapHelper(MapOuter, BaseAddr)
285                 Если (Num != MapHelper.Num())
287                   Записывает в bAllTheSame значение false
296 Объявляет — uint8* BaseAddr = InNode.GetValueBaseAddressFromObject(GetUObject(0));
297 Если (BaseAddr)
302   Объявляет — const FArrayProperty* ArrayProp = CastField<FArrayProperty>(InItemProperty);
303   Объявляет — const FSetProperty* SetProp = CastField<FSetProperty>(InItemProperty);
304   Объявляет — const FMapProperty* MapProp = CastField<FMapProperty>(InItemProperty);
306   Если (ArrayProp || SetProp || MapProp)
310     Если (!bArrayPropertiesCanDifferInSize)
312       Объявляет — const UObject* TempObject = GetUObject(0);
314       Если (ArrayProp)
316         Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, BaseAddr);
317         Объявляет — int32 const Num = ArrayHelper.Num();
318         Цикл — for (int32 ObjIndex = 1; ObjIndex < GetNumObjects(); ObjIndex++)
320           Записывает в TempObject значение GetUObject(ObjIndex)
321           Если (TempObject)
323             Записывает в ArrayHelper значение FScriptArrayHelper(ArrayProp, InNode.GetValueBaseAddressFromObject(TempObject))
324             Если (Num != ArrayHelper.Num())
326               Записывает в bAllTheSame значение false
331       Иначе
331         Если (SetProp)
333           Объявляет — int32 const Num = FScriptSetHelper::Num(BaseAddr);
334           Цикл — for (int32 ObjIndex = 1; ObjIndex < GetNumObjects(); ++ObjIndex)
336             Записывает в TempObject значение GetUObject(ObjIndex)
337             Если (TempObject && Num != FScriptSetHelper::Num(InNode.GetValueBaseAddressFromObject(TempObject)))
339               Записывает в bAllTheSame значение false
343         Иначе
343           Если (MapProp)
345             Объявляет — FScriptMapHelper MapHelper(MapProp, BaseAddr);
346             Объявляет — int32 const Num = MapHelper.Num();
347             Цикл — for (int32 ObjIndex = 1; ObjIndex < GetNumObjects(); ++ObjIndex)
349               Записывает в TempObject значение GetUObject(ObjIndex)
350               Если (TempObject)
352                 Записывает в MapHelper значение FScriptMapHelper(MapProp, InNode.GetValueBaseAddressFromObject(TempObject))
353                 Если (Num != MapHelper.Num())
355                   Записывает в bAllTheSame значение false
362   Иначе
364     Если ( bComparePropertyContents || !CastField<FObjectPropertyBase>(InItemProperty) || bObjectForceCompare )
367       Цикл — for( int32 ObjIndex = 1 ; ObjIndex < GetNumObjects() ; ObjIndex++ )
369         Если (!InItemProperty->Identical(BaseAddr, InNode.GetValueBaseAddressFromObject(GetUObject(ObjIndex))))
371           Записывает в bAllTheSame значение false
372           Выходит из ближайшего цикла или switch — break;
376     Иначе
378       Если (CastField<FObjectPropertyBase>(InItemProperty))
385         Объявляет — UObject* BaseObj = CastField<FObjectPropertyBase>(InItemProperty)->GetObjectPropertyValue(BaseAddr);
387         Цикл — for (int32 ObjIndex = 1; ObjIndex < GetNumObjects(); ObjIndex++)
389           Объявляет — UObject* CurObj = CastField<FObjectPropertyBase>(InItemProperty)->GetObjectPropertyValue(InNode.GetValueBaseAddressFromObject(GetUObject(ObjIndex)));
390           Если ( ( !BaseObj && CurObj ) // BaseObj is NULL, but this InItemProperty is non-NULL! || ( BaseObj && !CurObj ) )
393             Записывает в bAllTheSame значение false
394             Выходит из ближайшего цикла или switch — break;
403 Если (OutAddresses != nullptr)
405   Цикл — for (int32 ObjIndex = 0; ObjIndex < GetNumObjects(); ++ObjIndex)
407     Объявляет — const UObject* TempObject = GetUObject(ObjIndex);
408     Если (TempObject)
410       Вызывает OutAddresses->Add(TempObject, InNode.GetValueBaseAddressFromObject(TempObject))
416 Возвращает bAllTheSame
```

<a id="sym-1078913"></a>

## FObjectPropertyNode::GetReadAddressUncached

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 424 · function

```
bool FObjectPropertyNode::GetReadAddressUncached(const FPropertyNode & InNode,FReadAddressListData & OutAddresses) const
```

AST · строки 424–452

```
427 Если ( !GetNumObjects())
429   Возвращает false
432 Объявляет — const FProperty* InItemProperty = InNode.GetProperty();
434 Если ( !InItemProperty )
436   Возвращает false
441 Цикл — for (int32 ObjIndex = 0 ; ObjIndex < GetNumObjects() ; ++ObjIndex)
443   Объявляет — const UObject* TempObject = GetUObject(ObjIndex);
444   Если (TempObject != nullptr)
446     Вызывает OutAddresses.Add(TempObject, InNode.GetValueBaseAddressFromObject(TempObject))
451 Возвращает true
```

<a id="sym-1078914"></a>

## FObjectPropertyNode::GetValueBaseAddress

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 454 · function

```
uint8 * FObjectPropertyNode::GetValueBaseAddress(uint8 * StartAddress,bool bIsSparseData,bool bIsStruct) const
```

AST · строки 454–468

```
456 Объявляет — uint8* Result = StartAddress;
458 Объявляет — UClass* ClassObject;
459 Если (!bIsSparseData)
461   Если ( (ClassObject=Cast<UClass>((UObject*)Result)) != NULL )
463     Записывает в Result значение (uint8*)ClassObject->GetDefaultObject()
467 Возвращает Result
```

<a id="sym-1078915"></a>

## FObjectPropertyNode::InitBeforeNodeFlags

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 471 · function

```
void FObjectPropertyNode::InitBeforeNodeFlags()
```

AST · строки 471–500

```
474 Записывает в StoredProperty значение Property
475 Записывает в Property значение NULL
477 Если (HasNodeFlags(EPropertyNodeFlags::ResolveInstanceDataObjects))
480   Цикл — for (int32 Index = 0, End = Objects.Num(); Index < End; ++Index)
482     Объявляет — TWeakObjectPtr<UObject> Object = Objects[Index];
483     Объявляет — TStrongObjectPtr<UObject> Pinned = Object.Pin();
484     Если (Pinned)
486       Если (HasNodeFlags(EPropertyNodeFlags::ResolveInstanceDataObjects))
488         Объявляет — UE::FPropertyBagRepository& Repository = UE::FPropertyBagRepository::Get();
490         Если (UObject* Found = Repository.FindInstanceDataObject(Pinned.Get()))
492           Записывает в Objects[Index] значение Found
499 Вызывает Finalize()
```

<a id="sym-1078916"></a>

## FObjectPropertyNode::InitChildNodes

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 502 · function

```
void FObjectPropertyNode::InitChildNodes()
```

Передаёт управление InternalInitChildNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает InternalInitChildNodes()
```

<a id="sym-1078917"></a>

## FindChildCategory

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 507 · function

```
TSharedPtr<FPropertyNode> FindChildCategory(TSharedPtr<FPropertyNode> ParentNode,FName CategoryName)
```

AST · строки 507–522

```
509 Цикл — for( int32 CurNodeIndex = 0; CurNodeIndex < ParentNode->GetNumChildNodes(); ++CurNodeIndex )
511   Объявляет — TSharedPtr<FPropertyNode>& ChildNode = ParentNode->GetChildNode(CurNodeIndex);
512   Вызывает check( ChildNode.IsValid() )
515   Объявляет — FCategoryPropertyNode* ChildCategoryNode = ChildNode->AsCategoryNode();
516   Если ( ChildCategoryNode != nullptr && ChildCategoryNode->GetCategoryName() == CategoryName )
518     Возвращает ChildNode
521 Возвращает nullptr
```

<a id="sym-1078918"></a>

## FObjectPropertyNode::GetCategoryProperties

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 524 · function

```
void FObjectPropertyNode::GetCategoryProperties(const TSet<UClass * > & ClassesToConsider,const FProperty * CurrentProperty,bool bShouldShowDisableEditOnInstance,bool bShouldShowHiddenProperties,TSet<FName> & CategoriesFromProperties,TArray<FName> & SortedCategories,int32 & NonBlueprintCategoryIndex)
```

AST · строки 524–586

```
527 Объявляет — static const FName Name_bShowOnlyWhenTrue("bShowOnlyWhenTrue");
528 Объявляет — static const FName Name_ShowOnlyInnerProperties("ShowOnlyInnerProperties");
530 Объявляет — FName CategoryName = FObjectEditorUtils::GetCategoryFName(CurrentProperty);
532 Перебор — for (UClass* Class : ClassesToConsider)
534   Если (FEditorCategoryUtils::IsCategoryHiddenFromClass(Class, CategoryName.ToString()))
536     Вызывает HiddenCategories.Add(CategoryName)
537     Выходит из ближайшего цикла или switch — break;
541 Объявляет — bool bMetaDataAllowVisible = true;
542 Объявляет — const FString& ShowOnlyWhenTrueString = CurrentProperty->GetMetaData(Name_bShowOnlyWhenTrue);
543 Если (ShowOnlyWhenTrueString.Len())
546   Вызывает GConfig->GetBool(TEXT("UnrealEd.PropertyFilters"), *ShowOnlyWhenTrueString, bMetaDataAllowVisible, GEditorPerProjectIni)
549 Если (bMetaDataAllowVisible)
551   Если (PropertyEditorHelpers::ShouldBeVisible(*this, CurrentProperty) && !HiddenCategories.Contains(CategoryName))
553     Объявляет — bool bIsAlreadyInSet;
554     Вызывает CategoriesFromProperties.Add(CategoryName, &bIsAlreadyInSet)
555     Если (!bIsAlreadyInSet)
562       Объявляет — const bool bShowAsBlueprintVar = !CurrentProperty->HasAnyPropertyFlags(CPF_Parm) && CurrentProperty->HasAllPropertyFlags(CPF_BlueprintVisible);
563       Если (bShowAsBlueprintVar)
565         Вызывает SortedCategories.Insert(CategoryName, NonBlueprintCategoryIndex++)
567       Иначе
569         Вызывает SortedCategories.Add(CategoryName)
575 Если (CurrentProperty->HasMetaData(Name_ShowOnlyInnerProperties))
577   Объявляет — const FStructProperty* StructProperty = CastField<const FStructProperty>(CurrentProperty);
578   Если (StructProperty)
580     Цикл — for (TFieldIterator<FProperty> It(StructProperty->Struct); It; ++It)
582       Вызывает GetCategoryProperties(ClassesToConsider, *It, bShouldShowDisableEditOnInstance, bShouldShowHiddenProperties, CategoriesFromProperties, SortedCategories, NonBlueprintCategoryIndex)
```

<a id="sym-1078919"></a>

## SortCategoriesByUserDefinedOrder

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 590 · function

```
void SortCategoriesByUserDefinedOrder(TArray<FName> & SortedCategories,const TSet<UClass * > & ClassesToConsider)
```

AST · строки 590–638

```
593 Объявляет — TMap<FString, int32> DisplayTextSortOrders;
595 Перебор — for (UClass* Class : ClassesToConsider)
597   Если (UBlueprint* BP = Cast<UBlueprint>(Class->ClassGeneratedBy))
599     Перебор — for (const FName& DisplayTextCategory : BP->CategorySorting)
602       Объявляет — const int32 SortOrder = DisplayTextSortOrders.Num();
603       Вызывает DisplayTextSortOrders.FindOrAdd(DisplayTextCategory.ToString(), SortOrder)
607   Объявляет — TArray<FString> ClassPrioritizeCategories;
608   Вызывает Class->GetPrioritizeCategories(ClassPrioritizeCategories)
609   Перебор — for (const FString& MetaCategory : ClassPrioritizeCategories)
612     Объявляет — const FString DisplayTextCategory = FEditorCategoryUtils::GetCategoryDisplayString(MetaCategory);
613     Объявляет — const int32 SortOrder = DisplayTextSortOrders.Num();
614     Вызывает DisplayTextSortOrders.FindOrAdd(DisplayTextCategory, SortOrder)
619 Вызывает Algo::StableSort(SortedCategories, [&DisplayTextSortOrders](const FName& CategoryA, const FName& CategoryB) { const FString DisplayTextCategoryA = FEditorCategoryUtils::GetCategoryDisplayString(CategoryA.ToString()); const FString DisplayTextCategoryB = FEditorCategoryUtils::GetCategoryDisplayString(CategoryB.ToString()); const int32* SortOrderA = DisplayTextSortOrders.Find(DisplayTextCategoryA); const int32* SortOrderB = DisplayTextSortOrders.Find(DisplayTextCategoryB); if (SortOrderA) { if (SortOrderB) { return *SortOrderA < *SortOrderB; // Sort by user-defined order. } else { return true; // Move undefined items to the bottom. } } return false; // Move undefined items to the bottom and keep their order. })
```

<a id="sym-1078920"></a>

## SortCategoriesByUserDefinedOrder::__anon93eba5530102

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 620 · function

```
SortCategoriesByUserDefinedOrder::__anon93eba5530102(const FName& CategoryA, const FName& CategoryB)
```

Лямбда AST · строки 620–637

```
619 Захват лямбды — [&DisplayTextSortOrders]
621 Объявляет — const FString DisplayTextCategoryA = FEditorCategoryUtils::GetCategoryDisplayString(CategoryA.ToString());
622 Объявляет — const FString DisplayTextCategoryB = FEditorCategoryUtils::GetCategoryDisplayString(CategoryB.ToString());
623 Объявляет — const int32* SortOrderA = DisplayTextSortOrders.Find(DisplayTextCategoryA);
624 Объявляет — const int32* SortOrderB = DisplayTextSortOrders.Find(DisplayTextCategoryB);
625 Если (SortOrderA)
627   Если (SortOrderB)
629     Возвращает *SortOrderA < *SortOrderB
631   Иначе
633     Возвращает true
636 Возвращает false
```

<a id="sym-1078921"></a>

## FObjectPropertyNode::InternalInitChildNodes

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 642 · function

```
void FObjectPropertyNode::InternalInitChildNodes(FName SinglePropertyName)
```

AST · строки 642–814

```
644 Вызывает HiddenCategories.Reset()
645 Вызывает SparseClassDataInstances.Reset()
649 Объявляет — TSet<UClass*> ClassesToConsider;
650 Цикл — for( int32 i = 0; i < GetNumObjects(); ++i )
652   Объявляет — UObject* TempObject = GetUObject( i );
653   Если ( TempObject )
655     Вызывает ClassesToConsider.Add( TempObject->GetClass() )
660 Объявляет — TArray<FName> SortedCategories;
662 Объявляет — const bool bShouldShowHiddenProperties = !!HasNodeFlags(EPropertyNodeFlags::ShouldShowHiddenProperties);
663 Объявляет — const bool bShouldShowDisableEditOnInstance = !!HasNodeFlags(EPropertyNodeFlags::ShouldShowDisableEditOnInstance);
664 Объявляет — const bool bResolveInstanceDataObjects = !!HasNodeFlags(EPropertyNodeFlags::ResolveInstanceDataObjects);
666 Если (UClass* ResolvedBaseClass = BaseClass.Get())
668   Объявляет — TSet<FName> CategoriesFromProperties;
669   Объявляет — int32 NonBlueprintCategoryIndex = 0;
670   Цикл — for (TFieldIterator<FProperty> It(ResolvedBaseClass); It; ++It)
672     Вызывает GetCategoryProperties(ClassesToConsider, *It, bShouldShowDisableEditOnInstance, bShouldShowHiddenProperties, CategoriesFromProperties, SortedCategories, NonBlueprintCategoryIndex)
675   Если (UScriptStruct* SparseClassDataStruct = ResolvedBaseClass->GetSparseClassDataStruct())
677     Вызывает SparseClassDataInstances.Add(ResolvedBaseClass, TTuple<UScriptStruct*, void*>(SparseClassDataStruct, ResolvedBaseClass->GetOrCreateSparseClassData()))
679     Цикл — for (TFieldIterator<FProperty> It(SparseClassDataStruct); It; ++It)
681       Вызывает GetCategoryProperties(ClassesToConsider, *It, bShouldShowDisableEditOnInstance, bShouldShowHiddenProperties, CategoriesFromProperties, SortedCategories, NonBlueprintCategoryIndex)
685   Ветка препроцессора — #if WITH_EDITORONLY_DATA
686     Вызывает SortCategoriesByUserDefinedOrder(SortedCategories, ClassesToConsider)
695 Если ( HasNodeFlags(EPropertyNodeFlags::ShowCategories) )
697   Объявляет — FString CategoryDelimiterString;
698   Вызывает CategoryDelimiterString.AppendChar( FPropertyNodeConstants::CategoryDelimiterChar )
700   Объявляет — TArray< FPropertyNode* > ParentNodesToSort;
702   Перебор — for( const FName& FullCategoryPath : SortedCategories )
705     Объявляет — TArray< FString > FullCategoryPathStrings;
706     Вызывает FullCategoryPath.ToString().ParseIntoArray( FullCategoryPathStrings, *CategoryDelimiterString, true )
708     Объявляет — TSharedPtr<FPropertyNode> ParentLevelNode = SharedThis(this);
709     Объявляет — FString CurCategoryPathString;
710     Цикл — for( int32 PathLevelIndex = 0; PathLevelIndex < FullCategoryPathStrings.Num(); ++PathLevelIndex )
713       Если ( CurCategoryPathString.Len() != 0 )
715         Обновляет CurCategoryPathString операцией += с FPropertyNodeConstants::CategoryDelimiterChar
717       Обновляет CurCategoryPathString операцией += с FullCategoryPathStrings[ PathLevelIndex ]
718       Объявляет — const FName CategoryName( *CurCategoryPathString );
721       Объявляет — TSharedPtr<FPropertyNode> FoundCategory = FindChildCategory( ParentLevelNode, CategoryName );
724       Если ( !FoundCategory.IsValid() )
727         Объявляет — TSharedPtr<FCategoryPropertyNode> NewCategoryNode( new FCategoryPropertyNode );
729         Вызывает NewCategoryNode->SetCategoryName( CategoryName )
731         Объявляет — FPropertyNodeInitParams InitParams;
732         Записывает в InitParams.ParentNode значение ParentLevelNode
733         Записывает в InitParams.Property значение NULL
734         Записывает в InitParams.ArrayOffset значение 0
735         Записывает в InitParams.ArrayIndex значение INDEX_NONE
736         Записывает в InitParams.bAllowChildren значение true
737         Записывает в InitParams.bForceHiddenPropertyVisibility значение bShouldShowHiddenProperties
738         Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение bShouldShowDisableEditOnInstance
740         Вызывает NewCategoryNode->InitNode( InitParams )
743         Если (BaseClass->IsAutoExpandCategory(*CategoryName.ToString()) && !BaseClass->IsAutoCollapseCategory(*CategoryName.ToString()))
746           Вызывает NewCategoryNode->SetNodeFlags(EPropertyNodeFlags::Expanded, true)
752         Вызывает ParentLevelNode->AddChildNode(NewCategoryNode)
753         Вызывает ParentNodesToSort.AddUnique( ParentLevelNode.Get() )
757         Записывает в ParentLevelNode значение NewCategoryNode
759       Иначе
761         Записывает в ParentLevelNode значение FoundCategory
766 Иначе
768   Объявляет — TArray<FProperty*> SortedProperties;
771   Цикл — for( TFieldIterator<FProperty> It(BaseClass.Get()); It; ++It )
773     Объявляет — FProperty* CurProp = *It;
776     Если ((SinglePropertyName == NAME_None && PropertyEditorHelpers::ShouldBeVisible(*this, CurProp)) || CurProp->GetFName() == SinglePropertyName)
778       Вызывает SortedProperties.Add(CurProp)
780       Если ( SinglePropertyName != NAME_None )
783         Выходит из ближайшего цикла или switch — break;
789   Если (SortedProperties.Num() > 1)
791     Вызывает PropertyEditorHelpers::OrderPropertiesFromMetadata(SortedProperties)
795   Перебор — for (FProperty* CurProp : SortedProperties)
797     Объявляет — TSharedPtr<FItemPropertyNode> NewItemNode( new FItemPropertyNode );
799     Объявляет — FPropertyNodeInitParams InitParams;
800     Записывает в InitParams.ParentNode значение SharedThis(this)
801     Записывает в InitParams.Property значение CurProp
802     Записывает в InitParams.ArrayOffset значение 0
803     Записывает в InitParams.ArrayIndex значение INDEX_NONE
804     Записывает в InitParams.bAllowChildren значение SinglePropertyName == NAME_None
805     Записывает в InitParams.bForceHiddenPropertyVisibility значение bShouldShowHiddenProperties
806     Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение bShouldShowDisableEditOnInstance
808     Вызывает NewItemNode->InitNode( InitParams )
810     Вызывает AddChildNode(NewItemNode)
```

<a id="sym-1078922"></a>

## FObjectPropertyNode::GenerateSingleChild

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 817 · function

```
TSharedPtr<FPropertyNode> FObjectPropertyNode::GenerateSingleChild(FName ChildPropertyName)
```

AST · строки 817–836

```
819 Объявляет — bool bDestroySelf = false;
820 Вызывает DestroyTree(bDestroySelf)
823 Вызывает SetNodeFlags( EPropertyNodeFlags::ShowCategories, false )
825 Вызывает InternalInitChildNodes( ChildPropertyName )
827 Если ( ChildNodes.Num() > 0 )
830   Вызывает check( ChildNodes.Num() == 1)
832   Возвращает ChildNodes[0]
835 Возвращает nullptr
```

<a id="sym-1078923"></a>

## FObjectPropertyNode::IsSparseDataStruct

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 838 · function

```
bool FObjectPropertyNode::IsSparseDataStruct(const UScriptStruct * Struct) const
```

AST · строки 838–850

```
840 Перебор — for (const auto& Instance : SparseClassDataInstances)
842   Объявляет — const TTuple<UScriptStruct*, void*>& SparseData = Instance.Value;
843   Если (SparseData.Key == Struct)
845     Возвращает true
849 Возвращает false
```

<a id="sym-1078924"></a>

## FObjectPropertyNode::GetQualifiedName

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 855 · function

```
bool FObjectPropertyNode::GetQualifiedName(FString & PathPlusIndex,bool bWithArrayIndex,const FPropertyNode * StopParent,bool bIgnoreCategories) const
```

AST · строки 855–873

```
857 Объявляет — bool bAddedAnything = false;
858 Объявляет — const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
859 Если (ParentNode && StopParent != ParentNode.Get())
861   Записывает в bAddedAnything значение ParentNode->GetQualifiedName(PathPlusIndex, bWithArrayIndex, StopParent, bIgnoreCategories)
864 Если (bAddedAnything)
866   Обновляет PathPlusIndex операцией += с TEXT(".")
869 Обновляет PathPlusIndex операцией += с TEXT("Object")
870 Записывает в bAddedAnything значение true
872 Возвращает bAddedAnything
```

<a id="sym-1078925"></a>

## FObjectPropertyNode::SetBestBaseClass

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.cpp, строка 877 · function

```
void FObjectPropertyNode::SetBestBaseClass()
```

AST · строки 877–908

```
879 Записывает в BaseClass значение NULL
881 Цикл — for( int32 x = 0 ; x < Objects.Num() ; ++x )
883   Объявляет — UObject* Obj = Objects[x].Get();
885   Если ( Obj )
887     Объявляет — UClass* ObjClass = Cast<UClass>(Obj);
888     Если (ObjClass == NULL)
890       Записывает в ObjClass значение Obj->GetClass()
892     Вызывает check( ObjClass )
895     Если ( BaseClass == NULL )
897       Записывает в BaseClass значение ObjClass
902     Цикл с условием — while( !ObjClass->IsChildOf( BaseClass.Get() ) )
904       Записывает в BaseClass значение BaseClass->GetSuperClass()
```

<a id="sym-1078926"></a>

## FObjectPropertyNode::FObjectPropertyNode

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 21 · prototype

```
FObjectPropertyNode::FObjectPropertyNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1078927"></a>

## FObjectPropertyNode::~FObjectPropertyNode

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 22 · prototype

```
FObjectPropertyNode::~FObjectPropertyNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1078928"></a>

## FObjectPropertyNode::AsObjectNode

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 25 · function

```
FObjectPropertyNode * FObjectPropertyNode::AsObjectNode()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 25–25

```
25 Возвращает this
```

<a id="sym-1078929"></a>

## FObjectPropertyNode::AsObjectNode

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 26 · function

```
const FObjectPropertyNode * FObjectPropertyNode::AsObjectNode() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 26–26

```
26 Возвращает this
```

<a id="sym-1078930"></a>

## FObjectPropertyNode::GetReadAddressUncached

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 27 · prototype

```
bool FObjectPropertyNode::GetReadAddressUncached(const FPropertyNode & InNode,bool InRequiresSingleSelection,FReadAddressListData * OutAddresses,bool bComparePropertyContents=true,bool bObjectForceCompare=false,bool bArrayPropertiesCanDifferInSize=false) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078912)

<a id="sym-1078931"></a>

## FObjectPropertyNode::GetReadAddressUncached

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 28 · prototype

```
bool FObjectPropertyNode::GetReadAddressUncached(const FPropertyNode & InNode,FReadAddressListData & OutAddresses) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078913)

<a id="sym-1078932"></a>

## FObjectPropertyNode::GetUObject

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 34 · prototype

```
UObject * FObjectPropertyNode::GetUObject(int32 InIndex)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078897)

Комментарий исходника

```
Returns the UObject at index "n" of the Objects Array
@param InIndex - index to read out of the array
```

<a id="sym-1078933"></a>

## FObjectPropertyNode::GetUObject

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 35 · prototype

```
const UObject * FObjectPropertyNode::GetUObject(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078898)

<a id="sym-1078934"></a>

## FObjectPropertyNode::GetUPackage

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 41 · prototype

```
UPackage * FObjectPropertyNode::GetUPackage(int32 InIndex)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078899)

Комментарий исходника

```
Returns the UPackage at index "n" of the Objects Array
@param InIndex - index to read out of the array
```

<a id="sym-1078935"></a>

## FObjectPropertyNode::GetUPackage

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 42 · prototype

```
const UPackage * FObjectPropertyNode::GetUPackage(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078900)

<a id="sym-1078936"></a>

## FObjectPropertyNode::GetNumObjects

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 45 · function

```
int32 FObjectPropertyNode::GetNumObjects() const
```

Возвращает результат Objects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает Objects.Num()
```

<a id="sym-1078937"></a>

## FObjectPropertyNode::AddObject

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 50 · prototype

```
void FObjectPropertyNode::AddObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078901)

Комментарий исходника

```
Adds a new object to the list.
```

<a id="sym-1078938"></a>

## FObjectPropertyNode::AddObjects

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 53 · prototype

```
void FObjectPropertyNode::AddObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078902)

Комментарий исходника

```
Adds new objects to the list.
```

<a id="sym-1078939"></a>

## FObjectPropertyNode::RemoveObject

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 58 · prototype

```
void FObjectPropertyNode::RemoveObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078903)

Комментарий исходника

```
Removes an object from the list.
```

<a id="sym-1078940"></a>

## FObjectPropertyNode::RemoveAllObjects

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 62 · prototype

```
void FObjectPropertyNode::RemoveAllObjects()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078904)

Комментарий исходника

```
Removes all objects from the list.
```

<a id="sym-1078941"></a>

## FObjectPropertyNode::SetObjectPackageOverrides

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 65 · prototype

```
void FObjectPropertyNode::SetObjectPackageOverrides(const TMap<TWeakObjectPtr<UObject>,TWeakObjectPtr<UPackage>> & InMapping)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078905)

Комментарий исходника

```
Set overrides that should be used when looking for packages that contain the given object
```

<a id="sym-1078942"></a>

## FObjectPropertyNode::ClearObjectPackageOverrides

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 67 · prototype

```
void FObjectPropertyNode::ClearObjectPackageOverrides()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078906)

Комментарий исходника

```
Clear overrides that should be used when looking for packages that contain the given object
```

<a id="sym-1078943"></a>

## FObjectPropertyNode::PurgeKilledObjects

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 73 · prototype

```
bool FObjectPropertyNode::PurgeKilledObjects()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078907)

Комментарий исходника

```
Purges any objects marked pending kill from the object list
@return True if any objects were purged, or false otherwise
```

<a id="sym-1078944"></a>

## FObjectPropertyNode::Finalize

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 76 · prototype

```
void FObjectPropertyNode::Finalize()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078908)

Комментарий исходника

```
Called when the object list is finalized, Finalize() finishes the property window setup.
```

<a id="sym-1078945"></a>

## FObjectPropertyNode::GetObjectBaseClass

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 79 · function

```
UClass * FObjectPropertyNode::GetObjectBaseClass()
```

AST · строки 79–79

```
79 Возвращает BaseClass.IsValid() ? BaseClass.Get() : nullptr
```

<a id="sym-1078946"></a>

## FObjectPropertyNode::GetObjectBaseClass

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 81 · function

```
const UClass * FObjectPropertyNode::GetObjectBaseClass() const
```

AST · строки 81–81

```
81 Возвращает BaseClass.IsValid() ? BaseClass.Get() : nullptr
```

<a id="sym-1078947"></a>

## FObjectPropertyNode::GetBaseStructure

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 85 · function

```
UStruct * FObjectPropertyNode::GetBaseStructure()
```

Возвращает результат GetObjectBaseClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает GetObjectBaseClass()
```

<a id="sym-1078948"></a>

## FObjectPropertyNode::GetBaseStructure

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 86 · function

```
const UStruct * FObjectPropertyNode::GetBaseStructure() const
```

Возвращает результат GetObjectBaseClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает GetObjectBaseClass()
```

<a id="sym-1078949"></a>

## FObjectPropertyNode::GetAllStructures

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 88 · prototype

```
TArray<UStruct * > FObjectPropertyNode::GetAllStructures()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078909)

<a id="sym-1078950"></a>

## FObjectPropertyNode::GetAllStructures

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 89 · prototype

```
TArray<const UStruct * > FObjectPropertyNode::GetAllStructures() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078910)

<a id="sym-1078951"></a>

## FObjectPropertyNode::GetInstancesNum

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 91 · function

```
int32 FObjectPropertyNode::GetInstancesNum() const
```

Возвращает результат GetNumObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает GetNumObjects()
```

<a id="sym-1078952"></a>

## FObjectPropertyNode::GetMemoryOfInstance

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 92 · function

```
uint8 * FObjectPropertyNode::GetMemoryOfInstance(int32 Index) const
```

AST · строки 92–95

```
94 Возвращает (uint8*)GetUObject(Index)
```

<a id="sym-1078953"></a>

## FObjectPropertyNode::GetValuePtrOfInstance

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 96 · function

```
uint8 * FObjectPropertyNode::GetValuePtrOfInstance(int32 Index,const FProperty * InProperty,const FPropertyNode * InParentNode) const
```

AST · строки 96–116

```
98 Если (InParentNode == nullptr || InProperty == nullptr)
100   Возвращает nullptr
103 Объявляет — const UObject* Obj = GetUObject(Index);
104 Если (Obj == nullptr)
106   Возвращает nullptr
109 Объявляет — uint8* ParentPtr = InParentNode->GetValueAddressFromObject(Obj);
110 Если (ParentPtr == nullptr)
112   Возвращает nullptr
115 Возвращает InProperty->ContainerPtrToValuePtr<uint8>(ParentPtr)
```

<a id="sym-1078954"></a>

## FObjectPropertyNode::GetInstanceAsUObject

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 117 · function

```
TWeakObjectPtr<UObject> FObjectPropertyNode::GetInstanceAsUObject(int32 Index) const
```

AST · строки 117–121

```
119 Вызывает check(Objects.IsValidIndex(Index))
120 Возвращает Objects[Index]
```

<a id="sym-1078955"></a>

## FObjectPropertyNode::GetPropertyType

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 122 · function

```
EPropertyType FObjectPropertyNode::GetPropertyType() const
```

AST · строки 122–122

```
122 Возвращает EPT_Object
```

<a id="sym-1078956"></a>

## FObjectPropertyNode::Disconnect

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 123 · function

```
void FObjectPropertyNode::Disconnect()
```

Передаёт управление RemoveAllObjects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает RemoveAllObjects()
```

<a id="sym-1078957"></a>

## FObjectPropertyNode::GetStoredProperty

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 130 · function

```
FProperty * FObjectPropertyNode::GetStoredProperty()
```

AST · строки 130–130

```
130 Возвращает StoredProperty.IsValid() ? StoredProperty.Get() : nullptr
```

<a id="sym-1078958"></a>

## FObjectPropertyNode::ObjectIterator

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 132 · function

```
TPropObjectIterator FObjectPropertyNode::ObjectIterator()
```

Возвращает результат TPropObjectIterator с аргументами  Objects . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает TPropObjectIterator( Objects )
```

<a id="sym-1078959"></a>

## FObjectPropertyNode::ObjectConstIterator

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 133 · function

```
TPropObjectConstIterator FObjectPropertyNode::ObjectConstIterator() const
```

Возвращает результат TPropObjectConstIterator с аргументами  Objects . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает TPropObjectConstIterator( Objects )
```

<a id="sym-1078960"></a>

## FObjectPropertyNode::GenerateSingleChild

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 137 · prototype

```
TSharedPtr<FPropertyNode> FObjectPropertyNode::GenerateSingleChild(FName ChildPropertyName)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078922)

Комментарий исходника

```
Generates a single child from the provided property name.  Any existing children are destroyed
```

<a id="sym-1078961"></a>

## FObjectPropertyNode::GetHiddenCategories

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 142 · function

```
const TSet<FName> & FObjectPropertyNode::GetHiddenCategories() const
```

Границы Ctags · строки 142–142

```
142 Возвращает HiddenCategories
```

<a id="sym-1078962"></a>

## FObjectPropertyNode::IsRootNode

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 144 · function

```
bool FObjectPropertyNode::IsRootNode() const
```

AST · строки 144–144

```
144 Возвращает ParentNodeWeakPtr.Pin() == nullptr
```

<a id="sym-1078963"></a>

## FObjectPropertyNode::IsSparseDataStruct

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 149 · prototype

```
bool FObjectPropertyNode::IsSparseDataStruct(const UScriptStruct * Struct) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078923)

Комментарий исходника

```
@return True if Struct is one of the sparse data structures used by this object
```

<a id="sym-1078964"></a>

## FObjectPropertyNode::InitBeforeNodeFlags

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 152 · prototype

```
void FObjectPropertyNode::InitBeforeNodeFlags()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078915)

Комментарий исходника

```
FPropertyNode interface
```

<a id="sym-1078965"></a>

## FObjectPropertyNode::InitChildNodes

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 153 · prototype

```
void FObjectPropertyNode::InitChildNodes()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078916)

<a id="sym-1078966"></a>

## FObjectPropertyNode::GetQualifiedName

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 154 · prototype

```
bool FObjectPropertyNode::GetQualifiedName(FString & PathPlusIndex,const bool bWithArrayIndex,const FPropertyNode * StopParent=nullptr,bool bIgnoreCategories=false) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078924)

<a id="sym-1078967"></a>

## FObjectPropertyNode::GetValueBaseAddress

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 155 · prototype

```
uint8 * FObjectPropertyNode::GetValueBaseAddress(uint8 * Base,bool bIsSparseData,bool bIsStruct) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078914)

<a id="sym-1078968"></a>

## FObjectPropertyNode::SetBestBaseClass

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 160 · prototype

```
void FObjectPropertyNode::SetBestBaseClass()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078925)

Комментарий исходника

```
Looks at the Objects array and creates the best base class.  Called by
Finalize(); that is, when the list of selected objects is being finalized.
```

<a id="sym-1078969"></a>

## FObjectPropertyNode::InternalInitChildNodes

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 168 · prototype

```
void FObjectPropertyNode::InternalInitChildNodes(FName SingleChildName=NAME_None)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078921)

Комментарий исходника

```
Creates child nodes

@param SingleChildName	The property name of a single child to create instead of all childen
```

<a id="sym-1078970"></a>

## FObjectPropertyNode::GetCategoryProperties

Source/Editor/PropertyEditor/Private/ObjectPropertyNode.h, строка 171 · prototype

```
void FObjectPropertyNode::GetCategoryProperties(const TSet<UClass * > & ClassesToConsider,const FProperty * CurrentProperty,bool bShouldShowDisableEditOnInstance,bool bShouldShowHiddenProperties,TSet<FName> & CategoriesFromProperties,TArray<FName> & SortedCategories,int32 & NonBlueprintCategoryIndex)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078918)

Комментарий исходника

```
If CurrentProperty should show up in the ClassesToConsider make sure its category is in SortedCategories and CategoriesFromProperties.
```

<a id="sym-1078971"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPropertyEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1078972"></a>

## UE::Private::GetMetaClass

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 40 · function

```
UClass * UE::Private::GetMetaClass(const FProperty * ForProperty)
```

AST · строки 40–58

```
42 Если (!ForProperty)
44   Возвращает nullptr
46 Иначе
46   Если (const FClassProperty* ClassProp = CastField<FClassProperty>(ForProperty))
48     Возвращает ToRawPtr(ClassProp->MetaClass)
50   Иначе
50     Если (const FSoftClassProperty* SoftClassProp = CastField<FSoftClassProperty>(ForProperty))
52       Возвращает ToRawPtr(SoftClassProp->MetaClass)
54     Иначе
56       Возвращает ToRawPtr(FEditorClassUtils::GetClassFromString(ForProperty->GetMetaData("MetaClass")))
```

<a id="sym-1078973"></a>

## FPropertyEditor::Create

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 63 · function

```
TSharedRef<FPropertyEditor> FPropertyEditor::Create(const TSharedRef<class FPropertyNode> & InPropertyNode,const TSharedRef<class IPropertyUtilities> & InPropertyUtilities)
```

AST · строки 63–66

```
65 Возвращает MakeShareable( new FPropertyEditor( InPropertyNode, InPropertyUtilities ) )
```

<a id="sym-1078974"></a>

## FPropertyEditor::FPropertyEditor

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 68 · function

```
FPropertyEditor::FPropertyEditor(const TSharedRef<FPropertyNode> & InPropertyNode,const TSharedRef<IPropertyUtilities> & InPropertyUtilities)
```

AST · строки 68–78

```
69 Инициализирует — : PropertyHandle( NULL ) , PropertyNode( InPropertyNode ) , PropertyUtilities( InPropertyUtilities )
74 Вызывает check( InPropertyNode->AsCategoryNode() == NULL )
76 Записывает в PropertyHandle значение PropertyEditorHelpers::GetPropertyHandle( InPropertyNode, PropertyUtilities->GetNotifyHook(), PropertyUtilities )
77 Вызывает check( PropertyHandle.IsValid() && PropertyHandle->IsValidHandle() )
```

<a id="sym-1078975"></a>

## FPropertyEditor::GetDisplayName

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 81 · function

```
FText FPropertyEditor::GetDisplayName() const
```

AST · строки 81–104

```
83 Объявляет — FItemPropertyNode* ItemPropertyNode = PropertyNode->AsItemPropertyNode();
85 Если ( ItemPropertyNode != NULL )
87   Возвращает ItemPropertyNode->GetDisplayName()
90 Если (const FComplexPropertyNode* ComplexPropertyNode = PropertyNode->AsComplexNode())
92   Объявляет — const FText DisplayName = ComplexPropertyNode->GetDisplayName();
95   Если (!DisplayName.IsEmpty())
97     Возвращает DisplayName
101 Объявляет — FString DisplayName;
102 Вызывает PropertyNode->GetQualifiedName( DisplayName, true )
103 Возвращает FText::FromString(DisplayName)
```

<a id="sym-1078976"></a>

## FPropertyEditor::GetToolTipText

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 106 · function

```
FText FPropertyEditor::GetToolTipText() const
```

Возвращает результат PropertyNode->GetToolTipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает PropertyNode->GetToolTipText()
```

<a id="sym-1078977"></a>

## FPropertyEditor::GetDocumentationLink

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 111 · function

```
FString FPropertyEditor::GetDocumentationLink() const
```

AST · строки 111–122

```
113 Объявляет — FString DocumentationLink;
115 Если ( PropertyNode->AsItemPropertyNode() )
117   Объявляет — FProperty* Property = PropertyNode->GetProperty();
118   Записывает в DocumentationLink значение PropertyEditorHelpers::GetDocumentationLink( Property )
121 Возвращает DocumentationLink
```

<a id="sym-1078978"></a>

## FPropertyEditor::GetDocumentationExcerptName

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 124 · function

```
FString FPropertyEditor::GetDocumentationExcerptName() const
```

AST · строки 124–135

```
126 Объявляет — FString ExcerptName;
128 Если ( PropertyNode->AsItemPropertyNode() )
130   Объявляет — FProperty* Property = PropertyNode->GetProperty();
131   Записывает в ExcerptName значение PropertyEditorHelpers::GetDocumentationExcerptName( Property )
134 Возвращает ExcerptName
```

<a id="sym-1078979"></a>

## FPropertyEditor::GetValueAsString

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 137 · function

```
FString FPropertyEditor::GetValueAsString() const
```

AST · строки 137–147

```
139 Объявляет — FString Str;
141 Если ( PropertyHandle->GetValueAsFormattedString( Str ) == FPropertyAccess::MultipleValues )
143   Записывает в Str значение MultipleValuesDisplayName
146 Возвращает Str
```

<a id="sym-1078980"></a>

## FPropertyEditor::GetValueAsDisplayString

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 149 · function

```
FString FPropertyEditor::GetValueAsDisplayString() const
```

AST · строки 149–159

```
151 Объявляет — FString Str;
153 Если ( PropertyHandle->GetValueAsDisplayString( Str ) == FPropertyAccess::MultipleValues )
155   Записывает в Str значение MultipleValuesDisplayName
158 Возвращает Str
```

<a id="sym-1078981"></a>

## FPropertyEditor::GetValueAsText

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 161 · function

```
FText FPropertyEditor::GetValueAsText() const
```

AST · строки 161–171

```
163 Объявляет — FText Text;
165 Если ( PropertyHandle->GetValueAsFormattedText( Text ) == FPropertyAccess::MultipleValues )
167   Записывает в Text значение NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")
170 Возвращает Text
```

<a id="sym-1078982"></a>

## FPropertyEditor::GetValueAsDisplayText

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 173 · function

```
FText FPropertyEditor::GetValueAsDisplayText() const
```

AST · строки 173–183

```
175 Объявляет — FText Text;
177 Если ( PropertyHandle->GetValueAsDisplayText( Text ) == FPropertyAccess::MultipleValues )
179   Записывает в Text значение NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")
182 Возвращает Text
```

<a id="sym-1078983"></a>

## FPropertyEditor::PropertyIsA

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 185 · function

```
bool FPropertyEditor::PropertyIsA(const FFieldClass * Class) const
```

AST · строки 185–188

```
187 Возвращает PropertyNode->GetProperty() != NULL ? PropertyNode->GetProperty()->IsA( Class ) : false
```

<a id="sym-1078984"></a>

## FPropertyEditor::IsFavorite

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 190 · function

```
bool FPropertyEditor::IsFavorite() const
```

AST · строки 190–193

```
192 Возвращает PropertyNode->HasNodeFlags( EPropertyNodeFlags::IsFavorite ) != 0
```

<a id="sym-1078985"></a>

## FPropertyEditor::IsChildOfFavorite

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 195 · function

```
bool FPropertyEditor::IsChildOfFavorite() const
```

Возвращает результат PropertyNode->IsChildOfFavorite без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает PropertyNode->IsChildOfFavorite()
```

<a id="sym-1078986"></a>

## FPropertyEditor::ToggleFavorite

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 200 · function

```
void FPropertyEditor::ToggleFavorite()
```

AST · строки 200–203

```
202 Вызывает PropertyUtilities->ToggleFavorite( SharedThis( this ) )
```

<a id="sym-1078987"></a>

## FPropertyEditor::UseSelected

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 205 · function

```
void FPropertyEditor::UseSelected()
```

Передаёт управление OnUseSelected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает OnUseSelected()
```

<a id="sym-1078988"></a>

## FPropertyEditor::OnUseSelected

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 210 · function

```
void FPropertyEditor::OnUseSelected()
```

Передаёт управление PropertyHandle->SetObjectValueFromSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает PropertyHandle->SetObjectValueFromSelection()
```

<a id="sym-1078989"></a>

## FPropertyEditor::AddItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 215 · function

```
void FPropertyEditor::AddItem()
```

AST · строки 215–219

```
218 Вызывает PropertyUtilities->EnqueueDeferredAction( FSimpleDelegate::CreateSP( this, &FPropertyEditor::OnAddItem ) )
```

<a id="sym-1078990"></a>

## FPropertyEditor::AddGivenItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 221 · function

```
void FPropertyEditor::AddGivenItem(const FString & InGivenItem)
```

AST · строки 221–225

```
224 Вызывает PropertyUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateSP(this, &FPropertyEditor::OnAddGivenItem, InGivenItem))
```

<a id="sym-1078991"></a>

## FPropertyEditor::OnAddItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 227 · function

```
void FPropertyEditor::OnAddItem()
```

AST · строки 227–280

```
230 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->AsArray();
231 Объявляет — TSharedPtr<IPropertyHandleSet> SetHandle = PropertyHandle->AsSet();
232 Объявляет — TSharedPtr<IPropertyHandleMap> MapHandle = PropertyHandle->AsMap();
234 Вызывает check(ArrayHandle.IsValid() || SetHandle.IsValid() || MapHandle.IsValid())
236 Объявляет — FPropertyHandleItemAddResult Result;
238 Если (ArrayHandle.IsValid())
240   Записывает в Result значение ArrayHandle->AddItem()
242 Иначе
242   Если (SetHandle.IsValid())
244     Записывает в Result значение SetHandle->AddItem()
246   Иначе
246     Если (MapHandle.IsValid())
248       Записывает в Result значение MapHandle->AddItem()
252 Объявляет — FPropertyNode* ParentNode = &PropertyNode.Get();
253 Цикл с условием — while (ParentNode)
261   Вызывает ParentNode->SetNodeFlags(EPropertyNodeFlags::Expanded, true)
262   Записывает в ParentNode значение ParentNode->GetParentNode()
265 Если (Result.GetAccessResult() == FPropertyAccess::Success && UE::Private::CVarExpandAddedItem->GetBool())
267   Объявляет — TSharedPtr<FPropertyNode> ChildNode;
268   Объявляет — bool bHasChildNode = PropertyNode->GetChildNode(Result.GetIndex(), ChildNode);
269   Если (bHasChildNode)
271     Вызывает ChildNode->SetNodeFlags(EPropertyNodeFlags::Expanded, true)
276 Если (PropertyNode->IsFavorite())
278   Вызывает ForceRefresh()
```

<a id="sym-1078992"></a>

## FPropertyEditor::OnAddGivenItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 282 · function

```
void FPropertyEditor::OnAddGivenItem(const FString InGivenItem)
```

AST · строки 282–360

```
285 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("AddElementToArray", "Add element to {0} array "), PropertyNode->GetDisplayName()));
287 Объявляет — FProperty* NodeProperty = PropertyNode->GetProperty();
289 Объявляет — FReadAddressList ReadAddresses;
290 Вызывает PropertyNode->GetReadAddress(!!PropertyNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, true, false, true)
291 Если (ReadAddresses.Num())
293   Объявляет — TArray< TMap<FString, int32> > ArrayIndicesPerObject;
296   Объявляет — TArray<const UObject*> TopLevelObjects;
297   Вызывает TopLevelObjects.Reserve(ReadAddresses.Num())
299   Объявляет — FObjectPropertyNode* ObjectNode = PropertyNode->FindObjectItemParent();
300   Объявляет — FArrayProperty* Array = CastField<FArrayProperty>(NodeProperty);
302   Вызывает check(Array)
304   Цикл — for (int32 i = 0; i < ReadAddresses.Num(); ++i)
306     Объявляет — void* Addr = ReadAddresses.GetAddress(i);
307     Если (Addr)
310       Вызывает ArrayIndicesPerObject.Add(TMap<FString, int32>())
311       Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(ArrayIndicesPerObject[i], &PropertyNode.Get())
313       Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
314       Если (Obj)
316         Если ((Obj->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || (Obj->HasAnyFlags(RF_DefaultSubObject) && Obj->GetOuter()->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))))
319           Вызывает PropertyNode->PropagateContainerPropertyChange(Obj, Addr, EPropertyArrayChangeType::Add, -1)
322         Вызывает TopLevelObjects.Add(Obj)
325       Объявляет — int32 Index = INDEX_NONE;
327       Объявляет — FScriptArrayHelper ArrayHelper(Array, Addr);
328       Записывает в Index значение ArrayHelper.AddValue()
330       Вызывает ArrayIndicesPerObject[i].Add(NodeProperty->GetName(), Index)
334   Объявляет — FPropertyChangedEvent ChangeEvent(NodeProperty, EPropertyChangeType::ArrayAdd, MakeArrayView(TopLevelObjects));
335   Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
336   Вызывает PropertyNode->FixPropertiesInEvent(ChangeEvent)
339   Вызывает GetPropertyNode()->RebuildChildren()
342   Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->AsArray();
344   Вызывает check(ArrayHandle.IsValid())
346   Объявляет — TSharedPtr<IPropertyHandle> ElementHandle;
348   Если (ArrayHandle.IsValid())
350     Объявляет — uint32 Last;
351     Вызывает ArrayHandle->GetNumElements(Last)
352     Записывает в ElementHandle значение ArrayHandle->GetElement(Last - 1)
355   Если (ElementHandle.IsValid())
357     Вызывает ElementHandle->SetValueFromFormattedString(InGivenItem)
```

<a id="sym-1078993"></a>

## FPropertyEditor::SetOptionalItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 362 · function

```
void FPropertyEditor::SetOptionalItem(FProperty * NewProperty,const UClass * NewObjectClass)
```

AST · строки 362–366

```
365 Вызывает PropertyUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateSP(this, &FPropertyEditor::OnSetOptionalValue, NewProperty, NewObjectClass))
```

<a id="sym-1078994"></a>

## FPropertyEditor::ClearOptionalItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 368 · function

```
void FPropertyEditor::ClearOptionalItem()
```

AST · строки 368–372

```
371 Вызывает PropertyUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateSP(this, &FPropertyEditor::OnClearOptionalValue))
```

<a id="sym-1078995"></a>

## FPropertyEditor::OnSetOptionalValue

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 374 · function

```
void FPropertyEditor::OnSetOptionalValue(FProperty * NewProperty,const UClass * NewObjectClass)
```

AST · строки 374–387

```
376 Объявляет — TSharedPtr<IPropertyHandleOptional> OptionalHandle = PropertyHandle->AsOptional();
377 Если (!OptionalHandle.IsValid())
380   Записывает в OptionalHandle значение PropertyHandle->GetParentHandle()->AsOptional()
383 Если (OptionalHandle.IsValid())
385   Вызывает OptionalHandle->SetOptionalValue(NewProperty, NewObjectClass)
```

<a id="sym-1078996"></a>

## FPropertyEditor::OnClearOptionalValue

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 389 · function

```
void FPropertyEditor::OnClearOptionalValue()
```

AST · строки 389–402

```
391 Объявляет — TSharedPtr<IPropertyHandleOptional> OptionalHandle = PropertyHandle->AsOptional();
392 Если (!OptionalHandle.IsValid())
395   Записывает в OptionalHandle значение PropertyHandle->GetParentHandle()->AsOptional()
398 Если (OptionalHandle.IsValid())
400   Вызывает OptionalHandle->ClearOptionalValue()
```

<a id="sym-1078997"></a>

## FPropertyEditor::ClearItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 404 · function

```
void FPropertyEditor::ClearItem()
```

Передаёт управление OnClearItem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 404–407

```
406 Вызывает OnClearItem()
```

<a id="sym-1078998"></a>

## FPropertyEditor::OnClearItem

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 409 · function

```
void FPropertyEditor::OnClearItem()
```

AST · строки 409–413

```
411 Объявляет — static const FString None("None");
412 Вызывает PropertyHandle->SetValueFromFormattedString( None )
```

<a id="sym-1078999"></a>

## FPropertyEditor::MakeNewBlueprint

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 415 · function

```
void FPropertyEditor::MakeNewBlueprint()
```

AST · строки 415–438

```
417 Объявляет — FProperty* NodeProperty = PropertyNode->GetProperty();
418 Объявляет — UClass* Class = UE::Private::GetMetaClass(NodeProperty);
420 Объявляет — UClass* RequiredInterface = FEditorClassUtils::GetClassFromString(NodeProperty->GetMetaData("MustImplement"));
422 Если (Class)
424   Объявляет — UBlueprint* Blueprint = FKismetEditorUtilities::CreateBlueprintFromClass(LOCTEXT("CreateNewBlueprint", "Create New Blueprint"), Class, FString::Printf(TEXT("New%s"),*Class->GetName()));
426   Если (Blueprint != NULL && Blueprint->GeneratedClass)
428     Если (RequiredInterface != nullptr && FKismetEditorUtilities::CanBlueprintImplementInterface(Blueprint, RequiredInterface))
430       Вызывает FBlueprintEditorUtils::ImplementNewInterface(Blueprint, RequiredInterface->GetClassPathName())
433     Вызывает PropertyHandle->SetValueFromFormattedString(Blueprint->GeneratedClass->GetPathName())
435     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
```

<a id="sym-1079000"></a>

## FPropertyEditor::EditConfigHierarchy

Source/Editor/PropertyEditor/Private/Presentation/PropertyEditor/PropertyEditor.cpp, строка 440 · function

```
void FPropertyEditor::EditConfigHierarchy()
```

AST · строки 440–447

```
442 Объявляет — FProperty* NodeProperty = PropertyNode->GetProperty();
444 Объявляет — IConfigEditorModule& ConfigEditorModule = FModuleManager::LoadModuleChecked<IConfigEditorModule>("ConfigEditor");
445 Вызывает ConfigEditorModule.CreateHierarchyEditor(NodeProperty)
446 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName(TEXT("ConfigEditor")))
```

