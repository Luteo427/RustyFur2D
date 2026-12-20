# Записи 1561001–1562000

[По модулям](README.md) · [Предыдущий том](symbols-1561.md) · [Следующий том](symbols-1563.md)

<a id="sym-1561001"></a>

## SMultiBoxWidget::UpdateMultiBoxWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 751 · prototype

```
void SMultiBoxWidget::UpdateMultiBoxWidget(TSharedRef<FMultiBox> InMultiBox)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555869)

Комментарий исходника

```
Rebuilds this MultiBox widget using the input MultiBox
```

<a id="sym-1561002"></a>

## SMultiBoxWidget::GenerateTiles

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 754 · prototype

```
TSharedRef<ITableRow> SMultiBoxWidget::GenerateTiles(TSharedPtr<SWidget> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555853)

Комментарий исходника

```
Generates the tiles for an STileView for button rows
```

<a id="sym-1561003"></a>

## SMultiBoxWidget::GetItemWidth

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 757 · prototype

```
float SMultiBoxWidget::GetItemWidth() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555854)

Комментарий исходника

```
Gets the maximum item width and height of the consituent widgets
```

<a id="sym-1561004"></a>

## SMultiBoxWidget::GetItemHeight

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 758 · prototype

```
float SMultiBoxWidget::GetItemHeight() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555855)

<a id="sym-1561005"></a>

## SMultiBoxWidget::OnWrapButtonClicked

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 761 · prototype

```
TSharedRef<SWidget> SMultiBoxWidget::OnWrapButtonClicked()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555870)

Комментарий исходника

```
Event handler for clicking the wrap button
```

<a id="sym-1561006"></a>

## SMultiBoxWidget::GetStyleSet

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 763 · function

```
const ISlateStyle * SMultiBoxWidget::GetStyleSet() const
```

Возвращает результат MultiBox->GetStyleSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–763

```
763 Возвращает MultiBox->GetStyleSet()
```

<a id="sym-1561007"></a>

## SMultiBoxWidget::GetStyleName

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 764 · function

```
const FName & SMultiBoxWidget::GetStyleName() const
```

Возвращает результат MultiBox->GetStyleName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 764–764

```
764 Возвращает MultiBox->GetStyleName()
```

<a id="sym-1561008"></a>

## SMultiBoxWidget::OnCustomCommandDragEnter

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 769 · prototype

```
void SMultiBoxWidget::OnCustomCommandDragEnter(TSharedRef<const FMultiBlock> MultiBlock,const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555873)

Комментарий исходника

```
Called when a user drags a UI command into a multiblock in this widget
```

<a id="sym-1561009"></a>

## SMultiBoxWidget::OnCustomCommandDragged

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 774 · prototype

```
void SMultiBoxWidget::OnCustomCommandDragged(TSharedRef<const FMultiBlock> MultiBlock,const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555874)

Комментарий исходника

```
Called when a user drags a UI command within multiblock in this widget
```

<a id="sym-1561010"></a>

## SMultiBoxWidget::OnCustomCommandDropped

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 779 · prototype

```
void SMultiBoxWidget::OnCustomCommandDropped()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555875)

Комментарий исходника

```
Called when a user drops a UI command in this widget
```

<a id="sym-1561011"></a>

## SMultiBoxWidget::OnDropExternal

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 784 · prototype

```
void SMultiBoxWidget::OnDropExternal()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555876)

Комментарий исходника

```
Called after a drag was initiated from this box but was dropped elsewhere
```

<a id="sym-1561012"></a>

## SMultiBoxWidget::FocusNextWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 787 · prototype

```
FReply SMultiBoxWidget::FocusNextWidget(EUINavigation NavigationType)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555880)

Комментарий исходника

```
Helper function used to transfer focus to the next/previous widget
```

<a id="sym-1561013"></a>

## SMultiBoxWidget::OnDragOver

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 790 · prototype

```
FReply SMultiBoxWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555877)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1561014"></a>

## SMultiBoxWidget::OnDrop

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 791 · prototype

```
FReply SMultiBoxWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555878)

<a id="sym-1561015"></a>

## SMultiBoxWidget::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 792 · prototype

```
bool SMultiBoxWidget::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555879)

<a id="sym-1561016"></a>

## SMultiBoxWidget::OnFocusReceived

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 793 · prototype

```
FReply SMultiBoxWidget::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555881)

<a id="sym-1561017"></a>

## SMultiBoxWidget::OnFocusChanging

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 794 · prototype

```
void SMultiBoxWidget::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555882)

<a id="sym-1561018"></a>

## SMultiBoxWidget::OnKeyDown

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 795 · prototype

```
FReply SMultiBoxWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555883)

<a id="sym-1561019"></a>

## SMultiBoxWidget::OnKeyChar

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 796 · prototype

```
FReply SMultiBoxWidget::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555884)

<a id="sym-1561020"></a>

## SMultiBoxWidget::OnVisualizeTooltip

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 797 · prototype

```
bool SMultiBoxWidget::OnVisualizeTooltip(const TSharedPtr<SWidget> & TooltipContent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555895)

<a id="sym-1561021"></a>

## SMultiBoxWidget::BeginSearch

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 804 · prototype

```
void SMultiBoxWidget::BeginSearch(const TCHAR InChar)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555885)

Комментарий исходника

```
Starts a search and makes the search box visible

@param	InChar		The first character typed in
```

<a id="sym-1561022"></a>

## SMultiBoxWidget::ResetSearch

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 809 · prototype

```
void SMultiBoxWidget::ResetSearch()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555886)

Комментарий исходника

```
Resets the search to be empty
```

<a id="sym-1561023"></a>

## SMultiBoxWidget::FilterMultiBoxEntries

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 814 · prototype

```
void SMultiBoxWidget::FilterMultiBoxEntries()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555889)

Комментарий исходника

```
Changes visibility of widgets in the multibox
```

<a id="sym-1561024"></a>

## SMultiBoxWidget::GetSearchText

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 821 · prototype

```
FText SMultiBoxWidget::GetSearchText() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555890)

Комментарий исходника

```
Get the text to search by

@return	The text currently being searched
```

<a id="sym-1561025"></a>

## SMultiBoxWidget::GetSearchTextWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 828 · prototype

```
TSharedPtr<SWidget> SMultiBoxWidget::GetSearchTextWidget()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555891)

Комментарий исходника

```
Get the SSearchText widget holding the search text

@return	The widget to get
```

<a id="sym-1561026"></a>

## SMultiBoxWidget::SetSearchBlockWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 835 · prototype

```
void SMultiBoxWidget::SetSearchBlockWidget(TSharedPtr<SWidget>)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555892)

Комментарий исходника

```
Set the block widget holding the search text

@param	BlockWidget		The widget to set
```

<a id="sym-1561027"></a>

## SMultiBoxWidget::AddSearchElement

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 844 · prototype

```
void SMultiBoxWidget::AddSearchElement(TSharedPtr<SWidget>,FText)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555893)

Комментарий исходника

```
Adds a widget to SearchElement map, making the widget searchable

@param	BlockWidget			The widget to add
@param	BlockDisplayText	The display text of the widget to search by
```

<a id="sym-1561028"></a>

## SMultiBoxWidget::AddElement

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 853 · prototype

```
void SMultiBoxWidget::AddElement(TSharedPtr<SWidget> BlockWidget,FText BlockDisplayText,bool bInSearchable=true)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555894)

Комментарий исходника

```
Adds a widget to MultiBoxWidgets map, to access and modify its visibility based on search filters

@param	BlockWidget			The widget to add
@param	BlockDisplayText	The display text of the widget to search by
@param    bSearchable			Whether the text is searchable
```

<a id="sym-1561029"></a>

## SMultiBoxWidget::IsBlockBeingDragged

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 858 · prototype

```
bool SMultiBoxWidget::IsBlockBeingDragged(TSharedPtr<const FMultiBlock> Block) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555856)

Комментарий исходника

```
@return True if the passed in block is being dragged
```

<a id="sym-1561030"></a>

## SMultiBoxWidget::GetCustomizationVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 863 · prototype

```
EVisibility SMultiBoxWidget::GetCustomizationVisibility(TWeakPtr<const FMultiBlock> BlockWeakPtr,TWeakPtr<SWidget> BlockWidgetWeakPtr) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555872)

Комментарий исходника

```
@return The visibility of customization widgets for a block
```

<a id="sym-1561031"></a>

## SMultiBoxWidget::GetCustomizationBorderDragVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 868 · prototype

```
EVisibility SMultiBoxWidget::GetCustomizationBorderDragVisibility(const FName InBlockName,const EMultiBlockType InBlockType,bool & bOutInsertAfter) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555857)

Комментарий исходника

```
@return The visibility of the drop location indicator of a drag and drop for a block
```

<a id="sym-1561032"></a>

## SMultiBoxWidget::SetSummonedMenuTime

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 873 · prototype

```
void SMultiBoxWidget::SetSummonedMenuTime(double InSummonedMenuTime)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555896)

Комментарий исходника

```
Records the time that the multibox last summoned a menu
```

<a id="sym-1561033"></a>

## SMultiBoxWidget::GetSummonedMenuTime

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 878 · prototype

```
double SMultiBoxWidget::GetSummonedMenuTime() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555897)

Комментарий исходника

```
@return The last recorded time that the multibox summoned a menu
```

<a id="sym-1561034"></a>

## SMultiBoxWidget::ShouldShowMenuSearchField

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 881 · prototype

```
UE_DEPRECATED_FORGAME (5.5,"This function will be made private in the future.")bool SMultiBoxWidget::ShouldShowMenuSearchField() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1561035"></a>

## SMultiBoxWidget::AddBlockWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 885 · prototype

```
void SMultiBoxWidget::AddBlockWidget(const FMultiBlock & Block,TSharedPtr<SHorizontalBox> HorizontalBox,TSharedPtr<SVerticalBox> VerticalBox,TSharedPtr<SPanel> Panel,EMultiBlockLocation::Type InLocation,bool bSectionContainsIcons,TSharedPtr<const FToolBarComboButtonBlock> OptionsBlock)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555858)

Комментарий исходника

```
Adds a block Widget to this widget
```

<a id="sym-1561036"></a>

## SMultiBoxWidget::UpdateDropAreaPreviewBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 890 · prototype

```
void SMultiBoxWidget::UpdateDropAreaPreviewBlock(TSharedRef<const FMultiBlock> MultiBlock,TSharedPtr<FUICommandDragDropOp> DragDropContent,const FGeometry & DragArea,const FVector2D & DragPos)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555871)

Комментарий исходника

```
Updates the preview block being dragged.  The drag area is where the users dragged block will be dropped
```

<a id="sym-1561037"></a>

## SMultiBoxWidget::CreateSearchTextWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 893 · prototype

```
void SMultiBoxWidget::CreateSearchTextWidget()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555862)

Комментарий исходника

```
Creates the SearchTextWidget if the MultiBox has requested one
```

<a id="sym-1561038"></a>

## SMultiBoxWidget::GetSearchBoxVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 895 · prototype

```
EVisibility SMultiBoxWidget::GetSearchBoxVisibility() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555863)

<a id="sym-1561039"></a>

## SMultiBoxWidget::OnFilterTextCommitted

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 898 · prototype

```
void SMultiBoxWidget::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555865)

Комментарий исходника

```
Called when the search field text is committed (such as pressing ESC).
```

<a id="sym-1561040"></a>

## SMultiBoxWidget::OnFilterTextChanged

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 901 · prototype

```
void SMultiBoxWidget::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555864)

Комментарий исходника

```
Called when the search field text changes.
```

<a id="sym-1561041"></a>

## SMultiBoxWidget::FlattenSubMenusRecursive

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 909 · prototype

```
void SMultiBoxWidget::FlattenSubMenusRecursive(uint32 MaxRecursionLevels)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555887)

Комментарий исходника

```
Walks the sub-menus and adds new searchable blocks representing the flattened structure of any nested sub-menus.
Enables recursive search over sub-menus. Allows work of traversing sub-menus to be deferred until search is requested.

@param MaxRecursionLevels Maximum depth of nested sub-menus to walk when flattening
```

<a id="sym-1561042"></a>

## SMultiBoxWidget::FDraggedMultiBlockPreview::FDraggedMultiBlockPreview

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 926 · function

```
SMultiBoxWidget::FDraggedMultiBlockPreview::FDraggedMultiBlockPreview()
```

AST · строки 926–929

```
927 Инициализирует — : BlockType(EMultiBlockType::None) , InsertIndex( INDEX_NONE )
929 Пустое тело функции.
```

<a id="sym-1561043"></a>

## SMultiBoxWidget::FDraggedMultiBlockPreview::Reset

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 931 · function

```
void SMultiBoxWidget::FDraggedMultiBlockPreview::Reset()
```

AST · строки 931–937

```
933 Записывает в BlockName значение NAME_None
934 Записывает в BlockType значение EMultiBlockType::None
935 Вызывает PreviewBlock.Reset()
936 Записывает в InsertIndex значение INDEX_NONE
```

<a id="sym-1561044"></a>

## SMultiBoxWidget::FDraggedMultiBlockPreview::IsSameBlockAs

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 939 · function

```
bool SMultiBoxWidget::FDraggedMultiBlockPreview::IsSameBlockAs(const FName InName,const EMultiBlockType InType) const
```

AST · строки 939–942

```
941 Возвращает BlockName == InName && BlockType == InType
```

<a id="sym-1561045"></a>

## SMultiBoxWidget::FDraggedMultiBlockPreview::IsValid

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 944 · function

```
bool SMultiBoxWidget::FDraggedMultiBlockPreview::IsValid() const
```

AST · строки 944–944

```
944 Возвращает BlockName != NAME_None && BlockType != EMultiBlockType::None && PreviewBlock.IsValid() && InsertIndex != INDEX_NONE
```

<a id="sym-1561046"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 27 · prototype

```
DECLARE_DELEGATE_OneParam(FNewMenuDelegate,class FMenuBuilder &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FNewMenuDelegate,class FMenuBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1561047"></a>

## FMultiBoxBuilder::FMultiBoxBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 46 · prototype

```
FMultiBoxBuilder::FMultiBoxBuilder(const EMultiBoxType InType,FMultiBoxCustomization InCustomization,const bool bInShouldCloseWindowAfterMenuSelection,const TSharedPtr<const FUICommandList> & InCommandList,TSharedPtr<FExtender> InExtender=TSharedPtr<FExtender> (),FName InTutorialHighlightName=NAME_None,FName InMenuName=NAME_None)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555902)

Комментарий исходника

```
Constructor

@param	InType	Type of MultiBox
@param	bInShouldCloseWindowAfterMenuSelection	Sets whether or not the window that contains this multibox should be destroyed after the user clicks on a menu item in this box
@param	InCommandList	The action list that maps command infos to delegates that should be called for each command associated with a multiblock widget.  This can be modified after the MultiBox is created by calling the PushCommandList() and PopCommandList() methods.
@param	InTutorialHighlightName	Optional name to identify this widget and highlight during tutorials
```

<a id="sym-1561048"></a>

## FMultiBoxBuilder::~FMultiBoxBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 48 · prototype

```
FMultiBoxBuilder::~FMultiBoxBuilder()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561049"></a>

## FMultiBoxBuilder::AddEditableText

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 61 · prototype

```
void FMultiBoxBuilder::AddEditableText(const FText & InLabel,const FText & InToolTip,const FSlateIcon & InIcon,const TAttribute<FText> & InTextAttribute,const FOnTextCommitted & InOnTextCommitted=FOnTextCommitted (),const FOnTextChanged & InOnTextChanged=FOnTextChanged (),bool bInReadOnly=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555904)

Комментарий исходника

```
Adds an editable text entry

@param	InLabel				The label to display in the menu
@param	InToolTip			The tool tip to display when the menu entry is hovered over
@param	InIcon				The icon to display to the left of the label
@param	InTextAttribute		The text string we're editing (often, a delegate will be bound to the attribute)
@param	InOnTextCommitted	Called when the user commits their change to the editable text control
@param	InOnTextChanged		Called when the text is changed interactively
@param	bInReadOnly			Whether or not the text block is read only
```

<a id="sym-1561050"></a>

## FMultiBoxBuilder::AddVerifiedEditableText

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 75 · prototype

```
void FMultiBoxBuilder::AddVerifiedEditableText(const FText & InLabel,const FText & InToolTip,const FSlateIcon & InIcon,const TAttribute<FText> & InTextAttribute,const FOnVerifyTextChanged & InOnVerifyTextChanged,const FOnTextCommitted & InOnTextCommitted=FOnTextCommitted (),const FOnTextChanged & InOnTextChanged=FOnTextChanged (),bool bInReadOnly=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555905)

Комментарий исходника

```
Adds an editable text entry with a VerifyTextChanged delegate

@param	InLabel					The label to display in the menu
@param	InToolTip				The tool tip to display when the menu entry is hovered over
@param	InIcon					The icon to display to the left of the label
@param	InTextAttribute			The text string we're editing (often, a delegate will be bound to the attribute)
@param	InOnVerifyTextChanged	Called to verify when the text is changed interactively
@param	InOnTextCommitted		Called when the user commits their change to the editable text control
@param	InOnTextChanged			Called when the text is changed interactively
@param	bInReadOnly				Whether or not the text block is read only
```

<a id="sym-1561051"></a>

## FMultiBoxBuilder::MakeWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 82 · prototype

```
TSharedRef<class SWidget> FMultiBoxBuilder::MakeWidget(FMultiBox::FOnMakeMultiBoxBuilderOverride * InMakeMultiBoxBuilderOverride=nullptr)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555916)

Комментарий исходника

```
Creates a widget for this MultiBox

@return  New widget object
```

<a id="sym-1561052"></a>

## FMultiBoxBuilder::GetMultiBox

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 90 · prototype

```
TSharedRef<class FMultiBox> FMultiBoxBuilder::GetMultiBox()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555917)

Комментарий исходника

```
Get the multi-box being built.

@return The multi-box being built.
```

<a id="sym-1561053"></a>

## FMultiBoxBuilder::PushCommandList

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 98 · prototype

```
void FMultiBoxBuilder::PushCommandList(const TSharedRef<const FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555906)

Комментарий исходника

```
Pushes a new command list onto the stack.  This command list will be used for all subsequently-added multiblocks, until the command-list is popped.

@param	CommandList		The new command list to use
```

<a id="sym-1561054"></a>

## FMultiBoxBuilder::SetLastSelectedCommandIndex

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 100 · prototype

```
void FMultiBoxBuilder::SetLastSelectedCommandIndex(int32 InLastSelectedCommandIndex)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555907)

<a id="sym-1561055"></a>

## FMultiBoxBuilder::PopCommandList

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 106 · prototype

```
void FMultiBoxBuilder::PopCommandList()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555908)

Комментарий исходника

```
Pops the current command list.
```

<a id="sym-1561056"></a>

## FMultiBoxBuilder::GetTopCommandList

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 111 · prototype

```
TSharedPtr<const FUICommandList> FMultiBoxBuilder::GetTopCommandList()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555909)

Комментарий исходника

```
@return The top command list
```

<a id="sym-1561057"></a>

## FMultiBoxBuilder::PushExtender

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 118 · prototype

```
void FMultiBoxBuilder::PushExtender(TSharedRef<FExtender> InExtender)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555910)

Комментарий исходника

```
Pushes a new extender onto the stack. This extender will be used for all subsequently-added multiblocks, until the extender is popped.

@param	InExtender	The new extender to use
```

<a id="sym-1561058"></a>

## FMultiBoxBuilder::PopExtender

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 124 · prototype

```
void FMultiBoxBuilder::PopExtender()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555911)

Комментарий исходника

```
Pops the current extender.
```

<a id="sym-1561059"></a>

## FMultiBoxBuilder::GetStyleSet

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 127 · prototype

```
const ISlateStyle * FMultiBoxBuilder::GetStyleSet() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555912)

Комментарий исходника

```
@return The style set used by the multibox widgets
```

<a id="sym-1561060"></a>

## FMultiBoxBuilder::GetStyleName

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 130 · prototype

```
const FName & FMultiBoxBuilder::GetStyleName() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555913)

Комментарий исходника

```
@return The style name used by the multibox widgets
```

<a id="sym-1561061"></a>

## FMultiBoxBuilder::SetCheckBoxStyle

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 133 · prototype

```
void FMultiBoxBuilder::SetCheckBoxStyle(FName InCheckBoxStyle)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555903)

Комментарий исходника

```
the override for the checkbox style
```

<a id="sym-1561062"></a>

## FMultiBoxBuilder::SetStyle

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 136 · prototype

```
void FMultiBoxBuilder::SetStyle(const ISlateStyle * InStyleSet,const FName & InStyleName)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555914)

Комментарий исходника

```
Sets the style to use on the multibox widgets
```

<a id="sym-1561063"></a>

## FMultiBoxBuilder::GetCustomization

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 139 · prototype

```
FMultiBoxCustomization FMultiBoxBuilder::GetCustomization() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555915)

Комментарий исходника

```
@return  The customization settings for the box being built
```

<a id="sym-1561064"></a>

## FMultiBoxBuilder::SetExtendersEnabled

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 142 · function

```
void FMultiBoxBuilder::SetExtendersEnabled(bool bEnabled)
```

Выполняет присваивание bExtendersEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в bExtendersEnabled значение bEnabled
```

<a id="sym-1561065"></a>

## FMultiBoxBuilder::ExtendersEnabled

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 145 · function

```
bool FMultiBoxBuilder::ExtendersEnabled() const
```

AST · строки 145–145

```
145 Возвращает bExtendersEnabled
```

<a id="sym-1561066"></a>

## FMultiBoxBuilder::ApplyHook

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 149 · prototype

```
void FMultiBoxBuilder::ApplyHook(FName InExtensionHook,EExtensionHook::Position HookPosition)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561067"></a>

## FMultiBoxBuilder::ApplySectionBeginning

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 152 · function

```
void FMultiBoxBuilder::ApplySectionBeginning()
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1561068"></a>

## FMenuEntryParams::FMenuEntryParams

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 182 · function

```
FMenuEntryParams::FMenuEntryParams()
```

Выполняет присваивание Type из EMultiBlockType::MenuEntry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–185

```
184 Записывает в Type значение EMultiBlockType::MenuEntry
```

<a id="sym-1561069"></a>

## FBaseMenuBuilder::FBaseMenuBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 254 · prototype

```
FBaseMenuBuilder::FBaseMenuBuilder(const EMultiBoxType InType,const bool bInShouldCloseWindowAfterMenuSelection,TSharedPtr<const FUICommandList> InCommandList,bool bInCloseSelfOnly,TSharedPtr<FExtender> InExtender=TSharedPtr<FExtender> (),const ISlateStyle * InStyleSet=& FCoreStyle::Get (),FName InTutorialHighlightName=NAME_None,FName InMenuName=NAME_None)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555919)

Комментарий исходника

```
Constructor

@param	InType	Type of MultiBox
@param	bInShouldCloseWindowAfterMenuSelection	Sets whether or not the window that contains this multibox should be destroyed after the user clicks on a menu item in this box
@param	InCommandList	The action list that maps command infos to delegates that should be called for each command associated with a multiblock widget
@param	bInCloseSelfOnly	True if clicking on a menu entry closes itself only and its children but not the entire stack 
@param	InTutorialHighlightName	Optional name to identify this widget and highlight during tutorials
```

<a id="sym-1561070"></a>

## FBaseMenuBuilder::AddMenuEntry

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 267 · prototype

```
void FBaseMenuBuilder::AddMenuEntry(const TSharedPtr<const FUICommandInfo> InCommand,FName InExtensionHook=NAME_None,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const FSlateIcon & InIconOverride=FSlateIcon (),FName InTutorialHighlightName=NAME_None,const TAttribute<EVisibility> & InVisibility=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555920)

Комментарий исходника

```
Adds a menu entry

@param	InCommand			The command associated with this menu entry
@param	InExtensionHook		The section hook. Can be NAME_None
@param	InLabelOverride		Optional label override.  If omitted, then the action's label will be used instead.
@param	InToolTipOverride	Optional tool tip override.	 If omitted, then the action's label will be used instead.
@param	InIconOverride		Optional name of the slate brush to use for the tool bar image.  If omitted, then the command's icon will be used instead.
@param	InTutorialHighlightName	Optional name to identify this widget and highlight during tutorials
@param   InVisibility Optional Visibility Override. Can be used to show/hide this entry dynamically.
```

<a id="sym-1561071"></a>

## FBaseMenuBuilder::AddMenuEntry

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 282 · prototype

```
void FBaseMenuBuilder::AddMenuEntry(const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FSlateIcon & InIcon,const FUIAction & UIAction,FName InExtensionHook=NAME_None,const EUserInterfaceActionType UserInterfaceActionType=EUserInterfaceActionType::Button,FName InTutorialHighlightName=NAME_None,const TAttribute<FText> & InInputBindingOverride=TAttribute<FText> (),const TAttribute<EVisibility> & InVisibility=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555921)

Комментарий исходника

```
Adds a menu entry without the use of a command

@param	InLabel		Label to show in the menu entry
@param	InToolTip	Tool tip used when hovering over the menu entry
@param	InIcon		The icon to use		
@param	UIAction	Actions to execute on this menu item.
@param	InExtensionHook			The section hook. Can be NAME_None
@param	UserInterfaceActionType	Type of interface action
@param	InTutorialHighlightName	Optional name to identify this widget and highlight during tutorials
@param	InInputBindingOverride  Optional overridden input binding text for this menu entry.  If not set, then the UI action's binding will be used if available.
@param   InVisibility Optional Visibility Override. Can be used to show/hide this entry dynamically.
```

<a id="sym-1561072"></a>

## FBaseMenuBuilder::AddMenuEntry

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 295 · prototype

```
void FBaseMenuBuilder::AddMenuEntry(const FUIAction & UIAction,const TSharedRef<SWidget> Contents,const FName & InExtensionHook=NAME_None,const TAttribute<FText> & InToolTip=TAttribute<FText> (),const EUserInterfaceActionType UserInterfaceActionType=EUserInterfaceActionType::Button,FName InTutorialHighlightName=NAME_None,const TAttribute<EVisibility> & InVisibility=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555922)

Комментарий исходника

```
Adds a menu entry with a custom widget

@param	UIAction				Actions to execute on this menu item.
@param	Contents				Custom widget to display
@param	InExtensionHook			The section hook. Can be NAME_None
@param	InToolTip				Tool tip used when hovering over the menu entry
@param	UserInterfaceActionType	Type of interface action
@param	InTutorialHighlightName	Optional name to identify this widget and highlight during tutorials
@param   InVisibility Optional Visibility Override. Can be used to show/hide this entry dynamically.
```

<a id="sym-1561073"></a>

## FBaseMenuBuilder::AddMenuEntry

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 298 · prototype

```
void FBaseMenuBuilder::AddMenuEntry(const FMenuEntryParams & InMenuEntryParams)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555923)

Комментарий исходника

```
Adds a menu entry with given param struct
```

<a id="sym-1561074"></a>

## FMenuBuilder::FMenuBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 325 · function

```
FMenuBuilder::FMenuBuilder(const bool bInShouldCloseWindowAfterMenuSelection,TSharedPtr<const FUICommandList> InCommandList,TSharedPtr<FExtender> InExtender=TSharedPtr<FExtender> (),const bool bInCloseSelfOnly=false,const ISlateStyle * InStyleSet=& FCoreStyle::Get (),bool bInSearchable=true,FName InMenuName=NAME_None,bool bInRecursivelySearchable=true)
```

AST · строки 325–336

```
326 Инициализирует — : FBaseMenuBuilder( EMultiBoxType::Menu, bInShouldCloseWindowAfterMenuSelection, InCommandList, bInCloseSelfOnly, InExtender, InStyleSet, NAME_None, InMenuName ) , bSectionNeedsToBeApplied(false) , bSearchable(bInSearchable) , bRecursivelySearchable(bInRecursivelySearchable) , bIsEditing(false)
332 Если (bSearchable)
334   Вызывает AddSearchWidget()
```

<a id="sym-1561075"></a>

## FMenuBuilder::MakeWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 343 · prototype

```
TSharedRef<class SWidget> FMenuBuilder::MakeWidget(FMultiBox::FOnMakeMultiBoxBuilderOverride * InMakeMultiBoxBuilderOverride=nullptr)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555924)

Комментарий исходника

```
Creates a widget for this MultiBox

@return  New widget object
```

<a id="sym-1561076"></a>

## FMenuBuilder::MakeWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 344 · prototype

```
TSharedRef<class SWidget> FMenuBuilder::MakeWidget(FMultiBox::FOnMakeMultiBoxBuilderOverride * InMakeMultiBoxBuilderOverride,uint32 MaxHeight)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555925)

<a id="sym-1561077"></a>

## FMenuBuilder::AddMenuSeparator

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 350 · prototype

```
void FMenuBuilder::AddMenuSeparator(FName InExtensionHook=NAME_None,const TAttribute<EVisibility> & InVisibility=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555928)

Комментарий исходника

```
Adds a separator
```

<a id="sym-1561078"></a>

## FMenuBuilder::AddSeparator

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 351 · prototype

```
void FMenuBuilder::AddSeparator(FName InExtensionHook=NAME_None,const TAttribute<EVisibility> & InVisibility=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555929)

<a id="sym-1561079"></a>

## FMenuBuilder::BeginSection

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 361 · prototype

```
void FMenuBuilder::BeginSection(FName InExtensionHook,const TAttribute<FText> & InHeadingText=TAttribute<FText> (),const TAttribute<EVisibility> & InVisibility=TAttribute<EVisibility> (),const TAttribute<FMenuEntryResizeParams> & InResizeParams=TAttribute<FMenuEntryResizeParams> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555926)

Комментарий исходника

```
Starts a section on to the extender section hook stack

@param InExtensionHook	The section hook. Can be NAME_None
@param InHeadingText		The heading text to use. If none, only a separator is used
@param InVisibility Optional Visibility Override. Can be used to show/hide this Section dynamically.
@param InResizeParams	Optional resize parameters and overrides, @see FMenuEntryResizeParams
```

<a id="sym-1561080"></a>

## FMenuBuilder::EndSection

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 366 · prototype

```
void FMenuBuilder::EndSection()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555927)

Комментарий исходника

```
Ends the current section
```

<a id="sym-1561081"></a>

## FMenuBuilder::AddSubMenu

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 383 · prototype

```
void FMenuBuilder::AddSubMenu(const TAttribute<FText> & InMenuLabel,const TAttribute<FText> & InToolTip,const FNewMenuDelegate & InSubMenu,const FUIAction & InUIAction,FName InExtensionHook,const EUserInterfaceActionType InUserInterfaceActionType,const bool bInOpenSubMenuOnClick=false,const FSlateIcon & InIcon=FSlateIcon (),const bool bInShouldCloseWindowAfterMenuSelection=true,const TAttribute<EVisibility> & InVisibility=TAttribute<EVisibility> (),const TAttribute<FText> & InInputBindingOverride=TAttribute<FText> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555930)

Комментарий исходника

```
Adds a sub-menu which is a menu within a menu

@param	InMenuLabel			The text that should be shown for the menu
@param	InToolTip			The tooltip that should be shown when the menu is hovered over
@param	InSubMenu			Sub-Menu object which creates menu entries for the sub-menu
@param	InUIAction			Actions to execute on this menu item.
@param	InExtensionHook		The section hook. Can be NAME_None
@param	InUserInterfaceActionType	Type of interface action
@param bInOpenSubMenuOnClick Sub-menu will open only if the sub-menu entry is clicked
@param	InIcon				The icon to use
@param	bInShouldCloseWindowAfterMenuSelection	Whether the submenu should close after an item is selected
@param   InVisibility Optional Visibility Override. Can be used to show/hide this entry dynamically.
```

<a id="sym-1561082"></a>

## FMenuBuilder::AddSubMenu

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 385 · prototype

```
void FMenuBuilder::AddSubMenu(const TAttribute<FText> & InMenuLabel,const TAttribute<FText> & InToolTip,const FNewMenuDelegate & InSubMenu,const bool bInOpenSubMenuOnClick=false,const FSlateIcon & InIcon=FSlateIcon (),const bool bInShouldCloseWindowAfterMenuSelection=true,FName InExtensionHook=NAME_None,FName InTutorialHighlightName=NAME_None,const TAttribute<EVisibility> & InVisibility=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555931)

<a id="sym-1561083"></a>

## FMenuBuilder::AddSubMenu

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 387 · prototype

```
void FMenuBuilder::AddSubMenu(const TSharedRef<SWidget> Contents,const FNewMenuDelegate & InSubMenu,const bool bInOpenSubMenuOnClick=false,const bool bInShouldCloseWindowAfterMenuSelection=true,const TAttribute<EVisibility> & InVisibility=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555932)

<a id="sym-1561084"></a>

## FMenuBuilder::AddSubMenu

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 389 · prototype

```
void FMenuBuilder::AddSubMenu(const FUIAction & UIAction,const TSharedRef<SWidget> Contents,const FNewMenuDelegate & InSubMenu,const bool bInShouldCloseWindowAfterMenuSelection=true,const TAttribute<EVisibility> & InVisibility=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555933)

<a id="sym-1561085"></a>

## FMenuBuilder::AddWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 400 · prototype

```
void FMenuBuilder::AddWidget(TSharedRef<SWidget> InWidget,const FText & InLabel,bool bInNoIndent=false,bool bInSearchable=true,const TAttribute<FText> & InToolTipText=FText ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555937)

Комментарий исходника

```
Adds any widget to the menu

@param	InWidget			The widget that should be shown in the menu
@param	InLabel				Optional label text to be added to the left of the content
@param	bInNoIndent			If true, removes the padding from the left of the widget that lines it up with other menu items (default == false)
@param	bInSearchable		If true, widget will be searchable (default == true)
@param	InToolTipText		Optional tooltip text to be added to the widget and label
```

<a id="sym-1561086"></a>

## FMenuBuilder::AddWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 412 · prototype

```
void FMenuBuilder::AddWidget(const TSharedRef<SWidget> & InWidget,const FText & InLabel,const FMenuEntryStyleParams & InStyleParams,bool bInSearchable=true,const TAttribute<FText> & InToolTipText=FText (),const TAttribute<FSlateIcon> & InIcon=TAttribute<FSlateIcon> (),const TAttribute<EVisibility> & InVisibility=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555938)

Комментарий исходника

```
Adds any widget to the menu

@param	InWidget			The widget that should be shown in the menu
@param	InLabel				Optional label text to be added to the left of the content
@param	InStyleParams		Optional style parameters and overrides, @see FMenuEntryStyleParams
@param	bInSearchable		If true, widget will be searchable (default == true)
@param	InToolTipText		Optional tooltip text to be added to the widget and label
@param	InIcon				Optional icon to be shown to the left of the label/content
```

<a id="sym-1561087"></a>

## FMenuBuilder::AddWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 425 · prototype

```
void FMenuBuilder::AddWidget(const TSharedRef<SWidget> & InWidget,const FText & InLabel,const FMenuEntryStyleParams & InStyleParams,const TAttribute<FMenuEntryResizeParams> & InResizeParams,bool bInSearchable=true,const TAttribute<FText> & InToolTipText=FText (),const TAttribute<FSlateIcon> & InIcon=TAttribute<FSlateIcon> (),const TAttribute<EVisibility> & InVisibility=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555939)

Комментарий исходника

```
Adds any widget to the menu

@param	InWidget			The widget that should be shown in the menu
@param	InLabel				Optional label text to be added to the left of the content
@param	InStyleParams		Optional style parameters and overrides, @see FMenuEntryStyleParams
@param	InResizeParams		Optional resize parameters and overrides, @see FMenuEntryResizeParams
@param	bInSearchable		If true, widget will be searchable (default == true)
@param	InToolTipText		Optional tooltip text to be added to the widget and label
@param	InIcon				Optional icon to be shown to the left of the label/content
```

<a id="sym-1561088"></a>

## FMenuBuilder::AddSearchWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 431 · prototype

```
void FMenuBuilder::AddSearchWidget()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555940)

Комментарий исходника

```
Adds the widget the multibox will use for searching
```

<a id="sym-1561089"></a>

## FMenuBuilder::SetIsEditing

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 433 · function

```
void FMenuBuilder::SetIsEditing(bool bInIsEditing)
```

Выполняет присваивание bIsEditing из bInIsEditing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 433–433

```
433 Записывает в bIsEditing значение bInIsEditing
```

<a id="sym-1561090"></a>

## FMenuBuilder::ApplyHook

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 437 · prototype

```
void FMenuBuilder::ApplyHook(FName InExtensionHook,EExtensionHook::Position HookPosition)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555941)

Комментарий исходника

```
FMultiBoxBuilder interface
```

<a id="sym-1561091"></a>

## FMenuBuilder::ApplySectionBeginning

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 438 · prototype

```
void FMenuBuilder::ApplySectionBeginning()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555942)

<a id="sym-1561092"></a>

## FMenuBuilder::AddWrapperSubMenu

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 448 · prototype

```
void FMenuBuilder::AddWrapperSubMenu(const FText & InMenuLabel,const FText & InToolTip,const FOnGetContent & InSubMenu,const FSlateIcon & InIcon)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555934)

Комментарий исходника

```
Adds a sub-menu which is a menu within a menu

@param	InMenuLabel			The text that should be shown for the menu
@param	InToolTip			The tooltip that should be shown when the menu is hovered over
@param	InSubMenu			Sub-Menu object which creates the sub-menu
```

<a id="sym-1561093"></a>

## FMenuBuilder::AddWrapperSubMenu

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 450 · prototype

```
void FMenuBuilder::AddWrapperSubMenu(const FText & InMenuLabel,const FText & InToolTip,const FOnGetContent & InSubMenu,const FSlateIcon & InIcon,const FUIAction & UIAction)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555935)

<a id="sym-1561094"></a>

## FMenuBuilder::AddWrapperSubMenu

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 459 · prototype

```
void FMenuBuilder::AddWrapperSubMenu(const FText & InMenuLabel,const FText & InToolTip,const TSharedPtr<SWidget> & InSubMenu,const FSlateIcon & InIcon)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555936)

Комментарий исходника

```
Adds a sub-menu which is a menu within a menu

@param	InMenuLabel			The text that should be shown for the menu
@param	InToolTip			The tooltip that should be shown when the menu is hovered over
@param	InSubMenu			Sub-Menu object
```

<a id="sym-1561095"></a>

## FMenuBuilder::SetSearchable

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 461 · function

```
void FMenuBuilder::SetSearchable(bool bIsSearchable)
```

Выполняет присваивание bSearchable из bIsSearchable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 461–461

```
461 Записывает в bSearchable значение bIsSearchable
```

<a id="sym-1561096"></a>

## FMenuBarBuilder::FMenuBarBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 504 · function

```
FMenuBarBuilder::FMenuBarBuilder(TSharedPtr<const FUICommandList> InCommandList,TSharedPtr<FExtender> InExtender=TSharedPtr<FExtender> (),const ISlateStyle * InStyleSet=& FCoreStyle::Get (),FName InMenuName=NAME_None)
```

AST · строки 504–508

```
505 Инициализирует — : FBaseMenuBuilder( EMultiBoxType::MenuBar, false, InCommandList, false, InExtender, InStyleSet, NAME_None, InMenuName )
507 Вызывает MultiBox->SetStyle(InStyleSet, "WindowMenuBar")
```

<a id="sym-1561097"></a>

## FMenuBarBuilder::AddPullDownMenu

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 518 · prototype

```
void FMenuBarBuilder::AddPullDownMenu(const TAttribute<FText> & InMenuLabel,const TAttribute<FText> & InToolTip,const FNewMenuDelegate & InPullDownMenu,FName InExtensionHook=NAME_None,FName InTutorialHighlightName=NAME_None)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555943)

Комментарий исходника

```
Adds a pull down menu

