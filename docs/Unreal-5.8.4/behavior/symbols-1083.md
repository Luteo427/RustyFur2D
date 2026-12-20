# Записи 1082001–1083000

[По модулям](README.md) · [Предыдущий том](symbols-1082.md) · [Следующий том](symbols-1084.md)

<a id="sym-1082001"></a>

## SPropertyTreeViewImpl::IsLocked

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 119 · function

```
bool SPropertyTreeViewImpl::IsLocked() const
```

AST · строки 119–119

```
119 Возвращает bIsLocked
```

<a id="sym-1082002"></a>

## SPropertyTreeViewImpl::GetNotifyHook

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 122 · function

```
FNotifyHook * SPropertyTreeViewImpl::GetNotifyHook() const
```

AST · строки 122–122

```
122 Возвращает NotifyHook
```

<a id="sym-1082003"></a>

## SPropertyTreeViewImpl::SetIsPropertyVisible

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 125 · prototype

```
void SPropertyTreeViewImpl::SetIsPropertyVisible(FIsPropertyVisible IsPropertyVisibleDelegate)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081983)

Комментарий исходника

```
Allows setting a custom delegate for deciding property visibility
```

<a id="sym-1082004"></a>

## SPropertyTreeViewImpl::SetOnObjectArrayChanged

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 128 · prototype

```
void SPropertyTreeViewImpl::SetOnObjectArrayChanged(FOnObjectArrayChanged OnObjectArrayChangedDelegate)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081982)

Комментарий исходника

```
Sets the callback for when the property view changes
```

<a id="sym-1082005"></a>

## SPropertyTreeViewImpl::SaveExpandedItems

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 131 · prototype

```
void SPropertyTreeViewImpl::SaveExpandedItems()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081950)

Комментарий исходника

```
Saves the expansion state of the property tree
```

<a id="sym-1082006"></a>

## SPropertyTreeViewImpl::SaveColumnWidths

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 134 · prototype

```
void SPropertyTreeViewImpl::SaveColumnWidths()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081951)

Комментарий исходника

```
Saves the widths of the columns in the property view
```

<a id="sym-1082007"></a>

## SPropertyTreeViewImpl::GetTitle

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 137 · function

```
FString SPropertyTreeViewImpl::GetTitle() const
```

AST · строки 137–137

```
137 Возвращает Title
```

<a id="sym-1082008"></a>

## SPropertyTreeViewImpl::ExpandAllNodes

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 140 · prototype

```
void SPropertyTreeViewImpl::ExpandAllNodes()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081952)

Комментарий исходника

```
Expands all top level nodes
```

<a id="sym-1082009"></a>

## SPropertyTreeViewImpl::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 143 · prototype

```
void SPropertyTreeViewImpl::EnqueueDeferredAction(FSimpleDelegate & DeferredAction)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081955)

Комментарий исходника

```
Enqueues an action to be executed next tick
```

<a id="sym-1082010"></a>

## SPropertyTreeViewImpl::SetFromExistingTree

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 152 · prototype

```
void SPropertyTreeViewImpl::SetFromExistingTree(TSharedPtr<FObjectPropertyNode> RootNode,TSharedPtr<FPropertyNode> PropertyToView)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081956)

Комментарий исходника

```
Sets the property tree to display from a node tree that always exists. 
This puts the view into a mode where it does not refresh or rebuild the tree because it is managed externally

@param RootNode			The root of the existing property tree
@param PropertyToView	The root of the displayed tree
```

<a id="sym-1082011"></a>

## SPropertyTreeViewImpl::SetFilterText

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 157 · prototype

```
void SPropertyTreeViewImpl::SetFilterText(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081943)

Комментарий исходника

```
Sets the filter text to the given value.
```

<a id="sym-1082012"></a>

## SPropertyTreeViewImpl::OnFilterTextChanged

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 160 · prototype

```
void SPropertyTreeViewImpl::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081944)

Комментарий исходника

```
Called when the filter text changes.  This filters specific property nodes out of view
```

<a id="sym-1082013"></a>

## SPropertyTreeViewImpl::IsPropertySelected

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 170 · prototype

```
bool SPropertyTreeViewImpl::IsPropertySelected(const FString & InName,const int32 InArrayIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081985)

Комментарий исходника

```
Checks if the property or a child property is selected.

@param InName			The name of the property.
@param InArrayIndex		The array index of the property.

@return true if the Property is selected.
```

<a id="sym-1082014"></a>

## SPropertyTreeViewImpl::IsPropertyOrChildrenSelected

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 181 · prototype

```
bool SPropertyTreeViewImpl::IsPropertyOrChildrenSelected(const FString & InName,const int32 InArrayIndex=INDEX_NONE,const bool CheckChildren=true)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081986)

Комментарий исходника

```
Checks if the property or a child property is selected.

@param InName			The name of the property.
@param InArrayIndex		The array index of the property.
@param CheckChildren		true if children should be checked.

@return true if the Property or a child is selected.
```

<a id="sym-1082015"></a>

## SPropertyTreeViewImpl::OnPermissionListUpdated

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 186 · prototype

```
void SPropertyTreeViewImpl::OnPermissionListUpdated(TSoftObjectPtr<const UStruct>,FName)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081939)

Комментарий исходника

```
Delegate called when the property editor permission list is updated
```

<a id="sym-1082016"></a>

## SPropertyTreeViewImpl::RestoreExpandedItems

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 189 · prototype

```
void SPropertyTreeViewImpl::RestoreExpandedItems()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081953)

Комментарий исходника

```
Restores the expansion state in the tree for a specific object set
```

<a id="sym-1082017"></a>

## SPropertyTreeViewImpl::RestoreColumnWidths

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 192 · prototype

```
void SPropertyTreeViewImpl::RestoreColumnWidths()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081954)

Комментарий исходника

```
Restores the widths of the columns in the property view
```

<a id="sym-1082018"></a>

## SPropertyTreeViewImpl::UpdateTopLevelPropertyNodes

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 195 · prototype

```
void SPropertyTreeViewImpl::UpdateTopLevelPropertyNodes(TSharedPtr<FPropertyNode> FirstVisibleNode)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081957)

Комментарий исходника

```
Updates the top level property nodes.  The root nodes for the treeview.
```

<a id="sym-1082019"></a>

## SPropertyTreeViewImpl::PreSetObject

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 198 · prototype

```
void SPropertyTreeViewImpl::PreSetObject()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081970)

Комментарий исходника

```
Called before during SetObjectArray before we change the objects being observed
```

<a id="sym-1082020"></a>

## SPropertyTreeViewImpl::PostSetObject

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 201 · prototype

```
void SPropertyTreeViewImpl::PostSetObject()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081971)

Комментарий исходника

```
Called at the end of SetObjectArray after we change the objects being observed
```

<a id="sym-1082021"></a>

## SPropertyTreeViewImpl::Tick

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 204 · prototype

```
void SPropertyTreeViewImpl::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081973)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1082022"></a>

## SPropertyTreeViewImpl::OnGetChildrenForPropertyNode

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 213 · prototype

```
void SPropertyTreeViewImpl::OnGetChildrenForPropertyNode(TSharedPtr<FPropertyNode> InPropertyNode,TArray<TSharedPtr<FPropertyNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081961)

Комментарий исходника

```
Function called through a delegate on the property TreeView to request children of a property node 

@param InPropertyNode	The property node to get children from
@param OutChildren		The list of children of InPropertyNode that should be visible
```

<a id="sym-1082023"></a>

## SPropertyTreeViewImpl::IsPropertyNodeVisible

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 216 · prototype

```
bool SPropertyTreeViewImpl::IsPropertyNodeVisible(TSharedPtr<FPropertyNode> InPropertyNode)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081960)

Комментарий исходника

```
Check if a Property Node should be shown in the property tree if we have any external IsPropertyVisible delegates or permission lists
```

<a id="sym-1082024"></a>

## SPropertyTreeViewImpl::OnGetChildFavoritesForPropertyNode

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 224 · prototype

```
void SPropertyTreeViewImpl::OnGetChildFavoritesForPropertyNode(TSharedPtr<FPropertyNode> InPropertyNode,TArray<TSharedPtr<FPropertyNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081962)

Комментарий исходника

```
Function called through a delegate on the favorites TreeView to request children of a property node  

@param InPropertyNode	The property node to get children from
@param OutChildren		The list of children of InPropertyNode that should be visible
```

<a id="sym-1082025"></a>

## SPropertyTreeViewImpl::OnToggleFavoritesClicked

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 227 · prototype

```
FReply SPropertyTreeViewImpl::OnToggleFavoritesClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081941)

Комментарий исходника

```
Called when the toggle favorites button is clicked
```

<a id="sym-1082026"></a>

## SPropertyTreeViewImpl::OnLockButtonClicked

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 230 · prototype

```
FReply SPropertyTreeViewImpl::OnLockButtonClicked()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081942)

Комментарий исходника

```
Called when the locked button is clicked
```

<a id="sym-1082027"></a>

## SPropertyTreeViewImpl::FilterView

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 237 · prototype

```
void SPropertyTreeViewImpl::FilterView(const FString & InFilterText)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081972)

Комментарий исходника

```
Hides or shows properties based on the passed in filter text

@param InFilterText	The filter text
```

<a id="sym-1082028"></a>

## SPropertyTreeViewImpl::OnGetFavoritesVisibility

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 240 · prototype

```
EVisibility SPropertyTreeViewImpl::OnGetFavoritesVisibility() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081945)

Комментарий исходника

```
Called when the favorites tree requests its visibility state
```

<a id="sym-1082029"></a>

## SPropertyTreeViewImpl::OnGetFilterButtonImageResource

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 243 · prototype

```
const FSlateBrush * SPropertyTreeViewImpl::OnGetFilterButtonImageResource() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081946)

Комментарий исходника

```
Returns the name of the image used for the icon on the filter button
```

<a id="sym-1082030"></a>

## SPropertyTreeViewImpl::OnGetFavoriteButtonImageResource

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 246 · prototype

```
const FSlateBrush * SPropertyTreeViewImpl::OnGetFavoriteButtonImageResource() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081947)

Комментарий исходника

```
Returns the name of the image used for the icon on the favorites button
```

<a id="sym-1082031"></a>

## SPropertyTreeViewImpl::OnGetLockButtonImageResource

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 249 · prototype

```
const FSlateBrush * SPropertyTreeViewImpl::OnGetLockButtonImageResource() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081948)

Комментарий исходника

```
Returns the name of the image used for the icon on the locked button
```

<a id="sym-1082032"></a>

## SPropertyTreeViewImpl::ConstructPropertyTree

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 252 · prototype

```
void SPropertyTreeViewImpl::ConstructPropertyTree()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081940)

Комментарий исходника

```
Reconstructs the entire property tree widgets
```

<a id="sym-1082033"></a>

## SPropertyTreeViewImpl::MarkFavorites

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 257 · prototype

```
void SPropertyTreeViewImpl::MarkFavorites()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081958)

Комментарий исходника

```
Recursively marks nodes which should be favorite starting from the root
```

<a id="sym-1082034"></a>

## SPropertyTreeViewImpl::MarkFavoritesInternal

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 265 · prototype

```
void SPropertyTreeViewImpl::MarkFavoritesInternal(TSharedPtr<FPropertyNode> InPropertyNode,bool bAnyParentIsFavorite)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081959)

Комментарий исходника

```
Recursively marks nodes which should be favorite

@param InPropertyNode	The property node to start marking favorites from
@param bAnyParentIsFavorite	true of any parent of InPropertyNode is already marked as a favorite
```

<a id="sym-1082035"></a>

## SPropertyTreeViewImpl::CreatePropertyEditor

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 272 · prototype

```
TSharedRef<ITableRow> SPropertyTreeViewImpl::CreatePropertyEditor(TSharedPtr<FPropertyNode> InPropertyNode,const TSharedPtr<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081974)

Комментарий исходника

```
Creates a property editor (the visual portion of a PropertyNode), for a specific property node

@param InPropertyNode	The property node to create the visual for
```

<a id="sym-1082036"></a>

## SPropertyTreeViewImpl::OnGenerateRowForPropertyTree

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 277 · prototype

```
TSharedRef<ITableRow> SPropertyTreeViewImpl::OnGenerateRowForPropertyTree(TSharedPtr<FPropertyNode> InPropertyNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081975)

Комментарий исходника

```
Returns an SWidget used as the visual representation of a node in the property treeview.
```

<a id="sym-1082037"></a>

## SPropertyTreeViewImpl::OnSelectionChanged

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 280 · prototype

```
void SPropertyTreeViewImpl::OnSelectionChanged(TSharedPtr<FPropertyNode> InPropertyNode,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081976)

Комментарий исходника

```
Callback when property selection changes.
```

<a id="sym-1082038"></a>

## SPropertyTreeViewImpl::LoadFavorites

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 285 · prototype

```
void SPropertyTreeViewImpl::LoadFavorites()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081978)

Комментарий исходника

```
Loads favorites from INI
```

<a id="sym-1082039"></a>

## SPropertyTreeViewImpl::SaveFavorites

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 290 · prototype

```
void SPropertyTreeViewImpl::SaveFavorites()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081979)

Комментарий исходника

```
Saves favorites to INI
```

<a id="sym-1082040"></a>

## SPropertyTreeViewImpl::RequestItemExpanded

Source/Editor/PropertyEditor/Private/SPropertyTreeViewImpl.h, строка 298 · prototype

```
void SPropertyTreeViewImpl::RequestItemExpanded(TSharedPtr<FPropertyNode> PropertyNode,bool bExpand,bool bRecursiveExpansion=false)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081984)

Комментарий исходника

```
Requests that a property node's expansion state be changed due to being filtered

@param PropertyNode	The property node to change expansion state on
@param bExpand		true to expand the node, false to collapse it
```

<a id="sym-1082041"></a>

## SResetToDefaultMenu::AddProperty

Source/Editor/PropertyEditor/Private/SResetToDefaultMenu.cpp, строка 22 · function

```
void SResetToDefaultMenu::AddProperty(TSharedRef<IPropertyHandle> InProperty)
```

AST · строки 22–29

```
25 Если ( InProperty->IsValidHandle() )
27   Вызывает Properties.Add( InProperty )
```

<a id="sym-1082042"></a>

## SResetToDefaultMenu::Construct

Source/Editor/PropertyEditor/Private/SResetToDefaultMenu.cpp, строка 31 · function

```
void SResetToDefaultMenu::Construct(const FArguments & InArgs)
```

AST · строки 31–53

```
33 Записывает в VisibilityWhenDefault значение InArgs._VisibilityWhenDefault
34 Записывает в DiffersFromDefault значение InArgs._DiffersFromDefault
35 Записывает в OnResetToDefault значение InArgs._OnResetToDefault
36 Записывает в OnGetResetToDefaultText значение InArgs._OnGetResetToDefaultText
38 Операция — ChildSlot [ SNew(SComboButton) .ToolTipText(NSLOCTEXT( "PropertyEditor", "ResetToDefault", "Reset to Default" )) .HasDownArrow(false) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ContentPadding(0.0f) .Visibility( this, &SResetToDefaultMenu::GetResetToDefaultVisibility ) .OnGetMenuContent( this, &SResetToDefaultMenu::OnGenerateResetToDefaultMenuContent ) .ButtonContent() [ SNew(SImage) .Image( FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault") ) ] ]
```

<a id="sym-1082043"></a>

## SResetToDefaultMenu::Tick

Source/Editor/PropertyEditor/Private/SResetToDefaultMenu.cpp, строка 55 · function

```
void SResetToDefaultMenu::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 55–69

```
58 Записывает в bShouldBeVisible значение DiffersFromDefault.Get()
59 Цикл — for ( int32 PropIndex = 0; PropIndex < Properties.Num(); ++PropIndex )
61   Объявляет — TSharedRef<IPropertyHandle> Property = Properties[PropIndex];
62   Если ( Property->DiffersFromDefault() )
64     Записывает в bShouldBeVisible значение true
66     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1082044"></a>

## SResetToDefaultMenu::GetResetToDefaultVisibility

Source/Editor/PropertyEditor/Private/SResetToDefaultMenu.cpp, строка 72 · function

```
EVisibility SResetToDefaultMenu::GetResetToDefaultVisibility() const
```

Выбирает возвращаемое выражение по условию bShouldBeVisible. При истинном условии вычисляется EVisibility::Visible, при ложном — VisibilityWhenDefault.

AST · строки 72–75

```
74 Возвращает bShouldBeVisible ? EVisibility::Visible : VisibilityWhenDefault
```

<a id="sym-1082045"></a>

## SResetToDefaultMenu::OnGenerateResetToDefaultMenuContent

Source/Editor/PropertyEditor/Private/SResetToDefaultMenu.cpp, строка 77 · function

```
TSharedRef<SWidget> SResetToDefaultMenu::OnGenerateResetToDefaultMenuContent()
```

AST · строки 77–135

```
79 Объявляет — const bool bCloseAfterSelection = true;
80 Объявляет — FMenuBuilder MenuBuilder( bCloseAfterSelection, NULL );
82 Вызывает MenuBuilder.BeginSection("PropertyEditorResetToDefault", NSLOCTEXT( "PropertyEditor", "ResetToDefault", "Reset to Default" ) )
84 Если (Properties.Num() > 0)
86   Цикл — for ( int32 PropIndex = 0; PropIndex < Properties.Num(); ++PropIndex )
88     Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = Properties[PropIndex];
91     Если ( PropertyHandle->IsValidHandle() && PropertyHandle->DiffersFromDefault() && !PropertyHandle->IsEditConst() )
93       Вызывает MenuBuilder.AddMenuEntry ( PropertyHandle->GetResetToDefaultLabel(), NSLOCTEXT("PropertyEditor", "ResetToDefault_ToolTip", "Resets the value to its default"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( PropertyHandle, &IPropertyHandle::ResetToDefault ) ) )
103 Иначе
105   Объявляет — FText ResetDescription = NSLOCTEXT("PropertyEditor", "ResetToDefault_DefaultLabel", "Reset to default");
106   Если (OnGetResetToDefaultText.IsBound())
108     Записывает в ResetDescription значение FText::Format(NSLOCTEXT("PropertyEditor", "ResetToDefault_Label", "Reset to default: {0}"), OnGetResetToDefaultText.Execute())
111   Вызывает MenuBuilder.AddMenuEntry ( ResetDescription, NSLOCTEXT("PropertyEditor", "ResetToDefault_ToolTip", "Resets the value to its default"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SResetToDefaultMenu::ResetToDefault ) ) )
120 Вызывает MenuBuilder.EndSection()
122 Если (Properties.Num() > 0)
124   Вызывает MenuBuilder.AddMenuEntry ( NSLOCTEXT("PropertyEditor", "ResetAllToDefault", "Reset All"), NSLOCTEXT("PropertyEditor", "ResetAllToDefault_ToolTip", "Resets all the values to default"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SResetToDefaultMenu::ResetAllToDefault ) ) )
133 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1082046"></a>

## SResetToDefaultMenu::ResetToDefault

Source/Editor/PropertyEditor/Private/SResetToDefaultMenu.cpp, строка 137 · function

```
void SResetToDefaultMenu::ResetToDefault()
```

Передаёт управление OnResetToDefault.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает OnResetToDefault.ExecuteIfBound()
```

<a id="sym-1082047"></a>

## SResetToDefaultMenu::ResetAllToDefault

Source/Editor/PropertyEditor/Private/SResetToDefaultMenu.cpp, строка 142 · function

```
void SResetToDefaultMenu::ResetAllToDefault()
```

AST · строки 142–157

```
145 Объявляет — FScopedTransaction Transaction( NSLOCTEXT("PropertyEditor", "ResetAllToDefault_Transaction", "Reset All to Default") );
147 Цикл — for( int32 PropIndex = 0; PropIndex < Properties.Num(); ++PropIndex )
149   Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = Properties[PropIndex];
152   Если ( PropertyHandle->IsValidHandle() && PropertyHandle->DiffersFromDefault() && !PropertyHandle->IsEditConst() )
154     Вызывает PropertyHandle->ResetToDefault()
```

<a id="sym-1082048"></a>

## FSinglePropertyUtilities::FSinglePropertyUtilities

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 28 · function

```
FSinglePropertyUtilities::FSinglePropertyUtilities(const TWeakPtr<SSingleProperty> & InView,bool bInShouldDisplayThumbnail)
```

AST · строки 28–32

```
29 Инициализирует — : View( InView ) , bShouldHideAssetThumbnail(bInShouldDisplayThumbnail)
31 Пустое тело функции.
```

<a id="sym-1082049"></a>

## FSinglePropertyUtilities::GetNotifyHook

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 34 · function

```
class:FNotifyHook * FSinglePropertyUtilities::GetNotifyHook() const
```

AST · строки 34–38

```
36 Объявляет — TSharedPtr< SSingleProperty > PinnedView = View.Pin();
37 Возвращает PinnedView->GetNotifyHook()
```

<a id="sym-1082050"></a>

## FSinglePropertyUtilities::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 40 · function

```
void FSinglePropertyUtilities::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha) const
```

AST · строки 40–48

```
42 Объявляет — TSharedPtr< SSingleProperty > PinnedView = View.Pin();
44 Если ( PinnedView.IsValid() )
46   Вызывает PinnedView->CreateColorPickerWindow( PropertyEditor, bUseAlpha )
```

<a id="sym-1082051"></a>

## FSinglePropertyUtilities::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 50 · function

```
void FSinglePropertyUtilities::EnqueueDeferredAction(FSimpleDelegate DeferredAction)
```

AST · строки 50–53

```
51 Пустое тело функции.
```

<a id="sym-1082052"></a>

## FSinglePropertyUtilities::AreFavoritesEnabled

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 55 · function

```
bool FSinglePropertyUtilities::AreFavoritesEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–59

```
58 Возвращает false
```

<a id="sym-1082053"></a>

## FSinglePropertyUtilities::ToggleFavorite

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 61 · function

```
void FSinglePropertyUtilities::ToggleFavorite(const TSharedRef<class FPropertyEditor> & PropertyEditor) const
```

AST · строки 61–64

```
62 Пустое тело функции.
```

<a id="sym-1082054"></a>

## FSinglePropertyUtilities::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 66 · function

```
bool FSinglePropertyUtilities::IsPropertyEditingEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–69

```
68 Возвращает true
```

<a id="sym-1082055"></a>

## FSinglePropertyUtilities::ForceRefresh

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 71 · function

```
void FSinglePropertyUtilities::ForceRefresh()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1082056"></a>

## FSinglePropertyUtilities::RequestRefresh

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 73 · function

```
void FSinglePropertyUtilities::RequestRefresh()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1082057"></a>

## FSinglePropertyUtilities::RequestForceRefresh

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 75 · function

```
void FSinglePropertyUtilities::RequestForceRefresh()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1082058"></a>

## FSinglePropertyUtilities::GetThumbnailPool

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 77 · function

```
TSharedPtr<class FAssetThumbnailPool> FSinglePropertyUtilities::GetThumbnailPool() const
```

AST · строки 77–80

```
79 Возвращает bShouldHideAssetThumbnail ? nullptr : UThumbnailManager::Get().GetSharedThumbnailPool()
```

<a id="sym-1082059"></a>

## FSinglePropertyUtilities::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 82 · function

```
void FSinglePropertyUtilities::NotifyFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 82–83

```
83 Пустое тело функции.
```

<a id="sym-1082060"></a>

## FSinglePropertyUtilities::NotifyStartedChangingProperties

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 85 · function

```
void FSinglePropertyUtilities::NotifyStartedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 85–86

```
86 Пустое тело функции.
```

<a id="sym-1082061"></a>

## FSinglePropertyUtilities::DontUpdateValueWhileEditing

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 88 · function

```
bool FSinglePropertyUtilities::DontUpdateValueWhileEditing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–91

```
90 Возвращает false
```

<a id="sym-1082062"></a>

## FSinglePropertyUtilities::GetClassViewerFilters

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 93 · function

```
const TArray<TSharedRef<class IClassViewerFilter>> & FSinglePropertyUtilities::GetClassViewerFilters() const
```

Границы Ctags · строки 93–98

```
96 Объявляет — static TArray<TSharedRef<class IClassViewerFilter>> NotImplemented;
97 Возвращает NotImplemented
```

<a id="sym-1082063"></a>

## FSinglePropertyUtilities::GetSelectedObjects

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 100 · function

```
const TArray<TWeakObjectPtr<UObject>> & FSinglePropertyUtilities::GetSelectedObjects() const
```

Границы Ctags · строки 100–104

```
102 Объявляет — static TArray<TWeakObjectPtr<UObject>> Empty;
103 Возвращает Empty
```

<a id="sym-1082064"></a>

## FSinglePropertyUtilities::HasClassDefaultObject

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 106 · function

```
bool FSinglePropertyUtilities::HasClassDefaultObject() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–109

```
108 Возвращает false
```

<a id="sym-1082065"></a>

## SSingleProperty::Construct

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 116 · function

```
void SSingleProperty::Construct(const FArguments & InArgs)
```

AST · строки 116–135

```
118 Записывает в PropertyName значение InArgs._PropertyName
119 Записывает в NameOverride значение InArgs._NameOverride
120 Записывает в NamePlacement значение InArgs._NamePlacement
121 Записывает в NotifyHook значение InArgs._NotifyHook
122 Записывает в PropertyFont значение InArgs._PropertyFont
123 Записывает в bShouldHideResetToDefault значение InArgs._bShouldHideResetToDefault
125 Записывает в PropertyUtilities значение MakeShareable( new FSinglePropertyUtilities( SharedThis( this ), InArgs._bShouldHideAssetThumbnail ) )
127 Если (InArgs._Object != nullptr)
129   Вызывает SetObject( InArgs._Object )
131 Иначе
131   Если (InArgs._StructData.IsValid())
133     Вызывает SetStruct(InArgs._StructData)
```

<a id="sym-1082066"></a>

## SSingleProperty::SetObject

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 137 · function

```
void SSingleProperty::SetObject(UObject * InObject)
```

AST · строки 137–160

```
139 Если ( !RootPropertyNode.IsValid() || RootPropertyNode->GetPropertyType() != FComplexPropertyNode::EPT_Object)
141   Записывает в RootPropertyNode значение MakeShareable( new FObjectPropertyNode )
144 Объявляет — FObjectPropertyNode* RootObjectPropertyNode = static_cast<FObjectPropertyNode*>(RootPropertyNode.Get());
146 Вызывает RootObjectPropertyNode->RemoveAllObjects()
147 Вызывает ValueNode.Reset()
149 Если ( InObject )
151   Вызывает RootObjectPropertyNode->AddObject( InObject )
154 Если ( !GeneratePropertyCustomization() )
157   Вызывает RootObjectPropertyNode->RemoveAllObjects()
158   Вызывает RootPropertyNode.Reset()
```

<a id="sym-1082067"></a>

## SSingleProperty::SetStruct

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 162 · function

```
void SSingleProperty::SetStruct(const TSharedPtr<IStructureDataProvider> & InStruct)
```

AST · строки 162–186

```
164 Если (!RootPropertyNode.IsValid() || RootPropertyNode->GetPropertyType() != FComplexPropertyNode::EPT_StandaloneStructure)
166   Записывает в RootPropertyNode значение MakeShareable(new FStructurePropertyNode)
167   Вызывает RootPropertyNode->SetNodeFlags(EPropertyNodeFlags::RequiresValidation, true)
170 Объявляет — FStructurePropertyNode* RootStructPropertyNode = (FStructurePropertyNode*)RootPropertyNode.Get();
172 Вызывает RootStructPropertyNode->RemoveStructure()
173 Вызывает ValueNode.Reset()
175 Если (InStruct)
177   Вызывает RootStructPropertyNode->SetStructure(InStruct)
180 Если ( !GeneratePropertyCustomization() )
183   Вызывает RootStructPropertyNode->RemoveStructure()
184   Вызывает RootPropertyNode.Reset()
```

<a id="sym-1082068"></a>

## SSingleProperty::GeneratePropertyCustomization

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 188 · function

```
bool SSingleProperty::GeneratePropertyCustomization()
```

AST · строки 188–309

```
190 Вызывает DestroyColorPicker()
192 Объявляет — FPropertyNodeInitParams InitParams;
193 Записывает в InitParams.ParentNode значение NULL
194 Записывает в InitParams.Property значение NULL
195 Записывает в InitParams.ArrayOffset значение 0
196 Записывает в InitParams.ArrayIndex значение INDEX_NONE
198 Записывает в InitParams.bAllowChildren значение false
199 Записывает в InitParams.bForceHiddenPropertyVisibility значение false
201 Вызывает RootPropertyNode->InitNode( InitParams )
203 Записывает в ValueNode значение RootPropertyNode->GenerateSingleChild( PropertyName )
205 Объявляет — bool bIsAcceptableProperty = false;
206 Объявляет — FProperty* Property = nullptr;
208 Если ( ValueNode.IsValid() )
211   Записывает в bIsAcceptableProperty значение true
212   Записывает в Property значение ValueNode->GetProperty()
213   Вызывает check(Property)
220 Если ( bIsAcceptableProperty )
222   Вызывает ValueNode->RebuildChildren()
224   Объявляет — TSharedRef< FPropertyEditor > PropertyEditor = FPropertyEditor::Create( ValueNode.ToSharedRef(), TSharedPtr< IPropertyUtilities >( PropertyUtilities ).ToSharedRef() );
225   Вызывает ValueNode->SetDisplayNameOverride( NameOverride )
227   Записывает в PropertyHandle значение PropertyEditorHelpers::GetPropertyHandle(ValueNode.ToSharedRef(), NotifyHook, PropertyUtilities)
229   Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
231   Операция — ChildSlot [ SAssignNew( HorizontalBox, SHorizontalBox ) ]
236   Если ( NamePlacement != EPropertyNamePlacement::Hidden )
238     Операция — HorizontalBox->AddSlot() .Padding(4.0f, 0.0f) .AutoWidth() .VAlign( VAlign_Center ) [ SNew( SPropertyNameWidget, PropertyEditor ) ]
248   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
250   Если (const FPropertyTypeLayoutCallback LayoutCallback = PropertyEditorModule.GetPropertyTypeCustomization( Property, *PropertyHandle, FCustomPropertyTypeLayoutMap() ); LayoutCallback.IsValid() )
256     Объявляет — TSharedRef<IPropertyTypeCustomization> CustomizationInstance = LayoutCallback.GetCustomizationInstance();
258     Операция — HorizontalBox->AddSlot() .Padding( 4.0f, 0.0f) .FillWidth(1.0f) .VAlign( VAlign_Center ) [ SNew( SStandaloneCustomizedValueWidget, CustomizationInstance, PropertyHandle.ToSharedRef()) ]
266   Иначе
269     Операция — HorizontalBox->AddSlot() .Padding( 4.0f, 0.0f) .FillWidth(1.0f) .VAlign( VAlign_Center ) [ SNew( SPropertyValueWidget, PropertyEditor, PropertyUtilities.ToSharedRef() ) ]
278   Если (!PropertyEditor->GetPropertyHandle()->HasMetaData(TEXT("NoResetToDefault")) && !bShouldHideResetToDefault)
280     Операция — HorizontalBox->AddSlot() .Padding( 2.0f ) .AutoWidth() .VAlign( VAlign_Center ) [ SNew( SResetToDefaultPropertyEditor, PropertyEditor->GetPropertyHandle() ) ]
289 Иначе
291   Если (ValueNode.IsValid())
294     Записывает в PropertyHandle значение PropertyEditorHelpers::GetPropertyHandle(ValueNode.ToSharedRef(), NotifyHook, PropertyUtilities)
297   Операция — ChildSlot [ SNew(STextBlock) .Font(PropertyFont) .Text(NSLOCTEXT("PropertyEditor", "SinglePropertyInvalidType", "Cannot Edit Inline")) .ToolTipText(NSLOCTEXT("PropertyEditor", "SinglePropertyInvalidType_Tooltip", "Properties of this type cannot be edited inline; edit it elsewhere")) ]
305   Вызывает ValueNode.Reset()
308 Возвращает bIsAcceptableProperty
```

<a id="sym-1082069"></a>

## SSingleProperty::SetOnPropertyValueChanged

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 312 · function

```
void SSingleProperty::SetOnPropertyValueChanged(const FSimpleDelegate & InOnPropertyValueChanged)
```

AST · строки 312–318

```
314 Если ( HasValidProperty() )
316   Вызывает ValueNode->OnPropertyValueChanged().Add( InOnPropertyValueChanged )
```

<a id="sym-1082070"></a>

## SSingleProperty::ReplaceObjects

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 320 · function

```
void SSingleProperty::ReplaceObjects(const TMap<UObject *,UObject * > & OldToNewObjectMap)
```

AST · строки 320–350

```
322 Если ( HasValidProperty() && RootPropertyNode->GetPropertyType() == FComplexPropertyNode::EPT_Object )
324   Объявляет — TArray<UObject*> NewObjectList;
325   Объявляет — bool bObjectsReplaced = false;
327   Объявляет — FObjectPropertyNode* RootObjectPropertyNode = static_cast<FObjectPropertyNode*>(RootPropertyNode.Get());
330   Цикл — for ( TPropObjectIterator Itor(RootObjectPropertyNode->ObjectIterator() ); Itor; ++Itor )
332     Объявляет — UObject* Replacement = OldToNewObjectMap.FindRef( Itor->Get(true) );
333     Если ( Replacement )
335       Записывает в bObjectsReplaced значение true
336       Вызывает NewObjectList.Add( Replacement )
338     Иначе
340       Вызывает NewObjectList.Add( Itor->Get() )
345   Если ( bObjectsReplaced )
347     Вызывает SetObject( NewObjectList[0] )
```

<a id="sym-1082071"></a>

## SSingleProperty::RemoveDeletedObjects

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 352 · function

```
void SSingleProperty::RemoveDeletedObjects(const TArray<UObject * > & DeletedObjects)
```

AST · строки 352–369

```
355 Если ( HasValidProperty() && RootPropertyNode->GetPropertyType() == FComplexPropertyNode::EPT_Object )
357   Объявляет — FObjectPropertyNode* RootObjectPropertyNode = static_cast<FObjectPropertyNode*>(RootPropertyNode.Get());
360   Цикл — for ( TPropObjectIterator Itor(RootObjectPropertyNode->ObjectIterator() ); Itor; ++Itor )
362     Если ( DeletedObjects.Contains( Itor->Get() ) )
364       Вызывает SetObject( NULL )
365       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1082072"></a>

## SSingleProperty::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 371 · function

```
void SSingleProperty::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha)
```

AST · строки 371–415

```
373 Если ( HasValidProperty() )
375   Объявляет — TSharedRef<FPropertyNode> Node = PropertyEditor->GetPropertyNode();
376   Вызывает check( &Node.Get() == ValueNode.Get() )
377   Объявляет — FProperty* Property = Node->GetProperty();
378   Вызывает check(Property)
380   Объявляет — FReadAddressList ReadAddresses;
381   Вызывает Node->GetReadAddress( false, ReadAddresses, false )
384   Объявляет — TOptional<FLinearColor> DefaultColor;
385   Объявляет — bool bClampValue = false;
386   Если ( ReadAddresses.Num() )
388     Объявляет — const uint8* Addr = ReadAddresses.GetAddress(0);
389     Если ( Addr )
391       Если ( CastField<FStructProperty>(Property)->Struct->GetFName() == NAME_Color )
393         Записывает в DefaultColor значение *reinterpret_cast<const FColor*>(Addr)
394         Записывает в bClampValue значение true
396       Иначе
398         Вызывает check( CastField<FStructProperty>(Property)->Struct->GetFName() == NAME_LinearColor )
399         Записывает в DefaultColor значение *reinterpret_cast<const FLinearColor*>(Addr)
404   Если (DefaultColor.IsSet())
406     Объявляет — FColorPickerArgs PickerArgs = FColorPickerArgs(DefaultColor.GetValue(), FOnLinearColorValueChanged::CreateSP(this, &SSingleProperty::SetColorPropertyFromColorPicker));
407     Записывает в PickerArgs.ParentWidget значение AsShared()
408     Записывает в PickerArgs.bUseAlpha значение bUseAlpha
409     Записывает в PickerArgs.bClampValue значение bClampValue
410     Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
412     Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-1082073"></a>

## SSingleProperty::SetColorPropertyFromColorPicker

Source/Editor/PropertyEditor/Private/SSingleProperty.cpp, строка 417 · function

```
void SSingleProperty::SetColorPropertyFromColorPicker(FLinearColor NewColor)
```

AST · строки 417–436

```
419 Если ( HasValidProperty() )
421   Объявляет — FProperty* NodeProperty = ValueNode->GetProperty();
422   Вызывает check(NodeProperty)
423   Вызывает check(GetPropertyHandle())
425   Если (CastField<FStructProperty>(NodeProperty)->Struct->GetFName() == NAME_Color)
427     Объявляет — const bool bSRGB = true;
428     Объявляет — FColor NewFColor = NewColor.ToFColor(bSRGB);
429     Вызывает ensure(GetPropertyHandle()->SetValueFromFormattedString(NewFColor.ToString(), EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
431   Иначе
433     Вызывает ensure(GetPropertyHandle()->SetValueFromFormattedString(NewColor.ToString(), EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-1082074"></a>

## SSingleProperty::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 20 · function

```
SSingleProperty::SLATE_BEGIN_ARGS(SSingleProperty)
```

AST · строки 20–29

```
21 Инициализирует — : _Object(NULL) , _StructData(NULL) , _NotifyHook( NULL ) , _PropertyFont( FAppStyle::GetFontStyle( PropertyEditorConstants::PropertyFontStyle ) ) , _NamePlacement( EPropertyNamePlacement::Left ) , _NameOverride() , _bShouldHideAssetThumbnail(false) , _bShouldHideResetToDefault(false)
29 Пустое тело функции.
```

<a id="sym-1082075"></a>

## SSingleProperty::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 31 · prototype

```
SSingleProperty::SLATE_ARGUMENT(UObject *,Object)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1082076"></a>

## SSingleProperty::HasValidProperty

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 45 · function

```
bool SSingleProperty::HasValidProperty() const
```

AST · строки 45–45

```
45 Возвращает (RootPropertyNode.IsValid() || RootPropertyNode) && ValueNode.IsValid()
```

<a id="sym-1082077"></a>

## SSingleProperty::SetObject

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 46 · prototype

```
void SSingleProperty::SetObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082066)

<a id="sym-1082078"></a>

## SSingleProperty::SetStruct

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 47 · prototype

```
void SSingleProperty::SetStruct(const TSharedPtr<IStructureDataProvider> & InStruct)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082067)

<a id="sym-1082079"></a>

## SSingleProperty::SetOnPropertyValueChanged

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 48 · prototype

```
void SSingleProperty::SetOnPropertyValueChanged(const FSimpleDelegate & InOnPropertyValueChanged)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082069)

<a id="sym-1082080"></a>

## SSingleProperty::ReplaceObjects

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 55 · prototype

```
void SSingleProperty::ReplaceObjects(const TMap<UObject *,UObject * > & OldToNewObjectMap)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082070)

Комментарий исходника

```
Replaces objects being observed by the view with new objects

@param OldToNewObjectMap	Mapping from objects to replace to their replacement
```

<a id="sym-1082081"></a>

## SSingleProperty::RemoveDeletedObjects

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 62 · prototype

```
void SSingleProperty::RemoveDeletedObjects(const TArray<UObject * > & DeletedObjects)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082071)

Комментарий исходника

```
Removes objects from the view because they are about to be deleted

@param DeletedObjects	The objects to delete
```

<a id="sym-1082082"></a>

## SSingleProperty::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 65 · prototype

```
void SSingleProperty::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082072)

Комментарий исходника

```
Creates a color picker window for a property node
```

<a id="sym-1082083"></a>

## SSingleProperty::GetNotifyHook

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 68 · function

```
FNotifyHook * SSingleProperty::GetNotifyHook() const
```

AST · строки 68–68

```
68 Возвращает NotifyHook
```

<a id="sym-1082084"></a>

## SSingleProperty::GetPropertyHandle

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 70 · function

```
TSharedPtr<IPropertyHandle> SSingleProperty::GetPropertyHandle() const
```

AST · строки 70–70

```
70 Возвращает PropertyHandle
```

<a id="sym-1082085"></a>

## SSingleProperty::SetColorPropertyFromColorPicker

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 77 · prototype

```
void SSingleProperty::SetColorPropertyFromColorPicker(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082073)

Комментарий исходника

```
Sets the color if this is a color property

@param NewColor The color to set
```

<a id="sym-1082086"></a>

## SSingleProperty::GeneratePropertyCustomization

Source/Editor/PropertyEditor/Private/SSingleProperty.h, строка 84 · prototype

```
bool SSingleProperty::GeneratePropertyCustomization()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082068)

Комментарий исходника

```
Generates the SingleProperty customization

@return true if valid property and widget has been generated
```

<a id="sym-1082087"></a>

## SStandaloneCustomizedValueWidget::Construct

Source/Editor/PropertyEditor/Private/SStandaloneCustomizedValueWidget.cpp, строка 8 · function

```
void SStandaloneCustomizedValueWidget::Construct(const FArguments & InArgs,TSharedPtr<IPropertyTypeCustomization> InCustomizationInterface,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 8–23

```
11 Записывает в ParentCategory значение InArgs._ParentCategory
13 Записывает в CustomizationInterface значение InCustomizationInterface
14 Записывает в PropertyHandle значение InPropertyHandle
15 Записывает в CustomPropertyWidget значение MakeShared<FDetailWidgetRow>()
17 Вызывает CustomizationInterface->CustomizeHeader(InPropertyHandle, *CustomPropertyWidget, *this)
19 Операция — ChildSlot [ CustomPropertyWidget->ValueWidget.Widget ]
```

<a id="sym-1082088"></a>

## SStandaloneCustomizedValueWidget::GetThumbnailPool

Source/Editor/PropertyEditor/Private/SStandaloneCustomizedValueWidget.cpp, строка 25 · function

```
TSharedPtr<FAssetThumbnailPool> SStandaloneCustomizedValueWidget::GetThumbnailPool() const
```

AST · строки 25–29

```
27 Объявляет — TSharedPtr<FDetailCategoryImpl> ParentCategoryPinned = ParentCategory.Pin();
28 Возвращает ParentCategoryPinned.IsValid() ? ParentCategoryPinned->GetParentLayout().GetThumbnailPool() : nullptr
```

<a id="sym-1082089"></a>

## SStructureDetailsView::~SStructureDetailsView

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 20 · function

```
SStructureDetailsView::~SStructureDetailsView()
```

AST · строки 20–28

```
22 Объявляет — auto RootNodeLocal = GetRootNode();
24 Если (RootNodeLocal.IsValid())
26   Вызывает SaveExpandedItems(RootNodeLocal.ToSharedRef())
```

<a id="sym-1082090"></a>

## SStructureDetailsView::GetBaseScriptStruct

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 30 · function

```
UStruct * SStructureDetailsView::GetBaseScriptStruct() const
```

AST · строки 30–34

```
32 Объявляет — const UStruct* Struct = StructProvider.IsValid() ? StructProvider->GetBaseStructure() : nullptr;
33 Возвращает const_cast<UStruct*>(Struct)
```

<a id="sym-1082091"></a>

## SStructureDetailsView::Construct

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 36 · function

```
void SStructureDetailsView::Construct(const FArguments & InArgs)
```

AST · строки 36–228

```
38 Записывает в DetailsViewArgs значение InArgs._DetailsViewArgs
40 Вызывает ColumnSizeData.SetValueColumnWidth(DetailsViewArgs.ColumnWidth)
41 Вызывает ColumnSizeData.SetRightColumnMinWidth(DetailsViewArgs.RightColumnMinWidth)
43 Записывает в CustomName значение InArgs._CustomName
45 Вызывает BindCommands()
49 Вызывает RootNodes.Empty(1)
50 Вызывает RootNodes.Add(MakeShareable(new FStructurePropertyNode))
52 Записывает в PropertyUtilities значение MakeShareable( new FPropertyDetailsUtilities( *this ) )
53 Записывает в PropertyGenerationUtilities значение MakeShareable(new FDetailsViewPropertyGenerationUtilities(*this))
55 Объявляет — TSharedRef<SScrollBar> ExternalScrollbar = SNew(SScrollBar);
58 Вызывает ExternalScrollbar->SetVisibility( TAttribute<EVisibility>(this, &SStructureDetailsView::GetScrollBarVisibility) )
60 Объявляет — FMenuBuilder DetailViewOptions(true, InternalCommands);
62 Объявляет — FUIAction ShowOnlyModifiedAction( FExecuteAction::CreateSP(this, &SStructureDetailsView::OnShowOnlyModifiedClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStructureDetailsView::IsShowOnlyModifiedChecked) );
68 Если (DetailsViewArgs.bShowModifiedPropertiesOption)
70   Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowOnlyModified", "Show Only Modified Properties"), LOCTEXT("ShowOnlyModified_ToolTip", "Displays only properties which have been changed from their default"), FSlateIcon(), ShowOnlyModifiedAction, NAME_None, EUserInterfaceActionType::Check )
79 Если (DetailsViewArgs.bShowKeyablePropertiesOption)
81   Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowOnlyKeyable", "Show Only Keyable Properties"), LOCTEXT("ShowOnlyKeyable_ToolTip", "Displays only properties which are keyable"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SStructureDetailsView::OnShowKeyableClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStructureDetailsView::IsShowKeyableChecked) ), NAME_None, EUserInterfaceActionType::Check )
94 Если (DetailsViewArgs.bShowAnimatedPropertiesOption)
96   Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowAnimated", "Show Only Animated Properties"), LOCTEXT("ShowAnimated_ToolTip", "Displays only properties which are animated (have tracks)"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SStructureDetailsView::OnShowAnimatedClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStructureDetailsView::IsShowAnimatedChecked) ), NAME_None, EUserInterfaceActionType::Check )
109 Объявляет — FUIAction ShowAllAdvancedAction( FExecuteAction::CreateSP(this, &SStructureDetailsView::OnShowAllAdvancedClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStructureDetailsView::IsShowAllAdvancedChecked) );
115 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowAllAdvanced", "Show All Advanced Details"), LOCTEXT("ShowAllAdvanced_ToolTip", "Shows all advanced detail sections in each category"), FSlateIcon(), ShowAllAdvancedAction, NAME_None, EUserInterfaceActionType::Check )
125 Вызывает DetailViewOptions.AddMenuEntry(FPropertyEditorCommands::Get().CollapseAll)
126 Вызывает DetailViewOptions.AddMenuEntry(FPropertyEditorCommands::Get().ExpandAll)
128 Объявляет — TSharedRef<SHorizontalBox> FilterBoxRow = SNew( SHorizontalBox ) .Visibility(this, &SStructureDetailsView::GetFilterBoxVisibility) +SHorizontalBox::Slot() .FillWidth( 1 ) .VAlign( VAlign_Center ) .Padding( 6.0f ) [ // Create the search box SAssignNew( SearchBox, SSearchBox ) .OnTextChanged(this, &SStructureDetailsView::OnFilterTextChanged) ];
140 Если (DetailsViewArgs.bShowOptions)
142   Объявляет — const TSharedPtr<SLayeredImage> FilterImage = SNew(SLayeredImage) .Image(FAppStyle::Get().GetBrush("DetailsView.ViewOptions")) .ColorAndOpacity(FSlateColor::UseForeground());
147   Вызывает FilterImage->AddLayer(TAttribute<const FSlateBrush*>( this, &SStructureDetailsView::GetViewOptionsBadgeIcon) )
151   Операция — FilterBoxRow->AddSlot() .Padding(0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SComboButton) .HasDownArrow(false) .ContentPadding(0.0f) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .AddMetaData<FTagMetaData>(FTagMetaData("ViewOptions")) .MenuContent() [ DetailViewOptions.MakeWidget() ] .ButtonContent() [ FilterImage.ToSharedRef() ] ]
174 Вызывает SAssignNew(DetailTree, SDetailTree) .Visibility(this, &SStructureDetailsView::GetTreeVisibility) .TreeItemsSource(&RootTreeNodes) .OnGetChildren(this, &SStructureDetailsView::OnGetChildrenForDetailTree) .OnSetExpansionRecursive(this, &SStructureDetailsView::SetNodeExpansionStateRecursive) .OnGenerateRow(this, &SStructureDetailsView::OnGenerateRowForDetailTree) .OnExpansionChanged(this, &SStructureDetailsView::OnItemExpansionChanged) .SelectionMode(ESelectionMode::None) .ExternalScrollbar(ExternalScrollbar)
184 Объявляет — constexpr float ScrollbarWidth = 16.0f;
186 Операция — ChildSlot [ SNew( SBox ) .Visibility(this, &SStructureDetailsView::GetPropertyEditingVisibility) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding( 2.0f ) [ FilterBoxRow ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f) [ SNew( SOverlay ) + SOverlay::Slot() .Padding(TAttribute<FMargin>::CreateLambda([ExternalScrollbar]() { if (ExternalScrollbar->GetVisibility().IsVisible()) { return FMargin(0.0f, 0.0f, ScrollbarWidth, 0.0f); } return FMargin(); })) [ DetailTree.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Right) [ SNew( SBox ) .WidthOverride( ScrollbarWidth ) [ ExternalScrollbar ] ] ] ] ]
```

<a id="sym-1082092"></a>

## SStructureDetailsView::Construct::__anon3d4becf60102

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 205 · function

```
SStructureDetailsView::Construct::__anon3d4becf60102()
```

Лямбда AST · строки 205–212

```
204 Захват лямбды — [ExternalScrollbar]
206 Если (ExternalScrollbar->GetVisibility().IsVisible())
208   Возвращает FMargin(0.0f, 0.0f, ScrollbarWidth, 0.0f)
211 Возвращает FMargin()
```

<a id="sym-1082093"></a>

## SStructureDetailsView::SetStructureData

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 230 · function

```
void SStructureDetailsView::SetStructureData(TSharedPtr<FStructOnScope> InStructData)
```

AST · строки 230–233

```
232 Вызывает SetStructureProvider(InStructData ? MakeShared<FStructOnScopeStructureDataProvider>(InStructData) : TSharedPtr<IStructureDataProvider>())
```

<a id="sym-1082094"></a>

## SStructureDetailsView::SetStructureProvider

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 235 · function

```
void SStructureDetailsView::SetStructureProvider(TSharedPtr<IStructureDataProvider> InStructProvider)
```

AST · строки 235–282

```
238 Объявляет — TSharedPtr<FComplexPropertyNode> RootNode = GetRootNode();
240 Вызывает SaveExpandedItems(RootNode.ToSharedRef() )
241 Вызывает RootNode->AsStructureNode()->RemoveStructure()
242 Вызывает RootNodesPendingKill.Add(RootNode)
244 Вызывает RootNodes.Empty(1)
245 Вызывает ExpandedDetailNodes.Clear()
247 Записывает в RootNode значение MakeShareable(new FStructurePropertyNode)
248 Вызывает RootNodes.Add(RootNode)
251 Записывает в StructProvider значение InStructProvider
252 Вызывает RootNode->AsStructureNode()->SetStructure(StructProvider)
253 Если (!StructProvider.IsValid())
255   Записывает в bIsLocked значение false
259 Объявляет — TSharedPtr<SColorPicker> ExistingColorPicker = GetColorPicker();
260 Если (ExistingColorPicker.IsValid() && (!ExistingColorPicker->GetOptionalOwningDetailsView().IsValid() || ExistingColorPicker->GetOptionalOwningDetailsView().Get() == this))
264   Вызывает DestroyColorPicker()
265   Записывает в bHasOpenColorPicker значение false
268 Объявляет — FPropertyNodeInitParams InitParams;
269 Записывает в InitParams.ParentNode значение nullptr
270 Записывает в InitParams.Property значение nullptr
271 Записывает в InitParams.ArrayOffset значение 0
272 Записывает в InitParams.ArrayIndex значение INDEX_NONE
273 Записывает в InitParams.bAllowChildren значение true
274 Записывает в InitParams.bForceHiddenPropertyVisibility значение FPropertySettings::Get().ShowHiddenProperties() || DetailsViewArgs.bForceHiddenPropertyVisibility
275 Записывает в InitParams.bCreateCategoryNodes значение false
277 Вызывает RootNode->InitNode(InitParams)
278 Вызывает RootNode->SetDisplayNameOverride(CustomName)
280 Вызывает UpdatePropertyMapsWithItemExpansions()
281 Вызывает UpdateFilteredDetails()
```

<a id="sym-1082095"></a>

## SStructureDetailsView::SetCustomName

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 284 · function

```
void SStructureDetailsView::SetCustomName(const FText & Text)
```

Выполняет присваивание CustomName из Text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 284–287

```
286 Записывает в CustomName значение Text
```

<a id="sym-1082096"></a>

## SStructureDetailsView::ForceRefresh

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 289 · function

```
void SStructureDetailsView::ForceRefresh()
```

AST · строки 289–294

```
291 Вызывает ClearPendingRefreshTimer()
293 Вызывает SetStructureProvider(StructProvider)
```

<a id="sym-1082097"></a>

## SStructureDetailsView::InvalidateCachedState

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 296 · function

```
void SStructureDetailsView::InvalidateCachedState()
```

AST · строки 296–302

```
298 Перебор — for (const TSharedPtr<FComplexPropertyNode>& RootNode : RootNodes)
300   Вызывает RootNode->InvalidateCachedState()
```

<a id="sym-1082098"></a>

## SStructureDetailsView::GetSelectedObjects

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 304 · function

```
const TArray<TWeakObjectPtr<UObject>> & SStructureDetailsView::GetSelectedObjects() const
```

Границы Ctags · строки 304–308

```
306 Объявляет — static const TArray< TWeakObjectPtr<UObject> > DummyRef;
307 Возвращает DummyRef
```

<a id="sym-1082099"></a>

## SStructureDetailsView::GetSelectedActors

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 310 · function

```
const TArray<TWeakObjectPtr<AActor>> & SStructureDetailsView::GetSelectedActors() const
```

Границы Ctags · строки 310–314

```
312 Объявляет — static const TArray< TWeakObjectPtr<AActor> > DummyRef;
313 Возвращает DummyRef
```

<a id="sym-1082100"></a>

## SStructureDetailsView::GetSelectedActorInfo

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 316 · function

```
const FSelectedActorInfo & SStructureDetailsView::GetSelectedActorInfo() const
```

Границы Ctags · строки 316–320

```
318 Объявляет — static const FSelectedActorInfo DummyRef;
319 Возвращает DummyRef
```

<a id="sym-1082101"></a>

## SStructureDetailsView::IsConnected

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 322 · function

```
bool SStructureDetailsView::IsConnected() const
```

AST · строки 322–326

```
324 Объявляет — const FStructurePropertyNode* RootNode = GetRootNode().IsValid() ? GetRootNode()->AsStructureNode() : nullptr;
325 Возвращает StructProvider.IsValid() && StructProvider->IsValid() && RootNode && RootNode->HasValidStructData()
```

<a id="sym-1082102"></a>

## SStructureDetailsView::GetRootNodes

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 328 · function

```
FRootPropertyNodeList & SStructureDetailsView::GetRootNodes()
```

Границы Ctags · строки 328–331

```
330 Возвращает RootNodes
```

<a id="sym-1082103"></a>

## SStructureDetailsView::GetRootNode

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 333 · function

```
TSharedPtr<class FComplexPropertyNode> SStructureDetailsView::GetRootNode()
```

Возвращает результат индексирования RootNodes значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа RootNodes.

AST · строки 333–336

```
335 Возвращает RootNodes[0]
```

<a id="sym-1082104"></a>

## SStructureDetailsView::GetRootNode

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 338 · function

```
const TSharedPtr<class FComplexPropertyNode> SStructureDetailsView::GetRootNode() const
```

Возвращает результат индексирования RootNodes значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа RootNodes.

AST · строки 338–341

```
340 Возвращает RootNodes[0]
```

<a id="sym-1082105"></a>

## SStructureDetailsView::CustomUpdatePropertyMap

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 343 · function

```
void SStructureDetailsView::CustomUpdatePropertyMap(TSharedPtr<FDetailLayoutBuilderImpl> & InDetailLayout)
```

AST · строки 343–359

```
345 Объявляет — FName StructCategoryName = NAME_None;
347 Объявляет — const UStruct* Struct = StructProvider.IsValid() ? StructProvider->GetBaseStructure() : nullptr;
348 Если (Struct)
350   Объявляет — TArray<FName> CategoryNames;
351   Вызывает InDetailLayout->GetCategoryNames(CategoryNames)
353   Объявляет — int32 StructCategoryNameIndex = INDEX_NONE;
354   Вызывает CategoryNames.Find(Struct->GetFName(), StructCategoryNameIndex)
355   Записывает в StructCategoryName значение StructCategoryNameIndex != INDEX_NONE ? CategoryNames[StructCategoryNameIndex] : NAME_None
358 Вызывает InDetailLayout->DefaultCategory(StructCategoryName).SetDisplayName(NAME_None, CustomName)
```

<a id="sym-1082106"></a>

## SStructureDetailsView::GetPropertyEditingVisibility

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 361 · function

```
EVisibility SStructureDetailsView::GetPropertyEditingVisibility() const
```

AST · строки 361–365

```
363 Объявляет — const FStructurePropertyNode* RootNode = GetRootNode().IsValid() ? GetRootNode()->AsStructureNode() : nullptr;
364 Возвращает StructProvider.IsValid() && StructProvider->IsValid() && RootNode && RootNode->HasValidStructData() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1082107"></a>

## SStructureDetailsView::GetViewOptionsBadgeIcon

Source/Editor/PropertyEditor/Private/SStructureDetailsView.cpp, строка 367 · function

```
const FSlateBrush * SStructureDetailsView::GetViewOptionsBadgeIcon() const
```

AST · строки 367–377

```
370 Объявляет — const bool bHasBadge = (DetailsViewArgs.bShowModifiedPropertiesOption && IsShowOnlyModifiedChecked()) || (DetailsViewArgs.bShowDifferingPropertiesOption && IsShowOnlyAllowedChecked()) || (DetailsViewArgs.bShowKeyablePropertiesOption && IsShowKeyableChecked()) || (DetailsViewArgs.bShowAnimatedPropertiesOption && IsShowAnimatedChecked());
376 Возвращает bHasBadge ? FAppStyle::Get().GetBrush("Icons.BadgeModified") : nullptr
```

<a id="sym-1082108"></a>

## SStructureDetailsView::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 23 · function

```
SStructureDetailsView::SLATE_BEGIN_ARGS(SStructureDetailsView)
```

AST · строки 23–25

```
24 Инициализирует — : _DetailsViewArgs()
25 Пустое тело функции.
```

<a id="sym-1082109"></a>

## SStructureDetailsView::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 27 · prototype

```
SStructureDetailsView::SLATE_ARGUMENT(FDetailsViewArgs,DetailsViewArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
User defined arguments for the details view
```

<a id="sym-1082110"></a>

## SStructureDetailsView::Construct

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 37 · prototype

```
void SStructureDetailsView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082091)

Комментарий исходника

```
Constructs the property view widgets.
```

<a id="sym-1082111"></a>

## SStructureDetailsView::GetBaseScriptStruct

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 39 · prototype

```
UStruct * SStructureDetailsView::GetBaseScriptStruct() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082090)

<a id="sym-1082112"></a>

## SStructureDetailsView::IsConnected

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 41 · prototype

```
bool SStructureDetailsView::IsConnected() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082101)

<a id="sym-1082113"></a>

## SStructureDetailsView::DontUpdateValueWhileEditing

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 43 · function

```
bool SStructureDetailsView::DontUpdateValueWhileEditing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-1082114"></a>

## SStructureDetailsView::ContainsMultipleTopLevelObjects

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 48 · function

```
bool SStructureDetailsView::ContainsMultipleTopLevelObjects() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-1082115"></a>

## SStructureDetailsView::GetDetailsView

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 57 · function

```
IDetailsView * SStructureDetailsView::GetDetailsView()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 57–60

```
59 Возвращает this
```

<a id="sym-1082116"></a>

## SStructureDetailsView::GetWidget

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 62 · function

```
TSharedPtr<SWidget> SStructureDetailsView::GetWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает AsShared()
```

<a id="sym-1082117"></a>

## SStructureDetailsView::SetStructureData

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 67 · prototype

```
void SStructureDetailsView::SetStructureData(TSharedPtr<FStructOnScope> InStructData)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082093)

<a id="sym-1082118"></a>

## SStructureDetailsView::SetStructureProvider

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 69 · prototype

```
void SStructureDetailsView::SetStructureProvider(TSharedPtr<IStructureDataProvider> StructProvider)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082094)

<a id="sym-1082119"></a>

## SStructureDetailsView::GetOnFinishedChangingPropertiesDelegate

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 71 · function

```
FOnFinishedChangingProperties & SStructureDetailsView::GetOnFinishedChangingPropertiesDelegate()
```

Возвращает результат OnFinishedChangingProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–74

```
73 Возвращает OnFinishedChangingProperties()
```

<a id="sym-1082120"></a>

## SStructureDetailsView::GetStructureProvider

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 76 · function

```
TSharedPtr<const IStructureDataProvider> SStructureDetailsView::GetStructureProvider() const
```

AST · строки 76–76

```
76 Возвращает StructProvider
```

<a id="sym-1082121"></a>

## SStructureDetailsView::ForceRefresh

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 80 · prototype

```
void SStructureDetailsView::ForceRefresh()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082096)

Комментарий исходника

```
Causes the details view to be refreshed (new widgets generated) with the current set of objects
```

<a id="sym-1082122"></a>

## SStructureDetailsView::InvalidateCachedState

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 82 · prototype

```
void SStructureDetailsView::InvalidateCachedState()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082097)

Комментарий исходника

```
Invalidates cached state such as the "revert to default" arrow and edit conditions, without rebuilding the entire panel.
```

<a id="sym-1082123"></a>

## SStructureDetailsView::MoveScrollOffset

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 83 · function

```
void SStructureDetailsView::MoveScrollOffset(int32 DeltaOffset)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1082124"></a>

## SStructureDetailsView::GetSelectedObjects

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 86 · prototype

```
const TArray<TWeakObjectPtr<UObject>> & SStructureDetailsView::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082098)

Комментарий исходника

```
IDetailsView interface
```

<a id="sym-1082125"></a>

## SStructureDetailsView::GetSelectedActors

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 87 · prototype

```
const TArray<TWeakObjectPtr<AActor>> & SStructureDetailsView::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082099)

<a id="sym-1082126"></a>

## SStructureDetailsView::GetSelectedActorInfo

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 88 · prototype

```
const struct FSelectedActorInfo & SStructureDetailsView::GetSelectedActorInfo() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082100)

<a id="sym-1082127"></a>

## SStructureDetailsView::HasClassDefaultObject

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 90 · function

```
bool SStructureDetailsView::HasClassDefaultObject() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–93

```
92 Возвращает false
```

<a id="sym-1082128"></a>

## SStructureDetailsView::SetOnObjectArrayChanged

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 95 · function

```
void SStructureDetailsView::SetOnObjectArrayChanged(FOnObjectArrayChanged OnObjectArrayChangedDelegate)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1082129"></a>

## SStructureDetailsView::SetObjects

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 96 · function

```
void SStructureDetailsView::SetObjects(const TArray<UObject * > & InObjects,bool bForceRefresh=false,bool bOverrideLock=false)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1082130"></a>

## SStructureDetailsView::SetObjects

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 97 · function

```
void SStructureDetailsView::SetObjects(const TArray<TWeakObjectPtr<UObject>> & InObjects,bool bForceRefresh=false,bool bOverrideLock=false)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1082131"></a>

## SStructureDetailsView::SetObject

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 98 · function

```
void SStructureDetailsView::SetObject(UObject * InObject,bool bForceRefresh=false)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1082132"></a>

## SStructureDetailsView::RemoveInvalidObjects

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 99 · function

```
void SStructureDetailsView::RemoveInvalidObjects()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1082133"></a>

## SStructureDetailsView::SetObjectPackageOverrides

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 100 · function

```
void SStructureDetailsView::SetObjectPackageOverrides(const TMap<TWeakObjectPtr<UObject>,TWeakObjectPtr<UPackage>> & InMapping)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1082134"></a>

## SStructureDetailsView::SetRootObjectCustomizationInstance

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 101 · function

```
void SStructureDetailsView::SetRootObjectCustomizationInstance(TSharedPtr<IDetailRootObjectCustomization> InRootObjectCustomization)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1082135"></a>

## SStructureDetailsView::GetRootObjectCustomization

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 102 · function

```
TSharedPtr<class IDetailRootObjectCustomization> SStructureDetailsView::GetRootObjectCustomization() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 102–102

```
102 Возвращает nullptr
```

<a id="sym-1082136"></a>

## SStructureDetailsView::SetObjectFilter

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 103 · function

```
void SStructureDetailsView::SetObjectFilter(TSharedPtr<FDetailsViewObjectFilter> InFilter)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1082137"></a>

## SStructureDetailsView::SetClassViewerFilters

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 104 · function

```
void SStructureDetailsView::SetClassViewerFilters(const TArray<TSharedRef<class IClassViewerFilter>> & InFilters)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1082138"></a>

## SStructureDetailsView::IsGroupFavorite

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 105 · function

```
bool SStructureDetailsView::IsGroupFavorite(FStringView GroupPath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–105

```
105 Возвращает false
```

<a id="sym-1082139"></a>

## SStructureDetailsView::SetGroupFavorite

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 106 · function

```
void SStructureDetailsView::SetGroupFavorite(FStringView GroupPath,bool IsFavorite)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1082140"></a>

## SStructureDetailsView::IsCustomBuilderFavorite

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 107 · function

```
bool SStructureDetailsView::IsCustomBuilderFavorite(FStringView Path) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–107

```
107 Возвращает false
```

<a id="sym-1082141"></a>

## SStructureDetailsView::SetCustomBuilderFavorite

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 108 · function

```
void SStructureDetailsView::SetCustomBuilderFavorite(FStringView Path,bool IsFavorite)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1082142"></a>

## SStructureDetailsView::GetRootNodes

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 111 · prototype

```
FRootPropertyNodeList & SStructureDetailsView::GetRootNodes()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082102)

Комментарий исходника

```
This is required by the base class but there is only ever one root node in a structure details view
```

<a id="sym-1082143"></a>

## SStructureDetailsView::GetRootNode

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 113 · prototype

```
TSharedPtr<class FComplexPropertyNode> SStructureDetailsView::GetRootNode()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082103)

<a id="sym-1082144"></a>

## SStructureDetailsView::GetRootNode

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 114 · prototype

```
const TSharedPtr<class FComplexPropertyNode> SStructureDetailsView::GetRootNode() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082104)

<a id="sym-1082145"></a>

## SStructureDetailsView::SetCustomName

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 116 · prototype

```
void SStructureDetailsView::SetCustomName(const FText & Text)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082095)

<a id="sym-1082146"></a>

## SStructureDetailsView::CustomUpdatePropertyMap

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 120 · prototype

```
void SStructureDetailsView::CustomUpdatePropertyMap(TSharedPtr<FDetailLayoutBuilderImpl> & InDetailLayout)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082105)

<a id="sym-1082147"></a>

## SStructureDetailsView::GetPropertyEditingVisibility

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 122 · prototype

```
EVisibility SStructureDetailsView::GetPropertyEditingVisibility() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082106)

<a id="sym-1082148"></a>

## SStructureDetailsView::GetViewOptionsBadgeIcon

Source/Editor/PropertyEditor/Private/SStructureDetailsView.h, строка 125 · prototype

```
const FSlateBrush * SStructureDetailsView::GetViewOptionsBadgeIcon() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082107)

Комментарий исходника

```
Get the badge for the view options icon (if there are any options active
```

<a id="sym-1082149"></a>

## FStringPrefixTree::~FStringPrefixTree

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 5 · function

```
FStringPrefixTree::~FStringPrefixTree()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает Clear()
```

<a id="sym-1082150"></a>

## FStringPrefixTree::Insert

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 10 · function

```
void FStringPrefixTree::Insert(FStringView ToAdd)
```

AST · строки 10–19

```
12 Если (ToAdd.IsEmpty())
14   Записывает в Root.IsLeaf значение true
15   Завершает вызов без значения
18 Вызывает Root.Insert(ToAdd)
```

<a id="sym-1082151"></a>

## FStringPrefixTree::InsertAll

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 21 · function

```
void FStringPrefixTree::InsertAll(const TArray<FString> & Array)
```

AST · строки 21–27

```
23 Перебор — for (const FString& Entry : Array)
25   Вызывает Insert(Entry)
```

<a id="sym-1082152"></a>

## FStringPrefixTree::InsertAll

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 29 · function

```
void FStringPrefixTree::InsertAll(const TArray<FStringView> & Array)
```

AST · строки 29–35

```
31 Перебор — for (const FStringView& Entry : Array)
33   Вызывает Insert(Entry)
```

<a id="sym-1082153"></a>

## FStringPrefixTree::Remove

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 37 · function

```
void FStringPrefixTree::Remove(FStringView ToRemove)
```

AST · строки 37–46

```
39 Если (ToRemove.IsEmpty())
41   Записывает в Root.IsLeaf значение false
42   Завершает вызов без значения
45 Вызывает Root.Remove(ToRemove)
```

<a id="sym-1082154"></a>

## FStringPrefixTree::Clear

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 48 · function

```
void FStringPrefixTree::Clear()
```

AST · строки 48–53

```
50 Вызывает Root.Children.Reset()
51 Записывает в Root.IsLeaf значение false
52 Записывает в Root.Prefix значение FString()
```

<a id="sym-1082155"></a>

## FStringPrefixTree::Contains

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 55 · function

```
bool FStringPrefixTree::Contains(FStringView ToFind) const
```

AST · строки 55–63

```
57 Если (ToFind.IsEmpty())
59   Возвращает Root.IsLeaf
62 Возвращает Root.Contains(ToFind)
```

<a id="sym-1082156"></a>

## FStringPrefixTree::AnyStartsWith

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 65 · function

```
bool FStringPrefixTree::AnyStartsWith(FStringView Prefix) const
```

AST · строки 65–73

```
67 Если (Prefix.IsEmpty())
69   Возвращает Root.IsLeaf || Root.Children.Num() > 0
72 Возвращает Root.AnyStartsWith(Prefix)
```

<a id="sym-1082157"></a>

## FStringPrefixTree::Size

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 75 · function

```
int32 FStringPrefixTree::Size() const
```

Возвращает результат Root.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Root.Size()
```

<a id="sym-1082158"></a>

## FStringPrefixTree::NumNodes

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 80 · function

```
int32 FStringPrefixTree::NumNodes() const
```

Возвращает результат Root.NumNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Root.NumNodes()
```

<a id="sym-1082159"></a>

## FStringPrefixTree::GetAllEntries

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 85 · function

```
TArray<FString> FStringPrefixTree::GetAllEntries() const
```

AST · строки 85–92

```
87 Объявляет — TArray<FString> Entries;
89 Вызывает Root.GetAllEntries(FString(), Entries)
91 Возвращает MoveTemp(Entries)
```

<a id="sym-1082160"></a>

## FStringPrefixTree::DumpToString

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 94 · function

```
FString FStringPrefixTree::DumpToString() const
```

AST · строки 94–100

```
96 Объявляет — TStringBuilder<512> Builder;
97 Объявляет — TArray<bool, TInlineAllocator<32>> DrawLines;
98 Вызывает Root.DumpToString(Builder, DrawLines, false)
99 Возвращает Builder.ToString()
```

<a id="sym-1082161"></a>

## FStringPrefixTree::FNode::~FNode

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 102 · function

```
FStringPrefixTree::FNode::~FNode()
```

Границы Ctags · строки 102–107

```
104 Вызывает Children.Reset()
105 Вызывает Prefix.Reset()
106 Записывает в IsLeaf значение false
```

<a id="sym-1082162"></a>

## GetCommonPrefixLength

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 109 · function

```
int32 GetCommonPrefixLength(FStringView A,FStringView B)
```

AST · строки 109–120

```
111 Объявляет — int32 CharIdx = 0;
112 Цикл — for (; CharIdx < A.Len() && CharIdx < B.Len(); ++CharIdx)
114   Если (A[CharIdx] != B[CharIdx])
116     Выходит из ближайшего цикла или switch — break;
119 Возвращает CharIdx
```

<a id="sym-1082163"></a>

## FStringPrefixTree::FNode::Insert

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 122 · function

```
void FStringPrefixTree::FNode::Insert(FStringView ToAdd)
```

Границы Ctags · строки 122–203

```
124 Объявляет — bool bAdded = false;
127 Перебор — for (FNode& Child : Children)
129   Объявляет — int32 CharIdx = GetCommonPrefixLength(Child.Prefix, ToAdd);
130   Если (CharIdx > 0)
133     Записывает в bAdded значение true
135     Если (CharIdx == Child.Prefix.Len())
138       Если (CharIdx == ToAdd.Len())
141         Записывает в Child.IsLeaf значение true
142         Выходит из ближайшего цикла или switch — break;
146       Вызывает Child.Insert(ToAdd.RightChop(CharIdx))
151     Иначе
151       Если (CharIdx < Child.Prefix.Len())
157         Объявляет — FNode Split;
158         Записывает в Split.Prefix значение Child.Prefix.RightChop(CharIdx)
159         Вызывает check(Split.Prefix.Len() > 0)
161         Записывает в Split.Children значение MoveTemp(Child.Children)
162         Записывает в Split.IsLeaf значение Child.IsLeaf
164         Вызывает Child.Prefix.LeftInline(CharIdx)
165         Вызывает check(Child.Prefix.Len() > 0)
167         Вызывает Child.Children.Reset()
168         Вызывает Child.Children.Add(MoveTemp(Split))
170         Если (CharIdx < ToAdd.Len())
175           Объявляет — FNode& AddedNode = Child.Children.AddDefaulted_GetRef();
176           Записывает в AddedNode.Prefix значение ToAdd.RightChop(CharIdx)
177           Вызывает check(AddedNode.Prefix.Len() > 0)
179           Записывает в AddedNode.IsLeaf значение true
181           Записывает в Child.IsLeaf значение false
183         Иначе
187           Записывает в Child.IsLeaf значение true
191     Выходит из ближайшего цикла или switch — break;
195 Если (!bAdded)
197   Объявляет — FNode& NewChild = Children.AddDefaulted_GetRef();
198   Записывает в NewChild.Prefix значение ToAdd
199   Вызывает check(NewChild.Prefix.Len() > 0)
201   Записывает в NewChild.IsLeaf значение true
```

<a id="sym-1082164"></a>

## FStringPrefixTree::FNode::Remove

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 208 · function

```
void FStringPrefixTree::FNode::Remove(FStringView ToRemove)
```

Границы Ctags · строки 208–234

```
210 Цикл — for (int32 Idx = 0; Idx < Children.Num(); ++Idx)
212   Объявляет — FNode& Child = Children[Idx];
214   Если (ToRemove.StartsWith(Child.Prefix))
216     Если (ToRemove.Len() == Child.Prefix.Len())
219       Записывает в Child.IsLeaf значение false
221     Иначе
223       Вызывает Child.Remove(ToRemove.RightChop(Child.Prefix.Len()))
226     Если (Child.CanPrune())
228       Вызывает Children.RemoveAt(Idx)
231     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1082165"></a>

## FStringPrefixTree::FNode::Contains

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 236 · function

```
bool FStringPrefixTree::FNode::Contains(FStringView ToFind) const
```

Границы Ctags · строки 236–253

```
238 Перебор — for (const FNode& Child : Children)
240   Если (ToFind.StartsWith(Child.Prefix))
242     Если (Child.Prefix.Len() == ToFind.Len())
245       Возвращает Child.IsLeaf
248     Возвращает Child.Contains(ToFind.RightChop(Child.Prefix.Len()))
252 Возвращает false
```

<a id="sym-1082166"></a>

## FStringPrefixTree::FNode::AnyStartsWith

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 255 · function

```
bool FStringPrefixTree::FNode::AnyStartsWith(FStringView ToFind) const
```

Границы Ctags · строки 255–274

```
257 Перебор — for (const FNode& Child : Children)
259   Объявляет — int32 CharIdx = GetCommonPrefixLength(Child.Prefix, ToFind);
260   Если (CharIdx > 0)
262     Если (CharIdx <= Child.Prefix.Len())
265       Возвращает true
268     Возвращает Child.AnyStartsWith(ToFind.RightChop(Child.Prefix.Len()))
273 Возвращает false
```

<a id="sym-1082167"></a>

## FStringPrefixTree::FNode::GetAllEntries

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 276 · function

```
void FStringPrefixTree::FNode::GetAllEntries(const FString & CurrentPrefix,TArray<FString> & OutEntries) const
```

Границы Ctags · строки 276–289

```
278 Объявляет — FString NewPrefix = CurrentPrefix + Prefix;
280 Если (IsLeaf)
282   Вызывает OutEntries.Add(NewPrefix)
285 Перебор — for (const FNode& Child : Children)
287   Вызывает Child.GetAllEntries(NewPrefix, OutEntries)
```

<a id="sym-1082168"></a>

## FStringPrefixTree::FNode::Size

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 291 · function

```
int32 FStringPrefixTree::FNode::Size() const
```

Границы Ctags · строки 291–304

```
293 Объявляет — int32 Result = 0;
294 Перебор — for (const FNode& Child : Children)
297   Если (Child.IsLeaf)
299     Операция — ++Result
301   Обновляет Result операцией += с Child.Size()
303 Возвращает Result
```

<a id="sym-1082169"></a>

## FStringPrefixTree::FNode::NumNodes

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 306 · function

```
int32 FStringPrefixTree::FNode::NumNodes() const
```

Границы Ctags · строки 306–314

```
308 Объявляет — int32 Result = 1;
309 Перебор — for (const FNode& Child : Children)
311   Обновляет Result операцией += с Child.NumNodes()
313 Возвращает Result
```

<a id="sym-1082170"></a>

## FStringPrefixTree::FNode::DumpToString

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 316 · function

```
void FStringPrefixTree::FNode::DumpToString(FStringBuilderBase & Builder,TArray<bool,TInlineAllocator<32>> & DrawLines,bool bLastChild) const
```

Границы Ctags · строки 316–363

```
318 Цикл — for (int32 Level = 0; Level < DrawLines.Num(); ++Level)
320   Если (DrawLines[Level])
322     Обновляет Builder операцией += с TEXT("|")
324   Иначе
326     Обновляет Builder операцией += с TEXT(" ")
329   Если (Level != DrawLines.Num() - 1)
331     Обновляет Builder операцией += с TEXT(" ")
335 Если (bLastChild)
337   Записывает в DrawLines.Last() значение false
340 Если (Prefix.IsEmpty())
342   Обновляет Builder операцией += с TEXT("\"\"")
344 Иначе
346   Обновляет Builder операцией += с TEXT("- ")
347   Обновляет Builder операцией += с Prefix
350 Если (IsLeaf)
352   Обновляет Builder операцией += с TEXT("*")
355 Обновляет Builder операцией += с TEXT("\n")
357 Цикл — for (int32 Idx = 0; Idx < Children.Num(); ++Idx)
359   Вызывает DrawLines.Push(true)
360   Вызывает Children[Idx].DumpToString(Builder, DrawLines, Idx == Children.Num() - 1)
361   Вызывает DrawLines.Pop()
```

<a id="sym-1082171"></a>

## FStringPrefixTree::FNode::CanPrune

Source/Editor/PropertyEditor/Private/StringPrefixTree.cpp, строка 366 · function

```
bool FStringPrefixTree::FNode::CanPrune() const
```

Границы Ctags · строки 366–382

```
368 Если (IsLeaf)
370   Возвращает false
373 Перебор — for (const FNode& Child : Children)
375   Если (!Child.CanPrune())
377     Возвращает false
381 Возвращает true
```

<a id="sym-1082172"></a>

## FStringPrefixTree::FStringPrefixTree

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 29 · prototype

```
FStringPrefixTree::FStringPrefixTree()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1082173"></a>

## FStringPrefixTree::~FStringPrefixTree

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 30 · prototype

```
FStringPrefixTree::~FStringPrefixTree()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082149)

<a id="sym-1082174"></a>

## FStringPrefixTree::Insert

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 35 · prototype

```
void FStringPrefixTree::Insert(FStringView ToAdd)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082150)

Комментарий исходника

```
Insert the given string into the tree.
```

<a id="sym-1082175"></a>

## FStringPrefixTree::InsertAll

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 40 · prototype

```
void FStringPrefixTree::InsertAll(const TArray<FString> & Array)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082151)

Комментарий исходника

```
Insert all the strings in the array.
```

<a id="sym-1082176"></a>

## FStringPrefixTree::InsertAll

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 45 · prototype

```
void FStringPrefixTree::InsertAll(const TArray<FStringView> & Array)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082152)

Комментарий исходника

```
Insert all the strings in the array.
```

<a id="sym-1082177"></a>

## FStringPrefixTree::Remove

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 50 · prototype

```
void FStringPrefixTree::Remove(FStringView ToRemove)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082153)

Комментарий исходника

```
Remove an entry. This can fragment the tree and should be avoided.
```

<a id="sym-1082178"></a>

## FStringPrefixTree::Clear

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 55 · prototype

```
void FStringPrefixTree::Clear()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082154)

Комментарий исходника

```
Clear the tree.
```

<a id="sym-1082179"></a>

## FStringPrefixTree::Contains

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 60 · prototype

```
bool FStringPrefixTree::Contains(FStringView Entry) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082155)

Комментарий исходника

```
Does the tree contain the given entry?
```

<a id="sym-1082180"></a>

## FStringPrefixTree::AnyStartsWith

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 66 · prototype

```
bool FStringPrefixTree::AnyStartsWith(FStringView Prefix) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082156)

Комментарий исходника

```
Does any entry start with the given prefix.
Eg. if the tree contains "Foobar", this would return true if given "Foo".
```

<a id="sym-1082181"></a>

## FStringPrefixTree::Size

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 72 · prototype

```
int32 FStringPrefixTree::Size() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082157)

Комментарий исходника

```
Returns the number of leaf entries in the tree.
Equivalent to the number of items added via Insert() or InsertAll().
```

<a id="sym-1082182"></a>

## FStringPrefixTree::GetAllEntries

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 77 · prototype

```
TArray<FString> FStringPrefixTree::GetAllEntries() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082159)

Комментарий исходника

```
Dump all leaf nodes into an array.
```

<a id="sym-1082183"></a>

## FStringPrefixTree::NumNodes

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 83 · prototype

```
int32 FStringPrefixTree::NumNodes() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082158)

Комментарий исходника

```
For testing and debugging.
The number of internal nodes. This is a different (usually larger) number than the number of entries.
```

<a id="sym-1082184"></a>

## FStringPrefixTree::DumpToString

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 89 · prototype

```
FString FStringPrefixTree::DumpToString() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082160)

Комментарий исходника

```
For testing and debugging.
Pretty prints the internal tree structure as a string.
```

<a id="sym-1082185"></a>

## FStringPrefixTree::FNode::FNode

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 99 · prototype

```
FStringPrefixTree::FNode::FNode()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1082186"></a>

## FStringPrefixTree::FNode::~FNode

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 100 · prototype

```
FStringPrefixTree::FNode::~FNode()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082161)

<a id="sym-1082187"></a>

## FStringPrefixTree::FNode::Insert

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 102 · prototype

```
void FStringPrefixTree::FNode::Insert(FStringView ToAdd)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082163)

<a id="sym-1082188"></a>

## FStringPrefixTree::FNode::Remove

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 103 · prototype

```
void FStringPrefixTree::FNode::Remove(FStringView ToRemove)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082164)

<a id="sym-1082189"></a>

## FStringPrefixTree::FNode::Contains

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 104 · prototype

```
bool FStringPrefixTree::FNode::Contains(FStringView ToFind) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082165)

<a id="sym-1082190"></a>

## FStringPrefixTree::FNode::AnyStartsWith

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 105 · prototype

```
bool FStringPrefixTree::FNode::AnyStartsWith(FStringView ToFind) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082166)

<a id="sym-1082191"></a>

## FStringPrefixTree::FNode::Size

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 106 · prototype

```
int32 FStringPrefixTree::FNode::Size() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082168)

<a id="sym-1082192"></a>

## FStringPrefixTree::FNode::NumNodes

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 108 · prototype

```
int32 FStringPrefixTree::FNode::NumNodes() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082169)

<a id="sym-1082193"></a>

## FStringPrefixTree::FNode::GetAllEntries

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 109 · prototype

```
void FStringPrefixTree::FNode::GetAllEntries(const FString & CurrentPrefix,TArray<FString> & OutEntries) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082167)

<a id="sym-1082194"></a>

## FStringPrefixTree::FNode::DumpToString

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 110 · prototype

```
void FStringPrefixTree::FNode::DumpToString(FStringBuilderBase & Builder,TArray<bool,TInlineAllocator<32>> & DrawLines,bool bLastChild) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082170)

<a id="sym-1082195"></a>

## FStringPrefixTree::FNode::CanPrune

Source/Editor/PropertyEditor/Private/StringPrefixTree.h, строка 114 · prototype

```
bool FStringPrefixTree::FNode::CanPrune() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082171)

Комментарий исходника

```
we can prune any node that is not a leaf and does not contain any children which are leaves anymore
```

<a id="sym-1082196"></a>

## FStringPrefixTreeTests_Insert::RunTest

Source/Editor/PropertyEditor/Private/StringPrefixTreeTests.cpp, строка 10 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringPrefixTreeTests_Insert,"StringPrefixTree.Insert",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FStringPrefixTreeTests_Insert::RunTest(const FString & Parameters)
```

AST · строки 10–88

```
12 Объявляет — FStringPrefixTree Tree;
14 Вызывает Tree.Insert(TEXT("Foobar"))
16 Вызывает TestEqual(TEXT("One"), Tree.Size(), 1)
17 Вызывает TestEqual(TEXT("One"), Tree.NumNodes(), 2)
18 Вызывает TestTrue(TEXT("One"), Tree.Contains(TEXT("Foobar")))
21 Вызывает Tree.Insert(TEXT("Foo"))
23 Вызывает TestEqual(TEXT("Two"), Tree.Size(), 2)
24 Вызывает TestEqual(TEXT("Two"), Tree.NumNodes(), 3)
25 Вызывает TestTrue(TEXT("Two"), Tree.Contains(TEXT("Foo")))
26 Вызывает TestTrue(TEXT("Two"), Tree.Contains(TEXT("Foobar")))
27 Вызывает TestFalse(TEXT("Two"), Tree.Contains(TEXT("Fo")))
28 Вызывает TestFalse(TEXT("Two"), Tree.Contains(TEXT("Foob")))
31 Вызывает Tree.Insert(TEXT("Foo"))
32 Вызывает TestEqual(TEXT("Two"), Tree.Size(), 2)
33 Вызывает TestEqual(TEXT("Two"), Tree.NumNodes(), 3)
36 Вызывает Tree.Insert(TEXT("Foobar"))
37 Вызывает TestEqual(TEXT("Two"), Tree.Size(), 2)
38 Вызывает TestEqual(TEXT("Two"), Tree.NumNodes(), 3)
42 Вызывает Tree.Clear()
44 Вызывает TestEqual(TEXT("Cleared"), Tree.Size(), 0)
46 Вызывает Tree.Insert(TEXT("Foo"))
48 Вызывает TestEqual(TEXT("One"), Tree.Size(), 1)
49 Вызывает TestTrue(TEXT("One"), Tree.Contains(TEXT("Foo")))
51 Вызывает Tree.Insert(TEXT("Foobar"))
53 Вызывает TestEqual(TEXT("Two"), Tree.Size(), 2)
54 Вызывает TestTrue(TEXT("Two"), Tree.Contains(TEXT("Foo")))
55 Вызывает TestTrue(TEXT("Two"), Tree.Contains(TEXT("Foobar")))
56 Вызывает TestFalse(TEXT("Two"), Tree.Contains(TEXT("Fo")))
57 Вызывает TestFalse(TEXT("Two"), Tree.Contains(TEXT("Foob")))
59 Вызывает Tree.Insert(TEXT("Foobaz"))
61 Вызывает TestEqual(TEXT("Three"), Tree.Size(), 3)
62 Вызывает TestTrue(TEXT("Three"), Tree.Contains(TEXT("Foobar")))
63 Вызывает TestTrue(TEXT("Three"), Tree.Contains(TEXT("Foobaz")))
64 Вызывает TestFalse(TEXT("Three"), Tree.Contains(TEXT("Fooba")))
66 Вызывает Tree.Insert(TEXT("Foobar.Foo"))
68 Вызывает TestEqual(TEXT("Four"), Tree.Size(), 4)
69 Вызывает TestEqual(TEXT("Four"), Tree.NumNodes(), 6)
70 Вызывает TestTrue(TEXT("Four"), Tree.Contains(TEXT("Foobar.Foo")))
71 Вызывает TestTrue(TEXT("Four"), Tree.Contains(TEXT("Foobaz")))
72 Вызывает TestTrue(TEXT("Four"), Tree.Contains(TEXT("Foobar")))
73 Вызывает TestFalse(TEXT("Four"), Tree.Contains(TEXT("Foobar.")))
75 Вызывает Tree.Insert(TEXT("Foobar"))
77 Вызывает TestEqual(TEXT("Four"), Tree.Size(), 4)
78 Вызывает TestEqual(TEXT("Four"), Tree.NumNodes(), 6)
80 Вызывает Tree.Insert(TEXT("Bar"))
81 Вызывает Tree.Insert(TEXT("Bar.Foo"))
83 Вызывает TestEqual(TEXT("Six"), Tree.Size(), 6)
84 Вызывает TestTrue(TEXT("Six"), Tree.Contains(TEXT("Bar.Foo")))
85 Вызывает TestTrue(TEXT("Six"), Tree.Contains(TEXT("Bar")))
87 Возвращает true
```

<a id="sym-1082197"></a>

## FStringPrefixTreeTests_Fuzz::RunTest

Source/Editor/PropertyEditor/Private/StringPrefixTreeTests.cpp, строка 92 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringPrefixTreeTests_Fuzz,"StringPrefixTree.Fuzz",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FStringPrefixTreeTests_Fuzz::RunTest(const FString & Parameters)
```

AST · строки 92–126

```
94 Объявляет — const int32 MAX_STRINGS = 1000;
96 Объявляет — TArray<FString> Added;
97 Вызывает Added.Reserve(MAX_STRINGS)
99 Объявляет — FStringPrefixTree Tree;
101 Объявляет — FString Current;
102 Вызывает Current.Reserve(MAX_STRINGS)
104 Цикл — for (int32 Idx = 0; Idx < MAX_STRINGS; ++Idx)
106   Объявляет — TCHAR ToAdd = TEXT('A') + (TCHAR) FMath::RandRange(0, 25);
108   Объявляет — int32 Where = FMath::RandRange(0, Current.Len());
109   Вызывает Current.InsertAt(Where, ToAdd)
111   Вызывает Tree.Insert(Current)
112   Вызывает Added.Add(Current)
114   Вызывает TestEqual(TEXT("Size"), Tree.Size(), Added.Num())
117 Перебор — for (const FString& Str : Added)
119   Вызывает TestTrue(TEXT("Contains"), Tree.Contains(Str))
122 Объявляет — TArray<FString> Actual = Tree.GetAllEntries();
123 Вызывает TestEqual(TEXT("GetAllEntries"), Actual.Num(), Tree.Size())
125 Возвращает true
```

<a id="sym-1082198"></a>

## FStringPrefixTreeTests_Contains::RunTest

Source/Editor/PropertyEditor/Private/StringPrefixTreeTests.cpp, строка 130 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringPrefixTreeTests_Contains,"StringPrefixTree.Contains",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FStringPrefixTreeTests_Contains::RunTest(const FString & Parameters)
```

AST · строки 130–195

```
132 Объявляет — FStringPrefixTree Tree;
134 Вызывает TestFalse(TEXT("Zero"), Tree.Contains(TEXT("")))
136 Вызывает Tree.Insert(TEXT("Foobar"))
138 Вызывает TestEqual(TEXT("One"), Tree.Size(), 1)
140 Объявляет — auto ContainsMatch = [](const FStringPrefixTree& Tree, const FString& Value) { TArray<FString> Entries = Tree.GetAllEntries(); return Tree.Contains(Value) == Entries.Contains(Value); };
146 Вызывает TestTrue(TEXT("One"), Tree.Contains(TEXT("Foobar")))
148 Вызывает Tree.Insert(TEXT("Foo"))
150 Вызывает TestEqual(TEXT("Two"), Tree.Size(), 2)
151 Вызывает TestTrue(TEXT("Two"), ContainsMatch(Tree, TEXT("Foo")))
152 Вызывает TestTrue(TEXT("Two"), ContainsMatch(Tree, TEXT("Foobar")))
153 Вызывает TestTrue(TEXT("Two"), ContainsMatch(Tree, TEXT("Fo")))
154 Вызывает TestTrue(TEXT("Two"), ContainsMatch(Tree, TEXT("Foob")))
158 Вызывает Tree.Clear()
160 Вызывает TestEqual(TEXT("Cleared"), Tree.Size(), 0)
162 Вызывает Tree.Insert(TEXT("Foo"))
164 Вызывает TestEqual(TEXT("One"), Tree.Size(), 1)
165 Вызывает TestTrue(TEXT("One"), ContainsMatch(Tree, TEXT("Foo")))
167 Вызывает Tree.Insert(TEXT("Foobar"))
169 Вызывает TestEqual(TEXT("Two"), Tree.Size(), 2)
170 Вызывает TestTrue(TEXT("Two"), ContainsMatch(Tree, TEXT("Foo")))
171 Вызывает TestTrue(TEXT("Two"), ContainsMatch(Tree, TEXT("Foobar")))
172 Вызывает TestTrue(TEXT("Two"), ContainsMatch(Tree, TEXT("Fo")))
173 Вызывает TestTrue(TEXT("Two"), ContainsMatch(Tree, TEXT("Foob")))
175 Вызывает Tree.Insert(TEXT("Foobaz"))
177 Вызывает TestEqual(TEXT("Two"), Tree.Size(), 3)
178 Вызывает TestTrue(TEXT("Three"), ContainsMatch(Tree, TEXT("Foobar")))
179 Вызывает TestTrue(TEXT("Three"), ContainsMatch(Tree, TEXT("Foobaz")))
181 Вызывает Tree.Insert(TEXT("Foobar.Foo"))
183 Вызывает TestEqual(TEXT("Four"), Tree.Size(), 4)
184 Вызывает TestTrue(TEXT("Four"), ContainsMatch(Tree, TEXT("Foobar.Foo")))
185 Вызывает TestTrue(TEXT("Four"), ContainsMatch(Tree, TEXT("Foobaz")))
186 Вызывает TestTrue(TEXT("Four"), ContainsMatch(Tree, TEXT("Foobar")))
187 Вызывает TestTrue(TEXT("Four"), ContainsMatch(Tree, TEXT("Foobar.")))
189 Вызывает Tree.Insert(TEXT(""))
191 Вызывает TestTrue(TEXT("Five"), Tree.Contains(TEXT("")))
192 Вызывает TestTrue(TEXT("Five"), ContainsMatch(Tree, TEXT("")))
194 Возвращает true
```

<a id="sym-1082199"></a>

## FStringPrefixTreeTests_Contains::RunTest::__anon3b3faa590102

Source/Editor/PropertyEditor/Private/StringPrefixTreeTests.cpp, строка 141 · function

```
FStringPrefixTreeTests_Contains::RunTest::__anon3b3faa590102(const FStringPrefixTree& Tree, const FString& Value)
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — []
142 Объявляет — TArray<FString> Entries = Tree.GetAllEntries();
143 Возвращает Tree.Contains(Value) == Entries.Contains(Value)
```

<a id="sym-1082200"></a>

## FStringPrefixTreeTests_AnyStartsWith::RunTest

Source/Editor/PropertyEditor/Private/StringPrefixTreeTests.cpp, строка 199 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringPrefixTreeTests_AnyStartsWith,"StringPrefixTree.AnyStartsWith",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FStringPrefixTreeTests_AnyStartsWith::RunTest(const FString & Parameters)
```

AST · строки 199–215

```
201 Объявляет — FStringPrefixTree Tree;
202 Вызывает TestFalse(TEXT("Zero"), Tree.AnyStartsWith(TEXT("Foo")))
203 Вызывает TestFalse(TEXT("Zero"), Tree.AnyStartsWith(TEXT("")))
205 Вызывает Tree.Insert(TEXT("Foobar"))
207 Вызывает TestTrue(TEXT("One"), Tree.AnyStartsWith(TEXT("Foo")))
208 Вызывает TestTrue(TEXT("One"), Tree.AnyStartsWith(TEXT("Foobar")))
209 Вызывает TestTrue(TEXT("One"), Tree.AnyStartsWith(TEXT("F")))
211 Вызывает TestFalse(TEXT("One"), Tree.AnyStartsWith(TEXT("b")))
212 Вызывает TestFalse(TEXT("One"), Tree.AnyStartsWith(TEXT("bar")))
214 Возвращает true
```

<a id="sym-1082201"></a>

## FStringPrefixTreeTests_Remove::RunTest

Source/Editor/PropertyEditor/Private/StringPrefixTreeTests.cpp, строка 219 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringPrefixTreeTests_Remove,"StringPrefixTree.Remove",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FStringPrefixTreeTests_Remove::RunTest(const FString & Parameters)
```

AST · строки 219–254

```
221 Объявляет — FStringPrefixTree Tree;
223 Вызывает TestFalse(TEXT("Zero"), Tree.Contains(TEXT("")))
225 Вызывает Tree.Insert(TEXT("Foobar"))
226 Вызывает Tree.Remove(TEXT("Foobar"))
228 Вызывает TestFalse(TEXT("Zero"), Tree.Contains(TEXT("Foobar")))
229 Вызывает TestEqual(TEXT("Zero"), Tree.NumNodes(), 1)
230 Вызывает TestEqual(TEXT("Zero"), Tree.Size(), 0)
232 Вызывает Tree.Insert(TEXT("Foo"))
233 Вызывает Tree.Remove(TEXT("Foo"))
235 Вызывает TestEqual(TEXT("Zero"), Tree.NumNodes(), 1)
236 Вызывает TestEqual(TEXT("Zero"), Tree.Size(), 0)
238 Вызывает Tree.Insert(TEXT("Foobar"))
239 Вызывает Tree.Insert(TEXT("Foo"))
241 Вызывает Tree.Remove(TEXT("Foo"))
242 Вызывает TestFalse(TEXT("Remove One"), Tree.Contains(TEXT("Foo")))
243 Вызывает TestTrue(TEXT("Remove One"), Tree.Contains(TEXT("Foobar")))
244 Вызывает TestEqual(TEXT("Remove One"), Tree.NumNodes(), 3)
245 Вызывает TestEqual(TEXT("Remove One"), Tree.Size(), 1)
247 Вызывает Tree.Remove(TEXT("Foobar"))
249 Вызывает TestFalse(TEXT("Remove Two"), Tree.Contains(TEXT("Foo")))
250 Вызывает TestEqual(TEXT("Remove Two"), Tree.NumNodes(), 1)
251 Вызывает TestEqual(TEXT("Remove Two"), Tree.Size(), 0)
253 Возвращает true
```

<a id="sym-1082202"></a>

## FStringPrefixTreeTests_DumpToString::RunTest

Source/Editor/PropertyEditor/Private/StringPrefixTreeTests.cpp, строка 258 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringPrefixTreeTests_DumpToString,"StringPrefixTree.DumpToString",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FStringPrefixTreeTests_DumpToString::RunTest(const FString & Parameters)
```

AST · строки 258–278

```
260 Объявляет — FStringPrefixTree Tree;
262 Вызывает Tree.Insert(TEXT("A"))
263 Вызывает Tree.Insert(TEXT("A.1"))
264 Вызывает Tree.Insert(TEXT("A.1.Z"))
265 Вызывает Tree.Insert(TEXT("A.2.Y"))
266 Вызывает Tree.Insert(TEXT("A.2.X"))
267 Вызывает Tree.Insert(TEXT("B.3"))
268 Вызывает Tree.Insert(TEXT("B.3.W"))
269 Вызывает Tree.Insert(TEXT("C"))
271 Объявляет — const FString Dumped = Tree.DumpToString();
273 Объявляет — TArray<FString> Lines;
274 Вызывает Dumped.ParseIntoArrayLines(Lines)
275 Вызывает TestEqual(TEXT("Lines"), Lines.Num(), Tree.NumNodes())
277 Возвращает true
```

<a id="sym-1082203"></a>

## FStructurePropertyNode::InitChildNodes

Source/Editor/PropertyEditor/Private/StructurePropertyNode.cpp, строка 8 · function

```
void FStructurePropertyNode::InitChildNodes()
```

AST · строки 8–11

```
10 Вызывает InternalInitChildNodes(FName())
```

<a id="sym-1082204"></a>

## FStructurePropertyNode::InternalInitChildNodes

Source/Editor/PropertyEditor/Private/StructurePropertyNode.cpp, строка 13 · function

```
void FStructurePropertyNode::InternalInitChildNodes(FName SinglePropertyName)
```

AST · строки 13–61

```
15 Объявляет — const bool bShouldShowHiddenProperties = !!HasNodeFlags(EPropertyNodeFlags::ShouldShowHiddenProperties);
16 Объявляет — const bool bShouldShowDisableEditOnInstance = !!HasNodeFlags(EPropertyNodeFlags::ShouldShowDisableEditOnInstance);
18 Объявляет — const UStruct* Struct = GetBaseStructure();
20 Объявляет — TArray<FProperty*> StructMembers;
22 Цикл — for (TFieldIterator<FProperty> It(Struct); It; ++It)
24   Объявляет — FProperty* StructMember = *It;
25   Если (PropertyEditorHelpers::ShouldBeVisible(*this, StructMember))
27     Если (SinglePropertyName == NAME_None || StructMember->GetFName() == SinglePropertyName)
29       Вызывает StructMembers.Add(StructMember)
30       Если (SinglePropertyName != NAME_None)
32         Выходит из ближайшего цикла или switch — break;
40 Записывает в WeakCachedBaseStruct значение Struct
42 Вызывает PropertyEditorHelpers::OrderPropertiesFromMetadata(StructMembers)
44 Перебор — for (FProperty* StructMember : StructMembers)
46   Объявляет — TSharedPtr<FItemPropertyNode> NewItemNode(new FItemPropertyNode);
48   Объявляет — FPropertyNodeInitParams InitParams;
49   Записывает в InitParams.ParentNode значение SharedThis(this)
50   Записывает в InitParams.Property значение StructMember
51   Записывает в InitParams.ArrayOffset значение 0
52   Записывает в InitParams.ArrayIndex значение INDEX_NONE
53   Записывает в InitParams.bAllowChildren значение SinglePropertyName == NAME_None
54   Записывает в InitParams.bForceHiddenPropertyVisibility значение bShouldShowHiddenProperties
55   Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение bShouldShowDisableEditOnInstance
56   Записывает в InitParams.bCreateCategoryNodes значение false
58   Вызывает NewItemNode->InitNode(InitParams)
59   Вызывает AddChildNode(NewItemNode)
```

<a id="sym-1082205"></a>

## FStructurePropertyNode::InitBeforeNodeFlags

Source/Editor/PropertyEditor/Private/StructurePropertyNode.cpp, строка 63 · function

```
void FStructurePropertyNode::InitBeforeNodeFlags()
```

AST · строки 63–70

```
69 Записывает в WeakCachedBaseStruct значение GetBaseStructure()
```

<a id="sym-1082206"></a>

## FStructurePropertyNode::GetReadAddressUncached

Source/Editor/PropertyEditor/Private/StructurePropertyNode.cpp, строка 72 · function

```
bool FStructurePropertyNode::GetReadAddressUncached(const FPropertyNode & InPropertyNode,FReadAddressListData & OutAddresses) const
```

AST · строки 72–107

```
74 Если (!HasValidStructData())
76   Возвращает false
78 Вызывает check(StructProvider.IsValid())
80 Объявляет — const FProperty* InItemProperty = InPropertyNode.GetProperty();
81 Если (!InItemProperty)
83   Возвращает false
86 Объявляет — UStruct* OwnerStruct = InItemProperty->GetOwnerStruct();
87 Если (!OwnerStruct || OwnerStruct->IsStructTrashed())
90   Возвращает false
93 Объявляет — TArray<TSharedPtr<FStructOnScope>> Instances;
94 Вызывает StructProvider->GetInstances(Instances, WeakCachedBaseStruct.Get())
95 Объявляет — bool bHasData = false;
97 Перебор — for (TSharedPtr<FStructOnScope>& Instance : Instances)
99   Объявляет — uint8* ReadAddress = Instance.IsValid() ? Instance->GetStructMemory() : nullptr;
100   Если (ReadAddress)
102     Вызывает OutAddresses.Add(nullptr, InPropertyNode.GetValueBaseAddress(ReadAddress, InPropertyNode.HasNodeFlags(EPropertyNodeFlags::IsSparseClassData) != 0, /*bIsStruct=*/true), /*bIsStruct=*/true)
103     Записывает в bHasData значение true
106 Возвращает bHasData
```

<a id="sym-1082207"></a>

## FStructurePropertyNode::GetReadAddressUncached

Source/Editor/PropertyEditor/Private/StructurePropertyNode.cpp, строка 109 · function

```
bool FStructurePropertyNode::GetReadAddressUncached(const FPropertyNode & InPropertyNode,bool InRequiresSingleSelection,FReadAddressListData * OutAddresses,bool bComparePropertyContents,bool bObjectForceCompare,bool bArrayPropertiesCanDifferInSize) const
```

AST · строки 109–222

```
116 Если (!HasValidStructData())
118   Возвращает false
120 Вызывает check(StructProvider.IsValid())
122 Объявляет — const FProperty* InItemProperty = InPropertyNode.GetProperty();
123 Если (!InItemProperty)
125   Возвращает false
128 Объявляет — const UStruct* OwnerStruct = InItemProperty->GetOwnerStruct();
129 Если (!OwnerStruct || OwnerStruct->IsStructTrashed())
132   Возвращает false
135 Объявляет — bool bAllTheSame = true;
137 Объявляет — TArray<TSharedPtr<FStructOnScope>> Instances;
138 Вызывает StructProvider->GetInstances(Instances, WeakCachedBaseStruct.Get())
140 Если (Instances.IsEmpty())
142   Возвращает false
145 Если (bComparePropertyContents || bObjectForceCompare)
147   Объявляет — const bool bIsSparse = InPropertyNode.HasNodeFlags(EPropertyNodeFlags::IsSparseClassData) != 0;
148   Объявляет — const uint8* BaseAddress = nullptr;
149   Объявляет — const UStruct* BaseStruct = nullptr;
151   Перебор — for (TSharedPtr<FStructOnScope>& Instance : Instances)
153     Если (Instance.IsValid())
155       Если (const UStruct* Struct = Instance->GetStruct())
157         Если (const uint8* ReadAddress = InPropertyNode.GetValueBaseAddress(Instance->GetStructMemory(), bIsSparse, /*bIsStruct=*/true))
159           Если (!BaseAddress)
161             Записывает в BaseAddress значение ReadAddress
162             Записывает в BaseStruct значение Struct
164           Иначе
166             Если (BaseStruct != Struct)
168               Записывает в bAllTheSame значение false
169               Выходит из ближайшего цикла или switch — break;
171             Если (!InItemProperty->Identical(BaseAddress, ReadAddress))
173               Записывает в bAllTheSame значение false
174               Выходит из ближайшего цикла или switch — break;
183   Если (!BaseStruct)
185     Записывает в bAllTheSame значение false
188 Иначе
191   Объявляет — const UStruct* BaseStruct = Instances[0].IsValid() ? Instances[0]->GetStruct() : nullptr;
192   Цикл — for (int32 Index = 1; Index < Instances.Num(); Index++)
194     Объявляет — const UStruct* Struct = Instances[Index].IsValid() ? Instances[Index]->GetStruct() : nullptr;
195     Если (BaseStruct != Struct)
197       Записывает в bAllTheSame значение false
198       Выходит из ближайшего цикла или switch — break;
203   Если (!BaseStruct)
205     Записывает в bAllTheSame значение false
209 Если (OutAddresses)
211   Перебор — for (TSharedPtr<FStructOnScope>& Instance : Instances)
213     Объявляет — uint8* ReadAddress = Instance.IsValid() ? Instance->GetStructMemory() : nullptr;
214     Если (ReadAddress)
216       Вызывает OutAddresses->Add(nullptr, InPropertyNode.GetValueBaseAddress(ReadAddress, InPropertyNode.HasNodeFlags(EPropertyNodeFlags::IsSparseClassData) != 0, /*bIsStruct=*/true), /*bIsStruct=*/true)
221 Возвращает bAllTheSame
```

<a id="sym-1082208"></a>

## FStructurePropertyNode::GetValueBaseAddress

Source/Editor/PropertyEditor/Private/StructurePropertyNode.cpp, строка 224 · function

```
uint8 * FStructurePropertyNode::GetValueBaseAddress(uint8 * StartAddress,bool bIsSparseData,bool bIsStruct) const
```

AST · строки 224–269

```
228 Если (bIsStruct)
230   Возвращает StartAddress
233 Если (StructProvider)
243   Если (StructProvider->IsPropertyIndirection())
245     Объявляет — const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
246     Если (!ensureMsgf(ParentNode, TEXT("Expecting valid parent node when indirection structure provider is called with Object data.")))
248       Возвращает nullptr
251     Объявляет — uint8* ParentValueAddress = ParentNode->GetValueAddress(StartAddress, bIsSparseData);
252     Объявляет — uint8* ValueAddress = StructProvider->GetValueBaseAddress(ParentValueAddress, WeakCachedBaseStruct.Get());
253     Возвращает ValueAddress
259   Объявляет — TArray<TSharedPtr<FStructOnScope>> Instances;
260   Вызывает StructProvider->GetInstances(Instances, WeakCachedBaseStruct.Get())
261   Вызывает ensureMsgf(Instances.Num() <= 1, TEXT("Expecting max one instance on standalone structure provider."))
262   Если (Instances.Num() == 1 && Instances[0].IsValid())
264     Возвращает Instances[0]->GetStructMemory()
268 Возвращает nullptr
```

<a id="sym-1082209"></a>

## FStructurePropertyNode::GenerateSingleChild

Source/Editor/PropertyEditor/Private/StructurePropertyNode.cpp, строка 271 · function

```
TSharedPtr<FPropertyNode> FStructurePropertyNode::GenerateSingleChild(FName ChildPropertyName)
```

AST · строки 271–290

```
273 Объявляет — constexpr bool bDestroySelf = false;
274 Вызывает DestroyTree(bDestroySelf)
277 Вызывает SetNodeFlags(EPropertyNodeFlags::ShowCategories, false)
279 Вызывает InternalInitChildNodes(ChildPropertyName)
281 Если (ChildNodes.Num() > 0)
284   Вызывает check(ChildNodes.Num() == 1)
286   Возвращает ChildNodes[0]
289 Возвращает nullptr
```

<a id="sym-1082210"></a>

## FStructurePropertyNode::EnsureDataIsValid

Source/Editor/PropertyEditor/Private/StructurePropertyNode.cpp, строка 292 · function

```
EPropertyDataValidationResult FStructurePropertyNode::EnsureDataIsValid()
```

AST · строки 292–306

```
294 Вызывает CachedReadAddresses.Reset()
297 Объявляет — const UStruct* CachedBaseStruct = WeakCachedBaseStruct.Get();
298 Если (GetBaseStructure() != CachedBaseStruct)
300   Вызывает RebuildChildren()
302   Возвращает EPropertyDataValidationResult::ObjectInvalid
305 Возвращает FPropertyNode::EnsureDataIsValid()
```

<a id="sym-1082211"></a>

## FStructurePropertyNode::FStructurePropertyNode

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 18 · function

```
FStructurePropertyNode::FStructurePropertyNode()
```

AST · строки 18–18

```
18 Инициализирует — : FComplexPropertyNode()
18 Пустое тело функции.
```

<a id="sym-1082212"></a>

## FStructurePropertyNode::~FStructurePropertyNode

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 19 · prototype

```
FStructurePropertyNode::~FStructurePropertyNode()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1082213"></a>

## FStructurePropertyNode::AsStructureNode

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 21 · function

```
FStructurePropertyNode * FStructurePropertyNode::AsStructureNode()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 21–21

```
21 Возвращает this
```

<a id="sym-1082214"></a>

## FStructurePropertyNode::AsStructureNode

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 22 · function

```
const FStructurePropertyNode * FStructurePropertyNode::AsStructureNode() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 22–22

```
22 Возвращает this
```

<a id="sym-1082215"></a>

## FStructurePropertyNode::RemoveStructure

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 24 · function

```
void FStructurePropertyNode::RemoveStructure(bool bInDestroySelf=true)
```

AST · строки 24–30

```
26 Вызывает ClearCachedReadAddresses(true)
27 Вызывает DestroyTree(bInDestroySelf)
28 Записывает в StructProvider значение nullptr
29 Вызывает WeakCachedBaseStruct.Reset()
```

<a id="sym-1082216"></a>

## FStructurePropertyNode::SetStructure

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 32 · function

```
void FStructurePropertyNode::SetStructure(TSharedPtr<FStructOnScope> InStructData)
```

AST · строки 32–39

```
34 Вызывает RemoveStructure(false)
35 Если (InStructData)
37   Записывает в StructProvider значение MakeShared<FStructOnScopeStructureDataProvider>(InStructData)
```

<a id="sym-1082217"></a>

## FStructurePropertyNode::SetStructure

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 41 · function

```
void FStructurePropertyNode::SetStructure(TSharedPtr<IStructureDataProvider> InStructProvider)
```

AST · строки 41–45

```
43 Вызывает RemoveStructure(false)
44 Записывает в StructProvider значение InStructProvider
```

<a id="sym-1082218"></a>

## FStructurePropertyNode::HasValidStructData

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 47 · function

```
bool FStructurePropertyNode::HasValidStructData() const
```

AST · строки 47–50

```
49 Возвращает StructProvider.IsValid() && StructProvider->IsValid()
```

<a id="sym-1082219"></a>

## FStructurePropertyNode::GetStructData

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 53 · function

```
TSharedPtr<FStructOnScope> FStructurePropertyNode::GetStructData() const
```

AST · строки 53–66

```
55 Если (StructProvider)
57   Объявляет — TArray<TSharedPtr<FStructOnScope>> Instances;
58   Вызывает StructProvider->GetInstances(Instances, WeakCachedBaseStruct.Get())
60   Если (Instances.Num() > 0)
62     Возвращает Instances[0]
65 Возвращает nullptr
```

<a id="sym-1082220"></a>

## FStructurePropertyNode::GetAllStructureData

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 68 · function

```
void FStructurePropertyNode::GetAllStructureData(TArray<TSharedPtr<FStructOnScope>> & OutStructs) const
```

AST · строки 68–74

```
70 Если (StructProvider)
72   Вызывает StructProvider->GetInstances(OutStructs, WeakCachedBaseStruct.Get())
```

<a id="sym-1082221"></a>

## FStructurePropertyNode::GetStructProvider

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 76 · function

```
TSharedPtr<IStructureDataProvider> FStructurePropertyNode::GetStructProvider() const
```

AST · строки 76–79

```
78 Возвращает StructProvider
```

<a id="sym-1082222"></a>

## FStructurePropertyNode::GetReadAddressUncached

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 81 · prototype

```
bool FStructurePropertyNode::GetReadAddressUncached(const FPropertyNode & InPropertyNode,FReadAddressListData & OutAddresses) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082206)

<a id="sym-1082223"></a>

## FStructurePropertyNode::GetReadAddressUncached

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 83 · prototype

```
bool FStructurePropertyNode::GetReadAddressUncached(const FPropertyNode & InPropertyNode,bool InRequiresSingleSelection,FReadAddressListData * OutAddresses,bool bComparePropertyContents,bool bObjectForceCompare,bool bArrayPropertiesCanDifferInSize) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082207)

<a id="sym-1082224"></a>

## FStructurePropertyNode::GetOwnerPackages

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 90 · function

```
void FStructurePropertyNode::GetOwnerPackages(TArray<UPackage * > & OutPackages) const
```

AST · строки 90–150

```
92 Если (StructProvider)
95   Объявляет — const FPropertyNode* Parent = this;
97   Цикл с условием — while(Parent)
99     Объявляет — const FComplexPropertyNode* ComplexParent = Parent->FindComplexParent();
100     Если (!ensureMsgf(ComplexParent != nullptr, TEXT("Expected to find a complex parent")))
102       Завершает вызов без значения
105     Если (const FObjectPropertyNode* ObjectNode = ComplexParent->AsObjectNode())
107       Цикл — for (int32 ObjectIndex = 0, ObjectCount = ObjectNode->GetNumObjects(); ObjectIndex < ObjectCount; ++ObjectIndex)
109         Объявляет — const UPackage* Package = ObjectNode->GetUPackage(ObjectIndex);
110         Вызывает OutPackages.Add(const_cast<UPackage*>(Package))
112       Выходит из ближайшего цикла или switch — break;
115     Если (const FStructurePropertyNode* StructNode = ComplexParent->AsStructureNode())
117       Если (StructNode->StructProvider && StructNode->StructProvider->IsPropertyIndirection())
123         Записывает в Parent значение ComplexParent->GetParentNode()
124         Записывает в Parent значение Parent ? Parent->FindComplexParent() : nullptr
125         Если (Parent == nullptr)
129           Вызывает OutPackages.Add(nullptr)
130           Выходит из ближайшего цикла или switch — break;
133       Иначе
135         Если (StructNode->StructProvider)
137           Объявляет — TArray<TSharedPtr<FStructOnScope>> Instances;
138           Вызывает StructNode->StructProvider->GetInstances(Instances, StructNode->WeakCachedBaseStruct.Get())
139           Цикл — for (int32 Index = 0, ObjectCount = Instances.Num(); Index < ObjectCount; ++Index)
141             Объявляет — UPackage* Package = Instances[Index]->GetPackage();
142             Вызывает OutPackages.Add(Package)
145         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1082225"></a>

## FStructurePropertyNode::GetBaseStructure

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 153 · function

```
const UStruct * FStructurePropertyNode::GetBaseStructure() const
```

AST · строки 153–160

```
155 Если (StructProvider)
157   Возвращает StructProvider->GetBaseStructure()
159 Возвращает nullptr
```

<a id="sym-1082226"></a>

## FStructurePropertyNode::GetBaseStructure

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 161 · function

```
UStruct * FStructurePropertyNode::GetBaseStructure()
```

AST · строки 161–168

```
163 Если (StructProvider)
165   Возвращает const_cast<UStruct*>(StructProvider->GetBaseStructure())
167 Возвращает nullptr
```

<a id="sym-1082227"></a>

## FStructurePropertyNode::GetAllStructures

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 169 · function

```
TArray<UStruct * > FStructurePropertyNode::GetAllStructures()
```

AST · строки 169–188

```
171 Объявляет — TArray<UStruct*> RetVal;
172 Если (StructProvider)
174   Объявляет — TArray<TSharedPtr<FStructOnScope>> Instances;
175   Вызывает StructProvider->GetInstances(Instances, WeakCachedBaseStruct.Get())
177   Перебор — for (TSharedPtr<FStructOnScope>& Instance : Instances)
179     Объявляет — const UStruct* Struct = Instance.IsValid() ? Instance->GetStruct() : nullptr;
180     Если (Struct)
182       Вызывает RetVal.AddUnique(const_cast<UStruct*>(Struct))
187 Возвращает RetVal
```

<a id="sym-1082228"></a>

## FStructurePropertyNode::GetAllStructures

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 189 · function

```
TArray<const UStruct * > FStructurePropertyNode::GetAllStructures() const
```

AST · строки 189–207

```
191 Объявляет — TArray<const UStruct*> RetVal;
192 Если (StructProvider)
194   Объявляет — TArray<TSharedPtr<FStructOnScope>> Instances;
195   Вызывает StructProvider->GetInstances(Instances, WeakCachedBaseStruct.Get())
197   Перебор — for (TSharedPtr<FStructOnScope>& Instance : Instances)
199     Объявляет — const UStruct* Struct = Instance.IsValid() ? Instance->GetStruct() : nullptr;
200     Если (Struct)
202       Вызывает RetVal.AddUnique(Struct)
206 Возвращает RetVal
```

<a id="sym-1082229"></a>

## FStructurePropertyNode::GetInstancesNum

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 208 · function

```
int32 FStructurePropertyNode::GetInstancesNum() const
```

AST · строки 208–251

```
215 Объявляет — const FComplexPropertyNode* CurrentNode = this;
217 Цикл с условием — while(CurrentNode)
219   Если (const FObjectPropertyNode* ObjectNode = CurrentNode->AsObjectNode())
222     Объявляет — const int32 ObjectCount = ObjectNode->GetInstancesNum();
223     Возвращает ObjectCount
225   Иначе
225     Если (const FStructurePropertyNode* StructNode = CurrentNode->AsStructureNode())
227       Если (TSharedPtr<IStructureDataProvider> TempStructProvider = StructNode->GetStructProvider())
229         Если (TempStructProvider->IsPropertyIndirection())
233           Объявляет — const FPropertyNode* ParentNode = CurrentNode->GetParentNode();
234           Записывает в CurrentNode значение ParentNode->FindComplexParent()
236         Иначе
238           Объявляет — TArray<TSharedPtr<FStructOnScope>> Instances;
239           Вызывает TempStructProvider->GetInstances(Instances, StructNode->WeakCachedBaseStruct.Get())
240           Возвращает Instances.Num()
243       Иначе
245         Возвращает 0
249 Возвращает 0
```

<a id="sym-1082230"></a>

## FStructurePropertyNode::GetMemoryOfInstance

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 252 · function

```
uint8 * FStructurePropertyNode::GetMemoryOfInstance(int32 Index) const
```

AST · строки 252–264

```
254 Если (StructProvider)
256   Объявляет — TArray<TSharedPtr<FStructOnScope>> Instances;
257   Вызывает StructProvider->GetInstances(Instances, WeakCachedBaseStruct.Get())
258   Если (Instances.IsValidIndex(Index) && Instances[Index].IsValid())
260     Возвращает Instances[Index]->GetStructMemory()
263 Возвращает nullptr
```

<a id="sym-1082231"></a>

## FStructurePropertyNode::GetValuePtrOfInstance

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 265 · function

```
uint8 * FStructurePropertyNode::GetValuePtrOfInstance(int32 Index,const FProperty * InProperty,const FPropertyNode * InParentNode) const
```

AST · строки 265–285

```
267 Если (InProperty == nullptr || InParentNode == nullptr)
269   Возвращает nullptr
272 Объявляет — uint8* StructBaseAddress = GetMemoryOfInstance(Index);
273 Если (StructBaseAddress == nullptr)
275   Возвращает nullptr
278 Объявляет — uint8* ParentBaseAddress = InParentNode->GetValueAddress(StructBaseAddress, false, /*bIsStruct=*/true);
279 Если (ParentBaseAddress == nullptr)
281   Возвращает nullptr
284 Возвращает InProperty->ContainerPtrToValuePtr<uint8>(ParentBaseAddress)
```

<a id="sym-1082232"></a>

## FStructurePropertyNode::GetInstanceAsUObject

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 287 · function

```
TWeakObjectPtr<UObject> FStructurePropertyNode::GetInstanceAsUObject(int32 Index) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 287–290

```
289 Возвращает nullptr
```

<a id="sym-1082233"></a>

## FStructurePropertyNode::GetPropertyType

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 291 · function

```
EPropertyType FStructurePropertyNode::GetPropertyType() const
```

AST · строки 291–294

```
293 Возвращает EPT_StandaloneStructure
```

<a id="sym-1082234"></a>

## FStructurePropertyNode::Disconnect

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 296 · function

```
void FStructurePropertyNode::Disconnect()
```

AST · строки 296–301

```
298 Вызывает ClearCachedReadAddresses(true)
299 Вызывает DestroyTree()
300 Записывает в StructProvider значение nullptr
```

<a id="sym-1082235"></a>

## FStructurePropertyNode::GenerateSingleChild

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 304 · prototype

```
TSharedPtr<FPropertyNode> FStructurePropertyNode::GenerateSingleChild(FName ChildPropertyName)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082209)

Комментарий исходника

```
Generates a single child from the provided property name.  Any existing children are destroyed
```

<a id="sym-1082236"></a>

## FStructurePropertyNode::EnsureDataIsValid

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 308 · prototype

```
EPropertyDataValidationResult FStructurePropertyNode::EnsureDataIsValid()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082210)

<a id="sym-1082237"></a>

## FStructurePropertyNode::InitChildNodes

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 311 · prototype

```
void FStructurePropertyNode::InitChildNodes()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082203)

Комментарий исходника

```
FPropertyNode interface
```

<a id="sym-1082238"></a>

## FStructurePropertyNode::InitBeforeNodeFlags

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 313 · prototype

```
void FStructurePropertyNode::InitBeforeNodeFlags()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082205)

<a id="sym-1082239"></a>

## FStructurePropertyNode::InternalInitChildNodes

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 314 · prototype

```
void FStructurePropertyNode::InternalInitChildNodes(FName SinglePropertyName)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082204)

<a id="sym-1082240"></a>

## FStructurePropertyNode::GetValueBaseAddress

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 316 · prototype

```
uint8 * FStructurePropertyNode::GetValueBaseAddress(uint8 * Base,bool bIsSparseData,bool bIsStruct) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082208)

<a id="sym-1082241"></a>

## FStructurePropertyNode::GetQualifiedName

Source/Editor/PropertyEditor/Private/StructurePropertyNode.h, строка 318 · function

```
bool FStructurePropertyNode::GetQualifiedName(FString & PathPlusIndex,const bool bWithArrayIndex,const FPropertyNode * StopParent=nullptr,bool bIgnoreCategories=false) const
```

AST · строки 318–336

```
320 Объявляет — bool bAddedAnything = false;
321 Объявляет — const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
322 Если (ParentNode && StopParent != ParentNode.Get())
324   Записывает в bAddedAnything значение ParentNode->GetQualifiedName(PathPlusIndex, bWithArrayIndex, StopParent, bIgnoreCategories)
327 Если (bAddedAnything)
329   Обновляет PathPlusIndex операцией += с TEXT(".")
332 Обновляет PathPlusIndex операцией += с TEXT("Struct")
333 Записывает в bAddedAnything значение true
335 Возвращает bAddedAnything
```

<a id="sym-1082242"></a>

## FDetailsViewTests_SectionsBasic::RunTest

Source/Editor/PropertyEditor/Private/Tests/DetailsSectionsTests.cpp, строка 13 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDetailsViewTests_SectionsBasic,"DetailsView.Sections.Basic",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FDetailsViewTests_SectionsBasic::RunTest(const FString & Parameters)
```

AST · строки 13–46

```
15 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
17 Объявляет — const FText DisplayName = NSLOCTEXT("DetailsViewTests", "Test", "Test");
18 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("Object", "Test", DisplayName);
20 Вызывает TestTrue(TEXT("Name"), Section->GetName().IsEqual("Test"))
21 Вызывает TestTrue(TEXT("Display Name"), Section->GetDisplayName().CompareTo(DisplayName) == 0)
23 Вызывает TestFalse(TEXT("Initialized"), Section->HasAddedCategory("Test"))
24 Вызывает TestFalse(TEXT("Initialized"), Section->HasRemovedCategory("Test"))
26 Вызывает Section->AddCategory("Test")
27 Вызывает TestTrue(TEXT("After Added"), Section->HasAddedCategory("Test"))
28 Вызывает TestFalse(TEXT("After Added"), Section->HasRemovedCategory("Test"))
30 Объявляет — TArray<TSharedPtr<FPropertySection>> Sections = PropertyModule.FindSectionsForCategory(UObject::StaticClass(), "Test");
31 Если (TestEqual(TEXT("After Added"), Sections.Num(), 1))
33   Вызывает TestTrue(TEXT("After Added"), Sections[0]->HasAddedCategory("Test"))
36 Вызывает Section->RemoveCategory("Test")
37 Вызывает TestFalse(TEXT("After Removed"), Section->HasAddedCategory("Test"))
38 Вызывает TestTrue(TEXT("After Removed"), Section->HasRemovedCategory("Test"))
40 Записывает в Sections значение PropertyModule.FindSectionsForCategory(UObject::StaticClass(), "Test")
41 Вызывает TestEqual(TEXT("After Removed"), Sections.Num(), 0)
43 Вызывает PropertyModule.RemoveSection("Object", "Test")
45 Возвращает true
```

<a id="sym-1082243"></a>

## FDetailsViewTests_SectionsInherited::RunTest

Source/Editor/PropertyEditor/Private/Tests/DetailsSectionsTests.cpp, строка 50 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDetailsViewTests_SectionsInherited,"DetailsView.Sections.Inherited",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FDetailsViewTests_SectionsInherited::RunTest(const FString & Parameters)
```

AST · строки 50–101

```
52 Объявляет — const FText DisplayName = NSLOCTEXT("DetailsViewTests", "Test", "Test");
53 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
54 Объявляет — TSharedRef<FPropertySection> BaseSection = PropertyModule.FindOrCreateSection("Object", "Test", DisplayName);
55 Вызывает BaseSection->AddCategory("Test")
57 Объявляет — TArray<TSharedPtr<FPropertySection>> Sections = PropertyModule.FindSectionsForCategory(UObject::StaticClass(), "Test");
58 Если (TestEqual(TEXT("After Added"), Sections.Num(), 1))
60   Вызывает TestTrue(TEXT("After Added"), Sections[0]->HasAddedCategory("Test"))
63 Записывает в Sections значение PropertyModule.FindSectionsForCategory(AActor::StaticClass(), "Test")
64 Если (TestEqual(TEXT("Inherited"), Sections.Num(), 1))
66   Вызывает TestTrue(TEXT("Inherited"), Sections[0]->HasAddedCategory("Test"))
67   Вызывает TestFalse(TEXT("Inherited"), Sections[0]->HasRemovedCategory("Test"))
70 Объявляет — TSharedRef<FPropertySection> InheritedSection = PropertyModule.FindOrCreateSection("Actor", "Test", DisplayName);
71 Вызывает InheritedSection->RemoveCategory("Test")
73 Записывает в Sections значение PropertyModule.FindSectionsForCategory(AActor::StaticClass(), "Test")
75 Вызывает TestEqual(TEXT("After Removed"), Sections.Num(), 0)
77 Объявляет — const FText SecondDisplayName = NSLOCTEXT("DetailsViewTests", "Second", "Second");
78 Объявляет — TSharedRef<FPropertySection> NewSection = PropertyModule.FindOrCreateSection("Actor", "Second", DisplayName);
79 Вызывает NewSection->AddCategory("Test")
81 Записывает в Sections значение PropertyModule.FindSectionsForCategory(AActor::StaticClass(), "Test")
83 Если (TestEqual(TEXT("Second Section"), Sections.Num(), 1))
85   Вызывает TestTrue(TEXT("Second Section"), Sections[0]->GetName() == "Second")
86   Вызывает TestTrue(TEXT("Second Section"), Sections[0]->HasAddedCategory("Test"))
87   Вызывает TestFalse(TEXT("Second Section"), Sections[0]->HasRemovedCategory("Test"))
90 Вызывает InheritedSection->AddCategory("Test")
92 Записывает в Sections значение PropertyModule.FindSectionsForCategory(AActor::StaticClass(), "Test")
94 Вызывает TestEqual(TEXT("Second Section"), Sections.Num(), 3)
96 Вызывает PropertyModule.RemoveSection("Actor", "Test")
97 Вызывает PropertyModule.RemoveSection("Actor", "Second")
98 Вызывает PropertyModule.RemoveSection("Object", "Test")
100 Возвращает true
```

<a id="sym-1082244"></a>

## UE::PropertyEditor::Tests::CreateDetailsView

Source/Editor/PropertyEditor/Private/Tests/DetailsView/DetailsViewExpansionStateTests.cpp, строка 15 · function

```
TSharedRef<SDetailsView> UE::PropertyEditor::Tests::CreateDetailsView(UObject * InObject)
```

AST · строки 15–23

```
17 Объявляет — FDetailsViewArgs Args;
18 Записывает в Args.bAllowSearch значение false
19 Записывает в Args.bShowOptions значение false
20 Объявляет — TSharedRef<SDetailsView> View = SNew(SDetailsView, Args);
21 Вызывает View->SetObject(InObject)
22 Возвращает View
```

<a id="sym-1082245"></a>

## UE::PropertyEditor::Tests::FindHeadNode

Source/Editor/PropertyEditor/Private/Tests/DetailsView/DetailsViewExpansionStateTests.cpp, строка 26 · function

```
TSharedPtr<FDetailTreeNode> UE::PropertyEditor::Tests::FindHeadNode(SDetailsView & View,FName Name)
```

AST · строки 26–41

```
28 Объявляет — TArray<TWeakPtr<FDetailTreeNode>> WeakNodes;
29 Вызывает View.GetHeadNodes(WeakNodes)
30 Перебор — for (const TWeakPtr<FDetailTreeNode>& Weak : WeakNodes)
32   Если (TSharedPtr<FDetailTreeNode> Node = Weak.Pin())
34     Если (Node->GetNodeName() == Name)
36       Возвращает Node
40 Возвращает nullptr
```

<a id="sym-1082246"></a>

## UE::PropertyEditor::Tests::FindChildNode

Source/Editor/PropertyEditor/Private/Tests/DetailsView/DetailsViewExpansionStateTests.cpp, строка 44 · function

```
TSharedPtr<FDetailTreeNode> UE::PropertyEditor::Tests::FindChildNode(FDetailTreeNode & Parent,FName Name)
```

AST · строки 44–57

```
46 Объявляет — FDetailNodeList Children;
47 Объявляет — const bool bIgnoreVisibility = true;
48 Вызывает Parent.GetChildren(Children, bIgnoreVisibility)
49 Перебор — for (const TSharedRef<FDetailTreeNode>& Child : Children)
51   Если (Child->GetNodeName() == Name)
53     Возвращает Child
56 Возвращает nullptr
```

<a id="sym-1082247"></a>

## UE::PropertyEditor::Tests::AddArrayElements

Source/Editor/PropertyEditor/Private/Tests/DetailsView/DetailsViewExpansionStateTests.cpp, строка 60 · function

```
void UE::PropertyEditor::Tests::AddArrayElements(UObject * Object,FName PropertyName,int32 Count)
```

AST · строки 60–66

```
62 Объявляет — FArrayProperty* ArrayProp = FindFProperty<FArrayProperty>(Object->GetClass(), PropertyName);
63 Вызывает check(ArrayProp)
64 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, ArrayProp->ContainerPtrToValuePtr<void>(Object));
65 Вызывает ArrayHelper.AddValues(Count)
```

<a id="sym-1082248"></a>

## UE::PropertyEditor::Tests::FindChildByIndex

Source/Editor/PropertyEditor/Private/Tests/DetailsView/DetailsViewExpansionStateTests.cpp, строка 69 · function

```
TSharedPtr<FDetailTreeNode> UE::PropertyEditor::Tests::FindChildByIndex(FDetailTreeNode & Parent,int32 Index)
```

AST · строки 69–79

```
71 Объявляет — FDetailNodeList Children;
72 Объявляет — const bool bIgnoreVisibility = true;
73 Вызывает Parent.GetChildren(Children, bIgnoreVisibility)
74 Если (Children.IsValidIndex(Index))
76   Возвращает Children[Index]
78 Возвращает nullptr
```

<a id="sym-1082249"></a>

## UE::PropertyEditor::Tests::FDetailsViewExpansionState_StructPreservedAcrossForceRefresh::RunTest

Source/Editor/PropertyEditor/Private/Tests/DetailsView/DetailsViewExpansionStateTests.cpp, строка 89 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDetailsViewExpansionState_StructPreservedAcrossForceRefresh,"Editor.PropertyEditor.DetailsView.ExpansionState.StructPreservedAcrossForceRefresh",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UE::PropertyEditor::Tests::FDetailsViewExpansionState_StructPreservedAcrossForceRefresh::RunTest(const FString & Parameters)
```

AST · строки 89–131

```
91 Объявляет — UPropertyEditorTestObject* TestObject = NewObject<UPropertyEditorTestObject>();
92 Объявляет — TSharedRef<SDetailsView> View = CreateDetailsView(TestObject);
95 Объявляет — TSharedPtr<FDetailTreeNode> Category = FindHeadNode(*View, TEXT("StructTests"));
96 Если (!TestNotNull(TEXT("StructTests category found"), Category.Get()))
98   Возвращает false
101 Объявляет — TSharedPtr<FDetailTreeNode> StructNode = FindChildNode(*Category, TEXT("StructWithMultipleInstances1"));
102 Если (!TestNotNull(TEXT("StructWithMultipleInstances1 node found"), StructNode.Get()))
104   Возвращает false
108 Объявляет — const bool bShouldSaveState = true;
109 Вызывает StructNode->OnItemExpansionChanged(true, bShouldSaveState)
110 Вызывает TestTrue(TEXT("Struct is expanded after toggle"), StructNode->ShouldBeExpanded())
113 Вызывает View->ForceRefresh()
116 Записывает в Category значение FindHeadNode(*View, TEXT("StructTests"))
117 Если (!TestNotNull(TEXT("StructTests category found after refresh"), Category.Get()))
119   Возвращает false
122 Записывает в StructNode значение FindChildNode(*Category, TEXT("StructWithMultipleInstances1"))
123 Если (!TestNotNull(TEXT("StructWithMultipleInstances1 node found after refresh"), StructNode.Get()))
125   Возвращает false
128 Вызывает TestTrue(TEXT("Struct expansion preserved across ForceRefresh"), StructNode->ShouldBeExpanded())
130 Возвращает true
```

<a id="sym-1082250"></a>

## UE::PropertyEditor::Tests::FDetailsViewExpansionState_ArrayPreservedAcrossReselection::RunTest

Source/Editor/PropertyEditor/Private/Tests/DetailsView/DetailsViewExpansionStateTests.cpp, строка 141 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDetailsViewExpansionState_ArrayPreservedAcrossReselection,"Editor.PropertyEditor.DetailsView.ExpansionState.ArrayPreservedAcrossReselection",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UE::PropertyEditor::Tests::FDetailsViewExpansionState_ArrayPreservedAcrossReselection::RunTest(const FString & Parameters)
```

AST · строки 141–190

```
143 Объявляет — UPropertyEditorTestObject* ObjectA = NewObject<UPropertyEditorTestObject>();
144 Объявляет — UPropertyEditorTestObject* ObjectB = NewObject<UPropertyEditorTestObject>();
147 Вызывает AddArrayElements(ObjectA, TEXT("ArrayOfStructs"), 2)
149 Объявляет — TSharedRef<SDetailsView> View = CreateDetailsView(ObjectA);
152 Объявляет — TSharedPtr<FDetailTreeNode> Category = FindHeadNode(*View, TEXT("StructTests"));
153 Если (!TestNotNull(TEXT("StructTests category found"), Category.Get()))
155   Возвращает false
158 Объявляет — TSharedPtr<FDetailTreeNode> ArrayNode = FindChildNode(*Category, TEXT("ArrayOfStructs"));
159 Если (!TestNotNull(TEXT("ArrayOfStructs node found"), ArrayNode.Get()))
161   Возвращает false
165 Вызывает ArrayNode->OnItemExpansionChanged(true, true)
166 Вызывает TestTrue(TEXT("Array is expanded"), ArrayNode->ShouldBeExpanded())
169 Вызывает View->SetObject(ObjectB)
172 Вызывает View->SetObject(ObjectA)
175 Записывает в Category значение FindHeadNode(*View, TEXT("StructTests"))
176 Если (!TestNotNull(TEXT("StructTests category found after reselect"), Category.Get()))
178   Возвращает false
181 Записывает в ArrayNode значение FindChildNode(*Category, TEXT("ArrayOfStructs"))
182 Если (!TestNotNull(TEXT("ArrayOfStructs node found after reselect"), ArrayNode.Get()))
184   Возвращает false
187 Вызывает TestTrue(TEXT("Array expansion preserved across reselection"), ArrayNode->ShouldBeExpanded())
189 Возвращает true
```

<a id="sym-1082251"></a>

## UE::PropertyEditor::Tests::FDetailsViewExpansionState_StructArrayElementsIndependent::RunTest

Source/Editor/PropertyEditor/Private/Tests/DetailsView/DetailsViewExpansionStateTests.cpp, строка 200 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDetailsViewExpansionState_StructArrayElementsIndependent,"Editor.PropertyEditor.DetailsView.ExpansionState.StructArrayElementsIndependent",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UE::PropertyEditor::Tests::FDetailsViewExpansionState_StructArrayElementsIndependent::RunTest(const FString & Parameters)
```

AST · строки 200–272

```
202 Объявляет — UPropertyEditorTestObject* TestObject = NewObject<UPropertyEditorTestObject>();
203 Вызывает AddArrayElements(TestObject, TEXT("StructPropertyArray"), 3)
205 Объявляет — TSharedRef<SDetailsView> View = CreateDetailsView(TestObject);
208 Объявляет — TSharedPtr<FDetailTreeNode> Category = FindHeadNode(*View, TEXT("ArraysOfProperties"));
209 Если (!TestNotNull(TEXT("ArraysOfProperties category found"), Category.Get()))
211   Возвращает false
214 Объявляет — TSharedPtr<FDetailTreeNode> ArrayNode = FindChildNode(*Category, TEXT("StructPropertyArray"));
215 Если (!TestNotNull(TEXT("StructPropertyArray node found"), ArrayNode.Get()))
217   Возвращает false
221 Вызывает ArrayNode->OnItemExpansionChanged(true, true)
224 Объявляет — TSharedPtr<FDetailTreeNode> Element0 = FindChildByIndex(*ArrayNode, 0);
225 Объявляет — TSharedPtr<FDetailTreeNode> Element1 = FindChildByIndex(*ArrayNode, 1);
226 Объявляет — TSharedPtr<FDetailTreeNode> Element2 = FindChildByIndex(*ArrayNode, 2);
228 Если (!TestNotNull(TEXT("Element [0] found"), Element0.Get()) || !TestNotNull(TEXT("Element [1] found"), Element1.Get()) || !TestNotNull(TEXT("Element [2] found"), Element2.Get()))
232   Возвращает false
236 Вызывает Element0->OnItemExpansionChanged(true, true)
237 Вызывает TestTrue(TEXT("Element [0] expanded"), Element0->ShouldBeExpanded())
240 Вызывает View->ForceRefresh()
243 Записывает в Category значение FindHeadNode(*View, TEXT("ArraysOfProperties"))
244 Если (!TestNotNull(TEXT("ArraysOfProperties category found after refresh"), Category.Get()))
246   Возвращает false
249 Записывает в ArrayNode значение FindChildNode(*Category, TEXT("StructPropertyArray"))
250 Если (!TestNotNull(TEXT("StructPropertyArray node found after refresh"), ArrayNode.Get()))
252   Возвращает false
255 Записывает в Element0 значение FindChildByIndex(*ArrayNode, 0)
256 Записывает в Element1 значение FindChildByIndex(*ArrayNode, 1)
257 Записывает в Element2 значение FindChildByIndex(*ArrayNode, 2)
259 Если (!TestNotNull(TEXT("Element [0] found after refresh"), Element0.Get()) || !TestNotNull(TEXT("Element [1] found after refresh"), Element1.Get()) || !TestNotNull(TEXT("Element [2] found after refresh"), Element2.Get()))
263   Возвращает false
267 Вызывает TestTrue(TEXT("Element [0] expansion preserved after ForceRefresh"), Element0->ShouldBeExpanded())
268 Вызывает TestFalse(TEXT("Element [1] still collapsed after ForceRefresh"), Element1->ShouldBeExpanded())
269 Вызывает TestFalse(TEXT("Element [2] still collapsed after ForceRefresh"), Element2->ShouldBeExpanded())
271 Возвращает true
```

<a id="sym-1082252"></a>

## UE::PropertyEditor::Tests::FDetailsViewExpansionState_StructPreservedAcrossRepeatedForceRefresh::RunTest

Source/Editor/PropertyEditor/Private/Tests/DetailsView/DetailsViewExpansionStateTests.cpp, строка 282 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDetailsViewExpansionState_StructPreservedAcrossRepeatedForceRefresh,"Editor.PropertyEditor.DetailsView.ExpansionState.StructPreservedAcrossRepeatedForceRefresh",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UE::PropertyEditor::Tests::FDetailsViewExpansionState_StructPreservedAcrossRepeatedForceRefresh::RunTest(const FString & Parameters)
```

AST · строки 282–326

```
284 Объявляет — UPropertyEditorTestObject* TestObject = NewObject<UPropertyEditorTestObject>();
285 Объявляет — TSharedRef<SDetailsView> View = CreateDetailsView(TestObject);
288 Объявляет — TSharedPtr<FDetailTreeNode> Category = FindHeadNode(*View, TEXT("StructTests"));
289 Если (!TestNotNull(TEXT("StructTests category found"), Category.Get()))
291   Возвращает false
294 Объявляет — TSharedPtr<FDetailTreeNode> StructNode = FindChildNode(*Category, TEXT("StructWithMultipleInstances1"));
295 Если (!TestNotNull(TEXT("Struct node found"), StructNode.Get()))
297   Возвращает false
300 Вызывает StructNode->OnItemExpansionChanged(true, true)
301 Вызывает TestTrue(TEXT("Struct expanded initially"), StructNode->ShouldBeExpanded())
304 Цикл — for (int32 Iteration = 0; Iteration < 3; ++Iteration)
306   Вызывает View->ForceRefresh()
308   Записывает в Category значение FindHeadNode(*View, TEXT("StructTests"))
309   Если (!TestNotNull(*FString::Printf(TEXT("Category found after refresh #%d"), Iteration + 1), Category.Get()))
311     Возвращает false
314   Записывает в StructNode значение FindChildNode(*Category, TEXT("StructWithMultipleInstances1"))
315   Если (!TestNotNull(*FString::Printf(TEXT("Struct node found after refresh #%d"), Iteration + 1), StructNode.Get()))
317     Возвращает false
320   Вызывает TestTrue( *FString::Printf(TEXT("Struct still expanded after refresh #%d"), Iteration + 1), StructNode->ShouldBeExpanded())
325 Возвращает true
```

<a id="sym-1082253"></a>

## UE::PropertyEditor::Tests::FDetailsViewExpansionState_StructPreservedAfterPropertyChange::RunTest

Source/Editor/PropertyEditor/Private/Tests/DetailsView/DetailsViewExpansionStateTests.cpp, строка 336 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDetailsViewExpansionState_StructPreservedAfterPropertyChange,"Editor.PropertyEditor.DetailsView.ExpansionState.StructPreservedAfterPropertyChange",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UE::PropertyEditor::Tests::FDetailsViewExpansionState_StructPreservedAfterPropertyChange::RunTest(const FString & Parameters)
```

AST · строки 336–399

```
338 Объявляет — UPropertyEditorTestObject* TestObject = NewObject<UPropertyEditorTestObject>();
339 Объявляет — TSharedRef<SDetailsView> View = CreateDetailsView(TestObject);
342 Объявляет — TSharedPtr<FDetailTreeNode> Category = FindHeadNode(*View, TEXT("StructTests"));
343 Если (!TestNotNull(TEXT("Category found"), Category.Get()))
345   Возвращает false
348 Объявляет — TSharedPtr<FDetailTreeNode> StructNode = FindChildNode(*Category, TEXT("StructWithMultipleInstances1"));
349 Если (!TestNotNull(TEXT("Struct node found"), StructNode.Get()))
351   Возвращает false
354 Вызывает StructNode->OnItemExpansionChanged(true, true)
355 Вызывает TestTrue(TEXT("Struct expanded"), StructNode->ShouldBeExpanded())
358 Объявляет — FProperty* IntProp = FindFProperty<FProperty>(FPropertyEditorTestBasicStruct::StaticStruct(), TEXT("IntPropertyInsideAStruct"));
359 Если (TestNotNull(TEXT("IntPropertyInsideAStruct found"), IntProp))
362   Объявляет — FDetailNodeList StructChildren;
363   Вызывает StructNode->GetChildren(StructChildren, true)
364   Перебор — for (const TSharedRef<FDetailTreeNode>& Child : StructChildren)
366     Если (TSharedPtr<IDetailPropertyRow> Row = Child->GetRow())
368       Если (TSharedPtr<IPropertyHandle> Handle = Row->GetPropertyHandle())
370         Если (Handle->GetProperty() == IntProp)
372           Вызывает Handle->SetValue(42)
373           Выходит из ближайшего цикла или switch — break;
381 Вызывает View->ForceRefresh()
384 Записывает в Category значение FindHeadNode(*View, TEXT("StructTests"))
385 Если (!TestNotNull(TEXT("Category found after change+refresh"), Category.Get()))
387   Возвращает false
390 Записывает в StructNode значение FindChildNode(*Category, TEXT("StructWithMultipleInstances1"))
391 Если (!TestNotNull(TEXT("Struct found after change+refresh"), StructNode.Get()))
393   Возвращает false
396 Вызывает TestTrue(TEXT("Struct expansion preserved after property change + ForceRefresh"), StructNode->ShouldBeExpanded())
398 Возвращает true
```

<a id="sym-1082254"></a>

## FDetailsViewPropertyHandleArrayTest

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleArrayTest.cpp, строка 9 · function

```
FDetailsViewPropertyHandleArrayTest()
```

AST · строки 9–9

```
9 Инициализирует — : FDetailsViewPropertyHandleTestBase("Properties", "TestValueSoftPtrArray")
9 Пустое тело функции.
```

<a id="sym-1082255"></a>

## BEFORE_EACH

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleArrayTest.cpp, строка 13 · function

```
BEFORE_EACH()
```

AST · строки 13–20

```
15 Вызывает FDetailsViewPropertyHandleTestBase::Setup()
16 Вызывает ASSERT_THAT(IsNotNull(PropertyHandle))
18 Записывает в PropertyHandleArray значение PropertyHandle->AsArray()
19 Вызывает ASSERT_THAT(IsNotNull(PropertyHandleArray, TEXT("Property handle is an array check")))
```

<a id="sym-1082256"></a>

## TEST_METHOD

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleArrayTest.cpp, строка 27 · function

```
TEST_METHOD(AddItem)
```

AST · строки 27–33

```
29 Объявляет — const int32 InitialSize = TestObject->TestValueSoftPtrArray.Num();
30 Объявляет — const FPropertyAccess::Result Result = PropertyHandleArray->AddItem();
31 Вызывает ASSERT_THAT(AreEqual(FPropertyAccess::Result::Success, Result, TEXT("Property handle added an item check")))
32 Вызывает ASSERT_THAT(AreEqual(1, TestObject->TestValueSoftPtrArray.Num() - InitialSize, TEXT("Array size of the editing object's property increased by one check")))
```

<a id="sym-1082257"></a>

## FDetailsViewPropertyHandleByteEnumTest

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleEnumTest.cpp, строка 18 · function

```
FDetailsViewPropertyHandleByteEnumTest()
```

AST · строки 18–18

```
18 Инициализирует — : FDetailsViewPropertyHandleTestBase("Properties", "TestByteEnum")
18 Пустое тело функции.
```

<a id="sym-1082258"></a>

## BEFORE_EACH

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleEnumTest.cpp, строка 20 · function

```
BEFORE_EACH()
```

AST · строки 20–24

```
22 Вызывает FDetailsViewPropertyHandleTestBase::Setup()
23 Вызывает ASSERT_THAT(IsNotNull(PropertyHandle))
```

<a id="sym-1082259"></a>

## TEST_METHOD

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleEnumTest.cpp, строка 26 · function

```
TEST_METHOD(GetValue_uint8)
```

AST · строки 26–34

```
28 Записывает в TestObject->TestByteEnum значение ETestByteEnum::Value1
30 Объявляет — uint8 Value = 0;
31 Объявляет — const FPropertyAccess::Result Result = PropertyHandle->GetValue(Value);
32 Вызывает ASSERT_THAT(AreEqual(FPropertyAccess::Result::Success, Result, TEXT("Property handle retrieved value check")))
33 Вызывает ASSERT_THAT(AreEqual(static_cast<uint8>(ETestByteEnum::Value1), Value, TEXT("The retrieved value is correct check")))
```

<a id="sym-1082260"></a>

## TEST_METHOD

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleEnumTest.cpp, строка 36 · function

```
TEST_METHOD(SetValue_uint8)
```

AST · строки 36–41

```
38 Объявляет — const FPropertyAccess::Result Result = PropertyHandle->SetValue(static_cast<uint8>(ETestByteEnum::Value2));
39 Вызывает ASSERT_THAT(AreEqual(FPropertyAccess::Result::Success, Result, TEXT("Property handle set value check")))
40 Вызывает ASSERT_THAT(AreEqual(ETestByteEnum::Value2, TestObject->TestByteEnum, TEXT("Property of the editing object is set correctly check")))
```

<a id="sym-1082261"></a>

## FDetailsViewPropertyHandleIntEnumTest

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleEnumTest.cpp, строка 49 · function

```
FDetailsViewPropertyHandleIntEnumTest()
```

AST · строки 49–49

```
49 Инициализирует — : FDetailsViewPropertyHandleTestBase("Properties", "TestIntEnum")
49 Пустое тело функции.
```

<a id="sym-1082262"></a>

## BEFORE_EACH

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleEnumTest.cpp, строка 51 · function

```
BEFORE_EACH()
```

AST · строки 51–55

```
53 Вызывает FDetailsViewPropertyHandleTestBase::Setup()
54 Вызывает ASSERT_THAT(IsNotNull(PropertyHandle))
```

<a id="sym-1082263"></a>

## TEST_METHOD

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleEnumTest.cpp, строка 57 · function

```
TEST_METHOD(GetValue_uint32)
```

AST · строки 57–65

```
59 Записывает в TestObject->TestIntEnum значение ETestIntEnum::Value1
61 Объявляет — uint32 Value = 0;
62 Объявляет — const FPropertyAccess::Result Result = PropertyHandle->GetValue(Value);
63 Вызывает ASSERT_THAT(AreEqual(FPropertyAccess::Result::Success, Result, TEXT("Property handle retrieved value check")))
64 Вызывает ASSERT_THAT(AreEqual(static_cast<uint32>(ETestIntEnum::Value1), Value, TEXT("The retrieved value is correct check")))
```

<a id="sym-1082264"></a>

## TEST_METHOD

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleEnumTest.cpp, строка 67 · function

```
TEST_METHOD(SetValue_uint32)
```

AST · строки 67–72

```
69 Объявляет — const FPropertyAccess::Result Result = PropertyHandle->SetValue(static_cast<uint32>(ETestIntEnum::Value2));
70 Вызывает ASSERT_THAT(AreEqual(FPropertyAccess::Result::Success, Result, TEXT("Property handle set value check")))
71 Вызывает ASSERT_THAT(AreEqual(ETestIntEnum::Value2, TestObject->TestIntEnum, TEXT("Property of the editing object is set correctly check")))
```

<a id="sym-1082265"></a>

## FDetailsViewPropertyHandleObjectTest

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleObjectTest.cpp, строка 9 · function

```
FDetailsViewPropertyHandleObjectTest()
```

AST · строки 9–9

```
9 Инициализирует — : FDetailsViewPropertyHandleTestBase("Properties", "TestValueSoftPtr")
9 Пустое тело функции.
```

<a id="sym-1082266"></a>

## TEST_METHOD

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleObjectTest.cpp, строка 15 · function

```
TEST_METHOD(SetValue_FAssetData)
```

AST · строки 15–21

```
17 Объявляет — UDetailsViewPropertyHandleTestValueClass* const TestValueObject = NewObject<UDetailsViewPropertyHandleTestValueClass>();
18 Объявляет — const FPropertyAccess::Result Result = PropertyHandle->SetValue(FAssetData(TestValueObject));
19 Вызывает ASSERT_THAT(AreEqual(FPropertyAccess::Result::Success, Result, TEXT("Property handle set value check")))
20 Вызывает ASSERT_THAT(AreEqual(TestValueObject, TestObject->TestValueSoftPtr.Get(), TEXT("Property of the editing object is set correctly check")))
```

<a id="sym-1082267"></a>

## TEST_METHOD

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleObjectTest.cpp, строка 23 · function

```
TEST_METHOD(SetValue_UObject)
```

AST · строки 23–29

```
25 Объявляет — UDetailsViewPropertyHandleTestValueClass* const TestValueObject = NewObject<UDetailsViewPropertyHandleTestValueClass>();
26 Объявляет — const FPropertyAccess::Result Result = PropertyHandle->SetValue(TestValueObject);
27 Вызывает ASSERT_THAT(AreEqual(FPropertyAccess::Result::Success, Result, TEXT("Property handle set value check")))
28 Вызывает ASSERT_THAT(AreEqual(TestValueObject, TestObject->TestValueSoftPtr.Get(), TEXT("Property of the editing object is set correctly check")))
```

<a id="sym-1082268"></a>

## TEST_METHOD

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleObjectTest.cpp, строка 31 · function

```
TEST_METHOD(GetValue_FAssetData)
```

AST · строки 31–40

```
33 Объявляет — UDetailsViewPropertyHandleTestValueClass* const TestValueObject = NewObject<UDetailsViewPropertyHandleTestValueClass>();
34 Записывает в TestObject->TestValueSoftPtr значение TestValueObject
36 Объявляет — FAssetData Value;
37 Объявляет — const FPropertyAccess::Result Result = PropertyHandle->GetValue(Value);
38 Вызывает ASSERT_THAT(AreEqual(FPropertyAccess::Result::Success, Result, TEXT("Property handle retrieved value check")))
39 Вызывает ASSERT_THAT(AreEqual(FAssetData(TestValueObject), Value, TEXT("The retrieved value is correct check")))
```

<a id="sym-1082269"></a>

## TEST_METHOD

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleObjectTest.cpp, строка 42 · function

```
TEST_METHOD(GetValue_UObject)
```

AST · строки 42–51

```
44 Объявляет — UDetailsViewPropertyHandleTestValueClass* const TestValueObject = NewObject<UDetailsViewPropertyHandleTestValueClass>();
45 Записывает в TestObject->TestValueSoftPtr значение TestValueObject
47 Объявляет — UObject* Value = nullptr;
48 Объявляет — const FPropertyAccess::Result Result = PropertyHandle->GetValue(Value);
49 Вызывает ASSERT_THAT(AreEqual(FPropertyAccess::Result::Success, Result, TEXT("Property handle retrieved value check")))
50 Вызывает ASSERT_THAT(AreEqual(Cast<UObject>(TestValueObject), Value, TEXT("The retrieved value is correct check")))
```

<a id="sym-1082270"></a>

## FDetailsViewPropertyHandleTestBase::FDetailsViewPropertyHandleTestBase

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleTestBase.h, строка 19 · function

```
FDetailsViewPropertyHandleTestBase::FDetailsViewPropertyHandleTestBase(const FString & InCategoryName,const FString & InPropertyName)
```

AST · строки 19–23

```
19 Инициализирует — : CategoryName(InCategoryName), PropertyName(InPropertyName)
22 Пустое тело функции.
```

<a id="sym-1082271"></a>

## FDetailsViewPropertyHandleTestBase::Setup

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleTestBase.h, строка 25 · function

```
void FDetailsViewPropertyHandleTestBase::Setup()
```

AST · строки 25–30

```
27 Записывает в TestObject значение NewObject<UDetailsViewPropertyHandleTestClass>()
28 Записывает в DetailsView значение CreateDetailsViewForObject(TestObject)
29 Вызывает FindPropertyHandleInDetailsView()
```

<a id="sym-1082272"></a>

## FDetailsViewPropertyHandleTestBase::CreateDetailsViewForObject

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleTestBase.h, строка 33 · function

```
TSharedRef<SDetailsView> FDetailsViewPropertyHandleTestBase::CreateDetailsViewForObject(UObject * InObject)
```

AST · строки 33–38

```
35 Объявляет — TSharedRef<SDetailsView> DetailsView = SNew(SDetailsView, FDetailsViewArgs());
36 Вызывает DetailsView->SetObject(InObject)
37 Возвращает DetailsView
```

<a id="sym-1082273"></a>

## FDetailsViewPropertyHandleTestBase::GetHeadNodeByName

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleTestBase.h, строка 40 · function

```
TSharedPtr<FDetailTreeNode> FDetailsViewPropertyHandleTestBase::GetHeadNodeByName(SDetailsView & DetailsView,const FString & HeadNodeName)
```

AST · строки 40–54

```
42 Объявляет — TArray<TWeakPtr<FDetailTreeNode>> WeakNodes;
43 Вызывает DetailsView.GetHeadNodes(WeakNodes)
45 Перебор — for (const TWeakPtr<FDetailTreeNode>& WeakNode : WeakNodes)
47   Если (TSharedPtr<FDetailTreeNode> Node = WeakNode.Pin())
49     Если (HeadNodeName.Equals(Node->GetNodeName().ToString()))
49       Возвращает Node
53 Возвращает nullptr
```

<a id="sym-1082274"></a>

## FDetailsViewPropertyHandleTestBase::GetChildNodeByName

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleTestBase.h, строка 56 · function

```
TSharedPtr<FDetailTreeNode> FDetailsViewPropertyHandleTestBase::GetChildNodeByName(FDetailTreeNode & ParentNode,const FString & ChildNodeName)
```

AST · строки 56–67

```
58 Объявляет — FDetailNodeList ChildNodes;
59 Вызывает ParentNode.GetChildren(ChildNodes, true)
61 Перебор — for (const TSharedRef<FDetailTreeNode>& Node : ChildNodes)
63   Если (ChildNodeName.Equals(Node->GetNodeName().ToString()))
63     Возвращает Node
66 Возвращает nullptr
```

<a id="sym-1082275"></a>

## FDetailsViewPropertyHandleTestBase::FindPropertyHandleInDetailsView

Source/Editor/PropertyEditor/Private/Tests/DetailsView/PropertyHandle/DetailsViewPropertyHandleTestBase.h, строка 69 · function

```
void FDetailsViewPropertyHandleTestBase::FindPropertyHandleInDetailsView()
```

AST · строки 69–82

```
71 Объявляет — const TSharedPtr<FDetailTreeNode> CategoryNode = GetHeadNodeByName(*DetailsView.Get(), CategoryName);
72 Вызывает ASSERT_THAT(IsNotNull(CategoryNode, FString::Printf(TEXT("Head node with name '%s' retrieved check"), *CategoryName)))
74 Объявляет — const TSharedPtr<FDetailTreeNode> PropertyNode = GetChildNodeByName(*CategoryNode.Get(), PropertyName);
75 Вызывает ASSERT_THAT(IsNotNull(PropertyNode, FString::Printf(TEXT("Child node with name '%s' retrieved check"), *PropertyName)))
77 Объявляет — const TSharedPtr<IDetailPropertyRow> PropertyRow = PropertyNode->GetRow();
78 Вызывает ASSERT_THAT(IsNotNull(PropertyRow, TEXT("Property row retrieved check")))
80 Записывает в PropertyHandle значение PropertyRow->GetPropertyHandle()
81 Вызывает ASSERT_THAT(IsNotNull(PropertyHandle, TEXT("Property handle retrieved check")))
```

<a id="sym-1082276"></a>

## FPropertyEditorTests_PropertyChangeListenerOwnerDestroyed::RunTest

Source/Editor/PropertyEditor/Private/Tests/PropertyChangeListenerTests.cpp, строка 31 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPropertyEditorTests_PropertyChangeListenerOwnerDestroyed,"PropertyEditor.PropertyChangeListener.OwnerDestroyed",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FPropertyEditorTests_PropertyChangeListenerOwnerDestroyed::RunTest(const FString & Parameters)
```

AST · строки 31–98

```
33 Объявляет — const FName ValuePropertyName = GET_MEMBER_NAME_CHECKED(UPropertyChangeListenerTestSubObject, Value);
34 Объявляет — const FName SubObjectPropertyName = GET_MEMBER_NAME_CHECKED(UPropertyChangeListenerTestObject, SubObject);
36 Объявляет — TStrongObjectPtr<UPropertyChangeListenerTestObject> TestObject( NewObject<UPropertyChangeListenerTestObject>() );
37 Записывает в TestObject->SubObject значение NewObject<UPropertyChangeListenerTestSubObject>( TestObject.Get() )
38 Записывает в TestObject->SubObject->Value значение 1.0f
40 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
41 Объявляет — TSharedPtr<IPropertyChangeListener> Listener = PropertyEditorModule.CreatePropertyChangeListener();
42 Вызывает REQUIRE(Listener.IsValid())
44 Объявляет — TArray<FName> ReportedProperties;
45 Вызывает Listener->GetOnPropertyChangedDelegate().AddLambda( [&ReportedProperties](const TArray<UObject*>& ChangedObjects, const IPropertyHandle& Handle) { if (const FProperty* ChangedProperty = Handle.GetProperty()) { ReportedProperties.Add( ChangedProperty->GetFName() ); } })
55 Объявляет — FPropertyListenerSettings Settings;
56 Записывает в Settings.bIgnoreArrayProperties значение true
57 Записывает в Settings.bIgnoreObjectProperties значение false
58 Записывает в Settings.RequiredPropertyFlags значение 0
59 Записывает в Settings.DisallowedPropertyFlags значение CPF_EditConst
61 Вызывает Listener->SetObject( *TestObject, Settings )
64 Записывает в TestObject->SubObject->Value значение 2.0f
65 Вызывает REQUIRE(Listener->ScanForChanges( /*bRecacheNewValues*/ true ))
66 Вызывает REQUIRE(ReportedProperties.Contains( ValuePropertyName ))
71 Объявляет — UPropertyChangeListenerTestSubObject* RetiredSubObject = TestObject->SubObject;
72 Вызывает RetiredSubObject->MarkAsGarbage()
73 Записывает в RetiredSubObject->Value значение 3.0f
75 Вызывает ReportedProperties.Reset()
76 Вызывает Listener->ScanForChanges( /*bRecacheNewValues*/ false )
77 Вызывает REQUIRE(!ReportedProperties.Contains( ValuePropertyName ))
81 Вызывает ReportedProperties.Reset()
82 Записывает в TestObject->SubObject значение nullptr
83 Записывает в RetiredSubObject значение nullptr
84 Вызывает CollectGarbage( RF_NoFlags, /*bPerformFullPurge*/ true )
86 Вызывает Listener->ScanForChanges( /*bRecacheNewValues*/ false )
87 Вызывает REQUIRE(!ReportedProperties.Contains( ValuePropertyName ))
90 Вызывает REQUIRE(ReportedProperties.Contains( SubObjectPropertyName ))
93 Вызывает ReportedProperties.Reset()
94 Вызывает Listener->ScanForChanges( /*bRecacheNewValues*/ true )
95 Вызывает REQUIRE(!ReportedProperties.Contains( ValuePropertyName ))
97 Возвращает true
```

<a id="sym-1082277"></a>

## FPropertyEditorTests_PropertyChangeListenerOwnerDestroyed::RunTest::__anonb622a3970102

Source/Editor/PropertyEditor/Private/Tests/PropertyChangeListenerTests.cpp, строка 47 · function

```
FPropertyEditorTests_PropertyChangeListenerOwnerDestroyed::RunTest::__anonb622a3970102(const TArray<UObject*>& ChangedObjects, const IPropertyHandle& Handle)
```

Лямбда AST · строки 47–52

```
46 Захват лямбды — [&ReportedProperties]
48 Если (const FProperty* ChangedProperty = Handle.GetProperty())
50   Вызывает ReportedProperties.Add( ChangedProperty->GetFName() )
```

<a id="sym-1082278"></a>

## FPropertyEditorTests_PropertyPermissions::RunTest

Source/Editor/PropertyEditor/Private/Tests/PropertyPermissionTests.cpp, строка 18 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPropertyEditorTests_PropertyPermissions,"PropertyEditor.PropertyPermissions",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FPropertyEditorTests_PropertyPermissions::RunTest(const FString & Parameters)
```

AST · строки 18–235

```
20 Объявляет — FTestPropertyPermissionList PermissionList;
21 Вызывает PermissionList.SetEnabled(true)
23 Объявляет — auto AddPermissionList = [&PermissionList](const UStruct* Struct, TConstArrayView<FName> AllowPropertyNames, TConstArrayView<FName> DenyPropertyNames, const EPropertyPermissionListRules Rules) { FNamePermissionList PropertyNameList; for (const FName PropertyName : AllowPropertyNames) { PropertyNameList.AddAllowListItem(FName(), PropertyName); } for (const FName PropertyName : DenyPropertyNames) { PropertyNameList.AddDenyListItem(FName(), PropertyName); } PermissionList.AddPermissionList(Struct, PropertyNameList, Rules, {}); };
38 Объявляет — auto TestDoesPropertyPassFilter = [this, &PermissionList](const UStruct* Struct, FName PropertyName, const bool bShouldPass, const TCHAR* What) { const bool bDidPass = PermissionList.DoesPropertyPassFilter(Struct, PropertyName); TestEqual(What, bDidPass, bShouldPass); };
50 Вызывает AddPermissionList(FPropertyEditorPermissionTestStructC::StaticStruct(), { "COne", "CTwo" }, {}, EPropertyPermissionListRules::UseExistingPermissionList)
51 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "AOne", true, TEXT("[Test1] AOne on struct A"))
52 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "ATwo", true, TEXT("[Test1] ATwo on struct A"))
53 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "AOne", true, TEXT("[Test1] AOne on struct B"))
54 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "ATwo", true, TEXT("[Test1] ATwo on struct B"))
55 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BOne", true, TEXT("[Test1] BOne on struct B"))
56 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BTwo", true, TEXT("[Test1] BTwo on struct B"))
57 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "AOne", false, TEXT("[Test1] AOne on struct C"))
58 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "ATwo", false, TEXT("[Test1] ATwo on struct C"))
59 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BOne", false, TEXT("[Test1] BOne on struct C"))
60 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BTwo", false, TEXT("[Test1] BTwo on struct C"))
61 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "COne", true, TEXT("[Test1] COne on struct C"))
62 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "CTwo", true, TEXT("[Test1] CTwo on struct C"))
69 Вызывает AddPermissionList(FPropertyEditorPermissionTestStructA::StaticStruct(), { "AOne" }, {}, EPropertyPermissionListRules::UseExistingPermissionList)
70 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "AOne", true, TEXT("[Test2] AOne on struct A"))
71 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "ATwo", false, TEXT("[Test2] ATwo on struct A"))
72 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "AOne", true, TEXT("[Test2] AOne on struct B"))
73 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "ATwo", false, TEXT("[Test2] ATwo on struct B"))
74 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BOne", false, TEXT("[Test2] BOne on struct B"))
75 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BTwo", false, TEXT("[Test2] BTwo on struct B"))
76 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "AOne", true, TEXT("[Test2] AOne on struct C"))
77 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "ATwo", false, TEXT("[Test2] ATwo on struct C"))
78 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BOne", false, TEXT("[Test2] BOne on struct C"))
79 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BTwo", false, TEXT("[Test2] BTwo on struct C"))
80 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "COne", true, TEXT("[Test2] COne on struct C"))
81 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "CTwo", true, TEXT("[Test2] CTwo on struct C"))
84 Вызывает PermissionList.ClearPermissionList()
90 Вызывает AddPermissionList(FPropertyEditorPermissionTestStructC::StaticStruct(), {}, {}, EPropertyPermissionListRules::AllowListAllProperties)
91 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "AOne", true, TEXT("[Test3] AOne on struct A"))
92 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "ATwo", true, TEXT("[Test3] ATwo on struct A"))
93 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "AOne", true, TEXT("[Test3] AOne on struct B"))
94 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "ATwo", true, TEXT("[Test3] ATwo on struct B"))
95 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BOne", true, TEXT("[Test3] BOne on struct B"))
96 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BTwo", true, TEXT("[Test3] BTwo on struct B"))
97 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "AOne", true, TEXT("[Test3] AOne on struct C"))
98 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "ATwo", true, TEXT("[Test3] ATwo on struct C"))
99 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BOne", true, TEXT("[Test3] BOne on struct C"))
100 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BTwo", true, TEXT("[Test3] BTwo on struct C"))
101 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "COne", true, TEXT("[Test3] COne on struct C"))
102 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "CTwo", true, TEXT("[Test3] CTwo on struct C"))
109 Вызывает AddPermissionList(FPropertyEditorPermissionTestStructA::StaticStruct(), { "AOne" }, {}, EPropertyPermissionListRules::UseExistingPermissionList)
110 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "AOne", true, TEXT("[Test4] AOne on struct A"))
111 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "ATwo", false, TEXT("[Test4] ATwo on struct A"))
112 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "AOne", true, TEXT("[Test4] AOne on struct B"))
113 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "ATwo", false, TEXT("[Test4] ATwo on struct B"))
114 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BOne", false, TEXT("[Test4] BOne on struct B"))
115 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BTwo", false, TEXT("[Test4] BTwo on struct B"))
116 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "AOne", true, TEXT("[Test4] AOne on struct C"))
117 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "ATwo", false, TEXT("[Test4] ATwo on struct C"))
118 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BOne", false, TEXT("[Test4] BOne on struct C"))
119 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BTwo", false, TEXT("[Test4] BTwo on struct C"))
120 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "COne", true, TEXT("[Test4] COne on struct C"))
121 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "CTwo", true, TEXT("[Test4] CTwo on struct C"))
124 Вызывает PermissionList.ClearPermissionList()
131 Вызывает AddPermissionList(FPropertyEditorPermissionTestStructB::StaticStruct(), { "Dummy" }, {}, EPropertyPermissionListRules::AllowListAllSubclassProperties)
132 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "AOne", true, TEXT("[Test5] AOne on struct A"))
133 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "ATwo", true, TEXT("[Test5] ATwo on struct A"))
134 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "AOne", false, TEXT("[Test5] AOne on struct B"))
135 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "ATwo", false, TEXT("[Test5] ATwo on struct B"))
136 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BOne", false, TEXT("[Test5] BOne on struct B"))
137 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BTwo", false, TEXT("[Test5] BTwo on struct B"))
138 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "AOne", false, TEXT("[Test5] AOne on struct C"))
139 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "ATwo", false, TEXT("[Test5] ATwo on struct C"))
140 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BOne", false, TEXT("[Test5] BOne on struct C"))
141 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BTwo", false, TEXT("[Test5] BTwo on struct C"))
142 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "COne", true, TEXT("[Test5] COne on struct C"))
143 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "CTwo", true, TEXT("[Test5] CTwo on struct C"))
149 Вызывает AddPermissionList(FPropertyEditorPermissionTestStructA::StaticStruct(), {}, {}, EPropertyPermissionListRules::AllowListAllProperties)
150 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "AOne", true, TEXT("[Test6] AOne on struct A"))
151 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "ATwo", true, TEXT("[Test6] ATwo on struct A"))
152 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "AOne", true, TEXT("[Test6] AOne on struct B"))
153 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "ATwo", true, TEXT("[Test6] ATwo on struct B"))
154 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BOne", false, TEXT("[Test6] BOne on struct B"))
155 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BTwo", false, TEXT("[Test6] BTwo on struct B"))
156 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "AOne", true, TEXT("[Test6] AOne on struct C"))
157 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "ATwo", true, TEXT("[Test6] ATwo on struct C"))
158 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BOne", false, TEXT("[Test6] BOne on struct C"))
159 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BTwo", false, TEXT("[Test6] BTwo on struct C"))
160 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "COne", true, TEXT("[Test6] COne on struct C"))
161 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "CTwo", true, TEXT("[Test6] CTwo on struct C"))
164 Вызывает PermissionList.ClearPermissionList()
173 Вызывает AddPermissionList(FPropertyEditorPermissionTestStructB::StaticStruct(), { "BOne" }, {}, EPropertyPermissionListRules::UseExistingPermissionList)
174 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "AOne", true, TEXT("[Test7] AOne on struct A"))
175 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "ATwo", true, TEXT("[Test7] ATwo on struct A"))
176 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "AOne", false, TEXT("[Test7] AOne on struct B"))
177 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "ATwo", false, TEXT("[Test7] ATwo on struct B"))
178 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BOne", true, TEXT("[Test7] BOne on struct B"))
179 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BTwo", false, TEXT("[Test7] BTwo on struct B"))
180 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "AOne", false, TEXT("[Test7] AOne on struct C"))
181 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "ATwo", false, TEXT("[Test7] ATwo on struct C"))
182 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BOne", true, TEXT("[Test7] BOne on struct C"))
183 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BTwo", false, TEXT("[Test7] BTwo on struct C"))
184 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "COne", false, TEXT("[Test7] COne on struct C"))
185 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "CTwo", false, TEXT("[Test7] CTwo on struct C"))
192 Вызывает AddPermissionList(FPropertyEditorPermissionTestStructA::StaticStruct(), {}, {}, EPropertyPermissionListRules::AllowListAllProperties)
193 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "AOne", true, TEXT("[Test8] AOne on struct A"))
194 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "ATwo", true, TEXT("[Test8] ATwo on struct A"))
195 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "AOne", true, TEXT("[Test8] AOne on struct B"))
196 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "ATwo", true, TEXT("[Test8] ATwo on struct B"))
197 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BOne", true, TEXT("[Test8] BOne on struct B"))
198 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BTwo", false, TEXT("[Test8] BTwo on struct B"))
199 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "AOne", true, TEXT("[Test8] AOne on struct C"))
200 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "ATwo", true, TEXT("[Test8] ATwo on struct C"))
201 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BOne", true, TEXT("[Test8] BOne on struct C"))
202 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BTwo", false, TEXT("[Test8] BTwo on struct C"))
203 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "COne", false, TEXT("[Test8] COne on struct C"))
204 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "CTwo", false, TEXT("[Test8] CTwo on struct C"))
207 Вызывает PermissionList.ClearPermissionList()
216 Вызывает AddPermissionList(FPropertyEditorPermissionTestStructA::StaticStruct(), { "Dummy" }, {}, EPropertyPermissionListRules::AllowListAllSubclassProperties)
217 Вызывает AddPermissionList(FPropertyEditorPermissionTestStructB::StaticStruct(), {}, { "BOne" }, EPropertyPermissionListRules::UseExistingPermissionList)
218 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "AOne", false, TEXT("[Test9] AOne on struct A"))
219 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructA::StaticStruct(), "ATwo", false, TEXT("[Test9] ATwo on struct A"))
220 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "AOne", false, TEXT("[Test9] AOne on struct B"))
221 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "ATwo", false, TEXT("[Test9] ATwo on struct B"))
222 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BOne", false, TEXT("[Test9] BOne on struct B"))
223 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructB::StaticStruct(), "BTwo", true, TEXT("[Test9] BTwo on struct B"))
224 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "AOne", false, TEXT("[Test9] AOne on struct C"))
225 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "ATwo", false, TEXT("[Test9] ATwo on struct C"))
226 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BOne", false, TEXT("[Test9] BOne on struct C"))
227 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "BTwo", true, TEXT("[Test9] BTwo on struct C"))
228 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "COne", true, TEXT("[Test9] COne on struct C"))
229 Вызывает TestDoesPropertyPassFilter(FPropertyEditorPermissionTestStructC::StaticStruct(), "CTwo", true, TEXT("[Test9] CTwo on struct C"))
232 Вызывает PermissionList.ClearPermissionList()
234 Возвращает true
```

<a id="sym-1082279"></a>

## FPropertyEditorTests_PropertyPermissions::RunTest::__anon2110a4740102

Source/Editor/PropertyEditor/Private/Tests/PropertyPermissionTests.cpp, строка 25 · function

```
FPropertyEditorTests_PropertyPermissions::RunTest::__anon2110a4740102(const UStruct* Struct, TConstArrayView<FName> AllowPropertyNames, TConstArrayView<FName> DenyPropertyNames, const EPropertyPermissionListRules Rules)
```

Лямбда AST · строки 25–36

```
24 Захват лямбды — [&PermissionList]
26 Объявляет — FNamePermissionList PropertyNameList;
27 Перебор — for (const FName PropertyName : AllowPropertyNames)
29   Вызывает PropertyNameList.AddAllowListItem(FName(), PropertyName)
31 Перебор — for (const FName PropertyName : DenyPropertyNames)
33   Вызывает PropertyNameList.AddDenyListItem(FName(), PropertyName)
35 Вызывает PermissionList.AddPermissionList(Struct, PropertyNameList, Rules, {})
```

<a id="sym-1082280"></a>

## FPropertyEditorTests_PropertyPermissions::RunTest::__anon2110a4740202

Source/Editor/PropertyEditor/Private/Tests/PropertyPermissionTests.cpp, строка 40 · function

```
FPropertyEditorTests_PropertyPermissions::RunTest::__anon2110a4740202(const UStruct* Struct, FName PropertyName, const bool bShouldPass, const TCHAR* What)
```

Лямбда AST · строки 40–43

```
39 Захват лямбды — [this, &PermissionList]
41 Объявляет — const bool bDidPass = PermissionList.DoesPropertyPassFilter(Struct, PropertyName);
42 Вызывает TestEqual(What, bDidPass, bShouldPass)
```

<a id="sym-1082281"></a>

## FPropertyEditorTests_SingleProperty::RunTest

Source/Editor/PropertyEditor/Private/Tests/SinglePropertyTests.cpp, строка 30 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPropertyEditorTests_SingleProperty,"PropertyEditor.SingleProperty",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FPropertyEditorTests_SingleProperty::RunTest(const FString & Parameters)
```

AST · строки 30–57

```
32 Объявляет — const FVector ExpectedValue(1.0, 2.0, 3.0);
34 Объявляет — UPropertyEditorSinglePropertyTestClass* TestObject = NewObject<UPropertyEditorSinglePropertyTestClass>();
35 Записывает в TestObject->Vector значение ExpectedValue
37 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
38 Объявляет — TSharedPtr<ISinglePropertyView> PropertyView = PropertyEditorModule.CreateSingleProperty(TestObject, "Vector", FSinglePropertyParams{});
41 Вызывает REQUIRE(PropertyView.IsValid())
43 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = PropertyView->GetPropertyHandle();
45 Вызывает REQUIRE(PropertyHandle.IsValid())
46 Вызывает REQUIRE(PropertyHandle->IsValidHandle())
48 Объявляет — FVector ReadVector;
49 Объявляет — FPropertyAccess::Result ReadResult = PropertyHandle->GetValue(ReadVector);
51 Вызывает EXPECT(FPropertyAccess::Success == ReadResult)
52 Вызывает EXPECT(ExpectedValue.X == ReadVector.X)
53 Вызывает EXPECT(ExpectedValue.Y == ReadVector.Y)
54 Вызывает EXPECT(ExpectedValue.Z == ReadVector.Z)
56 Возвращает true
```

<a id="sym-1082282"></a>

## FCategoryMenuComboButtonBuilder::FCategoryMenuComboButtonBuilder

Source/Editor/PropertyEditor/Private/UserInterface/Categories/CategoryMenuComboButtonBuilder.cpp, строка 5 · function

```
FCategoryMenuComboButtonBuilder::FCategoryMenuComboButtonBuilder(TSharedRef<FDetailsDisplayManager> InDetailsDisplayManager)
```

AST · строки 5–10

```
6 Инициализирует — : FToolElementRegistrationArgs("FCategoryMenuComboButtonBuilder"), DisplayManager(InDetailsDisplayManager)
9 Пустое тело функции.
```

<a id="sym-1082283"></a>

## FCategoryMenuComboButtonBuilder::Set_OnGetContent

Source/Editor/PropertyEditor/Private/UserInterface/Categories/CategoryMenuComboButtonBuilder.cpp, строка 12 · function

```
FCategoryMenuComboButtonBuilder & FCategoryMenuComboButtonBuilder::Set_OnGetContent(FOnGetContent InOnGetContent)
```

Границы Ctags · строки 12–17

```
14 Вызывает OnGetContent.Unbind()
15 Записывает в OnGetContent значение InOnGetContent
16 Возвращает *this
```

<a id="sym-1082284"></a>

## FCategoryMenuComboButtonBuilder::Bind_IsVisible

Source/Editor/PropertyEditor/Private/UserInterface/Categories/CategoryMenuComboButtonBuilder.cpp, строка 19 · function

```
FCategoryMenuComboButtonBuilder & FCategoryMenuComboButtonBuilder::Bind_IsVisible(TAttribute<EVisibility> InIsVisible)
```

Границы Ctags · строки 19–23

```
21 Записывает в IsVisible значение InIsVisible
22 Возвращает *this
```

<a id="sym-1082285"></a>

## FCategoryMenuComboButtonBuilder::GenerateWidget

Source/Editor/PropertyEditor/Private/UserInterface/Categories/CategoryMenuComboButtonBuilder.cpp, строка 25 · function

```
TSharedPtr<SWidget> FCategoryMenuComboButtonBuilder::GenerateWidget()
```

AST · строки 25–35

```
27 Возвращает DisplayManager->ShouldShowCategoryMenu() ? SNew( SComboButton ) .ComboButtonStyle( FAppStyle::Get(), "DetailsView.CategoryComboButton" ) .Visibility(EVisibility::Visible) .HasDownArrow(true) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("DetailsView.CategoryComboButton"))) .OnGetMenuContent(OnGetContent) : SNullWidget::NullWidget
```

<a id="sym-1082286"></a>

## FCategoryMenuComboButtonBuilder::operator *

Source/Editor/PropertyEditor/Private/UserInterface/Categories/CategoryMenuComboButtonBuilder.cpp, строка 37 · function

```
TSharedRef<SWidget> FCategoryMenuComboButtonBuilder::operator *()
```

AST · строки 37–40

```
39 Возвращает GenerateWidget().ToSharedRef()
```

<a id="sym-1082287"></a>

## FCategoryMenuComboButtonBuilder::~FCategoryMenuComboButtonBuilder

Source/Editor/PropertyEditor/Private/UserInterface/Categories/CategoryMenuComboButtonBuilder.cpp, строка 42 · function

```
FCategoryMenuComboButtonBuilder::~FCategoryMenuComboButtonBuilder()
```

Передаёт управление OnGetContent.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает OnGetContent.Unbind()
```

<a id="sym-1082288"></a>

## FPropertyDetailsUtilities::FPropertyDetailsUtilities

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 7 · function

```
FPropertyDetailsUtilities::FPropertyDetailsUtilities(IDetailsViewPrivate & InDetailsView)
```

AST · строки 7–10

```
8 Инициализирует — : DetailsViewPtr(StaticCastWeakPtr<IDetailsViewPrivate>(InDetailsView.AsWeak()))
9 Пустое тело функции.
```

<a id="sym-1082289"></a>

## FPropertyDetailsUtilities::GetNotifyHook

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 12 · function

```
class:FNotifyHook * FPropertyDetailsUtilities::GetNotifyHook() const
```

AST · строки 12–19

```
14 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
16   Возвращает DetailsView->GetNotifyHook()
18 Возвращает nullptr
```

<a id="sym-1082290"></a>

## FPropertyDetailsUtilities::AreFavoritesEnabled

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 21 · function

```
bool FPropertyDetailsUtilities::AreFavoritesEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–25

```
24 Возвращает false
```

<a id="sym-1082291"></a>

## FPropertyDetailsUtilities::ToggleFavorite

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 27 · function

```
void FPropertyDetailsUtilities::ToggleFavorite(const TSharedRef<FPropertyEditor> & PropertyEditor) const
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-1082292"></a>

## FPropertyDetailsUtilities::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 32 · function

```
void FPropertyDetailsUtilities::CreateColorPickerWindow(const TSharedRef<FPropertyEditor> & PropertyEditor,bool bUseAlpha) const
```

AST · строки 32–38

```
34 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
36   Вызывает DetailsView->CreateColorPickerWindow(PropertyEditor, bUseAlpha)
```

<a id="sym-1082293"></a>

## FPropertyDetailsUtilities::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 40 · function

```
void FPropertyDetailsUtilities::EnqueueDeferredAction(FSimpleDelegate DeferredAction)
```

AST · строки 40–46

```
42 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
44   Вызывает DetailsView->EnqueueDeferredAction(DeferredAction)
```

<a id="sym-1082294"></a>

## FPropertyDetailsUtilities::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 48 · function

```
bool FPropertyDetailsUtilities::IsPropertyEditingEnabled() const
```

AST · строки 48–55

```
50 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
52   Возвращает DetailsView->IsPropertyEditingEnabled()
54 Возвращает false
```

<a id="sym-1082295"></a>

## FPropertyDetailsUtilities::ForceRefresh

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 57 · function

```
void FPropertyDetailsUtilities::ForceRefresh()
```

AST · строки 57–63

```
59 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
61   Вызывает DetailsView->ForceRefresh()
```

<a id="sym-1082296"></a>

## FPropertyDetailsUtilities::RequestRefresh

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 65 · function

```
void FPropertyDetailsUtilities::RequestRefresh()
```

AST · строки 65–71

```
67 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
69   Вызывает DetailsView->RefreshTree()
```

<a id="sym-1082297"></a>

## FPropertyDetailsUtilities::RequestForceRefresh

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 73 · function

```
void FPropertyDetailsUtilities::RequestForceRefresh()
```

AST · строки 73–79

```
75 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
77   Вызывает DetailsView->RequestForceRefresh()
```

<a id="sym-1082298"></a>

## FPropertyDetailsUtilities::GetThumbnailPool

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 81 · function

```
TSharedPtr<class FAssetThumbnailPool> FPropertyDetailsUtilities::GetThumbnailPool() const
```

AST · строки 81–88

```
83 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
85   Возвращает DetailsView->GetThumbnailPool()
87 Возвращает {}
```

<a id="sym-1082299"></a>

## FPropertyDetailsUtilities::GetClassViewerFilters

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 90 · function

```
const TArray<TSharedRef<class IClassViewerFilter>> & FPropertyDetailsUtilities::GetClassViewerFilters() const
```

Границы Ctags · строки 90–99

```
92 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
94   Возвращает DetailsView->GetClassViewerFilters()
97 Объявляет — static TArray<TSharedRef<class IClassViewerFilter>> Empty;
98 Возвращает Empty
```

<a id="sym-1082300"></a>

## FPropertyDetailsUtilities::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 101 · function

```
void FPropertyDetailsUtilities::NotifyFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 101–107

```
103 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
105   Вызывает DetailsView->NotifyFinishedChangingProperties(PropertyChangedEvent)
```

<a id="sym-1082301"></a>

## FPropertyDetailsUtilities::DontUpdateValueWhileEditing

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 109 · function

```
bool FPropertyDetailsUtilities::DontUpdateValueWhileEditing() const
```

AST · строки 109–116

```
111 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
113   Возвращает DetailsView->DontUpdateValueWhileEditing()
115 Возвращает true
```

<a id="sym-1082302"></a>

## FPropertyDetailsUtilities::GetSelectedObjects

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 118 · function

```
const TArray<TWeakObjectPtr<UObject>> & FPropertyDetailsUtilities::GetSelectedObjects() const
```

Границы Ctags · строки 118–127

```
120 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
122   Возвращает DetailsView->GetSelectedObjects()
125 Объявляет — static TArray<TWeakObjectPtr<UObject>> Empty;
126 Возвращает Empty
```

<a id="sym-1082303"></a>

## FPropertyDetailsUtilities::HasClassDefaultObject

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.cpp, строка 129 · function

```
bool FPropertyDetailsUtilities::HasClassDefaultObject() const
```

AST · строки 129–136

```
131 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = DetailsViewPtr.Pin())
133   Возвращает DetailsView->HasClassDefaultObject()
135 Возвращает false
```

<a id="sym-1082304"></a>

## FPropertyDetailsUtilities::FPropertyDetailsUtilities

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 14 · prototype

```
FPropertyDetailsUtilities::FPropertyDetailsUtilities(IDetailsViewPrivate & InDetailsView)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082288)

<a id="sym-1082305"></a>

## FPropertyDetailsUtilities::GetNotifyHook

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 16 · prototype

```
class:FNotifyHook * FPropertyDetailsUtilities::GetNotifyHook() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082289)

Комментарий исходника

```
IPropertyUtilities interface
```

<a id="sym-1082306"></a>

## FPropertyDetailsUtilities::AreFavoritesEnabled

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 17 · prototype

```
bool FPropertyDetailsUtilities::AreFavoritesEnabled() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082290)

<a id="sym-1082307"></a>

## FPropertyDetailsUtilities::ToggleFavorite

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 18 · prototype

```
void FPropertyDetailsUtilities::ToggleFavorite(const TSharedRef<class FPropertyEditor> & PropertyEditor) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082291)

<a id="sym-1082308"></a>

## FPropertyDetailsUtilities::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 19 · prototype

```
void FPropertyDetailsUtilities::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082292)

<a id="sym-1082309"></a>

## FPropertyDetailsUtilities::EnqueueDeferredAction

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 20 · prototype

```
void FPropertyDetailsUtilities::EnqueueDeferredAction(FSimpleDelegate DeferredAction)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082293)

<a id="sym-1082310"></a>

## FPropertyDetailsUtilities::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 21 · prototype

```
bool FPropertyDetailsUtilities::IsPropertyEditingEnabled() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082294)

<a id="sym-1082311"></a>

## FPropertyDetailsUtilities::ForceRefresh

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 22 · prototype

```
void FPropertyDetailsUtilities::ForceRefresh()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082295)

<a id="sym-1082312"></a>

## FPropertyDetailsUtilities::RequestRefresh

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 23 · prototype

```
void FPropertyDetailsUtilities::RequestRefresh()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082296)

<a id="sym-1082313"></a>

## FPropertyDetailsUtilities::RequestForceRefresh

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 24 · prototype

```
void FPropertyDetailsUtilities::RequestForceRefresh()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082297)

<a id="sym-1082314"></a>

## FPropertyDetailsUtilities::GetThumbnailPool

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 25 · prototype

```
TSharedPtr<class FAssetThumbnailPool> FPropertyDetailsUtilities::GetThumbnailPool() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082298)

<a id="sym-1082315"></a>

## FPropertyDetailsUtilities::NotifyStartedChangingProperties

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 26 · function

```
void FPropertyDetailsUtilities::NotifyStartedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Границы Ctags · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1082316"></a>

## FPropertyDetailsUtilities::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 27 · prototype

```
void FPropertyDetailsUtilities::NotifyFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082300)

<a id="sym-1082317"></a>

## FPropertyDetailsUtilities::DontUpdateValueWhileEditing

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 28 · prototype

```
bool FPropertyDetailsUtilities::DontUpdateValueWhileEditing() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082301)

<a id="sym-1082318"></a>

## FPropertyDetailsUtilities::GetSelectedObjects

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 29 · prototype

```
const TArray<TWeakObjectPtr<UObject>> & FPropertyDetailsUtilities::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082302)

<a id="sym-1082319"></a>

## FPropertyDetailsUtilities::HasClassDefaultObject

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 30 · prototype

```
bool FPropertyDetailsUtilities::HasClassDefaultObject() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082303)

<a id="sym-1082320"></a>

## FPropertyDetailsUtilities::GetClassViewerFilters

Source/Editor/PropertyEditor/Private/UserInterface/PropertyDetails/PropertyDetailsUtilities.h, строка 31 · prototype

```
const TArray<TSharedRef<class IClassViewerFilter>> & FPropertyDetailsUtilities::GetClassViewerFilters() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082299)

<a id="sym-1082321"></a>

## PropertyEditorConstants::GetOverlayBrush

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/PropertyEditorConstants.cpp, строка 20 · function

```
const FSlateBrush * PropertyEditorConstants::GetOverlayBrush(const TSharedRef<class FPropertyEditor> PropertyEditor)
```

AST · строки 20–23

```
22 Возвращает FAppStyle::GetBrush( TEXT("PropertyWindow.NoOverlayColor") )
```

<a id="sym-1082322"></a>

## PropertyEditorConstants::GetRowBackgroundColor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/PropertyEditorConstants.cpp, строка 25 · function

```
FSlateColor PropertyEditorConstants::GetRowBackgroundColor(int32 IndentLevel,bool IsHovered)
```

AST · строки 25–57

```
27 Объявляет — int32 ColorIndex = 0;
28 Объявляет — int32 Increment = 1;
30 Цикл — for (int i = 0; i < IndentLevel; ++i)
32   Обновляет ColorIndex операцией += с Increment
34   Если (ColorIndex == 0 || ColorIndex == 3)
36     Записывает в Increment значение -Increment
40 Объявляет — static const uint8 ColorOffsets[] = { 0, 4, (4 + 2), (6 + 4), (10 + 6) };
45 Объявляет — const FSlateColor BaseSlateColor = IsHovered ? FAppStyle::Get().GetSlateColor("Colors.Header") : FAppStyle::Get().GetSlateColor("Colors.Panel");
49 Объявляет — const FColor BaseColor = BaseSlateColor.GetSpecifiedColor().ToFColor(true);
51 Объявляет — const FColor ColorWithOffset( BaseColor.R + ColorOffsets[ColorIndex], BaseColor.G + ColorOffsets[ColorIndex], BaseColor.B + ColorOffsets[ColorIndex]);
56 Возвращает FSlateColor(FLinearColor::FromSRGBColor(ColorWithOffset))
```

<a id="sym-1082323"></a>

## PropertyEditorConstants::GetOverlayBrush

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/PropertyEditorConstants.h, строка 32 · prototype

```
const FSlateBrush * PropertyEditorConstants::GetOverlayBrush(const TSharedRef<class FPropertyEditor> PropertyEditor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082321)

<a id="sym-1082324"></a>

## PropertyEditorConstants::GetRowBackgroundColor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/PropertyEditorConstants.h, строка 34 · prototype

```
FSlateColor PropertyEditorConstants::GetRowBackgroundColor(int32 IndentLevel,bool IsHovered)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082322)

<a id="sym-1082325"></a>

## SPropertyAssetPicker::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyAssetPicker.cpp, строка 13 · function

```
void SPropertyAssetPicker::Construct(const FArguments & InArgs)
```

AST · строки 13–47

```
15 Записывает в OnAssetSelected значение InArgs._OnAssetSelected
16 Записывает в OnGetAllowedClasses значение InArgs._OnGetAllowedClasses
17 Записывает в PropertyHandle значение InArgs._PropertyHandle
19 Операция — ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SAssignNew( AssetPickerAnchor, SMenuAnchor ) .Placement( MenuPlacement_AboveAnchor ) .OnGetMenuContent( this, &SPropertyAssetPicker::OnGenerateAssetPicker ) ] + SVerticalBox::Slot() .FillHeight(1) [ SNew( SButton ) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .OnClicked( this, &SPropertyAssetPicker::OnClicked ) .ToolTipText(LOCTEXT("PickButtonLabel", "Pick Asset")) .ContentPadding(0.0f) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable(false) [ SNew( SImage ) .Image( FAppStyle::GetBrush("PropertyWindow.Button_PickAsset") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ]
```

<a id="sym-1082326"></a>

## SPropertyAssetPicker::OnClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyAssetPicker.cpp, строка 49 · function

```
FReply SPropertyAssetPicker::OnClicked()
```

AST · строки 49–53

```
51 Вызывает AssetPickerAnchor->SetIsOpen( true )
52 Возвращает FReply::Handled()
```

<a id="sym-1082327"></a>

## SPropertyAssetPicker::OnGenerateAssetPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyAssetPicker.cpp, строка 55 · function

```
TSharedRef<SWidget> SPropertyAssetPicker::OnGenerateAssetPicker()
```

AST · строки 55–97

```
57 Объявляет — TArray<const UClass*> AllowedClasses;
58 Вызывает OnGetAllowedClasses.ExecuteIfBound( AllowedClasses )
60 Если ( AllowedClasses.Num() == 0 )
63   Вызывает AllowedClasses.Add( UObject::StaticClass() )
65 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
67 Объявляет — FAssetPickerConfig AssetPickerConfig;
68 Цикл — for ( auto ClassIt = AllowedClasses.CreateConstIterator(); ClassIt; ++ClassIt )
70   Объявляет — const UClass* Class = (*ClassIt);
71   Вызывает AssetPickerConfig.Filter.ClassPaths.Add( Class->GetClassPathName() )
74 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
76 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SPropertyAssetPicker::OnAssetSelectedFromPicker)
77 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateSP(this, &SPropertyAssetPicker::OnAssetEnterPressedFromPicker)
78 Записывает в AssetPickerConfig.bAllowDragging значение false
80 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
82 Записывает в AssetPickerConfig.PropertyHandle значение PropertyHandle
84 Объявляет — TSharedRef<SWidget> MenuContent = SNew(SBox) .HeightOverride(300.0f) .WidthOverride(300.0f) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ];
96 Возвращает MenuContent
```

<a id="sym-1082328"></a>

## SPropertyAssetPicker::OnAssetSelectedFromPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyAssetPicker.cpp, строка 99 · function

```
void SPropertyAssetPicker::OnAssetSelectedFromPicker(const struct FAssetData & AssetData)
```

AST · строки 99–105

```
102 Вызывает AssetPickerAnchor->SetIsOpen( false )
104 Вызывает OnAssetSelected.ExecuteIfBound( AssetData.GetAsset() )
```

<a id="sym-1082329"></a>

## SPropertyAssetPicker::OnAssetEnterPressedFromPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyAssetPicker.cpp, строка 107 · function

```
void SPropertyAssetPicker::OnAssetEnterPressedFromPicker(const TArray<struct FAssetData> & AssetData)
```

AST · строки 107–116

```
110 Вызывает AssetPickerAnchor->SetIsOpen( false )
112 Если (AssetData.Num() > 0)
114   Вызывает OnAssetSelected.ExecuteIfBound( AssetData[0].GetAsset() )
```

<a id="sym-1082330"></a>

## SPropertyAssetPicker::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyAssetPicker.h, строка 15 · function

```
SPropertyAssetPicker::SLATE_BEGIN_ARGS(SPropertyAssetPicker)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1082331"></a>

## SPropertyAssetPicker::SLATE_EVENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyAssetPicker.h, строка 16 · prototype

```
SPropertyAssetPicker::SLATE_EVENT(FOnGetAllowedClasses,OnGetAllowedClasses)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1082332"></a>

## SPropertyAssetPicker::OnClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyAssetPicker.h, строка 24 · prototype

```
FReply SPropertyAssetPicker::OnClicked()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082326)

<a id="sym-1082333"></a>

## SPropertyAssetPicker::OnGenerateAssetPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyAssetPicker.h, строка 26 · prototype

```
TSharedRef<SWidget> SPropertyAssetPicker::OnGenerateAssetPicker()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082327)

<a id="sym-1082334"></a>

## SPropertyAssetPicker::OnAssetSelectedFromPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyAssetPicker.h, строка 28 · prototype

```
void SPropertyAssetPicker::OnAssetSelectedFromPicker(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082328)

<a id="sym-1082335"></a>

## SPropertyAssetPicker::OnAssetEnterPressedFromPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyAssetPicker.h, строка 29 · prototype

```
void SPropertyAssetPicker::OnAssetEnterPressedFromPicker(const TArray<struct FAssetData> & AssetData)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082329)

<a id="sym-1082336"></a>

## SPropertyComboBox::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.cpp, строка 20 · function

```
void SPropertyComboBox::Construct(const FArguments & InArgs)
```

AST · строки 20–65

```
22 Записывает в ComboItemList значение InArgs._ComboItemList.Get()
23 Записывает в RestrictedList значение InArgs._RestrictedList.Get()
24 Записывает в RichToolTips значение InArgs._RichToolTipList
25 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
26 Записывает в ShowSearchForItemCount значение InArgs._ShowSearchForItemCount
27 Записывает в Font значение InArgs._Font
30 Объявляет — const FString VisibleText = InArgs._VisibleText.Get();
31 Объявляет — TSharedPtr<FString> InitiallySelectedItem = NULL;
32 Цикл — for(int32 ItemIndex = 0; ItemIndex < ComboItemList.Num(); ++ItemIndex)
34   Если (*ComboItemList[ItemIndex].Get() == VisibleText)
36     Если (RichToolTips.IsValidIndex(ItemIndex))
38       Вызывает SetToolTip(RichToolTips[ItemIndex])
40     Иначе
42       Вызывает SetToolTip(nullptr)
45     Записывает в InitiallySelectedItem значение ComboItemList[ItemIndex]
46     Выходит из ближайшего цикла или switch — break;
50 Объявляет — auto VisibleTextAttr = InArgs._VisibleText;
51 Вызывает SSearchableComboBox::Construct(SSearchableComboBox::FArguments() .Content() [ SNew( STextBlock ) .Text_Lambda( [=] { return (VisibleTextAttr.IsSet()) ? FText::FromString(VisibleTextAttr.Get()) : FText::GetEmpty(); } ) .Font( Font ) ] .OptionsSource(&ComboItemList) .OnGenerateWidget(this, &SPropertyComboBox::OnGenerateComboWidget) .OnSelectionChanged(this, &SPropertyComboBox::OnSelectionChangedInternal) .OnComboBoxOpening(InArgs._OnComboBoxOpening) .InitiallySelectedItem(InitiallySelectedItem) .SearchVisibility(this, &SPropertyComboBox::GetSearchVisibility) )
```

<a id="sym-1082337"></a>

## SPropertyComboBox::Construct::__anon443cbd9c0102

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.cpp, строка 55 · function

```
SPropertyComboBox::Construct::__anon443cbd9c0102
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [=]
55 Возвращает (VisibleTextAttr.IsSet()) ? FText::FromString(VisibleTextAttr.Get()) : FText::GetEmpty()
```

<a id="sym-1082338"></a>

## SPropertyComboBox::~SPropertyComboBox

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.cpp, строка 67 · function

```
SPropertyComboBox::~SPropertyComboBox()
```

AST · строки 67–73

```
69 Если (IsOpen())
71   Вызывает SetIsOpen(false)
```

<a id="sym-1082339"></a>

## SPropertyComboBox::SetSelectedItem

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.cpp, строка 75 · function

```
void SPropertyComboBox::SetSelectedItem(const FString & InSelectedItem)
```

AST · строки 75–99

```
78 Цикл — for(int32 ItemIndex = 0; ItemIndex < ComboItemList.Num(); ++ItemIndex)
80   Если (*ComboItemList[ItemIndex].Get() == InSelectedItem)
82     Если (RichToolTips.IsValidIndex(ItemIndex))
84       Вызывает SetToolTip(RichToolTips[ItemIndex])
86     Иначе
88       Вызывает SetToolTip(nullptr)
91     Вызывает SSearchableComboBox::SetSelectedItem(ComboItemList[ItemIndex])
92     Завершает вызов без значения
97 Вызывает SSearchableComboBox::ClearSelection()
```

<a id="sym-1082340"></a>

## SPropertyComboBox::SetItemList

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.cpp, строка 101 · function

```
void SPropertyComboBox::SetItemList(TArray<TSharedPtr<FString>> & InItemList,TArray<TSharedPtr<SToolTip>> & InRichTooltips,TArray<bool> & InRestrictedList)
```

AST · строки 101–107

```
103 Записывает в ComboItemList значение InItemList
104 Записывает в RichToolTips значение InRichTooltips
105 Записывает в RestrictedList значение InRestrictedList
106 Вызывает RefreshOptions()
```

<a id="sym-1082341"></a>

## SPropertyComboBox::OnSelectionChangedInternal

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.cpp, строка 109 · function

```
void SPropertyComboBox::OnSelectionChangedInternal(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 109–138

```
111 Объявляет — bool bEnabled = true;
113 Если (!InSelectedItem.IsValid())
115   Завершает вызов без значения
118 Если (RestrictedList.Num() > 0)
120   Объявляет — int32 Index = 0;
121   Цикл — for( ; Index < ComboItemList.Num() ; ++Index )
123     Если ( *ComboItemList[Index] == *InSelectedItem )
124       Выходит из ближайшего цикла или switch — break;
127   Если ( Index < ComboItemList.Num() )
129     Записывает в bEnabled значение !RestrictedList[Index]
133 Если ( bEnabled )
135   Вызывает OnSelectionChanged.ExecuteIfBound( InSelectedItem, SelectInfo )
136   Вызывает SetSelectedItem(*InSelectedItem)
```

<a id="sym-1082342"></a>

## SPropertyComboBox::OnGenerateComboWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.cpp, строка 140 · function

```
TSharedRef<SWidget> SPropertyComboBox::OnGenerateComboWidget(TSharedPtr<FString> InComboString)
```

AST · строки 140–167

```
143 Объявляет — TSharedPtr<SToolTip> RichToolTip = nullptr;
144 Объявляет — bool bEnabled = true;
145 Если (RichToolTips.Num() > 0)
147   Объявляет — int32 Index = ComboItemList.IndexOfByKey(InComboString);
148   Если (Index >= 0)
151     Вызывает check(ComboItemList.Num() == RichToolTips.Num())
152     Записывает в RichToolTip значение RichToolTips[Index]
154     Если ( RestrictedList.Num() > 0 )
156       Записывает в bEnabled значение !RestrictedList[Index]
161 Возвращает SNew( STextBlock ) .Text( FText::FromString(*InComboString) ) .Font( Font ) .ToolTip(RichToolTip) .IsEnabled(bEnabled)
```

<a id="sym-1082343"></a>

## SPropertyComboBox::GetSearchVisibility

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.cpp, строка 169 · function

```
EVisibility SPropertyComboBox::GetSearchVisibility() const
```

AST · строки 169–177

```
171 Если (ShowSearchForItemCount >= 0 && ComboItemList.Num() >= ShowSearchForItemCount)
173   Возвращает EVisibility::Visible
176 Возвращает EVisibility::Collapsed
```

<a id="sym-1082344"></a>

## SPropertyComboBox::OnKeyDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.cpp, строка 179 · function

```
FReply SPropertyComboBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 179–235

```
181 Объявляет — const FKey Key = InKeyEvent.GetKey();
183 Если (Key == EKeys::Up)
185   Объявляет — const int32 SelectionIndex = ComboItemList.Find( GetSelectedItem() );
186   Если ( SelectionIndex >= 1 )
188     Если (RestrictedList.Num() > 0)
191       Цикл — for(int32 TestIndex = SelectionIndex - 1; TestIndex >= 0; TestIndex--)
193         Если (!RestrictedList[TestIndex])
195           Вызывает SSearchableComboBox::SetSelectedItem(ComboItemList[TestIndex])
196           Выходит из ближайшего цикла или switch — break;
200     Иначе
202       Вызывает SSearchableComboBox::SetSelectedItem(ComboItemList[SelectionIndex - 1])
206   Возвращает FReply::Handled()
208 Иначе
208   Если (Key == EKeys::Down)
210     Объявляет — const int32 SelectionIndex = ComboItemList.Find( GetSelectedItem() );
211     Если ( SelectionIndex < ComboItemList.Num() - 1 )
213       Если (RestrictedList.Num() > 0)
216         Цикл — for(int32 TestIndex = SelectionIndex + 1; TestIndex < RestrictedList.Num() && TestIndex < ComboItemList.Num(); TestIndex++)
218           Если (!RestrictedList[TestIndex])
220             Вызывает SSearchableComboBox::SetSelectedItem(ComboItemList[TestIndex])
221             Выходит из ближайшего цикла или switch — break;
225       Иначе
227         Вызывает SSearchableComboBox::SetSelectedItem(ComboItemList[SelectionIndex + 1])
231     Возвращает FReply::Handled()
234 Возвращает SSearchableComboBox::OnKeyDown( MyGeometry, InKeyEvent )
```

<a id="sym-1082345"></a>

## SPropertyComboBox::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.h, строка 28 · function

```
SPropertyComboBox::SLATE_BEGIN_ARGS(SPropertyComboBox)
```

AST · строки 28–31

```
29 Инициализирует — : _Font( FAppStyle::GetFontStyle( PropertyEditorConstants::PropertyFontStyle ) ) , _ShowSearchForItemCount(-1)
31 Пустое тело функции.
```

<a id="sym-1082346"></a>

## SPropertyComboBox::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.h, строка 32 · prototype

```
SPropertyComboBox::SLATE_ATTRIBUTE(TArray<TSharedPtr<FString>>,ComboItemList)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1082347"></a>

## SPropertyComboBox::~SPropertyComboBox

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.h, строка 45 · prototype

```
SPropertyComboBox::~SPropertyComboBox()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082338)

<a id="sym-1082348"></a>

## SPropertyComboBox::SetSelectedItem

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.h, строка 51 · prototype

```
DLLEXPORT void SPropertyComboBox::SetSelectedItem(const FString & InSelectedItem)
```

Комментарий исходника

```
Sets the currently selected item for the combo box.
@param InSelectedItem			The name of the item to select.
```

<a id="sym-1082349"></a>

## SPropertyComboBox::SetItemList

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.h, строка 59 · prototype

```
void SPropertyComboBox::SetItemList(TArray<TSharedPtr<FString>> & InItemList,TArray<TSharedPtr<SToolTip>> & InRichTooltips,TArray<bool> & InRestrictedList)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082340)

Комментарий исходника

```
Sets the item list for the combo box.
@param InItemList			The item list to use.
@param InTooltipList		The list of tooltips to use.
@param InRestrictedList		The list of restricted items.
```

<a id="sym-1082350"></a>

## SPropertyComboBox::OnSelectionChangedInternal

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.h, строка 64 · prototype

```
void SPropertyComboBox::OnSelectionChangedInternal(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082341)

<a id="sym-1082351"></a>

## SPropertyComboBox::OnGenerateComboWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.h, строка 66 · prototype

```
TSharedRef<SWidget> SPropertyComboBox::OnGenerateComboWidget(TSharedPtr<FString> InComboString)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082342)

<a id="sym-1082352"></a>

## SPropertyComboBox::GetSearchVisibility

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.h, строка 68 · prototype

```
EVisibility SPropertyComboBox::GetSearchVisibility() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082343)

<a id="sym-1082353"></a>

## SPropertyComboBox::OnKeyDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyComboBox.h, строка 71 · prototype

```
FReply SPropertyComboBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082344)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1082354"></a>

## SPropertyEditor::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditor.cpp, строка 8 · function

```
void SPropertyEditor::Construct(const FArguments & InArgs,const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

AST · строки 8–24

```
10 Записывает в PropertyEditor значение InPropertyEditor
12 Если (ShouldShowValue(InPropertyEditor))
14   Операция — ChildSlot [ // Make a read only text box so that copy still works SNew(SEditableTextBox) .Text(InPropertyEditor, &FPropertyEditor::GetValueAsText) .ToolTipText(InPropertyEditor, &FPropertyEditor::GetValueAsText) .Font(InArgs._Font) .IsReadOnly(true) ]
```

<a id="sym-1082355"></a>

## SPropertyEditor::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditor.cpp, строка 26 · function

```
void SPropertyEditor::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth) const
```

AST · строки 26–41

```
28 Записывает в OutMinDesiredWidth значение 125.0f
29 Записывает в OutMaxDesiredWidth значение 0.0f
31 Если (PropertyEditor.IsValid())
33   Объявляет — const FProperty* Property = PropertyEditor->GetProperty();
34   Если (Property && Property->IsA<FStructProperty>())
37     Записывает в OutMinDesiredWidth значение 0
38     Записывает в OutMaxDesiredWidth значение 130.0f
```

<a id="sym-1082356"></a>

## SPropertyEditor::ShouldShowValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditor.cpp, строка 43 · function

```
bool SPropertyEditor::ShouldShowValue(const TSharedRef<FPropertyEditor> & InPropertyEditor) const
```

AST · строки 43–46

```
45 Возвращает PropertyEditor->GetProperty() && !PropertyEditor->GetProperty()->IsA<FStructProperty>()
```

<a id="sym-1082357"></a>

## SPropertyEditor::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditor.h, строка 15 · function

```
SPropertyEditor::SLATE_BEGIN_ARGS(SPropertyEditor)
```

AST · строки 15–17

```
16 Инициализирует — : _Font(FAppStyle::GetFontStyle(PropertyEditorConstants::PropertyFontStyle))
17 Пустое тело функции.
```

<a id="sym-1082358"></a>

## SPropertyEditor::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditor.h, строка 18 · prototype

```
SPropertyEditor::SLATE_ATTRIBUTE(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1082359"></a>

## SPropertyEditor::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditor.h, строка 22 · prototype

```
void SPropertyEditor::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082355)

<a id="sym-1082360"></a>

## SPropertyEditor::ShouldShowValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditor.h, строка 25 · prototype

```
bool SPropertyEditor::ShouldShowValue(const TSharedRef<FPropertyEditor> & InPropertyEditor) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082356)

<a id="sym-1082361"></a>

## SPropertyEditorArray::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.cpp, строка 13 · function

```
void SPropertyEditorArray::Construct(const FArguments & InArgs,const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

AST · строки 13–44

```
15 Записывает в PropertyEditor значение InPropertyEditor
17 Объявляет — TAttribute<FText> TextAttr;
18 Если (PropertyEditorHelpers::IsStaticArray(*InPropertyEditor->GetPropertyNode()))
21   Вызывает TextAttr.Set(GetArrayTextValue())
23 Иначе
25   Вызывает TextAttr.Bind(this, &SPropertyEditorArray::GetArrayTextValue)
28 Операция — ChildSlot .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SDropTarget) .OnDropped(this, &SPropertyEditorArray::OnDragDropTarget) .OnAllowDrop(this, &SPropertyEditorArray::WillAddValidElements) .OnIsRecognized(this, &SPropertyEditorArray::IsValidAssetDropOp) .Content() [ SNew(STextBlock) .Text(TextAttr) .Font(InArgs._Font) ] ]
43 Вызывает SetEnabled(TAttribute<bool>(this, &SPropertyEditorArray::CanEdit))
```

<a id="sym-1082362"></a>

## SPropertyEditorArray::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.cpp, строка 46 · function

```
bool SPropertyEditorArray::Supports(const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

AST · строки 46–52

```
48 Объявляет — const FProperty* NodeProperty = InPropertyEditor->GetProperty();
50 Возвращает PropertyEditorHelpers::IsStaticArray(*InPropertyEditor->GetPropertyNode()) || PropertyEditorHelpers::IsDynamicArray(*InPropertyEditor->GetPropertyNode())
```

<a id="sym-1082363"></a>

## SPropertyEditorArray::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.cpp, строка 54 · function

```
void SPropertyEditorArray::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth) const
```

AST · строки 54–58

```
56 Записывает в OutMinDesiredWidth значение 170.0f
57 Записывает в OutMaxDesiredWidth значение 170.0f
```

<a id="sym-1082364"></a>

## SPropertyEditorArray::GetArrayTextValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.cpp, строка 60 · function

```
FText SPropertyEditorArray::GetArrayTextValue() const
```

AST · строки 60–64

```
62 Вызывает check(PropertyEditor.IsValid())
63 Возвращает PropertyEditorHelpers::GetNumElementsText(LOCTEXT("ArrayText", "Array"), *PropertyEditor.Get())
```

<a id="sym-1082365"></a>

## SPropertyEditorArray::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.cpp, строка 66 · function

```
bool SPropertyEditorArray::CanEdit() const
```

AST · строки 66–69

```
68 Возвращает PropertyEditor.IsValid() ? !PropertyEditor->IsEditConst() : true
```

<a id="sym-1082366"></a>

## SPropertyEditorArray::OnDragDropTarget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.cpp, строка 71 · function

```
FReply SPropertyEditorArray::OnDragDropTarget(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 71–101

```
73 Объявляет — FObjectPropertyBase* ObjectProperty = nullptr;
75 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(PropertyEditor->GetProperty()))
77   Записывает в ObjectProperty значение CastField<FObjectPropertyBase>(ArrayProperty->Inner)
81 Объявляет — TSharedPtr<FDragDropOperation> DragOperation = InDragDropEvent.GetOperation();
82 Если (ObjectProperty && DragOperation && DragOperation->IsOfType<FAssetDragDropOp>())
84   Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(DragOperation);
85   Если (DragDropOp.IsValid())
87     Перебор — for (FAssetData AssetData : DragDropOp->GetAssets())
90       Если (AssetData.IsInstanceOf(ObjectProperty->PropertyClass))
92         Вызывает PropertyEditor->AddGivenItem(AssetData.GetObjectPathString())
96     Возвращает FReply::Unhandled()
100 Возвращает FReply::Unhandled()
```

<a id="sym-1082367"></a>

## SPropertyEditorArray::IsValidAssetDropOp

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.cpp, строка 103 · function

```
bool SPropertyEditorArray::IsValidAssetDropOp(TSharedPtr<FDragDropOperation> InOperation)
```

AST · строки 103–118

```
105 Объявляет — FObjectPropertyBase* ObjectProperty = nullptr;
107 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(PropertyEditor->GetProperty()))
109   Записывает в ObjectProperty значение CastField<FObjectPropertyBase>(ArrayProperty->Inner)
113 Если (ObjectProperty && InOperation->IsOfType<FAssetDragDropOp>())
115   Возвращает true
117 Возвращает false
```

<a id="sym-1082368"></a>

## SPropertyEditorArray::WillAddValidElements

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.cpp, строка 120 · function

```
bool SPropertyEditorArray::WillAddValidElements(TSharedPtr<FDragDropOperation> InOperation)
```

AST · строки 120–150

```
122 Объявляет — FObjectPropertyBase* ObjectProperty = nullptr;
124 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(PropertyEditor->GetProperty()))
126   Записывает в ObjectProperty значение CastField<FObjectPropertyBase>(ArrayProperty->Inner)
130 Если (ObjectProperty && InOperation->IsOfType<FAssetDragDropOp>())
132   Объявляет — bool bHasOnlyValidElements = true;
133   Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(InOperation);
134   Если (DragDropOp.IsValid())
136     Перебор — for (FAssetData AssetData : DragDropOp->GetAssets())
139       Если (!AssetData.IsInstanceOf(ObjectProperty->PropertyClass))
141         Записывает в bHasOnlyValidElements значение false
142         Выходит из ближайшего цикла или switch — break;
146   Возвращает bHasOnlyValidElements
149 Возвращает false
```

<a id="sym-1082369"></a>

## SPropertyEditorArray::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.h, строка 19 · function

```
SPropertyEditorArray::SLATE_BEGIN_ARGS(SPropertyEditorArray)
```

AST · строки 19–21

```
20 Инициализирует — : _Font(FAppStyle::GetFontStyle(PropertyEditorConstants::PropertyFontStyle))
21 Пустое тело функции.
```

<a id="sym-1082370"></a>

## SPropertyEditorArray::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.h, строка 22 · prototype

```
SPropertyEditorArray::SLATE_ATTRIBUTE(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1082371"></a>

## SPropertyEditorArray::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.h, строка 26 · prototype

```
void SPropertyEditorArray::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082363)

<a id="sym-1082372"></a>

## SPropertyEditorArray::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.h, строка 28 · prototype

```
bool SPropertyEditorArray::Supports(const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082362)

<a id="sym-1082373"></a>

## SPropertyEditorArray::GetArrayTextValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.h, строка 31 · prototype

```
FText SPropertyEditorArray::GetArrayTextValue() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082364)

<a id="sym-1082374"></a>

## SPropertyEditorArray::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.h, строка 34 · prototype

```
bool SPropertyEditorArray::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082365)

Комментарий исходника

```
@return True if the property can be edited
```

<a id="sym-1082375"></a>

## SPropertyEditorArray::OnDragDropTarget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.h, строка 36 · prototype

```
FReply SPropertyEditorArray::OnDragDropTarget(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082366)

<a id="sym-1082376"></a>

## SPropertyEditorArray::IsValidAssetDropOp

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.h, строка 37 · prototype

```
bool SPropertyEditorArray::IsValidAssetDropOp(TSharedPtr<FDragDropOperation> InOperation)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082367)

<a id="sym-1082377"></a>

## SPropertyEditorArray::WillAddValidElements

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArray.h, строка 38 · prototype

```
bool SPropertyEditorArray::WillAddValidElements(TSharedPtr<FDragDropOperation> InOperation)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082368)

<a id="sym-1082378"></a>

## FTitleMetadataFormatter::TryParse

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.cpp, строка 18 · function

```
TSharedPtr<FTitleMetadataFormatter> FTitleMetadataFormatter::TryParse(TSharedPtr<IPropertyHandle> RootProperty,const FString & TitlePropertyRaw)
```

AST · строки 18–67

```
20 Если (RootProperty.IsValid() && !TitlePropertyRaw.IsEmpty())
22   Объявляет — TSharedRef<FTitleMetadataFormatter> TitleFormatter = MakeShared<FTitleMetadataFormatter>();
26   Если (TitlePropertyRaw.Contains(TEXT("{")))
28     Записывает в TitleFormatter->Format значение FText::FromString(TitlePropertyRaw)
30     Объявляет — TArray<FString> OutParameterNames;
31     Вызывает FText::GetFormatPatternParameters(TitleFormatter->Format, OutParameterNames)
32     Перебор — for (const FString& ParameterName : OutParameterNames)
34       Объявляет — TSharedPtr<IPropertyHandle> Handle = RootProperty->GetChildHandle(FName(*ParameterName), true);
35       Если (Handle.IsValid())
37         Вызывает TitleFormatter->PropertyHandles.Add(Handle)
39       Иначе
42         Вызывает TitleFormatter->PropertyHandles.Empty()
43         Записывает в TitleFormatter->Format значение FText::FromString(TEXT("Invalid Title Property!"))
44         Выходит из ближайшего цикла или switch — break;
48   Иначе
50     Объявляет — TSharedPtr<IPropertyHandle> Handle = RootProperty->GetChildHandle(FName(*TitlePropertyRaw), true);
51     Если (Handle.IsValid())
53       Вызывает TitleFormatter->PropertyHandles.Add(Handle)
54       Записывает в TitleFormatter->Format значение FText::FromString(TEXT("{") + TitlePropertyRaw + TEXT("}"))
56     Иначе
59       Записывает в TitleFormatter->Format значение FText::FromString(TEXT("Invalid Title Property!"))
63   Возвращает TitleFormatter
66 Возвращает TSharedPtr<FTitleMetadataFormatter>()
```

<a id="sym-1082379"></a>

## FTitleMetadataFormatter::GetDisplayText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.cpp, строка 69 · function

```
FPropertyAccess::Result FTitleMetadataFormatter::GetDisplayText(FText & OutText) const
```

AST · строки 69–89

```
71 Объявляет — FFormatNamedArguments FormatArgs;
72 Перебор — for(TSharedPtr<IPropertyHandle> PropertyHandle : PropertyHandles)
74   Объявляет — FText ReplaceValue;
75   Объявляет — FPropertyAccess::Result Result = PropertyHandle->GetValueAsDisplayText(ReplaceValue);
76   Если (Result == FPropertyAccess::Success)
78     Вызывает FormatArgs.Add(PropertyHandle->GetProperty()->GetName(), ReplaceValue)
80   Иначе
82     Возвращает Result
86 Записывает в OutText значение FText::Format(Format, FormatArgs)
88 Возвращает FPropertyAccess::Success
```

<a id="sym-1082380"></a>

## SPropertyEditorArrayItem::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.cpp, строка 91 · function

```
void SPropertyEditorArrayItem::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 91–117

```
93 Объявляет — static const FName TitlePropertyFName = FName(TEXT("TitleProperty"));
95 Записывает в PropertyEditor значение InPropertyEditor
97 Операция — ChildSlot .Padding( 0.0f, 0.0f, 5.0f, 0.0f ) [ SNew( STextBlock ) .Text( this, &SPropertyEditorArrayItem::GetValueAsString ) .Font( InArgs._Font ) ]
105 Вызывает SetEnabled( TAttribute<bool>( this, &SPropertyEditorArrayItem::CanEdit ) )
108 Если (PropertyEditor->PropertyIsA( FStructProperty::StaticClass() ))
110   Объявляет — const FProperty* MainProperty = PropertyEditor->GetProperty();
111   Объявляет — const FProperty* ArrayProperty = MainProperty ? MainProperty->GetOwner<const FProperty>() : nullptr;
112   Если (ArrayProperty)
114     Записывает в TitlePropertyFormatter значение FTitleMetadataFormatter::TryParse(PropertyEditor->GetPropertyHandle(), ArrayProperty->GetMetaData(TitlePropertyFName))
```

<a id="sym-1082381"></a>

## SPropertyEditorArrayItem::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.cpp, строка 119 · function

```
void SPropertyEditorArrayItem::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 119–123

```
121 Записывает в OutMinDesiredWidth значение 130.0f
122 Записывает в OutMaxDesiredWidth значение 500.0f
```

<a id="sym-1082382"></a>

## SPropertyEditorArrayItem::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.cpp, строка 125 · function

```
bool SPropertyEditorArrayItem::Supports(const TSharedRef<class FPropertyEditor> & PropertyEditor)
```

AST · строки 125–143

```
127 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = PropertyEditor->GetPropertyNode();
128 Объявляет — const FProperty* Property = PropertyEditor->GetProperty();
130 Если (!CastField<const FClassProperty>(Property) && PropertyNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly))
132   Если (Property->GetOwner<FArrayProperty>())
134     Возвращает true
137   Если (Property->GetOwner<FMapProperty>())
139     Возвращает true
142 Возвращает false
```

<a id="sym-1082383"></a>

## SPropertyEditorArrayItem::GetValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.cpp, строка 145 · function

```
FText SPropertyEditorArrayItem::GetValueAsString() const
```

AST · строки 145–162

```
147 Если (TitlePropertyFormatter.IsValid())
149   Объявляет — FText TextOut;
150   Если (FPropertyAccess::Success == TitlePropertyFormatter->GetDisplayText(TextOut))
152     Возвращает TextOut
156 Если ( PropertyEditor->GetProperty() && PropertyEditor->PropertyIsA( FStructProperty::StaticClass() ) )
158   Возвращает FText::Format( NSLOCTEXT("PropertyEditor", "NumStructItems", "{0} members"), FText::AsNumber( PropertyEditor->GetPropertyNode()->GetNumChildNodes() ) )
161 Возвращает PropertyEditor->GetValueAsDisplayText()
```

<a id="sym-1082384"></a>

## SPropertyEditorArrayItem::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.cpp, строка 164 · function

```
bool SPropertyEditorArrayItem::CanEdit() const
```

AST · строки 164–167

```
166 Возвращает PropertyEditor.IsValid() ? !PropertyEditor->IsEditConst() : true
```

<a id="sym-1082385"></a>

## FTitleMetadataFormatter::GetDisplayText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.h, строка 25 · prototype

```
FPropertyAccess::Result FTitleMetadataFormatter::GetDisplayText(FText & OutText) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082379)

<a id="sym-1082386"></a>

## FTitleMetadataFormatter::TryParse

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.h, строка 27 · prototype

```
TSharedPtr<FTitleMetadataFormatter> FTitleMetadataFormatter::TryParse(TSharedPtr<IPropertyHandle> RootProperty,const FString & TitlePropertyRaw)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082378)

<a id="sym-1082387"></a>

## SPropertyEditorArrayItem::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.h, строка 33 · function

```
SPropertyEditorArrayItem::SLATE_BEGIN_ARGS(SPropertyEditorArrayItem)
```

AST · строки 33–35

```
34 Инициализирует — : _Font( FAppStyle::GetFontStyle( PropertyEditorConstants::PropertyFontStyle ) )
35 Пустое тело функции.
```

<a id="sym-1082388"></a>

## SPropertyEditorArrayItem::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.h, строка 36 · prototype

```
SPropertyEditorArrayItem::SLATE_ATTRIBUTE(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1082389"></a>

## SPropertyEditorArrayItem::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.h, строка 41 · prototype

```
void SPropertyEditorArrayItem::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082380)

<a id="sym-1082390"></a>

## SPropertyEditorArrayItem::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.h, строка 43 · prototype

```
void SPropertyEditorArrayItem::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082381)

<a id="sym-1082391"></a>

## SPropertyEditorArrayItem::GetValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.h, строка 46 · prototype

```
FText SPropertyEditorArrayItem::GetValueAsString() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082383)

<a id="sym-1082392"></a>

## SPropertyEditorArrayItem::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorArrayItem.h, строка 49 · prototype

```
bool SPropertyEditorArrayItem::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082384)

Комментарий исходника

```
@return True if the property can be edited
```

<a id="sym-1082393"></a>

## GetActualMetadataProperty

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 55 · function

```
const FProperty * GetActualMetadataProperty(const FProperty * Property)
```

AST · строки 55–68

```
57 Если (FProperty* OuterProperty = Property->GetOwner<FProperty>())
59   Если (OuterProperty->IsA<FArrayProperty>() || OuterProperty->IsA<FSetProperty>() || OuterProperty->IsA<FMapProperty>())
63     Возвращает OuterProperty
67 Возвращает Property
```

<a id="sym-1082394"></a>

## GetTagOrBoolMetadata

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 71 · function

```
bool GetTagOrBoolMetadata(const FProperty * Property,FName TagName,bool bDefault)
```

AST · строки 71–94

```
73 Объявляет — bool bResult = bDefault;
75 Если (Property->HasMetaData(TagName))
77   Записывает в bResult значение true
79   Объявляет — const FString ValueString = Property->GetMetaData(TagName);
80   Если (!ValueString.IsEmpty())
82     Если (ValueString == TEXT("true"))
84       Записывает в bResult значение true
86     Иначе
86       Если (ValueString == TEXT("false"))
88         Записывает в bResult значение false
93 Возвращает bResult
```

<a id="sym-1082395"></a>

## GetEditorPathOwnerFromPropertyHandle

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 96 · function

```
bool GetEditorPathOwnerFromPropertyHandle(const TSharedPtr<IPropertyHandle> & PropertyHandle,UObject * & OutEditorPathOwner)
```

AST · строки 96–122

```
99 Записывает в OutEditorPathOwner значение nullptr
101 Если (PropertyHandle.IsValid())
103   Объявляет — TArray<UObject*> OuterObjects;
104   Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
106   Если (OuterObjects.Num() > 0)
108     Объявляет — UObject* OutReferencer = OuterObjects[0];
109     Записывает в OutEditorPathOwner значение FEditorPathHelper::GetEditorPathOwner(OutReferencer)
110     Цикл — for (int32 i = 1; i < OuterObjects.Num(); ++i)
112       Если (OutEditorPathOwner != FEditorPathHelper::GetEditorPathOwner(OuterObjects[i]))
114         Записывает в OutEditorPathOwner значение nullptr
115         Возвращает false
121 Возвращает true
```

<a id="sym-1082396"></a>

## GetActorEditorPathTooltip

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 124 · function

```
FString GetActorEditorPathTooltip(const AActor * InActor)
```

AST · строки 124–159

```
126 Вызывает check(InActor)
128 Объявляет — TArray<FString> EditorPathOwners;
129 Объявляет — const UObject* Context = InActor;
131 Цикл с условием — while (UObject* EditorPathOwner = FEditorPathHelper::GetEditorPathOwner(Context))
133   Если (AActor* ActorEditorPathOwner = Cast<AActor>(EditorPathOwner))
135     Вызывает EditorPathOwners.Add(ActorEditorPathOwner->GetActorLabel())
137   Иначе
139     Вызывает EditorPathOwners.Add(EditorPathOwner->GetName())
141   Записывает в Context значение EditorPathOwner
145 Если (EditorPathOwners.IsEmpty())
147   Возвращает FString()
150 Объявляет — TStringBuilder<256> LabelBuilder;
151 Цикл — for (int32 i = EditorPathOwners.Num() - 1; i >= 0; --i)
153   Вызывает LabelBuilder.Append(EditorPathOwners[i])
154   Вызывает LabelBuilder.Append(TEXT(" \u2192 "))
157 Вызывает LabelBuilder.Append(InActor->GetActorLabel())
158 Возвращает LabelBuilder.ToString()
```

<a id="sym-1082397"></a>

## SPropertyEditorAsset::ShouldDisplayThumbnail

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 161 · function

```
bool SPropertyEditorAsset::ShouldDisplayThumbnail(const FArguments & InArgs,const UClass * InObjectClass) const
```

AST · строки 161–189

```
163 Если (!InArgs._DisplayThumbnail || !InArgs._ThumbnailPool.IsValid())
165   Возвращает false
168 Объявляет — bool bShowThumbnail = InObjectClass == nullptr || !InObjectClass->IsChildOf(AActor::StaticClass());
171 Объявляет — const FProperty* PropertyToCheck = nullptr;
172 Если (PropertyEditor.IsValid())
174   Записывает в PropertyToCheck значение PropertyEditor->GetProperty()
176 Иначе
176   Если (PropertyHandle.IsValid())
178     Записывает в PropertyToCheck значение PropertyHandle->GetProperty()
181 Если (PropertyToCheck != nullptr)
183   Записывает в PropertyToCheck значение GetActualMetadataProperty(PropertyToCheck)
185   Возвращает GetTagOrBoolMetadata(PropertyToCheck, TEXT("DisplayThumbnail"), bShowThumbnail)
188 Возвращает bShowThumbnail
```

<a id="sym-1082398"></a>

## SPropertyEditorAsset::GetThumbnailBorder

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 191 · function

```
const FSlateBrush * SPropertyEditorAsset::GetThumbnailBorder() const
```

AST · строки 191–197

```
193 Объявляет — static const FName HoveredBorderName("PropertyEditor.AssetThumbnailBorderHovered");
194 Объявляет — static const FName RegularBorderName("PropertyEditor.AssetThumbnailBorder");
196 Возвращает ThumbnailBorder->IsHovered() ? FAppStyle::Get().GetBrush(HoveredBorderName) : FAppStyle::Get().GetBrush(RegularBorderName)
```

<a id="sym-1082399"></a>

## SPropertyEditorAsset::InitializeClassFilters

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 199 · function

```
void SPropertyEditorAsset::InitializeClassFilters(const FProperty * Property)
```

AST · строки 199–229

```
201 Если (Property == nullptr)
203   Вызывает AllowedClassFilters.Add(ObjectClass)
204   Завершает вызов без значения
208 Объявляет — const FProperty* MetadataProperty = GetActualMetadataProperty(Property);
210 Записывает в bExactClass значение GetTagOrBoolMetadata(MetadataProperty, "ExactClass", false)
212 Объявляет — TArray<UObject*> ObjectList;
213 Если (PropertyEditor && PropertyEditor->GetPropertyHandle()->IsValidHandle())
215   Вызывает PropertyEditor->GetPropertyHandle()->GetOuterObjects(ObjectList)
217 Иначе
217   Если (PropertyHandle.IsValid())
219     Вызывает PropertyHandle->GetOuterObjects(ObjectList)
222 Вызывает PropertyEditorUtils::GetAllowedAndDisallowedClasses(ObjectList, *MetadataProperty, AllowedClassFilters, DisallowedClassFilters, bExactClass, ObjectClass)
224 Если (AllowedClassFilters.Num() == 0)
227   Вызывает AllowedClassFilters.Add(ObjectClass)
```

<a id="sym-1082400"></a>

## SPropertyEditorAsset::InitializeAssetDataTags

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 231 · function

```
void SPropertyEditorAsset::InitializeAssetDataTags(const FProperty * Property)
```

AST · строки 231–280

```
233 Если (Property == nullptr)
235   Завершает вызов без значения
238 Объявляет — const FProperty* MetadataProperty = GetActualMetadataProperty(Property);
239 Объявляет — const FString DisallowedAssetDataTagsFilterString = MetadataProperty->GetMetaData("DisallowedAssetDataTags");
240 Если (!DisallowedAssetDataTagsFilterString.IsEmpty())
242   Объявляет — TArray<FString> DisallowedAssetDataTagsAndValues;
243   Вызывает DisallowedAssetDataTagsFilterString.ParseIntoArray(DisallowedAssetDataTagsAndValues, TEXT(","), true)
245   Перебор — for (const FString& TagAndOptionalValueString : DisallowedAssetDataTagsAndValues)
247     Объявляет — TArray<FString> TagAndOptionalValue;
248     Вызывает TagAndOptionalValueString.ParseIntoArray(TagAndOptionalValue, TEXT("="), true)
249     Объявляет — size_t NumStrings = TagAndOptionalValue.Num();
250     Вызывает check((NumStrings == 1) || (NumStrings == 2))
252     Если (!DisallowedAssetDataTags.IsValid())
254       Записывает в DisallowedAssetDataTags значение MakeShared<FAssetDataTagMap>()
256     Вызывает DisallowedAssetDataTags->Add(FName(*TagAndOptionalValue[0]), (NumStrings > 1) ? TagAndOptionalValue[1] : FString())
260 Объявляет — const FString RequiredAssetDataTagsFilterString = MetadataProperty->GetMetaData("RequiredAssetDataTags");
261 Если (!RequiredAssetDataTagsFilterString.IsEmpty())
263   Объявляет — TArray<FString> RequiredAssetDataTagsAndValues;
264   Вызывает RequiredAssetDataTagsFilterString.ParseIntoArray(RequiredAssetDataTagsAndValues, TEXT(","), true)
266   Перебор — for (const FString& TagAndOptionalValueString : RequiredAssetDataTagsAndValues)
268     Объявляет — TArray<FString> TagAndOptionalValue;
269     Вызывает TagAndOptionalValueString.ParseIntoArray(TagAndOptionalValue, TEXT("="), true)
270     Объявляет — size_t NumStrings = TagAndOptionalValue.Num();
271     Вызывает check((NumStrings == 1) || (NumStrings == 2))
273     Если (!RequiredAssetDataTags.IsValid())
275       Записывает в RequiredAssetDataTags значение MakeShared<FAssetDataTagMap>()
277     Вызывает RequiredAssetDataTags->Add(FName(*TagAndOptionalValue[0]), (NumStrings > 1) ? TagAndOptionalValue[1] : FString())
```

<a id="sym-1082401"></a>

## SPropertyEditorAsset::IsAssetFiltered

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 282 · function

```
bool SPropertyEditorAsset::IsAssetFiltered(const FAssetData & InAssetData)
```

AST · строки 282–311

```
284 Если (DisallowedAssetDataTags.IsValid())
286   Перебор — for (const auto& DisallowedTagAndValue : *DisallowedAssetDataTags.Get())
288     Если (InAssetData.TagsAndValues.ContainsKeyValue(DisallowedTagAndValue.Key, DisallowedTagAndValue.Value))
290       Возвращает true
294 Если (RequiredAssetDataTags.IsValid())
296   Перебор — for (const auto& RequiredTagAndValue : *RequiredAssetDataTags.Get())
298     Если (!InAssetData.TagsAndValues.ContainsKeyValue(RequiredTagAndValue.Key, RequiredTagAndValue.Value))
301       Если (!FPackageName::IsShortPackageName(RequiredTagAndValue.Value) && InAssetData.TagsAndValues.ContainsKeyValue(RequiredTagAndValue.Key, FPackageName::ObjectPathToObjectName(RequiredTagAndValue.Value)))
304         Переходит к следующей итерации — continue;
306       Возвращает true
310 Возвращает false
```

<a id="sym-1082402"></a>

## SPropertyEditorAsset::GenerateCustomAssetPickerButtons

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 313 · function

```
void SPropertyEditorAsset::GenerateCustomAssetPickerButtons(const FAssetData & InAssetData,const TArray<FAssetButtonActionExtension> & InExtensions)
```

AST · строки 313–350

```
315 Если (!CustomAssetPickerButtonBox.IsValid())
317   Завершает вызов без значения
320 Вызывает CustomAssetPickerButtonBox->ClearChildren()
322 Перебор — for (FAssetButtonActionExtension Extension : InExtensions)
324   Операция — CustomAssetPickerButtonBox->AddSlot() .Padding(2.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .IsEnabled(true) .ToolTipText(Extension.PickTooltipAttribute) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([Extension]()-> FReply { return Extension.OnClicked.Execute(); }) .ContentPadding(0.0f) .IsFocusable(false) [ SNew(SImage) .Image(Extension.PickBrushAttribute) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-1082403"></a>

## SPropertyEditorAsset::GenerateCustomAssetPickerButtons::__anonfbba4a6a0102

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 339 · function

```
FReply SPropertyEditorAsset::GenerateCustomAssetPickerButtons::__anonfbba4a6a0102()
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — [Extension]
339 Возвращает Extension.OnClicked.Execute()
```

<a id="sym-1082404"></a>

## ConstCastClassArray

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 353 · function

```
TArray<UClass * > ConstCastClassArray(TArray<const UClass * > & Classes)
```

AST · строки 353–362

```
355 Объявляет — TArray<UClass*> Result;
356 Перебор — for (const UClass* Class : Classes)
358   Вызывает Result.Add(const_cast<UClass*>(Class))
361 Возвращает Result
```

<a id="sym-1082405"></a>

## SPropertyEditorAsset::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 364 · function

```
void SPropertyEditorAsset::Construct(const FArguments & InArgs,const TSharedPtr<FPropertyEditor> & InPropertyEditor)
```

AST · строки 364–933

```
366 Записывает в PropertyEditor значение InPropertyEditor
367 Записывает в PropertyHandle значение InArgs._PropertyHandle
368 Записывает в OwnerAssetDataArray значение InArgs._OwnerAssetDataArray
369 Записывает в OnIsEnabled значение InArgs._IsEnabled
370 Записывает в OnSetObject значение InArgs._OnSetObject
371 Записывает в OnShouldFilterActor значение InArgs._OnShouldFilterActor
372 Записывает в ObjectPath значение InArgs._ObjectPath
373 Записывает в bDisplayUseSelected значение InArgs._DisplayUseSelected
374 Записывает в bDisplayTransient значение InArgs._DisplayTransient
375 Записывает в NewAssetFactoriesOverride значение InArgs._NewAssetFactories
378 Вызывает SetEnabled(true)
380 Если (InArgs._InWidgetRow.IsSet() && InArgs._InWidgetRow.GetValue() != nullptr)
382   Если (!InArgs._InWidgetRow.GetValue()->CopyMenuAction.IsBound())
384     Записывает в InArgs._InWidgetRow.GetValue()->CopyMenuAction значение FUIAction( FExecuteAction::CreateSP(this, &SPropertyEditorAsset::OnCopy), FCanExecuteAction())
388   Если (!InArgs._InWidgetRow.GetValue()->PasteMenuAction.IsBound())
390     Записывает в InArgs._InWidgetRow.GetValue()->PasteMenuAction значение FUIAction( FExecuteAction::CreateSP(this, &SPropertyEditorAsset::OnPaste), FCanExecuteAction::CreateSP(this, &SPropertyEditorAsset::CanPaste))
396 Объявляет — FProperty* Property = nullptr;
397 Если (PropertyEditor.IsValid())
399   Записывает в Property значение PropertyEditor->GetPropertyNode()->GetProperty()
401 Иначе
401   Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
403     Записывает в Property значение PropertyHandle->GetProperty()
406 Записывает в ObjectClass значение InArgs._Class != nullptr ? InArgs._Class : GetObjectPropertyClass(Property)
407 Записывает в bAllowClear значение InArgs._AllowClear.IsSet() ? InArgs._AllowClear.GetValue() : (Property ? !(Property->PropertyFlags & CPF_NoClear) : true)
408 Записывает в bAllowCreate значение InArgs._AllowCreate.IsSet() ? InArgs._AllowCreate.GetValue() : (Property ? !Property->HasMetaData("NoCreate") : true)
409 Записывает в bIsSoftObjectPath значение CastField<FSoftObjectProperty>(Property) != nullptr
411 Вызывает InitializeAssetDataTags(Property)
412 Вызывает InitializeClassFilters(Property)
416 Если (AllowedClassFilters.Num() == 1 && DisallowedClassFilters.Num() == 0)
418   Записывает в ObjectClass значение const_cast<UClass*>(AllowedClassFilters[0])
420 Иначе
422   Записывает в ObjectClass значение UClass::FindCommonBase(ConstCastClassArray(AllowedClassFilters))
425 Записывает в bIsActor значение ObjectClass->IsChildOf(AActor::StaticClass())
427 Объявляет — auto AppendOnShouldFilterAssetCallback = [this](FOnShouldFilterAsset&& OnShouldFilterAssetCallback) { check(OnShouldFilterAssetCallback.IsBound()); if (OnShouldFilterAsset.IsBound()) { OnShouldFilterAsset.BindLambda([BaseOnShouldFilterAsset = OnShouldFilterAsset, OnShouldFilterAssetCallback = MoveTemp(OnShouldFilterAssetCallback)](const FAssetData& InAssetData) { return BaseOnShouldFilterAsset.Execute(InAssetData) || OnShouldFilterAssetCallback.Execute(InAssetData); }); } else { OnShouldFilterAsset = MoveTemp(OnShouldFilterAssetCallback); } };
443 Записывает в OnShouldFilterAsset значение InArgs._OnShouldFilterAsset
445 Объявляет — auto AppendOnShouldFilterActorCallback = [this](FOnShouldFilterActor&& OnShouldFilterActorCallback) { check(OnShouldFilterActorCallback.IsBound()); if (OnShouldFilterActor.IsBound()) { OnShouldFilterActor.BindLambda([BaseOnShouldFilterActor = OnShouldFilterActor, OnShouldFilterActorCallback = MoveTemp(OnShouldFilterActorCallback)](const AActor* InActor) { return BaseOnShouldFilterActor.Execute(InActor) || OnShouldFilterActorCallback.Execute(InActor); }); } else { OnShouldFilterActor = MoveTemp(OnShouldFilterActorCallback); } };
461 Если (DisallowedAssetDataTags.IsValid() || RequiredAssetDataTags.IsValid())
464   Вызывает AppendOnShouldFilterAssetCallback(FOnShouldFilterAsset::CreateRaw(this, &SPropertyEditorAsset::IsAssetFiltered))
467 Объявляет — static const FName GetAssetFilterMetaName = "GetAssetFilter";
468 Объявляет — static const FName GetActorFilterMetaName = "GetActorFilter";
470 Объявляет — const FName GetFilterMetaName = bIsActor ? GetActorFilterMetaName : GetAssetFilterMetaName;
471 Если (Property && Property->GetOwnerProperty()->HasMetaData(GetFilterMetaName))
474   Объявляет — const FString GetFilterFunctionName = Property->GetOwnerProperty()->GetMetaData(GetFilterMetaName);
475   Если (!GetFilterFunctionName.IsEmpty())
477     Объявляет — TArray<UObject*> ObjectList;
478     Если (PropertyEditor.IsValid())
480       Вызывает PropertyEditor->GetPropertyHandle()->GetOuterObjects(ObjectList)
482     Иначе
482       Если (PropertyHandle.IsValid())
484         Вызывает PropertyHandle->GetOuterObjects(ObjectList)
486     Перебор — for (UObject* Object : ObjectList)
488       Если (!Object)
490         Переходит к следующей итерации — continue;
492       Объявляет — const UFunction* GetFilterFunction = Object->FindFunction(*GetFilterFunctionName);
493       Если (ensureMsgf(GetFilterFunction, TEXT("Could not find UFunction %s on %s"), *GetFilterFunctionName, *GetNameSafe(Object)))
495         Если (UActorComponent* ActorComponent = Cast<UActorComponent>(Object) )
498           Объявляет — TSoftObjectPtr<UActorComponent> ComponentSoftPtr(ActorComponent);
499           Объявляет — FSoftComponentReference ComponentReference;
500           Записывает в ComponentReference.OtherActor значение ActorComponent->GetOwner()
501           Записывает в ComponentReference.PathToComponent значение ActorComponent->GetPathName(ActorComponent->GetOwner())
503           Если (bIsActor)
505             Вызывает AppendOnShouldFilterActorCallback(FOnShouldFilterActor::CreateLambda([ComponentSoftPtr, ComponentReference, FunctionName = GetFilterFunction->GetFName()](const AActor* InActor) mutable { if (!ComponentSoftPtr.IsValid()) { ComponentSoftPtr = ComponentReference.GetComponent(nullptr); } if (UActorComponent* Component = ComponentSoftPtr.Get()) { FOnShouldFilterActor UFunctionDelegate = FOnShouldFilterActor::CreateUFunction(Component, FunctionName); if (UFunctionDelegate.IsBound()) { return UFunctionDelegate.Execute(InActor); } } return false; }))
521             Переходит к следующей итерации — continue;
524           Вызывает AppendOnShouldFilterAssetCallback(FOnShouldFilterAsset::CreateLambda([ComponentSoftPtr, ComponentReference, FunctionName = GetFilterFunction->GetFName()](const FAssetData& AssetData) mutable { if (!ComponentSoftPtr.IsValid()) { ComponentSoftPtr = ComponentReference.GetComponent(nullptr); } if (UActorComponent* Component = ComponentSoftPtr.Get()) { FOnShouldFilterAsset UFunctionDelegate = FOnShouldFilterAsset::CreateUFunction(Component, FunctionName); if (UFunctionDelegate.IsBound()) { return UFunctionDelegate.Execute(AssetData); } } return false; }))
541         Иначе
541           Если (bIsActor)
543             Вызывает AppendOnShouldFilterActorCallback(FOnShouldFilterActor::CreateUFunction(Object, GetFilterFunction->GetFName()))
545           Иначе
547             Вызывает AppendOnShouldFilterAssetCallback(FOnShouldFilterAsset::CreateUFunction(Object, GetFilterFunction->GetFName()))
554 Объявляет — TSharedPtr<SHorizontalBox> ValueContentBox = nullptr;
555 Операция — ChildSlot [ SNew( SAssetDropTarget ) .bOnlyRecognizeOnDragEnter(InArgs._bOnlyRecognizeOnDragEnter) .OnAreAssetsAcceptableForDropWithReason( this, &SPropertyEditorAsset::OnAssetDraggedOver ) .OnAssetsDropped( this, &SPropertyEditorAsset::OnAssetDropped ) [ SAssignNew( ValueContentBox, SHorizontalBox ) ] ]
566 Объявляет — TAttribute<bool> IsEnabledAttribute(this, &SPropertyEditorAsset::CanEdit);
567 Объявляет — TAttribute<FText> TooltipAttribute(this, &SPropertyEditorAsset::OnGetToolTip);
569 Записывает в EditorPathOwner значение nullptr
570 Если (bIsActor && bIsSoftObjectPath && FEditorPathHelper::IsEnabled())
572   Если (!GetEditorPathOwnerFromPropertyHandle(GetMostSpecificPropertyHandle(), EditorPathOwner))
574     Вызывает IsEnabledAttribute.Set(false)
575     Вызывает TooltipAttribute.Set(LOCTEXT("InvalidActorEditorPathOwner", "Editing this value with different referencing context is not allowed"))
579 Если (Property)
581   Объявляет — TArray<UObject*> ObjectList;
582   Если (PropertyEditor.IsValid())
584     Вызывает PropertyEditor->GetPropertyHandle()->GetOuterObjects(ObjectList)
587   Объявляет — const FProperty* PropToConsider = GetActualMetadataProperty(Property);
588   Если (PropToConsider->HasAnyPropertyFlags(CPF_EditConst | CPF_DisableEditOnTemplate))
593     Если (ObjectList.Num() == 0)
595       Вызывает IsEnabledAttribute.Set(false)
596       Вызывает TooltipAttribute.Set(LOCTEXT("VariableHasDisableEditOnTemplate", "Editing this value in structure's defaults is not allowed"))
598     Иначе
601       Перебор — for (const UObject* Obj : ObjectList)
603         Если (Obj->IsTemplate() && !Obj->IsA<ALevelScriptActor>())
605           Вызывает IsEnabledAttribute.Set(false)
606           Вызывает TooltipAttribute.Set(LOCTEXT("VariableHasDisableEditOnTemplateTooltip", "Editing this value in a Class Default Object is not allowed"))
607           Выходит из ближайшего цикла или switch — break;
615   Если (bIsActor && IsEnabledAttribute.Get())
617     Перебор — for (const UObject* Obj : ObjectList)
619       Если (const UClass* Class = Obj->GetClass())
621         Если (Class->GetBoolMetaDataHierarchical(NAME_DisallowLevelActorReference))
623           Вызывает IsEnabledAttribute.Set(false)
624           Вызывает TooltipAttribute.Set(LOCTEXT("ObjectDisallowLevelActorReference", "Object doesn't allow level actor reference"))
625           Выходит из ближайшего цикла или switch — break;
632 Объявляет — bool bOldEnableAttribute = IsEnabledAttribute.Get();
633 Если (bOldEnableAttribute && !InArgs._EnableContentPicker)
635   Вызывает IsEnabledAttribute.Set(false)
638 Записывает в AssetComboButton значение SNew(SComboButton) .ToolTipText(TooltipAttribute) .OnGetMenuContent( this, &SPropertyEditorAsset::OnGetMenuContent ) .OnMenuOpenChanged( this, &SPropertyEditorAsset::OnMenuOpenChanged ) .IsEnabled(IsEnabledAttribute) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image( this, &SPropertyEditorAsset::GetStatusIcon ) ] +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ // Show the name of the asset or actor SNew(STextBlock) .Font( FAppStyle::GetFontStyle( PropertyEditorConstants::PropertyFontStyle ) ) .Text(this,&SPropertyEditorAsset::OnGetAssetName) .OverflowPolicy( GetDefault<UEditorStyleSettings>()->bEnableMiddleEllipsis ? TOptional(ETextOverflowPolicy::MiddleEllipsis) : NullOpt ) ] ]
671 Если (bOldEnableAttribute && !InArgs._EnableContentPicker)
673   Вызывает IsEnabledAttribute.Set(true)
676 Объявляет — TSharedPtr<SWidget> ButtonBoxWrapper;
677 Объявляет — TSharedRef<SHorizontalBox> ButtonBox = SNew( SHorizontalBox );
679 Объявляет — TSharedPtr<SHorizontalBox> CustomContentBox;
681 Если (ShouldDisplayThumbnail(InArgs, ObjectClass))
683   Объявляет — FObjectOrAssetData Value;
684   Вызывает GetValue( Value, FObjectOrAssetData::EAssetDataOptions::None )
686   Записывает в AssetThumbnail значение MakeShareable( new FAssetThumbnail( Value.AssetData, InArgs._ThumbnailSize.X, InArgs._ThumbnailSize.Y, InArgs._ThumbnailPool ) )
688   Объявляет — float ThumbnailPadding = 1.f;
689   Объявляет — FAssetThumbnailConfig AssetThumbnailConfig;
690   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
692     Записывает в ThumbnailPadding значение 0.f
693     Записывает в AssetThumbnailConfig.BorderPadding значение FMargin(1.f)
694     Записывает в AssetThumbnailConfig.AssetBorderImageOverride значение TAttribute<const FSlateBrush*>::CreateSP(this, &SPropertyEditorAsset::GetThumbnailBorder)
696   Иначе
700     Если (ObjectClass != nullptr && ObjectClass != UObject::StaticClass())
702       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
703       Объявляет — TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(ObjectClass).Pin();
705       Если (AssetTypeActions.IsValid())
707         Записывает в AssetThumbnailConfig.AssetTypeColorOverride значение AssetTypeActions->GetTypeColor()
712   Объявляет — TSharedRef<SWidget> ThumbnailWidget = AssetThumbnail->MakeThumbnailWidget(AssetThumbnailConfig);
713   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
715     Вызывает ThumbnailWidget->SetToolTip(TSharedPtr<IToolTip>())
718   Операция — ValueContentBox->AddSlot() .Padding(0.0f,3.0f,5.0f,0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBorder) .Visibility(EVisibility::SelfHitTestInvisible) .Padding(FMargin(0.0f, 0.0f, 4.0f, 4.0f)) .BorderImage(FAppStyle::Get().GetBrush("PropertyEditor.AssetTileItem.DropShadow")) [ SNew(SOverlay) +SOverlay::Slot() .Padding(ThumbnailPadding) [ SAssignNew(ThumbnailBorder, SBorder) .Padding(0) .BorderImage(FStyleDefaults::GetNoBrush()) .OnMouseDoubleClick(this, &SPropertyEditorAsset::OnAssetThumbnailDoubleClick) [ SNew(SBox) .ToolTipText(TooltipAttribute) .WidthOverride(static_cast<float>(InArgs._ThumbnailSize.X)) .HeightOverride(static_cast<float>(InArgs._ThumbnailSize.Y)) [ ThumbnailWidget ] ] ] + SOverlay::Slot() [ SNew(SImage) .Image(this, &SPropertyEditorAsset::GetThumbnailBorder) .Visibility(UE::Editor::ContentBrowser::IsNewStyleEnabled() ? EVisibility::Collapsed : EVisibility::SelfHitTestInvisible) ] ] ]
756   Операция — ValueContentBox->AddSlot() .Padding(0.0f) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .AutoHeight() [ AssetComboButton.ToSharedRef() ] + SVerticalBox::Slot() .VAlign(VAlign_Center) .AutoHeight() [ SAssignNew(CustomContentBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ButtonBoxWrapper, SBox) .Padding(FMargin(0.0f, 2.0f, 4.0f, 2.0f)) [ ButtonBox ] ] ] ]
784 Иначе
786   Операция — ValueContentBox->AddSlot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign( VAlign_Center ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() [ AssetComboButton.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ButtonBoxWrapper, SBox) .Padding(FMargin(4.0f,0.0f)) [ ButtonBox ] ] ] + SVerticalBox::Slot() .VAlign(VAlign_Center) .AutoHeight() [ SAssignNew(CustomContentBox, SHorizontalBox) ] ]
816 Если ( InArgs._CustomContentSlot.Widget != SNullWidget::NullWidget )
818   Операция — CustomContentBox->AddSlot() .VAlign( VAlign_Center ) .Padding( FMargin( 0.0f, 2.0f ) ) [ InArgs._CustomContentSlot.Widget ]
826 Если ( bDisplayUseSelected )
828   Операция — ButtonBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding( 2.0f, 0.0f ) [ PropertyCustomizationHelpers::MakeUseSelectedButton( FSimpleDelegate::CreateSP( this, &SPropertyEditorAsset::OnUse ), FText(), IsEnabledAttribute, bIsActor ) ]
837 Если ( InArgs._DisplayBrowse )
839   Объявляет — FSimpleDelegate OnBrowseDelegate = InArgs._OnBrowseOverride.IsBound() ? InArgs._OnBrowseOverride : FSimpleDelegate::CreateSP(this, &SPropertyEditorAsset::OnBrowse);
842   Объявляет — TAttribute<const FSlateBrush*> IconDelegate = InArgs._OnBrowseIconOverride.IsSet() ? InArgs._OnBrowseIconOverride : !InArgs._OnBrowseOverride.IsBound() ? TAttribute<const FSlateBrush*>::CreateSP(this, &SPropertyEditorAsset::GetOnBrowseIcon) : TAttribute<const FSlateBrush*>();
846   Объявляет — TAttribute<FText> OnBrowseToolTip = InArgs._OnBrowseToolTipOverride.IsSet() ? InArgs._OnBrowseToolTipOverride : TAttribute<FText>(this, &SPropertyEditorAsset::GetOnBrowseToolTip);
849   Объявляет — bool bIsPickerEnabled = IsEnabledAttribute.Get();
850   Объявляет — TAttribute<bool> IsBrowseEnabledAttribute = TAttribute<bool>::CreateSPLambda(this, [bIsPickerEnabled, this]() { if (bIsPickerEnabled) { return true; } FObjectOrAssetData Value; GetValue(Value, FObjectOrAssetData::EAssetDataOptions::None); return Value.IsValid(); });
864   Операция — ButtonBox->AddSlot() .Padding( 2.0f, 0.0f ) .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeBrowseButton( OnBrowseDelegate, OnBrowseToolTip, IsBrowseEnabledAttribute, bIsActor, IconDelegate ) ]
879 Если ( bIsActor )
881   Объявляет — TSharedRef<SWidget> ActorPicker = PropertyCustomizationHelpers::MakeInteractiveActorPicker( FOnGetAllowedClasses::CreateSP(this, &SPropertyEditorAsset::OnGetAllowedClasses), FOnShouldFilterActor::CreateSP(this, &SPropertyEditorAsset::IsFilteredActor), FOnActorSelected::CreateSP(this, &SPropertyEditorAsset::OnActorSelected));
882   Вызывает ActorPicker->SetEnabled( IsEnabledAttribute )
884   Операция — ButtonBox->AddSlot() .Padding( 2.0f, 0.0f ) .AutoWidth() .VAlign(VAlign_Center) [ ActorPicker ]
893 Объявляет — FObjectOrAssetData Value;
894 Вызывает GetValue(Value, FObjectOrAssetData::EAssetDataOptions::SkipAssetRegistryTagsGathering)
896 Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(Value.AssetData))
898   Объявляет — TArray<FAssetButtonActionExtension> AssetButtonActionExtension;
899   Вызывает AssetDefinition->GetAssetActionButtonExtensions(Value.AssetData, AssetButtonActionExtension)
901   Если (!AssetButtonActionExtension.IsEmpty())
903     Записывает в CustomAssetPickerButtonBox значение SNew(SHorizontalBox)
904     Операция — ButtonBox->AddSlot() [ CustomAssetPickerButtonBox.ToSharedRef() ]
909     Вызывает GenerateCustomAssetPickerButtons(Value.AssetData, AssetButtonActionExtension)
913 Если (InArgs._CustomButtonSlot.Widget != SNullWidget::NullWidget)
915   Операция — ButtonBox->AddSlot() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 2.0f)) [ InArgs._CustomButtonSlot.Widget ]
923 Записывает в NumButtons значение ButtonBox->NumSlots()
925 Если (ButtonBoxWrapper.IsValid())
927   Вызывает ButtonBoxWrapper->SetVisibility(NumButtons > 0 ? EVisibility::Visible : EVisibility::Collapsed)
932 Вызывает SetToolTipText(TAttribute<FText>::CreateLambda([]() { return FText::GetEmpty(); }))
```

<a id="sym-1082406"></a>

## SPropertyEditorAsset::Construct::__anonfbba4a6a0202

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 428 · function

```
SPropertyEditorAsset::Construct::__anonfbba4a6a0202(FOnShouldFilterAsset&& OnShouldFilterAssetCallback)
```

Лямбда AST · строки 428–441

```
427 Захват лямбды — [this]
429 Вызывает check(OnShouldFilterAssetCallback.IsBound())
430 Если (OnShouldFilterAsset.IsBound())
432   Вызывает OnShouldFilterAsset.BindLambda([BaseOnShouldFilterAsset = OnShouldFilterAsset, OnShouldFilterAssetCallback = MoveTemp(OnShouldFilterAssetCallback)](const FAssetData& InAssetData) { return BaseOnShouldFilterAsset.Execute(InAssetData) || OnShouldFilterAssetCallback.Execute(InAssetData); })
437 Иначе
439   Записывает в OnShouldFilterAsset значение MoveTemp(OnShouldFilterAssetCallback)
```

<a id="sym-1082407"></a>

## SPropertyEditorAsset::Construct::__anonfbba4a6a0202::__anonfbba4a6a0302

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 433 · function

```
SPropertyEditorAsset::Construct::__anonfbba4a6a0202::__anonfbba4a6a0302(const FAssetData& InAssetData)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [BaseOnShouldFilterAsset = OnShouldFilterAsset, OnShouldFilterAssetCallback = MoveTemp(OnShouldFilterAssetCallback)]
434 Возвращает BaseOnShouldFilterAsset.Execute(InAssetData) || OnShouldFilterAssetCallback.Execute(InAssetData)
```

<a id="sym-1082408"></a>

## SPropertyEditorAsset::Construct::__anonfbba4a6a0402

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 446 · function

```
SPropertyEditorAsset::Construct::__anonfbba4a6a0402(FOnShouldFilterActor&& OnShouldFilterActorCallback)
```

Лямбда AST · строки 446–459

```
445 Захват лямбды — [this]
447 Вызывает check(OnShouldFilterActorCallback.IsBound())
448 Если (OnShouldFilterActor.IsBound())
450   Вызывает OnShouldFilterActor.BindLambda([BaseOnShouldFilterActor = OnShouldFilterActor, OnShouldFilterActorCallback = MoveTemp(OnShouldFilterActorCallback)](const AActor* InActor) { return BaseOnShouldFilterActor.Execute(InActor) || OnShouldFilterActorCallback.Execute(InActor); })
455 Иначе
457   Записывает в OnShouldFilterActor значение MoveTemp(OnShouldFilterActorCallback)
```

<a id="sym-1082409"></a>

## SPropertyEditorAsset::Construct::__anonfbba4a6a0402::__anonfbba4a6a0502

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 451 · function

```
SPropertyEditorAsset::Construct::__anonfbba4a6a0402::__anonfbba4a6a0502(const AActor* InActor)
```

Лямбда AST · строки 451–453

```
450 Захват лямбды — [BaseOnShouldFilterActor = OnShouldFilterActor, OnShouldFilterActorCallback = MoveTemp(OnShouldFilterActorCallback)]
452 Возвращает BaseOnShouldFilterActor.Execute(InActor) || OnShouldFilterActorCallback.Execute(InActor)
```

<a id="sym-1082410"></a>

## SPropertyEditorAsset::Construct::__anonfbba4a6a0602

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 505 · function

```
SPropertyEditorAsset::Construct::__anonfbba4a6a0602(const AActor* InActor)
```

Лямбда AST · строки 505–519

```
505 Захват лямбды — [ComponentSoftPtr, ComponentReference, FunctionName = GetFilterFunction->GetFName()]
506 Если (!ComponentSoftPtr.IsValid())
508   Записывает в ComponentSoftPtr значение ComponentReference.GetComponent(nullptr)
510 Если (UActorComponent* Component = ComponentSoftPtr.Get())
512   Объявляет — FOnShouldFilterActor UFunctionDelegate = FOnShouldFilterActor::CreateUFunction(Component, FunctionName);
513   Если (UFunctionDelegate.IsBound())
515     Возвращает UFunctionDelegate.Execute(InActor)
518 Возвращает false
```

<a id="sym-1082411"></a>

## SPropertyEditorAsset::Construct::__anonfbba4a6a0702

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 524 · function

```
SPropertyEditorAsset::Construct::__anonfbba4a6a0702(const FAssetData& AssetData)
```

Лямбда AST · строки 524–538

```
524 Захват лямбды — [ComponentSoftPtr, ComponentReference, FunctionName = GetFilterFunction->GetFName()]
525 Если (!ComponentSoftPtr.IsValid())
527   Записывает в ComponentSoftPtr значение ComponentReference.GetComponent(nullptr)
529 Если (UActorComponent* Component = ComponentSoftPtr.Get())
531   Объявляет — FOnShouldFilterAsset UFunctionDelegate = FOnShouldFilterAsset::CreateUFunction(Component, FunctionName);
532   Если (UFunctionDelegate.IsBound())
534     Возвращает UFunctionDelegate.Execute(AssetData)
537 Возвращает false
```

<a id="sym-1082412"></a>

## SPropertyEditorAsset::Construct::__anonfbba4a6a0802

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 852 · function

```
SPropertyEditorAsset::Construct::__anonfbba4a6a0802()
```

Лямбда AST · строки 852–862

```
851 Захват лямбды — [bIsPickerEnabled, this]
853 Если (bIsPickerEnabled)
855   Возвращает true
858 Объявляет — FObjectOrAssetData Value;
859 Вызывает GetValue(Value, FObjectOrAssetData::EAssetDataOptions::None)
861 Возвращает Value.IsValid()
```

<a id="sym-1082413"></a>

## SPropertyEditorAsset::Construct::__anonfbba4a6a0902

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 932 · function

```
SPropertyEditorAsset::Construct::__anonfbba4a6a0902()
```

Лямбда AST · строки 932–932

```
932 Захват лямбды — []
932 Возвращает FText::GetEmpty()
```

<a id="sym-1082414"></a>

## SPropertyEditorAsset::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 935 · function

```
void SPropertyEditorAsset::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 935–948

```
937 Записывает в OutMinDesiredWidth значение 250.f
938 Записывает в OutMaxDesiredWidth значение 350.f
940 Если (!AssetThumbnail.IsValid())
942   Объявляет — static const float ButtonWidth = 20.0f /* button width */ + 4.0f /* padding */;
944   Объявляет — const float AdditionalButtonSize = NumButtons * ButtonWidth + 8.0f /* button box padding */;
945   Обновляет OutMinDesiredWidth операцией += с AdditionalButtonSize
946   Обновляет OutMaxDesiredWidth операцией += с AdditionalButtonSize
```

<a id="sym-1082415"></a>

## SPropertyEditorAsset::GetStatusIcon

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 950 · function

```
const FSlateBrush * SPropertyEditorAsset::GetStatusIcon() const
```

AST · строки 950–966

```
952 Объявляет — static FSlateNoResource EmptyBrush = FSlateNoResource();
954 Объявляет — EActorReferenceState State = GetActorReferenceState();
956 Если (State == EActorReferenceState::Unknown)
958   Возвращает FAppStyle::GetBrush("Icons.Warning")
960 Иначе
960   Если (State == EActorReferenceState::Error)
962     Возвращает FAppStyle::GetBrush("Icons.Error")
965 Возвращает &EmptyBrush
```

<a id="sym-1082416"></a>

## SPropertyEditorAsset::GetActorReferenceState

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 968 · function

```
SPropertyEditorAsset::EActorReferenceState SPropertyEditorAsset::GetActorReferenceState() const
```

AST · строки 968–1015

```
970 Если (bIsActor)
972   Объявляет — FObjectOrAssetData Value;
973   Вызывает GetValue(Value, FObjectOrAssetData::EAssetDataOptions::SkipAssetRegistryTagsGathering )
975   Если (Value.Object != nullptr)
978     Если (!Value.Object->IsA(AActor::StaticClass()))
980       Возвращает EActorReferenceState::Error
983     Возвращает EActorReferenceState::Loaded
985   Иначе
985     Если (Value.ObjectPath.IsNull())
987       Возвращает EActorReferenceState::Null
989     Иначе
992       Объявляет — FSoftObjectPath MapObjectPath = Value.ObjectPath.GetWithoutSubPath();
994       Если (UObject* MapObject = MapObjectPath.ResolveObject())
996         Объявляет — UWorld* World = Cast<UWorld>(MapObject);
999         Если (World && World->IsPartitionedWorld())
1001           Объявляет — UObject* Object = nullptr;
1002           Если (World->ResolveSubobject(*Value.ObjectPath.GetSubPathString(), Object, /*bLoadIfExists*/false))
1004             Возвращает EActorReferenceState::Exists
1008         Возвращает EActorReferenceState::Error
1011       Возвращает EActorReferenceState::Unknown
1014 Возвращает EActorReferenceState::NotAnActor
```

<a id="sym-1082417"></a>

## SPropertyEditorAsset::Tick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1017 · function

```
void SPropertyEditorAsset::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1017–1031

```
1019 Если ( AssetThumbnail.IsValid() && !UE::IsSavingPackage() && !IsGarbageCollecting() )
1022   Объявляет — FObjectOrAssetData Value;
1023   Вызывает GetValue( Value, FObjectOrAssetData::EAssetDataOptions::SkipAssetRegistryTagsGathering )
1026   Если ( !(AssetThumbnail->GetAssetData() == Value.AssetData) )
1028     Вызывает AssetThumbnail->SetAsset( Value.AssetData )
```

<a id="sym-1082418"></a>

## SPropertyEditorAsset::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1033 · function

```
bool SPropertyEditorAsset::Supports(const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

AST · строки 1033–1047

```
1035 Объявляет — const TSharedRef<FPropertyNode> PropertyNode = InPropertyEditor->GetPropertyNode();
1036 Если (PropertyNode->HasNodeFlags(EPropertyNodeFlags::EditInlineNew))
1038   Возвращает false
1041 Если (PropertyNode->HasNodeFlags(EPropertyNodeFlags::SupportsDynamicInstancing) && PropertyNode->HasNodeFlags(EPropertyNodeFlags::DynamicInstance))
1043   Возвращает false
1046 Возвращает Supports(PropertyNode->GetProperty())
```

<a id="sym-1082419"></a>

## SPropertyEditorAsset::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1049 · function

```
bool SPropertyEditorAsset::Supports(const FProperty * NodeProperty)
```

AST · строки 1049–1062

```
1051 Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(NodeProperty);
1052 Объявляет — const FInterfaceProperty* InterfaceProperty = CastField<const FInterfaceProperty>(NodeProperty);
1054 Если ((ObjectProperty != nullptr || InterfaceProperty != nullptr) && !NodeProperty->IsA(FClassProperty::StaticClass()) && !NodeProperty->IsA(FSoftClassProperty::StaticClass()))
1058   Возвращает true
1061 Возвращает false
```

<a id="sym-1082420"></a>

## SPropertyEditorAsset::ParseAssetText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1064 · function

```
bool SPropertyEditorAsset::ParseAssetText(const FString & InText,FAssetData & OutAssetData)
```

AST · строки 1064–1126

```
1066 Записывает в OutAssetData значение {}
1068 Объявляет — FString PossibleObjectPath = FPackageName::ExportTextPathToObjectPath(InText);
1070 Если (PossibleObjectPath.IsEmpty())
1072   Возвращает false
1075 Если (PossibleObjectPath == TEXT("None"))
1077   Возвращает true
1081 Если (PossibleObjectPath[0] == TEXT('/'))
1083   Объявляет — constexpr bool bIncludeOnlyOnDiskAssets = false;
1084   Объявляет — constexpr bool bSkipARFilteredAssets = true;
1086   Объявляет — const bool bTextIsExportTextPath = PossibleObjectPath != InText;
1089   Объявляет — int32 ObjectNameDelimiterIndex;
1090   Если (!bTextIsExportTextPath && !PossibleObjectPath.FindChar(TEXT('.'), ObjectNameDelimiterIndex))
1094     Записывает в PossibleObjectPath значение PossibleObjectPath + TEXT('.') + FPackageName::GetShortName(PossibleObjectPath)
1097   Если (PossibleObjectPath.Len() < NAME_SIZE)
1099     Записывает в OutAssetData значение IAssetRegistry::GetChecked().GetAssetByObjectPath(FSoftObjectPath(PossibleObjectPath), bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets)
1100     Если (OutAssetData.IsValid())
1102       Возвращает true
1107   Если (!bTextIsExportTextPath)
1109     Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
1110     Если (AssetToolsModule.Get().ShowingContentVersePath())
1112       Объявляет — UE::Core::FVersePath VersePath;
1113       Если (UE::Core::FVersePath::TryMake(VersePath, InText))
1115         Записывает в OutAssetData значение AssetToolsModule.Get().FindAssetByVersePath(VersePath, bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets)
1116         Если (OutAssetData.IsValid())
1118           Возвращает true
1125 Возвращает false
```

<a id="sym-1082421"></a>

## SPropertyEditorAsset::OnGetMenuContent

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1128 · function

```
TSharedRef<SWidget> SPropertyEditorAsset::OnGetMenuContent()
```

AST · строки 1128–1191

```
1130 Объявляет — FObjectOrAssetData Value;
1131 Вызывает GetValue(Value, FObjectOrAssetData::EAssetDataOptions::None)
1133 Если (bIsActor)
1135   Объявляет — bool bShowTransient = false;
1136   Если (bDisplayTransient)
1138     Объявляет — FProperty* Property = nullptr;
1139     Если (PropertyEditor.IsValid())
1141       Записывает в Property значение PropertyEditor->GetPropertyNode()->GetProperty()
1143     Иначе
1143       Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
1145         Записывает в Property значение PropertyHandle->GetProperty()
1148     Если (Property)
1151       Записывает в bShowTransient значение Property->HasAnyPropertyFlags(EPropertyFlags::CPF_Interp)
1154   Возвращает PropertyCustomizationHelpers::MakeActorPickerWithMenu(Cast<AActor>(Value.Object), bAllowClear, bIsSoftObjectPath && FEditorPathHelper::IsEnabled(), FOnShouldFilterActor::CreateSP( this, &SPropertyEditorAsset::IsFilteredActor ), FOnActorSelected::CreateSP( this, &SPropertyEditorAsset::OnActorSelected), FSimpleDelegate::CreateSP( this, &SPropertyEditorAsset::CloseComboButton ), FSimpleDelegate::CreateSP( this, &SPropertyEditorAsset::OnUse), bDisplayUseSelected, bShowTransient)
1164 Иначе
1166   Объявляет — TArray<UFactory*> NewAssetFactories;
1167   Если (bAllowCreate)
1169     Если (NewAssetFactoriesOverride.IsSet())
1171       Записывает в NewAssetFactories значение NewAssetFactoriesOverride.GetValue()
1174     Иначе
1174       Если (AllowedClassFilters.Num() > 1 || !AllowedClassFilters.Contains(UObject::StaticClass()))
1176         Записывает в NewAssetFactories значение PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(AllowedClassFilters, DisallowedClassFilters)
1180   Возвращает PropertyCustomizationHelpers::MakeAssetPickerWithMenu(Value.AssetData, bAllowClear, AllowedClassFilters, DisallowedClassFilters, NewAssetFactories, OnShouldFilterAsset, FOnAssetSelected::CreateSP(this, &SPropertyEditorAsset::OnAssetSelected), FSimpleDelegate::CreateSP(this, &SPropertyEditorAsset::CloseComboButton), GetMostSpecificPropertyHandle(), OwnerAssetDataArray)
```

<a id="sym-1082422"></a>

## SPropertyEditorAsset::OnMenuOpenChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1193 · function

```
void SPropertyEditorAsset::OnMenuOpenChanged(bool bOpen)
```

AST · строки 1193–1199

```
1195 Если (bOpen == false)
1197   Вызывает AssetComboButton->SetMenuContent(SNullWidget::NullWidget)
```

<a id="sym-1082423"></a>

## SPropertyEditorAsset::IsFilteredActor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1201 · function

```
bool SPropertyEditorAsset::IsFilteredActor(const AActor * const Actor) const
```

AST · строки 1201–1216

```
1203 Объявляет — bool IsAllowed = Actor != nullptr && Actor->IsA(ObjectClass) && !Actor->IsChildActor() && IsClassAllowed(Actor->GetClass());
1205 Если (IsAllowed)
1208   Записывает в IsAllowed значение !EditorPathOwner || FEditorPathHelper::IsInEditorPath(EditorPathOwner, Actor)
1211 Если (IsAllowed && OnShouldFilterActor.IsBound())
1213   Записывает в IsAllowed значение OnShouldFilterActor.Execute(Actor)
1215 Возвращает IsAllowed
```

<a id="sym-1082424"></a>

## SPropertyEditorAsset::OpenComboButton

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1218 · function

```
void SPropertyEditorAsset::OpenComboButton()
```

AST · строки 1218–1224

```
1220 Если (AssetComboButton.IsValid())
1222   Вызывает AssetComboButton->SetIsOpen(true)
```

<a id="sym-1082425"></a>

## SPropertyEditorAsset::CloseComboButton

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1226 · function

```
void SPropertyEditorAsset::CloseComboButton()
```

Передаёт управление AssetComboButton->SetIsOpen с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1226–1229

```
1228 Вызывает AssetComboButton->SetIsOpen(false)
```

<a id="sym-1082426"></a>

## SPropertyEditorAsset::OnGetAssetName

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1231 · function

```
FText SPropertyEditorAsset::OnGetAssetName() const
```

AST · строки 1231–1282

```
1233 Объявляет — FObjectOrAssetData Value;
1234 Объявляет — FPropertyAccess::Result Result = GetValue( Value, FObjectOrAssetData::EAssetDataOptions::SkipAssetRegistryTagsGathering );
1236 Объявляет — FText Name = LOCTEXT("None", "None");
1237 Если ( Result == FPropertyAccess::Success )
1239   Если (Value.Object != nullptr)
1241     Если ( bIsActor )
1243       Объявляет — AActor* Actor = Cast<AActor>(Value.Object);
1245       Если (Actor)
1247         Записывает в Name значение FText::AsCultureInvariant(Actor->GetActorLabel())
1249       Иначе
1251         Записывает в Name значение FText::AsCultureInvariant(Value.Object->GetName())
1254     Иначе
1254       Если (UField* AsField = Cast<UField>(Value.Object))
1256         Записывает в Name значение AsField->GetDisplayNameText()
1258       Иначе
1258         Если (UDataAsset* DataAsset = Cast<UDataAsset>(Value.Object))
1260           Записывает в Name значение DataAsset->GetDisplayNameText()
1262         Иначе
1264           Записывает в Name значение FText::AsCultureInvariant(Value.Object->GetName())
1267   Иначе
1267     Если ( Value.AssetData.IsValid() )
1269       Записывает в Name значение FText::AsCultureInvariant(Value.AssetData.AssetName.ToString())
1271     Иначе
1271       Если (Value.ObjectPath.IsValid())
1273         Записывает в Name значение FText::AsCultureInvariant(Value.ObjectPath.ToString())
1276 Иначе
1276   Если ( Result == FPropertyAccess::MultipleValues )
1278     Записывает в Name значение PropertyEditorConstants::DefaultUndeterminedText
1281 Возвращает Name
```

<a id="sym-1082427"></a>

## SPropertyEditorAsset::OnGetAssetClassName

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1284 · function

```
FText SPropertyEditorAsset::OnGetAssetClassName() const
```

AST · строки 1284–1292

```
1286 Объявляет — const UClass* Class = GetDisplayedClass();
1287 Если (Class)
1289   Возвращает FText::AsCultureInvariant(Class->GetName())
1291 Возвращает FText::GetEmpty()
```

<a id="sym-1082428"></a>

## SPropertyEditorAsset::OnGetToolTip

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1294 · function

```
FText SPropertyEditorAsset::OnGetToolTip() const
```

AST · строки 1294–1420

```
1296 Объявляет — FObjectOrAssetData Value;
1297 Объявляет — FPropertyAccess::Result Result = GetValue( Value, FObjectOrAssetData::EAssetDataOptions::SkipAssetRegistryTagsGathering );
1299 Объявляет — FText ToolTipText = FText::GetEmpty();
1301 Если ( Result == FPropertyAccess::Success )
1303   Если ( bIsActor )
1306     Объявляет — EActorReferenceState State = GetActorReferenceState();
1307     Объявляет — FFormatNamedArguments Args;
1308     Вызывает Args.Add(TEXT("Actor"), FText::AsCultureInvariant(Value.ObjectPath.ToString()))
1309     Если (State == EActorReferenceState::Null)
1311       Записывает в ToolTipText значение LOCTEXT("EmptyActorReference", "None")
1313     Иначе
1313       Если (State == EActorReferenceState::Error)
1315         Записывает в ToolTipText значение FText::Format(LOCTEXT("BrokenActorReference", "Broken reference to Actor ID '{Actor}', it was deleted or renamed"), Args)
1317       Иначе
1317         Если (State == EActorReferenceState::Exists)
1319           Записывает в ToolTipText значение FText::Format(LOCTEXT("ExistsActorReference", "Unloaded reference to Actor ID '{Actor}', use Browse to pin actor"), Args)
1321         Иначе
1321           Если (State == EActorReferenceState::Unknown)
1323             Записывает в ToolTipText значение FText::Format(LOCTEXT("UnknownActorReference", "Unloaded reference to Actor ID '{Actor}', use Browse to load level"), Args)
1325           Иначе
1327             Записывает в ToolTipText значение FText::Format(LOCTEXT("GoodActorReference", "Reference to Actor ID '{Actor}'"), Args)
1329             Если (const AActor* Actor = Cast<AActor>(Value.Object))
1331               Объявляет — FString Path = GetActorEditorPathTooltip(Actor);
1332               Если (!Path.IsEmpty())
1334                 Объявляет — FText OwnerPath = FText::Format( LOCTEXT("ReferenceOwnerPath", "Actor path: {0}"), FText::AsCultureInvariant(MoveTemp(Path)) );
1339                 Записывает в ToolTipText значение FText::Format( INVTEXT("{0}\n\n{1}"), MoveTemp(OwnerPath), MoveTemp(ToolTipText) )
1348   Иначе
1348     Если ( Value.Object != nullptr )
1350       Объявляет — UE::Core::FVersePath VersePath;
1352       Если (FAssetToolsModule::GetModule().Get().ShowingContentVersePath())
1354         Записывает в VersePath значение Value.Object->GetVersePath()
1357       Если (VersePath.IsValid())
1359         Записывает в ToolTipText значение MoveTemp(VersePath).AsText()
1361       Иначе
1364         Записывает в ToolTipText значение FText::AsCultureInvariant(Value.Object->GetOutermost()->GetName())
1367     Иначе
1367       Если ( Value.AssetData.IsValid() )
1369         Объявляет — UE::Core::FVersePath VersePath;
1371         Если (FAssetToolsModule::GetModule().Get().ShowingContentVersePath())
1373           Записывает в VersePath значение Value.AssetData.GetVersePath()
1376         Если (VersePath.IsValid())
1378           Записывает в ToolTipText значение MoveTemp(VersePath).AsText()
1380         Иначе
1382           Записывает в ToolTipText значение FText::AsCultureInvariant(Value.AssetData.PackageName.ToString())
1386 Иначе
1386   Если ( Result == FPropertyAccess::MultipleValues )
1388     Записывает в ToolTipText значение PropertyEditorConstants::DefaultUndeterminedText
1391 Если ( ToolTipText.IsEmpty() )
1393   Объявляет — UE::Core::FVersePath VersePath;
1395   Если (FAssetToolsModule::GetModule().Get().ShowingContentVersePath())
1397     Объявляет — FSoftObjectPath SoftObjectPath(ObjectPath.Get());
1398     Если (SoftObjectPath.IsValid())
1400       Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1401       Объявляет — FAssetData AssetData;
1402       Если (AssetRegistryModule.Get().TryGetAssetByObjectPath(SoftObjectPath, AssetData) == UE::AssetRegistry::EExists::Exists)
1404         Записывает в VersePath значение AssetData.GetVersePath()
1409   Если (VersePath.IsValid())
1411     Записывает в ToolTipText значение MoveTemp(VersePath).AsText()
1413   Иначе
1415     Записывает в ToolTipText значение FText::AsCultureInvariant(ObjectPath.Get())
1419 Возвращает ToolTipText
```

<a id="sym-1082429"></a>

## SPropertyEditorAsset::SetValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1422 · function

```
void SPropertyEditorAsset::SetValue(const FAssetData & AssetData)
```

AST · строки 1422–1452

```
1424 Вызывает AssetComboButton->SetIsOpen(false)
1426 Если (CanSetBasedOnCustomClasses(AssetData))
1428   Объявляет — FText AssetReferenceFilterFailureReason;
1429   Если (CanSetBasedOnAssetReferenceFilter(AssetData, &AssetReferenceFilterFailureReason))
1431     Если (PropertyEditor.IsValid())
1433       Вызывает PropertyEditor->GetPropertyHandle()->SetValue(AssetData)
1435       Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(AssetData))
1437         Объявляет — TArray<FAssetButtonActionExtension> AssetButtonActionExtension;
1438         Вызывает AssetDefinition->GetAssetActionButtonExtensions(AssetData, AssetButtonActionExtension)
1439         Вызывает GenerateCustomAssetPickerButtons(AssetData, AssetButtonActionExtension)
1443     Вызывает OnSetObject.ExecuteIfBound(AssetData)
1445   Иначе
1445     Если (!AssetReferenceFilterFailureReason.IsEmpty())
1447       Объявляет — FNotificationInfo Info(AssetReferenceFilterFailureReason);
1448       Записывает в Info.ExpireDuration значение 4.f
1449       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1082430"></a>

## SPropertyEditorAsset::GetValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1454 · function

```
FPropertyAccess::Result SPropertyEditorAsset::GetValue(FObjectOrAssetData & OutValue,FObjectOrAssetData::EAssetDataOptions AssetDataOptions) const
```

AST · строки 1454–1603

```
1458 Если ( UE::IsSavingPackage() || IsGarbageCollecting() )
1460   Возвращает FPropertyAccess::Fail
1463 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
1465 Если ( PropertyEditor.IsValid() && PropertyEditor->GetPropertyHandle()->IsValidHandle() )
1467   Объявляет — UObject* Object = nullptr;
1468   Записывает в Result значение PropertyEditor->GetPropertyHandle()->GetValue(Object)
1470   Если (Object == nullptr)
1473     Объявляет — FString CurrentObjectPath;
1474     Вызывает PropertyEditor->GetPropertyHandle()->GetValueAsFormattedString( CurrentObjectPath )
1476     Если (CurrentObjectPath.Len() > 0 && CurrentObjectPath != TEXT("None"))
1478       Объявляет — FSoftObjectPath SoftObjectPath = FSoftObjectPath(CurrentObjectPath);
1480       Если (SoftObjectPath.IsAsset())
1482         Если (!CachedAssetData.IsValid() || CachedAssetData.GetObjectPathString() != CurrentObjectPath)
1484           Объявляет — static FName AssetRegistryName("AssetRegistry");
1486           Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(AssetRegistryName);
1487           Записывает в CachedAssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(CurrentObjectPath))
1490         Записывает в Result значение FPropertyAccess::Success
1491         Записывает в OutValue значение FObjectOrAssetData(CachedAssetData)
1493       Иначе
1496         Если (CachedAssetData.IsValid())
1498           Записывает в CachedAssetData значение FAssetData()
1501         Записывает в Result значение FPropertyAccess::Success
1502         Записывает в OutValue значение FObjectOrAssetData(SoftObjectPath)
1505       Возвращает Result
1509   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1510     Если (Object && !Object->IsValidLowLevel())
1512       Объявляет — const FProperty* Property = PropertyEditor->GetProperty();
1513       Вызывает UE_LOGF(LogPropertyNode, Fatal, "Property \"%ls\" (%ls) contains invalid data.", *Property->GetName(), *Property->GetCPPType())
1517   Записывает в OutValue значение FObjectOrAssetData( Object, EditorPathOwner, AssetDataOptions )
1519 Иначе
1521   Объявляет — FSoftObjectPath SoftObjectPath;
1522   Объявляет — UObject* Object = nullptr;
1523   Если (PropertyHandle.IsValid())
1525     Записывает в Result значение PropertyHandle->GetValue(Object)
1527   Иначе
1529     Записывает в SoftObjectPath значение FSoftObjectPath(ObjectPath.Get())
1530     Записывает в Object значение SoftObjectPath.ResolveObject()
1532     Если (Object != nullptr)
1534       Записывает в Result значение FPropertyAccess::Success
1538   Если (Object != nullptr)
1540     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1541       Если (!Object->IsValidLowLevel())
1543         Объявляет — const FProperty* Property = PropertyEditor->GetProperty();
1544         Вызывает UE_LOGF(LogPropertyNode, Fatal, "Property \"%ls\" (%ls) contains invalid data.", *Property->GetName(), *Property->GetCPPType())
1547     Объявляет — UObject* const InEditorPathOwner = nullptr;
1548     Записывает в OutValue значение FObjectOrAssetData( Object, InEditorPathOwner, AssetDataOptions)
1550   Иначе
1552     Если (SoftObjectPath.IsNull())
1554       Записывает в SoftObjectPath значение FSoftObjectPath(ObjectPath.Get())
1557     Если (SoftObjectPath.IsAsset())
1559       Объявляет — const FSoftObjectPath CurrentObjectPath = SoftObjectPath;
1560       Если (CurrentObjectPath.IsValid() && (!CachedAssetData.IsValid() || CachedAssetData.GetSoftObjectPath() != CurrentObjectPath))
1562         Объявляет — static FName AssetRegistryName("AssetRegistry");
1564         Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(AssetRegistryName);
1565         Записывает в CachedAssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(CurrentObjectPath)
1568       Записывает в OutValue значение FObjectOrAssetData(CachedAssetData)
1569       Записывает в Result значение FPropertyAccess::Success
1571     Иначе
1574       Если (CachedAssetData.IsValid())
1576         Записывает в CachedAssetData значение FAssetData()
1579       Записывает в OutValue значение FObjectOrAssetData(SoftObjectPath)
1582     Если (PropertyHandle.IsValid())
1585       Объявляет — TArray<FString> ObjectValues;
1586       Вызывает PropertyHandle->GetPerObjectValues(ObjectValues)
1588       Если (ObjectValues.Num() > 1)
1590         Цикл — for (int32 ObjectIndex = 1; ObjectIndex < ObjectValues.Num() && Result == FPropertyAccess::Success; ++ObjectIndex)
1592           Если (ObjectValues[ObjectIndex] != ObjectValues[0])
1594             Записывает в Result значение FPropertyAccess::MultipleValues
1602 Возвращает Result
```

<a id="sym-1082431"></a>

## SPropertyEditorAsset::GetDisplayedClass

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1605 · function

```
const UClass * SPropertyEditorAsset::GetDisplayedClass() const
```

AST · строки 1605–1617

```
1607 Объявляет — FObjectOrAssetData Value;
1608 Вызывает GetValue( Value, FObjectOrAssetData::EAssetDataOptions::SkipAssetRegistryTagsGathering )
1609 Если (Value.Object != nullptr)
1611   Возвращает Value.Object->GetClass()
1613 Иначе
1615   Возвращает ObjectClass
```

<a id="sym-1082432"></a>

## SPropertyEditorAsset::OnAssetSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1619 · function

```
void SPropertyEditorAsset::OnAssetSelected(const struct FAssetData & AssetData)
```

Передаёт управление SetValue с аргументами AssetData. Сам вызов записан как отдельная инструкция.

AST · строки 1619–1622

```
1621 Вызывает SetValue(AssetData)
```

<a id="sym-1082433"></a>

## SPropertyEditorAsset::FObjectOrAssetData::FObjectOrAssetData

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1624 · function

```
SPropertyEditorAsset::FObjectOrAssetData::FObjectOrAssetData(UObject * InObject,UObject * InEditorPathOwner,EAssetDataOptions AssetDataOptions)
```

Границы Ctags · строки 1624–1641

```
1627 Если (AActor* Actor = Cast<AActor>(InObject))
1629   Записывает в ObjectPath значение FEditorPathHelper::GetEditorPathFromEditorPathOwner(Actor, InEditorPathOwner)
1631 Иначе
1631   Если (InObject != nullptr)
1633     Объявляет — FAssetData::ECreationFlags CreationFlags = (AssetDataOptions == EAssetDataOptions::SkipAssetRegistryTagsGathering) ? FAssetData::ECreationFlags::SkipAssetRegistryTagsGathering : FAssetData::ECreationFlags::None;
1638     Записывает в AssetData значение FAssetData(InObject, CreationFlags)
1639     Записывает в ObjectPath значение InObject
```

<a id="sym-1082434"></a>

## SPropertyEditorAsset::OnActorSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1643 · function

```
void SPropertyEditorAsset::OnActorSelected(AActor * InActor)
```

AST · строки 1643–1657

```
1645 Если (InActor && FEditorPathHelper::IsEnabled() && bIsSoftObjectPath)
1648   Объявляет — FSoftObjectPath EditorPath = FEditorPathHelper::GetEditorPathFromEditorPathOwner(InActor, EditorPathOwner);
1649   Если (FSoftObjectPath(InActor) != EditorPath)
1651     Объявляет — FAssetData EditorAssetData(EditorPath.GetLongPackageName(), EditorPath.ToString(), FTopLevelAssetPath(InActor->GetClass()->GetPathName()));
1652     Вызывает SetValue(EditorAssetData)
1653     Завершает вызов без значения
1656 Вызывает SetValue(InActor)
```

<a id="sym-1082435"></a>

## SPropertyEditorAsset::OnGetAllowedClasses

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1659 · function

```
void SPropertyEditorAsset::OnGetAllowedClasses(TArray<const UClass * > & AllowedClasses)
```

Передаёт управление AllowedClasses.Append с аргументами AllowedClassFilters. Сам вызов записан как отдельная инструкция.

AST · строки 1659–1662

```
1661 Вызывает AllowedClasses.Append(AllowedClassFilters)
```

<a id="sym-1082436"></a>

## SPropertyEditorAsset::OnOpenAssetEditor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1664 · function

```
void SPropertyEditorAsset::OnOpenAssetEditor()
```

AST · строки 1664–1698

```
1666 Объявляет — FObjectOrAssetData Value;
1667 Вызывает GetValue( Value, FObjectOrAssetData::EAssetDataOptions::SkipAssetRegistryTagsGathering )
1669 Объявляет — UObject* ObjectToEdit = Value.AssetData.GetAsset();
1670 Если ( ObjectToEdit )
1672   Если (UWorld* World = Cast<UWorld>(ObjectToEdit))
1674     Объявляет — constexpr bool bPromptUserToSave = true;
1675     Объявляет — constexpr bool bSaveMapPackages = true;
1676     Объявляет — constexpr bool bSaveContentPackages = true;
1677     Если (!FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages))
1679       Завершает вызов без значения
1683   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1685   Если (AssetEditorSubsystem)
1687     Объявляет — FText ErrorMsg;
1688     Если (AssetEditorSubsystem->CanOpenEditorForAsset(ObjectToEdit, EAssetTypeActivationOpenedMethod::Edit, &ErrorMsg))
1690       Вызывает AssetEditorSubsystem->OpenEditorForAsset(ObjectToEdit)
1692     Иначе
1692       Если (AssetEditorSubsystem->CanOpenEditorForAsset(ObjectToEdit, EAssetTypeActivationOpenedMethod::View, &ErrorMsg))
1694         Вызывает AssetEditorSubsystem->OpenEditorForAsset(ObjectToEdit, EToolkitMode::Standalone /* default */, TSharedPtr<IToolkitHost>() /* default */, true /* default */, EAssetTypeActivationOpenedMethod::View)
```

<a id="sym-1082437"></a>

## SPropertyEditorAsset::OnBrowse

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1700 · function

```
void SPropertyEditorAsset::OnBrowse()
```

AST · строки 1700–1752

```
1702 Объявляет — FObjectOrAssetData Value;
1703 Вызывает GetValue( Value, FObjectOrAssetData::EAssetDataOptions::None )
1705 Если (bIsActor)
1707   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandleToUse = GetMostSpecificPropertyHandle();
1708   Если (PropertyHandleToUse)
1711     Если (!Value.Object)
1713       Объявляет — FSoftObjectPath MapObjectPath = Value.ObjectPath.GetWithoutSubPath();
1715       Если (UObject* MapObject = MapObjectPath.ResolveObject())
1717         Если (UWorld* World = Cast<UWorld>(MapObject); World && World->IsPartitionedWorld())
1719           Если (const FWorldPartitionActorDescInstance* ActorDescInstance = World->GetWorldPartition()->GetActorDescInstanceByPath(Value.ObjectPath))
1721             Вызывает World->GetWorldPartition()->PinActors({ ActorDescInstance->GetGuid() })
1722             Вызывает GetValue(Value, FObjectOrAssetData::EAssetDataOptions::None)
1728     Если (Value.Object)
1731       Если (TSharedPtr<FPropertyNode> PropertyNodeToSync = StaticCastSharedPtr<FPropertyHandleBase>(PropertyHandleToUse)->GetPropertyNode())
1733         Вызывает FPropertyEditor::SyncToObjectsInNode(PropertyNodeToSync)
1738 Иначе
1740   Объявляет — const FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
1741   Если (KeyState.IsAltDown( ))
1743     Вызывает GEditor->EditObject( Value.AssetData.GetAsset( ) )
1745   Иначе
1747     Объявляет — TArray<FAssetData> AssetDataList;
1748     Вызывает AssetDataList.Add( Value.AssetData )
1749     Вызывает GEditor->SyncBrowserToObjects( AssetDataList )
```

<a id="sym-1082438"></a>

## SPropertyEditorAsset::GetOnBrowseToolTip

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1754 · function

```
FText SPropertyEditorAsset::GetOnBrowseToolTip() const
```

AST · строки 1754–1783

```
1756 Объявляет — FObjectOrAssetData Value;
1757 Вызывает GetValue( Value, FObjectOrAssetData::EAssetDataOptions::SkipAssetRegistryTagsGathering )
1759 Объявляет — FFormatNamedArguments Args;
1760 Вызывает Args.Add(TEXT("AltOpen"), LOCTEXT( "HoldAltToOpenText", "(hold Alt to Open instead)"))
1762 Если (Value.Object)
1764   Вызывает Args.Add(TEXT("Asset"), FText::AsCultureInvariant(Value.Object->GetName()))
1765   Если (bIsActor)
1767     Возвращает FText::Format(LOCTEXT( "SelectSpecificActorInViewport", "Select '{Asset}' in the viewport"), Args)
1769   Иначе
1771     Возвращает FText::Format(LOCTEXT( "BrowseToSpecificAssetInContentBrowser", "Browse to '{Asset}' in Content Browser {AltOpen}"), Args)
1775 Если (bIsActor)
1777   Возвращает FText::Format(LOCTEXT("SelectActorInViewport", "Select Actor in the viewport"), Args)
1779 Иначе
1781   Возвращает FText::Format(LOCTEXT("BrowseToAssetInContentBrowser", "Browse to Asset in Content Browser {AltOpen}"), Args)
```

<a id="sym-1082439"></a>

## SPropertyEditorAsset::GetOnBrowseIcon

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1785 · function

```
const FSlateBrush * SPropertyEditorAsset::GetOnBrowseIcon() const
```

AST · строки 1785–1794

```
1788 Если (!bIsActor && IsHovered() && FSlateApplication::Get().GetModifierKeys().IsAltDown())
1790   Возвращает FAppStyle::Get().GetBrush("Icons.Edit")
1793 Возвращает bIsActor ? FAppStyle::Get().GetBrush("Icons.SelectInViewport") : FAppStyle::Get().GetBrush("Icons.BrowseContent")
```

<a id="sym-1082440"></a>

## SPropertyEditorAsset::OnUse

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1796 · function

```
void SPropertyEditorAsset::OnUse()
```

AST · строки 1796–1844

```
1799 Если (PropertyEditor.IsValid() && !OnShouldFilterAsset.IsBound() && !OnShouldFilterActor.IsBound() && AllowedClassFilters.Num() == 0 && DisallowedClassFilters.Num() == 0 && (GEditor ? !GEditor->MakeAssetReferenceFilter(FAssetReferenceFilterContext()).IsValid() : true))
1806   Вызывает PropertyEditor->GetPropertyHandle()->SetObjectValueFromSelection()
1808 Иначе
1811   Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
1814   Объявляет — const UObject* Selection = nullptr;
1815   Если ( ObjectClass && ObjectClass->IsChildOf( AActor::StaticClass() ) )
1817     Записывает в Selection значение GEditor->GetSelectedActors()->GetTop( ObjectClass )
1820     Если (!IsFilteredActor(static_cast<const AActor*>(Selection)))
1822       Записывает в Selection значение nullptr
1825   Иначе
1825     Если ( ObjectClass )
1828       Записывает в Selection значение GEditor->GetSelectedObjects()->GetTop( ObjectClass )
1832   Если (Selection != nullptr && OnShouldFilterAsset.IsBound() && OnShouldFilterAsset.Execute(FAssetData(Selection)))
1836     Записывает в Selection значение nullptr
1839   Если ( Selection )
1841     Вызывает SetValue( Selection )
```

<a id="sym-1082441"></a>

## SPropertyEditorAsset::OnClear

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1846 · function

```
void SPropertyEditorAsset::OnClear()
```

Передаёт управление SetValue с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 1846–1849

```
1848 Вызывает SetValue(nullptr)
```

<a id="sym-1082442"></a>

## SPropertyEditorAsset::GetAssetClassColor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1851 · function

```
FSlateColor SPropertyEditorAsset::GetAssetClassColor()
```

AST · строки 1851–1861

```
1853 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
1854 Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(GetDisplayedClass());
1855 Если (AssetTypeActions.IsValid())
1857   Возвращает FSlateColor(AssetTypeActions.Pin()->GetTypeColor())
1860 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1082443"></a>

## SPropertyEditorAsset::OnAssetDraggedOver

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1863 · function

```
bool SPropertyEditorAsset::OnAssetDraggedOver(TArrayView<FAssetData> InAssets,FText & OutReason) const
```

AST · строки 1863–1881

```
1865 Объявляет — UObject* AssetObject = InAssets[0].GetAsset();
1866 Если (CanEdit() && (AssetObject != nullptr) && (AssetObject->IsA(ObjectClass) || AssetObject->GetClass()->ImplementsInterface(ObjectClass)))
1868   Объявляет — FAssetData AssetData(InAssets[0]);
1870   Если (!OnShouldFilterAsset.IsBound() || !OnShouldFilterAsset.Execute(AssetData))
1873     Если (CanSetBasedOnCustomClasses(AssetData))
1875       Возвращает CanSetBasedOnAssetReferenceFilter(AssetData, &OutReason)
1880 Возвращает false
```

<a id="sym-1082444"></a>

## SPropertyEditorAsset::OnAssetDropped

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1883 · function

```
void SPropertyEditorAsset::OnAssetDropped(const FDragDropEvent &,TArrayView<FAssetData> InAssets)
```

AST · строки 1883–1889

```
1885 Если ( CanEdit() )
1887   Вызывает SetValue(InAssets[0].GetAsset())
```

<a id="sym-1082445"></a>

## SPropertyEditorAsset::OnCopy

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1892 · function

```
void SPropertyEditorAsset::OnCopy()
```

AST · строки 1892–1910

```
1894 Объявляет — FObjectOrAssetData Value;
1895 Вызывает GetValue( Value, FObjectOrAssetData::EAssetDataOptions::SkipAssetRegistryTagsGathering )
1897 Если ( Value.AssetData.IsValid() )
1899   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value.AssetData.GetExportTextName())
1901 Иначе
1901   Если (Value.ObjectPath.IsValid())
1903     Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value.ObjectPath.ToString())
1905   Иначе
1908     Вызывает FPlatformApplicationMisc::ClipboardCopy(*FName().ToString())
```

<a id="sym-1082446"></a>

## SPropertyEditorAsset::OnPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1912 · function

```
void SPropertyEditorAsset::OnPaste()
```

AST · строки 1912–1918

```
1914 Объявляет — FString DestPath;
1915 Вызывает FPlatformApplicationMisc::ClipboardPaste(DestPath)
1917 Вызывает OnPasteFromText(TEXT(""), DestPath, {})
```

<a id="sym-1082447"></a>

## SPropertyEditorAsset::OnPasteFromText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1920 · function

```
void SPropertyEditorAsset::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId)
```

AST · строки 1920–1930

```
1925 Объявляет — FAssetData AssetData;
1926 Если (CanPasteFromText(InTag, InText, AssetData))
1928   Вызывает PasteFromText(InTag, AssetData)
```

<a id="sym-1082448"></a>

## SPropertyEditorAsset::PasteFromText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1932 · function

```
void SPropertyEditorAsset::PasteFromText(const FString & InTag,const FAssetData & InAssetData)
```

AST · строки 1932–1953

```
1936 Если (!InAssetData.IsValid())
1938   Вызывает SetValue(nullptr)
1940 Иначе
1942   Объявляет — UObject* Object = InAssetData.GetAsset();
1943   Если (Object && Object->IsA(ObjectClass))
1946     Если (!OnShouldFilterAsset.IsBound() || !OnShouldFilterAsset.Execute(InAssetData))
1949       Вызывает SetValue(InAssetData)
```

<a id="sym-1082449"></a>

## SPropertyEditorAsset::CanPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1955 · function

```
bool SPropertyEditorAsset::CanPaste()
```

AST · строки 1955–1962

```
1957 Объявляет — FString ClipboardText;
1958 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
1960 Объявляет — FAssetData AssetData;
1961 Возвращает CanPasteFromText(TEXT(""), ClipboardText, AssetData)
```

<a id="sym-1082450"></a>

## SPropertyEditorAsset::CanPasteFromText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1964 · function

```
bool SPropertyEditorAsset::CanPasteFromText(const FString & InTag,const FString & InText,FAssetData & OutAssetData) const
```

AST · строки 1964–1980

```
1969 Если (!UE::PropertyEditor::TagMatchesProperty(InTag, PropertyHandle))
1971   Возвращает false
1974 Если (!CanEdit())
1976   Возвращает false
1979 Возвращает ParseAssetText(InText, OutAssetData)
```

<a id="sym-1082451"></a>

## SPropertyEditorAsset::OnAssetThumbnailDoubleClick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1982 · function

```
FReply SPropertyEditorAsset::OnAssetThumbnailDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1982–1986

```
1984 Вызывает OnOpenAssetEditor()
1985 Возвращает FReply::Handled()
```

<a id="sym-1082452"></a>

## SPropertyEditorAsset::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1988 · function

```
bool SPropertyEditorAsset::CanEdit() const
```

AST · строки 1988–1995

```
1990 Если (PropertyEditor.IsValid() && PropertyEditor->IsEditConst())
1992   Возвращает false
1994 Возвращает OnIsEnabled.Get(true)
```

<a id="sym-1082453"></a>

## SPropertyEditorAsset::CanSetBasedOnCustomClasses

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 1997 · function

```
bool SPropertyEditorAsset::CanSetBasedOnCustomClasses(const FAssetData & InAssetData) const
```

AST · строки 1997–2005

```
1999 Если (InAssetData.IsValid())
2001   Возвращает IsClassAllowed(InAssetData.GetClass())
2004 Возвращает true
```

<a id="sym-1082454"></a>

## SPropertyEditorAsset::IsClassAllowed

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 2007 · function

```
bool SPropertyEditorAsset::IsClassAllowed(const UClass * InClass) const
```

AST · строки 2007–2046

```
2009 Если (!InClass)
2012   Возвращает AllowedClassFilters.Num() == 0
2015 Объявляет — bool bClassAllowed = true;
2016 Если (AllowedClassFilters.Num() > 0)
2018   Записывает в bClassAllowed значение false
2019   Перебор — for (const UClass* AllowedClass : AllowedClassFilters)
2021     Объявляет — const bool bAllowedClassIsInterface = AllowedClass->HasAnyClassFlags(CLASS_Interface);
2022     Записывает в bClassAllowed значение bExactClass ? InClass == AllowedClass : InClass->IsChildOf(AllowedClass) || (bAllowedClassIsInterface && InClass->ImplementsInterface(AllowedClass))
2025     Если (bClassAllowed)
2027       Выходит из ближайшего цикла или switch — break;
2032 Если (DisallowedClassFilters.Num() > 0 && bClassAllowed)
2034   Перебор — for (const UClass* DisallowedClass : DisallowedClassFilters)
2036     Объявляет — const bool bDisallowedClassIsInterface = DisallowedClass->HasAnyClassFlags(CLASS_Interface);
2037     Если (InClass->IsChildOf(DisallowedClass) || (bDisallowedClassIsInterface && InClass->ImplementsInterface(DisallowedClass)))
2039       Записывает в bClassAllowed значение false
2040       Выходит из ближайшего цикла или switch — break;
2045 Возвращает bClassAllowed
```

<a id="sym-1082455"></a>

## SPropertyEditorAsset::CanSetBasedOnAssetReferenceFilter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 2048 · function

```
bool SPropertyEditorAsset::CanSetBasedOnAssetReferenceFilter(const FAssetData & InAssetData,FText * OutOptionalFailureReason) const
```

AST · строки 2048–2064

```
2050 Если (GEditor && InAssetData.IsValid())
2052   Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
2053   Вызывает AssetReferenceFilterContext.AddReferencingAssets(OwnerAssetDataArray)
2054   Вызывает AssetReferenceFilterContext.AddReferencingAssetsFromPropertyHandle(GetMostSpecificPropertyHandle())
2056   Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext);
2057   Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(InAssetData, OutOptionalFailureReason))
2059     Возвращает false
2063 Возвращает true
```

<a id="sym-1082456"></a>

## SPropertyEditorAsset::GetMostSpecificPropertyHandle

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 2066 · function

```
TSharedPtr<IPropertyHandle> SPropertyEditorAsset::GetMostSpecificPropertyHandle() const
```

AST · строки 2066–2078

```
2068 Если (PropertyHandle.IsValid())
2070   Возвращает PropertyHandle
2072 Иначе
2072   Если (PropertyEditor.IsValid())
2074     Возвращает PropertyEditor->GetPropertyHandle()
2077 Возвращает TSharedPtr<IPropertyHandle>()
```

<a id="sym-1082457"></a>

## SPropertyEditorAsset::GetObjectPropertyClass

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.cpp, строка 2080 · function

```
UClass * SPropertyEditorAsset::GetObjectPropertyClass(const FProperty * Property)
```

AST · строки 2080–2108

```
2082 Объявляет — UClass* Class = nullptr;
2084 Если (CastField<const FObjectPropertyBase>(Property) != nullptr)
2086   Записывает в Class значение CastField<const FObjectPropertyBase>(Property)->PropertyClass
2087   Если (Class == nullptr)
2089     Вызывает UE_LOGF(LogPropertyNode, Warning, "Object Property (%ls) has a null class, falling back to UObject", *Property->GetFullName())
2090     Записывает в Class значение UObject::StaticClass()
2093 Иначе
2093   Если (CastField<const FInterfaceProperty>(Property) != nullptr)
2095     Записывает в Class значение CastField<const FInterfaceProperty>(Property)->InterfaceClass
2096     Если (Class == nullptr)
2098       Вызывает UE_LOGF(LogPropertyNode, Warning, "Interface Property (%ls) has a null class, falling back to UObject", *Property->GetFullName())
2099       Записывает в Class значение UObject::StaticClass()
2102   Иначе
2104     Вызывает ensureMsgf(Class != nullptr, TEXT("Property (%s) is not an object or interface class"), Property ? *Property->GetFullName() : TEXT("null"))
2105     Записывает в Class значение UObject::StaticClass()
2107 Возвращает Class
```

<a id="sym-1082458"></a>

## SPropertyEditorAsset::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 55 · function

```
SPropertyEditorAsset::SLATE_BEGIN_ARGS(SPropertyEditorAsset)
```

AST · строки 55–68

```
56 Инициализирует — : _DisplayThumbnail(true) , _DisplayUseSelected(true) , _DisplayTransient(true) , _DisplayBrowse(true) , _EnableContentPicker(true) , _DisplayCompactSize(true) , _ThumbnailPool(nullptr) , _ThumbnailSize(FIntPoint(48, 48)) , _ObjectPath() , _Class(nullptr) , _CustomContentSlot() , _CustomButtonSlot()
68 Пустое тело функции.
```

<a id="sym-1082459"></a>

## SPropertyEditorAsset::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 69 · prototype

```
SPropertyEditorAsset::SLATE_ARGUMENT(TOptional<bool>,AllowClear)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1082460"></a>

## SPropertyEditorAsset::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 99 · prototype

```
bool SPropertyEditorAsset::Supports(const FProperty * NodeProperty)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082419)

<a id="sym-1082461"></a>

## SPropertyEditorAsset::ParseAssetText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 106 · prototype

```
bool SPropertyEditorAsset::ParseAssetText(const FString & InText,FAssetData & OutAssetData)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082420)

Комментарий исходника

```
Parses the input text and finds the corrisponding asset in the asset registry.
Supports various types of paths, such as export text, object and package paths.
@returns True if OutAssetData contains a valid asset, or the input text was None.
```

<a id="sym-1082462"></a>

## SPropertyEditorAsset::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 115 · prototype

```
void SPropertyEditorAsset::Construct(const FArguments & InArgs,const TSharedPtr<FPropertyEditor> & InPropertyEditor=NULL)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082405)

Комментарий исходника

```
Construct the widget.
@param	InArgs				Arguments for widget construction
@param	InPropertyEditor	The property editor that this widget will operate on. If this is NULL, we expect
                             the Class member of InArgs to be a valid UClass, so we know what objects this 
                             widget can accept.
```

<a id="sym-1082463"></a>

## SPropertyEditorAsset::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 117 · prototype

```
void SPropertyEditorAsset::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082414)

<a id="sym-1082464"></a>

## SPropertyEditorAsset::OpenComboButton

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 119 · prototype

```
void SPropertyEditorAsset::OpenComboButton()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082424)

<a id="sym-1082465"></a>

## SPropertyEditorAsset::Tick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 122 · prototype

```
void SPropertyEditorAsset::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082417)

Комментарий исходника

```
Override the tick method so we can check for thumbnail differences & update if necessary
```

<a id="sym-1082466"></a>

## SPropertyEditorAsset::FObjectOrAssetData::FObjectOrAssetData

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 139 · prototype

```
SPropertyEditorAsset::FObjectOrAssetData::FObjectOrAssetData()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1082467"></a>

## SPropertyEditorAsset::FObjectOrAssetData::FObjectOrAssetData

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 141 · prototype

```
SPropertyEditorAsset::FObjectOrAssetData::FObjectOrAssetData(UObject * InObject,UObject * EditorPathOwner,EAssetDataOptions AssetDataOptions)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082433)

<a id="sym-1082468"></a>

## SPropertyEditorAsset::FObjectOrAssetData::FObjectOrAssetData

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 143 · function

```
SPropertyEditorAsset::FObjectOrAssetData::FObjectOrAssetData(const FSoftObjectPath & InObjectPath)
```

AST · строки 143–147

```
144 Инициализирует — : Object(nullptr) , ObjectPath(InObjectPath) , EditorPathOwner(nullptr)
147 Пустое тело функции.
```

<a id="sym-1082469"></a>

## SPropertyEditorAsset::FObjectOrAssetData::FObjectOrAssetData

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 149 · function

```
SPropertyEditorAsset::FObjectOrAssetData::FObjectOrAssetData(const FAssetData & InAssetData)
```

AST · строки 149–154

```
150 Инициализирует — : Object(nullptr) , ObjectPath( InAssetData.ToSoftObjectPath() ) , AssetData( InAssetData ) , EditorPathOwner(nullptr)
154 Пустое тело функции.
```

<a id="sym-1082470"></a>

## SPropertyEditorAsset::FObjectOrAssetData::IsValid

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 156 · function

```
bool SPropertyEditorAsset::FObjectOrAssetData::IsValid() const
```

AST · строки 156–159

```
158 Возвращает Object != nullptr || ObjectPath.IsValid() || AssetData.IsValid()
```

<a id="sym-1082471"></a>

## SPropertyEditorAsset::ShouldDisplayThumbnail

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 167 · prototype

```
bool SPropertyEditorAsset::ShouldDisplayThumbnail(const FArguments & InArgs,const UClass * ObjectClass) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082397)

Комментарий исходника

```
Helper function for Construct - determines whether we should display a thumbnail or not
@param	InArgs	The args passed into Construct()
@returns true if we should display the thumbnail
```

<a id="sym-1082472"></a>

## SPropertyEditorAsset::GetThumbnailBorder

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 170 · prototype

```
const FSlateBrush * SPropertyEditorAsset::GetThumbnailBorder() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082398)

Комментарий исходника

```
Gets the border brush to show around the thumbnail, changes when the user hovers on it.
```

<a id="sym-1082473"></a>

## SPropertyEditorAsset::GetStatusIcon

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 173 · prototype

```
const FSlateBrush * SPropertyEditorAsset::GetStatusIcon() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082415)

Комментарий исходника

```
Returns the status icon, empty for non actors
```

<a id="sym-1082474"></a>

## SPropertyEditorAsset::GetActorReferenceState

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 176 · prototype

```
EActorReferenceState SPropertyEditorAsset::GetActorReferenceState() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082416)

Комментарий исходника

```
Returns the state of this actor reference
```

<a id="sym-1082475"></a>

## SPropertyEditorAsset::OnGetMenuContent

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 182 · prototype

```
TSharedRef<SWidget> SPropertyEditorAsset::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082421)

Комментарий исходника

```
Get the content to be displayed in the asset/actor picker menu 
@returns the widget for the menu content
```

<a id="sym-1082476"></a>

## SPropertyEditorAsset::OnMenuOpenChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 188 · prototype

```
void SPropertyEditorAsset::OnMenuOpenChanged(bool bOpen)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082422)

Комментарий исходника

```
Called when the asset menu is closed, we handle this to force the destruction of the asset menu to
ensure any settings the user set are saved.
```

<a id="sym-1082477"></a>

## SPropertyEditorAsset::IsFilteredActor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 193 · prototype

```
bool SPropertyEditorAsset::IsFilteredActor(const AActor * const Actor) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082423)

Комментарий исходника

```
Returns whether the actor should be filtered out from selection.
```

<a id="sym-1082478"></a>

## SPropertyEditorAsset::CloseComboButton

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 198 · prototype

```
void SPropertyEditorAsset::CloseComboButton()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082425)

Комментарий исходника

```
Closes the combo button for the asset name.
```

<a id="sym-1082479"></a>

## SPropertyEditorAsset::OnGetAssetName

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 204 · prototype

```
FText SPropertyEditorAsset::OnGetAssetName() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082426)

Комментарий исходника

```
Get the name to be displayed for this asset
@returns the name of the asset
```

<a id="sym-1082480"></a>

## SPropertyEditorAsset::OnGetAssetClassName

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 210 · prototype

```
FText SPropertyEditorAsset::OnGetAssetClassName() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082427)

Комментарий исходника

```
Get the class name to be displayed for this asset
@returns the class name of this asset
```

<a id="sym-1082481"></a>

## SPropertyEditorAsset::OnGetToolTip

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 216 · prototype

```
FText SPropertyEditorAsset::OnGetToolTip() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082428)

Комментарий исходника

```
Get the tooltip to be displayed for this asset
@returns the tooltip string
```

<a id="sym-1082482"></a>

## SPropertyEditorAsset::CanAssetBeAssigned

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 226 · prototype

```
bool SPropertyEditorAsset::CanAssetBeAssigned(const FAssetData & AssetData) const
```

Комментарий исходника

```
Determine whether the given asset is allowed to be assigned to the property.
This is currently used to prevent non-engine assets being assigned to properties of engine assets.

@param	AssetData	The asset to be assigned
@return	false		if the asset cannot be assigned,
		true		if it can be assigned or if this is not known (e.g. because a delegate handles the reference assignment)
```

<a id="sym-1082483"></a>

## SPropertyEditorAsset::SetValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 233 · prototype

```
void SPropertyEditorAsset::SetValue(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082429)

Комментарий исходника

```
Set the value of the asset referenced by this property editor.
Will set the underlying property handle if there is one.
@param	AssetData	The asset data for the object to set the reference to
```

<a id="sym-1082484"></a>

## SPropertyEditorAsset::GetValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 239 · prototype

```
FPropertyAccess::Result SPropertyEditorAsset::GetValue(FObjectOrAssetData & OutValue,FObjectOrAssetData::EAssetDataOptions GetValueOptions) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082430)

Комментарий исходника

```
Get the value referenced by this widget.
@returns the referenced object
```

<a id="sym-1082485"></a>

## SPropertyEditorAsset::GetDisplayedClass

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 247 · prototype

```
const UClass * SPropertyEditorAsset::GetDisplayedClass() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082431)

Комментарий исходника

```
Get the UClass we will display in the UI.
This is the class of the object (if valid) or the property handles class (if any)
or the Class value this widget was constructed with.
@returns the UClass to display
```

<a id="sym-1082486"></a>

## SPropertyEditorAsset::OnAssetSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 253 · prototype

```
void SPropertyEditorAsset::OnAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082432)

Комментарий исходника

```
Delegate for handling selection in the asset browser.
@param	Object	The chosen asset
```

<a id="sym-1082487"></a>

## SPropertyEditorAsset::OnActorSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 259 · prototype

```
void SPropertyEditorAsset::OnActorSelected(AActor * InActor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082434)

Комментарий исходника

```
Delegate for handling selection in the scene outliner.
@param	InActor	The chosen actor
```

<a id="sym-1082488"></a>

## SPropertyEditorAsset::OnGetAllowedClasses

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 265 · prototype

```
void SPropertyEditorAsset::OnGetAllowedClasses(TArray<const UClass * > & AllowedClasses)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082435)

Комментарий исходника

```
Delegate for handling classes of objects that can be picked.
@param	AllowedClasses	The array of classes we allow
```

<a id="sym-1082489"></a>

## SPropertyEditorAsset::OnOpenAssetEditor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 270 · prototype

```
void SPropertyEditorAsset::OnOpenAssetEditor()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082436)

Комментарий исходника

```
Opens the asset editor for the viewed object
```

<a id="sym-1082490"></a>

## SPropertyEditorAsset::OnBrowse

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 276 · prototype

```
void SPropertyEditorAsset::OnBrowse()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082437)

Комментарий исходника

```
Browse for the object referenced by this widget, either in the Content Browser
or the scene (for Actors)
```

<a id="sym-1082491"></a>

## SPropertyEditorAsset::GetOnBrowseToolTip

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 281 · prototype

```
FText SPropertyEditorAsset::GetOnBrowseToolTip() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082438)

Комментарий исходника

```
Get the tooltip text for the Browse button
```

<a id="sym-1082492"></a>

## SPropertyEditorAsset::GetOnBrowseIcon

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 286 · prototype

```
const FSlateBrush * SPropertyEditorAsset::GetOnBrowseIcon() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082439)

Комментарий исходника

```
Get the icon for the Browse button
```

<a id="sym-1082493"></a>

## SPropertyEditorAsset::OnUse

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 291 · prototype

```
void SPropertyEditorAsset::OnUse()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082440)

Комментарий исходника

```
Use the selected object (replaces the referenced object if valid)
```

<a id="sym-1082494"></a>

## SPropertyEditorAsset::OnClear

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 296 · prototype

```
void SPropertyEditorAsset::OnClear()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082441)

Комментарий исходника

```
Clear the referenced object
```

<a id="sym-1082495"></a>

## SPropertyEditorAsset::GetAssetClassColor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 302 · prototype

```
FSlateColor SPropertyEditorAsset::GetAssetClassColor()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082442)

Комментарий исходника

```
Assets have an associated color, this is used to supply that color in the UI.
@returns the color to display for this asset
```

<a id="sym-1082496"></a>

## SPropertyEditorAsset::OnAssetDraggedOver

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 310 · prototype

```
bool SPropertyEditorAsset::OnAssetDraggedOver(TArrayView<FAssetData> InAssets,FText & OutReason) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082443)

Комментарий исходника

```
Delegate used to check whether we can drop an object on this widget.
@param	InObject	The object we are dragging
@param	OutReason	When returning false, the reason it was not allowed
@returns true if the object can be dropped
```

<a id="sym-1082497"></a>

## SPropertyEditorAsset::OnAssetDropped

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 316 · prototype

```
void SPropertyEditorAsset::OnAssetDropped(const FDragDropEvent &,TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082444)

Комментарий исходника

```
Delegate handling dropping an object on this widget
@param	InObject	The object we are dropping
```

<a id="sym-1082498"></a>

## SPropertyEditorAsset::OnCopy

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 321 · prototype

```
void SPropertyEditorAsset::OnCopy()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082445)

Комментарий исходника

```
Delegate handling ctrl+c
```

<a id="sym-1082499"></a>

## SPropertyEditorAsset::OnPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 326 · prototype

```
void SPropertyEditorAsset::OnPaste()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082446)

Комментарий исходника

```
Delegate handling ctrl+v
```

<a id="sym-1082500"></a>

## SPropertyEditorAsset::CanPasteFromText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 331 · prototype

```
bool SPropertyEditorAsset::CanPasteFromText(const FString & InTag,const FString & InText,FAssetData & OutAssetData) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082450)

Комментарий исходника

```
@return True if the (optionally tagged) input contents can be pasted
```

<a id="sym-1082501"></a>

## SPropertyEditorAsset::OnPasteFromText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 336 · prototype

```
void SPropertyEditorAsset::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082447)

Комментарий исходника

```
Delegate handling pasting an optionally tagged text snippet
```

<a id="sym-1082502"></a>

## SPropertyEditorAsset::PasteFromText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 341 · prototype

```
void SPropertyEditorAsset::PasteFromText(const FString & InTag,const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082448)

Комментарий исходника

```
Handle pasting an optionally tagged text snippet
```

<a id="sym-1082503"></a>

## SPropertyEditorAsset::CanPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 346 · prototype

```
bool SPropertyEditorAsset::CanPaste()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082449)

Комментарий исходника

```
@return True of the current clipboard contents can be pasted
```

<a id="sym-1082504"></a>

## SPropertyEditorAsset::OnAssetThumbnailDoubleClick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 351 · prototype

```
FReply SPropertyEditorAsset::OnAssetThumbnailDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082451)

Комментарий исходника

```
Handle double clicking the asset thumbnail. this 'Edits' the displayed asset
```

<a id="sym-1082505"></a>

## SPropertyEditorAsset::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 354 · prototype

```
bool SPropertyEditorAsset::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082452)

Комментарий исходника

```
@return True if the property can be edited
```

<a id="sym-1082506"></a>

## SPropertyEditorAsset::CanSetBasedOnCustomClasses

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 357 · prototype

```
bool SPropertyEditorAsset::CanSetBasedOnCustomClasses(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082453)

Комментарий исходника

```
@return true if the passed in AssetData can be used to set the property based on the list of custom classes
```

<a id="sym-1082507"></a>

## SPropertyEditorAsset::CanSetBasedOnAssetReferenceFilter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 360 · prototype

```
bool SPropertyEditorAsset::CanSetBasedOnAssetReferenceFilter(const FAssetData & InAssetData,FText * OutOptionalFailureReason=nullptr) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082455)

Комментарий исходника

```
@return true if the passed in AssetData can be used to set the property based on the game specific asset reference filter
```

<a id="sym-1082508"></a>

## SPropertyEditorAsset::GetMostSpecificPropertyHandle

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 363 · prototype

```
TSharedPtr<IPropertyHandle> SPropertyEditorAsset::GetMostSpecificPropertyHandle() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082456)

Комментарий исходника

```
@return Returns the property handle most relevant
```

<a id="sym-1082509"></a>

## SPropertyEditorAsset::GetObjectPropertyClass

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 372 · prototype

```
UClass * SPropertyEditorAsset::GetObjectPropertyClass(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082457)

Комментарий исходника

```
Gets the class of the supplied property for use within the PropertyEditorAsset widget. Asserts if the property
is not supported by the widget.

@param	Property	The supplied property for the widget
@return	The class of the property. Asserts if this tries to return null.
```

<a id="sym-1082510"></a>

## SPropertyEditorAsset::InitializeClassFilters

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 377 · prototype

```
void SPropertyEditorAsset::InitializeClassFilters(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082399)

Комментарий исходника

```
Initialize the AllowedClasses and DisallowedClasses arrays based on the property metadata.
```

<a id="sym-1082511"></a>

## SPropertyEditorAsset::IsClassAllowed

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 380 · prototype

```
bool SPropertyEditorAsset::IsClassAllowed(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082454)

Комментарий исходника

```
Check if the given class is allowed by the AllowedClasses and DisallowedClasses as defined in the property metadata.
```

<a id="sym-1082512"></a>

## SPropertyEditorAsset::InitializeAssetDataTags

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 385 · prototype

```
void SPropertyEditorAsset::InitializeAssetDataTags(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082400)

Комментарий исходника

```
Initialize DisallowedAssetDataTags based on the property metadata.
```

<a id="sym-1082513"></a>

## SPropertyEditorAsset::IsAssetFiltered

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 388 · prototype

```
bool SPropertyEditorAsset::IsAssetFiltered(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082401)

Комментарий исходника

```
@return Returns true if the asset is excluded for this property
```

<a id="sym-1082514"></a>

## SPropertyEditorAsset::GenerateCustomAssetPickerButtons

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorAsset.h, строка 393 · prototype

```
void SPropertyEditorAsset::GenerateCustomAssetPickerButtons(const FAssetData & InAssetData,const TArray<FAssetButtonActionExtension> & InExtensions)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082402)

Комментарий исходника

```
Generates custom Asset Picker Buttons using the provided AssetActionButtonExtensions data.
```

<a id="sym-1082515"></a>

## SPropertyEditorBool::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.cpp, строка 19 · function

```
void SPropertyEditorBool::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 19–34

```
21 Записывает в PropertyEditor значение InPropertyEditor
23 Записывает в CheckBox значение SNew( SCheckBox ) .OnCheckStateChanged( this, &SPropertyEditorBool::OnCheckStateChanged ) .IsChecked( this, &SPropertyEditorBool::OnGetCheckState ) .Padding(0.0f)
28 Операция — ChildSlot [ CheckBox.ToSharedRef() ]
33 Вызывает SetEnabled( TAttribute<bool>( this, &SPropertyEditorBool::CanEdit ) )
```

<a id="sym-1082516"></a>

## SPropertyEditorBool::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.cpp, строка 36 · function

```
void SPropertyEditorBool::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 36–41

```
39 Записывает в OutMinDesiredWidth значение 0
40 Записывает в OutMaxDesiredWidth значение 0
```

<a id="sym-1082517"></a>

## SPropertyEditorBool::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.cpp, строка 43 · function

```
bool SPropertyEditorBool::Supports(const TSharedRef<class FPropertyEditor> & PropertyEditor)
```

AST · строки 43–46

```
45 Возвращает PropertyEditor->PropertyIsA( FBoolProperty::StaticClass() )
```

<a id="sym-1082518"></a>

## SPropertyEditorBool::SupportsKeyboardFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.cpp, строка 48 · function

```
bool SPropertyEditorBool::SupportsKeyboardFocus() const
```

Возвращает результат CheckBox->SupportsKeyboardFocus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает CheckBox->SupportsKeyboardFocus()
```

<a id="sym-1082519"></a>

## SPropertyEditorBool::HasKeyboardFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.cpp, строка 53 · function

```
bool SPropertyEditorBool::HasKeyboardFocus() const
```

Возвращает результат CheckBox->HasKeyboardFocus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает CheckBox->HasKeyboardFocus()
```

<a id="sym-1082520"></a>

## SPropertyEditorBool::OnFocusReceived

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.cpp, строка 58 · function

```
FReply SPropertyEditorBool::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 58–62

```
61 Возвращает FReply::Handled().SetUserFocus(CheckBox.ToSharedRef(), InFocusEvent.GetCause())
```

<a id="sym-1082521"></a>

## SPropertyEditorBool::OnGetCheckState

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.cpp, строка 64 · function

```
ECheckBoxState SPropertyEditorBool::OnGetCheckState() const
```

AST · строки 64–83

```
66 Объявляет — ECheckBoxState ReturnState = ECheckBoxState::Undetermined;
68 Объявляет — bool Value;
69 Объявляет — const TSharedRef< IPropertyHandle > PropertyHandle = PropertyEditor->GetPropertyHandle();
70 Если ( PropertyHandle->GetValue( Value ) == FPropertyAccess::Success )
72   Если ( Value == true )
74     Записывает в ReturnState значение ECheckBoxState::Checked
76   Иначе
78     Записывает в ReturnState значение ECheckBoxState::Unchecked
82 Возвращает ReturnState
```

<a id="sym-1082522"></a>

## SPropertyEditorBool::OnCheckStateChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.cpp, строка 85 · function

```
void SPropertyEditorBool::OnCheckStateChanged(ECheckBoxState InNewState)
```

AST · строки 85–96

```
87 Объявляет — const TSharedRef< IPropertyHandle > PropertyHandle = PropertyEditor->GetPropertyHandle();
88 Если ( InNewState == ECheckBoxState::Checked || InNewState == ECheckBoxState::Undetermined )
90   Вызывает PropertyHandle->SetValue( true )
92 Иначе
94   Вызывает PropertyHandle->SetValue( false )
```

<a id="sym-1082523"></a>

## SPropertyEditorBool::OnMouseButtonDoubleClick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.cpp, строка 98 · function

```
FReply SPropertyEditorBool::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 98–110

```
100 Если ( InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
103   Вызывает CheckBox->ToggleCheckedState()
106   Возвращает FReply::Handled().SetUserFocus(AsShared(), EFocusCause::Mouse)
109 Возвращает FReply::Unhandled()
```

<a id="sym-1082524"></a>

## SPropertyEditorBool::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.cpp, строка 112 · function

```
bool SPropertyEditorBool::CanEdit() const
```

AST · строки 112–115

```
114 Возвращает PropertyEditor.IsValid() ? !PropertyEditor->IsEditConst() : true
```

<a id="sym-1082525"></a>

## SPropertyEditorBool::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.h, строка 18 · function

```
SPropertyEditorBool::SLATE_BEGIN_ARGS(SPropertyEditorBool)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1082526"></a>

## SPropertyEditorBool::SLATE_END_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.h, строка 19 · prototype

```
SPropertyEditorBool::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1082527"></a>

## SPropertyEditorBool::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.h, строка 23 · prototype

```
void SPropertyEditorBool::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & PropertyEditor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082515)

<a id="sym-1082528"></a>

## SPropertyEditorBool::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.h, строка 25 · prototype

```
void SPropertyEditorBool::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082516)

<a id="sym-1082529"></a>

## SPropertyEditorBool::SupportsKeyboardFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.h, строка 28 · prototype

```
bool SPropertyEditorBool::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082518)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-1082530"></a>

## SPropertyEditorBool::HasKeyboardFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.h, строка 29 · prototype

```
bool SPropertyEditorBool::HasKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082519)

<a id="sym-1082531"></a>

## SPropertyEditorBool::OnFocusReceived

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.h, строка 30 · prototype

```
FReply SPropertyEditorBool::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082520)

<a id="sym-1082532"></a>

## SPropertyEditorBool::OnMouseButtonDoubleClick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.h, строка 34 · prototype

```
FReply SPropertyEditorBool::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082523)

<a id="sym-1082533"></a>

## SPropertyEditorBool::OnGetCheckState

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.h, строка 36 · prototype

```
ECheckBoxState SPropertyEditorBool::OnGetCheckState() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082521)

<a id="sym-1082534"></a>

## SPropertyEditorBool::OnCheckStateChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.h, строка 38 · prototype

```
void SPropertyEditorBool::OnCheckStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082522)

<a id="sym-1082535"></a>

## SPropertyEditorBool::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorBool.h, строка 41 · prototype

```
bool SPropertyEditorBool::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082524)

Комментарий исходника

```
@return True if the property can be edited
```

<a id="sym-1082536"></a>

## FPropertyEditorClassFilter::IsClassAllowed

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 46 · function

```
bool FPropertyEditorClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 46–58

```
48 Если (bRequiresVerseConcrete && !FVerseClassProperty::StaticIsClassConcrete(InClass))
50   Возвращает false
52 Если (bRequiresVerseCastable && !FVerseClassProperty::StaticIsClassCastable(InClass))
54   Возвращает false
57 Возвращает IsClassAllowedHelper(InClass)
```

<a id="sym-1082537"></a>

## FPropertyEditorClassFilter::IsUnloadedClassAllowed

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 60 · function

```
bool FPropertyEditorClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InBlueprint,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Возвращает результат IsClassAllowedHelper с аргументами InBlueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает IsClassAllowedHelper(InBlueprint)
```

<a id="sym-1082538"></a>

## FPropertyEditorClassFilter::IsClassAllowedHelper

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 68 · function

```
bool FPropertyEditorClassFilter::IsClassAllowedHelper(TClass InClass)
```

AST · строки 68–89

```
70 Объявляет — bool bMatchesFlags = !InClass->HasAnyClassFlags(CLASS_Hidden | CLASS_HideDropDown | CLASS_Deprecated) && (bAllowAbstract || !InClass->HasAnyClassFlags(CLASS_Abstract));
73 Если (bMatchesFlags && InClass->IsChildOf(ClassPropertyMetaClass) && (!InterfaceThatMustBeImplemented || InClass->ImplementsInterface(InterfaceThatMustBeImplemented)))
76   Объявляет — auto PredicateFn = [InClass](const UClass* Class) { return InClass->IsChildOf(Class); };
81   Если (DisallowedClassFilters.FindByPredicate(PredicateFn) == nullptr && (AllowedClassFilters.Num() == 0 || AllowedClassFilters.FindByPredicate(PredicateFn) != nullptr))
84     Возвращает true
88 Возвращает false
```

<a id="sym-1082539"></a>

## FPropertyEditorClassFilter::IsClassAllowedHelper::__anon25e435000102

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 77 · function

```
FPropertyEditorClassFilter::IsClassAllowedHelper::__anon25e435000102(const UClass* Class)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [InClass]
78 Возвращает InClass->IsChildOf(Class)
```

<a id="sym-1082540"></a>

## SPropertyEditorClass::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 92 · function

```
void SPropertyEditorClass::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 92–96

```
94 Записывает в OutMinDesiredWidth значение 200.0f
95 Записывает в OutMaxDesiredWidth значение 400.0f
```

<a id="sym-1082541"></a>

## SPropertyEditorClass::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 98 · function

```
bool SPropertyEditorClass::Supports(const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

AST · строки 98–111

```
100 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = InPropertyEditor->GetPropertyNode();
101 Объявляет — const FProperty* Property = InPropertyEditor->GetProperty();
102 Объявляет — int32 ArrayIndex = PropertyNode->GetArrayIndex();
104 Если ((Property->IsA(FClassProperty::StaticClass()) || Property->IsA(FSoftClassProperty::StaticClass())) && ((ArrayIndex == -1 && Property->ArrayDim == 1) || (ArrayIndex > -1 && Property->ArrayDim > 0)))
107   Возвращает true
110 Возвращает false
```

<a id="sym-1082542"></a>

## SPropertyEditorClass::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 114 · function

```
bool SPropertyEditorClass::CanEdit() const
```

AST · строки 114–117

```
116 Возвращает PropertyEditor.IsValid() ? !PropertyEditor->IsEditConst() : true
```

<a id="sym-1082543"></a>

## SPropertyEditorClass::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 119 · function

```
void SPropertyEditorClass::Construct(const FArguments & InArgs,const TSharedPtr<FPropertyEditor> & InPropertyEditor)
```

AST · строки 119–243

```
121 Записывает в PropertyEditor значение InPropertyEditor
123 Объявляет — TArray<TSharedRef<class IClassViewerFilter>> ClassViewerFilters = InArgs._ClassViewerFilters;
125 Если (PropertyEditor.IsValid())
127   Объявляет — const TSharedRef<FPropertyNode> PropertyNode = PropertyEditor->GetPropertyNode();
128   Объявляет — const FProperty* const Property = PropertyNode->GetProperty();
129   Если (const FClassProperty* const ClassProp = CastField<FClassProperty>(Property))
131     Записывает в MetaClass значение ClassProp->MetaClass
133   Иначе
133     Если (const FSoftClassProperty* const SoftClassProperty = CastField<FSoftClassProperty>(Property))
135       Записывает в MetaClass значение SoftClassProperty->MetaClass
137     Иначе
139       Вызывает check(false)
142   Объявляет — const FString* AllowAbstractString = Property->GetOwnerProperty()->FindMetaData(TEXT("AllowAbstract"));
143   Записывает в bAllowAbstract значение AllowAbstractString && (AllowAbstractString->IsEmpty() || AllowAbstractString->ToBool())
145   Записывает в bAllowOnlyPlaceable значение Property->GetOwnerProperty()->HasMetaData(TEXT("OnlyPlaceable"))
146   Записывает в bIsBlueprintBaseOnly значение Property->GetOwnerProperty()->HasMetaData(TEXT("BlueprintBaseOnly"))
147   Записывает в RequiredInterface значение Property->GetOwnerProperty()->GetClassMetaData(TEXT("MustImplement"))
148   Записывает в bAllowNone значение !(Property->PropertyFlags & CPF_NoClear)
149   Записывает в bShowViewOptions значение Property->GetOwnerProperty()->HasMetaData(TEXT("HideViewOptions")) ? false : true
150   Записывает в bShowTree значение Property->GetOwnerProperty()->HasMetaData(TEXT("ShowTreeView"))
151   Записывает в bShowDisplayNames значение Property->GetOwnerProperty()->HasMetaData(TEXT("ShowDisplayNames"))
152   Записывает в bShowObjectRootClass значение Property->GetOwnerProperty()->HasMetaData(PropertyEditorUtils::ShowObjectRootClassKey)
154   Если (RequiredInterface != nullptr)
156     Если (!RequiredInterface->HasAnyClassFlags(CLASS_Interface))
158       Вызывает UE_LOGF(LogPropertyNode, Warning, "Property (%ls) specifies a MustImplement class which isn't an interface (%ls), clearing filter.", *Property->GetFullName(), *RequiredInterface->GetPathName())
159       Записывает в RequiredInterface значение nullptr
161     Иначе
161       Если (RequiredInterface == UInterface::StaticClass())
163         Вызывает UE_LOGF(LogPropertyNode, Warning, "Property (%ls) specifies a MustImplement class which isn't valid (UInterface), clearing filter.", *Property->GetFullName())
164         Записывает в RequiredInterface значение nullptr
169   Объявляет — TArray<UObject*> ObjectList;
170   Если (PropertyEditor->GetPropertyHandle()->IsValidHandle())
172     Вызывает PropertyEditor->GetPropertyHandle()->GetOuterObjects(ObjectList)
174   Вызывает PropertyEditorUtils::GetAllowedAndDisallowedClasses(ObjectList, *Property, AllowedClassFilters, DisallowedClassFilters, false)
177   Перебор — for (const TSharedRef<const FPropertyRestriction>& ClassRestriction : PropertyNode->GetRestrictions())
179     Цикл — for (TArray<FString>::TConstIterator Iter = ClassRestriction.Get().GetHiddenValuesIterator(); Iter; ++Iter)
181       Если (const UClass* HiddenClass = PropertyEditorHelpers::FindOrLoadClass(*Iter))
183         Вызывает DisallowedClassFilters.Add(HiddenClass)
187     Цикл — for (TArray<FString>::TConstIterator Iter = ClassRestriction.Get().GetDisabledValuesIterator(); Iter; ++Iter)
189       Если (const UClass* DisabledClass = PropertyEditorHelpers::FindOrLoadClass(*Iter))
191         Вызывает DisallowedClassFilters.Add(DisabledClass)
195     Цикл — for (TArray<TSharedRef<IClassViewerFilter>>::TConstIterator Iter = ClassRestriction.Get().GeClassViewFilterIterator(); Iter; ++Iter)
197       Вызывает ClassViewerFilters.Add(*Iter)
201 Иначе
203   Вызывает check(InArgs._MetaClass)
204   Вызывает check(InArgs._SelectedClass.IsSet())
205   Вызывает check(InArgs._OnSetClass.IsBound())
207   Записывает в MetaClass значение InArgs._MetaClass
208   Записывает в RequiredInterface значение InArgs._RequiredInterface
209   Записывает в bAllowAbstract значение InArgs._AllowAbstract
210   Записывает в bIsBlueprintBaseOnly значение InArgs._IsBlueprintBaseOnly
211   Записывает в bAllowNone значение InArgs._AllowNone
212   Записывает в bAllowOnlyPlaceable значение false
213   Записывает в bShowViewOptions значение InArgs._ShowViewOptions
214   Записывает в bShowTree значение InArgs._ShowTree
215   Записывает в bShowDisplayNames значение InArgs._ShowDisplayNames
216   Записывает в bShowObjectRootClass значение false
217   Записывает в AllowedClassFilters значение InArgs._AllowedClasses
218   Записывает в DisallowedClassFilters значение InArgs._DisallowedClasses
219   Записывает в SelectedClass значение InArgs._SelectedClass
220   Записывает в OnSetClass значение InArgs._OnSetClass
223 Записывает в InvalidObjectDisplayText значение InArgs._InvalidObjectDisplayText
225 Вызывает CreateClassFilter(ClassViewerFilters)
227 Операция — SAssignNew(ComboButton, SComboButton) .OnGetMenuContent(this, &SPropertyEditorClass::GenerateClassPicker) .ToolTipText(this, &SPropertyEditorClass::GetDisplayValueAsString) .ButtonContent() [ SNew(STextBlock) .Text(this, &SPropertyEditorClass::GetDisplayValueAsString) .Font(InArgs._Font) ]
237 Операция — ChildSlot [ ComboButton.ToSharedRef() ]
242 Вызывает SetEnabled(TAttribute<bool>(this, &SPropertyEditorClass::CanEdit))
```

<a id="sym-1082544"></a>

## GetClassDisplayName

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 246 · function

```
FText GetClassDisplayName(const UObject * Object,bool bShowDisplayNames,const FString & InvalidObjectDisplayText)
```

AST · строки 246–263

```
248 Объявляет — const UClass* Class = Cast<UClass>(Object);
249 Если (Class != nullptr)
251   Если (bShowDisplayNames)
253     Возвращает Class->GetDisplayNameText()
256   Объявляет — UBlueprint* BP = UBlueprint::GetBlueprintFromClass(Class);
257   Если (BP != nullptr)
259     Возвращает FText::FromString(BP->GetName())
262 Возвращает (Object) ? FText::FromString(Object->GetName()) : FText::FromString(InvalidObjectDisplayText)
```

<a id="sym-1082545"></a>

## SPropertyEditorClass::GetDisplayValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 265 · function

```
FText SPropertyEditorClass::GetDisplayValueAsString() const
```

AST · строки 265–297

```
267 Объявляет — static bool bIsReentrant = false;
270 Если ( !bIsReentrant )
272   Если (bIsMultiOptionalSetter)
274     Возвращает FText::FromString("Multiple States")
277   Объявляет — TGuardValue<bool> Guard( bIsReentrant, true );
278   Если (PropertyEditor.IsValid())
280     Объявляет — UObject* ObjectValue = nullptr;
281     Объявляет — FPropertyAccess::Result Result = PropertyEditor->GetPropertyHandle()->GetValue(ObjectValue);
283     Если (Result == FPropertyAccess::Success && ObjectValue != nullptr)
285       Возвращает GetClassDisplayName(ObjectValue, bShowDisplayNames, InvalidObjectDisplayText)
288     Возвращает FText::FromString(FPaths::GetBaseFilename(PropertyEditor->GetValueAsString()))
291   Возвращает GetClassDisplayName(SelectedClass.Get(), bShowDisplayNames, InvalidObjectDisplayText)
293 Иначе
295   Возвращает FText::GetEmpty()
```

<a id="sym-1082546"></a>

## SPropertyEditorClass::CreateClassFilter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 299 · function

```
void SPropertyEditorClass::CreateClassFilter(const TArray<TSharedRef<IClassViewerFilter>> & InClassFilters)
```

AST · строки 299–340

```
301 Записывает в ClassViewerOptions.bShowBackgroundBorder значение false
302 Записывает в ClassViewerOptions.bShowUnloadedBlueprints значение true
303 Записывает в ClassViewerOptions.bShowNoneOption значение bAllowNone
305 Если (PropertyEditor.IsValid())
307   Записывает в ClassViewerOptions.PropertyHandle значение PropertyEditor->GetPropertyHandle()
310 Записывает в ClassViewerOptions.bIsBlueprintBaseOnly значение bIsBlueprintBaseOnly
311 Записывает в ClassViewerOptions.bIsPlaceableOnly значение bAllowOnlyPlaceable
312 Записывает в ClassViewerOptions.NameTypeToDisplay значение (bShowDisplayNames ? EClassViewerNameTypeToDisplay::DisplayName : EClassViewerNameTypeToDisplay::ClassName)
313 Записывает в ClassViewerOptions.DisplayMode значение bShowTree ? EClassViewerDisplayMode::TreeView : EClassViewerDisplayMode::ListView
314 Записывает в ClassViewerOptions.bAllowViewOptions значение bShowViewOptions
315 Вызывает ClassViewerOptions.ClassFilters.Append(InClassFilters)
316 Записывает в ClassViewerOptions.bShowObjectRootClass значение bShowObjectRootClass
318 Объявляет — TSharedRef<FPropertyEditorClassFilter> PropEdClassFilter = MakeShared<FPropertyEditorClassFilter>();
319 Записывает в PropEdClassFilter->ClassPropertyMetaClass значение MetaClass
320 Записывает в PropEdClassFilter->InterfaceThatMustBeImplemented значение RequiredInterface
321 Записывает в PropEdClassFilter->bAllowAbstract значение bAllowAbstract
322 Записывает в PropEdClassFilter->AllowedClassFilters значение AllowedClassFilters
323 Записывает в PropEdClassFilter->DisallowedClassFilters значение DisallowedClassFilters
325 Если (PropertyEditor.IsValid())
327   Объявляет — const TSharedRef<FPropertyNode> PropertyNode = PropertyEditor->GetPropertyNode();
328   Объявляет — const FProperty* const Property = PropertyNode->GetProperty();
329   Если (const FVerseClassProperty* const VerseClassProp = CastField<FVerseClassProperty>(Property))
331     Записывает в PropEdClassFilter->bRequiresVerseConcrete значение VerseClassProp->bRequiresConcrete
332     Записывает в PropEdClassFilter->bRequiresVerseCastable значение VerseClassProp->bRequiresCastable
336 Вызывает ClassViewerOptions.ClassFilters.Add(PropEdClassFilter)
338 Записывает в ClassFilter значение FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassFilter(ClassViewerOptions)
339 Записывает в ClassFilterFuncs значение FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateFilterFuncs()
```

<a id="sym-1082547"></a>

## SPropertyEditorClass::GenerateClassPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 342 · function

```
TSharedRef<SWidget> SPropertyEditorClass::GenerateClassPicker()
```

AST · строки 342–357

```
344 Объявляет — FOnClassPicked OnPicked(FOnClassPicked::CreateSP(this, &SPropertyEditorClass::OnClassPicked));
346 Возвращает SNew(SBox) .WidthOverride(280.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(500.0f) [ FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(ClassViewerOptions, OnPicked) ] ]
```

<a id="sym-1082548"></a>

## SPropertyEditorClass::OnClassPicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 359 · function

```
void SPropertyEditorClass::OnClassPicked(UClass * InClass)
```

AST · строки 359–371

```
361 Если (!InClass)
363   Вызывает SendToObjects(TEXT("None"))
365 Иначе
367   Вызывает SendToObjects(InClass->GetPathName())
370 Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-1082549"></a>

## SPropertyEditorClass::SendToObjects

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 373 · function

```
void SPropertyEditorClass::SendToObjects(const FString & NewValue)
```

AST · строки 373–389

```
375 Если (PropertyEditor.IsValid())
377   Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle = PropertyEditor->GetPropertyHandle();
378   Вызывает PropertyHandle->SetValueFromFormattedString(NewValue)
380 Иначе
380   Если (!NewValue.IsEmpty() && NewValue != TEXT("None"))
382     Объявляет — const UClass* NewClass = PropertyEditorHelpers::FindOrLoadClass(NewValue);
383     Вызывает OnSetClass.Execute(NewClass)
385   Иначе
387     Вызывает OnSetClass.Execute(nullptr)
```

<a id="sym-1082550"></a>

## LoadDragDropObject

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 391 · function

```
UObject * LoadDragDropObject(TSharedPtr<FAssetDragDropOp> UnloadedClassOp)
```

AST · строки 391–418

```
393 Объявляет — FString AssetPath;
396 Если (UnloadedClassOp->HasAssets())
398   Записывает в AssetPath значение UnloadedClassOp->GetAssets()[0].GetObjectPathString()
400 Иначе
400   Если (UnloadedClassOp->HasAssetPaths())
402     Записывает в AssetPath значение UnloadedClassOp->GetAssetPaths()[0]
406 Объявляет — UObject* Object = FindObject<UObject>(nullptr, *AssetPath);
407 Если (Object == nullptr)
410   Вызывает GWarn->BeginSlowTask(LOCTEXT("OnDrop_LoadPackage", "Fully Loading Package For Drop"), true, false)
412   Записывает в Object значение LoadObject<UObject>(nullptr, *AssetPath)
414   Вызывает GWarn->EndSlowTask()
417 Возвращает Object
```

<a id="sym-1082551"></a>

## SPropertyEditorClass::OnDragEnter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 420 · function

```
void SPropertyEditorClass::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 420–450

```
422 Объявляет — TSharedPtr<FAssetDragDropOp> UnloadedClassOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
423 Если (UnloadedClassOp.IsValid())
425   Объявляет — const UObject* Object = LoadDragDropObject(UnloadedClassOp);
427   Объявляет — bool bOK = false;
429   Если (const UClass* Class = Cast<UClass>(Object))
431     Записывает в bOK значение ClassFilter->IsClassAllowed(ClassViewerOptions, Class, ClassFilterFuncs.ToSharedRef())
433   Иначе
433     Если (const UBlueprint* Blueprint = Cast<UBlueprint>(Object))
435       Если (Blueprint->GeneratedClass)
437         Записывает в bOK значение ClassFilter->IsClassAllowed(ClassViewerOptions, Blueprint->GeneratedClass, ClassFilterFuncs.ToSharedRef())
441   Если (bOK)
443     Вызывает UnloadedClassOp->SetToolTip(FText::GetEmpty(), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
445   Иначе
447     Вызывает UnloadedClassOp->SetToolTip(FText::GetEmpty(), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
```

<a id="sym-1082552"></a>

## SPropertyEditorClass::OnDragLeave

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 452 · function

```
void SPropertyEditorClass::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 452–459

```
454 Объявляет — TSharedPtr<FAssetDragDropOp> UnloadedClassOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
455 Если (UnloadedClassOp.IsValid())
457   Вызывает UnloadedClassOp->ResetToDefaultToolTip()
```

<a id="sym-1082553"></a>

## SPropertyEditorClass::OnDrop

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.cpp, строка 461 · function

```
FReply SPropertyEditorClass::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 461–526

```
463 Объявляет — TSharedPtr<FClassDragDropOp> ClassOperation = DragDropEvent.GetOperationAs<FClassDragDropOp>();
464 Если (ClassOperation.IsValid())
467   Объявляет — const FString ClassPath = ClassOperation->ClassesToDrop[0]->GetPathName();
470   Вызывает SendToObjects(ClassPath)
472   Возвращает FReply::Handled()
475 Объявляет — TSharedPtr<FAssetDragDropOp> UnloadedClassOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
476 Если (UnloadedClassOp.IsValid())
478   Объявляет — FString AssetPath;
481   Если (UnloadedClassOp->HasAssets())
483     Записывает в AssetPath значение UnloadedClassOp->GetAssets()[0].GetObjectPathString()
485   Иначе
485     Если (UnloadedClassOp->HasAssetPaths())
487       Записывает в AssetPath значение UnloadedClassOp->GetAssetPaths()[0]
491   Объявляет — UObject* Object = FindObject<UObject>(nullptr, *AssetPath);
492   Если (Object == nullptr)
495     Вызывает GWarn->BeginSlowTask(LOCTEXT("OnDrop_LoadPackage", "Fully Loading Package For Drop"), true, false)
497     Записывает в Object значение LoadObject<UObject>(nullptr, *AssetPath)
499     Вызывает GWarn->EndSlowTask()
502   Если (const UClass* Class = Cast<UClass>(Object))
504     Если (ClassFilter->IsClassAllowed(ClassViewerOptions, Class, ClassFilterFuncs.ToSharedRef()))
507       Вызывает SendToObjects(Class->GetPathName())
510   Иначе
510     Если (const UBlueprint* Blueprint = Cast<UBlueprint>(Object))
512       Если (Blueprint->GeneratedClass)
514         Если (ClassFilter->IsClassAllowed(ClassViewerOptions, Blueprint->GeneratedClass, ClassFilterFuncs.ToSharedRef()))
517           Вызывает SendToObjects(Blueprint->GeneratedClass->GetPathName())
522   Возвращает FReply::Handled()
525 Возвращает FReply::Unhandled()
```

<a id="sym-1082554"></a>

## SPropertyEditorClass::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 29 · function

```
SPropertyEditorClass::SLATE_BEGIN_ARGS(SPropertyEditorClass)
```

AST · строки 29–39

```
30 Инициализирует — : _Font(FAppStyle::GetFontStyle(PropertyEditorConstants::PropertyFontStyle)) , _MetaClass(UObject::StaticClass()) , _RequiredInterface(nullptr) , _AllowAbstract(false) , _IsBlueprintBaseOnly(false) , _AllowNone(true) , _ShowDisplayNames(false) , _InvalidObjectDisplayText("None") , _bIsMultiOptionalSetter(false)
39 Пустое тело функции.
```

<a id="sym-1082555"></a>

## SPropertyEditorClass::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 40 · prototype

```
SPropertyEditorClass::SLATE_ARGUMENT(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1082556"></a>

## SPropertyEditorClass::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 77 · prototype

```
void SPropertyEditorClass::Construct(const FArguments & InArgs,const TSharedPtr<class FPropertyEditor> & InPropertyEditor=nullptr)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082543)

<a id="sym-1082557"></a>

## SPropertyEditorClass::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 79 · prototype

```
void SPropertyEditorClass::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082540)

<a id="sym-1082558"></a>

## SPropertyEditorClass::SendToObjects

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 82 · prototype

```
void SPropertyEditorClass::SendToObjects(const FString & NewValue)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082549)

<a id="sym-1082559"></a>

## SPropertyEditorClass::OnDragEnter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 84 · prototype

```
void SPropertyEditorClass::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082551)

<a id="sym-1082560"></a>

## SPropertyEditorClass::OnDragLeave

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 85 · prototype

```
void SPropertyEditorClass::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082552)

<a id="sym-1082561"></a>

## SPropertyEditorClass::OnDrop

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 86 · prototype

```
FReply SPropertyEditorClass::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082553)

<a id="sym-1082562"></a>

## SPropertyEditorClass::ConstructClassViewer

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 88 · prototype

```
TSharedRef<SWidget> SPropertyEditorClass::ConstructClassViewer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1082563"></a>

## SPropertyEditorClass::GenerateClassPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 95 · prototype

```
TSharedRef<SWidget> SPropertyEditorClass::GenerateClassPicker()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082547)

Комментарий исходника

```
Generates a class picker with a filter to show only classes allowed to be selected. 

@return The Class Picker widget.
```

<a id="sym-1082564"></a>

## SPropertyEditorClass::OnClassPicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 102 · prototype

```
void SPropertyEditorClass::OnClassPicked(UClass * InClass)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082548)

Комментарий исходника

```
Callback function from the Class Picker for when a Class is picked.

@param InClass			The class picked in the Class Picker
```

<a id="sym-1082565"></a>

## SPropertyEditorClass::GetDisplayValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 107 · prototype

```
FText SPropertyEditorClass::GetDisplayValueAsString() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082545)

Комментарий исходника

```
Gets the active display value as a string
```

<a id="sym-1082566"></a>

## SPropertyEditorClass::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 109 · prototype

```
bool SPropertyEditorClass::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082542)

<a id="sym-1082567"></a>

## SPropertyEditorClass::CreateClassFilter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorClass.h, строка 161 · prototype

```
void SPropertyEditorClass::CreateClassFilter(const TArray<TSharedRef<IClassViewerFilter>> & InClassFilters)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082546)

<a id="sym-1082568"></a>

## SPropertyEditorColor::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.cpp, строка 13 · function

```
void SPropertyEditorColor::Construct(const FArguments & InArgs,const TSharedRef<FPropertyEditor> & InPropertyEditor,const TSharedRef<IPropertyUtilities> & InPropertyUtilities)
```

AST · строки 13–37

```
15 Записывает в PropertyEditor значение InPropertyEditor
16 Записывает в PropertyUtilities значение InPropertyUtilities
19 Записывает в bIgnoreAlpha значение ShouldDisplayIgnoreAlpha()
21 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ ConstructColorBlock() ] + SHorizontalBox::Slot() .FillWidth(1) [ ConstructAlphaColorBlock() ] ]
36 Вызывает SetEnabled( TAttribute<bool>( this, &SPropertyEditorColor::CanEdit ) )
```

<a id="sym-1082569"></a>

## SPropertyEditorColor::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.cpp, строка 39 · function

```
bool SPropertyEditorColor::Supports(const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

AST · строки 39–43

```
41 Объявляет — const FProperty* NodeProperty = InPropertyEditor->GetProperty();
42 Возвращает ( CastField<const FStructProperty>(NodeProperty) && (CastField<const FStructProperty>(NodeProperty)->Struct->GetFName()==NAME_Color || CastField<const FStructProperty>(NodeProperty)->Struct->GetFName()==NAME_LinearColor) )
```

<a id="sym-1082570"></a>

## SPropertyEditorColor::ConstructColorBlock

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.cpp, строка 45 · function

```
TSharedRef<SColorBlock> SPropertyEditorColor::ConstructColorBlock()
```

AST · строки 45–55

```
47 Возвращает SNew( SColorBlock ) .Color( this, &SPropertyEditorColor::OnGetColor ) .ShowBackgroundForAlpha(true) .AlphaDisplayMode(bIgnoreAlpha ? EColorBlockAlphaDisplayMode::Ignore : EColorBlockAlphaDisplayMode::Combined) .OnMouseButtonDown( this, &SPropertyEditorColor::ColorBlock_OnMouseButtonDown ) .Size( FVector2D( 120.0f, 20.0f ) ) .CornerRadius(FVector4(4.0f,4.0f,4.0f,4.0f))
```

<a id="sym-1082571"></a>

## SPropertyEditorColor::ConstructAlphaColorBlock

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.cpp, строка 57 · function

```
TSharedRef<SColorBlock> SPropertyEditorColor::ConstructAlphaColorBlock()
```

AST · строки 57–68

```
60 Возвращает SNew( SColorBlock ) .Color( this, &SPropertyEditorColor::OnGetColor ) .ShowBackgroundForAlpha(false) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .Visibility( this, &SPropertyEditorColor::GetVisibilityForOpaqueDisplay ) .OnMouseButtonDown( this, &SPropertyEditorColor::ColorBlock_OnMouseButtonDown ) .Size( FVector2D( 120.0f, 20.0f ) ) .CornerRadius(FVector4(4.0f,4.0f,4.0f,4.0f))
```

<a id="sym-1082572"></a>

## SPropertyEditorColor::ShouldDisplayIgnoreAlpha

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.cpp, строка 70 · function

```
bool SPropertyEditorColor::ShouldDisplayIgnoreAlpha() const
```

AST · строки 70–80

```
75 Объявляет — const FStructProperty* NodeStructProperty = CastField<const FStructProperty>( PropertyEditor->GetProperty() );
76 Вызывает check(NodeStructProperty)
78 Возвращает NodeStructProperty->GetOwnerClass() && ( NodeStructProperty->GetOwnerClass()->IsChildOf(ULightComponent::StaticClass()) || NodeStructProperty->GetOwnerClass()->IsChildOf(UMaterialExpressionConstant3Vector::StaticClass()))
```

<a id="sym-1082573"></a>

## SPropertyEditorColor::GetVisibilityForOpaqueDisplay

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.cpp, строка 82 · function

```
EVisibility SPropertyEditorColor::GetVisibilityForOpaqueDisplay() const
```

AST · строки 82–103

```
88 Объявляет — EVisibility OpaqueDisplayVisibility = EVisibility::Collapsed;
89 Если ( !bIgnoreAlpha )
91   Объявляет — const bool bColorIsAlreadyOpaque = (OnGetColor().A == 1.0);
92   Если (bColorIsAlreadyOpaque)
94     Записывает в OpaqueDisplayVisibility значение EVisibility::Collapsed
96   Иначе
98     Записывает в OpaqueDisplayVisibility значение EVisibility::Visible
102 Возвращает OpaqueDisplayVisibility
```

<a id="sym-1082574"></a>

## SPropertyEditorColor::ColorBlock_OnMouseButtonDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.cpp, строка 105 · function

```
FReply SPropertyEditorColor::ColorBlock_OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 105–122

```
107 Если ( MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton )
109   Возвращает FReply::Unhandled()
112 Объявляет — const FProperty* Property = PropertyEditor->GetProperty();
113 Вызывает check(Property)
115 Объявляет — bool bRefreshOnlyOnOk = Property->GetOwnerClass() && Property->GetOwnerClass()->IsChildOf(UMaterialExpressionConstant3Vector::StaticClass());
117 Объявляет — const bool bUseAlpha = !(Property->GetOwnerClass() && (Property->GetOwnerClass()->IsChildOf(ULightComponent::StaticClass()) || bRefreshOnlyOnOk));
119 Вызывает CreateColorPickerWindow(PropertyEditor.ToSharedRef(), bUseAlpha, bRefreshOnlyOnOk)
121 Возвращает FReply::Handled()
```

<a id="sym-1082575"></a>

## SPropertyEditorColor::OnGetColor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.cpp, строка 124 · function

```
FLinearColor SPropertyEditorColor::OnGetColor() const
```

AST · строки 124–153

```
126 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = PropertyEditor->GetPropertyNode();
127 Объявляет — const FProperty* Property = PropertyEditor->GetProperty();
128 Вызывает check(Property)
130 Объявляет — FLinearColor Color = FLinearColor::Black;
132 Объявляет — FReadAddressList ReadAddresses;
133 Вызывает PropertyNode->GetReadAddress( false, ReadAddresses, false )
135 Если ( ReadAddresses.Num() )
137   Объявляет — const uint8* Addr = ReadAddresses.GetAddress(0);
138   Если ( Addr )
140     Если ( CastField<const FStructProperty>(Property)->Struct->GetFName() == NAME_Color )
142       Записывает в Color значение (*(FColor*)Addr).ReinterpretAsLinear()
144     Иначе
146       Вызывает check( CastField<const FStructProperty>(Property)->Struct->GetFName() == NAME_LinearColor )
147       Записывает в Color значение *(FLinearColor*)Addr
152 Возвращает Color
```

<a id="sym-1082576"></a>

## SPropertyEditorColor::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.cpp, строка 155 · function

```
void SPropertyEditorColor::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & InPropertyEditor,bool bUseAlpha,bool bOnlyRefreshOnOk)
```

AST · строки 155–210

```
157 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = InPropertyEditor->GetPropertyNode();
159 Объявляет — FProperty* Property = PropertyNode->GetProperty();
160 Вызывает check(Property)
162 Объявляет — FReadAddressList ReadAddresses;
163 Вызывает PropertyNode->GetReadAddress( false, ReadAddresses, false )
165 Объявляет — FLinearColor InitialColor = FLinearColor(ForceInit);
166 Если ( ReadAddresses.Num() )
168   Вызывает OriginalColors.Empty( ReadAddresses.Num() )
169   Вызывает OriginalColors.AddUninitialized( ReadAddresses.Num() )
171   Объявляет — bool bClampValue = false;
173   Цикл — for( int32 AddrIndex = 0; AddrIndex < ReadAddresses.Num(); ++AddrIndex )
176     Объявляет — const uint8* Addr = ReadAddresses.GetAddress(AddrIndex);
177     Если ( Addr )
179       Если ( CastField<FStructProperty>(Property)->Struct->GetFName() == NAME_Color )
181         Записывает в OriginalColors[AddrIndex] значение ((FColor*)Addr)->ReinterpretAsLinear()
182         Записывает в bClampValue значение true
184       Иначе
186         Вызывает check( CastField<FStructProperty>(Property)->Struct->GetFName() == NAME_LinearColor )
187         Записывает в OriginalColors[AddrIndex] значение *(FLinearColor*)Addr
193   Записывает в InitialColor значение OriginalColors[0]
195   Объявляет — FColorPickerArgs PickerArgs;
196   Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение true
197   Записывает в PickerArgs.ParentWidget значение AsShared()
198   Записывает в PickerArgs.bUseAlpha значение bUseAlpha
199   Записывает в PickerArgs.bOnlyRefreshOnOk значение bOnlyRefreshOnOk
200   Записывает в PickerArgs.bClampValue значение bClampValue
201   Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create( TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma) )
202   Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP( this, &SPropertyEditorColor::SetColor)
203   Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP( this, &SPropertyEditorColor::OnColorPickerCancelled )
204   Записывает в PickerArgs.InitialColor значение InitialColor
206   Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-1082577"></a>

## SPropertyEditorColor::SetColor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.cpp, строка 212 · function

```
void SPropertyEditorColor::SetColor(FLinearColor NewColor)
```

AST · строки 212–249

```
214 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = PropertyEditor->GetPropertyNode();
216 Объявляет — FProperty* Property = PropertyNode->GetProperty();
217 Вызывает check(Property)
219 Объявляет — FReadAddressList ReadAddresses;
220 Вызывает PropertyNode->GetReadAddress( false, ReadAddresses, false )
222 Если ( ReadAddresses.Num() )
224   Вызывает GEditor->BeginTransaction( NSLOCTEXT("UnrealEd", "SetColorProperty", "Set Color Property") )
226   Вызывает PropertyNode->NotifyPreChange(Property, PropertyUtilities->GetNotifyHook())
227   Цикл — for( int32 AddrIndex = 0; AddrIndex < ReadAddresses.Num(); ++AddrIndex )
229     Объявляет — const uint8* Addr = ReadAddresses.GetAddress(AddrIndex);
230     Если ( Addr )
232       Если ( CastField<FStructProperty>(Property)->Struct->GetFName() == NAME_Color )
234         Записывает в *(FColor*)Addr значение NewColor.ToFColor(false)
236       Иначе
238         Вызывает check( CastField<FStructProperty>(Property)->Struct->GetFName() == NAME_LinearColor )
239         Записывает в *(FLinearColor*)Addr значение NewColor
244   Объявляет — FPropertyChangedEvent ChangeEvent(Property, EPropertyChangeType::ValueSet);
245   Вызывает PropertyNode->NotifyPostChange( ChangeEvent, PropertyUtilities->GetNotifyHook() )
247   Вызывает GEditor->EndTransaction()
```

<a id="sym-1082578"></a>

## SPropertyEditorColor::OnColorPickerCancelled

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.cpp, строка 251 · function

```
void SPropertyEditorColor::OnColorPickerCancelled(FLinearColor OriginalColor)
```

AST · строки 251–288

```
253 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = PropertyEditor->GetPropertyNode();
255 Объявляет — FProperty* Property = PropertyNode->GetProperty();
256 Вызывает check(Property)
258 Объявляет — FReadAddressList ReadAddresses;
259 Вызывает PropertyNode->GetReadAddress( false, ReadAddresses, false )
261 Если ( ReadAddresses.Num() )
263   Вызывает check( OriginalColors.Num() == ReadAddresses.Num() )
264   Вызывает PropertyNode->NotifyPreChange(Property, PropertyUtilities->GetNotifyHook())
266   Цикл — for( int32 AddrIndex = 0; AddrIndex < ReadAddresses.Num(); ++AddrIndex )
268     Объявляет — const uint8* Addr = ReadAddresses.GetAddress(AddrIndex);
269     Если ( Addr )
271       Если ( CastField<FStructProperty>(Property)->Struct->GetFName() == NAME_Color )
273         Записывает в *(FColor*)Addr значение OriginalColors[AddrIndex].ToFColor(false)
275       Иначе
277         Вызывает check( CastField<FStructProperty>(Property)->Struct->GetFName() == NAME_LinearColor )
278         Записывает в *(FLinearColor*)Addr значение OriginalColors[AddrIndex]
283   Объявляет — FPropertyChangedEvent ChangeEvent(Property, EPropertyChangeType::ValueSet);
284   Вызывает PropertyNode->NotifyPostChange( ChangeEvent, PropertyUtilities->GetNotifyHook() )
287 Вызывает OriginalColors.Empty()
```

<a id="sym-1082579"></a>

## SPropertyEditorColor::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.cpp, строка 290 · function

```
bool SPropertyEditorColor::CanEdit() const
```

AST · строки 290–293

```
292 Возвращает PropertyEditor.IsValid() ? !PropertyEditor->IsEditConst() : true
```

<a id="sym-1082580"></a>

## SPropertyEditorColor::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 18 · function

```
SPropertyEditorColor::SLATE_BEGIN_ARGS(SPropertyEditorColor)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1082581"></a>

## SPropertyEditorColor::SLATE_END_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 19 · prototype

```
SPropertyEditorColor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1082582"></a>

## SPropertyEditorColor::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 23 · prototype

```
void SPropertyEditorColor::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor,const TSharedRef<class IPropertyUtilities> & InPropertyUtilities)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082568)

<a id="sym-1082583"></a>

## SPropertyEditorColor::ConstructColorBlock

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 28 · prototype

```
TSharedRef<SColorBlock> SPropertyEditorColor::ConstructColorBlock()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082570)

Комментарий исходника

```
@return A newly constructed SColorBlock
```

<a id="sym-1082584"></a>

## SPropertyEditorColor::ConstructAlphaColorBlock

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 31 · prototype

```
TSharedRef<SColorBlock> SPropertyEditorColor::ConstructAlphaColorBlock()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082571)

Комментарий исходника

```
@return A newly constructed SColorBlock setup specifically for handling alpha
```

<a id="sym-1082585"></a>

## SPropertyEditorColor::ShouldDisplayIgnoreAlpha

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 39 · prototype

```
bool SPropertyEditorColor::ShouldDisplayIgnoreAlpha() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082572)

Комментарий исходника

```
ShouldDisplayIgnoreAlpha determines whether or not to ignore the alpha value and just display the color as fully
opaque (such as when associated with lights, for example).

@return Whether to display the color as completely opaque regardless of its alpha value.
```

<a id="sym-1082586"></a>

## SPropertyEditorColor::OnGetColor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 42 · prototype

```
FLinearColor SPropertyEditorColor::OnGetColor() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082575)

Комментарий исходника

```
@return Gets the color for the color block to use for its TAttribute
```

<a id="sym-1082587"></a>

## SPropertyEditorColor::ColorBlock_OnMouseButtonDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 53 · prototype

```
FReply SPropertyEditorColor::ColorBlock_OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082574)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was pressed within it. This event is bubbled.
The color block will spawn a new color picker and destroy the old one if applicable.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event

@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1082588"></a>

## SPropertyEditorColor::GetVisibilityForOpaqueDisplay

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 63 · prototype

```
EVisibility SPropertyEditorColor::GetVisibilityForOpaqueDisplay() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082573)

Комментарий исходника

```
If the color has a non-opaque alpha, we want to display half of the box as opaque so you can always see
the color even if it's mostly/entirely transparent.  But if the color is rendered as completely opaque,
we might as well collapse the extra opaque display rather than drawing two separate boxes.

@return Whether the always-opaque part of the display is visible or collapsed (the latter is if the main
part of the display is already being rendered as opaque).
```

<a id="sym-1082589"></a>

## SPropertyEditorColor::CreateColorPickerWindow

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 65 · prototype

```
void SPropertyEditorColor::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha,bool bOnlyRefreshOnOk=false)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082576)

<a id="sym-1082590"></a>

## SPropertyEditorColor::SetColor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 67 · prototype

```
void SPropertyEditorColor::SetColor(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082577)

<a id="sym-1082591"></a>

## SPropertyEditorColor::OnColorPickerCancelled

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 72 · prototype

```
void SPropertyEditorColor::OnColorPickerCancelled(FLinearColor OriginalColor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082578)

Комментарий исходника

```
Called when the color picker is cancelled
```

<a id="sym-1082592"></a>

## SPropertyEditorColor::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorColor.h, строка 75 · prototype

```
bool SPropertyEditorColor::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082579)

Комментарий исходника

```
@return True if the property can be edited
```

<a id="sym-1082593"></a>

## SPropertyEditorCombo::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 12 · function

```
void SPropertyEditorCombo::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 12–16

```
14 Записывает в OutMinDesiredWidth значение 125.0f
15 Записывает в OutMaxDesiredWidth значение 400.0f
```

<a id="sym-1082594"></a>

## SPropertyEditorCombo::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 18 · function

```
bool SPropertyEditorCombo::Supports(const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 18–35

```
20 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = InPropertyEditor->GetPropertyNode();
21 Объявляет — const FProperty* Property = InPropertyEditor->GetProperty();
22 Объявляет — int32 ArrayIndex = PropertyNode->GetArrayIndex();
24 Если ( ((Property->IsA(FByteProperty::StaticClass()) && CastField<const FByteProperty>(Property)->Enum) || Property->IsA(FEnumProperty::StaticClass()) || (Property->IsA(FStrProperty::StaticClass()) && Property->HasMetaData(TEXT("Enum"))) || !PropertyEditorHelpers::GetPropertyOptionsMetaDataKey(Property).IsNone() ) && ( ( ArrayIndex == -1 && Property->ArrayDim == 1 ) || ( ArrayIndex > -1 && Property->ArrayDim > 0 ) ) )
31   Возвращает true
34 Возвращает false
```

<a id="sym-1082595"></a>

## SPropertyEditorCombo::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 37 · function

```
void SPropertyEditorCombo::Construct(const FArguments & InArgs,const TSharedPtr<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 37–125

```
39 Записывает в PropertyEditor значение InPropertyEditor
40 Записывает в ComboArgs значение InArgs._ComboArgs
42 Объявляет — bool bSegmentedDisplay = false;
43 Если (PropertyEditor.IsValid())
45   Записывает в ComboArgs.PropertyHandle значение PropertyEditor->GetPropertyHandle()
46   Если (ComboArgs.PropertyHandle.IsValid())
48     Вызывает ComboArgs.PropertyHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateSP(this, &SPropertyEditorCombo::OnResetToDefault))
49     Записывает в bSegmentedDisplay значение ComboArgs.PropertyHandle->GetBoolMetaData(TEXT("SegmentedDisplay"))
53 Вызывает ensureMsgf(ComboArgs.PropertyHandle.IsValid() || (ComboArgs.OnGetStrings.IsBound() && ComboArgs.OnGetValue.IsBound() && ComboArgs.OnValueSelected.IsBound()), TEXT("Either PropertyEditor or ComboArgs.PropertyHandle must be set!"))
55 Объявляет — TArray<TSharedPtr<FString>> ComboItems;
56 Объявляет — TArray<bool> Restrictions;
57 Объявляет — TArray<TSharedPtr<SToolTip>> RichToolTips;
59 Если (!ComboArgs.Font.HasValidFont())
61   Записывает в ComboArgs.Font значение FAppStyle::GetFontStyle(PropertyEditorConstants::PropertyFontStyle)
64 Вызывает GenerateComboBoxStrings(ComboItems, RichToolTips, Restrictions)
66 Если (bSegmentedDisplay)
68   Записывает в ParameterTextStyle значение FTextBlockStyle(FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText")) .SetFont(ComboArgs.Font)
71   Вызывает SAssignNew(SegmentControl, SSegmentedControl<FString>) .UniformPadding(FMargin(10, 5)) .TextStyle(&ParameterTextStyle) .Value(this, &SPropertyEditorCombo::GetDisplayValueAsString) .OnValueChanged(this, &SPropertyEditorCombo::OnSegmentedControlSelectionChanged)
77   Цикл — for (int ItemIndex = 0; ItemIndex < ComboItems.Num(); ItemIndex++)
79     Объявляет — const FString& ComboItem = *ComboItems[ItemIndex];
80     Объявляет — SSegmentedControl<FString>::FScopedWidgetSlotArguments Slot = SegmentControl->AddSlot(ComboItem);
82     Объявляет — FText DisplayName = FText::FromString(ComboItem);
83     Объявляет — FText TooltipText = DisplayName;
84     Если (RichToolTips.IsValidIndex(ItemIndex) && !RichToolTips[ItemIndex]->IsEmpty())
86       Вызывает Slot.ToolTipWidget(RichToolTips[ItemIndex])
88     Иначе
90       Вызывает Slot.ToolTip(DisplayName)
93     Вызывает Slot .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(DisplayName)
99   Операция — ChildSlot [ SegmentControl.ToSharedRef() ]
104 Иначе
106   Вызывает SAssignNew(ComboBox, SPropertyComboBox) .Font( ComboArgs.Font ) .RichToolTipList( RichToolTips ) .ComboItemList( ComboItems ) .RestrictedList( Restrictions ) .OnSelectionChanged( this, &SPropertyEditorCombo::OnComboSelectionChanged ) .OnComboBoxOpening( this, &SPropertyEditorCombo::OnComboOpening ) .VisibleText( this, &SPropertyEditorCombo::GetDisplayValueAsString ) .ToolTipText( this, &SPropertyEditorCombo::GetValueToolTip ) .ShowSearchForItemCount( ComboArgs.ShowSearchForItemCount )
117   Операция — ChildSlot [ ComboBox.ToSharedRef() ]
123 Вызывает SetEnabled( TAttribute<bool>( this, &SPropertyEditorCombo::CanEdit ) )
124 Вызывает SetToolTipText( TAttribute<FText>( this, &SPropertyEditorCombo::GetValueToolTip) )
```

<a id="sym-1082596"></a>

## SPropertyEditorCombo::GetDisplayValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 127 · function

```
FString SPropertyEditorCombo::GetDisplayValueAsString() const
```

AST · строки 127–165

```
129 Если (ComboArgs.OnGetValue.IsBound())
131   Возвращает ComboArgs.OnGetValue.Execute()
133 Иначе
133   Если (bUsesAlternateDisplayValues)
136     Объявляет — FString RawValueString;
137     Вызывает ComboArgs.PropertyHandle->GetValueAsFormattedString(RawValueString, PPF_None)
139     Если (const FString* AlternateDisplayValuePtr = InternalValueToAlternateDisplayValue.Find(RawValueString))
141       Возвращает *AlternateDisplayValuePtr
145     Если (PropertyEditor.IsValid())
147       Возвращает PropertyEditor->GetValueAsDisplayString()
150     Объявляет — FString ValueString;
151     Вызывает ComboArgs.PropertyHandle->GetValueAsDisplayString(ValueString)
152     Возвращает ValueString
154   Иначе
156     Если (PropertyEditor.IsValid())
158       Возвращает PropertyEditor->GetValueAsString()
161     Объявляет — FString ValueString;
162     Вызывает ComboArgs.PropertyHandle->GetValueAsFormattedString(ValueString)
163     Возвращает ValueString
```

<a id="sym-1082597"></a>

## SPropertyEditorCombo::GetValueToolTip

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 167 · function

```
FText SPropertyEditorCombo::GetValueToolTip() const
```

AST · строки 167–186

```
169 Если (bUsesAlternateDisplayValues)
171   Объявляет — FString RawValueString;
172   Вызывает ComboArgs.PropertyHandle->GetValueAsFormattedString(RawValueString, PPF_None)
174   Если (const FString* AlternateDisplayValuePtr = InternalValueToAlternateDisplayValue.Find(RawValueString))
176     Возвращает FText::AsCultureInvariant(*AlternateDisplayValuePtr)
180 Если (PropertyEditor.IsValid())
182   Возвращает PropertyEditor->GetValueAsText()
185 Возвращает FText()
```

<a id="sym-1082598"></a>

## SPropertyEditorCombo::GenerateComboBoxStrings

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 188 · function

```
void SPropertyEditorCombo::GenerateComboBoxStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<SToolTip>> & RichToolTips,TArray<bool> & OutRestrictedItems)
```

AST · строки 188–307

```
190 Если (ComboArgs.OnGetStrings.IsBound())
192   Вызывает ComboArgs.OnGetStrings.Execute(OutComboBoxStrings, RichToolTips, OutRestrictedItems)
193   Завершает вызов без значения
196 Объявляет — TArray<FString> ValueStrings;
197 Объявляет — TArray<FText> BasicTooltips;
198 Объявляет — TArray<FText> DisplayNames;
200 Записывает в bUsesAlternateDisplayValues значение ComboArgs.PropertyHandle->GeneratePossibleValues(ValueStrings, BasicTooltips, OutRestrictedItems, &DisplayNames)
203 Вызывает AlternateDisplayValueToInternalValue.Reset()
204 Вызывает InternalValueToAlternateDisplayValue.Reset()
205 Если (const FProperty* Property = ComboArgs.PropertyHandle->GetProperty(); bUsesAlternateDisplayValues)
208   Если (ensureMsgf(ValueStrings.Num() == DisplayNames.Num(), TEXT("Mismatched Value and DisplayNames Array")))
210     Вызывает AlternateDisplayValueToInternalValue.Reserve(ValueStrings.Num())
211     Вызывает InternalValueToAlternateDisplayValue.Reserve(ValueStrings.Num())
212     Цикл — for (int32 Index = 0, End = ValueStrings.Num(); Index < End; ++Index)
214       Вызывает AlternateDisplayValueToInternalValue.Emplace(DisplayNames[Index].ToString(), ValueStrings[Index])
215       Вызывает InternalValueToAlternateDisplayValue.Emplace(ValueStrings[Index], DisplayNames[Index].ToString())
217     Вызывает Algo::Transform(DisplayNames, OutComboBoxStrings, [](const FText& Str) { return MakeShared<FString>(Str.ToString()); })
219   Иначе
221     Записывает в bUsesAlternateDisplayValues значение false
222     Вызывает Algo::Transform(ValueStrings, OutComboBoxStrings, [](const FString& Str) { return MakeShared<FString>(Str); })
225 Иначе
227   Вызывает Algo::Transform(ValueStrings, OutComboBoxStrings, [](const FString& Str) { return MakeShared<FString>(Str); })
233 Если (ComboBox)
235   Если (const TSharedPtr<FString>& SelectedItem = ComboBox->GetSelectedItem())
237     Перебор — for (TSharedPtr<FString>& Item : OutComboBoxStrings)
239       Если (Item)
241         Если (*SelectedItem.Get() == *Item.Get())
243           Записывает в Item значение SelectedItem
244           Выходит из ближайшего цикла или switch — break;
252 Если (ComboArgs.PropertyHandle.IsValid())
254   Если (const FProperty* Property = ComboArgs.PropertyHandle->GetProperty())
256     Объявляет — UEnum* Enum = nullptr;
258     Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
260       Записывает в Enum значение ByteProperty->Enum
262     Иначе
262       Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
264         Записывает в Enum значение EnumProperty->GetEnum()
267     Если (Enum)
269       Объявляет — TArray<FName> ValidPropertyEnums = PropertyEditorHelpers::GetValidEnumsFromPropertyOverride(Property, Enum);
270       Объявляет — TArray<FName> InvalidPropertyEnums = PropertyEditorHelpers::GetInvalidEnumsFromPropertyOverride(Property, Enum);
273       Объявляет — FString DocLink = PropertyEditorHelpers::GetEnumDocumentationLink(Property);
275       Цикл — for(int32 EnumIdx = 0; EnumIdx < Enum->NumEnums() - 1; ++EnumIdx)
277         Объявляет — FString Excerpt = Enum->GetNameStringByIndex(EnumIdx);
279         Объявляет — bool bShouldBeHidden = Enum->HasMetaData(TEXT("Hidden"), EnumIdx) || Enum->HasMetaData(TEXT("Spacer"), EnumIdx);
280         Если (!bShouldBeHidden)
282           Если (ValidPropertyEnums.Num() > 0)
284             Записывает в bShouldBeHidden значение ValidPropertyEnums.Find(Enum->GetNameByIndex(EnumIdx)) == INDEX_NONE
288           Если (InvalidPropertyEnums.Num() > 0)
290             Записывает в bShouldBeHidden значение InvalidPropertyEnums.Find(Enum->GetNameByIndex(EnumIdx)) != INDEX_NONE
294         Если (!bShouldBeHidden)
296           Записывает в bShouldBeHidden значение ComboArgs.PropertyHandle->IsHidden(Excerpt)
299         Если (!bShouldBeHidden)
301           Вызывает RichToolTips.Add(IDocumentation::Get()->CreateToolTip(MoveTemp(BasicTooltips[EnumIdx]), nullptr, DocLink, MoveTemp(Excerpt)))
```

<a id="sym-1082599"></a>

## SPropertyEditorCombo::GenerateComboBoxStrings::__anon5e7477fa0102

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 217 · function

```
SPropertyEditorCombo::GenerateComboBoxStrings::__anon5e7477fa0102(const FText& Str)
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — []
217 Возвращает MakeShared<FString>(Str.ToString())
```

<a id="sym-1082600"></a>

## SPropertyEditorCombo::GenerateComboBoxStrings::__anon5e7477fa0202

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 222 · function

```
SPropertyEditorCombo::GenerateComboBoxStrings::__anon5e7477fa0202(const FString& Str)
```

Лямбда AST · строки 222–222

```
222 Захват лямбды — []
222 Возвращает MakeShared<FString>(Str)
```

<a id="sym-1082601"></a>

## SPropertyEditorCombo::GenerateComboBoxStrings::__anon5e7477fa0302

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 227 · function

```
SPropertyEditorCombo::GenerateComboBoxStrings::__anon5e7477fa0302(const FString& Str)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — []
227 Возвращает MakeShared<FString>(Str)
```

<a id="sym-1082602"></a>

## SPropertyEditorCombo::OnComboSelectionChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 309 · function

```
void SPropertyEditorCombo::OnComboSelectionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 309–315

```
311 Если ( NewValue.IsValid() )
313   Вызывает SendToObjects( *NewValue )
```

<a id="sym-1082603"></a>

## SPropertyEditorCombo::OnSegmentedControlSelectionChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 317 · function

```
void SPropertyEditorCombo::OnSegmentedControlSelectionChanged(FString NewValue)
```

Передаёт управление SendToObjects с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает SendToObjects(NewValue)
```

<a id="sym-1082604"></a>

## SPropertyEditorCombo::OnResetToDefault

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 322 · function

```
void SPropertyEditorCombo::OnResetToDefault()
```

AST · строки 322–333

```
324 Объявляет — FString CurrentDisplayValue = GetDisplayValueAsString();
325 Если (ComboBox)
327   Вызывает ComboBox->SetSelectedItem(CurrentDisplayValue)
329 Если (SegmentControl)
331   Вызывает SegmentControl->SetValue(CurrentDisplayValue)
```

<a id="sym-1082605"></a>

## SPropertyEditorCombo::OnComboOpening

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 335 · function

```
void SPropertyEditorCombo::OnComboOpening()
```

AST · строки 335–348

```
337 Объявляет — TArray<TSharedPtr<FString>> ComboItems;
338 Объявляет — TArray<TSharedPtr<SToolTip>> RichToolTips;
339 Объявляет — TArray<bool> Restrictions;
340 Вызывает GenerateComboBoxStrings(ComboItems, RichToolTips, Restrictions)
342 Вызывает ComboBox->SetItemList(ComboItems, RichToolTips, Restrictions)
346 Объявляет — FString CurrentDisplayValue = GetDisplayValueAsString();
347 Вызывает ComboBox->SetSelectedItem(CurrentDisplayValue)
```

<a id="sym-1082606"></a>

## SPropertyEditorCombo::SendToObjects

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 350 · function

```
void SPropertyEditorCombo::SendToObjects(const FString & NewValue)
```

AST · строки 350–371

```
352 Объявляет — FString Value = NewValue;
353 Если (ComboArgs.OnValueSelected.IsBound())
355   Вызывает ComboArgs.OnValueSelected.Execute(NewValue)
357 Иначе
357   Если (ComboArgs.PropertyHandle.IsValid())
359     Объявляет — FProperty* Property = ComboArgs.PropertyHandle->GetProperty();
361     Если (bUsesAlternateDisplayValues)
363       Если (const FString* InternalValuePtr = AlternateDisplayValueToInternalValue.Find(Value))
365         Записывает в Value значение *InternalValuePtr
369     Вызывает ComboArgs.PropertyHandle->SetValueFromFormattedString(Value)
```

<a id="sym-1082607"></a>

## SPropertyEditorCombo::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.cpp, строка 373 · function

```
bool SPropertyEditorCombo::CanEdit() const
```

AST · строки 373–380

```
375 Если (ComboArgs.PropertyHandle.IsValid())
377   Возвращает ComboArgs.PropertyHandle->IsEditable()
379 Возвращает true
```

<a id="sym-1082608"></a>

## SPropertyEditorCombo::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 20 · function

```
SPropertyEditorCombo::SLATE_BEGIN_ARGS(SPropertyEditorCombo)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-1082609"></a>

## SPropertyEditorCombo::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 22 · prototype

```
SPropertyEditorCombo::SLATE_ARGUMENT(FPropertyComboBoxArgs,ComboArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1082610"></a>

## SPropertyEditorCombo::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 28 · prototype

```
void SPropertyEditorCombo::Construct(const FArguments & InArgs,const TSharedPtr<class FPropertyEditor> & InPropertyEditor=nullptr)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082595)

Комментарий исходника

```
Constructs widget, if InPropertyEditor is null then PropertyHandle must be set
```

<a id="sym-1082611"></a>

## SPropertyEditorCombo::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 30 · prototype

```
void SPropertyEditorCombo::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082593)

<a id="sym-1082612"></a>

## SPropertyEditorCombo::GenerateComboBoxStrings

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 32 · prototype

```
void SPropertyEditorCombo::GenerateComboBoxStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<class SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082598)

<a id="sym-1082613"></a>

## SPropertyEditorCombo::OnComboSelectionChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 33 · prototype

```
void SPropertyEditorCombo::OnComboSelectionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082602)

<a id="sym-1082614"></a>

## SPropertyEditorCombo::OnSegmentedControlSelectionChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 34 · prototype

```
void SPropertyEditorCombo::OnSegmentedControlSelectionChanged(FString NewValue)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082603)

<a id="sym-1082615"></a>

## SPropertyEditorCombo::OnResetToDefault

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 35 · prototype

```
void SPropertyEditorCombo::OnResetToDefault()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082604)

<a id="sym-1082616"></a>

## SPropertyEditorCombo::OnComboOpening

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 36 · prototype

```
void SPropertyEditorCombo::OnComboOpening()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082605)

<a id="sym-1082617"></a>

## SPropertyEditorCombo::SendToObjects

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 38 · prototype

```
void SPropertyEditorCombo::SendToObjects(const FString & NewValue)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082606)

<a id="sym-1082618"></a>

## SPropertyEditorCombo::GetDisplayValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 43 · prototype

```
FString SPropertyEditorCombo::GetDisplayValueAsString() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082596)

Комментарий исходника

```
Gets the active display value as a string
```

<a id="sym-1082619"></a>

## SPropertyEditorCombo::GetValueToolTip

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 48 · prototype

```
FText SPropertyEditorCombo::GetValueToolTip() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082597)

Комментарий исходника

```
Get the active display value tooltip.
```

<a id="sym-1082620"></a>

## SPropertyEditorCombo::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorCombo.h, строка 51 · prototype

```
bool SPropertyEditorCombo::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082607)

Комментарий исходника

```
@return True if the property can be edited
```

<a id="sym-1082621"></a>

## SPropertyEditorDateTime::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorDateTime.cpp, строка 19 · function

```
void SPropertyEditorDateTime::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 19–41

```
21 Записывает в PropertyEditor значение InPropertyEditor
23 Операция — ChildSlot [ SAssignNew( PrimaryWidget, SEditableTextBox ) .Text( InPropertyEditor, &FPropertyEditor::GetValueAsText ) .Font( InArgs._Font ) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .OnTextCommitted(this, &SPropertyEditorDateTime::HandleTextCommitted) .SelectAllTextOnCommit(true) ]
34 Если ( InPropertyEditor->PropertyIsA( FObjectPropertyBase::StaticClass() ) )
37   Вызывает PrimaryWidget->SetToolTipText( TAttribute<FText>( InPropertyEditor, &FPropertyEditor::GetValueAsText ) )
40 Вызывает SetEnabled(TAttribute<bool>(this, &SPropertyEditorDateTime::CanEdit))
```

<a id="sym-1082622"></a>

## SPropertyEditorDateTime::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorDateTime.cpp, строка 44 · function

```
bool SPropertyEditorDateTime::Supports(const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

AST · строки 44–59

```
46 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = InPropertyEditor->GetPropertyNode();
47 Объявляет — const FProperty* Property = InPropertyEditor->GetProperty();
49 Если (Property->IsA(FStructProperty::StaticClass()))
51   Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(Property);
52   Если (TBaseStructure<FDateTime>::Get() == StructProp->Struct)
54     Возвращает true
58 Возвращает false
```

<a id="sym-1082623"></a>

## SPropertyEditorDateTime::HandleTextCommitted

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorDateTime.cpp, строка 62 · function

```
void SPropertyEditorDateTime::HandleTextCommitted(const FText & NewText,ETextCommit::Type)
```

AST · строки 62–68

```
64 Объявляет — const TSharedRef<FPropertyNode> PropertyNode = PropertyEditor->GetPropertyNode();
65 Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle = PropertyEditor->GetPropertyHandle();
67 Вызывает PropertyHandle->SetValueFromFormattedString(NewText.ToString())
```

<a id="sym-1082624"></a>

## SPropertyEditorDateTime::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorDateTime.cpp, строка 71 · function

```
bool SPropertyEditorDateTime::CanEdit() const
```

AST · строки 71–74

```
73 Возвращает PropertyEditor.IsValid() ? !PropertyEditor->IsEditConst() : true
```

<a id="sym-1082625"></a>

## SPropertyEditorDateTime::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorDateTime.h, строка 20 · function

```
SPropertyEditorDateTime::SLATE_BEGIN_ARGS(SPropertyEditorDateTime)
```

AST · строки 20–22

```
21 Инициализирует — : _Font( FAppStyle::GetFontStyle( PropertyEditorConstants::PropertyFontStyle ) )
22 Пустое тело функции.
```

<a id="sym-1082626"></a>

## SPropertyEditorDateTime::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorDateTime.h, строка 23 · prototype

```
SPropertyEditorDateTime::SLATE_ATTRIBUTE(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1082627"></a>

## SPropertyEditorDateTime::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorDateTime.h, строка 28 · prototype

```
void SPropertyEditorDateTime::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082621)

<a id="sym-1082628"></a>

## SPropertyEditorDateTime::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorDateTime.h, строка 30 · prototype

```
void SPropertyEditorDateTime::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1082629"></a>

## SPropertyEditorDateTime::HandleTextCommitted

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorDateTime.h, строка 34 · prototype

```
void SPropertyEditorDateTime::HandleTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082623)

<a id="sym-1082630"></a>

## SPropertyEditorDateTime::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorDateTime.h, строка 36 · prototype

```
bool SPropertyEditorDateTime::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082624)

<a id="sym-1082631"></a>

## FPropertyEditorInlineClassFilter::IsClassAllowed

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 43 · function

```
bool FPropertyEditorInlineClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 43–51

```
45 Объявляет — auto IsClassChildOf = [InClass](const UClass* FilterClass) { return InClass->IsChildOf(FilterClass); };
50 Возвращает IsClassAllowedHelper(InClass, IsClassChildOf, InFilterFuncs)
```

<a id="sym-1082632"></a>

## FPropertyEditorInlineClassFilter::IsClassAllowed::__anonc9baa70f0102

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 46 · function

```
FPropertyEditorInlineClassFilter::IsClassAllowed::__anonc9baa70f0102(const UClass* FilterClass)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [InClass]
47 Возвращает InClass->IsChildOf(FilterClass)
```

<a id="sym-1082633"></a>

## FPropertyEditorInlineClassFilter::IsUnloadedClassAllowed

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 53 · function

```
bool FPropertyEditorInlineClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InBlueprint,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 53–66

```
55 Объявляет — auto IsClassChildOf = [InBlueprint](const UClass* FilterClass) { if (FilterClass && InBlueprint->GetClassPathName() == FilterClass->GetClassPathName()) { return true; } return InBlueprint->IsChildOf(FilterClass); };
65 Возвращает IsClassAllowedHelper(InBlueprint, IsClassChildOf, InFilterFuncs)
```

<a id="sym-1082634"></a>

## FPropertyEditorInlineClassFilter::IsUnloadedClassAllowed::__anonc9baa70f0202

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 56 · function

```
FPropertyEditorInlineClassFilter::IsUnloadedClassAllowed::__anonc9baa70f0202(const UClass* FilterClass)
```

Лямбда AST · строки 56–63

```
55 Захват лямбды — [InBlueprint]
57 Если (FilterClass && InBlueprint->GetClassPathName() == FilterClass->GetClassPathName())
59   Возвращает true
62 Возвращает InBlueprint->IsChildOf(FilterClass)
```

<a id="sym-1082635"></a>

## FPropertyEditorInlineClassFilter::IsClassAllowedHelper

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 71 · function

```
bool FPropertyEditorInlineClassFilter::IsClassAllowedHelper(TClass InClass,TIsChildOfFunction IsClassChildOf,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 71–118

```
73 Объявляет — const bool bMatchesFlags = InClass->HasAnyClassFlags(CLASS_EditInlineNew) && !InClass->HasAnyClassFlags(CLASS_Hidden | CLASS_HideDropDown | CLASS_Deprecated) && (bAllowAbstract || !InClass->HasAnyClassFlags(CLASS_Abstract));
77 Если (!bMatchesFlags)
79   Возвращает false
83 Объявляет — const bool bChildOfObjectClass = ObjProperty && InClass->IsChildOf(ObjProperty->PropertyClass);
84 Объявляет — const bool bDerivedInterfaceClass = IntProperty && InClass->ImplementsInterface(IntProperty->InterfaceClass);
85 Если (!bChildOfObjectClass && !bDerivedInterfaceClass)
87   Возвращает false
91 Если ((InterfaceThatMustBeImplemented != nullptr) && !InClass->ImplementsInterface(InterfaceThatMustBeImplemented))
93   Возвращает false
97 Если (Algo::AnyOf(DisallowedClassFilters, IsClassChildOf))
99   Возвращает false
103 Если (!AllowedClassFilters.IsEmpty() && Algo::NoneOf(AllowedClassFilters, IsClassChildOf))
105   Возвращает false
110 Объявляет — const UClass* ClassWithin = GetClassWithin(InClass);
111 Если (ClassWithin != nullptr && InFilterFuncs->IfMatchesAll_ObjectsSetIsAClass(OwningObjects, ClassWithin) == EFilterReturn::Failed)
114   Возвращает false
117 Возвращает true
```

<a id="sym-1082636"></a>

## FPropertyEditorInlineClassFilter::GetClassWithin

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 120 · function

```
const UClass * FPropertyEditorInlineClassFilter::GetClassWithin(const UClass * InClass)
```

AST · строки 120–123

```
122 Возвращает InClass->ClassWithin
```

<a id="sym-1082637"></a>

## FPropertyEditorInlineClassFilter::GetClassWithin

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 125 · function

```
const UClass * FPropertyEditorInlineClassFilter::GetClassWithin(const TSharedRef<const IUnloadedBlueprintData> InBlueprint)
```

Возвращает результат InBlueprint->GetClassWithin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает InBlueprint->GetClassWithin()
```

<a id="sym-1082638"></a>

## SPropertyEditorEditInline::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 131 · function

```
void SPropertyEditorEditInline::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 131–167

```
133 Записывает в PropertyEditor значение InPropertyEditor
135 Объявляет — TWeakPtr<IPropertyHandle> WeakHandlePtr = InPropertyEditor->GetPropertyHandle();
137 Операция — ChildSlot [ SAssignNew(ComboButton, SComboButton) .IsEnabled(this, &SPropertyEditorEditInline::IsValueEnabled, WeakHandlePtr) .OnGetMenuContent(FOnGetContent::CreateStatic(&SPropertyEditorEditInline::GenerateClassPicker, InPropertyEditor->GetPropertyHandle(), FOnClassPicked::CreateSP(this, &SPropertyEditorEditInline::OnClassPickedInternal, InPropertyEditor->GetPropertyHandle()), TSharedPtr<IClassViewerFilter>(nullptr))) .ContentPadding(0.0f) .ToolTipText(InPropertyEditor, &FPropertyEditor::GetValueAsText ) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew( SImage ) .Image( this, &SPropertyEditorEditInline::GetDisplayValueIcon ) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text( this, &SPropertyEditorEditInline::GetDisplayValueAsString ) .Font( InArgs._Font ) ] ] ]
```

<a id="sym-1082639"></a>

## SPropertyEditorEditInline::IsValueEnabled

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 169 · function

```
bool SPropertyEditorEditInline::IsValueEnabled(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

AST · строки 169–177

```
171 Если (WeakHandlePtr.IsValid())
173   Возвращает !WeakHandlePtr.Pin()->IsEditConst()
176 Возвращает false
```

<a id="sym-1082640"></a>

## SPropertyEditorEditInline::GetDisplayValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 179 · function

```
FText SPropertyEditorEditInline::GetDisplayValueAsString() const
```

AST · строки 179–191

```
181 Объявляет — UObject* CurrentValue = NULL;
182 Объявляет — FPropertyAccess::Result Result = PropertyEditor->GetPropertyHandle()->GetValue( CurrentValue );
183 Если ( Result == FPropertyAccess::Success && CurrentValue != NULL )
185   Возвращает CurrentValue->GetClass()->GetDisplayNameText()
187 Иначе
189   Возвращает PropertyEditor->GetValueAsText()
```

<a id="sym-1082641"></a>

## SPropertyEditorEditInline::GetDisplayValueIcon

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 193 · function

```
const FSlateBrush * SPropertyEditorEditInline::GetDisplayValueIcon() const
```

AST · строки 193–203

```
195 Объявляет — UObject* CurrentValue = nullptr;
196 Объявляет — FPropertyAccess::Result Result = PropertyEditor->GetPropertyHandle()->GetValue( CurrentValue );
197 Если ( Result == FPropertyAccess::Success && CurrentValue != nullptr )
199   Возвращает FSlateIconFinder::FindIconBrushForClass(CurrentValue->GetClass())
202 Возвращает nullptr
```

<a id="sym-1082642"></a>

## SPropertyEditorEditInline::OnClassPickedInternal

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 205 · function

```
void SPropertyEditorEditInline::OnClassPickedInternal(UClass * InClass,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 205–210

```
207 Вызывает SPropertyEditorEditInline::OnClassPicked(InClass, PropertyHandle)
208 Вызывает PropertyEditor->ForceRefresh()
209 Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-1082643"></a>

## SPropertyEditorEditInline::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 212 · function

```
void SPropertyEditorEditInline::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 212–216

```
214 Записывает в OutMinDesiredWidth значение 250.0f
215 Записывает в OutMaxDesiredWidth значение 600.0f
```

<a id="sym-1082644"></a>

## SPropertyEditorEditInline::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 218 · function

```
bool SPropertyEditorEditInline::Supports(const FPropertyNode * InTreeNode,int32 InArrayIdx)
```

AST · строки 218–224

```
220 Возвращает InTreeNode && (InTreeNode->HasNodeFlags(EPropertyNodeFlags::EditInlineNew) || InTreeNode->HasNodeFlags(EPropertyNodeFlags::DynamicInstance)) && InTreeNode->FindObjectItemParent() && !InTreeNode->IsPropertyConst()
```

<a id="sym-1082645"></a>

## SPropertyEditorEditInline::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 226 · function

```
bool SPropertyEditorEditInline::Supports(const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 226–230

```
228 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = InPropertyEditor->GetPropertyNode();
229 Возвращает SPropertyEditorEditInline::Supports( &PropertyNode.Get(), PropertyNode->GetArrayIndex() )
```

<a id="sym-1082646"></a>

## SPropertyEditorEditInline::GenerateClassPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 233 · function

```
TSharedRef<SWidget> SPropertyEditorEditInline::GenerateClassPicker(TSharedRef<IPropertyHandle> PropertyHandle,FOnClassPicked OnPicked,TSharedPtr<IClassViewerFilter> AdditionalClassFilter)
```

AST · строки 233–343

```
235 Объявляет — FClassViewerInitializationOptions Options;
236 Записывает в Options.bShowBackgroundBorder значение false
237 Записывает в Options.bShowUnloadedBlueprints значение true
238 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
240 Если (AdditionalClassFilter)
242   Вызывает Options.ClassFilters.Add(AdditionalClassFilter.ToSharedRef())
245 Объявляет — TSharedPtr<FPropertyEditorInlineClassFilter> ClassFilter = MakeShareable(new FPropertyEditorInlineClassFilter);
246 Вызывает Options.ClassFilters.Add(ClassFilter.ToSharedRef())
247 Записывает в ClassFilter->bAllowAbstract значение false
249 Объявляет — FProperty* Property = PropertyHandle->GetProperty();
250 Записывает в ClassFilter->ObjProperty значение CastField<FObjectPropertyBase>(Property)
251 Записывает в ClassFilter->IntProperty значение CastField<FInterfaceProperty>(Property)
254 Объявляет — const FProperty* MetadataProperty = Property->GetOwnerProperty();
256 Объявляет — static const FName NAME_MustImplement(ANSITEXTVIEW("MustImplement"));
257 Записывает в ClassFilter->InterfaceThatMustBeImplemented значение MetadataProperty->GetClassMetaData(NAME_MustImplement)
259 Если (ClassFilter->ObjProperty)
262   Записывает в ClassFilter->InterfaceThatMustBeImplemented значение ClassFilter->ObjProperty->GetOwnerProperty()->GetClassMetaData(TEXT("ObjectMustImplement"))
265 Если (ClassFilter->InterfaceThatMustBeImplemented != nullptr)
267   Если (!ClassFilter->InterfaceThatMustBeImplemented->HasAnyClassFlags(CLASS_Interface))
269     Вызывает UE_LOGF(LogPropertyNode, Warning, "Property (%ls) specifies a MustImplement class which isn't an interface (%ls), clearing filter.", *Property->GetFullName(), *ClassFilter->InterfaceThatMustBeImplemented->GetPathName())
270     Записывает в ClassFilter->InterfaceThatMustBeImplemented значение nullptr
272   Иначе
272     Если (ClassFilter->InterfaceThatMustBeImplemented == UInterface::StaticClass())
274       Вызывает UE_LOGF(LogPropertyNode, Warning, "Property (%ls) specifies a MustImplement class which isn't valid (UInterface), clearing filter.", *Property->GetFullName())
275       Записывает в ClassFilter->InterfaceThatMustBeImplemented значение nullptr
279 Объявляет — TArray<UObject*> ObjectList;
280 Если (PropertyHandle->IsValidHandle())
282   Вызывает PropertyHandle->GetOuterObjects(ObjectList)
285 Объявляет — TArray<const UClass*> AllowedClassFilters;
286 Объявляет — TArray<const UClass*> DisallowedClassFilters;
287 Вызывает PropertyEditorUtils::GetAllowedAndDisallowedClasses(ObjectList, *Property, AllowedClassFilters, DisallowedClassFilters, false)
289 Объявляет — TSharedRef<FPropertyHandleBase> PropertyHandleImpl = StaticCastSharedRef<FPropertyHandleBase>(PropertyHandle);
290 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = PropertyHandleImpl->GetPropertyNode();
293 Перебор — for (const TSharedRef<const FPropertyRestriction>& ClassRestriction : PropertyNode->GetRestrictions())
295   Цикл — for (TArray<FString>::TConstIterator Iter = ClassRestriction.Get().GetHiddenValuesIterator(); Iter; ++Iter)
297     Если (const UClass* HiddenClass = PropertyEditorHelpers::FindOrLoadClass(*Iter))
299       Вызывает DisallowedClassFilters.Add(HiddenClass)
303   Цикл — for (TArray<FString>::TConstIterator Iter = ClassRestriction.Get().GetDisabledValuesIterator(); Iter; ++Iter)
305     Если (const UClass* DisabledClass = PropertyEditorHelpers::FindOrLoadClass(*Iter))
307       Вызывает DisallowedClassFilters.Add(DisabledClass)
311   Цикл — for (TArray<TSharedRef<IClassViewerFilter>>::TConstIterator Iter = ClassRestriction.Get().GeClassViewFilterIterator(); Iter; ++Iter)
313     Вызывает Options.ClassFilters.Add(*Iter)
317 Записывает в ClassFilter->AllowedClassFilters значение MoveTemp(AllowedClassFilters)
318 Записывает в ClassFilter->DisallowedClassFilters значение MoveTemp(DisallowedClassFilters)
320 Объявляет — bool bContainerHasNoClear = false;
321 Если (PropertyNode->GetArrayIndex() != INDEX_NONE)
323   Если (const TSharedPtr<FPropertyNode>& ParentNode = PropertyNode->GetParentNodeSharedPtr())
325     Записывает в bContainerHasNoClear значение ParentNode->GetProperty()->HasAllPropertyFlags(CPF_NoClear)
328 Записывает в Options.bShowNoneOption значение !Property->HasAllPropertyFlags(CPF_NoClear) && !bContainerHasNoClear && !Property->HasAllPropertyFlags(CPF_NonNullable)
330 Объявляет — FObjectPropertyNode* ObjectPropertyNode = PropertyNode->FindObjectItemParent();
331 Если (ObjectPropertyNode)
333   Цикл — for (TPropObjectIterator Itor(ObjectPropertyNode->ObjectIterator()); Itor; ++Itor)
335     Объявляет — UObject* OwnerObject = Itor->Get();
336     Вызывает ClassFilter->OwningObjects.Add(OwnerObject)
340 Записывает в Options.PropertyHandle значение PropertyHandle
342 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, OnPicked)
```

<a id="sym-1082647"></a>

## SPropertyEditorEditInline::OnClassPicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.cpp, строка 345 · function

```
void SPropertyEditorEditInline::OnClassPicked(UClass * InClass,TSharedRef<IPropertyHandle> PropertyHandle,EPropertyValueSetFlags::Type Flags)
```

AST · строки 345–474

```
347 Объявляет — TSharedRef<FPropertyHandleBase> PropertyHandleImpl = StaticCastSharedRef<FPropertyHandleBase>(PropertyHandle);
348 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = PropertyHandleImpl->GetPropertyNode();
350 Объявляет — TArray<FObjectBaseAddress> ObjectsToModify;
351 Объявляет — TArray<FString> NewValues;
353 Объявляет — FObjectPropertyNode* ObjectNode = PropertyNode->FindObjectItemParent();
355 Если ( ObjectNode )
357   Вызывает GEditor->BeginTransaction(TEXT("PropertyEditor"), NSLOCTEXT("PropertyEditor", "OnClassPicked", "Set Class"), nullptr /* PropertyNode->GetProperty()) */ )
359   Объявляет — FString NewObjectName;
360   Объявляет — UObject* NewObjectTemplate = nullptr;
363   Если (InClass)
365     Объявляет — FString DefaultValue = PropertyNode->GetDefaultValueAsString(/*bUseDisplayName=*/false);
366     Если (!DefaultValue.IsEmpty() && DefaultValue != FName(NAME_None).ToString())
368       Объявляет — FStringView ClassPath, ObjectPath;
369       Если (FPackageName::ParseExportTextPath(DefaultValue, &ClassPath, &ObjectPath))
371         Если (InClass->GetPathName() == ClassPath)
373           Записывает в NewObjectName значение FPackageName::ObjectPathToObjectName(ObjectPath)
375           Вызывает ConstructorHelpers::StripObjectClass(DefaultValue)
376           Записывает в NewObjectTemplate значение StaticFindObject(InClass, nullptr, *DefaultValue)
383   Объявляет — TArray<FString> PrevPerObjectValues;
384   Объявляет — FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(PropertyHandle->GetProperty());
385   Если (ObjectProperty && ObjectProperty->HasAnyPropertyFlags(CPF_InstancedReference))
387     Вызывает PropertyHandle->GetPerObjectValues(PrevPerObjectValues)
390   Цикл — for ( TPropObjectIterator Itor( ObjectNode->ObjectIterator() ) ; Itor ; ++Itor )
392     Объявляет — FString NewValue;
393     Если (InClass)
395       Объявляет — FStringView CurClassPath, CurObjectName;
396       Если (PrevPerObjectValues.IsValidIndex(NewValues.Num()) && PrevPerObjectValues[NewValues.Num()] != FName(NAME_None).ToString())
398         Объявляет — FStringView CurObjectPath;
399         Если (FPackageName::ParseExportTextPath(PrevPerObjectValues[NewValues.Num()], &CurClassPath, &CurObjectPath))
401           Записывает в CurObjectName значение FPackageName::ObjectPathToObjectName(CurObjectPath)
405       Если (CurObjectName == NewObjectName && InClass->GetPathName() == CurClassPath)
407         Записывает в NewValue значение MoveTemp(PrevPerObjectValues[NewValues.Num()])
408         Вызывает PrevPerObjectValues[NewValues.Num()].Reset()
410       Иначе
412         Объявляет — UObject* Object = Itor->Get();
413         Объявляет — UObject* UseOuter = (InClass->IsChildOf(UClass::StaticClass()) ? Cast<UClass>(Object)->GetDefaultObject() : Object);
414         Объявляет — EObjectFlags MaskedOuterFlags = UseOuter ? UseOuter->GetMaskedFlags(RF_PropagateToSubObjects) : RF_NoFlags;
415         Если (UseOuter && UseOuter->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
417           Обновляет MaskedOuterFlags операцией |= с RF_ArchetypeObject
420         Если (NewObjectName.Len() > 0)
422           Если (UObject* SubObject = StaticFindObject(UObject::StaticClass(), UseOuter, *NewObjectName))
424             Вызывает SubObject->Rename(*MakeUniqueObjectName(GetTransientPackage(), SubObject->GetClass()).ToString(), GetTransientPackage(), REN_DontCreateRedirectors)
427             Если (PrevPerObjectValues.IsValidIndex(NewValues.Num()))
429               Вызывает PrevPerObjectValues[NewValues.Num()].Reset()
434         Объявляет — UObject* NewUObject = NewObject<UObject>(UseOuter, InClass, *NewObjectName, MaskedOuterFlags, NewObjectTemplate);
441         Записывает в NewValue значение FString::Printf(TEXT("\"%s\""), *NewUObject->GetPathName().ReplaceQuotesWithEscapedQuotes())
444     Иначе
446       Записывает в NewValue значение FName(NAME_None).ToString()
448     Вызывает NewValues.Add(MoveTemp(NewValue))
451   Вызывает PropertyHandle->SetPerObjectValues(NewValues, Flags)
452   Вызывает check(PrevPerObjectValues.Num() == 0 || PrevPerObjectValues.Num() == NewValues.Num())
454   Цикл — for (int32 Index = 0; Index < PrevPerObjectValues.Num(); ++Index)
456     Если (PrevPerObjectValues[Index].Len() > 0 && PrevPerObjectValues[Index] != NewValues[Index])
460       Вызывает ConstructorHelpers::StripObjectClass(PrevPerObjectValues[Index])
461       Если (UObject* SubObject = StaticFindObject(UObject::StaticClass(), nullptr, *PrevPerObjectValues[Index]))
463         Вызывает SubObject->Rename(nullptr, GetTransientOuterForRename(SubObject->GetClass()), REN_DontCreateRedirectors)
469   Вызывает GEditor->EndTransaction()
472   Вызывает PropertyNode->RebuildChildren()
```

<a id="sym-1082648"></a>

## SPropertyEditorEditInline::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.h, строка 19 · function

```
SPropertyEditorEditInline::SLATE_BEGIN_ARGS(SPropertyEditorEditInline)
```

AST · строки 19–21

```
20 Инициализирует — : _Font( FAppStyle::GetFontStyle( PropertyEditorConstants::PropertyFontStyle ) )
21 Пустое тело функции.
```

<a id="sym-1082649"></a>

## SPropertyEditorEditInline::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.h, строка 22 · prototype

```
SPropertyEditorEditInline::SLATE_ARGUMENT(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1082650"></a>

## SPropertyEditorEditInline::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.h, строка 26 · prototype

```
bool SPropertyEditorEditInline::Supports(const FPropertyNode * InTreeNode,int32 InArrayIdx)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082644)

<a id="sym-1082651"></a>

## SPropertyEditorEditInline::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.h, строка 28 · prototype

```
void SPropertyEditorEditInline::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082638)

<a id="sym-1082652"></a>

## SPropertyEditorEditInline::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.h, строка 30 · prototype

```
void SPropertyEditorEditInline::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082643)

<a id="sym-1082653"></a>

## SPropertyEditorEditInline::GenerateClassPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.h, строка 40 · prototype

```
TSharedRef<SWidget> SPropertyEditorEditInline::GenerateClassPicker(TSharedRef<IPropertyHandle> PropertyHandle,FOnClassPicked OnPicked,TSharedPtr<IClassViewerFilter> AdditionalClassFilter)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082646)

Комментарий исходника

```
Generates a class picker with a filter to show only classes allowed to be selected.

@param PropertyHandle			The Property Handle for the instanced UObject whose class is being picked
@param OnPicked				The callback to fire when a class is picked.

@return The Class Picker widget.
```

<a id="sym-1082654"></a>

## SPropertyEditorEditInline::OnClassPicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.h, строка 48 · prototype

```
void SPropertyEditorEditInline::OnClassPicked(UClass * InClass,TSharedRef<IPropertyHandle> PropertyHandle,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082647)

Комментарий исходника

```
Callback function from the Class Picker for when a Class is picked.

@param InClass			The class picked in the Class Picker
@param PropertyHandle	The Property Handle for the instanced UObject whose class is being picked
```

<a id="sym-1082655"></a>

## SPropertyEditorEditInline::IsValueEnabled

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.h, строка 58 · prototype

```
bool SPropertyEditorEditInline::IsValueEnabled(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082639)

Комментарий исходника

```
Called to see if the value is enabled for editing

@param WeakHandlePtr	Handle to the property that the new value is for

@return	true if the property is enabled
```

<a id="sym-1082656"></a>

## SPropertyEditorEditInline::GetDisplayValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.h, строка 63 · prototype

```
FText SPropertyEditorEditInline::GetDisplayValueAsString() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082640)

Комментарий исходника

```
@return The current display value for the combo box as a string
```

<a id="sym-1082657"></a>

## SPropertyEditorEditInline::GetDisplayValueIcon

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.h, строка 68 · prototype

```
const FSlateBrush * SPropertyEditorEditInline::GetDisplayValueIcon() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082641)

Комментарий исходника

```
@return The current display value's icon, if any. Returns nullptr if we have no valid value.
```

<a id="sym-1082658"></a>

## SPropertyEditorEditInline::OnClassPickedInternal

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorEditInline.h, строка 73 · prototype

```
void SPropertyEditorEditInline::OnClassPickedInternal(UClass * InClass,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082642)

Комментарий исходника

```
Internal delegate called when a class is picked, used to close the combo box after a class is picked
```

<a id="sym-1082659"></a>

## SPropertyEditorInteractiveActorPicker::~SPropertyEditorInteractiveActorPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorInteractiveActorPicker.cpp, строка 18 · function

```
SPropertyEditorInteractiveActorPicker::~SPropertyEditorInteractiveActorPicker()
```

AST · строки 18–28

```
20 Если (FActorPickerModeModule* ActorPickerMode = FModuleManager::Get().GetModulePtr<FActorPickerModeModule>("ActorPickerMode"))
23   Если (ActorPickerMode->IsInActorPickingMode())
25     Вызывает ActorPickerMode->EndActorPickingMode()
```

<a id="sym-1082660"></a>

## SPropertyEditorInteractiveActorPicker::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorInteractiveActorPicker.cpp, строка 30 · function

```
void SPropertyEditorInteractiveActorPicker::Construct(const FArguments & InArgs)
```

AST · строки 30–49

```
32 Записывает в OnActorSelected значение InArgs._OnActorSelected
33 Записывает в OnGetAllowedClasses значение InArgs._OnGetAllowedClasses
34 Записывает в OnShouldFilterActor значение InArgs._OnShouldFilterActor
36 Вызывает SButton::Construct( SButton::FArguments() .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .OnClicked( this, &SPropertyEditorInteractiveActorPicker::OnClicked ) .ContentPadding(4.0f) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable(false) [ SNew( SImage ) .Image( FAppStyle::GetBrush("Icons.EyeDropper") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] )
```

<a id="sym-1082661"></a>

## SPropertyEditorInteractiveActorPicker::OnKeyDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorInteractiveActorPicker.cpp, строка 51 · function

```
FReply SPropertyEditorInteractiveActorPicker::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 51–65

```
53 Если (InKeyEvent.GetKey() == EKeys::Escape)
55   Объявляет — FActorPickerModeModule& ActorPickerMode = FModuleManager::Get().GetModuleChecked<FActorPickerModeModule>("ActorPickerMode");
57   Если (ActorPickerMode.IsInActorPickingMode())
59     Вызывает ActorPickerMode.EndActorPickingMode()
60     Возвращает FReply::Handled()
64 Возвращает FReply::Unhandled()
```

<a id="sym-1082662"></a>

## SPropertyEditorInteractiveActorPicker::SupportsKeyboardFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorInteractiveActorPicker.cpp, строка 67 · function

```
bool SPropertyEditorInteractiveActorPicker::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–70

```
69 Возвращает true
```

<a id="sym-1082663"></a>

## SPropertyEditorInteractiveActorPicker::OnClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorInteractiveActorPicker.cpp, строка 72 · function

```
FReply SPropertyEditorInteractiveActorPicker::OnClicked()
```

AST · строки 72–86

```
74 Объявляет — FActorPickerModeModule& ActorPickerMode = FModuleManager::Get().GetModuleChecked<FActorPickerModeModule>("ActorPickerMode");
76 Если (ActorPickerMode.IsInActorPickingMode())
78   Вызывает ActorPickerMode.EndActorPickingMode()
80 Иначе
82   Вызывает ActorPickerMode.BeginActorPickingMode(OnGetAllowedClasses, OnShouldFilterActor, OnActorSelected)
85 Возвращает FReply::Handled()
```

<a id="sym-1082664"></a>

## SPropertyEditorInteractiveActorPicker::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorInteractiveActorPicker.h, строка 15 · function

```
SPropertyEditorInteractiveActorPicker::SLATE_BEGIN_ARGS(SPropertyEditorInteractiveActorPicker)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1082665"></a>

## SPropertyEditorInteractiveActorPicker::SLATE_EVENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorInteractiveActorPicker.h, строка 18 · prototype

```
SPropertyEditorInteractiveActorPicker::SLATE_EVENT(FOnGetAllowedClasses,OnGetAllowedClasses)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate used to filter allowed actors
```

<a id="sym-1082666"></a>

## SPropertyEditorInteractiveActorPicker::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorInteractiveActorPicker.h, строка 30 · prototype

```
void SPropertyEditorInteractiveActorPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082660)

<a id="sym-1082667"></a>

## SPropertyEditorInteractiveActorPicker::OnKeyDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorInteractiveActorPicker.h, строка 33 · prototype

```
FReply SPropertyEditorInteractiveActorPicker::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082661)

Комментарий исходника

```
Begin SWidget interface
```

<a id="sym-1082668"></a>

## SPropertyEditorInteractiveActorPicker::SupportsKeyboardFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorInteractiveActorPicker.h, строка 34 · prototype

```
bool SPropertyEditorInteractiveActorPicker::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082662)

<a id="sym-1082669"></a>

## SPropertyEditorInteractiveActorPicker::OnClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorInteractiveActorPicker.h, строка 39 · prototype

```
FReply SPropertyEditorInteractiveActorPicker::OnClicked()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082663)

Комментарий исходника

```
Delegate for when the button is clicked
```

<a id="sym-1082670"></a>

## SPropertyEditorMap::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.cpp, строка 16 · function

```
void SPropertyEditorMap::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 16–33

```
18 Записывает в PropertyEditor значение InPropertyEditor
20 Объявляет — TAttribute<FText> TextAttr(this, &SPropertyEditorMap::GetMapTextValue);
22 Операция — ChildSlot .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(STextBlock) .Text(TextAttr) .Font(InArgs._Font) ]
30 Вызывает SetToolTipText(GetMapTooltipText())
32 Вызывает SetEnabled(TAttribute<bool>(this, &SPropertyEditorMap::CanEdit))
```

<a id="sym-1082671"></a>

## SPropertyEditorMap::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.cpp, строка 35 · function

```
bool SPropertyEditorMap::Supports(const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

AST · строки 35–47

```
37 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = InPropertyEditor->GetPropertyNode();
38 Объявляет — const FProperty* Property = InPropertyEditor->GetProperty();
40 Если (!PropertyNode->HasNodeFlags(EPropertyNodeFlags::EditInlineNew) && Property->IsA<FMapProperty>())
43   Возвращает true
46 Возвращает false
```

<a id="sym-1082672"></a>

## SPropertyEditorMap::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.cpp, строка 49 · function

```
void SPropertyEditorMap::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 49–53

```
51 Записывает в OutMinDesiredWidth значение 170.0f
52 Записывает в OutMaxDesiredWidth значение 170.0f
```

<a id="sym-1082673"></a>

## SPropertyEditorMap::GetMapTextValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.cpp, строка 55 · function

```
FText SPropertyEditorMap::GetMapTextValue() const
```

AST · строки 55–59

```
57 Вызывает check(PropertyEditor.IsValid())
58 Возвращает PropertyEditorHelpers::GetNumElementsText(LOCTEXT("MapText", "Map"), *PropertyEditor.Get())
```

<a id="sym-1082674"></a>

## SPropertyEditorMap::GetMapTooltipText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.cpp, строка 61 · function

```
FText SPropertyEditorMap::GetMapTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "RichMapTooltipText", "Maps are associative, unordered containers that associate a set of keys with a set of values. Each key in a map must be unique, but values can be duplicated.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает LOCTEXT("RichMapTooltipText", "Maps are associative, unordered containers that associate a set of keys with a set of values. Each key in a map must be unique, but values can be duplicated.")
```

<a id="sym-1082675"></a>

## SPropertyEditorMap::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.cpp, строка 66 · function

```
bool SPropertyEditorMap::CanEdit() const
```

AST · строки 66–69

```
68 Возвращает PropertyEditor.IsValid() ? !PropertyEditor->IsEditConst() : true
```

<a id="sym-1082676"></a>

## SPropertyEditorMap::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.h, строка 19 · function

```
SPropertyEditorMap::SLATE_BEGIN_ARGS(SPropertyEditorMap)
```

AST · строки 19–21

```
20 Инициализирует — : _Font(FAppStyle::GetFontStyle(PropertyEditorConstants::PropertyFontStyle))
21 Пустое тело функции.
```

<a id="sym-1082677"></a>

## SPropertyEditorMap::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.h, строка 22 · prototype

```
SPropertyEditorMap::SLATE_ATTRIBUTE(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1082678"></a>

## SPropertyEditorMap::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.h, строка 27 · prototype

```
void SPropertyEditorMap::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082670)

<a id="sym-1082679"></a>

## SPropertyEditorMap::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.h, строка 29 · prototype

```
void SPropertyEditorMap::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082672)

<a id="sym-1082680"></a>

## SPropertyEditorMap::GetMapTextValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.h, строка 33 · prototype

```
FText SPropertyEditorMap::GetMapTextValue() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082673)

<a id="sym-1082681"></a>

## SPropertyEditorMap::GetMapTooltipText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.h, строка 34 · prototype

```
FText SPropertyEditorMap::GetMapTooltipText() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082674)

<a id="sym-1082682"></a>

## SPropertyEditorMap::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorMap.h, строка 37 · prototype

```
bool SPropertyEditorMap::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082675)

Комментарий исходника

```
@return True if the property can be edited
```

<a id="sym-1082683"></a>

## SPropertyEditorNumeric::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 45 · function

```
SPropertyEditorNumeric::SLATE_BEGIN_ARGS(SPropertyEditorNumeric<NumericType>)
```

AST · строки 45–47

```
46 Инициализирует — : _Font( FAppStyle::GetFontStyle( PropertyEditorConstants::PropertyFontStyle ) )
47 Пустое тело функции.
```

<a id="sym-1082684"></a>

## SPropertyEditorNumeric::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 48 · function

```
SPropertyEditorNumeric::SLATE_ATTRIBUTE(FSlateFontInfo,Font)
```

Границы Ctags · строки 48–363

```
53 Записывает в bIsUsingSlider значение false
55 Записывает в PropertyEditor значение InPropertyEditor
57 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = InPropertyEditor->GetPropertyNode();
58 Объявляет — const FProperty* Property = InPropertyEditor->GetProperty();
59 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = InPropertyEditor->GetPropertyHandle();
61 Если (!Property->IsA(FFloatProperty::StaticClass()) && !Property->IsA(FDoubleProperty::StaticClass()) && Property->HasMetaData(PropertyEditorConstants::MD_Bitmask))
63   Объявляет — auto CreateBitmaskFlagsArray = [PropertyHandle]() { constexpr int32 BitmaskBitCount = sizeof(NumericType) << 3; TArray<FBitmaskFlagInfo> Result; Result.Empty(BitmaskBitCount); const UEnum* BitmaskEnum = nullptr; const FString& BitmaskEnumName = PropertyHandle->GetMetaData(PropertyEditorConstants::MD_BitmaskEnum); if (!BitmaskEnumName.IsEmpty()) { // @TODO: Potentially replace this with a parameter passed in from a member variable on the FProperty (e.g. FByteProperty::Enum) BitmaskEnum = UClass::TryFindTypeSlow<UEnum>(BitmaskEnumName); } if (BitmaskEnum) { const TMap<FName, FText> EnumValueDisplayNameOverrides = PropertyEditorHelpers::GetEnumValueDisplayNamesFromPropertyOverride(PropertyHandle->GetProperty(), BitmaskEnum); const bool bUseEnumValuesAsMaskValues = BitmaskEnum->GetBoolMetaData(PropertyEditorConstants::MD_UseEnumValuesAsMaskValuesInEditor); auto AddNewBitmaskFlagLambda = [BitmaskEnum, &Result, &EnumValueDisplayNameOverrides](int32 InEnumIndex, NumericType InFlagValue) { Result.Emplace(); FBitmaskFlagInfo* BitmaskFlag = &Result.Last(); BitmaskFlag->Value = InFlagValue; BitmaskFlag->DisplayName = EnumValueDisplayNameOverrides.FindRef(BitmaskEnum->GetNameByIndex(InEnumIndex)); if (BitmaskFlag->DisplayName.IsEmpty()) { BitmaskFlag->DisplayName = BitmaskEnum->GetDisplayNameTextByIndex(InEnumIndex); } BitmaskFlag->ToolTipText = BitmaskEnum->GetToolTipTextByIndex(InEnumIndex); if (BitmaskFlag->ToolTipText.IsEmpty()) { BitmaskFlag->ToolTipText = FText::Format(LOCTEXT("BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName); } }; const TArray<FName> AllowedPropertyEnums = PropertyEditorHelpers::GetValidEnumsFromPropertyOverride(PropertyHandle->GetProperty(), BitmaskEnum); const TArray<FName> DisallowedPropertyEnums = PropertyEditorHelpers::GetInvalidEnumsFromPropertyOverride(PropertyHandle->GetProperty(), BitmaskEnum); // Note: This loop doesn't include (BitflagsEnum->NumEnums() - 1) in order to skip the implicit "MAX" value that gets added to the enum type at compile time. for (int32 BitmaskEnumIndex = 0; BitmaskEnumIndex < BitmaskEnum->NumEnums() - 1; ++BitmaskEnumIndex) { bool bShouldBeHidden = BitmaskEnum->HasMetaData(TEXT("Hidden"), BitmaskEnumIndex); if (!bShouldBeHidden) { if(AllowedPropertyEnums.Num() > 0) { bShouldBeHidden = AllowedPropertyEnums.Find(BitmaskEnum->GetNameByIndex(BitmaskEnumIndex)) == INDEX_NONE; } // If both are specified, InvalidEnumValues takes precedence else if(DisallowedPropertyEnums.Num() > 0) { bShouldBeHidden = DisallowedPropertyEnums.Find(BitmaskEnum->GetNameByIndex(BitmaskEnumIndex)) != INDEX_NONE; } } const int64 EnumValue64 = BitmaskEnum->GetValueByIndex(BitmaskEnumIndex); const NumericType EnumValue = static_cast<NumericType>(EnumValue64); if (EnumValue >= 0 && !bShouldBeHidden) { if (bUseEnumValuesAsMaskValues) { if (EnumValue64 < static_cast<int64>(TNumericLimits<NumericType>::Max()) &&FMath::IsPowerOfTwo(EnumValue64)) { AddNewBitmaskFlagLambda(BitmaskEnumIndex, EnumValue); } } else if (EnumValue < BitmaskBitCount) { AddNewBitmaskFlagLambda(BitmaskEnumIndex, TBitmaskValueHelpers<NumericType>::LeftShift(static_cast<NumericType>(1), EnumValue)); } } } } else { for (int32 BitmaskFlagIndex = 0; BitmaskFlagIndex < BitmaskBitCount; ++BitmaskFlagIndex) { Result.Emplace(); FBitmaskFlagInfo* BitmaskFlag = &Result.Last(); BitmaskFlag->Value = TBitmaskValueHelpers<NumericType>::LeftShift(static_cast<NumericType>(1), BitmaskFlagIndex); BitmaskFlag->DisplayName = FText::Format(LOCTEXT("BitmaskDefaultFlagDisplayName", "Flag {0}"), FText::AsNumber(BitmaskFlagIndex + 1)); BitmaskFlag->ToolTipText = FText::Format(LOCTEXT("BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName); } } return Result; };
155   Объявляет — const FComboBoxStyle& ComboBoxStyle = FCoreStyle::Get().GetWidgetStyle< FComboBoxStyle >("ComboBox");
157   Объявляет — const auto& GetComboButtonText = [this, CreateBitmaskFlagsArray]() -> FText { TOptional<NumericType> Value = OnGetValue(); if (Value.IsSet()) { NumericType BitmaskValue = Value.GetValue(); if (BitmaskValue != 0) { TArray<FBitmaskFlagInfo> BitmaskFlags = CreateBitmaskFlagsArray(); TArray<FText> SetFlags; SetFlags.Reserve(BitmaskFlags.Num()); for (const FBitmaskFlagInfo& FlagInfo : BitmaskFlags) { if (TBitmaskValueHelpers<NumericType>::BitwiseAND(Value.GetValue(), FlagInfo.Value)) { SetFlags.Add(FlagInfo.DisplayName); } } if (SetFlags.Num() > 3) { SetFlags.SetNum(3); SetFlags.Add(FText::FromString("...")); } return FText::Join(FText::FromString(" | "), SetFlags); } return LOCTEXT("BitmaskButtonContentNoFlagsSet", "(No Flags Set)"); } else { return PropertyEditorConstants::DefaultUndeterminedText; } };
195   Вызывает SAssignNew(PrimaryWidget, SComboButton) .ComboButtonStyle(&ComboBoxStyle.ComboButtonStyle) .ToolTipText_Lambda([this, CreateBitmaskFlagsArray] { TOptional<NumericType> Value = OnGetValue(); if (Value.IsSet()) { TArray<FBitmaskFlagInfo> BitmaskFlags = CreateBitmaskFlagsArray(); TArray<FText> SetFlags; SetFlags.Reserve(BitmaskFlags.Num()); for (const FBitmaskFlagInfo& FlagInfo : BitmaskFlags) { if (TBitmaskValueHelpers<NumericType>::BitwiseAND(Value.GetValue(), FlagInfo.Value)) { SetFlags.Add(FlagInfo.DisplayName); } } return FText::Join(FText::FromString(" | "), SetFlags); } return FText::GetEmpty(); }) .ButtonContent() [ SNew(STextBlock) .Font(InArgs._Font) .Text_Lambda(GetComboButtonText) ] .OnGetMenuContent_Lambda([this, CreateBitmaskFlagsArray]() { FMenuBuilder MenuBuilder(false, nullptr); TArray<FBitmaskFlagInfo> BitmaskFlags = CreateBitmaskFlagsArray(); for (int i = 0; i < BitmaskFlags.Num(); ++i) { MenuBuilder.AddMenuEntry( BitmaskFlags[i].DisplayName, BitmaskFlags[i].ToolTipText, FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, i, BitmaskFlags]() { TOptional<NumericType> Value = OnGetValue(); if (Value.IsSet()) { OnValueCommitted(TBitmaskValueHelpers<NumericType>::BitwiseXOR(Value.GetValue(), BitmaskFlags[i].Value), ETextCommit::Default); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i, BitmaskFlags]() -> bool { TOptional<NumericType> Value = OnGetValue(); if (Value.IsSet()) { return TBitmaskValueHelpers<NumericType>::BitwiseAND(Value.GetValue(), BitmaskFlags[i].Value) != static_cast<NumericType>(0); } return false; }) ), NAME_None, EUserInterfaceActionType::Check); } return MenuBuilder.MakeWidget(); })
266   Вызывает ChildSlot.AttachWidget(PrimaryWidget.ToSharedRef())
268 Иначе
271   Объявляет — const typename TNumericPropertyParams<NumericType>::FMetaDataGetter MetaDataGetter = TNumericPropertyParams<NumericType>::FMetaDataGetter::CreateLambda([&](const FName& Key) { const FString* InstanceValue = PropertyHandle->GetInstanceMetaData(Key); return (InstanceValue != nullptr) ? *InstanceValue : PropertyHandle->GetMetaData(Key); });
277   Объявляет — TNumericPropertyParams<NumericType> NumericPropertyParams(Property, MetaDataGetter);
279   Объявляет — FObjectPropertyNode* ObjectPropertyNode = PropertyNode->FindObjectItemParent();
284   Объявляет — const FString& ForcedUnits = MetaDataGetter.Execute("ForceUnits");
285   Объявляет — TOptional<EUnit> PropertyUnits = FUnitConversion::UnitFromString(*ForcedUnits);
286   Если (PropertyUnits.IsSet())
289     Записывает в TypeInterface значение MakeShareable(new TNumericUnitTypeInterface<NumericType>(PropertyUnits.GetValue()))
290     Записывает в TypeInterface->UserDisplayUnits значение TypeInterface->FixedDisplayUnits = PropertyUnits.GetValue()
293   Иначе
295     Если (FUnitConversion::Settings().ShouldDisplayUnits())
297       Объявляет — const FString& DynamicUnits = PropertyHandle->GetMetaData(TEXT("Units"));
298       Если (!DynamicUnits.IsEmpty())
300         Записывает в PropertyUnits значение FUnitConversion::UnitFromString(*DynamicUnits)
302       Иначе
304         Записывает в PropertyUnits значение FUnitConversion::UnitFromString(*MetaDataGetter.Execute("Units"))
308     Если (!PropertyUnits.IsSet())
310       Записывает в PropertyUnits значение EUnit::Unspecified
314     Записывает в TypeInterface значение MakeShareable(new TNumericUnitTypeInterface<NumericType>(PropertyUnits.GetValue()))
316     Объявляет — const FString& MaxFractionalDigitsString = MetaDataGetter.Execute("MaxFractionalDigits");
317     Если (!MaxFractionalDigitsString.IsEmpty())
319       Объявляет — int32 MaxFractionalDigits = 0;
320       Если (LexTryParseString(MaxFractionalDigits, *MaxFractionalDigitsString) && MaxFractionalDigits > 0)
322         Вызывает TypeInterface->SetMaxFractionalDigits(MaxFractionalDigits)
326     Объявляет — TOptional<NumericType> Value = OnGetValue();
327     Если (Value.IsSet())
329       Вызывает TypeInterface->SetupFixedDisplay(Value.GetValue())
333   Объявляет — const bool bAllowSpin = (!ObjectPropertyNode || (1 == ObjectPropertyNode->GetNumObjects())) && !PropertyHandle->GetBoolMetaData("NoSpinbox");
335   Операция — ChildSlot [ SAssignNew(PrimaryWidget, SNumericEntryBox<NumericType>) // Only allow spinning if we have a single value .AllowSpin(bAllowSpin) .Value(this, &SPropertyEditorNumeric<NumericType>::OnGetValue) .Font(InArgs._Font) .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) // LinearDeltaSensitivity needs to be left unset if not provided, rather than being set to some default .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .AllowWheel(bAllowSpin) .WheelStep(NumericPropertyParams.WheelStep) .UndeterminedString(PropertyEditorConstants::DefaultUndeterminedText) .OnValueChanged(this, &SPropertyEditorNumeric<NumericType>::OnValueChanged) .OnValueCommitted(this, &SPropertyEditorNumeric<NumericType>::OnValueCommitted) .OnUndeterminedValueCommitted(this, &SPropertyEditorNumeric<NumericType>::OnUndeterminedValueCommitted) .OnBeginSliderMovement(this, &SPropertyEditorNumeric<NumericType>::OnBeginSliderMovement) .OnEndSliderMovement(this, &SPropertyEditorNumeric<NumericType>::OnEndSliderMovement) .TypeInterface(TypeInterface) ]
362 Вызывает SetEnabled(TAttribute<bool>(this, &SPropertyEditorNumeric<NumericType>::CanEdit))
```

<a id="sym-1082685"></a>

## SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820102

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 64 · function

```
SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820102()
```

Лямбда AST · строки 64–153

```
63 Захват лямбды — [PropertyHandle]
65 Объявляет — constexpr int32 BitmaskBitCount = sizeof(NumericType) << 3;
67 Объявляет — TArray<FBitmaskFlagInfo> Result;
68 Вызывает Result.Empty(BitmaskBitCount)
70 Объявляет — const UEnum* BitmaskEnum = nullptr;
71 Объявляет — const FString& BitmaskEnumName = PropertyHandle->GetMetaData(PropertyEditorConstants::MD_BitmaskEnum);
72 Если (!BitmaskEnumName.IsEmpty())
75   Записывает в BitmaskEnum значение UClass::TryFindTypeSlow<UEnum>(BitmaskEnumName)
78 Если (BitmaskEnum)
80   Объявляет — const TMap<FName, FText> EnumValueDisplayNameOverrides = PropertyEditorHelpers::GetEnumValueDisplayNamesFromPropertyOverride(PropertyHandle->GetProperty(), BitmaskEnum);
82   Объявляет — const bool bUseEnumValuesAsMaskValues = BitmaskEnum->GetBoolMetaData(PropertyEditorConstants::MD_UseEnumValuesAsMaskValuesInEditor);
83   Объявляет — auto AddNewBitmaskFlagLambda = [BitmaskEnum, &Result, &EnumValueDisplayNameOverrides](int32 InEnumIndex, NumericType InFlagValue) { Result.Emplace(); FBitmaskFlagInfo* BitmaskFlag = &Result.Last(); BitmaskFlag->Value = InFlagValue; BitmaskFlag->DisplayName = EnumValueDisplayNameOverrides.FindRef(BitmaskEnum->GetNameByIndex(InEnumIndex)); if (BitmaskFlag->DisplayName.IsEmpty()) { BitmaskFlag->DisplayName = BitmaskEnum->GetDisplayNameTextByIndex(InEnumIndex); } BitmaskFlag->ToolTipText = BitmaskEnum->GetToolTipTextByIndex(InEnumIndex); if (BitmaskFlag->ToolTipText.IsEmpty()) { BitmaskFlag->ToolTipText = FText::Format(LOCTEXT("BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName); } };
101   Объявляет — const TArray<FName> AllowedPropertyEnums = PropertyEditorHelpers::GetValidEnumsFromPropertyOverride(PropertyHandle->GetProperty(), BitmaskEnum);
102   Объявляет — const TArray<FName> DisallowedPropertyEnums = PropertyEditorHelpers::GetInvalidEnumsFromPropertyOverride(PropertyHandle->GetProperty(), BitmaskEnum);
104   Цикл — for (int32 BitmaskEnumIndex = 0; BitmaskEnumIndex < BitmaskEnum->NumEnums() - 1; ++BitmaskEnumIndex)
106     Объявляет — bool bShouldBeHidden = BitmaskEnum->HasMetaData(TEXT("Hidden"), BitmaskEnumIndex);
107     Если (!bShouldBeHidden)
109       Если (AllowedPropertyEnums.Num() > 0)
111         Записывает в bShouldBeHidden значение AllowedPropertyEnums.Find(BitmaskEnum->GetNameByIndex(BitmaskEnumIndex)) == INDEX_NONE
114       Иначе
114         Если (DisallowedPropertyEnums.Num() > 0)
116           Записывает в bShouldBeHidden значение DisallowedPropertyEnums.Find(BitmaskEnum->GetNameByIndex(BitmaskEnumIndex)) != INDEX_NONE
120     Объявляет — const int64 EnumValue64 = BitmaskEnum->GetValueByIndex(BitmaskEnumIndex);
121     Объявляет — const NumericType EnumValue = static_cast<NumericType>(EnumValue64);
123     Если (EnumValue >= 0 && !bShouldBeHidden)
125       Если (bUseEnumValuesAsMaskValues)
127         Если (EnumValue64 < static_cast<int64>(TNumericLimits<NumericType>::Max()) &&FMath::IsPowerOfTwo(EnumValue64))
129           Вызывает AddNewBitmaskFlagLambda(BitmaskEnumIndex, EnumValue)
132       Иначе
132         Если (EnumValue < BitmaskBitCount)
134           Вызывает AddNewBitmaskFlagLambda(BitmaskEnumIndex, TBitmaskValueHelpers<NumericType>::LeftShift(static_cast<NumericType>(1), EnumValue))
139 Иначе
141   Цикл — for (int32 BitmaskFlagIndex = 0; BitmaskFlagIndex < BitmaskBitCount; ++BitmaskFlagIndex)
143     Вызывает Result.Emplace()
144     Объявляет — FBitmaskFlagInfo* BitmaskFlag = &Result.Last();
146     Записывает в BitmaskFlag->Value значение TBitmaskValueHelpers<NumericType>::LeftShift(static_cast<NumericType>(1), BitmaskFlagIndex)
147     Записывает в BitmaskFlag->DisplayName значение FText::Format(LOCTEXT("BitmaskDefaultFlagDisplayName", "Flag {0}"), FText::AsNumber(BitmaskFlagIndex + 1))
148     Записывает в BitmaskFlag->ToolTipText значение FText::Format(LOCTEXT("BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName)
152 Возвращает Result
```

<a id="sym-1082686"></a>

## SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820102::__anonf0ae65820202

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 84 · function

```
SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820102::__anonf0ae65820202(int32 InEnumIndex, NumericType InFlagValue)
```

Лямбда AST · строки 84–99

```
83 Захват лямбды — [BitmaskEnum, &Result, &EnumValueDisplayNameOverrides]
85 Вызывает Result.Emplace()
86 Объявляет — FBitmaskFlagInfo* BitmaskFlag = &Result.Last();
88 Записывает в BitmaskFlag->Value значение InFlagValue
89 Записывает в BitmaskFlag->DisplayName значение EnumValueDisplayNameOverrides.FindRef(BitmaskEnum->GetNameByIndex(InEnumIndex))
90 Если (BitmaskFlag->DisplayName.IsEmpty())
92   Записывает в BitmaskFlag->DisplayName значение BitmaskEnum->GetDisplayNameTextByIndex(InEnumIndex)
94 Записывает в BitmaskFlag->ToolTipText значение BitmaskEnum->GetToolTipTextByIndex(InEnumIndex)
95 Если (BitmaskFlag->ToolTipText.IsEmpty())
97   Записывает в BitmaskFlag->ToolTipText значение FText::Format(LOCTEXT("BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName)
```

<a id="sym-1082687"></a>

## SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820302

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 158 · function

```
FText SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820302()
```

Лямбда AST · строки 158–192

```
157 Захват лямбды — [this, CreateBitmaskFlagsArray]
159 Объявляет — TOptional<NumericType> Value = OnGetValue();
160 Если (Value.IsSet())
162   Объявляет — NumericType BitmaskValue = Value.GetValue();
163   Если (BitmaskValue != 0)
165     Объявляет — TArray<FBitmaskFlagInfo> BitmaskFlags = CreateBitmaskFlagsArray();
167     Объявляет — TArray<FText> SetFlags;
168     Вызывает SetFlags.Reserve(BitmaskFlags.Num())
170     Перебор — for (const FBitmaskFlagInfo& FlagInfo : BitmaskFlags)
172       Если (TBitmaskValueHelpers<NumericType>::BitwiseAND(Value.GetValue(), FlagInfo.Value))
174         Вызывает SetFlags.Add(FlagInfo.DisplayName)
177     Если (SetFlags.Num() > 3)
179       Вызывает SetFlags.SetNum(3)
180       Вызывает SetFlags.Add(FText::FromString("..."))
183     Возвращает FText::Join(FText::FromString(" | "), SetFlags)
186   Возвращает LOCTEXT("BitmaskButtonContentNoFlagsSet", "(No Flags Set)")
188 Иначе
190   Возвращает PropertyEditorConstants::DefaultUndeterminedText
```

<a id="sym-1082688"></a>

## SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820402

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 198 · function

```
SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820402
```

Лямбда AST · строки 198–219

```
197 Захват лямбды — [this, CreateBitmaskFlagsArray]
199 Объявляет — TOptional<NumericType> Value = OnGetValue();
200 Если (Value.IsSet())
202   Объявляет — TArray<FBitmaskFlagInfo> BitmaskFlags = CreateBitmaskFlagsArray();
204   Объявляет — TArray<FText> SetFlags;
205   Вызывает SetFlags.Reserve(BitmaskFlags.Num())
207   Перебор — for (const FBitmaskFlagInfo& FlagInfo : BitmaskFlags)
209     Если (TBitmaskValueHelpers<NumericType>::BitwiseAND(Value.GetValue(), FlagInfo.Value))
211       Вызывает SetFlags.Add(FlagInfo.DisplayName)
215   Возвращает FText::Join(FText::FromString(" | "), SetFlags)
218 Возвращает FText::GetEmpty()
```

<a id="sym-1082689"></a>

## SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820502

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 227 · function

```
SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820502()
```

Лямбда AST · строки 227–264

```
226 Захват лямбды — [this, CreateBitmaskFlagsArray]
228 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
230 Объявляет — TArray<FBitmaskFlagInfo> BitmaskFlags = CreateBitmaskFlagsArray();
231 Цикл — for (int i = 0; i < BitmaskFlags.Num(); ++i)
233   Вызывает MenuBuilder.AddMenuEntry( BitmaskFlags[i].DisplayName, BitmaskFlags[i].ToolTipText, FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, i, BitmaskFlags]() { TOptional<NumericType> Value = OnGetValue(); if (Value.IsSet()) { OnValueCommitted(TBitmaskValueHelpers<NumericType>::BitwiseXOR(Value.GetValue(), BitmaskFlags[i].Value), ETextCommit::Default); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i, BitmaskFlags]() -> bool { TOptional<NumericType> Value = OnGetValue(); if (Value.IsSet()) { return TBitmaskValueHelpers<NumericType>::BitwiseAND(Value.GetValue(), BitmaskFlags[i].Value) != static_cast<NumericType>(0); } return false; }) ), NAME_None, EUserInterfaceActionType::Check)
263 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1082690"></a>

## SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820502::__anonf0ae65820602

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 240 · function

```
SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820502::__anonf0ae65820602()
```

Лямбда AST · строки 240–246

```
239 Захват лямбды — [this, i, BitmaskFlags]
241 Объявляет — TOptional<NumericType> Value = OnGetValue();
242 Если (Value.IsSet())
244   Вызывает OnValueCommitted(TBitmaskValueHelpers<NumericType>::BitwiseXOR(Value.GetValue(), BitmaskFlags[i].Value), ETextCommit::Default)
```

<a id="sym-1082691"></a>

## SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820502::__anonf0ae65820702

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 249 · function

```
bool SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820502::__anonf0ae65820702()
```

Лямбда AST · строки 249–257

```
248 Захват лямбды — [this, i, BitmaskFlags]
250 Объявляет — TOptional<NumericType> Value = OnGetValue();
251 Если (Value.IsSet())
253   Возвращает TBitmaskValueHelpers<NumericType>::BitwiseAND(Value.GetValue(), BitmaskFlags[i].Value) != static_cast<NumericType>(0)
256 Возвращает false
```

<a id="sym-1082692"></a>

## SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820802

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 272 · function

```
SPropertyEditorNumeric::SLATE_ATTRIBUTE::__anonf0ae65820802(const FName& Key)
```

Лямбда AST · строки 272–275

```
271 Захват лямбды — [&]
273 Объявляет — const FString* InstanceValue = PropertyHandle->GetInstanceMetaData(Key);
274 Возвращает (InstanceValue != nullptr) ? *InstanceValue : PropertyHandle->GetMetaData(Key)
```

<a id="sym-1082693"></a>

## SPropertyEditorNumeric::SupportsKeyboardFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 365 · function

```
bool SPropertyEditorNumeric::SupportsKeyboardFocus() const
```

AST · строки 365–368

```
367 Возвращает PrimaryWidget.IsValid() && PrimaryWidget->SupportsKeyboardFocus()
```

<a id="sym-1082694"></a>

## SPropertyEditorNumeric::OnFocusReceived

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 370 · function

```
FReply SPropertyEditorNumeric::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 370–374

```
373 Возвращает FReply::Handled().SetUserFocus(PrimaryWidget.ToSharedRef(), InFocusEvent.GetCause())
```

<a id="sym-1082695"></a>

## SPropertyEditorNumeric::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 376 · function

```
void SPropertyEditorNumeric::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 376–392

```
378 Объявляет — const FProperty* Property = PropertyEditor->GetProperty();
379 Объявляет — const bool bIsBitmask = (!Property->IsA(FFloatProperty::StaticClass()) && Property->HasMetaData(PropertyEditorConstants::MD_Bitmask));
380 Объявляет — const bool bIsNonEnumByte = (Property->IsA(FByteProperty::StaticClass()) && CastField<const FByteProperty>(Property)->Enum == NULL);
382 Если ( bIsNonEnumByte && !bIsBitmask )
384   Записывает в OutMinDesiredWidth значение 75.0f
385   Записывает в OutMaxDesiredWidth значение 75.0f
387 Иначе
389   Записывает в OutMinDesiredWidth значение 125.0f
390   Записывает в OutMaxDesiredWidth значение bIsBitmask ? 400.0f : 125.0f
```

<a id="sym-1082696"></a>

## SPropertyEditorNumeric::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 394 · function

```
bool SPropertyEditorNumeric::Supports(const TSharedRef<FPropertyEditor> & PropertyEditor)
```

AST · строки 394–404

```
396 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = PropertyEditor->GetPropertyNode();
398 Если (!PropertyNode->HasNodeFlags(EPropertyNodeFlags::EditInlineNew))
400   Возвращает TTypeToProperty<NumericType>::Match(PropertyEditor->GetProperty())
403 Возвращает false
```

<a id="sym-1082697"></a>

## SPropertyEditorNumeric::TTypeToProperty::Match

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 413 · function

```
bool SPropertyEditorNumeric::TTypeToProperty::Match(const FProperty * InProperty)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 413–413

```
413 Возвращает false
```

<a id="sym-1082698"></a>

## SPropertyEditorNumeric::TTypeToProperty::Match

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 419 · function

```
bool SPropertyEditorNumeric::TTypeToProperty::Match(const FProperty * InProperty)
```

AST · строки 419–419

```
419 Возвращает InProperty->IsA(FFloatProperty::StaticClass())
```

<a id="sym-1082699"></a>

## SPropertyEditorNumeric::TTypeToProperty::Match

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 425 · function

```
bool SPropertyEditorNumeric::TTypeToProperty::Match(const FProperty * InProperty)
```

AST · строки 425–425

```
425 Возвращает InProperty->IsA(FDoubleProperty::StaticClass())
```

<a id="sym-1082700"></a>

## SPropertyEditorNumeric::TTypeToProperty::Match

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 431 · function

```
bool SPropertyEditorNumeric::TTypeToProperty::Match(const FProperty * InProperty)
```

AST · строки 431–431

```
431 Возвращает InProperty->IsA(FInt8Property::StaticClass())
```

<a id="sym-1082701"></a>

## SPropertyEditorNumeric::TTypeToProperty::Match

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 437 · function

```
bool SPropertyEditorNumeric::TTypeToProperty::Match(const FProperty * InProperty)
```

AST · строки 437–437

```
437 Возвращает InProperty->IsA(FInt16Property::StaticClass())
```

<a id="sym-1082702"></a>

## SPropertyEditorNumeric::TTypeToProperty::Match

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 443 · function

```
bool SPropertyEditorNumeric::TTypeToProperty::Match(const FProperty * InProperty)
```

AST · строки 443–443

```
443 Возвращает InProperty->IsA(FIntProperty::StaticClass())
```

<a id="sym-1082703"></a>

## SPropertyEditorNumeric::TTypeToProperty::Match

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 449 · function

```
bool SPropertyEditorNumeric::TTypeToProperty::Match(const FProperty * InProperty)
```

AST · строки 449–449

```
449 Возвращает InProperty->IsA(FInt64Property::StaticClass())
```

<a id="sym-1082704"></a>

## SPropertyEditorNumeric::TTypeToProperty::Match

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 455 · function

```
bool SPropertyEditorNumeric::TTypeToProperty::Match(const FProperty * InProperty)
```

AST · строки 455–455

```
455 Возвращает (InProperty->IsA(FByteProperty::StaticClass()) && CastField<const FByteProperty>(InProperty)->Enum == NULL)
```

<a id="sym-1082705"></a>

## SPropertyEditorNumeric::TTypeToProperty::Match

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 461 · function

```
bool SPropertyEditorNumeric::TTypeToProperty::Match(const FProperty * InProperty)
```

AST · строки 461–461

```
461 Возвращает InProperty->IsA(FUInt16Property::StaticClass())
```

<a id="sym-1082706"></a>

## SPropertyEditorNumeric::TTypeToProperty::Match

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 467 · function

```
bool SPropertyEditorNumeric::TTypeToProperty::Match(const FProperty * InProperty)
```

AST · строки 467–467

```
467 Возвращает InProperty->IsA(FUInt32Property::StaticClass())
```

<a id="sym-1082707"></a>

## SPropertyEditorNumeric::TTypeToProperty::Match

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 473 · function

```
bool SPropertyEditorNumeric::TTypeToProperty::Match(const FProperty * InProperty)
```

AST · строки 473–473

```
473 Возвращает InProperty->IsA(FUInt64Property::StaticClass())
```

<a id="sym-1082708"></a>

## SPropertyEditorNumeric::OnGetValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 478 · function

```
TOptional<NumericType> SPropertyEditorNumeric::OnGetValue() const
```

AST · строки 478–490

```
480 Объявляет — NumericType NumericVal;
481 Объявляет — const TSharedRef< IPropertyHandle > PropertyHandle = PropertyEditor->GetPropertyHandle();
483 Если (PropertyHandle->GetValue( NumericVal ) == FPropertyAccess::Success )
485   Возвращает NumericVal
489 Возвращает TOptional<NumericType>()
```

<a id="sym-1082709"></a>

## SPropertyEditorNumeric::OnValueChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 492 · function

```
void SPropertyEditorNumeric::OnValueChanged(NumericType NewValue)
```

AST · строки 492–517

```
494 Если ( bIsUsingSlider )
496   Объявляет — const TSharedRef< IPropertyHandle > PropertyHandle = PropertyEditor->GetPropertyHandle();
498   Объявляет — NumericType OrgValue(0);
499   Если (PropertyHandle->GetValue(OrgValue) != FPropertyAccess::Fail)
502     Если (OrgValue == NewValue)
504       Завершает вызов без значения
509   Объявляет — EPropertyValueSetFlags::Type Flags = (EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable);
510   Вызывает PropertyHandle->SetValue( NewValue, Flags )
512   Если (TypeInterface.IsValid())
514     Вызывает TypeInterface->SetupFixedDisplay(NewValue)
```

<a id="sym-1082710"></a>

## SPropertyEditorNumeric::OnValueCommitted

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 519 · function

```
void SPropertyEditorNumeric::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 519–539

```
521 Объявляет — const TSharedRef< IPropertyHandle > PropertyHandle = PropertyEditor->GetPropertyHandle();
522 Объявляет — NumericType OrgValue(0);
526 Если (PropertyHandle->GetProperty())
528   Если (bIsUsingSlider || (PropertyHandle->GetValue(OrgValue) == FPropertyAccess::Fail || OrgValue != NewValue))
530     Вызывает PropertyHandle->SetValue(NewValue)
531     Записывает в LastSliderCommittedValue значение NewValue
534   Если (TypeInterface.IsValid())
536     Вызывает TypeInterface->SetupFixedDisplay(NewValue)
```

<a id="sym-1082711"></a>

## SPropertyEditorNumeric::OnUndeterminedValueCommitted

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 541 · function

```
void SPropertyEditorNumeric::OnUndeterminedValueCommitted(FText NewValue,ETextCommit::Type CommitType)
```

AST · строки 541–564

```
543 Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle = PropertyEditor->GetPropertyHandle();
544 Объявляет — const FString NewValueString = NewValue.ToString();
545 Объявляет — TArray<FString> PerObjectValues;
548 Вызывает PropertyHandle->GetPerObjectValues(PerObjectValues)
550 Перебор — for (auto& Value : PerObjectValues)
552   Объявляет — NumericType OldNumericValue;
553   Вызывает TTypeFromString<NumericType>::FromString(OldNumericValue, *Value)
554   Объявляет — const FString ReplacedNewValueString = NewValueString.Replace(*PropertyEditorConstants::DefaultUndeterminedText.ToString(), *Value);
555   Объявляет — TOptional<NumericType> NewNumericValue = TypeInterface->FromString(ReplacedNewValueString, OldNumericValue);
557   Если (NewNumericValue.IsSet())
559     Записывает в Value значение TTypeToString<NumericType>::ToString(NewNumericValue.GetValue())
563 Вызывает PropertyHandle->SetPerObjectValues(PerObjectValues)
```

<a id="sym-1082712"></a>

## SPropertyEditorNumeric::OnBeginSliderMovement

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 569 · function

```
void SPropertyEditorNumeric::OnBeginSliderMovement()
```

AST · строки 569–577

```
571 Записывает в bIsUsingSlider значение true
573 Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle = PropertyEditor->GetPropertyHandle();
574 Вызывает PropertyHandle->GetValue(LastSliderCommittedValue)
576 Вызывает GEditor->BeginTransaction(TEXT("PropertyEditor"), FText::Format(NSLOCTEXT("PropertyEditor", "SetNumericPropertyTransaction", "Edit {0}"), PropertyEditor->GetDisplayName()), nullptr /** PropertyEditor->GetPropertyHandle()->GetProperty() */ )
```

<a id="sym-1082713"></a>

## SPropertyEditorNumeric::OnEndSliderMovement

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 583 · function

```
void SPropertyEditorNumeric::OnEndSliderMovement(NumericType NewValue)
```

AST · строки 583–598

```
585 Записывает в bIsUsingSlider значение false
589 Если (LastSliderCommittedValue != NewValue)
591   Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle = PropertyEditor->GetPropertyHandle();
592   Вызывает PropertyHandle->SetValue(NewValue)
594 Иначе
596   Вызывает GEditor->EndTransaction()
```

<a id="sym-1082714"></a>

## SPropertyEditorNumeric::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 601 · function

```
bool SPropertyEditorNumeric::CanEdit() const
```

AST · строки 601–604

```
603 Возвращает PropertyEditor.IsValid() ? !PropertyEditor->IsEditConst() : true
```

<a id="sym-1082715"></a>

## SPropertyEditorNumeric::TBitmaskValueHelpers::BitwiseAND

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 618 · function

```
T SPropertyEditorNumeric::TBitmaskValueHelpers::BitwiseAND(T Base,T Mask)
```

AST · строки 618–618

```
618 Возвращает Base & Mask
```

<a id="sym-1082716"></a>

## SPropertyEditorNumeric::TBitmaskValueHelpers::BitwiseXOR

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 619 · function

```
T SPropertyEditorNumeric::TBitmaskValueHelpers::BitwiseXOR(T Base,T Mask)
```

AST · строки 619–619

```
619 Возвращает Base ^ Mask
```

<a id="sym-1082717"></a>

## SPropertyEditorNumeric::TBitmaskValueHelpers::LeftShift

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 621 · function

```
T SPropertyEditorNumeric::TBitmaskValueHelpers::LeftShift(T Base,U Shift)
```

AST · строки 621–621

```
621 Возвращает Base << Shift
```

<a id="sym-1082718"></a>

## SPropertyEditorNumeric::TBitmaskValueHelpers::BitwiseAND

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 628 · function

```
float SPropertyEditorNumeric::TBitmaskValueHelpers::BitwiseAND(float Base,float Mask)
```

AST · строки 628–628

```
628 Возвращает 0.0f
```

<a id="sym-1082719"></a>

## SPropertyEditorNumeric::TBitmaskValueHelpers::BitwiseXOR

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 629 · function

```
float SPropertyEditorNumeric::TBitmaskValueHelpers::BitwiseXOR(float Base,float Mask)
```

AST · строки 629–629

```
629 Возвращает 0.0f
```

<a id="sym-1082720"></a>

## SPropertyEditorNumeric::TBitmaskValueHelpers::LeftShift

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 631 · function

```
float SPropertyEditorNumeric::TBitmaskValueHelpers::LeftShift(float Base,U Shift)
```

AST · строки 631–631

```
631 Возвращает 0.0f
```

<a id="sym-1082721"></a>

## SPropertyEditorNumeric::TBitmaskValueHelpers::BitwiseAND

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 638 · function

```
double SPropertyEditorNumeric::TBitmaskValueHelpers::BitwiseAND(double Base,double Mask)
```

AST · строки 638–638

```
638 Возвращает 0.0f
```

<a id="sym-1082722"></a>

## SPropertyEditorNumeric::TBitmaskValueHelpers::BitwiseXOR

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 639 · function

```
double SPropertyEditorNumeric::TBitmaskValueHelpers::BitwiseXOR(double Base,double Mask)
```

AST · строки 639–639

```
639 Возвращает 0.0f
```

<a id="sym-1082723"></a>

## SPropertyEditorNumeric::TBitmaskValueHelpers::LeftShift

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorNumeric.h, строка 641 · function

```
double SPropertyEditorNumeric::TBitmaskValueHelpers::LeftShift(double Base,U Shift)
```

AST · строки 641–641

```
641 Возвращает 0.0f
```

<a id="sym-1082724"></a>

## SPropertyEditorOptional::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.cpp, строка 19 · function

```
void SPropertyEditorOptional::Construct(const FArguments & InArgs,const TSharedRef<FPropertyEditor> & InPropertyEditor,TSharedRef<IPropertyUtilities> InPropertyUtilities)
```

AST · строки 19–70

```
21 Записывает в MinDesiredWidth значение 0.0f
22 Записывает в MaxDesiredWidth значение 0.0f
23 Записывает в PropertyEditor значение InPropertyEditor
25 Объявляет — uint8* ValueAddress = nullptr;
26 Объявляет — TSharedRef<FPropertyNode> PropertyNode = InPropertyEditor->GetPropertyNode();
27 Объявляет — const FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(PropertyNode->GetProperty());
28 Объявляет — const FProperty* ValueProperty = OptionalProperty->GetValueProperty();
30 Если (ValueProperty->IsA(FObjectPropertyBase::StaticClass()) || ValueProperty->IsA(FInterfaceProperty::StaticClass()))
32   Записывает в ValueEditorWidget значение SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ PropertyEditorHelpers::MakePropertyButton(EPropertyButton::OptionalPick, InPropertyEditor) ]
40 Иначе
40   Если (PropertyNode->GetSingleReadAddress(ValueAddress) == FPropertyAccess::MultipleValues)
43     Вызывает MultiselectOptions.Add(MakeShareable( new FText(LOCTEXT("OptionalMultiselect_Multiple", "Multiple States"))))
44     Вызывает MultiselectOptions.Add(MakeShareable( new FText(LOCTEXT("OptionalMultiselect_Value", "Set all to Value"))))
45     Вызывает MultiselectOptions.Add(MakeShareable( new FText(LOCTEXT("OptionalMultiselect_None", "Set all to None"))))
47     Операция — SAssignNew(ValueEditorWidget, SComboBox<TSharedPtr<FText>>) .OptionsSource(&MultiselectOptions) .OnSelectionChanged(this, &SPropertyEditorOptional::OnOptionChanged) .OnGenerateWidget(this, &SPropertyEditorOptional::MakeWidgetForOption) .InitiallySelectedItem(MultiselectOptions[0]) [ SNew(STextBlock) .Text(*MultiselectOptions[0]) ]
57   Иначе
59     Записывает в ValueEditorWidget значение PropertyEditorHelpers::MakePropertyButton(EPropertyButton::OptionalSet, InPropertyEditor)
62 Операция — ChildSlot [ ValueEditorWidget.ToSharedRef() ]
67 Вызывает SetToolTipText(GetOptionalTooltipText())
69 Вызывает SetEnabled(TAttribute<bool>(this, &SPropertyEditorOptional::CanEdit))
```

<a id="sym-1082725"></a>

## SPropertyEditorOptional::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.cpp, строка 72 · function

```
bool SPropertyEditorOptional::Supports(const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

AST · строки 72–84

```
74 Объявляет — const TSharedRef<FPropertyNode> PropertyNode = InPropertyEditor->GetPropertyNode();
75 Объявляет — const FProperty* Property = InPropertyEditor->GetProperty();
77 Если (Property && !PropertyNode->HasNodeFlags(EPropertyNodeFlags::EditInlineNew) && Property->IsA<FOptionalProperty>())
80   Возвращает true
83 Возвращает false
```

<a id="sym-1082726"></a>

## SPropertyEditorOptional::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.cpp, строка 86 · function

```
void SPropertyEditorOptional::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 86–99

```
89 Если (MinDesiredWidth && MaxDesiredWidth)
91   Записывает в OutMinDesiredWidth значение MinDesiredWidth
92   Записывает в OutMaxDesiredWidth значение MaxDesiredWidth
94 Иначе
96   Записывает в OutMinDesiredWidth значение 170.0f
97   Записывает в OutMaxDesiredWidth значение 170.0f
```

<a id="sym-1082727"></a>

## SPropertyEditorOptional::GetOptionalTooltipText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.cpp, строка 101 · function

```
FText SPropertyEditorOptional::GetOptionalTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "RichOptionalTooltipText", "This is an optional property. It can either be `set`, which means it contains a `value` property, or it can be unset which means it contains nothing.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает LOCTEXT("RichOptionalTooltipText", "This is an optional property. It can either be `set`, which means it contains a `value` property, or it can be unset which means it contains nothing.")
```

<a id="sym-1082728"></a>

## SPropertyEditorOptional::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.cpp, строка 106 · function

```
bool SPropertyEditorOptional::CanEdit() const
```

AST · строки 106–109

```
108 Возвращает PropertyEditor.IsValid() ? !PropertyEditor->IsEditConst() : true
```

<a id="sym-1082729"></a>

## SPropertyEditorOptional::MakeWidgetForOption

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.cpp, строка 111 · function

```
TSharedRef<SWidget> SPropertyEditorOptional::MakeWidgetForOption(TSharedPtr<FText> InOption)
```

AST · строки 111–114

```
113 Возвращает SNew(STextBlock).Text(*InOption)
```

<a id="sym-1082730"></a>

## SPropertyEditorOptional::OnOptionChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.cpp, строка 116 · function

```
void SPropertyEditorOptional::OnOptionChanged(TSharedPtr<FText> NewOption,ESelectInfo::Type)
```

AST · строки 116–134

```
118 Объявляет — TSharedPtr<IPropertyHandleOptional> OptionalHandle = PropertyEditor->GetPropertyHandle()->AsOptional();
119 Если (!OptionalHandle.IsValid())
122   Завершает вызов без значения
125 Если (NewOption->EqualTo(*MultiselectOptions[1]) /*"Set all to Value"*/)
127   Вызывает OptionalHandle->ClearOptionalValue()
128   Вызывает OptionalHandle->SetOptionalValue(nullptr, nullptr)
130 Иначе
130   Если (NewOption->EqualTo(*MultiselectOptions[2]) /*"Set all to None"*/)
132     Вызывает OptionalHandle->ClearOptionalValue()
```

<a id="sym-1082731"></a>

## SPropertyEditorOptional::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.h, строка 36 · function

```
SPropertyEditorOptional::SLATE_BEGIN_ARGS(SPropertyEditorOptional)
```

AST · строки 36–38

```
37 Инициализирует — : _Font(FAppStyle::GetFontStyle(PropertyEditorConstants::PropertyFontStyle))
38 Пустое тело функции.
```

<a id="sym-1082732"></a>

## SPropertyEditorOptional::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.h, строка 39 · prototype

```
SPropertyEditorOptional::SLATE_ATTRIBUTE(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1082733"></a>

## SPropertyEditorOptional::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.h, строка 44 · prototype

```
void SPropertyEditorOptional::Construct(const FArguments & InArgs,const TSharedRef<FPropertyEditor> & InPropertyEditor,TSharedRef<IPropertyUtilities> InPropertyUtilities)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082724)

<a id="sym-1082734"></a>

## SPropertyEditorOptional::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.h, строка 46 · prototype

```
void SPropertyEditorOptional::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082726)

<a id="sym-1082735"></a>

## SPropertyEditorOptional::GetOptionalTooltipText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.h, строка 49 · prototype

```
FText SPropertyEditorOptional::GetOptionalTooltipText() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082727)

<a id="sym-1082736"></a>

## SPropertyEditorOptional::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.h, строка 52 · prototype

```
bool SPropertyEditorOptional::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082728)

Комментарий исходника

```
@return True if the property can be edited
```

<a id="sym-1082737"></a>

## SPropertyEditorOptional::MakeWidgetForOption

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.h, строка 54 · prototype

```
TSharedRef<SWidget> SPropertyEditorOptional::MakeWidgetForOption(TSharedPtr<FText> InOption)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082729)

<a id="sym-1082738"></a>

## SPropertyEditorOptional::OnOptionChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorOptional.h, строка 55 · prototype

```
void SPropertyEditorOptional::OnOptionChanged(TSharedPtr<FText> NewOption,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082730)

<a id="sym-1082739"></a>

## SPropertyEditorSceneDepthPicker::~SPropertyEditorSceneDepthPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSceneDepthPicker.cpp, строка 19 · function

```
SPropertyEditorSceneDepthPicker::~SPropertyEditorSceneDepthPicker()
```

AST · строки 19–26

```
21 Если (FActorPickerModeModule* ActorPickerMode = FModuleManager::Get().GetModulePtr<FActorPickerModeModule>("ActorPickerMode"))
24   Вызывает ActorPickerMode->EndActorPickingMode()
```

<a id="sym-1082740"></a>

## SPropertyEditorSceneDepthPicker::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSceneDepthPicker.cpp, строка 28 · function

```
void SPropertyEditorSceneDepthPicker::Construct(const FArguments & InArgs)
```

AST · строки 28–45

```
30 Записывает в OnSceneDepthLocationSelected значение InArgs._OnSceneDepthLocationSelected
32 Вызывает SButton::Construct( SButton::FArguments() .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .OnClicked(this, &SPropertyEditorSceneDepthPicker::OnClicked) .ContentPadding(4.0f) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable(false) [ SNew( SImage ) .Image( FAppStyle::GetBrush("Icons.EyeDropper") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] )
```

<a id="sym-1082741"></a>

## SPropertyEditorSceneDepthPicker::OnKeyDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSceneDepthPicker.cpp, строка 47 · function

```
FReply SPropertyEditorSceneDepthPicker::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 47–61

```
49 Если (InKeyEvent.GetKey() == EKeys::Escape)
51   Объявляет — FSceneDepthPickerModeModule& SceneDepthPickerMode = FModuleManager::Get().GetModuleChecked<FSceneDepthPickerModeModule>("SceneDepthPickerMode");
53   Если (SceneDepthPickerMode.IsInSceneDepthPickingMode())
55     Вызывает SceneDepthPickerMode.EndSceneDepthPickingMode()
56     Возвращает FReply::Handled()
60 Возвращает FReply::Unhandled()
```

<a id="sym-1082742"></a>

## SPropertyEditorSceneDepthPicker::SupportsKeyboardFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSceneDepthPicker.cpp, строка 63 · function

```
bool SPropertyEditorSceneDepthPicker::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-1082743"></a>

## SPropertyEditorSceneDepthPicker::OnClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSceneDepthPicker.cpp, строка 68 · function

```
FReply SPropertyEditorSceneDepthPicker::OnClicked()
```

AST · строки 68–82

```
70 Объявляет — FSceneDepthPickerModeModule& SceneDepthPickerMode = FModuleManager::Get().GetModuleChecked<FSceneDepthPickerModeModule>("SceneDepthPickerMode");
72 Если (SceneDepthPickerMode.IsInSceneDepthPickingMode())
74   Вызывает SceneDepthPickerMode.EndSceneDepthPickingMode()
76 Иначе
78   Вызывает SceneDepthPickerMode.BeginSceneDepthPickingMode(OnSceneDepthLocationSelected)
81 Возвращает FReply::Handled()
```

<a id="sym-1082744"></a>

## SPropertyEditorSceneDepthPicker::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSceneDepthPicker.h, строка 15 · function

```
SPropertyEditorSceneDepthPicker::SLATE_BEGIN_ARGS(SPropertyEditorSceneDepthPicker)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1082745"></a>

## SPropertyEditorSceneDepthPicker::SLATE_EVENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSceneDepthPicker.h, строка 17 · prototype

```
SPropertyEditorSceneDepthPicker::SLATE_EVENT(FOnSceneDepthLocationSelected,OnSceneDepthLocationSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1082746"></a>

## SPropertyEditorSceneDepthPicker::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSceneDepthPicker.h, строка 23 · prototype

```
void SPropertyEditorSceneDepthPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082740)

<a id="sym-1082747"></a>

## SPropertyEditorSceneDepthPicker::OnKeyDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSceneDepthPicker.h, строка 26 · prototype

```
FReply SPropertyEditorSceneDepthPicker::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082741)

Комментарий исходника

```
Begin SWidget interface
```

<a id="sym-1082748"></a>

## SPropertyEditorSceneDepthPicker::SupportsKeyboardFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSceneDepthPicker.h, строка 27 · prototype

```
bool SPropertyEditorSceneDepthPicker::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082742)

<a id="sym-1082749"></a>

## SPropertyEditorSceneDepthPicker::OnClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSceneDepthPicker.h, строка 32 · prototype

```
FReply SPropertyEditorSceneDepthPicker::OnClicked()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082743)

Комментарий исходника

```
Delegate for when the button is clicked
```

<a id="sym-1082750"></a>

## SPropertyEditorSet::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.cpp, строка 16 · function

```
void SPropertyEditorSet::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 16–33

```
18 Записывает в PropertyEditor значение InPropertyEditor
20 Объявляет — TAttribute<FText> TextAttr(this, &SPropertyEditorSet::GetSetTextValue);
22 Операция — ChildSlot .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(STextBlock) .Text(TextAttr) .Font(InArgs._Font) ]
30 Вызывает SetToolTipText(GetSetTooltipText())
32 Вызывает SetEnabled(TAttribute<bool>(this, &SPropertyEditorSet::CanEdit))
```

<a id="sym-1082751"></a>

## SPropertyEditorSet::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.cpp, строка 35 · function

```
bool SPropertyEditorSet::Supports(const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

AST · строки 35–47

```
37 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = InPropertyEditor->GetPropertyNode();
38 Объявляет — const FProperty* Property = InPropertyEditor->GetProperty();
40 Если (!PropertyNode->HasNodeFlags(EPropertyNodeFlags::EditInlineNew) && Property->IsA<FSetProperty>())
43   Возвращает true
46 Возвращает false
```

<a id="sym-1082752"></a>

## SPropertyEditorSet::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.cpp, строка 49 · function

```
void SPropertyEditorSet::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 49–53

```
51 Записывает в OutMinDesiredWidth значение 170.0f
52 Записывает в OutMaxDesiredWidth значение 170.0f
```

<a id="sym-1082753"></a>

## SPropertyEditorSet::GetSetTextValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.cpp, строка 55 · function

```
FText SPropertyEditorSet::GetSetTextValue() const
```

AST · строки 55–59

```
57 Вызывает check(PropertyEditor.IsValid())
58 Возвращает PropertyEditorHelpers::GetNumElementsText(LOCTEXT("SetText", "Set"), *PropertyEditor.Get())
```

<a id="sym-1082754"></a>

## SPropertyEditorSet::GetSetTooltipText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.cpp, строка 61 · function

```
FText SPropertyEditorSet::GetSetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "RichSetTooltipText", "Sets are unordered containers. Each element in a set must be unique.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает LOCTEXT("RichSetTooltipText", "Sets are unordered containers. Each element in a set must be unique.")
```

<a id="sym-1082755"></a>

## SPropertyEditorSet::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.cpp, строка 66 · function

```
bool SPropertyEditorSet::CanEdit() const
```

AST · строки 66–69

```
68 Возвращает PropertyEditor.IsValid() ? !PropertyEditor->IsEditConst() : true
```

<a id="sym-1082756"></a>

## SPropertyEditorSet::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.h, строка 19 · function

```
SPropertyEditorSet::SLATE_BEGIN_ARGS(SPropertyEditorSet)
```

AST · строки 19–21

```
20 Инициализирует — : _Font(FAppStyle::GetFontStyle(PropertyEditorConstants::PropertyFontStyle))
21 Пустое тело функции.
```

<a id="sym-1082757"></a>

## SPropertyEditorSet::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.h, строка 22 · prototype

```
SPropertyEditorSet::SLATE_ATTRIBUTE(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1082758"></a>

## SPropertyEditorSet::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.h, строка 27 · prototype

```
void SPropertyEditorSet::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082750)

<a id="sym-1082759"></a>

## SPropertyEditorSet::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.h, строка 29 · prototype

```
void SPropertyEditorSet::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082752)

<a id="sym-1082760"></a>

## SPropertyEditorSet::GetSetTextValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.h, строка 33 · prototype

```
FText SPropertyEditorSet::GetSetTextValue() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082753)

<a id="sym-1082761"></a>

## SPropertyEditorSet::GetSetTooltipText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.h, строка 34 · prototype

```
FText SPropertyEditorSet::GetSetTooltipText() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082754)

<a id="sym-1082762"></a>

## SPropertyEditorSet::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorSet.h, строка 37 · prototype

```
bool SPropertyEditorSet::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082755)

Комментарий исходника

```
@return True if the property can be edited
```

<a id="sym-1082763"></a>

## FPropertyEditorStructFilter::IsStructAllowed

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 24 · function

```
bool FPropertyEditorStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 24–42

```
26 Если (InStruct->IsA<UUserDefinedStruct>())
29   Возвращает MetaStruct == nullptr
32 Если (bExcludeBaseStruct && MetaStruct)
34   Если (InStruct == MetaStruct)
36     Возвращает false
41 Возвращает !MetaStruct || InStruct->IsChildOf(MetaStruct)
```

<a id="sym-1082764"></a>

## FPropertyEditorStructFilter::IsUnloadedStructAllowed

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 44 · function

```
bool FPropertyEditorStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

Результат определяет оператор == для левого операнда MetaStruct и правого операнда nullptr.

AST · строки 44–48

```
47 Возвращает MetaStruct == nullptr
```

<a id="sym-1082765"></a>

## SPropertyEditorStruct::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 51 · function

```
void SPropertyEditorStruct::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 51–55

```
53 Записывает в OutMinDesiredWidth значение 125.0f
54 Записывает в OutMaxDesiredWidth значение 400.0f
```

<a id="sym-1082766"></a>

## SPropertyEditorStruct::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 57 · function

```
bool SPropertyEditorStruct::Supports(const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 57–69

```
59 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = InPropertyEditor->GetPropertyNode();
60 Объявляет — const FProperty* Property = InPropertyEditor->GetProperty();
61 Объявляет — int32 ArrayIndex = PropertyNode->GetArrayIndex();
63 Если (Supports(Property) && ((ArrayIndex == -1 && Property->ArrayDim == 1) || (ArrayIndex > -1 && Property->ArrayDim > 0)))
65   Возвращает true
68 Возвращает false
```

<a id="sym-1082767"></a>

## SPropertyEditorStruct::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 71 · function

```
bool SPropertyEditorStruct::Supports(const FProperty * InProperty)
```

AST · строки 71–75

```
73 Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InProperty);
74 Возвращает ObjectProperty && ObjectProperty->PropertyClass && ObjectProperty->PropertyClass->IsChildOf(UScriptStruct::StaticClass())
```

<a id="sym-1082768"></a>

## SPropertyEditorStruct::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 77 · function

```
void SPropertyEditorStruct::Construct(const FArguments & InArgs,const TSharedPtr<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 77–146

```
79 Записывает в PropertyEditor значение InPropertyEditor
81 Если (PropertyEditor.IsValid())
83   Объявляет — const TSharedRef<FPropertyNode> PropertyNode = PropertyEditor->GetPropertyNode();
84   Объявляет — FProperty* const Property = PropertyNode->GetProperty();
85   Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
88     Записывает в MetaStruct значение nullptr
90     Объявляет — const FString& MetaStructName = Property->GetOwnerProperty()->GetMetaData(TEXT("MetaStruct"));
91     Если (!MetaStructName.IsEmpty())
93       Записывает в MetaStruct значение UClass::TryFindTypeSlow<UScriptStruct>(MetaStructName, EFindFirstObjectOptions::EnsureIfAmbiguous)
94       Если (!MetaStruct)
96         Записывает в MetaStruct значение LoadObject<UScriptStruct>(nullptr, *MetaStructName)
101   Иначе
103     Вызывает check(false)
106   Записывает в bAllowNone значение !(Property->PropertyFlags & CPF_NoClear)
107   Записывает в bShowViewOptions значение Property->GetOwnerProperty()->HasMetaData(TEXT("HideViewOptions")) ? false : true
108   Записывает в bShowTree значение Property->GetOwnerProperty()->HasMetaData(TEXT("ShowTreeView"))
109   Записывает в bShowDisplayNames значение Property->GetOwnerProperty()->HasMetaData(TEXT("ShowDisplayNames"))
110   Объявляет — static const FName NAME_ExcludeBaseStruct = "ExcludeBaseStruct";
111   Записывает в bExcludeBaseStruct значение Property->GetOwnerProperty()->HasMetaData(NAME_ExcludeBaseStruct)
113 Иначе
115   Вызывает check(InArgs._SelectedStruct.IsSet())
116   Вызывает check(InArgs._OnSetStruct.IsBound())
118   Записывает в MetaStruct значение InArgs._MetaStruct
119   Записывает в bAllowNone значение InArgs._AllowNone
120   Записывает в bShowViewOptions значение InArgs._ShowViewOptions
121   Записывает в bShowTree значение InArgs._ShowTree
122   Записывает в bShowDisplayNames значение InArgs._ShowDisplayNames
123   Записывает в bExcludeBaseStruct значение InArgs._bExcludeBaseStruct
125   Записывает в SelectedStruct значение InArgs._SelectedStruct
126   Записывает в OnSetStruct значение InArgs._OnSetStruct
129 Операция — SAssignNew(ComboButton, SComboButton) .OnGetMenuContent(this, &SPropertyEditorStruct::GenerateStructPicker) .ContentPadding(FMargin(2.0f, 2.0f)) .ToolTipText(this, &SPropertyEditorStruct::GetDisplayValue) .ButtonContent() [ SNew(STextBlock) .Text(this, &SPropertyEditorStruct::GetDisplayValue) .Font(InArgs._Font) ]
140 Операция — ChildSlot [ ComboButton.ToSharedRef() ]
145 Вызывает SetEnabled(TAttribute<bool>(this, &SPropertyEditorStruct::CanEdit))
```

<a id="sym-1082769"></a>

## SPropertyEditorStruct::GetDisplayValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 148 · function

```
FText SPropertyEditorStruct::GetDisplayValue() const
```

AST · строки 148–187

```
150 Объявляет — static bool bIsReentrant = false;
152 Объявляет — auto GetStructDisplayName = [this](const UObject* InObject) -> FText { if (const UScriptStruct* Struct = Cast<UScriptStruct>(InObject)) { return bShowDisplayNames ? Struct->GetDisplayNameText() : FText::AsCultureInvariant(Struct->GetName()); } return LOCTEXT("None", "None"); };
164 Если (!bIsReentrant)
166   Объявляет — TGuardValue<bool> Guard(bIsReentrant, true);
168   Если (PropertyEditor.IsValid())
170     Объявляет — UObject* ObjectValue = NULL;
171     Объявляет — FPropertyAccess::Result Result = PropertyEditor->GetPropertyHandle()->GetValue(ObjectValue);
173     Если (Result == FPropertyAccess::Success && ObjectValue != NULL)
175       Возвращает GetStructDisplayName(ObjectValue)
178     Возвращает FText::AsCultureInvariant(FPaths::GetBaseFilename(PropertyEditor->GetValueAsString()))
181   Возвращает GetStructDisplayName(SelectedStruct.Get())
183 Иначе
185   Возвращает FText::GetEmpty()
```

<a id="sym-1082770"></a>

## SPropertyEditorStruct::GetDisplayValue::__anonf0cdedcf0102

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 153 · function

```
FText SPropertyEditorStruct::GetDisplayValue::__anonf0cdedcf0102(const UObject* InObject)
```

Лямбда AST · строки 153–161

```
152 Захват лямбды — [this]
154 Если (const UScriptStruct* Struct = Cast<UScriptStruct>(InObject))
156   Возвращает bShowDisplayNames ? Struct->GetDisplayNameText() : FText::AsCultureInvariant(Struct->GetName())
160 Возвращает LOCTEXT("None", "None")
```

<a id="sym-1082771"></a>

## SPropertyEditorStruct::GenerateStructPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 189 · function

```
TSharedRef<SWidget> SPropertyEditorStruct::GenerateStructPicker()
```

AST · строки 189–221

```
191 Объявляет — FStructViewerInitializationOptions Options;
192 Записывает в Options.bShowUnloadedStructs значение true
193 Записывает в Options.bShowNoneOption значение bAllowNone
195 Если (PropertyEditor.IsValid())
197   Записывает в Options.PropertyHandle значение PropertyEditor->GetPropertyHandle()
200 Объявляет — TSharedRef<FPropertyEditorStructFilter> StructFilter = MakeShared<FPropertyEditorStructFilter>();
201 Записывает в Options.StructFilter значение StructFilter
202 Записывает в StructFilter->MetaStruct значение MetaStruct
203 Записывает в StructFilter->bExcludeBaseStruct значение bExcludeBaseStruct
204 Записывает в Options.NameTypeToDisplay значение (bShowDisplayNames ? EStructViewerNameTypeToDisplay::DisplayName : EStructViewerNameTypeToDisplay::StructName)
205 Записывает в Options.DisplayMode значение bShowTree ? EStructViewerDisplayMode::TreeView : EStructViewerDisplayMode::ListView
206 Записывает в Options.bAllowViewOptions значение bShowViewOptions
208 Объявляет — FOnStructPicked OnPicked(FOnStructPicked::CreateRaw(this, &SPropertyEditorStruct::OnStructPicked));
210 Возвращает SNew(SBox) .WidthOverride(280.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(500.0f) [ FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer").CreateStructViewer(Options, OnPicked) ] ]
```

<a id="sym-1082772"></a>

## SPropertyEditorStruct::OnStructPicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 223 · function

```
void SPropertyEditorStruct::OnStructPicked(const UScriptStruct * InStruct)
```

AST · строки 223–227

```
225 Вызывает SendToObjects(InStruct ? InStruct->GetPathName() : TEXT("None"))
226 Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-1082773"></a>

## SPropertyEditorStruct::SendToObjects

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 229 · function

```
void SPropertyEditorStruct::SendToObjects(const FString & NewValue)
```

AST · строки 229–249

```
231 Если (PropertyEditor.IsValid())
233   Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle = PropertyEditor->GetPropertyHandle();
234   Вызывает PropertyHandle->SetValueFromFormattedString(NewValue)
236 Иначе
236   Если (!NewValue.IsEmpty() && NewValue != TEXT("None"))
238     Объявляет — const UScriptStruct* NewStruct = FindObject<UScriptStruct>(nullptr, *NewValue);
239     Если (!NewStruct)
241       Записывает в NewStruct значение LoadObject<UScriptStruct>(nullptr, *NewValue)
243     Вызывает OnSetStruct.Execute(NewStruct)
245   Иначе
247     Вызывает OnSetStruct.Execute(nullptr)
```

<a id="sym-1082774"></a>

## SPropertyEditorStruct::OnDragEnter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 251 · function

```
void SPropertyEditorStruct::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 251–291

```
253 Объявляет — TSharedPtr<FAssetDragDropOp> UnloadedStructOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
254 Если (UnloadedStructOp.IsValid())
256   Объявляет — FString AssetPath;
257   Объявляет — FString PathName;
260   Если (UnloadedStructOp->HasAssets())
262     Записывает в AssetPath значение UnloadedStructOp->GetAssets()[0].GetObjectPathString()
264   Иначе
264     Если (UnloadedStructOp->HasAssetPaths())
266       Записывает в AssetPath значение UnloadedStructOp->GetAssetPaths()[0]
270   Объявляет — UObject* Object = FindObject<UObject>(nullptr, *AssetPath);
271   Если (Object == nullptr)
274     Вызывает GWarn->BeginSlowTask(LOCTEXT("OnDrop_LoadPackage", "Fully Loading Package For Drop"), true, false)
276     Записывает в Object значение LoadObject<UObject>(nullptr, *AssetPath)
278     Вызывает GWarn->EndSlowTask()
281   Если (const UScriptStruct* Struct = Cast<UScriptStruct>(Object))
284     Вызывает UnloadedStructOp->SetToolTip(FText::GetEmpty(), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
286   Иначе
288     Вызывает UnloadedStructOp->SetToolTip(FText::GetEmpty(), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
```

<a id="sym-1082775"></a>

## SPropertyEditorStruct::OnDragLeave

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 293 · function

```
void SPropertyEditorStruct::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 293–300

```
295 Объявляет — TSharedPtr<FAssetDragDropOp> UnloadedStructOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
296 Если (UnloadedStructOp.IsValid())
298   Вызывает UnloadedStructOp->ResetToDefaultToolTip()
```

<a id="sym-1082776"></a>

## SPropertyEditorStruct::OnDrop

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 302 · function

```
FReply SPropertyEditorStruct::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 302–341

```
304 Объявляет — TSharedPtr<FAssetDragDropOp> UnloadedStructOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
305 Если (UnloadedStructOp.IsValid())
307   Объявляет — FString AssetPath;
310   Если (UnloadedStructOp->HasAssets())
312     Записывает в AssetPath значение UnloadedStructOp->GetAssets()[0].GetObjectPathString()
314   Иначе
314     Если (UnloadedStructOp->HasAssetPaths())
316       Записывает в AssetPath значение UnloadedStructOp->GetAssetPaths()[0]
320   Объявляет — UObject* Object = FindObject<UObject>(nullptr, *AssetPath);
321   Если (Object == nullptr)
324     Вызывает GWarn->BeginSlowTask(LOCTEXT("OnDrop_LoadPackage", "Fully Loading Package For Drop"), true, false)
326     Записывает в Object значение LoadObject<UObject>(nullptr, *AssetPath)
328     Вызывает GWarn->EndSlowTask()
331   Если (const UScriptStruct* Struct = Cast<UScriptStruct>(Object))
334     Вызывает SendToObjects(Struct->GetPathName())
337   Возвращает FReply::Handled()
340 Возвращает FReply::Unhandled()
```

<a id="sym-1082777"></a>

## SPropertyEditorStruct::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.cpp, строка 344 · function

```
bool SPropertyEditorStruct::CanEdit() const
```

AST · строки 344–347

```
346 Возвращает PropertyEditor.IsValid() ? !PropertyEditor->IsEditConst() : true
```

<a id="sym-1082778"></a>

## SPropertyEditorStruct::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 25 · function

```
SPropertyEditorStruct::SLATE_BEGIN_ARGS(SPropertyEditorStruct)
```

AST · строки 25–31

```
26 Инициализирует — : _Font(FAppStyle::GetFontStyle(PropertyEditorConstants::PropertyFontStyle)) , _MetaStruct(nullptr) , _AllowNone(true) , _ShowDisplayNames(false) , _bExcludeBaseStruct(false)
31 Пустое тело функции.
```

<a id="sym-1082779"></a>

## SPropertyEditorStruct::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 32 · prototype

```
SPropertyEditorStruct::SLATE_ARGUMENT(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1082780"></a>

## SPropertyEditorStruct::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 54 · prototype

```
bool SPropertyEditorStruct::Supports(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082767)

<a id="sym-1082781"></a>

## SPropertyEditorStruct::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 56 · prototype

```
void SPropertyEditorStruct::Construct(const FArguments & InArgs,const TSharedPtr<class FPropertyEditor> & InPropertyEditor=nullptr)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082768)

<a id="sym-1082782"></a>

## SPropertyEditorStruct::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 58 · prototype

```
void SPropertyEditorStruct::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082765)

<a id="sym-1082783"></a>

## SPropertyEditorStruct::SendToObjects

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 61 · prototype

```
void SPropertyEditorStruct::SendToObjects(const FString & NewValue)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082773)

<a id="sym-1082784"></a>

## SPropertyEditorStruct::OnDragEnter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 63 · prototype

```
void SPropertyEditorStruct::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082774)

<a id="sym-1082785"></a>

## SPropertyEditorStruct::OnDragLeave

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 64 · prototype

```
void SPropertyEditorStruct::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082775)

<a id="sym-1082786"></a>

## SPropertyEditorStruct::OnDrop

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 65 · prototype

```
FReply SPropertyEditorStruct::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082776)

<a id="sym-1082787"></a>

## SPropertyEditorStruct::GenerateStructPicker

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 72 · prototype

```
TSharedRef<SWidget> SPropertyEditorStruct::GenerateStructPicker()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082771)

Комментарий исходника

```
Generates a struct picker with a filter to show only structs allowed to be selected. 

@return The Struct Picker widget.
```

<a id="sym-1082788"></a>

## SPropertyEditorStruct::OnStructPicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 79 · prototype

```
void SPropertyEditorStruct::OnStructPicked(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082772)

Комментарий исходника

```
Callback function from the Struct Picker for when a struct is picked.

@param InStruct		The struct picked in the Struct Picker
```

<a id="sym-1082789"></a>

## SPropertyEditorStruct::GetDisplayValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 84 · prototype

```
FText SPropertyEditorStruct::GetDisplayValue() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082769)

Комментарий исходника

```
Gets the active display value
```

<a id="sym-1082790"></a>

## SPropertyEditorStruct::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorStruct.h, строка 86 · prototype

```
bool SPropertyEditorStruct::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082777)

<a id="sym-1082791"></a>

## SPropertyEditorTableRow::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 27 · function

```
void SPropertyEditorTableRow::Construct(const FArguments & InArgs,const TSharedRef<FPropertyEditor> & InPropertyEditor,const TSharedRef<class IPropertyUtilities> & InPropertyUtilities,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 27–39

```
29 Записывает в PropertyEditor значение InPropertyEditor
30 Записывает в PropertyUtilities значение InPropertyUtilities
31 Записывает в OnMiddleClicked значение InArgs._OnMiddleClicked
32 Записывает в ConstructExternalColumnCell значение InArgs._ConstructExternalColumnCell
34 Записывает в PropertyPath значение FPropertyNode::CreatePropertyPath( PropertyEditor->GetPropertyNode() )
36 Вызывает this->SetToolTipText(PropertyEditor->GetToolTipText())
37 Вызывает this->SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SPropertyEditorTableRow::OnGetRowVisibility))
38 Вызывает SMultiColumnTableRow< TSharedPtr<FPropertyNode*> >::Construct( FSuperRowType::FArguments().Style(&FAppStyle::GetWidgetStyle<FTableRowStyle>("PropertyWindow.PropertyRow")), InOwnerTable )
```

<a id="sym-1082792"></a>

## SPropertyEditorTableRow::GenerateWidgetForColumn

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 41 · function

```
TSharedRef<SWidget> SPropertyEditorTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 41–57

```
43 Если (ColumnName == PropertyTreeConstants::ColumnId_Name)
45   Возвращает ConstructNameColumnWidget()
47 Иначе
47   Если (ColumnName == PropertyTreeConstants::ColumnId_Property)
49     Возвращает ConstructValueColumnWidget()
51   Иначе
51     Если ( ConstructExternalColumnCell.IsBound() )
53       Возвращает ConstructExternalColumnCell.Execute( ColumnName, SharedThis( this ) )
56 Возвращает SNew(STextBlock).Text(NSLOCTEXT("PropertyEditor", "UnknownColumnId", "Unknown Column Id"))
```

<a id="sym-1082793"></a>

## SPropertyEditorTableRow::OnGetRowVisibility

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 59 · function

```
EVisibility SPropertyEditorTableRow::OnGetRowVisibility() const
```

AST · строки 59–67

```
61 Если (PropertyEditor->IsOnlyVisibleWhenEditConditionMet() && !PropertyEditor->IsEditConditionMet())
63   Возвращает EVisibility::Collapsed
66 Возвращает EVisibility::Visible
```

<a id="sym-1082794"></a>

## SPropertyEditorTableRow::ConstructNameColumnWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 69 · function

```
TSharedRef<SWidget> SPropertyEditorTableRow::ConstructNameColumnWidget()
```

AST · строки 69–98

```
71 Объявляет — TSharedRef< SHorizontalBox > NameColumnWidget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( FMargin( 0.0f, 1.0f, 0.0f, 1.0f ) ) .VAlign(VAlign_Center) [ SNew(SExpanderArrow, SharedThis( this ) ) ] +SHorizontalBox::Slot() .Padding( FMargin( 0.0f, 1.0f, 0.0f, 1.0f ) ) .AutoWidth() .VAlign(VAlign_Center) [ SNew( SEditConditionWidget ) .EditConditionValue(PropertyEditor.ToSharedRef(), &FPropertyEditor::IsEditConditionMet) .OnEditConditionValueChanged_Lambda([this](bool bValue) { PropertyEditor->ToggleEditConditionState(); }) .Visibility_Lambda([this]() { return PropertyEditor->SupportsEditConditionToggle() ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew( SPropertyNameWidget, PropertyEditor ) .OnDoubleClicked( this, &SPropertyEditorTableRow::OnNameDoubleClicked ) ];
97 Возвращает NameColumnWidget
```

<a id="sym-1082795"></a>

## SPropertyEditorTableRow::ConstructNameColumnWidget::__anon8635f5aa0102

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 87 · function

```
SPropertyEditorTableRow::ConstructNameColumnWidget::__anon8635f5aa0102(bool bValue)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [this]
87 Вызывает PropertyEditor->ToggleEditConditionState()
```

<a id="sym-1082796"></a>

## SPropertyEditorTableRow::ConstructNameColumnWidget::__anon8635f5aa0202

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 88 · function

```
SPropertyEditorTableRow::ConstructNameColumnWidget::__anon8635f5aa0202()
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [this]
88 Возвращает PropertyEditor->SupportsEditConditionToggle() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1082797"></a>

## SPropertyEditorTableRow::ConstructValueColumnWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 101 · function

```
TSharedRef<SWidget> SPropertyEditorTableRow::ConstructValueColumnWidget()
```

AST · строки 101–162

```
103 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox) .IsEnabled( PropertyEditor.ToSharedRef(), &FPropertyEditor::IsPropertyEditingEnabled );
107 Записывает в ValueEditorWidget значение ConstructPropertyEditorWidget()
109 Операция — HorizontalBox->AddSlot() .FillWidth(1) // Fill the entire width if possible .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(20.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth( MinWidth ) .MaxDesiredWidth( MaxWidth ) [ ValueEditorWidget.ToSharedRef() ] ]
124 Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew( SButton ) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .Visibility( this, &SPropertyEditorTableRow::OnGetFavoritesVisibility ) .OnClicked( this, &SPropertyEditorTableRow::OnToggleFavoriteClicked ) .ContentPadding(0.0f) [ SNew( SImage ) .Image( this, &SPropertyEditorTableRow::OnGetFavoriteImage ) ] ]
140 Объявляет — TArray< TSharedRef<SWidget> > RequiredButtons;
141 Вызывает PropertyEditorHelpers::MakeRequiredPropertyButtons( PropertyEditor.ToSharedRef(), /*OUT*/RequiredButtons, TArray<EPropertyButton::Type>(), false )
143 Цикл — for( int32 ButtonIndex = 0; ButtonIndex < RequiredButtons.Num(); ++ButtonIndex )
145   Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( 2.0f, 1.0f ) [ RequiredButtons[ButtonIndex] ]
155 Возвращает SNew(SBorder) .Padding( FMargin( 0.0f, 1.0f, 0.0f, 1.0f ) ) .BorderImage_Static( &PropertyEditorConstants::GetOverlayBrush, PropertyEditor.ToSharedRef() ) .VAlign(VAlign_Fill) [ HorizontalBox ]
```

<a id="sym-1082798"></a>

## SPropertyEditorTableRow::OnMouseButtonUp

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 164 · function

```
FReply SPropertyEditorTableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 164–175

```
166 Объявляет — FReply Reply = FReply::Unhandled();
168 Если ( MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton && OnMiddleClicked.IsBound() )
170   Вызывает OnMiddleClicked.Execute( PropertyPath.ToSharedRef() )
171   Записывает в Reply значение FReply::Handled()
174 Возвращает Reply
```

<a id="sym-1082799"></a>

## SPropertyEditorTableRow::GetPropertyPath

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 177 · function

```
TSharedPtr<FPropertyPath> SPropertyEditorTableRow::GetPropertyPath() const
```

Возвращает результат PropertyPath.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает PropertyPath.ToSharedRef()
```

<a id="sym-1082800"></a>

## SPropertyEditorTableRow::IsCursorHovering

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 183 · function

```
bool SPropertyEditorTableRow::IsCursorHovering() const
```

Возвращает результат SWidget::IsHovered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает SWidget::IsHovered()
```

<a id="sym-1082801"></a>

## SPropertyEditorTableRow::OnGetFavoritesVisibility

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 189 · function

```
EVisibility SPropertyEditorTableRow::OnGetFavoritesVisibility() const
```

AST · строки 189–197

```
191 Если ( PropertyUtilities->AreFavoritesEnabled() && (!PropertyEditor->IsChildOfFavorite()) )
193   Возвращает EVisibility::Visible
196 Возвращает EVisibility::Collapsed
```

<a id="sym-1082802"></a>

## SPropertyEditorTableRow::OnToggleFavoriteClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 199 · function

```
FReply SPropertyEditorTableRow::OnToggleFavoriteClicked()
```

AST · строки 199–203

```
201 Вызывает PropertyEditor->ToggleFavorite()
202 Возвращает FReply::Handled()
```

<a id="sym-1082803"></a>

## SPropertyEditorTableRow::OnGetFavoriteImage

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 205 · function

```
const FSlateBrush * SPropertyEditorTableRow::OnGetFavoriteImage() const
```

AST · строки 205–213

```
207 Если ( PropertyEditor->IsFavorite() )
209   Возвращает FAppStyle::GetBrush(TEXT("Icons.Star"))
212 Возвращает FAppStyle::GetBrush(TEXT("PropertyWindow.Favorites_Disabled"))
```

<a id="sym-1082804"></a>

## SPropertyEditorTableRow::OnNameDoubleClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 215 · function

```
FReply SPropertyEditorTableRow::OnNameDoubleClicked()
```

AST · строки 215–236

```
217 Объявляет — FReply Reply = FReply::Unhandled();
219 Если ( ValueEditorWidget.IsValid() )
222   Объявляет — FWidgetPath EditableWidgetPath;
223   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked( ValueEditorWidget.ToSharedRef(), EditableWidgetPath )
226   Вызывает FSlateApplication::Get().SetKeyboardFocus( EditableWidgetPath, EFocusCause::SetDirectly )
227   Записывает в Reply значение FReply::Handled()
229 Иначе
229   Если ( DoesItemHaveChildren() )
231     Вызывает ToggleExpansion()
232     Записывает в Reply значение FReply::Handled()
235 Возвращает Reply
```

<a id="sym-1082805"></a>

## SPropertyEditorTableRow::ConstructPropertyEditorWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.cpp, строка 238 · function

```
TSharedRef<SWidget> SPropertyEditorTableRow::ConstructPropertyEditorWidget()
```

AST · строки 238–354

```
240 Объявляет — TSharedPtr<SWidget> PropertyWidget;
241 Объявляет — const FProperty* const Property = PropertyEditor->GetProperty();
243 Объявляет — const TSharedRef< FPropertyEditor > PropertyEditorRef = PropertyEditor.ToSharedRef();
244 Объявляет — const TSharedRef< IPropertyUtilities > PropertyUtilitiesRef = PropertyUtilities.ToSharedRef();
246 Объявляет — float MinDesiredWidth = 0.0f;
247 Объявляет — float MaxDesiredWidth = 0.0f;
249 Если ( Property )
252   Если ( SPropertyEditorNumeric<float>::Supports(PropertyEditorRef) )
254     Объявляет — TSharedRef<SPropertyEditorNumeric<float>> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<float>, PropertyEditorRef );
255     Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
257   Иначе
257     Если (SPropertyEditorNumeric<int8>::Supports(PropertyEditorRef))
259       Объявляет — TSharedRef<SPropertyEditorNumeric<int8>> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<int8>, PropertyEditorRef );
260       Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
262     Иначе
262       Если (SPropertyEditorNumeric<int16>::Supports(PropertyEditorRef))
264         Объявляет — TSharedRef<SPropertyEditorNumeric<int16>> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<int16>, PropertyEditorRef );
265         Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
267       Иначе
267         Если (SPropertyEditorNumeric<int32>::Supports(PropertyEditorRef))
269           Объявляет — TSharedRef<SPropertyEditorNumeric<int32>> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<int32>, PropertyEditorRef );
270           Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
272         Иначе
272           Если ( SPropertyEditorNumeric<int64>::Supports(PropertyEditorRef) )
274             Объявляет — TSharedRef<SPropertyEditorNumeric<int64>> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<int64>, PropertyEditorRef );
275             Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
277           Иначе
277             Если ( SPropertyEditorNumeric<uint8>::Supports(PropertyEditorRef) )
279               Объявляет — TSharedRef<SPropertyEditorNumeric<uint8>> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<uint8>, PropertyEditorRef );
280               Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
282             Иначе
282               Если (SPropertyEditorNumeric<uint16>::Supports(PropertyEditorRef))
284                 Объявляет — TSharedRef<SPropertyEditorNumeric<uint16>> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<uint16>, PropertyEditorRef );
285                 Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
287               Иначе
287                 Если (SPropertyEditorNumeric<uint32>::Supports(PropertyEditorRef))
289                   Объявляет — TSharedRef<SPropertyEditorNumeric<uint32>> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<uint32>, PropertyEditorRef );
290                   Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
292                 Иначе
292                   Если (SPropertyEditorNumeric<uint64>::Supports(PropertyEditorRef))
294                     Объявляет — TSharedRef<SPropertyEditorNumeric<uint64>> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorNumeric<uint64>, PropertyEditorRef );
295                     Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
297                   Иначе
297                     Если ( SPropertyEditorArray::Supports(PropertyEditorRef) )
299                       Объявляет — TSharedRef<SPropertyEditorArray> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorArray, PropertyEditorRef );
300                       Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
302                     Иначе
302                       Если ( SPropertyEditorCombo::Supports(PropertyEditorRef) )
304                         Объявляет — TSharedRef<SPropertyEditorCombo> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorCombo, PropertyEditorRef );
305                         Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
307                       Иначе
307                         Если ( SPropertyEditorEditInline::Supports(PropertyEditorRef) )
309                           Объявляет — TSharedRef<SPropertyEditorEditInline> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorEditInline, PropertyEditorRef );
310                           Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
312                         Иначе
312                           Если ( SPropertyEditorText::Supports(PropertyEditorRef) )
314                             Объявляет — TSharedRef<SPropertyEditorText> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorText, PropertyEditorRef );
315                             Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
317                           Иначе
317                             Если ( SPropertyEditorBool::Supports(PropertyEditorRef) )
319                               Объявляет — TSharedRef<SPropertyEditorBool> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorBool, PropertyEditorRef );
320                               Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
322                             Иначе
322                               Если ( SPropertyEditorColor::Supports(PropertyEditorRef) )
324                                 Объявляет — TSharedRef<SPropertyEditorColor> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorColor, PropertyEditorRef, PropertyUtilitiesRef );
326                               Иначе
326                                 Если ( SPropertyEditorArrayItem::Supports(PropertyEditorRef) )
328                                   Объявляет — TSharedRef<SPropertyEditorArrayItem> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorArrayItem, PropertyEditorRef );
329                                   Вызывает TempWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
331                                 Иначе
331                                   Если ( SPropertyEditorDateTime::Supports(PropertyEditorRef) )
333                                     Объявляет — TSharedRef<SPropertyEditorDateTime> TempWidget = SAssignNew(PropertyWidget, SPropertyEditorDateTime, PropertyEditorRef );
337 Если (MinDesiredWidth != 0.0f)
339   Записывает в MinWidth значение MinDesiredWidth
341 Если (MaxDesiredWidth != 0.0f)
343   Записывает в MaxWidth значение MaxDesiredWidth
346 Если ( !PropertyWidget.IsValid() )
348   Записывает в PropertyWidget значение SNew( SPropertyEditor, PropertyEditorRef )
351 Вызывает PropertyWidget->SetToolTipText( PropertyEditor->GetToolTipText() )
353 Возвращает PropertyWidget.ToSharedRef()
```

<a id="sym-1082806"></a>

## SPropertyEditorTableRow::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 25 · function

```
SPropertyEditorTableRow::SLATE_BEGIN_ARGS(SPropertyEditorTableRow)
```

AST · строки 25–27

```
26 Инициализирует — : _OnMiddleClicked()
27 Пустое тело функции.
```

<a id="sym-1082807"></a>

## SPropertyEditorTableRow::SLATE_EVENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 28 · prototype

```
SPropertyEditorTableRow::SLATE_EVENT(FOnPropertyClicked,OnMiddleClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1082808"></a>

## SPropertyEditorTableRow::GenerateWidgetForColumn

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 40 · prototype

```
TSharedRef<SWidget> SPropertyEditorTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082792)

Комментарий исходника

```
Called to generate a widget for a column in this row

@param ColumnName The name of the column to generate a widget for
```

<a id="sym-1082809"></a>

## SPropertyEditorTableRow::OnMouseButtonUp

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 42 · prototype

```
FReply SPropertyEditorTableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082798)

<a id="sym-1082810"></a>

## SPropertyEditorTableRow::GetPropertyPath

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 44 · prototype

```
TSharedPtr<FPropertyPath> SPropertyEditorTableRow::GetPropertyPath() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082799)

<a id="sym-1082811"></a>

## SPropertyEditorTableRow::IsCursorHovering

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 46 · prototype

```
bool SPropertyEditorTableRow::IsCursorHovering() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082800)

<a id="sym-1082812"></a>

## SPropertyEditorTableRow::OnGetRowVisibility

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 51 · prototype

```
EVisibility SPropertyEditorTableRow::OnGetRowVisibility() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082793)

<a id="sym-1082813"></a>

## SPropertyEditorTableRow::OnGetFavoritesVisibility

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 53 · prototype

```
EVisibility SPropertyEditorTableRow::OnGetFavoritesVisibility() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082801)

<a id="sym-1082814"></a>

## SPropertyEditorTableRow::OnGetFavoriteImage

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 54 · prototype

```
const FSlateBrush * SPropertyEditorTableRow::OnGetFavoriteImage() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082803)

<a id="sym-1082815"></a>

## SPropertyEditorTableRow::OnToggleFavoriteClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 55 · prototype

```
FReply SPropertyEditorTableRow::OnToggleFavoriteClicked()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082802)

<a id="sym-1082816"></a>

## SPropertyEditorTableRow::OnNameDoubleClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 57 · prototype

```
FReply SPropertyEditorTableRow::OnNameDoubleClicked()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082804)

<a id="sym-1082817"></a>

## SPropertyEditorTableRow::ConstructNameColumnWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 59 · prototype

```
TSharedRef<SWidget> SPropertyEditorTableRow::ConstructNameColumnWidget()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082794)

<a id="sym-1082818"></a>

## SPropertyEditorTableRow::ConstructValueColumnWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 60 · prototype

```
TSharedRef<SWidget> SPropertyEditorTableRow::ConstructValueColumnWidget()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082797)

<a id="sym-1082819"></a>

## SPropertyEditorTableRow::ConstructPropertyEditorWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 62 · prototype

```
TSharedRef<SWidget> SPropertyEditorTableRow::ConstructPropertyEditorWidget()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082805)

<a id="sym-1082820"></a>

## SPropertyEditorTableRow::GetDiffersFromDefaultAsVisibility

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 64 · prototype

```
EVisibility SPropertyEditorTableRow::GetDiffersFromDefaultAsVisibility() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1082821"></a>

## SPropertyEditorTableRow::GetImageBrush

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 65 · prototype

```
const FSlateBrush * SPropertyEditorTableRow::GetImageBrush() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1082822"></a>

## SPropertyEditorTableRow::OnClickedTestButton

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTableRow.h, строка 66 · prototype

```
FReply SPropertyEditorTableRow::OnClickedTestButton()
```

Реализация для этой записи пока не установлена.

<a id="sym-1082823"></a>

## SPropertyEditorText::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.cpp, строка 31 · function

```
void SPropertyEditorText::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 31–156

```
33 Записывает в PropertyEditor значение InPropertyEditor
35 Объявляет — static const FName NAME_MaxLength = "MaxLength";
36 Объявляет — static const FName NAME_MultiLine = "MultiLine";
37 Объявляет — static const FName NAME_PasswordField = "PasswordField";
38 Объявляет — static const FName NAME_AllowedCharacters = "AllowedCharacters";
39 Объявляет — static const FName NAME_PropertyValidator = "PropertyValidator";
40 Объявляет — static const FName NAME_HintText = "HintText";
42 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle(InPropertyEditor->GetPropertyHandle());
43 Записывает в bIsMultiLine значение PropertyHandle->GetBoolMetaData(NAME_MultiLine)
45 Записывает в MaxLength значение PropertyHandle->GetIntMetaData(NAME_MaxLength)
46 Если (InPropertyEditor->PropertyIsA(FNameProperty::StaticClass()))
48   Записывает в MaxLength значение MaxLength <= 0 ? NAME_SIZE - 1 : FMath::Min(MaxLength, NAME_SIZE - 1)
51 Объявляет — const bool bIsPassword = PropertyHandle->GetBoolMetaData(NAME_PasswordField);
52 Вызывает AllowedCharacters.InitializeFromString(PropertyHandle->GetMetaData(NAME_AllowedCharacters))
54 Если (PropertyHandle->HasMetaData(NAME_PropertyValidator))
56   Объявляет — const FString PropertyValidatorFunctionName = PropertyHandle->GetMetaData(NAME_PropertyValidator);
57   Объявляет — const UClass* OuterBaseClass = PropertyHandle->GetOuterBaseClass();
58   Если (!PropertyValidatorFunctionName.IsEmpty() && OuterBaseClass)
60     Объявляет — static TSet<FString> LoggedWarnings;
62     Объявляет — UObject* ValidatorObject = OuterBaseClass->GetDefaultObject<UObject>();
63     Объявляет — const UFunction* PropertyValidatorFunction = ValidatorObject->FindFunction(*PropertyValidatorFunctionName);
64     Если (PropertyValidatorFunction)
66       Если (PropertyValidatorFunction->FunctionFlags & FUNC_Static)
68         Записывает в PropertyValidatorFunc значение FPropertyValidatorFunc::CreateUFunction(ValidatorObject, PropertyValidatorFunction->GetFName())
70       Иначе
72         Объявляет — const FString WarningId = OuterBaseClass->GetName() + TEXT(":") + *PropertyHandle->GetProperty()->GetName() + TEXT(":Static");
74         Вызывает UE_CLOGF(!LoggedWarnings.Contains(WarningId), LogPropertyNode, Warning, "PropertyValidator ufunction '%ls' on %ls%ls::%ls must be a static function.", *PropertyValidatorFunctionName, OuterBaseClass->GetPrefixCPP(), *OuterBaseClass->GetName(), *PropertyHandle->GetProperty()->GetName())
76         Вызывает LoggedWarnings.Add(WarningId)
79     Иначе
82       Объявляет — const FString WarningId = OuterBaseClass->GetName() + TEXT(":") + *PropertyHandle->GetProperty()->GetName() + TEXT(":Missing");
84       Вызывает UE_CLOGF(!LoggedWarnings.Contains(WarningId), LogPropertyNode, Warning, "PropertyValidator ufunction '%ls' on %ls%ls::%ls not found.", *PropertyValidatorFunctionName, OuterBaseClass->GetPrefixCPP(), *OuterBaseClass->GetName(), *PropertyHandle->GetProperty()->GetName())
86       Вызывает LoggedWarnings.Add(WarningId)
91 Объявляет — FString HintText = PropertyHandle->GetMetaData(NAME_HintText);
93 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
94 Если (bIsMultiLine)
96   Операция — ChildSlot [ SAssignNew(HorizontalBox, SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(MultiLineWidget, SMultiLineEditableTextBox) .Text(InPropertyEditor, &FPropertyEditor::GetValueAsText) .Font(InArgs._Font) .SelectAllTextWhenFocused(false) .ClearKeyboardFocusOnCommit(false) .MaximumLength(MaxLength) .OnTextCommitted(this, &SPropertyEditorText::OnTextCommitted) .OnVerifyTextChanged(this, &SPropertyEditorText::OnVerifyTextChanged) .SelectAllTextOnCommit(false) .IsReadOnly(this, &SPropertyEditorText::IsReadOnly) .AutoWrapText(true) .ModiferKeyForNewLine(EModifierKey::Shift) //.IsPassword( bIsPassword ) ] ]
118   Записывает в PrimaryWidget значение MultiLineWidget
120 Иначе
122   Операция — ChildSlot [ SAssignNew(HorizontalBox, SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew( SingleLineWidget, SEditableTextBox ) .Text( InPropertyEditor, &FPropertyEditor::GetValueAsText ) .Font( InArgs._Font ) .SelectAllTextWhenFocused( true ) .ClearKeyboardFocusOnCommit(false) .MaximumLength(MaxLength) .OnTextCommitted( this, &SPropertyEditorText::OnTextCommitted ) .OnVerifyTextChanged( this, &SPropertyEditorText::OnVerifyTextChanged ) .SelectAllTextOnCommit( true ) .IsReadOnly(this, &SPropertyEditorText::IsReadOnly) .IsPassword( bIsPassword ) .HintText(FText::FromString(HintText)) ] ]
143   Записывает в PrimaryWidget значение SingleLineWidget
146 Если (bIsPassword)
149   Вызывает PrimaryWidget->SetToolTipText(LOCTEXT("PasswordToolTip", "<hidden>"))
151 Иначе
151   Если (InPropertyEditor->PropertyIsA(FObjectPropertyBase::StaticClass()))
154     Вызывает PrimaryWidget->SetToolTipText(TAttribute<FText>(InPropertyEditor, &FPropertyEditor::GetValueAsText))
```

<a id="sym-1082824"></a>

## SPropertyEditorText::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.cpp, строка 158 · function

```
void SPropertyEditorText::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

AST · строки 158–170

```
160 Если (bIsMultiLine)
162   Записывает в OutMinDesiredWidth значение 250.0f
164 Иначе
166   Записывает в OutMinDesiredWidth значение 125.0f
169 Записывает в OutMaxDesiredWidth значение 600.0f
```

<a id="sym-1082825"></a>

## SPropertyEditorText::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.cpp, строка 172 · function

```
bool SPropertyEditorText::Supports(const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

AST · строки 172–188

```
174 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = InPropertyEditor->GetPropertyNode();
175 Объявляет — const FProperty* Property = InPropertyEditor->GetProperty();
177 Если ( !PropertyNode->HasNodeFlags(EPropertyNodeFlags::EditInlineNew) && ( (Property->IsA(FNameProperty::StaticClass()) && Property->GetFName() != NAME_InitialState) || Property->IsA(FStrProperty::StaticClass()) || Property->IsA(FTextProperty::StaticClass()) || (Property->IsA(FObjectPropertyBase::StaticClass()) && !Property->HasAnyPropertyFlags(CPF_InstancedReference)) ) )
184   Возвращает true
187 Возвращает false
```

<a id="sym-1082826"></a>

## SPropertyEditorText::OnTextCommitted

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.cpp, строка 190 · function

```
void SPropertyEditorText::OnTextCommitted(const FText & NewText,ETextCommit::Type)
```

AST · строки 190–231

```
192 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = PropertyEditor->GetPropertyNode();
193 Объявляет — const TSharedRef< IPropertyHandle > PropertyHandle = PropertyEditor->GetPropertyHandle();
195 Объявляет — FText CurrentText;
196 Если ( (PropertyHandle->GetValueAsFormattedText( CurrentText ) != FPropertyAccess::MultipleValues || NewText.ToString() != FPropertyEditor::MultipleValuesDisplayName) && !NewText.ToString().Equals(CurrentText.ToString(), ESearchCase::CaseSensitive))
199   Если (CastField<FTextProperty>(PropertyHandle->GetProperty()))
201     Вызывает PropertyHandle->NotifyPreChange()
204     Вызывает PropertyHandle->EnumerateRawData([&NewText](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { FText* TextData = static_cast<FText*>(RawData); if (NewText.IsEmpty()) { *TextData = NewText; } else if (TextData->IsCultureInvariant()) { *TextData = FText::AsCultureInvariant(NewText.ToString()); } else { // TODO: This could attempt to use stable keys, however FText properties should really be edited via STextPropertyEditableTextBox *TextData = FText::ChangeKey(TEXT(""), FGuid::NewGuid().ToString(), NewText); } return true; })
223     Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
224     Вызывает PropertyHandle->NotifyFinishedChangingProperties()
226   Иначе
228     Вызывает PropertyHandle->SetValueFromFormattedString(NewText.ToString())
```

<a id="sym-1082827"></a>

## SPropertyEditorText::OnTextCommitted::__anond403282f0102

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.cpp, строка 205 · function

```
SPropertyEditorText::OnTextCommitted::__anond403282f0102(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 205–221

```
204 Захват лямбды — [&NewText]
206 Объявляет — FText* TextData = static_cast<FText*>(RawData);
207 Если (NewText.IsEmpty())
209   Записывает в *TextData значение NewText
211 Иначе
211   Если (TextData->IsCultureInvariant())
213     Записывает в *TextData значение FText::AsCultureInvariant(NewText.ToString())
215   Иначе
218     Записывает в *TextData значение FText::ChangeKey(TEXT(""), FGuid::NewGuid().ToString(), NewText)
220 Возвращает true
```

<a id="sym-1082828"></a>

## SPropertyEditorText::OnVerifyTextChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.cpp, строка 233 · function

```
bool SPropertyEditorText::OnVerifyTextChanged(const FText & Text,FText & OutError)
```

AST · строки 233–267

```
235 Объявляет — const FString& TextString = Text.ToString();
237 Если (!AllowedCharacters.IsEmpty())
239   Если (!TextString.IsEmpty() && !AllowedCharacters.AreAllCharsIncluded(TextString))
241     Объявляет — TSet<TCHAR> InvalidCharacters = AllowedCharacters.FindCharsNotIncluded(TextString);
242     Объявляет — FString InvalidCharactersString;
243     Перебор — for (TCHAR Char : InvalidCharacters)
245       Если (!InvalidCharactersString.IsEmpty())
247         Вызывает InvalidCharactersString.AppendChar(TEXT(' '))
249       Вызывает InvalidCharactersString.AppendChar(Char)
251     Записывает в OutError значение FText::Format(LOCTEXT("PropertyTextCharactersNotAllowedError", "The value may not contain the following characters: {0}"), FText::FromString(InvalidCharactersString))
252     Возвращает false
256 Если (PropertyValidatorFunc.IsBound())
258   Объявляет — FText Result = PropertyValidatorFunc.Execute(TextString);
259   Если (!Result.IsEmpty())
261     Записывает в OutError значение Result
262     Возвращает false
266 Возвращает true
```

<a id="sym-1082829"></a>

## SPropertyEditorText::SupportsKeyboardFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.cpp, строка 269 · function

```
bool SPropertyEditorText::SupportsKeyboardFocus() const
```

AST · строки 269–272

```
271 Возвращает PrimaryWidget.IsValid() && PrimaryWidget->SupportsKeyboardFocus() && CanEdit()
```

<a id="sym-1082830"></a>

## SPropertyEditorText::OnFocusReceived

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.cpp, строка 274 · function

```
FReply SPropertyEditorText::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 274–278

```
277 Возвращает FReply::Handled().SetUserFocus(PrimaryWidget.ToSharedRef(), InFocusEvent.GetCause())
```

<a id="sym-1082831"></a>

## SPropertyEditorText::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.cpp, строка 280 · function

```
bool SPropertyEditorText::CanEdit() const
```

AST · строки 280–283

```
282 Возвращает PropertyEditor.IsValid() ? !PropertyEditor->IsEditConst() : true
```

<a id="sym-1082832"></a>

## SPropertyEditorText::IsReadOnly

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.cpp, строка 285 · function

```
bool SPropertyEditorText::IsReadOnly() const
```

AST · строки 285–288

```
287 Возвращает !CanEdit()
```

<a id="sym-1082833"></a>

## SPropertyEditorText::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.h, строка 26 · function

```
SPropertyEditorText::SLATE_BEGIN_ARGS(SPropertyEditorText)
```

AST · строки 26–28

```
27 Инициализирует — : _Font( FAppStyle::GetFontStyle( PropertyEditorConstants::PropertyFontStyle ) )
28 Пустое тело функции.
```

<a id="sym-1082834"></a>

## SPropertyEditorText::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.h, строка 29 · prototype

```
SPropertyEditorText::SLATE_ATTRIBUTE(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1082835"></a>

## SPropertyEditorText::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.h, строка 34 · prototype

```
void SPropertyEditorText::Construct(const FArguments & InArgs,const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082823)

<a id="sym-1082836"></a>

## SPropertyEditorText::GetDesiredWidth

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.h, строка 36 · prototype

```
void SPropertyEditorText::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082824)

<a id="sym-1082837"></a>

## SPropertyEditorText::SupportsKeyboardFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.h, строка 38 · prototype

```
bool SPropertyEditorText::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082829)

<a id="sym-1082838"></a>

## SPropertyEditorText::OnFocusReceived

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.h, строка 40 · prototype

```
FReply SPropertyEditorText::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082830)

<a id="sym-1082839"></a>

## SPropertyEditorText::OnTextCommitted

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.h, строка 44 · prototype

```
void SPropertyEditorText::OnTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082826)

<a id="sym-1082840"></a>

## SPropertyEditorText::OnVerifyTextChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.h, строка 46 · prototype

```
bool SPropertyEditorText::OnVerifyTextChanged(const FText & Text,FText & OutError)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082828)

<a id="sym-1082841"></a>

## SPropertyEditorText::CanEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.h, строка 49 · prototype

```
bool SPropertyEditorText::CanEdit() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082831)

Комментарий исходника

```
@return True if the property can be edited
```

<a id="sym-1082842"></a>

## SPropertyEditorText::IsReadOnly

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.h, строка 52 · prototype

```
bool SPropertyEditorText::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082832)

Комментарий исходника

```
@return True if the property is Read Only
```

<a id="sym-1082843"></a>

## SPropertyEditorText::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorText.h, строка 55 · prototype

```
SPropertyEditorText::DECLARE_DELEGATE_RetVal_OneParam(FText,FPropertyValidatorFunc,const FString &)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FPropertyValidatorFunc,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1082844"></a>

## SPropertyEditorTitle::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTitle.h, строка 21 · function

```
SPropertyEditorTitle::SLATE_BEGIN_ARGS(SPropertyEditorTitle)
```

AST · строки 21–24

```
22 Инициализирует — : _PropertyFont( FAppStyle::GetFontStyle( PropertyEditorConstants::PropertyFontStyle ) ) , _CategoryFont( FAppStyle::GetFontStyle( PropertyEditorConstants::CategoryFontStyle ) )
24 Пустое тело функции.
```

<a id="sym-1082845"></a>

## SPropertyEditorTitle::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTitle.h, строка 25 · function

```
SPropertyEditorTitle::SLATE_ATTRIBUTE(FSlateFontInfo,PropertyFont)
```

Границы Ctags · строки 25–116

```
32 Записывает в PropertyEditor значение InPropertyEditor
33 Записывает в OnDoubleClicked значение InArgs._OnDoubleClicked
35 Объявляет — const TSharedRef< FPropertyNode > PropertyNode = InPropertyEditor->GetPropertyNode();
36 Объявляет — const bool bIsCategory = PropertyNode->AsCategoryNode() != nullptr;
37 Объявляет — const TAttribute<FSlateFontInfo> NameFont = bIsCategory ? InArgs._CategoryFont : InArgs._PropertyFont;
39 Объявляет — TSharedPtr<STextBlock> NameTextBlock;
42 Объявляет — static const FName NAME_TitleProperty = FName(TEXT("TitleProperty"));
43 Объявляет — const bool bHasTitleProperty = InPropertyEditor->GetProperty() && InPropertyEditor->GetProperty()->HasMetaData(NAME_TitleProperty);
44 Если (bHasTitleProperty)
46   Записывает в NameTextBlock значение SNew(STextBlock) .Text(InPropertyEditor, &FPropertyEditor::GetDisplayName) .Font(NameFont)
51 Иначе
53   Записывает в NameTextBlock значение SNew(STextBlock) .Text(InPropertyEditor->GetDisplayName()) .Font(NameFont)
59 Вызывает NameTextBlock->SetOverflowPolicy(ETextOverflowPolicy::Ellipsis)
61 Объявляет — TSharedPtr<SWidget> NameWidget = NameTextBlock;
62 Объявляет — const bool bInArray = PropertyNode->GetProperty() != nullptr && PropertyNode->GetArrayIndex() != INDEX_NONE;
63 Если (bInArray && !bHasTitleProperty)
65   Объявляет — const bool bNameIsIndex = NameTextBlock->GetText().EqualTo(FText::AsNumber(PropertyNode->GetArrayIndex()));
66   Если (bNameIsIndex)
68     Записывает в NameWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0, 0, 3, 0) .AutoWidth() [ SNew(STextBlock) .Text(NSLOCTEXT("PropertyEditor", "Index", "Index")) .Font(NameFont) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0, 0, 3, 0) .AutoWidth() [ SNew(STextBlock) .Text(NSLOCTEXT("PropertyEditor", "OpenBracket", "[")) .Font(NameFont) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0, 0, 3, 0) .AutoWidth() [ NameTextBlock.ToSharedRef() ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(NSLOCTEXT("PropertyEditor", "CloseBracket", "]")) .Font(NameFont) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
112 Операция — ChildSlot [ NameWidget.ToSharedRef() ]
```

<a id="sym-1082846"></a>

## SPropertyEditorTitle::OnMouseButtonDoubleClick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyEditorTitle.h, строка 120 · function

```
FReply SPropertyEditorTitle::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 120–132

```
122 Если ( InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
124   Если ( OnDoubleClicked.IsBound() )
126     Вызывает OnDoubleClicked.Execute()
127     Возвращает FReply::Handled()
131 Возвращает FReply::Unhandled()
```

<a id="sym-1082847"></a>

## SPropertyMenuActorPicker::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.cpp, строка 25 · function

```
void SPropertyMenuActorPicker::Construct(const FArguments & InArgs)
```

AST · строки 25–134

```
27 Записывает в CurrentActor значение InArgs._InitialActor
28 Записывает в bAllowClear значение InArgs._AllowClear
29 Записывает в bAllowPickingLevelInstanceContent значение InArgs._AllowPickingLevelInstanceContent
30 Записывает в ActorFilter значение InArgs._ActorFilter
31 Записывает в OnSet значение InArgs._OnSet
32 Записывает в OnClose значение InArgs._OnClose
33 Записывает в OnUseSelected значение InArgs._OnUseSelected
34 Записывает в bDisplayUseSelected значение InArgs._DisplayUseSelected
35 Записывает в bShowTransient значение InArgs._ShowTransient
37 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
39 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CurrentActorOperationsHeader", "Current Actor"))
41 Если (bDisplayUseSelected)
43   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UseSelected", "Use Selected"), LOCTEXT("UseSelected_Tooltip", "Use the currently selected Actor"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPropertyMenuActorPicker::HandleUseSelected)))
50 Если ( CurrentActor )
52   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EditAsset", "Edit"), LOCTEXT("EditAsset_Tooltip", "Edit this asset"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SPropertyMenuActorPicker::OnEdit ) ) )
59 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyAsset", "Copy"), LOCTEXT("CopyAsset_Tooltip", "Copies the asset to the clipboard"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SPropertyMenuActorPicker::OnCopy ) ) )
66 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PasteAsset", "Paste"), LOCTEXT("PasteAsset_Tooltip", "Pastes an asset from the clipboard to this field"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SPropertyMenuActorPicker::OnPaste ), FCanExecuteAction::CreateSP( this, &SPropertyMenuActorPicker::CanPaste ) ) )
75 Если ( bAllowClear )
77   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearAsset", "Clear"), LOCTEXT("ClearAsset_ToolTip", "Clears the asset set on this field"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SPropertyMenuActorPicker::OnClear ) ) )
85 Вызывает MenuBuilder.EndSection()
87 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("BrowseHeader", "Browse"))
89 Объявляет — TSharedPtr<SWidget> MenuContent;
91 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::Get().LoadModuleChecked<FSceneOutlinerModule>(TEXT("SceneOutliner"));
93 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
94 Вызывает InitOptions.Filters->AddFilterPredicate<FActorTreeItem>(ActorFilter)
95 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
96 Записывает в InitOptions.bShowTransient значение bShowTransient
98 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0))
99 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::ActorInfo(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 10))
101 Объявляет — TSharedRef<ISceneOutliner> SceneOutliner = SceneOutlinerModule.CreateActorPicker(InitOptions, FOnActorPicked::CreateSP(this, &SPropertyMenuActorPicker::OnActorSelected), nullptr, !bAllowPickingLevelInstanceContent);
103 Если (CurrentActor)
105   Вызывает SceneOutliner->SetSelection([this](ISceneOutlinerTreeItem& Item) { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { return ActorItem->Actor == CurrentActor; } return false; })
115   Вызывает SceneOutliner->FrameSelectedItems()
118 Записывает в MenuContent значение SNew(SBox) .WidthOverride(static_cast<float>(PropertyEditorAssetConstants::SceneOutlinerWindowSize.X)) .HeightOverride(static_cast<float>(PropertyEditorAssetConstants::SceneOutlinerWindowSize.Y)) [ MoveTemp(SceneOutliner) ]
126 Вызывает MenuBuilder.AddWidget(MenuContent.ToSharedRef(), FText::GetEmpty(), true)
128 Вызывает MenuBuilder.EndSection()
130 Операция — ChildSlot [ MenuBuilder.MakeWidget() ]
```

<a id="sym-1082848"></a>

## SPropertyMenuActorPicker::Construct::__anon83ab89af0102

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.cpp, строка 106 · function

```
SPropertyMenuActorPicker::Construct::__anon83ab89af0102(ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 106–113

```
105 Захват лямбды — [this]
107 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
109   Возвращает ActorItem->Actor == CurrentActor
112 Возвращает false
```

<a id="sym-1082849"></a>

## SPropertyMenuActorPicker::HandleUseSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.cpp, строка 136 · function

```
void SPropertyMenuActorPicker::HandleUseSelected()
```

Передаёт управление OnUseSelected.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает OnUseSelected.ExecuteIfBound()
```

<a id="sym-1082850"></a>

## SPropertyMenuActorPicker::OnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.cpp, строка 141 · function

```
void SPropertyMenuActorPicker::OnEdit()
```

AST · строки 141–148

```
143 Если ( CurrentActor )
145   Вызывает GEditor->EditObject( CurrentActor )
147 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082851"></a>

## SPropertyMenuActorPicker::OnCopy

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.cpp, строка 150 · function

```
void SPropertyMenuActorPicker::OnCopy()
```

AST · строки 150–159

```
152 Объявляет — FAssetData CurrentAssetData( CurrentActor );
154 Если ( CurrentAssetData.IsValid() )
156   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CurrentAssetData.GetExportTextName())
158 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082852"></a>

## SPropertyMenuActorPicker::OnPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.cpp, строка 161 · function

```
void SPropertyMenuActorPicker::OnPaste()
```

AST · строки 161–179

```
163 Объявляет — FString DestPath;
164 Вызывает FPlatformApplicationMisc::ClipboardPaste(DestPath)
166 Если (DestPath == TEXT("None"))
168   Вызывает SetValue(NULL)
170 Иначе
172   Объявляет — AActor* Actor = LoadObject<AActor>(NULL, *DestPath);
173   Если (Actor && (!ActorFilter.IsBound() || ActorFilter.Execute(Actor)))
175     Вызывает SetValue(Actor)
178 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082853"></a>

## SPropertyMenuActorPicker::CanPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.cpp, строка 181 · function

```
bool SPropertyMenuActorPicker::CanPaste()
```

AST · строки 181–207

```
183 Объявляет — FString ClipboardText;
184 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
186 Объявляет — FString Class;
187 Объявляет — FString PossibleObjectPath = ClipboardText;
188 Если ( ClipboardText.Split( TEXT("'"), &Class, &PossibleObjectPath, ESearchCase::CaseSensitive) )
191   Вызывает PossibleObjectPath.LeftChopInline( 1, EAllowShrinking::No )
194 Объявляет — bool bCanPaste = false;
196 Если ( PossibleObjectPath == TEXT("None") )
198   Записывает в bCanPaste значение true
200 Иначе
202   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
203   Записывает в bCanPaste значение PossibleObjectPath.Len() < NAME_SIZE && AssetRegistryModule.Get().GetAssetByObjectPath( FSoftObjectPath(PossibleObjectPath) ).IsValid()
206 Возвращает bCanPaste
```

<a id="sym-1082854"></a>

## SPropertyMenuActorPicker::OnClear

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.cpp, строка 209 · function

```
void SPropertyMenuActorPicker::OnClear()
```

AST · строки 209–213

```
211 Вызывает SetValue(NULL)
212 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082855"></a>

## SPropertyMenuActorPicker::OnActorSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.cpp, строка 215 · function

```
void SPropertyMenuActorPicker::OnActorSelected(AActor * InActor)
```

AST · строки 215–238

```
217 Объявляет — FText OutErrorMsg;
219 Если (IsValid(InActor) && !FName::IsValidXName(InActor->GetName(), INVALID_NAME_CHARACTERS, &OutErrorMsg))
221   Объявляет — FFormatNamedArguments Args;
222   Вызывает Args.Add("ActorName", FText::FromString(FName::SanitizeWhitespace(InActor->GetName())))
223   Вызывает Args.Add("ActorLabel", FText::FromString(FName::SanitizeWhitespace(InActor->GetActorLabel())))
225   Объявляет — FText Error = OutErrorMsg.IsEmpty() ? LOCTEXT("InvalidCharactersDefaultErrorMessage", "Names do not support the following characters: \"\' ,\\n\\r\\t") : OutErrorMsg;
228   Вызывает Args.Add("ErrorMessage", Error)
229   Объявляет — const FText LogMessage = FText::Format(LOCTEXT("InvalidActorName", "The chosen actor, {ActorLabel}, has an invalid name of {ActorName}.\n{ErrorMessage}"), Args);
231   Вызывает UE_LOGF(LogPropertyNode, Warning, "%ls", *LogMessage.ToString())
236 Вызывает SetValue(InActor)
237 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082856"></a>

## SPropertyMenuActorPicker::SetValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.cpp, строка 240 · function

```
void SPropertyMenuActorPicker::SetValue(AActor * InActor)
```

Передаёт управление OnSet.ExecuteIfBound с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает OnSet.ExecuteIfBound(InActor)
```

<a id="sym-1082857"></a>

## SPropertyMenuActorPicker::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.h, строка 15 · function

```
SPropertyMenuActorPicker::SLATE_BEGIN_ARGS(SPropertyMenuActorPicker)
```

AST · строки 15–22

```
16 Инициализирует — : _InitialActor(NULL) , _AllowClear(true) , _AllowPickingLevelInstanceContent(false) , _ActorFilter() , _DisplayUseSelected(true) , _ShowTransient(false)
22 Пустое тело функции.
```

<a id="sym-1082858"></a>

## SPropertyMenuActorPicker::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.h, строка 23 · prototype

```
SPropertyMenuActorPicker::SLATE_ARGUMENT(AActor *,InitialActor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1082859"></a>

## SPropertyMenuActorPicker::HandleUseSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.h, строка 45 · prototype

```
void SPropertyMenuActorPicker::HandleUseSelected()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082849)

Комментарий исходника

```
Use the currently selected Actor
```

<a id="sym-1082860"></a>

## SPropertyMenuActorPicker::OnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.h, строка 50 · prototype

```
void SPropertyMenuActorPicker::OnEdit()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082850)

Комментарий исходника

```
Edit the object referenced by this widget
```

<a id="sym-1082861"></a>

## SPropertyMenuActorPicker::OnCopy

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.h, строка 55 · prototype

```
void SPropertyMenuActorPicker::OnCopy()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082851)

Комментарий исходника

```
Delegate handling ctrl+c
```

<a id="sym-1082862"></a>

## SPropertyMenuActorPicker::OnPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.h, строка 60 · prototype

```
void SPropertyMenuActorPicker::OnPaste()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082852)

Комментарий исходника

```
Delegate handling ctrl+v
```

<a id="sym-1082863"></a>

## SPropertyMenuActorPicker::CanPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.h, строка 65 · prototype

```
bool SPropertyMenuActorPicker::CanPaste()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082853)

Комментарий исходника

```
@return True of the current clipboard contents can be pasted
```

<a id="sym-1082864"></a>

## SPropertyMenuActorPicker::OnClear

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.h, строка 70 · prototype

```
void SPropertyMenuActorPicker::OnClear()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082854)

Комментарий исходника

```
Clear the referenced object
```

<a id="sym-1082865"></a>

## SPropertyMenuActorPicker::OnActorSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.h, строка 76 · prototype

```
void SPropertyMenuActorPicker::OnActorSelected(AActor * InActor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082855)

Комментарий исходника

```
Delegate for handling selection in the scene outliner.
@param	InActor	The chosen actor
```

<a id="sym-1082866"></a>

## SPropertyMenuActorPicker::SetValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuActorPicker.h, строка 83 · prototype

```
void SPropertyMenuActorPicker::SetValue(AActor * InActor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082856)

Комментарий исходника

```
Set the value of the asset referenced by this property editor.
Will set the underlying property handle if there is one.
@param	InObject	The object to set the reference to
```

<a id="sym-1082867"></a>

## SPropertyMenuAssetPicker::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 26 · function

```
void SPropertyMenuAssetPicker::Construct(const FArguments & InArgs)
```

AST · строки 26–241

```
28 Записывает в CurrentObject значение InArgs._InitialObject
29 Записывает в PropertyHandle значение InArgs._PropertyHandle
30 Объявляет — const TArray<FAssetData>& OwnerAssetArray = InArgs._OwnerAssetArray;
31 Записывает в bAllowClear значение InArgs._AllowClear
32 Записывает в bAllowCopyPaste значение InArgs._AllowCopyPaste
33 Записывает в AllowedClasses значение InArgs._AllowedClasses
34 Записывает в DisallowedClasses значение InArgs._DisallowedClasses
35 Записывает в NewAssetFactories значение InArgs._NewAssetFactories
36 Записывает в OnShouldFilterAsset значение InArgs._OnShouldFilterAsset
37 Записывает в OnSet значение InArgs._OnSet
38 Записывает в OnClose значение InArgs._OnClose
41 Объявляет — EAssetViewType::Type AssetViewType = EAssetViewType::List;
42 Объявляет — static const FName AssetViewTypeMetadata = TEXT("AssetViewInitialViewType");
43 Если (PropertyHandle && PropertyHandle->HasMetaData(AssetViewTypeMetadata))
45   Объявляет — const int32 Value = PropertyHandle->GetIntMetaData(AssetViewTypeMetadata);
46   Если (Value >= 0 && Value <= (EAssetViewType::Type::MAX - 1))
48     Записывает в AssetViewType значение static_cast<EAssetViewType::Type>(Value)
53 Объявляет — EThumbnailSize AssetThumbnailSize = EThumbnailSize::Medium;
54 Объявляет — static const FName AssetThumbnailSizeMetadata = TEXT("AssetViewInitialThumbnailSize");
55 Если (PropertyHandle && PropertyHandle->HasMetaData(AssetThumbnailSizeMetadata))
57   Объявляет — const int32 Value = PropertyHandle->GetIntMetaData(AssetThumbnailSizeMetadata);
58   Если (Value >= 0 && Value <= (static_cast<int32>(EThumbnailSize::MAX) - 1))
60     Записывает в AssetThumbnailSize значение static_cast<EThumbnailSize>(Value)
65 Объявляет — TOptional<float> AssetThumbnailScale;
66 Объявляет — static const FName AssetThumbnailScaleMetadata = TEXT("AssetViewInitialThumbnailScale");
67 Если (PropertyHandle && PropertyHandle->HasMetaData(AssetThumbnailScaleMetadata))
69   Объявляет — const int32 Value = PropertyHandle->GetFloatMetaData(AssetThumbnailScaleMetadata);
70   Если (Value >= 0 && Value <= 1)
72     Записывает в AssetThumbnailScale значение Value
77 Объявляет — static const FName AssetViewSettingsNameMetadata = TEXT("AssetViewSettingsName");
78 Объявляет — const FString SaveSettingsName = PropertyHandle && PropertyHandle->HasMetaData(AssetViewSettingsNameMetadata) ? PropertyHandle->GetMetaData(AssetViewSettingsNameMetadata) : TEXT("AssetPropertyPicker");
81 Объявляет — const bool bForceShowEngineContent = PropertyHandle ? PropertyHandle->HasMetaData(TEXT("ForceShowEngineContent")) : false;
82 Объявляет — const bool bForceShowPluginContent = PropertyHandle ? PropertyHandle->HasMetaData(TEXT("ForceShowPluginContent")) : false;
84 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
85 Объявляет — const bool bCloseSelfOnly = true;
86 Объявляет — const bool bSearchable = false;
88 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr, nullptr, bCloseSelfOnly, &FCoreStyle::Get(), bSearchable);
90 Если (NewAssetFactories.Num() > 0)
92   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CreateNewAsset", "Create New Asset"))
94   Перебор — for (UFactory* Factory : NewAssetFactories)
96     Объявляет — TWeakObjectPtr<UFactory> FactoryPtr(Factory);
98     Вызывает MenuBuilder.AddMenuEntry( Factory->GetDisplayName(), Factory->GetToolTip(), FSlateIconFinder::FindIconForClass(Factory->GetSupportedClass()), FUIAction(FExecuteAction::CreateSP(this, &SPropertyMenuAssetPicker::OnCreateNewAssetSelected, FactoryPtr)) )
106   Вызывает MenuBuilder.EndSection()
109 Если (CurrentObject.IsValid() || bAllowCopyPaste || bAllowClear)
111   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CurrentAssetOperationsHeader", "Current Asset"))
113   Если (CurrentObject.IsValid())
115     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EditAsset", "Edit"), LOCTEXT("EditAsset_Tooltip", "Edit this asset"), FSlateIcon(FAppStyle::GetAppStyleSetName(),"Icons.Edit"), FUIAction(FExecuteAction::CreateSP(this, &SPropertyMenuAssetPicker::OnEdit)))
122   Если (bAllowCopyPaste)
124     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyAsset", "Copy"), LOCTEXT("CopyAsset_Tooltip", "Copies the asset to the clipboard"), FSlateIcon(FAppStyle::GetAppStyleSetName(),"GenericCommands.Copy"), FUIAction(FExecuteAction::CreateSP(this, &SPropertyMenuAssetPicker::OnCopy)) )
131     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PasteAsset", "Paste"), LOCTEXT("PasteAsset_Tooltip", "Pastes an asset from the clipboard to this field"), FSlateIcon(FAppStyle::GetAppStyleSetName(),"GenericCommands.Paste"), FUIAction( FExecuteAction::CreateSP(this, &SPropertyMenuAssetPicker::OnPaste), FCanExecuteAction::CreateSP(this, &SPropertyMenuAssetPicker::CanPaste)) )
141   Если (bAllowClear)
143     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearAsset", "Clear"), LOCTEXT("ClearAsset_ToolTip", "Clears the asset set on this field"), FSlateIcon(FAppStyle::GetAppStyleSetName(),"GenericCommands.Delete"), FUIAction(FExecuteAction::CreateSP(this, &SPropertyMenuAssetPicker::OnClear)) )
151   Вызывает MenuBuilder.EndSection()
154 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("BrowseHeader", "Browse"))
156 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
158 Объявляет — FAssetPickerConfig AssetPickerConfig;
160 Если (AllowedClasses.Num() == 1 && AllowedClasses[0] == UObject::StaticClass())
162   Вызывает AssetPickerConfig.Filter.ClassPaths.Reset()
164 Иначе
166   Цикл — for(int32 i = 0; i < AllowedClasses.Num(); ++i)
168     Вызывает AssetPickerConfig.Filter.ClassPaths.Add( AllowedClasses[i]->GetClassPathName() )
172 Цикл — for (int32 i = 0; i < DisallowedClasses.Num(); ++i)
174   Вызывает AssetPickerConfig.Filter.RecursiveClassPathsExclusionSet.Add(DisallowedClasses[i]->GetClassPathName())
178 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
180 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SPropertyMenuAssetPicker::OnAssetSelected)
182 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateSP(this, &SPropertyMenuAssetPicker::OnAssetEnterPressed)
184 Записывает в AssetPickerConfig.InitialAssetViewType значение AssetViewType
186 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
189   Записывает в AssetPickerConfig.InitialThumbnailSize значение AssetThumbnailSize
192 Если (AssetThumbnailScale.IsSet())
194   Записывает в AssetPickerConfig.ThumbnailScale значение AssetThumbnailScale.GetValue()
197 Записывает в AssetPickerConfig.InitialAssetSelection значение CurrentObject
199 Записывает в AssetPickerConfig.bAllowNullSelection значение false
201 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
203 Записывает в AssetPickerConfig.OnShouldFilterAsset значение OnShouldFilterAsset
205 Записывает в AssetPickerConfig.bAllowDragging значение false
207 Записывает в AssetPickerConfig.SaveSettingsName значение SaveSettingsName
209 Записывает в AssetPickerConfig.PropertyHandle значение PropertyHandle
211 Записывает в AssetPickerConfig.AdditionalReferencingAssets значение OwnerAssetArray
213 Записывает в AssetPickerConfig.bForceShowEngineContent значение bForceShowEngineContent
215 Записывает в AssetPickerConfig.bForceShowPluginContent значение bForceShowPluginContent
217 Записывает в AssetPickerWidget значение ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig)
220 Объявляет — const UEditorStyleSettings* EditorSettings = GetDefault<UEditorStyleSettings>();
221 Объявляет — const float AssetPickerSizeScale = EditorSettings->AssetPickerSizeScale;
222 Объявляет — float WidgetWidth = static_cast<float>(PropertyEditorAssetConstants::ContentBrowserWindowSize.X) * AssetPickerSizeScale;
223 Объявляет — float WidgetHeight = static_cast<float>(PropertyEditorAssetConstants::ContentBrowserWindowSize.Y) * AssetPickerSizeScale;
225 Объявляет — TSharedRef<SWidget> MenuContent = SNew(SBox) .WidthOverride(WidgetWidth) .HeightOverride(WidgetHeight) [ AssetPickerWidget.ToSharedRef() ];
233 Вызывает MenuBuilder.AddWidget(MenuContent, FText::GetEmpty(), true)
235 Вызывает MenuBuilder.EndSection()
237 Операция — ChildSlot [ MenuBuilder.MakeWidget() ]
```

<a id="sym-1082868"></a>

## SPropertyMenuAssetPicker::OnPreviewKeyDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 243 · function

```
FReply SPropertyMenuAssetPicker::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 243–274

```
245 Если (!AssetPickerWidget.IsValid())
247   Возвращает FReply::Unhandled()
251 Если (InKeyEvent.GetCharacter() == 0 || InKeyEvent.IsAltDown() || InKeyEvent.IsControlDown() || InKeyEvent.IsCommandDown())
256   Возвращает FReply::Unhandled()
259 Объявляет — const FWidgetPath* Path = InKeyEvent.GetEventPath();
260 Если (Path != nullptr)
262   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
263   Объявляет — TSharedPtr<SWidget> SearchBox = ContentBrowserModule.Get().GetAssetPickerSearchBox(AssetPickerWidget.ToSharedRef());
264   Если (SearchBox.IsValid())
266     Если (!Path->ContainsWidget(SearchBox.Get()))
268       Возвращает FReply::Unhandled().SetUserFocus(SearchBox.ToSharedRef())
273 Возвращает FReply::Unhandled()
```

<a id="sym-1082869"></a>

## SPropertyMenuAssetPicker::OnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 276 · function

```
void SPropertyMenuAssetPicker::OnEdit()
```

AST · строки 276–287

```
278 Если ( CurrentObject.IsValid() )
280   Объявляет — UObject* Asset = CurrentObject.GetAsset();
281   Если ( Asset )
283     Вызывает GEditor->EditObject( Asset )
286 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082870"></a>

## SPropertyMenuAssetPicker::OnCopy

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 289 · function

```
void SPropertyMenuAssetPicker::OnCopy()
```

AST · строки 289–296

```
291 Если ( CurrentObject.IsValid() )
293   Вызывает FPropertyEditorClipboard::ClipboardCopy(*CurrentObject.GetExportTextName())
295 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082871"></a>

## SPropertyMenuAssetPicker::OnPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 298 · function

```
void SPropertyMenuAssetPicker::OnPaste()
```

AST · строки 298–304

```
300 Объявляет — FString DestPath;
301 Вызывает FPropertyEditorClipboard::ClipboardPaste(DestPath)
303 Вызывает OnPasteFromText(TEXT(""), DestPath, {})
```

<a id="sym-1082872"></a>

## SPropertyMenuAssetPicker::OnPasteFromText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 306 · function

```
void SPropertyMenuAssetPicker::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId)
```

AST · строки 306–317

```
312 Объявляет — FAssetData AssetData;
313 Если (CanPasteFromText(InTag, InText, AssetData))
315   Вызывает PasteFromText(InTag, AssetData)
```

<a id="sym-1082873"></a>

## SPropertyMenuAssetPicker::PasteFromText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 319 · function

```
void SPropertyMenuAssetPicker::PasteFromText(const FString & InTag,const FAssetData & InAssetData)
```

AST · строки 319–354

```
321 Если (!InAssetData.IsValid())
323   Вызывает SetValue(nullptr)
325 Иначе
327   Объявляет — UObject* Object = InAssetData.GetAsset();
328   Объявляет — bool PassesAllowedClassesFilter = true;
329   Если (Object && AllowedClasses.Num())
331     Записывает в PassesAllowedClassesFilter значение false
332     Цикл — for(int32 i = 0; i < AllowedClasses.Num(); ++i)
334       Объявляет — const bool bIsAllowedClassInterface = AllowedClasses[i]->HasAnyClassFlags(CLASS_Interface);
336       Если ( Object->IsA(AllowedClasses[i]) || (bIsAllowedClassInterface && Object->GetClass()->ImplementsInterface(AllowedClasses[i])) )
338         Записывает в PassesAllowedClassesFilter значение true
339         Выходит из ближайшего цикла или switch — break;
343   Если ( Object && PassesAllowedClassesFilter )
346     Если (!OnShouldFilterAsset.IsBound() || !OnShouldFilterAsset.Execute(InAssetData))
349       Вызывает SetValue(InAssetData)
353 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082874"></a>

## SPropertyMenuAssetPicker::CanPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 356 · function

```
bool SPropertyMenuAssetPicker::CanPaste()
```

AST · строки 356–363

```
358 Объявляет — FString ClipboardText;
359 Вызывает FPropertyEditorClipboard::ClipboardPaste(ClipboardText)
361 Объявляет — FAssetData AssetData;
362 Возвращает CanPasteFromText(TEXT(""), ClipboardText, AssetData)
```

<a id="sym-1082875"></a>

## SPropertyMenuAssetPicker::CanPasteFromText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 365 · function

```
bool SPropertyMenuAssetPicker::CanPasteFromText(const FString & InTag,const FString & InText,FAssetData & OutAssetData) const
```

AST · строки 365–378

```
367 Если (!bAllowCopyPaste)
369   Возвращает false
372 Если (!UE::PropertyEditor::TagMatchesProperty(InTag, PropertyHandle))
374   Возвращает false
377 Возвращает SPropertyEditorAsset::ParseAssetText(InText, OutAssetData)
```

<a id="sym-1082876"></a>

## SPropertyMenuAssetPicker::OnClear

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 380 · function

```
void SPropertyMenuAssetPicker::OnClear()
```

AST · строки 380–384

```
382 Вызывает SetValue(nullptr)
383 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082877"></a>

## SPropertyMenuAssetPicker::OnAssetSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 386 · function

```
void SPropertyMenuAssetPicker::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 386–390

```
388 Вызывает SetValue(AssetData)
389 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082878"></a>

## SPropertyMenuAssetPicker::OnAssetEnterPressed

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 392 · function

```
void SPropertyMenuAssetPicker::OnAssetEnterPressed(const TArray<FAssetData> & AssetData)
```

AST · строки 392–399

```
394 Если (AssetData.Num() > 0)
396   Вызывает SetValue(AssetData[0])
398 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082879"></a>

## SPropertyMenuAssetPicker::SetValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 401 · function

```
void SPropertyMenuAssetPicker::SetValue(const FAssetData & AssetData)
```

Передаёт управление OnSet.ExecuteIfBound с аргументами AssetData. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает OnSet.ExecuteIfBound(AssetData)
```

<a id="sym-1082880"></a>

## SPropertyMenuAssetPicker::OnCreateNewAssetSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 406 · function

```
void SPropertyMenuAssetPicker::OnCreateNewAssetSelected(TWeakObjectPtr<UFactory> FactoryPtr)
```

AST · строки 406–448

```
408 Если (!FactoryPtr.IsValid())
410   Завершает вызов без значения
413 Объявляет — UFactory* FactoryInstance = DuplicateObject<UFactory>(FactoryPtr.Get(), GetTransientPackage());
415 Объявляет — TStrongObjectPtr<UFactory> FactoryStrong(FactoryInstance);
416 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
418 Объявляет — static const FName ContextNameMetaTag = "AssetFactoryContextName";
419 Объявляет — FName ContextName;
420 Если (PropertyHandle && PropertyHandle->HasMetaData(ContextNameMetaTag))
422   Записывает в ContextName значение FName(PropertyHandle->GetMetaData(ContextNameMetaTag))
425 Если (EnumHasAnyFlags(FactoryInstance->GetSupportedWorkflows(), EFactoryCreateWorkflow::Asynchronous))
427   Вызывает AssetToolsModule.Get().CreateAssetWithDialogAsync( FactoryInstance->GetSupportedClass(), FactoryInstance, FAssetCreateComplete::CreateSPLambda( this, [this](UFactory* Factory, UObject* InObject) { SetValue(InObject); }), FAssetCreateCancelled(), ContextName )
440 Иначе
440   Если (EnumHasAnyFlags(FactoryInstance->GetSupportedWorkflows(), EFactoryCreateWorkflow::Default))
442     Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAssetWithDialog(FactoryInstance->GetSupportedClass(), FactoryInstance, ContextName);
443     Если (NewAsset != nullptr)
445       Вызывает SetValue(NewAsset)
```

<a id="sym-1082881"></a>

## SPropertyMenuAssetPicker::OnCreateNewAssetSelected::__anon0987def60102

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.cpp, строка 433 · function

```
SPropertyMenuAssetPicker::OnCreateNewAssetSelected::__anon0987def60102(UFactory* Factory, UObject* InObject)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [this]
434 Вызывает SetValue(InObject)
```

<a id="sym-1082882"></a>

## SPropertyMenuAssetPicker::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 16 · function

```
SPropertyMenuAssetPicker::SLATE_BEGIN_ARGS(SPropertyMenuAssetPicker)
```

AST · строки 16–19

```
17 Инициализирует — : _InitialObject(nullptr) , _AllowClear(true)
19 Пустое тело функции.
```

<a id="sym-1082883"></a>

## SPropertyMenuAssetPicker::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 20 · prototype

```
SPropertyMenuAssetPicker::SLATE_ARGUMENT(FAssetData,InitialObject)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1082884"></a>

## SPropertyMenuAssetPicker::OnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 44 · prototype

```
void SPropertyMenuAssetPicker::OnEdit()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082869)

Комментарий исходника

```
Edit the object referenced by this widget
```

<a id="sym-1082885"></a>

## SPropertyMenuAssetPicker::OnCopy

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 49 · prototype

```
void SPropertyMenuAssetPicker::OnCopy()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082870)

Комментарий исходника

```
Delegate handling ctrl+c
```

<a id="sym-1082886"></a>

## SPropertyMenuAssetPicker::OnPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 54 · prototype

```
void SPropertyMenuAssetPicker::OnPaste()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082871)

Комментарий исходника

```
Delegate handling ctrl+v
```

<a id="sym-1082887"></a>

## SPropertyMenuAssetPicker::CanPasteFromText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 59 · prototype

```
bool SPropertyMenuAssetPicker::CanPasteFromText(const FString & InTag,const FString & InText,FAssetData & OutAssetData) const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082875)

Комментарий исходника

```
@return True if the (optionally tagged) input contents can be pasted
```

<a id="sym-1082888"></a>

## SPropertyMenuAssetPicker::OnPasteFromText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 64 · prototype

```
void SPropertyMenuAssetPicker::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082872)

Комментарий исходника

```
Delegate handling pasting an optionally tagged text snippet
```

<a id="sym-1082889"></a>

## SPropertyMenuAssetPicker::PasteFromText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 69 · prototype

```
void SPropertyMenuAssetPicker::PasteFromText(const FString & InTag,const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082873)

Комментарий исходника

```
Handle pasting an optionally tagged text snippet
```

<a id="sym-1082890"></a>

## SPropertyMenuAssetPicker::CanPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 74 · prototype

```
bool SPropertyMenuAssetPicker::CanPaste()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082874)

Комментарий исходника

```
@return True of the current clipboard contents can be pasted
```

<a id="sym-1082891"></a>

## SPropertyMenuAssetPicker::OnClear

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 79 · prototype

```
void SPropertyMenuAssetPicker::OnClear()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082876)

Комментарий исходника

```
Clear the referenced object
```

<a id="sym-1082892"></a>

## SPropertyMenuAssetPicker::OnAssetSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 85 · prototype

```
void SPropertyMenuAssetPicker::OnAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082877)

Комментарий исходника

```
Delegate for handling selection in the asset browser.
@param	AssetData	The chosen asset data
```

<a id="sym-1082893"></a>

## SPropertyMenuAssetPicker::OnAssetEnterPressed

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 91 · prototype

```
void SPropertyMenuAssetPicker::OnAssetEnterPressed(const TArray<FAssetData> & AssetData)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082878)

Комментарий исходника

```
Delegate for handling keyboard selection in the asset browser.
@param	AssetData	The chosen asset data
```

<a id="sym-1082894"></a>

## SPropertyMenuAssetPicker::OnCreateNewAssetSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 97 · prototype

```
void SPropertyMenuAssetPicker::OnCreateNewAssetSelected(TWeakObjectPtr<UFactory> Factory)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082880)

Комментарий исходника

```
Delegate for handling creating new assets from the menu.
@param	FactoryPtr		Factory which creates asset
```

<a id="sym-1082895"></a>

## SPropertyMenuAssetPicker::SetValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 104 · prototype

```
void SPropertyMenuAssetPicker::SetValue(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082879)

Комментарий исходника

```
Set the value of the asset referenced by this property editor.
Will set the underlying property handle if there is one.
@param	AssetData	The asset data for the object to set the reference to
```

<a id="sym-1082896"></a>

## SPropertyMenuAssetPicker::OnPreviewKeyDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuAssetPicker.h, строка 106 · prototype

```
FReply SPropertyMenuAssetPicker::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082868)

<a id="sym-1082897"></a>

## SPropertyMenuComponentPicker::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.cpp, строка 27 · function

```
void SPropertyMenuComponentPicker::Construct(const FArguments & InArgs)
```

AST · строки 27–149

```
29 Записывает в InitialComponent значение InArgs._InitialComponent
30 Записывает в bAllowClear значение InArgs._AllowClear
31 Записывает в ActorFilter значение InArgs._ActorFilter
32 Записывает в ComponentFilter значение InArgs._ComponentFilter
33 Записывает в OnSet значение InArgs._OnSet
34 Записывает в OnClose значение InArgs._OnClose
36 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
38 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CurrentComponentOperationsHeader", "Current Component"))
40 Если (InitialComponent)
42   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EditComponent", "Edit"), LOCTEXT("EditComponent_Tooltip", "Edit this component"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPropertyMenuComponentPicker::OnEdit)))
49 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyComponent", "Copy"), LOCTEXT("CopyComponent_Tooltip", "Copies the component to the clipboard"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPropertyMenuComponentPicker::OnCopy)) )
56 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PasteComponent", "Paste"), LOCTEXT("PasteComponent_Tooltip", "Pastes an component from the clipboard to this field"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPropertyMenuComponentPicker::OnPaste), FCanExecuteAction::CreateSP(this, &SPropertyMenuComponentPicker::CanPaste)) )
65 Если (bAllowClear)
67   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearComponent", "Clear"), LOCTEXT("ClearComponent_ToolTip", "Clears the component set on this field"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPropertyMenuComponentPicker::OnClear)) )
75 Вызывает MenuBuilder.EndSection()
77 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("BrowseHeader", "Browse"))
79 Объявляет — TSharedPtr<SWidget> MenuContent;
81 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::Get().LoadModuleChecked<FSceneOutlinerModule>(TEXT("SceneOutliner"));
83 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
84 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
85 Записывает в InitOptions.bShowTransient значение InArgs._ShowTransient
87 Операция — struct FPickerFilter : public FSceneOutlinerFilter { FPickerFilter(const FOnShouldFilterActor& InActorFilter, const FOnShouldFilterComponent& InComponentFilter) : FSceneOutlinerFilter(FSceneOutlinerFilter::EDefaultBehaviour::Fail) , ActorFilter(InActorFilter) , ComponentFilter(InComponentFilter) {} virtual bool PassesFilter(const ISceneOutlinerTreeItem& InItem) const override { if (const FActorTreeItem* ActorItem = InItem.CastTo<FActorTreeItem>()) { return ActorItem->IsValid() && ActorFilter.Execute(ActorItem->Actor.Get()); } else if (const FComponentTreeItem* ComponentItem = InItem.CastTo<FComponentTreeItem>()) { return ComponentItem->IsValid() && ComponentFilter.Execute(ComponentItem->Component.Get()); } return DefaultBehaviour == FSceneOutlinerFilter::EDefaultBehaviour::Pass; } virtual bool GetInteractiveState(const ISceneOutlinerTreeItem& InItem) const override { // All components which pass the filter are interactive if (const FComponentTreeItem* ComponentItem = InItem.CastTo<FComponentTreeItem>()) { return true; } return DefaultBehaviour == FSceneOutlinerFilter::EDefaultBehaviour::Pass; } FOnShouldFilterActor ActorFilter; FOnShouldFilterComponent ComponentFilter; }
123 Объявляет — TSharedRef<FSceneOutlinerFilter> Filter = MakeShared<FPickerFilter>(ActorFilter, ComponentFilter);
124 Вызывает InitOptions.Filters->Add(Filter)
126 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0))
128 Записывает в MenuContent значение SNew(SBox) .WidthOverride(static_cast<float>(PropertyEditorAssetConstants::SceneOutlinerWindowSize.X)) .HeightOverride(static_cast<float>(PropertyEditorAssetConstants::SceneOutlinerWindowSize.Y)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SceneOutlinerModule.CreateComponentPicker(InitOptions, FOnComponentPicked::CreateSP(this, &SPropertyMenuComponentPicker::OnItemSelected), InArgs._PickerWorld) ] ]
140 Вызывает MenuBuilder.AddWidget(MenuContent.ToSharedRef(), FText::GetEmpty(), true)
143 Вызывает MenuBuilder.EndSection()
145 Операция — ChildSlot [ MenuBuilder.MakeWidget() ]
```

<a id="sym-1082898"></a>

## SPropertyMenuComponentPicker::Construct::FPickerFilter::FPickerFilter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.cpp, строка 89 · function

```
SPropertyMenuComponentPicker::Construct::FPickerFilter::FPickerFilter(const FOnShouldFilterActor & InActorFilter,const FOnShouldFilterComponent & InComponentFilter)
```

AST · строки 89–93

```
90 Инициализирует — : FSceneOutlinerFilter(FSceneOutlinerFilter::EDefaultBehaviour::Fail) , ActorFilter(InActorFilter) , ComponentFilter(InComponentFilter)
93 Пустое тело функции.
```

<a id="sym-1082899"></a>

## SPropertyMenuComponentPicker::Construct::FPickerFilter::PassesFilter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.cpp, строка 95 · function

```
bool SPropertyMenuComponentPicker::Construct::FPickerFilter::PassesFilter(const ISceneOutlinerTreeItem & InItem) const
```

AST · строки 95–107

```
97 Если (const FActorTreeItem* ActorItem = InItem.CastTo<FActorTreeItem>())
99   Возвращает ActorItem->IsValid() && ActorFilter.Execute(ActorItem->Actor.Get())
101 Иначе
101   Если (const FComponentTreeItem* ComponentItem = InItem.CastTo<FComponentTreeItem>())
103     Возвращает ComponentItem->IsValid() && ComponentFilter.Execute(ComponentItem->Component.Get())
106 Возвращает DefaultBehaviour == FSceneOutlinerFilter::EDefaultBehaviour::Pass
```

<a id="sym-1082900"></a>

## SPropertyMenuComponentPicker::Construct::FPickerFilter::GetInteractiveState

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.cpp, строка 109 · function

```
bool SPropertyMenuComponentPicker::Construct::FPickerFilter::GetInteractiveState(const ISceneOutlinerTreeItem & InItem) const
```

AST · строки 109–117

```
112 Если (const FComponentTreeItem* ComponentItem = InItem.CastTo<FComponentTreeItem>())
114   Возвращает true
116 Возвращает DefaultBehaviour == FSceneOutlinerFilter::EDefaultBehaviour::Pass
```

<a id="sym-1082901"></a>

## SPropertyMenuComponentPicker::OnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.cpp, строка 151 · function

```
void SPropertyMenuComponentPicker::OnEdit()
```

AST · строки 151–158

```
153 Если (InitialComponent)
155   Вызывает GEditor->EditObject(InitialComponent)
157 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082902"></a>

## SPropertyMenuComponentPicker::OnCopy

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.cpp, строка 160 · function

```
void SPropertyMenuComponentPicker::OnCopy()
```

AST · строки 160–167

```
162 Если (InitialComponent)
164   Вызывает FPlatformApplicationMisc::ClipboardCopy(*FString::Printf(TEXT("%s %s"), *InitialComponent->GetClass()->GetPathName(), *InitialComponent->GetPathName()))
166 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082903"></a>

## SPropertyMenuComponentPicker::OnPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.cpp, строка 169 · function

```
void SPropertyMenuComponentPicker::OnPaste()
```

AST · строки 169–202

```
171 Объявляет — FString ClipboardText;
172 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
174 Объявляет — bool bFound = false;
176 Объявляет — int32 SpaceIndex = INDEX_NONE;
177 Если (ClipboardText.FindChar(TEXT(' '), SpaceIndex))
179   Объявляет — FString ClassPath = ClipboardText.Left(SpaceIndex);
180   Объявляет — FString PossibleObjectPath = ClipboardText.Mid(SpaceIndex);
182   Если (UClass* ClassPtr = LoadClass<UActorComponent>(nullptr, *ClassPath))
184     Объявляет — UActorComponent* Component = FindObject<UActorComponent>(nullptr, *PossibleObjectPath);
185     Если (Component && Component->IsA(ClassPtr) && Component->GetOwner() && (!ComponentFilter.IsBound() || ComponentFilter.Execute(Component)))
187       Если (!ActorFilter.IsBound() || ActorFilter.Execute(Component->GetOwner()))
189         Вызывает SetValue(Component)
190         Записывает в bFound значение true
196 Если (!bFound)
198   Вызывает SetValue(nullptr)
201 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082904"></a>

## SPropertyMenuComponentPicker::CanPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.cpp, строка 204 · function

```
bool SPropertyMenuComponentPicker::CanPaste()
```

AST · строки 204–230

```
206 Объявляет — FString ClipboardText;
207 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
209 Объявляет — bool bCanPaste = false;
211 Объявляет — int32 SpaceIndex = INDEX_NONE;
212 Если (ClipboardText.FindChar(TEXT(' '), SpaceIndex))
214   Объявляет — FString Class = ClipboardText.Left(SpaceIndex);
215   Объявляет — FString PossibleObjectPath = ClipboardText.Mid(SpaceIndex);
217   Записывает в bCanPaste значение !Class.IsEmpty() && !PossibleObjectPath.IsEmpty() && !Class.Contains(TEXT("//"))
219   Если (bCanPaste)
221     Записывает в bCanPaste значение LoadClass<UActorComponent>(nullptr, *Class, nullptr, LOAD_Quiet | LOAD_NoWarn) != nullptr
223   Если (bCanPaste)
225     Записывает в bCanPaste значение FindObject<UActorComponent>(nullptr, *PossibleObjectPath) != nullptr
229 Возвращает bCanPaste
```

<a id="sym-1082905"></a>

## SPropertyMenuComponentPicker::OnClear

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.cpp, строка 232 · function

```
void SPropertyMenuComponentPicker::OnClear()
```

AST · строки 232–236

```
234 Вызывает SetValue(nullptr)
235 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082906"></a>

## SPropertyMenuComponentPicker::OnItemSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.cpp, строка 238 · function

```
void SPropertyMenuComponentPicker::OnItemSelected(UActorComponent * Component)
```

AST · строки 238–242

```
240 Вызывает SetValue(Component)
241 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-1082907"></a>

## SPropertyMenuComponentPicker::SetValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.cpp, строка 244 · function

```
void SPropertyMenuComponentPicker::SetValue(UActorComponent * InComponent)
```

Передаёт управление OnSet.ExecuteIfBound с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает OnSet.ExecuteIfBound(InComponent)
```

<a id="sym-1082908"></a>

## SPropertyMenuComponentPicker::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.h, строка 20 · function

```
SPropertyMenuComponentPicker::SLATE_BEGIN_ARGS(SPropertyMenuComponentPicker)
```

AST · строки 20–25

```
21 Инициализирует — : _InitialComponent(nullptr) , _AllowClear(true) , _ShowTransient(false) , _ActorFilter()
25 Пустое тело функции.
```

<a id="sym-1082909"></a>

## SPropertyMenuComponentPicker::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.h, строка 26 · prototype

```
SPropertyMenuComponentPicker::SLATE_ARGUMENT(UActorComponent *,InitialComponent)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1082910"></a>

## SPropertyMenuComponentPicker::OnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.h, строка 47 · prototype

```
void SPropertyMenuComponentPicker::OnEdit()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082901)

Комментарий исходника

```
Edit the object referenced by this widget
```

<a id="sym-1082911"></a>

## SPropertyMenuComponentPicker::OnCopy

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.h, строка 52 · prototype

```
void SPropertyMenuComponentPicker::OnCopy()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082902)

Комментарий исходника

```
Delegate handling ctrl+c
```

<a id="sym-1082912"></a>

## SPropertyMenuComponentPicker::OnPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.h, строка 57 · prototype

```
void SPropertyMenuComponentPicker::OnPaste()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082903)

Комментарий исходника

```
Delegate handling ctrl+v
```

<a id="sym-1082913"></a>

## SPropertyMenuComponentPicker::CanPaste

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.h, строка 62 · prototype

```
bool SPropertyMenuComponentPicker::CanPaste()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082904)

Комментарий исходника

```
@return True of the current clipboard contents can be pasted
```

<a id="sym-1082914"></a>

## SPropertyMenuComponentPicker::OnClear

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.h, строка 67 · prototype

```
void SPropertyMenuComponentPicker::OnClear()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082905)

Комментарий исходника

```
Clear the referenced object
```

<a id="sym-1082915"></a>

## SPropertyMenuComponentPicker::OnItemSelected

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.h, строка 73 · prototype

```
void SPropertyMenuComponentPicker::OnItemSelected(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082906)

Комментарий исходника

```
Delegate for handling selection by the actor picker.
@param	Component The chosen component
```

<a id="sym-1082916"></a>

## SPropertyMenuComponentPicker::SetValue

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertyMenuComponentPicker.h, строка 80 · prototype

```
void SPropertyMenuComponentPicker::SetValue(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082907)

Комментарий исходника

```
Set the value of the asset referenced by this property editor.
Will set the underlying property handle if there is one.
@param	InObject	The object to set the reference to
```

<a id="sym-1082917"></a>

## SPropertySceneOutliner::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertySceneOutliner.cpp, строка 13 · function

```
void SPropertySceneOutliner::Construct(const FArguments & InArgs)
```

AST · строки 13–46

```
15 Записывает в OnActorSelected значение InArgs._OnActorSelected
16 Записывает в OnGetActorFilters значение InArgs._OnGetActorFilters
18 Операция — ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SAssignNew( SceneOutlinerAnchor, SMenuAnchor ) .Placement( MenuPlacement_AboveAnchor ) .OnGetMenuContent( this, &SPropertySceneOutliner::OnGenerateSceneOutliner ) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew( SButton ) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .OnClicked( this, &SPropertySceneOutliner::OnClicked ) .ToolTipText(LOCTEXT("PickButtonLabel", "Pick Actor")) .ContentPadding(0.0f) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable(false) [ SNew( SImage ) .Image( FAppStyle::GetBrush("PropertyWindow.Button_PickActor") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ]
```

<a id="sym-1082918"></a>

## SPropertySceneOutliner::OnClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertySceneOutliner.cpp, строка 48 · function

```
FReply SPropertySceneOutliner::OnClicked()
```

AST · строки 48–52

```
50 Вызывает SceneOutlinerAnchor->SetIsOpen( true )
51 Возвращает FReply::Handled()
```

<a id="sym-1082919"></a>

## SPropertySceneOutliner::OnGenerateSceneOutliner

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertySceneOutliner.cpp, строка 54 · function

```
TSharedRef<SWidget> SPropertySceneOutliner::OnGenerateSceneOutliner()
```

AST · строки 54–74

```
56 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::Get().LoadModuleChecked<FSceneOutlinerModule>(TEXT("SceneOutliner"));
58 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
59 Вызывает OnGetActorFilters.ExecuteIfBound( InitOptions.Filters )
61 Объявляет — TSharedRef<SWidget> MenuContent = SNew(SBox) .HeightOverride(300.0f) .WidthOverride(300.0f) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ SceneOutlinerModule.CreateActorPicker(InitOptions, FOnActorPicked::CreateSP(this, &SPropertySceneOutliner::OnActorSelectedFromOutliner)) ] ];
73 Возвращает MenuContent
```

<a id="sym-1082920"></a>

## SPropertySceneOutliner::OnActorSelectedFromOutliner

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertySceneOutliner.cpp, строка 76 · function

```
void SPropertySceneOutliner::OnActorSelectedFromOutliner(AActor * InActor)
```

AST · строки 76–82

```
79 Вызывает SceneOutlinerAnchor->SetIsOpen( false )
81 Вызывает OnActorSelected.ExecuteIfBound( InActor )
```

<a id="sym-1082921"></a>

## SPropertySceneOutliner::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertySceneOutliner.h, строка 17 · function

```
SPropertySceneOutliner::SLATE_BEGIN_ARGS(SPropertySceneOutliner)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1082922"></a>

## SPropertySceneOutliner::SLATE_EVENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertySceneOutliner.h, строка 18 · prototype

```
SPropertySceneOutliner::SLATE_EVENT(FOnGetActorFilters,OnGetActorFilters)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1082923"></a>

## SPropertySceneOutliner::OnClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertySceneOutliner.h, строка 25 · prototype

```
FReply SPropertySceneOutliner::OnClicked()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082918)

<a id="sym-1082924"></a>

## SPropertySceneOutliner::OnGenerateSceneOutliner

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertySceneOutliner.h, строка 27 · prototype

```
TSharedRef<SWidget> SPropertySceneOutliner::OnGenerateSceneOutliner()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082919)

<a id="sym-1082925"></a>

## SPropertySceneOutliner::OnActorSelectedFromOutliner

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SPropertySceneOutliner.h, строка 29 · prototype

```
void SPropertySceneOutliner::OnActorSelectedFromOutliner(AActor * InActor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082920)

<a id="sym-1082926"></a>

## SResetToDefaultPropertyEditor::~SResetToDefaultPropertyEditor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SResetToDefaultPropertyEditor.cpp, строка 20 · function

```
SResetToDefaultPropertyEditor::~SResetToDefaultPropertyEditor()
```

AST · строки 20–26

```
22 Если (PropertyHandle.IsValid() && OptionalCustomResetToDefault.IsSet())
24   Вызывает PropertyHandle->ClearResetToDefaultCustomized()
```

<a id="sym-1082927"></a>

## SResetToDefaultPropertyEditor::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SResetToDefaultPropertyEditor.cpp, строка 28 · function

```
void SResetToDefaultPropertyEditor::Construct(const FArguments & InArgs,const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 28–59

```
30 Записывает в PropertyHandle значение InPropertyHandle
31 Записывает в NonVisibleState значение InArgs._NonVisibleState
32 Записывает в bValueDiffersFromDefault значение false
33 Записывает в OptionalCustomResetToDefault значение InArgs._CustomResetToDefault
35 Если (InPropertyHandle.IsValid() && OptionalCustomResetToDefault.IsSet())
37   Вызывает InPropertyHandle->MarkResetToDefaultCustomized()
41 Операция — ChildSlot [ SNew(SButton) .IsFocusable(false) .ToolTipText(this, &SResetToDefaultPropertyEditor::GetResetToolTip) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(0.0f) .Visibility(this, &SResetToDefaultPropertyEditor::GetDiffersFromDefaultAsVisibility ) .OnClicked(this, &SResetToDefaultPropertyEditor::OnResetClicked) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
58 Вызывает UpdateDiffersFromDefaultState()
```

<a id="sym-1082928"></a>

## SResetToDefaultPropertyEditor::Tick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SResetToDefaultPropertyEditor.cpp, строка 61 · function

```
void SResetToDefaultPropertyEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление UpdateDiffersFromDefaultState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает UpdateDiffersFromDefaultState()
```

<a id="sym-1082929"></a>

## SResetToDefaultPropertyEditor::GetResetToolTip

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SResetToDefaultPropertyEditor.cpp, строка 66 · function

```
FText SResetToDefaultPropertyEditor::GetResetToolTip() const
```

AST · строки 66–83

```
68 Объявляет — FString Tooltip;
69 Записывает в Tooltip значение LOCTEXT("ResetToDefaultToolTip", "Reset to Default").ToString()
71 Если ( PropertyHandle.IsValid() && !PropertyHandle->IsEditConst() && PropertyHandle->DiffersFromDefault() )
73   Объявляет — FString DefaultLabel = PropertyHandle->GetResetToDefaultLabel().ToString();
75   Если (DefaultLabel.Len() > 0)
77     Обновляет Tooltip операцией += с "\n"
78     Обновляет Tooltip операцией += с DefaultLabel
82 Возвращает FText::FromString(Tooltip)
```

<a id="sym-1082930"></a>

## SResetToDefaultPropertyEditor::OnResetClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SResetToDefaultPropertyEditor.cpp, строка 85 · function

```
FReply SResetToDefaultPropertyEditor::OnResetClicked()
```

AST · строки 85–97

```
87 Если (OptionalCustomResetToDefault.IsSet())
89   Вызывает OptionalCustomResetToDefault.GetValue().OnResetToDefaultClicked(PropertyHandle)
91 Иначе
91   Если (PropertyHandle.IsValid())
93     Вызывает PropertyHandle->ResetToDefault()
96 Возвращает FReply::Handled()
```

<a id="sym-1082931"></a>

## SResetToDefaultPropertyEditor::UpdateDiffersFromDefaultState

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SResetToDefaultPropertyEditor.cpp, строка 99 · function

```
void SResetToDefaultPropertyEditor::UpdateDiffersFromDefaultState()
```

AST · строки 99–109

```
101 Если (OptionalCustomResetToDefault.IsSet())
103   Записывает в bValueDiffersFromDefault значение OptionalCustomResetToDefault.GetValue().IsResetToDefaultVisible(PropertyHandle)
105 Иначе
105   Если (PropertyHandle.IsValid())
107     Записывает в bValueDiffersFromDefault значение PropertyHandle->CanResetToDefault()
```

<a id="sym-1082932"></a>

## SResetToDefaultPropertyEditor::GetDiffersFromDefaultAsVisibility

Source/Editor/PropertyEditor/Private/UserInterface/PropertyEditor/SResetToDefaultPropertyEditor.cpp, строка 111 · function

```
EVisibility SResetToDefaultPropertyEditor::GetDiffersFromDefaultAsVisibility() const
```

Выбирает возвращаемое выражение по условию bValueDiffersFromDefault. При истинном условии вычисляется EVisibility::Visible, при ложном — NonVisibleState.

AST · строки 111–114

```
113 Возвращает bValueDiffersFromDefault ? EVisibility::Visible : NonVisibleState
```

<a id="sym-1082933"></a>

## FBooleanPropertyTableCellPresenter::FBooleanPropertyTableCellPresenter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.cpp, строка 21 · function

```
FBooleanPropertyTableCellPresenter::FBooleanPropertyTableCellPresenter(const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

AST · строки 21–24

```
22 Инициализирует — : PropertyEditor( InPropertyEditor )
23 Пустое тело функции.
```

<a id="sym-1082934"></a>

## FBooleanPropertyTableCellPresenter::ConstructDisplayWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.cpp, строка 26 · function

```
TSharedRef<class SWidget> FBooleanPropertyTableCellPresenter::ConstructDisplayWidget()
```

AST · строки 26–68

```
28 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
30 Объявляет — TSharedRef<SBorder> Border = SNew( SBorder ) .Padding( 0 ) .VAlign( VAlign_Center ) .HAlign( HAlign_Center ) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .Content() [ SAssignNew( HorizontalBox, SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .VAlign( VAlign_Center ) .HAlign( HAlign_Center ) .Padding( FMargin( 2, 0, 2, 0 ) ) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "PropertyTable.ContentBorder" ) ) .Padding( 0 ) .Content() [ SAssignNew( FocusWidget, SPropertyEditorBool, PropertyEditor ) .ToolTipText( PropertyEditor->GetToolTipText() ) ] ] ];
55 Если (!PropertyEditor->GetPropertyHandle()->HasMetaData(TEXT("NoResetToDefault")))
57   Операция — HorizontalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(FMargin(0, 0, 2, 0)) [ SNew(SResetToDefaultPropertyEditor, PropertyEditor->GetPropertyHandle()) ]
67 Возвращает Border
```

<a id="sym-1082935"></a>

## FBooleanPropertyTableCellPresenter::RequiresDropDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.cpp, строка 70 · function

```
bool FBooleanPropertyTableCellPresenter::RequiresDropDown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–73

```
72 Возвращает false
```

<a id="sym-1082936"></a>

## FBooleanPropertyTableCellPresenter::ConstructEditModeDropDownWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.cpp, строка 75 · function

```
TSharedRef<class SWidget> FBooleanPropertyTableCellPresenter::ConstructEditModeDropDownWidget()
```

Возвращает результат FocusWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FocusWidget.ToSharedRef()
```

<a id="sym-1082937"></a>

## FBooleanPropertyTableCellPresenter::ConstructEditModeCellWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.cpp, строка 80 · function

```
TSharedRef<SWidget> FBooleanPropertyTableCellPresenter::ConstructEditModeCellWidget()
```

Возвращает результат ConstructDisplayWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает ConstructDisplayWidget()
```

<a id="sym-1082938"></a>

## FBooleanPropertyTableCellPresenter::WidgetToFocusOnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.cpp, строка 85 · function

```
TSharedRef<class SWidget> FBooleanPropertyTableCellPresenter::WidgetToFocusOnEdit()
```

Возвращает результат FocusWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FocusWidget.ToSharedRef()
```

<a id="sym-1082939"></a>

## FBooleanPropertyTableCellPresenter::GetValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.cpp, строка 90 · function

```
FString FBooleanPropertyTableCellPresenter::GetValueAsString()
```

Возвращает результат PropertyEditor->GetValueAsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает PropertyEditor->GetValueAsString()
```

<a id="sym-1082940"></a>

## FBooleanPropertyTableCellPresenter::GetValueAsText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.cpp, строка 95 · function

```
FText FBooleanPropertyTableCellPresenter::GetValueAsText()
```

Возвращает результат PropertyEditor->GetValueAsText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает PropertyEditor->GetValueAsText()
```

<a id="sym-1082941"></a>

## FBooleanPropertyTableCellPresenter::FBooleanPropertyTableCellPresenter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.h, строка 13 · prototype

```
FBooleanPropertyTableCellPresenter::FBooleanPropertyTableCellPresenter(const TSharedRef<class FPropertyEditor> & InPropertyEditor)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082933)

<a id="sym-1082942"></a>

## FBooleanPropertyTableCellPresenter::~FBooleanPropertyTableCellPresenter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.h, строка 15 · prototype

```
FBooleanPropertyTableCellPresenter::~FBooleanPropertyTableCellPresenter()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1082943"></a>

## FBooleanPropertyTableCellPresenter::ConstructDisplayWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.h, строка 17 · prototype

```
TSharedRef<class SWidget> FBooleanPropertyTableCellPresenter::ConstructDisplayWidget()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082934)

<a id="sym-1082944"></a>

## FBooleanPropertyTableCellPresenter::RequiresDropDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.h, строка 19 · prototype

```
bool FBooleanPropertyTableCellPresenter::RequiresDropDown()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082935)

<a id="sym-1082945"></a>

## FBooleanPropertyTableCellPresenter::ConstructEditModeCellWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.h, строка 21 · prototype

```
TSharedRef<class SWidget> FBooleanPropertyTableCellPresenter::ConstructEditModeCellWidget()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082937)

<a id="sym-1082946"></a>

## FBooleanPropertyTableCellPresenter::ConstructEditModeDropDownWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.h, строка 23 · prototype

```
TSharedRef<class SWidget> FBooleanPropertyTableCellPresenter::ConstructEditModeDropDownWidget()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082936)

<a id="sym-1082947"></a>

## FBooleanPropertyTableCellPresenter::WidgetToFocusOnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.h, строка 25 · prototype

```
TSharedRef<class SWidget> FBooleanPropertyTableCellPresenter::WidgetToFocusOnEdit()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082938)

<a id="sym-1082948"></a>

## FBooleanPropertyTableCellPresenter::GetValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.h, строка 27 · prototype

```
FString FBooleanPropertyTableCellPresenter::GetValueAsString()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082939)

<a id="sym-1082949"></a>

## FBooleanPropertyTableCellPresenter::GetValueAsText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.h, строка 29 · prototype

```
FText FBooleanPropertyTableCellPresenter::GetValueAsText()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082940)

<a id="sym-1082950"></a>

## FBooleanPropertyTableCellPresenter::HasReadOnlyEditMode

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/BooleanPropertyTableCellPresenter.h, строка 31 · function

```
bool FBooleanPropertyTableCellPresenter::HasReadOnlyEditMode()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1082951"></a>

## FColorPropertyTableCellPresenter::FColorPropertyTableCellPresenter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.cpp, строка 23 · function

```
FColorPropertyTableCellPresenter::FColorPropertyTableCellPresenter(const TSharedRef<class FPropertyEditor> & InPropertyEditor,const TSharedRef<class IPropertyTableUtilities> & InPropertyUtilities)
```

AST · строки 23–27

```
24 Инициализирует — : PropertyEditor( InPropertyEditor ) , PropertyUtilities( InPropertyUtilities )
26 Пустое тело функции.
```

<a id="sym-1082952"></a>

## FColorPropertyTableCellPresenter::ConstructDisplayWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.cpp, строка 29 · function

```
TSharedRef<class SWidget> FColorPropertyTableCellPresenter::ConstructDisplayWidget()
```

AST · строки 29–60

```
31 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 3.0, 0, 3.0, 0 ) ) .FillWidth( 1.0 ) .VAlign( VAlign_Center ) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "PropertyTable.CellEditing.Background" ) ) .Padding( 1 ) .Content() [ SAssignNew( FocusWidget, SPropertyEditorColor, PropertyEditor, PropertyUtilities ) .ToolTipText( PropertyEditor->GetToolTipText() ) ] ];
47 Если (!PropertyEditor->GetPropertyHandle()->HasMetaData(TEXT("NoResetToDefault")))
49   Операция — HorizontalBox->AddSlot() .AutoWidth() .VAlign( VAlign_Center ) .HAlign( HAlign_Center ) .Padding( FMargin( 0, 0, 2, 0 ) ) [ SNew( SResetToDefaultPropertyEditor, PropertyEditor->GetPropertyHandle() ) ]
59 Возвращает HorizontalBox
```

<a id="sym-1082953"></a>

## FColorPropertyTableCellPresenter::RequiresDropDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.cpp, строка 62 · function

```
bool FColorPropertyTableCellPresenter::RequiresDropDown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–65

```
64 Возвращает false
```

<a id="sym-1082954"></a>

## FColorPropertyTableCellPresenter::ConstructEditModeDropDownWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.cpp, строка 67 · function

```
TSharedRef<class SWidget> FColorPropertyTableCellPresenter::ConstructEditModeDropDownWidget()
```

AST · строки 67–70

```
69 Возвращает SNullWidget::NullWidget
```

<a id="sym-1082955"></a>

## FColorPropertyTableCellPresenter::ConstructEditModeCellWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.cpp, строка 72 · function

```
TSharedRef<SWidget> FColorPropertyTableCellPresenter::ConstructEditModeCellWidget()
```

Возвращает результат ConstructDisplayWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает ConstructDisplayWidget()
```

<a id="sym-1082956"></a>

## FColorPropertyTableCellPresenter::WidgetToFocusOnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.cpp, строка 77 · function

```
TSharedRef<class SWidget> FColorPropertyTableCellPresenter::WidgetToFocusOnEdit()
```

Возвращает результат FocusWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает FocusWidget.ToSharedRef()
```

<a id="sym-1082957"></a>

## FColorPropertyTableCellPresenter::GetValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.cpp, строка 82 · function

```
FString FColorPropertyTableCellPresenter::GetValueAsString()
```

Возвращает результат PropertyEditor->GetValueAsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает PropertyEditor->GetValueAsString()
```

<a id="sym-1082958"></a>

## FColorPropertyTableCellPresenter::GetValueAsText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.cpp, строка 87 · function

```
FText FColorPropertyTableCellPresenter::GetValueAsText()
```

Возвращает результат PropertyEditor->GetValueAsText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает PropertyEditor->GetValueAsText()
```

<a id="sym-1082959"></a>

## FColorPropertyTableCellPresenter::FColorPropertyTableCellPresenter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.h, строка 13 · prototype

```
FColorPropertyTableCellPresenter::FColorPropertyTableCellPresenter(const TSharedRef<class FPropertyEditor> & InPropertyEditor,const TSharedRef<class IPropertyTableUtilities> & InPropertyUtilities)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082951)

<a id="sym-1082960"></a>

## FColorPropertyTableCellPresenter::~FColorPropertyTableCellPresenter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.h, строка 15 · prototype

```
FColorPropertyTableCellPresenter::~FColorPropertyTableCellPresenter()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1082961"></a>

## FColorPropertyTableCellPresenter::ConstructDisplayWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.h, строка 17 · prototype

```
TSharedRef<class SWidget> FColorPropertyTableCellPresenter::ConstructDisplayWidget()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082952)

<a id="sym-1082962"></a>

## FColorPropertyTableCellPresenter::RequiresDropDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.h, строка 19 · prototype

```
bool FColorPropertyTableCellPresenter::RequiresDropDown()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082953)

<a id="sym-1082963"></a>

## FColorPropertyTableCellPresenter::ConstructEditModeCellWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.h, строка 21 · prototype

```
TSharedRef<class SWidget> FColorPropertyTableCellPresenter::ConstructEditModeCellWidget()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082955)

<a id="sym-1082964"></a>

## FColorPropertyTableCellPresenter::ConstructEditModeDropDownWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.h, строка 23 · prototype

```
TSharedRef<class SWidget> FColorPropertyTableCellPresenter::ConstructEditModeDropDownWidget()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082954)

<a id="sym-1082965"></a>

## FColorPropertyTableCellPresenter::WidgetToFocusOnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.h, строка 25 · prototype

```
TSharedRef<class SWidget> FColorPropertyTableCellPresenter::WidgetToFocusOnEdit()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082956)

<a id="sym-1082966"></a>

## FColorPropertyTableCellPresenter::GetValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.h, строка 27 · prototype

```
FString FColorPropertyTableCellPresenter::GetValueAsString()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082957)

<a id="sym-1082967"></a>

## FColorPropertyTableCellPresenter::GetValueAsText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.h, строка 29 · prototype

```
FText FColorPropertyTableCellPresenter::GetValueAsText()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082958)

<a id="sym-1082968"></a>

## FColorPropertyTableCellPresenter::HasReadOnlyEditMode

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColorPropertyTableCellPresenter.h, строка 31 · function

```
bool FColorPropertyTableCellPresenter::HasReadOnlyEditMode()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1082969"></a>

## ColumnWidgetFactory::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColumnWidgetFactory.cpp, строка 19 · function

```
bool ColumnWidgetFactory::Supports(const TSharedRef<IPropertyTableColumn> & Column)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-1082970"></a>

## ColumnWidgetFactory::CreateColumnHeaderWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColumnWidgetFactory.cpp, строка 24 · function

```
TSharedRef<SColumnHeader> ColumnWidgetFactory::CreateColumnHeaderWidget(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<class IPropertyTableUtilities> & Utilities,const TSharedPtr<IPropertyTableCustomColumn> & Customization,const FName & Style)
```

AST · строки 24–81

```
26 Объявляет — const TSharedRef< IDataSource > ColumnDataSource = Column->GetDataSource();
28 Если ( TEXT("ObjectName") == Column->GetId() )
30   Возвращает SNew( SObjectNameColumnHeader, Column, Utilities ) .Style( Style ) .Customization( Customization )
35 Если ( TEXT("RowHeader") == Column->GetId() )
37   Возвращает SNew( SRowHeaderColumnHeader, Column, Utilities ) .Style( Style )
41 Если ( TEXT("PropertyName") == Column->GetId() )
43   Возвращает SNew( SPropertyNameColumnHeader, Column, Utilities ) .Style( Style ) .Customization( Customization )
49 Объявляет — const TWeakObjectPtr< UObject > Object = ColumnDataSource->AsUObject();
50 Объявляет — const TSharedPtr< FPropertyPath > Path = ColumnDataSource->AsPropertyPath();
51 Если ( Path.IsValid() )
53   Объявляет — TWeakFieldPtr< const FProperty > Property = Path->GetLeafMostProperty().Property;
54   Вызывает check( Property.IsValid() )
56   Если ( Property->IsA( FBoolProperty::StaticClass() ) )
58     Возвращает SNew( SBoolColumnHeader, Column, Utilities ) .Style( Style ) .Customization( Customization )
64   Если ( CastField<const FStructProperty>(Property.Get()) && (CastField<const FStructProperty>(Property.Get())->Struct->GetFName()==NAME_Color || CastField<const FStructProperty>(Property.Get())->Struct->GetFName()==NAME_LinearColor) )
66     Возвращает SNew( SColorColumnHeader, Column, Utilities ) .Style( Style ) .Customization( Customization )
71 Иначе
71   Если ( Object.IsValid() )
73     Возвращает SNew( SObjectColumnHeader, Column, Utilities ) .Style( Style ) .Customization( Customization )
78 Возвращает SNew( STextColumnHeader, Column, Utilities ) .Style( Style ) .Customization( Customization )
```

<a id="sym-1082971"></a>

## ColumnWidgetFactory::Supports

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColumnWidgetFactory.h, строка 12 · prototype

```
bool ColumnWidgetFactory::Supports(const TSharedRef<class IPropertyTableColumn> & Column)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082969)

<a id="sym-1082972"></a>

## ColumnWidgetFactory::CreateColumnHeaderWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ColumnWidgetFactory.h, строка 14 · prototype

```
TSharedRef<class SColumnHeader> ColumnWidgetFactory::CreateColumnHeaderWidget(const TSharedRef<class IPropertyTableColumn> & Column,const TSharedRef<class IPropertyTableUtilities> & Utilities,const TSharedPtr<IPropertyTableCustomColumn> & Customization,const FName & Style)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082970)

<a id="sym-1082973"></a>

## FObjectNameTableCellPresenter::FObjectNameTableCellPresenter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ObjectNameTableCellPresenter.h, строка 27 · function

```
FObjectNameTableCellPresenter::FObjectNameTableCellPresenter(const TSharedRef<IPropertyTableCell> & InCell)
```

AST · строки 27–32

```
28 Инициализирует — : FocusWidget( SNullWidget::NullWidget ) , Cell( InCell )
30 Пустое тело функции.
```

<a id="sym-1082974"></a>

## FObjectNameTableCellPresenter::~FObjectNameTableCellPresenter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ObjectNameTableCellPresenter.h, строка 34 · prototype

```
FObjectNameTableCellPresenter::~FObjectNameTableCellPresenter()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1082975"></a>

## FObjectNameTableCellPresenter::ConstructDisplayWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ObjectNameTableCellPresenter.h, строка 36 · function

```
TSharedRef<class SWidget> FObjectNameTableCellPresenter::ConstructDisplayWidget()
```

AST · строки 36–48

```
38 Возвращает SNew( SBox ) .VAlign( VAlign_Center) .Padding( FMargin( 4, 0, 2, 0 ) ) [ ConstructNameWidget( PropertyTableConstants::NormalFontStyle ) ] .ToolTip ( SNew( SToolTip )[ ConstructNameWidget( PropertyTableConstants::NormalFontStyle ) ] )
```

<a id="sym-1082976"></a>

## FObjectNameTableCellPresenter::RequiresDropDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ObjectNameTableCellPresenter.h, строка 50 · function

```
bool FObjectNameTableCellPresenter::RequiresDropDown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-1082977"></a>

## FObjectNameTableCellPresenter::ConstructEditModeCellWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ObjectNameTableCellPresenter.h, строка 52 · function

```
TSharedRef<class SWidget> FObjectNameTableCellPresenter::ConstructEditModeCellWidget()
```

AST · строки 52–69

```
54 Объявляет — TSharedPtr< SEditableTextBox > NewFocusWidget;
55 Объявляет — TSharedRef< class SWidget > Result = SNew( SBox ) .VAlign( VAlign_Center) .Padding( FMargin( 2, 0, 2, 0 ) ) [ SAssignNew( NewFocusWidget, SEditableTextBox ) .Text( Cell, &IPropertyTableCell::GetValueAsText ) .Font( FAppStyle::GetFontStyle( PropertyTableConstants::NormalFontStyle ) ) .IsReadOnly( true ) ];
66 Записывает в FocusWidget значение NewFocusWidget
68 Возвращает Result
```

<a id="sym-1082978"></a>

## FObjectNameTableCellPresenter::ConstructEditModeDropDownWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ObjectNameTableCellPresenter.h, строка 71 · function

```
TSharedRef<class SWidget> FObjectNameTableCellPresenter::ConstructEditModeDropDownWidget()
```

AST · строки 71–71

```
71 Возвращает SNullWidget::NullWidget
```

<a id="sym-1082979"></a>

## FObjectNameTableCellPresenter::WidgetToFocusOnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ObjectNameTableCellPresenter.h, строка 73 · function

```
TSharedRef<class SWidget> FObjectNameTableCellPresenter::WidgetToFocusOnEdit()
```

AST · строки 73–73

```
73 Возвращает FocusWidget.Pin().ToSharedRef()
```

<a id="sym-1082980"></a>

## FObjectNameTableCellPresenter::GetValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ObjectNameTableCellPresenter.h, строка 75 · function

```
FString FObjectNameTableCellPresenter::GetValueAsString()
```

Возвращает результат Cell->GetValueAsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает Cell->GetValueAsString()
```

<a id="sym-1082981"></a>

## FObjectNameTableCellPresenter::GetValueAsText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ObjectNameTableCellPresenter.h, строка 77 · function

```
FText FObjectNameTableCellPresenter::GetValueAsText()
```

Возвращает результат Cell->GetValueAsText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает Cell->GetValueAsText()
```

<a id="sym-1082982"></a>

## FObjectNameTableCellPresenter::HasReadOnlyEditMode

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ObjectNameTableCellPresenter.h, строка 79 · function

```
bool FObjectNameTableCellPresenter::HasReadOnlyEditMode()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-1082983"></a>

## FObjectNameTableCellPresenter::ConstructNameWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ObjectNameTableCellPresenter.h, строка 84 · function

```
TSharedRef<SWidget> FObjectNameTableCellPresenter::ConstructNameWidget(const FName & TextFontStyle)
```

AST · строки 84–118

```
86 Объявляет — TSharedRef< SHorizontalBox > NameBox = SNew( SHorizontalBox );
87 Объявляет — const FString& DisplayNameText = Cell->GetValueAsString();
89 Объявляет — TArray< FString > DisplayNamePieces;
90 Вызывает DisplayNameText.ParseIntoArray(DisplayNamePieces, TEXT("->"), true)
92 Цикл — for (int Index = 0; Index < DisplayNamePieces.Num(); Index++)
94   Операция — NameBox->AddSlot() .AutoWidth() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( TextFontStyle ) ) .Text( FText::FromString(DisplayNamePieces[ Index ]) ) .ColorAndOpacity(this, &FObjectNameTableCellPresenter::GetTextForegroundColor) ]
103   Если ( Index < DisplayNamePieces.Num() - 1 )
105     Операция — NameBox->AddSlot() .AutoWidth() .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) [ SNew( SImage ) .ColorAndOpacity( FSlateColor::UseForeground() ) .Image( FAppStyle::GetBrush( "PropertyTable.HeaderRow.Column.PathDelimiter" ) ) ]
117 Возвращает NameBox
```

<a id="sym-1082984"></a>

## FObjectNameTableCellPresenter::GetTextForegroundColor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/ObjectNameTableCellPresenter.h, строка 120 · function

```
FSlateColor FObjectNameTableCellPresenter::GetTextForegroundColor() const
```

AST · строки 120–128

```
122 Если (Cell->GetTable()->GetSelectedCells().Contains( Cell ))
124   Возвращает FStyleColors::White
127 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1082985"></a>

## FPropertyTableWidgetHandle::FPropertyTableWidgetHandle

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/PropertyTableWidgetHandle.h, строка 11 · function

```
FPropertyTableWidgetHandle::FPropertyTableWidgetHandle(const TSharedRef<SPropertyTable> & InPropertyTableWidget)
```

AST · строки 11–12

```
12 Инициализирует — : PropertyTableWidget(InPropertyTableWidget)
12 Пустое тело функции.
```

<a id="sym-1082986"></a>

## FPropertyTableWidgetHandle::~FPropertyTableWidgetHandle

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/PropertyTableWidgetHandle.h, строка 14 · prototype

```
FPropertyTableWidgetHandle::~FPropertyTableWidgetHandle()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1082987"></a>

## FPropertyTableWidgetHandle::RequestRefresh

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/PropertyTableWidgetHandle.h, строка 16 · function

```
void FPropertyTableWidgetHandle::RequestRefresh()
```

Передаёт управление PropertyTableWidget->RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает PropertyTableWidget->RequestRefresh()
```

<a id="sym-1082988"></a>

## FPropertyTableWidgetHandle::GetWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/PropertyTableWidgetHandle.h, строка 21 · function

```
TSharedRef<SWidget> FPropertyTableWidgetHandle::GetWidget()
```

AST · строки 21–24

```
23 Возвращает PropertyTableWidget
```

<a id="sym-1082989"></a>

## SBoolColumnHeader::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SBoolColumnHeader.h, строка 17 · function

```
SBoolColumnHeader::SLATE_BEGIN_ARGS(SBoolColumnHeader)
```

AST · строки 17–20

```
18 Инициализирует — : _Style( TEXT("PropertyTable") ) , _Customization()
20 Пустое тело функции.
```

<a id="sym-1082990"></a>

## SBoolColumnHeader::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SBoolColumnHeader.h, строка 21 · function

```
SBoolColumnHeader::SLATE_ARGUMENT(FName,Style)
```

Границы Ctags · строки 21–34

```
27 Записывает в Style значение InArgs._Style
29 Объявляет — SColumnHeader::FArguments ColumnArgs;
30 Вызывает ColumnArgs.Style( Style )
31 Вызывает ColumnArgs.Customization( InArgs._Customization )
33 Вызывает SColumnHeader::Construct( ColumnArgs, InPropertyTableColumn, InPropertyUtilities )
```

<a id="sym-1082991"></a>

## SBoolColumnHeader::GenerateCell

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SBoolColumnHeader.h, строка 36 · function

```
TSharedRef<SWidget> SBoolColumnHeader::GenerateCell(const TSharedRef<class IPropertyTableRow> & PropertyTableRow)
```

AST · строки 36–56

```
38 Объявляет — TSharedRef< IPropertyTableCell > Cell = Column->GetCell( PropertyTableRow );
40 Объявляет — TSharedPtr< IPropertyTableCellPresenter > CellPresenter( NULL );
42 Если ( Customization.IsValid() )
44   Записывает в CellPresenter значение Customization->CreateCellPresenter( Cell, Utilities.ToSharedRef(), Style )
47 Если ( !CellPresenter.IsValid() && Cell->IsBound() )
49   Объявляет — TSharedRef< FPropertyEditor > PropertyEditor = FPropertyEditor::Create( Cell->GetNode().ToSharedRef(), Utilities.ToSharedRef() );
50   Записывает в CellPresenter значение MakeShareable( new FBooleanPropertyTableCellPresenter( PropertyEditor ) )
53 Возвращает SNew( SPropertyTableCell, Cell ) .Presenter( CellPresenter ) .Style( Style )
```

<a id="sym-1082992"></a>

## SColorColumnHeader::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SColorColumnHeader.h, строка 17 · function

```
SColorColumnHeader::SLATE_BEGIN_ARGS(SColorColumnHeader)
```

AST · строки 17–20

```
18 Инициализирует — : _Style( TEXT("PropertyTable") ) , _Customization()
20 Пустое тело функции.
```

<a id="sym-1082993"></a>

## SColorColumnHeader::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SColorColumnHeader.h, строка 21 · function

```
SColorColumnHeader::SLATE_ARGUMENT(FName,Style)
```

Границы Ctags · строки 21–34

```
27 Записывает в Style значение InArgs._Style
29 Объявляет — SColumnHeader::FArguments ColumnArgs;
30 Вызывает ColumnArgs.Style( Style )
31 Вызывает ColumnArgs.Customization( InArgs._Customization )
33 Вызывает SColumnHeader::Construct( ColumnArgs, InPropertyTableColumn, InPropertyUtilities )
```

<a id="sym-1082994"></a>

## SColorColumnHeader::GenerateCell

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SColorColumnHeader.h, строка 36 · function

```
TSharedRef<SWidget> SColorColumnHeader::GenerateCell(const TSharedRef<class IPropertyTableRow> & PropertyTableRow)
```

AST · строки 36–56

```
38 Объявляет — TSharedRef< IPropertyTableCell > Cell = Column->GetCell( PropertyTableRow );
40 Объявляет — TSharedPtr< IPropertyTableCellPresenter > CellPresenter( NULL );
42 Если ( Customization.IsValid() )
44   Записывает в CellPresenter значение Customization->CreateCellPresenter( Cell, Utilities.ToSharedRef(), Style )
47 Если ( !CellPresenter.IsValid() && Cell->IsBound() )
49   Объявляет — TSharedRef< FPropertyEditor > PropertyEditor = FPropertyEditor::Create( Cell->GetNode().ToSharedRef(), Utilities.ToSharedRef() );
50   Записывает в CellPresenter значение MakeShareable( new FColorPropertyTableCellPresenter( PropertyEditor, Utilities.ToSharedRef() ) )
53 Возвращает SNew( SPropertyTableCell, Cell ) .Presenter( CellPresenter ) .Style( Style )
```

<a id="sym-1082995"></a>

## SColumnHeader::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SColumnHeader.h, строка 27 · function

```
SColumnHeader::SLATE_BEGIN_ARGS(SColumnHeader)
```

AST · строки 27–30

```
28 Инициализирует — : _Style( TEXT("PropertyTable") ) , _Customization()
30 Пустое тело функции.
```

<a id="sym-1082996"></a>

## SColumnHeader::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SColumnHeader.h, строка 31 · prototype

```
SColumnHeader::SLATE_ARGUMENT(FName,Style)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1082997"></a>

## SColumnHeader::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SColumnHeader.h, строка 40 · function

```
void SColumnHeader::Construct(const FArguments & InArgs,const TSharedRef<class IPropertyTableColumn> & InPropertyTableColumn,const TSharedRef<class IPropertyTableUtilities> & InUtilities)
```

AST · строки 40–83

```
42 Записывает в Customization значение InArgs._Customization
43 Записывает в Utilities значение InUtilities
44 Записывает в Column значение InPropertyTableColumn
46 Объявляет — TSharedPtr< SWidget > ColumnLabel;
47 Если ( Customization.IsValid() )
49   Записывает в ColumnLabel значение Customization->CreateColumnLabel( InPropertyTableColumn, InUtilities, InArgs._Style )
52 Если ( !ColumnLabel.IsValid() )
54   Записывает в ColumnLabel значение ConstructNameWidget( InArgs._Style, "NormalFont" )
57 Операция — ChildSlot .Padding( FMargin( 0, 2, 0, 2 ) ) .VAlign( VAlign_Center ) [ ColumnLabel.ToSharedRef() ]
64 Объявляет — TSharedPtr< SToolTip > ColumnHeaderToolTip;
66 Объявляет — const TWeakObjectPtr< UObject > Object = Column->GetDataSource()->AsUObject();
67 Объявляет — const TSharedPtr< FPropertyPath > PropertyPath = Column->GetDataSource()->AsPropertyPath();
69 Если ( Object.IsValid() )
71   Записывает в ColumnHeaderToolTip значение SNew( SToolTip ).Text( FText::FromString(Object->GetName()) )
73 Иначе
73   Если ( PropertyPath.IsValid() && PropertyPath->GetNumProperties() > 0 )
75     Объявляет — const FProperty* Property = PropertyPath->GetLeafMostProperty().Property.Get();
76     Объявляет — const FText& DisplayNameText = Column->GetDisplayName();
77     Объявляет — const FString DocumentationLink = PropertyEditorHelpers::GetDocumentationLink( Property );
78     Объявляет — const FString DocumentationExcerptName = PropertyEditorHelpers::GetDocumentationExcerptName( Property );
79     Записывает в ColumnHeaderToolTip значение IDocumentation::Get()->CreateToolTip( DisplayNameText, NULL, DocumentationLink, DocumentationExcerptName )
82 Вызывает this->SetToolTip( ColumnHeaderToolTip )
```

<a id="sym-1082998"></a>

## SColumnHeader::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SColumnHeader.h, строка 85 · function

```
FReply SColumnHeader::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 85–94

```
87 Если ( !Column->IsFrozen() && MouseEvent.IsMouseButtonDown( EKeys::MiddleMouseButton ) )
89   Вызывает Utilities->RemoveColumn( Column.ToSharedRef() )
90   Возвращает FReply::Handled()
93 Возвращает FReply::Unhandled()
```

<a id="sym-1082999"></a>

## SColumnHeader::ConstructNameWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SColumnHeader.h, строка 99 · function

```
TSharedRef<SWidget> SColumnHeader::ConstructNameWidget(const FName & Style,const FName & TextFontStyle)
```

AST · строки 99–120

```
101 Объявляет — TSharedRef< SHorizontalBox > NameBox = SNew( SHorizontalBox );
102 Объявляет — const FText& DisplayNameText = Column->GetDisplayName();
104 Объявляет — TArray< FString > DisplayNamePieces;
105 Вызывает DisplayNameText.ToString().ParseIntoArray(DisplayNamePieces, TEXT("->"), true)
107 Если (!DisplayNamePieces.IsEmpty())
110   Операция — NameBox->AddSlot() .AutoWidth() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( TextFontStyle ) ) .Text( FText::FromString(DisplayNamePieces[ DisplayNamePieces.Num() - 1 ]) ) ]
119 Возвращает NameBox
```

<a id="sym-1083000"></a>

## SObjectColumnHeader::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SObjectColumnHeader.h, строка 21 · function

```
SObjectColumnHeader::SLATE_BEGIN_ARGS(SObjectColumnHeader)
```

AST · строки 21–24

```
22 Инициализирует — : _Style( TEXT("PropertyTable") ) , _Customization()
24 Пустое тело функции.
```

