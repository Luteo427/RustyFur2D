# Записи 1047001–1048000

[По модулям](README.md) · [Предыдущий том](symbols-1047.md) · [Следующий том](symbols-1049.md)

<a id="sym-1047001"></a>

## FBlueprintNamespaceUtilities::GetDefaultBlueprintNamespaceType

Source/Editor/Kismet/Public/BlueprintNamespaceUtilities.h, строка 90 · prototype

```
UE_API EDefaultBlueprintNamespaceType FBlueprintNamespaceUtilities::GetDefaultBlueprintNamespaceType()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043618)

Комментарий исходника

```
@return The default Blueprint namespace type objects/assets should use. Currently used for debugging/testing.
```

<a id="sym-1047002"></a>

## FBlueprintNamespaceUtilities::DECLARE_MULTICAST_DELEGATE

Source/Editor/Kismet/Public/BlueprintNamespaceUtilities.h, строка 93 · prototype

```
FBlueprintNamespaceUtilities::DECLARE_MULTICAST_DELEGATE(FOnDefaultBlueprintNamespaceTypeChanged)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDefaultBlueprintNamespaceTypeChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1047003"></a>

## FBlueprintNamespaceUtilities::OnDefaultBlueprintNamespaceTypeChanged

Source/Editor/Kismet/Public/BlueprintNamespaceUtilities.h, строка 94 · prototype

```
UE_API FOnDefaultBlueprintNamespaceTypeChanged & FBlueprintNamespaceUtilities::OnDefaultBlueprintNamespaceTypeChanged()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043619)

<a id="sym-1047004"></a>

## FBlueprintNamespaceUtilities::RefreshBlueprintEditorFeatures

Source/Editor/Kismet/Public/BlueprintNamespaceUtilities.h, строка 99 · prototype

```
UE_API void FBlueprintNamespaceUtilities::RefreshBlueprintEditorFeatures()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043620)

Комментарий исходника

```
Refresh the Blueprint editor environment to align with current namespace editor feature settings.
```

<a id="sym-1047005"></a>

## FBlueprintNamespaceUtilities::ConvertPackagePathToNamespacePath

Source/Editor/Kismet/Public/BlueprintNamespaceUtilities.h, строка 107 · prototype

```
UE_API void FBlueprintNamespaceUtilities::ConvertPackagePathToNamespacePath(const FString & InPackagePath,FString & OutNamespacePath)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043610)

Комментарий исходника

```
Helper method to convert a package path to a Blueprint namespace identifier string.

@param InPackagePath		Package path input string.
@param OutNamespacePath	The input string converted to namespace identifier format.
```

<a id="sym-1047006"></a>

## CallStackViewer::UpdateDisplayedCallstack

Source/Editor/Kismet/Public/CallStackViewer.h, строка 15 · prototype

```
void CallStackViewer::UpdateDisplayedCallstack(TArrayView<const FFrame * const> ScriptStack)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043771)

<a id="sym-1047007"></a>

## CallStackViewer::GetTabName

Source/Editor/Kismet/Public/CallStackViewer.h, строка 16 · prototype

```
FName CallStackViewer::GetTabName()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043772)

<a id="sym-1047008"></a>

## CallStackViewer::RegisterTabSpawner

Source/Editor/Kismet/Public/CallStackViewer.h, строка 17 · prototype

```
void CallStackViewer::RegisterTabSpawner(FTabManager & TabManager)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043773)

<a id="sym-1047009"></a>

## FDebugLineItem::~FDebugLineItem

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 81 · prototype

```
FDebugLineItem::~FDebugLineItem()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1047010"></a>

## FDebugLineItem::GenerateNameWidget

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 84 · prototype

```
UE_API TSharedRef<SWidget> FDebugLineItem::GenerateNameWidget(TSharedPtr<FString> InSearchString)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043803)

Комментарий исходника

```
Create the widget for the name column
```

<a id="sym-1047011"></a>

## FDebugLineItem::GenerateValueWidget

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 87 · prototype

```
UE_API TSharedRef<SWidget> FDebugLineItem::GenerateValueWidget(TSharedPtr<FString> InSearchString)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043804)

Комментарий исходника

```
Create the widget for the value column
```

<a id="sym-1047012"></a>

## FDebugLineItem::MakeMenu

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 90 · prototype

```
UE_API void FDebugLineItem::MakeMenu(class FMenuBuilder & MenuBuilder,bool bInDebuggerTab)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043805)

Комментарий исходника

```
Add standard context menu items that can act on any node of the tree
```

<a id="sym-1047013"></a>

## FDebugLineItem::ExtendContextMenu

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 93 · prototype

```
UE_API void FDebugLineItem::ExtendContextMenu(class FMenuBuilder & MenuBuilder,bool bInDebuggerTab)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043806)

Комментарий исходника

```
Add context menu items that can act on this node of the tree
```

<a id="sym-1047014"></a>

## FDebugLineItem::GatherChildrenBase

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 96 · function

```
void FDebugLineItem::GatherChildrenBase(TArray<FDebugTreeItemPtr> & OutChildren,const FString & InSearchString,bool bRespectSearch=true)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1047015"></a>

## FDebugLineItem::HasChildren

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 99 · prototype

```
UE_API bool FDebugLineItem::HasChildren() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043810)

Комментарий исходника

```
returns whether this tree node has children (used by drop down arrows)
```

<a id="sym-1047016"></a>

## FDebugLineItem::CanHaveChildren

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 102 · function

```
bool FDebugLineItem::CanHaveChildren()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–102

```
102 Возвращает false
```

<a id="sym-1047017"></a>

## FDebugLineItem::GetParentObject

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 105 · function

```
UObject * FDebugLineItem::GetParentObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 105–105

```
105 Возвращает nullptr
```

<a id="sym-1047018"></a>

## FDebugLineItem::GetType

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 107 · function

```
EDebugLineType FDebugLineItem::GetType() const
```

AST · строки 107–110

```
109 Возвращает Type
```

<a id="sym-1047019"></a>

## FDebugLineItem::GetNameIcon

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 113 · prototype

```
UE_API TSharedRef<SWidget> FDebugLineItem::GetNameIcon()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043811)

Комментарий исходника

```
returns a widget that will go to the left of the Name Widget.
```

<a id="sym-1047020"></a>

## FDebugLineItem::GetValueIcon

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 116 · prototype

```
UE_API TSharedRef<SWidget> FDebugLineItem::GetValueIcon()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043812)

Комментарий исходника

```
returns a widget that will go to the left of the Value Widget.
```

<a id="sym-1047021"></a>

## FDebugLineItem::GetHighlightText

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 119 · prototype

```
UE_API FText FDebugLineItem::GetHighlightText(const TSharedPtr<FString> InSearchString) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043813)

Комментарий исходника

```
returns current value of Search String
```

<a id="sym-1047022"></a>

## FDebugLineItem::GetBlueprintForObject

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 125 · prototype

```
UE_API UBlueprint * FDebugLineItem::GetBlueprintForObject(UObject * ParentObject)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043814)

Комментарий исходника

```
Helper function to try to get the blueprint for a given object;
Returns the blueprint that was used to create the instance if there was one
Returns the object itself if it is already a blueprint
Otherwise returns NULL
```

<a id="sym-1047023"></a>

## FDebugLineItem::GetClassForObject

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 127 · prototype

```
UE_API UBlueprintGeneratedClass * FDebugLineItem::GetClassForObject(UObject * ParentObject)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043815)

<a id="sym-1047024"></a>

## FDebugLineItem::IsDebugLineTypeActive

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 129 · prototype

```
UE_API bool FDebugLineItem::IsDebugLineTypeActive(EDebugLineType Type)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043816)

<a id="sym-1047025"></a>

## FDebugLineItem::OnDebugLineTypeActiveChanged

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 130 · prototype

```
UE_API void FDebugLineItem::OnDebugLineTypeActiveChanged(ECheckBoxState CheckState,EDebugLineType Type)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043817)

<a id="sym-1047026"></a>

## FDebugLineItem::SetBreakpointParentItemBlueprint

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 132 · prototype

```
UE_API void FDebugLineItem::SetBreakpointParentItemBlueprint(FDebugTreeItemPtr InBreakpointParentItem,TWeakObjectPtr<UBlueprint> InBlueprint)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043985)

<a id="sym-1047027"></a>

## FDebugLineItem::UpdateSearch

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 135 · prototype

```
UE_API void FDebugLineItem::UpdateSearch(const FString & InSearchString,ESearchFlags SearchFlags)
```

Комментарий исходника

```
updates bVisible and bParentsMatchSearch based on this node alone
```

<a id="sym-1047028"></a>

## FDebugLineItem::IsVisible

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 137 · prototype

```
UE_API bool FDebugLineItem::IsVisible()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043808)

<a id="sym-1047029"></a>

## FDebugLineItem::DoParentsMatchSearch

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 138 · prototype

```
UE_API bool FDebugLineItem::DoParentsMatchSearch()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043809)

<a id="sym-1047030"></a>

## FDebugLineItem::GetDescription

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 141 · prototype

```
UE_API FText FDebugLineItem::GetDescription() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043798)

Комментарий исходника

```
@return The text to display in the value column, unless GenerateValueWidget is overridden
```

<a id="sym-1047031"></a>

## FDebugLineItem::FDebugLineItem

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 145 · function

```
FDebugLineItem::FDebugLineItem(EDebugLineType InType)
```

AST · строки 145–148

```
146 Инициализирует — : Type(InType)
147 Пустое тело функции.
```

<a id="sym-1047032"></a>

## FDebugLineItem::Duplicate

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 151 · prototype

```
FDebugLineItem * FDebugLineItem::Duplicate() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047033"></a>

## FDebugLineItem::Compare

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 154 · prototype

```
bool FDebugLineItem::Compare(const FDebugLineItem * Other) const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047034"></a>

## FDebugLineItem::GetHash

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 157 · prototype

```
uint32 FDebugLineItem::GetHash() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047035"></a>

## FDebugLineItem::UpdateData

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 161 · function

```
void FDebugLineItem::UpdateData(const FDebugLineItem & NewerData)
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-1047036"></a>

## FDebugLineItem::GetName

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 164 · prototype

```
UE_API FText FDebugLineItem::GetName() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043796)

Комментарий исходника

```
@return The actual underlying name of the item, for search compatibility
```

<a id="sym-1047037"></a>

## FDebugLineItem::GetDisplayName

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 167 · prototype

```
UE_API FText FDebugLineItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043797)

Комментарий исходника

```
@return The text to display in the name column, unless GenerateNameWidget is overridden
```

<a id="sym-1047038"></a>

## FDebugLineItem::HasName

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 169 · prototype

```
UE_API bool FDebugLineItem::HasName() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043799)

<a id="sym-1047039"></a>

## FDebugLineItem::HasValue

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 170 · prototype

```
UE_API bool FDebugLineItem::HasValue() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043800)

<a id="sym-1047040"></a>

## FDebugLineItem::CopyNameToClipboard

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 171 · prototype

```
UE_API void FDebugLineItem::CopyNameToClipboard() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043801)

<a id="sym-1047041"></a>

## FDebugLineItem::CopyValueToClipboard

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 172 · prototype

```
UE_API void FDebugLineItem::CopyValueToClipboard() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043802)

<a id="sym-1047042"></a>

## SKismetDebugTreeView::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 192 · function

```
SKismetDebugTreeView::SLATE_BEGIN_ARGS(SKismetDebugTreeView)
```

AST · строки 192–196

```
193 Инициализирует — : _SelectionMode(ESelectionMode::Single) , _OnExpansionChanged() , _InDebuggerTab(false)
196 Пустое тело функции.
```

<a id="sym-1047043"></a>

## SKismetDebugTreeView::Construct

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 205 · prototype

```
UE_API void SKismetDebugTreeView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044028)

<a id="sym-1047044"></a>

## SKismetDebugTreeView::Tick

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 208 · prototype

```
UE_API void SKismetDebugTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044029)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1047045"></a>

## SKismetDebugTreeView::AddTreeItemUnique

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 212 · prototype

```
UE_API void SKismetDebugTreeView::AddTreeItemUnique(const FDebugTreeItemPtr & Item)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044030)

Комментарий исходника

```
Adds a root level TreeItem
```

<a id="sym-1047046"></a>

## SKismetDebugTreeView::RemoveTreeItem

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 215 · prototype

```
UE_API bool SKismetDebugTreeView::RemoveTreeItem(const FDebugTreeItemPtr & Item)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044031)

Комментарий исходника

```
Removes a root level TreeItem
```

<a id="sym-1047047"></a>

## SKismetDebugTreeView::ClearTreeItems

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 218 · prototype

```
UE_API void SKismetDebugTreeView::ClearTreeItems()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044032)

Комментарий исходника

```
Clears all root level Tree Items
```

<a id="sym-1047048"></a>

## SKismetDebugTreeView::SetSearchText

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 221 · prototype

```
UE_API void SKismetDebugTreeView::SetSearchText(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044033)

Комментарий исходника

```
Updates search text and requests the Tree be updated
```

<a id="sym-1047049"></a>

## SKismetDebugTreeView::RequestUpdateFilteredItems

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 224 · prototype

```
UE_API void SKismetDebugTreeView::RequestUpdateFilteredItems()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044034)

Комментарий исходника

```
Requests for an update of the tree at the next tick
```

<a id="sym-1047050"></a>

## SKismetDebugTreeView::GetRootTreeItems

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 227 · prototype

```
UE_API const TArray<FDebugTreeItemPtr> & SKismetDebugTreeView::GetRootTreeItems() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044035)

Комментарий исходника

```
Returns the Array of Root Tree Items
```

<a id="sym-1047051"></a>

## SKismetDebugTreeView::GetSelectedItems

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 230 · prototype

```
UE_API int32 SKismetDebugTreeView::GetSelectedItems(TArray<FDebugTreeItemPtr> & OutItems)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044036)

Комментарий исходника

```
Passthrough functions to the TreeView
```

<a id="sym-1047052"></a>

## SKismetDebugTreeView::ClearExpandedItems

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 231 · prototype

```
UE_API void SKismetDebugTreeView::ClearExpandedItems()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044037)

<a id="sym-1047053"></a>

## SKismetDebugTreeView::IsScrolling

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 232 · prototype

```
UE_API bool SKismetDebugTreeView::IsScrolling() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044038)

<a id="sym-1047054"></a>

## SKismetDebugTreeView::SetItemExpansion

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 233 · prototype

```
UE_API void SKismetDebugTreeView::SetItemExpansion(FDebugTreeItemPtr InItem,bool bInShouldExpandItem)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044039)

<a id="sym-1047055"></a>

## SKismetDebugTreeView::UpdateFilteredItems

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 236 · prototype

```
UE_API void SKismetDebugTreeView::UpdateFilteredItems()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044040)

Комментарий исходника

```
Updates the Filtered Items based on current Root Tree Items
```

<a id="sym-1047056"></a>

## SKismetDebugTreeView::OnGenerateRow

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 238 · prototype

```
UE_API TSharedRef<ITableRow> SKismetDebugTreeView::OnGenerateRow(FDebugTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044041)

<a id="sym-1047057"></a>

## SKismetDebugTreeView::OnGetChildren

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 239 · prototype

```
UE_API void SKismetDebugTreeView::OnGetChildren(FDebugTreeItemPtr InParent,TArray<FDebugTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044042)

<a id="sym-1047058"></a>

## SKismetDebugTreeView::OnMakeContextMenu

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 240 · prototype

```
UE_API TSharedPtr<SWidget> SKismetDebugTreeView::OnMakeContextMenu() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044043)

<a id="sym-1047059"></a>

## SKismetDebugTreeView::MakeTraceStackParentItem

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 257 · prototype

```
UE_API FDebugTreeItemPtr SKismetDebugTreeView::MakeTraceStackParentItem()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044044)

Комментарий исходника

```
Accessible functions for creating tree items
```

<a id="sym-1047060"></a>

## SKismetDebugTreeView::MakeBreakpointParentItem

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 258 · prototype

```
UE_API FDebugTreeItemPtr SKismetDebugTreeView::MakeBreakpointParentItem(TWeakObjectPtr<UBlueprint> InBlueprint)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044045)

<a id="sym-1047061"></a>

## SKismetDebugTreeView::MakeMessageItem

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 259 · prototype

```
UE_API FDebugTreeItemPtr SKismetDebugTreeView::MakeMessageItem(const FString & InMessage)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044046)

<a id="sym-1047062"></a>

## SKismetDebugTreeView::MakeParentItem

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 260 · prototype

```
UE_API FDebugTreeItemPtr SKismetDebugTreeView::MakeParentItem(UObject * InObject)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044047)

<a id="sym-1047063"></a>

## SKismetDebugTreeView::MakeWatchLineItem

Source/Editor/Kismet/Public/Debugging/SKismetDebugTreeView.h, строка 261 · prototype

```
UE_API FDebugTreeItemPtr SKismetDebugTreeView::MakeWatchLineItem(const UEdGraphPin * InPinRef,UObject * InDebugObject)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044048)

<a id="sym-1047064"></a>

## FDetailsDiff::FDetailsDiff

Source/Editor/Kismet/Public/DetailsDiff.h, строка 23 · prototype

```
UE_API FDetailsDiff::FDetailsDiff(const UObject * InObject,bool bScrollbarOnLeft=false)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044088)

<a id="sym-1047065"></a>

## FDetailsDiff::DECLARE_DELEGATE

Source/Editor/Kismet/Public/DetailsDiff.h, строка 26 · prototype

```
FDetailsDiff::DECLARE_DELEGATE(FOnDisplayedPropertiesChanged)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDisplayedPropertiesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1047066"></a>

## FDetailsDiff::FDetailsDiff

Source/Editor/Kismet/Public/DetailsDiff.h, строка 30 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FDetailsDiff::FDetailsDiff(const UObject * InObject,FOnDisplayedPropertiesChanged InOnDisplayedPropertiesChanged,bool bScrollbarOnLeft=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1047067"></a>

## FDetailsDiff::HighlightProperty

Source/Editor/Kismet/Public/DetailsDiff.h, строка 34 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDetailsDiff::HighlightProperty(const FPropertySoftPath & PropertyName)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044099)

Комментарий исходника

```
Attempt to highlight the property with the given path, may not always succeed
```

<a id="sym-1047068"></a>

## FDetailsDiff::DetailsWidget

Source/Editor/Kismet/Public/DetailsDiff.h, строка 37 · prototype

```
UE_API TSharedRef<IDetailsView> FDetailsDiff::DetailsWidget() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044100)

Комментарий исходника

```
Returns actual widget that is used to display details
```

<a id="sym-1047069"></a>

## FDetailsDiff::GetDisplayedObject

Source/Editor/Kismet/Public/DetailsDiff.h, строка 40 · function

```
const UObject * FDetailsDiff::GetDisplayedObject() const
```

AST · строки 40–40

```
40 Возвращает DisplayedObject
```

<a id="sym-1047070"></a>

## FDetailsDiff::GetDisplayedProperties

Source/Editor/Kismet/Public/DetailsDiff.h, строка 43 · prototype

```
UE_API TArray<FPropertySoftPath> FDetailsDiff::GetDisplayedProperties() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044101)

Комментарий исходника

```
Returns a list of all properties that would be diffed
```

<a id="sym-1047071"></a>

## FDetailsDiff::DiffAgainst

Source/Editor/Kismet/Public/DetailsDiff.h, строка 46 · prototype

```
UE_API void FDetailsDiff::DiffAgainst(const FDetailsDiff & Newer,TArray<FSingleObjectDiffEntry> & OutDifferences,bool bSortByDisplayOrder=false) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044102)

Комментарий исходника

```
Perform a diff against another view, ordering either by display order or by remove/add/change
```

<a id="sym-1047072"></a>

## FDetailsDiff::LinkScrolling

Source/Editor/Kismet/Public/DetailsDiff.h, строка 49 · prototype

```
UE_API void FDetailsDiff::LinkScrolling(FDetailsDiff & LeftPanel,FDetailsDiff & RightPanel,const TAttribute<TArray<FVector2f>> & ScrollRate)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044106)

Комментарий исходника

```
Link the two details panels so they scroll in sync with one another
```

<a id="sym-1047073"></a>

## FDetailsDiff::CreateDetailsView

Source/Editor/Kismet/Public/DetailsDiff.h, строка 51 · prototype

```
UE_API TSharedRef<IDetailsView> FDetailsDiff::CreateDetailsView(const UObject * InObject,TSharedPtr<SScrollBar> ExternalScrollbar=nullptr,bool bScrollbarOnLeft=false)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044097)

<a id="sym-1047074"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 52 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFindInBlueprint,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1047075"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 55 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(FindInBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-198)

Комментарий исходника

```
CSV stats profiling category
```

<a id="sym-1047076"></a>

## FSearchDataVersionInfo::Current

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 179 · prototype

```
FSearchDataVersionInfo FSearchDataVersionInfo::Current()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044320)

Комментарий исходника

```
Current version info
```

<a id="sym-1047077"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 192 · prototype

```
ENUM_CLASS_FLAGS(ESearchDataStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1047078"></a>

## FSearchData::FSearchData

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 224 · function

```
FSearchData::FSearchData()
```

AST · строки 224–228

```
225 Инициализирует — : Blueprint(nullptr) , StateFlags(ESearchDataStateFlags::None)
227 Пустое тело функции.
```

<a id="sym-1047079"></a>

## FSearchData::IsValid

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 231 · function

```
bool FSearchData::IsValid() const
```

AST · строки 231–234

```
233 Возвращает !AssetPath.IsNull()
```

<a id="sym-1047080"></a>

## FSearchData::HasEncodedValue

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 237 · function

```
bool FSearchData::HasEncodedValue() const
```

AST · строки 237–240

```
239 Возвращает !Value.IsEmpty() || !AssetKeyForValue.IsNone()
```

<a id="sym-1047081"></a>

## FSearchData::ClearEncodedValue

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 243 · function

```
void FSearchData::ClearEncodedValue()
```

AST · строки 243–247

```
245 Вызывает Value.Reset()
246 Записывает в AssetKeyForValue значение NAME_None
```

<a id="sym-1047082"></a>

## FSearchData::IsIndexingCompleted

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 249 · function

```
bool FSearchData::IsIndexingCompleted() const
```

Возвращает результат EnumHasAllFlags с аргументами StateFlags, ESearchDataStateFlags::IsIndexed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает EnumHasAllFlags(StateFlags, ESearchDataStateFlags::IsIndexed)
```

<a id="sym-1047083"></a>

## FSearchData::IsMarkedForDeletion

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 254 · function

```
bool FSearchData::IsMarkedForDeletion() const
```

Возвращает результат EnumHasAllFlags с аргументами StateFlags, ESearchDataStateFlags::WasRemoved. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает EnumHasAllFlags(StateFlags, ESearchDataStateFlags::WasRemoved)
```

<a id="sym-1047084"></a>

## FSearchTagDataPair::FSearchTagDataPair

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 279 · function

```
FSearchTagDataPair::FSearchTagDataPair(FText InKey,FText InValue)
```

AST · строки 279–282

```
280 Инициализирует — : Key(InKey) , Value(InValue)
282 Пустое тело функции.
```

<a id="sym-1047085"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 332 · prototype

```
ENUM_CLASS_FLAGS(EFiBCacheOpFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1047086"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 360 · prototype

```
ENUM_CLASS_FLAGS(EAddOrUpdateBlueprintSearchMetadataFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1047087"></a>

## FFindInBlueprintsResult::FFindInBlueprintsResult

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 369 · prototype

```
FFindInBlueprintsResult::FFindInBlueprintsResult()
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1047088"></a>

## FFindInBlueprintsResult::~FFindInBlueprintsResult

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 370 · prototype

```
FFindInBlueprintsResult::~FFindInBlueprintsResult()
```

Явное объявление · строки 370–370

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1047089"></a>

## FFindInBlueprintsResult::FFindInBlueprintsResult

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 373 · prototype

```
UE_API FFindInBlueprintsResult::FFindInBlueprintsResult(const FText & InDisplayText)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044481)

Комментарий исходника

```
Create a root
```

<a id="sym-1047090"></a>

## FFindInBlueprintsResult::OnClick

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 376 · prototype

```
UE_API FReply FFindInBlueprintsResult::OnClick()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044482)

Комментарий исходника

```
Called when user clicks on the search item
```

<a id="sym-1047091"></a>

## FFindInBlueprintsResult::GetCategory

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 379 · prototype

```
UE_API FText FFindInBlueprintsResult::GetCategory() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044484)

Комментарий исходника

```
Get Category for this search result
```

<a id="sym-1047092"></a>

## FFindInBlueprintsResult::CreateIcon

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 382 · prototype

```
UE_API TSharedRef<SWidget> FFindInBlueprintsResult::CreateIcon() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044485)

Комментарий исходника

```
Create an icon to represent the result
```

<a id="sym-1047093"></a>

## FFindInBlueprintsResult::FinalizeSearchData

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 385 · function

```
void FFindInBlueprintsResult::FinalizeSearchData()
```

Границы Ctags · строки 385–385

```
385 Пустое тело функции.
```

<a id="sym-1047094"></a>

## FFindInBlueprintsResult::GetCommentText

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 388 · prototype

```
UE_API FString FFindInBlueprintsResult::GetCommentText() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044486)

Комментарий исходника

```
Gets the comment on this node if any
```

<a id="sym-1047095"></a>

## FFindInBlueprintsResult::GetParentBlueprint

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 391 · prototype

```
UE_API UBlueprint * FFindInBlueprintsResult::GetParentBlueprint() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044487)

Комментарий исходника

```
gets the blueprint housing all these search results
```

<a id="sym-1047096"></a>

## FFindInBlueprintsResult::ParseSearchInfo

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 401 · function

```
void FFindInBlueprintsResult::ParseSearchInfo(FText InKey,FText InValue)
```

Границы Ctags · строки 401–401

```
401 Пустое тело функции.
```

<a id="sym-1047097"></a>

## FFindInBlueprintsResult::GetObject

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 404 · prototype

```
UE_API UObject * FFindInBlueprintsResult::GetObject(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044483)

Комментарий исходника

```
Returns the Object represented by this search information give the Blueprint it can be found in
```

<a id="sym-1047098"></a>

## FFindInBlueprintsResult::GetDisplayString

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 407 · prototype

```
UE_API FText FFindInBlueprintsResult::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044488)

Комментарий исходника

```
Returns the display string for the row
```

<a id="sym-1047099"></a>

## FStreamSearchOptions::FStreamSearchOptions

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 437 · function

```
FStreamSearchOptions::FStreamSearchOptions()
```

AST · строки 437–441

```
438 Инициализирует — :ImaginaryDataFilter(ESearchQueryFilter::AllFilter) ,MinimiumVersionRequirement(EFiBVersion::FIB_VER_LATEST)
440 Пустое тело функции.
```

<a id="sym-1047100"></a>

## FStreamSearch::FStreamSearch

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 451 · prototype

```
UE_API FStreamSearch::FStreamSearch(const FString & InSearchValue,const FStreamSearchOptions & InSearchOptions=FStreamSearchOptions ())
```

[Разбор связанной реализации](symbols-1045.md#sym-1044321)

Комментарий исходника

```
Constructor
```

<a id="sym-1047101"></a>

## FStreamSearch::Init

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 454 · prototype

```
UE_API bool FStreamSearch::Init()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044322)

Комментарий исходника

```
Begin FRunnable Interface
```

<a id="sym-1047102"></a>

## FStreamSearch::Run

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 456 · prototype

```
UE_API uint32 FStreamSearch::Run()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044323)

<a id="sym-1047103"></a>

## FStreamSearch::Stop

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 458 · prototype

```
UE_API void FStreamSearch::Stop()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044325)

<a id="sym-1047104"></a>

## FStreamSearch::Exit

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 460 · prototype

```
UE_API void FStreamSearch::Exit()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044326)

<a id="sym-1047105"></a>

## FStreamSearch::EnsureCompletion

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 464 · prototype

```
UE_API void FStreamSearch::EnsureCompletion()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044327)

Комментарий исходника

```
Brings the thread to a safe stop before continuing.
```

<a id="sym-1047106"></a>

## FStreamSearch::IsComplete

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 467 · prototype

```
UE_API bool FStreamSearch::IsComplete() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044328)

Комментарий исходника

```
Returns TRUE if the thread is done with it's work.
```

<a id="sym-1047107"></a>

## FStreamSearch::WasStopped

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 470 · prototype

```
UE_API bool FStreamSearch::WasStopped() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044329)

Комментарий исходника

```
Returns TRUE if Stop() was called while work is still pending.
```

<a id="sym-1047108"></a>

## FStreamSearch::GetFilteredItems

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 477 · prototype

```
UE_API void FStreamSearch::GetFilteredItems(TArray<TSharedPtr<class FFindInBlueprintsResult>> & OutItemsFound)
```

Комментарий исходника

```
Appends the items filtered through the search filter to the passed array

@param OutItemsFound		All the items found since last queried
```

<a id="sym-1047109"></a>

## FStreamSearch::GetPercentComplete

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 480 · prototype

```
UE_API float FStreamSearch::GetPercentComplete() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044331)

Комментарий исходника

```
Helper function to query the percent complete this search is
```

<a id="sym-1047110"></a>

## FStreamSearch::GetOutOfDateCount

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 483 · function

```
int32 FStreamSearch::GetOutOfDateCount() const
```

AST · строки 483–486

```
485 Возвращает BlueprintCountBelowVersion
```

<a id="sym-1047111"></a>

## FStreamSearch::GetFilteredImaginaryResults

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 489 · prototype

```
UE_API void FStreamSearch::GetFilteredImaginaryResults(TArray<FImaginaryFiBDataSharedPtr> & OutFilteredImaginaryResults)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044332)

Комментарий исходника

```
Returns the FilteredImaginaryResults from the search query, these results have been filtered by the ImaginaryDataFilter.
```

<a id="sym-1047112"></a>

## FFindInBlueprintSearchManager::Get

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 532 · prototype

```
UE_API FFindInBlueprintSearchManager & FFindInBlueprintSearchManager::Get()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044409)

<a id="sym-1047113"></a>

## FFindInBlueprintSearchManager::FFindInBlueprintSearchManager

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 534 · prototype

```
UE_API FFindInBlueprintSearchManager::FFindInBlueprintSearchManager()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044410)

<a id="sym-1047114"></a>

## FFindInBlueprintSearchManager::~FFindInBlueprintSearchManager

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 535 · prototype

```
UE_API FFindInBlueprintSearchManager::~FFindInBlueprintSearchManager()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044411)

<a id="sym-1047115"></a>

## FFindInBlueprintSearchManager::Tick

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 538 · prototype

```
UE_API void FFindInBlueprintSearchManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044469)

Комментарий исходника

```
~ Begin FTickableObject Interface
```

<a id="sym-1047116"></a>

## FFindInBlueprintSearchManager::IsTickable

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 539 · prototype

```
UE_API bool FFindInBlueprintSearchManager::IsTickable() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044470)

<a id="sym-1047117"></a>

## FFindInBlueprintSearchManager::GetStatId

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 540 · prototype

```
UE_API TStatId FFindInBlueprintSearchManager::GetStatId() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044471)

<a id="sym-1047118"></a>

## FFindInBlueprintSearchManager::ApplySearchDataToDatabase

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 549 · prototype

```
UE_API void FFindInBlueprintSearchManager::ApplySearchDataToDatabase(FSearchData InSearchData,bool bAllowNewEntry=false)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044420)

Комментарий исходника

```
Applies the given search data to a matching entry in the database. Optionally adds a new entry if a match is not found.

@param InSearchData		Search data to be applied
@param bAllowNewEntry	Whether to allow a new entry to be added if a match is not found
```

<a id="sym-1047119"></a>

## FFindInBlueprintSearchManager::GetSearchDataForAssetPath

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 557 · prototype

```
UE_API FSearchData FFindInBlueprintSearchManager::GetSearchDataForAssetPath(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044419)

Комментарий исходника

```
Given an asset path, locate and return a copy of its matching search data in the index cache.

@param InAssetPath				Asset path (search index key).
@return							Matching search data from the index cache. Will return invalid (empty) search data if a matching entry was not found.
```

<a id="sym-1047120"></a>

## FFindInBlueprintSearchManager::AddOrUpdateBlueprintSearchMetadata

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 566 · prototype

```
UE_API void FFindInBlueprintSearchManager::AddOrUpdateBlueprintSearchMetadata(UBlueprint * InBlueprint,EAddOrUpdateBlueprintSearchMetadataFlags InFlags=EAddOrUpdateBlueprintSearchMetadataFlags::None,EFiBVersion InVersion=EFiBVersion::FIB_VER_NONE)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044428)

Комментарий исходника

```
Gathers the Blueprint's search metadata and adds or updates it in the cache

@param InBlueprint		Blueprint to cache the searchable data for
@param InFlags			Flags to assist with controlling this function's behavior
@param InVersion			Allows the caller to override the format version to use for caching
```

<a id="sym-1047121"></a>

## FFindInBlueprintSearchManager::BeginSearchQuery

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 573 · prototype

```
UE_API void FFindInBlueprintSearchManager::BeginSearchQuery(const class FStreamSearch * InSearchOriginator)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044432)

Комментарий исходника

```
Starts a search query, the FiB manager handles where the thread is at in the search query at all times so that post-save of the cache to disk it can correct the index

@param InSearchOriginator		Pointer to the thread object that the query originates from
```

<a id="sym-1047122"></a>

## FFindInBlueprintSearchManager::ContinueSearchQuery

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 582 · prototype

```
UE_API bool FFindInBlueprintSearchManager::ContinueSearchQuery(const class FStreamSearch * InSearchOriginator,FSearchData & OutSearchData)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044433)

Комментарий исходника

```
Continues a search query, returning a single piece of search data

@param InSearchOriginator		Pointer to the thread object that the query originates from
@param OutSearchData				Result of the search, if there is any Blueprint search data still available to query
@return							TRUE if the search was successful, FALSE if the search is complete
```

<a id="sym-1047123"></a>

## FFindInBlueprintSearchManager::EnsureSearchQueryEnds

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 590 · prototype

```
UE_API void FFindInBlueprintSearchManager::EnsureSearchQueryEnds(const class FStreamSearch * InSearchOriginator)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044434)

Комментарий исходника

```
This function ensures that the passed in search query ends in a safe manner. The search will no longer be valid to this manager, though it does not destroy any objects.
Use this whenever the search is finished or canceled.

@param InSearchOriginator	Identifying search stream to be stopped
```

<a id="sym-1047124"></a>

## FFindInBlueprintSearchManager::GetPercentComplete

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 598 · prototype

```
UE_API float FFindInBlueprintSearchManager::GetPercentComplete(const class FStreamSearch * InSearchOriginator) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044435)

Комментарий исходника

```
Query how far along a search thread is

@param OutSearchData				Result of the search, if there is any Blueprint search data still available to query
@return							Percent along the search thread is
```

<a id="sym-1047125"></a>

## FFindInBlueprintSearchManager::QuerySingleBlueprint

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 607 · prototype

```
UE_API FSearchData FFindInBlueprintSearchManager::QuerySingleBlueprint(UBlueprint * InBlueprint,bool bInRebuildSearchData)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044436)

Комментарий исходника

```
Query for a single, specific Blueprint's search data.

@param InBlueprint				The Blueprint to search for
@param bInRebuildSearchData		When TRUE the search data will be freshly collected
@return							The search data, or invalid (empty) search data if not found
```

<a id="sym-1047126"></a>

## FFindInBlueprintSearchManager::ProcessEncodedValueForUnloadedBlueprint

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 610 · prototype

```
UE_API bool FFindInBlueprintSearchManager::ProcessEncodedValueForUnloadedBlueprint(FSearchData & SearchData)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044415)

Комментарий исходника

```
Processes the encoded string value in the SearchData into the intermediate format, return true if string and version were valid
```

<a id="sym-1047127"></a>

## FFindInBlueprintSearchManager::GetNumberUnindexedAssets

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 613 · prototype

```
UE_API int32 FFindInBlueprintSearchManager::GetNumberUnindexedAssets() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044453)

Комментарий исходника

```
Returns the number of unindexed Blueprints, either due to not having been indexed before, or AR data being out-of-date
```

<a id="sym-1047128"></a>

## FFindInBlueprintSearchManager::GetNumberUncachedAssets

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 616 · prototype

```
UE_API int32 FFindInBlueprintSearchManager::GetNumberUncachedAssets() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044454)

Комментарий исходника

```
Returns the number of uncached assets during an active indexing operation
```

<a id="sym-1047129"></a>

## FFindInBlueprintSearchManager::CacheAllAssets

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 624 · prototype

```
UE_API void FFindInBlueprintSearchManager::CacheAllAssets(TWeakPtr<class SFindInBlueprints> InSourceWidget,const FFindInBlueprintCachingOptions & InCachingOptions)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044447)

Комментарий исходника

```
Starts a task to cache Blueprints at a rate of 1 per tick

@param InSourceWidget				The source FindInBlueprints widget, this widget will be informed when caching is complete
@param InCachingOptions				Options to configure the caching task
```

<a id="sym-1047130"></a>

## FFindInBlueprintSearchManager::ExportOutdatedAssetList

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 629 · prototype

```
UE_API void FFindInBlueprintSearchManager::ExportOutdatedAssetList()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044448)

Комментарий исходника

```
Exports a list of all unindexed assets to Saved/FindInBlueprints_OutdatedAssetList.txt
```

<a id="sym-1047131"></a>

## FFindInBlueprintSearchManager::OnCacheAllUnindexedAssets

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 637 · prototype

```
UE_API void FFindInBlueprintSearchManager::OnCacheAllUnindexedAssets(bool bInSourceControlActive,bool bInCheckoutAndSave)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044446)

Комментарий исходника

```
Starts the actual caching process

@param bInSourceControlActive		TRUE if source control is active
@param bInCheckoutAndSave			TRUE if the system should checkout and save all assets that need to be reindexed
```

<a id="sym-1047132"></a>

## FFindInBlueprintSearchManager::CancelCacheAll

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 640 · prototype

```
UE_API void FFindInBlueprintSearchManager::CancelCacheAll(SFindInBlueprints * InFindInBlueprintWidget)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044449)

Комментарий исходника

```
Stops the caching process where it currently is at, the rest can be continued later
```

<a id="sym-1047133"></a>

## FFindInBlueprintSearchManager::GetCurrentCacheIndex

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 643 · prototype

```
UE_API int32 FFindInBlueprintSearchManager::GetCurrentCacheIndex() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044450)

Комментарий исходника

```
Returns the current index in the caching
```

<a id="sym-1047134"></a>

## FFindInBlueprintSearchManager::GetCurrentCacheBlueprintPath

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 646 · prototype

```
UE_API FSoftObjectPath FFindInBlueprintSearchManager::GetCurrentCacheBlueprintPath() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044451)

Комментарий исходника

```
Returns the path of the current Blueprint being cached
```

<a id="sym-1047135"></a>

## FFindInBlueprintSearchManager::GetCacheProgress

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 649 · prototype

```
UE_API float FFindInBlueprintSearchManager::GetCacheProgress() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044452)

Комментарий исходника

```
Returns the progress complete on the caching
```

<a id="sym-1047136"></a>

## FFindInBlueprintSearchManager::GetFailedToCachePathList

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 652 · function

```
TSet<FSoftObjectPath> FFindInBlueprintSearchManager::GetFailedToCachePathList() const
```

AST · строки 652–652

```
652 Возвращает FailedToCachePaths
```

<a id="sym-1047137"></a>

## FFindInBlueprintSearchManager::GetFailedToCacheCount

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 655 · function

```
int32 FFindInBlueprintSearchManager::GetFailedToCacheCount() const
```

Возвращает результат FailedToCachePaths.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–655

```
655 Возвращает FailedToCachePaths.Num()
```

<a id="sym-1047138"></a>

## FFindInBlueprintSearchManager::HasCachingFailed

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 658 · function

```
bool FFindInBlueprintSearchManager::HasCachingFailed() const
```

AST · строки 658–658

```
658 Возвращает FailedToCachePaths.Num() > 0
```

<a id="sym-1047139"></a>

## FFindInBlueprintSearchManager::StartedCachingBlueprints

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 661 · prototype

```
UE_API void FFindInBlueprintSearchManager::StartedCachingBlueprints(EFiBCacheOpType InCacheOpType,EFiBCacheOpFlags InCacheOpFlags)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044455)

Комментарий исходника

```
Callback to note that Blueprint caching is started
```

<a id="sym-1047140"></a>

## FFindInBlueprintSearchManager::FinishedCachingBlueprints

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 668 · prototype

```
UE_API void FFindInBlueprintSearchManager::FinishedCachingBlueprints(EFiBCacheOpType InCacheOpType,EFiBCacheOpFlags InCacheOpFlags,int32 InNumberCached,TSet<FSoftObjectPath> & InFailedToCacheList)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044456)

Комментарий исходника

```
Callback to note that Blueprint caching is complete

@param InNumberCached		The number of Blueprints cached, to be chopped off the existing array so the rest (if any) can be finished later
```

<a id="sym-1047141"></a>

## FFindInBlueprintSearchManager::IsCacheInProgress

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 671 · prototype

```
UE_API bool FFindInBlueprintSearchManager::IsCacheInProgress() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044457)

Комментарий исходника

```
Returns TRUE if Blueprints are being cached.
```

<a id="sym-1047142"></a>

## FFindInBlueprintSearchManager::IsUnindexedCacheInProgress

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 674 · prototype

```
UE_API bool FFindInBlueprintSearchManager::IsUnindexedCacheInProgress() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044458)

Комментарий исходника

```
Returns TRUE if unindexed Blueprints are being cached (since this can block the UI)
```

<a id="sym-1047143"></a>

## FFindInBlueprintSearchManager::IsAssetDiscoveryInProgress

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 677 · prototype

```
UE_API bool FFindInBlueprintSearchManager::IsAssetDiscoveryInProgress() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044459)

Комментарий исходника

```
Returns TRUE if we're still inside the initial asset discovery and registration stage
```

<a id="sym-1047144"></a>

## FFindInBlueprintSearchManager::IsAsyncSearchQueryInProgress

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 680 · prototype

```
UE_API bool FFindInBlueprintSearchManager::IsAsyncSearchQueryInProgress() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044460)

Комментарий исходника

```
Returns TRUE if there are one or more active asynchronous search queries
```

<a id="sym-1047145"></a>

## FFindInBlueprintSearchManager::GetSourceCachingWidget

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 683 · function

```
TWeakPtr<SFindInBlueprints> FFindInBlueprintSearchManager::GetSourceCachingWidget() const
```

AST · строки 683–683

```
683 Возвращает SourceCachingWidget
```

<a id="sym-1047146"></a>

## FFindInBlueprintSearchManager::EnableGatheringData

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 685 · function

```
void FFindInBlueprintSearchManager::EnableGatheringData(bool bInEnableGatheringData)
```

Выполняет присваивание bEnableGatheringData из bInEnableGatheringData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 685–685

```
685 Записывает в bEnableGatheringData значение bInEnableGatheringData
```

<a id="sym-1047147"></a>

## FFindInBlueprintSearchManager::IsGatheringDataEnabled

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 687 · function

```
bool FFindInBlueprintSearchManager::IsGatheringDataEnabled() const
```

AST · строки 687–687

```
687 Возвращает bEnableGatheringData
```

<a id="sym-1047148"></a>

## FFindInBlueprintSearchManager::ShouldEnableDeveloperMenuTools

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 690 · function

```
bool FFindInBlueprintSearchManager::ShouldEnableDeveloperMenuTools() const
```

AST · строки 690–690

```
690 Возвращает bEnableDeveloperMenuTools
```

<a id="sym-1047149"></a>

## FFindInBlueprintSearchManager::ShouldEnableSearchResultTemplates

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 693 · function

```
bool FFindInBlueprintSearchManager::ShouldEnableSearchResultTemplates() const
```

Возвращает результат применения оператора ! к bDisableSearchResultTemplates.

AST · строки 693–693

```
693 Возвращает !bDisableSearchResultTemplates
```

<a id="sym-1047150"></a>

## FFindInBlueprintSearchManager::GetGlobalFindResults

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 696 · prototype

```
UE_API TSharedPtr<SFindInBlueprints> FFindInBlueprintSearchManager::GetGlobalFindResults()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044466)

Комментарий исходника

```
Find or create the global find results widget
```

<a id="sym-1047151"></a>

## FFindInBlueprintSearchManager::EnableGlobalFindResults

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 699 · prototype

```
UE_API void FFindInBlueprintSearchManager::EnableGlobalFindResults(bool bEnable)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044467)

Комментарий исходника

```
Enable or disable the global find results tab feature
```

<a id="sym-1047152"></a>

## FFindInBlueprintSearchManager::CloseOrphanedGlobalFindResultsTabs

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 702 · prototype

```
UE_API void FFindInBlueprintSearchManager::CloseOrphanedGlobalFindResultsTabs(TSharedPtr<class FTabManager> TabManager)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044468)

Комментарий исходника

```
Close any orphaned global find results tabs for a particular tab manager
```

<a id="sym-1047153"></a>

## FFindInBlueprintSearchManager::IsGlobalFindResultsOpen

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 705 · function

```
bool FFindInBlueprintSearchManager::IsGlobalFindResultsOpen() const
```

AST · строки 705–705

```
705 Возвращает GlobalFindResults.Num() > 0
```

<a id="sym-1047154"></a>

## FFindInBlueprintSearchManager::GlobalFindResultsClosed

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 707 · prototype

```
UE_API void FFindInBlueprintSearchManager::GlobalFindResultsClosed(const TSharedRef<SFindInBlueprints> & FindResults)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044462)

<a id="sym-1047155"></a>

## FFindInBlueprintSearchManager::DumpCache

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 710 · prototype

```
UE_API void FFindInBlueprintSearchManager::DumpCache(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044441)

Комментарий исходника

```
Dumps the full index cache to the given stream (for debugging purposes)
```

<a id="sym-1047156"></a>

## FFindInBlueprintSearchManager::DoRandomIndexCacheRebuild

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 713 · prototype

```
UE_API void FFindInBlueprintSearchManager::DoRandomIndexCacheRebuild()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044442)

Комментарий исходника

```
Randomly initiates a partial rebuild of the index cache (for debugging purposes)
```

<a id="sym-1047157"></a>

## FFindInBlueprintSearchManager::ConvertHexStringToFText

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 717 · prototype

```
UE_API FText FFindInBlueprintSearchManager::ConvertHexStringToFText(FString InHexString)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044443)

Комментарий исходника

```
Converts a string of hex characters, previously converted by ConvertFTextToHexString, to an FText.
```

<a id="sym-1047158"></a>

## FFindInBlueprintSearchManager::ConvertFTextToHexString

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 720 · prototype

```
UE_API FString FFindInBlueprintSearchManager::ConvertFTextToHexString(FText InValue)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044444)

Комментарий исходника

```
Serializes an FText to memory and converts the memory into a string of hex characters
```

<a id="sym-1047159"></a>

## FFindInBlueprintSearchManager::ConvertJsonStringToObject

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 723 · prototype

```
UE_API TSharedPtr<class FJsonObject> FFindInBlueprintSearchManager::ConvertJsonStringToObject(FSearchDataVersionInfo InVersionInfo,const FString & InJsonString,TMap<int32,FText> & OutFTextLookupTable)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044461)

Комментарий исходника

```
Given a fully constructed Find-in-Blueprint FString of searchable data, will parse and construct a JsonObject
```

<a id="sym-1047160"></a>

## FFindInBlueprintSearchManager::GenerateSearchIndexForDebugging

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 726 · prototype

```
UE_API FString FFindInBlueprintSearchManager::GenerateSearchIndexForDebugging(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044445)

Комментарий исходника

```
Generates a human-readable search index for the given Blueprint (for debugging purposes)
```

<a id="sym-1047161"></a>

## FFindInBlueprintSearchManager::Initialize

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 730 · prototype

```
UE_API void FFindInBlueprintSearchManager::Initialize()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044412)

Комментарий исходника

```
Initializes the FiB manager
```

<a id="sym-1047162"></a>

## FFindInBlueprintSearchManager::PauseFindInBlueprintSearch

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 733 · prototype

```
UE_API void FFindInBlueprintSearchManager::PauseFindInBlueprintSearch()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044437)

Комментарий исходника

```
Callback hook during pre-garbage collection, pauses all processing searches so that the GC can do it's job
```

<a id="sym-1047163"></a>

## FFindInBlueprintSearchManager::UnpauseFindInBlueprintSearch

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 736 · prototype

```
UE_API void FFindInBlueprintSearchManager::UnpauseFindInBlueprintSearch()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044438)

Комментарий исходника

```
Callback hook during post-garbage collection, saves the cache to disk and unpauses all processing searches
```

<a id="sym-1047164"></a>

## FFindInBlueprintSearchManager::OnAssetAdded

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 739 · prototype

```
UE_API void FFindInBlueprintSearchManager::OnAssetAdded(const struct FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044413)

Комментарий исходника

```
Callback hook from the Asset Registry when an asset is added
```

<a id="sym-1047165"></a>

## FFindInBlueprintSearchManager::OnAssetRemoved

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 742 · prototype

```
UE_API void FFindInBlueprintSearchManager::OnAssetRemoved(const struct FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044422)

Комментарий исходника

```
Callback hook from the Asset Registry, marks the asset for deletion from the cache
```

<a id="sym-1047166"></a>

## FFindInBlueprintSearchManager::OnAssetRenamed

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 745 · prototype

```
UE_API void FFindInBlueprintSearchManager::OnAssetRenamed(const struct FAssetData & InAssetData,const FString & InOldName)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044423)

Комментарий исходника

```
Callback hook from the Asset Registry, marks the asset for deletion from the cache
```

<a id="sym-1047167"></a>

## FFindInBlueprintSearchManager::OnAssetRegistryFilesLoaded

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 748 · prototype

```
UE_API void FFindInBlueprintSearchManager::OnAssetRegistryFilesLoaded()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044424)

Комментарий исходника

```
Callback hook from the Asset Registry, signals that the initial asset discovery stage has been completed
```

<a id="sym-1047168"></a>

## FFindInBlueprintSearchManager::OnAssetLoaded

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 751 · prototype

```
UE_API void FFindInBlueprintSearchManager::OnAssetLoaded(class UObject * InAsset)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044425)

Комментарий исходника

```
Callback hook from the Asset Registry when an asset is loaded
```

<a id="sym-1047169"></a>

## FFindInBlueprintSearchManager::OnBlueprintUnloaded

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 754 · prototype

```
UE_API void FFindInBlueprintSearchManager::OnBlueprintUnloaded(class UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044426)

Комментарий исходника

```
Callback from Kismet when a Blueprint is unloaded
```

<a id="sym-1047170"></a>

## FFindInBlueprintSearchManager::OnReloadComplete

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 757 · prototype

```
UE_API void FFindInBlueprintSearchManager::OnReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044427)

Комментарий исходника

```
Callback hook from the Reload manager that indicates that a module has been reloaded
```

<a id="sym-1047171"></a>

## FFindInBlueprintSearchManager::GetSearchDataForIndex

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 760 · prototype

```
UE_API FSearchData FFindInBlueprintSearchManager::GetSearchDataForIndex(int32 CacheIndex)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044418)

Комментарий исходника

```
Returns a copy of the search data that's cached at the given index. Will return invalid (empty) search data if the index is out of range
```

<a id="sym-1047172"></a>

## FFindInBlueprintSearchManager::CleanCache

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 763 · prototype

```
UE_API void FFindInBlueprintSearchManager::CleanCache()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044439)

Комментарий исходника

```
Cleans the cache of any excess data from Blueprints that have been moved, renamed, or deleted. Occurs during post-garbage collection
```

<a id="sym-1047173"></a>

## FFindInBlueprintSearchManager::BuildCache

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 766 · prototype

```
UE_API void FFindInBlueprintSearchManager::BuildCache()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044440)

Комментарий исходника

```
Builds the cache from all available Blueprint assets that the asset registry has discovered at the time of this function. Occurs on startup
```

<a id="sym-1047174"></a>

## FFindInBlueprintSearchManager::AddSearchDataToDatabase

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 774 · prototype

```
UE_API int32 FFindInBlueprintSearchManager::AddSearchDataToDatabase(FSearchData InSearchData)
```

Комментарий исходника

```
Helper to properly add a Blueprint's SearchData to the database

@param InSearchData		Data to add to the database
@return					Index into the SearchArray for looking up the added item
```

<a id="sym-1047175"></a>

## FFindInBlueprintSearchManager::RemoveBlueprintByPath

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 777 · prototype

```
UE_API void FFindInBlueprintSearchManager::RemoveBlueprintByPath(const FSoftObjectPath & InPath)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044421)

Комментарий исходника

```
Removes a Blueprint from being managed by the FiB system by passing in the UBlueprint's path
```

<a id="sym-1047176"></a>

## FFindInBlueprintSearchManager::AddUnloadedBlueprintSearchMetadata

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 780 · prototype

```
UE_API void FFindInBlueprintSearchManager::AddUnloadedBlueprintSearchMetadata(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044414)

Комментарий исходника

```
Adds a new search database entry for unloaded asset data
```

<a id="sym-1047177"></a>

## FFindInBlueprintSearchManager::ExtractUnloadedFiBData

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 783 · prototype

```
UE_API void FFindInBlueprintSearchManager::ExtractUnloadedFiBData(const FAssetData & InAssetData,FString * InFiBData,FName InKeyForFiBData,EFiBVersion InFiBDataVersion)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044416)

Комментарий исходника

```
Begins the process of extracting FiB data from an unloaded asset
```

<a id="sym-1047178"></a>

## FFindInBlueprintSearchManager::GetGlobalFindResultsTabLabel

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 786 · prototype

```
UE_API FText FFindInBlueprintSearchManager::GetGlobalFindResultsTabLabel(int32 TabIdx)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044463)

Комментарий исходника

```
Determines the global find results tab label
```

<a id="sym-1047179"></a>

## FFindInBlueprintSearchManager::SpawnGlobalFindResultsTab

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 789 · prototype

```
UE_API TSharedRef<SDockTab> FFindInBlueprintSearchManager::SpawnGlobalFindResultsTab(const FSpawnTabArgs & SpawnTabArgs,int32 TabIdx)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044464)

Комментарий исходника

```
Handler for a request to spawn a new global find results tab
```

<a id="sym-1047180"></a>

## FFindInBlueprintSearchManager::OpenGlobalFindResultsTab

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 792 · prototype

```
UE_API TSharedPtr<SFindInBlueprints> FFindInBlueprintSearchManager::OpenGlobalFindResultsTab()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044465)

Комментарий исходника

```
Creates and opens a new global find results tab
```

<a id="sym-1047181"></a>

## FFindInBlueprintSearchManager::FActiveSearchQuery::FActiveSearchQuery

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 805 · function

```
FFindInBlueprintSearchManager::FActiveSearchQuery::FActiveSearchQuery()
```

AST · строки 805–809

```
806 Инициализирует — :NextIndex(0) ,SearchCount(0)
808 Пустое тело функции.
```

<a id="sym-1047182"></a>

## FFindInBlueprintSearchManager::FindSearchQuery

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 815 · prototype

```
UE_API FActiveSearchQueryPtr FFindInBlueprintSearchManager::FindSearchQuery(const class FStreamSearch * InSearchOriginator) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044429)

Комментарий исходника

```
Thread-safe access to the active search query that's mapped to the given stream search
```

<a id="sym-1047183"></a>

## FFindInBlueprintSearchManager::GetNextSearchDataForQuery

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 818 · prototype

```
UE_API FSearchData FFindInBlueprintSearchManager::GetNextSearchDataForQuery(const FStreamSearch * InSearchOriginator,FActiveSearchQueryPtr InSearchQueryPtr,bool bCheckDeferredList)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044430)

Комментарий исходника

```
Returns the next pending search data for the given query and advances the index to the next entry
```

<a id="sym-1047184"></a>

## FFindInBlueprintSearchManager::BlockSearchQueryIfPaused

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 821 · prototype

```
UE_API void FFindInBlueprintSearchManager::BlockSearchQueryIfPaused()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044431)

Комментарий исходника

```
If searches are paused, blocks the calling thread until searching is resumed
```

<a id="sym-1047185"></a>

## FDisableGatheringDataOnScope::FDisableGatheringDataOnScope

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 916 · function

```
FDisableGatheringDataOnScope::FDisableGatheringDataOnScope()
```

AST · строки 916–919

```
916 Инициализирует — : bOriginallyEnabled(FFindInBlueprintSearchManager::Get().IsGatheringDataEnabled())
918 Вызывает FFindInBlueprintSearchManager::Get().EnableGatheringData(false)
```

<a id="sym-1047186"></a>

## FDisableGatheringDataOnScope::~FDisableGatheringDataOnScope

Source/Editor/Kismet/Public/FindInBlueprintManager.h, строка 920 · function

```
FDisableGatheringDataOnScope::~FDisableGatheringDataOnScope()
```

AST · строки 920–923

```
922 Вызывает FFindInBlueprintSearchManager::Get().EnableGatheringData(bOriginallyEnabled)
```

<a id="sym-1047187"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 59 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSearchComplete,TArray<FImaginaryFiBDataSharedPtr> &)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSearchComplete,TArray<FImaginaryFiBDataSharedPtr> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1047188"></a>

## FindInBlueprintsHelpers::FSimpleFTextKeyStorage::FSimpleFTextKeyStorage

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 69 · function

```
FindInBlueprintsHelpers::FSimpleFTextKeyStorage::FSimpleFTextKeyStorage(FText InText)
```

AST · строки 69–73

```
70 Инициализирует — : Text(InText)
71 Пустое тело функции.
```

<a id="sym-1047189"></a>

## FindInBlueprintsHelpers::FSimpleFTextKeyStorage::operator ==

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 75 · function

```
bool FindInBlueprintsHelpers::FSimpleFTextKeyStorage::operator ==(const FSimpleFTextKeyStorage & InObject) const
```

AST · строки 75–78

```
77 Возвращает Text.ToString() == InObject.Text.ToString() || Text.BuildSourceString() == InObject.Text.BuildSourceString()
```

<a id="sym-1047190"></a>

## FindInBlueprintsHelpers::GetFunctionOriginClass

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 82 · prototype

```
UClass * FindInBlueprintsHelpers::GetFunctionOriginClass(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044473)

Комментарий исходника

```
Utility function to find the ancestor class or interface from which a function is inherited.
```

<a id="sym-1047191"></a>

## FindInBlueprintsHelpers::ConstructSearchTermFromFunction

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 85 · prototype

```
bool FindInBlueprintsHelpers::ConstructSearchTermFromFunction(const UFunction * Function,FString & SearchTerm)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044474)

Комментарий исходника

```
Constructs a search term for a function using Find-in-Blueprints search syntax
```

<a id="sym-1047192"></a>

## FindInBlueprintsHelpers::GetTypeHash

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 87 · function

```
uint32 FindInBlueprintsHelpers::GetTypeHash(const FindInBlueprintsHelpers::FSimpleFTextKeyStorage & InObject)
```

AST · строки 87–90

```
89 Возвращает GetTypeHash(InObject.Text.BuildSourceString())
```

<a id="sym-1047193"></a>

## FindInBlueprintsHelpers::AsFText

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 93 · prototype

```
FText FindInBlueprintsHelpers::AsFText(TSharedPtr<FJsonValue> InJsonValue,const TMap<int32,FText> & InLookupTable)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044475)

Комментарий исходника

```
Looks up a JsonValue's FText from the passed lookup table
```

<a id="sym-1047194"></a>

## FindInBlueprintsHelpers::AsFText

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 96 · prototype

```
FText FindInBlueprintsHelpers::AsFText(int32 InValue,const TMap<int32,FText> & InLookupTable)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044476)

Комментарий исходника

```
Looks up a JsonValue's FText from the passed lookup table
```

<a id="sym-1047195"></a>

## FindInBlueprintsHelpers::IsTextEqualToString

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 98 · prototype

```
bool FindInBlueprintsHelpers::IsTextEqualToString(const FText & InText,const FString & InString)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044477)

<a id="sym-1047196"></a>

## FindInBlueprintsHelpers::GetPinTypeAsString

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 107 · prototype

```
FString FindInBlueprintsHelpers::GetPinTypeAsString(const FEdGraphPinType & InPinType)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044478)

Комментарий исходника

```
Retrieves the pin type as a string value

@param InPinType		The pin type to look at

@return				The pin type as a string in format [category]'[sub-category object]'
```

<a id="sym-1047197"></a>

## FindInBlueprintsHelpers::ParsePinType

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 117 · prototype

```
bool FindInBlueprintsHelpers::ParsePinType(FText InKey,FText InValue,FEdGraphPinType & InOutPinType)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044479)

Комментарий исходника

```
Parses a pin type from passed in key names and values

@param InKey					The key name for what the data should be translated as
@param InValue				Value to be be translated
@param InOutPinType			Modifies the PinType based on the passed parameters, building it up over multiple calls
@return						TRUE when the parsing is successful
```

<a id="sym-1047198"></a>

## FindInBlueprintsHelpers::ExpandAllChildren

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 122 · prototype

```
void FindInBlueprintsHelpers::ExpandAllChildren(FSearchResult InTreeNode,TSharedPtr<STreeView<TSharedPtr<FFindInBlueprintsResult>>> InTreeView)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044480)

Комментарий исходника

```
Iterates through all the given tree node's children and tells the tree view to expand them
```

<a id="sym-1047199"></a>

## FFindInBlueprintsNoResult::FFindInBlueprintsNoResult

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 129 · function

```
FFindInBlueprintsNoResult::FFindInBlueprintsNoResult(const FText & InDisplayText)
```

AST · строки 129–132

```
130 Инициализирует — :FFindInBlueprintsResult(InDisplayText)
131 Пустое тело функции.
```

<a id="sym-1047200"></a>

## FFindInBlueprintsNoResult::OnClick

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 135 · function

```
FReply FFindInBlueprintsNoResult::OnClick()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–139

```
138 Возвращает FReply::Handled()
```

<a id="sym-1047201"></a>

## FFindInBlueprintsGraphNode::FFindInBlueprintsGraphNode

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 147 · prototype

```
FFindInBlueprintsGraphNode::FFindInBlueprintsGraphNode()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044489)

<a id="sym-1047202"></a>

## FFindInBlueprintsGraphNode::~FFindInBlueprintsGraphNode

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 148 · prototype

```
FFindInBlueprintsGraphNode::~FFindInBlueprintsGraphNode()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1047203"></a>

## FFindInBlueprintsGraphNode::OnClick

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 151 · prototype

```
FReply FFindInBlueprintsGraphNode::OnClick()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044490)

Комментарий исходника

```
FFindInBlueprintsResult Interface
```

<a id="sym-1047204"></a>

## FFindInBlueprintsGraphNode::CreateIcon

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 152 · prototype

```
TSharedRef<SWidget> FFindInBlueprintsGraphNode::CreateIcon() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044491)

<a id="sym-1047205"></a>

## FFindInBlueprintsGraphNode::ParseSearchInfo

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 153 · prototype

```
void FFindInBlueprintsGraphNode::ParseSearchInfo(FText InKey,FText InValue)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044492)

<a id="sym-1047206"></a>

## FFindInBlueprintsGraphNode::GetCategory

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 154 · prototype

```
FText FFindInBlueprintsGraphNode::GetCategory() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044493)

<a id="sym-1047207"></a>

## FFindInBlueprintsGraphNode::FinalizeSearchData

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 155 · prototype

```
void FFindInBlueprintsGraphNode::FinalizeSearchData()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044494)

<a id="sym-1047208"></a>

## FFindInBlueprintsGraphNode::GetObject

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 156 · prototype

```
UObject * FFindInBlueprintsGraphNode::GetObject(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044495)

<a id="sym-1047209"></a>

## FFindInBlueprintsPin::FFindInBlueprintsPin

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 180 · prototype

```
FFindInBlueprintsPin::FFindInBlueprintsPin(FString InSchemaName)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044496)

<a id="sym-1047210"></a>

## FFindInBlueprintsPin::~FFindInBlueprintsPin

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 181 · prototype

```
FFindInBlueprintsPin::~FFindInBlueprintsPin()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1047211"></a>

## FFindInBlueprintsPin::CreateIcon

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 184 · prototype

```
TSharedRef<SWidget> FFindInBlueprintsPin::CreateIcon() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044497)

Комментарий исходника

```
FFindInBlueprintsResult Interface
```

<a id="sym-1047212"></a>

## FFindInBlueprintsPin::ParseSearchInfo

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 185 · prototype

```
void FFindInBlueprintsPin::ParseSearchInfo(FText InKey,FText InValue)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044498)

<a id="sym-1047213"></a>

## FFindInBlueprintsPin::GetCategory

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 186 · prototype

```
FText FFindInBlueprintsPin::GetCategory() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044499)

<a id="sym-1047214"></a>

## FFindInBlueprintsPin::FinalizeSearchData

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 187 · prototype

```
void FFindInBlueprintsPin::FinalizeSearchData()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044500)

<a id="sym-1047215"></a>

## FFindInBlueprintsProperty::FFindInBlueprintsProperty

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 205 · prototype

```
FFindInBlueprintsProperty::FFindInBlueprintsProperty()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044501)

<a id="sym-1047216"></a>

## FFindInBlueprintsProperty::~FFindInBlueprintsProperty

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 206 · prototype

```
FFindInBlueprintsProperty::~FFindInBlueprintsProperty()
```

Явное объявление · строки 206–206

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1047217"></a>

## FFindInBlueprintsProperty::OnClick

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 209 · prototype

```
FReply FFindInBlueprintsProperty::OnClick()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044502)

Комментарий исходника

```
FFindInBlueprintsResult Interface
```

<a id="sym-1047218"></a>

## FFindInBlueprintsProperty::CreateIcon

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 210 · prototype

```
TSharedRef<SWidget> FFindInBlueprintsProperty::CreateIcon() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044503)

<a id="sym-1047219"></a>

## FFindInBlueprintsProperty::ParseSearchInfo

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 211 · prototype

```
void FFindInBlueprintsProperty::ParseSearchInfo(FText InKey,FText InValue)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044504)

<a id="sym-1047220"></a>

## FFindInBlueprintsProperty::GetCategory

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 212 · prototype

```
FText FFindInBlueprintsProperty::GetCategory() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044505)

<a id="sym-1047221"></a>

## FFindInBlueprintsProperty::FinalizeSearchData

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 213 · prototype

```
void FFindInBlueprintsProperty::FinalizeSearchData()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044506)

<a id="sym-1047222"></a>

## FFindInBlueprintsGraph::FFindInBlueprintsGraph

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 231 · prototype

```
FFindInBlueprintsGraph::FFindInBlueprintsGraph(EGraphType InGraphType)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044507)

<a id="sym-1047223"></a>

## FFindInBlueprintsGraph::~FFindInBlueprintsGraph

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 232 · prototype

```
FFindInBlueprintsGraph::~FFindInBlueprintsGraph()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1047224"></a>

## FFindInBlueprintsGraph::OnClick

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 235 · prototype

```
FReply FFindInBlueprintsGraph::OnClick()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044508)

Комментарий исходника

```
FFindInBlueprintsResult Interface
```

<a id="sym-1047225"></a>

## FFindInBlueprintsGraph::CreateIcon

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 236 · prototype

```
TSharedRef<SWidget> FFindInBlueprintsGraph::CreateIcon() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044509)

<a id="sym-1047226"></a>

## FFindInBlueprintsGraph::ParseSearchInfo

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 237 · prototype

```
void FFindInBlueprintsGraph::ParseSearchInfo(FText InKey,FText InValue)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044510)

<a id="sym-1047227"></a>

## FFindInBlueprintsGraph::GetCategory

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 238 · prototype

```
FText FFindInBlueprintsGraph::GetCategory() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044511)

<a id="sym-1047228"></a>

## SFindInBlueprints::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 283 · function

```
SFindInBlueprints::SLATE_BEGIN_ARGS(SFindInBlueprints)
```

AST · строки 283–288

```
284 Инициализирует — : _bIsSearchWindow(true) , _bHideSearchBar(false) , _bHideFindGlobalButton(false) , _ContainingTab()
288 Пустое тело функции.
```

<a id="sym-1047229"></a>

## SFindInBlueprints::SLATE_ARGUMENT

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 289 · prototype

```
SFindInBlueprints::SLATE_ARGUMENT(bool,bIsSearchWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1047230"></a>

## SFindInBlueprints::~SFindInBlueprints

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 296 · prototype

```
UE_API SFindInBlueprints::~SFindInBlueprints()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044516)

<a id="sym-1047231"></a>

## SFindInBlueprints::FocusForUse

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 299 · prototype

```
UE_API void SFindInBlueprints::FocusForUse(bool bSetFindWithinBlueprint,FString NewSearchTerms=FString (),bool bSelectFirstResult=false)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044519)

Комментарий исходника

```
Focuses this widget's search box, and changes the mode as well, and optionally the search terms
```

<a id="sym-1047232"></a>

## SFindInBlueprints::MakeSearchQuery

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 309 · prototype

```
UE_API void SFindInBlueprints::MakeSearchQuery(FString InSearchString,bool bInIsFindWithinBlueprint,const FStreamSearchOptions & InSearchOptions=FStreamSearchOptions (),FOnSearchComplete InOnSearchComplete=FOnSearchComplete ())
```

[Разбор связанной реализации](symbols-1045.md#sym-1044520)

Комментарий исходника

```
Submits a search query

@param InSearchString						String to search using
@param bInIsFindWithinBlueprint				TRUE if searching within the current Blueprint only
@param InSearchOptions						Optional search parameters.
@param InOnSearchComplete					Callback when the search is complete, passing the filtered imaginary data (if any).
```

<a id="sym-1047233"></a>

## SFindInBlueprints::OnCacheStarted

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 312 · prototype

```
UE_API void SFindInBlueprints::OnCacheStarted(EFiBCacheOpType InOpType,EFiBCacheOpFlags InOpFlags)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044543)

Комментарий исходника

```
Called when caching Blueprints is started
```

<a id="sym-1047234"></a>

## SFindInBlueprints::OnCacheComplete

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 315 · prototype

```
UE_API void SFindInBlueprints::OnCacheComplete(EFiBCacheOpType InOpType,EFiBCacheOpFlags InOpFlags)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044544)

Комментарий исходника

```
Called when caching Blueprints is complete
```

<a id="sym-1047235"></a>

## SFindInBlueprints::CacheAllBlueprints

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 322 · prototype

```
UE_API void SFindInBlueprints::CacheAllBlueprints(const FFindInBlueprintCachingOptions & InOptions)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044529)

Комментарий исходника

```
Asynchronously caches all Blueprints below a specified version.

@param InOptions								Options to configure the caching task
```

<a id="sym-1047236"></a>

## SFindInBlueprints::GetHostTabId

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 325 · prototype

```
UE_API FName SFindInBlueprints::GetHostTabId() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044553)

Комментарий исходника

```
If this is a global find results widget, returns the host tab's unique ID. Otherwise, returns NAME_None.
```

<a id="sym-1047237"></a>

## SFindInBlueprints::CloseHostTab

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 328 · prototype

```
UE_API void SFindInBlueprints::CloseHostTab()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044554)

Комментарий исходника

```
If this is a global find results widget, ask the host tab to close
```

<a id="sym-1047238"></a>

## SFindInBlueprints::IsLocked

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 331 · function

```
bool SFindInBlueprints::IsLocked() const
```

AST · строки 331–334

```
333 Возвращает bIsLocked
```

<a id="sym-1047239"></a>

## SFindInBlueprints::IsSearchInProgress

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 337 · prototype

```
UE_API bool SFindInBlueprints::IsSearchInProgress() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044555)

Комментарий исходника

```
Determines whether a search query is actively in progress
```

<a id="sym-1047240"></a>

## SFindInBlueprints::OnKeyDown

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 340 · prototype

```
UE_API FReply SFindInBlueprints::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044556)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-1047241"></a>

## SFindInBlueprints::ClearResults

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 343 · prototype

```
UE_API void SFindInBlueprints::ClearResults()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044557)

Комментарий исходника

```
Clears the currently visible results
```

<a id="sym-1047242"></a>

## SFindInBlueprints::UpdateSearchResults

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 347 · prototype

```
UE_API EActiveTimerReturnType SFindInBlueprints::UpdateSearchResults(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044517)

Комментарий исходника

```
Processes results of the ongoing async stream search
```

<a id="sym-1047243"></a>

## SFindInBlueprints::RegisterCommands

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 350 · prototype

```
UE_API void SFindInBlueprints::RegisterCommands()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044518)

Комментарий исходника

```
Register any Find-in-Blueprint commands
```

<a id="sym-1047244"></a>

## SFindInBlueprints::OnSearchTextChanged

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 353 · prototype

```
UE_API void SFindInBlueprints::OnSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044521)

Комментарий исходника

```
Called when user changes the text they are searching for
```

<a id="sym-1047245"></a>

## SFindInBlueprints::OnSearchTextCommitted

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 356 · prototype

```
UE_API void SFindInBlueprints::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044522)

Комментарий исходника

```
Called when user changes commits text to the search box
```

<a id="sym-1047246"></a>

## SFindInBlueprints::OnGetChildren

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 359 · prototype

```
UE_API void SFindInBlueprints::OnGetChildren(FSearchResult InItem,TArray<FSearchResult> & OutChildren)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044525)

Комментарий исходника

```
Get the children of a row
```

<a id="sym-1047247"></a>

## SFindInBlueprints::OnTreeSelectionDoubleClicked

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 362 · prototype

```
UE_API void SFindInBlueprints::OnTreeSelectionDoubleClicked(FSearchResult Item)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044526)

Комментарий исходника

```
Called when user double clicks on a new result
```

<a id="sym-1047248"></a>

## SFindInBlueprints::OnGenerateRow

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 365 · prototype

```
UE_API TSharedRef<ITableRow> SFindInBlueprints::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044524)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-1047249"></a>

## SFindInBlueprints::LaunchStreamThread

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 368 · prototype

```
UE_API void SFindInBlueprints::LaunchStreamThread(const FString & InSearchValue,const FStreamSearchOptions & InSearchOptions=FStreamSearchOptions (),FOnSearchComplete InOnSearchComplete=FOnSearchComplete ())
```

[Разбор связанной реализации](symbols-1045.md#sym-1044523)

Комментарий исходника

```
Launches a thread for streaming more content into the results widget
```

<a id="sym-1047250"></a>

## SFindInBlueprints::GetPercentCompleteSearch

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 371 · prototype

```
UE_API TOptional<float> SFindInBlueprints::GetPercentCompleteSearch() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044527)

Комментарий исходника

```
Returns the percent complete on the search for the progress bar
```

<a id="sym-1047251"></a>

## SFindInBlueprints::GetSearchBarWidgetVisiblity

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 374 · prototype

```
UE_API EVisibility SFindInBlueprints::GetSearchBarWidgetVisiblity(EFiBSearchBarWidget InSearchBarWidget) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044528)

Комментарий исходника

```
Returns the search bar visiblity for the given widget
```

<a id="sym-1047252"></a>

## SFindInBlueprints::ConditionallyAddCacheBar

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 377 · prototype

```
UE_API void SFindInBlueprints::ConditionallyAddCacheBar()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044513)

Комментарий исходника

```
Adds the "cache" bar at the bottom of the Find-in-Blueprints widget, to notify the user that the search is incomplete
```

<a id="sym-1047253"></a>

## SFindInBlueprints::OnRemoveCacheBar

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 380 · prototype

```
UE_API FReply SFindInBlueprints::OnRemoveCacheBar()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044515)

Комментарий исходника

```
Callback to remove the "cache" bar when a button is pressed
```

<a id="sym-1047254"></a>

## SFindInBlueprints::GetCacheBarStatusText

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 383 · prototype

```
UE_API FText SFindInBlueprints::GetCacheBarStatusText() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044540)

Комментарий исходника

```
Callback to return the cache bar's display text, informing the user of the situation
```

<a id="sym-1047255"></a>

## SFindInBlueprints::GetCacheBarCurrentAssetName

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 386 · prototype

```
UE_API FText SFindInBlueprints::GetCacheBarCurrentAssetName() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044541)

Комментарий исходника

```
Callback to return the current asset name during a cache operation
```

<a id="sym-1047256"></a>

## SFindInBlueprints::CanCacheAllUnindexedBlueprints

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 389 · prototype

```
UE_API bool SFindInBlueprints::CanCacheAllUnindexedBlueprints() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044542)

Комментарий исходника

```
Whether user is allowed to initiate loading and indexing all blueprints with out-of-date metadata
```

<a id="sym-1047257"></a>

## SFindInBlueprints::OnCacheAllUnindexedBlueprints

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 392 · prototype

```
UE_API FReply SFindInBlueprints::OnCacheAllUnindexedBlueprints()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044530)

Комментарий исходника

```
Callback to cache all unindexed Blueprints
```

<a id="sym-1047258"></a>

## SFindInBlueprints::OnExportUnindexedAssetList

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 395 · prototype

```
UE_API FReply SFindInBlueprints::OnExportUnindexedAssetList()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044531)

Комментарий исходника

```
Callback to export a list of all blueprints that need reindexing
```

<a id="sym-1047259"></a>

## SFindInBlueprints::OnCacheAllBlueprints

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 398 · prototype

```
UE_API FReply SFindInBlueprints::OnCacheAllBlueprints(const FFindInBlueprintCachingOptions & InOptions)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044532)

Комментарий исходника

```
Callback to cache all Blueprints according to the given options
```

<a id="sym-1047260"></a>

## SFindInBlueprints::OnCancelCacheAll

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 401 · prototype

```
UE_API FReply SFindInBlueprints::OnCancelCacheAll()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044533)

Комментарий исходника

```
Callback to cancel the caching process
```

<a id="sym-1047261"></a>

## SFindInBlueprints::GetCurrentCacheIndex

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 404 · prototype

```
UE_API int32 SFindInBlueprints::GetCurrentCacheIndex() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044534)

Комментарий исходника

```
Retrieves the current index of the Blueprint caching process
```

<a id="sym-1047262"></a>

## SFindInBlueprints::GetPercentCompleteCache

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 407 · prototype

```
UE_API TOptional<float> SFindInBlueprints::GetPercentCompleteCache() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044535)

Комментарий исходника

```
Gets the percent complete of the caching process
```

<a id="sym-1047263"></a>

## SFindInBlueprints::GetCacheBarVisibility

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 410 · prototype

```
UE_API EVisibility SFindInBlueprints::GetCacheBarVisibility() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044536)

Комментарий исходника

```
Returns the caching bar's visibility, it goes invisible when there is nothing to be cached. The next search will remove this bar or make it visible again
```

<a id="sym-1047264"></a>

## SFindInBlueprints::GetCacheBarWidgetVisibility

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 413 · prototype

```
UE_API EVisibility SFindInBlueprints::GetCacheBarWidgetVisibility(EFiBCacheBarWidget InCacheBarWidget) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044537)

Комментарий исходника

```
Returns the cache bar visibility for the given widget
```

<a id="sym-1047265"></a>

## SFindInBlueprints::IsCacheInProgress

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 416 · prototype

```
UE_API bool SFindInBlueprints::IsCacheInProgress() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044538)

Комментарий исходника

```
Returns TRUE if Blueprint caching is in progress
```

<a id="sym-1047266"></a>

## SFindInBlueprints::GetCacheBarImage

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 419 · prototype

```
UE_API const FSlateBrush * SFindInBlueprints::GetCacheBarImage() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044539)

Комментарий исходника

```
Returns the BG image used for the cache bar
```

<a id="sym-1047267"></a>

## SFindInBlueprints::OnContextMenuOpening

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 422 · prototype

```
UE_API TSharedPtr<SWidget> SFindInBlueprints::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044545)

Комментарий исходника

```
Callback to build the context menu when right clicking in the tree
```

<a id="sym-1047268"></a>

## SFindInBlueprints::SelectAllItemsHelper

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 425 · prototype

```
UE_API void SFindInBlueprints::SelectAllItemsHelper(FSearchResult InItemToSelect)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044546)

Комментарий исходника

```
Helper function to select all items
```

<a id="sym-1047269"></a>

## SFindInBlueprints::OnSelectAllAction

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 428 · prototype

```
UE_API void SFindInBlueprints::OnSelectAllAction()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044547)

Комментарий исходника

```
Callback when user attempts to select all items in the search results
```

<a id="sym-1047270"></a>

## SFindInBlueprints::OnCopyAction

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 431 · prototype

```
UE_API void SFindInBlueprints::OnCopyAction()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044548)

Комментарий исходника

```
Callback when user attempts to copy their selection in the Find-in-Blueprints
```

<a id="sym-1047271"></a>

## SFindInBlueprints::OnOpenGlobalFindResults

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 434 · prototype

```
UE_API FReply SFindInBlueprints::OnOpenGlobalFindResults()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044549)

Комментарий исходника

```
Called when the user clicks the global find results button
```

<a id="sym-1047272"></a>

## SFindInBlueprints::OnHostTabClosed

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 437 · prototype

```
UE_API void SFindInBlueprints::OnHostTabClosed(TSharedRef<SDockTab> DockTab)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044550)

Комментарий исходника

```
Called when the host tab is closed (if valid)
```

<a id="sym-1047273"></a>

## SFindInBlueprints::OnLockButtonClicked

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 440 · prototype

```
UE_API FReply SFindInBlueprints::OnLockButtonClicked()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044551)

Комментарий исходника

```
Called when the lock button is clicked in a global find results tab
```

<a id="sym-1047274"></a>

## SFindInBlueprints::OnGetLockButtonImage

Source/Editor/Kismet/Public/FindInBlueprints.h, строка 443 · prototype

```
UE_API const FSlateBrush * SFindInBlueprints::OnGetLockButtonImage() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044552)

Комментарий исходника

```
Returns the image used for the lock button in a global find results tab
```

<a id="sym-1047275"></a>

## IBlueprintSelectionNotifier::GetModularFeatureName

Source/Editor/Kismet/Public/IBlueprintSelectionNotifier.h, строка 19 · function

```
FName IBlueprintSelectionNotifier::GetModularFeatureName()
```

AST · строки 19–23

```
21 Объявляет — static FName ModularFeatureName = FName(TEXT("BlueprintSelectionNotifier"));
22 Возвращает ModularFeatureName
```

<a id="sym-1047276"></a>

## IBlueprintSelectionNotifier::OnBlueprintSelectionUpdated

Source/Editor/Kismet/Public/IBlueprintSelectionNotifier.h, строка 31 · prototype

```
void IBlueprintSelectionNotifier::OnBlueprintSelectionUpdated(IAssetEditorInstance * AssetEditorInstance,UBlueprint * Blueprint,const TArray<FTypedElementHandle> & SelectedElements)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047277"></a>

## ISCSEditorCustomization::~ISCSEditorCustomization

Source/Editor/Kismet/Public/ISCSEditorCustomization.h, строка 17 · prototype

```
ISCSEditorCustomization::~ISCSEditorCustomization()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1047278"></a>

## ISCSEditorCustomization::HandleViewportClick

Source/Editor/Kismet/Public/ISCSEditorCustomization.h, строка 30 · prototype

```
bool ISCSEditorCustomization::HandleViewportClick(const TSharedRef<FEditorViewportClient> & InViewportClient,class FSceneView & InView,class HHitProxy * InHitProxy,FKey InKey,EInputEvent InEvent,uint32 InHitX,uint32 InHitY)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047279"></a>

## ISCSEditorCustomization::HandleViewportDrag

Source/Editor/Kismet/Public/ISCSEditorCustomization.h, строка 42 · prototype

```
bool ISCSEditorCustomization::HandleViewportDrag(const USceneComponent * InSceneComponent,class USceneComponent * InComponentTemplate,const FVector & InDeltaTranslation,const FRotator & InDeltaRotation,const FVector & InDeltaScale,const FVector & InPivot)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047280"></a>

## ISCSEditorCustomization::HandleGetWidgetLocation

Source/Editor/Kismet/Public/ISCSEditorCustomization.h, строка 50 · prototype

```
bool ISCSEditorCustomization::HandleGetWidgetLocation(const USceneComponent * InSceneComponent,FVector & OutWidgetLocation)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047281"></a>

## ISCSEditorCustomization::HandleGetWidgetTransform

Source/Editor/Kismet/Public/ISCSEditorCustomization.h, строка 58 · prototype

```
bool ISCSEditorCustomization::HandleGetWidgetTransform(const USceneComponent * InSceneComponent,FMatrix & OutWidgetTransform)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047282"></a>

## ISCSEditorUICustomization::~ISCSEditorUICustomization

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 25 · prototype

```
ISCSEditorUICustomization::~ISCSEditorUICustomization()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1047283"></a>

## ISCSEditorUICustomization::HideComponentsTree

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 28 · function

```
bool ISCSEditorUICustomization::HideComponentsTree(TArrayView<UObject * > Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-1047284"></a>

## ISCSEditorUICustomization::HideComponentsFilterBox

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 31 · function

```
bool ISCSEditorUICustomization::HideComponentsFilterBox(TArrayView<UObject * > Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1047285"></a>

## ISCSEditorUICustomization::HideAddComponentButton

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 34 · function

```
bool ISCSEditorUICustomization::HideAddComponentButton(TArrayView<UObject * > Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-1047286"></a>

## ISCSEditorUICustomization::HideBlueprintButtons

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 37 · function

```
bool ISCSEditorUICustomization::HideBlueprintButtons(TArrayView<UObject * > Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1047287"></a>

## ISCSEditorUICustomization::GetIconBrush

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 44 · function

```
const FSlateBrush * ISCSEditorUICustomization::GetIconBrush(const FSubobjectData &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–44

```
44 Возвращает nullptr
```

<a id="sym-1047288"></a>

## ISCSEditorUICustomization::GetControlsWidget

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 55 · function

```
TSharedPtr<SWidget> ISCSEditorUICustomization::GetControlsWidget(const FSubobjectData &) const
```

AST · строки 55–55

```
55 Возвращает {}
```

<a id="sym-1047289"></a>

## ISCSEditorUICustomization::GetControlsWidget

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 65 · function

```
TSharedPtr<SWidget> ISCSEditorUICustomization::GetControlsWidget(TSharedRef<SSubobjectEditor> & SubobjectEditor,const FSubobjectData & Data) const
```

AST с фрагментами · строки 65–70

```
67 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetControlsWidget(Data);
69 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1047290"></a>

## ISCSEditorUICustomization::OverrideDesiredVisibility

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 79 · function

```
UE_EXPERIMENTAL (5.8,"Signature may change in the future")bool ISCSEditorUICustomization::OverrideDesiredVisibility(const UE::Editor::FSubobjectEditorContext & Context,EVisibility & VisibilityOut) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–79

```
79 Возвращает false
```

<a id="sym-1047291"></a>

## ISCSEditorUICustomization::GetChildActorVisualizationMode

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 85 · function

```
EChildActorComponentTreeViewVisualizationMode ISCSEditorUICustomization::GetChildActorVisualizationMode() const
```

AST · строки 85–85

```
85 Возвращает EChildActorComponentTreeViewVisualizationMode::UseDefault
```

<a id="sym-1047292"></a>

## ISCSEditorUICustomization::GetComponentTypeFilter

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 88 · function

```
TSubclassOf<UActorComponent> ISCSEditorUICustomization::GetComponentTypeFilter(TArrayView<UObject * > Context) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 88–88

```
88 Возвращает nullptr
```

<a id="sym-1047293"></a>

## ISCSEditorUICustomization::FilterSubobjectData

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 93 · function

```
UE_EXPERIMENTAL (5.7,"The interface for filtering the sub object editor may change.")bool ISCSEditorUICustomization::FilterSubobjectData(TArray<FSubobjectDataHandle> & SubobjectData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–93

```
93 Возвращает false
```

<a id="sym-1047294"></a>

## ISCSEditorUICustomization::SortSubobjectData

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 97 · function

```
bool ISCSEditorUICustomization::SortSubobjectData(TArray<FSubobjectDataHandle> & SubobjectData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-1047295"></a>

## ISCSEditorUICustomization::PrePotentialTargetChange

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 104 · function

```
UE_EXPERIMENTAL (5.8,"This function is experimental for now.")void ISCSEditorUICustomization::PrePotentialTargetChange(SSubobjectEditor & SubobjectEditor)
```

Границы Ctags · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1047296"></a>

## ISCSEditorUICustomization::SelectDefaultSubobject

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 112 · function

```
UE_EXPERIMENTAL (5.8,"This function is experimental for now.")bool ISCSEditorUICustomization::SelectDefaultSubobject(SSubobjectEditor & SubobjectEditor)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–112

```
112 Возвращает false
```

<a id="sym-1047297"></a>

## ISCSEditorUICustomization::SupportsTreeViewOverlay

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 116 · function

```
UE_EXPERIMENTAL (5.8,"This function is experimental for now.")bool ISCSEditorUICustomization::SupportsTreeViewOverlay(const SSubobjectEditor & Editor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-1047298"></a>

## ISCSEditorUICustomization::ConstructTreeViewOverlay

Source/Editor/Kismet/Public/ISCSEditorUICustomization.h, строка 120 · function

```
ISCSEditorUICustomization::ConstructTreeViewOverlay(TWeakPtr<class SSubobjectEditor> Editor) const
```

AST · строки 120–120

```
120 Возвращает SNullWidget::NullWidget
```

<a id="sym-1047299"></a>

## FSearchableValueInfo::FSearchableValueInfo

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 45 · function

```
FSearchableValueInfo::FSearchableValueInfo()
```

AST · строки 45–49

```
46 Инициализирует — : SearchableValueStatus(ESearchableValueStatus::NotSearchable) , LookupTableKey(-1)
48 Пустое тело функции.
```

<a id="sym-1047300"></a>

## FSearchableValueInfo::FSearchableValueInfo

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 51 · function

```
FSearchableValueInfo::FSearchableValueInfo(FText InDisplayKey,int32 InLookUpTableKey)
```

AST · строки 51–56

```
52 Инициализирует — : SearchableValueStatus(ESearchableValueStatus::Searchable) , DisplayKey(InDisplayKey) , LookupTableKey(InLookUpTableKey)
55 Пустое тело функции.
```

<a id="sym-1047301"></a>

## FSearchableValueInfo::FSearchableValueInfo

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 58 · function

```
FSearchableValueInfo::FSearchableValueInfo(FText InDisplayKey,FText InDisplayText)
```

AST · строки 58–64

```
59 Инициализирует — : SearchableValueStatus(ESearchableValueStatus::Searchable) , DisplayKey(InDisplayKey) , LookupTableKey(-1) , DisplayText(InDisplayText)
63 Пустое тело функции.
```

<a id="sym-1047302"></a>

## FSearchableValueInfo::FSearchableValueInfo

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 66 · function

```
FSearchableValueInfo::FSearchableValueInfo(FText InDisplayKey,int32 InLookUpTableKey,ESearchableValueStatus InSearchableValueStatus)
```

AST · строки 66–71

```
67 Инициализирует — : SearchableValueStatus(InSearchableValueStatus) , DisplayKey(InDisplayKey) , LookupTableKey(InLookUpTableKey)
70 Пустое тело функции.
```

<a id="sym-1047303"></a>

## FSearchableValueInfo::FSearchableValueInfo

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 73 · function

```
FSearchableValueInfo::FSearchableValueInfo(FText InDisplayKey,FText InDisplayText,ESearchableValueStatus InSearchableValueStatus)
```

AST · строки 73–79

```
74 Инициализирует — : SearchableValueStatus(InSearchableValueStatus) , DisplayKey(InDisplayKey) , LookupTableKey(-1) , DisplayText(InDisplayText)
78 Пустое тело функции.
```

<a id="sym-1047304"></a>

## FSearchableValueInfo::IsSearchable

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 82 · function

```
bool FSearchableValueInfo::IsSearchable() const
```

AST · строки 82–82

```
82 Возвращает (SearchableValueStatus & ESearchableValueStatus::Searchable) != 0
```

<a id="sym-1047305"></a>

## FSearchableValueInfo::IsCoreDisplay

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 85 · function

```
bool FSearchableValueInfo::IsCoreDisplay() const
```

AST · строки 85–85

```
85 Возвращает (SearchableValueStatus & ESearchableValueStatus::CoreDisplayItem) == ESearchableValueStatus::CoreDisplayItem
```

<a id="sym-1047306"></a>

## FSearchableValueInfo::IsExplicitSearchable

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 88 · function

```
bool FSearchableValueInfo::IsExplicitSearchable() const
```

AST · строки 88–88

```
88 Возвращает (SearchableValueStatus & ESearchableValueStatus::ExplicitySearchable) == ESearchableValueStatus::ExplicitySearchable
```

<a id="sym-1047307"></a>

## FSearchableValueInfo::GetDisplayText

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 91 · prototype

```
FText FSearchableValueInfo::GetDisplayText(const TMap<int32,FText> & InLookupTable) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044612)

Комментарий исходника

```
Returns the display text to use for this item
```

<a id="sym-1047308"></a>

## FSearchableValueInfo::GetDisplayKey

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 94 · function

```
FText FSearchableValueInfo::GetDisplayKey() const
```

AST · строки 94–97

```
96 Возвращает DisplayKey
```

<a id="sym-1047309"></a>

## FComponentUniqueDisplay::FComponentUniqueDisplay

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 116 · function

```
FComponentUniqueDisplay::FComponentUniqueDisplay(FSearchResult InSearchResult)
```

AST · строки 116–118

```
117 Инициализирует — : SearchResult(InSearchResult)
118 Пустое тело функции.
```

<a id="sym-1047310"></a>

## FComponentUniqueDisplay::operator ==

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 120 · prototype

```
bool FComponentUniqueDisplay::operator ==(const FComponentUniqueDisplay & Other)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044614)

<a id="sym-1047311"></a>

## FImaginaryFiBData::FImaginaryFiBData

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 129 · prototype

```
FImaginaryFiBData::FImaginaryFiBData(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject=TSharedPtr<FJsonObject> (),TMap<int32,FText> * InLookupTablePtr=nullptr)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044615)

<a id="sym-1047312"></a>

## FImaginaryFiBData::TestBasicStringExpression

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 133 · function

```
bool FImaginaryFiBData::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 133–133

```
133 Вызывает ensure(0)
133 Возвращает false
```

<a id="sym-1047313"></a>

## FImaginaryFiBData::TestComplexExpression

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 134 · function

```
bool FImaginaryFiBData::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 134–134

```
134 Вызывает ensure(0)
134 Возвращает false
```

<a id="sym-1047314"></a>

## FImaginaryFiBData::IsCategory

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 138 · function

```
bool FImaginaryFiBData::IsCategory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-1047315"></a>

## FImaginaryFiBData::IsTagAndValueCategory

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 141 · function

```
bool FImaginaryFiBData::IsTagAndValueCategory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–141

```
141 Возвращает false
```

<a id="sym-1047316"></a>

## FImaginaryFiBData::ShouldSearchChildKeys

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 144 · function

```
bool FImaginaryFiBData::ShouldSearchChildKeys(TSharedPtr<FJsonObject> ChildNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–144

```
144 Возвращает false
```

<a id="sym-1047317"></a>

## FImaginaryFiBData::AreKeysSearchable

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 147 · function

```
bool FImaginaryFiBData::AreKeysSearchable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 147–147

```
147 Возвращает false
```

<a id="sym-1047318"></a>

## FImaginaryFiBData::IsCompatibleWithFilter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 150 · prototype

```
bool FImaginaryFiBData::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044618)

Комментарий исходника

```
Checks if the filter is compatible with the current object, returns TRUE by default
```

<a id="sym-1047319"></a>

## FImaginaryFiBData::CanCallFilter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 153 · prototype

```
bool FImaginaryFiBData::CanCallFilter(ESearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044619)

Комментарий исходника

```
Checks if the filter can call functions for the passed filter, returns FALSE by default if the filter is not the AllFilter
```

<a id="sym-1047320"></a>

## FImaginaryFiBData::ParseAllChildData

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 156 · prototype

```
void FImaginaryFiBData::ParseAllChildData(ESearchableValueStatus InSearchabilityOverride=ESearchableValueStatus::Searchable)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044621)

Комментарий исходника

```
Parses, in a thread-safe manner, all child data, non-recursively, so children will be left in an unparsed Json state
```

<a id="sym-1047321"></a>

## FImaginaryFiBData::TestBasicStringExpression

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 159 · prototype

```
bool FImaginaryFiBData::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode,TMultiMap<const FImaginaryFiBData *,FComponentUniqueDisplay> & InOutMatchingSearchComponents) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044624)

Комментарий исходника

```
Test the given value against the strings extracted from the current item. Will return the matching search components if any (can return TRUE without having any if the search components are hidden)
```

<a id="sym-1047322"></a>

## FImaginaryFiBData::TestComplexExpression

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 162 · prototype

```
bool FImaginaryFiBData::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode,TMultiMap<const FImaginaryFiBData *,FComponentUniqueDisplay> & InOutMatchingSearchComponents) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044625)

Комментарий исходника

```
Perform a complex expression test for the current item. Will return the matching search components if any (can return TRUE without having any if the search components are hidden)
```

<a id="sym-1047323"></a>

## FImaginaryFiBData::GetObject

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 165 · prototype

```
UObject * FImaginaryFiBData::GetObject(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044626)

Комментарий исходника

```
Returns the UObject represented by this Imaginary data give the UBlueprint owner.
```

<a id="sym-1047324"></a>

## FImaginaryFiBData::GetBlueprint

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 168 · function

```
UBlueprint * FImaginaryFiBData::GetBlueprint() const
```

AST · строки 168–175

```
170 Если (Outer.IsValid())
172   Возвращает Outer.Pin()->GetBlueprint()
174 Возвращает nullptr
```

<a id="sym-1047325"></a>

## FImaginaryFiBData::CreateSearchResult

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 178 · prototype

```
FSearchResult FImaginaryFiBData::CreateSearchResult(FSearchResult InParent) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044616)

Комментарий исходника

```
Requests internal creation of the search result and properly initializes the visual representation of the result
```

<a id="sym-1047326"></a>

## FImaginaryFiBData::GetAllParsedChildData

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 181 · function

```
const TArray<FImaginaryFiBDataSharedPtr> & FImaginaryFiBData::GetAllParsedChildData() const
```

Границы Ctags · строки 181–184

```
183 Возвращает ParsedChildData
```

<a id="sym-1047327"></a>

## FImaginaryFiBData::AddKeyValuePair

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 187 · function

```
void FImaginaryFiBData::AddKeyValuePair(FText InKey,FSearchableValueInfo & InValue)
```

AST · строки 187–190

```
189 Вызывает ParsedTagsAndValues.Add(FindInBlueprintsHelpers::FSimpleFTextKeyStorage(InKey), InValue)
```

<a id="sym-1047328"></a>

## FImaginaryFiBData::GetOuter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 193 · function

```
FImaginaryFiBDataWeakPtr FImaginaryFiBData::GetOuter() const
```

AST · строки 193–196

```
195 Возвращает Outer
```

<a id="sym-1047329"></a>

## FImaginaryFiBData::EnableInterlockedParsing

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 199 · function

```
void FImaginaryFiBData::EnableInterlockedParsing()
```

Выполняет присваивание bRequiresInterlockedParsing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в bRequiresInterlockedParsing значение true
```

<a id="sym-1047330"></a>

## FImaginaryFiBData::DumpParsedObject

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 205 · prototype

```
void FImaginaryFiBData::DumpParsedObject(FArchive & Ar,int32 InTreeLevel=0) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044627)

Комментарий исходника

```
Dumps the parsed object (including all children) to the given archive
```

<a id="sym-1047331"></a>

## FImaginaryFiBData::CreateSearchTree

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 208 · prototype

```
FSearchResult FImaginaryFiBData::CreateSearchTree(FSearchResult InParentSearchResult,FImaginaryFiBDataWeakPtr InCurrentPointer,TArray<const FImaginaryFiBData * > & InValidSearchResults,TMultiMap<const FImaginaryFiBData *,FComponentUniqueDisplay> & InMatchingSearchComponents)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044617)

Комментарий исходника

```
Builds a SearchTree ready to be displayed in the Find-in-Blueprints window
```

<a id="sym-1047332"></a>

## FImaginaryFiBData::TrySpecialHandleJsonValue

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 218 · function

```
bool FImaginaryFiBData::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 218–218

```
218 Возвращает false
```

<a id="sym-1047333"></a>

## FImaginaryFiBData::GetSearchabilityStatus

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 221 · function

```
ESearchableValueStatus FImaginaryFiBData::GetSearchabilityStatus(FString InKey)
```

AST · строки 221–221

```
221 Возвращает ESearchableValueStatus::Searchable
```

<a id="sym-1047334"></a>

## FImaginaryFiBData::CreateSearchResult_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 224 · prototype

```
FSearchResult FImaginaryFiBData::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047335"></a>

## FImaginaryFiBData::CreateSearchComponentDisplayText

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 227 · prototype

```
FText FImaginaryFiBData::CreateSearchComponentDisplayText(FText InKey,FText InValue) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044623)

Комментарий исходника

```
Creates a display string for this item in search results
```

<a id="sym-1047336"></a>

## FImaginaryFiBData::ParseJsonValue

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 230 · prototype

```
void FImaginaryFiBData::ParseJsonValue(FText InKey,FText InDisplayKey,TSharedPtr<FJsonValue> InJsonValue,TArray<FSearchableValueInfo> & OutParsedValues,bool bIsInArray=false,ESearchableValueStatus InSearchabilityOverride=ESearchableValueStatus::Searchable)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044622)

Комментарий исходника

```
Helper function for parsing Json values into usable properties
```

<a id="sym-1047337"></a>

## FImaginaryFiBData::ParseAllChildData_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 233 · prototype

```
void FImaginaryFiBData::ParseAllChildData_Internal(ESearchableValueStatus InSearchabilityOverride=ESearchableValueStatus::Searchable)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044620)

Комментарий исходника

```
Internal version of the ParseAllChildData function, handles the bulk of the work
```

<a id="sym-1047338"></a>

## FImaginaryFiBData::DumpParsedObject_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 236 · function

```
void FImaginaryFiBData::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-1047339"></a>

## FFiBMetaData::FFiBMetaData

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 271 · prototype

```
FFiBMetaData::FFiBMetaData(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044628)

<a id="sym-1047340"></a>

## FFiBMetaData::IsHidden

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 274 · function

```
bool FFiBMetaData::IsHidden() const
```

AST · строки 274–279

```
277 Вызывает ensure(!bIsHidden || (bIsHidden && bIsExplicit))
278 Возвращает bIsHidden
```

<a id="sym-1047341"></a>

## FFiBMetaData::IsExplicit

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 282 · function

```
bool FFiBMetaData::IsExplicit() const
```

AST · строки 282–285

```
284 Возвращает bIsExplicit
```

<a id="sym-1047342"></a>

## FFiBMetaData::TrySpecialHandleJsonValue

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 289 · prototype

```
bool FFiBMetaData::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044629)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047343"></a>

## FFiBMetaData::CreateSearchResult_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 290 · function

```
FSearchResult FFiBMetaData::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 290–293

```
292 Возвращает nullptr
```

<a id="sym-1047344"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 312 · prototype

```
ENUM_CLASS_FLAGS(ECategorySectionHelperFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1047345"></a>

## FCategorySectionHelper::DECLARE_DELEGATE_TwoParams

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 318 · prototype

```
FCategorySectionHelper::DECLARE_DELEGATE_TwoParams(FCategorySectionHelperCallback,TSharedPtr<FJsonObject>,TArray<FImaginaryFiBDataSharedPtr> &)
```

Явное объявление · строки 318–318

```
Объявляет одноадресный делегат. Аргументы объявления — (FCategorySectionHelperCallback,TSharedPtr<FJsonObject>,TArray<FImaginaryFiBDataSharedPtr> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1047346"></a>

## FCategorySectionHelper::FCategorySectionHelper

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 320 · prototype

```
FCategorySectionHelper::FCategorySectionHelper(FImaginaryFiBDataWeakPtr InOuter,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,bool bInTagAndValueCategory)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044630)

<a id="sym-1047347"></a>

## FCategorySectionHelper::FCategorySectionHelper

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 321 · prototype

```
FCategorySectionHelper::FCategorySectionHelper(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,bool bInTagAndValueCategory)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044631)

<a id="sym-1047348"></a>

## FCategorySectionHelper::FCategorySectionHelper

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 322 · prototype

```
FCategorySectionHelper::FCategorySectionHelper(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,bool bInTagAndValueCategory,FCategorySectionHelperCallback InSpecialHandlingCallback)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044632)

<a id="sym-1047349"></a>

## FCategorySectionHelper::FCategorySectionHelper

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 323 · prototype

```
FCategorySectionHelper::FCategorySectionHelper(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,ECategorySectionHelperFlags Flags)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044633)

<a id="sym-1047350"></a>

## FCategorySectionHelper::IsCategory

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 326 · function

```
bool FCategorySectionHelper::IsCategory() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 326–326

```
326 Возвращает true
```

<a id="sym-1047351"></a>

## FCategorySectionHelper::AreKeysSearchable

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 327 · function

```
bool FCategorySectionHelper::AreKeysSearchable() const
```

AST · строки 327–327

```
327 Возвращает bAreKeysSearchable
```

<a id="sym-1047352"></a>

## FCategorySectionHelper::IsTagAndValueCategory

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 328 · function

```
bool FCategorySectionHelper::IsTagAndValueCategory() const
```

AST · строки 328–328

```
328 Возвращает bIsTagAndValue
```

<a id="sym-1047353"></a>

## FCategorySectionHelper::CanCallFilter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 329 · prototype

```
bool FCategorySectionHelper::CanCallFilter(ESearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044634)

<a id="sym-1047354"></a>

## FCategorySectionHelper::GetCategoryFunctionName

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 333 · function

```
FString FCategorySectionHelper::GetCategoryFunctionName() const
```

Возвращает результат CategoryName.BuildSourceString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает CategoryName.BuildSourceString()
```

<a id="sym-1047355"></a>

## FCategorySectionHelper::GetCategoryPath

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 340 · prototype

```
FString FCategorySectionHelper::GetCategoryPath() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044635)

Комментарий исходника

```
Recursively visits outer categories and constructs a path name: Outermost.Outer.ThisCategoryName. 
Intended for debugging. Halts as soon as a non-category is visited.
```

<a id="sym-1047356"></a>

## FCategorySectionHelper::CreateSearchResult_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 344 · prototype

```
FSearchResult FCategorySectionHelper::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044636)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047357"></a>

## FCategorySectionHelper::ParseAllChildData_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 345 · prototype

```
void FCategorySectionHelper::ParseAllChildData_Internal(ESearchableValueStatus InSearchabilityOverride)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044637)

<a id="sym-1047358"></a>

## FCategorySectionHelper::DumpParsedObject_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 346 · prototype

```
void FCategorySectionHelper::DumpParsedObject_Internal(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044638)

<a id="sym-1047359"></a>

## FImaginaryBlueprint::FImaginaryBlueprint

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 367 · prototype

```
FImaginaryBlueprint::FImaginaryBlueprint(const FString & InBlueprintName,const FString & InBlueprintPath,const FString & InBlueprintParentClass,const TArray<FString> & InInterfaces,const FString & InUnparsedStringData,FSearchDataVersionInfo InVersionInfo)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044639)

<a id="sym-1047360"></a>

## FImaginaryBlueprint::IsCompatibleWithFilter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 370 · prototype

```
bool FImaginaryBlueprint::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044643)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047361"></a>

## FImaginaryBlueprint::CanCallFilter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 371 · prototype

```
bool FImaginaryBlueprint::CanCallFilter(ESearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044644)

<a id="sym-1047362"></a>

## FImaginaryBlueprint::GetBlueprint

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 372 · prototype

```
UBlueprint * FImaginaryBlueprint::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044642)

<a id="sym-1047363"></a>

## FImaginaryBlueprint::TrySpecialHandleJsonValue

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 377 · prototype

```
bool FImaginaryBlueprint::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044646)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047364"></a>

## FImaginaryBlueprint::CreateSearchResult_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 378 · prototype

```
FSearchResult FImaginaryBlueprint::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044640)

<a id="sym-1047365"></a>

## FImaginaryBlueprint::DumpParsedObject_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 379 · prototype

```
void FImaginaryBlueprint::DumpParsedObject_Internal(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044641)

<a id="sym-1047366"></a>

## FImaginaryBlueprint::ParseGraph

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 383 · prototype

```
void FImaginaryBlueprint::ParseGraph(TSharedPtr<FJsonValue> InJsonValue,FString InCategoryTitle,EGraphType InGraphType)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044647)

Комментарий исходника

```
Helper function to parse an array of Json Object representing graphs
```

<a id="sym-1047367"></a>

## FImaginaryBlueprint::ParseComponents

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 386 · prototype

```
void FImaginaryBlueprint::ParseComponents(TSharedPtr<FJsonObject> InJsonObject,TArray<FImaginaryFiBDataSharedPtr> & OutParsedChildData)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044648)

Комментарий исходника

```
Callback to specially parse an array of Json Objects representing components
```

<a id="sym-1047368"></a>

## FImaginaryBlueprint::ParseToJson

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 389 · prototype

```
void FImaginaryBlueprint::ParseToJson(FSearchDataVersionInfo InVersionInfoconst,const FString & UnparsedStringData)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044645)

Комментарий исходника

```
Parses a raw string of Json to a Json object hierarchy
```

<a id="sym-1047369"></a>

## FImaginaryGraph::FImaginaryGraph

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 403 · prototype

```
FImaginaryGraph::FImaginaryGraph(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,EGraphType InGraphType)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044649)

<a id="sym-1047370"></a>

## FImaginaryGraph::IsCompatibleWithFilter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 406 · prototype

```
bool FImaginaryGraph::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044652)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047371"></a>

## FImaginaryGraph::CanCallFilter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 407 · prototype

```
bool FImaginaryGraph::CanCallFilter(ESearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044653)

<a id="sym-1047372"></a>

## FImaginaryGraph::TrySpecialHandleJsonValue

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 412 · prototype

```
bool FImaginaryGraph::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044655)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047373"></a>

## FImaginaryGraph::GetSearchabilityStatus

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 413 · prototype

```
ESearchableValueStatus FImaginaryGraph::GetSearchabilityStatus(FString InKey)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044654)

<a id="sym-1047374"></a>

## FImaginaryGraph::CreateSearchResult_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 414 · prototype

```
FSearchResult FImaginaryGraph::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044650)

<a id="sym-1047375"></a>

## FImaginaryGraph::DumpParsedObject_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 415 · prototype

```
void FImaginaryGraph::DumpParsedObject_Internal(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044651)

<a id="sym-1047376"></a>

## FImaginaryGraphNode::FImaginaryGraphNode

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 427 · prototype

```
FImaginaryGraphNode::FImaginaryGraphNode(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044656)

<a id="sym-1047377"></a>

## FImaginaryGraphNode::IsCompatibleWithFilter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 430 · prototype

```
bool FImaginaryGraphNode::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044659)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047378"></a>

## FImaginaryGraphNode::CanCallFilter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 431 · prototype

```
bool FImaginaryGraphNode::CanCallFilter(ESearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044660)

<a id="sym-1047379"></a>

## FImaginaryGraphNode::TrySpecialHandleJsonValue

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 436 · prototype

```
bool FImaginaryGraphNode::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044662)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047380"></a>

## FImaginaryGraphNode::GetSearchabilityStatus

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 437 · prototype

```
ESearchableValueStatus FImaginaryGraphNode::GetSearchabilityStatus(FString InKey)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044661)

<a id="sym-1047381"></a>

## FImaginaryGraphNode::CreateSearchResult_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 438 · prototype

```
FSearchResult FImaginaryGraphNode::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044657)

<a id="sym-1047382"></a>

## FImaginaryGraphNode::ParseAllChildData_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 439 · prototype

```
void FImaginaryGraphNode::ParseAllChildData_Internal(ESearchableValueStatus InSearchabilityOverride)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044663)

<a id="sym-1047383"></a>

## FImaginaryGraphNode::DumpParsedObject_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 440 · prototype

```
void FImaginaryGraphNode::DumpParsedObject_Internal(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044658)

<a id="sym-1047384"></a>

## FImaginaryProperty::FImaginaryProperty

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 452 · prototype

```
FImaginaryProperty::FImaginaryProperty(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044664)

<a id="sym-1047385"></a>

## FImaginaryProperty::IsCompatibleWithFilter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 455 · prototype

```
bool FImaginaryProperty::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044665)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047386"></a>

## FImaginaryProperty::ParseAllChildData_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 456 · prototype

```
void FImaginaryProperty::ParseAllChildData_Internal(ESearchableValueStatus InSearchabilityOverride)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044666)

<a id="sym-1047387"></a>

## FImaginaryProperty::ShouldSearchChildKeys

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 457 · prototype

```
bool FImaginaryProperty::ShouldSearchChildKeys(TSharedPtr<FJsonObject> ChildNode) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044667)

<a id="sym-1047388"></a>

## FImaginaryProperty::GetSearchabilityStatus

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 462 · prototype

```
ESearchableValueStatus FImaginaryProperty::GetSearchabilityStatus(FString InKey)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044670)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047389"></a>

## FImaginaryProperty::CreateSearchResult_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 463 · prototype

```
FSearchResult FImaginaryProperty::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044668)

<a id="sym-1047390"></a>

## FImaginaryProperty::DumpParsedObject_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 464 · prototype

```
void FImaginaryProperty::DumpParsedObject_Internal(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044669)

<a id="sym-1047391"></a>

## FImaginaryComponent::FImaginaryComponent

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 476 · prototype

```
FImaginaryComponent::FImaginaryComponent(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044671)

<a id="sym-1047392"></a>

## FImaginaryComponent::IsCompatibleWithFilter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 479 · prototype

```
bool FImaginaryComponent::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044672)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047393"></a>

## FImaginaryPin::FImaginaryPin

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 487 · prototype

```
FImaginaryPin::FImaginaryPin(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FString InSchemaName)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044673)

<a id="sym-1047394"></a>

## FImaginaryPin::IsCompatibleWithFilter

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 490 · prototype

```
bool FImaginaryPin::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044674)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047395"></a>

## FImaginaryPin::TrySpecialHandleJsonValue

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 495 · prototype

```
bool FImaginaryPin::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044678)

Комментарий исходника

```
FImaginaryFiBData Interface
```

<a id="sym-1047396"></a>

## FImaginaryPin::GetSearchabilityStatus

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 496 · prototype

```
ESearchableValueStatus FImaginaryPin::GetSearchabilityStatus(FString InKey)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044677)

<a id="sym-1047397"></a>

## FImaginaryPin::CreateSearchResult_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 497 · prototype

```
FSearchResult FImaginaryPin::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044675)

<a id="sym-1047398"></a>

## FImaginaryPin::DumpParsedObject_Internal

Source/Editor/Kismet/Public/ImaginaryBlueprintData.h, строка 498 · prototype

```
void FImaginaryPin::DumpParsedObject_Internal(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044676)

<a id="sym-1047399"></a>

## FMyBlueprintItemDragDropAction::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Kismet/Public/MyBlueprintItemDragDropAction.h, строка 27 · prototype

```
FMyBlueprintItemDragDropAction::DRAG_DROP_OPERATOR_TYPE(FMyBlueprintItemDragDropAction,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1047400"></a>

## FMyBlueprintItemDragDropAction::DroppedOnCategory

Source/Editor/Kismet/Public/MyBlueprintItemDragDropAction.h, строка 31 · prototype

```
UE_API FReply FMyBlueprintItemDragDropAction::DroppedOnCategory(FText Category)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044693)

<a id="sym-1047401"></a>

## FMyBlueprintItemDragDropAction::HoverTargetChanged

Source/Editor/Kismet/Public/MyBlueprintItemDragDropAction.h, строка 32 · prototype

```
UE_API void FMyBlueprintItemDragDropAction::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044694)

<a id="sym-1047402"></a>

## FMyBlueprintItemDragDropAction::SetAltDrag

Source/Editor/Kismet/Public/MyBlueprintItemDragDropAction.h, строка 36 · function

```
void FMyBlueprintItemDragDropAction::SetAltDrag(bool InIsAltDrag)
```

Выполняет присваивание bAltDrag из InIsAltDrag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в bAltDrag значение InIsAltDrag
```

<a id="sym-1047403"></a>

## FMyBlueprintItemDragDropAction::SetCtrlDrag

Source/Editor/Kismet/Public/MyBlueprintItemDragDropAction.h, строка 39 · function

```
void FMyBlueprintItemDragDropAction::SetCtrlDrag(bool InIsCtrlDrag)
```

Выполняет присваивание bControlDrag из InIsCtrlDrag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в bControlDrag значение InIsCtrlDrag
```

<a id="sym-1047404"></a>

## FMyBlueprintItemDragDropAction::FMyBlueprintItemDragDropAction

Source/Editor/Kismet/Public/MyBlueprintItemDragDropAction.h, строка 43 · prototype

```
UE_API FMyBlueprintItemDragDropAction::FMyBlueprintItemDragDropAction()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044691)

Комментарий исходника

```
Constructor
```

<a id="sym-1047405"></a>

## FMyBlueprintItemDragDropAction::GetSourceBlueprint

Source/Editor/Kismet/Public/MyBlueprintItemDragDropAction.h, строка 45 · function

```
UBlueprint * FMyBlueprintItemDragDropAction::GetSourceBlueprint() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 45–48

```
47 Возвращает nullptr
```

<a id="sym-1047406"></a>

## FMyBlueprintItemDragDropAction::IsFromBlueprint

Source/Editor/Kismet/Public/MyBlueprintItemDragDropAction.h, строка 51 · function

```
bool FMyBlueprintItemDragDropAction::IsFromBlueprint(UBlueprint * InBlueprint) const
```

AST · строки 51–54

```
53 Возвращает GetSourceBlueprint() == InBlueprint
```

<a id="sym-1047407"></a>

## FMyBlueprintItemDragDropAction::SetFeedbackMessageError

Source/Editor/Kismet/Public/MyBlueprintItemDragDropAction.h, строка 56 · prototype

```
UE_API void FMyBlueprintItemDragDropAction::SetFeedbackMessageError(const FText & Message)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044695)

<a id="sym-1047408"></a>

## FMyBlueprintItemDragDropAction::SetFeedbackMessageOK

Source/Editor/Kismet/Public/MyBlueprintItemDragDropAction.h, строка 57 · prototype

```
UE_API void FMyBlueprintItemDragDropAction::SetFeedbackMessageOK(const FText & Message)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044696)

<a id="sym-1047409"></a>

## FReplaceNodeReferencesHelper::FReplaceNodeReferencesHelper

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 25 · prototype

```
FReplaceNodeReferencesHelper::FReplaceNodeReferencesHelper(const FMemberReference & Source,const FMemberReference & Replacement,UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044713)

Комментарий исходника

```
Constructs a ReplaceNodeReferencesHelper with the specified Source and Replacement variables
```

<a id="sym-1047410"></a>

## FReplaceNodeReferencesHelper::FReplaceNodeReferencesHelper

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 28 · prototype

```
FReplaceNodeReferencesHelper::FReplaceNodeReferencesHelper(FMemberReference && Source,FMemberReference && Replacement,UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044714)

Комментарий исходника

```
Constructs a ReplaceNodeReference Helper with the specified Source and Replacement variables
```

<a id="sym-1047411"></a>

## FReplaceNodeReferencesHelper::~FReplaceNodeReferencesHelper

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 30 · prototype

```
FReplaceNodeReferencesHelper::~FReplaceNodeReferencesHelper()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044715)

<a id="sym-1047412"></a>

## FReplaceNodeReferencesHelper::BeginFindAndReplace

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 33 · prototype

```
void FReplaceNodeReferencesHelper::BeginFindAndReplace(const FSimpleDelegate & InOnCompleted=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-1045.md#sym-1044716)

Комментарий исходника

```
Triggers a FindInBlueprints cache of all blueprints, and submits a search query when it is done, this could take a while
```

<a id="sym-1047413"></a>

## FReplaceNodeReferencesHelper::ReplaceReferences

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 36 · prototype

```
void FReplaceNodeReferencesHelper::ReplaceReferences(TArray<FImaginaryFiBDataSharedPtr> & InRawDataList)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044717)

Комментарий исходника

```
Callback to replace references when Search is completed
```

<a id="sym-1047414"></a>

## FReplaceNodeReferencesHelper::IsCompleted

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 39 · function

```
bool FReplaceNodeReferencesHelper::IsCompleted() const
```

AST · строки 39–39

```
39 Возвращает bCompleted
```

<a id="sym-1047415"></a>

## FReplaceNodeReferencesHelper::GetSource

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 42 · function

```
const FMemberReference & FReplaceNodeReferencesHelper::GetSource() const
```

Границы Ctags · строки 42–42

```
42 Возвращает SourceReference
```

<a id="sym-1047416"></a>

## FReplaceNodeReferencesHelper::GetReplacement

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 45 · function

```
const FMemberReference & FReplaceNodeReferencesHelper::GetReplacement() const
```

Границы Ctags · строки 45–45

```
45 Возвращает ReplacementReference
```

<a id="sym-1047417"></a>

## FReplaceNodeReferencesHelper::SetTransaction

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 48 · prototype

```
const void FReplaceNodeReferencesHelper::SetTransaction(TSharedPtr<FScopedTransaction> InTransaction)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044719)

Комментарий исходника

```
Keeps a scoped transaction alive while it does it's job (call with nullptr to reset if needed)
```

<a id="sym-1047418"></a>

## FReplaceNodeReferencesHelper::IsTickable

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 51 · prototype

```
bool FReplaceNodeReferencesHelper::IsTickable() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044720)

Комментарий исходника

```
~ Begin FTickableEditorObject Interface
```

<a id="sym-1047419"></a>

## FReplaceNodeReferencesHelper::Tick

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 53 · prototype

```
void FReplaceNodeReferencesHelper::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044721)

<a id="sym-1047420"></a>

## FReplaceNodeReferencesHelper::GetStatId

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 55 · prototype

```
TStatId FReplaceNodeReferencesHelper::GetStatId() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044722)

<a id="sym-1047421"></a>

## FReplaceNodeReferencesHelper::ReplaceReferences

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 66 · prototype

```
void FReplaceNodeReferencesHelper::ReplaceReferences(const FMemberReference & InSource,const FMemberReference & InReplacement,UBlueprint * InBlueprint,TArray<FImaginaryFiBDataSharedPtr> & InRawDataList)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044718)

Комментарий исходника

```
Helper function to replace references

@param InSource		Variable reference to replace
@param InReplacement Variable reference to replace with
@param InBlueprint   Blueprint that InReplacement belongs to
@param InRawDataList Raw find in blueprints search results
```

<a id="sym-1047422"></a>

## FReplaceNodeReferencesHelper::OnSubmitSearchQuery

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 71 · prototype

```
void FReplaceNodeReferencesHelper::OnSubmitSearchQuery()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044723)

Комментарий исходника

```
Submits a search query and calls ReplaceReferences when complete
```

<a id="sym-1047423"></a>

## FReplaceNodeReferencesHelper::UpdateSearchQuery

Source/Editor/Kismet/Public/ReplaceNodeReferencesHelper.h, строка 74 · prototype

```
void FReplaceNodeReferencesHelper::UpdateSearchQuery()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044724)

Комментарий исходника

```
Updates the active search and ends it when complete
```

<a id="sym-1047424"></a>

## FReviewCommentContext::ToJson

Source/Editor/Kismet/Public/ReviewComments.h, строка 56 · prototype

```
UE_API FString FReviewCommentContext::ToJson() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044744)

<a id="sym-1047425"></a>

## FReviewCommentContext::ToJsonObject

Source/Editor/Kismet/Public/ReviewComments.h, строка 57 · prototype

```
UE_API TSharedPtr<FJsonObject> FReviewCommentContext::ToJsonObject() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044745)

<a id="sym-1047426"></a>

## FReviewCommentContext::FromJson

Source/Editor/Kismet/Public/ReviewComments.h, строка 58 · prototype

```
UE_API FReviewCommentContext FReviewCommentContext::FromJson(const FString & Json)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044746)

<a id="sym-1047427"></a>

## FReviewCommentContext::FromJson

Source/Editor/Kismet/Public/ReviewComments.h, строка 59 · prototype

```
UE_API FReviewCommentContext FReviewCommentContext::FromJson(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044747)

<a id="sym-1047428"></a>

## FReviewTopic::ToString

Source/Editor/Kismet/Public/ReviewComments.h, строка 69 · prototype

```
UE_API FString FReviewTopic::ToString() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044748)

Комментарий исходника

```
returns topic in format "TopicType/ChangelistNum"
```

<a id="sym-1047429"></a>

## FReviewTopic::FromString

Source/Editor/Kismet/Public/ReviewComments.h, строка 70 · prototype

```
UE_API FReviewTopic FReviewTopic::FromString(const FString & ReviewTopic)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044749)

<a id="sym-1047430"></a>

## FReviewTopic::operator ==

Source/Editor/Kismet/Public/ReviewComments.h, строка 71 · function

```
bool FReviewTopic::operator ==(const FReviewTopic & Other) const
```

Результат определяет оператор == для левого операнда ChangelistNum и правого операнда Other.ChangelistNum.

AST · строки 71–74

```
73 Возвращает ChangelistNum == Other.ChangelistNum
```

<a id="sym-1047431"></a>

## GetTypeHash

Source/Editor/Kismet/Public/ReviewComments.h, строка 77 · function

```
uint32 GetTypeHash(const FReviewTopic & Topic)
```

Возвращает результат GetTypeHash с аргументами Topic.ChangelistNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает GetTypeHash(Topic.ChangelistNum)
```

<a id="sym-1047432"></a>

## FReviewComment::ToJson

Source/Editor/Kismet/Public/ReviewComments.h, строка 113 · prototype

```
UE_API FString FReviewComment::ToJson() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044750)

<a id="sym-1047433"></a>

## FReviewComment::ToJsonObject

Source/Editor/Kismet/Public/ReviewComments.h, строка 114 · prototype

```
UE_API TSharedPtr<FJsonObject> FReviewComment::ToJsonObject() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044751)

<a id="sym-1047434"></a>

## FReviewComment::FromJson

Source/Editor/Kismet/Public/ReviewComments.h, строка 115 · prototype

```
UE_API FReviewComment FReviewComment::FromJson(const FString & Json)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044752)

<a id="sym-1047435"></a>

## FReviewComment::FromJson

Source/Editor/Kismet/Public/ReviewComments.h, строка 116 · prototype

```
UE_API FReviewComment FReviewComment::FromJson(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044753)

<a id="sym-1047436"></a>

## IReviewCommentAPI::DECLARE_DELEGATE_TwoParams

Source/Editor/Kismet/Public/ReviewComments.h, строка 122 · prototype

```
IReviewCommentAPI::DECLARE_DELEGATE_TwoParams(OnGetCommentsComplete,const TArray<FReviewComment> &,const FString &)
```

Явное объявление · строки 122–122

```
Объявляет одноадресный делегат. Аргументы объявления — (OnGetCommentsComplete,const TArray<FReviewComment> &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1047437"></a>

## IReviewCommentAPI::GetUsername

Source/Editor/Kismet/Public/ReviewComments.h, строка 130 · prototype

```
FString IReviewCommentAPI::GetUsername() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047438"></a>

## IReviewCommentAPI::GetComments

Source/Editor/Kismet/Public/ReviewComments.h, строка 132 · prototype

```
void IReviewCommentAPI::GetComments(const FReviewTopic & Topic,const OnGetCommentsComplete & OnComplete) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047439"></a>

## IReviewCommentAPI::PostComment

Source/Editor/Kismet/Public/ReviewComments.h, строка 134 · prototype

```
void IReviewCommentAPI::PostComment(FReviewComment & Comment,const OnPostCommentComplete & OnComplete,bool bSilenceNotification=false) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047440"></a>

## IReviewCommentAPI::EditComment

Source/Editor/Kismet/Public/ReviewComments.h, строка 136 · prototype

```
void IReviewCommentAPI::EditComment(const FReviewComment & Comment,const OnEditCommentComplete & OnComplete,bool bSilenceNotification=false) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047441"></a>

## IReviewCommentAPI::GetReviewTopicForCL

Source/Editor/Kismet/Public/ReviewComments.h, строка 139 · prototype

```
void IReviewCommentAPI::GetReviewTopicForCL(const FString & ChangelistNum,const OnGetReviewTopicForCLComplete & OnComplete) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047442"></a>

## IReviewCommentAPI::GetOrCreateReviewTopicForCL

Source/Editor/Kismet/Public/ReviewComments.h, строка 141 · prototype

```
void IReviewCommentAPI::GetOrCreateReviewTopicForCL(const FString & ChangelistNum,const OnGetReviewTopicForCLComplete & OnComplete) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047443"></a>

## FDiffResultItem::FDiffResultItem

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 60 · function

```
FDiffResultItem::FDiffResultItem(FDiffSingleResult InResult)
```

AST · строки 60–60

```
60 Инициализирует — : Result(InResult)
60 Пустое тело функции.
```

<a id="sym-1047444"></a>

## FDiffResultItem::GenerateWidget

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 64 · prototype

```
TSharedRef<SWidget> FDiffResultItem::GenerateWidget() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044905)

<a id="sym-1047445"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 67 · prototype

```
DECLARE_DELEGATE_OneParam(FOnMyBlueprintActionSelected,UObject *)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMyBlueprintActionSelected,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1047446"></a>

## DiffWidgetUtils::SelectNextRow

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 71 · prototype

```
void DiffWidgetUtils::SelectNextRow(SListView<TSharedPtr<struct FDiffSingleResult>> & ListView,const TArray<TSharedPtr<struct FDiffSingleResult>> & ListViewSource)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044910)

<a id="sym-1047447"></a>

## DiffWidgetUtils::SelectPrevRow

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 72 · prototype

```
void DiffWidgetUtils::SelectPrevRow(SListView<TSharedPtr<struct FDiffSingleResult>> & ListView,const TArray<TSharedPtr<struct FDiffSingleResult>> & ListViewSource)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044911)

<a id="sym-1047448"></a>

## DiffWidgetUtils::HasNextDifference

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 73 · prototype

```
bool DiffWidgetUtils::HasNextDifference(SListView<TSharedPtr<struct FDiffSingleResult>> & ListView,const TArray<TSharedPtr<struct FDiffSingleResult>> & ListViewSource)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044912)

<a id="sym-1047449"></a>

## DiffWidgetUtils::HasPrevDifference

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 74 · prototype

```
bool DiffWidgetUtils::HasPrevDifference(SListView<TSharedPtr<struct FDiffSingleResult>> & ListView,const TArray<TSharedPtr<struct FDiffSingleResult>> & ListViewSource)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044913)

<a id="sym-1047450"></a>

## FDiffPanel::FDiffPanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 80 · prototype

```
UE_API FDiffPanel::FDiffPanel()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044906)

<a id="sym-1047451"></a>

## FDiffPanel::InitializeDiffPanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 83 · prototype

```
UE_API void FDiffPanel::InitializeDiffPanel()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044907)

Комментарий исходника

```
Initializes the panel, can be moved into constructor if diff and merge clients are made more uniform:
```

<a id="sym-1047452"></a>

## FDiffPanel::GeneratePanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 86 · prototype

```
UE_API void FDiffPanel::GeneratePanel(UEdGraph * NewGraph,UEdGraph * OldGraph)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044939)

Комментарий исходника

```
Generate a panel for NewGraph diffed against OldGraph
```

<a id="sym-1047453"></a>

## FDiffPanel::GeneratePanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 89 · prototype

```
UE_API void FDiffPanel::GeneratePanel(UEdGraph * Graph,TSharedPtr<TArray<FDiffSingleResult>> DiffResults,TAttribute<int32> FocusedDiffResult)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044940)

Комментарий исходника

```
Generate a panel that displays the Graph and reflects the items in the DiffResults
```

<a id="sym-1047454"></a>

## FDiffPanel::GenerateMyBlueprintWidget

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 92 · prototype

```
UE_API TSharedRef<class SWidget> FDiffPanel::GenerateMyBlueprintWidget()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044943)

Комментарий исходника

```
Generate the 'MyBlueprint' widget, which is private to this module
```

<a id="sym-1047455"></a>

## FDiffPanel::CopySelectedNodes

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 95 · prototype

```
UE_API void FDiffPanel::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044945)

Комментарий исходника

```
Called when user hits keyboard shortcut to copy nodes
```

<a id="sym-1047456"></a>

## FDiffPanel::GetSelectedNodes

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 98 · prototype

```
UE_API FGraphPanelSelectionSet FDiffPanel::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044944)

Комментарий исходника

```
Gets whatever nodes are selected in the Graph Editor
```

<a id="sym-1047457"></a>

## FDiffPanel::CanCopyNodes

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 101 · prototype

```
UE_API bool FDiffPanel::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044946)

Комментарий исходника

```
Can user copy any of the selected nodes?
```

<a id="sym-1047458"></a>

## FDiffPanel::FocusDiff

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 104 · prototype

```
UE_API void FDiffPanel::FocusDiff(UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044947)

Комментарий исходника

```
Functions used to focus/find a particular change in a diff result
```

<a id="sym-1047459"></a>

## FDiffPanel::FocusDiff

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 105 · prototype

```
UE_API void FDiffPanel::FocusDiff(UEdGraphNode & Node)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044948)

<a id="sym-1047460"></a>

## FDiffPanel::GetMyBlueprintWidget

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 107 · prototype

```
UE_API TSharedRef<SWidget> FDiffPanel::GetMyBlueprintWidget() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044949)

<a id="sym-1047461"></a>

## FDiffPanel::GetDetailsWidget

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 108 · prototype

```
UE_API TSharedRef<SWidget> FDiffPanel::GetDetailsWidget() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044950)

<a id="sym-1047462"></a>

## SBlueprintDiff::DECLARE_DELEGATE_TwoParams

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 144 · prototype

```
SBlueprintDiff::DECLARE_DELEGATE_TwoParams(FOpenInDefaults,const class UBlueprint *,const class UBlueprint *)
```

Явное объявление · строки 144–144

```
Объявляет одноадресный делегат. Аргументы объявления — (FOpenInDefaults,const class UBlueprint *,const class UBlueprint *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1047463"></a>

## SBlueprintDiff::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 146 · function

```
SBlueprintDiff::SLATE_BEGIN_ARGS(SBlueprintDiff)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1047464"></a>

## SBlueprintDiff::SLATE_ARGUMENT

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 147 · prototype

```
SBlueprintDiff::SLATE_ARGUMENT(const class UBlueprint *,BlueprintOld)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1047465"></a>

## SBlueprintDiff::~SBlueprintDiff

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 156 · prototype

```
UE_API SBlueprintDiff::~SBlueprintDiff()
```

Реализация для этой записи пока не установлена.

<a id="sym-1047466"></a>

## SBlueprintDiff::Tick

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 158 · prototype

```
UE_API void SBlueprintDiff::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044917)

<a id="sym-1047467"></a>

## SBlueprintDiff::OnGraphChanged

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 161 · prototype

```
UE_API void SBlueprintDiff::OnGraphChanged(FGraphToDiff * Diff)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044921)

Комментарий исходника

```
Called when a new Graph is clicked on by user
```

<a id="sym-1047468"></a>

## SBlueprintDiff::OnBlueprintChanged

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 164 · prototype

```
UE_API void SBlueprintDiff::OnBlueprintChanged(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044922)

Комментарий исходника

```
Called when blueprint is modified
```

<a id="sym-1047469"></a>

## SBlueprintDiff::OnGraphSelectionChanged

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 167 · prototype

```
UE_API void SBlueprintDiff::OnGraphSelectionChanged(TSharedPtr<FGraphToDiff> Item,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044920)

Комментарий исходника

```
Called when user clicks on a new graph list item
```

<a id="sym-1047470"></a>

## SBlueprintDiff::OnDiffListSelectionChanged

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 170 · prototype

```
UE_API void SBlueprintDiff::OnDiffListSelectionChanged(TSharedPtr<struct FDiffResultItem> TheDiff)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044932)

Комментарий исходника

```
Called when user clicks on an entry in the listview of differences
```

<a id="sym-1047471"></a>

## SBlueprintDiff::DefaultEmptyPanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 173 · prototype

```
UE_API TSharedRef<SWidget> SBlueprintDiff::DefaultEmptyPanel()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044923)

Комментарий исходника

```
Helper function for generating an empty widget
```

<a id="sym-1047472"></a>

## SBlueprintDiff::CreateDiffWindow

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 176 · prototype

```
UE_API TSharedPtr<SWindow> SBlueprintDiff::CreateDiffWindow(FText WindowTitle,const UBlueprint * OldBlueprint,const UBlueprint * NewBlueprint,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044924)

Комментарий исходника

```
Helper function to create a window that holds a diff widget
```

<a id="sym-1047473"></a>

## SBlueprintDiff::CreateDiffWindow

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 179 · prototype

```
UE_API TSharedPtr<SWindow> SBlueprintDiff::CreateDiffWindow(const UBlueprint * OldBlueprint,const UBlueprint * NewBlueprint,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision,const UClass * BlueprintClass)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044925)

Комментарий исходника

```
Helper function to create a window that holds a diff widget that defaults a window title
```

<a id="sym-1047474"></a>

## SBlueprintDiff::NextDiff

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 183 · prototype

```
UE_API void SBlueprintDiff::NextDiff()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044926)

Комментарий исходника

```
Called when user clicks button to go to next difference
```

<a id="sym-1047475"></a>

## SBlueprintDiff::PrevDiff

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 186 · prototype

```
UE_API void SBlueprintDiff::PrevDiff()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044927)

Комментарий исходника

```
Called when user clicks button to go to prev difference
```

<a id="sym-1047476"></a>

## SBlueprintDiff::HasNextDiff

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 189 · prototype

```
UE_API bool SBlueprintDiff::HasNextDiff() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044928)

Комментарий исходника

```
Called to determine whether we have a list of differences to cycle through
```

<a id="sym-1047477"></a>

## SBlueprintDiff::HasPrevDiff

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 190 · prototype

```
UE_API bool SBlueprintDiff::HasPrevDiff() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044929)

<a id="sym-1047478"></a>

## SBlueprintDiff::FindGraphToDiffEntry

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 193 · prototype

```
UE_API FGraphToDiff * SBlueprintDiff::FindGraphToDiffEntry(const FString & GraphPath)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044930)

Комментарий исходника

```
Find the FGraphToDiff that displays the graph with GraphPath relative path
```

<a id="sym-1047479"></a>

## SBlueprintDiff::FocusOnGraphRevisions

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 196 · prototype

```
UE_API void SBlueprintDiff::FocusOnGraphRevisions(FGraphToDiff * Diff)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044931)

Комментарий исходника

```
Bring these revisions of graph into focus on main display
```

<a id="sym-1047480"></a>

## SBlueprintDiff::CreateGraphEntry

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 199 · prototype

```
UE_API void SBlueprintDiff::CreateGraphEntry(class UEdGraph * GraphOld,class UEdGraph * GraphNew)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044919)

Комментарий исходника

```
Create a list item entry graph that exists in at least one of the blueprints
```

<a id="sym-1047481"></a>

## SBlueprintDiff::DisablePinDiffFocus

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 202 · prototype

```
UE_API void SBlueprintDiff::DisablePinDiffFocus()
```

Комментарий исходника

```
Disable the focus on a particular pin
```

<a id="sym-1047482"></a>

## SBlueprintDiff::OnToggleLockView

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 205 · prototype

```
UE_API void SBlueprintDiff::OnToggleLockView()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044934)

Комментарий исходника

```
User toggles the option to lock the views between the two blueprints
```

<a id="sym-1047483"></a>

## SBlueprintDiff::OnToggleSplitViewMode

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 208 · prototype

```
UE_API void SBlueprintDiff::OnToggleSplitViewMode()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044935)

Комментарий исходника

```
User toggles the option to change the split view mode betwwen vertical and horizontal
```

<a id="sym-1047484"></a>

## SBlueprintDiff::ResetGraphEditors

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 211 · prototype

```
UE_API void SBlueprintDiff::ResetGraphEditors()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044938)

Комментарий исходника

```
Reset the graph editor, called when user switches graphs to display
```

<a id="sym-1047485"></a>

## SBlueprintDiff::GetLockViewImage

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 214 · prototype

```
UE_API FSlateIcon SBlueprintDiff::GetLockViewImage() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044936)

Комментарий исходника

```
Get the image to show for the toggle lock option
```

<a id="sym-1047486"></a>

## SBlueprintDiff::GetSplitViewModeImage

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 217 · prototype

```
UE_API FSlateIcon SBlueprintDiff::GetSplitViewModeImage() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044937)

Комментарий исходника

```
Get the image to show for the toggle split view mode option
```

<a id="sym-1047487"></a>

## SBlueprintDiff::GetDiffPanelForNode

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 223 · prototype

```
UE_API FDiffPanel & SBlueprintDiff::GetDiffPanelForNode(UEdGraphNode & Node)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044951)

Комментарий исходника

```
Get Graph editor associated with this Graph
```

<a id="sym-1047488"></a>

## SBlueprintDiff::HandleGraphChanged

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 226 · prototype

```
UE_API void SBlueprintDiff::HandleGraphChanged(FGraphToDiff * Diff)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044952)

Комментарий исходника

```
Event handler that updates the graph view when user selects a new graph
```

<a id="sym-1047489"></a>

## SBlueprintDiff::GenerateDifferencesList

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 229 · prototype

```
UE_API void SBlueprintDiff::GenerateDifferencesList()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044954)

Комментарий исходника

```
Function used to generate the list of differences and the widgets needed to calculate that list
```

<a id="sym-1047490"></a>

## SBlueprintDiff::IsGraphDiffNeeded

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 232 · prototype

```
UE_API bool SBlueprintDiff::IsGraphDiffNeeded(class UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044972)

Комментарий исходника

```
Checks if a graph is valid for diffing
```

<a id="sym-1047491"></a>

## SBlueprintDiff::OnCloseAssetEditor

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 235 · prototype

```
UE_API void SBlueprintDiff::OnCloseAssetEditor(UObject * Asset,EAssetEditorCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044918)

Комментарий исходника

```
Called when editor may need to be closed
```

<a id="sym-1047492"></a>

## SBlueprintDiff::FDiffControl::FDiffControl

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 239 · function

```
SBlueprintDiff::FDiffControl::FDiffControl()
```

AST · строки 239–243

```
240 Инициализирует — : Widget() , DiffControl(nullptr)
242 Пустое тело функции.
```

<a id="sym-1047493"></a>

## SBlueprintDiff::GenerateBlueprintTypePanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 249 · prototype

```
UE_API FDiffControl SBlueprintDiff::GenerateBlueprintTypePanel()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044958)

<a id="sym-1047494"></a>

## SBlueprintDiff::GenerateMyBlueprintPanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 250 · prototype

```
UE_API FDiffControl SBlueprintDiff::GenerateMyBlueprintPanel()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044959)

<a id="sym-1047495"></a>

## SBlueprintDiff::GenerateGraphPanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 251 · prototype

```
UE_API FDiffControl SBlueprintDiff::GenerateGraphPanel()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044960)

<a id="sym-1047496"></a>

## SBlueprintDiff::GenerateDefaultsPanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 252 · prototype

```
UE_API FDiffControl SBlueprintDiff::GenerateDefaultsPanel()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044961)

<a id="sym-1047497"></a>

## SBlueprintDiff::GenerateClassSettingsPanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 253 · prototype

```
UE_API FDiffControl SBlueprintDiff::GenerateClassSettingsPanel()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044962)

<a id="sym-1047498"></a>

## SBlueprintDiff::GenerateComponentsPanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 254 · prototype

```
UE_API FDiffControl SBlueprintDiff::GenerateComponentsPanel()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044963)

<a id="sym-1047499"></a>

## SBlueprintDiff::GenerateGeneralFileCommentEntries

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 255 · prototype

```
UE_API FDiffControl SBlueprintDiff::GenerateGeneralFileCommentEntries()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044964)

<a id="sym-1047500"></a>

## SBlueprintDiff::GenerateGraphWidgetForPanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 257 · prototype

```
UE_API TSharedRef<SOverlay> SBlueprintDiff::GenerateGraphWidgetForPanel(FDiffPanel & OutDiffPanel) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044965)

<a id="sym-1047501"></a>

## SBlueprintDiff::GenerateRevisionInfoWidgetForPanel

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 258 · prototype

```
UE_API TSharedRef<SBox> SBlueprintDiff::GenerateRevisionInfoWidgetForPanel(TSharedPtr<SWidget> & OutGeneratedWidget,const FText & InRevisionText) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044966)

<a id="sym-1047502"></a>

## SBlueprintDiff::SetCurrentMode

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 261 · prototype

```
UE_API void SBlueprintDiff::SetCurrentMode(FName NewMode)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044967)

Комментарий исходника

```
Accessor and event handler for toggling between diff view modes (defaults, components, graph view, interface, macro):
```

<a id="sym-1047503"></a>

## SBlueprintDiff::GetCurrentMode

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 262 · function

```
FName SBlueprintDiff::GetCurrentMode() const
```

AST · строки 262–262

```
262 Возвращает CurrentMode
```

<a id="sym-1047504"></a>

## SBlueprintDiff::OnModeChanged

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 263 · prototype

```
UE_API void SBlueprintDiff::OnModeChanged(const FName & InNewViewMode) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044971)

<a id="sym-1047505"></a>

## SBlueprintDiff::UpdateTopSectionVisibility

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 265 · prototype

```
UE_API void SBlueprintDiff::UpdateTopSectionVisibility(const FName & InNewViewMode) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044968)

<a id="sym-1047506"></a>

## SBlueprintDiff::FScopedCategorySortChange::~FScopedCategorySortChange

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 317 · prototype

```
SBlueprintDiff::FScopedCategorySortChange::~FScopedCategorySortChange()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044969)

<a id="sym-1047507"></a>

## SBlueprintDiff::FScopedCategorySortChange::SetBlueprint

Source/Editor/Kismet/Public/SBlueprintDiff.h, строка 318 · prototype

```
void SBlueprintDiff::FScopedCategorySortChange::SetBlueprint(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044970)

<a id="sym-1047508"></a>

## FBlueprintDebugObjectInstance::FBlueprintDebugObjectInstance

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 53 · function

```
FBlueprintDebugObjectInstance::FBlueprintDebugObjectInstance(TWeakObjectPtr<UObject> InPtr,const FString & InLabel)
```

AST · строки 53–58

```
54 Инициализирует — : ObjectPtr(InPtr) , ObjectLabel(InLabel) , bPinned(false)
57 Пустое тело функции.
```

<a id="sym-1047509"></a>

## FBlueprintDebugObjectInstance::IsEmptyObject

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 61 · function

```
bool FBlueprintDebugObjectInstance::IsEmptyObject() const
```

Возвращает результат ObjectPath.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ObjectPath.IsEmpty()
```

<a id="sym-1047510"></a>

## FBlueprintDebugObjectInstance::IsSpawnedObject

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 67 · function

```
bool FBlueprintDebugObjectInstance::IsSpawnedObject() const
```

AST · строки 67–70

```
69 Возвращает !ObjectPath.IsEmpty() && EditorObjectPath.IsEmpty()
```

<a id="sym-1047511"></a>

## FBlueprintDebugObjectInstance::IsEditorObject

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 73 · function

```
bool FBlueprintDebugObjectInstance::IsEditorObject() const
```

AST · строки 73–76

```
75 Возвращает !ObjectPath.IsEmpty() && ObjectPath.Len() == EditorObjectPath.Len()
```

<a id="sym-1047512"></a>

## SBlueprintEditorSelectedDebugObjectWidget::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 82 · function

```
SBlueprintEditorSelectedDebugObjectWidget::SLATE_BEGIN_ARGS(SBlueprintEditorSelectedDebugObjectWidget)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1047513"></a>

## SBlueprintEditorSelectedDebugObjectWidget::SLATE_END_ARGS

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 83 · prototype

```
SBlueprintEditorSelectedDebugObjectWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1047514"></a>

## SBlueprintEditorSelectedDebugObjectWidget::Construct

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 87 · prototype

```
UE_API void SBlueprintEditorSelectedDebugObjectWidget::Construct(const FArguments & InArgs,TSharedPtr<FBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044974)

<a id="sym-1047515"></a>

## SBlueprintEditorSelectedDebugObjectWidget::Tick

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 90 · prototype

```
UE_API void SBlueprintEditorSelectedDebugObjectWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044975)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1047516"></a>

## SBlueprintEditorSelectedDebugObjectWidget::AddDebugObject

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 94 · prototype

```
UE_API void SBlueprintEditorSelectedDebugObjectWidget::AddDebugObject(UObject * TestObject,const FString & TestObjectName=FString ())
```

[Разбор связанной реализации](symbols-1045.md#sym-1044992)

Комментарий исходника

```
Adds an object to the list of debug choices
```

<a id="sym-1047517"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetBlueprintObj

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 97 · function

```
UBlueprint * SBlueprintEditorSelectedDebugObjectWidget::GetBlueprintObj() const
```

AST · строки 97–97

```
97 Возвращает BlueprintEditor.Pin()->GetBlueprintObj()
```

<a id="sym-1047518"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GenerateDebugObjectInstances

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 100 · prototype

```
UE_API void SBlueprintEditorSelectedDebugObjectWidget::GenerateDebugObjectInstances(bool bRestoreSelection)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044981)

Комментарий исходника

```
Creates a list of all debug objects *
```

<a id="sym-1047519"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GenerateDebugWorldNames

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 103 · prototype

```
UE_API void SBlueprintEditorSelectedDebugObjectWidget::GenerateDebugWorldNames(bool bRestoreSelection)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044980)

Комментарий исходника

```
Generate list of active PIE worlds to debug *
```

<a id="sym-1047520"></a>

## SBlueprintEditorSelectedDebugObjectWidget::OnRefresh

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 106 · prototype

```
UE_API void SBlueprintEditorSelectedDebugObjectWidget::OnRefresh()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044979)

Комментарий исходника

```
Refresh the widget. *
```

<a id="sym-1047521"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectInstance

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 109 · prototype

```
UE_API TSharedPtr<FBlueprintDebugObjectInstance> SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectInstance() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044982)

Комментарий исходника

```
Returns the entry for the current debug actor
```

<a id="sym-1047522"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetDebugWorldName

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 112 · prototype

```
UE_API TSharedPtr<FString> SBlueprintEditorSelectedDebugObjectWidget::GetDebugWorldName() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044983)

Комментарий исходника

```
Returns the name of the current debug actor
```

<a id="sym-1047523"></a>

## SBlueprintEditorSelectedDebugObjectWidget::DebugObjectSelectionChanged

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 115 · prototype

```
UE_API void SBlueprintEditorSelectedDebugObjectWidget::DebugObjectSelectionChanged(TSharedPtr<FBlueprintDebugObjectInstance> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044985)

Комментарий исходника

```
Handles the selection changed event for the debug actor combo box
```

<a id="sym-1047524"></a>

## SBlueprintEditorSelectedDebugObjectWidget::DebugWorldSelectionChanged

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 117 · prototype

```
UE_API void SBlueprintEditorSelectedDebugObjectWidget::DebugWorldSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044984)

<a id="sym-1047525"></a>

## SBlueprintEditorSelectedDebugObjectWidget::SelectedDebugObject_OnClicked

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 120 · prototype

```
UE_API void SBlueprintEditorSelectedDebugObjectWidget::SelectedDebugObject_OnClicked()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044987)

Комментарий исходника

```
Called when user clicks button to select the current object being debugged
```

<a id="sym-1047526"></a>

## SBlueprintEditorSelectedDebugObjectWidget::IsDebugObjectSelected

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 123 · prototype

```
UE_API bool SBlueprintEditorSelectedDebugObjectWidget::IsDebugObjectSelected() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044986)

Комментарий исходника

```
Returns true if a debug actor is currently selected
```

<a id="sym-1047527"></a>

## SBlueprintEditorSelectedDebugObjectWidget::IsDebugWorldComboVisible

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 125 · prototype

```
UE_API EVisibility SBlueprintEditorSelectedDebugObjectWidget::IsDebugWorldComboVisible() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044988)

<a id="sym-1047528"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetNoDebugString

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 128 · prototype

```
UE_API const FString & SBlueprintEditorSelectedDebugObjectWidget::GetNoDebugString()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044976)

Комментарий исходника

```
Returns the string to indicate no debug object is selected
```

<a id="sym-1047529"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetDebugAllWorldsString

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 130 · prototype

```
UE_API const FString & SBlueprintEditorSelectedDebugObjectWidget::GetDebugAllWorldsString() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044977)

<a id="sym-1047530"></a>

## SBlueprintEditorSelectedDebugObjectWidget::OnGetActiveDetailSlotContent

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 132 · prototype

```
UE_API TSharedRef<SWidget> SBlueprintEditorSelectedDebugObjectWidget::OnGetActiveDetailSlotContent(bool bChangedToHighDetail)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044978)

<a id="sym-1047531"></a>

## SBlueprintEditorSelectedDebugObjectWidget::MakeDebugObjectLabel

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 135 · prototype

```
UE_API FString SBlueprintEditorSelectedDebugObjectWidget::MakeDebugObjectLabel(UObject * TestObject,bool bAddContextIfSelectedInEditor,bool bAddSpawnedContext) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044989)

Комментарий исходника

```
Helper method to construct a debug object label string
```

<a id="sym-1047532"></a>

## SBlueprintEditorSelectedDebugObjectWidget::FillDebugObjectInstance

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 138 · prototype

```
UE_API void SBlueprintEditorSelectedDebugObjectWidget::FillDebugObjectInstance(TSharedPtr<FBlueprintDebugObjectInstance> Instance)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044991)

Комментарий исходника

```
Fills in data for a specific instance
```

<a id="sym-1047533"></a>

## SBlueprintEditorSelectedDebugObjectWidget::CreateDebugObjectItemWidget

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 141 · prototype

```
UE_API TSharedRef<SWidget> SBlueprintEditorSelectedDebugObjectWidget::CreateDebugObjectItemWidget(TSharedPtr<FBlueprintDebugObjectInstance> InItem)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044993)

Комментарий исходника

```
Called to create a widget for each debug object item
```

<a id="sym-1047534"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetSelectedDebugObjectTextLabel

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 144 · prototype

```
UE_API FText SBlueprintEditorSelectedDebugObjectWidget::GetSelectedDebugObjectTextLabel() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044994)

Комментарий исходника

```
Returns the combo button label to use for the currently-selected debug object item
```

<a id="sym-1047535"></a>

## SBlueprintEditorSelectedDebugObjectWidget::HandleOnDebugObjectAccess

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 147 · prototype

```
UE_API void SBlueprintEditorSelectedDebugObjectWidget::HandleOnDebugObjectAccess(UObject * InDebugObject)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044995)

Комментарий исходника

```
Handle selection of debug object through debug object access.
```

<a id="sym-1047536"></a>

## SBlueprintEditorSelectedDebugObjectWidget::SortDebugObjects

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 150 · prototype

```
UE_API void SBlueprintEditorSelectedDebugObjectWidget::SortDebugObjects()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044996)

Комментарий исходника

```
Sorts the debug objects based on pinned status.
```

<a id="sym-1047537"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectItemWidgetPinBrush

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 153 · prototype

```
const FSlateBrush * SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectItemWidgetPinBrush(TWeakPtr<FBlueprintDebugObjectInstance> InInstanceWeak) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044998)

Комментарий исходника

```
Returns either a pinned or unpinned image based on object pin status.
```

<a id="sym-1047538"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectItemWidgetPinVisibility

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 156 · prototype

```
EVisibility SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectItemWidgetPinVisibility(TWeakPtr<FBlueprintDebugObjectInstance> InInstanceWeak,TWeakPtr<SWidget> InRowWidgetWeak) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044999)

Комментарий исходника

```
Returns Visible if the item is pinned or hovered.
```

<a id="sym-1047539"></a>

## SBlueprintEditorSelectedDebugObjectWidget::OnDebugObjectItemWidgetPinMouseDown

Source/Editor/Kismet/Public/SBlueprintEditorSelectedDebugObjectWidget.h, строка 159 · prototype

```
FReply SBlueprintEditorSelectedDebugObjectWidget::OnDebugObjectItemWidgetPinMouseDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,TWeakPtr<FBlueprintDebugObjectInstance> InInstanceWeak)
```

[Разбор связанной реализации](symbols-1045.md#sym-1045000)

Комментарий исходника

```
Pins or unpins the debug object.
```

<a id="sym-1047540"></a>

## FKismet2Menu::SetupBlueprintEditorMenu

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 37 · prototype

```
UE_API void FKismet2Menu::SetupBlueprintEditorMenu(const FName MainMenuName)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045010)

<a id="sym-1047541"></a>

## FKismet2Menu::FillFileMenuBlueprintSection

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 40 · prototype

```
UE_API void FKismet2Menu::FillFileMenuBlueprintSection(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045004)

<a id="sym-1047542"></a>

## FKismet2Menu::FillEditMenu

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 42 · prototype

```
UE_API void FKismet2Menu::FillEditMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045007)

<a id="sym-1047543"></a>

## FKismet2Menu::FillViewMenu

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 44 · prototype

```
UE_API void FKismet2Menu::FillViewMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045008)

<a id="sym-1047544"></a>

## FKismet2Menu::FillDebugMenu

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 46 · prototype

```
UE_API void FKismet2Menu::FillDebugMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045009)

<a id="sym-1047545"></a>

## FKismet2Menu::FillDeveloperMenu

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 48 · prototype

```
UE_API void FKismet2Menu::FillDeveloperMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045006)

<a id="sym-1047546"></a>

## FFullBlueprintEditorCommands::FFullBlueprintEditorCommands

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 56 · function

```
FFullBlueprintEditorCommands::FFullBlueprintEditorCommands()
```

AST · строки 56–59

```
57 Инициализирует — : TCommands<FFullBlueprintEditorCommands>("FullBlueprintEditor", NSLOCTEXT("Contexts", "FullBlueprintEditor", "Full Blueprint Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
58 Пустое тело функции.
```

<a id="sym-1047547"></a>

## FFullBlueprintEditorCommands::RegisterCommands

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 78 · prototype

```
void FFullBlueprintEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045011)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1047548"></a>

## FBlueprintEditorToolbar::FBlueprintEditorToolbar

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 86 · function

```
FBlueprintEditorToolbar::FBlueprintEditorToolbar(TSharedPtr<FBlueprintEditor> InBlueprintEditor)
```

AST · строки 86–87

```
87 Инициализирует — : BlueprintEditor(InBlueprintEditor)
87 Пустое тело функции.
```

<a id="sym-1047549"></a>

## FBlueprintEditorToolbar::AddBlueprintGlobalOptionsToolbar

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 89 · prototype

```
UE_API void FBlueprintEditorToolbar::AddBlueprintGlobalOptionsToolbar(UToolMenu * InMenu,bool bRegisterViewport=false)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045018)

<a id="sym-1047550"></a>

## FBlueprintEditorToolbar::AddCompileToolbar

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 90 · prototype

```
UE_API void FBlueprintEditorToolbar::AddCompileToolbar(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045020)

<a id="sym-1047551"></a>

## FBlueprintEditorToolbar::AddNewToolbar

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 91 · prototype

```
UE_API void FBlueprintEditorToolbar::AddNewToolbar(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045023)

<a id="sym-1047552"></a>

## FBlueprintEditorToolbar::AddScriptingToolbar

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 92 · prototype

```
UE_API void FBlueprintEditorToolbar::AddScriptingToolbar(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045025)

<a id="sym-1047553"></a>

## FBlueprintEditorToolbar::AddDebuggingToolbar

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 93 · prototype

```
UE_API void FBlueprintEditorToolbar::AddDebuggingToolbar(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045027)

<a id="sym-1047554"></a>

## FBlueprintEditorToolbar::GetStatusImage

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 96 · prototype

```
UE_API FSlateIcon FBlueprintEditorToolbar::GetStatusImage() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045029)

Комментарий исходника

```
Returns the current status icon for the blueprint being edited
```

<a id="sym-1047555"></a>

## FBlueprintEditorToolbar::GetStatusTooltip

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 99 · prototype

```
UE_API FText FBlueprintEditorToolbar::GetStatusTooltip() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045030)

Комментарий исходника

```
Returns the current status as text for the blueprint being edited
```

<a id="sym-1047556"></a>

## FBlueprintEditorToolbar::DiffAgainstRevision

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 102 · prototype

```
UE_API void FBlueprintEditorToolbar::DiffAgainstRevision(class UBlueprint * Current,int32 OldRevision)
```

Комментарий исходника

```
Diff current blueprint against the specified revision
```

<a id="sym-1047557"></a>

## FBlueprintEditorToolbar::MakeDiffMenu

Source/Editor/Kismet/Public/SBlueprintEditorToolbar.h, строка 104 · prototype

```
UE_API TSharedRef<SWidget> FBlueprintEditorToolbar::MakeDiffMenu(const UBlueprintEditorToolMenuContext * InContext)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045032)

<a id="sym-1047558"></a>

## SBlueprintNamespaceEntry::DECLARE_DELEGATE_OneParam

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 43 · prototype

```
SBlueprintNamespaceEntry::DECLARE_DELEGATE_OneParam(FOnNamespaceSelected,const FString &)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNamespaceSelected,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1047559"></a>

## SBlueprintNamespaceEntry::DECLARE_DELEGATE_OneParam

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 44 · prototype

```
SBlueprintNamespaceEntry::DECLARE_DELEGATE_OneParam(FOnGetNamespacesToExclude,TSet<FString> &)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetNamespacesToExclude,TSet<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1047560"></a>

## SBlueprintNamespaceEntry::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 46 · function

```
SBlueprintNamespaceEntry::SLATE_BEGIN_ARGS(SBlueprintNamespaceEntry)
```

AST · строки 46–49

```
47 Инициализирует — : _Font(FCoreStyle::Get().GetFontStyle(TEXT("NormalFont"))) , _AllowTextEntry(true)
49 Пустое тело функции.
```

<a id="sym-1047561"></a>

## SBlueprintNamespaceEntry::SLATE_ARGUMENT

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 51 · prototype

```
SBlueprintNamespaceEntry::SLATE_ARGUMENT(FString,CurrentNamespace)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Current namespace value.
```

<a id="sym-1047562"></a>

## SBlueprintNamespaceEntry::SetCurrentNamespace

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 80 · prototype

```
UE_API void SBlueprintNamespaceEntry::SetCurrentNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045085)

Комментарий исходника

```
Set the current namespace to the given identifier.

@param InNamespace	New namespace identifier. May be an empty string.
```

<a id="sym-1047563"></a>

## SBlueprintNamespaceEntry::OnTextChanged

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 90 · prototype

```
UE_API void SBlueprintNamespaceEntry::OnTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045086)

<a id="sym-1047564"></a>

## SBlueprintNamespaceEntry::OnTextCommitted

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 91 · prototype

```
UE_API void SBlueprintNamespaceEntry::OnTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045087)

<a id="sym-1047565"></a>

## SBlueprintNamespaceEntry::OnShowingSuggestions

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 92 · prototype

```
UE_API void SBlueprintNamespaceEntry::OnShowingSuggestions(const FString & InputText,TArray<FString> & OutSuggestions)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045088)

<a id="sym-1047566"></a>

## SBlueprintNamespaceEntry::OnGetNamespaceTreeMenuContent

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 93 · prototype

```
UE_API TSharedRef<SWidget> SBlueprintNamespaceEntry::OnGetNamespaceTreeMenuContent()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045089)

<a id="sym-1047567"></a>

## SBlueprintNamespaceEntry::OnGenerateRowForNamespaceTreeItem

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 94 · prototype

```
UE_API TSharedRef<ITableRow> SBlueprintNamespaceEntry::OnGenerateRowForNamespaceTreeItem(TSharedPtr<FPathTreeNodeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045091)

<a id="sym-1047568"></a>

## SBlueprintNamespaceEntry::OnGetChildrenForNamespaceTreeItem

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 95 · prototype

```
UE_API void SBlueprintNamespaceEntry::OnGetChildrenForNamespaceTreeItem(TSharedPtr<FPathTreeNodeItem> Item,TArray<TSharedPtr<FPathTreeNodeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045092)

<a id="sym-1047569"></a>

## SBlueprintNamespaceEntry::OnNamespaceTreeFilterTextChanged

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 96 · prototype

```
UE_API void SBlueprintNamespaceEntry::OnNamespaceTreeFilterTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045093)

<a id="sym-1047570"></a>

## SBlueprintNamespaceEntry::OnNamespaceTreeSelectionChanged

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 97 · prototype

```
UE_API void SBlueprintNamespaceEntry::OnNamespaceTreeSelectionChanged(TSharedPtr<FPathTreeNodeItem> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045094)

<a id="sym-1047571"></a>

## SBlueprintNamespaceEntry::OnIsNamespaceTreeItemSelectable

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 98 · prototype

```
UE_API bool SBlueprintNamespaceEntry::OnIsNamespaceTreeItemSelectable(TSharedPtr<FPathTreeNodeItem> Item) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045095)

<a id="sym-1047572"></a>

## SBlueprintNamespaceEntry::GetCurrentNamespaceText

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 99 · prototype

```
UE_API FText SBlueprintNamespaceEntry::GetCurrentNamespaceText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045096)

<a id="sym-1047573"></a>

## SBlueprintNamespaceEntry::PopulateNamespaceTree

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 101 · prototype

```
UE_API void SBlueprintNamespaceEntry::PopulateNamespaceTree()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045097)

<a id="sym-1047574"></a>

## SBlueprintNamespaceEntry::SelectNamespace

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 102 · prototype

```
UE_API void SBlueprintNamespaceEntry::SelectNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045099)

<a id="sym-1047575"></a>

## SBlueprintNamespaceEntry::ExpandAllTreeViewItems

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 103 · prototype

```
UE_API void SBlueprintNamespaceEntry::ExpandAllTreeViewItems(const TArray<TSharedPtr<FPathTreeNodeItem>> * NodeListPtr=nullptr)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045100)

<a id="sym-1047576"></a>

## SBlueprintNamespaceEntry::FindTreeViewNode

Source/Editor/Kismet/Public/SBlueprintNamespaceEntry.h, строка 104 · prototype

```
UE_API const TSharedPtr<FPathTreeNodeItem> * SBlueprintNamespaceEntry::FindTreeViewNode(const FString & NodePath,const TArray<TSharedPtr<FPathTreeNodeItem>> * NodeListPtr=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1047577"></a>

## SBlueprintRevisionMenu::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Public/SBlueprintRevisionMenu.h, строка 30 · function

```
SBlueprintRevisionMenu::SLATE_BEGIN_ARGS(SBlueprintRevisionMenu)
```

AST · строки 30–32

```
31 Инициализирует — : _bIncludeLocalRevision(false)
32 Пустое тело функции.
```

<a id="sym-1047578"></a>

## SBlueprintRevisionMenu::SLATE_ARGUMENT

Source/Editor/Kismet/Public/SBlueprintRevisionMenu.h, строка 33 · prototype

```
SBlueprintRevisionMenu::SLATE_ARGUMENT(bool,bIncludeLocalRevision)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1047579"></a>

## SBlueprintRevisionMenu::Construct

Source/Editor/Kismet/Public/SBlueprintRevisionMenu.h, строка 39 · prototype

```
UE_API void SBlueprintRevisionMenu::Construct(const FArguments & InArgs,UBlueprint const * Blueprint)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045166)

<a id="sym-1047580"></a>

## SBlueprintRevisionMenu::GetInProgressVisibility

Source/Editor/Kismet/Public/SBlueprintRevisionMenu.h, строка 43 · prototype

```
UE_API EVisibility SBlueprintRevisionMenu::GetInProgressVisibility() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045167)

Комментарий исходника

```
Delegate used to determine the visibility 'in progress' widgets
```

<a id="sym-1047581"></a>

## SBlueprintRevisionMenu::GetCancelButtonVisibility

Source/Editor/Kismet/Public/SBlueprintRevisionMenu.h, строка 45 · prototype

```
UE_API EVisibility SBlueprintRevisionMenu::GetCancelButtonVisibility() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045168)

Комментарий исходника

```
Delegate used to determine the visibility of the cancel button
```

<a id="sym-1047582"></a>

## SBlueprintRevisionMenu::OnCancelButtonClicked

Source/Editor/Kismet/Public/SBlueprintRevisionMenu.h, строка 48 · prototype

```
UE_API FReply SBlueprintRevisionMenu::OnCancelButtonClicked() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045169)

Комментарий исходника

```
Delegate used to cancel a source control operation in progress
```

<a id="sym-1047583"></a>

## SBlueprintRevisionMenu::OnSourceControlQueryComplete

Source/Editor/Kismet/Public/SBlueprintRevisionMenu.h, строка 50 · prototype

```
UE_API void SBlueprintRevisionMenu::OnSourceControlQueryComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045170)

Комментарий исходника

```
Callback for when the source control operation is complete
```

<a id="sym-1047584"></a>

## FSCSDiff::FSCSDiff

Source/Editor/Kismet/Public/SCSDiff.h, строка 24 · prototype

```
UE_API FSCSDiff::FSCSDiff(const class UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045211)

<a id="sym-1047585"></a>

## FSCSDiff::HighlightProperty

Source/Editor/Kismet/Public/SCSDiff.h, строка 26 · prototype

```
UE_API void FSCSDiff::HighlightProperty(FName VarName,FPropertySoftPath Property)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045213)

<a id="sym-1047586"></a>

## FSCSDiff::TreeWidget

Source/Editor/Kismet/Public/SCSDiff.h, строка 27 · prototype

```
UE_API TSharedRef<SWidget> FSCSDiff::TreeWidget()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045214)

<a id="sym-1047587"></a>

## FSCSDiff::GetDisplayedHierarchy

Source/Editor/Kismet/Public/SCSDiff.h, строка 29 · prototype

```
UE_API TArray<FSCSResolvedIdentifier> FSCSDiff::GetDisplayedHierarchy() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045216)

<a id="sym-1047588"></a>

## FSCSDiff::GetBlueprint

Source/Editor/Kismet/Public/SCSDiff.h, строка 31 · function

```
const UBlueprint * FSCSDiff::GetBlueprint() const
```

AST · строки 31–31

```
31 Возвращает Blueprint
```

<a id="sym-1047589"></a>

## FSCSDiff::OnSCSEditorUpdateSelectionFromNodes

Source/Editor/Kismet/Public/SCSDiff.h, строка 34 · prototype

```
UE_API void FSCSDiff::OnSCSEditorUpdateSelectionFromNodes(const TArray<TSharedPtr<FSubobjectEditorTreeNode>> & SelectedNodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1047590"></a>

## FSCSDiff::OnSCSEditorHighlightPropertyInDetailsView

Source/Editor/Kismet/Public/SCSDiff.h, строка 35 · prototype

```
UE_API void FSCSDiff::OnSCSEditorHighlightPropertyInDetailsView(const class FPropertyPath & InPropertyPath)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045218)

<a id="sym-1047591"></a>

## SDetailsDiff::DECLARE_DELEGATE_OneParam

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 44 · function

```
SDetailsDiff::DECLARE_DELEGATE_OneParam(FOnCustomizeDetailsWidget,const TSharedRef<IDetailsView> &)
```

Границы Ctags · строки 44–48

```
48 Пустое тело функции.
```

<a id="sym-1047592"></a>

## SDetailsDiff::SLATE_ARGUMENT

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 51 · prototype

```
SDetailsDiff::SLATE_ARGUMENT(const class UObject *,OldAsset)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1047593"></a>

## SDetailsDiff::~SDetailsDiff

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 68 · prototype

```
SDetailsDiff::~SDetailsDiff()
```

Реализация для этой записи пока не установлена.

<a id="sym-1047594"></a>

## SDetailsDiff::Tick

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 70 · prototype

```
void SDetailsDiff::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045308)

<a id="sym-1047595"></a>

## SDetailsDiff::OnDiffListSelectionChanged

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 73 · prototype

```
void SDetailsDiff::OnDiffListSelectionChanged(TSharedPtr<struct FDiffResultItem> TheDiff)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045324)

Комментарий исходника

```
Called when user clicks on an entry in the listview of differences
```

<a id="sym-1047596"></a>

## SDetailsDiff::DefaultEmptyPanel

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 76 · prototype

```
TSharedRef<SWidget> SDetailsDiff::DefaultEmptyPanel()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045312)

Комментарий исходника

```
Helper function for generating an empty widget
```

<a id="sym-1047597"></a>

## SDetailsDiff::CreateDiffWindow

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 79 · prototype

```
TSharedRef<SDetailsDiff> SDetailsDiff::CreateDiffWindow(FText WindowTitle,const UObject * OldObject,const UObject * NewObject,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045313)

Комментарий исходника

```
Helper function to create a window that holds a diff widget
```

<a id="sym-1047598"></a>

## SDetailsDiff::CreateDiffWindow

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 82 · prototype

```
TSharedRef<SDetailsDiff> SDetailsDiff::CreateDiffWindow(const UObject * OldObject,const UObject * NewObject,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045315)

Комментарий исходника

```
Helper function to create a window that holds a diff widget (default window title)
```

<a id="sym-1047599"></a>

## SDetailsDiff::SetOutputObject

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 85 · prototype

```
void SDetailsDiff::SetOutputObject(UObject * OutputObject)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045316)

Комментарий исходника

```
Enables actions like "Choose Left" and "Choose Right" which will modify the OutputObject
```

<a id="sym-1047600"></a>

## SDetailsDiff::GetOutputObject

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 88 · prototype

```
UObject * SDetailsDiff::GetOutputObject() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045317)

Комментарий исходника

```
Return a serialized buffer of change requests made by the user
```

<a id="sym-1047601"></a>

## SDetailsDiff::IsOutputEnabled

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 91 · prototype

```
bool SDetailsDiff::IsOutputEnabled() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045318)

Комментарий исходника

```
Returns whether SetOutputObject was called with a valid object
```

<a id="sym-1047602"></a>

## SDetailsDiff::ReportMergeConflicts

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 93 · prototype

```
void SDetailsDiff::ReportMergeConflicts(const TMap<FString,TMap<FPropertySoftPath,ETreeDiffResult>> & Conflicts)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045319)

<a id="sym-1047603"></a>

## SDetailsDiff::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 95 · prototype

```
SDetailsDiff::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWindowClosedEvent,TSharedRef<SDetailsDiff>)
```

Явное объявление · строки 95–95

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWindowClosedEvent,TSharedRef<SDetailsDiff>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1047604"></a>

## SDetailsDiff::NextDiff

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 99 · prototype

```
void SDetailsDiff::NextDiff()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045320)

Комментарий исходника

```
Called when user clicks button to go to next difference
```

<a id="sym-1047605"></a>

## SDetailsDiff::PrevDiff

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 102 · prototype

```
void SDetailsDiff::PrevDiff()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045321)

Комментарий исходника

```
Called when user clicks button to go to prev difference
```

<a id="sym-1047606"></a>

## SDetailsDiff::HasNextDiff

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 105 · prototype

```
bool SDetailsDiff::HasNextDiff() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045322)

Комментарий исходника

```
Called to determine whether we have a list of differences to cycle through
```

<a id="sym-1047607"></a>

## SDetailsDiff::HasPrevDiff

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 106 · prototype

```
bool SDetailsDiff::HasPrevDiff() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045323)

<a id="sym-1047608"></a>

## SDetailsDiff::GenerateDifferencesList

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 109 · prototype

```
void SDetailsDiff::GenerateDifferencesList()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045325)

Комментарий исходника

```
Function used to generate the list of differences and the widgets needed to calculate that list
```

<a id="sym-1047609"></a>

## SDetailsDiff::OnCloseAssetEditor

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 112 · prototype

```
void SDetailsDiff::OnCloseAssetEditor(UObject * Asset,EAssetEditorCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045309)

Комментарий исходника

```
Called when editor may need to be closed
```

<a id="sym-1047610"></a>

## SDetailsDiff::OnObjectReplaced

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 114 · prototype

```
void SDetailsDiff::OnObjectReplaced(const FCoreUObjectDelegates::FReplacementObjectMap & Replacements)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045310)

<a id="sym-1047611"></a>

## SDetailsDiff::FDiffControl::FDiffControl

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 118 · function

```
SDetailsDiff::FDiffControl::FDiffControl()
```

AST · строки 118–122

```
119 Инициализирует — : Widget() , DiffControl(nullptr)
121 Пустое тело функции.
```

<a id="sym-1047612"></a>

## SDetailsDiff::GenerateDetailsPanel

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 128 · prototype

```
FDiffControl SDetailsDiff::GenerateDetailsPanel(const TFunction<const UObject * (const UObject *)> & Redirector=nullptr)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045327)

<a id="sym-1047613"></a>

## SDetailsDiff::GenerateRevisionInfoWidgetForPanel

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 130 · prototype

```
TSharedRef<SBox> SDetailsDiff::GenerateRevisionInfoWidgetForPanel(TSharedPtr<SWidget> & OutGeneratedWidget,const FText & InRevisionText) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045330)

<a id="sym-1047614"></a>

## SDetailsDiff::SetCurrentMode

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 133 · prototype

```
void SDetailsDiff::SetCurrentMode(FName NewMode)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045331)

Комментарий исходника

```
Accessor and event handler for toggling between diff view modes (defaults, components, graph view, interface, macro):
```

<a id="sym-1047615"></a>

## SDetailsDiff::RefreshCurrentModePanel

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 134 · prototype

```
void SDetailsDiff::RefreshCurrentModePanel()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045332)

<a id="sym-1047616"></a>

## SDetailsDiff::GetCurrentMode

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 135 · function

```
FName SDetailsDiff::GetCurrentMode() const
```

AST · строки 135–135

```
135 Возвращает CurrentMode
```

<a id="sym-1047617"></a>

## SDetailsDiff::OnModeChanged

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 136 · prototype

```
void SDetailsDiff::OnModeChanged(const FName & InNewViewMode) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045334)

<a id="sym-1047618"></a>

## SDetailsDiff::UpdateTopSectionVisibility

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 138 · prototype

```
void SDetailsDiff::UpdateTopSectionVisibility(const FName & InNewViewMode) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045333)

<a id="sym-1047619"></a>

## SDetailsDiff::DECLARE_MULTICAST_DELEGATE

Source/Editor/Kismet/Public/SDetailsDiff.h, строка 149 · prototype

```
SDetailsDiff::DECLARE_MULTICAST_DELEGATE(FOnSetOutputObjectEvent)
```

Явное объявление · строки 149–149

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSetOutputObjectEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1047620"></a>

## SFilterableObjectList::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 43 · function

```
SFilterableObjectList::SLATE_BEGIN_ARGS(SFilterableObjectList)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1047621"></a>

## SFilterableObjectList::Construct

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 46 · prototype

```
UE_API void SFilterableObjectList::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045366)

<a id="sym-1047622"></a>

## SFilterableObjectList::InternalConstruct

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 48 · prototype

```
UE_API void SFilterableObjectList::InternalConstruct()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045367)

<a id="sym-1047623"></a>

## SFilterableObjectList::RebuildObjectList

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 52 · prototype

```
UE_API void SFilterableObjectList::RebuildObjectList()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045370)

Комментарий исходника

```
Interface for derived classes to implement
```

<a id="sym-1047624"></a>

## SFilterableObjectList::GetSearchableText

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 53 · prototype

```
UE_API FString SFilterableObjectList::GetSearchableText(UObject * Object)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045363)

<a id="sym-1047625"></a>

## SFilterableObjectList::FListRow::FListRow

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 58 · function

```
SFilterableObjectList::FListRow::FListRow(const TSharedRef<SWidget> & InWidget,const FOnDragDetected & OnDragDetected)
```

AST · строки 58–62

```
59 Инициализирует — : Widget(InWidget) , OnDragDetected_Handler( OnDragDetected )
61 Пустое тело функции.
```

<a id="sym-1047626"></a>

## SFilterableObjectList::GenerateRowForObject

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 71 · prototype

```
UE_API FListRow SFilterableObjectList::GenerateRowForObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045368)

Комментарий исходника

```
Make a table row for the list of filterable widgets
```

<a id="sym-1047627"></a>

## SFilterableObjectList::RefilterObjectList

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 76 · prototype

```
UE_API void SFilterableObjectList::RefilterObjectList()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045371)

<a id="sym-1047628"></a>

## SFilterableObjectList::OnGenerateTableRow

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 78 · prototype

```
UE_API TSharedRef<ITableRow> SFilterableObjectList::OnGenerateTableRow(UObject * InData,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045369)

<a id="sym-1047629"></a>

## SFilterableObjectList::OnRefreshButtonClicked

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 80 · prototype

```
UE_API FReply SFilterableObjectList::OnRefreshButtonClicked()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045360)

<a id="sym-1047630"></a>

## SFilterableObjectList::OnFilterTextChanged

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 82 · prototype

```
UE_API void SFilterableObjectList::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045359)

<a id="sym-1047631"></a>

## SFilterableObjectList::GetFilterStatusVisibility

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 84 · prototype

```
UE_API EVisibility SFilterableObjectList::GetFilterStatusVisibility() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045361)

<a id="sym-1047632"></a>

## SFilterableObjectList::GetFilterStatusText

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 85 · prototype

```
UE_API FText SFilterableObjectList::GetFilterStatusText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045362)

<a id="sym-1047633"></a>

## SFilterableObjectList::IsFilterActive

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 87 · prototype

```
UE_API bool SFilterableObjectList::IsFilterActive() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045364)

<a id="sym-1047634"></a>

## SFilterableObjectList::ReapplyFilter

Source/Editor/Kismet/Public/SFilterableObjectList.h, строка 88 · prototype

```
UE_API void SFilterableObjectList::ReapplyFilter()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045365)

<a id="sym-1047635"></a>

## FFixupSelfContextItem::FFixupSelfContextItem

Source/Editor/Kismet/Public/SFixupSelfContextDlg.h, строка 43 · function

```
FFixupSelfContextItem::FFixupSelfContextItem(FName Function)
```

AST · строки 43–43

```
43 Инициализирует — : FuncName(Function)
43 Пустое тело функции.
```

<a id="sym-1047636"></a>

## FFixupSelfContextItem::CreateWidget

Source/Editor/Kismet/Public/SFixupSelfContextDlg.h, строка 46 · prototype

```
TSharedRef<SWidget> FFixupSelfContextItem::CreateWidget(TArray<TSharedPtr<FString>> & InFixupOptions)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045372)

Комментарий исходника

```
Callback to create a widget for the Item
```

<a id="sym-1047637"></a>

## SFixupSelfContextDialog::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Public/SFixupSelfContextDlg.h, строка 64 · function

```
SFixupSelfContextDialog::SLATE_BEGIN_ARGS(SFixupSelfContextDialog)
```

AST · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-1047638"></a>

## SFixupSelfContextDialog::SLATE_END_ARGS

Source/Editor/Kismet/Public/SFixupSelfContextDlg.h, строка 66 · prototype

```
SFixupSelfContextDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1047639"></a>

## SFixupSelfContextDialog::CreateModal

Source/Editor/Kismet/Public/SFixupSelfContextDlg.h, строка 79 · prototype

```
bool SFixupSelfContextDialog::CreateModal(const TArray<UK2Node_CallFunction * > & NodesToFixup,UBlueprint * InFromBP,const FBlueprintEditor * BlueprintEditorPtr,bool bOtherPastedNodes)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045374)

Комментарий исходника

```
Creates a Confirmation Modal, this function will not return until the Dialog is closed

@param NodesToFixup Array of unresolved function nodes
@param InFromBP	The blueprint that the function was copied from
@param BlueprintEditorPtr the BlueprintEditor this modal was created by
@param bOtherPastedNodes Whether other nodes were involved in this paste operation
@returns True if the user confirmed the operation, False if it was canceled
```

<a id="sym-1047640"></a>

## SFixupSelfContextDialog::OnGenerateRow

Source/Editor/Kismet/Public/SFixupSelfContextDlg.h, строка 83 · prototype

```
TSharedRef<ITableRow> SFixupSelfContextDialog::OnGenerateRow(FListViewItem Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045375)

Комментарий исходника

```
Generates a row for a List Item
```

<a id="sym-1047641"></a>

## SFixupSelfContextDialog::GetNoneWarningVisibility

Source/Editor/Kismet/Public/SFixupSelfContextDlg.h, строка 86 · prototype

```
EVisibility SFixupSelfContextDialog::GetNoneWarningVisibility() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045376)

Комментарий исходника

```
Visibility callback for "Nothing pasted" warning
```

<a id="sym-1047642"></a>

## SFixupSelfContextDialog::CloseWindow

Source/Editor/Kismet/Public/SFixupSelfContextDlg.h, строка 89 · prototype

```
FReply SFixupSelfContextDialog::CloseWindow(bool bConfirmed)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045377)

Комментарий исходника

```
Closes the window
```

<a id="sym-1047643"></a>

## SFixupSelfContextDialog::CreateMissingFunctions

Source/Editor/Kismet/Public/SFixupSelfContextDlg.h, строка 97 · prototype

```
void SFixupSelfContextDialog::CreateMissingFunctions(FListViewItem FuncToFix)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045378)

Комментарий исходника

```
Creates the missing function or event in the blueprint we are copying to. If the FuncToFix came from
a custom event, then create a matching one here. 

@param FuncToFix		The function that needs to be created that was on the old BP, but not this one
```

<a id="sym-1047644"></a>

## SKismetInspector::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Public/SKismetInspector.h, строка 50 · function

```
SKismetInspector::SLATE_BEGIN_ARGS(SKismetInspector)
```

AST · строки 50–58

```
51 Инициализирует — : _ShowPublicViewControl(false) , _HideNameArea(true) , _SetNotifyHook(true) , _ShowTitleArea(false) , _ShowLocalVariables(false) , _ScrollbarAlignment(HAlign_Right) , _ShowSectionSelector(false)
58 Пустое тело функции.
```

<a id="sym-1047645"></a>

## SKismetInspector::SLATE_ARGUMENT

Source/Editor/Kismet/Public/SKismetInspector.h, строка 60 · prototype

```
SKismetInspector::SLATE_ARGUMENT(TWeakPtr<FBlueprintEditor>,Kismet2)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1047646"></a>

## SKismetInspector::FShowDetailsOptions::FShowDetailsOptions

Source/Editor/Kismet/Public/SKismetInspector.h, строка 85 · function

```
SKismetInspector::FShowDetailsOptions::FShowDetailsOptions()
```

AST · строки 85–90

```
86 Инициализирует — :ForcedTitle() ,bForceRefresh(false) ,bShowComponents(true) ,bHideFilterArea(false)
90 Пустое тело функции.
```

<a id="sym-1047647"></a>

## SKismetInspector::FShowDetailsOptions::FShowDetailsOptions

Source/Editor/Kismet/Public/SKismetInspector.h, строка 92 · function

```
SKismetInspector::FShowDetailsOptions::FShowDetailsOptions(const FText & InForcedTitle,bool bInForceRefresh=false)
```

AST · строки 92–97

```
93 Инициализирует — :ForcedTitle(InForcedTitle) ,bForceRefresh(bInForceRefresh) ,bShowComponents(true) ,bHideFilterArea(false)
97 Пустое тело функции.
```

<a id="sym-1047648"></a>

## SKismetInspector::Tick

Source/Editor/Kismet/Public/SKismetInspector.h, строка 101 · prototype

```
UE_API void SKismetInspector::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045432)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1047649"></a>

## SKismetInspector::ShowDetailsForSingleObject

Source/Editor/Kismet/Public/SKismetInspector.h, строка 105 · prototype

```
UE_API void SKismetInspector::ShowDetailsForSingleObject(UObject * Object,const FShowDetailsOptions & Options=FShowDetailsOptions ())
```

[Разбор связанной реализации](symbols-1046.md#sym-1045446)

Комментарий исходника

```
Update the inspector window to show information on the supplied object
```

<a id="sym-1047650"></a>

## SKismetInspector::ShowDetailsForObjects

Source/Editor/Kismet/Public/SKismetInspector.h, строка 108 · prototype

```
UE_API void SKismetInspector::ShowDetailsForObjects(const TArray<UObject * > & PropertyObjects,const FShowDetailsOptions & Options=FShowDetailsOptions ())
```

[Разбор связанной реализации](symbols-1046.md#sym-1045447)

Комментарий исходника

```
Update the inspector window to show information on the supplied objects
```

<a id="sym-1047651"></a>

## SKismetInspector::ShowSingleStruct

Source/Editor/Kismet/Public/SKismetInspector.h, строка 111 · prototype

```
UE_API void SKismetInspector::ShowSingleStruct(TSharedPtr<FStructOnScope> InStructToDisplay)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045448)

Комментарий исходника

```
Update the inspector window to show single struct. This invalidates ShowDetailsForObjects
```

<a id="sym-1047652"></a>

## SKismetInspector::IsPropertyVisible

Source/Editor/Kismet/Public/SKismetInspector.h, строка 114 · prototype

```
UE_API bool SKismetInspector::IsPropertyVisible(const struct FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045454)

Комментарий исходника

```
Used to control visibility of a property in the property window
```

<a id="sym-1047653"></a>

## SKismetInspector::EnableComponentDetailsCustomization

Source/Editor/Kismet/Public/SKismetInspector.h, строка 117 · prototype

```
UE_API void SKismetInspector::EnableComponentDetailsCustomization(bool bEnable)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045443)

Комментарий исходника

```
Turns on or off details customization for components
```

<a id="sym-1047654"></a>

## SKismetInspector::GetPropertyView

Source/Editor/Kismet/Public/SKismetInspector.h, строка 119 · function

```
TSharedPtr<class IDetailsView> SKismetInspector::GetPropertyView() const
```

AST · строки 119–119

```
119 Возвращает PropertyView
```

<a id="sym-1047655"></a>

## SKismetInspector::SetOwnerTab

Source/Editor/Kismet/Public/SKismetInspector.h, строка 121 · prototype

```
UE_API void SKismetInspector::SetOwnerTab(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045435)

<a id="sym-1047656"></a>

## SKismetInspector::GetOwnerTab

Source/Editor/Kismet/Public/SKismetInspector.h, строка 122 · prototype

```
UE_API TSharedPtr<SDockTab> SKismetInspector::GetOwnerTab() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045436)

<a id="sym-1047657"></a>

## SKismetInspector::IsSelected

Source/Editor/Kismet/Public/SKismetInspector.h, строка 125 · prototype

```
UE_API bool SKismetInspector::IsSelected(UObject * Object) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045437)

Комментарий исходника

```
@return true if the object is in the selection set.
```

<a id="sym-1047658"></a>

## SKismetInspector::GetSelectedObjects

Source/Editor/Kismet/Public/SKismetInspector.h, строка 128 · prototype

```
UE_API const TArray<TWeakObjectPtr<UObject>> & SKismetInspector::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045438)

Комментарий исходника

```
returns the list of selected objects
```

<a id="sym-1047659"></a>

## SKismetInspector::AddReferencedObjects

Source/Editor/Kismet/Public/SKismetInspector.h, строка 130 · prototype

```
UE_API void SKismetInspector::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045439)

<a id="sym-1047660"></a>

## SKismetInspector::GetReferencerName

Source/Editor/Kismet/Public/SKismetInspector.h, строка 131 · prototype

```
UE_API FString SKismetInspector::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045440)

<a id="sym-1047661"></a>

## SKismetInspector::UpdateFromObjects

Source/Editor/Kismet/Public/SKismetInspector.h, строка 135 · prototype

```
UE_API void SKismetInspector::UpdateFromObjects(const TArray<UObject * > & PropertyObjects,struct FKismetSelectionInfo & SelectionInfo,const FShowDetailsOptions & Options)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045451)

Комментарий исходника

```
Update the inspector window to show information on the supplied objects
```

<a id="sym-1047662"></a>

## SKismetInspector::AddPropertiesRecursive

Source/Editor/Kismet/Public/SKismetInspector.h, строка 138 · prototype

```
UE_API void SKismetInspector::AddPropertiesRecursive(FProperty * Property)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045449)

Комментарий исходника

```
Add this property and all its child properties to SelectedObjectProperties
```

<a id="sym-1047663"></a>

## SKismetInspector::UpdateFromSingleStruct

Source/Editor/Kismet/Public/SKismetInspector.h, строка 204 · prototype

```
UE_API void SKismetInspector::UpdateFromSingleStruct(const TSharedPtr<FStructOnScope> & InStructToDisplay)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045450)

Комментарий исходника

```
Update the inspector window to show information on the single struct
```

<a id="sym-1047664"></a>

## SKismetInspector::IsStructViewPropertyReadOnly

Source/Editor/Kismet/Public/SKismetInspector.h, строка 207 · prototype

```
UE_API bool SKismetInspector::IsStructViewPropertyReadOnly(const struct FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045452)

Комментарий исходника

```
Is struct view property read only
```

<a id="sym-1047665"></a>

## SKismetInspector::SetPropertyWindowContents

Source/Editor/Kismet/Public/SKismetInspector.h, строка 211 · prototype

```
UE_API void SKismetInspector::SetPropertyWindowContents(TArray<UObject * > Objects)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045456)

Комментарий исходника

```
Show properties of the selected object
```

<a id="sym-1047666"></a>

## SKismetInspector::GetPropertyViewVisibility

Source/Editor/Kismet/Public/SKismetInspector.h, строка 214 · prototype

```
UE_API EVisibility SKismetInspector::GetPropertyViewVisibility() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045457)

Комментарий исходника

```
Returns whether the property view be visible
```

<a id="sym-1047667"></a>

## SKismetInspector::IsPropertyEditingEnabled

Source/Editor/Kismet/Public/SKismetInspector.h, строка 217 · prototype

```
UE_API bool SKismetInspector::IsPropertyEditingEnabled() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045458)

Комментарий исходника

```
Returns whether the properties in the view should be editable
```

<a id="sym-1047668"></a>

## SKismetInspector::GetInheritedBlueprintComponentWarningVisibility

Source/Editor/Kismet/Public/SKismetInspector.h, строка 220 · prototype

```
UE_API EVisibility SKismetInspector::GetInheritedBlueprintComponentWarningVisibility() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045459)

Комментарий исходника

```
Returns whether the warning about an inherited component not being editable should be visible
```

<a id="sym-1047669"></a>

## SKismetInspector::OnInheritedBlueprintComponentWarningHyperlinkClicked

Source/Editor/Kismet/Public/SKismetInspector.h, строка 223 · prototype

```
UE_API void SKismetInspector::OnInheritedBlueprintComponentWarningHyperlinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045460)

Комментарий исходника

```
Opens the parent blueprint when the hyperlink in the warning is clicked
```

<a id="sym-1047670"></a>

## SKismetInspector::MakeContextualEditingWidget

Source/Editor/Kismet/Public/SKismetInspector.h, строка 229 · prototype

```
UE_API TSharedRef<SWidget> SKismetInspector::MakeContextualEditingWidget(struct FKismetSelectionInfo & SelectionInfo,const FShowDetailsOptions & Options)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045433)

Комментарий исходника

```
Generates a widget that is used to edit the specified object array contextually.  This widget
will be displayed along with a property view in the level editor
```

<a id="sym-1047671"></a>

## SKismetInspector::GetContextualEditingWidgetTitle

Source/Editor/Kismet/Public/SKismetInspector.h, строка 234 · prototype

```
UE_API FText SKismetInspector::GetContextualEditingWidgetTitle() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045441)

Комментарий исходника

```
Generates the text for the title in the contextual editing widget
```

<a id="sym-1047672"></a>

## SKismetInspector::GetPublicViewCheckboxState

Source/Editor/Kismet/Public/SKismetInspector.h, строка 236 · prototype

```
UE_API ECheckBoxState SKismetInspector::GetPublicViewCheckboxState() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045461)

<a id="sym-1047673"></a>

## SKismetInspector::SetPublicViewCheckboxState

Source/Editor/Kismet/Public/SKismetInspector.h, строка 237 · prototype

```
UE_API void SKismetInspector::SetPublicViewCheckboxState(ECheckBoxState InIsChecked)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045462)

<a id="sym-1047674"></a>

## SKismetInspector::IsAnyParentOrContainerSelected

Source/Editor/Kismet/Public/SKismetInspector.h, строка 239 · prototype

```
UE_API bool SKismetInspector::IsAnyParentOrContainerSelected(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045453)

<a id="sym-1047675"></a>

## SKismetInspector::OnFinishedChangingProperties

Source/Editor/Kismet/Public/SKismetInspector.h, строка 242 · prototype

```
UE_API void SKismetInspector::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045463)

Комментарий исходника

```
Callback invoked after a value change on the selected object(s)
```

<a id="sym-1047676"></a>

## SKismetInspector::ImportNamespacesForPropertyValue

Source/Editor/Kismet/Public/SKismetInspector.h, строка 245 · prototype

```
UE_API void SKismetInspector::ImportNamespacesForPropertyValue(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045464)

Комментарий исходника

```
Auto-import any namespaces associated with a property's value into the current editor context
```

<a id="sym-1047677"></a>

## FMyBlueprintCommands::FMyBlueprintCommands

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 62 · function

```
FMyBlueprintCommands::FMyBlueprintCommands()
```

AST · строки 62–65

```
63 Инициализирует — : TCommands<FMyBlueprintCommands>(TEXT("MyBlueprint"), NSLOCTEXT("Contexts", "My Blueprint", "My Blueprint"), NAME_None, FAppStyle::GetAppStyleSetName())
64 Пустое тело функции.
```

<a id="sym-1047678"></a>

## FMyBlueprintCommands::RegisterCommands

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 84 · prototype

```
void FMyBlueprintCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045465)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1047679"></a>

## SMyBlueprint::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 90 · function

```
SMyBlueprint::SLATE_BEGIN_ARGS(SMyBlueprint)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1047680"></a>

## SMyBlueprint::SLATE_END_ARGS

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 91 · prototype

```
SMyBlueprint::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1047681"></a>

## SMyBlueprint::~SMyBlueprint

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 94 · prototype

```
UE_API SMyBlueprint::~SMyBlueprint()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045477)

<a id="sym-1047682"></a>

## SMyBlueprint::SetInspector

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 96 · function

```
void SMyBlueprint::SetInspector(TSharedPtr<SKismetInspector> InInspector)
```

Выполняет присваивание Inspector из InInspector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в Inspector значение InInspector
```

<a id="sym-1047683"></a>

## SMyBlueprint::Tick

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 99 · prototype

```
UE_API void SMyBlueprint::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045478)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1047684"></a>

## SMyBlueprint::OnKeyDown

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 100 · prototype

```
UE_API FReply SMyBlueprint::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045479)

<a id="sym-1047685"></a>

## SMyBlueprint::ResetLastPinType

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 103 · prototype

```
UE_API void SMyBlueprint::ResetLastPinType()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045596)

Комментарий исходника

```
Reset the last pin type settings to default.
```

<a id="sym-1047686"></a>

## SMyBlueprint::Refresh

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 106 · prototype

```
UE_API void SMyBlueprint::Refresh()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045491)

Комментарий исходника

```
Refreshes the graph action menu
```

<a id="sym-1047687"></a>

## SMyBlueprint::SetFocusedGraph

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 107 · function

```
void SMyBlueprint::SetFocusedGraph(UEdGraph * InEdGraph)
```

Выполняет присваивание EdGraph из InEdGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в EdGraph значение InEdGraph
```

<a id="sym-1047688"></a>

## SMyBlueprint::SelectionAsGraph

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 110 · prototype

```
UE_API FEdGraphSchemaAction_K2Graph * SMyBlueprint::SelectionAsGraph() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045525)

Комментарий исходника

```
Accessor for getting the current selection as a K2 graph
```

<a id="sym-1047689"></a>

## SMyBlueprint::SelectionAsEnum

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 113 · prototype

```
UE_API FEdGraphSchemaAction_K2Enum * SMyBlueprint::SelectionAsEnum() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045523)

Комментарий исходника

```
Accessor for getting the current selection as a K2 enum
```

<a id="sym-1047690"></a>

## SMyBlueprint::SelectionAsStruct

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 116 · prototype

```
UE_API FEdGraphSchemaAction_K2Struct * SMyBlueprint::SelectionAsStruct() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045524)

Комментарий исходника

```
Accessor for getting the current selection as a K2 enum
```

<a id="sym-1047691"></a>

## SMyBlueprint::SelectionAsVar

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 119 · prototype

```
UE_API FEdGraphSchemaAction_K2Var * SMyBlueprint::SelectionAsVar() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045526)

Комментарий исходника

```
Accessor for getting the current selection as a K2 var
```

<a id="sym-1047692"></a>

## SMyBlueprint::SelectionAsDelegate

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 122 · prototype

```
UE_API FEdGraphSchemaAction_K2Delegate * SMyBlueprint::SelectionAsDelegate() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045529)

Комментарий исходника

```
Accessor for getting the current selection as a K2 delegate
```

<a id="sym-1047693"></a>

## SMyBlueprint::SelectionAsEvent

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 125 · prototype

```
UE_API FEdGraphSchemaAction_K2Event * SMyBlueprint::SelectionAsEvent() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045530)

Комментарий исходника

```
Accessor for getting the current selection as a K2 event
```

<a id="sym-1047694"></a>

## SMyBlueprint::SelectionAsInputAction

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 128 · prototype

```
UE_API FEdGraphSchemaAction_K2InputAction * SMyBlueprint::SelectionAsInputAction() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045531)

Комментарий исходника

```
Accessor for getting the current selection as a K2 Input Action
```

<a id="sym-1047695"></a>

## SMyBlueprint::SelectionAsLocalVar

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 131 · prototype

```
UE_API FEdGraphSchemaAction_K2LocalVar * SMyBlueprint::SelectionAsLocalVar() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045527)

Комментарий исходника

```
Accessor for getting the current selection as a K2 local var
```

<a id="sym-1047696"></a>

## SMyBlueprint::SelectionAsBlueprintVariable

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 134 · prototype

```
UE_API FEdGraphSchemaAction_BlueprintVariableBase * SMyBlueprint::SelectionAsBlueprintVariable() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045528)

Комментарий исходника

```
Accessor for getting the current selection as a K2 blueprint base variable
```

<a id="sym-1047697"></a>

## SMyBlueprint::SelectionIsCategory

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 137 · prototype

```
UE_API bool SMyBlueprint::SelectionIsCategory() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045532)

Комментарий исходника

```
Accessor for determining if the current selection is a category
```

<a id="sym-1047698"></a>

## SMyBlueprint::EnsureLastPinTypeValid

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 139 · prototype

```
UE_API void SMyBlueprint::EnsureLastPinTypeValid()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045595)

<a id="sym-1047699"></a>

## SMyBlueprint::GetLastPinTypeUsed

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 142 · function

```
FEdGraphPinType & SMyBlueprint::GetLastPinTypeUsed()
```

Границы Ctags · строки 142–142

```
142 Вызывает EnsureLastPinTypeValid()
142 Возвращает LastPinType
```

<a id="sym-1047700"></a>

## SMyBlueprint::GetLastFunctionPinTypeUsed

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 143 · function

```
FEdGraphPinType & SMyBlueprint::GetLastFunctionPinTypeUsed()
```

Границы Ctags · строки 143–143

```
143 Вызывает EnsureLastPinTypeValid()
143 Возвращает LastFunctionPinType
```

<a id="sym-1047701"></a>

## SMyBlueprint::GetBlueprintObj

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 146 · function

```
UBlueprint * SMyBlueprint::GetBlueprintObj() const
```

AST · строки 146–146

```
146 Возвращает Blueprint
```

<a id="sym-1047702"></a>

## SMyBlueprint::ShowUserVarsOnly

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 149 · function

```
bool SMyBlueprint::ShowUserVarsOnly() const
```

AST · строки 149–149

```
149 Возвращает !IsShowingInheritedVariables()
```

<a id="sym-1047703"></a>

## SMyBlueprint::GetBlueprintEditor

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 152 · function

```
TWeakPtr<FBlueprintEditor> SMyBlueprint::GetBlueprintEditor()
```

AST · строки 152–152

```
152 Возвращает BlueprintEditorPtr
```

<a id="sym-1047704"></a>

## SMyBlueprint::GetSelectedItemsForContextMenu

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 158 · prototype

```
UE_API void SMyBlueprint::GetSelectedItemsForContextMenu(TArray<FComponentEventConstructionData> & OutSelectedItems) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045535)

Комментарий исходника

```
Fills the supplied array with the currently selected objects
@param OutSelectedItems The array to fill.
```

<a id="sym-1047705"></a>

## SMyBlueprint::OnResetItemFilter

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 161 · prototype

```
UE_API void SMyBlueprint::OnResetItemFilter()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045594)

Комментарий исходника

```
Called to reset the search filter
```

<a id="sym-1047706"></a>

## SMyBlueprint::SelectItemByName

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 164 · prototype

```
UE_API void SMyBlueprint::SelectItemByName(const FName & ItemName,ESelectInfo::Type SelectInfo=ESelectInfo::Direct,int32 SectionId=INDEX_NONE,bool bIsCategory=false)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045603)

Комментарий исходника

```
Selects an item by name in either the main graph action menu or the local one
```

<a id="sym-1047707"></a>

## SMyBlueprint::ClearGraphActionMenuSelection

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 167 · prototype

```
UE_API void SMyBlueprint::ClearGraphActionMenuSelection()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045604)

Комментарий исходника

```
Clears the selection in the graph action menus
```

<a id="sym-1047708"></a>

## SMyBlueprint::OnRequestRenameOnActionNode

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 170 · prototype

```
UE_API void SMyBlueprint::OnRequestRenameOnActionNode()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045601)

Комментарий исходника

```
Initiates a rename on the selected action node, if possible
```

<a id="sym-1047709"></a>

## SMyBlueprint::ExpandCategory

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 173 · prototype

```
UE_API void SMyBlueprint::ExpandCategory(const FText & CategoryName)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045605)

Комментарий исходника

```
Expands any category with the associated name
```

<a id="sym-1047710"></a>

## SMyBlueprint::MoveCategoryBeforeCategory

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 176 · prototype

```
UE_API bool SMyBlueprint::MoveCategoryBeforeCategory(const FText & CategoryToMove,const FText & TargetCategory)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045606)

Комментарий исходника

```
Move the category before the target category
```

<a id="sym-1047711"></a>

## SMyBlueprint::OnPasteGeneric

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 179 · prototype

```
UE_API void SMyBlueprint::OnPasteGeneric()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045583)

Комментарий исходника

```
Callbacks for Paste Commands
```

<a id="sym-1047712"></a>

## SMyBlueprint::CanPasteGeneric

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 180 · prototype

```
UE_API bool SMyBlueprint::CanPasteGeneric()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045584)

<a id="sym-1047713"></a>

## SMyBlueprint::OnCreateWidgetForAction

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 183 · prototype

```
UE_API TSharedRef<SWidget> SMyBlueprint::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045492)

Комментарий исходника

```
Creates widgets for the graph schema actions
```

<a id="sym-1047714"></a>

## SMyBlueprint::CollectAllActions

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 186 · prototype

```
UE_API void SMyBlueprint::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045498)

Комментарий исходника

```
Callback used to populate all actions list in SGraphActionMenu
```

<a id="sym-1047715"></a>

## SMyBlueprint::CollectStaticSections

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 187 · prototype

```
UE_API void SMyBlueprint::CollectStaticSections(TArray<int32> & StaticSectionIDs)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045500)

<a id="sym-1047716"></a>

## SMyBlueprint::AddEventForFunctionGraph

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 188 · prototype

```
UE_API void SMyBlueprint::AddEventForFunctionGraph(UEdGraph * EdGraph,int32 const SectionId,FGraphActionSort & SortList,const FText & ParentCategory=FText::GetEmpty (),bool bAddChildGraphs=true) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045497)

<a id="sym-1047717"></a>

## SMyBlueprint::GetChildGraphs

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 189 · prototype

```
UE_API void SMyBlueprint::GetChildGraphs(UEdGraph * EdGraph,int32 const SectionId,FGraphActionSort & SortList,const FText & ParentCategory=FText::GetEmpty ()) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045493)

<a id="sym-1047718"></a>

## SMyBlueprint::GetChildEvents

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 190 · prototype

```
UE_API void SMyBlueprint::GetChildEvents(UEdGraph const * EdGraph,int32 const SectionId,FGraphActionSort & SortList,const FText & ParentCategory=FText::GetEmpty (),bool bInAddChildGraphs=true) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045494)

<a id="sym-1047719"></a>

## SMyBlueprint::GetLocalVariables

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 191 · prototype

```
UE_API void SMyBlueprint::GetLocalVariables(FGraphActionSort & SortList) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045495)

<a id="sym-1047720"></a>

## SMyBlueprint::GetLocalActionsListVisibility

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 194 · prototype

```
UE_API EVisibility SMyBlueprint::GetLocalActionsListVisibility() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045496)

Комментарий исходника

```
Handles the visibility of the local action list
```

<a id="sym-1047721"></a>

## SMyBlueprint::OnActionDragged

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 197 · prototype

```
UE_API FReply SMyBlueprint::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045513)

Комментарий исходника

```
Callbacks for the graph action menu
```

<a id="sym-1047722"></a>

## SMyBlueprint::OnCategoryDragged

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 198 · prototype

```
UE_API FReply SMyBlueprint::OnCategoryDragged(const FText & InCategory,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045516)

<a id="sym-1047723"></a>

## SMyBlueprint::OnActionSelected

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 199 · prototype

```
UE_API void SMyBlueprint::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045518)

<a id="sym-1047724"></a>

## SMyBlueprint::OnActionSelectedHelper

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 200 · prototype

```
UE_API void SMyBlueprint::OnActionSelectedHelper(TSharedPtr<FEdGraphSchemaAction> InAction,TWeakPtr<FBlueprintEditor> InBlueprintEditor,UBlueprint * Blueprint,TSharedRef<SKismetInspector> Inspector)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045519)

<a id="sym-1047725"></a>

## SMyBlueprint::OnGlobalActionSelected

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 201 · prototype

```
UE_API void SMyBlueprint::OnGlobalActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045517)

<a id="sym-1047726"></a>

## SMyBlueprint::OnActionDoubleClicked

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 202 · prototype

```
UE_API void SMyBlueprint::OnActionDoubleClicked(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045520)

<a id="sym-1047727"></a>

## SMyBlueprint::ExecuteAction

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 203 · prototype

```
UE_API void SMyBlueprint::ExecuteAction(TSharedPtr<FEdGraphSchemaAction> InAction)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045521)

<a id="sym-1047728"></a>

## SMyBlueprint::OnContextMenuOpening

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 204 · prototype

```
UE_API TSharedPtr<SWidget> SMyBlueprint::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045536)

<a id="sym-1047729"></a>

## SMyBlueprint::CreateAddNewMenuWidget

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 206 · prototype

```
UE_API TSharedRef<SWidget> SMyBlueprint::CreateAddNewMenuWidget()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045540)

<a id="sym-1047730"></a>

## SMyBlueprint::BuildAddNewMenu

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 207 · prototype

```
UE_API void SMyBlueprint::BuildAddNewMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045541)

<a id="sym-1047731"></a>

## SMyBlueprint::CreateAddToSectionButton

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 208 · prototype

```
UE_API TSharedRef<SWidget> SMyBlueprint::CreateAddToSectionButton(int32 InSectionID,TWeakPtr<SWidget> WeakRowWidget,FText AddNewText,FName MetaDataTag)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045483)

<a id="sym-1047732"></a>

## SMyBlueprint::OnCategoryNameCommitted

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 210 · prototype

```
UE_API void SMyBlueprint::OnCategoryNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit,TWeakPtr<struct FGraphActionNode> InAction)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045480)

<a id="sym-1047733"></a>

## SMyBlueprint::CanRequestRenameOnActionNode

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 211 · prototype

```
UE_API bool SMyBlueprint::CanRequestRenameOnActionNode(TWeakPtr<struct FGraphActionNode> InSelectedNode) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045490)

<a id="sym-1047734"></a>

## SMyBlueprint::OnGetSectionTitle

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 212 · prototype

```
UE_API FText SMyBlueprint::OnGetSectionTitle(int32 InSectionID)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045481)

<a id="sym-1047735"></a>

## SMyBlueprint::OnGetSectionWidget

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 213 · prototype

```
UE_API TSharedRef<SWidget> SMyBlueprint::OnGetSectionWidget(TSharedRef<SWidget> RowWidget,int32 InSectionID)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045482)

<a id="sym-1047736"></a>

## SMyBlueprint::OnGetSectionTextVisibility

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 214 · prototype

```
UE_API EVisibility SMyBlueprint::OnGetSectionTextVisibility(TWeakPtr<SWidget> RowWidget,int32 InSectionID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1047737"></a>

## SMyBlueprint::OnGetFunctionListMenu

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 215 · prototype

```
UE_API TSharedRef<SWidget> SMyBlueprint::OnGetFunctionListMenu()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045487)

<a id="sym-1047738"></a>

## SMyBlueprint::BuildOverridableFunctionsMenu

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 216 · prototype

```
UE_API void SMyBlueprint::BuildOverridableFunctionsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045488)

<a id="sym-1047739"></a>

## SMyBlueprint::OnAddButtonClickedOnSection

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 217 · prototype

```
UE_API FReply SMyBlueprint::OnAddButtonClickedOnSection(int32 InSectionID)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045484)

<a id="sym-1047740"></a>

## SMyBlueprint::CanAddNewElementToSection

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 218 · prototype

```
UE_API bool SMyBlueprint::CanAddNewElementToSection(int32 InSectionID) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045485)

<a id="sym-1047741"></a>

## SMyBlueprint::HandleActionMatchesName

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 220 · prototype

```
UE_API bool SMyBlueprint::HandleActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045486)

<a id="sym-1047742"></a>

## SMyBlueprint::IsShowingInheritedVariables

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 223 · prototype

```
UE_API bool SMyBlueprint::IsShowingInheritedVariables() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045501)

Комментарий исходника

```
Support functions for checkbox to manage displaying user variables only
```

<a id="sym-1047743"></a>

## SMyBlueprint::OnToggleShowInheritedVariables

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 224 · prototype

```
UE_API void SMyBlueprint::OnToggleShowInheritedVariables()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045502)

<a id="sym-1047744"></a>

## SMyBlueprint::OnToggleShowEmptySections

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 227 · prototype

```
UE_API void SMyBlueprint::OnToggleShowEmptySections()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045503)

Комментарий исходника

```
Support functions for view options for Show Empty Sections
```

<a id="sym-1047745"></a>

## SMyBlueprint::IsShowingEmptySections

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 228 · prototype

```
UE_API bool SMyBlueprint::IsShowingEmptySections() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045504)

<a id="sym-1047746"></a>

## SMyBlueprint::OnToggleShowReplicatedVariablesOnly

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 231 · prototype

```
UE_API void SMyBlueprint::OnToggleShowReplicatedVariablesOnly()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045505)

Комментарий исходника

```
Support functions for view options for Show Replicated Variables only
```

<a id="sym-1047747"></a>

## SMyBlueprint::IsShowingReplicatedVariablesOnly

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 232 · prototype

```
UE_API bool SMyBlueprint::IsShowingReplicatedVariablesOnly() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045512)

<a id="sym-1047748"></a>

## SMyBlueprint::OnToggleAlwaysShowInterfacesInOverrides

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 235 · prototype

```
UE_API void SMyBlueprint::OnToggleAlwaysShowInterfacesInOverrides()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045506)

Комментарий исходника

```
Support functions for view options for bAlwaysShowInterfacesInOverrides blueprint editor setting
```

<a id="sym-1047749"></a>

## SMyBlueprint::GetAlwaysShowInterfacesInOverrides

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 236 · prototype

```
UE_API bool SMyBlueprint::GetAlwaysShowInterfacesInOverrides() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045507)

<a id="sym-1047750"></a>

## SMyBlueprint::OnToggleShowParentClassInOverrides

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 239 · prototype

```
UE_API void SMyBlueprint::OnToggleShowParentClassInOverrides()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045508)

Комментарий исходника

```
Support functions for view options for bShowParentClassInOverrides blueprint editor setting
```

<a id="sym-1047751"></a>

## SMyBlueprint::GetShowParentClassInOverrides

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 240 · prototype

```
UE_API bool SMyBlueprint::GetShowParentClassInOverrides() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045509)

<a id="sym-1047752"></a>

## SMyBlueprint::OnToggleShowAccessSpecifier

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 243 · prototype

```
UE_API void SMyBlueprint::OnToggleShowAccessSpecifier()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045510)

Комментарий исходника

```
Support functions for view options for bShowAccessSpecifier blueprint editor setting
```

<a id="sym-1047753"></a>

## SMyBlueprint::GetShowAccessSpecifier

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 244 · prototype

```
UE_API bool SMyBlueprint::GetShowAccessSpecifier() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045511)

<a id="sym-1047754"></a>

## SMyBlueprint::OpenGraph

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 247 · prototype

```
UE_API void SMyBlueprint::OpenGraph(FDocumentTracker::EOpenDocumentCause InCause,bool bOpenExternalGraphInNewEditor=false)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045544)

Комментарий исходника

```
Helper function to open the selected graph
```

<a id="sym-1047755"></a>

## SMyBlueprint::IsImplementationDesiredAsFunction

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 257 · prototype

```
UE_API bool SMyBlueprint::IsImplementationDesiredAsFunction(const UFunction * OverrideFunc) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045556)

Комментарий исходника

```
Check if the override of a given function is most likely desired as a blueprint function 
or as an event. 

@param OverrideFunc	Desired function to override

@return	True if the function is desired as a function, false if desired as an event
```

<a id="sym-1047756"></a>

## SMyBlueprint::OnOpenGraph

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 260 · prototype

```
UE_API void SMyBlueprint::OnOpenGraph()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045545)

Комментарий исходника

```
Callbacks for commands
```

<a id="sym-1047757"></a>

## SMyBlueprint::OnOpenGraphInNewTab

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 261 · prototype

```
UE_API void SMyBlueprint::OnOpenGraphInNewTab()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045546)

<a id="sym-1047758"></a>

## SMyBlueprint::OnOpenExternalGraph

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 262 · prototype

```
UE_API void SMyBlueprint::OnOpenExternalGraph()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045547)

<a id="sym-1047759"></a>

## SMyBlueprint::CanOpenGraph

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 263 · prototype

```
UE_API bool SMyBlueprint::CanOpenGraph() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045542)

<a id="sym-1047760"></a>

## SMyBlueprint::CanOpenExternalGraph

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 264 · prototype

```
UE_API bool SMyBlueprint::CanOpenExternalGraph() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045543)

<a id="sym-1047761"></a>

## SMyBlueprint::CanFocusOnNode

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 265 · prototype

```
UE_API bool SMyBlueprint::CanFocusOnNode() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045548)

<a id="sym-1047762"></a>

## SMyBlueprint::OnFocusNode

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 266 · prototype

```
UE_API void SMyBlueprint::OnFocusNode()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045549)

<a id="sym-1047763"></a>

## SMyBlueprint::OnFocusNodeInNewTab

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 267 · prototype

```
UE_API void SMyBlueprint::OnFocusNodeInNewTab()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045550)

<a id="sym-1047764"></a>

## SMyBlueprint::OnImplementFunction

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 268 · prototype

```
UE_API void SMyBlueprint::OnImplementFunction()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045552)

<a id="sym-1047765"></a>

## SMyBlueprint::ImplementFunction

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 269 · prototype

```
UE_API void SMyBlueprint::ImplementFunction(TSharedPtr<FEdGraphSchemaAction_K2Graph> GraphAction)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045553)

<a id="sym-1047766"></a>

## SMyBlueprint::ImplementFunction

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 270 · prototype

```
UE_API void SMyBlueprint::ImplementFunction(FEdGraphSchemaAction_K2Graph * GraphAction)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045554)

<a id="sym-1047767"></a>

## SMyBlueprint::CanImplementFunction

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 271 · prototype

```
UE_API bool SMyBlueprint::CanImplementFunction() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045551)

<a id="sym-1047768"></a>

## SMyBlueprint::OnFindReference

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 272 · prototype

```
UE_API void SMyBlueprint::OnFindReference(bool bSearchAllBlueprints,const EGetFindReferenceSearchStringFlags Flags)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045557)

<a id="sym-1047769"></a>

## SMyBlueprint::CanFindReference

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 273 · prototype

```
UE_API bool SMyBlueprint::CanFindReference() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045558)

<a id="sym-1047770"></a>

## SMyBlueprint::OnFindAndReplaceReference

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 274 · prototype

```
UE_API void SMyBlueprint::OnFindAndReplaceReference()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045559)

<a id="sym-1047771"></a>

## SMyBlueprint::CanFindAndReplaceReference

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 275 · prototype

```
UE_API bool SMyBlueprint::CanFindAndReplaceReference() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045560)

<a id="sym-1047772"></a>

## SMyBlueprint::OnDeleteEntry

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 276 · prototype

```
UE_API void SMyBlueprint::OnDeleteEntry()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045568)

<a id="sym-1047773"></a>

## SMyBlueprint::CanDeleteEntry

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 277 · prototype

```
UE_API bool SMyBlueprint::CanDeleteEntry() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045570)

<a id="sym-1047774"></a>

## SMyBlueprint::OnAddNewLocalVariable

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 278 · prototype

```
UE_API FReply SMyBlueprint::OnAddNewLocalVariable()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045598)

<a id="sym-1047775"></a>

## SMyBlueprint::CanRequestRenameOnActionNode

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 279 · prototype

```
UE_API bool SMyBlueprint::CanRequestRenameOnActionNode() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045602)

<a id="sym-1047776"></a>

## SMyBlueprint::IsDuplicateActionVisible

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 280 · prototype

```
UE_API bool SMyBlueprint::IsDuplicateActionVisible() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045571)

<a id="sym-1047777"></a>

## SMyBlueprint::CanDuplicateAction

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 281 · prototype

```
UE_API bool SMyBlueprint::CanDuplicateAction() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045572)

<a id="sym-1047778"></a>

## SMyBlueprint::OnDuplicateAction

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 282 · prototype

```
UE_API void SMyBlueprint::OnDuplicateAction()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045573)

<a id="sym-1047779"></a>

## SMyBlueprint::GotoNativeCodeVarDefinition

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 283 · prototype

```
UE_API void SMyBlueprint::GotoNativeCodeVarDefinition()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045574)

<a id="sym-1047780"></a>

## SMyBlueprint::IsNativeVariable

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 284 · prototype

```
UE_API bool SMyBlueprint::IsNativeVariable() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045575)

<a id="sym-1047781"></a>

## SMyBlueprint::OnMoveToParent

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 285 · prototype

```
UE_API void SMyBlueprint::OnMoveToParent()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045576)

<a id="sym-1047782"></a>

## SMyBlueprint::CanMoveVariableToParent

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 286 · prototype

```
UE_API bool SMyBlueprint::CanMoveVariableToParent() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045577)

<a id="sym-1047783"></a>

## SMyBlueprint::CanMoveFunctionToParent

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 287 · prototype

```
UE_API bool SMyBlueprint::CanMoveFunctionToParent() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045578)

<a id="sym-1047784"></a>

## SMyBlueprint::OnCopy

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 288 · prototype

```
UE_API void SMyBlueprint::OnCopy()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045579)

<a id="sym-1047785"></a>

## SMyBlueprint::CanCopy

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 289 · prototype

```
UE_API bool SMyBlueprint::CanCopy() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045580)

<a id="sym-1047786"></a>

## SMyBlueprint::OnCut

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 290 · prototype

```
UE_API void SMyBlueprint::OnCut()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045581)

<a id="sym-1047787"></a>

## SMyBlueprint::CanCut

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 291 · prototype

```
UE_API bool SMyBlueprint::CanCut() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045582)

<a id="sym-1047788"></a>

## SMyBlueprint::OnPasteVariable

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 292 · prototype

```
UE_API void SMyBlueprint::OnPasteVariable()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045585)

<a id="sym-1047789"></a>

## SMyBlueprint::OnPasteLocalVariable

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 293 · prototype

```
UE_API void SMyBlueprint::OnPasteLocalVariable()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045586)

<a id="sym-1047790"></a>

## SMyBlueprint::CanPasteVariable

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 294 · prototype

```
UE_API bool SMyBlueprint::CanPasteVariable() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045587)

<a id="sym-1047791"></a>

## SMyBlueprint::CanPasteLocalVariable

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 295 · prototype

```
UE_API bool SMyBlueprint::CanPasteLocalVariable() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045588)

<a id="sym-1047792"></a>

## SMyBlueprint::OnPasteFunction

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 296 · prototype

```
UE_API void SMyBlueprint::OnPasteFunction()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045589)

<a id="sym-1047793"></a>

## SMyBlueprint::CanPasteFunction

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 297 · prototype

```
UE_API bool SMyBlueprint::CanPasteFunction() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045590)

<a id="sym-1047794"></a>

## SMyBlueprint::OnPasteMacro

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 298 · prototype

```
UE_API void SMyBlueprint::OnPasteMacro()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045591)

<a id="sym-1047795"></a>

## SMyBlueprint::CanPasteMacro

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 299 · prototype

```
UE_API bool SMyBlueprint::CanPasteMacro() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045592)

<a id="sym-1047796"></a>

## SMyBlueprint::GetPasteCategory

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 302 · prototype

```
UE_API FText SMyBlueprint::GetPasteCategory() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045593)

Комментарий исходника

```
Gets the currently selected Category or returns default category name
```

<a id="sym-1047797"></a>

## SMyBlueprint::OnFilterTextChanged

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 305 · prototype

```
UE_API void SMyBlueprint::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045599)

Комментарий исходника

```
Callback when the filter is changed, forces the action tree(s) to filter
```

<a id="sym-1047798"></a>

## SMyBlueprint::GetFilterText

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 308 · prototype

```
UE_API FText SMyBlueprint::GetFilterText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045600)

Комментарий исходника

```
Callback for the action trees to get the filter text
```

<a id="sym-1047799"></a>

## SMyBlueprint::SelectionHasContextMenu

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 311 · prototype

```
UE_API bool SMyBlueprint::SelectionHasContextMenu() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045533)

Комментарий исходника

```
Checks if the selected action has context menu
```

<a id="sym-1047800"></a>

## SMyBlueprint::UpdateNodeCreation

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 314 · prototype

```
UE_API void SMyBlueprint::UpdateNodeCreation()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045597)

Комментарий исходника

```
Update Node Create Analytic
```

<a id="sym-1047801"></a>

## SMyBlueprint::GetGraphCategory

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 317 · prototype

```
UE_API FText SMyBlueprint::GetGraphCategory(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045534)

Комментарий исходника

```
Returns the displayed category, if any, of a graph
```

<a id="sym-1047802"></a>

## SMyBlueprint::OnDeleteGraph

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 320 · prototype

```
UE_API void SMyBlueprint::OnDeleteGraph(UEdGraph * InGraph,EEdGraphSchemaAction_K2Graph::Type)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045561)

Комментарий исходника

```
Helper function to delete a graph in the MyBlueprint window
```

<a id="sym-1047803"></a>

## SMyBlueprint::OnDeleteDelegate

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 323 · prototype

```
UE_API void SMyBlueprint::OnDeleteDelegate(FEdGraphSchemaAction_K2Delegate * InDelegateAction)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045566)

Комментарий исходника

```
Helper function to delete a delegate in the MyBlueprint window
```

<a id="sym-1047804"></a>

## SMyBlueprint::GetFocusedGraph

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 325 · prototype

```
UE_API UEdGraph * SMyBlueprint::GetFocusedGraph() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045562)

<a id="sym-1047805"></a>

## SMyBlueprint::OnObjectPropertyChanged

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 328 · prototype

```
UE_API void SMyBlueprint::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045563)

Комментарий исходника

```
Delegate to hook us into non-structural Blueprint object post-change events
```

<a id="sym-1047806"></a>

## SMyBlueprint::IsEditingMode

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 331 · prototype

```
UE_API bool SMyBlueprint::IsEditingMode() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045564)

Комментарий исходника

```
Helper function indicating whehter we're in editing mode, and can modify the target blueprint
```

<a id="sym-1047807"></a>

## SMyBlueprint::IsAnInterfaceEvent

Source/Editor/Kismet/Public/SMyBlueprint.h, строка 334 · prototype

```
UE_API bool SMyBlueprint::IsAnInterfaceEvent(FEdGraphSchemaAction_K2Graph * InAction)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045565)

Комментарий исходника

```
Determine whether an FEdGraphSchemaAction is associated with an event
```

<a id="sym-1047808"></a>

## SPinValueInspector::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 32 · function

```
SPinValueInspector::SLATE_BEGIN_ARGS(SPinValueInspector)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-1047809"></a>

## SPinValueInspector::SLATE_END_ARGS

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 34 · prototype

```
SPinValueInspector::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1047810"></a>

## SPinValueInspector::ShouldShowSearchFilter

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 39 · prototype

```
UE_API bool SPinValueInspector::ShouldShowSearchFilter() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045612)

Комментарий исходника

```
Whether the search filter UI should be visible.
```

<a id="sym-1047811"></a>

## SPinValueInspector::GetPinRef

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 42 · prototype

```
UE_API const FEdGraphPinReference & SPinValueInspector::GetPinRef() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045620)

Комментарий исходника

```
Gets the current watched pin reference
```

<a id="sym-1047812"></a>

## SPinValueInspector::GetSearchFilterVisibility

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 48 · prototype

```
UE_API EVisibility SPinValueInspector::GetSearchFilterVisibility() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045613)

Комментарий исходника

```
@return Visibility of the search box filter widget.
```

<a id="sym-1047813"></a>

## SPinValueInspector::OnSearchTextChanged

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 51 · prototype

```
UE_API void SPinValueInspector::OnSearchTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045614)

Комментарий исходника

```
Passes SearchText through to tree view
```

<a id="sym-1047814"></a>

## SPinValueInspector::OnExpansionChanged

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 54 · prototype

```
UE_API void SPinValueInspector::OnExpansionChanged(FDebugTreeItemPtr InItem,bool bItemIsExpanded)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045615)

Комментарий исходника

```
requests the constrained box be resized
```

<a id="sym-1047815"></a>

## SPinValueInspector::AddTreeItemUnique

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 57 · prototype

```
UE_API void SPinValueInspector::AddTreeItemUnique(const FDebugTreeItemPtr & Item)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045616)

Комментарий исходника

```
Adds a unique tree item to the TreeView.
```

<a id="sym-1047816"></a>

## SPinValueInspector::PopulateTreeView

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 60 · prototype

```
UE_API void SPinValueInspector::PopulateTreeView()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045617)

Комментарий исходника

```
Adds relevant pins to the tree view
```

<a id="sym-1047817"></a>

## SPinValueInspector::AddPinToTreeView

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 63 · prototype

```
UE_API void SPinValueInspector::AddPinToTreeView(const UEdGraphPin * Pin,UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045618)

Комментарий исходника

```
Adds a single pin to the tree view
```

<a id="sym-1047818"></a>

## SPinValueInspector::RequestUpdateFilteredItems

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 66 · prototype

```
UE_API void SPinValueInspector::RequestUpdateFilteredItems()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045619)

Комментарий исходника

```
Marks tree view for updating currently filtered items.
```

<a id="sym-1047819"></a>

## SPinValueInspector::SetPinRef

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 69 · prototype

```
UE_API void SPinValueInspector::SetPinRef(const FEdGraphPinReference & InPinRef)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045621)

Комментарий исходника

```
Sets the current watched pin
```

<a id="sym-1047820"></a>

## FPinValueInspectorTooltip::MoveTooltip

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 90 · prototype

```
UE_API void FPinValueInspectorTooltip::MoveTooltip(const UE::Slate::FDeprecateVector2DParameter & InNewLocation)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045624)

Комментарий исходника

```
Moves the tooltip to the new location
```

<a id="sym-1047821"></a>

## FPinValueInspectorTooltip::TryDismissTooltip

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 98 · prototype

```
UE_API void FPinValueInspectorTooltip::TryDismissTooltip(bool bForceDismiss=false)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045625)

Комментарий исходника

```
Dismisses the current tooltip, if it is not currently hovered
NOTE: Pin a shared ptr before calling this function 

@param bForceDismiss	true to dismiss regardless of hover & tooltip ownership
```

<a id="sym-1047822"></a>

## FPinValueInspectorTooltip::TooltipCanClose

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 101 · prototype

```
UE_API bool FPinValueInspectorTooltip::TooltipCanClose() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045628)

Комментарий исходника

```
@returns whether or not the tooltip can close
```

<a id="sym-1047823"></a>

## FPinValueInspectorTooltip::TooltipHostsMenu

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 104 · prototype

```
UE_API bool FPinValueInspectorTooltip::TooltipHostsMenu() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045629)

Комментарий исходника

```
@returns whether this tooltip is the host for a context menu
```

<a id="sym-1047824"></a>

## FPinValueInspectorTooltip::DismissTooltip

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 108 · prototype

```
UE_API void FPinValueInspectorTooltip::DismissTooltip()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045626)

Комментарий исходника

```
Dismisses the current tooltip (internal implementation)
```

<a id="sym-1047825"></a>

## FPinValueInspectorTooltip::SummonTooltip

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 112 · prototype

```
UE_API TWeakPtr<FPinValueInspectorTooltip> FPinValueInspectorTooltip::SummonTooltip(FEdGraphPinReference InPinRef,TSharedPtr<SPinValueInspector> InContentWidgetOverride={ })
```

[Разбор связанной реализации](symbols-1046.md#sym-1045622)

Комментарий исходника

```
Summons a new tooltip in the shared window. If provided, uses a custom implementation of a pin value inspector widget.
```

<a id="sym-1047826"></a>

## FPinValueInspectorTooltip::ShutdownTooltip

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 115 · prototype

```
UE_API void FPinValueInspectorTooltip::ShutdownTooltip()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045623)

Комментарий исходника

```
Release the references to the static widget shared pointers
```

<a id="sym-1047827"></a>

## FPinValueInspectorTooltip::CreatePinValueTooltipWindow

Source/Editor/Kismet/Public/SPinValueInspector.h, строка 122 · prototype

```
UE_API void FPinValueInspectorTooltip::CreatePinValueTooltipWindow()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045627)

Комментарий исходника

```
Handles Creating a custom tooltip window for all PinValueInspector tooltips
```

<a id="sym-1047828"></a>

## FSCSEditorTreeNode::DECLARE_DELEGATE

Source/Editor/Kismet/Public/SSCSEditor.h, строка 104 · prototype

```
FSCSEditorTreeNode::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 104–104

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1047829"></a>

## FSCSEditorTreeNode::FSCSEditorTreeNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 117 · prototype

```
UE_API FSCSEditorTreeNode::FSCSEditorTreeNode(FSCSEditorTreeNode::ENodeType InNodeType)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045753)

Комментарий исходника

```
Constructs an empty tree node.
```

<a id="sym-1047830"></a>

## FSCSEditorTreeNode::GetNodeID

Source/Editor/Kismet/Public/SSCSEditor.h, строка 122 · prototype

```
UE_API FName FSCSEditorTreeNode::GetNodeID() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045754)

Комментарий исходника

```
@return The name to identify this node.
```

<a id="sym-1047831"></a>

## FSCSEditorTreeNode::GetVariableName

Source/Editor/Kismet/Public/SSCSEditor.h, строка 127 · prototype

```
UE_API FName FSCSEditorTreeNode::GetVariableName() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045755)

Комментарий исходника

```
@return The name of the variable represented by this node.
```

<a id="sym-1047832"></a>

## FSCSEditorTreeNode::GetDisplayString

Source/Editor/Kismet/Public/SSCSEditor.h, строка 131 · prototype

```
UE_API FString FSCSEditorTreeNode::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045756)

Комментарий исходника

```
@return The string to be used in the tree display.
```

<a id="sym-1047833"></a>

## FSCSEditorTreeNode::GetDisplayName

Source/Editor/Kismet/Public/SSCSEditor.h, строка 135 · prototype

```
UE_API FText FSCSEditorTreeNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045757)

Комментарий исходника

```
@return The name of this node in text.
```

<a id="sym-1047834"></a>

## FSCSEditorTreeNode::GetSCSNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 139 · prototype

```
UE_API class USCS_Node * FSCSEditorTreeNode::GetSCSNode() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045758)

Комментарий исходника

```
@return The SCS node that is represented by this object, or NULL if there is no associated SCS node.
```

<a id="sym-1047835"></a>

## FSCSEditorTreeNode::GetOrCreateEditableComponentTemplate

Source/Editor/Kismet/Public/SSCSEditor.h, строка 145 · function

```
UActorComponent * FSCSEditorTreeNode::GetOrCreateEditableComponentTemplate(UBlueprint * ActualEditedBlueprint) const
```

AST · строки 145–149

```
148 Возвращает Cast<UActorComponent>(GetOrCreateEditableObjectForBlueprint(ActualEditedBlueprint))
```

<a id="sym-1047836"></a>

## FSCSEditorTreeNode::FindComponentInstanceInActor

Source/Editor/Kismet/Public/SSCSEditor.h, строка 156 · prototype

```
UE_API UActorComponent * FSCSEditorTreeNode::FindComponentInstanceInActor(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045812)

Комментарий исходника

```
Finds the component instance represented by this node contained within a given Actor instance.

@param InActor The Actor instance to use as the container object for finding the component instance.
@return The component instance represented by this node and contained within the given Actor instance, or NULL if not found.
```

<a id="sym-1047837"></a>

## FSCSEditorTreeNode::GetParent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 160 · function

```
FSCSEditorTreeNodePtrType FSCSEditorTreeNode::GetParent() const
```

AST · строки 160–160

```
160 Возвращает ParentNodePtr
```

<a id="sym-1047838"></a>

## FSCSEditorTreeNode::GetChildren

Source/Editor/Kismet/Public/SSCSEditor.h, строка 164 · function

```
const TArray<FSCSEditorTreeNodePtrType> & FSCSEditorTreeNode::GetChildren() const
```

Границы Ctags · строки 164–164

```
164 Возвращает Children
```

<a id="sym-1047839"></a>

## FSCSEditorTreeNode::GetActorRootNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 168 · function

```
FSCSEditorActorNodePtrType FSCSEditorTreeNode::GetActorRootNode() const
```

AST · строки 168–168

```
168 Возвращает ActorRootNodePtr
```

<a id="sym-1047840"></a>

## FSCSEditorTreeNode::SetActorRootNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 172 · prototype

```
UE_API void FSCSEditorTreeNode::SetActorRootNode(FSCSEditorActorNodePtrType InActorNode)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045767)

Комментарий исходника

```
Sets the actor root to the given node for this node along with any children.
```

<a id="sym-1047841"></a>

## FSCSEditorTreeNode::GetNodeType

Source/Editor/Kismet/Public/SSCSEditor.h, строка 176 · prototype

```
UE_API ENodeType FSCSEditorTreeNode::GetNodeType() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045759)

Комментарий исходника

```
@return Type of node
```

<a id="sym-1047842"></a>

## FSCSEditorTreeNode::IsActorNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 180 · function

```
bool FSCSEditorTreeNode::IsActorNode() const
```

AST · строки 180–183

```
182 Возвращает NodeType == ENodeType::RootActorNode || NodeType == ENodeType::ChildActorNode
```

<a id="sym-1047843"></a>

## FSCSEditorTreeNode::IsComponentNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 187 · function

```
bool FSCSEditorTreeNode::IsComponentNode() const
```

Результат определяет оператор == для левого операнда NodeType и правого операнда ENodeType::ComponentNode.

AST · строки 187–190

```
189 Возвращает NodeType == ENodeType::ComponentNode
```

<a id="sym-1047844"></a>

## FSCSEditorTreeNode::GetComponentTemplate

Source/Editor/Kismet/Public/SSCSEditor.h, строка 200 · function

```
UActorComponent * FSCSEditorTreeNode::GetComponentTemplate(bool bEvenIfPendingKill=false) const
```

AST · строки 200–204

```
203 Возвращает Cast<UActorComponent>(WeakObjectPtr.Get(bEvenIfPendingKill))
```

<a id="sym-1047845"></a>

## FSCSEditorTreeNode::GetObject

Source/Editor/Kismet/Public/SSCSEditor.h, строка 214 · function

```
const T * FSCSEditorTreeNode::GetObject(bool bEvenIfPendingKill=false) const
```

AST · строки 214–217

```
216 Возвращает Cast<T>(WeakObjectPtr.Get(bEvenIfPendingKill))
```

<a id="sym-1047846"></a>

## FSCSEditorTreeNode::GetEditableObjectForBlueprint

Source/Editor/Kismet/Public/SSCSEditor.h, строка 225 · function

```
T * FSCSEditorTreeNode::GetEditableObjectForBlueprint(UBlueprint * InBlueprint) const
```

AST · строки 225–228

```
227 Возвращает Cast<T>(GetOrCreateEditableObjectForBlueprint(InBlueprint))
```

<a id="sym-1047847"></a>

## FSCSEditorTreeNode::SetObject

Source/Editor/Kismet/Public/SSCSEditor.h, строка 232 · function

```
void FSCSEditorTreeNode::SetObject(UObject * InObject)
```

Выполняет присваивание WeakObjectPtr из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–235

```
234 Записывает в WeakObjectPtr значение InObject
```

<a id="sym-1047848"></a>

## FSCSEditorTreeNode::IsDirectlyAttachedTo

Source/Editor/Kismet/Public/SSCSEditor.h, строка 239 · function

```
bool FSCSEditorTreeNode::IsDirectlyAttachedTo(FSCSEditorTreeNodePtrType InNodePtr) const
```

Результат определяет оператор == для левого операнда ParentNodePtr и правого операнда InNodePtr.

AST · строки 239–239

```
239 Возвращает ParentNodePtr == InNodePtr
```

<a id="sym-1047849"></a>

## FSCSEditorTreeNode::IsAttachedTo

Source/Editor/Kismet/Public/SSCSEditor.h, строка 243 · prototype

```
UE_API bool FSCSEditorTreeNode::IsAttachedTo(FSCSEditorTreeNodePtrType InNodePtr) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045760)

Комментарий исходника

```
@return Whether or not this node is a child (direct or indirect) of the given node.
```

<a id="sym-1047850"></a>

## FSCSEditorTreeNode::FindClosestParent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 251 · prototype

```
UE_API FSCSEditorTreeNodePtrType FSCSEditorTreeNode::FindClosestParent(TArray<FSCSEditorTreeNodePtrType> InNodes)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045766)

Комментарий исходника

```
Finds the closest ancestor node in the given node set.

@param InNodes The given node set.
@return One of the nodes from the set, or an invalid node reference if the set does not contain any ancestor nodes.
```

<a id="sym-1047851"></a>

## FSCSEditorTreeNode::AddChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 258 · prototype

```
UE_API void FSCSEditorTreeNode::AddChild(FSCSEditorTreeNodePtrType InChildNodePtr)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045768)

Комментарий исходника

```
Adds the given node as a child node.

@param InChildNodePtr The node to add as a child node.
```

<a id="sym-1047852"></a>

## FSCSEditorTreeNode::AddChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 267 · prototype

```
UE_API FSCSEditorTreeNodePtrType FSCSEditorTreeNode::AddChild(USCS_Node * InSCSNode,bool bIsInheritedSCS)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045769)

Комментарий исходника

```
Adds a child node for the given SCS node.

@param InSCSNode The SCS node to for which to create a child node.
@param bIsInheritedSCS Whether or not the given SCS node is inherited from a parent.
@return A reference to the new child node or the existing child node if a match is found.
```

<a id="sym-1047853"></a>

## FSCSEditorTreeNode::AddChildFromComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 275 · prototype

```
UE_API FSCSEditorTreeNodePtrType FSCSEditorTreeNode::AddChildFromComponent(UActorComponent * InComponentTemplate)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045770)

Комментарий исходника

```
Adds a child node for the given component template.

@param InComponentTemplate The component template for which to create a child node.
@return A reference to the new child node or the existing child node if a match is found.
```

<a id="sym-1047854"></a>

## FSCSEditorTreeNode::FindChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 285 · prototype

```
UE_API FSCSEditorTreeNodePtrType FSCSEditorTreeNode::FindChild(const USCS_Node * InSCSNode,bool bRecursiveSearch=false,uint32 * OutDepth=NULL) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045775)

Комментарий исходника

```
Attempts to find a reference to the child node that matches the given SCS node.

@param InSCSNode The SCS node to match.
@param bRecursiveSearch Whether or not to recursively search child nodes (default == false).
@param OutDepth If non-NULL, the depth of the child node will be returned in this parameter on success (default == NULL).
@return The child node that matches the given SCS node, or an invalid node reference if no match was found.
```

<a id="sym-1047855"></a>

## FSCSEditorTreeNode::FindChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 295 · prototype

```
UE_API FSCSEditorTreeNodePtrType FSCSEditorTreeNode::FindChild(const UActorComponent * InComponentTemplate,bool bRecursiveSearch=false,uint32 * OutDepth=NULL) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045776)

Комментарий исходника

```
Attempts to find a reference to the child node that matches the given component template.

@param InComponentTemplate The component template instance to match.
@param bRecursiveSearch Whether or not to recursively search child nodes (default == false).
@param OutDepth If non-NULL, the depth of the child node will be returned in this parameter on success (default == NULL).
@return The child node with a component template that matches the given component template instance, or an invalid node reference if no match was found.
```

<a id="sym-1047856"></a>

## FSCSEditorTreeNode::FindChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 305 · prototype

```
UE_API FSCSEditorTreeNodePtrType FSCSEditorTreeNode::FindChild(const FName & InVariableOrInstanceName,bool bRecursiveSearch=false,uint32 * OutDepth=NULL) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045777)

Комментарий исходника

```
Attempts to find a reference to the child node that matches the given component variable or instance name.

@param InVariableOrInstanceName The component variable or instance name to match.
@param bRecursiveSearch Whether or not to recursively search child nodes (default == false).
@param OutDepth If non-NULL, the depth of the child node will be returned in this parameter on success (default == NULL).
@return The child node with a component variable or instance name that matches the given name, or an invalid node reference if no match was found.
```

<a id="sym-1047857"></a>

## FSCSEditorTreeNode::RemoveChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 312 · prototype

```
UE_API void FSCSEditorTreeNode::RemoveChild(FSCSEditorTreeNodePtrType InChildNodePtr)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045778)

Комментарий исходника

```
Removes the given node from the list of child nodes.

@param InChildNodePtr The child node to remove.
```

<a id="sym-1047858"></a>

## FSCSEditorTreeNode::IsSceneComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 314 · function

```
bool FSCSEditorTreeNode::IsSceneComponent() const
```

AST · строки 314–317

```
316 Возвращает Cast<USceneComponent>(GetComponentTemplate()) != nullptr
```

<a id="sym-1047859"></a>

## FSCSEditorTreeNode::GetChildActorNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 320 · function

```
FSCSEditorChildActorNodePtrType FSCSEditorTreeNode::GetChildActorNode()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 320–320

```
320 Возвращает nullptr
```

<a id="sym-1047860"></a>

## FSCSEditorTreeNode::FindSCSNodeForInstance

Source/Editor/Kismet/Public/SSCSEditor.h, строка 323 · prototype

```
UE_API USCS_Node * FSCSEditorTreeNode::FindSCSNodeForInstance(const UActorComponent * InstanceComponent,UClass * ClassToSearch)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045771)

Комментарий исходника

```
Tries to find a SCS node that was likely responsible for creating the specified instance component.  Note: This is not always possible to do!
```

<a id="sym-1047861"></a>

## FSCSEditorTreeNode::FactoryNodeFromComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 328 · prototype

```
UE_API FSCSEditorTreeNodePtrType FSCSEditorTreeNode::FactoryNodeFromComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045772)

Комментарий исходника

```
Creates the correct type of node based on the component (instanced or not, etc...)
```

<a id="sym-1047862"></a>

## FSCSEditorTreeNode::GetColorTintForIcon

Source/Editor/Kismet/Public/SSCSEditor.h, строка 331 · prototype

```
UE_API FSlateColor FSCSEditorTreeNode::GetColorTintForIcon(FSCSEditorTreeNodePtrType InNode)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045773)

Комментарий исходника

```
Returns a color to use for this type of node
```

<a id="sym-1047863"></a>

## FSCSEditorTreeNode::~FSCSEditorTreeNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 334 · prototype

```
FSCSEditorTreeNode::~FSCSEditorTreeNode()
```

Явное объявление · строки 334–334

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1047864"></a>

## FSCSEditorTreeNode::CloseOngoingCreateTransaction

Source/Editor/Kismet/Public/SSCSEditor.h, строка 341 · prototype

```
UE_API void FSCSEditorTreeNode::CloseOngoingCreateTransaction()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045774)

Комментарий исходника

```
Ends the 'Create + enter initial name' transaction of this node. The creation of a node is 'ongoing' as long as the initial name of
the node is in edition mode. When the text is not in edit mode anymore, the ongoing create transaction ends and the node
is considered fully created.
```

<a id="sym-1047865"></a>

## FSCSEditorTreeNode::RemoveMeAsChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 345 · function

```
void FSCSEditorTreeNode::RemoveMeAsChild()
```

AST · строки 345–345

```
345 Пустое тело функции.
```

<a id="sym-1047866"></a>

## FSCSEditorTreeNode::GetMutableObject

Source/Editor/Kismet/Public/SSCSEditor.h, строка 349 · function

```
T * FSCSEditorTreeNode::GetMutableObject() const
```

AST · строки 349–352

```
351 Возвращает Cast<T>(WeakObjectPtr.Get())
```

<a id="sym-1047867"></a>

## FSCSEditorTreeNode::GetOrCreateEditableObjectForBlueprint

Source/Editor/Kismet/Public/SSCSEditor.h, строка 355 · prototype

```
UE_API UObject * FSCSEditorTreeNode::GetOrCreateEditableObjectForBlueprint(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045781)

Комментарий исходника

```
Derived classes can override to create and/or return a reference to an alternate editable object.
```

<a id="sym-1047868"></a>

## FSCSEditorTreeNode::GetBlueprint

Source/Editor/Kismet/Public/SSCSEditor.h, строка 361 · prototype

```
UBlueprint * FSCSEditorTreeNode::GetBlueprint() const
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1047869"></a>

## FSCSEditorTreeNode::IsNativeComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 366 · function

```
bool FSCSEditorTreeNode::IsNativeComponent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 366–366

```
366 Возвращает false
```

<a id="sym-1047870"></a>

## FSCSEditorTreeNode::IsRootComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 371 · function

```
bool FSCSEditorTreeNode::IsRootComponent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 371–371

```
371 Возвращает false
```

<a id="sym-1047871"></a>

## FSCSEditorTreeNode::IsInheritedSCSNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 376 · function

```
bool FSCSEditorTreeNode::IsInheritedSCSNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 376–376

```
376 Возвращает false
```

<a id="sym-1047872"></a>

## FSCSEditorTreeNode::IsInheritedComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 381 · function

```
bool FSCSEditorTreeNode::IsInheritedComponent() const
```

AST · строки 381–384

```
383 Возвращает IsNativeComponent() || IsInheritedSCSNode()
```

<a id="sym-1047873"></a>

## FSCSEditorTreeNode::IsInstanced

Source/Editor/Kismet/Public/SSCSEditor.h, строка 389 · function

```
bool FSCSEditorTreeNode::IsInstanced() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 389–389

```
389 Возвращает false
```

<a id="sym-1047874"></a>

## FSCSEditorTreeNode::IsInstancedActor

Source/Editor/Kismet/Public/SSCSEditor.h, строка 394 · function

```
bool FSCSEditorTreeNode::IsInstancedActor() const
```

AST · строки 394–397

```
396 Возвращает IsInstanced() && IsActorNode()
```

<a id="sym-1047875"></a>

## FSCSEditorTreeNode::IsInstancedComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 402 · function

```
bool FSCSEditorTreeNode::IsInstancedComponent() const
```

AST · строки 402–405

```
404 Возвращает IsInstanced() && IsComponentNode()
```

<a id="sym-1047876"></a>

## FSCSEditorTreeNode::IsBlueprintComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 410 · function

```
bool FSCSEditorTreeNode::IsBlueprintComponent() const
```

AST · строки 410–413

```
412 Возвращает IsComponentNode() && !IsNativeComponent()
```

<a id="sym-1047877"></a>

## FSCSEditorTreeNode::IsUserInstancedComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 418 · function

```
bool FSCSEditorTreeNode::IsUserInstancedComponent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 418–418

```
418 Возвращает false
```

<a id="sym-1047878"></a>

## FSCSEditorTreeNode::IsDefaultSceneRoot

Source/Editor/Kismet/Public/SSCSEditor.h, строка 423 · function

```
bool FSCSEditorTreeNode::IsDefaultSceneRoot() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 423–423

```
423 Возвращает false
```

<a id="sym-1047879"></a>

## FSCSEditorTreeNode::CanDelete

Source/Editor/Kismet/Public/SSCSEditor.h, строка 428 · function

```
bool FSCSEditorTreeNode::CanDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 428–428

```
428 Возвращает false
```

<a id="sym-1047880"></a>

## FSCSEditorTreeNode::CanReparent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 433 · function

```
bool FSCSEditorTreeNode::CanReparent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 433–433

```
433 Возвращает false
```

<a id="sym-1047881"></a>

## FSCSEditorTreeNode::CanEdit

Source/Editor/Kismet/Public/SSCSEditor.h, строка 438 · function

```
bool FSCSEditorTreeNode::CanEdit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 438–438

```
438 Возвращает false
```

<a id="sym-1047882"></a>

## FSCSEditorTreeNode::CanRename

Source/Editor/Kismet/Public/SSCSEditor.h, строка 443 · function

```
bool FSCSEditorTreeNode::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 443–443

```
443 Возвращает false
```

<a id="sym-1047883"></a>

## FSCSEditorTreeNode::OnRequestRename

Source/Editor/Kismet/Public/SSCSEditor.h, строка 449 · prototype

```
UE_API void FSCSEditorTreeNode::OnRequestRename(TUniquePtr<FScopedTransaction> OngoingCreateTransaction)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045779)

Комментарий исходника

```
Requests a rename on the node.
@param OngoingCreateTransaction The transaction scoping the node creation which will end once the node is named by the user or null if the rename is not part of a the creation process.
```

<a id="sym-1047884"></a>

## FSCSEditorTreeNode::OnCompleteRename

Source/Editor/Kismet/Public/SSCSEditor.h, строка 452 · prototype

```
UE_API void FSCSEditorTreeNode::OnCompleteRename(const FText & InNewName)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045780)

Комментарий исходника

```
Renames the object or variable represented by this node
```

<a id="sym-1047885"></a>

## FSCSEditorTreeNode::SetRenameRequestedDelegate

Source/Editor/Kismet/Public/SSCSEditor.h, строка 455 · function

```
void FSCSEditorTreeNode::SetRenameRequestedDelegate(FOnRenameRequested InRenameRequested)
```

Выполняет присваивание RenameRequestedDelegate из InRenameRequested. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 455–455

```
455 Записывает в RenameRequestedDelegate значение InRenameRequested
```

<a id="sym-1047886"></a>

## FSCSEditorTreeNode::IsFlaggedForFiltration

Source/Editor/Kismet/Public/SSCSEditor.h, строка 458 · function

```
bool FSCSEditorTreeNode::IsFlaggedForFiltration() const
```

AST · строки 458–462

```
460 Возвращает ensureMsgf(FilterFlags != EFilteredState::Unknown, TEXT("Querying a bad filtration state.")) ? (FilterFlags & EFilteredState::FilteredInMask) == 0 : false
```

<a id="sym-1047887"></a>

## FSCSEditorTreeNode::MatchesFilterType

Source/Editor/Kismet/Public/SSCSEditor.h, строка 465 · prototype

```
UE_API bool FSCSEditorTreeNode::MatchesFilterType(const UClass * InFilterType) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045761)

Комментарий исходника

```
Returns whether the node will match the given type (for filtering)
```

<a id="sym-1047888"></a>

## FSCSEditorTreeNode::RefreshFilteredState

Source/Editor/Kismet/Public/SSCSEditor.h, строка 468 · prototype

```
UE_API bool FSCSEditorTreeNode::RefreshFilteredState(const UClass * InFilterType,const TArray<FString> & InFilterTerms,bool bRecursive)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045762)

Комментарий исходника

```
Refreshes this item's filtration state. Set bRecursive to 'true' to refresh any child nodes as well
```

<a id="sym-1047889"></a>

## FSCSEditorTreeNode::SetCachedFilterState

Source/Editor/Kismet/Public/SSCSEditor.h, строка 472 · prototype

```
UE_API void FSCSEditorTreeNode::SetCachedFilterState(bool bMatchesFilter,bool bUpdateParent)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045763)

Комментарий исходника

```
Sets this item's filtration state. Use bUpdateParent to make sure the parent's EFilteredState::ChildMatches flag is properly updated based off the new state
```

<a id="sym-1047890"></a>

## FSCSEditorTreeNode::RefreshCachedChildFilterState

Source/Editor/Kismet/Public/SSCSEditor.h, строка 474 · prototype

```
UE_API void FSCSEditorTreeNode::RefreshCachedChildFilterState(bool bUpdateParent)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045764)

Комментарий исходника

```
Updates the EFilteredState::ChildMatches flag, based off of children's current state
```

<a id="sym-1047891"></a>

## FSCSEditorTreeNode::ApplyFilteredStateToParent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 476 · prototype

```
UE_API void FSCSEditorTreeNode::ApplyFilteredStateToParent()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045765)

Комментарий исходника

```
Used to update the EFilteredState::ChildMatches flag for parent nodes, when this item's filtration state has changed
```

<a id="sym-1047892"></a>

## FSCSEditorTreeNodeComponentBase::FSCSEditorTreeNodeComponentBase

Source/Editor/Kismet/Public/SSCSEditor.h, строка 514 · function

```
FSCSEditorTreeNodeComponentBase::FSCSEditorTreeNodeComponentBase()
```

AST · строки 514–517

```
515 Инициализирует — : FSCSEditorTreeNode(FSCSEditorTreeNode::ComponentNode)
516 Пустое тело функции.
```

<a id="sym-1047893"></a>

## FSCSEditorTreeNodeComponentBase::GetVariableName

Source/Editor/Kismet/Public/SSCSEditor.h, строка 521 · prototype

```
UE_API FName FSCSEditorTreeNodeComponentBase::GetVariableName() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045782)

Комментарий исходника

```
FSCSEditorTreeNode interface
```

<a id="sym-1047894"></a>

## FSCSEditorTreeNodeComponentBase::GetDisplayString

Source/Editor/Kismet/Public/SSCSEditor.h, строка 522 · prototype

```
UE_API FString FSCSEditorTreeNodeComponentBase::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045783)

<a id="sym-1047895"></a>

## FSCSEditorTreeNodeComponentBase::CanRename

Source/Editor/Kismet/Public/SSCSEditor.h, строка 523 · function

```
bool FSCSEditorTreeNodeComponentBase::CanRename() const
```

AST · строки 523–523

```
523 Возвращает !IsInheritedComponent() && !IsDefaultSceneRoot()
```

<a id="sym-1047896"></a>

## FSCSEditorTreeNodeComponentBase::CanDelete

Source/Editor/Kismet/Public/SSCSEditor.h, строка 524 · function

```
bool FSCSEditorTreeNodeComponentBase::CanDelete() const
```

AST · строки 524–524

```
524 Возвращает !IsInheritedComponent() && !IsDefaultSceneRoot()
```

<a id="sym-1047897"></a>

## FSCSEditorTreeNodeComponentBase::CanReparent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 525 · prototype

```
UE_API bool FSCSEditorTreeNodeComponentBase::CanReparent() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045784)

<a id="sym-1047898"></a>

## FSCSEditorTreeNodeComponentBase::GetBlueprint

Source/Editor/Kismet/Public/SSCSEditor.h, строка 526 · prototype

```
UE_API UBlueprint * FSCSEditorTreeNodeComponentBase::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045785)

<a id="sym-1047899"></a>

## FSCSEditorTreeNodeComponentBase::GetChildActorNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 527 · prototype

```
UE_API FSCSEditorChildActorNodePtrType FSCSEditorTreeNodeComponentBase::GetChildActorNode()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045786)

<a id="sym-1047900"></a>

## FSCSEditorTreeNodeComponentBase::MatchesFilterType

Source/Editor/Kismet/Public/SSCSEditor.h, строка 528 · prototype

```
UE_API bool FSCSEditorTreeNodeComponentBase::MatchesFilterType(const UClass * InFilterType) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045787)

<a id="sym-1047901"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::FSCSEditorTreeNodeInstancedInheritedComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 548 · prototype

```
UE_API FSCSEditorTreeNodeInstancedInheritedComponent::FSCSEditorTreeNodeInstancedInheritedComponent(AActor * Owner,UActorComponent * InComponentTemplate)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045788)

Комментарий исходника

```
Constructs a wrapper around a component template not contained within an SCS tree node (e.g. "native" components).

@param InComponentTemplate The component template represented by this object.
```

<a id="sym-1047902"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::IsNativeComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 551 · prototype

```
UE_API bool FSCSEditorTreeNodeInstancedInheritedComponent::IsNativeComponent() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045789)

Комментарий исходника

```
FSCSEditorTreeNode public interface
```

<a id="sym-1047903"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::IsRootComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 552 · prototype

```
UE_API bool FSCSEditorTreeNodeInstancedInheritedComponent::IsRootComponent() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045790)

<a id="sym-1047904"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::IsInheritedSCSNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 553 · prototype

```
UE_API bool FSCSEditorTreeNodeInstancedInheritedComponent::IsInheritedSCSNode() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045791)

<a id="sym-1047905"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::IsInstanced

Source/Editor/Kismet/Public/SSCSEditor.h, строка 554 · function

```
bool FSCSEditorTreeNodeInstancedInheritedComponent::IsInstanced() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 554–554

```
554 Возвращает true
```

<a id="sym-1047906"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::IsInheritedComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 555 · function

```
bool FSCSEditorTreeNodeInstancedInheritedComponent::IsInheritedComponent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 555–555

```
555 Возвращает true
```

<a id="sym-1047907"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::IsDefaultSceneRoot

Source/Editor/Kismet/Public/SSCSEditor.h, строка 556 · prototype

```
UE_API bool FSCSEditorTreeNodeInstancedInheritedComponent::IsDefaultSceneRoot() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045792)

<a id="sym-1047908"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::CanEdit

Source/Editor/Kismet/Public/SSCSEditor.h, строка 557 · prototype

```
UE_API bool FSCSEditorTreeNodeInstancedInheritedComponent::CanEdit() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045793)

<a id="sym-1047909"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::GetDisplayName

Source/Editor/Kismet/Public/SSCSEditor.h, строка 558 · prototype

```
UE_API FText FSCSEditorTreeNodeInstancedInheritedComponent::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045794)

<a id="sym-1047910"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::FSCSEditorTreeNodeInstanceAddedComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 576 · prototype

```
UE_API FSCSEditorTreeNodeInstanceAddedComponent::FSCSEditorTreeNodeInstanceAddedComponent(AActor * Owner,UActorComponent * InComponentTemplate)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045795)

Комментарий исходника

```
Constructs a wrapper around a component template not contained within an SCS tree node (e.g. "native" components).

@param InComponentTemplate The component template represented by this object.
```

<a id="sym-1047911"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::IsRootComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 579 · prototype

```
UE_API bool FSCSEditorTreeNodeInstanceAddedComponent::IsRootComponent() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045796)

Комментарий исходника

```
FSCSEditorTreeNode public interface
```

<a id="sym-1047912"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::IsInstanced

Source/Editor/Kismet/Public/SSCSEditor.h, строка 580 · function

```
bool FSCSEditorTreeNodeInstanceAddedComponent::IsInstanced() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 580–580

```
580 Возвращает true
```

<a id="sym-1047913"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::IsUserInstancedComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 581 · function

```
bool FSCSEditorTreeNodeInstanceAddedComponent::IsUserInstancedComponent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 581–581

```
581 Возвращает true
```

<a id="sym-1047914"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::IsDefaultSceneRoot

Source/Editor/Kismet/Public/SSCSEditor.h, строка 582 · prototype

```
UE_API bool FSCSEditorTreeNodeInstanceAddedComponent::IsDefaultSceneRoot() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045797)

<a id="sym-1047915"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::CanEdit

Source/Editor/Kismet/Public/SSCSEditor.h, строка 583 · function

```
bool FSCSEditorTreeNodeInstanceAddedComponent::CanEdit() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 583–583

```
583 Возвращает true
```

<a id="sym-1047916"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::GetVariableName

Source/Editor/Kismet/Public/SSCSEditor.h, строка 584 · function

```
FName FSCSEditorTreeNodeInstanceAddedComponent::GetVariableName() const
```

AST · строки 584–584

```
584 Возвращает NAME_None
```

<a id="sym-1047917"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::GetDisplayString

Source/Editor/Kismet/Public/SSCSEditor.h, строка 585 · prototype

```
UE_API FString FSCSEditorTreeNodeInstanceAddedComponent::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045798)

<a id="sym-1047918"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::GetDisplayName

Source/Editor/Kismet/Public/SSCSEditor.h, строка 586 · prototype

```
UE_API FText FSCSEditorTreeNodeInstanceAddedComponent::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045799)

<a id="sym-1047919"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::OnCompleteRename

Source/Editor/Kismet/Public/SSCSEditor.h, строка 587 · prototype

```
UE_API void FSCSEditorTreeNodeInstanceAddedComponent::OnCompleteRename(const FText & InNewName)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045801)

<a id="sym-1047920"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::RemoveMeAsChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 592 · prototype

```
UE_API void FSCSEditorTreeNodeInstanceAddedComponent::RemoveMeAsChild()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045800)

Комментарий исходника

```
FSCSEditorTreeNode protected interface
```

<a id="sym-1047921"></a>

## FSCSEditorTreeNodeComponent::FSCSEditorTreeNodeComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 612 · prototype

```
UE_API FSCSEditorTreeNodeComponent::FSCSEditorTreeNodeComponent(class USCS_Node * InSCSNode,bool bInIsInherited=false)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045802)

Комментарий исходника

```
Constructs a wrapper around a component template contained within an SCS tree node.

@param InSCSNode The SCS tree node represented by this object.
@param bInIsInherited Whether or not the SCS tree node is inherited from a parent Blueprint class.
```

<a id="sym-1047922"></a>

## FSCSEditorTreeNodeComponent::FSCSEditorTreeNodeComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 619 · prototype

```
UE_API FSCSEditorTreeNodeComponent::FSCSEditorTreeNodeComponent(UActorComponent * InComponentTemplate)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045803)

Комментарий исходника

```
Constructs a wrapper around a component template not contained within an SCS tree node (e.g. "native" components).

@param InComponentTemplate The component template represented by this object.
```

<a id="sym-1047923"></a>

## FSCSEditorTreeNodeComponent::IsNativeComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 623 · prototype

```
UE_API bool FSCSEditorTreeNodeComponent::IsNativeComponent() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045804)

Комментарий исходника

```
FSCSEditorTreeNode public interface
```

<a id="sym-1047924"></a>

## FSCSEditorTreeNodeComponent::IsRootComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 624 · prototype

```
UE_API bool FSCSEditorTreeNodeComponent::IsRootComponent() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045805)

<a id="sym-1047925"></a>

## FSCSEditorTreeNodeComponent::IsInheritedSCSNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 625 · prototype

```
UE_API bool FSCSEditorTreeNodeComponent::IsInheritedSCSNode() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045806)

<a id="sym-1047926"></a>

## FSCSEditorTreeNodeComponent::IsDefaultSceneRoot

Source/Editor/Kismet/Public/SSCSEditor.h, строка 626 · prototype

```
UE_API bool FSCSEditorTreeNodeComponent::IsDefaultSceneRoot() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045807)

<a id="sym-1047927"></a>

## FSCSEditorTreeNodeComponent::CanEdit

Source/Editor/Kismet/Public/SSCSEditor.h, строка 627 · prototype

```
UE_API bool FSCSEditorTreeNodeComponent::CanEdit() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045808)

<a id="sym-1047928"></a>

## FSCSEditorTreeNodeComponent::GetDisplayName

Source/Editor/Kismet/Public/SSCSEditor.h, строка 628 · prototype

```
UE_API FText FSCSEditorTreeNodeComponent::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045809)

<a id="sym-1047929"></a>

## FSCSEditorTreeNodeComponent::GetSCSNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 629 · prototype

```
UE_API class USCS_Node * FSCSEditorTreeNodeComponent::GetSCSNode() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045810)

<a id="sym-1047930"></a>

## FSCSEditorTreeNodeComponent::OnCompleteRename

Source/Editor/Kismet/Public/SSCSEditor.h, строка 630 · prototype

```
UE_API void FSCSEditorTreeNodeComponent::OnCompleteRename(const FText & InNewName)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045813)

<a id="sym-1047931"></a>

## FSCSEditorTreeNodeComponent::RemoveMeAsChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 635 · prototype

```
UE_API void FSCSEditorTreeNodeComponent::RemoveMeAsChild()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045814)

Комментарий исходника

```
FSCSEditorTreeNode protected interface
```

<a id="sym-1047932"></a>

## FSCSEditorTreeNodeComponent::GetOrCreateEditableObjectForBlueprint

Source/Editor/Kismet/Public/SSCSEditor.h, строка 636 · prototype

```
UE_API UObject * FSCSEditorTreeNodeComponent::GetOrCreateEditableObjectForBlueprint(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045811)

<a id="sym-1047933"></a>

## FSCSEditorTreeNodeComponent::INTERNAL_GetOverridenComponentTemplate

Source/Editor/Kismet/Public/SSCSEditor.h, строка 640 · prototype

```
UE_API UActorComponent * FSCSEditorTreeNodeComponent::INTERNAL_GetOverridenComponentTemplate(UBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045815)

Комментарий исходника

```
Get overridden template component, specialized in given blueprint
```

<a id="sym-1047934"></a>

## FSCSEditorTreeNodeActorBase::FSCSEditorTreeNodeActorBase

Source/Editor/Kismet/Public/SSCSEditor.h, строка 653 · function

```
FSCSEditorTreeNodeActorBase::FSCSEditorTreeNodeActorBase(FSCSEditorTreeNode::ENodeType InNodeType,AActor * InActor)
```

AST · строки 653–657

```
654 Инициализирует — : FSCSEditorTreeNode(InNodeType)
656 Вызывает SetObject(InActor)
```

<a id="sym-1047935"></a>

## FSCSEditorTreeNodeActorBase::GetOwnerNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 659 · prototype

```
UE_API FSCSEditorTreeNodePtrType FSCSEditorTreeNodeActorBase::GetOwnerNode() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045816)

<a id="sym-1047936"></a>

## FSCSEditorTreeNodeActorBase::SetOwnerNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 660 · prototype

```
UE_API void FSCSEditorTreeNodeActorBase::SetOwnerNode(FSCSEditorTreeNodePtrType NewOwnerNode)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045817)

<a id="sym-1047937"></a>

## FSCSEditorTreeNodeActorBase::GetSceneRootNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 662 · prototype

```
UE_API FSCSEditorTreeNodePtrType FSCSEditorTreeNodeActorBase::GetSceneRootNode() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045818)

<a id="sym-1047938"></a>

## FSCSEditorTreeNodeActorBase::SetSceneRootNode

Source/Editor/Kismet/Public/SSCSEditor.h, строка 663 · prototype

```
UE_API void FSCSEditorTreeNodeActorBase::SetSceneRootNode(FSCSEditorTreeNodePtrType NewSceneRootNode)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045819)

<a id="sym-1047939"></a>

## FSCSEditorTreeNodeActorBase::GetComponentNodes

Source/Editor/Kismet/Public/SSCSEditor.h, строка 666 · prototype

```
UE_API const TArray<FSCSEditorTreeNodePtrType> & FSCSEditorTreeNodeActorBase::GetComponentNodes() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045820)

Комментарий исходника

```
Returns the set of root nodes
```

<a id="sym-1047940"></a>

## FSCSEditorTreeNodeActorBase::GetNodeID

Source/Editor/Kismet/Public/SSCSEditor.h, строка 669 · prototype

```
UE_API FName FSCSEditorTreeNodeActorBase::GetNodeID() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045821)

Комментарий исходника

```
FSCSEditorTreeNode public interface
```

<a id="sym-1047941"></a>

## FSCSEditorTreeNodeActorBase::IsInstanced

Source/Editor/Kismet/Public/SSCSEditor.h, строка 670 · prototype

```
UE_API bool FSCSEditorTreeNodeActorBase::IsInstanced() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045822)

<a id="sym-1047942"></a>

## FSCSEditorTreeNodeActorBase::CanEdit

Source/Editor/Kismet/Public/SSCSEditor.h, строка 671 · function

```
bool FSCSEditorTreeNodeActorBase::CanEdit() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 671–671

```
671 Возвращает true
```

<a id="sym-1047943"></a>

## FSCSEditorTreeNodeActorBase::AddChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 672 · prototype

```
UE_API void FSCSEditorTreeNodeActorBase::AddChild(FSCSEditorTreeNodePtrType InChildNodePtr)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045823)

<a id="sym-1047944"></a>

## FSCSEditorTreeNodeActorBase::RemoveChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 673 · prototype

```
UE_API void FSCSEditorTreeNodeActorBase::RemoveChild(FSCSEditorTreeNodePtrType InChildNodePtr)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045824)

<a id="sym-1047945"></a>

## FSCSEditorTreeNodeActorBase::GetBlueprint

Source/Editor/Kismet/Public/SSCSEditor.h, строка 674 · prototype

```
UE_API UBlueprint * FSCSEditorTreeNodeActorBase::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045825)

<a id="sym-1047946"></a>

## FSCSEditorTreeNodeRootActor::FSCSEditorTreeNodeRootActor

Source/Editor/Kismet/Public/SSCSEditor.h, строка 692 · function

```
FSCSEditorTreeNodeRootActor::FSCSEditorTreeNodeRootActor(AActor * InActor,bool bInAllowRename)
```

AST · строки 692–697

```
693 Инициализирует — : FSCSEditorTreeNodeActorBase(FSCSEditorTreeNode::RootActorNode, InActor) , bAllowRename(bInAllowRename) , CachedFilterType(nullptr)
696 Пустое тело функции.
```

<a id="sym-1047947"></a>

## FSCSEditorTreeNodeRootActor::CanRename

Source/Editor/Kismet/Public/SSCSEditor.h, строка 700 · function

```
bool FSCSEditorTreeNodeRootActor::CanRename() const
```

AST · строки 700–700

```
700 Возвращает bAllowRename
```

<a id="sym-1047948"></a>

## FSCSEditorTreeNodeRootActor::OnCompleteRename

Source/Editor/Kismet/Public/SSCSEditor.h, строка 701 · prototype

```
UE_API void FSCSEditorTreeNodeRootActor::OnCompleteRename(const FText & InNewName)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045826)

<a id="sym-1047949"></a>

## FSCSEditorTreeNodeRootActor::AddChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 702 · prototype

```
UE_API void FSCSEditorTreeNodeRootActor::AddChild(FSCSEditorTreeNodePtrType InChildNodePtr)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045827)

<a id="sym-1047950"></a>

## FSCSEditorTreeNodeRootActor::RemoveChild

Source/Editor/Kismet/Public/SSCSEditor.h, строка 703 · prototype

```
UE_API void FSCSEditorTreeNodeRootActor::RemoveChild(FSCSEditorTreeNodePtrType InChildNodePtr)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045828)

<a id="sym-1047951"></a>

## FSCSEditorTreeNodeRootActor::RefreshFilteredState

Source/Editor/Kismet/Public/SSCSEditor.h, строка 704 · prototype

```
UE_API bool FSCSEditorTreeNodeRootActor::RefreshFilteredState(const UClass * InFilterType,const TArray<FString> & InFilterTerms,bool bRecursive)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045831)

<a id="sym-1047952"></a>

## FSCSEditorTreeNodeChildActor::FSCSEditorTreeNodeChildActor

Source/Editor/Kismet/Public/SSCSEditor.h, строка 718 · function

```
FSCSEditorTreeNodeChildActor::FSCSEditorTreeNodeChildActor(AActor * InActor)
```

AST · строки 718–721

```
719 Инициализирует — : FSCSEditorTreeNodeActorBase(FSCSEditorTreeNode::ChildActorNode, InActor)
720 Пустое тело функции.
```

<a id="sym-1047953"></a>

## FSCSEditorTreeNodeChildActor::IsFlaggedForFiltration

Source/Editor/Kismet/Public/SSCSEditor.h, строка 724 · prototype

```
UE_API bool FSCSEditorTreeNodeChildActor::IsFlaggedForFiltration() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045832)

Комментарий исходника

```
FSCSEditorTreeNode public interface
```

<a id="sym-1047954"></a>

## FSCSEditorTreeNodeChildActor::GetChildActorComponent

Source/Editor/Kismet/Public/SSCSEditor.h, строка 727 · prototype

```
UE_API UChildActorComponent * FSCSEditorTreeNodeChildActor::GetChildActorComponent() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045833)

<a id="sym-1047955"></a>

## FSCSEditorTreeNodeSeparator::FSCSEditorTreeNodeSeparator

Source/Editor/Kismet/Public/SSCSEditor.h, строка 733 · function

```
FSCSEditorTreeNodeSeparator::FSCSEditorTreeNodeSeparator()
```

AST · строки 733–736

```
734 Инициализирует — : FSCSEditorTreeNode(FSCSEditorTreeNode::SeparatorNode)
735 Пустое тело функции.
```

<a id="sym-1047956"></a>

## FSCSEditorTreeNodeSeparator::GetBlueprint

Source/Editor/Kismet/Public/SSCSEditor.h, строка 739 · function

```
UBlueprint * FSCSEditorTreeNodeSeparator::GetBlueprint() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 739–739

```
739 Возвращает nullptr
```

<a id="sym-1047957"></a>

## FSCSEditorTreeNodeSeparator::MatchesFilterType

Source/Editor/Kismet/Public/SSCSEditor.h, строка 740 · prototype

```
UE_API bool FSCSEditorTreeNodeSeparator::MatchesFilterType(const UClass * InFilterType) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045834)

<a id="sym-1047958"></a>

## FSCSEditorTreeNodeSeparator::AddFilteredComponentType

Source/Editor/Kismet/Public/SSCSEditor.h, строка 744 · prototype

```
UE_API void FSCSEditorTreeNodeSeparator::AddFilteredComponentType(const TSubclassOf<UActorComponent> & InFilteredType)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045835)

Комментарий исходника

```
If the given type matches the tree view filter, the separator will also be flagged for filtration.
```

<a id="sym-1047959"></a>

## SSCS_RowWidget::GetColorTintForIcon

Source/Editor/Kismet/Public/SSCSEditor.h, строка 755 · function

```
FSlateColor SSCS_RowWidget::GetColorTintForIcon(FSCSEditorTreeNodePtrType InNode)
```

Возвращает результат FSCSEditorTreeNode::GetColorTintForIcon с аргументами InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–758

```
757 Возвращает FSCSEditorTreeNode::GetColorTintForIcon(InNode)
```

<a id="sym-1047960"></a>

## USubobjectEditorExtensionContext::GetSubobjectEditor

Source/Editor/Kismet/Public/SubobjectEditorExtensionContext.h, строка 24 · function

```
const TWeakPtr<SSubobjectEditor> & USubobjectEditorExtensionContext::GetSubobjectEditor() const
```

Границы Ctags · строки 24–24

```
24 Возвращает SubobjectEditor
```

<a id="sym-1047961"></a>

## FBlueprintClassFlagUtils::PropagateParentClassFlags_CompileClassLayout

Source/Editor/KismetCompiler/Internal/BlueprintClassFlagUtils.h, строка 16 · prototype

```
UE_API void FBlueprintClassFlagUtils::PropagateParentClassFlags_CompileClassLayout(UClass * Class)
```

[Разбор связанной реализации](symbols-1048.md#sym-1047964)

Комментарий исходника

```
Given a class, let it inherit class flags from its parent class. Only considers inheritable flags.
```

<a id="sym-1047962"></a>

## FBlueprintClassFlagUtils::PropagateParentClassFlags_FinishCompilingClass

Source/Editor/KismetCompiler/Internal/BlueprintClassFlagUtils.h, строка 19 · prototype

```
UE_API void FBlueprintClassFlagUtils::PropagateParentClassFlags_FinishCompilingClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1048.md#sym-1047965)

Комментарий исходника

```
Given a class, let it inherit class flags from its parent class. Only considers inheritable flags.
```

<a id="sym-1047963"></a>

## FBlueprintClassFlagUtils::AppendPropertyBasedClassFlags

Source/Editor/KismetCompiler/Internal/BlueprintClassFlagUtils.h, строка 22 · prototype

```
UE_API void FBlueprintClassFlagUtils::AppendPropertyBasedClassFlags(UClass * Class)
```

[Разбор связанной реализации](symbols-1048.md#sym-1047966)

Комментарий исходника

```
Given a class, set any class flags that are based on its properties. Does not consider parent class properties.
```

<a id="sym-1047964"></a>

## FBlueprintClassFlagUtils::PropagateParentClassFlags_CompileClassLayout

Source/Editor/KismetCompiler/Private/BlueprintClassFlagUtils.cpp, строка 8 · function

```
void FBlueprintClassFlagUtils::PropagateParentClassFlags_CompileClassLayout(UClass * Class)
```

AST · строки 8–13

```
10 Объявляет — UClass* ParentClass = Class->GetSuperClass();
11 Обновляет Class->ClassFlags операцией |= с (ParentClass->ClassFlags & CLASS_Inherit)
12 Обновляет Class->ClassCastFlags операцией |= с ParentClass->ClassCastFlags
```

<a id="sym-1047965"></a>

## FBlueprintClassFlagUtils::PropagateParentClassFlags_FinishCompilingClass

Source/Editor/KismetCompiler/Private/BlueprintClassFlagUtils.cpp, строка 15 · function

```
void FBlueprintClassFlagUtils::PropagateParentClassFlags_FinishCompilingClass(UClass * Class)
```

AST · строки 15–23

```
17 Объявляет — UClass* ParentClass = Class->GetSuperClass();
18 Обновляет Class->ClassFlags операцией &= с ~CLASS_RecompilerClear
19 Обновляет Class->ClassFlags операцией |= с (ParentClass->ClassFlags & CLASS_ScriptInherit)
20 Обновляет Class->ClassCastFlags операцией |= с ParentClass->ClassCastFlags
21 Записывает в Class->ClassConfigName значение ParentClass->ClassConfigName
22 Записывает в Class->ClassWithin значение ParentClass->ClassWithin
```

<a id="sym-1047966"></a>

## FBlueprintClassFlagUtils::AppendPropertyBasedClassFlags

Source/Editor/KismetCompiler/Private/BlueprintClassFlagUtils.cpp, строка 25 · function

```
void FBlueprintClassFlagUtils::AppendPropertyBasedClassFlags(UClass * Class)
```

AST · строки 25–59

```
27 Цикл — for (TFieldIterator<FProperty> It(Class, EFieldIteratorFlags::ExcludeSuper); It; ++It)
29   Объявляет — FProperty* Property = *It;
32   Если (Property->ContainsInstancedObjectProperty())
34     Обновляет Class->ClassFlags операцией |= с CLASS_HasInstancedReference
38   Если (Property->HasAnyPropertyFlags(CPF_Net))
41     Если (Property->HasAnyPropertyFlags(CPF_RepNotify))
43       Объявляет — UFunction* OnRepFunc = Class->FindFunctionByName(Property->RepNotifyFunc);
44       Если (OnRepFunc != NULL && OnRepFunc->NumParms == 0 && OnRepFunc->GetReturnProperty() == NULL)
47         Переходит к следующей итерации — continue;
50       Записывает в Property->RepNotifyFunc значение NAME_None
53   Если (Property->HasAnyPropertyFlags(CPF_Config))
56     Обновляет Class->ClassFlags операцией |= с CLASS_Config
```

<a id="sym-1047967"></a>

## UE::Private::GraphCompilerContext::IgnoreBlueprintDeprecationWarnings

Source/Editor/KismetCompiler/Private/EdGraphCompiler.cpp, строка 30 · function

```
bool UE::Private::GraphCompilerContext::IgnoreBlueprintDeprecationWarnings()
```

AST · строки 30–34

```
32 Объявляет — const static bool bIgnoreBpWarnings = FParse::Param(FCommandLine::Get(), TEXT("IgnoreBlueprintDeprecationWarnings"));
33 Возвращает bIgnoreBpWarnings
```

<a id="sym-1047968"></a>

## FGraphCompilerContext::ValidateLink

Source/Editor/KismetCompiler/Private/EdGraphCompiler.cpp, строка 41 · function

```
void FGraphCompilerContext::ValidateLink(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 41–53

```
43 Объявляет — const bool bPinDirectionsValid = ((PinA->Direction == EGPD_Input) && (PinB->Direction == EGPD_Output)) || ((PinA->Direction == EGPD_Output) && (PinB->Direction == EGPD_Input));
44 Если (!bPinDirectionsValid)
46   Вызывает MessageLog.Error(TEXT("Direction mismatch between pins @@ and @@"), PinA, PinB)
49 Если (PinA->GetOwningNodeUnchecked() == PinB->GetOwningNodeUnchecked())
51   Вызывает MessageLog.Error(TEXT("Pins @@ and @@ on the same node @@ are connected to each other, creating a loop."), PinA, PinB, PinA->GetOwningNode())
```

<a id="sym-1047969"></a>

## FGraphCompilerContext::ValidatePin

Source/Editor/KismetCompiler/Private/EdGraphCompiler.cpp, строка 56 · function

```
void FGraphCompilerContext::ValidatePin(const UEdGraphPin * Pin) const
```

AST · строки 56–85

```
58 Если (!Pin || !Pin->GetOwningNodeUnchecked())
60   Вызывает MessageLog.Error( *FText::Format( NSLOCTEXT("EdGraphCompiler", "PinWrongOuterErrorFmt", "Blueprint is corrupted! Pin '{0}' has wrong outer '{1}'."), FText::FromString(Pin ? *Pin->GetName() : TEXT("UNKNOWN")), FText::FromString((Pin && Pin->GetOuter()) ? *Pin->GetOuter()->GetName() : TEXT("NULL")) ).ToString(), Pin )
68   Завершает вызов без значения
71 Объявляет — const int32 ErrorNum = MessageLog.NumErrors;
74 Цикл — for (int32 LinkIndex = 0; (LinkIndex < Pin->LinkedTo.Num()) && (ErrorNum == MessageLog.NumErrors); ++LinkIndex)
76   Если (const UEdGraphPin* OtherPin = Pin->LinkedTo[LinkIndex])
78     Вызывает ValidateLink(Pin, OtherPin)
80   Иначе
82     Вызывает MessageLog.Error(*NSLOCTEXT("EdGraphCompiler", "PinLinkIsNull Error", "Null or missing pin linked to @@").ToString(), Pin)
```

<a id="sym-1047970"></a>

## FGraphCompilerContext::ValidateNode

Source/Editor/KismetCompiler/Private/EdGraphCompiler.cpp, строка 88 · function

```
void FGraphCompilerContext::ValidateNode(const UEdGraphNode * Node) const
```

AST · строки 88–130

```
90 Объявляет — const bool bIsNodeDeprecated = Node->IsDeprecated();
91 Если (bIsNodeDeprecated || Node->HasDeprecatedReference())
93   Объявляет — EEdGraphNodeDeprecationType ResponseType = bIsNodeDeprecated ? EEdGraphNodeDeprecationType::NodeTypeIsDeprecated : EEdGraphNodeDeprecationType::NodeHasDeprecatedReference;
94   Объявляет — FEdGraphNodeDeprecationResponse Response = Node->GetDeprecationResponse(ResponseType);
95   Если (Response.MessageType != EEdGraphNodeDeprecationMessageType::None && !Response.MessageText.IsEmpty())
97     Выбор ветви — switch (Response.MessageType)
99       Ветка EEdGraphNodeDeprecationMessageType::Warning
100         Если (LIKELY(!UE::Private::GraphCompilerContext::IgnoreBlueprintDeprecationWarnings()))
102           Вызывает MessageLog.Warning(*Response.MessageText.ToString(), Node)
103           Выходит из ближайшего цикла или switch — break;
106       Ветка EEdGraphNodeDeprecationMessageType::Note
107         Вызывает MessageLog.Note(*Response.MessageText.ToString(), Node)
108         Выходит из ближайшего цикла или switch — break;
113 Цикл — for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); ++PinIndex)
115   Если (const UEdGraphPin* Pin = Node->Pins[PinIndex])
117     Объявляет — UEdGraphNode* OwningNode = Pin->GetOwningNodeUnchecked();
118     Если (OwningNode != Node)
120       Вызывает MessageLog.Error(*NSLOCTEXT("EdGraphCompiler", "WrongPinsOwner_Error", "The pin @@ has outer @@, but it's used in @@").ToString(), Pin, OwningNode, Node)
122     Иначе
124       Вызывает ValidatePin(Pin)
129 Вызывает Node->ValidateNodeDuringCompilation(MessageLog)
```

<a id="sym-1047971"></a>

## FGraphCompilerContext::ValidateGraphIsWellFormed

Source/Editor/KismetCompiler/Private/EdGraphCompiler.cpp, строка 134 · function

```
bool FGraphCompilerContext::ValidateGraphIsWellFormed(UEdGraph * Graph) const
```

AST · строки 134–154

```
136 Объявляет — int32 SavedErrorCount = MessageLog.NumErrors;
138 Цикл — for (int32 NodeIndex = 0; NodeIndex < Graph->Nodes.Num(); ++NodeIndex)
140   Объявляет — const UEdGraphNode* Node = Graph->Nodes[NodeIndex];
141   Если ( Node )
143     Вызывает ValidateNode(Node)
145   Иначе
148     Вызывает Graph->Nodes.RemoveAt(NodeIndex)
149     Операция — NodeIndex--
153 Возвращает SavedErrorCount == MessageLog.NumErrors
```

<a id="sym-1047972"></a>

## FGraphCompilerContext::FindNodeByClass

Source/Editor/KismetCompiler/Private/EdGraphCompiler.cpp, строка 156 · function

```
UEdGraphNode * FGraphCompilerContext::FindNodeByClass(const UEdGraph * Graph,TSubclassOf<UEdGraphNode> NodeClass,bool bExpectedUnique) const
```

AST · строки 156–184

```
158 Объявляет — UEdGraphNode* FirstResultNode = NULL;
160 Цикл — for (int32 NodeIndex = 0; NodeIndex < Graph->Nodes.Num(); ++NodeIndex)
162   Объявляет — UEdGraphNode* Node = Graph->Nodes[NodeIndex];
163   Если (Node->IsA(NodeClass))
165     Если (bExpectedUnique)
167       Если (FirstResultNode == NULL)
169         Записывает в FirstResultNode значение Node
171       Иначе
173         Вызывает MessageLog.Error(*FString::Printf(TEXT("Expected only one %s node in graph @@, but found both @@ and @@"), *(NodeClass->GetName())), Graph, FirstResultNode, Node)
176     Иначе
178       Возвращает Node
183 Возвращает FirstResultNode
```

<a id="sym-1047973"></a>

## FGraphCompilerContext::PruneIsolatedNodes

Source/Editor/KismetCompiler/Private/EdGraphCompiler.cpp, строка 187 · function

```
void FGraphCompilerContext::PruneIsolatedNodes(const TArray<UEdGraphNode * > & RootSet,TArray<UEdGraphNode * > & GraphNodes)
```

AST · строки 187–216

```
189 Объявляет — FEdGraphUtilities::FNodeVisitor Visitor;
191 Цикл — for (TArray<UEdGraphNode*>::TConstIterator It(RootSet); It; ++It)
193   Объявляет — UEdGraphNode* RootNode = *It;
194   Вызывает Visitor.TraverseNodes(RootNode)
197 Цикл — for (int32 NodeIndex = 0; NodeIndex < GraphNodes.Num(); ++NodeIndex)
199   Объявляет — UEdGraphNode* Node = GraphNodes[NodeIndex];
200   Если (!Visitor.VisitedNodes.Contains(Node))
202     Если (!CanIgnoreNode(Node))
208     Если (!ShouldForceKeepNode(Node))
210       Вызывает Node->BreakAllNodeLinks()
211       Вызывает GraphNodes.RemoveAtSwap(NodeIndex)
212       Операция — --NodeIndex
```

<a id="sym-1047974"></a>

## FGraphCompilerContext::CreateExecutionSchedule

Source/Editor/KismetCompiler/Private/EdGraphCompiler.cpp, строка 222 · function

```
void FGraphCompilerContext::CreateExecutionSchedule(const TArray<UEdGraphNode * > & GraphNodes,TArray<UEdGraphNode * > & LinearExecutionSchedule) const
```

AST · строки 222–314

```
224 Объявляет — TArray<UEdGraphNode*> NodesWithNoEdges;
225 Объявляет — TMap<UEdGraphNode*, int32> NumIncomingEdges;
226 Объявляет — int32 TotalGraphEdgesLeft = 0;
229 Цикл — for (int32 NodeIndex = 0; NodeIndex < GraphNodes.Num(); ++NodeIndex)
231   Объявляет — UEdGraphNode* Node = GraphNodes[NodeIndex];
233   Объявляет — const int32 NumEdges = CountIncomingEdges(Node);
234   Вызывает NumIncomingEdges.Add(Node, NumEdges)
235   Обновляет TotalGraphEdgesLeft операцией += с NumEdges
237   Если (NumEdges == 0)
239     Вызывает NodesWithNoEdges.Add(Node)
244 Цикл с условием — while (NodesWithNoEdges.Num() > 0)
247   Объявляет — UEdGraphNode* Node = NodesWithNoEdges[0];
248   Вызывает NodesWithNoEdges.RemoveAtSwap(0)
249   Вызывает LinearExecutionSchedule.Add(Node)
252   Цикл — for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); ++PinIndex)
254     Объявляет — UEdGraphPin* OutPin = Node->Pins[PinIndex];
255     Если ((OutPin->Direction == EGPD_Output) && PinIsImportantForDependancies(OutPin))
257       Цикл — for (int32 LinkIndex = 0; LinkIndex < OutPin->LinkedTo.Num(); ++LinkIndex)
259         Объявляет — UEdGraphPin* LinkedToPin = OutPin->LinkedTo[LinkIndex];
260         Если ( !LinkedToPin )
263           Переходит к следующей итерации — continue;
266         Объявляет — UEdGraphNode* WasDependentNode = OutPin->LinkedTo[LinkIndex]->GetOwningNodeUnchecked();
267         Объявляет — int32* pNumEdgesLeft = WasDependentNode ? NumIncomingEdges.Find(WasDependentNode) : NULL;
270         Если (pNumEdgesLeft)
272           Объявляет — int32& NumEdgesLeft = *pNumEdgesLeft;
274           Если (NumEdgesLeft <= 0)
276             Вызывает MessageLog.Error(TEXT("Internal compiler error inside CreateExecutionSchedule (site 1); there is an issue with node/pin manipulation that was performed in this graph, please contact the Blueprints team!"))
277             Вызывает LinearExecutionSchedule.Empty()
278             Завершает вызов без значения
280           Операция — NumEdgesLeft--
281           Операция — TotalGraphEdgesLeft--
284           Если (NumEdgesLeft == 0)
286             Вызывает NodesWithNoEdges.Add(WasDependentNode)
289         Иначе
291           Вызывает MessageLog.Error(TEXT("Internal compiler error inside CreateExecutionSchedule (site 2); there is an issue with node/pin manipulation that was performed in this graph, please contact the Blueprints team!"))
292           Вызывает LinearExecutionSchedule.Empty()
293           Завершает вызов без значения
302 Если (TotalGraphEdgesLeft > 0)
305   Цикл — for (TMap<UEdGraphNode*, int32>::TIterator It(NumIncomingEdges); It; ++It)
308     Если (It.Value() > 0)
310       Вызывает MessageLog.Error(TEXT("Dependency cycle detected, preventing node @@ from being scheduled"), It.Key())
```

<a id="sym-1047975"></a>

## UE::KismetCompiler::CastingUtils::MakeImplicitCastTerminal

Source/Editor/KismetCompiler/Private/KismetCastingUtils.cpp, строка 31 · function

```
FBPTerminal * UE::KismetCompiler::CastingUtils::MakeImplicitCastTerminal(FKismetFunctionContext & Context,UEdGraphPin * Net,UEdGraphNode * SourceNode)
```

AST · строки 31–42

```
33 Вызывает check(Net)
35 Объявляет — FBPTerminal* Result = Context.CreateLocalTerminal();
36 Вызывает check(Result)
38 Вызывает Result->CopyFromPin(Net, Context.NetNameMap->MakeValidName(Net, TEXT("ImplicitCast")))
39 Записывает в Result->Source значение (SourceNode ? SourceNode : Net->GetOwningNode())
41 Возвращает Result
```

<a id="sym-1047976"></a>

## UE::KismetCompiler::CastingUtils::RegisterImplicitCasts

Source/Editor/KismetCompiler/Private/KismetCastingUtils.cpp, строка 44 · function

```
void UE::KismetCompiler::CastingUtils::RegisterImplicitCasts(FKismetFunctionContext & Context)
```

AST · строки 44–107

```
46 Объявляет — auto AddCastMapping = [&Context](UEdGraphPin* DestinationPin, const FConversion& Conversion) { check(DestinationPin); FBPTerminal* NewTerm = MakeImplicitCastTerminal(Context, DestinationPin); UEdGraphNode* OwningNode = DestinationPin->GetOwningNode(); Context.ImplicitCastMap.Add(DestinationPin, FImplicitCastParams{Conversion, NewTerm, OwningNode}); };
58 Перебор — for (const auto& It : Context.NetMap)
60   Объявляет — UEdGraphPin* CurrentPin = It.Key;
61   Вызывает check(CurrentPin)
63   Объявляет — bool bIsConnectedOutput = (CurrentPin->Direction == EGPD_Output) && (CurrentPin->LinkedTo.Num() > 0);
66   Объявляет — bool bIsConnectedInput = (CurrentPin->Direction == EGPD_Input) && (CurrentPin->LinkedTo.Num() > 0);
69   Если (bIsConnectedOutput)
71     Перебор — for (UEdGraphPin* DestinationPin : CurrentPin->LinkedTo)
73       Вызывает check(DestinationPin)
75       Если (Context.ImplicitCastMap.Contains(DestinationPin))
77         Переходит к следующей итерации — continue;
80       Объявляет — FConversion Conversion = GetFloatingPointConversion(*CurrentPin, *DestinationPin);
81       Если (Conversion.Type != FloatingPointCastType::None)
83         Вызывает AddCastMapping(DestinationPin, Conversion)
87   Иначе
87     Если (bIsConnectedInput)
89       Если (Context.ImplicitCastMap.Contains(CurrentPin))
91         Переходит к следующей итерации — continue;
94       Если (CurrentPin->LinkedTo.Num() > 0)
96         Объявляет — const UEdGraphPin* SourcePin = CurrentPin->LinkedTo[0];
97         Вызывает check(SourcePin)
99         Объявляет — FConversion Conversion = GetFloatingPointConversion(*SourcePin, *CurrentPin);
100         Если (Conversion.Type != FloatingPointCastType::None)
102           Вызывает AddCastMapping(CurrentPin, Conversion)
```

<a id="sym-1047977"></a>

## UE::KismetCompiler::CastingUtils::RegisterImplicitCasts::__anon8e285cd40102

Source/Editor/KismetCompiler/Private/KismetCastingUtils.cpp, строка 47 · function

```
UE::KismetCompiler::CastingUtils::RegisterImplicitCasts::__anon8e285cd40102(UEdGraphPin* DestinationPin, const FConversion& Conversion)
```

Лямбда AST · строки 47–54

```
46 Захват лямбды — [&Context]
48 Вызывает check(DestinationPin)
50 Объявляет — FBPTerminal* NewTerm = MakeImplicitCastTerminal(Context, DestinationPin);
51 Объявляет — UEdGraphNode* OwningNode = DestinationPin->GetOwningNode();
53 Вызывает Context.ImplicitCastMap.Add(DestinationPin, FImplicitCastParams{Conversion, NewTerm, OwningNode})
```

<a id="sym-1047978"></a>

## UE::KismetCompiler::CastingUtils::InsertImplicitCastStatement

Source/Editor/KismetCompiler/Private/KismetCastingUtils.cpp, строка 109 · function

```
void UE::KismetCompiler::CastingUtils::InsertImplicitCastStatement(FKismetFunctionContext & Context,const FImplicitCastParams & CastParams,FBPTerminal * RHSTerm)
```

AST · строки 109–145

```
111 Вызывает check(RHSTerm)
112 Вызывает check(CastParams.TargetTerminal)
113 Вызывает check(CastParams.TargetNode)
115 Объявляет — EKismetCompiledStatementType CompiledStatementType = {};
116 Объявляет — UFunction* FunctionToCall = nullptr;
118 Выбор ветви — switch (CastParams.Conversion.Type)
120   Ветка FloatingPointCastType::FloatToDouble
121     Записывает в CompiledStatementType значение KCST_FloatToDoubleCast
122     Выходит из ближайшего цикла или switch — break;
124   Ветка FloatingPointCastType::DoubleToFloat
125     Записывает в CompiledStatementType значение KCST_DoubleToFloatCast
126     Выходит из ближайшего цикла или switch — break;
128   Ветка FloatingPointCastType::Container
129   Ветка FloatingPointCastType::Struct
130     Записывает в CompiledStatementType значение KCST_CallFunction
131     Записывает в FunctionToCall значение CastParams.Conversion.Function
132     Вызывает check(FunctionToCall)
133     Выходит из ближайшего цикла или switch — break;
135   Ветка default
136     Вызывает check(false)
137     Выходит из ближайшего цикла или switch — break;
140 Объявляет — FBlueprintCompiledStatement& CastStatement = Context.AppendStatementForNode(CastParams.TargetNode);
141 Записывает в CastStatement.Type значение CompiledStatementType
142 Записывает в CastStatement.FunctionToCall значение FunctionToCall
143 Записывает в CastStatement.LHS значение CastParams.TargetTerminal
144 Вызывает CastStatement.RHS.Add(RHSTerm)
```

<a id="sym-1047979"></a>

## UE::KismetCompiler::CastingUtils::InsertImplicitCastStatement

Source/Editor/KismetCompiler/Private/KismetCastingUtils.cpp, строка 147 · function

```
FBPTerminal * UE::KismetCompiler::CastingUtils::InsertImplicitCastStatement(FKismetFunctionContext & Context,UEdGraphPin * DestinationPin,FBPTerminal * RHSTerm)
```

AST · строки 147–168

```
149 Вызывает check(DestinationPin)
150 Вызывает check(RHSTerm)
152 Объявляет — FBPTerminal* Result = nullptr;
154 Объявляет — const FImplicitCastParams* CastParams = Context.ImplicitCastMap.Find(DestinationPin);
157 Если (CastParams != nullptr)
159   Вызывает InsertImplicitCastStatement(Context, *CastParams, RHSTerm)
161   Записывает в Result значение CastParams->TargetTerminal
164   Вызывает Context.ImplicitCastMap.Remove(DestinationPin)
167 Возвращает Result
```

<a id="sym-1047980"></a>

## UE::KismetCompiler::CastingUtils::RemoveRegisteredImplicitCast

Source/Editor/KismetCompiler/Private/KismetCastingUtils.cpp, строка 170 · function

```
bool UE::KismetCompiler::CastingUtils::RemoveRegisteredImplicitCast(FKismetFunctionContext & Context,const UEdGraphPin * DestinationPin)
```

AST · строки 170–177

```
172 Вызывает check(DestinationPin)
174 Объявляет — int32 RemovedCount = Context.ImplicitCastMap.Remove(DestinationPin);
176 Возвращает (RemovedCount > 0)
```

<a id="sym-1047981"></a>

## UE::KismetCompiler::CastingUtils::GetFloatingPointConversion

Source/Editor/KismetCompiler/Private/KismetCastingUtils.cpp, строка 179 · function

```
FConversion UE::KismetCompiler::CastingUtils::GetFloatingPointConversion(const UEdGraphPin & SourcePin,const UEdGraphPin & DestinationPin)
```

AST · строки 179–296

```
181 Объявляет — using namespace UE::Kismet::BlueprintTypeConversions;
183 Объявляет — UClass* BlueprintTypeConversionsClass = UBlueprintTypeConversions::StaticClass();
185 Объявляет — UFunction* ArrayConversionFunction = BlueprintTypeConversionsClass->FindFunctionByName(TEXT("ConvertArrayType"));
186 Вызывает check(ArrayConversionFunction)
188 Объявляет — UFunction* SetConversionFunction = BlueprintTypeConversionsClass->FindFunctionByName(TEXT("ConvertSetType"));
189 Вызывает check(SetConversionFunction)
191 Объявляет — UFunction* MapConversionFunction = BlueprintTypeConversionsClass->FindFunctionByName(TEXT("ConvertMapType"));
192 Вызывает check(MapConversionFunction)
194 Если (SourcePin.PinType.IsMap() && DestinationPin.PinType.IsMap())
196   Если ((SourcePin.PinType.PinValueType.TerminalCategory == UEdGraphSchema_K2::PC_Real) && (DestinationPin.PinType.PinValueType.TerminalCategory == UEdGraphSchema_K2::PC_Real))
198     Если ((SourcePin.PinType.PinValueType.TerminalSubCategory == UEdGraphSchema_K2::PC_Float) && ((DestinationPin.PinType.PinValueType.TerminalSubCategory == UEdGraphSchema_K2::PC_Double)))
200       Возвращает {FloatingPointCastType::Container, MapConversionFunction}
202     Иначе
202       Если ((SourcePin.PinType.PinValueType.TerminalSubCategory == UEdGraphSchema_K2::PC_Double) && ((DestinationPin.PinType.PinValueType.TerminalSubCategory == UEdGraphSchema_K2::PC_Float)))
204         Возвращает {FloatingPointCastType::Container, MapConversionFunction}
207   Иначе
207     Если ((SourcePin.PinType.PinValueType.TerminalCategory == UEdGraphSchema_K2::PC_Struct) && (DestinationPin.PinType.PinValueType.TerminalCategory == UEdGraphSchema_K2::PC_Struct))
209       Объявляет — UScriptStruct* SourceStruct = Cast<UScriptStruct>(SourcePin.PinType.PinValueType.TerminalSubCategoryObject.Get());
210       Объявляет — UScriptStruct* DestinationStruct = Cast<UScriptStruct>(DestinationPin.PinType.PinValueType.TerminalSubCategoryObject.Get());
212       Если (FStructConversionTable::Get().GetConversionFunction(SourceStruct, DestinationStruct).IsSet())
214         Возвращает {FloatingPointCastType::Container, MapConversionFunction}
219 Если ((SourcePin.PinType.PinCategory == UEdGraphSchema_K2::PC_Real) && (DestinationPin.PinType.PinCategory == UEdGraphSchema_K2::PC_Real))
221   Если ((SourcePin.PinType.PinSubCategory == UEdGraphSchema_K2::PC_Float) && ((DestinationPin.PinType.PinSubCategory == UEdGraphSchema_K2::PC_Double)))
223     Если (SourcePin.PinType.IsArray())
225       Возвращает {FloatingPointCastType::Container, ArrayConversionFunction}
227     Иначе
227       Если (SourcePin.PinType.IsSet())
229         Возвращает {FloatingPointCastType::Container, SetConversionFunction}
231       Иначе
231         Если (SourcePin.PinType.IsMap())
233           Возвращает {FloatingPointCastType::Container, MapConversionFunction}
235         Иначе
237           Возвращает {FloatingPointCastType::FloatToDouble, nullptr}
240   Иначе
240     Если ((SourcePin.PinType.PinSubCategory == UEdGraphSchema_K2::PC_Double) && ((DestinationPin.PinType.PinSubCategory == UEdGraphSchema_K2::PC_Float)))
242       Если (SourcePin.PinType.IsArray())
244         Возвращает {FloatingPointCastType::Container, ArrayConversionFunction}
246       Иначе
246         Если (SourcePin.PinType.IsSet())
248           Возвращает {FloatingPointCastType::Container, SetConversionFunction}
250         Иначе
250           Если (SourcePin.PinType.IsMap())
252             Возвращает {FloatingPointCastType::Container, MapConversionFunction}
254           Иначе
256             Возвращает {FloatingPointCastType::DoubleToFloat, nullptr}
260 Иначе
260   Если ((SourcePin.PinType.PinCategory == UEdGraphSchema_K2::PC_Struct) && (DestinationPin.PinType.PinCategory == UEdGraphSchema_K2::PC_Struct))
262     Объявляет — UScriptStruct* SourceStruct = Cast<UScriptStruct>(SourcePin.PinType.PinSubCategoryObject.Get());
263     Объявляет — UScriptStruct* DestinationStruct = Cast<UScriptStruct>(DestinationPin.PinType.PinSubCategoryObject.Get());
266     Если (SourceStruct && DestinationStruct)
268       Если (TOptional<ConversionFunctionPairT> ConversionPair = FStructConversionTable::Get().GetConversionFunction(SourceStruct, DestinationStruct))
270         Если (SourcePin.PinType.IsArray())
272           Возвращает { FloatingPointCastType::Container, ArrayConversionFunction }
274         Иначе
274           Если (SourcePin.PinType.IsSet())
276             Возвращает { FloatingPointCastType::Container, SetConversionFunction }
278           Иначе
278             Если (SourcePin.PinType.IsMap())
280               Возвращает { FloatingPointCastType::Container, MapConversionFunction }
282             Иначе
284               Возвращает { FloatingPointCastType::Struct, ConversionPair->Get<1>() }
288     Иначе
290       Вызывает UE_CLOGF(!SourceStruct, LogK2Compiler, Warning, "Source pin '%ls' had null struct object (%ls)", *SourcePin.GetName(), *SourcePin.GetOwningNode()->GetFullName())
291       Вызывает UE_CLOGF(!DestinationStruct, LogK2Compiler, Warning, "Destination pin '%ls' had null struct object (%ls)", *DestinationPin.GetName(), *DestinationPin.GetOwningNode()->GetFullName())
295 Возвращает {FloatingPointCastType::None, nullptr}
```

<a id="sym-1047982"></a>

## UE::KismetCompiler::Private::GatherRootSet

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 110 · function

```
void UE::KismetCompiler::Private::GatherRootSet(const UEdGraph * Graph,TArray<UEdGraphNode * > & RootSet,bool bIncludeNodesThatCouldBeExpandedToRootSet)
```

AST · строки 110–140

```
112 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
114   Объявляет — const bool bRootSetByType = Node && (Node->IsA<UK2Node_FunctionEntry>() || Node->IsA<UK2Node_Event>() || Node->IsA<UK2Node_Timeline>());
115   Объявляет — UK2Node* K2Node = Cast<UK2Node>(Node);
116   Объявляет — bool bIsRootSet = bRootSetByType || (K2Node && K2Node->IsNodeRootSet());
118   Если (Node && bIncludeNodesThatCouldBeExpandedToRootSet && !bIsRootSet)
121     Объявляет — auto HasInputPins = [](UK2Node* InNode) -> bool { for (UEdGraphPin* Pin : InNode->Pins) { if (Pin && (EEdGraphPinDirection::EGPD_Input == Pin->Direction)) { return true; } } return false; };
133     Обновляет bIsRootSet операцией |= с K2Node && !K2Node->IsNodePure() && !HasInputPins(K2Node)
135   Если (bIsRootSet)
137     Вызывает RootSet.Add(Node)
```

<a id="sym-1047983"></a>

## UE::KismetCompiler::Private::GatherRootSet::__anon639774f50102

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 122 · function

```
bool UE::KismetCompiler::Private::GatherRootSet::__anon639774f50102(UK2Node* InNode)
```

Лямбда AST · строки 122–131

```
121 Захват лямбды — []
123 Перебор — for (UEdGraphPin* Pin : InNode->Pins)
125   Если (Pin && (EEdGraphPinDirection::EGPD_Input == Pin->Direction))
127     Возвращает true
130 Возвращает false
```

<a id="sym-1047984"></a>

## UE::KismetCompiler::Private::RestoreFloatPinsToNode

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 145 · function

```
void UE::KismetCompiler::Private::RestoreFloatPinsToNode(UK2Node_EditablePinBase * Node,const UFunction * FunctionSignature,bool bProcessOutputParamsOnly=false)
```

AST · строки 145–320

```
147 Вызывает check(Node)
148 Вызывает check(FunctionSignature)
150 Объявляет — int UserDefinedPinCursor = 0;
151 Объявляет — int PinCursor = 0;
153 Если (Node->UserDefinedPins.Num() > 0)
155   Объявляет — bool bMatchingPinFound = false;
157   Вызывает check(Node->UserDefinedPins[0])
159   Объявляет — FName UserPinName = Node->UserDefinedPins[0]->PinName;
161   Цикл — for (int i = 0; i < Node->Pins.Num(); ++i)
163     Вызывает check(Node->Pins[i])
166     Если (Node->Pins[i]->ParentPin)
168       Переходит к следующей итерации — continue;
171     Если (Node->Pins[i]->PinName == UserPinName)
173       Записывает в PinCursor значение i
174       Записывает в bMatchingPinFound значение true
175       Выходит из ближайшего цикла или switch — break;
179   Если (!bMatchingPinFound)
181     Вызывает UE_LOGF(LogK2Compiler, Warning, "User pin '%ls' ('%ls') was not found in the pins list!", *UserPinName.ToString(), *Node->GetFullName())
187 Объявляет — auto IsFloatProperty = [Node](const FProperty* Property) { check(Property); if (const FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property)) { return true; } else if (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property)) { check(ArrayProperty->Inner); return ArrayProperty->Inner->IsA<FFloatProperty>(); } else if (const FSetProperty* SetProperty = CastField<FSetProperty>(Property)) { check(SetProperty->ElementProp); return SetProperty->ElementProp->IsA<FFloatProperty>(); } else if (const FMapProperty* MapProperty = CastField<FMapProperty>(Property)) { check(MapProperty->KeyProp); check(MapProperty->ValueProp); if (MapProperty->KeyProp->IsA<FFloatProperty>() || MapProperty->ValueProp->IsA<FFloatProperty>()) { UE_LOGF(LogK2Compiler, Warning, "A map with float entries was found in '%ls'. Delegate signature may be inaccurate.", *Node->GetFullName()); } return false; } return false; };
222 Объявляет — auto IsValidParameter = [bProcessOutputParamsOnly](FProperty* Property) { check(Property); bool bIsOutputParameter = (Property->HasAnyPropertyFlags(CPF_OutParm) && !Property->HasAnyPropertyFlags(CPF_ConstParm)); if (bProcessOutputParamsOnly) { return bIsOutputParameter; } else { // HACK: We still have to reckon with arrays that are implicitly copy-by-ref. // Ideally, we should be excluding all output params. bool bIsInputParameter = (Property->IsA<FArrayProperty>() && Property->HasAnyPropertyFlags(CPF_Parm)) || !bIsOutputParameter; return bIsInputParameter; } };
245 Цикл — for (TFieldIterator<FProperty> PropIt(FunctionSignature); PropIt; ++PropIt)
247   Объявляет — FProperty* CurrentProperty = *PropIt;
248   Вызывает check(CurrentProperty)
250   Если (IsValidParameter(CurrentProperty))
252     Если (UserDefinedPinCursor < Node->UserDefinedPins.Num())
254       Если (IsFloatProperty(CurrentProperty))
256         Объявляет — TSharedPtr<FUserPinInfo>& UserPin = Node->UserDefinedPins[UserDefinedPinCursor];
257         Вызывает check(UserPin)
259         Если (UserPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Real)
261           Записывает в UserPin->PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Float
263         Иначе
265           Вызывает UE_LOGF(LogK2Compiler, Warning, "Expected a 'real' type for user pin '%ls' ('%ls'), but found type '%ls' instead!", *UserPin->PinName.ToString(), *Node->GetFullName(), *UserPin->PinType.PinCategory.ToString())
272         Цикл с условием — while (PinCursor < Node->Pins.Num())
274           Объявляет — UEdGraphPin* Pin = Node->Pins[PinCursor];
275           Вызывает check(Pin)
276           Если (Pin->ParentPin == nullptr)
278             Выходит из ближайшего цикла или switch — break;
281           Операция — ++PinCursor
284         Если (PinCursor < Node->Pins.Num())
286           Объявляет — UEdGraphPin* Pin = Node->Pins[PinCursor];
287           Вызывает check(Pin)
289           Если (Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Real)
291             Записывает в Pin->PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Float
293           Иначе
295             Вызывает UE_LOGF(LogK2Compiler, Warning, "Expected a 'real' type for pin '%ls' ('%ls'), but found type '%ls' instead!", *Pin->PinName.ToString(), *Node->GetFullName(), *Pin->PinType.PinCategory.ToString())
301         Иначе
303           Вызывает UE_LOGF(LogK2Compiler, Warning, "PinCursor ('%ls') has an invalid index: %d!", *Node->GetFullName(), PinCursor)
309       Операция — ++UserDefinedPinCursor
310       Операция — ++PinCursor
312     Иначе
316       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1047985"></a>

## UE::KismetCompiler::Private::RestoreFloatPinsToNode::__anon639774f50202

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 188 · function

```
UE::KismetCompiler::Private::RestoreFloatPinsToNode::__anon639774f50202(const FProperty* Property)
```

Лямбда AST · строки 188–220

```
187 Захват лямбды — [Node]
189 Вызывает check(Property)
191 Если (const FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
193   Возвращает true
195 Иначе
195   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
197     Вызывает check(ArrayProperty->Inner)
198     Возвращает ArrayProperty->Inner->IsA<FFloatProperty>()
200   Иначе
200     Если (const FSetProperty* SetProperty = CastField<FSetProperty>(Property))
202       Вызывает check(SetProperty->ElementProp)
203       Возвращает SetProperty->ElementProp->IsA<FFloatProperty>()
205     Иначе
205       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(Property))
207         Вызывает check(MapProperty->KeyProp)
208         Вызывает check(MapProperty->ValueProp)
210         Если (MapProperty->KeyProp->IsA<FFloatProperty>() || MapProperty->ValueProp->IsA<FFloatProperty>())
212           Вызывает UE_LOGF(LogK2Compiler, Warning, "A map with float entries was found in '%ls'. Delegate signature may be inaccurate.", *Node->GetFullName())
216         Возвращает false
219 Возвращает false
```

<a id="sym-1047986"></a>

## UE::KismetCompiler::Private::RestoreFloatPinsToNode::__anon639774f50302

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 223 · function

```
UE::KismetCompiler::Private::RestoreFloatPinsToNode::__anon639774f50302(FProperty* Property)
```

Лямбда AST · строки 223–243

```
222 Захват лямбды — [bProcessOutputParamsOnly]
224 Вызывает check(Property)
226 Объявляет — bool bIsOutputParameter = (Property->HasAnyPropertyFlags(CPF_OutParm) && !Property->HasAnyPropertyFlags(CPF_ConstParm));
229 Если (bProcessOutputParamsOnly)
231   Возвращает bIsOutputParameter
233 Иначе
237   Объявляет — bool bIsInputParameter = (Property->IsA<FArrayProperty>() && Property->HasAnyPropertyFlags(CPF_Parm)) || !bIsOutputParameter;
241   Возвращает bIsInputParameter
```

<a id="sym-1047987"></a>

## UE::KismetCompiler::Private::GetLinkedDelegateSignature

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 322 · function

```
UFunction * UE::KismetCompiler::Private::GetLinkedDelegateSignature(UK2Node * NodeWithDelegate)
```

AST · строки 322–354

```
324 Вызывает check(NodeWithDelegate)
326 Объявляет — const UEdGraphPin* DelegateOutPin = NodeWithDelegate->FindPin(UK2Node_Event::DelegateOutputName);
327 Если (DelegateOutPin && (DelegateOutPin->LinkedTo.Num() > 0))
330   Вызывает check(DelegateOutPin->LinkedTo[0])
331   Объявляет — UEdGraphNode* LinkedNode = DelegateOutPin->LinkedTo[0]->GetOwningNode();
332   Цикл с условием — while (UK2Node_Knot* KnotNode = Cast<UK2Node_Knot>(LinkedNode))
334     Вызывает check(KnotNode->GetOutputPin())
335     Объявляет — UEdGraphPin* OutputPin = KnotNode->GetOutputPin();
336     Вызывает check(OutputPin)
340     Записывает в LinkedNode значение (OutputPin->LinkedTo.Num() > 0) ? OutputPin->LinkedTo[0]->GetOwningNode() : nullptr
346   Объявляет — UK2Node_BaseMCDelegate* DelegateNode = Cast<UK2Node_BaseMCDelegate>(LinkedNode);
347   Если (DelegateNode)
349     Возвращает DelegateNode->GetDelegateSignature()
353 Возвращает nullptr
```

<a id="sym-1047988"></a>

## UE::KismetCompiler::Private::MatchNodesToDelegateSignatures

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 361 · function

```
void UE::KismetCompiler::Private::MatchNodesToDelegateSignatures(const UBlueprint * BP)
```

AST · строки 361–474

```
363 Вызывает check(BP)
365 Объявляет — TArray<UK2Node_CreateDelegate*> CreateDelegateNodes;
366 Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(BP, CreateDelegateNodes)
368 Объявляет — TMap<FName, UK2Node_CreateDelegate*> CreateDelegateNodeMap;
369 Перебор — for (UK2Node_CreateDelegate* CreateDelegateNode : CreateDelegateNodes)
371   Вызывает check(CreateDelegateNode)
372   Если (CreateDelegateNode->SelectedFunctionName != NAME_None)
374     Вызывает CreateDelegateNodeMap.Add(CreateDelegateNode->SelectedFunctionName, CreateDelegateNode)
380 Объявляет — TArray<UK2Node_FunctionTerminator*> TerminatorNodes;
381 Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(BP, TerminatorNodes)
382 Перебор — for (UK2Node_FunctionTerminator* FunctionTerminatorNode : TerminatorNodes)
384   Вызывает check(FunctionTerminatorNode)
387   Объявляет — UFunction* Function = FunctionTerminatorNode->FunctionReference.ResolveMember<UFunction>(BP->ParentClass);
388   Если (!Function)
390     Объявляет — UK2Node_CreateDelegate** DelegateNodePtr = CreateDelegateNodeMap.Find(FunctionTerminatorNode->FunctionReference.GetMemberName());
391     Если (DelegateNodePtr)
393       Объявляет — UK2Node_CreateDelegate* DelegateNode = *DelegateNodePtr;
394       Вызывает check(DelegateNode)
396       Объявляет — UFunction* DelegateSignature = DelegateNode->GetDelegateSignature();
398       Если (DelegateSignature == nullptr)
402         Записывает в DelegateSignature значение GetLinkedDelegateSignature(DelegateNode)
405       Если (DelegateSignature)
407         Если (DelegateSignature->GetNativeFunc())
409           Объявляет — bool bUseOutputParams = FunctionTerminatorNode->IsA<UK2Node_FunctionResult>();
412           Вызывает RestoreFloatPinsToNode(FunctionTerminatorNode, DelegateSignature, bUseOutputParams)
415       Иначе
417         Вызывает UE_LOGF(LogK2Compiler, Warning, "Unable to determine delegate signature for node '%ls'!", *DelegateNode->GetFullName())
426 Объявляет — TArray<UK2Node_CustomEvent*> CustomEventNodes;
427 Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(BP, CustomEventNodes)
428 Перебор — for (UK2Node_CustomEvent* CustomEventNode : CustomEventNodes)
430   Вызывает check(CustomEventNode)
434   Объявляет — UFunction* DelegateSignature = GetLinkedDelegateSignature(CustomEventNode);
436   Если (DelegateSignature && DelegateSignature->GetNativeFunc())
438     Вызывает RestoreFloatPinsToNode(CustomEventNode, DelegateSignature)
440   Иначе
442     Объявляет — FName NodeName = CustomEventNode->CustomFunctionName;
444     Объявляет — UK2Node_CreateDelegate** DelegateNodePtr = CreateDelegateNodeMap.Find(NodeName);
445     Если (DelegateNodePtr)
447       Объявляет — UK2Node_CreateDelegate* DelegateNode = *DelegateNodePtr;
448       Вызывает check(DelegateNode)
450       Записывает в DelegateSignature значение DelegateNode->GetDelegateSignature()
452       Если (DelegateSignature == nullptr)
456         Записывает в DelegateSignature значение GetLinkedDelegateSignature(DelegateNode)
459       Если (DelegateSignature)
461         Если (DelegateSignature->GetNativeFunc())
463           Вызывает RestoreFloatPinsToNode(CustomEventNode, DelegateSignature)
466       Иначе
468         Вызывает UE_LOGF(LogK2Compiler, Warning, "Unable to determine delegate signature for node '%ls'!", *DelegateNode->GetFullName())
```

<a id="sym-1047989"></a>

## UE::KismetCompiler::Private::FindMacroCycle

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 476 · function

```
bool UE::KismetCompiler::Private::FindMacroCycle(const UK2Node_MacroInstance * RootNode,TSet<FGuid> & VisitedMacroGraphs,TArray<const UK2Node_MacroInstance * > & CurrentPath)
```

AST · строки 476–502

```
478 Вызывает check(RootNode)
479 Если (UEdGraph* MacroGraph = RootNode->GetMacroGraph())
481   Вызывает VisitedMacroGraphs.Add(MacroGraph->GraphGuid)
482   Вызывает CurrentPath.Push(RootNode)
483   Перебор — for (const UEdGraphNode* ChildNode : MacroGraph->Nodes)
485     Если (const UK2Node_MacroInstance* MacroInstanceNode = Cast<const UK2Node_MacroInstance>(ChildNode))
487       Объявляет — UEdGraph* InnerMacroGraph = MacroInstanceNode->GetMacroGraph();
488       Если (VisitedMacroGraphs.Contains(InnerMacroGraph->GraphGuid))
490         Возвращает true
492       Иначе
494         Возвращает FindMacroCycle(MacroInstanceNode, VisitedMacroGraphs, CurrentPath)
498   Вызывает CurrentPath.Pop()
501 Возвращает false
```

<a id="sym-1047990"></a>

## UE::KismetCompiler::Private::FindAndReportMacroCycles

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 504 · function

```
bool UE::KismetCompiler::Private::FindAndReportMacroCycles(const UEdGraph * SourceGraph,FCompilerResultsLog & MessageLog)
```

AST · строки 504–535

```
506 Вызывает check(SourceGraph)
508 Объявляет — TArray<const UK2Node_MacroInstance*> RootLevelMacroNodes;
509 Перебор — for (const UEdGraphNode* Node : SourceGraph->Nodes)
511   Если (const UK2Node_MacroInstance* MacroInstanceNode = Cast<const UK2Node_MacroInstance>(Node))
513     Вызывает RootLevelMacroNodes.Add(MacroInstanceNode)
517 Перебор — for (const UK2Node_MacroInstance* RootNode : RootLevelMacroNodes)
519   Объявляет — TSet<FGuid> VisitedMacroGraphs;
520   Объявляет — TArray<const UK2Node_MacroInstance*> CurrentPath;
521   Если (FindMacroCycle(RootNode, VisitedMacroGraphs, CurrentPath))
523     Вызывает MessageLog.Error(*LOCTEXT("MacroCycleDetected_ErrorFmt", "Macro cycle detected in @@! Cycle path:").ToString(), RootNode)
525     Перебор — for (const UK2Node_MacroInstance* Node : CurrentPath)
527       Вызывает MessageLog.Error(*LOCTEXT("MacroCyclePath_ErrorFmt", "\t@@").ToString(), Node)
530     Возвращает true
534 Возвращает false
```

<a id="sym-1047991"></a>

## FKismetCompilerContext::FKismetCompilerContext

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 541 · function

```
FKismetCompilerContext::FKismetCompilerContext(UBlueprint * SourceSketch,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompilerOptions)
```

AST · строки 541–577

```
542 Инициализирует — : FGraphCompilerContext(InMessageLog) , Schema(NULL) , CompileOptions(InCompilerOptions) , Blueprint(SourceSketch) , NewClass(NULL) , OldClass(nullptr) , ConsolidatedEventGraph(NULL) , UbergraphContext(NULL) , bIsFullCompile(false) , OldCDO(nullptr) , OldGenLinkerIdx(INDEX_NONE) , OldLinker(nullptr) , TargetClass(nullptr) , bAssignDelegateSignatureFunction(false) , bAutomaticallyRegisterInputEvents(false)
558 Записывает в MacroRowMaxHeight значение 0
560 Записывает в MinimumSpawnX значение -2000
561 Записывает в MaximumSpawnX значение 2000
563 Записывает в AverageNodeWidth значение 200
564 Записывает в AverageNodeHeight значение 150
566 Записывает в HorizontalSectionPadding значение 250
567 Записывает в VerticalSectionPadding значение 250
568 Записывает в HorizontalNodePadding значение 40
570 Записывает в MacroSpawnX значение MinimumSpawnX
571 Записывает в MacroSpawnY значение -2000
573 Записывает в VectorStruct значение TBaseStructure<FVector>::Get()
574 Записывает в RotatorStruct значение TBaseStructure<FRotator>::Get()
575 Записывает в TransformStruct значение TBaseStructure<FTransform>::Get()
576 Записывает в LinearColorStruct значение TBaseStructure<FLinearColor>::Get()
```

<a id="sym-1047992"></a>

## FKismetCompilerContext::~FKismetCompilerContext

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 579 · function

```
FKismetCompilerContext::~FKismetCompilerContext()
```

AST · строки 579–588

```
581 Цикл — for (TMap< TSubclassOf<UEdGraphNode>, FNodeHandlingFunctor*>::TIterator It(NodeHandlers); It; ++It)
583   Объявляет — FNodeHandlingFunctor* FPtr = It.Value();
584   Операция — delete FPtr
586 Вызывает NodeHandlers.Empty()
587 Вызывает DefaultPropertyValueMap.Empty()
```

<a id="sym-1047993"></a>

## FKismetCompilerContext::CreateSchema

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 590 · function

```
UEdGraphSchema_K2 * FKismetCompilerContext::CreateSchema()
```

AST · строки 590–593

```
592 Возвращает NewObject<UEdGraphSchema_K2>()
```

<a id="sym-1047994"></a>

## FKismetCompilerContext::EnsureProperGeneratedClass

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 595 · function

```
void FKismetCompilerContext::EnsureProperGeneratedClass(UClass * & TargetUClass)
```

AST · строки 595–602

```
597 Если ( TargetUClass && !((UObject*)TargetUClass)->IsA(UBlueprintGeneratedClass::StaticClass()) )
599   Вызывает FKismetCompilerUtilities::ConsignToOblivion(TargetUClass, Blueprint->bIsRegeneratingOnLoad)
600   Записывает в TargetUClass значение NULL
```

<a id="sym-1047995"></a>

## FKismetCompilerContext::SpawnNewClass

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 604 · function

```
void FKismetCompilerContext::SpawnNewClass(const FString & NewClassName)
```

AST · строки 604–619

```
607 Записывает в NewClass значение FindObject<UBlueprintGeneratedClass>(Blueprint->GetOutermost(), *NewClassName)
608 Если (NewClass == NULL)
611   Записывает в NewClass значение NewObject<UBlueprintGeneratedClass>(Blueprint->GetOutermost(), FName(*NewClassName), RF_Public | RF_Transactional)
613 Иначе
616   Записывает в NewClass->ClassGeneratedBy значение Blueprint
617   Вызывает FBlueprintCompileReinstancer::Create(NewClass)
```

<a id="sym-1047996"></a>

## FKismetCompilerContext::FSubobjectCollection::AddObject

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 621 · function

```
void FKismetCompilerContext::FSubobjectCollection::AddObject(const UObject * const InObject)
```

Границы Ctags · строки 621–631

```
623 Если ( InObject )
625   Вызывает Collection.Add(InObject)
626   Вызывает ForEachObjectWithOuter(InObject, [this](UObject* Child) { Collection.Add(Child); })
```

<a id="sym-1047997"></a>

## FKismetCompilerContext::FSubobjectCollection::AddObject::__anon639774f50402

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 627 · function

```
FKismetCompilerContext::FSubobjectCollection::AddObject::__anon639774f50402(UObject* Child)
```

Лямбда AST · строки 627–629

```
626 Захват лямбды — [this]
628 Вызывает Collection.Add(Child)
```

<a id="sym-1047998"></a>

## FKismetCompilerContext::FSubobjectCollection::operator ()

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 633 · function

```
bool FKismetCompilerContext::FSubobjectCollection::operator ()(const UObject * const RemovalCandidate) const
```

Границы Ctags · строки 633–636

```
635 Возвращает ( NULL != Collection.Find(RemovalCandidate) )
```

<a id="sym-1047999"></a>

## FKismetCompilerContext::CleanAndSanitizeClass

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 638 · function

```
void FKismetCompilerContext::CleanAndSanitizeClass(UBlueprintGeneratedClass * ClassToClean,UObject * & InOldCDO)
```

AST · строки 638–760

```
640 Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EKismetCompilerStats_CleanAndSanitizeClass)
642 Объявляет — const bool bRecompilingOnLoad = Blueprint->bIsRegeneratingOnLoad;
643 Объявляет — FString TransientClassString = FString::Printf(TEXT("TRASHCLASS_%s"), *Blueprint->GetName());
644 Объявляет — FName TransientClassName = MakeUniqueObjectName(GetTransientPackage(), UBlueprintGeneratedClass::StaticClass(), FName(*TransientClassString));
645 Объявляет — UClass* TransientClass = NewObject<UBlueprintGeneratedClass>(GetTransientPackage(), TransientClassName, RF_Public | RF_Transient);
647 Объявляет — UClass* ParentClass = Blueprint->ParentClass;
649 Если (CompileOptions.CompileType == EKismetCompileType::SkeletonOnly)
651   Если (UBlueprint* BlueprintParent = Cast<UBlueprint>(Blueprint->ParentClass->ClassGeneratedBy))
653     Записывает в ParentClass значение BlueprintParent->SkeletonGeneratedClass
657 Если ( ParentClass == NULL )
659   Записывает в ParentClass значение UObject::StaticClass()
661 Записывает в TransientClass->CppClassStaticFunctions значение ParentClass->CppClassStaticFunctions
662 Записывает в TransientClass->ClassGeneratedBy значение Blueprint
663 Обновляет TransientClass->ClassFlags операцией |= с CLASS_CompiledFromBlueprint|CLASS_NewerVersionExists
665 Вызывает SetNewClass( ClassToClean )
666 Записывает в InOldCDO значение ClassToClean->GetDefaultObject(false)
668 Объявляет — const ERenameFlags RenFlags = REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty;
670 Если ( InOldCDO )
672   Объявляет — FString TransientCDOString = FString::Printf(TEXT("TRASH_%s"), *InOldCDO->GetName());
673   Объявляет — FName TransientCDOName = MakeUniqueObjectName(GetTransientPackage(), TransientClass, FName(*TransientCDOString));
676   Вызывает FLinkerLoad::InvalidateExport(InOldCDO)
677   Вызывает InOldCDO->Rename(*TransientCDOName.ToString(), GetTransientPackage(), RenFlags)
681 Объявляет — TArray<UObject*> ClassSubObjects;
682 Вызывает GetObjectsWithOuter(ClassToClean, ClassSubObjects, EGetObjectsFlags::None)
686 Объявляет — FSubobjectCollection SubObjectsToSave;
687 Вызывает SaveSubObjectsFromCleanAndSanitizeClass(SubObjectsToSave, ClassToClean)
689 Вызывает ClassSubObjects.RemoveAllSwap(SubObjectsToSave)
692 Объявляет — UClass* InheritableComponentHandlerClass = UInheritableComponentHandler::StaticClass();
694 Перебор — for( UObject* CurrSubObj : ClassSubObjects )
700   Если (Cast<UInheritableComponentHandler>(CurrSubObj) || CurrSubObj->IsInA(InheritableComponentHandlerClass) || CurrSubObj->HasAnyFlags(RF_InheritableComponentTemplate))
702     Переходит к следующей итерации — continue;
707   Если (UFunction* Function = Cast<UFunction>(CurrSubObj))
719     Вызывает Function->Script.Empty()
724     Вызывает Function->ScriptAndPropertyObjectReferences.Empty()
732     Вызывает Function->DestroyChildPropertiesAndResetPropertyLinks()
735     Вызывает Function->StaticLink(/*bRelinkExistingProperties =*/ true)
738   Объявляет — FName NewSubobjectName = MakeUniqueObjectName(TransientClass, CurrSubObj->GetClass(), CurrSubObj->GetFName());
741   Вызывает FLinkerLoad::InvalidateExport(CurrSubObj)
742   Вызывает CurrSubObj->Rename(*NewSubobjectName.ToString(), TransientClass, RenFlags)
746 Объявляет — bool bLayoutChanging = ClassToClean->bLayoutChanging;
747 Вызывает ClassToClean->PurgeClass(bRecompilingOnLoad)
750 Записывает в ClassToClean->PropertyLink значение ParentClass->PropertyLink
751 Вызывает ClassToClean->SetSuperStruct(ParentClass)
752 Записывает в ClassToClean->ClassWithin значение ParentClass->ClassWithin ? ToRawPtr(ParentClass->ClassWithin) : ToRawPtr(UObject::StaticClass())
753 Записывает в ClassToClean->ClassConfigName значение ClassToClean->IsNative() ? FName(ClassToClean->StaticConfigName()) : ParentClass->ClassConfigName
754 Записывает в ClassToClean->DebugData значение FBlueprintDebugData()
756 Если (bLayoutChanging)
758   Записывает в ClassToClean->bLayoutChanging значение true
```

<a id="sym-1048000"></a>

## FKismetCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass

Source/Editor/KismetCompiler/Private/KismetCompiler.cpp, строка 762 · function

```
void FKismetCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass(FSubobjectCollection & SubObjectsToSave,UBlueprintGeneratedClass * ClassToClean)
```

AST · строки 762–811

```
764 Вызывает SubObjectsToSave.AddObjects(Blueprint->ComponentTemplates)
765 Вызывает SubObjectsToSave.AddObjects(Blueprint->Timelines)
767 Если ( Blueprint->SimpleConstructionScript )
769   Вызывает SubObjectsToSave.AddObject(Blueprint->SimpleConstructionScript)
770   Если ( const USCS_Node* DefaultScene = Blueprint->SimpleConstructionScript->GetDefaultSceneRootNode() )
772     Вызывает SubObjectsToSave.AddObject(DefaultScene->ComponentTemplate)
775   Перебор — for ( USCS_Node* SCSNode : Blueprint->SimpleConstructionScript->GetAllNodes() )
777     Вызывает SubObjectsToSave.AddObject(SCSNode->ComponentTemplate)
782 Объявляет — TSet<class UCurveBase*> Curves;
783 Перебор — for ( UTimelineTemplate* Timeline : Blueprint->Timelines )
785   Если ( Timeline )
787     Вызывает Timeline->GetAllCurves(Curves)
790 Перебор — for ( UActorComponent* Component : Blueprint->ComponentTemplates )
792   Если ( UTimelineComponent* TimelineComponent = Cast<UTimelineComponent>(Component) )
794     Вызывает TimelineComponent->GetAllCurves(Curves)
797 Перебор — for ( UCurveBase* Curve : Curves )
799   Вызывает SubObjectsToSave.AddObject(Curve)
803 Если (Blueprint->InheritableComponentHandler)
805   Вызывает SubObjectsToSave.AddObject(Blueprint->InheritableComponentHandler)
806   Объявляет — TArray<UActorComponent*> AllTemplates;
807   Объявляет — const bool bIncludeTransientTemplates = true;
808   Вызывает Blueprint->InheritableComponentHandler->GetAllTemplates(AllTemplates, bIncludeTransientTemplates)
809   Вызывает SubObjectsToSave.AddObjects(AllTemplates)
```