@param	InMenuLabel			The text that should be shown for the menu
@param	InToolTip			The tooltip that should be shown when the menu is hovered over
@param	InPullDownMenu		Pull down menu object for the menu to add.
```

<a id="sym-1561098"></a>

## FMenuBarBuilder::AddPullDownMenu

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 527 · prototype

```
void FMenuBarBuilder::AddPullDownMenu(const TAttribute<FText> & InMenuLabel,const TAttribute<FText> & InToolTip,const FOnGetContent & InMenuContentGenerator,FName InExtensionHook=NAME_None,FName InTutorialHighlightName=NAME_None)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555944)

Комментарий исходника

```
Adds a pull down menu

@param	InMenuLabel				The text that should be shown for the menu
@param	InToolTip				The tooltip that should be shown when the menu is hovered over
@param	InMenuContentGenerator	Delegate that generates a widget for this pulldown menu's content.  Called when the menu is summoned.
```

<a id="sym-1561099"></a>

## FMenuBarBuilder::ApplyHook

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 531 · prototype

```
void FMenuBarBuilder::ApplyHook(FName InExtensionHook,EExtensionHook::Position HookPosition)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555945)

Комментарий исходника

```
FMultiBoxBuilder interface
```

<a id="sym-1561100"></a>

## FToolBarBuilder::FToolBarBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 545 · function

```
FToolBarBuilder::FToolBarBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender,EOrientation Orientation,const bool InForceSmallIcons=false,const bool bUniform=false)
```

AST · строки 545–552

```
546 Инициализирует — : FMultiBoxBuilder(bUniform ? EMultiBoxType::UniformToolBar : (Orientation == Orient_Horizontal) ? EMultiBoxType::ToolBar : EMultiBoxType::VerticalToolBar, InCustomization, false, InCommandList, InExtender) , bSectionNeedsToBeApplied(false) , bSectionShouldHaveSeparator(true) , bIsFocusable(true) , bForceSmallIcons(InForceSmallIcons)
551 Пустое тело функции.
```

<a id="sym-1561101"></a>

## FToolBarBuilder::FToolBarBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 559 · function

```
FToolBarBuilder::FToolBarBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender=nullptr,const bool InForceSmallIcons=false)
```

AST · строки 559–567

```
560 Инициализирует — : FMultiBoxBuilder(EMultiBoxType::ToolBar, InCustomization, false, InCommandList, InExtender) , bSectionNeedsToBeApplied(false) , bSectionShouldHaveSeparator(true) , bIsFocusable(true) , bForceSmallIcons(InForceSmallIcons)
566 Записывает в MultiBox->bIsFocusable значение bIsFocusable
```

<a id="sym-1561102"></a>

## FToolBarBuilder::SetLabelVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 569 · function

```
void FToolBarBuilder::SetLabelVisibility(EVisibility InLabelVisibility)
```

Выполняет присваивание LabelVisibility из InLabelVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 569–569

```
569 Записывает в LabelVisibility значение InLabelVisibility
```

<a id="sym-1561103"></a>

## FToolBarBuilder::SetIsFocusable

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 571 · prototype

```
void FToolBarBuilder::SetIsFocusable(bool bInIsFocusable)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555946)

<a id="sym-1561104"></a>

## FToolBarBuilder::SetAllowWrapButton

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 574 · prototype

```
void FToolBarBuilder::SetAllowWrapButton(const TOptional<bool> & bInAllowWrapButton) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555947)

Комментарий исходника

```
Whether to allow the wrap button/overflow menu, if applicable. Defaults to the style.
```

<a id="sym-1561105"></a>

## FToolBarBuilder::AddToolBarButton

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 581 · prototype

```
void FToolBarBuilder::AddToolBarButton(const FButtonArgs & ButtonArgs)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555949)

Комментарий исходника

```
Adds a tool bar button

@param	ButtonArgs The Parameters object which will provide the data to initialize the button
```

<a id="sym-1561106"></a>

## FToolBarBuilder::AddToolBarButton

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 597 · prototype

```
TSharedPtr<FToolBarButtonBlock> FToolBarBuilder::AddToolBarButton(const TSharedPtr<const FUICommandInfo> InCommand,FName InExtensionHook=NAME_None,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIconOverride=TAttribute<FSlateIcon> (),FName InTutorialHighlightName=NAME_None,FNewMenuDelegate InCustomMenuDelegate=FNewMenuDelegate (),TAttribute<EVisibility> InVisibilityOverride=TAttribute<EVisibility> (),TAttribute<FText> InToolbarLabelOverride=TAttribute<FText> (),const TAttribute<FMenuEntryResizeParams> & InResizeParams=TAttribute<FMenuEntryResizeParams> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555948)

Комментарий исходника

```
Adds a tool bar button

@param	InCommand				The command associated with this tool bar button
@param	InExtensionHook			The section hook. Can be NAME_None.
@param	InLabelOverride			Optional label override.  If omitted, then the action's label will be used instead.
@param	InToolTipOverride		Optional tool tip override.	 If omitted, then the action's label will be used instead.
@param	InIconOverride			Optional name of the slate brush to use for the tool bar image.  If omitted, then the action's icon will be used instead.
@param	InTutorialHighlightName	Name to identify this widget and highlight during tutorials
@param	InCustomMenuDelegate	Optional custom menu delegate for cases where the toolbar is compressed into a menu
@param	InVisibilityOverride	Optional visibility override which, if set and returning anything but Visible, overrides the visibility of the toolbar button.
@param	InToolbarLabelOverride	Optional label override for when this block appears in a toolbar. If omitted, then the action's label will be used instead.
@param	InResizeParams			Optional resize parameters to control how this entry behaves during toolbar resizing.
```

<a id="sym-1561107"></a>

## FToolBarBuilder::AddToolBarButton

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 624 · prototype

```
TSharedPtr<FToolBarButtonBlock> FToolBarBuilder::AddToolBarButton(const FUIAction & InAction,FName InExtensionHook=NAME_None,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIconOverride=TAttribute<FSlateIcon> (),const EUserInterfaceActionType UserInterfaceActionType=EUserInterfaceActionType::Button,FName InTutorialHighlightName=NAME_None,TAttribute<EVisibility> InVisibilityOverride=TAttribute<EVisibility> (),TAttribute<FText> InToolbarLabelOverride=TAttribute<FText> (),const TAttribute<FMenuEntryResizeParams> & InResizeParams=TAttribute<FMenuEntryResizeParams> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555950)

Комментарий исходника

```
Adds a tool bar button

@param	InAction				Actions to execute on this menu item.
@param	InExtensionHook			The section hook. Can be NAME_None.
@param	InLabelOverride			Optional label override.  If omitted, then the action's label will be used instead.
@param	InToolTipOverride		Optional tool tip override.	 If omitted, then the action's label will be used instead.
@param	InIconOverride			Optional icon to use for the tool bar image.  If omitted, then the action's icon will be used instead.
@param	UserInterfaceActionType	Type of interface action
@param	InTutorialHighlightName	Name to identify this widget and highlight during tutorials
@param	InVisibilityOverride	Optional visibility override which, if set and returning anything but Visible, overrides the visibility of the toolbar button.
@param	InToolbarLabelOverride	Optional label override for when this block appears in a toolbar. If omitted, then the action's label will be used instead.
@param	InResizeParams			Optional resize parameters to control how this entry behaves during toolbar resizing.
```

<a id="sym-1561108"></a>

## FToolBarBuilder::AddComboButton

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 653 · prototype

```
TSharedPtr<class FToolBarComboButtonBlock> FToolBarBuilder::AddComboButton(const FUIAction & InAction,const FOnGetContent & InMenuContentGenerator,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIconOverride=TAttribute<FSlateIcon> (),bool bInSimpleComboBox=false,FName InTutorialHighlightName=NAME_None,TAttribute<EVisibility> InVisibilityOverride=TAttribute<EVisibility> (),TAttribute<FText> InToolbarLabelOverride=TAttribute<FText> (),TAttribute<EMenuPlacement> InPlacementOverride=TAttribute<EMenuPlacement> (),const EUserInterfaceActionType InUserInterfaceActionType=EUserInterfaceActionType::Button,const TAttribute<FMenuEntryResizeParams> & InResizeParams=TAttribute<FMenuEntryResizeParams> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555951)

Комментарий исходника

```
Adds a combo button

@param	InAction					UI action that sets the enabled state for this combo button
@param	InMenuContentGenerator		Delegate that generates a widget for this combo button's menu content. Called when the menu is summoned.
@param	InLabelOverride				Optional label override.  If omitted, then the action's label will be used instead.
@param	InToolTipOverride			Optional tool tip override.	 If omitted, then the action's label will be used instead.
@param	InIconOverride				Optional icon to use for the tool bar image.  If omitted, then the action's icon will be used instead.
@param	bInSimpleComboBox			If true, the icon and label won't be displayed
@param	InTutorialHighlightName		Name to identify this widget and highlight during tutorials
@param	InVisibilityOverride		Optional visibility override which, if set and returning anything but Visible, overrides the visibility of the combo button.
@param	InToolbarLabelOverride		Optional label override for when this block appears in a toolbar.  If omitted, then the action's label will be used instead.
@param	InPlacementOverride			Optional override placement to customize menu placement once opened via e.g. a toolbar menu button.
@param	InUserInterfaceActionType	Optional user interface action type to use if a command isn't bound. If a command is bound, we use the action type associated with the command instead.
@param	InResizeParams			Optional resize parameters to control how this entry behaves during toolbar resizing.
```

<a id="sym-1561109"></a>

## FToolBarBuilder::AddToolbarStackButton

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 674 · prototype

```
void FToolBarBuilder::AddToolbarStackButton(const TSharedPtr<const FUICommandInfo> InCommand,FName InTutorialHighlightName=NAME_None)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555952)

Комментарий исходника

```
Adds a tool bar stack button

@param	InCommand				The command associated with this tool bar button
@param	InTutorialHighlightName	Name to identify this widget and highlight during tutorials
```

<a id="sym-1561110"></a>

## FToolBarBuilder::AddToolBarWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 685 · prototype

```
void FToolBarBuilder::AddToolBarWidget(TSharedRef<SWidget> InWidget,const TAttribute<FText> & InLabel=TAttribute<FText> (),FName InTutorialHighlightName=NAME_None,bool bInSearchable=true,const TAttribute<FText> & InToolTip=TAttribute<FText> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555953)

Комментарий исходника

```
Adds any widget to the toolbar

@param	InWidget				The widget that should be shown in the toolbar
@param	InLabel                 Optional Label.  
@param	InTutorialHighlightName	Name to identify this widget and highlight during tutorials
@param	bInSearchable			If true, widget will be searchable (default == true)
@param	InToolTip				Optional tool tip
```

<a id="sym-1561111"></a>

## FToolBarBuilder::AddWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 697 · prototype

```
void FToolBarBuilder::AddWidget(TSharedRef<SWidget> InWidget,FName InTutorialHighlightName=NAME_None,bool bInSearchable=true,EHorizontalAlignment InAlignment=HAlign_Fill,FNewMenuDelegate InCustomMenuDelegate=FNewMenuDelegate (),TAttribute<EVisibility> InVisibilityOverride=TAttribute<EVisibility> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555956)

Комментарий исходника

```
Adds any widget to the toolbar

@param	InWidget				The widget that should be shown in the toolbar
@param	InTutorialHighlightName	Name to identify this widget and highlight during tutorials
@param	bInSearchable			If true, widget will be searchable (default == true)
@param	InAlignment				Horizontal alignment for the widget inside the toolbar
@param	InCustomMenuDelegate	Optional custom menu delegate for cases where the toolbar is compressed into a menu
@param	InVisibilityOverride	Optional visibility override which, if set and returning anything but Visible, overrides the visibility of the widget.
```

<a id="sym-1561112"></a>

## FToolBarBuilder::AddWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 717 · prototype

```
void FToolBarBuilder::AddWidget(TSharedRef<SWidget> InWidget,const FMenuEntryStyleParams & InStyleParams,FName InTutorialHighlightName=NAME_None,bool bInSearchable=true,FNewMenuDelegate InCustomMenuDelegate=FNewMenuDelegate (),TAttribute<EVisibility> InVisibilityOverride=TAttribute<EVisibility> (),const TAttribute<FMenuEntryResizeParams> & InResizeParams=TAttribute<FMenuEntryResizeParams> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555957)

Комментарий исходника

```
Adds any widget to the toolbar

@param	InWidget				The widget that should be shown in the toolbar
@param	InStyleParams			Style parameters for the widget inside the toolbar
@param	InTutorialHighlightName	Name to identify this widget and highlight during tutorials
@param	bInSearchable			If true, widget will be searchable (default == true)
@param	InCustomMenuDelegate	Optional custom menu delegate for cases where the toolbar is compressed into a menu
@param	InVisibilityOverride	Optional visibility override which, if set and returning anything but Visible, overrides the visibility of the widget.
@param	InResizeParams			Optional resize parameters to control how this entry behaves during toolbar resizing.
```

<a id="sym-1561113"></a>

## FToolBarBuilder::AddSeparator

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 735 · prototype

```
void FToolBarBuilder::AddSeparator(FName InExtensionHook=NAME_None,TAttribute<EVisibility> InVisibilityOverride=TAttribute<EVisibility> (),const TAttribute<FMenuEntryResizeParams> & InResizeParams=TAttribute<FMenuEntryResizeParams> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555959)

Комментарий исходника

```
Adds a toolbar separator

@param	InExtensionHook			Optional extensibility hook.
@param	InVisibilityOverride	Optional visibility override which, if set and returning anything but Visible,
overrides the visibility of the separator.
@param	InResizeParams			Optional resize parameters to control how this entry behaves during toolbar resizing.
```

<a id="sym-1561114"></a>

## FToolBarBuilder::BeginSection

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 749 · prototype

```
void FToolBarBuilder::BeginSection(FName InExtensionHook,bool bInSectionShouldHaveSeparator=true,const TAttribute<FMenuEntryResizeParams> & InResizeParams=TAttribute<FMenuEntryResizeParams> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555960)

Комментарий исходника

```
Starts a section on to the extender section hook stack

@param InExtensionHook				The section hook. Can be NAME_None
@param bInSectionShouldHaveSeparator	Whether this section should have a separator to its left (this doesn't apply
@param InResizeParams				Optional resize parameters to control how this section behaves during toolbar resizing. Note that this currently only supports wrapping options.
to the first section added, because that never gets a separator).
```

<a id="sym-1561115"></a>

## FToolBarBuilder::EndSection

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 754 · prototype

```
void FToolBarBuilder::EndSection()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555961)

Комментарий исходника

```
Ends the current section
```

<a id="sym-1561116"></a>

## FToolBarBuilder::BeginBlockGroup

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 759 · prototype

```
void FToolBarBuilder::BeginBlockGroup()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555967)

Комментарий исходника

```
Starts a new Group block, must be used in conjunction with EndBlockGroup
```

<a id="sym-1561117"></a>

## FToolBarBuilder::EndBlockGroup

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 764 · prototype

```
void FToolBarBuilder::EndBlockGroup()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555964)

Комментарий исходника

```
End a group block, must be used in conjunction with BeginBlockGroup.
```

<a id="sym-1561118"></a>

## FToolBarBuilder::BeginStyleOverride

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 770 · prototype

```
void FToolBarBuilder::BeginStyleOverride(FName StyleOverrideName)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555965)

Комментарий исходника

```
Overrides the style being used by this toolbar with a different one for the
The override will be used for any added blocks until EndStyleOverride is called
```

<a id="sym-1561119"></a>

## FToolBarBuilder::EndStyleOverride

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 771 · prototype

```
void FToolBarBuilder::EndStyleOverride()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555966)

<a id="sym-1561120"></a>

## FToolBarBuilder::FToolBarBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 774 · function

```
FToolBarBuilder::FToolBarBuilder(EMultiBoxType InType,TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender=TSharedPtr<FExtender> (),const bool InForceSmallIcons=false)
```

AST · строки 774–781

```
775 Инициализирует — : FMultiBoxBuilder(InType, InCustomization, false, InCommandList, InExtender) , bSectionNeedsToBeApplied(false) , bSectionShouldHaveSeparator(true) , bIsFocusable(false) , bForceSmallIcons(InForceSmallIcons)
780 Пустое тело функции.
```

<a id="sym-1561121"></a>

## FToolBarBuilder::ApplyHook

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 785 · prototype

```
void FToolBarBuilder::ApplyHook(FName InExtensionHook,EExtensionHook::Position HookPosition)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555962)

Комментарий исходника

```
FMultiBoxBuilder interface
```

<a id="sym-1561122"></a>

## FToolBarBuilder::ApplySectionBeginning

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 786 · prototype

```
void FToolBarBuilder::ApplySectionBeginning()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555963)

<a id="sym-1561123"></a>

## FToolBarBuilder::InitializeToolBarButtonBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 788 · prototype

```
void FToolBarBuilder::InitializeToolBarButtonBlock(TSharedPtr<FToolBarButtonBlock> ButtonRowBlock,const FButtonArgs & ButtonArgs)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555972)

<a id="sym-1561124"></a>

## FToolBarBuilder::AddWidgetInternal

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 791 · prototype

```
void FToolBarBuilder::AddWidgetInternal(TSharedRef<SWidget> InWidget,const FMenuEntryStyleParams & InStyleParams,FName InTutorialHighlightName=NAME_None,bool bInSearchable=true,FNewMenuDelegate InCustomMenuDelegate=FNewMenuDelegate (),TAttribute<EVisibility> InVisibilityOverride=TAttribute<EVisibility> (),const TAttribute<FMenuEntryResizeParams> & InResizeParams=TAttribute<FMenuEntryResizeParams> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555958)

Комментарий исходника

```
Handles AddWidget calls
```

<a id="sym-1561125"></a>

## FVerticalToolBarBuilder::FVerticalToolBarBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 834 · function

```
FVerticalToolBarBuilder::FVerticalToolBarBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender=nullptr,const bool InForceSmallIcons=false)
```

AST · строки 834–838

```
835 Инициализирует — : FToolBarBuilder(EMultiBoxType::VerticalToolBar, InCommandList, InCustomization, InExtender, InForceSmallIcons)
837 Вызывает this->SetStyle(&FAppStyle::Get(), "FVerticalToolBar")
```

<a id="sym-1561126"></a>

## FUniformToolBarBuilder::FUniformToolBarBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 849 · function

```
FUniformToolBarBuilder::FUniformToolBarBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender=nullptr,const bool InForceSmallIcons=false)
```

AST · строки 849–852

```
850 Инициализирует — : FToolBarBuilder(EMultiBoxType::UniformToolBar, InCommandList, InCustomization, InExtender, InForceSmallIcons)
851 Пустое тело функции.
```

<a id="sym-1561127"></a>

## FSlimHorizontalToolBarBuilder::FSlimHorizontalToolBarBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 863 · function

```
FSlimHorizontalToolBarBuilder::FSlimHorizontalToolBarBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender=nullptr,const bool InForceSmallIcons=false)
```

AST · строки 863–866

```
864 Инициализирует — : FToolBarBuilder(EMultiBoxType::SlimHorizontalToolBar, InCommandList, InCustomization, InExtender, InForceSmallIcons)
865 Пустое тело функции.
```

<a id="sym-1561128"></a>

## FButtonRowBuilder::FButtonRowBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 880 · function

```
FButtonRowBuilder::FButtonRowBuilder(TSharedPtr<const FUICommandList> InCommandList,TSharedPtr<FExtender> InExtender=TSharedPtr<FExtender> ())
```

AST · строки 880–883

```
881 Инициализирует — : FMultiBoxBuilder(EMultiBoxType::ButtonRow, FMultiBoxCustomization::None, false, InCommandList, InExtender)
882 Пустое тело функции.
```

<a id="sym-1561129"></a>

## FButtonRowBuilder::AddButton

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 894 · prototype

```
void FButtonRowBuilder::AddButton(const TSharedPtr<const FUICommandInfo> InCommand,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const FSlateIcon & InIconOverride=FSlateIcon ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555968)

Комментарий исходника

```
Adds a button to a row

@param	InCommand				The command associated with this tool bar button
@param	InLabelOverride			Optional label override.  If omitted, then the action's label will be used instead.
@param	InToolTipOverride		Optional tool tip override.	 If omitted, then the action's label will be used instead.
@param	InIconOverride			Optional icon to use for the tool bar image.  If omitted, then the action's icon will be used instead.
```

<a id="sym-1561130"></a>

## FButtonRowBuilder::AddButton

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 905 · prototype

```
void FButtonRowBuilder::AddButton(const FText & InLabel,const FText & InToolTip,const FUIAction & InUIAction,const FSlateIcon & InIcon=FSlateIcon (),const EUserInterfaceActionType InUserInterfaceActionType=EUserInterfaceActionType::Button)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555969)

Комментарий исходника

```
Adds a button to a row

@param	InLabel					The button label to display
@param	InToolTip				The tooltip for the button
@param	InUIAction				Action to execute when the button is clicked or when state should be checked
@param	InIcon					The icon for the button
@param	InUserInterfaceActionType	The style of button to display
```

<a id="sym-1561131"></a>

## FButtonRowBuilder::ApplyHook

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 909 · function

```
void FButtonRowBuilder::ApplyHook(FName InExtensionHook,EExtensionHook::Position HookPosition)
```

AST · строки 909–909

```
909 Пустое тело функции.
```

<a id="sym-1561132"></a>

## FSlimHorizontalUniformToolBarBuilder::FSlimHorizontalUniformToolBarBuilder

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 920 · prototype

```
FSlimHorizontalUniformToolBarBuilder::FSlimHorizontalUniformToolBarBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender=nullptr,const bool InForceSmallIcons=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555970)

Комментарий исходника

```
Constructor

@param	InCommandList	The action list that maps command infos to delegates that should be called for each command associated with a multiblock widget
```

<a id="sym-1561133"></a>

## FSlimHorizontalUniformToolBarBuilder::AddToolBarButton

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxBuilder.h, строка 922 · prototype

```
void FSlimHorizontalUniformToolBarBuilder::AddToolBarButton(const FButtonArgs & ButtonArgs)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555971)

<a id="sym-1561134"></a>

## FMultiBoxSettings::DECLARE_DELEGATE_RetVal_FourParams

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 94 · prototype

```
FMultiBoxSettings::DECLARE_DELEGATE_RetVal_FourParams(TSharedRef<SToolTip>,FConstructToolTip,const TAttribute<FText> &,const TSharedPtr<SWidget> &,const TSharedPtr<const FUICommandInfo> &,bool)
```

Явное объявление · строки 94–94

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SToolTip>,FConstructToolTip,const TAttribute<FText> &,const TSharedPtr<SWidget> &,const TSharedPtr<const FUICommandInfo> &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1561135"></a>

## FMultiBoxSettings::FMultiBoxSettings

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 103 · prototype

```
FMultiBoxSettings::FMultiBoxSettings()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555811)

<a id="sym-1561136"></a>

## FMultiBoxSettings::ConstructDefaultToolTip

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 105 · prototype

```
TSharedRef<SToolTip> FMultiBoxSettings::ConstructDefaultToolTip(const TAttribute<FText> & ToolTipText,const TSharedPtr<SWidget> & OverrideContent,const TSharedPtr<const FUICommandInfo> & Action,bool ShowActionShortcut=true)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555812)

<a id="sym-1561137"></a>

## FMultiBoxSettings::ResetToolTipConstructor

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 107 · prototype

```
void FMultiBoxSettings::ResetToolTipConstructor()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555814)

<a id="sym-1561138"></a>

## FMultiBoxCustomization::AllowCustomization

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 114 · function

```
FMultiBoxCustomization FMultiBoxCustomization::AllowCustomization(FName InCustomizationName)
```

AST · строки 114–118

```
116 Вызывает ensure( InCustomizationName != NAME_None )
117 Возвращает FMultiBoxCustomization( InCustomizationName )
```

<a id="sym-1561139"></a>

## FMultiBoxCustomization::GetCustomizationName

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 120 · function

```
FName FMultiBoxCustomization::GetCustomizationName() const
```

AST · строки 120–120

```
120 Возвращает CustomizationName
```

<a id="sym-1561140"></a>

## FMultiBoxCustomization::FMultiBoxCustomization

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 122 · function

```
FMultiBoxCustomization::FMultiBoxCustomization(FName InCustomizationName)
```

AST · строки 122–124

```
123 Инициализирует — : CustomizationName( InCustomizationName )
124 Пустое тело функции.
```

<a id="sym-1561141"></a>

## EMultiBlockLocation::ToName

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 152 · function

```
FName EMultiBlockLocation::ToName(FName StyleName,Type InLocation)
```

AST · строки 152–164

```
154 Выбор ветви — switch(InLocation)
156   Ветка Start
157     Возвращает ISlateStyle::Join(StyleName, ".Start")
158   Ветка Middle
159     Возвращает ISlateStyle::Join(StyleName, ".Middle")
160   Ветка End
161     Возвращает ISlateStyle::Join(StyleName, ".End")
163 Возвращает StyleName
```

<a id="sym-1561142"></a>

## EMultiBlockLocation::ToHorizontalMargin

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 176 · function

```
FMargin EMultiBlockLocation::ToHorizontalMargin(EMultiBoxType InBoxType,Type InLocation,FMargin Margin)
```

AST · строки 176–204

```
178 Если (InBoxType == EMultiBoxType::VerticalToolBar || InBoxType == EMultiBoxType::Menu)
181   Выбор ветви — switch (InLocation)
183     Ветка Start
184       Возвращает FMargin(Margin.Left, Margin.Top, Margin.Right, 0.f)
185     Ветка Middle
186       Возвращает FMargin(Margin.Left, 0.f, Margin.Right, 0.f)
187     Ветка End
188       Возвращает FMargin(Margin.Left, 0.f, Margin.Right, Margin.Bottom)
190   Возвращает Margin
194 Выбор ветви — switch (InLocation)
196   Ветка Start
197     Возвращает FMargin(Margin.Left, Margin.Top, 0.f, Margin.Bottom)
198   Ветка Middle
199     Возвращает FMargin(0.f, Margin.Top, 0.f, Margin.Bottom)
200   Ветка End
201     Возвращает FMargin(0.f, Margin.Top, Margin.Right, Margin.Bottom)
203 Возвращает Margin
```

<a id="sym-1561143"></a>

## FMenuEntryStyleParams::FMenuEntryStyleParams

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 212 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMenuEntryStyleParams::FMenuEntryStyleParams()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561144"></a>

## FMenuEntryStyleParams::FMenuEntryStyleParams

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 213 · prototype

```
FMenuEntryStyleParams::FMenuEntryStyleParams(FMenuEntryStyleParams &&)
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561145"></a>

## FMenuEntryStyleParams::FMenuEntryStyleParams

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 214 · prototype

```
FMenuEntryStyleParams::FMenuEntryStyleParams(const FMenuEntryStyleParams &)
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561146"></a>

## FMenuEntryStyleParams::operator =

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 215 · prototype

```
FMenuEntryStyleParams & FMenuEntryStyleParams::operator =(FMenuEntryStyleParams &&)
```

Явное объявление · строки 215–215

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1561147"></a>

## FMenuEntryStyleParams::operator =

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxDefs.h, строка 216 · prototype

```
FMenuEntryStyleParams & FMenuEntryStyleParams::operator =(const FMenuEntryStyleParams &)
```

Явное объявление · строки 216–216

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1561148"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxExtender.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FMenuBarExtensionDelegate,class FMenuBarBuilder &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FMenuBarExtensionDelegate,class FMenuBarBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1561149"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxExtender.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FMenuExtensionDelegate,class FMenuBuilder &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FMenuExtensionDelegate,class FMenuBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1561150"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxExtender.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FToolBarExtensionDelegate,class FToolBarBuilder &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolBarExtensionDelegate,class FToolBarBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1561151"></a>

## FExtender::AddMenuBarExtension

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxExtender.h, строка 55 · prototype

```
TSharedRef<const FExtensionBase> FExtender::AddMenuBarExtension(FName ExtensionHook,EExtensionHook::Position HookPosition,const TSharedPtr<FUICommandList> & CommandList,const FMenuBarExtensionDelegate & MenuBarExtensionDelegate)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555988)

Комментарий исходника

```
Extends a menu bar at the specified extension point

@param	ExtensionHook			Part of the menu to extend.  You can extend the same point multiple times, and extensions will be applied in the order they were registered.
@param	HookPosition			Where to apply hooks in relation to the extension hook
@param	CommandList				The UI command list responsible for handling actions for the menu items you'll be extending the menu with
@param	MenuExtensionDelegate	Called to populate the part of the menu you're extending

@return	Pointer to the new extension object.  You can use this later to remove the extension.
```

<a id="sym-1561152"></a>

## FExtender::AddMenuExtension

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxExtender.h, строка 68 · prototype

```
TSharedRef<const FExtensionBase> FExtender::AddMenuExtension(FName ExtensionHook,EExtensionHook::Position HookPosition,const TSharedPtr<FUICommandList> & CommandList,const FMenuExtensionDelegate & MenuExtensionDelegate)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555989)

Комментарий исходника

```
Extends a menu at the specified extension point

@param	ExtensionHook			Part of the menu to extend.  You can extend the same point multiple times, and extensions will be applied in the order they were registered.
@param	HookPosition			Where to apply hooks in relation to the extension hook
@param	CommandList				The UI command list responsible for handling actions for the menu items you'll be extending the menu with
@param	MenuExtensionDelegate	Called to populate the part of the menu you're extending

@return	Pointer to the new extension object.  You can use this later to remove the extension.
```

<a id="sym-1561153"></a>

## FExtender::AddToolBarExtension

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxExtender.h, строка 81 · prototype

```
TSharedRef<const FExtensionBase> FExtender::AddToolBarExtension(FName ExtensionHook,EExtensionHook::Position HookPosition,const TSharedPtr<FUICommandList> & CommandList,const FToolBarExtensionDelegate & ToolBarExtensionDelegate)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555990)

Комментарий исходника

```
Extends a tool bar at the specified extension point

@param	ExtensionHook			Part of the menu to extend.  You can extend the same point multiple times, and extensions will be applied in the order they were registered.
@param	HookPosition			Where to apply hooks in relation to the extension hook
@param	CommandList				The UI command list responsible for handling actions for the toolbar items you'll be extending the menu with
@param	ToolbarExtensionDelegate	Called to populate the part of the toolbar you're extending

@return	Pointer to the new extension object.  You can use this later to remove the extension.
```

<a id="sym-1561154"></a>

## FExtender::RemoveExtension

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxExtender.h, строка 89 · prototype

```
void FExtender::RemoveExtension(const TSharedRef<const FExtensionBase> & Extension)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555991)

Комментарий исходника

```
Removes an existing extension.

@param	Extension	The extension to remove
```

<a id="sym-1561155"></a>

## FExtender::Apply

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxExtender.h, строка 98 · prototype

```
void FExtender::Apply(FName ExtensionHook,EExtensionHook::Position HookPosition,FMenuBarBuilder & MenuBarBuilder) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555992)

Комментарий исходника

```
Applies any menu bar extensions at the specified extension point

@param	ExtensionHook		The point we're apply extensions to right now.  Only extensions that match this point will be applied.
@param	HookPosition		Where in relation to the hook will extensions be applied to
@param	MenuBarBuilder		The menu bar that will be modified with the extensions in-place
```

<a id="sym-1561156"></a>

## FExtender::Apply

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxExtender.h, строка 108 · prototype

```
void FExtender::Apply(FName ExtensionHook,EExtensionHook::Position HookPosition,FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555993)

Комментарий исходника

```
Applies any extensions at the specified extension point

@param	ExtensionHook		The point we're apply extensions to right now.  Only extensions that match this point will be applied.
@param	HookPosition		Where in relation to the hook will extensions be applied to
@param	MenuBuilder			The menu that will be modified with the extensions in-place
```

<a id="sym-1561157"></a>

## FExtender::Apply

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxExtender.h, строка 118 · prototype

```
void FExtender::Apply(FName ExtensionHook,EExtensionHook::Position HookPosition,FToolBarBuilder & ToolBarBuilder) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555994)

Комментарий исходника

```
Applies any extensions at the specified extension point

@param	ExtensionHook		The point we're apply extensions to right now.  Only extensions that match this point will be applied.
@param	HookPosition		Where in relation to the hook will extensions be applied to
@param	ToolBarBuilder		The toolbar that will be modified with the extensions in-place
```

<a id="sym-1561158"></a>

## FExtender::Combine

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxExtender.h, строка 127 · prototype

```
TSharedRef<FExtender> FExtender::Combine(const TArray<TSharedPtr<FExtender>> & Extenders)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555995)

Комментарий исходника

```
Consolidates an array of FExtenders into a single FExtender

@param Extenders The array of FExtenders to consolidate
@return A new FExtender pointer that has all of the extensions of the input
```

<a id="sym-1561159"></a>

## FExtender::NumExtensions

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBoxExtender.h, строка 130 · function

```
int32 FExtender::NumExtensions() const
```

Возвращает результат Extensions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает Extensions.Num()
```

<a id="sym-1561160"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FNewMenuDelegate,class FMenuBuilder &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FNewMenuDelegate,class FMenuBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1561161"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 22 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FGetDecoratedButtonDelegate,TSharedRef<SWidget>)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGetDecoratedButtonDelegate,TSharedRef<SWidget>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1561162"></a>

## FButtonArgs::FButtonArgs

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 44 · function

```
FButtonArgs::FButtonArgs()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1561163"></a>

## FToolBarButtonBlock::FToolBarButtonBlock

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 58 · prototype

```
FToolBarButtonBlock::FToolBarButtonBlock(FButtonArgs ButtonArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556297)

<a id="sym-1561164"></a>

## FToolBarButtonBlock::FToolBarButtonBlock

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 70 · prototype

```
FToolBarButtonBlock::FToolBarButtonBlock(const TSharedPtr<const FUICommandInfo> InCommand,TSharedPtr<const FUICommandList> InCommandList,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIconOverride=TAttribute<FSlateIcon> (),TAttribute<FText> InToolbarLabelOverride=TAttribute<FText> ())
```

[Разбор связанной реализации](symbols-1557.md#sym-1556298)

Комментарий исходника

```
Constructor

@param	InCommand				The command associated with this tool bar button
@param	InCommandList			The list of commands that are mapped to delegates so that we know what to execute for this button
@param	InLabelOverride			Optional label override.  If omitted, then the action's label will be used instead.
@param	InToolTipOverride		Optional tool tip override.	 If omitted, then the action's label will be used instead.
@param	InIconOverride			Optional icon to use for the tool bar image.  If omitted, then the action's icon will be used instead.
@param	InToolbarLabelOverride	Optional label to use when the block appears in a toolbar. If omitted, then the label override or command name will be used instead.
```

<a id="sym-1561165"></a>

## FToolBarButtonBlock::FToolBarButtonBlock

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 92 · prototype

```
FToolBarButtonBlock::FToolBarButtonBlock(const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const TAttribute<FSlateIcon> & InIcon,const FUIAction & InUIAction,const EUserInterfaceActionType InUserInterfaceActionType,TAttribute<FText> InToolbarLabelOverride=TAttribute<FText> ())
```

[Разбор связанной реализации](symbols-1557.md#sym-1556299)

Комментарий исходника

```
Constructor

@param	InLabel						The label to display in the menu
@param	InToolTip					The tool tip to display when the menu entry is hovered over
@param	InIcon						The icon to display to the left of the label
@param	InUIAction					UI action to take when this menu item is clicked as well as to determine if
the menu entry can be executed or appears "checked"
@param	InUserInterfaceActionType	Type of interface action
@param	InToolbarLabelOverride	Optional label to use when the block appears in a toolbar. If omitted, then the
label override or command name will be used instead.
```

<a id="sym-1561166"></a>

## FToolBarButtonBlock::SetLabelVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 101 · function

```
void FToolBarButtonBlock::SetLabelVisibility(EVisibility InLabelVisibility)
```

Выполняет присваивание LabelVisibility из InLabelVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в LabelVisibility значение InLabelVisibility
```

<a id="sym-1561167"></a>

## FToolBarButtonBlock::SetIsFocusable

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 103 · function

```
void FToolBarButtonBlock::SetIsFocusable(bool bInIsFocusable)
```

Выполняет присваивание bIsFocusable из bInIsFocusable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в bIsFocusable значение bInIsFocusable
```

<a id="sym-1561168"></a>

## FToolBarButtonBlock::SetForceSmallIcons

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 106 · function

```
void FToolBarButtonBlock::SetForceSmallIcons(const bool InForceSmallIcons)
```

Выполняет присваивание bForceSmallIcons из InForceSmallIcons. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в bForceSmallIcons значение InForceSmallIcons
```

<a id="sym-1561169"></a>

## FToolBarButtonBlock::SetBorderBrushName

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 109 · function

```
void FToolBarButtonBlock::SetBorderBrushName(const FName InBorderBrushName)
```

Выполняет присваивание BorderBrushName из InBorderBrushName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в BorderBrushName значение InBorderBrushName
```

<a id="sym-1561170"></a>

## FToolBarButtonBlock::CreateMenuEntry

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 112 · prototype

```
void FToolBarButtonBlock::CreateMenuEntry(class FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556304)

Комментарий исходника

```
FMultiBlock interface
```

<a id="sym-1561171"></a>

## FToolBarButtonBlock::HasIcon

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 113 · prototype

```
bool FToolBarButtonBlock::HasIcon() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556305)

<a id="sym-1561172"></a>

## FToolBarButtonBlock::SetCustomMenuDelegate

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 116 · prototype

```
void FToolBarButtonBlock::SetCustomMenuDelegate(const FNewMenuDelegate & InOnFillMenuDelegate)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556300)

Комментарий исходника

```
Set optional delegate to customize when a menu appears instead of the widget, such as in toolbars
```

<a id="sym-1561173"></a>

## FToolBarButtonBlock::SetCustomWidget

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 118 · prototype

```
void FToolBarButtonBlock::SetCustomWidget(const TSharedPtr<SWidget> & InCustomWidget)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556301)

<a id="sym-1561174"></a>

## FToolBarButtonBlock::SetOnGetMenuContent

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 120 · prototype

```
void FToolBarButtonBlock::SetOnGetMenuContent(const FOnGetContent & OnGetMenuContent)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556302)

<a id="sym-1561175"></a>

## FToolBarButtonBlock::SetGetDecoratedButtonDelegate

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 127 · prototype

```
void FToolBarButtonBlock::SetGetDecoratedButtonDelegate(const FGetDecoratedButtonDelegate & InGetDecoratedButtonDelegate)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556303)

Комментарий исходника

```
Delegate that takes the default toolbar button created by this as a parameter, adds any decorator needed and returns the new widget

@param InGetDecoratedButtonDelegate the delegate that handles decorating the button
```

<a id="sym-1561176"></a>

## FToolBarButtonBlock::GetIsFocusable

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 131 · prototype

```
bool FToolBarButtonBlock::GetIsFocusable() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556312)

<a id="sym-1561177"></a>

## FToolBarButtonBlock::ConstructWidget

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 136 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FToolBarButtonBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556306)

Комментарий исходника

```
FMultiBlock private interface
```

<a id="sym-1561178"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 186 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 186–186

```
186 Возвращает true
```

<a id="sym-1561179"></a>

## SToolBarButtonBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 198 · function

```
SToolBarButtonBlock::SLATE_BEGIN_ARGS(SToolBarButtonBlock)
```

AST · строки 198–202

```
199 Инициализирует — : _IsFocusable(false) , _ForceSmallIcons(false) , _TutorialHighlightName(NAME_None)
202 Пустое тело функции.
```

<a id="sym-1561180"></a>

## SToolBarButtonBlock::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 204 · prototype

```
SToolBarButtonBlock::SLATE_ARGUMENT(TOptional<EVisibility>,LabelVisibility)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1561181"></a>

## SToolBarButtonBlock::Construct

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 222 · prototype

```
void SToolBarButtonBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556307)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1561182"></a>

## SToolBarButtonBlock::OnClicked

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 229 · prototype

```
FReply SToolBarButtonBlock::OnClicked()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556313)

Комментарий исходника

```
Called by Slate when this tool bar button's button is clicked
```

<a id="sym-1561183"></a>

## SToolBarButtonBlock::OnCheckStateChanged

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 234 · prototype

```
void SToolBarButtonBlock::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556314)

Комментарий исходника

```
Called by Slate when this tool bar check box button is toggled
```

<a id="sym-1561184"></a>

## SToolBarButtonBlock::GetCheckState

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 241 · prototype

```
ECheckBoxState SToolBarButtonBlock::GetCheckState() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556315)

Комментарий исходника

```
Called by slate to determine if this button should appear checked

@return ECheckBoxState::Checked if it should be checked, ECheckBoxState::Unchecked if not.
```

<a id="sym-1561185"></a>

## SToolBarButtonBlock::IsEnabled

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 248 · prototype

```
bool SToolBarButtonBlock::IsEnabled() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556316)

Комментарий исходника

```
Called by Slate to determine if this button is enabled

@return True if the menu entry is enabled, false otherwise
```

<a id="sym-1561186"></a>

## SToolBarButtonBlock::GetBlockVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 255 · prototype

```
EVisibility SToolBarButtonBlock::GetBlockVisibility() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556317)

Комментарий исходника

```
Called by Slate to determine if this button is visible

@return EVisibility::Visible or EVisibility::Collapsed, depending on if the button should be displayed
```

<a id="sym-1561187"></a>

## SToolBarButtonBlock::GetIconVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 259 · prototype

```
EVisibility SToolBarButtonBlock::GetIconVisibility(bool bIsASmallIcon) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556318)

Комментарий исходника

```
Called by Slate to determine whether icons/labels are visible
```

<a id="sym-1561188"></a>

## SToolBarButtonBlock::GetIconBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 262 · prototype

```
const FSlateBrush * SToolBarButtonBlock::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556319)

Комментарий исходника

```
Gets the icon brush for the toolbar block widget
```

<a id="sym-1561189"></a>

## SToolBarButtonBlock::GetOverlayIconBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 264 · prototype

```
const FSlateBrush * SToolBarButtonBlock::GetOverlayIconBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556320)

<a id="sym-1561190"></a>

## SToolBarButtonBlock::GetNormalIconBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 267 · prototype

```
const FSlateBrush * SToolBarButtonBlock::GetNormalIconBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556321)

Комментарий исходника

```
Gets the icon brush for the toolbar block widget
```

<a id="sym-1561191"></a>

## SToolBarButtonBlock::GetSmallIconBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 268 · prototype

```
const FSlateBrush * SToolBarButtonBlock::GetSmallIconBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556322)

<a id="sym-1561192"></a>

## SToolBarButtonBlock::GetIconForegroundColor

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 270 · prototype

```
FSlateColor SToolBarButtonBlock::GetIconForegroundColor() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556323)

<a id="sym-1561193"></a>

## SToolBarButtonBlock::GetOptionsBlockLeftBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 273 · prototype

```
const FSlateBrush * SToolBarButtonBlock::GetOptionsBlockLeftBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556324)

Комментарий исходника

```
Gets the brush for the left side options block (the side with the clickable toolbar button
```

<a id="sym-1561194"></a>

## SToolBarButtonBlock::GetOptionsBlockRightBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 276 · prototype

```
const FSlateBrush * SToolBarButtonBlock::GetOptionsBlockRightBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556325)

Комментарий исходника

```
Gets the brush for the right side options block (the side with the options dropdown
```

<a id="sym-1561195"></a>

## SToolBarButtonBlock::GetOptionsSeparatorVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarButtonBlock.h, строка 278 · prototype

```
EVisibility SToolBarButtonBlock::GetOptionsSeparatorVisibility() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556326)

<a id="sym-1561196"></a>

## FToolBarComboButtonBlock::FToolBarComboButtonBlock

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 39 · prototype

```
FToolBarComboButtonBlock::FToolBarComboButtonBlock(const FUIAction & InAction,const FOnGetContent & InMenuContentGenerator,const TAttribute<FText> & InLabel=TAttribute<FText> (),const TAttribute<FText> & InToolTip=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIcon=TAttribute<FSlateIcon> (),bool bInSimpleComboBox=false,TAttribute<FText> InToolbarLabelOverride=TAttribute<FText> (),TAttribute<EMenuPlacement> InPlacementOverride=MenuPlacement_ComboBox,const EUserInterfaceActionType InUserInterfaceActionType=EUserInterfaceActionType::Button)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556327)

Комментарий исходника

```
Constructor

@param	InAction					UI action that sets the enabled state for this combo button
@param	InMenuContentGenerator		Delegate that generates a widget for this combo button's menu content.
									Called when the menu is summoned.
@param	InLabel						Optional label for this combo button.
@param	InToolTip					Tool tip string (required!)
@param	InIcon						Optional icon to use for the tool bar image
@param	bInSimpleComboBox			If true, the icon and label won't be displayed
@param	InToolbarLabelOverride		Optional label to use when the block appears in a toolbar. If omitted, then the
									label override or command name will be used instead.
@param	InPlacementOverride			Optional override placement to customize menu placement once opened via e.g. a toolbar menu button.
@param	InUserInterfaceActionType	Optional type of user interface action to use. If a command is bound, the user interface action type associated with the command will be used instead.
```

<a id="sym-1561197"></a>

## FToolBarComboButtonBlock::CreateMenuEntry

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 52 · prototype

```
void FToolBarComboButtonBlock::CreateMenuEntry(class FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556328)

Комментарий исходника

```
FMultiBlock interface
```

<a id="sym-1561198"></a>

## FToolBarComboButtonBlock::HasIcon

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 53 · prototype

```
bool FToolBarComboButtonBlock::HasIcon() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556329)

<a id="sym-1561199"></a>

## FToolBarComboButtonBlock::SetLabelVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 60 · function

```
void FToolBarComboButtonBlock::SetLabelVisibility(EVisibility InLabelVisibility)
```

Выполняет присваивание LabelVisibility из InLabelVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в LabelVisibility значение InLabelVisibility
```

<a id="sym-1561200"></a>

## FToolBarComboButtonBlock::SetForceSmallIcons

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 63 · function

```
void FToolBarComboButtonBlock::SetForceSmallIcons(const bool InForceSmallIcons)
```

Выполняет присваивание bForceSmallIcons из InForceSmallIcons. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в bForceSmallIcons значение InForceSmallIcons
```

<a id="sym-1561201"></a>

## FToolBarComboButtonBlock::IsSimpleComboBox

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 65 · function

```
bool FToolBarComboButtonBlock::IsSimpleComboBox() const
```

AST · строки 65–65

```
65 Возвращает bSimpleComboBox
```

<a id="sym-1561202"></a>

## FToolBarComboButtonBlock::SetCustomWidget

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 67 · function

```
void FToolBarComboButtonBlock::SetCustomWidget(const TSharedPtr<SWidget> & InCustomWidget)
```

Выполняет присваивание CustomWidget из InCustomWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в CustomWidget значение InCustomWidget
```

<a id="sym-1561203"></a>

## FToolBarComboButtonBlock::ConstructWidget

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 76 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FToolBarComboButtonBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556330)

Комментарий исходника

```
Allocates a widget for this type of MultiBlock.  Override this in derived classes.

@return  MultiBlock widget object
```

<a id="sym-1561204"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 124 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-1561205"></a>

## SToolBarComboButtonBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 136 · function

```
SToolBarComboButtonBlock::SLATE_BEGIN_ARGS(SToolBarComboButtonBlock)
```

AST · строки 136–138

```
137 Инициализирует — : _ForceSmallIcons( false )
138 Пустое тело функции.
```

<a id="sym-1561206"></a>

## SToolBarComboButtonBlock::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 141 · prototype

```
SToolBarComboButtonBlock::SLATE_ARGUMENT(TOptional<EVisibility>,LabelVisibility)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Controls the visibility of the blocks label
```

<a id="sym-1561207"></a>

## SToolBarComboButtonBlock::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 147 · prototype

```
SToolBarComboButtonBlock::SLATE_ARGUMENT(bool,ForceSmallIcons)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Whether this toolbar should always use small icons, regardless of the current settings
```

<a id="sym-1561208"></a>

## SToolBarComboButtonBlock::Construct

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 163 · prototype

```
void SToolBarComboButtonBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556331)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1561209"></a>

## SToolBarComboButtonBlock::OnGetMenuContent

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 172 · prototype

```
TSharedRef<SWidget> SToolBarComboButtonBlock::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556335)

Комментарий исходника

```
Called by Slate when content for this button's menu needs to be generated

@return	The widget to use for the menu content
```

<a id="sym-1561210"></a>

## SToolBarComboButtonBlock::OnClicked

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 177 · prototype

```
FReply SToolBarComboButtonBlock::OnClicked()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556336)

Комментарий исходника

```
Called by Slate when this tool bar button's button is clicked
```

<a id="sym-1561211"></a>

## SToolBarComboButtonBlock::OnCheckStateChanged

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 182 · prototype

```
void SToolBarComboButtonBlock::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556337)

Комментарий исходника

```
Called by Slate when this tool bar check box button is toggled
```

<a id="sym-1561212"></a>

## SToolBarComboButtonBlock::GetCheckState

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 189 · prototype

```
ECheckBoxState SToolBarComboButtonBlock::GetCheckState() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556339)

Комментарий исходника

```
Called by slate to determine if this button should appear checked

@return ECheckBoxState::Checked if it should be checked, ECheckBoxState::Unchecked if not.
```

<a id="sym-1561213"></a>

## SToolBarComboButtonBlock::IsEnabled

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 196 · prototype

```
bool SToolBarComboButtonBlock::IsEnabled() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556340)

Комментарий исходника

```
Called by Slate to determine if this button is enabled

@return True if the menu entry is enabled, false otherwise
```

<a id="sym-1561214"></a>

## SToolBarComboButtonBlock::HasAction

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 199 · prototype

```
bool SToolBarComboButtonBlock::HasAction() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556341)

Комментарий исходника

```
True if we have an action bound
```

<a id="sym-1561215"></a>

## SToolBarComboButtonBlock::HasCheckedState

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 202 · prototype

```
bool SToolBarComboButtonBlock::HasCheckedState() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556342)

Комментарий исходника

```
True if we have IsChecked bound
```

<a id="sym-1561216"></a>

## SToolBarComboButtonBlock::GetCheckBoxStyle

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 207 · prototype

```
const FCheckBoxStyle * SToolBarComboButtonBlock::GetCheckBoxStyle(const ISlateStyle * StyleSet,const FName & StyleName,bool bIsSplitButton) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556338)

Комментарий исходника

```
@return Gets the effective checkbox style for this widget.
```

<a id="sym-1561217"></a>

## SToolBarComboButtonBlock::GetVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 214 · prototype

```
EVisibility SToolBarComboButtonBlock::GetVisibility() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556343)

Комментарий исходника

```
Called by Slate to determine if this button is visible

@return EVisibility::Visible or EVisibility::Collapsed, depending on if the button should be displayed
```

<a id="sym-1561218"></a>

## SToolBarComboButtonBlock::HasDynamicIcon

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 217 · prototype

```
bool SToolBarComboButtonBlock::HasDynamicIcon() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556344)

Комментарий исходника

```
@return True if this toolbar button is using a dynamically set icon
```

<a id="sym-1561219"></a>

## SToolBarComboButtonBlock::GetIconBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 220 · prototype

```
const FSlateBrush * SToolBarComboButtonBlock::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556345)

Комментарий исходника

```
Gets the icon brush for the toolbar block widget
```

<a id="sym-1561220"></a>

## SToolBarComboButtonBlock::GetNormalIconBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 223 · prototype

```
const FSlateBrush * SToolBarComboButtonBlock::GetNormalIconBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556346)

Комментарий исходника

```
@return The icon for the toolbar button; may be dynamic, so check HasDynamicIcon
```

<a id="sym-1561221"></a>

## SToolBarComboButtonBlock::GetSmallIconBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 226 · prototype

```
const FSlateBrush * SToolBarComboButtonBlock::GetSmallIconBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556347)

Комментарий исходника

```
@return The small icon for the toolbar button; may be dynamic, so check HasDynamicIcon
```

<a id="sym-1561222"></a>

## SToolBarComboButtonBlock::GetIconVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 229 · prototype

```
EVisibility SToolBarComboButtonBlock::GetIconVisibility(bool bIsASmallIcon) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556348)

Комментарий исходника

```
Called by Slate to determine whether icons/labels are visible
```

<a id="sym-1561223"></a>

## SToolBarComboButtonBlock::GetIconForegroundColor

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 231 · prototype

```
FSlateColor SToolBarComboButtonBlock::GetIconForegroundColor() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556349)

<a id="sym-1561224"></a>

## SToolBarComboButtonBlock::GetOverlayIconBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 233 · prototype

```
const FSlateBrush * SToolBarComboButtonBlock::GetOverlayIconBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556350)

<a id="sym-1561225"></a>

## SToolBarComboButtonBlock::OnGetForegroundColor

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 235 · prototype

```
FSlateColor SToolBarComboButtonBlock::OnGetForegroundColor() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556351)

<a id="sym-1561226"></a>

## SToolBarComboButtonBlock::GetBorderImage

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarComboButtonBlock.h, строка 237 · prototype

```
const FSlateBrush * SToolBarComboButtonBlock::GetBorderImage() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556352)

<a id="sym-1561227"></a>

## FToolBarStackButtonBlock::FToolBarStackButtonBlock

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 34 · prototype

```
FToolBarStackButtonBlock::FToolBarStackButtonBlock(const TSharedRef<const FUICommandInfo> InCommand,TSharedPtr<const FUICommandList> InCommandList,bool bInSimpleStackBox=false)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556378)

Комментарий исходника

```
Constructor

@param	InCommand			The command associated with this tool bar button
@param	InCommandList		The list of commands that are mapped to delegates so that we know what to execute for this button
@param	bInSimpleStackBox	If true, the icon and label won't be displayed
```

<a id="sym-1561228"></a>

## FToolBarStackButtonBlock::CreateMenuEntry

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 37 · prototype

```
void FToolBarStackButtonBlock::CreateMenuEntry(class FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556379)

Комментарий исходника

```
FMultiBlock interface
```

<a id="sym-1561229"></a>

## FToolBarStackButtonBlock::SetLabelVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 44 · function

```
void FToolBarStackButtonBlock::SetLabelVisibility(EVisibility InLabelVisibility)
```

Выполняет присваивание LabelVisibility из InLabelVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в LabelVisibility значение InLabelVisibility
```

<a id="sym-1561230"></a>

## FToolBarStackButtonBlock::SetForceSmallIcons

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 47 · function

```
void FToolBarStackButtonBlock::SetForceSmallIcons(const bool InForceSmallIcons)
```

Выполняет присваивание bForceSmallIcons из InForceSmallIcons. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в bForceSmallIcons значение InForceSmallIcons
```

<a id="sym-1561231"></a>

## FToolBarStackButtonBlock::ConstructWidget

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 55 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FToolBarStackButtonBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556380)

Комментарий исходника

```
Allocates a widget for this type of MultiBlock.  Override this in derived classes.

@return  MultiBlock widget object
```

<a id="sym-1561232"></a>

## FToolBarStackButtonBlock::GetStackIdentifier

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 58 · prototype

```
const TSharedPtr<FUIIdentifierContext> FToolBarStackButtonBlock::GetStackIdentifier() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556381)

Комментарий исходника

```
Provides dynamic, icons, labels, & descriptions for this stack, caches on get
```

<a id="sym-1561233"></a>

## FToolBarStackButtonBlock::GetStackContent

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 61 · prototype

```
const TSharedPtr<FUIContentContext> FToolBarStackButtonBlock::GetStackContent() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556382)

Комментарий исходника

```
Provides context menu content stack, caches on get
```

<a id="sym-1561234"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 92 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–92

```
92 Возвращает true
```

<a id="sym-1561235"></a>

## SToolBarStackButtonBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 104 · function

```
SToolBarStackButtonBlock::SLATE_BEGIN_ARGS(SToolBarStackButtonBlock)
```

AST · строки 104–106

```
105 Инициализирует — : _ForceSmallIcons( false )
106 Пустое тело функции.
```

<a id="sym-1561236"></a>

## SToolBarStackButtonBlock::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 109 · prototype

```
SToolBarStackButtonBlock::SLATE_ARGUMENT(TOptional<EVisibility>,LabelVisibility)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Controls the visibility of the blocks label
```

<a id="sym-1561237"></a>

## SToolBarStackButtonBlock::Construct

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 128 · prototype

```
void SToolBarStackButtonBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556383)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1561238"></a>

## SToolBarStackButtonBlock::OnCheckStateChanged

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 135 · prototype

```
void SToolBarStackButtonBlock::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556385)

Комментарий исходника

```
Called by Slate when this tool bar check box button is toggled
```

<a id="sym-1561239"></a>

## SToolBarStackButtonBlock::GetCheckState

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 142 · prototype

```
ECheckBoxState SToolBarStackButtonBlock::GetCheckState() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556386)

Комментарий исходника

```
Called by slate to determine if this button should appear checked

@return ECheckBoxState::Checked if it should be checked, ECheckBoxState::Unchecked if not.
```

<a id="sym-1561240"></a>

## SToolBarStackButtonBlock::OnGetMenuContent

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 149 · prototype

```
TSharedRef<SWidget> SToolBarStackButtonBlock::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556387)

Комментарий исходника

```
Called by Slate when content for this button's menu needs to be generated

@return	The widget to use for the menu content
```

<a id="sym-1561241"></a>

## SToolBarStackButtonBlock::IsEnabled

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 156 · prototype

```
bool SToolBarStackButtonBlock::IsEnabled() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556388)

Комментарий исходника

```
Called by Slate to determine if this button is enabled

@return True if the menu entry is enabled, false otherwise
```

<a id="sym-1561242"></a>

## SToolBarStackButtonBlock::GetVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 163 · prototype

```
EVisibility SToolBarStackButtonBlock::GetVisibility() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556389)

Комментарий исходника

```
Called by Slate to determine if this button is visible

@return EVisibility::Visible or EVisibility::Collapsed, depending on if the button should be displayed
```

<a id="sym-1561243"></a>

## SToolBarStackButtonBlock::GetIconBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 167 · prototype

```
const FSlateBrush * SToolBarStackButtonBlock::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556390)

Комментарий исходника

```
Gets the icon brush for the toolbar block widget
```

<a id="sym-1561244"></a>

## SToolBarStackButtonBlock::GetLabel

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 170 · prototype

```
FText SToolBarStackButtonBlock::GetLabel() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556391)

Комментарий исходника

```
Gets the label for the toolbar block widget
```

<a id="sym-1561245"></a>

## SToolBarStackButtonBlock::GetDescription

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 173 · prototype

```
FText SToolBarStackButtonBlock::GetDescription() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556392)

Комментарий исходника

```
Gets the description for the toolbar block widget
```

<a id="sym-1561246"></a>

## SToolBarStackButtonBlock::GetNormalIconBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 176 · prototype

```
const FSlateBrush * SToolBarStackButtonBlock::GetNormalIconBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556393)

Комментарий исходника

```
@return The icon for the toolbar button; may be dynamic, so check HasDynamicIcon
```

<a id="sym-1561247"></a>

## SToolBarStackButtonBlock::GetSmallIconBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 179 · prototype

```
const FSlateBrush * SToolBarStackButtonBlock::GetSmallIconBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556394)

Комментарий исходника

```
@return The small icon for the toolbar button; may be dynamic, so check HasDynamicIcon
```

<a id="sym-1561248"></a>

## SToolBarStackButtonBlock::GetIconVisibility

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 182 · prototype

```
EVisibility SToolBarStackButtonBlock::GetIconVisibility(bool bIsASmallIcon) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556395)

Комментарий исходника

```
Called by Slate to determine whether icons/labels are visible
```

<a id="sym-1561249"></a>

## SToolBarStackButtonBlock::GetIconForegroundColor

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 184 · prototype

```
FSlateColor SToolBarStackButtonBlock::GetIconForegroundColor() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556396)

<a id="sym-1561250"></a>

## SToolBarStackButtonBlock::GetOverlayIconBrush

Source/Runtime/Slate/Public/Framework/MultiBox/SToolBarStackButtonBlock.h, строка 186 · prototype

```
const FSlateBrush * SToolBarStackButtonBlock::GetOverlayIconBrush() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556397)

<a id="sym-1561251"></a>

## FUniformToolbarButtonBlock::FUniformToolbarButtonBlock

Source/Runtime/Slate/Public/Framework/MultiBox/SUniformToolbarButtonBlock.h, строка 22 · prototype

```
FUniformToolbarButtonBlock::FUniformToolbarButtonBlock(FButtonArgs ButtonArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556398)

Комментарий исходника

```
Constructor

@param	ButtonArgs The Parameters object which will provide the data to initialize the button
```

<a id="sym-1561252"></a>

## FUniformToolbarButtonBlock::ConstructWidget

Source/Runtime/Slate/Public/Framework/MultiBox/SUniformToolbarButtonBlock.h, строка 30 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FUniformToolbarButtonBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556399)

Комментарий исходника

```
Allocates a widget for this type of MultiBlock.  Override this in derived classes.

@return  MultiBlock widget object
```

<a id="sym-1561253"></a>

## FCustomizedToolMenuEntry::FCustomizedToolMenuEntry

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 25 · function

```
FCustomizedToolMenuEntry::FCustomizedToolMenuEntry()
```

AST · строки 25–28

```
25 Инициализирует — : Visibility(ECustomizedToolMenuVisibility::None)
27 Пустое тело функции.
```

<a id="sym-1561254"></a>

## FCustomizedToolMenuSection::FCustomizedToolMenuSection

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 39 · function

```
FCustomizedToolMenuSection::FCustomizedToolMenuSection()
```

AST · строки 39–42

```
39 Инициализирует — : Visibility(ECustomizedToolMenuVisibility::None)
41 Пустое тело функции.
```

<a id="sym-1561255"></a>

## FToolMenuProfile::FindEntry

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 80 · prototype

```
FCustomizedToolMenuEntry * FToolMenuProfile::FindEntry(const FName InEntryName)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556445)

<a id="sym-1561256"></a>

## FToolMenuProfile::FindEntry

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 81 · prototype

```
const FCustomizedToolMenuEntry * FToolMenuProfile::FindEntry(const FName InEntryName) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556446)

<a id="sym-1561257"></a>

## FToolMenuProfile::AddEntry

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 82 · prototype

```
FCustomizedToolMenuEntry * FToolMenuProfile::AddEntry(const FName InEntryName)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556447)

<a id="sym-1561258"></a>

## FToolMenuProfile::GetEntryVisiblity

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 83 · prototype

```
ECustomizedToolMenuVisibility FToolMenuProfile::GetEntryVisiblity(const FName InSectionName) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556448)

<a id="sym-1561259"></a>

## FToolMenuProfile::IsEntryHidden

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 84 · prototype

```
bool FToolMenuProfile::IsEntryHidden(const FName InEntryName) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556449)

<a id="sym-1561260"></a>

## FToolMenuProfile::FindSection

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 86 · prototype

```
FCustomizedToolMenuSection * FToolMenuProfile::FindSection(const FName InSectionName)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556450)

<a id="sym-1561261"></a>

## FToolMenuProfile::FindSection

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 87 · prototype

```
const FCustomizedToolMenuSection * FToolMenuProfile::FindSection(const FName InSectionName) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556451)

<a id="sym-1561262"></a>

## FToolMenuProfile::AddSection

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 88 · prototype

```
FCustomizedToolMenuSection * FToolMenuProfile::AddSection(const FName InSectionName)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556452)

<a id="sym-1561263"></a>

## FToolMenuProfile::GetSectionVisiblity

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 89 · prototype

```
ECustomizedToolMenuVisibility FToolMenuProfile::GetSectionVisiblity(const FName InSectionName) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556453)

<a id="sym-1561264"></a>

## FToolMenuProfile::IsSectionHidden

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 90 · prototype

```
bool FToolMenuProfile::IsSectionHidden(const FName InSectionName) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556454)

<a id="sym-1561265"></a>

## FToolMenuProfile::SetSuppressExtenders

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 92 · prototype

```
void FToolMenuProfile::SetSuppressExtenders(const FName InOwnerName,const bool bInSuppress)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556455)

<a id="sym-1561266"></a>

## FToolMenuProfile::IsSuppressExtenders

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 93 · prototype

```
bool FToolMenuProfile::IsSuppressExtenders() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556456)

<a id="sym-1561267"></a>

## FCustomizedToolMenu::GetEntrySectionName

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 106 · prototype

```
FName FCustomizedToolMenu::GetEntrySectionName(const FName InEntryName) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556457)

<a id="sym-1561268"></a>

## FToolMenuProfileHierarchy::GenerateFlattenedMenuProfile

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 120 · prototype

```
FToolMenuProfile FToolMenuProfileHierarchy::GenerateFlattenedMenuProfile() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556458)

<a id="sym-1561269"></a>

## FCustomizedToolMenuHierarchy::GetEntrySectionName

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 131 · prototype

```
FName FCustomizedToolMenuHierarchy::GetEntrySectionName(const FName InEntryName) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556459)

<a id="sym-1561270"></a>

## FCustomizedToolMenuHierarchy::IsEntryHidden

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 132 · prototype

```
bool FCustomizedToolMenuHierarchy::IsEntryHidden(const FName InEntryName) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556460)

<a id="sym-1561271"></a>

## FCustomizedToolMenuHierarchy::IsSectionHidden

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 133 · prototype

```
bool FCustomizedToolMenuHierarchy::IsSectionHidden(const FName InSectionName) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556461)

<a id="sym-1561272"></a>

## FCustomizedToolMenuHierarchy::IsSuppressExtenders

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 134 · prototype

```
bool FCustomizedToolMenuHierarchy::IsSuppressExtenders() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556462)

<a id="sym-1561273"></a>

## FCustomizedToolMenuHierarchy::GenerateFlattened

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 135 · prototype

```
FCustomizedToolMenu FCustomizedToolMenuHierarchy::GenerateFlattened() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556463)

<a id="sym-1561274"></a>

## UToolMenuBase::IsEditing

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 148 · function

```
bool UToolMenuBase::IsEditing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 148–148

```
148 Возвращает false
```

<a id="sym-1561275"></a>

## UToolMenuBase::GetSectionName

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 149 · function

```
FName UToolMenuBase::GetSectionName(const FName InEntryName) const
```

AST · строки 149–149

```
149 Возвращает NAME_None
```

<a id="sym-1561276"></a>

## UToolMenuBase::ContainsSection

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 151 · function

```
bool UToolMenuBase::ContainsSection(const FName InName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–151

```
151 Возвращает false
```

<a id="sym-1561277"></a>

## UToolMenuBase::ContainsEntry

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 152 · function

```
bool UToolMenuBase::ContainsEntry(const FName InName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–152

```
152 Возвращает false
```

<a id="sym-1561278"></a>

## UToolMenuBase::FindMenuCustomization

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 154 · function

```
FCustomizedToolMenu * UToolMenuBase::FindMenuCustomization() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 154–154

```
154 Возвращает nullptr
```

<a id="sym-1561279"></a>

## UToolMenuBase::AddMenuCustomization

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 155 · function

```
FCustomizedToolMenu * UToolMenuBase::AddMenuCustomization() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 155–155

```
155 Возвращает nullptr
```

<a id="sym-1561280"></a>

## UToolMenuBase::GetMenuCustomizationHierarchy

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 156 · function

```
FCustomizedToolMenuHierarchy UToolMenuBase::GetMenuCustomizationHierarchy() const
```

Возвращает результат FCustomizedToolMenuHierarchy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает FCustomizedToolMenuHierarchy()
```

<a id="sym-1561281"></a>

## UToolMenuBase::FindMenuProfile

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 158 · function

```
FToolMenuProfile * UToolMenuBase::FindMenuProfile(const FName & ProfileName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 158–158

```
158 Возвращает nullptr
```

<a id="sym-1561282"></a>

## UToolMenuBase::AddMenuProfile

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 159 · function

```
FToolMenuProfile * UToolMenuBase::AddMenuProfile(const FName & ProfileName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 159–159

```
159 Возвращает nullptr
```

<a id="sym-1561283"></a>

## UToolMenuBase::GetMenuProfileHierarchy

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 160 · function

```
FToolMenuProfileHierarchy UToolMenuBase::GetMenuProfileHierarchy(const FName & ProfileName) const
```

Возвращает результат FToolMenuProfileHierarchy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает FToolMenuProfileHierarchy()
```

<a id="sym-1561284"></a>

## UToolMenuBase::UpdateMenuCustomizationFromMultibox

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 162 · function

```
void UToolMenuBase::UpdateMenuCustomizationFromMultibox(const TSharedRef<const FMultiBox> & InMultiBox)
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1561285"></a>

## UToolMenuBase::OnMenuDestroyed

Source/Runtime/Slate/Public/Framework/MultiBox/ToolMenuBase.h, строка 163 · function

```
void UToolMenuBase::OnMenuDestroyed()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1561286"></a>

## FProgressNotificationHandle::FProgressNotificationHandle

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 26 · function

```
FProgressNotificationHandle::FProgressNotificationHandle()
```

AST · строки 26–28

```
27 Инициализирует — : Id(INDEX_NONE)
28 Пустое тело функции.
```

<a id="sym-1561287"></a>

## FProgressNotificationHandle::Reset

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 30 · function

```
void FProgressNotificationHandle::Reset()
```

Выполняет присваивание Id из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в Id значение INDEX_NONE
```

<a id="sym-1561288"></a>

## FProgressNotificationHandle::IsValid

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 31 · function

```
bool FProgressNotificationHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда INDEX_NONE.

AST · строки 31–31

```
31 Возвращает Id != INDEX_NONE
```

<a id="sym-1561289"></a>

## FProgressNotificationHandle::operator ==

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 33 · function

```
bool FProgressNotificationHandle::operator ==(const FProgressNotificationHandle & OtherHandle) const
```

Результат определяет оператор == для левого операнда Id и правого операнда OtherHandle.Id.

AST · строки 33–36

```
35 Возвращает Id == OtherHandle.Id
```

<a id="sym-1561290"></a>

## FProgressNotificationHandle::FProgressNotificationHandle

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 38 · function

```
FProgressNotificationHandle::FProgressNotificationHandle(int32 InId)
```

AST · строки 38–40

```
39 Инициализирует — : Id(InId)
40 Пустое тело функции.
```

<a id="sym-1561291"></a>

## IProgressNotificationHandler::~IProgressNotificationHandler

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 49 · prototype

```
IProgressNotificationHandler::~IProgressNotificationHandler()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561292"></a>

## IProgressNotificationHandler::StartProgressNotification

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 57 · prototype

```
void IProgressNotificationHandler::StartProgressNotification(FProgressNotificationHandle Handle,FText DisplayText,int32 TotalWorkToDo)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561293"></a>

## IProgressNotificationHandler::UpdateProgressNotification

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 66 · prototype

```
void IProgressNotificationHandler::UpdateProgressNotification(FProgressNotificationHandle Handle,int32 TotalWorkDone,int32 UpdatedTotalWorkToDo,FText UpdatedDisplayText)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561294"></a>

## IProgressNotificationHandler::CancelProgressNotification

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 71 · prototype

```
void IProgressNotificationHandler::CancelProgressNotification(FProgressNotificationHandle Handle)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561295"></a>

## FSlateNotificationManager::Get

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 84 · prototype

```
FSlateNotificationManager & FSlateNotificationManager::Get()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556468)

Комментарий исходника

```
Gets the instance of this manager
```

<a id="sym-1561296"></a>

## FSlateNotificationManager::Tick

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 87 · prototype

```
void FSlateNotificationManager::Tick()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556480)

Комментарий исходника

```
Update the manager
```

<a id="sym-1561297"></a>

## FSlateNotificationManager::SetRootWindow

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 90 · prototype

```
void FSlateNotificationManager::SetRootWindow(const TSharedRef<SWindow> InRootWindow)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556471)

Комментарий исходника

```
Provide a window under which all notifications should nest.
```

<a id="sym-1561298"></a>

## FSlateNotificationManager::AddNotification

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 96 · prototype

```
TSharedPtr<SNotificationItem> FSlateNotificationManager::AddNotification(const FNotificationInfo & Info)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556473)

Комментарий исходника

```
Adds a floating notification
@param Info 		Contains various settings used to initialize the notification
```

<a id="sym-1561299"></a>

## FSlateNotificationManager::QueueNotification

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 102 · prototype

```
void FSlateNotificationManager::QueueNotification(FNotificationInfo * Info)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556474)

Комментарий исходника

```
Thread safe method of queuing a notification for presentation on the next tick
@param Info 		Pointer to heap allocated notification info. Released by FSlateNotificationManager once the notification is displayed;
```

<a id="sym-1561300"></a>

## FSlateNotificationManager::StartProgressNotification

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 112 · prototype

```
FProgressNotificationHandle FSlateNotificationManager::StartProgressNotification(FText DisplayText,int32 TotalWorkToDo)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556475)

Комментарий исходника

```
Begin a progress notification. These notifications should be used for background work not blocking work. Use SlowTask for blocking work
@param DisplayText		Display text used to describe the type of work to the user
@param TotalWorkToDo		Arbitrary number of work units to perform. If more than one progress notification is active this work is summed with any other active notifications. 
			This value usually represents the number of steps to be completed

@return NotificationHandle	A handle that can be used to update the progress or cancel the notification
```

<a id="sym-1561301"></a>

## FSlateNotificationManager::UpdateProgressNotification

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 122 · prototype

```
void FSlateNotificationManager::UpdateProgressNotification(FProgressNotificationHandle InHandle,int32 TotalWorkDone,int32 UpdatedTotalWorkToDo=0,FText UpdatedDisplayText=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-1557.md#sym-1556476)

Комментарий исходника

```
Updates a progress notification. 
@param InHandle		Handle to the notification that was previously created with StartProgressNotification
@param TotalWorkDone		The total number of work uits done for the notification. This is NOT an incremental value. 
@param UpdatedTotalWorkToDo	(Optional) If the total work to do changes you can update the value here. Note that if the total work left increases but the total work done does not, the progress bar may go backwards
@param UpdatedDisplayText	(Optional) Updated display text of the notification
@return NotificationHandle	A handle that can be used to update the progress or cancel the notification
```

<a id="sym-1561302"></a>

## FSlateNotificationManager::CancelProgressNotification

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 127 · prototype

```
void FSlateNotificationManager::CancelProgressNotification(FProgressNotificationHandle InHandle)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556477)

Комментарий исходника

```
Cancels an active notification
```

<a id="sym-1561303"></a>

## FSlateNotificationManager::SetProgressNotificationHandler

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 133 · prototype

```
void FSlateNotificationManager::SetProgressNotificationHandler(IProgressNotificationHandler * NewHandler)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556478)

Комментарий исходника

```
Sets the progress notification handler for the current application. Only one handler is used at a time. 
This handler is not managed in any way. If your handler is being destroyed call SetProgressNotificationHandler(nullptr)
```

<a id="sym-1561304"></a>

## FSlateNotificationManager::ForceNotificationsInFront

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 141 · prototype

```
void FSlateNotificationManager::ForceNotificationsInFront(const TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556481)

Комментарий исходника

```
Called back from the SlateApplication when a window is activated/resized
We need to keep notifications topmost in the z-order so we manage it here directly
as there isn't a cross-platform OS-level way of making a 'topmost child'.
@param ActivateEvent 	Information about the activation event
```

<a id="sym-1561305"></a>

## FSlateNotificationManager::GetWindows

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 147 · prototype

```
void FSlateNotificationManager::GetWindows(TArray<TSharedRef<SWindow>> & OutWindows) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556479)

Комментарий исходника

```
Gets all the windows that represent notifications
@returns an array of windows that contain notifications.
```

<a id="sym-1561306"></a>

## FSlateNotificationManager::SetAllowNotifications

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 155 · function

```
void FSlateNotificationManager::SetAllowNotifications(const bool bShouldAllow)
```

Выполняет присваивание this->bAllowNotifications из bShouldAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в this->bAllowNotifications значение bShouldAllow
```

<a id="sym-1561307"></a>

## FSlateNotificationManager::AreNotificationsAllowed

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 165 · function

```
bool FSlateNotificationManager::AreNotificationsAllowed() const
```

AST · строки 165–168

```
167 Возвращает this->bAllowNotifications
```

<a id="sym-1561308"></a>

## FSlateNotificationManager::RegisterStagedNotification

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 173 · prototype

```
void FSlateNotificationManager::RegisterStagedNotification(TSharedPtr<IAsyncTaskNotificationImpl> InNotification)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556482)

Комментарий исходника

```
Register a Staged Async Notification, allowing the NotificationManager to keep a reference to it
```

<a id="sym-1561309"></a>

## FSlateNotificationManager::UnregisterStagedNotification

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 178 · prototype

```
void FSlateNotificationManager::UnregisterStagedNotification(TSharedPtr<IAsyncTaskNotificationImpl> InNotification)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556483)

Комментарий исходника

```
Unregister a previously added Staged Notification
```

<a id="sym-1561310"></a>

## FSlateNotificationManager::FSlateNotificationManager

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 182 · prototype

```
FSlateNotificationManager::FSlateNotificationManager()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556469)

Комментарий исходника

```
Protect constructor as this is a singleton
```

<a id="sym-1561311"></a>

## FSlateNotificationManager::CreateStackForArea

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 185 · prototype

```
TSharedRef<SNotificationList> FSlateNotificationManager::CreateStackForArea(const FSlateRect & InRectangle,TSharedPtr<SWindow> Window)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556472)

Комментарий исходника

```
Create a notification list for the specified screen rectangle
```

<a id="sym-1561312"></a>

## FSlateNotificationManager::ShutdownOnPreExit

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 188 · prototype

```
void FSlateNotificationManager::ShutdownOnPreExit()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556470)

Комментарий исходника

```
FCoreDelegates::OnPreExit shutdown callback
```

<a id="sym-1561313"></a>

## FSlateNotificationManager::FRegionalNotificationList::FRegionalNotificationList

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 196 · prototype

```
FSlateNotificationManager::FRegionalNotificationList::FRegionalNotificationList(const FSlateRect & InRectangle)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556465)

Комментарий исходника

```
Constructor
```

<a id="sym-1561314"></a>

## FSlateNotificationManager::FRegionalNotificationList::Arrange

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 199 · prototype

```
void FSlateNotificationManager::FRegionalNotificationList::Arrange()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556467)

Комментарий исходника

```
Arranges the notifications in a stack
```

<a id="sym-1561315"></a>

## FSlateNotificationManager::FRegionalNotificationList::RemoveDeadNotifications

Source/Runtime/Slate/Public/Framework/Notifications/NotificationManager.h, строка 202 · prototype

```
void FSlateNotificationManager::FRegionalNotificationList::RemoveDeadNotifications()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556466)

Комментарий исходника

```
Remove any dead notifications
```

<a id="sym-1561316"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 19 · prototype

```
FOnClickedOutside DECLARE_DELEGATE_RetVal(FReply,FOnClicked)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnClicked). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1561317"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 89 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBeginTextEdit,const FText &)
```

Явное объявление · строки 89–89

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBeginTextEdit,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1561318"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 95 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsTypedCharValid,const TCHAR)
```

Явное объявление · строки 95–95

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsTypedCharValid,const TCHAR). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1561319"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 104 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnTextCommitted,const FText &,ETextCommit::Type)
```

Явное объявление · строки 104–104

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTextCommitted,const FText &,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1561320"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 107 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFloatValueChanged,float)
```

Явное объявление · строки 107–107

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFloatValueChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1561321"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 110 · prototype

```
DECLARE_DELEGATE_OneParam(FOnInt32ValueChanged,int32)
```

Явное объявление · строки 110–110

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInt32ValueChanged,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1561322"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 113 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBooleanValueChanged,bool)
```

Явное объявление · строки 113–113

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBooleanValueChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1561323"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 116 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnFloatValueCommitted,float,ETextCommit::Type)
```

Явное объявление · строки 116–116

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFloatValueCommitted,float,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1561324"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 119 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnInt32ValueCommitted,int32,ETextCommit::Type)
```

Явное объявление · строки 119–119

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInt32ValueCommitted,int32,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1561325"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 122 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLinearColorValueChanged,FLinearColor)
```

Явное объявление · строки 122–122

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLinearColorValueChanged,FLinearColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1561326"></a>

## DECLARE_DELEGATE

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 131 · prototype

```
DECLARE_DELEGATE(FOnTouchStart)
```

Явное объявление · строки 131–131

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTouchStart). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1561327"></a>

## DECLARE_DELEGATE

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 134 · prototype

```
DECLARE_DELEGATE(FOnTouchMove)
```

Явное объявление · строки 134–134

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTouchMove). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1561328"></a>

## DECLARE_DELEGATE

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 137 · prototype

```
DECLARE_DELEGATE(FOnTouchEnd)
```

Явное объявление · строки 137–137

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTouchEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1561329"></a>

## DECLARE_DELEGATE

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 139 · prototype

```
DECLARE_DELEGATE(FOnTableViewBadState)
```

Явное объявление · строки 139–139

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTableViewBadState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1561330"></a>

## TSlateDelegates::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 148 · prototype

```
TSlateDelegates::DECLARE_DELEGATE_RetVal_OneParam(FString,FOnItemToString_Debug,ArgumentType)
```

Явное объявление · строки 148–148

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FOnItemToString_Debug,ArgumentType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1561331"></a>

## TSlateDelegates::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 157 · prototype

```
TSlateDelegates::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnGenerateWidget,ArgumentType)
```

Явное объявление · строки 157–157

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateWidget,ArgumentType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1561332"></a>

## TSlateDelegates::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 168 · prototype

```
TSlateDelegates::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<class ITableRow>,FOnGenerateRow,ArgumentType,const TSharedRef<class STableViewBase> &)
```

Явное объявление · строки 168–168

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<class ITableRow>,FOnGenerateRow,ArgumentType,const TSharedRef<class STableViewBase> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1561333"></a>

## TSlateDelegates::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 178 · prototype

```
TSlateDelegates::DECLARE_DELEGATE_OneParam(FOnRefreshRow,ArgumentType)
```

Явное объявление · строки 178–178

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRefreshRow,ArgumentType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1561334"></a>

## TSlateDelegates::DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 184 · prototype

```
TSlateDelegates::DECLARE_DELEGATE_TwoParams(FOnItemScrolledIntoView,ArgumentType,const TSharedPtr<ITableRow> &)
```

Явное объявление · строки 184–184

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemScrolledIntoView,ArgumentType,const TSharedPtr<ITableRow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1561335"></a>

## TSlateDelegates::DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 199 · prototype

```
TSlateDelegates::DECLARE_DELEGATE_TwoParams(FOnSetExpansionRecursive,ArgumentType,bool)
```

Явное объявление · строки 199–199

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetExpansionRecursive,ArgumentType,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1561336"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 250 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnKeyEvent,const FKeyEvent &)
```

Явное объявление · строки 250–250

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnKeyEvent,const FKeyEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1561337"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 256 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FAccessAsset,UObject *)
```

Явное объявление · строки 256–256

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAccessAsset,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1561338"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 259 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FAccessDebugObject,UObject *)
```

Явное объявление · строки 259–259

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAccessDebugObject,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1561339"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 262 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnKeyDown,const FGeometry &,const FKeyEvent &)
```

Явное объявление · строки 262–262

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnKeyDown,const FGeometry &,const FKeyEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1561340"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Slate/Public/Framework/SlateDelegates.h, строка 265 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnKeyChar,const FGeometry &,const FCharacterEvent &)
```

Явное объявление · строки 265–265

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnKeyChar,const FGeometry &,const FCharacterEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1561341"></a>

## UButtonWidgetStyle::GetStyle

Source/Runtime/Slate/Public/Framework/Styling/ButtonWidgetStyle.h, строка 24 · function

```
const struct FSlateWidgetStyle * const UButtonWidgetStyle::GetStyle() const
```

AST · строки 24–27

```
26 Возвращает static_cast< const struct FSlateWidgetStyle* >( &ButtonStyle )
```

<a id="sym-1561342"></a>

## UCheckBoxWidgetStyle::GetStyle

Source/Runtime/Slate/Public/Framework/Styling/CheckBoxWidgetStyle.h, строка 23 · function

```
const struct FSlateWidgetStyle * const UCheckBoxWidgetStyle::GetStyle() const
```

AST · строки 23–26

```
25 Возвращает static_cast< const struct FSlateWidgetStyle* >( &CheckBoxStyle )
```

<a id="sym-1561343"></a>

## UComboBoxWidgetStyle::GetStyle

Source/Runtime/Slate/Public/Framework/Styling/ComboBoxWidgetStyle.h, строка 23 · function

```
const struct FSlateWidgetStyle * const UComboBoxWidgetStyle::GetStyle() const
```

AST · строки 23–26

```
25 Возвращает static_cast< const struct FSlateWidgetStyle* >( &ComboBoxStyle )
```

<a id="sym-1561344"></a>

## UComboButtonWidgetStyle::GetStyle

Source/Runtime/Slate/Public/Framework/Styling/ComboButtonWidgetStyle.h, строка 23 · function

```
const struct FSlateWidgetStyle * const UComboButtonWidgetStyle::GetStyle() const
```

AST · строки 23–26

```
25 Возвращает static_cast< const struct FSlateWidgetStyle* >( &ComboButtonStyle )
```

<a id="sym-1561345"></a>

## UEditableTextBoxWidgetStyle::GetStyle

Source/Runtime/Slate/Public/Framework/Styling/EditableTextBoxWidgetStyle.h, строка 23 · function

```
const struct FSlateWidgetStyle * const UEditableTextBoxWidgetStyle::GetStyle() const
```

AST · строки 23–26

```
25 Возвращает static_cast< const struct FSlateWidgetStyle* >( &EditableTextBoxStyle )
```

<a id="sym-1561346"></a>

## UEditableTextWidgetStyle::GetStyle

Source/Runtime/Slate/Public/Framework/Styling/EditableTextWidgetStyle.h, строка 23 · function

```
const struct FSlateWidgetStyle * const UEditableTextWidgetStyle::GetStyle() const
```

AST · строки 23–26

```
25 Возвращает static_cast< const struct FSlateWidgetStyle* >( &EditableTextStyle )
```

<a id="sym-1561347"></a>

## UProgressWidgetStyle::GetStyle

Source/Runtime/Slate/Public/Framework/Styling/ProgressWidgetStyle.h, строка 23 · function

```
const struct FSlateWidgetStyle * const UProgressWidgetStyle::GetStyle() const
```

AST · строки 23–26

```
25 Возвращает static_cast< const struct FSlateWidgetStyle* >( &ProgressBarStyle )
```

<a id="sym-1561348"></a>

## UScrollBarWidgetStyle::GetStyle

Source/Runtime/Slate/Public/Framework/Styling/ScrollBarWidgetStyle.h, строка 23 · function

```
const struct FSlateWidgetStyle * const UScrollBarWidgetStyle::GetStyle() const
```

AST · строки 23–26

```
25 Возвращает static_cast< const struct FSlateWidgetStyle* >( &ScrollBarStyle )
```

<a id="sym-1561349"></a>

## UScrollBoxWidgetStyle::GetStyle

Source/Runtime/Slate/Public/Framework/Styling/ScrollBoxWidgetStyle.h, строка 23 · function

```
const struct FSlateWidgetStyle * const UScrollBoxWidgetStyle::GetStyle() const
```

AST · строки 23–26

```
25 Возвращает static_cast< const struct FSlateWidgetStyle* >( &ScrollBoxStyle )
```

<a id="sym-1561350"></a>

## USpinBoxWidgetStyle::GetStyle

Source/Runtime/Slate/Public/Framework/Styling/SpinBoxWidgetStyle.h, строка 23 · function

```
const struct FSlateWidgetStyle * const USpinBoxWidgetStyle::GetStyle() const
```

AST · строки 23–26

```
25 Возвращает static_cast< const struct FSlateWidgetStyle* >(&SpinBoxStyle)
```

<a id="sym-1561351"></a>

## UTextBlockWidgetStyle::GetStyle

Source/Runtime/Slate/Public/Framework/Styling/TextBlockWidgetStyle.h, строка 23 · function

```
const struct FSlateWidgetStyle * const UTextBlockWidgetStyle::GetStyle() const
```

AST · строки 23–26

```
25 Возвращает static_cast< const struct FSlateWidgetStyle* >( &TextBlockStyle )
```

<a id="sym-1561352"></a>

## FAndroidPlatformTextField::ShowVirtualKeyboard

Source/Runtime/Slate/Public/Framework/Text/Android/AndroidPlatformTextField.h, строка 20 · prototype

```
void FAndroidPlatformTextField::ShowVirtualKeyboard(bool bShow,int32 UserIndex,TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556529)

<a id="sym-1561353"></a>

## FAndroidPlatformTextField::AllowMoveCursor

Source/Runtime/Slate/Public/Framework/Text/Android/AndroidPlatformTextField.h, строка 21 · prototype

```
bool FAndroidPlatformTextField::AllowMoveCursor()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556530)

<a id="sym-1561354"></a>

## FAndroidPlatformTextField::ShouldUseAutocorrect

Source/Runtime/Slate/Public/Framework/Text/Android/AndroidPlatformTextField.h, строка 23 · prototype

```
bool FAndroidPlatformTextField::ShouldUseAutocorrect(TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556531)

<a id="sym-1561355"></a>

## FAndroidPlatformTextField::EnableNewKeyboardConfig

Source/Runtime/Slate/Public/Framework/Text/Android/AndroidPlatformTextField.h, строка 24 · prototype

```
bool FAndroidPlatformTextField::EnableNewKeyboardConfig() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556532)

<a id="sym-1561356"></a>

## FBaseTextLayoutMarshaller::RequiresLiveUpdate

Source/Runtime/Slate/Public/Framework/Text/BaseTextLayoutMarshaller.h, строка 15 · function

```
bool FBaseTextLayoutMarshaller::RequiresLiveUpdate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–18

```
17 Возвращает false
```

<a id="sym-1561357"></a>

## FBaseTextLayoutMarshaller::MakeDirty

Source/Runtime/Slate/Public/Framework/Text/BaseTextLayoutMarshaller.h, строка 20 · function

```
void FBaseTextLayoutMarshaller::MakeDirty()
```

Выполняет присваивание bIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в bIsDirty значение true
```

<a id="sym-1561358"></a>

## FBaseTextLayoutMarshaller::ClearDirty

Source/Runtime/Slate/Public/Framework/Text/BaseTextLayoutMarshaller.h, строка 25 · function

```
void FBaseTextLayoutMarshaller::ClearDirty()
```

Выполняет присваивание bIsDirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в bIsDirty значение false
```

<a id="sym-1561359"></a>

## FBaseTextLayoutMarshaller::IsDirty

Source/Runtime/Slate/Public/Framework/Text/BaseTextLayoutMarshaller.h, строка 30 · function

```
bool FBaseTextLayoutMarshaller::IsDirty() const
```

AST · строки 30–33

```
32 Возвращает bIsDirty
```

<a id="sym-1561360"></a>

## FBaseTextLayoutMarshaller::FBaseTextLayoutMarshaller

Source/Runtime/Slate/Public/Framework/Text/BaseTextLayoutMarshaller.h, строка 38 · function

```
FBaseTextLayoutMarshaller::FBaseTextLayoutMarshaller()
```

AST · строки 38–41

```
39 Инициализирует — : bIsDirty(false)
40 Пустое тело функции.
```

<a id="sym-1561361"></a>

## FBaseTextLayoutMarshaller::~FBaseTextLayoutMarshaller

Source/Runtime/Slate/Public/Framework/Text/BaseTextLayoutMarshaller.h, строка 43 · prototype

```
FBaseTextLayoutMarshaller::~FBaseTextLayoutMarshaller()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561362"></a>

## FCharRange::GENERATED_USTRUCT_BODY

Source/Runtime/Slate/Public/Framework/Text/CharRangeList.h, строка 14 · prototype

```
FCharRange::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1561363"></a>

## FCharRange::ToString

Source/Runtime/Slate/Public/Framework/Text/CharRangeList.h, строка 20 · prototype

```
FString FCharRange::ToString() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556534)

Комментарий исходника

```
Returns a string that represents this range, as "a-z" if the range contains multiple characters or simply "p" if it contains a single character.
```

<a id="sym-1561364"></a>

## FCharRangeList::GENERATED_USTRUCT_BODY

Source/Runtime/Slate/Public/Framework/Text/CharRangeList.h, строка 37 · prototype

```
FCharRangeList::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1561365"></a>

## FCharRangeList::ToString

Source/Runtime/Slate/Public/Framework/Text/CharRangeList.h, строка 51 · prototype

```
FString FCharRangeList::ToString() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556536)

Комментарий исходника

```
Returns a definition string that represents all the character ranges in this instance.
```

<a id="sym-1561366"></a>

## FCharRangeList::Empty

Source/Runtime/Slate/Public/Framework/Text/CharRangeList.h, строка 54 · prototype

```
void FCharRangeList::Empty()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556537)

Комментарий исходника

```
Empties this instance.
```

<a id="sym-1561367"></a>

## FCharRangeList::IsEmpty

Source/Runtime/Slate/Public/Framework/Text/CharRangeList.h, строка 57 · prototype

```
bool FCharRangeList::IsEmpty() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556538)

Комментарий исходника

```
Returns true if this instance does not contain any characters, or false otherwise.
```

<a id="sym-1561368"></a>

## FCharRangeList::IsCharIncluded

Source/Runtime/Slate/Public/Framework/Text/CharRangeList.h, строка 60 · prototype

```
bool FCharRangeList::IsCharIncluded(TCHAR InChar) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556539)

Комментарий исходника

```
Returns true if the given char is included in any of the char ranges, or false otherwise.
```

<a id="sym-1561369"></a>

## FCharRangeList::AreAllCharsIncluded

Source/Runtime/Slate/Public/Framework/Text/CharRangeList.h, строка 62 · prototype

```
bool FCharRangeList::AreAllCharsIncluded(const FString & InString) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556540)

Комментарий исходника

```
Returns true if all the characters in the given string are included in any of the char ranges, or false otherwise.
```

<a id="sym-1561370"></a>

## FCharRangeList::FindCharsNotIncluded

Source/Runtime/Slate/Public/Framework/Text/CharRangeList.h, строка 64 · prototype

```
TSet<TCHAR> FCharRangeList::FindCharsNotIncluded(const FString & InString) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556541)

Комментарий исходника

```
Finds all the characters in the given string that are not included in any of the char ranges.
```

<a id="sym-1561371"></a>

## FDefaultLayoutBlock::Create

Source/Runtime/Slate/Public/Framework/Text/DefaultLayoutBlock.h, строка 12 · function

```
TSharedRef<FDefaultLayoutBlock> FDefaultLayoutBlock::Create(const TSharedRef<IRun> & InRun,const FTextRange & InRange,FVector2D InSize,const FLayoutBlockTextContext & InTextContext,const TSharedPtr<IRunRenderer> & InRenderer)
```

AST · строки 12–15

```
14 Возвращает MakeShareable( new FDefaultLayoutBlock( InRun, InRange, InSize, InTextContext, InRenderer ) )
```

<a id="sym-1561372"></a>

## FDefaultLayoutBlock::~FDefaultLayoutBlock

Source/Runtime/Slate/Public/Framework/Text/DefaultLayoutBlock.h, строка 17 · prototype

```
FDefaultLayoutBlock::~FDefaultLayoutBlock()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561373"></a>

## FDefaultLayoutBlock::GetRun

Source/Runtime/Slate/Public/Framework/Text/DefaultLayoutBlock.h, строка 19 · function

```
TSharedRef<IRun> FDefaultLayoutBlock::GetRun() const
```

AST · строки 19–19

```
19 Возвращает Run
```

<a id="sym-1561374"></a>

## FDefaultLayoutBlock::GetTextRange

Source/Runtime/Slate/Public/Framework/Text/DefaultLayoutBlock.h, строка 20 · function

```
FTextRange FDefaultLayoutBlock::GetTextRange() const
```

AST · строки 20–20

```
20 Возвращает Range
```

<a id="sym-1561375"></a>

## FDefaultLayoutBlock::GetSize

Source/Runtime/Slate/Public/Framework/Text/DefaultLayoutBlock.h, строка 21 · function

```
FVector2D FDefaultLayoutBlock::GetSize() const
```

AST · строки 21–21

```
21 Возвращает Size
```

<a id="sym-1561376"></a>

## FDefaultLayoutBlock::GetTextContext

Source/Runtime/Slate/Public/Framework/Text/DefaultLayoutBlock.h, строка 22 · function

```
FLayoutBlockTextContext FDefaultLayoutBlock::GetTextContext() const
```

AST · строки 22–22

```
22 Возвращает TextContext
```

<a id="sym-1561377"></a>

## FDefaultLayoutBlock::GetRenderer

Source/Runtime/Slate/Public/Framework/Text/DefaultLayoutBlock.h, строка 23 · function

```
TSharedPtr<IRunRenderer> FDefaultLayoutBlock::GetRenderer() const
```

AST · строки 23–23

```
23 Возвращает Renderer
```

<a id="sym-1561378"></a>

## FDefaultLayoutBlock::SetLocationOffset

Source/Runtime/Slate/Public/Framework/Text/DefaultLayoutBlock.h, строка 25 · function

```
void FDefaultLayoutBlock::SetLocationOffset(const FVector2D & InLocationOffset)
```

Выполняет присваивание LocationOffset из InLocationOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в LocationOffset значение InLocationOffset
```

<a id="sym-1561379"></a>

## FDefaultLayoutBlock::GetLocationOffset

Source/Runtime/Slate/Public/Framework/Text/DefaultLayoutBlock.h, строка 26 · function

```
FVector2D FDefaultLayoutBlock::GetLocationOffset() const
```

AST · строки 26–26

```
26 Возвращает LocationOffset
```

<a id="sym-1561380"></a>

## FDefaultLayoutBlock::Create

Source/Runtime/Slate/Public/Framework/Text/DefaultLayoutBlock.h, строка 30 · function

```
TSharedRef<FDefaultLayoutBlock> FDefaultLayoutBlock::Create(const FDefaultLayoutBlock & Block)
```

AST · строки 30–33

```
32 Возвращает MakeShareable( new FDefaultLayoutBlock( Block ) )
```

<a id="sym-1561381"></a>

## FDefaultLayoutBlock::FDefaultLayoutBlock

Source/Runtime/Slate/Public/Framework/Text/DefaultLayoutBlock.h, строка 35 · function

```
FDefaultLayoutBlock::FDefaultLayoutBlock(const TSharedRef<IRun> & InRun,const FTextRange & InRange,FVector2D InSize,const FLayoutBlockTextContext & InTextContext,const TSharedPtr<IRunRenderer> & InRenderer)
```

AST · строки 35–44

```
36 Инициализирует — : Run( InRun ) , Range( InRange ) , Size( InSize ) , LocationOffset( ForceInitToZero ) , TextContext( InTextContext ) , Renderer( InRenderer )
42 Пустое тело функции.
```

<a id="sym-1561382"></a>

## FDefaultLayoutBlock::FDefaultLayoutBlock

Source/Runtime/Slate/Public/Framework/Text/DefaultLayoutBlock.h, строка 46 · function

```
FDefaultLayoutBlock::FDefaultLayoutBlock(const FDefaultLayoutBlock & Block)
```

AST · строки 46–55

```
47 Инициализирует — : Run( Block.Run ) , Range( Block.Range ) , Size( Block.Size ) , LocationOffset( ForceInitToZero ) , TextContext( Block.TextContext ) , Renderer( Block.Renderer )
53 Пустое тело функции.
```

<a id="sym-1561383"></a>

## FGenericPlatformTextField::ShowVirtualKeyboard

Source/Runtime/Slate/Public/Framework/Text/GenericPlatformTextField.h, строка 12 · function

```
void FGenericPlatformTextField::ShowVirtualKeyboard(bool bShow,int32 UserIndex,TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget)
```

Границы Ctags · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1561384"></a>

## FGenericPlatformTextField::AllowMoveCursor

Source/Runtime/Slate/Public/Framework/Text/GenericPlatformTextField.h, строка 13 · function

```
bool FGenericPlatformTextField::AllowMoveCursor()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–13

```
13 Возвращает true
```

<a id="sym-1561385"></a>

## ILayoutBlock::~ILayoutBlock

Source/Runtime/Slate/Public/Framework/Text/ILayoutBlock.h, строка 12 · prototype

```
ILayoutBlock::~ILayoutBlock()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561386"></a>

## ILayoutBlock::GetRun

Source/Runtime/Slate/Public/Framework/Text/ILayoutBlock.h, строка 14 · prototype

```
TSharedRef<class IRun> ILayoutBlock::GetRun() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561387"></a>

## ILayoutBlock::GetTextRange

Source/Runtime/Slate/Public/Framework/Text/ILayoutBlock.h, строка 15 · prototype

```
FTextRange ILayoutBlock::GetTextRange() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561388"></a>

## ILayoutBlock::GetSize

Source/Runtime/Slate/Public/Framework/Text/ILayoutBlock.h, строка 16 · prototype

```
FVector2D ILayoutBlock::GetSize() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561389"></a>

## ILayoutBlock::GetTextContext

Source/Runtime/Slate/Public/Framework/Text/ILayoutBlock.h, строка 17 · prototype

```
FLayoutBlockTextContext ILayoutBlock::GetTextContext() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561390"></a>

## ILayoutBlock::GetRenderer

Source/Runtime/Slate/Public/Framework/Text/ILayoutBlock.h, строка 18 · prototype

```
TSharedPtr<class IRunRenderer> ILayoutBlock::GetRenderer() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561391"></a>

## ILayoutBlock::SetLocationOffset

Source/Runtime/Slate/Public/Framework/Text/ILayoutBlock.h, строка 20 · prototype

```
void ILayoutBlock::SetLocationOffset(const FVector2D & InLocationOffset)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561392"></a>

## ILayoutBlock::GetLocationOffset

Source/Runtime/Slate/Public/Framework/Text/ILayoutBlock.h, строка 21 · prototype

```
FVector2D ILayoutBlock::GetLocationOffset() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561393"></a>

## ILineHighlighter::~ILineHighlighter

Source/Runtime/Slate/Public/Framework/Text/ILineHighlighter.h, строка 10 · prototype

```
ILineHighlighter::~ILineHighlighter()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561394"></a>

## FIOSPlatformTextField::FIOSPlatformTextField

Source/Runtime/Slate/Public/Framework/Text/IOS/IOSPlatformTextField.h, строка 22 · prototype

```
FIOSPlatformTextField::FIOSPlatformTextField()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556543)

<a id="sym-1561395"></a>

## FIOSPlatformTextField::~FIOSPlatformTextField

Source/Runtime/Slate/Public/Framework/Text/IOS/IOSPlatformTextField.h, строка 23 · prototype

```
FIOSPlatformTextField::~FIOSPlatformTextField()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556544)

<a id="sym-1561396"></a>

## FIOSPlatformTextField::ShowVirtualKeyboard

Source/Runtime/Slate/Public/Framework/Text/IOS/IOSPlatformTextField.h, строка 25 · prototype

```
void FIOSPlatformTextField::ShowVirtualKeyboard(bool bShow,int32 UserIndex,TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556546)

<a id="sym-1561397"></a>

## FIOSPlatformTextField::AllowMoveCursor

Source/Runtime/Slate/Public/Framework/Text/IOS/IOSPlatformTextField.h, строка 26 · prototype

```
bool FIOSPlatformTextField::AllowMoveCursor()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556545)

<a id="sym-1561398"></a>

## IRichTextMarkupParser::~IRichTextMarkupParser

Source/Runtime/Slate/Public/Framework/Text/IRichTextMarkupParser.h, строка 19 · prototype

```
IRichTextMarkupParser::~IRichTextMarkupParser()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561399"></a>

## IRichTextMarkupParser::Process

Source/Runtime/Slate/Public/Framework/Text/IRichTextMarkupParser.h, строка 24 · prototype

```
void IRichTextMarkupParser::Process(TArray<FTextLineParseResults> & Results,const FString & Input,FString & Output)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561400"></a>

## IRichTextMarkupWriter::FRichTextRun::FRichTextRun

Source/Runtime/Slate/Public/Framework/Text/IRichTextMarkupWriter.h, строка 19 · function

```
IRichTextMarkupWriter::FRichTextRun::FRichTextRun(const FRunInfo & InInfo,FString InText)
```

AST · строки 19–23

```
20 Инициализирует — : Info(InInfo) , Text(MoveTemp(InText))
22 Пустое тело функции.
```

<a id="sym-1561401"></a>

## IRichTextMarkupWriter::~IRichTextMarkupWriter

Source/Runtime/Slate/Public/Framework/Text/IRichTextMarkupWriter.h, строка 38 · prototype

```
IRichTextMarkupWriter::~IRichTextMarkupWriter()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561402"></a>

## IRichTextMarkupWriter::Write

Source/Runtime/Slate/Public/Framework/Text/IRichTextMarkupWriter.h, строка 43 · prototype

```
void IRichTextMarkupWriter::Write(const TArray<FRichTextLine> & InLines,FString & Output)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561403"></a>

## FRunInfo::FRunInfo

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 16 · function

```
FRunInfo::FRunInfo()
```

AST · строки 16–20

```
17 Инициализирует — : Name() , MetaData()
19 Пустое тело функции.
```

<a id="sym-1561404"></a>

## FRunInfo::FRunInfo

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 22 · function

```
FRunInfo::FRunInfo(FString InName)
```

AST · строки 22–27

```
23 Инициализирует — : Name( MoveTemp(InName) ) , MetaData()
25 Пустое тело функции.
```

<a id="sym-1561405"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 47 · prototype

```
ENUM_CLASS_FLAGS(ERunAttributes)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1561406"></a>

## FShapedTextContext::FShapedTextContext

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 52 · function

```
FShapedTextContext::FShapedTextContext(const ETextShapingMethod InTextShapingMethod,const TextBiDi::ETextDirection InBaseDirection)
```

AST · строки 52–56

```
53 Инициализирует — : TextShapingMethod(InTextShapingMethod) , BaseDirection(InBaseDirection)
55 Пустое тело функции.
```

<a id="sym-1561407"></a>

## FShapedTextContext::operator ==

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 58 · function

```
bool FShapedTextContext::operator ==(const FShapedTextContext & Other) const
```

AST · строки 58–62

```
60 Возвращает TextShapingMethod == Other.TextShapingMethod && BaseDirection == Other.BaseDirection
```

<a id="sym-1561408"></a>

## FShapedTextContext::operator !=

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 64 · function

```
bool FShapedTextContext::operator !=(const FShapedTextContext & Other) const
```

AST · строки 64–67

```
66 Возвращает !(*this == Other)
```

<a id="sym-1561409"></a>

## GetTypeHash

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 69 · function

```
uint32 GetTypeHash(const FShapedTextContext & Key)
```

AST · строки 69–75

```
71 Объявляет — uint32 KeyHash = 0;
72 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.TextShapingMethod))
73 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.BaseDirection))
74 Возвращает KeyHash
```

<a id="sym-1561410"></a>

## FRunTextContext::FRunTextContext

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 87 · function

```
FRunTextContext::FRunTextContext(const ETextShapingMethod InTextShapingMethod,const TextBiDi::ETextDirection InBaseDirection,FShapedTextCacheRef InShapedTextCache)
```

AST · строки 87–92

```
88 Инициализирует — : FShapedTextContext(InTextShapingMethod, InBaseDirection) , ShapedTextCache(InShapedTextCache) , LoadingFontFaces(nullptr)
91 Пустое тело функции.
```

<a id="sym-1561411"></a>

## FRunTextContext::FRunTextContext

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 94 · function

```
FRunTextContext::FRunTextContext(const ETextShapingMethod InTextShapingMethod,const TextBiDi::ETextDirection InBaseDirection,FShapedTextCacheRef InShapedTextCache,TArray<TWeakPtr<FFreeTypeFace>> * InLoadingFontFaces)
```

AST · строки 94–99

```
95 Инициализирует — : FShapedTextContext(InTextShapingMethod, InBaseDirection) , ShapedTextCache(InShapedTextCache) , LoadingFontFaces(InLoadingFontFaces)
98 Пустое тело функции.
```

<a id="sym-1561412"></a>

## FLayoutBlockTextContext::FLayoutBlockTextContext

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 109 · function

```
FLayoutBlockTextContext::FLayoutBlockTextContext(const FRunTextContext & InRunTextContext,const TextBiDi::ETextDirection InTextDirection)
```

AST · строки 109–113

```
110 Инициализирует — : FRunTextContext(InRunTextContext) , TextDirection(InTextDirection)
112 Пустое тело функции.
```

<a id="sym-1561413"></a>

## FLayoutBlockTextContext::operator ==

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 115 · function

```
bool FLayoutBlockTextContext::operator ==(const FLayoutBlockTextContext & Other) const
```

AST · строки 115–119

```
117 Возвращает FRunTextContext::operator==(Other) && TextDirection == Other.TextDirection
```

<a id="sym-1561414"></a>

## FLayoutBlockTextContext::operator !=

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 121 · function

```
bool FLayoutBlockTextContext::operator !=(const FLayoutBlockTextContext & Other) const
```

AST · строки 121–124

```
123 Возвращает !(*this == Other)
```

<a id="sym-1561415"></a>

## GetTypeHash

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 126 · function

```
uint32 GetTypeHash(const FLayoutBlockTextContext & Key)
```

AST · строки 126–131

```
128 Объявляет — uint32 KeyHash = GetTypeHash(static_cast<const FRunTextContext&>(Key));
129 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.TextDirection))
130 Возвращает KeyHash
```

<a id="sym-1561416"></a>

## IRun::~IRun

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 141 · prototype

```
IRun::~IRun()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561417"></a>

## IRun::GetTextRange

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 143 · prototype

```
FTextRange IRun::GetTextRange() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561418"></a>

## IRun::SetTextRange

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 144 · prototype

```
void IRun::SetTextRange(const FTextRange & Value)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561419"></a>

## IRun::GetBaseLine

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 146 · prototype

```
int16 IRun::GetBaseLine(float Scale) const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561420"></a>

## IRun::GetMaxHeight

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 147 · prototype

```
int16 IRun::GetMaxHeight(float Scale) const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561421"></a>

## IRun::Measure

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 149 · prototype

```
FVector2D IRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561422"></a>

## IRun::GetKerning

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 150 · prototype

```
int8 IRun::GetKerning(int32 CurrentIndex,float Scale,const FRunTextContext & TextContext) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561423"></a>

## IRun::GetOutlineSize

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 151 · function

```
FVector2D IRun::GetOutlineSize(int32 StartIndex,int32 EndIndex,float Scale) const
```

AST · строки 151–151

```
151 Возвращает FVector2d::ZeroVector
```

<a id="sym-1561424"></a>

## IRun::GetShadowSize

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 152 · function

```
FVector2D IRun::GetShadowSize(int32 StartIndex,int32 EndIndex,float Scale) const
```

AST · строки 152–152

```
152 Возвращает FVector2d::ZeroVector
```

<a id="sym-1561425"></a>

## IRun::CreateBlock

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 154 · prototype

```
TSharedRef<class ILayoutBlock> IRun::CreateBlock(int32 StartIndex,int32 EndIndex,FVector2D Size,const FLayoutBlockTextContext & TextContext,const TSharedPtr<class IRunRenderer> & Renderer)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561426"></a>

## IRun::GetTextIndexAt

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 156 · prototype

```
int32 IRun::GetTextIndexAt(const TSharedRef<ILayoutBlock> & Block,const FVector2D & Location,float Scale,ETextHitPoint * const OutHitPoint=nullptr) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561427"></a>

## IRun::GetLocationAt

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 158 · prototype

```
FVector2D IRun::GetLocationAt(const TSharedRef<ILayoutBlock> & Block,int32 Offset,float Scale) const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561428"></a>

## IRun::BeginLayout

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 160 · prototype

```
void IRun::BeginLayout()
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561429"></a>

## IRun::EndLayout

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 161 · prototype

```
void IRun::EndLayout()
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561430"></a>

## IRun::Move

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 163 · prototype

```
void IRun::Move(const TSharedRef<FString> & NewText,const FTextRange & NewRange)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561431"></a>

## IRun::Clone

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 164 · prototype

```
TSharedRef<IRun> IRun::Clone() const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561432"></a>

## IRun::AppendTextTo

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 166 · prototype

```
void IRun::AppendTextTo(FString & Text) const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561433"></a>

## IRun::AppendTextTo

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 167 · prototype

```
void IRun::AppendTextTo(FString & Text,const FTextRange & Range) const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561434"></a>

## IRun::GetRunInfo

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 169 · prototype

```
const FRunInfo & IRun::GetRunInfo() const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561435"></a>

## IRun::GetRunAttributes

Source/Runtime/Slate/Public/Framework/Text/IRun.h, строка 171 · prototype

```
ERunAttributes IRun::GetRunAttributes() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561436"></a>

## IRunRenderer::~IRunRenderer

Source/Runtime/Slate/Public/Framework/Text/IRunRenderer.h, строка 10 · prototype

```
IRunRenderer::~IRunRenderer()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561437"></a>

## ISlateLineHighlighter::~ISlateLineHighlighter

Source/Runtime/Slate/Public/Framework/Text/ISlateLineHighlighter.h, строка 18 · prototype

```
ISlateLineHighlighter::~ISlateLineHighlighter()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561438"></a>

## ISlateLineHighlighter::OnPaint

Source/Runtime/Slate/Public/Framework/Text/ISlateLineHighlighter.h, строка 21 · function

```
int32 ISlateLineHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const float OffsetX,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 21–24

```
23 Возвращает OnPaint(Args, Line, FVector2D(OffsetX, 0), Width, DefaultStyle, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1561439"></a>

## ISlateLineHighlighter::OnPaint

Source/Runtime/Slate/Public/Framework/Text/ISlateLineHighlighter.h, строка 26 · prototype

```
int32 ISlateLineHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561440"></a>

## FTextArgs::FTextArgs

Source/Runtime/Slate/Public/Framework/Text/ISlateRun.h, строка 17 · function

```
FTextArgs::FTextArgs(const FTextLayout::FLineView & InLine,const TSharedRef<ILayoutBlock> & InBlock,const FTextBlockStyle & InDefaultStyle,ETextOverflowPolicy InOverflowPolicy,ETextOverflowDirection InOverflowDirection)
```

AST · строки 17–25

```
18 Инициализирует — : Line(InLine) , Block(InBlock) , DefaultStyle(InDefaultStyle) , OverflowPolicy(InOverflowPolicy) , OverflowDirection(InOverflowDirection) , bIsLastVisibleBlock(false) , bIsNextBlockClipped(false)
25 Пустое тело функции.
```

<a id="sym-1561441"></a>

## ISlateRun::OnPaint

Source/Runtime/Slate/Public/Framework/Text/ISlateRun.h, строка 40 · prototype

```
int32 ISlateRun::OnPaint(const FPaintArgs & PaintArgs,const FTextArgs & TextArgs,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561442"></a>

## ISlateRun::GetChildren

Source/Runtime/Slate/Public/Framework/Text/ISlateRun.h, строка 42 · prototype

```
const TArray<TSharedRef<SWidget>> & ISlateRun::GetChildren()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561443"></a>

## ISlateRun::ArrangeChildren

Source/Runtime/Slate/Public/Framework/Text/ISlateRun.h, строка 44 · prototype

```
void ISlateRun::ArrangeChildren(const TSharedRef<ILayoutBlock> & Block,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561444"></a>

## ISlateRunRenderer::~ISlateRunRenderer

Source/Runtime/Slate/Public/Framework/Text/ISlateRunRenderer.h, строка 17 · prototype

```
ISlateRunRenderer::~ISlateRunRenderer()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561445"></a>

## ISlateRunRenderer::OnPaint

Source/Runtime/Slate/Public/Framework/Text/ISlateRunRenderer.h, строка 19 · prototype

```
int32 ISlateRunRenderer::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const TSharedRef<ISlateRun> & Run,const TSharedRef<ILayoutBlock> & Block,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561446"></a>

## FTextRunParseResults::FTextRunParseResults

Source/Runtime/Slate/Public/Framework/Text/ITextDecorator.h, строка 15 · function

```
FTextRunParseResults::FTextRunParseResults(FString InName,const FTextRange & InOriginalRange)
```

AST · строки 15–21

```
16 Инициализирует — : Name( InName ) , OriginalRange( InOriginalRange ) , MetaData()
19 Пустое тело функции.
```

<a id="sym-1561447"></a>

## FTextRunParseResults::FTextRunParseResults

Source/Runtime/Slate/Public/Framework/Text/ITextDecorator.h, строка 23 · function

```
FTextRunParseResults::FTextRunParseResults(FString InName,const FTextRange & InOriginalRange,const FTextRange & InContentRange)
```

AST · строки 23–30

```
24 Инициализирует — : Name( InName ) , OriginalRange( InOriginalRange ) , ContentRange( InContentRange ) , MetaData()
28 Пустое тело функции.
```

<a id="sym-1561448"></a>

## FTextLineParseResults::FTextLineParseResults

Source/Runtime/Slate/Public/Framework/Text/ITextDecorator.h, строка 42 · function

```
FTextLineParseResults::FTextLineParseResults()
```

AST · строки 42–47

```
43 Инициализирует — : Range( ) , Runs()
45 Пустое тело функции.
```

<a id="sym-1561449"></a>

## FTextLineParseResults::FTextLineParseResults

Source/Runtime/Slate/Public/Framework/Text/ITextDecorator.h, строка 49 · function

```
FTextLineParseResults::FTextLineParseResults(const FTextRange & InRange)
```

AST · строки 49–54

```
50 Инициализирует — : Range( InRange ) , Runs()
52 Пустое тело функции.
```

<a id="sym-1561450"></a>

## FTextRunInfo::FTextRunInfo

Source/Runtime/Slate/Public/Framework/Text/ITextDecorator.h, строка 62 · function

```
FTextRunInfo::FTextRunInfo(FString InName,const FText & InContent)
```

AST · строки 62–67

```
63 Инициализирует — : FRunInfo( MoveTemp(InName) ) , Content( InContent )
65 Пустое тело функции.
```

<a id="sym-1561451"></a>

## ITextDecorator::~ITextDecorator

Source/Runtime/Slate/Public/Framework/Text/ITextDecorator.h, строка 76 · prototype

```
ITextDecorator::~ITextDecorator()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561452"></a>

## ITextDecorator::Supports

Source/Runtime/Slate/Public/Framework/Text/ITextDecorator.h, строка 78 · prototype

```
bool ITextDecorator::Supports(const FTextRunParseResults & RunInfo,const FString & Text) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561453"></a>

## ITextDecorator::Create

Source/Runtime/Slate/Public/Framework/Text/ITextDecorator.h, строка 80 · prototype

```
TSharedRef<ISlateRun> ITextDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunInfo,const FString & OriginalText,const TSharedRef<FString> & ModelText,const ISlateStyle * Style)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561454"></a>

## ITextLayoutMarshaller::~ITextLayoutMarshaller

Source/Runtime/Slate/Public/Framework/Text/ITextLayoutMarshaller.h, строка 15 · prototype

```
ITextLayoutMarshaller::~ITextLayoutMarshaller()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561455"></a>

## ITextLayoutMarshaller::SetText

Source/Runtime/Slate/Public/Framework/Text/ITextLayoutMarshaller.h, строка 20 · prototype

```
void ITextLayoutMarshaller::SetText(const FString & SourceString,FTextLayout & TargetTextLayout)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561456"></a>

## ITextLayoutMarshaller::GetText

Source/Runtime/Slate/Public/Framework/Text/ITextLayoutMarshaller.h, строка 25 · prototype

```
void ITextLayoutMarshaller::GetText(FString & TargetString,const FTextLayout & SourceTextLayout)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561457"></a>

## ITextLayoutMarshaller::RequiresLiveUpdate

Source/Runtime/Slate/Public/Framework/Text/ITextLayoutMarshaller.h, строка 31 · prototype

```
bool ITextLayoutMarshaller::RequiresLiveUpdate() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561458"></a>

## ITextLayoutMarshaller::MakeDirty

Source/Runtime/Slate/Public/Framework/Text/ITextLayoutMarshaller.h, строка 36 · prototype

```
void ITextLayoutMarshaller::MakeDirty()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561459"></a>

## ITextLayoutMarshaller::ClearDirty

Source/Runtime/Slate/Public/Framework/Text/ITextLayoutMarshaller.h, строка 41 · prototype

```
void ITextLayoutMarshaller::ClearDirty()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561460"></a>

## ITextLayoutMarshaller::IsDirty

Source/Runtime/Slate/Public/Framework/Text/ITextLayoutMarshaller.h, строка 47 · prototype

```
bool ITextLayoutMarshaller::IsDirty() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561461"></a>

## FPlainTextLayoutMarshaller::Create

Source/Runtime/Slate/Public/Framework/Text/PlainTextLayoutMarshaller.h, строка 17 · prototype

```
TSharedRef<FPlainTextLayoutMarshaller> FPlainTextLayoutMarshaller::Create()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556550)

<a id="sym-1561462"></a>

## FPlainTextLayoutMarshaller::~FPlainTextLayoutMarshaller

Source/Runtime/Slate/Public/Framework/Text/PlainTextLayoutMarshaller.h, строка 19 · prototype

```
FPlainTextLayoutMarshaller::~FPlainTextLayoutMarshaller()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556551)

<a id="sym-1561463"></a>

## FPlainTextLayoutMarshaller::SetIsPassword

Source/Runtime/Slate/Public/Framework/Text/PlainTextLayoutMarshaller.h, строка 21 · prototype

```
void FPlainTextLayoutMarshaller::SetIsPassword(const TAttribute<bool> & InIsPassword)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556552)

<a id="sym-1561464"></a>

## FPlainTextLayoutMarshaller::SetText

Source/Runtime/Slate/Public/Framework/Text/PlainTextLayoutMarshaller.h, строка 24 · prototype

```
void FPlainTextLayoutMarshaller::SetText(const FString & SourceString,FTextLayout & TargetTextLayout)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556553)

Комментарий исходника

```
ITextLayoutMarshaller
```

<a id="sym-1561465"></a>

## FPlainTextLayoutMarshaller::GetText

Source/Runtime/Slate/Public/Framework/Text/PlainTextLayoutMarshaller.h, строка 25 · prototype

```
void FPlainTextLayoutMarshaller::GetText(FString & TargetString,const FTextLayout & SourceTextLayout)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556554)

<a id="sym-1561466"></a>

## FPlainTextLayoutMarshaller::FPlainTextLayoutMarshaller

Source/Runtime/Slate/Public/Framework/Text/PlainTextLayoutMarshaller.h, строка 29 · prototype

```
FPlainTextLayoutMarshaller::FPlainTextLayoutMarshaller()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556555)

<a id="sym-1561467"></a>

## FRichTextLayoutMarshaller::Create

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 29 · prototype

```
TSharedRef<FRichTextLayoutMarshaller> FRichTextLayoutMarshaller::Create(TArray<TSharedRef<ITextDecorator>> InDecorators,const ISlateStyle * const InDecoratorStyleSet)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556556)

<a id="sym-1561468"></a>

## FRichTextLayoutMarshaller::Create

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 30 · prototype

```
TSharedRef<FRichTextLayoutMarshaller> FRichTextLayoutMarshaller::Create(TSharedPtr<IRichTextMarkupParser> InParser,TSharedPtr<IRichTextMarkupWriter> InWriter,TArray<TSharedRef<ITextDecorator>> InDecorators,const ISlateStyle * const InDecoratorStyleSet)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556557)

<a id="sym-1561469"></a>

## FRichTextLayoutMarshaller::~FRichTextLayoutMarshaller

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 32 · prototype

```
FRichTextLayoutMarshaller::~FRichTextLayoutMarshaller()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556558)

<a id="sym-1561470"></a>

## FRichTextLayoutMarshaller::SetText

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 35 · prototype

```
void FRichTextLayoutMarshaller::SetText(const FString & SourceString,FTextLayout & TargetTextLayout)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556559)

Комментарий исходника

```
ITextLayoutMarshaller
```

<a id="sym-1561471"></a>

## FRichTextLayoutMarshaller::GetText

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 36 · prototype

```
void FRichTextLayoutMarshaller::GetText(FString & TargetString,const FTextLayout & SourceTextLayout)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556560)

<a id="sym-1561472"></a>

## FRichTextLayoutMarshaller::SetFontSizeMultiplier

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 39 · prototype

```
void FRichTextLayoutMarshaller::SetFontSizeMultiplier(const float NewFontSizeMultiplier)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556561)

Комментарий исходника

```
Set the Multiplier applied on the font size of the text
```

<a id="sym-1561473"></a>

## FRichTextLayoutMarshaller::SetDecorators

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 44 · function

```
void FRichTextLayoutMarshaller::SetDecorators(TArrayView<TSharedRef<ITextDecorator>> InDecorators)
```

Выполняет присваивание Decorators из InDecorators. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в Decorators значение InDecorators
```

<a id="sym-1561474"></a>

## FRichTextLayoutMarshaller::AppendInlineDecorator

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 52 · function

```
FRichTextLayoutMarshaller & FRichTextLayoutMarshaller::AppendInlineDecorator(const TSharedRef<ITextDecorator> & DecoratorToAdd)
```

Границы Ctags · строки 52–56

```
54 Вызывает InlineDecorators.Add(DecoratorToAdd)
55 Возвращает *this
```

<a id="sym-1561475"></a>

## FRichTextLayoutMarshaller::SetDecoratorStyleSet

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 58 · function

```
void FRichTextLayoutMarshaller::SetDecoratorStyleSet(const ISlateStyle * InStyleSet)
```

Выполняет присваивание DecoratorStyleSet из InStyleSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в DecoratorStyleSet значение InStyleSet
```

<a id="sym-1561476"></a>

## FRichTextLayoutMarshaller::FRichTextLayoutMarshaller

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 65 · prototype

```
FRichTextLayoutMarshaller::FRichTextLayoutMarshaller(TArray<TSharedRef<ITextDecorator>> InDecorators,const ISlateStyle * const InDecoratorStyleSet)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556562)

<a id="sym-1561477"></a>

## FRichTextLayoutMarshaller::FRichTextLayoutMarshaller

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 66 · prototype

```
FRichTextLayoutMarshaller::FRichTextLayoutMarshaller(TSharedPtr<IRichTextMarkupParser> InParser,TSharedPtr<IRichTextMarkupWriter> InWriter,TArray<TSharedRef<ITextDecorator>> InDecorators,const ISlateStyle * const InDecoratorStyleSet)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556563)

<a id="sym-1561478"></a>

## FRichTextLayoutMarshaller::TryGetDecorator

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 68 · prototype

```
TSharedPtr<ITextDecorator> FRichTextLayoutMarshaller::TryGetDecorator(const FString & Line,const FTextRunParseResults & TextRun) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556564)

<a id="sym-1561479"></a>

## FRichTextLayoutMarshaller::AppendRunsForText

Source/Runtime/Slate/Public/Framework/Text/RichTextLayoutMarshaller.h, строка 70 · prototype

```
void FRichTextLayoutMarshaller::AppendRunsForText(const int32 LineIndex,const FTextRunParseResults & TextRun,const FString & ProcessedString,const FTextBlockStyle & DefaultTextStyle,const TSharedRef<FString> & InOutModelText,FTextLayout & TargetTextLayout,TArray<TSharedRef<IRun>> & Runs,TArray<FTextLineHighlight> & LineHighlights,TMap<const FTextBlockStyle *,TSharedPtr<FSlateTextUnderlineLineHighlighter>> & CachedUnderlineHighlighters,TMap<const FTextBlockStyle *,TSharedPtr<FSlateTextStrikeLineHighlighter>> & CachedStrikeLineHighlighters)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556565)

<a id="sym-1561480"></a>

## FDefaultRichTextMarkupParser::Create

Source/Runtime/Slate/Public/Framework/Text/RichTextMarkupProcessing.h, строка 16 · prototype

```
TSharedRef<FDefaultRichTextMarkupParser> FDefaultRichTextMarkupParser::Create()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556568)

<a id="sym-1561481"></a>

## FDefaultRichTextMarkupParser::GetStaticInstance

Source/Runtime/Slate/Public/Framework/Text/RichTextMarkupProcessing.h, строка 17 · prototype

```
TSharedRef<FDefaultRichTextMarkupParser> FDefaultRichTextMarkupParser::GetStaticInstance()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556569)

<a id="sym-1561482"></a>

## FDefaultRichTextMarkupParser::Process

Source/Runtime/Slate/Public/Framework/Text/RichTextMarkupProcessing.h, строка 20 · prototype

```
void FDefaultRichTextMarkupParser::Process(TArray<FTextLineParseResults> & Results,const FString & Input,FString & Output)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556571)

<a id="sym-1561483"></a>

## FDefaultRichTextMarkupParser::FDefaultRichTextMarkupParser

Source/Runtime/Slate/Public/Framework/Text/RichTextMarkupProcessing.h, строка 23 · prototype

```
FDefaultRichTextMarkupParser::FDefaultRichTextMarkupParser()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556570)

<a id="sym-1561484"></a>

## FDefaultRichTextMarkupParser::ParseLineRanges

Source/Runtime/Slate/Public/Framework/Text/RichTextMarkupProcessing.h, строка 25 · prototype

```
void FDefaultRichTextMarkupParser::ParseLineRanges(const FString & Input,const TArray<FTextRange> & LineRanges,TArray<FTextLineParseResults> & LineParseResultsArray) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556572)

<a id="sym-1561485"></a>

## FDefaultRichTextMarkupParser::HandleEscapeSequences

Source/Runtime/Slate/Public/Framework/Text/RichTextMarkupProcessing.h, строка 26 · prototype

```
void FDefaultRichTextMarkupParser::HandleEscapeSequences(const FString & Input,TArray<FTextLineParseResults> & LineParseResultsArray,FString & ConcatenatedUnescapedLines) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556573)

<a id="sym-1561486"></a>

## FDefaultRichTextMarkupWriter::Create

Source/Runtime/Slate/Public/Framework/Text/RichTextMarkupProcessing.h, строка 36 · prototype

```
TSharedRef<FDefaultRichTextMarkupWriter> FDefaultRichTextMarkupWriter::Create()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556575)

<a id="sym-1561487"></a>

## FDefaultRichTextMarkupWriter::GetStaticInstance

Source/Runtime/Slate/Public/Framework/Text/RichTextMarkupProcessing.h, строка 37 · prototype

```
TSharedRef<FDefaultRichTextMarkupWriter> FDefaultRichTextMarkupWriter::GetStaticInstance()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556576)

<a id="sym-1561488"></a>

## FDefaultRichTextMarkupWriter::Write

Source/Runtime/Slate/Public/Framework/Text/RichTextMarkupProcessing.h, строка 40 · prototype

```
void FDefaultRichTextMarkupWriter::Write(const TArray<FRichTextLine> & InLines,FString & Output)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556577)

<a id="sym-1561489"></a>

## FDefaultRichTextMarkupWriter::FDefaultRichTextMarkupWriter

Source/Runtime/Slate/Public/Framework/Text/RichTextMarkupProcessing.h, строка 43 · function

```
FDefaultRichTextMarkupWriter::FDefaultRichTextMarkupWriter()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1561490"></a>

## FDefaultRichTextMarkupWriter::EscapeText

Source/Runtime/Slate/Public/Framework/Text/RichTextMarkupProcessing.h, строка 44 · prototype

```
void FDefaultRichTextMarkupWriter::EscapeText(FString & TextToEscape)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556578)

<a id="sym-1561491"></a>

## RunUtils::CalculateTextHitPoint

Source/Runtime/Slate/Public/Framework/Text/RunUtils.h, строка 23 · prototype

```
ETextHitPoint RunUtils::CalculateTextHitPoint(const int32 InIndex,const FTextRange & InTextRange,const TextBiDi::ETextDirection InTextDirection)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556579)

Комментарий исходника

```
Calculate the correct hit-point for the given index, based on the given range and text direction

@param InIndex				The index to calculate the hit-point for
@param InTextRange			The range of text that the index was taken from
@param InTextDirection		The text direction of all the text within the given range

@return The calculated hit-point
```

<a id="sym-1561492"></a>

## RunUtils::CalculateOffsetMeasureRange

Source/Runtime/Slate/Public/Framework/Text/RunUtils.h, строка 34 · prototype

```
FTextRange RunUtils::CalculateOffsetMeasureRange(const int32 InOffset,const FTextRange & InTextRange,const TextBiDi::ETextDirection InTextDirection)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556580)

Комментарий исходника

```
Calculate the range that will measure to the given index, based on the given range and text direction

@param InOffset				The offset value to calculate the range for
@param InTextRange			The range of text to apply the offset to
@param InTextDirection		The text direction of all the text within the given range

@return The calculated measure range
```

<a id="sym-1561493"></a>

## FCachedShapedTextKey::FCachedShapedTextKey

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 16 · function

```
FCachedShapedTextKey::FCachedShapedTextKey(const FTextRange & InTextRange,const float InScale,const FShapedTextContext & InTextContext,const FSlateFontInfo & InFontInfo)
```

AST · строки 16–22

```
17 Инициализирует — : TextRange(InTextRange) , Scale(InScale) , TextContext(InTextContext) , FontInfo(InFontInfo)
21 Пустое тело функции.
```

<a id="sym-1561494"></a>

## FCachedShapedTextKey::operator ==

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 24 · function

```
bool FCachedShapedTextKey::operator ==(const FCachedShapedTextKey & Other) const
```

AST · строки 24–30

```
26 Возвращает TextRange == Other.TextRange && Scale == Other.Scale && TextContext == Other.TextContext && FontInfo.IsIdenticalTo(Other.FontInfo)
```

<a id="sym-1561495"></a>

## FCachedShapedTextKey::operator !=

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 32 · function

```
bool FCachedShapedTextKey::operator !=(const FCachedShapedTextKey & Other) const
```

AST · строки 32–35

```
34 Возвращает !(*this == Other)
```

<a id="sym-1561496"></a>

## GetTypeHash

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 37 · function

```
uint32 GetTypeHash(const FCachedShapedTextKey & Key)
```

AST · строки 37–45

```
39 Объявляет — uint32 KeyHash = 0;
40 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.TextRange))
41 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.Scale))
42 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.TextContext))
43 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.FontInfo))
44 Возвращает KeyHash
```

<a id="sym-1561497"></a>

## FShapedTextCache::Create

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 58 · function

```
FShapedTextCacheRef FShapedTextCache::Create(const TSharedRef<FSlateFontCache> & InFontCache)
```

AST · строки 58–61

```
60 Возвращает MakeShared<FShapedTextCache>(FPrivateToken{}, InFontCache)
```

<a id="sym-1561498"></a>

## FShapedTextCache::FindShapedText

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 70 · prototype

```
FShapedGlyphSequencePtr FShapedTextCache::FindShapedText(const FCachedShapedTextKey & InKey) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556581)

Комментарий исходника

```
Try and find an existing shaped text instance

@param InKey					The key identifying the shaped text instance to find

@return The shaped text instance, or null if it wasn't found or was stale
```

<a id="sym-1561499"></a>

## FShapedTextCache::AddShapedText

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 83 · prototype

```
FShapedGlyphSequenceRef FShapedTextCache::AddShapedText(const FCachedShapedTextKey & InKey,const TCHAR * InText,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces=nullptr)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556582)

Комментарий исходника

```
Add the given shaped text instance to the cache, or generate a new instance and add that based on the parameters provided

@param InKey					The key identifying the shaped text instance to add
@param InText				The text to shape. InKey may specify a sub-section of the entire text
@param InTextDirection		The text direction of all of the text to be shaped. If present we do a unidirectional shape, otherwise we do a bidirectional shape
@param InShapedText			The shaped text instance to add
@param OutLoadingFontFaces	An array (if provided) that keeps track of the unique font faces that are loading for a shaped text during the shaping algorithm.  

@return The shaped text instance
```

<a id="sym-1561500"></a>

## FShapedTextCache::AddShapedText

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 84 · prototype

```
FShapedGlyphSequenceRef FShapedTextCache::AddShapedText(const FCachedShapedTextKey & InKey,const TCHAR * InText,const TextBiDi::ETextDirection InTextDirection,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces=nullptr)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556583)

<a id="sym-1561501"></a>

## FShapedTextCache::AddShapedText

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 85 · prototype

```
FShapedGlyphSequenceRef FShapedTextCache::AddShapedText(const FCachedShapedTextKey & InKey,FShapedGlyphSequenceRef InShapedText)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556584)

<a id="sym-1561502"></a>

## FShapedTextCache::FindOrAddShapedText

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 97 · prototype

```
FShapedGlyphSequenceRef FShapedTextCache::FindOrAddShapedText(const FCachedShapedTextKey & InKey,const TCHAR * InText,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces=nullptr)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556585)

Комментарий исходника

```
Try and find an existing shaped text instance, or add a new entry to the cache if one cannot be found

@param InKey					The key identifying the shaped text instance to find or add
@param InText				The text to shape if we can't find the shaped text in the cache. InKey may specify a sub-section of the entire text
@param InTextDirection		The text direction of all of the text to be shaped. If present we do a unidirectional shape, otherwise we do a bidirectional shape
@param OutLoadingFontFaces	An array (if provided) that keeps track of the unique font faces that are loading for a shaped text during the shaping algorithm.  

@return The shaped text instance
```

<a id="sym-1561503"></a>

## FShapedTextCache::FindOrAddShapedText

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 98 · prototype

```
FShapedGlyphSequenceRef FShapedTextCache::FindOrAddShapedText(const FCachedShapedTextKey & InKey,const TCHAR * InText,const TextBiDi::ETextDirection InTextDirection,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces=nullptr)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556586)

<a id="sym-1561504"></a>

## FShapedTextCache::FindOrAddOverflowEllipsisText

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 106 · prototype

```
FShapedGlyphSequenceRef FShapedTextCache::FindOrAddOverflowEllipsisText(const float InScale,const FShapedTextContext & InTextContext,const FSlateFontInfo & InFontInfo)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556587)

Комментарий исходника

```
Try and find an existing overflow shaped text instance, or add a new entry to the cache if one cannot be found.
The overflow sequence is used to replace characters that are clipped.

@return The shaped text instance
```

<a id="sym-1561505"></a>

## FShapedTextCache::Clear

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 111 · prototype

```
void FShapedTextCache::Clear()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556588)

Комментарий исходника

```
Clear this cache
```

<a id="sym-1561506"></a>

## FShapedTextCache::GetFontCache

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 116 · function

```
TSharedPtr<FSlateFontCache> FShapedTextCache::GetFontCache() const
```

Возвращает результат FontCachePtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает FontCachePtr.Pin()
```

<a id="sym-1561507"></a>

## FShapedTextCache::FPrivateToken::FPrivateToken

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 123 · prototype

```
FShapedTextCache::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561508"></a>

## FShapedTextCache::FShapedTextCache

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 127 · function

```
FShapedTextCache::FShapedTextCache(FPrivateToken,const TSharedRef<FSlateFontCache> & InFontCache)
```

AST · строки 127–130

```
128 Инициализирует — : FontCachePtr(InFontCache)
129 Пустое тело функции.
```

<a id="sym-1561509"></a>

## ShapedTextCacheUtil::MeasureShapedText

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 155 · prototype

```
FVector2D ShapedTextCacheUtil::MeasureShapedText(const FShapedTextCacheRef & InShapedTextCache,const FCachedShapedTextKey & InRunKey,const FTextRange & InMeasureRange,const TCHAR * InText,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces=nullptr)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556589)

Комментарий исходника

```
Measure a sub-section of a run of text

@param InShapedTextCache		The shaped text cache to use
@param InRunKey				The key identifying the cached shaped text for the run
@param InMeasureRange		The range of text that should be measured
@param InText				The text to shape if we can't find the shaped text in the cache. InMeasureRange may specify a sub-section of the entire text
@param OutLoadingFontFaces	An array (if provided) that keeps track of the unique font faces that are loading for a text during shaping.

@return The measured size of the shaped text
```

<a id="sym-1561510"></a>

## ShapedTextCacheUtil::FindCharacterIndexAtOffset

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 168 · prototype

```
int32 ShapedTextCacheUtil::FindCharacterIndexAtOffset(const FShapedTextCacheRef & InShapedTextCache,const FCachedShapedTextKey & InRunKey,const FTextRange & InTextRange,const TCHAR * InText,const int32 InHorizontalOffset)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556590)

Комментарий исходника

```
Find the character index at the specified position in pixels along the string horizontally

@param InShapedTextCache		The shaped text cache to use
@param InRunKey				The key identifying the cached shaped text for the run
@param InTextRange			The range of text that should be extracted into its own shaped glyph sequence
@param InText				The text to shape if we can't find the shaped text in the cache. InTextRange may specify a sub-section of the entire text
@param InHorizontalOffset	The horizontal offset to get the character index for

@return The index of the character closest to the specified horizontal offset
```

<a id="sym-1561511"></a>

## ShapedTextCacheUtil::GetShapedGlyphKerning

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 181 · prototype

```
int8 ShapedTextCacheUtil::GetShapedGlyphKerning(const FShapedTextCacheRef & InShapedTextCache,const FCachedShapedTextKey & InRunKey,const int32 InGlyphIndex,const TCHAR * InText,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces=nullptr)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556591)

Комментарий исходника

```
Get the kerning between two shaped glyphs

@param InShapedTextCache		The shaped text cache to use
@param InRunKey				The key identifying the cached shaped text for the run
@param InGlyphIndex			The index of the glyph to get the kerning for (will get it between the given glyph, and it's next glyph)
@param InText				The text to shape if we can't find the shaped text in the cache. (InGlyphIndex, InGlyphIndex+1) will be the range used
@param OutLoadingFontFaces	An array (if provided) that keeps track of the unique font faces that are loading for a text during shaping.

@return The kerning
```

<a id="sym-1561512"></a>

## ShapedTextCacheUtil::GetShapedTextSubSequence

Source/Runtime/Slate/Public/Framework/Text/ShapedTextCache.h, строка 195 · prototype

```
FShapedGlyphSequenceRef ShapedTextCacheUtil::GetShapedTextSubSequence(const FShapedTextCacheRef & InShapedTextCache,const FCachedShapedTextKey & InRunKey,const FTextRange & InTextRange,const TCHAR * InText,const TextBiDi::ETextDirection InTextDirection,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces=nullptr)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556592)

Комментарий исходника

```
Extract a sub-section of a run of text into its own shaped glyph sequence

@param InShapedTextCache		The shaped text cache to use
@param InRunKey				The key identifying the cached shaped text for the run
@param InTextRange			The range of text that should be extracted into its own shaped glyph sequence
@param InText				The text to shape if we can't find the shaped text in the cache. InTextRange may specify a sub-section of the entire text
@param InTextDirection		The text direction of all of the text to be shaped
@param OutLoadingFontFaces	An array (if provided) that keeps track of the unique font faces that are loading for a text during shaping.

@return The shaped text
```

<a id="sym-1561513"></a>

## FSlateTextLayoutPendingFontFacesLoadingMetaData::SLATE_METADATA_TYPE

Source/Runtime/Slate/Public/Framework/Text/SlateAsyncFontLoadingTypes.h, строка 30 · prototype

```
FSlateTextLayoutPendingFontFacesLoadingMetaData::SLATE_METADATA_TYPE(FSlateTextLayoutPendingFontFacesLoadingMetaData,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1561514"></a>

## FSlateHyperlinkRun::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 27 · prototype

```
FSlateHyperlinkRun::DECLARE_DELEGATE_OneParam(FOnClick,const FMetadata &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClick,const FMetadata &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1561515"></a>

## FSlateHyperlinkRun::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 28 · prototype

```
FSlateHyperlinkRun::DECLARE_DELEGATE_RetVal_OneParam(FText,FOnGetTooltipText,const FMetadata &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnGetTooltipText,const FMetadata &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1561516"></a>

## FSlateHyperlinkRun::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 29 · prototype

```
FSlateHyperlinkRun::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<IToolTip>,FOnGenerateTooltip,const FMetadata &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IToolTip>,FOnGenerateTooltip,const FMetadata &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1561517"></a>

## FSlateHyperlinkRun::FWidgetViewModel::IsPressed

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 37 · function

```
bool FSlateHyperlinkRun::FWidgetViewModel::IsPressed() const
```

AST · строки 37–37

```
37 Возвращает bIsPressed
```

<a id="sym-1561518"></a>

## FSlateHyperlinkRun::FWidgetViewModel::IsHovered

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 38 · function

```
bool FSlateHyperlinkRun::FWidgetViewModel::IsHovered() const
```

AST · строки 38–38

```
38 Возвращает bIsHovered
```

<a id="sym-1561519"></a>

## FSlateHyperlinkRun::FWidgetViewModel::SetIsPressed

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 40 · function

```
void FSlateHyperlinkRun::FWidgetViewModel::SetIsPressed(bool Value)
```

Выполняет присваивание bIsPressed из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в bIsPressed значение Value
```

<a id="sym-1561520"></a>

## FSlateHyperlinkRun::FWidgetViewModel::SetIsHovered

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 41 · function

```
void FSlateHyperlinkRun::FWidgetViewModel::SetIsHovered(bool Value)
```

Выполняет присваивание bIsHovered из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в bIsHovered значение Value
```

<a id="sym-1561521"></a>

## FSlateHyperlinkRun::Create

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 51 · prototype

```
TSharedRef<FSlateHyperlinkRun> FSlateHyperlinkRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick NavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556593)

<a id="sym-1561522"></a>

## FSlateHyperlinkRun::Create

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 53 · prototype

```
TSharedRef<FSlateHyperlinkRun> FSlateHyperlinkRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick NavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556594)

<a id="sym-1561523"></a>

## FSlateHyperlinkRun::~FSlateHyperlinkRun

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 57 · prototype

```
FSlateHyperlinkRun::~FSlateHyperlinkRun()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561524"></a>

## FSlateHyperlinkRun::GetTextRange

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 59 · prototype

```
FTextRange FSlateHyperlinkRun::GetTextRange() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556595)

<a id="sym-1561525"></a>

## FSlateHyperlinkRun::SetTextRange

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 61 · prototype

```
void FSlateHyperlinkRun::SetTextRange(const FTextRange & Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556596)

<a id="sym-1561526"></a>

## FSlateHyperlinkRun::GetBaseLine

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 63 · prototype

```
int16 FSlateHyperlinkRun::GetBaseLine(float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556597)

<a id="sym-1561527"></a>

## FSlateHyperlinkRun::GetMaxHeight

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 65 · prototype

```
int16 FSlateHyperlinkRun::GetMaxHeight(float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556598)

<a id="sym-1561528"></a>

## FSlateHyperlinkRun::Measure

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 67 · prototype

```
FVector2D FSlateHyperlinkRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556599)

<a id="sym-1561529"></a>

## FSlateHyperlinkRun::GetKerning

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 69 · prototype

```
int8 FSlateHyperlinkRun::GetKerning(int32 CurrentIndex,float Scale,const FRunTextContext & TextContext) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556600)

<a id="sym-1561530"></a>

## FSlateHyperlinkRun::GetOutlineSize

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 71 · prototype

```
FVector2d FSlateHyperlinkRun::GetOutlineSize(int32 StartIndex,int32 EndIndex,float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556601)

<a id="sym-1561531"></a>

## FSlateHyperlinkRun::GetShadowSize

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 73 · prototype

```
FVector2d FSlateHyperlinkRun::GetShadowSize(int32 StartIndex,int32 EndIndex,float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556602)

<a id="sym-1561532"></a>

## FSlateHyperlinkRun::CreateBlock

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 75 · prototype

```
TSharedRef<ILayoutBlock> FSlateHyperlinkRun::CreateBlock(int32 StartIndex,int32 EndIndex,FVector2D Size,const FLayoutBlockTextContext & TextContext,const TSharedPtr<IRunRenderer> & Renderer)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556603)

<a id="sym-1561533"></a>

## FSlateHyperlinkRun::OnPaint

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 77 · prototype

```
int32 FSlateHyperlinkRun::OnPaint(const FPaintArgs & PaintArgs,const FTextArgs & TextArgs,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556605)

<a id="sym-1561534"></a>

## FSlateHyperlinkRun::GetChildren

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 79 · prototype

```
const TArray<TSharedRef<SWidget>> & FSlateHyperlinkRun::GetChildren()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556606)

<a id="sym-1561535"></a>

## FSlateHyperlinkRun::ArrangeChildren

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 81 · prototype

```
void FSlateHyperlinkRun::ArrangeChildren(const TSharedRef<ILayoutBlock> & Block,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556607)

<a id="sym-1561536"></a>

## FSlateHyperlinkRun::GetTextIndexAt

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 83 · prototype

```
int32 FSlateHyperlinkRun::GetTextIndexAt(const TSharedRef<ILayoutBlock> & Block,const FVector2D & Location,float Scale,ETextHitPoint * const OutHitPoint=nullptr) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556608)

<a id="sym-1561537"></a>

## FSlateHyperlinkRun::GetLocationAt

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 85 · prototype

```
FVector2D FSlateHyperlinkRun::GetLocationAt(const TSharedRef<ILayoutBlock> & Block,int32 Offset,float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556609)

<a id="sym-1561538"></a>

## FSlateHyperlinkRun::BeginLayout

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 87 · function

```
void FSlateHyperlinkRun::BeginLayout()
```

Передаёт управление Children.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает Children.Empty()
```

<a id="sym-1561539"></a>

## FSlateHyperlinkRun::EndLayout

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 88 · function

```
void FSlateHyperlinkRun::EndLayout()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1561540"></a>

## FSlateHyperlinkRun::Move

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 90 · prototype

```
void FSlateHyperlinkRun::Move(const TSharedRef<FString> & NewText,const FTextRange & NewRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556610)

<a id="sym-1561541"></a>

## FSlateHyperlinkRun::Clone

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 91 · prototype

```
TSharedRef<IRun> FSlateHyperlinkRun::Clone() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556611)

<a id="sym-1561542"></a>

## FSlateHyperlinkRun::AppendTextTo

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 93 · prototype

```
void FSlateHyperlinkRun::AppendTextTo(FString & AppendToText) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556612)

<a id="sym-1561543"></a>

## FSlateHyperlinkRun::AppendTextTo

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 94 · prototype

```
void FSlateHyperlinkRun::AppendTextTo(FString & AppendToText,const FTextRange & PartialRange) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556613)

<a id="sym-1561544"></a>

## FSlateHyperlinkRun::GetRunInfo

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 96 · prototype

```
const FRunInfo & FSlateHyperlinkRun::GetRunInfo() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556614)

<a id="sym-1561545"></a>

## FSlateHyperlinkRun::GetRunAttributes

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 98 · prototype

```
ERunAttributes FSlateHyperlinkRun::GetRunAttributes() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556615)

<a id="sym-1561546"></a>

## FSlateHyperlinkRun::FSlateHyperlinkRun

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 102 · prototype

```
FSlateHyperlinkRun::FSlateHyperlinkRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick InNavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556616)

<a id="sym-1561547"></a>

## FSlateHyperlinkRun::FSlateHyperlinkRun

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 104 · prototype

```
FSlateHyperlinkRun::FSlateHyperlinkRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick InNavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556617)

<a id="sym-1561548"></a>

## FSlateHyperlinkRun::FSlateHyperlinkRun

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 106 · prototype

```
FSlateHyperlinkRun::FSlateHyperlinkRun(const FSlateHyperlinkRun & Run)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556618)

<a id="sym-1561549"></a>

## FSlateHyperlinkRun::OnNavigate

Source/Runtime/Slate/Public/Framework/Text/SlateHyperlinkRun.h, строка 110 · prototype

```
void FSlateHyperlinkRun::OnNavigate()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556604)

<a id="sym-1561550"></a>

## FSlateImageRun::Create

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 25 · prototype

```
TSharedRef<FSlateImageRun> FSlateImageRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FSlateBrush * InImage,const TAttribute<int16> & InBaseline)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556619)

<a id="sym-1561551"></a>

## FSlateImageRun::Create

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 26 · prototype

```
TSharedRef<FSlateImageRun> FSlateImageRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FSlateBrush * InImage,const TAttribute<int16> & InBaseline,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556620)

<a id="sym-1561552"></a>

## FSlateImageRun::Create

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 27 · prototype

```
TSharedRef<FSlateImageRun> FSlateImageRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,FName InDynamicBrushName,const TAttribute<int16> & InBaseline)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556621)

<a id="sym-1561553"></a>

## FSlateImageRun::Create

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 28 · prototype

```
TSharedRef<FSlateImageRun> FSlateImageRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,FName InDynamicBrushName,const TAttribute<int16> & InBaseline,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556622)

<a id="sym-1561554"></a>

## FSlateImageRun::~FSlateImageRun

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 32 · prototype

```
FSlateImageRun::~FSlateImageRun()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556627)

<a id="sym-1561555"></a>

## FSlateImageRun::GetTextRange

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 34 · prototype

```
FTextRange FSlateImageRun::GetTextRange() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556638)

<a id="sym-1561556"></a>

## FSlateImageRun::SetTextRange

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 35 · prototype

```
void FSlateImageRun::SetTextRange(const FTextRange & Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556639)

<a id="sym-1561557"></a>

## FSlateImageRun::GetBaseLine

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 37 · prototype

```
int16 FSlateImageRun::GetBaseLine(float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556637)

<a id="sym-1561558"></a>

## FSlateImageRun::GetMaxHeight

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 38 · prototype

```
int16 FSlateImageRun::GetMaxHeight(float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556636)

<a id="sym-1561559"></a>

## FSlateImageRun::Measure

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 40 · prototype

```
FVector2D FSlateImageRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556635)

<a id="sym-1561560"></a>

## FSlateImageRun::GetKerning

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 42 · prototype

```
int8 FSlateImageRun::GetKerning(int32 CurrentIndex,float Scale,const FRunTextContext & TextContext) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556634)

<a id="sym-1561561"></a>

## FSlateImageRun::CreateBlock

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 44 · prototype

```
TSharedRef<ILayoutBlock> FSlateImageRun::CreateBlock(int32 StartIndex,int32 EndIndex,FVector2D Size,const FLayoutBlockTextContext & TextContext,const TSharedPtr<IRunRenderer> & Renderer)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556633)

<a id="sym-1561562"></a>

## FSlateImageRun::OnPaint

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 46 · prototype

```
int32 FSlateImageRun::OnPaint(const FPaintArgs & PaintArgs,const FTextArgs & TextArgs,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556632)

<a id="sym-1561563"></a>

## FSlateImageRun::GetChildren

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 48 · prototype

```
const TArray<TSharedRef<SWidget>> & FSlateImageRun::GetChildren()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556628)

<a id="sym-1561564"></a>

## FSlateImageRun::ArrangeChildren

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 50 · prototype

```
void FSlateImageRun::ArrangeChildren(const TSharedRef<ILayoutBlock> & Block,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556629)

<a id="sym-1561565"></a>

## FSlateImageRun::GetTextIndexAt

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 52 · prototype

```
int32 FSlateImageRun::GetTextIndexAt(const TSharedRef<ILayoutBlock> & Block,const FVector2D & Location,float Scale,ETextHitPoint * const OutHitPoint=nullptr) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556630)

<a id="sym-1561566"></a>

## FSlateImageRun::GetLocationAt

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 54 · prototype

```
FVector2D FSlateImageRun::GetLocationAt(const TSharedRef<ILayoutBlock> & Block,int32 Offset,float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556631)

<a id="sym-1561567"></a>

## FSlateImageRun::BeginLayout

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 56 · function

```
void FSlateImageRun::BeginLayout()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1561568"></a>

## FSlateImageRun::EndLayout

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 57 · function

```
void FSlateImageRun::EndLayout()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1561569"></a>

## FSlateImageRun::Move

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 59 · prototype

```
void FSlateImageRun::Move(const TSharedRef<FString> & NewText,const FTextRange & NewRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556640)

<a id="sym-1561570"></a>

## FSlateImageRun::Clone

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 60 · prototype

```
TSharedRef<IRun> FSlateImageRun::Clone() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556641)

<a id="sym-1561571"></a>

## FSlateImageRun::AppendTextTo

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 62 · prototype

```
void FSlateImageRun::AppendTextTo(FString & AppendToText) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556642)

<a id="sym-1561572"></a>

## FSlateImageRun::AppendTextTo

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 63 · prototype

```
void FSlateImageRun::AppendTextTo(FString & AppendToText,const FTextRange & PartialRange) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556643)

<a id="sym-1561573"></a>

## FSlateImageRun::GetRunInfo

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 65 · prototype

```
const FRunInfo & FSlateImageRun::GetRunInfo() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556644)

<a id="sym-1561574"></a>

## FSlateImageRun::GetRunAttributes

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 67 · prototype

```
ERunAttributes FSlateImageRun::GetRunAttributes() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556645)

<a id="sym-1561575"></a>

## FSlateImageRun::FSlateImageRun

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 71 · prototype

```
FSlateImageRun::FSlateImageRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FSlateBrush * InImage,const TAttribute<int16> & InBaseline)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556624)

<a id="sym-1561576"></a>

## FSlateImageRun::FSlateImageRun

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 73 · prototype

```
FSlateImageRun::FSlateImageRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FSlateBrush * InImage,const TAttribute<int16> & InBaseline,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556623)

<a id="sym-1561577"></a>

## FSlateImageRun::FSlateImageRun

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 75 · prototype

```
FSlateImageRun::FSlateImageRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,FName InDynamicBrushName,const TAttribute<int16> & InBaseline)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556625)

<a id="sym-1561578"></a>

## FSlateImageRun::FSlateImageRun

Source/Runtime/Slate/Public/Framework/Text/SlateImageRun.h, строка 77 · prototype

```
FSlateImageRun::FSlateImageRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,FName InDynamicBrushName,const TAttribute<int16> & InBaseline,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556626)

<a id="sym-1561579"></a>

## FSlatePasswordRun::Create

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 18 · prototype

```
TSharedRef<FSlatePasswordRun> FSlatePasswordRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & Style)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556646)

<a id="sym-1561580"></a>

## FSlatePasswordRun::Create

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 20 · prototype

```
TSharedRef<FSlatePasswordRun> FSlatePasswordRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & Style,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556647)

<a id="sym-1561581"></a>

## FSlatePasswordRun::~FSlatePasswordRun

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 24 · prototype

```
FSlatePasswordRun::~FSlatePasswordRun()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561582"></a>

## FSlatePasswordRun::Measure

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 26 · prototype

```
FVector2D FSlatePasswordRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556648)

<a id="sym-1561583"></a>

## FSlatePasswordRun::GetKerning

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 27 · prototype

```
int8 FSlatePasswordRun::GetKerning(int32 CurrentIndex,float Scale,const FRunTextContext & TextContext) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556649)

<a id="sym-1561584"></a>

## FSlatePasswordRun::OnPaint

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 29 · prototype

```
int32 FSlatePasswordRun::OnPaint(const FPaintArgs & PaintArgs,const FTextArgs & TextArgs,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556650)

<a id="sym-1561585"></a>

## FSlatePasswordRun::GetTextIndexAt

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 31 · prototype

```
int32 FSlatePasswordRun::GetTextIndexAt(const TSharedRef<ILayoutBlock> & Block,const FVector2D & Location,float Scale,ETextHitPoint * const OutHitPoint=nullptr) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556651)

<a id="sym-1561586"></a>

## FSlatePasswordRun::GetLocationAt

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 33 · prototype

```
FVector2D FSlatePasswordRun::GetLocationAt(const TSharedRef<ILayoutBlock> & Block,int32 Offset,float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556652)

<a id="sym-1561587"></a>

## FSlatePasswordRun::Clone

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 35 · prototype

```
TSharedRef<IRun> FSlatePasswordRun::Clone() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556653)

<a id="sym-1561588"></a>

## FSlatePasswordRun::FSlatePasswordRun

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 39 · prototype

```
FSlatePasswordRun::FSlatePasswordRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556654)

<a id="sym-1561589"></a>

## FSlatePasswordRun::FSlatePasswordRun

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 41 · prototype

```
FSlatePasswordRun::FSlatePasswordRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556655)

<a id="sym-1561590"></a>

## FSlatePasswordRun::FSlatePasswordRun

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 43 · prototype

```
FSlatePasswordRun::FSlatePasswordRun(const FSlatePasswordRun & Run)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556656)

<a id="sym-1561591"></a>

## FSlatePasswordRun::GetPasswordChar

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 45 · prototype

```
TCHAR FSlatePasswordRun::GetPasswordChar()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556657)

<a id="sym-1561592"></a>

## FSlatePasswordRun::BuildPasswordString

Source/Runtime/Slate/Public/Framework/Text/SlatePasswordRun.h, строка 46 · prototype

```
FString FSlatePasswordRun::BuildPasswordString(const int32 InLength)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556658)

<a id="sym-1561593"></a>

## FSlateTextHighlightRunRenderer::Create

Source/Runtime/Slate/Public/Framework/Text/SlateTextHighlightRunRenderer.h, строка 18 · prototype

```
TSharedRef<FSlateTextHighlightRunRenderer> FSlateTextHighlightRunRenderer::Create()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556661)

<a id="sym-1561594"></a>

## FSlateTextHighlightRunRenderer::~FSlateTextHighlightRunRenderer

Source/Runtime/Slate/Public/Framework/Text/SlateTextHighlightRunRenderer.h, строка 20 · prototype

```
FSlateTextHighlightRunRenderer::~FSlateTextHighlightRunRenderer()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561595"></a>

## FSlateTextHighlightRunRenderer::OnPaint

Source/Runtime/Slate/Public/Framework/Text/SlateTextHighlightRunRenderer.h, строка 22 · prototype

```
int32 FSlateTextHighlightRunRenderer::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const TSharedRef<ISlateRun> & Run,const TSharedRef<ILayoutBlock> & Block,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556660)

<a id="sym-1561596"></a>

## FSlateTextHighlightRunRenderer::FSlateTextHighlightRunRenderer

Source/Runtime/Slate/Public/Framework/Text/SlateTextHighlightRunRenderer.h, строка 26 · prototype

```
FSlateTextHighlightRunRenderer::FSlateTextHighlightRunRenderer()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556659)

<a id="sym-1561597"></a>

## FSlateTextLayout::Create

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 22 · prototype

```
TSharedRef<FSlateTextLayout> FSlateTextLayout::Create(SWidget * InOwner,FTextBlockStyle InDefaultTextStyle)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556662)

<a id="sym-1561598"></a>

## FSlateTextLayout::GetChildren

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 24 · prototype

```
FChildren * FSlateTextLayout::GetChildren()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556664)

<a id="sym-1561599"></a>

## FSlateTextLayout::ArrangeChildren

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 26 · prototype

```
void FSlateTextLayout::ArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556665)

<a id="sym-1561600"></a>

## FSlateTextLayout::OnPaint

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 28 · prototype

```
int32 FSlateTextLayout::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556666)

<a id="sym-1561601"></a>

## FSlateTextLayout::EndLayout

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 30 · prototype

```
void FSlateTextLayout::EndLayout()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556670)

<a id="sym-1561602"></a>

## FSlateTextLayout::SetDefaultTextStyle

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 32 · prototype

```
void FSlateTextLayout::SetDefaultTextStyle(FTextBlockStyle InDefaultTextStyle)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556671)

<a id="sym-1561603"></a>

## FSlateTextLayout::GetDefaultTextStyle

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 33 · prototype

```
const FTextBlockStyle & FSlateTextLayout::GetDefaultTextStyle() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556672)

<a id="sym-1561604"></a>

## FSlateTextLayout::SetIsPassword

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 35 · prototype

```
void FSlateTextLayout::SetIsPassword(const TAttribute<bool> & InIsPassword)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556673)

<a id="sym-1561605"></a>

## FSlateTextLayout::SetOnAllFontFacesFinishLoading

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 38 · prototype

```
void FSlateTextLayout::SetOnAllFontFacesFinishLoading(const FSimpleDelegate & InAllFontFacesFinishLoading)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556676)

Комментарий исходника

```
Sets the delegate that is Called when all font faces for the text have finished loading asynchronously.
```

<a id="sym-1561606"></a>

## FSlateTextLayout::GetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 41 · prototype

```
EFontFacesLoadingPaintPolicy FSlateTextLayout::GetFontFacesLoadingPaintPolicy() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556678)

Комментарий исходника

```
Gets the paint policy to be used for text if the font faces are still async loading.
```

<a id="sym-1561607"></a>

## FSlateTextLayout::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 44 · prototype

```
void FSlateTextLayout::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556679)

Комментарий исходника

```
Sets the paint policy to use for text if the font faces are still async loading.
```

<a id="sym-1561608"></a>

## FSlateTextLayout::FSlateTextLayout

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 47 · prototype

```
FSlateTextLayout::FSlateTextLayout(SWidget * InOwner,FTextBlockStyle InDefaultTextStyle)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556663)

<a id="sym-1561609"></a>

## FSlateTextLayout::OnPaintHighlights

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 49 · prototype

```
int32 FSlateTextLayout::OnPaintHighlights(const FPaintArgs & Args,const FTextLayout::FLineView & LineView,const TArray<FLineViewHighlight> & Highlights,const FTextBlockStyle & DefaultTextStyle,const FGeometry & AllottedGeometry,const FSlateRect & ClippingRect,FSlateWindowElementList & OutDrawElements,const int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556669)

<a id="sym-1561610"></a>

## FSlateTextLayout::AggregateChildren

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 51 · prototype

```
void FSlateTextLayout::AggregateChildren()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556674)

<a id="sym-1561611"></a>

## FSlateTextLayout::CreateDefaultTextRun

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 53 · prototype

```
TSharedRef<IRun> FSlateTextLayout::CreateDefaultTextRun(const TSharedRef<FString> & NewText,const FTextRange & NewRange) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556675)

<a id="sym-1561612"></a>

## FSlateTextLayout::HandleAllFontFacesFinishLoading

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayout.h, строка 55 · prototype

```
void FSlateTextLayout::HandleAllFontFacesFinishLoading()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556677)

<a id="sym-1561613"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Slate/Public/Framework/Text/SlateTextLayoutFactory.h, строка 9 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<FSlateTextLayout>,FCreateSlateTextLayout,SWidget *,const FTextBlockStyle &)
```

Явное объявление · строки 9–9

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FSlateTextLayout>,FCreateSlateTextLayout,SWidget *,const FTextBlockStyle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1561614"></a>

## FSlateTextRun::Create

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 21 · prototype

```
TSharedRef<FSlateTextRun> FSlateTextRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & Style)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556680)

<a id="sym-1561615"></a>

## FSlateTextRun::Create

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 23 · prototype

```
TSharedRef<FSlateTextRun> FSlateTextRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & Style,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556681)

<a id="sym-1561616"></a>

## FSlateTextRun::~FSlateTextRun

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 27 · prototype

```
FSlateTextRun::~FSlateTextRun()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561617"></a>

## FSlateTextRun::GetTextRange

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 29 · prototype

```
FTextRange FSlateTextRun::GetTextRange() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556682)

<a id="sym-1561618"></a>

## FSlateTextRun::SetTextRange

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 30 · prototype

```
void FSlateTextRun::SetTextRange(const FTextRange & Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556683)

<a id="sym-1561619"></a>

## FSlateTextRun::GetBaseLine

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 32 · prototype

```
int16 FSlateTextRun::GetBaseLine(float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556684)

<a id="sym-1561620"></a>

## FSlateTextRun::GetMaxHeight

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 33 · prototype

```
int16 FSlateTextRun::GetMaxHeight(float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556685)

<a id="sym-1561621"></a>

## FSlateTextRun::Measure

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 34 · prototype

```
FVector2D FSlateTextRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556686)

<a id="sym-1561622"></a>

## FSlateTextRun::GetKerning

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 35 · prototype

```
int8 FSlateTextRun::GetKerning(int32 CurrentIndex,float Scale,const FRunTextContext & TextContext) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556687)

<a id="sym-1561623"></a>

## FSlateTextRun::GetOutlineSize

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 36 · prototype

```
FVector2d FSlateTextRun::GetOutlineSize(int32 StartIndex,int32 EndIndex,float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556688)

<a id="sym-1561624"></a>

## FSlateTextRun::GetShadowSize

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 37 · prototype

```
FVector2d FSlateTextRun::GetShadowSize(int32 StartIndex,int32 EndIndex,float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556689)

<a id="sym-1561625"></a>

## FSlateTextRun::CreateBlock

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 39 · prototype

```
TSharedRef<ILayoutBlock> FSlateTextRun::CreateBlock(int32 StartIndex,int32 EndIndex,FVector2D Size,const FLayoutBlockTextContext & TextContext,const TSharedPtr<IRunRenderer> & Renderer)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556690)

<a id="sym-1561626"></a>

## FSlateTextRun::OnPaint

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 41 · prototype

```
int32 FSlateTextRun::OnPaint(const FPaintArgs & PaintArgs,const FTextArgs & TextArgs,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556691)

<a id="sym-1561627"></a>

## FSlateTextRun::GetChildren

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 43 · prototype

```
const TArray<TSharedRef<SWidget>> & FSlateTextRun::GetChildren()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556692)

<a id="sym-1561628"></a>

## FSlateTextRun::ArrangeChildren

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 45 · prototype

```
void FSlateTextRun::ArrangeChildren(const TSharedRef<ILayoutBlock> & Block,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556693)

<a id="sym-1561629"></a>

## FSlateTextRun::BeginLayout

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 47 · function

```
void FSlateTextRun::BeginLayout()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1561630"></a>

## FSlateTextRun::EndLayout

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 48 · function

```
void FSlateTextRun::EndLayout()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1561631"></a>

## FSlateTextRun::GetTextIndexAt

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 50 · prototype

```
int32 FSlateTextRun::GetTextIndexAt(const TSharedRef<ILayoutBlock> & Block,const FVector2D & Location,float Scale,ETextHitPoint * const OutHitPoint=nullptr) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556694)

<a id="sym-1561632"></a>

## FSlateTextRun::GetLocationAt

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 52 · prototype

```
FVector2D FSlateTextRun::GetLocationAt(const TSharedRef<ILayoutBlock> & Block,int32 Offset,float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556695)

<a id="sym-1561633"></a>

## FSlateTextRun::Move

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 54 · prototype

```
void FSlateTextRun::Move(const TSharedRef<FString> & NewText,const FTextRange & NewRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556696)

<a id="sym-1561634"></a>

## FSlateTextRun::Clone

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 55 · prototype

```
TSharedRef<IRun> FSlateTextRun::Clone() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556697)

<a id="sym-1561635"></a>

## FSlateTextRun::AppendTextTo

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 57 · prototype

```
void FSlateTextRun::AppendTextTo(FString & Text) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556698)

<a id="sym-1561636"></a>

## FSlateTextRun::AppendTextTo

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 58 · prototype

```
void FSlateTextRun::AppendTextTo(FString & AppendToText,const FTextRange & PartialRange) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556699)

<a id="sym-1561637"></a>

## FSlateTextRun::GetRunInfo

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 60 · prototype

```
const FRunInfo & FSlateTextRun::GetRunInfo() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556700)

<a id="sym-1561638"></a>

## FSlateTextRun::GetRunAttributes

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 62 · prototype

```
ERunAttributes FSlateTextRun::GetRunAttributes() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556701)

<a id="sym-1561639"></a>

## FSlateTextRun::ApplyFontSizeMultiplierOnTextStyle

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 64 · prototype

```
void FSlateTextRun::ApplyFontSizeMultiplierOnTextStyle(float FontSizeMultiplier)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556705)

<a id="sym-1561640"></a>

## FSlateTextRun::FSlateTextRun

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 68 · prototype

```
FSlateTextRun::FSlateTextRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556702)

<a id="sym-1561641"></a>

## FSlateTextRun::FSlateTextRun

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 70 · prototype

```
FSlateTextRun::FSlateTextRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556703)

<a id="sym-1561642"></a>

## FSlateTextRun::FSlateTextRun

Source/Runtime/Slate/Public/Framework/Text/SlateTextRun.h, строка 72 · prototype

```
FSlateTextRun::FSlateTextRun(const FSlateTextRun & Run)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556704)

<a id="sym-1561643"></a>

## ISlateTextLineHighlighter::OnPaint

Source/Runtime/Slate/Public/Framework/Text/SlateTextUnderlineLineHighlighter.h, строка 21 · prototype

```
int32 ISlateTextLineHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556707)

<a id="sym-1561644"></a>

## ISlateTextLineHighlighter::ISlateTextLineHighlighter

Source/Runtime/Slate/Public/Framework/Text/SlateTextUnderlineLineHighlighter.h, строка 26 · prototype

```
ISlateTextLineHighlighter::ISlateTextLineHighlighter(const FSlateBrush & InLineBrush,const FSlateFontInfo & InFontInfo,const FSlateColor InColorAndOpacity,const UE::Slate::FDeprecateVector2DParameter InShadowOffset,const FLinearColor InShadowColorAndOpacity)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556706)

<a id="sym-1561645"></a>

## ISlateTextLineHighlighter::GetLineMetrics

Source/Runtime/Slate/Public/Framework/Text/SlateTextUnderlineLineHighlighter.h, строка 28 · prototype

```
void ISlateTextLineHighlighter::GetLineMetrics(const float InFontScale,int16 & OutLinePos,int16 & OutLineThickness) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561646"></a>

## FSlateTextUnderlineLineHighlighter::Create

Source/Runtime/Slate/Public/Framework/Text/SlateTextUnderlineLineHighlighter.h, строка 50 · prototype

```
TSharedRef<FSlateTextUnderlineLineHighlighter> FSlateTextUnderlineLineHighlighter::Create(const FSlateBrush & InUnderlineBrush,const FSlateFontInfo & InFontInfo,const FSlateColor InColorAndOpacity,const UE::Slate::FDeprecateVector2DParameter InShadowOffset,const FLinearColor InShadowColorAndOpacity)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556709)

<a id="sym-1561647"></a>

## FSlateTextUnderlineLineHighlighter::FSlateTextUnderlineLineHighlighter

Source/Runtime/Slate/Public/Framework/Text/SlateTextUnderlineLineHighlighter.h, строка 53 · prototype

```
FSlateTextUnderlineLineHighlighter::FSlateTextUnderlineLineHighlighter(const FSlateBrush & InUnderlineBrush,const FSlateFontInfo & InFontInfo,const FSlateColor InColorAndOpacity,const UE::Slate::FDeprecateVector2DParameter InShadowOffset,const FLinearColor InShadowColorAndOpacity)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556708)

<a id="sym-1561648"></a>

## FSlateTextUnderlineLineHighlighter::GetLineMetrics

Source/Runtime/Slate/Public/Framework/Text/SlateTextUnderlineLineHighlighter.h, строка 55 · prototype

```
void FSlateTextUnderlineLineHighlighter::GetLineMetrics(const float InFontScale,int16 & OutLinePos,int16 & OutLineThickness) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556710)

<a id="sym-1561649"></a>

## FSlateTextStrikeLineHighlighter::Create

Source/Runtime/Slate/Public/Framework/Text/SlateTextUnderlineLineHighlighter.h, строка 62 · prototype

```
TSharedRef<FSlateTextStrikeLineHighlighter> FSlateTextStrikeLineHighlighter::Create(const FSlateBrush & InUnderlineBrush,const FSlateFontInfo & InFontInfo,const FSlateColor InColorAndOpacity,const UE::Slate::FDeprecateVector2DParameter InShadowOffset,const FLinearColor InShadowColorAndOpacity)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556712)

<a id="sym-1561650"></a>

## FSlateTextStrikeLineHighlighter::FSlateTextStrikeLineHighlighter

Source/Runtime/Slate/Public/Framework/Text/SlateTextUnderlineLineHighlighter.h, строка 65 · prototype

```
FSlateTextStrikeLineHighlighter::FSlateTextStrikeLineHighlighter(const FSlateBrush & InStrikeBrush,const FSlateFontInfo & InFontInfo,const FSlateColor InColorAndOpacity,const UE::Slate::FDeprecateVector2DParameter InShadowOffset,const FLinearColor InShadowColorAndOpacity)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556711)

<a id="sym-1561651"></a>

## FSlateTextStrikeLineHighlighter::GetLineMetrics

Source/Runtime/Slate/Public/Framework/Text/SlateTextUnderlineLineHighlighter.h, строка 67 · prototype

```
void FSlateTextStrikeLineHighlighter::GetLineMetrics(const float InFontScale,int16 & OutLinePos,int16 & OutLineThickness) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556713)

<a id="sym-1561652"></a>

## SlateTextUtils::IsEllipsisPolicy

Source/Runtime/Slate/Public/Framework/Text/SlateTextUtils.h, строка 11 · prototype

```
bool SlateTextUtils::IsEllipsisPolicy(const ETextOverflowPolicy & InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556714)

Комментарий исходника

```
Whether the given InOverflowPolicy is a valid Ellipsis policy
```

<a id="sym-1561653"></a>

## FSlateWidgetRun::FWidgetRunInfo::FWidgetRunInfo

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 30 · function

```
FSlateWidgetRun::FWidgetRunInfo::FWidgetRunInfo(const TSharedRef<SWidget> & InWidget,const TAttribute<int16> & InBaseline,TOptional<FVector2D> InSize=TOptional<FVector2D> ())
```

AST · строки 30–36

```
31 Инициализирует — : Widget( InWidget ) , Baseline( InBaseline ) , Size( InSize )
34 Пустое тело функции.
```

<a id="sym-1561654"></a>

## FSlateWidgetRun::Create

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 39 · prototype

```
TSharedRef<FSlateWidgetRun> FSlateWidgetRun::Create(const TSharedRef<class FTextLayout> & TextLayout,const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FWidgetRunInfo & InWidgetInfo)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556715)

<a id="sym-1561655"></a>

## FSlateWidgetRun::Create

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 41 · prototype

```
TSharedRef<FSlateWidgetRun> FSlateWidgetRun::Create(const TSharedRef<class FTextLayout> & TextLayout,const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FWidgetRunInfo & InWidgetInfo,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556716)

<a id="sym-1561656"></a>

## FSlateWidgetRun::~FSlateWidgetRun

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 43 · prototype

```
FSlateWidgetRun::~FSlateWidgetRun()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561657"></a>

## FSlateWidgetRun::GetTextRange

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 45 · prototype

```
FTextRange FSlateWidgetRun::GetTextRange() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556717)

<a id="sym-1561658"></a>

## FSlateWidgetRun::SetTextRange

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 46 · prototype

```
void FSlateWidgetRun::SetTextRange(const FTextRange & Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556718)

<a id="sym-1561659"></a>

## FSlateWidgetRun::GetBaseLine

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 47 · prototype

```
int16 FSlateWidgetRun::GetBaseLine(float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556719)

<a id="sym-1561660"></a>

## FSlateWidgetRun::GetMaxHeight

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 48 · prototype

```
int16 FSlateWidgetRun::GetMaxHeight(float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556720)

<a id="sym-1561661"></a>

## FSlateWidgetRun::Measure

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 49 · prototype

```
FVector2D FSlateWidgetRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556721)

<a id="sym-1561662"></a>

## FSlateWidgetRun::GetKerning

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 50 · prototype

```
int8 FSlateWidgetRun::GetKerning(int32 CurrentIndex,float Scale,const FRunTextContext & TextContext) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556722)

<a id="sym-1561663"></a>

## FSlateWidgetRun::CreateBlock

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 51 · prototype

```
TSharedRef<ILayoutBlock> FSlateWidgetRun::CreateBlock(int32 StartIndex,int32 EndIndex,FVector2D Size,const FLayoutBlockTextContext & TextContext,const TSharedPtr<IRunRenderer> & Renderer)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556723)

<a id="sym-1561664"></a>

## FSlateWidgetRun::OnPaint

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 52 · prototype

```
int32 FSlateWidgetRun::OnPaint(const FPaintArgs & PaintArgs,const FTextArgs & TextArgs,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556724)

<a id="sym-1561665"></a>

## FSlateWidgetRun::GetChildren

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 53 · prototype

```
const TArray<TSharedRef<SWidget>> & FSlateWidgetRun::GetChildren()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556725)

<a id="sym-1561666"></a>

## FSlateWidgetRun::ArrangeChildren

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 54 · prototype

```
void FSlateWidgetRun::ArrangeChildren(const TSharedRef<ILayoutBlock> & Block,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556726)

<a id="sym-1561667"></a>

## FSlateWidgetRun::GetTextIndexAt

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 55 · prototype

```
int32 FSlateWidgetRun::GetTextIndexAt(const TSharedRef<ILayoutBlock> & Block,const FVector2D & Location,float Scale,ETextHitPoint * const OutHitPoint=nullptr) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556727)

<a id="sym-1561668"></a>

## FSlateWidgetRun::GetLocationAt

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 56 · prototype

```
FVector2D FSlateWidgetRun::GetLocationAt(const TSharedRef<ILayoutBlock> & Block,int32 Offset,float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556728)

<a id="sym-1561669"></a>

## FSlateWidgetRun::BeginLayout

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 57 · function

```
void FSlateWidgetRun::BeginLayout()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1561670"></a>

## FSlateWidgetRun::EndLayout

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 58 · function

```
void FSlateWidgetRun::EndLayout()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1561671"></a>

## FSlateWidgetRun::Move

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 59 · prototype

```
void FSlateWidgetRun::Move(const TSharedRef<FString> & NewText,const FTextRange & NewRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556729)

<a id="sym-1561672"></a>

## FSlateWidgetRun::Clone

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 60 · prototype

```
TSharedRef<IRun> FSlateWidgetRun::Clone() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556730)

<a id="sym-1561673"></a>

## FSlateWidgetRun::AppendTextTo

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 61 · prototype

```
void FSlateWidgetRun::AppendTextTo(FString & Text) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556731)

<a id="sym-1561674"></a>

## FSlateWidgetRun::AppendTextTo

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 62 · prototype

```
void FSlateWidgetRun::AppendTextTo(FString & AppendToText,const FTextRange & PartialRange) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556732)

<a id="sym-1561675"></a>

## FSlateWidgetRun::GetRunInfo

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 63 · prototype

```
const FRunInfo & FSlateWidgetRun::GetRunInfo() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556733)

<a id="sym-1561676"></a>

## FSlateWidgetRun::GetRunAttributes

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 64 · prototype

```
ERunAttributes FSlateWidgetRun::GetRunAttributes() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556734)

<a id="sym-1561677"></a>

## FSlateWidgetRun::FSlateWidgetRun

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 68 · prototype

```
FSlateWidgetRun::FSlateWidgetRun(const TSharedRef<class FTextLayout> & TextLayout,const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FWidgetRunInfo & InWidgetInfo)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556735)

<a id="sym-1561678"></a>

## FSlateWidgetRun::FSlateWidgetRun

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 70 · prototype

```
FSlateWidgetRun::FSlateWidgetRun(const TSharedRef<class FTextLayout> & TextLayout,const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FWidgetRunInfo & InWidgetInfo,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556736)

<a id="sym-1561679"></a>

## FSlateWidgetRun::FSlateWidgetRun

Source/Runtime/Slate/Public/Framework/Text/SlateWidgetRun.h, строка 72 · prototype

```
FSlateWidgetRun::FSlateWidgetRun(const FSlateWidgetRun & Run)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556737)

<a id="sym-1561680"></a>

## FSyntaxHighlighterTextLayoutMarshaller::~FSyntaxHighlighterTextLayoutMarshaller

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 25 · prototype

```
FSyntaxHighlighterTextLayoutMarshaller::~FSyntaxHighlighterTextLayoutMarshaller()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556738)

<a id="sym-1561681"></a>

## FSyntaxHighlighterTextLayoutMarshaller::SetText

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 28 · prototype

```
void FSyntaxHighlighterTextLayoutMarshaller::SetText(const FString & SourceString,FTextLayout & TargetTextLayout)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556739)

Комментарий исходника

```
ITextLayoutMarshaller
```

<a id="sym-1561682"></a>

## FSyntaxHighlighterTextLayoutMarshaller::RequiresLiveUpdate

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 29 · prototype

```
bool FSyntaxHighlighterTextLayoutMarshaller::RequiresLiveUpdate() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556740)

<a id="sym-1561683"></a>

## FSyntaxHighlighterTextLayoutMarshaller::EnableSyntaxHighlighting

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 31 · prototype

```
void FSyntaxHighlighterTextLayoutMarshaller::EnableSyntaxHighlighting(const bool bEnable)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556741)

<a id="sym-1561684"></a>

## FSyntaxHighlighterTextLayoutMarshaller::IsSyntaxHighlightingEnabled

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 32 · prototype

```
bool FSyntaxHighlighterTextLayoutMarshaller::IsSyntaxHighlightingEnabled() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556742)

<a id="sym-1561685"></a>

## FSyntaxHighlighterTextLayoutMarshaller::ParseTokens

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 36 · prototype

```
void FSyntaxHighlighterTextLayoutMarshaller::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561686"></a>

## FSyntaxHighlighterTextLayoutMarshaller::FSyntaxHighlighterTextLayoutMarshaller

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 38 · prototype

```
FSyntaxHighlighterTextLayoutMarshaller::FSyntaxHighlighterTextLayoutMarshaller(TSharedPtr<ISyntaxTokenizer> InTokenizer)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556743)

<a id="sym-1561687"></a>

## FRichTextSyntaxHighlighterTextLayoutMarshaller::FSyntaxTextStyle::FSyntaxTextStyle

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 57 · function

```
FRichTextSyntaxHighlighterTextLayoutMarshaller::FSyntaxTextStyle::FSyntaxTextStyle()
```

AST · строки 57–64

```
58 Инициализирует — : NormalTextStyle(FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.Normal")) , NodeTextStyle(FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.Node")) , NodeAttributeKeyTextStyle(FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.NodeAttributeKey")) , NodeAttribueAssignmentTextStyle(FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.NodeAttribueAssignment")) , NodeAttributeValueTextStyle(FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.NodeAttributeValue"))
63 Пустое тело функции.
```

<a id="sym-1561688"></a>

## FRichTextSyntaxHighlighterTextLayoutMarshaller::FSyntaxTextStyle::FSyntaxTextStyle

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 66 · function

```
FRichTextSyntaxHighlighterTextLayoutMarshaller::FSyntaxTextStyle::FSyntaxTextStyle(const FTextBlockStyle & InNormalTextStyle,const FTextBlockStyle & InNodeTextStyle,const FTextBlockStyle & InNodeAttributeKeyTextStyle,const FTextBlockStyle & InNodeAttribueAssignmentTextStyle,const FTextBlockStyle & InNodeAttributeValueTextStyle)
```

AST · строки 66–73

```
67 Инициализирует — : NormalTextStyle(InNormalTextStyle) , NodeTextStyle(InNodeTextStyle) , NodeAttributeKeyTextStyle(InNodeAttributeKeyTextStyle) , NodeAttribueAssignmentTextStyle(InNodeAttribueAssignmentTextStyle) , NodeAttributeValueTextStyle(InNodeAttributeValueTextStyle)
72 Пустое тело функции.
```

<a id="sym-1561689"></a>

## FRichTextSyntaxHighlighterTextLayoutMarshaller::Create

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 82 · prototype

```
TSharedRef<FRichTextSyntaxHighlighterTextLayoutMarshaller> FRichTextSyntaxHighlighterTextLayoutMarshaller::Create(const FSyntaxTextStyle & InSyntaxTextStyle)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556744)

<a id="sym-1561690"></a>

## FRichTextSyntaxHighlighterTextLayoutMarshaller::~FRichTextSyntaxHighlighterTextLayoutMarshaller

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 84 · prototype

```
FRichTextSyntaxHighlighterTextLayoutMarshaller::~FRichTextSyntaxHighlighterTextLayoutMarshaller()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556745)

<a id="sym-1561691"></a>

## FRichTextSyntaxHighlighterTextLayoutMarshaller::ParseTokens

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 88 · prototype

```
void FRichTextSyntaxHighlighterTextLayoutMarshaller::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556746)

<a id="sym-1561692"></a>

## FRichTextSyntaxHighlighterTextLayoutMarshaller::FRichTextSyntaxHighlighterTextLayoutMarshaller

Source/Runtime/Slate/Public/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.h, строка 90 · prototype

```
FRichTextSyntaxHighlighterTextLayoutMarshaller::FRichTextSyntaxHighlighterTextLayoutMarshaller(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556747)

<a id="sym-1561693"></a>

## ISyntaxTokenizer::FToken::FToken

Source/Runtime/Slate/Public/Framework/Text/SyntaxTokenizer.h, строка 26 · function

```
ISyntaxTokenizer::FToken::FToken(const ETokenType InType,const FTextRange & InRange)
```

AST · строки 26–30

```
27 Инициализирует — : Type(InType) , Range(InRange)
29 Пустое тело функции.
```

<a id="sym-1561694"></a>

## ISyntaxTokenizer::~ISyntaxTokenizer

Source/Runtime/Slate/Public/Framework/Text/SyntaxTokenizer.h, строка 43 · prototype

```
ISyntaxTokenizer::~ISyntaxTokenizer()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561695"></a>

## ISyntaxTokenizer::Process

Source/Runtime/Slate/Public/Framework/Text/SyntaxTokenizer.h, строка 45 · prototype

```
void ISyntaxTokenizer::Process(TArray<FTokenizedLine> & OutTokenizedLines,const FString & Input)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561696"></a>

## FSyntaxTokenizer::FRule::FRule

Source/Runtime/Slate/Public/Framework/Text/SyntaxTokenizer.h, строка 57 · function

```
FSyntaxTokenizer::FRule::FRule(FString InMatchText)
```

AST · строки 57–60

```
58 Инициализирует — : MatchText(MoveTemp(InMatchText))
59 Пустое тело функции.
```

<a id="sym-1561697"></a>

## FSyntaxTokenizer::Create

Source/Runtime/Slate/Public/Framework/Text/SyntaxTokenizer.h, строка 69 · prototype

```
TSharedRef<FSyntaxTokenizer> FSyntaxTokenizer::Create(TArray<FRule> InRules)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556748)

Комментарий исходника

```
Create a new tokenizer which will use the given rules to match syntax tokens
@param InRules Rules to control the tokenizer, processed in-order so the most greedy matches must come first
```

<a id="sym-1561698"></a>

## FSyntaxTokenizer::~FSyntaxTokenizer

Source/Runtime/Slate/Public/Framework/Text/SyntaxTokenizer.h, строка 71 · prototype

```
FSyntaxTokenizer::~FSyntaxTokenizer()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556749)

<a id="sym-1561699"></a>

## FSyntaxTokenizer::Process

Source/Runtime/Slate/Public/Framework/Text/SyntaxTokenizer.h, строка 73 · prototype

```
void FSyntaxTokenizer::Process(TArray<FTokenizedLine> & OutTokenizedLines,const FString & Input)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556750)

<a id="sym-1561700"></a>

## FSyntaxTokenizer::FSyntaxTokenizer

Source/Runtime/Slate/Public/Framework/Text/SyntaxTokenizer.h, строка 77 · prototype

```
FSyntaxTokenizer::FSyntaxTokenizer(TArray<FRule> InRules)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556751)

<a id="sym-1561701"></a>

## FSyntaxTokenizer::TokenizeLineRanges

Source/Runtime/Slate/Public/Framework/Text/SyntaxTokenizer.h, строка 79 · prototype

```
void FSyntaxTokenizer::TokenizeLineRanges(const FString & Input,const TArray<FTextRange> & LineRanges,TArray<FTokenizedLine> & OutTokenizedLines)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556752)

<a id="sym-1561702"></a>

## FWidgetDecorator::Create

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 23 · prototype

```
TSharedRef<FWidgetDecorator> FWidgetDecorator::Create(FString InRunName,const FCreateWidget & InCreateWidgetDelegate)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556753)

<a id="sym-1561703"></a>

## FWidgetDecorator::~FWidgetDecorator

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 24 · prototype

```
FWidgetDecorator::~FWidgetDecorator()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561704"></a>

## FWidgetDecorator::Supports

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 28 · prototype

```
bool FWidgetDecorator::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556755)

<a id="sym-1561705"></a>

## FWidgetDecorator::Create

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 30 · prototype

```
TSharedRef<ISlateRun> FWidgetDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556756)

<a id="sym-1561706"></a>

## FWidgetDecorator::FWidgetDecorator

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 34 · prototype

```
FWidgetDecorator::FWidgetDecorator(FString InRunName,const FCreateWidget & InCreateWidgetDelegate)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556754)

<a id="sym-1561707"></a>

## FImageDecorator::Create

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 46 · prototype

```
TSharedRef<FImageDecorator> FImageDecorator::Create(FString InRunName,const ISlateStyle * const InOverrideStyle=NULL)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556757)

<a id="sym-1561708"></a>

## FImageDecorator::~FImageDecorator

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 47 · prototype

```
FImageDecorator::~FImageDecorator()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561709"></a>

## FImageDecorator::Supports

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 51 · prototype

```
bool FImageDecorator::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556759)

<a id="sym-1561710"></a>

## FImageDecorator::Create

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 53 · prototype

```
TSharedRef<ISlateRun> FImageDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556760)

<a id="sym-1561711"></a>

## FImageDecorator::FImageDecorator

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 57 · prototype

```
FImageDecorator::FImageDecorator(FString InRunName,const ISlateStyle * const InOverrideStyle)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556758)

<a id="sym-1561712"></a>

## FHyperlinkDecorator::Create

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 69 · prototype

```
TSharedRef<FHyperlinkDecorator> FHyperlinkDecorator::Create(FString Id,const FSlateHyperlinkRun::FOnClick & NavigateDelegate,const FSlateHyperlinkRun::FOnGetTooltipText & InToolTipTextDelegate=FSlateHyperlinkRun::FOnGetTooltipText (),const FSlateHyperlinkRun::FOnGenerateTooltip & InToolTipDelegate=FSlateHyperlinkRun::FOnGenerateTooltip ())
```

[Разбор связанной реализации](symbols-1557.md#sym-1556761)

<a id="sym-1561713"></a>

## FHyperlinkDecorator::~FHyperlinkDecorator

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 70 · prototype

```
FHyperlinkDecorator::~FHyperlinkDecorator()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561714"></a>

## FHyperlinkDecorator::Supports

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 74 · prototype

```
bool FHyperlinkDecorator::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556763)

<a id="sym-1561715"></a>

## FHyperlinkDecorator::Create

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 76 · prototype

```
TSharedRef<ISlateRun> FHyperlinkDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556764)

<a id="sym-1561716"></a>

## FHyperlinkDecorator::FHyperlinkDecorator

Source/Runtime/Slate/Public/Framework/Text/TextDecorators.h, строка 80 · prototype

```
FHyperlinkDecorator::FHyperlinkDecorator(FString InId,const FSlateHyperlinkRun::FOnClick & InNavigateDelegate,const FSlateHyperlinkRun::FOnGetTooltipText & InToolTipTextDelegate,const FSlateHyperlinkRun::FOnGenerateTooltip & InToolTipDelegate)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556762)

<a id="sym-1561717"></a>

## GetDefaultTextFlowDirection

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 96 · prototype

```
ETextFlowDirection GetDefaultTextFlowDirection()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556771)

Комментарий исходника

```
Get the default text flow direction (from the "Slate.DefaultTextFlowDirection" CVar)
```

<a id="sym-1561718"></a>

## FTextLocation::FTextLocation

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 102 · function

```
FTextLocation::FTextLocation(const int32 InLineIndex=0,const int32 InOffset=0)
```

AST · строки 102–107

```
103 Инициализирует — : LineIndex( InLineIndex ) , Offset( InOffset )
105 Пустое тело функции.
```

<a id="sym-1561719"></a>

## FTextLocation::FTextLocation

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 109 · function

```
FTextLocation::FTextLocation(const FTextLocation & InLocation,const int32 InOffset)
```

AST · строки 109–114

```
110 Инициализирует — : LineIndex( InLocation.GetLineIndex() ) , Offset(FMath::Max(InLocation.GetOffset() + InOffset, 0))
112 Пустое тело функции.
```

<a id="sym-1561720"></a>

## FTextLocation::operator ==

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 116 · function

```
bool FTextLocation::operator ==(const FTextLocation & Other) const
```

AST · строки 116–121

```
118 Возвращает LineIndex == Other.LineIndex && Offset == Other.Offset
```

<a id="sym-1561721"></a>

## FTextLocation::operator !=

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 123 · function

```
bool FTextLocation::operator !=(const FTextLocation & Other) const
```

AST · строки 123–128

```
125 Возвращает LineIndex != Other.LineIndex || Offset != Other.Offset
```

<a id="sym-1561722"></a>

## FTextLocation::operator <

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 130 · function

```
bool FTextLocation::operator <(const FTextLocation & Other) const
```

AST · строки 130–133

```
132 Возвращает this->LineIndex < Other.LineIndex || (this->LineIndex == Other.LineIndex && this->Offset < Other.Offset)
```

<a id="sym-1561723"></a>

## FTextLocation::GetLineIndex

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 135 · function

```
int32 FTextLocation::GetLineIndex() const
```

AST · строки 135–135

```
135 Возвращает LineIndex
```

<a id="sym-1561724"></a>

## FTextLocation::GetOffset

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 136 · function

```
int32 FTextLocation::GetOffset() const
```

AST · строки 136–136

```
136 Возвращает Offset
```

<a id="sym-1561725"></a>

## FTextLocation::IsValid

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 137 · function

```
bool FTextLocation::IsValid() const
```

AST · строки 137–137

```
137 Возвращает LineIndex != INDEX_NONE && Offset != INDEX_NONE
```

<a id="sym-1561726"></a>

## GetTypeHash

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 139 · function

```
uint32 GetTypeHash(const FTextLocation & InSubject)
```

Возвращает результат HashCombine с аргументами InSubject.LineIndex, InSubject.Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает HashCombine(InSubject.LineIndex, InSubject.Offset)
```

<a id="sym-1561727"></a>

## FTextSelection::FTextSelection

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 160 · function

```
FTextSelection::FTextSelection()
```

AST · строки 160–164

```
161 Инициализирует — : LocationA(INDEX_NONE) , LocationB(INDEX_NONE)
163 Пустое тело функции.
```

<a id="sym-1561728"></a>

## FTextSelection::FTextSelection

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 166 · function

```
FTextSelection::FTextSelection(const FTextLocation & InLocationA,const FTextLocation & InLocationB)
```

AST · строки 166–170

```
167 Инициализирует — : LocationA(InLocationA) , LocationB(InLocationB)
169 Пустое тело функции.
```

<a id="sym-1561729"></a>

## FTextSelection::GetBeginning

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 172 · function

```
const FTextLocation & FTextSelection::GetBeginning() const
```

Границы Ctags · строки 172–189

```
174 Если (LocationA.GetLineIndex() == LocationB.GetLineIndex())
176   Если (LocationA.GetOffset() < LocationB.GetOffset())
178     Возвращает LocationA
181   Возвращает LocationB
183 Иначе
183   Если (LocationA.GetLineIndex() < LocationB.GetLineIndex())
185     Возвращает LocationA
188 Возвращает LocationB
```

<a id="sym-1561730"></a>

## FTextSelection::GetEnd

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 191 · function

```
const FTextLocation & FTextSelection::GetEnd() const
```

Границы Ctags · строки 191–208

```
193 Если (LocationA.GetLineIndex() == LocationB.GetLineIndex())
195   Если (LocationA.GetOffset() > LocationB.GetOffset())
197     Возвращает LocationA
200   Возвращает LocationB
202 Иначе
202   Если (LocationA.GetLineIndex() > LocationB.GetLineIndex())
204     Возвращает LocationA
207 Возвращает LocationB
```

<a id="sym-1561731"></a>

## FTextLayout::FRunModel::FRunModel

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 251 · prototype

```
FTextLayout::FRunModel::FRunModel(const TSharedRef<IRun> & InRun)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556877)

<a id="sym-1561732"></a>

## FTextLayout::FRunModel::GetRun

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 255 · prototype

```
TSharedRef<IRun> FTextLayout::FRunModel::GetRun() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556876)

<a id="sym-1561733"></a>

## FTextLayout::FRunModel::BeginLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 257 · prototype

```
void FTextLayout::FRunModel::BeginLayout()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556875)

<a id="sym-1561734"></a>

## FTextLayout::FRunModel::EndLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 258 · prototype

```
void FTextLayout::FRunModel::EndLayout()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556874)

<a id="sym-1561735"></a>

## FTextLayout::FRunModel::GetTextRange

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 260 · prototype

```
FTextRange FTextLayout::FRunModel::GetTextRange() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556872)

<a id="sym-1561736"></a>

## FTextLayout::FRunModel::SetTextRange

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 261 · prototype

```
void FTextLayout::FRunModel::SetTextRange(const FTextRange & Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556873)

<a id="sym-1561737"></a>

## FTextLayout::FRunModel::GetBaseLine

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 263 · prototype

```
int16 FTextLayout::FRunModel::GetBaseLine(float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556871)

<a id="sym-1561738"></a>

## FTextLayout::FRunModel::GetMaxHeight

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 264 · prototype

```
int16 FTextLayout::FRunModel::GetMaxHeight(float Scale) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556870)

<a id="sym-1561739"></a>

## FTextLayout::FRunModel::Measure

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 266 · prototype

```
FVector2D FTextLayout::FRunModel::Measure(int32 BeginIndex,int32 EndIndex,float Scale,const FRunTextContext & InTextContext)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556869)

<a id="sym-1561740"></a>

## FTextLayout::FRunModel::GetKerning

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 268 · prototype

```
int8 FTextLayout::FRunModel::GetKerning(int32 CurrentIndex,float Scale,const FRunTextContext & InTextContext)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556868)

<a id="sym-1561741"></a>

## FTextLayout::FRunModel::BinarySearchForBeginIndex

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 270 · prototype

```
int32 FTextLayout::FRunModel::BinarySearchForBeginIndex(const TArray<FTextRange> & Ranges,int32 BeginIndex)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556867)

<a id="sym-1561742"></a>

## FTextLayout::FRunModel::BinarySearchForEndIndex

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 272 · prototype

```
int32 FTextLayout::FRunModel::BinarySearchForEndIndex(const TArray<FTextRange> & Ranges,int32 RangeBeginIndex,int32 EndIndex)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556866)

<a id="sym-1561743"></a>

## FTextLayout::FRunModel::CreateBlock

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 274 · prototype

```
TSharedRef<ILayoutBlock> FTextLayout::FRunModel::CreateBlock(const FBlockDefinition & BlockDefine,float InScale,const FLayoutBlockTextContext & InTextContext) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556865)

<a id="sym-1561744"></a>

## FTextLayout::FRunModel::ClearCache

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 276 · prototype

```
void FTextLayout::FRunModel::ClearCache()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556862)

<a id="sym-1561745"></a>

## FTextLayout::FRunModel::AppendTextTo

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 278 · prototype

```
void FTextLayout::FRunModel::AppendTextTo(FString & Text) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556863)

<a id="sym-1561746"></a>

## FTextLayout::FRunModel::AppendTextTo

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 279 · prototype

```
void FTextLayout::FRunModel::AppendTextTo(FString & Text,const FTextRange & Range) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556864)

<a id="sym-1561747"></a>

## FTextLayout::FLineModel::FLineModel

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 305 · prototype

```
FTextLayout::FLineModel::FLineModel(const TSharedRef<FString> & InText)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556861)

<a id="sym-1561748"></a>

## FTextLayout::FTextOffsetLocations::TextLocationToOffset

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 347 · prototype

```
int32 FTextLayout::FTextOffsetLocations::TextLocationToOffset(const FTextLocation & InLocation) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556878)

<a id="sym-1561749"></a>

## FTextLayout::FTextOffsetLocations::OffsetToTextLocation

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 348 · prototype

```
FTextLocation FTextLayout::FTextOffsetLocations::OffsetToTextLocation(const int32 InOffset) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556879)

<a id="sym-1561750"></a>

## FTextLayout::FTextOffsetLocations::GetTextLength

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 349 · prototype

```
int32 FTextLayout::FTextOffsetLocations::GetTextLength() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556880)

<a id="sym-1561751"></a>

## FTextLayout::FTextOffsetLocations::FOffsetEntry::FOffsetEntry

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 354 · function

```
FTextLayout::FTextOffsetLocations::FOffsetEntry::FOffsetEntry(const int32 InFlatStringIndex,const int32 InDocumentLineLength)
```

AST · строки 354–358

```
355 Инициализирует — : FlatStringIndex(InFlatStringIndex) , DocumentLineLength(InDocumentLineLength)
357 Пустое тело функции.
```

<a id="sym-1561752"></a>

## FTextLayout::~FTextLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 375 · prototype

```
FTextLayout::~FTextLayout()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556860)

<a id="sym-1561753"></a>

## FTextLayout::GetLineViews

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 377 · function

```
const TArray<FTextLayout::FLineView> & FTextLayout::GetLineViews() const
```

Границы Ctags · строки 377–377

```
377 Возвращает LineViews
```

<a id="sym-1561754"></a>

## FTextLayout::GetLineModels

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 378 · function

```
const TArray<FTextLayout::FLineModel> & FTextLayout::GetLineModels() const
```

Границы Ctags · строки 378–378

```
378 Возвращает LineModels
```

<a id="sym-1561755"></a>

## FTextLayout::GetSize

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 384 · prototype

```
FVector2D FTextLayout::GetSize() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556855)

Комментарий исходника

```
Get the size of the text layout, including any lines which extend beyond the wrapping boundaries (eg, lines with lots of trailing whitespace, or lines with no break candidates)
@note This value is unscaled
```

<a id="sym-1561756"></a>

## FTextLayout::GetViewSize

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 389 · prototype

```
FVector2D FTextLayout::GetViewSize() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556856)

Комментарий исходника

```
Get the size of the text layout that can actually be seen from the parent widget
```

<a id="sym-1561757"></a>

## FTextLayout::GetDrawSize

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 395 · prototype

```
FVector2D FTextLayout::GetDrawSize() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556857)

Комментарий исходника

```
Get the size of the text layout, including any lines which extend beyond the wrapping boundaries (eg, lines with lots of trailing whitespace, or lines with no break candidates)
@note This value is scaled
```

<a id="sym-1561758"></a>

## FTextLayout::GetWrappedSize

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 401 · prototype

```
FVector2D FTextLayout::GetWrappedSize() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556858)

Комментарий исходника

```
Get the size of the text layout after the text has been wrapped, and including the first piece of trailing whitespace for any given soft-wrapped line
@note This value is unscaled
```

<a id="sym-1561759"></a>

## FTextLayout::GetWrappedDrawSize

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 407 · prototype

```
FVector2D FTextLayout::GetWrappedDrawSize() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556859)

Комментарий исходника

```
Get the size of the text layout after the text has been wrapped, and including the first piece of trailing whitespace for any given soft-wrapped line
@note This value is scaled
```

<a id="sym-1561760"></a>

## FTextLayout::GetWrappingWidth

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 409 · function

```
float FTextLayout::GetWrappingWidth() const
```

AST · строки 409–409

```
409 Возвращает WrappingWidth
```

<a id="sym-1561761"></a>

## FTextLayout::SetWrappingWidth

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 410 · prototype

```
void FTextLayout::SetWrappingWidth(float Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556851)

<a id="sym-1561762"></a>

## FTextLayout::GetWrappingPolicy

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 412 · function

```
ETextWrappingPolicy FTextLayout::GetWrappingPolicy() const
```

AST · строки 412–412

```
412 Возвращает WrappingPolicy
```

<a id="sym-1561763"></a>

## FTextLayout::SetWrappingPolicy

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 413 · prototype

```
void FTextLayout::SetWrappingPolicy(ETextWrappingPolicy Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556852)

<a id="sym-1561764"></a>

## FTextLayout::GetLineHeightPercentage

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 415 · function

```
float FTextLayout::GetLineHeightPercentage() const
```

AST · строки 415–415

```
415 Возвращает LineHeightPercentage
```

<a id="sym-1561765"></a>

## FTextLayout::SetLineHeightPercentage

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 416 · prototype

```
void FTextLayout::SetLineHeightPercentage(float Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556849)

<a id="sym-1561766"></a>

## FTextLayout::GetApplyLineHeightToBottomLine

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 418 · function

```
bool FTextLayout::GetApplyLineHeightToBottomLine() const
```

AST · строки 418–418

```
418 Возвращает ApplyLineHeightToBottomLine
```

<a id="sym-1561767"></a>

## FTextLayout::SetApplyLineHeightToBottomLine

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 419 · prototype

```
void FTextLayout::SetApplyLineHeightToBottomLine(bool Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556850)

<a id="sym-1561768"></a>

## FTextLayout::GetJustification

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 421 · function

```
ETextJustify::Type FTextLayout::GetJustification() const
```

AST · строки 421–421

```
421 Возвращает Justification
```

<a id="sym-1561769"></a>

## FTextLayout::SetJustification

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 422 · prototype

```
void FTextLayout::SetJustification(ETextJustify::Type Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556847)

<a id="sym-1561770"></a>

## FTextLayout::GetVisualJustification

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 425 · prototype

```
ETextJustify::Type FTextLayout::GetVisualJustification() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556848)

Комментарий исходника

```
Get the visual justification for this document (based on the visual justification used by the first line of text)
```

<a id="sym-1561771"></a>

## FTextLayout::GetTransformPolicy

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 428 · function

```
ETextTransformPolicy FTextLayout::GetTransformPolicy() const
```

AST · строки 428–428

```
428 Возвращает TransformPolicy
```

<a id="sym-1561772"></a>

## FTextLayout::SetTransformPolicy

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 429 · prototype

```
void FTextLayout::SetTransformPolicy(ETextTransformPolicy Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556853)

<a id="sym-1561773"></a>

## FTextLayout::GetScale

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 431 · function

```
float FTextLayout::GetScale() const
```

AST · строки 431–431

```
431 Возвращает Scale
```

<a id="sym-1561774"></a>

## FTextLayout::SetScale

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 432 · prototype

```
void FTextLayout::SetScale(float Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556843)

<a id="sym-1561775"></a>

## FTextLayout::GetTextShapingMethod

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 434 · function

```
ETextShapingMethod FTextLayout::GetTextShapingMethod() const
```

AST · строки 434–434

```
434 Возвращает TextShapingMethod
```

<a id="sym-1561776"></a>

## FTextLayout::SetTextShapingMethod

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 435 · prototype

```
void FTextLayout::SetTextShapingMethod(const ETextShapingMethod InTextShapingMethod)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556844)

<a id="sym-1561777"></a>

## FTextLayout::GetTextFlowDirection

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 437 · function

```
ETextFlowDirection FTextLayout::GetTextFlowDirection() const
```

AST · строки 437–437

```
437 Возвращает TextFlowDirection
```

<a id="sym-1561778"></a>

## FTextLayout::SetTextFlowDirection

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 438 · prototype

```
void FTextLayout::SetTextFlowDirection(const ETextFlowDirection InTextFlowDirection)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556845)

<a id="sym-1561779"></a>

## FTextLayout::SetTextOverflowPolicy

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 440 · prototype

```
void FTextLayout::SetTextOverflowPolicy(const TOptional<ETextOverflowPolicy> InTextOverflowPolicy)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556846)

<a id="sym-1561780"></a>

## FTextLayout::GetMargin

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 442 · function

```
FMargin FTextLayout::GetMargin() const
```

AST · строки 442–442

```
442 Возвращает Margin
```

<a id="sym-1561781"></a>

## FTextLayout::SetMargin

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 443 · prototype

```
void FTextLayout::SetMargin(const FMargin & InMargin)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556842)

<a id="sym-1561782"></a>

## FTextLayout::SetVisibleRegion

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 445 · prototype

```
void FTextLayout::SetVisibleRegion(const FVector2D & InViewSize,const FVector2D & InScrollOffset)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556840)

<a id="sym-1561783"></a>

## FTextLayout::SetLineBreakIterator

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 448 · prototype

```
void FTextLayout::SetLineBreakIterator(TSharedPtr<IBreakIterator> InLineBreakIterator)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556841)

Комментарий исходника

```
Set the iterator to use to detect appropriate soft-wrapping points for lines (or null to go back to using the default)
```

<a id="sym-1561784"></a>

## FTextLayout::SetDebugSourceInfo

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 451 · prototype

```
void FTextLayout::SetDebugSourceInfo(const TAttribute<FString> & InDebugSourceInfo)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556854)

Комментарий исходника

```
Set the information used to help identify who owns this text layout in the case of an error
```

<a id="sym-1561785"></a>

## FTextLayout::ClearLines

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 453 · prototype

```
void FTextLayout::ClearLines()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556827)

<a id="sym-1561786"></a>

## FTextLayout::FNewLineData::FNewLineData

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 457 · function

```
FTextLayout::FNewLineData::FNewLineData(TSharedRef<FString> InText,TArray<TSharedRef<IRun>> InRuns)
```

AST · строки 457–461

```
458 Инициализирует — : Text(MoveTemp(InText)) , Runs(MoveTemp(InRuns))
460 Пустое тело функции.
```

<a id="sym-1561787"></a>

## FTextLayout::AddLine

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 467 · prototype

```
void FTextLayout::AddLine(const FNewLineData & NewLine)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556825)

<a id="sym-1561788"></a>

## FTextLayout::AddLines

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 469 · prototype

```
void FTextLayout::AddLines(const TArray<FNewLineData> & NewLines)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556826)

<a id="sym-1561789"></a>

## FTextLayout::ClearRunRenderers

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 474 · prototype

```
void FTextLayout::ClearRunRenderers()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556806)

Комментарий исходника

```
Clears all run renderers
```

<a id="sym-1561790"></a>

## FTextLayout::SetRunRenderers

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 479 · prototype

```
void FTextLayout::SetRunRenderers(const TArray<FTextRunRenderer> & Renderers)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556807)

Комментарий исходника

```
Replaces the current set of run renderers with the provided renderers.
```

<a id="sym-1561791"></a>

## FTextLayout::AddRunRenderer

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 484 · prototype

```
void FTextLayout::AddRunRenderer(const FTextRunRenderer & Renderer)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556808)

Комментарий исходника

```
Adds a single run renderer to the existing set of renderers.
```

<a id="sym-1561792"></a>

## FTextLayout::RemoveRunRenderer

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 489 · prototype

```
void FTextLayout::RemoveRunRenderer(const FTextRunRenderer & Renderer)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556809)

Комментарий исходника

```
Removes a single run renderer to the existing set of renderers.
```

<a id="sym-1561793"></a>

## FTextLayout::ClearLineHighlights

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 494 · prototype

```
void FTextLayout::ClearLineHighlights()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556810)

Комментарий исходника

```
Clears all line highlights
```

<a id="sym-1561794"></a>

## FTextLayout::SetLineHighlights

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 499 · prototype

```
void FTextLayout::SetLineHighlights(const TArray<FTextLineHighlight> & Highlights)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556811)

Комментарий исходника

```
Replaces the current set of line highlights with the provided highlights.
```

<a id="sym-1561795"></a>

## FTextLayout::AddLineHighlight

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 504 · prototype

```
void FTextLayout::AddLineHighlight(const FTextLineHighlight & Highlight)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556812)

Комментарий исходника

```
Adds a single line highlight to the existing set of highlights.
```

<a id="sym-1561796"></a>

## FTextLayout::RemoveLineHighlight

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 509 · prototype

```
void FTextLayout::RemoveLineHighlight(const FTextLineHighlight & Highlight)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556813)

Комментарий исходника

```
Removes a single line highlight to the existing set of highlights.
```

<a id="sym-1561797"></a>

## FTextLayout::UpdateIfNeeded

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 514 · prototype

```
void FTextLayout::UpdateIfNeeded()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556800)

Комментарий исходника

```
Updates the TextLayout's if any changes have occurred since the last update.
```

<a id="sym-1561798"></a>

## FTextLayout::UpdateLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 516 · prototype

```
void FTextLayout::UpdateLayout()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556801)

<a id="sym-1561799"></a>

## FTextLayout::UpdateHighlights

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 518 · prototype

```
void FTextLayout::UpdateHighlights()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556802)

<a id="sym-1561800"></a>

## FTextLayout::DirtyRunLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 520 · prototype

```
void FTextLayout::DirtyRunLayout(const TSharedRef<const IRun> & Run)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556803)

<a id="sym-1561801"></a>

## FTextLayout::DirtyLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 522 · prototype

```
void FTextLayout::DirtyLayout()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556804)

<a id="sym-1561802"></a>

## FTextLayout::IsLayoutDirty

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 524 · prototype

```
bool FTextLayout::IsLayoutDirty() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556805)

<a id="sym-1561803"></a>

## FTextLayout::GetLineViewIndexForTextLocation

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 526 · prototype

```
int32 FTextLayout::GetLineViewIndexForTextLocation(const TArray<FTextLayout::FLineView> & LineViews,const FTextLocation & Location,const bool bPerformInclusiveBoundsCheck) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556815)

<a id="sym-1561804"></a>

## FTextLayout::GetTextLocationAt

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 531 · prototype

```
FTextLocation FTextLayout::GetTextLocationAt(const FVector2D & Relative,ETextHitPoint * const OutHitPoint=nullptr) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556816)

<a id="sym-1561805"></a>

## FTextLayout::GetTextLocationAt

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 533 · prototype

```
FTextLocation FTextLayout::GetTextLocationAt(const FLineView & LineView,const FVector2D & Relative,ETextHitPoint * const OutHitPoint=nullptr) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556814)

<a id="sym-1561806"></a>

## FTextLayout::GetLocationAt

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 535 · prototype

```
FVector2D FTextLayout::GetLocationAt(const FTextLocation & Location,const bool bPerformInclusiveBoundsCheck) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556817)

<a id="sym-1561807"></a>

## FTextLayout::SplitLineAt

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 537 · prototype

```
bool FTextLayout::SplitLineAt(const FTextLocation & Location)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556822)

<a id="sym-1561808"></a>

## FTextLayout::JoinLineWithNextLine

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 539 · prototype

```
bool FTextLayout::JoinLineWithNextLine(int32 LineIndex)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556821)

<a id="sym-1561809"></a>

## FTextLayout::InsertAt

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 541 · prototype

```
bool FTextLayout::InsertAt(const FTextLocation & Location,TCHAR Character)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556818)

<a id="sym-1561810"></a>

## FTextLayout::InsertAt

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 543 · prototype

```
bool FTextLayout::InsertAt(const FTextLocation & Location,const FString & Text)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556819)

<a id="sym-1561811"></a>

## FTextLayout::InsertAt

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 545 · prototype

```
bool FTextLayout::InsertAt(const FTextLocation & Location,TSharedRef<IRun> InRun,const bool bAlwaysKeepRightRun=false)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556820)

<a id="sym-1561812"></a>

## FTextLayout::RemoveAt

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 547 · prototype

```
bool FTextLayout::RemoveAt(const FTextLocation & Location,int32 Count=1)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556823)

<a id="sym-1561813"></a>

## FTextLayout::RemoveLine

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 549 · prototype

```
bool FTextLayout::RemoveLine(int32 LineIndex)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556824)

<a id="sym-1561814"></a>

## FTextLayout::IsEmpty

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 551 · prototype

```
bool FTextLayout::IsEmpty() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556828)

<a id="sym-1561815"></a>

## FTextLayout::GetLineCount

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 553 · prototype

```
int32 FTextLayout::GetLineCount() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556829)

<a id="sym-1561816"></a>

## FTextLayout::GetAsText

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 555 · prototype

```
void FTextLayout::GetAsText(FString & DisplayText,FTextOffsetLocations * const OutTextOffsetLocations=nullptr) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556830)

<a id="sym-1561817"></a>

## FTextLayout::GetAsText

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 557 · prototype

```
void FTextLayout::GetAsText(FText & DisplayText,FTextOffsetLocations * const OutTextOffsetLocations=nullptr) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556831)

<a id="sym-1561818"></a>

## FTextLayout::GetTextOffsetLocations

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 560 · prototype

```
void FTextLayout::GetTextOffsetLocations(FTextOffsetLocations & OutTextOffsetLocations) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556832)

Комментарий исходника

```
Constructs an array containing the mappings between the text that would be returned by GetAsText, and the internal FTextLocation points used within this text layout
```

<a id="sym-1561819"></a>

## FTextLayout::GetSelectionAsText

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 562 · prototype

```
void FTextLayout::GetSelectionAsText(FString & DisplayText,const FTextSelection & Selection) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556836)

<a id="sym-1561820"></a>

## FTextLayout::GetGraphemeAt

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 564 · prototype

```
FTextSelection FTextLayout::GetGraphemeAt(const FTextLocation & Location) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556837)

<a id="sym-1561821"></a>

## FTextLayout::GetWordAt

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 566 · prototype

```
FTextSelection FTextLayout::GetWordAt(const FTextLocation & Location) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556838)

<a id="sym-1561822"></a>

## FTextLayout::AreAnyFontFacesLoading

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 569 · prototype

```
bool FTextLayout::AreAnyFontFacesLoading() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556839)

Комментарий исходника

```
Returns true if there are any font faces that are currently loading for the text layout . Else returns false.
```

<a id="sym-1561823"></a>

## FTextLayout::FTextLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 572 · prototype

```
FTextLayout::FTextLayout()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556799)

<a id="sym-1561824"></a>

## FTextLayout::CalculateTextDirection

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 578 · prototype

```
void FTextLayout::CalculateTextDirection()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556791)

Комментарий исходника

```
Calculates the text direction for each line based upon the current shaping method and document flow direction
When changing the shaping method, or document flow direction, all the lines need to be dirtied (see DirtyAllLineModels(ELineModelDirtyState::TextBaseDirection))
```

<a id="sym-1561825"></a>

## FTextLayout::CalculateLineTextDirection

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 583 · prototype

```
void FTextLayout::CalculateLineTextDirection(FLineModel & LineModel) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556792)

Комментарий исходника

```
Calculates the text direction for the given line based upon the current shaping method and document flow direction
```

<a id="sym-1561826"></a>

## FTextLayout::CalculateLineViewVisualJustification

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 588 · prototype

```
ETextJustify::Type FTextLayout::CalculateLineViewVisualJustification(const FLineView & LineView) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556793)

Комментарий исходника

```
Calculates the visual justification for the given line view
```

<a id="sym-1561827"></a>

## FTextLayout::CreateWrappingCache

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 595 · prototype

```
void FTextLayout::CreateWrappingCache()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556794)

Комментарий исходника

```
Create the wrapping cache for the current text based upon the current scale
Each line keeps its own cached state, so needs to be cleared when changing the text within a line
When changing the scale, all the lines need to be cleared (see DirtyAllLineModels(ELineModelDirtyState::WrappingInformation))
```

<a id="sym-1561828"></a>

## FTextLayout::CreateLineWrappingCache

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 600 · prototype

```
void FTextLayout::CreateLineWrappingCache(FLineModel & LineModel)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556795)

Комментарий исходника

```
Create the wrapping cache for the given line based upon the current scale
```

<a id="sym-1561829"></a>

## FTextLayout::FlushTextShapingCache

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 605 · prototype

```
void FTextLayout::FlushTextShapingCache()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556796)

Комментарий исходника

```
Flushes the text shaping cache for each line
```

<a id="sym-1561830"></a>

## FTextLayout::FlushLineTextShapingCache

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 610 · prototype

```
void FTextLayout::FlushLineTextShapingCache(FLineModel & LineModel)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556797)

Комментарий исходника

```
Flushes the text shaping cache for the given line
```

<a id="sym-1561831"></a>

## FTextLayout::DirtyAllLineModels

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 615 · prototype

```
void FTextLayout::DirtyAllLineModels(const ELineModelDirtyState::Flags InDirtyFlags)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556798)

Комментарий исходника

```
Set the given dirty flags on all line models in this layout
```

<a id="sym-1561832"></a>

## FTextLayout::ClearView

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 620 · prototype

```
void FTextLayout::ClearView()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556788)

Комментарий исходника

```
Clears the current layouts view information.
```

<a id="sym-1561833"></a>

## FTextLayout::TransformLineText

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 626 · prototype

```
void FTextLayout::TransformLineText(FLineModel & LineModel) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556789)

Комментарий исходника

```
Transform the given line model text based on the active transform policy.
@note This is destructive to the model text!
```

<a id="sym-1561834"></a>

## FTextLayout::BeginLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 631 · prototype

```
void FTextLayout::BeginLayout()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556786)

Комментарий исходника

```
Notifies all Runs that we are beginning to generate a new layout.
```

<a id="sym-1561835"></a>

## FTextLayout::BeginLineLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 636 · prototype

```
void FTextLayout::BeginLineLayout(FLineModel & LineModel)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556787)

Комментарий исходника

```
Notifies all Runs on the given line is beginning to have a new layout generated.
```

<a id="sym-1561836"></a>

## FTextLayout::EndLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 641 · prototype

```
void FTextLayout::EndLayout()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556784)

Комментарий исходника

```
Notifies all Runs that the layout has finished generating.
```

<a id="sym-1561837"></a>

## FTextLayout::EndLineLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 646 · prototype

```
void FTextLayout::EndLineLayout(FLineModel & LineModel)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556785)

Комментарий исходника

```
Notifies all Runs on the given line has finished having a new layout generated.
```

<a id="sym-1561838"></a>

## FTextLayout::CreateDefaultTextRun

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 651 · prototype

```
TSharedRef<IRun> FTextLayout::CreateDefaultTextRun(const TSharedRef<FString> & NewText,const FTextRange & NewRange) const
```

Явное объявление · строки 651–651

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561839"></a>

## FTextLayout::HandleAllFontFacesFinishLoading

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 656 · function

```
void FTextLayout::HandleAllFontFacesFinishLoading()
```

AST · строки 656–656

```
656 Пустое тело функции.
```

<a id="sym-1561840"></a>

## FTextLayout::GetWrappingDrawWidth

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 659 · prototype

```
float FTextLayout::GetWrappingDrawWidth() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556777)

<a id="sym-1561841"></a>

## FTextLayout::FlowLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 661 · prototype

```
void FTextLayout::FlowLayout()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556778)

<a id="sym-1561842"></a>

## FTextLayout::MarginLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 662 · prototype

```
void FTextLayout::MarginLayout()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556779)

<a id="sym-1561843"></a>

## FTextLayout::FlowLineLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 664 · prototype

```
void FTextLayout::FlowLineLayout(const int32 LineModelIndex,const float WrappingDrawWidth,TArray<TSharedRef<ILayoutBlock>> & SoftLine)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556780)

<a id="sym-1561844"></a>

## FTextLayout::FlowHighlights

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 666 · prototype

```
void FTextLayout::FlowHighlights()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556781)

<a id="sym-1561845"></a>

## FTextLayout::JustifyLayout

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 668 · prototype

```
void FTextLayout::JustifyLayout()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556776)

<a id="sym-1561846"></a>

## FTextLayout::CreateLineViewBlocks

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 670 · prototype

```
void FTextLayout::CreateLineViewBlocks(int32 LineModelIndex,const int32 StopIndex,const float WrappedLineWidth,const TOptional<float> & JustificationWidth,int32 & OutRunIndex,int32 & OutRendererIndex,int32 & OutPreviousBlockEnd,TArray<TSharedRef<ILayoutBlock>> & OutSoftLine)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556773)

<a id="sym-1561847"></a>

## FTextLayout::CreateBreakCandidate

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 672 · prototype

```
FBreakCandidate FTextLayout::CreateBreakCandidate(int32 & OutRunIndex,FLineModel & Line,int32 PreviousBreak,int32 CurrentBreak)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556772)

<a id="sym-1561848"></a>

## FTextLayout::GetAsTextAndOffsets

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 674 · prototype

```
void FTextLayout::GetAsTextAndOffsets(FString * const OutDisplayText,FTextOffsetLocations * const OutTextOffsetLocations) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556833)

<a id="sym-1561849"></a>

## FTextLayout::GetAsTextAndOffsets

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 677 · prototype

```
void FTextLayout::GetAsTextAndOffsets(FString * const OutDisplayText,FTextOffsetLocations * const OutTextOffsetLocations,const TCHAR * LineTerminatorOverride) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556834)

<a id="sym-1561850"></a>

## FTextLayout::FTextLayoutSize::FTextLayoutSize

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 695 · function

```
FTextLayout::FTextLayoutSize::FTextLayoutSize()
```

AST · строки 695–700

```
696 Инициализирует — : DrawWidth(0.0f) , WrappedWidth(0.0f) , Height(0.0f)
699 Пустое тело функции.
```

<a id="sym-1561851"></a>

## FTextLayout::FTextLayoutSize::GetDrawSize

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 702 · function

```
FVector2D FTextLayout::FTextLayoutSize::GetDrawSize() const
```

Возвращает результат FVector2D с аргументами DrawWidth, Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает FVector2D(DrawWidth, Height)
```

<a id="sym-1561852"></a>

## FTextLayout::FTextLayoutSize::GetWrappedSize

Source/Runtime/Slate/Public/Framework/Text/TextLayout.h, строка 707 · function

```
FVector2D FTextLayout::FTextLayoutSize::GetWrappedSize() const
```

Возвращает результат FVector2D с аргументами WrappedWidth, Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–710

```
709 Возвращает FVector2D(WrappedWidth, Height)
```

<a id="sym-1561853"></a>

## FTextLineHighlight::FTextLineHighlight

Source/Runtime/Slate/Public/Framework/Text/TextLineHighlight.h, строка 10 · function

```
FTextLineHighlight::FTextLineHighlight(int32 InLineIndex,const FTextRange & InRange,int32 InZOrder,const TSharedRef<ILineHighlighter> & InHighlighter)
```

AST · строки 10–17

```
11 Инициализирует — : LineIndex( InLineIndex ) , Range( InRange ) , ZOrder( InZOrder ) , Highlighter( InHighlighter )
15 Пустое тело функции.
```

<a id="sym-1561854"></a>

## FTextLineHighlight::operator ==

Source/Runtime/Slate/Public/Framework/Text/TextLineHighlight.h, строка 19 · function

```
bool FTextLineHighlight::operator ==(const FTextLineHighlight & Other) const
```

AST · строки 19–25

```
21 Возвращает LineIndex == Other.LineIndex && Range == Other.Range && ZOrder == Other.ZOrder && Highlighter == Other.Highlighter
```

<a id="sym-1561855"></a>

## FTextLineHighlight::operator !=

Source/Runtime/Slate/Public/Framework/Text/TextLineHighlight.h, строка 27 · function

```
bool FTextLineHighlight::operator !=(const FTextLineHighlight & Other) const
```

AST · строки 27–33

```
29 Возвращает LineIndex != Other.LineIndex || Range != Other.Range || ZOrder != Other.ZOrder || Highlighter != Other.Highlighter
```

<a id="sym-1561856"></a>

## TextRangeHeaderDeprecatedWarning

Source/Runtime/Slate/Public/Framework/Text/TextRange.h, строка 9 · function

```
void TextRangeHeaderDeprecatedWarning()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1561857"></a>

## TriggerTextRangeHeaderDeprecatedWarning

Source/Runtime/Slate/Public/Framework/Text/TextRange.h, строка 13 · function

```
void TriggerTextRangeHeaderDeprecatedWarning()
```

Передаёт управление TextRangeHeaderDeprecatedWarning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает TextRangeHeaderDeprecatedWarning()
```

<a id="sym-1561858"></a>

## FTextRunRenderer::FTextRunRenderer

Source/Runtime/Slate/Public/Framework/Text/TextRunRenderer.h, строка 10 · function

```
FTextRunRenderer::FTextRunRenderer(int32 InLineIndex,const FTextRange & InRange,const TSharedRef<IRunRenderer> & InRenderer)
```

AST · строки 10–16

```
11 Инициализирует — : LineIndex( InLineIndex ) , Range( InRange ) , Renderer( InRenderer )
14 Пустое тело функции.
```

<a id="sym-1561859"></a>

## FTextRunRenderer::operator ==

Source/Runtime/Slate/Public/Framework/Text/TextRunRenderer.h, строка 18 · function

```
bool FTextRunRenderer::operator ==(const FTextRunRenderer & Other) const
```

AST · строки 18–23

```
20 Возвращает LineIndex == Other.LineIndex && Range == Other.Range && Renderer == Other.Renderer
```

<a id="sym-1561860"></a>

## FTextRunRenderer::operator !=

Source/Runtime/Slate/Public/Framework/Text/TextRunRenderer.h, строка 25 · function

```
bool FTextRunRenderer::operator !=(const FTextRunRenderer & Other) const
```

AST · строки 25–30

```
27 Возвращает LineIndex != Other.LineIndex || Range != Other.Range || Renderer != Other.Renderer
```

<a id="sym-1561861"></a>

## FWidgetLayoutBlock::Create

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 13 · function

```
TSharedRef<FWidgetLayoutBlock> FWidgetLayoutBlock::Create(const TSharedRef<IRun> & InRun,const TSharedRef<SWidget> & InWidget,const FTextRange & InRange,FVector2D InSize,const FLayoutBlockTextContext & InTextContext,const TSharedPtr<IRunRenderer> & InRenderer)
```

AST · строки 13–16

```
15 Возвращает MakeShareable( new FWidgetLayoutBlock( InRun, InWidget, InRange, InSize, InTextContext, InRenderer ) )
```

<a id="sym-1561862"></a>

## FWidgetLayoutBlock::~FWidgetLayoutBlock

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 18 · prototype

```
FWidgetLayoutBlock::~FWidgetLayoutBlock()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1561863"></a>

## FWidgetLayoutBlock::GetRun

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 20 · function

```
TSharedRef<IRun> FWidgetLayoutBlock::GetRun() const
```

AST · строки 20–20

```
20 Возвращает Run
```

<a id="sym-1561864"></a>

## FWidgetLayoutBlock::GetTextRange

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 22 · function

```
FTextRange FWidgetLayoutBlock::GetTextRange() const
```

AST · строки 22–22

```
22 Возвращает Range
```

<a id="sym-1561865"></a>

## FWidgetLayoutBlock::GetSize

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 24 · function

```
FVector2D FWidgetLayoutBlock::GetSize() const
```

AST · строки 24–24

```
24 Возвращает Size
```

<a id="sym-1561866"></a>

## FWidgetLayoutBlock::GetTextContext

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 26 · function

```
FLayoutBlockTextContext FWidgetLayoutBlock::GetTextContext() const
```

AST · строки 26–26

```
26 Возвращает TextContext
```

<a id="sym-1561867"></a>

## FWidgetLayoutBlock::GetRenderer

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 28 · function

```
TSharedPtr<IRunRenderer> FWidgetLayoutBlock::GetRenderer() const
```

AST · строки 28–28

```
28 Возвращает Renderer
```

<a id="sym-1561868"></a>

## FWidgetLayoutBlock::GetWidget

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 30 · function

```
TSharedRef<SWidget> FWidgetLayoutBlock::GetWidget() const
```

AST · строки 30–30

```
30 Возвращает Widget
```

<a id="sym-1561869"></a>

## FWidgetLayoutBlock::SetLocationOffset

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 32 · function

```
void FWidgetLayoutBlock::SetLocationOffset(const FVector2D & InLocationOffset)
```

Выполняет присваивание LocationOffset из InLocationOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в LocationOffset значение InLocationOffset
```

<a id="sym-1561870"></a>

## FWidgetLayoutBlock::GetLocationOffset

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 33 · function

```
FVector2D FWidgetLayoutBlock::GetLocationOffset() const
```

AST · строки 33–33

```
33 Возвращает LocationOffset
```

<a id="sym-1561871"></a>

## FWidgetLayoutBlock::Create

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 37 · function

```
TSharedRef<FWidgetLayoutBlock> FWidgetLayoutBlock::Create(const FWidgetLayoutBlock & Block)
```

AST · строки 37–40

```
39 Возвращает MakeShareable( new FWidgetLayoutBlock( Block ) )
```

<a id="sym-1561872"></a>

## FWidgetLayoutBlock::FWidgetLayoutBlock

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 42 · function

```
FWidgetLayoutBlock::FWidgetLayoutBlock(const TSharedRef<IRun> & InRun,const TSharedRef<SWidget> & InWidget,const FTextRange & InRange,FVector2D InSize,const FLayoutBlockTextContext & InTextContext,const TSharedPtr<IRunRenderer> & InRenderer)
```

AST · строки 42–52

```
43 Инициализирует — : Run( InRun ) , Widget( InWidget ) , Range( InRange ) , Size( InSize ) , LocationOffset( ForceInitToZero ) , TextContext( InTextContext ) , Renderer( InRenderer )
50 Пустое тело функции.
```

<a id="sym-1561873"></a>

## FWidgetLayoutBlock::FWidgetLayoutBlock

Source/Runtime/Slate/Public/Framework/Text/WidgetLayoutBlock.h, строка 54 · function

```
FWidgetLayoutBlock::FWidgetLayoutBlock(const FWidgetLayoutBlock & Block)
```

AST · строки 54–64

```
55 Инициализирует — : Run( Block.Run ) , Widget( Block.Widget ) , Range( Block.Range ) , Size( Block.Size ) , LocationOffset( ForceInitToZero ) , TextContext( Block.TextContext ) , Renderer( Block.Renderer )
62 Пустое тело функции.
```

<a id="sym-1561874"></a>

## ITypedTableView::Private_UsesSelectorFocus

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 55 · prototype

```
bool ITypedTableView::Private_UsesSelectorFocus() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561875"></a>

## ITypedTableView::Private_HasSelectorFocus

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 64 · prototype

```
bool ITypedTableView::Private_HasSelectorFocus(const ItemType & TheItem) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561876"></a>

## ITypedTableView::Private_IsItemSelected

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 73 · prototype

```
bool ITypedTableView::Private_IsItemSelected(const ItemType & TheItem) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561877"></a>

## ITypedTableView::Private_IsItemSelectableOrNavigable

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 82 · prototype

```
bool ITypedTableView::Private_IsItemSelectableOrNavigable(const ItemType & TheItem) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561878"></a>

## ITypedTableView::Private_IsItemHighlighted

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 91 · prototype

```
bool ITypedTableView::Private_IsItemHighlighted(const ItemType & TheItem) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561879"></a>

## ITypedTableView::Private_SetItemSelection

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 100 · prototype

```
void ITypedTableView::Private_SetItemSelection(ItemType TheItem,bool bShouldBeSelected,bool bWasUserDirected=false)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561880"></a>

## ITypedTableView::Private_ClearSelection

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 105 · prototype

```
void ITypedTableView::Private_ClearSelection()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561881"></a>

## ITypedTableView::Private_SelectRangeFromCurrentTo

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 113 · prototype

```
void ITypedTableView::Private_SelectRangeFromCurrentTo(ItemType SelectorItem)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561882"></a>

## ITypedTableView::Private_SignalSelectionChanged

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 121 · prototype

```
void ITypedTableView::Private_SignalSelectionChanged(ESelectInfo::Type SelectInfo)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561883"></a>

## ITypedTableView::Private_ItemFromWidget

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 130 · prototype

```
const TObjectPtrWrapTypeOf<ItemType> * ITypedTableView::Private_ItemFromWidget(const ITableRow * TheWidget) const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561884"></a>

## ITypedTableView::Private_SetItemExpansion

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 138 · prototype

```
void ITypedTableView::Private_SetItemExpansion(ItemType TheItem,bool bShouldBeExpanded)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561885"></a>

## ITypedTableView::Private_OnExpanderArrowShiftClicked

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 146 · prototype

```
void ITypedTableView::Private_OnExpanderArrowShiftClicked(ItemType TheItem,bool bShouldBeExpanded)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561886"></a>

## ITypedTableView::Private_IsItemExpanded

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 153 · prototype

```
bool ITypedTableView::Private_IsItemExpanded(const ItemType & TheItem) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561887"></a>

## ITypedTableView::Private_DoesItemHaveChildren

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 160 · prototype

```
bool ITypedTableView::Private_DoesItemHaveChildren(int32 ItemIndexInList) const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561888"></a>

## ITypedTableView::Private_GetNumSelectedItems

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 163 · prototype

```
int32 ITypedTableView::Private_GetNumSelectedItems() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561889"></a>

## ITypedTableView::Private_SetItemHighlighted

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 171 · prototype

```
void ITypedTableView::Private_SetItemHighlighted(ItemType TheItem,bool bShouldBeHighlighted)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561890"></a>

## ITypedTableView::Private_ClearHighlightedItems

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 176 · prototype

```
void ITypedTableView::Private_ClearHighlightedItems()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561891"></a>

## ITypedTableView::Private_GetNestingDepth

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 183 · prototype

```
int32 ITypedTableView::Private_GetNestingDepth(int32 ItemIndexInList) const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561892"></a>

## ITypedTableView::Private_GetWiresNeededByDepth

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 189 · prototype

```
const TBitArray<> & ITypedTableView::Private_GetWiresNeededByDepth(int32 ItemIndexInList) const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561893"></a>

## ITypedTableView::Private_IsLastChild

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 192 · prototype

```
bool ITypedTableView::Private_IsLastChild(int32 ItemIndexInList) const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561894"></a>

## ITypedTableView::Private_OnItemRightClicked

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 195 · prototype

```
void ITypedTableView::Private_OnItemRightClicked(ItemType TheItem,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561895"></a>

## ITypedTableView::Private_OnItemClicked

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 198 · prototype

```
bool ITypedTableView::Private_OnItemClicked(ItemType TheItem)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561896"></a>

## ITypedTableView::Private_OnItemDoubleClicked

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 201 · prototype

```
bool ITypedTableView::Private_OnItemDoubleClicked(ItemType TheItem)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561897"></a>

## ITypedTableView::Private_GetSelectionMode

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 204 · prototype

```
ESelectionMode::Type ITypedTableView::Private_GetSelectionMode() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561898"></a>

## ITypedTableView::Private_GetOrientation

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 207 · prototype

```
EOrientation ITypedTableView::Private_GetOrientation() const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561899"></a>

## ITypedTableView::Private_IsPendingRefresh

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 210 · prototype

```
bool ITypedTableView::Private_IsPendingRefresh() const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561900"></a>

## ITypedTableView::GetSelectedItems

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 213 · prototype

```
TArray<ItemType> ITypedTableView::GetSelectedItems() const
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561901"></a>

## ITypedTableView::WidgetFromItem

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 222 · prototype

```
TSharedPtr<ITableRow> ITypedTableView::WidgetFromItem(const ItemType & InItem) const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561902"></a>

## ITypedTableView::GetTableViewMode

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 225 · prototype

```
ETableViewMode::Type ITypedTableView::GetTableViewMode() const
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561903"></a>

## ITypedTableView::AsWidget

Source/Runtime/Slate/Public/Framework/Views/ITypedTableView.h, строка 228 · prototype

```
TSharedRef<SWidget> ITypedTableView::AsWidget()
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561904"></a>

## ITableViewMetadata::SLATE_METADATA_TYPE

Source/Runtime/Slate/Public/Framework/Views/TableViewMetadata.h, строка 12 · prototype

```
ITableViewMetadata::SLATE_METADATA_TYPE(ITableViewMetadata,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1561905"></a>

## ITableViewMetadata::GatherSelectedRows

Source/Runtime/Slate/Public/Framework/Views/TableViewMetadata.h, строка 15 · prototype

```
TArray<TSharedPtr<ITableRow>> ITableViewMetadata::GatherSelectedRows() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1561906"></a>

## TTableViewMetadata::SLATE_METADATA_TYPE

Source/Runtime/Slate/Public/Framework/Views/TableViewMetadata.h, строка 22 · prototype

```
TTableViewMetadata::SLATE_METADATA_TYPE(TTableViewMetadata,ITableViewMetadata)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1561907"></a>

## TTableViewMetadata::TTableViewMetadata

Source/Runtime/Slate/Public/Framework/Views/TableViewMetadata.h, строка 24 · function

```
TTableViewMetadata::TTableViewMetadata(TSharedRef<ITypedTableView<ItemType>> InOwnerTableView)
```

AST · строки 24–26

```
25 Инициализирует — : OwnerTableView(InOwnerTableView)
26 Пустое тело функции.
```

<a id="sym-1561908"></a>

## TTableViewMetadata::GatherSelectedRows

Source/Runtime/Slate/Public/Framework/Views/TableViewMetadata.h, строка 28 · function

```
TArray<TSharedPtr<ITableRow>> TTableViewMetadata::GatherSelectedRows() const
```

AST · строки 28–42

```
30 Объявляет — TArray<TSharedPtr<ITableRow>> SelectedRows;
31 Если (TSharedPtr<ITypedTableView<ItemType>> PinnedTableView = OwnerTableView.Pin())
33   Перебор — for (const ItemType& Item : PinnedTableView->GetSelectedItems())
35     Если (TSharedPtr<ITableRow> TableRow = PinnedTableView->WidgetFromItem(Item))
37       Вызывает SelectedRows.Add(TableRow)
41 Возвращает SelectedRows
```

<a id="sym-1561909"></a>

## TListTypeTraits::AddReferencedObjects

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 139 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<TSharedPtr<T>> &,TSet<TSharedPtr<T>> &,TMap<const U *,TSharedPtr<T>> &)
```

AST · строки 139–144

```
143 Пустое тело функции.
```

<a id="sym-1561910"></a>

## TListTypeTraits::IsPtrValid

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 146 · function

```
bool TListTypeTraits::IsPtrValid(const TSharedPtr<T> & InPtr)
```

Возвращает результат InPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает InPtr.IsValid()
```

<a id="sym-1561911"></a>

## TListTypeTraits::ResetPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 151 · function

```
void TListTypeTraits::ResetPtr(TSharedPtr<T> & InPtr)
```

Передаёт управление InPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает InPtr.Reset()
```

<a id="sym-1561912"></a>

## TListTypeTraits::MakeNullPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 156 · function

```
TSharedPtr<T> TListTypeTraits::MakeNullPtr()
```

AST · строки 156–159

```
158 Возвращает TSharedPtr<T>(nullptr)
```

<a id="sym-1561913"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 161 · function

```
TSharedPtr<T> TListTypeTraits::NullableItemTypeConvertToItemType(const TSharedPtr<T> & InPtr)
```

AST · строки 161–164

```
163 Возвращает InPtr
```

<a id="sym-1561914"></a>

## TListTypeTraits::DebugDump

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 166 · function

```
FString TListTypeTraits::DebugDump(TSharedPtr<T> InPtr)
```

AST с фрагментами · строки 166–169

```
168 Возвращает InPtr.IsValid() ? FString::Printf(TEXT("0x%08" UPTRINT_x_FMT), (UPTRINT)InPtr.Get()) : FString("nullptr")
```

<a id="sym-1561915"></a>

## TListTypeTraits::AddReferencedObjects

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 185 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<TSharedPtr<T,ESPMode::ThreadSafe>> &,TSet<TSharedPtr<T,ESPMode::ThreadSafe>> &,TMap<const U *,TSharedPtr<T,ESPMode::ThreadSafe>> & WidgetToItemMap)
```

AST · строки 185–190

```
189 Пустое тело функции.
```

<a id="sym-1561916"></a>

## TListTypeTraits::IsPtrValid

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 192 · function

```
bool TListTypeTraits::IsPtrValid(const TSharedPtr<T,ESPMode::ThreadSafe> & InPtr)
```

Возвращает результат InPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает InPtr.IsValid()
```

<a id="sym-1561917"></a>

## TListTypeTraits::ResetPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 197 · function

```
void TListTypeTraits::ResetPtr(TSharedPtr<T,ESPMode::ThreadSafe> & InPtr)
```

Передаёт управление InPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает InPtr.Reset()
```

<a id="sym-1561918"></a>

## TListTypeTraits::MakeNullPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 202 · function

```
TSharedPtr<T,ESPMode::ThreadSafe> TListTypeTraits::MakeNullPtr()
```

AST · строки 202–205

```
204 Возвращает TSharedPtr<T, ESPMode::ThreadSafe>(nullptr)
```

<a id="sym-1561919"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 207 · function

```
TSharedPtr<T,ESPMode::ThreadSafe> TListTypeTraits::NullableItemTypeConvertToItemType(const TSharedPtr<T,ESPMode::ThreadSafe> & InPtr)
```

AST · строки 207–210

```
209 Возвращает InPtr
```

<a id="sym-1561920"></a>

## TListTypeTraits::DebugDump

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 212 · function

```
FString TListTypeTraits::DebugDump(TSharedPtr<T,ESPMode::ThreadSafe> InPtr)
```

AST с фрагментами · строки 212–215

```
214 Возвращает InPtr.IsValid() ? FString::Printf(TEXT("0x%08" UPTRINT_x_FMT), (UPTRINT)InPtr.Get()) : FString("nullptr")
```

<a id="sym-1561921"></a>

## TListTypeTraits::AddReferencedObjects

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 231 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<TSharedRef<T>> &,TSet<TSharedRef<T>> &,TMap<const U *,TSharedRef<T>> &)
```

AST · строки 231–236

```
235 Пустое тело функции.
```

<a id="sym-1561922"></a>

## TListTypeTraits::IsPtrValid

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 238 · function

```
bool TListTypeTraits::IsPtrValid(const TSharedPtr<T> & InPtr)
```

Возвращает результат InPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает InPtr.IsValid()
```

<a id="sym-1561923"></a>

## TListTypeTraits::ResetPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 243 · function

```
void TListTypeTraits::ResetPtr(TSharedPtr<T> & InPtr)
```

Передаёт управление InPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает InPtr.Reset()
```

<a id="sym-1561924"></a>

## TListTypeTraits::MakeNullPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 248 · function

```
TSharedPtr<T> TListTypeTraits::MakeNullPtr()
```

AST · строки 248–251

```
250 Возвращает TSharedPtr<T>(nullptr)
```

<a id="sym-1561925"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 253 · function

```
TSharedRef<T> TListTypeTraits::NullableItemTypeConvertToItemType(const TSharedPtr<T> & InPtr)
```

Возвращает результат InPtr.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает InPtr.ToSharedRef()
```

<a id="sym-1561926"></a>

## TListTypeTraits::DebugDump

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 258 · function

```
FString TListTypeTraits::DebugDump(TSharedRef<T> InPtr)
```

AST с фрагментами · строки 258–261

```
260 Возвращает FString::Printf(TEXT("0x%08" UPTRINT_x_FMT), (UPTRINT)&InPtr.Get())
```

<a id="sym-1561927"></a>

## TListTypeTraits::AddReferencedObjects

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 277 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<TSharedRef<T,ESPMode::ThreadSafe>> &,TSet<TSharedRef<T,ESPMode::ThreadSafe>> &,TMap<const U *,TSharedRef<T,ESPMode::ThreadSafe>> &)
```

AST · строки 277–282

```
281 Пустое тело функции.
```

<a id="sym-1561928"></a>

## TListTypeTraits::IsPtrValid

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 284 · function

```
bool TListTypeTraits::IsPtrValid(const TSharedPtr<T,ESPMode::ThreadSafe> & InPtr)
```

Возвращает результат InPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает InPtr.IsValid()
```

<a id="sym-1561929"></a>

## TListTypeTraits::ResetPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 289 · function

```
void TListTypeTraits::ResetPtr(TSharedPtr<T,ESPMode::ThreadSafe> & InPtr)
```

Передаёт управление InPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает InPtr.Reset()
```

<a id="sym-1561930"></a>

## TListTypeTraits::MakeNullPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 294 · function

```
TSharedPtr<T,ESPMode::ThreadSafe> TListTypeTraits::MakeNullPtr()
```

AST · строки 294–297

```
296 Возвращает TSharedPtr<T, ESPMode::ThreadSafe>(nullptr)
```

<a id="sym-1561931"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 299 · function

```
TSharedRef<T,ESPMode::ThreadSafe> TListTypeTraits::NullableItemTypeConvertToItemType(const TSharedPtr<T,ESPMode::ThreadSafe> & InPtr)
```

Возвращает результат InPtr.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает InPtr.ToSharedRef()
```

<a id="sym-1561932"></a>

## TListTypeTraits::DebugDump

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 304 · function

```
FString TListTypeTraits::DebugDump(TSharedRef<T,ESPMode::ThreadSafe> InPtr)
```

AST с фрагментами · строки 304–307

```
306 Возвращает FString::Printf(TEXT("0x%08" UPTRINT_x_FMT), (UPTRINT)&InPtr.Get())
```

<a id="sym-1561933"></a>

## TListTypeTraits::AddReferencedObjects

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 322 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<TWeakPtr<T>> &,TSet<TWeakPtr<T>> &,TMap<const U *,TWeakPtr<T>> &)
```

AST · строки 322–327

```
326 Пустое тело функции.
```

<a id="sym-1561934"></a>

## TListTypeTraits::IsPtrValid

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 329 · function

```
bool TListTypeTraits::IsPtrValid(const TWeakPtr<T> & InPtr)
```

AST · строки 329–332

```
331 Возвращает InPtr.Pin().IsValid()
```

<a id="sym-1561935"></a>

## TListTypeTraits::ResetPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 334 · function

```
void TListTypeTraits::ResetPtr(TWeakPtr<T> & InPtr)
```

Выполняет присваивание InPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 334–337

```
336 Записывает в InPtr значение nullptr
```

<a id="sym-1561936"></a>

## TListTypeTraits::MakeNullPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 339 · function

```
TWeakPtr<T> TListTypeTraits::MakeNullPtr()
```

AST · строки 339–342

```
341 Возвращает TWeakPtr<T>()
```

<a id="sym-1561937"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 344 · function

```
TWeakPtr<T> TListTypeTraits::NullableItemTypeConvertToItemType(const TWeakPtr<T> & InPtr)
```

AST · строки 344–347

```
346 Возвращает InPtr
```

<a id="sym-1561938"></a>

## TListTypeTraits::DebugDump

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 349 · function

```
FString TListTypeTraits::DebugDump(TWeakPtr<T> InPtr)
```

AST с фрагментами · строки 349–352

```
351 Возвращает InPtr.IsValid() ? FString::Printf(TEXT("0x%08" UPTRINT_x_FMT), (UPTRINT)InPtr.Get()) : FString("nullptr")
```

<a id="sym-1561939"></a>

## TListTypeTraits::AddReferencedObjects

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 368 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<TWeakPtr<T,ESPMode::ThreadSafe>> &,TSet<TWeakPtr<T,ESPMode::ThreadSafe>> &,TMap<const U *,TWeakPtr<T,ESPMode::ThreadSafe>> & WidgetToItemMap)
```

AST · строки 368–373

```
372 Пустое тело функции.
```

<a id="sym-1561940"></a>

## TListTypeTraits::IsPtrValid

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 375 · function

```
bool TListTypeTraits::IsPtrValid(const TWeakPtr<T,ESPMode::ThreadSafe> & InPtr)
```

AST · строки 375–378

```
377 Возвращает InPtr.Pin().IsValid()
```

<a id="sym-1561941"></a>

## TListTypeTraits::ResetPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 380 · function

```
void TListTypeTraits::ResetPtr(TWeakPtr<T,ESPMode::ThreadSafe> & InPtr)
```

Выполняет присваивание InPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 380–383

```
382 Записывает в InPtr значение nullptr
```

<a id="sym-1561942"></a>

## TListTypeTraits::MakeNullPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 385 · function

```
TWeakPtr<T,ESPMode::ThreadSafe> TListTypeTraits::MakeNullPtr()
```

AST · строки 385–388

```
387 Возвращает TWeakPtr<T, ESPMode::ThreadSafe>(nullptr)
```

<a id="sym-1561943"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 390 · function

```
TWeakPtr<T,ESPMode::ThreadSafe> TListTypeTraits::NullableItemTypeConvertToItemType(const TWeakPtr<T,ESPMode::ThreadSafe> & InPtr)
```

AST · строки 390–393

```
392 Возвращает InPtr
```

<a id="sym-1561944"></a>

## TListTypeTraits::DebugDump

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 395 · function

```
FString TListTypeTraits::DebugDump(TWeakPtr<T,ESPMode::ThreadSafe> InPtr)
```

AST с фрагментами · строки 395–398

```
397 Возвращает InPtr.IsValid() ? FString::Printf(TEXT("0x%08" UPTRINT_x_FMT), (UPTRINT)InPtr.Pin().Get()) : FString("nullptr")
```

<a id="sym-1561945"></a>

## TListTypeTraits::AddReferencedObjects

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 416 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<TWeakObjectPtr<T>> &,TSet<TWeakObjectPtr<T>> &,TMap<const U *,TWeakObjectPtr<T>> &)
```

AST · строки 416–421

```
420 Пустое тело функции.
```

<a id="sym-1561946"></a>

## TListTypeTraits::IsPtrValid

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 423 · function

```
bool TListTypeTraits::IsPtrValid(const TWeakObjectPtr<T> & InPtr)
```

Возвращает результат InPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает InPtr.IsValid()
```

<a id="sym-1561947"></a>

## TListTypeTraits::ResetPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 428 · function

```
void TListTypeTraits::ResetPtr(TWeakObjectPtr<T> & InPtr)
```

Передаёт управление InPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает InPtr.Reset()
```

<a id="sym-1561948"></a>

## TListTypeTraits::MakeNullPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 433 · function

```
TWeakObjectPtr<T> TListTypeTraits::MakeNullPtr()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 433–436

```
435 Возвращает nullptr
```

<a id="sym-1561949"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 438 · function

```
TWeakObjectPtr<T> TListTypeTraits::NullableItemTypeConvertToItemType(const TWeakObjectPtr<T> & InPtr)
```

AST · строки 438–441

```
440 Возвращает InPtr
```

<a id="sym-1561950"></a>

## TListTypeTraits::DebugDump

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 443 · function

```
FString TListTypeTraits::DebugDump(TWeakObjectPtr<T> InPtr)
```

AST с фрагментами · строки 443–447

```
445 Объявляет — T* ObjPtr = InPtr.Get();
446 Возвращает ObjPtr ? FString::Printf(TEXT("0x%08" UPTRINT_x_FMT " [%s]"), (UPTRINT)ObjPtr, *ObjPtr->GetName()) : FString("nullptr")
```

<a id="sym-1561951"></a>

## TListTypeTraits::AddReferencedObjects

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 466 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector & Collector,TArray<TObjectPtr<T>> & ItemsWithGeneratedWidgets,TSet<TObjectPtr<T>> & SelectedItems,TMap<const U *,TObjectPtr<T>> & WidgetToItemMap)
```

AST · строки 466–483

```
472 Вызывает Collector.AddReferencedObjects(ItemsWithGeneratedWidgets)
476 Перебор — for (auto& It : WidgetToItemMap)
478   Вызывает Collector.AddReferencedObject(It.Value)
482 Вызывает Collector.AddReferencedObjects(SelectedItems)
```

<a id="sym-1561952"></a>

## TListTypeTraits::IsPtrValid

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 485 · function

```
bool TListTypeTraits::IsPtrValid(const TObjectPtr<T> & InPtr)
```

Результат определяет оператор != для левого операнда InPtr и правого операнда nullptr.

AST · строки 485–488

```
487 Возвращает InPtr != nullptr
```

<a id="sym-1561953"></a>

## TListTypeTraits::ResetPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 490 · function

```
void TListTypeTraits::ResetPtr(TObjectPtr<T> & InPtr)
```

Выполняет присваивание InPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 490–493

```
492 Записывает в InPtr значение nullptr
```

<a id="sym-1561954"></a>

## TListTypeTraits::MakeNullPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 495 · function

```
TObjectPtr<T> TListTypeTraits::MakeNullPtr()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 495–498

```
497 Возвращает nullptr
```

<a id="sym-1561955"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 500 · function

```
TObjectPtr<T> TListTypeTraits::NullableItemTypeConvertToItemType(const TObjectPtr<T> & InPtr)
```

AST · строки 500–503

```
502 Возвращает InPtr
```

<a id="sym-1561956"></a>

## TListTypeTraits::DebugDump

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 505 · function

```
FString TListTypeTraits::DebugDump(TObjectPtr<T> InPtr)
```

AST с фрагментами · строки 505–508

```
507 Возвращает InPtr ? FString::Printf(TEXT("0x%08" UPTRINT_x_FMT " [%s]"), (UPTRINT)InPtr.Get(), *InPtr->GetName()) : FString("nullptr")
```

<a id="sym-1561957"></a>

## TListTypeTraits::AddReferencedObjects

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 530 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector & Collector,TArray<TObjectPtr<T>> & ItemsWithGeneratedWidgets,TSet<TObjectPtr<T>> & SelectedItems,TMap<const U *,TObjectPtr<T>> & WidgetToItemMap)
```

AST · строки 530–547

```
536 Вызывает Collector.AddReferencedObjects(ItemsWithGeneratedWidgets)
540 Перебор — for (auto& It : WidgetToItemMap)
542   Вызывает Collector.AddReferencedObject(It.Value)
546 Вызывает Collector.AddReferencedObjects(SelectedItems)
```

<a id="sym-1561958"></a>

## TListTypeTraits::IsPtrValid

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 549 · function

```
bool TListTypeTraits::IsPtrValid(T * InPtr)
```

Результат определяет оператор != для левого операнда InPtr и правого операнда nullptr.

AST · строки 549–549

```
549 Возвращает InPtr != nullptr
```

<a id="sym-1561959"></a>

## TListTypeTraits::ResetPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 551 · function

```
void TListTypeTraits::ResetPtr(T * & InPtr)
```

Выполняет присваивание InPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 551–551

```
551 Записывает в InPtr значение nullptr
```

<a id="sym-1561960"></a>

## TListTypeTraits::MakeNullPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 553 · function

```
T * TListTypeTraits::MakeNullPtr()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 553–553

```
553 Возвращает nullptr
```

<a id="sym-1561961"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 555 · function

```
T * TListTypeTraits::NullableItemTypeConvertToItemType(T * InPtr)
```

AST · строки 555–555

```
555 Возвращает InPtr
```

<a id="sym-1561962"></a>

## TListTypeTraits::DebugDump

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 557 · function

```
FString TListTypeTraits::DebugDump(T * InPtr)
```

AST с фрагментами · строки 557–560

```
559 Возвращает InPtr ? FString::Printf(TEXT("0x%08" UPTRINT_x_FMT " [%s]"), (UPTRINT)InPtr, *InPtr->GetName()) : FString("nullptr")
```

<a id="sym-1561963"></a>

## TListTypeTraits::AddReferencedObjects

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 576 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector & Collector,TArray<TObjectPtr<const T>> & ItemsWithGeneratedWidgets,TSet<TObjectPtr<const T>> & SelectedItems,TMap<const U *,TObjectPtr<const T>> & WidgetToItemMap)
```

AST · строки 576–593

```
582 Вызывает Collector.AddReferencedObjects(ItemsWithGeneratedWidgets)
586 Перебор — for (auto& It : WidgetToItemMap)
588   Вызывает Collector.AddReferencedObject(It.Value)
592 Вызывает Collector.AddReferencedObjects(SelectedItems)
```

<a id="sym-1561964"></a>

## TListTypeTraits::IsPtrValid

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 595 · function

```
bool TListTypeTraits::IsPtrValid(const T * InPtr)
```

Результат определяет оператор != для левого операнда InPtr и правого операнда nullptr.

AST · строки 595–595

```
595 Возвращает InPtr != nullptr
```

<a id="sym-1561965"></a>

## TListTypeTraits::ResetPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 597 · function

```
void TListTypeTraits::ResetPtr(const T * & InPtr)
```

Выполняет присваивание InPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 597–597

```
597 Записывает в InPtr значение nullptr
```

<a id="sym-1561966"></a>

## TListTypeTraits::MakeNullPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 599 · function

```
const T * TListTypeTraits::MakeNullPtr()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 599–599

```
599 Возвращает nullptr
```

<a id="sym-1561967"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 601 · function

```
const T * TListTypeTraits::NullableItemTypeConvertToItemType(const T * InPtr)
```

AST · строки 601–601

```
601 Возвращает InPtr
```

<a id="sym-1561968"></a>

## TListTypeTraits::DebugDump

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 603 · function

```
FString TListTypeTraits::DebugDump(const T * InPtr)
```

AST с фрагментами · строки 603–606

```
605 Возвращает InPtr ? FString::Printf(TEXT("0x%08" UPTRINT_x_FMT " [%s]"), (UPTRINT)InPtr, *InPtr->GetName()) : FString("nullptr")
```

<a id="sym-1561969"></a>

## TListTypeTraits::AddReferencedObjects

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 625 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector & Collector,TArray<TFieldPath<T>> & ItemsWithGeneratedWidgets,TSet<TFieldPath<T>> & SelectedItems,TMap<const U *,TFieldPath<T>> & WidgetToItemMap)
```

AST · строки 625–656

```
630 Перебор — for (TFieldPath<T>& Item : ItemsWithGeneratedWidgets)
632   Если (Item != nullptr)
634     Вызывает Item->AddReferencedObjects(Collector)
640 Перебор — for (auto& It : WidgetToItemMap)
642   Если (It.Value != nullptr)
644     Вызывает It.Value->AddReferencedObjects(Collector)
649 Перебор — for (TFieldPath<T>& Item : SelectedItems)
651   Если (Item != nullptr)
653     Вызывает Item->AddReferencedObjects(Collector)
```

<a id="sym-1561970"></a>

## TListTypeTraits::IsPtrValid

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 658 · function

```
bool TListTypeTraits::IsPtrValid(const TFieldPath<T> & InPtr)
```

AST · строки 658–661

```
660 Возвращает !!InPtr.Get()
```

<a id="sym-1561971"></a>

## TListTypeTraits::ResetPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 663 · function

```
void TListTypeTraits::ResetPtr(TFieldPath<T> & InPtr)
```

Передаёт управление InPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 663–666

```
665 Вызывает InPtr.Reset()
```

<a id="sym-1561972"></a>

## TListTypeTraits::MakeNullPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 668 · function

```
TFieldPath<T> TListTypeTraits::MakeNullPtr()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 668–671

```
670 Возвращает nullptr
```

<a id="sym-1561973"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 673 · function

```
TFieldPath<T> TListTypeTraits::NullableItemTypeConvertToItemType(const TFieldPath<T> & InPtr)
```

AST · строки 673–676

```
675 Возвращает InPtr
```

<a id="sym-1561974"></a>

## TListTypeTraits::DebugDump

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 678 · function

```
FString TListTypeTraits::DebugDump(TFieldPath<T> InPtr)
```

AST с фрагментами · строки 678–682

```
680 Объявляет — T* ObjPtr = InPtr.Get();
681 Возвращает ObjPtr ? FString::Printf(TEXT("0x%08" UPTRINT_x_FMT " [%s]"), (UPTRINT)ObjPtr, *ObjPtr->GetName()) : FString("nullptr")
```

<a id="sym-1561975"></a>

## TListTypeTraits::AddReferencedObjects

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 701 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector & Collector,TArray<FName> & ItemsWithGeneratedWidgets,TSet<FName> & SelectedItems,TMap<const U *,FName> & WidgetToItemMap)
```

AST · строки 701–706

```
705 Пустое тело функции.
```

<a id="sym-1561976"></a>

## TListTypeTraits::IsPtrValid

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 708 · function

```
bool TListTypeTraits::IsPtrValid(const FName & InValue)
```

AST · строки 708–711

```
710 Возвращает !InValue.IsNone()
```

<a id="sym-1561977"></a>

## TListTypeTraits::ResetPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 713 · function

```
void TListTypeTraits::ResetPtr(FName & InValue)
```

AST · строки 713–716

```
715 Записывает в InValue значение FName()
```

<a id="sym-1561978"></a>

## TListTypeTraits::MakeNullPtr

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 718 · function

```
FName TListTypeTraits::MakeNullPtr()
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–721

```
720 Возвращает FName()
```

<a id="sym-1561979"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 723 · function

```
FName TListTypeTraits::NullableItemTypeConvertToItemType(const FName & InValue)
```

AST · строки 723–726

```
725 Возвращает InValue
```

<a id="sym-1561980"></a>

## TListTypeTraits::DebugDump

Source/Runtime/Slate/Public/Framework/Views/TableViewTypeTraits.h, строка 728 · function

```
FString TListTypeTraits::DebugDump(FName InValue)
```

Возвращает результат InValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–731

```
730 Возвращает InValue.ToString()
```

<a id="sym-1561981"></a>

## TreeFilterHandler::TreeFilterHandler

Source/Runtime/Slate/Public/Framework/Views/TreeFilterHandler.h, строка 18 · function

```
TreeFilterHandler::TreeFilterHandler()
```

AST · строки 18–26

```
20 Записывает в TreeView значение nullptr
21 Записывает в Filter значение nullptr
22 Записывает в RootItems значение nullptr
23 Записывает в TreeRootItems значение nullptr
24 Записывает в bIsEnabled значение false
25 Записывает в bWasEnabled значение false
```

<a id="sym-1561982"></a>

## TreeFilterHandler::SetTreeView

Source/Runtime/Slate/Public/Framework/Views/TreeFilterHandler.h, строка 29 · function

```
void TreeFilterHandler::SetTreeView(STreeView<ItemType> * InTreeView)
```

Выполняет присваивание TreeView из InTreeView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в TreeView значение InTreeView
```

<a id="sym-1561983"></a>

## TreeFilterHandler::SetFilter

Source/Runtime/Slate/Public/Framework/Views/TreeFilterHandler.h, строка 35 · function

```
void TreeFilterHandler::SetFilter(IFilter<ItemType> * InFilter)
```

Выполняет присваивание Filter из InFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в Filter значение InFilter
```

<a id="sym-1561984"></a>

## TreeFilterHandler::SetRootItems

Source/Runtime/Slate/Public/Framework/Views/TreeFilterHandler.h, строка 45 · function

```
void TreeFilterHandler::SetRootItems(TArray<ItemType> * InRootItems,TArray<ItemType> * InTreeRootItems)
```

AST · строки 45–49

```
47 Записывает в RootItems значение InRootItems
48 Записывает в TreeRootItems значение InTreeRootItems
```

<a id="sym-1561985"></a>

## TreeFilterHandler::SetGetChildrenDelegate

Source/Runtime/Slate/Public/Framework/Views/TreeFilterHandler.h, строка 55 · function

```
void TreeFilterHandler::SetGetChildrenDelegate(FOnGetChildren InGetChildrenDelegate)
```

Выполняет присваивание GetChildrenDelegate из InGetChildrenDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в GetChildrenDelegate значение InGetChildrenDelegate
```

<a id="sym-1561986"></a>

## TreeFilterHandler::GetIsEnabled

Source/Runtime/Slate/Public/Framework/Views/TreeFilterHandler.h, строка 61 · function

```
bool TreeFilterHandler::GetIsEnabled()
```

AST · строки 61–64

```
63 Возвращает bIsEnabled
```

<a id="sym-1561987"></a>

## TreeFilterHandler::SetIsEnabled

Source/Runtime/Slate/Public/Framework/Views/TreeFilterHandler.h, строка 70 · function

```
void TreeFilterHandler::SetIsEnabled(bool bInIsEnabled)
```

Выполняет присваивание bIsEnabled из bInIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в bIsEnabled значение bInIsEnabled
```

<a id="sym-1561988"></a>

## TreeFilterHandler::RemoveCachedItem

Source/Runtime/Slate/Public/Framework/Views/TreeFilterHandler.h, строка 76 · function

```
void TreeFilterHandler::RemoveCachedItem(ItemType ItemToRemove)
```

Передаёт управление PrefilterExpandedItems.Remove с аргументами ItemToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает PrefilterExpandedItems.Remove(ItemToRemove)
```

<a id="sym-1561989"></a>

## TreeFilterHandler::RefreshAndFilterTree

Source/Runtime/Slate/Public/Framework/Views/TreeFilterHandler.h, строка 86 · function

```
void TreeFilterHandler::RefreshAndFilterTree()
```

AST · строки 86–127

```
88 Если (TreeView && Filter && RootItems && TreeRootItems && GetChildrenDelegate.IsBound())
90   Вызывает TreeRootItems->Empty()
91   Вызывает ItemsPassingFilter.Empty()
92   Если (bIsEnabled)
94     Если (!bWasEnabled)
96       Вызывает PrefilterExpandedItems.Empty()
97       Вызывает TreeView->GetExpandedItems(PrefilterExpandedItems)
99     Перебор — for (auto RootItem : *RootItems)
101       Если (ExpandAndCacheMatches(RootItem))
103         Вызывает TreeRootItems->Add(RootItem)
107   Иначе
109     Если (bWasEnabled)
111       Вызывает TreeView->ClearExpandedItems()
112       Перебор — for (auto PrefilterExpandedItem : PrefilterExpandedItems)
114         Вызывает TreeView->SetItemExpansion(PrefilterExpandedItem, true)
116       Вызывает PrefilterExpandedItems.Empty()
118     Перебор — for (auto RootItem : *RootItems)
120       Вызывает TreeRootItems->Add(RootItem)
124   Вызывает TreeView->RequestTreeRefresh()
125   Записывает в bWasEnabled значение bIsEnabled
```

<a id="sym-1561990"></a>

## TreeFilterHandler::OnGetFilteredChildren

Source/Runtime/Slate/Public/Framework/Views/TreeFilterHandler.h, строка 134 · function

```
void TreeFilterHandler::OnGetFilteredChildren(ItemType Parent,TArray<ItemType> & FilteredChildren)
```

AST · строки 134–152

```
136 Если (bIsEnabled)
138   Объявляет — TArray<ItemType> AllChildren;
139   Вызывает GetChildrenDelegate.Execute(Parent, AllChildren)
140   Перебор — for (auto Child : AllChildren)
142     Если (ItemsPassingFilter.Contains(Child))
144       Вызывает FilteredChildren.Add(Child)
148 Иначе
150   Вызывает GetChildrenDelegate.Execute(Parent, FilteredChildren)
```

<a id="sym-1561991"></a>

## TreeFilterHandler::ExpandAndCacheMatches

Source/Runtime/Slate/Public/Framework/Views/TreeFilterHandler.h, строка 159 · function

```
bool TreeFilterHandler::ExpandAndCacheMatches(ItemType Parent)
```

AST · строки 159–179

```
161 Объявляет — bool bChildMatches = false;
162 Объявляет — TArray<ItemType> AllChildren;
163 Вызывает GetChildrenDelegate.Execute(Parent, AllChildren)
164 Перебор — for (auto Child : AllChildren)
166   Обновляет bChildMatches операцией |= с ExpandAndCacheMatches(Child)
169 Объявляет — bool bParentMatches = Filter->PassesFilter(Parent);
171 Если (bChildMatches || bParentMatches)
173   Вызывает TreeView->SetItemExpansion(Parent, true)
174   Вызывает ItemsPassingFilter.Add(Parent)
175   Возвращает true
178 Возвращает false
```

<a id="sym-1561992"></a>

## FNavigationDebuggingStyle::GetFocusedWidgetColor

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 30 · prototype

```
FLinearColor FNavigationDebuggingStyle::GetFocusedWidgetColor() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556893)

<a id="sym-1561993"></a>

## FNavigationDebuggingStyle::GetTargetWidgetColor

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 31 · prototype

```
FLinearColor FNavigationDebuggingStyle::GetTargetWidgetColor() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556894)

<a id="sym-1561994"></a>

## FNavigationDebuggingStyle::GetArrowBrush

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 33 · prototype

```
const FSlateBrush * FNavigationDebuggingStyle::GetArrowBrush(const EUINavigation InNavigation,const EArrowType InArrow) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556895)

<a id="sym-1561995"></a>

## FNavigationDebuggingStyle::Get

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 35 · prototype

```
FNavigationDebuggingStyle & FNavigationDebuggingStyle::Get()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556896)

<a id="sym-1561996"></a>

## FNavigationDebuggingStyle::FNavigationDebuggingStyle

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 38 · prototype

```
FNavigationDebuggingStyle::FNavigationDebuggingStyle()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556891)

<a id="sym-1561997"></a>

## FNavigationDebuggingStyle::FNavigationDebuggingStyle

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 39 · prototype

```
FNavigationDebuggingStyle::FNavigationDebuggingStyle(const FNavigationDebuggingStyle &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1561998"></a>

## FNavigationDebuggingStyle::operator =

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 40 · prototype

```
FNavigationDebuggingStyle & FNavigationDebuggingStyle::operator =(const FNavigationDebuggingStyle &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1561999"></a>

## FSlateUserNavigationData::FSlateUserNavigationData

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 50 · prototype

```
FSlateUserNavigationData::FSlateUserNavigationData()
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1562000"></a>

## FSlateUserNavigationData::FSlateUserNavigationData

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 51 · prototype

```
FSlateUserNavigationData::FSlateUserNavigationData(const FSlateUserNavigationData &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

